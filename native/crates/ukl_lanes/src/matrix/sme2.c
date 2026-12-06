// Apple / ARM SME2 16x16 matrix tile kernels for UglyKL (`ukl/matrix.h` shapes).
//
// Built with `-march=armv8.6-a+sme2` (no plain SVE outside `__arm_streaming`, so safe on Apple M4/M5).
// On Apple M4/M5, SVL = 512 bits (`svcntw() == 16`), so ZA tile 0 (`za0.s`) is a native 16x16 tile
// of 32-bit accumulators — the exact 16x16 fragment shape of `ukl/matrix.h`.
//
// Implements all 5 UKL tile outer-product operations in hardware:
//   - ukl_sme2_mma_f32 : FMOPA  (f32 x f32 -> f32)
//   - ukl_sme2_mma_f16 : FMOPA  (2-way widening f16 x f16 -> f32)
//   - ukl_sme2_mma_bf16: BFMOPA (2-way widening bf16 x bf16 -> f32)
//   - ukl_sme2_mma_i8  : SMOPA  (4-way widening i8 x i8 -> i32)
//   - ukl_sme2_mma_b1  : BMOPA  (32-way 1-bit AND-popcount -> i32 via XNOR identity)

#include <arm_sme.h>
#include <stdint.h>
#include <string.h>

// Query the hardware streaming vector length in 32-bit words (16 on Apple M4/M5 512-bit SME2).
__arm_locally_streaming uint32_t ukl_sme2_svl_u32(void) {
    return (uint32_t)svcntw();
}

// C[16x16 f32] += A[16xK f32] * B[Kx16 f32], row-major.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_mma_f32(float *c, const float *a, uint32_t lda, const float *b, uint32_t ldb, uint32_t k) {
    svbool_t p = svptrue_b32();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_f32_m(0, r, p, svld1_f32(p, c + r * 16));
    }
    float acol[16];
    for (uint32_t kk = 0; kk < k; kk++) {
        for (uint32_t r = 0; r < 16; r++) {
            acol[r] = a[r * lda + kk];
        }
        svfloat32_t va = svld1_f32(p, acol);
        svfloat32_t vb = svld1_f32(p, b + kk * ldb);
        svmopa_za32_f32_m(0, p, p, va, vb);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_f32(p, c + r * 16, svread_hor_za32_f32_m(svundef_f32(), p, 0, r));
    }
}

// C[16x16 f32] += A[16xK f16] * B[Kx16 f16], row-major (2-way widening FMOPA).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_mma_f16(float *c, const float16_t *a, uint32_t lda, const float16_t *b, uint32_t ldb, uint32_t k) {
    svbool_t p32 = svptrue_b32();
    svbool_t p16 = svptrue_b16();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_f32_m(0, r, p32, svld1_f32(p32, c + r * 16));
    }
    float16_t apack[32];
    float16_t bpack[32];
    float16_t zero = (float16_t)0;
    for (uint32_t kk = 0; kk < k; kk += 2) {
        int has1 = (kk + 1 < k);
        for (uint32_t r = 0; r < 16; r++) {
            apack[2 * r]     = a[r * lda + kk];
            apack[2 * r + 1] = has1 ? a[r * lda + kk + 1] : zero;
        }
        for (uint32_t j = 0; j < 16; j++) {
            bpack[2 * j]     = b[kk * ldb + j];
            bpack[2 * j + 1] = has1 ? b[(kk + 1) * ldb + j] : zero;
        }
        svfloat16_t va = svld1_f16(p16, apack);
        svfloat16_t vb = svld1_f16(p16, bpack);
        svmopa_za32_f16_m(0, p16, p16, va, vb);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_f32(p32, c + r * 16, svread_hor_za32_f32_m(svundef_f32(), p32, 0, r));
    }
}

