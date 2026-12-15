use crate::erro::ErroPreset;
use crate::migracao::ler_preset;
use crate::preset::{Preset, PresetId};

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

pub const ID_PADRAO: &str = "00000000-0000-4000-8000-000000000001";

#[must_use]
pub fn presets_de_fabrica() -> Vec<Preset> {
    FABRICA
        .iter()
        .filter_map(|texto| ler_preset(texto).ok())
        .collect()
}

#[must_use]
pub fn preset_de_fabrica(id: &PresetId) -> Option<Preset> {
    presets_de_fabrica()
        .into_iter()
        .find(|preset| &preset.id == id)
}

#[must_use]
pub fn e_de_fabrica(id: &PresetId) -> bool {
    preset_de_fabrica(id).is_some()
}

#[must_use]
pub fn preset_padrao() -> Preset {
    PresetId::try_from(ID_PADRAO)
        .ok()
        .and_then(|id| preset_de_fabrica(&id))
        .unwrap_or_default()
}

pub fn validar_fabrica() -> Result<usize, ErroPreset> {
    for texto in FABRICA {
        ler_preset(texto)?;
    }
    Ok(FABRICA.len())
}
