//! Passa-alta de 12 ou 24 dB/oitava (Butterworth) para tirar ronco grave antes de tudo.

use std::f32::consts::FRAC_1_SQRT_2;

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::filtros::SUBBLOCO_COEFICIENTES;
use crate::processador::Processador;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Hertz, Milissegundos, TaxaAmostragem};

/// Menor frequência de corte, em Hz.
pub const FREQUENCIA_MINIMA_HZ: f32 = 20.0;
/// Maior frequência de corte, em Hz.
pub const FREQUENCIA_MAXIMA_HZ: f32 = 300.0;
/// Frequência de corte padrão, em Hz.
pub const FREQUENCIA_PADRAO_HZ: f32 = 80.0;

/// Q dos dois estágios de um Butterworth de 4ª ordem.
const Q_BUTTERWORTH_4: [f32; 2] = [0.541_196_1, 1.306_563];

/// Inclinação do filtro abaixo do corte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Inclinacao {
    /// 12 dB por oitava (um biquad, Butterworth de 2ª ordem).
    Db12,
    /// 24 dB por oitava (dois biquads, Butterworth de 4ª ordem).
    Db24,
}

/// Filtro passa-alta com corte de 20 a 300 Hz, suavizado.
#[derive(Debug, Clone)]
pub struct PassaAlta {
    frequencia: ParametroSuavizado,
    inclinacao: Inclinacao,
    estagios: [Biquad; 2],
    taxa: TaxaAmostragem,
}

impl PassaAlta {
    /// Cria o filtro (frequência limitada à faixa 20–300 Hz).
    #[must_use]
    pub fn new(frequencia: Hertz, inclinacao: Inclinacao) -> Self {
        let mut filtro = Self {
            frequencia: ParametroSuavizado::new(
                limitar(frequencia),
                Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
                Rampa::Exponencial,
            ),
            inclinacao,
            estagios: [Biquad::default(); 2],
            taxa: TaxaAmostragem::HZ_48000,
        };
        filtro.atualizar_coeficientes(filtro.frequencia.atual());
        filtro
    }

    /// Define a frequência de corte (com rampa de 20 ms).
    pub fn definir_frequencia(&mut self, frequencia: Hertz) {
        self.frequencia.definir_alvo(limitar(frequencia));
    }

    /// Troca a inclinação. Ao ligar o 2º estágio, ele começa com estado zerado.
    pub fn definir_inclinacao(&mut self, inclinacao: Inclinacao) {
        if inclinacao == self.inclinacao {
            return;
        }
        self.inclinacao = inclinacao;
        self.estagios[1].resetar();
        self.atualizar_coeficientes(self.frequencia.atual());
    }

    /// Coeficientes dos estágios ativos (para desenhar a curva na interface).
    #[must_use]
    pub fn resposta_db(&self, frequencia_hz: f32) -> f32 {
        self.estagios_ativos()
            .iter()
            .map(|estagio| estagio.coeficientes().resposta_db(frequencia_hz, self.taxa))
            .sum()
    }

    fn estagios_ativos(&self) -> &[Biquad] {
        match self.inclinacao {
            Inclinacao::Db12 => &self.estagios[..1],
            Inclinacao::Db24 => &self.estagios[..],
        }
    }

    fn atualizar_coeficientes(&mut self, frequencia_hz: f32) {
        match self.inclinacao {
            Inclinacao::Db12 => {
                self.estagios[0].definir(Coeficientes::passa_alta(
                    frequencia_hz,
                    FRAC_1_SQRT_2,
                    self.taxa,
                ));
            }
            Inclinacao::Db24 => {
                for (estagio, q) in self.estagios.iter_mut().zip(Q_BUTTERWORTH_4) {
                    estagio.definir(Coeficientes::passa_alta(frequencia_hz, q, self.taxa));
                }
            }
        }
    }

    fn filtrar(&mut self, trecho: &mut [f32]) {
        let ativos = match self.inclinacao {
            Inclinacao::Db12 => 1,
            Inclinacao::Db24 => 2,
        };
        for estagio in &mut self.estagios[..ativos] {
            for amostra in trecho.iter_mut() {
                *amostra = estagio.processar_amostra(*amostra);
            }
        }
    }
}

