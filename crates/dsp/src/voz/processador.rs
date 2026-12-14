//! O processador que aplica a voz escolhida, bloco a bloco, sem alocar.

use std::f32::consts::TAU;

use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::unidades::TaxaAmostragem;
use crate::voz::atraso::{Eco, Vibrato};
use crate::voz::receitas::{FiltroReceita, Receita, TipoVoz};
use crate::voz::reverb::Reverb;
use crate::voz::tom::MudancaTom;

/// Janela da mudança de tom (≈ 33 ms a 48 kHz).
const JANELA_TOM_S: f32 = 0.033;
/// Maior atraso de eco, em segundos.
const ECO_MAXIMO_S: f32 = 1.5;
/// Ganho de saída do Freeverb (o "wet scale" do original).
const ESCALA_REVERB: f32 = 3.0;
/// Fração do caminho até a intensidade pedida, por bloco (≈ 30 ms de suavização).
const SUAVIZACAO_INTENSIDADE: f32 = 0.3;
/// Q dos filtros passa-alta e passa-baixa (Butterworth).
const Q_BUTTERWORTH: f32 = 0.707;

/// Troca de voz em andamento: o som atual some em um bloco e o novo entra no seguinte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Transicao {
    Estavel,
    Saindo,
    Entrando,
}

/// Aplica uma [`TipoVoz`] sobre a voz tratada.
#[derive(Debug, Clone)]
pub struct ProcessadorVoz {
    taxa: f32,
    taxa_unidade: TaxaAmostragem,
    atual: TipoVoz,
    desejada: TipoVoz,
    transicao: Transicao,
    receita: Receita,
    intensidade: f32,
    alvo_intensidade: f32,
    tom: MudancaTom,
    vibrato: Vibrato,
    eco: Eco,
    reverb: Reverb,
    filtros: [Biquad; 3],
    fase_anel: f32,
    fase_tremolo: f32,
    contador_retencao: u32,
    retido: f32,
}

impl ProcessadorVoz {
    /// Cria o processador (aloca aqui, fora da thread de áudio).
    #[must_use]
    pub fn new(taxa: TaxaAmostragem) -> Self {
        let hz = taxa.as_f32();
        #[allow(clippy::cast_sign_loss, reason = "duração positiva")]
        let eco_maximo = (hz * ECO_MAXIMO_S) as usize;
        Self {
            taxa: hz,
            taxa_unidade: taxa,
            atual: TipoVoz::Nenhuma,
            desejada: TipoVoz::Nenhuma,
            transicao: Transicao::Estavel,
            receita: Receita::NEUTRA,
            intensidade: 1.0,
            alvo_intensidade: 1.0,
            tom: MudancaTom::new(hz * JANELA_TOM_S),
            vibrato: Vibrato::new(),
            eco: Eco::new(eco_maximo),
            reverb: Reverb::new(hz),
            filtros: [Biquad::default(); 3],
            fase_anel: 0.0,
            fase_tremolo: 0.0,
            contador_retencao: 0,
            retido: 0.0,
        }
    }

    /// Pede uma voz e a intensidade (0 a 1). A troca acontece com fade de dois blocos.
    pub fn definir(&mut self, voz: TipoVoz, intensidade: f32) {
        self.desejada = voz;
        self.alvo_intensidade = intensidade.clamp(0.0, 1.0);
        if voz != self.atual && self.transicao == Transicao::Estavel {
            self.transicao = Transicao::Saindo;
        }
    }

    /// Voz que está tocando.
    #[must_use]
    pub fn atual(&self) -> TipoVoz {
        self.atual
    }

    /// Processa o bloco no lugar.
    pub fn processar(&mut self, bloco: &mut [f32]) {
        if self.atual == TipoVoz::Nenhuma && self.transicao == Transicao::Estavel {
            return;
        }
        self.intensidade += (self.alvo_intensidade - self.intensidade) * SUAVIZACAO_INTENSIDADE;
        self.configurar_bloco();
        if self.atual != TipoVoz::Nenhuma {
            let intensidade = self.intensidade;
            for amostra in bloco.iter_mut() {
                *amostra = suave(self.processar_amostra(*amostra, intensidade));
            }
        }
        self.aplicar_transicao(bloco);
    }

