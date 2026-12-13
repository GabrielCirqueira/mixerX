//! Teste-modelo de não alocação: `processar` nunca pode tocar no alocador global.
//!
//! O `AllocDisabler` aborta o processo se houver alocação ou liberação dentro de
//! `assert_no_alloc`, então uma violação derruba o teste na hora.
//! Para cobrir um efeito novo, adicione uma linha em [`todos_os_efeitos_nao_alocam`].

use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use dsp::testes::{bloco_hostil, ruido_branco, GanhoUnitario, BLOCO_PADRAO_AMOSTRAS};
use dsp::{Amostras, Processador, TaxaAmostragem};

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
}
