use crate::erro::ErroDispositivo;
use crate::listagem::{listar_entradas, listar_saidas, IdDispositivo, TipoDispositivo};

pub fn presente(id: &IdDispositivo, tipo: TipoDispositivo) -> Result<bool, ErroDispositivo> {
    let lista = match tipo {
        TipoDispositivo::Entrada => listar_entradas()?,
        TipoDispositivo::Saida => listar_saidas()?,
    };
    Ok(lista.iter().any(|dispositivo| dispositivo.id == *id))
}
