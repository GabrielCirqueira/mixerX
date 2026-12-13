//! Infraestrutura de testes de processadores: geradores de sinal, medidas e suíte básica.
//!
//! Compilado apenas em testes ou com a feature `testes`; nada disto vai para produção.
//! Aqui é permitido alocar (`Vec`), porque o código roda fora da thread de áudio.

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;

use crate::processador::Processador;
use crate::sinal::{rms, sanear};
use crate::unidades::{Amostras, TaxaAmostragem};

/// Tamanho de bloco padrão dos testes: 10 ms a 48 kHz.
pub const BLOCO_PADRAO_AMOSTRAS: usize = 480;

/// Formantes (F1, F2, F3 em Hz) das vogais /a/, /i/, /e/, /u/, /o/.
const FORMANTES_VOGAIS: [[f64; 3]; 5] = [
    [730.0, 1_090.0, 2_440.0],
    [270.0, 2_290.0, 3_010.0],
    [530.0, 1_840.0, 2_480.0],
    [300.0, 870.0, 2_240.0],
    [570.0, 840.0, 2_410.0],
];
const LARGURAS_FORMANTES_HZ: [f64; 3] = [80.0, 90.0, 120.0];
/// F4 e F5 fixos (frequência, largura): sem eles o espectro soa artificial e a IA o atenua.
const FORMANTES_ALTOS: [(f64, f64); 2] = [(3_500.0, 200.0), (4_500.0, 250.0)];
const PESO_FORMANTES_ALTOS: f64 = 0.5;
/// Duração de uma sílaba: 330 ms (em milésimos de segundo, para dividir a taxa sem cast).
const DURACAO_SILABA_MS: usize = 330;

/// Ressonador de 2 polos usado na síntese de formantes.
#[derive(Clone, Copy)]
struct Ressonador {
    a1: f64,
    a2: f64,
    ganho: f64,
    y1: f64,
    y2: f64,
}

impl Ressonador {
    fn ajustar(&mut self, frequencia: f64, largura: f64, taxa: f64) {
        let raio = (-PI * largura / taxa).exp();
        self.a1 = 2.0 * raio * (TAU * frequencia / taxa).cos();
        self.a2 = -raio * raio;
        self.ganho = 1.0 - raio;
    }

    fn processar(&mut self, entrada: f64) -> f64 {
        let saida = self.ganho * entrada + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = saida;
        saida
    }
}

/// Voz sintética (síntese de formantes) para testes de supressão de ruído sem gravação.
///
/// Sílabas de 330 ms (vogais /a i e u o/ com ataque e corte suaves e ~80 ms de pausa),
/// pulso glótico entre ~80 e ~170 Hz (entonação), vibrato e 1 % de *jitter*, três
/// formantes por vogal e F4/F5 fixos. Determinística para a mesma semente. Amplitude
/// normalizada para RMS de 0,1 (−20 dBFS).
#[must_use]
pub fn voz_sintetica(semente: u32, taxa: TaxaAmostragem, n: usize) -> Vec<f32> {
    let jitter = ruido_branco(semente, 1.0, n);
    let sopro = ruido_branco(semente.wrapping_add(1), 1.0, n);
    let mut sintetizador = Sintetizador::new(taxa);
    let mut voz: Vec<f32> = (0..n)
        .map(|indice| sintetizador.amostra(indice, jitter[indice], sopro[indice]))
        .collect();
    let nivel = rms(&voz);
    if nivel > 0.0 {
        for amostra in &mut voz {
            *amostra *= 0.1 / nivel;
        }
    }
    voz
}

/// Estado da síntese de formantes (fonte glótica + ressonadores).
struct Sintetizador {
    taxa_hz: f64,
    amostras_silaba: usize,
    vogal: [Ressonador; 3],
    altos: [Ressonador; 2],
    fase: f64,
    glote_anterior: f64,
}

