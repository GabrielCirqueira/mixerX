//! Consulta ao host WASAPI do `cpal` (só compila no Windows).

use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{Device, Host, HostId, SampleFormat, SupportedStreamConfigRange};
use tracing::debug;

use crate::erro::ErroDispositivo;
use crate::listagem::{
    resolver_ids, FaixaConfiguracao, FormatoAmostra, InfoDispositivo, TipoDispositivo,
};

/// Abre o host WASAPI explicitamente (nunca o "padrão" do `cpal`).
pub(crate) fn host() -> Result<Host, ErroDispositivo> {
    cpal::host_from_id(HostId::Wasapi).map_err(ErroDispositivo::HostIndisponivel)
}

/// Dados brutos de um dispositivo antes de resolver o id estável.
struct Bruto {
    id_sistema: Option<String>,
    nome: String,
    padrao: bool,
    capacidades: Vec<FaixaConfiguracao>,
}

/// Lista os dispositivos de uma direção com suas capacidades.
pub(crate) fn listar(tipo: TipoDispositivo) -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    let host = host()?;
    let (dispositivos, padrao) = match tipo {
        TipoDispositivo::Entrada => (host.input_devices(), host.default_input_device()),
        TipoDispositivo::Saida => (host.output_devices(), host.default_output_device()),
    };
    let brutos: Vec<Bruto> = dispositivos
        .map_err(ErroDispositivo::FalhaAoListar)?
        .filter_map(|dispositivo| descrever(&dispositivo, tipo, padrao.as_ref()))
        .collect();
    let ids = resolver_ids(
        brutos
            .iter()
            .map(|bruto| (bruto.id_sistema.clone(), bruto.nome.as_str())),
    );
    Ok(brutos
        .into_iter()
        .zip(ids)
        .map(|(bruto, id)| {
            InfoDispositivo::new(id, bruto.nome, tipo, bruto.padrao, bruto.capacidades)
        })
        .collect())
}

/// Descreve um dispositivo; devolve `None` se ele sumir durante a consulta.
fn descrever(
    dispositivo: &Device,
    tipo: TipoDispositivo,
    padrao: Option<&Device>,
) -> Option<Bruto> {
    let nome = match dispositivo.description() {
        Ok(descricao) => descricao.name().to_owned(),
        Err(erro) => {
            debug!(erro = %erro, "dispositivo.listar.ignorado");
            return None;
        }
    };
    let faixas: Vec<SupportedStreamConfigRange> = match tipo {
        TipoDispositivo::Entrada => dispositivo.supported_input_configs().map(Iterator::collect),
        TipoDispositivo::Saida => dispositivo
            .supported_output_configs()
            .map(Iterator::collect),
    }
    .unwrap_or_else(|erro| {
        debug!(dispositivo = %nome, erro = %erro, "dispositivo.configuracoes.indisponiveis");
        Vec::new()
    });
    Some(Bruto {
        id_sistema: dispositivo.id().ok().map(|id| id.to_string()),
        padrao: padrao == Some(dispositivo),
        capacidades: faixas.iter().filter_map(faixa_de).collect(),
        nome,
    })
}

fn faixa_de(faixa: &SupportedStreamConfigRange) -> Option<FaixaConfiguracao> {
    Some(FaixaConfiguracao {
        canais: faixa.channels(),
        taxa_minima_hz: faixa.min_sample_rate(),
        taxa_maxima_hz: faixa.max_sample_rate(),
        formato: formato_de(faixa.sample_format())?,
    })
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "SampleFormat é non_exhaustive no cpal; os demais formatos não são suportados"
)]
fn formato_de(formato: SampleFormat) -> Option<FormatoAmostra> {
    match formato {
        SampleFormat::F32 => Some(FormatoAmostra::F32),
        SampleFormat::I32 => Some(FormatoAmostra::I32),
        SampleFormat::I16 => Some(FormatoAmostra::I16),
        SampleFormat::U16 => Some(FormatoAmostra::U16),
        SampleFormat::U8 => Some(FormatoAmostra::U8),
        _ => None,
    }
}
