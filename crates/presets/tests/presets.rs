//! Presets: ida e volta, migração, fábrica, disco, arquivo corrompido e salvamento automático.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use presets::fabrica::validar_fabrica;
use presets::{
    ler_preset, presets_de_fabrica, Armazenamento, ConfiguracaoApp, EfeitosPreset, ErroPreset,
    OrigemPreset, Preset, PresetId, SalvamentoAutomatico, ID_PADRAO, VERSAO_SCHEMA_ATUAL,
};
use tempfile::TempDir;

fn fixture(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(nome)
}

#[allow(
    clippy::unwrap_used,
    reason = "auxiliar de teste: falhar aqui é falhar o teste"
)]
fn armazenamento() -> (TempDir, Armazenamento) {
    let pasta = tempfile::tempdir().unwrap();
    let armazenamento = Armazenamento::abrir(pasta.path().join("MixerX")).unwrap();
    (pasta, armazenamento)
}

#[test]
fn os_nove_presets_de_fabrica_sao_validos_e_estao_na_lista() {
    assert_eq!(validar_fabrica().unwrap(), 9);
    let nomes: Vec<String> = presets_de_fabrica().into_iter().map(|p| p.nome).collect();
    assert_eq!(
        nomes,
        [
            "Padrão",
            "Discord e jogos",
            "Headset (fone com microfone)",
            "Notebook (microfone embutido)",
            "Teclado barulhento",
            "Microfone muito ruidoso",
            "Sala silenciosa (voz natural)",
            "Live e gravação",
            "Voz suave"
        ]
    );
    let (_pasta, armazenamento) = armazenamento();
    let lista = armazenamento.listar().unwrap();
    assert_eq!(lista.len(), 9);
    assert!(lista
        .iter()
        .all(|item| item.origem == OrigemPreset::Fabrica));
}

#[test]
fn preset_v1_abre_e_migra_para_o_formato_atual() {
    let preset = ler_preset(&fs::read_to_string(fixture("preset_v1.json")).unwrap()).unwrap();
    assert_eq!(preset.versao, VERSAO_SCHEMA_ATUAL);
    assert_eq!(preset.nome, "Meu preset antigo");
    assert!(preset.bypass_geral);
    assert_eq!(preset.efeitos, EfeitosPreset::default());
    assert!(preset.criado_em_ms > 0);

    let sem_versao =
        ler_preset(&fs::read_to_string(fixture("preset_sem_versao.json")).unwrap()).unwrap();
    assert_eq!(sem_versao.nome, "Sem versão");
}

#[test]
fn versao_futura_e_arquivo_corrompido_dao_erro_claro() {
    let futuro = ler_preset(&fs::read_to_string(fixture("preset_futuro.json")).unwrap());
    assert!(matches!(
        futuro,
        Err(ErroPreset::VersaoFutura { versao: 99, .. })
    ));
    let corrompido = ler_preset(&fs::read_to_string(fixture("preset_corrompido.json")).unwrap());
    assert!(matches!(corrompido, Err(ErroPreset::Serializacao(_))));
}

#[test]
fn arquivo_corrompido_nao_derruba_e_volta_para_o_padrao() {
    let (_pasta, armazenamento) = armazenamento();
    let id = PresetId::try_from("6f1c2a40-1b5e-4f7e-9a51-1d3c8e0b2f12").unwrap();
    fs::copy(
        fixture("preset_corrompido.json"),
        armazenamento
            .raiz()
            .join("presets")
            .join(format!("{id}.json")),
    )
    .unwrap();
    // A lista ignora o arquivo ruim; carregar devolve o "Padrão" e o erro para avisar.
    assert_eq!(armazenamento.listar().unwrap().len(), 9);
    let (preset, erro) = armazenamento.carregar_ou_padrao(&id);
    assert_eq!(preset.id.como_str(), ID_PADRAO);
    assert!(matches!(erro, Some(ErroPreset::Serializacao(_))));
    let (_, inexistente) = armazenamento.carregar_ou_padrao(&PresetId::novo());
    assert!(matches!(
        inexistente,
        Some(ErroPreset::NaoEncontrado { .. })
    ));
}

#[test]
fn id_que_nao_e_uuid_e_recusado() {
    for ruim in ["../../segredo", "a/b", "c:\\windows", "", "padrao"] {
        assert!(matches!(
            PresetId::try_from(ruim),
            Err(ErroPreset::IdInvalido)
        ));
    }
    let json = r#"{"versao":2,"id":"../x","nome":"Mal"}"#;
    assert!(ler_preset(json).is_err());
}

#[test]
fn salvar_renomear_duplicar_e_apagar() {
    let (_pasta, armazenamento) = armazenamento();
    let salvo = armazenamento.salvar(&Preset::novo("Meu")).unwrap();
    assert_eq!(armazenamento.carregar(&salvo.id).unwrap(), salvo);

    let renomeado = armazenamento.renomear(&salvo.id, "  Noite  ").unwrap();
    assert_eq!(renomeado.nome, "Noite");
    assert!(matches!(
        armazenamento.renomear(&salvo.id, "   "),
        Err(ErroPreset::NomeInvalido { .. })
    ));

    let copia = armazenamento.duplicar(&salvo.id).unwrap();
    assert_eq!(copia.nome, "Noite (cópia)");
    assert_ne!(copia.id, salvo.id);
    assert_eq!(copia.efeitos, salvo.efeitos);

    let usuario: Vec<String> = armazenamento
        .listar()
        .unwrap()
        .into_iter()
        .filter(|item| item.origem == OrigemPreset::Usuario)
        .map(|item| item.nome)
        .collect();
    assert_eq!(usuario, ["Noite", "Noite (cópia)"]);

    armazenamento.apagar(&copia.id).unwrap();
    assert!(matches!(
        armazenamento.carregar(&copia.id),
        Err(ErroPreset::NaoEncontrado { .. })
    ));
}

