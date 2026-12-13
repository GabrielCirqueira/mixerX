//! Teste-modelo de não alocação: `processar` nunca pode tocar no alocador global.
//!
//! O `AllocDisabler` aborta o processo se houver alocação ou liberação dentro de
//! `assert_no_alloc`, então uma violação derruba o teste na hora.
//! Para cobrir um efeito novo, adicione uma linha em [`todos_os_efeitos_nao_alocam`].

use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use dsp::testes::{bloco_hostil, ruido_branco, GanhoUnitario, BLOCO_PADRAO_AMOSTRAS};
use dsp::{
    Amostras, Decibeis, Ganho, Harmonicos, Hertz, Inclinacao, Limiter, Milissegundos, Notch,
    PassaAlta, Processador, RedeEletrica, TaxaAmostragem,
};

#[global_allocator]
static ALOCADOR: AllocDisabler = AllocDisabler;

/// Prepara o processador (pode alocar) e roda `processar` dentro de `assert_no_alloc`.
fn verificar_nao_aloca<P: Processador>(mut processador: P) {
    processador.preparar(
        TaxaAmostragem::HZ_48000,
        Amostras::new(BLOCO_PADRAO_AMOSTRAS),
    );
    let mut normal = ruido_branco(3, 0.5, BLOCO_PADRAO_AMOSTRAS);
    let mut hostil = bloco_hostil();

    assert_no_alloc(|| {
        processador.processar(&mut normal);
        processador.processar(&mut hostil);
        processador.resetar();
        processador.processar(&mut normal);
    });
}

#[test]
fn todos_os_efeitos_nao_alocam() {
    verificar_nao_aloca(GanhoUnitario);
    let mut ganho = Ganho::new(Decibeis::ZERO);
    ganho.definir(Decibeis::try_from(12.0).unwrap());
    verificar_nao_aloca(ganho);
    verificar_nao_aloca(Limiter::new(
        Decibeis::try_from(-1.0).unwrap(),
        Milissegundos::try_from(50.0).unwrap(),
    ));
    let mut passa_alta = PassaAlta::new(Hertz::try_from(80.0).unwrap(), Inclinacao::Db24);
    passa_alta.definir_frequencia(Hertz::try_from(250.0).unwrap());
    verificar_nao_aloca(passa_alta);
    let mut notch = Notch::new(RedeEletrica::Hz60, Harmonicos::Atenuados);
    notch.definir_rede(RedeEletrica::Hz50);
    verificar_nao_aloca(notch);
}
