//! Monitor nos fones e teste A/B ("Testar meu mic"): tipos da interface e regras.

use motor::{EstatisticasAudio, FonteMonitor, VersaoAB};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ciclo_vida::Dispositivo;

/// O que o monitor toca ao vivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FonteRetorno {
    /// Voz tratada (o que o Discord recebe).
    Tratada,
    /// Microfone cru, para comparar.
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

/// Versão do teste A/B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum VersaoTeste {
    /// Microfone sem tratamento.
    Original,
    /// Com o MixerX.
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

/// Pedido da interface para o monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AjusteMonitor {
    /// Ligado.
    pub ativo: bool,
    /// Fones (`None` = saída padrão do Windows).
    pub dispositivo: Option<String>,
    /// Volume, em dB (−60 a +6).
    pub volume_db: f32,
    /// Fonte ao vivo.
    pub fonte: FonteRetorno,
}

/// Situação do monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusMonitor {
    /// Stream dos fones aberto.
    pub ativo: bool,
    /// Fones em uso (ou escolhidos).
    pub dispositivo: Option<Dispositivo>,
    /// Volume, em dB.
    pub volume_db: f32,
    /// Fonte ao vivo.
    pub fonte: FonteRetorno,
    /// O nome parece de alto-falante: risco de microfonia.
    pub aviso_alto_falante: bool,
}

/// Medidas de uma versão gravada.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MedidasVersao {
    /// RMS de toda a gravação, em dBFS.
    pub nivel_medio_db: f32,
    /// Maior pico, em dBFS.
    pub pico_db: f32,
    /// Ruído de fundo estimado (trechos sem voz), em dBFS.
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

/// Resultado do teste A/B.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoTeste {
    /// Microfone cru.
    pub original: MedidasVersao,
    /// Com o MixerX.
    pub tratada: MedidasVersao,
}

/// Situação do teste A/B.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EstadoTeste {
    /// Gravando os 10 s.
    pub gravando: bool,
    /// Tocando no monitor.
    pub tocando: bool,
    /// Versão escolhida no seletor A/B.
    pub versao: VersaoTeste,
    /// Medidas da última gravação completa.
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

/// Pelo nome, a saída parece um alto-falante (e não fones)?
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