impl Sintetizador {
    fn new(taxa: TaxaAmostragem) -> Self {
        let taxa_hz = f64::from(taxa.valor());
        let zerado = Ressonador {
            a1: 0.0,
            a2: 0.0,
            ganho: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        Self {
            taxa_hz,
            amostras_silaba: taxa.valor() as usize * DURACAO_SILABA_MS / 1_000,
            vogal: [zerado; 3],
            altos: FORMANTES_ALTOS.map(|(frequencia, largura)| {
                let mut ressonador = zerado;
                ressonador.ajustar(frequencia, largura, taxa_hz);
                ressonador
            }),
            fase: 0.0,
            glote_anterior: 0.0,
        }
    }

    fn amostra(&mut self, indice: usize, jitter: f32, sopro: f32) -> f32 {
        let tempo = indice as f64 / self.taxa_hz;
        let posicao = (indice % self.amostras_silaba) as f64 / self.amostras_silaba as f64;
        let formantes = FORMANTES_VOGAIS[(indice / self.amostras_silaba) % FORMANTES_VOGAIS.len()];
        for ((ressonador, frequencia), largura) in self
            .vogal
            .iter_mut()
            .zip(formantes)
            .zip(LARGURAS_FORMANTES_HZ)
        {
            ressonador.ajustar(frequencia, largura, self.taxa_hz);
        }
        let envelope = if posicao < 0.75 {
            (posicao / 0.08).min(1.0) * ((0.75 - posicao) / 0.1).min(1.0)
        } else {
            0.0
        };
        let entonacao = 125.0
            + 45.0 * (TAU * 0.9 * tempo).sin()
            + 15.0 * (TAU * 0.7 * tempo).sin()
            + 3.0 * (TAU * 5.5 * tempo).sin();
        self.fase =
            (self.fase + entonacao * (1.0 + 0.01 * f64::from(jitter)) / self.taxa_hz).fract();
        let glote = if self.fase < 0.6 {
            0.5 * (1.0 - (PI * self.fase / 0.6).cos())
        } else {
            ((self.fase - 0.6) / 0.4 * FRAC_PI_2).cos()
        };
        let fonte = (glote - self.glote_anterior + 0.002 * f64::from(sopro)) * envelope;
        self.glote_anterior = glote;
        let vogal: f64 = self
            .vogal
            .iter_mut()
            .map(|ressonador| ressonador.processar(fonte))
            .sum();
        let brilho: f64 = self
            .altos
            .iter_mut()
            .map(|ressonador| ressonador.processar(fonte))
            .sum();
        (vogal + PESO_FORMANTES_ALTOS * brilho) as f32
    }
}

/// Gera um seno de `n` amostras com a frequência e a amplitude indicadas.
#[must_use]
pub fn seno(freq: f32, amplitude: f32, taxa: TaxaAmostragem, n: usize) -> Vec<f32> {
    let passo = TAU * f64::from(freq) / f64::from(taxa.as_f32());
    (0..n)
        .map(|i| (f64::from(amplitude) * (passo * i as f64).sin()) as f32)
        .collect()
}

/// Gera ruído branco determinístico: a mesma semente produz sempre a mesma sequência.
#[must_use]
pub fn ruido_branco(semente: u32, amplitude: f32, n: usize) -> Vec<f32> {
    let mut estado = if semente == 0 { 0x9E37_79B9 } else { semente };
    (0..n)
        .map(|_| {
            estado ^= estado << 13;
            estado ^= estado >> 17;
            estado ^= estado << 5;
            let unitario = (f64::from(estado) / f64::from(u32::MAX)) * 2.0 - 1.0;
            (unitario as f32) * amplitude
        })
        .collect()
}

/// Gera `n` amostras de silêncio absoluto.
#[must_use]
pub fn silencio(n: usize) -> Vec<f32> {
    vec![0.0; n]
}

/// Gera um impulso unitário na primeira amostra, seguido de silêncio.
#[must_use]
pub fn impulso(n: usize) -> Vec<f32> {
    let mut sinal = vec![0.0; n];
    if let Some(primeira) = sinal.first_mut() {
        *primeira = 1.0;
    }
    sinal
}

/// Gera um degrau: a primeira amostra é `0.0` e todas as demais valem `1.0`.
#[must_use]
pub fn degrau(n: usize) -> Vec<f32> {
    (0..n).map(|i| if i == 0 { 0.0 } else { 1.0 }).collect()
}

/// Gera uma varredura senoidal com frequência crescendo de forma logarítmica.
#[must_use]
pub fn varredura(f_inicial: f32, f_final: f32, taxa: TaxaAmostragem, n: usize) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    let duracao = n as f64 / f64::from(taxa.as_f32());
    let razao = f64::from(f_final) / f64::from(f_inicial);
    let constante = duracao / razao.ln();
    (0..n)
        .map(|i| {
            let t = i as f64 / f64::from(taxa.as_f32());
            let fase = TAU * f64::from(f_inicial) * constante * ((t / constante).exp() - 1.0);
            fase.sin() as f32
        })
        .collect()
}

