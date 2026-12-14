//! Comandos Tauri chamados pela interface. Lógica zero: cada um só delega ao estado.
//!
//! Todos são `async` para rodar fora da thread principal (a janela nunca congela enquanto
//! um dispositivo abre ou um diálogo está aberto).

pub mod ambiente;
pub mod configuracoes;
pub mod dispositivos;
pub mod efeitos;
pub mod motor;
pub mod presets;
pub mod sistema;
pub mod telemetria;
pub mod teste_mic;
pub mod vozes;
