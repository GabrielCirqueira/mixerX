use dsp::Processador;
use presets::Preset;

/// Lista ordenada de processadores executada na thread de áudio.
#[derive(Default)]
pub struct Cadeia {
    estagios: Vec<Box<dyn Processador>>,
}

impl Cadeia {
    pub fn nova() -> Self {
        Self::default()
    }

    /// Ponto de extensão futuro para montar a cadeia a partir de um `Preset`.
    pub fn a_partir_do_preset(preset: &Preset) -> Self {
        tracing::debug!(nome_preset = %preset.nome, "Preparando cadeia inicial vazia");
        Self::nova()
    }

    pub fn quantidade_estagios(&self) -> usize {
        self.estagios.len()
    }
}
