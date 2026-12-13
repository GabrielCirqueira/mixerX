//! Noise gate: silencia o microfone entre as falas, sem clique e sem cortar o começo das palavras.

use crate::dinamica::detector::{DetectorNivel, FiltroDetector, ModoDeteccao};
use crate::processador::Processador;
use crate::sinal::coeficiente_suavizacao;
use crate::unidades::{Amostras, Decibeis, GanhoLinear, Milissegundos, TaxaAmostragem};

/// Faixa do limiar de abertura, em dBFS.
pub const LIMIAR_MINIMO_DB: f32 = -80.0;
/// Limite superior do limiar, em dBFS.
pub const LIMIAR_MAXIMO_DB: f32 = 0.0;
/// O gate fecha este tanto abaixo de onde abre (histerese).
pub const HISTERESE_DB: f32 = 6.0;
/// Atenuação mais forte; neste valor (ou abaixo) o gate fechado é silêncio total.
pub const ATENUACAO_SILENCIO_DB: f32 = -90.0;
/// Atenuação mais fraca (o gate só abaixa o volume).
pub const ATENUACAO_MINIMA_DB: f32 = -6.0;
/// Faixas de tempo, em ms.
pub const ATAQUE_FAIXA_MS: (f32, f32) = (0.1, 50.0);
/// Faixa do hold, em ms.
pub const HOLD_FAIXA_MS: (f32, f32) = (0.0, 500.0);
/// Faixa do release, em ms.
pub const RELEASE_FAIXA_MS: (f32, f32) = (5.0, 1_000.0);
/// Faixa do *lookahead*, em ms.
pub const LOOKAHEAD_FAIXA_MS: (f32, f32) = (0.0, 3.0);
/// Tempos do detector de nível (pico rápido, queda de 20 ms).
const DETECTOR_ATAQUE_MS: f32 = 0.1;
const DETECTOR_RELEASE_MS: f32 = 20.0;

/// Configuração do gate (valores fora da faixa saturam).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfiguracaoGate {
    /// Nível acima do qual o gate abre (dBFS).
    pub limiar: Decibeis,
    /// Ganho com o gate fechado (−90 = silêncio, −6 = só abaixa).
    pub atenuacao: Decibeis,
    /// Tempo para abrir.
    pub ataque: Milissegundos,
    /// Tempo que continua aberto depois que a voz cai.
    pub hold: Milissegundos,
    /// Tempo para fechar.
    pub release: Milissegundos,
    /// Antecipação: o áudio é atrasado para o gate abrir antes da palavra (latência declarada).
    pub lookahead: Milissegundos,
}

impl Default for ConfiguracaoGate {
    fn default() -> Self {
        Self {
            limiar: db(-45.0),
            atenuacao: db(-80.0),
            ataque: ms(2.0),
            hold: ms(80.0),
            release: ms(150.0),
            lookahead: ms(2.0),
        }
    }
}

/// Noise gate com detector de pico (sidechain passa-alta), histerese, hold e lookahead.
#[derive(Debug, Clone)]
pub struct Gate {
    configuracao: ConfiguracaoGate,
    taxa: TaxaAmostragem,
    detector: DetectorNivel,
    limiar_abrir: f32,
    limiar_fechar: f32,
    ganho_fechado: f32,
    coeficiente_ataque: f32,
    coeficiente_release: f32,
    hold_amostras: usize,
    hold_restante: usize,
    aberto: bool,
    ganho: f32,
    menor_ganho_bloco: f32,
    atraso: Vec<f32>,
    posicao: usize,
}

impl Gate {
    /// Cria o gate (chame `preparar` antes de processar).
    #[must_use]
    pub fn new(configuracao: ConfiguracaoGate) -> Self {
        let taxa = TaxaAmostragem::HZ_48000;
        let mut gate = Self {
            configuracao,
            taxa,
            detector: novo_detector(taxa),
            limiar_abrir: 0.0,
            limiar_fechar: 0.0,
            ganho_fechado: 0.0,
            coeficiente_ataque: 0.0,
            coeficiente_release: 0.0,
            hold_amostras: 0,
            hold_restante: 0,
            aberto: false,
            ganho: 0.0,
            menor_ganho_bloco: 1.0,
            atraso: Vec::new(),
            posicao: 0,
        };
        gate.definir(configuracao);
        gate
    }

