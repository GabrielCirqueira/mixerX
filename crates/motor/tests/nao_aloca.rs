//! Os callbacks de entrada e saída da ponte não podem tocar no alocador.

use std::thread::sleep;
use std::time::Duration;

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

/// Fator simples para os testes do motor.
struct Fator(f32);

impl dsp::Processador for Fator {
    fn preparar(&mut self, _taxa: TaxaAmostragem, _bloco: dsp::Amostras) {}
    fn processar(&mut self, bloco: &mut [f32]) {
        for amostra in bloco {
            *amostra *= self.0;
        }
    }
    fn resetar(&mut self) {}
}

fn cadeia(fator: f32) -> motor::CadeiaMontada {
    motor::CadeiaMontada::new()
        .com(
            motor::Efeito::Teste(Box::new(Fator(fator))),
            motor::Estado::Ativo,
        )
        .com(
            motor::Efeito::Teste(Box::new(Fator(1.0))),
            motor::Estado::Ativo,
        )
        .com(
            motor::Efeito::Teste(Box::new(Fator(1.0))),
            motor::Estado::Ativo,
        )
}

#[test]
fn processar_bloco_com_tres_efeitos_nao_aloca() {
    let (mut motor, mut controle) =
        motor::criar_motor(TaxaAmostragem::HZ_48000, dsp::Amostras::new(480));
    controle.substituir_cadeia(cadeia(0.5)).unwrap();
    let mut bloco = vec![0.3_f32; 480];
    assert_no_alloc(|| {
        for _ in 0..1_000 {
            motor.processar_bloco(&mut bloco);
        }
    });
}

#[test]
fn dez_mil_trocas_de_cadeia_sem_alocar_e_sem_perder_bloco() {
    let (mut motor, mut controle) =
        motor::criar_motor(TaxaAmostragem::HZ_48000, dsp::Amostras::new(480));
    let mut bloco = vec![0.0_f32; 480];
    for troca in 0..10_000_u32 {
        let fator = (troca % 7 + 1) as f32;
        controle.substituir_cadeia(cadeia(fator)).unwrap();
        bloco.fill(0.01);
        assert_no_alloc(|| motor.processar_bloco(&mut bloco));
        assert!(
            (bloco[0] - 0.01 * fator).abs() < 1e-6,
            "troca {troca}: bloco processado pela cadeia nova"
        );
        controle.liberar_descarte();
    }
    assert_eq!(controle.ler_telemetria().blocos_processados, 10_000);
}

#[test]
fn cadeia_padrao_nao_aloca_nem_mudando_parametros() {
    let (mut motor, mut controle) =
        motor::criar_motor(TaxaAmostragem::HZ_48000, dsp::Amostras::new(480));
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    let mut bloco = vec![0.3_f32; 480];
    for passo in 0..200_u8 {
        controle.definir_ganho_entrada(dsp::Decibeis::try_from(f32::from(passo % 30)).unwrap());
        controle.definir_teto_limiter(dsp::Decibeis::try_from(-f32::from(passo % 12)).unwrap());
        controle.definir_release_limiter(
            dsp::Milissegundos::try_from(10.0 + f32::from(passo)).unwrap(),
        );
        bloco.fill(0.3);
        assert_no_alloc(|| motor.processar_bloco(&mut bloco));
    }
}

#[test]
fn cadeia_com_supressao_de_ruido_nao_aloca_no_callback() {
    let (mut motor, mut controle) =
        motor::criar_motor(TaxaAmostragem::HZ_48000, dsp::Amostras::new(480));
    controle.iniciar_supressao_ruido().unwrap();
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    let mut bloco = vec![0.0_f32; 480];
    // A thread de IA aloca à vontade; o callback (esta thread) não pode.
    for passo in 0..300_u16 {
        bloco.fill(if passo % 2 == 0 { 0.2 } else { -0.2 });
        assert_no_alloc(|| motor.processar_bloco(&mut bloco));
        sleep(Duration::from_millis(1));
    }
    assert!(controle.ler_telemetria().quadros_ia_processados > 0);
}
