//! Conjunto fechado de efeitos da cadeia (*enum dispatch*, sem `Box<dyn>` no caminho real).
//!
//! Cada efeito novo entra como uma variante; o `match` exaustivo obriga a tratá-lo em
//! preparação, processamento, reset, latência e obrigatoriedade. A variante `Teste`
//! existe só com a feature `testes`.

use std::fmt::{Debug, Formatter, Result as ResultadoFmt};

#[cfg(feature = "testes")]
use dsp::Processador;
use dsp::{Amostras, TaxaAmostragem};

use crate::efeitos::compressor::EfeitoCompressor;
use crate::efeitos::eq::{EfeitoDeEsser, EfeitoEqualizador};
use crate::efeitos::filtros::{EfeitoNotch, EfeitoPassaAlta};
use crate::efeitos::ganho::EfeitoGanho;
use crate::efeitos::gate::EfeitoGate;
use crate::efeitos::limiter::EfeitoLimiter;
use crate::efeitos::ruido::EfeitoSupressaoRuido;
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
pub enum Efeito {
    /// Ganho antes de toda a cadeia.
    GanhoEntrada(EfeitoGanho),
    /// Passa-alta contra ronco grave.
    PassaAlta(EfeitoPassaAlta),
    /// Notch contra zumbido da rede elétrica.
    Notch(EfeitoNotch),
    /// Supressão de ruído por IA (DeepFilterNet3 numa thread dedicada).
    SupressaoRuido(EfeitoSupressaoRuido),
    /// Noise gate: silencia entre as falas.
    Gate(EfeitoGate),
    /// Equalizador paramétrico de 6 bandas.
    Equalizador(EfeitoEqualizador),
    /// De-esser: segura os "S" chiados.
    DeEsser(EfeitoDeEsser),
    /// Compressor: deixa o volume da voz uniforme.
    Compressor(EfeitoCompressor),
    /// Ganho antes do limiter.
    GanhoSaida(EfeitoGanho),
    /// Limiter de segurança, sempre o último.
    Limiter(EfeitoLimiter),
    /// Processador arbitrário, usado só pelos testes do motor.
    #[cfg(feature = "testes")]
    Teste(Box<dyn Processador>),
}

impl Debug for Efeito {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        match *self {
            Self::GanhoEntrada(ref efeito) => formatador
                .debug_tuple("GanhoEntrada")
                .field(efeito)
                .finish(),
            Self::GanhoSaida(ref efeito) => {
                formatador.debug_tuple("GanhoSaida").field(efeito).finish()
            }
            Self::Limiter(ref efeito) => formatador.debug_tuple("Limiter").field(efeito).finish(),
            Self::PassaAlta(ref efeito) => {
                formatador.debug_tuple("PassaAlta").field(efeito).finish()
            }
            Self::Notch(ref efeito) => formatador.debug_tuple("Notch").field(efeito).finish(),
            Self::Gate(ref efeito) => formatador.debug_tuple("Gate").field(efeito).finish(),
            Self::Compressor(ref efeito) => {
                formatador.debug_tuple("Compressor").field(efeito).finish()
            }
            Self::Equalizador(ref efeito) => {
                formatador.debug_tuple("Equalizador").field(efeito).finish()
            }
            Self::DeEsser(ref efeito) => formatador.debug_tuple("DeEsser").field(efeito).finish(),
            Self::SupressaoRuido(ref efeito) => formatador
                .debug_tuple("SupressaoRuido")
                .field(efeito)
                .finish(),
            #[cfg(feature = "testes")]
            Self::Teste(_) => formatador.write_str("Efeito::Teste"),
        }
    }
}

