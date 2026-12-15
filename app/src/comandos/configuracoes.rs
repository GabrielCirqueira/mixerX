use presets::ConfiguracaoApp;
use tauri::{AppHandle, State};

use crate::{atalhos, sistema};

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};

#[tauri::command]
pub async fn ler_configuracao(
    estado: State<'_, EstadoApp>,
) -> Result<ConfiguracaoApp, ErroComando> {
    Ok(travar(&estado.configuracao).clone())
}

#[tauri::command]
pub async fn salvar_configuracao(
    configuracao: ConfiguracaoApp,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<ConfiguracaoApp, ErroComando> {
    atalhos::validar(&configuracao.atalhos)?;
    let anterior = travar(&estado.configuracao).clone();
    let salva = estado.alterar_configuracao(|atual| *atual = configuracao)?;
    if let Err(erro) = sistema::aplicar_configuracao(&app, &salva) {
        estado.alterar_configuracao(|atual| *atual = anterior.clone())?;
        let _restaurado = sistema::aplicar_configuracao(&app, &anterior);
        return Err(erro);
    }
    Ok(salva)
}
