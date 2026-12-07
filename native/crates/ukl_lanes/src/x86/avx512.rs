//! AVX-512's operations: a register of 16 lanes of 32 bits (`__m512i`), each operation NEON's of the same name at 16
//! lanes (decision 0747). A comparison's mask (`__mmask16`) is widened to its lanes (`_mm512_movm_epi32`), as NEON's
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
    unsafe { (p as *const __m512i).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vst1q_u32(p: *mut u32, a: Reg) {
    unsafe { (p as *mut __m512i).write_unaligned(a) }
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
        _mm512_mask_mov_epi32(_mm512_srli_epi64::<32>(even), 0xAAAA, odd)
    }
}

/// Phase 5 (E11): Hardware `__mmask16` fused 64-bit add (eliminates `vpmovm2d` and duplicate low add).
#[inline(always)]
pub unsafe fn vadd64_pair(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> (Reg, Reg) {
    unsafe {
        let lo = _mm512_add_epi32(al, bl);
        let carry = _mm512_cmplt_epu32_mask(lo, al);
        let h0 = _mm512_add_epi32(ah, bh);
        let hi = _mm512_mask_add_epi32(h0, carry, h0, _mm512_set1_epi32(1));
        (lo, hi)
    }
}

/// Phase 5 (E11): Hardware `__mmask16` fused 64-bit sub (eliminates `vpmovm2d`).
#[inline(always)]
pub unsafe fn vsub64_pair(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> (Reg, Reg) {
    unsafe {
        let lo = _mm512_sub_epi32(al, bl);
        let borrow = _mm512_cmplt_epu32_mask(al, bl);
        let h0 = _mm512_sub_epi32(ah, bh);
        let hi = _mm512_mask_sub_epi32(h0, borrow, h0, _mm512_set1_epi32(1));
        (lo, hi)
    }
}

/// Phase 5 (E11): Fused 64-bit multiply sharing one `_mm512_mul_epu32` pair for both low and high halves.
#[inline(always)]
pub unsafe fn vmul64_pair(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> (Reg, Reg) {
    unsafe {
        let even = _mm512_mul_epu32(al, bl);
        let odd = _mm512_mul_epu32(_mm512_srli_epi64::<32>(al), _mm512_srli_epi64::<32>(bl));
        let lo = _mm512_mask_mov_epi32(even, 0xAAAA, _mm512_slli_epi64::<32>(odd));
        let hi0 = _mm512_mask_mov_epi32(_mm512_srli_epi64::<32>(even), 0xAAAA, odd);
        let hi = _mm512_add_epi32(_mm512_add_epi32(hi0, _mm512_mullo_epi32(al, bh)), _mm512_mullo_epi32(bl, ah));
        (lo, hi)
    }
}

/// Phase 5 (E11): Hardware `__mmask16` 64-bit unsigned/signed `<` and `==` (mask ops in `k` regs, 1 `vpmovm2d`).
#[inline(always)]
pub unsafe fn vlt64q_u32(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> Reg {
    unsafe { lanes(_mm512_cmplt_epu32_mask(ah, bh) | (_mm512_cmpeq_epu32_mask(ah, bh) & _mm512_cmplt_epu32_mask(al, bl))) }
}
#[inline(always)]
pub unsafe fn vlt64sq_u32(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> Reg {
    unsafe { lanes(_mm512_cmplt_epi32_mask(ah, bh) | (_mm512_cmpeq_epu32_mask(ah, bh) & _mm512_cmplt_epu32_mask(al, bl))) }
}
#[inline(always)]
pub unsafe fn veq64q_u32(al: Reg, ah: Reg, bl: Reg, bh: Reg) -> Reg {
    unsafe { lanes(_mm512_cmpeq_epu32_mask(al, bl) & _mm512_cmpeq_epu32_mask(ah, bh)) }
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
    unsafe { _mm512_sll_epi32(a, _mm_cvtsi32_si128(N)) }
}
#[inline(always)]
pub unsafe fn vshrq_n_u32<const N: i32>(a: Reg) -> Reg {
    unsafe { _mm512_srl_epi32(a, _mm_cvtsi32_si128(N)) }
}
#[inline(always)]
pub unsafe fn vshrq_n_s32<const N: i32>(a: RegI) -> RegI {
    unsafe { _mm512_sra_epi32(a, _mm_cvtsi32_si128(N)) }
}
/// Single-direction scalar-count shifts (1 `vpslld`/`vpsrld`/`vpsrad` instruction vs 5 in `vshlq_u32`).
#[inline(always)]
pub unsafe fn vshl_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm512_sll_epi32(a, _mm_cvtsi32_si128(c as i32)) }
}
#[inline(always)]
pub unsafe fn vshr_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm512_srl_epi32(a, _mm_cvtsi32_si128(c as i32)) }
}
#[inline(always)]
pub unsafe fn vsar_u32_s(a: Reg, c: u32) -> Reg {
    unsafe { _mm512_sra_epi32(a, _mm_cvtsi32_si128(c as i32)) }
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
    unsafe { (p as *const __m256i).read_unaligned() }
}
#[inline(always)]
pub unsafe fn vld1_s16(p: *const i16) -> Half {
    unsafe { (p as *const __m256i).read_unaligned() }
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
    unsafe { (p as *mut __m256i).write_unaligned(a) }
}

// ============================================================================
// P3 & P10: AVX-512 hardware gather/scatter, masked load/store, compress,
// native k-mask fast paths, and VPOPCNTDQ
// ============================================================================

/// Per-lane 32-bit popcount (uses single-instruction `vpopcntd` when `avx512vpopcntdq` is enabled,
/// else `vpshufb` nibble LUT).
#[inline(always)]
pub unsafe fn vpopcntq_u32(a: Reg) -> Reg {
    #[cfg(target_feature = "avx512vpopcntdq")]
    {
        unsafe { _mm512_popcnt_epi32(a) }
    }
    #[cfg(not(target_feature = "avx512vpopcntdq"))]
    {
        unsafe { vpaddlq_u16(vpaddlq_u8(vcntq_u8(a))) }
    }
}

/// Single-instruction AVX-512 `vpopcntd` (requires `avx512vpopcntdq`).
#[inline(always)]
pub unsafe fn vpopcntdq_u32(a: Reg) -> Reg {
    unsafe { _mm512_popcnt_epi32(a) }
}

/// Hardware fault-free predicated contiguous load of 16 `u32` lanes (`vmovdqu32 {k}{z}`).
#[inline(always)]
pub unsafe fn load_masked_u32(ptr: *const u32, mask: Reg) -> Reg {
    unsafe {
        let k = _mm512_test_epi32_mask(mask, mask);
        _mm512_maskz_loadu_epi32(k, ptr as *const i32)
    }
}

/// Hardware predicated contiguous store of 16 `u32` lanes (`vmovdqu32 {k}`).
#[inline(always)]
pub unsafe fn store_masked_u32(ptr: *mut u32, val: Reg, mask: Reg) {
    unsafe {
        let k = _mm512_test_epi32_mask(mask, mask);
        _mm512_mask_storeu_epi32(ptr as *mut i32, k, val);
    }
}

/// Predicated 16-lane 32-bit gather (scale = 4, unsigned `u32` indices):
/// Uses AVX-512 `vptestmd` k-mask + unrolled 64-bit-packed MLP fast path when all 16 lanes are
/// active (or active-lane scalar loop otherwise) to avoid microcoded `vpgatherdd`
/// (~47 uops on AMD Zen 4/5 and Downfall-mitigated Intel CPUs) and guarantee unsigned `u32` indexing.
#[inline(always)]
pub unsafe fn gather_u32(base: *const u32, idx: Reg, mask: Reg) -> Reg {
    unsafe {
        let mut k = _mm512_test_epi32_mask(mask, mask);
        if k == 0 {
            return _mm512_setzero_si512();
        }
        let mut ixs = [0u32; 16];
        _mm512_storeu_si512(ixs.as_mut_ptr().cast(), idx);
        if k == u16::MAX {
            // Full-mask unrolled fast path: break serial tzcnt/blsr dependency chain so all 16 loads overlap in OOO pipes.
            return _mm512_setr_epi32(
                *base.add(ixs[0] as usize) as i32,
                *base.add(ixs[1] as usize) as i32,
                *base.add(ixs[2] as usize) as i32,
                *base.add(ixs[3] as usize) as i32,
                *base.add(ixs[4] as usize) as i32,
                *base.add(ixs[5] as usize) as i32,
                *base.add(ixs[6] as usize) as i32,
                *base.add(ixs[7] as usize) as i32,
                *base.add(ixs[8] as usize) as i32,
                *base.add(ixs[9] as usize) as i32,
                *base.add(ixs[10] as usize) as i32,
                *base.add(ixs[11] as usize) as i32,
                *base.add(ixs[12] as usize) as i32,
                *base.add(ixs[13] as usize) as i32,
                *base.add(ixs[14] as usize) as i32,
                *base.add(ixs[15] as usize) as i32,
            );
        }
        let mut out = [0u32; 16];
        while k != 0 {
            let j = k.trailing_zeros() as usize;
            k &= k - 1;
            out[j] = *base.add(ixs[j] as usize);
        }
        _mm512_loadu_si512(out.as_ptr().cast())
    }
}

/// Predicated 16-lane 32-bit scatter (scale = 4, unsigned `u32` indices):
/// Uses AVX-512 `vptestmd` k-mask + unrolled fast path when all 16 lanes are active (or active-lane
/// scalar loop otherwise) to avoid microcoded `vpscatterdd` (~53 uops / 40+ cycles on AMD Zen 4/5).
#[inline(always)]
pub unsafe fn scatter_u32(base: *mut u32, idx: Reg, val: Reg, mask: Reg) {
    unsafe {
        let mut k = _mm512_test_epi32_mask(mask, mask);
        if k == 0 {
            return;
        }
        let mut ixs = [0u32; 16];
        let mut vs = [0u32; 16];
        _mm512_storeu_si512(ixs.as_mut_ptr().cast(), idx);
        _mm512_storeu_si512(vs.as_mut_ptr().cast(), val);
        if k == u16::MAX {
            // Full-mask unrolled fast path: break serial tzcnt/blsr dependency chain for store-pipe overlap.
            for j in 0..16 {
                *base.add(ixs[j] as usize) = vs[j];
            }
            return;
        }
        while k != 0 {
            let j = k.trailing_zeros() as usize;
            k &= k - 1;
            *base.add(ixs[j] as usize) = vs[j];
        }
    }
}

/// Hardware 16-lane stream compaction (`vpcompressd` + `popcnt`):
/// packs active lanes of `val` (`mask[j] != 0`) contiguously at low lanes and returns `(packed, count)`.
#[inline(always)]
pub unsafe fn compact_u32(val: Reg, mask: Reg) -> (Reg, u32) {
    unsafe {
        let k = _mm512_test_epi32_mask(mask, mask);
        (_mm512_maskz_compress_epi32(k, val), k.count_ones())
    }
}

/// Native AVX-512 k-mask lane select (`_mm512_mask_blend_epi32`): picks `a` where `mask != 0`, else `b`.
#[inline(always)]
pub unsafe fn vblendm_u32(mask: Reg, a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_mask_blend_epi32(_mm512_test_epi32_mask(mask, mask), b, a) }
}

