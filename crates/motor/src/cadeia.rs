//! Estrutura ordenada de processadores de áudio da cadeia em tempo real.

use std::fmt;

use dsp::Processador;
use presets::Preset;
use tracing::debug;

/// Lista ordenada de processadores executada na thread de áudio.
#[derive(Default)]
pub struct Cadeia {
    estagios: Vec<Box<dyn Processador>>,
}

impl fmt::Debug for Cadeia {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatador
            .debug_struct("Cadeia")
            .field("quantidade_estagios", &self.estagios.len())
            .finish()
    }
}

impl Cadeia {
    /// Cria uma cadeia inicialmente vazia.
    pub fn nova() -> Self {
        Self::default()
    }

    /// Monta uma cadeia de processamento a partir de um [`Preset`].
    pub fn a_partir_do_preset(preset: &Preset) -> Self {
        debug!(nome_preset = %preset.nome, "motor.cadeia.preparar_inicial");
        Self::nova()
    }

    /// Quantidade atual de estágios ativos na cadeia.
    pub fn quantidade_estagios(&self) -> usize {
        self.estagios.len()
    }
}
