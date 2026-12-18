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
pub mod roteamento;

pub use cabo_virtual::{
    detectar_cabo_virtual, e_cabo_multicanal, e_cabo_virtual, e_saida_do_som_do_sistema,
    garantir_saida_do_sistema, localizar_cabo_virtual,
};
pub use configuracao::{
    escolher_configuracao, escolher_configuracao_fonte_sistema, ConfiguracaoEscolhida, Preferencia,
};
pub use cpu::{ativar_flush_to_zero, esta_flush_to_zero_ativo, GuardaFlushToZero};
pub use erro::ErroDispositivo;
pub use fluxo::{
    abrir_entrada, abrir_fonte_sistema, abrir_saida, abrir_saida_estereo, FalhaFluxo, FluxoAtivo,
};
pub use listagem::{
    backend_padrao, listar_entradas, listar_fontes_do_sistema, listar_saidas, FaixaConfiguracao,
    FormatoAmostra, IdDispositivo, InfoDispositivo, TipoDispositivo,
};
pub use monitoramento::presente;
pub use roteamento::{
    aplicar_roteamento_aplicativos, desviar_sistema, listar_aplicativos_som, AplicativoSom,
    DesvioSistema,
};
