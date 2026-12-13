use atomic_float::AtomicF32;
use std::sync::atomic::{AtomicBool, Ordering};

/// Parâmetros contínuos compartilhados entre interface e áudio sem locks.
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
    pub fn ganho_entrada_db(&self) -> f32 {
        self.ganho_entrada_db.load(Ordering::Relaxed)
    }

    pub fn ganho_saida_db(&self) -> f32 {
        self.ganho_saida_db.load(Ordering::Relaxed)
    }

    pub fn bypass_ativo(&self) -> bool {
        self.bypass_geral.load(Ordering::Relaxed)
    }
}
