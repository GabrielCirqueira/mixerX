use std::time::Duration;

use triple_buffer::{triple_buffer, Input, Output};

pub const PISO_MEDIDOR_DB: f32 = -60.0;
pub const RETENCAO_PICO_MS: u64 = 1_500;
pub const QUEDA_DB_POR_SEGUNDO: f32 = 20.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ReducaoGanho {
    pub gate_db: f32,
    pub compressor_db: f32,
    pub de_esser_db: f32,
    pub limiter_db: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TelemetriaAudio {
    pub pico_entrada_db: f32,
    pub rms_entrada_db: f32,
    pub pico_saida_db: f32,
    pub rms_saida_db: f32,
    pub reducao: ReducaoGanho,
    pub voz_ativa: bool,
    pub carga_cpu: f32,
    pub latencia_cadeia_ms: f32,
    pub blocos_processados: u64,
    pub efeitos_isolados: u64,
    pub blocos_em_bypass_forcado: u64,
    pub entradas_saneadas: u64,
    pub underruns: u64,
    pub overruns: u64,
    pub latencia_ponte_ms: f32,
    pub quadros_ia_processados: u64,
    pub quadros_ia_atrasados: u64,
    pub carga_ia: f32,
    pub gravacao_progresso: f32,
    pub protecao_entrada_db: f32,
}

#[must_use]
pub fn criar_canal_telemetria() -> (Input<TelemetriaAudio>, Output<TelemetriaAudio>) {
    triple_buffer(&TelemetriaAudio::default())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeituraMedidor {
    pub nivel_db: f32,
    pub pico_db: f32,
}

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
