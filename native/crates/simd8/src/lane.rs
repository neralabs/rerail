//! A warp lane's block (decision 0726): tier 1's warp passes take `M::BITS` bytes a lane, their masks a word of that
//! many bits (`u16`, `u32` or `u64`), each lane's block made of words of the device's own width (`<ukl/lane.h>`). Each
//! module is `portable`'s operations on a block of its lane's bytes, so the generated passes (`w16`, `w32`, `w64` in a
//! grammar's tier 1) are the same text at every width, and run on the CPU at each, a lane a warp
//! (`rerail_simd8::warp`).

macro_rules! lane {
    ($name:ident, $n:literal, $m:ty, $n1:literal, $n2:literal, $n3:literal) => {
        #[doc = concat!("A lane of ", stringify!($n), " bytes, its masks `", stringify!($m), "`.")]
        pub mod $name {
            use rerail_simd::prelude::*;
            use rerail_simd::{Mask, Simd};

            /// A lane's mask: a bit a byte of its block.
            pub type M = $m;
            /// A lane's bytes.
            pub const BYTES: usize = $n;
            /// A lane's block.
            pub type V = Simd<u8, $n>;

            #[inline(always)]
            fn ones(m: Mask<i8, $n>) -> V {
                // SAFETY: a mask's lanes are -1 or 0, as bytes `0xff` or 0; `i8` and `u8` arrays have one layout.
                V::from_array(unsafe { core::mem::transmute::<[i8; $n], [u8; $n]>(m.to_int().to_array()) })
            }

            /// The block at `b`.
            #[inline(always)]
            pub fn load(b: &[u8; $n]) -> V {
                V::from_array(*b)
            }

            /// The last bytes of a block's 64-byte table (`portable`'s), a lane's.
            #[inline(always)]
            pub fn tail(t: &[u8; 64]) -> V {
                V::from_array(t[64 - $n..].try_into().expect("a lane's bytes"))
            }

            /// Each byte is `x`.
            #[inline(always)]
            pub fn splat(x: u8) -> V {
                V::splat(x)
            }

            /// Byte by byte, `a & b`.
            #[inline(always)]
            pub fn and(a: V, b: V) -> V {
                a & b
            }

            /// Byte by byte, `a | b`.
            #[inline(always)]
            pub fn or(a: V, b: V) -> V {
                a | b
            }

            /// Byte by byte, `a ^ b`.
            #[inline(always)]
            pub fn xor(a: V, b: V) -> V {
                a ^ b
            }

            /// Each byte's high nibble.
            #[inline(always)]
            pub fn high_nibbles(a: V) -> V {
                a >> V::splat(4)
            }

            /// Each byte's low nibble.
            #[inline(always)]
            pub fn low_nibbles(a: V) -> V {
                a & V::splat(15)
            }

            /// Byte by byte, `table[i]` for each `i` of `idx` (16 or more: 0), 16 bytes at a time.
            #[inline(always)]
            pub fn lookup_16(idx: V, table: &[u8; 16]) -> V {
                let t = Simd::<u8, 16>::from_array(*table);
                let i = idx.to_array();
                let mut o = [0u8; $n];
                for k in 0..$n / 16 {
                    let q: [u8; 16] = i[16 * k..16 * k + 16].try_into().expect("16 bytes");
                    t.swizzle_dyn(Simd::from_array(q)).copy_to_slice(&mut o[16 * k..16 * k + 16]);
                }
                V::from_array(o)
            }

            /// Bit `i`: byte `i` is not 0.
            #[inline(always)]
            pub fn nonzero(a: V) -> M {
                a.simd_ne(V::splat(0)).to_bitmask() as M
            }

            /// Bit `i`: byte `i`'s high bit.
            #[inline(always)]
            pub fn to_bitmask(a: V) -> M {
                a.simd_ge(V::splat(0x80)).to_bitmask() as M
            }

            /// True where `a & b` is not zero.
            #[inline(always)]
            pub fn test(a: V, b: V) -> V {
                ones((a & b).simd_ne(V::splat(0)))
            }

            /// True where a byte is `x` or above, unsigned.
            #[inline(always)]
            pub fn ge(a: V, x: u8) -> V {
                ones(a.simd_ge(V::splat(x)))
            }

            /// Each byte's `k`th byte before it (1, 2 or 3), the first `k` from the end of `before`.
            #[inline(always)]
            pub fn prev(a: V, before: V, k: usize) -> V {
                match k {
                    1 => a.shift_elements_right::<1>(0) | before.shift_elements_left::<$n1>(0),
                    2 => a.shift_elements_right::<2>(0) | before.shift_elements_left::<$n2>(0),
                    3 => a.shift_elements_right::<3>(0) | before.shift_elements_left::<$n3>(0),
                    _ => unreachable!("prev of 1, 2 or 3 bytes"),
                }
            }

            /// Byte by byte, `a - b` saturated at 0.
            #[inline(always)]
            pub fn gt_bits(a: V, b: V) -> V {
                a.saturating_sub(b)
            }

            /// Bit `i`: byte `i` is `x`.
            #[inline(always)]
            pub fn eq_mask(a: V, x: u8) -> M {
                a.simd_eq(V::splat(x)).to_bitmask() as M
            }

            /// Each byte's classes by the nibble tables: `lo[b & 15] & hi[b >> 4]`.
            #[inline(always)]
            pub fn classify(a: V, lo: &[u8; 16], hi: &[u8; 16]) -> V {
                lookup_16(low_nibbles(a), lo) & lookup_16(high_nibbles(a), hi)
            }
        }
    };
}

