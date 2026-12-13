//! Migração de presets antigos para o formato atual, um passo por versão.
//!
//! O JSON é lido como `serde_json::Value`, a versão é olhada e cada `migrar_vN_para_vN1`
//! transforma o valor. Só no fim ele vira [`Preset`]. Arquivo sem `versao` é tratado como v1.

use serde_json::{Map, Value};

use crate::erro::ErroPreset;
use crate::preset::{agora_ms, Preset, PresetId, VERSAO_SCHEMA_ATUAL};

/// Lê um preset de qualquer versão conhecida.
///
/// # Errors
///
/// JSON inválido, versão mais nova que a suportada ou valores inválidos.
pub fn ler_preset(texto: &str) -> Result<Preset, ErroPreset> {
    let valor: Value = serde_json::from_str(texto)?;
    let preset: Preset = serde_json::from_value(migrar(valor)?)?;
    preset.validar()?;
    Ok(preset)
}

/// Leva o valor até a versão atual.
///
/// # Errors
///
/// [`ErroPreset::VersaoFutura`] para versões mais novas que [`VERSAO_SCHEMA_ATUAL`].
pub fn migrar(mut valor: Value) -> Result<Value, ErroPreset> {
    loop {
        let versao = valor
            .get("versao")
            .and_then(Value::as_u64)
            .and_then(|versao| u32::try_from(versao).ok())
            .unwrap_or(1);
        match versao {
            1 => valor = migrar_v1_para_v2(valor),
            VERSAO_SCHEMA_ATUAL => return Ok(valor),
            futura => {
                return Err(ErroPreset::VersaoFutura {
                    versao: futura,
                    suportada: VERSAO_SCHEMA_ATUAL,
                })
            }
        }
    }
}

/// v1 (esqueleto do tópico 1: `versao`, `nome`, `bypass_geral`) → v2 (id, datas e efeitos).
/// Os efeitos ausentes ficam no padrão.
#[must_use]
pub fn migrar_v1_para_v2(valor: Value) -> Value {
    let mut objeto = match valor {
        Value::Object(objeto) => objeto,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    };
    let agora = agora_ms();
    objeto.insert("versao".to_owned(), Value::from(2));
    objeto
        .entry("id")
        .or_insert_with(|| Value::from(PresetId::novo().como_str()));
    objeto
        .entry("nome")
        .or_insert_with(|| Value::from("Preset importado"));
    objeto
        .entry("criado_em_ms")
        .or_insert_with(|| Value::from(agora));
    objeto
        .entry("alterado_em_ms")
        .or_insert_with(|| Value::from(agora));
    Value::Object(objeto)
}
