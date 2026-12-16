#[cfg(target_os = "linux")]
use crate::cabo_linux::desconectados;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, ErrorKind, FromSample, Host, HostId, SampleFormat, SizedSample, Stream,
    StreamConfig, SupportedStreamConfigRange,
};
use dasp_sample::ToSample;
#[cfg(target_os = "linux")]
use std::sync::{Arc, Mutex, PoisonError};
use tracing::debug;

use crate::configuracao::ConfiguracaoEscolhida;
use crate::conversao::{espalhar_mono, juntar_estereo, misturar_para_mono, separar_estereo};
use crate::erro::ErroDispositivo;
use crate::fluxo::{FalhaFluxo, QUADROS_MAXIMOS_POR_CHAMADA};
use crate::listagem::{
    resolver_ids, FaixaConfiguracao, FormatoAmostra, IdDispositivo, InfoDispositivo,
    TipoDispositivo,
};

fn novo_host() -> Result<Host, ErroDispositivo> {
    #[cfg(windows)]
    let id = HostId::Wasapi;
    #[cfg(target_os = "linux")]
    let id = HostId::PulseAudio;
    cpal::host_from_id(id).map_err(ErroDispositivo::HostIndisponivel)
}

/// Host compartilhado. No Linux cada `Host` abre uma conexão nova com o servidor de som, e a
/// vigia lista dispositivos a cada 2 s: sem reaproveitar, as conexões se acumulam até o servidor
/// recusar novas (inclusive as do `pactl`).
#[cfg(target_os = "linux")]
static HOST: Mutex<Option<Arc<Host>>> = Mutex::new(None);

#[cfg(target_os = "linux")]
fn host() -> Result<Arc<Host>, ErroDispositivo> {
    let mut guarda = HOST.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(host) = guarda.as_ref() {
        return Ok(Arc::clone(host));
    }
    let host = Arc::new(novo_host()?);
    *guarda = Some(Arc::clone(&host));
    Ok(host)
}

