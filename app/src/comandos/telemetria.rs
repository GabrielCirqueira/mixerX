//! Canal de telemetria.

use tauri::ipc::Channel;
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};
use crate::telemetria::PacoteTelemetria;

/// Registra o canal por onde a interface recebe a telemetria (~30 Hz). Um novo substitui o anterior.
#[tauri::command]
pub async fn abrir_canal_telemetria(
    canal: Channel<PacoteTelemetria>,
    estado: State<'_, EstadoApp>,
) -> Result<(), ErroComando> {
    travar(&estado.canal).abrir(canal);
    Ok(())
}
