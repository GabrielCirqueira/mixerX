use std::time::{Duration, Instant, SystemTime};

pub const LIMITE_SEM_BLOCOS: Duration = Duration::from_millis(500);
pub const INTERVALO_PRESENCA: Duration = Duration::from_secs(2);
pub const ESPERA_MAXIMA: Duration = Duration::from_secs(30);
const SALTO_HIBERNACAO: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    CallbackParado,
    DispositivoSumiu,
    VoltouDaHibernacao,
}

impl Motivo {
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

#[derive(Debug, Clone)]
pub struct Vigia {
    ultimo_bloco: u64,
    desde: Instant,
    ultima_presenca: Instant,
    referencia: (Instant, SystemTime),
    plano: Option<Plano>,
}

impl Vigia {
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

    pub fn voltou_de_suspensao(&mut self, agora: Instant, parede: SystemTime) -> bool {
        let (antes, parede_antes) = self.referencia;
        self.referencia = (agora, parede);
        let monotonico = agora.duration_since(antes);
        let real = parede.duration_since(parede_antes).unwrap_or_default();
        real > monotonico + SALTO_HIBERNACAO
    }

    pub fn hora_de_verificar_presenca(&mut self, agora: Instant) -> bool {
        if agora.duration_since(self.ultima_presenca) >= INTERVALO_PRESENCA {
            self.ultima_presenca = agora;
            return true;
        }
        false
    }

    pub fn iniciar_reconexao(&mut self, agora: Instant) {
        self.plano = Some(Plano {
            tentativas: 0,
            proxima: agora + espera(0),
        });
    }

    #[must_use]
    pub fn reconectando(&self) -> Option<u32> {
        self.plano.map(|plano| plano.tentativas)
    }

    #[must_use]
    pub fn hora_de_tentar(&self, agora: Instant) -> bool {
        self.plano.is_some_and(|plano| agora >= plano.proxima)
    }

    pub fn falhou(&mut self, agora: Instant) -> u32 {
        let tentativas = self.plano.map_or(0, |plano| plano.tentativas) + 1;
        self.plano = Some(Plano {
            tentativas,
            proxima: agora + espera(tentativas),
        });
        tentativas
    }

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
