//! The lanes' operations as vector instructions (NEON on aarch64): each lanes' value of 32 or 64 bits is held as its
//! array, read and written by whole vector registers, so that the compiler keeps it in them, through branches and
//! loops, as the kernels' Rust holds its lanes (`uint32x4_t`). Each function gives `None` where the element, the
//! operation or the lanes have no vector form (other widths, a 64-bit product, lanes not a whole number of
//! registers, another target): the caller's scalar form then.

use crate::{Cmp, El, Op2};

#[cfg(target_arch = "aarch64")]
mod neon {
    use super::*;
    use core::arch::aarch64::*;

    /// `a`'s bits as `[W; N]`, `T` and `W` of one size.
    #[inline(always)]
    pub(super) fn as_<T: Copy, W: Copy, const N: usize>(a: [T; N]) -> [W; N] {
        // SAFETY: the caller's: `T` and `W` plain integers of one size.
        unsafe { core::mem::transmute_copy(&a) }
    }

    /// Each register of `a` and `b` (4 lanes of 32 bits), `f`'s.
    #[inline(always)]
    pub(super) fn each32<const N: usize>(a: [u32; N], b: [u32; N], f: impl Fn(uint32x4_t, uint32x4_t) -> uint32x4_t) -> [u32; N] {
        let mut r = [0u32; N];
        for c in 0..N / 4 {
            // SAFETY: `4 * c + 4 <= N`.
            unsafe { vst1q_u32(r.as_mut_ptr().add(4 * c), f(vld1q_u32(a.as_ptr().add(4 * c)), vld1q_u32(b.as_ptr().add(4 * c)))) };
        }
        r
    }

    /// Each register of `a` and `b` (2 lanes of 64 bits), `f`'s.
    #[inline(always)]
    pub(super) fn each64<const N: usize>(a: [u64; N], b: [u64; N], f: impl Fn(uint64x2_t, uint64x2_t) -> uint64x2_t) -> [u64; N] {
        let mut r = [0u64; N];
        for c in 0..N / 2 {
            // SAFETY: `2 * c + 2 <= N`.
            unsafe { vst1q_u64(r.as_mut_ptr().add(2 * c), f(vld1q_u64(a.as_ptr().add(2 * c)), vld1q_u64(b.as_ptr().add(2 * c)))) };
        }
        r
    }

    /// Each pair of 64-bit lanes' condition (all ones or none of 64 bits) as 32-bit words: 4 lanes a register.
    #[inline(always)]
    pub(super) fn words_of64<const N: usize>(a: [u64; N], b: [u64; N], f: impl Fn(uint64x2_t, uint64x2_t) -> uint64x2_t) -> [u32; N] {
        let mut r = [0u32; N];
        for c in 0..N / 4 {
            // SAFETY: `4 * c + 4 <= N`.
            unsafe {
                let lo = f(vld1q_u64(a.as_ptr().add(4 * c)), vld1q_u64(b.as_ptr().add(4 * c)));
                let hi = f(vld1q_u64(a.as_ptr().add(4 * c + 2)), vld1q_u64(b.as_ptr().add(4 * c + 2)));
                vst1q_u32(r.as_mut_ptr().add(4 * c), vcombine_u32(vmovn_u64(lo), vmovn_u64(hi)));
            }
        }
        r
    }

    /// 32-bit words' conditions widened (by their sign) to 64-bit lanes' masks.
    #[inline(always)]
    pub(super) fn wide_mask<const N: usize>(m: [u32; N]) -> [u64; N] {
        let mut r = [0u64; N];
        for c in 0..N / 4 {
            // SAFETY: `4 * c + 4 <= N`.
            unsafe {
                let w = vreinterpretq_s32_u32(vld1q_u32(m.as_ptr().add(4 * c)));
                vst1q_u64(r.as_mut_ptr().add(4 * c), vreinterpretq_u64_s64(vmovl_s32(vget_low_s32(w))));
                vst1q_u64(r.as_mut_ptr().add(4 * c + 2), vreinterpretq_u64_s64(vmovl_high_s32(w)));
            }
        }
        r
    }

