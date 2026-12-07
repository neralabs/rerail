//! Hardware matrix tile operations for UglyKL's 16×16 MMA fragments (`ukl/matrix.h`).
//!
//! Dispatches at run time to the best matrix unit on the CPU:
//! 1. **ARM / Apple SME2** ([`Backend::Sme2`], Apple M4/M5 512-bit ZA tiles): `FMOPA` (`f32`, `f16`),
//!    `BFMOPA` (`bf16`), `SMOPA` (`i8`), `BMOPA` (`b1`).
//! 2. **Apple AMX** ([`Backend::AppleAmx`], Apple M1–M3 coprocessor): `FMA32` (`f32`, `f16`, `bf16`)
//!    and `MAC16` (`i8`), plus NEON `vcnt` (`b1`).
//! 3. **x86-64 AVX-512** ([`Backend::Avx512`], Zen 5 / Sapphire Rapids / Ice Lake+): 512-bit ZMM tiles with
//!    `vdpbf16ps` (`bf16`), `vpdpbusd` (`i8`), `vcvtph2ps`+`vfmadd231ps` (`f16`), `vpopcntq` (`b1`).
//! 4. **ARM64 NEON / DotProd / I8MM / BF16** ([`Backend::NeonDot`], Linux ARMv8.2/v9 Cortex-X925/A725/Neoverse):
//!    `smmla`/`sdot` (`i8`), `bfmmla` (`bf16`), `fcvtl`+FMA (`f16`), `vcnt` (`b1`).
//! 5. **Portable scalar fallback** ([`Backend::Scalar`]): exact reference for WASM and pre-AVX-512 x86-64.
#![allow(clippy::missing_safety_doc)]

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
pub mod amx;
#[cfg(target_arch = "x86_64")]
pub mod avx512;
#[cfg(target_arch = "aarch64")]
pub mod neon_dot;

#[cfg(ukl_sme2)]
pub mod sme2 {
    unsafe extern "C" {
        pub fn ukl_sme2_svl_u32() -> u32;
        pub fn ukl_sme2_mma_f32(c: *mut f32, a: *const f32, lda: u32, b: *const f32, ldb: u32, k: u32);
        pub fn ukl_sme2_mma_f16(c: *mut f32, a: *const u16, lda: u32, b: *const u16, ldb: u32, k: u32);
        pub fn ukl_sme2_mma_bf16(c: *mut f32, a: *const u16, lda: u32, b: *const u16, ldb: u32, k: u32);
        pub fn ukl_sme2_mma_i8(c: *mut i32, a: *const i8, lda: u32, b: *const i8, ldb: u32, k: u32);
        pub fn ukl_sme2_mma_b1(c: *mut i32, a: *const u64, lda: u32, b: *const u64, ldb: u32, k_words: u32);
        pub fn ukl_sme2_gemm_tile_f16(c: *mut f32, ldc: u32, lc: u32, a: *const u16, lda: u32, la: u32, b: *const u16, ldb: u32, lb: u32, k: u32);
        pub fn ukl_sme2_gemm_tile_bf16(c: *mut f32, ldc: u32, lc: u32, a: *const u16, lda: u32, la: u32, b: *const u16, ldb: u32, lb: u32, k: u32);
        pub fn ukl_sme2_gemm_tile_i8(c: *mut i32, ldc: u32, lc: u32, a: *const i8, lda: u32, la: u32, b: *const i8, ldb: u32, lb: u32, k: u32);
        pub fn ukl_sme2_gemm_tile_b1(c: *mut i32, ldc: u32, lc: u32, a: *const u64, lda: u32, la: u32, b: *const u64, ldb: u32, lb: u32, k_words: u32);

        // P4: 512-bit Streaming SVE2 non-GEMM vector kernels
        pub fn ukl_sme2_popcnt_u32(dst: *mut u32, src: *const u32, n: usize);
        pub fn ukl_sme2_popcnt_sum_u64(src: *const u64, n: usize) -> u64;
        pub fn ukl_sme2_prefix_sum_u32(dst: *mut u32, src: *const u32, n: usize);
        pub fn ukl_sme2_count_eq_u8(src: *const u8, n: usize, needle: u8) -> usize;
        pub fn ukl_sme2_find_eq_masks_u8(out_masks: *mut u64, src: *const u8, n: usize, needle: u8) -> usize;
        pub fn ukl_sme2_find_crlf_masks_u8(out_masks: *mut u64, src: *const u8, n: usize) -> usize;
        pub fn ukl_sme2_fma_f32(dst: *mut f32, a: *const f32, b: *const f32, c: *const f32, n: usize);
        pub fn ukl_sme2_eor3_u32(dst: *mut u32, a: *const u32, b: *const u32, c: *const u32, n: usize);

        // P5: ZA Transpose & 512-bit AoS<->SoA
        pub fn ukl_sme2_transpose_16x16_u32(dst: *mut u32, dst_stride: u32, src: *const u32, src_stride: u32);
        pub fn ukl_sme2_transpose_16x16_u32_batch(dst: *mut u32, src: *const u32, num_tiles: usize);
        pub fn ukl_sme2_transpose_64x64_u8(dst: *mut u8, dst_stride: u32, src: *const u8, src_stride: u32);
        pub fn ukl_sme2_transpose_64x64_u8_batch(dst: *mut u8, src: *const u8, num_tiles: usize);
        pub fn ukl_sme2_aos4_to_soa4_u32(out0: *mut u32, out1: *mut u32, out2: *mut u32, out3: *mut u32, src: *const u32, n: usize);
        pub fn ukl_sme2_soa4_to_aos4_u32(dst: *mut u32, in0: *const u32, in1: *const u32, in2: *const u32, in3: *const u32, n: usize);

        // P6: Hardware 64-byte LUT Classification (svtbl_u8 & svtbl2_u8)
        pub fn ukl_sme2_classify_u4(dst: *mut u8, src: *const u8, n: usize, lut16: *const u8);
        pub fn ukl_sme2_classify_ascii128(dst: *mut u8, src: *const u8, n: usize, lut128: *const u8);

        // P8: Parallel 16x16 prefix scan via ZA
        pub fn ukl_sme2_scan16_rows_u32(dst: *mut u32, dst_stride: u32, src: *const u32, src_stride: u32);
        pub fn ukl_sme2_scan16_rows_u32_batch(dst: *mut u32, src: *const u32, num_tiles: usize);
        pub fn ukl_sme2_scan16_rows_f32(dst: *mut f32, dst_stride: u32, src: *const f32, src_stride: u32);
        pub fn ukl_sme2_scan16_rows_f32_batch(dst: *mut f32, src: *const f32, num_tiles: usize);
        pub fn ukl_sme2_match_byteset256_masks_u8(
            out_masks: *mut u64,
            codes: *const u8,
            n: usize,
            mem256: *const u8,
            has_hi: u32,
        );
        pub fn ukl_sme2_sort_u64_blocks_16x8(src: *const u64, dst: *mut u64, num_blocks: usize);
        pub fn ukl_sme2_key_mix_u64(h: *mut u64, v: *const u64, n: usize);
        pub fn ukl_sme2_key_mix_const_u64(h: *mut u64, val: u64, n: usize);
        pub fn ukl_sme2_bitmap_op_popcnt_u64(dst: *mut u64, src: *const u64, n: usize, op: u32) -> u64;
    }
}

