//! Cadeia padrão `GanhoEntrada → PassaAlta → Notch → SupressaoRuido → Gate → Equalizador →
//! DeEsser → Compressor → GanhoSaida → Limiter`.
//!
//! Gate, de-esser e compressor ficam ignorados nos testes de ganho e filtros (mudariam os
//! níveis medidos) e têm testes próprios no fim do arquivo. O equalizador fica ativo: as bandas
//! padrão são neutras.

use dsp::testes::{ruido_branco, seno};
use dsp::{
    pico, rms, Amostras, Compensacao, ConfigBanda, Decibeis, EstadoBanda, FatorQ, GanhoLinear,
    Harmonicos, Hertz, Inclinacao, Milissegundos, ModoDeteccao, Razao, RedeEletrica,
    TaxaAmostragem, TipoBanda,
};
use motor::{criar_motor, Bypass, ControleMotor, ErroMotor, Estado, Motor};

const BLOCO: usize = 480;
/// Lookahead do gate (96) + do limiter (72): constante, mesmo com o gate ignorado.
const LATENCIA_CADEIA: usize = 96 + 72;
const INDICE_PASSA_ALTA: usize = 1;
const INDICE_NOTCH: usize = 2;
const INDICE_GATE: usize = 4;
const INDICE_DE_ESSER: usize = 6;
const INDICE_COMPRESSOR: usize = 7;
const INDICE_LIMITER: usize = 9;

#[allow(
    clippy::unwrap_used,
    reason = "auxiliar de teste: falhar aqui é falhar o teste"
)]
fn motor_padrao() -> (Motor, ControleMotor) {
    let (mut motor, mut controle) = criar_motor(TaxaAmostragem::HZ_48000, Amostras::new(BLOCO));
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    for indice in [INDICE_GATE, INDICE_DE_ESSER, INDICE_COMPRESSOR] {
        controle
            .definir_estado_efeito(indice, Estado::Ignorado)
            .unwrap();
    }
    aquecer(&mut motor);
    (motor, controle)
}

/// Dois blocos de silêncio: aplica os estados e conclui os *crossfades* antes de medir.
fn aquecer(motor: &mut Motor) {
    let mut silencio = [0.0_f32; BLOCO];
    for _ in 0..2 {
        motor.processar_bloco(&mut silencio);
        silencio.fill(0.0);
    }
}

fn processar(motor: &mut Motor, sinal: &mut [f32]) {
    for bloco in sinal.chunks_mut(BLOCO) {
        motor.processar_bloco(bloco);
    }
}

#[allow(
    clippy::unwrap_used,
    reason = "auxiliar de teste: falhar aqui é falhar o teste"
)]
fn db(linear: f32) -> f32 {
    Decibeis::from_linear(GanhoLinear::try_from(linear).unwrap()).valor()
}

#[test]
fn seno_a_menos_20_com_mais_6_de_entrada_sai_a_menos_14_sem_o_limiter_atuar() {
    let (mut motor, mut controle) = motor_padrao();
    controle.definir_ganho_entrada(Decibeis::try_from(6.0).unwrap());
    let amplitude = Decibeis::try_from(-20.0).unwrap().to_linear().valor();
    let mut sinal = seno(1_000.0, amplitude, TaxaAmostragem::HZ_48000, 9_600);
    processar(&mut motor, &mut sinal);
    let nivel = db(pico(&sinal[4_800..]));
    assert!((nivel + 14.0).abs() < 0.1, "{nivel}");
    let telemetria = controle.ler_telemetria();
    assert!(telemetria.reducao.limiter_db.abs() < 1e-6);
    assert!((telemetria.latencia_cadeia_ms - 3.5).abs() < 1e-3);
}