/// Native AVX-512 single-op mask tests (`vptestmd` / `vpmovd2m`) avoiding horizontal vector reductions.
#[inline(always)]
pub unsafe fn vanyq_u32(a: Reg) -> bool {
    unsafe { _mm512_test_epi32_mask(a, a) != 0 }
}

#[inline(always)]
pub unsafe fn vallq_u32(a: Reg) -> bool {
    unsafe { _mm512_movepi32_mask(a) == u16::MAX }
}

// ============================================================================
// P9: Native SIMD f32 arithmetic/FMA (bit-packed in __m512i) & intra-reg shuffles
// ============================================================================

#[inline(always)]
pub unsafe fn vfaddq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_add_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfsubq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_sub_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfmulq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_mul_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfdivq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_div_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vsqrtq_f32_bits(a: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_sqrt_ps(_mm512_castsi512_ps(a))) }
}
#[inline(always)]
pub unsafe fn vfmaq_f32_bits(a: Reg, b: Reg, c: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_fmadd_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b), _mm512_castsi512_ps(c))) }
}
#[inline(always)]
pub unsafe fn vfminq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_min_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfmaxq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_max_ps(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpeqq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_EQ_OQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpneq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_NEQ_UQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpltq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_LT_OQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpleq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_LE_OQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpgtq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_GT_OQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vfcmpgeq_f32_bits(a: Reg, b: Reg) -> Reg {
    unsafe { lanes(_mm512_cmp_ps_mask::<_CMP_GE_OQ>(_mm512_castsi512_ps(a), _mm512_castsi512_ps(b))) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_s32_bits(a: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_cvtepi32_ps(a)) }
}
#[inline(always)]
pub unsafe fn vcvtq_f32_u32_bits(a: Reg) -> Reg {
    unsafe { _mm512_castps_si512(_mm512_cvtepu32_ps(a)) }
}
#[inline(always)]
pub unsafe fn vcvtq_s32_f32_bits(a: Reg) -> Reg {
    unsafe { _mm512_cvttps_epi32(_mm512_castsi512_ps(a)) }
}
#[inline(always)]
pub unsafe fn vcvtq_u32_f32_bits(a: Reg) -> Reg {
    unsafe { _mm512_cvttps_epu32(_mm512_castsi512_ps(a)) }
}
/// Swap adjacent 32-bit lanes (`lane ^ 1`): single `vpshufd` (0xB1).
#[inline(always)]
pub unsafe fn vshuf_xor1_u32(a: Reg) -> Reg {
    unsafe { _mm512_shuffle_epi32::<0xB1>(a) }
}
/// Swap 64-bit pairs (`lane ^ 2`): single `vpshufd` (0x4E).
#[inline(always)]
pub unsafe fn vshuf_xor2_u32(a: Reg) -> Reg {
    unsafe { _mm512_shuffle_epi32::<0x4E>(a) }
}
/// Swap 128-bit quads (`lane ^ 4`): single `vshufi32x4` (0xB1).
#[inline(always)]
pub unsafe fn vshuf_xor4_u32(a: Reg) -> Reg {
    unsafe { _mm512_shuffle_i32x4::<0xB1>(a, a) }
}
/// Swap 256-bit halves (`lane ^ 8`): single `vshufi32x4` (0x4E).
#[inline(always)]
pub unsafe fn vshuf_xor8_u32(a: Reg) -> Reg {
    unsafe { _mm512_shuffle_i32x4::<0x4E>(a, a) }
}
#[inline(always)]
pub unsafe fn vshuf_up1_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm512_alignr_epi32::<15>(cur, prev) }
}
#[inline(always)]
pub unsafe fn vshuf_up1_first_u32(cur: Reg) -> Reg {
    unsafe { _mm512_permutexvar_epi32(_mm512_setr_epi32(0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14), cur) }
}
#[inline(always)]
pub unsafe fn vshuf_up2_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm512_alignr_epi32::<14>(cur, prev) }
}
#[inline(always)]
pub unsafe fn vshuf_up2_first_u32(cur: Reg) -> Reg {
    unsafe { _mm512_permutexvar_epi32(_mm512_setr_epi32(0, 1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13), cur) }
}
#[inline(always)]
pub unsafe fn vshuf_up4_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm512_alignr_epi32::<12>(cur, prev) }
}
#[inline(always)]
pub unsafe fn vshuf_up4_first_u32(cur: Reg) -> Reg {
    unsafe { _mm512_shuffle_i32x4::<0x90>(cur, cur) }
}
#[inline(always)]
pub unsafe fn vshuf_up8_u32(prev: Reg, cur: Reg) -> Reg {
    unsafe { _mm512_alignr_epi32::<8>(cur, prev) }
}
#[inline(always)]
pub unsafe fn vshuf_up8_first_u32(cur: Reg) -> Reg {
    unsafe { _mm512_shuffle_i32x4::<0x44>(cur, cur) }
}

