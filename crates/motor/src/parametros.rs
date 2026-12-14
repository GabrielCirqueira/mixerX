//! Parâmetros contínuos compartilhados entre a thread de controle e a de áudio, sem lock.
//!
//! Cada parâmetro é um `AtomicF32` tipado pela unidade: o controle só grava tipos
//! validados (`Decibeis`, `Hertz`, `Milissegundos`, `GanhoLinear`) e o áudio lê uma vez
//! por bloco e entrega o valor a um [`dsp::ParametroSuavizado`].
//!
//! Leitura e escrita usam `Ordering::Relaxed`: cada parâmetro é independente, nenhum
//! deles publica outros dados, e o áudio só precisa ver o valor novo "logo", não numa
//! ordem específica em relação a outros parâmetros.

use std::fmt::Debug;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use crate::monitor::ParametrosMonitor;
use crate::voz::ParametrosVoz;

use atomic_float::AtomicF32;
use dsp::dinamica::limiter::{RELEASE_PADRAO_MS, TETO_PADRAO_DB};
use dsp::filtros::passa_alta::FREQUENCIA_PADRAO_HZ;
use dsp::{
    bandas_padrao, Compensacao, ConfigBanda, ConfiguracaoCompressor, ConfiguracaoDeEsser,
    ConfiguracaoGate, Decibeis, EstadoBanda, FatorQ, ForcaSupressao, GanhoLinear, Harmonicos,
    Hertz, Inclinacao, Milissegundos, ModoDeteccao, PosFiltro, Razao, RedeEletrica, TipoBanda,
    QUANTIDADE_BANDAS,
};

/// Unidade que pode morar num `AtomicF32`.
pub trait ValorAtomico: Copy + Debug {
    /// Representação numérica gravada no atômico.
    fn para_f32(self) -> f32;
    /// Reconstrói a unidade; `None` se o número não for válido para ela.
    fn de_f32(valor: f32) -> Option<Self>;
}

impl ValorAtomico for Decibeis {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for GanhoLinear {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for Hertz {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for Milissegundos {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for Razao {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

/// Escolha discreta (enum) que pode morar num `AtomicU8`.
pub trait ValorDiscreto: Copy + Debug {
    /// Código gravado no atômico.
    fn para_u8(self) -> u8;
    /// Reconstrói a escolha; `None` para um código desconhecido.
    fn de_u8(codigo: u8) -> Option<Self>;
}

impl ValorAtomico for ForcaSupressao {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorAtomico for FatorQ {
    fn para_f32(self) -> f32 {
        self.valor()
    }
    fn de_f32(valor: f32) -> Option<Self> {
        Self::try_from(valor).ok()
    }
}

impl ValorDiscreto for EstadoBanda {
    fn para_u8(self) -> u8 {
        match self {
            Self::Inativa => 0,
            Self::Ativa => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Inativa),
            1 => Some(Self::Ativa),
            _ => None,
        }
    }
}

impl ValorDiscreto for TipoBanda {
    fn para_u8(self) -> u8 {
        match self {
            Self::PrateleiraGraves => 0,
            Self::Sino => 1,
            Self::PrateleiraAgudos => 2,
            Self::PassaAlta => 3,
            Self::PassaBaixa => 4,
            Self::Notch => 5,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::PrateleiraGraves),
            1 => Some(Self::Sino),
            2 => Some(Self::PrateleiraAgudos),
            3 => Some(Self::PassaAlta),
            4 => Some(Self::PassaBaixa),
            5 => Some(Self::Notch),
            _ => None,
        }
    }
}

impl ValorDiscreto for Compensacao {
    fn para_u8(self) -> u8 {
        match self {
            Self::Manual => 0,
            Self::Automatica => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Manual),
            1 => Some(Self::Automatica),
            _ => None,
        }
    }
}

impl ValorDiscreto for ModoDeteccao {
    fn para_u8(self) -> u8 {
        match self {
            Self::Pico => 0,
            Self::Rms => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Pico),
            1 => Some(Self::Rms),
            _ => None,
        }
    }
}

impl ValorDiscreto for PosFiltro {
    fn para_u8(self) -> u8 {
        match self {
            Self::Desligado => 0,
            Self::Ligado => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Desligado),
            1 => Some(Self::Ligado),
            _ => None,
        }
    }
}

impl ValorDiscreto for Inclinacao {
    fn para_u8(self) -> u8 {
        match self {
            Self::Db12 => 12,
            Self::Db24 => 24,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            12 => Some(Self::Db12),
            24 => Some(Self::Db24),
            _ => None,
        }
    }
}

impl ValorDiscreto for RedeEletrica {
    fn para_u8(self) -> u8 {
        match self {
            Self::Hz50 => 50,
            Self::Hz60 => 60,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            50 => Some(Self::Hz50),
            60 => Some(Self::Hz60),
            _ => None,
        }
    }
}

impl ValorDiscreto for Harmonicos {
    fn para_u8(self) -> u8 {
        match self {
            Self::Desligados => 0,
            Self::Atenuados => 1,
        }
    }
    fn de_u8(codigo: u8) -> Option<Self> {
        match codigo {
            0 => Some(Self::Desligados),
            1 => Some(Self::Atenuados),
            _ => None,
        }
    }
}

/// Uma escolha discreta compartilhada sem lock (`Ordering::Relaxed`, como os contínuos).
#[derive(Debug)]
pub struct ParametroDiscreto<T> {
    codigo: AtomicU8,
    padrao: T,
}

impl<T: ValorDiscreto> ParametroDiscreto<T> {
    /// Cria a escolha com o valor padrão.
    #[must_use]
    pub fn new(padrao: T) -> Self {
        Self {
            codigo: AtomicU8::new(padrao.para_u8()),
            padrao,
        }
    }

