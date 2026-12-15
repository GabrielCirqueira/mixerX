//! Reconhecimento do cabo virtual: VB-Cable (VB-Audio Virtual Cable) no Windows e os
//! dispositivos virtuais que o próprio MixerX cria no Linux (ver `cabo_linux`).
//!
//! O cabo aparece duas vezes no Windows: como **saída** `CABLE Input`, onde o
//! MixerX escreve o áudio tratado, e como **entrada** `CABLE Output`, que o Discord
//! escolhe como microfone. O MixerX só usa a saída e esconde a entrada da lista de
//! microfones, para o usuário não criar um laço de áudio.

#[cfg(target_os = "linux")]
use crate::cabo_linux::garantir_cabo_virtual;
use crate::erro::ErroDispositivo;
use crate::listagem::{listar_saidas, InfoDispositivo};

/// Começo do nome da saída do cabo, onde o MixerX escreve.
const PREFIXO_SAIDA_DO_CABO: &str = "cable input";
/// Começo do nome da entrada do cabo, que o Discord lê.
const PREFIXO_ENTRADA_DO_CABO: &str = "cable output";
/// Variantes extras do cabo (`CABLE-A Input`, `CABLE-B Output`, …).
const PREFIXO_CABOS_EXTRAS: &str = "cable-";
/// Marca presente no nome de todo dispositivo virtual da VB-Audio.
const MARCA_VB_AUDIO: &str = "vb-audio";
/// Marca dos dispositivos virtuais criados pelo MixerX no Linux.
const MARCA_MIXERX: &str = "mixerx";
/// Marca da entrada multicanal do cabo (`CABLE In 16ch`).
const MARCA_MULTICANAL: &str = "16ch";

/// Indica se o nome pertence a um dispositivo virtual da VB-Audio.
#[must_use]
pub fn e_cabo_virtual(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    nome.contains(MARCA_VB_AUDIO)
        || nome.contains(MARCA_MIXERX)
        || nome.starts_with(PREFIXO_SAIDA_DO_CABO)
        || nome.starts_with(PREFIXO_ENTRADA_DO_CABO)
        || nome.starts_with(PREFIXO_CABOS_EXTRAS)
}

/// Indica se é a entrada de 16 canais do VB-Cable (`CABLE In 16ch`).
///
/// Ela chega ao Discord pelo mesmo `CABLE Output`, mas acumula segundos de buffer com o
/// áudio estéreo/mono do MixerX: a voz chegava 2–4 s atrasada. O MixerX nunca a usa.
#[must_use]
pub fn e_cabo_multicanal(nome: &str) -> bool {
    let nome = nome.to_lowercase();
    nome.contains(MARCA_MULTICANAL) && e_cabo_virtual(&nome)
}

/// Remove a entrada multicanal do VB-Cable de uma lista de saídas.
pub(crate) fn sem_cabo_multicanal(saidas: Vec<InfoDispositivo>) -> Vec<InfoDispositivo> {
    saidas
        .into_iter()
        .filter(|saida| !e_cabo_multicanal(&saida.nome))
        .collect()
}

/// Escolhe, entre as saídas, a que corresponde ao `CABLE Input` do VB-Cable.
///
/// Prefere o nome que começa com `CABLE Input`; senão, aceita qualquer saída da VB-Audio.
///
/// # Erros
///
/// Retorna [`ErroDispositivo::CaboVirtualAusente`] se nenhuma saída for do VB-Cable.
pub fn localizar_cabo_virtual(
    saidas: Vec<InfoDispositivo>,
) -> Result<InfoDispositivo, ErroDispositivo> {
    let (principais, demais): (Vec<_>, Vec<_>) = saidas
        .into_iter()
        .filter(|saida| e_cabo_virtual(&saida.nome) && !e_cabo_multicanal(&saida.nome))
        .partition(|saida| saida.nome.to_lowercase().starts_with(PREFIXO_SAIDA_DO_CABO));
    principais
        .into_iter()
        .chain(demais)
        .next()
        .ok_or(ErroDispositivo::CaboVirtualAusente)
}

