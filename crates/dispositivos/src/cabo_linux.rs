use std::process::{self, Command, Output};
use std::slice;

use tracing::{info, warn};

use crate::erro::ErroDispositivo;

const NOME_SAIDA: &str = "mixerx_saida";
const NOME_MICROFONE: &str = "mixerx_microfone";
const NOME_SAIDA_SISTEMA: &str = "mixerx_audio";

fn pactl(argumentos: &[&str]) -> Result<Output, ErroDispositivo> {
    Command::new("pactl")
        .args(argumentos)
        .output()
        .map_err(|erro| {
            warn!(%erro, "cabo_linux.pactl.indisponivel");
            ErroDispositivo::CaboVirtualAusente
        })
}

fn existe(tipo: &str, nome: &str) -> Result<bool, ErroDispositivo> {
    let saida = pactl(&["list", "short", tipo])?;
    Ok(String::from_utf8_lossy(&saida.stdout)
        .lines()
        .any(|linha| linha.split_whitespace().nth(1) == Some(nome)))
}

fn carregar(argumentos: &[&str]) -> Result<(), ErroDispositivo> {
    let saida = pactl(argumentos)?;
    if saida.status.success() {
        Ok(())
    } else {
        warn!(
            erro = %String::from_utf8_lossy(&saida.stderr).trim(),
            "cabo_linux.modulo.recusado"
        );
        Err(ErroDispositivo::CaboVirtualAusente)
    }
}

pub(crate) fn garantir_cabo_virtual() -> Result<(), ErroDispositivo> {
    if !existe("sinks", NOME_SAIDA)? {
        let nome = format!("sink_name={NOME_SAIDA}");
        carregar(&[
            "load-module",
            "module-null-sink",
            &nome,
            "sink_properties='device.description=\"MixerX (saída para o Discord)\"'",
        ])?;
        info!("cabo_linux.saida.criada");
    }
    if !existe("sources", NOME_MICROFONE)? {
        let mestre = format!("master={NOME_SAIDA}.monitor");
        let nome = format!("source_name={NOME_MICROFONE}");
        carregar(&[
            "load-module",
            "module-remap-source",
            &mestre,
            &nome,
            "source_properties='device.description=\"MixerX Microfone\"'",
        ])?;
        info!("cabo_linux.microfone.criado");
    }
    Ok(())
}

pub(crate) fn garantir_saida_do_sistema() -> Result<(), ErroDispositivo> {
    if existe("sinks", NOME_SAIDA_SISTEMA)? {
        return Ok(());
    }
    let nome = format!("sink_name={NOME_SAIDA_SISTEMA}");
    carregar(&[
        "load-module",
        "module-null-sink",
        &nome,
        "sink_properties='device.description=\"MixerX Áudio (som do sistema)\"'",
    ])?;
    info!("cabo_linux.saida_sistema.criada");
    Ok(())
}

fn saida_padrao() -> Option<String> {
    let saida = pactl(&["get-default-sink"]).ok()?;
    let nome = String::from_utf8_lossy(&saida.stdout).trim().to_owned();
    (!nome.is_empty()).then_some(nome)
}

fn ids_de_reproducoes(sink: Option<&str>) -> Vec<String> {
    let Ok(saida) = pactl(&["list", "short", "sink-inputs"]) else {
        return Vec::new();
    };
    let destino = sink.and_then(id_do_sink);
    String::from_utf8_lossy(&saida.stdout)
        .lines()
        .filter_map(|linha| {
            let mut colunas = linha.split_whitespace();
            let id = colunas.next()?;
            let sink_da_linha = colunas.next()?;
            match &destino {
                Some(esperado) if esperado != sink_da_linha => None,
                _ => Some(id.to_owned()),
            }
        })
        .collect()
}

fn id_do_sink(nome: &str) -> Option<String> {
    let saida = pactl(&["list", "short", "sinks"]).ok()?;
    String::from_utf8_lossy(&saida.stdout)
        .lines()
        .find_map(|linha| {
            let mut colunas = linha.split_whitespace();
            let id = colunas.next()?;
            (colunas.next()? == nome).then(|| id.to_owned())
        })
}

