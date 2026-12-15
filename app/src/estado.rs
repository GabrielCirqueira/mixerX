use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Instant, SystemTime};

use motor::ServicoInferencia;
use presets::{
    Armazenamento, ArmazenamentoSaida, ConfiguracaoApp, FallbackEntrada, OrigemPreset, Preset,
    PresetId, ResumoPreset,
};
use tauri::ipc::Channel;
use tracing::{info, warn};

use crate::ciclo_vida::{ServicoAudio, StatusMotor};
use crate::comandos::vozes::aplicar_voz;
use crate::erro::ErroComando;
use crate::saida::servico::ServicoSaida;
use crate::saida::sessao::SessaoSaida;
use crate::saida::telemetria::CanalSaida;
use crate::sessao::{AjusteEfeito, PresetAtual, SessaoPresets};
use crate::telemetria::PacoteTelemetria;
use crate::vigia::Vigia;

pub fn travar<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn resumo(preset: Preset) -> ResumoPreset {
    ResumoPreset {
        id: preset.id,
        nome: preset.nome,
        origem: OrigemPreset::Usuario,
        alterado_em_ms: preset.alterado_em_ms,
    }
}

#[derive(Default)]
pub struct CanalTelemetria(Option<Channel<PacoteTelemetria>>);

impl CanalTelemetria {
    pub fn abrir(&mut self, canal: Channel<PacoteTelemetria>) {
        self.0 = Some(canal);
    }

    pub fn enviar(&mut self, pacote: PacoteTelemetria) {
        if let Some(canal) = &self.0 {
            if canal.send(pacote).is_err() {
                self.0 = None;
            }
        }
    }
}

impl Debug for CanalTelemetria {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("CanalTelemetria")
            .field("aberto", &self.0.is_some())
            .finish()
    }
}

#[derive(Debug)]
pub struct EstadoApp {
    pub audio: Mutex<ServicoAudio>,
    pub presets: Mutex<SessaoPresets>,
    pub configuracao: Mutex<ConfiguracaoApp>,
    pub armazenamento: Armazenamento,
    pub canal: Mutex<CanalTelemetria>,
    pub saida: Mutex<ServicoSaida>,
    pub sessao_saida: Mutex<SessaoSaida>,
    pub canal_saida: Mutex<CanalSaida>,
    pub encerrando: AtomicBool,
    pub thread_telemetria: Mutex<Option<JoinHandle<()>>>,
    pub vigia: Mutex<Vigia>,
    pub thread_vigia: Mutex<Option<JoinHandle<()>>>,
}

impl EstadoApp {
    pub fn abrir(raiz: PathBuf) -> Result<Self, ErroComando> {
        let armazenamento = Armazenamento::abrir(raiz)?;
        let configuracao = armazenamento
            .carregar_configuracao()
            .unwrap_or_else(|erro| {
                warn!(%erro, "configuracao.corrompida.usando_padrao");
                ConfiguracaoApp::default()
            });
        let sessao =
            SessaoPresets::abrir(armazenamento.clone(), configuracao.preset_ativo.as_ref());
        let armazenamento_saida = ArmazenamentoSaida::abrir(armazenamento.raiz())?;
        let sessao_saida = SessaoSaida::abrir(
            armazenamento_saida,
            configuracao.saida_fones.preset_ativo.as_ref(),
        );
        info!(raiz = %armazenamento.raiz().display(), preset = %sessao.preset().nome, "app.estado.aberto");
        Ok(Self {
            audio: Mutex::new(ServicoAudio::new()?),
            presets: Mutex::new(sessao),
            configuracao: Mutex::new(configuracao),
            armazenamento,
            canal: Mutex::new(CanalTelemetria::default()),
            saida: Mutex::new(ServicoSaida::new()?),
            sessao_saida: Mutex::new(sessao_saida),
            canal_saida: Mutex::new(CanalSaida::default()),
            encerrando: AtomicBool::new(false),
            thread_telemetria: Mutex::new(None),
            vigia: Mutex::new(Vigia::new(Instant::now(), SystemTime::now())),
            thread_vigia: Mutex::new(None),
        })
    }

    pub fn subir_audio(&self) -> Result<StatusMotor, ErroComando> {
        let voz = travar(&self.configuracao).voz;
        aplicar_voz(self, voz);
        let ruido = Arc::clone(travar(&self.audio).controle().parametros().ruido());
        match ServicoInferencia::iniciar(ruido) {
            Ok(servico) => travar(&self.audio).instalar_supressao_ruido(servico),
            Err(erro) => warn!(%erro, "audio.ia.indisponivel"),
        }
        self.reiniciar_audio()
    }

