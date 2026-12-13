//! Suavização de parâmetros contínuos: um salto no alvo vira uma rampa, sem clique.
//!
//! O alvo é lido uma vez por bloco (normalmente de um atômico, pelo motor) e o valor
//! caminha até ele ao longo de um tempo configurável (padrão 20 ms). O tipo não
//! conhece unidade: quem usa decide o domínio (ganho é suavizado em escala linear,
//! frequência em Hz) e converte na fronteira.

use crate::sinal::coeficiente_suavizacao;
use crate::unidades::{Milissegundos, TaxaAmostragem};

/// Tempo de rampa padrão: curto o bastante para responder ao controle, longo para não estalar.
pub const TEMPO_SUAVIZACAO_PADRAO_MS: f32 = 20.0;

/// Diferença abaixo da qual a rampa exponencial encaixa no alvo.
const TOLERANCIA_ENCAIXE: f32 = 1.0e-6;

/// Forma da rampa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rampa {
    /// Chega exatamente no alvo após o tempo configurado (ganhos, mixagens).
    Linear,
    /// Aproxima-se do alvo com constante de tempo igual ao tempo configurado (frequências).
    Exponencial,
}

/// Valor que caminha até o alvo sem saltos. Não aloca.
#[derive(Debug, Clone, Copy)]
pub struct ParametroSuavizado {
    atual: f32,
    alvo: f32,
    rampa: Rampa,
    tempo: Milissegundos,
    amostras_rampa: u32,
    restantes: u32,
    passo_linear: f32,
    coeficiente: f32,
}

impl ParametroSuavizado {
    /// Cria o parâmetro já no valor inicial (sem rampa). Chame [`Self::preparar`] antes de usar.
    #[must_use]
    pub fn new(inicial: f32, tempo: Milissegundos, rampa: Rampa) -> Self {
        Self {
            atual: inicial,
            alvo: inicial,
            rampa,
            tempo,
            amostras_rampa: 0,
            restantes: 0,
            passo_linear: 0.0,
            coeficiente: 0.0,
        }
    }

    /// Calcula a duração da rampa para a taxa de amostragem.
    pub fn preparar(&mut self, taxa: TaxaAmostragem) {
        self.amostras_rampa = self.tempo.to_amostras(taxa).valor().min(u32::MAX as usize) as u32;
        self.coeficiente = coeficiente_suavizacao(self.tempo, taxa);
        self.encaixar();
    }

    /// Define o alvo (uma vez por bloco). Um alvo novo recomeça a rampa a partir do valor atual.
    pub fn definir_alvo(&mut self, alvo: f32) {
        // Igualdade exata de bits: o alvo vem do mesmo atômico a cada bloco e só muda se alguém mudou.
        if !alvo.is_finite() || alvo.to_bits() == self.alvo.to_bits() {
            return;
        }
        self.alvo = alvo;
        if self.amostras_rampa == 0 {
            self.atual = alvo;
            self.restantes = 0;
            return;
        }
        self.restantes = self.amostras_rampa;
        self.passo_linear = (alvo - self.atual) / self.amostras_rampa as f32;
    }

    /// Avança uma amostra e devolve o valor dela.
    pub fn proximo(&mut self) -> f32 {
        if self.restantes == 0 {
            return self.atual;
        }
        match self.rampa {
            Rampa::Linear => {
                self.restantes -= 1;
                self.atual = self.valor_linear();
            }
            Rampa::Exponencial => {
                self.atual = self.alvo + (self.atual - self.alvo) * self.coeficiente;
                if (self.atual - self.alvo).abs() <= TOLERANCIA_ENCAIXE {
                    self.encaixar();
                }
            }
        }
        self.atual
    }

    /// Avança `amostras` de uma vez e devolve o valor final (para coeficientes por bloco).
    pub fn avancar(&mut self, amostras: usize) -> f32 {
        if self.restantes == 0 {
            return self.atual;
        }
        match self.rampa {
            Rampa::Linear => {
                let passos = amostras.min(self.restantes as usize) as u32;
                self.restantes -= passos;
                self.atual = self.valor_linear();
            }
            Rampa::Exponencial => {
                let fator = self
                    .coeficiente
                    .powi(i32::try_from(amostras).unwrap_or(i32::MAX));
                self.atual = self.alvo + (self.atual - self.alvo) * fator;
                if (self.atual - self.alvo).abs() <= TOLERANCIA_ENCAIXE {
                    self.encaixar();
                }
            }
        }
        self.atual
    }