// C[16x16 f32] += A[16xK bf16] * B[Kx16 bf16], row-major (2-way widening BFMOPA).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_mma_bf16(float *c, const bfloat16_t *a, uint32_t lda, const bfloat16_t *b, uint32_t ldb, uint32_t k) {
    svbool_t p32 = svptrue_b32();
    svbool_t p16 = svptrue_b16();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_f32_m(0, r, p32, svld1_f32(p32, c + r * 16));
    }
    bfloat16_t apack[32];
    bfloat16_t bpack[32];
    bfloat16_t zero;
    uint16_t zero_bits = 0;
    memcpy(&zero, &zero_bits, sizeof(zero));
    for (uint32_t kk = 0; kk < k; kk += 2) {
        int has1 = (kk + 1 < k);
        for (uint32_t r = 0; r < 16; r++) {
            apack[2 * r]     = a[r * lda + kk];
            apack[2 * r + 1] = has1 ? a[r * lda + kk + 1] : zero;
        }
        for (uint32_t j = 0; j < 16; j++) {
            bpack[2 * j]     = b[kk * ldb + j];
            bpack[2 * j + 1] = has1 ? b[(kk + 1) * ldb + j] : zero;
        }
        svbfloat16_t va = svld1_bf16(p16, apack);
        svbfloat16_t vb = svld1_bf16(p16, bpack);
        svmopa_za32_bf16_m(0, p16, p16, va, vb);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_f32(p32, c + r * 16, svread_hor_za32_f32_m(svundef_f32(), p32, 0, r));
    }
}

// C[16x16 i32] += A[16xK i8] * B[Kx16 i8], row-major (4-way widening SMOPA).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_mma_i8(int32_t *c, const int8_t *a, uint32_t lda, const int8_t *b, uint32_t ldb, uint32_t k) {
    svbool_t p32 = svptrue_b32();
    svbool_t p8 = svptrue_b8();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_s32_m(0, r, p32, svld1_s32(p32, c + r * 16));
    }
    int8_t apack[64];
    int8_t bpack[64];
    for (uint32_t kk = 0; kk < k; kk += 4) {
        for (uint32_t r = 0; r < 16; r++) {
            for (uint32_t t = 0; t < 4; t++) {
                apack[4 * r + t] = (kk + t < k) ? a[r * lda + kk + t] : 0;
            }
        }
        for (uint32_t j = 0; j < 16; j++) {
            for (uint32_t t = 0; t < 4; t++) {
                bpack[4 * j + t] = (kk + t < k) ? b[(kk + t) * ldb + j] : 0;
            }
        }
        svint8_t va = svld1_s8(p8, apack);
        svint8_t vb = svld1_s8(p8, bpack);
        svmopa_za32_s8_m(0, p8, p8, va, vb);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_s32(p32, c + r * 16, svread_hor_za32_s32_m(svundef_s32(), p32, 0, r));
    }
}

// C[16x16 i32] += popcount(A[16 x k_words u64] & B[16 x k_words u64]),
// where A row `i` is `a + i * lda` and B column `j` is `b + j * ldb` (BMOPA XNOR identity).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_mma_b1(int32_t *c, const uint64_t *a, uint32_t lda, const uint64_t *b, uint32_t ldb, uint32_t k_words) {
    if (k_words == 0) return;
    svbool_t p32 = svptrue_b32();
    uint32_t k32 = k_words * 2;
    uint32_t apop[16];
    uint32_t bpop[16];
    for (uint32_t i = 0; i < 16; i++) {
        uint32_t s = 0;
        for (uint32_t w = 0; w < k_words; w++) {
            s += (uint32_t)__builtin_popcountll(a[i * lda + w]);
        }
        apop[i] = s - 32u * k32;
    }
    for (uint32_t j = 0; j < 16; j++) {
        uint32_t s = 0;
        for (uint32_t w = 0; w < k_words; w++) {
            s += (uint32_t)__builtin_popcountll(b[j * ldb + w]);
        }
        bpop[j] = s;
    }
    svzero_za();
    svaddva_za32_u32_m(0, p32, p32, svld1_u32(p32, apop));
    svaddha_za32_u32_m(0, p32, p32, svld1_u32(p32, bpop));
    uint32_t aw[16];
    uint32_t bw[16];
    for (uint32_t w = 0; w < k_words; w++) {
        for (uint32_t i = 0; i < 16; i++) aw[i] = (uint32_t)(a[i * lda + w]);
        for (uint32_t j = 0; j < 16; j++) bw[j] = (uint32_t)(b[j * ldb + w]);
        svbmopa_za32_u32_m(0, p32, p32, svld1_u32(p32, aw), svld1_u32(p32, bw));

        for (uint32_t i = 0; i < 16; i++) aw[i] = (uint32_t)(a[i * lda + w] >> 32);
        for (uint32_t j = 0; j < 16; j++) bw[j] = (uint32_t)(b[j * ldb + w] >> 32);
        svbmopa_za32_u32_m(0, p32, p32, svld1_u32(p32, aw), svld1_u32(p32, bw));
    }
    for (uint32_t r = 0; r < 16; r++) {
        svuint32_t xnor_sum = svread_hor_za32_u32_m(svundef_u32(), p32, 0, r);
        svint32_t and_cnt = svreinterpret_s32_u32(svlsr_n_u32_x(p32, xnor_sum, 1));
        svint32_t cur = svld1_s32(p32, c + r * 16);
        svst1_s32(p32, c + r * 16, svadd_s32_x(p32, cur, and_cnt));
    }
}

