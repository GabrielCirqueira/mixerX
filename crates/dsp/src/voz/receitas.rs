//! As vozes prontas: cada uma é uma receita de tom, modulação, filtros e ambiente.

/// Voz escolhida. `Nenhuma` deixa a voz tratada passar intacta (custo zero).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TipoVoz {
    /// Sem efeito de voz.
    #[default]
    Nenhuma,
    /// Bem aguda e rápida.
    Esquilo,
    /// Aguda e leve.
    Crianca,
    /// Mais grave e encorpada.
    Grave,
    /// Muito grave, com um pouco de sala.
    Gigante,
    /// Metálica e monótona.
    Robo,
    /// Aguda, ondulando, com modulação estranha.
    Alienigena,
    /// Muito grave, distorcida, com eco de catedral.
    Demonio,
    /// Etérea, distante, com muita reverberação.
    Fantasma,
    /// Grave, rasgada e com tremor.
    Monstro,
    /// Eco que volta várias vezes.
    Caverna,
    /// Sala enorme.
    Estadio,
    /// Sala pequena e azulejada.
    Banheiro,
    /// Abafada e ondulando.
    DebaixoDagua,
    /// Rádio AM antigo.
    Radio,
    /// Ligação telefônica.
    Telefone,
    /// Megafone distorcido.
    Megafone,
}

impl TipoVoz {
    /// Todas as vozes, na ordem da interface.
    pub const TODAS: [Self; 17] = [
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
    ];

    /// Código estável (para atômicos e arquivos).
    #[must_use]
    pub fn codigo(self) -> u8 {
        Self::TODAS
            .iter()
            .position(|&voz| voz == self)
            .and_then(|posicao| u8::try_from(posicao).ok())
            .unwrap_or(0)
    }

    /// Voz pelo código; desconhecido = `Nenhuma`.
    #[must_use]
    pub fn de_codigo(codigo: u8) -> Self {
        Self::TODAS
            .get(usize::from(codigo))
            .copied()
            .unwrap_or(Self::Nenhuma)
    }
}

/// Um filtro da receita (frequências em Hz).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FiltroReceita {
    /// Corta abaixo.
    PassaAlta(f32),
    /// Corta acima.
    PassaBaixa(f32),
    /// Realça ou corta (frequência, Q, ganho em dB).
    Sino(f32, f32, f32),
    /// Prateleira de graves (frequência, ganho em dB).
    Graves(f32, f32),
    /// Prateleira de agudos (frequência, ganho em dB).
    Agudos(f32, f32),
}

/// Receita de uma voz, na intensidade máxima.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Receita {
    /// Mudança de tom em semitons.
    pub semitons: f32,
    /// Modulação em anel: frequência (Hz) e mistura (0 a 1).
    pub anel: (f32, f32),
    /// Vibrato: velocidade (Hz) e profundidade (ms).
    pub vibrato: (f32, f32),
    /// Tremolo: velocidade (Hz) e profundidade (0 a 1).
    pub tremolo: (f32, f32),
    /// Até 3 filtros em série.
    pub filtros: [Option<FiltroReceita>; 3],
    /// Distorção (0 = nenhuma; 1 a 30 = quanto rasga).
    pub distorcao: f32,
    /// *Bitcrusher*: amostras retidas (1 = nenhum) e bits (24 = nenhum).
    pub esmagar: (u32, f32),
    /// Eco: atraso (ms), realimentação e mistura.
    pub eco: (f32, f32, f32),
    /// Reverberação: sala (0 a 1), amortecimento (0 a 1) e mistura.
    pub reverb: (f32, f32, f32),
    /// Ganho de compensação, em dB.
    pub ganho_db: f32,
}

impl Receita {
    /// Receita neutra (voz natural).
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

    /// A receita de cada voz.
    #[must_use]
    pub fn de(voz: TipoVoz) -> Self {
        match voz {
            TipoVoz::Nenhuma => Self::NEUTRA,
            TipoVoz::Esquilo | TipoVoz::Crianca | TipoVoz::Grave | TipoVoz::Gigante => tom(voz),
            TipoVoz::Robo
            | TipoVoz::Alienigena
            | TipoVoz::Demonio
            | TipoVoz::Fantasma
            | TipoVoz::Monstro => personagem(voz),
            TipoVoz::Caverna
            | TipoVoz::Estadio
            | TipoVoz::Banheiro
            | TipoVoz::DebaixoDagua
            | TipoVoz::Radio
            | TipoVoz::Telefone
            | TipoVoz::Megafone => lugar_ou_aparelho(voz),
        }
    }
}

use FiltroReceita::{Agudos, Graves, PassaAlta, PassaBaixa, Sino};

/// Vozes que só mudam o tom (e um pouco o timbre).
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
        _ => n,
    }
}

/// Personagens: tom, modulação e distorção.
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

/// Lugares (eco e sala) e aparelhos (filtros e sujeira).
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
}
