//! Curva estática de compressão com joelho quadrático.
//!
//! Fórmula de D. Giannoulis, M. Massberg e J. D. Reiss, "Digital Dynamic Range Compressor
//! Design — A Tutorial and Analysis", J. Audio Eng. Soc. 60(6), 2012, eq. (4):
//!
//! ```text
//! y = x                                         se 2(x − T) < −W
//! y = x + (1/R − 1)(x − T + W/2)² / (2W)        se 2|x − T| ≤ W
//! y = T + (x − T)/R                             se 2(x − T) > W
//! ```
//!
//! com `x` e `y` em dB, `T` o limiar, `R` a razão e `W` a largura do joelho.

use crate::erro::ErroDsp;

/// Razão mínima (1:1 = sem compressão).
pub const RAZAO_MINIMA: f32 = 1.0;
/// Razão máxima (20:1, quase um limiter).
pub const RAZAO_MAXIMA: f32 = 20.0;

/// Razão de compressão `R:1`, de 1 a 20.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Razao(f32);

impl Razao {
    /// 1:1 (não comprime).
    pub const UNITARIA: Self = Self(1.0);

    /// Valor `R` (o `R` de `R:1`).
    #[must_use]
    pub fn valor(self) -> f32 {
        self.0
    }

    /// Satura na faixa 1–20 (valores não finitos viram 1:1).
    #[must_use]
    pub fn saturada(valor: f32) -> Self {
        if valor.is_finite() {
            Self(valor.clamp(RAZAO_MINIMA, RAZAO_MAXIMA))
        } else {
            Self::UNITARIA
        }
    }
}

impl TryFrom<f32> for Razao {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if valor.is_finite() && (RAZAO_MINIMA..=RAZAO_MAXIMA).contains(&valor) {
            Ok(Self(valor))
        } else {
            Err(ErroDsp::RazaoForaDaFaixa { valor })
        }
    }
}

/// Curva estática: nível de saída (dB) para o nível de entrada `x` (dB).
#[must_use]
#[inline]
pub fn curva(x: f32, limiar: f32, razao: Razao, joelho: f32) -> f32 {
    let acima = x - limiar;
    let inclinacao = 1.0 / razao.valor() - 1.0;
    if 2.0 * acima < -joelho {
        x
    } else if 2.0 * acima.abs() <= joelho && joelho > 0.0 {
        let dentro = acima + joelho / 2.0;
        x + inclinacao * dentro * dentro / (2.0 * joelho)
    } else {
        limiar + acima / razao.valor()
    }
}

/// Redução de ganho (dB, ≤ 0) que a curva aplica ao nível `x`.
#[must_use]
#[inline]
pub fn reducao(x: f32, limiar: f32, razao: Razao, joelho: f32) -> f32 {
    (curva(x, limiar, razao, joelho) - x).min(0.0)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn r(valor: f32) -> Razao {
        Razao::try_from(valor).unwrap()
    }

    #[test]
    fn sem_joelho_menos_8_vira_menos_17_com_limiar_menos_20_e_4_para_1() {
        assert!((curva(-8.0, -20.0, r(4.0), 0.0) + 17.0).abs() < 1e-5);
    }

    #[test]
    fn abaixo_do_limiar_e_identidade() {
        for x in [-80.0, -40.0, -25.0, -20.0] {
            assert!((curva(x, -20.0, r(4.0), 0.0) - x).abs() < 1e-6);
        }
    }

    #[test]
    fn joelho_coincide_com_as_retas_nas_bordas() {
        let (limiar, joelho) = (-20.0, 10.0);
        let embaixo = curva(limiar - joelho / 2.0, limiar, r(4.0), joelho);
        let em_cima = curva(limiar + joelho / 2.0, limiar, r(4.0), joelho);
        assert!((embaixo - (limiar - joelho / 2.0)).abs() < 1e-5);
        assert!((em_cima - (limiar + joelho / 2.0 / 4.0)).abs() < 1e-5);
    }

    #[test]
    fn razao_fora_da_faixa_e_erro() {
        assert!(Razao::try_from(0.5).is_err());
        assert!(Razao::try_from(25.0).is_err());
        assert!(Razao::try_from(f32::NAN).is_err());
        assert!((Razao::saturada(50.0).valor() - 20.0).abs() < f32::EPSILON);
    }

    proptest! {
        /// Continuidade: um passo pequeno na entrada nunca dá salto na saída.
        #[test]
        fn curva_e_continua_e_monotona(
            x in -90.0_f32..0.0,
            limiar in -60.0_f32..0.0,
            razao in 1.0_f32..20.0,
            joelho in 0.0_f32..12.0,
        ) {
            let razao = r(razao);
            let atual = curva(x, limiar, razao, joelho);
            let proximo = curva(x + 0.01, limiar, razao, joelho);
            prop_assert!(proximo >= atual - 1e-4);
            prop_assert!(proximo - atual <= 0.0101);
        }
    }
}
