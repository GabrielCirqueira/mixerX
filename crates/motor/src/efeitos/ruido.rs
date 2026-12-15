//! Supressão de ruído no lado do áudio: entrega quadros à thread de IA e recolhe o resultado.
//!
//! Sem a IA iniciada, o efeito deixa o áudio passar (latência zero).

use std::sync::atomic::Ordering;

use dsp::{Amostras, TaxaAmostragem, QUADRO_MODELO_AMOSTRAS};

use crate::inferencia::{ConexaoIa, Quadro};

/// Quadros de entrada guardados para o caso de o resultado da IA atrasar.
const QUADROS_HISTORICO: usize = 8;
/// Quadros de folga dados à thread de IA antes de usar o resultado.
///
/// O driver às vezes completa dois quadros no mesmo callback (pedaços que não são
/// múltiplos de 480, mic a 44,1 kHz); com um quadro só de folga, o segundo saía cru e a
/// alternância entre quadros tratados e crus soava robótica, com zumbido de 100 Hz.
const QUADROS_FOLGA_IA: u64 = 2;
/// Retenção depois de um quadro com voz: buracos mais curtos que isto (80 ms) são preenchidos.
///
/// Medido em gravações reais com ruído forte: 80 ms e −2 dB por quadro tiraram 3/4 dos
/// saltos bruscos de volume dentro da fala sem aumentar o ruído nas pausas.
const QUADROS_RETENCAO: u32 = 8;
/// Quanto a retenção solta por quadro de 10 ms depois do tempo de retenção (−2 dB).
const SOLTURA_POR_QUADRO: f32 = 0.794;
/// Ganho da IA (saída/entrada) a partir do qual o quadro conta como voz (−12 dB).
const GANHO_MINIMO_VOZ: f32 = 0.25;
/// Quadros seguidos com voz para armar a retenção: um estalo de tecla dura menos que isto.
const QUADROS_VOZ_CONFIRMADA: u32 = 2;
/// Abaixo desta energia o quadro de entrada é tido como silêncio.
const ENERGIA_MINIMA: f32 = 1e-6;

/// A supressão de ruído na cadeia.
#[derive(Debug)]
pub struct EfeitoSupressaoRuido {
    conexao: Option<EstadoConexao>,
}

#[derive(Debug)]
struct EstadoConexao {
    ia: ConexaoIa,
    quadros_atraso_modelo: u64,
    acumulado: Box<[f32; QUADRO_MODELO_AMOSTRAS]>,
    preenchido: usize,
    historico: Vec<[f32; QUADRO_MODELO_AMOSTRAS]>,
    saida: Vec<f32>,
    inicio_saida: usize,
    tamanho_saida: usize,
    proxima_sequencia: u64,
    retencao: Retencao,
}

/// Preenche buracos curtos que a IA abre no meio da fala.
///
/// Com ruído de fundo forte, a IA afunda finais e começos de palavra em 20–40 dB por
/// 10–50 ms e volta em seguida: a voz soa picotada. Aqui o maior ganho recente da IA
/// (saída/entrada) fica retido por [`QUADROS_RETENCAO`] e depois solta aos poucos; enquanto
/// a IA estiver abaixo dele, a diferença é completada com a entrada alinhada. A retenção só
/// é armada por voz confirmada ([`QUADROS_VOZ_CONFIRMADA`] quadros seguidos com ganho alto),
/// para um estalo de tecla não segurar ruído; nas pausas ela solta e o ruído segue removido.
#[derive(Debug, Default, Clone, Copy)]
struct Retencao {
    ganho_retido: f32,
    quadros_com_voz: u32,
    quadros_restantes: u32,
    mistura_anterior: f32,
}

