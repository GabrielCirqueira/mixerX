//! Presets e configuração em disco, com escrita atômica.
//!
//! Estrutura da pasta (no Windows, `%APPDATA%\MixerX\`, resolvida pelo app e passada aqui):
//!
//! ```text
//! MixerX/
//! ├── configuracao.json
//! └── presets/
//!     └── <uuid>.json
//! ```
//!
//! Toda escrita grava `<arquivo>.tmp`, força para o disco e renomeia por cima do original:
//! se o PC desligar no meio, sobra o arquivo antigo inteiro (ou o `.tmp`), nunca um meio-arquivo.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::configuracao::ConfiguracaoApp;
use crate::erro::ErroPreset;
use crate::fabrica::{e_de_fabrica, preset_de_fabrica, preset_padrao, presets_de_fabrica};
use crate::migracao::ler_preset;
use crate::preset::{agora_ms, validar_nome, Preset, PresetId, NOME_MAXIMO, VERSAO_SCHEMA_ATUAL};

/// Extensão dos arquivos exportados.
pub const EXTENSAO_EXPORTACAO: &str = "mixerx.json";
const PASTA_PRESETS: &str = "presets";
const ARQUIVO_CONFIGURACAO: &str = "configuracao.json";

/// De onde vem um preset da lista.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigemPreset {
    /// Embutido no app, somente leitura.
    Fabrica,
    /// Salvo pelo usuário.
    Usuario,
}

/// Item da lista de presets.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumoPreset {
    /// Id do preset.
    pub id: PresetId,
    /// Nome exibido.
    pub nome: String,
    /// Fábrica ou usuário.
    pub origem: OrigemPreset,
    /// Última alteração (ms desde 1970).
    pub alterado_em_ms: u64,
}

/// Acesso à pasta de dados do `MixerX`.
#[derive(Debug, Clone)]
pub struct Armazenamento {
    raiz: PathBuf,
}

impl Armazenamento {
    /// Abre (e cria, se preciso) a pasta de dados.
    ///
    /// # Errors
    ///
    /// [`ErroPreset::Io`] se a pasta não puder ser criada.
    pub fn abrir(raiz: impl Into<PathBuf>) -> Result<Self, ErroPreset> {
        let armazenamento = Self { raiz: raiz.into() };
        let pasta = armazenamento.pasta_presets();
        fs::create_dir_all(&pasta).map_err(|origem| ErroPreset::Io {
            caminho: pasta,
            origem,
        })?;
        Ok(armazenamento)
    }

    /// Pasta raiz.
    #[must_use]
    pub fn raiz(&self) -> &Path {
        &self.raiz
    }

    /// Presets de fábrica (na ordem fixa) e depois os do usuário (por nome). Arquivos
    /// ilegíveis ficam de fora da lista, sem derrubar nada.
    ///
    /// # Errors
    ///
    /// [`ErroPreset::Io`] se a pasta de presets não puder ser lida.
    pub fn listar(&self) -> Result<Vec<ResumoPreset>, ErroPreset> {
        let mut lista: Vec<ResumoPreset> = presets_de_fabrica()
            .into_iter()
            .map(|preset| resumo(&preset, OrigemPreset::Fabrica))
            .collect();
        let mut usuario: Vec<ResumoPreset> = self
            .arquivos_de_preset()?
            .iter()
            .filter_map(|caminho| ler_arquivo(caminho).ok())
            .map(|preset| resumo(&preset, OrigemPreset::Usuario))
            .collect();
        usuario.sort_by_key(|item| item.nome.to_lowercase());
        lista.append(&mut usuario);
        Ok(lista)
    }

    /// Carrega um preset (de fábrica ou do usuário), migrando se for antigo.
    ///
    /// # Errors
    ///
    /// [`ErroPreset::NaoEncontrado`], arquivo corrompido ou versão futura.
    pub fn carregar(&self, id: &PresetId) -> Result<Preset, ErroPreset> {
        if let Some(preset) = preset_de_fabrica(id) {
            return Ok(preset);
        }
        ler_arquivo(&self.caminho_preset(id)).map_err(|erro| {
            if let ErroPreset::Io { ref origem, .. } = erro {
                if origem.kind() == ErrorKind::NotFound {
                    return ErroPreset::NaoEncontrado { id: id.to_string() };
                }
            }
            erro
        })
    }

