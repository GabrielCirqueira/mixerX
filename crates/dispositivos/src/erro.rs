//! Erros do acesso a dispositivos de áudio.

#[cfg(windows)]
use cpal::Error as ErroCpal;
use thiserror::Error;

/// Falhas ao listar, escolher ou consultar dispositivos de áudio.
#[derive(Debug, Error)]
pub enum ErroDispositivo {
    /// O VB-Cable não foi encontrado entre as saídas do sistema.
    #[error(
        "O cabo virtual (VB-Cable) não está instalado. Instale o VB-Audio Virtual Cable e abra o MixerX de novo."
    )]
    CaboVirtualAusente,

    /// Nenhuma configuração oferecida pelo dispositivo pode ser usada pelo MixerX.
    #[error("O dispositivo \"{nome}\" não oferece nenhuma configuração de áudio compatível com o MixerX.")]
    NenhumaConfiguracaoCompativel {
        /// Nome amigável do dispositivo.
        nome: String,
    },

    /// A plataforma atual não tem o backend de áudio usado pelo MixerX.
    #[error("O áudio do MixerX só funciona no Windows (WASAPI).")]
    PlataformaNaoSuportada,

    /// O host WASAPI não pôde ser aberto.
    #[cfg(windows)]
    #[error("O sistema de áudio do Windows (WASAPI) não está disponível.")]
    HostIndisponivel(#[source] ErroCpal),

    /// A enumeração de dispositivos falhou.
    #[cfg(windows)]
    #[error("Não foi possível listar os dispositivos de áudio.")]
    FalhaAoListar(#[source] ErroCpal),
}
