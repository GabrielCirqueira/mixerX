//! Propriedade: qualquer preset válido vai a JSON e volta idêntico.

use presets::{
    ler_preset, ConfigBandaEq, ConfigCompressor, ConfigDeEsser, ConfigGate, ConfigSupressaoRuido,
    DeteccaoConfig, EfeitosPreset, Preset, PresetId, TipoBandaConfig,
};
use proptest::prelude::*;

fn tipo_banda() -> impl Strategy<Value = TipoBandaConfig> {
    prop_oneof![
        Just(TipoBandaConfig::PrateleiraGraves),
        Just(TipoBandaConfig::Sino),
        Just(TipoBandaConfig::PrateleiraAgudos),
        Just(TipoBandaConfig::PassaAlta),
        Just(TipoBandaConfig::PassaBaixa),
        Just(TipoBandaConfig::Notch),
    ]
}

fn banda() -> impl Strategy<Value = ConfigBandaEq> {
    (
        any::<bool>(),
        tipo_banda(),
        20.0_f32..20_000.0,
        -18.0_f32..18.0,
        0.1_f32..10.0,
    )
        .prop_map(|(ativa, tipo, frequencia_hz, ganho_db, q)| ConfigBandaEq {
            ativa,
            tipo,
            frequencia_hz,
            ganho_db,
            q,
        })
}

fn efeitos() -> impl Strategy<Value = EfeitosPreset> {
    (
        (
            -24.0_f32..36.0,
            0.0_f32..100.0,
            any::<bool>(),
            -80.0_f32..0.0,
            -90.0_f32..-6.0,
        ),
        prop::array::uniform6(banda()),
        (-60.0_f32..0.0, 1.0_f32..20.0, 0.0_f32..12.0, any::<bool>()),
        (4_000.0_f32..10_000.0, -60.0_f32..0.0, -12.0_f32..0.0),
    )
        .prop_map(|(basico, bandas, compressor, de_esser)| {
            let (ganho, forca, pos_filtro, limiar_gate, atenuacao) = basico;
            let mut efeitos = EfeitosPreset::default();
            efeitos.ganho_entrada.ganho_db = ganho;
            efeitos.supressao_ruido = ConfigSupressaoRuido {
                ativo: true,
                forca_db: forca,
                pos_filtro,
            };
            efeitos.gate = ConfigGate {
                limiar_db: limiar_gate,
                atenuacao_db: atenuacao,
                ..ConfigGate::default()
            };
            efeitos.eq.bandas = bandas;
            efeitos.compressor = ConfigCompressor {
                limiar_db: compressor.0,
                razao: compressor.1,
                joelho_db: compressor.2,
                deteccao: if compressor.3 {
                    DeteccaoConfig::Pico
                } else {
                    DeteccaoConfig::Rms
                },
                ..ConfigCompressor::default()
            };
            efeitos.de_esser = ConfigDeEsser {
                ativo: true,
                frequencia_hz: de_esser.0,
                limiar_db: de_esser.1,
                reducao_maxima_db: de_esser.2,
            };
            efeitos
        })
}

proptest! {
    #[test]
    fn preset_vai_a_json_e_volta_identico(
        efeitos in efeitos(),
        nome in "[A-Za-zÀ-ú0-9 ]{1,60}",
        bypass in any::<bool>(),
        datas in (any::<u64>(), any::<u64>()),
    ) {
        prop_assume!(!nome.trim().is_empty());
        let preset = Preset {
            id: PresetId::novo(),
            nome,
            bypass_geral: bypass,
            criado_em_ms: datas.0,
            alterado_em_ms: datas.1,
            efeitos,
            ..Preset::default()
        };
        let json = serde_json::to_string(&preset).unwrap();
        let lido = ler_preset(&json).unwrap();
        prop_assert_eq!(lido, preset);
    }
}
