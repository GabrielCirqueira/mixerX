//! Comandos do mixer dos fones: dispositivos, ligar/desligar, efeitos, perfis e curva de resposta.

#[cfg(windows)]
use std::process::Command;

use dsp::saida::{resposta_saida_em_frequencia, CurvaTomSaida, QUANTIDADE_BANDAS_SAIDA};
use dsp::{frequencias_logaritmicas, ConfigBanda, Decibeis, Hertz};
use motor::montagem::banda_dsp;
use motor::TAXA_INTERNA;
use presets::{
    presets_saida_de_fabrica, ConfigAgudosSaida, ConfigEqSaida, ConfigGravesSaida, EfeitosSaida,
    PresetId, PresetSaida, ResumoPreset, EXTENSAO_EXPORTACAO_SAIDA,
};
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::ciclo_vida::Dispositivo;
use crate::comandos::efeitos::{RespostaEq, PONTOS_CURVA};
use crate::erro::{CodigoErro, ErroComando};
use crate::estado::{travar, EstadoApp};
use crate::eventos::{PresetSaidaAlterado, SaidaEstado};
use crate::saida::servico::{listar_fones, listar_fontes, AplicativoSaida, StatusSaida};
use crate::saida::sessao::PresetSaidaAtual;
use crate::saida::telemetria::{abrir_canal, PacoteSaida};
use crate::telemetria::emitir;

#[tauri::command]
pub async fn listar_fontes_som() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_fontes()?.iter().map(Dispositivo::from).collect())
}

#[tauri::command]
pub async fn listar_fones_saida() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_fones()?.iter().map(Dispositivo::from).collect())
}

/// Abre a tela de som do sistema, onde o usuário escolhe a saída padrão.
///
/// # Erros
///
/// Falha se o Windows não abrir a tela de configurações.
#[tauri::command]
pub async fn abrir_configuracoes_som() -> Result<(), ErroComando> {
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg("ms-settings:sound")
            .spawn()
            .map_err(|_erro| {
                ErroComando::interno("Não foi possível abrir as configurações de som do Windows.")
            })?;
    }
    Ok(())
}

#[tauri::command]
pub async fn status_saida(estado: State<'_, EstadoApp>) -> Result<StatusSaida, ErroComando> {
    Ok(estado.status_saida())
}

#[tauri::command]
pub async fn listar_aplicativos_saida(
    estado: State<'_, EstadoApp>,
) -> Result<Vec<AplicativoSaida>, ErroComando> {
    Ok(estado.listar_aplicativos_saida())
}

#[tauri::command]
pub async fn definir_equalizador_aplicativo(
    chave: String,
    equalizador: bool,
    estado: State<'_, EstadoApp>,
) -> Result<Vec<AplicativoSaida>, ErroComando> {
    estado.definir_equalizador_aplicativo(&chave, equalizador)
}

