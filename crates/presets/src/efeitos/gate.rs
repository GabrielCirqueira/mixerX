use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigGate {
    pub ativo: bool,
    pub limiar_db: f32,
    pub atenuacao_db: f32,
    pub ataque_ms: f32,
    pub hold_ms: f32,
    pub release_ms: f32,
    pub lookahead_ms: f32,
}

impl Default for ConfigGate {
    fn default() -> Self {
        Self {
            ativo: true,
            limiar_db: -45.0,
            atenuacao_db: -80.0,
            ataque_ms: 2.0,
            hold_ms: 80.0,
            release_ms: 150.0,
            lookahead_ms: 2.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigGate::default()).unwrap(),
            r#"{"ativo":true,"limiar_db":-45.0,"atenuacao_db":-80.0,"ataque_ms":2.0,"hold_ms":80.0,"release_ms":150.0,"lookahead_ms":2.0}"#
        );
        let lido: ConfigGate = serde_json::from_str(r#"{"limiar_db":-50.0}"#).unwrap();
        assert!((lido.hold_ms - 80.0).abs() < f32::EPSILON);
    }
}
