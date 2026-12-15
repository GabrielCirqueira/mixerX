#[cfg(target_arch = "x86_64")]
use core::arch::asm;
use std::marker::PhantomData;

#[cfg(target_arch = "x86_64")]
const MASCARA_FTZ_DAZ_MXCSR: u32 = (1 << 15) | (1 << 6);

#[derive(Debug)]
pub struct GuardaFlushToZero {
    #[cfg(target_arch = "x86_64")]
    mxcsr_anterior: u32,
    _vinculado_a_thread: PhantomData<*const ()>,
}

#[must_use]
pub fn ativar_flush_to_zero() -> GuardaFlushToZero {
    #[cfg(target_arch = "x86_64")]
    {
        let mxcsr_anterior = ler_mxcsr();
        gravar_mxcsr(mxcsr_anterior | MASCARA_FTZ_DAZ_MXCSR);
        GuardaFlushToZero {
            mxcsr_anterior,
            _vinculado_a_thread: PhantomData,
        }
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        GuardaFlushToZero {
            _vinculado_a_thread: PhantomData,
        }
    }
}

#[must_use]
pub fn esta_flush_to_zero_ativo() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        (ler_mxcsr() & MASCARA_FTZ_DAZ_MXCSR) == MASCARA_FTZ_DAZ_MXCSR
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

impl Drop for GuardaFlushToZero {
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        {
            let atual = ler_mxcsr();
            let restaurado =
                (atual & !MASCARA_FTZ_DAZ_MXCSR) | (self.mxcsr_anterior & MASCARA_FTZ_DAZ_MXCSR);
            gravar_mxcsr(restaurado);
        }
    }
}

#[cfg(target_arch = "x86_64")]
fn ler_mxcsr() -> u32 {
    let mut valor: u32 = 0;
    unsafe {
        asm!(
            "stmxcsr [{destino}]",
            destino = in(reg) &raw mut valor,
            options(nostack, preserves_flags),
        );
    }
    valor
}

#[cfg(target_arch = "x86_64")]
fn gravar_mxcsr(valor: u32) {
    unsafe {
        asm!(
            "ldmxcsr [{origem}]",
            origem = in(reg) &raw const valor,
            options(nostack, preserves_flags, readonly),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::*;

    #[test]
    fn ativar_flush_to_zero_zera_subnormais_e_restaura_ao_sair_de_escopo() {
        let estado_inicial = esta_flush_to_zero_ativo();

        {
            let _guarda = ativar_flush_to_zero();

            #[cfg(target_arch = "x86_64")]
            {
                assert!(esta_flush_to_zero_ativo());
                let menor_normal = black_box(f32::MIN_POSITIVE);
                let subnormal = black_box(menor_normal * black_box(0.5_f32));
                assert_eq!(subnormal.to_bits() & 0x7FFF_FFFF, 0);
            }

            let normal = black_box(0.5_f32) * black_box(0.5_f32);
            assert!((normal - 0.25).abs() < f32::EPSILON);
        }

        assert_eq!(esta_flush_to_zero_ativo(), estado_inicial);
    }
}
