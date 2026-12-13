//! Vigia do áudio: percebe quando ele morreu e decide quando tentar de novo.
//!
//! Lógica pura (sem hardware, sem Tauri), testada com relógios simulados:
//! - *watchdog*: rodando, mas o contador de blocos parou por mais de 500 ms;
//! - hibernação: o relógio de parede saltou muito mais que o monotônico;
//! - reconexão com espera crescente: 1 s, 2 s, 4 s… até 30 s.

use std::time::{Duration, Instant, SystemTime};

/// Sem blocos novos por mais que isso, com o áudio "rodando", é falha.
pub const LIMITE_SEM_BLOCOS: Duration = Duration::from_millis(500);
/// Intervalo da verificação de presença dos dispositivos.
pub const INTERVALO_PRESENCA: Duration = Duration::from_secs(2);
/// Espera máxima entre tentativas.
pub const ESPERA_MAXIMA: Duration = Duration::from_secs(30);
/// Diferença entre relógio de parede e monotônico que indica que o PC dormiu.
const SALTO_HIBERNACAO: Duration = Duration::from_secs(5);

/// Por que o áudio caiu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// O driver parou de chamar o callback.
    CallbackParado,
    /// O dispositivo sumiu (aviso do driver ou verificação periódica).
    DispositivoSumiu,
    /// O PC voltou da hibernação/suspensão.
    VoltouDaHibernacao,
}

impl Motivo {
    /// Texto para o usuário.
    #[must_use]
    pub fn mensagem(self) -> &'static str {
        match self {
            Self::CallbackParado => "O áudio parou de responder. Reabrindo os dispositivos…",
            Self::DispositivoSumiu => {
                "Um dispositivo de áudio foi desconectado. Esperando ele voltar…"
            }
            Self::VoltouDaHibernacao => "O PC voltou da suspensão. Reabrindo o áudio…",
        }
    }
}

/// Espera antes da tentativa `tentativas + 1`.
#[must_use]
pub fn espera(tentativas: u32) -> Duration {
    let segundos = 1_u64.checked_shl(tentativas.min(16)).unwrap_or(u64::MAX);
    Duration::from_secs(segundos).min(ESPERA_MAXIMA)
}

#[derive(Debug, Clone, Copy)]
struct Plano {
    tentativas: u32,
    proxima: Instant,
}

/// Estado do vigia (vive na thread de telemetria).
#[derive(Debug, Clone)]
pub struct Vigia {
    ultimo_bloco: u64,
    desde: Instant,
    ultima_presenca: Instant,
    referencia: (Instant, SystemTime),
    plano: Option<Plano>,
}

impl Vigia {
    /// Começa agora.
    #[must_use]
    pub fn new(agora: Instant, parede: SystemTime) -> Self {
        Self {
            ultimo_bloco: 0,
            desde: agora,
            ultima_presenca: agora,
            referencia: (agora, parede),
            plano: None,
        }
    }

    /// *Watchdog*: devolve falha se, rodando, o contador de blocos não anda há 500 ms.
    pub fn observar_blocos(
        &mut self,
        rodando: bool,
        blocos: u64,
        agora: Instant,
    ) -> Option<Motivo> {
        if !rodando || blocos != self.ultimo_bloco {
            self.ultimo_bloco = blocos;
            self.desde = agora;
            return None;
        }
        if agora.duration_since(self.desde) > LIMITE_SEM_BLOCOS {
            self.desde = agora;
            return Some(Motivo::CallbackParado);
        }
        None
    }

    /// O relógio de parede andou bem mais que o monotônico desde a última chamada?
    pub fn voltou_de_suspensao(&mut self, agora: Instant, parede: SystemTime) -> bool {
        let (antes, parede_antes) = self.referencia;
        self.referencia = (agora, parede);
        let monotonico = agora.duration_since(antes);
        let real = parede.duration_since(parede_antes).unwrap_or_default();
        real > monotonico + SALTO_HIBERNACAO
    }

    /// Hora de verificar se os dispositivos ainda existem (a cada 2 s).
    pub fn hora_de_verificar_presenca(&mut self, agora: Instant) -> bool {
        if agora.duration_since(self.ultima_presenca) >= INTERVALO_PRESENCA {
            self.ultima_presenca = agora;
            return true;
        }
        false
    }