    /// Aplica uma configuração nova (o *lookahead* só muda no próximo `preparar`).
    pub fn definir(&mut self, configuracao: ConfiguracaoGate) {
        let lookahead = self.configuracao.lookahead;
        self.configuracao = configuracao;
        self.configuracao.lookahead = lookahead;
        let limiar = configuracao
            .limiar
            .valor()
            .clamp(LIMIAR_MINIMO_DB, LIMIAR_MAXIMO_DB);
        self.limiar_abrir = linear(limiar);
        self.limiar_fechar = linear(limiar - HISTERESE_DB);
        let atenuacao = configuracao
            .atenuacao
            .valor()
            .clamp(ATENUACAO_SILENCIO_DB, ATENUACAO_MINIMA_DB);
        self.ganho_fechado = if atenuacao <= ATENUACAO_SILENCIO_DB {
            0.0
        } else {
            linear(atenuacao)
        };
        self.coeficiente_ataque = coeficiente(configuracao.ataque, ATAQUE_FAIXA_MS, self.taxa);
        self.coeficiente_release = coeficiente(configuracao.release, RELEASE_FAIXA_MS, self.taxa);
        self.hold_amostras = limitar(configuracao.hold, HOLD_FAIXA_MS)
            .to_amostras(self.taxa)
            .valor();
    }

    /// Configuração atual.
    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoGate {
        self.configuracao
    }

    /// Se o gate está aberto (há voz).
    #[must_use]
    pub fn aberto(&self) -> bool {
        self.aberto
    }

    /// Maior redução do último bloco, em dB (0 = aberto; negativo = atenuando).
    #[must_use]
    pub fn reducao_db(&self) -> f32 {
        GanhoLinear::try_from(self.menor_ganho_bloco)
            .map_or(0.0, |ganho| Decibeis::from_linear(ganho).valor())
    }

    #[inline]
    fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let entrada = if entrada.is_finite() { entrada } else { 0.0 };
        let nivel = self.detector.processar(entrada);
        if nivel >= self.limiar_abrir {
            self.aberto = true;
            self.hold_restante = self.hold_amostras;
        } else if self.aberto && nivel < self.limiar_fechar {
            if self.hold_restante > 0 {
                self.hold_restante -= 1;
            } else {
                self.aberto = false;
            }
        }
        let (alvo, coeficiente) = if self.aberto {
            (1.0, self.coeficiente_ataque)
        } else {
            (self.ganho_fechado, self.coeficiente_release)
        };
        self.ganho = alvo + (self.ganho - alvo) * coeficiente;
        self.menor_ganho_bloco = self.menor_ganho_bloco.min(self.ganho);

        let atrasada = if self.atraso.is_empty() {
            entrada
        } else {
            let saida = self.atraso[self.posicao];
            self.atraso[self.posicao] = entrada;
            self.posicao = (self.posicao + 1) % self.atraso.len();
            saida
        };
        atrasada * self.ganho
    }
}

impl Processador for Gate {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.taxa = taxa_amostragem;
        self.detector = novo_detector(taxa_amostragem);
        let lookahead = limitar(self.configuracao.lookahead, LOOKAHEAD_FAIXA_MS);
        self.atraso = vec![0.0; lookahead.to_amostras(taxa_amostragem).valor()];
        self.definir(self.configuracao);
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        self.menor_ganho_bloco = 1.0;
        for amostra in bloco.iter_mut() {
            *amostra = self.processar_amostra(*amostra);
        }
        self.detector.higienizar();
        if !self.ganho.is_finite() {
            self.ganho = self.ganho_fechado;
        }
    }

    fn resetar(&mut self) {
        self.detector.resetar();
        self.aberto = false;
        self.hold_restante = 0;
        self.ganho = self.ganho_fechado;
        self.menor_ganho_bloco = 1.0;
        self.atraso.fill(0.0);
        self.posicao = 0;
    }

    fn latencia(&self) -> Amostras {
        Amostras::new(self.atraso.len())
    }
}

