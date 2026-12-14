//! Unidades físicas tipadas (*newtypes*) usadas em toda a cadeia de áudio.
//!
//! Os tipos deste módulo aplicam o princípio *parse, don't validate*: valores
//! brutos (`f32`, `u32`, `usize`) são validados uma única vez na fronteira via
//! [`TryFrom`] ou construtores dedicados.

use std::fmt;

use crate::erro::ErroDsp;

const DECIBEIS_MINIMO_DB: f32 = -120.0;
// +48 dB cobre o ganho de entrada máximo (+36 dB) com folga; níveis em dBFS nunca passam de 0.
const DECIBEIS_MAXIMO_DB: f32 = 48.0;
const BASE_LOGARITMICA_DB: f32 = 10.0;
const FATOR_AMPLITUDE_DB: f32 = 20.0;
// 10^(-120 / 20) = 10^(-6): limiar linear correspondente a Decibeis::SILENCIO.
const GANHO_LINEAR_SILENCIO: f32 = 1.0e-6;

const TAXA_44100_HZ: u32 = 44_100;
const TAXA_48000_HZ: u32 = 48_000;
/// Taxas que os dispositivos costumam usar; o motor converte qualquer uma para 48 kHz.
///
/// Placas Realtek, por exemplo, vêm de fábrica com o microfone a 96 kHz.
const TAXAS_DISPOSITIVO_HZ: [u32; 11] = [
    8_000, 11_025, 16_000, 22_050, 32_000, 44_100, 48_000, 88_200, 96_000, 176_400, 192_000,
];
const METADE_NYQUIST: f32 = 0.5;
const MILISSEGUNDOS_POR_SEGUNDO: f32 = 1_000.0;

/// Nível logarítmico em decibéis relativo ao fundo de escala (`-120.0..=48.0` dB).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Decibeis(f32);

impl Decibeis {
    /// Piso de silêncio prático adotado pelo motor (`-120.0` dB).
    pub const SILENCIO: Self = Self(DECIBEIS_MINIMO_DB);

    /// Ganho unitário sem atenuação nem reforço (`0.0` dB).
    pub const ZERO: Self = Self(0.0);

    /// Limite inferior permitido (`-120.0` dB).
    pub const MINIMO: Self = Self(DECIBEIS_MINIMO_DB);

    /// Limite superior permitido (`+48.0` dB).
    pub const MAXIMO: Self = Self(DECIBEIS_MAXIMO_DB);

    /// Retorna o valor numérico interno em dB.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }

    /// Converte o nível em decibéis para fator multiplicativo [`GanhoLinear`].
    #[must_use]
    pub fn to_linear(self) -> GanhoLinear {
        GanhoLinear(BASE_LOGARITMICA_DB.powf(self.0 / FATOR_AMPLITUDE_DB))
    }

    /// Converte um [`GanhoLinear`] para [`Decibeis`], saturando na faixa `-120.0..=48.0` dB.
    ///
    /// Valores menores ou iguais a `1e-6` (`-120.0` dB), incluindo zero absoluto,
    /// são mapeados para [`Decibeis::SILENCIO`], e valores acima de `+48.0` dB são
    /// limitados em [`Decibeis::MAXIMO`].
    #[must_use]
    pub fn from_linear(ganho: GanhoLinear) -> Self {
        if ganho.valor() <= GANHO_LINEAR_SILENCIO {
            return Self::SILENCIO;
        }
        let convertido = (FATOR_AMPLITUDE_DB * ganho.valor().log10())
            .clamp(DECIBEIS_MINIMO_DB, DECIBEIS_MAXIMO_DB);
        Self(convertido + 0.0)
    }

    /// Tenta converter um [`GanhoLinear`] para [`Decibeis`] sem saturar fora da faixa.
    ///
    /// # Erros
    ///
    /// Retorna [`ErroDsp::DecibeisForaDaFaixa`] se o ganho convertido cair abaixo de
    /// `-120.0` dB (incluindo ganho zero) ou ultrapassar `+48.0` dB.
    pub fn try_from_linear(ganho: GanhoLinear) -> Result<Self, ErroDsp> {
        if ganho.valor() <= 0.0 {
            return Err(ErroDsp::DecibeisForaDaFaixa {
                valor: f32::NEG_INFINITY,
            });
        }
        let convertido = FATOR_AMPLITUDE_DB * ganho.valor().log10();
        if !convertido.is_finite()
            || !(DECIBEIS_MINIMO_DB..=DECIBEIS_MAXIMO_DB).contains(&convertido)
        {
            return Err(ErroDsp::DecibeisForaDaFaixa { valor: convertido });
        }
        Ok(Self(convertido + 0.0))
    }
}

