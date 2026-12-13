//! Camada de infraestrutura de dispositivos de áudio (`cpal` / WASAPI / VB-Cable).
//! A captura e o roteamento em tempo real serão implementados nas próximas fases.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroDispositivo {
    #[error("Falha ao consultar dispositivos de áudio: {0}")]
    Consulta(String),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoDispositivo {
    Entrada,
    Saida,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumoDispositivo {
    pub nome: String,
    pub tipo: TipoDispositivo,
    pub padrao: bool,
}

/// Retorna o nome do backend de áudio padrão suportado pela plataforma atual.
pub fn backend_padrao() -> &'static str {
    let nome = cpal::default_host().id().name();
    tracing::debug!(backend = nome, "Backend de áudio padrão detectado");
    nome
}
