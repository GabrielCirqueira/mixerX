//! Configuração do app.

use presets::ConfiguracaoApp;
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};

/// Configuração atual.
#[tauri::command]
pub async fn ler_configuracao(
    estado: State<'_, EstadoApp>,
) -> Result<ConfiguracaoApp, ErroComando> {
    Ok(travar(&estado.configuracao).clone())
}

/// Substitui e salva a configuração.
#[tauri::command]
pub async fn salvar_configuracao(
    configuracao: ConfiguracaoApp,
    estado: State<'_, EstadoApp>,
) -> Result<ConfiguracaoApp, ErroComando> {
    estado.alterar_configuracao(|atual| *atual = configuracao)
}
