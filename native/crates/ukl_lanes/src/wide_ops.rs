//! Wide non-GEMM vector, transpose, LUT classification, and parallel-scan operations across
//! Apple SME2 (512-bit Streaming SVE2 & ZA), Apple AMX (M1–M3), ARM64 NEON, x86-64 AVX-512/AVX2,
//! and portable scalar fallback.
//!
//! Covers roadmap items **P4** (SME2 512-bit Streaming SVE2 non-GEMM ops), **P5** (hardware
//! 16×16 `u32` & 64×64 `u8` transpose + AoS↔SoA), **P6** (hardware 16-entry and 128-entry ASCII
//! LUT classification), and **P8** (Apple AMX 512-bit vector ALU & 16×16 parallel prefix scan).
#![allow(clippy::missing_safety_doc, clippy::needless_range_loop)]

use crate::matrix::{Backend, backend};

/// Active wide-ops backend (extends [`crate::matrix::Backend`] with SIMD tiers).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WideBackend {
    Sme2,
    AppleAmx,
    Avx512,
    Avx2,
    Neon,
    Scalar,
}

/// Best wide-ops backend available at run time on this CPU.
pub fn wide_backend() -> WideBackend {
    match backend() {
        Backend::Sme2 => return WideBackend::Sme2,
        Backend::AppleAmx => return WideBackend::AppleAmx,
        Backend::Avx512 | Backend::NeonDot | Backend::Scalar => {}
    }
    #[cfg(target_arch = "x86_64")]
    {
        if crate::x86::avx512() {
            return WideBackend::Avx512;
        }
        if crate::x86::avx2() {
            return WideBackend::Avx2;
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        return WideBackend::Neon;
    }
    #[allow(unreachable_code)]
    WideBackend::Scalar
}

// ============================================================================
// Portable scalar reference implementations
// ============================================================================

pub mod scalar {
    pub fn popcnt_u32(dst: &mut [u32], src: &[u32]) {
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d = s.count_ones();
        }
    }

    pub fn popcnt_sum_u64(src: &[u64]) -> u64 {
        let mut total = 0u64;
        for &x in src {
            total += u64::from(x.count_ones());
        }
        total
    }

    pub fn prefix_sum_u32(dst: &mut [u32], src: &[u32]) {
        let mut acc = 0u32;
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            acc = acc.wrapping_add(s);
            *d = acc;
        }
    }

    pub fn count_eq_u8(src: &[u8], needle: u8) -> usize {
        let mut n = 0usize;
        for &b in src {
            n += usize::from(b == needle);
        }
        n
    }

    pub fn find_eq_masks_u8(out_masks: &mut [u64], src: &[u8], needle: u8) -> usize {
        let mut total = 0usize;
        for (w, chunk) in src.chunks(64).enumerate() {
            let mut m = 0u64;
            for (j, &b) in chunk.iter().enumerate() {
                if b == needle {
                    m |= 1u64 << j;
                }
            }
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    pub fn find_crlf_masks_u8(out_masks: &mut [u64], src: &[u8]) -> usize {
        let n = src.len();
        let mut total = 0usize;
        for (w, chunk) in src.chunks(64).enumerate() {
            let mut nl = 0u64;
            let mut cr = 0u64;
            for (j, &b) in chunk.iter().enumerate() {
                if b == b'\n' {
                    nl |= 1u64 << j;
                } else if b == b'\r' {
                    cr |= 1u64 << j;
                }
            }
            let next_off = (w + 1) * 64;
            let next_nl = (nl >> 1) | (u64::from(next_off < n && src[next_off] == b'\n') << 63);
            let m = nl | (cr & !next_nl);
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    pub fn fma_f32(dst: &mut [f32], a: &[f32], b: &[f32], c: &[f32]) {
        for i in 0..dst.len() {
            dst[i] = a[i] * b[i] + c[i];
        }
    }

    pub fn eor3_u32(dst: &mut [u32], a: &[u32], b: &[u32], c: &[u32]) {
        for i in 0..dst.len() {
            dst[i] = a[i] ^ b[i] ^ c[i];
        }
    }

    pub fn transpose_16x16_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
        for r in 0..16 {
            for c in 0..16 {
                dst[c * dst_stride + r] = src[r * src_stride + c];
            }
        }
    }

    pub fn transpose_64x64_u8(dst: &mut [u8], dst_stride: usize, src: &[u8], src_stride: usize) {
        for r in 0..64 {
            for c in 0..64 {
                dst[c * dst_stride + r] = src[r * src_stride + c];
            }
        }
    }

    pub fn aos4_to_soa4_u32(out0: &mut [u32], out1: &mut [u32], out2: &mut [u32], out3: &mut [u32], src: &[u32]) {
        let n = out0.len();
        for i in 0..n {
            out0[i] = src[i * 4];
            out1[i] = src[i * 4 + 1];
            out2[i] = src[i * 4 + 2];
            out3[i] = src[i * 4 + 3];
        }
    }

    pub fn soa4_to_aos4_u32(dst: &mut [u32], in0: &[u32], in1: &[u32], in2: &[u32], in3: &[u32]) {
        let n = in0.len();
        for i in 0..n {
            dst[i * 4] = in0[i];
            dst[i * 4 + 1] = in1[i];
            dst[i * 4 + 2] = in2[i];
            dst[i * 4 + 3] = in3[i];
        }
    }

    pub fn classify_u4(dst: &mut [u8], src: &[u8], lut16: &[u8; 16]) {
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d = lut16[(s & 0x0F) as usize];
        }
    }

    pub fn classify_ascii128(dst: &mut [u8], src: &[u8], lut128: &[u8; 128]) {
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d = if s < 128 { lut128[s as usize] } else { 0 };
        }
    }

    pub fn scan16_rows_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
        for r in 0..16 {
            let mut acc = 0u32;
            for c in 0..16 {
                acc = acc.wrapping_add(src[r * src_stride + c]);
                dst[r * dst_stride + c] = acc;
            }
        }
    }

    pub fn scan16_rows_f32(dst: &mut [f32], dst_stride: usize, src: &[f32], src_stride: usize) {
        for r in 0..16 {
            let mut acc = 0.0f32;
            for c in 0..16 {
                acc += src[r * src_stride + c];
                dst[r * dst_stride + c] = acc;
            }
        }
    }

    pub fn scan16_rows_i16_to_i32(dst: &mut [i32], dst_stride: usize, src: &[i16], src_stride: usize) {
        for r in 0..16 {
            let mut acc = 0i32;
            for c in 0..16 {
                acc = acc.wrapping_add(i32::from(src[r * src_stride + c]));
                dst[r * dst_stride + c] = acc;
            }
        }
    }
}

// ============================================================================
// ARM64 NEON implementations (baseline SIMD for M1–M5 and non-SME ARM64)
// ============================================================================

#[cfg(target_arch = "aarch64")]
pub mod neon {
    use core::arch::aarch64::*;

    /// 128-bit NEON 4×4 `u32` block transpose helper (`vtrn1q`/`vtrn2q` + `vzip1q`/`vzip2q`).
    #[inline(always)]
    unsafe fn transpose_4x4_u32(dst: *mut u32, dst_stride: usize, src: *const u32, src_stride: usize) {
        unsafe {
            let r0 = vld1q_u32(src);
            let r1 = vld1q_u32(src.add(src_stride));
            let r2 = vld1q_u32(src.add(src_stride * 2));
            let r3 = vld1q_u32(src.add(src_stride * 3));
            let t0 = vtrn1q_u32(r0, r1);
            let t1 = vtrn2q_u32(r0, r1);
            let t2 = vtrn1q_u32(r2, r3);
            let t3 = vtrn2q_u32(r2, r3);
            let c0 = vreinterpretq_u32_u64(vtrn1q_u64(vreinterpretq_u64_u32(t0), vreinterpretq_u64_u32(t2)));
            let c1 = vreinterpretq_u32_u64(vtrn1q_u64(vreinterpretq_u64_u32(t1), vreinterpretq_u64_u32(t3)));
            let c2 = vreinterpretq_u32_u64(vtrn2q_u64(vreinterpretq_u64_u32(t0), vreinterpretq_u64_u32(t2)));
            let c3 = vreinterpretq_u32_u64(vtrn2q_u64(vreinterpretq_u64_u32(t1), vreinterpretq_u64_u32(t3)));
            vst1q_u32(dst, c0);
            vst1q_u32(dst.add(dst_stride), c1);
            vst1q_u32(dst.add(dst_stride * 2), c2);
            vst1q_u32(dst.add(dst_stride * 3), c3);
        }
    }

    pub fn transpose_16x16_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
        for br in (0..16).step_by(4) {
            for bc in (0..16).step_by(4) {
                unsafe {
                    transpose_4x4_u32(
                        dst.as_mut_ptr().add(bc * dst_stride + br),
                        dst_stride,
                        src.as_ptr().add(br * src_stride + bc),
                        src_stride,
                    );
                }
            }
        }
    }

    pub fn popcnt_u32(dst: &mut [u32], src: &[u32]) {
        let n = dst.len();
        let mut i = 0usize;
        unsafe {
            while i + 4 <= n {
                let v = vld1q_u32(src.as_ptr().add(i));
                let c = vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(v))));
                vst1q_u32(dst.as_mut_ptr().add(i), c);
                i += 4;
            }
        }
        while i < n {
            dst[i] = src[i].count_ones();
            i += 1;
        }
    }

    pub fn popcnt_sum_u64(src: &[u64]) -> u64 {
        let n = src.len();
        let mut i = 0usize;
        let mut total = 0u64;
        unsafe {
            let mut acc = vdupq_n_u64(0);
            while i + 2 <= n {
                let v = vld1q_u64(src.as_ptr().add(i));
                let c8 = vcntq_u8(vreinterpretq_u8_u64(v));
                let c16 = vpaddlq_u8(c8);
                let c32 = vpaddlq_u16(c16);
                let c64 = vpaddlq_u32(c32);
                acc = vaddq_u64(acc, c64);
                i += 2;
            }
            total += vaddvq_u64(acc);
        }
        while i < n {
            total += u64::from(src[i].count_ones());
            i += 1;
        }
        total
    }

    #[inline(always)]
    unsafe fn pack64(m0: uint8x16_t, m1: uint8x16_t, m2: uint8x16_t, m3: uint8x16_t, place: uint8x16_t) -> u64 {
        unsafe {
            let ab = vpaddq_u8(vandq_u8(m0, place), vandq_u8(m1, place));
            let cd = vpaddq_u8(vandq_u8(m2, place), vandq_u8(m3, place));
            let s = vpaddq_u8(ab, cd);
            let s = vpaddq_u8(s, s);
            vgetq_lane_u64::<0>(vreinterpretq_u64_u8(s))
        }
    }

    pub fn find_eq_masks_u8(out_masks: &mut [u64], src: &[u8], needle: u8) -> usize {
        const PLACE: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let n = src.len();
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        unsafe {
            let place = vld1q_u8(PLACE.as_ptr());
            let vn = vdupq_n_u8(needle);
            while i + 64 <= n {
                let p = src.as_ptr().add(i);
                let m = pack64(
                    vceqq_u8(vld1q_u8(p), vn),
                    vceqq_u8(vld1q_u8(p.add(16)), vn),
                    vceqq_u8(vld1q_u8(p.add(32)), vn),
                    vceqq_u8(vld1q_u8(p.add(48)), vn),
                    place,
                );
                out_masks[w] = m;
                total += m.count_ones() as usize;
                i += 64;
                w += 1;
            }
        }
        if i < n {
            let mut m = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == needle {
                    m |= 1u64 << j;
                }
            }
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    pub fn find_crlf_masks_u8(out_masks: &mut [u64], src: &[u8]) -> usize {
        const PLACE: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let n = src.len();
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        unsafe {
            let place = vld1q_u8(PLACE.as_ptr());
            let vlf = vdupq_n_u8(b'\n');
            let vcr = vdupq_n_u8(b'\r');
            while i + 64 <= n {
                let p = src.as_ptr().add(i);
                let (v0, v1, v2, v3) = (vld1q_u8(p), vld1q_u8(p.add(16)), vld1q_u8(p.add(32)), vld1q_u8(p.add(48)));
                let nl = pack64(vceqq_u8(v0, vlf), vceqq_u8(v1, vlf), vceqq_u8(v2, vlf), vceqq_u8(v3, vlf), place);
                let cr = pack64(vceqq_u8(v0, vcr), vceqq_u8(v1, vcr), vceqq_u8(v2, vcr), vceqq_u8(v3, vcr), place);
                let next_nl = (nl >> 1) | (u64::from(i + 64 < n && src[i + 64] == b'\n') << 63);
                let m = nl | (cr & !next_nl);
                out_masks[w] = m;
                total += m.count_ones() as usize;
                i += 64;
                w += 1;
            }
        }
        if i < n {
            let mut nl = 0u64;
            let mut cr = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == b'\n' {
                    nl |= 1u64 << j;
                } else if b == b'\r' {
                    cr |= 1u64 << j;
                }
            }
            let m = nl | (cr & !(nl >> 1));
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    pub fn count_eq_u8(src: &[u8], needle: u8) -> usize {
        let n = src.len();
        let mut i = 0usize;
        let mut total = 0usize;
        unsafe {
            let vneedle = vdupq_n_u8(needle);
            while i + 16 <= n {
                let mut block = vdupq_n_u8(0);
                let limit = (n - i).min(255 * 16);
                let chunks = limit / 16;
                for _ in 0..chunks {
                    let v = vld1q_u8(src.as_ptr().add(i));
                    let eq = vceqq_u8(v, vneedle);
                    block = vsubq_u8(block, eq); // subtracting 0xFF adds 1
                    i += 16;
                }
                total += usize::from(vaddlvq_u8(block));
            }
        }
        while i < n {
            total += usize::from(src[i] == needle);
            i += 1;
        }
        total
    }

    pub fn fma_f32(dst: &mut [f32], a: &[f32], b: &[f32], c: &[f32]) {
        let n = dst.len();
        let mut i = 0usize;
        unsafe {
            while i + 4 <= n {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vb = vld1q_f32(b.as_ptr().add(i));
                let vc = vld1q_f32(c.as_ptr().add(i));
                vst1q_f32(dst.as_mut_ptr().add(i), vfmaq_f32(vc, va, vb));
                i += 4;
            }
        }
        while i < n {
            dst[i] = a[i] * b[i] + c[i];
            i += 1;
        }
    }

    /// 16-byte/op NEON `vqtbl1q_u8` 4-bit LUT classification.
    pub fn classify_u4(dst: &mut [u8], src: &[u8], lut16: &[u8; 16]) {
        let n = dst.len();
        let mut i = 0usize;
        unsafe {
            let tbl = vld1q_u8(lut16.as_ptr());
            let mask = vdupq_n_u8(0x0F);
            while i + 16 <= n {
                let v = vandq_u8(vld1q_u8(src.as_ptr().add(i)), mask);
                vst1q_u8(dst.as_mut_ptr().add(i), vqtbl1q_u8(tbl, v));
                i += 16;
            }
        }
        while i < n {
            dst[i] = lut16[(src[i] & 0x0F) as usize];
            i += 1;
        }
    }

    /// 16-byte/op NEON 128-entry ASCII LUT classification via 2× `vqtbl4q_u8` + `vorrq_u8`.
    pub fn classify_ascii128(dst: &mut [u8], src: &[u8], lut128: &[u8; 128]) {
        let n = dst.len();
        let mut i = 0usize;
        unsafe {
            let t_lo = uint8x16x4_t(
                vld1q_u8(lut128.as_ptr()),
                vld1q_u8(lut128.as_ptr().add(16)),
                vld1q_u8(lut128.as_ptr().add(32)),
                vld1q_u8(lut128.as_ptr().add(48)),
            );
            let t_hi = uint8x16x4_t(
                vld1q_u8(lut128.as_ptr().add(64)),
                vld1q_u8(lut128.as_ptr().add(80)),
                vld1q_u8(lut128.as_ptr().add(96)),
                vld1q_u8(lut128.as_ptr().add(112)),
            );
            let v64 = vdupq_n_u8(64);
            while i + 16 <= n {
                let idx = vld1q_u8(src.as_ptr().add(i));
                let lo = vqtbl4q_u8(t_lo, idx);
                // For idx in 64..128, idx - 64 is in 0..64; for idx < 64, wrapping sub gives >= 192 -> 0;
                // for idx >= 128, idx - 64 >= 64 -> 0!
                let hi = vqtbl4q_u8(t_hi, vsubq_u8(idx, v64));
                vst1q_u8(dst.as_mut_ptr().add(i), vorrq_u8(lo, hi));
                i += 16;
            }
        }
        while i < n {
            let s = src[i];
            dst[i] = if s < 128 { lut128[s as usize] } else { 0 };
            i += 1;
        }
    }

    pub fn aos4_to_soa4_u32(out0: &mut [u32], out1: &mut [u32], out2: &mut [u32], out3: &mut [u32], src: &[u32]) {
        let n = out0.len();
        let mut i = 0usize;
        unsafe {
            while i + 4 <= n {
                let t = vld4q_u32(src.as_ptr().add(i * 4));
                vst1q_u32(out0.as_mut_ptr().add(i), t.0);
                vst1q_u32(out1.as_mut_ptr().add(i), t.1);
                vst1q_u32(out2.as_mut_ptr().add(i), t.2);
                vst1q_u32(out3.as_mut_ptr().add(i), t.3);
                i += 4;
            }
        }
        while i < n {
            out0[i] = src[i * 4];
            out1[i] = src[i * 4 + 1];
            out2[i] = src[i * 4 + 2];
            out3[i] = src[i * 4 + 3];
            i += 1;
        }
    }

    pub fn soa4_to_aos4_u32(dst: &mut [u32], in0: &[u32], in1: &[u32], in2: &[u32], in3: &[u32]) {
        let n = in0.len();
        let mut i = 0usize;
        unsafe {
            while i + 4 <= n {
                let t = uint32x4x4_t(
                    vld1q_u32(in0.as_ptr().add(i)),
                    vld1q_u32(in1.as_ptr().add(i)),
                    vld1q_u32(in2.as_ptr().add(i)),
                    vld1q_u32(in3.as_ptr().add(i)),
                );
                vst4q_u32(dst.as_mut_ptr().add(i * 4), t);
                i += 4;
            }
        }
        while i < n {
            dst[i * 4] = in0[i];
            dst[i * 4 + 1] = in1[i];
            dst[i * 4 + 2] = in2[i];
            dst[i * 4 + 3] = in3[i];
            i += 1;
        }
    }
}

// ============================================================================
// x86-64 AVX2 & AVX-512 implementations (P6 LUTs, P4 popcnt/eq/fma)
// ============================================================================

#[cfg(target_arch = "x86_64")]
pub mod x86_wide {
    extern crate std;
    use core::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    pub unsafe fn classify_u4_avx2(dst: &mut [u8], src: &[u8], lut16: &[u8; 16]) {
        let n = dst.len();
        let mut i = 0usize;
        let tbl128 = unsafe { _mm_loadu_si128(lut16.as_ptr().cast()) };
        let tbl = _mm256_broadcastsi128_si256(tbl128);
        let mask = _mm256_set1_epi8(0x0F);
        while i + 32 <= n {
            let v = _mm256_and_si256(unsafe { _mm256_loadu_si256(src.as_ptr().add(i).cast()) }, mask);
            let r = _mm256_shuffle_epi8(tbl, v);
            unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(i).cast(), r) };
            i += 32;
        }
        while i < n {
            dst[i] = lut16[(src[i] & 0x0F) as usize];
            i += 1;
        }
    }

    #[target_feature(enable = "avx512f,avx512bw")]
    pub unsafe fn classify_u4_avx512(dst: &mut [u8], src: &[u8], lut16: &[u8; 16]) {
        let n = dst.len();
        let mut i = 0usize;
        let tbl128 = unsafe { _mm_loadu_si128(lut16.as_ptr().cast()) };
        let tbl = _mm512_broadcast_i32x4(tbl128);
        let mask = _mm512_set1_epi8(0x0F);
        while i + 64 <= n {
            let v = _mm512_and_si512(unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) }, mask);
            let r = _mm512_shuffle_epi8(tbl, v);
            unsafe { _mm512_storeu_si512(dst.as_mut_ptr().add(i).cast(), r) };
            i += 64;
        }
        while i < n {
            dst[i] = lut16[(src[i] & 0x0F) as usize];
            i += 1;
        }
    }

    /// Full 128-entry ASCII LUT classification in ONE AVX-512 VBMI instruction (`vpermi2b`) per 64 B.
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    pub unsafe fn classify_ascii128_avx512vbmi(dst: &mut [u8], src: &[u8], lut128: &[u8; 128]) {
        let n = dst.len();
        let mut i = 0usize;
        let t0 = unsafe { _mm512_loadu_si512(lut128.as_ptr().cast()) };
        let t1 = unsafe { _mm512_loadu_si512(lut128.as_ptr().add(64).cast()) };
        let hi_bit = _mm512_set1_epi8(-128i8);
        while i + 64 <= n {
            let idx = unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) };
            // Mask off entries with bit 7 set (`idx >= 128` -> 0).
            let k = _mm512_testn_epi8_mask(idx, hi_bit);
            let r = _mm512_maskz_permutex2var_epi8(k, t0, idx, t1);
            unsafe { _mm512_storeu_si512(dst.as_mut_ptr().add(i).cast(), r) };
            i += 64;
        }
        while i < n {
            let s = src[i];
            dst[i] = if s < 128 { lut128[s as usize] } else { 0 };
            i += 1;
        }
    }

    #[target_feature(enable = "avx512f,avx512vpopcntdq")]
    pub unsafe fn popcnt_u32_avx512(dst: &mut [u32], src: &[u32]) {
        let n = dst.len();
        let mut i = 0usize;
        while i + 16 <= n {
            let v = unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) };
            let c = _mm512_popcnt_epi32(v);
            unsafe { _mm512_storeu_si512(dst.as_mut_ptr().add(i).cast(), c) };
            i += 16;
        }
        while i < n {
            dst[i] = src[i].count_ones();
            i += 1;
        }
    }

    #[target_feature(enable = "avx512f,avx512bw")]
    pub unsafe fn count_eq_u8_avx512(src: &[u8], needle: u8) -> usize {
        let n = src.len();
        let mut i = 0usize;
        let mut total = 0usize;
        let vneedle = _mm512_set1_epi8(needle as i8);
        while i + 64 <= n {
            let v = unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) };
            let m = _mm512_cmpeq_epi8_mask(v, vneedle);
            total += m.count_ones() as usize;
            i += 64;
        }
        while i < n {
            total += usize::from(src[i] == needle);
            i += 1;
        }
        total
    }

    #[target_feature(enable = "avx512f,avx512bw")]
    pub unsafe fn find_eq_masks_u8_avx512(out_masks: &mut [u64], src: &[u8], needle: u8) -> usize {
        let n = src.len();
        let vneedle = _mm512_set1_epi8(needle as i8);
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        while i + 64 <= n {
            let v = unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) };
            let m = _mm512_cmpeq_epi8_mask(v, vneedle);
            out_masks[w] = m;
            total += m.count_ones() as usize;
            i += 64;
            w += 1;
        }
        if i < n {
            let mut m = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == needle {
                    m |= 1u64 << j;
                }
            }
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    #[target_feature(enable = "avx512f,avx512bw")]
    pub unsafe fn find_crlf_masks_u8_avx512(out_masks: &mut [u64], src: &[u8]) -> usize {
        let n = src.len();
        let vlf = _mm512_set1_epi8(b'\n' as i8);
        let vcr = _mm512_set1_epi8(b'\r' as i8);
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        while i + 64 <= n {
            let v = unsafe { _mm512_loadu_si512(src.as_ptr().add(i).cast()) };
            let nl = _mm512_cmpeq_epi8_mask(v, vlf);
            let cr = _mm512_cmpeq_epi8_mask(v, vcr);
            let next_nl = (nl >> 1) | (u64::from(i + 64 < n && src[i + 64] == b'\n') << 63);
            let m = nl | (cr & !next_nl);
            out_masks[w] = m;
            total += m.count_ones() as usize;
            i += 64;
            w += 1;
        }
        if i < n {
            let mut nl = 0u64;
            let mut cr = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == b'\n' {
                    nl |= 1u64 << j;
                } else if b == b'\r' {
                    cr |= 1u64 << j;
                }
            }
            let m = nl | (cr & !(nl >> 1));
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn find_eq_masks_u8_avx2(out_masks: &mut [u64], src: &[u8], needle: u8) -> usize {
        let n = src.len();
        let vneedle = _mm256_set1_epi8(needle as i8);
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        while i + 64 <= n {
            let v0 = unsafe { _mm256_loadu_si256(src.as_ptr().add(i).cast()) };
            let v1 = unsafe { _mm256_loadu_si256(src.as_ptr().add(i + 32).cast()) };
            let m0 = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v0, vneedle)) as u32 as u64;
            let m1 = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v1, vneedle)) as u32 as u64;
            let m = m0 | (m1 << 32);
            out_masks[w] = m;
            total += m.count_ones() as usize;
            i += 64;
            w += 1;
        }
        if i < n {
            let mut m = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == needle {
                    m |= 1u64 << j;
                }
            }
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn find_crlf_masks_u8_avx2(out_masks: &mut [u64], src: &[u8]) -> usize {
        let n = src.len();
        let vlf = _mm256_set1_epi8(b'\n' as i8);
        let vcr = _mm256_set1_epi8(b'\r' as i8);
        let mut total = 0usize;
        let mut w = 0usize;
        let mut i = 0usize;
        while i + 64 <= n {
            let v0 = unsafe { _mm256_loadu_si256(src.as_ptr().add(i).cast()) };
            let v1 = unsafe { _mm256_loadu_si256(src.as_ptr().add(i + 32).cast()) };
            let nl = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(v0, vlf)) as u32 as u64)
                | ((_mm256_movemask_epi8(_mm256_cmpeq_epi8(v1, vlf)) as u32 as u64) << 32);
            let cr = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(v0, vcr)) as u32 as u64)
                | ((_mm256_movemask_epi8(_mm256_cmpeq_epi8(v1, vcr)) as u32 as u64) << 32);
            let next_nl = (nl >> 1) | (u64::from(i + 64 < n && src[i + 64] == b'\n') << 63);
            let m = nl | (cr & !next_nl);
            out_masks[w] = m;
            total += m.count_ones() as usize;
            i += 64;
            w += 1;
        }
        if i < n {
            let mut nl = 0u64;
            let mut cr = 0u64;
            for (j, &b) in src[i..].iter().enumerate() {
                if b == b'\n' {
                    nl |= 1u64 << j;
                } else if b == b'\r' {
                    cr |= 1u64 << j;
                }
            }
            let m = nl | (cr & !(nl >> 1));
            out_masks[w] = m;
            total += m.count_ones() as usize;
        }
        total
    }

    #[target_feature(enable = "avx512f")]
    pub unsafe fn fma_f32_avx512(dst: &mut [f32], a: &[f32], b: &[f32], c: &[f32]) {
        let n = dst.len();
        let mut i = 0usize;
        while i + 16 <= n {
            let va = unsafe { _mm512_loadu_ps(a.as_ptr().add(i)) };
            let vb = unsafe { _mm512_loadu_ps(b.as_ptr().add(i)) };
            let vc = unsafe { _mm512_loadu_ps(c.as_ptr().add(i)) };
            unsafe { _mm512_storeu_ps(dst.as_mut_ptr().add(i), _mm512_fmadd_ps(va, vb, vc)) };
            i += 16;
        }
        while i < n {
            dst[i] = a[i] * b[i] + c[i];
            i += 1;
        }
    }

    pub fn has_avx512vbmi() -> bool {
        crate::x86::avx512() && std::is_x86_feature_detected!("avx512vbmi")
    }

    pub fn has_avx512vpopcntdq() -> bool {
        crate::x86::avx512() && std::is_x86_feature_detected!("avx512vpopcntdq")
    }
}

