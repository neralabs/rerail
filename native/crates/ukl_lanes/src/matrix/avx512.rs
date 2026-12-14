//! Hardware 512-bit AVX-512 matrix tile kernels for x86-64 (Zen 5 / Sapphire Rapids / Ice Lake+).
//!
//! Uses all 16 rows of the 16×16 accumulator tile resident in 16 ZMM registers (`c0..c15`):
//! - `f32`: `_mm512_fmadd_ps` (16 FMAs per instruction)
//! - `f16`: hardware `_mm512_cvtph_ps` (F16C) + `_mm512_fmadd_ps`
//! - `bf16`: hardware `vdpbf16ps` (`avx512bf16`, 32 bf16 MACs/inst), falling back to shift-16 + FMA
//! - `i8`: hardware `vpdpbusd` (`avx512vnni`, 64 i8 MACs/inst via exact signed `a^0x80` bias),
//!   falling back to `avx512bw` widen + `vpmulld`
//! - `b1`: hardware `vpopcntq` (`avx512vpopcntdq`, 512 bits AND+popcnt in 2 instructions),
//!   falling back to 512-bit `vpshufb` nibble popcnt.
#![allow(clippy::missing_safety_doc, clippy::needless_range_loop)]

extern crate std;

use core::arch::x86_64::*;

/// Whether baseline 512-bit AVX-512 matrix tiles are available on this x86-64 CPU.
#[inline(always)]
pub fn available() -> bool {
    std::is_x86_feature_detected!("avx512f")
        && std::is_x86_feature_detected!("avx512bw")
        && std::is_x86_feature_detected!("avx512dq")
        && std::is_x86_feature_detected!("avx512vl")
        && std::is_x86_feature_detected!("f16c")
}

#[inline(always)]
fn has_bf16() -> bool {
    std::is_x86_feature_detected!("avx512bf16")
}

#[inline(always)]
fn has_vnni() -> bool {
    std::is_x86_feature_detected!("avx512vnni")
}

#[inline(always)]
fn has_vpopcntdq() -> bool {
    std::is_x86_feature_detected!("avx512vpopcntdq")
}

#[target_feature(enable = "avx512f")]
pub unsafe fn mma_f32(c: &mut [f32; 256], a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_ps(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_ps(cp.add(i * 16)) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for kk in 0..k {
        let bv = unsafe { _mm512_loadu_ps(bp.add(kk * ldb)) };
        for i in 0..16 {
            let av = unsafe { _mm512_set1_ps(*ap.add(i * lda + kk)) };
            acc[i] = _mm512_fmadd_ps(av, bv, acc[i]);
        }
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_ps(cp.add(i * 16), acc[i]) };
    }
}

#[target_feature(enable = "avx512f,f16c")]
pub unsafe fn mma_f16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_ps(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_ps(cp.add(i * 16)) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut a_f32 = [[0.0f32; 16]; 16];
    let mut k0 = 0usize;
    while k0 < k {
        let kn = (k - k0).min(16);
        if kn == 16 {
            for i in 0..16 {
                let h = unsafe { _mm256_loadu_si256(ap.add(i * lda + k0) as *const __m256i) };
                let f = _mm512_cvtph_ps(h);
                unsafe { _mm512_storeu_ps(a_f32[i].as_mut_ptr(), f) };
            }
        } else {
            let mut tmp = [0u16; 16];
            for i in 0..16 {
                for dk in 0..kn {
                    tmp[dk] = unsafe { *ap.add(i * lda + k0 + dk) };
                }
                let h = unsafe { _mm256_loadu_si256(tmp.as_ptr() as *const __m256i) };
                let f = _mm512_cvtph_ps(h);
                unsafe { _mm512_storeu_ps(a_f32[i].as_mut_ptr(), f) };
            }
        }
        for dk in 0..kn {
            let bh = unsafe { _mm256_loadu_si256(bp.add((k0 + dk) * ldb) as *const __m256i) };
            let bv = _mm512_cvtph_ps(bh);
            for i in 0..16 {
                let av = _mm512_set1_ps(a_f32[i][dk]);
                acc[i] = _mm512_fmadd_ps(av, bv, acc[i]);
            }
        }
        k0 += kn;
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_ps(cp.add(i * 16), acc[i]) };
    }
}

pub unsafe fn mma_bf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    if has_bf16() {
        unsafe { mma_bf16_dpbf16(c, a, lda, b, ldb, k) }
    } else {
        unsafe { mma_bf16_fma(c, a, lda, b, ldb, k) }
    }
}