fn mover(ids: &[String], sink: &str) {
    for id in ids {
        if let Err(erro) = carregar(&["move-sink-input", id, sink]) {
            warn!(?erro, id, "cabo_linux.mover.falhou");
        }
    }
}

/// Uma reprodução de som em andamento (um programa tocando).
#[derive(Debug, Clone)]
pub(crate) struct Reproducao {
    id: String,
    sink: String,
    processo: Option<String>,
    chave: Option<String>,
    nome: Option<String>,
    corked: bool,
}

fn reproducoes_atuais() -> Vec<Reproducao> {
    parsear_reproducoes(&pactl_em_ingles("sink-inputs"))
}

fn parsear_reproducoes(texto: &str) -> Vec<Reproducao> {
    texto
        .split("\n\n")
        .filter_map(|bloco| {
            let id = valor(bloco, "Sink Input #")?.to_owned();
            let sink = valor(bloco, "Sink:")?.to_owned();
            let processo = propriedade(bloco, "application.process.id");
            let binario = propriedade(bloco, "application.process.binary");
            let aplicativo = propriedade(bloco, "application.name");
            let no = propriedade(bloco, "node.name");
            let midia = propriedade(bloco, "media.name");
            let chave =
                chave_do_aplicativo(binario.as_deref(), no.as_deref(), aplicativo.as_deref());
            let nome = nome_do_aplicativo(
                aplicativo.as_deref(),
                binario.as_deref(),
                midia.as_deref(),
                no.as_deref(),
            );
            let corked =
                valor(bloco, "Corked:").is_some_and(|valor| valor.eq_ignore_ascii_case("yes"));
            Some(Reproducao {
                id,
                sink,
                processo,
                chave,
                nome,
                corked,
            })
        })
        .collect()
}

fn propriedade(bloco: &str, chave: &str) -> Option<String> {
    let prefixo = format!("{chave} =");
    valor(bloco, &prefixo).map(|valor| valor.trim_matches('"').to_owned())
}

fn chave_do_aplicativo(
    binario: Option<&str>,
    no: Option<&str>,
    aplicativo: Option<&str>,
) -> Option<String> {
    [binario, no, aplicativo]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|valor| !valor.is_empty())
        .map(str::to_lowercase)
}

fn nome_do_aplicativo(
    aplicativo: Option<&str>,
    binario: Option<&str>,
    midia: Option<&str>,
    no: Option<&str>,
) -> Option<String> {
    if aplicativo.is_some_and(|nome| nome.eq_ignore_ascii_case("WEBRTC VoiceEngine")) {
        return binario
            .map(str::to_owned)
            .or_else(|| aplicativo.map(str::to_owned));
    }
    aplicativo.or(binario).or(midia).or(no).map(str::to_owned)
}

fn mesma_chave(esquerda: &str, direita: &str) -> bool {
    esquerda.eq_ignore_ascii_case(direita)
}

fn e_fluxo_interno(nome: Option<&str>, processo: Option<&str>, meu: &str) -> bool {
    if processo == Some(meu) {
        return true;
    }
    nome.is_some_and(|valor| {
        let valor = valor.to_lowercase();
        valor.starts_with("cpal-pulseaudio") || valor.contains("mixerx")
    })
}

/// Aplicativo que está (ou estava) saindo som, para o equalizador por programa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AplicativoSom {
    /// Chave estável (binário ou nome do aplicativo).
    pub chave: String,
    /// Nome para mostrar na tela.
    pub nome: String,
    /// `true` quando o fluxo não está pausado.
    pub tocando: bool,
}

/// Programas com fluxo de áudio agora, inclusive pausados, sem o próprio MixerX.
#[must_use]
pub fn listar_aplicativos_som() -> Vec<AplicativoSom> {
    let meu = process::id().to_string();
    let mut lista: Vec<AplicativoSom> = Vec::new();
    for reproducao in reproducoes_atuais() {
        if e_fluxo_interno(
            reproducao.nome.as_deref(),
            reproducao.processo.as_deref(),
            &meu,
        ) {
            continue;
        }
        let Some(chave) = reproducao.chave else {
            continue;
        };
        if let Some(existente) = lista.iter_mut().find(|app| mesma_chave(&app.chave, &chave)) {
            if !reproducao.corked {
                existente.tocando = true;
            }
            continue;
        }
        lista.push(AplicativoSom {
            nome: reproducao.nome.unwrap_or_else(|| chave.clone()),
            chave,
            tocando: !reproducao.corked,
        });
    }
    lista.sort_by_key(|app| app.nome.to_lowercase());
    lista
}