// ============================================================================
// Runtime-dispatched public API
// ============================================================================

/// Per-element 32-bit popcount (`dst[i] = src[i].count_ones()`).
pub fn popcnt_u32(dst: &mut [u32], src: &[u32]) {
    assert_eq!(dst.len(), src.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_popcnt_u32(dst.as_mut_ptr(), src.as_ptr(), dst.len()) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    if x86_wide::has_avx512vpopcntdq() {
        unsafe { x86_wide::popcnt_u32_avx512(dst, src) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::popcnt_u32(dst, src);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::popcnt_u32(dst, src);
}

/// Total set-bit count across a `u64` slice.
pub fn popcnt_sum_u64(src: &[u64]) -> u64 {
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        return unsafe { crate::matrix::sme2::ukl_sme2_popcnt_sum_u64(src.as_ptr(), src.len()) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::popcnt_sum_u64(src)
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::popcnt_sum_u64(src)
}

/// Wrapping inclusive prefix sum over a `u32` slice (`dst[i] = sum_{k=0..=i} src[k]`).
pub fn prefix_sum_u32(dst: &mut [u32], src: &[u32]) {
    assert_eq!(dst.len(), src.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_prefix_sum_u32(dst.as_mut_ptr(), src.as_ptr(), dst.len()) };
        return;
    }
    scalar::prefix_sum_u32(dst, src);
}

/// Count occurrences of byte `needle` in `src`.
pub fn count_eq_u8(src: &[u8], needle: u8) -> usize {
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        return unsafe { crate::matrix::sme2::ukl_sme2_count_eq_u8(src.as_ptr(), src.len(), needle) };
    }
    #[cfg(target_arch = "x86_64")]
    if crate::x86::avx512() {
        return unsafe { x86_wide::count_eq_u8_avx512(src, needle) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::count_eq_u8(src, needle)
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::count_eq_u8(src, needle)
}

/// Bulk 64-byte equality bitmask scanner (`A3`): writes one `u64` bitmask per 64 bytes of `src`
/// (tail bits past `src.len()` are 0) and returns the total count of matching bytes.
/// Dispatches to 512-bit Apple SME2 (`svcmpeq_n_u8` + `svaddp`), AVX-512BW (`_mm512_cmpeq_epi8_mask`),
/// AVX2 (`_mm256_movemask_epi8`), or scalar fallback.
pub fn find_eq_masks_u8(out_masks: &mut [u64], src: &[u8], needle: u8) -> usize {
    assert!(out_masks.len() >= src.len().div_ceil(64));
    if src.is_empty() {
        return 0;
    }
    #[cfg(ukl_sme2)]
    if src.len() >= 1024 && crate::matrix::sme2_available() {
        return unsafe { crate::matrix::sme2::ukl_sme2_find_eq_masks_u8(out_masks.as_mut_ptr(), src.as_ptr(), src.len(), needle) };
    }
    #[cfg(target_arch = "x86_64")]
    {
        if crate::x86::avx512() {
            return unsafe { x86_wide::find_eq_masks_u8_avx512(out_masks, src, needle) };
        }
        if crate::x86::avx2() {
            return unsafe { x86_wide::find_eq_masks_u8_avx2(out_masks, src, needle) };
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::find_eq_masks_u8(out_masks, src, needle)
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::find_eq_masks_u8(out_masks, src, needle)
}

/// Bulk 64-byte LF/CRLF line-terminator bitmask scanner (`A3`): single-pass `\n` + `\r` (excluding `\r`
/// immediately followed by `\n`) into one `u64` bitmask per 64 bytes of `src`, returning total line-end count.
pub fn find_crlf_masks_u8(out_masks: &mut [u64], src: &[u8]) -> usize {
    assert!(out_masks.len() >= src.len().div_ceil(64));
    if src.is_empty() {
        return 0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if crate::x86::avx512() {
            return unsafe { x86_wide::find_crlf_masks_u8_avx512(out_masks, src) };
        }
        if crate::x86::avx2() {
            return unsafe { x86_wide::find_crlf_masks_u8_avx2(out_masks, src) };
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::find_crlf_masks_u8(out_masks, src)
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::find_crlf_masks_u8(out_masks, src)
}

/// Elementwise fused multiply-add: `dst[i] = a[i] * b[i] + c[i]`.
pub fn fma_f32(dst: &mut [f32], a: &[f32], b: &[f32], c: &[f32]) {
    assert_eq!(dst.len(), a.len());
    assert_eq!(dst.len(), b.len());
    assert_eq!(dst.len(), c.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_fma_f32(dst.as_mut_ptr(), a.as_ptr(), b.as_ptr(), c.as_ptr(), dst.len()) };
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::vec_fma_f32(dst, a, b, c) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    if crate::x86::avx512() {
        unsafe { x86_wide::fma_f32_avx512(dst, a, b, c) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::fma_f32(dst, a, b, c);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::fma_f32(dst, a, b, c);
}

/// Elementwise 3-way XOR: `dst[i] = a[i] ^ b[i] ^ c[i]` (uses 512-bit `sveor3_u32` on SME2).
pub fn eor3_u32(dst: &mut [u32], a: &[u32], b: &[u32], c: &[u32]) {
    assert_eq!(dst.len(), a.len());
    assert_eq!(dst.len(), b.len());
    assert_eq!(dst.len(), c.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_eor3_u32(dst.as_mut_ptr(), a.as_ptr(), b.as_ptr(), c.as_ptr(), dst.len()) };
        return;
    }
    scalar::eor3_u32(dst, a, b, c);
}

/// Hardware 16×16 `u32` matrix transpose (SME2 ZA → Apple AMX `EXTRX` → NEON 4×4 → Scalar).
pub fn transpose_16x16_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
    assert!(src.len() >= 15 * src_stride + 16 && dst.len() >= 15 * dst_stride + 16);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_transpose_16x16_u32(
                dst.as_mut_ptr(),
                dst_stride as u32,
                src.as_ptr(),
                src_stride as u32,
            );
        }
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::transpose_16x16_u32(dst, dst_stride, src, src_stride) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::transpose_16x16_u32(dst, dst_stride, src, src_stride);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::transpose_16x16_u32(dst, dst_stride, src, src_stride);
}

/// Batched hardware 16×16 `u32` matrix transpose over `num_tiles` contiguous 256-word tiles
/// (amortizes `smstart`/`smstop` on SME2 and `amx_set`/`amx_clr` on Apple AMX across the batch).
pub fn transpose_16x16_u32_batch(dst: &mut [u32], src: &[u32], num_tiles: usize) {
    assert!(dst.len() >= num_tiles * 256 && src.len() >= num_tiles * 256);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_transpose_16x16_u32_batch(dst.as_mut_ptr(), src.as_ptr(), num_tiles) };
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::transpose_16x16_u32_batch(dst, src, num_tiles) };
        return;
    }
    for t in 0..num_tiles {
        transpose_16x16_u32(&mut dst[t * 256..(t + 1) * 256], 16, &src[t * 256..(t + 1) * 256], 16);
    }
}

/// Hardware 64×64 `u8` matrix transpose (SME2 ZA → Scalar).
pub fn transpose_64x64_u8(dst: &mut [u8], dst_stride: usize, src: &[u8], src_stride: usize) {
    assert!(src.len() >= 63 * src_stride + 64 && dst.len() >= 63 * dst_stride + 64);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_transpose_64x64_u8(
                dst.as_mut_ptr(),
                dst_stride as u32,
                src.as_ptr(),
                src_stride as u32,
            );
        }
        return;
    }
    scalar::transpose_64x64_u8(dst, dst_stride, src, src_stride);
}

/// Batched hardware 64×64 `u8` matrix transpose over `num_tiles` contiguous 4 KB tiles.
pub fn transpose_64x64_u8_batch(dst: &mut [u8], src: &[u8], num_tiles: usize) {
    assert!(dst.len() >= num_tiles * 4096 && src.len() >= num_tiles * 4096);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_transpose_64x64_u8_batch(dst.as_mut_ptr(), src.as_ptr(), num_tiles) };
        return;
    }
    for t in 0..num_tiles {
        scalar::transpose_64x64_u8(&mut dst[t * 4096..(t + 1) * 4096], 64, &src[t * 4096..(t + 1) * 4096], 64);
    }
}

/// 4-field AoS → SoA unpack of `n` `[u32; 4]` records (SME2 512-bit `svld4_u32` → NEON `vld4q_u32` → Scalar).
pub fn aos4_to_soa4_u32(out0: &mut [u32], out1: &mut [u32], out2: &mut [u32], out3: &mut [u32], src: &[u32]) {
    let n = out0.len();
    assert!(out1.len() == n && out2.len() == n && out3.len() == n && src.len() >= n * 4);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_aos4_to_soa4_u32(
                out0.as_mut_ptr(),
                out1.as_mut_ptr(),
                out2.as_mut_ptr(),
                out3.as_mut_ptr(),
                src.as_ptr(),
                n,
            );
        }
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::aos4_to_soa4_u32(out0, out1, out2, out3, src);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::aos4_to_soa4_u32(out0, out1, out2, out3, src);
}

/// 4-field SoA → AoS pack of `n` `[u32; 4]` records (SME2 512-bit `svst4_u32` → NEON `vst4q_u32` → Scalar).
pub fn soa4_to_aos4_u32(dst: &mut [u32], in0: &[u32], in1: &[u32], in2: &[u32], in3: &[u32]) {
    let n = in0.len();
    assert!(in1.len() == n && in2.len() == n && in3.len() == n && dst.len() >= n * 4);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_soa4_to_aos4_u32(
                dst.as_mut_ptr(),
                in0.as_ptr(),
                in1.as_ptr(),
                in2.as_ptr(),
                in3.as_ptr(),
                n,
            );
        }
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::soa4_to_aos4_u32(dst, in0, in1, in2, in3);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::soa4_to_aos4_u32(dst, in0, in1, in2, in3);
}

/// 4-bit LUT classification (`dst[i] = lut16[src[i] & 0x0F]`):
/// SME2 `svtbl_u8` (64 B/op) → AVX-512 `vpshufb` (64 B/op) → AVX2 (32 B/op) → NEON `vqtbl1q_u8` (16 B/op) → Scalar.
pub fn classify_u4(dst: &mut [u8], src: &[u8], lut16: &[u8; 16]) {
    assert_eq!(dst.len(), src.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_classify_u4(dst.as_mut_ptr(), src.as_ptr(), dst.len(), lut16.as_ptr()) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if crate::x86::avx512() {
            unsafe { x86_wide::classify_u4_avx512(dst, src, lut16) };
            return;
        }
        if crate::x86::avx2() {
            unsafe { x86_wide::classify_u4_avx2(dst, src, lut16) };
            return;
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::classify_u4(dst, src, lut16);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::classify_u4(dst, src, lut16);
}

/// Full 128-entry ASCII LUT classification (`dst[i] = src[i] < 128 ? lut128[src[i]] : 0`):
/// SME2 `svtbl2_u8` (64 B/op in 1 op) → AVX-512VBMI `vpermi2b` (64 B/op in 1 op) → NEON 2× `vqtbl4q_u8` (16 B/op) → Scalar.
pub fn classify_ascii128(dst: &mut [u8], src: &[u8], lut128: &[u8; 128]) {
    assert_eq!(dst.len(), src.len());
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_classify_ascii128(dst.as_mut_ptr(), src.as_ptr(), dst.len(), lut128.as_ptr()) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    if x86_wide::has_avx512vbmi() {
        unsafe { x86_wide::classify_ascii128_avx512vbmi(dst, src, lut128) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon::classify_ascii128(dst, src, lut128);
    }
    #[cfg(not(target_arch = "aarch64"))]
    scalar::classify_ascii128(dst, src, lut128);
}

/// 16 parallel 16-element exact `u32` inclusive prefix scans (SME2 ZA vertical scan → Scalar).
pub fn scan16_rows_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
    assert!(src.len() >= 15 * src_stride + 16 && dst.len() >= 15 * dst_stride + 16);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_scan16_rows_u32(
                dst.as_mut_ptr(),
                dst_stride as u32,
                src.as_ptr(),
                src_stride as u32,
            );
        }
        return;
    }
    scalar::scan16_rows_u32(dst, dst_stride, src, src_stride);
}

/// Batched 16×16 parallel exact `u32` inclusive prefix scans across `num_tiles` contiguous tiles.
pub fn scan16_rows_u32_batch(dst: &mut [u32], src: &[u32], num_tiles: usize) {
    assert!(dst.len() >= num_tiles * 256 && src.len() >= num_tiles * 256);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_scan16_rows_u32_batch(dst.as_mut_ptr(), src.as_ptr(), num_tiles) };
        return;
    }
    for t in 0..num_tiles {
        scalar::scan16_rows_u32(&mut dst[t * 256..(t + 1) * 256], 16, &src[t * 256..(t + 1) * 256], 16);
    }
}

/// 16 parallel 16-element `f32` inclusive prefix scans (SME2 ZA → Apple AMX `FMA32` matmul → Scalar).
pub fn scan16_rows_f32(dst: &mut [f32], dst_stride: usize, src: &[f32], src_stride: usize) {
    assert!(src.len() >= 15 * src_stride + 16 && dst.len() >= 15 * dst_stride + 16);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_scan16_rows_f32(
                dst.as_mut_ptr(),
                dst_stride as u32,
                src.as_ptr(),
                src_stride as u32,
            );
        }
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::scan16_rows_f32(dst, dst_stride, src, src_stride) };
        return;
    }
    scalar::scan16_rows_f32(dst, dst_stride, src, src_stride);
}

/// Batched 16×16 parallel `f32` inclusive prefix scans across `num_tiles` contiguous tiles.
pub fn scan16_rows_f32_batch(dst: &mut [f32], src: &[f32], num_tiles: usize) {
    assert!(dst.len() >= num_tiles * 256 && src.len() >= num_tiles * 256);
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_scan16_rows_f32_batch(dst.as_mut_ptr(), src.as_ptr(), num_tiles) };
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::scan16_rows_f32_batch(dst, src, num_tiles) };
        return;
    }
    for t in 0..num_tiles {
        scalar::scan16_rows_f32(&mut dst[t * 256..(t + 1) * 256], 16, &src[t * 256..(t + 1) * 256], 16);
    }
}

/// 16 parallel 16-element exact `i16 -> i32` inclusive prefix scans (Apple AMX `MAC16` matmul → Scalar).
pub fn scan16_rows_i16_to_i32(dst: &mut [i32], dst_stride: usize, src: &[i16], src_stride: usize) {
    assert!(src.len() >= 15 * src_stride + 16 && dst.len() >= 15 * dst_stride + 16);
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if crate::matrix::amx::available() {
        unsafe { crate::matrix::amx::scan16_rows_i16_to_i32(dst, dst_stride, src, src_stride) };
        return;
    }
    scalar::scan16_rows_i16_to_i32(dst, dst_stride, src, src_stride);
}

/// 256-entry ByteSet bitmask scan for format-16 `code_groups`: bit `j` of `out_masks[g]` is 1 iff
/// `mem256[codes[64*g + j]] != 0` (where each entry of `mem256` is `0` or `1`).
/// Dispatches to 512-bit Apple SME2 (`svtbl2_u8` + `svdot_u32` + `svuzp1`), x86-64 AVX-512VBMI
/// (`_mm512_permutex2var_epi8` + `_mm512_test_epi8_mask`), or returns `false` so caller uses its
/// `Simd8x64` nibble path.
#[inline]
pub fn try_match_byteset256_masks_u8(out_masks: &mut [u64], codes: &[u8], mem256: &[u8; 256], has_hi: bool) -> bool {
    let words = codes.len().div_ceil(64);
    assert!(out_masks.len() >= words);
    #[cfg(ukl_sme2)]
    if codes.len() >= 2048 && crate::matrix::sme2_available() {
        unsafe {
            crate::matrix::sme2::ukl_sme2_match_byteset256_masks_u8(
                out_masks.as_mut_ptr(),
                codes.as_ptr(),
                codes.len(),
                mem256.as_ptr(),
                u32::from(has_hi),
            );
        }
        return true;
    }
    #[cfg(target_arch = "x86_64")]
    if codes.len() >= 64 && x86_wide::has_avx512vbmi() {
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        unsafe fn avx512_vbmi_match(out_masks: &mut [u64], codes: &[u8], mem256: &[u8; 256], has_hi: bool) {
            use core::arch::x86_64::*;
            unsafe {
                let t0 = _mm512_loadu_si512(mem256.as_ptr().cast());
                let t1 = _mm512_loadu_si512(mem256.as_ptr().add(64).cast());
                let t2 = _mm512_loadu_si512(mem256.as_ptr().add(128).cast());
                let t3 = _mm512_loadu_si512(mem256.as_ptr().add(192).cast());
                let msb = _mm512_set1_epi8(-128i8);
                let mut i = 0usize;
                let mut w = 0usize;
                while i + 64 <= codes.len() {
                    let v = _mm512_loadu_si512(codes.as_ptr().add(i).cast());
                    let hi_mask = _mm512_movepi8_mask(v);
                    let lo_hit = _mm512_maskz_permutex2var_epi8(!hi_mask, t0, v, t1);
                    let hit = if has_hi {
                        let hi_hit = _mm512_maskz_permutex2var_epi8(hi_mask, t2, _mm512_xor_si512(v, msb), t3);
                        _mm512_or_si512(lo_hit, hi_hit)
                    } else {
                        lo_hit
                    };
                    out_masks[w] = _mm512_test_epi8_mask(hit, hit);
                    i += 64;
                    w += 1;
                }
                if i < codes.len() {
                    let rem = codes.len() - i;
                    let mut m = 0u64;
                    for j in 0..rem {
                        m |= u64::from(mem256[usize::from(codes[i + j])] != 0) << j;
                    }
                    out_masks[w] = m;
                }
            }
        }
        unsafe { avx512_vbmi_match(out_masks, codes, mem256, has_hi) };
        return true;
    }
    let _ = (out_masks, codes, mem256, has_hi);
    false
}

/// 512-bit batched Stage-1 ASCII-128 multi-class bitmask packer for `*_lean` language lexers
/// (`rust_lean`, `ecma_lean`, `python_lean`, `c_lean`): processes `n_blocks = src.len() / 64`
/// full 64-byte blocks into `out[0..n_blocks]` where bit `j` of `out[b][m]` is
/// `(src[64*b + j] < 128) && ((lut128[src[64*b + j]] >> m) & 1)`.
///
/// If `first_nul` is `Some(slot)`, writes `Some(offset)` of the first NUL byte in the full
/// blocks (or `None` if none). Dispatches to 512-bit Apple SME2 (`svtbl2_u8` + `svdot_u32` +
/// `svuzp1` for `>= 32` blocks = 2 KB) or x86-64 AVX-512VBMI (`_mm512_maskz_permutex2var_epi8` +
/// `_mm512_test_epi8_mask` for `>= 4` blocks = 256 B); returns `false` if caller should use
/// its `Simd8x64` path.
#[inline(always)]
pub fn try_stage1_ascii128_masks<const M: usize>(
    out: &mut [[u64; M]],
    src: &[u8],
    lut128: &[u8; 128],
    first_nul: Option<&mut Option<usize>>,
) -> bool {
    try_stage1_ascii128_masks_hi::<M>(out, src, lut128, 0, first_nul)
}

