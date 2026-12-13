//! Thread `mixerx-telemetria`: a ~30 Hz lê o motor, envia o pacote pelo `Channel` da
//! interface, emite alertas e eventos de dispositivo e dispara o salvamento automático.

use std::io::Result as IoResult;
use std::sync::atomic::Ordering;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use dispositivos::FalhaFluxo;
use motor::{MedidorBalistico, TelemetriaAudio};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager};
use tauri_specta::Event;
use tracing::{info, warn};

use crate::bandeja;
use crate::ciclo_vida::{Amostragem, Direcao, EstadoMotor};
use crate::estado::{travar, EstadoApp};
use crate::eventos::{
    DispositivoDesconectado, DispositivoReconectado, MotorAlerta, MotorEstado, PresetAlterado,
    TesteMicPronto, TipoAlerta,
};
use crate::vigia::{Motivo, Vigia};

/// Período de envio (≈ 30 Hz).
pub const PERIODO: Duration = Duration::from_millis(33);
/// Quadros por segundo da thread (para tarefas de 1 em 1 s, como a bandeja).
const QUADROS_POR_SEGUNDO: u32 = 30;
/// Carga a partir da qual avisamos sobrecarga.
const CARGA_ALERTA: f32 = 0.9;
/// Intervalo mínimo entre dois alertas do mesmo tipo.
const INTERVALO_ALERTA: Duration = Duration::from_secs(10);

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

fn laco(app: &AppHandle) {
    let mut balistica = Balistica::default();
    let mut vigilancia = Vigilancia::default();
    let mut anterior = Instant::now();
    let mut vigia = Vigia::new(anterior, SystemTime::now());
    let mut quadros: u32 = 0;
    loop {
        thread::sleep(PERIODO);
        let estado = app.state::<EstadoApp>();
        if estado.encerrando.load(Ordering::Acquire) {
            break;
        }
        let agora = Instant::now();
        let amostragem = travar(&estado.audio).amostrar();
        tratar_falhas(app, &estado, &amostragem, &mut vigia, agora);
        if amostragem.teste_concluido {
            emitir(app, &TesteMicPronto(travar(&estado.audio).estado_teste()));
        }
        if let Some(telemetria) = amostragem.telemetria.as_ref() {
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
        vigiar(app, &estado, &amostragem, &mut vigia, agora);
        anterior = agora;
        salvar_se_preciso(app, &estado, agora);
        quadros = quadros.wrapping_add(1);
        if quadros.is_multiple_of(QUADROS_POR_SEGUNDO) {
            bandeja::atualizar(app);
        }
    }
}

/// *Watchdog*, hibernação, presença dos dispositivos e reconexão com espera crescente.
fn vigiar(
    app: &AppHandle,
    estado: &EstadoApp,
    amostragem: &Amostragem,
    vigia: &mut Vigia,
    agora: Instant,
) {
    let estado_motor = travar(&estado.audio).estado().clone();
    let rodando = estado_motor == EstadoMotor::Rodando;
    let suspensao = vigia.voltou_de_suspensao(agora, SystemTime::now());
    if rodando {
        let blocos = amostragem.telemetria.map_or(0, |t| t.blocos_processados);
        if let Some(motivo) = vigia.observar_blocos(true, blocos, agora) {
            cair(app, estado, vigia, motivo, agora);
            return;
        }
        if suspensao {
            cair(app, estado, vigia, Motivo::VoltouDaHibernacao, agora);
            return;
        }
        if vigia.hora_de_verificar_presenca(agora)
            && !travar(&estado.audio).dispositivos_presentes()
        {
            cair(app, estado, vigia, Motivo::DispositivoSumiu, agora);
        }
        return;
    }
    vigia.observar_blocos(false, 0, agora);
    let EstadoMotor::Reconectando { motivo, .. } = estado_motor else {
        // Parado pelo usuário ou falha definitiva: ninguém tenta reconectar.
        vigia.encerrar(agora);
        return;
    };
    if vigia.reconectando().is_none() {
        vigia.iniciar_reconexao(agora);
    }
    if !vigia.hora_de_tentar(agora) {
        return;
    }
    match estado.reiniciar_audio() {
        Ok(status) => {
            vigia.encerrar(agora);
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
            let tentativas = vigia.falhou(agora);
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
fn cair(app: &AppHandle, estado: &EstadoApp, vigia: &mut Vigia, motivo: Motivo, agora: Instant) {
    warn!(?motivo, "audio.caiu");
    let status = {
        let mut audio = travar(&estado.audio);
        audio.marcar_reconectando(0, motivo.mensagem().to_owned());
        audio.status()
    };
    vigia.iniciar_reconexao(agora);
    emitir(app, &MotorEstado(status));
}

fn tratar_falhas(
    app: &AppHandle,
    estado: &EstadoApp,
    amostragem: &Amostragem,
    vigia: &mut Vigia,
    agora: Instant,
) {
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
    cair(app, estado, vigia, Motivo::DispositivoSumiu, agora);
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
