//! Configuração do equalizador paramétrico (6 bandas) e do de-esser.

use serde::{Deserialize, Serialize};

/// Forma de uma banda, no JSON em `snake_case`.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoBandaConfig {
    /// Prateleira de graves.
    PrateleiraGraves,
    /// Sino (*peaking*).
    Sino,
    /// Prateleira de agudos.
    PrateleiraAgudos,
    /// Passa-alta.
    PassaAlta,
    /// Passa-baixa.
    PassaBaixa,
    /// Notch.
    Notch,
}

/// Uma banda do equalizador.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigBandaEq {
    /// Se a banda filtra.
    pub ativa: bool,
    /// Forma do filtro.
    pub tipo: TipoBandaConfig,
    /// Frequência, em Hz (20 a 20 000).
    pub frequencia_hz: f32,
    /// Ganho, em dB (−18 a +18; só sino e prateleiras).
    pub ganho_db: f32,
    /// Fator Q (0,1 a 10).
    pub q: f32,
}

impl Default for ConfigBandaEq {
    fn default() -> Self {
        Self {
            ativa: true,
            tipo: TipoBandaConfig::Sino,
            frequencia_hz: 1_000.0,
            ganho_db: 0.0,
            q: 1.0,
        }
    }
}

/// Equalizador: estado geral e as 6 bandas.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigEq {
    /// Se o equalizador está ligado.
    pub ativo: bool,
    /// As 6 bandas, em ordem.
    pub bandas: [ConfigBandaEq; 6],
}

impl Default for ConfigEq {
    fn default() -> Self {
        let banda = |tipo, frequencia_hz, q, ativa| ConfigBandaEq {
            ativa,
            tipo,
            frequencia_hz,
            ganho_db: 0.0,
            q,
        };
        Self {
            ativo: true,
            bandas: [
                banda(TipoBandaConfig::PrateleiraGraves, 100.0, 0.707, true),
                banda(TipoBandaConfig::Sino, 400.0, 1.0, true),
                banda(TipoBandaConfig::Sino, 3_000.0, 1.0, true),
                banda(TipoBandaConfig::Sino, 5_000.0, 2.0, true),
                banda(TipoBandaConfig::PassaBaixa, 18_000.0, 0.707, false),
                banda(TipoBandaConfig::PrateleiraAgudos, 10_000.0, 0.707, true),
            ],
        }
    }
}

/// De-esser.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigDeEsser {
    /// Se o de-esser está ligado.
    pub ativo: bool,
    /// Centro da faixa dos sibilantes, em Hz (4 000 a 10 000).
    pub frequencia_hz: f32,
    /// Nível da banda a partir do qual reduz, em dBFS (−60 a 0).
    pub limiar_db: f32,
    /// Redução máxima dos agudos, em dB (−12 a 0).
    pub reducao_maxima_db: f32,
}

impl Default for ConfigDeEsser {
    fn default() -> Self {
        Self {
            ativo: true,
            frequencia_hz: 6_500.0,
            limiar_db: -30.0,
            reducao_maxima_db: -6.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banda_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigEq::default().bandas[0]).unwrap(),
            r#"{"ativa":true,"tipo":"prateleira_graves","frequencia_hz":100.0,"ganho_db":0.0,"q":0.707}"#
        );
        let eq: ConfigEq = serde_json::from_str(r#"{"ativo":false}"#).unwrap();
        assert_eq!(eq.bandas, ConfigEq::default().bandas);
    }

    #[test]
    fn de_esser_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigDeEsser::default()).unwrap(),
            r#"{"ativo":true,"frequencia_hz":6500.0,"limiar_db":-30.0,"reducao_maxima_db":-6.0}"#
        );
    }
}