/// Variant of [`try_stage1_ascii128_masks`] where non-ASCII bytes (`>= 0x80`) receive `hi_mask`
/// instead of `0` (for lexers like SQL/CSS/HTML/PHP/Kotlin/Java/Go/C#/Markdown where non-ASCII
/// UTF-8 bytes belong to the `WORD` or `TEXT` bitmask).
#[inline]
pub fn try_stage1_ascii128_masks_hi<const M: usize>(
    out: &mut [[u64; M]],
    src: &[u8],
    lut128: &[u8; 128],
    hi_mask: u8,
    first_nul: Option<&mut Option<usize>>,
) -> bool {
    const { assert!(M >= 1 && M <= 8, "at most 8 class bits per u8 LUT entry") };
    let n_blocks = src.len() / 64;
    if n_blocks == 0 || out.len() < n_blocks {
        return false;
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const PLACE: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let track_nul = first_nul.is_some();
        let mut nul: Option<usize> = None;
        // SAFETY: NEON is mandatory on aarch64; `n_blocks * 64 <= src.len()` and `out.len() >= n_blocks`.
        unsafe {
            let lp = lut128.as_ptr();
            let t_lo = uint8x16x4_t(vld1q_u8(lp), vld1q_u8(lp.add(16)), vld1q_u8(lp.add(32)), vld1q_u8(lp.add(48)));
            let t_hi = uint8x16x4_t(vld1q_u8(lp.add(64)), vld1q_u8(lp.add(80)), vld1q_u8(lp.add(96)), vld1q_u8(lp.add(112)));
            let off64 = vdupq_n_u8(64);
            let v128 = vdupq_n_u8(128);
            let vhi = vdupq_n_u8(hi_mask);
            let place = vld1q_u8(PLACE.as_ptr());
            let mut blk = 0usize;
            while blk < n_blocks {
                let p = src.as_ptr().add(blk * 64);
                let v0 = vld1q_u8(p);
                let v1 = vld1q_u8(p.add(16));
                let v2 = vld1q_u8(p.add(32));
                let v3 = vld1q_u8(p.add(48));
                if track_nul && nul.is_none() {
                    let mn = vminq_u8(vminq_u8(v0, v1), vminq_u8(v2, v3));
                    if vminvq_u8(mn) == 0 {
                        for j in 0..64 {
                            if *p.add(j) == 0 {
                                nul = Some(blk * 64 + j);
                                break;
                            }
                        }
                    }
                }
                let mut c0 = vorrq_u8(vqtbl4q_u8(t_lo, v0), vqtbl4q_u8(t_hi, vsubq_u8(v0, off64)));
                let mut c1 = vorrq_u8(vqtbl4q_u8(t_lo, v1), vqtbl4q_u8(t_hi, vsubq_u8(v1, off64)));
                let mut c2 = vorrq_u8(vqtbl4q_u8(t_lo, v2), vqtbl4q_u8(t_hi, vsubq_u8(v2, off64)));
                let mut c3 = vorrq_u8(vqtbl4q_u8(t_lo, v3), vqtbl4q_u8(t_hi, vsubq_u8(v3, off64)));
                if hi_mask != 0 {
                    c0 = vorrq_u8(c0, vandq_u8(vcgeq_u8(v0, v128), vhi));
                    c1 = vorrq_u8(c1, vandq_u8(vcgeq_u8(v1, v128), vhi));
                    c2 = vorrq_u8(c2, vandq_u8(vcgeq_u8(v2, v128), vhi));
                    c3 = vorrq_u8(c3, vandq_u8(vcgeq_u8(v3, v128), vhi));
                }
                let dst = out.get_unchecked_mut(blk);
                let mut m = 0usize;
                while m < M {
                    let bit = vdupq_n_u8(1u8 << m);
                    let r0 = vandq_u8(vtstq_u8(c0, bit), place);
                    let r1 = vandq_u8(vtstq_u8(c1, bit), place);
                    let r2 = vandq_u8(vtstq_u8(c2, bit), place);
                    let r3 = vandq_u8(vtstq_u8(c3, bit), place);
                    let s = vpaddq_u8(vpaddq_u8(r0, r1), vpaddq_u8(r2, r3));
                    let s = vpaddq_u8(s, s);
                    *dst.get_unchecked_mut(m) = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(s));
                    m += 1;
                }
                blk += 1;
            }
        }
        if let Some(slot) = first_nul {
            *slot = nul;
        }
        true
    }
    #[cfg(target_arch = "x86_64")]
    if n_blocks >= 4 && x86_wide::has_avx512vbmi() {
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        unsafe fn avx512vbmi_stage1<const M: usize>(
            out: &mut [[u64; M]],
            src: &[u8],
            n_blocks: usize,
            lut128: &[u8; 128],
            hi_mask: u8,
            track_nul: bool,
        ) -> Option<usize> {
            use core::arch::x86_64::*;
            unsafe {
                let t0 = _mm512_loadu_si512(lut128.as_ptr().cast());
                let t1 = _mm512_loadu_si512(lut128.as_ptr().add(64).cast());
                let z = _mm512_setzero_si512();
                let vhi = _mm512_set1_epi8(hi_mask as i8);
                let mut nul = None;
                for blk in 0..n_blocks {
                    let v = _mm512_loadu_si512(src.as_ptr().add(blk * 64).cast());
                    if track_nul && nul.is_none() {
                        let zm = _mm512_cmpeq_epi8_mask(v, z);
                        if zm != 0 {
                            nul = Some(blk * 64 + zm.trailing_zeros() as usize);
                        }
                    }
                    let ascii = !_mm512_movepi8_mask(v);
                    let cls = if hi_mask == 0 {
                        _mm512_maskz_permutex2var_epi8(ascii, t0, v, t1)
                    } else {
                        _mm512_mask_blend_epi8(ascii, vhi, _mm512_permutex2var_epi8(t0, v, t1))
                    };
                    let dst = out.get_unchecked_mut(blk);
                    for m in 0..M {
                        dst[m] = _mm512_test_epi8_mask(cls, _mm512_set1_epi8((1u8 << m) as i8));
                    }
                }
                nul
            }
        }
        let nul = unsafe { avx512vbmi_stage1::<M>(out, src, n_blocks, lut128, hi_mask, first_nul.is_some()) };
        if let Some(slot) = first_nul {
            *slot = nul;
        }
        return true;
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = (out, src, lut128, hi_mask, first_nul);
        false
    }
}

/// Wide-class variant of [`try_stage1_ascii128_masks_hi`] for lexers with `9..=16` masks
/// (`html_lean` = 9, `vue_lean` = 13): loads each 64-byte source block once and classifies against
/// two 128-byte LUTs (`lut_lo` for masks `0..8`, `lut_hi` for masks `8..M`), setting `hi_mask`
/// bits for non-ASCII bytes (`>= 0x80`).
#[inline]
pub fn try_stage1_ascii128_masks_u16<const M: usize>(
    out: &mut [[u64; M]],
    src: &[u8],
    lut_lo: &[u8; 128],
    lut_hi: &[u8; 128],
    hi_mask: u16,
) -> bool {
    const { assert!(M >= 9 && M <= 16, "u16 LUT variant handles 9..=16 class masks") };
    let n_blocks = src.len() / 64;
    if n_blocks == 0 || out.len() < n_blocks {
        return false;
    }
    let hi_lo = hi_mask as u8;
    let hi_hi = (hi_mask >> 8) as u8;
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const PLACE: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        unsafe {
            let lp0 = lut_lo.as_ptr();
            let a_lo = uint8x16x4_t(vld1q_u8(lp0), vld1q_u8(lp0.add(16)), vld1q_u8(lp0.add(32)), vld1q_u8(lp0.add(48)));
            let a_hi = uint8x16x4_t(vld1q_u8(lp0.add(64)), vld1q_u8(lp0.add(80)), vld1q_u8(lp0.add(96)), vld1q_u8(lp0.add(112)));
            let lp1 = lut_hi.as_ptr();
            let b_lo = uint8x16x4_t(vld1q_u8(lp1), vld1q_u8(lp1.add(16)), vld1q_u8(lp1.add(32)), vld1q_u8(lp1.add(48)));
            let b_hi = uint8x16x4_t(vld1q_u8(lp1.add(64)), vld1q_u8(lp1.add(80)), vld1q_u8(lp1.add(96)), vld1q_u8(lp1.add(112)));
            let off64 = vdupq_n_u8(64);
            let v128 = vdupq_n_u8(128);
            let vhi0 = vdupq_n_u8(hi_lo);
            let vhi1 = vdupq_n_u8(hi_hi);
            let place = vld1q_u8(PLACE.as_ptr());
            let mut blk = 0usize;
            while blk < n_blocks {
                let p = src.as_ptr().add(blk * 64);
                let v0 = vld1q_u8(p);
                let v1 = vld1q_u8(p.add(16));
                let v2 = vld1q_u8(p.add(32));
                let v3 = vld1q_u8(p.add(48));
                let s0 = vsubq_u8(v0, off64);
                let s1 = vsubq_u8(v1, off64);
                let s2 = vsubq_u8(v2, off64);
                let s3 = vsubq_u8(v3, off64);
                let mut c0 = vorrq_u8(vqtbl4q_u8(a_lo, v0), vqtbl4q_u8(a_hi, s0));
                let mut c1 = vorrq_u8(vqtbl4q_u8(a_lo, v1), vqtbl4q_u8(a_hi, s1));
                let mut c2 = vorrq_u8(vqtbl4q_u8(a_lo, v2), vqtbl4q_u8(a_hi, s2));
                let mut c3 = vorrq_u8(vqtbl4q_u8(a_lo, v3), vqtbl4q_u8(a_hi, s3));
                if hi_lo != 0 {
                    c0 = vorrq_u8(c0, vandq_u8(vcgeq_u8(v0, v128), vhi0));
                    c1 = vorrq_u8(c1, vandq_u8(vcgeq_u8(v1, v128), vhi0));
                    c2 = vorrq_u8(c2, vandq_u8(vcgeq_u8(v2, v128), vhi0));
                    c3 = vorrq_u8(c3, vandq_u8(vcgeq_u8(v3, v128), vhi0));
                }
                let dst = out.get_unchecked_mut(blk);
                let mut m = 0usize;
                while m < 8 {
                    let bit = vdupq_n_u8(1u8 << m);
                    let r0 = vandq_u8(vtstq_u8(c0, bit), place);
                    let r1 = vandq_u8(vtstq_u8(c1, bit), place);
                    let r2 = vandq_u8(vtstq_u8(c2, bit), place);
                    let r3 = vandq_u8(vtstq_u8(c3, bit), place);
                    let s = vpaddq_u8(vpaddq_u8(r0, r1), vpaddq_u8(r2, r3));
                    let s = vpaddq_u8(s, s);
                    *dst.get_unchecked_mut(m) = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(s));
                    m += 1;
                }
                let mut d0 = vorrq_u8(vqtbl4q_u8(b_lo, v0), vqtbl4q_u8(b_hi, s0));
                let mut d1 = vorrq_u8(vqtbl4q_u8(b_lo, v1), vqtbl4q_u8(b_hi, s1));
                let mut d2 = vorrq_u8(vqtbl4q_u8(b_lo, v2), vqtbl4q_u8(b_hi, s2));
                let mut d3 = vorrq_u8(vqtbl4q_u8(b_lo, v3), vqtbl4q_u8(b_hi, s3));
                if hi_hi != 0 {
                    d0 = vorrq_u8(d0, vandq_u8(vcgeq_u8(v0, v128), vhi1));
                    d1 = vorrq_u8(d1, vandq_u8(vcgeq_u8(v1, v128), vhi1));
                    d2 = vorrq_u8(d2, vandq_u8(vcgeq_u8(v2, v128), vhi1));
                    d3 = vorrq_u8(d3, vandq_u8(vcgeq_u8(v3, v128), vhi1));
                }
                while m < M {
                    let bit = vdupq_n_u8(1u8 << (m - 8));
                    let r0 = vandq_u8(vtstq_u8(d0, bit), place);
                    let r1 = vandq_u8(vtstq_u8(d1, bit), place);
                    let r2 = vandq_u8(vtstq_u8(d2, bit), place);
                    let r3 = vandq_u8(vtstq_u8(d3, bit), place);
                    let s = vpaddq_u8(vpaddq_u8(r0, r1), vpaddq_u8(r2, r3));
                    let s = vpaddq_u8(s, s);
                    *dst.get_unchecked_mut(m) = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(s));
                    m += 1;
                }
                blk += 1;
            }
        }
        true
    }
    #[cfg(target_arch = "x86_64")]
    if n_blocks >= 4 && x86_wide::has_avx512vbmi() {
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        unsafe fn avx512vbmi_stage1_u16<const M: usize>(
            out: &mut [[u64; M]],
            src: &[u8],
            n_blocks: usize,
            lut_lo: &[u8; 128],
            lut_hi: &[u8; 128],
            hi_lo: u8,
            hi_hi: u8,
        ) {
            use core::arch::x86_64::*;
            unsafe {
                let a0 = _mm512_loadu_si512(lut_lo.as_ptr().cast());
                let a1 = _mm512_loadu_si512(lut_lo.as_ptr().add(64).cast());
                let b0 = _mm512_loadu_si512(lut_hi.as_ptr().cast());
                let b1 = _mm512_loadu_si512(lut_hi.as_ptr().add(64).cast());
                let vhi0 = _mm512_set1_epi8(hi_lo as i8);
                let vhi1 = _mm512_set1_epi8(hi_hi as i8);
                for blk in 0..n_blocks {
                    let v = _mm512_loadu_si512(src.as_ptr().add(blk * 64).cast());
                    let ascii = !_mm512_movepi8_mask(v);
                    let cls0 = if hi_lo == 0 {
                        _mm512_maskz_permutex2var_epi8(ascii, a0, v, a1)
                    } else {
                        _mm512_mask_blend_epi8(ascii, vhi0, _mm512_permutex2var_epi8(a0, v, a1))
                    };
                    let cls1 = if hi_hi == 0 {
                        _mm512_maskz_permutex2var_epi8(ascii, b0, v, b1)
                    } else {
                        _mm512_mask_blend_epi8(ascii, vhi1, _mm512_permutex2var_epi8(b0, v, b1))
                    };
                    let dst = out.get_unchecked_mut(blk);
                    for m in 0..8 {
                        dst[m] = _mm512_test_epi8_mask(cls0, _mm512_set1_epi8((1u8 << m) as i8));
                    }
                    for m in 8..M {
                        dst[m] = _mm512_test_epi8_mask(cls1, _mm512_set1_epi8((1u8 << (m - 8)) as i8));
                    }
                }
            }
        }
        unsafe { avx512vbmi_stage1_u16::<M>(out, src, n_blocks, lut_lo, lut_hi, hi_lo, hi_hi) };
        return true;
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = (out, src, lut_lo, lut_hi, hi_lo, hi_hi);
        false
    }
}

/// Variant of [`try_stage1_ascii128_masks`] that also writes UTF-8 continuation bytes
/// (`0x80..0xC0`, i.e. `(b & 0xC0) == 0x80`) into bit `cont_bit` (`markdown_lean`).
#[inline]
pub fn try_stage1_ascii128_masks_utf8_cont<const M: usize>(
    out: &mut [[u64; M]],
    src: &[u8],
    lut128: &[u8; 128],
    cont_bit: u8,
) -> bool {
    const { assert!(M >= 1 && M <= 8, "at most 8 class bits per u8 LUT entry") };
    let n_blocks = src.len() / 64;
    if n_blocks == 0 || out.len() < n_blocks {
        return false;
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const PLACE: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        unsafe {
            let lp = lut128.as_ptr();
            let t_lo = uint8x16x4_t(vld1q_u8(lp), vld1q_u8(lp.add(16)), vld1q_u8(lp.add(32)), vld1q_u8(lp.add(48)));
            let t_hi = uint8x16x4_t(vld1q_u8(lp.add(64)), vld1q_u8(lp.add(80)), vld1q_u8(lp.add(96)), vld1q_u8(lp.add(112)));
            let off64 = vdupq_n_u8(64);
            let vc0 = vdupq_n_u8(0xC0);
            let v80 = vdupq_n_u8(0x80);
            let vcb = vdupq_n_u8(cont_bit);
            let place = vld1q_u8(PLACE.as_ptr());
            let mut blk = 0usize;
            while blk < n_blocks {
                let p = src.as_ptr().add(blk * 64);
                let v0 = vld1q_u8(p);
                let v1 = vld1q_u8(p.add(16));
                let v2 = vld1q_u8(p.add(32));
                let v3 = vld1q_u8(p.add(48));
                let c0 = vorrq_u8(
                    vorrq_u8(vqtbl4q_u8(t_lo, v0), vqtbl4q_u8(t_hi, vsubq_u8(v0, off64))),
                    vandq_u8(vceqq_u8(vandq_u8(v0, vc0), v80), vcb),
                );
                let c1 = vorrq_u8(
                    vorrq_u8(vqtbl4q_u8(t_lo, v1), vqtbl4q_u8(t_hi, vsubq_u8(v1, off64))),
                    vandq_u8(vceqq_u8(vandq_u8(v1, vc0), v80), vcb),
                );
                let c2 = vorrq_u8(
                    vorrq_u8(vqtbl4q_u8(t_lo, v2), vqtbl4q_u8(t_hi, vsubq_u8(v2, off64))),
                    vandq_u8(vceqq_u8(vandq_u8(v2, vc0), v80), vcb),
                );
                let c3 = vorrq_u8(
                    vorrq_u8(vqtbl4q_u8(t_lo, v3), vqtbl4q_u8(t_hi, vsubq_u8(v3, off64))),
                    vandq_u8(vceqq_u8(vandq_u8(v3, vc0), v80), vcb),
                );
                let dst = out.get_unchecked_mut(blk);
                let mut m = 0usize;
                while m < M {
                    let bit = vdupq_n_u8(1u8 << m);
                    let r0 = vandq_u8(vtstq_u8(c0, bit), place);
                    let r1 = vandq_u8(vtstq_u8(c1, bit), place);
                    let r2 = vandq_u8(vtstq_u8(c2, bit), place);
                    let r3 = vandq_u8(vtstq_u8(c3, bit), place);
                    let s = vpaddq_u8(vpaddq_u8(r0, r1), vpaddq_u8(r2, r3));
                    let s = vpaddq_u8(s, s);
                    *dst.get_unchecked_mut(m) = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(s));
                    m += 1;
                }
                blk += 1;
            }
        }
        true
    }
    #[cfg(target_arch = "x86_64")]
    if n_blocks >= 4 && x86_wide::has_avx512vbmi() {
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        unsafe fn avx512vbmi_stage1_cont<const M: usize>(
            out: &mut [[u64; M]],
            src: &[u8],
            n_blocks: usize,
            lut128: &[u8; 128],
            cont_bit: u8,
        ) {
            use core::arch::x86_64::*;
            unsafe {
                let t0 = _mm512_loadu_si512(lut128.as_ptr().cast());
                let t1 = _mm512_loadu_si512(lut128.as_ptr().add(64).cast());
                let vc0 = _mm512_set1_epi8(0xC0u8 as i8);
                let v80 = _mm512_set1_epi8(0x80u8 as i8);
                let vcb = _mm512_set1_epi8(cont_bit as i8);
                for blk in 0..n_blocks {
                    let v = _mm512_loadu_si512(src.as_ptr().add(blk * 64).cast());
                    let ascii = !_mm512_movepi8_mask(v);
                    let cont = _mm512_cmpeq_epi8_mask(_mm512_and_si512(v, vc0), v80);
                    let cls = _mm512_maskz_permutex2var_epi8(ascii, t0, v, t1);
                    let cls = _mm512_mask_blend_epi8(cont, cls, vcb);
                    let dst = out.get_unchecked_mut(blk);
                    for m in 0..M {
                        dst[m] = _mm512_test_epi8_mask(cls, _mm512_set1_epi8((1u8 << m) as i8));
                    }
                }
            }
        }
        unsafe { avx512vbmi_stage1_cont::<M>(out, src, n_blocks, lut128, cont_bit) };
        return true;
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = (out, src, lut128, cont_bit);
        false
    }
}

