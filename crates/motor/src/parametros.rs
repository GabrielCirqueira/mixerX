//! Parâmetros atômicos contínuos lidos pela thread de áudio sem bloqueio.

use std::sync::atomic::{AtomicBool, Ordering};

use atomic_float::AtomicF32;

/// Parâmetros contínuos compartilhados entre interface e áudio sem locks.
#[derive(Debug)]
pub struct ParametrosAtomicos {
    ganho_entrada_db: AtomicF32,
    ganho_saida_db: AtomicF32,
    bypass_geral: AtomicBool,
}

impl Default for ParametrosAtomicos {
    fn default() -> Self {
        Self {
            ganho_entrada_db: AtomicF32::new(0.0),
            ganho_saida_db: AtomicF32::new(0.0),
            bypass_geral: AtomicBool::new(false),
        }
    }
}

impl ParametrosAtomicos {
    /// Lê o ganho de entrada alvo em dBFS.
    pub fn ganho_entrada_db(&self) -> f32 {
        self.ganho_entrada_db.load(Ordering::Relaxed)
    }

    /// Lê o ganho de saída alvo em dBFS.
    pub fn ganho_saida_db(&self) -> f32 {
        self.ganho_saida_db.load(Ordering::Relaxed)
    }

    /// Informa se o bypass geral da cadeia está ativo.
    pub fn bypass_ativo(&self) -> bool {
        self.bypass_geral.load(Ordering::Relaxed)
    }
}
