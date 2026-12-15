//! Diagnóstico: passa um WAV (mono, 48 kHz) pela cadeia com um preset de fábrica, simulando o
//! tempo real, e grava o resultado. Serve para achar qual efeito corta a voz numa gravação real.
//!
//! Uso: `cargo run -p motor --example processar_wav --release -- entrada.wav saida.wav
//! [indice_do_preset] [efeito_a_desligar...]`. Efeitos: `ruido`, `gate`, `compressor`,
//! `passa_alta`, `de_esser`, `limiter`.

use std::env;
use std::thread;
use std::time::{Duration, Instant};

use dsp::testes::{escrever_wav, ler_wav};
use dsp::{Amostras, TaxaAmostragem};
use motor::{criar_motor, Estado};
use presets::presets_de_fabrica;

const BLOCO: usize = 480;
const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    reason = "ferramenta de diagnóstico de linha de comando"
)]
fn main() {
    let argumentos: Vec<String> = env::args().collect();
    let entrada = argumentos.get(1).expect("entrada.wav");
    let saida = argumentos.get(2).expect("saida.wav");
    let indice: usize = argumentos.get(3).and_then(|t| t.parse().ok()).unwrap_or(0);
    let desligar: Vec<&str> = argumentos.iter().skip(4).map(String::as_str).collect();

    let mut sinal = ler_wav(entrada).unwrap();
    let (mut motor, mut controle) = criar_motor(TAXA, Amostras::new(BLOCO));
    controle.iniciar_supressao_ruido().unwrap();
    let mut preset = presets_de_fabrica().remove(indice);
    // Ajustes opcionais por variável de ambiente, para comparar.
    if let Some(forca) = env::var("FORCA").ok().and_then(|t| t.parse().ok()) {
        preset.efeitos.supressao_ruido.forca_db = forca;
    }
    if let Some(corte) = env::var("PASSA_ALTA").ok().and_then(|t| t.parse().ok()) {
        preset.efeitos.passa_alta.frequencia_hz = corte;
    }
    if env::var("POS_FILTRO").is_ok() {
        preset.efeitos.supressao_ruido.pos_filtro = true;
    }
    if let Some(ganho) = env::var("GANHO").ok().and_then(|t| t.parse::<f32>().ok()) {
        let fator = 10_f32.powf(ganho / 20.0);
        for amostra in &mut sinal {
            *amostra *= fator;
        }
    }
    controle.aplicar_preset(&preset).unwrap();
    for (nome, posicao) in [
        ("passa_alta", 1),
        ("ruido", 3),
        ("gate", 4),
        ("de_esser", 6),
        ("compressor", 7),
    ] {
        if desligar.contains(&nome) {
            controle
                .definir_estado_efeito(posicao, Estado::Ignorado)
                .unwrap();
        }
    }
    // Deixa a IA começar e as rampas assentarem.
    let mut aquecer = vec![0.0_f32; BLOCO * 20];
    for bloco in aquecer.chunks_mut(BLOCO) {
        motor.processar_bloco(bloco);
        thread::sleep(Duration::from_millis(10));
    }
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
    escrever_wav(saida, &sinal, TAXA).unwrap();
    println!(
        "{} -> {saida} (preset {}, sem {:?})",
        entrada, preset.nome, desligar
    );
}
