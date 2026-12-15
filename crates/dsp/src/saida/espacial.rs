use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Milissegundos, TaxaAmostragem};

const LARGURA_MINIMA: f32 = 0.0;
const LARGURA_MAXIMA: f32 = 2.0;
const BALANCO_MINIMO: f32 = -1.0;
const BALANCO_MAXIMO: f32 = 1.0;
const GANHO_EXTRA_MINIMO_DB: f32 = -24.0;
const GANHO_EXTRA_MAXIMO_DB: f32 = 36.0;
const VOLUME_MESTRE_MINIMO_DB: f32 = -60.0;
const VOLUME_MESTRE_MAXIMO_DB: f32 = 24.0;

#[derive(Debug)]
pub struct GanhoEstereo {
    ganho: ParametroSuavizado,
    minimo_db: f32,
    maximo_db: f32,
}

impl GanhoEstereo {
    #[must_use]
    pub fn volume_extra() -> Self {
        Self::novo(GANHO_EXTRA_MINIMO_DB, GANHO_EXTRA_MAXIMO_DB)
    }

    #[must_use]
    pub fn volume_mestre() -> Self {
        Self::novo(VOLUME_MESTRE_MINIMO_DB, VOLUME_MESTRE_MAXIMO_DB)
    }

    fn novo(minimo_db: f32, maximo_db: f32) -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            ganho: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
            minimo_db,
            maximo_db,
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.ganho.preparar(taxa);
    }

    pub fn definir_ganho(&mut self, ganho: Decibeis) {
        let limitado = Decibeis::try_from(ganho.valor().clamp(self.minimo_db, self.maximo_db))
            .unwrap_or(Decibeis::ZERO);
        self.ganho.definir_alvo(limitado.to_linear().valor());
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let fator = self.ganho.proximo();
            *amostra_e *= fator;
            *amostra_d *= fator;
        }
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.ganho.encaixar();
    }
}

#[derive(Debug)]
pub struct EspacialEstereo {
    largura: ParametroSuavizado,
    balanco: ParametroSuavizado,
}

impl Default for EspacialEstereo {
    fn default() -> Self {
        Self::new()
    }
}

impl EspacialEstereo {
    #[must_use]
    pub fn new() -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            largura: ParametroSuavizado::new(1.0, tempo, Rampa::Linear),
            balanco: ParametroSuavizado::new(0.0, tempo, Rampa::Linear),
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.largura.preparar(taxa);
        self.balanco.preparar(taxa);
    }

    pub fn configurar(&mut self, largura_fator: f32, balanco_unitario: f32) {
        self.largura
            .definir_alvo(largura_fator.clamp(LARGURA_MINIMA, LARGURA_MAXIMA));
        self.balanco
            .definir_alvo(balanco_unitario.clamp(BALANCO_MINIMO, BALANCO_MAXIMO));
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let largura = self.largura.proximo();
            let balanco = self.balanco.proximo();
            let meio = f32::midpoint(*amostra_e, *amostra_d);
            let lado = 0.5 * (*amostra_e - *amostra_d) * largura;
            let ganho_e = (1.0 - balanco).min(1.0);
            let ganho_d = (1.0 + balanco).min(1.0);
            *amostra_e = (meio + lado) * ganho_e;
            *amostra_d = (meio - lado) * ganho_d;
        }
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.largura.encaixar();
        self.balanco.encaixar();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largura_zero_mistura_para_mono_e_balanco_isola_o_canal() {
        let mut esp = EspacialEstereo::new();
        esp.preparar(TaxaAmostragem::HZ_48000, Amostras::new(480));
        esp.configurar(0.0, 0.0);
        esp.resetar();

        let mut e = vec![1.0_f32; 4];
        let mut d = vec![0.0_f32; 4];
        esp.processar(&mut e, &mut d);
        assert!((e[0] - 0.5).abs() < 1.0e-5);
        assert!((d[0] - 0.5).abs() < 1.0e-5);

        esp.configurar(1.0, -1.0);
        esp.resetar();
        let mut e2 = vec![0.8_f32; 4];
        let mut d2 = vec![0.8_f32; 4];
        esp.processar(&mut e2, &mut d2);
        assert!((e2[0] - 0.8).abs() < 1.0e-5);
        assert!(d2[0].abs() < 1.0e-5);
    }
}
