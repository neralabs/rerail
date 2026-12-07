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

// 64x64xK Level-2 GEMM tiles using all 4 ZA tiles (za0..za3) in a single streaming region.
// Preserves exact K accumulation order of `ukl_sme2_mma_*` (bit-exact with Level-1 reference).
__arm_locally_streaming __arm_new("za")
void ukl_sme2_gemm_tile_f16(
    float *c, uint32_t ldc, uint32_t lc,
    const float16_t *a, uint32_t lda, uint32_t la,
    const float16_t *b, uint32_t ldb, uint32_t lb,
    uint32_t k
) {
    svbool_t p32 = svptrue_b32();
    svbool_t p16 = svptrue_b16();
    svbool_t p16_16 = svwhilelt_b16(0u, 16u);
    svfloat16_t zf16 = svdup_f16((float16_t)0);
    float16_t zero = (float16_t)0;
    float16_t apack[32];
    float16_t bpack[4][32];

    for (uint32_t bi = 0; bi < 4; bi++) {
        uint32_t row0 = bi * 16;
        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                float *cr = c + (size_t)(row0 + r) * ldc;
                svwrite_hor_za32_f32_m(0, r, p32, svld1_f32(p32, cr + 0));
                svwrite_hor_za32_f32_m(1, r, p32, svld1_f32(p32, cr + 16));
                svwrite_hor_za32_f32_m(2, r, p32, svld1_f32(p32, cr + 32));
                svwrite_hor_za32_f32_m(3, r, p32, svld1_f32(p32, cr + 48));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svwrite_ver_za32_f32_m(0, col, p32, svld1_f32(p32, c + (size_t)(0  + col) * ldc + row0));
                svwrite_ver_za32_f32_m(1, col, p32, svld1_f32(p32, c + (size_t)(16 + col) * ldc + row0));
                svwrite_ver_za32_f32_m(2, col, p32, svld1_f32(p32, c + (size_t)(32 + col) * ldc + row0));
                svwrite_ver_za32_f32_m(3, col, p32, svld1_f32(p32, c + (size_t)(48 + col) * ldc + row0));
            }
        }

        for (uint32_t kk = 0; kk < k; kk += 2) {
            int has1 = (kk + 1 < k);
            svfloat16_t va;
            if (la != 0) {
                svfloat16_t a0 = svld1_f16(p16_16, a + (size_t)kk * lda + row0);
                svfloat16_t a1 = has1 ? svld1_f16(p16_16, a + (size_t)(kk + 1) * lda + row0) : zf16;
                va = svzip1_f16(a0, a1);
            } else {
                for (uint32_t r = 0; r < 16; r++) {
                    const float16_t *ar = a + (size_t)(row0 + r) * lda + kk;
                    apack[2 * r]     = ar[0];
                    apack[2 * r + 1] = has1 ? ar[1] : zero;
                }
                va = svld1_f16(p16, apack);
            }

            svfloat16_t vb0, vb1, vb2, vb3;
            if (lb == 0) {
                const float16_t *br0 = b + (size_t)kk * ldb;
                svfloat16_t b0l = svld1_f16(p16, br0);
                svfloat16_t b0h = svld1_f16(p16, br0 + 32);
                svfloat16_t b1l = has1 ? svld1_f16(p16, br0 + ldb) : zf16;
                svfloat16_t b1h = has1 ? svld1_f16(p16, br0 + ldb + 32) : zf16;
                vb0 = svzip1_f16(b0l, b1l);
                vb1 = svzip2_f16(b0l, b1l);
                vb2 = svzip1_f16(b0h, b1h);
                vb3 = svzip2_f16(b0h, b1h);
            } else {
                for (uint32_t bj = 0; bj < 4; bj++) {
                    for (uint32_t j = 0; j < 16; j++) {
                        const float16_t *bc = b + (size_t)(bj * 16 + j) * ldb + kk;
                        bpack[bj][2 * j]     = bc[0];
                        bpack[bj][2 * j + 1] = has1 ? bc[1] : zero;
                    }
                }
                vb0 = svld1_f16(p16, bpack[0]);
                vb1 = svld1_f16(p16, bpack[1]);
                vb2 = svld1_f16(p16, bpack[2]);
                vb3 = svld1_f16(p16, bpack[3]);
            }

            svmopa_za32_f16_m(0, p16, p16, va, vb0);
            svmopa_za32_f16_m(1, p16, p16, va, vb1);
            svmopa_za32_f16_m(2, p16, p16, va, vb2);
            svmopa_za32_f16_m(3, p16, p16, va, vb3);
        }

        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                float *cr = c + (size_t)(row0 + r) * ldc;
                svst1_f32(p32, cr + 0,  svread_hor_za32_f32_m(svundef_f32(), p32, 0, r));
                svst1_f32(p32, cr + 16, svread_hor_za32_f32_m(svundef_f32(), p32, 1, r));
                svst1_f32(p32, cr + 32, svread_hor_za32_f32_m(svundef_f32(), p32, 2, r));
                svst1_f32(p32, cr + 48, svread_hor_za32_f32_m(svundef_f32(), p32, 3, r));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svst1_f32(p32, c + (size_t)(0  + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 0, col));
                svst1_f32(p32, c + (size_t)(16 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 1, col));
                svst1_f32(p32, c + (size_t)(32 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 2, col));
                svst1_f32(p32, c + (size_t)(48 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 3, col));
            }
        }
    }
}