/// Nome PulseAudio da saída dos fones, a partir do id ou do nome amigável.
#[must_use]
pub fn sink_dos_fones(id: &str, nome_amigavel: &str) -> Option<String> {
    let id_limpo = id
        .strip_prefix("pulseaudio:")
        .or_else(|| id.strip_prefix("pulse:"))
        .unwrap_or(id)
        .trim_end_matches(".monitor");
    let sinks = sinks_com_descricao();
    if let Some((nome, _)) = sinks.iter().find(|(nome, _)| nome == id_limpo) {
        return Some(nome.clone());
    }
    if let Some((nome, _)) = sinks
        .iter()
        .find(|(nome, _)| id_limpo.ends_with(nome) || id.contains(nome))
    {
        return Some(nome.clone());
    }
    sinks
        .into_iter()
        .find(|(_, descricao)| descricao == nome_amigavel)
        .map(|(nome, _)| nome)
}

fn sinks_com_descricao() -> Vec<(String, String)> {
    let texto = pactl_em_ingles("sinks");
    texto
        .split("\n\n")
        .filter_map(|bloco| {
            let nome = valor(bloco, "Name:")?.to_owned();
            let descricao = propriedade(bloco, "device.description").unwrap_or_default();
            Some((nome, descricao))
        })
        .collect()
}

/// Manda cada programa para o equalizador ou direto para os fones.
pub fn aplicar_roteamento_aplicativos(sink_fones: &str, sem_equalizador: &[String]) {
    let meu = process::id().to_string();
    for reproducao in reproducoes_atuais() {
        if e_fluxo_interno(
            reproducao.nome.as_deref(),
            reproducao.processo.as_deref(),
            &meu,
        ) {
            continue;
        }
        let Some(chave) = reproducao.chave.as_deref() else {
            mover(slice::from_ref(&reproducao.id), NOME_SAIDA_SISTEMA);
            continue;
        };
        let destino = if sem_equalizador.iter().any(|item| mesma_chave(item, chave)) {
            sink_fones
        } else {
            NOME_SAIDA_SISTEMA
        };
        if sink_da_reproducao_e(&reproducao.sink, destino) {
            continue;
        }
        mover(slice::from_ref(&reproducao.id), destino);
    }
}

fn sink_da_reproducao_e(sink_da_linha: &str, destino: &str) -> bool {
    if sink_da_linha == destino {
        return true;
    }
    id_do_sink(destino).is_some_and(|id| id == sink_da_linha)
}

/// Faz o som do sistema passar pela saída virtual do MixerX.
///
/// Os fluxos do próprio MixerX ficam onde estavam: mandá-los para a saída virtual
/// faria o som dos fones voltar para a entrada do mixer e ficar mudo.
/// Devolve a saída que estava em uso, para `devolver_som_do_sistema`.
pub(crate) fn desviar_som_do_sistema() -> Option<String> {
    let atuais = reproducoes_atuais();
    let anterior = saida_padrao().filter(|nome| nome != NOME_SAIDA_SISTEMA);
    if let Err(erro) = carregar(&["set-default-sink", NOME_SAIDA_SISTEMA]) {
        warn!(?erro, "cabo_linux.desvio.falhou");
        return None;
    }
    let meu_processo = process::id().to_string();
    for reproducao in &atuais {
        let destino = if reproducao.processo.as_deref() == Some(meu_processo.as_str()) {
            reproducao.sink.as_str()
        } else {
            NOME_SAIDA_SISTEMA
        };
        mover(slice::from_ref(&reproducao.id), destino);
    }
    info!(anterior = anterior.as_deref(), "cabo_linux.desvio.ativo");
    anterior
}

