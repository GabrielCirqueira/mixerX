//! Estado compartilhado mantido pelo runtime do Tauri na camada de controle.

use std::sync::Arc;

use motor::ParametrosAtomicos;
use presets::Preset;

/// Estado global gerenciado pelo Tauri na thread da interface.
#[derive(Debug)]
pub struct EstadoApp {
    /// Parâmetros atômicos contínuos compartilhados com o motor de áudio.
    pub parametros: Arc<ParametrosAtomicos>,
    /// Preset inicial carregado na abertura da aplicação.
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