impl Processador for PassaAlta {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.taxa = taxa_amostragem;
        self.frequencia.preparar(taxa_amostragem);
        self.atualizar_coeficientes(self.frequencia.atual());
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        if self.frequencia.esta_suavizando() {
            for trecho in bloco.chunks_mut(SUBBLOCO_COEFICIENTES) {
                let frequencia = self.frequencia.avancar(trecho.len());
                self.atualizar_coeficientes(frequencia);
                self.filtrar(trecho);
            }
        } else {
            self.filtrar(bloco);
        }
        for estagio in &mut self.estagios {
            estagio.higienizar();
        }
        for amostra in bloco {
            if !amostra.is_finite() {
                *amostra = 0.0;
            }
        }
    }

    fn resetar(&mut self) {
        self.frequencia.encaixar();
        self.atualizar_coeficientes(self.frequencia.atual());
        for estagio in &mut self.estagios {
            estagio.resetar();
        }
    }
}

fn limitar(frequencia: Hertz) -> f32 {
    frequencia
        .valor()
        .clamp(FREQUENCIA_MINIMA_HZ, FREQUENCIA_MAXIMA_HZ)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testes::{ganho_em_frequencia, seno, BLOCO_PADRAO_AMOSTRAS};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    fn preparado(frequencia: f32, inclinacao: Inclinacao) -> PassaAlta {
        let mut filtro = PassaAlta::new(Hertz::try_from(frequencia).unwrap(), inclinacao);
        filtro.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        filtro
    }

    crate::suite_basica_processador!(
        suite_passa_alta,
        PassaAlta::new(Hertz::try_from(120.0).unwrap(), Inclinacao::Db24)
    );

    #[test]
    fn corte_em_80_hz_com_12_db() {
        let mut filtro = preparado(80.0, Inclinacao::Db12);
        let corte = ganho_em_frequencia(&mut filtro, 80.0, TAXA);
        assert!((corte + 3.0).abs() < 0.5, "80 Hz: {corte}");
        filtro.resetar();
        let grave = ganho_em_frequencia(&mut filtro, 20.0, TAXA);
        assert!(grave < -20.0, "20 Hz: {grave}");
        filtro.resetar();
        let voz = ganho_em_frequencia(&mut filtro, 1_000.0, TAXA);
        assert!(voz.abs() < 0.1, "1 kHz: {voz}");
    }

    #[test]
    fn com_24_db_corta_mais_o_grave() {
        let mut filtro = preparado(80.0, Inclinacao::Db24);
        let corte = ganho_em_frequencia(&mut filtro, 80.0, TAXA);
        assert!((corte + 3.0).abs() < 0.5, "80 Hz: {corte}");
        filtro.resetar();
        let grave = ganho_em_frequencia(&mut filtro, 20.0, TAXA);
        assert!(grave < -40.0, "20 Hz: {grave}");
        assert!((filtro.resposta_db(80.0) + 3.01).abs() < 0.05);
    }

    #[test]
    fn varrer_a_frequencia_durante_um_seno_nao_estala() {
        let mut filtro = preparado(20.0, Inclinacao::Db24);
        let entrada = seno(440.0, 0.5, TAXA, 48_000);
        let maior_passo_entrada = entrada
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        let mut saida = entrada.clone();
        for (indice, bloco) in saida.chunks_mut(BLOCO_PADRAO_AMOSTRAS).enumerate() {
            // Sobe e desce entre 20 e 300 Hz a cada 10 blocos (100 ms).
            let alvo = if (indice / 10) % 2 == 0 { 300.0 } else { 20.0 };
            filtro.definir_frequencia(Hertz::try_from(alvo).unwrap());
            filtro.processar(bloco);
        }
        let maior_passo_saida = saida[BLOCO_PADRAO_AMOSTRAS..]
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            maior_passo_saida < maior_passo_entrada * 1.25,
            "derivada {maior_passo_saida} × entrada {maior_passo_entrada}"
        );
    }

    #[test]
    fn frequencia_fora_da_faixa_satura() {
        let filtro = PassaAlta::new(Hertz::try_from(1_000.0).unwrap(), Inclinacao::Db12);
        assert!((filtro.frequencia.alvo() - FREQUENCIA_MAXIMA_HZ).abs() < f32::EPSILON);
    }
}
