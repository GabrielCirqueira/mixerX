//! Modelo DeepFilterNet3 embutido no executável e processado quadro a quadro.
//!
//! O arquivo `assets/modelos/DeepFilterNet3_onnx.tar.gz` entra no binário com
//! `include_bytes!`: nada é baixado nem lido do disco em execução.

use std::fmt::{Debug, Display, Formatter, Result as ResultadoFmt};

use df::tract::{DfParams, DfTract, RuntimeParams};
use ndarray::{ArrayView2, ArrayViewMut2};

use crate::erro::ErroDsp;
use crate::unidades::{Amostras, TaxaAmostragem};

/// Modelo DeepFilterNet3 (pesos e configuração), versionado em `assets/modelos/`.
static MODELO_DFN3: &[u8] = include_bytes!("../../../../assets/modelos/DeepFilterNet3_onnx.tar.gz");

/// Taxa de amostragem fixa do modelo.
pub const TAXA_MODELO: TaxaAmostragem = TaxaAmostragem::HZ_48000;
/// Tamanho do quadro (salto) do modelo: 10 ms a 48 kHz.
pub const QUADRO_MODELO_AMOSTRAS: usize = 480;
/// Intensidade do pós-filtro quando ligado (valor recomendado pelo DeepFilterNet).
const BETA_POS_FILTRO: f32 = 0.02;
/// Menor limite repassado ao modelo: abaixo disso ele devolveria a entrada sem atraso,
/// quebrando o alinhamento; com 0,01 dB o resultado é inaudível e o atraso se mantém.
const FORCA_MINIMA_EFETIVA_DB: f32 = 0.01;

/// Quanto o ruído pode ser atenuado, de 0 (nada) a 100 dB (sem limite).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct ForcaSupressao(f32);

impl ForcaSupressao {
    /// Padrão: remove ventilador e teclado mantendo a voz natural.
    pub const PADRAO: Self = Self(30.0);
    /// Sem limite: remove todo o fundo.
    pub const MAXIMA: Self = Self(100.0);
    /// Nenhuma atenuação.
    pub const NENHUMA: Self = Self(0.0);

    /// Valor em dB.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for ForcaSupressao {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if !(0.0..=100.0).contains(&valor) {
            return Err(ErroDsp::ForcaForaDaFaixa { valor });
        }
        Ok(Self(valor + 0.0))
    }
}

/// Pós-filtro do DeepFilterNet: atenua um pouco mais os quadros com pouca voz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PosFiltro {
    /// Só a rede neural.
    Desligado,
    /// Rede neural + pós-filtro (fundo ainda mais limpo, voz um pouco mais seca).
    Ligado,
}

/// O modelo carregado, pronto para processar quadros de 480 amostras a 48 kHz.
///
/// **Aloca a cada quadro**: use só fora da thread de áudio.
pub struct ModeloRuido {
    df: DfTract,
    forca: ForcaSupressao,
    pos_filtro: PosFiltro,
}

impl Debug for ModeloRuido {
    fn fmt(&self, formatador: &mut Formatter<'_>) -> ResultadoFmt {
        formatador
            .debug_struct("ModeloRuido")
            .field("forca", &self.forca)
            .field("pos_filtro", &self.pos_filtro)
            .field("latencia", &self.latencia())
            .finish_non_exhaustive()
    }
}

impl ModeloRuido {
    /// Descompacta e prepara o modelo embutido (pesado: dezenas a centenas de ms).
    ///
    /// # Erros
    ///
    /// [`ErroDsp::ModeloDeRuido`] se o arquivo do modelo estiver corrompido.
    pub fn carregar(forca: ForcaSupressao, pos_filtro: PosFiltro) -> Result<Self, ErroDsp> {
        let parametros = DfParams::from_bytes(MODELO_DFN3).map_err(|erro| erro_do_modelo(&erro))?;
        let mut execucao = RuntimeParams::default_with_ch(1);
        execucao.atten_lim_db = forca_efetiva(forca);
        let df = DfTract::new(parametros, &execucao).map_err(|erro| erro_do_modelo(&erro))?;
        let mut modelo = Self {
            df,
            forca,
            pos_filtro: PosFiltro::Desligado,
        };
        modelo.definir_pos_filtro(pos_filtro);
        Ok(modelo)
    }

