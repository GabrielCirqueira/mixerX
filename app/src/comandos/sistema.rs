use tauri::{AppHandle, Manager, State};

use crate::ciclo_vida::StatusMotor;
use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::sistema;

#[tauri::command]
pub async fn definir_mudo(mudo: bool, app: AppHandle) -> Result<StatusMotor, ErroComando> {
    Ok(sistema::definir_mudo(&app, mudo))
}

#[tauri::command]
pub async fn confirmar_aviso_bandeja(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<(), ErroComando> {
    estado
        .alterar_configuracao(|configuracao| configuracao.interface.aviso_bandeja_visto = true)?;
    if let Some(janela) = app.get_webview_window("main") {
        janela
            .hide()
            .map_err(|erro| ErroComando::interno(&erro.to_string()))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn sair_do_app(app: AppHandle) -> Result<(), ErroComando> {
    app.exit(0);
    Ok(())
}
