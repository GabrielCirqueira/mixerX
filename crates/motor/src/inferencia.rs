//! Thread dedicada de inferência da supressão de ruído (DeepFilterNet3).
//!
//! A inferência aloca a cada quadro, então não pode rodar no callback. O áudio entrega
//! quadros de 480 amostras numerados por uma fila `rtrb` e acorda a thread com
//! `Thread::unpark` (sem lock nem alocação); a thread processa e devolve por outra fila.
//! O áudio usa o resultado do quadro anterior (um quadro de atraso extra, declarado na
//! latência). Se o resultado não chegou a tempo, o áudio sai sem processar naquele quadro,
//! alinhado no tempo, e o atraso é contado na telemetria.
//!
//! Cada cadeia nova recebe uma conexão própria ([`ServicoInferencia::conectar`]); a thread
//! passa a atender sempre a conexão mais recente.

use std::fmt::{Debug, Formatter, Result as ResultadoFmt};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle, Thread};
use std::time::{Duration, Instant};

use atomic_float::AtomicF32;
use dsp::{Amostras, ErroDsp, ModeloRuido, QUADRO_MODELO_AMOSTRAS};
use rtrb::{Consumer, Producer, RingBuffer};
use thread_priority::{set_current_thread_priority, ThreadPriority};

use crate::erro::ErroMotor;
use crate::parametros::ParametrosRuido;

/// Quadros que cabem em cada fila (160 ms): folga para picos de CPU.
pub const CAPACIDADE_QUADROS_IA: usize = 16;
/// A thread acorda sozinha neste intervalo, mesmo sem aviso do áudio.
const ESPERA_MAXIMA: Duration = Duration::from_millis(5);
/// Peso da média móvel do tempo de inferência.
const PESO_MEDIA: f32 = 0.05;
const MILISSEGUNDOS_POR_QUADRO: f32 = 10.0;

/// Um quadro de 10 ms numerado (cópia simples: viaja pela fila sem alocar).
#[derive(Clone, Copy)]
pub(crate) struct Quadro {
    pub(crate) sequencia: u64,
    pub(crate) amostras: [f32; QUADRO_MODELO_AMOSTRAS],
}

impl Debug for Quadro {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        formatador
            .debug_struct("Quadro")
            .field("sequencia", &self.sequencia)
            .finish_non_exhaustive()
    }
}

/// Contadores da inferência (atômicos `Relaxed`: são só medidas).
#[derive(Debug, Default)]
pub struct EstatisticasIa {
    quadros_processados: AtomicU64,
    pub(crate) quadros_atrasados: AtomicU64,
    pub(crate) quadros_perdidos: AtomicU64,
    falhas: AtomicU64,
    tempo_medio_ms: AtomicF32,
    tempo_maximo_ms: AtomicF32,
    prioridade_alta: AtomicBool,
}

/// Cópia dos contadores da IA num instante.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RetratoIa {
    /// Quadros inferidos desde o início.
    pub quadros_processados: u64,
    /// Quadros cujo resultado não chegou a tempo (saíram sem processar).
    pub quadros_atrasados: u64,
    /// Quadros descartados por fila cheia.
    pub quadros_perdidos: u64,
    /// Quadros em que o modelo devolveu erro.
    pub falhas: u64,
    /// Tempo médio de inferência por quadro, em ms.
    pub tempo_medio_ms: f32,
    /// Maior tempo de inferência visto, em ms.
    pub tempo_maximo_ms: f32,
    /// Tempo médio ÷ 10 ms (1,0 = no limite do tempo real).
    pub carga: f32,
    /// Se o sistema aceitou a prioridade alta para a thread.
    pub prioridade_alta: bool,
}

impl EstatisticasIa {
    /// Lê todos os contadores.
    #[must_use]
    pub fn retrato(&self) -> RetratoIa {
        let tempo_medio_ms = self.tempo_medio_ms.load(Ordering::Relaxed);
        RetratoIa {
            quadros_processados: self.quadros_processados.load(Ordering::Relaxed),
            quadros_atrasados: self.quadros_atrasados.load(Ordering::Relaxed),
            quadros_perdidos: self.quadros_perdidos.load(Ordering::Relaxed),
            falhas: self.falhas.load(Ordering::Relaxed),
            tempo_medio_ms,
            tempo_maximo_ms: self.tempo_maximo_ms.load(Ordering::Relaxed),
            carga: tempo_medio_ms / MILISSEGUNDOS_POR_QUADRO,
            prioridade_alta: self.prioridade_alta.load(Ordering::Relaxed),
        }
    }

    fn registrar_tempo(&self, tempo_ms: f32) {
        let media = self.tempo_medio_ms.load(Ordering::Relaxed);
        let nova = if media <= 0.0 {
            tempo_ms
        } else {
            media + (tempo_ms - media) * PESO_MEDIA
        };
        self.tempo_medio_ms.store(nova, Ordering::Relaxed);
        if tempo_ms > self.tempo_maximo_ms.load(Ordering::Relaxed) {
            self.tempo_maximo_ms.store(tempo_ms, Ordering::Relaxed);
        }
    }
}

/// Pontas que ficam com a cadeia (thread de áudio).
#[derive(Debug)]
pub(crate) struct ConexaoIa {
    pub(crate) para_ia: Producer<Quadro>,
    pub(crate) da_ia: Consumer<Quadro>,
    pub(crate) thread: Thread,
    pub(crate) estatisticas: Arc<EstatisticasIa>,
    pub(crate) latencia_modelo: Amostras,
}

/// Pontas que ficam com a thread de inferência.
#[derive(Debug)]
struct LadoIa {
    entrada: Consumer<Quadro>,
    saida: Producer<Quadro>,
}

