//! Aplicação Tauri do MixerX: estado, ciclo de vida do áudio, comandos, eventos e telemetria.

pub mod ciclo_vida;
pub mod comandos;
pub mod erro;
pub mod estado;
pub mod eventos;
pub mod fluxos;
pub mod retorno;
pub mod sessao;
pub mod telemetria;
pub mod vigia;

use std::sync::atomic::Ordering;
use std::thread;

use anyhow::{Context, Result};
use comandos::{
    ambiente, configuracoes, dispositivos, efeitos, motor, presets, telemetria as canal, teste_mic,
};
use estado::{travar, EstadoApp};
use eventos::{
    DispositivoDesconectado, DispositivoReconectado, MotorAlerta, MotorEstado, PresetAlterado,
    TesteMicPronto,
};
use tauri::{generate_context, App, AppHandle, Builder, Manager, RunEvent, Wry};
use tauri_plugin_autostart::{init as iniciar_autostart, MacosLauncher};
use tauri_plugin_global_shortcut::Builder as AtalhoGlobalBuilder;
use tauri_specta::{collect_commands, collect_events, Builder as Especificacao};
use telemetria::emitir;
use tracing::{error, warn};
use tracing_subscriber::{fmt, EnvFilter};

/// Pasta de dados dentro de `%APPDATA%`.
pub const PASTA_DADOS: &str = "MixerX";

/// Comandos, eventos e tipos expostos à interface (fonte dos bindings TypeScript).
#[must_use]
pub fn especificacao() -> Especificacao<Wry> {
    Especificacao::<Wry>::new()
        .commands(collect_commands![
            ambiente::info_app,
            dispositivos::listar_entradas,
            dispositivos::listar_saidas,
            dispositivos::status_cabo_virtual,
            dispositivos::escolher_entrada,
            dispositivos::escolher_saida,
            motor::status_motor,
            motor::iniciar_motor,
            motor::parar_motor,
            motor::definir_bypass_geral,
            efeitos::ajustar_efeito,
            efeitos::efeitos_padrao,
            efeitos::resposta_eq,
            efeitos::frequencias_espectro,
            presets::listar_presets,
            presets::preset_atual,
            presets::aplicar_preset,
            presets::salvar_preset,
            presets::salvar_preset_como,
            presets::renomear_preset,
            presets::duplicar_preset,
            presets::apagar_preset,
            presets::importar_preset,
            presets::exportar_preset,
            configuracoes::ler_configuracao,
            configuracoes::salvar_configuracao,
            canal::abrir_canal_telemetria,
            teste_mic::status_monitor,
            teste_mic::definir_monitor,
            teste_mic::iniciar_teste_mic,
            teste_mic::estado_teste_mic,
            teste_mic::tocar_teste_mic,
            teste_mic::escolher_versao_teste,
            teste_mic::parar_teste_mic,
            teste_mic::exportar_teste_mic,
        ])
        .events(collect_events![
            DispositivoDesconectado,
            DispositivoReconectado,
            MotorEstado,
            PresetAlterado,
            MotorAlerta,
            TesteMicPronto,
        ])
        .typ::<erro::ErroComando>()
        .dangerously_cast_bigints_to_number()
}

/// Inicializa os logs e sobe o Tauri.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn executar() {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_erro| EnvFilter::new("info"));
    fmt().with_env_filter(filtro).init();

    if let Err(erro) = iniciar_tauri() {
        error!(erro = ?erro, "app.tauri.inicializar.falhou");
    }
}

fn iniciar_tauri() -> Result<()> {
    let especificacao = especificacao();
    let manipulador = especificacao.invoke_handler();
    Builder::default()
        // Primeiro plugin: abrir o MixerX de novo só foca a janela existente.
        .plugin(tauri_plugin_single_instance::init(|app, _argumentos, _pasta| {
            focar_janela(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(AtalhoGlobalBuilder::new().build())
        .plugin(iniciar_autostart(MacosLauncher::LaunchAgent, None))
        .invoke_handler(manipulador)
        .setup(move |app| {
            especificacao.mount_events(app)?;
            preparar(app)?;
            Ok(())
        })
        .build(generate_context!())
        .context("Falha ao montar o runtime do Tauri")?
        .run(|app, evento| {
            if let RunEvent::Exit = evento {
                encerrar(app);
            }
        });
    Ok(())
}

/// Abre o estado, sobe a telemetria e liga o áudio em segundo plano (a janela abre já).
fn preparar(app: &mut App) -> Result<()> {
    let raiz = app
        .path()
        .data_dir()
        .context("Pasta de dados do usuário indisponível")?
        .join(PASTA_DADOS);
    let estado = EstadoApp::abrir(raiz).map_err(|erro| anyhow::anyhow!(erro.mensagem))?;
    app.manage(estado);
    let identificador = app.handle().clone();
    let thread_telemetria = telemetria::iniciar(identificador.clone())?;
    *travar(&app.state::<EstadoApp>().thread_telemetria) = Some(thread_telemetria);
    thread::Builder::new()
        .name("mixerx-inicio".to_owned())
        .spawn(move || ligar_audio(&identificador))?;
    Ok(())
}

fn ligar_audio(app: &AppHandle) {
    let estado = app.state::<EstadoApp>();
    if let Err(erro) = estado.subir_audio() {
        warn!(mensagem = %erro.mensagem, "audio.inicio.falhou");
        // Microfone ou VB-Cable ausentes ao abrir: o vigia fica tentando até aparecerem.
        if matches!(
            erro.codigo,
            erro::CodigoErro::Dispositivo | erro::CodigoErro::CaboVirtualAusente
        ) {
            travar(&estado.audio).marcar_reconectando(0, erro.mensagem);
        }
    }
    emitir(app, &MotorEstado(estado.status_motor()));
}

/// Mostra e foca a janela principal.
pub fn focar_janela(app: &AppHandle) {
    if let Some(janela) = app.get_webview_window("main") {
        let _mostrada = janela
            .unminimize()
            .and(janela.show())
            .and(janela.set_focus());
    }
}

fn encerrar(app: &AppHandle) {
    let Some(estado) = app.try_state::<EstadoApp>() else {
        return;
    };
    estado.encerrando.store(true, Ordering::Release);
    if let Some(thread) = travar(&estado.thread_telemetria).take() {
        let _encerrada = thread.join();
    }
    estado.encerrar();
}