/// Active CPU matrix backend selected at run time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Backend {
    Sme2,
    AppleAmx,
    Avx512,
    NeonDot,
    Scalar,
}

/// Whether the CPU has 512-bit SME2 (`svcntw() == 16`) compiled in and enabled by the OS.
/// Cached atomically after the first probe to avoid `sysctlbyname`/`getauxval` and `smstart`/`smstop`
/// overhead on hot calls.
#[inline(always)]
pub fn sme2_available() -> bool {
    use core::sync::atomic::{AtomicU8, Ordering};
    static CACHED: AtomicU8 = AtomicU8::new(0);
    let v = CACHED.load(Ordering::Relaxed);
    if v != 0 {
        return v == 2;
    }
    let ok = probe_sme2_available();
    CACHED.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
    ok
}

#[cold]
fn probe_sme2_available() -> bool {
    #[cfg(all(ukl_sme2, target_arch = "aarch64", target_os = "macos"))]
    {
        unsafe extern "C" {
            fn sysctlbyname(name: *const u8, oldp: *mut u8, oldlenp: *mut usize, newp: *const u8, newlen: usize) -> i32;
        }
        let mut val: i32 = 0;
        let mut len: usize = core::mem::size_of::<i32>();
        let rc = unsafe {
            sysctlbyname(
                c"hw.optional.arm.FEAT_SME2".as_ptr().cast(),
                (&mut val as *mut i32).cast(),
                &mut len,
                core::ptr::null(),
                0,
            )
        };
        if rc == 0 && val != 0 {
            return unsafe { sme2::ukl_sme2_svl_u32() == 16 };
        }
        false
    }
    #[cfg(all(ukl_sme2, target_arch = "aarch64", target_os = "linux"))]
    {
        const AT_HWCAP2: usize = 26;
        const HWCAP2_SME2: usize = 1 << 37;
        unsafe extern "C" {
            fn getauxval(kind: usize) -> usize;
        }
        if (unsafe { getauxval(AT_HWCAP2) } & HWCAP2_SME2) != 0 {
            return unsafe { sme2::ukl_sme2_svl_u32() == 16 };
        }
        false
    }
    #[cfg(not(all(ukl_sme2, target_arch = "aarch64", any(target_os = "macos", target_os = "linux"))))]
    {
        false
    }
}

/// Best matrix backend available on this CPU.
pub fn backend() -> Backend {
    if sme2_available() {
        return Backend::Sme2;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if amx::available() {
            return Backend::AppleAmx;
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if avx512::available() {
            return Backend::Avx512;
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        if neon_dot::available() {
            return Backend::NeonDot;
        }
    }
    Backend::Scalar
}

/// IEEE 754 binary16 bits → `f32`.
#[inline(always)]
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = u32::from(h >> 15) << 31;
    let exp = u32::from((h >> 10) & 0x1F);
    let mant = u32::from(h & 0x3FF);
    let bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let shift = mant.leading_zeros() - 21;
            let e = 127 - 14 - shift;
            let m = (mant << (shift + 1)) & 0x3FF;
            sign | (e << 23) | (m << 13)
        }
    } else if exp == 31 {
        sign | (0xFF << 23) | (mant << 13)
    } else {
        sign | ((exp + 112) << 23) | (mant << 13)
    };
    f32::from_bits(bits)
}

/// `f32` → IEEE 754 binary16 bits (round-to-nearest-even).
#[inline(always)]
pub fn f32_to_f16(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;
    if exp == 255 {
        return sign | 0x7C00 | if mant != 0 { ((mant >> 13) as u16).max(1) } else { 0 };
    }
    let e = exp - 112;
    if e >= 31 {
        return sign | 0x7C00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = (mant | 0x0080_0000) >> (14 - e);
        return sign | ((m + 1) >> 1) as u16;
    }
    let round = mant + 0x0000_0FFF + ((mant >> 13) & 1);
    if (round & 0x0080_0000) != 0 {
        let e2 = e + 1;
        if e2 >= 31 { sign | 0x7C00 } else { sign | ((e2 as u16) << 10) }
    } else {
        sign | ((e as u16) << 10) | ((round >> 13) as u16)
    }
}

/// bfloat16 bits → `f32`.
#[inline(always)]
pub fn bf16_to_f32(h: u16) -> f32 {
    f32::from_bits(u32::from(h) << 16)
}

/// `f32` → bfloat16 bits (round-to-nearest-even).
#[inline(always)]
pub fn f32_to_bf16(x: f32) -> u16 {
    let bits = x.to_bits();
    if (bits & 0x7FFF_FFFF) > 0x7F80_0000 {
        return ((bits >> 16) | 0x0040) as u16;
    }
    let lsb = (bits >> 16) & 1;
    (bits.wrapping_add(0x7FFF + lsb) >> 16) as u16
}

