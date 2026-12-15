//! Thread `mixerx-telemetria`: a ~30 Hz lê o motor, envia o pacote pelo `Channel` da
//! interface, emite alertas e eventos de dispositivo e dispara o salvamento automático.

use std::fs;
use std::io::Result as IoResult;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use dispositivos::FalhaFluxo;
use motor::{MedidorBalistico, RetratoPonte, TelemetriaAudio};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager};
use tauri_specta::Event;
use tracing::{info, warn};

use crate::bandeja;
use crate::ciclo_vida::{dispositivos_presentes, Amostragem, Direcao, EstadoMotor};
use crate::estado::{travar, EstadoApp};
use crate::eventos::{
    DispositivoDesconectado, DispositivoReconectado, MotorAlerta, MotorEstado, PresetAlterado,
    TesteMicPronto, TipoAlerta,
};
use crate::vigia::Motivo;

/// Período de envio (≈ 30 Hz).
pub const PERIODO: Duration = Duration::from_millis(33);
/// Período da thread do vigia.
const PERIODO_VIGIA: Duration = Duration::from_millis(250);
/// Voltas do vigia por segundo (a bandeja é conferida 1×/s).
const VOLTAS_POR_SEGUNDO: u32 = 4;
/// Carga a partir da qual avisamos sobrecarga.
const CARGA_ALERTA: f32 = 0.9;
/// Intervalo mínimo entre dois alertas do mesmo tipo.
const INTERVALO_ALERTA: Duration = Duration::from_secs(10);
/// Intervalo do resumo de saúde do áudio no log.
const INTERVALO_DIAGNOSTICO: Duration = Duration::from_secs(5);
/// Pico de entrada a partir do qual o microfone conta como estourando, em dBFS.
const PICO_ESTOURO_DB: f32 = -0.5;
/// Leituras seguidas (≈ 2 s) com a entrada estourada e o monitor ligado que indicam
/// microfonia: a fala tem pausas, um laço de retorno não.
const LEITURAS_MICROFONIA: u32 = 60;

/// Desliga o monitor quando o som dos fones volta para o microfone sem parar.
#[derive(Debug, Default)]
struct ProtecaoMicrofonia {
    seguidas: u32,
}

impl ProtecaoMicrofonia {
    /// Devolve verdadeiro quando é hora de desligar o monitor.
    fn observar(&mut self, t: &TelemetriaAudio, monitor_ligado: bool) -> bool {
        if !monitor_ligado || t.pico_entrada_db <= PICO_ESTOURO_DB {
            self.seguidas = 0;
            return false;
        }
        self.seguidas += 1;
        if self.seguidas < LEITURAS_MICROFONIA {
            return false;
        }
        self.seguidas = 0;
        true
    }
}

/// Nível de um medidor, já com balística (subida instantânea, queda suave, pico retido).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Medidor {
    /// Nível RMS exibido, em dBFS.
    pub nivel_db: f32,
    /// Pico retido (1,5 s), em dBFS.
    pub pico_db: f32,
}

/// Pacote compacto enviado à interface a cada ~33 ms.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PacoteTelemetria {
    /// Microfone (antes da cadeia).
    pub entrada: Medidor,
    /// Saída (depois do limiter).
    pub saida: Medidor,
    /// Redução do gate, em dB (negativo = reduzindo).
    pub reducao_gate_db: f32,
    /// Redução do compressor, em dB.
    pub reducao_compressor_db: f32,
    /// Redução do de-esser, em dB.
    pub reducao_de_esser_db: f32,
    /// Redução do limiter, em dB.
    pub reducao_limiter_db: f32,
    /// Gate aberto (há voz).
    pub voz_ativa: bool,
    /// Carga do áudio (1,0 = no limite).
    pub carga_cpu: f32,
    /// Carga da IA de ruído (1,0 = no limite).
    pub carga_ia: f32,
    /// Latência da cadeia + ponte, em ms.
    pub latencia_total_ms: f32,
    /// Faltas de amostra na saída desde o início.
    pub underruns: u64,
    /// Espectro da saída: 96 bandas log de 20 Hz a 20 kHz, em dB (piso −100).
    pub espectro: Vec<f32>,
    /// Fração gravada do teste A/B (0 quando não está gravando).
    pub gravacao_progresso: f32,
    /// Quanto a proteção de entrada abaixa o microfone estourado, em dB (0 = nada).
    pub protecao_entrada_db: f32,
}

