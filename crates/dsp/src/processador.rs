//! Contrato comum implementado por todos os processadores da cadeia de áudio.

use crate::unidades::{Amostras, TaxaAmostragem};

/// Contrato base para todo efeito na cadeia de áudio em tempo real.
pub trait Processador: Send {
    /// Chamado fora da thread de áudio para pré-alocar buffers e calcular coeficientes.
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, tamanho_maximo_bloco: Amostras);

    /// Chamado na thread de áudio; proibido alocar memória, usar locks ou realizar I/O.
    fn processar(&mut self, bloco: &mut [f32]);

    /// Zera o estado interno (buffers, envelopes e histórico de filtros).
    fn resetar(&mut self);

    /// Latência algorítmica adicionada por este efeito, em amostras.
    fn latencia(&self) -> Amostras {
        Amostras::ZERO
    }
}
