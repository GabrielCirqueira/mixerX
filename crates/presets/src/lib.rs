//! Modelos serializáveis de configuração e presets do MixerX.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const VERSAO_SCHEMA_ATUAL: u32 = 1;

#[derive(Debug, Error)]
pub enum ErroPreset {
    #[error("Falha ao serializar ou desserializar preset: {0}")]
    Serializacao(#[from] serde_json::Error),
}

/// Estrutura base de um preset salvo (DTO puro, separado do estado interno de DSP).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Preset {
    pub versao: u32,
    pub nome: String,
    pub bypass_geral: bool,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            versao: VERSAO_SCHEMA_ATUAL,
            nome: String::from("Padrão"),
            bypass_geral: false,
        }
    }
}
