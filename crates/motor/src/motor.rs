//! O motor que vive dentro do callback de áudio.
//!
//! A cada bloco: aplica os comandos pendentes, processa a cadeia e publica a telemetria.
//! Nada aqui aloca, solta memória, trava ou loga.

use std::mem;
use std::time::Instant;

use dsp::{e_finito, pico, rms, sanear, Decibeis, GanhoLinear, TaxaAmostragem};
use rtrb::{Consumer, Producer};
use triple_buffer::Input;

use crate::cadeia::CadeiaPreparada;
use crate::comandos::ComandoMotor;
use crate::efeito::Bypass;
use crate::espectro::empurrar;
use crate::monitor::Retorno;
use crate::protecao::ProtecaoEntrada;
use crate::telemetria::TelemetriaAudio;
use crate::voz::EfeitoVoz;

/// Capacidade da fila de descarte (cadeias antigas devolvidas à thread de controle).
pub const CAPACIDADE_FILA_DESCARTE: usize = 4;

/// Lado de áudio do motor. Criado por [`crate::criar_motor`].
#[derive(Debug)]
pub struct Motor {
    pub(crate) cadeia: CadeiaPreparada,
    pub(crate) taxa: TaxaAmostragem,
    pub(crate) comandos: Consumer<ComandoMotor>,
    pub(crate) descarte: Producer<CadeiaPreparada>,
    pub(crate) telemetria: Input<TelemetriaAudio>,
    pub(crate) bypass: Bypass,
    pub(crate) medidas: TelemetriaAudio,
    pub(crate) espectro: Producer<f32>,
    /// Picos (entrada, saída) dos últimos blocos: o publicado é o maior, para a leitura a
    /// 30 Hz não perder picos de blocos que ela pulou.
    pub(crate) picos_recentes: [(f32, f32); BLOCOS_RETENCAO_PICO],
    pub(crate) indice_pico: usize,
    pub(crate) retorno: Retorno,
    pub(crate) mudo: bool,
    pub(crate) ganho_mudo: f32,
    pub(crate) protecao: ProtecaoEntrada,
    pub(crate) voz: EfeitoVoz,
}

/// Blocos de 10 ms em que um pico continua publicado (cobre uma leitura a cada 33 ms).
pub const BLOCOS_RETENCAO_PICO: usize = 4;

impl Motor {
    /// Processa um bloco no lugar. Chamado pelo callback do microfone a cada bloco de 480.
    pub fn processar_bloco(&mut self, bloco: &mut [f32]) {
        let inicio = Instant::now();
        self.aplicar_comandos_pendentes();
        if !e_finito(bloco) {
            sanear(bloco);
            self.medidas.entradas_saneadas += 1;
        }
        let pico_entrada = pico(bloco);
        self.medidas.protecao_entrada_db = self.protecao.processar(bloco);
        self.retorno.guardar_original(bloco);
        self.medidas.rms_entrada_db = em_decibeis(rms(bloco));

        let relatorio = self.cadeia.processar(bloco, self.bypass);
        self.voz.processar(bloco, self.bypass == Bypass::Desligado);

        self.medidas.efeitos_isolados += u64::from(relatorio.isolados);
        self.medidas.blocos_em_bypass_forcado += u64::from(relatorio.com_bypass_forcado);
        self.registrar_picos(pico_entrada, pico(bloco));
        self.medidas.rms_saida_db = em_decibeis(rms(bloco));
        self.retorno.processar(bloco);
        self.aplicar_mudo(bloco);
        empurrar(&mut self.espectro, bloco);
        self.medidas.gravacao_progresso = self.retorno.progresso_gravacao();
        self.medidas.voz_ativa = self.cadeia.registrar_medidas(&mut self.medidas.reducao);
        self.medidas.blocos_processados += 1;
        let disponivel_s = bloco.len() as f32 / self.taxa.as_f32();
        if disponivel_s > 0.0 {
            self.medidas.carga_cpu = inicio.elapsed().as_secs_f32() / disponivel_s;
        }
        self.telemetria.write(self.medidas);
    }

    /// Rampa linear de um bloco até 0 (mudo) ou 1: nunca estala.
    fn aplicar_mudo(&mut self, bloco: &mut [f32]) {
        let alvo = if self.mudo { 0.0 } else { 1.0 };
        if (self.ganho_mudo - alvo).abs() < f32::EPSILON {
            if self.mudo {
                bloco.fill(0.0);
            }
            return;
        }
        #[allow(clippy::cast_precision_loss, reason = "blocos de centenas de amostras")]
        let passo = (alvo - self.ganho_mudo) / bloco.len().max(1) as f32;
        for amostra in bloco.iter_mut() {
            self.ganho_mudo += passo;
            *amostra *= self.ganho_mudo;
        }
        self.ganho_mudo = alvo;
    }

    fn registrar_picos(&mut self, entrada: f32, saida: f32) {
        if let Some(posicao) = self.picos_recentes.get_mut(self.indice_pico) {
            *posicao = (entrada, saida);
        }
        self.indice_pico = (self.indice_pico + 1) % BLOCOS_RETENCAO_PICO;
        let (maior_entrada, maior_saida) = self
            .picos_recentes
            .iter()
            .fold((0.0_f32, 0.0_f32), |(e, s), &(pe, ps)| {
                (e.max(pe), s.max(ps))
            });
        self.medidas.pico_entrada_db = em_decibeis(maior_entrada);
        self.medidas.pico_saida_db = em_decibeis(maior_saida);
    }

    fn aplicar_comandos_pendentes(&mut self) {
        while let Ok(proximo) = self.comandos.peek() {
            // Sem vaga no descarte a troca espera o próximo bloco: a cadeia antiga nunca é
            // solta aqui.
            if matches!(proximo, ComandoMotor::SubstituirCadeia(_)) && self.descarte.is_full() {
                return;
            }
            let Ok(comando) = self.comandos.pop() else {
                return;
            };
            self.aplicar(comando);
        }
    }

    fn aplicar(&mut self, comando: ComandoMotor) {
        match comando {
            ComandoMotor::SubstituirCadeia(nova) => {
                let antiga = mem::replace(&mut self.cadeia, nova);
                self.medidas.latencia_cadeia_ms =
                    self.cadeia.latencia().valor() as f32 * 1_000.0 / self.taxa.as_f32();
                // A vaga foi conferida antes do `pop` e este é o único produtor: o envio não falha.
                let _ = self.descarte.push(antiga);
            }
            ComandoMotor::DefinirBypassGeral(bypass) => self.bypass = bypass,
            ComandoMotor::DefinirEstadoEfeito { indice, estado } => {
                self.cadeia.definir_estado(indice, estado);
            }
            ComandoMotor::Resetar => self.cadeia.resetar(),
            ComandoMotor::ConectarMonitor(lado) => self.retorno.conectar(lado),
            ComandoMotor::DesconectarMonitor => self.retorno.desconectar(),
            ComandoMotor::Gravar(gravacao) => self.retorno.gravar(gravacao),
            ComandoMotor::Reproduzir(gravacao) => self.retorno.reproduzir(gravacao),
            ComandoMotor::PararReproducao => self.retorno.parar_reproducao(),
            ComandoMotor::DefinirMudo(mudo) => self.mudo = mudo,
        }
    }
}

fn em_decibeis(amplitude: f32) -> f32 {
    GanhoLinear::try_from(amplitude)
        .map_or(Decibeis::SILENCIO, Decibeis::from_linear)
        .valor()
}