/// Scalar reference for Rerail's 32-bit-multiply 64-bit key hash mix (`rerail_blocks::mix` /
/// `rerail_delta_core::hash::mix`).
#[inline(always)]
fn key_mix_scalar_one(h: u64, v: u64) -> u64 {
    let x = h as u32 ^ v as u32;
    let y = (h >> 32) as u32 ^ (v >> 32) as u32;
    let a = (x ^ y.rotate_left(16)).wrapping_mul(0x9E37_79B1);
    let b = (y ^ x.rotate_left(16)).wrapping_mul(0x85EB_CA77);
    let (a, b) = (a ^ (a >> 15), b ^ (b >> 13));
    u64::from(b ^ (a >> 16)) << 32 | u64::from(a ^ (b >> 16))
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn key_mix_neon_pair(
    h: core::arch::aarch64::uint64x2_t,
    v: core::arch::aarch64::uint64x2_t,
    k_mul: core::arch::aarch64::uint32x4_t,
    k_nsh: core::arch::aarch64::int32x4_t,
) -> core::arch::aarch64::uint64x2_t {
    use core::arch::aarch64::*;
    unsafe {
        let hv = veorq_u32(vreinterpretq_u32_u64(h), vreinterpretq_u32_u64(v));
        let rot = vreinterpretq_u32_u16(vrev32q_u16(vreinterpretq_u16_u32(vrev64q_u32(hv))));
        let ab = vmulq_u32(veorq_u32(hv, rot), k_mul);
        let ab = veorq_u32(ab, vshlq_u32(ab, k_nsh));
        let res = veorq_u32(ab, vshrq_n_u32::<16>(vrev64q_u32(ab)));
        vreinterpretq_u64_u32(res)
    }
}

/// Phase 5 (E9): Hardware-accelerated bulk key hash mixing (`h[i] = mix(h[i], vals[i])`) for
/// `join_site::mix_lanes` and `setfix`. Uses interleaved `[x, y]` 32-bit lane math (zero
/// deinterleave/reinterleave): 512-bit SME2 (`>= 256` keys), 4x-unrolled NEON, AVX-512BW (9
/// instructions per 8 keys), or AVX2 (9 instructions per 4 keys).
#[inline]
pub fn key_mix_slice(h: &mut [u64], vals: &[i64]) {
    let n = h.len().min(vals.len());
    if n == 0 {
        return;
    }
    #[cfg(ukl_sme2)]
    if n >= 256 && crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_key_mix_u64(h.as_mut_ptr(), vals.as_ptr().cast::<u64>(), n) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const MUL: [u32; 4] = [0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77];
        const NSH: [i32; 4] = [-15, -13, -15, -13];
        unsafe {
            let k_mul = vld1q_u32(MUL.as_ptr());
            let k_nsh = vld1q_s32(NSH.as_ptr());
            let hp = h.as_mut_ptr();
            let vp = vals.as_ptr().cast::<u64>();
            let mut i = 0usize;
            while i + 8 <= n {
                let h0 = key_mix_neon_pair(vld1q_u64(hp.add(i)), vld1q_u64(vp.add(i)), k_mul, k_nsh);
                let h1 = key_mix_neon_pair(vld1q_u64(hp.add(i + 2)), vld1q_u64(vp.add(i + 2)), k_mul, k_nsh);
                let h2 = key_mix_neon_pair(vld1q_u64(hp.add(i + 4)), vld1q_u64(vp.add(i + 4)), k_mul, k_nsh);
                let h3 = key_mix_neon_pair(vld1q_u64(hp.add(i + 6)), vld1q_u64(vp.add(i + 6)), k_mul, k_nsh);
                vst1q_u64(hp.add(i), h0);
                vst1q_u64(hp.add(i + 2), h1);
                vst1q_u64(hp.add(i + 4), h2);
                vst1q_u64(hp.add(i + 6), h3);
                i += 8;
            }
            while i + 2 <= n {
                let h0 = key_mix_neon_pair(vld1q_u64(hp.add(i)), vld1q_u64(vp.add(i)), k_mul, k_nsh);
                vst1q_u64(hp.add(i), h0);
                i += 2;
            }
            if i < n {
                *hp.add(i) = key_mix_scalar_one(*hp.add(i), *vp.add(i));
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if n >= 8 && crate::x86::avx512() {
            #[target_feature(enable = "avx512f,avx512bw")]
            unsafe fn avx512_mix(h: &mut [u64], vals: &[i64], n: usize) {
                use core::arch::x86_64::*;
                const SHUF: [u8; 64] = [
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                ];
                const MUL: [u32; 16] = [
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                ];
                const SH: [u32; 16] = [15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13];
                unsafe {
                    let shuf = _mm512_loadu_si512(SHUF.as_ptr().cast());
                    let k_mul = _mm512_loadu_si512(MUL.as_ptr().cast());
                    let k_sh = _mm512_loadu_si512(SH.as_ptr().cast());
                    let hp = h.as_mut_ptr();
                    let vp = vals.as_ptr().cast::<u64>();
                    let mut i = 0usize;
                    while i + 16 <= n {
                        let hv0 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i).cast()), _mm512_loadu_si512(vp.add(i).cast()));
                        let hv1 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i + 8).cast()), _mm512_loadu_si512(vp.add(i + 8).cast()));
                        let ab0 = _mm512_mullo_epi32(_mm512_xor_si512(hv0, _mm512_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab1 = _mm512_mullo_epi32(_mm512_xor_si512(hv1, _mm512_shuffle_epi8(hv1, shuf)), k_mul);
                        let ab0 = _mm512_xor_si512(ab0, _mm512_srlv_epi32(ab0, k_sh));
                        let ab1 = _mm512_xor_si512(ab1, _mm512_srlv_epi32(ab1, k_sh));
                        let r0 = _mm512_xor_si512(ab0, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab0)));
                        let r1 = _mm512_xor_si512(ab1, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab1)));
                        _mm512_storeu_si512(hp.add(i).cast(), r0);
                        _mm512_storeu_si512(hp.add(i + 8).cast(), r1);
                        i += 16;
                    }
                    while i + 8 <= n {
                        let hv0 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i).cast()), _mm512_loadu_si512(vp.add(i).cast()));
                        let ab0 = _mm512_mullo_epi32(_mm512_xor_si512(hv0, _mm512_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab0 = _mm512_xor_si512(ab0, _mm512_srlv_epi32(ab0, k_sh));
                        let r0 = _mm512_xor_si512(ab0, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab0)));
                        _mm512_storeu_si512(hp.add(i).cast(), r0);
                        i += 8;
                    }
                    while i < n {
                        *hp.add(i) = key_mix_scalar_one(*hp.add(i), *vp.add(i));
                        i += 1;
                    }
                }
            }
            unsafe { avx512_mix(h, vals, n) };
            return;
        }
        if n >= 4 && crate::x86::avx2() {
            #[target_feature(enable = "avx2")]
            unsafe fn avx2_mix(h: &mut [u64], vals: &[i64], n: usize) {
                use core::arch::x86_64::*;
                const SHUF: [u8; 32] = [
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                ];
                const MUL: [u32; 8] = [
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                ];
                const SH: [u32; 8] = [15, 13, 15, 13, 15, 13, 15, 13];
                unsafe {
                    let shuf = _mm256_loadu_si256(SHUF.as_ptr().cast());
                    let k_mul = _mm256_loadu_si256(MUL.as_ptr().cast());
                    let k_sh = _mm256_loadu_si256(SH.as_ptr().cast());
                    let hp = h.as_mut_ptr();
                    let vp = vals.as_ptr().cast::<u64>();
                    let mut i = 0usize;
                    while i + 8 <= n {
                        let hv0 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i).cast()), _mm256_loadu_si256(vp.add(i).cast()));
                        let hv1 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i + 4).cast()), _mm256_loadu_si256(vp.add(i + 4).cast()));
                        let ab0 = _mm256_mullo_epi32(_mm256_xor_si256(hv0, _mm256_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab1 = _mm256_mullo_epi32(_mm256_xor_si256(hv1, _mm256_shuffle_epi8(hv1, shuf)), k_mul);
                        let ab0 = _mm256_xor_si256(ab0, _mm256_srlv_epi32(ab0, k_sh));
                        let ab1 = _mm256_xor_si256(ab1, _mm256_srlv_epi32(ab1, k_sh));
                        let r0 = _mm256_xor_si256(ab0, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab0)));
                        let r1 = _mm256_xor_si256(ab1, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab1)));
                        _mm256_storeu_si256(hp.add(i).cast(), r0);
                        _mm256_storeu_si256(hp.add(i + 4).cast(), r1);
                        i += 8;
                    }
                    while i + 4 <= n {
                        let hv0 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i).cast()), _mm256_loadu_si256(vp.add(i).cast()));
                        let ab0 = _mm256_mullo_epi32(_mm256_xor_si256(hv0, _mm256_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab0 = _mm256_xor_si256(ab0, _mm256_srlv_epi32(ab0, k_sh));
                        let r0 = _mm256_xor_si256(ab0, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab0)));
                        _mm256_storeu_si256(hp.add(i).cast(), r0);
                        i += 4;
                    }
                    while i < n {
                        *hp.add(i) = key_mix_scalar_one(*hp.add(i), *vp.add(i));
                        i += 1;
                    }
                }
            }
            unsafe { avx2_mix(h, vals, n) };
            return;
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    for i in 0..n {
        h[i] = key_mix_scalar_one(h[i], vals[i] as u64);
    }
}

/// Phase 5 (E9): Hardware-accelerated bulk constant key hash mixing (`h[i] = mix(h[i], v)`).
#[inline]
pub fn key_mix_const_slice(h: &mut [u64], v: i64) {
    let n = h.len();
    if n == 0 {
        return;
    }
    let vu = v as u64;
    #[cfg(ukl_sme2)]
    if n >= 256 && crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_key_mix_const_u64(h.as_mut_ptr(), vu, n) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const MUL: [u32; 4] = [0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77];
        const NSH: [i32; 4] = [-15, -13, -15, -13];
        unsafe {
            let k_mul = vld1q_u32(MUL.as_ptr());
            let k_nsh = vld1q_s32(NSH.as_ptr());
            let vc = vdupq_n_u64(vu);
            let hp = h.as_mut_ptr();
            let mut i = 0usize;
            while i + 8 <= n {
                let h0 = key_mix_neon_pair(vld1q_u64(hp.add(i)), vc, k_mul, k_nsh);
                let h1 = key_mix_neon_pair(vld1q_u64(hp.add(i + 2)), vc, k_mul, k_nsh);
                let h2 = key_mix_neon_pair(vld1q_u64(hp.add(i + 4)), vc, k_mul, k_nsh);
                let h3 = key_mix_neon_pair(vld1q_u64(hp.add(i + 6)), vc, k_mul, k_nsh);
                vst1q_u64(hp.add(i), h0);
                vst1q_u64(hp.add(i + 2), h1);
                vst1q_u64(hp.add(i + 4), h2);
                vst1q_u64(hp.add(i + 6), h3);
                i += 8;
            }
            while i + 2 <= n {
                let h0 = key_mix_neon_pair(vld1q_u64(hp.add(i)), vc, k_mul, k_nsh);
                vst1q_u64(hp.add(i), h0);
                i += 2;
            }
            if i < n {
                *hp.add(i) = key_mix_scalar_one(*hp.add(i), vu);
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if n >= 8 && crate::x86::avx512() {
            #[target_feature(enable = "avx512f,avx512bw")]
            unsafe fn avx512_mix_c(h: &mut [u64], v: i64, n: usize) {
                use core::arch::x86_64::*;
                const SHUF: [u8; 64] = [
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                ];
                const MUL: [u32; 16] = [
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                ];
                const SH: [u32; 16] = [15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13, 15, 13];
                unsafe {
                    let shuf = _mm512_loadu_si512(SHUF.as_ptr().cast());
                    let k_mul = _mm512_loadu_si512(MUL.as_ptr().cast());
                    let k_sh = _mm512_loadu_si512(SH.as_ptr().cast());
                    let vc = _mm512_set1_epi64(v);
                    let hp = h.as_mut_ptr();
                    let mut i = 0usize;
                    while i + 16 <= n {
                        let hv0 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i).cast()), vc);
                        let hv1 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i + 8).cast()), vc);
                        let ab0 = _mm512_mullo_epi32(_mm512_xor_si512(hv0, _mm512_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab1 = _mm512_mullo_epi32(_mm512_xor_si512(hv1, _mm512_shuffle_epi8(hv1, shuf)), k_mul);
                        let ab0 = _mm512_xor_si512(ab0, _mm512_srlv_epi32(ab0, k_sh));
                        let ab1 = _mm512_xor_si512(ab1, _mm512_srlv_epi32(ab1, k_sh));
                        let r0 = _mm512_xor_si512(ab0, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab0)));
                        let r1 = _mm512_xor_si512(ab1, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab1)));
                        _mm512_storeu_si512(hp.add(i).cast(), r0);
                        _mm512_storeu_si512(hp.add(i + 8).cast(), r1);
                        i += 16;
                    }
                    while i + 8 <= n {
                        let hv0 = _mm512_xor_si512(_mm512_loadu_si512(hp.add(i).cast()), vc);
                        let ab0 = _mm512_mullo_epi32(_mm512_xor_si512(hv0, _mm512_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab0 = _mm512_xor_si512(ab0, _mm512_srlv_epi32(ab0, k_sh));
                        let r0 = _mm512_xor_si512(ab0, _mm512_srli_epi32::<16>(_mm512_shuffle_epi32::<0xB1>(ab0)));
                        _mm512_storeu_si512(hp.add(i).cast(), r0);
                        i += 8;
                    }
                    while i < n {
                        *hp.add(i) = key_mix_scalar_one(*hp.add(i), v as u64);
                        i += 1;
                    }
                }
            }
            unsafe { avx512_mix_c(h, v, n) };
            return;
        }
        if n >= 4 && crate::x86::avx2() {
            #[target_feature(enable = "avx2")]
            unsafe fn avx2_mix_c(h: &mut [u64], v: i64, n: usize) {
                use core::arch::x86_64::*;
                const SHUF: [u8; 32] = [
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                    6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,
                ];
                const MUL: [u32; 8] = [
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                    0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77,
                ];
                const SH: [u32; 8] = [15, 13, 15, 13, 15, 13, 15, 13];
                unsafe {
                    let shuf = _mm256_loadu_si256(SHUF.as_ptr().cast());
                    let k_mul = _mm256_loadu_si256(MUL.as_ptr().cast());
                    let k_sh = _mm256_loadu_si256(SH.as_ptr().cast());
                    let vc = _mm256_set1_epi64x(v);
                    let hp = h.as_mut_ptr();
                    let mut i = 0usize;
                    while i + 8 <= n {
                        let hv0 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i).cast()), vc);
                        let hv1 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i + 4).cast()), vc);
                        let ab0 = _mm256_mullo_epi32(_mm256_xor_si256(hv0, _mm256_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab1 = _mm256_mullo_epi32(_mm256_xor_si256(hv1, _mm256_shuffle_epi8(hv1, shuf)), k_mul);
                        let ab0 = _mm256_xor_si256(ab0, _mm256_srlv_epi32(ab0, k_sh));
                        let ab1 = _mm256_xor_si256(ab1, _mm256_srlv_epi32(ab1, k_sh));
                        let r0 = _mm256_xor_si256(ab0, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab0)));
                        let r1 = _mm256_xor_si256(ab1, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab1)));
                        _mm256_storeu_si256(hp.add(i).cast(), r0);
                        _mm256_storeu_si256(hp.add(i + 4).cast(), r1);
                        i += 8;
                    }
                    while i + 4 <= n {
                        let hv0 = _mm256_xor_si256(_mm256_loadu_si256(hp.add(i).cast()), vc);
                        let ab0 = _mm256_mullo_epi32(_mm256_xor_si256(hv0, _mm256_shuffle_epi8(hv0, shuf)), k_mul);
                        let ab0 = _mm256_xor_si256(ab0, _mm256_srlv_epi32(ab0, k_sh));
                        let r0 = _mm256_xor_si256(ab0, _mm256_srli_epi32::<16>(_mm256_shuffle_epi32::<0xB1>(ab0)));
                        _mm256_storeu_si256(hp.add(i).cast(), r0);
                        i += 4;
                    }
                    while i < n {
                        *hp.add(i) = key_mix_scalar_one(*hp.add(i), v as u64);
                        i += 1;
                    }
                }
            }
            unsafe { avx2_mix_c(h, v, n) };
            return;
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    for x in h {
        *x = key_mix_scalar_one(*x, vu);
    }
}

/// Phase 5 (E9): Hardware-accelerated indexed key hash mixing (`h[i] = mix(h[i], col[rows[i]])`)
/// for `join_site::mix_lanes_at` and `setfix::offer`. Gathers in 64-key stack chunks (staying in
/// L1/registers) and mixes via [`key_mix_slice`] (SME2 / NEON / AVX-512BW / AVX2).
#[inline]
pub fn key_mix_at_u16_slice(h: &mut [u64], col: &[i64], rows: &[u16]) {
    let n = h.len().min(rows.len());
    if n == 0 {
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        const MUL: [u32; 4] = [0x9E37_79B1, 0x85EB_CA77, 0x9E37_79B1, 0x85EB_CA77];
        const NSH: [i32; 4] = [-15, -13, -15, -13];
        // Pre-validate max index once when chunk is non-empty or check per element safely.
        let mut i = 0usize;
        let k_mul = unsafe { vld1q_u32(MUL.as_ptr()) };
        let k_nsh = unsafe { vld1q_s32(NSH.as_ptr()) };
        while i + 4 <= n {
            let v0 = col[rows[i] as usize] as u64;
            let v1 = col[rows[i + 1] as usize] as u64;
            let v2 = col[rows[i + 2] as usize] as u64;
            let v3 = col[rows[i + 3] as usize] as u64;
            unsafe {
                let hp = h.as_mut_ptr().add(i);
                let vv0 = vcombine_u64(vcreate_u64(v0), vcreate_u64(v1));
                let vv1 = vcombine_u64(vcreate_u64(v2), vcreate_u64(v3));
                let r0 = key_mix_neon_pair(vld1q_u64(hp), vv0, k_mul, k_nsh);
                let r1 = key_mix_neon_pair(vld1q_u64(hp.add(2)), vv1, k_mul, k_nsh);
                vst1q_u64(hp, r0);
                vst1q_u64(hp.add(2), r1);
            }
            i += 4;
        }
        while i < n {
            h[i] = key_mix_scalar_one(h[i], col[rows[i] as usize] as u64);
            i += 1;
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut buf = [0i64; 64];
        let mut i = 0usize;
        while i < n {
            let m = (n - i).min(buf.len());
            for j in 0..m {
                buf[j] = col[rows[i + j] as usize];
            }
            key_mix_slice(&mut h[i..i + m], &buf[..m]);
            i += m;
        }
    }
}

/// Phase 5 (E13): Single-pass fused bitmap bitwise operation + popcount (`op`: `0 = AND`,
/// `1 = ANDNOT (out & !other)`, `2 = OR`), returning the number of set bits written to `out`.
/// Used by `rerail-node-space::NodeSet` (`prefilter::sets::evaluate`) to replace two-pass
/// bitwise+popcount loops with 512-bit SME2 (`>= 64` words), 1-pass NEON `vcntq_u8`,
/// AVX-512VPOPCNTDQ `_mm512_popcnt_epi64`, or AVX2 nibble-LUT popcnt.
#[inline]
fn bitmap_op_popcnt_u64<const OP: u32>(out: &mut [u64], other: &[u64]) -> usize {
    let n = out.len().min(other.len());
    if n == 0 {
        return 0;
    }
    #[cfg(ukl_sme2)]
    if n >= 64 && crate::matrix::sme2_available() {
        return unsafe { crate::matrix::sme2::ukl_sme2_bitmap_op_popcnt_u64(out.as_mut_ptr(), other.as_ptr(), n, OP) as usize };
    }
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        unsafe {
            let dp = out.as_mut_ptr();
            let sp = other.as_ptr();
            let mut acc0 = vdupq_n_u64(0);
            let mut acc1 = vdupq_n_u64(0);
            let mut i = 0usize;
            while i + 4 <= n {
                let a0 = vld1q_u64(dp.add(i));
                let b0 = vld1q_u64(sp.add(i));
                let a1 = vld1q_u64(dp.add(i + 2));
                let b1 = vld1q_u64(sp.add(i + 2));
                let (r0, r1) = match OP {
                    0 => (vandq_u64(a0, b0), vandq_u64(a1, b1)),
                    1 => (vbicq_u64(a0, b0), vbicq_u64(a1, b1)),
                    _ => (vorrq_u64(a0, b0), vorrq_u64(a1, b1)),
                };
                vst1q_u64(dp.add(i), r0);
                vst1q_u64(dp.add(i + 2), r1);
                let c0 = vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u64(r0)))));
                let c1 = vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u64(r1)))));
                acc0 = vaddq_u64(acc0, c0);
                acc1 = vaddq_u64(acc1, c1);
                i += 4;
            }
            let sum = vaddq_u64(acc0, acc1);
            let mut total = (vgetq_lane_u64::<0>(sum) + vgetq_lane_u64::<1>(sum)) as usize;
            while i < n {
                let r = match OP {
                    0 => *dp.add(i) & *sp.add(i),
                    1 => *dp.add(i) & !*sp.add(i),
                    _ => *dp.add(i) | *sp.add(i),
                };
                *dp.add(i) = r;
                total += r.count_ones() as usize;
                i += 1;
            }
            total
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if n >= 8 && x86_wide::has_avx512vpopcntdq() {
            #[target_feature(enable = "avx512f,avx512vpopcntdq")]
            unsafe fn avx512_bm<const OP: u32>(out: &mut [u64], other: &[u64], n: usize) -> usize {
                use core::arch::x86_64::*;
                unsafe {
                    let dp = out.as_mut_ptr();
                    let sp = other.as_ptr();
                    let mut acc0 = _mm512_setzero_si512();
                    let mut acc1 = _mm512_setzero_si512();
                    let mut i = 0usize;
                    while i + 16 <= n {
                        let a0 = _mm512_loadu_si512(dp.add(i).cast());
                        let b0 = _mm512_loadu_si512(sp.add(i).cast());
                        let a1 = _mm512_loadu_si512(dp.add(i + 8).cast());
                        let b1 = _mm512_loadu_si512(sp.add(i + 8).cast());
                        let (r0, r1) = match OP {
                            0 => (_mm512_and_si512(a0, b0), _mm512_and_si512(a1, b1)),
                            1 => (_mm512_andnot_si512(b0, a0), _mm512_andnot_si512(b1, a1)),
                            _ => (_mm512_or_si512(a0, b0), _mm512_or_si512(a1, b1)),
                        };
                        _mm512_storeu_si512(dp.add(i).cast(), r0);
                        _mm512_storeu_si512(dp.add(i + 8).cast(), r1);
                        acc0 = _mm512_add_epi64(acc0, _mm512_popcnt_epi64(r0));
                        acc1 = _mm512_add_epi64(acc1, _mm512_popcnt_epi64(r1));
                        i += 16;
                    }
                    while i + 8 <= n {
                        let a0 = _mm512_loadu_si512(dp.add(i).cast());
                        let b0 = _mm512_loadu_si512(sp.add(i).cast());
                        let r0 = match OP {
                            0 => _mm512_and_si512(a0, b0),
                            1 => _mm512_andnot_si512(b0, a0),
                            _ => _mm512_or_si512(a0, b0),
                        };
                        _mm512_storeu_si512(dp.add(i).cast(), r0);
                        acc0 = _mm512_add_epi64(acc0, _mm512_popcnt_epi64(r0));
                        i += 8;
                    }
                    let mut lanes = [0u64; 8];
                    _mm512_storeu_si512(lanes.as_mut_ptr().cast(), _mm512_add_epi64(acc0, acc1));
                    let mut total: usize = lanes.iter().map(|&x| x as usize).sum();
                    while i < n {
                        let r = match OP {
                            0 => *dp.add(i) & *sp.add(i),
                            1 => *dp.add(i) & !*sp.add(i),
                            _ => *dp.add(i) | *sp.add(i),
                        };
                        *dp.add(i) = r;
                        total += r.count_ones() as usize;
                        i += 1;
                    }
                    total
                }
            }
            return unsafe { avx512_bm::<OP>(out, other, n) };
        }
        if n >= 8 && crate::x86::avx2() {
            #[target_feature(enable = "avx2")]
            unsafe fn avx2_bm<const OP: u32>(out: &mut [u64], other: &[u64], n: usize) -> usize {
                use core::arch::x86_64::*;
                const LUT: [u8; 32] = [
                    0,1,1,2,1,2,2,3,1,2,2,3,2,3,3,4,
                    0,1,1,2,1,2,2,3,1,2,2,3,2,3,3,4,
                ];
                unsafe {
                    let lut = _mm256_loadu_si256(LUT.as_ptr().cast());
                    let lo_mask = _mm256_set1_epi8(0x0F);
                    let zero = _mm256_setzero_si256();
                    let dp = out.as_mut_ptr();
                    let sp = other.as_ptr();
                    let mut total_v = zero;
                    let mut i = 0usize;
                    while i + 4 <= n {
                        let a0 = _mm256_loadu_si256(dp.add(i).cast());
                        let b0 = _mm256_loadu_si256(sp.add(i).cast());
                        let r0 = match OP {
                            0 => _mm256_and_si256(a0, b0),
                            1 => _mm256_andnot_si256(b0, a0),
                            _ => _mm256_or_si256(a0, b0),
                        };
                        _mm256_storeu_si256(dp.add(i).cast(), r0);
                        let p = _mm256_add_epi8(
                            _mm256_shuffle_epi8(lut, _mm256_and_si256(r0, lo_mask)),
                            _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16::<4>(r0), lo_mask)),
                        );
                        total_v = _mm256_add_epi64(total_v, _mm256_sad_epu8(p, zero));
                        i += 4;
                    }
                    let mut lanes = [0u64; 4];
                    _mm256_storeu_si256(lanes.as_mut_ptr().cast(), total_v);
                    let mut total: usize = lanes.iter().map(|&x| x as usize).sum();
                    while i < n {
                        let r = match OP {
                            0 => *dp.add(i) & *sp.add(i),
                            1 => *dp.add(i) & !*sp.add(i),
                            _ => *dp.add(i) | *sp.add(i),
                        };
                        *dp.add(i) = r;
                        total += r.count_ones() as usize;
                        i += 1;
                    }
                    total
                }
            }
            return unsafe { avx2_bm::<OP>(out, other, n) };
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut total = 0usize;
        for i in 0..n {
            let r = match OP {
                0 => out[i] & other[i],
                1 => out[i] & !other[i],
                _ => out[i] | other[i],
            };
            out[i] = r;
            total += r.count_ones() as usize;
        }
        total
    }
}