__arm_locally_streaming __arm_new("za")
void ukl_sme2_gemm_tile_bf16(
    float *c, uint32_t ldc, uint32_t lc,
    const bfloat16_t *a, uint32_t lda, uint32_t la,
    const bfloat16_t *b, uint32_t ldb, uint32_t lb,
    uint32_t k
) {
    svbool_t p32 = svptrue_b32();
    svbool_t p16 = svptrue_b16();
    svbool_t p16_16 = svwhilelt_b16(0u, 16u);
    bfloat16_t zero;
    uint16_t zero_bits = 0;
    memcpy(&zero, &zero_bits, sizeof(zero));
    svbfloat16_t zbf16 = svdup_bf16(zero);
    bfloat16_t apack[32];
    bfloat16_t bpack[4][32];

    for (uint32_t bi = 0; bi < 4; bi++) {
        uint32_t row0 = bi * 16;
        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                float *cr = c + (size_t)(row0 + r) * ldc;
                svwrite_hor_za32_f32_m(0, r, p32, svld1_f32(p32, cr + 0));
                svwrite_hor_za32_f32_m(1, r, p32, svld1_f32(p32, cr + 16));
                svwrite_hor_za32_f32_m(2, r, p32, svld1_f32(p32, cr + 32));
                svwrite_hor_za32_f32_m(3, r, p32, svld1_f32(p32, cr + 48));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svwrite_ver_za32_f32_m(0, col, p32, svld1_f32(p32, c + (size_t)(0  + col) * ldc + row0));
                svwrite_ver_za32_f32_m(1, col, p32, svld1_f32(p32, c + (size_t)(16 + col) * ldc + row0));
                svwrite_ver_za32_f32_m(2, col, p32, svld1_f32(p32, c + (size_t)(32 + col) * ldc + row0));
                svwrite_ver_za32_f32_m(3, col, p32, svld1_f32(p32, c + (size_t)(48 + col) * ldc + row0));
            }
        }

        for (uint32_t kk = 0; kk < k; kk += 2) {
            int has1 = (kk + 1 < k);
            svbfloat16_t va;
            if (la != 0) {
                svbfloat16_t a0 = svld1_bf16(p16_16, a + (size_t)kk * lda + row0);
                svbfloat16_t a1 = has1 ? svld1_bf16(p16_16, a + (size_t)(kk + 1) * lda + row0) : zbf16;
                va = svzip1_bf16(a0, a1);
            } else {
                for (uint32_t r = 0; r < 16; r++) {
                    const bfloat16_t *ar = a + (size_t)(row0 + r) * lda + kk;
                    apack[2 * r]     = ar[0];
                    apack[2 * r + 1] = has1 ? ar[1] : zero;
                }
                va = svld1_bf16(p16, apack);
            }

            svbfloat16_t vb0, vb1, vb2, vb3;
            if (lb == 0) {
                const bfloat16_t *br0 = b + (size_t)kk * ldb;
                svbfloat16_t b0l = svld1_bf16(p16, br0);
                svbfloat16_t b0h = svld1_bf16(p16, br0 + 32);
                svbfloat16_t b1l = has1 ? svld1_bf16(p16, br0 + ldb) : zbf16;
                svbfloat16_t b1h = has1 ? svld1_bf16(p16, br0 + ldb + 32) : zbf16;
                vb0 = svzip1_bf16(b0l, b1l);
                vb1 = svzip2_bf16(b0l, b1l);
                vb2 = svzip1_bf16(b0h, b1h);
                vb3 = svzip2_bf16(b0h, b1h);
            } else {
                for (uint32_t bj = 0; bj < 4; bj++) {
                    for (uint32_t j = 0; j < 16; j++) {
                        const bfloat16_t *bc = b + (size_t)(bj * 16 + j) * ldb + kk;
                        bpack[bj][2 * j]     = bc[0];
                        bpack[bj][2 * j + 1] = has1 ? bc[1] : zero;
                    }
                }
                vb0 = svld1_bf16(p16, bpack[0]);
                vb1 = svld1_bf16(p16, bpack[1]);
                vb2 = svld1_bf16(p16, bpack[2]);
                vb3 = svld1_bf16(p16, bpack[3]);
            }

            svmopa_za32_bf16_m(0, p16, p16, va, vb0);
            svmopa_za32_bf16_m(1, p16, p16, va, vb1);
            svmopa_za32_bf16_m(2, p16, p16, va, vb2);
            svmopa_za32_bf16_m(3, p16, p16, va, vb3);
        }

        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                float *cr = c + (size_t)(row0 + r) * ldc;
                svst1_f32(p32, cr + 0,  svread_hor_za32_f32_m(svundef_f32(), p32, 0, r));
                svst1_f32(p32, cr + 16, svread_hor_za32_f32_m(svundef_f32(), p32, 1, r));
                svst1_f32(p32, cr + 32, svread_hor_za32_f32_m(svundef_f32(), p32, 2, r));
                svst1_f32(p32, cr + 48, svread_hor_za32_f32_m(svundef_f32(), p32, 3, r));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svst1_f32(p32, c + (size_t)(0  + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 0, col));
                svst1_f32(p32, c + (size_t)(16 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 1, col));
                svst1_f32(p32, c + (size_t)(32 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 2, col));
                svst1_f32(p32, c + (size_t)(48 + col) * ldc + row0, svread_ver_za32_f32_m(svundef_f32(), p32, 3, col));
            }
        }
    }
}

