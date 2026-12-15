#[cfg(any(windows, target_os = "linux"))]
use cpal::Error as ErroCpal;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroDispositivo {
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

    #[error("O dispositivo \"{nome}\" não oferece nenhuma configuração de áudio compatível com o MixerX.")]
    NenhumaConfiguracaoCompativel { nome: String },

    #[error("O áudio do MixerX só funciona no Windows e no Linux.")]
    PlataformaNaoSuportada,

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

    #[error("O dispositivo de áudio escolhido ({id}) não foi encontrado. Ele pode ter sido desconectado.")]
    DispositivoNaoEncontrado { id: String },

    #[cfg(any(windows, target_os = "linux"))]
    #[error("Não foi possível abrir o fluxo de áudio do dispositivo \"{nome}\".")]
    FalhaAoAbrirFluxo {
        nome: String,
        #[source]
        causa: ErroCpal,
    },

    #[cfg(any(windows, target_os = "linux"))]
    #[error("Não foi possível listar os dispositivos de áudio.")]
    FalhaAoListar(#[source] ErroCpal),
}
