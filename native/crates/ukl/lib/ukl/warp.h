// ukl/warp.h: tier 1's warp of one lane (decision 0726), `rerail_simd8::warp`'s calls in C: each device thread runs
// the printer's passes (`stage1_carry_w`, `stage1_from_w`) over its own span of the source, a block of
// `UKL_LANE_BITS` bytes a step (`<ukl/lane.h>`), its carries and counts its own. No call crosses the lanes in a span's
// loop; a SIMD group's lanes meet once a span, in `<ukl/lex_run.h>`. Then the group's own calls (`ukl_g_`).

#pragma once
#include <ukl/simd.h>
#include <ukl/lane.h>
#include <ukl/lex_pool.h>

// A thread's ring in threadgroup memory (`stage1_from_l`'s records, a word `k` at `k` modulo it): a block's records at
// most.
#define UKL_LEX_RING 64u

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

// The SIMD group as the warp (`ukl_g_`: the printer's `stage1_from_g`), a block a lane, a step the group's width of
// blocks: each call across the lanes a ballot, a shuffle or a sum of the group. Its lanes.
UKL_INLINE uint32_t ukl_g_width(void) { return UKL_SIMD_WIDTH; }

// Lane `k`'s `x`: one shuffle, two where the word is 64 bits.
UKL_INLINE ukl_lm ukl_g_at(ukl_lm x, uint32_t k __UKL_PARAMS)
{
#if UKL_LANE_BITS == 64
    uint32_t lo = ukl_sg_shuffle((uint32_t)x, k __UKL_ARGS), hi = ukl_sg_shuffle((uint32_t)(x >> 32), k __UKL_ARGS);
    return ((uint64_t)hi << 32) | (uint64_t)lo;
#else
    return (ukl_lm)ukl_sg_shuffle((uint32_t)x, k __UKL_ARGS);
#endif
}

// Lane `k`'s block `x`.
UKL_INLINE UklL ukl_g_at_v(UklL x, uint32_t k __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < UKL_LW; j++)
        x.w[j] = ukl_sg_shuffle(x.w[j], k __UKL_ARGS);
    return x;
}

// The lane before's `x`, lane 0's `before` (the step before's last lane's).
UKL_INLINE ukl_lm ukl_g_up(ukl_lm x, ukl_lm before, uint32_t lane __UKL_PARAMS)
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
UKL_INLINE UklL ukl_g_up_v(UklL x, UklL before, uint32_t lane __UKL_PARAMS)
{
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t v = ukl_sg_shuffle_up(x.w[j], 1u __UKL_ARGS);
        x.w[j] = lane == 0u ? before.w[j] : v;
    }
    return x;
}

// The lanes where `x` is not 0, a bit a lane: one ballot.
// On Metal at 16-bit lanes, each value through a shuffle of the lane's own (`xor 0`) before its test: the M3's and M5's
// back ends read a carry out (`x >> 15` of a 16-bit mask, 0 or 1) as 0 in every lane of a ballot of it, though the lane
// stored its right value, so no string's carry crossed a lane and WRITE_G refused the file (the M1 Max ran it right).
// The shuffle is opaque to the fold: one a ballot. No other form tried was (a 32-bit argument, a mask, a test of the
// bit, a barrier before it, Metal's optimization for size).
#if defined(__METAL_VERSION__) && UKL_LANE_BITS == 16
UKL_INLINE uint64_t ukl_g_ballot(ukl_lm x __UKL_PARAMS) { return (uint64_t)ukl_sg_ballot(ukl_sg_shuffle_xor((uint32_t)x, 0u __UKL_ARGS) != 0u __UKL_ARGS); }
#else
UKL_INLINE uint64_t ukl_g_ballot(ukl_lm x __UKL_PARAMS) { return (uint64_t)ukl_sg_ballot(x != 0u __UKL_ARGS); }
#endif

