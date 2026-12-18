//! Comandos da atualização automática.

use tauri::async_runtime::spawn_blocking;
use tauri::AppHandle;

use crate::atualizacao::{self, AtualizacaoDisponivel};
use crate::erro::ErroComando;

#[tauri::command]
pub async fn verificar_atualizacao() -> Result<Option<AtualizacaoDisponivel>, ErroComando> {
    spawn_blocking(atualizacao::verificar)
        .await
        .map_err(|_erro| ErroComando::interno("A consulta de atualização foi interrompida."))?
}

#[tauri::command]
pub async fn instalar_atualizacao(app: AppHandle) -> Result<(), ErroComando> {
    spawn_blocking(move || atualizacao::instalar(&app))
        .await
        .map_err(|_erro| ErroComando::interno("A atualização foi interrompida."))?
}

#[tauri::command]
pub async fn concluir_atualizacao(app: AppHandle) -> Result<(), ErroComando> {
    atualizacao::concluir(&app)
}
