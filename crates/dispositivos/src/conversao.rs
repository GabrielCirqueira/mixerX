//! Conversão entre o formato do driver (intercalado, qualquer tipo) e o mono `f32` do motor.
//!
//! Tudo aqui roda dentro dos callbacks de áudio: sem alocação, sem panic.

use dasp_sample::{FromSample, Sample, ToSample};

/// Converte quadros intercalados de qualquer formato em mono `f32` pela média dos canais.
///
/// Devolve quantos quadros foram escritos em `mono` (o menor entre os quadros completos
/// de `intercalado` e o tamanho de `mono`). Com `canais == 0`, nada é escrito.
///
/// A média de um mic estéreo com um canal mudo fica 6 dB mais baixa; o ganho de
/// entrada compensa.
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

/// Copia o mono `f32` para todos os canais do buffer intercalado do driver.
///
/// Devolve quantos quadros foram escritos. Valores fora de `[-1, 1]` são limitados
/// antes da conversão para inteiros, evitando estouro.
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

#[cfg(test)]
mod tests {
    use super::*;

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
