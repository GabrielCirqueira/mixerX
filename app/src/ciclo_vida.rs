use std::path::Path;
use std::sync::Arc;

use dispositivos::{
    detectar_cabo_virtual, escolher_configuracao, listar_entradas, listar_saidas, presente,
    ErroDispositivo, FalhaFluxo, IdDispositivo, InfoDispositivo, Preferencia, TipoDispositivo,
};
use dsp::{Amostras, TaxaAmostragem};
use motor::{
    criar_motor, criar_ponte, ConfigPonte, ControleMotor, EstatisticasPonte, RetratoPonte,
    ServicoInferencia, TelemetriaAudio, VersaoAB, TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
use presets::Preset;
use rtrb::{Consumer, RingBuffer};
use serde::{Deserialize, Serialize};
use specta::Type;
use tracing::{info, warn};

use crate::erro::{CodigoErro, ErroComando};
use crate::fluxos::{GuardiaoFluxos, PedidoAbertura, PedidoMonitor};
use crate::retorno::{EstadoTeste, ResultadoTeste};

const CAPACIDADE_FILA_FALHAS: usize = 64;
const CAPACIDADE_FALHAS_MONITOR: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EstadoMotor {
    Parado,
    Iniciando,
    Rodando,
    Reconectando { tentativas: u32, motivo: String },
    Falhou { motivo: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Direcao {
    Entrada,
    Saida,
    Monitor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Dispositivo {
    pub id: String,
    pub nome: String,
    pub padrao: bool,
    pub cabo_virtual: bool,
}

impl From<&InfoDispositivo> for Dispositivo {
    fn from(info: &InfoDispositivo) -> Self {
        Self {
            id: info.id.as_str().to_owned(),
            nome: info.nome.clone(),
            padrao: info.padrao,
            cabo_virtual: dispositivos::e_cabo_virtual(&info.nome),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusMotor {
    pub estado: EstadoMotor,
    pub entrada: Option<Dispositivo>,
    pub saida: Option<Dispositivo>,
    pub bypass: bool,
    pub supressao_ruido_disponivel: bool,
    pub mudo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FalhaDispositivo {
    pub direcao: Direcao,
    pub falha: FalhaFluxo,
}

#[derive(Debug, Clone, Default)]
pub struct Amostragem {
    pub telemetria: Option<TelemetriaAudio>,
    pub falhas: Vec<FalhaDispositivo>,
    pub espectro: Vec<f32>,
    pub teste_concluido: bool,
    pub monitor: Option<RetratoPonte>,
}

#[derive(Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "flags independentes do serviço (bypass, mudo, monitor, teste)"
)]
pub struct ServicoAudio {
    controle: ControleMotor,
    fluxos: GuardiaoFluxos,
    estado: EstadoMotor,
    entrada: Option<InfoDispositivo>,
    saida: Option<InfoDispositivo>,
    falhas: Vec<(Direcao, Consumer<FalhaFluxo>)>,
    ponte: Option<Arc<EstatisticasPonte>>,
    ponte_monitor: Option<Arc<EstatisticasPonte>>,
    bypass: bool,
    monitor: Option<InfoDispositivo>,
    monitor_desejado: bool,
    monitor_fones: Option<String>,
    gravando_antes: bool,
    mudo: bool,
}

impl ServicoAudio {
    pub fn new() -> Result<Self, ErroComando> {
        let (_sem_uso, controle) = criar_motor(TAXA_INTERNA, Amostras::new(TAMANHO_BLOCO_AMOSTRAS));
        let fluxos = GuardiaoFluxos::iniciar()
            .map_err(|_erro| ErroComando::interno("Não foi possível criar a thread de áudio."))?;
        Ok(Self {
            controle,
            fluxos,
            estado: EstadoMotor::Parado,
            entrada: None,
            saida: None,
            falhas: Vec::new(),
            ponte: None,
            ponte_monitor: None,
            bypass: false,
            monitor: None,
            monitor_desejado: false,
            monitor_fones: None,
            gravando_antes: false,
            mudo: false,
        })
    }

    pub fn instalar_supressao_ruido(&mut self, servico: ServicoInferencia) {
        self.controle.instalar_supressao_ruido(servico);
    }

    pub fn iniciar(
        &mut self,
        entrada: Option<&str>,
        saida: Option<&str>,
        usar_padrao: bool,
        preset: &Preset,
    ) -> Result<(), ErroComando> {
        self.estado = EstadoMotor::Iniciando;
        match self.abrir(entrada, saida, usar_padrao, preset) {
            Ok(()) => {
                self.estado = EstadoMotor::Rodando;
                info!(
                    entrada = self.entrada.as_ref().map(|d| d.nome.as_str()),
                    saida = self.saida.as_ref().map(|d| d.nome.as_str()),
                    "audio.iniciado"
                );
                Ok(())
            }
            Err(erro) => {
                let erro = ErroComando::from(erro);
                self.estado = EstadoMotor::Falhou {
                    motivo: erro.mensagem.clone(),
                };
                Err(erro)
            }
        }
    }

    fn abrir(
        &mut self,
        entrada: Option<&str>,
        saida: Option<&str>,
        usar_padrao: bool,
        preset: &Preset,
    ) -> Result<(), ErroDispositivo> {
        self.parar_fluxos();
        let mic = escolher_entrada(entrada, usar_padrao)?;
        let cabo = escolher_saida(saida)?;
        let config_mic = escolher_configuracao(&mic, Preferencia::ENTRADA)?;
        let config_cabo = escolher_configuracao(&cabo, Preferencia::SAIDA)?;
        info!(
            mic_taxa = config_mic.taxa_hz,
            mic_canais = config_mic.canais,
            mic_formato = ?config_mic.formato,
            mic_capacidades = ?mic.capacidades,
            cabo_taxa = config_cabo.taxa_hz,
            cabo_canais = config_cabo.canais,
            cabo_formato = ?config_cabo.formato,
            "audio.configuracao"
        );
        let ponte = ConfigPonte::new(taxa(config_mic.taxa_hz), taxa(config_cabo.taxa_hz));
        let (mut lado_entrada, mut lado_saida, estatisticas) = criar_ponte(ponte);
        self.controle.vincular_ponte(Arc::clone(&estatisticas));
        let mut motor = self.controle.recriar_motor();
        if let Err(erro) = self.controle.aplicar_preset(preset) {
            warn!(%erro, "audio.preset.nao_aplicado");
        }
        if self.mudo {
            let _enfileirado = self.controle.definir_mudo(true);
        }
        let (mut falhas_mic, leitor_mic) = RingBuffer::new(CAPACIDADE_FILA_FALHAS);
        let (mut falhas_cabo, leitor_cabo) = RingBuffer::new(CAPACIDADE_FILA_FALHAS);
        self.fluxos.abrir(PedidoAbertura {
            entrada: mic.id.clone(),
            config_entrada: config_mic,
            ao_receber: Box::new(move |amostras| {
                lado_entrada.receber(amostras, |bloco| motor.processar_bloco(bloco));
            }),
            falha_entrada: Box::new(move |falha| {
                let _descartada = falhas_mic.push(falha);
            }),
            saida: cabo.id.clone(),
            config_saida: config_cabo,
            ao_pedir: Box::new(move |bloco| lado_saida.preencher(bloco)),
            falha_saida: Box::new(move |falha| {
                let _descartada = falhas_cabo.push(falha);
            }),
        })?;
        self.falhas = vec![
            (Direcao::Entrada, leitor_mic),
            (Direcao::Saida, leitor_cabo),
        ];
        self.ponte = Some(estatisticas);
        self.entrada = Some(mic);
        self.saida = Some(cabo);
        self.bypass = preset.bypass_geral;
        if self.monitor_desejado {
            let fones = self.monitor_fones.clone();
            if let Err(erro) = self.abrir_monitor(fones.as_deref()) {
                warn!(%erro, "audio.monitor.nao_reaberto");
            }
        }
        Ok(())
    }

    pub fn ligar_monitor(&mut self, fones: Option<&str>) -> Result<(), ErroComando> {
        if self.estado != EstadoMotor::Rodando {
            return Err(ErroComando::novo(
                CodigoErro::Motor,
                &"Ligue o áudio antes do monitor.",
            ));
        }
        self.monitor_desejado = true;
        self.monitor_fones = fones.map(str::to_owned);
        self.abrir_monitor(fones).map_err(ErroComando::from)
    }

    fn abrir_monitor(&mut self, fones: Option<&str>) -> Result<(), ErroDispositivo> {
        self.fechar_monitor();
        let saidas = listar_saidas()?;
        let escolhida = fones
            .and_then(|id| saidas.iter().find(|d| d.id.as_str() == id))
            .or_else(|| {
                saidas
                    .iter()
                    .find(|d| d.padrao && !dispositivos::e_cabo_virtual(&d.nome))
            })
            .or_else(|| {
                saidas
                    .iter()
                    .find(|d| !dispositivos::e_cabo_virtual(&d.nome))
            })
            .cloned()
            .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado {
                id: fones.unwrap_or("fones").to_owned(),
            })?;
        let configuracao = escolher_configuracao(&escolhida, Preferencia::SAIDA)?;
        let (lado_entrada, mut lado_saida, estatisticas_monitor) =
            criar_ponte(ConfigPonte::new(TAXA_INTERNA, taxa(configuracao.taxa_hz)));
        let (mut falhas, leitor) = RingBuffer::new(CAPACIDADE_FALHAS_MONITOR);
        self.fluxos.abrir_monitor(PedidoMonitor {
            saida: escolhida.id.clone(),
            configuracao,
            ao_pedir: Box::new(move |bloco| lado_saida.preencher(bloco)),
            ao_falhar: Box::new(move |falha| {
                let _descartada = falhas.push(falha);
            }),
        })?;
        if let Err(erro) = self.controle.conectar_monitor(lado_entrada) {
            self.fluxos.fechar_monitor();
            warn!(%erro, "audio.monitor.sem_conexao");
            return Err(ErroDispositivo::DispositivoNaoEncontrado {
                id: escolhida.id.as_str().to_owned(),
            });
        }
        self.falhas
            .retain(|(direcao, _)| *direcao != Direcao::Monitor);
        self.falhas.push((Direcao::Monitor, leitor));
        self.monitor = Some(escolhida);
        self.ponte_monitor = Some(estatisticas_monitor);
        Ok(())
    }

    pub fn desligar_monitor(&mut self) {
        self.monitor_desejado = false;
        self.fechar_monitor();
    }

    fn fechar_monitor(&mut self) {
        if self.monitor.take().is_some() {
            let _sem_motor = self.controle.desconectar_monitor();
            self.fluxos.fechar_monitor();
            self.falhas
                .retain(|(direcao, _)| *direcao != Direcao::Monitor);
        }
    }

    #[must_use]
    pub fn monitor(&self) -> Option<&InfoDispositivo> {
        self.monitor.as_ref()
    }

    pub fn iniciar_teste(&mut self) -> Result<(), ErroComando> {
        if self.estado != EstadoMotor::Rodando {
            return Err(ErroComando::novo(
                CodigoErro::Motor,
                &"Ligue o áudio antes de testar o microfone.",
            ));
        }
        if self.controle.tocando() {
            self.controle.parar_reproducao()?;
        }
        self.controle.iniciar_gravacao()?;
        self.gravando_antes = true;
        Ok(())
    }

    pub fn tocar_teste(&mut self) -> Result<(), ErroComando> {
        if self.monitor.is_none() {
            return Err(ErroComando::novo(
                CodigoErro::Motor,
                &"Ligue o monitor nos fones para ouvir o teste.",
            ));
        }
        self.controle.reproduzir_gravacao()?;
        Ok(())
    }

    pub fn parar_teste(&mut self) -> Result<(), ErroComando> {
        Ok(self.controle.parar_reproducao()?)
    }

    pub fn exportar_teste(&self, pasta: &Path) -> Result<(), ErroComando> {
        let gravacao = self
            .controle
            .gravacao()
            .ok_or_else(|| ErroComando::from(motor::ErroMotor::SemGravacao))?;
        for (versao, nome) in [
            (VersaoAB::Original, "mixerx-original.wav"),
            (VersaoAB::Tratada, "mixerx-com-mixerx.wav"),
        ] {
            gravacao
                .exportar_wav(versao, &pasta.join(nome))
                .map_err(|erro| ErroComando::novo(CodigoErro::Interno, &erro))?;
        }
        Ok(())
    }

    #[must_use]
    pub fn estado_teste(&self) -> EstadoTeste {
        let resultado = self.controle.gravacao().map(|gravacao| ResultadoTeste {
            original: gravacao.estatisticas(VersaoAB::Original).into(),
            tratada: gravacao.estatisticas(VersaoAB::Tratada).into(),
        });
        EstadoTeste {
            gravando: self.controle.gravando(),
            tocando: self.controle.tocando(),
            versao: self.controle.parametros().monitor().versao().ler().into(),
            resultado,
        }
    }

    pub fn parar(&mut self) {
        self.fechar_monitor();
        self.parar_fluxos();
        self.estado = EstadoMotor::Parado;
        info!("audio.parado");
    }

    fn parar_fluxos(&mut self) {
        self.fluxos.fechar();
        self.falhas.clear();
        self.ponte = None;
    }

    pub fn marcar_reconectando(&mut self, tentativas: u32, motivo: String) {
        self.monitor = None;
        self.fluxos.fechar_monitor();
        self.parar_fluxos();
        self.estado = EstadoMotor::Reconectando { tentativas, motivo };
    }

    pub fn aplicar_preset(&mut self, preset: &Preset) -> Result<(), ErroComando> {
        self.bypass = preset.bypass_geral;
        if self.estado == EstadoMotor::Rodando {
            self.controle.aplicar_preset(preset)?;
        } else {
            let _sem_motor = self.controle.aplicar_preset(preset);
        }
        Ok(())
    }

    pub fn definir_mudo(&mut self, mudo: bool) {
        self.mudo = mudo;
        if self.estado == EstadoMotor::Rodando {
            if let Err(erro) = self.controle.definir_mudo(mudo) {
                warn!(%erro, "audio.mudo.nao_aplicado");
            }
        }
    }

    #[must_use]
    pub fn mudo(&self) -> bool {
        self.mudo
    }

    #[must_use]
    pub fn estado(&self) -> &EstadoMotor {
        &self.estado
    }

    #[must_use]
    pub fn ids_em_uso(&self) -> (Option<IdDispositivo>, Option<IdDispositivo>) {
        (
            self.entrada.as_ref().map(|d| d.id.clone()),
            self.saida.as_ref().map(|d| d.id.clone()),
        )
    }

    #[must_use]
    pub fn status(&self) -> StatusMotor {
        StatusMotor {
            estado: self.estado.clone(),
            entrada: self.entrada.as_ref().map(Dispositivo::from),
            saida: self.saida.as_ref().map(Dispositivo::from),
            bypass: self.bypass,
            supressao_ruido_disponivel: self.controle.supressao_ruido_disponivel(),
            mudo: self.mudo,
        }
    }

    pub fn amostrar(&mut self) -> Amostragem {
        self.controle.liberar_descarte();
        let mut falhas = Vec::new();
        for (direcao, leitor) in &mut self.falhas {
            while let Ok(falha) = leitor.pop() {
                falhas.push(FalhaDispositivo {
                    direcao: *direcao,
                    falha,
                });
            }
        }
        let rodando = self.estado == EstadoMotor::Rodando;
        let telemetria = rodando.then(|| self.controle.ler_telemetria());
        let espectro = if rodando {
            self.controle.espectro().to_vec()
        } else {
            Vec::new()
        };
        let teste_concluido =
            self.gravando_antes && !self.controle.gravando() && self.controle.gravacao().is_some();
        if teste_concluido || !self.controle.gravando() {
            self.gravando_antes = self.controle.gravando();
        }
        Amostragem {
            monitor: self
                .ponte_monitor
                .as_ref()
                .filter(|_| self.monitor.is_some())
                .map(|ponte| ponte.retrato()),
            telemetria,
            falhas,
            espectro,
            teste_concluido,
        }
    }

    #[must_use]
    pub fn controle(&self) -> &ControleMotor {
        &self.controle
    }

    #[must_use]
    pub fn nome(&self, direcao: Direcao) -> String {
        let info = match direcao {
            Direcao::Entrada => self.entrada.as_ref(),
            Direcao::Saida => self.saida.as_ref(),
            Direcao::Monitor => self.monitor.as_ref(),
        };
        info.map_or_else(String::new, |d| d.nome.clone())
    }
}

fn taxa(hz: u32) -> TaxaAmostragem {
    TaxaAmostragem::try_from(hz).unwrap_or_else(|erro| {
        warn!(%erro, "audio.taxa.desconhecida");
        TAXA_INTERNA
    })
}

fn escolher_entrada(
    id: Option<&str>,
    usar_padrao: bool,
) -> Result<InfoDispositivo, ErroDispositivo> {
    let entradas = listar_entradas()?;
    let pedido = id.and_then(|id| entradas.iter().find(|d| d.id.as_str() == id));
    if let (Some(id), None, false) = (id, pedido, usar_padrao) {
        return Err(ErroDispositivo::DispositivoNaoEncontrado { id: id.to_owned() });
    }
    pedido
        .or_else(|| entradas.iter().find(|d| d.padrao))
        .or_else(|| entradas.first())
        .cloned()
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado {
            id: id.unwrap_or("microfone padrão").to_owned(),
        })
}

fn escolher_saida(id: Option<&str>) -> Result<InfoDispositivo, ErroDispositivo> {
    match id {
        Some(id) => listar_saidas()?
            .into_iter()
            .find(|d| d.id.as_str() == id)
            .map_or_else(detectar_cabo_virtual, Ok),
        None => detectar_cabo_virtual(),
    }
}

pub fn listar_microfones() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_entradas()?.iter().map(Dispositivo::from).collect())
}

pub fn listar_destinos() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_saidas()?.iter().map(Dispositivo::from).collect())
}

#[must_use]
pub fn dispositivos_presentes(
    entrada: Option<&IdDispositivo>,
    saida: Option<&IdDispositivo>,
) -> bool {
    let entrada = entrada.is_none_or(|id| presente(id, TipoDispositivo::Entrada).unwrap_or(true));
    let saida = saida.is_none_or(|id| presente(id, TipoDispositivo::Saida).unwrap_or(true));
    entrada && saida
}