/// Phase 5 (E13): `out[i] &= other[i]` and return total popcount in one fused SIMD pass.
#[inline(always)]
pub fn bitmap_and_popcnt_u64(out: &mut [u64], other: &[u64]) -> usize {
    bitmap_op_popcnt_u64::<0>(out, other)
}

/// Phase 5 (E13): `out[i] &= !other[i]` and return total popcount in one fused SIMD pass.
#[inline(always)]
pub fn bitmap_andnot_popcnt_u64(out: &mut [u64], other: &[u64]) -> usize {
    bitmap_op_popcnt_u64::<1>(out, other)
}

/// Phase 5 (E13): `out[i] |= other[i]` and return total popcount in one fused SIMD pass.
#[inline(always)]
pub fn bitmap_or_popcnt_u64(out: &mut [u64], other: &[u64]) -> usize {
    bitmap_op_popcnt_u64::<2>(out, other)
}

/// Phase 6 (E15): `no_std` SIMD-accelerated LEB128 varint delta decoder (`prefilter/{terms,sets}`):
/// decodes ascending `u32` positions from `bytes` (starting from 0) into `out` (caller ensures
/// `out.len() >= bytes.len()`) and returns the number of decoded elements.
/// When all 16 bytes in a block have high bit `0` (`< 128`, >90% of posting runs), decodes and
/// prefix-sums 16 positions in one SIMD batch (NEON `vmovl`+`vextq`+`vst1q_u32` or AVX2
/// `_mm256_cvtepu8_epi32`+prefix-sum+`_mm256_storeu_si256`) with a single overflow/bounds check.
#[inline]
#[allow(clippy::result_unit_err)]
pub fn decode_varint_deltas_u32(bytes: &[u8], out: &mut [u32], max_exclusive: Option<u32>) -> Result<usize, ()> {
    let len = bytes.len();
    if len == 0 {
        return Ok(0);
    }
    if out.len() < len {
        return Err(());
    }
    let max_allowed: u32 = match max_exclusive {
        Some(0) => return Err(()),
        Some(lim) => lim - 1,
        None => u32::MAX,
    };
    let mut at = 0usize;
    let mut written = 0usize;
    let mut pre = 0u32;

    #[cfg(target_arch = "aarch64")]
    unsafe {
        use core::arch::aarch64::*;
        let z = vdupq_n_u32(0);
        let bp = bytes.as_ptr();
        let op = out.as_mut_ptr();
        while at < len {
            if at + 16 <= len && pre <= max_allowed.saturating_sub(2032) {
                let mut vpre = vdupq_n_u32(pre);
                let mut hit_multi = false;
                loop {
                    let safe_blocks = ((max_allowed - pre) / 2032) as usize;
                    let mut avail = safe_blocks.min((len - at) >> 4);
                    if avail == 0 {
                        break;
                    }
                    while avail > 0 {
                        let v = vld1q_u8(bp.add(at));
                        if vmaxvq_u8(v) >= 128 {
                            hit_multi = true;
                            break;
                        }
                        let lo16 = vmovl_u8(vget_low_u8(v));
                        let hi16 = vmovl_u8(vget_high_u8(v));
                        let mut q0 = vmovl_u16(vget_low_u16(lo16));
                        let mut q1 = vmovl_high_u16(lo16);
                        let mut q2 = vmovl_u16(vget_low_u16(hi16));
                        let mut q3 = vmovl_high_u16(hi16);
                        q0 = vaddq_u32(q0, vextq_u32::<3>(z, q0));
                        q0 = vaddq_u32(q0, vextq_u32::<2>(z, q0));
                        q1 = vaddq_u32(q1, vextq_u32::<3>(z, q1));
                        q1 = vaddq_u32(q1, vextq_u32::<2>(z, q1));
                        q2 = vaddq_u32(q2, vextq_u32::<3>(z, q2));
                        q2 = vaddq_u32(q2, vextq_u32::<2>(z, q2));
                        q3 = vaddq_u32(q3, vextq_u32::<3>(z, q3));
                        q3 = vaddq_u32(q3, vextq_u32::<2>(z, q3));
                        let s0 = vdupq_laneq_u32::<3>(q0);
                        let s1 = vdupq_laneq_u32::<3>(q1);
                        let s2 = vdupq_laneq_u32::<3>(q2);
                        let s3 = vdupq_laneq_u32::<3>(q3);
                        let s01 = vaddq_u32(s0, s1);
                        let s23 = vaddq_u32(s2, s3);
                        let s012 = vaddq_u32(s01, s2);
                        let tot = vaddq_u32(s01, s23);
                        let dst = op.add(written);
                        vst1q_u32(dst, vaddq_u32(q0, vpre));
                        vst1q_u32(dst.add(4), vaddq_u32(q1, vaddq_u32(vpre, s0)));
                        vst1q_u32(dst.add(8), vaddq_u32(q2, vaddq_u32(vpre, s01)));
                        vst1q_u32(dst.add(12), vaddq_u32(q3, vaddq_u32(vpre, s012)));
                        vpre = vaddq_u32(vpre, tot);
                        written += 16;
                        at += 16;
                        avail -= 1;
                    }
                    pre = vgetq_lane_u32::<0>(vpre);
                    if hit_multi || at + 16 > len {
                        break;
                    }
                }
                if at >= len {
                    break;
                }
            }
            // Decode scalar up to and including one multi-byte varint (or tail/bounds-adjacent).
            loop {
                let b0 = *bp.add(at);
                at += 1;
                if b0 < 128 {
                    pre = pre.checked_add(u32::from(b0)).ok_or(())?;
                    if pre > max_allowed {
                        return Err(());
                    }
                    *op.add(written) = pre;
                    written += 1;
                    if at >= len {
                        break;
                    }
                    continue;
                }
                let mut d = u32::from(b0 & 127);
                let mut shift = 7u32;
                loop {
                    if at >= len {
                        return Err(());
                    }
                    let b = *bp.add(at);
                    at += 1;
                    if shift == 28 && b > 15 {
                        return Err(());
                    }
                    d |= u32::from(b & 127) << shift;
                    if b < 128 {
                        break;
                    }
                    shift += 7;
                    if shift > 28 {
                        return Err(());
                    }
                }
                pre = pre.checked_add(d).ok_or(())?;
                if pre > max_allowed {
                    return Err(());
                }
                *op.add(written) = pre;
                written += 1;
                break;
            }
        }
        Ok(written)
    }

    #[cfg(target_arch = "x86_64")]
    if len >= 16 && crate::x86::avx2() {
        #[target_feature(enable = "avx2")]
        unsafe fn decode_avx2(bytes: &[u8], out: &mut [u32], max_allowed: u32) -> Result<usize, ()> {
            use core::arch::x86_64::*;
            let mut at = 0usize;
            let mut written = 0usize;
            let mut pre = 0u32;
            let len = bytes.len();
            let bp = bytes.as_ptr();
            let op = out.as_mut_ptr();
            unsafe {
                let z256 = _mm256_setzero_si256();
                let idx7 = _mm256_set1_epi32(7);
                while at < len {
                    if at + 16 <= len && pre <= max_allowed.saturating_sub(2032) {
                        let mut vpre = _mm256_set1_epi32(pre as i32);
                        let mut hit_multi = false;
                        loop {
                            let safe_blocks = ((max_allowed - pre) / 2032) as usize;
                            let mut avail = safe_blocks.min((len - at) >> 4);
                            if avail == 0 {
                                break;
                            }
                            while avail > 0 {
                                let v = _mm_loadu_si128(bp.add(at).cast());
                                if _mm_movemask_epi8(v) != 0 {
                                    hit_multi = true;
                                    break;
                                }
                                let lo8 = _mm256_cvtepu8_epi32(v);
                                let hi8 = _mm256_cvtepu8_epi32(_mm_srli_si128::<8>(v));
                                let p4 = |mut x: __m256i| -> __m256i {
                                    x = _mm256_add_epi32(x, _mm256_slli_si256::<4>(x));
                                    x = _mm256_add_epi32(x, _mm256_slli_si256::<8>(x));
                                    let c = _mm256_permute2x128_si256::<0x20>(z256, _mm256_shuffle_epi32::<0xFF>(x));
                                    _mm256_add_epi32(x, c)
                                };
                                let s0 = p4(lo8);
                                let s1 = p4(hi8);
                                let b0 = _mm256_permutevar8x32_epi32(s0, idx7);
                                let b1 = _mm256_permutevar8x32_epi32(s1, idx7);
                                let c1 = _mm256_add_epi32(vpre, b0);
                                let tot = _mm256_add_epi32(b0, b1);
                                let dst = op.add(written);
                                _mm256_storeu_si256(dst.cast(), _mm256_add_epi32(s0, vpre));
                                _mm256_storeu_si256(dst.add(8).cast(), _mm256_add_epi32(s1, c1));
                                vpre = _mm256_add_epi32(vpre, tot);
                                written += 16;
                                at += 16;
                                avail -= 1;
                            }
                            pre = _mm256_cvtsi256_si32(vpre) as u32;
                            if hit_multi || at + 16 > len {
                                break;
                            }
                        }
                        if at >= len {
                            break;
                        }
                    }
                    loop {
                        let b0 = *bp.add(at);
                        at += 1;
                        if b0 < 128 {
                            pre = pre.checked_add(u32::from(b0)).ok_or(())?;
                            if pre > max_allowed {
                                return Err(());
                            }
                            *op.add(written) = pre;
                            written += 1;
                            if at >= len {
                                break;
                            }
                            continue;
                        }
                        let mut d = u32::from(b0 & 127);
                        let mut shift = 7u32;
                        loop {
                            if at >= len {
                                return Err(());
                            }
                            let b = *bp.add(at);
                            at += 1;
                            if shift == 28 && b > 15 {
                                return Err(());
                            }
                            d |= u32::from(b & 127) << shift;
                            if b < 128 {
                                break;
                            }
                            shift += 7;
                            if shift > 28 {
                                return Err(());
                            }
                        }
                        pre = pre.checked_add(d).ok_or(())?;
                        if pre > max_allowed {
                            return Err(());
                        }
                        *op.add(written) = pre;
                        written += 1;
                        break;
                    }
                }
            }
            Ok(written)
        }
        return unsafe { decode_avx2(bytes, out, max_allowed) };
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        while at < len {
            let mut delta = 0u32;
            let mut shift = 0u32;
            loop {
                if at >= len {
                    return Err(());
                }
                let byte = bytes[at];
                at += 1;
                if shift == 28 && byte > 15 {
                    return Err(());
                }
                delta |= u32::from(byte & 127) << shift;
                if byte & 128 == 0 {
                    break;
                }
                shift += 7;
                if shift > 28 {
                    return Err(());
                }
            }
            pre = pre.checked_add(delta).ok_or(())?;
            if pre > max_allowed {
                return Err(());
            }
            out[written] = pre;
            written += 1;
        }
        Ok(written)
    }
}

/// Hardware-accelerated Batcher 16×8 `u64` sorting network + 16×8 → 8×16 transpose across
/// `num_blocks` contiguous 128-element (`16 rows × 8 lanes`) blocks (`setfix::keysort::sort_lanes`).
/// Uses 512-bit Apple SME2 (`svmin_u64`/`svmax_u64` + ZA 64-bit tile transpose) or x86-64 AVX-512F
/// (`_mm512_min_epu64`/`_mm512_max_epu64`); returns `false` if caller should run its portable SIMD path.
#[inline]
pub fn try_sort_u64_blocks_16x8(src: &[u64], dst: &mut [u64]) -> bool {
    if src.is_empty() || !src.len().is_multiple_of(128) || dst.len() < src.len() {
        return false;
    }
    let num_blocks = src.len() / 128;
    #[cfg(ukl_sme2)]
    if crate::matrix::sme2_available() {
        unsafe { crate::matrix::sme2::ukl_sme2_sort_u64_blocks_16x8(src.as_ptr(), dst.as_mut_ptr(), num_blocks) };
        return true;
    }
    #[cfg(target_arch = "x86_64")]
    if crate::x86::avx512() {
        #[target_feature(enable = "avx512f")]
        unsafe fn avx512_sort_blocks(src: &[u64], dst: &mut [u64], num_blocks: usize) {
            use core::arch::x86_64::*;
            const NET: [(usize, usize); 63] = [
                (0,1),(2,3),(4,5),(6,7),(8,9),(10,11),(12,13),(14,15),
                (0,2),(1,3),(4,6),(5,7),(8,10),(9,11),(12,14),(13,15),
                (1,2),(5,6),(9,10),(13,14),
                (0,4),(1,5),(2,6),(3,7),(8,12),(9,13),(10,14),(11,15),
                (2,4),(3,5),(10,12),(11,13),
                (1,2),(3,4),(5,6),(9,10),(11,12),(13,14),
                (0,8),(1,9),(2,10),(3,11),(4,12),(5,13),(6,14),(7,15),
                (4,8),(5,9),(6,10),(7,11),
                (2,4),(3,5),(6,8),(7,9),(10,12),(11,13),
                (1,2),(3,4),(5,6),(7,8),(9,10),(11,12),(13,14),
            ];
            unsafe {
                for blk in 0..num_blocks {
                    let s = src.as_ptr().add(blk * 128);
                    let d = dst.as_mut_ptr().add(blk * 128);
                    let mut v = [_mm512_setzero_si512(); 16];
                    for r in 0..16 {
                        v[r] = _mm512_loadu_si512(s.add(r * 8).cast());
                    }
                    for &(i, j) in &NET {
                        let (x, y) = (v[i], v[j]);
                        v[i] = _mm512_min_epu64(x, y);
                        v[j] = _mm512_max_epu64(x, y);
                    }
                    let mut tmp = [0u64; 8];
                    for r in 0..16 {
                        _mm512_storeu_si512(tmp.as_mut_ptr().cast(), v[r]);
                        for l in 0..8 {
                            *d.add(l * 16 + r) = tmp[l];
                        }
                    }
                }
            }
        }
        unsafe { avx512_sort_blocks(src, dst, num_blocks) };
        return true;
    }
    let _ = (src, dst, num_blocks);
    false
}

/// Bit-width-aware fused-histogram 11-bit LSD radix sort for packed unsigned `u64` keys
/// (`setfix::runs::sort_one_value` and `sort_narrow`).
///
/// - Checks monotonic/nearly-sorted runs in one linear pass (0 descents → returns immediately;
///   nearly-sorted runs with `< n/32` descents → delegates to `sort_unstable` / driftsort).
/// - For general unsorted keys with `n >= 2048`, computes all active 11-bit histograms in ONE
///   fused pass, skips any constant digit position in O(1), and scatters into `scratch`
///   (`scratch.len() >= keys.len()`, zero memset overhead via `MaybeUninit`).
/// - Returns `true` if sorted by fast path (presorted or radix), `false` if caller should run
///   its comparison sort (`n < 2048` or nearly-sorted run).
pub fn try_radix_sort_u64_bits(keys: &mut [u64], scratch: &mut [core::mem::MaybeUninit<u64>], total_bits: u32) -> bool {
    let n = keys.len();
    if n < 2 {
        return true;
    }
    // Single pass: check for already-sorted / nearly-sorted runs before allocating/histogramming.
    let mut descents = 0usize;
    let mut prev = keys[0];
    for &k in &keys[1..] {
        descents += usize::from(k < prev);
        prev = k;
    }
    if descents == 0 {
        return true;
    }
    if n < 2048 || descents * 32 < n || scratch.len() < n {
        return false;
    }
    const RADIX_BITS: u32 = 11;
    const RADIX: usize = 1 << RADIX_BITS;
    const MASK: u64 = (RADIX - 1) as u64;
    let passes = total_bits.clamp(1, 64).div_ceil(RADIX_BITS) as usize;
    let mut hists = [[0u32; RADIX]; 6];
    let first = keys[0];
    // Fused single-read histogram pass for all active 11-bit digits (4x unrolled for ILP).
    match passes {
        1 => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
            }
        }
        2 => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
                hists[1][((k >> 11) & MASK) as usize] += 1;
            }
        }
        3 => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
                hists[1][((k >> 11) & MASK) as usize] += 1;
                hists[2][((k >> 22) & MASK) as usize] += 1;
            }
        }
        4 => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
                hists[1][((k >> 11) & MASK) as usize] += 1;
                hists[2][((k >> 22) & MASK) as usize] += 1;
                hists[3][((k >> 33) & MASK) as usize] += 1;
            }
        }
        5 => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
                hists[1][((k >> 11) & MASK) as usize] += 1;
                hists[2][((k >> 22) & MASK) as usize] += 1;
                hists[3][((k >> 33) & MASK) as usize] += 1;
                hists[4][((k >> 44) & MASK) as usize] += 1;
            }
        }
        _ => {
            for &k in keys.iter() {
                hists[0][(k & MASK) as usize] += 1;
                hists[1][((k >> 11) & MASK) as usize] += 1;
                hists[2][((k >> 22) & MASK) as usize] += 1;
                hists[3][((k >> 33) & MASK) as usize] += 1;
                hists[4][((k >> 44) & MASK) as usize] += 1;
                hists[5][((k >> 55) & MASK) as usize] += 1;
            }
        }
    }

    let mut active = [0u32; 6];
    let mut n_active = 0usize;
    for (p, hist) in hists.iter_mut().enumerate().take(passes) {
        let shift = (p as u32) * RADIX_BITS;
        let first_d = ((first >> shift) & MASK) as usize;
        if hist[first_d] as usize == n {
            continue;
        }
        // Exclusive prefix sum in place.
        let mut sum = 0u32;
        for c in hist.iter_mut() {
            let v = *c;
            *c = sum;
            sum = sum.wrapping_add(v);
        }
        active[n_active] = p as u32;
        n_active += 1;
    }
    if n_active == 0 {
        return true;
    }

    // First active pass: keys -> scratch (initializes all `n` slots of `scratch`).
    let p0 = active[0] as usize;
    let s0 = active[0] * RADIX_BITS;
    {
        let off = &mut hists[p0];
        let dst_ptr = scratch.as_mut_ptr().cast::<u64>();
        for &k in keys.iter() {
            let d = ((k >> s0) & MASK) as usize;
            let pos = off[d] as usize;
            off[d] = (pos + 1) as u32;
            // SAFETY: prefix sum guarantees `pos < n` and every `0..n` is written exactly once.
            unsafe { dst_ptr.add(pos).write(k) };
        }
    }
    // SAFETY: all `n` elements of `scratch[..n]` were just initialized.
    let buf: &mut [u64] = unsafe { core::slice::from_raw_parts_mut(scratch.as_mut_ptr().cast::<u64>(), n) };
    let mut in_buf = true;
    for &pa in &active[1..n_active] {
        let p = pa as usize;
        let shift = pa * RADIX_BITS;
        let off = &mut hists[p];
        if in_buf {
            let dst_ptr = keys.as_mut_ptr();
            for &k in buf.iter() {
                let d = ((k >> shift) & MASK) as usize;
                let pos = off[d] as usize;
                off[d] = (pos + 1) as u32;
                unsafe { dst_ptr.add(pos).write(k) };
            }
        } else {
            let dst_ptr = buf.as_mut_ptr();
            for &k in keys.iter() {
                let d = ((k >> shift) & MASK) as usize;
                let pos = off[d] as usize;
                off[d] = (pos + 1) as u32;
                unsafe { dst_ptr.add(pos).write(k) };
            }
        }
        in_buf = !in_buf;
    }
    if in_buf {
        keys.copy_from_slice(buf);
    }
    true
}

/// Bit-width-aware fused-histogram 8-bit LSD radix sort for packed 128-bit keys `[hi, lo]`
/// (`setfix::runs::sort_wide`). Skips constant bytes in O(1) and returns immediately on presorted input.
pub fn try_radix_sort_u128_bits(
    keys: &mut [[u64; 2]],
    scratch: &mut [core::mem::MaybeUninit<[u64; 2]>],
    total_bits: u32,
) -> bool {
    let n = keys.len();
    if n < 2 {
        return true;
    }
    let mut descents = 0usize;
    let mut prev = keys[0];
    for &k in &keys[1..] {
        descents += usize::from(k < prev);
        prev = k;
    }
    if descents == 0 {
        return true;
    }
    if n < 2048 || descents * 32 < n || scratch.len() < n {
        return false;
    }
    let bytes = total_bits.clamp(1, 128).div_ceil(8) as usize;
    let mut hists = [[0u32; 256]; 16];
    let first = keys[0];
    for &k in keys.iter() {
        let lo = k[1];
        let hi = k[0];
        let lo_bytes = bytes.min(8);
        for p in 0..lo_bytes {
            hists[p][((lo >> (p * 8)) & 0xff) as usize] += 1;
        }
        for p in 8..bytes {
            hists[p][((hi >> ((p - 8) * 8)) & 0xff) as usize] += 1;
        }
    }
    let mut active = [0u8; 16];
    let mut n_active = 0usize;
    for (p, hist) in hists.iter_mut().enumerate().take(bytes) {
        let first_d = if p < 8 {
            ((first[1] >> (p * 8)) & 0xff) as usize
        } else {
            ((first[0] >> ((p - 8) * 8)) & 0xff) as usize
        };
        if hist[first_d] as usize == n {
            continue;
        }
        let mut sum = 0u32;
        for c in hist.iter_mut() {
            let v = *c;
            *c = sum;
            sum = sum.wrapping_add(v);
        }
        active[n_active] = p as u8;
        n_active += 1;
    }
    if n_active == 0 {
        return true;
    }

    let scatter = |src: &[[u64; 2]], dst_ptr: *mut [u64; 2], p: usize, off: &mut [u32; 256]| {
        if p < 8 {
            let sh = p * 8;
            for &k in src {
                let d = ((k[1] >> sh) & 0xff) as usize;
                let pos = off[d] as usize;
                off[d] = (pos + 1) as u32;
                unsafe { dst_ptr.add(pos).write(k) };
            }
        } else {
            let sh = (p - 8) * 8;
            for &k in src {
                let d = ((k[0] >> sh) & 0xff) as usize;
                let pos = off[d] as usize;
                off[d] = (pos + 1) as u32;
                unsafe { dst_ptr.add(pos).write(k) };
            }
        }
    };

    let p0 = active[0] as usize;
    scatter(keys, scratch.as_mut_ptr().cast::<[u64; 2]>(), p0, &mut hists[p0]);
    // SAFETY: all `n` elements of `scratch[..n]` were just initialized.
    let buf: &mut [[u64; 2]] = unsafe { core::slice::from_raw_parts_mut(scratch.as_mut_ptr().cast::<[u64; 2]>(), n) };
    let mut in_buf = true;
    for &pa in &active[1..n_active] {
        let p = pa as usize;
        if in_buf {
            scatter(buf, keys.as_mut_ptr(), p, &mut hists[p]);
        } else {
            scatter(keys, buf.as_mut_ptr(), p, &mut hists[p]);
        }
        in_buf = !in_buf;
    }
    if in_buf {
        keys.copy_from_slice(buf);
    }
    true
}

// ============================================================================
// Generic promoted SIMD primitives (prefix_xor_u64, first_byte_eq_or_ne, unpack_bits_i64)
// ============================================================================

