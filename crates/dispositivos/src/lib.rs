//! Camada de infraestrutura de dispositivos de áudio (`cpal` / WASAPI / VB-Cable) e CPU.
//!
//! Este é o único crate do workspace autorizado a conter blocos `unsafe` isolados
//! para controle de registradores de áudio da CPU e integração com APIs nativas.

#![allow(
    unsafe_code,
    reason = "Controle dos bits FTZ/DAZ do registrador MXCSR em x86_64 para a thread de áudio"
)]

pub mod cpu;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::debug;

pub use cpu::{ativar_flush_to_zero, esta_flush_to_zero_ativo, GuardaFlushToZero};

/// Falhas ao consultar, abrir ou manter dispositivos de áudio do sistema.
#[derive(Debug, Error)]
pub enum ErroDispositivo {
    /// Ocorreu um erro ao consultar os dispositivos disponíveis no host de áudio.
    #[error("Não foi possível consultar os dispositivos de áudio: {0}.")]
    Consulta(String),
}

/// Direção do fluxo de um dispositivo de áudio no sistema operacional.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoDispositivo {
    /// Dispositivo de captura (microfone físico ou entrada virtual).
    Entrada,
    /// Dispositivo de reprodução (fone de ouvido, caixa de som ou `CABLE Input`).
    Saida,
}

/// Informações resumidas de um dispositivo de áudio enumerado para exibição na interface.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumoDispositivo {
    /// Nome amigável reportado pelo sistema operacional.
    pub nome: String,
    /// Direção do dispositivo (entrada ou saída).
    pub tipo: TipoDispositivo,
    /// Indica se é o dispositivo padrão atual do sistema na sua categoria.
    pub padrao: bool,
}

/// Retorna o nome do backend de áudio padrão suportado pela plataforma atual.
#[must_use]
pub fn backend_padrao() -> &'static str {
    #[cfg(windows)]
    let nome = cpal::default_host().id().name();

    #[cfg(not(windows))]
    let nome = "stub-multiplataforma";

    debug!(backend = nome, "dispositivo.backend.padrao");
    nome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_padrao_retorna_identificador_nao_vazio() {
        let backend = backend_padrao();
        assert_ne!(backend, "");
    }
}
