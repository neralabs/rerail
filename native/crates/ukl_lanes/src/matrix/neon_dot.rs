//! Hardware ARM64 NEON + DotProd + I8MM (`smmla`) + BF16 (`bfmmla`) + FP16 matrix tile kernels
//! for non-SME2 / non-AMX ARM64 CPUs (e.g. Linux ARMv9 Cortex-X925/A725, Neoverse V1/V2/N2).
//!
//! Computes 16×16 tiles in 4-row × 16-column register-resident strips (16 NEON accumulators):
//! - `f32`: `vfmaq_laneq_f32`
//! - `f16`: hardware `fcvtl` (`fp16`) + `vfmaq_laneq_f32` (fallback software `f16_to_f32` if no `fp16`)
//! - `bf16`: hardware `bfmmla` (`bf16`, 16 bf16 MACs/inst), falling back to shift-16 + `vfmaq_laneq_f32`
//! - `i8`: hardware `smmla` (`i8mm`, 32 signed i8 MACs/inst) → `sdot` (`dotprod`, 16 i8 MACs/inst) → NEON widen
//! - `b1`: hardware `vcntq_u8` + `vpaddlq` (128 bits AND+popcnt in 2 instructions).
#![allow(clippy::missing_safety_doc)]

extern crate std;

use core::arch::aarch64::*;

/// Baseline NEON is mandatory on all aarch64 targets.
#[inline(always)]
pub fn available() -> bool {
    true
}

#[inline(always)]
fn has_i8mm() -> bool {
    std::arch::is_aarch64_feature_detected!("i8mm")
}

#[inline(always)]
fn has_dotprod() -> bool {
    std::arch::is_aarch64_feature_detected!("dotprod")
}

#[inline(always)]
fn has_bf16() -> bool {
    std::arch::is_aarch64_feature_detected!("bf16")
}

#[inline(always)]
fn has_fp16() -> bool {
    std::arch::is_aarch64_feature_detected!("fp16")
}

pub unsafe fn mma_f32(c: &mut [f32; 256], a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for r0 in (0..16).step_by(4) {
        let mut acc = [[unsafe { vdupq_n_f32(0.0) }; 4]; 4];
        for (r, acc_row) in acc.iter_mut().enumerate() {
            for (col_v, cell) in acc_row.iter_mut().enumerate() {
                *cell = unsafe { vld1q_f32(cp.add((r0 + r) * 16 + col_v * 4)) };
            }
        }
        for kk in 0..k {
            let b0 = unsafe { vld1q_f32(bp.add(kk * ldb)) };
            let b1 = unsafe { vld1q_f32(bp.add(kk * ldb + 4)) };
            let b2 = unsafe { vld1q_f32(bp.add(kk * ldb + 8)) };
            let b3 = unsafe { vld1q_f32(bp.add(kk * ldb + 12)) };
            for (r, acc_row) in acc.iter_mut().enumerate() {
                let av = unsafe { vdupq_n_f32(*ap.add((r0 + r) * lda + kk)) };
                acc_row[0] = unsafe { vfmaq_f32(acc_row[0], av, b0) };
                acc_row[1] = unsafe { vfmaq_f32(acc_row[1], av, b1) };
                acc_row[2] = unsafe { vfmaq_f32(acc_row[2], av, b2) };
                acc_row[3] = unsafe { vfmaq_f32(acc_row[3], av, b3) };
            }
        }
        for (r, acc_row) in acc.iter().enumerate() {
            for (col_v, &cell) in acc_row.iter().enumerate() {
                unsafe { vst1q_f32(cp.add((r0 + r) * 16 + col_v * 4), cell) };
            }
        }
    }
}

pub unsafe fn mma_f16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    if has_fp16() {
        unsafe { mma_f16_hw(c, a, lda, b, ldb, k) }
    } else {
        let mut a_f = [0.0f32; 16 * 64];
        let mut b_f = [0.0f32; 64 * 16];
        let mut k0 = 0usize;
        while k0 < k {
            let kn = (k - k0).min(64);
            for i in 0..16 {
                for dk in 0..kn {
                    a_f[i * kn + dk] = super::f16_to_f32(a[i * lda + k0 + dk]);
                }
            }
            for dk in 0..kn {
                for j in 0..16 {
                    b_f[dk * 16 + j] = super::f16_to_f32(b[(k0 + dk) * ldb + j]);
                }
            }
            unsafe { mma_f32(c, &a_f[..16 * kn], kn, &b_f[..kn * 16], 16, kn) };
            k0 += kn;
        }
    }
}

