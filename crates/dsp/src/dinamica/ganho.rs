//! Ganho em dB, suavizado em escala linear para mudar sem clique.

use crate::processador::Processador;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Milissegundos, TaxaAmostragem};

/// Menor ganho aceito, em dB.
pub const GANHO_MINIMO_DB: f32 = -24.0;
/// Maior ganho aceito, em dB.
pub const GANHO_MAXIMO_DB: f32 = 36.0;

/// Multiplica o sinal por um ganho de −24 a +36 dB, com rampa de 20 ms a cada mudança.
#[derive(Debug, Clone)]
pub struct Ganho {
    linear: ParametroSuavizado,
}

impl Ganho {
    /// Cria o ganho já no valor dado (limitado à faixa −24..=+36 dB).
    #[must_use]
    pub fn new(ganho: Decibeis) -> Self {
        Self {
            linear: ParametroSuavizado::new(
                linear_limitado(ganho),
                Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
                Rampa::Linear,
            ),
        }
    }

    /// Define o ganho alvo; o valor caminha até ele em 20 ms. Fora da faixa, satura.
    pub fn definir(&mut self, ganho: Decibeis) {
        self.linear.definir_alvo(linear_limitado(ganho));
    }

    /// Ganho alvo atual, em escala linear.
    #[must_use]
    pub fn alvo_linear(&self) -> f32 {
        self.linear.alvo()
    }
}

impl Processador for Ganho {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.linear.preparar(taxa_amostragem);
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        if self.linear.esta_suavizando() {
            for amostra in bloco {
                *amostra = finito(*amostra * self.linear.proximo());
            }
            return;
        }
        let ganho = self.linear.atual();
        if (ganho - 1.0).abs() <= f32::EPSILON {
            for amostra in bloco {
                *amostra = finito(*amostra);
            }
            return;
        }
        for amostra in bloco {
            *amostra = finito(*amostra * ganho);
        }
    }

    fn resetar(&mut self) {
        self.linear.encaixar();
    }
}

/// `NaN`/infinito (entrada hostil ou estouro de `f32`) vira silêncio.
fn finito(amostra: f32) -> f32 {
    if amostra.is_finite() {
        amostra
    } else {
        0.0
    }
}

fn linear_limitado(ganho: Decibeis) -> f32 {
    let db = ganho.valor().clamp(GANHO_MINIMO_DB, GANHO_MAXIMO_DB);
    Decibeis::try_from(db)
        .unwrap_or(Decibeis::ZERO)
        .to_linear()
        .valor()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testes::{seno, BLOCO_PADRAO_AMOSTRAS};
    use crate::{pico, GanhoLinear};

    fn preparado(db: f32) -> Ganho {
        let mut ganho = Ganho::new(Decibeis::try_from(db).unwrap());
        ganho.preparar(
            TaxaAmostragem::HZ_48000,
            Amostras::new(BLOCO_PADRAO_AMOSTRAS),
        );
        ganho
    }

    crate::suite_basica_processador!(suite_ganho, {
        let mut ganho = Ganho::new(Decibeis::ZERO);
        ganho.definir(Decibeis::try_from(12.0).unwrap());
        ganho
    });

    #[test]
    fn seno_a_menos_20_com_mais_6_sai_a_menos_14() {
        let mut ganho = preparado(6.0);
        let mut sinal = seno(
            1_000.0,
            Decibeis::try_from(-20.0).unwrap().to_linear().valor(),
            TaxaAmostragem::HZ_48000,
            4_800,
        );
        ganho.processar(&mut sinal);
        let nivel = Decibeis::from_linear(GanhoLinear::try_from(pico(&sinal)).unwrap());
        assert!((nivel.valor() + 14.0).abs() < 0.1, "{nivel}");
    }

    #[test]
    fn ganho_satura_na_faixa() {
        let ganho = Ganho::new(Decibeis::try_from(48.0).unwrap());
        let esperado = Decibeis::try_from(GANHO_MAXIMO_DB)
            .unwrap()
            .to_linear()
            .valor();
        assert!((ganho.alvo_linear() - esperado).abs() < 1e-3);
        let ganho = Ganho::new(Decibeis::try_from(-100.0).unwrap());
        let esperado = Decibeis::try_from(GANHO_MINIMO_DB)
            .unwrap()
            .to_linear()
            .valor();
        assert!((ganho.alvo_linear() - esperado).abs() < 1e-6);
    }

    #[test]
    fn mudanca_de_ganho_e_suave() {
        let mut ganho = preparado(0.0);
        ganho.definir(Decibeis::try_from(24.0).unwrap());
        let mut sinal = vec![0.01_f32; 1_920];
        ganho.processar(&mut sinal);
        let maior_passo = sinal
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        // 0,01 × (15,85 − 1) espalhado em 960 amostras: passo ≈ 0,000155.
        assert!(maior_passo < 0.0002, "{maior_passo}");
        assert!((sinal[1_919] - 0.01 * 15.849).abs() < 1e-3);
    }
}
