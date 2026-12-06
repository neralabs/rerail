//! 512-bit forms (AVX-512F / BW / DQ / BITALG / VPOPCNTDQ, rerail's patch): EVEX `L512` forms
//! with format names ending in `Z`, mirroring the 256-bit VEX `Y` forms in `wide.rs`.
//!
//! Register encodings use the existing `xmm` operand kinds (`zmm0..zmm15` share encodings 0..15 with
//! `xmm0..xmm15`, distinguished by `EVEX.L'L = 10b`). Memory operands scale disp8 displacements by
//! 64 bytes (`Full` / `FullMem`), 32 bytes (`HalfMem`), or 16 bytes (`Mem128`) via `EvexPrefix`.

use crate::dsl::{Feature::*, Inst, Length::*, Location::*, TupleType::*};
use crate::dsl::{evex, fmt, inst, r, rw, w};

#[rustfmt::skip] // Keeps instructions on a single line.
pub fn list() -> Vec<Inst> {
    let fma_ops = [rw(xmm1), r(xmm2), r(xmm_m128)];
    vec![
        // Loads / stores / register moves (512-bit ZMM).
        inst("vmovdqu64", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._f3()._0f().w1().op(0x6F).r(), (_64b | compat) & avx512f),
        inst("vmovdqu64", fmt("BZ", [w(xmm_m128), r(xmm1)]), evex(L512, FullMem)._f3()._0f().w1().op(0x7F).r(), (_64b | compat) & avx512f),
        inst("vmovdqu32", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._f3()._0f().w0().op(0x6F).r(), (_64b | compat) & avx512f),
        inst("vmovdqu32", fmt("BZ", [w(xmm_m128), r(xmm1)]), evex(L512, FullMem)._f3()._0f().w0().op(0x7F).r(), (_64b | compat) & avx512f),
        inst("vmovups", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._0f().w0().op(0x10).r(), (_64b | compat) & avx512f),
        inst("vmovups", fmt("BZ", [w(xmm_m128), r(xmm1)]), evex(L512, FullMem)._0f().w0().op(0x11).r(), (_64b | compat) & avx512f),
        inst("vmovupd", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().w1().op(0x10).r(), (_64b | compat) & avx512f),
        inst("vmovupd", fmt("BZ", [w(xmm_m128), r(xmm1)]), evex(L512, FullMem)._66()._0f().w1().op(0x11).r(), (_64b | compat) & avx512f),

        // Integer abs, add, sub.
        inst("vpabsb", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x1C).r(), (_64b | compat) & avx512bw),
        inst("vpabsw", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x1D).r(), (_64b | compat) & avx512bw),
        inst("vpabsd", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x1E).r(), (_64b | compat) & avx512f),
        inst("vpabsq", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x1F).r(), (_64b | compat) & avx512f),
        inst("vpaddb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xFC).r(), (_64b | compat) & avx512bw),
        inst("vpaddw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xFD).r(), (_64b | compat) & avx512bw),
        inst("vpaddd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xFE).r(), (_64b | compat) & avx512f),
        inst("vpaddq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xD4).r(), (_64b | compat) & avx512f),
        inst("vpaddusb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xDC).r(), (_64b | compat) & avx512bw),
        inst("vpsubb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xF8).r(), (_64b | compat) & avx512bw),
        inst("vpsubw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xF9).r(), (_64b | compat) & avx512bw),
        inst("vpsubd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xFA).r(), (_64b | compat) & avx512f),
        inst("vpsubq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xFB).r(), (_64b | compat) & avx512f),
        inst("vpsubusb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xD8).r(), (_64b | compat) & avx512bw),

        // Bitwise logic + 3-input ternary logic (`vpternlogd` for 1-op bitselect / bnot / all-ones).
        inst("vpandd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xDB).r(), (_64b | compat) & avx512f),
        inst("vpandq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xDB).r(), (_64b | compat) & avx512f),
        inst("vpandnd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xDF).r(), (_64b | compat) & avx512f),
        inst("vpandnq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xDF).r(), (_64b | compat) & avx512f),
        inst("vpord", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xEB).r(), (_64b | compat) & avx512f),
        inst("vporq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xEB).r(), (_64b | compat) & avx512f),
        inst("vpxord", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w0().op(0xEF).r(), (_64b | compat) & avx512f),
        inst("vpxorq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xEF).r(), (_64b | compat) & avx512f),
        inst("vpternlogd", fmt("BZ", [rw(xmm1), r(xmm2), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f3a().w0().op(0x25).r().ib(), (_64b | compat) & avx512f),

        // Integer multiply (16 / 32 / 64-bit).
        inst("vpmullw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xD5).r(), (_64b | compat) & avx512bw),
        inst("vpmulld", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x40).r(), (_64b | compat) & avx512f),
        inst("vpmullq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x40).r(), (_64b | compat) & avx512dq),
        inst("vpmuludq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0xF4).r(), (_64b | compat) & avx512f),

        // Min / max (all 4 lane widths: 8, 16, 32, and 64-bit).
        inst("vpminsb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x38).r(), (_64b | compat) & avx512bw),
        inst("vpminsw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xEA).r(), (_64b | compat) & avx512bw),
        inst("vpminsd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x39).r(), (_64b | compat) & avx512f),
        inst("vpminsq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x39).r(), (_64b | compat) & avx512f),
        inst("vpminub", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xDA).r(), (_64b | compat) & avx512bw),
        inst("vpminuw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x3A).r(), (_64b | compat) & avx512bw),
        inst("vpminud", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x3B).r(), (_64b | compat) & avx512f),
        inst("vpminuq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x3B).r(), (_64b | compat) & avx512f),
        inst("vpmaxsb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x3C).r(), (_64b | compat) & avx512bw),
        inst("vpmaxsw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xEE).r(), (_64b | compat) & avx512bw),
        inst("vpmaxsd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x3D).r(), (_64b | compat) & avx512f),
        inst("vpmaxsq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x3D).r(), (_64b | compat) & avx512f),
        inst("vpmaxub", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f().wig().op(0xDE).r(), (_64b | compat) & avx512bw),
        inst("vpmaxuw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x3E).r(), (_64b | compat) & avx512bw),
        inst("vpmaxud", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x3F).r(), (_64b | compat) & avx512f),
        inst("vpmaxuq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x3F).r(), (_64b | compat) & avx512f),

        // Uniform shifts (register count and immediate) + per-lane variable shifts (16 / 32 / 64-bit).
        inst("vpsllw", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().wig().op(0xF1).r(), (_64b | compat) & avx512bw),
        inst("vpsllw", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, FullMem)._66()._0f().wig().op(0x71).digit(6).ib(), (_64b | compat) & avx512bw),
        inst("vpslld", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w0().op(0xF2).r(), (_64b | compat) & avx512f),
        inst("vpslld", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w0().op(0x72).digit(6).ib(), (_64b | compat) & avx512f),
        inst("vpsllq", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w1().op(0xF3).r(), (_64b | compat) & avx512f),
        inst("vpsllq", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w1().op(0x73).digit(6).ib(), (_64b | compat) & avx512f),
        inst("vpsrlw", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().wig().op(0xD1).r(), (_64b | compat) & avx512bw),
        inst("vpsrlw", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, FullMem)._66()._0f().wig().op(0x71).digit(2).ib(), (_64b | compat) & avx512bw),
        inst("vpsrld", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w0().op(0xD2).r(), (_64b | compat) & avx512f),
        inst("vpsrld", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w0().op(0x72).digit(2).ib(), (_64b | compat) & avx512f),
        inst("vpsrlq", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w1().op(0xD3).r(), (_64b | compat) & avx512f),
        inst("vpsrlq", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w1().op(0x73).digit(2).ib(), (_64b | compat) & avx512f),
        inst("vpsraw", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().wig().op(0xE1).r(), (_64b | compat) & avx512bw),
        inst("vpsraw", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, FullMem)._66()._0f().wig().op(0x71).digit(4).ib(), (_64b | compat) & avx512bw),
        inst("vpsrad", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w0().op(0xE2).r(), (_64b | compat) & avx512f),
        inst("vpsrad", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w0().op(0x72).digit(4).ib(), (_64b | compat) & avx512f),
        inst("vpsraq", fmt("CZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Mem128)._66()._0f().w1().op(0xE2).r(), (_64b | compat) & avx512f),
        inst("vpsraq", fmt("DZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w1().op(0x72).digit(4).ib(), (_64b | compat) & avx512f),
        inst("vpsllvw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().w1().op(0x12).r(), (_64b | compat) & avx512bw),
        inst("vpsrlvw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().w1().op(0x10).r(), (_64b | compat) & avx512bw),
        inst("vpsravw", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().w1().op(0x11).r(), (_64b | compat) & avx512bw),
        inst("vpsllvd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x47).r(), (_64b | compat) & avx512f),
        inst("vpsllvq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x47).r(), (_64b | compat) & avx512f),
        inst("vpsrlvd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x45).r(), (_64b | compat) & avx512f),
        inst("vpsrlvq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x45).r(), (_64b | compat) & avx512f),
        inst("vpsravd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x46).r(), (_64b | compat) & avx512f),
        inst("vpsravq", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x46).r(), (_64b | compat) & avx512f),

        // Broadcasts from XMM (register-only; avoids Tuple1Scalar disp8 scaling).
        inst("vpbroadcastb", fmt("AZ", [w(xmm1), r(xmm2)]), evex(L512, FullMem)._66()._0f38().w0().op(0x78).r(), (_64b | compat) & avx512bw),
        inst("vpbroadcastw", fmt("AZ", [w(xmm1), r(xmm2)]), evex(L512, FullMem)._66()._0f38().w0().op(0x79).r(), (_64b | compat) & avx512bw),
        inst("vpbroadcastd", fmt("AZ", [w(xmm1), r(xmm2)]), evex(L512, Full)._66()._0f38().w0().op(0x58).r(), (_64b | compat) & avx512f),
        inst("vpbroadcastq", fmt("AZ", [w(xmm1), r(xmm2)]), evex(L512, Full)._66()._0f38().w0().op(0x59).r(), (_64b | compat) & avx512f),

        // Floating-point arithmetic, FMA, conversions.
        inst("vaddps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x58).r(), (_64b | compat) & avx512f),
        inst("vaddpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x58).r(), (_64b | compat) & avx512f),
        inst("vsubps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x5C).r(), (_64b | compat) & avx512f),
        inst("vsubpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x5C).r(), (_64b | compat) & avx512f),
        inst("vmulps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x59).r(), (_64b | compat) & avx512f),
        inst("vmulpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x59).r(), (_64b | compat) & avx512f),
        inst("vdivps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x5E).r(), (_64b | compat) & avx512f),
        inst("vdivpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x5E).r(), (_64b | compat) & avx512f),
        inst("vminps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x5D).r(), (_64b | compat) & avx512f),
        inst("vminpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x5D).r(), (_64b | compat) & avx512f),
        inst("vmaxps", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x5F).r(), (_64b | compat) & avx512f),
        inst("vmaxpd", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x5F).r(), (_64b | compat) & avx512f),
        inst("vsqrtps", fmt("BZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x51).r(), (_64b | compat) & avx512f),
        inst("vsqrtpd", fmt("BZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._66()._0f().w1().op(0x51).r(), (_64b | compat) & avx512f),
        inst("vfmadd132ps", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w0().op(0x98).r(), (_64b | compat) & avx512f),
        inst("vfmadd213ps", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w0().op(0xA8).r(), (_64b | compat) & avx512f),
        inst("vfmadd231ps", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w0().op(0xB8).r(), (_64b | compat) & avx512f),
        inst("vfmadd132pd", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w1().op(0x98).r(), (_64b | compat) & avx512f),
        inst("vfmadd213pd", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w1().op(0xA8).r(), (_64b | compat) & avx512f),
        inst("vfmadd231pd", fmt("AZ", fma_ops), evex(L512, Full)._66()._0f38().w1().op(0xB8).r(), (_64b | compat) & avx512f),
        inst("vcvtdq2ps", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._0f().w0().op(0x5B).r(), (_64b | compat) & avx512f),
        inst("vcvttps2dq", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._f3()._0f().w0().op(0x5B).r(), (_64b | compat) & avx512f),

        // Widenings (256-bit -> 512-bit).
        inst("vpmovsxbw", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().wig().op(0x20).r(), (_64b | compat) & avx512bw),
        inst("vpmovsxwd", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().wig().op(0x23).r(), (_64b | compat) & avx512f),
        inst("vpmovsxdq", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().w0().op(0x25).r(), (_64b | compat) & avx512f),
        inst("vpmovzxbw", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().wig().op(0x30).r(), (_64b | compat) & avx512bw),
        inst("vpmovzxwd", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().wig().op(0x33).r(), (_64b | compat) & avx512f),
        inst("vpmovzxdq", fmt("AZ", [w(xmm1), r(xmm_m64)]), evex(L512, HalfMem)._66()._0f38().w0().op(0x35).r(), (_64b | compat) & avx512f),

        // Shuffles, permutes, and 256-bit half extract/insert (`vlow`, `vhigh`, `vconcat`).
        inst("vpshufb", fmt("BZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().wig().op(0x00).r(), (_64b | compat) & avx512bw),
        inst("vpshufd", fmt("AZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f().w0().op(0x70).r().ib(), (_64b | compat) & avx512f),
        inst("vpermd", fmt("AZ", [w(xmm1), r(xmm2), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x36).r(), (_64b | compat) & avx512f),
        inst("vpermq", fmt("AZ", [w(xmm1), r(xmm_m128), r(imm8)]), evex(L512, Full)._66()._0f3a().w1().op(0x00).r().ib(), (_64b | compat) & avx512f),
        inst("vextracti64x4", fmt("AZ", [w(xmm_m128), r(xmm1), r(imm8)]), evex(L512, HalfMem)._66()._0f3a().w1().op(0x3B).r().ib(), (_64b | compat) & avx512f),
        inst("vinserti64x4", fmt("AZ", [w(xmm1), r(xmm2), r(xmm_m128), r(imm8)]), evex(L512, HalfMem)._66()._0f3a().w1().op(0x3A).r().ib(), (_64b | compat) & avx512f),

        // Vector popcnt (8 / 16 / 32 / 64-bit).
        inst("vpopcntb", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().w0().op(0x54).r(), (_64b | compat) & avx512bitalg),
        inst("vpopcntw", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, FullMem)._66()._0f38().w1().op(0x54).r(), (_64b | compat) & avx512bitalg),
        inst("vpopcntd", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w0().op(0x55).r(), (_64b | compat) & avx512vpopcntdq),
        inst("vpopcntq", fmt("AZ", [w(xmm1), r(xmm_m128)]), evex(L512, Full)._66()._0f38().w1().op(0x55).r(), (_64b | compat) & avx512vpopcntdq),
    ]
}
