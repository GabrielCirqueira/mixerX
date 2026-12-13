//! Limiter de pico com *lookahead*: a rede de segurança no fim da cadeia.
//!
//! Algoritmo (por amostra, sem alocar):
//! 1. ganho necessário `r = min(1, teto / |x|)`;
//! 2. mínimo de `r` numa janela de `L + 1` amostras (fila monotônica pré-alocada);
//! 3. *release* exponencial: o ganho só sobe devagar, desce na hora;
//! 4. média móvel de `L` amostras, que transforma o degrau numa rampa suave;
//! 5. o sinal sai atrasado em `L` amostras e multiplicado por esse ganho.
//!
//! Como a janela do mínimo cobre toda a média móvel, o ganho aplicado a cada amostra
//! nunca é maior que o necessário para ela: a saída não passa do teto. Um *clamp* final
//! cobre o erro de arredondamento.

use crate::processador::Processador;
use crate::sinal::coeficiente_suavizacao;
use crate::unidades::{Amostras, Decibeis, GanhoLinear, Milissegundos, TaxaAmostragem};

/// Teto mais baixo aceito, em dBFS.
pub const TETO_MINIMO_DB: f32 = -12.0;
/// Teto mais alto aceito, em dBFS.
pub const TETO_MAXIMO_DB: f32 = 0.0;
/// Teto padrão, em dBFS.
pub const TETO_PADRAO_DB: f32 = -1.0;
/// Release mais curto aceito, em ms.
pub const RELEASE_MINIMO_MS: f32 = 10.0;
/// Release mais longo aceito, em ms.
pub const RELEASE_MAXIMO_MS: f32 = 500.0;
/// Release padrão, em ms.
pub const RELEASE_PADRAO_MS: f32 = 50.0;
/// Tempo de *lookahead* (fixo): atraso que o limiter adiciona.
pub const LOOKAHEAD_MS: f32 = 1.5;

/// Limiter de pico com *lookahead* de 1,5 ms e garantia de teto.
#[derive(Debug, Clone)]
pub struct Limiter {
    teto_db: f32,
    teto_linear: f32,
    release_ms: f32,
    coeficiente_release: f32,
    lookahead: usize,
    atraso: Vec<f32>,
    media: Vec<f32>,
    soma_media: f64,
    minimos: FilaMinimo,
    posicao: usize,
    ganho_liberado: f32,
    menor_ganho_bloco: f32,
}

impl Limiter {
    /// Cria o limiter com teto e release (limitados às faixas aceitas).
    #[must_use]
    pub fn new(teto: Decibeis, release: Milissegundos) -> Self {
        let mut limiter = Self {
            teto_db: TETO_PADRAO_DB,
            teto_linear: 1.0,
            release_ms: RELEASE_PADRAO_MS,
            coeficiente_release: 0.0,
            lookahead: 0,
            atraso: Vec::new(),
            media: Vec::new(),
            soma_media: 0.0,
            minimos: FilaMinimo::default(),
            posicao: 0,
            ganho_liberado: 1.0,
            menor_ganho_bloco: 1.0,
        };
        limiter.definir_teto(teto);
        limiter.release_ms = release.valor().clamp(RELEASE_MINIMO_MS, RELEASE_MAXIMO_MS);
        limiter
    }

    /// Define o teto (−12 a 0 dBFS). A média móvel suaviza a mudança.
    pub fn definir_teto(&mut self, teto: Decibeis) {
        let db = teto.valor().clamp(TETO_MINIMO_DB, TETO_MAXIMO_DB);
        if db.to_bits() == self.teto_db.to_bits() && self.teto_linear < 1.0 {
            return;
        }
        self.teto_db = db;
        self.teto_linear = Decibeis::try_from(db)
            .unwrap_or(Decibeis::ZERO)
            .to_linear()
            .valor();
    }

    /// Define o release (10 a 500 ms). Só recalcula o coeficiente se mudou.
    pub fn definir_release(&mut self, release: Milissegundos, taxa: TaxaAmostragem) {
        let ms = release.valor().clamp(RELEASE_MINIMO_MS, RELEASE_MAXIMO_MS);
        if ms.to_bits() == self.release_ms.to_bits() {
            return;
        }
        self.release_ms = ms;
        self.coeficiente_release = coeficiente_release(ms, taxa);
    }

    /// Teto atual em escala linear.
    #[must_use]
    pub fn teto_linear(&self) -> f32 {
        self.teto_linear
    }

