//! Equalizador paramétrico de 6 bandas em série.

use crate::eq::banda::{Banda, ConfigBanda, EstadoBanda, FatorQ, TipoBanda};
use crate::processador::Processador;
use crate::unidades::{Amostras, Decibeis, Hertz, TaxaAmostragem};

/// Número fixo de bandas (pré-alocadas).
pub const QUANTIDADE_BANDAS: usize = 6;

/// Bandas padrão pensadas para voz, todas em 0 dB (som inalterado até o usuário mexer):
/// graves 100 Hz, "embolado" 400 Hz, presença 3 kHz, sibilância 5 kHz, passa-baixa 18 kHz
/// (inativo) e brilho 10 kHz.
#[must_use]
pub fn bandas_padrao() -> [ConfigBanda; QUANTIDADE_BANDAS] {
    [
        banda(
            TipoBanda::PrateleiraGraves,
            100.0,
            FatorQ::BUTTERWORTH.valor(),
            EstadoBanda::Ativa,
        ),
        banda(TipoBanda::Sino, 400.0, 1.0, EstadoBanda::Ativa),
        banda(TipoBanda::Sino, 3_000.0, 1.0, EstadoBanda::Ativa),
        banda(TipoBanda::Sino, 5_000.0, 2.0, EstadoBanda::Ativa),
        banda(
            TipoBanda::PassaBaixa,
            18_000.0,
            FatorQ::BUTTERWORTH.valor(),
            EstadoBanda::Inativa,
        ),
        banda(
            TipoBanda::PrateleiraAgudos,
            10_000.0,
            FatorQ::BUTTERWORTH.valor(),
            EstadoBanda::Ativa,
        ),
    ]
}

fn banda(tipo: TipoBanda, frequencia: f32, q: f32, estado: EstadoBanda) -> ConfigBanda {
    ConfigBanda {
        estado,
        tipo,
        frequencia: Hertz::try_from(frequencia).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR),
        ganho: Decibeis::ZERO,
        q: FatorQ::saturado(q),
    }
}

/// Seis bandas biquad em série, cada uma suavizada.
#[derive(Debug, Clone)]
pub struct Equalizador {
    bandas: [Banda; QUANTIDADE_BANDAS],
}

impl Equalizador {
    /// Cria o equalizador com as bandas dadas.
    #[must_use]
    pub fn new(bandas: [ConfigBanda; QUANTIDADE_BANDAS]) -> Self {
        Self {
            bandas: bandas.map(Banda::new),
        }
    }

    /// Muda uma banda (em rampa); índice fora de `0..6` é ignorado.
    pub fn definir_banda(&mut self, indice: usize, configuracao: ConfigBanda) {
        if let Some(banda) = self.bandas.get_mut(indice) {
            if banda.configuracao() != configuracao {
                banda.definir(configuracao);
            }
        }
    }

    /// Configuração pedida de cada banda.
    #[must_use]
    pub fn bandas(&self) -> [ConfigBanda; QUANTIDADE_BANDAS] {
        let mut bandas = bandas_padrao();
        for (destino, banda) in bandas.iter_mut().zip(&self.bandas) {
            *destino = banda.configuracao();
        }
        bandas
    }
}