/// Inclusive prefix XOR of `w`'s 64 bits: bit `i` of the result is the XOR of `w`'s bits `0..=i`
/// (carry-less multiply by `!0u64`). Uses ARM64 PMULL (`vmull_p64`), x86-64 `pclmulqdq`
/// (compile-time or runtime), or 6 portable shift-XOR rounds.
#[inline]
pub fn prefix_xor_u64(w: u64) -> u64 {
    #[cfg(all(target_arch = "aarch64", target_feature = "aes"))]
    {
        // SAFETY: `aes` (PMULL) is enabled for this target.
        return unsafe { core::arch::aarch64::vmull_p64(w, u64::MAX) as u64 };
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "pclmulqdq"))]
    {
        use core::arch::x86_64::*;
        // SAFETY: `pclmulqdq` is enabled for this target.
        return unsafe { _mm_cvtsi128_si64(_mm_clmulepi64_si128::<0>(_mm_cvtsi64_si128(w as i64), _mm_set1_epi8(-1))) as u64 };
    }
    #[cfg(all(target_arch = "x86_64", not(target_feature = "pclmulqdq")))]
    {
        if crate::x86::pclmulqdq() {
            #[target_feature(enable = "pclmulqdq")]
            unsafe fn clmul(w: u64) -> u64 {
                use core::arch::x86_64::*;
                unsafe { _mm_cvtsi128_si64(_mm_clmulepi64_si128::<0>(_mm_cvtsi64_si128(w as i64), _mm_set1_epi8(-1))) as u64 }
            }
            // SAFETY: runtime feature check succeeded above.
            return unsafe { clmul(w) };
        }
    }
    #[allow(unreachable_code)]
    {
        let mut x = w;
        x ^= x << 1;
        x ^= x << 2;
        x ^= x << 4;
        x ^= x << 8;
        x ^= x << 16;
        x ^= x << 32;
        x
    }
}

/// First offset in `haystack` where `(haystack[i] == p) == eq`, or `haystack.len()` if none.
/// Dispatches to AVX-512BW (64 B), AVX2 (32 B), NEON (16 B), or portable 8-byte SWAR.
#[inline]
pub fn first_byte_eq_or_ne(haystack: &[u8], p: u8, eq: bool) -> usize {
    let to = haystack.len();
    let mut at = 0usize;
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::*;
        // SAFETY: NEON is mandatory on aarch64; `at + 16 <= to == haystack.len()`.
        unsafe {
            let needle = vdupq_n_u8(p);
            while at + 16 <= to {
                let v = vld1q_u8(haystack.as_ptr().add(at));
                let cmp = vceqq_u8(v, needle);
                let res = if eq { cmp } else { vmvnq_u8(cmp) };
                let bits = vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(res))));
                if bits != 0 {
                    return at + (bits.trailing_zeros() >> 2) as usize;
                }
                at += 16;
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if to - at >= 64 && crate::x86::avx512() {
            #[target_feature(enable = "avx512f,avx512bw")]
            unsafe fn find_avx512(s: &[u8], mut at: usize, to: usize, p: u8, eq: bool) -> (usize, bool) {
                use core::arch::x86_64::*;
                unsafe {
                    let needle = _mm512_set1_epi8(p as i8);
                    while at + 64 <= to {
                        let v = _mm512_loadu_si512(s.as_ptr().add(at).cast());
                        let m = _mm512_cmpeq_epi8_mask(v, needle);
                        let hit = if eq { m } else { !m };
                        if hit != 0 {
                            return (at + hit.trailing_zeros() as usize, true);
                        }
                        at += 64;
                    }
                    (at, false)
                }
            }
            let (pos, found) = unsafe { find_avx512(haystack, at, to, p, eq) };
            if found {
                return pos;
            }
            at = pos;
        }
        if to - at >= 32 && crate::x86::avx2() {
            #[target_feature(enable = "avx2")]
            unsafe fn find_avx2(s: &[u8], mut at: usize, to: usize, p: u8, eq: bool) -> (usize, bool) {
                use core::arch::x86_64::*;
                unsafe {
                    let needle = _mm256_set1_epi8(p as i8);
                    while at + 32 <= to {
                        let v = _mm256_loadu_si256(s.as_ptr().add(at).cast());
                        let m = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, needle)) as u32;
                        let hit = if eq { m } else { !m };
                        if hit != 0 {
                            return (at + hit.trailing_zeros() as usize, true);
                        }
                        at += 32;
                    }
                    (at, false)
                }
            }
            let (pos, found) = unsafe { find_avx2(haystack, at, to, p, eq) };
            if found {
                return pos;
            }
            at = pos;
        }
    }
    let pad = if eq { !p } else { p };
    while at < to {
        let w = if at + 8 <= to {
            u64::from_le_bytes(haystack[at..at + 8].try_into().expect("eight bytes"))
        } else {
            let mut b = [pad; 8];
            b[..to - at].copy_from_slice(&haystack[at..to]);
            u64::from_le_bytes(b)
        };
        let x = w ^ (u64::from(p) * 0x0101_0101_0101_0101);
        let eq_mask = x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080;
        let m = if eq { eq_mask } else { !eq_mask & 0x8080_8080_8080_8080 };
        if m != 0 {
            return (at + (m.trailing_zeros() / 8) as usize).min(to);
        }
        at += 8;
    }
    to
}

