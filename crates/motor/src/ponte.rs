//! Ponte entre o callback do microfone e o callback da saída (VB-Cable).
//!
//! Os dois dispositivos têm relógios próprios, então os callbacks não acontecem no
//! mesmo ritmo. A ponte os liga por um ring buffer lock-free (`rtrb`) de amostras mono
//! a 48 kHz:
//!
//! ```text
//! mic (taxa do mic) ─▶ LadoEntrada: [anti-aliasing] → reamostra → acumula blocos de 480 → processa → ring
//! ring ─▶ LadoSaida: espera o pré-enchimento → reamostra com correção de deriva → saída
//! ```
//!
//! O lado de saída mede, a cada callback, a **folga** do ring: quantas amostras
//! sobrariam depois de atender o pedido do driver. A cada janela de callbacks, um
//! controle PI compara a **menor** folga da janela com a margem de segurança e ajusta
//! a razão do reamostrador em partes por milhão. Controlar o mínimo (e não a média)
//! mantém a menor latência segura qualquer que seja o padrão de rajadas da entrada
//! (o mic a 44,1 kHz entrega blocos de 480 em ritmo irregular). O termo integral
//! zera o erro de regime causado pela deriva constante entre os relógios.
//!
//! Faltou amostra: silêncio, contador de underrun e novo pré-enchimento. Ring cheio:
//! o bloco é descartado e conta como overrun. Nada aqui aloca depois de criado.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use atomic_float::AtomicF32;
use dsp::{Amostras, Biquad, Coeficientes, Milissegundos, TaxaAmostragem};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::acumulador::Acumulador;
use crate::reamostragem::Reamostrador;

/// Taxa interna fixa do motor (o DeepFilterNet exige 48 kHz).
pub const TAXA_INTERNA: TaxaAmostragem = TaxaAmostragem::HZ_48000;
/// Tamanho do bloco entregue aos efeitos: 10 ms a 48 kHz.
pub const TAMANHO_BLOCO_AMOSTRAS: usize = 480;
/// Folga mínima padrão que o controle de deriva mantém: um bloco inteiro + 2,5 ms.
///
/// Os relógios do mic e da saída escorregam um em relação ao outro; a cada período de
/// batimento a ordem dos callbacks se inverte e o nível visto pela saída cai de repente
/// um bloco inteiro. A margem precisa cobrir esse salto (480) mais o atraso do escalonador.
pub const MARGEM_SEGURANCA_PADRAO_AMOSTRAS: usize = TAMANHO_BLOCO_AMOSTRAS + 120;
/// Pré-enchimento padrão do ring antes de tocar: um pedido típico (10 ms) + a margem.
pub const PRE_ENCHIMENTO_PADRAO_AMOSTRAS: usize =
    TAMANHO_BLOCO_AMOSTRAS + MARGEM_SEGURANCA_PADRAO_AMOSTRAS;
/// Capacidade padrão do ring: 8 blocos (80 ms).
pub const CAPACIDADE_PADRAO_AMOSTRAS: usize = 8 * TAMANHO_BLOCO_AMOSTRAS;

/// Rascunho da reamostragem de entrada; pedaços maiores são tratados em várias passadas.
const RASCUNHO_ENTRADA_AMOSTRAS: usize = 1_024;
/// Callbacks de saída por janela de controle (≈ 0,5 s com callbacks de 10 ms).
const CALLBACKS_POR_JANELA: u32 = 50;
/// Ganho proporcional do controle de deriva, em ppm por amostra de erro de folga.
const GANHO_PROPORCIONAL_PPM_POR_AMOSTRA: f64 = 2.0;
/// Ganho integral, em ppm por amostra de erro acumulado a cada janela.
const GANHO_INTEGRAL_PPM_POR_AMOSTRA: f64 = 0.05;
/// Correção máxima: 0,1 % de variação de razão, inaudível (≈ 1,7 cent).
const CORRECAO_MAXIMA_PPM: f64 = 1_000.0;
/// Coeficiente da média móvel exponencial do nível exibido (≈ 1 s com callbacks de 10 ms).
const COEFICIENTE_MEDIA_NIVEL: f64 = 0.01;
/// Corte do filtro anti-aliasing usado quando o microfone roda acima de 48 kHz.
const CORTE_ANTI_ALIASING_HZ: f32 = 20_000.0;
/// Q dos dois estágios de um Butterworth de 4ª ordem.
const Q_BUTTERWORTH_4: [f32; 2] = [0.541_196_1, 1.306_563];