#[inline(always)]
unsafe fn f16x8_to_f32x4x2(p: *const u16) -> (float32x4_t, float32x4_t) {
    let h = unsafe { vld1q_u16(p) };
    let lo: float32x4_t;
    let hi: float32x4_t;
    unsafe {
        core::arch::asm!(
            "fcvtl {lo:v}.4s, {h:v}.4h",
            "fcvtl2 {hi:v}.4s, {h:v}.8h",
            h = in(vreg) h,
            lo = out(vreg) lo,
            hi = lateout(vreg) hi,
            options(pure, nomem, nostack),
        );
    }
    (lo, hi)
}

#[target_feature(enable = "neon,fp16")]
unsafe fn mma_f16_hw(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut a_f32 = [[0.0f32; 8]; 16];
    let mut k0 = 0usize;
    while k0 < k {
        let kn = (k - k0).min(8);
        if kn == 8 {
            for (i, a_row) in a_f32.iter_mut().enumerate() {
                let (lo, hi) = unsafe { f16x8_to_f32x4x2(ap.add(i * lda + k0)) };
                unsafe {
                    vst1q_f32(a_row.as_mut_ptr(), lo);
                    vst1q_f32(a_row.as_mut_ptr().add(4), hi);
                }
            }
        } else {
            let mut tmp = [0u16; 8];
            for (i, a_row) in a_f32.iter_mut().enumerate() {
                for (dk, t) in tmp.iter_mut().enumerate().take(kn) {
                    *t = unsafe { *ap.add(i * lda + k0 + dk) };
                }
                let (lo, hi) = unsafe { f16x8_to_f32x4x2(tmp.as_ptr()) };
                unsafe {
                    vst1q_f32(a_row.as_mut_ptr(), lo);
                    vst1q_f32(a_row.as_mut_ptr().add(4), hi);
                }
            }
        }
        let mut b_f32 = [[vdupq_n_f32(0.0); 4]; 8];
        for (dk, b_row) in b_f32.iter_mut().enumerate().take(kn) {
            let row = unsafe { bp.add((k0 + dk) * ldb) };
            let (b0, b1) = unsafe { f16x8_to_f32x4x2(row) };
            let (b2, b3) = unsafe { f16x8_to_f32x4x2(row.add(8)) };
            *b_row = [b0, b1, b2, b3];
        }
        for r0 in (0..16).step_by(4) {
            let mut acc = [[vdupq_n_f32(0.0); 4]; 4];
            for (r, acc_row) in acc.iter_mut().enumerate() {
                for (col_v, cell) in acc_row.iter_mut().enumerate() {
                    *cell = unsafe { vld1q_f32(cp.add((r0 + r) * 16 + col_v * 4)) };
                }
            }
            for dk in 0..kn {
                let [b0, b1, b2, b3] = b_f32[dk];
                for r in 0..4 {
                    let av = vdupq_n_f32(a_f32[r0 + r][dk]);
                    acc[r][0] = vfmaq_f32(acc[r][0], av, b0);
                    acc[r][1] = vfmaq_f32(acc[r][1], av, b1);
                    acc[r][2] = vfmaq_f32(acc[r][2], av, b2);
                    acc[r][3] = vfmaq_f32(acc[r][3], av, b3);
                }
            }
            for (r, acc_row) in acc.iter().enumerate() {
                for (col_v, &cell) in acc_row.iter().enumerate() {
                    unsafe { vst1q_f32(cp.add((r0 + r) * 16 + col_v * 4), cell) };
                }
            }
        }
        k0 += kn;
    }
}

