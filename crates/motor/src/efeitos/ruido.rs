use std::sync::atomic::Ordering;

use dsp::{Amostras, TaxaAmostragem, QUADRO_MODELO_AMOSTRAS};

use crate::inferencia::{ConexaoIa, Quadro};

const QUADROS_HISTORICO: usize = 8;
const QUADROS_FOLGA_IA: u64 = 2;
const QUADROS_RETENCAO: u32 = 8;
const SOLTURA_POR_QUADRO: f32 = 0.794;
const GANHO_MINIMO_VOZ: f32 = 0.25;
const QUADROS_VOZ_CONFIRMADA: u32 = 2;
const ENERGIA_MINIMA: f32 = 1e-6;
/// Fala: o som cru passa 6 dB acima do ruído de fundo.
const MARGEM_FALA: f32 = 3.98;
/// O ruído de fundo medido sobe ~2 dB/s quando o som fica mais alto que ele.
const SUBIDA_PISO_POR_QUADRO: f32 = 1.005;
/// 30 ms seguidos acima do ruído contam como fala; estalos de tecla são mais curtos.
const QUADROS_FALA: u32 = 3;
/// Com fala detectada, a IA tira no máximo 6 dB: palavra curta ("não") nunca some.
const GANHO_PISO_FALA: f32 = 0.5;
/// A IA também precisa ver indício de voz (tirar menos de 35 dB). Ruído puro, como ventilador,
/// ela tira 55 a 65 dB: sem esse indício, um ruído alto e irregular abriria passagem sozinho.
const GANHO_INDICIO_FALA: f32 = 0.018;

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
    detector: DetectorFala,
}

/// Detecta fala no som cru, antes da IA, comparando com o ruído de fundo.
///
/// A saída da IA sai atrasada em relação ao microfone, então o detector já viu os quadros
/// seguintes: decide se um quadro é fala olhando um pouco à frente, e o começo da palavra
/// não se perde.
#[derive(Debug, Clone, Copy)]
struct DetectorFala {
    piso: f32,
    corridas: [u32; QUADROS_HISTORICO],
}

impl Default for DetectorFala {
    fn default() -> Self {
        Self {
            piso: f32::INFINITY,
            corridas: [0; QUADROS_HISTORICO],
        }
    }
}

impl DetectorFala {
    fn observar(&mut self, sequencia: u64, quadro: &[f32]) {
        let energia_quadro = energia(quadro);
        let ativo = energia_quadro > ENERGIA_MINIMA && energia_quadro > self.piso * MARGEM_FALA;
        if energia_quadro < self.piso {
            self.piso = energia_quadro.max(ENERGIA_MINIMA);
        } else {
            self.piso *= SUBIDA_PISO_POR_QUADRO;
        }
        let anterior = sequencia
            .checked_sub(1)
            .map_or(0, |seq| self.corridas[indice_historico(seq)]);
        self.corridas[indice_historico(sequencia)] =
            if ativo { anterior.saturating_add(1) } else { 0 };
    }

