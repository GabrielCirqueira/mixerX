use dasp_sample::{FromSample, Sample, ToSample};

pub fn misturar_para_mono<T>(intercalado: &[T], canais: usize, mono: &mut [f32]) -> usize
where
    T: Sample + ToSample<f32>,
{
    if canais == 0 {
        return 0;
    }
    let escala = 1.0 / canais as f32;
    let mut escritos = 0;
    for (quadro, destino) in intercalado.chunks_exact(canais).zip(mono.iter_mut()) {
        let soma: f32 = quadro
            .iter()
            .map(|&amostra| amostra.to_sample::<f32>())
            .sum();
        *destino = soma * escala;
        escritos += 1;
    }
    escritos
}

pub fn espalhar_mono<T>(mono: &[f32], canais: usize, intercalado: &mut [T]) -> usize
where
    T: Sample + FromSample<f32>,
{
    if canais == 0 {
        return 0;
    }
    let mut escritos = 0;
    for (quadro, &amostra) in intercalado.chunks_exact_mut(canais).zip(mono) {
        let valor = T::from_sample(amostra.clamp(-1.0, 1.0));
        quadro.fill(valor);
        escritos += 1;
    }
    escritos
}

pub fn separar_estereo<T>(
    intercalado: &[T],
    canais: usize,
    esquerda: &mut [f32],
    direita: &mut [f32],
) -> usize
where
    T: Sample + ToSample<f32>,
{
    if canais == 0 {
        return 0;
    }
    let destinos = esquerda.iter_mut().zip(direita.iter_mut());
    let mut escritos = 0;
    for (quadro, (destino_e, destino_d)) in intercalado.chunks_exact(canais).zip(destinos) {
        let primeiro = quadro.first().map_or(0.0, |&a| a.to_sample::<f32>());
        let segundo = quadro.get(1).map_or(primeiro, |&a| a.to_sample::<f32>());
        *destino_e = primeiro;
        *destino_d = segundo;
        escritos += 1;
    }
    escritos
}

pub fn juntar_estereo<T>(
    esquerda: &[f32],
    direita: &[f32],
    canais: usize,
    intercalado: &mut [T],
) -> usize
where
    T: Sample + FromSample<f32>,
{
    if canais == 0 {
        return 0;
    }
    let mut escritos = 0;
    for (quadro, (&amostra_e, &amostra_d)) in intercalado
        .chunks_exact_mut(canais)
        .zip(esquerda.iter().zip(direita))
    {
        let e = amostra_e.clamp(-1.0, 1.0);
        let d = amostra_d.clamp(-1.0, 1.0);
        match quadro {
            [unico] => *unico = T::from_sample(f32::midpoint(e, d)),
            [primeiro, segundo, resto @ ..] => {
                *primeiro = T::from_sample(e);
                *segundo = T::from_sample(d);
                resto.fill(T::from_sample(0.0));
            }
            [] => {}
        }
        escritos += 1;
    }
    escritos
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "valores exatos representáveis em f32")]
mod tests {
    use super::*;

    #[test]
    fn estereo_e_separado_e_juntado_sem_perder_os_canais() {
        let mut esquerda = [0.0_f32; 2];
        let mut direita = [0.0_f32; 2];
        let escritos =
            separar_estereo(&[0.5_f32, -0.5, 0.25, 0.75], 2, &mut esquerda, &mut direita);
        assert_eq!(escritos, 2);
        assert_eq!(esquerda, [0.5, 0.25]);
        assert_eq!(direita, [-0.5, 0.75]);
        let mut volta = [0.0_f32; 4];
        assert_eq!(juntar_estereo(&esquerda, &direita, 2, &mut volta), 2);
        assert_eq!(volta, [0.5, -0.5, 0.25, 0.75]);
    }

    #[test]
    fn mono_vira_dois_canais_iguais_e_canais_extras_ficam_mudos() {
        let mut esquerda = [0.0_f32; 2];
        let mut direita = [0.0_f32; 2];
        separar_estereo(&[0.3_f32, -0.2], 1, &mut esquerda, &mut direita);
        assert_eq!(esquerda, direita);
        let mut seis = [9.0_f32; 6];
        juntar_estereo(&[0.4], &[0.2], 6, &mut seis);
        assert_eq!(seis, [0.4, 0.2, 0.0, 0.0, 0.0, 0.0]);
        let mut um = [0.0_f32; 1];
        juntar_estereo(&[0.4], &[0.2], 1, &mut um);
        assert!((um[0] - 0.3).abs() < 1.0e-6);
    }

    #[test]
    fn estereo_vira_mono_pela_media() {
        let mut mono = [0.0_f32; 2];
        let escritos = misturar_para_mono(&[0.5_f32, 0.25, -1.0, 1.0], 2, &mut mono);
        assert_eq!(escritos, 2);
        assert_eq!(mono, [0.375, 0.0]);
    }

    #[test]
    fn i16_e_convertido_para_a_faixa_unitaria() {
        let mut mono = [0.0_f32; 3];
        misturar_para_mono(&[i16::MAX, 0, i16::MIN], 1, &mut mono);
        assert!((mono[0] - 1.0).abs() < 1e-4);
        assert!(mono[1].abs() < 1e-6);
        assert!((mono[2] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn mono_e_duplicado_em_todos_os_canais() {
        let mut intercalado = [0.0_f32; 4];
        assert_eq!(espalhar_mono(&[0.5, -0.5], 2, &mut intercalado), 2);
        assert_eq!(intercalado, [0.5, 0.5, -0.5, -0.5]);
    }

    #[test]
    fn saida_inteira_nao_estoura_com_valor_acima_de_um() {
        let mut intercalado = [0_i16; 2];
        espalhar_mono(&[3.0, -3.0], 1, &mut intercalado);
        assert_eq!(intercalado[0], i16::MAX);
        assert_eq!(intercalado[1], i16::MIN);
    }

    #[test]
    fn quadro_incompleto_e_zero_canais_sao_ignorados() {
        let mut mono = [9.0_f32; 4];
        assert_eq!(misturar_para_mono(&[0.1_f32, 0.2, 0.3], 2, &mut mono), 1);
        assert_eq!(misturar_para_mono(&[0.1_f32], 0, &mut mono), 0);
        let mut intercalado = [0.0_f32; 2];
        assert_eq!(espalhar_mono(&[0.1], 0, &mut intercalado), 0);
    }
}
