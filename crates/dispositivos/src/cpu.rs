//! Controle de modo *Flush-to-Zero* (FTZ) e *Denormals-Are-Zero* (DAZ) na CPU.
//!
//! Filtros IIR (biquad) e envelopes exponenciais decaindo em silêncio produzem
//! números subnormais IEEE-754 que podem degradar o tempo de execução na CPU em
//! dezenas de vezes, causando estalos no callback de áudio. Este módulo ativa
//! FTZ/DAZ na thread atual e restaura o estado original por RAII no [`Drop`].

#[cfg(target_arch = "x86_64")]
use core::arch::asm;
use std::marker::PhantomData;

/// Bit 6 (`DAZ` — *Denormals Are Zeros*) e Bit 15 (`FTZ` — *Flush To Zero*) do `MXCSR`.
#[cfg(target_arch = "x86_64")]
const MASCARA_FTZ_DAZ_MXCSR: u32 = (1 << 15) | (1 << 6);

/// Guarda RAII que mantém *Flush-to-Zero* ativo na thread atual até sair de escopo.
///
/// Como o registrador `MXCSR` pertence à thread de hardware atual, esta estrutura
/// é intencionalmente `!Send` e `!Sync` para impedir que a restauração ocorra em
/// outra thread.
#[derive(Debug)]
pub struct GuardaFlushToZero {
    #[cfg(target_arch = "x86_64")]
    mxcsr_anterior: u32,
    _vinculado_a_thread: PhantomData<*const ()>,
}

/// Ativa *Flush-to-Zero* (FTZ) e *Denormals-Are-Zero* (DAZ) na thread atual.
///
/// Quando a [`GuardaFlushToZero`] retornada é descartada (`Drop`), os bits FTZ/DAZ
/// do registrador de controle de ponto flutuante voltam ao estado anterior. Em
/// arquiteturas fora de `x86_64`, opera como *no-op* seguro.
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

/// Informa se os modos FTZ e DAZ estão ambos ativos na thread atual.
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
    // SAFETY: SSE2 é parte obrigatória da ABI `x86_64`, garantindo disponibilidade
    // da instrução `stmxcsr`. `valor` é um `u32` válido e alinhado na pilha local,
    // e a instrução escreve exatamente 4 bytes nesse endereço sem tocar na pilha
    // nem nos flags de condição (`RFLAGS`).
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
    // SAFETY: SSE2 é parte obrigatória da ABI `x86_64`, garantindo disponibilidade
    // da instrução `ldmxcsr`. `valor` é lido de um `u32` válido e alinhado na pilha
    // local, e os chamadores alteram exclusivamente os bits FTZ (15) e DAZ (6),
    // mantendo todas as exceções de ponto flutuante mascaradas.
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
