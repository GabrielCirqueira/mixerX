//! Ações do app usadas pela bandeja, pelos atalhos globais e pelos comandos.

use presets::{ConfiguracaoApp, PresetId};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tracing::warn;

use crate::ciclo_vida::StatusMotor;
use crate::erro::{CodigoErro, ErroComando};
use crate::estado::{travar, EstadoApp};
use crate::eventos::{MotorEstado, PresetAlterado};
use crate::telemetria::emitir;
use crate::{atalhos, bandeja, overlay};

/// Muta ou desmuta e avisa interface, bandeja e overlay.
pub fn definir_mudo(app: &AppHandle, mudo: bool) -> StatusMotor {
    let estado = app.state::<EstadoApp>();
    let status = {
        let mut audio = travar(&estado.audio);
        audio.definir_mudo(mudo);
        audio.status()
    };
    emitir(app, &MotorEstado(status.clone()));
    overlay::atualizar(app, mudo);
    bandeja::atualizar(app);
    status
}

/// Inverte o mudo.
pub fn alternar_mudo(app: &AppHandle) {
    let mudo = travar(&app.state::<EstadoApp>().audio).mudo();
    definir_mudo(app, !mudo);
}

/// Inverte o bypass geral.
pub fn alternar_bypass(app: &AppHandle) {
    let estado = app.state::<EstadoApp>();
    let ligado = travar(&estado.presets).preset().bypass_geral;
    match estado.definir_bypass(!ligado) {
        Ok(atual) => {
            emitir(app, &PresetAlterado(atual));
            emitir(app, &MotorEstado(estado.status_motor()));
            bandeja::atualizar(app);
        }
        Err(erro) => warn!(mensagem = %erro.mensagem, "bypass.falhou"),
    }
}

/// Troca para o preset com este id.
pub fn aplicar_preset(app: &AppHandle, id: &str) {
    let Ok(id) = PresetId::try_from(id.to_owned()) else {
        return;
    };
    let estado = app.state::<EstadoApp>();
    match estado.trocar_preset(&id) {
        Ok(atual) => {
            emitir(app, &PresetAlterado(atual));
            bandeja::atualizar(app);
        }
        Err(erro) => warn!(mensagem = %erro.mensagem, "preset.troca.falhou"),
    }
}

/// Próximo (`passo = 1`) ou anterior (`-1`) preset da lista, dando a volta.
pub fn trocar_preset_relativo(app: &AppHandle, passo: isize) {
    let estado = app.state::<EstadoApp>();
    let (lista, atual) = {
        let sessao = travar(&estado.presets);
        (
            sessao.listar().unwrap_or_default(),
            sessao.preset().id.clone(),
        )
    };
    if lista.is_empty() {
        return;
    }
    let indice = lista.iter().position(|item| item.id == atual).unwrap_or(0);
    let tamanho = isize::try_from(lista.len()).unwrap_or(1);
    let posicao = isize::try_from(indice).unwrap_or(0);
    let proximo = usize::try_from((posicao + passo).rem_euclid(tamanho)).unwrap_or(0);
    if let Some(item) = lista.get(proximo) {
        aplicar_preset(app, item.id.como_str());
    }
}

/// Aplica no sistema o que a configuração pede: atalhos, auto-start e overlay.
///
/// # Errors
///
/// Atalho inválido, repetido ou já usado por outro programa.
pub fn aplicar_configuracao(
    app: &AppHandle,
    configuracao: &ConfiguracaoApp,
) -> Result<(), ErroComando> {
    atalhos::registrar(app, &configuracao.atalhos)?;
    let autostart = app.autolaunch();
    let ligado = autostart.is_enabled().unwrap_or(false);
    if configuracao.interface.iniciar_com_windows != ligado {
        let resultado = if configuracao.interface.iniciar_com_windows {
            autostart.enable()
        } else {
            autostart.disable()
        };
        resultado.map_err(|erro| ErroComando::novo(CodigoErro::Interno, &erro))?;
    }
    let mudo = travar(&app.state::<EstadoApp>().audio).mudo();
    overlay::atualizar(app, mudo);
    Ok(())
}