#[test]
fn ganho_de_saida_alto_e_segurado_pelo_limiter() {
    let (mut motor, mut controle) = motor_padrao();
    controle.definir_ganho_entrada(Decibeis::try_from(36.0).unwrap());
    controle.definir_ganho_saida(Decibeis::try_from(36.0).unwrap());
    controle.definir_teto_limiter(Decibeis::try_from(-3.0).unwrap());
    let mut sinal = seno(300.0, 0.5, TaxaAmostragem::HZ_48000, 48_000);
    processar(&mut motor, &mut sinal);
    let teto = Decibeis::try_from(-3.0).unwrap().to_linear().valor();
    assert!(pico(&sinal) <= teto, "{} > {teto}", pico(&sinal));
    assert!(controle.ler_telemetria().reducao.limiter_db < -20.0);
}

#[test]
fn bypass_geral_ignora_os_ganhos_mas_mantem_o_limiter() {
    let (mut motor, mut controle) = motor_padrao();
    controle.definir_ganho_entrada(Decibeis::try_from(12.0).unwrap());
    controle.definir_bypass_geral(Bypass::Ligado).unwrap();
    let mut baixo = vec![0.1_f32; 4_800];
    processar(&mut motor, &mut baixo);
    assert!(
        (baixo[4_799] - 0.1).abs() < 1e-6,
        "ganho ignorado: {}",
        baixo[4_799]
    );

    let mut alto = vec![3.0_f32; 4_800];
    processar(&mut motor, &mut alto);
    let teto = Decibeis::try_from(-1.0).unwrap().to_linear().valor();
    assert!(pico(&alto) <= teto);
}

#[test]
fn limiter_nao_pode_ser_desligado() {
    let (_motor, mut controle) = motor_padrao();
    assert!(matches!(
        controle.definir_estado_efeito(INDICE_LIMITER, Estado::Ignorado),
        Err(ErroMotor::EfeitoObrigatorio {
            indice: INDICE_LIMITER
        })
    ));
    controle
        .definir_estado_efeito(INDICE_LIMITER, Estado::Ativo)
        .unwrap();
    controle.definir_estado_efeito(0, Estado::Ignorado).unwrap();
}

#[test]
fn mudar_o_ganho_no_meio_nao_estala() {
    let (mut motor, mut controle) = motor_padrao();
    // Sinal contínuo para medir só a rampa do ganho: o passa-alta cortaria o DC.
    controle
        .definir_estado_efeito(INDICE_PASSA_ALTA, Estado::Ignorado)
        .unwrap();
    aquecer(&mut motor);
    let mut sinal = vec![0.05_f32; 9_600];
    processar(&mut motor, &mut sinal[..4_800]);
    controle.definir_ganho_entrada(Decibeis::try_from(18.0).unwrap());
    processar(&mut motor, &mut sinal[4_800..]);
    let maior_passo = sinal[LATENCIA_CADEIA..]
        .windows(2)
        .map(|par| (par[1] - par[0]).abs())
        .fold(0.0_f32, f32::max);
    // 0,05 × (7,94 − 1) em 960 amostras ≈ 0,00036 por amostra.
    assert!(maior_passo < 0.0005, "{maior_passo}");
}

#[test]
fn release_do_limiter_vem_do_controle() {
    let (mut motor, mut controle) = motor_padrao();
    controle
        .definir_estado_efeito(INDICE_PASSA_ALTA, Estado::Ignorado)
        .unwrap();
    controle.definir_release_limiter(Milissegundos::try_from(10.0).unwrap());
    // Abaixo de 0 dBFS (a proteção de entrada não age) e acima do teto de −1 dBFS.
    let mut alto = vec![0.99_f32; 480];
    processar(&mut motor, &mut alto);
    let mut baixo = vec![0.1_f32; 4_800];
    processar(&mut motor, &mut baixo);
    // Release de 10 ms: 100 ms depois (10 constantes) o ganho já voltou.
    assert!((baixo[4_799] - 0.1).abs() < 1e-4, "{}", baixo[4_799]);
}

