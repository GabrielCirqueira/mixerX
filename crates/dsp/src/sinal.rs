//! Utilitários matemáticos puros e livres de alocação sobre blocos de amostras `&[f32]`.

use crate::unidades::{Milissegundos, TaxaAmostragem};

/// Retorna a amplitude absoluta máxima (`|x|`) presente no bloco, ou `0.0` se vazio.
#[must_use]
pub fn pico(bloco: &[f32]) -> f32 {
    bloco
        .iter()
        .fold(0.0_f32, |maximo, &amostra| maximo.max(amostra.abs()))
}

/// Calcula o valor eficaz (*Root Mean Square*) do bloco, ou `0.0` se vazio.
///
/// A soma dos quadrados é acumulada em `f64` para evitar estouro intermediário
/// e perda de precisão em blocos longos, sem qualquer alocação.
#[must_use]
pub fn rms(bloco: &[f32]) -> f32 {
    if bloco.is_empty() {
        return 0.0;
    }
    let soma_quadrados: f64 = bloco
        .iter()
        .map(|&amostra| {
            let valor = f64::from(amostra);
            valor * valor
        })
        .sum();
    (soma_quadrados / (bloco.len() as f64)).sqrt() as f32
}

/// Verifica se todas as amostras do bloco são números finitos (sem `NaN` nem `±inf`).
#[must_use]
pub fn e_finito(bloco: &[f32]) -> bool {
    bloco.iter().copied().all(f32::is_finite)
}

/// Substitui amostras não finitas (`NaN` ou `±inf`) por `0.0` no lugar.
///
/// Retorna a quantidade de amostras que precisaram ser saneadas.
pub fn sanear(bloco: &mut [f32]) -> usize {
    let mut saneados = 0;
    for amostra in bloco {
        if !amostra.is_finite() {
            *amostra = 0.0;
            saneados += 1;
        }
    }
    saneados
}

/// Calcula o coeficiente exponencial de um polo para ataque, release ou suavização.
///
/// Utiliza a fórmula clássica de constante de tempo RC discreta:
/// `exp(-1.0 / (tempo_segundos * taxa_hz))`.
///
/// Para `tempo == 0.0` ms, retorna `0.0` (resposta instantânea em uma amostra).
#[must_use]
pub fn coeficiente_suavizacao(tempo: Milissegundos, taxa: TaxaAmostragem) -> f32 {
    let amostras_constante = tempo.as_segundos() * taxa.as_f32();
    if amostras_constante <= 0.0 {
        return 0.0;
    }
    (-1.0 / amostras_constante).exp()
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn pico_e_rms_tratam_bloco_vazio_e_sinais_conhecidos() {
        assert!(pico(&[]).abs() < f32::EPSILON);
        assert!(rms(&[]).abs() < f32::EPSILON);

        let dc = [0.5_f32, -0.5, 0.5, -0.5];
        assert!((pico(&dc) - 0.5).abs() < 1.0e-6);
        assert!((rms(&dc) - 0.5).abs() < 1.0e-6);

        // Um ciclo inteiro de senoide de amplitude 1.0 tem RMS teórico = 1 / sqrt(2).
        let n = 4_800_usize;
        let senoide: Vec<f32> = (0..n)
            .map(|i| (2.0 * PI * (i as f32) / (n as f32)).sin())
            .collect();
        assert!((pico(&senoide) - 1.0).abs() < 1.0e-4);
        let rms_esperado = 1.0 / 2.0_f32.sqrt();
        assert!((rms(&senoide) - rms_esperado).abs() < 1.0e-4);
    }

    #[test]
    fn e_finito_e_sanear_detectam_e_limpam_anomalias() {
        let limpo = [0.0_f32, -1.0, 0.75, 1.0e-20];
        assert!(e_finito(&limpo));

        let mut hostil = [0.25_f32, f32::NAN, -0.5, f32::INFINITY, f32::NEG_INFINITY];
        assert!(!e_finito(&hostil));

        let corrigidos = sanear(&mut hostil);
        assert_eq!(corrigidos, 3);
        assert!(e_finito(&hostil));
        assert_eq!(hostil, [0.25_f32, 0.0, -0.5, 0.0, 0.0]);
        assert_eq!(sanear(&mut hostil), 0);
    }

    #[test]
    fn coeficiente_suavizacao_respeita_zero_e_constante_de_tempo_rc() {
        let taxa = TaxaAmostragem::HZ_48000;
        assert!(coeficiente_suavizacao(Milissegundos::ZERO, taxa).abs() < f32::EPSILON);

        let dez_ms = Milissegundos::try_from(10.0).unwrap();
        let coef = coeficiente_suavizacao(dez_ms, taxa);
        // Após N = 480 amostras (1 constante de tempo = 10 ms a 48 kHz), coef^480 == exp(-1).
        let decaimento = coef.powi(480);
        let esperado = (-1.0_f32).exp();
        assert!((decaimento - esperado).abs() < 1.0e-4);
    }

    proptest! {
        #[test]
        fn proptest_utilitarios_sinal_nunca_produzem_nan_para_entradas_finitas(
            amostras in vec(-1.0e10_f32..=1.0e10_f32, 0..512),
            tempo_ms in 0.0_f32..=10_000.0_f32,
        ) {
            let valor_pico = pico(&amostras);
            let valor_rms = rms(&amostras);
            prop_assert!(valor_pico.is_finite());
            prop_assert!(valor_rms.is_finite());
            prop_assert!(valor_rms <= valor_pico + 1.0e-4);
            prop_assert!(e_finito(&amostras));

            let tempo = Milissegundos::try_from(tempo_ms).unwrap();
            let coef = coeficiente_suavizacao(tempo, TaxaAmostragem::HZ_48000);
            prop_assert!(coef.is_finite());
            prop_assert!((0.0..=1.0).contains(&coef));
        }
    }
}
