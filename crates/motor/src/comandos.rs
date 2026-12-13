//! Canal lock-free de comandos enviados da thread de controle para a thread de áudio.

use rtrb::{Consumer, Producer, RingBuffer};

use crate::cadeia::Cadeia;

/// Eventos discretos enviados da interface para a thread de áudio via fila `rtrb`.
#[derive(Debug)]
pub enum ComandoMotor {
    /// Substitui a cadeia ativa por uma nova cadeia já pré-alocada.
    SubstituirCadeia(Cadeia),
    /// Limpa o estado interno dos processadores ativos.
    ResetarEstado,
}

/// Cria o par produtor/consumidor lock-free para envio de comandos à thread de áudio.
pub fn criar_canal_comandos(capacidade: usize) -> (Producer<ComandoMotor>, Consumer<ComandoMotor>) {
    RingBuffer::new(capacidade)
}