fn ganho_em_regime(motor: &mut Motor, frequencia: f32) -> f32 {
    let entrada = seno(frequencia, 0.25, TaxaAmostragem::HZ_48000, 96_000);
    let mut saida = entrada.clone();
    processar(motor, &mut saida);
    db(rms(&saida[72_000..])) - db(rms(&entrada[72_000..]))
}

#[test]
fn passa_alta_ativo_corta_o_ronco_e_preserva_a_voz() {
    let (mut motor, mut controle) = motor_padrao();
    controle.definir_inclinacao_passa_alta(Inclinacao::Db24);
    controle.definir_frequencia_passa_alta(Hertz::try_from(120.0).unwrap());
    assert!(ganho_em_regime(&mut motor, 30.0) < -40.0);
    assert!(ganho_em_regime(&mut motor, 1_000.0).abs() < 0.1);

    controle
        .definir_estado_efeito(INDICE_PASSA_ALTA, Estado::Ignorado)
        .unwrap();
    assert!(ganho_em_regime(&mut motor, 30.0).abs() < 0.1);
}

#[test]
fn notch_comeca_ignorado_e_tira_o_zumbido_quando_ligado() {
    let (mut motor, mut controle) = motor_padrao();
    controle.definir_frequencia_passa_alta(Hertz::try_from(20.0).unwrap());
    assert!(
        ganho_em_regime(&mut motor, 60.0) > -3.5,
        "notch ignorado por padrão"
    );

    controle
        .definir_estado_efeito(INDICE_NOTCH, Estado::Ativo)
        .unwrap();
    assert!(ganho_em_regime(&mut motor, 60.0) < -30.0);
    assert!(ganho_em_regime(&mut motor, 180.0) < -30.0);

    controle.definir_rede_notch(RedeEletrica::Hz50);
    controle.definir_harmonicos_notch(Harmonicos::Desligados);
    assert!(ganho_em_regime(&mut motor, 50.0) < -30.0);
    assert!(ganho_em_regime(&mut motor, 150.0) > -1.0);
}

#[test]
fn gate_silencia_o_ruido_e_deixa_a_voz_passar() {
    let (mut motor, mut controle) = motor_padrao();
    controle
        .definir_estado_efeito(INDICE_GATE, Estado::Ativo)
        .unwrap();
    controle.definir_atenuacao_gate(Decibeis::try_from(-90.0).unwrap());
    // 0,5 s de chiado a −60 dB e 0,5 s de "voz" a −20 dB.
    let chiado = ruido_branco(3, 0.001, 24_000);
    let voz = seno(300.0, 0.1, TaxaAmostragem::HZ_48000, 24_000);
    let mut sinal: Vec<f32> = chiado.into_iter().chain(voz).collect();
    processar(&mut motor, &mut sinal[..24_000]);
    assert!(pico(&sinal[12_000..24_000]) < 1e-6, "chiado passou");
    assert!(!controle.ler_telemetria().voz_ativa);
    assert!(controle.ler_telemetria().reducao.gate_db < -80.0);

    processar(&mut motor, &mut sinal[24_000..]);
    let nivel = db(pico(&sinal[36_000..]));
    assert!((nivel + 20.0).abs() < 0.2, "{nivel}");
    let telemetria = controle.ler_telemetria();
    assert!(telemetria.voz_ativa);
    assert!(telemetria.reducao.gate_db > -0.1);
    // Lookahead de 2 ms do gate + 1,5 ms do limiter.
    assert!((telemetria.latencia_cadeia_ms - 3.5).abs() < 1e-3);
}

#[test]
fn limiar_do_gate_muda_sem_recriar_a_cadeia() {
    let (mut motor, mut controle) = motor_padrao();
    controle
        .definir_estado_efeito(INDICE_GATE, Estado::Ativo)
        .unwrap();
    // Seno a −50 dBFS de pico: abaixo do limiar padrão (−45 dB).
    let mut sinal = seno(300.0, 0.003, TaxaAmostragem::HZ_48000, 48_000);
    processar(&mut motor, &mut sinal[..24_000]);
    assert!(!controle.ler_telemetria().voz_ativa);
    controle.definir_limiar_gate(Decibeis::try_from(-60.0).unwrap());
    processar(&mut motor, &mut sinal[24_000..]);
    assert!(controle.ler_telemetria().voz_ativa);
}