    /// Carrega o preset; se falhar, devolve o "Padrão" e o erro (para avisar na interface).
    #[must_use]
    pub fn carregar_ou_padrao(&self, id: &PresetId) -> (Preset, Option<ErroPreset>) {
        match self.carregar(id) {
            Ok(preset) => (preset, None),
            Err(erro) => (preset_padrao(), Some(erro)),
        }
    }

    /// Salva um preset do usuário (cria ou substitui) e atualiza a data de alteração.
    ///
    /// # Errors
    ///
    /// [`ErroPreset::SomenteLeitura`] para presets de fábrica, validação ou disco.
    pub fn salvar(&self, preset: &Preset) -> Result<Preset, ErroPreset> {
        if e_de_fabrica(&preset.id) {
            return Err(ErroPreset::SomenteLeitura {
                nome: preset.nome.clone(),
            });
        }
        let mut salvo = preset.clone();
        salvo.versao = VERSAO_SCHEMA_ATUAL;
        salvo.alterado_em_ms = agora_ms();
        if salvo.criado_em_ms == 0 {
            salvo.criado_em_ms = salvo.alterado_em_ms;
        }
        salvo.validar()?;
        escrever_atomico(
            &self.caminho_preset(&salvo.id),
            &serde_json::to_string_pretty(&salvo)?,
        )?;
        Ok(salvo)
    }

    /// Salva as alterações; se o preset for de fábrica, cria uma cópia do usuário
    /// ("Nome (personalizado)") e devolve a cópia, que passa a ser o preset ativo.
    ///
    /// # Errors
    ///
    /// Validação ou disco.
    pub fn salvar_alteracoes(&self, preset: &Preset) -> Result<Preset, ErroPreset> {
        if e_de_fabrica(&preset.id) {
            return self.salvar_como(preset, &nome_derivado(&preset.nome, " (personalizado)"));
        }
        self.salvar(preset)
    }

    /// Salva uma cópia com outro nome e id novo.
    ///
    /// # Errors
    ///
    /// Nome inválido ou disco.
    pub fn salvar_como(&self, preset: &Preset, nome: &str) -> Result<Preset, ErroPreset> {
        validar_nome(nome)?;
        let mut copia = preset.clone();
        copia.id = PresetId::novo();
        nome.trim().clone_into(&mut copia.nome);
        copia.criado_em_ms = 0;
        self.salvar(&copia)
    }

    /// Renomeia um preset do usuário.
    ///
    /// # Errors
    ///
    /// Fábrica, não encontrado, nome inválido ou disco.
    pub fn renomear(&self, id: &PresetId, nome: &str) -> Result<Preset, ErroPreset> {
        validar_nome(nome)?;
        let mut preset = self.carregar(id)?;
        nome.trim().clone_into(&mut preset.nome);
        self.salvar(&preset)
    }

    /// Duplica qualquer preset (inclusive de fábrica) como preset do usuário "Nome (cópia)".
    ///
    /// # Errors
    ///
    /// Não encontrado ou disco.
    pub fn duplicar(&self, id: &PresetId) -> Result<Preset, ErroPreset> {
        let preset = self.carregar(id)?;
        self.salvar_como(&preset, &nome_derivado(&preset.nome, " (cópia)"))
    }

