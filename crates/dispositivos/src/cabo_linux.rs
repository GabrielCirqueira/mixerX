use std::process::{Command, Output};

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

/// Reproduções em andamento agora (programas tocando som).
pub(crate) fn reproducoes_atuais() -> Vec<String> {
    ids_de_reproducoes(None)
}

/// Faz o som do sistema passar pela saída virtual do MixerX.
///
/// Devolve a saída que estava em uso, para `devolver_som_do_sistema`.
pub(crate) fn desviar_som_do_sistema(reproducoes: &[String]) -> Option<String> {
    let atual = saida_padrao();
    let anterior = atual.filter(|nome| nome != NOME_SAIDA_SISTEMA);
    if let Err(erro) = carregar(&["set-default-sink", NOME_SAIDA_SISTEMA]) {
        warn!(?erro, "cabo_linux.desvio.falhou");
        return None;
    }
    mover(reproducoes, NOME_SAIDA_SISTEMA);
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
