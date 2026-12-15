//! Motor estéreo do áudio que sai nos fones: cadeia de efeitos, ponte entre relógios e telemetria.

pub mod cadeia;
pub mod motor;
pub mod ponte;

pub use cadeia::CadeiaSaida;
pub use motor::{
    criar_motor_saida, AjusteSaida, ControleSaida, MotorSaida, TelemetriaSaida,
    PISO_MEDIDOR_SAIDA_DB,
};
pub use ponte::{criar_ponte_estereo, LadoEntradaEstereo, LadoSaidaEstereo};
