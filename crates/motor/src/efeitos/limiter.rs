//! Limiter de segurança ligado aos parâmetros atômicos de teto e release.

use std::sync::Arc;

use dsp::{Amostras, Limiter, Processador, TaxaAmostragem};

use crate::parametros::ParametrosLimiter;

/// Limiter fixo no fim da cadeia; continua ativo mesmo com o bypass geral.
#[derive(Debug)]
pub struct EfeitoLimiter {
    limiter: Limiter,
    parametros: Arc<ParametrosLimiter>,
    taxa: TaxaAmostragem,
}

impl EfeitoLimiter {
    /// Cria o limiter com os valores atuais dos parâmetros.
    #[must_use]
    pub fn new(parametros: Arc<ParametrosLimiter>) -> Self {
        Self {
            limiter: Limiter::new(parametros.teto().ler(), parametros.release().ler()),
            parametros,
            taxa: TaxaAmostragem::HZ_48000,
        }
    }

    pub(crate) fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        self.taxa = taxa;
        self.limiter.preparar(taxa, bloco_maximo);
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        self.limiter.definir_teto(self.parametros.teto().ler());
        self.limiter
            .definir_release(self.parametros.release().ler(), self.taxa);
        self.limiter.processar(bloco);
    }

    pub(crate) fn resetar(&mut self) {
        self.limiter.resetar();
    }

    pub(crate) fn latencia(&self) -> Amostras {
        self.limiter.latencia()
    }

    pub(crate) fn reducao_db(&self) -> f32 {
        self.limiter.reducao_db()
    }
}
