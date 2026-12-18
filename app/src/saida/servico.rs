//! Serviço que liga a captura do som do sistema ao motor estéreo e aos fones.

use std::sync::Arc;

use dispositivos::{
    aplicar_roteamento_aplicativos, desviar_sistema, detectar_cabo_virtual, e_cabo_virtual,
    e_saida_do_som_do_sistema, escolher_configuracao, escolher_configuracao_fonte_sistema,
    garantir_saida_do_sistema, listar_fontes_do_sistema, listar_saidas, DesvioSistema,
    ErroDispositivo, FalhaFluxo, InfoDispositivo, Preferencia,
};
use dsp::{Amostras, TaxaAmostragem};
use motor::{
    criar_motor_saida, criar_ponte_estereo, AjusteSaida, ControleSaida, TelemetriaSaida,
    TAMANHO_BLOCO_AMOSTRAS, TAXA_INTERNA,
};
use presets::PresetSaida;
use rtrb::{Consumer, RingBuffer};
use serde::{Deserialize, Serialize};
use specta::Type;
use tracing::{info, warn};

use crate::ciclo_vida::Dispositivo;
use crate::erro::{CodigoErro, ErroComando};
use crate::fluxos::{GuardiaoFluxos, PedidoFones};

const CAPACIDADE_FILA_FALHAS: usize = 32;
const MENSAGEM_MESMO_DISPOSITIVO: &str = "A fonte do som e os fones não podem ser o mesmo \
    dispositivo: o áudio ficaria em loop. Escolha um cabo virtual como fonte e os fones como destino.";
#[cfg(windows)]
const MENSAGEM_SEM_FONTE: &str = "Nenhum aparelho de som virtual livre foi encontrado. O \
    VB-Cable já leva o seu microfone para o Discord; para o equalizador do PC é preciso outro \
    aparelho virtual (por exemplo o VB-Cable A+B ou os Virtual Speakers do AudioRelay).";
#[cfg(not(windows))]
const MENSAGEM_SEM_FONTE: &str = "Não foi possível criar \"MixerX Áudio (som do sistema)\". \
    Instale o pacote do comando pactl (pulseaudio-utils) e abra o MixerX de novo.";
/// Pedaços de nome que indicam um aparelho de som virtual (não toca em nenhum alto-falante).
const MARCAS_APARELHO_VIRTUAL: [&str; 5] =
    ["virtual", "vb-audio", "voicemeeter", "cable", "mixerx"];

/// Aplicativo na lista do equalizador do PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AplicativoSaida {
    /// Chave estável usada para lembrar a escolha.
    pub chave: String,
    /// Nome mostrado na tela.
    pub nome: String,
    /// `true` quando o equalizador vale para este aplicativo.
    pub equalizador: bool,
    /// `true` quando o aplicativo está saindo som agora.
    pub tocando: bool,
}

/// Junta os apps tocando agora com os que o usuário já tirou do equalizador.
#[must_use]
pub fn listar_aplicativos_para_tela(sem_equalizador: &[String]) -> Vec<AplicativoSaida> {
    let tocando = dispositivos::listar_aplicativos_som();
    let mut lista: Vec<AplicativoSaida> = tocando
        .iter()
        .map(|app| AplicativoSaida {
            chave: app.chave.clone(),
            nome: app.nome.clone(),
            equalizador: !sem_equalizador
                .iter()
                .any(|chave| chave.eq_ignore_ascii_case(&app.chave)),
            tocando: app.tocando,
        })
        .collect();
    for chave in sem_equalizador {
        if lista
            .iter()
            .any(|app| app.chave.eq_ignore_ascii_case(chave))
        {
            continue;
        }
        lista.push(AplicativoSaida {
            chave: chave.clone(),
            nome: chave.clone(),
            equalizador: false,
            tocando: false,
        });
    }
    lista.sort_by_key(|app| app.nome.to_lowercase());
    lista
}

/// Estado do mixer dos fones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EstadoSaida {
    /// Nenhum fluxo aberto.
    Parado,
    /// Som do sistema passando pelos efeitos até os fones.
    Rodando,
    /// A abertura ou o dispositivo falhou.
    Falhou {
        /// Explicação pronta para mostrar ao usuário.
        motivo: String,
    },
}

/// Retrato do mixer dos fones para a interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatusSaida {
    /// Estado atual.
    pub estado: EstadoSaida,
    /// Fonte do som do sistema em uso.
    pub fonte: Option<Dispositivo>,
    /// Fones em uso.
    pub fones: Option<Dispositivo>,
    /// Fonte que o usuário escolheu (vale também com o mixer desligado).
    pub fonte_escolhida: Option<String>,
    /// Fones que o usuário escolheu (vale também com o mixer desligado).
    pub fones_escolhidos: Option<String>,
    /// Efeitos contornados (o som passa limpo).
    pub bypass: bool,
}