    /// Maior redução de ganho do último bloco, em dB (0 = não atuou; negativo = reduzindo).
    #[must_use]
    pub fn reducao_db(&self) -> f32 {
        GanhoLinear::try_from(self.menor_ganho_bloco)
            .map_or(0.0, |ganho| Decibeis::from_linear(ganho).valor())
    }

    fn processar_amostra(&mut self, entrada: f32) -> f32 {
        let entrada = if entrada.is_finite() { entrada } else { 0.0 };
        let magnitude = entrada.abs();
        let necessario = if magnitude > self.teto_linear {
            self.teto_linear / magnitude
        } else {
            1.0
        };

        let segurado = self.minimos.empurrar(necessario);
        self.ganho_liberado = if segurado < self.ganho_liberado {
            segurado
        } else {
            segurado + (self.ganho_liberado - segurado) * self.coeficiente_release
        };

        let antigo_media = self.media[self.posicao];
        self.media[self.posicao] = self.ganho_liberado;
        self.soma_media += f64::from(self.ganho_liberado) - f64::from(antigo_media);
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            reason = "lookahead tem dezenas de amostras; a soma volta para f32 no fim"
        )]
        let ganho = (self.soma_media / self.lookahead as f64) as f32;

        let atrasada = self.atraso[self.posicao];
        self.atraso[self.posicao] = entrada;
        self.posicao = (self.posicao + 1) % self.lookahead;

        self.menor_ganho_bloco = self.menor_ganho_bloco.min(ganho);
        (atrasada * ganho).clamp(-self.teto_linear, self.teto_linear)
    }
}

impl Processador for Limiter {
    fn preparar(&mut self, taxa_amostragem: TaxaAmostragem, _tamanho_maximo_bloco: Amostras) {
        self.lookahead = Milissegundos::try_from(LOOKAHEAD_MS)
            .unwrap_or(Milissegundos::ZERO)
            .to_amostras(taxa_amostragem)
            .valor()
            .max(1);
        self.coeficiente_release = coeficiente_release(self.release_ms, taxa_amostragem);
        self.atraso = vec![0.0; self.lookahead];
        self.media = vec![1.0; self.lookahead];
        self.minimos = FilaMinimo::com_janela(self.lookahead + 1);
        self.resetar();
    }

    fn processar(&mut self, bloco: &mut [f32]) {
        if self.lookahead == 0 {
            return;
        }
        self.menor_ganho_bloco = 1.0;
        for amostra in bloco {
            *amostra = self.processar_amostra(*amostra);
        }
    }

    fn resetar(&mut self) {
        self.atraso.fill(0.0);
        self.media.fill(1.0);
        #[allow(
            clippy::cast_precision_loss,
            reason = "lookahead tem dezenas de amostras"
        )]
        let soma = self.lookahead as f64;
        self.soma_media = soma;
        self.minimos.limpar();
        self.posicao = 0;
        self.ganho_liberado = 1.0;
        self.menor_ganho_bloco = 1.0;
    }

    fn latencia(&self) -> Amostras {
        Amostras::new(self.lookahead)
    }
}

fn coeficiente_release(ms: f32, taxa: TaxaAmostragem) -> f32 {
    coeficiente_suavizacao(
        Milissegundos::try_from(ms).unwrap_or(Milissegundos::ZERO),
        taxa,
    )
}

/// Mínimo deslizante numa janela fixa (fila monotônica em anel, pré-alocada).
#[derive(Debug, Clone, Default)]
struct FilaMinimo {
    valores: Vec<f32>,
    posicoes: Vec<u64>,
    inicio: usize,
    tamanho: usize,
    janela: u64,
    contador: u64,
}

impl FilaMinimo {
    fn com_janela(janela: usize) -> Self {
        Self {
            valores: vec![0.0; janela],
            posicoes: vec![0; janela],
            inicio: 0,
            tamanho: 0,
            janela: janela as u64,
            contador: 0,
        }
    }

    fn limpar(&mut self) {
        self.inicio = 0;
        self.tamanho = 0;
        self.contador = 0;
    }

