//! Benchmarks de DSP: tempo para processar um bloco de 480 amostras a 48 kHz (10 ms).
//!
//! Orçamento do projeto: a cadeia inteira deve caber em menos de 3 ms por bloco.
//! Cada efeito novo adiciona uma função aqui e a registra em `criterion_group!`.

#![allow(missing_docs, reason = "código gerado pelas macros do criterion")]

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use dsp::testes::{ruido_branco, voz_sintetica, GanhoUnitario, BLOCO_PADRAO_AMOSTRAS};
use dsp::{
    Amostras, Compressor, ConfiguracaoCompressor, ConfiguracaoGate, Decibeis, ForcaSupressao,
    Ganho, Gate, Harmonicos, Hertz, Inclinacao, Limiter, Milissegundos, ModeloRuido, Notch,
    PassaAlta, PosFiltro, Processador, RedeEletrica, TaxaAmostragem, QUADRO_MODELO_AMOSTRAS,
};

fn bloco_ganho_unitario(criterio: &mut Criterion) {
    let mut processador = GanhoUnitario;
    processador.preparar(
        TaxaAmostragem::HZ_48000,
        Amostras::new(BLOCO_PADRAO_AMOSTRAS),
    );
    let mut bloco = ruido_branco(1, 0.5, BLOCO_PADRAO_AMOSTRAS);

    criterio.bench_function("ganho_unitario_480_amostras_48khz", |medicao| {
        medicao.iter(|| {
            processador.processar(black_box(&mut bloco));
        });
    });
}

fn bloco_ganho_e_limiter(criterio: &mut Criterion) {
    let tamanho = Amostras::new(BLOCO_PADRAO_AMOSTRAS);
    let mut ganho = Ganho::new(Decibeis::try_from(18.0).unwrap_or(Decibeis::ZERO));
    let mut limiter = Limiter::new(
        Decibeis::try_from(-1.0).unwrap_or(Decibeis::ZERO),
        Milissegundos::try_from(50.0).unwrap_or(Milissegundos::ZERO),
    );
    ganho.preparar(TaxaAmostragem::HZ_48000, tamanho);
    limiter.preparar(TaxaAmostragem::HZ_48000, tamanho);
    let original = ruido_branco(2, 0.5, BLOCO_PADRAO_AMOSTRAS);
    let mut bloco = original.clone();

    criterio.bench_function("ganho_e_limiter_480_amostras_48khz", |medicao| {
        medicao.iter(|| {
            bloco.copy_from_slice(&original);
            ganho.processar(black_box(&mut bloco));
            limiter.processar(black_box(&mut bloco));
        });
    });
}

fn bloco_filtros(criterio: &mut Criterion) {
    let tamanho = Amostras::new(BLOCO_PADRAO_AMOSTRAS);
    let Ok(corte) = Hertz::try_from(80.0) else {
        return;
    };
    let mut passa_alta = PassaAlta::new(corte, Inclinacao::Db24);
    let mut notch = Notch::new(RedeEletrica::Hz60, Harmonicos::Atenuados);
    passa_alta.preparar(TaxaAmostragem::HZ_48000, tamanho);
    notch.preparar(TaxaAmostragem::HZ_48000, tamanho);
    let original = ruido_branco(3, 0.5, BLOCO_PADRAO_AMOSTRAS);
    let mut bloco = original.clone();

    criterio.bench_function("passa_alta_24db_e_notch_3x_480_amostras_48khz", |medicao| {
        medicao.iter(|| {
            bloco.copy_from_slice(&original);
            passa_alta.processar(black_box(&mut bloco));
            notch.processar(black_box(&mut bloco));
        });
    });
}

/// Noise gate com lookahead de 2 ms e sidechain passa-alta.
fn bloco_gate(criterio: &mut Criterion) {
    let mut gate = Gate::new(ConfiguracaoGate::default());
    gate.preparar(
        TaxaAmostragem::HZ_48000,
        Amostras::new(BLOCO_PADRAO_AMOSTRAS),
    );
    let entrada = ruido_branco(9, 0.1, BLOCO_PADRAO_AMOSTRAS);
    let mut bloco = entrada.clone();
    criterio.bench_function("gate_bloco_480_amostras", |medicao| {
        medicao.iter(|| {
            bloco.copy_from_slice(&entrada);
            gate.processar(black_box(&mut bloco));
        });
    });
}

/// Compressor RMS com joelho (log10 e potência por amostra).
fn bloco_compressor(criterio: &mut Criterion) {
    let mut compressor = Compressor::new(ConfiguracaoCompressor::default());
    compressor.preparar(
        TaxaAmostragem::HZ_48000,
        Amostras::new(BLOCO_PADRAO_AMOSTRAS),
    );
    let entrada = ruido_branco(10, 0.3, BLOCO_PADRAO_AMOSTRAS);
    let mut bloco = entrada.clone();
    criterio.bench_function("compressor_bloco_480_amostras", |medicao| {
        medicao.iter(|| {
            bloco.copy_from_slice(&entrada);
            compressor.processar(black_box(&mut bloco));
        });
    });
}

/// Inferência do DeepFilterNet3 num quadro de 10 ms (roda na thread de IA, não no callback).
fn quadro_supressao_ruido(criterio: &mut Criterion) {
    let Ok(mut modelo) = ModeloRuido::carregar(ForcaSupressao::PADRAO, PosFiltro::Desligado) else {
        return;
    };
    let voz = voz_sintetica(1, TaxaAmostragem::HZ_48000, 48_000);
    let ruido = ruido_branco(4, 0.01, 48_000);
    let entrada: Vec<f32> = voz.iter().zip(&ruido).map(|(v, r)| v + r).collect();
    let mut saida = vec![0.0_f32; QUADRO_MODELO_AMOSTRAS];
    let mut quadros = entrada
        .as_chunks::<QUADRO_MODELO_AMOSTRAS>()
        .0
        .iter()
        .cycle();

    criterio.bench_function("supressao_ruido_dfn3_quadro_480_amostras", |medicao| {
        medicao.iter(|| {
            if let Some(quadro) = quadros.next() {
                let _ = modelo.processar_quadro(black_box(&quadro[..]), black_box(&mut saida));
            }
        });
    });
}

criterion_group!(
    processamento,
    bloco_gate,
    bloco_compressor,
    quadro_supressao_ruido,
    bloco_ganho_unitario,
    bloco_ganho_e_limiter,
    bloco_filtros
);
criterion_main!(processamento);
