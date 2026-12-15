use std::time::{Duration, Instant};

use crate::armazenamento::Armazenamento;
use crate::erro::ErroPreset;
use crate::preset::Preset;

pub const ATRASO_PADRAO: Duration = Duration::from_secs(1);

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
    #[must_use]
    pub fn new(atraso: Duration) -> Self {
        Self {
            atraso,
            pendente: None,
        }
    }

    pub fn registrar(&mut self, preset: Preset, agora: Instant) {
        self.pendente = Some((preset, agora));
    }

    #[must_use]
    pub fn alterado(&self) -> bool {
        self.pendente.is_some()
    }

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
