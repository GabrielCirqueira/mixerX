//! Lado de controle do motor: a única API que o `app` usa para mexer no áudio.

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

/// Cria o par motor (thread de áudio) e controle (thread de controle).
///
/// O motor começa com uma cadeia vazia e sem bypass.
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

/// Pontas do controle ligadas a um [`Motor`].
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
        // O motor sempre recebe blocos de 10 ms da ponte.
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

/// Monta cadeias, envia comandos, solta o descarte e lê a telemetria.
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
    /// Lookahead do gate da cadeia padrão em uso (bits do `f32`), ou `None` se a cadeia
    /// ativa não foi montada por [`ControleMotor::aplicar_preset`].
    lookahead_da_cadeia: Option<u32>,
    /// Estados enviados por último a cada posição da cadeia padrão (para mandar só a diferença).
    estados_da_cadeia: Option<[Estado; posicao::QUANTIDADE]>,
    devolucao: Consumer<Devolucao>,
    gravacao: Option<Box<GravacaoAB>>,
    tocando: bool,
    gravando: bool,
}

impl ControleMotor {
    /// Prepara a cadeia aqui (pode alocar) e a envia para substituir a ativa sem estalo.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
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

    /// Cria um motor novo ligado a este controle, para reabrir os dispositivos.
    ///
    /// Os parâmetros, a IA de ruído e a ponte vinculada continuam; o motor antigo (solto
    /// junto com os fluxos) deixa de receber comandos. O motor novo começa com a cadeia
    /// vazia: aplique o preset (ou envie uma cadeia) em seguida.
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

    /// Aplica um preset inteiro durante o áudio, sem estalo.
    ///
    /// Grava os parâmetros (o áudio aplica com rampa) e liga ou ignora cada efeito
    /// (*crossfade* de um bloco). A cadeia só é montada de novo na primeira vez ou se o
    /// lookahead do gate mudar, porque isso muda a latência.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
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

    /// Carrega o modelo de supressão de ruído e sobe a thread de inferência (pesado: chame
    /// uma vez, fora do áudio, e depois envie uma cadeia nova). Repetir não recarrega.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::SupressaoRuidoIndisponivel`] se o modelo não carregar; o resto funciona.
    pub fn iniciar_supressao_ruido(&mut self) -> Result<(), ErroMotor> {
        if self.ia.is_none() {
            self.ia = Some(ServicoInferencia::iniciar(Arc::clone(
                self.parametros.ruido(),
            ))?);
        }
        Ok(())
    }

    /// Instala um serviço de IA carregado fora do controle (carregar demora: assim quem
    /// guarda o controle atrás de um `Mutex` não o trava durante a carga). Envie uma cadeia
    /// nova (ou aplique um preset) depois para conectá-lo.
    pub fn instalar_supressao_ruido(&mut self, servico: ServicoInferencia) {
        if self.ia.is_none() {
            self.ia = Some(servico);
            self.lookahead_da_cadeia = None;
        }
    }

    /// Espectro da saída em 96 bandas log (dB), calculado aqui com a FFT de 2048 pontos.
    pub fn espectro(&mut self) -> &[f32] {
        self.espectro.analisar()
    }

    /// Indica se a supressão de ruído por IA está carregada.
    #[must_use]
    pub fn supressao_ruido_disponivel(&self) -> bool {
        self.ia.is_some()
    }

    /// Cadeia padrão ligada aos parâmetros deste controle:
    /// `GanhoEntrada → PassaAlta → Notch → SupressaoRuido → Gate → Equalizador → DeEsser →
    /// Compressor → GanhoSaida → Limiter`
    /// (o limiter sempre por último). O notch começa ignorado: só faz sentido com zumbido.
    /// Sem [`Self::iniciar_supressao_ruido`], a supressão deixa o áudio passar; com ela, cada
    /// chamada conecta a IA à cadeia nova.
    #[must_use]
    pub fn cadeia_padrao(&self) -> CadeiaMontada {
        self.cadeia_padrao_com(ESTADOS_PADRAO)
    }

    /// Cadeia padrão com o estado de cada posição (ver [`posicao`]).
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

