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

#[tauri::command]
pub async fn ajustar_efeito(
    ajuste: AjusteEfeito,
    estado: State<'_, EstadoApp>,
) -> Result<PresetAtual, ErroComando> {
    estado.ajustar_efeito(ajuste)
}

#[tauri::command]
pub async fn efeitos_padrao() -> Result<EfeitosPreset, ErroComando> {
    Ok(EfeitosPreset::default())
}

pub const PONTOS_CURVA: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RespostaEq {
    pub frequencias_hz: Vec<f32>,
    pub ganhos_db: Vec<f32>,
}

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

#[tauri::command]
pub async fn frequencias_espectro() -> Result<Vec<f32>, ErroComando> {
    Ok(frequencias_das_bandas())
}

fn taxa() -> TaxaAmostragem {
    TAXA_INTERNA
}
