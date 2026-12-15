use dsp::{e_finito, sanear, Amostras, TaxaAmostragem};

use crate::efeito::{Bypass, Efeito, Estado};
use crate::telemetria::ReducaoGanho;

pub const BLOCOS_BYPASS_FORCADO: u32 = 50;

#[derive(Debug)]
struct Estagio {
    efeito: Efeito,
    estado: Estado,
    bloqueio_restante: u32,
    mistura: f32,
    compensacao: LinhaAtraso,
}

#[derive(Debug, Default)]
struct LinhaAtraso {
    amostras: Vec<f32>,
    posicao: usize,
}

impl LinhaAtraso {
    fn atrasar(&mut self, entrada: &[f32], saida: &mut [f32]) {
        if self.amostras.is_empty() {
            saida.copy_from_slice(entrada);
            return;
        }
        for (destino, &amostra) in saida.iter_mut().zip(entrada) {
            *destino = self.amostras[self.posicao];
            self.amostras[self.posicao] = amostra;
            self.posicao = (self.posicao + 1) % self.amostras.len();
        }
    }

    fn resetar(&mut self) {
        self.amostras.fill(0.0);
        self.posicao = 0;
    }
}

#[derive(Debug, Default)]
pub struct CadeiaMontada {
    estagios: Vec<Estagio>,
}

impl CadeiaMontada {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn com(mut self, efeito: Efeito, estado: Estado) -> Self {
        self.estagios.push(Estagio {
            efeito,
            mistura: peso(estado == Estado::Ativo),
            estado,
            bloqueio_restante: 0,
            compensacao: LinhaAtraso::default(),
        });
        self
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.estagios.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.estagios.is_empty()
    }

    #[must_use]
    pub fn obrigatorios(&self) -> Vec<bool> {
        self.estagios
            .iter()
            .map(|estagio| estagio.efeito.e_obrigatorio())
            .collect()
    }

    #[must_use]
    pub fn preparar(mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) -> CadeiaPreparada {
        for estagio in &mut self.estagios {
            estagio.efeito.preparar(taxa, bloco_maximo);
            estagio.compensacao = LinhaAtraso {
                amostras: vec![0.0; estagio.efeito.latencia().valor()],
                posicao: 0,
            };
        }
        CadeiaPreparada {
            estagios: self.estagios,
            entrada: vec![0.0; bloco_maximo.valor()],
            atrasada: vec![0.0; bloco_maximo.valor()],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RelatorioBloco {
    pub isolados: u32,
    pub com_bypass_forcado: bool,
}

#[derive(Debug, Default)]
pub struct CadeiaPreparada {
    estagios: Vec<Estagio>,
    entrada: Vec<f32>,
    atrasada: Vec<f32>,
}

impl CadeiaPreparada {
    pub fn processar(&mut self, bloco: &mut [f32], bypass: Bypass) -> RelatorioBloco {
        let mut relatorio = RelatorioBloco::default();
        let (Some(entrada), Some(atrasada)) = (
            self.entrada.get_mut(..bloco.len()),
            self.atrasada.get_mut(..bloco.len()),
        ) else {
            for estagio in &mut self.estagios {
                if deve_processar(estagio, bypass) && estagio.bloqueio_restante == 0 {
                    estagio.efeito.processar(bloco);
                    sanear(bloco);
                }
            }
            return relatorio;
        };
        for estagio in &mut self.estagios {
            relatorio.com_bypass_forcado |= estagio.bloqueio_restante > 0;
            entrada.copy_from_slice(bloco);
            estagio.compensacao.atrasar(entrada, atrasada);
            if estagio.bloqueio_restante > 0 {
                estagio.bloqueio_restante -= 1;
                bloco.copy_from_slice(atrasada);
                estagio.mistura = 0.0;
                continue;
            }
            estagio.efeito.processar(bloco);
            if !e_finito(bloco) {
                bloco.copy_from_slice(atrasada);
                estagio.efeito.resetar();
                estagio.bloqueio_restante = BLOCOS_BYPASS_FORCADO;
                estagio.mistura = 0.0;
                relatorio.isolados += 1;
                continue;
            }
            let alvo = peso(deve_processar(estagio, bypass));
            misturar(bloco, atrasada, estagio.mistura, alvo);
            estagio.mistura = alvo;
        }
        relatorio
    }

    pub fn registrar_medidas(&self, reducao: &mut ReducaoGanho) -> bool {
        *reducao = ReducaoGanho::default();
        let mut voz = None;
        for estagio in self
            .estagios
            .iter()
            .filter(|estagio| estagio.estado == Estado::Ativo)
        {
            estagio.efeito.registrar_reducao(reducao);
            if let Some(ativa) = estagio.efeito.voz_ativa() {
                voz = Some(voz.unwrap_or(false) || ativa);
            }
        }
        voz.unwrap_or(true)
    }

    pub fn resetar(&mut self) {
        for estagio in &mut self.estagios {
            estagio.efeito.resetar();
            estagio.compensacao.resetar();
            estagio.bloqueio_restante = 0;
            estagio.mistura = peso(estagio.estado == Estado::Ativo);
        }
    }

    pub fn definir_estado(&mut self, indice: usize, estado: Estado) -> bool {
        let Some(estagio) = self.estagios.get_mut(indice) else {
            return false;
        };
        estagio.estado = estado;
        true
    }

    #[must_use]
    pub fn latencia(&self) -> Amostras {
        let total = self
            .estagios
            .iter()
            .map(|estagio| estagio.compensacao.amostras.len())
            .sum();
        Amostras::new(total)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.estagios.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.estagios.is_empty()
    }
}

fn deve_processar(estagio: &Estagio, bypass: Bypass) -> bool {
    if bypass == Bypass::Ligado && !estagio.efeito.e_obrigatorio() {
        return false;
    }
    estagio.estado == Estado::Ativo
}

fn peso(ativo: bool) -> f32 {
    if ativo {
        1.0
    } else {
        0.0
    }
}

fn misturar(bloco: &mut [f32], atrasada: &[f32], inicio: f32, fim: f32) {
    if inicio.to_bits() == fim.to_bits() {
        if fim < 0.5 {
            bloco.copy_from_slice(atrasada);
        }
        return;
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "blocos de até alguns milhares de amostras"
    )]
    let total = bloco.len() as f32;
    for (indice, (amostra, &seca)) in bloco.iter_mut().zip(atrasada).enumerate() {
        #[allow(
            clippy::cast_precision_loss,
            reason = "índice dentro do bloco, exato em f32"
        )]
        let fracao = (indice + 1) as f32 / total;
        let peso = inicio + (fim - inicio) * fracao;
        *amostra = seca + (*amostra - seca) * peso;
    }
}