/// Balística dos medidores entre um pacote e o outro.
#[derive(Debug, Default)]
struct Balistica {
    entrada_rms: MedidorBalistico,
    entrada_pico: MedidorBalistico,
    saida_rms: MedidorBalistico,
    saida_pico: MedidorBalistico,
}

impl Balistica {
    fn pacote(
        &mut self,
        t: &TelemetriaAudio,
        espectro: Vec<f32>,
        decorrido: Duration,
    ) -> PacoteTelemetria {
        let entrada = Medidor {
            nivel_db: self
                .entrada_rms
                .atualizar(t.rms_entrada_db, decorrido)
                .nivel_db,
            pico_db: self
                .entrada_pico
                .atualizar(t.pico_entrada_db, decorrido)
                .pico_db,
        };
        let saida = Medidor {
            nivel_db: self.saida_rms.atualizar(t.rms_saida_db, decorrido).nivel_db,
            pico_db: self
                .saida_pico
                .atualizar(t.pico_saida_db, decorrido)
                .pico_db,
        };
        PacoteTelemetria {
            entrada,
            saida,
            reducao_gate_db: t.reducao.gate_db,
            reducao_compressor_db: t.reducao.compressor_db,
            reducao_de_esser_db: t.reducao.de_esser_db,
            reducao_limiter_db: t.reducao.limiter_db,
            voz_ativa: t.voz_ativa,
            carga_cpu: t.carga_cpu,
            carga_ia: t.carga_ia,
            latencia_total_ms: t.latencia_cadeia_ms + t.latencia_ponte_ms,
            underruns: t.underruns,
            espectro,
            gravacao_progresso: t.gravacao_progresso,
            protecao_entrada_db: t.protecao_entrada_db,
        }
    }
}

/// Lembra o que já foi avisado, para não repetir alertas.
#[derive(Debug, Default)]
struct Vigilancia {
    isolados: u64,
    ultimo_cpu: Option<Instant>,
    ultimo_nan: Option<Instant>,
}

impl Vigilancia {
    fn alertas(&mut self, t: &TelemetriaAudio, agora: Instant) -> Vec<MotorAlerta> {
        let mut alertas = Vec::new();
        if t.carga_cpu > CARGA_ALERTA && passou(self.ultimo_cpu, agora) {
            self.ultimo_cpu = Some(agora);
            alertas.push(MotorAlerta {
                tipo: TipoAlerta::SobrecargaCpu,
                mensagem: "O processamento está perto do limite. Desligue a supressão de ruído ou feche programas pesados.".to_owned(),
            });
        }
        if t.efeitos_isolados > self.isolados {
            self.isolados = t.efeitos_isolados;
            if passou(self.ultimo_nan, agora) {
                self.ultimo_nan = Some(agora);
                alertas.push(MotorAlerta {
                    tipo: TipoAlerta::NanRecorrente,
                    mensagem: "Um efeito gerou um valor inválido e foi isolado por segurança."
                        .to_owned(),
                });
            }
        }
        alertas
    }
}

fn passou(ultimo: Option<Instant>, agora: Instant) -> bool {
    ultimo.is_none_or(|ultimo| agora.duration_since(ultimo) >= INTERVALO_ALERTA)
}

/// Sobe a thread de telemetria.
///
/// # Errors
///
/// Se o sistema não deixar criar a thread.
pub fn iniciar(app: AppHandle) -> IoResult<JoinHandle<()>> {
    thread::Builder::new()
        .name("mixerx-telemetria".to_owned())
        .spawn(move || laco(&app))
}

/// Resumo periódico no log: falhas de áudio no intervalo, para diagnosticar som picotado.
#[derive(Debug)]
struct Diagnostico {
    inicio: Instant,
    underruns: u64,
    overruns: u64,
    ia_atrasados: u64,
    ia_processados: u64,
    pico_entrada_db: f32,
    leituras_estouradas: u32,
    underruns_monitor: u64,
    pico_saida_db: f32,
    protecao_entrada_db: f32,
}

impl Diagnostico {
    fn new(agora: Instant) -> Self {
        Self {
            inicio: agora,
            underruns: 0,
            overruns: 0,
            ia_atrasados: 0,
            ia_processados: 0,
            pico_entrada_db: f32::NEG_INFINITY,
            leituras_estouradas: 0,
            underruns_monitor: 0,
            pico_saida_db: f32::NEG_INFINITY,
            protecao_entrada_db: 0.0,
        }
    }

