//! Supressão de ruído com o DeepFilterNet3 numa thread dedicada, pela cadeia padrão do motor.
//!
//! Os testes simulam o tempo real: depois de cada bloco esperam a IA terminar o quadro,
//! como acontece com 10 ms entre callbacks.

use std::thread;
use std::time::{Duration, Instant};

use dsp::testes::{ler_wav, ruido_branco, voz_sintetica};
use dsp::{rms, Amostras, Decibeis, ForcaSupressao, GanhoLinear, TaxaAmostragem};
use motor::{criar_motor, ControleMotor, Estado, Motor};

const BLOCO: usize = 480;
const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;
const INDICE_PASSA_ALTA: usize = 1;
/// 30 ms do modelo + 20 ms de folga da troca com a thread.
const LATENCIA_IA: usize = 2_400;
const INDICE_GATE: usize = 4;
const INDICE_DE_ESSER: usize = 6;
const INDICE_COMPRESSOR: usize = 7;
/// Latência da cadeia: IA + gate (2 ms, mesmo ignorado) + limiter (1,5 ms).
const LATENCIA_CADEIA: usize = LATENCIA_IA + 96 + 72;

#[allow(
    clippy::unwrap_used,
    reason = "auxiliar de teste: falhar aqui é falhar o teste"
)]
fn motor_com_ia() -> (Motor, ControleMotor) {
    let (motor, mut controle) = criar_motor(TAXA, Amostras::new(BLOCO));
    controle.iniciar_supressao_ruido().unwrap();
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    // Só a IA e o limiter: o passa-alta mudaria a voz de referência, o gate fecharia nas
    // pausas, e de-esser e compressor mudariam o nível da voz (o EQ padrão é neutro).
    for indice in [
        INDICE_PASSA_ALTA,
        INDICE_GATE,
        INDICE_DE_ESSER,
        INDICE_COMPRESSOR,
    ] {
        controle
            .definir_estado_efeito(indice, Estado::Ignorado)
            .unwrap();
    }
    (motor, controle)
}

/// Processa em tempo real simulado: espera a IA processar cada quadro enviado.
fn processar_em_tempo_real(motor: &mut Motor, controle: &mut ControleMotor, sinal: &mut [f32]) {
    let inicial = controle.ler_telemetria().quadros_ia_processados;
    for (enviados, bloco) in (1_u64..).zip(sinal.chunks_mut(BLOCO)) {
        motor.processar_bloco(bloco);
        let limite = Instant::now() + Duration::from_secs(2);
        while controle.ler_telemetria().quadros_ia_processados < inicial + enviados
            && Instant::now() < limite
        {
            thread::sleep(Duration::from_micros(200));
        }
    }
}

fn db(sinal: &[f32]) -> f32 {
    GanhoLinear::try_from(rms(sinal)).map_or(-120.0, |ganho| Decibeis::from_linear(ganho).valor())
}

/// 1 s só de ruído de ventilador (−40 dBFS) e 3 s de voz (−20 dBFS) com o mesmo ruído.
fn voz_com_ventilador() -> (Vec<f32>, Vec<f32>) {
    let total = 48_000 * 4;
    let mut voz = voz_sintetica(7, TAXA, total);
    voz[..48_000].fill(0.0);
    let mut grave = 0.0_f32;
    let mut ventilador: Vec<f32> = ruido_branco(11, 1.0, total)
        .into_iter()
        .map(|amostra| {
            grave = 0.9 * grave + 0.1 * amostra;
            grave
        })
        .collect();
    let escala = 0.01 / rms(&ventilador);
    for amostra in &mut ventilador {
        *amostra *= escala;
    }
    let mistura = voz.iter().zip(&ventilador).map(|(v, r)| v + r).collect();
    (voz, mistura)
}

/// RMS (dB) da voz limpa e da saída (alinhada) só nos quadros com voz acima de −35 dBFS.
fn niveis_com_voz(voz: &[f32], saida: &[f32]) -> (f32, f32) {
    let (mut limpa, mut processada) = (Vec::new(), Vec::new());
    for inicio in (60_000..180_000).step_by(BLOCO) {
        let quadro = &voz[inicio..inicio + BLOCO];
        if db(quadro) > -35.0 {
            limpa.extend_from_slice(quadro);
            processada.extend_from_slice(
                &saida[inicio + LATENCIA_CADEIA..inicio + LATENCIA_CADEIA + BLOCO],
            );
        }
    }
    (db(&limpa), db(&processada))
}

