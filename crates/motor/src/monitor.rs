use std::mem;
use std::sync::Arc;

use dsp::Decibeis;
use rtrb::{Producer, PushError};
use serde::{Deserialize, Serialize};

use crate::gravacao::{GravacaoAB, VersaoAB};
use crate::parametros::{ParametroAtomico, ParametroDiscreto, ValorDiscreto};
use crate::ponte::LadoEntrada;

pub const CAPACIDADE_DEVOLUCAO: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FonteMonitor {
    Tratada,
    Original,
}

impl ValorDiscreto for FonteMonitor {
    fn para_u8(self) -> u8 {
        match self {
            Self::Tratada => 0,
            Self::Original => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Tratada),
            1 => Some(Self::Original),
            _ => None,
        }
    }
}

impl ValorDiscreto for VersaoAB {
    fn para_u8(self) -> u8 {
        match self {
            Self::Original => 0,
            Self::Tratada => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Original),
            1 => Some(Self::Tratada),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct ParametrosMonitor {
    volume: ParametroAtomico<Decibeis>,
    fonte: ParametroDiscreto<FonteMonitor>,
    versao: ParametroDiscreto<VersaoAB>,
}

impl Default for ParametrosMonitor {
    fn default() -> Self {
        Self {
            volume: ParametroAtomico::new(Decibeis::try_from(-6.0).unwrap_or(Decibeis::ZERO)),
            fonte: ParametroDiscreto::new(FonteMonitor::Tratada),
            versao: ParametroDiscreto::new(VersaoAB::Tratada),
        }
    }
}

impl ParametrosMonitor {
    #[must_use]
    pub fn volume(&self) -> &ParametroAtomico<Decibeis> {
        &self.volume
    }
    #[must_use]
    pub fn fonte(&self) -> &ParametroDiscreto<FonteMonitor> {
        &self.fonte
    }
    #[must_use]
    pub fn versao(&self) -> &ParametroDiscreto<VersaoAB> {
        &self.versao
    }
}

#[derive(Debug)]
pub enum Devolucao {
    Monitor(Box<LadoEntrada>),
    Gravacao(Box<GravacaoAB>),
}

#[derive(Debug)]
pub struct Retorno {
    parametros: Arc<ParametrosMonitor>,
    devolucao: Producer<Devolucao>,
    monitor: Option<Box<LadoEntrada>>,
    gravando: Option<Box<GravacaoAB>>,
    tocando: Option<Box<GravacaoAB>>,
    original: Vec<f32>,
    saida: Vec<f32>,
    pendente: Option<Devolucao>,
}

impl Retorno {
    #[must_use]
    pub fn new(
        parametros: Arc<ParametrosMonitor>,
        devolucao: Producer<Devolucao>,
        bloco_maximo: usize,
    ) -> Self {
        Self {
            parametros,
            devolucao,
            monitor: None,
            gravando: None,
            tocando: None,
            original: vec![0.0; bloco_maximo],
            saida: vec![0.0; bloco_maximo],
            pendente: None,
        }
    }

    fn devolver(&mut self, item: Devolucao) {
        if let Err(PushError::Full(volta)) = self.devolucao.push(item) {
            if self.pendente.is_none() {
                self.pendente = Some(volta);
            } else {
                #[allow(clippy::mem_forget, reason = "nunca desalocar na thread de áudio")]
                mem::forget(volta);
            }
        }
    }

    pub fn conectar(&mut self, lado: Box<LadoEntrada>) {
        if let Some(antigo) = self.monitor.replace(lado) {
            self.devolver(Devolucao::Monitor(antigo));
        }
    }

    pub fn desconectar(&mut self) {
        if let Some(antigo) = self.monitor.take() {
            self.devolver(Devolucao::Monitor(antigo));
        }
    }

    pub fn gravar(&mut self, gravacao: Box<GravacaoAB>) {
        if let Some(antiga) = self.gravando.replace(gravacao) {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    pub fn reproduzir(&mut self, mut gravacao: Box<GravacaoAB>) {
        gravacao.rebobinar();
        if let Some(antiga) = self.tocando.replace(gravacao) {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    pub fn parar_reproducao(&mut self) {
        if let Some(antiga) = self.tocando.take() {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    #[must_use]
    pub fn progresso_gravacao(&self) -> f32 {
        self.gravando.as_ref().map_or(0.0, |g| g.progresso())
    }

    fn precisa_original(&self) -> bool {
        self.gravando.is_some()
            || (self.monitor.is_some()
                && self.tocando.is_none()
                && self.parametros.fonte.ler() == FonteMonitor::Original)
    }

    pub fn guardar_original(&mut self, bloco: &[f32]) {
        if self.precisa_original() {
            if let Some(destino) = self.original.get_mut(..bloco.len()) {
                destino.copy_from_slice(bloco);
            }
        }
    }

    pub fn processar(&mut self, tratado: &[f32]) {
        if let Some(item) = self.pendente.take() {
            self.devolver(item);
        }
        let n = tratado.len().min(self.original.len());
        if let Some(gravacao) = self.gravando.as_mut() {
            let original = self.original.get(..n).unwrap_or_default();
            if gravacao.gravar(original, tratado) {
                if let Some(pronta) = self.gravando.take() {
                    self.devolver(Devolucao::Gravacao(pronta));
                }
            }
        }
        let mut rascunho = mem::take(&mut self.saida);
        self.preencher_saida(rascunho.get_mut(..n).unwrap_or_default(), tratado);
        if let (Some(monitor), Some(saida)) = (self.monitor.as_mut(), rascunho.get_mut(..n)) {
            let ganho = self.parametros.volume.ler().to_linear().valor();
            for amostra in saida.iter_mut() {
                *amostra *= ganho;
            }
            monitor.receber(saida, |_bloco| {});
        }
        self.saida = rascunho;
    }

    fn preencher_saida(&mut self, saida: &mut [f32], tratado: &[f32]) {
        let n = saida.len();
        if let Some(gravacao) = self.tocando.as_mut() {
            if !gravacao.tocar(self.parametros.versao.ler(), saida) {
                if let Some(fim) = self.tocando.take() {
                    self.devolver(Devolucao::Gravacao(fim));
                }
            }
        } else if self.parametros.fonte.ler() == FonteMonitor::Original {
            saida.copy_from_slice(self.original.get(..n).unwrap_or_default());
        } else if let Some(origem) = tratado.get(..n) {
            saida.copy_from_slice(origem);
        }
    }
}
