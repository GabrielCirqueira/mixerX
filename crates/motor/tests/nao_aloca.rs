//! Os callbacks de entrada e saída da ponte não podem tocar no alocador.

use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use dsp::TaxaAmostragem;
use motor::{criar_ponte, ConfigPonte};

#[global_allocator]
static ALOCADOR: AllocDisabler = AllocDisabler;

fn verificar(taxa_mic: TaxaAmostragem, quadros_mic: usize) {
    let (mut entrada, mut saida, estatisticas) =
        criar_ponte(ConfigPonte::new(taxa_mic, TaxaAmostragem::HZ_48000));
    let bloco_mic = vec![0.2_f32; quadros_mic];
    let mut bloco_saida = vec![0.0_f32; 480];
    let pedaco_irregular = vec![0.2_f32; 1_700];

    assert_no_alloc(|| {
        for volta in 0..2_000 {
            entrada.receber(&bloco_mic, |bloco| {
                for amostra in bloco.iter_mut() {
                    *amostra *= 0.5;
                }
            });
            if volta % 50 == 0 {
                entrada.receber(&pedaco_irregular, |_| {});
            }
            saida.preencher(&mut bloco_saida);
        }
        let _ = estatisticas.retrato();
    });
}

#[test]
fn callbacks_nao_alocam_com_mic_a_48khz() {
    verificar(TaxaAmostragem::HZ_48000, 480);
}

#[test]
fn callbacks_nao_alocam_com_mic_a_44_1khz() {
    verificar(TaxaAmostragem::HZ_44100, 441);
}
