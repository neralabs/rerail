//! x86-64's operations of the generator's vector Rust (rerail-ukl-vec's `rs.rs`, decision 0747): its vocabulary, named
//! as NEON's operations, each with the same lanes' meaning at the target's width. `avx2` holds a register of 8 lanes
//! of 32 bits (a ymm), `avx512` one of 16 (a zmm). The generator's text names the register `Reg`, a signed lanes' view
//! of it `RegI` (the same bits) and a pair `Reg2`.
//!
//! Every operation is `#[inline(always)]` with no target feature of its own (rustc refuses the two together): it is
//! compiled as the kernel it is inlined into, whose functions carry their target's features (`rs::for_target`). So a
//! kernel is run only where `avx2()` or `avx512()` says the processor has them (rerail-ukl-rust's `kernels`).
//!
//! # Safety
//!
//! The operations are `unsafe`: they use the target's instructions, and the loads and stores read and write what
//! their pointers name, as NEON's do.

// The crate is `no_std`; an x86-64 build has std, whose run-time detection of the processor's features this is.
extern crate std;

pub mod avx2;
pub mod avx512;

// The kernels' preludes at each width (rerail-ukl-vec's `rs::prelude`, checked in), as `neon::w{w}`.
pub mod avx2_w16;
pub mod avx2_w32;
pub mod avx2_w8;
pub mod avx512_w16;
pub mod avx512_w32;

/// Whether the processor has what `avx2`'s kernels are compiled with (`rerail_ukl_vec::rs::Target::Avx2`'s features).
pub fn avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("bmi1")
        && std::is_x86_feature_detected!("bmi2")
        && std::is_x86_feature_detected!("lzcnt")
        && std::is_x86_feature_detected!("popcnt")
}

/// Whether the processor has what `avx512`'s kernels are compiled with (`Target::Avx512`'s features).
pub fn avx512() -> bool {
    avx2()
        && std::is_x86_feature_detected!("avx512f")
        && std::is_x86_feature_detected!("avx512bw")
        && std::is_x86_feature_detected!("avx512dq")
        && std::is_x86_feature_detected!("avx512vl")
}

