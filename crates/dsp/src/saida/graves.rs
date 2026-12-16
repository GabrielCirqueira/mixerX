use std::f32::consts::FRAC_1_SQRT_2;

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Hertz, Milissegundos, TaxaAmostragem};

const SUBBLOCO_COEFICIENTES: usize = 32;
const CORTE_SUB_GRAVE_HZ: f32 = 25.0;
const CORTE_HARMONICOS_HZ: f32 = 120.0;
const GANHO_MINIMO_GRAVES_DB: f32 = -12.0;
const GANHO_MAXIMO_GRAVES_DB: f32 = 18.0;
const FREQUENCIA_MINIMA_GRAVES_HZ: f32 = 40.0;
const FREQUENCIA_MAXIMA_GRAVES_HZ: f32 = 160.0;
const FREQUENCIA_PADRAO_GRAVES_HZ: f32 = 85.0;
const FATOR_DRIVE_HARMONICO: f32 = 2.2;
const ESCALA_HARMONICO: f32 = 1.0;
/// A prateleira começa acima da frequência do controle: o corpo do bumbo e do baixo está em
/// 80 a 250 Hz, e uma prateleira com o canto em 85 Hz quase não levantava essa faixa.
const FATOR_ALCANCE_PRATELEIRA: f32 = 2.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CorteSubGrave {
    #[default]
    Ligado,
    Desligado,
}

#[derive(Debug)]
pub struct ReforcoGraves {
    taxa: TaxaAmostragem,
    frequencia_hz: ParametroSuavizado,
    ganho_db: ParametroSuavizado,
    pegada: ParametroSuavizado,
    presenca_corte: ParametroSuavizado,
    prateleira: [Biquad; 2],
    sub_grave: [Biquad; 2],
    extrator_grave: [Biquad; 2],
    coeficientes_atuais: (f32, f32),
}

impl Default for ReforcoGraves {
    fn default() -> Self {
        Self::new()
    }
}

impl ReforcoGraves {
    #[must_use]
    pub fn new() -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            taxa: TaxaAmostragem::HZ_48000,
            frequencia_hz: ParametroSuavizado::new(
                FREQUENCIA_PADRAO_GRAVES_HZ,
                tempo,
                Rampa::Exponencial,
            ),
            ganho_db: ParametroSuavizado::new(0.0, tempo, Rampa::Linear),
            pegada: ParametroSuavizado::new(0.0, tempo, Rampa::Linear),
            presenca_corte: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
            prateleira: [Biquad::default(), Biquad::default()],
            sub_grave: [Biquad::default(), Biquad::default()],
            extrator_grave: [Biquad::default(), Biquad::default()],
            coeficientes_atuais: (0.0, 0.0),
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.taxa = taxa;
        self.frequencia_hz.preparar(taxa);
        self.ganho_db.preparar(taxa);
        self.pegada.preparar(taxa);
        self.presenca_corte.preparar(taxa);
        let coef_sub = Coeficientes::passa_alta(CORTE_SUB_GRAVE_HZ, FRAC_1_SQRT_2, taxa);
        let coef_ext = Coeficientes::passa_baixa(CORTE_HARMONICOS_HZ, FRAC_1_SQRT_2, taxa);
        for canal in 0..2 {
            self.sub_grave[canal].definir(coef_sub);
            self.sub_grave[canal].resetar();
            self.extrator_grave[canal].definir(coef_ext);
            self.extrator_grave[canal].resetar();
            self.prateleira[canal].resetar();
        }
        self.coeficientes_atuais = (0.0, 0.0);
        self.atualizar_prateleira();
    }

    pub fn configurar(
        &mut self,
        ganho: Decibeis,
        frequencia: Hertz,
        pegada_unitaria: f32,
        corte: CorteSubGrave,
    ) {
        self.ganho_db.definir_alvo(
            ganho
                .valor()
                .clamp(GANHO_MINIMO_GRAVES_DB, GANHO_MAXIMO_GRAVES_DB),
        );
        self.frequencia_hz.definir_alvo(
            frequencia
                .valor()
                .clamp(FREQUENCIA_MINIMA_GRAVES_HZ, FREQUENCIA_MAXIMA_GRAVES_HZ),
        );
        self.pegada.definir_alvo(pegada_unitaria.clamp(0.0, 1.0));
        let alvo_corte = match corte {
            CorteSubGrave::Ligado => 1.0,
            CorteSubGrave::Desligado => 0.0,
        };
        self.presenca_corte.definir_alvo(alvo_corte);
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
                self.processar_fatia(fatia_e, fatia_d);
            }
            inicio = fim;
        }
        for canal in 0..2 {
            self.prateleira[canal].higienizar();
            self.sub_grave[canal].higienizar();
            self.extrator_grave[canal].higienizar();
        }
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.frequencia_hz.encaixar();
        self.ganho_db.encaixar();
        self.pegada.encaixar();
        self.presenca_corte.encaixar();
        for canal in 0..2 {
            self.prateleira[canal].resetar();
            self.sub_grave[canal].resetar();
            self.extrator_grave[canal].resetar();
        }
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
            Coeficientes::prateleira_graves(
                freq * FATOR_ALCANCE_PRATELEIRA,
                FRAC_1_SQRT_2,
                ganho,
                self.taxa,
            )
        };
        self.prateleira[0].definir(coef);
        self.prateleira[1].definir(coef);
    }

    fn processar_fatia(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let corte = self.presenca_corte.proximo();
            let pegada = self.pegada.proximo();
            let filtrado_e = self.sub_grave[0].processar_amostra(*amostra_e);
            let filtrado_d = self.sub_grave[1].processar_amostra(*amostra_d);
            let base_e = *amostra_e + (filtrado_e - *amostra_e) * corte;
            let base_d = *amostra_d + (filtrado_d - *amostra_d) * corte;
            let grave_e = self.extrator_grave[0].processar_amostra(base_e);
            let grave_d = self.extrator_grave[1].processar_amostra(base_d);
            let realcado_e = self.prateleira[0].processar_amostra(base_e);
            let realcado_d = self.prateleira[1].processar_amostra(base_d);
            *amostra_e = realcado_e + harmonico_grave(grave_e, pegada);
            *amostra_d = realcado_d + harmonico_grave(grave_d, pegada);
        }
    }
}