pub unsafe fn mma_bf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    if has_bf16() {
        unsafe { mma_bf16_bfmmla(c, a, lda, b, ldb, k) }
    } else {
        unsafe { mma_bf16_neon(c, a, lda, b, ldb, k) }
    }
}

/// Hardware ARMv8.6 `bfmmla` (2×4 × 4×2 -> 2×2 f32, 16 bf16 MACs per instruction).
#[target_feature(enable = "neon,bf16")]
unsafe fn mma_bf16_bfmmla(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let k4 = k & !3;
    if k4 > 0 {
        for r0 in (0..16).step_by(4) {
            // 2 row-pairs × 8 col-pairs = 16 NEON accumulators (each holds a 2×2 f32 sub-tile: [r0c0, r0c1, r1c0, r1c1]).
            let mut acc = [[vdupq_n_f32(0.0); 8]; 2];
            for (rp, acc_row) in acc.iter_mut().enumerate() {
                let row = r0 + rp * 2;
                for (cp_idx, cell) in acc_row.iter_mut().enumerate() {
                    let col = cp_idx * 2;
                    let init = [
                        unsafe { *cp.add(row * 16 + col) },
                        unsafe { *cp.add(row * 16 + col + 1) },
                        unsafe { *cp.add((row + 1) * 16 + col) },
                        unsafe { *cp.add((row + 1) * 16 + col + 1) },
                    ];
                    *cell = unsafe { vld1q_f32(init.as_ptr()) };
                }
            }
            let mut kk = 0usize;
            while kk < k4 {
                let mut a_pack = [vdupq_n_u16(0); 2];
                for (rp, slot) in a_pack.iter_mut().enumerate() {
                    let row = r0 + rp * 2;
                    let a0 = unsafe { vld1_u16(ap.add(row * lda + kk)) };
                    let a1 = unsafe { vld1_u16(ap.add((row + 1) * lda + kk)) };
                    *slot = vcombine_u16(a0, a1);
                }
                // Pack 4 rows of B[kk..kk+4, 0..16] transposed into 8 B-column-pairs of 2×4 bf16.
                let mut b_tmp = [[0u16; 8]; 8];
                for dk in 0..4 {
                    let brow = unsafe { bp.add((kk + dk) * ldb) };
                    for (cp_idx, b_slot) in b_tmp.iter_mut().enumerate() {
                        let col = cp_idx * 2;
                        b_slot[dk] = unsafe { *brow.add(col) };
                        b_slot[4 + dk] = unsafe { *brow.add(col + 1) };
                    }
                }
                for cp_idx in 0..8 {
                    let bv = unsafe { vld1q_u16(b_tmp[cp_idx].as_ptr()) };
                    for rp in 0..2 {
                        let mut dst = acc[rp][cp_idx];
                        let av = a_pack[rp];
                        unsafe {
                            core::arch::asm!(
                                "bfmmla {dst:v}.4s, {a:v}.8h, {b:v}.8h",
                                dst = inout(vreg) dst,
                                a = in(vreg) av,
                                b = in(vreg) bv,
                                options(pure, nomem, nostack),
                            );
                        }
                        acc[rp][cp_idx] = dst;
                    }
                }
                kk += 4;
            }
            for (rp, acc_row) in acc.iter().enumerate() {
                let row = r0 + rp * 2;
                for (cp_idx, &cell) in acc_row.iter().enumerate() {
                    let col = cp_idx * 2;
                    let mut out = [0.0f32; 4];
                    unsafe { vst1q_f32(out.as_mut_ptr(), cell) };
                    unsafe {
                        *cp.add(row * 16 + col) = out[0];
                        *cp.add(row * 16 + col + 1) = out[1];
                        *cp.add((row + 1) * 16 + col) = out[2];
                        *cp.add((row + 1) * 16 + col + 1) = out[3];
                    }
                }
            }
        }
    }
    if k4 < k {
        unsafe { mma_bf16_neon_range(c, a, lda, b, ldb, k4, k) };
    }
}

unsafe fn mma_bf16_neon(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    unsafe { mma_bf16_neon_range(c, a, lda, b, ldb, 0, k) };
}

