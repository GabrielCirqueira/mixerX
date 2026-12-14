//! Ciclo de vida do áudio: escolher dispositivos, abrir os fluxos, aplicar o preset e parar.
//!
//! O [`ControleMotor`] vive aqui a vida toda do app (parâmetros e IA de ruído carregada);
//! a cada abertura um motor novo é criado e entregue ao callback do microfone.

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

/// Estado do motor visto pela interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EstadoMotor {
    /// Sem fluxos abertos.
    Parado,
    /// Abrindo dispositivos.
    Iniciando,
    /// Áudio passando pela cadeia.
    Rodando,
    /// Dispositivo sumiu; tentando reabrir sozinho.
    Reconectando {
        /// Tentativas feitas até agora.
        tentativas: u32,
        /// O que aconteceu, para o banner.
        motivo: String,
    },
    /// Não foi possível abrir o áudio.
    Falhou {
        /// Mensagem para o usuário.
        motivo: String,
    },
}

/// Direção de um dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Direcao {
    /// Microfone.
    Entrada,
    /// Saída (VB-Cable).
    Saida,
    /// Fones do monitor.
    Monitor,
}

/// Dispositivo como a interface mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Dispositivo {
    /// Id estável (persistido na configuração).
    pub id: String,
    /// Nome amigável.
    pub nome: String,
    /// Padrão do Windows.
    pub padrao: bool,
    /// É o VB-Cable.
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

/// Resumo do motor para o cabeçalho da interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusMotor {
    /// Estado atual.
    pub estado: EstadoMotor,
    /// Microfone em uso.
    pub entrada: Option<Dispositivo>,
    /// Saída em uso.
    pub saida: Option<Dispositivo>,
    /// Bypass geral ligado.
    pub bypass: bool,
    /// IA de ruído carregada.
    pub supressao_ruido_disponivel: bool,
    /// Mutado (silêncio para o VB-Cable).
    pub mudo: bool,
}

/// Falha vinda do driver, já com a direção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FalhaDispositivo {
    /// Microfone ou saída.
    pub direcao: Direcao,
    /// O que aconteceu.
    pub falha: FalhaFluxo,
}

/// Leitura periódica do áudio feita pela thread de telemetria.
#[derive(Debug, Clone, Default)]
pub struct Amostragem {
    /// Telemetria do motor (se rodando).
    pub telemetria: Option<TelemetriaAudio>,
    /// Falhas do driver desde a última leitura.
    pub falhas: Vec<FalhaDispositivo>,
    /// Espectro da saída (96 bandas, dB), vazio se parado.
    pub espectro: Vec<f32>,
    /// O teste A/B acabou de terminar de gravar.
    pub teste_concluido: bool,
    /// Ponte dos fones (monitor), se ligado.
    pub monitor: Option<RetratoPonte>,
}

/// Dono do motor e dos fluxos.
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
    /// O monitor deve reabrir junto com o áudio.
    monitor_desejado: bool,
    /// Fones escolhidos (`None` = saída padrão).
    monitor_fones: Option<String>,
    gravando_antes: bool,
    mudo: bool,
}

impl ServicoAudio {
    /// Cria o serviço parado, com a thread dos fluxos no ar.
    ///
    /// # Errors
    ///
    /// Se a thread dos fluxos não subir.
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

    /// Instala a IA de ruído carregada fora do lock e reaplica a cadeia se estiver rodando.
    pub fn instalar_supressao_ruido(&mut self, servico: ServicoInferencia) {
        self.controle.instalar_supressao_ruido(servico);
    }

    /// Abre os dispositivos (ou os padrões, se `None`/sumidos) e aplica o preset.
    ///
    /// # Errors
    ///
    /// Dispositivo ausente, VB-Cable ausente ou driver recusando; o estado vira `Falhou`.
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

    /// Liga o monitor nos fones (ou troca os fones).
    ///
    /// # Errors
    ///
    /// Áudio parado, fones ausentes ou driver recusando.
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

    /// Desliga o monitor e fecha o stream dos fones.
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

    /// Fones abertos.
    #[must_use]
    pub fn monitor(&self) -> Option<&InfoDispositivo> {
        self.monitor.as_ref()
    }

    /// Começa a gravar o teste A/B (10 s).
    ///
    /// # Errors
    ///
    /// Áudio parado ou fila cheia.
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

    /// Toca a gravação no monitor.
    ///
    /// # Errors
    ///
    /// Monitor desligado ou sem gravação.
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

