//! Compressor ligado aos parâmetros atômicos.

use std::sync::Arc;

use dsp::{Amostras, Compressor, Processador, TaxaAmostragem};

use crate::parametros::ParametrosCompressor;

/// Compressor da cadeia: lê os parâmetros uma vez por bloco e só recalcula quando mudam.
#[derive(Debug)]
pub struct EfeitoCompressor {
    compressor: Compressor,
    parametros: Arc<ParametrosCompressor>,
}

impl EfeitoCompressor {
    /// Cria o compressor com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosCompressor>) -> Self {
        Self {
            compressor: Compressor::new(parametros.configuracao()),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.compressor.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        let configuracao = self.parametros.configuracao();
        if configuracao != self.compressor.configuracao() {
            self.compressor.definir(configuracao);
        }
        self.compressor.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.compressor.resetar();
    }

    pub(crate) fn latencia(&self) -> Amostras {
        self.compressor.latencia()
    }

    pub(crate) fn reducao_db(&self) -> f32 {
        self.compressor.reducao_db()
    }
}
