//! Passthrough com dispositivos simulados: relógios independentes, deriva e taxas diferentes.

use std::f64::consts::TAU;

use dsp::{Amostras, TaxaAmostragem};
use motor::{criar_ponte, ConfigPonte, LadoEntrada, LadoSaida, RetratoPonte};

/// Um dispositivo simulado que dispara um callback de `quadros` a cada período do seu relógio.
struct Relogio {
    quadros: usize,
    periodo_s: f64,
    proximo_s: f64,
}

impl Relogio {
    fn new(taxa: TaxaAmostragem, deriva_ppm: f64, defasagem_s: f64) -> Self {
        let quadros = taxa.valor() as usize / 100;
        let taxa_real = f64::from(taxa.valor()) * (1.0 + deriva_ppm * 1e-6);
        Self {
            quadros,
            periodo_s: quadros as f64 / taxa_real,
            proximo_s: defasagem_s,
        }
    }
}

struct Resultado {
    saida: Vec<f32>,
    niveis_apos_aquecimento: Vec<f32>,
    retrato_aquecido: RetratoPonte,
    retrato_final: RetratoPonte,
}

/// Roda a ponte com um seno de 1 kHz no microfone por `segundos` de tempo simulado.
fn simular(
    (taxa_mic, deriva_mic_ppm): (TaxaAmostragem, f64),
    (taxa_saida, deriva_saida_ppm): (TaxaAmostragem, f64),
    segundos: f64,
    aquecimento_s: f64,
) -> Resultado {
    let (mut entrada, mut saida, estatisticas) =
        criar_ponte(ConfigPonte::new(taxa_mic, taxa_saida));
    let mut mic = Relogio::new(taxa_mic, deriva_mic_ppm, 0.0);
    let mut cabo = Relogio::new(taxa_saida, deriva_saida_ppm, 0.0037);
    let passo_fase = TAU * 1_000.0 / f64::from(taxa_mic.valor());
    let mut indice_mic = 0_usize;
    let mut buffer_mic = vec![0.0_f32; mic.quadros];
    let mut buffer_saida = vec![0.0_f32; cabo.quadros];
    let mut resultado = Resultado {
        saida: Vec::new(),
        niveis_apos_aquecimento: Vec::new(),
        retrato_aquecido: estatisticas.retrato(),
        retrato_final: estatisticas.retrato(),
    };
    let mut aquecido = false;

    while mic.proximo_s.min(cabo.proximo_s) < segundos {
        if mic.proximo_s <= cabo.proximo_s {
            for amostra in &mut buffer_mic {
                *amostra = (0.5 * (passo_fase * indice_mic as f64).sin()) as f32;
                indice_mic += 1;
            }
            receber(&mut entrada, &buffer_mic);
            mic.proximo_s += mic.periodo_s;
            continue;
        }
        tocar(&mut saida, &mut buffer_saida);
        cabo.proximo_s += cabo.periodo_s;
        if cabo.proximo_s >= aquecimento_s {
            if !aquecido {
                aquecido = true;
                resultado.retrato_aquecido = estatisticas.retrato();
            }
            resultado.saida.extend_from_slice(&buffer_saida);
            resultado
                .niveis_apos_aquecimento
                .push(estatisticas.retrato().nivel_medio_amostras);
        }
    }
    resultado.retrato_final = estatisticas.retrato();
    resultado
}

fn receber(entrada: &mut LadoEntrada, bloco: &[f32]) {
    entrada.receber(bloco, |_| {});
}

fn tocar(saida: &mut LadoSaida, bloco: &mut [f32]) {
    saida.preencher(bloco);
}

fn assert_estavel(resultado: &Resultado) {
    let underruns = resultado.retrato_final.underruns - resultado.retrato_aquecido.underruns;
    let overruns = resultado.retrato_final.overruns - resultado.retrato_aquecido.overruns;
    assert_eq!(underruns, 0, "underruns depois do aquecimento");
    assert_eq!(overruns, 0, "overruns depois do aquecimento");
    let minimo = resultado
        .niveis_apos_aquecimento
        .iter()
        .copied()
        .fold(f32::MAX, f32::min);
    let maximo = resultado
        .niveis_apos_aquecimento
        .iter()
        .copied()
        .fold(f32::MIN, f32::max);
    assert!(
        minimo > 600.0 && maximo < 1_700.0,
        "nível do ring oscilou: {minimo}..{maximo}"
    );
    let latencia = resultado.retrato_final.latencia_estimada.valor();
    assert!(latencia < 50.0, "latência estimada {latencia} ms");
}

#[test]
fn dez_minutos_a_48khz_com_deriva_positiva_ficam_estaveis() {
    let resultado = simular(
        (TaxaAmostragem::HZ_48000, 120.0),
        (TaxaAmostragem::HZ_48000, -80.0),
        600.0,
        60.0,
    );
    assert_estavel(&resultado);
}

#[test]
fn dez_minutos_a_48khz_com_deriva_negativa_ficam_estaveis() {
    let resultado = simular(
        (TaxaAmostragem::HZ_48000, -90.0),
        (TaxaAmostragem::HZ_48000, 110.0),
        600.0,
        60.0,
    );
    assert_estavel(&resultado);
}

#[test]
fn dez_minutos_com_mic_a_44_1khz_e_deriva_positiva_ficam_estaveis() {
    let resultado = simular(
        (TaxaAmostragem::HZ_44100, 200.0),
        (TaxaAmostragem::HZ_48000, -50.0),
        600.0,
        60.0,
    );
    assert_estavel(&resultado);
}

