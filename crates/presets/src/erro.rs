use std::io::Error as ErroIo;
use std::path::PathBuf;

use serde_json::Error as ErroJson;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErroPreset {
    #[error("O arquivo não é um preset válido: {0}")]
    Serializacao(#[from] ErroJson),

    #[error("Não foi possível acessar \"{caminho}\": {origem}")]
    Io {
        caminho: PathBuf,
        #[source]
        origem: ErroIo,
    },

    #[error("O preset usa o formato {versao}, mais novo que este MixerX (formato {suportada}). Atualize o app.")]
    VersaoFutura { versao: u32, suportada: u32 },

    #[error("O preset pedido não existe mais.")]
    NaoEncontrado { id: String },

    #[error("\"{nome}\" é um preset de fábrica e não pode ser alterado. Duplique-o para editar.")]
    SomenteLeitura { nome: String },

    #[error("O nome do preset precisa ter de 1 a {maximo} caracteres.")]
    NomeInvalido { maximo: usize },

    #[error("Identificador de preset inválido.")]
    IdInvalido,

    #[error("O campo \"{campo}\" do preset tem um valor inválido.")]
    ValorInvalido { campo: &'static str },
}
