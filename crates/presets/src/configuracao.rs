//! Configuração do app, separada dos presets: dispositivos, preset ativo, interface e atalhos.

use serde::{Deserialize, Serialize};

use crate::preset::PresetId;

/// Versão atual do formato de `configuracao.json`.
pub const VERSAO_CONFIGURACAO: u32 = 1;

/// Preferências da janela e da bandeja.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasInterface {
    /// Abrir junto com o Windows.
    pub iniciar_com_windows: bool,
    /// Abrir direto na bandeja, sem mostrar a janela.
    pub iniciar_minimizado: bool,
    /// O "X" da janela esconde na bandeja em vez de fechar.
    pub fechar_para_bandeja: bool,
}

impl Default for PreferenciasInterface {
    fn default() -> Self {
        Self {
            iniciar_com_windows: false,
            iniciar_minimizado: false,
            fechar_para_bandeja: true,
        }
    }
}

/// Atalhos globais (texto no formato do Tauri, como `"Ctrl+Alt+M"`; tópico 19).
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Atalhos {
    /// Muta e desmuta o microfone.
    pub alternar_mudo: Option<String>,
    /// Liga e desliga o bypass geral.
    pub alternar_bypass: Option<String>,
    /// Vai para o próximo preset.
    pub proximo_preset: Option<String>,
}

/// O que o app lembra entre execuções (`configuracao.json`).
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfiguracaoApp {
    /// Versão do formato.
    pub versao: u32,
    /// Id estável do microfone escolhido (tópico 3); `None` = padrão do sistema.
    pub dispositivo_entrada: Option<String>,
    /// Id estável da saída (o VB-Cable); `None` = detectar.
    pub dispositivo_saida: Option<String>,
    /// Preset carregado ao abrir; `None` = "Padrão".
    pub preset_ativo: Option<PresetId>,
    /// Janela e bandeja.
    pub interface: PreferenciasInterface,
    /// Atalhos globais.
    pub atalhos: Atalhos,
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
        }
    }
}
