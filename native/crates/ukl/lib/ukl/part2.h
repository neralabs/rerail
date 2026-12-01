// ukl/part2.h: what tier 2's Part 2b walk writes through (decision 0726's four functions, version 4, step 3), for the
// grammar's walk a record at a time (`run_step`), which the printer prints over it after this is included;
// `<ukl/part2_run.h>` runs it, after the printed walk.
//
//   UklP2  the walk's `Out`: format 16's cursor from the middle (`<ukl/writer_mid.h>`), its frames the thread's own. A
//          token of the node alone or the node and its content (`short`: a string without escapes, however long) is
//          written from the token pass's answer; any other is walked, its nodes written (`known` none).
//
// Each run's rows are written once, from its place (Part 1's), its first node and the start before it (Part 2a's), and
// the frames open at its start that it closes or writes into (the frame walk's); its side entries kept for Part 2c.

#pragma once
// Part 2's step and token walks inlined into the run's loop: no function out of line takes the cursor's or the
// writer's address, so both stay in registers (as calls, each of their fields was a load or store of the thread's
// stack, a record's chain thousands of cycles long). Not on the Apple G13, whose back end numbers a function's loop
// exits in 8 bits (decision 0672).
#if !defined(UKL_METAL_G13)
#undef UKL_STEP_FN
#define UKL_STEP_FN UKL_INLINE
#undef UKL_KNOWN_WALK
#define UKL_KNOWN_WALK UKL_INLINE
#endif
#define UKL_WMID_F UKL_PRIVATE
#include <ukl/writer_mid.h>

typedef struct UklP2 {
    UklWMid w;
    // The token pass's answers (the file's tokens, and its room: the long ones' area past it).
    UKL_GLOBAL const uint32_t* tokens;
    uint32_t room;
} UklP2;

UKL_INLINE void UklP2_open(UKL_PRIVATE UklP2* d, uint32_t number, uint64_t start) { UklWMid_open(&d->w, number, start); }
UKL_INLINE void UklP2_leaf(UKL_PRIVATE UklP2* d, uint32_t number, uint64_t start, uint64_t end) { UklWMid_leaf(&d->w, number, start, end); }
UKL_INLINE void UklP2_leaf_in(UKL_PRIVATE UklP2* d, uint32_t number, uint32_t child, uint64_t start, uint64_t cs, uint64_t ce, uint64_t end)
{
    UklWMid_leaf_in(&d->w, number, child, start, cs, ce, end);
}
UKL_INLINE void UklP2_close(UKL_PRIVATE UklP2* d, uint64_t end) { UklWMid_close(&d->w, end); }
// No token pass's answer: the walk reads each token itself, writing its nodes.
UKL_INLINE uint32_t UklP2_known(UKL_PRIVATE UklP2* d, UKL_PRIVATE UklP1Recs* starts, UKL_PRIVATE uint32_t* ip, UKL_PRIVATE uint32_t* v) { return 0u; }
// The token pass's answer at record `i` where it is a token of one or two nodes: 1, its end and nodes; else 0. The
// cursor then reads the next record from the token's end (its bytes hold none).
UKL_INLINE uint32_t UklP2_short(UKL_PRIVATE UklP2* d, UKL_PRIVATE UklP1Recs* starts, uint32_t i, UKL_PRIVATE uint32_t* te, UKL_PRIVATE uint32_t* tn)
{
    uint32_t pos = UklP1Recs_get(starts, i), nodes = 0u, last = 0u, end = 0u;
    if (ukl_p1_token(starts, d->tokens, d->room, pos, &nodes, &last, &end) != 1u || nodes == 0u || nodes > 2u)
        return 0u;
    *te = end;
    *tn = nodes;
    starts->skip = end;
    return 1u;
}