#[inline]
fn harmonico_grave(grave: f32, pegada: f32) -> f32 {
    if pegada <= 1.0e-4 {
        return 0.0;
    }
    let saturado = (grave * FATOR_DRIVE_HARMONICO).tanh();
    (saturado - grave) * pegada * ESCALA_HARMONICO
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sinal::rms;
    use crate::testes::seno;

    #[test]
    fn reforco_de_graves_aumenta_energia_em_60_hz_sem_afetar_4_khz() {
        let mut graves = ReforcoGraves::new();
        graves.preparar(TaxaAmostragem::HZ_48000, Amostras::new(480));
        graves.configurar(
            Decibeis::try_from(12.0).unwrap(),
            Hertz::try_from(90.0).unwrap(),
            0.0,
            CorteSubGrave::Desligado,
        );
        graves.resetar();

        let grave_cru = seno(50.0, 0.2, TaxaAmostragem::HZ_48000, 4_800);
        let mut grave_e = grave_cru.clone();
        let mut grave_d = grave_cru.clone();
        graves.processar(&mut grave_e, &mut grave_d);
        assert!(rms(&grave_e[2_400..]) > rms(&grave_cru[2_400..]) * 2.5);

        let agudo_cru = seno(4_000.0, 0.2, TaxaAmostragem::HZ_48000, 4_800);
        let mut agudo_e = agudo_cru.clone();
        let mut agudo_d = agudo_cru.clone();
        graves.processar(&mut agudo_e, &mut agudo_d);
        let razao = rms(&agudo_e[2_400..]) / rms(&agudo_cru[2_400..]);
        assert!((razao - 1.0).abs() < 0.05);
    }

    #[test]
    fn prateleira_alcanca_o_corpo_do_bumbo_em_150_hz() {
        let mut graves = ReforcoGraves::new();
        graves.preparar(TaxaAmostragem::HZ_48000, Amostras::new(480));
        graves.configurar(
            Decibeis::try_from(12.0).unwrap(),
            Hertz::try_from(85.0).unwrap(),
            0.0,
            CorteSubGrave::Desligado,
        );
        graves.resetar();
        let cru = seno(150.0, 0.2, TaxaAmostragem::HZ_48000, 9_600);
        let mut e = cru.clone();
        let mut d = cru.clone();
        graves.processar(&mut e, &mut d);
        assert!(rms(&e[4_800..]) > rms(&cru[4_800..]) * 2.0);
    }
}
