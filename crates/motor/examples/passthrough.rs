//! Microfone → `Motor` (cadeia padrão, com a supressão de ruído por IA) → VB-Cable.
//!
//! Uso (Windows): `cargo run -p motor --example passthrough [segundos] [ganho_db]`
//! (padrão: 60 s, 0 dB; o ganho de entrada vai de −24 a +36 dB e o limiter segura em −1 dBFS).
//! Aponte o Discord para "CABLE Output" e fale. Ao final, imprime latência estimada,
//! underruns, overruns e o nível médio do ring.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "exemplo de linha de comando para diagnóstico, não é código de produção"
)]

use std::env;
use std::error::Error;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use dispositivos::{
    abrir_entrada, abrir_saida, detectar_cabo_virtual, escolher_configuracao, listar_entradas,
    FalhaFluxo, Preferencia,
};
use dsp::{Amostras, Decibeis, TaxaAmostragem};
use motor::{
    criar_motor, criar_ponte, ConfigPonte, ControleMotor, EstatisticasPonte, RetratoPonte,
    TelemetriaAudio, TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
use rtrb::{Consumer, RingBuffer};

const DURACAO_PADRAO_S: u64 = 60;
const INTERVALO_RELATORIO_S: u64 = 5;
const CAPACIDADE_FILA_FALHAS: usize = 64;

fn main() {
    if let Err(erro) = executar() {
        eprintln!("Erro: {erro}");
    }
}

fn executar() -> Result<(), Box<dyn Error>> {
    let duracao = env::args()
        .nth(1)
        .and_then(|texto| texto.parse().ok())
        .unwrap_or(DURACAO_PADRAO_S);

    let entradas = listar_entradas()?;
    let mic = entradas
        .iter()
        .find(|dispositivo| dispositivo.padrao)
        .or_else(|| entradas.first())
        .ok_or("nenhum microfone encontrado")?;
    let cabo = detectar_cabo_virtual()?;
    let config_mic = escolher_configuracao(mic, Preferencia::ENTRADA)?;
    let config_cabo = escolher_configuracao(&cabo, Preferencia::SAIDA)?;
    println!("Microfone: {} ({config_mic:?})", mic.nome);
    println!("Saída:     {} ({config_cabo:?})", cabo.nome);

    let ponte = ConfigPonte::new(
        TaxaAmostragem::try_from(config_mic.taxa_hz)?,
        TaxaAmostragem::try_from(config_cabo.taxa_hz)?,
    );
    let (mut entrada, mut saida, estatisticas) = criar_ponte(ponte);
    let (mut motor, mut controle) =
        criar_motor(TAXA_INTERNA, Amostras::new(TAMANHO_BLOCO_AMOSTRAS));
    controle.vincular_ponte(Arc::clone(&estatisticas));
    controle.definir_ganho_entrada(argumento_ganho());
    if let Err(erro) = controle.iniciar_supressao_ruido() {
        eprintln!("Seguindo sem a IA de ruído: {erro}");
    }
    controle.substituir_cadeia(controle.cadeia_padrao())?;
    let (mut falhas_mic, leitor_falhas_mic) = RingBuffer::<FalhaFluxo>::new(CAPACIDADE_FILA_FALHAS);
    let (mut falhas_cabo, leitor_falhas_cabo) =
        RingBuffer::<FalhaFluxo>::new(CAPACIDADE_FILA_FALHAS);

    let _fluxo_mic = abrir_entrada(
        &mic.id,
        config_mic,
        move |amostras| entrada.receber(amostras, |bloco| motor.processar_bloco(bloco)),
        move |falha| {
            let _ = falhas_mic.push(falha);
        },
    )?;
    let _fluxo_cabo = abrir_saida(
        &cabo.id,
        config_cabo,
        move |bloco| saida.preencher(bloco),
        move |falha| {
            let _ = falhas_cabo.push(falha);
        },
    )?;

    println!("Rodando por {duracao} s. Fale no microfone com o Discord em \"CABLE Output\".");
    let mut falhas = [
        ("Microfone", leitor_falhas_mic),
        ("Saída", leitor_falhas_cabo),
    ];
    monitorar(duracao, &mut controle, &estatisticas, &mut falhas);
    Ok(())
}

/// Segundo argumento: ganho de entrada em dB (0 dB se ausente ou inválido).
fn argumento_ganho() -> Decibeis {
    env::args()
        .nth(2)
        .and_then(|texto| texto.parse::<f32>().ok())
        .and_then(|valor| Decibeis::try_from(valor).ok())
        .unwrap_or(Decibeis::ZERO)
}

/// Libera o descarte, mostra falhas do driver e imprime o estado a cada 5 s.
fn monitorar(
    duracao: u64,
    controle: &mut ControleMotor,
    estatisticas: &EstatisticasPonte,
    falhas: &mut [(&str, Consumer<FalhaFluxo>)],
) {
    let inicio = Instant::now();
    let mut proximo_relatorio = INTERVALO_RELATORIO_S;
    while inicio.elapsed() < Duration::from_secs(duracao) {
        thread::sleep(Duration::from_millis(250));
        controle.liberar_descarte();
        for (origem, leitor) in falhas.iter_mut() {
            while let Ok(falha) = leitor.pop() {
                eprintln!("{origem}: {falha:?}");
            }
        }
        if inicio.elapsed().as_secs() >= proximo_relatorio {
            imprimir(
                inicio.elapsed().as_secs(),
                &estatisticas.retrato(),
                &controle.ler_telemetria(),
            );
            proximo_relatorio += INTERVALO_RELATORIO_S;
        }
    }
    println!("\n== Resultado ==");
    imprimir(duracao, &estatisticas.retrato(), &controle.ler_telemetria());
}

fn imprimir(segundos: u64, retrato: &RetratoPonte, telemetria: &TelemetriaAudio) {
    println!(
        "[{segundos:>4} s] latência ≈ {:.1} ms | ring {:.0} amostras | correção {:+.0} ppm | underruns {} | overruns {}",
        retrato.latencia_estimada.valor(),
        retrato.nivel_medio_amostras,
        retrato.correcao_ppm,
        retrato.underruns,
        retrato.overruns,
    );
    println!(
        "         entrada {:.1}/{:.1} dBFS (pico/RMS) | saída {:.1}/{:.1} dBFS | limiter {:.1} dB | CPU {:.1} % | blocos {} | isolados {} | saneados {}",
        telemetria.pico_entrada_db,
        telemetria.rms_entrada_db,
        telemetria.pico_saida_db,
        telemetria.rms_saida_db,
        telemetria.reducao.limiter_db,
        telemetria.carga_cpu * 100.0,
        telemetria.blocos_processados,
        telemetria.efeitos_isolados,
        telemetria.entradas_saneadas,
    );
    println!(
        "         IA: carga {:.0} % | quadros {} | atrasados {} | latência da cadeia {:.1} ms",
        telemetria.carga_ia * 100.0,
        telemetria.quadros_ia_processados,
        telemetria.quadros_ia_atrasados,
        telemetria.latencia_cadeia_ms,
    );
}