impl Retencao {
    /// Completa `saida` (resultado da IA) com `entrada` (o mesmo trecho, cru) onde a IA afundou.
    fn aplicar(
        &mut self,
        entrada: &[f32; QUADRO_MODELO_AMOSTRAS],
        saida: &mut [f32; QUADRO_MODELO_AMOSTRAS],
    ) {
        let energia_entrada = energia(entrada);
        let ganho = if energia_entrada > ENERGIA_MINIMA {
            (energia(saida) / energia_entrada).sqrt().min(1.0)
        } else {
            0.0
        };
        if ganho >= GANHO_MINIMO_VOZ {
            self.quadros_com_voz = self.quadros_com_voz.saturating_add(1);
        } else {
            self.quadros_com_voz = 0;
        }
        let voz_confirmada = self.quadros_com_voz >= QUADROS_VOZ_CONFIRMADA;
        if voz_confirmada && ganho >= self.ganho_retido {
            self.ganho_retido = ganho;
            self.quadros_restantes = QUADROS_RETENCAO;
        } else if self.quadros_restantes > 0 {
            self.quadros_restantes -= 1;
        } else {
            self.ganho_retido *= SOLTURA_POR_QUADRO;
        }
        let mistura = (self.ganho_retido - ganho).max(0.0);
        let passo = (mistura - self.mistura_anterior) / QUADRO_MODELO_AMOSTRAS as f32;
        let mut atual = self.mistura_anterior;
        for (destino, cru) in saida.iter_mut().zip(entrada) {
            atual += passo;
            *destino += cru * atual;
        }
        self.mistura_anterior = mistura;
    }
}

fn energia(quadro: &[f32]) -> f32 {
    quadro.iter().map(|amostra| amostra * amostra).sum()
}

impl EfeitoSupressaoRuido {
    pub(crate) fn new(conexao: Option<ConexaoIa>) -> Self {
        Self {
            conexao: conexao.map(|ia| {
                let quadros_atraso_modelo =
                    (ia.latencia_modelo.valor() / QUADRO_MODELO_AMOSTRAS) as u64;
                EstadoConexao {
                    ia,
                    quadros_atraso_modelo,
                    acumulado: Box::new([0.0; QUADRO_MODELO_AMOSTRAS]),
                    preenchido: 0,
                    historico: vec![[0.0; QUADRO_MODELO_AMOSTRAS]; QUADROS_HISTORICO],
                    saida: Vec::new(),
                    inicio_saida: 0,
                    tamanho_saida: 0,
                    proxima_sequencia: 0,
                    retencao: Retencao::default(),
                }
            }),
        }
    }

    /// Indica se a IA está conectada (se não, o efeito deixa o áudio passar).
    #[must_use]
    pub fn conectado(&self) -> bool {
        self.conexao.is_some()
    }

    pub(crate) fn preparar(&mut self, _taxa: TaxaAmostragem, bloco_maximo: Amostras) {
        if let Some(estado) = self.conexao.as_mut() {
            estado.saida = vec![0.0; bloco_maximo.valor() + 2 * QUADRO_MODELO_AMOSTRAS];
            estado.resetar();
        }
    }

    pub(crate) fn processar(&mut self, bloco: &mut [f32]) {
        if let Some(estado) = self.conexao.as_mut() {
            estado.processar(bloco);
        }
    }

    pub(crate) fn resetar(&mut self) {
        if let Some(estado) = self.conexao.as_mut() {
            estado.resetar();
        }
    }

    /// Atraso do modelo + a folga da troca com a thread (2 400 amostras = 50 ms).
    pub(crate) fn latencia(&self) -> Amostras {
        self.conexao.as_ref().map_or(Amostras::ZERO, |estado| {
            Amostras::new(
                estado.ia.latencia_modelo.valor()
                    + QUADROS_FOLGA_IA as usize * QUADRO_MODELO_AMOSTRAS,
            )
        })
    }
}

impl EstadoConexao {
    fn processar(&mut self, bloco: &mut [f32]) {
        for &amostra in bloco.iter() {
            self.acumulado[self.preenchido] = if amostra.is_finite() { amostra } else { 0.0 };
            self.preenchido += 1;
            if self.preenchido == QUADRO_MODELO_AMOSTRAS {
                self.preenchido = 0;
                self.quadro_completo();
            }
        }
        for amostra in bloco.iter_mut() {
            *amostra = self.retirar_saida();
        }
    }

    fn quadro_completo(&mut self) {
        let sequencia = self.proxima_sequencia;
        self.proxima_sequencia += 1;
        self.historico[indice_historico(sequencia)] = *self.acumulado;
        let quadro = Quadro {
            sequencia,
            amostras: *self.acumulado,
        };
        if self.ia.para_ia.push(quadro).is_err() {
            self.ia
                .estatisticas
                .quadros_perdidos
                .fetch_add(1, Ordering::Relaxed);
        }
        self.ia.thread.unpark();
        match sequencia.checked_sub(QUADROS_FOLGA_IA) {
            Some(anterior) => self.emitir(anterior),
            None => self.empurrar_saida(None),
        }
    }