    fn observar(&mut self, t: &TelemetriaAudio, monitor: Option<&RetratoPonte>, agora: Instant) {
        self.pico_entrada_db = self.pico_entrada_db.max(t.pico_entrada_db);
        self.pico_saida_db = self.pico_saida_db.max(t.pico_saida_db);
        self.protecao_entrada_db = self.protecao_entrada_db.min(t.protecao_entrada_db);
        if t.pico_entrada_db > PICO_ESTOURO_DB {
            self.leituras_estouradas += 1;
        }
        if agora.duration_since(self.inicio) < INTERVALO_DIAGNOSTICO {
            return;
        }
        let underruns_monitor = monitor.map_or(0, |m| m.underruns);
        info!(
            underruns = t.underruns.saturating_sub(self.underruns),
            underruns_monitor = underruns_monitor.saturating_sub(self.underruns_monitor),
            overruns_monitor = monitor.map_or(0, |m| m.overruns),
            latencia_monitor_ms = monitor.map_or(0.0, |m| m.latencia_estimada.valor()),
            overruns = t.overruns.saturating_sub(self.overruns),
            ia_atrasados = t.quadros_ia_atrasados.saturating_sub(self.ia_atrasados),
            ia_processados = t.quadros_ia_processados.saturating_sub(self.ia_processados),
            pico_entrada_db = self.pico_entrada_db,
            leituras_estouradas = self.leituras_estouradas,
            latencia_cadeia_ms = t.latencia_cadeia_ms,
            latencia_ponte_ms = t.latencia_ponte_ms,
            carga_ia = t.carga_ia,
            protecao_entrada_db = self.protecao_entrada_db,
            pico_saida_db = self.pico_saida_db,
            "audio.diagnostico"
        );
        *self = Self {
            underruns: t.underruns,
            overruns: t.overruns,
            ia_atrasados: t.quadros_ia_atrasados,
            ia_processados: t.quadros_ia_processados,
            underruns_monitor,
            ..Self::new(agora)
        };
    }
}

/// Marcador (só em modo dev): enquanto `diagnostico/AUTO` existir, o app grava trechos de
/// 10 s em sequência e guarda cada um numa subpasta, para análise dos cortes na voz.
const MARCADOR_AUTO: &str = "AUTO";

/// Modo dev com o marcador presente: começa outra gravação se nenhuma está em andamento.
#[cfg(debug_assertions)]
fn gravar_continuamente(estado: &EstadoApp, ultimo: &mut Option<Instant>, agora: Instant) {
    let marcador = estado
        .armazenamento
        .raiz()
        .join("diagnostico")
        .join(MARCADOR_AUTO);
    if !marcador.exists() {
        return;
    }
    if ultimo.is_some_and(|inicio| agora.duration_since(inicio) < Duration::from_millis(10_500)) {
        return;
    }
    *ultimo = Some(agora);
    if let Err(erro) = travar(&estado.audio).iniciar_teste() {
        warn!(mensagem = %erro.mensagem, "diagnostico.auto.nao_iniciou");
    }
}

/// Guarda a última gravação do teste em `diagnostico/` na pasta de dados, para análise.
/// Com o marcador de gravação contínua, cada trecho vai para uma subpasta própria.
fn guardar_diagnostico(estado: &EstadoApp) {
    let base = estado.armazenamento.raiz().join("diagnostico");
    let pasta = if base.join(MARCADOR_AUTO).exists() {
        let segundos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        base.join(format!("trecho-{segundos}"))
    } else {
        base.clone()
    };
    if let Err(erro) = fs::create_dir_all(&pasta) {
        warn!(%erro, "diagnostico.pasta.nao_criada");
        return;
    }
    match travar(&estado.audio).exportar_teste(&pasta) {
        Ok(()) => info!(pasta = %pasta.display(), "diagnostico.gravacao.salva"),
        Err(erro) => warn!(mensagem = %erro.mensagem, "diagnostico.gravacao.nao_salva"),
    }
    apagar_trechos_antigos(&base);
}