// ============================================================================
// P4: Apple SME2 512-bit Streaming SVE2 non-GEMM vector kernels
// Every instruction below is strictly legal in Streaming SVE2 mode (Apple M4/M5).
// ============================================================================

// Per-lane 32-bit popcount: dst[i] = popcount(src[i]), 16 u32/op with predicated tail.
__arm_locally_streaming
void ukl_sme2_popcnt_u32(uint32_t *dst, const uint32_t *src, size_t n) {
    size_t vl = svcntw();
    for (size_t i = 0; i < n; i += vl) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svuint32_t v = svld1_u32(pg, src + i);
        svst1_u32(pg, dst + i, svcnt_u32_x(pg, v));
    }
}

// Total set-bit count across a u64 slice: 512-bit streaming svcnt_u64_x, 4x unrolled.
__arm_locally_streaming
uint64_t ukl_sme2_popcnt_sum_u64(const uint64_t *src, size_t n) {
    size_t vl = svcntd();
    svbool_t pt = svptrue_b64();
    svuint64_t acc0 = svdup_u64(0);
    svuint64_t acc1 = svdup_u64(0);
    svuint64_t acc2 = svdup_u64(0);
    svuint64_t acc3 = svdup_u64(0);
    size_t i = 0;
    size_t step4 = vl * 4;
    for (; i + step4 <= n; i += step4) {
        acc0 = svadd_u64_x(pt, acc0, svcnt_u64_x(pt, svld1_u64(pt, src + i)));
        acc1 = svadd_u64_x(pt, acc1, svcnt_u64_x(pt, svld1_u64(pt, src + i + vl)));
        acc2 = svadd_u64_x(pt, acc2, svcnt_u64_x(pt, svld1_u64(pt, src + i + vl * 2)));
        acc3 = svadd_u64_x(pt, acc3, svcnt_u64_x(pt, svld1_u64(pt, src + i + vl * 3)));
    }
    svuint64_t acc = svadd_u64_x(pt, svadd_u64_x(pt, acc0, acc1), svadd_u64_x(pt, acc2, acc3));
    for (; i < n; i += vl) {
        svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
        acc = svadd_u64_m(pg, acc, svcnt_u64_x(pg, svld1_u64(pg, src + i)));
    }
    return svaddv_u64(pt, acc);
}

