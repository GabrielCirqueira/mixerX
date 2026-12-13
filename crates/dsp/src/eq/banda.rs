//! Uma banda do equalizador: tipo, frequência, ganho e Q, todos suavizados.

use std::f32::consts::FRAC_1_SQRT_2;

use crate::erro::ErroDsp;
use crate::filtros::biquad::{Biquad, Coeficientes};
use crate::filtros::SUBBLOCO_COEFICIENTES;
use crate::suavizacao::{ParametroSuavizado, Rampa, TEMPO_SUAVIZACAO_PADRAO_MS};
use crate::unidades::{Decibeis, Hertz, Milissegundos, TaxaAmostragem};

/// Menor frequência de uma banda, em Hz.
pub const FREQUENCIA_MINIMA_HZ: f32 = 20.0;
/// Maior frequência de uma banda, em Hz.
pub const FREQUENCIA_MAXIMA_HZ: f32 = 20_000.0;
/// Faixa do ganho de uma banda, em dB.
pub const GANHO_FAIXA_DB: (f32, f32) = (-18.0, 18.0);
/// Menor Q.
pub const Q_MINIMO: f32 = 0.1;
/// Maior Q.
pub const Q_MAXIMO: f32 = 10.0;

/// Forma do filtro de uma banda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoBanda {
    /// Prateleira de graves: sobe ou desce tudo abaixo da frequência.
    PrateleiraGraves,
    /// Sino (*peaking*): sobe ou desce em torno da frequência.
    Sino,
    /// Prateleira de agudos: sobe ou desce tudo acima da frequência.
    PrateleiraAgudos,
    /// Passa-alta de 12 dB/oitava (ignora o ganho).
    PassaAlta,
    /// Passa-baixa de 12 dB/oitava (ignora o ganho).
    PassaBaixa,
    /// Rejeita uma faixa estreita (ignora o ganho).
    Notch,
}

/// Se a banda participa do som.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoBanda {
    /// A banda filtra.
    Ativa,
    /// A banda é neutra.
    Inativa,
}

/// Fator de qualidade (largura) de uma banda, de 0,1 (larga) a 10 (estreita).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct FatorQ(f32);

impl FatorQ {
    /// Butterworth (`1/√2`): o Q "neutro" de prateleiras e passa-altas.
    pub const BUTTERWORTH: Self = Self(FRAC_1_SQRT_2);

    /// Valor do Q.
    #[must_use]
    pub fn valor(self) -> f32 {
        self.0
    }

    /// Satura na faixa 0,1–10 (não finito vira Butterworth).
    #[must_use]
    pub fn saturado(valor: f32) -> Self {
        if valor.is_finite() {
            Self(valor.clamp(Q_MINIMO, Q_MAXIMO))
        } else {
            Self::BUTTERWORTH
        }
    }
}

impl TryFrom<f32> for FatorQ {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if valor.is_finite() && (Q_MINIMO..=Q_MAXIMO).contains(&valor) {
            Ok(Self(valor))
        } else {
            Err(ErroDsp::FatorQForaDaFaixa { valor })
        }
    }
}

/// Configuração de uma banda (valores fora da faixa saturam).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigBanda {
    /// Ativa ou neutra.
    pub estado: EstadoBanda,
    /// Forma do filtro.
    pub tipo: TipoBanda,
    /// Frequência central ou de corte (20 Hz a 20 kHz).
    pub frequencia: Hertz,
    /// Ganho (−18 a +18 dB; só sino e prateleiras).
    pub ganho: Decibeis,
    /// Largura.
    pub q: FatorQ,
}

impl ConfigBanda {
    /// Coeficientes desta configuração na taxa dada (a banda inativa é neutra).
    #[must_use]
    pub fn coeficientes(&self, taxa: TaxaAmostragem) -> Coeficientes {
        match self.estado {
            EstadoBanda::Ativa => calcular(
                self.tipo,
                limitar_frequencia(self.frequencia.valor(), taxa),
                self.q.valor(),
                limitar_ganho(self.ganho.valor()),
                taxa,
            ),
            EstadoBanda::Inativa => Coeficientes::NEUTRO,
        }
    }
}

/// Banda em funcionamento: o filtro e os parâmetros em rampa.
#[derive(Debug, Clone)]
pub struct Banda {
    configuracao: ConfigBanda,
    /// Tipo em uso; difere de `configuracao.tipo` enquanto a banda sai para trocar de forma.
    tipo_atual: TipoBanda,
    frequencia: ParametroSuavizado,
    ganho: ParametroSuavizado,
    q: ParametroSuavizado,
    /// Quanto da saída filtrada entra no som (0 = neutra, 1 = ativa).
    presenca: ParametroSuavizado,
    filtro: Biquad,
    taxa: TaxaAmostragem,
}

impl Banda {
    /// Cria a banda já no estado da configuração.
    #[must_use]
    pub fn new(configuracao: ConfigBanda) -> Self {
        let tempo =
            Milissegundos::try_from(TEMPO_SUAVIZACAO_PADRAO_MS).unwrap_or(Milissegundos::ZERO);
        let taxa = TaxaAmostragem::HZ_48000;
        let mut banda = Self {
            configuracao,
            tipo_atual: configuracao.tipo,
            frequencia: ParametroSuavizado::new(
                limitar_frequencia(configuracao.frequencia.valor(), taxa),
                tempo,
                Rampa::Exponencial,
            ),
            ganho: ParametroSuavizado::new(
                limitar_ganho(configuracao.ganho.valor()),
                tempo,
                Rampa::Linear,
            ),
            q: ParametroSuavizado::new(configuracao.q.valor(), tempo, Rampa::Exponencial),
            presenca: ParametroSuavizado::new(presenca(configuracao.estado), tempo, Rampa::Linear),
            filtro: Biquad::default(),
            taxa,
        };
        banda.atualizar_coeficientes();
        banda
    }

