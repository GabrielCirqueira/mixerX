use dsp::{
    Compensacao, ConfigBanda, ConfiguracaoDeEsser, Decibeis, EstadoBanda, FatorQ, ForcaSupressao,
    Harmonicos, Hertz, Inclinacao, Milissegundos, ModoDeteccao, PosFiltro, Razao, RedeEletrica,
    TipoBanda,
};
use presets::{ConfigBandaEq, DeteccaoConfig, EfeitosPreset, TipoBandaConfig};

use crate::efeito::Estado;
use crate::parametros::ParametrosAtomicos;

pub mod posicao {
    pub const GANHO_ENTRADA: usize = 0;
    pub const PASSA_ALTA: usize = 1;
    pub const NOTCH: usize = 2;
    pub const SUPRESSAO_RUIDO: usize = 3;
    pub const GATE: usize = 4;
    pub const EQUALIZADOR: usize = 5;
    pub const DE_ESSER: usize = 6;
    pub const COMPRESSOR: usize = 7;
    pub const GANHO_SAIDA: usize = 8;
    pub const LIMITER: usize = 9;
    pub const QUANTIDADE: usize = 10;
}

pub const ESTADOS_PADRAO: [Estado; posicao::QUANTIDADE] = [
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ignorado,
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ativo,
    Estado::Ativo,
];

#[must_use]
pub fn estados(efeitos: &EfeitosPreset) -> [Estado; posicao::QUANTIDADE] {
    [
        Estado::Ativo,
        estado(efeitos.passa_alta.ativo),
        estado(efeitos.notch.ativo),
        estado(efeitos.supressao_ruido.ativo),
        estado(efeitos.gate.ativo),
        estado(efeitos.eq.ativo),
        estado(efeitos.de_esser.ativo),
        estado(efeitos.compressor.ativo),
        Estado::Ativo,
        Estado::Ativo,
    ]
}

#[must_use]
pub fn lookahead_gate(efeitos: &EfeitosPreset) -> Milissegundos {
    ms(efeitos.gate.lookahead_ms)
}

pub fn escrever_parametros(parametros: &ParametrosAtomicos, efeitos: &EfeitosPreset) {
    parametros
        .ganho_entrada()
        .definir(db(efeitos.ganho_entrada.ganho_db));
    parametros
        .ganho_saida()
        .definir(db(efeitos.ganho_saida.ganho_db));
    escrever_filtros(parametros, efeitos);
    let ruido = parametros.ruido();
    ruido.forca().definir(
        ForcaSupressao::try_from(efeitos.supressao_ruido.forca_db.clamp(0.0, 100.0))
            .unwrap_or(ForcaSupressao::PADRAO),
    );
    ruido
        .pos_filtro()
        .definir(if efeitos.supressao_ruido.pos_filtro {
            PosFiltro::Ligado
        } else {
            PosFiltro::Desligado
        });
    escrever_dinamica(parametros, efeitos);
    for (indice, banda) in efeitos.eq.bandas.iter().enumerate() {
        if let Some(destino) = parametros.eq().banda(indice) {
            destino.definir(banda_dsp(banda));
        }
    }
    parametros.de_esser().definir(ConfiguracaoDeEsser {
        frequencia: hz(efeitos.de_esser.frequencia_hz),
        limiar: db(efeitos.de_esser.limiar_db),
        reducao_maxima: db(efeitos.de_esser.reducao_maxima_db),
    });
    let limiter = parametros.limiter();
    limiter.teto().definir(db(efeitos.limiter.teto_db));
    limiter.release().definir(ms(efeitos.limiter.release_ms));
}