    /// O quadro `origem` faz parte de pelo menos `QUADROS_FALA` quadros seguidos de fala.
    fn fala(&self, origem: u64, ultima: u64) -> bool {
        (0..u64::from(QUADROS_FALA))
            .map(|passo| origem + passo)
            .filter(|seq| *seq <= ultima && ultima - seq < QUADROS_HISTORICO as u64)
            .any(|seq| self.corridas[indice_historico(seq)] >= QUADROS_FALA)
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Retencao {
    ganho_retido: f32,
    quadros_com_voz: u32,
    quadros_restantes: u32,
    mistura_anterior: f32,
}

impl Retencao {
    fn aplicar(
        &mut self,
        entrada: &[f32; QUADRO_MODELO_AMOSTRAS],
        saida: &mut [f32; QUADRO_MODELO_AMOSTRAS],
        fala: bool,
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
        if fala && ganho >= GANHO_INDICIO_FALA && self.ganho_retido < GANHO_PISO_FALA {
            self.ganho_retido = GANHO_PISO_FALA;
            self.quadros_restantes = QUADROS_RETENCAO;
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
                    detector: DetectorFala::default(),
                }
            }),
        }
    }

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
        self.detector.observar(sequencia, &self.acumulado[..]);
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
                    let ultima = self.proxima_sequencia.saturating_sub(1);
                    let fala = self.detector.fala(origem, ultima);
                    self.retencao.aplicar(&entrada, &mut amostras, fala);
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
        self.detector = DetectorFala::default();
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
            retencao.aplicar(&entrada, &mut fala, false);
        }
        let mut buraco = quadro(0.005);
        retencao.aplicar(&entrada, &mut buraco, false);
        let mut seguinte = quadro(0.005);
        retencao.aplicar(&entrada, &mut seguinte, false);
        let fim = seguinte[QUADRO_MODELO_AMOSTRAS - 1];
        assert!(fim > 0.07, "buraco não preenchido: {fim}");
    }

    #[test]
    fn estalo_curto_nao_arma_a_retencao() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        let mut estalo = quadro(0.08);
        retencao.aplicar(&entrada, &mut estalo, false);
        let mut depois = quadro(0.001);
        retencao.aplicar(&entrada, &mut depois, false);
        let mut seguinte = quadro(0.001);
        retencao.aplicar(&entrada, &mut seguinte, false);
        assert!(seguinte.iter().all(|amostra| *amostra < 0.0015));
    }

    #[test]
    fn pausa_longa_volta_a_remover_o_ruido() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        let mut fala = quadro(0.08);
        retencao.aplicar(&entrada, &mut fala, false);
        let mut ultimo = 1.0;
        for _ in 0..50 {
            let mut ruido = quadro(0.001);
            retencao.aplicar(&entrada, &mut ruido, false);
            ultimo = ruido[QUADRO_MODELO_AMOSTRAS - 1];
        }
        assert!(ultimo < 0.002, "ruído voltou na pausa: {ultimo}");
    }

    fn detector_com_ruido(quadros: u64) -> DetectorFala {
        let mut detector = DetectorFala::default();
        for seq in 0..quadros {
            detector.observar(seq, &quadro(0.01));
        }
        detector
    }

    #[test]
    fn palavra_curta_que_a_ia_apaga_inteira_continua_saindo() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        let mut primeiro = quadro(0.003);
        retencao.aplicar(&entrada, &mut primeiro, true);
        let mut segundo = quadro(0.003);
        retencao.aplicar(&entrada, &mut segundo, true);
        let fim = segundo[QUADRO_MODELO_AMOSTRAS - 1];
        assert!(fim >= 0.049, "palavra apagada: {fim}");
    }

    #[test]
    fn ruido_alto_que_a_ia_apaga_inteiro_continua_fora() {
        let mut retencao = Retencao::default();
        let entrada = quadro(0.1);
        for _ in 0..20 {
            let mut ventilador = quadro(0.0001);
            retencao.aplicar(&entrada, &mut ventilador, true);
            assert!(ventilador.iter().all(|amostra| *amostra < 0.0002));
        }
    }

    #[test]
    fn ruido_de_fundo_constante_nao_conta_como_fala() {
        let detector = detector_com_ruido(40);
        assert!(!detector.fala(30, 39));
    }

    #[test]
    fn detector_pega_o_comeco_da_palavra_olhando_a_frente() {
        let mut detector = detector_com_ruido(40);
        for seq in 40..43 {
            detector.observar(seq, &quadro(0.05));
        }
        assert!(!detector.fala(39, 42));
        assert!(detector.fala(40, 42), "primeiro quadro da palavra perdido");
        for seq in 43..55 {
            detector.observar(seq, &quadro(0.05));
        }
        assert!(detector.fala(54, 54));
    }

    #[test]
    fn estalo_de_tecla_nao_conta_como_fala() {
        let mut detector = detector_com_ruido(40);
        detector.observar(40, &quadro(0.2));
        detector.observar(41, &quadro(0.2));
        for seq in 42..46 {
            detector.observar(seq, &quadro(0.01));
        }
        assert!(!detector.fala(40, 45));
        assert!(!detector.fala(41, 45));
    }
}
