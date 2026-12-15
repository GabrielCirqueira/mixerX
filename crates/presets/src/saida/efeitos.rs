use serde::{Deserialize, Serialize};

use crate::efeitos::eq::{ConfigBandaEq, TipoBandaConfig};
use crate::efeitos::ganho::ConfigGanho;
use crate::erro::ErroPreset;
use crate::preset::{agora_ms, validar_nome, PresetId};

pub const VERSAO_PRESET_SAIDA: u32 = 1;
pub const QUANTIDADE_BANDAS_EQ_SAIDA: usize = 10;
pub const FREQUENCIAS_EQ_SAIDA_HZ: [f32; QUANTIDADE_BANDAS_EQ_SAIDA] = [
    31.0, 63.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigGravesSaida {
    pub ativo: bool,
    pub ganho_db: f32,
    pub frequencia_hz: f32,
    pub pegada_pct: f32,
    pub corte_sub_grave: bool,
}

impl Default for ConfigGravesSaida {
    fn default() -> Self {
        Self {
            ativo: true,
            ganho_db: 0.0,
            frequencia_hz: 85.0,
            pegada_pct: 0.0,
            corte_sub_grave: true,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigAgudosSaida {
    pub ativo: bool,
    pub ganho_db: f32,
    pub frequencia_hz: f32,
}

impl Default for ConfigAgudosSaida {
    fn default() -> Self {
        Self {
            ativo: true,
            ganho_db: 0.0,
            frequencia_hz: 6_500.0,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigEqSaida {
    pub ativo: bool,
    pub bandas: [ConfigBandaEq; QUANTIDADE_BANDAS_EQ_SAIDA],
}

impl Default for ConfigEqSaida {
    fn default() -> Self {
        Self {
            ativo: true,
            bandas: FREQUENCIAS_EQ_SAIDA_HZ.map(|frequencia_hz| ConfigBandaEq {
                ativa: true,
                tipo: TipoBandaConfig::Sino,
                frequencia_hz,
                ganho_db: 0.0,
                q: 1.1,
            }),
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigCompressorSaida {
    pub ativo: bool,
    pub limiar_db: f32,
    pub razao: f32,
    pub ataque_ms: f32,
    pub release_ms: f32,
    pub compensacao_db: f32,
}

impl Default for ConfigCompressorSaida {
    fn default() -> Self {
        Self {
            ativo: false,
            limiar_db: -18.0,
            razao: 3.0,
            ataque_ms: 8.0,
            release_ms: 160.0,
            compensacao_db: 2.0,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoEstouradoConfig {
    #[default]
    Quente,
    Agressivo,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigEstouradoSaida {
    pub ativo: bool,
    pub modo: ModoEstouradoConfig,
    pub drive_db: f32,
    pub mistura_pct: f32,
    pub teto_db: f32,
}

impl Default for ConfigEstouradoSaida {
    fn default() -> Self {
        Self {
            ativo: false,
            modo: ModoEstouradoConfig::Quente,
            drive_db: 12.0,
            mistura_pct: 100.0,
            teto_db: -1.0,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigEspacialSaida {
    pub ativo: bool,
    pub largura_pct: f32,
    pub balanco_pct: f32,
}

impl Default for ConfigEspacialSaida {
    fn default() -> Self {
        Self {
            ativo: true,
            largura_pct: 100.0,
            balanco_pct: 0.0,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigLimiterSaida {
    pub ativo: bool,
    pub teto_db: f32,
    pub release_ms: f32,
}

impl Default for ConfigLimiterSaida {
    fn default() -> Self {
        Self {
            ativo: true,
            teto_db: -0.5,
            release_ms: 60.0,
        }
    }
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EfeitosSaida {
    pub volume_extra: ConfigGanho,
    pub graves: ConfigGravesSaida,
    pub agudos: ConfigAgudosSaida,
    pub eq: ConfigEqSaida,
    pub compressor: ConfigCompressorSaida,
    pub estourado: ConfigEstouradoSaida,
    pub espacial: ConfigEspacialSaida,
    pub volume_mestre: ConfigGanho,
    pub limiter: ConfigLimiterSaida,
}

#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetSaida {
    pub versao: u32,
    pub id: PresetId,
    pub nome: String,
    #[serde(default)]
    pub criado_em_ms: u64,
    #[serde(default)]
    pub alterado_em_ms: u64,
    #[serde(default)]
    pub bypass_geral: bool,
    #[serde(default)]
    pub efeitos: EfeitosSaida,
}

impl Default for PresetSaida {
    fn default() -> Self {
        Self {
            versao: VERSAO_PRESET_SAIDA,
            id: PresetId::novo(),
            nome: String::from("Padrão"),
            criado_em_ms: 0,
            alterado_em_ms: 0,
            bypass_geral: false,
            efeitos: EfeitosSaida::default(),
        }
    }
}

impl PresetSaida {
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

    pub fn validar(&self) -> Result<(), ErroPreset> {
        validar_nome(&self.nome)?;
        for (campo, valor) in numeros_saida(&self.efeitos) {
            if !valor.is_finite() {
                return Err(ErroPreset::ValorInvalido { campo });
            }
        }
        Ok(())
    }
}

fn numeros_saida(efeitos: &EfeitosSaida) -> Vec<(&'static str, f32)> {
    let mut lista = vec![
        ("volume_extra.ganho_db", efeitos.volume_extra.ganho_db),
        ("graves.ganho_db", efeitos.graves.ganho_db),
        ("graves.frequencia_hz", efeitos.graves.frequencia_hz),
        ("graves.pegada_pct", efeitos.graves.pegada_pct),
        ("agudos.ganho_db", efeitos.agudos.ganho_db),
        ("agudos.frequencia_hz", efeitos.agudos.frequencia_hz),
        ("compressor.limiar_db", efeitos.compressor.limiar_db),
        ("compressor.razao", efeitos.compressor.razao),
        ("compressor.ataque_ms", efeitos.compressor.ataque_ms),
        ("compressor.release_ms", efeitos.compressor.release_ms),
        (
            "compressor.compensacao_db",
            efeitos.compressor.compensacao_db,
        ),
        ("estourado.drive_db", efeitos.estourado.drive_db),
        ("estourado.mistura_pct", efeitos.estourado.mistura_pct),
        ("estourado.teto_db", efeitos.estourado.teto_db),
        ("espacial.largura_pct", efeitos.espacial.largura_pct),
        ("espacial.balanco_pct", efeitos.espacial.balanco_pct),
        ("volume_mestre.ganho_db", efeitos.volume_mestre.ganho_db),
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
