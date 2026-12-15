use std::sync::Arc;

use dsp::{
    resposta_em_frequencia, Amostras, Compensacao, ConfigBanda, ConfiguracaoDeEsser, Decibeis,
    ForcaSupressao, Harmonicos, Hertz, Inclinacao, Milissegundos, ModoDeteccao, PosFiltro, Razao,
    RedeEletrica, TaxaAmostragem, QUANTIDADE_BANDAS,
};
use presets::Preset;
use rtrb::{Consumer, Producer, RingBuffer};
use triple_buffer::Output;

use crate::cadeia::{CadeiaMontada, CadeiaPreparada};
use crate::comandos::{ComandoMotor, CAPACIDADE_FILA_COMANDOS};
use crate::efeito::{Bypass, Efeito, Estado};
use crate::efeitos::compressor::EfeitoCompressor;
use crate::efeitos::eq::{EfeitoDeEsser, EfeitoEqualizador};
use crate::efeitos::filtros::{EfeitoNotch, EfeitoPassaAlta};
use crate::efeitos::ganho::EfeitoGanho;
use crate::efeitos::gate::EfeitoGate;
use crate::efeitos::limiter::EfeitoLimiter;
use crate::efeitos::ruido::EfeitoSupressaoRuido;
use crate::erro::ErroMotor;
use crate::espectro::{criar_canal_espectro, AnalisadorEspectro};
use crate::gravacao::GravacaoAB;
use crate::inferencia::ServicoInferencia;
use crate::monitor::{Devolucao, ParametrosMonitor, Retorno, CAPACIDADE_DEVOLUCAO};
use crate::montagem::{escrever_parametros, estados, lookahead_gate, posicao, ESTADOS_PADRAO};
use crate::motor::{Motor, BLOCOS_RETENCAO_PICO, CAPACIDADE_FILA_DESCARTE};
use crate::parametros::ParametrosAtomicos;
use crate::ponte::EstatisticasPonte;
use crate::ponte::LadoEntrada;
use crate::ponte::TAMANHO_BLOCO_AMOSTRAS;
use crate::protecao::ProtecaoEntrada;
use crate::telemetria::{criar_canal_telemetria, TelemetriaAudio};
use crate::voz::{EfeitoVoz, ParametrosVoz};

#[must_use]
pub fn criar_motor(taxa: TaxaAmostragem, bloco_maximo: Amostras) -> (Motor, ControleMotor) {
    let parametros = ParametrosAtomicos::default();
    let (motor, canais) = montar_motor(
        taxa,
        bloco_maximo,
        Arc::clone(parametros.monitor()),
        Arc::clone(parametros.voz()),
    );
    let controle = ControleMotor {
        comandos: canais.comandos,
        descarte: canais.descarte,
        telemetria: canais.telemetria,
        espectro: AnalisadorEspectro::new(canais.espectro, taxa),
        taxa,
        bloco_maximo,
        obrigatorios: Vec::new(),
        parametros,
        ponte: None,
        ia: None,
        lookahead_da_cadeia: None,
        estados_da_cadeia: None,
        devolucao: canais.devolucao,
        gravacao: None,
        tocando: false,
        gravando: false,
    };
    (motor, controle)
}

struct CanaisControle {
    comandos: Producer<ComandoMotor>,
    descarte: Consumer<CadeiaPreparada>,
    telemetria: Output<TelemetriaAudio>,
    espectro: Consumer<f32>,
    devolucao: Consumer<Devolucao>,
}

fn montar_motor(
    taxa: TaxaAmostragem,
    bloco_maximo: Amostras,
    monitor: Arc<ParametrosMonitor>,
    voz: Arc<ParametrosVoz>,
) -> (Motor, CanaisControle) {
    let (produtor_devolucao, consumidor_devolucao) = RingBuffer::new(CAPACIDADE_DEVOLUCAO);
    let (produtor_comandos, consumidor_comandos) = RingBuffer::new(CAPACIDADE_FILA_COMANDOS);
    let (produtor_descarte, consumidor_descarte) = RingBuffer::new(CAPACIDADE_FILA_DESCARTE);
    let (entrada_telemetria, saida_telemetria) = criar_canal_telemetria();
    let (produtor_espectro, consumidor_espectro) = criar_canal_espectro();
    let motor = Motor {
        cadeia: CadeiaMontada::new().preparar(taxa, bloco_maximo),
        taxa,
        comandos: consumidor_comandos,
        descarte: produtor_descarte,
        telemetria: entrada_telemetria,
        bypass: Bypass::Desligado,
        medidas: TelemetriaAudio::default(),
        espectro: produtor_espectro,
        picos_recentes: [(0.0, 0.0); BLOCOS_RETENCAO_PICO],
        indice_pico: 0,
        retorno: Retorno::new(monitor, produtor_devolucao, bloco_maximo.valor()),
        mudo: false,
        ganho_mudo: 1.0,
        voz: EfeitoVoz::new(taxa, voz),
        protecao: ProtecaoEntrada::new(TAMANHO_BLOCO_AMOSTRAS as f32 / taxa.as_f32()),
    };
    let canais = CanaisControle {
        comandos: produtor_comandos,
        descarte: consumidor_descarte,
        telemetria: saida_telemetria,
        espectro: consumidor_espectro,
        devolucao: consumidor_devolucao,
    };
    (motor, canais)
}

