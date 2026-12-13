//! Lado de controle do motor: a única API que o `app` usa para mexer no áudio.

use std::sync::Arc;

use dsp::{Amostras, TaxaAmostragem};
use rtrb::{Consumer, Producer, RingBuffer};
use triple_buffer::Output;

use crate::cadeia::{CadeiaMontada, CadeiaPreparada};
use crate::comandos::{ComandoMotor, CAPACIDADE_FILA_COMANDOS};
use crate::efeito::{Bypass, Estado};
use crate::erro::ErroMotor;
use crate::motor::{Motor, CAPACIDADE_FILA_DESCARTE};
use crate::ponte::EstatisticasPonte;
use crate::telemetria::{criar_canal_telemetria, TelemetriaAudio};

/// Cria o par motor (thread de áudio) e controle (thread de controle).
///
/// O motor começa com uma cadeia vazia e sem bypass.
#[must_use]
pub fn criar_motor(taxa: TaxaAmostragem, bloco_maximo: Amostras) -> (Motor, ControleMotor) {
    let (produtor_comandos, consumidor_comandos) = RingBuffer::new(CAPACIDADE_FILA_COMANDOS);
    let (produtor_descarte, consumidor_descarte) = RingBuffer::new(CAPACIDADE_FILA_DESCARTE);
    let (entrada_telemetria, saida_telemetria) = criar_canal_telemetria();
    let motor = Motor {
        cadeia: CadeiaMontada::new().preparar(taxa, bloco_maximo),
        taxa,
        comandos: consumidor_comandos,
        descarte: produtor_descarte,
        telemetria: entrada_telemetria,
        bypass: Bypass::Desligado,
        medidas: TelemetriaAudio::default(),
    };
    let controle = ControleMotor {
        comandos: produtor_comandos,
        descarte: consumidor_descarte,
        telemetria: saida_telemetria,
        taxa,
        bloco_maximo,
        efeitos_na_cadeia: 0,
        ponte: None,
    };
    (motor, controle)
}

/// Monta cadeias, envia comandos, solta o descarte e lê a telemetria.
#[derive(Debug)]
pub struct ControleMotor {
    comandos: Producer<ComandoMotor>,
    descarte: Consumer<CadeiaPreparada>,
    telemetria: Output<TelemetriaAudio>,
    taxa: TaxaAmostragem,
    bloco_maximo: Amostras,
    efeitos_na_cadeia: usize,
    ponte: Option<Arc<EstatisticasPonte>>,
}

impl ControleMotor {
    /// Prepara a cadeia aqui (pode alocar) e a envia para substituir a ativa sem estalo.
    ///
    /// # Erros
    ///
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
    pub fn substituir_cadeia(&mut self, cadeia: CadeiaMontada) -> Result<(), ErroMotor> {
        self.liberar_descarte();
        let quantidade = cadeia.len();
        let preparada = cadeia.preparar(self.taxa, self.bloco_maximo);
        self.enviar(ComandoMotor::SubstituirCadeia(preparada))?;
        self.efeitos_na_cadeia = quantidade;
        Ok(())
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
    /// [`ErroMotor::EfeitoInexistente`] se a posição não existir e
    /// [`ErroMotor::FilaDeComandosCheia`] se o áudio não estiver consumindo comandos.
    pub fn definir_estado_efeito(
        &mut self,
        indice: usize,
        estado: Estado,
    ) -> Result<(), ErroMotor> {
        if indice >= self.efeitos_na_cadeia {
            return Err(ErroMotor::EfeitoInexistente {
                indice,
                quantidade: self.efeitos_na_cadeia,
            });
        }
        self.enviar(ComandoMotor::DefinirEstadoEfeito { indice, estado })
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
        liberadas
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
        telemetria
    }

    fn enviar(&mut self, comando: ComandoMotor) -> Result<(), ErroMotor> {
        self.comandos
            .push(comando)
            .map_err(|_cheia| ErroMotor::FilaDeComandosCheia)
    }
}
