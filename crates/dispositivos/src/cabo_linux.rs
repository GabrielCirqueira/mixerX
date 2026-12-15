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
}

fn reproducoes_atuais() -> Vec<Reproducao> {
    let texto = pactl_em_ingles("sink-inputs");
    texto
        .split("\n\n")
        .filter_map(|bloco| {
            let id = valor(bloco, "Sink Input #")?.to_owned();
            let sink = valor(bloco, "Sink:")?.to_owned();
            let processo = valor(bloco, "application.process.id =")
                .map(|pid| pid.trim_matches('"').to_owned());
            Some(Reproducao { id, sink, processo })
        })
        .collect()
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
    use super::desconectados_em;

    const AMOSTRA: &str = "Sink #1\n\tName: hdmi_sink\n\tPorts:\n\t\t[Out] HDMI1: HDMI Output (type: HDMI, priority: 500, availability group: HDMI/DP,pcm=3, not available)\n\tActive Port: [Out] HDMI1\n\nSink #2\n\tName: alto_falante\n\tPorts:\n\t\t[Out] Speaker: Speaker (type: Speaker, priority: 100, availability unknown)\n\t\t[Out] Headphones: Headphones (type: Headphones, priority: 200, availability group: Headphone Mic, not available)\n\tActive Port: [Out] Speaker\n\nSink #3\n\tName: virtual\n";

    #[test]
    fn so_a_porta_ativa_sem_plugue_conta() {
        assert_eq!(desconectados_em(AMOSTRA), vec!["hdmi_sink".to_owned()]);
    }
}
