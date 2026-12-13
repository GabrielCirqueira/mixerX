//! Benchmarks de DSP: tempo para processar um bloco de 480 amostras a 48 kHz (10 ms).
//!
//! Orçamento do projeto: a cadeia inteira deve caber em menos de 3 ms por bloco.
//! Cada efeito novo adiciona uma função aqui e a registra em `criterion_group!`.

#![allow(missing_docs, reason = "código gerado pelas macros do criterion")]

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use dsp::testes::{ruido_branco, GanhoUnitario, BLOCO_PADRAO_AMOSTRAS};
use dsp::{Amostras, Decibeis, Ganho, Limiter, Milissegundos, Processador, TaxaAmostragem};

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

criterion_group!(processamento, bloco_ganho_unitario, bloco_ganho_e_limiter);
criterion_main!(processamento);
