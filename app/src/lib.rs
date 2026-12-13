//! Ponto de montagem da aplicação Tauri, plugins, estado gerenciado e comandos.

pub mod comandos;
pub mod estado;

use anyhow::{Context, Result};
use estado::EstadoApp;
use tauri::{generate_context, generate_handler, Builder};
use tauri_plugin_autostart::{init as iniciar_autostart, MacosLauncher};
use tauri_plugin_global_shortcut::Builder as AtalhoGlobalBuilder;
use tauri_plugin_store::Builder as StoreBuilder;
use tracing::error;
use tracing_subscriber::{fmt, EnvFilter};

/// Inicializa a telemetria de logs e sobe o runtime principal do Tauri.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn executar() {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt().with_env_filter(filtro).init();

    if let Err(erro) = iniciar_tauri() {
        error!(erro = ?erro, "app.tauri.inicializar.falhou");
    }
}

fn iniciar_tauri() -> Result<()> {
    Builder::default()
        .manage(EstadoApp::default())
        .plugin(StoreBuilder::new().build())
        .plugin(AtalhoGlobalBuilder::new().build())
        .plugin(iniciar_autostart(MacosLauncher::LaunchAgent, None))
        .invoke_handler(generate_handler![comandos::status_ambiente])
        .run(generate_context!())
        .context("Falha ao inicializar o runtime do Tauri")
}