// 512-bit streaming inclusive prefix sum over u32 slice (16-lane Hillis-Steele using svext_u32,
// keeping the carry vector 100% inside the 512-bit Z register file via svdup_lane_u32 — zero
// SME->GPR transfers in the hot loop!).
__arm_locally_streaming
void ukl_sme2_prefix_sum_u32(uint32_t *dst, const uint32_t *src, size_t n) {
    // Assumes 512-bit SVL (svcntw() == 16), checked by caller via sme2_available().
    svbool_t pt = svptrue_b32();
    svuint32_t zero = svdup_u32(0);
    svuint32_t carry = zero;
    size_t i = 0;
    for (; i + 16 <= n; i += 16) {
        svuint32_t v = svld1_u32(pt, src + i);
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 15));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 14));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 12));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 8));
        v = svadd_u32_x(pt, v, carry);
        svst1_u32(pt, dst + i, v);
        carry = svdup_lane_u32(v, 15);
    }
    if (i < n) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svuint32_t v = svld1_u32(pg, src + i);
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 15));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 14));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 12));
        v = svadd_u32_x(pt, v, svext_u32(zero, v, 8));
        v = svadd_u32_x(pt, v, carry);
        svst1_u32(pg, dst + i, v);
    }
}

// 512-bit streaming byte equality count: 64 bytes per cycle via svcmpeq_n_u8 + svcntp_b8.
__arm_locally_streaming
size_t ukl_sme2_count_eq_u8(const uint8_t *src, size_t n, uint8_t needle) {
    size_t vl = svcntb();
    svbool_t pt = svptrue_b8();
    size_t total = 0;
    size_t i = 0;
    size_t step4 = vl * 4;
    for (; i + step4 <= n; i += step4) {
        total += (size_t)svcntp_b8(pt, svcmpeq_n_u8(pt, svld1_u8(pt, src + i), needle));
        total += (size_t)svcntp_b8(pt, svcmpeq_n_u8(pt, svld1_u8(pt, src + i + vl), needle));
        total += (size_t)svcntp_b8(pt, svcmpeq_n_u8(pt, svld1_u8(pt, src + i + vl * 2), needle));
        total += (size_t)svcntp_b8(pt, svcmpeq_n_u8(pt, svld1_u8(pt, src + i + vl * 3), needle));
    }
    for (; i < n; i += vl) {
        svbool_t pg = svwhilelt_b8((uint64_t)i, (uint64_t)n);
        total += (size_t)svcntp_b8(pg, svcmpeq_n_u8(pg, svld1_u8(pg, src + i), needle));
    }
    return total;
}

// 512-bit streaming fused multiply-add: dst[i] = a[i] * b[i] + c[i], 16 f32/op, 4x unrolled.
__arm_locally_streaming
void ukl_sme2_fma_f32(float *dst, const float *a, const float *b, const float *c, size_t n) {
    size_t vl = svcntw();
    svbool_t pt = svptrue_b32();
    size_t i = 0;
    size_t step4 = vl * 4;
    for (; i + step4 <= n; i += step4) {
        svst1_f32(pt, dst + i,          svmla_f32_x(pt, svld1_f32(pt, c + i),          svld1_f32(pt, a + i),          svld1_f32(pt, b + i)));
        svst1_f32(pt, dst + i + vl,     svmla_f32_x(pt, svld1_f32(pt, c + i + vl),     svld1_f32(pt, a + i + vl),     svld1_f32(pt, b + i + vl)));
        svst1_f32(pt, dst + i + vl * 2, svmla_f32_x(pt, svld1_f32(pt, c + i + vl * 2), svld1_f32(pt, a + i + vl * 2), svld1_f32(pt, b + i + vl * 2)));
        svst1_f32(pt, dst + i + vl * 3, svmla_f32_x(pt, svld1_f32(pt, c + i + vl * 3), svld1_f32(pt, a + i + vl * 3), svld1_f32(pt, b + i + vl * 3)));
    }
    for (; i < n; i += vl) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svst1_f32(pg, dst + i, svmla_f32_x(pg, svld1_f32(pg, c + i), svld1_f32(pg, a + i), svld1_f32(pg, b + i)));
    }
}

