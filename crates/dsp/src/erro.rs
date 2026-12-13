//! Erros tipados de validação de unidades e processamento do núcleo de DSP.

use thiserror::Error;

/// Falhas de validação de parâmetros físicos no crate `dsp`.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ErroDsp {
    /// O número informado é `NaN` ou infinito (`±inf`).
    #[error("O valor informado não é um número finito.")]
    ValorNaoFinito,

    /// O nível em decibéis está fora do intervalo permitido (`-120.0..=48.0` dB).
    #[error("O nível de {valor} dB está fora da faixa permitida (-120.0 a +48.0 dB).")]
    DecibeisForaDaFaixa {
        /// Valor em dB rejeitado na validação.
        valor: f32,
    },

    /// O fator multiplicativo de ganho linear é menor que zero.
    #[error("O fator de ganho linear ({valor}) não pode ser negativo.")]
    GanhoLinearNegativo {
        /// Valor linear negativo rejeitado.
        valor: f32,
    },

    /// A frequência em Hertz é menor ou igual a zero.
    #[error("A frequência de {valor} Hz deve ser maior que zero.")]
    FrequenciaInvalida {
        /// Frequência não positiva rejeitada.
        valor: f32,
    },

    /// A frequência em Hertz atinge ou ultrapassa metade da taxa de amostragem.
    #[error("A frequência de {valor} Hz deve ficar abaixo do limite de Nyquist ({nyquist} Hz).")]
    FrequenciaAcimaDeNyquist {
        /// Frequência solicitada em Hz.
        valor: f32,
        /// Limite de Nyquist da taxa de amostragem alvo em Hz.
        nyquist: f32,
    },

    /// O intervalo de tempo em milissegundos é menor que zero.
    #[error("O tempo de {valor} ms não pode ser negativo.")]
    TempoNegativo {
        /// Tempo negativo rejeitado em ms.
        valor: f32,
    },

    /// A taxa de amostragem não faz parte do conjunto suportado pelo motor (`44100` ou `48000` Hz).
    #[error("A taxa de amostragem de {valor} Hz não é suportada (use 44100 ou 48000 Hz).")]
    TaxaAmostragemNaoSuportada {
        /// Taxa em Hz rejeitada.
        valor: u32,
    },

    /// O fator Q de uma banda do equalizador está fora de `0,1..=10`.
    #[error("O fator Q {valor} está fora da faixa permitida (0,1 a 10).")]
    FatorQForaDaFaixa {
        /// Valor rejeitado.
        valor: f32,
    },

    /// A razão de compressão está fora de `1..=20`.
    #[error("A razão de compressão {valor}:1 está fora da faixa permitida (1:1 a 20:1).")]
    RazaoForaDaFaixa {
        /// Valor rejeitado.
        valor: f32,
    },

    /// A força da supressão de ruído está fora de `0..=100` dB.
    #[error("A força de supressão de {valor} dB está fora da faixa permitida (0 a 100 dB).")]
    ForcaForaDaFaixa {
        /// Valor rejeitado em dB.
        valor: f32,
    },

    /// O modelo de supressão de ruído não carregou ou falhou ao processar um quadro.
    #[error("Falha no modelo de supressão de ruído: {detalhe}")]
    ModeloDeRuido {
        /// Mensagem da biblioteca de inferência.
        detalhe: String,
    },
}
