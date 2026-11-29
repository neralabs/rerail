// ukl/warp.h: a SIMD group as tier 1's warp (decision 0726): a block of 64 bytes a lane, its masks a word a lane, a
// step of the group's width in blocks. Each call across the lanes is a ballot, a shuffle or a sum of the group; with
// `rerail_simd8::warp`'s (one lane) the printer's warp passes (`stage1_sum_w`, `stage1_from_w`) are tier 1's Rust.

#pragma once
#include <ukl/simd.h>
#include <ukl/blx64.h>

// The warp's lanes.
UKL_INLINE uint32_t ukl_w_width(void) { return UKL_SIMD_WIDTH; }

// Lane `k`'s `x`.
UKL_INLINE uint64_t ukl_w_at(uint64_t x, uint32_t k __UKL_PARAMS)
{
    uint32_t lo = ukl_sg_shuffle((uint32_t)x, k __UKL_ARGS), hi = ukl_sg_shuffle((uint32_t)(x >> 32), k __UKL_ARGS);
    return ((uint64_t)hi << 32) | (uint64_t)lo;
}

// Lane `k`'s block `x`.
UKL_INLINE UklB64 ukl_w_at_v(UklB64 x, uint32_t k __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < 8u; j++)
        x.w[j & 7u] = ukl_w_at(x.w[j & 7u], k __UKL_ARGS);
    return x;
}

// The lane before's `x`, lane 0's `before` (the step before's last lane's).
UKL_INLINE uint64_t ukl_w_up(uint64_t x, uint64_t before, uint32_t lane __UKL_PARAMS)
{
    uint32_t lo = ukl_sg_shuffle_up((uint32_t)x, 1u __UKL_ARGS), hi = ukl_sg_shuffle_up((uint32_t)(x >> 32), 1u __UKL_ARGS);
    return lane == 0u ? before : ((uint64_t)hi << 32) | (uint64_t)lo;
}

// The lane before's block `x`, lane 0's `before`.
UKL_INLINE UklB64 ukl_w_up_v(UklB64 x, UklB64 before, uint32_t lane __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < 8u; j++)
        x.w[j & 7u] = ukl_w_up(x.w[j & 7u], before.w[j & 7u], lane __UKL_ARGS);
    return x;
}

// A one-bit carry's in at each lane, from each lane's carry out from an in of 0 (`f0`) and of 1 (`f1`), and lane 0's
// in (`cin`): two ballots. A lane whose out is the same from either in sets the in of the lanes after it; each lane
// between that negates its in (out 1 from 0, 0 from 1) flips it, each that passes it on (out its in) keeps it.
UKL_INLINE uint64_t ukl_w_carry_in(uint64_t f0, uint64_t f1, uint64_t cin, uint32_t lane __UKL_PARAMS)
{
    uint64_t b0 = (uint64_t)ukl_sg_ballot(f0 != 0u __UKL_ARGS), b1 = (uint64_t)ukl_sg_ballot(f1 != 0u __UKL_ARGS);
    uint64_t below = (1ull << lane) - 1ull;
    uint64_t fixed = ~(b0 ^ b1) & below, v = cin, upto = 0ull;
    if (fixed != 0ull) {
        // Lane `j` below this one (at most 62): its out, and the lanes after it.
        uint32_t j = 63u - ukl_clz64(fixed);
        v = (b0 >> j) & 1ull;
        upto = (2ull << j) - 1ull;
    }
    return v ^ (uint64_t)(ukl_popcount64(b0 & ~b1 & below & ~upto) & 1u);
}

// The sum of `x` over the lanes before this one, and over every lane.
UKL_INLINE uint32_t ukl_w_exclusive_sum(uint32_t x, uint32_t lane __UKL_PARAMS) { return ukl_sg_exclusive_sum(x, lane __UKL_ARGS); }
UKL_INLINE uint32_t ukl_w_sum(uint32_t x __UKL_PARAMS) { return ukl_sg_sum(x __UKL_ARGS); }

// Whether `b` holds at any lane.
UKL_INLINE bool ukl_w_any(bool b __UKL_PARAMS) { return ukl_sg_ballot(b __UKL_ARGS) != 0u; }
