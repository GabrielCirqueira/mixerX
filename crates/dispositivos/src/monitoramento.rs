//! Verificação periódica: os dispositivos escolhidos ainda existem?
//!
//! O callback de erro do driver nem sempre dispara (Bluetooth trocando de perfil, driver
//! reiniciado). A thread de controle chama estas funções a cada ~2 s.

use crate::erro::ErroDispositivo;
use crate::listagem::{listar_entradas, listar_saidas, IdDispositivo, TipoDispositivo};

/// O dispositivo com este id estável está presente agora?
///
/// # Errors
///
/// Falha ao listar (fora do Windows: [`ErroDispositivo::PlataformaNaoSuportada`]).
pub fn presente(id: &IdDispositivo, tipo: TipoDispositivo) -> Result<bool, ErroDispositivo> {
    let lista = match tipo {
        TipoDispositivo::Entrada => listar_entradas()?,
        TipoDispositivo::Saida => listar_saidas()?,
    };
    Ok(lista.iter().any(|dispositivo| dispositivo.id == *id))
}
