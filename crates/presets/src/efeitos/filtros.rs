//! Configuração do passa-alta e do notch anti-zumbido.

use serde::{Deserialize, Serialize};

/// Passa-alta: corte de 20 a 300 Hz, inclinação de 12 ou 24 dB/oitava.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigPassaAlta {
    /// Se o filtro está ligado.
    pub ativo: bool,
    /// Frequência de corte, em Hz.
    pub frequencia_hz: f32,
    /// 12 ou 24 (qualquer outro valor vira 12 ao aplicar).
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

/// Notch da rede elétrica: 50 ou 60 Hz, com ou sem os 2 primeiros harmônicos.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigNotch {
    /// Se o filtro está ligado (desligado por padrão: só faz sentido com zumbido).
    pub ativo: bool,
    /// 50 ou 60 (qualquer outro valor vira 60 ao aplicar).
    pub rede_hz: u8,
    /// Se 2× e 3× a frequência da rede também são atenuados.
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