unsafe fn mma_bf16_neon_range(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k_start: usize, k_end: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for r0 in (0..16).step_by(4) {
        let mut acc = [[unsafe { vdupq_n_f32(0.0) }; 4]; 4];
        for (r, acc_row) in acc.iter_mut().enumerate() {
            for (col_v, cell) in acc_row.iter_mut().enumerate() {
                *cell = unsafe { vld1q_f32(cp.add((r0 + r) * 16 + col_v * 4)) };
            }
        }
        for kk in k_start..k_end {
            let bh0 = unsafe { vld1q_u16(bp.add(kk * ldb)) };
            let bh1 = unsafe { vld1q_u16(bp.add(kk * ldb + 8)) };
            let b0 = unsafe { vreinterpretq_f32_u32(vshlq_n_u32::<16>(vmovl_u16(vget_low_u16(bh0)))) };
            let b1 = unsafe { vreinterpretq_f32_u32(vshlq_n_u32::<16>(vmovl_high_u16(bh0))) };
            let b2 = unsafe { vreinterpretq_f32_u32(vshlq_n_u32::<16>(vmovl_u16(vget_low_u16(bh1)))) };
            let b3 = unsafe { vreinterpretq_f32_u32(vshlq_n_u32::<16>(vmovl_high_u16(bh1))) };
            for (r, acc_row) in acc.iter_mut().enumerate() {
                let bits = u32::from(unsafe { *ap.add((r0 + r) * lda + kk) }) << 16;
                let av = unsafe { vdupq_n_f32(f32::from_bits(bits)) };
                acc_row[0] = unsafe { vfmaq_f32(acc_row[0], av, b0) };
                acc_row[1] = unsafe { vfmaq_f32(acc_row[1], av, b1) };
                acc_row[2] = unsafe { vfmaq_f32(acc_row[2], av, b2) };
                acc_row[3] = unsafe { vfmaq_f32(acc_row[3], av, b3) };
            }
        }
        for (r, acc_row) in acc.iter().enumerate() {
            for (col_v, &cell) in acc_row.iter().enumerate() {
                unsafe { vst1q_f32(cp.add((r0 + r) * 16 + col_v * 4), cell) };
            }
        }
    }
}

pub unsafe fn mma_i8(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    if has_i8mm() {
        unsafe { mma_i8_smmla(c, a, lda, b, ldb, k) }
    } else if has_dotprod() {
        unsafe { mma_i8_sdot(c, a, lda, b, ldb, k) }
    } else {
        unsafe { mma_i8_neon_range(c, a, lda, b, ldb, 0, k) }
    }
}

