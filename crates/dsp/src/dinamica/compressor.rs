use crate::dinamica::curva::{reducao, Razao};
use crate::dinamica::detector::{DetectorNivel, Envelope, FiltroDetector, ModoDeteccao};
use crate::processador::Processador;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Milissegundos, TaxaAmostragem};

pub const LIMIAR_FAIXA_DB: (f32, f32) = (-60.0, 0.0);
pub const JOELHO_FAIXA_DB: (f32, f32) = (0.0, 12.0);
pub const ATAQUE_FAIXA_MS: (f32, f32) = (0.1, 100.0);
pub const RELEASE_FAIXA_MS: (f32, f32) = (10.0, 1_000.0);
pub const COMPENSACAO_FAIXA_DB: (f32, f32) = (0.0, 24.0);
pub const JANELA_RMS_MS: f32 = 10.0;
pub const QUEDA_PICO_MS: f32 = 10.0;
const PISO_DB: f32 = -120.0;
const TETO_NIVEL_DB: f32 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compensacao {
    Manual,
    Automatica,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfiguracaoCompressor {
    pub limiar: Decibeis,
    pub razao: Razao,
    pub joelho: Decibeis,
    pub ataque: Milissegundos,
    pub release: Milissegundos,
    pub ganho_compensacao: Decibeis,
    pub compensacao: Compensacao,
    pub deteccao: ModoDeteccao,
}

impl Default for ConfiguracaoCompressor {
    fn default() -> Self {
        Self {
            limiar: Decibeis::try_from(-24.0).unwrap_or(Decibeis::ZERO),
            razao: Razao::saturada(3.0),
            joelho: Decibeis::try_from(6.0).unwrap_or(Decibeis::ZERO),
            ataque: Milissegundos::try_from(5.0).unwrap_or(Milissegundos::ZERO),
            release: Milissegundos::try_from(120.0).unwrap_or(Milissegundos::ZERO),
            ganho_compensacao: Decibeis::ZERO,
            compensacao: Compensacao::Automatica,
            deteccao: ModoDeteccao::Rms,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Curva {
    limiar: f32,
    razao: Razao,
    joelho: f32,
}

#[derive(Debug, Clone)]
pub struct Compressor {
    configuracao: ConfiguracaoCompressor,
    taxa: TaxaAmostragem,
    curva: Curva,
    detector: DetectorNivel,
    reducao: Envelope,
    compensacao: ParametroSuavizado,
    maior_reducao_bloco: f32,
}

impl Compressor {
    #[must_use]
    pub fn new(configuracao: ConfiguracaoCompressor) -> Self {
        let taxa = TaxaAmostragem::HZ_48000;
        let mut compressor = Self {
            configuracao,
            taxa,
            curva: Curva {
                limiar: 0.0,
                razao: Razao::UNITARIA,
                joelho: 0.0,
            },
            detector: novo_detector(configuracao.deteccao, taxa),
            reducao: Envelope::new(Milissegundos::ZERO, Milissegundos::ZERO, taxa),
            compensacao: ParametroSuavizado::new(
                0.0,
                ms(TEMPO_SUAVIZACAO_PADRAO_MS),
                Rampa::Linear,
            ),
            maior_reducao_bloco: 0.0,
        };
        compressor.definir(configuracao);
        compressor.compensacao.encaixar();
        compressor
    }

    pub fn definir(&mut self, configuracao: ConfiguracaoCompressor) {
        if configuracao.deteccao != self.configuracao.deteccao {
            self.detector = novo_detector(configuracao.deteccao, self.taxa);
        }
        self.configuracao = configuracao;
        self.curva = Curva {
            limiar: limitar(configuracao.limiar.valor(), LIMIAR_FAIXA_DB),
            razao: configuracao.razao,
            joelho: limitar(configuracao.joelho.valor(), JOELHO_FAIXA_DB),
        };
        self.reducao.definir_tempos(
            ms(limitar(configuracao.ataque.valor(), ATAQUE_FAIXA_MS)),
            ms(limitar(configuracao.release.valor(), RELEASE_FAIXA_MS)),
            self.taxa,
        );
        self.compensacao.definir_alvo(self.compensacao_db());
    }

    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoCompressor {
        self.configuracao
    }

    #[must_use]
    pub fn compensacao_db(&self) -> f32 {
        match self.configuracao.compensacao {
            Compensacao::Manual => limitar(
                self.configuracao.ganho_compensacao.valor(),
                COMPENSACAO_FAIXA_DB,
            ),
            Compensacao::Automatica => limitar(
                -0.5 * reducao(0.0, self.curva.limiar, self.curva.razao, self.curva.joelho),
                COMPENSACAO_FAIXA_DB,
            ),
        }
    }

    #[must_use]
    pub fn reducao_db(&self) -> f32 {
        -self.maior_reducao_bloco
    }

    #[inline]
    fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let entrada = if entrada.is_finite() { entrada } else { 0.0 };
        let nivel = self.detector.processar(entrada);
        let nivel_db = if nivel > 0.0 {
            (20.0 * nivel.log10()).clamp(PISO_DB, TETO_NIVEL_DB)
        } else {
            PISO_DB
        };
        let alvo = -reducao(
            nivel_db,
            self.curva.limiar,
            self.curva.razao,
            self.curva.joelho,
        );
        let reducao_db = self.reducao.processar(alvo);
        self.maior_reducao_bloco = self.maior_reducao_bloco.max(reducao_db);
        let ganho_db = self.compensacao.proximo() - reducao_db;
        let saida = entrada * 10.0_f32.powf(ganho_db / 20.0);
        if saida.is_finite() {
            saida
        } else {
            0.0
        }
    }
}

impl Processador for Compressor {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.taxa = taxa_amostragem;
        self.detector = novo_detector(self.configuracao.deteccao, taxa_amostragem);
        self.compensacao.preparar(taxa_amostragem);
        self.definir(self.configuracao);
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        self.maior_reducao_bloco = 0.0;
        for amostra in bloco.iter_mut() {
            *amostra = self.processar_amostra(*amostra);
        }
        self.detector.higienizar();
        if !self.reducao.valor().is_finite() {
            self.reducao.definir_valor(0.0);
        }
    }

    fn resetar(&mut self) {
        self.detector.resetar();
        self.reducao.definir_valor(0.0);
        self.compensacao.definir_alvo(self.compensacao_db());
        self.compensacao.encaixar();
        self.maior_reducao_bloco = 0.0;
    }

    fn latencia(&self) -> Amostras {
        Amostras::new(0)
    }
}

fn novo_detector(modo: ModoDeteccao, taxa: TaxaAmostragem) -> DetectorNivel {
    let (subida, queda) = match modo {
        ModoDeteccao::Pico => (Milissegundos::ZERO, ms(QUEDA_PICO_MS)),
        ModoDeteccao::Rms => (ms(JANELA_RMS_MS), ms(JANELA_RMS_MS)),
    };
    DetectorNivel::new(modo, subida, queda, FiltroDetector::Desligado, taxa)
}

fn limitar(valor: f32, (minimo, maximo): (f32, f32)) -> f32 {
    valor.clamp(minimo, maximo)
}

fn ms(valor: f32) -> Milissegundos {
    Milissegundos::try_from(valor).unwrap_or(Milissegundos::ZERO)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::SQRT_2;

    use super::*;
    use crate::testes::{processar_em_blocos, seno, BLOCO_PADRAO_AMOSTRAS};
    use crate::{pico, rms};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    crate::suite_basica_processador!(
        suite_compressor,
        Compressor::new(ConfiguracaoCompressor::default())
    );

    fn classico(deteccao: ModoDeteccao, ataque: f32, release: f32) -> Compressor {
        let mut compressor = Compressor::new(ConfiguracaoCompressor {
            limiar: Decibeis::try_from(-20.0).unwrap(),
            razao: Razao::try_from(4.0).unwrap(),
            joelho: Decibeis::ZERO,
            ataque: ms(ataque),
            release: ms(release),
            ganho_compensacao: Decibeis::ZERO,
            compensacao: Compensacao::Manual,
            deteccao,
        });
        compressor.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        compressor
    }

    fn db(valor: f32) -> f32 {
        20.0 * valor.max(1e-12).log10()
    }

    fn linear(valor_db: f32) -> f32 {
        10.0_f32.powf(valor_db / 20.0)
    }

    fn quadrada(amplitude: f32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|indice| {
                if (indice / 24) % 2 == 0 {
                    amplitude
                } else {
                    -amplitude
                }
            })
            .collect()
    }

    #[test]
    fn curva_estatica_por_pico_menos_8_sai_a_menos_17() {
        let mut compressor = classico(ModoDeteccao::Pico, 5.0, 100.0);
        let entrada = seno(1_000.0, linear(-8.0), TAXA, 48_000);
        let saida = processar_em_blocos(&mut compressor, &entrada);
        let nivel = db(pico(&saida[24_000..]));
        assert!((nivel + 17.0).abs() < 0.3, "{nivel}");
    }

    #[test]
    fn curva_estatica_por_rms_menos_8_sai_a_menos_17() {
        let mut compressor = classico(ModoDeteccao::Rms, 5.0, 100.0);
        let amplitude = linear(-8.0) * SQRT_2;
        let entrada = seno(1_000.0, amplitude, TAXA, 48_000);
        let saida = processar_em_blocos(&mut compressor, &entrada);
        let nivel = db(rms(&saida[24_000..]));
        assert!((nivel + 17.0).abs() < 0.3, "{nivel}");
    }

    #[test]
    fn abaixo_do_limiar_o_ganho_e_unitario() {
        for deteccao in [ModoDeteccao::Pico, ModoDeteccao::Rms] {
            let mut compressor = classico(deteccao, 5.0, 100.0);
            let entrada = seno(1_000.0, linear(-30.0), TAXA, 24_000);
            let saida = processar_em_blocos(&mut compressor, &entrada);
            let diferenca = db(pico(&saida[12_000..])) - db(pico(&entrada[12_000..]));
            assert!(diferenca.abs() < 0.1, "{deteccao:?}: {diferenca}");
        }
    }

    fn tempo_ate_63(reducoes: &[f32], de: f32, para: f32) -> usize {
        let meta = de + 0.632 * (para - de);
        reducoes
            .iter()
            .position(|&valor| {
                if para < de {
                    valor <= meta
                } else {
                    valor >= meta
                }
            })
            .unwrap()
    }

    #[test]
    fn ataque_e_release_medidos_batem_com_o_configurado() {
        let (ataque_ms, release_ms) = (10.0, 200.0);
        let mut compressor = classico(ModoDeteccao::Pico, ataque_ms, release_ms);
        let mut sinal = quadrada(linear(-40.0), 4_800);
        sinal.extend(quadrada(linear(-8.0), 48_000));
        sinal.extend(quadrada(linear(-40.0), 96_000));
        let reducoes: Vec<f32> = sinal
            .iter()
            .map(|&amostra| {
                let mut bloco = [amostra];
                compressor.processar(&mut bloco);
                compressor.reducao_db()
            })
            .collect();
        let ataque = tempo_ate_63(&reducoes[4_800..], 0.0, -9.0) as f32 / 48.0;
        let release = tempo_ate_63(&reducoes[52_800..], -9.0, 0.0) as f32 / 48.0;
        assert!(
            (ataque - ataque_ms).abs() <= ataque_ms * 0.2,
            "ataque {ataque} ms"
        );
        assert!(
            (release - release_ms).abs() <= release_ms * 0.2,
            "release {release} ms"
        );
    }

    #[test]
    fn compensacao_automatica_e_metade_da_reducao_em_0_dbfs() {
        let compressor = Compressor::new(ConfiguracaoCompressor {
            limiar: Decibeis::try_from(-20.0).unwrap(),
            razao: Razao::try_from(4.0).unwrap(),
            joelho: Decibeis::ZERO,
            compensacao: Compensacao::Automatica,
            ..ConfiguracaoCompressor::default()
        });
        assert!((compressor.compensacao_db() - 7.5).abs() < 1e-4);
    }

    #[test]
    fn mudar_a_compensacao_nao_estala() {
        let mut compressor = classico(ModoDeteccao::Rms, 5.0, 100.0);
        let entrada = seno(200.0, linear(-30.0), TAXA, 9_600);
        let mut saida = entrada.clone();
        compressor.processar(&mut saida[..4_800]);
        compressor.definir(ConfiguracaoCompressor {
            ganho_compensacao: Decibeis::try_from(12.0).unwrap(),
            ..compressor.configuracao()
        });
        compressor.processar(&mut saida[4_800..]);
        let derivada = |sinal: &[f32]| {
            sinal
                .windows(2)
                .map(|par| (par[1] - par[0]).abs())
                .fold(0.0_f32, f32::max)
        };
        assert!(derivada(&saida) <= derivada(&entrada) * linear(12.0) * 1.05);
    }
}
