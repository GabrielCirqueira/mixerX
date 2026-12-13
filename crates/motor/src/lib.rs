//! Engine de áudio: cadeia de efeitos, comandos, descarte, ponte entre dispositivos e telemetria.

pub mod acumulador;
pub mod cadeia;
pub mod comandos;
pub mod controle;
pub mod efeito;
mod erro;
pub mod motor;
pub mod parametros;
pub mod ponte;
pub mod reamostragem;
pub mod telemetria;

pub use acumulador::Acumulador;
pub use cadeia::{CadeiaMontada, CadeiaPreparada, RelatorioBloco, BLOCOS_BYPASS_FORCADO};
pub use comandos::ComandoMotor;
pub use controle::{criar_motor, ControleMotor};
pub use efeito::{Bypass, Efeito, Estado};
pub use erro::ErroMotor;
pub use motor::Motor;
pub use parametros::{ParametroAtomico, ParametrosAtomicos, ValorAtomico};
pub use ponte::{
    criar_ponte, ConfigPonte, EstatisticasPonte, LadoEntrada, LadoSaida, RetratoPonte,
    TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
pub use reamostragem::Reamostrador;
pub use telemetria::{LeituraMedidor, MedidorBalistico, ReducaoGanho, TelemetriaAudio};
