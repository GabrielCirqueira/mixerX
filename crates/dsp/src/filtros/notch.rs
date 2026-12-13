//! Notch anti-zumbido da rede elétrica (50 ou 60 Hz) e, opcionalmente, dos harmônicos.

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::filtros::SUBBLOCO_COEFICIENTES;
use crate::processador::Processador;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Milissegundos, TaxaAmostragem};

/// Largura de cada notch em Hz (−3 dB). A mesma para a fundamental e os harmônicos.
pub const LARGURA_NOTCH_HZ: f32 = 4.0;
const QUANTIDADE_FILTROS: usize = 3;

/// Frequência da rede elétrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedeEletrica {
    /// 50 Hz (Europa, boa parte da Ásia e da África).
    Hz50,
    /// 60 Hz (Brasil, Américas). Padrão.
    Hz60,
}

impl RedeEletrica {
    /// Frequência fundamental, em Hz.
    #[must_use]
    pub const fn hertz(self) -> f32 {
        match self {
            Self::Hz50 => 50.0,
            Self::Hz60 => 60.0,
        }
    }
}

/// Se os 2 primeiros harmônicos (2× e 3× a fundamental) também são atenuados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Harmonicos {
    /// Só a fundamental.
    Desligados,
    /// Fundamental, 2º e 3º harmônicos (ex.: 60, 120 e 180 Hz).
    Atenuados,
}

/// Até três notches estreitos (Q alto) na frequência da rede e nos harmônicos.
#[derive(Debug, Clone)]
pub struct Notch {
    fundamental: ParametroSuavizado,
    harmonicos: Harmonicos,
    filtros: [Biquad; QUANTIDADE_FILTROS],
    taxa: TaxaAmostragem,
}

impl Notch {
    /// Cria o notch na frequência da rede.
    #[must_use]
    pub fn new(rede: RedeEletrica, harmonicos: Harmonicos) -> Self {
        let mut notch = Self {
            fundamental: ParametroSuavizado::new(
                rede.hertz(),
                Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
                Rampa::Exponencial,
            ),
            harmonicos,
            filtros: [Biquad::default(); QUANTIDADE_FILTROS],
            taxa: TaxaAmostragem::HZ_48000,
        };
        notch.atualizar_coeficientes(notch.fundamental.atual());
        notch
    }

    /// Troca a frequência da rede (com rampa).
    pub fn definir_rede(&mut self, rede: RedeEletrica) {
        self.fundamental.definir_alvo(rede.hertz());
    }

    /// Liga ou desliga os harmônicos. Ao ligar, os filtros extras começam com estado zerado.
    pub fn definir_harmonicos(&mut self, harmonicos: Harmonicos) {
        if harmonicos == self.harmonicos {
            return;
        }
        self.harmonicos = harmonicos;
        for filtro in &mut self.filtros[1..] {
            filtro.resetar();
        }
    }

    /// Ganho do conjunto numa frequência, em dB.
    #[must_use]
    pub fn resposta_db(&self, frequencia_hz: f32) -> f32 {
        self.filtros[..self.ativos()]
            .iter()
            .map(|filtro| filtro.coeficientes().resposta_db(frequencia_hz, self.taxa))
            .sum()
    }

    fn ativos(&self) -> usize {
        match self.harmonicos {
            Harmonicos::Desligados => 1,
            Harmonicos::Atenuados => QUANTIDADE_FILTROS,
        }
    }

    fn atualizar_coeficientes(&mut self, fundamental_hz: f32) {
        for (ordem, filtro) in (1_u8..).zip(self.filtros.iter_mut()) {
            let frequencia = fundamental_hz * f32::from(ordem);
            let q = frequencia / LARGURA_NOTCH_HZ;
            filtro.definir(Coeficientes::notch(frequencia, q, self.taxa));
        }
    }

    fn filtrar(&mut self, trecho: &mut [f32]) {
        let ativos = self.ativos();
        for filtro in &mut self.filtros[..ativos] {
            for amostra in trecho.iter_mut() {
                *amostra = filtro.processar_amostra(*amostra);
            }
        }
    }
}

