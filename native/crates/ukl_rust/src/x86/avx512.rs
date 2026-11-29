//! AVX-512's operations: a register of 16 lanes of 32 bits (`__m512i`), each operation NEON's of the same name at 16
//! lanes (decision 0744). A comparison's mask (`__mmask16`) is widened to its lanes (`_mm512_movm_epi32`), as NEON's
//! comparisons give lanes of all ones or zeros. A shift by a constant is the shift by each lane's count, that count
//! in every lane: the immediate forms take an unsigned count, NEON's a signed one, and LLVM folds the splat.
#![allow(clippy::missing_safety_doc)]

pub use core::arch::x86_64::__m512i;
use core::arch::x86_64::*;

/// A register: 16 lanes of 32 bits; its lanes signed (the same bits); half a register's lanes of 16 bits (16 of them).
pub type Reg = __m512i;
pub type RegI = __m512i;
pub type Half = __m256i;

super::lanes!(16);

/// A comparison's mask as lanes of all ones or zeros.
#[inline(always)]
unsafe fn lanes(k: __mmask16) -> Reg {
    unsafe { _mm512_movm_epi32(k) }
}

#[inline(always)]
pub unsafe fn vdupq_n_u32(x: u32) -> Reg {
    unsafe { _mm512_set1_epi32(x as i32) }
}
#[inline(always)]
pub unsafe fn vdupq_n_s32(x: i32) -> RegI {
    unsafe { _mm512_set1_epi32(x) }
}
#[inline(always)]
pub unsafe fn vld1q_u32(p: *const u32) -> Reg {
    unsafe { _mm512_loadu_si512(p as *const __m512i) }
}
#[inline(always)]
pub unsafe fn vst1q_u32(p: *mut u32, a: Reg) {
    unsafe { _mm512_storeu_si512(p as *mut __m512i, a) }
}

#[inline(always)]
pub unsafe fn vaddq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_add_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vsubq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_sub_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vsubq_s32(a: RegI, b: RegI) -> RegI {
    unsafe { _mm512_sub_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vnegq_s32(a: RegI) -> RegI {
    unsafe { _mm512_sub_epi32(_mm512_setzero_si512(), a) }
}
#[inline(always)]
pub unsafe fn vmulq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_mullo_epi32(a, b) }
}
/// `a + b * c`.
#[inline(always)]
pub unsafe fn vmlaq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
    unsafe { _mm512_add_epi32(a, _mm512_mullo_epi32(b, c)) }
}
/// Each lane's product's high 32 bits: the even lanes' 64-bit products, then the odd ones' (each shifted down).
#[inline(always)]
pub unsafe fn vmulhiq_u32(a: Reg, b: Reg) -> Reg {
    unsafe {
        let even = _mm512_mul_epu32(a, b);
        let odd = _mm512_mul_epu32(_mm512_srli_epi64::<32>(a), _mm512_srli_epi64::<32>(b));
        _mm512_or_si512(_mm512_srli_epi64::<32>(even), _mm512_and_si512(odd, _mm512_set1_epi64(0xFFFF_FFFF_0000_0000u64 as i64)))
    }
}

#[inline(always)]
pub unsafe fn vandq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_and_si512(a, b) }
}
#[inline(always)]
pub unsafe fn vorrq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_or_si512(a, b) }
}
#[inline(always)]
pub unsafe fn veorq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_xor_si512(a, b) }
}
/// `a & !b`.
#[inline(always)]
pub unsafe fn vbicq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_andnot_si512(b, a) }
}
#[inline(always)]
pub unsafe fn vmvnq_u32(a: Reg) -> Reg {
    unsafe { _mm512_ternarylogic_epi32::<0x55>(a, a, a) }
}
/// `m`'s bits of `a`, the others of `b` (`m ? a : b`, bit by bit: the table `0xCA`).
#[inline(always)]
pub unsafe fn vbslq_u32(m: Reg, a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_ternarylogic_epi32::<0xCA>(m, a, b) }
}
#[inline(always)]
pub unsafe fn vmaxq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_max_epu32(a, b) }
}
#[inline(always)]
pub unsafe fn vminq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_min_epu32(a, b) }
}

