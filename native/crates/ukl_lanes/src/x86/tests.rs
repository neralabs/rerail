//! Each x86 operation held to its lanes' meaning (NEON's, `rerail_ukl_vec::rs`'s vocabulary), lane by lane, on
//! values that cross every edge (0, 1, the top bit, all ones, counts past 31 and negative ones); at each width the
//! processor has.

extern crate std;

/// The tests of one module (`$m`) of `$l` lanes.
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
                    assert_eq!(vgetq_lane_u32::<5>(a), x[5], "get lane");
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
                    vst1q_lane_u32::<4>(&mut one, a);
                    assert_eq!(one, x[4], "st1 lane");
                }
            }
        }
    };
}

vocabulary!(avx2_operations_are_neons_at_8_lanes, avx2, 8, super::avx2);
vocabulary!(avx512_operations_are_neons_at_16_lanes, avx512, 16, super::avx512);