/// Hardware ARMv8.6 `smmla` (2×8 × 8×2 -> 2×2 i32, 32 signed i8 MACs per instruction).
#[target_feature(enable = "neon,i8mm")]
unsafe fn mma_i8_smmla(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let k8 = k & !7;
    if k8 > 0 {
        for r0 in (0..16).step_by(4) {
            let mut acc = [[vdupq_n_s32(0); 8]; 2];
            for (rp, acc_row) in acc.iter_mut().enumerate() {
                let row = r0 + rp * 2;
                for (cp_idx, cell) in acc_row.iter_mut().enumerate() {
                    let col = cp_idx * 2;
                    let init = [
                        unsafe { *cp.add(row * 16 + col) },
                        unsafe { *cp.add(row * 16 + col + 1) },
                        unsafe { *cp.add((row + 1) * 16 + col) },
                        unsafe { *cp.add((row + 1) * 16 + col + 1) },
                    ];
                    *cell = unsafe { vld1q_s32(init.as_ptr()) };
                }
            }
            let mut kk = 0usize;
            while kk < k8 {
                let mut a_pack = [vdupq_n_s8(0); 2];
                for (rp, slot) in a_pack.iter_mut().enumerate() {
                    let row = r0 + rp * 2;
                    let a0 = unsafe { vld1_s8(ap.add(row * lda + kk)) };
                    let a1 = unsafe { vld1_s8(ap.add((row + 1) * lda + kk)) };
                    *slot = vcombine_s8(a0, a1);
                }
                let mut b_tmp = [[0i8; 16]; 8];
                for dk in 0..8 {
                    let brow = unsafe { bp.add((kk + dk) * ldb) };
                    for (cp_idx, b_slot) in b_tmp.iter_mut().enumerate() {
                        let col = cp_idx * 2;
                        b_slot[dk] = unsafe { *brow.add(col) };
                        b_slot[8 + dk] = unsafe { *brow.add(col + 1) };
                    }
                }
                for cp_idx in 0..8 {
                    let bv = unsafe { vld1q_s8(b_tmp[cp_idx].as_ptr()) };
                    for rp in 0..2 {
                        let mut dst = acc[rp][cp_idx];
                        let av = a_pack[rp];
                        unsafe {
                            core::arch::asm!(
                                "smmla {dst:v}.4s, {a:v}.16b, {b:v}.16b",
                                dst = inout(vreg) dst,
                                a = in(vreg) av,
                                b = in(vreg) bv,
                                options(pure, nomem, nostack),
                            );
                        }
                        acc[rp][cp_idx] = dst;
                    }
                }
                kk += 8;
            }
            for (rp, acc_row) in acc.iter().enumerate() {
                let row = r0 + rp * 2;
                for (cp_idx, &cell) in acc_row.iter().enumerate() {
                    let col = cp_idx * 2;
                    let mut out = [0i32; 4];
                    unsafe { vst1q_s32(out.as_mut_ptr(), cell) };
                    unsafe {
                        *cp.add(row * 16 + col) = out[0];
                        *cp.add(row * 16 + col + 1) = out[1];
                        *cp.add((row + 1) * 16 + col) = out[2];
                        *cp.add((row + 1) * 16 + col + 1) = out[3];
                    }
                }
            }
        }
    }
    if k8 < k {
        unsafe { mma_i8_neon_range(c, a, lda, b, ldb, k8, k) };
    }
}

/// Hardware ARMv8.2 `sdot` (16 signed i8 MACs per instruction).
#[target_feature(enable = "neon,dotprod")]
unsafe fn mma_i8_sdot(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let k4 = k & !3;
    if k4 > 0 {
        for r0 in (0..16).step_by(4) {
            let mut acc = [[vdupq_n_s32(0); 4]; 4];
            for (r, acc_row) in acc.iter_mut().enumerate() {
                for (col_v, cell) in acc_row.iter_mut().enumerate() {
                    *cell = unsafe { vld1q_s32(cp.add((r0 + r) * 16 + col_v * 4)) };
                }
            }
            let mut kk = 0usize;
            while kk < k4 {
                let mut b_quad = [[0i8; 16]; 4];
                for dk in 0..4 {
                    let brow = unsafe { bp.add((kk + dk) * ldb) };
                    for (col_v, bq) in b_quad.iter_mut().enumerate() {
                        for lane in 0..4 {
                            bq[lane * 4 + dk] = unsafe { *brow.add(col_v * 4 + lane) };
                        }
                    }
                }
                let bv0 = unsafe { vld1q_s8(b_quad[0].as_ptr()) };
                let bv1 = unsafe { vld1q_s8(b_quad[1].as_ptr()) };
                let bv2 = unsafe { vld1q_s8(b_quad[2].as_ptr()) };
                let bv3 = unsafe { vld1q_s8(b_quad[3].as_ptr()) };
                for (r, acc_row) in acc.iter_mut().enumerate() {
                    let q = unsafe { (ap.add((r0 + r) * lda + kk) as *const i32).read_unaligned() };
                    let av = vreinterpretq_s8_s32(vdupq_n_s32(q));
                    acc_row[0] = vdotq_s32(acc_row[0], av, bv0);
                    acc_row[1] = vdotq_s32(acc_row[1], av, bv1);
                    acc_row[2] = vdotq_s32(acc_row[2], av, bv2);
                    acc_row[3] = vdotq_s32(acc_row[3], av, bv3);
                }
                kk += 4;
            }
            for (r, acc_row) in acc.iter().enumerate() {
                for (col_v, &cell) in acc_row.iter().enumerate() {
                    unsafe { vst1q_s32(cp.add((r0 + r) * 16 + col_v * 4), cell) };
                }
            }
        }
    }
    if k4 < k {
        unsafe { mma_i8_neon_range(c, a, lda, b, ldb, k4, k) };
    }
}

