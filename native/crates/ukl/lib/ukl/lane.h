// ukl/lane.h: a warp lane's block as tier 1's warp passes take it (decision 0726): `UKL_LANE_BITS` bytes a lane (16,
// 32 or 64; 16 where unset, the fastest measured), its masks a word of that many bits (`ukl_lm`), the operations of `rerail_simd8::lane16`,
// `lane32` and `lane64` (`s::` in a grammar's `w16`, `w32` and `w64`), so the passes printed as UKL
// (`bitlex_lex_rust::ukl`) compute what their Rust computes at that width, bit for bit.
//
// A block is words of 32 bits, byte `i` at bits `8 * (i % 4)` of word `i / 4` (SWAR): the device's own registers'
// width, so no operation on a block is two of a 64-bit word's halves. A byte is reached by a shift of its word, never
// by its address in a private array (`<ukl/blx64.h>`'s reasons).

#pragma once
#include <ukl/backend.h>
#include <ukl/memory.h>

#ifndef UKL_LANE_BITS
#define UKL_LANE_BITS 16
#endif

#if UKL_LANE_BITS == 16
typedef uint16_t ukl_lm;
#elif UKL_LANE_BITS == 32
typedef uint32_t ukl_lm;
#elif UKL_LANE_BITS == 64
typedef uint64_t ukl_lm;
#else
#error "UKL_LANE_BITS is 16, 32 or 64"
#endif

// A lane's bytes, its mask's bits, and its block's words.
#define UKL_LANE_BYTES ((uint32_t)UKL_LANE_BITS)
#define UKL_LM_BITS ((uint32_t)UKL_LANE_BITS)
#define UKL_LW (UKL_LANE_BITS / 4)

typedef struct UklL {
    uint32_t w[UKL_LW];
} UklL;

#define UKL_L_ONES 0x01010101u
#define UKL_L_LOW7 0x7f7f7f7fu
#define UKL_L_HIGH 0x80808080u
#define UKL_L_NIBBLE 0x0f0f0f0fu

// A mask's set bits, and its lowest set bit's place.
#if UKL_LANE_BITS == 64
UKL_INLINE uint32_t ukl_lm_popcount(ukl_lm x) { return ukl_popcount64(x); }
UKL_INLINE uint32_t ukl_lm_ctz(ukl_lm x) { return ukl_ctz64(x); }
#else
UKL_INLINE uint32_t ukl_lm_popcount(ukl_lm x) { return ukl_popcount32((uint32_t)x); }
UKL_INLINE uint32_t ukl_lm_ctz(ukl_lm x) { return ukl_ctz32((uint32_t)x); }
#endif

// Byte `k` (below 4) of word `x`.
UKL_INLINE uint32_t ukl_l_byte(uint32_t x, uint32_t k) { return (x >> (8u * k)) & 255u; }

// The block at `p`.
UKL_INLINE UklL ukl_l_load(UKL_GLOBAL const uint8_t* p)
{
    UklL r;
    for (uint32_t j = 0u; j < UKL_LW; j++)
        r.w[j] = ukl_ld_u32(p, 4u * j);
    return r;
}

// The last `UKL_LANE_BYTES` of a table's 64 bytes.
UKL_INLINE UklL ukl_l_tail(UKL_TABLE_SPACE const uint8_t* t)
{
    UklL r;
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t at = 64u - UKL_LANE_BYTES + 4u * j;
        r.w[j] = (uint32_t)t[at] | (uint32_t)t[at + 1u] << 8 | (uint32_t)t[at + 2u] << 16 | (uint32_t)t[at + 3u] << 24;
    }
    return r;
}

// Each byte `x`.
UKL_INLINE UklL ukl_l_splat(uint32_t x)
{
    UklL r;
    for (uint32_t j = 0u; j < UKL_LW; j++)
        r.w[j] = (x & 255u) * UKL_L_ONES;
    return r;
}

