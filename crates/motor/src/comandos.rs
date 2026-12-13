//! Comandos discretos enviados da thread de controle para a thread de áudio pela fila `rtrb`.

use crate::cadeia::CadeiaPreparada;
use crate::efeito::{Bypass, Estado};
use crate::gravacao::GravacaoAB;
use crate::ponte::LadoEntrada;

/// Capacidade padrão da fila de comandos.
pub const CAPACIDADE_FILA_COMANDOS: usize = 64;

/// Um comando aplicado no início do próximo bloco de áudio.
#[derive(Debug)]
pub enum ComandoMotor {
    /// Troca a cadeia ativa; a antiga volta pela fila de descarte.
    SubstituirCadeia(CadeiaPreparada),
    /// Liga ou desliga o bypass geral.
    DefinirBypassGeral(Bypass),
    /// Ativa ou ignora um efeito da cadeia ativa.
    DefinirEstadoEfeito {
        /// Posição do efeito na cadeia.
        indice: usize,
        /// Novo estado.
        estado: Estado,
    },
    /// Zera o estado interno de todos os efeitos.
    Resetar,
    /// Liga (ou troca) o monitor nos fones.
    ConectarMonitor(Box<LadoEntrada>),
    /// Desliga o monitor.
    DesconectarMonitor,
    /// Grava 10 s do teste A/B.
    Gravar(Box<GravacaoAB>),
    /// Toca uma gravação no monitor.
    Reproduzir(Box<GravacaoAB>),
    /// Para a reprodução.
    PararReproducao,
    /// Muta (silêncio para o VB-Cable, com rampa de um bloco) ou desmuta.
    DefinirMudo(bool),
}
