//! Erro único devolvido pelos comandos à interface: código estável + mensagem em pt-BR.

use std::fmt::Display;

use dispositivos::ErroDispositivo;
use motor::ErroMotor;
use presets::ErroPreset;
use serde::{Deserialize, Serialize};
use specta::Type;
use thiserror::Error;
use tracing::warn;

/// Categoria do erro, para a interface decidir o que mostrar (toast, banner, link).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CodigoErro {
    /// O motor de áudio recusou o comando.
    Motor,
    /// Problema com microfone ou saída.
    Dispositivo,
    /// O VB-Cable não está instalado.
    CaboVirtualAusente,
    /// O áudio só funciona no Windows.
    PlataformaNaoSuportada,
    /// Falha ao ler, salvar ou validar um preset.
    Preset,
    /// Presets de fábrica não podem ser alterados nem apagados.
    PresetSomenteLeitura,
    /// O preset pedido não existe.
    PresetNaoEncontrado,
    /// O usuário cancelou um diálogo.
    Cancelado,
    /// Falha interna inesperada.
    Interno,
}

/// Erro serializável de todo comando Tauri.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize, Type)]
#[error("{mensagem}")]
pub struct ErroComando {
    /// Categoria estável.
    pub codigo: CodigoErro,
    /// Mensagem pronta para o usuário.
    pub mensagem: String,
}

impl ErroComando {
    /// Cria o erro e registra no log (a fronteira com a interface).
    pub fn novo(codigo: CodigoErro, causa: &impl Display) -> Self {
        let mensagem = causa.to_string();
        warn!(?codigo, %mensagem, "comando.falhou");
        Self { codigo, mensagem }
    }

    /// Falha interna com mensagem própria.
    pub fn interno(mensagem: &str) -> Self {
        Self::novo(CodigoErro::Interno, &mensagem)
    }
}

impl From<ErroMotor> for ErroComando {
    fn from(erro: ErroMotor) -> Self {
        Self::novo(CodigoErro::Motor, &erro)
    }
}

impl From<ErroDispositivo> for ErroComando {
    fn from(erro: ErroDispositivo) -> Self {
        let codigo = match erro {
            ErroDispositivo::CaboVirtualAusente => CodigoErro::CaboVirtualAusente,
            ErroDispositivo::PlataformaNaoSuportada => CodigoErro::PlataformaNaoSuportada,
            #[cfg(any(windows, target_os = "linux"))]
            ErroDispositivo::HostIndisponivel(_)
            | ErroDispositivo::FalhaAoAbrirFluxo { .. }
            | ErroDispositivo::FalhaAoListar(_) => CodigoErro::Dispositivo,
            ErroDispositivo::NenhumaConfiguracaoCompativel { .. }
            | ErroDispositivo::DispositivoNaoEncontrado { .. } => CodigoErro::Dispositivo,
        };
        Self::novo(codigo, &erro)
    }
}

impl From<ErroPreset> for ErroComando {
    fn from(erro: ErroPreset) -> Self {
        let codigo = match erro {
            ErroPreset::SomenteLeitura { .. } => CodigoErro::PresetSomenteLeitura,
            ErroPreset::NaoEncontrado { .. } => CodigoErro::PresetNaoEncontrado,
            ErroPreset::Serializacao(_)
            | ErroPreset::Io { .. }
            | ErroPreset::VersaoFutura { .. }
            | ErroPreset::NomeInvalido { .. }
            | ErroPreset::IdInvalido
            | ErroPreset::ValorInvalido { .. } => CodigoErro::Preset,
        };
        Self::novo(codigo, &erro)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erros_de_dominio_viram_codigos_estaveis() {
        let cabo = ErroComando::from(ErroDispositivo::CaboVirtualAusente);
        assert_eq!(cabo.codigo, CodigoErro::CaboVirtualAusente);
        let esperado = if cfg!(target_os = "linux") {
            "pactl"
        } else {
            "VB-Cable"
        };
        assert!(cabo.mensagem.contains(esperado));
        let leitura = ErroComando::from(ErroPreset::SomenteLeitura {
            nome: "Padrão".to_owned(),
        });
        assert_eq!(leitura.codigo, CodigoErro::PresetSomenteLeitura);
        let fila = ErroComando::from(ErroMotor::FilaDeComandosCheia);
        assert_eq!(fila.codigo, CodigoErro::Motor);
    }

    #[test]
    fn serializa_com_codigo_em_snake_case() {
        let erro = ErroComando {
            codigo: CodigoErro::PresetNaoEncontrado,
            mensagem: "x".to_owned(),
        };
        let json = serde_json::to_string(&erro).unwrap();
        assert_eq!(json, r#"{"codigo":"preset_nao_encontrado","mensagem":"x"}"#);
    }
}
