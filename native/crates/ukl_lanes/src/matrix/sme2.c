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