/// SIMD-zip 16 lanes of `(lo, hi)` 32-bit halves into 16 lane-ordered 64-bit addresses, substituting
/// `fallback` (`NO_LANE`) for lanes where `k == 0`. Replaces a ~100-instruction scalar branch/shift loop.
#[inline(always)]
pub unsafe fn vzip_addrs_u64(lo: Reg, hi: Reg, k: Reg, fallback: u64) -> [usize; 16] {
    unsafe {
        let idx0 = _mm512_setr_epi32(0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23);
        let idx1 = _mm512_setr_epi32(8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31);
        let km = _mm512_test_epi32_mask(k, k);
        let z = _mm512_set1_epi64(fallback as i64);
        let v0 = _mm512_mask_blend_epi64(km as u8, z, _mm512_permutex2var_epi32(lo, idx0, hi));
        let v1 = _mm512_mask_blend_epi64((km >> 8) as u8, z, _mm512_permutex2var_epi32(lo, idx1, hi));
        let mut out = [0usize; 16];
        _mm512_storeu_si512(out.as_mut_ptr().cast(), v0);
        _mm512_storeu_si512(out.as_mut_ptr().add(8).cast(), v1);
        out
    }
}

/// Returns `(true, addr0)` when all 16 lanes share the exact same 64-bit `(lo, hi)` value.
#[inline(always)]
pub unsafe fn vpair_all_eq(lo: Reg, hi: Reg) -> (bool, u64) {
    unsafe {
        let l0 = _mm_cvtsi128_si32(_mm512_castsi512_si128(lo));
        let h0 = _mm_cvtsi128_si32(_mm512_castsi512_si128(hi));
        let ne = _mm512_cmpneq_epi32_mask(lo, _mm512_set1_epi32(l0))
            | _mm512_cmpneq_epi32_mask(hi, _mm512_set1_epi32(h0));
        (ne == 0, ((h0 as u32 as u64) << 32) | (l0 as u32 as u64))
    }
}

/// Pack 16 scalar `u32` values into a ZMM register in-register (avoiding 16×4B-store → 64B-load STLF stalls).
#[inline(always)]
pub unsafe fn vpack16_u32(v: [u32; 16]) -> Reg {
    unsafe {
        _mm512_setr_epi32(
            v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32,
            v[4] as i32, v[5] as i32, v[6] as i32, v[7] as i32,
            v[8] as i32, v[9] as i32, v[10] as i32, v[11] as i32,
            v[12] as i32, v[13] as i32, v[14] as i32, v[15] as i32,
        )
    }
}

/// Software L1 prefetch hint (`prefetcht0`).
#[inline(always)]
pub unsafe fn vprefetch_t0(p: *const u8) {
    unsafe { _mm_prefetch::<_MM_HINT_T0>(p.cast()) }
}
