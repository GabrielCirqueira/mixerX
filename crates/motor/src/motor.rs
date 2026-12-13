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
use crate::telemetria::TelemetriaAudio;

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
}

impl Motor {
    /// Processa um bloco no lugar. Chamado pelo callback do microfone a cada bloco de 480.
    pub fn processar_bloco(&mut self, bloco: &mut [f32]) {
        let inicio = Instant::now();
        self.aplicar_comandos_pendentes();
        if !e_finito(bloco) {
            sanear(bloco);
            self.medidas.entradas_saneadas += 1;
        }
        self.medidas.pico_entrada_db = em_decibeis(pico(bloco));
        self.medidas.rms_entrada_db = em_decibeis(rms(bloco));

        let relatorio = self.cadeia.processar(bloco, self.bypass);

        self.medidas.efeitos_isolados += u64::from(relatorio.isolados);
        self.medidas.blocos_em_bypass_forcado += u64::from(relatorio.com_bypass_forcado);
        self.medidas.pico_saida_db = em_decibeis(pico(bloco));
        self.medidas.rms_saida_db = em_decibeis(rms(bloco));
        self.medidas.voz_ativa = self.cadeia.registrar_medidas(&mut self.medidas.reducao);
        self.medidas.blocos_processados += 1;
        let disponivel_s = bloco.len() as f32 / self.taxa.as_f32();
        if disponivel_s > 0.0 {
            self.medidas.carga_cpu = inicio.elapsed().as_secs_f32() / disponivel_s;
        }
        self.telemetria.write(self.medidas);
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
        }
    }
}

fn em_decibeis(amplitude: f32) -> f32 {
    GanhoLinear::try_from(amplitude)
        .map_or(Decibeis::SILENCIO, Decibeis::from_linear)
        .valor()
}
