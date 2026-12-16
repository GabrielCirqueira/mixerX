use crate::erro::ErroPreset;
use crate::preset::PresetId;
use crate::saida::efeitos::PresetSaida;

const FABRICA_SAIDA: [&str; 14] = [
    include_str!("../../fabrica_saida/padrao.json"),
    include_str!("../../fabrica_saida/graves_fortes.json"),
    include_str!("../../fabrica_saida/mega_grave.json"),
    include_str!("../../fabrica_saida/musica.json"),
    include_str!("../../fabrica_saida/jogos_passos.json"),
    include_str!("../../fabrica_saida/cinema.json"),
    include_str!("../../fabrica_saida/volume_extra.json"),
    include_str!("../../fabrica_saida/volume_maximo.json"),
    include_str!("../../fabrica_saida/estourado_quente.json"),
    include_str!("../../fabrica_saida/estourado_extremo.json"),
    include_str!("../../fabrica_saida/bass_booster.json"),
    include_str!("../../fabrica_saida/rock.json"),
    include_str!("../../fabrica_saida/vocal.json"),
    include_str!("../../fabrica_saida/eletronica.json"),
];

pub const ID_SAIDA_PADRAO: &str = "10000000-0000-4000-8000-000000000001";

pub fn ler_preset_saida(texto: &str) -> Result<PresetSaida, ErroPreset> {
    let preset: PresetSaida = serde_json::from_str(texto)?;
    preset.validar()?;
    Ok(preset)
}

#[must_use]
pub fn presets_saida_de_fabrica() -> Vec<PresetSaida> {
    FABRICA_SAIDA
        .iter()
        .filter_map(|texto| ler_preset_saida(texto).ok())
        .collect()
}

#[must_use]
pub fn preset_saida_de_fabrica(id: &PresetId) -> Option<PresetSaida> {
    presets_saida_de_fabrica()
        .into_iter()
        .find(|preset| &preset.id == id)
}

#[must_use]
pub fn e_saida_de_fabrica(id: &PresetId) -> bool {
    preset_saida_de_fabrica(id).is_some()
}

#[must_use]
pub fn preset_saida_padrao() -> PresetSaida {
    PresetId::try_from(ID_SAIDA_PADRAO)
        .ok()
        .and_then(|id| preset_saida_de_fabrica(&id))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_catorze_perfis_de_fabrica_de_saida_sao_validos() {
        let lista = presets_saida_de_fabrica();
        assert_eq!(lista.len(), 14);
        assert_eq!(preset_saida_padrao().nome, "Padrão");
    }
}
