//! Espectro da saída para a interface.
//!
//! O áudio só empurra as amostras tratadas num ring lock-free (sem alocar; se o ring
//! encher, o resto do bloco é descartado). A thread de controle junta as últimas 2048
//! amostras, aplica a janela de Hann, faz a FFT real (`realfft`) e resume em 96 bandas
//! logarítmicas de 20 Hz a 20 kHz, com subida imediata e queda suave.

use std::f32::consts::PI;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::sync::Arc;

use dsp::TaxaAmostragem;
use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use rtrb::{Consumer, Producer, RingBuffer};

/// Pontos da FFT.
pub const TAMANHO_FFT: usize = 2_048;
/// Bandas enviadas à interface.
pub const QUANTIDADE_BANDAS_ESPECTRO: usize = 96;
/// Frequência da primeira borda.
pub const FREQUENCIA_INICIAL_HZ: f32 = 20.0;
/// Frequência da última borda.
pub const FREQUENCIA_FINAL_HZ: f32 = 20_000.0;
/// Piso exibido, em dB.
pub const PISO_ESPECTRO_DB: f32 = -100.0;
/// Capacidade do ring áudio → controle (≈ 170 ms a 48 kHz).
pub const CAPACIDADE_ESPECTRO_AMOSTRAS: usize = 8_192;
/// Queda máxima por análise (≈ 30 por segundo), em dB.
const QUEDA_DB_POR_ANALISE: f32 = 2.0;

/// Cria o ring de amostras da saída.
#[must_use]
pub fn criar_canal_espectro() -> (Producer<f32>, Consumer<f32>) {
    RingBuffer::new(CAPACIDADE_ESPECTRO_AMOSTRAS)
}

/// Lado do áudio: copia o bloco tratado para o ring (sem alocar, nunca bloqueia).
pub fn empurrar(produtor: &mut Producer<f32>, bloco: &[f32]) {
    for &amostra in bloco {
        if produtor.push(amostra).is_err() {
            return;
        }
    }
}

/// Lado de controle: FFT e bandas.
pub struct AnalisadorEspectro {
    fonte: Consumer<f32>,
    historico: Vec<f32>,
    escrita: usize,
    hann: Vec<f32>,
    plano: Arc<dyn RealToComplex<f32>>,
    entrada: Vec<f32>,
    saida: Vec<Complex<f32>>,
    rascunho: Vec<Complex<f32>>,
    faixas: Vec<(usize, usize)>,
    normalizacao: f32,
    bandas: Vec<f32>,
}

impl Debug for AnalisadorEspectro {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("AnalisadorEspectro")
            .field("bandas", &self.bandas.len())
            .finish_non_exhaustive()
    }
}

impl AnalisadorEspectro {
    /// Prepara a FFT para a taxa dada (aloca aqui, nunca no áudio).
    #[must_use]
    pub fn new(fonte: Consumer<f32>, taxa: TaxaAmostragem) -> Self {
        let plano = RealFftPlanner::<f32>::new().plan_fft_forward(TAMANHO_FFT);
        let hann: Vec<f32> = (0..TAMANHO_FFT)
            .map(|i| {
                let fase = 2.0 * PI * i as f32 / (TAMANHO_FFT - 1) as f32;
                0.5 - 0.5 * fase.cos()
            })
            .collect();
        let soma: f32 = hann.iter().sum();
        Self {
            fonte,
            historico: vec![0.0; TAMANHO_FFT],
            escrita: 0,
            entrada: plano.make_input_vec(),
            saida: plano.make_output_vec(),
            rascunho: plano.make_scratch_vec(),
            plano,
            faixas: faixas_das_bandas(taxa),
            normalizacao: 2.0 / soma,
            hann,
            bandas: vec![PISO_ESPECTRO_DB; QUANTIDADE_BANDAS_ESPECTRO],
        }
    }

    /// Passa a ler de outro ring (o motor foi recriado).
    pub fn trocar_fonte(&mut self, fonte: Consumer<f32>) {
        self.fonte = fonte;
        self.historico.fill(0.0);
    }

