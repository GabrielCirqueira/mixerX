//! Mudança de tom por linha de atraso com duas leituras em contrafase.
//!
//! Duas cabeças de leitura percorrem uma janela de atraso em velocidade diferente da
//! escrita (`1 − razão`); quando uma chega na borda ela pula, mas nesse instante o seu
//! ganho (sen²) é zero e a outra, defasada meia janela, está no máximo. Soma constante,
//! sem estalo, com latência média de meia janela.

use std::f32::consts::PI;

/// Tamanho do buffer circular (potência de 2, maior que a janela).
const TAMANHO_BUFFER: usize = 4_096;
/// Atraso mínimo das cabeças, em amostras (para a interpolação nunca ler o futuro).
const ATRASO_MINIMO: f32 = 2.0;

/// Mudança de tom em tempo real (razão 0,5 = uma oitava abaixo; 2,0 = uma acima).
#[derive(Debug, Clone)]
pub struct MudancaTom {
    buffer: Vec<f32>,
    escrita: usize,
    fase: f32,
    janela: f32,
    razao: f32,
}

impl MudancaTom {
    /// Cria com janela de `janela_amostras` (≈ 30–40 ms para voz).
    #[must_use]
    pub fn new(janela_amostras: f32) -> Self {
        Self {
            buffer: vec![0.0; TAMANHO_BUFFER],
            escrita: 0,
            fase: 0.0,
            janela: janela_amostras.clamp(64.0, (TAMANHO_BUFFER / 2) as f32),
            razao: 1.0,
        }
    }

    /// Define o deslocamento em semitons (−24 a +24).
    pub fn definir_semitons(&mut self, semitons: f32) {
        self.razao = 2.0_f32.powf(semitons.clamp(-24.0, 24.0) / 12.0);
    }

    /// Processa uma amostra.
    #[inline]
    pub fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let mascara = TAMANHO_BUFFER - 1;
        if let Some(posicao) = self.buffer.get_mut(self.escrita) {
            *posicao = entrada;
        }
        let segunda = (self.fase + 0.5).fract();
        let saida = self.ler(self.fase) * (PI * self.fase).sin().powi(2)
            + self.ler(segunda) * (PI * segunda).sin().powi(2);
        self.fase += (1.0 - self.razao) / self.janela;
        self.fase = self.fase.rem_euclid(1.0);
        self.escrita = (self.escrita + 1) & mascara;
        saida
    }

    /// Lê a cabeça na fase dada (atraso = fase × janela), com interpolação linear.
    fn ler(&self, fase: f32) -> f32 {
        let mascara = TAMANHO_BUFFER - 1;
        let atraso = ATRASO_MINIMO + fase * self.janela;
        let inteiro = atraso.floor();
        let fracao = atraso - inteiro;
        #[allow(
            clippy::cast_sign_loss,
            reason = "atraso sempre positivo e menor que o buffer"
        )]
        let deslocamento = inteiro as usize;
        let indice = (self.escrita + TAMANHO_BUFFER - deslocamento) & mascara;
        let anterior = (indice + TAMANHO_BUFFER - 1) & mascara;
        let atual = self.buffer.get(indice).copied().unwrap_or(0.0);
        let mais_antigo = self.buffer.get(anterior).copied().unwrap_or(0.0);
        atual + (mais_antigo - atual) * fracao
    }

    /// Zera o histórico.
    pub fn resetar(&mut self) {
        self.buffer.fill(0.0);
        self.fase = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frequência estimada por cruzamentos de zero.
    fn frequencia(sinal: &[f32], taxa: f32) -> f32 {
        let cruzamentos = sinal
            .windows(2)
            .filter(|par| par[0] <= 0.0 && par[1] > 0.0)
            .count();
        cruzamentos as f32 * taxa / sinal.len() as f32
    }

    #[test]
    fn uma_oitava_acima_dobra_a_frequencia() {
        let taxa = 48_000.0;
        let mut tom = MudancaTom::new(1_600.0);
        tom.definir_semitons(12.0);
        let saida: Vec<f32> = (0..48_000)
            .map(|i| tom.processar_amostra((2.0 * PI * 200.0 * i as f32 / taxa).sin()))
            .collect();
        let estimada = frequencia(&saida[4_800..], taxa);
        assert!((estimada - 400.0).abs() < 25.0, "{estimada}");
    }

    #[test]
    fn sem_deslocamento_mantem_a_frequencia_e_o_nivel() {
        let taxa = 48_000.0;
        let mut tom = MudancaTom::new(1_600.0);
        tom.definir_semitons(0.0);
        let saida: Vec<f32> = (0..24_000)
            .map(|i| tom.processar_amostra(0.5 * (2.0 * PI * 300.0 * i as f32 / taxa).sin()))
            .collect();
        let pico = saida[4_800..].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
        assert!((pico - 0.5).abs() < 0.05, "{pico}");
        assert!((frequencia(&saida[4_800..], taxa) - 300.0).abs() < 10.0);
    }
}
