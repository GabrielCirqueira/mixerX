use motor::ParametrosAtomicos;
use presets::Preset;
use std::sync::Arc;

/// Estado global gerenciado pelo Tauri na thread da interface.
pub struct EstadoApp {
    pub parametros: Arc<ParametrosAtomicos>,
    pub preset_inicial: Preset,
}

impl Default for EstadoApp {
    fn default() -> Self {
        Self {
            parametros: Arc::new(ParametrosAtomicos::default()),
            preset_inicial: Preset::default(),
        }
    }
}
