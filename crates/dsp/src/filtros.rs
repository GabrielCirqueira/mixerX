//! Filtros IIR: biquad (RBJ, *Transposed Direct Form II*), passa-alta e notch.

pub mod biquad;
pub mod notch;
pub mod passa_alta;

/// Enquanto um parâmetro de filtro está em rampa, os coeficientes são recalculados a cada
/// sub-bloco deste tamanho (15 recálculos por bloco de 480), nunca por amostra.
pub const SUBBLOCO_COEFICIENTES: usize = 32;
