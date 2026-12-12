//! AVX2's operations: a register of 8 lanes of 32 bits (`__m256i`), each operation NEON's of the same name at 8
//! lanes (decision 0747). Unsigned orders are the signed ones of the lanes with their top bits flipped; a shift by
//! each lane's signed count (NEON's `vshlq`) is the left shift and the right shift by its negation, a count past 31
//! giving 0 as NEON's does.
#![allow(clippy::missing_safety_doc)]

pub use core::arch::x86_64::__m256i;
use core::arch::x86_64::*;

/// A register: 8 lanes of 32 bits; its lanes signed (the same bits); half a register's lanes of 16 bits (8 of them).
pub type Reg = __m256i;
pub type RegI = __m256i;
pub type Half = __m128i;

super::lanes!(8);

#[inline(always)]
pub unsafe fn vdupq_n_u32(x: u32) -> Reg {
    unsafe { _mm256_set1_epi32(x as i32) }
}
#[inline(always)]
pub unsafe fn vdupq_n_s32(x: i32) -> RegI {
    unsafe { _mm256_set1_epi32(x) }
}
#[inline(always)]
pub unsafe fn vld1q_u32(p: *const u32) -> Reg {
    unsafe { (p as *const __m256i).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vst1q_u32(p: *mut u32, a: Reg) {
    unsafe { (p as *mut __m256i).write_unaligned(a) }
}

#[inline(always)]
pub unsafe fn vaddq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_add_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vsubq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_sub_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vsubq_s32(a: RegI, b: RegI) -> RegI {
    unsafe { _mm256_sub_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vnegq_s32(a: RegI) -> RegI {
    unsafe { _mm256_sub_epi32(_mm256_setzero_si256(), a) }
}
#[inline(always)]
pub unsafe fn vmulq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_mullo_epi32(a, b) }
}
/// `a + b * c`.
#[inline(always)]
pub unsafe fn vmlaq_u32(a: Reg, b: Reg, c: Reg) -> Reg {
    unsafe { _mm256_add_epi32(a, _mm256_mullo_epi32(b, c)) }
}
/// Each lane's product's high 32 bits: the even lanes' 64-bit products, then the odd ones' (each shifted down).
#[inline(always)]
pub unsafe fn vmulhiq_u32(a: Reg, b: Reg) -> Reg {
    unsafe {
        let even = _mm256_mul_epu32(a, b);
        let odd = _mm256_mul_epu32(_mm256_srli_epi64::<32>(a), _mm256_srli_epi64::<32>(b));
        _mm256_or_si256(_mm256_srli_epi64::<32>(even), _mm256_and_si256(odd, _mm256_set1_epi64x(0xFFFF_FFFF_0000_0000u64 as i64)))
    }
}

/// Phase 5 (E11): Fused 64-bit multiply sharing one `_mm256_mul_epu32` pair for both low and high halves.
#[inline(always)]
pub unsafe fn vmul64_pair(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> (Reg, Reg) {
    unsafe {
        let even = _mm256_mul_epu32(al, bl);
        let odd = _mm256_mul_epu32(_mm256_srli_epi64::<32>(al), _mm256_srli_epi64::<32>(bl));
        let lo = _mm256_blend_epi32::<0xAA>(even, _mm256_slli_epi64::<32>(odd));
        let hi0 = _mm256_blend_epi32::<0xAA>(_mm256_srli_epi64::<32>(even), odd);
        let hi = _mm256_add_epi32(_mm256_add_epi32(hi0, _mm256_mullo_epi32(al, bh)), _mm256_mullo_epi32(bl, ah));
        (lo, hi)
    }
}

#[inline(always)]
pub unsafe fn vandq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_and_si256(a, b) }
}
#[inline(always)]
pub unsafe fn vorrq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_or_si256(a, b) }
}
#[inline(always)]
pub unsafe fn veorq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_xor_si256(a, b) }
}
/// `a & !b`.
#[inline(always)]
pub unsafe fn vbicq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_andnot_si256(b, a) }
}
#[inline(always)]
pub unsafe fn vmvnq_u32(a: Reg) -> Reg {
    unsafe { _mm256_xor_si256(a, _mm256_set1_epi32(-1)) }
}
/// `m`'s bits of `a`, the others of `b`.
#[inline(always)]
pub unsafe fn vbslq_u32(m: Reg, a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_or_si256(_mm256_and_si256(m, a), _mm256_andnot_si256(m, b)) }
}
#[inline(always)]
pub unsafe fn vmaxq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_max_epu32(a, b) }
}
#[inline(always)]
pub unsafe fn vminq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_min_epu32(a, b) }
}

