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
//   op 2  = STX    (0x00201040 | reg)
//   op 3  = STY    (0x00201060 | reg)
//   op 4  = LDZ    (0x00201080 | reg)
//   op 5  = STZ    (0x002010A0 | reg)
//   op 8  = EXTRX  (0x00201100 | reg)
//   op 9  = EXTRY  (0x00201120 | reg)
//   op 12 = FMA32  (0x00201180 | reg)
//   op 14 = MAC16  (0x002011C0 | reg)
//   op 17 = SET/CLR (imm 0 -> 0x00201220, imm 1 -> 0x00201221)
//   op 18 = VECINT (0x00201240 | reg)
//   op 19 = VECFP  (0x00201260 | reg)
//   op 22 = GENLUT (0x002012C0 | reg)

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

#[inline(always)]
unsafe fn amx_stx(ptr: *mut u8, reg: u64) {
    let op = (ptr as u64) | (reg << 56);
    unsafe {
        asm!(
            ".long 0x00201040", // STX x0
            in("x0") op,
            options(nostack),
        );
    }
}

#[inline(always)]
#[allow(dead_code)]
unsafe fn amx_sty(ptr: *mut u8, reg: u64) {
    let op = (ptr as u64) | (reg << 56);
    unsafe {
        asm!(
            ".long 0x00201060", // STY x0
            in("x0") op,
            options(nostack),
        );
    }
}

/// Vector-mode `FMA32` (`bit 63 = 1`): `Z[z_row][j] += Y[j] * X[j]` (16-wide `f32` vector FMA).
#[inline(always)]
unsafe fn amx_fma32_vec(y_off: u64, x_off: u64, z_row: u64, skip_z: bool) {
    let op = (y_off & 0x1FF)
        | ((x_off & 0x1FF) << 10)
        | ((z_row & 0x3F) << 20)
        | (u64::from(skip_z) << 27)
        | (1u64 << 63);
    unsafe {
        asm!(
            ".long 0x00201180", // FMA32 x0 (vector mode)
            in("x0") op,
            options(nomem, nostack),
        );
    }
}

/// `EXTRY` (op 9, `EXTRV` with `bit 26 = 0`):
/// extracts vertical column `col` (0..16) of raw 32-bit words from `Z[0, 4, 8, ..., 60]` into `Y` at `y_off`.
#[inline(always)]
unsafe fn amx_extr_col_to_y(y_off: u64, col: u64) {
    // op 9 (EXTRY / EXTRV, bit 26 = 0):
    //   bits 0..8:   Y byte offset
    //   bits 20..25: Z column/subrow selector (`(col << 2) | 0` for Z rows 0, 4, ..., 60)
    //   bits 28..29: 1 = 32-bit lane width (0 = 64-bit, 1 = 32-bit, 2 = 16-bit, 3 = 8-bit)
    let z_sel = (col & 0xF) << 2;
    let op = (y_off & 0x1FF) | (z_sel << 20) | (1u64 << 28);
    unsafe {
        asm!(
            ".long 0x00201120", // EXTRY x0 (EXTRV: bit-exact transpose Z col -> Y)
            in("x0") op,
            options(nomem, nostack),
        );
    }
}

/// `GENLUT` (op 22, `0x002012C0`): 64-byte hardware packed 4-bit -> 8-bit LUT lookup on Apple M1–M3 AMX.
/// Mode 13 (`13 << 53`): reads 32 bytes (64 packed 4-bit nibble indices) from `X` at `src_x_off`
/// (bits 0..8) and looks up 64 output `u8` values from the 16-byte table in `X[tbl_reg]` (bits 60..62,
/// bit 59 = 0) into `X[dst_reg]` (bits 20..22, bit 26 = 0, bit 25 = 0) in a single instruction.
#[inline(always)]
unsafe fn amx_genlut_packed_u4_to_u8(tbl_reg: u64, src_x_off: u64, dst_reg: u64) {
    let op = (src_x_off & 0x1FF)
        | ((dst_reg & 0x7) << 20)
        | (0u64 << 25) // dst in X
        | (0u64 << 26) // dst is X/Y (not Z)
        | (13u64 << 53) // mode 13: Lookup u4 (64 packed nibbles = 32 B) -> u8 (64 B)
        | (0u64 << 59) // table in X[tbl_reg]
        | ((tbl_reg & 0x7) << 60);
    unsafe {
        asm!(
            ".long 0x002012C0", // GENLUT x0
            in("x0") op,
            options(nomem, nostack),
        );
    }
}

