//! Sobreposição "MUTADO" no canto da tela: sem borda, sempre no topo e clicável através.

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};
use tracing::warn;

use crate::estado::{travar, EstadoApp};

const ROTULO: &str = "overlay";
const LARGURA: f64 = 170.0;
const ALTURA: f64 = 46.0;
const MARGEM: i32 = 24;

/// Cria a janela escondida (uma vez, no início).
///
/// # Errors
///
/// Se o sistema recusar a janela.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let janela =
        WebviewWindowBuilder::new(app, ROTULO, WebviewUrl::App("index.html#overlay".into()))
            .title("MixerX: mutado")
            .inner_size(LARGURA, ALTURA)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .shadow(false)
            .visible(false)
            .build()?;
    if let Some(monitor) = janela.primary_monitor()? {
        let escala = monitor.scale_factor();
        let largura = monitor.size().width;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "dimensões de tela cabem em i32"
        )]
        let x = i32::try_from(largura).unwrap_or(1920) - (LARGURA * escala) as i32 - MARGEM;
        janela.set_position(PhysicalPosition::new(x, MARGEM))?;
    }
    janela.set_ignore_cursor_events(true)?;
    Ok(())
}

/// Mostra com o microfone mutado (se o usuário quiser o overlay); esconde caso contrário.
pub fn atualizar(app: &AppHandle, mudo: bool) {
    let mostrar = mudo
        && travar(&app.state::<EstadoApp>().configuracao)
            .interface
            .mostrar_overlay_mudo;
    let Some(janela) = app.get_webview_window(ROTULO) else {
        return;
    };
    let resultado = if mostrar {
        janela.show()
    } else {
        janela.hide()
    };
    if let Err(erro) = resultado {
        warn!(%erro, "overlay.falhou");
    }
}