    #[inline(always)]
    pub(super) fn bin32<const N: usize>(op: Op2, signed: bool, a: [u32; N], b: [u32; N]) -> Option<[u32; N]> {
        // SAFETY (each intrinsic): NEON is aarch64's baseline.
        unsafe {
            let s = |x: uint32x4_t| vreinterpretq_s32_u32(x);
            let u = |x: int32x4_t| vreinterpretq_u32_s32(x);
            // C's shift counts: modulo the element's bits (as `wrapping_shl`).
            let count = |y: uint32x4_t| s(vandq_u32(y, vdupq_n_u32(31)));
            Some(match op {
                Op2::Add => each32(a, b, |x, y| vaddq_u32(x, y)),
                Op2::Sub => each32(a, b, |x, y| vsubq_u32(x, y)),
                Op2::Mul => each32(a, b, |x, y| vmulq_u32(x, y)),
                Op2::And => each32(a, b, |x, y| vandq_u32(x, y)),
                Op2::Or => each32(a, b, |x, y| vorrq_u32(x, y)),
                Op2::Xor => each32(a, b, |x, y| veorq_u32(x, y)),
                Op2::Shl => each32(a, b, |x, y| vshlq_u32(x, count(y))),
                Op2::Shr if signed => each32(a, b, |x, y| u(vshlq_s32(s(x), vnegq_s32(count(y))))),
                Op2::Shr => each32(a, b, |x, y| vshlq_u32(x, vnegq_s32(count(y)))),
                Op2::Min if signed => each32(a, b, |x, y| u(vminq_s32(s(x), s(y)))),
                Op2::Min => each32(a, b, |x, y| vminq_u32(x, y)),
                Op2::Max if signed => each32(a, b, |x, y| u(vmaxq_s32(s(x), s(y)))),
                Op2::Max => each32(a, b, |x, y| vmaxq_u32(x, y)),
            })
        }
    }

    #[inline(always)]
    pub(super) fn bin64<const N: usize>(op: Op2, signed: bool, a: [u64; N], b: [u64; N]) -> Option<[u64; N]> {
        // SAFETY (each intrinsic): NEON is aarch64's baseline.
        unsafe {
            let s = |x: uint64x2_t| vreinterpretq_s64_u64(x);
            let u = |x: int64x2_t| vreinterpretq_u64_s64(x);
            let count = |y: uint64x2_t| s(vandq_u64(y, vdupq_n_u64(63)));
            let lt = |x: uint64x2_t, y: uint64x2_t| if signed { vcltq_s64(s(x), s(y)) } else { vcltq_u64(x, y) };
            Some(match op {
                Op2::Add => each64(a, b, |x, y| vaddq_u64(x, y)),
                Op2::Sub => each64(a, b, |x, y| vsubq_u64(x, y)),
                // No vector product of 64-bit lanes.
                Op2::Mul => return None,
                Op2::And => each64(a, b, |x, y| vandq_u64(x, y)),
                Op2::Or => each64(a, b, |x, y| vorrq_u64(x, y)),
                Op2::Xor => each64(a, b, |x, y| veorq_u64(x, y)),
                Op2::Shl => each64(a, b, |x, y| vshlq_u64(x, count(y))),
                Op2::Shr if signed => each64(a, b, |x, y| u(vshlq_s64(s(x), vnegq_s64(count(y))))),
                Op2::Shr => each64(a, b, |x, y| vshlq_u64(x, vnegq_s64(count(y)))),
                Op2::Min => each64(a, b, |x, y| vbslq_u64(lt(y, x), y, x)),
                Op2::Max => each64(a, b, |x, y| vbslq_u64(lt(x, y), y, x)),
            })
        }
    }