#[inline(always)]
pub unsafe fn vceqq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmpeq_epu32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vceqzq_u32(a: Reg) -> Reg {
    unsafe { lanes(_mm512_testn_epi32_mask(a, a)) }
}
/// Where `a & b` is not 0.
#[inline(always)]
pub unsafe fn vtstq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_test_epi32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcgtq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmpgt_epu32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcltq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmplt_epu32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcgeq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmpge_epu32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcleq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmple_epu32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcgtq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { lanes(_mm512_cmpgt_epi32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcltq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { lanes(_mm512_cmplt_epi32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcgeq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { lanes(_mm512_cmpge_epi32_mask(a, b)) }
}
#[inline(always)]
pub unsafe fn vcleq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { lanes(_mm512_cmple_epi32_mask(a, b)) }
}

/// A shift by each lane's signed count `c`: left by `c`, or right (logical) by `-c`; a count past 31 gives 0.
#[inline(always)]
pub unsafe fn vshlq_u32(a: Reg, c: RegI) -> Reg {
    unsafe { _mm512_or_si512(_mm512_sllv_epi32(a, c), _mm512_srlv_epi32(a, vnegq_s32(c))) }
}
/// The same of signed lanes: a right shift arithmetic, past 31 the sign.
#[inline(always)]
pub unsafe fn vshlq_s32(a: RegI, c: RegI) -> RegI {
    unsafe {
        let right = _mm512_cmplt_epi32_mask(c, _mm512_setzero_si512());
        _mm512_mask_blend_epi32(right, _mm512_sllv_epi32(a, c), _mm512_srav_epi32(a, vnegq_s32(c)))
    }
}
#[inline(always)]
pub unsafe fn vshlq_n_u32<const N: i32>(a: Reg) -> Reg {
    unsafe { _mm512_sllv_epi32(a, _mm512_set1_epi32(N)) }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(a: Reg) -> Reg {
    unsafe { _mm512_srlv_epi32(a, _mm512_set1_epi32(N)) }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(a: RegI) -> RegI {
    unsafe { _mm512_srav_epi32(a, _mm512_set1_epi32(N)) }
}

/// Each byte's set bits; the sums of each pair of bytes, as 16-bit lanes; of each pair of those, as 32-bit lanes:
/// with them, each lane's set bits (`vpaddlq_u16(vpaddlq_u8(vcntq_u8(...)))`).
#[inline(always)]
pub unsafe fn vcntq_u8(a: Reg) -> Reg {
    unsafe {
        let lut = _mm512_set4_epi32(0x0403_0302, 0x0302_0201, 0x0302_0201, 0x0201_0100);
        let low = _mm512_set1_epi8(0x0f);
        let lo = _mm512_shuffle_epi8(lut, _mm512_and_si512(a, low));
        let hi = _mm512_shuffle_epi8(lut, _mm512_and_si512(_mm512_srli_epi16::<4>(a), low));
        _mm512_add_epi8(lo, hi)
    }
}
#[inline(always)]
pub unsafe fn vpaddlq_u8(a: Reg) -> Reg {
    unsafe { _mm512_add_epi16(_mm512_and_si512(a, _mm512_set1_epi16(0x00ff)), _mm512_srli_epi16::<8>(a)) }
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(a: Reg) -> Reg {
    unsafe { _mm512_add_epi32(_mm512_and_si512(a, _mm512_set1_epi32(0xffff)), _mm512_srli_epi32::<16>(a)) }
}

/// Each lane's top bit, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn vmaskq_u32(a: Reg) -> u32 {
    unsafe { u32::from(_mm512_movepi32_mask(a)) }
}

/// 16 lanes of 16 bits from `p`; widened to 32 bits (zero- or sign-extended); a register's lanes cut to 16 bits; and
/// those stored to `p`.
#[inline(always)]
pub unsafe fn vld1_u16(p: *const u16) -> Half {
    unsafe { _mm256_loadu_si256(p as *const __m256i) }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { _mm256_loadu_si256(p as *const __m256i) }
}
#[inline(always)]
pub unsafe fn vmovl_u16(a: Half) -> Reg {
    unsafe { _mm512_cvtepu16_epi32(a) }
}
#[inline(always)]
pub unsafe fn vmovl_s16(a: Half) -> RegI {
    unsafe { _mm512_cvtepi16_epi32(a) }
}
#[inline(always)]
pub unsafe fn vmovn_u32(a: Reg) -> Half {
    unsafe { _mm512_cvtepi32_epi16(a) }
}
#[inline(always)]
pub unsafe fn vst1_u16(p: *mut u16, a: Half) {
    unsafe { _mm256_storeu_si256(p as *mut __m256i, a) }
}
