//! Proteção de entrada: segura o microfone que chega acima de 0 dBFS antes da cadeia.
//!
//! No Windows o motor de áudio entrega amostras em ponto flutuante, e o ganho digital do
//! driver (o Realtek aplica até +30 dB no controle de nível) pode levá-las muito acima de
//! 1,0 **sem cortar**. Esse excesso ainda é recuperável, mas a IA de ruído foi treinada com
//! sinal dentro de ±1: acima disso ela confunde voz com ruído e "come" pedaços da fala.
//!
//! A proteção só reduz (nunca aumenta além do original): quando o pico do bloco passa de
//! 0 dBFS, o ganho desce na hora até o pico ficar em −3 dBFS; depois volta devagar
//! (3 dB/s), para não "bombear" entre as palavras. Sem excesso, o sinal passa intacto.

use dsp::GanhoLinear;

/// A partir deste pico (0 dBFS) a proteção age.
const PICO_ACIONAMENTO: f32 = 1.0;
/// Pico que a proteção deixa passar quando age (−3 dBFS).
const PICO_ALVO: f32 = 0.707_945_8;
/// Retorno do ganho por segundo, em dB.
const RETORNO_DB_POR_SEGUNDO: f32 = 3.0;

/// Estado da proteção (vive no motor; não aloca).
#[derive(Debug, Clone, Copy)]
pub struct ProtecaoEntrada {
    ganho: f32,
    retorno_por_bloco: f32,
}

impl ProtecaoEntrada {
    /// Proteção para blocos de `duracao_bloco_s` segundos.
    #[must_use]
    pub fn new(duracao_bloco_s: f32) -> Self {
        Self {
            ganho: 1.0,
            retorno_por_bloco: 10.0_f32.powf(RETORNO_DB_POR_SEGUNDO * duracao_bloco_s / 20.0),
        }
    }

    /// Aplica a proteção no bloco; devolve a redução atual em dB (0 ou negativa).
    pub fn processar(&mut self, bloco: &mut [f32]) -> f32 {
        let pico = dsp::pico(bloco);
        let anterior = self.ganho;
        let mut alvo = anterior;
        if pico * alvo > PICO_ACIONAMENTO {
            alvo = PICO_ALVO / pico;
        } else if pico * alvo * self.retorno_por_bloco <= PICO_ALVO {
            // Só volta quando sobra folga: com o excesso constante o ganho fica parado no
            // alvo, sem subir e descer a cada segundo.
            alvo = (alvo * self.retorno_por_bloco).min(1.0);
        }
        if (anterior - 1.0).abs() < f32::EPSILON && (alvo - 1.0).abs() < f32::EPSILON {
            return 0.0;
        }
        // Rampa de um bloco do ganho anterior ao novo: sem estalo.
        #[allow(clippy::cast_precision_loss, reason = "blocos de centenas de amostras")]
        let passo = (alvo - anterior) / bloco.len().max(1) as f32;
        let mut ganho = anterior;
        for amostra in bloco.iter_mut() {
            ganho += passo;
            *amostra *= ganho;
        }
        self.ganho = alvo;
        GanhoLinear::try_from(self.ganho).map_or(0.0, |g| dsp::Decibeis::from_linear(g).valor())
    }

    /// Volta ao ganho unitário (troca de dispositivo).
    pub fn resetar(&mut self) {
        self.ganho = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCO_S: f32 = 0.01;

    fn seno(amplitude: f32) -> Vec<f32> {
        (0..480)
            .map(|i| amplitude * (i as f32 * 0.13).sin())
            .collect()
    }

    #[test]
    fn sinal_normal_passa_intacto() {
        let mut protecao = ProtecaoEntrada::new(BLOCO_S);
        let original = seno(0.5);
        let mut bloco = original.clone();
        assert_eq!(protecao.processar(&mut bloco), 0.0);
        assert_eq!(bloco, original);
    }

    #[test]
    fn sinal_15db_acima_volta_para_baixo_de_0dbfs() {
        let mut protecao = ProtecaoEntrada::new(BLOCO_S);
        let mut reducao = 0.0;
        // O primeiro bloco faz a rampa; nos seguintes o pico já fica no alvo.
        for _ in 0..200 {
            let mut bloco = seno(5.6);
            reducao = protecao.processar(&mut bloco);
        }
        let mut bloco = seno(5.6);
        protecao.processar(&mut bloco);
        assert!(
            dsp::pico(&bloco) <= PICO_ALVO * 1.01,
            "pico {}",
            dsp::pico(&bloco)
        );
        assert!(reducao < -17.0 && reducao > -19.0, "redução {reducao}");
    }

    #[test]
    fn ganho_volta_devagar_quando_o_excesso_some() {
        let mut protecao = ProtecaoEntrada::new(BLOCO_S);
        let mut bloco = seno(2.0);
        protecao.processar(&mut bloco);
        let mut reducao = 0.0;
        // 1 s de sinal baixo: volta 3 dB.
        for _ in 0..100 {
            let mut bloco = seno(0.1);
            reducao = protecao.processar(&mut bloco);
        }
        assert!(reducao < -5.0 && reducao > -7.0, "redução {reducao}");
    }
}
