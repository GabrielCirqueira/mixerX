pub mod agudos;
pub mod compressor;
pub mod equalizador;
pub mod espacial;
pub mod estourado;
pub mod graves;
pub mod limiter;

pub use agudos::ClarezaAgudos;
pub use compressor::{CompressorEstereo, ConfigCompressorEstereo};
pub use equalizador::{
    bandas_saida_padrao, resposta_saida_em_frequencia, CurvaTomSaida, EqualizadorSaida,
    FREQUENCIAS_BANDAS_SAIDA_HZ, QUANTIDADE_BANDAS_SAIDA,
};
pub use espacial::{EspacialEstereo, GanhoEstereo};
pub use estourado::{Estourado, ModoEstourado};
pub use graves::{CorteSubGrave, ReforcoGraves};
pub use limiter::LimiterEstereo;
