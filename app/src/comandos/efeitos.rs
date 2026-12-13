//! Ajuste dos efeitos em tempo real.

use tauri::State;

use crate::erro::ErroComando;
use crate::estado::EstadoApp;
use crate::sessao::{AjusteEfeito, PresetAtual};

/// Ajusta um efeito (configuração completa, inclusive ligado/desligado) e aplica no áudio.
#[tauri::command]
pub async fn ajustar_efeito(
    ajuste: AjusteEfeito,
    estado: State<'_, EstadoApp>,
) -> Result<PresetAtual, ErroComando> {
    estado.ajustar_efeito(ajuste)
}