fn novo_detector(taxa: TaxaAmostragem) -> DetectorNivel {
    DetectorNivel::new(
        ModoDeteccao::Pico,
        ms(DETECTOR_ATAQUE_MS),
        ms(DETECTOR_RELEASE_MS),
        FiltroDetector::PassaAlta,
        taxa,
    )
}

fn limitar(tempo: Milissegundos, (minimo, maximo): (f32, f32)) -> Milissegundos {
    ms(tempo.valor().clamp(minimo, maximo))
}

fn coeficiente(tempo: Milissegundos, faixa: (f32, f32), taxa: TaxaAmostragem) -> f32 {
    coeficiente_suavizacao(limitar(tempo, faixa), taxa)
}

fn linear(db_valor: f32) -> f32 {
    db(db_valor).to_linear().valor()
}

fn db(valor: f32) -> Decibeis {
    Decibeis::try_from(valor).unwrap_or(Decibeis::SILENCIO)
}

fn ms(valor: f32) -> Milissegundos {
    Milissegundos::try_from(valor).unwrap_or(Milissegundos::ZERO)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{SQRT_2, TAU};

    use super::*;
    use crate::rms;
    use crate::testes::{processar_em_blocos, ruido_branco, seno, BLOCO_PADRAO_AMOSTRAS};

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    fn preparado(configuracao: ConfiguracaoGate) -> Gate {
        let mut gate = Gate::new(configuracao);
        gate.preparar(TAXA, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
        gate
    }

    fn nivel_db(sinal: &[f32]) -> f32 {
        20.0 * rms(sinal).max(1e-12).log10()
    }

    crate::suite_basica_processador!(suite_gate, Gate::new(ConfiguracaoGate::default()));

    #[test]
    fn ruido_abaixo_do_limiar_sai_na_atenuacao_configurada() {
        let mut gate = preparado(ConfiguracaoGate {
            atenuacao: db(-40.0),
            ..ConfiguracaoGate::default()
        });
        let ruido = ruido_branco(5, 1.0, 48_000);
        let escala = linear(-60.0) / rms(&ruido);
        let entrada: Vec<f32> = ruido.iter().map(|amostra| amostra * escala).collect();
        let saida = processar_em_blocos(&mut gate, &entrada);
        let queda = nivel_db(&entrada[24_000..47_000]) - nivel_db(&saida[24_096..47_096]);
        assert!((queda - 40.0).abs() < 1.0, "{queda}");
        assert!(!gate.aberto());
        assert!((gate.reducao_db() + 40.0).abs() < 0.5);
    }

    #[test]
    fn com_atenuacao_maxima_o_fechado_e_silencio() {
        let mut gate = preparado(ConfiguracaoGate {
            atenuacao: db(-90.0),
            ..ConfiguracaoGate::default()
        });
        let entrada = ruido_branco(6, 0.001, 48_000);
        let saida = processar_em_blocos(&mut gate, &entrada);
        assert!(saida[24_000..].iter().all(|amostra| amostra.abs() < 1e-9));
    }

    #[test]
    fn voz_a_menos_20_passa_intacta_depois_do_ataque() {
        let mut gate = preparado(ConfiguracaoGate::default());
        let entrada = seno(300.0, linear(-20.0), TAXA, 24_000);
        let saida = processar_em_blocos(&mut gate, &entrada);
        let lookahead = gate.latencia().valor();
        for indice in 2_400..24_000 {
            assert!(
                (saida[indice] - entrada[indice - lookahead]).abs() < 1e-4,
                "amostra {indice}"
            );
        }
        assert!(gate.aberto());
    }

    #[test]
    fn lookahead_preserva_o_comeco_da_palavra() {
        let mut entrada = vec![0.0_f32; 9_600];
        entrada[4_800..].copy_from_slice(&seno(300.0, linear(-20.0), TAXA, 4_800));
        let comeco = |lookahead: f32| {
            let mut gate = preparado(ConfiguracaoGate {
                lookahead: ms(lookahead),
                ..ConfiguracaoGate::default()
            });
            let saida = processar_em_blocos(&mut gate, &entrada);
            let atraso = gate.latencia().valor();
            // Os primeiros 2 ms da palavra, já descontado o atraso.
            nivel_db(&saida[4_800 + atraso..4_896 + atraso])
        };
        let referencia = nivel_db(&entrada[4_800..4_896]);
        let com = comeco(2.0);
        let sem = comeco(0.0);
        assert!(com > sem + 3.0, "com {com:.1} dB × sem {sem:.1} dB");
        assert!(
            com > referencia - 3.0,
            "com {com:.1} dB × entrada {referencia:.1} dB"
        );
    }

    #[test]
    fn histerese_evita_abrir_e_fechar_em_rajada() {
        let mut gate = preparado(ConfiguracaoGate {
            hold: ms(0.0),
            ..ConfiguracaoGate::default()
        });
        // Nível oscilando ±2 dB em torno do limiar (−45 dB), 8 vezes por segundo.
        let portadora = seno(1_000.0, 1.0, TAXA, 96_000);
        let entrada: Vec<f32> = portadora
            .iter()
            .enumerate()
            .map(|(indice, amostra)| {
                let oscilacao = 2.0 * (TAU * 8.0 * indice as f32 / 48_000.0).sin();
                amostra * linear(-45.0 + oscilacao) * SQRT_2
            })
            .collect();
        let mut transicoes = 0;
        let mut anterior = gate.aberto();
        for bloco in entrada.chunks(48) {
            let mut copia = bloco.to_vec();
            gate.processar(&mut copia);
            if gate.aberto() != anterior {
                transicoes += 1;
                anterior = gate.aberto();
            }
        }
        assert!(transicoes <= 1, "{transicoes} transições");
    }

    #[test]
    fn abrir_e_fechar_nao_estala() {
        let mut gate = preparado(ConfiguracaoGate {
            hold: ms(0.0),
            ..ConfiguracaoGate::default()
        });
        // 1 kHz alternando entre −20 dB (abre) e −70 dB (fecha) a cada 200 ms.
        let portadora = seno(1_000.0, 1.0, TAXA, 96_000);
        let entrada: Vec<f32> = portadora
            .iter()
            .enumerate()
            .map(|(indice, amostra)| {
                let nivel = if (indice / 9_600) % 2 == 0 {
                    -70.0
                } else {
                    -20.0
                };
                amostra * linear(nivel)
            })
            .collect();
        let saida = processar_em_blocos(&mut gate, &entrada);
        let derivada = |sinal: &[f32]| {
            sinal
                .windows(2)
                .map(|par| (par[1] - par[0]).abs())
                .fold(0.0_f32, f32::max)
        };
        // A maior derivada da saída não passa da do seno mais alto da entrada (sem degraus).
        assert!(
            derivada(&saida) <= derivada(&entrada) * 1.05,
            "{} × {}",
            derivada(&saida),
            derivada(&entrada)
        );
    }

    #[test]
    fn hold_segura_o_gate_aberto_depois_da_fala() {
        let mut gate = preparado(ConfiguracaoGate::default());
        let mut entrada = seno(300.0, linear(-20.0), TAXA, 9_600);
        entrada.extend(vec![0.0; 14_400]);
        // O detector leva ~70 ms para cair abaixo do limiar de fechamento; o hold soma 80 ms.
        let _ = processar_em_blocos(&mut gate, &entrada[..9_600 + 4_800]);
        assert!(gate.aberto(), "100 ms depois do fim ainda está no hold");
        let _ = processar_em_blocos(&mut gate, &entrada[9_600 + 4_800..]);
        assert!(!gate.aberto(), "300 ms depois do fim já fechou");
    }
}