// 512-bit streaming 3-way XOR: dst[i] = a[i] ^ b[i] ^ c[i], 16 u32/op via sveor3_u32.
__arm_locally_streaming
void ukl_sme2_eor3_u32(uint32_t *dst, const uint32_t *a, const uint32_t *b, const uint32_t *c, size_t n) {
    size_t vl = svcntw();
    for (size_t i = 0; i < n; i += vl) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svuint32_t va = svld1_u32(pg, a + i);
        svuint32_t vb = svld1_u32(pg, b + i);
        svuint32_t vc = svld1_u32(pg, c + i);
        svst1_u32(pg, dst + i, sveor3_u32(va, vb, vc));
    }
}

// ============================================================================
// P5: Hardware 16x16 u32 & 64x64 u8 Transpose + AoS<->SoA on Apple SME2 ZA
// ============================================================================

// Hardware 16x16 u32 matrix transpose via ZA horizontal write -> vertical read (32 ops total).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_transpose_16x16_u32(uint32_t *dst, uint32_t dst_stride, const uint32_t *src, uint32_t src_stride) {
    svbool_t p32 = svptrue_b32();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_u32_m(0, r, p32, svld1_u32(p32, src + (size_t)r * src_stride));
    }
    for (uint32_t c = 0; c < 16; c++) {
        svst1_u32(p32, dst + (size_t)c * dst_stride, svread_ver_za32_u32_m(svundef_u32(), p32, 0, c));
    }
}

// Batched 16x16 u32 transpose of `num_tiles` contiguous 256-u32 tiles in ONE smstart/smstop session.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_transpose_16x16_u32_batch(uint32_t *dst, const uint32_t *src, size_t num_tiles) {
    svbool_t p32 = svptrue_b32();
    for (size_t t = 0; t < num_tiles; t++) {
        const uint32_t *s = src + t * 256;
        uint32_t *d = dst + t * 256;
        for (uint32_t r = 0; r < 16; r++) {
            svwrite_hor_za32_u32_m(0, r, p32, svld1_u32(p32, s + r * 16));
        }
        for (uint32_t c = 0; c < 16; c++) {
            svst1_u32(p32, d + c * 16, svread_ver_za32_u32_m(svundef_u32(), p32, 0, c));
        }
    }
}

// Hardware 64x64 u8 matrix transpose via ZA horizontal write -> vertical read (128 ops total).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_transpose_64x64_u8(uint8_t *dst, uint32_t dst_stride, const uint8_t *src, uint32_t src_stride) {
    svbool_t p8 = svptrue_b8();
    for (uint32_t r = 0; r < 64; r++) {
        svwrite_hor_za8_u8_m(0, r, p8, svld1_u8(p8, src + (size_t)r * src_stride));
    }
    for (uint32_t c = 0; c < 64; c++) {
        svst1_u8(p8, dst + (size_t)c * dst_stride, svread_ver_za8_u8_m(svundef_u8(), p8, 0, c));
    }
}

// Batched 64x64 u8 transpose of `num_tiles` contiguous 4KB tiles in ONE smstart/smstop session.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_transpose_64x64_u8_batch(uint8_t *dst, const uint8_t *src, size_t num_tiles) {
    svbool_t p8 = svptrue_b8();
    for (size_t t = 0; t < num_tiles; t++) {
        const uint8_t *s = src + t * 4096;
        uint8_t *d = dst + t * 4096;
        for (uint32_t r = 0; r < 64; r++) {
            svwrite_hor_za8_u8_m(0, r, p8, svld1_u8(p8, s + r * 64));
        }
        for (uint32_t c = 0; c < 64; c++) {
            svst1_u8(p8, d + c * 64, svread_ver_za8_u8_m(svundef_u8(), p8, 0, c));
        }
    }
}

// Hardware 4-field AoS -> SoA unpack of `n` 4-word structs (64 u32 / 256 B per svld4_u32).
__arm_locally_streaming
void ukl_sme2_aos4_to_soa4_u32(
    uint32_t *out0, uint32_t *out1, uint32_t *out2, uint32_t *out3,
    const uint32_t *src, size_t n
) {
    size_t vl = svcntw();
    for (size_t i = 0; i < n; i += vl) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svuint32x4_t t = svld4_u32(pg, src + i * 4);
        svst1_u32(pg, out0 + i, svget4_u32(t, 0));
        svst1_u32(pg, out1 + i, svget4_u32(t, 1));
        svst1_u32(pg, out2 + i, svget4_u32(t, 2));
        svst1_u32(pg, out3 + i, svget4_u32(t, 3));
    }
}