#[test]
fn ligar_e_desligar_o_gate_nao_estala_nem_salta_no_tempo() {
    let (mut motor, mut controle) = motor_padrao();
    let mut sinal = seno(300.0, 0.1, TaxaAmostragem::HZ_48000, 48_000);
    let derivada = |trecho: &[f32]| {
        trecho
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max)
    };
    let limite = derivada(&sinal) * 1.05;
    for (indice, trecho) in sinal.chunks_mut(4_800).enumerate() {
        let estado = if indice % 2 == 0 {
            Estado::Ativo
        } else {
            Estado::Ignorado
        };
        controle.definir_estado_efeito(INDICE_GATE, estado).unwrap();
        processar(&mut motor, trecho);
    }
    let maior = derivada(&sinal[LATENCIA_CADEIA..]);
    assert!(maior <= limite, "{maior} > {limite}");
}

#[test]
fn compressor_na_cadeia_segura_a_voz_alta_e_relata_a_reducao() {
    let (mut motor, mut controle) = motor_padrao();
    controle
        .definir_estado_efeito(INDICE_COMPRESSOR, Estado::Ativo)
        .unwrap();
    controle.definir_curva_compressor(
        Decibeis::try_from(-20.0).unwrap(),
        Razao::try_from(4.0).unwrap(),
        Decibeis::ZERO,
    );
    controle.definir_compensacao_compressor(Compensacao::Manual, Decibeis::ZERO);
    controle.definir_deteccao_compressor(ModoDeteccao::Pico);
    let amplitude = Decibeis::try_from(-8.0).unwrap().to_linear().valor();
    let mut sinal = seno(1_000.0, amplitude, TaxaAmostragem::HZ_48000, 48_000);
    processar(&mut motor, &mut sinal);
    let nivel = db(pico(&sinal[24_000..]));
    assert!((nivel + 17.0).abs() < 0.3, "{nivel}");
    let reducao = controle.ler_telemetria().reducao.compressor_db;
    assert!((reducao + 9.0).abs() < 0.3, "{reducao}");
}

#[test]
fn banda_do_eq_muda_ao_vivo_e_a_curva_bate() {
    let (mut motor, controle) = motor_padrao();
    let sino = ConfigBanda {
        estado: EstadoBanda::Ativa,
        tipo: TipoBanda::Sino,
        frequencia: Hertz::try_from(1_000.0).unwrap(),
        ganho: Decibeis::try_from(6.0).unwrap(),
        q: FatorQ::try_from(1.0).unwrap(),
    };
    controle.definir_banda_eq(2, sino).unwrap();
    assert!(matches!(
        controle.definir_banda_eq(6, sino),
        Err(ErroMotor::BandaInexistente { indice: 6, .. })
    ));
    let mut sinal = seno(1_000.0, 0.05, TaxaAmostragem::HZ_48000, 24_000);
    processar(&mut motor, &mut sinal);
    let ganho = db(pico(&sinal[12_000..])) - db(0.05);
    assert!((ganho - 6.0).abs() < 0.2, "{ganho}");
    let curva = controle.resposta_eq(&[1_000.0]);
    assert!((curva[0].valor() - 6.0).abs() < 0.05);
}

#[test]
fn de_esser_na_cadeia_relata_a_reducao() {
    let (mut motor, mut controle) = motor_padrao();
    controle
        .definir_estado_efeito(INDICE_DE_ESSER, Estado::Ativo)
        .unwrap();
    let mut sinal = seno(7_000.0, 0.25, TaxaAmostragem::HZ_48000, 24_000);
    processar(&mut motor, &mut sinal);
    assert!(controle.ler_telemetria().reducao.de_esser_db < -3.0);
}
