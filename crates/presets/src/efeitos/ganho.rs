//! Configuração dos ganhos de entrada e de saída.

use serde::{Deserialize, Serialize};

/// Ganho em dB (−24 a +36). Usado para o ganho de entrada e o de saída.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigGanho {
    /// Ganho aplicado, em dB.
    pub ganho_db: f32,
}

impl Default for ConfigGanho {
    fn default() -> Self {
        Self { ganho_db: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado_e_campo_ausente_usa_o_padrao() {
        let json = serde_json::to_string(&ConfigGanho { ganho_db: 6.0 }).unwrap();
        assert_eq!(json, r#"{"ganho_db":6.0}"#);
        let lido: ConfigGanho = serde_json::from_str("{}").unwrap();
        assert_eq!(lido, ConfigGanho::default());
    }
}