impl TryFrom<f32> for Decibeis {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if !(DECIBEIS_MINIMO_DB..=DECIBEIS_MAXIMO_DB).contains(&valor) {
            return Err(ErroDsp::DecibeisForaDaFaixa { valor });
        }
        Ok(Self(valor + 0.0))
    }
}

impl fmt::Display for Decibeis {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{} dB", self.0)
    }
}

/// Fator multiplicativo de amplitude linear não negativo e finito (`>= 0.0`).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct GanhoLinear(f32);

impl GanhoLinear {
    /// Silêncio absoluto linear (`0.0`).
    pub const ZERO: Self = Self(0.0);

    /// Ganho unitário sem alteração de amplitude (`1.0`).
    pub const UNITARIO: Self = Self(1.0);

    /// Retorna o fator multiplicativo bruto.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }

    /// Converte o ganho linear para [`Decibeis`], saturando na faixa `-120.0..=48.0` dB.
    #[must_use]
    pub fn to_decibeis(self) -> Decibeis {
        Decibeis::from_linear(self)
    }
}

impl TryFrom<f32> for GanhoLinear {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if valor < 0.0 {
            return Err(ErroDsp::GanhoLinearNegativo { valor });
        }
        Ok(Self(valor + 0.0))
    }
}

impl fmt::Display for GanhoLinear {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{}x", self.0)
    }
}

/// Taxa de amostragem de um dispositivo ou do motor (de `8_000` a `192_000` Hz).
///
/// Os efeitos rodam sempre a 48 kHz; as outras taxas só aparecem nas pontas, onde a
/// ponte converte o microfone e as saídas para a taxa interna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaxaAmostragem(u32);

impl TaxaAmostragem {
    /// Taxa padrão de áudio de CD (`44_100` Hz).
    pub const HZ_44100: Self = Self(TAXA_44100_HZ);

    /// Taxa nativa do motor `MixerX`, Discord, OBS e `DeepFilterNet` (`48_000` Hz).
    pub const HZ_48000: Self = Self(TAXA_48000_HZ);

    /// Retorna a taxa de amostragem em Hertz como inteiro `u32`.
    #[must_use]
    pub const fn valor(self) -> u32 {
        self.0
    }

    /// Retorna a taxa de amostragem convertida para `f32`.
    #[must_use]
    pub const fn as_f32(self) -> f32 {
        self.0 as f32
    }

    /// Retorna a frequência de Nyquist (`taxa / 2.0`) em Hz.
    #[must_use]
    pub fn nyquist(self) -> f32 {
        self.as_f32() * METADE_NYQUIST
    }

    /// Retorna a duração de uma única amostra em segundos (`1.0 / taxa`).
    #[must_use]
    pub fn periodo(self) -> f32 {
        1.0 / self.as_f32()
    }
}

impl TryFrom<u32> for TaxaAmostragem {
    type Error = ErroDsp;

    fn try_from(valor: u32) -> Result<Self, Self::Error> {
        match valor {
            valor if TAXAS_DISPOSITIVO_HZ.contains(&valor) => Ok(Self(valor)),
            _ => Err(ErroDsp::TaxaAmostragemNaoSuportada { valor }),
        }
    }
}

impl fmt::Display for TaxaAmostragem {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{} Hz", self.0)
    }
}

/// Frequência positiva em Hertz estritamente abaixo do limite de Nyquist (`0.0 < f < nyquist`).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Hertz(f32);

impl Hertz {
    /// Limite inferior da audição humana (20 Hz); válido em qualquer taxa.
    pub const LIMITE_AUDIVEL_INFERIOR: Self = Self(20.0);

