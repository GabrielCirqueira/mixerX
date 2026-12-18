//! Desvio automático do som do sistema para o mixer dos fones.

#[cfg(target_os = "linux")]
use crate::cabo_linux::{
    aplicar_roteamento_aplicativos as aplicar_linux, desviar_som_do_sistema,
    devolver_som_do_sistema, listar_aplicativos_som as listar_linux, sink_dos_fones,
};

/// Aplicativo com som saindo, para ligar ou desligar o equalizador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AplicativoSom {
    /// Chave estável (binário ou nome).
    pub chave: String,
    /// Nome para a tela.
    pub nome: String,
    /// `true` quando o fluxo não está pausado.
    pub tocando: bool,
}

/// Programas tocando agora. No Windows a lista vem vazia: o roteamento por app é do Linux.
#[must_use]
pub fn listar_aplicativos_som() -> Vec<AplicativoSom> {
    #[cfg(target_os = "linux")]
    {
        listar_linux()
            .into_iter()
            .map(|app| AplicativoSom {
                chave: app.chave,
                nome: app.nome,
                tocando: app.tocando,
            })
            .collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Reparte os fluxos: com equalizador na saída virtual, sem equalizador nos fones.
pub fn aplicar_roteamento_aplicativos(
    id_fones: &str,
    nome_fones: &str,
    sem_equalizador: &[String],
) {
    #[cfg(target_os = "linux")]
    if let Some(sink) = sink_dos_fones(id_fones, nome_fones) {
        aplicar_linux(&sink, sem_equalizador);
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (id_fones, nome_fones, sem_equalizador);
    }
}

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