#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn mma_bf16_dpbf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_ps(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_ps(cp.add(i * 16)) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut kk = 0usize;
    while kk + 1 < k {
        let b0 = unsafe { _mm256_loadu_si256(bp.add(kk * ldb) as *const __m256i) };
        let b1 = unsafe { _mm256_loadu_si256(bp.add((kk + 1) * ldb) as *const __m256i) };
        let b_pair = _mm512_or_si512(_mm512_cvtepu16_epi32(b0), _mm512_slli_epi32::<16>(_mm512_cvtepu16_epi32(b1)));
        for i in 0..16 {
            let pair = unsafe { (ap.add(i * lda + kk) as *const u32).read_unaligned() };
            let a_pair = _mm512_set1_epi32(pair as i32);
            let mut dst = acc[i];
            unsafe {
                core::arch::asm!(
                    "vdpbf16ps {dst:z}, {a:z}, {b:z}",
                    dst = inout(zmm_reg) dst,
                    a = in(zmm_reg) a_pair,
                    b = in(zmm_reg) b_pair,
                    options(pure, nomem, nostack),
                );
            }
            acc[i] = dst;
        }
        kk += 2;
    }
    if kk < k {
        let bh = unsafe { _mm256_loadu_si256(bp.add(kk * ldb) as *const __m256i) };
        let bv = _mm512_castsi512_ps(_mm512_slli_epi32::<16>(_mm512_cvtepu16_epi32(bh)));
        for i in 0..16 {
            let bits = u32::from(unsafe { *ap.add(i * lda + kk) }) << 16;
            let av = _mm512_set1_ps(f32::from_bits(bits));
            acc[i] = _mm512_fmadd_ps(av, bv, acc[i]);
        }
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_ps(cp.add(i * 16), acc[i]) };
    }
}

#[target_feature(enable = "avx512f")]
unsafe fn mma_bf16_fma(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_ps(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_ps(cp.add(i * 16)) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for kk in 0..k {
        let bh = unsafe { _mm256_loadu_si256(bp.add(kk * ldb) as *const __m256i) };
        let bv = _mm512_castsi512_ps(_mm512_slli_epi32::<16>(_mm512_cvtepu16_epi32(bh)));
        for i in 0..16 {
            let bits = u32::from(unsafe { *ap.add(i * lda + kk) }) << 16;
            let av = _mm512_set1_ps(f32::from_bits(bits));
            acc[i] = _mm512_fmadd_ps(av, bv, acc[i]);
        }
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_ps(cp.add(i * 16), acc[i]) };
    }
}

pub unsafe fn mma_i8(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    if has_vnni() {
        unsafe { mma_i8_vnni(c, a, lda, b, ldb, k) }
    } else {
        unsafe { mma_i8_bw(c, a, lda, b, ldb, k) }
    }
}