/// Hardware 16×16 `u32` matrix transpose on Apple AMX (`LDZ` rows → `EXTRY` vertical columns → `STY`).
pub unsafe fn transpose_16x16_u32(dst: &mut [u32], dst_stride: usize, src: &[u32], src_stride: usize) {
    unsafe {
        amx_set();
        for r in 0..16usize {
            amx_ldz(src.as_ptr().add(r * src_stride).cast(), (r * 4) as u64);
        }
        for c in 0..16usize {
            amx_extr_col_to_y(0, c as u64);
            amx_sty(dst.as_mut_ptr().add(c * dst_stride).cast(), 0);
        }
        amx_clr();
    }
}

/// Batched 16×16 `u32` matrix transpose of `num_tiles` contiguous 256-word tiles in ONE AMX session,
/// streaming directly from `src` into `Z` and out via `Y[0..8]` with zero intermediate copies.
pub unsafe fn transpose_16x16_u32_batch(dst: &mut [u32], src: &[u32], num_tiles: usize) {
    unsafe {
        amx_set();
        for t in 0..num_tiles {
            let sp = src.as_ptr().add(t * 256);
            let dp = dst.as_mut_ptr().add(t * 256);
            for r in 0..16usize {
                amx_ldz(sp.add(r * 16).cast(), (r * 4) as u64);
            }
            for c in 0..16usize {
                let yreg = (c & 7) as u64;
                amx_extr_col_to_y(yreg * 64, c as u64);
                amx_sty(dp.add(c * 16).cast(), yreg);
            }
        }
        amx_clr();
    }
}

/// 512-bit vector FMA on Apple AMX (`FMA32` vector mode, `bit 63 = 1`):
/// `dst[i] = a[i] * b[i] + c[i]` processed 16 `f32` per instruction, streaming directly from memory
/// (4-way unrolled across `X[0..4]`, `Y[0..4]`, `Z[0..4]`).
pub unsafe fn vec_fma_f32(dst: &mut [f32], a: &[f32], b: &[f32], c: &[f32]) {
    let n = dst.len();
    unsafe {
        amx_set();
        let mut i = 0usize;
        while i + 64 <= n {
            for u in 0..4usize {
                let off = i + u * 16;
                amx_ldx(a.as_ptr().add(off).cast(), u as u64);
                amx_ldy(b.as_ptr().add(off).cast(), u as u64);
                amx_ldz(c.as_ptr().add(off).cast(), u as u64);
                amx_fma32_vec((u * 64) as u64, (u * 64) as u64, u as u64, false);
                amx_stz(dst.as_mut_ptr().add(off).cast(), u as u64);
            }
            i += 64;
        }
        while i + 16 <= n {
            amx_ldx(a.as_ptr().add(i).cast(), 0);
            amx_ldy(b.as_ptr().add(i).cast(), 0);
            amx_ldz(c.as_ptr().add(i).cast(), 0);
            amx_fma32_vec(0, 0, 0, false);
            amx_stz(dst.as_mut_ptr().add(i).cast(), 0);
            i += 16;
        }
        amx_clr();
    }
    for j in (n & !15)..n {
        dst[j] = a[j] * b[j] + c[j];
    }
}

/// Precomputed 16×16 upper-triangular ones matrix (`U[kk][c] = (kk <= c) ? 1.0 : 0.0`).
#[repr(align(64))]
struct UpperTriF32([[f32; 16]; 16]);

static UPPER_TRI_F32: UpperTriF32 = {
    let mut m = [[0.0f32; 16]; 16];
    let mut r = 0;
    while r < 16 {
        let mut c = r;
        while c < 16 {
            m[r][c] = 1.0;
            c += 1;
        }
        r += 1;
    }
    UpperTriF32(m)
};

