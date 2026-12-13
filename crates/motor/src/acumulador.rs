//! Junta os pedaços de tamanho variável entregues pelo driver em blocos de tamanho fixo.
//!
//! Os efeitos sempre recebem exatamente o mesmo número de amostras (480 a 48 kHz = 10 ms),
//! não importa quantas o driver entregue por callback.

use dsp::Amostras;

/// Acumulador de amostras com buffer pré-alocado do tamanho de um bloco.
#[derive(Debug)]
pub struct Acumulador {
    bloco: Vec<f32>,
    preenchidas: usize,
}

impl Acumulador {
    /// Cria o acumulador (aloca; chame fora da thread de áudio). Tamanho mínimo: 1 amostra.
    #[must_use]
    pub fn new(tamanho_bloco: Amostras) -> Self {
        Self {
            bloco: vec![0.0; tamanho_bloco.valor().max(1)],
            preenchidas: 0,
        }
    }

    /// Acrescenta amostras e chama `ao_completar` para cada bloco que ficar cheio.
    ///
    /// Não aloca: o bloco entregue é o buffer interno, reutilizado a cada chamada.
    pub fn empurrar(&mut self, mut amostras: &[f32], mut ao_completar: impl FnMut(&mut [f32])) {
        while !amostras.is_empty() {
            let Some(livre) = self.bloco.get_mut(self.preenchidas..) else {
                return;
            };
            let copiar = livre.len().min(amostras.len());
            let (agora, resto) = amostras.split_at(copiar);
            if let Some(destino) = livre.get_mut(..copiar) {
                destino.copy_from_slice(agora);
            }
            self.preenchidas += copiar;
            amostras = resto;
            if self.preenchidas == self.bloco.len() {
                ao_completar(&mut self.bloco);
                self.preenchidas = 0;
            }
        }
    }

    /// Descarta as amostras parciais acumuladas.
    pub fn limpar(&mut self) {
        self.preenchidas = 0;
    }

    /// Quantas amostras estão esperando o bloco completar.
    #[must_use]
    pub fn pendentes(&self) -> usize {
        self.preenchidas
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pedacos_variaveis_viram_blocos_fixos_na_ordem() {
        let mut acumulador = Acumulador::new(Amostras::new(4));
        let mut blocos: Vec<Vec<f32>> = Vec::new();
        let sinal: Vec<f32> = (0..11).map(|i| i as f32).collect();
        for pedaco in [&sinal[..3], &sinal[3..4], &sinal[4..10], &sinal[10..]] {
            acumulador.empurrar(pedaco, |bloco| blocos.push(bloco.to_vec()));
        }
        assert_eq!(
            blocos,
            vec![vec![0.0, 1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0, 7.0]]
        );
        assert_eq!(acumulador.pendentes(), 3);
    }

    #[test]
    fn limpar_descarta_o_parcial() {
        let mut acumulador = Acumulador::new(Amostras::new(4));
        acumulador.empurrar(&[1.0, 2.0], |_| {});
        acumulador.limpar();
        let mut primeiro = Vec::new();
        acumulador.empurrar(&[5.0, 6.0, 7.0, 8.0], |bloco| primeiro = bloco.to_vec());
        assert_eq!(primeiro, vec![5.0, 6.0, 7.0, 8.0]);
    }

    #[test]
    fn tamanho_zero_nao_trava() {
        let mut acumulador = Acumulador::new(Amostras::ZERO);
        let mut contagem = 0;
        acumulador.empurrar(&[1.0, 2.0], |_| contagem += 1);
        assert_eq!(contagem, 2);
    }
}