#[derive(Debug)]
pub struct ControleMotor {
    comandos: Producer<ComandoMotor>,
    descarte: Consumer<CadeiaPreparada>,
    telemetria: Output<TelemetriaAudio>,
    espectro: AnalisadorEspectro,
    taxa: TaxaAmostragem,
    bloco_maximo: Amostras,
    obrigatorios: Vec<bool>,
    parametros: ParametrosAtomicos,
    ponte: Option<Arc<EstatisticasPonte>>,
    ia: Option<ServicoInferencia>,
    lookahead_da_cadeia: Option<u32>,
    estados_da_cadeia: Option<[Estado; posicao::QUANTIDADE]>,
    devolucao: Consumer<Devolucao>,
    gravacao: Option<Box<GravacaoAB>>,
    tocando: bool,
    gravando: bool,
}

impl ControleMotor {
    pub fn substituir_cadeia(&mut self, cadeia: CadeiaMontada) -> Result<(), ErroMotor> {
        self.liberar_descarte();
        let obrigatorios = cadeia.obrigatorios();
        let preparada = cadeia.preparar(self.taxa, self.bloco_maximo);
        self.enviar(ComandoMotor::SubstituirCadeia(preparada))?;
        self.obrigatorios = obrigatorios;
        self.lookahead_da_cadeia = None;
        self.estados_da_cadeia = None;
        Ok(())
    }

    #[must_use]
    pub fn recriar_motor(&mut self) -> Motor {
        self.liberar_descarte();
        let (motor, canais) = montar_motor(
            self.taxa,
            self.bloco_maximo,
            Arc::clone(self.parametros.monitor()),
            Arc::clone(self.parametros.voz()),
        );
        self.comandos = canais.comandos;
        self.descarte = canais.descarte;
        self.telemetria = canais.telemetria;
        self.espectro.trocar_fonte(canais.espectro);
        self.devolucao = canais.devolucao;
        self.tocando = false;
        self.gravando = false;
        self.obrigatorios = Vec::new();
        self.lookahead_da_cadeia = None;
        self.estados_da_cadeia = None;
        motor
    }

    pub fn aplicar_preset(&mut self, preset: &Preset) -> Result<(), ErroMotor> {
        escrever_parametros(&self.parametros, &preset.efeitos);
        let estados = estados(&preset.efeitos);
        let lookahead = lookahead_gate(&preset.efeitos).valor().to_bits();
        if self.lookahead_da_cadeia == Some(lookahead) {
            let anteriores = self.estados_da_cadeia.unwrap_or(ESTADOS_PADRAO);
            for (indice, (estado, anterior)) in estados.into_iter().zip(anteriores).enumerate() {
                if estado != anterior {
                    self.definir_estado_efeito(indice, estado)?;
                }
            }
        } else {
            self.substituir_cadeia(self.cadeia_padrao_com(estados))?;
            self.lookahead_da_cadeia = Some(lookahead);
        }
        self.estados_da_cadeia = Some(estados);
        self.definir_bypass_geral(if preset.bypass_geral {
            Bypass::Ligado
        } else {
            Bypass::Desligado
        })
    }

    pub fn iniciar_supressao_ruido(&mut self) -> Result<(), ErroMotor> {
        if self.ia.is_none() {
            self.ia = Some(ServicoInferencia::iniciar(Arc::clone(
                self.parametros.ruido(),
            ))?);
        }
        Ok(())
    }

    pub fn instalar_supressao_ruido(&mut self, servico: ServicoInferencia) {
        if self.ia.is_none() {
            self.ia = Some(servico);
            self.lookahead_da_cadeia = None;
        }
    }

    pub fn espectro(&mut self) -> &[f32] {
        self.espectro.analisar()
    }

    #[must_use]
    pub fn supressao_ruido_disponivel(&self) -> bool {
        self.ia.is_some()
    }

    #[must_use]
    pub fn cadeia_padrao(&self) -> CadeiaMontada {
        self.cadeia_padrao_com(ESTADOS_PADRAO)
    }