/// Portable scalar reference implementations (16×16 tiles).
pub mod scalar {
    use super::{bf16_to_f32, f16_to_f32};

    pub fn mma_f32(c: &mut [f32; 256], a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
        for i in 0..16 {
            for j in 0..16 {
                let mut acc = c[i * 16 + j];
                for kk in 0..k {
                    acc += a[i * lda + kk] * b[kk * ldb + j];
                }
                c[i * 16 + j] = acc;
            }
        }
    }

    pub fn mma_f16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
        for i in 0..16 {
            for j in 0..16 {
                let mut acc = c[i * 16 + j];
                for kk in 0..k {
                    acc += f16_to_f32(a[i * lda + kk]) * f16_to_f32(b[kk * ldb + j]);
                }
                c[i * 16 + j] = acc;
            }
        }
    }

    pub fn mma_bf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
        for i in 0..16 {
            for j in 0..16 {
                let mut acc = c[i * 16 + j];
                for kk in 0..k {
                    acc += bf16_to_f32(a[i * lda + kk]) * bf16_to_f32(b[kk * ldb + j]);
                }
                c[i * 16 + j] = acc;
            }
        }
    }

    pub fn mma_i8(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
        for i in 0..16 {
            for j in 0..16 {
                let mut acc = c[i * 16 + j];
                for kk in 0..k {
                    acc = acc.wrapping_add(i32::from(a[i * lda + kk]) * i32::from(b[kk * ldb + j]));
                }
                c[i * 16 + j] = acc;
            }
        }
    }

    pub fn mma_b1(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
        for i in 0..16 {
            for j in 0..16 {
                let mut acc = c[i * 16 + j];
                for w in 0..k_words {
                    acc += (a[i * lda + w] & b[j * ldb + w]).count_ones() as i32;
                }
                c[i * 16 + j] = acc;
            }
        }
    }
}

/// `C[16×16 f32] += A[16×K f32] · B[K×16 f32]` (SME2 → Apple AMX → AVX-512 → NEON → Scalar).
pub fn mma_f32(c: &mut [f32; 256], a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
    assert!(a.len() >= 15 * lda + k && b.len() >= k.saturating_sub(1) * ldb + if k > 0 { 16 } else { 0 });
    match backend() {
        #[cfg(ukl_sme2)]
        Backend::Sme2 => unsafe { sme2::ukl_sme2_mma_f32(c.as_mut_ptr(), a.as_ptr(), lda as u32, b.as_ptr(), ldb as u32, k as u32) },
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        Backend::AppleAmx => unsafe { amx::mma_f32(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "x86_64")]
        Backend::Avx512 => unsafe { avx512::mma_f32(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "aarch64")]
        Backend::NeonDot => unsafe { neon_dot::mma_f32(c, a, lda, b, ldb, k) },
        _ => scalar::mma_f32(c, a, lda, b, ldb, k),
    }
}

/// `C[16×16 f32] += A[16×K f16] · B[K×16 f16]` (SME2 `FMOPA` → Apple AMX `FMA32` → AVX-512 F16C → NEON FP16 → Scalar).
pub fn mma_f16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    assert!(a.len() >= 15 * lda + k && b.len() >= k.saturating_sub(1) * ldb + if k > 0 { 16 } else { 0 });
    match backend() {
        #[cfg(ukl_sme2)]
        Backend::Sme2 => unsafe { sme2::ukl_sme2_mma_f16(c.as_mut_ptr(), a.as_ptr(), lda as u32, b.as_ptr(), ldb as u32, k as u32) },
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        Backend::AppleAmx => unsafe { amx::mma_f16(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "x86_64")]
        Backend::Avx512 => unsafe { avx512::mma_f16(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "aarch64")]
        Backend::NeonDot => unsafe { neon_dot::mma_f16(c, a, lda, b, ldb, k) },
        _ => scalar::mma_f16(c, a, lda, b, ldb, k),
    }
}

/// `C[16×16 f32] += A[16×K bf16] · B[K×16 bf16]` (SME2 `BFMOPA` → Apple AMX `FMA32` → AVX-512 `vdpbf16ps` → ARM64 `bfmmla` → Scalar).
pub fn mma_bf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    assert!(a.len() >= 15 * lda + k && b.len() >= k.saturating_sub(1) * ldb + if k > 0 { 16 } else { 0 });
    match backend() {
        #[cfg(ukl_sme2)]
        Backend::Sme2 => unsafe { sme2::ukl_sme2_mma_bf16(c.as_mut_ptr(), a.as_ptr(), lda as u32, b.as_ptr(), ldb as u32, k as u32) },
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        Backend::AppleAmx => unsafe { amx::mma_bf16(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "x86_64")]
        Backend::Avx512 => unsafe { avx512::mma_bf16(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "aarch64")]
        Backend::NeonDot => unsafe { neon_dot::mma_bf16(c, a, lda, b, ldb, k) },
        _ => scalar::mma_bf16(c, a, lda, b, ldb, k),
    }
}

/// `C[16×16 i32] += A[16×K i8] · B[K×16 i8]` (SME2 `SMOPA` → Apple AMX `MAC16` → AVX-512 VNNI `vpdpbusd` → ARM64 `smmla`/`sdot` → Scalar).
pub fn mma_i8(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    assert!(a.len() >= 15 * lda + k && b.len() >= k.saturating_sub(1) * ldb + if k > 0 { 16 } else { 0 });
    match backend() {
        #[cfg(ukl_sme2)]
        Backend::Sme2 => unsafe { sme2::ukl_sme2_mma_i8(c.as_mut_ptr(), a.as_ptr(), lda as u32, b.as_ptr(), ldb as u32, k as u32) },
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        Backend::AppleAmx => unsafe { amx::mma_i8(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "x86_64")]
        Backend::Avx512 => unsafe { avx512::mma_i8(c, a, lda, b, ldb, k) },
        #[cfg(target_arch = "aarch64")]
        Backend::NeonDot => unsafe { neon_dot::mma_i8(c, a, lda, b, ldb, k) },
        _ => scalar::mma_i8(c, a, lda, b, ldb, k),
    }
}

