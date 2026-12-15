use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use atomic_float::AtomicF32;
use dsp::{Amostras, Biquad, Coeficientes, Milissegundos, TaxaAmostragem};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::acumulador::Acumulador;
use crate::reamostragem::Reamostrador;

pub const TAXA_INTERNA: TaxaAmostragem = TaxaAmostragem::HZ_48000;
pub const TAMANHO_BLOCO_AMOSTRAS: usize = 480;
pub const MARGEM_SEGURANCA_PADRAO_AMOSTRAS: usize = TAMANHO_BLOCO_AMOSTRAS + 120;
pub const PRE_ENCHIMENTO_PADRAO_AMOSTRAS: usize =
    TAMANHO_BLOCO_AMOSTRAS + MARGEM_SEGURANCA_PADRAO_AMOSTRAS;
pub const CAPACIDADE_PADRAO_AMOSTRAS: usize = 8 * TAMANHO_BLOCO_AMOSTRAS;

const RASCUNHO_ENTRADA_AMOSTRAS: usize = 1_024;
const CALLBACKS_POR_JANELA: u32 = 50;
const GANHO_PROPORCIONAL_PPM_POR_AMOSTRA: f64 = 2.0;
const GANHO_INTEGRAL_PPM_POR_AMOSTRA: f64 = 0.05;
const CORRECAO_MAXIMA_PPM: f64 = 1_000.0;
const COEFICIENTE_MEDIA_NIVEL: f64 = 0.01;
const CORTE_ANTI_ALIASING_HZ: f32 = 20_000.0;
const Q_BUTTERWORTH_4: [f32; 2] = [0.541_196_1, 1.306_563];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigPonte {
    pub taxa_entrada: TaxaAmostragem,
    pub taxa_saida: TaxaAmostragem,
    pub pre_enchimento: Amostras,
    pub margem_seguranca: Amostras,
    pub capacidade: Amostras,
}

impl ConfigPonte {
    #[must_use]
    pub const fn new(taxa_entrada: TaxaAmostragem, taxa_saida: TaxaAmostragem) -> Self {
        Self {
            taxa_entrada,
            taxa_saida,
            pre_enchimento: Amostras::new(PRE_ENCHIMENTO_PADRAO_AMOSTRAS),
            margem_seguranca: Amostras::new(MARGEM_SEGURANCA_PADRAO_AMOSTRAS),
            capacidade: Amostras::new(CAPACIDADE_PADRAO_AMOSTRAS),
        }
    }
}

