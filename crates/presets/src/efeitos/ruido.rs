use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigSupressaoRuido {
    pub ativo: bool,
    pub forca_db: f32,
    pub pos_filtro: bool,
}

impl Default for ConfigSupressaoRuido {
    fn default() -> Self {
        Self {
            ativo: true,
            forca_db: 30.0,
            pos_filtro: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_tem_o_formato_documentado() {
        assert_eq!(
            serde_json::to_string(&ConfigSupressaoRuido::default()).unwrap(),
            r#"{"ativo":true,"forca_db":30.0,"pos_filtro":false}"#
        );
        let lido: ConfigSupressaoRuido = serde_json::from_str(r#"{"forca_db":60.0}"#).unwrap();
        assert!(lido.ativo);
    }
}