    #[must_use]
    pub fn cadeia_padrao_com(&self, estados: [Estado; posicao::QUANTIDADE]) -> CadeiaMontada {
        let efeitos = [
            Efeito::GanhoEntrada(EfeitoGanho::new(Arc::clone(
                self.parametros.ganho_entrada(),
            ))),
            Efeito::PassaAlta(EfeitoPassaAlta::new(Arc::clone(
                self.parametros.passa_alta(),
            ))),
            Efeito::Notch(EfeitoNotch::new(Arc::clone(self.parametros.notch()))),
            Efeito::SupressaoRuido(EfeitoSupressaoRuido::new(
                self.ia.as_ref().and_then(ServicoInferencia::conectar),
            )),
            Efeito::Gate(EfeitoGate::new(Arc::clone(self.parametros.gate()))),
            Efeito::Equalizador(EfeitoEqualizador::new(Arc::clone(self.parametros.eq()))),
            Efeito::DeEsser(EfeitoDeEsser::new(Arc::clone(self.parametros.de_esser()))),
            Efeito::Compressor(EfeitoCompressor::new(Arc::clone(
                self.parametros.compressor(),
            ))),
            Efeito::GanhoSaida(EfeitoGanho::new(Arc::clone(self.parametros.ganho_saida()))),
            Efeito::Limiter(EfeitoLimiter::new(Arc::clone(self.parametros.limiter()))),
        ];
        efeitos
            .into_iter()
            .zip(estados)
            .fold(CadeiaMontada::new(), |cadeia, (efeito, estado)| {
                cadeia.com(efeito, estado)
            })
    }

    #[must_use]
    pub fn parametros(&self) -> &ParametrosAtomicos {
        &self.parametros
    }

    pub fn definir_ganho_entrada(&self, ganho: Decibeis) {
        self.parametros.ganho_entrada().definir(ganho);
    }

    pub fn definir_ganho_saida(&self, ganho: Decibeis) {
        self.parametros.ganho_saida().definir(ganho);
    }

    pub fn definir_frequencia_passa_alta(&self, frequencia: Hertz) {
        self.parametros
            .passa_alta()
            .frequencia()
            .definir(frequencia);
    }

    pub fn definir_inclinacao_passa_alta(&self, inclinacao: Inclinacao) {
        self.parametros
            .passa_alta()
            .inclinacao()
            .definir(inclinacao);
    }

    pub fn definir_rede_notch(&self, rede: RedeEletrica) {
        self.parametros.notch().rede().definir(rede);
    }

    pub fn definir_harmonicos_notch(&self, harmonicos: Harmonicos) {
        self.parametros.notch().harmonicos().definir(harmonicos);
    }

    pub fn definir_forca_supressao(&self, forca: ForcaSupressao) {
        self.parametros.ruido().forca().definir(forca);
    }

    pub fn definir_pos_filtro_supressao(&self, pos_filtro: PosFiltro) {
        self.parametros.ruido().pos_filtro().definir(pos_filtro);
    }

    pub fn definir_limiar_gate(&self, limiar: Decibeis) {
        self.parametros.gate().limiar().definir(limiar);
    }

    pub fn definir_atenuacao_gate(&self, atenuacao: Decibeis) {
        self.parametros.gate().atenuacao().definir(atenuacao);
    }

    pub fn definir_tempos_gate(
        &self,
        ataque: Milissegundos,
        hold: Milissegundos,
        release: Milissegundos,
    ) {
        let gate = self.parametros.gate();
        gate.ataque().definir(ataque);
        gate.hold().definir(hold);
        gate.release().definir(release);
    }

    pub fn definir_lookahead_gate(&self, lookahead: Milissegundos) {
        self.parametros.gate().lookahead().definir(lookahead);
    }

    pub fn definir_banda_eq(&self, indice: usize, banda: ConfigBanda) -> Result<(), ErroMotor> {
        let parametros = self
            .parametros
            .eq()
            .banda(indice)
            .ok_or(ErroMotor::BandaInexistente {
                indice,
                quantidade: QUANTIDADE_BANDAS,
            })?;
        parametros.definir(banda);
        Ok(())
    }

    #[must_use]
    pub fn resposta_eq(&self, frequencias: &[f32]) -> Vec<Decibeis> {
        resposta_em_frequencia(&self.parametros.eq().configuracao(), frequencias, self.taxa)
    }

    pub fn definir_de_esser(&self, configuracao: ConfiguracaoDeEsser) {
        self.parametros.de_esser().definir(configuracao);
    }

    pub fn definir_curva_compressor(&self, limiar: Decibeis, razao: Razao, joelho: Decibeis) {
        let compressor = self.parametros.compressor();
        compressor.limiar().definir(limiar);
        compressor.razao().definir(razao);
        compressor.joelho().definir(joelho);
    }

