//! Monitor nos fones e "Testar meu mic" (gravação A/B de 10 s).

use dsp::Decibeis;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::ciclo_vida::Dispositivo;
use crate::erro::{CodigoErro, ErroComando};
use crate::estado::{travar, EstadoApp};
use crate::retorno::{parece_alto_falante, AjusteMonitor, EstadoTeste, StatusMonitor, VersaoTeste};

/// Volume mínimo e máximo do monitor, em dB.
const VOLUME_MINIMO_DB: f32 = -60.0;
const VOLUME_MAXIMO_DB: f32 = 6.0;

fn status(estado: &EstadoApp) -> StatusMonitor {
    let volume_db = travar(&estado.configuracao).monitor.volume_db;
    let audio = travar(&estado.audio);
    let dispositivo = audio.monitor().map(Dispositivo::from);
    let aviso_alto_falante = dispositivo
        .as_ref()
        .is_some_and(|fones| parece_alto_falante(&fones.nome));
    StatusMonitor {
        ativo: dispositivo.is_some(),
        dispositivo,
        #[allow(clippy::cast_precision_loss, reason = "volume em dB inteiros")]
        volume_db: volume_db as f32,
        fonte: audio.controle().parametros().monitor().fonte().ler().into(),
        aviso_alto_falante,
    }
}

/// Situação do monitor.
#[tauri::command]
pub async fn status_monitor(estado: State<'_, EstadoApp>) -> Result<StatusMonitor, ErroComando> {
    Ok(status(&estado))
}

/// Liga, desliga ou ajusta o monitor (o volume e os fones ficam salvos; ligado não).
#[tauri::command]
pub async fn definir_monitor(
    ajuste: AjusteMonitor,
    estado: State<'_, EstadoApp>,
) -> Result<StatusMonitor, ErroComando> {
    let volume = ajuste.volume_db.clamp(VOLUME_MINIMO_DB, VOLUME_MAXIMO_DB);
    estado.alterar_configuracao(|configuracao| {
        configuracao
            .monitor
            .dispositivo
            .clone_from(&ajuste.dispositivo);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "volume limitado a −60..6 dB"
        )]
        let inteiro = volume.round() as i32;
        configuracao.monitor.volume_db = inteiro;
    })?;
    {
        let mut audio = travar(&estado.audio);
        let parametros = audio.controle().parametros().monitor();
        parametros
            .volume()
            .definir(Decibeis::try_from(volume).unwrap_or(Decibeis::ZERO));
        parametros.fonte().definir(ajuste.fonte.into());
        let em_uso = audio.monitor().map(|fones| fones.id.as_str().to_owned());
        if !ajuste.ativo {
            audio.desligar_monitor();
        } else if em_uso.is_none() || em_uso != ajuste.dispositivo {
            audio.ligar_monitor(ajuste.dispositivo.as_deref())?;
        }
    }
    Ok(status(&estado))
}

/// Começa a gravar 10 s do microfone cru e do tratado.
#[tauri::command]
pub async fn iniciar_teste_mic(estado: State<'_, EstadoApp>) -> Result<EstadoTeste, ErroComando> {
    let mut audio = travar(&estado.audio);
    audio.iniciar_teste()?;
    Ok(audio.estado_teste())
}

/// Situação do teste.
#[tauri::command]
pub async fn estado_teste_mic(estado: State<'_, EstadoApp>) -> Result<EstadoTeste, ErroComando> {
    Ok(travar(&estado.audio).estado_teste())
}

/// Toca a gravação no monitor, começando pela versão escolhida.
#[tauri::command]
pub async fn tocar_teste_mic(
    versao: VersaoTeste,
    estado: State<'_, EstadoApp>,
) -> Result<EstadoTeste, ErroComando> {
    let mut audio = travar(&estado.audio);
    audio
        .controle()
        .parametros()
        .monitor()
        .versao()
        .definir(versao.into());
    audio.tocar_teste()?;
    Ok(audio.estado_teste())
}

/// Troca a versão (A/B) durante a reprodução, sem parar.
#[tauri::command]
pub async fn escolher_versao_teste(
    versao: VersaoTeste,
    estado: State<'_, EstadoApp>,
) -> Result<EstadoTeste, ErroComando> {
    let audio = travar(&estado.audio);
    audio
        .controle()
        .parametros()
        .monitor()
        .versao()
        .definir(versao.into());
    Ok(audio.estado_teste())
}

/// Para a reprodução.
#[tauri::command]
pub async fn parar_teste_mic(estado: State<'_, EstadoApp>) -> Result<EstadoTeste, ErroComando> {
    let mut audio = travar(&estado.audio);
    audio.parar_teste()?;
    Ok(audio.estado_teste())
}

/// Escolhe uma pasta e grava `mixerx-original.wav` e `mixerx-com-mixerx.wav`.
#[tauri::command]
pub async fn exportar_teste_mic(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<(), ErroComando> {
    let pasta = app
        .dialog()
        .file()
        .set_title("Onde salvar os dois arquivos .wav")
        .blocking_pick_folder()
        .and_then(|pasta| pasta.into_path().ok())
        .ok_or_else(|| ErroComando {
            codigo: CodigoErro::Cancelado,
            mensagem: "Operação cancelada.".to_owned(),
        })?;
    travar(&estado.audio).exportar_teste(&pasta)
}