    /// Põe na saída o resultado da IA para `sequencia`, ou a entrada crua alinhada se atrasou.
    fn emitir(&mut self, sequencia: u64) {
        while self
            .ia
            .da_ia
            .peek()
            .is_ok_and(|quadro| quadro.sequencia < sequencia)
        {
            let _ = self.ia.da_ia.pop();
        }
        if self
            .ia
            .da_ia
            .peek()
            .is_ok_and(|quadro| quadro.sequencia == sequencia)
        {
            if let Ok(pronto) = self.ia.da_ia.pop() {
                let mut amostras = pronto.amostras;
                if let Some(origem) = sequencia.checked_sub(self.quadros_atraso_modelo) {
                    let entrada = self.historico[indice_historico(origem)];
                    self.retencao.aplicar(&entrada, &mut amostras);
                }
                self.empurrar_saida(Some(&amostras));
                return;
            }
        }
        self.ia
            .estatisticas
            .quadros_atrasados
            .fetch_add(1, Ordering::Relaxed);
        let cru = sequencia
            .checked_sub(self.quadros_atraso_modelo)
            .map(|origem| self.historico[indice_historico(origem)]);
        self.empurrar_saida(cru.as_ref());
    }

    fn empurrar_saida(&mut self, quadro: Option<&[f32; QUADRO_MODELO_AMOSTRAS]>) {
        let capacidade = self.saida.len();
        if capacidade == 0 {
            return;
        }
        for indice in 0..QUADRO_MODELO_AMOSTRAS {
            if self.tamanho_saida == capacidade {
                break;
            }
            let destino = (self.inicio_saida + self.tamanho_saida) % capacidade;
            self.saida[destino] = quadro.map_or(0.0, |amostras| amostras[indice]);
            self.tamanho_saida += 1;
        }
    }

    fn retirar_saida(&mut self) -> f32 {
        if self.tamanho_saida == 0 {
            return 0.0;
        }
        let amostra = self.saida[self.inicio_saida];
        self.inicio_saida = (self.inicio_saida + 1) % self.saida.len();
        self.tamanho_saida -= 1;
        amostra
    }

    fn resetar(&mut self) {
        self.preenchido = 0;
        self.inicio_saida = 0;
        self.tamanho_saida = 0;
        for quadro in &mut self.historico {
            quadro.fill(0.0);
        }
        self.retencao = Retencao::default();
    }
}

fn indice_historico(sequencia: u64) -> usize {
    (sequencia % QUADROS_HISTORICO as u64) as usize
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadro(valor: f32) -> [f32; QUADRO_MODELO_AMOSTRAS] {
        [valor; QUADRO_MODELO_AMOSTRAS]
    }

    #[test]
    fn buraco_curto_no_meio_da_fala_e_preenchido() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        for _ in 0..5 {
            let mut fala = quadro(0.08);
            retencao.aplicar(&entrada, &mut fala);
        }
        // A IA afunda um quadro (−26 dB) com a mesma entrada: a saída volta perto da fala.
        let mut buraco = quadro(0.005);
        retencao.aplicar(&entrada, &mut buraco);
        let mut seguinte = quadro(0.005);
        retencao.aplicar(&entrada, &mut seguinte);
        let fim = seguinte[QUADRO_MODELO_AMOSTRAS - 1];
        assert!(fim > 0.07, "buraco não preenchido: {fim}");
    }

    #[test]
    fn estalo_curto_nao_arma_a_retencao() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        // Um quadro só com ganho alto (tecla) e depois a IA corta: nada é completado.
        let mut estalo = quadro(0.08);
        retencao.aplicar(&entrada, &mut estalo);
        let mut depois = quadro(0.001);
        retencao.aplicar(&entrada, &mut depois);
        let mut seguinte = quadro(0.001);
        retencao.aplicar(&entrada, &mut seguinte);
        assert!(seguinte.iter().all(|amostra| *amostra < 0.0015));
    }

    #[test]
    fn pausa_longa_volta_a_remover_o_ruido() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        let mut fala = quadro(0.08);
        retencao.aplicar(&entrada, &mut fala);
        let mut ultimo = 1.0;
        for _ in 0..50 {
            let mut ruido = quadro(0.001);
            retencao.aplicar(&entrada, &mut ruido);
            ultimo = ruido[QUADRO_MODELO_AMOSTRAS - 1];
        }
        assert!(ultimo < 0.002, "ruído voltou na pausa: {ultimo}");
    }
}
