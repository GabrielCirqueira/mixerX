//! Núcleo matemático de processamento digital de sinais (DSP).
//!
//! Este crate não realiza I/O, alocação na thread de áudio nem depende de Tauri ou `cpal`.

pub mod dinamica;
pub mod eq;
pub mod erro;
pub mod filtros;
pub mod medicao;
pub mod processador;
pub mod ruido;
pub mod sinal;
pub mod suavizacao;
#[cfg(any(test, feature = "testes"))]
pub mod testes;
pub mod unidades;
pub mod voz;

pub use dinamica::compressor::{Compensacao, Compressor, ConfiguracaoCompressor};
pub use dinamica::curva::Razao;
pub use dinamica::de_esser::{ConfiguracaoDeEsser, DeEsser};
pub use dinamica::detector::{DetectorNivel, Envelope, FiltroDetector, ModoDeteccao};
pub use dinamica::ganho::Ganho;
pub use dinamica::gate::{ConfiguracaoGate, Gate};
pub use dinamica::limiter::Limiter;
pub use eq::banda::{ConfigBanda, EstadoBanda, FatorQ, TipoBanda};
pub use eq::equalizador::{bandas_padrao, Equalizador, QUANTIDADE_BANDAS};
pub use eq::resposta::{frequencias_logaritmicas, resposta_em_frequencia};
pub use erro::ErroDsp;
pub use filtros::biquad::{Biquad, Coeficientes};
pub use filtros::notch::{Harmonicos, Notch, RedeEletrica};
pub use filtros::passa_alta::{Inclinacao, PassaAlta};
pub use processador::Processador;
pub use ruido::modelo::{ForcaSupressao, ModeloRuido, PosFiltro, QUADRO_MODELO_AMOSTRAS};
pub use sinal::{coeficiente_suavizacao, e_finito, pico, rms, sanear};
pub use suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
pub use unidades::{Amostras, Decibeis, GanhoLinear, Hertz, Milissegundos, TaxaAmostragem};
pub use voz::{ProcessadorVoz, TipoVoz};

/// Reexportações controladas das bibliotecas matemáticas base para os submódulos de DSP.
pub mod libs {
    pub use biquad;
    pub use dasp;
    pub use fundsp;
}
