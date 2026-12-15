//! Cadeia estéreo dos fones: volume extra, tom, EQ, compressor, estourado, espacial e limiter.

use dsp::saida::{
    ClarezaAgudos, CompressorEstereo, ConfigCompressorEstereo, CorteSubGrave, EqualizadorSaida,
    EspacialEstereo, Estourado, GanhoEstereo, LimiterEstereo, ModoEstourado, ReforcoGraves,
};
use dsp::{Amostras, Razao, TaxaAmostragem};
use presets::{EfeitosSaida, ModoEstouradoConfig};

use crate::montagem::{banda_dsp, db, hz, ms};

const PERCENTUAL_PARA_UNITARIO: f32 = 0.01;

/// Quais efeitos estão ligados no bloco atual.
#[allow(
    clippy::struct_excessive_bools,
    reason = "um interruptor independente por efeito da cadeia"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Ligados {
    graves: bool,
    agudos: bool,
    equalizador: bool,
    compressor: bool,
    estourado: bool,
    espacial: bool,
    limiter: bool,
}

impl Ligados {
    fn de(efeitos: &EfeitosSaida) -> Self {
        Self {
            graves: efeitos.graves.ativo,
            agudos: efeitos.agudos.ativo,
            equalizador: efeitos.eq.ativo,
            compressor: efeitos.compressor.ativo,
            estourado: efeitos.estourado.ativo,
            espacial: efeitos.espacial.ativo,
            limiter: efeitos.limiter.ativo,
        }
    }
}

/// Processadores estéreo do áudio dos fones, na ordem em que o som passa por eles.
#[derive(Debug)]
pub struct CadeiaSaida {
    volume_extra: GanhoEstereo,
    graves: ReforcoGraves,
    equalizador: EqualizadorSaida,
    agudos: ClarezaAgudos,
    compressor: CompressorEstereo,
    estourado: Estourado,
    espacial: EspacialEstereo,
    volume_mestre: GanhoEstereo,
    limiter: LimiterEstereo,
    ligados: Ligados,
    contornar: bool,
}

impl CadeiaSaida {
    /// Cria a cadeia já preparada para a taxa de amostragem dos fones.
    #[must_use]
    pub fn new(taxa: TaxaAmostragem, bloco_maximo: Amostras) -> Self {
        let mut cadeia = Self {
            volume_extra: GanhoEstereo::volume_extra(),
            graves: ReforcoGraves::new(),
            equalizador: EqualizadorSaida::default(),
            agudos: ClarezaAgudos::new(),
            compressor: CompressorEstereo::default(),
            estourado: Estourado::new(),
            espacial: EspacialEstereo::new(),
            volume_mestre: GanhoEstereo::volume_mestre(),
            limiter: LimiterEstereo::new(),
            ligados: Ligados::default(),
            contornar: false,
        };
        cadeia.volume_extra.preparar(taxa, bloco_maximo);
        cadeia.graves.preparar(taxa, bloco_maximo);
        cadeia.equalizador.preparar(taxa, bloco_maximo);
        cadeia.agudos.preparar(taxa, bloco_maximo);
        cadeia.compressor.preparar(taxa, bloco_maximo);
        cadeia.estourado.preparar(taxa, bloco_maximo);
        cadeia.espacial.preparar(taxa, bloco_maximo);
        cadeia.volume_mestre.preparar(taxa, bloco_maximo);
        cadeia.limiter.preparar(taxa, bloco_maximo);
        cadeia.aplicar(&EfeitosSaida::default(), false);
        cadeia
    }

    /// Passa os valores de um perfil para os processadores, sem alocar.
    pub fn aplicar(&mut self, efeitos: &EfeitosSaida, contornar: bool) {
        self.contornar = contornar;
        self.volume_extra
            .definir_ganho(db(efeitos.volume_extra.ganho_db));
        self.volume_mestre
            .definir_ganho(db(efeitos.volume_mestre.ganho_db));
        self.graves.configurar(
            db(efeitos.graves.ganho_db),
            hz(efeitos.graves.frequencia_hz),
            efeitos.graves.pegada_pct * PERCENTUAL_PARA_UNITARIO,
            if efeitos.graves.corte_sub_grave {
                CorteSubGrave::Ligado
            } else {
                CorteSubGrave::Desligado
            },
        );
        self.agudos.configurar(
            db(efeitos.agudos.ganho_db),
            hz(efeitos.agudos.frequencia_hz),
        );
        for (indice, banda) in efeitos.eq.bandas.iter().enumerate() {
            self.equalizador.definir_banda(indice, banda_dsp(banda));
        }
        self.compressor.configurar(ConfigCompressorEstereo {
            limiar: db(efeitos.compressor.limiar_db),
            razao: Razao::saturada(efeitos.compressor.razao),
            ataque: ms(efeitos.compressor.ataque_ms),
            release: ms(efeitos.compressor.release_ms),
            compensacao: db(efeitos.compressor.compensacao_db),
        });
        self.estourado.configurar(
            match efeitos.estourado.modo {
                ModoEstouradoConfig::Quente => ModoEstourado::Quente,
                ModoEstouradoConfig::Agressivo => ModoEstourado::Agressivo,
            },
            db(efeitos.estourado.drive_db),
            efeitos.estourado.mistura_pct * PERCENTUAL_PARA_UNITARIO,
            db(efeitos.estourado.teto_db),
        );
        self.espacial.configurar(
            efeitos.espacial.largura_pct * PERCENTUAL_PARA_UNITARIO,
            efeitos.espacial.balanco_pct * PERCENTUAL_PARA_UNITARIO,
        );
        self.limiter
            .configurar(db(efeitos.limiter.teto_db), ms(efeitos.limiter.release_ms));
        self.religar(Ligados::de(efeitos));
    }