__arm_locally_streaming __arm_new("za")
void ukl_sme2_gemm_tile_i8(
    int32_t *c, uint32_t ldc, uint32_t lc,
    const int8_t *a, uint32_t lda, uint32_t la,
    const int8_t *b, uint32_t ldb, uint32_t lb,
    uint32_t k
) {
    svbool_t p32 = svptrue_b32();
    svbool_t p8 = svptrue_b8();
    svbool_t p8_16 = svwhilelt_b8(0u, 16u);
    svint8_t zs8 = svdup_s8(0);
    int8_t apack[64];
    int8_t bpack[4][64];

    for (uint32_t bi = 0; bi < 4; bi++) {
        uint32_t row0 = bi * 16;
        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                int32_t *cr = c + (size_t)(row0 + r) * ldc;
                svwrite_hor_za32_s32_m(0, r, p32, svld1_s32(p32, cr + 0));
                svwrite_hor_za32_s32_m(1, r, p32, svld1_s32(p32, cr + 16));
                svwrite_hor_za32_s32_m(2, r, p32, svld1_s32(p32, cr + 32));
                svwrite_hor_za32_s32_m(3, r, p32, svld1_s32(p32, cr + 48));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svwrite_ver_za32_s32_m(0, col, p32, svld1_s32(p32, c + (size_t)(0  + col) * ldc + row0));
                svwrite_ver_za32_s32_m(1, col, p32, svld1_s32(p32, c + (size_t)(16 + col) * ldc + row0));
                svwrite_ver_za32_s32_m(2, col, p32, svld1_s32(p32, c + (size_t)(32 + col) * ldc + row0));
                svwrite_ver_za32_s32_m(3, col, p32, svld1_s32(p32, c + (size_t)(48 + col) * ldc + row0));
            }
        }

        for (uint32_t kk = 0; kk < k; kk += 4) {
            svint8_t va;
            if (la != 0) {
                svint8_t a0 = svld1_s8(p8_16, a + (size_t)kk * lda + row0);
                svint8_t a1 = (kk + 1 < k) ? svld1_s8(p8_16, a + (size_t)(kk + 1) * lda + row0) : zs8;
                svint8_t a2 = (kk + 2 < k) ? svld1_s8(p8_16, a + (size_t)(kk + 2) * lda + row0) : zs8;
                svint8_t a3 = (kk + 3 < k) ? svld1_s8(p8_16, a + (size_t)(kk + 3) * lda + row0) : zs8;
                va = svzip1_s8(svzip1_s8(a0, a2), svzip1_s8(a1, a3));
            } else {
                for (uint32_t r = 0; r < 16; r++) {
                    const int8_t *ar = a + (size_t)(row0 + r) * lda + kk;
                    apack[4 * r + 0] = ar[0];
                    apack[4 * r + 1] = (kk + 1 < k) ? ar[1] : 0;
                    apack[4 * r + 2] = (kk + 2 < k) ? ar[2] : 0;
                    apack[4 * r + 3] = (kk + 3 < k) ? ar[3] : 0;
                }
                va = svld1_s8(p8, apack);
            }

            svint8_t vb0, vb1, vb2, vb3;
            if (lb == 0) {
                const int8_t *br0 = b + (size_t)kk * ldb;
                svint8_t r0 = svld1_s8(p8, br0);
                svint8_t r1 = (kk + 1 < k) ? svld1_s8(p8, br0 + ldb) : zs8;
                svint8_t r2 = (kk + 2 < k) ? svld1_s8(p8, br0 + (size_t)2 * ldb) : zs8;
                svint8_t r3 = (kk + 3 < k) ? svld1_s8(p8, br0 + (size_t)3 * ldb) : zs8;
                svint8_t lo02 = svzip1_s8(r0, r2), hi02 = svzip2_s8(r0, r2);
                svint8_t lo13 = svzip1_s8(r1, r3), hi13 = svzip2_s8(r1, r3);
                vb0 = svzip1_s8(lo02, lo13);
                vb1 = svzip2_s8(lo02, lo13);
                vb2 = svzip1_s8(hi02, hi13);
                vb3 = svzip2_s8(hi02, hi13);
            } else {
                for (uint32_t bj = 0; bj < 4; bj++) {
                    for (uint32_t j = 0; j < 16; j++) {
                        const int8_t *bc = b + (size_t)(bj * 16 + j) * ldb + kk;
                        bpack[bj][4 * j + 0] = bc[0];
                        bpack[bj][4 * j + 1] = (kk + 1 < k) ? bc[1] : 0;
                        bpack[bj][4 * j + 2] = (kk + 2 < k) ? bc[2] : 0;
                        bpack[bj][4 * j + 3] = (kk + 3 < k) ? bc[3] : 0;
                    }
                }
                vb0 = svld1_s8(p8, bpack[0]);
                vb1 = svld1_s8(p8, bpack[1]);
                vb2 = svld1_s8(p8, bpack[2]);
                vb3 = svld1_s8(p8, bpack[3]);
            }

            svmopa_za32_s8_m(0, p8, p8, va, vb0);
            svmopa_za32_s8_m(1, p8, p8, va, vb1);
            svmopa_za32_s8_m(2, p8, p8, va, vb2);
            svmopa_za32_s8_m(3, p8, p8, va, vb3);
        }

        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                int32_t *cr = c + (size_t)(row0 + r) * ldc;
                svst1_s32(p32, cr + 0,  svread_hor_za32_s32_m(svundef_s32(), p32, 0, r));
                svst1_s32(p32, cr + 16, svread_hor_za32_s32_m(svundef_s32(), p32, 1, r));
                svst1_s32(p32, cr + 32, svread_hor_za32_s32_m(svundef_s32(), p32, 2, r));
                svst1_s32(p32, cr + 48, svread_hor_za32_s32_m(svundef_s32(), p32, 3, r));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                svst1_s32(p32, c + (size_t)(0  + col) * ldc + row0, svread_ver_za32_s32_m(svundef_s32(), p32, 0, col));
                svst1_s32(p32, c + (size_t)(16 + col) * ldc + row0, svread_ver_za32_s32_m(svundef_s32(), p32, 1, col));
                svst1_s32(p32, c + (size_t)(32 + col) * ldc + row0, svread_ver_za32_s32_m(svundef_s32(), p32, 2, col));
                svst1_s32(p32, c + (size_t)(48 + col) * ldc + row0, svread_ver_za32_s32_m(svundef_s32(), p32, 3, col));
            }
        }
    }
}

__arm_locally_streaming __arm_new("za")
void ukl_sme2_gemm_tile_b1(
    int32_t *c, uint32_t ldc, uint32_t lc,
    const uint64_t *a, uint32_t lda, uint32_t la,
    const uint64_t *b, uint32_t ldb, uint32_t lb,
    uint32_t k_words
) {
    if (k_words == 0) return;
    svbool_t p32 = svptrue_b32();
    uint32_t k32 = k_words * 2;
    uint32_t bpop[4][16];
    for (uint32_t bj = 0; bj < 4; bj++) {
        for (uint32_t j = 0; j < 16; j++) {
            uint32_t col = bj * 16 + j;
            uint32_t s = 0;
            for (uint32_t w = 0; w < k_words; w++) {
                uint64_t word = (lb == 0) ? b[(size_t)w * ldb + col] : b[(size_t)col * ldb + w];
                s += (uint32_t)__builtin_popcountll(word);
            }
            bpop[bj][j] = s;
        }
    }
    svuint32_t vbpop0 = svld1_u32(p32, bpop[0]);
    svuint32_t vbpop1 = svld1_u32(p32, bpop[1]);
    svuint32_t vbpop2 = svld1_u32(p32, bpop[2]);
    svuint32_t vbpop3 = svld1_u32(p32, bpop[3]);

    uint32_t apop[16];
    uint32_t aw0[16], aw1[16];
    uint32_t bw0[4][16], bw1[4][16];

    for (uint32_t bi = 0; bi < 4; bi++) {
        uint32_t row0 = bi * 16;
        for (uint32_t i = 0; i < 16; i++) {
            uint32_t r = row0 + i;
            uint32_t s = 0;
            for (uint32_t w = 0; w < k_words; w++) {
                uint64_t word = (la == 0) ? a[(size_t)r * lda + w] : a[(size_t)w * lda + r];
                s += (uint32_t)__builtin_popcountll(word);
            }
            apop[i] = s - 32u * k32;
        }
        svuint32_t vapop = svld1_u32(p32, apop);
        svzero_za();
        svaddva_za32_u32_m(0, p32, p32, vapop);
        svaddva_za32_u32_m(1, p32, p32, vapop);
        svaddva_za32_u32_m(2, p32, p32, vapop);
        svaddva_za32_u32_m(3, p32, p32, vapop);
        svaddha_za32_u32_m(0, p32, p32, vbpop0);
        svaddha_za32_u32_m(1, p32, p32, vbpop1);
        svaddha_za32_u32_m(2, p32, p32, vbpop2);
        svaddha_za32_u32_m(3, p32, p32, vbpop3);

        for (uint32_t w = 0; w < k_words; w++) {
            for (uint32_t i = 0; i < 16; i++) {
                uint32_t r = row0 + i;
                uint64_t word = (la == 0) ? a[(size_t)r * lda + w] : a[(size_t)w * lda + r];
                aw0[i] = (uint32_t)word;
                aw1[i] = (uint32_t)(word >> 32);
            }
            for (uint32_t bj = 0; bj < 4; bj++) {
                for (uint32_t j = 0; j < 16; j++) {
                    uint32_t col = bj * 16 + j;
                    uint64_t word = (lb == 0) ? b[(size_t)w * ldb + col] : b[(size_t)col * ldb + w];
                    bw0[bj][j] = (uint32_t)word;
                    bw1[bj][j] = (uint32_t)(word >> 32);
                }
            }
            svuint32_t va0 = svld1_u32(p32, aw0);
            svbmopa_za32_u32_m(0, p32, p32, va0, svld1_u32(p32, bw0[0]));
            svbmopa_za32_u32_m(1, p32, p32, va0, svld1_u32(p32, bw0[1]));
            svbmopa_za32_u32_m(2, p32, p32, va0, svld1_u32(p32, bw0[2]));
            svbmopa_za32_u32_m(3, p32, p32, va0, svld1_u32(p32, bw0[3]));

            svuint32_t va1 = svld1_u32(p32, aw1);
            svbmopa_za32_u32_m(0, p32, p32, va1, svld1_u32(p32, bw1[0]));
            svbmopa_za32_u32_m(1, p32, p32, va1, svld1_u32(p32, bw1[1]));
            svbmopa_za32_u32_m(2, p32, p32, va1, svld1_u32(p32, bw1[2]));
            svbmopa_za32_u32_m(3, p32, p32, va1, svld1_u32(p32, bw1[3]));
        }

        if (lc == 0) {
            for (uint32_t r = 0; r < 16; r++) {
                int32_t *cr = c + (size_t)(row0 + r) * ldc;
                svst1_s32(p32, cr + 0,  svadd_s32_x(p32, svld1_s32(p32, cr + 0),  svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_hor_za32_u32_m(svundef_u32(), p32, 0, r), 1))));
                svst1_s32(p32, cr + 16, svadd_s32_x(p32, svld1_s32(p32, cr + 16), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_hor_za32_u32_m(svundef_u32(), p32, 1, r), 1))));
                svst1_s32(p32, cr + 32, svadd_s32_x(p32, svld1_s32(p32, cr + 32), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_hor_za32_u32_m(svundef_u32(), p32, 2, r), 1))));
                svst1_s32(p32, cr + 48, svadd_s32_x(p32, svld1_s32(p32, cr + 48), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_hor_za32_u32_m(svundef_u32(), p32, 3, r), 1))));
            }
        } else {
            for (uint32_t col = 0; col < 16; col++) {
                int32_t *c0 = c + (size_t)(0  + col) * ldc + row0;
                int32_t *c1 = c + (size_t)(16 + col) * ldc + row0;
                int32_t *c2 = c + (size_t)(32 + col) * ldc + row0;
                int32_t *c3 = c + (size_t)(48 + col) * ldc + row0;
                svst1_s32(p32, c0, svadd_s32_x(p32, svld1_s32(p32, c0), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_ver_za32_u32_m(svundef_u32(), p32, 0, col), 1))));
                svst1_s32(p32, c1, svadd_s32_x(p32, svld1_s32(p32, c1), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_ver_za32_u32_m(svundef_u32(), p32, 1, col), 1))));
                svst1_s32(p32, c2, svadd_s32_x(p32, svld1_s32(p32, c2), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_ver_za32_u32_m(svundef_u32(), p32, 2, col), 1))));
                svst1_s32(p32, c3, svadd_s32_x(p32, svld1_s32(p32, c3), svreinterpret_s32_u32(svlsr_n_u32_x(p32, svread_ver_za32_u32_m(svundef_u32(), p32, 3, col), 1))));
            }
        }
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