/// SIMD-accelerated bit-packed `IntCol` decoder (`words` must have at least one trailing spare word):
/// unpacks `out.len()` consecutive `bits`-wide values starting at bit offset `bit`, adds `base`,
/// and writes to `out`. Dispatches across NEON, runtime AVX-512F, runtime AVX2, unaligned 1..=57-bit
/// fast paths, and portable two-word fallback.
#[inline]
pub fn unpack_bits_i64(words: &[u64], bit: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
    let n = out.len();
    if n == 0 {
        return;
    }
    if bits == 0 {
        out.fill(base);
        return;
    }

    #[cfg(target_endian = "little")]
    {
        let bp = words.as_ptr().cast::<u8>();
        let mut i = 0usize;
        let mut bpos = bit;

        // 1. Byte-aligned fast paths (bits = 8, 16, 32, 64 when bit & 7 == 0).
        if (bpos & 7) == 0 && matches!(bits, 8 | 16 | 32 | 64) {
            #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
            let p = unsafe { bp.add(bpos >> 3) };
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use core::arch::aarch64::*;
                let vb = vdupq_n_s64(base);
                let op = out.as_mut_ptr();
                match bits {
                    8 => {
                        while i + 8 <= n {
                            let u8s = vld1_u8(p.add(i));
                            let u16s = vmovl_u8(u8s);
                            let u32_lo = vmovl_u16(vget_low_u16(u16s));
                            let u32_hi = vmovl_u16(vget_high_u16(u16s));
                            vst1q_s64(op.add(i), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_lo))), vb));
                            vst1q_s64(op.add(i + 2), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_lo)), vb));
                            vst1q_s64(op.add(i + 4), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_hi))), vb));
                            vst1q_s64(op.add(i + 6), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_hi)), vb));
                            i += 8;
                        }
                        while i < n {
                            *op.add(i) = base.wrapping_add(i64::from(*p.add(i)));
                            i += 1;
                        }
                        return;
                    }
                    16 => {
                        while i + 8 <= n {
                            let u16s = vld1q_u16(p.add(i * 2).cast());
                            let u32_lo = vmovl_u16(vget_low_u16(u16s));
                            let u32_hi = vmovl_u16(vget_high_u16(u16s));
                            vst1q_s64(op.add(i), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_lo))), vb));
                            vst1q_s64(op.add(i + 2), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_lo)), vb));
                            vst1q_s64(op.add(i + 4), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_hi))), vb));
                            vst1q_s64(op.add(i + 6), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_hi)), vb));
                            i += 8;
                        }
                        while i < n {
                            *op.add(i) = base.wrapping_add(i64::from((p.add(i * 2) as *const u16).read_unaligned()));
                            i += 1;
                        }
                        return;
                    }
                    32 => {
                        while i + 8 <= n {
                            let u32_lo = vld1q_u32(p.add(i * 4).cast());
                            let u32_hi = vld1q_u32(p.add((i + 4) * 4).cast());
                            vst1q_s64(op.add(i), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_lo))), vb));
                            vst1q_s64(op.add(i + 2), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_lo)), vb));
                            vst1q_s64(op.add(i + 4), vaddq_s64(vreinterpretq_s64_u64(vmovl_u32(vget_low_u32(u32_hi))), vb));
                            vst1q_s64(op.add(i + 6), vaddq_s64(vreinterpretq_s64_u64(vmovl_high_u32(u32_hi)), vb));
                            i += 8;
                        }
                        while i < n {
                            *op.add(i) = base.wrapping_add(i64::from((p.add(i * 4) as *const u32).read_unaligned()));
                            i += 1;
                        }
                        return;
                    }
                    64 => {
                        while i + 4 <= n {
                            let a0 = vld1q_s64(p.add(i * 8).cast());
                            let a1 = vld1q_s64(p.add((i + 2) * 8).cast());
                            vst1q_s64(op.add(i), vaddq_s64(a0, vb));
                            vst1q_s64(op.add(i + 2), vaddq_s64(a1, vb));
                            i += 4;
                        }
                        while i < n {
                            *op.add(i) = base.wrapping_add((p.add(i * 8) as *const i64).read_unaligned());
                            i += 1;
                        }
                        return;
                    }
                    _ => {}
                }
            }
            #[cfg(target_arch = "x86_64")]
            {
                if n >= 8 && crate::x86::avx512() {
                    #[target_feature(enable = "avx512f")]
                    unsafe fn avx512_aligned(p: *const u8, bits: u32, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let vb = _mm512_set1_epi64(base);
                        let mut i = 0usize;
                        unsafe {
                            match bits {
                                8 => {
                                    while i + 8 <= n {
                                        let v = _mm_loadl_epi64(p.add(i).cast());
                                        _mm512_storeu_si512(op.add(i).cast(), _mm512_add_epi64(_mm512_cvtepu8_epi64(v), vb));
                                        i += 8;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from(*p.add(i))); i += 1; }
                                }
                                16 => {
                                    while i + 8 <= n {
                                        let v = _mm_loadu_si128(p.add(i * 2).cast());
                                        _mm512_storeu_si512(op.add(i).cast(), _mm512_add_epi64(_mm512_cvtepu16_epi64(v), vb));
                                        i += 8;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from((p.add(i * 2) as *const u16).read_unaligned())); i += 1; }
                                }
                                32 => {
                                    while i + 8 <= n {
                                        let v = _mm256_loadu_si256(p.add(i * 4).cast());
                                        _mm512_storeu_si512(op.add(i).cast(), _mm512_add_epi64(_mm512_cvtepu32_epi64(v), vb));
                                        i += 8;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from((p.add(i * 4) as *const u32).read_unaligned())); i += 1; }
                                }
                                _ => {
                                    while i + 8 <= n {
                                        let v = _mm512_loadu_si512(p.add(i * 8).cast());
                                        _mm512_storeu_si512(op.add(i).cast(), _mm512_add_epi64(v, vb));
                                        i += 8;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add((p.add(i * 8) as *const i64).read_unaligned()); i += 1; }
                                }
                            }
                        }
                    }
                    unsafe { avx512_aligned(p, bits, base, out) };
                    return;
                }
                if n >= 4 && crate::x86::avx2() {
                    #[target_feature(enable = "avx2")]
                    unsafe fn avx2_aligned(p: *const u8, bits: u32, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let vb = _mm256_set1_epi64x(base);
                        let mut i = 0usize;
                        unsafe {
                            match bits {
                                8 => {
                                    while i + 4 <= n {
                                        let v = _mm_cvtsi32_si128((p.add(i) as *const i32).read_unaligned());
                                        _mm256_storeu_si256(op.add(i).cast(), _mm256_add_epi64(_mm256_cvtepu8_epi64(v), vb));
                                        i += 4;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from(*p.add(i))); i += 1; }
                                }
                                16 => {
                                    while i + 4 <= n {
                                        let v = _mm_loadl_epi64(p.add(i * 2).cast());
                                        _mm256_storeu_si256(op.add(i).cast(), _mm256_add_epi64(_mm256_cvtepu16_epi64(v), vb));
                                        i += 4;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from((p.add(i * 2) as *const u16).read_unaligned())); i += 1; }
                                }
                                32 => {
                                    while i + 4 <= n {
                                        let v = _mm_loadu_si128(p.add(i * 4).cast());
                                        _mm256_storeu_si256(op.add(i).cast(), _mm256_add_epi64(_mm256_cvtepu32_epi64(v), vb));
                                        i += 4;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add(i64::from((p.add(i * 4) as *const u32).read_unaligned())); i += 1; }
                                }
                                _ => {
                                    while i + 4 <= n {
                                        let v = _mm256_loadu_si256(p.add(i * 8).cast());
                                        _mm256_storeu_si256(op.add(i).cast(), _mm256_add_epi64(v, vb));
                                        i += 4;
                                    }
                                    while i < n { *op.add(i) = base.wrapping_add((p.add(i * 8) as *const i64).read_unaligned()); i += 1; }
                                }
                            }
                        }
                    }
                    unsafe { avx2_aligned(p, bits, base, out) };
                    return;
                }
            }
        }

        // 2. Arbitrary packed bit widths `1..=14`: 4 consecutive values fit in 1 unaligned `u64` load.
        if bits <= 14 {
            #[cfg(target_arch = "aarch64")]
            unsafe {
                let bstep = bits as usize;
                use core::arch::aarch64::*;
                let op = out.as_mut_ptr();
                let vmask = vdupq_n_u64(mask);
                let vbase = vdupq_n_s64(base);
                let sh01 = vld1q_s64([0i64, -(bits as i64)].as_ptr());
                let sh23 = vld1q_s64([-2i64 * (bits as i64), -3i64 * (bits as i64)].as_ptr());
                while i + 4 <= n {
                    let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                    let vr = vdupq_n_u64(raw);
                    let lo = vandq_u64(vshlq_u64(vr, sh01), vmask);
                    let hi = vandq_u64(vshlq_u64(vr, sh23), vmask);
                    vst1q_s64(op.add(i), vaddq_s64(vreinterpretq_s64_u64(lo), vbase));
                    vst1q_s64(op.add(i + 2), vaddq_s64(vreinterpretq_s64_u64(hi), vbase));
                    bpos += 4 * bstep;
                    i += 4;
                }
                while i < n {
                    let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                    *op.add(i) = base.wrapping_add((raw & mask) as i64);
                    bpos += bstep;
                    i += 1;
                }
                return;
            }
            #[cfg(target_arch = "x86_64")]
            {
                if n >= 8 && crate::x86::avx512() {
                    #[target_feature(enable = "avx512f")]
                    unsafe fn avx512_p14(bp: *const u8, mut bpos: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let bstep = bits as usize;
                        let sh = _mm512_set_epi64(
                            3 * bits as i64, 2 * bits as i64, bits as i64, 0,
                            3 * bits as i64, 2 * bits as i64, bits as i64, 0,
                        );
                        let vmask = _mm512_set1_epi64(mask as i64);
                        let vbase = _mm512_set1_epi64(base);
                        let mut i = 0usize;
                        unsafe {
                            while i + 8 <= n {
                                let r0 = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                let b1 = bpos + 4 * bstep;
                                let r1 = (bp.add(b1 >> 3) as *const u64).read_unaligned() >> (b1 & 7);
                                let v = _mm512_inserti64x4::<1>(
                                    _mm512_castsi256_si512(_mm256_set1_epi64x(r0 as i64)),
                                    _mm256_set1_epi64x(r1 as i64),
                                );
                                let res = _mm512_add_epi64(_mm512_and_si512(_mm512_srlv_epi64(v, sh), vmask), vbase);
                                _mm512_storeu_si512(op.add(i).cast(), res);
                                bpos += 8 * bstep;
                                i += 8;
                            }
                            while i < n {
                                let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                *op.add(i) = base.wrapping_add((raw & mask) as i64);
                                bpos += bstep;
                                i += 1;
                            }
                        }
                    }
                    unsafe { avx512_p14(bp, bpos, bits, mask, base, out) };
                    return;
                }
                if n >= 4 && crate::x86::avx2() {
                    #[target_feature(enable = "avx2")]
                    unsafe fn avx2_p14(bp: *const u8, mut bpos: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let bstep = bits as usize;
                        let sh = _mm256_set_epi64x(3 * bits as i64, 2 * bits as i64, bits as i64, 0);
                        let vmask = _mm256_set1_epi64x(mask as i64);
                        let vbase = _mm256_set1_epi64x(base);
                        let mut i = 0usize;
                        unsafe {
                            while i + 4 <= n {
                                let r0 = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                let v = _mm256_set1_epi64x(r0 as i64);
                                let res = _mm256_add_epi64(_mm256_and_si256(_mm256_srlv_epi64(v, sh), vmask), vbase);
                                _mm256_storeu_si256(op.add(i).cast(), res);
                                bpos += 4 * bstep;
                                i += 4;
                            }
                            while i < n {
                                let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                *op.add(i) = base.wrapping_add((raw & mask) as i64);
                                bpos += bstep;
                                i += 1;
                            }
                        }
                    }
                    unsafe { avx2_p14(bp, bpos, bits, mask, base, out) };
                    return;
                }
            }
        }

        // 3. Arbitrary packed bit widths `15..=28`: 2 consecutive values fit in 1 unaligned `u64` load.
        if bits <= 28 {
            #[cfg(target_arch = "aarch64")]
            unsafe {
                let bstep = bits as usize;
                use core::arch::aarch64::*;
                let op = out.as_mut_ptr();
                let vmask = vdupq_n_u64(mask);
                let vbase = vdupq_n_s64(base);
                let sh01 = vld1q_s64([0i64, -(bits as i64)].as_ptr());
                while i + 4 <= n {
                    let r0 = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                    let b1 = bpos + 2 * bstep;
                    let r1 = (bp.add(b1 >> 3) as *const u64).read_unaligned() >> (b1 & 7);
                    let v0 = vandq_u64(vshlq_u64(vdupq_n_u64(r0), sh01), vmask);
                    let v1 = vandq_u64(vshlq_u64(vdupq_n_u64(r1), sh01), vmask);
                    vst1q_s64(op.add(i), vaddq_s64(vreinterpretq_s64_u64(v0), vbase));
                    vst1q_s64(op.add(i + 2), vaddq_s64(vreinterpretq_s64_u64(v1), vbase));
                    bpos += 4 * bstep;
                    i += 4;
                }
                while i < n {
                    let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                    *op.add(i) = base.wrapping_add((raw & mask) as i64);
                    bpos += bstep;
                    i += 1;
                }
                return;
            }
            #[cfg(target_arch = "x86_64")]
            {
                if n >= 8 && crate::x86::avx512() {
                    #[target_feature(enable = "avx512f")]
                    unsafe fn avx512_p28(bp: *const u8, mut bpos: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let bstep = bits as usize;
                        let sh = _mm512_set_epi64(bits as i64, 0, bits as i64, 0, bits as i64, 0, bits as i64, 0);
                        let vmask = _mm512_set1_epi64(mask as i64);
                        let vbase = _mm512_set1_epi64(base);
                        let mut i = 0usize;
                        unsafe {
                            while i + 8 <= n {
                                let r0 = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                let b1 = bpos + 2 * bstep;
                                let r1 = (bp.add(b1 >> 3) as *const u64).read_unaligned() >> (b1 & 7);
                                let b2 = bpos + 4 * bstep;
                                let r2 = (bp.add(b2 >> 3) as *const u64).read_unaligned() >> (b2 & 7);
                                let b3 = bpos + 6 * bstep;
                                let r3 = (bp.add(b3 >> 3) as *const u64).read_unaligned() >> (b3 & 7);
                                let v = _mm512_set_epi64(r3 as i64, r3 as i64, r2 as i64, r2 as i64, r1 as i64, r1 as i64, r0 as i64, r0 as i64);
                                let res = _mm512_add_epi64(_mm512_and_si512(_mm512_srlv_epi64(v, sh), vmask), vbase);
                                _mm512_storeu_si512(op.add(i).cast(), res);
                                bpos += 8 * bstep;
                                i += 8;
                            }
                            while i < n {
                                let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                *op.add(i) = base.wrapping_add((raw & mask) as i64);
                                bpos += bstep;
                                i += 1;
                            }
                        }
                    }
                    unsafe { avx512_p28(bp, bpos, bits, mask, base, out) };
                    return;
                }
                if n >= 4 && crate::x86::avx2() {
                    #[target_feature(enable = "avx2")]
                    unsafe fn avx2_p28(bp: *const u8, mut bpos: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
                        use core::arch::x86_64::*;
                        let n = out.len();
                        let op = out.as_mut_ptr();
                        let bstep = bits as usize;
                        let sh = _mm256_set_epi64x(bits as i64, 0, bits as i64, 0);
                        let vmask = _mm256_set1_epi64x(mask as i64);
                        let vbase = _mm256_set1_epi64x(base);
                        let mut i = 0usize;
                        unsafe {
                            while i + 4 <= n {
                                let r0 = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                let b1 = bpos + 2 * bstep;
                                let r1 = (bp.add(b1 >> 3) as *const u64).read_unaligned() >> (b1 & 7);
                                let v = _mm256_set_epi64x(r1 as i64, r1 as i64, r0 as i64, r0 as i64);
                                let res = _mm256_add_epi64(_mm256_and_si256(_mm256_srlv_epi64(v, sh), vmask), vbase);
                                _mm256_storeu_si256(op.add(i).cast(), res);
                                bpos += 4 * bstep;
                                i += 4;
                            }
                            while i < n {
                                let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                                *op.add(i) = base.wrapping_add((raw & mask) as i64);
                                bpos += bstep;
                                i += 1;
                            }
                        }
                    }
                    unsafe { avx2_p28(bp, bpos, bits, mask, base, out) };
                    return;
                }
            }
        }

        // 4. `bits <= 57`: single unaligned `u64` load per value (zero cross-word merge).
        if bits <= 57 {
            let bstep = bits as usize;
            let op = out.as_mut_ptr();
            unsafe {
                while i < n {
                    let raw = (bp.add(bpos >> 3) as *const u64).read_unaligned() >> (bpos & 7);
                    *op.add(i) = base.wrapping_add((raw & mask) as i64);
                    bpos += bstep;
                    i += 1;
                }
            }
            return;
        }
    }

    let mut bit = bit;
    for o in out.iter_mut() {
        let (w, sh) = (bit >> 6, (bit & 63) as u32);
        debug_assert!(w + 1 < words.len());
        // SAFETY: callers provide a spare trailing word.
        let (a, b) = unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) };
        let v = if sh == 0 { a } else { (a >> sh) | (b << (64 - sh)) };
        *o = base.wrapping_add((v & mask) as i64);
        bit += bits as usize;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::time::Instant;
    use std::vec;
    use std::vec::Vec;

    #[test]
    fn p4_streaming_vec_ops_match_scalar() {
        let wb = wide_backend();
        std::eprintln!("active wide_ops backend: {wb:?}");
        for &n in &[0usize, 1, 3, 4, 7, 15, 16, 17, 31, 32, 33, 63, 64, 65, 257, 1025] {
            let src_u32: Vec<u32> = (0..n).map(|i| (i as u32).wrapping_mul(0x9E37_79B9).rotate_left((i % 31) as u32) ^ 0xA5A5_5A5A).collect();
            let mut got = vec![0u32; n];
            let mut want = vec![0u32; n];
            popcnt_u32(&mut got, &src_u32);
            scalar::popcnt_u32(&mut want, &src_u32);
            assert_eq!(got, want, "{wb:?} popcnt_u32 n={n}");

            let src_u64: Vec<u64> = (0..n).map(|i| (i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9).rotate_right((i % 61) as u32)).collect();
            assert_eq!(popcnt_sum_u64(&src_u64), scalar::popcnt_sum_u64(&src_u64), "{wb:?} popcnt_sum_u64 n={n}");

            prefix_sum_u32(&mut got, &src_u32);
            scalar::prefix_sum_u32(&mut want, &src_u32);
            assert_eq!(got, want, "{wb:?} prefix_sum_u32 n={n}");

            let bytes: Vec<u8> = (0..n).map(|i| ((i * 37 + 11) % 251) as u8).collect();
            for needle in [0u8, 11, 48, 250, 255] {
                assert_eq!(count_eq_u8(&bytes, needle), scalar::count_eq_u8(&bytes, needle), "{wb:?} count_eq_u8 n={n} needle={needle}");
            }

            let af: Vec<f32> = (0..n).map(|i| ((i % 19) as f32 - 9.0) * 0.25).collect();
            let bf: Vec<f32> = (0..n).map(|i| ((i % 17) as f32 - 8.0) * 0.5).collect();
            let cf: Vec<f32> = (0..n).map(|i| ((i % 13) as f32 - 6.0) * 0.125).collect();
            let mut got_f = vec![0.0f32; n];
            let mut want_f = vec![0.0f32; n];
            fma_f32(&mut got_f, &af, &bf, &cf);
            scalar::fma_f32(&mut want_f, &af, &bf, &cf);
            for i in 0..n {
                assert!((got_f[i] - want_f[i]).abs() <= 1e-5, "{wb:?} fma_f32 n={n} [{i}]: got={} want={}", got_f[i], want_f[i]);
            }

            let b_u32: Vec<u32> = (0..n).map(|i| (i as u32).wrapping_mul(0x85EB_CA6B)).collect();
            let c_u32: Vec<u32> = (0..n).map(|i| (i as u32).wrapping_mul(0xC2B2_AE35)).collect();
            eor3_u32(&mut got, &src_u32, &b_u32, &c_u32);
            scalar::eor3_u32(&mut want, &src_u32, &b_u32, &c_u32);
            assert_eq!(got, want, "{wb:?} eor3_u32 n={n}");
        }
    }

    #[test]
    fn p5_transpose_and_aos_soa_match_scalar() {
        let wb = wide_backend();
        for (src_stride, dst_stride) in [(16usize, 16usize), (20, 24), (32, 16)] {
            // Exercise all 32 bits including bit 31 (sign bit) to verify bit-exact raw transpose.
            let src: Vec<u32> = (0..16 * src_stride)
                .map(|i| (i as u32).wrapping_mul(0x9E37_79B9).wrapping_add(3) ^ if i % 2 == 0 { 0x8000_0000 } else { 0 })
                .collect();
            let mut got = vec![0xDEAD_BEEFu32; 16 * dst_stride];
            let mut want = got.clone();
            transpose_16x16_u32(&mut got, dst_stride, &src, src_stride);
            scalar::transpose_16x16_u32(&mut want, dst_stride, &src, src_stride);
            assert_eq!(got, want, "{wb:?} transpose_16x16_u32 stride=({src_stride},{dst_stride})");
        }

        for (src_stride, dst_stride) in [(64usize, 64usize), (72, 80)] {
            let src: Vec<u8> = (0..64 * src_stride).map(|i| ((i * 29 + 7) & 0xFF) as u8).collect();
            let mut got = vec![0xAAu8; 64 * dst_stride];
            let mut want = got.clone();
            transpose_64x64_u8(&mut got, dst_stride, &src, src_stride);
            scalar::transpose_64x64_u8(&mut want, dst_stride, &src, src_stride);
            assert_eq!(got, want, "{wb:?} transpose_64x64_u8 stride=({src_stride},{dst_stride})");
        }

        for &n in &[0usize, 1, 4, 15, 16, 17, 65, 259] {
            let aos: Vec<u32> = (0..n * 4).map(|i| (i as u32).wrapping_mul(0x27D4_EB2D)).collect();
            let (mut g0, mut g1, mut g2, mut g3) = (vec![0u32; n], vec![0u32; n], vec![0u32; n], vec![0u32; n]);
            let (mut w0, mut w1, mut w2, mut w3) = (vec![0u32; n], vec![0u32; n], vec![0u32; n], vec![0u32; n]);
            aos4_to_soa4_u32(&mut g0, &mut g1, &mut g2, &mut g3, &aos);
            scalar::aos4_to_soa4_u32(&mut w0, &mut w1, &mut w2, &mut w3, &aos);
            assert_eq!((&g0, &g1, &g2, &g3), (&w0, &w1, &w2, &w3), "{wb:?} aos4_to_soa4 n={n}");

            let mut roundtrip = vec![0u32; n * 4];
            soa4_to_aos4_u32(&mut roundtrip, &g0, &g1, &g2, &g3);
            assert_eq!(roundtrip, aos, "{wb:?} soa4_to_aos4 roundtrip n={n}");
        }
    }

    #[test]
    fn p6_lut_classification_matches_scalar() {
        let wb = wide_backend();
        let lut16: [u8; 16] = [10, 21, 32, 43, 54, 65, 76, 87, 98, 109, 120, 131, 142, 153, 164, 175];
        // Realistic JSON/lexer ASCII class table (whitespace, digits, quotes, braces, delimiters)
        let mut lut128 = [0u8; 128];
        for c in 0..128u8 {
            lut128[c as usize] = match c {
                b' ' | b'\t' | b'\n' | b'\r' => 1,
                b'0'..=b'9' => 2,
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => 3,
                b'"' | b'\'' => 4,
                b'{' | b'}' | b'[' | b']' => 5,
                b':' | b',' | b';' => 6,
                _ => 7,
            };
        }
        for &n in &[0usize, 1, 7, 15, 16, 17, 31, 32, 63, 64, 65, 128, 256, 317] {
            // Cover all 256 possible byte values including >= 128 (non-ASCII UTF-8 bytes must map to 0).
            let src: Vec<u8> = (0..n).map(|i| ((i * 7 + (i >> 3)) & 0xFF) as u8).collect();
            let mut got4 = vec![0u8; n];
            let mut want4 = vec![0u8; n];
            classify_u4(&mut got4, &src, &lut16);
            scalar::classify_u4(&mut want4, &src, &lut16);
            assert_eq!(got4, want4, "{wb:?} classify_u4 n={n}");

            let mut got128 = vec![0xFFu8; n];
            let mut want128 = vec![0xFFu8; n];
            classify_ascii128(&mut got128, &src, &lut128);
            scalar::classify_ascii128(&mut want128, &src, &lut128);
            assert_eq!(got128, want128, "{wb:?} classify_ascii128 n={n}");
        }
    }

    #[test]
    fn p8_parallel_16x16_prefix_scans_match_scalar() {
        let wb = wide_backend();
        for (src_stride, dst_stride) in [(16usize, 16usize), (20, 24)] {
            let src_u32: Vec<u32> = (0..16 * src_stride).map(|i| ((i * 13 + 5) % 1000) as u32).collect();
            let mut got_u = vec![0u32; 16 * dst_stride];
            let mut want_u = vec![0u32; 16 * dst_stride];
            scan16_rows_u32(&mut got_u, dst_stride, &src_u32, src_stride);
            scalar::scan16_rows_u32(&mut want_u, dst_stride, &src_u32, src_stride);
            assert_eq!(got_u, want_u, "{wb:?} scan16_rows_u32 stride=({src_stride},{dst_stride})");

            let src_f32: Vec<f32> = (0..16 * src_stride).map(|i| (((i * 7 + 1) % 15) as f32 - 7.0) * 0.25).collect();
            let mut got_f = vec![0.0f32; 16 * dst_stride];
            let mut want_f = vec![0.0f32; 16 * dst_stride];
            scan16_rows_f32(&mut got_f, dst_stride, &src_f32, src_stride);
            scalar::scan16_rows_f32(&mut want_f, dst_stride, &src_f32, src_stride);
            for r in 0..16 {
                for c in 0..16 {
                    let idx = r * dst_stride + c;
                    assert!((got_f[idx] - want_f[idx]).abs() <= 1e-4, "{wb:?} scan16_rows_f32 [{r},{c}]: got={} want={}", got_f[idx], want_f[idx]);
                }
            }

            let src_i16: Vec<i16> = (0..16 * src_stride).map(|i| (((i * 23 + 3) % 2001) as i32 - 1000) as i16).collect();
            let mut got_i = vec![0i32; 16 * dst_stride];
            let mut want_i = vec![0i32; 16 * dst_stride];
            scan16_rows_i16_to_i32(&mut got_i, dst_stride, &src_i16, src_stride);
            scalar::scan16_rows_i16_to_i32(&mut want_i, dst_stride, &src_i16, src_stride);
            assert_eq!(got_i, want_i, "{wb:?} scan16_rows_i16_to_i32 stride=({src_stride},{dst_stride})");
        }
    }

    #[test]
    fn bench_wide_ops_report() {
        use core::hint::black_box;
        let wb = wide_backend();
        let n_bytes = 256 * 1024usize;
        let n_u32 = 64 * 1024usize;
        let iters = 200usize;

        let src_u32: Vec<u32> = (0..n_u32).map(|i| (i as u32).wrapping_mul(0x9E37_79B9)).collect();
        let mut dst_u32 = vec![0u32; n_u32];
        let src_u8: Vec<u8> = (0..n_bytes).map(|i| ((i * 37 + 13) & 0x7F) as u8).collect();
        let mut dst_u8 = vec![0u8; n_bytes];
        let lut16: [u8; 16] = core::array::from_fn(|i| (i as u8).wrapping_mul(13));
        let lut128: [u8; 128] = core::array::from_fn(|i| ((i * 7 + 1) & 7) as u8);

        // 1. P4: popcnt_u32
        let t0 = Instant::now();
        for _ in 0..iters {
            scalar::popcnt_u32(black_box(&mut dst_u32), black_box(&src_u32));
        }
        let sc_pop = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            popcnt_u32(black_box(&mut dst_u32), black_box(&src_u32));
        }
        let hw_pop = t1.elapsed().as_secs_f64();
        let bytes_pop = (n_u32 * 8 * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P4 popcnt_u32 (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_pop / sc_pop, bytes_pop / hw_pop, sc_pop / hw_pop
        );

        // 2. P4: prefix_sum_u32
        let t0 = Instant::now();
        for _ in 0..iters {
            scalar::prefix_sum_u32(black_box(&mut dst_u32), black_box(&src_u32));
        }
        let sc_ps = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            prefix_sum_u32(black_box(&mut dst_u32), black_box(&src_u32));
        }
        let hw_ps = t1.elapsed().as_secs_f64();
        std::eprintln!(
            "BENCH [{wb:?}] P4 prefix_sum_u32 (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_pop / sc_ps, bytes_pop / hw_ps, sc_ps / hw_ps
        );

        // 3. P4: count_eq_u8
        let t0 = Instant::now();
        let mut s_acc = 0usize;
        for _ in 0..iters {
            s_acc += scalar::count_eq_u8(black_box(&src_u8), 42);
        }
        let sc_eq = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mut h_acc = 0usize;
        for _ in 0..iters {
            h_acc += count_eq_u8(black_box(&src_u8), 42);
        }
        let hw_eq = t1.elapsed().as_secs_f64();
        assert_eq!(s_acc, h_acc);
        let bytes_u8 = (n_bytes * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P4 count_eq_u8 (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_u8 / sc_eq, bytes_u8 / hw_eq, sc_eq / hw_eq
        );

        // 4. P5: batched transpose_16x16_u32 (256 tiles = 256 KB) & transpose_64x64_u8 (64 tiles = 256 KB)
        let n_t16 = 256usize;
        let m16_src: Vec<u32> = (0..n_t16 * 256).map(|i| i as u32).collect();
        let mut m16_dst = vec![0u32; n_t16 * 256];
        let b_iters = 200usize;
        let t0 = Instant::now();
        for _ in 0..b_iters {
            for t in 0..n_t16 {
                scalar::transpose_16x16_u32(black_box(&mut m16_dst[t * 256..(t + 1) * 256]), 16, black_box(&m16_src[t * 256..(t + 1) * 256]), 16);
            }
        }
        let sc_t16 = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..b_iters {
            transpose_16x16_u32_batch(black_box(&mut m16_dst), black_box(&m16_src), n_t16);
        }
        let hw_t16 = t1.elapsed().as_secs_f64();
        let bytes_t16 = (n_t16 * 256 * 8 * b_iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P5 transpose_16x16_u32_batch (256KB x {b_iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_t16 / sc_t16, bytes_t16 / hw_t16, sc_t16 / hw_t16
        );

        let n_t64 = 64usize;
        let m64_src: Vec<u8> = (0..n_t64 * 4096).map(|i| i as u8).collect();
        let mut m64_dst = vec![0u8; n_t64 * 4096];
        let t0 = Instant::now();
        for _ in 0..b_iters {
            for t in 0..n_t64 {
                scalar::transpose_64x64_u8(black_box(&mut m64_dst[t * 4096..(t + 1) * 4096]), 64, black_box(&m64_src[t * 4096..(t + 1) * 4096]), 64);
            }
        }
        let sc_t64 = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..b_iters {
            transpose_64x64_u8_batch(black_box(&mut m64_dst), black_box(&m64_src), n_t64);
        }
        let hw_t64 = t1.elapsed().as_secs_f64();
        let bytes_t64 = (n_t64 * 4096 * 2 * b_iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P5 transpose_64x64_u8_batch (256KB x {b_iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_t64 / sc_t64, bytes_t64 / hw_t64, sc_t64 / hw_t64
        );

        // 5. P6: classify_u4 & classify_ascii128
        let t0 = Instant::now();
        for _ in 0..iters {
            scalar::classify_u4(black_box(&mut dst_u8), black_box(&src_u8), &lut16);
        }
        let sc_l4 = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            classify_u4(black_box(&mut dst_u8), black_box(&src_u8), &lut16);
        }
        let hw_l4 = t1.elapsed().as_secs_f64();
        let bytes_lut = (n_bytes * 2 * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P6 classify_u4 (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_lut / sc_l4, bytes_lut / hw_l4, sc_l4 / hw_l4
        );

        let t0 = Instant::now();
        for _ in 0..iters {
            scalar::classify_ascii128(black_box(&mut dst_u8), black_box(&src_u8), &lut128);
        }
        let sc_l128 = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            classify_ascii128(black_box(&mut dst_u8), black_box(&src_u8), &lut128);
        }
        let hw_l128 = t1.elapsed().as_secs_f64();
        std::eprintln!(
            "BENCH [{wb:?}] P6 classify_ascii128 (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_lut / sc_l128, bytes_lut / hw_l128, sc_l128 / hw_l128
        );

        // 6. P8: batched scan16_rows_u32 & scan16_rows_f32 (256 tiles = 256 KB)
        let s16_src: Vec<u32> = (0..n_t16 * 256).map(|i| (i % 17) as u32).collect();
        let mut s16_dst = vec![0u32; n_t16 * 256];
        let t0 = Instant::now();
        for _ in 0..b_iters {
            for t in 0..n_t16 {
                scalar::scan16_rows_u32(black_box(&mut s16_dst[t * 256..(t + 1) * 256]), 16, black_box(&s16_src[t * 256..(t + 1) * 256]), 16);
            }
        }
        let sc_s16 = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..b_iters {
            scan16_rows_u32_batch(black_box(&mut s16_dst), black_box(&s16_src), n_t16);
        }
        let hw_s16 = t1.elapsed().as_secs_f64();
        std::eprintln!(
            "BENCH [{wb:?}] P8 scan16_rows_u32_batch (256KB x {b_iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_t16 / sc_s16, bytes_t16 / hw_s16, sc_s16 / hw_s16
        );

        let sf_src: Vec<f32> = (0..n_t16 * 256).map(|i| (i % 11) as f32 * 0.25).collect();
        let mut sf_dst = vec![0.0f32; n_t16 * 256];
        let t0 = Instant::now();
        for _ in 0..b_iters {
            for t in 0..n_t16 {
                scalar::scan16_rows_f32(black_box(&mut sf_dst[t * 256..(t + 1) * 256]), 16, black_box(&sf_src[t * 256..(t + 1) * 256]), 16);
            }
        }
        let sc_sf = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..b_iters {
            scan16_rows_f32_batch(black_box(&mut sf_dst), black_box(&sf_src), n_t16);
        }
        let hw_sf = t1.elapsed().as_secs_f64();
        std::eprintln!(
            "BENCH [{wb:?}] P8 scan16_rows_f32_batch (256KB x {b_iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_t16 / sc_sf, bytes_t16 / hw_sf, sc_sf / hw_sf
        );

        // 7. P4/P8: fma_f32 (256KB x 4 arrays = 1MB per iter x 200)
        let fa: Vec<f32> = (0..n_u32).map(|i| (i % 19) as f32 * 0.25).collect();
        let fb: Vec<f32> = (0..n_u32).map(|i| (i % 17) as f32 * 0.5).collect();
        let fc: Vec<f32> = (0..n_u32).map(|i| (i % 13) as f32 * 0.125).collect();
        let mut fd = vec![0.0f32; n_u32];
        let t0 = Instant::now();
        for _ in 0..iters {
            scalar::fma_f32(black_box(&mut fd), black_box(&fa), black_box(&fb), black_box(&fc));
        }
        let sc_fma = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            fma_f32(black_box(&mut fd), black_box(&fa), black_box(&fb), black_box(&fc));
        }
        let hw_fma = t1.elapsed().as_secs_f64();
        let bytes_fma = (n_u32 * 16 * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [{wb:?}] P4/P8 fma_f32 (1MB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes_fma / sc_fma, bytes_fma / hw_fma, sc_fma / hw_fma
        );
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn p9_p10_neon_f32_shuffles_and_fast_bits_bench() {
        use core::arch::aarch64::*;
        use core::hint::black_box;
        use std::time::Instant;
        use crate::neon::w32;

        // 1. P10: Verify fast 32-lane NEON bits(k) matches reference for every single bit + random masks.
        unsafe fn old_bits(k: &[uint32x4_t; 8]) -> u32 {
            unsafe {
                let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
                let mut b = 0u32;
                for (r, &kr) in k.iter().enumerate() {
                    b |= vaddvq_u32(vandq_u32(kr, w)) << (4 * r);
                }
                b
            }
        }
        let make_mask = |bits: u32| -> w32::R<8> {
            let mut a = [0u32; 32];
            for (j, slot) in a.iter_mut().enumerate() {
                if (bits >> j) & 1 != 0 {
                    *slot = u32::MAX;
                }
            }
            unsafe { w32::regs8(a) }
        };
        let mut patterns = vec![0u32, u32::MAX, 0xAAAA_AAAA, 0x5555_5555, 0x0F0F_0F0F, 0xF0F0_F0F0];
        for bit in 0..32 {
            patterns.push(1u32 << bit);
            patterns.push(!(1u32 << bit));
        }
        for i in 0..256u32 {
            patterns.push(i.wrapping_mul(0x9E37_79B9).rotate_left(i % 31));
        }
        for &pat in &patterns {
            let k = make_mask(pat);
            let got = unsafe { w32::bits(&k) };
            let want = unsafe { old_bits(&k) };
            assert_eq!(got, pat, "P10 fast NEON bits(k) failed on {pat:#010x}");
            assert_eq!(got, want);
        }

        // Benchmark P10 NEON bits(k) (old 8x vaddvq vs new vuzp1+vpaddq)
        let masks: Vec<w32::R<8>> = patterns.iter().map(|&p| make_mask(p)).collect();
        let iters = 200_000usize;
        let t0 = Instant::now();
        let mut s_old = 0u32;
        for _ in 0..iters {
            for k in &masks {
                s_old ^= unsafe { old_bits(black_box(k)) };
            }
        }
        let dt_old = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mut s_new = 0u32;
        for _ in 0..iters {
            for k in &masks {
                s_new ^= unsafe { w32::bits(black_box(k)) };
            }
        }
        let dt_new = t1.elapsed().as_secs_f64();
        assert_eq!(s_old, s_new);
        let calls = (masks.len() * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [NEON] P10 bits(32 lanes) ({:.1}M calls): old_8x_vaddvq={:.2} Gops/s  new_vuzp_vpadd={:.2} Gops/s  speedup={:.2}x",
            calls * 1000.0, calls / dt_old, calls / dt_new, dt_old / dt_new
        );

        // 2. P9: Verify native NEON f32 arithmetic/FMA & intra-register shuffles + benchmark vs scalar transmute.
        let a: [f32; 4] = [-3.5, 2.25, 0.5, 11.0];
        let b: [f32; 4] = [1.5, -4.0, 8.0, 0.25];
        let c: [f32; 4] = [0.75, 1.0, -2.5, 3.0];
        unsafe {
            let va: uint32x4_t = core::mem::transmute(a);
            let vb: uint32x4_t = core::mem::transmute(b);
            let vc: uint32x4_t = core::mem::transmute(c);
            let add: [f32; 4] = core::mem::transmute(w32::vfaddq_f32_bits(va, vb));
            let sub: [f32; 4] = core::mem::transmute(w32::vfsubq_f32_bits(va, vb));
            let mul: [f32; 4] = core::mem::transmute(w32::vfmulq_f32_bits(va, vb));
            let div: [f32; 4] = core::mem::transmute(w32::vfdivq_f32_bits(va, vb));
            let fma: [f32; 4] = core::mem::transmute(w32::vfmaq_f32_bits(va, vb, vc));
            let fmin: [f32; 4] = core::mem::transmute(w32::vfminq_f32_bits(va, vb));
            let fmax: [f32; 4] = core::mem::transmute(w32::vfmaxq_f32_bits(va, vb));
            for j in 0..4 {
                assert!((add[j] - (a[j] + b[j])).abs() < 1e-6);
                assert!((sub[j] - (a[j] - b[j])).abs() < 1e-6);
                assert!((mul[j] - (a[j] * b[j])).abs() < 1e-6);
                assert!((div[j] - (a[j] / b[j])).abs() < 1e-6);
                assert!((fma[j] - a[j].mul_add(b[j], c[j])).abs() < 1e-5);
                assert_eq!(fmin[j], a[j].min(b[j]));
                assert_eq!(fmax[j], a[j].max(b[j]));
            }
            let x: [u32; 4] = [10, 20, 30, 40];
            let vx: uint32x4_t = core::mem::transmute(x);
            let x1: [u32; 4] = core::mem::transmute(w32::vshuf_xor1_u32(vx));
            let x2: [u32; 4] = core::mem::transmute(w32::vshuf_xor2_u32(vx));
            assert_eq!(x1, [20, 10, 40, 30]);
            assert_eq!(x2, [30, 40, 10, 20]);

            // Benchmark P9 native 32-lane NEON vfmaq_f32_bits vs scalar [u32; 32] transmute loop
            let ra = w32::regs8(core::array::from_fn(|j| ((j as f32) * 0.25 - 3.0).to_bits()));
            let rb = w32::regs8(core::array::from_fn(|j| ((j as f32) * 0.125 + 1.0).to_bits()));
            let mut rc_old = w32::regs8([0.0f32.to_bits(); 32]);
            let mut rc_new = rc_old;
            let fma_iters = 5_000_000usize;
            let t0 = Instant::now();
            for _ in 0..fma_iters {
                let wa = w32::words8(black_box(ra));
                let wb = w32::words8(black_box(rb));
                let wc = w32::words8(black_box(rc_old));
                rc_old = w32::regs8(core::array::from_fn(|j| {
                    f32::from_bits(wa[j]).mul_add(f32::from_bits(wb[j]), f32::from_bits(wc[j])).to_bits()
                }));
            }
            let dt_sc = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            for _ in 0..fma_iters {
                let a8 = black_box(ra);
                let b8 = black_box(rb);
                let c8 = black_box(rc_new);
                rc_new = w32::R(core::array::from_fn(|r| w32::vfmaq_f32_bits(a8.0[r], b8.0[r], c8.0[r])));
            }
            let dt_vec = t1.elapsed().as_secs_f64();
            assert_eq!(w32::words8(rc_old), w32::words8(rc_new));
            let gflops = (32.0 * 2.0 * fma_iters as f64) / 1e9;
            std::eprintln!(
                "BENCH [NEON] P9 32-lane FMA ({fma_iters} iters): scalar_transmute={:.2} GFLOP/s  native_vfmaq={:.2} GFLOP/s  speedup={:.2}x",
                gflops / dt_sc, gflops / dt_vec, dt_sc / dt_vec
            );
        }
    }

    #[test]
    fn phase3_end_to_end_byteset_keysort_and_radix_parity_and_bench() {
        use core::hint::black_box;
        // 1. 256-entry ByteSet bitmask scanner (`f16::code_groups`): test both has_hi=false and has_hi=true
        //    across full 1024-byte PART blocks and partial tails.
        let mut codes = vec![0u8; 4096 + 37];
        let mut s = 0x9e37_79b9_7f4a_7c15u64;
        for b in &mut codes {
            s ^= s << 13; s ^= s >> 7; s ^= s << 17;
            *b = (s >> 8) as u8;
        }
        for has_hi in [false, true] {
            let mut mem256 = [0u8; 256];
            for (b, slot) in mem256.iter_mut().enumerate() {
                if (b < 128 || has_hi) && (b % 7 == 0 || b % 19 == 3) {
                    *slot = 1;
                }
            }
            for &len in &[256usize, 512, 1024, 1024 + 19, 4096 + 37] {
                let words = len.div_ceil(64);
                let mut got = vec![0u64; words];
                let mut want = vec![0u64; words];
                for (i, &c) in codes[..len].iter().enumerate() {
                    if mem256[usize::from(c)] != 0 {
                        want[i / 64] |= 1u64 << (i % 64);
                    }
                }
                if try_match_byteset256_masks_u8(&mut got, &codes[..len], &mem256, has_hi) {
                    assert_eq!(got, want, "byteset256 mismatch len={len} has_hi={has_hi}");
                }
            }
            // Benchmark 1024-byte PART scanning (real format-16 block size)
            let part = &codes[..1024];
            let mut out = [0u64; 16];
            if try_match_byteset256_masks_u8(&mut out, part, &mem256, has_hi) {
                let iters = 200_000usize;
                let t0 = Instant::now();
                for _ in 0..iters {
                    try_match_byteset256_masks_u8(&mut out, black_box(part), &mem256, has_hi);
                    black_box(&out);
                }
                let dt = t0.elapsed().as_secs_f64();
                let gbps = (1024.0 * iters as f64) / dt / 1e9;
                std::eprintln!("BENCH [{:?}] Phase3 f16::code_groups 1024B PART (has_hi={has_hi}): {:.2} GB/s", wide_backend(), gbps);
            }
        }

        // 2. 16x8 u64 Batcher sorting network + ZA transpose (`setfix::keysort::sort_lanes`)
        let blocks = 8usize; // 1024 keys = full CHUNK
        let mut src = vec![0u64; blocks * 128];
        for v in &mut src {
            s ^= s << 13; s ^= s >> 7; s ^= s << 17;
            *v = s;
        }
        let mut dst = vec![0u64; src.len()];
        let mut ref_dst = vec![0u64; src.len()];
        for b in 0..blocks {
            for l in 0..8 {
                let mut col: Vec<u64> = (0..16).map(|r| src[b * 128 + r * 8 + l]).collect();
                col.sort_unstable();
                ref_dst[b * 128 + l * 16..b * 128 + (l + 1) * 16].copy_from_slice(&col);
            }
        }
        if try_sort_u64_blocks_16x8(&src, &mut dst) {
            assert_eq!(dst, ref_dst, "sort_u64_blocks_16x8 mismatch");
            let iters = 50_000usize;
            let t0 = Instant::now();
            for _ in 0..iters {
                try_sort_u64_blocks_16x8(black_box(&src), &mut dst);
                black_box(&dst);
            }
            let dt = t0.elapsed().as_secs_f64();
            let gbps = ((src.len() * 8) as f64 * iters as f64) / dt / 1e9;
            std::eprintln!("BENCH [{:?}] Phase3 keysort 16x8 u64 Batcher+ZA (1024 keys): {:.2} GB/s", wide_backend(), gbps);
        }

        // 3. Bit-width LSD radix sort (`setfix::runs::sort_one_value`, `sort_narrow`, `sort_wide`)
        for total_bits in [16u32, 32, 44, 55, 64] {
            let mask = if total_bits == 64 { u64::MAX } else { (1u64 << total_bits) - 1 };
            let mut keys: Vec<u64> = (0..8192).map(|_| {
                s ^= s << 13; s ^= s >> 7; s ^= s << 17;
                s & mask
            }).collect();
            let mut want = keys.clone();
            want.sort_unstable();
            let mut scratch: Vec<u64> = Vec::with_capacity(keys.len());
            assert!(try_radix_sort_u64_bits(&mut keys, scratch.spare_capacity_mut(), total_bits));
            assert_eq!(keys, want, "radix_sort_u64 bits={total_bits}");
            // Presorted fast exit:
            assert!(try_radix_sort_u64_bits(&mut keys, scratch.spare_capacity_mut(), total_bits));
            assert_eq!(keys, want);
        }
        for total_bits in [72u32, 96, 128] {
            let hi_bits = total_bits - 64;
            let hi_mask = if hi_bits == 64 { u64::MAX } else { (1u64 << hi_bits) - 1 };
            let mut keys: Vec<[u64; 2]> = (0..8192).map(|_| {
                s ^= s << 13; s ^= s >> 7; s ^= s << 17;
                let lo = s;
                s ^= s << 13; s ^= s >> 7; s ^= s << 17;
                [s & hi_mask, lo]
            }).collect();
            let mut want = keys.clone();
            want.sort_unstable();
            let mut scratch: Vec<[u64; 2]> = Vec::with_capacity(keys.len());
            assert!(try_radix_sort_u128_bits(&mut keys, scratch.spare_capacity_mut(), total_bits));
            assert_eq!(keys, want, "radix_sort_u128 bits={total_bits}");
        }

        // 4. 512-bit SME2 / AVX-512VBMI batched Stage-1 ASCII-128 multi-class bitmask scanner
        let mut lut128 = [0u8; 128];
        for (b, slot) in lut128.iter_mut().enumerate() {
            let c = b as u8;
            let mut m = 0u8;
            if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' { m |= 1 << 0; }
            if matches!(c, b' ' | b'\t' | b'\x0b' | b'\x0c') { m |= 1 << 1; }
            if matches!(c, b'\n' | b'\r') { m |= 1 << 2; }
            if matches!(c, b'"' | b'\'' | b'`' | b'\\' | b'$' | b'\n' | b'\r') { m |= 1 << 3; }
            if matches!(c, b'*' | b'\n' | b'\r') { m |= 1 << 4; }
            if matches!(c, b'/' | b'\\' | b'[' | b']' | b'\n' | b'\r') { m |= 1 << 5; }
            if matches!(c, b'<' | b'>' | b'{' | b'}' | b'&' | b'\n') { m |= 1 << 6; }
            *slot = m;
        }
        let n_blocks = 1024usize; // 64 KB source file
        let mut text = vec![0u8; n_blocks * 64 + 17];
        for (i, b) in text.iter_mut().enumerate() {
            *b = match i % 29 {
                0 => b' ', 4 => b'\n', 9 => b'"', 13 => b'/', 17 => b'{', 21 => 0xC3, 25 => b'$',
                _ => b'a' + (i % 26) as u8,
            };
        }
        text[33_333] = 0; // inject a NUL byte mid-file
        let mut got7 = vec![[0u64; 7]; n_blocks];
        let mut nul = None;
        if try_stage1_ascii128_masks(&mut got7, &text, &lut128, Some(&mut nul)) {
            assert_eq!(nul, Some(33_333), "first_nul mismatch");
            let mut want7 = vec![[0u64; 7]; n_blocks];
            for (blk, want_blk) in want7.iter_mut().enumerate() {
                for j in 0..64 {
                    let b = text[blk * 64 + j];
                    let cls = if b < 128 { lut128[usize::from(b)] } else { 0 };
                    for (m, slot) in want_blk.iter_mut().enumerate() {
                        if (cls >> m) & 1 != 0 {
                            *slot |= 1u64 << j;
                        }
                    }
                }
            }
            assert_eq!(got7, want7, "stage1_ascii128_masks 7-class mismatch");
            text[33_333] = b'x'; // clean file without NUL for realistic benchmark
            let iters = 3_000usize;
            let t0 = Instant::now();
            for _ in 0..iters {
                let mut n0 = None;
                try_stage1_ascii128_masks(&mut got7, black_box(&text), &lut128, Some(&mut n0));
                black_box((&got7, n0));
            }
            let dt = t0.elapsed().as_secs_f64();
            let gbps = ((n_blocks * 64) as f64 * iters as f64) / dt / 1e9;
            std::eprintln!("BENCH [{:?}] Phase4 Stage-1 7-mask+NUL (64KB ecma_lean shape): {:.2} GB/s", wide_backend(), gbps);
        }

        // Phase 5 (E9): key_mix_slice / key_mix_const_slice / key_mix_at_u16_slice parity & bench
        for &n in &[0usize, 1, 2, 3, 7, 8, 15, 16, 33, 255, 256, 512, 1024, 1027] {
            let h_init: Vec<u64> = (0..n).map(|i| 0x243F_6A88_85A3_08D3u64.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))).collect();
            let vals: Vec<i64> = (0..n).map(|i| ((i as u64).wrapping_mul(0x517C_C1B7_2722_0A95) ^ 0xDEAD_BEEF_CAFE_BABE) as i64).collect();
            let rows: Vec<u16> = (0..n).map(|i| ((i * 7 + 3) % n.max(1)) as u16).collect();
            let mut h_got = h_init.clone();
            let mut h_want = h_init.clone();
            key_mix_slice(&mut h_got, &vals);
            for i in 0..n {
                h_want[i] = key_mix_scalar_one(h_want[i], vals[i] as u64);
            }
            assert_eq!(h_got, h_want, "key_mix_slice mismatch at n={n}");

            let c = 0x1234_5678_9ABC_DEF0u64 as i64;
            let mut hc_got = h_init.clone();
            let mut hc_want = h_init.clone();
            key_mix_const_slice(&mut hc_got, c);
            for slot in &mut hc_want {
                *slot = key_mix_scalar_one(*slot, c as u64);
            }
            assert_eq!(hc_got, hc_want, "key_mix_const_slice mismatch at n={n}");

            let mut ha_got = h_init.clone();
            let mut ha_want = h_init.clone();
            key_mix_at_u16_slice(&mut ha_got, &vals, &rows);
            for i in 0..n {
                ha_want[i] = key_mix_scalar_one(ha_want[i], vals[rows[i] as usize] as u64);
            }
            assert_eq!(ha_got, ha_want, "key_mix_at_u16_slice mismatch at n={n}");
        }
        // Benchmark key_mix_slice vs scalar on 1024-key join chunk
        let n_k = 1024usize;
        let mut h_b = vec![0x243F_6A88_85A3_08D3u64; n_k];
        let v_b: Vec<i64> = (0..n_k).map(|i| (i as i64).wrapping_mul(1_000_003)).collect();
        let iters = 50_000usize;
        let t0 = Instant::now();
        for _ in 0..iters {
            for i in 0..n_k {
                h_b[i] = key_mix_scalar_one(h_b[i], v_b[i] as u64);
            }
            black_box(&h_b);
        }
        let dt_sc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            key_mix_slice(&mut h_b, black_box(&v_b));
            black_box(&h_b);
        }
        let dt_hw = t1.elapsed().as_secs_f64();
        let gkeys_sc = (n_k as f64 * iters as f64) / dt_sc / 1e9;
        let gkeys_hw = (n_k as f64 * iters as f64) / dt_hw / 1e9;
        std::eprintln!(
            "BENCH [{:?}] Phase5 E9 key_mix_slice (1024 keys): {:.2} Gkeys/s vs {:.2} Gkeys/s scalar ({:.2}x)",
            wide_backend(),
            gkeys_hw,
            gkeys_sc,
            dt_sc / dt_hw
        );

        // Also test try_stage1_ascii128_masks_hi (non-ASCII bytes >= 0x80 receive hi_mask)
        let mut got_hi = vec![[0u64; 7]; 4];
        if try_stage1_ascii128_masks_hi(&mut got_hi, &text[..256], &lut128, 0b0000_0001, None) {
            let mut want_hi = vec![[0u64; 7]; 4];
            for (blk, want_blk) in want_hi.iter_mut().enumerate() {
                for j in 0..64 {
                    let b = text[blk * 64 + j];
                    let cls = if b < 128 { lut128[usize::from(b)] } else { 0b0000_0001 };
                    for (m, slot) in want_blk.iter_mut().enumerate() {
                        if (cls >> m) & 1 != 0 {
                            *slot |= 1u64 << j;
                        }
                    }
                }
            }
            assert_eq!(got_hi, want_hi, "stage1_ascii128_masks_hi mismatch");
        }

        // Phase 5 (E13): single-pass fused bitmap AND / ANDNOT / OR + popcount parity & bench
        for &n in &[0usize, 1, 3, 7, 8, 15, 16, 63, 64, 65, 256, 1024] {
            let a_init: Vec<u64> = (0..n).map(|i| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A_1234_5678).collect();
            let b: Vec<u64> = (0..n).map(|i| (i as u64).wrapping_mul(0x517C_C1B7_2722_0A95) ^ 0xF0F0_0F0F_8765_4321).collect();
            for op in 0..3u32 {
                let mut got = a_init.clone();
                let c_got = match op {
                    0 => bitmap_and_popcnt_u64(&mut got, &b),
                    1 => bitmap_andnot_popcnt_u64(&mut got, &b),
                    _ => bitmap_or_popcnt_u64(&mut got, &b),
                };
                let mut want = a_init.clone();
                let mut c_want = 0usize;
                for i in 0..n {
                    want[i] = match op {
                        0 => want[i] & b[i],
                        1 => want[i] & !b[i],
                        _ => want[i] | b[i],
                    };
                    c_want += want[i].count_ones() as usize;
                }
                assert_eq!(got, want, "bitmap op={op} mismatch at n={n}");
                assert_eq!(c_got, c_want, "bitmap popcnt op={op} mismatch at n={n}");
            }
        }
        // Benchmark 8 KB (1024-word) NodeSet bitmap AND+popcnt: 2-pass scalar vs 1-pass fused SIMD
        let n_w = 1024usize;
        let a0: Vec<u64> = (0..n_w).map(|i| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).collect();
        let b0: Vec<u64> = (0..n_w).map(|i| (i as u64).wrapping_mul(0x517C_C1B7_2722_0A95)).collect();
        let mut dst_sc = a0.clone();
        let mut dst_hw = a0.clone();
        let iters_bm = 20_000usize;
        let t0 = Instant::now();
        let mut acc_sc = 0usize;
        for _ in 0..iters_bm {
            dst_sc.copy_from_slice(&a0);
            for (o, &x) in dst_sc.iter_mut().zip(&b0) {
                *o &= x;
            }
            let mut s = 0usize;
            for &x in &dst_sc {
                s += x.count_ones() as usize;
            }
            acc_sc = acc_sc.wrapping_add(s);
            black_box(&dst_sc);
        }
        let dt_sc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mut acc_hw = 0usize;
        for _ in 0..iters_bm {
            dst_hw.copy_from_slice(&a0);
            acc_hw = acc_hw.wrapping_add(bitmap_and_popcnt_u64(&mut dst_hw, black_box(&b0)));
            black_box(&dst_hw);
        }
        let dt_hw = t1.elapsed().as_secs_f64();
        assert_eq!(acc_sc, acc_hw);
        let gbps_sc = ((n_w * 8 * 2) as f64 * iters_bm as f64) / dt_sc / 1e9;
        let gbps_hw = ((n_w * 8 * 2) as f64 * iters_bm as f64) / dt_hw / 1e9;
        std::eprintln!(
            "BENCH [{:?}] Phase5 E13 NodeSet 8KB bitmap_and_popcnt: {:.2} GB/s vs {:.2} GB/s 2-pass ({:.2}x)",
            wide_backend(),
            gbps_hw,
            gbps_sc,
            dt_sc / dt_hw
        );

        // Phase 6 (E15): SIMD LEB128 varint delta decoding parity & bench
        let mut enc = Vec::new();
        let mut want_pos = Vec::new();
        let mut cur = 0u32;
        for i in 0..4096usize {
            let d: u32 = match i % 37 {
                19 => 300 + (i as u32 % 500),
                31 => 20_000,
                _ => (i as u32 % 97) + 1,
            };
            cur += d;
            want_pos.push(cur);
            let mut x = d;
            while x >= 128 {
                enc.push((x as u8 & 127) | 128);
                x >>= 7;
            }
            enc.push(x as u8);
        }
        let mut got_pos = vec![0u32; enc.len()];
        let n_got = decode_varint_deltas_u32(&enc, &mut got_pos, Some(cur + 1)).expect("valid varint stream");
        assert_eq!(&got_pos[..n_got], want_pos.as_slice(), "decode_varint_deltas_u32 mismatch");
        let mut bad_pos = vec![0u32; enc.len()];
        assert!(decode_varint_deltas_u32(&enc, &mut bad_pos, Some(cur)).is_err(), "must reject >= max_exclusive");
        assert!(decode_varint_deltas_u32(&[0x80, 0x80], &mut bad_pos, None).is_err(), "must reject truncated varint");

        let iters_v = 5_000usize;
        let t0 = Instant::now();
        for _ in 0..iters_v {
            let (mut at, mut pre, mut w) = (0usize, 0u32, 0usize);
            let b = black_box(enc.as_slice());
            while at < b.len() {
                let (mut d, mut sh) = (0u32, 0u32);
                loop {
                    let byte = b[at];
                    at += 1;
                    d |= u32::from(byte & 127) << sh;
                    if byte < 128 { break; }
                    sh += 7;
                }
                pre += d;
                got_pos[w] = pre;
                w += 1;
            }
            black_box((&got_pos, w));
        }
        let dt_vsc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters_v {
            let w = decode_varint_deltas_u32(black_box(&enc), &mut got_pos, Some(cur + 1)).unwrap();
            black_box((&got_pos, w));
        }
        let dt_vhw = t1.elapsed().as_secs_f64();
        let gv_sc = (want_pos.len() as f64 * iters_v as f64) / dt_vsc / 1e9;
        let gv_hw = (want_pos.len() as f64 * iters_v as f64) / dt_vhw / 1e9;
        std::eprintln!(
            "BENCH [{:?}] Phase6 E15 varint_delta_decode mixed-5.4% (4096 postings): {:.2} Gvals/s vs {:.2} Gvals/s scalar ({:.2}x)",
            wide_backend(),
            gv_hw,
            gv_sc,
            dt_vsc / dt_vhw
        );
        // Also benchmark dense posting lists (>99% 1-byte deltas, typical term/set prefilter lists)
        let dense_enc: Vec<u8> = (0..4096usize).map(|i| ((i * 13 + 7) % 97 + 1) as u8).collect();
        let mut dense_out = vec![0u32; 4096];
        let t0 = Instant::now();
        for _ in 0..iters_v {
            let (mut at, mut pre, mut w) = (0usize, 0u32, 0usize);
            let b = black_box(dense_enc.as_slice());
            while at < b.len() {
                let (mut d, mut sh) = (0u32, 0u32);
                loop {
                    let byte = b[at];
                    at += 1;
                    d |= u32::from(byte & 127) << sh;
                    if byte < 128 { break; }
                    sh += 7;
                }
                pre += d;
                dense_out[w] = pre;
                w += 1;
            }
            black_box((&dense_out, w));
        }
        let dt_dsc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters_v {
            let w = decode_varint_deltas_u32(black_box(&dense_enc), &mut dense_out, None).unwrap();
            black_box((&dense_out, w));
        }
        let dt_dhw = t1.elapsed().as_secs_f64();
        let gvd_sc = (4096.0 * iters_v as f64) / dt_dsc / 1e9;
        let gvd_hw = (4096.0 * iters_v as f64) / dt_dhw / 1e9;
        std::eprintln!(
            "BENCH [{:?}] Phase6 E15 varint_delta_decode dense-1B (4096 postings): {:.2} Gvals/s vs {:.2} Gvals/s scalar ({:.2}x)",
            wide_backend(),
            gvd_hw,
            gvd_sc,
            dt_dsc / dt_dhw
        );
    }

    #[test]
    fn promoted_prefix_xor_and_first_byte_and_unpack() {
        // 1. prefix_xor_u64 parity against shift-XOR reference
        for w in [0u64, 1, !0, 0x8000_0000_0000_0000, 0x5555_5555_5555_5555, 0x1234_5678_9abc_def0, 0x0102_0408_1020_4080] {
            let mut want = w;
            for k in [1, 2, 4, 8, 16, 32] {
                want ^= want << k;
            }
            assert_eq!(prefix_xor_u64(w), want, "prefix_xor_u64({w:#x})");
        }

        // 2. first_byte_eq_or_ne parity across lengths 0..=140
        for len in [0usize, 1, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 130] {
            let mut buf = vec![0x42u8; len];
            assert_eq!(first_byte_eq_or_ne(&buf, 0x42, true), 0);
            assert_eq!(first_byte_eq_or_ne(&buf, 0x42, false), len);
            if len > 0 {
                for pos in [0, len / 2, len - 1] {
                    buf[pos] = 0x99;
                    assert_eq!(first_byte_eq_or_ne(&buf, 0x99, true), pos);
                    assert_eq!(first_byte_eq_or_ne(&buf, 0x42, false), pos);
                    buf[pos] = 0x42;
                }
            }
        }

        // 3. unpack_bits_i64 parity across widths 1..=64
        let words: Vec<u64> = (0..64u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left((i % 61) as u32)).collect();
        for bits in [1u32, 3, 7, 8, 12, 14, 15, 16, 20, 28, 32, 40, 57, 63, 64] {
            let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let base = -1234567i64;
            for &n in &[0usize, 1, 3, 4, 7, 8, 13, 19] {
                for &lo in &[0usize, 1, 3, 5] {
                    let bit = lo * bits as usize;
                    if (bit + n * bits as usize).div_ceil(64) + 1 >= words.len() {
                        continue;
                    }
                    let mut got = vec![0i64; n];
                    unpack_bits_i64(&words, bit, bits, mask, base, &mut got);
                    for (j, &g) in got.iter().enumerate() {
                        let b = bit + j * bits as usize;
                        let (w, sh) = (b >> 6, (b & 63) as u32);
                        let v = if sh == 0 { words[w] } else { (words[w] >> sh) | (words[w + 1] << (64 - sh)) };
                        let want = base.wrapping_add((v & mask) as i64);
                        assert_eq!(g, want, "bits={bits} n={n} lo={lo} j={j}");
                    }
                }
            }
        }
    }
}