#[derive(Debug, Default)]
pub struct EstatisticasPonte {
    underruns: AtomicU64,
    overruns: AtomicU64,
    nivel_medio_amostras: AtomicF32,
    correcao_ppm: AtomicF32,
    buffer_entrada_amostras: AtomicF32,
    buffer_saida_amostras: AtomicF32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetratoPonte {
    pub underruns: u64,
    pub overruns: u64,
    pub nivel_medio_amostras: f32,
    pub correcao_ppm: f32,
    pub latencia_estimada: Milissegundos,
}

impl EstatisticasPonte {
    #[must_use]
    pub fn retrato(&self) -> RetratoPonte {
        let nivel = self.nivel_medio_amostras.load(Ordering::Relaxed);
        let entrada = self.buffer_entrada_amostras.load(Ordering::Relaxed);
        let saida = self.buffer_saida_amostras.load(Ordering::Relaxed);
        let total_amostras = entrada + nivel + saida;
        let latencia_ms = total_amostras * 1_000.0 / TAXA_INTERNA.as_f32();
        RetratoPonte {
            underruns: self.underruns.load(Ordering::Relaxed),
            overruns: self.overruns.load(Ordering::Relaxed),
            nivel_medio_amostras: nivel,
            correcao_ppm: self.correcao_ppm.load(Ordering::Relaxed),
            latencia_estimada: Milissegundos::try_from(latencia_ms).unwrap_or(Milissegundos::ZERO),
        }
    }
}

#[must_use]
pub fn criar_ponte(config: ConfigPonte) -> (LadoEntrada, LadoSaida, Arc<EstatisticasPonte>) {
    let capacidade = config.capacidade.valor().max(TAMANHO_BLOCO_AMOSTRAS);
    let (produtor, consumidor) = RingBuffer::new(capacidade);
    let estatisticas = Arc::new(EstatisticasPonte::default());
    let reamostrador_entrada = (config.taxa_entrada != TAXA_INTERNA)
        .then(|| Reamostrador::new(config.taxa_entrada, TAXA_INTERNA));
    let anti_aliasing = (config.taxa_entrada > TAXA_INTERNA).then(|| {
        Q_BUTTERWORTH_4.map(|q| {
            Biquad::new(Coeficientes::passa_baixa(
                CORTE_ANTI_ALIASING_HZ,
                q,
                config.taxa_entrada,
            ))
        })
    });
    let entrada = LadoEntrada {
        para_taxa_interna: razao(config.taxa_entrada),
        reamostrador: reamostrador_entrada,
        anti_aliasing,
        rascunho: vec![0.0; RASCUNHO_ENTRADA_AMOSTRAS],
        acumulador: Acumulador::new(Amostras::new(TAMANHO_BLOCO_AMOSTRAS)),
        produtor,
        estatisticas: Arc::clone(&estatisticas),
    };
    let saida = LadoSaida {
        consumidor,
        reamostrador: Reamostrador::new(TAXA_INTERNA, config.taxa_saida),
        para_taxa_interna: razao(config.taxa_saida),
        estado: EstadoSaida::PreEnchendo,
        pre_enchimento: config
            .pre_enchimento
            .valor()
            .min(capacidade - TAMANHO_BLOCO_AMOSTRAS) as f64,
        margem: config.margem_seguranca.valor() as f64,
        controle: ControleDeriva::default(),
        nivel_medio: 0.0,
        estatisticas: Arc::clone(&estatisticas),
    };
    (entrada, saida, estatisticas)
}

fn razao(taxa: TaxaAmostragem) -> f64 {
    f64::from(TAXA_INTERNA.valor()) / f64::from(taxa.valor())
}

#[derive(Debug)]
pub struct LadoEntrada {
    para_taxa_interna: f64,
    reamostrador: Option<Reamostrador>,
    anti_aliasing: Option<[Biquad; 2]>,
    rascunho: Vec<f32>,
    acumulador: Acumulador,
    produtor: Producer<f32>,
    estatisticas: Arc<EstatisticasPonte>,
}

impl LadoEntrada {
    pub fn receber(&mut self, amostras: &[f32], mut processar: impl FnMut(&mut [f32])) {
        let buffer = amostras.len() as f64 * self.para_taxa_interna;
        self.estatisticas
            .buffer_entrada_amostras
            .store(buffer as f32, Ordering::Relaxed);
        let Some(reamostrador) = self.reamostrador.as_mut() else {
            self.acumulador.empurrar(amostras, |bloco| {
                processar(bloco);
                enviar(&mut self.produtor, &self.estatisticas, bloco);
            });
            return;
        };
        let mut filtro = self.anti_aliasing.as_mut();
        let mut fonte = amostras.iter().map(|&amostra| match filtro.as_mut() {
            Some([primeiro, segundo]) => {
                segundo.processar_amostra(primeiro.processar_amostra(amostra))
            }
            None => amostra,
        });
        let mut puxar = || fonte.next();
        loop {
            let mut produzidas = 0;
            for destino in &mut self.rascunho {
                let Some(amostra) = reamostrador.proximo(&mut puxar) else {
                    break;
                };
                *destino = amostra;
                produzidas += 1;
            }
            let Some(prontas) = self.rascunho.get(..produzidas) else {
                return;
            };
            self.acumulador.empurrar(prontas, |bloco| {
                processar(bloco);
                enviar(&mut self.produtor, &self.estatisticas, bloco);
            });
            if produzidas < self.rascunho.len() {
                return;
            }
        }
    }
}

fn enviar(produtor: &mut Producer<f32>, estatisticas: &EstatisticasPonte, bloco: &[f32]) {
    let Ok(pedaco) = produtor.write_chunk_uninit(bloco.len()) else {
        estatisticas.overruns.fetch_add(1, Ordering::Relaxed);
        return;
    };
    pedaco.fill_from_iter(bloco.iter().copied());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstadoSaida {
    PreEnchendo,
    Tocando,
}

#[derive(Debug, Clone, Copy)]
struct ControleDeriva {
    folga_minima: f64,
    callbacks: u32,
    integral_ppm: f64,
    correcao_ppm: f64,
}

impl Default for ControleDeriva {
    fn default() -> Self {
        Self {
            folga_minima: f64::INFINITY,
            callbacks: 0,
            integral_ppm: 0.0,
            correcao_ppm: 0.0,
        }
    }
}

impl ControleDeriva {
    fn observar(&mut self, folga: f64, margem: f64) -> Option<f64> {
        self.folga_minima = self.folga_minima.min(folga);
        self.callbacks += 1;
        if self.callbacks < CALLBACKS_POR_JANELA {
            return None;
        }
        let erro = self.folga_minima - margem;
        self.integral_ppm = (self.integral_ppm + GANHO_INTEGRAL_PPM_POR_AMOSTRA * erro)
            .clamp(-CORRECAO_MAXIMA_PPM, CORRECAO_MAXIMA_PPM);
        self.correcao_ppm = (GANHO_PROPORCIONAL_PPM_POR_AMOSTRA * erro + self.integral_ppm)
            .clamp(-CORRECAO_MAXIMA_PPM, CORRECAO_MAXIMA_PPM);
        self.folga_minima = f64::INFINITY;
        self.callbacks = 0;
        Some(self.correcao_ppm)
    }

    fn reiniciar_janela(&mut self) {
        self.folga_minima = f64::INFINITY;
        self.callbacks = 0;
    }
}

#[derive(Debug)]
pub struct LadoSaida {
    consumidor: Consumer<f32>,
    reamostrador: Reamostrador,
    para_taxa_interna: f64,
    estado: EstadoSaida,
    pre_enchimento: f64,
    margem: f64,
    controle: ControleDeriva,
    nivel_medio: f64,
    estatisticas: Arc<EstatisticasPonte>,
}

impl LadoSaida {
    pub fn preencher(&mut self, saida: &mut [f32]) {
        let pedido = saida.len() as f64 * self.para_taxa_interna;
        self.estatisticas
            .buffer_saida_amostras
            .store(pedido as f32, Ordering::Relaxed);
        let nivel = self.consumidor.slots() as f64;
        if self.estado == EstadoSaida::PreEnchendo {
            if nivel < self.pre_enchimento {
                saida.fill(0.0);
                return;
            }
            self.estado = EstadoSaida::Tocando;
            self.nivel_medio = nivel;
            self.controle.reiniciar_janela();
        }
        self.nivel_medio += COEFICIENTE_MEDIA_NIVEL * (nivel - self.nivel_medio);
        if let Some(correcao_ppm) = self.controle.observar(nivel - pedido, self.margem) {
            self.reamostrador.ajustar_ppm(correcao_ppm);
        }
        self.tocar(saida);
        self.publicar();
    }

    fn tocar(&mut self, saida: &mut [f32]) {
        let consumidor = &mut self.consumidor;
        let mut puxar = || consumidor.pop().ok();
        let mut escritas = 0;
        while let Some(destino) = saida.get_mut(escritas) {
            let Some(amostra) = self.reamostrador.proximo(&mut puxar) else {
                break;
            };
            *destino = amostra;
            escritas += 1;
        }
        let Some(faltantes) = saida.get_mut(escritas..) else {
            return;
        };
        if faltantes.is_empty() {
            return;
        }
        faltantes.fill(0.0);
        self.estatisticas.underruns.fetch_add(1, Ordering::Relaxed);
        self.estado = EstadoSaida::PreEnchendo;
    }

    fn publicar(&self) {
        self.estatisticas
            .nivel_medio_amostras
            .store(self.nivel_medio as f32, Ordering::Relaxed);
        self.estatisticas
            .correcao_ppm
            .store(self.controle.correcao_ppm as f32, Ordering::Relaxed);
    }
}
