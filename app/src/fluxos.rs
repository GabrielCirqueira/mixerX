use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::io::Result as IoResult;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::{self, JoinHandle};

use dispositivos::{
    abrir_entrada, abrir_fonte_sistema, abrir_saida, abrir_saida_estereo, ConfiguracaoEscolhida,
    ErroDispositivo, FalhaFluxo, FluxoAtivo, IdDispositivo,
};

pub type AoReceber = Box<dyn FnMut(&[f32]) + Send>;
pub type AoPedir = Box<dyn FnMut(&mut [f32]) + Send>;
pub type AoFalhar = Box<dyn FnMut(FalhaFluxo) + Send>;
pub type AoReceberEstereo = Box<dyn FnMut(&[f32], &[f32]) + Send>;
pub type AoPedirEstereo = Box<dyn FnMut(&mut [f32], &mut [f32]) + Send>;

pub struct PedidoAbertura {
    pub entrada: IdDispositivo,
    pub config_entrada: ConfiguracaoEscolhida,
    pub ao_receber: AoReceber,
    pub falha_entrada: AoFalhar,
    pub saida: IdDispositivo,
    pub config_saida: ConfiguracaoEscolhida,
    pub ao_pedir: AoPedir,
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

pub struct PedidoMonitor {
    pub saida: IdDispositivo,
    pub configuracao: ConfiguracaoEscolhida,
    pub ao_pedir: AoPedir,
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

pub struct PedidoFones {
    pub fonte: IdDispositivo,
    pub config_fonte: ConfiguracaoEscolhida,
    pub ao_receber: AoReceberEstereo,
    pub falha_fonte: AoFalhar,
    pub fones: IdDispositivo,
    pub config_fones: ConfiguracaoEscolhida,
    pub ao_pedir: AoPedirEstereo,
    pub falha_fones: AoFalhar,
}

impl Debug for PedidoFones {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("PedidoFones")
            .field("fonte", &self.fonte)
            .field("fones", &self.fones)
            .finish_non_exhaustive()
    }
}

enum Pedido {
    AbrirFones(Box<PedidoFones>, Sender<Result<(), ErroDispositivo>>),
    FecharFones(Sender<()>),
    Abrir(Box<PedidoAbertura>, Sender<Result<(), ErroDispositivo>>),
    Fechar(Sender<()>),
    AbrirMonitor(Box<PedidoMonitor>, Sender<Result<(), ErroDispositivo>>),
    FecharMonitor(Sender<()>),
}

#[derive(Debug)]
pub struct GuardiaoFluxos {
    pedidos: Option<Sender<Pedido>>,
    thread: Option<JoinHandle<()>>,
}

impl GuardiaoFluxos {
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

    pub fn abrir(&self, pedido: PedidoAbertura) -> Result<(), ErroDispositivo> {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::Abrir(Box::new(pedido), resposta));
        aguardar
            .recv()
            .unwrap_or(Err(ErroDispositivo::PlataformaNaoSuportada))
    }

    pub fn fechar(&self) {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::Fechar(resposta));
        let _fechado = aguardar.recv();
    }

    pub fn abrir_monitor(&self, pedido: PedidoMonitor) -> Result<(), ErroDispositivo> {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::AbrirMonitor(Box::new(pedido), resposta));
        aguardar
            .recv()
            .unwrap_or(Err(ErroDispositivo::PlataformaNaoSuportada))
    }

    pub fn abrir_fones(&self, pedido: PedidoFones) -> Result<(), ErroDispositivo> {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::AbrirFones(Box::new(pedido), resposta));
        aguardar
            .recv()
            .unwrap_or(Err(ErroDispositivo::PlataformaNaoSuportada))
    }

    pub fn fechar_fones(&self) {
        let (resposta, aguardar) = channel();
        self.enviar(Pedido::FecharFones(resposta));
        let _fechado = aguardar.recv();
    }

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
        self.pedidos = None;
        if let Some(thread) = self.thread.take() {
            let _encerrada = thread.join();
        }
    }
}

fn atender(pedidos: &Receiver<Pedido>) {
    let mut abertos: Vec<FluxoAtivo> = Vec::new();
    let mut monitor: Option<FluxoAtivo> = None;
    let mut fones: Vec<FluxoAtivo> = Vec::new();
    while let Ok(pedido) = pedidos.recv() {
        match pedido {
            Pedido::AbrirFones(abertura, resposta) => {
                fones.clear();
                let resultado = abrir_par_fones(*abertura).map(|par| fones.extend(par));
                let _entregue = resposta.send(resultado);
            }
            Pedido::FecharFones(resposta) => {
                fones.clear();
                let _entregue = resposta.send(());
            }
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

fn abrir_par_fones(pedido: PedidoFones) -> Result<[FluxoAtivo; 2], ErroDispositivo> {
    let saida = abrir_saida_estereo(
        &pedido.fones,
        pedido.config_fones,
        pedido.ao_pedir,
        pedido.falha_fones,
    )?;
    let fonte = abrir_fonte_sistema(
        &pedido.fonte,
        pedido.config_fonte,
        pedido.ao_receber,
        pedido.falha_fonte,
    )?;
    Ok([fonte, saida])
}