#[test]
fn fabrica_e_somente_leitura_mas_pode_ser_duplicado() {
    let (_pasta, armazenamento) = armazenamento();
    let padrao = PresetId::try_from(ID_PADRAO).unwrap();
    let preset = armazenamento.carregar(&padrao).unwrap();
    assert!(matches!(
        armazenamento.salvar(&preset),
        Err(ErroPreset::SomenteLeitura { .. })
    ));
    assert!(matches!(
        armazenamento.apagar(&padrao),
        Err(ErroPreset::SomenteLeitura { .. })
    ));
    let copia = armazenamento.duplicar(&padrao).unwrap();
    assert_eq!(copia.nome, "Padrão (cópia)");
}

#[test]
fn escrita_e_atomica_e_nao_deixa_temporario() {
    let (_pasta, armazenamento) = armazenamento();
    let salvo = armazenamento.salvar(&Preset::novo("A")).unwrap();
    armazenamento.salvar(&salvo).unwrap();
    let arquivos: Vec<String> = fs::read_dir(armazenamento.raiz().join("presets"))
        .unwrap()
        .map(|entrada| entrada.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(arquivos, [format!("{}.json", salvo.id)]);
}

#[test]
fn exportar_e_importar_cria_um_preset_novo() {
    let (pasta, armazenamento) = armazenamento();
    let mut original = Preset::novo("Para exportar");
    original.efeitos.gate.limiar_db = -52.0;
    let original = armazenamento.salvar(&original).unwrap();
    let destino = pasta.path().join("voz.mixerx.json");
    armazenamento.exportar(&original.id, &destino).unwrap();

    let importado = armazenamento.importar(&destino).unwrap();
    assert_ne!(importado.id, original.id);
    assert_eq!(importado.nome, original.nome);
    assert_eq!(importado.efeitos, original.efeitos);

    let antigo = armazenamento.importar(&fixture("preset_v1.json")).unwrap();
    assert_eq!(antigo.nome, "Meu preset antigo");
}

#[test]
fn configuracao_ausente_usa_o_padrao_e_faz_ida_e_volta() {
    let (_pasta, armazenamento) = armazenamento();
    assert_eq!(
        armazenamento.carregar_configuracao().unwrap(),
        ConfiguracaoApp::default()
    );
    let configuracao = ConfiguracaoApp {
        dispositivo_entrada: Some("wasapi:{0.0.1.00000000}.{abc}".to_owned()),
        preset_ativo: Some(PresetId::try_from(ID_PADRAO).unwrap()),
        ..ConfiguracaoApp::default()
    };
    armazenamento.salvar_configuracao(&configuracao).unwrap();
    assert_eq!(armazenamento.carregar_configuracao().unwrap(), configuracao);
}

#[test]
fn salvamento_automatico_espera_1_s_do_ultimo_ajuste() {
    let (_pasta, armazenamento) = armazenamento();
    let preset = armazenamento.salvar(&Preset::novo("Auto")).unwrap();
    let mut automatico = SalvamentoAutomatico::default();
    let inicio = Instant::now();

    let mut ajustado = preset.clone();
    ajustado.efeitos.ganho_entrada.ganho_db = 6.0;
    automatico.registrar(ajustado.clone(), inicio);
    ajustado.efeitos.ganho_entrada.ganho_db = 9.0;
    automatico.registrar(ajustado, inicio + Duration::from_millis(600));
    assert!(automatico.alterado());

    // 1,2 s depois do primeiro ajuste, mas só 0,6 s depois do último: ainda não salva.
    let cedo = automatico
        .talvez_salvar(&armazenamento, inicio + Duration::from_millis(1_200))
        .unwrap();
    assert!(cedo.is_none());
    let salvo = automatico
        .talvez_salvar(&armazenamento, inicio + Duration::from_millis(1_600))
        .unwrap()
        .unwrap();
    assert!((salvo.efeitos.ganho_entrada.ganho_db - 9.0).abs() < f32::EPSILON);
    assert!(!automatico.alterado());
    assert_eq!(armazenamento.carregar(&preset.id).unwrap(), salvo);
}

#[test]
fn alterar_um_preset_de_fabrica_salva_uma_copia_editada() {
    let (_pasta, armazenamento) = armazenamento();
    let mut discord = presets_de_fabrica().remove(1);
    discord.efeitos.compressor.razao = 5.0;
    let mut automatico = SalvamentoAutomatico::default();
    automatico.registrar(discord, Instant::now());
    let copia = automatico.salvar_agora(&armazenamento).unwrap().unwrap();
    assert_eq!(copia.nome, "Discord e jogos (personalizado)");
    assert!((copia.efeitos.compressor.razao - 5.0).abs() < f32::EPSILON);
}
