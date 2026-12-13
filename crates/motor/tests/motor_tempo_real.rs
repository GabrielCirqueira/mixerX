//! Ciclo do motor: troca de cadeia, descarte na thread de controle, isolamento de NaN e bypass.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

use dsp::testes::seno;
use dsp::{Amostras, Processador, TaxaAmostragem};
use motor::{
    criar_motor, criar_ponte, Bypass, CadeiaMontada, ConfigPonte, ControleMotor, Efeito, ErroMotor,
    Estado, Motor, BLOCOS_BYPASS_FORCADO,
};

const BLOCO: usize = 480;

/// Multiplica o sinal por um fator fixo.
struct Multiplicar(f32);

impl Processador for Multiplicar {
    fn preparar(&mut self, _taxa: TaxaAmostragem, _bloco: Amostras) {}
    fn processar(&mut self, bloco: &mut [f32]) {
        for amostra in bloco {
            *amostra *= self.0;
        }
    }
    fn resetar(&mut self) {}
}

/// Devolve NaN sempre; conta quantas vezes processou e foi resetado.
struct Envenenado {
    chamadas: Arc<Mutex<(u32, u32)>>,
}

impl Processador for Envenenado {
    fn preparar(&mut self, _taxa: TaxaAmostragem, _bloco: Amostras) {}
    fn processar(&mut self, bloco: &mut [f32]) {
        bloco.fill(f32::NAN);
        if let Ok(mut chamadas) = self.chamadas.lock() {
            chamadas.0 += 1;
        }
    }
    fn resetar(&mut self) {
        if let Ok(mut chamadas) = self.chamadas.lock() {
            chamadas.1 += 1;
        }
    }
}

/// Registra em qual thread foi solto.
struct RegistraDrop(Arc<Mutex<Vec<ThreadId>>>);

impl Processador for RegistraDrop {
    fn preparar(&mut self, _taxa: TaxaAmostragem, _bloco: Amostras) {}
    fn processar(&mut self, _bloco: &mut [f32]) {}
    fn resetar(&mut self) {}
}

impl Drop for RegistraDrop {
    fn drop(&mut self) {
        if let Ok(mut drops) = self.0.lock() {
            drops.push(thread::current().id());
        }
    }
}

fn efeito(processador: impl Processador + 'static) -> Efeito {
    Efeito::Teste(Box::new(processador))
}

fn novo_motor() -> (Motor, ControleMotor) {
    criar_motor(TaxaAmostragem::HZ_48000, Amostras::new(BLOCO))
}

