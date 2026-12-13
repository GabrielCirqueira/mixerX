//! Thread dona dos fluxos do driver.
//!
//! No Windows o `cpal::Stream` não pode trocar de thread, então os fluxos abertos vivem
//! numa thread própria (`mixerx-fluxos`) que recebe pedidos por canal. Os callbacks do
//! áudio são montados por quem pede e só atravessam o canal já prontos.

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::io::Result as IoResult;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::{self, JoinHandle};

use dispositivos::{
    abrir_entrada, abrir_saida, ConfiguracaoEscolhida, ErroDispositivo, FalhaFluxo, FluxoAtivo,
    IdDispositivo,
};

/// Callback do microfone (roda no driver).
pub type AoReceber = Box<dyn FnMut(&[f32]) + Send>;
/// Callback da saída (roda no driver).
pub type AoPedir = Box<dyn FnMut(&mut [f32]) + Send>;
/// Callback de falha do driver.
pub type AoFalhar = Box<dyn FnMut(FalhaFluxo) + Send>;

/// Tudo para abrir o par microfone → saída.
pub struct PedidoAbertura {
    /// Microfone.
    pub entrada: IdDispositivo,
    /// Configuração do microfone.
    pub config_entrada: ConfiguracaoEscolhida,
    /// Recebe as amostras do microfone.
    pub ao_receber: AoReceber,
    /// Falhas do microfone.
    pub falha_entrada: AoFalhar,
    /// Saída (VB-Cable).
    pub saida: IdDispositivo,
    /// Configuração da saída.
    pub config_saida: ConfiguracaoEscolhida,
    /// Preenche a saída.
    pub ao_pedir: AoPedir,
    /// Falhas da saída.
    pub falha_saida: AoFalhar,
}

impl Debug for PedidoAbertura {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("PedidoAbertura")
            .field("entrada", &self.entrada)
            .field("saida", &self.saida)
            .finish_non_exhaustive()
    }
}

/// Tudo para abrir a saída dos fones (monitor).
pub struct PedidoMonitor {
    /// Fones.
    pub saida: IdDispositivo,
    /// Configuração dos fones.
    pub configuracao: ConfiguracaoEscolhida,
    /// Preenche os fones.
    pub ao_pedir: AoPedir,
    /// Falhas dos fones.
    pub ao_falhar: AoFalhar,
}

impl Debug for PedidoMonitor {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("PedidoMonitor")
            .field("saida", &self.saida)
            .finish_non_exhaustive()
    }
}

enum Pedido {
    Abrir(Box<PedidoAbertura>, Sender<Result<(), ErroDispositivo>>),
    Fechar(Sender<()>),
    AbrirMonitor(Box<PedidoMonitor>, Sender<Result<(), ErroDispositivo>>),
    FecharMonitor(Sender<()>),
}

/// Ponta de controle da thread de fluxos.
#[derive(Debug)]
pub struct GuardiaoFluxos {
    pedidos: Option<Sender<Pedido>>,
    thread: Option<JoinHandle<()>>,
}

impl GuardiaoFluxos {
    /// Sobe a thread `mixerx-fluxos`.
    ///
    /// # Errors
    ///
    /// Se o sistema não deixar criar a thread.
    pub fn iniciar() -> IoResult<Self> {
        let (pedidos, recebidos) = channel();
        let thread = thread::Builder::new()
            .name("mixerx-fluxos".to_owned())
            .spawn(move || atender(&recebidos))?;
        Ok(Self {
            pedidos: Some(pedidos),
            thread: Some(thread),
        })
    }

    /// Fecha os fluxos atuais e abre o par pedido (entrada primeiro).
    ///
    /// # Errors
    ///
    /// O erro do driver; nesse caso nada fica aberto.
    pub fn abrir(&self, pedido: PedidoAbertura) -> Result<(), ErroDispositivo> {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::Abrir(Box::new(pedido), resposta));
        aguardar
            .recv()
            .unwrap_or(Err(ErroDispositivo::PlataformaNaoSuportada))
    }

    /// Fecha os fluxos (o áudio para; os callbacks e o motor são soltos).
    pub fn fechar(&self) {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::Fechar(resposta));
        let _fechado = aguardar.recv();
    }

    /// Abre (ou troca) o stream dos fones.
    ///
    /// # Errors
    ///
    /// O erro do driver.
    pub fn abrir_monitor(&self, pedido: PedidoMonitor) -> Result<(), ErroDispositivo> {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::AbrirMonitor(Box::new(pedido), resposta));
        aguardar
            .recv()
            .unwrap_or(Err(ErroDispositivo::PlataformaNaoSuportada))
    }

    /// Fecha o stream dos fones (sem CPU gasta com o monitor desligado).
    pub fn fechar_monitor(&self) {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::FecharMonitor(resposta));
        let _fechado = aguardar.recv();
    }

    fn enviar(&self, pedido: Pedido) {
        if let Some(pedidos) = &self.pedidos {
            let _entregue = pedidos.send(pedido);
        }
    }
}

impl Drop for GuardiaoFluxos {
    fn drop(&mut self) {
        // Soltar o remetente encerra o laço da thread, que solta os fluxos.
        self.pedidos = None;
        if let Some(thread) = self.thread.take() {
            let _encerrada = thread.join();
        }
    }
}

fn atender(pedidos: &Receiver<Pedido>) {
    let mut abertos: Vec<FluxoAtivo> = Vec::new();
    let mut monitor: Option<FluxoAtivo> = None;
    while let Ok(pedido) = pedidos.recv() {
        match pedido {
            Pedido::Abrir(abertura, resposta) => {
                abertos.clear();
                let resultado = abrir_par(*abertura).map(|par| abertos.extend(par));
                let _entregue = resposta.send(resultado);
            }
            Pedido::Fechar(resposta) => {
                abertos.clear();
                let _entregue = resposta.send(());
            }
            Pedido::AbrirMonitor(pedido, resposta) => {
                let _fechado = monitor.take();
                let pedido = *pedido;
                let resultado = abrir_saida(
                    &pedido.saida,
                    pedido.configuracao,
                    pedido.ao_pedir,
                    pedido.ao_falhar,
                )
                .map(|fluxo| {
                    monitor.replace(fluxo);
                });
                let _entregue = resposta.send(resultado);
            }
            Pedido::FecharMonitor(resposta) => {
                let _fechado = monitor.take();
                let _entregue = resposta.send(());
            }
        }
    }
}

fn abrir_par(pedido: PedidoAbertura) -> Result<[FluxoAtivo; 2], ErroDispositivo> {
    let entrada = abrir_entrada(
        &pedido.entrada,
        pedido.config_entrada,
        pedido.ao_receber,
        pedido.falha_entrada,
    )?;
    let saida = abrir_saida(
        &pedido.saida,
        pedido.config_saida,
        pedido.ao_pedir,
        pedido.falha_saida,
    )?;
    Ok([entrada, saida])
}