UKL_INLINE UklL ukl_l_and(UklL a, UklL b)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] &= b.w[j];
    return a;
}

UKL_INLINE UklL ukl_l_or(UklL a, UklL b)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] |= b.w[j];
    return a;
}

UKL_INLINE UklL ukl_l_xor(UklL a, UklL b)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] ^= b.w[j];
    return a;
}

UKL_INLINE UklL ukl_l_high_nibbles(UklL a)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] = (a.w[j] >> 4) & UKL_L_NIBBLE;
    return a;
}

UKL_INLINE UklL ukl_l_low_nibbles(UklL a)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] &= UKL_L_NIBBLE;
    return a;
}

// A 16-byte table in four words, its bytes little-endian.
typedef struct UklLNib {
    uint32_t w[4];
} UklLNib;

UKL_INLINE UklLNib ukl_l_nib(UKL_TABLE_SPACE const uint8_t* t)
{
    UklLNib r;
    for (uint32_t j = 0u; j < 4u; j++)
        r.w[j] = (uint32_t)t[4u * j] | (uint32_t)t[4u * j + 1u] << 8 | (uint32_t)t[4u * j + 2u] << 16 | (uint32_t)t[4u * j + 3u] << 24;
    return r;
}

// Entry `x` (below 16) of a table in words: its word chosen by compares, no address made of it.
UKL_INLINE uint32_t ukl_l_nib_at(UklLNib t, uint32_t x)
{
    uint32_t w = (x & 8u) != 0u ? ((x & 4u) != 0u ? t.w[3] : t.w[2]) : ((x & 4u) != 0u ? t.w[1] : t.w[0]);
    return ukl_l_byte(w, x & 3u);
}

// Each byte `t[i]` for its value `i` (16 or more: 0, as a shuffle's).
UKL_INLINE UklL ukl_l_lookup_16(UklL a, UKL_TABLE_SPACE const uint8_t* t)
{
    UklLNib n = ukl_l_nib(t);
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t x = a.w[j], r = 0u;
        for (uint32_t k = 0u; k < 4u; k++) {
            uint32_t b = ukl_l_byte(x, k);
            r |= (b < 16u ? ukl_l_nib_at(n, b) : 0u) << (8u * k);
        }
        a.w[j] = r;
    }
    return a;
}

// Each byte's classes by the nibble tables: `lo[b & 15] & hi[b >> 4]`.
UKL_INLINE UklL ukl_l_classify(UklL a, UKL_TABLE_SPACE const uint8_t* lo, UKL_TABLE_SPACE const uint8_t* hi)
{
    UklLNib l = ukl_l_nib(lo), h = ukl_l_nib(hi);
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t x = a.w[j], r = 0u;
        for (uint32_t k = 0u; k < 4u; k++) {
            uint32_t b = ukl_l_byte(x, k);
            r |= (ukl_l_nib_at(l, b & 15u) & ukl_l_nib_at(h, b >> 4)) << (8u * k);
        }
        a.w[j] = r;
    }
    return a;
}

// Each byte's high bit where it is not 0, the rest 0.
UKL_INLINE uint32_t ukl_l_nonzero_high(uint32_t x) { return (((x & UKL_L_LOW7) + UKL_L_LOW7) | x) & UKL_L_HIGH; }

// 0xff where `a & b` is not 0, else 0.
UKL_INLINE UklL ukl_l_test(UklL a, UklL b)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] = (ukl_l_nonzero_high(a.w[j] & b.w[j]) >> 7) * 255u;
    return a;
}

// The high bit of each byte of `x` that is `y`'s or above, unsigned: four bytes at once. `(x | 0x80) - (y & 0x7f)`
// borrows from no byte above, and its high bit says the low 7 bits' order; the high bits' order decides where they
// differ.
UKL_INLINE uint32_t ukl_swar32_ge(uint32_t x, uint32_t y)
{
    uint32_t low = ((x | UKL_L_HIGH) - (y & UKL_L_LOW7)) & UKL_L_HIGH;
    uint32_t xh = x & UKL_L_HIGH, yh = y & UKL_L_HIGH;
    return ((xh & ~yh) | (~(xh ^ yh) & low)) & UKL_L_HIGH;
}

