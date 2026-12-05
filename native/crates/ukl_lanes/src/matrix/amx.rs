//! Apple AMX coprocessor 16×16 matrix tile kernels for M1, M2, and M3 Apple Silicon.
//!
//! On Apple M1–M3 (`aarch64-apple-darwin` without `FEAT_SME2`), the AMX coprocessor executes
//! 16×16 outer-product matrix multiply-accumulate instructions (`FMA32`, `MAC16`) over 64-byte
//! `X[0..8]`, `Y[0..8]`, and `Z[0..64]` register files.
//!
//! On Apple M4/M5 (`FEAT_SME2 == 1`), Apple replaced AMX with documented ARM SME2; callers must
//! guard with [`available`] (which returns `false` when SME2 is present).
#![allow(clippy::missing_safety_doc)]

use core::arch::asm;

#[repr(align(64))]
struct Aligned64<T>(T);

// Apple AMX instruction encodings (`0x00201000 | (op << 5) | reg`):
//   op 0  = LDX    (0x00201000 | reg)
//   op 1  = LDY    (0x00201020 | reg)
//   op 4  = LDZ    (0x00201080 | reg)
//   op 5  = STZ    (0x002010A0 | reg)
//   op 12 = FMA32  (0x00201180 | reg)
//   op 14 = MAC16  (0x002011C0 | reg)
//   op 17 = SET/CLR (imm 0 -> 0x00201220, imm 1 -> 0x00201221)

#[inline(always)]
unsafe fn amx_set() {
    unsafe {
        asm!(
            "nop",
            "nop",
            "nop",
            ".long 0x00201220", // AMX_SET
            options(nostack),
        );
    }
}

#[inline(always)]
unsafe fn amx_clr() {
    unsafe {
        asm!(
            "nop",
            "nop",
            "nop",
            ".long 0x00201221", // AMX_CLR
            options(nostack),
        );
    }
}

#[inline(always)]
unsafe fn amx_ldx(ptr: *const u8, reg: u64) {
    let op = (ptr as u64) | (reg << 56);
    unsafe {
        asm!(
            ".long 0x00201000", // LDX x0
            in("x0") op,
            options(readonly, nostack),
        );
    }
}

#[inline(always)]
unsafe fn amx_ldy(ptr: *const u8, reg: u64) {
    let op = (ptr as u64) | (reg << 56);
    unsafe {
        asm!(
            ".long 0x00201020", // LDY x0
            in("x0") op,
            options(readonly, nostack),
        );
    }
}

#[inline(always)]
unsafe fn amx_ldz(ptr: *const u8, row: u64) {
    let op = (ptr as u64) | (row << 56);
    unsafe {
        asm!(
            ".long 0x00201080", // LDZ x0
            in("x0") op,
            options(readonly, nostack),
        );
    }
}

#[inline(always)]
unsafe fn amx_stz(ptr: *mut u8, row: u64) {
    let op = (ptr as u64) | (row << 56);
    unsafe {
        asm!(
            ".long 0x002010A0", // STZ x0
            in("x0") op,
            options(nostack),
        );
    }
}

/// Matrix-mode `FMA32`: `Z[i*4 + z_row][j] += Y[i] * X[j]` for `i, j in 0..16`.
#[inline(always)]
unsafe fn amx_fma32(y_off: u64, x_off: u64, z_row: u64, skip_z: bool) {
    let op = (y_off & 0x1FF) | ((x_off & 0x1FF) << 10) | ((z_row & 0x3F) << 20) | (u64::from(skip_z) << 27);
    unsafe {
        asm!(
            ".long 0x00201180", // FMA32 x0
            in("x0") op,
            options(nomem, nostack),
        );
    }
}

/// Matrix-mode `MAC16` with 32-bit signed accumulator (`bit 62 = 1`, `Z[i*4 + z_row][j] += Y[i] * X[j]`).
#[inline(always)]
unsafe fn amx_mac16_i32(y_off: u64, x_off: u64, z_row: u64, skip_z: bool) {
    // bit 62 = 1: i32 accumulator mode (16x16 i32 in Z rows 0, 4, 8, ..., 60)
    // bits 42..46 = 0 (signed i16 X), bits 47..51 = 0 (signed i16 Y)
    let op = (y_off & 0x1FF)
        | ((x_off & 0x1FF) << 10)
        | ((z_row & 0x3F) << 20)
        | (u64::from(skip_z) << 27)
        | (1u64 << 62);
    unsafe {
        asm!(
            ".long 0x002011C0", // MAC16 x0
            in("x0") op,
            options(nomem, nostack),
        );
    }
}

/// Whether Apple AMX is available on this CPU (Apple M1/M2/M3 macOS where SME2 is absent).
pub fn available() -> bool {
    !super::sme2_available()
}

/// `C[16×16 f32] += A[16×K f32] · B[K×16 f32]` using Apple AMX `FMA32`.
pub unsafe fn mma_f32(c: &mut [f32; 256], a: &[f32], lda: usize, b: &[f32], ldb: usize, k: usize) {
    let mut zrow = Aligned64([0.0f32; 16]);
    let mut ybuf = Aligned64([0.0f32; 16]);
    let mut xbuf = Aligned64([0.0f32; 16]);
    unsafe {
        amx_set();
        for r in 0..16usize {
            zrow.0.copy_from_slice(&c[r * 16..(r + 1) * 16]);
            amx_ldz(zrow.0.as_ptr().cast(), (r * 4) as u64);
        }
        for kk in 0..k {
            for r in 0..16usize {
                ybuf.0[r] = a[r * lda + kk];
            }
            xbuf.0.copy_from_slice(&b[kk * ldb..kk * ldb + 16]);
            amx_ldy(ybuf.0.as_ptr().cast(), 0);
            amx_ldx(xbuf.0.as_ptr().cast(), 0);
            amx_fma32(0, 0, 0, false);
        }
        for r in 0..16usize {
            amx_stz(zrow.0.as_mut_ptr().cast(), (r * 4) as u64);
            c[r * 16..(r + 1) * 16].copy_from_slice(&zrow.0);
        }
        amx_clr();
    }
}