/// `C[16×16 i32] += popcount(A[16×k_words u64] & B[16×k_words u64])` (SME2 `BMOPA` → AVX-512 `vpopcntq` → NEON `vcnt` → Scalar).
pub fn mma_b1(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    assert!(a.len() >= 15 * lda + k_words && b.len() >= 15 * ldb + k_words);
    match backend() {
        #[cfg(ukl_sme2)]
        Backend::Sme2 => unsafe { sme2::ukl_sme2_mma_b1(c.as_mut_ptr(), a.as_ptr(), lda as u32, b.as_ptr(), ldb as u32, k_words as u32) },
        #[cfg(target_arch = "x86_64")]
        Backend::Avx512 => unsafe { avx512::mma_b1(c, a, lda, b, ldb, k_words) },
        #[cfg(target_arch = "aarch64")]
        Backend::NeonDot | Backend::AppleAmx => unsafe { neon_dot::mma_b1(c, a, lda, b, ldb, k_words) },
        _ => scalar::mma_b1(c, a, lda, b, ldb, k_words),
    }
}

/// Matrix memory layout, matching `UKL_ROW_MAJOR` / `UKL_COL_MAJOR` in `ukl/matrix.h`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    RowMajor = 0,
    ColMajor = 1,
}

/// Level-2 block dimension (`UKL_MMA_BLOCK = 64` in `ukl/matrix.h`: 4×4 grid of 16×16 hardware tiles).
pub const GEMM_BLOCK: usize = 64;

fn load_c_tile<T: Copy>(dst: &mut [T; 256], c: &[T], ldc: usize, lc: Layout, row0: usize, col0: usize) {
    for i in 0..16 {
        for j in 0..16 {
            let r = row0 + i;
            let col = col0 + j;
            dst[i * 16 + j] = match lc {
                Layout::RowMajor => c[r * ldc + col],
                Layout::ColMajor => c[col * ldc + r],
            };
        }
    }
}

fn store_c_tile<T: Copy>(src: &[T; 256], c: &mut [T], ldc: usize, lc: Layout, row0: usize, col0: usize) {
    for i in 0..16 {
        for j in 0..16 {
            let r = row0 + i;
            let col = col0 + j;
            match lc {
                Layout::RowMajor => c[r * ldc + col] = src[i * 16 + j],
                Layout::ColMajor => c[col * ldc + r] = src[i * 16 + j],
            }
        }
    }
}

/// Level-2 64×64 GEMM tile (`ukl_gemm_tile_f32` equivalent): `C[64×64] += A[64×K] · B[K×64]` (row-major A/B).
#[allow(clippy::too_many_arguments)] // Standard BLAS GEMM signature (c, ldc, layout, a, lda, b, ldb, k).
pub fn gemm_tile_f32(c: &mut [f32], ldc: usize, lc: Layout, a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
    let mut tile = [0.0f32; 256];
    for bi in 0..4 {
        let row0 = bi * 16;
        let a_sub = &a[row0 * lda..];
        for bj in 0..4 {
            let col0 = bj * 16;
            load_c_tile(&mut tile, c, ldc, lc, row0, col0);
            mma_f32(&mut tile, a_sub, lda, &b[col0..], ldb, k);
            store_c_tile(&tile, c, ldc, lc, row0, col0);
        }
    }
}

/// Level-2 64×64 GEMM tile (`ukl_gemm_tile_f16` equivalent): `C[64×64 f32] += A[64×K f16] · B[K×64 f16]`.
#[allow(clippy::too_many_arguments)] // Standard BLAS GEMM signature (c, ldc, layout, a, lda, b, ldb, k).
pub fn gemm_tile_f16(c: &mut [f32], ldc: usize, lc: Layout, a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut tile = [0.0f32; 256];
    for bi in 0..4 {
        let row0 = bi * 16;
        let a_sub = &a[row0 * lda..];
        for bj in 0..4 {
            let col0 = bj * 16;
            load_c_tile(&mut tile, c, ldc, lc, row0, col0);
            mma_f16(&mut tile, a_sub, lda, &b[col0..], ldb, k);
            store_c_tile(&tile, c, ldc, lc, row0, col0);
        }
    }
}

/// Level-2 64×64 GEMM tile (`ukl_gemm_tile_bf16` equivalent): `C[64×64 f32] += A[64×K bf16] · B[K×64 bf16]`.
#[allow(clippy::too_many_arguments)] // Standard BLAS GEMM signature (c, ldc, layout, a, lda, b, ldb, k).
pub fn gemm_tile_bf16(c: &mut [f32], ldc: usize, lc: Layout, a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut tile = [0.0f32; 256];
    for bi in 0..4 {
        let row0 = bi * 16;
        let a_sub = &a[row0 * lda..];
        for bj in 0..4 {
            let col0 = bj * 16;
            load_c_tile(&mut tile, c, ldc, lc, row0, col0);
            mma_bf16(&mut tile, a_sub, lda, &b[col0..], ldb, k);
            store_c_tile(&tile, c, ldc, lc, row0, col0);
        }
    }
}

/// Level-2 64×64 GEMM tile (`ukl_gemm_tile_i8` equivalent): `C[64×64 i32] += A[64×K i8] · B[K×64 i8]`.
#[allow(clippy::too_many_arguments)] // Standard BLAS GEMM signature (c, ldc, layout, a, lda, b, ldb, k).
pub fn gemm_tile_i8(c: &mut [i32], ldc: usize, lc: Layout, a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    let mut tile = [0i32; 256];
    for bi in 0..4 {
        let row0 = bi * 16;
        let a_sub = &a[row0 * lda..];
        for bj in 0..4 {
            let col0 = bj * 16;
            load_c_tile(&mut tile, c, ldc, lc, row0, col0);
            mma_i8(&mut tile, a_sub, lda, &b[col0..], ldb, k);
            store_c_tile(&tile, c, ldc, lc, row0, col0);
        }
    }
}

