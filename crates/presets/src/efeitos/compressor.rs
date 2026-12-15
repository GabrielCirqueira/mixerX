use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigCompressor {
    pub ativo: bool,
    pub limiar_db: f32,
    pub razao: f32,
    pub joelho_db: f32,
    pub ataque_ms: f32,
    pub release_ms: f32,
    pub ganho_compensacao_db: f32,
    pub compensacao_automatica: bool,
    pub deteccao: DeteccaoConfig,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeteccaoConfig {
    Pico,
    Rms,
}

impl Default for ConfigCompressor {
    fn default() -> Self {
        Self {
            ativo: true,
            limiar_db: -24.0,
            razao: 3.0,
            joelho_db: 6.0,
            ataque_ms: 5.0,
            release_ms: 120.0,
            ganho_compensacao_db: 0.0,
            compensacao_automatica: true,
            deteccao: DeteccaoConfig::Rms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigCompressor::default()).unwrap(),
            r#"{"ativo":true,"limiar_db":-24.0,"razao":3.0,"joelho_db":6.0,"ataque_ms":5.0,"release_ms":120.0,"ganho_compensacao_db":0.0,"compensacao_automatica":true,"deteccao":"rms"}"#
        );
        let lido: ConfigCompressor = serde_json::from_str(r#"{"deteccao":"pico"}"#).unwrap();
        assert_eq!(lido.deteccao, DeteccaoConfig::Pico);
        assert!((lido.razao - 3.0).abs() < f32::EPSILON);
    }
}