    /// Parâmetros contínuos compartilhados com os efeitos (leitura e escrita sem lock).
    #[must_use]
    pub fn parametros(&self) -> &ParametrosAtomicos {
        &self.parametros
    }

    /// Ganho de entrada (−24 a +36 dB; fora da faixa, satura). Vale no próximo bloco, com rampa.
    pub fn definir_ganho_entrada(&self, ganho: Decibeis) {
        self.parametros.ganho_entrada().definir(ganho);
    }

    /// Ganho de saída, antes do limiter (−24 a +36 dB).
    pub fn definir_ganho_saida(&self, ganho: Decibeis) {
        self.parametros.ganho_saida().definir(ganho);
    }

    /// Frequência de corte do passa-alta (20 a 300 Hz; fora da faixa, satura). Com rampa.
    pub fn definir_frequencia_passa_alta(&self, frequencia: Hertz) {
        self.parametros
            .passa_alta()
            .frequencia()
            .definir(frequencia);
    }

    /// Inclinação do passa-alta.
    pub fn definir_inclinacao_passa_alta(&self, inclinacao: Inclinacao) {
        self.parametros
            .passa_alta()
            .inclinacao()
            .definir(inclinacao);
    }

    /// Frequência da rede elétrica do notch.
    pub fn definir_rede_notch(&self, rede: RedeEletrica) {
        self.parametros.notch().rede().definir(rede);
    }

    /// Liga ou desliga a atenuação dos harmônicos no notch.
    pub fn definir_harmonicos_notch(&self, harmonicos: Harmonicos) {
        self.parametros.notch().harmonicos().definir(harmonicos);
    }

    /// Força da supressão de ruído (0 a 100 dB de atenuação máxima). Vale no próximo quadro.
    pub fn definir_forca_supressao(&self, forca: ForcaSupressao) {
        self.parametros.ruido().forca().definir(forca);
    }

    /// Liga ou desliga o pós-filtro da supressão de ruído.
    pub fn definir_pos_filtro_supressao(&self, pos_filtro: PosFiltro) {
        self.parametros.ruido().pos_filtro().definir(pos_filtro);
    }

    /// Limiar de abertura do gate (−80 a 0 dBFS).
    pub fn definir_limiar_gate(&self, limiar: Decibeis) {
        self.parametros.gate().limiar().definir(limiar);
    }

    /// Atenuação do gate fechado (−90 = silêncio, até −6 dB).
    pub fn definir_atenuacao_gate(&self, atenuacao: Decibeis) {
        self.parametros.gate().atenuacao().definir(atenuacao);
    }

    /// Tempos do gate: ataque (0,1–50 ms), hold (0–500 ms) e release (5–1000 ms).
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

    /// Lookahead do gate (0–3 ms). Muda a latência: vale na próxima cadeia montada.
    pub fn definir_lookahead_gate(&self, lookahead: Milissegundos) {
        self.parametros.gate().lookahead().definir(lookahead);
    }

    /// Muda uma banda do equalizador (0 a 5), em rampa no áudio.
    ///
    /// # Errors
    ///
    /// [`ErroMotor::BandaInexistente`] fora de `0..6`.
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

    /// Curva do equalizador nas frequências pedidas (para a interface; aloca).
    #[must_use]
    pub fn resposta_eq(&self, frequencias: &[f32]) -> Vec<Decibeis> {
        resposta_em_frequencia(&self.parametros.eq().configuracao(), frequencias, self.taxa)
    }

    /// Frequência (4–10 kHz), limiar e redução máxima (0 a −12 dB) do de-esser.
    pub fn definir_de_esser(&self, configuracao: ConfiguracaoDeEsser) {
        self.parametros.de_esser().definir(configuracao);
    }

    /// Curva do compressor: limiar (−60 a 0 dBFS), razão (1–20) e joelho (0–12 dB).
    pub fn definir_curva_compressor(&self, limiar: Decibeis, razao: Razao, joelho: Decibeis) {
        let compressor = self.parametros.compressor();
        compressor.limiar().definir(limiar);
        compressor.razao().definir(razao);
        compressor.joelho().definir(joelho);
    }

