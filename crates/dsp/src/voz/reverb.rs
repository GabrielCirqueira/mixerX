//! Reverberação mono no estilo Freeverb: 8 filtros pente em paralelo e 4 passa-tudo em série.

/// Atrasos dos pentes e dos passa-tudo do Freeverb, em amostras a 44,1 kHz.
const PENTES: [usize; 8] = [1_116, 1_188, 1_277, 1_356, 1_422, 1_491, 1_557, 1_617];
const PASSA_TUDO: [usize; 4] = [556, 441, 341, 225];
/// Ganho de entrada do Freeverb (evita saturar a soma dos 8 pentes).
const GANHO_ENTRADA: f32 = 0.015;

#[derive(Debug, Clone)]
struct Pente {
    buffer: Vec<f32>,
    indice: usize,
    filtrado: f32,
}

impl Pente {
    #[inline]
    fn processar(&mut self, entrada: f32, realimentacao: f32, amortecimento: f32) -> f32 {
        let saida = self.buffer.get(self.indice).copied().unwrap_or(0.0);
        self.filtrado = saida * (1.0 - amortecimento) + self.filtrado * amortecimento;
        if let Some(posicao) = self.buffer.get_mut(self.indice) {
            *posicao = entrada + self.filtrado * realimentacao;
        }
        self.indice = (self.indice + 1) % self.buffer.len();
        saida
    }
}

#[derive(Debug, Clone)]
struct PassaTudo {
    buffer: Vec<f32>,
    indice: usize,
}

impl PassaTudo {
    #[inline]
    fn processar(&mut self, entrada: f32) -> f32 {
        let guardado = self.buffer.get(self.indice).copied().unwrap_or(0.0);
        if let Some(posicao) = self.buffer.get_mut(self.indice) {
            *posicao = entrada + guardado * 0.5;
        }
        self.indice = (self.indice + 1) % self.buffer.len();
        guardado - entrada
    }
}

/// Reverberação de sala.
#[derive(Debug, Clone)]
pub struct Reverb {
    pentes: Vec<Pente>,
    passa_tudo: Vec<PassaTudo>,
    realimentacao: f32,
    amortecimento: f32,
}

impl Reverb {
    /// Reverb para a taxa `taxa_hz` (os atrasos escalam com ela).
    #[must_use]
    pub fn new(taxa_hz: f32) -> Self {
        let escala = taxa_hz / 44_100.0;
        #[allow(clippy::cast_sign_loss, reason = "atrasos positivos")]
        let escalar = |amostras: usize| ((amostras as f32 * escala) as usize).max(1);
        Self {
            pentes: PENTES
                .iter()
                .map(|&n| Pente {
                    buffer: vec![0.0; escalar(n)],
                    indice: 0,
                    filtrado: 0.0,
                })
                .collect(),
            passa_tudo: PASSA_TUDO
                .iter()
                .map(|&n| PassaTudo {
                    buffer: vec![0.0; escalar(n)],
                    indice: 0,
                })
                .collect(),
            realimentacao: 0.84,
            amortecimento: 0.2,
        }
    }

    /// Tamanho da sala (0 = pequena, 1 = enorme) e amortecimento dos agudos (0 a 1).
    pub fn configurar(&mut self, sala: f32, amortecimento: f32) {
        self.realimentacao = 0.7 + 0.28 * sala.clamp(0.0, 1.0);
        self.amortecimento = amortecimento.clamp(0.0, 1.0) * 0.4;
    }

    /// Devolve só a reverberação (o "molhado").
    #[inline]
    pub fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let alimentacao = entrada * GANHO_ENTRADA;
        let mut soma = 0.0;
        for pente in &mut self.pentes {
            soma += pente.processar(alimentacao, self.realimentacao, self.amortecimento);
        }
        for passa in &mut self.passa_tudo {
            soma = passa.processar(soma);
        }
        soma
    }

    /// Zera a cauda.
    pub fn resetar(&mut self) {
        for pente in &mut self.pentes {
            pente.buffer.fill(0.0);
            pente.filtrado = 0.0;
        }
        for passa in &mut self.passa_tudo {
            passa.buffer.fill(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulso_gera_cauda_estavel_que_some() {
        let mut reverb = Reverb::new(48_000.0);
        reverb.configurar(0.8, 0.3);
        let saida: Vec<f32> = (0..48_000 * 6)
            .map(|i| reverb.processar_amostra(if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        let energia_inicio: f32 = saida[2_000..12_000].iter().map(|x| x * x).sum();
        let energia_fim: f32 = saida[48_000 * 5..].iter().map(|x| x * x).sum();
        assert!(energia_inicio > 0.0);
        assert!(
            energia_fim < energia_inicio * 1e-3,
            "{energia_fim} × {energia_inicio}"
        );
        assert!(saida.iter().all(|x| x.is_finite() && x.abs() < 1.0));
    }
}
