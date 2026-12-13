//! Erros de leitura, escrita, validação e migração de presets.

use std::io::Error as ErroIo;
use std::path::PathBuf;

use serde_json::Error as ErroJson;
use thiserror::Error;

/// Falhas de presets e da configuração do app. As mensagens vão para a interface.
#[derive(Debug, Error)]
pub enum ErroPreset {
    /// O JSON está malformado ou não tem o formato de um preset.
    #[error("O arquivo não é um preset válido: {0}")]
    Serializacao(#[from] ErroJson),

    /// Falha de disco (permissão, disco cheio, arquivo sumiu).
    #[error("Não foi possível acessar \"{caminho}\": {origem}")]
    Io {
        /// Arquivo ou pasta envolvidos.
        caminho: PathBuf,
        /// Erro do sistema.
        #[source]
        origem: ErroIo,
    },

    /// O preset foi salvo por uma versão mais nova do `MixerX`.
    #[error("O preset usa o formato {versao}, mais novo que este MixerX (formato {suportada}). Atualize o app.")]
    VersaoFutura {
        /// Versão do arquivo.
        versao: u32,
        /// Versão mais nova que este app entende.
        suportada: u32,
    },

    /// Nenhum preset com esse id.
    #[error("O preset pedido não existe mais.")]
    NaoEncontrado {
        /// Id procurado.
        id: String,
    },

    /// Presets de fábrica não podem ser alterados nem apagados (duplique para editar).
    #[error("\"{nome}\" é um preset de fábrica e não pode ser alterado. Duplique-o para editar.")]
    SomenteLeitura {
        /// Nome do preset.
        nome: String,
    },

    /// Nome vazio, longo demais ou só com espaços.
    #[error("O nome do preset precisa ter de 1 a {maximo} caracteres.")]
    NomeInvalido {
        /// Tamanho máximo.
        maximo: usize,
    },

    /// Id que não é um UUID (protege contra caminhos como `../`).
    #[error("Identificador de preset inválido.")]
    IdInvalido,

    /// Número não finito (NaN ou infinito) num campo do preset.
    #[error("O campo \"{campo}\" do preset tem um valor inválido.")]
    ValorInvalido {
        /// Caminho do campo no JSON.
        campo: &'static str,
    },
}
