//! WebAssembly's 128-bit SIMD (`simd128`): a register of 4 lanes of 32 bits (`v128`), NEON's own shape, each
//! operation NEON's of the same name. What wasm has no instruction for is its lanes' one at a time: a shift by each
//! lane's own count (wasm shifts every lane by one count, taken mod the lanes' bits), and the leading zeros.
#![allow(clippy::missing_safety_doc)]

pub use core::arch::wasm32::v128;
use core::arch::wasm32::*;

/// A register: 4 lanes of 32 bits; its lanes signed (the same bits); 4 lanes of 16 bits (NEON's half register), in
/// a register's low 64 bits.
pub type Reg = v128;
pub type RegI = v128;
pub type Half = v128;

crate::each::lanes!(4);

/// Whether a lane is not 0, and whether every lane is (the prelude's `any` and `all`).
pub use core::arch::wasm32::{i32x4_all_true, v128_any_true};

#[inline(always)]
pub unsafe fn vdupq_n_u32(x: u32) -> Reg {
    u32x4_splat(x)
}
#[inline(always)]
pub unsafe fn vdupq_n_s32(x: i32) -> RegI {
    i32x4_splat(x)
}
#[inline(always)]
pub unsafe fn vld1q_u32(p: *const u32) -> Reg {
    unsafe { v128_load(p as *const v128) }
}
#[inline(always)]
pub unsafe fn vst1q_u32(p: *mut u32, a: Reg) {
    unsafe { v128_store(p as *mut v128, a) }
}

#[inline(always)]
pub unsafe fn vaddq_u32(a: Reg, b: Reg) -> Reg {
    i32x4_add(a, b)
}
#[inline(always)]
pub unsafe fn vsubq_u32(a: Reg, b: Reg) -> Reg {
    i32x4_sub(a, b)
}
#[inline(always)]
pub unsafe fn vsubq_s32(a: RegI, b: RegI) -> RegI {
    i32x4_sub(a, b)
}
#[inline(always)]
pub unsafe fn vnegq_s32(a: RegI) -> RegI {
    i32x4_neg(a)
}
#[inline(always)]
pub unsafe fn vmulq_u32(a: Reg, b: Reg) -> Reg {
    i32x4_mul(a, b)
}
/// `a + b * c`.
#[inline(always)]
pub unsafe fn vmlaq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
    i32x4_add(a, i32x4_mul(b, c))
}
/// Each lane's product's high 32 bits: the low two lanes' 64-bit products and the high two's, their high words.
#[inline(always)]
pub unsafe fn vmulhiq_u32(a: Reg, b: Reg) -> Reg {
    let lo = u64x2_extmul_low_u32x4(a, b);
    let hi = u64x2_extmul_high_u32x4(a, b);
    i32x4_shuffle::<1, 3, 5, 7>(lo, hi)
}

/// Phase 5 (E11): Fused 64-bit multiply sharing one `u64x2_extmul_{low,high}` pair for both low and high halves.
#[inline(always)]
pub unsafe fn vmul64_pair(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> (Reg, Reg) {
    let p0 = u64x2_extmul_low_u32x4(al, bl);
    let p1 = u64x2_extmul_high_u32x4(al, bl);
    let lo = i32x4_shuffle::<0, 2, 4, 6>(p0, p1);
    let hi0 = i32x4_shuffle::<1, 3, 5, 7>(p0, p1);
    let hi = i32x4_add(i32x4_add(hi0, i32x4_mul(al, bh)), i32x4_mul(bl, ah));
    (lo, hi)
}

#[inline(always)]
pub unsafe fn vandq_u32(a: Reg, b: Reg) -> Reg {
    v128_and(a, b)
}
#[inline(always)]
pub unsafe fn vorrq_u32(a: Reg, b: Reg) -> Reg {
    v128_or(a, b)
}
#[inline(always)]
pub unsafe fn veorq_u32(a: Reg, b: Reg) -> Reg {
    v128_xor(a, b)
}
/// `a & !b`.
#[inline(always)]
pub unsafe fn vbicq_u32(a: Reg, b: Reg) -> Reg {
    v128_andnot(a, b)
}
#[inline(always)]
pub unsafe fn vmvnq_u32(a: Reg) -> Reg {
    v128_not(a)
}
/// `m`'s bits of `a`, the others of `b`.
#[inline(always)]
pub unsafe fn vbslq_u32(m: Reg, a: Reg, b: Reg) -> Reg {
    v128_bitselect(a, b, m)
}
#[inline(always)]
pub unsafe fn vmaxq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_max(a, b)
}
#[inline(always)]
pub unsafe fn vminq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_min(a, b)
}