/// Dono da thread de inferência. Ao ser solto, encerra e aguarda a thread.
#[derive(Debug)]
pub struct ServicoInferencia {
    novas_conexoes: Sender<LadoIa>,
    encerrar: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    estatisticas: Arc<EstatisticasIa>,
    latencia_modelo: Amostras,
}

impl ServicoInferencia {
    /// Carrega o modelo numa thread nova (de prioridade alta, quando o sistema permite).
    ///
    /// # Erros
    ///
    /// [`ErroMotor::SupressaoRuidoIndisponivel`] se o modelo não carregar ou a thread não subir.
    pub fn iniciar(parametros: Arc<ParametrosRuido>) -> Result<Self, ErroMotor> {
        let (enviar_conexao, receber_conexao) = channel();
        let (avisar_carga, esperar_carga) = sync_channel(1);
        let encerrar = Arc::new(AtomicBool::new(false));
        let estatisticas = Arc::new(EstatisticasIa::default());
        let contexto = Contexto {
            conexoes: receber_conexao,
            encerrar: Arc::clone(&encerrar),
            estatisticas: Arc::clone(&estatisticas),
            parametros,
        };
        let thread = thread::Builder::new()
            .name(String::from("mixerx-ia"))
            .spawn(move || {
                let prioridade = set_current_thread_priority(ThreadPriority::Max).is_ok();
                contexto
                    .estatisticas
                    .prioridade_alta
                    .store(prioridade, Ordering::Relaxed);
                let modelo = ModeloRuido::carregar(
                    contexto.parametros.forca().ler(),
                    contexto.parametros.pos_filtro().ler(),
                );
                match modelo {
                    Ok(modelo) => {
                        let _ = avisar_carga.send(Ok(modelo.latencia()));
                        executar(modelo, &contexto);
                    }
                    Err(erro) => {
                        let _ = avisar_carga.send(Err(erro));
                    }
                }
            })
            .map_err(|erro| ErroMotor::SupressaoRuidoIndisponivel {
                detalhe: erro.to_string(),
            })?;
        let latencia_modelo = esperar_carga
            .recv()
            .map_err(|erro| ErroMotor::SupressaoRuidoIndisponivel {
                detalhe: erro.to_string(),
            })?
            .map_err(|erro: ErroDsp| ErroMotor::SupressaoRuidoIndisponivel {
                detalhe: erro.to_string(),
            })?;
        Ok(Self {
            novas_conexoes: enviar_conexao,
            encerrar,
            thread: Some(thread),
            estatisticas,
            latencia_modelo,
        })
    }

    /// Cria filas novas para uma cadeia e passa a thread a atendê-las (aloca: só no controle).
    pub(crate) fn conectar(&self) -> Option<ConexaoIa> {
        let thread = self.thread.as_ref()?.thread().clone();
        let (para_ia, entrada) = RingBuffer::new(CAPACIDADE_QUADROS_IA);
        let (saida, da_ia) = RingBuffer::new(CAPACIDADE_QUADROS_IA);
        self.novas_conexoes.send(LadoIa { entrada, saida }).ok()?;
        thread.unpark();
        Some(ConexaoIa {
            para_ia,
            da_ia,
            thread,
            estatisticas: Arc::clone(&self.estatisticas),
            latencia_modelo: self.latencia_modelo,
        })
    }

    /// Atraso do modelo (sem o quadro extra da thread).
    #[must_use]
    pub fn latencia_modelo(&self) -> Amostras {
        self.latencia_modelo
    }

    /// Contadores da inferência.
    #[must_use]
    pub fn estatisticas(&self) -> &Arc<EstatisticasIa> {
        &self.estatisticas
    }
}

impl Drop for ServicoInferencia {
    fn drop(&mut self) {
        self.encerrar.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

/// O que a thread de inferência recebe ao nascer.
struct Contexto {
    conexoes: Receiver<LadoIa>,
    encerrar: Arc<AtomicBool>,
    estatisticas: Arc<EstatisticasIa>,
    parametros: Arc<ParametrosRuido>,
}

/// Laço da thread: atende a conexão mais recente até ser encerrada.
fn executar(mut modelo: ModeloRuido, contexto: &Contexto) {
    let mut atual: Option<LadoIa> = None;
    let mut limpo = [0.0_f32; QUADRO_MODELO_AMOSTRAS];
    while !contexto.encerrar.load(Ordering::Acquire) {
        while let Ok(nova) = contexto.conexoes.try_recv() {
            atual = Some(nova);
        }
        if let Some(lado) = atual.as_mut() {
            while let Ok(quadro) = lado.entrada.pop() {
                modelo.definir_forca(contexto.parametros.forca().ler());
                modelo.definir_pos_filtro(contexto.parametros.pos_filtro().ler());
                let inicio = Instant::now();
                let resultado = modelo.processar_quadro(&quadro.amostras, &mut limpo);
                contexto
                    .estatisticas
                    .registrar_tempo(inicio.elapsed().as_secs_f32() * 1_000.0);
                if resultado.is_err() {
                    contexto.estatisticas.falhas.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                let pronto = Quadro {
                    sequencia: quadro.sequencia,
                    amostras: limpo,
                };
                if lado.saida.push(pronto).is_err() {
                    contexto
                        .estatisticas
                        .quadros_perdidos
                        .fetch_add(1, Ordering::Relaxed);
                }
                contexto
                    .estatisticas
                    .quadros_processados
                    .fetch_add(1, Ordering::Relaxed);
            }
        }
        thread::park_timeout(ESPERA_MAXIMA);
    }
}