// 0xff where a byte is `x` or above.
UKL_INLINE UklL ukl_l_ge(UklL a, uint32_t x)
{
    uint32_t y = (x & 255u) * UKL_L_ONES;
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] = (ukl_swar32_ge(a.w[j], y) >> 7) * 255u;
    return a;
}

// Each byte's `k`-th before it (1 to 3), the bytes before the block from `before`.
UKL_INLINE UklL ukl_l_prev(UklL a, UklL before, uint32_t k)
{
    UklL r;
    uint32_t s = 8u * k;
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t below = j == 0u ? before.w[UKL_LW - 1] : a.w[j - 1u];
        r.w[j] = (a.w[j] << s) | (below >> (32u - s));
    }
    return r;
}

// Byte by byte, `a - b`, 0 where `b` is more: four bytes at once, each byte's difference with no borrow from the one
// below (`(x | 0x80) - (y & 0x7f)`, its high bit then corrected), kept where `x` is `y`'s or above.
UKL_INLINE UklL ukl_l_gt_bits(UklL a, UklL b)
{
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t x = a.w[j], y = b.w[j];
        uint32_t d = ((x | UKL_L_HIGH) - (y & UKL_L_LOW7)) ^ ((x ^ ~y) & UKL_L_HIGH);
        a.w[j] = d & ((ukl_swar32_ge(x, y) >> 7) * 255u);
    }
    return a;
}

// Bit `4 * j + k` from each byte's high bit (`high`: only high bits set): each word's 4 by one multiply, bit `8k`
// (byte `k`'s high bit, shifted down) moved to bit `28 + k`.
UKL_INLINE ukl_lm ukl_l_gather_high(UklL high)
{
    ukl_lm m = 0u;
    for (uint32_t j = 0u; j < UKL_LW; j++)
        m |= (ukl_lm)((((high.w[j] >> 7) & UKL_L_ONES) * 0x10204080u) >> 28) << (4u * j);
    return m;
}

// The high bit of each byte of `x` that is `c`.
UKL_INLINE uint32_t ukl_swar32_eq(uint32_t x, uint32_t c) { return ukl_l_nonzero_high(x ^ ((c & 255u) * UKL_L_ONES)) ^ UKL_L_HIGH; }

// The high bit of each byte of `x` below `c` (at most 0x80) among those below 0x80.
UKL_INLINE uint32_t ukl_swar32_lt7(uint32_t x, uint32_t c) { return ~(((x & UKL_L_LOW7) + (0x80u - c) * UKL_L_ONES) | x) & UKL_L_HIGH; }

// The high bit of each byte of `x` from `a` to `b`, both below 0x80 or both from it.
UKL_INLINE uint32_t ukl_swar32_in(uint32_t x, uint32_t a, uint32_t b)
{
    uint32_t h = a & 0x80u;
    uint32_t y = x ^ (h * UKL_L_ONES);
    return ukl_swar32_lt7(y, b + 1u - h) & ~ukl_swar32_lt7(y, a - h);
}

// Bit `i`: byte `i` is `x`.
UKL_INLINE ukl_lm ukl_l_eq_mask(UklL a, uint32_t x)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] = ukl_swar32_eq(a.w[j], x);
    return ukl_l_gather_high(a);
}

// Bit `i`: byte `i`'s high bit.
UKL_INLINE ukl_lm ukl_l_to_bitmask(UklL a)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] &= UKL_L_HIGH;
    return ukl_l_gather_high(a);
}

// Bit `i`: byte `i` is not 0.
UKL_INLINE ukl_lm ukl_l_nonzero(UklL a)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        a.w[j] = ukl_l_nonzero_high(a.w[j]);
    return ukl_l_gather_high(a);
}
