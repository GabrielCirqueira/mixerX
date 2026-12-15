use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroMotor {
    #[error("O motor de áudio não está respondendo: a fila de comandos está cheia.")]
    FilaDeComandosCheia,

    #[error("O efeito de posição {indice} não existe na cadeia atual ({quantidade} efeitos).")]
    EfeitoInexistente { indice: usize, quantidade: usize },

    #[error("O efeito de posição {indice} é obrigatório e não pode ser desligado.")]
    EfeitoObrigatorio { indice: usize },

    #[error("A banda {indice} do equalizador não existe (são {quantidade}).")]
    BandaInexistente { indice: usize, quantidade: usize },

    #[error("Grave o teste do microfone (10 s) antes de tocar ou exportar.")]
    SemGravacao,

    #[error("A supressão de ruído não pôde ser iniciada: {detalhe}")]
    SupressaoRuidoIndisponivel { detalhe: String },
}
