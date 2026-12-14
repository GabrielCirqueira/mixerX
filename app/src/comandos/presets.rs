//! Presets: lista, troca e gerência (importar/exportar com diálogo nativo do Rust).

use presets::{presets_de_fabrica, Preset, PresetId, ResumoPreset, EXTENSAO_EXPORTACAO};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::erro::{CodigoErro, ErroComando};
use crate::estado::{travar, EstadoApp};
use crate::eventos::PresetAlterado;
use crate::sessao::PresetAtual;
use crate::telemetria::emitir;

/// Fábrica e usuário.
#[tauri::command]
pub async fn listar_presets(
    estado: State<'_, EstadoApp>,
) -> Result<Vec<ResumoPreset>, ErroComando> {
    Ok(travar(&estado.presets).listar()?)
}

/// Os perfis prontos completos (para a interface mostrar o que foi mudado em relação a eles).
#[tauri::command]
pub async fn perfis_prontos() -> Result<Vec<Preset>, ErroComando> {
    Ok(presets_de_fabrica())
}

/// O preset tocando agora.
#[tauri::command]
pub async fn preset_atual(estado: State<'_, EstadoApp>) -> Result<PresetAtual, ErroComando> {
    Ok(travar(&estado.presets).atual())
}

/// Troca de preset durante o áudio, sem estalo.
#[tauri::command]
pub async fn aplicar_preset(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetAtual, ErroComando> {
    let atual = estado.trocar_preset(&id)?;
    emitir(&app, &PresetAlterado(atual.clone()));
    Ok(atual)
}

/// Grava agora os ajustes pendentes.
#[tauri::command]
pub async fn salvar_preset(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetAtual, ErroComando> {
    let atual = estado.salvar_preset()?;
    emitir(&app, &PresetAlterado(atual.clone()));
    Ok(atual)
}

/// Salva o preset atual com outro nome e passa a usá-lo.
#[tauri::command]
pub async fn salvar_preset_como(
    nome: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetAtual, ErroComando> {
    let atual = estado.salvar_preset_como(&nome)?;
    emitir(&app, &PresetAlterado(atual.clone()));
    Ok(atual)
}

/// Renomeia um preset do usuário.
#[tauri::command]
pub async fn renomear_preset(
    id: PresetId,
    nome: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetAtual, ErroComando> {
    let atual = estado.renomear_preset(&id, &nome)?;
    emitir(&app, &PresetAlterado(atual.clone()));
    Ok(atual)
}

/// Cria uma cópia editável.
#[tauri::command]
pub async fn duplicar_preset(
    id: PresetId,
    estado: State<'_, EstadoApp>,
) -> Result<ResumoPreset, ErroComando> {
    estado.duplicar_preset(&id)
}

/// Apaga um preset do usuário (se for o ativo, volta ao "Padrão").
#[tauri::command]
pub async fn apagar_preset(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetAtual, ErroComando> {
    let atual = estado.apagar_preset(&id)?;
    emitir(&app, &PresetAlterado(atual.clone()));
    Ok(atual)
}

/// Escolhe um arquivo `.mixerx.json` e importa como preset novo.
#[tauri::command]
pub async fn importar_preset(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<ResumoPreset, ErroComando> {
    let caminho = app
        .dialog()
        .file()
        .set_title("Importar preset do MixerX")
        .add_filter("Preset do MixerX", &["json"])
        .blocking_pick_file()
        .and_then(|arquivo| arquivo.into_path().ok())
        .ok_or_else(cancelado)?;
    estado.importar_preset(&caminho)
}

/// Escolhe onde salvar e exporta o preset.
#[tauri::command]
pub async fn exportar_preset(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<(), ErroComando> {
    let nome = travar(&estado.presets).armazenamento().carregar(&id)?.nome;
    let destino = app
        .dialog()
        .file()
        .set_title("Exportar preset do MixerX")
        .set_file_name(format!("{nome}.{EXTENSAO_EXPORTACAO}"))
        .add_filter("Preset do MixerX", &["json"])
        .blocking_save_file()
        .and_then(|arquivo| arquivo.into_path().ok())
        .ok_or_else(cancelado)?;
    travar(&estado.presets).exportar(&id, &destino)?;
    Ok(())
}

fn cancelado() -> ErroComando {
    ErroComando {
        codigo: CodigoErro::Cancelado,
        mensagem: "Operação cancelada.".to_owned(),
    }
}
