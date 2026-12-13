//! Noise gate ligado aos parâmetros atômicos.

use std::sync::Arc;

use dsp::{Amostras, ConfiguracaoGate, Gate, Processador, TaxaAmostragem};

use crate::parametros::ParametrosGate;

/// Noise gate da cadeia: lê os parâmetros uma vez por bloco e só recalcula quando mudam.
#[derive(Debug)]
pub struct EfeitoGate {
    gate: Gate,
    parametros: Arc<ParametrosGate>,
}

impl EfeitoGate {
    /// Cria o gate com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosGate>) -> Self {
        Self {
            gate: Gate::new(parametros.configuracao()),
            parametros,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        // O lookahead (tamanho da linha de atraso) só muda aqui, fora da thread de áudio.
        self.gate = Gate::new(self.parametros.configuracao());
        self.gate.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        let configuracao = ConfiguracaoGate {
            lookahead: self.gate.configuracao().lookahead,
            ..self.parametros.configuracao()
        };
        if configuracao != self.gate.configuracao() {
            self.gate.definir(configuracao);
        }
        self.gate.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.gate.resetar();
    }

    pub(crate) fn latencia(&self) -> Amostras {
        self.gate.latencia()
    }

    pub(crate) fn reducao_db(&self) -> f32 {
        self.gate.reducao_db()
    }

    pub(crate) fn aberto(&self) -> bool {
        self.gate.aberto()
    }
}
