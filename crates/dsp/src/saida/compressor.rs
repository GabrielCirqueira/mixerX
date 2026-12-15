use crate::dinamica::curva::{reducao, Razao};
use crate::dinamica::detector::Envelope;
use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, GanhoLinear, Milissegundos, TaxaAmostragem};

const LIMIAR_PADRAO_DB: f32 = -18.0;
const RAZAO_PADRAO: f32 = 3.0;
const JOELHO_FIXO_DB: f32 = 6.0;
const ATAQUE_PADRAO_MS: f32 = 8.0;
const RELEASE_PADRAO_MS: f32 = 160.0;
const PISO_NIVEL_LINEAR: f32 = 1.0e-6;
const FATOR_DB: f32 = 20.0;
const BASE_DB: f32 = 10.0;

#[derive(Debug, Clone, Copy)]
pub struct ConfigCompressorEstereo {
    pub limiar: Decibeis,
    pub razao: Razao,
    pub ataque: Milissegundos,
    pub release: Milissegundos,
    pub compensacao: Decibeis,
}

impl Default for ConfigCompressorEstereo {
    fn default() -> Self {
        Self {
            limiar: Decibeis::try_from(LIMIAR_PADRAO_DB).unwrap_or(Decibeis::ZERO),
            razao: Razao::saturada(RAZAO_PADRAO),
            ataque: Milissegundos::try_from(ATAQUE_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
            release: Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
            compensacao: Decibeis::ZERO,
        }
    }
}

#[derive(Debug)]
pub struct CompressorEstereo {
    taxa: TaxaAmostragem,
    config: ConfigCompressorEstereo,
    detector: Envelope,
    envelope_reducao: Envelope,
    compensacao_linear: ParametroSuavizado,
    reducao_bloco_db: f32,
}

impl Default for CompressorEstereo {
    fn default() -> Self {
        Self::new(ConfigCompressorEstereo::default())
    }
}

impl CompressorEstereo {
    #[must_use]
    pub fn new(config: ConfigCompressorEstereo) -> Self {
        let taxa = TaxaAmostragem::HZ_48000;
        let zero_ms = Milissegundos::ZERO;
        let queda_detector = Milissegundos::try_from(10.0).unwrap_or(zero_ms);
        let tempo_rampa = Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(zero_ms);
        Self {
            taxa,
            config,
            detector: Envelope::new(zero_ms, queda_detector, taxa),
            envelope_reducao: Envelope::new(config.ataque, config.release, taxa),
            compensacao_linear: ParametroSuavizado::new(
                config.compensacao.to_linear().valor(),
                tempo_rampa,
                Rampa::Linear,
            ),
            reducao_bloco_db: 0.0,
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.taxa = taxa;
        let queda = Milissegundos::try_from(10.0).unwrap_or(Milissegundos::ZERO);
        self.detector
            .definir_tempos(Milissegundos::ZERO, queda, taxa);
        self.envelope_reducao
            .definir_tempos(self.config.ataque, self.config.release, taxa);
        self.compensacao_linear.preparar(taxa);
        self.resetar();
    }

    pub fn configurar(&mut self, config: ConfigCompressorEstereo) {
        let tempos_mudaram = (config.ataque.valor() - self.config.ataque.valor()).abs() > 1.0e-3
            || (config.release.valor() - self.config.release.valor()).abs() > 1.0e-3;
        self.config = config;
        if tempos_mudaram {
            self.envelope_reducao
                .definir_tempos(config.ataque, config.release, self.taxa);
        }
        self.compensacao_linear
            .definir_alvo(config.compensacao.to_linear().valor());
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let limiar = self.config.limiar.valor();
        let razao = self.config.razao;
        let mut maior_atenuacao_db = 0.0_f32;
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let pico_par = amostra_e.abs().max(amostra_d.abs());
            let nivel = self.detector.processar(pico_par).max(PISO_NIVEL_LINEAR);
            let nivel_db = (FATOR_DB * nivel.log10()).clamp(-120.0, 40.0);
            let atenuacao_alvo = -reducao(nivel_db, limiar, razao, JOELHO_FIXO_DB);
            let atenuacao_db = self.envelope_reducao.processar(atenuacao_alvo);
            maior_atenuacao_db = maior_atenuacao_db.max(atenuacao_db);
            let ganho_comp = self.compensacao_linear.proximo();
            let ganho_red = BASE_DB.powf(-atenuacao_db / FATOR_DB);
            let ganho = ganho_red * ganho_comp;
            *amostra_e *= ganho;
            *amostra_d *= ganho;
        }
        self.reducao_bloco_db = -maior_atenuacao_db;
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        self.detector.definir_valor(0.0);
        self.envelope_reducao.definir_valor(0.0);
        self.compensacao_linear.encaixar();
        self.reducao_bloco_db = 0.0;
    }

    #[must_use]
    pub fn reducao_db(&self) -> Decibeis {
        Decibeis::try_from(self.reducao_bloco_db).unwrap_or(Decibeis::ZERO)
    }

    #[must_use]
    pub fn ganho_compensacao_atual(&self) -> GanhoLinear {
        GanhoLinear::try_from(self.compensacao_linear.atual()).unwrap_or(GanhoLinear::UNITARIO)
    }
}
