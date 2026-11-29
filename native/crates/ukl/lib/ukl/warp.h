// ukl/warp.h: a SIMD group as tier 1's warp (decision 0726): a block of `UKL_LANE_BITS` bytes a lane (`<ukl/lane.h>`),
// its masks a word a lane, a step of the group's width in blocks. Each call across the lanes is a ballot, a shuffle or
// a sum of the group; with `rerail_simd8::warp`'s (one lane) the printer's warp passes (`stage1_sum_w`,
// `stage1_from_w`) are tier 1's Rust.

#pragma once
#include <ukl/simd.h>
#include <ukl/lane.h>

// The warp's lanes.
UKL_INLINE uint32_t ukl_w_width(void) { return UKL_SIMD_WIDTH; }

// Lane `k`'s `x`: one shuffle, two where the word is 64 bits.
UKL_INLINE ukl_lm ukl_w_at(ukl_lm x, uint32_t k __UKL_PARAMS)
{
#if UKL_LANE_BITS == 64
    uint32_t lo = ukl_sg_shuffle((uint32_t)x, k __UKL_ARGS), hi = ukl_sg_shuffle((uint32_t)(x >> 32), k __UKL_ARGS);
    return ((uint64_t)hi << 32) | (uint64_t)lo;
#else
    return (ukl_lm)ukl_sg_shuffle((uint32_t)x, k __UKL_ARGS);
#endif
}

// Lane `k`'s block `x`.
UKL_INLINE UklL ukl_w_at_v(UklL x, uint32_t k __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        x.w[j] = ukl_sg_shuffle(x.w[j], k __UKL_ARGS);
    return x;
}

// The lane before's `x`, lane 0's `before` (the step before's last lane's).
UKL_INLINE ukl_lm ukl_w_up(ukl_lm x, ukl_lm before, uint32_t lane __UKL_PARAMS)
{
#if UKL_LANE_BITS == 64
    uint32_t lo = ukl_sg_shuffle_up((uint32_t)x, 1u __UKL_ARGS), hi = ukl_sg_shuffle_up((uint32_t)(x >> 32), 1u __UKL_ARGS);
    return lane == 0u ? before : ((uint64_t)hi << 32) | (uint64_t)lo;
#else
    uint32_t v = ukl_sg_shuffle_up((uint32_t)x, 1u __UKL_ARGS);
    return lane == 0u ? before : (ukl_lm)v;
#endif
}

// The lane before's block `x`, lane 0's `before`.
UKL_INLINE UklL ukl_w_up_v(UklL x, UklL before, uint32_t lane __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t v = ukl_sg_shuffle_up(x.w[j], 1u __UKL_ARGS);
        x.w[j] = lane == 0u ? before.w[j] : v;
    }
    return x;
}

// The lanes where `x` is not 0, a bit a lane: one ballot.
UKL_INLINE uint64_t ukl_w_ballot(ukl_lm x __UKL_PARAMS) { return (uint64_t)ukl_sg_ballot(x != 0u __UKL_ARGS); }

// A one-bit carry's in at lane `lane` (the group's width and below; at its width the group's out), from the lanes'
// outs from an in of 0 (`b0`) and of 1 (`b1`) as ballots, and lane 0's in (`cin`): no operation across the lanes. A
// lane whose out is the same from either in sets the in of the lanes after it; each lane between that negates its in
// (out 1 from 0, 0 from 1) flips it, each that passes it on (out its in) keeps it.
UKL_INLINE ukl_lm ukl_w_carry_pick(uint64_t b0, uint64_t b1, ukl_lm cin, uint32_t lane)
{
    uint64_t below = lane >= 64u ? ~0ull : (1ull << lane) - 1ull;
    uint64_t fixed = ~(b0 ^ b1) & below, v = (uint64_t)cin, upto = 0ull;
    if (fixed != 0ull) {
        uint32_t j = 63u - ukl_clz64(fixed);
        v = (b0 >> j) & 1ull;
        upto = j >= 63u ? ~0ull : (2ull << j) - 1ull;
    }
    return (ukl_lm)(v ^ (uint64_t)(ukl_popcount64(b0 & ~b1 & below & ~upto) & 1u));
}

// The sum of `x` over the lanes before this one, and over every lane.
UKL_INLINE uint32_t ukl_w_exclusive_sum(uint32_t x, uint32_t lane __UKL_PARAMS) { return ukl_sg_exclusive_sum(x, lane __UKL_ARGS); }
UKL_INLINE uint32_t ukl_w_sum(uint32_t x __UKL_PARAMS) { return ukl_sg_sum(x __UKL_ARGS); }

// Whether `b` holds at any lane.
UKL_INLINE bool ukl_w_any(bool b __UKL_PARAMS) { return ukl_sg_ballot(b __UKL_ARGS) != 0u; }

// The stage's words written before this, seen by every lane after it (the stage: the warp's threadgroup room). Metal's
// fences threadgroup memory alone: a device fence would wait for the step's stores out.
#if defined(UKL_METAL)
UKL_INLINE void ukl_w_sync(void) { simdgroup_barrier(mem_flags::mem_threadgroup); }
#else
UKL_INLINE void ukl_w_sync(void) { ukl_sg_barrier(); }
#endif

// The stage's first `n` words to `dst`, a word a lane in turn: each store the lanes' consecutive words.
UKL_INLINE void ukl_w_copy(UKL_GLOBAL uint32_t* dst, UKL_LOCAL const uint32_t* src, uint32_t n, uint32_t lane __UKL_PARAMS)
{
    for (uint32_t i = lane; i < n; i += UKL_SIMD_WIDTH)
        dst[i] = src[i];
}
