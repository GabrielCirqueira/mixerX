//! Procura a última versão no GitHub, baixa o pacote desta máquina e troca a instalação.

use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Deserialize;
use tracing::warn;

use crate::erro::ErroComando;
use crate::eventos::{EtapaAtualizacao, ProgressoAtualizacao};
use crate::telemetria::emitir;

const REPOSITORIO: &str = "https://api.github.com/repos/GabrielCirqueira/mixerX/releases/latest";
const AGENTE: &str = "MixerX";
const BLOCO: usize = 64 * 1024;

static PLANO: Mutex<Option<Plano>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Plano {
    Relancar,
    Instalador(PathBuf),
}

/// Versão nova publicada, com o texto das novidades.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AtualizacaoDisponivel {
    /// Número da versão, sem o `v`.
    pub versao: String,
    /// Texto do changelog, sem as instruções de instalação.
    pub notas: String,
    /// `true` quando o usuário precisa instalar para continuar.
    pub obrigatoria: bool,
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Consulta o GitHub. `None` quando já está na última versão ou a rede falha.
///
/// # Erros
///
/// Falha só se a resposta vier quebrada.
pub fn verificar() -> Result<Option<AtualizacaoDisponivel>, ErroComando> {
    let release = match baixar_json(REPOSITORIO) {
        Ok(release) => release,
        Err(erro) => {
            warn!(%erro, "atualizacao.consulta.falhou");
            return Ok(None);
        }
    };
    let versao = release.tag_name.trim().trim_start_matches('v').to_owned();
    if !versao_e_mais_nova(&versao, env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    if pacote_desta_maquina(&release.assets).is_none() {
        warn!(versao, "atualizacao.sem_pacote");
        return Ok(None);
    }
    let corpo = release.body.unwrap_or_default();
    Ok(Some(AtualizacaoDisponivel {
        versao,
        obrigatoria: e_obrigatoria(&corpo),
        notas: notas_para_usuario(&corpo),
    }))
}

/// Baixa e instala. O reinício fica para `concluir`, depois das novidades.
///
/// # Erros
///
/// Falha se o download ou a instalação não terminarem.
pub fn instalar(app: &tauri::AppHandle) -> Result<(), ErroComando> {
    let release = baixar_json(REPOSITORIO)?;
    let asset = pacote_desta_maquina(&release.assets).ok_or_else(|| {
        ErroComando::interno("Não há instalador desta versão para este computador.")
    })?;
    let destino = env::temp_dir().join(&asset.name);
    baixar_arquivo(&asset.browser_download_url, &destino, asset.size, app)?;
    aplicar_pacote(&destino, app)?;
    Ok(())
}

/// Abre a versão nova e fecha esta.
///
/// # Erros
///
/// Falha se o instalador ou o programa novo não puderem ser abertos.
pub fn concluir(app: &tauri::AppHandle) -> Result<(), ErroComando> {
    let plano = plano().take();
    match plano {
        Some(Plano::Instalador(caminho)) => abrir_instalador_windows(&caminho)?,
        Some(Plano::Relancar) | None => relancar()?,
    }
    app.exit(0);
    Ok(())
}

fn aplicar_pacote(baixado: &Path, app: &tauri::AppHandle) -> Result<(), ErroComando> {
    emitir(
        app,
        &ProgressoAtualizacao {
            baixado: 1,
            total: 1,
            etapa: EtapaAtualizacao::Instalando,
        },
    );
    if cfg!(windows) {
        *plano() = Some(Plano::Instalador(baixado.to_path_buf()));
        return Ok(());
    }
    if let Some(appimage) = env::var_os("APPIMAGE") {
        substituir_appimage(baixado, Path::new(&appimage))?;
    } else {
        instalar_deb(baixado)?;
    }
    *plano() = Some(Plano::Relancar);
    Ok(())
}

fn baixar_json(url: &str) -> Result<Release, ErroComando> {
    let resposta = agente()
        .get(url)
        .set("User-Agent", AGENTE)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|erro| {
            warn!(%erro, "atualizacao.github");
            ErroComando::interno("Não foi possível consultar as atualizações.")
        })?;
    let texto = resposta.into_string().map_err(|erro| {
        warn!(%erro, "atualizacao.github.texto");
        ErroComando::interno("A lista de versões veio incompleta.")
    })?;
    serde_json::from_str(&texto).map_err(|erro| {
        warn!(%erro, "atualizacao.github.json");
        ErroComando::interno("A lista de versões veio incompleta.")
    })
}

