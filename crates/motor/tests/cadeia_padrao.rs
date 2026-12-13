//! Cadeia padrão `GanhoEntrada → GanhoSaida → Limiter` ligada aos parâmetros do controle.

use dsp::testes::seno;
use dsp::{pico, Amostras, Decibeis, GanhoLinear, Milissegundos, TaxaAmostragem};
use motor::{criar_motor, Bypass, ControleMotor, ErroMotor, Estado, Motor};

const BLOCO: usize = 480;
const LATENCIA_LIMITER: usize = 72;

#[allow(
    clippy::unwrap_used,
    reason = "auxiliar de teste: falhar aqui é falhar o teste"
)]
fn motor_padrao() -> (Motor, ControleMotor) {
    let (motor, mut controle) = criar_motor(TaxaAmostragem::HZ_48000, Amostras::new(BLOCO));
    controle
        .substituir_cadeia(controle.cadeia_padrao())
        .unwrap();
    (motor, controle)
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
    assert!((telemetria.latencia_cadeia_ms - 1.5).abs() < 1e-3);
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
        controle.definir_estado_efeito(2, Estado::Ignorado),
        Err(ErroMotor::EfeitoObrigatorio { indice: 2 })
    ));
    controle.definir_estado_efeito(2, Estado::Ativo).unwrap();
    controle.definir_estado_efeito(0, Estado::Ignorado).unwrap();
}

#[test]
fn mudar_o_ganho_no_meio_nao_estala() {
    let (mut motor, controle) = motor_padrao();
    let mut sinal = vec![0.05_f32; 9_600];
    processar(&mut motor, &mut sinal[..4_800]);
    controle.definir_ganho_entrada(Decibeis::try_from(18.0).unwrap());
    processar(&mut motor, &mut sinal[4_800..]);
    let maior_passo = sinal[LATENCIA_LIMITER..]
        .windows(2)
        .map(|par| (par[1] - par[0]).abs())
        .fold(0.0_f32, f32::max);
    // 0,05 × (7,94 − 1) em 960 amostras ≈ 0,00036 por amostra.
    assert!(maior_passo < 0.0005, "{maior_passo}");
}

#[test]
fn release_do_limiter_vem_do_controle() {
    let (mut motor, controle) = motor_padrao();
    controle.definir_release_limiter(Milissegundos::try_from(10.0).unwrap());
    let mut alto = vec![3.0_f32; 480];
    processar(&mut motor, &mut alto);
    let mut baixo = vec![0.1_f32; 4_800];
    processar(&mut motor, &mut baixo);
    // Release de 10 ms: 100 ms depois (10 constantes) o ganho já voltou.
    assert!((baixo[4_799] - 0.1).abs() < 1e-4, "{}", baixo[4_799]);
}