// Hardware 4-field SoA -> AoS pack of `n` 4-word structs (64 u32 / 256 B per svst4_u32).
__arm_locally_streaming
void ukl_sme2_soa4_to_aos4_u32(
    uint32_t *dst,
    const uint32_t *in0, const uint32_t *in1, const uint32_t *in2, const uint32_t *in3,
    size_t n
) {
    size_t vl = svcntw();
    for (size_t i = 0; i < n; i += vl) {
        svbool_t pg = svwhilelt_b32((uint64_t)i, (uint64_t)n);
        svuint32x4_t t = svcreate4_u32(
            svld1_u32(pg, in0 + i),
            svld1_u32(pg, in1 + i),
            svld1_u32(pg, in2 + i),
            svld1_u32(pg, in3 + i)
        );
        svst4_u32(pg, dst + i * 4, t);
    }
}

// ============================================================================
// P6: Hardware 64-byte LUT Classification (svtbl_u8 & svtbl2_u8)
// ============================================================================

// 4-bit nibble LUT classification: dst[i] = lut16[src[i] & 0x0F], 64 bytes/op.
__arm_locally_streaming
void ukl_sme2_classify_u4(uint8_t *dst, const uint8_t *src, size_t n, const uint8_t lut16[16]) {
    size_t vl = svcntb();
    svbool_t pt = svptrue_b8();
    svuint8_t tbl = svld1_u8(svwhilelt_b8((uint64_t)0, (uint64_t)16), lut16);
    svuint8_t mask = svdup_u8(0x0F);
    size_t i = 0;
    size_t step4 = vl * 4;
    for (; i + step4 <= n; i += step4) {
        svst1_u8(pt, dst + i,          svtbl_u8(tbl, svand_u8_x(pt, svld1_u8(pt, src + i),          mask)));
        svst1_u8(pt, dst + i + vl,     svtbl_u8(tbl, svand_u8_x(pt, svld1_u8(pt, src + i + vl),     mask)));
        svst1_u8(pt, dst + i + vl * 2, svtbl_u8(tbl, svand_u8_x(pt, svld1_u8(pt, src + i + vl * 2), mask)));
        svst1_u8(pt, dst + i + vl * 3, svtbl_u8(tbl, svand_u8_x(pt, svld1_u8(pt, src + i + vl * 3), mask)));
    }
    for (; i < n; i += vl) {
        svbool_t pg = svwhilelt_b8((uint64_t)i, (uint64_t)n);
        svst1_u8(pg, dst + i, svtbl_u8(tbl, svand_u8_x(pg, svld1_u8(pg, src + i), mask)));
    }
}

// Full 128-entry ASCII LUT classification in ONE 512-bit instruction per 64 bytes (svtbl2_u8):
// dst[i] = src[i] < 128 ? lut128[src[i]] : 0.
__arm_locally_streaming
void ukl_sme2_classify_ascii128(uint8_t *dst, const uint8_t *src, size_t n, const uint8_t lut128[128]) {
    size_t vl = svcntb();
    svbool_t pt = svptrue_b8();
    svuint8x2_t tbl = svcreate2_u8(svld1_u8(pt, lut128), svld1_u8(pt, lut128 + 64));
    size_t i = 0;
    size_t step4 = vl * 4;
    for (; i + step4 <= n; i += step4) {
        svst1_u8(pt, dst + i,          svtbl2_u8(tbl, svld1_u8(pt, src + i)));
        svst1_u8(pt, dst + i + vl,     svtbl2_u8(tbl, svld1_u8(pt, src + i + vl)));
        svst1_u8(pt, dst + i + vl * 2, svtbl2_u8(tbl, svld1_u8(pt, src + i + vl * 2)));
        svst1_u8(pt, dst + i + vl * 3, svtbl2_u8(tbl, svld1_u8(pt, src + i + vl * 3)));
    }
    for (; i < n; i += vl) {
        svbool_t pg = svwhilelt_b8((uint64_t)i, (uint64_t)n);
        svst1_u8(pg, dst + i, svtbl2_u8(tbl, svld1_u8(pg, src + i)));
    }
}