fn escrever_filtros(parametros: &ParametrosAtomicos, efeitos: &EfeitosPreset) {
    let passa_alta = parametros.passa_alta();
    passa_alta
        .frequencia()
        .definir(hz(efeitos.passa_alta.frequencia_hz));
    passa_alta
        .inclinacao()
        .definir(if efeitos.passa_alta.inclinacao_db_por_oitava == 24 {
            Inclinacao::Db24
        } else {
            Inclinacao::Db12
        });
    let notch = parametros.notch();
    notch.rede().definir(if efeitos.notch.rede_hz == 50 {
        RedeEletrica::Hz50
    } else {
        RedeEletrica::Hz60
    });
    notch.harmonicos().definir(if efeitos.notch.harmonicos {
        Harmonicos::Atenuados
    } else {
        Harmonicos::Desligados
    });
}

fn escrever_dinamica(parametros: &ParametrosAtomicos, efeitos: &EfeitosPreset) {
    let gate = parametros.gate();
    gate.limiar().definir(db(efeitos.gate.limiar_db));
    gate.atenuacao().definir(db(efeitos.gate.atenuacao_db));
    gate.ataque().definir(ms(efeitos.gate.ataque_ms));
    gate.hold().definir(ms(efeitos.gate.hold_ms));
    gate.release().definir(ms(efeitos.gate.release_ms));
    gate.lookahead().definir(lookahead_gate(efeitos));
    let compressor = parametros.compressor();
    let config = &efeitos.compressor;
    compressor.limiar().definir(db(config.limiar_db));
    compressor.razao().definir(Razao::saturada(config.razao));
    compressor.joelho().definir(db(config.joelho_db));
    compressor.ataque().definir(ms(config.ataque_ms));
    compressor.release().definir(ms(config.release_ms));
    compressor
        .ganho_compensacao()
        .definir(db(config.ganho_compensacao_db));
    compressor
        .compensacao()
        .definir(if config.compensacao_automatica {
            Compensacao::Automatica
        } else {
            Compensacao::Manual
        });
    compressor.deteccao().definir(match config.deteccao {
        DeteccaoConfig::Pico => ModoDeteccao::Pico,
        DeteccaoConfig::Rms => ModoDeteccao::Rms,
    });
}

#[must_use]
pub fn banda_dsp(banda: &ConfigBandaEq) -> ConfigBanda {
    ConfigBanda {
        estado: if banda.ativa {
            EstadoBanda::Ativa
        } else {
            EstadoBanda::Inativa
        },
        tipo: match banda.tipo {
            TipoBandaConfig::PrateleiraGraves => TipoBanda::PrateleiraGraves,
            TipoBandaConfig::Sino => TipoBanda::Sino,
            TipoBandaConfig::PrateleiraAgudos => TipoBanda::PrateleiraAgudos,
            TipoBandaConfig::PassaAlta => TipoBanda::PassaAlta,
            TipoBandaConfig::PassaBaixa => TipoBanda::PassaBaixa,
            TipoBandaConfig::Notch => TipoBanda::Notch,
        },
        frequencia: hz(banda.frequencia_hz),
        ganho: db(banda.ganho_db),
        q: FatorQ::saturado(banda.q),
    }
}

fn estado(ativo: bool) -> Estado {
    if ativo {
        Estado::Ativo
    } else {
        Estado::Ignorado
    }
}

pub(crate) fn db(valor: f32) -> Decibeis {
    let saturado = if valor.is_finite() { valor } else { 0.0 };
    Decibeis::try_from(saturado.clamp(Decibeis::MINIMO.valor(), Decibeis::MAXIMO.valor()))
        .unwrap_or(Decibeis::ZERO)
}

pub(crate) fn hz(valor: f32) -> Hertz {
    let saturado = if valor.is_finite() { valor } else { 1_000.0 };
    Hertz::try_from(saturado.clamp(1.0, 23_999.0)).unwrap_or(Hertz::LIMITE_AUDIVEL_INFERIOR)
}

pub(crate) fn ms(valor: f32) -> Milissegundos {
    let saturado = if valor.is_finite() {
        valor.max(0.0)
    } else {
        0.0
    };
    Milissegundos::try_from(saturado).unwrap_or(Milissegundos::ZERO)
}
