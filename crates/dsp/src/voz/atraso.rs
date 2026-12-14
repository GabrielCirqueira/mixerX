//! Efeitos de linha de atraso: eco (com realimentação amortecida) e vibrato.

use std::f32::consts::TAU;

/// Eco com realimentação e um passa-baixa simples na volta (cada repetição mais escura).
/// Com atraso curto e realimentação alta vira um filtro "metálico" (robô).
#[derive(Debug, Clone)]
pub struct Eco {
    buffer: Vec<f32>,
    escrita: usize,
    atraso: usize,
    realimentacao: f32,
    amortecimento: f32,
    filtrado: f32,
}

impl Eco {
    /// Eco com até `maximo_amostras` de atraso.
    #[must_use]
    pub fn new(maximo_amostras: usize) -> Self {
        Self {
            buffer: vec![0.0; maximo_amostras.max(2)],
            escrita: 0,
            atraso: 1,
            realimentacao: 0.0,
            amortecimento: 0.3,
            filtrado: 0.0,
        }
    }

    /// Atraso em amostras, realimentação (0 a 0,95) e amortecimento (0 = brilhante, 1 = escuro).
    pub fn configurar(&mut self, atraso: usize, realimentacao: f32, amortecimento: f32) {
        self.atraso = atraso.clamp(1, self.buffer.len() - 1);
        self.realimentacao = realimentacao.clamp(0.0, 0.95);
        self.amortecimento = amortecimento.clamp(0.0, 0.95);
    }

    /// Devolve só o sinal atrasado (o "molhado") e grava a entrada com a realimentação.
    #[inline]
    pub fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let tamanho = self.buffer.len();
        let leitura = (self.escrita + tamanho - self.atraso) % tamanho;
        let atrasado = self.buffer.get(leitura).copied().unwrap_or(0.0);
        self.filtrado = atrasado + (self.filtrado - atrasado) * self.amortecimento;
        if let Some(posicao) = self.buffer.get_mut(self.escrita) {
            *posicao = entrada + self.filtrado * self.realimentacao;
        }
        self.escrita = (self.escrita + 1) % tamanho;
        atrasado
    }

    /// Zera o histórico.
    pub fn resetar(&mut self) {
        self.buffer.fill(0.0);
        self.filtrado = 0.0;
    }
}

/// Vibrato: atraso curto modulado por um seno (a voz "ondula" de tom).
#[derive(Debug, Clone)]
pub struct Vibrato {
    buffer: Vec<f32>,
    escrita: usize,
    fase: f32,
    passo: f32,
    profundidade: f32,
}

/// Buffer do vibrato (potência de 2; cobre 20 ms de profundidade a 48 kHz).
const TAMANHO_VIBRATO: usize = 2_048;

impl Vibrato {
    /// Vibrato parado.
    #[must_use]
    pub fn new() -> Self {
        Self {
            buffer: vec![0.0; TAMANHO_VIBRATO],
            escrita: 0,
            fase: 0.0,
            passo: 0.0,
            profundidade: 0.0,
        }
    }

    /// Velocidade (Hz) e profundidade (amostras de atraso), na taxa dada.
    pub fn configurar(&mut self, frequencia_hz: f32, profundidade: f32, taxa: f32) {
        self.passo = frequencia_hz.max(0.0) / taxa.max(1.0);
        self.profundidade = profundidade.clamp(0.0, (TAMANHO_VIBRATO / 2) as f32 - 4.0);
    }

    /// Processa uma amostra.
    #[inline]
    pub fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let mascara = TAMANHO_VIBRATO - 1;
        if let Some(posicao) = self.buffer.get_mut(self.escrita) {
            *posicao = entrada;
        }
        let atraso = 2.0 + self.profundidade * 0.5 * (1.0 + (TAU * self.fase).sin());
        self.fase = (self.fase + self.passo).fract();
        let inteiro = atraso.floor();
        let fracao = atraso - inteiro;
        #[allow(
            clippy::cast_sign_loss,
            reason = "atraso positivo e menor que o buffer"
        )]
        let deslocamento = inteiro as usize;
        let indice = (self.escrita + TAMANHO_VIBRATO - deslocamento) & mascara;
        let anterior = (indice + TAMANHO_VIBRATO - 1) & mascara;
        let a = self.buffer.get(indice).copied().unwrap_or(0.0);
        let b = self.buffer.get(anterior).copied().unwrap_or(0.0);
        self.escrita = (self.escrita + 1) & mascara;
        a + (b - a) * fracao
    }

    /// Zera o histórico.
    pub fn resetar(&mut self) {
        self.buffer.fill(0.0);
        self.fase = 0.0;
    }
}

impl Default for Vibrato {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eco_repete_o_impulso_no_atraso_e_decai() {
        let mut eco = Eco::new(1_000);
        eco.configurar(100, 0.5, 0.0);
        let saida: Vec<f32> = (0..400)
            .map(|i| eco.processar_amostra(if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        assert!((saida[100] - 1.0).abs() < 1e-6);
        assert!((saida[200] - 0.5).abs() < 1e-6);
        assert!((saida[300] - 0.25).abs() < 1e-6);
    }
}
