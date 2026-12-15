use dsp::GanhoLinear;

const PICO_ACIONAMENTO: f32 = 1.0;
const PICO_ALVO: f32 = 0.707_945_8;
const RETORNO_DB_POR_SEGUNDO: f32 = 3.0;

#[derive(Debug, Clone, Copy)]
pub struct ProtecaoEntrada {
    ganho: f32,
    retorno_por_bloco: f32,
}

impl ProtecaoEntrada {
    #[must_use]
    pub fn new(duracao_bloco_s: f32) -> Self {
        Self {
            ganho: 1.0,
            retorno_por_bloco: 10.0_f32.powf(RETORNO_DB_POR_SEGUNDO * duracao_bloco_s / 20.0),
        }
    }

    pub fn processar(&mut self, bloco: &mut [f32]) -> f32 {
        let pico = dsp::pico(bloco);
        let anterior = self.ganho;
        let mut alvo = anterior;
        if pico * alvo > PICO_ACIONAMENTO {
            alvo = PICO_ALVO / pico;
        } else if pico * alvo * self.retorno_por_bloco <= PICO_ALVO {
            alvo = (alvo * self.retorno_por_bloco).min(1.0);
        }
        if (anterior - 1.0).abs() < f32::EPSILON && (alvo - 1.0).abs() < f32::EPSILON {
            return 0.0;
        }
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
    #[allow(
        clippy::float_cmp,
        reason = "valores exatos: o sinal limpo não pode ser alterado"
    )]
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
        for _ in 0..100 {
            let mut bloco = seno(0.1);
            reducao = protecao.processar(&mut bloco);
        }
        assert!(reducao < -5.0 && reducao > -7.0, "redução {reducao}");
    }
}