    /// Apaga um preset do usuário (a confirmação fica na interface).
    ///
    /// # Errors
    ///
    /// Fábrica, não encontrado ou disco.
    pub fn apagar(&self, id: &PresetId) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        if e_de_fabrica(id) {
            return Err(ErroPreset::SomenteLeitura { nome: preset.nome });
        }
        let caminho = self.caminho_preset(id);
        fs::remove_file(&caminho).map_err(|origem| ErroPreset::Io { caminho, origem })
    }

    /// Importa um arquivo `.mixerx.json` (de qualquer versão conhecida) como preset novo
    /// do usuário (id novo, para nunca sobrescrever um existente).
    ///
    /// # Errors
    ///
    /// Arquivo ilegível, inválido ou versão futura.
    pub fn importar(&self, caminho: &Path) -> Result<Preset, ErroPreset> {
        let preset = ler_arquivo(caminho)?;
        self.salvar_como(&preset, &preset.nome)
    }

    /// Exporta um preset para o arquivo escolhido pelo usuário.
    ///
    /// # Errors
    ///
    /// Não encontrado ou disco.
    pub fn exportar(&self, id: &PresetId, destino: &Path) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        escrever_atomico(destino, &serde_json::to_string_pretty(&preset)?)
    }

    /// Lê `configuracao.json`; sem arquivo, devolve o padrão.
    ///
    /// # Errors
    ///
    /// Arquivo corrompido ou disco (o app então usa o padrão e avisa).
    pub fn carregar_configuracao(&self) -> Result<ConfiguracaoApp, ErroPreset> {
        let caminho = self.raiz.join(ARQUIVO_CONFIGURACAO);
        match fs::read_to_string(&caminho) {
            Ok(texto) => Ok(serde_json::from_str(&texto)?),
            Err(origem) if origem.kind() == ErrorKind::NotFound => Ok(ConfiguracaoApp::default()),
            Err(origem) => Err(ErroPreset::Io { caminho, origem }),
        }
    }

    /// Grava `configuracao.json` de forma atômica.
    ///
    /// # Errors
    ///
    /// Disco.
    pub fn salvar_configuracao(&self, configuracao: &ConfiguracaoApp) -> Result<(), ErroPreset> {
        escrever_atomico(
            &self.raiz.join(ARQUIVO_CONFIGURACAO),
            &serde_json::to_string_pretty(configuracao)?,
        )
    }

    fn pasta_presets(&self) -> PathBuf {
        self.raiz.join(PASTA_PRESETS)
    }

    fn caminho_preset(&self, id: &PresetId) -> PathBuf {
        self.pasta_presets().join(format!("{id}.json"))
    }

    fn arquivos_de_preset(&self) -> Result<Vec<PathBuf>, ErroPreset> {
        let pasta = self.pasta_presets();
        let entradas = fs::read_dir(&pasta).map_err(|origem| ErroPreset::Io {
            caminho: pasta,
            origem,
        })?;
        Ok(entradas
            .filter_map(Result::ok)
            .map(|entrada| entrada.path())
            .filter(|caminho| {
                caminho
                    .extension()
                    .is_some_and(|extensao| extensao == "json")
            })
            .collect())
    }
}

fn resumo(preset: &Preset, origem: OrigemPreset) -> ResumoPreset {
    ResumoPreset {
        id: preset.id.clone(),
        nome: preset.nome.clone(),
        origem,
        alterado_em_ms: preset.alterado_em_ms,
    }
}

/// "Nome" + sufixo, cortando o nome para caber no limite.
fn nome_derivado(nome: &str, sufixo: &str) -> String {
    let espaco = NOME_MAXIMO.saturating_sub(sufixo.chars().count());
    let base: String = nome.trim().chars().take(espaco).collect();
    format!("{base}{sufixo}")
}

fn ler_arquivo(caminho: &Path) -> Result<Preset, ErroPreset> {
    let texto = fs::read_to_string(caminho).map_err(|origem| ErroPreset::Io {
        caminho: caminho.to_path_buf(),
        origem,
    })?;
    ler_preset(&texto)
}

/// Grava `conteudo` em `destino` via arquivo temporário + `rename`.
fn escrever_atomico(destino: &Path, conteudo: &str) -> Result<(), ErroPreset> {
    let temporario = destino.with_extension("tmp");
    let erro_io = |origem| ErroPreset::Io {
        caminho: destino.to_path_buf(),
        origem,
    };
    let mut arquivo = File::create(&temporario).map_err(erro_io)?;
    arquivo.write_all(conteudo.as_bytes()).map_err(erro_io)?;
    arquivo.sync_all().map_err(erro_io)?;
    drop(arquivo);
    fs::rename(&temporario, destino).map_err(erro_io)
}
