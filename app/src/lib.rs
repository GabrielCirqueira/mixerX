pub mod comandos;
pub mod estado;

use anyhow::Context;
use estado::EstadoApp;
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn executar() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    if let Err(erro) = iniciar_tauri() {
        tracing::error!("Erro fatal ao iniciar o MixerX: {erro:#}");
    }
}

fn iniciar_tauri() -> anyhow::Result<()> {
    tauri::Builder::default()
        .manage(EstadoApp::default())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![comandos::status_ambiente])
        .run(tauri::generate_context!())
        .context("Falha ao inicializar o runtime do Tauri")
}
