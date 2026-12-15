//! Camada de infraestrutura de dispositivos de áudio (`cpal` / WASAPI no Windows, PulseAudio
//! no Linux / cabo virtual) e CPU.
//!
//! Este é o único crate do workspace autorizado a conter blocos `unsafe` isolados
//! para controle de registradores de áudio da CPU e integração com APIs nativas.

#![allow(
    unsafe_code,
    reason = "Controle dos bits FTZ/DAZ do registrador MXCSR em x86_64 para a thread de áudio"
)]

#[cfg(target_os = "linux")]
mod cabo_linux;
pub mod cabo_virtual;
pub mod configuracao;
pub mod conversao;
pub mod cpu;
mod erro;
pub mod fluxo;
pub mod listagem;
pub mod monitoramento;
#[cfg(any(windows, target_os = "linux"))]
mod nativo;

pub use cabo_virtual::{
    detectar_cabo_virtual, e_cabo_multicanal, e_cabo_virtual, localizar_cabo_virtual,
};
pub use configuracao::{escolher_configuracao, ConfiguracaoEscolhida, Preferencia};
pub use cpu::{ativar_flush_to_zero, esta_flush_to_zero_ativo, GuardaFlushToZero};
pub use erro::ErroDispositivo;
pub use fluxo::{abrir_entrada, abrir_saida, FalhaFluxo, FluxoAtivo};
pub use listagem::{
    backend_padrao, listar_entradas, listar_saidas, FaixaConfiguracao, FormatoAmostra,
    IdDispositivo, InfoDispositivo, TipoDispositivo,
};
pub use monitoramento::presente;