    /// Grava uma nova escolha.
    pub fn definir(&self, valor: T) {
        self.codigo.store(valor.para_u8(), Ordering::Relaxed);
    }

    /// Lê a escolha atual.
    #[must_use]
    pub fn ler(&self) -> T {
        T::de_u8(self.codigo.load(Ordering::Relaxed)).unwrap_or(self.padrao)
    }

    /// Valor padrão.
    #[must_use]
    pub fn padrao(&self) -> T {
        self.padrao
    }

    /// Volta ao valor padrão.
    pub fn restaurar_padrao(&self) {
        self.definir(self.padrao);
    }
}

/// Um parâmetro contínuo tipado pela unidade.
#[derive(Debug)]
pub struct ParametroAtomico<T> {
    valor: AtomicF32,
    padrao: T,
    _unidade: PhantomData<T>,
}

impl<T: ValorAtomico> ParametroAtomico<T> {
    /// Cria o parâmetro com o valor padrão.
    #[must_use]
    pub fn new(padrao: T) -> Self {
        Self {
            valor: AtomicF32::new(padrao.para_f32()),
            padrao,
            _unidade: PhantomData,
        }
    }

    /// Grava um novo valor (thread de controle).
    pub fn definir(&self, valor: T) {
        self.valor.store(valor.para_f32(), Ordering::Relaxed);
    }

    /// Lê o valor atual (qualquer thread; não aloca).
    #[must_use]
    pub fn ler(&self) -> T {
        T::de_f32(self.valor.load(Ordering::Relaxed)).unwrap_or(self.padrao)
    }

    /// Valor padrão (para o duplo clique na interface).
    #[must_use]
    pub fn padrao(&self) -> T {
        self.padrao
    }

    /// Volta ao valor padrão.
    pub fn restaurar_padrao(&self) {
        self.definir(self.padrao);
    }
}

/// Teto e release do limiter.
#[derive(Debug)]
pub struct ParametrosLimiter {
    teto: ParametroAtomico<Decibeis>,
    release: ParametroAtomico<Milissegundos>,
}

impl Default for ParametrosLimiter {
    fn default() -> Self {
        Self {
            teto: ParametroAtomico::new(
                Decibeis::try_from(TETO_PADRAO_DB).unwrap_or(Decibeis::ZERO),
            ),
            release: ParametroAtomico::new(
                Milissegundos::try_from(RELEASE_PADRAO_MS).unwrap_or(Milissegundos::ZERO),
            ),
        }
    }
}

impl ParametrosLimiter {
    /// Nível máximo de saída.
    #[must_use]
    pub fn teto(&self) -> &ParametroAtomico<Decibeis> {
        &self.teto
    }

    /// Tempo de recuperação depois de um pico.
    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }
}

/// Limiar, atenuação e tempos do noise gate.
#[derive(Debug)]
pub struct ParametrosGate {
    limiar: ParametroAtomico<Decibeis>,
    atenuacao: ParametroAtomico<Decibeis>,
    ataque: ParametroAtomico<Milissegundos>,
    hold: ParametroAtomico<Milissegundos>,
    release: ParametroAtomico<Milissegundos>,
    lookahead: ParametroAtomico<Milissegundos>,
}

