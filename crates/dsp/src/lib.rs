//! Núcleo matemático de processamento digital de sinais (DSP).
//!
//! Este crate não realiza I/O, alocação na thread de áudio nem depende de Tauri ou `cpal`.

pub mod dinamica;
pub mod eq;
pub mod filtros;
pub mod medicao;
pub mod processador;
pub mod ruido;

pub use processador::Processador;

/// Reexportações controladas das bibliotecas matemáticas base para os submódulos de DSP.
pub mod libs {
    pub use biquad;
    pub use dasp;
    pub use fundsp;
}