/// Mantém só os 18 trechos mais recentes (3 minutos) da gravação contínua.
fn apagar_trechos_antigos(base: &Path) {
    let Ok(entradas) = fs::read_dir(base) else {
        return;
    };
    let mut trechos: Vec<PathBuf> = entradas
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|caminho| {
            caminho
                .file_name()
                .and_then(|nome| nome.to_str())
                .is_some_and(|nome| nome.starts_with("trecho-"))
        })
        .collect();
    trechos.sort();
    let excesso = trechos.len().saturating_sub(18);
    for antigo in trechos.iter().take(excesso) {
        if let Err(erro) = fs::remove_dir_all(antigo) {
            warn!(%erro, "diagnostico.trecho.nao_apagado");
        }
    }
}

fn laco(app: &AppHandle) {
    let mut balistica = Balistica::default();
    let mut diagnostico = Diagnostico::new(Instant::now());
    let mut microfonia = ProtecaoMicrofonia::default();
    let mut vigilancia = Vigilancia::default();
    let mut anterior = Instant::now();
    #[cfg(debug_assertions)]
    let mut ultimo_auto: Option<Instant> = None;
    loop {
        thread::sleep(PERIODO);
        let estado = app.state::<EstadoApp>();
        if estado.encerrando.load(Ordering::Acquire) {
            break;
        }
        let agora = Instant::now();
        #[cfg(debug_assertions)]
        gravar_continuamente(&estado, &mut ultimo_auto, agora);
        let amostragem = travar(&estado.audio).amostrar();
        tratar_falhas(app, &estado, &amostragem, agora);
        if amostragem.teste_concluido {
            emitir(app, &TesteMicPronto(travar(&estado.audio).estado_teste()));
            guardar_diagnostico(&estado);
        }
        if let Some(telemetria) = amostragem.telemetria.as_ref() {
            diagnostico.observar(telemetria, amostragem.monitor.as_ref(), agora);
            if microfonia.observar(telemetria, amostragem.monitor.is_some()) {
                travar(&estado.audio).desligar_monitor();
                warn!("audio.microfonia.monitor_desligado");
                emitir(
                    app,
                    &MotorAlerta {
                        tipo: TipoAlerta::Microfonia,
                        mensagem: "Microfonia: o som dos fones estava voltando para o microfone \
                                   (por isso a voz falhava). Desliguei o monitor. Use fones \
                                   fechados, abaixe o volume do monitor ou o nível do microfone \
                                   no Windows antes de ligar de novo."
                            .to_owned(),
                    },
                );
            }
            for alerta in vigilancia.alertas(telemetria, agora) {
                emitir(app, &alerta);
            }
            let pacote = balistica.pacote(
                telemetria,
                amostragem.espectro.clone(),
                agora.duration_since(anterior),
            );
            travar(&estado.canal).enviar(pacote);
        }
        vigiar_rapido(app, &estado, &amostragem, agora);
        anterior = agora;
        salvar_se_preciso(app, &estado, agora);
    }
}

/// Checagens baratas, a 30 Hz: *watchdog* e volta da hibernação.
fn vigiar_rapido(app: &AppHandle, estado: &EstadoApp, amostragem: &Amostragem, agora: Instant) {
    let rodando = *travar(&estado.audio).estado() == EstadoMotor::Rodando;
    let motivo = {
        let mut vigia = travar(&estado.vigia);
        let suspensao = vigia.voltou_de_suspensao(agora, SystemTime::now());
        let blocos = amostragem.telemetria.map_or(0, |t| t.blocos_processados);
        let parado = vigia.observar_blocos(rodando, blocos, agora);
        match (rodando, parado, suspensao) {
            (true, Some(motivo), _) => Some(motivo),
            (true, None, true) => Some(Motivo::VoltouDaHibernacao),
            _ => None,
        }
    };
    if let Some(motivo) = motivo {
        cair(app, estado, motivo, agora);
    }
}

/// Sobe a thread `mixerx-vigia`: as checagens lentas (listar dispositivos, reabrir o áudio,
/// redesenhar a bandeja) ficam longe da telemetria, que nunca engasga por causa delas.
///
/// # Errors
///
/// Se o sistema não deixar criar a thread.
pub fn iniciar_vigia(app: AppHandle) -> IoResult<JoinHandle<()>> {
    thread::Builder::new()
        .name("mixerx-vigia".to_owned())
        .spawn(move || laco_vigia(&app))
}

