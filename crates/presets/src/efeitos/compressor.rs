//! Configuração do compressor.

use serde::{Deserialize, Serialize};

/// Curva, tempos e compensação do compressor.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigCompressor {
    /// Se o compressor está ligado.
    pub ativo: bool,
    /// Nível a partir do qual comprime, em dBFS (−60 a 0).
    pub limiar_db: f32,
    /// Razão `R:1` (1 a 20).
    pub razao: f32,
    /// Largura do joelho suave, em dB (0 a 12).
    pub joelho_db: f32,
    /// Ataque, em ms (0,1 a 100).
    pub ataque_ms: f32,
    /// Release, em ms (10 a 1000).
    pub release_ms: f32,
    /// Ganho de compensação manual, em dB (0 a 24).
    pub ganho_compensacao_db: f32,
    /// Compensação automática (ignora o ganho manual).
    pub compensacao_automatica: bool,
    /// Detecção: `"rms"` ou `"pico"`.
    pub deteccao: DeteccaoConfig,
}

/// Como o compressor mede o nível.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeteccaoConfig {
    /// Pico (reage a transientes).
    Pico,
    /// RMS de 10 ms (mais natural para voz).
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
