//! Motor do áudio dos fones: aplica o perfil vigente e publica medidores para a interface.

use std::sync::Arc;
use std::time::Instant;

use dsp::{e_finito, pico, rms, sanear, Amostras, Decibeis, GanhoLinear, TaxaAmostragem};
use presets::EfeitosSaida;
use triple_buffer::{triple_buffer, Input, Output};

use crate::ponte::EstatisticasPonte;
use crate::saida::cadeia::CadeiaSaida;

/// Nível mostrado quando não há sinal nenhum.
pub const PISO_MEDIDOR_SAIDA_DB: f32 = -90.0;

/// Perfil e interruptor geral que a thread de controle entrega ao áudio.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AjusteSaida {
    /// Valores de todos os efeitos.
    pub efeitos: EfeitosSaida,
    /// Quando verdadeiro, o som passa sem nenhum efeito.
    pub contornar: bool,
}

/// Medidores do áudio dos fones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelemetriaSaida {
    /// Pico do canal esquerdo, em dBFS.
    pub pico_esquerdo_db: f32,
    /// Pico do canal direito, em dBFS.
    pub pico_direito_db: f32,
    /// Nível RMS do canal esquerdo, em dBFS.
    pub rms_esquerdo_db: f32,
    /// Nível RMS do canal direito, em dBFS.
    pub rms_direito_db: f32,
    /// Redução aplicada pelo compressor, em dB (0 ou negativo).
    pub reducao_compressor_db: f32,
    /// Redução aplicada pelo limiter, em dB (0 ou negativo).
    pub reducao_limiter_db: f32,
    /// Fração do tempo do bloco gasta processando (1,0 = estouro).
    pub carga_cpu: f32,
    /// Quantidade de vezes que a saída ficou sem amostras.
    pub underruns: u64,
    /// Atraso total estimado da ponte, em milissegundos.
    pub latencia_ponte_ms: f32,
    /// Blocos em que a entrada trouxe valores inválidos.
    pub entradas_saneadas: u64,
}

impl Default for TelemetriaSaida {
    fn default() -> Self {
        Self {
            pico_esquerdo_db: PISO_MEDIDOR_SAIDA_DB,
            pico_direito_db: PISO_MEDIDOR_SAIDA_DB,
            rms_esquerdo_db: PISO_MEDIDOR_SAIDA_DB,
            rms_direito_db: PISO_MEDIDOR_SAIDA_DB,
            reducao_compressor_db: 0.0,
            reducao_limiter_db: 0.0,
            carga_cpu: 0.0,
            underruns: 0,
            latencia_ponte_ms: 0.0,
            entradas_saneadas: 0,
        }
    }
}

/// Lado do callback de áudio: processa cada bloco estéreo dos fones.
#[derive(Debug)]
pub struct MotorSaida {
    ajustes: Output<AjusteSaida>,
    telemetria: Input<TelemetriaSaida>,
    cadeia: CadeiaSaida,
    taxa: TaxaAmostragem,
    medidas: TelemetriaSaida,
}

/// Lado da thread de controle: envia perfis e lê medidores.
#[derive(Debug)]
pub struct ControleSaida {
    ajustes: Input<AjusteSaida>,
    telemetria: Output<TelemetriaSaida>,
    ponte: Option<Arc<EstatisticasPonte>>,
    vigente: AjusteSaida,
}

/// Cria o par motor/controle para a taxa de amostragem dos fones.
#[must_use]
pub fn criar_motor_saida(
    taxa: TaxaAmostragem,
    bloco_maximo: Amostras,
) -> (MotorSaida, ControleSaida) {
    let inicial = AjusteSaida::default();
    let (envia_ajustes, recebe_ajustes) = triple_buffer(&inicial);
    let (envia_telemetria, recebe_telemetria) = triple_buffer(&TelemetriaSaida::default());
    let motor = MotorSaida {
        ajustes: recebe_ajustes,
        telemetria: envia_telemetria,
        cadeia: CadeiaSaida::new(taxa, bloco_maximo),
        taxa,
        medidas: TelemetriaSaida::default(),
    };
    let controle = ControleSaida {
        ajustes: envia_ajustes,
        telemetria: recebe_telemetria,
        ponte: None,
        vigente: inicial,
    };
    (motor, controle)
}

