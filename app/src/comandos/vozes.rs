use dsp::TipoVoz;
use presets::{PreferenciasVoz, VozEscolhida};
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};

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
        VozEscolhida::VozAguda => TipoVoz::VozAguda,
        VozEscolhida::Locutor => TipoVoz::Locutor,
        VozEscolhida::Zumbi => TipoVoz::Zumbi,
        VozEscolhida::Velhinho => TipoVoz::Velhinho,
        VozEscolhida::Ciborgue => TipoVoz::Ciborgue,
        VozEscolhida::VilaoMascarado => TipoVoz::VilaoMascarado,
        VozEscolhida::Anjo => TipoVoz::Anjo,
        VozEscolhida::Inseto => TipoVoz::Inseto,
        VozEscolhida::ComFrio => TipoVoz::ComFrio,
        VozEscolhida::Tonto => TipoVoz::Tonto,
        VozEscolhida::Catedral => TipoVoz::Catedral,
        VozEscolhida::EcoMontanha => TipoVoz::EcoMontanha,
        VozEscolhida::DentroDoTubo => TipoVoz::DentroDoTubo,
        VozEscolhida::Aeroporto => TipoVoz::Aeroporto,
        VozEscolhida::WalkieTalkie => TipoVoz::WalkieTalkie,
        VozEscolhida::DriveThru => TipoVoz::DriveThru,
        VozEscolhida::OitoBits => TipoVoz::OitoBits,
        VozEscolhida::DiscoAntigo => TipoVoz::DiscoAntigo,
        VozEscolhida::Homem => TipoVoz::Homem,
        VozEscolhida::Mulher => TipoVoz::Mulher,
    }
}

pub fn aplicar_voz(estado: &EstadoApp, preferencias: PreferenciasVoz) {
    travar(&estado.audio).controle().parametros().voz().definir(
        tipo_voz(preferencias.voz),
        f32::from(preferencias.intensidade.min(100)) / 100.0,
    );
}

#[tauri::command]
pub async fn voz_atual(estado: State<'_, EstadoApp>) -> Result<PreferenciasVoz, ErroComando> {
    Ok(travar(&estado.configuracao).voz)
}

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
