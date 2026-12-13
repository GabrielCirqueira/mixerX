//! Canal lock-free de telemetria e medição publicado pela thread de áudio.

use triple_buffer::{triple_buffer, Input, Output};

/// Snapshot de medição enviado da thread de áudio para a interface via `triple_buffer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TelemetriaAudio {
    /// Pico instantâneo de entrada em dBFS.
    pub pico_entrada_db: f32,
    /// Pico instantâneo de saída em dBFS.
    pub pico_saida_db: f32,
    /// Latência algorítmica total estimada em milissegundos.
    pub latencia_estimada_ms: f32,
}

/// Cria o buffer triplo lock-free para leitura de medidores pela interface.
pub fn criar_canal_telemetria() -> (Input<TelemetriaAudio>, Output<TelemetriaAudio>) {
    triple_buffer(&TelemetriaAudio::default())
}
