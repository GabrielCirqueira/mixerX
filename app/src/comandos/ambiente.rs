use serde::{Deserialize, Serialize};
use specta::Type;

use crate::erro::ErroComando;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InfoApp {
    pub versao: String,
    pub backend_audio: String,
}

#[tauri::command]
pub async fn info_app() -> Result<InfoApp, ErroComando> {
    Ok(InfoApp {
        versao: env!("CARGO_PKG_VERSION").to_owned(),
        backend_audio: dispositivos::backend_padrao().to_owned(),
    })
}