/// The lanes with their top bits flipped: their unsigned order as a signed one.
#[inline(always)]
unsafe fn flip(a: Reg) -> Reg {
    unsafe { _mm256_xor_si256(a, _mm256_set1_epi32(i32::MIN)) }
}
#[inline(always)]
pub unsafe fn vceqq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_cmpeq_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vceqzq_u32(a: Reg) -> Reg {
    unsafe { _mm256_cmpeq_epi32(a, _mm256_setzero_si256()) }
}
/// Where `a & b` is not 0.
#[inline(always)]
pub unsafe fn vtstq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { vmvnq_u32(_mm256_cmpeq_epi32(_mm256_and_si256(a, b), _mm256_setzero_si256())) }
}
#[inline(always)]
pub unsafe fn vcgtq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_cmpgt_epi32(flip(a), flip(b)) }
}
#[inline(always)]
pub unsafe fn vcltq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_cmpgt_epi32(flip(b), flip(a)) }
}
#[inline(always)]
pub unsafe fn vcgeq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { vmvnq_u32(vcltq_u32(a, b)) }
}
#[inline(always)]
pub unsafe fn vcleq_u32(a: Reg, b: Reg) -> Reg {
    unsafe { vmvnq_u32(vcgtq_u32(a, b)) }
}
#[inline(always)]
pub unsafe fn vcgtq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { _mm256_cmpgt_epi32(a, b) }
}
#[inline(always)]
pub unsafe fn vcltq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { _mm256_cmpgt_epi32(b, a) }
}
#[inline(always)]
pub unsafe fn vcgeq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { vmvnq_u32(_mm256_cmpgt_epi32(b, a)) }
}
#[inline(always)]
pub unsafe fn vcleq_s32(a: RegI, b: RegI) -> Reg {
    unsafe { vmvnq_u32(_mm256_cmpgt_epi32(a, b)) }
}

/// A shift by each lane's signed count `c`: left by `c`, or right (logical) by `-c`; a count past 31 gives 0.
#[inline(always)]
pub unsafe fn vshlq_u32(a: Reg, c: RegI) -> Reg {
    unsafe { _mm256_or_si256(_mm256_sllv_epi32(a, c), _mm256_srlv_epi32(a, vnegq_s32(c))) }
}
/// The same of signed lanes: a right shift arithmetic, past 31 the sign.
#[inline(always)]
pub unsafe fn vshlq_s32(a: RegI, c: RegI) -> RegI {
    unsafe {
        let right = _mm256_cmpgt_epi32(_mm256_setzero_si256(), c);
        vbslq_u32(right, _mm256_srav_epi32(a, vnegq_s32(c)), _mm256_sllv_epi32(a, c))
    }
}
#[inline(always)]
pub unsafe fn vshlq_n_u32<const N: i32>(a: Reg) -> Reg {
    unsafe { _mm256_slli_epi32::<N>(a) }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(a: Reg) -> Reg {
    unsafe { _mm256_srli_epi32::<N>(a) }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(a: RegI) -> RegI {
    unsafe { _mm256_srai_epi32::<N>(a) }
}
/// Single-direction scalar-count shifts (1 `vpslld`/`vpsrld`/`vpsrad` instruction vs 5 in `vshlq_u32`).
#[inline(always)]
pub unsafe fn vshl_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm256_sll_epi32(a, _mm_cvtsi32_si128(c as i32)) }
}
#[inline(always)]
pub unsafe fn vshr_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm256_srl_epi32(a, _mm_cvtsi32_si128(c as i32)) }
}
#[inline(always)]
pub unsafe fn vsar_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm256_sra_epi32(a, _mm_cvtsi32_si128(c as i32)) }
}

