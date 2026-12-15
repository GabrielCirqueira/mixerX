use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ErroDsp {
    #[error("O valor informado não é um número finito.")]
    ValorNaoFinito,

    #[error("O nível de {valor} dB está fora da faixa permitida (-120.0 a +48.0 dB).")]
    DecibeisForaDaFaixa { valor: f32 },

    #[error("O fator de ganho linear ({valor}) não pode ser negativo.")]
    GanhoLinearNegativo { valor: f32 },

    #[error("A frequência de {valor} Hz deve ser maior que zero.")]
    FrequenciaInvalida { valor: f32 },

    #[error("A frequência de {valor} Hz deve ficar abaixo do limite de Nyquist ({nyquist} Hz).")]
    FrequenciaAcimaDeNyquist { valor: f32, nyquist: f32 },

    #[error("O tempo de {valor} ms não pode ser negativo.")]
    TempoNegativo { valor: f32 },

    #[error("A taxa de amostragem de {valor} Hz não é suportada (use de 8000 a 192000 Hz).")]
    TaxaAmostragemNaoSuportada { valor: u32 },

    #[error("O fator Q {valor} está fora da faixa permitida (0,1 a 10).")]
    FatorQForaDaFaixa { valor: f32 },

    #[error("A razão de compressão {valor}:1 está fora da faixa permitida (1:1 a 20:1).")]
    RazaoForaDaFaixa { valor: f32 },

    #[error("A força de supressão de {valor} dB está fora da faixa permitida (0 a 100 dB).")]
    ForcaForaDaFaixa { valor: f32 },

    #[error("Falha no modelo de supressão de ruído: {detalhe}")]
    ModeloDeRuido { detalhe: String },
}
