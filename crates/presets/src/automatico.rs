//! Salvamento automático do preset ativo, com *debounce*.
//!
//! Cada ajuste chama [`SalvamentoAutomatico::registrar`]; um timer do app chama
//! [`SalvamentoAutomatico::talvez_salvar`] (ex.: a cada 250 ms) e o preset só vai para o disco
//! 1 s depois do último ajuste. O relógio é passado de fora, para os testes controlarem o tempo.

use std::time::{Duration, Instant};

use crate::armazenamento::Armazenamento;
use crate::erro::ErroPreset;
use crate::preset::Preset;

/// Espera padrão depois do último ajuste.
pub const ATRASO_PADRAO: Duration = Duration::from_secs(1);

/// Alterações pendentes do preset ativo.
#[derive(Debug, Clone)]
pub struct SalvamentoAutomatico {
    atraso: Duration,
    pendente: Option<(Preset, Instant)>,
}

impl Default for SalvamentoAutomatico {
    fn default() -> Self {
        Self::new(ATRASO_PADRAO)
    }
}

impl SalvamentoAutomatico {
    /// Cria com o atraso dado.
    #[must_use]
    pub fn new(atraso: Duration) -> Self {
        Self {
            atraso,
            pendente: None,
        }
    }

    /// Registra o estado atual do preset ativo (substitui o pendente e reinicia a espera).
    pub fn registrar(&mut self, preset: Preset, agora: Instant) {
        self.pendente = Some((preset, agora));
    }

    /// Indica se há alterações ainda não salvas (o "alterado" da interface).
    #[must_use]
    pub fn alterado(&self) -> bool {
        self.pendente.is_some()
    }

    /// Salva se a espera passou. Devolve o preset salvo (que pode ser uma cópia nova, se o
    /// ativo era de fábrica: ele passa a ser o ativo).
    ///
    /// # Errors
    ///
    /// Disco ou validação; o pendente é mantido para tentar de novo.
    pub fn talvez_salvar(
        &mut self,
        armazenamento: &Armazenamento,
        agora: Instant,
    ) -> Result<Option<Preset>, ErroPreset> {
        match &self.pendente {
            Some((_, quando)) if agora.duration_since(*quando) >= self.atraso => {
                self.salvar_agora(armazenamento)
            }
            Some(_) | None => Ok(None),
        }
    }

    /// Salva já o que estiver pendente (ao fechar o app ou trocar de preset).
    ///
    /// # Errors
    ///
    /// Disco ou validação; o pendente é mantido.
    pub fn salvar_agora(
        &mut self,
        armazenamento: &Armazenamento,
    ) -> Result<Option<Preset>, ErroPreset> {
        let Some((preset, _)) = &self.pendente else {
            return Ok(None);
        };
        let salvo = armazenamento.salvar_alteracoes(preset)?;
        self.pendente = None;
        Ok(Some(salvo))
    }
}
