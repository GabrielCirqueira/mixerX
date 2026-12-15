use serde::{Deserialize, Serialize};

use crate::erro::ErroDispositivo;
use crate::listagem::{FaixaConfiguracao, FormatoAmostra, InfoDispositivo, TipoDispositivo};
#[cfg(windows)]
use crate::nativo::configuracao_fonte_sistema;

const TAXA_PREFERIDA_HZ: u32 = 48_000;
const TAXAS_PADRAO_HZ: [u32; 2] = [48_000, 44_100];
const CUSTO_TAXA_PADRAO: u64 = 1;
const CUSTO_TAXA_ARBITRARIA: u64 = 2;
const ORDEM_FORMATOS: [FormatoAmostra; 5] = [
    FormatoAmostra::F32,
    FormatoAmostra::I32,
    FormatoAmostra::I16,
    FormatoAmostra::U16,
    FormatoAmostra::U8,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferencia {
    pub taxa_hz: u32,
    pub canais: u16,
}

impl Preferencia {
    pub const ENTRADA: Self = Self {
        taxa_hz: TAXA_PREFERIDA_HZ,
        canais: 1,
    };

    pub const SAIDA: Self = Self {
        taxa_hz: TAXA_PREFERIDA_HZ,
        canais: 2,
    };

    #[must_use]
    pub const fn para(tipo: TipoDispositivo) -> Self {
        match tipo {
            TipoDispositivo::Entrada => Self::ENTRADA,
            TipoDispositivo::Saida => Self::SAIDA,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConfiguracaoEscolhida {
    pub taxa_hz: u32,
    pub canais: u16,
    pub formato: FormatoAmostra,
}

pub fn escolher_configuracao(
    dispositivo: &InfoDispositivo,
    preferencia: Preferencia,
) -> Result<ConfiguracaoEscolhida, ErroDispositivo> {
    dispositivo
        .capacidades
        .iter()
        .filter_map(|faixa| candidata(faixa, preferencia))
        .min_by_key(|(custo, _)| *custo)
        .map(|(_, configuracao)| configuracao)
        .ok_or_else(|| ErroDispositivo::NenhumaConfiguracaoCompativel {
            nome: dispositivo.nome.clone(),
        })
}

pub fn escolher_configuracao_fonte_sistema(
    dispositivo: &InfoDispositivo,
) -> Result<ConfiguracaoEscolhida, ErroDispositivo> {
    #[cfg(windows)]
    {
        configuracao_fonte_sistema(&dispositivo.id)
    }
    #[cfg(not(windows))]
    {
        escolher_configuracao(dispositivo, Preferencia::SAIDA)
    }
}

fn candidata(
    faixa: &FaixaConfiguracao,
    preferencia: Preferencia,
) -> Option<((u64, usize, u16), ConfiguracaoEscolhida)> {
    if faixa.canais == 0 || faixa.taxa_minima_hz == 0 || faixa.taxa_minima_hz > faixa.taxa_maxima_hz
    {
        return None;
    }
    let (custo_taxa, taxa_hz) = melhor_taxa(faixa, preferencia.taxa_hz);
    let custo_formato = ORDEM_FORMATOS
        .iter()
        .position(|&formato| formato == faixa.formato)?;
    let custo_canais = faixa.canais.abs_diff(preferencia.canais);
    let configuracao = ConfiguracaoEscolhida {
        taxa_hz,
        canais: faixa.canais,
        formato: faixa.formato,
    };
    Some(((custo_taxa, custo_formato, custo_canais), configuracao))
}

fn melhor_taxa(faixa: &FaixaConfiguracao, preferida_hz: u32) -> (u64, u32) {
    if faixa.aceita_taxa(preferida_hz) {
        return (0, preferida_hz);
    }
    if let Some(padrao) = TAXAS_PADRAO_HZ
        .into_iter()
        .find(|&taxa| faixa.aceita_taxa(taxa))
    {
        return (CUSTO_TAXA_PADRAO, padrao);
    }
    let mais_proxima = preferida_hz.clamp(faixa.taxa_minima_hz, faixa.taxa_maxima_hz);
    let distancia = u64::from(mais_proxima.abs_diff(preferida_hz));
    (CUSTO_TAXA_ARBITRARIA + distancia, mais_proxima)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listagem::IdDispositivo;

    fn faixa(canais: u16, minima: u32, maxima: u32, formato: FormatoAmostra) -> FaixaConfiguracao {
        FaixaConfiguracao {
            canais,
            taxa_minima_hz: minima,
            taxa_maxima_hz: maxima,
            formato,
        }
    }

    fn dispositivo(capacidades: Vec<FaixaConfiguracao>) -> InfoDispositivo {
        InfoDispositivo::new(
            IdDispositivo::new("teste"),
            "Teste".to_owned(),
            TipoDispositivo::Entrada,
            false,
            capacidades,
        )
    }

    fn escolher(
        capacidades: Vec<FaixaConfiguracao>,
        preferencia: Preferencia,
    ) -> ConfiguracaoEscolhida {
        escolher_configuracao(&dispositivo(capacidades), preferencia).unwrap()
    }

    #[test]
    fn prefere_48khz_f32_mono_na_entrada() {
        let escolhida = escolher(
            vec![
                faixa(2, 48_000, 48_000, FormatoAmostra::F32),
                faixa(1, 44_100, 44_100, FormatoAmostra::F32),
                faixa(1, 48_000, 48_000, FormatoAmostra::I16),
                faixa(1, 48_000, 48_000, FormatoAmostra::F32),
            ],
            Preferencia::ENTRADA,
        );
        assert_eq!(
            escolhida,
            ConfiguracaoEscolhida {
                taxa_hz: 48_000,
                canais: 1,
                formato: FormatoAmostra::F32
            }
        );
    }

    #[test]
    fn mic_so_estereo_usa_estereo_para_downmix() {
        let escolhida = escolher(
            vec![
                faixa(2, 48_000, 48_000, FormatoAmostra::F32),
                faixa(4, 48_000, 48_000, FormatoAmostra::F32),
            ],
            Preferencia::ENTRADA,
        );
        assert_eq!(escolhida.canais, 2);
    }

    #[test]
    fn taxa_vem_antes_do_formato() {
        let escolhida = escolher(
            vec![
                faixa(1, 44_100, 44_100, FormatoAmostra::F32),
                faixa(1, 48_000, 48_000, FormatoAmostra::I16),
            ],
            Preferencia::ENTRADA,
        );
        assert_eq!(
            (escolhida.taxa_hz, escolhida.formato),
            (48_000, FormatoAmostra::I16)
        );
    }

    #[test]
    fn mic_de_44_1khz_e_aceito() {
        let escolhida = escolher(
            vec![faixa(1, 44_100, 44_100, FormatoAmostra::I16)],
            Preferencia::ENTRADA,
        );
        assert_eq!(escolhida.taxa_hz, 44_100);
    }

    #[test]
    fn faixa_continua_usa_a_taxa_preferida() {
        let escolhida = escolher(
            vec![faixa(2, 8_000, 192_000, FormatoAmostra::F32)],
            Preferencia::SAIDA,
        );
        assert_eq!((escolhida.taxa_hz, escolhida.canais), (48_000, 2));
    }

    #[test]
    fn taxa_arbitraria_cai_na_mais_proxima() {
        let escolhida = escolher(
            vec![
                faixa(1, 16_000, 16_000, FormatoAmostra::F32),
                faixa(1, 96_000, 96_000, FormatoAmostra::F32),
            ],
            Preferencia::ENTRADA,
        );
        assert_eq!(escolhida.taxa_hz, 16_000);
    }

    #[test]
    fn saida_prefere_estereo() {
        let escolhida = escolher(
            vec![
                faixa(1, 48_000, 48_000, FormatoAmostra::F32),
                faixa(2, 48_000, 48_000, FormatoAmostra::F32),
            ],
            Preferencia::SAIDA,
        );
        assert_eq!(escolhida.canais, 2);
    }

    #[test]
    fn sem_faixa_utilizavel_devolve_erro() {
        let erro = escolher_configuracao(
            &dispositivo(vec![faixa(0, 48_000, 48_000, FormatoAmostra::F32)]),
            Preferencia::ENTRADA,
        )
        .unwrap_err();
        assert!(matches!(
            erro,
            ErroDispositivo::NenhumaConfiguracaoCompativel { .. }
        ));
        assert!(escolher_configuracao(&dispositivo(Vec::new()), Preferencia::ENTRADA).is_err());
    }
}