#[test]
fn dez_minutos_com_mic_a_44_1khz_e_deriva_negativa_ficam_estaveis() {
    let resultado = simular(
        (TaxaAmostragem::HZ_44100, -150.0),
        (TaxaAmostragem::HZ_48000, 60.0),
        600.0,
        60.0,
    );
    assert_estavel(&resultado);
}

#[test]
fn seno_atravessa_a_ponte_sem_estalo_e_na_frequencia_certa() {
    let resultado = simular(
        (TaxaAmostragem::HZ_44100, 100.0),
        (TaxaAmostragem::HZ_48000, 0.0),
        40.0,
        30.0,
    );
    let saida = &resultado.saida;
    let maior_salto = saida
        .windows(2)
        .map(|par| (par[1] - par[0]).abs())
        .fold(0.0_f32, f32::max);
    // Derivada máxima de 0,5·sen(2π·1000·t) a 48 kHz ≈ 0,0654 por amostra.
    assert!(maior_salto < 0.075, "salto de {maior_salto} indica estalo");

    let pico = saida
        .iter()
        .fold(0.0_f32, |maior, amostra| maior.max(amostra.abs()));
    assert!((pico - 0.5).abs() < 0.01, "pico {pico}");

    let segundos = saida.len() as f64 / 48_000.0;
    let cruzamentos = saida
        .windows(2)
        .filter(|par| par[0] < 0.0 && par[1] >= 0.0)
        .count();
    let frequencia = cruzamentos as f64 / segundos;
    assert!((frequencia - 1_000.1).abs() < 0.5, "{frequencia} Hz");
}

#[test]
fn faltar_amostra_toca_silencio_e_conta_underrun() {
    let mut config = ConfigPonte::new(TaxaAmostragem::HZ_48000, TaxaAmostragem::HZ_48000);
    config.pre_enchimento = Amostras::new(480);
    let (mut entrada, mut saida, estatisticas) = criar_ponte(config);

    let mut bloco = vec![1.0_f32; 480];
    saida.preencher(&mut bloco);
    assert!(
        bloco.iter().all(|&amostra| amostra == 0.0),
        "pré-enchimento toca silêncio"
    );
    assert_eq!(estatisticas.retrato().underruns, 0);

    entrada.receber(&[0.25; 480], |_| {});
    let mut grande = vec![1.0_f32; 960];
    saida.preencher(&mut grande);
    assert_eq!(estatisticas.retrato().underruns, 1);
    assert!(grande
        .iter()
        .all(|amostra| amostra.is_finite() && amostra.abs() <= 0.25));
    assert!(grande[900..].iter().all(|&amostra| amostra == 0.0));
}

#[test]
fn ring_cheio_descarta_o_bloco_e_conta_overrun() {
    let (mut entrada, _saida, estatisticas) = criar_ponte(ConfigPonte::new(
        TaxaAmostragem::HZ_48000,
        TaxaAmostragem::HZ_48000,
    ));
    for _ in 0..10 {
        entrada.receber(&[0.1; 480], |_| {});
    }
    assert_eq!(estatisticas.retrato().overruns, 2);
}

#[test]
fn processar_recebe_blocos_de_480_a_48khz_mesmo_com_mic_a_44_1khz() {
    let (mut entrada, _saida, _) = criar_ponte(ConfigPonte::new(
        TaxaAmostragem::HZ_44100,
        TaxaAmostragem::HZ_48000,
    ));
    let mut tamanhos = Vec::new();
    for tamanho in [100, 441, 37, 1_500, 441] {
        entrada.receber(&vec![0.1; tamanho], |bloco| tamanhos.push(bloco.len()));
    }
    let total_esperado = (100 + 441 + 37 + 1_500 + 441) * 48_000 / 44_100 / 480;
    assert!(tamanhos.iter().all(|&tamanho| tamanho == 480));
    assert!(tamanhos.len().abs_diff(total_esperado) <= 1, "{tamanhos:?}");
}

/// Microfone Realtek de fábrica: 96 kHz. Antes a taxa virava 48 kHz no caminho, a ponte
/// recebia o dobro de amostras e descartava metade (voz robótica e picotada).
#[test]
fn mic_a_96khz_fica_estavel_e_mantem_o_seno() {
    let taxa_96 = TaxaAmostragem::try_from(96_000).unwrap();
    let resultado = simular(
        (taxa_96, 60.0),
        (TaxaAmostragem::HZ_48000, -40.0),
        120.0,
        20.0,
    );
    assert_estavel(&resultado);
    let saida = &resultado.saida;
    let rms = (saida.iter().map(|a| a * a).sum::<f32>() / saida.len() as f32).sqrt();
    assert!(
        (rms - 0.5 / 2.0_f32.sqrt()).abs() < 0.02,
        "o seno de 1 kHz devia passar inteiro pelo anti-aliasing: rms {rms}"
    );
    let cruzamentos = saida
        .windows(2)
        .filter(|par| par[0] <= 0.0 && par[1] > 0.0)
        .count() as f32;
    let segundos = saida.len() as f32 / 48_000.0;
    assert!(
        (cruzamentos / segundos - 1_000.0).abs() < 5.0,
        "frequência mudou: {} Hz",
        cruzamentos / segundos
    );
}
