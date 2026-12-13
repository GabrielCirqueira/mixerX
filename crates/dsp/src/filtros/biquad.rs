//! Biquad com coeficientes do *Audio EQ Cookbook* (Robert Bristow-Johnson).
//!
//! Implementação própria em vez do crate `biquad`: são poucas linhas, a estrutura
//! *Transposed Direct Form II* é estável em `f32`, e precisamos de controle fino sobre a
//! troca de coeficientes no meio do áudio (o estado é mantido, só os coeficientes mudam),
//! da resposta em frequência (curva do EQ na interface) e da limpeza de denormais.

use std::f64::consts::PI;

use crate::unidades::TaxaAmostragem;

/// Abaixo disso o estado do filtro é zerado, para não cair em números denormais (lentos na CPU).
const LIMIAR_DENORMAL: f32 = 1.0e-20;
const FATOR_AMPLITUDE_DB: f64 = 20.0;
const FATOR_PICO_DB: f32 = 40.0;
const PISO_RESPOSTA: f64 = 1.0e-12;

/// Coeficientes normalizados (`a0 = 1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coeficientes {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Coeficientes {
    /// Filtro neutro: a saída é igual à entrada.
    pub const NEUTRO: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    /// Passa-alta de 2ª ordem com frequência de corte e Q.
    #[must_use]
    pub fn passa_alta(frequencia_hz: f32, q: f32, taxa: TaxaAmostragem) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        let b0 = f64::midpoint(1.0, cosseno);
        normalizar(
            [b0, -(1.0 + cosseno), b0],
            [1.0 + alfa, -2.0 * cosseno, 1.0 - alfa],
        )
    }

    /// Notch (rejeita-faixa estreito) com frequência central e Q.
    #[must_use]
    pub fn notch(frequencia_hz: f32, q: f32, taxa: TaxaAmostragem) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        normalizar(
            [1.0, -2.0 * cosseno, 1.0],
            [1.0 + alfa, -2.0 * cosseno, 1.0 - alfa],
        )
    }

    /// Sino (*peaking*): realça ou corta `ganho_db` em torno da frequência central.
    #[must_use]
    pub fn sino(frequencia_hz: f32, q: f32, ganho_db: f32, taxa: TaxaAmostragem) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        let amplitude = 10.0_f64.powf(f64::from(ganho_db / FATOR_PICO_DB));
        normalizar(
            [
                1.0 + alfa * amplitude,
                -2.0 * cosseno,
                1.0 - alfa * amplitude,
            ],
            [
                1.0 + alfa / amplitude,
                -2.0 * cosseno,
                1.0 - alfa / amplitude,
            ],
        )
    }

    /// Passa-baixa de 2ª ordem com frequência de corte e Q.
    #[must_use]
    pub fn passa_baixa(frequencia_hz: f32, q: f32, taxa: TaxaAmostragem) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        let b0 = (1.0 - cosseno) / 2.0;
        normalizar(
            [b0, 1.0 - cosseno, b0],
            [1.0 + alfa, -2.0 * cosseno, 1.0 - alfa],
        )
    }

    /// Passa-banda com ganho de 0 dB no centro (usado por detectores, como o do de-esser).
    #[must_use]
    pub fn passa_banda(frequencia_hz: f32, q: f32, taxa: TaxaAmostragem) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        normalizar([alfa, 0.0, -alfa], [1.0 + alfa, -2.0 * cosseno, 1.0 - alfa])
    }

    /// Prateleira de graves (*low shelf*): `ganho_db` abaixo da frequência.
    #[must_use]
    pub fn prateleira_graves(
        frequencia_hz: f32,
        q: f32,
        ganho_db: f32,
        taxa: TaxaAmostragem,
    ) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        let a = 10.0_f64.powf(f64::from(ganho_db / FATOR_PICO_DB));
        let raiz = 2.0 * a.sqrt() * alfa;
        normalizar(
            [
                a * ((a + 1.0) - (a - 1.0) * cosseno + raiz),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cosseno),
                a * ((a + 1.0) - (a - 1.0) * cosseno - raiz),
            ],
            [
                (a + 1.0) + (a - 1.0) * cosseno + raiz,
                -2.0 * ((a - 1.0) + (a + 1.0) * cosseno),
                (a + 1.0) + (a - 1.0) * cosseno - raiz,
            ],
        )
    }

    /// Prateleira de agudos (*high shelf*): `ganho_db` acima da frequência.
    #[must_use]
    pub fn prateleira_agudos(
        frequencia_hz: f32,
        q: f32,
        ganho_db: f32,
        taxa: TaxaAmostragem,
    ) -> Self {
        let (cosseno, alfa) = base(frequencia_hz, q, taxa);
        let a = 10.0_f64.powf(f64::from(ganho_db / FATOR_PICO_DB));
        let raiz = 2.0 * a.sqrt() * alfa;
        normalizar(
            [
                a * ((a + 1.0) + (a - 1.0) * cosseno + raiz),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cosseno),
                a * ((a + 1.0) + (a - 1.0) * cosseno - raiz),
            ],
            [
                (a + 1.0) - (a - 1.0) * cosseno + raiz,
                2.0 * ((a - 1.0) - (a + 1.0) * cosseno),
                (a + 1.0) - (a - 1.0) * cosseno - raiz,
            ],
        )
    }

    /// Ganho do filtro numa frequência, em dB (para curvas na interface e testes).
    #[must_use]
    pub fn resposta_db(&self, frequencia_hz: f32, taxa: TaxaAmostragem) -> f32 {
        let omega = 2.0 * PI * f64::from(frequencia_hz) / f64::from(taxa.valor());
        let (cos1, sen1) = (omega.cos(), -omega.sin());
        let (cos2, sen2) = ((2.0 * omega).cos(), -(2.0 * omega).sin());
        let (b0, b1, b2) = (f64::from(self.b0), f64::from(self.b1), f64::from(self.b2));
        let (a1, a2) = (f64::from(self.a1), f64::from(self.a2));
        let numerador = (b0 + b1 * cos1 + b2 * cos2).hypot(b1 * sen1 + b2 * sen2);
        let denominador = (1.0 + a1 * cos1 + a2 * cos2).hypot(a1 * sen1 + a2 * sen2);
        #[allow(clippy::cast_possible_truncation, reason = "dB cabe em f32 com folga")]
        let db = (FATOR_AMPLITUDE_DB
            * (numerador / denominador.max(PISO_RESPOSTA))
                .max(PISO_RESPOSTA)
                .log10()) as f32;
        db
    }
}

