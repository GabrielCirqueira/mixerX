//! Snapshot de medição publicado pela thread de áudio a cada bloco (`triple_buffer`).

use triple_buffer::{triple_buffer, Input, Output};

/// Medidas e contadores de um bloco, lidos pela thread de controle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TelemetriaAudio {
    /// Pico de entrada do bloco, em dBFS.
    pub pico_entrada_db: f32,
    /// Pico de saída do bloco, em dBFS.
    pub pico_saida_db: f32,
    /// Latência somada dos efeitos ativos, em milissegundos.
    pub latencia_cadeia_ms: f32,
    /// Blocos processados desde a criação do motor.
    pub blocos_processados: u64,
    /// Vezes em que um efeito produziu `NaN`/infinito e foi isolado.
    pub efeitos_isolados: u64,
    /// Blocos de entrada que chegaram com `NaN`/infinito e foram saneados.
    pub entradas_saneadas: u64,
}

/// Cria o buffer triplo lock-free da telemetria.
#[must_use]
pub fn criar_canal_telemetria() -> (Input<TelemetriaAudio>, Output<TelemetriaAudio>) {
    triple_buffer(&TelemetriaAudio::default())
}