/// Each byte's set bits; the sums of each pair of bytes, as 16-bit lanes; of each pair of those, as 32-bit lanes:
/// with them, each lane's set bits (`vpaddlq_u16(vpaddlq_u8(vcntq_u8(...)))`).
#[inline(always)]
pub unsafe fn vcntq_u8(a: Reg) -> Reg {
    unsafe {
        let lut = _mm256_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
        let low = _mm256_set1_epi8(0x0f);
        let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(a, low));
        let hi = _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16::<4>(a), low));
        _mm256_add_epi8(lo, hi)
    }
}
#[inline(always)]
pub unsafe fn vpaddlq_u8(a: Reg) -> Reg {
    unsafe { _mm256_add_epi16(_mm256_and_si256(a, _mm256_set1_epi16(0x00ff)), _mm256_srli_epi16::<8>(a)) }
}
#[inline(always)]
pub unsafe fn vpaddlq_u16(a: Reg) -> Reg {
    unsafe { _mm256_add_epi32(_mm256_and_si256(a, _mm256_set1_epi32(0xffff)), _mm256_srli_epi32::<16>(a)) }
}

/// Each lane's top bit, lane `j` bit `j`.
#[inline(always)]
pub unsafe fn vmaskq_u32(a: Reg) -> u32 {
    unsafe { _mm256_movemask_ps(_mm256_castsi256_ps(a)) as u32 }
}

