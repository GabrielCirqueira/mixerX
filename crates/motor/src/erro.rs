//! Erros da API de controle do motor.

use thiserror::Error;

/// Falhas ao enviar comandos ao motor de áudio.
#[derive(Debug, Error)]
pub enum ErroMotor {
    /// A thread de áudio não está consumindo comandos (parada ou sobrecarregada).
    #[error("O motor de áudio não está respondendo: a fila de comandos está cheia.")]
    FilaDeComandosCheia,

    /// O índice não corresponde a nenhum efeito da cadeia ativa.
    #[error("O efeito de posição {indice} não existe na cadeia atual ({quantidade} efeitos).")]
    EfeitoInexistente {
        /// Posição pedida.
        indice: usize,
        /// Quantidade de efeitos na cadeia ativa.
        quantidade: usize,
    },

    /// O efeito é obrigatório (o limiter de segurança) e não pode ser desligado.
    #[error("O efeito de posição {indice} é obrigatório e não pode ser desligado.")]
    EfeitoObrigatorio {
        /// Posição pedida.
        indice: usize,
    },

    /// O modelo de supressão de ruído não carregou (o resto da cadeia segue funcionando).
    #[error("A supressão de ruído não pôde ser iniciada: {detalhe}")]
    SupressaoRuidoIndisponivel {
        /// Causa reportada pelo modelo ou pelo sistema.
        detalhe: String,
    },
}
