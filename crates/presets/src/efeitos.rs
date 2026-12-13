//! Configurações serializáveis de cada efeito (DTOs puros, sem tipos de DSP).
//!
//! Os valores são números simples no JSON; a validação de faixa acontece ao aplicar
//! o preset no motor, que satura cada campo na faixa do efeito.

pub mod compressor;
pub mod eq;
pub mod filtros;
pub mod ganho;
pub mod gate;
pub mod limiter;
pub mod ruido;
