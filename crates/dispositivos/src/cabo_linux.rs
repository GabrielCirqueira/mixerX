//! Linux: cria o "cabo virtual" do MixerX no servidor de som (PulseAudio ou PipeWire).
//!
//! No Windows o VB-Cable faz esse papel. No Linux o MixerX cria, com o `pactl`:
//! - uma saída nula `mixerx_saida` ("MixerX (saída para o Discord)"), onde escreve a voz;
//! - um microfone `mixerx_microfone` ("MixerX Microfone") que repete o que toca nessa saída,
//!   para o Discord escolher como microfone.
//!
//! Os módulos somem quando o servidor de som reinicia; o MixerX os cria de novo ao abrir.

use std::process::{Command, Output};

use tracing::{info, warn};

use crate::erro::ErroDispositivo;

/// Nome interno da saída virtual.
const NOME_SAIDA: &str = "mixerx_saida";
/// Nome interno do microfone virtual.
const NOME_MICROFONE: &str = "mixerx_microfone";

fn pactl(argumentos: &[&str]) -> Result<Output, ErroDispositivo> {
    Command::new("pactl")
        .args(argumentos)
        .output()
        .map_err(|erro| {
            warn!(%erro, "cabo_linux.pactl.indisponivel");
            ErroDispositivo::CaboVirtualAusente
        })
}

/// Os nomes curtos (`pactl list short sinks|sources`) contêm `nome`?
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

/// Garante que a saída e o microfone virtuais do MixerX existem.
///
/// # Erros
///
/// [`ErroDispositivo::CaboVirtualAusente`] se o `pactl` não existir ou o servidor recusar.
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
