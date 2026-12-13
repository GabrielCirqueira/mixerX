//! Atalhos globais (funcionam com um jogo em tela cheia).

use std::collections::HashMap;
use std::str::FromStr;

use presets::Atalhos;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tracing::info;

use crate::erro::{CodigoErro, ErroComando};
use crate::sistema;

/// O que cada atalho faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Acao {
    Mudo,
    Bypass,
    Proximo,
    Anterior,
    PushToTalk,
}

impl Acao {
    fn nome(self) -> &'static str {
        match self {
            Self::Mudo => "Mutar/desmutar",
            Self::Bypass => "Bypass geral",
            Self::Proximo => "Próximo preset",
            Self::Anterior => "Preset anterior",
            Self::PushToTalk => "Segurar para falar",
        }
    }
}

fn lista(atalhos: &Atalhos) -> Vec<(Acao, &str)> {
    [
        (Acao::Mudo, atalhos.alternar_mudo.as_deref()),
        (Acao::Bypass, atalhos.alternar_bypass.as_deref()),
        (Acao::Proximo, atalhos.proximo_preset.as_deref()),
        (Acao::Anterior, atalhos.preset_anterior.as_deref()),
        (Acao::PushToTalk, atalhos.push_to_talk.as_deref()),
    ]
    .into_iter()
    .filter_map(|(acao, texto)| texto.filter(|t| !t.trim().is_empty()).map(|t| (acao, t)))
    .collect()
}

fn erro(mensagem: &str) -> ErroComando {
    ErroComando::novo(CodigoErro::Interno, &mensagem)
}

/// Confere formato e conflitos entre as ações (antes de salvar).
///
/// # Errors
///
/// Atalho que não é uma combinação válida ou repetido em duas ações.
pub fn validar(atalhos: &Atalhos) -> Result<(), ErroComando> {
    let mut vistos: HashMap<Shortcut, Acao> = HashMap::new();
    for (acao, texto) in lista(atalhos) {
        let atalho = Shortcut::from_str(texto).map_err(|_invalido| {
            erro(&format!(
                "\"{texto}\" não é um atalho válido ({}).",
                acao.nome()
            ))
        })?;
        if let Some(outra) = vistos.insert(atalho, acao) {
            return Err(erro(&format!(
                "\"{texto}\" está em duas ações: {} e {}.",
                outra.nome(),
                acao.nome()
            )));
        }
    }
    Ok(())
}

/// Troca todos os atalhos registrados pelos da configuração.
///
/// # Errors
///
/// Atalho inválido, repetido ou já usado por outro programa.
pub fn registrar(app: &AppHandle, atalhos: &Atalhos) -> Result<(), ErroComando> {
    validar(atalhos)?;
    let global = app.global_shortcut();
    global
        .unregister_all()
        .map_err(|falha| erro(&format!("Não foi possível limpar os atalhos: {falha}")))?;
    let mut push_to_talk = false;
    for (acao, texto) in lista(atalhos) {
        push_to_talk |= acao == Acao::PushToTalk;
        global
            .on_shortcut(texto, move |app, _atalho, evento| {
                executar(app, acao, evento.state());
            })
            .map_err(|_ocupado| {
                erro(&format!(
                    "Não foi possível usar \"{texto}\" para {}: outro programa já usa esse atalho.",
                    acao.nome()
                ))
            })?;
    }
    if push_to_talk {
        // Segurar para falar: solto = mudo.
        sistema::definir_mudo(app, true);
    }
    info!(quantidade = lista(atalhos).len(), "atalhos.registrados");
    Ok(())
}

fn executar(app: &AppHandle, acao: Acao, estado: ShortcutState) {
    match (acao, estado) {
        (Acao::PushToTalk, ShortcutState::Pressed) => {
            sistema::definir_mudo(app, false);
        }
        (Acao::PushToTalk, ShortcutState::Released) => {
            sistema::definir_mudo(app, true);
        }
        (Acao::Mudo, ShortcutState::Pressed) => sistema::alternar_mudo(app),
        (Acao::Bypass, ShortcutState::Pressed) => sistema::alternar_bypass(app),
        (Acao::Proximo, ShortcutState::Pressed) => sistema::trocar_preset_relativo(app, 1),
        (Acao::Anterior, ShortcutState::Pressed) => sistema::trocar_preset_relativo(app, -1),
        (Acao::Mudo | Acao::Bypass | Acao::Proximo | Acao::Anterior, ShortcutState::Released) => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_atalho_repetido_e_invalido() {
        let mut atalhos = Atalhos {
            alternar_mudo: Some("Ctrl+Alt+M".to_owned()),
            alternar_bypass: Some("Ctrl+Alt+B".to_owned()),
            ..Atalhos::default()
        };
        assert!(validar(&atalhos).is_ok());
        atalhos.proximo_preset = Some("Ctrl+Alt+M".to_owned());
        assert!(validar(&atalhos)
            .unwrap_err()
            .mensagem
            .contains("duas ações"));
        atalhos.proximo_preset = Some("Ctrl+Banana".to_owned());
        assert!(validar(&atalhos).is_err());
    }
}