    /// Ponto da rampa linear calculado a partir do alvo (sem acumular erro de arredondamento).
    fn valor_linear(&self) -> f32 {
        if self.restantes == 0 {
            return self.alvo;
        }
        #[allow(
            clippy::cast_precision_loss,
            reason = "a rampa tem no máximo milhares de amostras"
        )]
        let faltam = self.restantes as f32;
        self.alvo - self.passo_linear * faltam
    }

    /// Valor atual, sem avançar.
    #[must_use]
    pub fn atual(&self) -> f32 {
        self.atual
    }

    /// Alvo atual.
    #[must_use]
    pub fn alvo(&self) -> f32 {
        self.alvo
    }

    /// Indica se ainda há rampa em andamento.
    #[must_use]
    pub fn esta_suavizando(&self) -> bool {
        self.restantes > 0
    }

    /// Salta direto para o alvo (usado em `resetar()` dos efeitos).
    pub fn encaixar(&mut self) {
        self.atual = self.alvo;
        self.restantes = 0;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::unidades::Decibeis;

    fn preparado(inicial: f32, rampa: Rampa) -> ParametroSuavizado {
        let mut parametro = ParametroSuavizado::new(
            inicial,
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap(),
            rampa,
        );
        parametro.preparar(TaxaAmostragem::HZ_48000);
        parametro
    }

    #[test]
    fn salto_de_menos_60_para_0_db_vira_rampa_sem_descontinuidade() {
        let silencio = Decibeis::try_from(-60.0).unwrap().to_linear().valor();
        let unitario = Decibeis::ZERO.to_linear().valor();
        let mut ganho = preparado(silencio, Rampa::Linear);
        ganho.definir_alvo(unitario);

        let mut anterior = silencio;
        let mut maior_salto = 0.0_f32;
        for _ in 0..2_000 {
            let valor = ganho.proximo();
            maior_salto = maior_salto.max((valor - anterior).abs());
            anterior = valor;
        }
        // 20 ms a 48 kHz = 960 passos: nenhum salto pode passar de ~1/960 do total.
        assert!(maior_salto < 1.1 / 960.0, "salto de {maior_salto}");
        assert!((anterior - unitario).abs() < f32::EPSILON);
        assert!(!ganho.esta_suavizando());
    }

    #[test]
    fn rampa_linear_chega_no_alvo_exatamente_no_tempo() {
        let mut parametro = preparado(0.0, Rampa::Linear);
        parametro.definir_alvo(1.0);
        let valores: Vec<f32> = (0..960).map(|_| parametro.proximo()).collect();
        assert!(valores[958] < 1.0);
        assert!((valores[959] - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn rampa_exponencial_atinge_63_porcento_na_constante_de_tempo() {
        let mut parametro = preparado(0.0, Rampa::Exponencial);
        parametro.definir_alvo(1.0);
        let valor = (0..960).map(|_| parametro.proximo()).last().unwrap();
        assert!((valor - 0.632).abs() < 0.01, "{valor}");
    }

    #[test]
    fn avancar_um_bloco_equivale_a_amostra_por_amostra() {
        for rampa in [Rampa::Linear, Rampa::Exponencial] {
            let mut por_amostra = preparado(100.0, rampa);
            let mut por_bloco = preparado(100.0, rampa);
            por_amostra.definir_alvo(3_000.0);
            por_bloco.definir_alvo(3_000.0);
            for _ in 0..3 {
                let esperado = (0..480).map(|_| por_amostra.proximo()).last().unwrap();
                let obtido = por_bloco.avancar(480);
                assert!(
                    (esperado - obtido).abs() < 0.05,
                    "{rampa:?}: {esperado} × {obtido}"
                );
            }
        }
    }

    #[test]
    fn mudar_o_alvo_no_meio_recomeca_do_valor_atual() {
        let mut parametro = preparado(0.0, Rampa::Linear);
        parametro.definir_alvo(1.0);
        let meio = parametro.avancar(480);
        parametro.definir_alvo(0.0);
        let seguinte = parametro.proximo();
        assert!((seguinte - meio).abs() < 1.0 / 900.0);
    }

    #[test]
    fn alvo_nao_finito_e_ignorado_e_encaixar_salta() {
        let mut parametro = preparado(0.5, Rampa::Linear);
        parametro.definir_alvo(f32::NAN);
        assert!((parametro.proximo() - 0.5).abs() < f32::EPSILON);
        parametro.definir_alvo(0.8);
        parametro.encaixar();
        assert!((parametro.proximo() - 0.8).abs() < f32::EPSILON);
    }

    proptest! {
        #[test]
        fn proptest_rampa_fica_entre_o_inicio_e_o_alvo(
            inicio in -100.0_f32..100.0,
            alvo in -100.0_f32..100.0,
            exponencial in any::<bool>(),
        ) {
            let rampa = if exponencial { Rampa::Exponencial } else { Rampa::Linear };
            let mut parametro = preparado(inicio, rampa);
            parametro.definir_alvo(alvo);
            let (menor, maior) = (inicio.min(alvo) - 1e-3, inicio.max(alvo) + 1e-3);
            for _ in 0..1_500 {
                let valor = parametro.proximo();
                prop_assert!(valor.is_finite() && valor >= menor && valor <= maior);
            }
        }
    }
}