fn baixar_arquivo(
    url: &str,
    destino: &Path,
    total_anunciado: u64,
    app: &tauri::AppHandle,
) -> Result<(), ErroComando> {
    let resposta = agente()
        .get(url)
        .set("User-Agent", AGENTE)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|erro| {
            warn!(%erro, "atualizacao.download");
            ErroComando::interno("Não foi possível baixar a atualização.")
        })?;
    let total = resposta
        .header("content-length")
        .and_then(|valor| valor.parse().ok())
        .unwrap_or(total_anunciado);
    let mut leitor = resposta.into_reader();
    let mut arquivo = File::create(destino).map_err(|erro| {
        warn!(%erro, "atualizacao.arquivo");
        ErroComando::interno("Não foi possível guardar a atualização.")
    })?;
    let mut bloco = vec![0_u8; BLOCO];
    let mut baixado = 0_u64;
    loop {
        let lidos = leitor.read(&mut bloco).map_err(|erro| {
            warn!(%erro, "atualizacao.leitura");
            ErroComando::interno("O download da atualização foi interrompido.")
        })?;
        if lidos == 0 {
            break;
        }
        arquivo.write_all(&bloco[..lidos]).map_err(|erro| {
            warn!(%erro, "atualizacao.gravacao");
            ErroComando::interno("Não foi possível gravar a atualização.")
        })?;
        baixado += u64::try_from(lidos).unwrap_or(0);
        emitir(
            app,
            &ProgressoAtualizacao {
                baixado,
                total,
                etapa: EtapaAtualizacao::Baixando,
            },
        );
    }
    Ok(())
}

