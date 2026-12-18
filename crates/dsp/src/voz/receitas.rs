#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TipoVoz {
    #[default]
    Nenhuma,
    Esquilo,
    Crianca,
    Grave,
    Gigante,
    Robo,
    Alienigena,
    Demonio,
    Fantasma,
    Monstro,
    Caverna,
    Estadio,
    Banheiro,
    DebaixoDagua,
    Radio,
    Telefone,
    Megafone,
    VozAguda,
    Locutor,
    Zumbi,
    Velhinho,
    Ciborgue,
    VilaoMascarado,
    Anjo,
    Inseto,
    ComFrio,
    Tonto,
    Catedral,
    EcoMontanha,
    DentroDoTubo,
    Aeroporto,
    WalkieTalkie,
    DriveThru,
    OitoBits,
    DiscoAntigo,
    Homem,
    Mulher,
}

impl TipoVoz {
    pub const TODAS: [Self; 37] = [
        Self::Nenhuma,
        Self::Esquilo,
        Self::Crianca,
        Self::Grave,
        Self::Gigante,
        Self::Robo,
        Self::Alienigena,
        Self::Demonio,
        Self::Fantasma,
        Self::Monstro,
        Self::Caverna,
        Self::Estadio,
        Self::Banheiro,
        Self::DebaixoDagua,
        Self::Radio,
        Self::Telefone,
        Self::Megafone,
        Self::VozAguda,
        Self::Locutor,
        Self::Zumbi,
        Self::Velhinho,
        Self::Ciborgue,
        Self::VilaoMascarado,
        Self::Anjo,
        Self::Inseto,
        Self::ComFrio,
        Self::Tonto,
        Self::Catedral,
        Self::EcoMontanha,
        Self::DentroDoTubo,
        Self::Aeroporto,
        Self::WalkieTalkie,
        Self::DriveThru,
        Self::OitoBits,
        Self::DiscoAntigo,
        Self::Homem,
        Self::Mulher,
    ];

