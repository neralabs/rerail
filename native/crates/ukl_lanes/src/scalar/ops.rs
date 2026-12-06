//! 1-lane scalar vocabulary matching NEON's operation names (`Reg = u32`, `RegI = i32`, `Half = u16`).
//! Every function is `#[inline(always)]` and compiles directly to native scalar CPU instructions.
#![allow(clippy::missing_safety_doc)]

pub type Reg = u32;
pub type RegI = i32;
pub type Half = u16;

#[derive(Clone, Copy)]
pub struct Reg2(pub Reg, pub Reg);

#[inline(always)]
pub unsafe fn arr(a: Reg) -> [u32; 1] {
    [a]
}
#[inline(always)]
pub unsafe fn reg(a: [u32; 1]) -> Reg {
    a[0]
}
#[inline(always)]
pub unsafe fn vdupq_n_u32(x: u32) -> Reg {
    x
}
#[inline(always)]
pub unsafe fn vdupq_n_s32(x: i32) -> RegI {
    x
}
#[inline(always)]
pub unsafe fn vld1q_u32(p: *const u32) -> Reg {
    unsafe { p.read_unaligned() }
}
#[inline(always)]
pub unsafe fn vst1q_u32(p: *mut u32, a: Reg) {
    unsafe { p.write_unaligned(a) }
}
#[inline(always)]
pub unsafe fn vgetq_lane_u32<const K: i32>(a: Reg) -> u32 {
    debug_assert_eq!(K, 0);
    a
}
#[inline(always)]
pub unsafe fn vsetq_lane_u32<const K: i32>(v: u32, _a: Reg) -> Reg {
    debug_assert_eq!(K, 0);
    v
}
#[inline(always)]
pub unsafe fn vld1q_lane_u32<const K: i32>(p: *const u32, _a: Reg) -> Reg {
    debug_assert_eq!(K, 0);
    unsafe { p.read_unaligned() }
}
#[inline(always)]
pub unsafe fn vst1q_lane_u32<const K: i32>(p: *mut u32, a: Reg) {
    debug_assert_eq!(K, 0);
    unsafe { p.write_unaligned(a) }
}
#[inline(always)]
pub unsafe fn vaddq_u32(a: Reg, b: Reg) -> Reg {
    a.wrapping_add(b)
}
#[inline(always)]
pub unsafe fn vsubq_u32(a: Reg, b: Reg) -> Reg {
    a.wrapping_sub(b)
}
#[inline(always)]
pub unsafe fn vsubq_s32(a: RegI, b: RegI) -> RegI {
    a.wrapping_sub(b)
}
#[inline(always)]
pub unsafe fn vnegq_s32(a: RegI) -> RegI {
    a.wrapping_neg()
}
#[inline(always)]
pub unsafe fn vmulq_u32(a: Reg, b: Reg) -> Reg {
    a.wrapping_mul(b)
}
#[inline(always)]
pub unsafe fn vmlaq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
    a.wrapping_add(b.wrapping_mul(c))
}
#[inline(always)]
pub unsafe fn vmulhiq_u32(a: Reg, b: Reg) -> Reg {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}
#[inline(always)]
pub unsafe fn vandq_u32(a: Reg, b: Reg) -> Reg {
    a & b
}
#[inline(always)]
pub unsafe fn vorrq_u32(a: Reg, b: Reg) -> Reg {
    a | b
}
#[inline(always)]
pub unsafe fn veorq_u32(a: Reg, b: Reg) -> Reg {
    a ^ b
}
#[inline(always)]
pub unsafe fn vbicq_u32(a: Reg, b: Reg) -> Reg {
    a & !b
}
#[inline(always)]
pub unsafe fn vmvnq_u32(a: Reg) -> Reg {
    !a
}
#[inline(always)]
pub unsafe fn vbslq_u32(m: Reg, a: Reg, b: Reg) -> Reg {
    if m != 0 { a } else { b }
}
#[inline(always)]
pub unsafe fn vmaxq_u32(a: Reg, b: Reg) -> Reg {
    a.max(b)
}
#[inline(always)]
pub unsafe fn vminq_u32(a: Reg, b: Reg) -> Reg {
    a.min(b)
}
#[inline(always)]
pub unsafe fn vmaxvq_u32(a: Reg) -> u32 {
    a
}
#[inline(always)]
pub unsafe fn vminvq_u32(a: Reg) -> u32 {
    a
}
#[inline(always)]
pub unsafe fn vaddvq_u32(a: Reg) -> u32 {
    a
}
#[inline(always)]
pub unsafe fn vceqq_u32(a: Reg, b: Reg) -> Reg {
    if a == b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vceqzq_u32(a: Reg) -> Reg {
    if a == 0 { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vtstq_u32(a: Reg, b: Reg) -> Reg {
    if (a & b) != 0 { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcgtq_u32(a: Reg, b: Reg) -> Reg {
    if a > b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcltq_u32(a: Reg, b: Reg) -> Reg {
    if a < b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcgeq_u32(a: Reg, b: Reg) -> Reg {
    if a >= b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcleq_u32(a: Reg, b: Reg) -> Reg {
    if a <= b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcgtq_s32(a: RegI, b: RegI) -> Reg {
    if a > b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcltq_s32(a: RegI, b: RegI) -> Reg {
    if a < b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcgeq_s32(a: RegI, b: RegI) -> Reg {
    if a >= b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcleq_s32(a: RegI, b: RegI) -> Reg {
    if a <= b { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vshlq_u32(a: Reg, c: RegI) -> Reg {
    if c >= 32 || c <= -32 {
        0
    } else if c >= 0 {
        a << c
    } else {
        a >> -c
    }
}
#[inline(always)]
pub unsafe fn vshlq_s32(a: RegI, c: RegI) -> RegI {
    if c >= 32 {
        0
    } else if c >= 0 {
        a << c
    } else if c <= -32 {
        a >> 31
    } else {
        a >> -c
    }
}
#[inline(always)]
pub unsafe fn vshlq_n_u32<const N: i32>(a: Reg) -> Reg {
    if N >= 32 { 0 } else { a << N }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(a: Reg) -> Reg {
    if N >= 32 { 0 } else { a >> N }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(a: RegI) -> RegI {
    if N >= 32 { a >> 31 } else { a >> N }
}
#[inline(always)]
pub unsafe fn vcntq_u8(a: Reg) -> Reg {
    a.count_ones()
}
#[inline(always)]
pub unsafe fn vpaddlq_u8(a: Reg) -> Reg {
    a
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(a: Reg) -> Reg {
    a
}
#[inline(always)]
pub unsafe fn vpopcntq_u32(a: Reg) -> Reg {
    a.count_ones()
}
#[inline(always)]
pub unsafe fn vclzq_u32(a: Reg) -> Reg {
    a.leading_zeros()
}
#[inline(always)]
pub unsafe fn vmaskq_u32(a: Reg) -> u32 {
    a >> 31
}
#[inline(always)]
pub unsafe fn mask_bits(a: Reg) -> u32 {
    a >> 31
}
#[inline(always)]
pub unsafe fn vuzp1q_u32(a: Reg, _b: Reg) -> Reg {
    a
}
#[inline(always)]
pub unsafe fn vuzp2q_u32(_a: Reg, b: Reg) -> Reg {
    b
}
#[inline(always)]
pub unsafe fn vld2q_u32(p: *const u32) -> Reg2 {
    unsafe { Reg2(p.read_unaligned(), p.add(1).read_unaligned()) }
}
#[inline(always)]
pub unsafe fn vst2q_u32(p: *mut u32, v: Reg2) {
    unsafe {
        p.write_unaligned(v.0);
        p.add(1).write_unaligned(v.1);
    }
}
#[inline(always)]
pub unsafe fn vld1_u16(p: *const u16) -> Half {
    unsafe { p.read_unaligned() }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { (p as *const u16).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vmovl_u16(a: Half) -> Reg {
    u32::from(a)
}
#[inline(always)]
pub unsafe fn vmovl_s16(a: Half) -> RegI {
    i32::from(a as i16)
}
#[inline(always)]
pub unsafe fn vmovn_u32(a: Reg) -> Half {
    a as u16
}
#[inline(always)]
pub unsafe fn vst1_u16(p: *mut u16, a: Half) {
    unsafe { p.write_unaligned(a) }
}
#[inline(always)]
pub unsafe fn vldw_u8(p: *const u8) -> Reg {
    unsafe { u32::from(p.read_unaligned()) }
}
#[inline(always)]
pub unsafe fn vldw_s8(p: *const u8) -> Reg {
    unsafe { i32::from(p.read_unaligned() as i8) as u32 }
}
#[inline(always)]
pub unsafe fn vreinterpretq_s32_u32(a: Reg) -> RegI {
    a as i32
}
#[inline(always)]
pub unsafe fn vreinterpretq_u32_s32(a: RegI) -> Reg {
    a as u32
}
#[inline(always)]
pub unsafe fn vreinterpretq_u8_u32(a: Reg) -> Reg {
    a
}
#[inline(always)]
pub unsafe fn vfaddq_f32_bits(a: Reg, b: Reg) -> Reg {
    (f32::from_bits(a) + f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(a: Reg, b: Reg) -> Reg {
    (f32::from_bits(a) - f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(a: Reg, b: Reg) -> Reg {
    (f32::from_bits(a) * f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(a: Reg, b: Reg) -> Reg {
    (f32::from_bits(a) / f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(a: Reg) -> Reg {
    let x = f32::from_bits(a);
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::{vdupq_n_f32, vgetq_lane_f32, vsqrtq_f32};
        unsafe { vgetq_lane_f32::<0>(vsqrtq_f32(vdupq_n_f32(x))).to_bits() }
    }
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::{_mm_cvtss_f32, _mm_set_ss, _mm_sqrt_ss};
        unsafe { _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(x))).to_bits() }
    }
    #[cfg(target_arch = "wasm32")]
    {
        use core::arch::wasm32::{f32x4_extract_lane, f32x4_splat, f32x4_sqrt};
        f32x4_extract_lane::<0>(f32x4_sqrt(f32x4_splat(x))).to_bits()
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "wasm32")))]
    {
        if x <= 0.0 {
            return if x == 0.0 { a } else { f32::NAN.to_bits() };
        }
        let mut y = f32::from_bits(0x1fbd1df5u32.wrapping_add(a >> 1));
        y = 0.5 * (y + x / y);
        y = 0.5 * (y + x / y);
        y = 0.5 * (y + x / y);
        y.to_bits()
    }
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(a: Reg, b: Reg, c: Reg) -> Reg {
    (f32::from_bits(a) * f32::from_bits(b) + f32::from_bits(c)).to_bits()
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32::from_bits(a).min(f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(a: Reg, b: Reg) -> Reg {
    f32::from_bits(a).max(f32::from_bits(b)).to_bits()
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) == f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) != f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) < f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) <= f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) > f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(a: Reg, b: Reg) -> Reg {
    if f32::from_bits(a) >= f32::from_bits(b) { u32::MAX } else { 0 }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(a: Reg) -> Reg {
    ((a as i32) as f32).to_bits()
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(a: Reg) -> Reg {
    (a as f32).to_bits()
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(a: Reg) -> Reg {
    (f32::from_bits(a) as i32) as u32
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(a: Reg) -> Reg {
    f32::from_bits(a) as u32
}
