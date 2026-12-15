//! Abertura dos fluxos de captura (microfone) e reprodução (VB-Cable) pelo WASAPI.
//!
//! Os callbacks do driver convertem o formato nativo para mono `f32` (e de volta)
//! com buffers pré-alocados aqui, fora da thread de áudio. Quem abre o fluxo só vê
//! `&[f32]` / `&mut [f32]` mono na taxa do dispositivo.

use std::fmt::{Debug, Formatter, Result as ResultadoFmt};

use serde::{Deserialize, Serialize};

use crate::configuracao::ConfiguracaoEscolhida;
use crate::erro::ErroDispositivo;
use crate::listagem::IdDispositivo;
#[cfg(any(windows, target_os = "linux"))]
use crate::nativo;

/// Maior número de quadros entregues ao motor por chamada; blocos maiores são fatiados.
pub const QUADROS_MAXIMOS_POR_CHAMADA: usize = 8_192;

/// Problema reportado pelo driver durante um fluxo ativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FalhaFluxo {
    /// O dispositivo foi removido, trocado ou invalidado.
    Desconectado,
    /// O driver perdeu amostras (xrun).
    PerdaDeAmostras,
    /// Qualquer outra falha do backend.
    Outra,
}

/// Fluxo de áudio aberto; o áudio para quando este valor é solto.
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

/// Abre o microfone e entrega blocos mono `f32` na taxa do dispositivo.
///
/// `ao_receber` e `ao_falhar` rodam na thread do driver: não podem alocar, travar nem logar.
///
/// # Erros
///
/// [`ErroDispositivo::DispositivoNaoEncontrado`] se o id não existir mais,
/// [`ErroDispositivo::FalhaAoAbrirFluxo`] se o driver recusar a configuração e
/// [`ErroDispositivo::PlataformaNaoSuportada`] fora do Windows.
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

/// Abre uma saída e pede blocos mono `f32` na taxa do dispositivo para tocar.
///
/// `ao_pedir` recebe o buffer mono a preencher; o mesmo sinal vai para todos os canais.
///
/// # Erros
///
/// Os mesmos de [`abrir_entrada`].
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
