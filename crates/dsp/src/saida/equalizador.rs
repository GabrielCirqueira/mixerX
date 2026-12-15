use std::array;
use std::f32::consts::FRAC_1_SQRT_2;

use crate::eq::banda::{ConfigBanda, EstadoBanda, FatorQ, TipoBanda};
use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::sinal::sanear;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Amostras, Decibeis, Hertz, Milissegundos, TaxaAmostragem};

pub const QUANTIDADE_BANDAS_SAIDA: usize = 10;
pub const FREQUENCIAS_BANDAS_SAIDA_HZ: [f32; QUANTIDADE_BANDAS_SAIDA] = [
    31.0, 63.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];

const SUBBLOCO_COEFICIENTES: usize = 32;
const Q_PADRAO_GRAFICO: f32 = 1.1;
const GANHO_MAXIMO_BANDA_DB: f32 = 18.0;

#[must_use]
pub fn bandas_saida_padrao() -> [ConfigBanda; QUANTIDADE_BANDAS_SAIDA] {
    let q = FatorQ::try_from(Q_PADRAO_GRAFICO).unwrap_or(FatorQ::BUTTERWORTH);
    FREQUENCIAS_BANDAS_SAIDA_HZ.map(|hz| ConfigBanda {
        estado: EstadoBanda::Ativa,
        tipo: TipoBanda::Sino,
        frequencia: Hertz::try_from(hz).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR),
        ganho: Decibeis::ZERO,
        q,
    })
}

#[derive(Debug)]
struct BandaEstereo {
    estado: EstadoBanda,
    tipo: TipoBanda,
    frequencia_hz: ParametroSuavizado,
    ganho_db: ParametroSuavizado,
    q: ParametroSuavizado,
    presenca: ParametroSuavizado,
    filtros: [Biquad; 2],
    ultimo: (TipoBanda, f32, f32, f32),
}

impl BandaEstereo {
    fn new(config: ConfigBanda) -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        let ativa = match config.estado {
            EstadoBanda::Ativa => 1.0,
            EstadoBanda::Inativa => 0.0,
        };
        Self {
            estado: config.estado,
            tipo: config.tipo,
            frequencia_hz: ParametroSuavizado::new(
                config.frequencia.valor(),
                tempo,
                Rampa::Exponencial,
            ),
            ganho_db: ParametroSuavizado::new(config.ganho.valor(), tempo, Rampa::Linear),
            q: ParametroSuavizado::new(config.q.valor(), tempo, Rampa::Exponencial),
            presenca: ParametroSuavizado::new(ativa, tempo, Rampa::Linear),
            filtros: [Biquad::default(), Biquad::default()],
            ultimo: (config.tipo, 0.0, 0.0, 0.0),
        }
    }

    fn preparar(&mut self, taxa: TaxaAmostragem) {
        self.frequencia_hz.preparar(taxa);
        self.ganho_db.preparar(taxa);
        self.q.preparar(taxa);
        self.presenca.preparar(taxa);
        self.filtros[0].resetar();
        self.filtros[1].resetar();
        self.ultimo = (self.tipo, 0.0, 0.0, 0.0);
        self.atualizar(taxa);
    }

    fn configurar(&mut self, config: ConfigBanda) {
        self.estado = config.estado;
        self.tipo = config.tipo;
        self.frequencia_hz.definir_alvo(config.frequencia.valor());
        self.ganho_db.definir_alvo(
            config
                .ganho
                .valor()
                .clamp(-GANHO_MAXIMO_BANDA_DB, GANHO_MAXIMO_BANDA_DB),
        );
        self.q.definir_alvo(config.q.valor());
        let presenca = match config.estado {
            EstadoBanda::Ativa => 1.0,
            EstadoBanda::Inativa => 0.0,
        };
        self.presenca.definir_alvo(presenca);
    }

    fn atualizar(&mut self, taxa: TaxaAmostragem) {
        let chave = (
            self.tipo,
            self.frequencia_hz.atual(),
            self.ganho_db.atual(),
            self.q.atual(),
        );
        if chave.0 == self.ultimo.0
            && (chave.1 - self.ultimo.1).abs() < 1.0e-3
            && (chave.2 - self.ultimo.2).abs() < 1.0e-3
            && (chave.3 - self.ultimo.3).abs() < 1.0e-3
        {
            return;
        }
        self.ultimo = chave;
        let coef = coeficientes_banda(chave.0, chave.1, chave.2, chave.3, taxa);
        self.filtros[0].definir(coef);
        self.filtros[1].definir(coef);
    }

    fn processar_subbloco(
        &mut self,
        esquerda: &mut [f32],
        direita: &mut [f32],
        taxa: TaxaAmostragem,
    ) {
        let tamanho = esquerda.len().min(direita.len());
        self.frequencia_hz.avancar(tamanho);
        self.ganho_db.avancar(tamanho);
        self.q.avancar(tamanho);
        self.atualizar(taxa);
        for (amostra_e, amostra_d) in esquerda.iter_mut().zip(direita.iter_mut()) {
            let p = self.presenca.proximo();
            let saida_e = self.filtros[0].processar_amostra(*amostra_e);
            let saida_d = self.filtros[1].processar_amostra(*amostra_d);
            *amostra_e += (saida_e - *amostra_e) * p;
            *amostra_d += (saida_d - *amostra_d) * p;
        }
    }

    fn higienizar(&mut self) {
        self.filtros[0].higienizar();
        self.filtros[1].higienizar();
    }

    fn resetar(&mut self, taxa: TaxaAmostragem) {
        self.frequencia_hz.encaixar();
        self.ganho_db.encaixar();
        self.q.encaixar();
        self.presenca.encaixar();
        self.filtros[0].resetar();
        self.filtros[1].resetar();
        self.ultimo = (self.tipo, 0.0, 0.0, 0.0);
        self.atualizar(taxa);
    }
}

