//! Benchmarks de DSP: tempo para processar um bloco de 480 amostras a 48 kHz (10 ms).
//!
//! Orçamento do projeto: a cadeia inteira deve caber em menos de 3 ms por bloco.
//! Cada efeito novo adiciona uma função aqui e a registra em `criterion_group!`.

#![allow(missing_docs, reason = "código gerado pelas macros do criterion")]

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use dsp::testes::{ruido_branco, GanhoUnitario, BLOCO_PADRAO_AMOSTRAS};
use dsp::{Amostras, Processador, TaxaAmostragem};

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

criterion_group!(processamento, bloco_ganho_unitario);
criterion_main!(processamento);
