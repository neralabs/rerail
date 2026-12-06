//! Generic byte-lane vector helpers (`Bytes<N>`) over `rerail_simd`: the vector reads of a format 17 group's
//! fields (AD-009: `B16 = Bytes<16>` for 16-node groups, `B64 = Bytes<64>` for 64-byte cache lines), compiled to
//! NEON, AVX2, AVX-512, SSE2, or WASM SIMD from one lane-count-generic definition.

use rerail_simd::prelude::*;
use rerail_simd::{LaneCount, SupportedLaneCount};

/// `N` byte lanes (`Simd<u8, N>`), generic over lane width.
#[derive(Clone, Copy)]
pub struct Bytes<const N: usize>(Simd<u8, N>)
where
    LaneCount<N>: SupportedLaneCount;

/// Sixteen bytes (one format-17 node group).
pub type B16 = Bytes<16>;
/// Sixty-four bytes (one format-17 cache line).
pub type B64 = Bytes<64>;

impl<const N: usize> Bytes<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// `N` bytes from `at`.
    #[inline(always)]
    pub fn load(b: &[u8], at: usize) -> Self {
        Self(Simd::from_slice(&b[at..at + N]))
    }
    /// The lanes whose index plus `base` lies in `lo..=hi`, the rest zero.
    #[inline(always)]
    pub fn keep(self, base: u8, lo: u8, hi: u8) -> Self {
        let iota: [u8; N] = core::array::from_fn(|j| j as u8);
        let idx = Simd::from_array(iota) + Simd::splat(base);
        let inside = idx.simd_ge(Simd::splat(lo)) & idx.simd_le(Simd::splat(hi));
        Self(inside.select(self.0, Simd::splat(0)))
    }
    /// The lanes' sum.
    #[inline(always)]
    pub fn sum(self) -> u32 {
        u32::from(self.0.cast::<u16>().reduce_sum())
    }
    /// Whether a lane is `x`.
    #[inline(always)]
    pub fn has(self, x: u8) -> bool {
        self.0.simd_eq(Simd::splat(x)).any()
    }
    /// Bit `j`: lane `j` is at least `x`.
    #[inline(always)]
    pub fn ge(self, x: u8) -> u32 {
        self.0.simd_ge(Simd::splat(x)).to_bitmask() as u32
    }
    /// `N` bytes from `at`, zero past `b`'s end (a column's last nodes).
    #[inline(always)]
    pub fn load_within(b: &[u8], at: usize) -> Self {
        let (from, to) = (at.min(b.len()), (at + N).min(b.len()));
        if to - from == N { Self::load(b, at) } else { Self(Simd::load_or_default(&b[from..to])) }
    }
    /// The lanes.
    #[inline(always)]
    pub fn lanes(self) -> [u8; N] {
        self.0.to_array()
    }
    /// Bit `j`: lane `j`'s byte is in `set` (bit `b & 7` of byte `b >> 3`). Each half of the 32-byte bitset is
    /// looked up via `lookup16` (returns 0 for indices >= 16), combined, and masked against the lane's low-3-bit mask.
    #[inline(always)]
    pub fn in_set(self, set: &[u8; 32]) -> u32 {
        let at = self.0 >> 3u8;
        let lo_tbl: &[u8; 16] = set[..16].try_into().unwrap();
        let hi_tbl: &[u8; 16] = set[16..].try_into().unwrap();
        let low = at.lookup_table16(lo_tbl);
        let high = (at - Simd::splat(16)).lookup_table16(hi_tbl);
        let bit = (self.0 & Simd::splat(7)).lookup_table16(&BITS);
        ((low | high) & bit).simd_ne(Simd::splat(0)).to_bitmask() as u32
    }
}

impl Bytes<16> {
    /// The lanes' running sums: lane `j` the sum of lanes `0..=j`, in sixteen bits (at most 16 × 255). Four shifted
    /// adds (Hillis–Steele), each a byte shift of the 32 bytes the sixteen-bit lanes are (`ext`; `palignr`).
    #[inline(always)]
    pub fn prefix_sums(self) -> [u16; 16] {
        type W = Simd<u16, 16>;
        #[inline(always)]
        fn up<const K: usize>(w: W) -> W {
            // SAFETY: sixteen u16s and thirty-two u8s are the same 32 bytes, any value of either valid; the lanes are
            // little-endian (AArch64, x86-64), so a shift of `2 n` bytes moves each sixteen-bit lane up `n`.
            let bytes = u8x32::from_array(unsafe { core::mem::transmute::<[u16; 16], [u8; 32]>(w.to_array()) });
            W::from_array(unsafe { core::mem::transmute::<[u8; 32], [u16; 16]>(bytes.shift_elements_right::<K>(0).to_array()) })
        }
        let w: W = self.0.cast::<u16>();
        let w = w + up::<2>(w);
        let w = w + up::<4>(w);
        let w = w + up::<8>(w);
        (w + up::<16>(w)).to_array()
    }
}

/// Whether every byte of `b` is ASCII (design "Reference Graph in One Sweep", V3): 64 lanes at a time or-ed
/// together, their high bits tested once at the end.
pub fn ascii(b: &[u8]) -> bool {
    let (chunks, rest) = b.as_chunks::<64>();
    let mut any = u8x64::splat(0);
    for chunk in chunks {
        any |= u8x64::from_array(*chunk);
    }
    !any.simd_ge(u8x64::splat(0x80)).any() && rest.is_ascii()
}

/// Bit `j` of a byte, by `j` (`in_set`).
const BITS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 0, 0, 0, 0, 0, 0, 0, 0];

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

    #[test]
    fn sets_and_sums_are_the_lanes() {
        let bytes: [u8; 40] = core::array::from_fn(|j| (j as u8).wrapping_mul(97).wrapping_add(13));
        let sets: [[u8; 32]; 3] = [[0; 32], [255; 32], core::array::from_fn(|j| (j as u8).wrapping_mul(29) ^ 0x5a)];
        for at in [0, 5, 24] {
            let v = B16::load(&bytes, at);
            let b = &bytes[at..at + 16];
            for set in &sets {
                let want = (0..16).fold(0u32, |m, j| m | u32::from(set[usize::from(b[j] >> 3)] >> (b[j] & 7) & 1) << j);
                assert_eq!(v.in_set(set), want, "{at}");
            }
            let mut sum = 0u16;
            let want: Vec<u16> = b.iter().map(|&x| { sum += u16::from(x); sum }).collect();
            assert_eq!(v.prefix_sums().to_vec(), want, "{at}");
            assert_eq!(v.lanes(), <[u8; 16]>::try_from(b).unwrap());
        }
        assert_eq!(B16::load_within(&bytes, 30).lanes()[..10], bytes[30..40]);
        assert_eq!(B16::load_within(&bytes, 30).lanes()[10..], [0; 6]);
        assert_eq!(B16::load_within(&bytes, 50).lanes(), [0; 16]);
    }

    #[test]
    fn ascii_is_every_byte() {
        let text: Vec<u8> = (0..300u32).map(|j| (j * 7 % 128) as u8).collect();
        for len in [0, 1, 63, 64, 65, 200, 300] {
            assert!(ascii(&text[..len]));
            for at in [0, len / 2, len.saturating_sub(1)] {
                if at < len {
                    let mut t = text[..len].to_vec();
                    t[at] = 0xc3;
                    assert!(!ascii(&t), "{len} {at}");
                }
            }
        }
    }
}