/// Procura o `CABLE Input` entre as saídas do sistema.
///
/// # Erros
///
/// Retorna [`ErroDispositivo::CaboVirtualAusente`] se o VB-Cable não estiver instalado,
/// ou o erro de [`listar_saidas`] se a enumeração falhar.
pub fn detectar_cabo_virtual() -> Result<InfoDispositivo, ErroDispositivo> {
    #[cfg(target_os = "linux")]
    if localizar_cabo_virtual(listar_saidas()?).is_err() {
        garantir_cabo_virtual()?;
    }
    localizar_cabo_virtual(listar_saidas()?)
}

/// Remove os dispositivos da VB-Audio de uma lista (usado na lista de microfones).
pub(crate) fn sem_cabos_virtuais(dispositivos: Vec<InfoDispositivo>) -> Vec<InfoDispositivo> {
    dispositivos
        .into_iter()
        .filter(|dispositivo| !e_cabo_virtual(&dispositivo.nome))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listagem::{IdDispositivo, TipoDispositivo};

    fn saida(nome: &str) -> InfoDispositivo {
        InfoDispositivo::new(
            IdDispositivo::new(nome),
            nome.to_owned(),
            TipoDispositivo::Saida,
            false,
            Vec::new(),
        )
    }

    #[test]
    fn reconhece_os_nomes_do_vb_cable() {
        assert!(e_cabo_virtual("CABLE Input (VB-Audio Virtual Cable)"));
        assert!(e_cabo_virtual("CABLE Output (VB-Audio Virtual Cable)"));
        assert!(e_cabo_virtual("CABLE-A Input (VB-Audio Cable A)"));
        assert!(!e_cabo_virtual("Microfone (Blue Yeti)"));
        assert!(!e_cabo_virtual("Fones de ouvido (Realtek(R) Audio)"));
        assert!(e_cabo_virtual("MixerX (saída para o Discord)"));
        assert!(e_cabo_virtual("MixerX Microfone"));
    }

    #[test]
    fn localiza_o_cable_input_entre_as_saidas() {
        let saidas = vec![
            saida("Alto-falantes (Realtek(R) Audio)"),
            saida("VoiceMeeter Input (VB-Audio VoiceMeeter VAIO)"),
            saida("CABLE Input (VB-Audio Virtual Cable)"),
        ];
        let cabo = localizar_cabo_virtual(saidas).unwrap();
        assert_eq!(cabo.nome, "CABLE Input (VB-Audio Virtual Cable)");
    }

    #[test]
    fn nunca_escolhe_o_cabo_de_16_canais() {
        let saidas = vec![
            saida("CABLE In 16ch (VB-Audio Virtual Cable)"),
            saida("CABLE Input (VB-Audio Virtual Cable)"),
        ];
        let cabo = localizar_cabo_virtual(saidas.clone()).unwrap();
        assert_eq!(cabo.nome, "CABLE Input (VB-Audio Virtual Cable)");
        let lista = sem_cabo_multicanal(saidas);
        assert_eq!(lista.len(), 1);
        assert!(e_cabo_multicanal("CABLE In 16ch (VB-Audio Virtual Cable)"));
        assert!(!e_cabo_multicanal("Alto-falantes 16ch (Realtek)"));
    }

    #[test]
    fn sem_vb_cable_devolve_erro_com_mensagem_clara() {
        let erro =
            localizar_cabo_virtual(vec![saida("Alto-falantes (Realtek(R) Audio)")]).unwrap_err();
        assert!(matches!(erro, ErroDispositivo::CaboVirtualAusente));
        let esperado = if cfg!(target_os = "linux") {
            "pactl"
        } else {
            "VB-Cable"
        };
        assert!(erro.to_string().contains(esperado));
    }

    #[test]
    fn lista_de_microfones_nao_mostra_o_cable_output() {
        let entradas = vec![
            saida("Microfone (USB)"),
            saida("CABLE Output (VB-Audio Virtual Cable)"),
        ];
        let filtradas = sem_cabos_virtuais(entradas);
        assert_eq!(filtradas.len(), 1);
        assert_eq!(filtradas[0].nome, "Microfone (USB)");
    }
}