impl Default for ParametrosGate {
    fn default() -> Self {
        let padrao = ConfiguracaoGate::default();
        Self {
            limiar: ParametroAtomico::new(padrao.limiar),
            atenuacao: ParametroAtomico::new(padrao.atenuacao),
            ataque: ParametroAtomico::new(padrao.ataque),
            hold: ParametroAtomico::new(padrao.hold),
            release: ParametroAtomico::new(padrao.release),
            lookahead: ParametroAtomico::new(padrao.lookahead),
        }
    }
}

impl ParametrosGate {
    /// Nível de abertura (dBFS).
    #[must_use]
    pub fn limiar(&self) -> &ParametroAtomico<Decibeis> {
        &self.limiar
    }

    /// Ganho com o gate fechado (−90 = silêncio).
    #[must_use]
    pub fn atenuacao(&self) -> &ParametroAtomico<Decibeis> {
        &self.atenuacao
    }

    /// Tempo para abrir.
    #[must_use]
    pub fn ataque(&self) -> &ParametroAtomico<Milissegundos> {
        &self.ataque
    }

    /// Tempo aberto depois que a voz cai.
    #[must_use]
    pub fn hold(&self) -> &ParametroAtomico<Milissegundos> {
        &self.hold
    }

    /// Tempo para fechar.
    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }

    /// Antecipação (vale na próxima cadeia montada, pois muda a latência).
    #[must_use]
    pub fn lookahead(&self) -> &ParametroAtomico<Milissegundos> {
        &self.lookahead
    }

    /// Retrato de todos os valores (lido pelo áudio uma vez por bloco).
    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoGate {
        ConfiguracaoGate {
            limiar: self.limiar.ler(),
            atenuacao: self.atenuacao.ler(),
            ataque: self.ataque.ler(),
            hold: self.hold.ler(),
            release: self.release.ler(),
            lookahead: self.lookahead.ler(),
        }
    }
}

/// Uma banda do equalizador.
#[derive(Debug)]
pub struct ParametrosBanda {
    estado: ParametroDiscreto<EstadoBanda>,
    tipo: ParametroDiscreto<TipoBanda>,
    frequencia: ParametroAtomico<Hertz>,
    ganho: ParametroAtomico<Decibeis>,
    q: ParametroAtomico<FatorQ>,
}

impl ParametrosBanda {
    fn new(padrao: ConfigBanda) -> Self {
        Self {
            estado: ParametroDiscreto::new(padrao.estado),
            tipo: ParametroDiscreto::new(padrao.tipo),
            frequencia: ParametroAtomico::new(padrao.frequencia),
            ganho: ParametroAtomico::new(padrao.ganho),
            q: ParametroAtomico::new(padrao.q),
        }
    }

    /// Grava a banda inteira.
    pub fn definir(&self, configuracao: ConfigBanda) {
        self.estado.definir(configuracao.estado);
        self.tipo.definir(configuracao.tipo);
        self.frequencia.definir(configuracao.frequencia);
        self.ganho.definir(configuracao.ganho);
        self.q.definir(configuracao.q);
    }

    /// Lê a banda inteira (uma vez por bloco).
    #[must_use]
    pub fn configuracao(&self) -> ConfigBanda {
        ConfigBanda {
            estado: self.estado.ler(),
            tipo: self.tipo.ler(),
            frequencia: self.frequencia.ler(),
            ganho: self.ganho.ler(),
            q: self.q.ler(),
        }
    }

    /// Volta a banda ao padrão.
    pub fn restaurar_padrao(&self) {
        self.estado.restaurar_padrao();
        self.tipo.restaurar_padrao();
        self.frequencia.restaurar_padrao();
        self.ganho.restaurar_padrao();
        self.q.restaurar_padrao();
    }
}

/// As 6 bandas do equalizador.
#[derive(Debug)]
pub struct ParametrosEq {
    bandas: [ParametrosBanda; QUANTIDADE_BANDAS],
}

impl Default for ParametrosEq {
    fn default() -> Self {
        Self {
            bandas: bandas_padrao().map(ParametrosBanda::new),
        }
    }
}

impl ParametrosEq {
    /// Uma banda (`None` fora de `0..6`).
    #[must_use]
    pub fn banda(&self, indice: usize) -> Option<&ParametrosBanda> {
        self.bandas.get(indice)
    }

