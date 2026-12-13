//! Comandos expostos pela aplicação Tauri para a interface React.

use serde::Serialize;
use tauri::State;

use crate::estado::EstadoApp;

/// Resumo de diagnóstico do ambiente do aplicativo.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusAmbiente {
    /// Nome oficial da aplicação.
    pub nome_app: &'static str,
    /// Versão semântica compilada no binário.
    pub versao: &'static str,
    /// Nome do backend de áudio padrão ativo na plataforma.
    pub backend_audio: &'static str,
    /// Nome do preset inicialmente carregado.
    pub preset_ativo: String,
    /// Indica se o bypass global de processamento está ativo.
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
        bypass_ativo: estado.preset_inicial.bypass_geral,
    }
}