    fn religar(&mut self, novos: Ligados) {
        let antes = self.ligados;
        if novos.graves && !antes.graves {
            self.graves.resetar();
        }
        if novos.agudos && !antes.agudos {
            self.agudos.resetar();
        }
        if novos.equalizador && !antes.equalizador {
            self.equalizador.resetar();
        }
        if novos.compressor && !antes.compressor {
            self.compressor.resetar();
        }
        if novos.estourado && !antes.estourado {
            self.estourado.resetar();
        }
        if novos.espacial && !antes.espacial {
            self.espacial.resetar();
        }
        if novos.limiter && !antes.limiter {
            self.limiter.resetar();
        }
        self.ligados = novos;
    }

    /// Processa um bloco estéreo no lugar. Não aloca nem trava.
    pub fn processar(&mut self, esquerda: &mut [f32], direita: &mut [f32]) {
        if self.contornar {
            return;
        }
        self.volume_extra.processar(esquerda, direita);
        if self.ligados.graves {
            self.graves.processar(esquerda, direita);
        }
        if self.ligados.equalizador {
            self.equalizador.processar(esquerda, direita);
        }
        if self.ligados.agudos {
            self.agudos.processar(esquerda, direita);
        }
        if self.ligados.compressor {
            self.compressor.processar(esquerda, direita);
        }
        if self.ligados.estourado {
            self.estourado.processar(esquerda, direita);
        }
        if self.ligados.espacial {
            self.espacial.processar(esquerda, direita);
        }
        self.volume_mestre.processar(esquerda, direita);
        if self.ligados.limiter {
            self.limiter.processar(esquerda, direita);
        }
    }

    /// Redução de ganho do compressor no último bloco, em dB (0 ou negativo).
    #[must_use]
    pub fn reducao_compressor_db(&self) -> f32 {
        if self.ligados.compressor && !self.contornar {
            self.compressor.reducao_db().valor()
        } else {
            0.0
        }
    }

    /// Redução de ganho do limiter no último bloco, em dB (0 ou negativo).
    #[must_use]
    pub fn reducao_limiter_db(&self) -> f32 {
        if self.ligados.limiter && !self.contornar {
            self.limiter.reducao_db().valor()
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use dsp::testes::seno;
    use dsp::{rms, Decibeis};

    use super::*;

    const TAXA: TaxaAmostragem = TaxaAmostragem::HZ_48000;

    fn cadeia() -> CadeiaSaida {
        CadeiaSaida::new(TAXA, Amostras::new(480))
    }

    fn nivel_db(bloco: &[f32]) -> f32 {
        Decibeis::from_linear(dsp::GanhoLinear::try_from(rms(bloco)).unwrap()).valor()
    }

    fn rodar(cadeia: &mut CadeiaSaida, entrada: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let mut esquerda = entrada.to_vec();
        let mut direita = entrada.to_vec();
        for (e, d) in esquerda.chunks_mut(480).zip(direita.chunks_mut(480)) {
            cadeia.processar(e, d);
        }
        (esquerda, direita)
    }

    #[test]
    fn perfil_padrao_deixa_o_som_praticamente_intacto() {
        let mut cadeia = cadeia();
        let entrada = seno(1_000.0, 0.25, TAXA, 9_600);
        let (esquerda, direita) = rodar(&mut cadeia, &entrada);
        let diferenca = (nivel_db(&esquerda[4_800..]) - nivel_db(&entrada[4_800..])).abs();
        assert!(diferenca < 0.5, "{diferenca} dB");
        assert!((nivel_db(&esquerda[4_800..]) - nivel_db(&direita[4_800..])).abs() < 0.01);
    }

    #[test]
    fn volume_extra_de_12_db_sobe_o_nivel_e_o_limiter_segura_o_teto() {
        let mut cadeia = cadeia();
        let mut efeitos = EfeitosSaida::default();
        efeitos.volume_extra.ganho_db = 12.0;
        cadeia.aplicar(&efeitos, false);
        let entrada = seno(1_000.0, 0.25, TAXA, 9_600);
        let (esquerda, _) = rodar(&mut cadeia, &entrada);
        let ganho = nivel_db(&esquerda[4_800..]) - nivel_db(&entrada[4_800..]);
        assert!((ganho - 12.0).abs() < 1.0, "{ganho} dB");
        let teto = Decibeis::try_from(efeitos.limiter.teto_db)
            .unwrap()
            .to_linear()
            .valor();
        assert!(esquerda.iter().all(|a| a.abs() <= teto + 1.0e-4));
    }

    #[test]
    fn contornar_devolve_o_sinal_original() {
        let mut cadeia = cadeia();
        let mut efeitos = EfeitosSaida::default();
        efeitos.volume_extra.ganho_db = 20.0;
        cadeia.aplicar(&efeitos, true);
        let entrada = seno(500.0, 0.2, TAXA, 960);
        let (esquerda, _) = rodar(&mut cadeia, &entrada);
        assert_eq!(esquerda, entrada);
    }

    #[test]
    fn entrada_com_nan_sai_sempre_finita() {
        let mut cadeia = cadeia();
        let mut efeitos = EfeitosSaida::default();
        efeitos.estourado.ativo = true;
        efeitos.compressor.ativo = true;
        cadeia.aplicar(&efeitos, false);
        let mut esquerda = vec![f32::NAN; 480];
        let mut direita = vec![f32::INFINITY; 480];
        cadeia.processar(&mut esquerda, &mut direita);
        assert!(esquerda.iter().chain(&direita).all(|a| a.is_finite()));
    }
}