/// Parâmetros da ponte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigPonte {
    /// Taxa do microfone.
    pub taxa_entrada: TaxaAmostragem,
    /// Taxa da saída.
    pub taxa_saida: TaxaAmostragem,
    /// Nível do ring (amostras a 48 kHz) a partir do qual a saída começa a tocar.
    pub pre_enchimento: Amostras,
    /// Menor folga (amostras a 48 kHz) que o controle de deriva tenta manter.
    pub margem_seguranca: Amostras,
    /// Capacidade do ring, em amostras a 48 kHz.
    pub capacidade: Amostras,
}

impl ConfigPonte {
    /// Configuração com pré-enchimento, margem e capacidade padrão.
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

/// Contadores e medidas da ponte, escritos pelo áudio e lidos pela thread de controle.
///
/// Todos os acessos usam `Ordering::Relaxed`: cada valor é independente e não
/// sincroniza nenhum outro dado.
#[derive(Debug, Default)]
pub struct EstatisticasPonte {
    underruns: AtomicU64,
    overruns: AtomicU64,
    nivel_medio_amostras: AtomicF32,
    correcao_ppm: AtomicF32,
    buffer_entrada_amostras: AtomicF32,
    buffer_saida_amostras: AtomicF32,
}

/// Cópia das estatísticas em um instante.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetratoPonte {
    /// Vezes em que a saída ficou sem amostra e tocou silêncio.
    pub underruns: u64,
    /// Blocos descartados porque o ring estava cheio.
    pub overruns: u64,
    /// Nível médio do ring, em amostras a 48 kHz.
    pub nivel_medio_amostras: f32,
    /// Correção atual da razão de saída, em ppm.
    pub correcao_ppm: f32,
    /// Latência estimada: buffer do driver de entrada + nível médio do ring + buffer do driver de saída.
    ///
    /// Não inclui o atraso interno do hardware nem, quando o driver entrega pedaços
    /// que não são múltiplos de 480, a espera parcial no acumulador (até 10 ms).
    pub latencia_estimada: Milissegundos,
}

impl EstatisticasPonte {
    /// Lê todas as medidas de uma vez.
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

/// Cria os dois lados da ponte e as estatísticas compartilhadas (aloca tudo aqui).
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

/// Quantas amostras a 48 kHz correspondem a uma amostra na `taxa`.
fn razao(taxa: TaxaAmostragem) -> f64 {
    f64::from(TAXA_INTERNA.valor()) / f64::from(taxa.valor())
}

/// Lado do microfone: roda dentro do callback de entrada.
#[derive(Debug)]
pub struct LadoEntrada {
    para_taxa_interna: f64,
    reamostrador: Option<Reamostrador>,
    /// Passa-baixa antes de reduzir a taxa (mic a 96 kHz, por exemplo): sem ele o que
    /// passa de 24 kHz dobraria para dentro da faixa audível como chiado.
    anti_aliasing: Option<[Biquad; 2]>,
    rascunho: Vec<f32>,
    acumulador: Acumulador,
    produtor: Producer<f32>,
    estatisticas: Arc<EstatisticasPonte>,
}

impl LadoEntrada {
    /// Recebe amostras mono na taxa do microfone, processa cada bloco de 480 e envia ao ring.
    ///
    /// `processar` recebe cada bloco completo a 48 kHz e o altera no lugar.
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

/// Envia um bloco inteiro ao ring, ou o descarta (overrun) se não couber.
fn enviar(produtor: &mut Producer<f32>, estatisticas: &EstatisticasPonte, bloco: &[f32]) {
    let Ok(pedaco) = produtor.write_chunk_uninit(bloco.len()) else {
        estatisticas.overruns.fetch_add(1, Ordering::Relaxed);
        return;
    };
    pedaco.fill_from_iter(bloco.iter().copied());
}

/// Se a saída está esperando margem no ring ou tocando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstadoSaida {
    PreEnchendo,
    Tocando,
}

/// Controle PI da deriva, atualizado uma vez por janela de callbacks.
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
    /// Registra a folga de um callback; devolve a nova correção quando a janela fecha.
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

    /// Recomeça a janela (a correção aprendida é mantida).
    fn reiniciar_janela(&mut self) {
        self.folga_minima = f64::INFINITY;
        self.callbacks = 0;
    }
}

/// Lado da saída: roda dentro do callback de reprodução.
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
    /// Preenche o buffer mono da saída (na taxa da saída) com o áudio do ring.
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
