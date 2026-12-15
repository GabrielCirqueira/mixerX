//! Enumeração de microfones e saídas e descrição das capacidades de cada um.
//!
//! No Windows a consulta usa explicitamente o host WASAPI do `cpal`. Nas demais
//! plataformas as funções devolvem [`ErroDispositivo::PlataformaNaoSuportada`],
//! para que o restante do workspace compile e seja testado em qualquer sistema.

use std::fmt::{Display, Formatter, Result as ResultadoFmt};

use serde::{Deserialize, Serialize};

use crate::cabo_virtual::{sem_cabo_multicanal, sem_cabos_virtuais};
use crate::erro::ErroDispositivo;
#[cfg(any(windows, target_os = "linux"))]
use crate::nativo;

/// Taxas de amostragem comuns testadas contra as faixas de cada dispositivo.
const TAXAS_CONHECIDAS_HZ: [u32; 11] = [
    8_000, 11_025, 16_000, 22_050, 32_000, 44_100, 48_000, 88_200, 96_000, 176_400, 192_000,
];

/// Separador da chave composta usada quando o sistema não fornece um id.
const SEPARADOR_ID_COMPOSTO: char = '#';

/// Direção do fluxo de um dispositivo de áudio no sistema operacional.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TipoDispositivo {
    /// Dispositivo de captura (microfone físico ou entrada virtual).
    Entrada,
    /// Dispositivo de reprodução (fone de ouvido, caixa de som ou `CABLE Input`).
    Saida,
}

/// Identificador estável de um dispositivo, persistido na configuração do app.
///
/// No Windows é o id do endpoint WASAPI (`wasapi:{...}`), que sobrevive a
/// reinícios e à troca do nome amigável. Se o sistema não fornecer id, cai para
/// a chave composta `nome#indice`, em que o índice separa dispositivos homônimos.
/// Essa chave muda se o nome mudar ou se a ordem de enumeração dos homônimos mudar.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IdDispositivo(String);

impl IdDispositivo {
    /// Cria um id a partir do texto já persistido.
    #[must_use]
    pub fn new(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    /// Cria a chave composta `nome#indice` para quando o sistema não fornece id.
    #[must_use]
    pub fn composto(nome: &str, indice_entre_homonimos: usize) -> Self {
        Self(format!(
            "{nome}{SEPARADOR_ID_COMPOSTO}{indice_entre_homonimos}"
        ))
    }

    /// Texto do id.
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

/// Formato de amostra entregue ou aceito pelo driver.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum FormatoAmostra {
    /// Ponto flutuante de 32 bits (formato nativo do motor).
    F32,
    /// Inteiro com sinal de 32 bits.
    I32,
    /// Inteiro com sinal de 16 bits.
    I16,
    /// Inteiro sem sinal de 16 bits.
    U16,
    /// Inteiro sem sinal de 8 bits.
    U8,
}

/// Uma faixa de configurações suportada pelo dispositivo (canais e formato fixos).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FaixaConfiguracao {
    /// Número de canais.
    pub canais: u16,
    /// Menor taxa de amostragem aceita, em Hz.
    pub taxa_minima_hz: u32,
    /// Maior taxa de amostragem aceita, em Hz.
    pub taxa_maxima_hz: u32,
    /// Formato das amostras.
    pub formato: FormatoAmostra,
}

impl FaixaConfiguracao {
    /// Indica se a faixa aceita a taxa informada.
    #[must_use]
    pub fn aceita_taxa(&self, taxa_hz: u32) -> bool {
        (self.taxa_minima_hz..=self.taxa_maxima_hz).contains(&taxa_hz)
    }
}

/// Descrição completa de um dispositivo de áudio, pronta para a interface.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InfoDispositivo {
    /// Identificador estável (veja [`IdDispositivo`]).
    pub id: IdDispositivo,
    /// Nome amigável reportado pelo sistema operacional.
    pub nome: String,
    /// Direção do dispositivo.
    pub tipo: TipoDispositivo,
    /// Se é o dispositivo padrão do sistema na sua direção.
    pub padrao: bool,
    /// Taxas de amostragem comuns aceitas, em Hz, em ordem crescente.
    pub taxas_suportadas_hz: Vec<u32>,
    /// Contagens de canais aceitas, em ordem crescente.
    pub canais: Vec<u16>,
    /// Formatos de amostra aceitos, do preferido ao menos preferido.
    pub formatos: Vec<FormatoAmostra>,
    /// Faixas de configuração brutas, usadas para escolher a configuração do fluxo.
    pub capacidades: Vec<FaixaConfiguracao>,
}

impl InfoDispositivo {
    /// Monta a descrição derivando taxas, canais e formatos das capacidades.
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

/// Lista os microfones disponíveis, sem o VB-Cable (evita laço de áudio).
///
/// # Erros
///
/// Retorna [`ErroDispositivo::PlataformaNaoSuportada`] fora do Windows e, no Windows,
/// `HostIndisponivel` ou `FalhaAoListar` quando o WASAPI não responde.
pub fn listar_entradas() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Ok(sem_cabos_virtuais(listar(TipoDispositivo::Entrada)?))
}

/// Lista as saídas disponíveis, incluindo o `CABLE Input` do VB-Cable.
///
/// # Erros
///
/// Os mesmos de [`listar_entradas`].
///
/// A entrada de 16 canais do VB-Cable fica de fora (ver [`crate::e_cabo_multicanal`]).
pub fn listar_saidas() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    listar(TipoDispositivo::Saida).map(sem_cabo_multicanal)
}

/// Nome do backend de áudio usado pelo MixerX nesta plataforma.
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

/// Resolve o id de cada dispositivo: o id do sistema quando existe, senão `nome#indice`.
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
