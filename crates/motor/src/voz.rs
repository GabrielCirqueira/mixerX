//! Voz divertida no fim da cadeia: parâmetros atômicos (controle → áudio) e o efeito.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use atomic_float::AtomicF32;
use dsp::{ProcessadorVoz, TaxaAmostragem, TipoVoz};

/// Voz e intensidade escolhidas, lidas pelo áudio a cada bloco.
#[derive(Debug)]
pub struct ParametrosVoz {
    voz: AtomicU8,
    intensidade: AtomicF32,
}

impl Default for ParametrosVoz {
    fn default() -> Self {
        Self {
            voz: AtomicU8::new(TipoVoz::Nenhuma.codigo()),
            intensidade: AtomicF32::new(1.0),
        }
    }
}

impl ParametrosVoz {
    /// Escolhe a voz e a intensidade (0 a 1).
    pub fn definir(&self, voz: TipoVoz, intensidade: f32) {
        self.intensidade
            .store(intensidade.clamp(0.0, 1.0), Ordering::Relaxed);
        self.voz.store(voz.codigo(), Ordering::Release);
    }

    /// Voz escolhida.
    #[must_use]
    pub fn voz(&self) -> TipoVoz {
        TipoVoz::de_codigo(self.voz.load(Ordering::Acquire))
    }

    /// Intensidade escolhida (0 a 1).
    #[must_use]
    pub fn intensidade(&self) -> f32 {
        self.intensidade.load(Ordering::Relaxed)
    }
}

/// O efeito de voz que vive no motor (depois da cadeia, antes do monitor e da saída).
#[derive(Debug)]
pub struct EfeitoVoz {
    processador: ProcessadorVoz,
    parametros: Arc<ParametrosVoz>,
}

impl EfeitoVoz {
    /// Cria o efeito (aloca os buffers aqui, fora da thread de áudio).
    #[must_use]
    pub fn new(taxa: TaxaAmostragem, parametros: Arc<ParametrosVoz>) -> Self {
        let mut processador = ProcessadorVoz::new(taxa);
        processador.definir(parametros.voz(), parametros.intensidade());
        Self {
            processador,
            parametros,
        }
    }

    /// Aplica a voz no bloco; com `ativo = false` (bypass geral) a voz sai de cena com fade.
    pub fn processar(&mut self, bloco: &mut [f32], ativo: bool) {
        let voz = if ativo {
            self.parametros.voz()
        } else {
            TipoVoz::Nenhuma
        };
        self.processador.definir(voz, self.parametros.intensidade());
        self.processador.processar(bloco);
    }
}
