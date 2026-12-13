/// Snapshot de medição enviado da thread de áudio para a interface via `triple_buffer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TelemetriaAudio {
    pub pico_entrada_db: f32,
    pub pico_saida_db: f32,
    pub latencia_estimada_ms: f32,
}

/// Cria o buffer triplo lock-free para leitura de medidores pela interface.
pub fn criar_canal_telemetria() -> (
    triple_buffer::Input<TelemetriaAudio>,
    triple_buffer::Output<TelemetriaAudio>,
) {
    triple_buffer::triple_buffer(&TelemetriaAudio::default())
}