unsafe fn mma_i8_neon_range(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k_start: usize, k_end: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    for r0 in (0..16).step_by(4) {
        let mut acc = [[unsafe { vdupq_n_s32(0) }; 4]; 4];
        for (r, acc_row) in acc.iter_mut().enumerate() {
            for (col_v, cell) in acc_row.iter_mut().enumerate() {
                *cell = unsafe { vld1q_s32(cp.add((r0 + r) * 16 + col_v * 4)) };
            }
        }
        for kk in k_start..k_end {
            let b_raw = unsafe { vld1q_s8(bp.add(kk * ldb)) };
            let b_lo16 = unsafe { vmovl_s8(vget_low_s8(b_raw)) };
            let b_hi16 = unsafe { vmovl_high_s8(b_raw) };
            let b0 = unsafe { vmovl_s16(vget_low_s16(b_lo16)) };
            let b1 = unsafe { vmovl_high_s16(b_lo16) };
            let b2 = unsafe { vmovl_s16(vget_low_s16(b_hi16)) };
            let b3 = unsafe { vmovl_high_s16(b_hi16) };
            for (r, acc_row) in acc.iter_mut().enumerate() {
                let av = unsafe { vdupq_n_s32(i32::from(*ap.add((r0 + r) * lda + kk))) };
                acc_row[0] = unsafe { vmlaq_s32(acc_row[0], av, b0) };
                acc_row[1] = unsafe { vmlaq_s32(acc_row[1], av, b1) };
                acc_row[2] = unsafe { vmlaq_s32(acc_row[2], av, b2) };
                acc_row[3] = unsafe { vmlaq_s32(acc_row[3], av, b3) };
            }
        }
        for (r, acc_row) in acc.iter().enumerate() {
            for (col_v, &cell) in acc_row.iter().enumerate() {
                unsafe { vst1q_s32(cp.add((r0 + r) * 16 + col_v * 4), cell) };
            }
        }
    }
}

/// Hardware NEON `vcntq_u8` + pairwise widen (`vpaddlq`) for 1-bit `A[16×kw] & B[16×kw]`.
pub unsafe fn mma_b1(c: &mut [i32; 256], a: &[u64], lda: usize, b: &[u64], ldb: usize, k_words: usize) {
    let cp = c.as_mut_ptr();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut b_col = [0u64; 16];
    let mut acc = [[unsafe { vdupq_n_u64(0) }; 8]; 16];
    for w in 0..k_words {
        for (j, slot) in b_col.iter_mut().enumerate() {
            *slot = unsafe { *bp.add(j * ldb + w) };
        }
        let mut bv = [unsafe { vdupq_n_u8(0) }; 8];
        for (j2, slot) in bv.iter_mut().enumerate() {
            *slot = unsafe { vreinterpretq_u8_u64(vld1q_u64(b_col.as_ptr().add(j2 * 2))) };
        }
        for (i, acc_row) in acc.iter_mut().enumerate() {
            let av = unsafe { vreinterpretq_u8_u64(vdupq_n_u64(*ap.add(i * lda + w))) };
            for (cell, &b) in acc_row.iter_mut().zip(&bv) {
                let cnt = unsafe { vcntq_u8(vandq_u8(av, b)) };
                let s16 = unsafe { vpaddlq_u8(cnt) };
                let s32 = unsafe { vpaddlq_u16(s16) };
                *cell = unsafe { vpadalq_u32(*cell, s32) };
            }
        }
    }
    for (i, acc_row) in acc.iter().enumerate() {
        for (j2, &cell) in acc_row.iter().enumerate() {
            let lo = unsafe { vgetq_lane_u64::<0>(cell) } as i32;
            let hi = unsafe { vgetq_lane_u64::<1>(cell) } as i32;
            unsafe {
                *cp.add(i * 16 + j2 * 2) += lo;
                *cp.add(i * 16 + j2 * 2 + 1) += hi;
            }
        }
    }
}