    #[must_use]
    pub fn codigo(self) -> u8 {
        Self::TODAS
            .iter()
            .position(|&voz| voz == self)
            .and_then(|posicao| u8::try_from(posicao).ok())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn de_codigo(codigo: u8) -> Self {
        Self::TODAS
            .get(usize::from(codigo))
            .copied()
            .unwrap_or(Self::Nenhuma)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FiltroReceita {
    PassaAlta(f32),
    PassaBaixa(f32),
    Sino(f32, f32, f32),
    Graves(f32, f32),
    Agudos(f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Receita {
    pub semitons: f32,
    pub anel: (f32, f32),
    pub vibrato: (f32, f32),
    pub tremolo: (f32, f32),
    pub filtros: [Option<FiltroReceita>; 3],
    pub distorcao: f32,
    pub esmagar: (u32, f32),
    pub eco: (f32, f32, f32),
    pub reverb: (f32, f32, f32),
    pub ganho_db: f32,
}

impl Receita {
    pub const NEUTRA: Self = Self {
        semitons: 0.0,
        anel: (0.0, 0.0),
        vibrato: (0.0, 0.0),
        tremolo: (0.0, 0.0),
        filtros: [None, None, None],
        distorcao: 0.0,
        esmagar: (1, 24.0),
        eco: (0.0, 0.0, 0.0),
        reverb: (0.0, 0.0, 0.0),
        ganho_db: 0.0,
    };

    #[must_use]
    pub fn de(voz: TipoVoz) -> Self {
        match voz {
            TipoVoz::Nenhuma => Self::NEUTRA,
            TipoVoz::Esquilo
            | TipoVoz::Crianca
            | TipoVoz::Grave
            | TipoVoz::Gigante
            | TipoVoz::VozAguda
            | TipoVoz::Locutor
            | TipoVoz::Homem
            | TipoVoz::Mulher => tom(voz),
            TipoVoz::Robo
            | TipoVoz::Alienigena
            | TipoVoz::Demonio
            | TipoVoz::Fantasma
            | TipoVoz::Monstro => personagem(voz),
            TipoVoz::Zumbi | TipoVoz::Velhinho | TipoVoz::Ciborgue | TipoVoz::VilaoMascarado => {
                personagem_extra(voz)
            }
            TipoVoz::Anjo | TipoVoz::Inseto | TipoVoz::ComFrio | TipoVoz::Tonto => criatura(voz),
            TipoVoz::Caverna
            | TipoVoz::Estadio
            | TipoVoz::Banheiro
            | TipoVoz::DebaixoDagua
            | TipoVoz::Radio
            | TipoVoz::Telefone
            | TipoVoz::Megafone => lugar_ou_aparelho(voz),
            TipoVoz::Catedral
            | TipoVoz::EcoMontanha
            | TipoVoz::DentroDoTubo
            | TipoVoz::Aeroporto => lugar_extra(voz),
            TipoVoz::WalkieTalkie
            | TipoVoz::DriveThru
            | TipoVoz::OitoBits
            | TipoVoz::DiscoAntigo => aparelho_extra(voz),
        }
    }
}

use FiltroReceita::{Agudos, Graves, PassaAlta, PassaBaixa, Sino};

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn tom(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Esquilo => Receita {
            semitons: 9.0,
            filtros: [Some(PassaAlta(180.0)), None, None],
            ..n
        },
        TipoVoz::Crianca => Receita {
            semitons: 5.0,
            filtros: [Some(PassaAlta(150.0)), Some(Agudos(3_000.0, 3.0)), None],
            ..n
        },
        TipoVoz::Grave => Receita {
            semitons: -5.0,
            filtros: [Some(Graves(200.0, 3.0)), None, None],
            ..n
        },
        TipoVoz::Gigante => Receita {
            semitons: -9.0,
            filtros: [Some(Graves(150.0, 4.0)), Some(Agudos(4_000.0, -4.0)), None],
            reverb: (0.6, 0.5, 0.25),
            ..n
        },
        TipoVoz::VozAguda => Receita {
            semitons: 4.0,
            filtros: [Some(PassaAlta(150.0)), Some(Agudos(4_000.0, 2.0)), None],
            ..n
        },
        TipoVoz::Locutor => Receita {
            semitons: -2.0,
            filtros: [
                Some(Graves(150.0, 5.0)),
                Some(Agudos(6_000.0, 3.0)),
                Some(Sino(3_000.0, 1.0, 2.0)),
            ],
            ganho_db: -1.0,
            ..n
        },
        TipoVoz::Homem => Receita {
            semitons: -4.0,
            filtros: [
                Some(Sino(160.0, 0.7, 5.0)),
                Some(PassaBaixa(4_000.0)),
                Some(Agudos(6_000.0, -3.0)),
            ],
            ganho_db: -1.0,
            ..n
        },
        TipoVoz::Mulher => Receita {
            semitons: 5.0,
            filtros: [
                Some(PassaAlta(130.0)),
                Some(Sino(2_800.0, 1.4, 3.5)),
                Some(Agudos(5_500.0, 2.0)),
            ],
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn personagem(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Robo => Receita {
            anel: (55.0, 0.6),
            filtros: [Some(PassaAlta(200.0)), Some(Sino(1_500.0, 1.0, 4.0)), None],
            eco: (9.0, 0.7, 0.5),
            ganho_db: -2.0,
            ..n
        },
        TipoVoz::Alienigena => Receita {
            semitons: 4.0,
            anel: (420.0, 0.4),
            vibrato: (7.0, 3.0),
            reverb: (0.4, 0.2, 0.2),
            ..n
        },
        TipoVoz::Demonio => Receita {
            semitons: -11.0,
            filtros: [Some(Graves(120.0, 5.0)), None, None],
            distorcao: 6.0,
            reverb: (0.85, 0.4, 0.3),
            ganho_db: -3.0,
            ..n
        },
        TipoVoz::Fantasma => Receita {
            semitons: 2.0,
            vibrato: (4.0, 4.0),
            filtros: [Some(PassaAlta(400.0)), None, None],
            eco: (280.0, 0.35, 0.3),
            reverb: (0.95, 0.3, 0.6),
            ganho_db: 2.0,
            ..n
        },
        TipoVoz::Monstro => Receita {
            semitons: -7.0,
            tremolo: (28.0, 0.5),
            filtros: [Some(Graves(180.0, 4.0)), None, None],
            distorcao: 10.0,
            ganho_db: -4.0,
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn lugar_ou_aparelho(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Caverna => Receita {
            eco: (320.0, 0.5, 0.45),
            reverb: (0.85, 0.6, 0.35),
            ..n
        },
        TipoVoz::Estadio => Receita {
            eco: (170.0, 0.3, 0.25),
            reverb: (1.0, 0.2, 0.5),
            ..n
        },
        TipoVoz::Banheiro => Receita {
            filtros: [Some(Sino(1_200.0, 1.5, 3.0)), None, None],
            reverb: (0.35, 0.0, 0.45),
            ..n
        },
        TipoVoz::DebaixoDagua => Receita {
            vibrato: (5.0, 5.0),
            filtros: [Some(PassaBaixa(600.0)), Some(Graves(200.0, 4.0)), None],
            reverb: (0.6, 0.9, 0.3),
            ganho_db: 4.0,
            ..n
        },
        TipoVoz::Radio => Receita {
            filtros: [
                Some(PassaAlta(450.0)),
                Some(PassaBaixa(3_500.0)),
                Some(Sino(1_800.0, 1.0, 4.0)),
            ],
            distorcao: 3.0,
            ganho_db: 2.0,
            ..n
        },
        TipoVoz::Telefone => Receita {
            filtros: [Some(PassaAlta(350.0)), Some(PassaBaixa(3_200.0)), None],
            esmagar: (6, 8.0),
            ganho_db: 3.0,
            ..n
        },
        TipoVoz::Megafone => Receita {
            filtros: [
                Some(PassaAlta(700.0)),
                Some(PassaBaixa(4_500.0)),
                Some(Sino(2_200.0, 1.2, 8.0)),
            ],
            distorcao: 14.0,
            ganho_db: -2.0,
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn personagem_extra(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Zumbi => Receita {
            semitons: -4.0,
            tremolo: (3.0, 0.4),
            filtros: [Some(PassaBaixa(2_500.0)), Some(Graves(200.0, 3.0)), None],
            distorcao: 4.0,
            reverb: (0.5, 0.5, 0.2),
            ganho_db: -2.0,
            ..n
        },
        TipoVoz::Velhinho => Receita {
            semitons: -1.0,
            vibrato: (6.0, 1.2),
            tremolo: (6.0, 0.25),
            filtros: [Some(PassaAlta(250.0)), Some(Sino(2_500.0, 1.0, 3.0)), None],
            ..n
        },
        TipoVoz::Ciborgue => Receita {
            semitons: -2.0,
            anel: (30.0, 0.5),
            filtros: [Some(Sino(2_000.0, 2.0, 5.0)), None, None],
            eco: (4.0, 0.8, 0.5),
            ganho_db: -2.0,
            ..n
        },
        TipoVoz::VilaoMascarado => Receita {
            semitons: -5.0,
            filtros: [
                Some(PassaBaixa(3_500.0)),
                Some(Sino(500.0, 1.5, 5.0)),
                Some(Graves(120.0, 4.0)),
            ],
            distorcao: 2.0,
            eco: (12.0, 0.4, 0.3),
            reverb: (0.3, 0.5, 0.15),
            ganho_db: -2.0,
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn criatura(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Anjo => Receita {
            semitons: 3.0,
            filtros: [Some(PassaAlta(300.0)), Some(Agudos(5_000.0, 4.0)), None],
            eco: (220.0, 0.4, 0.3),
            reverb: (0.98, 0.2, 0.6),
            ..n
        },
        TipoVoz::Inseto => Receita {
            semitons: 12.0,
            anel: (180.0, 0.5),
            vibrato: (12.0, 0.5),
            filtros: [Some(PassaAlta(500.0)), None, None],
            ..n
        },
        TipoVoz::ComFrio => Receita {
            vibrato: (9.0, 1.0),
            tremolo: (9.0, 0.6),
            ..n
        },
        TipoVoz::Tonto => Receita {
            vibrato: (0.8, 8.0),
            reverb: (0.5, 0.3, 0.2),
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn lugar_extra(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::Catedral => Receita {
            eco: (90.0, 0.2, 0.15),
            reverb: (1.0, 0.1, 0.7),
            ..n
        },
        TipoVoz::EcoMontanha => Receita {
            filtros: [Some(PassaAlta(150.0)), None, None],
            eco: (550.0, 0.6, 0.6),
            reverb: (0.4, 0.6, 0.15),
            ..n
        },
        TipoVoz::DentroDoTubo => Receita {
            filtros: [Some(Sino(900.0, 4.0, 8.0)), Some(PassaAlta(200.0)), None],
            eco: (3.0, 0.75, 0.6),
            ganho_db: -3.0,
            ..n
        },
        TipoVoz::Aeroporto => Receita {
            filtros: [
                Some(PassaAlta(400.0)),
                Some(PassaBaixa(5_000.0)),
                Some(Sino(2_000.0, 1.0, 4.0)),
            ],
            eco: (250.0, 0.3, 0.25),
            reverb: (0.9, 0.3, 0.45),
            ..n
        },
        _ => n,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "só recebe vozes do próprio grupo (ver `Receita::de`)"
)]
fn aparelho_extra(voz: TipoVoz) -> Receita {
    let n = Receita::NEUTRA;
    match voz {
        TipoVoz::WalkieTalkie => Receita {
            filtros: [
                Some(PassaAlta(600.0)),
                Some(PassaBaixa(2_800.0)),
                Some(Sino(1_500.0, 1.5, 5.0)),
            ],
            distorcao: 6.0,
            esmagar: (3, 7.0),
            ganho_db: 1.0,
            ..n
        },
        TipoVoz::DriveThru => Receita {
            filtros: [Some(PassaAlta(500.0)), Some(PassaBaixa(2_500.0)), None],
            distorcao: 10.0,
            esmagar: (4, 6.0),
            ganho_db: -1.0,
            ..n
        },
        TipoVoz::OitoBits => Receita {
            semitons: 3.0,
            filtros: [Some(PassaAlta(200.0)), None, None],
            esmagar: (6, 4.0),
            ganho_db: -2.0,
            ..n
        },
        TipoVoz::DiscoAntigo => Receita {
            vibrato: (0.6, 0.8),
            filtros: [
                Some(PassaAlta(150.0)),
                Some(PassaBaixa(5_000.0)),
                Some(Sino(1_200.0, 0.8, 2.0)),
            ],
            distorcao: 2.0,
            ..n
        },
        _ => n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codigo_vai_e_volta_para_todas_as_vozes() {
        for voz in TipoVoz::TODAS {
            assert_eq!(TipoVoz::de_codigo(voz.codigo()), voz);
        }
        assert_eq!(TipoVoz::de_codigo(200), TipoVoz::Nenhuma);
    }

    #[test]
    fn as_vozes_antigas_mantem_o_codigo() {
        assert_eq!(TipoVoz::Megafone.codigo(), 16);
        assert_eq!(TipoVoz::VozAguda.codigo(), 17);
        assert_eq!(TipoVoz::DiscoAntigo.codigo(), 34);
        assert_eq!(TipoVoz::Homem.codigo(), 35);
        assert_eq!(TipoVoz::Mulher.codigo(), 36);
    }

    #[test]
    fn toda_voz_tem_receita_diferente_da_neutra() {
        for voz in TipoVoz::TODAS.into_iter().skip(1) {
            assert_ne!(Receita::de(voz), Receita::NEUTRA, "{voz:?}");
        }
    }
}
