use serde::{Deserialize, Serialize};

use crate::preset::PresetId;

pub const VERSAO_CONFIGURACAO: u32 = 1;

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "preferências liga/desliga independentes, gravadas como JSON plano"
)]
pub struct PreferenciasInterface {
    pub iniciar_com_windows: bool,
    pub iniciar_minimizado: bool,
    pub fechar_para_bandeja: bool,
    pub mostrar_overlay_mudo: bool,
    pub aviso_bandeja_visto: bool,
    pub boas_vindas_concluidas: bool,
}

impl Default for PreferenciasInterface {
    fn default() -> Self {
        Self {
            iniciar_com_windows: false,
            iniciar_minimizado: false,
            fechar_para_bandeja: true,
            mostrar_overlay_mudo: true,
            aviso_bandeja_visto: false,
            boas_vindas_concluidas: false,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Atalhos {
    pub alternar_mudo: Option<String>,
    pub alternar_bypass: Option<String>,
    pub proximo_preset: Option<String>,
    pub preset_anterior: Option<String>,
    pub push_to_talk: Option<String>,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackEntrada {
    #[default]
    EsperarEscolhido,
    UsarPadrao,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasMonitor {
    pub dispositivo: Option<String>,
    pub volume_db: i32,
}

impl Default for PreferenciasMonitor {
    fn default() -> Self {
        Self {
            dispositivo: None,
            volume_db: -6,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VozEscolhida {
    #[default]
    Nenhuma,
    Esquilo,
    Crianca,
    Grave,
    Gigante,
    Robo,
    Alienigena,
    Demonio,
    Fantasma,
    Monstro,
    Caverna,
    Estadio,
    Banheiro,
    DebaixoDagua,
    Radio,
    Telefone,
    Megafone,
    VozAguda,
    Locutor,
    Zumbi,
    Velhinho,
    Ciborgue,
    VilaoMascarado,
    Anjo,
    Inseto,
    ComFrio,
    Tonto,
    Catedral,
    EcoMontanha,
    DentroDoTubo,
    Aeroporto,
    WalkieTalkie,
    DriveThru,
    OitoBits,
    DiscoAntigo,
    Homem,
    Mulher,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasVoz {
    pub voz: VozEscolhida,
    pub intensidade: u8,
}

impl Default for PreferenciasVoz {
    fn default() -> Self {
        Self {
            voz: VozEscolhida::Nenhuma,
            intensidade: 100,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasSaida {
    pub ativo: bool,
    pub dispositivo_fonte: Option<String>,
    pub dispositivo_fones: Option<String>,
    pub preset_ativo: Option<PresetId>,
    /// Aplicativos que ouvem o som original, sem o equalizador do PC.
    pub aplicativos_sem_equalizador: Vec<String>,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfiguracaoApp {
    pub versao: u32,
    pub dispositivo_entrada: Option<String>,
    pub dispositivo_saida: Option<String>,
    pub preset_ativo: Option<PresetId>,
    pub interface: PreferenciasInterface,
    pub atalhos: Atalhos,
    pub monitor: PreferenciasMonitor,
    pub fallback_entrada: FallbackEntrada,
    pub voz: PreferenciasVoz,
    pub saida_fones: PreferenciasSaida,
}

impl Default for ConfiguracaoApp {
    fn default() -> Self {
        Self {
            versao: VERSAO_CONFIGURACAO,
            dispositivo_entrada: None,
            dispositivo_saida: None,
            preset_ativo: None,
            interface: PreferenciasInterface::default(),
            atalhos: Atalhos::default(),
            monitor: PreferenciasMonitor::default(),
            fallback_entrada: FallbackEntrada::default(),
            voz: PreferenciasVoz::default(),
            saida_fones: PreferenciasSaida::default(),
        }
    }
}
