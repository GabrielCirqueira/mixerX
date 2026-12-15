//! Sessão de perfis do mixer dos fones: perfil vigente, edição e salvamento automático.

use std::path::Path;
use std::time::Instant;

use presets::{
    e_saida_de_fabrica, preset_saida_padrao, ArmazenamentoSaida, EfeitosSaida, ErroPreset,
    OrigemPreset, PresetId, PresetSaida, ResumoPreset, SalvamentoAutomaticoSaida,
};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Perfil vigente dos fones com a origem e se há alteração ainda não salva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PresetSaidaAtual {
    /// Perfil com todos os efeitos.
    pub preset: PresetSaida,
    /// De fábrica (somente leitura) ou do usuário.
    pub origem: OrigemPreset,
    /// Há ajuste esperando o salvamento automático.
    pub alterado: bool,
}

/// Perfil vigente e seu armazenamento em disco.
#[derive(Debug)]
pub struct SessaoSaida {
    armazenamento: ArmazenamentoSaida,
    atual: PresetSaida,
    automatico: SalvamentoAutomaticoSaida,
}

impl SessaoSaida {
    /// Abre a sessão no perfil lembrado, ou no padrão se ele não existir mais.
    #[must_use]
    pub fn abrir(armazenamento: ArmazenamentoSaida, ativo: Option<&PresetId>) -> Self {
        let atual = ativo.map_or_else(preset_saida_padrao, |id| {
            armazenamento.carregar_ou_padrao(id).0
        });
        Self {
            armazenamento,
            atual,
            automatico: SalvamentoAutomaticoSaida::default(),
        }
    }

    /// Armazenamento em disco dos perfis.
    #[must_use]
    pub fn armazenamento(&self) -> &ArmazenamentoSaida {
        &self.armazenamento
    }

    /// Perfil vigente.
    #[must_use]
    pub fn preset(&self) -> &PresetSaida {
        &self.atual
    }

    /// Perfil vigente para a interface.
    #[must_use]
    pub fn atual(&self) -> PresetSaidaAtual {
        PresetSaidaAtual {
            preset: self.atual.clone(),
            origem: origem(&self.atual.id),
            alterado: self.automatico.alterado(),
        }
    }

    /// Lista perfis de fábrica e do usuário.
    ///
    /// # Erros
    ///
    /// Falha se a pasta de perfis não puder ser lida.
    pub fn listar(&self) -> Result<Vec<ResumoPreset>, ErroPreset> {
        self.armazenamento.listar()
    }

    /// Troca de perfil salvando antes o que estava pendente.
    ///
    /// # Erros
    ///
    /// Falha se o perfil não existir ou o pendente não puder ser salvo.
    pub fn trocar(&mut self, id: &PresetId) -> Result<&PresetSaida, ErroPreset> {
        let novo = self.armazenamento.carregar(id)?;
        self.salvar_pendente()?;
        self.atual = novo;
        Ok(&self.atual)
    }

    /// Substitui todos os efeitos do perfil vigente e agenda o salvamento.
    pub fn ajustar(&mut self, efeitos: EfeitosSaida, agora: Instant) -> &PresetSaida {
        self.atual.efeitos = efeitos;
        self.automatico.registrar(self.atual.clone(), agora);
        &self.atual
    }

    /// Liga ou desliga todos os efeitos de uma vez.
    pub fn definir_bypass(&mut self, bypass: bool, agora: Instant) -> &PresetSaida {
        self.atual.bypass_geral = bypass;
        self.automatico.registrar(self.atual.clone(), agora);
        &self.atual
    }

    /// Salva o pendente se o tempo de espera passou. Devolve `true` se o perfil vigente mudou de id ou nome.
    ///
    /// # Erros
    ///
    /// Falha se a escrita em disco falhar.
    pub fn tique(&mut self, agora: Instant) -> Result<bool, ErroPreset> {
        let salvo = self.automatico.talvez_salvar(&self.armazenamento, agora)?;
        Ok(self.adotar(salvo))
    }

    /// Salva agora o que estiver pendente.
    ///
    /// # Erros
    ///
    /// Falha se a escrita em disco falhar.
    pub fn salvar_pendente(&mut self) -> Result<bool, ErroPreset> {
        let salvo = self.automatico.salvar_agora(&self.armazenamento)?;
        Ok(self.adotar(salvo))
    }

