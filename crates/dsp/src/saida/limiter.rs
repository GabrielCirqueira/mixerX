use crate::sinal::{coeficiente_suavizacao, sanear};
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, GanhoLinear, Milissegundos, TaxaAmostragem};

const TETO_PADRAO_DB: f32 = -0.5;
const TETO_MINIMO_DB: f32 = -24.0;
const TETO_MAXIMO_DB: f32 = 0.0;
const RELEASE_PADRAO_MS: f32 = 60.0;
const RELEASE_MINIMO_MS: f32 = 5.0;
const RELEASE_MAXIMO_MS: f32 = 500.0;
const ATAQUE_RAPIDO_MS: f32 = 0.3;

#[derive(Debug)]
pub struct LimiterEstereo {
    taxa: TaxaAmostragem,
    teto_linear: ParametroSuavizado,
    release: Milissegundos,
    coef_ataque: f32,
    coef_release: f32,
    ganho_envelope: f32,
    menor_ganho_bloco: f32,
}

impl Default for LimiterEstereo {
    fn default() -> Self {
        Self::new()
    }
}

impl LimiterEstereo {
    #[must_use]
    pub fn new() -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        let teto = Decibeis::try_from(TETO_PADRAO_DB)
            .unwrap_or(Decibeis::ZERO)
            .to_linear()
            .valor();
        let release = Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        Self {
            taxa: TaxaAmostragem::HZ_48000,
            teto_linear: ParametroSuavizado::new(teto, tempo, Rampa::Linear),
            release,
            coef_ataque: 0.0,
            coef_release: 0.0,
            ganho_envelope: 1.0,
            menor_ganho_bloco: 1.0,
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.taxa = taxa;
        self.teto_linear.preparar(taxa);
        let ataque = Milissegundos::try_from(ATAQUE_RAPIDO_MS).unwrap_or(Milissegundos::ZERO);
        self.coef_ataque = coeficiente_suavizacao(ataque, taxa);
        self.coef_release = coeficiente_suavizacao(self.release, taxa);
        self.resetar();
    }

    pub fn configurar(&mut self, teto: Decibeis, release: Milissegundos) {
        let teto_db = Decibeis::try_from(teto.valor().clamp(TETO_MINIMO_DB, TETO_MAXIMO_DB))
            .unwrap_or(Decibeis::ZERO);
        self.teto_linear.definir_alvo(teto_db.to_linear().valor());
        let novo_release =
            Milissegundos::try_from(release.valor().clamp(RELEASE_MINIMO_MS, RELEASE_MAXIMO_MS))
                .unwrap_or(self.release);
        if (novo_release.valor() - self.release.valor()).abs() > 1.0e-3 {
            self.release = novo_release;
            self.coef_release = coeficiente_suavizacao(self.release, self.taxa);
        }
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let mut menor = 1.0_f32;
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let teto = self.teto_linear.proximo().max(1.0e-4);
            let pico = amostra_e.abs().max(amostra_d.abs());
            let alvo = if pico > teto { teto / pico } else { 1.0 };
            let coef = if alvo < self.ganho_envelope {
                self.coef_ataque
            } else {
                self.coef_release
            };
            self.ganho_envelope = alvo + (self.ganho_envelope - alvo) * coef;
            menor = menor.min(self.ganho_envelope);
            *amostra_e = (*amostra_e * self.ganho_envelope).clamp(-teto, teto);
            *amostra_d = (*amostra_d * self.ganho_envelope).clamp(-teto, teto);
        }
        self.menor_ganho_bloco = menor;
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.teto_linear.encaixar();
        self.ganho_envelope = 1.0;
        self.menor_ganho_bloco = 1.0;
    }

    #[must_use]
    pub fn reducao_db(&self) -> Decibeis {
        GanhoLinear::try_from(self.menor_ganho_bloco.clamp(0.0, 1.0))
            .unwrap_or(GanhoLinear::UNITARIO)
            .to_decibeis()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limiter_estereo_nunca_ultrapassa_o_teto_e_mantem_proporcao_entre_canais() {
        let mut lim = LimiterEstereo::new();
        lim.preparar(TaxaAmostragem::HZ_48000, Amostras::new(480));
        let teto = Decibeis::try_from(-2.0).unwrap();
        lim.configurar(teto, Milissegundos::try_from(50.0).unwrap());
        lim.resetar();

        let mut e = vec![4.0_f32; 480];
        let mut d = vec![2.0_f32; 480];
        lim.processar(&mut e, &mut d);
        let max_lin = teto.to_linear().valor() + 1.0e-5;
        assert!(e.iter().all(|&x| x.abs() <= max_lin));
        assert!(d.iter().all(|&x| x.abs() <= max_lin));
        assert!((e[479] / d[479] - 2.0).abs() < 0.05);
        assert!(lim.reducao_db().valor() < -5.0);
    }
}