/// Bloco com valores perigosos para qualquer efeito: `NaN`, infinitos, extremos e subnormais.
#[must_use]
pub fn bloco_hostil() -> Vec<f32> {
    let especiais = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        1.0e30,
        -1.0e30,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE / 2.0,
        -f32::MIN_POSITIVE / 2.0,
        0.0,
    ];
    (0..BLOCO_PADRAO_AMOSTRAS)
        .map(|i| especiais[i % especiais.len()])
        .collect()
}

/// Processa o sinal inteiro em blocos de [`BLOCO_PADRAO_AMOSTRAS`], devolvendo a saída.
pub fn processar_em_blocos<P: Processador>(processador: &mut P, entrada: &[f32]) -> Vec<f32> {
    let mut saida = entrada.to_vec();
    for bloco in saida.chunks_mut(BLOCO_PADRAO_AMOSTRAS) {
        processador.processar(bloco);
    }
    saida
}

/// Converte um fator linear de potência de amplitude em decibéis.
fn razao_em_decibeis(saida: f32, entrada: f32) -> f32 {
    20.0 * (saida / entrada).log10()
}

/// Mede o ganho em dB de um processador já preparado para uma frequência específica.
///
/// Passa 0,5 s de um seno de amplitude 0,5 e compara o RMS de saída com o de entrada,
/// descartando o primeiro quarto do sinal para ignorar o transiente do efeito.
pub fn ganho_em_frequencia<P: Processador>(
    processador: &mut P,
    freq: f32,
    taxa: TaxaAmostragem,
) -> f32 {
    let n = (taxa.valor() / 2) as usize;
    let entrada = seno(freq, 0.5, taxa, n);
    let saida = processar_em_blocos(processador, &entrada);
    let inicio = n / 4;
    razao_em_decibeis(rms(&saida[inicio..]), rms(&entrada[inicio..]))
}

/// Erro de leitura ou escrita de arquivos `.wav` nos testes.
pub type ErroWav = hound::Error;

/// Lê um `.wav` mono (16 ou 32 bits) normalizando as amostras para `[-1.0, 1.0]`.
///
/// # Erros
///
/// Retorna [`ErroWav`] se o arquivo não existir ou não for um WAV válido.
pub fn ler_wav(caminho: impl AsRef<Path>) -> Result<Vec<f32>, ErroWav> {
    let mut leitor = hound::WavReader::open(caminho)?;
    let especificacao = leitor.spec();
    match especificacao.sample_format {
        hound::SampleFormat::Float => leitor.samples::<f32>().collect(),
        hound::SampleFormat::Int => {
            let escala = (1_u64 << (especificacao.bits_per_sample - 1)) as f32;
            leitor
                .samples::<i32>()
                .map(|amostra| amostra.map(|valor| valor as f32 / escala))
                .collect()
        }
    }
}

