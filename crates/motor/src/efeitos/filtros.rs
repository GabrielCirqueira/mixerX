//! Passa-alta e notch ligados aos parâmetros atômicos.

use std::sync::Arc;

use dsp::{Amostras, Notch, PassaAlta, Processador, TaxaAmostragem};

use crate::parametros::{ParametrosNotch, ParametrosPassaAlta};

/// Passa-alta que segue frequência (suavizada) e inclinação dos parâmetros.
#[derive(Debug)]
pub struct EfeitoPassaAlta {
    filtro: PassaAlta,
    parametros: Arc<ParametrosPassaAlta>,
}

impl EfeitoPassaAlta {
    /// Cria o filtro com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosPassaAlta>) -> Self {
        Self {
            filtro: PassaAlta::new(parametros.frequencia().ler(), parametros.inclinacao().ler()),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.filtro.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        self.ler_parametros();
        self.filtro.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.ler_parametros();
        self.filtro.resetar();
    }

    fn ler_parametros(&mut self) {
        self.filtro
            .definir_frequencia(self.parametros.frequencia().ler());
        self.filtro
            .definir_inclinacao(self.parametros.inclinacao().ler());
    }
}

/// Notch que segue a rede elétrica e os harmônicos dos parâmetros.
#[derive(Debug)]
pub struct EfeitoNotch {
    filtro: Notch,
    parametros: Arc<ParametrosNotch>,
}

impl EfeitoNotch {
    /// Cria o notch com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosNotch>) -> Self {
        Self {
            filtro: Notch::new(parametros.rede().ler(), parametros.harmonicos().ler()),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.filtro.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        self.ler_parametros();
        self.filtro.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.ler_parametros();
        self.filtro.resetar();
    }

    fn ler_parametros(&mut self) {
        self.filtro.definir_rede(self.parametros.rede().ler());
        self.filtro
            .definir_harmonicos(self.parametros.harmonicos().ler());
    }
}