// 512-bit streaming byte equality bitmask pack (A3): emits 1 u64 bitmask per 64-byte chunk
// of `src[0..n]` (tail bits >= n are 0) and returns total matching byte count.
// Uses svdot_u32(0, eq_01, BITPOS) + svaddp_u32 + svuzp1_{u32,u16,u8} to pack 512 bytes into
// 8 exact contiguous uint64_t masks in ONE Z register!
__arm_locally_streaming
size_t ukl_sme2_find_eq_masks_u8(uint64_t *out_masks, const uint8_t *src, size_t n, uint8_t needle) {
    static const uint8_t BITPOS[64] = {
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
    };
    svbool_t pt = svptrue_b8();
    svbool_t pt32 = svptrue_b32();
    svbool_t pt64 = svptrue_b64();
    svuint8_t bp = svld1_u8(pt, BITPOS);
    svuint8_t one8 = svdup_n_u8(1);
    svuint8_t z8 = svdup_n_u8(0);
    svuint32_t z32 = svdup_n_u32(0);
    size_t total = 0;
    size_t w = 0;
    size_t i = 0;
    for (; i + 512 <= n; i += 512, w += 8) {
        svuint32_t d0 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i),       needle), one8, z8), bp);
        svuint32_t d1 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 64),  needle), one8, z8), bp);
        svuint32_t d2 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 128), needle), one8, z8), bp);
        svuint32_t d3 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 192), needle), one8, z8), bp);
        svuint32_t d4 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 256), needle), one8, z8), bp);
        svuint32_t d5 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 320), needle), one8, z8), bp);
        svuint32_t d6 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 384), needle), one8, z8), bp);
        svuint32_t d7 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, svld1_u8(pt, src + i + 448), needle), one8, z8), bp);

        svuint32_t p02 = svaddp_u32_x(pt32, d0, d2);
        svuint32_t p13 = svaddp_u32_x(pt32, d1, d3);
        svuint32_t p46 = svaddp_u32_x(pt32, d4, d6);
        svuint32_t p57 = svaddp_u32_x(pt32, d5, d7);

        svuint16_t h03 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p02, p13)), svreinterpret_u16_u32(svuzp2_u32(p02, p13)));
        svuint16_t h47 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p46, p57)), svreinterpret_u16_u32(svuzp2_u32(p46, p57)));
        svuint64_t masks = svreinterpret_u64_u8(svuzp1_u8(svreinterpret_u8_u16(h03), svreinterpret_u8_u16(h47)));
        svst1_u64(pt64, out_masks + w, masks);
        total += (size_t)svaddv_u64(pt64, svcnt_u64_x(pt64, masks));
    }
    for (; i < n; i += 64, w += 1) {
        svbool_t pg = svwhilelt_b8((uint64_t)i, (uint64_t)n);
        svuint32_t d = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pg, svld1_u8(pg, src + i), needle), one8, z8), bp);
        svuint32_t p = svaddp_u32_x(pt32, d, d);
        svuint32_t u = svuzp1_u32(p, p);
        svuint16_t h = svuzp1_u16(svreinterpret_u16_u32(u), svreinterpret_u16_u32(u));
        svuint8_t b = svuzp1_u8(svreinterpret_u8_u16(h), svreinterpret_u8_u16(h));
        uint64_t m = svlasta_u64(svwhilelt_b64((uint64_t)0, (uint64_t)0), svreinterpret_u64_u8(b));
        out_masks[w] = m;
        total += (size_t)__builtin_popcountll(m);
    }
    return total;
}