#[test]
fn cadeia_aplica_os_efeitos_na_ordem_e_respeita_estado() {
    let (mut motor, mut controle) = novo_motor();
    controle
        .substituir_cadeia(
            CadeiaMontada::new()
                .com(efeito(Multiplicar(2.0)), Estado::Ativo)
                .com(efeito(Multiplicar(3.0)), Estado::Ignorado)
                .com(efeito(Multiplicar(0.5)), Estado::Ativo),
        )
        .unwrap();
    let mut bloco = vec![0.1_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(bloco.iter().all(|&amostra| (amostra - 0.1).abs() < 1e-6));

    // Ligar o efeito é um crossfade de um bloco: 0,1 sobe em rampa até 0,3.
    controle.definir_estado_efeito(1, Estado::Ativo).unwrap();
    let mut bloco = vec![0.1_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(bloco.windows(2).all(|par| par[1] >= par[0]));
    assert!((bloco[BLOCO - 1] - 0.3).abs() < 1e-6);
    let mut bloco = vec![0.1_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(bloco.iter().all(|&amostra| (amostra - 0.3).abs() < 1e-6));

    assert!(matches!(
        controle.definir_estado_efeito(3, Estado::Ativo),
        Err(ErroMotor::EfeitoInexistente {
            indice: 3,
            quantidade: 3
        })
    ));
}

#[test]
fn bypass_geral_passa_o_audio_cru() {
    let (mut motor, mut controle) = novo_motor();
    controle
        .substituir_cadeia(CadeiaMontada::new().com(efeito(Multiplicar(4.0)), Estado::Ativo))
        .unwrap();
    let mut bloco = vec![0.2_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(bloco.iter().all(|&amostra| (amostra - 0.8).abs() < 1e-6));

    // A troca é um crossfade de um bloco; no bloco seguinte, o áudio já é o cru.
    controle.definir_bypass_geral(Bypass::Ligado).unwrap();
    for _ in 0..2 {
        bloco.fill(0.2);
        motor.processar_bloco(&mut bloco);
    }
    assert!(bloco.iter().all(|&amostra| (amostra - 0.2).abs() < 1e-6));

    controle.definir_bypass_geral(Bypass::Desligado).unwrap();
    for _ in 0..2 {
        bloco.fill(0.2);
        motor.processar_bloco(&mut bloco);
    }
    assert!(bloco.iter().all(|&amostra| (amostra - 0.8).abs() < 1e-6));
}

#[test]
fn efeito_que_devolve_nan_e_isolado_e_o_resto_continua() {
    let (mut motor, mut controle) = novo_motor();
    let chamadas = Arc::new(Mutex::new((0, 0)));
    controle
        .substituir_cadeia(
            CadeiaMontada::new()
                .com(efeito(Multiplicar(2.0)), Estado::Ativo)
                .com(
                    efeito(Envenenado {
                        chamadas: Arc::clone(&chamadas),
                    }),
                    Estado::Ativo,
                )
                .com(efeito(Multiplicar(0.5)), Estado::Ativo),
        )
        .unwrap();

    let blocos = BLOCOS_BYPASS_FORCADO + 5;
    for _ in 0..blocos {
        let mut bloco = vec![0.25_f32; BLOCO];
        motor.processar_bloco(&mut bloco);
        assert!(
            bloco.iter().all(|&amostra| (amostra - 0.25).abs() < 1e-6),
            "saída finita e intacta"
        );
    }
    let telemetria = controle.ler_telemetria();
    assert_eq!(
        telemetria.efeitos_isolados, 2,
        "isolado, bypass forçado e nova tentativa"
    );
    assert_eq!(*chamadas.lock().unwrap(), (2, 2));
    assert_eq!(telemetria.blocos_processados, u64::from(blocos));
}

#[test]
fn entrada_com_nan_e_saneada() {
    let (mut motor, mut controle) = novo_motor();
    let mut bloco = vec![f32::NAN; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(bloco.iter().all(|amostra| amostra.is_finite()));
    assert_eq!(controle.ler_telemetria().entradas_saneadas, 1);
}

#[test]
fn troca_adiada_quando_o_descarte_esta_cheio() {
    let (mut motor, mut controle) = novo_motor();
    for fator in 1..=5 {
        controle
            .substituir_cadeia(
                CadeiaMontada::new().com(efeito(Multiplicar(fator as f32)), Estado::Ativo),
            )
            .unwrap();
    }
    // Descarte com 4 vagas: as trocas 1–4 acontecem, a 5ª espera uma vaga.
    let mut bloco = vec![1.0_f32; BLOCO];
    motor.processar_bloco(&mut bloco);
    assert!(
        (bloco[0] - 4.0).abs() < 1e-6,
        "parou na 4ª troca: {}",
        bloco[0]
    );
    bloco.fill(1.0);
    motor.processar_bloco(&mut bloco);
    assert!(
        (bloco[0] - 4.0).abs() < 1e-6,
        "continua esperando: {}",
        bloco[0]
    );

    assert_eq!(controle.liberar_descarte(), 4);
    bloco.fill(1.0);
    motor.processar_bloco(&mut bloco);
    assert!(
        (bloco[0] - 5.0).abs() < 1e-6,
        "retomou após liberar: {}",
        bloco[0]
    );
}

#[test]
fn cadeia_antiga_e_solta_na_thread_de_controle() {
    let (motor, mut controle) = novo_motor();
    let drops = Arc::new(Mutex::new(Vec::new()));
    let parar = Arc::new(AtomicBool::new(false));
    let parar_audio = Arc::clone(&parar);

    let audio = thread::spawn(move || {
        let mut motor = motor;
        let mut bloco = vec![0.1_f32; BLOCO];
        while !parar_audio.load(Ordering::Relaxed) {
            motor.processar_bloco(&mut bloco);
            thread::yield_now();
        }
        motor
    });

    let id_audio = audio.thread().id();
    for _ in 0..200 {
        while controle
            .substituir_cadeia(cadeia_que_registra(&drops))
            .is_err()
        {
            thread::yield_now();
        }
        controle.liberar_descarte();
    }
    parar.store(true, Ordering::Relaxed);
    let motor = audio.join().unwrap();
    // Cadeias ainda na fila de comandos são soltas quando as duas pontas somem: aqui.
    drop(motor);
    drop(controle);

    let drops = drops.lock().unwrap();
    // Envios recusados por fila cheia também soltam a cadeia, na thread de controle.
    assert!(drops.len() >= 200, "{} drops", drops.len());
    assert!(
        drops.iter().all(|&id| id != id_audio),
        "nenhum drop na thread de áudio"
    );
}

fn cadeia_que_registra(drops: &Arc<Mutex<Vec<ThreadId>>>) -> CadeiaMontada {
    CadeiaMontada::new().com(efeito(RegistraDrop(Arc::clone(drops))), Estado::Ativo)
}

#[test]
fn telemetria_mede_pico_e_rms_de_um_seno() {
    let (mut motor, mut controle) = novo_motor();
    let seno = seno(1_000.0, 0.5, TaxaAmostragem::HZ_48000, BLOCO);
    let mut bloco = seno.clone();
    motor.processar_bloco(&mut bloco);
    let telemetria = controle.ler_telemetria();
    assert!(
        (telemetria.pico_entrada_db + 6.02).abs() < 0.05,
        "{}",
        telemetria.pico_entrada_db
    );
    assert!(
        (telemetria.rms_entrada_db + 9.03).abs() < 0.05,
        "{}",
        telemetria.rms_entrada_db
    );
    assert!((telemetria.pico_saida_db - telemetria.pico_entrada_db).abs() < 1e-4);
    assert!(telemetria.carga_cpu.is_finite() && telemetria.carga_cpu >= 0.0);
    assert!(
        telemetria.voz_ativa,
        "sem gate na cadeia, a voz conta como ativa"
    );
}

#[test]
fn telemetria_conta_blocos_em_bypass_forcado() {
    let (mut motor, mut controle) = novo_motor();
    let chamadas = Arc::new(Mutex::new((0, 0)));
    controle
        .substituir_cadeia(CadeiaMontada::new().com(efeito(Envenenado { chamadas }), Estado::Ativo))
        .unwrap();
    for _ in 0..10 {
        motor.processar_bloco(&mut vec![0.1_f32; BLOCO]);
    }
    let telemetria = controle.ler_telemetria();
    assert_eq!(telemetria.efeitos_isolados, 1);
    assert_eq!(telemetria.blocos_em_bypass_forcado, 9);
}

#[test]
fn telemetria_inclui_os_contadores_da_ponte_vinculada() {
    let (mut motor, mut controle) = novo_motor();
    let (mut entrada, _saida, estatisticas) = criar_ponte(ConfigPonte::new(
        TaxaAmostragem::HZ_48000,
        TaxaAmostragem::HZ_48000,
    ));
    controle.vincular_ponte(estatisticas);
    for _ in 0..12 {
        entrada.receber(&[0.1; BLOCO], |bloco| motor.processar_bloco(bloco));
    }
    let telemetria = controle.ler_telemetria();
    assert_eq!(telemetria.blocos_processados, 12);
    assert_eq!(telemetria.overruns, 4, "ring de 8 blocos sem ninguém lendo");
}
