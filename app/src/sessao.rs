//! Preset em edição: o que está tocando, se foi alterado e o salvamento automático.

use std::path::Path;
use std::time::Instant;

use presets::fabrica::e_de_fabrica;
use presets::{
    Armazenamento, ConfigCompressor, ConfigDeEsser, ConfigEq, ConfigGanho, ConfigGate,
    ConfigLimiter, ConfigNotch, ConfigPassaAlta, ConfigSupressaoRuido, ErroPreset, OrigemPreset,
    Preset, PresetId, ResumoPreset, SalvamentoAutomatico,
};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Ajuste de um efeito inteiro (a interface manda a configuração completa do efeito).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "efeito", content = "config", rename_all = "snake_case")]
pub enum AjusteEfeito {
    /// Ganho de entrada.
    GanhoEntrada(ConfigGanho),
    /// Passa-alta.
    PassaAlta(ConfigPassaAlta),
    /// Notch de zumbido.
    Notch(ConfigNotch),
    /// Supressão de ruído por IA.
    SupressaoRuido(ConfigSupressaoRuido),
    /// Noise gate.
    Gate(ConfigGate),
    /// Equalizador.
    Eq(ConfigEq),
    /// De-esser.
    DeEsser(ConfigDeEsser),
    /// Compressor.
    Compressor(ConfigCompressor),
    /// Ganho de saída.
    GanhoSaida(ConfigGanho),
    /// Limiter.
    Limiter(ConfigLimiter),
}

impl AjusteEfeito {
    /// Grava o ajuste no preset.
    pub fn aplicar_em(self, preset: &mut Preset) {
        let efeitos = &mut preset.efeitos;
        match self {
            Self::GanhoEntrada(config) => efeitos.ganho_entrada = config,
            Self::PassaAlta(config) => efeitos.passa_alta = config,
            Self::Notch(config) => efeitos.notch = config,
            Self::SupressaoRuido(config) => efeitos.supressao_ruido = config,
            Self::Gate(config) => efeitos.gate = config,
            Self::Eq(config) => efeitos.eq = config,
            Self::DeEsser(config) => efeitos.de_esser = config,
            Self::Compressor(config) => efeitos.compressor = config,
            Self::GanhoSaida(config) => efeitos.ganho_saida = config,
            Self::Limiter(config) => efeitos.limiter = config,
        }
    }
}

/// O preset que está tocando, para a interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PresetAtual {
    /// O preset com os ajustes atuais.
    pub preset: Preset,
    /// Fábrica (somente leitura) ou usuário.
    pub origem: OrigemPreset,
    /// Há ajustes ainda não gravados no disco.
    pub alterado: bool,
}

/// Preset em edição + armazenamento.
#[derive(Debug)]
pub struct SessaoPresets {
    armazenamento: Armazenamento,
    atual: Preset,
    automatico: SalvamentoAutomatico,
}

impl SessaoPresets {
    /// Abre a sessão no preset `ativo` (ou no "Padrão", se ele sumiu ou corrompeu).
    #[must_use]
    pub fn abrir(armazenamento: Armazenamento, ativo: Option<&PresetId>) -> Self {
        let atual = ativo.map_or_else(presets::preset_padrao, |id| {
            armazenamento.carregar_ou_padrao(id).0
        });
        Self {
            armazenamento,
            atual,
            automatico: SalvamentoAutomatico::default(),
        }
    }

    /// Acesso ao disco.
    #[must_use]
    pub fn armazenamento(&self) -> &Armazenamento {
        &self.armazenamento
    }

    /// O preset tocando.
    #[must_use]
    pub fn preset(&self) -> &Preset {
        &self.atual
    }

    /// Resumo para a interface.
    #[must_use]
    pub fn atual(&self) -> PresetAtual {
        PresetAtual {
            preset: self.atual.clone(),
            origem: origem(&self.atual.id),
            alterado: self.automatico.alterado(),
        }
    }

    /// Lista de presets.
    ///
    /// # Errors
    ///
    /// Falha ao ler a pasta.
    pub fn listar(&self) -> Result<Vec<ResumoPreset>, ErroPreset> {
        self.armazenamento.listar()
    }

    /// Troca para outro preset (salva antes o que estava pendente).
    ///
    /// # Errors
    ///
    /// Preset inexistente ou corrompido.
    pub fn trocar(&mut self, id: &PresetId) -> Result<&Preset, ErroPreset> {
        let novo = self.armazenamento.carregar(id)?;
        self.salvar_pendente()?;
        self.atual = novo;
        Ok(&self.atual)
    }

    /// Ajusta um efeito; o disco é atualizado 1 s depois do último ajuste.
    pub fn ajustar(&mut self, ajuste: AjusteEfeito, agora: Instant) -> &Preset {
        ajuste.aplicar_em(&mut self.atual);
        self.automatico.registrar(self.atual.clone(), agora);
        &self.atual
    }

    /// Liga ou desliga o bypass geral (também salvo no preset).
    pub fn definir_bypass(&mut self, bypass: bool, agora: Instant) -> &Preset {
        self.atual.bypass_geral = bypass;
        self.automatico.registrar(self.atual.clone(), agora);
        &self.atual
    }

    /// Salva se o último ajuste tiver mais de 1 s. Devolve `true` se o preset ativo mudou
    /// de identidade (um preset de fábrica alterado vira "Nome (personalizado)").
    ///
    /// # Errors
    ///
    /// Falha ao gravar.
    pub fn tique(&mut self, agora: Instant) -> Result<bool, ErroPreset> {
        let salvo = self.automatico.talvez_salvar(&self.armazenamento, agora)?;
        Ok(self.adotar(salvo))
    }