    /// Retrato das 6 bandas.
    #[must_use]
    pub fn configuracao(&self) -> [ConfigBanda; QUANTIDADE_BANDAS] {
        let mut bandas = bandas_padrao();
        for (destino, banda) in bandas.iter_mut().zip(&self.bandas) {
            *destino = banda.configuracao();
        }
        bandas
    }
}

/// Frequência, limiar e redução máxima do de-esser.
#[derive(Debug)]
pub struct ParametrosDeEsser {
    frequencia: ParametroAtomico<Hertz>,
    limiar: ParametroAtomico<Decibeis>,
    reducao_maxima: ParametroAtomico<Decibeis>,
}

impl Default for ParametrosDeEsser {
    fn default() -> Self {
        let padrao = ConfiguracaoDeEsser::default();
        Self {
            frequencia: ParametroAtomico::new(padrao.frequencia),
            limiar: ParametroAtomico::new(padrao.limiar),
            reducao_maxima: ParametroAtomico::new(padrao.reducao_maxima),
        }
    }
}

impl ParametrosDeEsser {
    /// Grava a configuração inteira.
    pub fn definir(&self, configuracao: ConfiguracaoDeEsser) {
        self.frequencia.definir(configuracao.frequencia);
        self.limiar.definir(configuracao.limiar);
        self.reducao_maxima.definir(configuracao.reducao_maxima);
    }

    /// Retrato dos valores (lido pelo áudio uma vez por bloco).
    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoDeEsser {
        ConfiguracaoDeEsser {
            frequencia: self.frequencia.ler(),
            limiar: self.limiar.ler(),
            reducao_maxima: self.reducao_maxima.ler(),
        }
    }
}

/// Curva, tempos e compensação do compressor.
#[derive(Debug)]
pub struct ParametrosCompressor {
    limiar: ParametroAtomico<Decibeis>,
    razao: ParametroAtomico<Razao>,
    joelho: ParametroAtomico<Decibeis>,
    ataque: ParametroAtomico<Milissegundos>,
    release: ParametroAtomico<Milissegundos>,
    ganho_compensacao: ParametroAtomico<Decibeis>,
    compensacao: ParametroDiscreto<Compensacao>,
    deteccao: ParametroDiscreto<ModoDeteccao>,
}

impl Default for ParametrosCompressor {
    fn default() -> Self {
        let padrao = ConfiguracaoCompressor::default();
        Self {
            limiar: ParametroAtomico::new(padrao.limiar),
            razao: ParametroAtomico::new(padrao.razao),
            joelho: ParametroAtomico::new(padrao.joelho),
            ataque: ParametroAtomico::new(padrao.ataque),
            release: ParametroAtomico::new(padrao.release),
            ganho_compensacao: ParametroAtomico::new(padrao.ganho_compensacao),
            compensacao: ParametroDiscreto::new(padrao.compensacao),
            deteccao: ParametroDiscreto::new(padrao.deteccao),
        }
    }
}

impl ParametrosCompressor {
    /// Nível a partir do qual comprime.
    #[must_use]
    pub fn limiar(&self) -> &ParametroAtomico<Decibeis> {
        &self.limiar
    }

    /// Razão `R:1`.
    #[must_use]
    pub fn razao(&self) -> &ParametroAtomico<Razao> {
        &self.razao
    }

    /// Largura do joelho.
    #[must_use]
    pub fn joelho(&self) -> &ParametroAtomico<Decibeis> {
        &self.joelho
    }

    /// Tempo de ataque.
    #[must_use]
    pub fn ataque(&self) -> &ParametroAtomico<Milissegundos> {
        &self.ataque
    }

    /// Tempo de release.
    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }

    /// Ganho de compensação manual.
    #[must_use]
    pub fn ganho_compensacao(&self) -> &ParametroAtomico<Decibeis> {
        &self.ganho_compensacao
    }

    /// Compensação manual ou automática.
    #[must_use]
    pub fn compensacao(&self) -> &ParametroDiscreto<Compensacao> {
        &self.compensacao
    }

    /// Detecção por pico ou RMS.
    #[must_use]
    pub fn deteccao(&self) -> &ParametroDiscreto<ModoDeteccao> {
        &self.deteccao
    }

    /// Retrato de todos os valores (lido pelo áudio uma vez por bloco).
    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoCompressor {
        ConfiguracaoCompressor {
            limiar: self.limiar.ler(),
            razao: self.razao.ler(),
            joelho: self.joelho.ler(),
            ataque: self.ataque.ler(),
            release: self.release.ler(),
            ganho_compensacao: self.ganho_compensacao.ler(),
            compensacao: self.compensacao.ler(),
            deteccao: self.deteccao.ler(),
        }
    }
}

