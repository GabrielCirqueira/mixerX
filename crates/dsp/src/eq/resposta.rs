//! Curva de resposta do equalizador, para a interface desenhar (thread de controle).

use crate::eq::banda::ConfigBanda;
use crate::unidades::{Decibeis, TaxaAmostragem};

/// Ganho total das bandas (ativas) em cada frequência, em dB. Aloca: não use no áudio.
#[must_use]
pub fn resposta_em_frequencia(
    bandas: &[ConfigBanda],
    frequencias: &[f32],
    taxa: TaxaAmostragem,
) -> Vec<Decibeis> {
    let coeficientes: Vec<_> = bandas
        .iter()
        .map(|banda| banda.coeficientes(taxa))
        .collect();
    frequencias
        .iter()
        .map(|&frequencia| {
            let total: f32 = coeficientes
                .iter()
                .map(|coeficiente| coeficiente.resposta_db(frequencia, taxa))
                .sum();
            Decibeis::try_from(total.clamp(Decibeis::MINIMO.valor(), Decibeis::MAXIMO.valor()))
                .unwrap_or(Decibeis::SILENCIO)
        })
        .collect()
}

/// Frequências espaçadas em escala logarítmica de 20 Hz a 20 kHz (eixo do gráfico).
#[must_use]
pub fn frequencias_logaritmicas(pontos: usize) -> Vec<f32> {
    let (inicio, fim) = (20.0_f32.ln(), 20_000.0_f32.ln());
    #[allow(clippy::cast_precision_loss, reason = "poucas centenas de pontos")]
    let passos = pontos.saturating_sub(1).max(1) as f32;
    (0..pontos)
        .map(|indice| {
            #[allow(clippy::cast_precision_loss, reason = "poucas centenas de pontos")]
            let fracao = indice as f32 / passos;
            (inicio + (fim - inicio) * fracao).exp()
        })
        .collect()
}
