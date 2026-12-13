//! Conjunto fechado de efeitos da cadeia (*enum dispatch*, sem `Box<dyn>` no caminho real).
//!
//! Cada efeito novo entra como uma variante; o `match` exaustivo obriga a tratá-lo em
//! preparação, processamento, reset, latência e obrigatoriedade. As variantes reais
//! chegam nos tópicos 7–12. A variante `Teste` existe só com a feature `testes`.

use std::fmt::{Debug, Formatter, Result as ResultadoFmt};

#[cfg(feature = "testes")]
use dsp::Processador;
use dsp::{Amostras, TaxaAmostragem};

use crate::telemetria::ReducaoGanho;

/// Se um efeito participa do processamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Estado {
    /// O efeito processa o áudio.
    Ativo,
    /// O áudio passa pelo efeito sem alteração.
    Ignorado,
}

/// Bypass geral da cadeia: com ele ligado, só os efeitos obrigatórios (limiter) processam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bypass {
    /// A cadeia processa normalmente.
    Desligado,
    /// Áudio cru, exceto pelos efeitos obrigatórios.
    Ligado,
}

/// Um efeito da cadeia. Adicionar um efeito = adicionar uma variante.
#[cfg_attr(
    not(feature = "testes"),
    allow(
        clippy::empty_enums,
        reason = "as variantes reais entram nos tópicos 7–12"
    )
)]
pub enum Efeito {
    /// Processador arbitrário, usado só pelos testes do motor.
    #[cfg(feature = "testes")]
    Teste(Box<dyn Processador>),
}

#[cfg_attr(
    not(feature = "testes"),
    allow(
        unused_variables,
        reason = "sem variantes, o formatador ainda não é usado"
    )
)]
impl Debug for Efeito {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(_) => formatador.write_str("Efeito::Teste"),
        }
    }
}

#[cfg_attr(
    not(feature = "testes"),
    allow(
        unused_variables,
        reason = "sem variantes, os argumentos ainda não são usados"
    )
)]
impl Efeito {
    /// Aloca buffers e calcula coeficientes (fora da thread de áudio).
    pub fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.preparar(taxa, bloco_maximo),
        }
    }

    /// Processa um bloco no lugar (thread de áudio).
    pub fn processar(&mut self, bloco: &mut [f32]) {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.processar(bloco),
        }
    }

    /// Zera o estado interno.
    pub fn resetar(&mut self) {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.resetar(),
        }
    }

    /// Atraso que o efeito adiciona.
    #[must_use]
    pub fn latencia(&self) -> Amostras {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(ref processador) => processador.latencia(),
        }
    }

    /// Escreve a redução de ganho atual do efeito (efeitos dinâmicos) na telemetria.
    #[allow(
        unused_variables,
        reason = "nenhuma variante atual é dinâmica; o limiter do tópico 7 passa a escrever aqui"
    )]
    pub fn registrar_reducao(&self, reducao: &mut ReducaoGanho) {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(_) => {}
        }
    }

    /// Indica se o efeito sinaliza voz ativa (o gate aberto); `None` se não detecta voz.
    #[must_use]
    pub fn voz_ativa(&self) -> Option<bool> {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(_) => None,
        }
    }

    /// Indica se o efeito continua ativo mesmo com o bypass geral (o limiter de segurança).
    #[must_use]
    pub fn e_obrigatorio(&self) -> bool {
        match *self {
            #[cfg(feature = "testes")]
            Self::Teste(_) => false,
        }
    }
}