/// Descarta o host guardado, para a próxima chamada reconectar (servidor reiniciado).
#[cfg(target_os = "linux")]
fn esquecer_host() {
    *HOST.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

#[cfg(windows)]
fn host() -> Result<Host, ErroDispositivo> {
    novo_host()
}

#[cfg(windows)]
fn esquecer_host() {}

#[cfg(target_os = "linux")]
const QUADROS_POR_PERIODO_LINUX: u32 = 480;

/// Saídas e entradas sem nada plugado (HDMI sem monitor, fone sem plugue): só atrapalham a lista.
#[cfg(target_os = "linux")]
fn nomes_desconectados() -> Vec<String> {
    desconectados()
}

#[cfg(not(target_os = "linux"))]
fn nomes_desconectados() -> Vec<String> {
    Vec::new()
}

fn desconectado(dispositivo: &Device, desconectados: &[String]) -> bool {
    let Ok(id) = dispositivo.id() else {
        return false;
    };
    let id = id.to_string();
    let nome = id.split_once(':').map_or(id.as_str(), |(_, nome)| nome);
    let base = nome.strip_suffix(".monitor").unwrap_or(nome);
    desconectados.iter().any(|d| d == nome || d == base)
}

fn e_monitor_de_saida(id_sistema: Option<&str>) -> bool {
    cfg!(target_os = "linux") && id_sistema.is_some_and(|id| id.ends_with(".monitor"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Monitores {
    Esconder,
    Somente,
}

struct Bruto {
    dispositivo: Device,
    id_sistema: Option<String>,
    nome: String,
    padrao: bool,
    capacidades: Vec<FaixaConfiguracao>,
}

fn enumerar(tipo: TipoDispositivo) -> Result<Vec<(Device, InfoDispositivo)>, ErroDispositivo> {
    enumerar_com(tipo, Monitores::Esconder)
}

fn enumerar_com(
    tipo: TipoDispositivo,
    monitores: Monitores,
) -> Result<Vec<(Device, InfoDispositivo)>, ErroDispositivo> {
    let host = host()?;
    let (dispositivos, padrao) = match tipo {
        TipoDispositivo::Entrada => (host.input_devices(), host.default_input_device()),
        TipoDispositivo::Saida => (host.output_devices(), host.default_output_device()),
    };
    if dispositivos.is_err() {
        esquecer_host();
    }
    // No Windows o padrão vem como um aparelho "segue o padrão", diferente de qualquer item da
    // lista: só o id resolvido aponta para o aparelho real.
    let padrao = padrao
        .and_then(|dispositivo| dispositivo.id().ok())
        .map(|id| id.to_string());
    let desconectados = nomes_desconectados();
    let brutos: Vec<Bruto> = dispositivos
        .map_err(ErroDispositivo::FalhaAoListar)?
        .filter(|dispositivo| !desconectado(dispositivo, &desconectados))
        .filter_map(|dispositivo| descrever(dispositivo, tipo, monitores, padrao.as_deref()))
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

pub(crate) fn listar_fontes_sistema() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    let (tipo, monitores) = if cfg!(windows) {
        (TipoDispositivo::Saida, Monitores::Esconder)
    } else {
        (TipoDispositivo::Entrada, Monitores::Somente)
    };
    Ok(enumerar_com(tipo, monitores)?
        .into_iter()
        .map(|(_, info)| info)
        .collect())
}

fn buscar_fonte_sistema(id: &IdDispositivo) -> Result<(Device, String), ErroDispositivo> {
    let (tipo, monitores) = if cfg!(windows) {
        (TipoDispositivo::Saida, Monitores::Esconder)
    } else {
        (TipoDispositivo::Entrada, Monitores::Somente)
    };
    enumerar_com(tipo, monitores)?
        .into_iter()
        .find(|(_, info)| &info.id == id)
        .map(|(dispositivo, info)| (dispositivo, info.nome))
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado { id: id.to_string() })
}

#[cfg(windows)]
pub(crate) fn configuracao_fonte_sistema(
    id: &IdDispositivo,
) -> Result<ConfiguracaoEscolhida, ErroDispositivo> {
    let (dispositivo, nome) = buscar_fonte_sistema(id)?;
    let padrao = dispositivo.default_output_config().map_err(|causa| {
        ErroDispositivo::FalhaAoAbrirFluxo {
            nome: nome.clone(),
            causa,
        }
    })?;
    let formato = formato_de(padrao.sample_format())
        .ok_or(ErroDispositivo::NenhumaConfiguracaoCompativel { nome })?;
    Ok(ConfiguracaoEscolhida {
        taxa_hz: padrao.sample_rate(),
        canais: padrao.channels(),
        formato,
    })
}

pub(crate) fn listar(tipo: TipoDispositivo) -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Ok(enumerar(tipo)?.into_iter().map(|(_, info)| info).collect())
}

fn buscar(id: &IdDispositivo, tipo: TipoDispositivo) -> Result<(Device, String), ErroDispositivo> {
    enumerar(tipo)?
        .into_iter()
        .find(|(_, info)| &info.id == id)
        .map(|(dispositivo, info)| (dispositivo, info.nome))
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado { id: id.to_string() })
}

fn descrever(
    dispositivo: Device,
    tipo: TipoDispositivo,
    monitores: Monitores,
    padrao: Option<&str>,
) -> Option<Bruto> {
    let id_sistema = dispositivo.id().ok().map(|id| id.to_string());
    if tipo == TipoDispositivo::Entrada {
        let monitor = e_monitor_de_saida(id_sistema.as_deref());
        if (monitores == Monitores::Esconder && monitor)
            || (monitores == Monitores::Somente && !monitor)
        {
            return None;
        }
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
    let e_padrao = padrao.is_some() && padrao == id_sistema.as_deref();
    Some(Bruto {
        id_sistema,
        padrao: e_padrao,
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

pub(crate) fn abrir_fonte_sistema<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_receber: F,
    mut ao_falhar: E,
) -> Result<Stream, ErroDispositivo>
where
    F: FnMut(&[f32], &[f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    let (dispositivo, nome) = buscar_fonte_sistema(id)?;
    let erro = move |erro: cpal::Error| ao_falhar(falha_de(erro.kind()));
    let resultado = match configuracao.formato {
        FormatoAmostra::F32 => {
            construir_captura_estereo::<f32, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::I32 => {
            construir_captura_estereo::<i32, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::I16 => {
            construir_captura_estereo::<i16, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::U16 => {
            construir_captura_estereo::<u16, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
        FormatoAmostra::U8 => {
            construir_captura_estereo::<u8, _, _>(&dispositivo, configuracao, ao_receber, erro)
        }
    };
    iniciar(resultado, nome)
}

pub(crate) fn abrir_saida_estereo<F, E>(
    id: &IdDispositivo,
    configuracao: ConfiguracaoEscolhida,
    ao_pedir: F,
    mut ao_falhar: E,
) -> Result<Stream, ErroDispositivo>
where
    F: FnMut(&mut [f32], &mut [f32]) + Send + 'static,
    E: FnMut(FalhaFluxo) + Send + 'static,
{
    let (dispositivo, nome) = buscar(id, TipoDispositivo::Saida)?;
    let erro = move |erro: cpal::Error| ao_falhar(falha_de(erro.kind()));
    let resultado = match configuracao.formato {
        FormatoAmostra::F32 => {
            construir_saida_estereo::<f32, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::I32 => {
            construir_saida_estereo::<i32, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::I16 => {
            construir_saida_estereo::<i16, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::U16 => {
            construir_saida_estereo::<u16, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
        FormatoAmostra::U8 => {
            construir_saida_estereo::<u8, _, _>(&dispositivo, configuracao, ao_pedir, erro)
        }
    };
    iniciar(resultado, nome)
}

fn construir_captura_estereo<T, F, E>(
    dispositivo: &Device,
    configuracao: ConfiguracaoEscolhida,
    mut ao_receber: F,
    erro: E,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + ToSample<f32>,
    F: FnMut(&[f32], &[f32]) + Send + 'static,
    E: FnMut(cpal::Error) + Send + 'static,
{
    let canais = usize::from(configuracao.canais);
    let mut esquerda = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    let mut direita = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    dispositivo.build_input_stream::<T, _, _>(
        configuracao_cpal(configuracao),
        move |intercalado: &[T], _| {
            for fatia in intercalado.chunks(QUADROS_MAXIMOS_POR_CHAMADA * canais.max(1)) {
                let quadros = separar_estereo(fatia, canais, &mut esquerda, &mut direita);
                if let (Some(bloco_e), Some(bloco_d)) =
                    (esquerda.get(..quadros), direita.get(..quadros))
                {
                    ao_receber(bloco_e, bloco_d);
                }
            }
        },
        erro,
        None,
    )
}

fn construir_saida_estereo<T, F, E>(
    dispositivo: &Device,
    configuracao: ConfiguracaoEscolhida,
    mut ao_pedir: F,
    erro: E,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
    F: FnMut(&mut [f32], &mut [f32]) + Send + 'static,
    E: FnMut(cpal::Error) + Send + 'static,
{
    let canais = usize::from(configuracao.canais);
    let mut esquerda = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    let mut direita = vec![0.0_f32; QUADROS_MAXIMOS_POR_CHAMADA];
    dispositivo.build_output_stream::<T, _, _>(
        configuracao_cpal(configuracao),
        move |intercalado: &mut [T], _| {
            for fatia in intercalado.chunks_mut(QUADROS_MAXIMOS_POR_CHAMADA * canais.max(1)) {
                let quadros = fatia.len() / canais.max(1);
                let (Some(bloco_e), Some(bloco_d)) =
                    (esquerda.get_mut(..quadros), direita.get_mut(..quadros))
                else {
                    return;
                };
                ao_pedir(bloco_e, bloco_d);
                juntar_estereo(bloco_e, bloco_d, canais, fatia);
            }
        },
        erro,
        None,
    )
}
