//! Ajuste dos efeitos em tempo real.

use dsp::{frequencias_logaritmicas, resposta_em_frequencia, Decibeis, TaxaAmostragem};
use motor::montagem::banda_dsp;
use motor::{frequencias_das_bandas, TAXA_INTERNA};
use presets::{ConfigEq, EfeitosPreset};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::sessao::{AjusteEfeito, PresetAtual};

/// Ajusta um efeito (configuração completa, inclusive ligado/desligado) e aplica no áudio.
#[tauri::command]
pub async fn ajustar_efeito(
    ajuste: AjusteEfeito,
    estado: State<'_, EstadoApp>,
) -> Result<PresetAtual, ErroComando> {
    estado.ajustar_efeito(ajuste)
}

/// Valores padrão de todos os efeitos (o duplo clique num controle volta a eles).
#[tauri::command]
pub async fn efeitos_padrao() -> Result<EfeitosPreset, ErroComando> {
    Ok(EfeitosPreset::default())
}

/// Pontos da curva do EQ.
pub const PONTOS_CURVA: usize = 256;

/// Curva do equalizador: ganho em dB em frequências log de 20 Hz a 20 kHz.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RespostaEq {
    /// Frequências, em Hz.
    pub frequencias_hz: Vec<f32>,
    /// Ganho em cada frequência, em dB (0 = plano).
    pub ganhos_db: Vec<f32>,
}

/// Calcula a curva das 6 bandas (o EQ desligado é plano).
#[tauri::command]
pub async fn resposta_eq(eq: ConfigEq) -> Result<RespostaEq, ErroComando> {
    let frequencias_hz = frequencias_logaritmicas(PONTOS_CURVA);
    let ganhos_db = if eq.ativo {
        let bandas: Vec<_> = eq.bandas.iter().map(banda_dsp).collect();
        resposta_em_frequencia(&bandas, &frequencias_hz, taxa())
            .into_iter()
            .map(Decibeis::valor)
            .collect()
    } else {
        vec![0.0; frequencias_hz.len()]
    };
    Ok(RespostaEq {
        frequencias_hz,
        ganhos_db,
    })
}

/// Frequência central de cada banda do espectro (eixo do desenho).
#[tauri::command]
pub async fn frequencias_espectro() -> Result<Vec<f32>, ErroComando> {
    Ok(frequencias_das_bandas())
}

fn taxa() -> TaxaAmostragem {
    TAXA_INTERNA
}
