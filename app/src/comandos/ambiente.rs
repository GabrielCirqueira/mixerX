//! Informações do app.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::erro::ErroComando;

/// Versão e backend de áudio.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InfoApp {
    /// Versão do app.
    pub versao: String,
    /// Backend de áudio da plataforma.
    pub backend_audio: String,
}

/// Versão e backend de áudio.
#[tauri::command]
pub async fn info_app() -> Result<InfoApp, ErroComando> {
    Ok(InfoApp {
        versao: env!("CARGO_PKG_VERSION").to_owned(),
        backend_audio: dispositivos::backend_padrao().to_owned(),
    })
}
