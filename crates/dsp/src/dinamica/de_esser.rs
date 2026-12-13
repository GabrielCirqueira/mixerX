//! De-esser em banda dividida: reduz só os agudos quando há sibilância ("S" chiado).
//!
//! 1. **Detector:** passa-banda (Q 1,4) na frequência escolhida → envelope de pico (sobe em
//!    0,5 ms, cai em 30 ms) → nível em dB.
//! 2. **Redução:** acima do limiar, razão fixa de 4:1 na banda, limitada pela redução máxima,
//!    suavizada (ataque de 1 ms, release de 60 ms).
//! 3. **EQ dinâmico:** uma prateleira de agudos em 60 % da frequência recebe a redução como
//!    ganho (coeficientes recalculados a cada 32 amostras, só quando a redução muda). Com 0 dB
//!    os coeficientes têm `b = a` e a saída é a entrada; acima do corte o ganho é exatamente
//!    o da redução (uma divisão `x + (g − 1)·passa-alta` erraria pela fase do passa-alta).

use std::f32::consts::FRAC_1_SQRT_2;

use crate::dinamica::detector::Envelope;
use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::filtros::SUBBLOCO_COEFICIENTES;
use crate::processador::Processador;
use crate::unidades::{Amostras, Decibeis, Hertz, Milissegundos, TaxaAmostragem};

/// Faixa da frequência central, em Hz.
pub const FREQUENCIA_FAIXA_HZ: (f32, f32) = (4_000.0, 10_000.0);
/// Faixa do limiar, em dBFS.
pub const LIMIAR_FAIXA_DB: (f32, f32) = (-60.0, 0.0);
/// Faixa da redução máxima, em dB.
pub const REDUCAO_FAIXA_DB: (f32, f32) = (-12.0, 0.0);
/// Q do passa-banda do detector.
const Q_DETECTOR: f32 = 1.4;
/// Corte do passa-alta da banda reduzida, relativo à frequência central.
const FRACAO_CORTE: f32 = 0.6;
/// Razão fixa da compressão da banda.
const RAZAO: f32 = 4.0;
const DETECTOR_SUBIDA_MS: f32 = 0.5;
const DETECTOR_QUEDA_MS: f32 = 30.0;
const ATAQUE_MS: f32 = 1.0;
const RELEASE_MS: f32 = 60.0;
const PISO_DB: f32 = -120.0;
/// Variação mínima da redução para recalcular a prateleira.
const PASSO_RECALCULO_DB: f32 = 0.01;

/// Configuração do de-esser (valores fora da faixa saturam).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfiguracaoDeEsser {
    /// Centro da faixa dos sibilantes (4–10 kHz).
    pub frequencia: Hertz,
    /// Nível da banda a partir do qual reduz (dBFS).
    pub limiar: Decibeis,
    /// Redução máxima dos agudos (0 a −12 dB).
    pub reducao_maxima: Decibeis,
}

impl Default for ConfiguracaoDeEsser {
    fn default() -> Self {
        Self {
            frequencia: Hertz::try_from(6_500.0).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR),
            limiar: Decibeis::try_from(-30.0).unwrap_or(Decibeis::ZERO),
            reducao_maxima: Decibeis::try_from(-6.0).unwrap_or(Decibeis::ZERO),
        }
    }
}

/// De-esser de banda dividida.
#[derive(Debug, Clone)]
pub struct DeEsser {
    configuracao: ConfiguracaoDeEsser,
    taxa: TaxaAmostragem,
    detector_filtro: Biquad,
    detector: Envelope,
    agudos: Biquad,
    reducao: Envelope,
    limiar: f32,
    reducao_maxima: f32,
    corte_hz: f32,
    /// Redução com que a prateleira foi calculada pela última vez.
    reducao_aplicada: f32,
    maior_reducao_bloco: f32,
}

impl DeEsser {
    /// Cria o de-esser (chame `preparar` antes de processar).
    #[must_use]
    pub fn new(configuracao: ConfiguracaoDeEsser) -> Self {
        let taxa = TaxaAmostragem::HZ_48000;
        let mut de_esser = Self {
            configuracao,
            taxa,
            detector_filtro: Biquad::default(),
            detector: Envelope::new(ms(DETECTOR_SUBIDA_MS), ms(DETECTOR_QUEDA_MS), taxa),
            agudos: Biquad::default(),
            reducao: Envelope::new(ms(ATAQUE_MS), ms(RELEASE_MS), taxa),
            limiar: 0.0,
            reducao_maxima: 0.0,
            corte_hz: 0.0,
            reducao_aplicada: 0.0,
            maior_reducao_bloco: 0.0,
        };
        de_esser.definir(configuracao);
        de_esser
    }

    /// Aplica uma configuração nova (a redução continua suavizada).
    pub fn definir(&mut self, configuracao: ConfiguracaoDeEsser) {
        self.configuracao = configuracao;
        let frequencia = configuracao
            .frequencia
            .valor()
            .clamp(FREQUENCIA_FAIXA_HZ.0, FREQUENCIA_FAIXA_HZ.1);
        self.detector_filtro
            .definir(Coeficientes::passa_banda(frequencia, Q_DETECTOR, self.taxa));
        self.corte_hz = frequencia * FRACAO_CORTE;
        self.atualizar_prateleira(self.reducao_aplicada);
        self.limiar = configuracao
            .limiar
            .valor()
            .clamp(LIMIAR_FAIXA_DB.0, LIMIAR_FAIXA_DB.1);
        self.reducao_maxima = configuracao
            .reducao_maxima
            .valor()
            .clamp(REDUCAO_FAIXA_DB.0, REDUCAO_FAIXA_DB.1);
    }

