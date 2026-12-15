use motor::{EstatisticasAudio, FonteMonitor, VersaoAB};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ciclo_vida::Dispositivo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FonteRetorno {
    Tratada,
    Original,
}

impl From<FonteRetorno> for FonteMonitor {
    fn from(fonte: FonteRetorno) -> Self {
        match fonte {
            FonteRetorno::Tratada => Self::Tratada,
            FonteRetorno::Original => Self::Original,
        }
    }
}

impl From<FonteMonitor> for FonteRetorno {
    fn from(fonte: FonteMonitor) -> Self {
        match fonte {
            FonteMonitor::Tratada => Self::Tratada,
            FonteMonitor::Original => Self::Original,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum VersaoTeste {
    Original,
    Tratada,
}

impl From<VersaoTeste> for VersaoAB {
    fn from(versao: VersaoTeste) -> Self {
        match versao {
            VersaoTeste::Original => Self::Original,
            VersaoTeste::Tratada => Self::Tratada,
        }
    }
}

impl From<VersaoAB> for VersaoTeste {
    fn from(versao: VersaoAB) -> Self {
        match versao {
            VersaoAB::Original => Self::Original,
            VersaoAB::Tratada => Self::Tratada,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AjusteMonitor {
    pub ativo: bool,
    pub dispositivo: Option<String>,
    pub volume_db: f32,
    pub fonte: FonteRetorno,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusMonitor {
    pub ativo: bool,
    pub dispositivo: Option<Dispositivo>,
    pub volume_db: f32,
    pub fonte: FonteRetorno,
    pub aviso_alto_falante: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MedidasVersao {
    pub nivel_medio_db: f32,
    pub pico_db: f32,
    pub ruido_fundo_db: f32,
}

impl From<EstatisticasAudio> for MedidasVersao {
    fn from(medidas: EstatisticasAudio) -> Self {
        Self {
            nivel_medio_db: medidas.nivel_medio_db,
            pico_db: medidas.pico_db,
            ruido_fundo_db: medidas.ruido_fundo_db,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoTeste {
    pub original: MedidasVersao,
    pub tratada: MedidasVersao,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EstadoTeste {
    pub gravando: bool,
    pub tocando: bool,
    pub versao: VersaoTeste,
    pub resultado: Option<ResultadoTeste>,
}

const PALAVRAS_ALTO_FALANTE: [&str; 5] = [
    "alto-falante",
    "alto falante",
    "speaker",
    "altifalante",
    "monitor de",
];
const PALAVRAS_FONE: [&str; 5] = ["fone", "headphone", "headset", "earphone", "auricular"];

#[must_use]
pub fn parece_alto_falante(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    PALAVRAS_ALTO_FALANTE.iter().any(|p| nome.contains(p))
        && !PALAVRAS_FONE.iter().any(|p| nome.contains(p))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_alto_falantes_e_fones() {
        assert!(parece_alto_falante("Alto-falantes (Realtek(R) Audio)"));
        assert!(parece_alto_falante("Speakers (USB Audio)"));
        assert!(!parece_alto_falante("Fones de ouvido (HyperX Cloud)"));
        assert!(!parece_alto_falante("Headset Earphone (Razer)"));
    }
}
