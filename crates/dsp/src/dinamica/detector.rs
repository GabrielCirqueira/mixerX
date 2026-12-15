use std::f32::consts::FRAC_1_SQRT_2;

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::sinal::coeficiente_suavizacao;
use crate::unidades::{Milissegundos, TaxaAmostragem};

pub const CORTE_SIDECHAIN_HZ: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModoDeteccao {
    Pico,
    Rms,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FiltroDetector {
    Desligado,
    PassaAlta,
}

#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    coeficiente_ataque: f32,
    coeficiente_release: f32,
    valor: f32,
}

impl Envelope {
    #[must_use]
    pub fn new(ataque: Milissegundos, release: Milissegundos, taxa: TaxaAmostragem) -> Self {
        Self {
            coeficiente_ataque: coeficiente_suavizacao(ataque, taxa),
            coeficiente_release: coeficiente_suavizacao(release, taxa),
            valor: 0.0,
        }
    }

    pub fn definir_tempos(
        &mut self,
        ataque: Milissegundos,
        release: Milissegundos,
        taxa: TaxaAmostragem,
    ) {
        self.coeficiente_ataque = coeficiente_suavizacao(ataque, taxa);
        self.coeficiente_release = coeficiente_suavizacao(release, taxa);
    }

    #[inline]
    pub fn processar(&mut self, alvo: f32) -> f32 {
        let coeficiente = if alvo > self.valor {
            self.coeficiente_ataque
        } else {
            self.coeficiente_release
        };
        self.valor = alvo + (self.valor - alvo) * coeficiente;
        self.valor
    }

    #[must_use]
    pub fn valor(&self) -> f32 {
        self.valor
    }

    pub fn definir_valor(&mut self, valor: f32) {
        self.valor = valor;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DetectorNivel {
    modo: ModoDeteccao,
    envelope: Envelope,
    filtro: Option<Biquad>,
}

impl DetectorNivel {
    #[must_use]
    pub fn new(
        modo: ModoDeteccao,
        ataque: Milissegundos,
        release: Milissegundos,
        filtro: FiltroDetector,
        taxa: TaxaAmostragem,
    ) -> Self {
        Self {
            modo,
            envelope: Envelope::new(ataque, release, taxa),
            filtro: match filtro {
                FiltroDetector::Desligado => None,
                FiltroDetector::PassaAlta => Some(Biquad::new(Coeficientes::passa_alta(
                    CORTE_SIDECHAIN_HZ,
                    FRAC_1_SQRT_2,
                    taxa,
                ))),
            },
        }
    }

    #[inline]
    pub fn processar(&mut self, amostra: f32) -> f32 {
        let filtrada = match self.filtro.as_mut() {
            Some(filtro) => filtro.processar_amostra(amostra),
            None => amostra,
        };
        match self.modo {
            ModoDeteccao::Pico => self.envelope.processar(filtrada.abs()),
            ModoDeteccao::Rms => self.envelope.processar(filtrada * filtrada).max(0.0).sqrt(),
        }
    }

    pub fn higienizar(&mut self) {
        if let Some(filtro) = self.filtro.as_mut() {
            filtro.higienizar();
        }
        if !self.envelope.valor().is_finite() {
            self.envelope.definir_valor(0.0);
        }
    }

    pub fn resetar(&mut self) {
        self.envelope.definir_valor(0.0);
        if let Some(filtro) = self.filtro.as_mut() {
            filtro.resetar();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testes::seno;

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    fn ms(valor: f32) -> Milissegundos {
        Milissegundos::try_from(valor).unwrap()
    }

    #[test]
    fn envelope_atinge_63_porcento_no_tempo_de_ataque() {
        let mut envelope = Envelope::new(ms(10.0), ms(100.0), TAXA);
        let valor = (0..480).map(|_| envelope.processar(1.0)).last().unwrap();
        assert!((valor - 0.632).abs() < 0.01, "{valor}");
    }

    #[test]
    fn rms_de_um_seno_e_amplitude_sobre_raiz_de_2() {
        let mut detector = DetectorNivel::new(
            ModoDeteccao::Rms,
            ms(50.0),
            ms(50.0),
            FiltroDetector::Desligado,
            TAXA,
        );
        let nivel = seno(1_000.0, 0.5, TAXA, 48_000)
            .into_iter()
            .map(|amostra| detector.processar(amostra))
            .last()
            .unwrap();
        assert!((nivel - 0.5 * FRAC_1_SQRT_2).abs() < 0.01, "{nivel}");
    }

    #[test]
    fn sidechain_ignora_grave() {
        let mut com = DetectorNivel::new(
            ModoDeteccao::Pico,
            ms(0.1),
            ms(20.0),
            FiltroDetector::PassaAlta,
            TAXA,
        );
        let mut sem = DetectorNivel::new(
            ModoDeteccao::Pico,
            ms(0.1),
            ms(20.0),
            FiltroDetector::Desligado,
            TAXA,
        );
        let grave = seno(30.0, 0.5, TAXA, 48_000);
        let nivel_com = grave
            .iter()
            .map(|&amostra| com.processar(amostra))
            .last()
            .unwrap();
        let nivel_sem = grave
            .iter()
            .map(|&amostra| sem.processar(amostra))
            .last()
            .unwrap();
        assert!(nivel_com < nivel_sem * 0.2, "{nivel_com} × {nivel_sem}");
    }
}