/// Resultado de uma leitura periódica do serviço.
#[derive(Debug, Clone, Default)]
pub struct AmostraSaida {
    /// Medidores do áudio, quando o mixer está rodando.
    pub telemetria: Option<TelemetriaSaida>,
    /// Alguma das pontas do fluxo se desconectou.
    pub desconectou: bool,
}

/// Dono dos fluxos e do controle do motor estéreo dos fones.
#[derive(Debug)]
pub struct ServicoSaida {
    controle: ControleSaida,
    fluxos: GuardiaoFluxos,
    estado: EstadoSaida,
    fonte: Option<InfoDispositivo>,
    fones: Option<InfoDispositivo>,
    falhas: Vec<Consumer<FalhaFluxo>>,
    ajuste: AjusteSaida,
    desvio: Option<DesvioSistema>,
    fonte_escolhida: Option<String>,
    fones_escolhidos: Option<String>,
    aplicativos_sem_equalizador: Vec<String>,
}

impl ServicoSaida {
    /// Cria o serviço parado, com a thread que guarda os fluxos de áudio.
    ///
    /// # Erros
    ///
    /// Falha se a thread dos fluxos não puder ser criada.
    pub fn new() -> Result<Self, ErroComando> {
        let (_sem_uso, controle) =
            criar_motor_saida(TAXA_INTERNA, Amostras::new(TAMANHO_BLOCO_AMOSTRAS));
        let fluxos = GuardiaoFluxos::iniciar()
            .map_err(|_erro| ErroComando::interno("Não foi possível criar a thread de áudio."))?;
        Ok(Self {
            controle,
            fluxos,
            estado: EstadoSaida::Parado,
            fonte: None,
            fones: None,
            falhas: Vec::new(),
            ajuste: AjusteSaida::default(),
            desvio: None,
            fonte_escolhida: None,
            fones_escolhidos: None,
            aplicativos_sem_equalizador: Vec::new(),
        })
    }

    /// Abre a captura do sistema e a saída dos fones com o perfil dado.
    ///
    /// # Erros
    ///
    /// Falha se os dispositivos não existirem, forem o mesmo aparelho ou não abrirem.
    pub fn iniciar(
        &mut self,
        fonte: Option<&str>,
        fones: Option<&str>,
        preset: &PresetSaida,
        aplicativos_sem_equalizador: Vec<String>,
    ) -> Result<(), ErroComando> {
        self.aplicativos_sem_equalizador = aplicativos_sem_equalizador;
        match self.abrir(fonte, fones, preset) {
            Ok(()) => {
                self.estado = EstadoSaida::Rodando;
                info!(
                    fonte = self.fonte.as_ref().map(|d| d.nome.as_str()),
                    fones = self.fones.as_ref().map(|d| d.nome.as_str()),
                    "saida.iniciada"
                );
                Ok(())
            }
            Err(erro) => {
                self.estado = EstadoSaida::Falhou {
                    motivo: erro.mensagem.clone(),
                };
                Err(erro)
            }
        }
    }

    fn abrir(
        &mut self,
        fonte: Option<&str>,
        fones: Option<&str>,
        preset: &PresetSaida,
    ) -> Result<(), ErroComando> {
        self.parar_fluxos();
        let fonte = escolher_fonte(fonte)?;
        let fones = escolher_fones(fones)?;
        if fonte.id == fones.id {
            return Err(ErroComando::novo(
                CodigoErro::Dispositivo,
                &MENSAGEM_MESMO_DISPOSITIVO,
            ));
        }
        let config_fonte = escolher_configuracao_fonte_sistema(&fonte)?;
        let config_fones = escolher_configuracao(&fones, Preferencia::SAIDA)?;
        info!(
            fonte_taxa = config_fonte.taxa_hz,
            fonte_canais = config_fonte.canais,
            fones_taxa = config_fones.taxa_hz,
            fones_canais = config_fones.canais,
            "saida.configuracao"
        );
        let taxa_fones = taxa(config_fones.taxa_hz);
        let (mut lado_entrada, mut lado_saida, estatisticas) =
            criar_ponte_estereo(taxa(config_fonte.taxa_hz), taxa_fones);
        let (mut motor, mut controle) =
            criar_motor_saida(taxa_fones, Amostras::new(TAMANHO_BLOCO_AMOSTRAS));
        self.ajuste = ajuste_de(preset);
        controle.aplicar(self.ajuste);
        controle.vincular_ponte(Arc::clone(&estatisticas));
        let (mut falhas_fonte, leitor_fonte) = RingBuffer::new(CAPACIDADE_FILA_FALHAS);
        let (mut falhas_fones, leitor_fones) = RingBuffer::new(CAPACIDADE_FILA_FALHAS);
        self.fluxos.abrir_fones(PedidoFones {
            fonte: fonte.id.clone(),
            config_fonte,
            ao_receber: Box::new(move |esquerda, direita| lado_entrada.receber(esquerda, direita)),
            falha_fonte: Box::new(move |falha| {
                let _descartada = falhas_fonte.push(falha);
            }),
            fones: fones.id.clone(),
            config_fones,
            ao_pedir: Box::new(move |esquerda, direita| {
                lado_saida.preencher(esquerda, direita);
                motor.processar_bloco(esquerda, direita);
            }),
            falha_fones: Box::new(move |falha| {
                let _descartada = falhas_fones.push(falha);
            }),
        })?;
        if e_saida_do_som_do_sistema(&fonte.nome) {
            self.desvio = desviar_sistema();
            aplicar_roteamento_aplicativos(
                fones.id.as_str(),
                &fones.nome,
                &self.aplicativos_sem_equalizador,
            );
        }
        self.controle = controle;
        self.falhas = vec![leitor_fonte, leitor_fones];
        self.fonte = Some(fonte);
        self.fones = Some(fones);
        Ok(())
    }