impl MotorSaida {
    /// Processa um bloco estéreo no lugar. Chamado pelo callback dos fones.
    pub fn processar_bloco(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        let inicio = Instant::now();
        if self.ajustes.update() {
            let ajuste = *self.ajustes.output_buffer();
            self.cadeia.aplicar(&ajuste.efeitos, ajuste.contornar);
        }
        if !e_finito(esquerda) || !e_finito(direita) {
            sanear(esquerda);
            sanear(direita);
            self.medidas.entradas_saneadas += 1;
        }
        self.cadeia.processar(esquerda, direita);
        self.medir(esquerda, direita, inicio);
        self.telemetria.write(self.medidas);
    }

    fn medir(&mut self, esquerda: &[f32], direita: &[f32], inicio: Instant) {
        self.medidas.pico_esquerdo_db = em_decibeis(pico(esquerda));
        self.medidas.pico_direito_db = em_decibeis(pico(direita));
        self.medidas.rms_esquerdo_db = em_decibeis(rms(esquerda));
        self.medidas.rms_direito_db = em_decibeis(rms(direita));
        self.medidas.reducao_compressor_db = self.cadeia.reducao_compressor_db();
        self.medidas.reducao_limiter_db = self.cadeia.reducao_limiter_db();
        let disponivel_s = esquerda.len() as f32 / self.taxa.as_f32();
        if disponivel_s > 0.0 {
            self.medidas.carga_cpu = inicio.elapsed().as_secs_f32() / disponivel_s;
        }
    }
}

impl ControleSaida {
    /// Entrega um perfil novo ao áudio. Nunca bloqueia.
    pub fn aplicar(&mut self, ajuste: AjusteSaida) {
        self.vigente = ajuste;
        self.ajustes.write(ajuste);
    }

    /// Último perfil entregue ao áudio.
    #[must_use]
    pub fn vigente(&self) -> AjusteSaida {
        self.vigente
    }

    /// Liga as estatísticas da ponte à telemetria (atraso e falhas).
    pub fn vincular_ponte(&mut self, estatisticas: Arc<EstatisticasPonte>) {
        self.ponte = Some(estatisticas);
    }

    /// Desliga a ponte atual, ao fechar os fluxos.
    pub fn desvincular_ponte(&mut self) {
        self.ponte = None;
    }

    /// Lê o último medidor publicado pelo áudio.
    pub fn ler_telemetria(&mut self) -> TelemetriaSaida {
        let mut leitura = *self.telemetria.read();
        if let Some(ponte) = &self.ponte {
            let retrato = ponte.retrato();
            leitura.underruns = retrato.underruns;
            leitura.latencia_ponte_ms = retrato.latencia_estimada.valor();
        }
        leitura
    }
}

fn em_decibeis(amplitude: f32) -> f32 {
    GanhoLinear::try_from(amplitude)
        .map_or(Decibeis::SILENCIO, Decibeis::from_linear)
        .valor()
        .max(PISO_MEDIDOR_SAIDA_DB)
}

#[cfg(test)]
mod tests {
    use dsp::testes::seno;

    use super::*;

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    #[test]
    fn ajuste_enviado_pelo_controle_chega_ao_audio_e_aparece_na_telemetria() {
        let (mut motor, mut controle) = criar_motor_saida(TAXA, Amostras::new(480));
        let mut ajuste = AjusteSaida::default();
        ajuste.efeitos.volume_extra.ganho_db = 12.0;
        controle.aplicar(ajuste);
        let mut esquerda = seno(1_000.0, 0.1, TAXA, 480);
        let mut direita = esquerda.clone();
        for _ in 0..20 {
            esquerda = seno(1_000.0, 0.1, TAXA, 480);
            direita.clone_from(&esquerda);
            motor.processar_bloco(&mut esquerda, &mut direita);
        }
        let leitura = controle.ler_telemetria();
        assert!(
            leitura.pico_esquerdo_db > -12.0,
            "{}",
            leitura.pico_esquerdo_db
        );
        assert!(leitura.pico_esquerdo_db < 0.0);
        assert_eq!(controle.vigente(), ajuste);
    }

    #[test]
    fn silencio_fica_no_piso_do_medidor() {
        let (mut motor, mut controle) = criar_motor_saida(TAXA, Amostras::new(480));
        let mut esquerda = vec![0.0; 480];
        let mut direita = vec![0.0; 480];
        motor.processar_bloco(&mut esquerda, &mut direita);
        let leitura = controle.ler_telemetria();
        assert!((leitura.pico_direito_db - PISO_MEDIDOR_SAIDA_DB).abs() < f32::EPSILON);
    }
}
