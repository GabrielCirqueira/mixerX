//! Consulta ao host nativo do `cpal` e abertura de fluxos.
//!
//! Windows: WASAPI. Linux: PulseAudio (atende também o PipeWire pelo `pipewire-pulse`).

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, ErrorKind, FromSample, Host, HostId, SampleFormat, SizedSample, Stream,
    StreamConfig, SupportedStreamConfigRange,
};
use dasp_sample::ToSample;
use tracing::debug;

use crate::configuracao::ConfiguracaoEscolhida;
use crate::conversao::{espalhar_mono, misturar_para_mono};
use crate::erro::ErroDispositivo;
use crate::fluxo::{FalhaFluxo, QUADROS_MAXIMOS_POR_CHAMADA};
use crate::listagem::{
    resolver_ids, FaixaConfiguracao, FormatoAmostra, IdDispositivo, InfoDispositivo,
    TipoDispositivo,
};

/// Abre o host nativo explicitamente (nunca o "padrão" do `cpal`).
fn host() -> Result<Host, ErroDispositivo> {
    #[cfg(windows)]
    let id = HostId::Wasapi;
    #[cfg(target_os = "linux")]
    let id = HostId::PulseAudio;
    cpal::host_from_id(id).map_err(ErroDispositivo::HostIndisponivel)
}

/// Linux: quadros por período pedidos ao PulseAudio (10 ms a 48 kHz).
///
/// Com o tamanho "padrão" o servidor de som usa buffers de até 2 s: a voz chegaria ao
/// Discord segundos atrasada.
#[cfg(target_os = "linux")]
const QUADROS_POR_PERIODO_LINUX: u32 = 480;

/// Linux: a fonte "monitor" de cada saída (o que toca nela) não é um microfone.
fn e_monitor_de_saida(id_sistema: Option<&str>) -> bool {
    cfg!(target_os = "linux") && id_sistema.is_some_and(|id| id.ends_with(".monitor"))
}

/// Dados brutos de um dispositivo antes de resolver o id estável.
struct Bruto {
    dispositivo: Device,
    id_sistema: Option<String>,
    nome: String,
    padrao: bool,
    capacidades: Vec<FaixaConfiguracao>,
}

/// Enumera os dispositivos de uma direção junto com a descrição de cada um.
fn enumerar(tipo: TipoDispositivo) -> Result<Vec<(Device, InfoDispositivo)>, ErroDispositivo> {
    let host = host()?;
    let (dispositivos, padrao) = match tipo {
        TipoDispositivo::Entrada => (host.input_devices(), host.default_input_device()),
        TipoDispositivo::Saida => (host.output_devices(), host.default_output_device()),
    };
    let brutos: Vec<Bruto> = dispositivos
        .map_err(ErroDispositivo::FalhaAoListar)?
        .filter_map(|dispositivo| descrever(dispositivo, tipo, padrao.as_ref()))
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
            let info = InfoDispositivo::new(id, bruto.nome, tipo, bruto.padrao, bruto.capacidades);
            (bruto.dispositivo, info)
        })
        .collect())
}

/// Lista os dispositivos de uma direção com suas capacidades.
pub(crate) fn listar(tipo: TipoDispositivo) -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Ok(enumerar(tipo)?.into_iter().map(|(_, info)| info).collect())
}

/// Procura o dispositivo pelo id estável.
fn buscar(id: &IdDispositivo, tipo: TipoDispositivo) -> Result<(Device, String), ErroDispositivo> {
    enumerar(tipo)?
        .into_iter()
        .find(|(_, info)| &info.id == id)
        .map(|(dispositivo, info)| (dispositivo, info.nome))
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado { id: id.to_string() })
}

/// Descreve um dispositivo; devolve `None` se ele sumir durante a consulta.
fn descrever(dispositivo: Device, tipo: TipoDispositivo, padrao: Option<&Device>) -> Option<Bruto> {
    let id_sistema = dispositivo.id().ok().map(|id| id.to_string());
    if tipo == TipoDispositivo::Entrada && e_monitor_de_saida(id_sistema.as_deref()) {
        return None;
    }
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
        id_sistema,
        padrao: padrao == Some(&dispositivo),
        capacidades: faixas.iter().filter_map(faixa_de).collect(),
        nome,
        dispositivo,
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

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "ErrorKind é non_exhaustive no cpal; o resto é agrupado em `Outra`"
)]
fn falha_de(tipo: ErrorKind) -> FalhaFluxo {
    match tipo {
        ErrorKind::DeviceNotAvailable | ErrorKind::DeviceChanged | ErrorKind::StreamInvalidated => {
            FalhaFluxo::Desconectado
        }
        ErrorKind::Xrun => FalhaFluxo::PerdaDeAmostras,
        _ => FalhaFluxo::Outra,
    }
}