    #[inline(always)]
    pub(super) fn cmp32<const N: usize>(op: Cmp, signed: bool, a: [u32; N], b: [u32; N]) -> [u32; N] {
        // SAFETY (each intrinsic): NEON is aarch64's baseline.
        unsafe {
            let s = |x: uint32x4_t| vreinterpretq_s32_u32(x);
            match (op, signed) {
                (Cmp::Eq, _) => each32(a, b, |x, y| vceqq_u32(x, y)),
                (Cmp::Ne, _) => each32(a, b, |x, y| vmvnq_u32(vceqq_u32(x, y))),
                (Cmp::Lt, false) => each32(a, b, |x, y| vcltq_u32(x, y)),
                (Cmp::Le, false) => each32(a, b, |x, y| vcleq_u32(x, y)),
                (Cmp::Gt, false) => each32(a, b, |x, y| vcgtq_u32(x, y)),
                (Cmp::Ge, false) => each32(a, b, |x, y| vcgeq_u32(x, y)),
                (Cmp::Lt, true) => each32(a, b, |x, y| vcltq_s32(s(x), s(y))),
                (Cmp::Le, true) => each32(a, b, |x, y| vcleq_s32(s(x), s(y))),
                (Cmp::Gt, true) => each32(a, b, |x, y| vcgtq_s32(s(x), s(y))),
                (Cmp::Ge, true) => each32(a, b, |x, y| vcgeq_s32(s(x), s(y))),
            }
        }
    }

    #[inline(always)]
    pub(super) fn cmp64<const N: usize>(op: Cmp, signed: bool, a: [u64; N], b: [u64; N]) -> [u32; N] {
        // SAFETY (each intrinsic): NEON is aarch64's baseline.
        unsafe {
            let s = |x: uint64x2_t| vreinterpretq_s64_u64(x);
            let not = |x: uint64x2_t| veorq_u64(x, vdupq_n_u64(u64::MAX));
            match (op, signed) {
                (Cmp::Eq, _) => words_of64(a, b, |x, y| vceqq_u64(x, y)),
                (Cmp::Ne, _) => words_of64(a, b, |x, y| not(vceqq_u64(x, y))),
                (Cmp::Lt, false) => words_of64(a, b, |x, y| vcltq_u64(x, y)),
                (Cmp::Le, false) => words_of64(a, b, |x, y| vcleq_u64(x, y)),
                (Cmp::Gt, false) => words_of64(a, b, |x, y| vcgtq_u64(x, y)),
                (Cmp::Ge, false) => words_of64(a, b, |x, y| vcgeq_u64(x, y)),
                (Cmp::Lt, true) => words_of64(a, b, |x, y| vcltq_s64(s(x), s(y))),
                (Cmp::Le, true) => words_of64(a, b, |x, y| vcleq_s64(s(x), s(y))),
                (Cmp::Gt, true) => words_of64(a, b, |x, y| vcgtq_s64(s(x), s(y))),
                (Cmp::Ge, true) => words_of64(a, b, |x, y| vcgeq_s64(s(x), s(y))),
            }
        }
    }
}

/// Each lane's `op` of `a` and `b`, as vector instructions.
#[inline(always)]
pub fn bin<T: El, const N: usize>(op: Op2, a: [T; N], b: [T; N]) -> Option<[T; N]> {
    #[cfg(target_arch = "aarch64")]
    {
        use neon::*;
        if T::BITS == 32 && N % 4 == 0 {
            return bin32(op, T::SIGNED, as_(a), as_(b)).map(as_);
        }
        if T::BITS == 64 && N % 4 == 0 {
            return bin64(op, T::SIGNED, as_(a), as_(b)).map(as_);
        }
    }
    let _ = (op, a, b);
    None
}

/// Each lane's comparison `op` of `a` and `b`, as words all ones where true.
#[inline(always)]
pub fn cmp<T: El, const N: usize>(op: Cmp, a: [T; N], b: [T; N]) -> Option<[u32; N]> {
    #[cfg(target_arch = "aarch64")]
    {
        use neon::*;
        if T::BITS == 32 && N % 4 == 0 {
            return Some(cmp32(op, T::SIGNED, as_(a), as_(b)));
        }
        if T::BITS == 64 && N % 4 == 0 {
            return Some(cmp64(op, T::SIGNED, as_(a), as_(b)));
        }
    }
    let _ = (op, a, b);
    None
}