lane!(lane16, 16, u16, 15, 14, 13);
lane!(lane32, 32, u32, 31, 30, 29);
lane!(lane64, 64, u64, 63, 62, 61);

#[cfg(test)]
mod tests {
    use crate::portable as p;

    /// Each lane's operations are `portable`'s on the lane's bytes, at every width.
    #[test]
    fn each_lane_is_portables_on_its_bytes() {
        let lo: [u8; 16] = core::array::from_fn(|i| (i as u8).wrapping_mul(29) ^ 0x5a);
        let hi: [u8; 16] = core::array::from_fn(|i| (i as u8).wrapping_mul(71) ^ 0xa5);
        let t: [u8; 64] = core::array::from_fn(|i| (i as u8).wrapping_mul(13));
        for seed in 0..8u8 {
            let a: [u8; 64] = core::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(seed.wrapping_mul(64)));
            let b: [u8; 64] = core::array::from_fn(|i| (i as u8).wrapping_mul(11) ^ seed.wrapping_mul(3));
            let (pa, pb) = (p::load(&a), p::load(&b));
            macro_rules! at {
                ($l:ident) => {{
                    use super::$l as l;
                    let n = l::BYTES;
                    let low = |x: u64| (x & (u64::MAX >> (64 - n))) as l::M;
                    let bytes = |v: p::V| -> l::V { l::load(v.to_array()[..n].try_into().expect("a lane")) };
                    // A lane's block is the first `n` bytes of a 64-byte one; `prev` reads the end of `before`.
                    let (la, lb) = (bytes(pa), bytes(pb));
                    let same = |x: l::V, y: p::V, what: &str| assert_eq!(x.to_array()[..], y.to_array()[..n], "{what} at {n}");
                    same(l::and(la, lb), p::and(pa, pb), "and");
                    same(l::or(la, lb), p::or(pa, pb), "or");
                    same(l::xor(la, lb), p::xor(pa, pb), "xor");
                    same(l::high_nibbles(la), p::high_nibbles(pa), "high_nibbles");
                    same(l::low_nibbles(la), p::low_nibbles(pa), "low_nibbles");
                    same(l::lookup_16(l::low_nibbles(la), &lo), p::lookup_16(p::low_nibbles(pa), &lo), "lookup_16");
                    same(l::classify(la, &lo, &hi), p::classify(pa, &lo, &hi), "classify");
                    same(l::test(la, lb), p::test(pa, pb), "test");
                    same(l::ge(la, 0x90), p::ge(pa, 0x90), "ge");
                    same(l::gt_bits(la, lb), p::gt_bits(pa, pb), "gt_bits");
                    same(l::splat(7), p::splat(7), "splat");
                    assert_eq!(l::tail(&t).to_array()[..], t[64 - n..], "tail at {n}");
                    let before: [u8; 64] = core::array::from_fn(|i| b[(i + n) % 64]);
                    let lbefore = l::load(before[64 - n..].try_into().expect("a lane"));
                    for k in 1..=3 {
                        same(l::prev(la, lbefore, k), p::prev(pa, p::load(&before), k), "prev");
                    }
                    for v in 0..=255u8 {
                        assert_eq!(l::eq_mask(la, v), low(p::eq_mask(pa, v)), "eq_mask {v:#x} at {n}");
                    }
                    assert_eq!(l::nonzero(la), low(p::nonzero(pa)), "nonzero at {n}");
                    assert_eq!(l::to_bitmask(l::ge(la, 0x90)), low(p::to_bitmask(p::ge(pa, 0x90))), "to_bitmask at {n}");
                }};
            }
            at!(lane16);
            at!(lane32);
            at!(lane64);
        }
    }
}