fn configuracao_cpal(configuracao: ConfiguracaoEscolhida) -> StreamConfig {
    StreamConfig {
        channels: configuracao.canais,
        sample_rate: configuracao.taxa_hz,
        #[cfg(windows)]
        buffer_size: BufferSize::Default,
        #[cfg(target_os = "linux")]
        buffer_size: BufferSize::Fixed(QUADROS_POR_PERIODO_LINUX),
    }
}

/// Abre e inicia o fluxo de captura.
pub(crate) fn abrir_entrada<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_receber: F,
    mut ao_falhar: E,
) -> Result<Stream, ErroDispositivo>
where
    F: FnMut(&[f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    let (dispositivo, nome) = buscar(id, TipoDispositivo::Entrada)?;
    let erro = move |erro: cpal::Error| ao_falhar(falha_de(erro.kind()));
    let resultado = match configuracao.formato {
        FormatoAmostra::F32 => {
            construir_entrada::<f32, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::I32 => {
            construir_entrada::<i32, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::I16 => {
            construir_entrada::<i16, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::U16 => {
            construir_entrada::<u16, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::U8 => {
            construir_entrada::<u8, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
    };
    iniciar(resultado, nome)
}

/// Abre e inicia o fluxo de reprodução.
pub(crate) fn abrir_saida<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_pedir: F,
    mut ao_falhar: E,
) -> Result<Stream, ErroDispositivo>
where
    F: FnMut(&mut [f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    let (dispositivo, nome) = buscar(id, TipoDispositivo::Saida)?;
    let erro = move |erro: cpal::Error| ao_falhar(falha_de(erro.kind()));
    let resultado = match configuracao.formato {
        FormatoAmostra::F32 => {
            construir_saida::<f32, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::I32 => {
            construir_saida::<i32, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::I16 => {
            construir_saida::<i16, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::U16 => {
            construir_saida::<u16, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::U8 => {
            construir_saida::<u8, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
    };
    iniciar(resultado, nome)
}

fn iniciar(
    resultado: Result<Stream, cpal::Error>,
    nome: String,
) -> Result<Stream, ErroDispositivo> {
    let fluxo = match resultado {
        Ok(fluxo) => fluxo,
        Err(causa) => return Err(ErroDispositivo::FalhaAoAbrirFluxo { nome, causa }),
    };
    match fluxo.play() {
        Ok(()) => Ok(fluxo),
        Err(causa) => Err(ErroDispositivo::FalhaAoAbrirFluxo { nome, causa }),
    }
}

fn construir_entrada<T, F, E>(
    dispositivo: &Device,
    configuracao: ConfiguracaoEscolhida,
    mut ao_receber: F,
    erro: E,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + ToSample<f32>,
    F: FnMut(&[f32]) + Send + 'static,
    E: FnMut(cpal::Error) + Send + 'static,
{
    let canais = usize::from(configuracao.canais);
    let mut mono = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    dispositivo.build_input_stream::<T, _, _>(
        configuracao_cpal(configuracao),
        move |intercalado: &[T], _| {
            for fatia in intercalado.chunks(QUADROS_MAXIMOS_POR_CHAMADA * canais.max(1)) {
                let quadros = misturar_para_mono(fatia, canais, &mut mono);
                if let Some(bloco) = mono.get(..quadros) {
                    ao_receber(bloco);
                }
            }
        },
        erro,
        None,
    )
}

fn construir_saida<T, F, E>(
    dispositivo: &Device,
    configuracao: ConfiguracaoEscolhida,
    mut ao_pedir: F,
    erro: E,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
    F: FnMut(&mut [f32]) + Send + 'static,
    E: FnMut(cpal::Error) + Send + 'static,
{
    let canais = usize::from(configuracao.canais);
    let mut mono = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    dispositivo.build_output_stream::<T, _, _>(
        configuracao_cpal(configuracao),
        move |intercalado: &mut [T], _| {
            for fatia in intercalado.chunks_mut(QUADROS_MAXIMOS_POR_CHAMADA * canais.max(1)) {
                let quadros = fatia.len() / canais.max(1);
                let Some(bloco) = mono.get_mut(..quadros) else {
                    return;
                };
                ao_pedir(bloco);
                espalhar_mono(bloco, canais, fatia);
            }
        },
        erro,
        None,
    )
}