// 512-bit streaming LF/CRLF line-end bitmask pack (A3): computes 8x u64 LF masks and 8x u64 CR
// masks via aligned 64B `svld1_u8` + `svdot_u32` + `svuzp1` and resolves `\r\n` across all 8 u64
// words in 6 Z-register instructions (`svext_u64` + `svlsr`/`svlsl` + `svbic_u64`) — zero stack,
// zero unaligned loads, and fast-skips CR packing on LF-only 512B blocks!
__arm_locally_streaming
size_t ukl_sme2_find_crlf_masks_u8(uint64_t *out_masks, const uint8_t *src, size_t n) {
    static const uint8_t BITPOS[64] = {
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
    };
    svbool_t pt = svptrue_b8();
    svbool_t pt32 = svptrue_b32();
    svbool_t pt64 = svptrue_b64();
    svuint8_t bp = svld1_u8(pt, BITPOS);
    svuint8_t one8 = svdup_n_u8(1);
    svuint8_t z8 = svdup_n_u8(0);
    svuint32_t z32 = svdup_n_u32(0);
    size_t total = 0;
    size_t w = 0;
    size_t i = 0;
    for (; i + 513 <= n; i += 512, w += 8) {
        svuint8_t v0 = svld1_u8(pt, src + i);
        svuint8_t v1 = svld1_u8(pt, src + i + 64);
        svuint8_t v2 = svld1_u8(pt, src + i + 128);
        svuint8_t v3 = svld1_u8(pt, src + i + 192);
        svbool_t cr0 = svcmpeq_n_u8(pt, v0, '\r'), cr1 = svcmpeq_n_u8(pt, v1, '\r');
        svbool_t cr2 = svcmpeq_n_u8(pt, v2, '\r'), cr3 = svcmpeq_n_u8(pt, v3, '\r');
        svuint32_t l0 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v0, '\n'), one8, z8), bp);
        svuint32_t l1 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v1, '\n'), one8, z8), bp);
        svuint32_t l2 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v2, '\n'), one8, z8), bp);
        svuint32_t l3 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v3, '\n'), one8, z8), bp);
        svbool_t any_cr = svorr_b_z(pt, svorr_b_z(pt, cr0, cr1), svorr_b_z(pt, cr2, cr3));

        svuint8_t v4 = svld1_u8(pt, src + i + 256);
        svuint8_t v5 = svld1_u8(pt, src + i + 320);
        svuint8_t v6 = svld1_u8(pt, src + i + 384);
        svuint8_t v7 = svld1_u8(pt, src + i + 448);
        svbool_t cr4 = svcmpeq_n_u8(pt, v4, '\r'), cr5 = svcmpeq_n_u8(pt, v5, '\r');
        svbool_t cr6 = svcmpeq_n_u8(pt, v6, '\r'), cr7 = svcmpeq_n_u8(pt, v7, '\r');
        svuint32_t l4 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v4, '\n'), one8, z8), bp);
        svuint32_t l5 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v5, '\n'), one8, z8), bp);
        svuint32_t l6 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v6, '\n'), one8, z8), bp);
        svuint32_t l7 = svdot_u32(z32, svsel_u8(svcmpeq_n_u8(pt, v7, '\n'), one8, z8), bp);
        any_cr = svorr_b_z(pt, any_cr, svorr_b_z(pt, svorr_b_z(pt, cr4, cr5), svorr_b_z(pt, cr6, cr7)));

        svuint32_t lp02 = svaddp_u32_x(pt32, l0, l2), lp13 = svaddp_u32_x(pt32, l1, l3);
        svuint32_t lp46 = svaddp_u32_x(pt32, l4, l6), lp57 = svaddp_u32_x(pt32, l5, l7);
        svuint16_t lh03 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(lp02, lp13)), svreinterpret_u16_u32(svuzp2_u32(lp02, lp13)));
        svuint16_t lh47 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(lp46, lp57)), svreinterpret_u16_u32(svuzp2_u32(lp46, lp57)));
        svuint64_t masks = svreinterpret_u64_u8(svuzp1_u8(svreinterpret_u8_u16(lh03), svreinterpret_u8_u16(lh47)));

        if (__builtin_expect(svptest_any(pt, any_cr), 0)) {
            svuint32_t c0 = svdot_u32(z32, svsel_u8(cr0, one8, z8), bp);
            svuint32_t c1 = svdot_u32(z32, svsel_u8(cr1, one8, z8), bp);
            svuint32_t c2 = svdot_u32(z32, svsel_u8(cr2, one8, z8), bp);
            svuint32_t c3 = svdot_u32(z32, svsel_u8(cr3, one8, z8), bp);
            svuint32_t c4 = svdot_u32(z32, svsel_u8(cr4, one8, z8), bp);
            svuint32_t c5 = svdot_u32(z32, svsel_u8(cr5, one8, z8), bp);
            svuint32_t c6 = svdot_u32(z32, svsel_u8(cr6, one8, z8), bp);
            svuint32_t c7 = svdot_u32(z32, svsel_u8(cr7, one8, z8), bp);
            svuint32_t cp02 = svaddp_u32_x(pt32, c0, c2), cp13 = svaddp_u32_x(pt32, c1, c3);
            svuint32_t cp46 = svaddp_u32_x(pt32, c4, c6), cp57 = svaddp_u32_x(pt32, c5, c7);
            svuint16_t ch03 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(cp02, cp13)), svreinterpret_u16_u32(svuzp2_u32(cp02, cp13)));
            svuint16_t ch47 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(cp46, cp57)), svreinterpret_u16_u32(svuzp2_u32(cp46, cp57)));
            svuint64_t cr_masks = svreinterpret_u64_u8(svuzp1_u8(svreinterpret_u8_u16(ch03), svreinterpret_u8_u16(ch47)));
            svuint64_t next_word = svext_u64(masks, svdup_n_u64((uint64_t)(src[i + 512] == '\n')), 1);
            svuint64_t next_nl = svorr_u64_x(pt64, svlsr_n_u64_x(pt64, masks, 1), svlsl_n_u64_x(pt64, next_word, 63));
            masks = svorr_u64_x(pt64, masks, svbic_u64_x(pt64, cr_masks, next_nl));
        }
        svst1_u64(pt64, out_masks + w, masks);
        total += (size_t)svaddv_u64(pt64, svcnt_u64_x(pt64, masks));
    }
    for (; i < n; i += 64, w += 1) {
        size_t len = (n - i < 64) ? (n - i) : 64;
        uint64_t nl = 0, cr = 0;
        for (size_t j = 0; j < len; ++j) {
            uint8_t b = src[i + j];
            if (b == '\n') nl |= 1ULL << j;
            else if (b == '\r') cr |= 1ULL << j;
        }
        uint64_t next_nl = (nl >> 1) | ((i + 64 < n && src[i + 64] == '\n') ? (1ULL << 63) : 0ULL);
        uint64_t m = nl | (cr & ~next_nl);
        out_masks[w] = m;
        total += (size_t)__builtin_popcountll(m);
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

// 512-bit streaming 256-entry ByteSet bitmask matcher (for format-16 `code_groups`):
// Tests each code byte against `mem256[b] != 0` (0/1 table) via 512-bit `svtbl2_u8` and packs
// 512 code bytes into 8 exact contiguous uint64_t masks in ONE Z register via `svdot_u32` + `svuzp1`.
// When `has_hi == 0` (common case: matched codes < 128), runs ONE `svtbl2_u8` per 64 bytes!
__arm_locally_streaming
void ukl_sme2_match_byteset256_masks_u8(
    uint64_t *out_masks,
    const uint8_t *codes,
    size_t n,
    const uint8_t *mem256,
    uint32_t has_hi
) {
    static const uint8_t BITPOS[64] = {
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
        1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128,
    };
    svbool_t pt = svptrue_b8();
    svbool_t pt32 = svptrue_b32();
    svbool_t pt64 = svptrue_b64();
    svuint8_t bp = svld1_u8(pt, BITPOS);
    svuint32_t z32 = svdup_n_u32(0);
    svuint8x2_t t_lo = svcreate2_u8(svld1_u8(pt, mem256), svld1_u8(pt, mem256 + 64));
    svuint8x2_t t_hi = has_hi
        ? svcreate2_u8(svld1_u8(pt, mem256 + 128), svld1_u8(pt, mem256 + 192))
        : t_lo;
    size_t i = 0;
    size_t w = 0;
    if (!has_hi) {
        for (; i + 512 <= n; i += 512, w += 8) {
            svuint32_t d0 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i)),       bp);
            svuint32_t d1 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 64)),  bp);
            svuint32_t d2 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 128)), bp);
            svuint32_t d3 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 192)), bp);
            svuint32_t d4 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 256)), bp);
            svuint32_t d5 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 320)), bp);
            svuint32_t d6 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 384)), bp);
            svuint32_t d7 = svdot_u32(z32, svtbl2_u8(t_lo, svld1_u8(pt, codes + i + 448)), bp);

            svuint32_t p02 = svaddp_u32_x(pt32, d0, d2);
            svuint32_t p13 = svaddp_u32_x(pt32, d1, d3);
            svuint32_t p46 = svaddp_u32_x(pt32, d4, d6);
            svuint32_t p57 = svaddp_u32_x(pt32, d5, d7);
            svuint16_t h03 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p02, p13)), svreinterpret_u16_u32(svuzp2_u32(p02, p13)));
            svuint16_t h47 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p46, p57)), svreinterpret_u16_u32(svuzp2_u32(p46, p57)));
            svuint64_t masks = svreinterpret_u64_u8(svuzp1_u8(svreinterpret_u8_u16(h03), svreinterpret_u8_u16(h47)));
            svst1_u64(pt64, out_masks + w, masks);
        }
    } else {
        for (; i + 512 <= n; i += 512, w += 8) {
            svuint8_t v0 = svld1_u8(pt, codes + i);
            svuint8_t v1 = svld1_u8(pt, codes + i + 64);
            svuint8_t v2 = svld1_u8(pt, codes + i + 128);
            svuint8_t v3 = svld1_u8(pt, codes + i + 192);
            svuint8_t v4 = svld1_u8(pt, codes + i + 256);
            svuint8_t v5 = svld1_u8(pt, codes + i + 320);
            svuint8_t v6 = svld1_u8(pt, codes + i + 384);
            svuint8_t v7 = svld1_u8(pt, codes + i + 448);
            svuint32_t d0 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v0), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v0, 128))), bp);
            svuint32_t d1 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v1), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v1, 128))), bp);
            svuint32_t d2 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v2), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v2, 128))), bp);
            svuint32_t d3 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v3), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v3, 128))), bp);
            svuint32_t d4 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v4), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v4, 128))), bp);
            svuint32_t d5 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v5), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v5, 128))), bp);
            svuint32_t d6 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v6), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v6, 128))), bp);
            svuint32_t d7 = svdot_u32(z32, svorr_u8_x(pt, svtbl2_u8(t_lo, v7), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v7, 128))), bp);

            svuint32_t p02 = svaddp_u32_x(pt32, d0, d2);
            svuint32_t p13 = svaddp_u32_x(pt32, d1, d3);
            svuint32_t p46 = svaddp_u32_x(pt32, d4, d6);
            svuint32_t p57 = svaddp_u32_x(pt32, d5, d7);
            svuint16_t h03 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p02, p13)), svreinterpret_u16_u32(svuzp2_u32(p02, p13)));
            svuint16_t h47 = svuzp1_u16(svreinterpret_u16_u32(svuzp1_u32(p46, p57)), svreinterpret_u16_u32(svuzp2_u32(p46, p57)));
            svuint64_t masks = svreinterpret_u64_u8(svuzp1_u8(svreinterpret_u8_u16(h03), svreinterpret_u8_u16(h47)));
            svst1_u64(pt64, out_masks + w, masks);
        }
    }
    for (; i < n; i += 64, w += 1) {
        svbool_t pg = svwhilelt_b8((uint64_t)i, (uint64_t)n);
        svuint8_t v = svld1_u8(pg, codes + i);
        svuint8_t hit = has_hi
            ? svorr_u8_x(pt, svtbl2_u8(t_lo, v), svtbl2_u8(t_hi, svsub_n_u8_x(pt, v, 128)))
            : svtbl2_u8(t_lo, v);
        hit = svsel_u8(pg, hit, svdup_n_u8(0));
        svuint32_t d = svdot_u32(z32, hit, bp);
        svuint32_t p = svaddp_u32_x(pt32, d, d);
        svuint32_t u = svuzp1_u32(p, p);
        svuint16_t h = svuzp1_u16(svreinterpret_u16_u32(u), svreinterpret_u16_u32(u));
        svuint8_t b = svuzp1_u8(svreinterpret_u8_u16(h), svreinterpret_u8_u16(h));
        out_masks[w] = svlasta_u64(svwhilelt_b64((uint64_t)0, (uint64_t)0), svreinterpret_u64_u8(b));
    }
}