    /// Grava agora o que estiver pendente (ao trocar de preset e ao sair).
    ///
    /// # Errors
    ///
    /// Falha ao gravar.
    pub fn salvar_pendente(&mut self) -> Result<bool, ErroPreset> {
        let salvo = self.automatico.salvar_agora(&self.armazenamento)?;
        Ok(self.adotar(salvo))
    }

    fn adotar(&mut self, salvo: Option<Preset>) -> bool {
        let Some(salvo) = salvo else {
            return false;
        };
        let mudou = salvo.id != self.atual.id || salvo.nome != self.atual.nome;
        // Mantém os ajustes feitos depois do pedido de gravação; troca só a identidade.
        self.atual.id = salvo.id;
        self.atual.nome = salvo.nome;
        self.atual.criado_em_ms = salvo.criado_em_ms;
        self.atual.alterado_em_ms = salvo.alterado_em_ms;
        mudou
    }

    /// Salva o preset atual com outro nome e passa a usá-lo.
    ///
    /// # Errors
    ///
    /// Nome inválido ou falha ao gravar.
    pub fn salvar_como(&mut self, nome: &str) -> Result<&Preset, ErroPreset> {
        let novo = self.armazenamento.salvar_como(&self.atual, nome)?;
        self.automatico = SalvamentoAutomatico::default();
        self.atual = novo;
        Ok(&self.atual)
    }

    /// Renomeia um preset do usuário.
    ///
    /// # Errors
    ///
    /// Fábrica, inexistente ou nome inválido.
    pub fn renomear(&mut self, id: &PresetId, nome: &str) -> Result<Preset, ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        let renomeado = self.armazenamento.renomear(id, nome)?;
        if *id == self.atual.id {
            renomeado.nome.clone_into(&mut self.atual.nome);
        }
        Ok(renomeado)
    }

    /// Duplica um preset (fábrica ou usuário).
    ///
    /// # Errors
    ///
    /// Inexistente ou falha ao gravar.
    pub fn duplicar(&mut self, id: &PresetId) -> Result<Preset, ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        self.armazenamento.duplicar(id)
    }

    /// Apaga um preset do usuário; se for o ativo, volta para o "Padrão".
    /// Devolve `true` se o preset ativo mudou.
    ///
    /// # Errors
    ///
    /// Fábrica ou falha ao apagar.
    pub fn apagar(&mut self, id: &PresetId) -> Result<bool, ErroPreset> {
        self.armazenamento.apagar(id)?;
        if *id == self.atual.id {
            self.automatico = SalvamentoAutomatico::default();
            self.atual = presets::preset_padrao();
            return Ok(true);
        }
        Ok(false)
    }

    /// Importa um arquivo como preset novo do usuário.
    ///
    /// # Errors
    ///
    /// Arquivo ilegível, corrompido ou de versão futura.
    pub fn importar(&self, caminho: &Path) -> Result<Preset, ErroPreset> {
        self.armazenamento.importar(caminho)
    }

    /// Exporta um preset (o atual é salvo antes).
    ///
    /// # Errors
    ///
    /// Inexistente ou falha ao gravar.
    pub fn exportar(&mut self, id: &PresetId, destino: &Path) -> Result<(), ErroPreset> {
        if *id == self.atual.id {
            self.salvar_pendente()?;
        }
        self.armazenamento.exportar(id, destino)
    }
}

fn origem(id: &PresetId) -> OrigemPreset {
    if e_de_fabrica(id) {
        OrigemPreset::Fabrica
    } else {
        OrigemPreset::Usuario
    }
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::*;

    fn sessao() -> (tempfile::TempDir, SessaoPresets) {
        let pasta = tempfile::tempdir().unwrap();
        let armazenamento = Armazenamento::abrir(pasta.path()).unwrap();
        (pasta, SessaoPresets::abrir(armazenamento, None))
    }

    #[test]
    fn ajustar_o_padrao_salva_uma_copia_editada_e_passa_a_usala() {
        let (_pasta, mut sessao) = sessao();
        let inicio = Instant::now();
        let mut gate = sessao.preset().efeitos.gate;
        gate.limiar_db = -50.0;
        sessao.ajustar(AjusteEfeito::Gate(gate), inicio);
        assert!(sessao.atual().alterado);
        assert!(!sessao.tique(inicio + Duration::from_millis(500)).unwrap());
        assert!(sessao.tique(inicio + Duration::from_millis(1_100)).unwrap());
        let atual = sessao.atual();
        assert_eq!(atual.preset.nome, "Padrão (personalizado)");
        assert_eq!(atual.origem, OrigemPreset::Usuario);
        assert!(!atual.alterado);
        assert!((atual.preset.efeitos.gate.limiar_db + 50.0).abs() < f32::EPSILON);
    }

    #[test]
    fn trocar_salva_o_pendente_e_apagar_o_ativo_volta_ao_padrao() {
        let (_pasta, mut sessao) = sessao();
        let meu = sessao.salvar_como("Meu").unwrap().id.clone();
        sessao.definir_bypass(true, Instant::now());
        let discord = PresetId::try_from("00000000-0000-4000-8000-000000000002").unwrap();
        sessao.trocar(&discord).unwrap();
        assert!(sessao.armazenamento().carregar(&meu).unwrap().bypass_geral);
        sessao.trocar(&meu).unwrap();
        assert!(sessao.apagar(&meu).unwrap());
        assert_eq!(sessao.preset().nome, "Padrão");
    }
}