    pub fn reiniciar_audio(&self) -> Result<StatusMotor, ErroComando> {
        let (entrada, saida, usar_padrao) = {
            let configuracao = travar(&self.configuracao);
            (
                configuracao.dispositivo_entrada.clone(),
                configuracao.dispositivo_saida.clone(),
                configuracao.fallback_entrada == FallbackEntrada::UsarPadrao,
            )
        };
        let sessao = travar(&self.presets);
        let mut audio = travar(&self.audio);
        audio.iniciar(
            entrada.as_deref(),
            saida.as_deref(),
            usar_padrao,
            sessao.preset(),
        )?;
        Ok(audio.status())
    }

    pub fn alterar_configuracao(
        &self,
        alterar: impl FnOnce(&mut ConfiguracaoApp),
    ) -> Result<ConfiguracaoApp, ErroComando> {
        let mut configuracao = travar(&self.configuracao);
        alterar(&mut configuracao);
        self.armazenamento.salvar_configuracao(&configuracao)?;
        Ok(configuracao.clone())
    }

    pub fn lembrar_preset_ativo(&self, id: &PresetId) {
        let resultado = self.alterar_configuracao(|configuracao| {
            configuracao.preset_ativo = Some(id.clone());
        });
        if let Err(erro) = resultado {
            warn!(mensagem = %erro.mensagem, "configuracao.preset_ativo.nao_salvo");
        }
    }

    pub fn aplicar_preset_atual(&self) -> Result<(), ErroComando> {
        let sessao = travar(&self.presets);
        travar(&self.audio).aplicar_preset(sessao.preset())
    }

    pub fn status_motor(&self) -> StatusMotor {
        travar(&self.audio).status()
    }

    pub fn parar_audio(&self) {
        travar(&self.audio).parar();
    }

    pub fn definir_bypass(&self, bypass: bool) -> Result<PresetAtual, ErroComando> {
        let mut sessao = travar(&self.presets);
        let preset = sessao.definir_bypass(bypass, Instant::now());
        travar(&self.audio).aplicar_preset(preset)?;
        Ok(sessao.atual())
    }

    pub fn ajustar_efeito(&self, ajuste: AjusteEfeito) -> Result<PresetAtual, ErroComando> {
        let mut sessao = travar(&self.presets);
        let preset = sessao.ajustar(ajuste, Instant::now());
        travar(&self.audio).aplicar_preset(preset)?;
        Ok(sessao.atual())
    }

    pub fn trocar_preset(&self, id: &PresetId) -> Result<PresetAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.presets);
            let preset = sessao.trocar(id)?;
            travar(&self.audio).aplicar_preset(preset)?;
            sessao.atual()
        };
        self.lembrar_preset_ativo(&atual.preset.id);
        Ok(atual)
    }

    pub fn salvar_preset(&self) -> Result<PresetAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.presets);
            sessao.salvar_pendente()?;
            sessao.atual()
        };
        self.lembrar_preset_ativo(&atual.preset.id);
        Ok(atual)
    }

    pub fn salvar_preset_como(&self, nome: &str) -> Result<PresetAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.presets);
            sessao.salvar_como(nome)?;
            sessao.atual()
        };
        self.lembrar_preset_ativo(&atual.preset.id);
        Ok(atual)
    }

    pub fn renomear_preset(&self, id: &PresetId, nome: &str) -> Result<PresetAtual, ErroComando> {
        let mut sessao = travar(&self.presets);
        sessao.renomear(id, nome)?;
        Ok(sessao.atual())
    }

    pub fn duplicar_preset(&self, id: &PresetId) -> Result<ResumoPreset, ErroComando> {
        let copia = travar(&self.presets).duplicar(id)?;
        Ok(resumo(copia))
    }

    pub fn apagar_preset(&self, id: &PresetId) -> Result<PresetAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.presets);
            if sessao.apagar(id)? {
                travar(&self.audio).aplicar_preset(sessao.preset())?;
            }
            sessao.atual()
        };
        self.lembrar_preset_ativo(&atual.preset.id);
        Ok(atual)
    }

    pub fn importar_preset(&self, caminho: &Path) -> Result<ResumoPreset, ErroComando> {
        Ok(resumo(travar(&self.presets).importar(caminho)?))
    }

    pub fn encerrar(&self) {
        if let Err(erro) = travar(&self.presets).salvar_pendente() {
            warn!(%erro, "presets.salvar_ao_sair.falhou");
        }
        if let Err(erro) = travar(&self.sessao_saida).salvar_pendente() {
            warn!(%erro, "saida.presets.salvar_ao_sair.falhou");
        }
        travar(&self.saida).parar();
        travar(&self.audio).parar();
        info!("app.encerrado");
    }
}
