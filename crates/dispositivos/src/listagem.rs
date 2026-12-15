use std::fmt::{Display, Formatter, Result as ResultadoFmt};

use serde::{Deserialize, Serialize};

use crate::cabo_virtual::{sem_cabo_multicanal, sem_cabos_virtuais};
use crate::erro::ErroDispositivo;
#[cfg(any(windows, target_os = "linux"))]
use crate::nativo;

const TAXAS_CONHECIDAS_HZ: [u32; 11] = [
    8_000, 11_025, 16_000, 22_050, 32_000, 44_100, 48_000, 88_200, 96_000, 176_400, 192_000,
];

const SEPARADOR_ID_COMPOSTO: char = '#';

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TipoDispositivo {
    Entrada,
    Saida,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IdDispositivo(String);

impl IdDispositivo {
    #[must_use]
    pub fn new(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    #[must_use]
    pub fn composto(nome: &str, indice_entre_homonimos: usize) -> Self {
        Self(format!(
            "{nome}{SEPARADOR_ID_COMPOSTO}{indice_entre_homonimos}"
        ))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for IdDispositivo {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        formatador.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum FormatoAmostra {
    F32,
    I32,
    I16,
    U16,
    U8,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FaixaConfiguracao {
    pub canais: u16,
    pub taxa_minima_hz: u32,
    pub taxa_maxima_hz: u32,
    pub formato: FormatoAmostra,
}

impl FaixaConfiguracao {
    #[must_use]
    pub fn aceita_taxa(&self, taxa_hz: u32) -> bool {
        (self.taxa_minima_hz..=self.taxa_maxima_hz).contains(&taxa_hz)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InfoDispositivo {
    pub id: IdDispositivo,
    pub nome: String,
    pub tipo: TipoDispositivo,
    pub padrao: bool,
    pub taxas_suportadas_hz: Vec<u32>,
    pub canais: Vec<u16>,
    pub formatos: Vec<FormatoAmostra>,
    pub capacidades: Vec<FaixaConfiguracao>,
}

impl InfoDispositivo {
    #[must_use]
    pub fn new(
        id: IdDispositivo,
        nome: String,
        tipo: TipoDispositivo,
        padrao: bool,
        capacidades: Vec<FaixaConfiguracao>,
    ) -> Self {
        let taxas_suportadas_hz = TAXAS_CONHECIDAS_HZ
            .into_iter()
            .filter(|&taxa| capacidades.iter().any(|faixa| faixa.aceita_taxa(taxa)))
            .collect();
        let mut canais: Vec<u16> = capacidades.iter().map(|faixa| faixa.canais).collect();
        canais.sort_unstable();
        canais.dedup();
        let mut formatos: Vec<FormatoAmostra> =
            capacidades.iter().map(|faixa| faixa.formato).collect();
        formatos.sort_unstable();
        formatos.dedup();
        Self {
            id,
            nome,
            tipo,
            padrao,
            taxas_suportadas_hz,
            canais,
            formatos,
            capacidades,
        }
    }
}

pub fn listar_entradas() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Ok(sem_cabos_virtuais(listar(TipoDispositivo::Entrada)?))
}

pub fn listar_saidas() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    listar(TipoDispositivo::Saida).map(sem_cabo_multicanal)
}

pub fn listar_fontes_do_sistema() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    fontes_do_sistema()
}

#[cfg(any(windows, target_os = "linux"))]
fn fontes_do_sistema() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    nativo::listar_fontes_sistema().map(sem_cabo_multicanal)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn fontes_do_sistema() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Err(ErroDispositivo::PlataformaNaoSuportada)
}

#[must_use]
pub fn backend_padrao() -> &'static str {
    #[cfg(windows)]
    let nome = cpal::HostId::Wasapi.name();

    #[cfg(target_os = "linux")]
    let nome = cpal::HostId::PulseAudio.name();

    #[cfg(not(any(windows, target_os = "linux")))]
    let nome = "indisponivel";

    nome
}

#[cfg(any(windows, target_os = "linux"))]
fn listar(tipo: TipoDispositivo) -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    nativo::listar(tipo)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn listar(_tipo: TipoDispositivo) -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Err(ErroDispositivo::PlataformaNaoSuportada)
}

#[cfg_attr(
    not(any(windows, target_os = "linux")),
    allow(dead_code, reason = "usado só pelos hosts nativos e pelos testes")
)]
pub(crate) fn resolver_ids<'a>(
    dispositivos: impl IntoIterator<Item = (Option<String>, &'a str)>,
) -> Vec<IdDispositivo> {
    let mut nomes_vistos: Vec<&str> = Vec::new();
    dispositivos
        .into_iter()
        .map(|(id_sistema, nome)| {
            let indice = nomes_vistos.iter().filter(|&&visto| visto == nome).count();
            nomes_vistos.push(nome);
            id_sistema.map_or_else(|| IdDispositivo::composto(nome, indice), IdDispositivo::new)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faixa(canais: u16, minima: u32, maxima: u32, formato: FormatoAmostra) -> FaixaConfiguracao {
        FaixaConfiguracao {
            canais,
            taxa_minima_hz: minima,
            taxa_maxima_hz: maxima,
            formato,
        }
    }

    #[test]
    fn info_deriva_taxas_canais_e_formatos_das_capacidades() {
        let info = InfoDispositivo::new(
            IdDispositivo::new("wasapi:1"),
            "Microfone".to_owned(),
            TipoDispositivo::Entrada,
            true,
            vec![
                faixa(2, 44_100, 48_000, FormatoAmostra::I16),
                faixa(1, 48_000, 48_000, FormatoAmostra::F32),
                faixa(2, 44_100, 44_100, FormatoAmostra::F32),
            ],
        );
        assert_eq!(info.taxas_suportadas_hz, vec![44_100, 48_000]);
        assert_eq!(info.canais, vec![1, 2]);
        assert_eq!(
            info.formatos,
            vec![FormatoAmostra::F32, FormatoAmostra::I16]
        );
    }

    #[test]
    fn id_do_sistema_tem_prioridade_e_homonimos_recebem_indice() {
        let ids = resolver_ids([
            (None, "USB Audio"),
            (Some("wasapi:{abc}".to_owned()), "Fone"),
            (None, "USB Audio"),
        ]);
        assert_eq!(ids[0].as_str(), "USB Audio#0");
        assert_eq!(ids[1].as_str(), "wasapi:{abc}");
        assert_eq!(ids[2].as_str(), "USB Audio#1");
    }

    #[test]
    fn info_serializa_em_camel_case() {
        let info = InfoDispositivo::new(
            IdDispositivo::new("wasapi:1"),
            "Mic".to_owned(),
            TipoDispositivo::Entrada,
            false,
            vec![faixa(1, 48_000, 48_000, FormatoAmostra::F32)],
        );
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"taxasSuportadasHz\":[48000]"));
        assert!(json.contains("\"id\":\"wasapi:1\""));
        assert!(json.contains("\"tipo\":\"entrada\""));
    }
}