/// 16 parallel 16-element `f32` inclusive prefix scans via a single Apple AMX `FMA32` matmul:
/// extracts all 16 columns via `LDZ` + `EXTRV` into `Y` (using `z_row = 0` for `FMA32`, which is
/// guaranteed valid on all M1–M3 silicon) and multiplies by precomputed `UPPER_TRI_F32`.
pub unsafe fn scan16_rows_f32(dst: &mut [f32], dst_stride: usize, src: &[f32], src_stride: usize) {
    let mut cols = Aligned64([[0.0f32; 16]; 16]);
    unsafe {
        amx_set();
        // Hardware transpose src[16x16] into cols[16][16] via LDZ + EXTRV + STY (200 GB/s).
        for r in 0..16usize {
            amx_ldz(src.as_ptr().add(r * src_stride).cast(), (r * 4) as u64);
        }
        for kk in 0..16usize {
            let yreg = (kk & 7) as u64;
            amx_extr_col_to_y(yreg * 64, kk as u64);
            amx_sty(cols.0[kk].as_mut_ptr().cast(), yreg);
        }
        // Accumulate src · U into Z[0, 4, ..., 60] (z_row = 0).
        for kk in 0..16usize {
            let reg = (kk & 7) as u64;
            amx_ldy(cols.0[kk].as_ptr().cast(), reg);
            amx_ldx(UPPER_TRI_F32.0[kk].as_ptr().cast(), reg);
            amx_fma32(reg * 64, reg * 64, 0, kk == 0);
        }
        for r in 0..16usize {
            amx_stz(dst.as_mut_ptr().add(r * dst_stride).cast(), (r * 4) as u64);
        }
        amx_clr();
    }
}

/// Batched 16×16 parallel `f32` inclusive prefix scans across `num_tiles` contiguous tiles in ONE AMX session.
pub unsafe fn scan16_rows_f32_batch(dst: &mut [f32], src: &[f32], num_tiles: usize) {
    let mut cols = Aligned64([[0.0f32; 16]; 16]);
    unsafe {
        amx_set();
        for t in 0..num_tiles {
            let sp = src.as_ptr().add(t * 256);
            let dp = dst.as_mut_ptr().add(t * 256);
            for r in 0..16usize {
                amx_ldz(sp.add(r * 16).cast(), (r * 4) as u64);
            }
            for kk in 0..16usize {
                let yreg = (kk & 7) as u64;
                amx_extr_col_to_y(yreg * 64, kk as u64);
                amx_sty(cols.0[kk].as_mut_ptr().cast(), yreg);
            }
            for kk in 0..16usize {
                let reg = (kk & 7) as u64;
                amx_ldy(cols.0[kk].as_ptr().cast(), reg);
                amx_ldx(UPPER_TRI_F32.0[kk].as_ptr().cast(), reg);
                amx_fma32(reg * 64, reg * 64, 0, kk == 0);
            }
            for r in 0..16usize {
                amx_stz(dp.add(r * 16).cast(), (r * 4) as u64);
            }
        }
        amx_clr();
    }
}

/// 16 parallel 16-element exact `i16 -> i32` inclusive prefix scans via a single Apple AMX `MAC16`
/// matmul with an upper-triangular ones matrix `U[r][c] = (r <= c) ? 1 : 0`.
pub unsafe fn scan16_rows_i16_to_i32(dst: &mut [i32], dst_stride: usize, src: &[i16], src_stride: usize) {
    let mut zrow = Aligned64([0i32; 16]);
    let mut ybuf = Aligned64([0i16; 32]);
    let mut xbuf = Aligned64([0i16; 32]);
    unsafe {
        amx_set();
        let mut kk = 0usize;
        while kk < 16 {
            for r in 0..16usize {
                ybuf.0[2 * r] = src[r * src_stride + kk];
                ybuf.0[2 * r + 1] = src[r * src_stride + kk + 1];
            }
            for c in 0..16usize {
                xbuf.0[2 * c] = if kk <= c { 1 } else { 0 };
                xbuf.0[2 * c + 1] = if kk + 1 <= c { 1 } else { 0 };
            }
            amx_ldy(ybuf.0.as_ptr().cast(), 0);
            amx_ldx(xbuf.0.as_ptr().cast(), 0);
            amx_mac16_i32(0, 0, 0, kk == 0);
            amx_mac16_i32(2, 2, 0, false);
            kk += 2;
        }
        for r in 0..16usize {
            amx_stz(zrow.0.as_mut_ptr().cast(), (r * 4) as u64);
            dst[r * dst_stride..r * dst_stride + 16].copy_from_slice(&zrow.0);
        }
        amx_clr();
    }
}

