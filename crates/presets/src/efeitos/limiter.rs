use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigLimiter {
    pub teto_db: f32,
    pub release_ms: f32,
}

impl Default for ConfigLimiter {
    fn default() -> Self {
        Self {
            teto_db: -1.0,
            release_ms: 50.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado_e_campo_ausente_usa_o_padrao() {
        let json = serde_json::to_string(&ConfigLimiter::default()).unwrap();
        assert_eq!(json, r#"{"teto_db":-1.0,"release_ms":50.0}"#);
        let lido: ConfigLimiter = serde_json::from_str(r#"{"teto_db":-3.0}"#).unwrap();
        assert!((lido.release_ms - 50.0).abs() < f32::EPSILON);
    }
}