#[inline(always)]
pub unsafe fn vceqq_u32(a: Reg, b: Reg) -> Reg {
    i32x4_eq(a, b)
}
#[inline(always)]
pub unsafe fn vceqzq_u32(a: Reg) -> Reg {
    i32x4_eq(a, u32x4_splat(0))
}
/// Where `a & b` is not 0.
#[inline(always)]
pub unsafe fn vtstq_u32(a: Reg, b: Reg) -> Reg {
    i32x4_ne(v128_and(a, b), u32x4_splat(0))
}
#[inline(always)]
pub unsafe fn vcgtq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_gt(a, b)
}
#[inline(always)]
pub unsafe fn vcltq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_lt(a, b)
}
#[inline(always)]
pub unsafe fn vcgeq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_ge(a, b)
}
#[inline(always)]
pub unsafe fn vcleq_u32(a: Reg, b: Reg) -> Reg {
    u32x4_le(a, b)
}
#[inline(always)]
pub unsafe fn vcgtq_s32(a: RegI, b: RegI) -> Reg {
    i32x4_gt(a, b)
}
#[inline(always)]
pub unsafe fn vcltq_s32(a: RegI, b: RegI) -> Reg {
    i32x4_lt(a, b)
}
#[inline(always)]
pub unsafe fn vcgeq_s32(a: RegI, b: RegI) -> Reg {
    i32x4_ge(a, b)
}
#[inline(always)]
pub unsafe fn vcleq_s32(a: RegI, b: RegI) -> Reg {
    i32x4_le(a, b)
}