    /// Configuração pedida.
    #[must_use]
    pub fn configuracao(&self) -> ConfigBanda {
        self.configuracao
    }

    /// Muda a banda em rampa. Trocar o tipo faz a banda sair (20 ms), trocar e voltar.
    pub fn definir(&mut self, configuracao: ConfigBanda) {
        self.configuracao = configuracao;
        self.frequencia.definir_alvo(limitar_frequencia(
            configuracao.frequencia.valor(),
            self.taxa,
        ));
        self.ganho
            .definir_alvo(limitar_ganho(configuracao.ganho.valor()));
        self.q.definir_alvo(configuracao.q.valor());
        let alvo = self.presenca_alvo();
        if alvo > 0.0 && self.presenca.atual() <= 0.0 && !self.presenca.esta_suavizando() {
            // A banda estava parada (sem processar): o estado do filtro é velho.
            self.filtro.resetar();
        }
        self.presenca.definir_alvo(alvo);
    }

    /// Prepara para a taxa (fora da thread de áudio).
    pub fn preparar(&mut self, taxa: TaxaAmostragem) {
        self.taxa = taxa;
        for parametro in [
            &mut self.frequencia,
            &mut self.ganho,
            &mut self.q,
            &mut self.presenca,
        ] {
            parametro.preparar(taxa);
        }
        self.resetar();
    }

    /// Vai direto aos valores pedidos e zera o filtro.
    pub fn resetar(&mut self) {
        self.tipo_atual = self.configuracao.tipo;
        self.frequencia.definir_alvo(limitar_frequencia(
            self.configuracao.frequencia.valor(),
            self.taxa,
        ));
        self.presenca.definir_alvo(self.presenca_alvo());
        for parametro in [
            &mut self.frequencia,
            &mut self.ganho,
            &mut self.q,
            &mut self.presenca,
        ] {
            parametro.encaixar();
        }
        self.atualizar_coeficientes();
        self.filtro.resetar();
    }

    /// Filtra o bloco no lugar.
    pub fn processar(&mut self, bloco: &mut [f32]) {
        self.trocar_tipo_se_saiu();
        let em_rampa = self.frequencia.esta_suavizando()
            || self.ganho.esta_suavizando()
            || self.q.esta_suavizando();
        if !em_rampa && !self.presenca.esta_suavizando() {
            if self.presenca.atual() > 0.0 {
                self.filtro.processar(bloco);
            }
            return;
        }
        for trecho in bloco.chunks_mut(SUBBLOCO_COEFICIENTES) {
            if em_rampa {
                self.frequencia.avancar(trecho.len());
                self.ganho.avancar(trecho.len());
                self.q.avancar(trecho.len());
                self.atualizar_coeficientes();
            }
            for amostra in trecho.iter_mut() {
                let filtrada = self.filtro.processar_amostra(*amostra);
                *amostra += (filtrada - *amostra) * self.presenca.proximo();
            }
        }
    }

    /// Limpa denormais (uma vez por bloco).
    pub fn higienizar(&mut self) {
        self.filtro.higienizar();
    }

    fn presenca_alvo(&self) -> f32 {
        if self.configuracao.tipo == self.tipo_atual {
            presenca(self.configuracao.estado)
        } else {
            0.0
        }
    }

    /// Quando a banda terminou de sair para trocar de forma, troca e volta.
    fn trocar_tipo_se_saiu(&mut self) {
        if self.configuracao.tipo == self.tipo_atual
            || self.presenca.esta_suavizando()
            || self.presenca.atual() > 0.0
        {
            return;
        }
        self.tipo_atual = self.configuracao.tipo;
        self.filtro.resetar();
        self.atualizar_coeficientes();
        self.presenca.definir_alvo(self.presenca_alvo());
    }

    fn atualizar_coeficientes(&mut self) {
        self.filtro.definir(calcular(
            self.tipo_atual,
            self.frequencia.atual(),
            self.q.atual(),
            self.ganho.atual(),
            self.taxa,
        ));
    }
}

/// Coeficientes de uma forma com valores já saturados.
fn calcular(
    tipo: TipoBanda,
    frequencia: f32,
    q: f32,
    ganho: f32,
    taxa: TaxaAmostragem,
) -> Coeficientes {
    match tipo {
        TipoBanda::PrateleiraGraves => Coeficientes::prateleira_graves(frequencia, q, ganho, taxa),
        TipoBanda::Sino => Coeficientes::sino(frequencia, q, ganho, taxa),
        TipoBanda::PrateleiraAgudos => Coeficientes::prateleira_agudos(frequencia, q, ganho, taxa),
        TipoBanda::PassaAlta => Coeficientes::passa_alta(frequencia, q, taxa),
        TipoBanda::PassaBaixa => Coeficientes::passa_baixa(frequencia, q, taxa),
        TipoBanda::Notch => Coeficientes::notch(frequencia, q, taxa),
    }
}

fn presenca(estado: EstadoBanda) -> f32 {
    match estado {
        EstadoBanda::Ativa => 1.0,
        EstadoBanda::Inativa => 0.0,
    }
}

/// Satura a frequência em 20 Hz – 20 kHz e abaixo de 95 % de Nyquist.
fn limitar_frequencia(frequencia: f32, taxa: TaxaAmostragem) -> f32 {
    frequencia.clamp(
        FREQUENCIA_MINIMA_HZ,
        FREQUENCIA_MAXIMA_HZ.min(taxa.nyquist() * 0.95),
    )
}

fn limitar_ganho(ganho: f32) -> f32 {
    ganho.clamp(GANHO_FAIXA_DB.0, GANHO_FAIXA_DB.1)
}
