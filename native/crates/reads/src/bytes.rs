//! Sixteen byte lanes: the vector reads of a format 17 group's fields (AD-009: its steps' escapes), on `rerail_simd`
//! (`std::simd`'s interface: NEON on aarch64, SSE2 on x86-64, a lane at a time elsewhere).

use rerail_simd::prelude::*;

/// Sixteen bytes.
#[derive(Clone, Copy)]
pub struct B16(u8x16);

/// 0, 1, …, 15.
const IOTA: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

impl B16 {
    /// The sixteen bytes from `at`.
    #[inline(always)]
    pub fn load(b: &[u8], at: usize) -> B16 {
        B16(u8x16::from_slice(&b[at..at + 16]))
    }
    /// The lanes whose index plus `base` lies in `lo..=hi`, the rest zero.
    #[inline(always)]
    pub fn keep(self, base: u8, lo: u8, hi: u8) -> B16 {
        let idx = u8x16::from_array(IOTA) + u8x16::splat(base);
        let inside = idx.simd_ge(u8x16::splat(lo)) & idx.simd_le(u8x16::splat(hi));
        B16(inside.select(self.0, u8x16::splat(0)))
    }
    /// The lanes' sum.
    #[inline(always)]
    pub fn sum(self) -> u32 {
        u32::from(self.0.cast::<u16>().reduce_sum())
    }
    /// Whether a lane is `x`.
    #[inline(always)]
    pub fn has(self, x: u8) -> bool {
        self.0.simd_eq(u8x16::splat(x)).any()
    }
    /// Bit `j`: lane `j` is at least `x`.
    #[inline(always)]
    pub fn ge(self, x: u8) -> u32 {
        self.0.simd_ge(u8x16::splat(x)).to_bitmask() as u32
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
