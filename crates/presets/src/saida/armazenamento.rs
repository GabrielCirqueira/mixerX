use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::armazenamento::{OrigemPreset, ResumoPreset};
use crate::automatico::ATRASO_PADRAO;
use crate::erro::ErroPreset;
use crate::preset::{agora_ms, validar_nome, PresetId, NOME_MAXIMO};
use crate::saida::efeitos::{PresetSaida, VERSAO_PRESET_SAIDA};
use crate::saida::fabrica::{
    e_saida_de_fabrica, ler_preset_saida, preset_saida_de_fabrica, preset_saida_padrao,
    presets_saida_de_fabrica,
};

pub const EXTENSAO_EXPORTACAO_SAIDA: &str = "mixerx-audio.json";
const PASTA_PRESETS_SAIDA: &str = "presets_saida";

#[derive(Debug, Clone)]
pub struct ArmazenamentoSaida {
    raiz: PathBuf,
}

impl ArmazenamentoSaida {
    pub fn abrir(raiz: impl Into<PathBuf>) -> Result<Self, ErroPreset> {
        let armazenamento = Self { raiz: raiz.into() };
        let pasta = armazenamento.pasta_presets();
        fs::create_dir_all(&pasta).map_err(|origem| ErroPreset::Io {
            caminho: pasta,
            origem,
        })?;
        Ok(armazenamento)
    }

    pub fn listar(&self) -> Result<Vec<ResumoPreset>, ErroPreset> {
        let mut lista: Vec<ResumoPreset> = presets_saida_de_fabrica()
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

    pub fn carregar(&self, id: &PresetId) -> Result<PresetSaida, ErroPreset> {
        if let Some(preset) = preset_saida_de_fabrica(id) {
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
    pub fn carregar_ou_padrao(&self, id: &PresetId) -> (PresetSaida, Option<ErroPreset>) {
        match self.carregar(id) {
            Ok(preset) => (preset, None),
            Err(erro) => (preset_saida_padrao(), Some(erro)),
        }
    }

    pub fn salvar(&self, preset: &PresetSaida) -> Result<PresetSaida, ErroPreset> {
        if e_saida_de_fabrica(&preset.id) {
            return Err(ErroPreset::SomenteLeitura {
                nome: preset.nome.clone(),
            });
        }
        let mut salvo = preset.clone();
        salvo.versao = VERSAO_PRESET_SAIDA;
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

    pub fn salvar_alteracoes(&self, preset: &PresetSaida) -> Result<PresetSaida, ErroPreset> {
        if e_saida_de_fabrica(&preset.id) {
            return self.salvar_como(preset, &nome_derivado(&preset.nome, " (personalizado)"));
        }
        self.salvar(preset)
    }

    pub fn salvar_como(&self, preset: &PresetSaida, nome: &str) -> Result<PresetSaida, ErroPreset> {
        validar_nome(nome)?;
        let mut copia = preset.clone();
        copia.id = PresetId::novo();
        nome.trim().clone_into(&mut copia.nome);
        copia.criado_em_ms = 0;
        self.salvar(&copia)
    }

    pub fn renomear(&self, id: &PresetId, nome: &str) -> Result<PresetSaida, ErroPreset> {
        validar_nome(nome)?;
        let mut preset = self.carregar(id)?;
        nome.trim().clone_into(&mut preset.nome);
        self.salvar(&preset)
    }

    pub fn duplicar(&self, id: &PresetId) -> Result<PresetSaida, ErroPreset> {
        let preset = self.carregar(id)?;
        self.salvar_como(&preset, &nome_derivado(&preset.nome, " (cópia)"))
    }

    pub fn apagar(&self, id: &PresetId) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        if e_saida_de_fabrica(id) {
            return Err(ErroPreset::SomenteLeitura { nome: preset.nome });
        }
        let caminho = self.caminho_preset(id);
        fs::remove_file(&caminho).map_err(|origem| ErroPreset::Io { caminho, origem })
    }

    pub fn importar(&self, caminho: &Path) -> Result<PresetSaida, ErroPreset> {
        let preset = ler_arquivo(caminho)?;
        self.salvar_como(&preset, &preset.nome)
    }

    pub fn exportar(&self, id: &PresetId, destino: &Path) -> Result<(), ErroPreset> {
        let preset = self.carregar(id)?;
        escrever_atomico(destino, &serde_json::to_string_pretty(&preset)?)
    }

    fn pasta_presets(&self) -> PathBuf {
        self.raiz.join(PASTA_PRESETS_SAIDA)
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

#[derive(Debug, Clone)]
pub struct SalvamentoAutomaticoSaida {
    atraso: Duration,
    pendente: Option<(PresetSaida, Instant)>,
}

impl Default for SalvamentoAutomaticoSaida {
    fn default() -> Self {
        Self {
            atraso: ATRASO_PADRAO,
            pendente: None,
        }
    }
}

impl SalvamentoAutomaticoSaida {
    pub fn registrar(&mut self, preset: PresetSaida, agora: Instant) {
        self.pendente = Some((preset, agora));
    }

    #[must_use]
    pub fn alterado(&self) -> bool {
        self.pendente.is_some()
    }

    pub fn talvez_salvar(
        &mut self,
        armazenamento: &ArmazenamentoSaida,
        agora: Instant,
    ) -> Result<Option<PresetSaida>, ErroPreset> {
        match &self.pendente {
            Some((_, quando)) if agora.duration_since(*quando) >= self.atraso => {
                self.salvar_agora(armazenamento)
            }
            Some(_) | None => Ok(None),
        }
    }

    pub fn salvar_agora(
        &mut self,
        armazenamento: &ArmazenamentoSaida,
    ) -> Result<Option<PresetSaida>, ErroPreset> {
        let Some((preset, _)) = &self.pendente else {
            return Ok(None);
        };
        let salvo = armazenamento.salvar_alteracoes(preset)?;
        self.pendente = None;
        Ok(Some(salvo))
    }
}

fn resumo(preset: &PresetSaida, origem: OrigemPreset) -> ResumoPreset {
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

fn ler_arquivo(caminho: &Path) -> Result<PresetSaida, ErroPreset> {
    let texto = fs::read_to_string(caminho).map_err(|origem| ErroPreset::Io {
        caminho: caminho.to_path_buf(),
        origem,
    })?;
    ler_preset_saida(&texto)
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
