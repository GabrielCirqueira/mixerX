//! Modelos serializáveis de configuração e presets do `MixerX`.

use serde::{Deserialize, Serialize};
use serde_json::Error as ErroJson;
use thiserror::Error;

/// Versão atual do schema JSON dos arquivos de preset.
pub const VERSAO_SCHEMA_ATUAL: u32 = 1;

/// Falhas de leitura, escrita ou migração de presets.
#[derive(Debug, Error)]
pub enum ErroPreset {
    /// O conteúdo JSON não pôde ser serializado ou desserializado.
    #[error("Não foi possível processar o JSON do preset.")]
    Serializacao(#[from] ErroJson),
}

/// Estrutura base de um preset salvo (DTO puro, separado do estado interno de DSP).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Preset {
    /// Versão do formato do preset para migração incremental.
    pub versao: u32,
    /// Nome legível exibido para o usuário.
    pub nome: String,
    /// Estado inicial do bypass global ao carregar o preset.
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
