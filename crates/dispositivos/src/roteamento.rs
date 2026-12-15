//! Desvio automático do som do sistema para o mixer dos fones.

#[cfg(target_os = "linux")]
use crate::cabo_linux::{desviar_som_do_sistema, devolver_som_do_sistema};

/// Desvio ativo: guarda de onde o som veio para devolvê-lo ao desfazer.
#[derive(Debug)]
pub struct DesvioSistema {
    #[cfg(target_os = "linux")]
    anterior: Option<String>,
}

/// Manda o som do sistema (e dos programas já abertos) para a saída virtual do MixerX.
///
/// Só o Linux faz isso sozinho; no Windows a escolha da saída padrão é do usuário.
#[must_use]
pub fn desviar_sistema() -> Option<DesvioSistema> {
    #[cfg(target_os = "linux")]
    return Some(DesvioSistema {
        anterior: desviar_som_do_sistema(),
    });
    #[cfg(not(target_os = "linux"))]
    None
}

impl DesvioSistema {
    /// Devolve o som à saída que o sistema usava antes.
    #[cfg_attr(
        not(target_os = "linux"),
        allow(clippy::unused_self, reason = "só o Linux desvia o som sozinho")
    )]
    pub fn desfazer(self) {
        #[cfg(target_os = "linux")]
        if let Some(anterior) = self.anterior {
            devolver_som_do_sistema(&anterior);
        }
    }
}
