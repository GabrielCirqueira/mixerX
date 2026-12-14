//! Presets de fábrica, embutidos no executável e somente leitura.

use crate::erro::ErroPreset;
use crate::migracao::ler_preset;
use crate::preset::{Preset, PresetId};

/// JSON dos presets de fábrica, na ordem em que aparecem na lista.
const FABRICA: [&str; 9] = [
    include_str!("../fabrica/padrao.json"),
    include_str!("../fabrica/discord.json"),
    include_str!("../fabrica/headset.json"),
    include_str!("../fabrica/notebook.json"),
    include_str!("../fabrica/teclado.json"),
    include_str!("../fabrica/mic_ruidoso.json"),
    include_str!("../fabrica/silencioso.json"),
    include_str!("../fabrica/live.json"),
    include_str!("../fabrica/voz_suave.json"),
];

/// Id do preset "Padrão" (o de segurança quando algo falha).
pub const ID_PADRAO: &str = "00000000-0000-4000-8000-000000000001";

/// Todos os presets de fábrica. Um JSON embutido inválido é bug de build e falha nos testes;
/// em execução, ele é só pulado.
#[must_use]
pub fn presets_de_fabrica() -> Vec<Preset> {
    FABRICA
        .iter()
        .filter_map(|texto| ler_preset(texto).ok())
        .collect()
}

/// O preset de fábrica com esse id, se houver.
#[must_use]
pub fn preset_de_fabrica(id: &PresetId) -> Option<Preset> {
    presets_de_fabrica()
        .into_iter()
        .find(|preset| &preset.id == id)
}

/// Indica se o id é de um preset de fábrica.
#[must_use]
pub fn e_de_fabrica(id: &PresetId) -> bool {
    preset_de_fabrica(id).is_some()
}

/// O preset "Padrão" de fábrica (com o `Preset::default()` como última rede).
#[must_use]
pub fn preset_padrao() -> Preset {
    PresetId::try_from(ID_PADRAO)
        .ok()
        .and_then(|id| preset_de_fabrica(&id))
        .unwrap_or_default()
}

/// Confere todos os JSON de fábrica (usado nos testes).
///
/// # Errors
///
/// O primeiro erro de leitura.
pub fn validar_fabrica() -> Result<usize, ErroPreset> {
    for texto in FABRICA {
        ler_preset(texto)?;
    }
    Ok(FABRICA.len())
}
