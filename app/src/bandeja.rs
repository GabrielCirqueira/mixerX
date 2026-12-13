//! Ícone na bandeja: estado (normal, mutado, bypass, alerta) e menu rápido.

use std::sync::Mutex;

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tracing::warn;

use crate::ciclo_vida::EstadoMotor;
use crate::estado::{travar, EstadoApp};
use crate::{focar_janela, sistema};

const ID_BANDEJA: &str = "mixerx";
const LADO: u32 = 32;

/// Aparência do ícone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Aparencia {
    #[default]
    Normal,
    Mutado,
    Bypass,
    Alerta,
}

impl Aparencia {
    fn cor(self) -> [u8; 3] {
        match self {
            Self::Normal => [0x2f, 0xe0, 0x8a],
            Self::Mutado => [0xff, 0x4d, 0x61],
            Self::Bypass => [0x9b, 0x9b, 0xa8],
            Self::Alerta => [0xf6, 0xb9, 0x3b],
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Normal => "MixerX: ao vivo",
            Self::Mutado => "MixerX: MUTADO",
            Self::Bypass => "MixerX: bypass (sem efeitos)",
            Self::Alerta => "MixerX: áudio parado ou reconectando",
        }
    }
}

/// O que o ícone e o menu mostram; só redesenha quando muda.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Assinatura {
    aparencia: Aparencia,
    mudo: bool,
    bypass: bool,
    preset: String,
    presets: Vec<(String, String)>,
}

static ULTIMA: Mutex<Option<Assinatura>> = Mutex::new(None);

/// Ícone 32×32 desenhado em código: fundo escuro arredondado e 5 barras na cor do estado.
fn icone(aparencia: Aparencia) -> Image<'static> {
    let [r, g, b] = aparencia.cor();
    let alturas = [6_i32, 12, 18, 12, 6];
    let mut rgba = Vec::with_capacity((LADO * LADO * 4) as usize);
    let lado = i32::try_from(LADO).unwrap_or(32);
    for y in 0..lado {
        for x in 0..lado {
            let canto = |cx: i32, cy: i32| (x - cx).pow(2) + (y - cy).pow(2) > 36;
            let fora = (x < 6 && y < 6 && canto(6, 6))
                || (x > 25 && y < 6 && canto(25, 6))
                || (x < 6 && y > 25 && canto(6, 25))
                || (x > 25 && y > 25 && canto(25, 25));
            let barra = alturas.iter().enumerate().any(|(i, &altura)| {
                let centro = 6 + i32::try_from(i).unwrap_or(0) * 5;
                (centro - 1..=centro + 1).contains(&x)
                    && (16 - altura / 2..16 + altura / 2).contains(&y)
            });
            let pixel = if fora {
                [0, 0, 0, 0]
            } else if barra {
                [r, g, b, 255]
            } else {
                [0x11, 0x11, 0x14, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    Image::new_owned(rgba, LADO, LADO)
}

fn assinatura(app: &AppHandle) -> Assinatura {
    let estado = app.state::<EstadoApp>();
    let (preset, presets) = {
        let sessao = travar(&estado.presets);
        let lista = sessao
            .listar()
            .unwrap_or_default()
            .into_iter()
            .map(|item| (item.id.como_str().to_owned(), item.nome))
            .collect();
        (sessao.preset().id.como_str().to_owned(), lista)
    };
    let (motor, mudo, bypass) = {
        let audio = travar(&estado.audio);
        let status = audio.status();
        (status.estado, status.mudo, status.bypass)
    };
    let aparencia = if mudo {
        Aparencia::Mutado
    } else if motor != EstadoMotor::Rodando {
        Aparencia::Alerta
    } else if bypass {
        Aparencia::Bypass
    } else {
        Aparencia::Normal
    };
    Assinatura {
        aparencia,
        mudo,
        bypass,
        preset,
        presets,
    }
}

fn menu(app: &AppHandle, dados: &Assinatura) -> tauri::Result<Menu<Wry>> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir o MixerX", true, None::<&str>)?;
    let mudo = CheckMenuItem::with_id(app, "mudo", "Mutado", true, dados.mudo, None::<&str>)?;
    let bypass = CheckMenuItem::with_id(
        app,
        "bypass",
        "Bypass (sem efeitos)",
        true,
        dados.bypass,
        None::<&str>,
    )?;
    let itens = dados
        .presets
        .iter()
        .map(|(id, nome)| {
            CheckMenuItem::with_id(
                app,
                format!("preset:{id}"),
                nome,
                true,
                *id == dados.preset,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let referencias: Vec<&dyn IsMenuItem<Wry>> = itens
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let presets = Submenu::with_id_and_items(app, "presets", "Preset", true, &referencias)?;
    let separador = PredefinedMenuItem::separator(app)?;
    let sair = MenuItem::with_id(app, "sair", "Sair do MixerX", true, None::<&str>)?;
    Menu::with_items(app, &[&abrir, &mudo, &bypass, &presets, &separador, &sair])
}

fn ao_escolher(app: &AppHandle, id: &str) {
    match id {
        "abrir" => focar_janela(app),
        "mudo" => sistema::alternar_mudo(app),
        "bypass" => sistema::alternar_bypass(app),
        "sair" => app.exit(0),
        outro => {
            if let Some(preset) = outro.strip_prefix("preset:") {
                sistema::aplicar_preset(app, preset);
            }
        }
    }
}

/// Cria o ícone. Clique esquerdo abre a janela; direito, o menu.
///
/// # Errors
///
/// Se o sistema recusar o ícone de bandeja.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let dados = assinatura(app);
    TrayIconBuilder::with_id(ID_BANDEJA)
        .icon(icone(dados.aparencia))
        .tooltip(dados.aparencia.texto())
        .menu(&menu(app, &dados)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evento| ao_escolher(app, evento.id().as_ref()))
        .on_tray_icon_event(|bandeja, evento| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = evento
            {
                focar_janela(bandeja.app_handle());
            }
        })
        .build(app)?;
    *travar(&ULTIMA) = Some(dados);
    Ok(())
}

/// Redesenha ícone, dica e menu se algo mudou (barato quando nada mudou).
pub fn atualizar(app: &AppHandle) {
    let dados = assinatura(app);
    let mut ultima = travar(&ULTIMA);
    if ultima.as_ref() == Some(&dados) {
        return;
    }
    let Some(bandeja) = app.tray_by_id(ID_BANDEJA) else {
        return;
    };
    let resultado = bandeja
        .set_icon(Some(icone(dados.aparencia)))
        .and_then(|()| bandeja.set_tooltip(Some(dados.aparencia.texto())))
        .and_then(|()| menu(app, &dados))
        .and_then(|novo| bandeja.set_menu(Some(novo)));
    if let Err(erro) = resultado {
        warn!(%erro, "bandeja.atualizar.falhou");
    }
    *ultima = Some(dados);
}
