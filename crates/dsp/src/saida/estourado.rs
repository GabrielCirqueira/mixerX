use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Milissegundos, TaxaAmostragem};

const DRIVE_MAXIMO_DB: f32 = 36.0;
const TETO_MINIMO_DB: f32 = -24.0;
const TETO_MAXIMO_DB: f32 = 0.0;
const EMPURRAO_AGRESSIVO: f32 = 1.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoEstourado {
    #[default]
    Quente,
    Agressivo,
}

#[derive(Debug)]
pub struct Estourado {
    modo: ModoEstourado,
    drive_linear: ParametroSuavizado,
    mistura: ParametroSuavizado,
    teto_linear: ParametroSuavizado,
}

impl Default for Estourado {
    fn default() -> Self {
        Self::new()
    }
}

impl Estourado {
    #[must_use]
    pub fn new() -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            modo: ModoEstourado::Quente,
            drive_linear: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
            mistura: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
            teto_linear: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.drive_linear.preparar(taxa);
        self.mistura.preparar(taxa);
        self.teto_linear.preparar(taxa);
    }

    pub fn configurar(
        &mut self,
        modo: ModoEstourado,
        drive: Decibeis,
        mistura_unitaria: f32,
        teto: Decibeis,
    ) {
        self.modo = modo;
        let drive_clamped =
            Decibeis::try_from(drive.valor().clamp(0.0, DRIVE_MAXIMO_DB)).unwrap_or(Decibeis::ZERO);
        let teto_clamped = Decibeis::try_from(teto.valor().clamp(TETO_MINIMO_DB, TETO_MAXIMO_DB))
            .unwrap_or(Decibeis::ZERO);
        self.drive_linear
            .definir_alvo(drive_clamped.to_linear().valor());
        self.mistura.definir_alvo(mistura_unitaria.clamp(0.0, 1.0));
        self.teto_linear
            .definir_alvo(teto_clamped.to_linear().valor());
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let modo = self.modo;
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let drive = self.drive_linear.proximo();
            let mix = self.mistura.proximo();
            let teto = self.teto_linear.proximo();
            let saturado_e = saturar(*amostra_e, drive, modo) * teto;
            let saturado_d = saturar(*amostra_d, drive, modo) * teto;
            *amostra_e += (saturado_e - *amostra_e) * mix;
            *amostra_d += (saturado_d - *amostra_d) * mix;
        }
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.drive_linear.encaixar();
        self.mistura.encaixar();
        self.teto_linear.encaixar();
    }
}

#[inline]
fn saturar(amostra: f32, drive: f32, modo: ModoEstourado) -> f32 {
    match modo {
        ModoEstourado::Quente => (amostra * drive).tanh(),
        ModoEstourado::Agressivo => {
            let empurrado = amostra * drive * EMPURRAO_AGRESSIVO;
            let duro = empurrado.clamp(-1.0, 1.0);
            0.75 * duro + 0.25 * empurrado.tanh()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estourado_respeita_o_teto_e_aumenta_densidade_do_sinal() {
        let mut proc = Estourado::new();
        proc.preparar(TaxaAmostragem::HZ_48000, Amostras::new(480));
        let teto = Decibeis::try_from(-3.0).unwrap();
        proc.configurar(
            ModoEstourado::Agressivo,
            Decibeis::try_from(24.0).unwrap(),
            1.0,
            teto,
        );
        proc.resetar();

        let mut e = vec![0.3_f32, -0.5, 0.9, -0.9];
        let mut d = e.clone();
        proc.processar(&mut e, &mut d);
        let limite = teto.to_linear().valor() + 1.0e-4;
        assert!(e.iter().all(|x| x.is_finite() && x.abs() <= limite));
        assert!(e[0] > 0.5);
    }
}
