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

pub trait ValorAtomico: Copy + Debug {
    fn para_f32(self) -> f32;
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

pub trait ValorDiscreto: Copy + Debug {
    fn para_u8(self) -> u8;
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

#[derive(Debug)]
pub struct ParametroDiscreto<T> {
    codigo: AtomicU8,
    padrao: T,
}

impl<T: ValorDiscreto> ParametroDiscreto<T> {
    #[must_use]
    pub fn new(padrao: T) -> Self {
        Self {
            codigo: AtomicU8::new(padrao.para_u8()),
            padrao,
        }
    }

    pub fn definir(&self, valor: T) {
        self.codigo.store(valor.para_u8(), Ordering::Relaxed);
    }

    #[must_use]
    pub fn ler(&self) -> T {
        T::de_u8(self.codigo.load(Ordering::Relaxed)).unwrap_or(self.padrao)
    }

    #[must_use]
    pub fn padrao(&self) -> T {
        self.padrao
    }

    pub fn restaurar_padrao(&self) {
        self.definir(self.padrao);
    }
}

#[derive(Debug)]
pub struct ParametroAtomico<T> {
    valor: AtomicF32,
    padrao: T,
    _unidade: PhantomData<T>,
}

impl<T: ValorAtomico> ParametroAtomico<T> {
    #[must_use]
    pub fn new(padrao: T) -> Self {
        Self {
            valor: AtomicF32::new(padrao.para_f32()),
            padrao,
            _unidade: PhantomData,
        }
    }

    pub fn definir(&self, valor: T) {
        self.valor.store(valor.para_f32(), Ordering::Relaxed);
    }

    #[must_use]
    pub fn ler(&self) -> T {
        T::de_f32(self.valor.load(Ordering::Relaxed)).unwrap_or(self.padrao)
    }

    #[must_use]
    pub fn padrao(&self) -> T {
        self.padrao
    }

    pub fn restaurar_padrao(&self) {
        self.definir(self.padrao);
    }
}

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
    #[must_use]
    pub fn teto(&self) -> &ParametroAtomico<Decibeis> {
        &self.teto
    }

    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }
}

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
    #[must_use]
    pub fn limiar(&self) -> &ParametroAtomico<Decibeis> {
        &self.limiar
    }

    #[must_use]
    pub fn atenuacao(&self) -> &ParametroAtomico<Decibeis> {
        &self.atenuacao
    }

    #[must_use]
    pub fn ataque(&self) -> &ParametroAtomico<Milissegundos> {
        &self.ataque
    }

    #[must_use]
    pub fn hold(&self) -> &ParametroAtomico<Milissegundos> {
        &self.hold
    }

    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }

    #[must_use]
    pub fn lookahead(&self) -> &ParametroAtomico<Milissegundos> {
        &self.lookahead
    }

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

    pub fn definir(&self, configuracao: ConfigBanda) {
        self.estado.definir(configuracao.estado);
        self.tipo.definir(configuracao.tipo);
        self.frequencia.definir(configuracao.frequencia);
        self.ganho.definir(configuracao.ganho);
        self.q.definir(configuracao.q);
    }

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

    pub fn restaurar_padrao(&self) {
        self.estado.restaurar_padrao();
        self.tipo.restaurar_padrao();
        self.frequencia.restaurar_padrao();
        self.ganho.restaurar_padrao();
        self.q.restaurar_padrao();
    }
}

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
    #[must_use]
    pub fn banda(&self, indice: usize) -> Option<&ParametrosBanda> {
        self.bandas.get(indice)
    }

    #[must_use]
    pub fn configuracao(&self) -> [ConfigBanda; QUANTIDADE_BANDAS] {
        let mut bandas = bandas_padrao();
        for (destino, banda) in bandas.iter_mut().zip(&self.bandas) {
            *destino = banda.configuracao();
        }
        bandas
    }
}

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
    pub fn definir(&self, configuracao: ConfiguracaoDeEsser) {
        self.frequencia.definir(configuracao.frequencia);
        self.limiar.definir(configuracao.limiar);
        self.reducao_maxima.definir(configuracao.reducao_maxima);
    }

    #[must_use]
    pub fn configuracao(&self) -> ConfiguracaoDeEsser {
        ConfiguracaoDeEsser {
            frequencia: self.frequencia.ler(),
            limiar: self.limiar.ler(),
            reducao_maxima: self.reducao_maxima.ler(),
        }
    }
}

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
    #[must_use]
    pub fn limiar(&self) -> &ParametroAtomico<Decibeis> {
        &self.limiar
    }

    #[must_use]
    pub fn razao(&self) -> &ParametroAtomico<Razao> {
        &self.razao
    }

    #[must_use]
    pub fn joelho(&self) -> &ParametroAtomico<Decibeis> {
        &self.joelho
    }

    #[must_use]
    pub fn ataque(&self) -> &ParametroAtomico<Milissegundos> {
        &self.ataque
    }

    #[must_use]
    pub fn release(&self) -> &ParametroAtomico<Milissegundos> {
        &self.release
    }

    #[must_use]
    pub fn ganho_compensacao(&self) -> &ParametroAtomico<Decibeis> {
        &self.ganho_compensacao
    }

    #[must_use]
    pub fn compensacao(&self) -> &ParametroDiscreto<Compensacao> {
        &self.compensacao
    }

    #[must_use]
    pub fn deteccao(&self) -> &ParametroDiscreto<ModoDeteccao> {
        &self.deteccao
    }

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
    #[must_use]
    pub fn frequencia(&self) -> &ParametroAtomico<Hertz> {
        &self.frequencia
    }

    #[must_use]
    pub fn inclinacao(&self) -> &ParametroDiscreto<Inclinacao> {
        &self.inclinacao
    }
}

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
    #[must_use]
    pub fn rede(&self) -> &ParametroDiscreto<RedeEletrica> {
        &self.rede
    }

    #[must_use]
    pub fn harmonicos(&self) -> &ParametroDiscreto<Harmonicos> {
        &self.harmonicos
    }
}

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
    #[must_use]
    pub fn forca(&self) -> &ParametroAtomico<ForcaSupressao> {
        &self.forca
    }

    #[must_use]
    pub fn pos_filtro(&self) -> &ParametroDiscreto<PosFiltro> {
        &self.pos_filtro
    }
}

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
    #[must_use]
    pub fn ganho_entrada(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_entrada
    }

    #[must_use]
    pub fn ganho_saida(&self) -> &Arc<ParametroAtomico<Decibeis>> {
        &self.ganho_saida
    }

    #[must_use]
    pub fn passa_alta(&self) -> &Arc<ParametrosPassaAlta> {
        &self.passa_alta
    }

    #[must_use]
    pub fn notch(&self) -> &Arc<ParametrosNotch> {
        &self.notch
    }

    #[must_use]
    pub fn ruido(&self) -> &Arc<ParametrosRuido> {
        &self.ruido
    }

    #[must_use]
    pub fn gate(&self) -> &Arc<ParametrosGate> {
        &self.gate
    }

    #[must_use]
    pub fn eq(&self) -> &Arc<ParametrosEq> {
        &self.eq
    }

    #[must_use]
    pub fn de_esser(&self) -> &Arc<ParametrosDeEsser> {
        &self.de_esser
    }

    #[must_use]
    pub fn compressor(&self) -> &Arc<ParametrosCompressor> {
        &self.compressor
    }

    #[must_use]
    pub fn limiter(&self) -> &Arc<ParametrosLimiter> {
        &self.limiter
    }

    #[must_use]
    pub fn monitor(&self) -> &Arc<ParametrosMonitor> {
        &self.monitor
    }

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
