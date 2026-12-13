//! Iniciar, parar, bypass e status do motor.

use tauri::{AppHandle, State};

use crate::ciclo_vida::StatusMotor;
use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::eventos::{MotorEstado, PresetAlterado};
use crate::telemetria::emitir;

/// Estado do motor.
#[tauri::command]
pub async fn status_motor(estado: State<'_, EstadoApp>) -> Result<StatusMotor, ErroComando> {
    Ok(estado.status_motor())
}

/// Abre os dispositivos salvos e liga o áudio.
#[tauri::command]
pub async fn iniciar_motor(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusMotor, ErroComando> {
    let resultado = estado.reiniciar_audio();
    emitir(&app, &MotorEstado(estado.status_motor()));
    resultado
}

/// Para o áudio.
#[tauri::command]
pub async fn parar_motor(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusMotor, ErroComando> {
    estado.parar_audio();
    let status = estado.status_motor();
    emitir(&app, &MotorEstado(status.clone()));
    Ok(status)
}

/// Liga ou desliga o bypass geral (o áudio passa sem efeitos, com *crossfade*).
#[tauri::command]
pub async fn definir_bypass_geral(
    bypass: bool,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusMotor, ErroComando> {
    let atual = estado.definir_bypass(bypass)?;
    let status = estado.status_motor();
    emitir(&app, &MotorEstado(status.clone()));
    emitir(&app, &PresetAlterado(atual));
    Ok(status)
}