// ============================================================================
// P8: Parallel 16x16 Prefix Scan via SME2 ZA (16 independent rows simultaneously)
// ============================================================================

// Computes 16 independent 16-element exact u32 inclusive prefix sums simultaneously:
// dst[r][c] = sum_{k=0..=c} src[r][k] for r in 0..16, c in 0..16.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_scan16_rows_u32(uint32_t *dst, uint32_t dst_stride, const uint32_t *src, uint32_t src_stride) {
    svbool_t p32 = svptrue_b32();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_u32_m(0, r, p32, svld1_u32(p32, src + (size_t)r * src_stride));
    }
    svuint32_t acc = svread_ver_za32_u32_m(svundef_u32(), p32, 0, 0);
    for (uint32_t c = 1; c < 16; c++) {
        svuint32_t col = svread_ver_za32_u32_m(svundef_u32(), p32, 0, c);
        acc = svadd_u32_x(p32, acc, col);
        svwrite_ver_za32_u32_m(0, c, p32, acc);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_u32(p32, dst + (size_t)r * dst_stride, svread_hor_za32_u32_m(svundef_u32(), p32, 0, r));
    }
}

// Batched 16x16 parallel u32 prefix scan across `num_tiles` contiguous 256-u32 tiles:
// 4-row unrolled 512-bit Streaming SVE2 Hillis-Steele scan (zero ZA round-trips, full 4x ILP).
__arm_locally_streaming
void ukl_sme2_scan16_rows_u32_batch(uint32_t *dst, const uint32_t *src, size_t num_tiles) {
    svbool_t pt = svptrue_b32();
    svuint32_t zero = svdup_u32(0);
    size_t rows = num_tiles * 16;
    for (size_t r = 0; r < rows; r += 4) {
        svuint32_t v0 = svld1_u32(pt, src + (r + 0) * 16);
        svuint32_t v1 = svld1_u32(pt, src + (r + 1) * 16);
        svuint32_t v2 = svld1_u32(pt, src + (r + 2) * 16);
        svuint32_t v3 = svld1_u32(pt, src + (r + 3) * 16);

        v0 = svadd_u32_x(pt, v0, svext_u32(zero, v0, 15));
        v1 = svadd_u32_x(pt, v1, svext_u32(zero, v1, 15));
        v2 = svadd_u32_x(pt, v2, svext_u32(zero, v2, 15));
        v3 = svadd_u32_x(pt, v3, svext_u32(zero, v3, 15));

        v0 = svadd_u32_x(pt, v0, svext_u32(zero, v0, 14));
        v1 = svadd_u32_x(pt, v1, svext_u32(zero, v1, 14));
        v2 = svadd_u32_x(pt, v2, svext_u32(zero, v2, 14));
        v3 = svadd_u32_x(pt, v3, svext_u32(zero, v3, 14));

        v0 = svadd_u32_x(pt, v0, svext_u32(zero, v0, 12));
        v1 = svadd_u32_x(pt, v1, svext_u32(zero, v1, 12));
        v2 = svadd_u32_x(pt, v2, svext_u32(zero, v2, 12));
        v3 = svadd_u32_x(pt, v3, svext_u32(zero, v3, 12));

        v0 = svadd_u32_x(pt, v0, svext_u32(zero, v0, 8));
        v1 = svadd_u32_x(pt, v1, svext_u32(zero, v1, 8));
        v2 = svadd_u32_x(pt, v2, svext_u32(zero, v2, 8));
        v3 = svadd_u32_x(pt, v3, svext_u32(zero, v3, 8));

        svst1_u32(pt, dst + (r + 0) * 16, v0);
        svst1_u32(pt, dst + (r + 1) * 16, v1);
        svst1_u32(pt, dst + (r + 2) * 16, v2);
        svst1_u32(pt, dst + (r + 3) * 16, v3);
    }
}