/// Level-2 64×64 1-bit GEMM tile (`ukl_gemm_tile_b1` equivalent): `C[64×64 i32] += popcount(A[64×kw] & B[64×kw])`.
#[allow(clippy::too_many_arguments)] // Standard BLAS GEMM signature (c, ldc, layout, a, lda, b, ldb, k_words).
pub fn gemm_tile_b1(c: &mut [i32], ldc: usize, lc: Layout, a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    let mut tile = [0i32; 256];
    for bi in 0..4 {
        let row0 = bi * 16;
        let a_sub = &a[row0 * lda..];
        for bj in 0..4 {
            let col0 = bj * 16;
            load_c_tile(&mut tile, c, ldc, lc, row0, col0);
            mma_b1(&mut tile, a_sub, lda, &b[col0 * ldb..], ldb, k_words);
            store_c_tile(&tile, c, ldc, lc, row0, col0);
        }
    }
}

/// C-ABI descriptor passed by `ukl/matrix.h`'s CPU matrix-unit override (`__ukl_matrix_op`)
/// for Level-2 64×64 GEMM tiles (`ukl_gemm_tile_{f16,bf16,i8,b1}`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct UklGemmDesc {
    pub c: u64,
    pub a: u64,
    pub b: u64,
    pub ldc: u32,
    pub lc: u32,
    pub lda: u32,
    pub la: u32,
    pub ldb: u32,
    pub lb: u32,
    pub k: u32,
    pub _pad: u32,
}

/// Matrix element type tag shared between `ukl/matrix.h`, `rerail-ukl-vec`, and `rerail-ukl-lanes::matrix`.
pub const MMA_F16: u32 = 0;
pub const MMA_BF16: u32 = 1;
pub const MMA_I8: u32 = 2;
pub const MMA_B1: u32 = 3;

unsafe fn load_c_raw<T: Copy>(dst: &mut [T; 256], c: *const T, ldc: usize, lc: u32, row0: usize, col0: usize) {
    for i in 0..16 {
        let r = row0 + i;
        for j in 0..16 {
            let col = col0 + j;
            let off = if lc == 0 { r * ldc + col } else { col * ldc + r };
            dst[i * 16 + j] = unsafe { c.add(off).read() };
        }
    }
}

unsafe fn store_c_raw<T: Copy>(src: &[T; 256], c: *mut T, ldc: usize, lc: u32, row0: usize, col0: usize) {
    for i in 0..16 {
        let r = row0 + i;
        for j in 0..16 {
            let col = col0 + j;
            let off = if lc == 0 { r * ldc + col } else { col * ldc + r };
            unsafe { c.add(off).write(src[i * 16 + j]) };
        }
    }
}

unsafe fn pack_a_16<T: Copy + Default>(dst: &mut [T], a: *const T, lda: usize, la: u32, row0: usize, k0: usize, kn: usize) {
    for i in 0..16 {
        let r = row0 + i;
        for kk in 0..kn {
            let k = k0 + kk;
            let off = if la == 0 { r * lda + k } else { k * lda + r };
            dst[i * kn + kk] = unsafe { a.add(off).read() };
        }
    }
}

unsafe fn pack_b_16<T: Copy + Default>(dst: &mut [T], b: *const T, ldb: usize, lb: u32, col0: usize, k0: usize, kn: usize) {
    for kk in 0..kn {
        let k = k0 + kk;
        for j in 0..16 {
            let col = col0 + j;
            let off = if lb == 0 { k * ldb + col } else { col * ldb + k };
            dst[kk * 16 + j] = unsafe { b.add(off).read() };
        }
    }
}

