//! Efeitos reais da cadeia: cada um junta o processador do `dsp` à sua parte dos
//! parâmetros atômicos, lida uma vez por bloco.

pub mod compressor;
pub mod eq;
pub mod filtros;
pub mod ganho;
pub mod gate;
pub mod limiter;
pub mod ruido;