    /// Cria uma frequência validada contra o limite de Nyquist da [`TaxaAmostragem`] informada.
    ///
    /// # Erros
    ///
    /// - [`ErroDsp::ValorNaoFinito`] se `valor` for `NaN` ou infinito.
    /// - [`ErroDsp::FrequenciaInvalida`] se `valor <= 0.0`.
    /// - [`ErroDsp::FrequenciaAcimaDeNyquist`] se `valor >= taxa.nyquist()`.
    pub fn new(valor: f32, taxa: TaxaAmostragem) -> Result<Self, ErroDsp> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if valor <= 0.0 {
            return Err(ErroDsp::FrequenciaInvalida { valor });
        }
        let nyquist = taxa.nyquist();
        if valor >= nyquist {
            return Err(ErroDsp::FrequenciaAcimaDeNyquist { valor, nyquist });
        }
        Ok(Self(valor))
    }

    /// Revalida uma frequência existente contra uma [`TaxaAmostragem`] específica.
    ///
    /// Útil quando um parâmetro foi validado na fronteira em `48_000` Hz, mas a cadeia
    /// é preparada para operar em `44_100` Hz (Nyquist de `22_050` Hz).
    ///
    /// # Erros
    ///
    /// Retorna [`ErroDsp::FrequenciaAcimaDeNyquist`] se `self.valor() >= taxa.nyquist()`.
    pub fn validar_para_taxa(self, taxa: TaxaAmostragem) -> Result<Self, ErroDsp> {
        let nyquist = taxa.nyquist();
        if self.0 >= nyquist {
            return Err(ErroDsp::FrequenciaAcimaDeNyquist {
                valor: self.0,
                nyquist,
            });
        }
        Ok(self)
    }

    /// Retorna o valor numérico da frequência em Hz.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for Hertz {
    type Error = ErroDsp;

    /// Valida uma frequência independente de taxa (`0.0 < valor < 24_000.0` Hz).
    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        Self::new(valor, TaxaAmostragem::HZ_48000)
    }
}

impl fmt::Display for Hertz {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{} Hz", self.0)
    }
}

/// Duração de tempo não negativa e finita em milissegundos (`>= 0.0` ms).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Milissegundos(f32);

impl Milissegundos {
    /// Intervalo de tempo nulo (`0.0` ms).
    pub const ZERO: Self = Self(0.0);

    /// Retorna a duração em milissegundos.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }

    /// Retorna a duração convertida para segundos (`ms / 1000.0`).
    #[must_use]
    pub fn as_segundos(self) -> f32 {
        self.0 / MILISSEGUNDOS_POR_SEGUNDO
    }

    /// Converte a duração em milissegundos para quantidade arredondada de [`Amostras`].
    #[must_use]
    #[allow(
        clippy::cast_sign_loss,
        reason = "Milissegundos e TaxaAmostragem garantem produto finito e não negativo"
    )]
    pub fn to_amostras(self, taxa: TaxaAmostragem) -> Amostras {
        let quantidade = (self.0 * taxa.as_f32() / MILISSEGUNDOS_POR_SEGUNDO).round() as usize;
        Amostras(quantidade)
    }
}

impl TryFrom<f32> for Milissegundos {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if valor < 0.0 {
            return Err(ErroDsp::TempoNegativo { valor });
        }
        Ok(Self(valor + 0.0))
    }
}

impl fmt::Display for Milissegundos {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{} ms", self.0)
    }
}

/// Quantidade discreta de amostras de áudio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amostras(usize);

impl Amostras {
    /// Zero amostras (ausência de atraso ou bloco vazio).
    pub const ZERO: Self = Self(0);

    /// Envolve uma contagem bruta de amostras.
    #[must_use]
    pub const fn new(valor: usize) -> Self {
        Self(valor)
    }

    /// Retorna a quantidade de amostras como `usize`.
    #[must_use]
    pub const fn valor(self) -> usize {
        self.0
    }

    /// Informa se a quantidade de amostras é igual a zero.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Converte a contagem de amostras para duração em [`Milissegundos`] na taxa informada.
    #[must_use]
    pub fn to_milissegundos(self, taxa: TaxaAmostragem) -> Milissegundos {
        let duracao_ms = (self.0 as f32 * MILISSEGUNDOS_POR_SEGUNDO) / taxa.as_f32();
        Milissegundos(duracao_ms)
    }
}

impl From<usize> for Amostras {
    fn from(valor: usize) -> Self {
        Self::new(valor)
    }
}

impl fmt::Display for Amostras {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatador, "{} amostras", self.0)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn decibeis_converte_valores_de_referencia_conhecidos() {
        let zero_db = Decibeis::try_from(0.0).unwrap();
        assert!((zero_db.to_linear().valor() - 1.0).abs() < 1.0e-6);

        let menos_seis_db = Decibeis::try_from(-6.020_6).unwrap();
        assert!((menos_seis_db.to_linear().valor() - 0.5).abs() < 1.0e-5);