impl Processador for Notch {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.taxa = taxa_amostragem;
        self.fundamental.preparar(taxa_amostragem);
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        if self.fundamental.esta_suavizando() {
            for trecho in bloco.chunks_mut(SUBBLOCO_COEFICIENTES) {
                let fundamental = self.fundamental.avancar(trecho.len());
                self.atualizar_coeficientes(fundamental);
                self.filtrar(trecho);
            }
        } else {
            self.filtrar(bloco);
        }
        for filtro in &mut self.filtros {
            filtro.higienizar();
        }
        for amostra in bloco {
            if !amostra.is_finite() {
                *amostra = 0.0;
            }
        }
    }

    fn resetar(&mut self) {
        self.fundamental.encaixar();
        self.atualizar_coeficientes(self.fundamental.atual());
        for filtro in &mut self.filtros {
            filtro.resetar();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rms;
    use crate::testes::{processar_em_blocos, seno, BLOCO_PADRAO_AMOSTRAS};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    fn preparado(rede: RedeEletrica, harmonicos: Harmonicos) -> Notch {
        let mut notch = Notch::new(rede, harmonicos);
        notch.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        notch
    }

    /// Ganho em regime (2 s de seno, mede o último meio segundo).
    fn ganho_em_regime(notch: &mut Notch, frequencia: f32) -> f32 {
        notch.resetar();
        let entrada = seno(frequencia, 0.5, TAXA, 96_000);
        let saida = processar_em_blocos(notch, &entrada);
        20.0 * (rms(&saida[72_000..]) / rms(&entrada[72_000..])).log10()
    }

    crate::suite_basica_processador!(
        suite_notch,
        Notch::new(RedeEletrica::Hz60, Harmonicos::Atenuados)
    );

    #[test]
    fn atenua_60_hz_e_quase_nao_toca_em_100_hz() {
        for harmonicos in [Harmonicos::Desligados, Harmonicos::Atenuados] {
            let mut notch = preparado(RedeEletrica::Hz60, harmonicos);
            let zumbido = ganho_em_regime(&mut notch, 60.0);
            assert!(zumbido < -30.0, "{harmonicos:?} 60 Hz: {zumbido}");
            let voz = ganho_em_regime(&mut notch, 100.0);
            assert!(voz.abs() < 1.0, "{harmonicos:?} 100 Hz: {voz}");
        }
    }

    #[test]
    fn harmonicos_atenuam_120_e_180_hz() {
        let mut notch = preparado(RedeEletrica::Hz60, Harmonicos::Atenuados);
        assert!(ganho_em_regime(&mut notch, 120.0) < -30.0);
        assert!(ganho_em_regime(&mut notch, 180.0) < -30.0);
        let mut so_fundamental = preparado(RedeEletrica::Hz60, Harmonicos::Desligados);
        assert!(ganho_em_regime(&mut so_fundamental, 120.0) > -1.0);
    }

    #[test]
    fn rede_de_50_hz() {
        let mut notch = preparado(RedeEletrica::Hz50, Harmonicos::Desligados);
        assert!(ganho_em_regime(&mut notch, 50.0) < -30.0);
        assert!(
            notch.resposta_db(50.0) < -30.0,
            "{}",
            notch.resposta_db(50.0)
        );
        assert!(notch.resposta_db(1_000.0).abs() < 0.01);
    }

    #[test]
    fn trocar_a_rede_durante_o_audio_nao_estala() {
        let mut notch = preparado(RedeEletrica::Hz60, Harmonicos::Atenuados);
        let entrada = seno(440.0, 0.5, TAXA, 48_000);
        let maior_passo_entrada = entrada
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        let mut saida = entrada.clone();
        for (indice, bloco) in saida.chunks_mut(BLOCO_PADRAO_AMOSTRAS).enumerate() {
            let rede = if (indice / 5) % 2 == 0 {
                RedeEletrica::Hz50
            } else {
                RedeEletrica::Hz60
            };
            notch.definir_rede(rede);
            notch.processar(bloco);
        }
        let maior_passo_saida = saida
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            maior_passo_saida < maior_passo_entrada * 1.25,
            "{maior_passo_saida}"
        );
    }
}