    /// Para a reprodução.
    ///
    /// # Errors
    ///
    /// Fila cheia.
    pub fn parar_teste(&mut self) -> Result<(), ErroComando> {
        Ok(self.controle.parar_reproducao()?)
    }

    /// Exporta as duas versões em `pasta`.
    ///
    /// # Errors
    ///
    /// Sem gravação (ou tocando) ou falha de escrita.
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

    /// Situação do teste.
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

    /// Para o áudio e fecha os fluxos.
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

    /// O áudio caiu: fecha os fluxos (o monitor reabre junto depois) e passa a reconectar.
    pub fn marcar_reconectando(&mut self, tentativas: u32, motivo: String) {
        self.monitor = None;
        self.fluxos.fechar_monitor();
        self.parar_fluxos();
        self.estado = EstadoMotor::Reconectando { tentativas, motivo };
    }

    /// Aplica um preset no áudio em tempo real (rampas, sem estalo).
    ///
    /// # Errors
    ///
    /// Fila de comandos cheia.
    pub fn aplicar_preset(&mut self, preset: &Preset) -> Result<(), ErroComando> {
        self.bypass = preset.bypass_geral;
        if self.estado == EstadoMotor::Rodando {
            self.controle.aplicar_preset(preset)?;
        } else {
            // Parado: só grava os parâmetros; a abertura aplica de novo.
            let _sem_motor = self.controle.aplicar_preset(preset);
        }
        Ok(())
    }

    /// Muta ou desmuta (lembrado ao reabrir os dispositivos).
    pub fn definir_mudo(&mut self, mudo: bool) {
        self.mudo = mudo;
        if self.estado == EstadoMotor::Rodando {
            if let Err(erro) = self.controle.definir_mudo(mudo) {
                warn!(%erro, "audio.mudo.nao_aplicado");
            }
        }
    }

    /// Está mutado.
    #[must_use]
    pub fn mudo(&self) -> bool {
        self.mudo
    }

    /// Estado atual.
    #[must_use]
    pub fn estado(&self) -> &EstadoMotor {
        &self.estado
    }

    /// Ids dos dispositivos abertos por último.
    #[must_use]
    pub fn ids_em_uso(&self) -> (Option<IdDispositivo>, Option<IdDispositivo>) {
        (
            self.entrada.as_ref().map(|d| d.id.clone()),
            self.saida.as_ref().map(|d| d.id.clone()),
        )
    }

    /// Resumo para a interface.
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

    /// Lê telemetria e falhas e solta cadeias antigas (chamado ~30 vezes por segundo).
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

    /// Controle do motor, para leituras (ex.: resposta do EQ).
    #[must_use]
    pub fn controle(&self) -> &ControleMotor {
        &self.controle
    }

    /// Nome do dispositivo em uso na direção.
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
        // Tratar outra taxa como 48 kHz deixa o som acelerado e picotado: precisa aparecer.
        warn!(%erro, "audio.taxa.desconhecida");
        TAXA_INTERNA
    })
}

/// O microfone pedido; se sumiu, o padrão do Windows só quando `usar_padrao`.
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

/// A saída pedida ou, se não escolhida, o VB-Cable.
fn escolher_saida(id: Option<&str>) -> Result<InfoDispositivo, ErroDispositivo> {
    match id {
        Some(id) => listar_saidas()?
            .into_iter()
            .find(|d| d.id.as_str() == id)
            .map_or_else(detectar_cabo_virtual, Ok),
        None => detectar_cabo_virtual(),
    }
}

/// Microfones para a interface.
///
/// # Errors
///
/// Falha ao listar.
pub fn listar_microfones() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_entradas()?.iter().map(Dispositivo::from).collect())
}

/// Saídas para a interface (o VB-Cable aparece marcado).
///
/// # Errors
///
/// Falha ao listar.
pub fn listar_destinos() -> Result<Vec<Dispositivo>, ErroComando> {
    Ok(listar_saidas()?.iter().map(Dispositivo::from).collect())
}

/// Os dispositivos ainda existem? (`true` se não der para saber.) Lento no Windows (lista
/// todos os dispositivos): chame sem segurar o lock do áudio e fora da thread de telemetria.
#[must_use]
pub fn dispositivos_presentes(
    entrada: Option<&IdDispositivo>,
    saida: Option<&IdDispositivo>,
) -> bool {
    let entrada = entrada.is_none_or(|id| presente(id, TipoDispositivo::Entrada).unwrap_or(true));
    let saida = saida.is_none_or(|id| presente(id, TipoDispositivo::Saida).unwrap_or(true));
    entrada && saida
}