#[test]
fn ruido_cai_mais_de_20_db_e_a_voz_perde_menos_de_3_db() {
    let (mut motor, mut controle) = motor_com_ia();
    let (voz, mut sinal) = voz_com_ventilador();
    let entrada = sinal.clone();
    processar_em_tempo_real(&mut motor, &mut controle, &mut sinal);

    let ruido_antes = db(&entrada[12_000..44_000]);
    let ruido_depois = db(&sinal[12_000 + LATENCIA_CADEIA..44_000 + LATENCIA_CADEIA]);
    assert!(
        ruido_antes - ruido_depois >= 20.0,
        "ruído: {ruido_antes:.1} → {ruido_depois:.1} dB"
    );

    // Compara só os quadros de 10 ms em que há voz (as pausas entre sílabas são só ruído).
    let (voz_limpa, voz_depois) = niveis_com_voz(&voz, &sinal);
    assert!(
        voz_limpa - voz_depois < 3.0,
        "voz: {voz_limpa:.1} → {voz_depois:.1} dB"
    );

    let telemetria = controle.ler_telemetria();
    assert_eq!(
        telemetria.quadros_ia_atrasados, 0,
        "em tempo real nada atrasa"
    );
    assert!(
        (telemetria.latencia_cadeia_ms - 53.5).abs() < 0.01,
        "{}",
        telemetria.latencia_cadeia_ms
    );
}

#[test]
fn com_forca_zero_a_saida_e_a_entrada_atrasada_de_40_ms() {
    let (mut motor, mut controle) = motor_com_ia();
    controle.definir_forca_supressao(ForcaSupressao::NENHUMA);
    let (_, mut sinal) = voz_com_ventilador();
    let entrada = sinal.clone();
    processar_em_tempo_real(&mut motor, &mut controle, &mut sinal);
    let atraso = LATENCIA_CADEIA;
    let diferenca: Vec<f32> = (60_000..180_000)
        .map(|indice| sinal[indice + atraso] - entrada[indice])
        .collect();
    assert!(
        db(&diferenca) < db(&entrada[60_000..180_000]) - 30.0,
        "{}",
        db(&diferenca)
    );
}

#[test]
fn ia_atrasada_entrega_audio_cru_alinhado_e_conta() {
    let (mut motor, mut controle) = motor_com_ia();
    // Sem esperar a IA: quase todos os quadros chegam tarde.
    let (_, mut sinal) = voz_com_ventilador();
    let entrada = sinal.clone();
    for bloco in sinal.chunks_mut(BLOCO) {
        motor.processar_bloco(bloco);
    }
    let telemetria = controle.ler_telemetria();
    assert!(
        telemetria.quadros_ia_atrasados > 300,
        "{}",
        telemetria.quadros_ia_atrasados
    );
    assert!(sinal.iter().all(|amostra| amostra.is_finite()));
    // Onde a IA atrasou, sai a entrada crua com o mesmo atraso total: a voz continua lá.
    let atraso = LATENCIA_CADEIA;
    assert!(
        (db(&sinal[60_000 + atraso..180_000 + atraso]) - db(&entrada[60_000..180_000])).abs() < 3.0
    );
}

#[test]
fn sem_iniciar_a_ia_o_efeito_deixa_passar_sem_latencia() {
    let (mut motor, mut controle) = criar_motor(TAXA, Amostras::new(BLOCO));
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    assert!(!controle.supressao_ruido_disponivel());
    let mut bloco = vec![0.1_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    // Só o lookahead do gate (2 ms) e o do limiter (1,5 ms): a IA não soma nada.
    assert!((controle.ler_telemetria().latencia_cadeia_ms - 3.5).abs() < 0.01);
}

#[test]
fn gravacao_real_se_existir() {
    let caminho = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/testes/voz_com_ruido.wav"
    );
    let Ok(mut sinal) = ler_wav(caminho) else {
        // Sem gravação no repositório: o teste sintético acima cobre o critério.
        return;
    };
    let (mut motor, mut controle) = motor_com_ia();
    let entrada = sinal.clone();
    processar_em_tempo_real(&mut motor, &mut controle, &mut sinal);
    // Os 2 s iniciais são só ruído de fundo.
    let fim_silencio = 48_000 * 2 - LATENCIA_CADEIA;
    let antes = db(&entrada[4_800..fim_silencio]);
    let depois = db(&sinal[4_800 + LATENCIA_CADEIA..fim_silencio + LATENCIA_CADEIA]);
    assert!(
        antes - depois >= 20.0,
        "ruído real: {antes:.1} → {depois:.1} dB"
    );
}