/// Executes a Level-2 64×64 GEMM tile (`ukl_gemm_tile_{f16,bf16,i8,b1}`) via hardware matrix units
/// (Apple SME2 on M4/M5, Apple AMX on M1–M3, scalar fallback elsewhere), supporting all 8 row/col layouts.
///
/// # Safety
/// `desc` must point to a valid [`UklGemmDesc`] whose `c`, `a`, `b` pointers reference valid readable/writable
/// matrices of at least the dimensions specified by `(ldc, lc, lda, la, ldb, lb, k)`.
pub unsafe extern "C" fn cpu_gemm_tile(kind: u32, desc: *const UklGemmDesc) {
    let d = unsafe { *desc };
    #[cfg(ukl_sme2)]
    if sme2_available() {
        unsafe {
            match kind {
                MMA_F16 => sme2::ukl_sme2_gemm_tile_f16(d.c as usize as *mut f32, d.ldc, d.lc, d.a as usize as *const u16, d.lda, d.la, d.b as usize as *const u16, d.ldb, d.lb, d.k),
                MMA_BF16 => sme2::ukl_sme2_gemm_tile_bf16(d.c as usize as *mut f32, d.ldc, d.lc, d.a as usize as *const u16, d.lda, d.la, d.b as usize as *const u16, d.ldb, d.lb, d.k),
                MMA_I8 => sme2::ukl_sme2_gemm_tile_i8(d.c as usize as *mut i32, d.ldc, d.lc, d.a as usize as *const i8, d.lda, d.la, d.b as usize as *const i8, d.ldb, d.lb, d.k),
                MMA_B1 => sme2::ukl_sme2_gemm_tile_b1(d.c as usize as *mut i32, d.ldc, d.lc, d.a as usize as *const u64, d.lda, d.la, d.b as usize as *const u64, d.ldb, d.lb, d.k / 64),
                _ => {}
            }
        }
        return;
    }
    let (ldc, lda, ldb, k) = (d.ldc as usize, d.lda as usize, d.ldb as usize, d.k as usize);
    const KC: usize = 64;
    match kind {
        MMA_F16 | MMA_BF16 => {
            let cp = d.c as usize as *mut f32;
            let ap = d.a as usize as *const u16;
            let bp = d.b as usize as *const u16;
            let mut tiles = [[0.0f32; 256]; 4];
            let mut a_buf = [0u16; 16 * KC];
            let mut b_buf = [0u16; KC * 16];
            for bi in 0..4 {
                let row0 = bi * 16;
                for (bj, tile) in tiles.iter_mut().enumerate() {
                    unsafe { load_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
                let mut k0 = 0usize;
                while k0 < k {
                    let kn = (k - k0).min(KC);
                    unsafe { pack_a_16(&mut a_buf[..16 * kn], ap, lda, d.la, row0, k0, kn) };
                    for (bj, tile) in tiles.iter_mut().enumerate() {
                        unsafe { pack_b_16(&mut b_buf[..kn * 16], bp, ldb, d.lb, bj * 16, k0, kn) };
                        if kind == MMA_F16 {
                            mma_f16(tile, &a_buf[..16 * kn], kn, &b_buf[..kn * 16], 16, kn);
                        } else {
                            mma_bf16(tile, &a_buf[..16 * kn], kn, &b_buf[..kn * 16], 16, kn);
                        }
                    }
                    k0 += kn;
                }
                for (bj, tile) in tiles.iter().enumerate() {
                    unsafe { store_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
            }
        }
        MMA_I8 => {
            let cp = d.c as usize as *mut i32;
            let ap = d.a as usize as *const i8;
            let bp = d.b as usize as *const i8;
            let mut tiles = [[0i32; 256]; 4];
            let mut a_buf = [0i8; 16 * KC];
            let mut b_buf = [0i8; KC * 16];
            for bi in 0..4 {
                let row0 = bi * 16;
                for (bj, tile) in tiles.iter_mut().enumerate() {
                    unsafe { load_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
                let mut k0 = 0usize;
                while k0 < k {
                    let kn = (k - k0).min(KC);
                    unsafe { pack_a_16(&mut a_buf[..16 * kn], ap, lda, d.la, row0, k0, kn) };
                    for (bj, tile) in tiles.iter_mut().enumerate() {
                        unsafe { pack_b_16(&mut b_buf[..kn * 16], bp, ldb, d.lb, bj * 16, k0, kn) };
                        mma_i8(tile, &a_buf[..16 * kn], kn, &b_buf[..kn * 16], 16, kn);
                    }
                    k0 += kn;
                }
                for (bj, tile) in tiles.iter().enumerate() {
                    unsafe { store_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
            }
        }
        MMA_B1 => {
            // `k` is in bits (multiple of 64); memory strides `lda`/`ldb` are in u64 words.
            let cp = d.c as usize as *mut i32;
            let ap = d.a as usize as *const u64;
            let bp = d.b as usize as *const u64;
            let kw = k / 64;
            let mut tiles = [[0i32; 256]; 4];
            let mut a_buf = [0u64; 16 * 16];
            let mut b_buf = [0u64; 16 * 16];
            for bi in 0..4 {
                let row0 = bi * 16;
                for (bj, tile) in tiles.iter_mut().enumerate() {
                    unsafe { load_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
                let mut w0 = 0usize;
                while w0 < kw {
                    let wn = (kw - w0).min(16);
                    for i in 0..16 {
                        let r = row0 + i;
                        for ww in 0..wn {
                            let off = if d.la == 0 { r * lda + (w0 + ww) } else { (w0 + ww) * lda + r };
                            a_buf[i * wn + ww] = unsafe { ap.add(off).read() };
                        }
                    }
                    for (bj, tile) in tiles.iter_mut().enumerate() {
                        let col0 = bj * 16;
                        for j in 0..16 {
                            let col = col0 + j;
                            for ww in 0..wn {
                                let off = if d.lb == 0 { (w0 + ww) * ldb + col } else { col * ldb + (w0 + ww) };
                                b_buf[j * wn + ww] = unsafe { bp.add(off).read() };
                            }
                        }
                        mma_b1(tile, &a_buf[..16 * wn], wn, &b_buf[..16 * wn], wn, wn);
                    }
                    w0 += wn;
                }
                for (bj, tile) in tiles.iter().enumerate() {
                    unsafe { store_c_raw(tile, cp, ldc, d.lc, row0, bj * 16) };
                }
            }
        }
        _ => {}
    }
}

/// Computes `(rb, cb, row(i, lane), col(j, lane))` matching `ukl/matrix.h`'s single-group fragment layout
/// for any `w = UKL_SIMD_WIDTH` in `{1, 2, 4, 8, 16, 32}`.
#[inline(always)]
fn frag_rc(w: usize) -> (usize, usize) {
    let c_per = 256 / w;
    if w >= 16 {
        let rb = if c_per >= 128 {
            16
        } else if c_per >= 32 {
            8
        } else if c_per >= 8 {
            4
        } else if c_per >= 2 {
            2
        } else {
            1
        };
        (rb, c_per / rb)
    } else {
        (16, 16 / w)
    }
}

#[inline(always)]
fn frag_row(w: usize, rb: usize, cb: usize, i: usize, lane: usize) -> usize {
    if w >= 16 {
        lane / (16 / cb) + (16 / rb) * i
    } else {
        (lane / (16 / cb)) * rb + i
    }
}

#[inline(always)]
fn frag_col(w: usize, cb: usize, j: usize, lane: usize) -> usize {
    if w < 16 {
        w * j + lane
    } else {
        (lane % (16 / cb)) + (16 / cb) * j
    }
}

/// Executes a Level-1 16×16 subgroup MMA (`ukl_mma_{f16,bf16,i8,b1}`) directly on the hardware matrix
/// unit (Apple SME2 on M4/M5, Apple AMX on M1–M3, scalar fallback elsewhere), reading and updating the
/// `w` lanes' fragment pointers (`c_ptrs`, `a_ptrs`, `b_ptrs`) in `ukl/matrix.h`'s exact layout.
///
/// # Safety
/// `c_ptrs`, `a_ptrs`, and `b_ptrs` must each point to `w` valid per-lane fragment addresses for `kind`.
pub unsafe extern "C" fn cpu_sg_mma(kind: u32, w: u32, c_ptrs: *const u64, a_ptrs: *const u64, b_ptrs: *const u64) {
    let w = w as usize;
    let (rb, cb) = frag_rc(w);
    match kind {
        MMA_F16 | MMA_BF16 => {
            let words = 128 / w;
            let mut c_tile = [0.0f32; 256];
            let mut a_tile = [0u16; 256];
            let mut b_tile = [0u16; 256];
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *const f32;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        c_tile[r * 16 + c] = unsafe { cp.add(i * cb + j).read_unaligned() };
                    }
                }
                let ap = unsafe { *a_ptrs.add(lane) } as usize as *const u32;
                let bp = unsafe { *b_ptrs.add(lane) } as usize as *const u32;
                for j in 0..words {
                    let idx = j * w + lane;
                    let kw = idx >> 4;
                    let rc = idx & 15;
                    let aw = unsafe { ap.add(j).read_unaligned() };
                    let bw = unsafe { bp.add(j).read_unaligned() };
                    a_tile[rc * 16 + kw * 2] = aw as u16;
                    a_tile[rc * 16 + kw * 2 + 1] = (aw >> 16) as u16;
                    b_tile[(kw * 2) * 16 + rc] = bw as u16;
                    b_tile[(kw * 2 + 1) * 16 + rc] = (bw >> 16) as u16;
                }
            }
            if kind == MMA_F16 {
                mma_f16(&mut c_tile, &a_tile, 16, &b_tile, 16, 16);
            } else {
                mma_bf16(&mut c_tile, &a_tile, 16, &b_tile, 16, 16);
            }
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *mut f32;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        unsafe { cp.add(i * cb + j).write_unaligned(c_tile[r * 16 + c]) };
                    }
                }
            }
        }
        MMA_I8 => {
            let words = 64 / w;
            let mut c_tile = [0i32; 256];
            let mut a_tile = [0i8; 256];
            let mut b_tile = [0i8; 256];
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *const i32;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        c_tile[r * 16 + c] = unsafe { cp.add(i * cb + j).read_unaligned() };
                    }
                }
                let ap = unsafe { *a_ptrs.add(lane) } as usize as *const u32;
                let bp = unsafe { *b_ptrs.add(lane) } as usize as *const u32;
                for j in 0..words {
                    let idx = j * w + lane;
                    let kw = idx >> 4;
                    let rc = idx & 15;
                    let aw = unsafe { ap.add(j).read_unaligned() };
                    let bw = unsafe { bp.add(j).read_unaligned() };
                    for t in 0..4 {
                        a_tile[rc * 16 + kw * 4 + t] = ((aw >> (t * 8)) & 0xff) as i8;
                        b_tile[(kw * 4 + t) * 16 + rc] = ((bw >> (t * 8)) & 0xff) as i8;
                    }
                }
            }
            mma_i8(&mut c_tile, &a_tile, 16, &b_tile, 16, 16);
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *mut i32;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        unsafe { cp.add(i * cb + j).write_unaligned(c_tile[r * 16 + c]) };
                    }
                }
            }
        }
        MMA_B1 => {
            let mut c_tile = [0i32; 256];
            let mut a_tile = [0u64; 16];
            let mut b_tile = [0u64; 16];
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *const i32;
                let ap = unsafe { *a_ptrs.add(lane) } as usize as *const u64;
                let bp = unsafe { *b_ptrs.add(lane) } as usize as *const u64;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    a_tile[r] = unsafe { ap.add(i).read_unaligned() };
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        c_tile[r * 16 + c] = unsafe { cp.add(i * cb + j).read_unaligned() };
                    }
                }
                for j in 0..cb {
                    let c = frag_col(w, cb, j, lane);
                    b_tile[c] = unsafe { bp.add(j).read_unaligned() };
                }
            }
            mma_b1(&mut c_tile, &a_tile, 1, &b_tile, 1, 1);
            for lane in 0..w {
                let cp = unsafe { *c_ptrs.add(lane) } as usize as *mut i32;
                for i in 0..rb {
                    let r = frag_row(w, rb, cb, i, lane);
                    for j in 0..cb {
                        let c = frag_col(w, cb, j, lane);
                        unsafe { cp.add(i * cb + j).write_unaligned(c_tile[r * 16 + c]) };
                    }
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn assert_close(got: &[f32; 256], want: &[f32; 256], tol: f32, tag: &str) {
        for i in 0..256 {
            let diff = (got[i] - want[i]).abs();
            assert!(
                diff <= tol,
                "{tag} [{},{}]: got={} want={} diff={diff} > tol={tol}",
                i / 16,
                i % 16,
                got[i],
                want[i]
            );
        }
    }

    #[test]
    fn matrix_tiles_match_scalar_reference() {
        let be = backend();
        std::eprintln!("active CPU matrix backend: {be:?}");

        // Test multiple K values (including odd K and non-minimal strides lda/ldb).
        for (k, lda, ldb) in [(16usize, 16usize, 16usize), (33, 40, 24), (64, 64, 16)] {
            // 1. f32
            let a_f32: std::vec::Vec<f32> = (0..16 * lda).map(|i| (((i * 7 + 3) % 19) as f32 - 9.0) * 0.25).collect();
            let b_f32: std::vec::Vec<f32> = (0..k * ldb).map(|i| (((i * 11 + 5) % 17) as f32 - 8.0) * 0.25).collect();
            let init_f32: [f32; 256] = core::array::from_fn(|i| (i as f32) * 0.125 - 8.0);
            let mut got_f32 = init_f32;
            let mut want_f32 = init_f32;
            mma_f32(&mut got_f32, &a_f32, lda, &b_f32, ldb, k);
            scalar::mma_f32(&mut want_f32, &a_f32, lda, &b_f32, ldb, k);
            assert_close(&got_f32, &want_f32, 1e-4, &std::format!("{be:?} f32 k={k}"));

            // 2. f16 -> f32
            let a_f16: std::vec::Vec<u16> = a_f32.iter().map(|&x| f32_to_f16(x)).collect();
            let b_f16: std::vec::Vec<u16> = b_f32.iter().map(|&x| f32_to_f16(x)).collect();
            let mut got_f16 = init_f32;
            let mut want_f16 = init_f32;
            mma_f16(&mut got_f16, &a_f16, lda, &b_f16, ldb, k);
            scalar::mma_f16(&mut want_f16, &a_f16, lda, &b_f16, ldb, k);
            assert_close(&got_f16, &want_f16, 1e-3, &std::format!("{be:?} f16 k={k}"));

            // 3. bf16 -> f32
            let a_bf16: std::vec::Vec<u16> = a_f32.iter().map(|&x| f32_to_bf16(x)).collect();
            let b_bf16: std::vec::Vec<u16> = b_f32.iter().map(|&x| f32_to_bf16(x)).collect();
            let mut got_bf16 = init_f32;
            let mut want_bf16 = init_f32;
            mma_bf16(&mut got_bf16, &a_bf16, lda, &b_bf16, ldb, k);
            scalar::mma_bf16(&mut want_bf16, &a_bf16, lda, &b_bf16, ldb, k);
            assert_close(&got_bf16, &want_bf16, 1e-3, &std::format!("{be:?} bf16 k={k}"));

            // 4. i8 -> i32 (exact!)
            let a_i8: std::vec::Vec<i8> = (0..16 * lda).map(|i| (((i * 13 + 7) % 251) as i32 - 125) as i8).collect();
            let b_i8: std::vec::Vec<i8> = (0..k * ldb).map(|i| (((i * 17 + 11) % 251) as i32 - 125) as i8).collect();
            let init_i32: [i32; 256] = core::array::from_fn(|i| (i as i32) * 19 - 2000);
            let mut got_i8 = init_i32;
            let mut want_i8 = init_i32;
            mma_i8(&mut got_i8, &a_i8, lda, &b_i8, ldb, k);
            scalar::mma_i8(&mut want_i8, &a_i8, lda, &b_i8, ldb, k);
            assert_eq!(got_i8, want_i8, "{be:?} i8 k={k}");
        }

        // 5. b1 (1-bit AND-popcount -> i32, exact!)
        for (kw, lda, ldb) in [(1usize, 1usize, 1usize), (4, 6, 5), (17, 17, 17)] {
            let a_b1: std::vec::Vec<u64> = (0..16 * lda)
                .map(|i| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17) ^ 0xA5A5_5A5A_1234_5678)
                .collect();
            let b_b1: std::vec::Vec<u64> = (0..16 * ldb)
                .map(|i| (i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9).rotate_right(13) ^ 0x55AA_33CC_F00D_CAFE)
                .collect();
            let init_b1: [i32; 256] = core::array::from_fn(|i| (i as i32) * 3 - 50);
            let mut got_b1 = init_b1;
            let mut want_b1 = init_b1;
            mma_b1(&mut got_b1, &a_b1, lda, &b_b1, ldb, kw);
            scalar::mma_b1(&mut want_b1, &a_b1, lda, &b_b1, ldb, kw);
            assert_eq!(got_b1, want_b1, "{be:?} b1 kw={kw}");
        }
    }

    #[test]
    fn gemm_tile_64x64_matches_scalar() {
        let k = 24usize;
        let a_i8: std::vec::Vec<i8> = (0..GEMM_BLOCK * k).map(|i| (((i * 29 + 5) % 251) as i32 - 125) as i8).collect();
        let b_i8: std::vec::Vec<i8> = (0..k * GEMM_BLOCK).map(|i| (((i * 31 + 3) % 251) as i32 - 125) as i8).collect();
        let mut got = std::vec![7i32; GEMM_BLOCK * GEMM_BLOCK];
        let mut want = got.clone();
        gemm_tile_i8(&mut got, GEMM_BLOCK, Layout::ColMajor, &a_i8, k, &b_i8, GEMM_BLOCK, k);
        for i in 0..GEMM_BLOCK {
            for j in 0..GEMM_BLOCK {
                let mut acc = want[j * GEMM_BLOCK + i];
                for kk in 0..k {
                    acc = acc.wrapping_add(i32::from(a_i8[i * k + kk]) * i32::from(b_i8[kk * GEMM_BLOCK + j]));
                }
                want[j * GEMM_BLOCK + i] = acc;
            }
        }
        assert_eq!(got, want);

        let a_f16: std::vec::Vec<u16> = (0..GEMM_BLOCK * k).map(|i| f32_to_f16((((i * 7 + 1) % 15) as f32 - 7.0) * 0.25)).collect();
        let b_f16: std::vec::Vec<u16> = (0..k * GEMM_BLOCK).map(|i| f32_to_f16((((i * 11 + 2) % 13) as f32 - 6.0) * 0.25)).collect();
        let mut got_f = std::vec![1.5f32; GEMM_BLOCK * GEMM_BLOCK];
        let mut want_f = got_f.clone();
        gemm_tile_f16(&mut got_f, GEMM_BLOCK, Layout::RowMajor, &a_f16, k, &b_f16, GEMM_BLOCK, k);
        for i in 0..GEMM_BLOCK {
            for j in 0..GEMM_BLOCK {
                let mut acc = want_f[i * GEMM_BLOCK + j];
                for kk in 0..k {
                    acc += f16_to_f32(a_f16[i * k + kk]) * f16_to_f32(b_f16[kk * GEMM_BLOCK + j]);
                }
                want_f[i * GEMM_BLOCK + j] = acc;
            }
        }
        for i in 0..got_f.len() {
            assert!((got_f[i] - want_f[i]).abs() <= 1e-3, "gemm_tile_f16 [{i}]: got={} want={}", got_f[i], want_f[i]);
        }
    }
}
