use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::ciclo_vida::{Direcao, StatusMotor};
use crate::retorno::EstadoTeste;
use crate::saida::servico::StatusSaida;
use crate::saida::sessao::PresetSaidaAtual;
use crate::sessao::PresetAtual;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "dispositivo:desconectado")]
pub struct DispositivoDesconectado {
    pub direcao: Direcao,
    pub nome: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "dispositivo:reconectado")]
pub struct DispositivoReconectado {
    pub direcao: Direcao,
    pub nome: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "motor:estado")]
pub struct MotorEstado(pub StatusMotor);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "preset:alterado")]
pub struct PresetAlterado(pub PresetAtual);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TipoAlerta {
    SobrecargaCpu,
    NanRecorrente,
    Falhas,
    Microfonia,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "motor:alerta")]
pub struct MotorAlerta {
    pub tipo: TipoAlerta,
    pub mensagem: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "teste:pronto")]
pub struct TesteMicPronto(pub EstadoTeste);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "janela:para-bandeja")]
pub struct JanelaParaBandeja {
    pub primeira_vez: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "saida:estado")]
pub struct SaidaEstado(pub StatusSaida);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "saida:preset-alterado")]
pub struct PresetSaidaAlterado(pub PresetSaidaAtual);