// 512-bit SME2 Batcher 16x8 u64 sorting network + ZA 64-bit tile transpose (`setfix::keysort::sort_lanes`):
// Each block holds 128 u64 keys (16 rows x 8 lanes). Native hardware `svmin_u64_x`/`svmax_u64_x`
// executes each of the 63 compare-exchanges in 2 instructions (vs 12 NEON instructions!), and
// ZA 64-bit tile 0 transposes the two 8x8 halves into 8 contiguous sorted 16-element runs.
__arm_locally_streaming __arm_new("za")
void ukl_sme2_sort_u64_blocks_16x8(const uint64_t *src, uint64_t *dst, size_t num_blocks) {
    svbool_t pt = svptrue_b64();
    #define UKL_CE(a, b) do { \
        svuint64_t _x = (a), _y = (b); \
        (a) = svmin_u64_x(pt, _x, _y); \
        (b) = svmax_u64_x(pt, _x, _y); \
    } while (0)

    for (size_t b = 0; b < num_blocks; ++b) {
        const uint64_t *s = src + b * 128;
        uint64_t *d = dst + b * 128;
        svuint64_t v0  = svld1_u64(pt, s +   0);
        svuint64_t v1  = svld1_u64(pt, s +   8);
        svuint64_t v2  = svld1_u64(pt, s +  16);
        svuint64_t v3  = svld1_u64(pt, s +  24);
        svuint64_t v4  = svld1_u64(pt, s +  32);
        svuint64_t v5  = svld1_u64(pt, s +  40);
        svuint64_t v6  = svld1_u64(pt, s +  48);
        svuint64_t v7  = svld1_u64(pt, s +  56);
        svuint64_t v8  = svld1_u64(pt, s +  64);
        svuint64_t v9  = svld1_u64(pt, s +  72);
        svuint64_t v10 = svld1_u64(pt, s +  80);
        svuint64_t v11 = svld1_u64(pt, s +  88);
        svuint64_t v12 = svld1_u64(pt, s +  96);
        svuint64_t v13 = svld1_u64(pt, s + 104);
        svuint64_t v14 = svld1_u64(pt, s + 112);
        svuint64_t v15 = svld1_u64(pt, s + 120);

        // Batcher odd-even merge sort of 16 inputs (63 compare-exchanges):
        // p = 1
        UKL_CE(v0, v1); UKL_CE(v2, v3); UKL_CE(v4, v5); UKL_CE(v6, v7);
        UKL_CE(v8, v9); UKL_CE(v10, v11); UKL_CE(v12, v13); UKL_CE(v14, v15);
        // p = 2, k = 2
        UKL_CE(v0, v2); UKL_CE(v1, v3); UKL_CE(v4, v6); UKL_CE(v5, v7);
        UKL_CE(v8, v10); UKL_CE(v9, v11); UKL_CE(v12, v14); UKL_CE(v13, v15);
        // p = 2, k = 1
        UKL_CE(v1, v2); UKL_CE(v5, v6); UKL_CE(v9, v10); UKL_CE(v13, v14);
        // p = 4, k = 4
        UKL_CE(v0, v4); UKL_CE(v1, v5); UKL_CE(v2, v6); UKL_CE(v3, v7);
        UKL_CE(v8, v12); UKL_CE(v9, v13); UKL_CE(v10, v14); UKL_CE(v11, v15);
        // p = 4, k = 2
        UKL_CE(v2, v4); UKL_CE(v3, v5); UKL_CE(v10, v12); UKL_CE(v11, v13);
        // p = 4, k = 1
        UKL_CE(v1, v2); UKL_CE(v3, v4); UKL_CE(v5, v6);
        UKL_CE(v9, v10); UKL_CE(v11, v12); UKL_CE(v13, v14);
        // p = 8, k = 8
        UKL_CE(v0, v8); UKL_CE(v1, v9); UKL_CE(v2, v10); UKL_CE(v3, v11);
        UKL_CE(v4, v12); UKL_CE(v5, v13); UKL_CE(v6, v14); UKL_CE(v7, v15);
        // p = 8, k = 4
        UKL_CE(v4, v8); UKL_CE(v5, v9); UKL_CE(v6, v10); UKL_CE(v7, v11);
        // p = 8, k = 2
        UKL_CE(v2, v4); UKL_CE(v3, v5); UKL_CE(v6, v8); UKL_CE(v7, v9);
        UKL_CE(v10, v12); UKL_CE(v11, v13);
        // p = 8, k = 1
        UKL_CE(v1, v2); UKL_CE(v3, v4); UKL_CE(v5, v6); UKL_CE(v7, v8);
        UKL_CE(v9, v10); UKL_CE(v11, v12); UKL_CE(v13, v14);

        // Hardware ZA 64-bit tile transpose: top 8x8 -> dst[l * 16 + 0..8], bottom 8x8 -> dst[l * 16 + 8..16].
        svwrite_hor_za64_u64_m(0, 0, pt, v0);
        svwrite_hor_za64_u64_m(0, 1, pt, v1);
        svwrite_hor_za64_u64_m(0, 2, pt, v2);
        svwrite_hor_za64_u64_m(0, 3, pt, v3);
        svwrite_hor_za64_u64_m(0, 4, pt, v4);
        svwrite_hor_za64_u64_m(0, 5, pt, v5);
        svwrite_hor_za64_u64_m(0, 6, pt, v6);
        svwrite_hor_za64_u64_m(0, 7, pt, v7);
        for (uint32_t l = 0; l < 8; ++l) {
            svst1_u64(pt, d + l * 16, svread_ver_za64_u64_m(svundef_u64(), pt, 0, l));
        }

        svwrite_hor_za64_u64_m(0, 0, pt, v8);
        svwrite_hor_za64_u64_m(0, 1, pt, v9);
        svwrite_hor_za64_u64_m(0, 2, pt, v10);
        svwrite_hor_za64_u64_m(0, 3, pt, v11);
        svwrite_hor_za64_u64_m(0, 4, pt, v12);
        svwrite_hor_za64_u64_m(0, 5, pt, v13);
        svwrite_hor_za64_u64_m(0, 6, pt, v14);
        svwrite_hor_za64_u64_m(0, 7, pt, v15);
        for (uint32_t l = 0; l < 8; ++l) {
            svst1_u64(pt, d + l * 16 + 8, svread_ver_za64_u64_m(svundef_u64(), pt, 0, l));
        }
    }
    #undef UKL_CE
}