    /// O áudio caiu: primeira tentativa em 1 s.
    pub fn iniciar_reconexao(&mut self, agora: Instant) {
        self.plano = Some(Plano {
            tentativas: 0,
            proxima: agora + espera(0),
        });
    }

    /// Tentativas feitas até agora (`None` se não está reconectando).
    #[must_use]
    pub fn reconectando(&self) -> Option<u32> {
        self.plano.map(|plano| plano.tentativas)
    }

    /// Chegou a hora da próxima tentativa?
    #[must_use]
    pub fn hora_de_tentar(&self, agora: Instant) -> bool {
        self.plano.is_some_and(|plano| agora >= plano.proxima)
    }

    /// A tentativa falhou: agenda a próxima com espera dobrada. Devolve as tentativas feitas.
    pub fn falhou(&mut self, agora: Instant) -> u32 {
        let tentativas = self.plano.map_or(0, |plano| plano.tentativas) + 1;
        self.plano = Some(Plano {
            tentativas,
            proxima: agora + espera(tentativas),
        });
        tentativas
    }

    /// Voltou (ou o usuário parou o áudio): sem plano.
    pub fn encerrar(&mut self, agora: Instant) {
        self.plano = None;
        self.desde = agora;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn espera_dobra_ate_30_s() {
        let esperas: Vec<u64> = (0..8).map(|t| espera(t).as_secs()).collect();
        assert_eq!(esperas, [1, 2, 4, 8, 16, 30, 30, 30]);
        assert_eq!(espera(u32::MAX), ESPERA_MAXIMA);
    }

    #[test]
    fn watchdog_dispara_so_quando_os_blocos_param_rodando() {
        let t0 = Instant::now();
        let mut vigia = Vigia::new(t0, SystemTime::now());
        assert_eq!(vigia.observar_blocos(true, 10, t0), None);
        assert_eq!(
            vigia.observar_blocos(true, 20, t0 + Duration::from_millis(300)),
            None
        );
        assert_eq!(
            vigia.observar_blocos(true, 20, t0 + Duration::from_millis(700)),
            None
        );
        assert_eq!(
            vigia.observar_blocos(true, 20, t0 + Duration::from_millis(900)),
            Some(Motivo::CallbackParado)
        );
        // Parado de propósito: nunca é falha.
        assert_eq!(
            vigia.observar_blocos(false, 20, t0 + Duration::from_secs(5)),
            None
        );
    }

    #[test]
    fn reconexao_tenta_com_espera_crescente_e_para_ao_voltar() {
        let t0 = Instant::now();
        let mut vigia = Vigia::new(t0, SystemTime::now());
        vigia.iniciar_reconexao(t0);
        assert!(!vigia.hora_de_tentar(t0 + Duration::from_millis(900)));
        assert!(vigia.hora_de_tentar(t0 + Duration::from_secs(1)));
        let t1 = t0 + Duration::from_secs(1);
        assert_eq!(vigia.falhou(t1), 1);
        assert!(!vigia.hora_de_tentar(t1 + Duration::from_millis(1_900)));
        assert!(vigia.hora_de_tentar(t1 + Duration::from_secs(2)));
        assert_eq!(vigia.reconectando(), Some(1));
        vigia.encerrar(t1 + Duration::from_secs(2));
        assert_eq!(vigia.reconectando(), None);
        assert!(!vigia.hora_de_tentar(t1 + Duration::from_secs(60)));
    }

    #[test]
    fn detecta_volta_da_hibernacao_pelo_salto_do_relogio() {
        let t0 = Instant::now();
        let p0 = SystemTime::now();
        let mut vigia = Vigia::new(t0, p0);
        assert!(
            !vigia.voltou_de_suspensao(t0 + Duration::from_secs(1), p0 + Duration::from_secs(1))
        );
        // 33 ms de monotônico, mas 2 h de parede: o PC dormiu.
        let t1 = t0 + Duration::from_millis(1_033);
        assert!(vigia.voltou_de_suspensao(t1, p0 + Duration::from_secs(7_200)));
    }

    #[test]
    fn presenca_e_verificada_a_cada_2_s() {
        let t0 = Instant::now();
        let mut vigia = Vigia::new(t0, SystemTime::now());
        assert!(!vigia.hora_de_verificar_presenca(t0 + Duration::from_secs(1)));
        assert!(vigia.hora_de_verificar_presenca(t0 + Duration::from_secs(2)));
        assert!(!vigia.hora_de_verificar_presenca(t0 + Duration::from_secs(3)));
    }
}