// The sum of `x` over the lanes before this one, and over every lane.
UKL_INLINE uint32_t ukl_g_exclusive_sum(uint32_t x, uint32_t lane __UKL_PARAMS) { return ukl_sg_exclusive_sum(x, lane __UKL_ARGS); }
UKL_INLINE uint32_t ukl_g_sum(uint32_t x __UKL_PARAMS) { return ukl_sg_sum(x __UKL_ARGS); }

// Whether `b` holds at any lane.
UKL_INLINE bool ukl_g_any(bool b __UKL_PARAMS) { return ukl_sg_ballot(b __UKL_ARGS) != 0u; }

// A one-bit carry's in at lane `lane` of the group (`ukl_w_carry_pick`'s: no call across the lanes). A group of 32
// lanes or fewer: its ballots in 32 bits and no branch (64-bit words are two of a GPU's; WRITE_G's two carries were 134
// of its step's instructions on CUDA). `~0u >> clz` is the bits to the highest fixed lane, its own included.
UKL_INLINE ukl_lm ukl_g_carry_pick(uint64_t b0w, uint64_t b1w, ukl_lm cin, uint32_t lane)
{
#if defined(UKL_SIMD_WIDTH) && UKL_SIMD_WIDTH <= 32
    uint32_t b0 = (uint32_t)b0w, b1 = (uint32_t)b1w;
    uint32_t below = lane >= 32u ? ~0u : (1u << lane) - 1u;
    uint32_t fixed = ~(b0 ^ b1) & below;
    // (`| 1u`: the same highest bit where any is fixed; no clz of 0, so no shift by 32, where none is.)
    uint32_t z = ukl_clz32(fixed | 1u);
    uint32_t upto = fixed != 0u ? ~0u >> z : 0u;
    uint32_t v = fixed != 0u ? (b0 >> (31u - z)) & 1u : (uint32_t)cin;
    return (ukl_lm)(v ^ (ukl_popcount32(b0 & ~b1 & below & ~upto) & 1u));
#else
    return ukl_w_carry_pick(b0w, b1w, cin, lane);
#endif
}

// The classes a byte a lane (`UKL_L_BALLOT`, a measurement's switch; 0 where unset): a step's blocks read in
// `UKL_LANE_BYTES` rounds, round `r` byte `r * UKL_SIMD_WIDTH + lane` of the step's (its lanes' blocks in order, each
// lane past the chunk's last at the last's place, as its own load), and each class's mask the lanes' ballots of its
// test, each lane taking its block's bits of the round that holds them. Else each lane's block's word arithmetic
// (`ukl_l_*`). `ukl_g_rounds` gives the rounds' bytes (`UklL`, byte `r` round `r`'s); `v` the lane's own block.
#ifndef UKL_L_BALLOT
#define UKL_L_BALLOT 0
#endif
#if UKL_L_BALLOT && (!defined(UKL_SIMD_WIDTH) || UKL_SIMD_WIDTH < UKL_LANE_BITS)
#error "UKL_L_BALLOT needs a SIMD group of at least UKL_LANE_BITS lanes"
#endif
UKL_INLINE UklL ukl_g_rounds(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint8_t* b, uint32_t lane, UklL v __UKL_PARAMS)
{
#if UKL_L_BALLOT
    UKL_GLOBAL const uint8_t* base = (UKL_GLOBAL const uint8_t*)blk;
    uint32_t off = (uint32_t)(b - base);
    uint32_t first = ukl_sg_shuffle(off, 0u __UKL_ARGS), end = ukl_sg_shuffle(off, UKL_SIMD_WIDTH - 1u __UKL_ARGS);
    UklL t;
    for (uint32_t j = 0u; j < UKL_LW; j++) {
        uint32_t w = 0u;
        for (uint32_t k = 0u; k < 4u; k++) {
            uint32_t g = (4u * j + k) * UKL_SIMD_WIDTH + lane;
            uint32_t at = first + UKL_LANE_BYTES * (g / UKL_LANE_BYTES);
            w |= (uint32_t)base[(at < end ? at : end) + g % UKL_LANE_BYTES] << (8u * k);
        }
        t.w[j] = w;
    }
    return t;
#else
    return v;
#endif
}
// Round `r`'s byte (`ukl_g_rounds`').
UKL_INLINE uint32_t ukl_g_round_byte(UklL t, uint32_t r) { return (t.w[r / 4u] >> (8u * (r % 4u))) & 255u; }
// Mask `m` with the lane's bits of round `r`'s ballot of `p`, where the round holds its block.
UKL_INLINE ukl_lm ukl_g_round_take(ukl_lm m, bool p, uint32_t r, uint32_t lane __UKL_PARAMS)
{
    uint64_t bal = (uint64_t)ukl_sg_ballot(p __UKL_ARGS);
    uint32_t at = lane * UKL_LANE_BYTES;
    return at / UKL_SIMD_WIDTH == r ? (ukl_lm)(bal >> (at % UKL_SIMD_WIDTH)) : m;
}
// Byte `c`'s mask (`ukl_l_eq_mask`), by ballots where `UKL_L_BALLOT`.
UKL_INLINE ukl_lm ukl_g_eq_mask(UklL v, UklL t, uint32_t lane, uint32_t c __UKL_PARAMS)
{
#if UKL_L_BALLOT
    ukl_lm m = (ukl_lm)0u;
    for (uint32_t r = 0u; r < UKL_LANE_BYTES; r++)
        m = ukl_g_round_take(m, ukl_g_round_byte(t, r) == c, r, lane __UKL_ARGS);
    return m;
#else
    return ukl_l_eq_mask(v, c);
#endif
}

