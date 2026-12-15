use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use dsp::{Amostras, TaxaAmostragem};
use motor::{criar_motor_saida, criar_ponte_estereo, AjusteSaida};

#[global_allocator]
static ALOCADOR: AllocDisabler = AllocDisabler;

fn ajuste_pesado() -> AjusteSaida {
    let mut ajuste = AjusteSaida::default();
    ajuste.efeitos.volume_extra.ganho_db = 12.0;
    ajuste.efeitos.graves.ganho_db = 8.0;
    ajuste.efeitos.graves.pegada_pct = 60.0;
    ajuste.efeitos.compressor.ativo = true;
    ajuste.efeitos.estourado.ativo = true;
    ajuste.efeitos.espacial.largura_pct = 150.0;
    ajuste.efeitos.eq.bandas[2].ganho_db = 6.0;
    ajuste
}

#[test]
fn motor_e_ponte_estereo_nao_alocam_no_callback_mesmo_trocando_de_perfil() {
    let (mut capturar, mut tocar, _estatisticas) =
        criar_ponte_estereo(TaxaAmostragem::HZ_44100, TaxaAmostragem::HZ_48000);
    let (mut motor, mut controle) = criar_motor_saida(TaxaAmostragem::HZ_48000, Amostras::new(480));
    let captura_e = vec![0.2_f32; 441];
    let captura_d = vec![-0.1_f32; 441];
    let mut fone_e = vec![0.0_f32; 480];
    let mut fone_d = vec![0.0_f32; 480];
    let pesado = ajuste_pesado();

    assert_no_alloc(|| {
        for volta in 0..2_000 {
            if volta % 100 == 0 {
                controle.aplicar(if volta % 200 == 0 {
                    pesado
                } else {
                    AjusteSaida::default()
                });
            }
            capturar.receber(&captura_e, &captura_d);
            tocar.preencher(&mut fone_e, &mut fone_d);
            motor.processar_bloco(&mut fone_e, &mut fone_d);
        }
        let _ = controle.ler_telemetria();
    });
}
