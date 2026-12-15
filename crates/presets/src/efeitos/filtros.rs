use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigPassaAlta {
    pub ativo: bool,
    pub frequencia_hz: f32,
    pub inclinacao_db_por_oitava: u8,
}

impl Default for ConfigPassaAlta {
    fn default() -> Self {
        Self {
            ativo: true,
            frequencia_hz: 80.0,
            inclinacao_db_por_oitava: 12,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigNotch {
    pub ativo: bool,
    pub rede_hz: u8,
    pub harmonicos: bool,
}

impl Default for ConfigNotch {
    fn default() -> Self {
        Self {
            ativo: false,
            rede_hz: 60,
            harmonicos: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigPassaAlta::default()).unwrap(),
            r#"{"ativo":true,"frequencia_hz":80.0,"inclinacao_db_por_oitava":12}"#
        );
        assert_eq!(
            serde_json::to_string(&ConfigNotch::default()).unwrap(),
            r#"{"ativo":false,"rede_hz":60,"harmonicos":true}"#
        );
        let lido: ConfigNotch = serde_json::from_str(r#"{"ativo":true}"#).unwrap();
        assert_eq!(lido.rede_hz, 60);
    }
}