    /// Fade de saída ou de entrada da troca de voz.
    fn aplicar_transicao(&mut self, bloco: &mut [f32]) {
        let quantidade = bloco.len().max(1) as f32;
        match self.transicao {
            Transicao::Estavel => {}
            Transicao::Saindo => {
                for (indice, amostra) in bloco.iter_mut().enumerate() {
                    *amostra *= 1.0 - (indice + 1) as f32 / quantidade;
                }
                self.trocar_receita();
                self.transicao = Transicao::Entrando;
            }
            Transicao::Entrando => {
                for (indice, amostra) in bloco.iter_mut().enumerate() {
                    *amostra *= (indice + 1) as f32 / quantidade;
                }
                self.transicao = if self.desejada == self.atual {
                    Transicao::Estavel
                } else {
                    Transicao::Saindo
                };
            }
        }
    }

    /// Assume a voz desejada: nova receita, filtros e estado zerado.
    fn trocar_receita(&mut self) {
        self.atual = self.desejada;
        self.receita = Receita::de(self.atual);
        for (filtro, receita) in self.filtros.iter_mut().zip(self.receita.filtros) {
            *filtro = Biquad::new(
                receita.map_or(Coeficientes::NEUTRO, |r| coeficientes(r, self.taxa_unidade)),
            );
        }
        self.tom.resetar();
        self.vibrato.resetar();
        self.eco.resetar();
        self.reverb.resetar();
        self.contador_retencao = 0;
        self.retido = 0.0;
    }

    /// Recalcula, uma vez por bloco, o que depende da intensidade.
    fn configurar_bloco(&mut self) {
        let r = self.receita;
        let i = self.intensidade;
        self.tom.definir_semitons(r.semitons * i);
        self.vibrato.configurar(
            r.vibrato.0,
            r.vibrato.1 * i * self.taxa / 1_000.0,
            self.taxa,
        );
        #[allow(clippy::cast_sign_loss, reason = "atraso positivo")]
        let atraso = (r.eco.0 * self.taxa / 1_000.0) as usize;
        self.eco.configurar(atraso, r.eco.1, 0.3);
        self.reverb.configurar(r.reverb.0, r.reverb.1);
    }

    /// Uma amostra pela receita inteira, na intensidade `i`.
    #[inline]
    fn processar_amostra(&mut self, entrada: f32, i: f32) -> f32 {
        let r = self.receita;
        let mut y = if r.semitons == 0.0 {
            entrada
        } else {
            self.tom.processar_amostra(entrada)
        };
        if r.anel.1 > 0.0 {
            let portadora = (TAU * self.fase_anel).sin();
            self.fase_anel = (self.fase_anel + r.anel.0 / self.taxa).fract();
            y += (y * portadora - y) * r.anel.1 * i;
        }
        if r.vibrato.1 > 0.0 {
            y = self.vibrato.processar_amostra(y);
        }
        if r.tremolo.1 > 0.0 {
            let lfo = 0.5 + 0.5 * (TAU * self.fase_tremolo).sin();
            self.fase_tremolo = (self.fase_tremolo + r.tremolo.0 / self.taxa).fract();
            y *= 1.0 - r.tremolo.1 * i * lfo;
        }
        y = self.colorir(y, i);
        if r.eco.2 > 0.0 {
            y += self.eco.processar_amostra(y) * r.eco.2 * i;
        }
        if r.reverb.2 > 0.0 {
            let molhado = self.reverb.processar_amostra(y) * ESCALA_REVERB;
            y = y * (1.0 - 0.3 * r.reverb.2 * i) + molhado * r.reverb.2 * i;
        }
        y * 10.0_f32.powf(r.ganho_db * i / 20.0)
    }

    /// Filtros, distorção e *bitcrusher*, misturados com a intensidade.
    #[inline]
    fn colorir(&mut self, entrada: f32, i: f32) -> f32 {
        let r = self.receita;
        let mut y = entrada;
        if r.filtros.iter().any(Option::is_some) {
            let mut filtrado = y;
            for filtro in &mut self.filtros {
                filtrado = filtro.processar_amostra(filtrado);
            }
            y += (filtrado - y) * i;
        }
        if r.distorcao > 0.0 {
            let rasgado = 0.5 * (r.distorcao * y).tanh();
            y += (rasgado - y) * i;
        }
        if r.esmagar.0 > 1 || r.esmagar.1 < 24.0 {
            if self.contador_retencao == 0 {
                let niveis = 2.0_f32.powf(r.esmagar.1 - 1.0);
                self.retido = (y * niveis).round() / niveis;
            }
            self.contador_retencao = (self.contador_retencao + 1) % r.esmagar.0.max(1);
            y += (self.retido - y) * i;
        }
        y
    }
}