fn instalar_deb(caminho: &Path) -> Result<(), ErroComando> {
    let status = Command::new("pkexec")
        .args(["dpkg", "-i"])
        .arg(caminho)
        .status()
        .map_err(|erro| {
            warn!(%erro, "atualizacao.pkexec");
            ErroComando::interno("Não foi possível pedir permissão para instalar.")
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(ErroComando::interno(
            "A instalação foi cancelada ou não terminou.",
        ))
    }
}

fn substituir_appimage(baixado: &Path, destino: &Path) -> Result<(), ErroComando> {
    let temporario = destino.with_extension("novo");
    fs::copy(baixado, &temporario).map_err(|erro| {
        warn!(%erro, "atualizacao.appimage.copia");
        ErroComando::interno("Não foi possível preparar a nova versão.")
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissao = fs::metadata(&temporario)
            .map_err(|erro| ErroComando::interno(&erro.to_string()))?
            .permissions();
        permissao.set_mode(0o755);
        fs::set_permissions(&temporario, permissao).map_err(|erro| {
            warn!(%erro, "atualizacao.appimage.permissao");
            ErroComando::interno("Não foi possível marcar a nova versão como programa.")
        })?;
    }
    fs::rename(&temporario, destino).map_err(|erro| {
        warn!(%erro, "atualizacao.appimage.troca");
        ErroComando::interno("Não foi possível trocar o programa pela versão nova.")
    })?;
    Ok(())
}

fn relancar() -> Result<(), ErroComando> {
    let programa =
        env::var_os("APPIMAGE").map_or_else(|| PathBuf::from("/usr/bin/mixerx"), PathBuf::from);
    Command::new(programa).spawn().map_err(|erro| {
        warn!(%erro, "atualizacao.relancar");
        ErroComando::interno("A versão nova foi instalada, mas não abriu sozinha.")
    })?;
    Ok(())
}

fn abrir_instalador_windows(caminho: &Path) -> Result<(), ErroComando> {
    let instalado = env::var_os("LOCALAPPDATA").map_or_else(
        || PathBuf::from("mixerx.exe"),
        |pasta| PathBuf::from(pasta).join("MixerX").join("mixerx.exe"),
    );
    let comando = format!(
        "timeout /t 2 /nobreak >nul & \"{}\" /S & start \"\" \"{}\"",
        caminho.display(),
        instalado.display()
    );
    Command::new("cmd")
        .args(["/C", &comando])
        .spawn()
        .map_err(|erro| {
            warn!(%erro, "atualizacao.instalador");
            ErroComando::interno("Não foi possível abrir o instalador.")
        })?;
    Ok(())
}

fn agente() -> ureq::Agent {
    let mut construtor = ureq::AgentBuilder::new().timeout(Duration::from_mins(5));
    if proxy_no_ambiente().is_none() {
        if let Some(url) = proxy_gnome() {
            if let Ok(proxy) = ureq::Proxy::new(&url) {
                construtor = construtor.proxy(proxy);
            }
        }
    }
    construtor.build()
}

fn proxy_no_ambiente() -> Option<String> {
    [
        "ALL_PROXY",
        "all_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ]
    .into_iter()
    .find_map(|nome| env::var(nome).ok())
    .filter(|valor| !valor.trim().is_empty())
}

#[cfg(target_os = "linux")]
fn proxy_gnome() -> Option<String> {
    let modo = gsettings(&["get", "org.gnome.system.proxy", "mode"])?;
    if modo != "manual" {
        return None;
    }
    let mut host = gsettings(&["get", "org.gnome.system.proxy.https", "host"]).unwrap_or_default();
    let mut porta = gsettings(&["get", "org.gnome.system.proxy.https", "port"]).unwrap_or_default();
    if host.is_empty() {
        host = gsettings(&["get", "org.gnome.system.proxy.http", "host"])?;
        porta = gsettings(&["get", "org.gnome.system.proxy.http", "port"])?;
    }
    if host.is_empty() || porta.is_empty() || porta == "0" {
        return None;
    }
    Some(format!("http://{host}:{porta}"))
}

#[cfg(not(target_os = "linux"))]
fn proxy_gnome() -> Option<String> {
    None
}

#[cfg(target_os = "linux")]
fn gsettings(argumentos: &[&str]) -> Option<String> {
    let saida = Command::new("gsettings").args(argumentos).output().ok()?;
    if !saida.status.success() {
        return None;
    }
    let texto = String::from_utf8(saida.stdout).ok()?;
    let valor = limpar_gsettings(&texto);
    if valor.is_empty() {
        None
    } else {
        Some(valor)
    }
}

#[cfg(any(target_os = "linux", test))]
fn limpar_gsettings(texto: &str) -> String {
    texto
        .trim()
        .trim_matches('\'')
        .split_whitespace()
        .next_back()
        .unwrap_or("")
        .trim_matches('\'')
        .to_owned()
}

fn plano() -> MutexGuard<'static, Option<Plano>> {
    PLANO.lock().unwrap_or_else(PoisonError::into_inner)
}

fn pacote_desta_maquina(assets: &[Asset]) -> Option<&Asset> {
    assets.iter().find(|asset| {
        #[cfg(windows)]
        {
            asset.name.ends_with("_x64-setup.exe")
        }
        #[cfg(target_os = "linux")]
        {
            if env::var_os("APPIMAGE").is_some() {
                asset.name.ends_with(".AppImage")
            } else {
                asset.name.ends_with("_amd64.deb")
            }
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _ = asset;
            false
        }
    })
}

fn versao_e_mais_nova(remota: &str, local: &str) -> bool {
    numeros(remota) > numeros(local)
}

fn numeros(versao: &str) -> Vec<u64> {
    versao
        .trim()
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .map(|parte| {
            parte
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .filter(|parte| !parte.is_empty())
        .map(|parte| parte.parse().unwrap_or(0))
        .collect()
}

fn e_obrigatoria(notas: &str) -> bool {
    notas
        .lines()
        .any(|linha| linha_de_escolha(linha) == Some(true))
}

fn notas_para_usuario(notas: &str) -> String {
    notas
        .lines()
        .take_while(|linha| linha.trim() != "---")
        .filter(|linha| linha_de_escolha(linha).is_none())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn linha_de_escolha(linha: &str) -> Option<bool> {
    let limpa = linha.trim().trim_start_matches('#').replace(['*', '`'], "");
    let normal = sem_acentos(&limpa).to_lowercase();
    let valor = normal.split("atualizacao obrigatoria:").nth(1)?;
    Some(valor.trim().starts_with("sim"))
}

fn sem_acentos(texto: &str) -> String {
    texto
        .chars()
        .map(|caractere| match caractere {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::{e_obrigatoria, notas_para_usuario, versao_e_mais_nova};

    #[test]
    fn compara_versoes_pelo_numero() {
        assert!(versao_e_mais_nova("1.2.4", "1.2.3"));
        assert!(versao_e_mais_nova("v1.10.0", "1.9.9"));
        assert!(!versao_e_mais_nova("1.2.3", "1.2.3"));
        assert!(!versao_e_mais_nova("1.2.2", "1.2.3"));
    }

    #[test]
    fn le_se_a_atualizacao_e_obrigatoria_e_esconde_a_linha() {
        let notas = "Atualização obrigatória: sim\n\n### Novidades\n- Graves novos\n\n---\n\n### Instalação\n- baixe o exe";
        assert!(e_obrigatoria(notas));
        assert_eq!(notas_para_usuario(notas), "### Novidades\n- Graves novos");
        assert!(!e_obrigatoria(
            "Atualização obrigatória: não\n\n### Correções\n- Volume"
        ));
    }

    #[test]
    fn limpa_o_valor_do_gsettings() {
        assert_eq!(super::limpar_gsettings("'127.0.0.1'\n"), "127.0.0.1");
        assert_eq!(super::limpar_gsettings("uint32 8888\n"), "8888");
        assert_eq!(super::limpar_gsettings("manual\n"), "manual");
    }
}