/// Escreve um `.wav` mono de 32 bits em ponto flutuante.
///
/// # Erros
///
/// Retorna [`ErroWav`] se não for possível criar ou gravar o arquivo.
pub fn escrever_wav(
    caminho: impl AsRef<Path>,
    amostras: &[f32],
    taxa: TaxaAmostragem,
) -> Result<(), ErroWav> {
    let especificacao = hound::WavSpec {
        channels: 1,
        sample_rate: taxa.valor(),
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut escritor = hound::WavWriter::create(caminho, especificacao)?;
    for &amostra in amostras {
        escritor.write_sample(amostra)?;
    }
    escritor.finalize()
}

/// Processador de ganho unitário usado só para validar a infraestrutura de testes.
///
/// Devolve o sinal inalterado, mas sanea valores não finitos, como todo efeito real deve.
#[derive(Debug, Default, Clone, Copy)]
pub struct GanhoUnitario;

impl Processador for GanhoUnitario {
    fn preparar(&mut self, _taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {}

    fn processar(&mut self, bloco: &mut [f32]) {
        sanear(bloco);
    }

    fn resetar(&mut self) {}
}

/// Gera a suíte básica de testes para qualquer [`Processador`].
///
/// Verifica saída finita com [`bloco_hostil`] e que `resetar()` restaura o estado inicial.
/// O teste de não alocação fica em `tests/nao_aloca.rs`, pois exige alocador global próprio.
///
/// ```text
/// suite_basica_processador!(ganho_unitario, GanhoUnitario);
/// ```
#[macro_export]
macro_rules! suite_basica_processador {
    ($nome:ident, $construtor:expr) => {
        mod $nome {
            #[allow(
                unused_imports,
                reason = "permite ao construtor usar os tipos do módulo chamador"
            )]
            use super::*;
            use $crate::testes;
            use $crate::{Amostras, Processador, TaxaAmostragem};

            fn preparado() -> impl Processador {
                let mut processador = $construtor;
                processador.preparar(
                    TaxaAmostragem::HZ_48000,
                    Amostras::new(testes::BLOCO_PADRAO_AMOSTRAS),
                );
                processador
            }

            #[test]
            fn saida_finita_com_bloco_hostil() {
                let mut processador = preparado();
                let mut bloco = testes::bloco_hostil();
                processador.processar(&mut bloco);
                assert!($crate::e_finito(&bloco));
            }

            #[test]
            fn resetar_restaura_o_estado_inicial() {
                let referencia = testes::ruido_branco(7, 0.5, testes::BLOCO_PADRAO_AMOSTRAS * 4);
                let esperado = testes::processar_em_blocos(&mut preparado(), &referencia);

                let mut processador = preparado();
                let _ = testes::processar_em_blocos(
                    &mut processador,
                    &testes::ruido_branco(99, 1.0, testes::BLOCO_PADRAO_AMOSTRAS * 8),
                );
                processador.resetar();
                let obtido = testes::processar_em_blocos(&mut processador, &referencia);

                assert_eq!(esperado, obtido);
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use std::f32::consts::SQRT_2;
    use std::{env, fs};

    use super::*;
    use crate::sinal::pico;

    #[test]
    fn mesma_semente_gera_o_mesmo_ruido() {
        assert_eq!(ruido_branco(42, 0.8, 256), ruido_branco(42, 0.8, 256));
        assert_ne!(ruido_branco(42, 0.8, 256), ruido_branco(43, 0.8, 256));
    }

    #[test]
    fn ruido_respeita_a_amplitude() {
        assert!(ruido_branco(1, 0.3, 4096)
            .iter()
            .all(|amostra| amostra.abs() <= 0.3));
    }

    #[test]
    fn geradores_basicos_tem_o_formato_esperado() {
        assert_eq!(silencio(4), vec![0.0; 4]);
        assert_eq!(impulso(3), vec![1.0, 0.0, 0.0]);
        assert_eq!(degrau(3), vec![0.0, 1.0, 1.0]);
        assert_eq!(impulso(0).len(), 0);
    }

    #[test]
    fn seno_tem_pico_e_rms_corretos() {
        let sinal = seno(1000.0, 0.5, TaxaAmostragem::HZ_48000, 48_000);
        assert!((pico(&sinal) - 0.5).abs() < 1e-3);
        assert!((rms(&sinal) - 0.5 / SQRT_2).abs() < 1e-3);
    }

    #[test]
    fn varredura_e_finita_e_limitada() {
        let sinal = varredura(20.0, 300.0, TaxaAmostragem::HZ_48000, 48_000);
        assert_eq!(sinal.len(), 48_000);
        assert!(sinal.iter().all(|amostra| amostra.abs() <= 1.0));
    }

    #[test]
    fn bloco_hostil_contem_nan_e_infinito() {
        let bloco = bloco_hostil();
        assert!(bloco.iter().any(|amostra| amostra.is_nan()));
        assert!(bloco.iter().any(|amostra| amostra.is_infinite()));
        assert_eq!(bloco.len(), BLOCO_PADRAO_AMOSTRAS);
    }

    #[test]
    fn ganho_unitario_mede_zero_db_em_qualquer_frequencia() {
        for freq in [100.0, 1000.0, 8000.0] {
            let ganho = ganho_em_frequencia(&mut GanhoUnitario, freq, TaxaAmostragem::HZ_48000);
            assert!(ganho.abs() < 0.01, "{freq} Hz: {ganho} dB");
        }
    }

    #[test]
    fn wav_faz_ida_e_volta() {
        let caminho = env::temp_dir().join("mixerx_ida_e_volta.wav");
        let original = seno(440.0, 0.5, TaxaAmostragem::HZ_48000, 480);
        escrever_wav(&caminho, &original, TaxaAmostragem::HZ_48000).unwrap();
        let lido = ler_wav(&caminho).unwrap();
        fs::remove_file(&caminho).unwrap();
        assert_eq!(original, lido);
    }

    suite_basica_processador!(ganho_unitario, GanhoUnitario);
}