/// Each lane's `a` where its word of `m` is all ones, else its `b`.
#[inline(always)]
pub fn sel<T: El, const N: usize>(m: [u32; N], a: [T; N], b: [T; N]) -> Option<[T; N]> {
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        use neon::*;
        if T::BITS == 32 && N % 4 == 0 {
            let (a, b): ([u32; N], [u32; N]) = (as_(a), as_(b));
            let mut r = [0u32; N];
            for c in 0..N / 4 {
                // SAFETY: `4 * c + 4 <= N`; NEON is aarch64's baseline.
                unsafe {
                    let k = vld1q_u32(m.as_ptr().add(4 * c));
                    vst1q_u32(r.as_mut_ptr().add(4 * c), vbslq_u32(k, vld1q_u32(a.as_ptr().add(4 * c)), vld1q_u32(b.as_ptr().add(4 * c))));
                }
            }
            return Some(as_(r));
        }
        if T::BITS == 64 && N % 4 == 0 {
            let (k, a, b): ([u64; N], [u64; N], [u64; N]) = (wide_mask(m), as_(a), as_(b));
            let mut r = [0u64; N];
            for c in 0..N / 2 {
                // SAFETY: `2 * c + 2 <= N`; NEON is aarch64's baseline.
                unsafe {
                    let k = vld1q_u64(k.as_ptr().add(2 * c));
                    vst1q_u64(r.as_mut_ptr().add(2 * c), vbslq_u64(k, vld1q_u64(a.as_ptr().add(2 * c)), vld1q_u64(b.as_ptr().add(2 * c))));
                }
            }
            return Some(as_(r));
        }
    }
    let _ = (m, a, b);
    None
}

/// C's conversion of each lane from `T` to `W` where both are 32 or 64 bits.
#[inline(always)]
pub fn cast<T: El, W: El, const N: usize>(a: [T; N]) -> Option<[W; N]> {
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        use neon::*;
        if N % 4 != 0 {
            return None;
        }
        match (T::BITS, W::BITS) {
            (32, 32) | (64, 64) => return Some(as_(a)),
            (32, 64) => {
                let a: [u32; N] = as_(a);
                let mut r = [0u64; N];
                for c in 0..N / 4 {
                    // SAFETY: `4 * c + 4 <= N`; NEON is aarch64's baseline.
                    unsafe {
                        let x = vld1q_u32(a.as_ptr().add(4 * c));
                        // A signed source widens by its sign (C's conversion), an unsigned one by zeros.
                        let (lo, hi) = if T::SIGNED {
                            let x = vreinterpretq_s32_u32(x);
                            (vreinterpretq_u64_s64(vmovl_s32(vget_low_s32(x))), vreinterpretq_u64_s64(vmovl_high_s32(x)))
                        } else {
                            (vmovl_u32(vget_low_u32(x)), vmovl_high_u32(x))
                        };
                        vst1q_u64(r.as_mut_ptr().add(4 * c), lo);
                        vst1q_u64(r.as_mut_ptr().add(4 * c + 2), hi);
                    }
                }
                return Some(as_(r));
            }
            (64, 32) => {
                let a: [u64; N] = as_(a);
                let mut r = [0u32; N];
                for c in 0..N / 4 {
                    // SAFETY: `4 * c + 4 <= N`; NEON is aarch64's baseline.
                    unsafe {
                        let (lo, hi) = (vld1q_u64(a.as_ptr().add(4 * c)), vld1q_u64(a.as_ptr().add(4 * c + 2)));
                        vst1q_u32(r.as_mut_ptr().add(4 * c), vcombine_u32(vmovn_u64(lo), vmovn_u64(hi)));
                    }
                }
                return Some(as_(r));
            }
            _ => {}
        }
    }
    let _ = a;
    None
}