    /// Guarda as escolhas do usuário para a interface mostrar, ligado ou não.
    pub fn definir_escolhas(&mut self, fonte: Option<String>, fones: Option<String>) {
        self.fonte_escolhida = fonte;
        self.fones_escolhidos = fones;
    }

    /// Fecha os fluxos e deixa o mixer parado.
    pub fn parar(&mut self) {
        self.parar_fluxos();
        self.estado = EstadoSaida::Parado;
        info!("saida.parada");
    }

    fn parar_fluxos(&mut self) {
        self.fluxos.fechar_fones();
        if let Some(desvio) = self.desvio.take() {
            desvio.desfazer();
        }
        self.falhas.clear();
        self.controle.desvincular_ponte();
    }

    /// Entrega o perfil ao áudio; vale mesmo com o mixer parado, para a próxima partida.
    pub fn aplicar_preset(&mut self, preset: &PresetSaida) {
        self.ajuste = ajuste_de(preset);
        self.controle.aplicar(self.ajuste);
    }

    /// Atualiza quais apps ficam sem equalizador e reaplica o roteamento se o mixer estiver ligado.
    pub fn definir_aplicativos_sem_equalizador(&mut self, aplicativos: Vec<String>) {
        self.aplicativos_sem_equalizador = aplicativos;
        self.reaplicar_roteamento();
    }

    /// Dados para repartir os fluxos sem segurar o cadeado durante o `pactl`.
    #[must_use]
    pub fn retrato_roteamento(&self) -> Option<(String, String, Vec<String>)> {
        if self.estado != EstadoSaida::Rodando {
            return None;
        }
        let (fonte, fones) = (self.fonte.as_ref()?, self.fones.as_ref()?);
        if !e_saida_do_som_do_sistema(&fonte.nome) {
            return None;
        }
        Some((
            fones.id.as_str().to_owned(),
            fones.nome.clone(),
            self.aplicativos_sem_equalizador.clone(),
        ))
    }

    /// Relê os fluxos e recoloca cada app no destino certo.
    pub fn reaplicar_roteamento(&self) {
        if let Some((id, nome, sem_eq)) = self.retrato_roteamento() {
            aplicar_roteamento_aplicativos(&id, &nome, &sem_eq);
        }
    }

    /// Estado atual do serviço.
    #[must_use]
    pub fn estado(&self) -> &EstadoSaida {
        &self.estado
    }

    /// Retrato do serviço para a interface.
    #[must_use]
    pub fn status(&self) -> StatusSaida {
        StatusSaida {
            estado: self.estado.clone(),
            fonte: self.fonte.as_ref().map(Dispositivo::from),
            fones: self.fones.as_ref().map(Dispositivo::from),
            fonte_escolhida: self.fonte_escolhida.clone(),
            fones_escolhidos: self.fones_escolhidos.clone(),
            bypass: self.ajuste.contornar,
        }
    }

    /// Lê medidores e falhas pendentes. Chamado pela thread de telemetria.
    pub fn amostrar(&mut self) -> AmostraSaida {
        let mut desconectou = false;
        for leitor in &mut self.falhas {
            while let Ok(falha) = leitor.pop() {
                desconectou |= falha == FalhaFluxo::Desconectado;
            }
        }
        let rodando = self.estado == EstadoSaida::Rodando;
        AmostraSaida {
            telemetria: rodando.then(|| self.controle.ler_telemetria()),
            desconectou,
        }
    }