#[derive(Debug)]
pub struct EqualizadorSaida {
    taxa: TaxaAmostragem,
    bandas: [BandaEstereo; QUANTIDADE_BANDAS_SAIDA],
}

impl Default for EqualizadorSaida {
    fn default() -> Self {
        Self::new(bandas_saida_padrao())
    }
}

impl EqualizadorSaida {
    #[must_use]
    pub fn new(configs: [ConfigBanda; QUANTIDADE_BANDAS_SAIDA]) -> Self {
        Self {
            taxa: TaxaAmostragem::HZ_48000,
            bandas: array::from_fn(|indice| BandaEstereo::new(configs[indice])),
        }
    }

    pub fn preparar(&mut self, taxa: TaxaAmostragem, _bloco_maximo: Amostras) {
        self.taxa = taxa;
        for banda in &mut self.bandas {
            banda.preparar(taxa);
        }
    }

    pub fn definir_banda(&mut self, indice: usize, config: ConfigBanda) {
        if let Some(banda) = self.bandas.get_mut(indice) {
            banda.configurar(config);
        }
    }

    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let quadros = esquerda.len().min(direita.len());
        let mut inicio = 0;
        while inicio < quadros {
            let fim = (inicio + SUBBLOCO_COEFICIENTES).min(quadros);
            if let (Some(fatia_e), Some(fatia_d)) =
                (esquerda.get_mut(inicio..fim), direita.get_mut(inicio..fim))
            {
                for banda in &mut self.bandas {
                    banda.processar_subbloco(fatia_e, fatia_d, self.taxa);
                }
            }
            inicio = fim;
        }
        for banda in &mut self.bandas {
            banda.higienizar();
        }
        sanear(esquerda);
        sanear(direita);
    }

    pub fn resetar(&mut self) {
        for banda in &mut self.bandas {
            banda.resetar(self.taxa);
        }
    }
}

fn coeficientes_banda(
    tipo: TipoBanda,
    frequencia_hz: f32,
    ganho_db: f32,
    q: f32,
    taxa: TaxaAmostragem,
) -> Coeficientes {
    match tipo {
        TipoBanda::PrateleiraGraves => {
            Coeficientes::prateleira_graves(frequencia_hz, q, ganho_db, taxa)
        }
        TipoBanda::Sino => Coeficientes::sino(frequencia_hz, q, ganho_db, taxa),
        TipoBanda::PrateleiraAgudos => {
            Coeficientes::prateleira_agudos(frequencia_hz, q, ganho_db, taxa)
        }
        TipoBanda::PassaAlta => Coeficientes::passa_alta(frequencia_hz, q, taxa),
        TipoBanda::PassaBaixa => Coeficientes::passa_baixa(frequencia_hz, q, taxa),
        TipoBanda::Notch => Coeficientes::notch(frequencia_hz, q, taxa),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CurvaTomSaida {
    pub graves_ativo: bool,
    pub graves_ganho_db: f32,
    pub graves_frequencia_hz: f32,
    pub agudos_ativo: bool,
    pub agudos_ganho_db: f32,
    pub agudos_frequencia_hz: f32,
}

#[must_use]
pub fn resposta_saida_em_frequencia(
    bandas: &[ConfigBanda; QUANTIDADE_BANDAS_SAIDA],
    eq_ativo: bool,
    tom: CurvaTomSaida,
    frequencias: &[Hertz],
    taxa: TaxaAmostragem,
) -> Vec<Decibeis> {
    let mut filtros = Vec::with_capacity(QUANTIDADE_BANDAS_SAIDA + 2);
    if eq_ativo {
        for banda in bandas {
            if banda.estado == EstadoBanda::Ativa {
                filtros.push(coeficientes_banda(
                    banda.tipo,
                    banda.frequencia.valor(),
                    banda.ganho.valor(),
                    banda.q.valor(),
                    taxa,
                ));
            }
        }
    }
    if tom.graves_ativo && tom.graves_ganho_db.abs() >= 1.0e-3 {
        filtros.push(Coeficientes::prateleira_graves(
            tom.graves_frequencia_hz,
            FRAC_1_SQRT_2,
            tom.graves_ganho_db,
            taxa,
        ));
    }
    if tom.agudos_ativo && tom.agudos_ganho_db.abs() >= 1.0e-3 {
        filtros.push(Coeficientes::prateleira_agudos(
            tom.agudos_frequencia_hz,
            FRAC_1_SQRT_2,
            tom.agudos_ganho_db,
            taxa,
        ));
    }
    frequencias
        .iter()
        .map(|f| {
            let soma: f32 = filtros
                .iter()
                .map(|coef| coef.resposta_db(f.valor(), taxa))
                .sum();
            Decibeis::try_from(soma.clamp(Decibeis::MINIMO.valor(), Decibeis::MAXIMO.valor()))
                .unwrap_or(Decibeis::ZERO)
        })
        .collect()
}
