//! Ganho de entrada ou de saída ligado a um parâmetro atômico.

use std::sync::Arc;

use dsp::{Amostras, Decibeis, Ganho, Processador, TaxaAmostragem};

use crate::parametros::ParametroAtomico;

/// Ganho que segue o parâmetro atômico (rampa de 20 ms a cada mudança).
#[derive(Debug)]
pub struct EfeitoGanho {
    ganho: Ganho,
    parametro: Arc<ParametroAtomico<Decibeis>>,
}

impl EfeitoGanho {
    /// Cria o efeito já no valor atual do parâmetro.
    #[must_use]
    pub fn new(parametro: Arc<ParametroAtomico<Decibeis>>) -> Self {
        Self {
            ganho: Ganho::new(parametro.ler()),
            parametro,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.ganho.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        self.ganho.definir(self.parametro.ler());
        self.ganho.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.ganho.definir(self.parametro.ler());
        self.ganho.resetar();
    }
}
