//! Microfones, saídas e VB-Cable.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, State};

use crate::ciclo_vida::{listar_destinos, listar_microfones, Dispositivo, StatusMotor};
use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::eventos::MotorEstado;
use crate::telemetria::emitir;

/// Página oficial do VB-Audio Virtual Cable.
pub const URL_VB_CABLE: &str = "https://vb-audio.com/Cable/";

/// Situação do VB-Cable.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusCaboVirtual {
    /// Encontrado entre as saídas.
    pub instalado: bool,
    /// Nome da saída encontrada.
    pub nome: Option<String>,
    /// Onde baixar.
    pub url_download: String,
}

/// Microfones do sistema (sem o VB-Cable).
#[tauri::command]
pub async fn listar_entradas() -> Result<Vec<Dispositivo>, ErroComando> {
    listar_microfones()
}

/// Saídas do sistema.
#[tauri::command]
pub async fn listar_saidas() -> Result<Vec<Dispositivo>, ErroComando> {
    listar_destinos()
}

/// Procura o VB-Cable.
#[tauri::command]
pub async fn status_cabo_virtual() -> Result<StatusCaboVirtual, ErroComando> {
    Ok(StatusCaboVirtual {
        instalado: dispositivos::detectar_cabo_virtual().is_ok(),
        nome: dispositivos::detectar_cabo_virtual()
            .ok()
            .map(|info| info.nome),
        url_download: URL_VB_CABLE.to_owned(),
    })
}

/// Escolhe o microfone, salva e reabre o áudio.
#[tauri::command]
pub async fn escolher_entrada(
    id: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusMotor, ErroComando> {
    estado.alterar_configuracao(|configuracao| configuracao.dispositivo_entrada = Some(id))?;
    reabrir(&estado, &app)
}

/// Escolhe a saída, salva e reabre o áudio.
#[tauri::command]
pub async fn escolher_saida(
    id: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusMotor, ErroComando> {
    estado.alterar_configuracao(|configuracao| configuracao.dispositivo_saida = Some(id))?;
    reabrir(&estado, &app)
}

fn reabrir(estado: &EstadoApp, app: &AppHandle) -> Result<StatusMotor, ErroComando> {
    let resultado = estado.reiniciar_audio();
    emitir(app, &MotorEstado(estado.status_motor()));
    resultado
}