        let menos_vinte_db = Decibeis::try_from(-20.0).unwrap();
        assert!((menos_vinte_db.to_linear().valor() - 0.1).abs() < 1.0e-6);
    }

    #[test]
    fn decibeis_ida_e_volta_para_linear_preserva_precisao() {
        let pontos_db = [
            -120.0_f32, -96.0, -60.0, -20.0, -6.020_6, -1.0, 0.0, 6.0, 12.0, 24.0, 36.0, 48.0,
        ];
        for nivel in pontos_db {
            let original = Decibeis::try_from(nivel).unwrap();
            let linear = original.to_linear();
            let recuperado = linear.to_decibeis();
            assert!(
                (recuperado.valor() - original.valor()).abs() <= 1.0e-4,
                "divergência em {nivel} dB: obteve {}",
                recuperado.valor()
            );
        }
    }

    #[test]
    fn decibeis_from_linear_satura_nos_extremos_e_try_from_linear_rejeita() {
        assert_eq!(Decibeis::from_linear(GanhoLinear::ZERO), Decibeis::SILENCIO);
        let muito_alto = GanhoLinear::try_from(1_000.0).unwrap();
        assert_eq!(Decibeis::from_linear(muito_alto), Decibeis::MAXIMO);

        assert!(matches!(
            Decibeis::try_from_linear(GanhoLinear::ZERO),
            Err(ErroDsp::DecibeisForaDaFaixa { .. })
        ));
        assert!(matches!(
            Decibeis::try_from_linear(muito_alto),
            Err(ErroDsp::DecibeisForaDaFaixa { .. })
        ));
        let unitario = Decibeis::try_from_linear(GanhoLinear::UNITARIO).unwrap();
        assert_eq!(unitario, Decibeis::ZERO);
    }

    #[test]
    fn decibeis_rejeita_nan_infinito_e_fora_da_faixa() {
        assert_eq!(Decibeis::try_from(f32::NAN), Err(ErroDsp::ValorNaoFinito));
        assert_eq!(
            Decibeis::try_from(f32::INFINITY),
            Err(ErroDsp::ValorNaoFinito)
        );
        assert_eq!(
            Decibeis::try_from(f32::NEG_INFINITY),
            Err(ErroDsp::ValorNaoFinito)
        );
        assert_eq!(
            Decibeis::try_from(-120.1),
            Err(ErroDsp::DecibeisForaDaFaixa { valor: -120.1 })
        );
        assert_eq!(
            Decibeis::try_from(48.1),
            Err(ErroDsp::DecibeisForaDaFaixa { valor: 48.1 })
        );
    }

    #[test]
    fn ganho_linear_rejeita_negativos_e_nao_finitos() {
        assert_eq!(
            GanhoLinear::try_from(f32::NAN),
            Err(ErroDsp::ValorNaoFinito)
        );
        assert_eq!(
            GanhoLinear::try_from(f32::INFINITY),
            Err(ErroDsp::ValorNaoFinito)
        );
        assert_eq!(
            GanhoLinear::try_from(-0.01),
            Err(ErroDsp::GanhoLinearNegativo { valor: -0.01 })
        );
        assert_eq!(GanhoLinear::try_from(0.0).unwrap(), GanhoLinear::ZERO);
        assert_eq!(GanhoLinear::try_from(1.0).unwrap(), GanhoLinear::UNITARIO);
    }

    #[test]
    fn taxa_amostragem_aceita_so_taxas_de_dispositivo() {
        let t44 = TaxaAmostragem::try_from(44_100).unwrap();
        assert_eq!(t44, TaxaAmostragem::HZ_44100);
        assert!((t44.nyquist() - 22_050.0).abs() < f32::EPSILON);

        let t48 = TaxaAmostragem::try_from(48_000).unwrap();
        assert_eq!(t48, TaxaAmostragem::HZ_48000);
        assert!((t48.nyquist() - 24_000.0).abs() < f32::EPSILON);
        assert!((t48.periodo() - (1.0 / 48_000.0)).abs() < 1.0e-9);

        assert_eq!(TaxaAmostragem::try_from(96_000).unwrap().valor(), 96_000);
        assert_eq!(TaxaAmostragem::try_from(192_000).unwrap().valor(), 192_000);
        assert_eq!(
            TaxaAmostragem::try_from(12_345),
            Err(ErroDsp::TaxaAmostragemNaoSuportada { valor: 12_345 })
        );
        assert_eq!(
            TaxaAmostragem::try_from(0),
            Err(ErroDsp::TaxaAmostragemNaoSuportada { valor: 0 })
        );
    }

    #[test]
    fn hertz_valida_positividade_e_nyquist_por_taxa() {
        assert_eq!(Hertz::try_from(f32::NAN), Err(ErroDsp::ValorNaoFinito));
        assert_eq!(
            Hertz::try_from(0.0),
            Err(ErroDsp::FrequenciaInvalida { valor: 0.0 })
        );
        assert_eq!(
            Hertz::try_from(-50.0),
            Err(ErroDsp::FrequenciaInvalida { valor: -50.0 })
        );
        assert_eq!(
            Hertz::try_from(24_000.0),
            Err(ErroDsp::FrequenciaAcimaDeNyquist {
                valor: 24_000.0,
                nyquist: 24_000.0,
            })
        );

        let freq_alta = Hertz::try_from(23_000.0).unwrap();
        assert!(freq_alta
            .validar_para_taxa(TaxaAmostragem::HZ_48000)
            .is_ok());
        assert_eq!(
            freq_alta.validar_para_taxa(TaxaAmostragem::HZ_44100),
            Err(ErroDsp::FrequenciaAcimaDeNyquist {
                valor: 23_000.0,
                nyquist: 22_050.0,
            })
        );
    }

    #[test]
    fn milissegundos_e_amostras_convertem_corretamente() {
        assert_eq!(
            Milissegundos::try_from(f32::NAN),
            Err(ErroDsp::ValorNaoFinito)
        );
        assert_eq!(
            Milissegundos::try_from(-1.0),
            Err(ErroDsp::TempoNegativo { valor: -1.0 })
        );

        let dez_ms = Milissegundos::try_from(10.0).unwrap();
        let amostras = dez_ms.to_amostras(TaxaAmostragem::HZ_48000);
        assert_eq!(amostras, Amostras::new(480));
        assert!(!amostras.is_empty());
        assert!(Amostras::ZERO.is_empty());

        let volta_ms = amostras.to_milissegundos(TaxaAmostragem::HZ_48000);
        assert!((volta_ms.valor() - 10.0).abs() < 1.0e-5);
    }

    #[test]
    fn display_exibe_unidades_legiveis() {
        assert_eq!(Decibeis::ZERO.to_string(), "0 dB");
        assert_eq!(GanhoLinear::UNITARIO.to_string(), "1x");
        assert_eq!(TaxaAmostragem::HZ_48000.to_string(), "48000 Hz");
        assert_eq!(Hertz::try_from(80.0).unwrap().to_string(), "80 Hz");
        assert_eq!(Milissegundos::try_from(5.0).unwrap().to_string(), "5 ms");
        assert_eq!(Amostras::new(480).to_string(), "480 amostras");
    }

    proptest! {
        #[test]
        fn proptest_decibeis_ida_e_volta_sem_nan_e_dentro_da_tolerancia(
            db in -120.0_f32..=48.0_f32
        ) {
            let nivel = Decibeis::try_from(db).unwrap();
            let linear = nivel.to_linear();
            prop_assert!(linear.valor().is_finite());
            prop_assert!(linear.valor() >= 0.0);

            let volta = linear.to_decibeis();
            prop_assert!(volta.valor().is_finite());
            prop_assert!((volta.valor() - nivel.valor()).abs() <= 1.0e-4);
        }

        #[test]
        fn proptest_ganho_linear_para_decibeis_nunca_gera_nan(
            ganho in 0.0_f32..=1.0e6_f32
        ) {
            let linear = GanhoLinear::try_from(ganho).unwrap();
            let db = linear.to_decibeis();
            prop_assert!(db.valor().is_finite());
            prop_assert!((-120.0..=48.0).contains(&db.valor()));
        }

        #[test]
        fn proptest_milissegundos_para_amostras_nunca_quebra(
            ms in 0.0_f32..=60_000.0_f32
        ) {
            let tempo = Milissegundos::try_from(ms).unwrap();
            let amostras = tempo.to_amostras(TaxaAmostragem::HZ_48000);
            let volta = amostras.to_milissegundos(TaxaAmostragem::HZ_48000);
            prop_assert!(volta.valor().is_finite());
            prop_assert!(volta.valor() >= 0.0);
        }
    }
}
