//! Telemetria do áudio (publicada a cada bloco) e balística dos medidores (thread de controle).

use std::time::Duration;

use triple_buffer::{triple_buffer, Input, Output};

/// Piso de exibição dos medidores, em dBFS.
pub const PISO_MEDIDOR_DB: f32 = -60.0;
/// Tempo em que o pico fica retido antes de cair.
pub const RETENCAO_PICO_MS: u64 = 1_500;
/// Velocidade de queda do nível exibido e do pico após a retenção.
pub const QUEDA_DB_POR_SEGUNDO: f32 = 20.0;

/// Redução de ganho atual de cada efeito dinâmico, em dB (0 = sem redução, negativo = reduzindo).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ReducaoGanho {
    /// Noise gate.
    pub gate_db: f32,
    /// Compressor.
    pub compressor_db: f32,
    /// De-esser.
    pub de_esser_db: f32,
    /// Limiter.
    pub limiter_db: f32,
}

/// Medidas e contadores de um bloco, lidos pela thread de controle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TelemetriaAudio {
    /// Pico de entrada do bloco, em dBFS.
    pub pico_entrada_db: f32,
    /// RMS de entrada do bloco, em dBFS.
    pub rms_entrada_db: f32,
    /// Pico de saída do bloco, em dBFS.
    pub pico_saida_db: f32,
    /// RMS de saída do bloco, em dBFS.
    pub rms_saida_db: f32,
    /// Redução de ganho de cada efeito dinâmico.
    pub reducao: ReducaoGanho,
    /// Se o gate está aberto (há voz).
    pub voz_ativa: bool,
    /// Tempo gasto no bloco dividido pelo tempo que o bloco representa (1,0 = no limite).
    pub carga_cpu: f32,
    /// Latência somada dos efeitos ativos, em milissegundos.
    pub latencia_cadeia_ms: f32,
    /// Blocos processados desde a criação do motor.
    pub blocos_processados: u64,
    /// Vezes em que um efeito produziu `NaN`/infinito e foi isolado.
    pub efeitos_isolados: u64,
    /// Blocos em que algum efeito estava em bypass forçado.
    pub blocos_em_bypass_forcado: u64,
    /// Blocos de entrada que chegaram com `NaN`/infinito e foram saneados.
    pub entradas_saneadas: u64,
    /// Vezes em que a saída ficou sem amostra (preenchido pelo controle a partir da ponte).
    pub underruns: u64,
    /// Blocos descartados com o ring cheio (preenchido pelo controle a partir da ponte).
    pub overruns: u64,
    /// Latência estimada da ponte entre dispositivos, em milissegundos (idem).
    pub latencia_ponte_ms: f32,
    /// Quadros inferidos pela IA de ruído (preenchido pelo controle).
    pub quadros_ia_processados: u64,
    /// Quadros em que o resultado da IA atrasou e o áudio saiu sem processar (idem).
    pub quadros_ia_atrasados: u64,
    /// Tempo médio de inferência ÷ 10 ms (idem; 1,0 = no limite do tempo real).
    pub carga_ia: f32,
    /// Fração gravada do teste A/B (0 quando não está gravando).
    pub gravacao_progresso: f32,
    /// Quanto a proteção de entrada está abaixando o microfone que chega acima de 0 dBFS,
    /// em dB (0 = sem excesso).
    pub protecao_entrada_db: f32,
}

/// Cria o buffer triplo lock-free da telemetria.
#[must_use]
pub fn criar_canal_telemetria() -> (Input<TelemetriaAudio>, Output<TelemetriaAudio>) {
    triple_buffer(&TelemetriaAudio::default())
}

/// O que um medidor deve desenhar neste quadro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeituraMedidor {
    /// Nível exibido (sobe na hora, cai devagar), em dBFS.
    pub nivel_db: f32,
    /// Marca de pico retida, em dBFS.
    pub pico_db: f32,
}

/// Balística de um medidor: subida instantânea, queda suave e *peak hold*.
///
/// Roda na thread de controle (ou na interface), nunca no áudio.
#[derive(Debug, Clone, Copy)]
pub struct MedidorBalistico {
    nivel_db: f32,
    pico_db: f32,
    desde_pico: Duration,
}

impl Default for MedidorBalistico {
    fn default() -> Self {
        Self {
            nivel_db: PISO_MEDIDOR_DB,
            pico_db: PISO_MEDIDOR_DB,
            desde_pico: Duration::ZERO,
        }
    }
}

impl MedidorBalistico {
    /// Incorpora uma medida nova, `decorrido` depois da anterior.
    pub fn atualizar(&mut self, medida_db: f32, decorrido: Duration) -> LeituraMedidor {
        let medida = if medida_db.is_finite() {
            medida_db.max(PISO_MEDIDOR_DB)
        } else {
            PISO_MEDIDOR_DB
        };
        let queda = QUEDA_DB_POR_SEGUNDO * decorrido.as_secs_f32();
        self.nivel_db = medida.max(self.nivel_db - queda);

        self.desde_pico += decorrido;
        if medida >= self.pico_db {
            self.pico_db = medida;
            self.desde_pico = Duration::ZERO;
        } else if self.desde_pico > Duration::from_millis(RETENCAO_PICO_MS) {
            self.pico_db = (self.pico_db - queda).max(self.nivel_db);
        }
        LeituraMedidor {
            nivel_db: self.nivel_db,
            pico_db: self.pico_db,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUADRO: Duration = Duration::from_millis(33);

    #[test]
    fn nivel_sobe_na_hora_e_cai_devagar() {
        let mut medidor = MedidorBalistico::default();
        assert!((medidor.atualizar(-6.0, QUADRO).nivel_db + 6.0).abs() < 1e-3);
        let depois = medidor.atualizar(-60.0, Duration::from_millis(100));
        assert!(
            (depois.nivel_db - (-8.0)).abs() < 1e-3,
            "{}",
            depois.nivel_db
        );
    }

    #[test]
    fn pico_fica_retido_por_um_segundo_e_meio_e_depois_cai() {
        let mut medidor = MedidorBalistico::default();
        medidor.atualizar(-3.0, QUADRO);
        let mut leitura = medidor.atualizar(-40.0, QUADRO);
        for _ in 0..40 {
            leitura = medidor.atualizar(-40.0, QUADRO);
        }
        assert!(
            (leitura.pico_db + 3.0).abs() < 1e-3,
            "retido aos ~1,4 s: {}",
            leitura.pico_db
        );
        for _ in 0..10 {
            leitura = medidor.atualizar(-40.0, QUADRO);
        }
        assert!(
            leitura.pico_db < -3.5,
            "caindo após 1,5 s: {}",
            leitura.pico_db
        );
        assert!(leitura.pico_db >= leitura.nivel_db);
    }

    #[test]
    fn medida_invalida_vira_piso() {
        let mut medidor = MedidorBalistico::default();
        let leitura = medidor.atualizar(f32::NAN, QUADRO);
        assert!((leitura.nivel_db - PISO_MEDIDOR_DB).abs() < f32::EPSILON);
    }
}
