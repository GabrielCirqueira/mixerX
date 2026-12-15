use std::f32::consts::FRAC_1_SQRT_2;

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Hertz, Milissegundos, TaxaAmostragem};

const SUBBLOCO_COEFICIENTES: usize = 32;
const GANHO_MINIMO_AGUDOS_DB: f32 = -12.0;
const GANHO_MAXIMO_AGUDOS_DB: f32 = 15.0;
const FREQUENCIA_MINIMA_AGUDOS_HZ: f32 = 2_000.0;
const FREQUENCIA_MAXIMA_AGUDOS_HZ: f32 = 16_000.0;
const FREQUENCIA_PADRAO_AGUDOS_HZ: f32 = 6_500.0;

#[derive(Debug)]
pub struct ClarezaAgudos {
    taxa: TaxaAmostragem,
    frequencia_hz: ParametroSuavizado,
    ganho_db: ParametroSuavizado,
    prateleira: [Biquad; 2],
    coeficientes_atuais: (f32, f32),
}

impl Default for ClarezaAgudos {
    fn default() -> Self {
        Self::new()
    }
}

impl ClarezaAgudos {
    #[must_use]
    pub fn new() -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            taxa: TaxaAmostragem::HZ_48000,
            frequencia_hz: ParametroSuavizado::new(
                FREQUENCIA_PADRAO_AGUDOS_HZ,
                tempo,
                Rampa::Exponencial,
            ),
            ganho_db: ParametroSuavizado::new(0.0, tempo, Rampa::Linear),
            prateleira: [Biquad::default(), Biquad::default()],
            coeficientes_atuais: (0.0, 0.0),
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.taxa = taxa;
        self.frequencia_hz.preparar(taxa);
        self.ganho_db.preparar(taxa);
        self.prateleira[0].resetar();
        self.prateleira[1].resetar();
        self.coeficientes_atuais = (0.0, 0.0);
        self.atualizar_prateleira();
    }

    pub fn configurar(&mut self, ganho: Decibeis, frequencia: Hertz) {
        self.ganho_db.definir_alvo(
            ganho
                .valor()
                .clamp(GANHO_MINIMO_AGUDOS_DB, GANHO_MAXIMO_AGUDOS_DB),
        );
        self.frequencia_hz.definir_alvo(
            frequencia
                .valor()
                .clamp(FREQUENCIA_MINIMA_AGUDOS_HZ, FREQUENCIA_MAXIMA_AGUDOS_HZ),
        );
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let quadros = esquerda.len().min(direita.len());
        let mut inicio = 0;
        while inicio < quadros {
            let fim = (inicio + SUBBLOCO_COEFICIENTES).min(quadros);
            let tamanho = fim - inicio;
            self.frequencia_hz.avancar(tamanho);
            self.ganho_db.avancar(tamanho);
            self.atualizar_prateleira();
            if let (Some(fatia_e), Some(fatia_d)) =
                (esquerda.get_mut(inicio..fim), direita.get_mut(inicio..fim))
            {
                for (amostra_e, amostra_d) in fatia_e.iter_mut().zip(fatia_d.iter_mut()) {
                    *amostra_e = self.prateleira[0].processar_amostra(*amostra_e);
                    *amostra_d = self.prateleira[1].processar_amostra(*amostra_d);
                }
            }
            inicio = fim;
        }
        self.prateleira[0].higienizar();
        self.prateleira[1].higienizar();
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.frequencia_hz.encaixar();
        self.ganho_db.encaixar();
        self.prateleira[0].resetar();
        self.prateleira[1].resetar();
        self.coeficientes_atuais = (0.0, 0.0);
        self.atualizar_prateleira();
    }

    fn atualizar_prateleira(&mut self) {
        let freq = self.frequencia_hz.atual();
        let ganho = self.ganho_db.atual();
        if (freq - self.coeficientes_atuais.0).abs() < 1.0e-3
            && (ganho - self.coeficientes_atuais.1).abs() < 1.0e-3
        {
            return;
        }
        self.coeficientes_atuais = (freq, ganho);
        let coef = if ganho.abs() < 1.0e-3 {
            Coeficientes::NEUTRO
        } else {
            Coeficientes::prateleira_agudos(freq, FRAC_1_SQRT_2, ganho, self.taxa)
        };
        self.prateleira[0].definir(coef);
        self.prateleira[1].definir(coef);
    }
}