/// A shift by each lane's signed count `c`: left by `c`, or right (logical) by `-c`; a count past 31 gives 0. Wasm
/// shifts all lanes by one count: each lane's own.
#[inline(always)]
pub unsafe fn vshlq_u32(a: Reg, c: RegI) -> Reg {
    unsafe {
        let (a, c) = (arr(a), arr(c));
        reg(core::array::from_fn(|j| {
            let c = c[j] as i32;
            if c >= 32 || c <= -32 { 0 } else if c >= 0 { a[j] << c } else { a[j] >> -c }
        }))
    }
}
/// The same of signed lanes: a right shift arithmetic, past 31 the sign.
#[inline(always)]
pub unsafe fn vshlq_s32(a: RegI, c: RegI) -> RegI {
    unsafe {
        let (a, c) = (arr(a), arr(c));
        reg(core::array::from_fn(|j| {
            let (v, c) = (a[j] as i32, c[j] as i32);
            if c >= 32 { 0 } else if c >= 0 { (v << c) as u32 } else if c <= -32 { (v >> 31) as u32 } else { (v >> -c) as u32 }
        }))
    }
}
/// Shifts by a constant: wasm takes the count mod 32, NEON's right shift by 32 gives 0 (or the sign).
#[inline(always)]
pub unsafe fn vshlq_n_u32<const N: i32>(a: Reg) -> Reg {
    if N >= 32 { u32x4_splat(0) } else { i32x4_shl(a, N as u32) }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(a: Reg) -> Reg {
    if N >= 32 { u32x4_splat(0) } else { u32x4_shr(a, N as u32) }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(a: RegI) -> RegI {
    i32x4_shr(a, if N >= 32 { 31 } else { N as u32 })
}

/// Each byte's set bits; the sums of each pair of bytes, as 16-bit lanes; of each pair of those, as 32-bit lanes:
/// with them, each lane's set bits (`vpaddlq_u16(vpaddlq_u8(vcntq_u8(...)))`).
#[inline(always)]
pub unsafe fn vcntq_u8(a: Reg) -> Reg {
    i8x16_popcnt(a)
}
#[inline(always)]
pub unsafe fn vpaddlq_u8(a: Reg) -> Reg {
    u16x8_extadd_pairwise_u8x16(a)
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(a: Reg) -> Reg {
    u32x4_extadd_pairwise_u16x8(a)
}

/// Each lane's top bit, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn vmaskq_u32(a: Reg) -> u32 {
    u32::from(i32x4_bitmask(a))
}

/// 4 lanes of 16 bits from `p` (a register's low 64 bits); widened to 32 bits (zero- or sign-extended); a register's
/// lanes cut to 16 bits; and those stored to `p`.
#[inline(always)]
pub unsafe fn vld1_u16(p: *const u16) -> Half {
    unsafe { v128_load64_zero(p as *const u64) }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { v128_load64_zero(p as *const u64) }
}
#[inline(always)]
pub unsafe fn vmovl_u16(a: Half) -> Reg {
    u32x4_extend_low_u16x8(a)
}
#[inline(always)]
pub unsafe fn vmovl_s16(a: Half) -> RegI {
    i32x4_extend_low_i16x8(a)
}
#[inline(always)]
pub unsafe fn vmovn_u32(a: Reg) -> Half {
    i16x8_shuffle::<0, 2, 4, 6, 0, 2, 4, 6>(a, a)
}
#[inline(always)]
pub unsafe fn vst1_u16(p: *mut u16, a: Half) {
    unsafe { v128_store64_lane::<0>(a, p as *mut u64) }
}

/// Per-lane 32-bit popcount (`i8x16.popcnt` + 2× `extadd_pairwise`).
#[inline(always)]
pub unsafe fn vpopcntq_u32(a: Reg) -> Reg {
    unsafe { vpaddlq_u16(vpaddlq_u8(vcntq_u8(a))) }
}

// ============================================================================
// P9: Native SIMD128 f32 arithmetic/FMA & intra-register shuffles
// ============================================================================

#[inline(always)]
pub unsafe fn vfaddq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_add(a, b)
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_sub(a, b)
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_mul(a, b)
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_div(a, b)
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(a: Reg) -> Reg {
    f32x4_sqrt(a)
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(a: Reg, b: Reg, c: Reg) -> Reg {
    f32x4_add(f32x4_mul(a, b), c)
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_pmin(a, b)
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_pmax(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_eq(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_ne(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_lt(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_le(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_gt(a, b)
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32x4_ge(a, b)
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(a: Reg) -> Reg {
    f32x4_convert_i32x4(a)
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(a: Reg) -> Reg {
    f32x4_convert_u32x4(a)
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(a: Reg) -> Reg {
    i32x4_trunc_sat_f32x4(a)
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(a: Reg) -> Reg {
    u32x4_trunc_sat_f32x4(a)
}
/// Swap adjacent 32-bit lanes (`lane ^ 1`): single `i8x16.shuffle`.
#[inline(always)]
pub unsafe fn vshuf_xor1_u32(a: Reg) -> Reg {
    i32x4_shuffle::<1, 0, 3, 2>(a, a)
}
/// Swap 64-bit halves (`lane ^ 2`): single `i8x16.shuffle`.
#[inline(always)]
pub unsafe fn vshuf_xor2_u32(a: Reg) -> Reg {
    i32x4_shuffle::<2, 3, 0, 1>(a, a)
}
#[inline(always)]
pub unsafe fn vshuf_up1_u32(prev: Reg, cur: Reg) -> Reg {
    i32x4_shuffle::<3, 4, 5, 6>(prev, cur)
}
#[inline(always)]
pub unsafe fn vshuf_up1_first_u32(cur: Reg) -> Reg {
    i32x4_shuffle::<0, 0, 1, 2>(cur, cur)
}
#[inline(always)]
pub unsafe fn vshuf_up2_u32(prev: Reg, cur: Reg) -> Reg {
    i32x4_shuffle::<2, 3, 4, 5>(prev, cur)
}
#[inline(always)]
pub unsafe fn vshuf_up2_first_u32(cur: Reg) -> Reg {
    i32x4_shuffle::<0, 1, 0, 1>(cur, cur)
}
