pub mod acumulador;
pub mod cadeia;
pub mod comandos;
pub mod controle;
pub mod efeito;
pub mod efeitos;
mod erro;
pub mod espectro;
pub mod gravacao;
pub mod inferencia;
pub mod monitor;
pub mod montagem;
pub mod motor;
pub mod parametros;
pub mod ponte;
pub mod protecao;
pub mod reamostragem;
pub mod saida;
pub mod telemetria;
pub mod voz;

pub use acumulador::Acumulador;
pub use cadeia::{CadeiaMontada, CadeiaPreparada, RelatorioBloco, BLOCOS_BYPASS_FORCADO};
pub use comandos::ComandoMotor;
pub use controle::{criar_motor, ControleMotor};
pub use efeito::{Bypass, Efeito, Estado};
pub use efeitos::compressor::EfeitoCompressor;
pub use efeitos::eq::{EfeitoDeEsser, EfeitoEqualizador};
pub use efeitos::filtros::{EfeitoNotch, EfeitoPassaAlta};
pub use efeitos::ganho::EfeitoGanho;
pub use efeitos::gate::EfeitoGate;
pub use efeitos::limiter::EfeitoLimiter;
pub use efeitos::ruido::EfeitoSupressaoRuido;
pub use erro::ErroMotor;
pub use espectro::{
    frequencias_das_bandas, AnalisadorEspectro, QUANTIDADE_BANDAS_ESPECTRO, TAMANHO_FFT,
};
pub use gravacao::{EstatisticasAudio, GravacaoAB, VersaoAB, AMOSTRAS_GRAVACAO};
pub use inferencia::{EstatisticasIa, RetratoIa, ServicoInferencia};
pub use monitor::{FonteMonitor, ParametrosMonitor};
pub use montagem::{posicao, ESTADOS_PADRAO};
pub use motor::Motor;
pub use parametros::{
    ParametroAtomico, ParametroDiscreto, ParametrosAtomicos, ParametrosBanda, ParametrosCompressor,
    ParametrosDeEsser, ParametrosEq, ParametrosGate, ParametrosLimiter, ParametrosNotch,
    ParametrosPassaAlta, ParametrosRuido, ValorAtomico, ValorDiscreto,
};
pub use ponte::{
    criar_ponte, ConfigPonte, EstatisticasPonte, LadoEntrada, LadoSaida, RetratoPonte,
    TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
pub use protecao::ProtecaoEntrada;
pub use reamostragem::Reamostrador;
pub use saida::{
    criar_motor_saida, criar_ponte_estereo, AjusteSaida, CadeiaSaida, ControleSaida,
    LadoEntradaEstereo, LadoSaidaEstereo, MotorSaida, TelemetriaSaida, PISO_MEDIDOR_SAIDA_DB,
};
pub use telemetria::{LeituraMedidor, MedidorBalistico, ReducaoGanho, TelemetriaAudio};
pub use voz::{EfeitoVoz, ParametrosVoz};