/// Exact signed `i8 × i8 -> i32` via AVX-512 VNNI `vpdpbusd`:
/// `a_i8 * b_i8 = (a_i8 ^ 0x80) * b_i8 - 128 * b_i8`.
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn mma_i8_vnni(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_si512(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_si512(cp.add(i * 16) as *const __m512i) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let ones_u8 = _mm512_set1_epi8(1);
    let mut b_col_sum = _mm512_setzero_si512();
    let mut kk = 0usize;
    while kk + 3 < k {
        let r0 = _mm512_cvtepu8_epi32(unsafe { _mm_loadu_si128(bp.add(kk * ldb) as *const __m128i) });
        let r1 = _mm512_slli_epi32::<8>(_mm512_cvtepu8_epi32(unsafe { _mm_loadu_si128(bp.add((kk + 1) * ldb) as *const __m128i) }));
        let r2 = _mm512_slli_epi32::<16>(_mm512_cvtepu8_epi32(unsafe { _mm_loadu_si128(bp.add((kk + 2) * ldb) as *const __m128i) }));
        let r3 = _mm512_slli_epi32::<24>(_mm512_cvtepu8_epi32(unsafe { _mm_loadu_si128(bp.add((kk + 3) * ldb) as *const __m128i) }));
        let b_quad = _mm512_or_si512(_mm512_or_si512(r0, r1), _mm512_or_si512(r2, r3));
        b_col_sum = _mm512_dpbusd_epi32(b_col_sum, ones_u8, b_quad);
        for i in 0..16 {
            let quad = unsafe { (ap.add(i * lda + kk) as *const u32).read_unaligned() } ^ 0x8080_8080;
            let a_quad = _mm512_set1_epi32(quad as i32);
            acc[i] = _mm512_dpbusd_epi32(acc[i], a_quad, b_quad);
        }
        kk += 4;
    }
    let b_corr = _mm512_slli_epi32::<7>(b_col_sum);
    for i in 0..16 {
        acc[i] = _mm512_sub_epi32(acc[i], b_corr);
    }
    while kk < k {
        let bv = _mm512_cvtepi8_epi32(unsafe { _mm_loadu_si128(bp.add(kk * ldb) as *const __m128i) });
        for i in 0..16 {
            let av = _mm512_set1_epi32(i32::from(unsafe { *ap.add(i * lda + kk) }));
            acc[i] = _mm512_add_epi32(acc[i], _mm512_mullo_epi32(av, bv));
        }
        kk += 1;
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_si512(cp.add(i * 16) as *mut __m512i, acc[i]) };
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn mma_i8_bw(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    let mut acc = [_mm512_setzero_si512(); 16];
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        acc[i] = unsafe { _mm512_loadu_si512(cp.add(i * 16) as *const __m512i) };
    }
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for kk in 0..k {
        let bv = _mm512_cvtepi8_epi32(unsafe { _mm_loadu_si128(bp.add(kk * ldb) as *const __m128i) });
        for i in 0..16 {
            let av = _mm512_set1_epi32(i32::from(unsafe { *ap.add(i * lda + kk) }));
            acc[i] = _mm512_add_epi32(acc[i], _mm512_mullo_epi32(av, bv));
        }
    }
    for i in 0..16 {
        unsafe { _mm512_storeu_si512(cp.add(i * 16) as *mut __m512i, acc[i]) };
    }
}

pub unsafe fn mma_b1(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    if has_vpopcntdq() {
        unsafe { mma_b1_vpopcnt(c, a, lda, b, ldb, k_words) }
    } else {
        unsafe { mma_b1_bw(c, a, lda, b, ldb, k_words) }
    }
}

#[target_feature(enable = "avx512f,avx512vpopcntdq")]
unsafe fn mma_b1_vpopcnt(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    let mut acc_lo = [_mm512_setzero_si512(); 16];
    let mut acc_hi = [_mm512_setzero_si512(); 16];
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut b_col = [0u64; 16];
    for w in 0..k_words {
        for j in 0..16 {
            b_col[j] = unsafe { *bp.add(j * ldb + w) };
        }
        let b_lo = unsafe { _mm512_loadu_si512(b_col.as_ptr() as *const __m512i) };
        let b_hi = unsafe { _mm512_loadu_si512(b_col.as_ptr().add(8) as *const __m512i) };
        for i in 0..16 {
            let av = _mm512_set1_epi64(unsafe { *ap.add(i * lda + w) } as i64);
            acc_lo[i] = _mm512_add_epi64(acc_lo[i], _mm512_popcnt_epi64(_mm512_and_si512(av, b_lo)));
            acc_hi[i] = _mm512_add_epi64(acc_hi[i], _mm512_popcnt_epi64(_mm512_and_si512(av, b_hi)));
        }
    }
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        let lo32 = _mm512_cvtepi64_epi32(acc_lo[i]);
        let hi32 = _mm512_cvtepi64_epi32(acc_hi[i]);
        let delta = _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo32), hi32);
        let cur = unsafe { _mm512_loadu_si512(cp.add(i * 16) as *const __m512i) };
        unsafe { _mm512_storeu_si512(cp.add(i * 16) as *mut __m512i, _mm512_add_epi32(cur, delta)) };
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn mma_b1_bw(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    let lut = _mm512_setr_epi64(
        0x0302_0201_0201_0100u64 as i64,
        0x0403_0302_0302_0201u64 as i64,
        0x0302_0201_0201_0100u64 as i64,
        0x0403_0302_0302_0201u64 as i64,
        0x0302_0201_0201_0100u64 as i64,
        0x0403_0302_0302_0201u64 as i64,
        0x0302_0201_0201_0100u64 as i64,
        0x0403_0302_0302_0201u64 as i64,
    );
    let mask = _mm512_set1_epi8(0x0F);
    let zero = _mm512_setzero_si512();
    let mut acc_lo = [_mm512_setzero_si512(); 16];
    let mut acc_hi = [_mm512_setzero_si512(); 16];
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut b_col = [0u64; 16];
    for w in 0..k_words {
        for j in 0..16 {
            b_col[j] = unsafe { *bp.add(j * ldb + w) };
        }
        let b_lo = unsafe { _mm512_loadu_si512(b_col.as_ptr() as *const __m512i) };
        let b_hi = unsafe { _mm512_loadu_si512(b_col.as_ptr().add(8) as *const __m512i) };
        for i in 0..16 {
            let av = _mm512_set1_epi64(unsafe { *ap.add(i * lda + w) } as i64);
            let xlo = _mm512_and_si512(av, b_lo);
            let plo = _mm512_add_epi8(
                _mm512_shuffle_epi8(lut, _mm512_and_si512(xlo, mask)),
                _mm512_shuffle_epi8(lut, _mm512_and_si512(_mm512_srli_epi16::<4>(xlo), mask)),
            );
            acc_lo[i] = _mm512_add_epi64(acc_lo[i], _mm512_sad_epu8(plo, zero));
            let xhi = _mm512_and_si512(av, b_hi);
            let phi = _mm512_add_epi8(
                _mm512_shuffle_epi8(lut, _mm512_and_si512(xhi, mask)),
                _mm512_shuffle_epi8(lut, _mm512_and_si512(_mm512_srli_epi16::<4>(xhi), mask)),
            );
            acc_hi[i] = _mm512_add_epi64(acc_hi[i], _mm512_sad_epu8(phi, zero));
        }
    }
    let cp = c.as_mut_ptr();
    for i in 0..16 {
        let lo32 = _mm512_cvtepi64_epi32(acc_lo[i]);
        let hi32 = _mm512_cvtepi64_epi32(acc_hi[i]);
        let delta = _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo32), hi32);
        let cur = unsafe { _mm512_loadu_si512(cp.add(i * 16) as *const __m512i) };
        unsafe { _mm512_storeu_si512(cp.add(i * 16) as *mut __m512i, _mm512_add_epi32(cur, delta)) };
    }
}