fn laco_vigia(app: &AppHandle) {
    let mut voltas: u32 = 0;
    loop {
        thread::sleep(PERIODO_VIGIA);
        let estado = app.state::<EstadoApp>();
        if estado.encerrando.load(Ordering::Acquire) {
            break;
        }
        vigiar_lento(app, &estado, Instant::now());
        voltas = voltas.wrapping_add(1);
        if voltas.is_multiple_of(VOLTAS_POR_SEGUNDO) {
            bandeja::atualizar(app);
        }
    }
}

/// Presença dos dispositivos (a cada 2 s) e reconexão com espera crescente.
fn vigiar_lento(app: &AppHandle, estado: &EstadoApp, agora: Instant) {
    let (estado_motor, (entrada, saida)) = {
        let audio = travar(&estado.audio);
        (audio.estado().clone(), audio.ids_em_uso())
    };
    if estado_motor == EstadoMotor::Rodando {
        let verificar = travar(&estado.vigia).hora_de_verificar_presenca(agora);
        // Listar dispositivos é lento: sem nenhum lock nas mãos.
        if verificar && !dispositivos_presentes(entrada.as_ref(), saida.as_ref()) {
            cair(app, estado, Motivo::DispositivoSumiu, agora);
        }
        return;
    }
    let EstadoMotor::Reconectando { motivo, .. } = estado_motor else {
        // Parado pelo usuário ou falha definitiva: ninguém tenta reconectar.
        travar(&estado.vigia).encerrar(agora);
        return;
    };
    {
        let mut vigia = travar(&estado.vigia);
        if vigia.reconectando().is_none() {
            vigia.iniciar_reconexao(agora);
        }
        if !vigia.hora_de_tentar(agora) {
            return;
        }
    }
    match estado.reiniciar_audio() {
        Ok(status) => {
            travar(&estado.vigia).encerrar(Instant::now());
            info!("audio.reconectado");
            if let Some(entrada) = status.entrada.as_ref() {
                emitir(
                    app,
                    &DispositivoReconectado {
                        direcao: Direcao::Entrada,
                        nome: entrada.nome.clone(),
                    },
                );
            }
            emitir(app, &MotorEstado(status));
        }
        Err(erro) => {
            let tentativas = travar(&estado.vigia).falhou(Instant::now());
            let status = {
                let mut audio = travar(&estado.audio);
                audio.marcar_reconectando(tentativas, motivo);
                audio.status()
            };
            info!(tentativas, mensagem = %erro.mensagem, "audio.reconexao.falhou");
            emitir(app, &MotorEstado(status));
        }
    }
}

/// O áudio caiu: fecha tudo, avisa e agenda a reconexão.
fn cair(app: &AppHandle, estado: &EstadoApp, motivo: Motivo, agora: Instant) {
    warn!(?motivo, "audio.caiu");
    let status = {
        let mut audio = travar(&estado.audio);
        audio.marcar_reconectando(0, motivo.mensagem().to_owned());
        audio.status()
    };
    travar(&estado.vigia).iniciar_reconexao(agora);
    emitir(app, &MotorEstado(status));
}

fn tratar_falhas(app: &AppHandle, estado: &EstadoApp, amostragem: &Amostragem, agora: Instant) {
    let Some(falha) = amostragem
        .falhas
        .iter()
        .find(|falha| falha.falha == FalhaFluxo::Desconectado)
    else {
        return;
    };
    let nome = travar(&estado.audio).nome(falha.direcao);
    emitir(
        app,
        &DispositivoDesconectado {
            direcao: falha.direcao,
            nome,
        },
    );
    if falha.direcao == Direcao::Monitor {
        travar(&estado.audio).desligar_monitor();
        return;
    }
    cair(app, estado, Motivo::DispositivoSumiu, agora);
}

fn salvar_se_preciso(app: &AppHandle, estado: &EstadoApp, agora: Instant) {
    let mut sessao = travar(&estado.presets);
    match sessao.tique(agora) {
        Ok(true) => {
            let atual = sessao.atual();
            drop(sessao);
            estado.lembrar_preset_ativo(&atual.preset.id);
            emitir(app, &PresetAlterado(atual));
        }
        Ok(false) => {}
        Err(erro) => warn!(%erro, "presets.salvamento_automatico.falhou"),
    }
}

/// Emite um evento e registra se falhar.
pub fn emitir<E: Event + Serialize + Clone>(app: &AppHandle, evento: &E) {
    if let Err(erro) = evento.emit(app) {
        warn!(%erro, evento = E::NAME, "evento.nao_emitido");
    }
}
