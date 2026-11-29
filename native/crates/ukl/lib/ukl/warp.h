// ukl/warp.h: tier 1's warp of one lane (decision 0726), `rerail_simd8::warp`'s calls in C: each device thread runs
// the printer's passes (`stage1_carry_w`, `stage1_from_w`) over its own span of the source, a block of
// `UKL_LANE_BITS` bytes a step (`<ukl/lane.h>`), its carries and counts its own. No call crosses the lanes in a span's
// loop; a SIMD group's lanes meet once a span, in `<ukl/lex_run.h>`.

#pragma once
#include <ukl/simd.h>
#include <ukl/lane.h>

// The warp's lanes.
UKL_INLINE uint32_t ukl_w_width(void) { return 1u; }

// Lane `k`'s `x`, and its block.
UKL_INLINE ukl_lm ukl_w_at(ukl_lm x, uint32_t k) { return x; }
UKL_INLINE UklL ukl_w_at_v(UklL x, uint32_t k) { return x; }

// The lane before's `x` (the step before's), and its block.
UKL_INLINE ukl_lm ukl_w_up(ukl_lm x, ukl_lm before, uint32_t lane) { return before; }
UKL_INLINE UklL ukl_w_up_v(UklL x, UklL before, uint32_t lane) { return before; }

// The lanes where `x` is not 0, a bit a lane.
UKL_INLINE uint64_t ukl_w_ballot(ukl_lm x) { return x != 0u ? 1ull : 0ull; }

// A one-bit carry's in at lane `lane` (the warp's width and below; at its width the warp's out), from the lanes' outs
// from an in of 0 (`b0`) and of 1 (`b1`) as ballots, and lane 0's in (`cin`). A lane whose out is the same from either
// in sets the in of the lanes after it; each lane between that negates its in (out 1 from 0, 0 from 1) flips it, each
// that passes it on (out its in) keeps it.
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
UKL_INLINE uint32_t ukl_w_exclusive_sum(uint32_t x, uint32_t lane) { return 0u; }
UKL_INLINE uint32_t ukl_w_sum(uint32_t x) { return x; }

// Whether `b` holds at any lane.
UKL_INLINE bool ukl_w_any(bool b) { return b; }
