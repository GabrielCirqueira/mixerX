use crate::unidades::{Amostras, TaxaAmostragem};

pub trait Processador: Send {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, tamanho_maximo_bloco: Amostras);

    fn processar(&mut self, bloco: &mut [f32]);

    fn resetar(&mut self);

    fn latencia(&self) -> Amostras {
        Amostras::ZERO
    }
}