/// Devolve o som do sistema para a saída que estava em uso antes do desvio.
pub(crate) fn devolver_som_do_sistema(anterior: &str) {
    let em_uso = ids_de_reproducoes(Some(NOME_SAIDA_SISTEMA));
    if let Err(erro) = carregar(&["set-default-sink", anterior]) {
        warn!(?erro, "cabo_linux.devolver.falhou");
        return;
    }
    mover(&em_uso, anterior);
    info!(anterior, "cabo_linux.desvio.desfeito");
}

fn pactl_em_ingles(tipo: &str) -> String {
    Command::new("pactl")
        .env("LC_ALL", "C")
        .env("LANGUAGE", "C")
        .args(["list", tipo])
        .output()
        .map_or_else(
            |_erro| String::new(),
            |saida| String::from_utf8_lossy(&saida.stdout).into_owned(),
        )
}

/// Nomes de saídas e entradas cuja porta ativa está desconectada (HDMI sem monitor, fone sem plugue).
pub(crate) fn desconectados() -> Vec<String> {
    let mut nomes = Vec::new();
    for tipo in ["sinks", "sources"] {
        nomes.extend(desconectados_em(&pactl_em_ingles(tipo)));
    }
    nomes
}

fn desconectados_em(texto: &str) -> Vec<String> {
    let mut resultado = Vec::new();
    let mut blocos: Vec<&str> = texto.split("\n\n").collect();
    blocos.retain(|bloco| bloco.contains("Name:"));
    for bloco in blocos {
        let nome = valor(bloco, "Name:");
        let ativa = valor(bloco, "Active Port:");
        let (Some(nome), Some(ativa)) = (nome, ativa) else {
            continue;
        };
        let prefixo = format!("{ativa}:");
        let sem_plugue = bloco
            .lines()
            .map(str::trim)
            .any(|linha| linha.starts_with(&prefixo) && linha.contains("not available)"));
        if sem_plugue {
            resultado.push(nome.to_owned());
        }
    }
    resultado
}

fn valor<'a>(bloco: &'a str, chave: &str) -> Option<&'a str> {
    bloco
        .lines()
        .map(str::trim)
        .find_map(|linha| linha.strip_prefix(chave))
        .map(str::trim)
}

#[cfg(test)]
mod testes {
    use super::{desconectados_em, parsear_reproducoes};

    const AMOSTRA: &str = "Sink #1\n\tName: hdmi_sink\n\tPorts:\n\t\t[Out] HDMI1: HDMI Output (type: HDMI, priority: 500, availability group: HDMI/DP,pcm=3, not available)\n\tActive Port: [Out] HDMI1\n\nSink #2\n\tName: alto_falante\n\tPorts:\n\t\t[Out] Speaker: Speaker (type: Speaker, priority: 100, availability unknown)\n\t\t[Out] Headphones: Headphones (type: Headphones, priority: 200, availability group: Headphone Mic, not available)\n\tActive Port: [Out] Speaker\n\nSink #3\n\tName: virtual\n";

    const FLUXOS: &str = "Sink Input #12\n\tSink: 3\n\tCorked: no\n\tProperties:\n\t\tapplication.name = \"Spotify\"\n\t\tnode.name = \"spotify\"\n\nSink Input #13\n\tSink: 1\n\tCorked: yes\n\tProperties:\n\t\tapplication.name = \"WEBRTC VoiceEngine\"\n\t\tapplication.process.id = \"222\"\n\t\tapplication.process.binary = \"Discord\"\n";

    #[test]
    fn so_a_porta_ativa_sem_plugue_conta() {
        assert_eq!(desconectados_em(AMOSTRA), vec!["hdmi_sink".to_owned()]);
    }

    #[test]
    fn le_aplicativo_e_pausa_do_fluxo() {
        let fluxos = parsear_reproducoes(FLUXOS);
        assert_eq!(fluxos.len(), 2);
        assert_eq!(fluxos[0].chave.as_deref(), Some("spotify"));
        assert_eq!(fluxos[0].nome.as_deref(), Some("Spotify"));
        assert!(!fluxos[0].corked);
        assert_eq!(fluxos[1].chave.as_deref(), Some("discord"));
        assert_eq!(fluxos[1].nome.as_deref(), Some("Discord"));
        assert!(fluxos[1].corked);
    }
}