    /// Atraso entre a entrada e a saída do modelo (janela da STFT + quadros de *lookahead*).
    #[must_use]
    pub fn latencia(&self) -> Amostras {
        Amostras::new(self.df.fft_size - self.df.hop_size + self.df.lookahead * self.df.hop_size)
    }

    /// Força atual.
    #[must_use]
    pub fn forca(&self) -> ForcaSupressao {
        self.forca
    }

    /// Muda a força (vale a partir do próximo quadro).
    pub fn definir_forca(&mut self, forca: ForcaSupressao) {
        if forca == self.forca {
            return;
        }
        self.forca = forca;
        self.df.set_atten_lim(forca_efetiva(forca));
    }

    /// Liga ou desliga o pós-filtro.
    pub fn definir_pos_filtro(&mut self, pos_filtro: PosFiltro) {
        self.pos_filtro = pos_filtro;
        self.df.set_pf_beta(match pos_filtro {
            PosFiltro::Desligado => 0.0,
            PosFiltro::Ligado => BETA_POS_FILTRO,
        });
    }

    /// Processa um quadro de [`QUADRO_MODELO_AMOSTRAS`] e devolve a estimativa de SNR local (dB).
    ///
    /// # Erros
    ///
    /// [`ErroDsp::ModeloDeRuido`] se o quadro tiver outro tamanho ou a inferência falhar.
    pub fn processar_quadro(&mut self, entrada: &[f32], saida: &mut [f32]) -> Result<f32, ErroDsp> {
        let forma = (1, QUADRO_MODELO_AMOSTRAS);
        let ruidoso =
            ArrayView2::from_shape(forma, entrada).map_err(|erro| erro_do_modelo(&erro))?;
        let limpo =
            ArrayViewMut2::from_shape(forma, saida).map_err(|erro| erro_do_modelo(&erro))?;
        self.df
            .process(ruidoso, limpo)
            .map_err(|erro| erro_do_modelo(&erro))
    }
}

fn forca_efetiva(forca: ForcaSupressao) -> f32 {
    forca.valor().max(FORCA_MINIMA_EFETIVA_DB)
}

fn erro_do_modelo(erro: &impl Display) -> ErroDsp {
    ErroDsp::ModeloDeRuido {
        detalhe: erro.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forca_valida_a_faixa() {
        assert!(ForcaSupressao::try_from(30.0).is_ok());
        assert!(matches!(
            ForcaSupressao::try_from(101.0),
            Err(ErroDsp::ForcaForaDaFaixa { .. })
        ));
        assert!(matches!(
            ForcaSupressao::try_from(f32::NAN),
            Err(ErroDsp::ValorNaoFinito)
        ));
    }

    #[test]
    fn modelo_carrega_com_a_latencia_do_dfn3() {
        let modelo = ModeloRuido::carregar(ForcaSupressao::PADRAO, PosFiltro::Desligado).unwrap();
        // 960 de janela − 480 de salto + 2 quadros de lookahead × 480 = 1440 (30 ms).
        assert_eq!(modelo.latencia(), Amostras::new(1_440));
    }

    #[test]
    fn quadro_de_tamanho_errado_e_erro_e_nao_panico() {
        let mut modelo = ModeloRuido::carregar(ForcaSupressao::PADRAO, PosFiltro::Ligado).unwrap();
        let entrada = [0.1_f32; 100];
        let mut saida = [0.0_f32; 100];
        assert!(matches!(
            modelo.processar_quadro(&entrada, &mut saida),
            Err(ErroDsp::ModeloDeRuido { .. })
        ));
    }
}
