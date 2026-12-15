pub mod armazenamento;
pub mod automatico;
pub mod configuracao;
pub mod efeitos;
pub mod erro;
pub mod fabrica;
pub mod migracao;
pub mod preset;
pub mod saida;

pub use armazenamento::{Armazenamento, OrigemPreset, ResumoPreset, EXTENSAO_EXPORTACAO};
pub use automatico::{SalvamentoAutomatico, ATRASO_PADRAO};
pub use configuracao::{
    Atalhos, ConfiguracaoApp, FallbackEntrada, PreferenciasInterface, PreferenciasMonitor,
    PreferenciasSaida, PreferenciasVoz, VozEscolhida,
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
pub use saida::{
    e_saida_de_fabrica, preset_saida_padrao, presets_saida_de_fabrica, ArmazenamentoSaida,
    ConfigAgudosSaida, ConfigCompressorSaida, ConfigEqSaida, ConfigEspacialSaida,
    ConfigEstouradoSaida, ConfigGravesSaida, ConfigLimiterSaida, EfeitosSaida, ModoEstouradoConfig,
    PresetSaida, SalvamentoAutomaticoSaida, EXTENSAO_EXPORTACAO_SAIDA, FREQUENCIAS_EQ_SAIDA_HZ,
    ID_SAIDA_PADRAO, QUANTIDADE_BANDAS_EQ_SAIDA,
};