impl Efeito {
    /// Aloca buffers e calcula coeficientes (fora da thread de áudio).
    pub fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        match *self {
            Self::GanhoEntrada(ref mut efeito) | Self::GanhoSaida(ref mut efeito) => {
                efeito.preparar(taxa, bloco_maximo);
            }
            Self::Limiter(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::PassaAlta(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::Notch(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::SupressaoRuido(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::Gate(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::Compressor(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::Equalizador(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            Self::DeEsser(ref mut efeito) => efeito.preparar(taxa, bloco_maximo),
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.preparar(taxa, bloco_maximo),
        }
    }

    /// Processa um bloco no lugar (thread de áudio).
    pub fn processar(&mut self, bloco: &mut [f32]) {
        match *self {
            Self::GanhoEntrada(ref mut efeito) | Self::GanhoSaida(ref mut efeito) => {
                efeito.processar(bloco);
            }
            Self::Limiter(ref mut efeito) => efeito.processar(bloco),
            Self::PassaAlta(ref mut efeito) => efeito.processar(bloco),
            Self::Notch(ref mut efeito) => efeito.processar(bloco),
            Self::SupressaoRuido(ref mut efeito) => efeito.processar(bloco),
            Self::Gate(ref mut efeito) => efeito.processar(bloco),
            Self::Compressor(ref mut efeito) => efeito.processar(bloco),
            Self::Equalizador(ref mut efeito) => efeito.processar(bloco),
            Self::DeEsser(ref mut efeito) => efeito.processar(bloco),
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.processar(bloco),
        }
    }

    /// Zera o estado interno.
    pub fn resetar(&mut self) {
        match *self {
            Self::GanhoEntrada(ref mut efeito) | Self::GanhoSaida(ref mut efeito) => {
                efeito.resetar();
            }
            Self::Limiter(ref mut efeito) => efeito.resetar(),
            Self::PassaAlta(ref mut efeito) => efeito.resetar(),
            Self::Notch(ref mut efeito) => efeito.resetar(),
            Self::SupressaoRuido(ref mut efeito) => efeito.resetar(),
            Self::Gate(ref mut efeito) => efeito.resetar(),
            Self::Compressor(ref mut efeito) => efeito.resetar(),
            Self::Equalizador(ref mut efeito) => efeito.resetar(),
            Self::DeEsser(ref mut efeito) => efeito.resetar(),
            #[cfg(feature = "testes")]
            Self::Teste(ref mut processador) => processador.resetar(),
        }
    }

    /// Atraso que o efeito adiciona.
    #[must_use]
    pub fn latencia(&self) -> Amostras {
        match *self {
            Self::GanhoEntrada(_) | Self::GanhoSaida(_) | Self::PassaAlta(_) | Self::Notch(_) => {
                Amostras::ZERO
            }
            Self::Limiter(ref efeito) => efeito.latencia(),
            Self::SupressaoRuido(ref efeito) => efeito.latencia(),
            Self::Gate(ref efeito) => efeito.latencia(),
            Self::Compressor(ref efeito) => efeito.latencia(),
            Self::Equalizador(ref efeito) => efeito.latencia(),
            Self::DeEsser(ref efeito) => efeito.latencia(),
            #[cfg(feature = "testes")]
            Self::Teste(ref processador) => processador.latencia(),
        }
    }

    /// Escreve a redução de ganho atual do efeito (efeitos dinâmicos) na telemetria.
    pub fn registrar_reducao(&self, reducao: &mut ReducaoGanho) {
        match *self {
            Self::Limiter(ref efeito) => reducao.limiter_db = efeito.reducao_db(),
            Self::Gate(ref efeito) => reducao.gate_db = efeito.reducao_db(),
            Self::Compressor(ref efeito) => reducao.compressor_db = efeito.reducao_db(),
            Self::DeEsser(ref efeito) => reducao.de_esser_db = efeito.reducao_db(),
            Self::Equalizador(_)
            | Self::GanhoEntrada(_)
            | Self::GanhoSaida(_)
            | Self::PassaAlta(_)
            | Self::Notch(_)
            | Self::SupressaoRuido(_) => {}
            #[cfg(feature = "testes")]
            Self::Teste(_) => {}
        }
    }

    /// Indica se o efeito sinaliza voz ativa (o gate aberto); `None` se não detecta voz.
    #[must_use]
    pub fn voz_ativa(&self) -> Option<bool> {
        match *self {
            Self::Gate(ref efeito) => Some(efeito.aberto()),
            Self::Compressor(_)
            | Self::Equalizador(_)
            | Self::DeEsser(_)
            | Self::GanhoEntrada(_)
            | Self::GanhoSaida(_)
            | Self::Limiter(_)
            | Self::PassaAlta(_)
            | Self::Notch(_)
            | Self::SupressaoRuido(_) => None,
            #[cfg(feature = "testes")]
            Self::Teste(_) => None,
        }
    }

    /// Indica se o efeito continua ativo mesmo com o bypass geral (o limiter de segurança).
    #[must_use]
    pub fn e_obrigatorio(&self) -> bool {
        match *self {
            Self::Limiter(_) => true,
            Self::GanhoEntrada(_)
            | Self::GanhoSaida(_)
            | Self::PassaAlta(_)
            | Self::Notch(_)
            | Self::SupressaoRuido(_)
            | Self::Gate(_)
            | Self::Equalizador(_)
            | Self::DeEsser(_)
            | Self::Compressor(_) => false,
            #[cfg(feature = "testes")]
            Self::Teste(_) => false,
        }
    }
}
