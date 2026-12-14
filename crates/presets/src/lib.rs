//! Presets do `MixerX`: modelo, presets de fábrica, migração, disco e salvamento automático.
//!
//! O crate não conhece o Tauri: o app resolve a pasta de dados e a passa a [`Armazenamento`].

pub mod armazenamento;
pub mod automatico;
pub mod configuracao;
pub mod efeitos;
pub mod erro;
pub mod fabrica;
pub mod migracao;
pub mod preset;

pub use armazenamento::{Armazenamento, OrigemPreset, ResumoPreset, EXTENSAO_EXPORTACAO};
pub use automatico::{SalvamentoAutomatico, ATRASO_PADRAO};
pub use configuracao::{
    Atalhos, ConfiguracaoApp, FallbackEntrada, PreferenciasInterface, PreferenciasMonitor,
    PreferenciasVoz, VozEscolhida,
};
pub use efeitos::compressor::{ConfigCompressor, DeteccaoConfig};
pub use efeitos::eq::{ConfigBandaEq, ConfigDeEsser, ConfigEq, TipoBandaConfig};
pub use efeitos::filtros::{ConfigNotch, ConfigPassaAlta};
pub use efeitos::ganho::ConfigGanho;
pub use efeitos::gate::ConfigGate;
pub use efeitos::limiter::ConfigLimiter;
pub use efeitos::ruido::ConfigSupressaoRuido;
pub use erro::ErroPreset;
pub use fabrica::{preset_padrao, presets_de_fabrica, ID_PADRAO};
pub use migracao::ler_preset;
pub use preset::{EfeitosPreset, Preset, PresetId, NOME_MAXIMO, VERSAO_SCHEMA_ATUAL};
