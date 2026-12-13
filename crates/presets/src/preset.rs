//! O preset completo: identidade, datas e a configuração de cada efeito na ordem da cadeia.

use std::fmt::{Display, Formatter, Result as ResultadoFmt};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::efeitos::compressor::ConfigCompressor;
use crate::efeitos::eq::{ConfigDeEsser, ConfigEq};
use crate::efeitos::filtros::{ConfigNotch, ConfigPassaAlta};
use crate::efeitos::ganho::ConfigGanho;
use crate::efeitos::gate::ConfigGate;
use crate::efeitos::limiter::ConfigLimiter;
use crate::efeitos::ruido::ConfigSupressaoRuido;
use crate::erro::ErroPreset;

/// Versão atual do formato dos arquivos de preset.
pub const VERSAO_SCHEMA_ATUAL: u32 = 2;
/// Tamanho máximo do nome, em caracteres.
pub const NOME_MAXIMO: usize = 60;

/// Identificador estável de um preset (UUID). Também é o nome do arquivo, por isso só aceita
/// UUIDs: nunca `..`, `/` ou `\`.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PresetId(String);

impl PresetId {
    /// Gera um id novo e aleatório.
    #[must_use]
    pub fn novo() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// O id como texto.
    #[must_use]
    pub fn como_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for PresetId {
    type Error = ErroPreset;

    fn try_from(texto: String) -> Result<Self, Self::Error> {
        Uuid::parse_str(&texto)
            .map(|uuid| Self(uuid.hyphenated().to_string()))
            .map_err(|_invalido| ErroPreset::IdInvalido)
    }
}

impl TryFrom<&str> for PresetId {
    type Error = ErroPreset;

    fn try_from(texto: &str) -> Result<Self, Self::Error> {
        Self::try_from(texto.to_owned())
    }
}

impl From<PresetId> for String {
    fn from(id: PresetId) -> Self {
        id.0
    }
}

impl Display for PresetId {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        formatador.write_str(&self.0)
    }
}

/// A configuração de cada efeito, na ordem da cadeia. Campos ausentes usam o padrão.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EfeitosPreset {
    /// Ganho antes de tudo.
    pub ganho_entrada: ConfigGanho,
    /// Passa-alta contra ronco.
    pub passa_alta: ConfigPassaAlta,
    /// Notch contra zumbido.
    pub notch: ConfigNotch,
    /// Supressão de ruído por IA.
    pub supressao_ruido: ConfigSupressaoRuido,
    /// Noise gate.
    pub gate: ConfigGate,
    /// Equalizador de 6 bandas.
    pub eq: ConfigEq,
    /// De-esser.
    pub de_esser: ConfigDeEsser,
    /// Compressor.
    pub compressor: ConfigCompressor,
    /// Ganho antes do limiter.
    pub ganho_saida: ConfigGanho,
    /// Limiter de segurança (sempre ligado).
    pub limiter: ConfigLimiter,
}

/// Um preset salvo.
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    /// Versão do formato (ver [`crate::migracao`]).
    pub versao: u32,
    /// Identificador estável.
    pub id: PresetId,
    /// Nome exibido (1 a 60 caracteres).
    pub nome: String,
    /// Criação, em milissegundos desde 1970 (0 nos presets de fábrica).
    #[serde(default)]
    pub criado_em_ms: u64,
    /// Última alteração, em milissegundos desde 1970.
    #[serde(default)]
    pub alterado_em_ms: u64,
    /// Bypass geral ao carregar.
    #[serde(default)]
    pub bypass_geral: bool,
    /// Configuração dos efeitos.
    #[serde(default)]
    pub efeitos: EfeitosPreset,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            versao: VERSAO_SCHEMA_ATUAL,
            id: PresetId::novo(),
            nome: String::from("Padrão"),
            criado_em_ms: 0,
            alterado_em_ms: 0,
            bypass_geral: false,
            efeitos: EfeitosPreset::default(),
        }
    }
}

impl Preset {
    /// Preset novo com os efeitos padrão, id novo e datas de agora.
    #[must_use]
    pub fn novo(nome: &str) -> Self {
        let agora = agora_ms();
        Self {
            nome: nome.to_owned(),
            criado_em_ms: agora,
            alterado_em_ms: agora,
            ..Self::default()
        }
    }

    /// Confere o nome e que todos os números são finitos.
    ///
    /// # Errors
    ///
    /// [`ErroPreset::NomeInvalido`] ou [`ErroPreset::ValorInvalido`].
    pub fn validar(&self) -> Result<(), ErroPreset> {
        validar_nome(&self.nome)?;
        for (campo, valor) in numeros(&self.efeitos) {
            if !valor.is_finite() {
                return Err(ErroPreset::ValorInvalido { campo });
            }
        }
        Ok(())
    }
}

/// Confere o nome de um preset.
///
/// # Errors
///
/// [`ErroPreset::NomeInvalido`] se vazio, só espaços ou com mais de 60 caracteres.
pub fn validar_nome(nome: &str) -> Result<(), ErroPreset> {
    let tamanho = nome.trim().chars().count();
    if tamanho == 0 || nome.chars().count() > NOME_MAXIMO {
        return Err(ErroPreset::NomeInvalido {
            maximo: NOME_MAXIMO,
        });
    }
    Ok(())
}

/// Momento atual em milissegundos desde 1970 (0 se o relógio estiver antes disso).
#[must_use]
pub fn agora_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duracao| {
            u64::try_from(duracao.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Todos os números do preset, com o nome do campo (para a validação).
fn numeros(efeitos: &EfeitosPreset) -> Vec<(&'static str, f32)> {
    let mut lista = vec![
        ("ganho_entrada.ganho_db", efeitos.ganho_entrada.ganho_db),
        ("passa_alta.frequencia_hz", efeitos.passa_alta.frequencia_hz),
        ("supressao_ruido.forca_db", efeitos.supressao_ruido.forca_db),
        ("gate.limiar_db", efeitos.gate.limiar_db),
        ("gate.atenuacao_db", efeitos.gate.atenuacao_db),
        ("gate.ataque_ms", efeitos.gate.ataque_ms),
        ("gate.hold_ms", efeitos.gate.hold_ms),
        ("gate.release_ms", efeitos.gate.release_ms),
        ("gate.lookahead_ms", efeitos.gate.lookahead_ms),
        ("de_esser.frequencia_hz", efeitos.de_esser.frequencia_hz),
        ("de_esser.limiar_db", efeitos.de_esser.limiar_db),
        (
            "de_esser.reducao_maxima_db",
            efeitos.de_esser.reducao_maxima_db,
        ),
        ("compressor.limiar_db", efeitos.compressor.limiar_db),
        ("compressor.razao", efeitos.compressor.razao),
        ("compressor.joelho_db", efeitos.compressor.joelho_db),
        ("compressor.ataque_ms", efeitos.compressor.ataque_ms),
        ("compressor.release_ms", efeitos.compressor.release_ms),
        (
            "compressor.ganho_compensacao_db",
            efeitos.compressor.ganho_compensacao_db,
        ),
        ("ganho_saida.ganho_db", efeitos.ganho_saida.ganho_db),
        ("limiter.teto_db", efeitos.limiter.teto_db),
        ("limiter.release_ms", efeitos.limiter.release_ms),
    ];
    for banda in &efeitos.eq.bandas {
        lista.push(("eq.bandas.frequencia_hz", banda.frequencia_hz));
        lista.push(("eq.bandas.ganho_db", banda.ganho_db));
        lista.push(("eq.bandas.q", banda.q));
    }
    lista
}
