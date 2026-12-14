//! Presets aplicados ao motor: parâmetros, estados, troca sem estalo e lookahead.

use dsp::testes::seno;
use dsp::{Amostras, Compensacao, TaxaAmostragem};
use motor::{criar_motor, posicao, ControleMotor, Motor};
use presets::{presets_de_fabrica, Preset, TipoBandaConfig};

const BLOCO: usize = 480;
const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

fn processar(motor: &mut Motor, sinal: &mut [f32]) {
    for bloco in sinal.chunks_mut(BLOCO) {
        motor.processar_bloco(bloco);
    }
}

fn novo() -> (Motor, ControleMotor) {
    criar_motor(TAXA, Amostras::new(BLOCO))
}

fn maior_passo(sinal: &[f32]) -> f32 {
    sinal
        .windows(2)
        .map(|par| (par[1] - par[0]).abs())
        .fold(0.0_f32, f32::max)
}

#[test]
fn preset_de_fabrica_grava_os_parametros() {
    let (mut motor, mut controle) = novo();
    let discord = presets_de_fabrica().remove(1);
    controle.aplicar_preset(&discord).unwrap();
    let parametros = controle.parametros();
    assert!((parametros.ruido().forca().ler().valor() - 50.0).abs() < 1e-6);
    assert!((parametros.gate().hold().ler().valor() - 250.0).abs() < 1e-6);
    let banda = parametros.eq().banda(2).unwrap().configuracao();
    assert!((banda.ganho.valor() - 3.0).abs() < 1e-6);
    assert_eq!(
        parametros.compressor().compensacao().ler(),
        Compensacao::Automatica
    );
    let mut sinal = seno(300.0, 0.1, TAXA, 9_600);
    processar(&mut motor, &mut sinal);
    assert!(sinal.iter().all(|amostra| amostra.is_finite()));
}

#[test]
fn todos_os_presets_de_fabrica_tocam_sem_problema() {
    let (mut motor, mut controle) = novo();
    for preset in presets_de_fabrica() {
        controle.aplicar_preset(&preset).unwrap();
        let mut sinal = seno(220.0, 0.2, TAXA, 4_800);
        processar(&mut motor, &mut sinal);
        assert!(sinal
            .iter()
            .all(|amostra| amostra.is_finite() && amostra.abs() <= 1.0));
        assert_eq!(controle.ler_telemetria().efeitos_isolados, 0);
    }
}

/// Preset bem diferente do "Padrão": EQ forte em 300 Hz, sem gate e sem compressor.
fn preset_diferente() -> Preset {
    let mut preset = Preset::novo("Diferente");
    preset.efeitos.gate.ativo = false;
    preset.efeitos.compressor.ativo = false;
    preset.efeitos.passa_alta.inclinacao_db_por_oitava = 12;
    preset.efeitos.eq.bandas[1].tipo = TipoBandaConfig::Sino;
    preset.efeitos.eq.bandas[1].frequencia_hz = 300.0;
    preset.efeitos.eq.bandas[1].ganho_db = 9.0;
    preset.efeitos.ganho_saida.ganho_db = -3.0;
    preset
}

#[test]
fn trocar_de_preset_durante_o_audio_nao_estala() {
    let (mut motor, mut controle) = novo();
    let padrao = presets::preset_padrao();
    let diferente = preset_diferente();
    controle.aplicar_preset(&padrao).unwrap();
    let mut sinal = seno(300.0, 0.1, TAXA, 48_000 * 3);
    let (primeiro, resto) = sinal.split_at_mut(48_000);
    processar(&mut motor, primeiro);
    controle.aplicar_preset(&diferente).unwrap();
    let (segundo, terceiro) = resto.split_at_mut(48_000);
    processar(&mut motor, segundo);
    controle.aplicar_preset(&padrao).unwrap();
    processar(&mut motor, terceiro);

    // Regime de cada preset (longe das trocas) e o pior passo em todo o sinal.
    let regime = maior_passo(&sinal[24_000..47_000]).max(maior_passo(&sinal[72_000..95_000]));
    let pior = maior_passo(&sinal[4_800..]);
    assert!(pior <= regime * 1.1, "pior passo {pior} × regime {regime}");
}

#[test]
fn trocar_o_lookahead_do_gate_remonta_a_cadeia() {
    let (mut motor, mut controle) = novo();
    let mut preset = Preset::novo("Com lookahead");
    controle.aplicar_preset(&preset).unwrap();
    let mut bloco = vec![0.0_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!((controle.ler_telemetria().latencia_cadeia_ms - 3.5).abs() < 1e-3);

    preset.efeitos.gate.lookahead_ms = 0.0;
    controle.aplicar_preset(&preset).unwrap();
    motor.processar_bloco(&mut bloco);
    assert!((controle.ler_telemetria().latencia_cadeia_ms - 1.5).abs() < 1e-3);
    // O limiter continua obrigatório na cadeia montada pelo preset.
    assert!(controle
        .definir_estado_efeito(posicao::LIMITER, motor::Estado::Ignorado)
        .is_err());
}

#[test]
fn recriar_o_motor_mantem_parametros_e_volta_a_tocar_o_preset() {
    let (mut antigo, mut controle) = novo();
    let mut preset = Preset::novo("Reabrir");
    preset.efeitos.ganho_saida.ganho_db = -6.0;
    controle.aplicar_preset(&preset).unwrap();
    let mut bloco = seno(300.0, 0.1, TAXA, BLOCO);
    antigo.processar_bloco(&mut bloco);
    drop(antigo);

    let mut motor = controle.recriar_motor();
    assert!((controle.parametros().ganho_saida().ler().valor() + 6.0).abs() < 1e-6);
    controle.aplicar_preset(&preset).unwrap();
    let mut sinal = seno(300.0, 0.1, TAXA, 9_600);
    processar(&mut motor, &mut sinal);
    let telemetria = controle.ler_telemetria();
    assert!(telemetria.blocos_processados >= 20);
    assert!((telemetria.latencia_cadeia_ms - 3.5).abs() < 1e-3);
}