// The records' stores (`rerail_simd8::warp`'s `put_exact`, `put_numbers`): the lane's records' starts (`base` plus each
// bit of `bits`, numbered from `first`), or of records `all` those of `mine` (type `ty`) as their numbers (from `place`
// in the list), the warp's a run of `total` from `at` in the block's part `dst`; `q` the lane's block. A warp of one
// lane writes its own in place.
//
// The stored data's shape (`UKL_T1_SHAPE`, 2 where unset): 0 each start and number in 32 bits; 1 in 16 bits (a measurement's: the
// values truncated); 2 no lists: each lane block's masks (`ukl_*_put_mask`, the generator's `w::put_mask`: its
// records', each type's and its newlines', then its chunk's records and newlines before it, a 16-bit word each) at the
// block's place, the chunk's counts in the counts' tree (`<ukl/lex_run.h>`), every record's token the token pass's.
#ifndef UKL_T1_SHAPE
#define UKL_T1_SHAPE 2
#endif
#define __UKL_U16(blk) ((UKL_GLOBAL uint16_t*)(blk))
UKL_INLINE void ukl_w_put_exact(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t at, uint32_t total, uint32_t first, uint32_t base, uint64_t bits, uint32_t lane,
                                uint32_t q)
{
    if (UKL_T1_SHAPE == 2)
        return;
    for (uint32_t c = first; bits != 0u; c++) {
        uint32_t v = base + ukl_ctz64(bits);
        if (UKL_T1_SHAPE == 1)
            __UKL_U16(blk)[2u * dst + c] = (uint16_t)v;
        else
            blk[dst + c] = v;
        bits &= bits - 1u;
    }
}
UKL_INLINE void ukl_w_put_numbers(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t at, uint32_t total, uint32_t place, uint32_t first, uint64_t all, uint64_t mine,
                                  uint32_t lane, uint32_t q, uint32_t ty)
{
    if (UKL_T1_SHAPE == 2)
        return;
    for (uint32_t c = place; mine != 0u; c++) {
        uint32_t v = first + ukl_popcount64(all & ((1ull << ukl_ctz64(mine)) - 1ull));
        if (UKL_T1_SHAPE == 1)
            __UKL_U16(blk)[2u * dst + c] = (uint16_t)v;
        else
            blk[dst + c] = v;
        mine &= mine - 1u;
    }
}
// Whether the stores write the records' lists (else masks, `UKL_T1_SHAPE` 2).
UKL_INLINE bool ukl_w_lists(void) { return UKL_T1_SHAPE != 2; }
UKL_INLINE bool ukl_g_lists(void) { return UKL_T1_SHAPE != 2; }
// Word `slot` (of `slots` a lane block) of lane block `q`'s masks at `dst` (words), as `bits`: `UKL_T1_SHAPE` 2's alone.
UKL_INLINE void ukl_w_put_mask(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t q, uint32_t slot, uint32_t slots, uint64_t bits)
{
    if (UKL_T1_SHAPE == 2)
        __UKL_U16(blk)[2u * dst + slots * q + slot] = (uint16_t)bits;
}
UKL_INLINE void ukl_g_put_mask(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t q, uint32_t slot, uint32_t slots, uint64_t bits, UKL_LOCAL uint32_t* gst)
{
    ukl_w_put_mask(blk, dst, q, slot, slots, bits);
}
UKL_INLINE void ukl_ring_put_mask(UKL_LOCAL uint32_t* ring, uint32_t q, uint32_t slot, uint32_t slots, uint64_t bits) {}
// The long records (`<ukl/lex_pool.h>`'s `UKL_LONG_*`) among lane block `q`'s records `rec` (its bytes from `base`),
// the SIMD group's step of a chunk, given the chunk's words at `st` (0: none, the lists' shape). (Only a lane block's
// last record can be long: the size is at least a lane block's.) The step's first lane with a record checks the
// chunk's last record so far against its first, and its last lane with a record stores its own last; where the size is under the step's bytes, a lane's last record is checked against the next
// lane's with a record first too. A warp of one lane finds none.
UKL_INLINE void ukl_w_put_long(UKL_GLOBAL uint32_t* blk, uint32_t st, uint32_t base, uint64_t rec, uint32_t lane) {}
UKL_INLINE void ukl_ring_put_long(UKL_LOCAL uint32_t* ring, uint32_t st, uint32_t base, uint64_t rec, uint32_t lane) {}
UKL_INLINE void ukl_g_put_long(UKL_GLOBAL uint32_t* blk, uint32_t st, uint32_t base, uint64_t rec, uint32_t lane, UKL_LOCAL uint32_t* gst __UKL_PARAMS)
{
    if (UKL_T1_SHAPE != 2 || st == 0u)
        return;
    uint32_t r = (uint32_t)rec;
    uint64_t has = (uint64_t)ukl_sg_ballot(r != 0u __UKL_ARGS);
    uint32_t big = blk[st + 2u];
    if (big == 0u || has == 0u)
        return;
    // A lane's long records: its last record's within the step, and (the step's first lane with records) the chunk's
    // last so far, ended by the step's first record. One lane can have both (a record long within the step, after
    // its first record that ends the one before the step: 128-byte strings at a size of 128), so each is put alone.
    uint32_t s = 0u, e = 0u;
    if (big < UKL_SIMD_WIDTH * UKL_LANE_BYTES) {
        uint32_t f = base + ukl_ctz32(r), l = base + 31u - ukl_clz32(r);
        uint64_t higher = has & ~((2ull << lane) - 1ull);
        uint32_t nf = ukl_sg_shuffle(f, higher != 0u ? ukl_ctz64(higher) : lane __UKL_ARGS);
        if (r != 0u && higher != 0u && nf - l > big)
            s = l, e = nf;
    }
    // The chunk's last record so far: every lane's one load, before any lane's store (so no barrier: the storing
    // lane's own load is before its store).
    uint32_t pend = blk[st];
    if (lane == ukl_ctz64(has)) {
        uint32_t f = base + ukl_ctz32(r);
        if (pend == 0xffffffffu)
            blk[st + 1u] = f;
        else if (f - pend > big)
            ukl_long_put(blk, blk[st + 3u], pend, f);
    }
    if (lane == 63u - ukl_clz64(has))
        blk[st] = base + 31u - ukl_clz32(r);
    if (e != 0u)
        ukl_long_put(blk, blk[st + 3u], s, e);
}
// The SIMD group's stage, or (0) each lane's own written in place, as a warp of one lane. Measured on 128 x 2 MB of
// JSON, WRITE_G: on CUDA (GB10) the stage 6.2 ms against 7.45 in place; on Metal (M1 Max) 7.18 against 6.28, its
// barriers and copies the ALU's (its limiter 55 -> 67) for the stores they save. So the stage on all but Metal. The
// barrier around it fences the stage's threadgroup memory alone (the run's device stores need no order). A shape
// but 0 writes in place.
#ifndef UKL_T1_STAGE
#if defined(__METAL_VERSION__)
#define UKL_T1_STAGE 0
#else
#define UKL_T1_STAGE 1
#endif
#endif
#if defined(__METAL_VERSION__)
#define UKL_G_STAGE_BARRIER() simdgroup_barrier(mem_flags::mem_threadgroup)
#else
#define UKL_G_STAGE_BARRIER() ukl_sg_barrier()
#endif
// The SIMD group's: each lane's at its place in the group's stage (`gst`, `UKL_SIMD_WIDTH * UKL_LANE_BYTES` words: a
// step's most records), then the run written out together, a word a lane, in order.
UKL_INLINE void ukl_g_put_out(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t total, uint32_t lane, UKL_LOCAL const uint32_t* gst)
{
    UKL_G_STAGE_BARRIER();
    for (uint32_t j = lane; j < total; j += UKL_SIMD_WIDTH)
        blk[dst + j] = gst[j];
    UKL_G_STAGE_BARRIER();
}
UKL_INLINE void ukl_g_put_exact(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t at, uint32_t total, uint32_t first, uint32_t base, uint64_t bits, uint32_t lane,
                                uint32_t q, UKL_LOCAL uint32_t* gst)
{
    if (!UKL_T1_STAGE || UKL_T1_SHAPE != 0) {
        ukl_w_put_exact(blk, dst, at, total, first, base, bits, lane, q);
        return;
    }
    for (uint32_t c = first - at; bits != 0u; c++) {
        gst[c] = base + ukl_ctz64(bits);
        bits &= bits - 1u;
    }
    ukl_g_put_out(blk, dst + at, total, lane, gst);
}
UKL_INLINE void ukl_g_put_numbers(UKL_GLOBAL uint32_t* blk, uint32_t dst, uint32_t at, uint32_t total, uint32_t place, uint32_t first, uint64_t all, uint64_t mine,
                                  uint32_t lane, uint32_t q, uint32_t ty, UKL_LOCAL uint32_t* gst)
{
    if (!UKL_T1_STAGE || UKL_T1_SHAPE != 0) {
        ukl_w_put_numbers(blk, dst, at, total, place, first, all, mine, lane, q, ty);
        return;
    }
    for (uint32_t c = place - at; mine != 0u; c++) {
        gst[c] = first + ukl_popcount64(all & ((1ull << ukl_ctz64(mine)) - 1ull));
        mine &= mine - 1u;
    }
    ukl_g_put_out(blk, dst + at, total, lane, gst);
}
// A thread's ring's (`stage1_from_l`'s records, `UKL_LEX_RING` words: word `c` at `c` modulo it).
UKL_INLINE void ukl_ring_put_exact(UKL_LOCAL uint32_t* ring, uint32_t at, uint32_t total, uint32_t first, uint32_t base, uint64_t bits, uint32_t lane, uint32_t q)
{
    for (uint32_t c = first; bits != 0u; c++) {
        ring[c & (UKL_LEX_RING - 1u)] = base + ukl_ctz64(bits);
        bits &= bits - 1u;
    }
}