/// 8 lanes of 16 bits from `p`; widened to 32 bits (zero- or sign-extended); a register's lanes cut to 16 bits; and
/// those stored to `p`.
#[inline(always)]
pub unsafe fn vld1_u16(p: *const u16) -> Half {
    unsafe { (p as *const __m128i).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { (p as *const __m128i).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vmovl_u16(a: Half) -> Reg {
    unsafe { _mm256_cvtepu16_epi32(a) }
}
#[inline(always)]
pub unsafe fn vmovl_s16(a: Half) -> RegI {
    unsafe { _mm256_cvtepi16_epi32(a) }
}
#[inline(always)]
pub unsafe fn vmovn_u32(a: Reg) -> Half {
    unsafe { core::mem::transmute::<[u16; 8], Half>(arr(a).map(|x| x as u16)) }
}
#[inline(always)]
pub unsafe fn vst1_u16(p: *mut u16, a: Half) {
    unsafe { (p as *mut __m128i).write_unaligned(a) }
}

// ============================================================================
// P3: AVX2 hardware gather, fault-free masked load/store, and popcnt helper
// ============================================================================

/// Per-lane 32-bit popcount (`vpshufb` nibble LUT + pairwise sums).
#[inline(always)]
pub unsafe fn vpopcntq_u32(a: Reg) -> Reg {
    unsafe { vpaddlq_u16(vpaddlq_u8(vcntq_u8(a))) }
}

/// Hardware fault-free predicated contiguous load of 8 `u32` lanes (`vpmaskmovd`):
/// lanes with top bit of `mask` set read from `ptr`, others return 0 without faulting.
#[inline(always)]
pub unsafe fn load_masked_u32(ptr: *const u32, mask: Reg) -> Reg {
    unsafe { _mm256_maskload_epi32(ptr as *const i32, mask) }
}

/// Hardware predicated contiguous store of 8 `u32` lanes (`vpmaskmovd`):
/// lanes with top bit of `mask` clear do not touch memory.
#[inline(always)]
pub unsafe fn store_masked_u32(ptr: *mut u32, val: Reg, mask: Reg) {
    unsafe { _mm256_maskstore_epi32(ptr as *mut i32, mask, val) }
}

/// Predicated 8-lane 32-bit gather (scale = 4, unsigned `u32` indices):
/// uses `vmovmskps` + active-lane scalar loop to avoid microcoded `vpgatherdd` penalties on
/// AMD Zen 4/5 and Downfall-mitigated Intel CPUs while preserving unsigned `u32` indexing.
#[inline(always)]
pub unsafe fn gather_u32(base: *const u32, idx: Reg, mask: Reg) -> Reg {
    unsafe {
        let mut m = _mm256_movemask_ps(_mm256_castsi256_ps(mask)) as u32;
        if m == 0 {
            return _mm256_setzero_si256();
        }
        let mut ixs = [0u32; 8];
        _mm256_storeu_si256(ixs.as_mut_ptr().cast(), idx);
        if m == 0xFF {
            return _mm256_setr_epi32(
                *base.add(ixs[0] as usize) as i32,
                *base.add(ixs[1] as usize) as i32,
                *base.add(ixs[2] as usize) as i32,
                *base.add(ixs[3] as usize) as i32,
                *base.add(ixs[4] as usize) as i32,
                *base.add(ixs[5] as usize) as i32,
                *base.add(ixs[6] as usize) as i32,
                *base.add(ixs[7] as usize) as i32,
            );
        }
        let mut out = [0u32; 8];
        while m != 0 {
            let j = m.trailing_zeros() as usize;
            m &= m - 1;
            out[j] = *base.add(ixs[j] as usize);
        }
        _mm256_loadu_si256(out.as_ptr().cast())
    }
}

// ============================================================================
// P9: Native SIMD f32 arithmetic/FMA (bit-packed in __m256i) & intra-reg shuffles
// ============================================================================

#[inline(always)]
pub unsafe fn vfaddq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_add_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_sub_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_mul_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_div_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(a: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_sqrt_ps(_mm256_castsi256_ps(a))) }
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(a: Reg, b: Reg, c: Reg) -> Reg {
    unsafe {
        let (fa, fb, fc) = (_mm256_castsi256_ps(a), _mm256_castsi256_ps(b), _mm256_castsi256_ps(c));
        #[cfg(target_feature = "fma")]
        {
            _mm256_castps_si256(_mm256_fmadd_ps(fa, fb, fc))
        }
        #[cfg(not(target_feature = "fma"))]
        {
            _mm256_castps_si256(_mm256_add_ps(_mm256_mul_ps(fa, fb), fc))
        }
    }
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_min_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_max_ps(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_EQ_OQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_NEQ_UQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_LT_OQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_LE_OQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GT_OQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(_mm256_castsi256_ps(a), _mm256_castsi256_ps(b))) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(a: Reg) -> Reg {
    unsafe { _mm256_castps_si256(_mm256_cvtepi32_ps(a)) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(a: Reg) -> Reg {
    unsafe {
        let lo = _mm256_and_si256(a, _mm256_set1_epi32(0xFFFF));
        let hi = _mm256_srli_epi32::<16>(a);
        let flo = _mm256_cvtepi32_ps(lo);
        let fhi = _mm256_mul_ps(_mm256_cvtepi32_ps(hi), _mm256_set1_ps(65536.0));
        _mm256_castps_si256(_mm256_add_ps(flo, fhi))
    }
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(a: Reg) -> Reg {
    unsafe { _mm256_cvttps_epi32(_mm256_castsi256_ps(a)) }
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(a: Reg) -> Reg {
    unsafe {
        let f = _mm256_castsi256_ps(a);
        let thresh = _mm256_set1_ps(2147483648.0);
        let ge = _mm256_cmp_ps::<_CMP_GE_OQ>(f, thresh);
        let hi = _mm256_xor_si256(_mm256_cvttps_epi32(_mm256_sub_ps(f, thresh)), _mm256_set1_epi32(i32::MIN));
        let lo = _mm256_cvttps_epi32(f);
        _mm256_blendv_epi8(lo, hi, _mm256_castps_si256(ge))
    }
}
/// Swap adjacent 32-bit lanes (`lane ^ 1`): single `vpshufd` (0xB1).
#[inline(always)]
pub unsafe fn vshuf_xor1_u32(a: Reg) -> Reg {
    unsafe { _mm256_shuffle_epi32::<0xB1>(a) }
}
/// Swap 64-bit pairs within each 128-bit lane (`lane ^ 2`): single `vpshufd` (0x4E).
#[inline(always)]
pub unsafe fn vshuf_xor2_u32(a: Reg) -> Reg {
    unsafe { _mm256_shuffle_epi32::<0x4E>(a) }
}
/// Swap low and high 128-bit halves (`lane ^ 4`): single `vperm2i128` (0x01).
#[inline(always)]
pub unsafe fn vshuf_xor4_u32(a: Reg) -> Reg {
    unsafe { _mm256_permute2x128_si256::<0x01>(a, a) }
}
#[inline(always)]
pub unsafe fn vshuf_up1_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm256_alignr_epi8::<12>(cur, _mm256_permute2x128_si256::<0x21>(prev, cur)) }
}
#[inline(always)]
pub unsafe fn vshuf_up1_first_u32(cur: Reg) -> Reg {
    unsafe { _mm256_permutevar8x32_epi32(cur, _mm256_setr_epi32(0, 0, 1, 2, 3, 4, 5, 6)) }
}
#[inline(always)]
pub unsafe fn vshuf_up2_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm256_alignr_epi8::<8>(cur, _mm256_permute2x128_si256::<0x21>(prev, cur)) }
}
#[inline(always)]
pub unsafe fn vshuf_up2_first_u32(cur: Reg) -> Reg {
    unsafe { _mm256_permutevar8x32_epi32(cur, _mm256_setr_epi32(0, 1, 0, 1, 2, 3, 4, 5)) }
}
#[inline(always)]
pub unsafe fn vshuf_up4_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm256_permute2x128_si256::<0x21>(prev, cur) }
}
#[inline(always)]
pub unsafe fn vshuf_up4_first_u32(cur: Reg) -> Reg {
    unsafe { _mm256_permute2x128_si256::<0x00>(cur, cur) }
}

/// SIMD-zip 8 lanes of `(lo, hi)` 32-bit halves into 8 lane-ordered 64-bit addresses, substituting
/// `fallback` (`NO_LANE`) for lanes where `k == 0`.
#[inline(always)]
pub unsafe fn vzip_addrs_u64(lo: Reg, hi: Reg, k: Reg, fallback: u64) -> [usize; 8] {
    unsafe {
        let u_lo = _mm256_unpacklo_epi32(lo, hi);
        let u_hi = _mm256_unpackhi_epi32(lo, hi);
        let a0 = _mm256_permute2x128_si256::<0x20>(u_lo, u_hi);
        let a1 = _mm256_permute2x128_si256::<0x31>(u_lo, u_hi);
        let k_lo = _mm256_unpacklo_epi32(k, k);
        let k_hi = _mm256_unpackhi_epi32(k, k);
        let m0 = _mm256_permute2x128_si256::<0x20>(k_lo, k_hi);
        let m1 = _mm256_permute2x128_si256::<0x31>(k_lo, k_hi);
        let z = _mm256_set1_epi64x(fallback as i64);
        let v0 = _mm256_blendv_epi8(z, a0, m0);
        let v1 = _mm256_blendv_epi8(z, a1, m1);
        let mut out = [0usize; 8];
        _mm256_storeu_si256(out.as_mut_ptr().cast(), v0);
        _mm256_storeu_si256(out.as_mut_ptr().add(4).cast(), v1);
        out
    }
}

/// Returns `(true, addr0)` when all 8 lanes share the exact same 64-bit `(lo, hi)` value.
#[inline(always)]
pub unsafe fn vpair_all_eq(lo: Reg, hi: Reg) -> (bool, u64) {
    unsafe {
        let l0 = _mm_cvtsi128_si32(_mm256_castsi256_si128(lo));
        let h0 = _mm_cvtsi128_si32(_mm256_castsi256_si128(hi));
        let eq = _mm256_and_si256(
            _mm256_cmpeq_epi32(lo, _mm256_set1_epi32(l0)),
            _mm256_cmpeq_epi32(hi, _mm256_set1_epi32(h0)),
        );
        (_mm256_movemask_epi8(eq) == -1, ((h0 as u32 as u64) << 32) | (l0 as u32 as u64))
    }
}

/// Pack 8 scalar `u32` values into a YMM register in-register (avoiding narrow-store STLF stalls).
#[inline(always)]
pub unsafe fn vpack8_u32(v: [u32; 8]) -> Reg {
    unsafe {
        _mm256_setr_epi32(
            v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32,
            v[4] as i32, v[5] as i32, v[6] as i32, v[7] as i32,
        )
    }
}

/// Software L1 prefetch hint (`prefetcht0`).
#[inline(always)]
pub unsafe fn vprefetch_t0(p: *const u8) {
    unsafe { _mm_prefetch::<_MM_HINT_T0>(p.cast()) }
}