// Phase 5 (E9): 512-bit Streaming SVE2 interleaved key_mix (`rerail_blocks::mix` / `join_site::mix_lanes`).
// Processes 8 u64 keys (16 u32 halves [x0,y0,...]) per Z register with zero deinterleave/reinterleave,
// unrolled 2x (16 keys / iteration): 9 vector instructions per 8 full 64-bit hashes.
#define UKL_SME2_KEY_MIX_STEP(h_u32, v_u32, pt32, pt64, k_mul, k_sh) do { \
    svuint32_t _hv = sveor_u32_x((pt32), (h_u32), (v_u32)); \
    svuint32_t _sw = svreinterpret_u32_u64(svrevw_u64_x((pt64), svreinterpret_u64_u32(_hv))); \
    svuint32_t _rot = svrevh_u32_x((pt32), _sw); \
    svuint32_t _ab = svmul_u32_x((pt32), sveor_u32_x((pt32), _hv, _rot), (k_mul)); \
    _ab = sveor_u32_x((pt32), _ab, svlsr_u32_x((pt32), _ab, (k_sh))); \
    svuint32_t _ab_sw = svreinterpret_u32_u64(svrevw_u64_x((pt64), svreinterpret_u64_u32(_ab))); \
    (h_u32) = sveor_u32_x((pt32), _ab, svlsr_n_u32_x((pt32), _ab_sw, 16)); \
} while (0)

