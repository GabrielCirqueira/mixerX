//! Vozes divertidas (esquilo, robô, caverna...) aplicadas sobre a voz já tratada.
//!
//! Tudo é DSP clássico, sem IA: mudança de tom por linha de atraso, modulação em anel,
//! vibrato, tremolo, filtros, distorção, *bitcrusher*, eco e reverberação. Cada voz é uma
//! [`receitas::Receita`] que liga essas peças; a intensidade (0 a 1) leva da voz natural
//! até a receita completa.

pub mod atraso;
pub mod processador;
pub mod receitas;
pub mod reverb;
pub mod tom;

pub use processador::ProcessadorVoz;
pub use receitas::{Receita, TipoVoz};
