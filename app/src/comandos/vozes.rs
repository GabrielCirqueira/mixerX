//! Vozes divertidas: escolher a voz e a intensidade (valem para todos os perfis).

use dsp::TipoVoz;
use presets::{PreferenciasVoz, VozEscolhida};
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};

/// Voz do DSP para a voz salva na configuração.
#[must_use]
pub fn tipo_voz(voz: VozEscolhida) -> TipoVoz {
    match voz {
        VozEscolhida::Nenhuma => TipoVoz::Nenhuma,
        VozEscolhida::Esquilo => TipoVoz::Esquilo,
        VozEscolhida::Crianca => TipoVoz::Crianca,
        VozEscolhida::Grave => TipoVoz::Grave,
        VozEscolhida::Gigante => TipoVoz::Gigante,
        VozEscolhida::Robo => TipoVoz::Robo,
        VozEscolhida::Alienigena => TipoVoz::Alienigena,
        VozEscolhida::Demonio => TipoVoz::Demonio,
        VozEscolhida::Fantasma => TipoVoz::Fantasma,
        VozEscolhida::Monstro => TipoVoz::Monstro,
        VozEscolhida::Caverna => TipoVoz::Caverna,
        VozEscolhida::Estadio => TipoVoz::Estadio,
        VozEscolhida::Banheiro => TipoVoz::Banheiro,
        VozEscolhida::DebaixoDagua => TipoVoz::DebaixoDagua,
        VozEscolhida::Radio => TipoVoz::Radio,
        VozEscolhida::Telefone => TipoVoz::Telefone,
        VozEscolhida::Megafone => TipoVoz::Megafone,
    }
}

/// Passa a voz da configuração para o áudio (sem salvar).
pub fn aplicar_voz(estado: &EstadoApp, preferencias: PreferenciasVoz) {
    travar(&estado.audio).controle().parametros().voz().definir(
        tipo_voz(preferencias.voz),
        f32::from(preferencias.intensidade.min(100)) / 100.0,
    );
}

/// Voz divertida em uso.
#[tauri::command]
pub async fn voz_atual(estado: State<'_, EstadoApp>) -> Result<PreferenciasVoz, ErroComando> {
    Ok(travar(&estado.configuracao).voz)
}

/// Escolhe a voz divertida e a intensidade (salvas e aplicadas na hora, com fade).
#[tauri::command]
pub async fn definir_voz(
    preferencias: PreferenciasVoz,
    estado: State<'_, EstadoApp>,
) -> Result<PreferenciasVoz, ErroComando> {
    let preferencias = PreferenciasVoz {
        intensidade: preferencias.intensidade.min(100),
        ..preferencias
    };
    estado.alterar_configuracao(|configuracao| configuracao.voz = preferencias)?;
    aplicar_voz(&estado, preferencias);
    Ok(preferencias)
}