#[tauri::command]
pub async fn iniciar_saida(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusSaida, ErroComando> {
    let resultado = estado.iniciar_saida();
    emitir(&app, &SaidaEstado(estado.status_saida()));
    resultado
}

#[tauri::command]
pub async fn parar_saida(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusSaida, ErroComando> {
    let status = estado.parar_saida();
    emitir(&app, &SaidaEstado(status.clone()));
    Ok(status)
}

#[tauri::command]
pub async fn escolher_fonte_som(
    id: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusSaida, ErroComando> {
    let resultado = estado.escolher_fonte_som(id);
    emitir(&app, &SaidaEstado(estado.status_saida()));
    resultado
}

#[tauri::command]
pub async fn escolher_fones(
    id: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<StatusSaida, ErroComando> {
    let resultado = estado.escolher_fones(id);
    emitir(&app, &SaidaEstado(estado.status_saida()));
    resultado
}

#[tauri::command]
pub async fn abrir_canal_saida(
    canal: Channel<PacoteSaida>,
    estado: State<'_, EstadoApp>,
) -> Result<(), ErroComando> {
    abrir_canal(&estado, canal)
}

#[tauri::command]
pub async fn ajustar_saida(
    efeitos: EfeitosSaida,
    estado: State<'_, EstadoApp>,
) -> Result<PresetSaidaAtual, ErroComando> {
    Ok(estado.ajustar_saida(efeitos))
}

#[tauri::command]
pub async fn definir_bypass_saida(
    bypass: bool,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.definir_bypass_saida(bypass);
    emitir(&app, &SaidaEstado(estado.status_saida()));
    Ok(atual)
}

#[tauri::command]
pub async fn efeitos_saida_padrao() -> Result<EfeitosSaida, ErroComando> {
    Ok(EfeitosSaida::default())
}

#[tauri::command]
pub async fn perfis_prontos_saida() -> Result<Vec<PresetSaida>, ErroComando> {
    Ok(presets_saida_de_fabrica())
}

#[tauri::command]
pub async fn listar_presets_saida(
    estado: State<'_, EstadoApp>,
) -> Result<Vec<ResumoPreset>, ErroComando> {
    Ok(travar(&estado.sessao_saida).listar()?)
}

#[tauri::command]
pub async fn preset_saida_atual(
    estado: State<'_, EstadoApp>,
) -> Result<PresetSaidaAtual, ErroComando> {
    Ok(travar(&estado.sessao_saida).atual())
}

#[tauri::command]
pub async fn aplicar_preset_saida(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.trocar_preset_saida(&id)?;
    emitir(&app, &PresetSaidaAlterado(atual.clone()));
    emitir(&app, &SaidaEstado(estado.status_saida()));
    Ok(atual)
}

#[tauri::command]
pub async fn salvar_preset_saida(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.salvar_preset_saida()?;
    emitir(&app, &PresetSaidaAlterado(atual.clone()));
    Ok(atual)
}

#[tauri::command]
pub async fn salvar_preset_saida_como(
    nome: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.salvar_preset_saida_como(&nome)?;
    emitir(&app, &PresetSaidaAlterado(atual.clone()));
    Ok(atual)
}

#[tauri::command]
pub async fn renomear_preset_saida(
    id: PresetId,
    nome: String,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.renomear_preset_saida(&id, &nome)?;
    emitir(&app, &PresetSaidaAlterado(atual.clone()));
    Ok(atual)
}

#[tauri::command]
pub async fn duplicar_preset_saida(
    id: PresetId,
    estado: State<'_, EstadoApp>,
) -> Result<ResumoPreset, ErroComando> {
    estado.duplicar_preset_saida(&id)
}

#[tauri::command]
pub async fn apagar_preset_saida(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<PresetSaidaAtual, ErroComando> {
    let atual = estado.apagar_preset_saida(&id)?;
    emitir(&app, &PresetSaidaAlterado(atual.clone()));
    Ok(atual)
}

#[tauri::command]
pub async fn importar_preset_saida(
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<ResumoPreset, ErroComando> {
    let caminho = app
        .dialog()
        .file()
        .set_title("Importar perfil de áudio do MixerX")
        .add_filter("Perfil de áudio do MixerX", &["json"])
        .blocking_pick_file()
        .and_then(|arquivo| arquivo.into_path().ok())
        .ok_or_else(cancelado)?;
    estado.importar_preset_saida(&caminho)
}

#[tauri::command]
pub async fn exportar_preset_saida(
    id: PresetId,
    estado: State<'_, EstadoApp>,
    app: AppHandle,
) -> Result<(), ErroComando> {
    let nome = travar(&estado.sessao_saida)
        .armazenamento()
        .carregar(&id)?
        .nome;
    let destino = app
        .dialog()
        .file()
        .set_title("Exportar perfil de áudio do MixerX")
        .set_file_name(format!("{nome}.{EXTENSAO_EXPORTACAO_SAIDA}"))
        .add_filter("Perfil de áudio do MixerX", &["json"])
        .blocking_save_file()
        .and_then(|arquivo| arquivo.into_path().ok())
        .ok_or_else(cancelado)?;
    travar(&estado.sessao_saida).exportar(&id, &destino)?;
    Ok(())
}

#[tauri::command]
pub async fn resposta_tom_saida(
    eq: ConfigEqSaida,
    graves: ConfigGravesSaida,
    agudos: ConfigAgudosSaida,
) -> Result<RespostaEq, ErroComando> {
    let frequencias_hz = frequencias_logaritmicas(PONTOS_CURVA);
    let bandas: Vec<ConfigBanda> = eq.bandas.iter().map(banda_dsp).collect();
    let bandas: [ConfigBanda; QUANTIDADE_BANDAS_SAIDA] = bandas
        .try_into()
        .map_err(|_erro| ErroComando::interno("O equalizador dos fones precisa de 10 bandas."))?;
    let pontos: Vec<Hertz> = frequencias_hz
        .iter()
        .map(|&f| Hertz::try_from(f).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR))
        .collect();
    let tom = CurvaTomSaida {
        graves_ativo: graves.ativo,
        graves_ganho_db: graves.ganho_db,
        graves_frequencia_hz: graves.frequencia_hz,
        agudos_ativo: agudos.ativo,
        agudos_ganho_db: agudos.ganho_db,
        agudos_frequencia_hz: agudos.frequencia_hz,
    };
    let ganhos_db = resposta_saida_em_frequencia(&bandas, eq.ativo, tom, &pontos, TAXA_INTERNA)
        .into_iter()
        .map(Decibeis::valor)
        .collect();
    Ok(RespostaEq {
        frequencias_hz,
        ganhos_db,
    })
}

fn cancelado() -> ErroComando {
    ErroComando {
        codigo: CodigoErro::Cancelado,
        mensagem: "Operação cancelada.".to_owned(),
    }
}
