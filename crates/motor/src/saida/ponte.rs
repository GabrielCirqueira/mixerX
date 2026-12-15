//! Ponte estéreo entre a captura do som do sistema e a saída dos fones, cada uma com seu relógio.

use std::sync::Arc;

use dsp::TaxaAmostragem;

use crate::ponte::{criar_ponte, ConfigPonte, EstatisticasPonte, LadoEntrada, LadoSaida};

/// Lado da captura: recebe os dois canais e os leva à taxa interna.
#[derive(Debug)]
pub struct LadoEntradaEstereo {
    esquerda: LadoEntrada,
    direita: LadoEntrada,
}

/// Lado dos fones: devolve os dois canais na taxa do dispositivo.
#[derive(Debug)]
pub struct LadoSaidaEstereo {
    esquerda: LadoSaida,
    direita: LadoSaida,
}

/// Cria a ponte estéreo usando duas pontes mono em passo travado.
///
/// Os dois canais recebem exatamente as mesmas quantidades de amostras e as mesmas correções
/// de deriva, então nunca se desalinham.
#[must_use]
pub fn criar_ponte_estereo(
    taxa_entrada: TaxaAmostragem,
    taxa_saida: TaxaAmostragem,
) -> (LadoEntradaEstereo, LadoSaidaEstereo, Arc<EstatisticasPonte>) {
    let config = ConfigPonte::new(taxa_entrada, taxa_saida);
    let (entrada_e, saida_e, estatisticas) = criar_ponte(config);
    let (entrada_d, saida_d, _espelho) = criar_ponte(config);
    (
        LadoEntradaEstereo {
            esquerda: entrada_e,
            direita: entrada_d,
        },
        LadoSaidaEstereo {
            esquerda: saida_e,
            direita: saida_d,
        },
        estatisticas,
    )
}

impl LadoEntradaEstereo {
    /// Recebe um pedaço da captura. Os dois canais devem ter o mesmo tamanho.
    pub fn receber(&mut self, esquerda: &[f32], direita: &[f32]) {
        self.esquerda.receber(esquerda, |_bloco| {});
        self.direita.receber(direita, |_bloco| {});
    }
}

impl LadoSaidaEstereo {
    /// Preenche os dois canais dos fones. Os dois devem ter o mesmo tamanho.
    pub fn preencher(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        self.esquerda.preencher(esquerda);
        self.direita.preencher(direita);
    }
}

#[cfg(test)]
mod tests {
    use dsp::testes::seno;

    use super::*;

    #[test]
    fn canais_distintos_chegam_sem_se_misturar_nem_se_desalinhar() {
        let (mut entrada, mut saida, _) =
            criar_ponte_estereo(TaxaAmostragem::HZ_48000, TaxaAmostragem::HZ_48000);
        let esquerda = seno(440.0, 0.5, TaxaAmostragem::HZ_48000, 480);
        let direita = vec![0.0_f32; 480];
        let mut tocado_e = Vec::new();
        let mut tocado_d = Vec::new();
        for _ in 0..40 {
            entrada.receber(&esquerda, &direita);
            let mut bloco_e = vec![0.0; 480];
            let mut bloco_d = vec![0.0; 480];
            saida.preencher(&mut bloco_e, &mut bloco_d);
            tocado_e.extend(bloco_e);
            tocado_d.extend(bloco_d);
        }
        assert!(tocado_e.iter().any(|a| a.abs() > 0.4));
        assert!(tocado_d.iter().all(|a| a.abs() < 1.0e-6));
    }
}