    /// Consome o que chegou, calcula a FFT e devolve as bandas em dB (piso −100).
    pub fn analisar(&mut self) -> &[f32] {
        while let Ok(amostra) = self.fonte.pop() {
            if let Some(posicao) = self.historico.get_mut(self.escrita) {
                *posicao = amostra;
            }
            self.escrita = (self.escrita + 1) % TAMANHO_FFT;
        }
        let (recente, antigo) = self.historico.split_at(self.escrita);
        for ((destino, amostra), janela) in self
            .entrada
            .iter_mut()
            .zip(antigo.iter().chain(recente))
            .zip(&self.hann)
        {
            *destino = amostra * janela;
        }
        if self
            .plano
            .process_with_scratch(&mut self.entrada, &mut self.saida, &mut self.rascunho)
            .is_err()
        {
            return &self.bandas;
        }
        for (banda, &(de, ate)) in self.bandas.iter_mut().zip(&self.faixas) {
            let pico = self
                .saida
                .get(de..=ate)
                .unwrap_or_default()
                .iter()
                .map(|valor| valor.norm())
                .fold(0.0_f32, f32::max);
            let novo = (20.0 * (pico * self.normalizacao).max(1e-6).log10()).max(PISO_ESPECTRO_DB);
            *banda = novo.max(*banda - QUEDA_DB_POR_ANALISE);
        }
        &self.bandas
    }
}

/// Faixa de bins de cada banda (pelo menos um bin: as bandas graves ficam com o mais próximo).
fn faixas_das_bandas(taxa: TaxaAmostragem) -> Vec<(usize, usize)> {
    let hz_por_bin = taxa.as_f32() / TAMANHO_FFT as f32;
    let ultimo_bin = TAMANHO_FFT / 2;
    let razao = FREQUENCIA_FINAL_HZ / FREQUENCIA_INICIAL_HZ;
    let borda =
        |i: usize| FREQUENCIA_INICIAL_HZ * razao.powf(i as f32 / QUANTIDADE_BANDAS_ESPECTRO as f32);
    (0..QUANTIDADE_BANDAS_ESPECTRO)
        .map(|i| {
            let de = para_bin((borda(i) / hz_por_bin).ceil());
            let ate = para_bin((borda(i + 1) / hz_por_bin).floor());
            if ate >= de {
                (de.min(ultimo_bin), ate.min(ultimo_bin))
            } else {
                let centro = para_bin(((borda(i) * borda(i + 1)).sqrt() / hz_por_bin).round());
                (centro.min(ultimo_bin), centro.min(ultimo_bin))
            }
        })
        .collect()
}

#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "índice de bin vindo de frequência positiva e limitada a 20 kHz"
)]
fn para_bin(posicao: f32) -> usize {
    posicao.max(0.0) as usize
}

/// Frequência central de cada banda (para desenhar o eixo).
#[must_use]
pub fn frequencias_das_bandas() -> Vec<f32> {
    let razao = FREQUENCIA_FINAL_HZ / FREQUENCIA_INICIAL_HZ;
    (0..QUANTIDADE_BANDAS_ESPECTRO)
        .map(|i| {
            FREQUENCIA_INICIAL_HZ * razao.powf((i as f32 + 0.5) / QUANTIDADE_BANDAS_ESPECTRO as f32)
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn um_seno_de_1_khz_aparece_na_banda_certa() {
        let (mut produtor, consumidor) = criar_canal_espectro();
        let mut analisador = AnalisadorEspectro::new(consumidor, TaxaAmostragem::HZ_48000);
        let seno: Vec<f32> = (0..4_096)
            .map(|i| 0.5 * (2.0 * PI * 1_000.0 * i as f32 / 48_000.0).sin())
            .collect();
        empurrar(&mut produtor, &seno);
        let bandas = analisador.analisar().to_vec();
        let (maior, nivel) =
            bandas.iter().enumerate().fold(
                (0, f32::MIN),
                |(i0, v0), (i, &v)| if v > v0 { (i, v) } else { (i0, v0) },
            );
        let centro = frequencias_das_bandas()[maior];
        assert!((900.0..1_100.0).contains(&centro), "pico em {centro} Hz");
        // Seno de amplitude 0,5 = −6 dBFS (a janela de Hann espalha um pouco).
        assert!((-9.0..-4.0).contains(&nivel), "nível {nivel} dB");
        assert!(
            bandas[5] < -60.0,
            "graves deveriam estar vazios: {}",
            bandas[5]
        );
    }

    #[test]
    fn ring_cheio_descarta_sem_travar() {
        let (mut produtor, _consumidor) = criar_canal_espectro();
        empurrar(
            &mut produtor,
            &vec![0.1; CAPACIDADE_ESPECTRO_AMOSTRAS + 500],
        );
        assert!(produtor.is_full());
    }
}
