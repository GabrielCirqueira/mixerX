use crate::cadeia::CadeiaPreparada;
use crate::efeito::{Bypass, Estado};
use crate::gravacao::GravacaoAB;
use crate::ponte::LadoEntrada;

pub const CAPACIDADE_FILA_COMANDOS: usize = 64;

#[derive(Debug)]
pub enum ComandoMotor {
    SubstituirCadeia(CadeiaPreparada),
    DefinirBypassGeral(Bypass),
    DefinirEstadoEfeito { indice: usize, estado: Estado },
    Resetar,
    ConectarMonitor(Box<LadoEntrada>),
    DesconectarMonitor,
    Gravar(Box<GravacaoAB>),
    Reproduzir(Box<GravacaoAB>),
    PararReproducao,
    DefinirMudo(bool),
}
