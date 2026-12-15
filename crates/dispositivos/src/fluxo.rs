use std::fmt::{Debug, Formatter, Result as ResultadoFmt};

use serde::{Deserialize, Serialize};

use crate::configuracao::ConfiguracaoEscolhida;
use crate::erro::ErroDispositivo;
use crate::listagem::IdDispositivo;
#[cfg(any(windows, target_os = "linux"))]
use crate::nativo;

pub const QUADROS_MAXIMOS_POR_CHAMADA: usize = 8_192;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FalhaFluxo {
    Desconectado,
    PerdaDeAmostras,
    Outra,
}

pub struct FluxoAtivo {
    #[cfg(any(windows, target_os = "linux"))]
    _fluxo: cpal::Stream,
}

impl Debug for FluxoAtivo {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        formatador
            .debug_struct("FluxoAtivo")
            .finish_non_exhaustive()
    }
}

pub fn abrir_entrada<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_receber: F,
    ao_falhar: E,
) -> Result<FluxoAtivo, ErroDispositivo>
where
    F: FnMut(&[f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    #[cfg(any(windows, target_os = "linux"))]
    {
        let fluxo = nativo::abrir_entrada(id, configuracao, ao_receber, ao_falhar)?;
        Ok(FluxoAtivo { _fluxo: fluxo })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (id, configuracao, ao_receber, ao_falhar);
        Err(ErroDispositivo::PlataformaNaoSuportada)
    }
}

pub fn abrir_saida<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_pedir: F,
    ao_falhar: E,
) -> Result<FluxoAtivo, ErroDispositivo>
where
    F: FnMut(&mut [f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    #[cfg(any(windows, target_os = "linux"))]
    {
        let fluxo = nativo::abrir_saida(id, configuracao, ao_pedir, ao_falhar)?;
        Ok(FluxoAtivo { _fluxo: fluxo })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (id, configuracao, ao_pedir, ao_falhar);
        Err(ErroDispositivo::PlataformaNaoSuportada)
    }
}

pub fn abrir_fonte_sistema<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_receber: F,
    ao_falhar: E,
) -> Result<FluxoAtivo, ErroDispositivo>
where
    F: FnMut(&[f32], &[f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    #[cfg(any(windows, target_os = "linux"))]
    {
        let fluxo = nativo::abrir_fonte_sistema(id, configuracao, ao_receber, ao_falhar)?;
        Ok(FluxoAtivo { _fluxo: fluxo })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (id, configuracao, ao_receber, ao_falhar);
        Err(ErroDispositivo::PlataformaNaoSuportada)
    }
}

pub fn abrir_saida_estereo<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_pedir: F,
    ao_falhar: E,
) -> Result<FluxoAtivo, ErroDispositivo>
where
    F: FnMut(&mut [f32], &mut [f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    #[cfg(any(windows, target_os = "linux"))]
    {
        let fluxo = nativo::abrir_saida_estereo(id, configuracao, ao_pedir, ao_falhar)?;
        Ok(FluxoAtivo { _fluxo: fluxo })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (id, configuracao, ao_pedir, ao_falhar);
        Err(ErroDispositivo::PlataformaNaoSuportada)
    }
}