    pub fn definir_tempos_compressor(&self, ataque: Milissegundos, release: Milissegundos) {
        let compressor = self.parametros.compressor();
        compressor.ataque().definir(ataque);
        compressor.release().definir(release);
    }

    pub fn definir_compensacao_compressor(&self, compensacao: Compensacao, ganho: Decibeis) {
        let compressor = self.parametros.compressor();
        compressor.compensacao().definir(compensacao);
        compressor.ganho_compensacao().definir(ganho);
    }

    pub fn definir_deteccao_compressor(&self, deteccao: ModoDeteccao) {
        self.parametros.compressor().deteccao().definir(deteccao);
    }

    pub fn definir_teto_limiter(&self, teto: Decibeis) {
        self.parametros.limiter().teto().definir(teto);
    }

    pub fn definir_release_limiter(&self, release: Milissegundos) {
        self.parametros.limiter().release().definir(release);
    }

    pub fn definir_bypass_geral(&mut self, bypass: Bypass) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DefinirBypassGeral(bypass))
    }

    pub fn definir_estado_efeito(
        &mut self,
        indice: usize,
        estado: Estado,
    ) -> Result<(), ErroMotor> {
        let Some(&obrigatorio) = self.obrigatorios.get(indice) else {
            return Err(ErroMotor::EfeitoInexistente {
                indice,
                quantidade: self.obrigatorios.len(),
            });
        };
        if obrigatorio && estado == Estado::Ignorado {
            return Err(ErroMotor::EfeitoObrigatorio { indice });
        }
        self.enviar(ComandoMotor::DefinirEstadoEfeito { indice, estado })?;
        if let Some(lembrado) = self
            .estados_da_cadeia
            .as_mut()
            .and_then(|estados| estados.get_mut(indice))
        {
            *lembrado = estado;
        }
        Ok(())
    }

    pub fn resetar(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::Resetar)
    }

    pub fn liberar_descarte(&mut self) -> usize {
        let mut liberadas = 0;
        while let Ok(antiga) = self.descarte.pop() {
            drop(antiga);
            liberadas += 1;
        }
        while let Ok(item) = self.devolucao.pop() {
            match item {
                Devolucao::Monitor(lado) => drop(lado),
                Devolucao::Gravacao(gravacao) => {
                    if gravacao.completa() {
                        self.gravacao = Some(gravacao);
                    }
                    self.tocando = false;
                    self.gravando = false;
                }
            }
        }
        liberadas
    }

    pub fn conectar_monitor(&mut self, lado: LadoEntrada) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::ConectarMonitor(Box::new(lado)))
    }

    pub fn desconectar_monitor(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DesconectarMonitor)
    }

    pub fn definir_mudo(&mut self, mudo: bool) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DefinirMudo(mudo))
    }

    pub fn iniciar_gravacao(&mut self) -> Result<(), ErroMotor> {
        self.gravacao = None;
        self.enviar(ComandoMotor::Gravar(GravacaoAB::nova()))?;
        self.gravando = true;
        Ok(())
    }

    pub fn reproduzir_gravacao(&mut self) -> Result<(), ErroMotor> {
        let gravacao = self.gravacao.take().ok_or(ErroMotor::SemGravacao)?;
        self.enviar(ComandoMotor::Reproduzir(gravacao))?;
        self.tocando = true;
        Ok(())
    }

    pub fn parar_reproducao(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::PararReproducao)
    }

    #[must_use]
    pub fn gravacao(&self) -> Option<&GravacaoAB> {
        self.gravacao.as_deref()
    }

    #[must_use]
    pub fn tocando(&self) -> bool {
        self.tocando
    }

    #[must_use]
    pub fn gravando(&self) -> bool {
        self.gravando
    }

    pub fn vincular_ponte(&mut self, estatisticas: Arc<EstatisticasPonte>) {
        self.ponte = Some(estatisticas);
    }

    pub fn ler_telemetria(&mut self) -> TelemetriaAudio {
        let mut telemetria = *self.telemetria.read();
        if let Some(ponte) = &self.ponte {
            let retrato = ponte.retrato();
            telemetria.underruns = retrato.underruns;
            telemetria.overruns = retrato.overruns;
            telemetria.latencia_ponte_ms = retrato.latencia_estimada.valor();
        }
        if let Some(ia) = &self.ia {
            let retrato = ia.estatisticas().retrato();
            telemetria.quadros_ia_processados = retrato.quadros_processados;
            telemetria.quadros_ia_atrasados = retrato.quadros_atrasados;
            telemetria.carga_ia = retrato.carga;
        }
        telemetria
    }

    fn enviar(&mut self, comando: ComandoMotor) -> Result<(), ErroMotor> {
        self.comandos
            .push(comando)
            .map_err(|_cheia| ErroMotor::FilaDeComandosCheia)
    }
}
