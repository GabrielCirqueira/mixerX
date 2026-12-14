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
                self.empurrar_saida(Some(&pronto.amostras));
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
    }
}

fn indice_historico(sequencia: u64) -> usize {
    (sequencia % QUADROS_HISTORICO as u64) as usize
}
