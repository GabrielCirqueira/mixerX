//! Equalizador e de-esser ligados aos parâmetros atômicos.

use std::sync::Arc;

use dsp::{Amostras, DeEsser, Equalizador, Processador, TaxaAmostragem};

use crate::parametros::{ParametrosDeEsser, ParametrosEq};

/// Equalizador de 6 bandas da cadeia: lê as bandas uma vez por bloco.
///
/// O estado das 6 bandas (~1 KB) fica numa `Box`, alocada na thread de controle ao montar a
/// cadeia, para não inchar todas as variantes de `Efeito`.
#[derive(Debug)]
pub struct EfeitoEqualizador {
    equalizador: Box<Equalizador>,
    parametros: Arc<ParametrosEq>,
}

impl EfeitoEqualizador {
    /// Cria o equalizador com as bandas atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosEq>) -> Self {
        Self {
            equalizador: Box::new(Equalizador::new(parametros.configuracao())),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.equalizador.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        for (indice, banda) in self.parametros.configuracao().into_iter().enumerate() {
            self.equalizador.definir_banda(indice, banda);
        }
        self.equalizador.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.equalizador.resetar();
    }

    pub(crate) fn latencia(&self) -> Amostras {
        self.equalizador.latencia()
    }
}

/// De-esser da cadeia.
#[derive(Debug)]
pub struct EfeitoDeEsser {
    de_esser: DeEsser,
    parametros: Arc<ParametrosDeEsser>,
}

impl EfeitoDeEsser {
    /// Cria o de-esser com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosDeEsser>) -> Self {
        Self {
            de_esser: DeEsser::new(parametros.configuracao()),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.de_esser.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        let configuracao = self.parametros.configuracao();
        if configuracao != self.de_esser.configuracao() {
            self.de_esser.definir(configuracao);
        }
        self.de_esser.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.de_esser.resetar();
    }

    pub(crate) fn latencia(&self) -> Amostras {
        self.de_esser.latencia()
    }

    pub(crate) fn reducao_db(&self) -> f32 {
        self.de_esser.reducao_db()
    }
}