fn base(frequencia_hz: f32, q: f32, taxa: TaxaAmostragem) -> (f64, f64) {
    let nyquist = f64::from(taxa.nyquist());
    let frequencia = f64::from(frequencia_hz).clamp(1.0, nyquist * 0.99);
    let omega = 2.0 * PI * frequencia / f64::from(taxa.valor());
    let q = f64::from(q).max(0.01);
    (omega.cos(), omega.sin() / (2.0 * q))
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "coeficientes calculados em f64 e guardados em f32"
)]
fn normalizar([b0, b1, b2]: [f64; 3], [a0, a1, a2]: [f64; 3]) -> Coeficientes {
    Coeficientes {
        b0: (b0 / a0) as f32,
        b1: (b1 / a0) as f32,
        b2: (b2 / a0) as f32,
        a1: (a1 / a0) as f32,
        a2: (a2 / a0) as f32,
    }
}

/// Um estágio biquad em *Transposed Direct Form II*.
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    coeficientes: Coeficientes,
    z1: f32,
    z2: f32,
}

impl Default for Biquad {
    fn default() -> Self {
        Self::new(Coeficientes::NEUTRO)
    }
}

impl Biquad {
    /// Cria o estágio com estado zerado.
    #[must_use]
    pub fn new(coeficientes: Coeficientes) -> Self {
        Self {
            coeficientes,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// Troca os coeficientes mantendo o estado (sem zerar, para não estalar).
    pub fn definir(&mut self, coeficientes: Coeficientes) {
        self.coeficientes = coeficientes;
    }

    /// Coeficientes atuais.
    #[must_use]
    pub fn coeficientes(&self) -> Coeficientes {
        self.coeficientes
    }

    /// Processa uma amostra.
    #[inline]
    pub fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let c = self.coeficientes;
        let saida = c.b0 * entrada + self.z1;
        self.z1 = c.b1 * entrada - c.a1 * saida + self.z2;
        self.z2 = c.b2 * entrada - c.a2 * saida;
        saida
    }

    /// Processa um bloco no lugar e limpa denormais/estado inválido no fim.
    pub fn processar(&mut self, bloco: &mut [f32]) {
        for amostra in bloco.iter_mut() {
            *amostra = self.processar_amostra(*amostra);
        }
        self.higienizar();
    }

    /// Zera estado denormal ou não finito (chamado uma vez por bloco).
    pub fn higienizar(&mut self) {
        if !self.z1.is_finite() || self.z1.abs() < LIMIAR_DENORMAL {
            self.z1 = 0.0;
        }
        if !self.z2.is_finite() || self.z2.abs() < LIMIAR_DENORMAL {
            self.z2 = 0.0;
        }
    }

    /// Zera o estado.
    pub fn resetar(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_1_SQRT_2;

    use super::*;
    use crate::testes::impulso;

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    #[test]
    fn neutro_nao_muda_o_sinal() {
        let mut biquad = Biquad::default();
        let mut bloco = vec![0.25_f32, -0.5, 1.0];
        biquad.processar(&mut bloco);
        assert_eq!(bloco, vec![0.25, -0.5, 1.0]);
    }

    #[test]
    fn resposta_do_passa_alta_butterworth_e_menos_3_db_no_corte() {
        let coeficientes = Coeficientes::passa_alta(80.0, FRAC_1_SQRT_2, TAXA);
        assert!((coeficientes.resposta_db(80.0, TAXA) + 3.01).abs() < 0.05);
        assert!(coeficientes.resposta_db(10_000.0, TAXA).abs() < 0.01);
    }

    #[test]
    fn sino_realca_o_ganho_pedido_no_centro() {
        let coeficientes = Coeficientes::sino(1_000.0, 1.0, 6.0, TAXA);
        assert!((coeficientes.resposta_db(1_000.0, TAXA) - 6.0).abs() < 0.01);
        assert!(coeficientes.resposta_db(20.0, TAXA).abs() < 0.1);
    }

    #[test]
    fn prateleiras_chegam_ao_ganho_longe_do_corte_e_meio_ganho_no_corte() {
        let graves = Coeficientes::prateleira_graves(200.0, FRAC_1_SQRT_2, 6.0, TAXA);
        assert!((graves.resposta_db(20.0, TAXA) - 6.0).abs() < 0.1);
        assert!((graves.resposta_db(200.0, TAXA) - 3.0).abs() < 0.1);
        assert!(graves.resposta_db(10_000.0, TAXA).abs() < 0.05);
        let agudos = Coeficientes::prateleira_agudos(5_000.0, FRAC_1_SQRT_2, -6.0, TAXA);
        assert!((agudos.resposta_db(20_000.0, TAXA) + 6.0).abs() < 0.2);
        assert!((agudos.resposta_db(5_000.0, TAXA) + 3.0).abs() < 0.1);
        assert!(agudos.resposta_db(100.0, TAXA).abs() < 0.05);
    }

    #[test]
    fn passa_baixa_e_passa_banda() {
        let baixa = Coeficientes::passa_baixa(1_000.0, FRAC_1_SQRT_2, TAXA);
        assert!((baixa.resposta_db(1_000.0, TAXA) + 3.01).abs() < 0.05);
        assert!(baixa.resposta_db(50.0, TAXA).abs() < 0.01);
        let banda = Coeficientes::passa_banda(6_500.0, 1.0, TAXA);
        assert!(banda.resposta_db(6_500.0, TAXA).abs() < 0.01);
        assert!(banda.resposta_db(500.0, TAXA) < -20.0);
    }

    #[test]
    fn impulso_decai_e_estado_e_higienizado() {
        let mut biquad = Biquad::new(Coeficientes::notch(60.0, 30.0, TAXA));
        let mut bloco = impulso(48_000);
        biquad.processar(&mut bloco);
        assert!(bloco.iter().all(|amostra| amostra.is_finite()));
        assert!(bloco[47_000..].iter().all(|amostra| amostra.abs() < 1e-4));
    }
}
