use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoBandaConfig {
    PrateleiraGraves,
    Sino,
    PrateleiraAgudos,
    PassaAlta,
    PassaBaixa,
    Notch,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigBandaEq {
    pub ativa: bool,
    pub tipo: TipoBandaConfig,
    pub frequencia_hz: f32,
    pub ganho_db: f32,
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

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigEq {
    pub ativo: bool,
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

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigDeEsser {
    pub ativo: bool,
    pub frequencia_hz: f32,
    pub limiar_db: f32,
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
