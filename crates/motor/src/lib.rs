//! Engine de áudio: orquestração da cadeia, parâmetros atômicos, comandos e telemetria.

pub mod acumulador;
pub mod cadeia;
pub mod comandos;
pub mod parametros;
pub mod ponte;
pub mod reamostragem;
pub mod telemetria;

pub use acumulador::Acumulador;
pub use cadeia::Cadeia;
pub use comandos::ComandoMotor;
pub use parametros::ParametrosAtomicos;
pub use ponte::{
    criar_ponte, ConfigPonte, EstatisticasPonte, LadoEntrada, LadoSaida, RetratoPonte,
    TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
pub use reamostragem::Reamostrador;
pub use telemetria::TelemetriaAudio;