/// `C[16×16 f32] += A[16×K f16] · B[K×16 f16]` using NEON `f16→f32` conversion + Apple AMX `FMA32`.
pub unsafe fn mma_f16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut zrow = Aligned64([0.0f32; 16]);
    let mut ybuf = Aligned64([0.0f32; 16]);
    let mut xbuf = Aligned64([0.0f32; 16]);
    unsafe {
        amx_set();
        for r in 0..16usize {
            zrow.0.copy_from_slice(&c[r * 16..(r + 1) * 16]);
            amx_ldz(zrow.0.as_ptr().cast(), (r * 4) as u64);
        }
        for kk in 0..k {
            for r in 0..16usize {
                ybuf.0[r] = super::f16_to_f32(a[r * lda + kk]);
            }
            for j in 0..16usize {
                xbuf.0[j] = super::f16_to_f32(b[kk * ldb + j]);
            }
            amx_ldy(ybuf.0.as_ptr().cast(), 0);
            amx_ldx(xbuf.0.as_ptr().cast(), 0);
            amx_fma32(0, 0, 0, false);
        }
        for r in 0..16usize {
            amx_stz(zrow.0.as_mut_ptr().cast(), (r * 4) as u64);
            c[r * 16..(r + 1) * 16].copy_from_slice(&zrow.0);
        }
        amx_clr();
    }
}

/// `C[16×16 f32] += A[16×K bf16] · B[K×16 bf16]` using `bf16→f32` conversion + Apple AMX `FMA32`.
pub unsafe fn mma_bf16(c: &mut [f32; 256], a: &[u16], lda: usize, b: &[u16], ldb: usize, k: usize) {
    let mut zrow = Aligned64([0.0f32; 16]);
    let mut ybuf = Aligned64([0.0f32; 16]);
    let mut xbuf = Aligned64([0.0f32; 16]);
    unsafe {
        amx_set();
        for r in 0..16usize {
            zrow.0.copy_from_slice(&c[r * 16..(r + 1) * 16]);
            amx_ldz(zrow.0.as_ptr().cast(), (r * 4) as u64);
        }
        for kk in 0..k {
            for r in 0..16usize {
                ybuf.0[r] = super::bf16_to_f32(a[r * lda + kk]);
            }
            for j in 0..16usize {
                xbuf.0[j] = super::bf16_to_f32(b[kk * ldb + j]);
            }
            amx_ldy(ybuf.0.as_ptr().cast(), 0);
            amx_ldx(xbuf.0.as_ptr().cast(), 0);
            amx_fma32(0, 0, 0, false);
        }
        for r in 0..16usize {
            amx_stz(zrow.0.as_mut_ptr().cast(), (r * 4) as u64);
            c[r * 16..(r + 1) * 16].copy_from_slice(&zrow.0);
        }
        amx_clr();
    }
}

/// `C[16×16 i32] += A[16×K i8] · B[K×16 i8]` using Apple AMX `MAC16` (signed i16→i32 outer product).
pub unsafe fn mma_i8(c: &mut [i32; 256], a: &[i8], lda: usize, b: &[i8], ldb: usize, k: usize) {
    // `MAC16` in `i32` mode (bit 62 = 1) reads every 4-byte-strided `i16` lane (`Y[2*r]` and `X[2*j]`)
    // and accumulates `Z[r*4][j] += Y[2*r] * X[2*j]`. Packing 2 K-steps into `Y0`/`X0` lets us execute
    // both `kk` (byte offset 0) and `kk + 1` (byte offset 2) from a single `LDY` + `LDX` pair.
    let mut zrow = Aligned64([0i32; 16]);
    let mut ybuf = Aligned64([0i16; 32]);
    let mut xbuf = Aligned64([0i16; 32]);
    unsafe {
        amx_set();
        for r in 0..16usize {
            zrow.0.copy_from_slice(&c[r * 16..(r + 1) * 16]);
            amx_ldz(zrow.0.as_ptr().cast(), (r * 4) as u64);
        }
        let mut kk = 0usize;
        while kk < k {
            let has1 = kk + 1 < k;
            for r in 0..16usize {
                ybuf.0[2 * r] = i16::from(a[r * lda + kk]);
                ybuf.0[2 * r + 1] = if has1 { i16::from(a[r * lda + kk + 1]) } else { 0 };
            }
            for j in 0..16usize {
                xbuf.0[2 * j] = i16::from(b[kk * ldb + j]);
                xbuf.0[2 * j + 1] = if has1 { i16::from(b[(kk + 1) * ldb + j]) } else { 0 };
            }
            amx_ldy(ybuf.0.as_ptr().cast(), 0);
            amx_ldx(xbuf.0.as_ptr().cast(), 0);
            amx_mac16_i32(0, 0, 0, false);
            if has1 {
                amx_mac16_i32(2, 2, 0, false);
            }
            kk += 2;
        }
        for r in 0..16usize {
            amx_stz(zrow.0.as_mut_ptr().cast(), (r * 4) as u64);
            c[r * 16..(r + 1) * 16].copy_from_slice(&zrow.0);
        }
        amx_clr();
    }
}
