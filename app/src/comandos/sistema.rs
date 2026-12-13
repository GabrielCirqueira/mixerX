//! Mudo, aviso da bandeja e sair.

use tauri::{AppHandle, Manager, State};

use crate::ciclo_vida::StatusMotor;
use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::sistema;

/// Muta ou desmuta (silêncio para o Discord, rampa sem estalo).
#[tauri::command]
pub async fn definir_mudo(mudo: bool, app: AppHandle) -> Result<StatusMotor, ErroComando> {
    Ok(sistema::definir_mudo(&app, mudo))
}

/// O usuário leu o aviso "o MixerX continua na bandeja": esconde a janela.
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

/// Sai de verdade (salva e fecha os streams).
#[tauri::command]
pub async fn sair_do_app(app: AppHandle) -> Result<(), ErroComando> {
    app.exit(0);
    Ok(())
}