    /// Configuração atual.
    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoDeEsser {
        self.configuracao
    }

    /// Maior redução dos agudos no último bloco, em dB (≤ 0).
    #[must_use]
    pub fn reducao_db(&self) -> f32 {
        -self.maior_reducao_bloco
    }

    /// Mede a sibilância numa amostra e devolve a redução suavizada (dB, ≥ 0).
    #[inline]
    fn medir(&mut self, entrada: f32) -> f32 {
        let banda = self.detector_filtro.processar_amostra(entrada);
        let nivel = self.detector.processar(banda.abs());
        let nivel_db = if nivel > 0.0 {
            (20.0 * nivel.log10()).clamp(PISO_DB, 0.0)
        } else {
            PISO_DB
        };
        let excesso = (nivel_db - self.limiar).max(0.0);
        let alvo = (excesso * (1.0 - 1.0 / RAZAO)).min(-self.reducao_maxima);
        let reducao = self.reducao.processar(alvo);
        self.maior_reducao_bloco = self.maior_reducao_bloco.max(reducao);
        reducao
    }

    fn atualizar_prateleira(&mut self, reducao_db: f32) {
        self.reducao_aplicada = reducao_db;
        self.agudos.definir(Coeficientes::prateleira_agudos(
            self.corte_hz,
            FRAC_1_SQRT_2,
            -reducao_db,
            self.taxa,
        ));
    }

    /// Mede o trecho inteiro, ajusta a prateleira e filtra o trecho.
    fn processar_trecho(&mut self, trecho: &mut [f32]) {
        let mut reducao = self.reducao_aplicada;
        for amostra in trecho.iter_mut() {
            if !amostra.is_finite() {
                *amostra = 0.0;
            }
            reducao = self.medir(*amostra);
        }
        if (reducao - self.reducao_aplicada).abs() >= PASSO_RECALCULO_DB {
            self.atualizar_prateleira(reducao);
        }
        self.agudos.processar(trecho);
    }
}

impl Processador for DeEsser {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.taxa = taxa_amostragem;
        self.detector = Envelope::new(
            ms(DETECTOR_SUBIDA_MS),
            ms(DETECTOR_QUEDA_MS),
            taxa_amostragem,
        );
        self.reducao = Envelope::new(ms(ATAQUE_MS), ms(RELEASE_MS), taxa_amostragem);
        self.definir(self.configuracao);
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        self.maior_reducao_bloco = 0.0;
        for trecho in bloco.chunks_mut(SUBBLOCO_COEFICIENTES) {
            self.processar_trecho(trecho);
        }
        self.detector_filtro.higienizar();
        self.agudos.higienizar();
        for envelope in [&mut self.detector, &mut self.reducao] {
            if !envelope.valor().is_finite() {
                envelope.definir_valor(0.0);
            }
        }
        for amostra in bloco {
            if !amostra.is_finite() {
                *amostra = 0.0;
            }
        }
    }

    fn resetar(&mut self) {
        self.detector_filtro.resetar();
        self.agudos.resetar();
        self.detector.definir_valor(0.0);
        self.reducao.definir_valor(0.0);
        self.atualizar_prateleira(0.0);
        self.maior_reducao_bloco = 0.0;
    }

    fn latencia(&self) -> Amostras {
        Amostras::new(0)
    }
}

fn ms(valor: f32) -> Milissegundos {
    Milissegundos::try_from(valor).unwrap_or(Milissegundos::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pico;
    use crate::testes::{processar_em_blocos, seno, BLOCO_PADRAO_AMOSTRAS};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    crate::suite_basica_processador!(suite_de_esser, DeEsser::new(ConfiguracaoDeEsser::default()));

    fn processar(frequencia: f32, nivel_db: f32) -> (f32, f32) {
        let mut de_esser = DeEsser::new(ConfiguracaoDeEsser::default());
        de_esser.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        let amplitude = 10.0_f32.powf(nivel_db / 20.0);
        let entrada = seno(frequencia, amplitude, TAXA, 24_000);
        let saida = processar_em_blocos(&mut de_esser, &entrada);
        let diferenca = 20.0 * (pico(&saida[12_000..]) / pico(&entrada[12_000..])).log10();
        (diferenca, de_esser.reducao_db())
    }

    #[test]
    fn sibilante_de_7_khz_acima_do_limiar_e_reduzido() {
        let (diferenca, reducao) = processar(7_000.0, -12.0);
        assert!(diferenca < -3.0, "{diferenca}");
        assert!((-6.01..=-3.0).contains(&reducao), "{reducao}");
    }

    #[test]
    fn seno_de_500_hz_no_mesmo_nivel_passa_intacto() {
        let (diferenca, reducao) = processar(500.0, -12.0);
        assert!(diferenca.abs() < 0.05, "{diferenca}");
        assert!(reducao.abs() < 1e-6);
    }

    #[test]
    fn abaixo_do_limiar_nao_mexe() {
        let (diferenca, _) = processar(7_000.0, -45.0);
        assert!(diferenca.abs() < 0.05, "{diferenca}");
    }

    #[test]
    fn reducao_maxima_e_respeitada() {
        let (_, reducao) = processar(6_500.0, -1.0);
        assert!((reducao + 6.0).abs() < 0.05, "{reducao}");
    }
}
