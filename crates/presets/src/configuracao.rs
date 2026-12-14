//! Configuração do app, separada dos presets: dispositivos, preset ativo, interface e atalhos.

use serde::{Deserialize, Serialize};

use crate::preset::PresetId;

/// Versão atual do formato de `configuracao.json`.
pub const VERSAO_CONFIGURACAO: u32 = 1;

/// Preferências da janela e da bandeja.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "preferências liga/desliga independentes, gravadas como JSON plano"
)]
pub struct PreferenciasInterface {
    /// Abrir junto com o Windows.
    pub iniciar_com_windows: bool,
    /// Abrir direto na bandeja, sem mostrar a janela.
    pub iniciar_minimizado: bool,
    /// O "X" da janela esconde na bandeja em vez de fechar.
    pub fechar_para_bandeja: bool,
    /// Mostra o aviso "MUTADO" no canto da tela enquanto mutado.
    pub mostrar_overlay_mudo: bool,
    /// O aviso "o MixerX continua na bandeja" já foi mostrado.
    pub aviso_bandeja_visto: bool,
    /// O primeiro uso guiado já foi concluído.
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
    /// Volta para o preset anterior.
    pub preset_anterior: Option<String>,
    /// Segurar para falar (solto = mudo).
    pub push_to_talk: Option<String>,
}

/// O que fazer quando o microfone escolhido some.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackEntrada {
    /// Fica mudo e avisa, esperando o microfone escolhido voltar.
    #[default]
    EsperarEscolhido,
    /// Usa o microfone padrão do Windows enquanto isso.
    UsarPadrao,
}

/// Monitor nos fones (começa sempre desligado; só o dispositivo e o volume são lembrados).
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasMonitor {
    /// Id da saída dos fones.
    pub dispositivo: Option<String>,
    /// Volume do monitor, em dB inteiros (−60 a +6).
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

/// Voz divertida aplicada sobre a voz tratada (vale para todos os perfis).
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VozEscolhida {
    /// Sem efeito.
    #[default]
    Nenhuma,
    /// Bem aguda.
    Esquilo,
    /// Aguda e leve.
    Crianca,
    /// Mais grave.
    Grave,
    /// Muito grave.
    Gigante,
    /// Metálica.
    Robo,
    /// Alienígena.
    Alienigena,
    /// Demônio.
    Demonio,
    /// Fantasma.
    Fantasma,
    /// Monstro.
    Monstro,
    /// Caverna.
    Caverna,
    /// Estádio.
    Estadio,
    /// Banheiro.
    Banheiro,
    /// Debaixo d'água.
    DebaixoDagua,
    /// Rádio antigo.
    Radio,
    /// Telefone.
    Telefone,
    /// Megafone.
    Megafone,
}

/// Voz divertida e a sua intensidade.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreferenciasVoz {
    /// Voz escolhida.
    pub voz: VozEscolhida,
    /// Intensidade, de 0 a 100 %.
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
    /// Monitor nos fones.
    pub monitor: PreferenciasMonitor,
    /// Microfone sumiu: esperar ou usar o padrão.
    pub fallback_entrada: FallbackEntrada,
    /// Voz divertida.
    pub voz: PreferenciasVoz,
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
        }
    }
}