/// Frequência de corte e inclinação do passa-alta.
#[derive(Debug)]
pub struct ParametrosPassaAlta {
    frequencia: ParametroAtomico<Hertz>,
    inclinacao: ParametroDiscreto<Inclinacao>,
}

impl Default for ParametrosPassaAlta {
    fn default() -> Self {
        Self {
            frequencia: ParametroAtomico::new(
                Hertz::try_from(FREQUENCIA_PADRAO_HZ).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR),
            ),
            inclinacao: ParametroDiscreto::new(Inclinacao::Db12),
        }
    }
}

impl ParametrosPassaAlta {
    /// Frequência de corte (20 a 300 Hz).
    #[must_use]
    pub fn frequencia(&self) -> &ParametroAtomico<Hertz> {
        &self.frequencia
    }

    /// 12 ou 24 dB por oitava.
    #[must_use]
    pub fn inclinacao(&self) -> &ParametroDiscreto<Inclinacao> {
        &self.inclinacao
    }
}

/// Rede elétrica e harmônicos do notch.
#[derive(Debug)]
pub struct ParametrosNotch {
    rede: ParametroDiscreto<RedeEletrica>,
    harmonicos: ParametroDiscreto<Harmonicos>,
}

impl Default for ParametrosNotch {
    fn default() -> Self {
        Self {
            rede: ParametroDiscreto::new(RedeEletrica::Hz60),
            harmonicos: ParametroDiscreto::new(Harmonicos::Atenuados),
        }
    }
}

impl ParametrosNotch {
    /// 50 ou 60 Hz.
    #[must_use]
    pub fn rede(&self) -> &ParametroDiscreto<RedeEletrica> {
        &self.rede
    }

    /// Se 2× e 3× também são atenuados.
    #[must_use]
    pub fn harmonicos(&self) -> &ParametroDiscreto<Harmonicos> {
        &self.harmonicos
    }
}

/// Força e pós-filtro da supressão de ruído (lidos pela thread de inferência a cada quadro).
#[derive(Debug)]
pub struct ParametrosRuido {
    forca: ParametroAtomico<ForcaSupressao>,
    pos_filtro: ParametroDiscreto<PosFiltro>,
}

impl Default for ParametrosRuido {
    fn default() -> Self {
        Self {
            forca: ParametroAtomico::new(ForcaSupressao::PADRAO),
            pos_filtro: ParametroDiscreto::new(PosFiltro::Desligado),
        }
    }
}

impl ParametrosRuido {
    /// Atenuação máxima do ruído (0 a 100 dB).
    #[must_use]
    pub fn forca(&self) -> &ParametroAtomico<ForcaSupressao> {
        &self.forca
    }

    /// Pós-filtro ligado ou desligado.
    #[must_use]
    pub fn pos_filtro(&self) -> &ParametroDiscreto<PosFiltro> {
        &self.pos_filtro
    }
}

/// Todos os parâmetros da cadeia. Cada efeito recebe um `Arc` da sua parte.
#[derive(Debug, Clone)]
pub struct ParametrosAtomicos {
    ganho_entrada: Arc<ParametroAtomico<Decibeis>>,
    ganho_saida: Arc<ParametroAtomico<Decibeis>>,
    passa_alta: Arc<ParametrosPassaAlta>,
    notch: Arc<ParametrosNotch>,
    ruido: Arc<ParametrosRuido>,
    gate: Arc<ParametrosGate>,
    eq: Arc<ParametrosEq>,
    de_esser: Arc<ParametrosDeEsser>,
    compressor: Arc<ParametrosCompressor>,
    limiter: Arc<ParametrosLimiter>,
    monitor: Arc<ParametrosMonitor>,
    voz: Arc<ParametrosVoz>,
}

impl Default for ParametrosAtomicos {
    fn default() -> Self {
        Self {
            ganho_entrada: Arc::new(ParametroAtomico::new(Decibeis::ZERO)),
            ganho_saida: Arc::new(ParametroAtomico::new(Decibeis::ZERO)),
            passa_alta: Arc::new(ParametrosPassaAlta::default()),
            notch: Arc::new(ParametrosNotch::default()),
            ruido: Arc::new(ParametrosRuido::default()),
            gate: Arc::new(ParametrosGate::default()),
            eq: Arc::new(ParametrosEq::default()),
            de_esser: Arc::new(ParametrosDeEsser::default()),
            compressor: Arc::new(ParametrosCompressor::default()),
            limiter: Arc::new(ParametrosLimiter::default()),
            monitor: Arc::new(ParametrosMonitor::default()),
            voz: Arc::new(ParametrosVoz::default()),
        }
    }
}

