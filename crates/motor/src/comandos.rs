//! Comandos discretos enviados da thread de controle para a thread de áudio pela fila `rtrb`.

use crate::cadeia::CadeiaPreparada;
use crate::efeito::{Bypass, Estado};

/// Capacidade padrão da fila de comandos.
pub const CAPACIDADE_FILA_COMANDOS: usize = 64;

/// Um comando aplicado no início do próximo bloco de áudio.
#[derive(Debug)]
pub enum ComandoMotor {
    /// Troca a cadeia ativa; a antiga volta pela fila de descarte.
    SubstituirCadeia(CadeiaPreparada),
    /// Liga ou desliga o bypass geral.
    DefinirBypassGeral(Bypass),
    /// Ativa ou ignora um efeito da cadeia ativa.
    DefinirEstadoEfeito {
        /// Posição do efeito na cadeia.
        indice: usize,
        /// Novo estado.
        estado: Estado,
    },
    /// Zera o estado interno de todos os efeitos.
    Resetar,
}