__arm_locally_streaming
void ukl_sme2_key_mix_u64(uint64_t *h, const uint64_t *v, size_t n) {
    static const uint32_t MUL_PAIR[16] = {
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
    };
    static const uint32_t SH_PAIR[16] = {
        15u, 13u, 15u, 13u, 15u, 13u, 15u, 13u,
        15u, 13u, 15u, 13u, 15u, 13u, 15u, 13u,
    };
    svbool_t pt32 = svptrue_b32();
    svbool_t pt64 = svptrue_b64();
    svuint32_t k_mul = svld1_u32(pt32, MUL_PAIR);
    svuint32_t k_sh = svld1_u32(pt32, SH_PAIR);
    size_t i = 0;
    for (; i + 16 <= n; i += 16) {
        svuint32_t h0 = svreinterpret_u32_u64(svld1_u64(pt64, h + i));
        svuint32_t v0 = svreinterpret_u32_u64(svld1_u64(pt64, v + i));
        svuint32_t h1 = svreinterpret_u32_u64(svld1_u64(pt64, h + i + 8));
        svuint32_t v1 = svreinterpret_u32_u64(svld1_u64(pt64, v + i + 8));
        UKL_SME2_KEY_MIX_STEP(h0, v0, pt32, pt64, k_mul, k_sh);
        UKL_SME2_KEY_MIX_STEP(h1, v1, pt32, pt64, k_mul, k_sh);
        svst1_u64(pt64, h + i, svreinterpret_u64_u32(h0));
        svst1_u64(pt64, h + i + 8, svreinterpret_u64_u32(h1));
    }
    for (; i < n; i += 8) {
        svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
        svuint32_t h0 = svreinterpret_u32_u64(svld1_u64(pg, h + i));
        svuint32_t v0 = svreinterpret_u32_u64(svld1_u64(pg, v + i));
        UKL_SME2_KEY_MIX_STEP(h0, v0, pt32, pt64, k_mul, k_sh);
        svst1_u64(pg, h + i, svreinterpret_u64_u32(h0));
    }
}

__arm_locally_streaming
void ukl_sme2_key_mix_const_u64(uint64_t *h, uint64_t val, size_t n) {
    static const uint32_t MUL_PAIR[16] = {
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
        0x9E3779B1u, 0x85EBCA77u, 0x9E3779B1u, 0x85EBCA77u,
    };
    static const uint32_t SH_PAIR[16] = {
        15u, 13u, 15u, 13u, 15u, 13u, 15u, 13u,
        15u, 13u, 15u, 13u, 15u, 13u, 15u, 13u,
    };
    svbool_t pt32 = svptrue_b32();
    svbool_t pt64 = svptrue_b64();
    svuint32_t k_mul = svld1_u32(pt32, MUL_PAIR);
    svuint32_t k_sh = svld1_u32(pt32, SH_PAIR);
    svuint32_t vc = svreinterpret_u32_u64(svdup_n_u64(val));
    size_t i = 0;
    for (; i + 16 <= n; i += 16) {
        svuint32_t h0 = svreinterpret_u32_u64(svld1_u64(pt64, h + i));
        svuint32_t h1 = svreinterpret_u32_u64(svld1_u64(pt64, h + i + 8));
        UKL_SME2_KEY_MIX_STEP(h0, vc, pt32, pt64, k_mul, k_sh);
        UKL_SME2_KEY_MIX_STEP(h1, vc, pt32, pt64, k_mul, k_sh);
        svst1_u64(pt64, h + i, svreinterpret_u64_u32(h0));
        svst1_u64(pt64, h + i + 8, svreinterpret_u64_u32(h1));
    }
    for (; i < n; i += 8) {
        svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
        svuint32_t h0 = svreinterpret_u32_u64(svld1_u64(pg, h + i));
        UKL_SME2_KEY_MIX_STEP(h0, vc, pt32, pt64, k_mul, k_sh);
        svst1_u64(pg, h + i, svreinterpret_u64_u32(h0));
    }
}
#undef UKL_SME2_KEY_MIX_STEP

// Phase 5 (E13): 512-bit Streaming SVE2 fused single-pass bitmap op + popcount (`node_space::NodeSet`
// for `prefilter::sets::evaluate`). op: 0 = AND, 1 = ANDNOT (dst & ~src), 2 = OR.
// Processes 16 u64 words (1024 bits) per loop iteration with zero second pass over memory.
__arm_locally_streaming
uint64_t ukl_sme2_bitmap_op_popcnt_u64(uint64_t *dst, const uint64_t *src, size_t n, uint32_t op) {
    svbool_t pt = svptrue_b64();
    svuint64_t acc0 = svdup_n_u64(0);
    svuint64_t acc1 = svdup_n_u64(0);
    size_t i = 0;
    if (op == 0) {
        for (; i + 16 <= n; i += 16) {
            svuint64_t r0 = svand_u64_x(pt, svld1_u64(pt, dst + i), svld1_u64(pt, src + i));
            svuint64_t r1 = svand_u64_x(pt, svld1_u64(pt, dst + i + 8), svld1_u64(pt, src + i + 8));
            svst1_u64(pt, dst + i, r0);
            svst1_u64(pt, dst + i + 8, r1);
            acc0 = svadd_u64_x(pt, acc0, svcnt_u64_x(pt, r0));
            acc1 = svadd_u64_x(pt, acc1, svcnt_u64_x(pt, r1));
        }
        for (; i < n; i += 8) {
            svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
            svuint64_t r0 = svand_u64_x(pg, svld1_u64(pg, dst + i), svld1_u64(pg, src + i));
            svst1_u64(pg, dst + i, r0);
            acc0 = svadd_u64_m(pg, acc0, svcnt_u64_z(pg, r0));
        }
    } else if (op == 1) {
        for (; i + 16 <= n; i += 16) {
            svuint64_t r0 = svbic_u64_x(pt, svld1_u64(pt, dst + i), svld1_u64(pt, src + i));
            svuint64_t r1 = svbic_u64_x(pt, svld1_u64(pt, dst + i + 8), svld1_u64(pt, src + i + 8));
            svst1_u64(pt, dst + i, r0);
            svst1_u64(pt, dst + i + 8, r1);
            acc0 = svadd_u64_x(pt, acc0, svcnt_u64_x(pt, r0));
            acc1 = svadd_u64_x(pt, acc1, svcnt_u64_x(pt, r1));
        }
        for (; i < n; i += 8) {
            svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
            svuint64_t r0 = svbic_u64_x(pg, svld1_u64(pg, dst + i), svld1_u64(pg, src + i));
            svst1_u64(pg, dst + i, r0);
            acc0 = svadd_u64_m(pg, acc0, svcnt_u64_z(pg, r0));
        }
    } else {
        for (; i + 16 <= n; i += 16) {
            svuint64_t r0 = svorr_u64_x(pt, svld1_u64(pt, dst + i), svld1_u64(pt, src + i));
            svuint64_t r1 = svorr_u64_x(pt, svld1_u64(pt, dst + i + 8), svld1_u64(pt, src + i + 8));
            svst1_u64(pt, dst + i, r0);
            svst1_u64(pt, dst + i + 8, r1);
            acc0 = svadd_u64_x(pt, acc0, svcnt_u64_x(pt, r0));
            acc1 = svadd_u64_x(pt, acc1, svcnt_u64_x(pt, r1));
        }
        for (; i < n; i += 8) {
            svbool_t pg = svwhilelt_b64((uint64_t)i, (uint64_t)n);
            svuint64_t r0 = svorr_u64_x(pg, svld1_u64(pg, dst + i), svld1_u64(pg, src + i));
            svst1_u64(pg, dst + i, r0);
            acc0 = svadd_u64_m(pg, acc0, svcnt_u64_z(pg, r0));
        }
    }
    return svaddv_u64(pt, svadd_u64_x(pt, acc0, acc1));
}