// Computes 16 independent 16-element f32 inclusive prefix sums simultaneously via ZA vertical scan.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_scan16_rows_f32(float *dst, uint32_t dst_stride, const float *src, uint32_t src_stride) {
    svbool_t p32 = svptrue_b32();
    for (uint32_t r = 0; r < 16; r++) {
        svwrite_hor_za32_f32_m(0, r, p32, svld1_f32(p32, src + (size_t)r * src_stride));
    }
    svfloat32_t acc = svread_ver_za32_f32_m(svundef_f32(), p32, 0, 0);
    for (uint32_t c = 1; c < 16; c++) {
        svfloat32_t col = svread_ver_za32_f32_m(svundef_f32(), p32, 0, c);
        acc = svadd_f32_x(p32, acc, col);
        svwrite_ver_za32_f32_m(0, c, p32, acc);
    }
    for (uint32_t r = 0; r < 16; r++) {
        svst1_f32(p32, dst + (size_t)r * dst_stride, svread_hor_za32_f32_m(svundef_f32(), p32, 0, r));
    }
}

// Batched 16x16 parallel f32 prefix scan across `num_tiles` contiguous 256-f32 tiles:
// 4-row unrolled 512-bit Streaming SVE2 Hillis-Steele scan (full 4x ILP).
__arm_locally_streaming
void ukl_sme2_scan16_rows_f32_batch(float *dst, const float *src, size_t num_tiles) {
    svbool_t pt = svptrue_b32();
    svfloat32_t zero = svdup_f32(0.0f);
    size_t rows = num_tiles * 16;
    for (size_t r = 0; r < rows; r += 4) {
        svfloat32_t v0 = svld1_f32(pt, src + (r + 0) * 16);
        svfloat32_t v1 = svld1_f32(pt, src + (r + 1) * 16);
        svfloat32_t v2 = svld1_f32(pt, src + (r + 2) * 16);
        svfloat32_t v3 = svld1_f32(pt, src + (r + 3) * 16);

        v0 = svadd_f32_x(pt, v0, svext_f32(zero, v0, 15));
        v1 = svadd_f32_x(pt, v1, svext_f32(zero, v1, 15));
        v2 = svadd_f32_x(pt, v2, svext_f32(zero, v2, 15));
        v3 = svadd_f32_x(pt, v3, svext_f32(zero, v3, 15));

        v0 = svadd_f32_x(pt, v0, svext_f32(zero, v0, 14));
        v1 = svadd_f32_x(pt, v1, svext_f32(zero, v1, 14));
        v2 = svadd_f32_x(pt, v2, svext_f32(zero, v2, 14));
        v3 = svadd_f32_x(pt, v3, svext_f32(zero, v3, 14));

        v0 = svadd_f32_x(pt, v0, svext_f32(zero, v0, 12));
        v1 = svadd_f32_x(pt, v1, svext_f32(zero, v1, 12));
        v2 = svadd_f32_x(pt, v2, svext_f32(zero, v2, 12));
        v3 = svadd_f32_x(pt, v3, svext_f32(zero, v3, 12));

        v0 = svadd_f32_x(pt, v0, svext_f32(zero, v0, 8));
        v1 = svadd_f32_x(pt, v1, svext_f32(zero, v1, 8));
        v2 = svadd_f32_x(pt, v2, svext_f32(zero, v2, 8));
        v3 = svadd_f32_x(pt, v3, svext_f32(zero, v3, 8));

        svst1_f32(pt, dst + (r + 0) * 16, v0);
        svst1_f32(pt, dst + (r + 1) * 16, v1);
        svst1_f32(pt, dst + (r + 2) * 16, v2);
        svst1_f32(pt, dst + (r + 3) * 16, v3);
    }
}
