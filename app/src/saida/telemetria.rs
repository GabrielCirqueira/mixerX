//! Medidores do mixer dos fones: balística, pacote para a interface e salvamento automático.

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::time::{Duration, Instant};

use motor::{MedidorBalistico, TelemetriaSaida};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::ipc::Channel;
use tauri::AppHandle;
use tracing::warn;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};
use crate::eventos::{PresetSaidaAlterado, SaidaEstado};
use crate::telemetria::{emitir, Medidor};

const MENSAGEM_QUEDA: &str =
    "Os fones ou a fonte do som foram desconectados. Ligue o mixer de novo.";

/// Medidores enviados à interface a cada leitura.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PacoteSaida {
    /// Canal esquerdo.
    pub esquerdo: Medidor,
    /// Canal direito.
    pub direito: Medidor,
    /// Redução do compressor em dB (0 ou negativo).
    pub reducao_compressor_db: f32,
    /// Redução do limiter em dB (0 ou negativo).
    pub reducao_limiter_db: f32,
    /// Fração do tempo do bloco gasta processando.
    pub carga_cpu: f32,
    /// Atraso estimado da ponte, em milissegundos.
    pub latencia_ms: f32,
    /// Vezes em que a saída ficou sem amostras.
    pub underruns: u64,
}

/// Canal por onde os medidores chegam à interface.
#[derive(Default)]
pub struct CanalSaida(Option<Channel<PacoteSaida>>);

impl CanalSaida {
    /// Passa a enviar os medidores por este canal.
    pub fn abrir(&mut self, canal: Channel<PacoteSaida>) {
        self.0 = Some(canal);
    }

    /// Envia um pacote; se a interface fechou o canal, ele é descartado.
    pub fn enviar(&mut self, pacote: PacoteSaida) {
        if let Some(canal) = &self.0 {
            if canal.send(pacote).is_err() {
                self.0 = None;
            }
        }
    }
}

impl Debug for CanalSaida {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> FmtResult {
        formatador
            .debug_struct("CanalSaida")
            .field("aberto", &self.0.is_some())
            .finish()
    }
}

/// Segura o nível e o pico de cada canal para a interface desenhar com inércia.
#[derive(Debug, Default)]
pub struct BalisticaSaida {
    esquerdo_rms: MedidorBalistico,
    esquerdo_pico: MedidorBalistico,
    direito_rms: MedidorBalistico,
    direito_pico: MedidorBalistico,
}

impl BalisticaSaida {
    /// Converte a telemetria crua do áudio em pacote para a interface.
    pub fn pacote(&mut self, t: &TelemetriaSaida, decorrido: Duration) -> PacoteSaida {
        PacoteSaida {
            esquerdo: Medidor {
                nivel_db: self
                    .esquerdo_rms
                    .atualizar(t.rms_esquerdo_db, decorrido)
                    .nivel_db,
                pico_db: self
                    .esquerdo_pico
                    .atualizar(t.pico_esquerdo_db, decorrido)
                    .pico_db,
            },
            direito: Medidor {
                nivel_db: self
                    .direito_rms
                    .atualizar(t.rms_direito_db, decorrido)
                    .nivel_db,
                pico_db: self
                    .direito_pico
                    .atualizar(t.pico_direito_db, decorrido)
                    .pico_db,
            },
            reducao_compressor_db: t.reducao_compressor_db,
            reducao_limiter_db: t.reducao_limiter_db,
            carga_cpu: t.carga_cpu,
            latencia_ms: t.latencia_ponte_ms,
            underruns: t.underruns,
        }
    }
}

/// Uma volta da thread de telemetria para o mixer dos fones.
pub fn tique(
    app: &AppHandle,
    estado: &EstadoApp,
    balistica: &mut BalisticaSaida,
    decorrido: Duration,
    agora: Instant,
) {
    let amostra = travar(&estado.saida).amostrar();
    if amostra.desconectou {
        let status = {
            let mut saida = travar(&estado.saida);
            saida.marcar_falha(MENSAGEM_QUEDA.to_owned());
            saida.status()
        };
        emitir(app, &SaidaEstado(status));
    }
    if let Some(telemetria) = amostra.telemetria.as_ref() {
        let pacote = balistica.pacote(telemetria, decorrido);
        travar(&estado.canal_saida).enviar(pacote);
    }
    salvar_se_preciso(app, estado, agora);
}

fn salvar_se_preciso(app: &AppHandle, estado: &EstadoApp, agora: Instant) {
    let mut sessao = travar(&estado.sessao_saida);
    match sessao.tique(agora) {
        Ok(true) => {
            let atual = sessao.atual();
            drop(sessao);
            estado.lembrar_preset_saida(&atual.preset.id);
            emitir(app, &PresetSaidaAlterado(atual));
        }
        Ok(false) => {}
        Err(erro) => warn!(%erro, "saida.presets.salvamento_automatico.falhou"),
    }
}

/// Abre o canal de medidores a pedido da interface.
///
/// # Erros
///
/// Nunca falha hoje; mantém `Result` para seguir o contrato dos comandos.
pub fn abrir_canal(estado: &EstadoApp, canal: Channel<PacoteSaida>) -> Result<(), ErroComando> {
    travar(&estado.canal_saida).abrir(canal);
    Ok(())
}
