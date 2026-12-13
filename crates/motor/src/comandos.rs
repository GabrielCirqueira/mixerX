use crate::cadeia::Cadeia;

/// Eventos discretos enviados da interface para a thread de áudio via fila `rtrb`.
pub enum ComandoMotor {
    SubstituirCadeia(Cadeia),
    ResetarEstado,
}

/// Cria o par produtor/consumidor lock-free para envio de comandos à thread de áudio.
pub fn criar_canal_comandos(
    capacidade: usize,
) -> (rtrb::Producer<ComandoMotor>, rtrb::Consumer<ComandoMotor>) {
    rtrb::RingBuffer::new(capacidade)
}
