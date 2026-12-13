//! Engine de áudio: orquestração da cadeia, parâmetros atômicos, comandos e telemetria.

pub mod cadeia;
pub mod comandos;
pub mod parametros;
pub mod telemetria;

pub use cadeia::Cadeia;
pub use comandos::ComandoMotor;
pub use parametros::ParametrosAtomicos;
pub use telemetria::TelemetriaAudio;
