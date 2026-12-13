//! Reamostragem com razão variável por interpolação cúbica de Hermite (Catmull-Rom).
//!
//! Usada em dois pontos: na entrada, para levar o microfone (44,1 kHz) à taxa interna
//! de 48 kHz, e na saída, com a razão ajustada em partes por milhão para compensar a
//! deriva entre os relógios do microfone e do VB-Cable (veja `docs/decisoes/002-deriva-de-relogio.md`).
//!
//! O reamostrador **puxa** amostras de uma fonte sob demanda, então serve tanto para
//! empurrar um bloco recebido quanto para drenar o ring buffer. Não aloca.

use dsp::TaxaAmostragem;

/// Partes por milhão.
const PPM: f64 = 1.0e-6;

/// Reamostrador de razão variável com janela de 4 amostras.
#[derive(Debug, Clone)]
pub struct Reamostrador {
    janela: [f32; 4],
    fase: f64,
    passo_nominal: f64,
    passo: f64,
}

impl Reamostrador {
    /// Cria um reamostrador que converte de `origem` para `destino`.
    #[must_use]
    pub fn new(origem: TaxaAmostragem, destino: TaxaAmostragem) -> Self {
        let passo = f64::from(origem.valor()) / f64::from(destino.valor());
        Self {
            janela: [0.0; 4],
            fase: 0.0,
            passo_nominal: passo,
            passo,
        }
    }

    /// Ajusta a razão em `correcao_ppm` partes por milhão (positivo consome a fonte mais rápido).
    pub fn ajustar_ppm(&mut self, correcao_ppm: f64) {
        self.passo = self.passo_nominal * (1.0 + correcao_ppm * PPM);
    }

    /// Produz a próxima amostra, puxando da fonte o que faltar.
    ///
    /// Devolve `None` se a fonte secar; o estado é preservado e a próxima chamada
    /// continua de onde parou.
    pub fn proximo(&mut self, fonte: &mut impl FnMut() -> Option<f32>) -> Option<f32> {
        while self.fase >= 1.0 {
            let nova = fonte()?;
            self.janela = [self.janela[1], self.janela[2], self.janela[3], nova];
            self.fase -= 1.0;
        }
        let saida = hermite(self.janela, self.fase as f32);
        self.fase += self.passo;
        Some(saida)
    }

    /// Zera o histórico e a fase (a razão ajustada é mantida).
    pub fn resetar(&mut self) {
        self.janela = [0.0; 4];
        self.fase = 0.0;
    }
}

/// Interpolação cúbica de Hermite (Catmull-Rom) entre `x[1]` e `x[2]` na posição `t ∈ [0, 1)`.
///
/// Referência: P. Bourke, *Interpolation methods*; forma de Horner dos coeficientes de Catmull-Rom.
fn hermite(x: [f32; 4], t: f32) -> f32 {
    let [x0, x1, x2, x3] = x;
    let c1 = 0.5 * (x2 - x0);
    let c2 = x0 - 2.5 * x1 + 2.0 * x2 - 0.5 * x3;
    let c3 = 0.5 * (x3 - x0) + 1.5 * (x1 - x2);
    ((c3 * t + c2) * t + c1) * t + x1
}

#[cfg(test)]
mod tests {
    use dsp::testes::seno;
    use dsp::{rms, TaxaAmostragem};

    use super::*;

    fn reamostrar(reamostrador: &mut Reamostrador, entrada: &[f32]) -> Vec<f32> {
        let mut fonte = entrada.iter().copied();
        let mut puxar = || fonte.next();
        let mut saida = Vec::new();
        while let Some(amostra) = reamostrador.proximo(&mut puxar) {
            saida.push(amostra);
        }
        saida
    }

    #[test]
    fn mesma_taxa_e_identidade_com_atraso_fixo() {
        let entrada: Vec<f32> = (1..=50).map(|i| i as f32).collect();
        let mut reamostrador =
            Reamostrador::new(TaxaAmostragem::HZ_48000, TaxaAmostragem::HZ_48000);
        let saida = reamostrar(&mut reamostrador, &entrada);
        assert_eq!(&saida[3..], &entrada[..entrada.len() - 2]);
    }

    #[test]
    fn de_44_1_para_48_khz_produz_a_quantidade_e_frequencia_certas() {
        let entrada = seno(1_000.0, 0.5, TaxaAmostragem::HZ_44100, 44_100);
        let mut reamostrador =
            Reamostrador::new(TaxaAmostragem::HZ_44100, TaxaAmostragem::HZ_48000);
        let saida = reamostrar(&mut reamostrador, &entrada);
        assert!(saida.len().abs_diff(48_000) <= 2, "{}", saida.len());

        let cruzamentos = saida
            .windows(2)
            .skip(100)
            .filter(|par| par[0] < 0.0 && par[1] >= 0.0)
            .count();
        // 1 s de 1 kHz começando na fase zero, descontados os ~2 ciclos pulados.
        assert!((996..=999).contains(&cruzamentos), "{cruzamentos}");
        let ganho_db = 20.0 * (rms(&saida[100..]) / rms(&entrada)).log10();
        assert!(ganho_db.abs() < 0.1, "{ganho_db} dB");
    }

    #[test]
    fn fonte_que_seca_preserva_o_estado() {
        let entrada: Vec<f32> = (0..200).map(|i| (i as f32 * 0.05).sin()).collect();
        let mut inteiro = Reamostrador::new(TaxaAmostragem::HZ_44100, TaxaAmostragem::HZ_48000);
        let esperado = reamostrar(&mut inteiro, &entrada);

        let mut em_partes = Reamostrador::new(TaxaAmostragem::HZ_44100, TaxaAmostragem::HZ_48000);
        let mut obtido = reamostrar(&mut em_partes, &entrada[..77]);
        obtido.extend(reamostrar(&mut em_partes, &entrada[77..]));
        assert_eq!(esperado, obtido);
    }

    #[test]
    fn ajuste_em_ppm_muda_o_consumo_da_fonte() {
        let entrada = vec![0.1_f32; 1_000_000];
        let mut reamostrador =
            Reamostrador::new(TaxaAmostragem::HZ_48000, TaxaAmostragem::HZ_48000);
        reamostrador.ajustar_ppm(1_000.0);
        let saida = reamostrar(&mut reamostrador, &entrada);
        assert!(saida.len().abs_diff(999_001) <= 2, "{}", saida.len());
    }
}
