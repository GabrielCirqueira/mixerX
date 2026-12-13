//! Cadeia de efeitos com *typestate*: só a cadeia preparada pode processar.
//!
//! [`CadeiaMontada`] é construída na thread de controle; [`CadeiaMontada::preparar`]
//! aloca tudo e devolve a [`CadeiaPreparada`], que viaja pela fila até a thread de áudio.

use dsp::{e_finito, sanear, Amostras, TaxaAmostragem};

use crate::efeito::{Bypass, Efeito, Estado};
use crate::telemetria::ReducaoGanho;

/// Blocos em que um efeito que produziu `NaN`/infinito fica em bypass forçado (0,5 s).
pub const BLOCOS_BYPASS_FORCADO: u32 = 50;

/// Um efeito e seu estado dentro da cadeia.
#[derive(Debug)]
struct Estagio {
    efeito: Efeito,
    estado: Estado,
    bloqueio_restante: u32,
}

/// Cadeia em montagem (thread de controle). Não processa áudio.
#[derive(Debug, Default)]
pub struct CadeiaMontada {
    estagios: Vec<Estagio>,
}

impl CadeiaMontada {
    /// Cria uma cadeia vazia.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Acrescenta um efeito no fim da cadeia.
    #[must_use]
    pub fn com(mut self, efeito: Efeito, estado: Estado) -> Self {
        self.estagios.push(Estagio {
            efeito,
            estado,
            bloqueio_restante: 0,
        });
        self
    }

    /// Quantidade de efeitos.
    #[must_use]
    pub fn len(&self) -> usize {
        self.estagios.len()
    }

    /// Indica se a cadeia não tem efeitos.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.estagios.is_empty()
    }

    /// Posições dos efeitos obrigatórios (que a interface não pode desligar).
    #[must_use]
    pub fn obrigatorios(&self) -> Vec<bool> {
        self.estagios
            .iter()
            .map(|estagio| estagio.efeito.e_obrigatorio())
            .collect()
    }

    /// Prepara todos os efeitos e o buffer de reserva. Consome a cadeia montada.
    #[must_use]
    pub fn preparar(mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) -> CadeiaPreparada {
        for estagio in &mut self.estagios {
            estagio.efeito.preparar(taxa, bloco_maximo);
        }
        CadeiaPreparada {
            estagios: self.estagios,
            reserva: vec![0.0; bloco_maximo.valor()],
        }
    }
}

/// O que aconteceu na cadeia durante um bloco.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RelatorioBloco {
    /// Efeitos que produziram `NaN`/infinito neste bloco e foram isolados.
    pub isolados: u32,
    /// Se algum efeito estava em bypass forçado neste bloco.
    pub com_bypass_forcado: bool,
}

/// Cadeia pronta para a thread de áudio.
#[derive(Debug, Default)]
pub struct CadeiaPreparada {
    estagios: Vec<Estagio>,
    reserva: Vec<f32>,
}

impl CadeiaPreparada {
    /// Processa o bloco por todos os efeitos ativos e relata isolamentos e bypass forçado.
    ///
    /// Se um efeito produzir `NaN` ou infinito, o bloco volta ao que era antes dele (ou é
    /// saneado, se maior que o bloco máximo), o efeito é resetado e fica em bypass por
    /// [`BLOCOS_BYPASS_FORCADO`] blocos. O resto da cadeia continua.
    pub fn processar(&mut self, bloco: &mut [f32], bypass: Bypass) -> RelatorioBloco {
        let mut relatorio = RelatorioBloco::default();
        for estagio in &mut self.estagios {
            relatorio.com_bypass_forcado |= estagio.bloqueio_restante > 0;
            if !deve_processar(estagio, bypass) {
                continue;
            }
            let reserva = self.reserva.get_mut(..bloco.len());
            let copia = reserva.map(|reserva| {
                reserva.copy_from_slice(bloco);
                &*reserva
            });
            estagio.efeito.processar(bloco);
            if e_finito(bloco) {
                continue;
            }
            match copia {
                Some(original) => bloco.copy_from_slice(original),
                None => {
                    sanear(bloco);
                }
            }
            estagio.efeito.resetar();
            estagio.bloqueio_restante = BLOCOS_BYPASS_FORCADO;
            relatorio.isolados += 1;
        }
        relatorio
    }

    /// Escreve a redução de ganho dos efeitos ativos; devolve se algum detector indica voz.
    ///
    /// Sem detector de voz na cadeia (sem gate), considera que há voz sempre.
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

    /// Zera o estado de todos os efeitos e encerra bloqueios.
    pub fn resetar(&mut self) {
        for estagio in &mut self.estagios {
            estagio.efeito.resetar();
            estagio.bloqueio_restante = 0;
        }
    }

    /// Ativa ou ignora o efeito na posição `indice`; devolve `false` se ela não existir.
    pub fn definir_estado(&mut self, indice: usize, estado: Estado) -> bool {
        let Some(estagio) = self.estagios.get_mut(indice) else {
            return false;
        };
        estagio.estado = estado;
        true
    }

    /// Soma das latências dos efeitos ativos.
    #[must_use]
    pub fn latencia(&self) -> Amostras {
        let total = self
            .estagios
            .iter()
            .filter(|estagio| estagio.estado == Estado::Ativo)
            .map(|estagio| estagio.efeito.latencia().valor())
            .sum();
        Amostras::new(total)
    }

    /// Quantidade de efeitos.
    #[must_use]
    pub fn len(&self) -> usize {
        self.estagios.len()
    }

    /// Indica se a cadeia não tem efeitos.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.estagios.is_empty()
    }
}

/// Decide se o estágio roda neste bloco e conta o bypass forçado.
fn deve_processar(estagio: &mut Estagio, bypass: Bypass) -> bool {
    if bypass == Bypass::Ligado && !estagio.efeito.e_obrigatorio() {
        return false;
    }
    if estagio.estado == Estado::Ignorado {
        return false;
    }
    if estagio.bloqueio_restante > 0 {
        estagio.bloqueio_restante -= 1;
        return false;
    }
    true
}
