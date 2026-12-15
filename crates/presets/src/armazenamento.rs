use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::configuracao::ConfiguracaoApp;
use crate::erro::ErroPreset;
use crate::fabrica::{e_de_fabrica, preset_de_fabrica, preset_padrao, presets_de_fabrica};
use crate::migracao::ler_preset;
use crate::preset::{agora_ms, validar_nome, Preset, PresetId, NOME_MAXIMO, VERSAO_SCHEMA_ATUAL};

pub const EXTENSAO_EXPORTACAO: &str = "mixerx.json";
const PASTA_PRESETS: &str = "presets";
const ARQUIVO_CONFIGURACAO: &str = "configuracao.json";

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigemPreset {
    Fabrica,
    Usuario,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumoPreset {
    pub id: PresetId,
    pub nome: String,
    pub origem: OrigemPreset,
    pub alterado_em_ms: u64,
}

#[derive(Debug, Clone)]
pub struct Armazenamento {
    raiz: PathBuf,
}

impl Armazenamento {
    pub fn abrir(raiz: impl Into<PathBuf>) -> Result<Self, ErroPreset> {
        let armazenamento = Self { raiz: raiz.into() };
        let pasta = armazenamento.pasta_presets();
        fs::create_dir_all(&pasta).map_err(|origem| ErroPreset::Io {
            caminho: pasta,
            origem,
        })?;
        Ok(armazenamento)
    }

    #[must_use]
    pub fn raiz(&self) -> &Path {
        &self.raiz
    }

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

    #[must_use]
    pub fn carregar_ou_padrao(&self, id: &PresetId) -> (Preset, Option<ErroPreset>) {
        match self.carregar(id) {
            Ok(preset) => (preset, None),
            Err(erro) => (preset_padrao(), Some(erro)),
        }
    }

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

    pub fn salvar_alteracoes(&self, preset: &Preset) -> Result<Preset, ErroPreset> {
        if e_de_fabrica(&preset.id) {
            return self.salvar_como(preset, &nome_derivado(&preset.nome, " (personalizado)"));
        }
        self.salvar(preset)
    }

    pub fn salvar_como(&self, preset: &Preset, nome: &str) -> Result<Preset, ErroPreset> {
        validar_nome(nome)?;
        let mut copia = preset.clone();
        copia.id = PresetId::novo();
        nome.trim().clone_into(&mut copia.nome);
        copia.criado_em_ms = 0;
        self.salvar(&copia)
    }

    pub fn renomear(&self, id: &PresetId, nome: &str) -> Result<Preset, ErroPreset> {
        validar_nome(nome)?;
        let mut preset = self.carregar(id)?;
        nome.trim().clone_into(&mut preset.nome);
        self.salvar(&preset)
    }

    pub fn duplicar(&self, id: &PresetId) -> Result<Preset, ErroPreset> {
        let preset = self.carregar(id)?;
        self.salvar_como(&preset, &nome_derivado(&preset.nome, " (cópia)"))
    }

    pub fn apagar(&self, id: &PresetId) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        if e_de_fabrica(id) {
            return Err(ErroPreset::SomenteLeitura { nome: preset.nome });
        }
        let caminho = self.caminho_preset(id);
        fs::remove_file(&caminho).map_err(|origem| ErroPreset::Io { caminho, origem })
    }

    pub fn importar(&self, caminho: &Path) -> Result<Preset, ErroPreset> {
        let preset = ler_arquivo(caminho)?;
        self.salvar_como(&preset, &preset.nome)
    }

    pub fn exportar(&self, id: &PresetId, destino: &Path) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        escrever_atomico(destino, &serde_json::to_string_pretty(&preset)?)
    }

    pub fn carregar_configuracao(&self) -> Result<ConfiguracaoApp, ErroPreset> {
        let caminho = self.raiz.join(ARQUIVO_CONFIGURACAO);
        match fs::read_to_string(&caminho) {
            Ok(texto) => Ok(serde_json::from_str(&texto)?),
            Err(origem) if origem.kind() == ErrorKind::NotFound => Ok(ConfiguracaoApp::default()),
            Err(origem) => Err(ErroPreset::Io { caminho, origem }),
        }
    }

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