/// Coeficientes de um filtro da receita.
fn coeficientes(filtro: FiltroReceita, taxa: TaxaAmostragem) -> Coeficientes {
    match filtro {
        FiltroReceita::PassaAlta(hz) => Coeficientes::passa_alta(hz, Q_BUTTERWORTH, taxa),
        FiltroReceita::PassaBaixa(hz) => Coeficientes::passa_baixa(hz, Q_BUTTERWORTH, taxa),
        FiltroReceita::Sino(hz, q, db) => Coeficientes::sino(hz, q, db, taxa),
        FiltroReceita::Graves(hz, db) => {
            Coeficientes::prateleira_graves(hz, Q_BUTTERWORTH, db, taxa)
        }
        FiltroReceita::Agudos(hz, db) => {
            Coeficientes::prateleira_agudos(hz, Q_BUTTERWORTH, db, taxa)
        }
    }
}

/// Saturação suave acima de 0,8: a saída nunca passa de 1,0 e nunca estala.
#[inline]
fn suave(x: f32) -> f32 {
    const JOELHO: f32 = 0.8;
    let modulo = x.abs();
    if modulo <= JOELHO {
        x
    } else {
        (JOELHO + (1.0 - JOELHO) * ((modulo - JOELHO) / (1.0 - JOELHO)).tanh()).copysign(x)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    fn voz_sintetica(amostras: usize) -> Vec<f32> {
        (0..amostras)
            .map(|i| {
                let t = i as f32 / 48_000.0;
                0.3 * (2.0 * PI * 180.0 * t).sin() + 0.15 * (2.0 * PI * 1_100.0 * t).sin()
            })
            .collect()
    }

    fn processar(voz: TipoVoz, intensidade: f32, sinal: &mut [f32]) {
        let mut processador = ProcessadorVoz::new(TaxaAmostragem::HZ_48000);
        processador.definir(voz, intensidade);
        for bloco in sinal.chunks_mut(480) {
            processador.processar(bloco);
        }
    }

    #[test]
    fn nenhuma_nao_toca_no_sinal() {
        let original = voz_sintetica(9_600);
        let mut sinal = original.clone();
        processar(TipoVoz::Nenhuma, 1.0, &mut sinal);
        assert_eq!(sinal, original);
    }

    #[test]
    fn todas_as_vozes_ficam_finitas_limitadas_e_audiveis() {
        for voz in TipoVoz::TODAS {
            let mut sinal = voz_sintetica(48_000 * 2);
            processar(voz, 1.0, &mut sinal);
            assert!(
                sinal.iter().all(|x| x.is_finite() && x.abs() <= 1.0),
                "{voz:?}"
            );
            let energia: f32 = sinal[48_000..].iter().map(|x| x * x).sum();
            assert!(energia > 1.0, "{voz:?} ficou muda: {energia}");
        }
    }

    #[test]
    fn trocar_de_voz_no_meio_do_audio_nao_estala() {
        let mut processador = ProcessadorVoz::new(TaxaAmostragem::HZ_48000);
        let mut sinal = voz_sintetica(48_000 * 3);
        for (indice, bloco) in sinal.chunks_mut(480).enumerate() {
            match indice {
                0 => processador.definir(TipoVoz::Robo, 1.0),
                100 => processador.definir(TipoVoz::Esquilo, 1.0),
                200 => processador.definir(TipoVoz::Nenhuma, 1.0),
                _ => {}
            }
            processador.processar(bloco);
        }
        let maior_passo = sinal
            .windows(2)
            .map(|par| (par[1] - par[0]).abs())
            .fold(0.0_f32, f32::max);
        assert!(maior_passo < 0.6, "{maior_passo}");
        assert_eq!(processador.atual(), TipoVoz::Nenhuma);
    }
}