    /// Marca a queda do dispositivo e fecha os fluxos.
    pub fn marcar_falha(&mut self, motivo: String) {
        self.parar_fluxos();
        self.estado = EstadoSaida::Falhou { motivo };
    }
}

fn ajuste_de(preset: &PresetSaida) -> AjusteSaida {
    AjusteSaida {
        efeitos: preset.efeitos,
        contornar: preset.bypass_geral,
    }
}

fn taxa(hz: u32) -> TaxaAmostragem {
    TaxaAmostragem::try_from(hz).unwrap_or_else(|erro| {
        warn!(%erro, "saida.taxa.desconhecida");
        TAXA_INTERNA
    })
}

/// Fontes de som do sistema que o usuário pode escolher.
///
/// # Erros
///
/// Falha se a lista de dispositivos do sistema não puder ser lida.
pub fn listar_fontes() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    if let Err(erro) = garantir_saida_do_sistema() {
        warn!(%erro, "saida.sistema.nao_criada");
    }
    let fontes = listar_fontes_do_sistema()?;
    // No Linux só a saída virtual do MixerX faz sentido como fonte; as demais monitoram placas reais.
    if cfg!(target_os = "linux") && fontes.iter().any(|d| e_saida_do_som_do_sistema(&d.nome)) {
        return Ok(fontes
            .into_iter()
            .filter(|d| e_saida_do_som_do_sistema(&d.nome))
            .collect());
    }
    // No Windows a fonte precisa ser um aparelho virtual que ninguém ouve direto, e não pode ser o
    // cabo que leva o microfone para o Discord: senão o som sai em dobro ou se mistura com a voz.
    if cfg!(windows) {
        let cabo_do_microfone = detectar_cabo_virtual().ok().map(|info| info.id);
        return Ok(fontes
            .into_iter()
            .filter(|d| e_aparelho_virtual(&d.nome) && Some(&d.id) != cabo_do_microfone.as_ref())
            .collect());
    }
    Ok(fontes)
}

/// O nome é de um aparelho de som virtual (cabo, alto-falante virtual, Voicemeeter, MixerX)?
#[must_use]
pub fn e_aparelho_virtual(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    MARCAS_APARELHO_VIRTUAL
        .iter()
        .any(|marca| nome.contains(marca))
}

/// Fones que o usuário pode escolher: saídas reais, sem cabos virtuais.
///
/// # Erros
///
/// Falha se a lista de dispositivos do sistema não puder ser lida.
pub fn listar_fones() -> Result<Vec<InfoDispositivo>, ErroDispositivo> {
    Ok(listar_saidas()?
        .into_iter()
        .filter(|saida| !e_cabo_virtual(&saida.nome) && !e_saida_do_som_do_sistema(&saida.nome))
        .collect())
}

fn escolher_fonte(id: Option<&str>) -> Result<InfoDispositivo, ErroDispositivo> {
    let fontes = listar_fontes()?;
    if let Some(escolhida) = id.and_then(|id| fontes.iter().find(|d| d.id.as_str() == id)) {
        return Ok(escolhida.clone());
    }
    let cabo_do_microfone = detectar_cabo_virtual().ok().map(|info| info.id);
    fontes
        .iter()
        .find(|d| e_saida_do_som_do_sistema(&d.nome))
        .or_else(|| {
            fontes
                .iter()
                .find(|d| e_aparelho_virtual(&d.nome) && Some(&d.id) != cabo_do_microfone.as_ref())
        })
        .cloned()
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado {
            id: MENSAGEM_SEM_FONTE.to_owned(),
        })
}

fn escolher_fones(id: Option<&str>) -> Result<InfoDispositivo, ErroDispositivo> {
    let fones = listar_fones()?;
    id.and_then(|id| fones.iter().find(|d| d.id.as_str() == id))
        .or_else(|| fones.iter().find(|d| d.padrao))
        .or_else(|| fones.first())
        .cloned()
        .ok_or_else(|| ErroDispositivo::DispositivoNaoEncontrado {
            id: id.unwrap_or("fones").to_owned(),
        })
}

#[cfg(test)]
mod testes {
    use super::e_aparelho_virtual;

    #[test]
    fn reconhece_aparelhos_virtuais_e_nao_placas_reais() {
        assert!(e_aparelho_virtual(
            "Virtual Speakers (Virtual Speakers for AudioRelay)"
        ));
        assert!(e_aparelho_virtual("CABLE-A Input (VB-Audio Cable A)"));
        assert!(e_aparelho_virtual(
            "Voicemeeter Input (VB-Audio Voicemeeter VAIO)"
        ));
        assert!(!e_aparelho_virtual(
            "Alto-falantes (Realtek High Definition Audio)"
        ));
        assert!(!e_aparelho_virtual(
            "4 - 24M2N3200NF (2- AMD High Definition Audio Device)"
        ));
    }
}
