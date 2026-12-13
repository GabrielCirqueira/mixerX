//! Retorno para os fones (monitor) e gravação/reprodução do teste A/B, dentro do motor.
//!
//! O controle entrega ao áudio, por comando, o lado de entrada de uma ponte (a mesma do
//! microfone → VB-Cable, que cuida da reamostragem e da deriva de relógio dos fones) e as
//! gravações. Nada é solto no áudio: o que sai volta pela fila de devolução.

use std::mem;
use std::sync::Arc;

use dsp::Decibeis;
use rtrb::{Producer, PushError};
use serde::{Deserialize, Serialize};

use crate::gravacao::{GravacaoAB, VersaoAB};
use crate::parametros::{ParametroAtomico, ParametroDiscreto, ValorDiscreto};
use crate::ponte::LadoEntrada;

/// Capacidade da fila de devolução.
pub const CAPACIDADE_DEVOLUCAO: usize = 8;

/// O que o monitor toca ao vivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FonteMonitor {
    /// Voz tratada (o que o Discord recebe).
    Tratada,
    /// Microfone sem tratamento, para comparar.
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

/// Parâmetros do monitor (escritos pelo controle, lidos pelo áudio a cada bloco).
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
    /// Volume do monitor (independente da saída para o VB-Cable).
    #[must_use]
    pub fn volume(&self) -> &ParametroAtomico<Decibeis> {
        &self.volume
    }
    /// Fonte ao vivo.
    #[must_use]
    pub fn fonte(&self) -> &ParametroDiscreto<FonteMonitor> {
        &self.fonte
    }
    /// Versão tocada no teste A/B (pode trocar durante a reprodução).
    #[must_use]
    pub fn versao(&self) -> &ParametroDiscreto<VersaoAB> {
        &self.versao
    }
}

/// O que o áudio devolve ao controle para ser solto ou reaproveitado.
#[derive(Debug)]
pub enum Devolucao {
    /// Lado de entrada de um monitor substituído ou desligado.
    Monitor(Box<LadoEntrada>),
    /// Gravação terminada (10 s completos) ou reprodução que acabou/foi parada.
    Gravacao(Box<GravacaoAB>),
}

/// Estado do retorno dentro do motor.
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
    /// Pré-aloca os rascunhos para o maior bloco.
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
            // Sem vaga: guarda para o próximo bloco (no máximo um item, nunca solto aqui).
            if self.pendente.is_none() {
                self.pendente = Some(volta);
            } else {
                // Caso extremo (fila e reserva cheias): vaza em vez de desalocar no áudio.
                #[allow(clippy::mem_forget, reason = "nunca desalocar na thread de áudio")]
                mem::forget(volta);
            }
        }
    }

    /// Conecta (ou troca) o lado de entrada da ponte dos fones.
    pub fn conectar(&mut self, lado: Box<LadoEntrada>) {
        if let Some(antigo) = self.monitor.replace(lado) {
            self.devolver(Devolucao::Monitor(antigo));
        }
    }

    /// Desliga o monitor.
    pub fn desconectar(&mut self) {
        if let Some(antigo) = self.monitor.take() {
            self.devolver(Devolucao::Monitor(antigo));
        }
    }

    /// Começa a gravar o teste A/B.
    pub fn gravar(&mut self, gravacao: Box<GravacaoAB>) {
        if let Some(antiga) = self.gravando.replace(gravacao) {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    /// Toca uma gravação no monitor (no lugar do som ao vivo).
    pub fn reproduzir(&mut self, mut gravacao: Box<GravacaoAB>) {
        gravacao.rebobinar();
        if let Some(antiga) = self.tocando.replace(gravacao) {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    /// Para a reprodução e devolve a gravação.
    pub fn parar_reproducao(&mut self) {
        if let Some(antiga) = self.tocando.take() {
            self.devolver(Devolucao::Gravacao(antiga));
        }
    }

    /// Fração gravada (0 se não estiver gravando).
    #[must_use]
    pub fn progresso_gravacao(&self) -> f32 {
        self.gravando.as_ref().map_or(0.0, |g| g.progresso())
    }

    /// Se há algo a fazer com o sinal cru neste bloco.
    fn precisa_original(&self) -> bool {
        self.gravando.is_some()
            || (self.monitor.is_some()
                && self.tocando.is_none()
                && self.parametros.fonte.ler() == FonteMonitor::Original)
    }

    /// Antes da cadeia: guarda o sinal cru se for preciso.
    pub fn guardar_original(&mut self, bloco: &[f32]) {
        if self.precisa_original() {
            if let Some(destino) = self.original.get_mut(..bloco.len()) {
                destino.copy_from_slice(bloco);
            }
        }
    }

    /// Depois da cadeia: grava, toca e alimenta o monitor.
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
        // Empresta o rascunho (troca por um `Vec` vazio, sem alocar) para poder devolver itens.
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

    /// Escolhe o que o monitor toca: a reprodução do teste, o original ou o tratado.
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