    /// Inclui um valor e devolve o mínimo das últimas `janela` entradas.
    fn empurrar(&mut self, valor: f32) -> f32 {
        let capacidade = self.valores.len();
        if capacidade == 0 {
            return valor;
        }
        while self.tamanho > 0 {
            let ultimo = (self.inicio + self.tamanho - 1) % capacidade;
            if self.valores[ultimo] >= valor {
                self.tamanho -= 1;
            } else {
                break;
            }
        }
        while self.tamanho > 0 && self.posicoes[self.inicio] + self.janela <= self.contador {
            self.inicio = (self.inicio + 1) % capacidade;
            self.tamanho -= 1;
        }
        let destino = (self.inicio + self.tamanho) % capacidade;
        self.valores[destino] = valor;
        self.posicoes[destino] = self.contador;
        self.tamanho += 1;
        self.contador += 1;
        self.valores[self.inicio]
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::dinamica::ganho::Ganho;
    use crate::pico;
    use crate::testes::{seno, BLOCO_PADRAO_AMOSTRAS};

    fn padrao() -> Limiter {
        Limiter::new(
            Decibeis::try_from(TETO_PADRAO_DB).unwrap(),
            Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap(),
        )
    }

    fn preparado() -> Limiter {
        let mut limiter = padrao();
        limiter.preparar(
            TaxaAmostragem::HZ_48000,
            Amostras::new(BLOCO_PADRAO_AMOSTRAS),
        );
        limiter
    }

    crate::suite_basica_processador!(suite_limiter, padrao());

    #[test]
    fn latencia_e_um_milissegundo_e_meio() {
        assert_eq!(preparado().latencia(), Amostras::new(72));
        let mut limiter = padrao();
        limiter.preparar(TaxaAmostragem::HZ_44100, Amostras::new(441));
        assert_eq!(limiter.latencia(), Amostras::new(66));
    }

    #[test]
    fn sinal_abaixo_do_teto_passa_intacto_e_atrasado() {
        let mut limiter = preparado();
        let entrada = seno(440.0, 0.5, TaxaAmostragem::HZ_48000, 4_800);
        let mut saida = entrada.clone();
        limiter.processar(&mut saida);
        for (indice, valor) in saida.iter().enumerate().skip(72) {
            assert!((valor - entrada[indice - 72]).abs() < 1e-6);
        }
        assert!(limiter.reducao_db().abs() < 1e-6);
    }

    #[test]
    fn transiente_isolado_nao_passa_do_teto() {
        let mut limiter = preparado();
        let mut bloco = vec![0.1_f32; 960];
        bloco[300] = 8.0;
        bloco[301] = -6.0;
        limiter.processar(&mut bloco);
        let teto = limiter.teto_linear();
        assert!(pico(&bloco) <= teto, "{} > {teto}", pico(&bloco));
        assert!(limiter.reducao_db() < -18.0, "{}", limiter.reducao_db());
    }

    #[test]
    fn seno_alto_sai_no_teto_sem_distorcer_muito() {
        let mut limiter = preparado();
        let mut sinal = seno(200.0, 2.0, TaxaAmostragem::HZ_48000, 48_000);
        limiter.processar(&mut sinal);
        let estavel = &sinal[24_000..];
        let teto = limiter.teto_linear();
        assert!(pico(estavel) <= teto);
        assert!(
            pico(estavel) > teto * 0.9,
            "deveria ficar perto do teto: {}",
            pico(estavel)
        );
    }

    #[test]
    fn release_devolve_o_ganho_depois_do_pico() {
        let mut limiter = preparado();
        let mut alto = vec![3.0_f32; 480];
        limiter.processar(&mut alto);
        // Release de 50 ms: 100 ms depois ainda reduz; 500 ms depois (10 constantes) voltou.
        let mut baixo = vec![0.1_f32; 24_000];
        limiter.processar(&mut baixo);
        assert!(baixo[4_800] < 0.095, "{}", baixo[4_800]);
        assert!((baixo[23_999] - 0.1).abs() < 1e-3, "{}", baixo[23_999]);
    }

    proptest! {
        #[test]
        fn proptest_saida_nunca_passa_do_teto(
            amostras in prop::collection::vec(-10.0_f32..10.0, 1..2_000),
            ganho_db in -24.0_f32..36.0,
            teto_db in TETO_MINIMO_DB..=TETO_MAXIMO_DB,
        ) {
            let mut ganho = Ganho::new(Decibeis::try_from(ganho_db).unwrap());
            let mut limiter = Limiter::new(
                Decibeis::try_from(teto_db).unwrap(),
                Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap(),
            );
            ganho.preparar(TaxaAmostragem::HZ_48000, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
            limiter.preparar(TaxaAmostragem::HZ_48000, Amostras::new(BLOCO_PADRAO_AMOSTRAS));
            let mut bloco = amostras;
            for pedaco in bloco.chunks_mut(BLOCO_PADRAO_AMOSTRAS) {
                ganho.processar(pedaco);
                limiter.processar(pedaco);
            }
            let teto = limiter.teto_linear();
            prop_assert!(bloco.iter().all(|amostra| amostra.abs() <= teto));
        }
    }
}
