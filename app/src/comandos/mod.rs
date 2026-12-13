use crate::estado::EstadoApp;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusAmbiente {
    pub nome_app: &'static str,
    pub versao: &'static str,
    pub backend_audio: &'static str,
    pub preset_ativo: String,
    pub bypass_ativo: bool,
}

/// Comando inicial de diagnóstico para validar a ponte Tauri ↔ React.
#[tauri::command]
pub fn status_ambiente(estado: State<'_, EstadoApp>) -> StatusAmbiente {
    StatusAmbiente {
        nome_app: "MixerX",
        versao: env!("CARGO_PKG_VERSION"),
        backend_audio: dispositivos::backend_padrao(),
        preset_ativo: estado.preset_inicial.nome.clone(),
        bypass_ativo: estado.parametros.bypass_ativo(),
    }
}