    fn adotar(&mut self, salvo: Option<PresetSaida>) -> bool {
        let Some(salvo) = salvo else {
            return false;
        };
        let mudou = salvo.id != self.atual.id || salvo.nome != self.atual.nome;
        self.atual.id = salvo.id;
        self.atual.nome = salvo.nome;
        self.atual.criado_em_ms = salvo.criado_em_ms;
        self.atual.alterado_em_ms = salvo.alterado_em_ms;
        mudou
    }

    /// Salva o perfil vigente com um nome novo e passa a usá-lo.
    ///
    /// # Erros
    ///
    /// Falha se o nome for inválido ou a escrita falhar.
    pub fn salvar_como(&mut self, nome: &str) -> Result<&PresetSaida, ErroPreset> {
        let novo = self.armazenamento.salvar_como(&self.atual, nome)?;
        self.automatico = SalvamentoAutomaticoSaida::default();
        self.atual = novo;
        Ok(&self.atual)
    }

    /// Renomeia um perfil do usuário.
    ///
    /// # Erros
    ///
    /// Falha se o perfil for de fábrica, não existir ou o nome for inválido.
    pub fn renomear(&mut self, id: &PresetId, nome: &str) -> Result<PresetSaida, ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        let renomeado = self.armazenamento.renomear(id, nome)?;
        if *id == self.atual.id {
            renomeado.nome.clone_into(&mut self.atual.nome);
        }
        Ok(renomeado)
    }

    /// Cria uma cópia editável do perfil.
    ///
    /// # Erros
    ///
    /// Falha se o perfil não existir ou a cópia não puder ser gravada.
    pub fn duplicar(&mut self, id: &PresetId) -> Result<PresetSaida, ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        self.armazenamento.duplicar(id)
    }

    /// Apaga um perfil do usuário. Devolve `true` se era o vigente (volta ao padrão).
    ///
    /// # Erros
    ///
    /// Falha se o perfil for de fábrica ou não puder ser removido.
    pub fn apagar(&mut self, id: &PresetId) -> Result<bool, ErroPreset> {
        self.armazenamento.apagar(id)?;
        if *id == self.atual.id {
            self.automatico = SalvamentoAutomaticoSaida::default();
            self.atual = preset_saida_padrao();
            return Ok(true);
        }
        Ok(false)
    }

    /// Importa um perfil de um arquivo exportado.
    ///
    /// # Erros
    ///
    /// Falha se o arquivo for ilegível ou inválido.
    pub fn importar(&self, caminho: &Path) -> Result<PresetSaida, ErroPreset> {
        self.armazenamento.importar(caminho)
    }

    /// Exporta um perfil para um arquivo.
    ///
    /// # Erros
    ///
    /// Falha se o perfil não existir ou o arquivo não puder ser escrito.
    pub fn exportar(&mut self, id: &PresetId, destino: &Path) -> Result<(), ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        self.armazenamento.exportar(id, destino)
    }
}

fn origem(id: &PresetId) -> OrigemPreset {
    if e_saida_de_fabrica(id) {
        OrigemPreset::Fabrica
    } else {
        OrigemPreset::Usuario
    }
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::*;

    fn sessao() -> (tempfile::TempDir, SessaoSaida) {
        let pasta = tempfile::tempdir().unwrap();
        let armazenamento = ArmazenamentoSaida::abrir(pasta.path()).unwrap();
        (pasta, SessaoSaida::abrir(armazenamento, None))
    }

    #[test]
    fn ajustar_o_padrao_salva_uma_copia_editada_e_passa_a_usala() {
        let (_pasta, mut sessao) = sessao();
        let inicio = Instant::now();
        let mut efeitos = sessao.preset().efeitos;
        efeitos.volume_extra.ganho_db = 9.0;
        sessao.ajustar(efeitos, inicio);
        assert!(sessao.atual().alterado);
        assert!(!sessao.tique(inicio + Duration::from_millis(500)).unwrap());
        assert!(sessao.tique(inicio + Duration::from_millis(1_100)).unwrap());
        let atual = sessao.atual();
        assert_eq!(atual.origem, OrigemPreset::Usuario);
        assert!(!atual.alterado);
        assert!((atual.preset.efeitos.volume_extra.ganho_db - 9.0).abs() < f32::EPSILON);
    }

    #[test]
    fn salvar_como_e_apagar_o_ativo_volta_ao_padrao() {
        let (_pasta, mut sessao) = sessao();
        let meu = sessao.salvar_como("Meu som").unwrap().id.clone();
        assert_eq!(sessao.atual().origem, OrigemPreset::Usuario);
        assert!(sessao.apagar(&meu).unwrap());
        assert_eq!(sessao.preset().id, preset_saida_padrao().id);
    }
}
