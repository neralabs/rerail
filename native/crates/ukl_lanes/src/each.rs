//! The operations every target that names NEON's operations on its own registers writes the same way (`x86`,
//! `wasm`): those of a register's lanes one at a time, or that move lanes.

/// The operations of a register of `$l` lanes that are its lanes' one at a time, or that move lanes: written once,
/// over the register as an array of its lanes (`arr`, `reg`), for each target that names NEON's operations on its own
/// registers (`x86`, `wasm`). LLVM writes each as the target's
/// shuffles and extracts where it has them.
#[cfg(any(target_arch = "x86_64", target_arch = "wasm32"))]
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
#[cfg(any(target_arch = "x86_64", target_arch = "wasm32"))]
pub(crate) use lanes;

/// Each operation held to its lanes' meaning (NEON's, `rerail_ukl_vec::rs`'s vocabulary), lane by lane: the tests of
/// module `$m` of `$l` lanes, run where `$has` says the processor has its features (`x86/tests.rs`, `wasm/tests.rs`).
#[cfg(test)]
macro_rules! vocabulary {
    ($name:ident, $m:ident, $l:literal, $has:path) => {
        #[test]
        fn $name() {
            use super::$m::*;
            if !$has() {
                std::eprintln!("{}: the processor has not its features; not run", stringify!($m));
                return;
            }
            const V: [u32; 12] = [0, 1, 2, 31, 32, 0x7fff_ffff, 0x8000_0000, 0x8000_0001, 0xffff_fffe, 0xffff_ffff, 0x1234_5678, 0xdead_beef];
            let lanes = |k: usize| -> [u32; $l] { core::array::from_fn(|j| V[(j * 7 + k * 5) % V.len()]) };
            let mask = |b: bool| if b { u32::MAX } else { 0 };
            unsafe {
                for k in 0..V.len() {
                    let (x, y, z) = (lanes(k), lanes(k + 3), lanes(k + 7));
                    let (a, b, c) = (reg(x), reg(y), reg(z));
                    let each = |r: Reg, f: &dyn Fn(usize) -> u32, what: &str| {
                        let got = arr(r);
                        for j in 0..$l {
                            assert_eq!(got[j], f(j), "{what} lane {j}: {:#x} {:#x} {:#x}", x[j], y[j], z[j]);
                        }
                    };
                    each(vaddq_u32(a, b), &|j| x[j].wrapping_add(y[j]), "add");
                    each(vsubq_u32(a, b), &|j| x[j].wrapping_sub(y[j]), "sub");
                    each(vmulq_u32(a, b), &|j| x[j].wrapping_mul(y[j]), "mul");
                    each(vmlaq_u32(a, b, c), &|j| x[j].wrapping_add(y[j].wrapping_mul(z[j])), "mla");
                    each(vmulhiq_u32(a, b), &|j| ((u64::from(x[j]) * u64::from(y[j])) >> 32) as u32, "mulhi");
                    each(vandq_u32(a, b), &|j| x[j] & y[j], "and");
                    each(vorrq_u32(a, b), &|j| x[j] | y[j], "orr");
                    each(veorq_u32(a, b), &|j| x[j] ^ y[j], "eor");
                    each(vbicq_u32(a, b), &|j| x[j] & !y[j], "bic");
                    each(vmvnq_u32(a), &|j| !x[j], "mvn");
                    each(vbslq_u32(a, b, c), &|j| (x[j] & y[j]) | (!x[j] & z[j]), "bsl");
                    each(vmaxq_u32(a, b), &|j| x[j].max(y[j]), "max");
                    each(vminq_u32(a, b), &|j| x[j].min(y[j]), "min");
                    each(vceqq_u32(a, b), &|j| mask(x[j] == y[j]), "ceq");
                    each(vceqq_u32(a, a), &|_| u32::MAX, "ceq self");
                    each(vceqzq_u32(a), &|j| mask(x[j] == 0), "ceqz");
                    each(vtstq_u32(a, b), &|j| mask(x[j] & y[j] != 0), "tst");
                    each(vcltq_u32(a, b), &|j| mask(x[j] < y[j]), "clt");
                    each(vcleq_u32(a, b), &|j| mask(x[j] <= y[j]), "cle");
                    each(vcgtq_u32(a, b), &|j| mask(x[j] > y[j]), "cgt");
                    each(vcgeq_u32(a, b), &|j| mask(x[j] >= y[j]), "cge");
                    let (sx, sy) = (|j: usize| x[j] as i32, |j: usize| y[j] as i32);
                    each(vcltq_s32(a, b), &|j| mask(sx(j) < sy(j)), "clt s");
                    each(vcleq_s32(a, b), &|j| mask(sx(j) <= sy(j)), "cle s");
                    each(vcgtq_s32(a, b), &|j| mask(sx(j) > sy(j)), "cgt s");
                    each(vcgeq_s32(a, b), &|j| mask(sx(j) >= sy(j)), "cge s");
                    each(vnegq_s32(a), &|j| x[j].wrapping_neg(), "neg");
                    each(vsubq_s32(a, b), &|j| x[j].wrapping_sub(y[j]), "sub s");
                    // Shifts by each lane's signed count, -40..40: NEON's, a count past 31 either way 0 (the sign).
                    let counts: [u32; $l] = core::array::from_fn(|j| ((j as i32 * 11 + k as i32 * 3) % 81 - 40) as u32);
                    let cs = reg(counts);
                    let shl = |v: u32, c: i32| if c >= 32 || c <= -32 { 0 } else if c >= 0 { v << c } else { v >> -c };
                    let sshl = |v: i32, c: i32| if c >= 32 { 0 } else if c >= 0 { (v << c) as u32 } else if c <= -32 { (v >> 31) as u32 } else { (v >> -c) as u32 };
                    each(vshlq_u32(a, cs), &|j| shl(x[j], counts[j] as i32), "shl");
                    each(vshlq_s32(a, cs), &|j| sshl(x[j] as i32, counts[j] as i32), "shl s");
                    each(vshlq_n_u32::<5>(a), &|j| x[j] << 5, "shl n");
                    each(vshrq_n_u32::<7>(a), &|j| x[j] >> 7, "shr n");
                    each(vshrq_n_u32::<32>(a), &|_| 0, "shr 32");
                    each(vshrq_n_s32::<3>(a), &|j| ((x[j] as i32) >> 3) as u32, "shr n s");
                    each(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(a)))), &|j| x[j].count_ones(), "popcount");
                    each(vclzq_u32(a), &|j| x[j].leading_zeros(), "clz");
                    each(vuzp1q_u32(a, b), &|j| if j < $l / 2 { x[2 * j] } else { y[2 * j - $l] }, "uzp1");
                    each(vuzp2q_u32(a, b), &|j| if j < $l / 2 { x[2 * j + 1] } else { y[2 * j + 1 - $l] }, "uzp2");
                    each(vdupq_n_u32(x[0]), &|_| x[0], "dup");
                    each(vsetq_lane_u32::<3>(77, a), &|j| if j == 3 { 77 } else { x[j] }, "set lane");
                    assert_eq!(vgetq_lane_u32::<{ $l - 3 }>(a), x[$l - 3], "get lane");
                    assert_eq!(vmaxvq_u32(a), x.iter().copied().max().unwrap(), "maxv");
                    assert_eq!(vminvq_u32(a), x.iter().copied().min().unwrap(), "minv");
                    assert_eq!(vaddvq_u32(a), x.iter().fold(0u32, |s, &v| s.wrapping_add(v)), "addv");
                    let bits = x.iter().enumerate().fold(0u32, |s, (j, &v)| s | (v >> 31) << j);
                    assert_eq!(vmaskq_u32(a), bits, "mask");
                    assert_eq!(mask_bits(a), bits, "mask bits");
                    // Loads and stores: consecutive words, pairs, narrow lanes.
                    let words: [u32; 2 * $l] = core::array::from_fn(|j| if j < $l { x[j] } else { y[j - $l] });
                    each(vld1q_u32(words.as_ptr().add(1)), &|j| words[j + 1], "ld1");
                    let mut out = [0u32; 2 * $l];
                    vst1q_u32(out.as_mut_ptr().add(1), a);
                    assert_eq!(&out[1..$l + 1], &x[..], "st1");
                    let p = vld2q_u32(words.as_ptr());
                    each(p.0, &|j| words[2 * j], "ld2 even");
                    each(p.1, &|j| words[2 * j + 1], "ld2 odd");
                    vst2q_u32(out.as_mut_ptr(), p);
                    assert_eq!(out, words, "st2");
                    let halves: [u16; $l] = core::array::from_fn(|j| x[j] as u16);
                    each(vmovl_u16(vld1_u16(halves.as_ptr())), &|j| u32::from(halves[j]), "ld1 u16");
                    each(vmovl_s16(vld1_s16(halves.as_ptr() as *const i16)), &|j| halves[j] as i16 as i32 as u32, "ld1 s16");
                    let mut h = [0u16; $l];
                    vst1_u16(h.as_mut_ptr(), vmovn_u32(a));
                    assert_eq!(h, halves, "st1 u16");
                    let bytes: [u8; $l] = core::array::from_fn(|j| x[j] as u8);
                    each(vldw_u8(bytes.as_ptr()), &|j| u32::from(bytes[j]), "ldw u8");
                    each(vldw_s8(bytes.as_ptr()), &|j| bytes[j] as i8 as i32 as u32, "ldw s8");
                    each(vld1q_lane_u32::<2>(&99u32, a), &|j| if j == 2 { 99 } else { x[j] }, "ld1 lane");
                    let mut one = 0u32;
                    vst1q_lane_u32::<{ $l / 2 }>(&mut one, a);
                    assert_eq!(one, x[$l / 2], "st1 lane");
                }
            }
        }
    };
}
#[cfg(test)]
pub(crate) use vocabulary;