impl ParametrosAtomicos {
    /// Ganho aplicado antes de toda a cadeia.
    #[must_use]
    pub fn ganho_entrada(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_entrada
    }

    /// Ganho aplicado antes do limiter.
    #[must_use]
    pub fn ganho_saida(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_saida
    }

    /// Corte e inclinação do passa-alta.
    #[must_use]
    pub fn passa_alta(&self) -> &Arc<ParametrosPassaAlta> {
        &self.passa_alta
    }

    /// Rede e harmônicos do notch.
    #[must_use]
    pub fn notch(&self) -> &Arc<ParametrosNotch> {
        &self.notch
    }

    /// Força e pós-filtro da supressão de ruído.
    #[must_use]
    pub fn ruido(&self) -> &Arc<ParametrosRuido> {
        &self.ruido
    }

    /// Limiar, atenuação e tempos do noise gate.
    #[must_use]
    pub fn gate(&self) -> &Arc<ParametrosGate> {
        &self.gate
    }

    /// As 6 bandas do equalizador.
    #[must_use]
    pub fn eq(&self) -> &Arc<ParametrosEq> {
        &self.eq
    }

    /// Frequência, limiar e redução máxima do de-esser.
    #[must_use]
    pub fn de_esser(&self) -> &Arc<ParametrosDeEsser> {
        &self.de_esser
    }

    /// Curva, tempos e compensação do compressor.
    #[must_use]
    pub fn compressor(&self) -> &Arc<ParametrosCompressor> {
        &self.compressor
    }

    /// Teto e release do limiter.
    #[must_use]
    pub fn limiter(&self) -> &Arc<ParametrosLimiter> {
        &self.limiter
    }

    /// Volume, fonte e versão A/B do monitor.
    #[must_use]
    pub fn monitor(&self) -> &Arc<ParametrosMonitor> {
        &self.monitor
    }

    /// Voz divertida escolhida.
    #[must_use]
    pub fn voz(&self) -> &Arc<ParametrosVoz> {
        &self.voz
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[test]
    fn valor_gravado_no_controle_e_lido_no_audio() {
        let parametros = Arc::new(ParametrosAtomicos::default());
        let controle = Arc::clone(&parametros);
        thread::spawn(move || {
            controle
                .ganho_entrada()
                .definir(Decibeis::try_from(-12.5).unwrap());
        })
        .join()
        .unwrap();
        assert!((parametros.ganho_entrada().ler().valor() + 12.5).abs() < f32::EPSILON);
        parametros.ganho_entrada().restaurar_padrao();
        assert!(parametros.ganho_entrada().ler().valor().abs() < f32::EPSILON);
    }

    #[test]
    fn escolhas_discretas_fazem_ida_e_volta_e_codigo_invalido_vira_padrao() {
        let inclinacao = ParametroDiscreto::new(Inclinacao::Db12);
        inclinacao.definir(Inclinacao::Db24);
        assert_eq!(inclinacao.ler(), Inclinacao::Db24);
        inclinacao.codigo.store(99, Ordering::Relaxed);
        assert_eq!(inclinacao.ler(), Inclinacao::Db12);
        for rede in [RedeEletrica::Hz50, RedeEletrica::Hz60] {
            assert_eq!(RedeEletrica::de_u8(rede.para_u8()), Some(rede));
        }
        for harmonicos in [Harmonicos::Desligados, Harmonicos::Atenuados] {
            assert_eq!(Harmonicos::de_u8(harmonicos.para_u8()), Some(harmonicos));
        }
    }

    #[test]
    fn cada_unidade_faz_ida_e_volta() {
        let hertz = ParametroAtomico::new(Hertz::try_from(80.0).unwrap());
        hertz.definir(Hertz::try_from(120.0).unwrap());
        assert!((hertz.ler().valor() - 120.0).abs() < f32::EPSILON);
        let tempo = ParametroAtomico::new(Milissegundos::try_from(5.0).unwrap());
        assert!((tempo.ler().valor() - 5.0).abs() < f32::EPSILON);
        let ganho = ParametroAtomico::new(GanhoLinear::UNITARIO);
        assert!((ganho.ler().valor() - 1.0).abs() < f32::EPSILON);
    }
}
