//! Parâmetros contínuos compartilhados entre a thread de controle e a de áudio, sem lock.
//!
//! Cada parâmetro é um `AtomicF32` tipado pela unidade: o controle só grava tipos
//! validados (`Decibeis`, `Hertz`, `Milissegundos`, `GanhoLinear`) e o áudio lê uma vez
//! por bloco e entrega o valor a um [`dsp::ParametroSuavizado`].
//!
//! Leitura e escrita usam `Ordering::Relaxed`: cada parâmetro é independente, nenhum
//! deles publica outros dados, e o áudio só precisa ver o valor novo "logo", não numa
//! ordem específica em relação a outros parâmetros.

use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use atomic_float::AtomicF32;
use dsp::dinamica::limiter::{RELEASE_PADRAO_MS, TETO_PADRAO_DB};
use dsp::{Decibeis, GanhoLinear, Hertz, Milissegundos};

/// Unidade que pode morar num `AtomicF32`.
pub trait ValorAtomico: Copy + Debug {
    /// Representação numérica gravada no atômico.
    fn para_f32(self) -> f32;
    /// Reconstrói a unidade; `None` se o número não for válido para ela.
    fn de_f32(valor: f32) -> Option<Self>;
}

impl ValorAtomico for Decibeis {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for GanhoLinear {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for Hertz {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for Milissegundos {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

/// Um parâmetro contínuo tipado pela unidade.
#[derive(Debug)]
pub struct ParametroAtomico<T> {
    valor: AtomicF32,
    padrao: T,
    _unidade: PhantomData<T>,
}

impl<T: ValorAtomico> ParametroAtomico<T> {
    /// Cria o parâmetro com o valor padrão.
    #[must_use]
    pub fn new(padrao: T) -> Self {
        Self {
            valor: AtomicF32::new(padrao.para_f32()),
            padrao,
            _unidade: PhantomData,
        }
    }

    /// Grava um novo valor (thread de controle).
    pub fn definir(&self, valor: T) {
        self.valor.store(valor.para_f32(), Ordering::Relaxed);
    }

    /// Lê o valor atual (qualquer thread; não aloca).
    #[must_use]
    pub fn ler(&self) -> T {
        T::de_f32(self.valor.load(Ordering::Relaxed)).unwrap_or(self.padrao)
    }

    /// Valor padrão (para o duplo clique na interface).
    #[must_use]
    pub fn padrao(&self) -> T {
        self.padrao
    }

    /// Volta ao valor padrão.
    pub fn restaurar_padrao(&self) {
        self.definir(self.padrao);
    }
}

/// Teto e release do limiter.
#[derive(Debug)]
pub struct ParametrosLimiter {
    teto: ParametroAtomico<Decibeis>,
    release: ParametroAtomico<Milissegundos>,
}

impl Default for ParametrosLimiter {
    fn default() -> Self {
        Self {
            teto: ParametroAtomico::new(
                Decibeis::try_from(TETO_PADRAO_DB).unwrap_or(Decibeis::ZERO),
            ),
            release: ParametroAtomico::new(
                Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
            ),
        }
    }
}

impl ParametrosLimiter {
    /// Nível máximo de saída.
    #[must_use]
    pub fn teto(&self) -> &ParametroAtomico<Decibeis> {
        &self.teto
    }

    /// Tempo de recuperação depois de um pico.
    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }
}

/// Todos os parâmetros contínuos da cadeia. Cada efeito recebe um `Arc` da sua parte.
#[derive(Debug, Clone)]
pub struct ParametrosAtomicos {
    ganho_entrada: Arc<ParametroAtomico<Decibeis>>,
    ganho_saida: Arc<ParametroAtomico<Decibeis>>,
    limiter: Arc<ParametrosLimiter>,
}

impl Default for ParametrosAtomicos {
    fn default() -> Self {
        Self {
            ganho_entrada: Arc::new(ParametroAtomico::new(Decibeis::ZERO)),
            ganho_saida: Arc::new(ParametroAtomico::new(Decibeis::ZERO)),
            limiter: Arc::new(ParametrosLimiter::default()),
        }
    }
}

impl ParametrosAtomicos {
    /// Ganho aplicado antes de toda a cadeia.
    #[must_use]
    pub fn ganho_entrada(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_entrada
    }

    /// Ganho aplicado antes do limiter.
    #[must_use]
    pub fn ganho_saida(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_saida
    }

    /// Teto e release do limiter.
    #[must_use]
    pub fn limiter(&self) -> &Arc<ParametrosLimiter> {
        &self.limiter
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[test]
    fn valor_gravado_no_controle_e_lido_no_audio() {
        let parametros = Arc::new(ParametrosAtomicos::default());
        let controle = Arc::clone(&parametros);
        thread::spawn(move || {
            controle
                .ganho_entrada()
                .definir(Decibeis::try_from(-12.5).unwrap());
        })
        .join()
        .unwrap();
        assert!((parametros.ganho_entrada().ler().valor() + 12.5).abs() < f32::EPSILON);
        parametros.ganho_entrada().restaurar_padrao();
        assert!(parametros.ganho_entrada().ler().valor().abs() < f32::EPSILON);
    }

    #[test]
    fn cada_unidade_faz_ida_e_volta() {
        let hertz = ParametroAtomico::new(Hertz::try_from(80.0).unwrap());
        hertz.definir(Hertz::try_from(120.0).unwrap());
        assert!((hertz.ler().valor() - 120.0).abs() < f32::EPSILON);
        let tempo = ParametroAtomico::new(Milissegundos::try_from(5.0).unwrap());
        assert!((tempo.ler().valor() - 5.0).abs() < f32::EPSILON);
        let ganho = ParametroAtomico::new(GanhoLinear::UNITARIO);
        assert!((ganho.ler().valor() - 1.0).abs() < f32::EPSILON);
    }
}
