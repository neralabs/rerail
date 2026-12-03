//! Sixteen byte lanes: the vector reads of a format 17 group's fields (AD-009: its steps' escapes), on NEON (aarch64)
//! and SSE2 (x86_64), each the target's baseline so nothing is chosen at run time, and the same on other targets a
//! lane at a time.

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

/// Sixteen bytes.
#[derive(Clone, Copy)]
pub struct B16(
    #[cfg(target_arch = "aarch64")] uint8x16_t,
    #[cfg(target_arch = "x86_64")] __m128i,
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))] [u8; 16],
);

/// 0, 1, …, 15.
const IOTA: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

impl B16 {
    /// The sixteen bytes from `at`.
    #[inline(always)]
    pub fn load(b: &[u8], at: usize) -> B16 {
        let b: &[u8; 16] = b[at..at + 16].try_into().unwrap();
        // SAFETY: 16 bytes, unaligned loads.
        #[cfg(target_arch = "aarch64")]
        return unsafe { B16(vld1q_u8(b.as_ptr())) };
        #[cfg(target_arch = "x86_64")]
        return unsafe { B16(_mm_loadu_si128(b.as_ptr().cast())) };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return B16(*b);
    }
    /// The lanes whose index plus `base` lies in `lo..=hi`, the rest zero.
    #[inline(always)]
    pub fn keep(self, base: u8, lo: u8, hi: u8) -> B16 {
        // SAFETY: the target's baseline.
        #[cfg(target_arch = "aarch64")]
        return unsafe {
            let idx = vaddq_u8(vld1q_u8(IOTA.as_ptr()), vdupq_n_u8(base));
            B16(vandq_u8(self.0, vandq_u8(vcgeq_u8(idx, vdupq_n_u8(lo)), vcleq_u8(idx, vdupq_n_u8(hi)))))
        };
        // Unsigned: `max(a, lo) == a` and `min(a, hi) == a`.
        #[cfg(target_arch = "x86_64")]
        return unsafe {
            let idx = _mm_add_epi8(_mm_loadu_si128(IOTA.as_ptr().cast()), _mm_set1_epi8(base as i8));
            let ge = _mm_cmpeq_epi8(_mm_max_epu8(idx, _mm_set1_epi8(lo as i8)), idx);
            let le = _mm_cmpeq_epi8(_mm_min_epu8(idx, _mm_set1_epi8(hi as i8)), idx);
            B16(_mm_and_si128(self.0, _mm_and_si128(ge, le)))
        };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return B16(core::array::from_fn(|j| {
            let i = (j as u8).wrapping_add(base);
            if (lo..=hi).contains(&i) { self.0[j] } else { 0 }
        }));
    }
    /// The lanes' sum.
    #[inline(always)]
    pub fn sum(self) -> u32 {
        // SAFETY: the target's baseline.
        #[cfg(target_arch = "aarch64")]
        return unsafe { u32::from(vaddlvq_u8(self.0)) };
        #[cfg(target_arch = "x86_64")]
        return unsafe {
            let s = _mm_sad_epu8(self.0, _mm_setzero_si128());
            (_mm_cvtsi128_si32(s) + _mm_cvtsi128_si32(_mm_unpackhi_epi64(s, s))) as u32
        };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return self.0.iter().map(|&b| u32::from(b)).sum();
    }
    /// Whether a lane is `x`.
    #[inline(always)]
    pub fn has(self, x: u8) -> bool {
        // SAFETY: the target's baseline.
        #[cfg(target_arch = "aarch64")]
        return unsafe { vmaxvq_u8(vceqq_u8(self.0, vdupq_n_u8(x))) != 0 };
        #[cfg(target_arch = "x86_64")]
        return unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_set1_epi8(x as i8))) != 0 };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return self.0.contains(&x);
    }
    /// Bit `j`: lane `j` is at least `x`.
    #[inline(always)]
    pub fn ge(self, x: u8) -> u32 {
        // SAFETY: the target's baseline.
        #[cfg(target_arch = "aarch64")]
        return unsafe { mask(vcgeq_u8(self.0, vdupq_n_u8(x))) };
        // Unsigned: `max(a, x) == a`.
        #[cfg(target_arch = "x86_64")]
        return unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_max_epu8(self.0, _mm_set1_epi8(x as i8)), self.0)) as u32 & 0xffff };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return (0..16).fold(0, |m, j| m | u32::from(self.0[j] >= x) << j);
    }
}

/// A NEON compare's lanes (all ones or none) as sixteen bits.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn mask(v: uint8x16_t) -> u32 {
    // SAFETY: the target's baseline.
    unsafe {
        const BITS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let b = vandq_u8(v, vld1q_u8(BITS.as_ptr()));
        u32::from(vaddv_u8(vget_low_u8(b))) | u32::from(vaddv_u8(vget_high_u8(b))) << 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanes_are_their_bytes() {
        let bytes: [u8; 20] = core::array::from_fn(|j| (j as u8).wrapping_mul(37).wrapping_add(200));
        let v = B16::load(&bytes, 3);
        let b = &bytes[3..19];
        for x in [0, 1, 100, 200, 240, 255] {
            assert_eq!(v.ge(x), (0..16).fold(0, |m, j| m | u32::from(b[j] >= x) << j));
        }
        for (base, lo, hi) in [(0, 1, 5), (1, 1, 15), (16, 17, 30), (32, 33, 47), (0, 0, 255), (5, 30, 40)] {
            let kept: Vec<u8> = (0..16).map(|j| if (lo..=hi).contains(&((j as u8).wrapping_add(base))) { b[j] } else { 0 }).collect();
            let v = v.keep(base, lo, hi);
            assert_eq!(v.sum(), kept.iter().map(|&x| u32::from(x)).sum::<u32>(), "{base} {lo} {hi}");
            for x in [0, 255, b[3]] {
                assert_eq!(v.has(x), kept.contains(&x), "{base} {lo} {hi} {x}");
            }
        }
    }
}