// The group pass's words the same in every lane (`stage1_from_g`'s counts, carries, words before and bounds: the
// printer's `UKL_UNI*_DECLARE`, `_SET`, `_GET`, each a slot `s`), held as `UKL_T1_UNI` says:
//   0  each in its own register (the compiler's);
//   1  in the SIMD group's block in threadgroup memory (`uni`, `UKL_T1_UNI_N` words a group: every lane writes the
//      same word and reads its own write back);
//   2  word `s` in lane `s` of one register (`uni_p`), read by a shuffle, written by a select; a word read where the
//      lanes diverge (`UKL_UNID`) stays in its register.
// `UKL_T1_RC` 1: the recomputable words (`UKL_UNIR`, `UKL_UNIRP`: the bounds, the byte-order mark's offset) none held,
// their values' text where each is read.
#ifndef UKL_T1_UNI
#define UKL_T1_UNI 0
#endif
#ifndef UKL_T1_RC
#define UKL_T1_RC 0
#endif
#define UKL_UNIREG_DECLARE(T, s) T uni_##s
#define UKL_UNIREG_GET(T, s) (uni_##s)
#define UKL_UNIREG_SET(T, s, v) (uni_##s = (T)(v))
// A packed word's write: its value taken in every lane (it may read the group's words by a shuffle), kept in its own.
UKL_INLINE uint32_t ukl_uni_put(uint32_t was, uint32_t v, bool mine) { return mine ? v : was; }
#if UKL_T1_UNI == 1
#define UKL_UNI_BEGIN
#define UKL_UNI_DECLARE(T, s)
#define UKL_UNI_GET(T, s) (*(UKL_LOCAL T*)(uni + (s)))
#define UKL_UNI_SET(T, s, v) (*(UKL_LOCAL T*)(uni + (s)) = (T)(v))
#define UKL_T1_UNI_WORDS ((UKL_LEX_GROUP / UKL_SIMD_WIDTH) * UKL_T1_UNI_N)
#elif UKL_T1_UNI == 2
#define UKL_UNI_BEGIN uint32_t uni_p = 0u;
#define UKL_UNI_DECLARE(T, s)
#define UKL_UNI_GET(T, s) ((T)ukl_sg_shuffle(uni_p, (s) __UKL_ARGS))
#define UKL_UNI_SET(T, s, v) (uni_p = ukl_uni_put(uni_p, (uint32_t)(v), lane == (s)))
#define UKL_T1_UNI_WORDS 1u
#else
#define UKL_UNI_BEGIN
#define UKL_UNI_DECLARE UKL_UNIREG_DECLARE
#define UKL_UNI_GET UKL_UNIREG_GET
#define UKL_UNI_SET UKL_UNIREG_SET
#define UKL_T1_UNI_WORDS 1u
#endif
#if UKL_T1_UNI == 2
#define UKL_UNID_DECLARE UKL_UNIREG_DECLARE
#define UKL_UNID_GET UKL_UNIREG_GET
#define UKL_UNID_SET UKL_UNIREG_SET
#else
#define UKL_UNID_DECLARE UKL_UNI_DECLARE
#define UKL_UNID_GET UKL_UNI_GET
#define UKL_UNID_SET UKL_UNI_SET
#endif
#if UKL_T1_RC
#define UKL_UNIR_DECLARE(T, s)
#define UKL_UNIR_GET(T, s, rc) (rc)
#define UKL_UNIR_SET(T, s, v) ((void)0)
#define UKL_UNIRP_DECLARE(T, s)
#define UKL_UNIRP_GET(T, s, rc) (rc)
#define UKL_UNIRP_SET(T, s, v) ((void)0)
#else
#define UKL_UNIR_DECLARE UKL_UNID_DECLARE
#define UKL_UNIR_GET(T, s, rc) UKL_UNID_GET(T, s)
#define UKL_UNIR_SET UKL_UNID_SET
#define UKL_UNIRP_DECLARE UKL_UNIREG_DECLARE
#define UKL_UNIRP_GET(T, s, rc) UKL_UNIREG_GET(T, s)
#define UKL_UNIRP_SET UKL_UNIREG_SET
#endif