/// The operations of a register of `$l` lanes that are its lanes' one at a time, or that move lanes: written once,
/// over the register as an array of its lanes (`arr`, `reg`), for each target. LLVM writes each as the target's
/// shuffles and extracts where it has them.
macro_rules! lanes {
    ($l:literal) => {
        /// A register's lanes as an array, and an array as a register.
        #[inline(always)]
        pub unsafe fn arr(a: Reg) -> [u32; $l] {
            unsafe { core::mem::transmute::<Reg, [u32; $l]>(a) }
        }
        #[inline(always)]
        pub unsafe fn reg(a: [u32; $l]) -> Reg {
            unsafe { core::mem::transmute::<[u32; $l], Reg>(a) }
        }
        /// Lane `K`'s value; the register with lane `K` set to `v`; and loaded from `p`, and stored to `p`.
        #[inline(always)]
        pub unsafe fn vgetq_lane_u32<const K: i32>(a: Reg) -> u32 {
            unsafe { arr(a)[K as usize] }
        }
        #[inline(always)]
        pub unsafe fn vsetq_lane_u32<const K: i32>(v: u32, a: Reg) -> Reg {
            unsafe {
                let mut x = arr(a);
                x[K as usize] = v;
                reg(x)
            }
        }
        #[inline(always)]
        pub unsafe fn vld1q_lane_u32<const K: i32>(p: *const u32, a: Reg) -> Reg {
            unsafe { vsetq_lane_u32::<K>(p.read_unaligned(), a) }
        }
        #[inline(always)]
        pub unsafe fn vst1q_lane_u32<const K: i32>(p: *mut u32, a: Reg) {
            unsafe { p.write_unaligned(vgetq_lane_u32::<K>(a)) }
        }
        /// The largest, the least and the sum of the lanes.
        #[inline(always)]
        pub unsafe fn vmaxvq_u32(a: Reg) -> u32 {
            unsafe { arr(a).into_iter().fold(0, u32::max) }
        }
        #[inline(always)]
        pub unsafe fn vminvq_u32(a: Reg) -> u32 {
            unsafe { arr(a).into_iter().fold(u32::MAX, u32::min) }
        }
        #[inline(always)]
        pub unsafe fn vaddvq_u32(a: Reg) -> u32 {
            unsafe { arr(a).into_iter().fold(0, u32::wrapping_add) }
        }
        /// Each lane's leading zeros (32 for 0).
        #[inline(always)]
        pub unsafe fn vclzq_u32(a: Reg) -> Reg {
            unsafe { reg(arr(a).map(u32::leading_zeros)) }
        }
        /// The even lanes of `a` then of `b` (`vuzp1q_u32`), and the odd ones (`vuzp2q_u32`).
        #[inline(always)]
        pub unsafe fn vuzp1q_u32(a: Reg, b: Reg) -> Reg {
            unsafe {
                let (a, b) = (arr(a), arr(b));
                reg(core::array::from_fn(|j| if j < $l / 2 { a[2 * j] } else { b[2 * j - $l] }))
            }
        }
        #[inline(always)]
        pub unsafe fn vuzp2q_u32(a: Reg, b: Reg) -> Reg {
            unsafe {
                let (a, b) = (arr(a), arr(b));
                reg(core::array::from_fn(|j| if j < $l / 2 { a[2 * j + 1] } else { b[2 * j + 1 - $l] }))
            }
        }
        /// A pair of registers: `$l` 64-bit values' low halves, then their high halves (`vld2q_u32`'s).
        #[derive(Clone, Copy)]
        pub struct Reg2(pub Reg, pub Reg);
        /// `2 * $l` words from `p`, the even ones the pair's first and the odd its second; and stored so.
        #[inline(always)]
        pub unsafe fn vld2q_u32(p: *const u32) -> Reg2 {
            unsafe {
                let x = (p as *const [u32; 2 * $l]).read_unaligned();
                Reg2(reg(core::array::from_fn(|j| x[2 * j])), reg(core::array::from_fn(|j| x[2 * j + 1])))
            }
        }
        #[inline(always)]
        pub unsafe fn vst2q_u32(p: *mut u32, v: Reg2) {
            unsafe {
                let (a, b) = (arr(v.0), arr(v.1));
                let x: [u32; 2 * $l] = core::array::from_fn(|j| if j % 2 == 0 { a[j / 2] } else { b[j / 2] });
                (p as *mut [u32; 2 * $l]).write_unaligned(x);
            }
        }
        /// Each lane's top bit, lane `j` bit `j`, where the target has no one instruction of it.
        #[inline(always)]
        pub unsafe fn mask_bits(a: Reg) -> u32 {
            unsafe { arr(a).iter().enumerate().fold(0, |b, (j, &x)| b | (x >> 31) << j) }
        }
        /// `$l` bytes from `p`, each widened to its lane: zero-extended (`vldw_u8`) or sign-extended (`vldw_s8`).
        #[inline(always)]
        pub unsafe fn vldw_u8(p: *const u8) -> Reg {
            unsafe { reg((p as *const [u8; $l]).read_unaligned().map(u32::from)) }
        }
        #[inline(always)]
        pub unsafe fn vldw_s8(p: *const u8) -> Reg {
            unsafe { reg((p as *const [i8; $l]).read_unaligned().map(|x| x as i32 as u32)) }
        }
        /// Each lane's signed view and back: the same bits.
        #[inline(always)]
        pub unsafe fn vreinterpretq_s32_u32(a: Reg) -> RegI {
            a
        }
        #[inline(always)]
        pub unsafe fn vreinterpretq_u32_s32(a: RegI) -> Reg {
            a
        }
        #[inline(always)]
        pub unsafe fn vreinterpretq_u8_u32(a: Reg) -> Reg {
            a
        }
    };
}
use lanes;

#[cfg(test)]
mod tests;
