//! Eventos enviados à interface (nomes estáveis em `NOME`, tipados pelos bindings).

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::ciclo_vida::{Direcao, StatusMotor};
use crate::retorno::EstadoTeste;
use crate::sessao::PresetAtual;

/// Um dispositivo em uso sumiu (o áudio parou).
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "dispositivo:desconectado")]
pub struct DispositivoDesconectado {
    /// Microfone ou saída.
    pub direcao: Direcao,
    /// Nome do dispositivo.
    pub nome: String,
}

/// O dispositivo voltou e o áudio foi reaberto.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "dispositivo:reconectado")]
pub struct DispositivoReconectado {
    /// Microfone ou saída.
    pub direcao: Direcao,
    /// Nome do dispositivo.
    pub nome: String,
}

/// O estado do motor mudou.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "motor:estado")]
pub struct MotorEstado(pub StatusMotor);

/// O preset ativo mudou (troca, renomeação ou cópia "editada" criada pelo salvamento).
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "preset:alterado")]
pub struct PresetAlterado(pub PresetAtual);

/// Tipo de alerta do motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TipoAlerta {
    /// O processamento está perto do limite de tempo real.
    SobrecargaCpu,
    /// Um efeito gerou `NaN`/infinito e foi isolado.
    NanRecorrente,
    /// A saída ficou sem amostras.
    Falhas,
    /// O som dos fones voltou para o microfone (laço de microfonia): o monitor foi desligado.
    Microfonia,
}

/// Alerta do motor (aparece como aviso na interface).
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "motor:alerta")]
pub struct MotorAlerta {
    /// Tipo.
    pub tipo: TipoAlerta,
    /// Mensagem para o usuário.
    pub mensagem: String,
}

/// O teste A/B terminou de gravar (resultado pronto para ouvir e exportar).
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "teste:pronto")]
pub struct TesteMicPronto(pub EstadoTeste);

/// O usuário fechou a janela pela primeira vez: a interface explica que o MixerX continua na bandeja.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "janela:para-bandeja")]
pub struct JanelaParaBandeja {
    /// Sempre `true` (o aviso só aparece uma vez).
    pub primeira_vez: bool,
}
