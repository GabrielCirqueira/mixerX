//! Cadeia de efeitos com *typestate*: só a cadeia preparada pode processar.
//!
//! [`CadeiaMontada`] é construída na thread de controle; [`CadeiaMontada::preparar`]
//! aloca tudo e devolve a [`CadeiaPreparada`], que viaja pela fila até a thread de áudio.
//!
//! **Latência constante:** um efeito ignorado (ou no bypass geral) continua processando num
//! rascunho, para o estado ficar "quente", e o bloco recebe a entrada atrasada pela latência
//! dele. Assim a latência da cadeia não muda ao ligar ou desligar efeitos, e a troca é um
//! *crossfade* linear de um bloco entre as duas saídas (sem estalo e sem salto no tempo).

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
    /// Peso da saída do efeito no bloco anterior (1 = processado, 0 = entrada atrasada).
    mistura: f32,
    compensacao: LinhaAtraso,
}

/// Atraso fixo, em anel, do tamanho da latência do efeito.
#[derive(Debug, Default)]
struct LinhaAtraso {
    amostras: Vec<f32>,
    posicao: usize,
}

impl LinhaAtraso {
    /// Escreve em `saida` a `entrada` atrasada (mesmo tamanho).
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
            mistura: peso(estado == Estado::Ativo),
            estado,
            bloqueio_restante: 0,
            compensacao: LinhaAtraso::default(),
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
    /// Cópia da entrada de cada estágio.
    entrada: Vec<f32>,
    /// Entrada do estágio atrasada pela latência dele (a saída "ignorada").
    atrasada: Vec<f32>,
}

impl CadeiaPreparada {
    /// Processa o bloco por todos os efeitos e relata isolamentos e bypass forçado.
    ///
    /// Se um efeito produzir `NaN` ou infinito, o bloco recebe a entrada atrasada (ou é
    /// saneado, se maior que o bloco máximo), o efeito é resetado e fica em bypass por
    /// [`BLOCOS_BYPASS_FORCADO`] blocos. O resto da cadeia continua.
    pub fn processar(&mut self, bloco: &mut [f32], bypass: Bypass) -> RelatorioBloco {
        let mut relatorio = RelatorioBloco::default();
        let (Some(entrada), Some(atrasada)) = (
            self.entrada.get_mut(..bloco.len()),
            self.atrasada.get_mut(..bloco.len()),
        ) else {
            // Bloco maior que o preparado (não deveria acontecer): só os ativos, sem compensação.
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
            estagio.compensacao.resetar();
            estagio.bloqueio_restante = 0;
            estagio.mistura = peso(estagio.estado == Estado::Ativo);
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

    /// Soma das latências de todos os efeitos (constante: ignorar um efeito não a muda).
    #[must_use]
    pub fn latencia(&self) -> Amostras {
        let total = self
            .estagios
            .iter()
            .map(|estagio| estagio.compensacao.amostras.len())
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

/// Indica se a saída do estágio deve ser a do efeito (ativo e fora do bypass geral).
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

/// Mistura a saída do efeito (`bloco`) com a entrada atrasada, com o peso do efeito indo
/// de `inicio` a `fim` em rampa linear ao longo do bloco.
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
        // Pelo índice (e não somando passos), para a última amostra chegar exatamente a `fim`.
        #[allow(
            clippy::cast_precision_loss,
            reason = "índice dentro do bloco, exato em f32"
        )]
        let fracao = (indice + 1) as f32 / total;
        let peso = inicio + (fim - inicio) * fracao;
        *amostra = seca + (*amostra - seca) * peso;
    }
}