    /// Tempos do compressor: ataque (0,1–100 ms) e release (10–1000 ms).
    pub fn definir_tempos_compressor(&self, ataque: Milissegundos, release: Milissegundos) {
        let compressor = self.parametros.compressor();
        compressor.ataque().definir(ataque);
        compressor.release().definir(release);
    }

    /// Compensação do compressor: manual (com o ganho, 0 a +24 dB) ou automática.
    pub fn definir_compensacao_compressor(&self, compensacao: Compensacao, ganho: Decibeis) {
        let compressor = self.parametros.compressor();
        compressor.compensacao().definir(compensacao);
        compressor.ganho_compensacao().definir(ganho);
    }

    /// Detecção do compressor por pico ou RMS.
    pub fn definir_deteccao_compressor(&self, deteccao: ModoDeteccao) {
        self.parametros.compressor().deteccao().definir(deteccao);
    }

    /// Teto do limiter (−12 a 0 dBFS).
    pub fn definir_teto_limiter(&self, teto: Decibeis) {
        self.parametros.limiter().teto().definir(teto);
    }

    /// Release do limiter (10 a 500 ms).
    pub fn definir_release_limiter(&self, release: Milissegundos) {
        self.parametros.limiter().release().definir(release);
    }

    /// Liga ou desliga o bypass geral.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
    pub fn definir_bypass_geral(&mut self, bypass: Bypass) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DefinirBypassGeral(bypass))
    }

    /// Ativa ou ignora o efeito na posição `indice` da última cadeia enviada.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::EfeitoInexistente`] se a posição não existir,
    /// [`ErroMotor::EfeitoObrigatorio`] ao tentar ignorar o limiter e
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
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

    /// Zera o estado interno de todos os efeitos.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
    pub fn resetar(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::Resetar)
    }

    /// Solta (aqui, fora do áudio) as cadeias antigas devolvidas; devolve quantas eram.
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

    /// Liga o monitor: o áudio passa a alimentar o lado de entrada desta ponte.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`].
    pub fn conectar_monitor(&mut self, lado: LadoEntrada) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::ConectarMonitor(Box::new(lado)))
    }

    /// Desliga o monitor.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`].
    pub fn desconectar_monitor(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DesconectarMonitor)
    }

    /// Muta ou desmuta a saída para o VB-Cable (rampa de 10 ms, sem estalo).
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`].
    pub fn definir_mudo(&mut self, mudo: bool) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::DefinirMudo(mudo))
    }

    /// Começa a gravar 10 s do sinal cru e do tratado (buffers alocados aqui).
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`].
    pub fn iniciar_gravacao(&mut self) -> Result<(), ErroMotor> {
        self.gravacao = None;
        self.enviar(ComandoMotor::Gravar(GravacaoAB::nova()))?;
        self.gravando = true;
        Ok(())
    }

    /// Toca a última gravação no monitor.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::SemGravacao`] se não houver gravação pronta (ou ela já estiver tocando).
    pub fn reproduzir_gravacao(&mut self) -> Result<(), ErroMotor> {
        let gravacao = self.gravacao.take().ok_or(ErroMotor::SemGravacao)?;
        self.enviar(ComandoMotor::Reproduzir(gravacao))?;
        self.tocando = true;
        Ok(())
    }

    /// Para a reprodução (a gravação volta ao controle).
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`].
    pub fn parar_reproducao(&mut self) -> Result<(), ErroMotor> {
        self.enviar(ComandoMotor::PararReproducao)
    }

    /// Última gravação completa, se estiver aqui (não tocando).
    #[must_use]
    pub fn gravacao(&self) -> Option<&GravacaoAB> {
        self.gravacao.as_deref()
    }

    /// Se uma gravação está tocando no monitor.
    #[must_use]
    pub fn tocando(&self) -> bool {
        self.tocando
    }

    /// Se o teste está gravando.
    #[must_use]
    pub fn gravando(&self) -> bool {
        self.gravando
    }

    /// Passa a incluir os contadores da ponte (underruns, overruns, latência) na telemetria.
    pub fn vincular_ponte(&mut self, estatisticas: Arc<EstatisticasPonte>) {
        self.ponte = Some(estatisticas);
    }

    /// Cópia da telemetria mais recente publicada pelo áudio, com os contadores da ponte.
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
