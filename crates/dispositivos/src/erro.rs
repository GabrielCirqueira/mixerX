//! Erros do acesso a dispositivos de áudio.

#[cfg(any(windows, target_os = "linux"))]
use cpal::Error as ErroCpal;
use thiserror::Error;

/// Falhas ao listar, escolher ou consultar dispositivos de áudio.
#[derive(Debug, Error)]
pub enum ErroDispositivo {
    /// O VB-Cable não foi encontrado entre as saídas do sistema.
    #[cfg_attr(
        not(target_os = "linux"),
        error(
            "O cabo virtual (VB-Cable) não está instalado. Instale o VB-Audio Virtual Cable e abra o MixerX de novo."
        )
    )]
    #[cfg_attr(
        target_os = "linux",
        error(
            "Não consegui criar o microfone virtual do MixerX. Instale o pacote do comando pactl (pulseaudio-utils) e abra o MixerX de novo."
        )
    )]
    CaboVirtualAusente,

    /// Nenhuma configuração oferecida pelo dispositivo pode ser usada pelo MixerX.
    #[error("O dispositivo \"{nome}\" não oferece nenhuma configuração de áudio compatível com o MixerX.")]
    NenhumaConfiguracaoCompativel {
        /// Nome amigável do dispositivo.
        nome: String,
    },

    /// A plataforma atual não tem o backend de áudio usado pelo MixerX.
    #[error("O áudio do MixerX só funciona no Windows e no Linux.")]
    PlataformaNaoSuportada,

    /// O host WASAPI não pôde ser aberto.
    #[cfg(any(windows, target_os = "linux"))]
    #[cfg_attr(
        windows,
        error("O sistema de áudio do Windows (WASAPI) não está disponível.")
    )]
    #[cfg_attr(
        target_os = "linux",
        error("O servidor de som (PulseAudio ou PipeWire) não está disponível.")
    )]
    HostIndisponivel(#[source] ErroCpal),

    /// O dispositivo escolhido não está mais presente no sistema.
    #[error("O dispositivo de áudio escolhido ({id}) não foi encontrado. Ele pode ter sido desconectado.")]
    DispositivoNaoEncontrado {
        /// Id estável procurado.
        id: String,
    },

    /// O driver recusou abrir ou iniciar o fluxo com a configuração escolhida.
    #[cfg(any(windows, target_os = "linux"))]
    #[error("Não foi possível abrir o fluxo de áudio do dispositivo \"{nome}\".")]
    FalhaAoAbrirFluxo {
        /// Nome amigável do dispositivo.
        nome: String,
        /// Erro original do `cpal`.
        #[source]
        causa: ErroCpal,
    },

    /// A enumeração de dispositivos falhou.
    #[cfg(any(windows, target_os = "linux"))]
    #[error("Não foi possível listar os dispositivos de áudio.")]
    FalhaAoListar(#[source] ErroCpal),
}