/// Packed 4-bit nibble LUT classification (`dst[2*k] = lut16[packed[k] & 0xF]`,
/// `dst[2*k+1] = lut16[packed[k] >> 4]`) using Apple AMX `GENLUT` Mode 13 (64 output bytes / op).
pub unsafe fn classify_packed_u4_genlut(dst: &mut [u8], packed_nibbles: &[u8], lut16: &[u8; 16]) {
    let n_bytes = packed_nibbles.len();
    assert!(dst.len() >= n_bytes * 2);
    let mut tbl = Aligned64([0u8; 64]);
    tbl.0[..16].copy_from_slice(lut16);
    unsafe {
        amx_set();
        amx_ldx(tbl.0.as_ptr().cast(), 0);
        let mut i = 0usize;
        // Process 64 packed input bytes (= 128 output bytes) per iteration directly from memory
        // using X[2] as source buffer (low 32 B at offset 128, high 32 B at offset 160) -> X[3], X[4].
        while i + 64 <= n_bytes {
            amx_ldx(packed_nibbles.as_ptr().add(i), 2);
            amx_genlut_packed_u4_to_u8(0, 128, 3);
            amx_genlut_packed_u4_to_u8(0, 160, 4);
            amx_stx(dst.as_mut_ptr().add(i * 2), 3);
            amx_stx(dst.as_mut_ptr().add(i * 2 + 64), 4);
            i += 64;
        }
        amx_clr();
    }
    let mut j = n_bytes & !63;
    while j < n_bytes {
        let b = packed_nibbles[j];
        dst[j * 2] = lut16[(b & 0x0F) as usize];
        dst[j * 2 + 1] = lut16[(b >> 4) as usize];
        j += 1;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::time::Instant;

    #[test]
    fn amx_genlut_packed_u4_matches_scalar() {
        if !available() {
            return;
        }
        let lut16: [u8; 16] = [10, 21, 32, 43, 54, 65, 76, 87, 98, 109, 120, 131, 142, 153, 164, 175];
        for &n in &[0usize, 1, 31, 32, 63, 64, 65, 128, 259] {
            let packed: std::vec::Vec<u8> = (0..n).map(|i| ((i * 29 + 7) & 0xFF) as u8).collect();
            let mut got = std::vec![0u8; n * 2];
            let mut want = std::vec![0u8; n * 2];
            unsafe { classify_packed_u4_genlut(&mut got, &packed, &lut16) };
            for i in 0..n {
                want[i * 2] = lut16[(packed[i] & 0x0F) as usize];
                want[i * 2 + 1] = lut16[(packed[i] >> 4) as usize];
            }
            assert_eq!(got, want, "Apple AMX GENLUT mode 13 packed u4->u8 mismatch n={n}");
        }

        // Benchmark packed u4 -> u8 LUT via AMX GENLUT (128 KB packed -> 256 KB output x 200)
        let n_in = 128 * 1024usize;
        let packed: std::vec::Vec<u8> = (0..n_in).map(|i| ((i * 37 + 5) & 0xFF) as u8).collect();
        let mut out = std::vec![0u8; n_in * 2];
        let iters = 200usize;
        let t0 = Instant::now();
        for _ in 0..iters {
            for i in 0..n_in {
                let b = core::hint::black_box(packed[i]);
                out[i * 2] = lut16[(b & 0x0F) as usize];
                out[i * 2 + 1] = lut16[(b >> 4) as usize];
            }
        }
        let sc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        for _ in 0..iters {
            unsafe { classify_packed_u4_genlut(core::hint::black_box(&mut out), core::hint::black_box(&packed), &lut16) };
        }
        let hw = t1.elapsed().as_secs_f64();
        let bytes = ((n_in + n_in * 2) * iters) as f64 / 1e9;
        std::eprintln!(
            "BENCH [AppleAmx] P6 GENLUT packed_u4 (384KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x",
            bytes / sc, bytes / hw, sc / hw
        );
    }
}