impl Processador for Equalizador {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        for banda in &mut self.bandas {
            banda.preparar(taxa_amostragem);
        }
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        for banda in &mut self.bandas {
            banda.processar(bloco);
            banda.higienizar();
        }
        for amostra in bloco {
            if !amostra.is_finite() {
                *amostra = 0.0;
            }
        }
    }

    fn resetar(&mut self) {
        for banda in &mut self.bandas {
            banda.resetar();
        }
    }

    fn latencia(&self) -> Amostras {
        Amostras::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eq::resposta::resposta_em_frequencia;
    use crate::pico;
    use crate::testes::{processar_em_blocos, seno, BLOCO_PADRAO_AMOSTRAS};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    crate::suite_basica_processador!(suite_equalizador, Equalizador::new(bandas_padrao()));

    fn preparado(bandas: [ConfigBanda; QUANTIDADE_BANDAS]) -> Equalizador {
        let mut equalizador = Equalizador::new(bandas);
        equalizador.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        equalizador
    }

    fn com(tipo: TipoBanda, frequencia: f32, ganho: f32, q: f32) -> ConfigBanda {
        ConfigBanda {
            estado: EstadoBanda::Ativa,
            tipo,
            frequencia: Hertz::try_from(frequencia).unwrap(),
            ganho: Decibeis::try_from(ganho).unwrap(),
            q: FatorQ::try_from(q).unwrap(),
        }
    }

    /// Ganho medido com seno, em dB (regime, depois do transitório).
    fn medir(equalizador: &mut Equalizador, frequencia: f32) -> f32 {
        equalizador.resetar();
        let entrada = seno(frequencia, 0.1, TAXA, 24_000);
        let saida = processar_em_blocos(equalizador, &entrada);
        20.0 * (pico(&saida[12_000..]) / 0.1).log10()
    }

    #[test]
    fn bandas_padrao_nao_mudam_o_som() {
        let mut equalizador = preparado(bandas_padrao());
        let entrada = seno(1_234.0, 0.3, TAXA, 9_600);
        let saida = processar_em_blocos(&mut equalizador, &entrada);
        for (a, b) in entrada.iter().zip(&saida) {
            assert!((a - b).abs() < 1e-4);
        }
    }

    #[test]
    fn sino_de_1_khz_com_mais_6_mede_mais_6() {
        let mut bandas = bandas_padrao();
        bandas[2] = com(TipoBanda::Sino, 1_000.0, 6.0, 1.0);
        let mut equalizador = preparado(bandas);
        let medido = medir(&mut equalizador, 1_000.0);
        assert!((medido - 6.0).abs() < 0.2, "{medido}");
    }

    #[test]
    fn curva_calculada_bate_com_a_medida_em_10_frequencias() {
        let bandas = [
            com(TipoBanda::PassaAlta, 60.0, 0.0, 0.707),
            com(TipoBanda::PrateleiraGraves, 150.0, 4.0, 0.707),
            com(TipoBanda::Sino, 400.0, -5.0, 1.5),
            com(TipoBanda::Sino, 3_000.0, 3.0, 1.0),
            com(TipoBanda::Notch, 7_000.0, 0.0, 4.0),
            com(TipoBanda::PrateleiraAgudos, 10_000.0, 2.0, 0.707),
        ];
        let mut equalizador = preparado(bandas);
        let frequencias = [
            80.0, 150.0, 300.0, 400.0, 1_000.0, 2_000.0, 3_000.0, 5_000.0, 9_000.0, 15_000.0,
        ];
        let calculada = resposta_em_frequencia(&bandas, &frequencias, TAXA);
        for (frequencia, esperado) in frequencias.iter().zip(calculada) {
            let medido = medir(&mut equalizador, *frequencia);
            assert!(
                (medido - esperado.valor()).abs() < 0.5,
                "{frequencia} Hz: medido {medido:.2} × calculado {:.2}",
                esperado.valor()
            );
        }
    }

    fn maior_passo(sinal: &[f32]) -> f32 {
        sinal
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max)
    }

    #[test]
    fn mudar_a_frequencia_durante_a_reproducao_nao_estala() {
        let mut bandas = bandas_padrao();
        bandas[2] = com(TipoBanda::Sino, 300.0, 12.0, 1.0);
        let mut equalizador = preparado(bandas);
        let mut sinal = seno(1_000.0, 0.1, TAXA, 48_000);
        for (indice, trecho) in sinal.chunks_mut(BLOCO_PADRAO_AMOSTRAS).enumerate() {
            if indice % 10 == 5 {
                let frequencia = if indice % 20 == 5 { 1_000.0 } else { 300.0 };
                equalizador.definir_banda(2, com(TipoBanda::Sino, frequencia, 12.0, 1.0));
            }
            equalizador.processar(trecho);
        }
        // Teto: o seno com os +12 dB do sino inteiros (fator 3,98), mais 10 % de folga.
        let limite = maior_passo(&seno(1_000.0, 0.1 * 3.98, TAXA, 480)) * 1.1;
        let maior = maior_passo(&sinal);
        assert!(maior <= limite, "{maior} > {limite}");
    }

    #[test]
    fn ligar_desligar_e_trocar_o_tipo_nao_estala() {
        let mut equalizador = preparado(bandas_padrao());
        let mut sinal = seno(200.0, 0.2, TAXA, 96_000);
        let configuracoes = [
            com(TipoBanda::PrateleiraGraves, 300.0, 12.0, 0.707),
            ConfigBanda {
                estado: EstadoBanda::Inativa,
                ..com(TipoBanda::PrateleiraGraves, 300.0, 12.0, 0.707)
            },
            com(TipoBanda::PassaAlta, 1_000.0, 0.0, 0.707),
            com(TipoBanda::Sino, 200.0, -12.0, 2.0),
        ];
        for (indice, trecho) in sinal.chunks_mut(BLOCO_PADRAO_AMOSTRAS).enumerate() {
            if indice % 20 == 0 {
                equalizador.definir_banda(0, configuracoes[(indice / 20) % configuracoes.len()]);
            }
            equalizador.processar(trecho);
        }
        let limite = maior_passo(&seno(200.0, 0.2 * 3.98, TAXA, 480)) * 1.1;
        let maior = maior_passo(&sinal);
        assert!(maior <= limite, "{maior} > {limite}");
        assert!(sinal.iter().all(|amostra| amostra.is_finite()));
    }
}
