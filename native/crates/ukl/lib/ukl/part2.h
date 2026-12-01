// ukl/part2.h: what tier 2's Part 2b walk writes through (decision 0726's four functions, version 4, step 3), for the
// grammar's walk a record at a time (`run_step`), which the printer prints over it after this is included;
// `<ukl/part2_run.h>` runs it, after the printed walk.
//
//   UklP2  the walk's `Out`: format 16's cursor from the middle (`<ukl/writer_mid.h>`), its frames the thread's own. It
//          keeps no token pass's answers: a token's nodes are written by the token's own walk (`known` none).
//
// Each run's rows are written once, from its place (Part 1's), its first node and the start before it (Part 2a's), and
// the frames open at its start that it closes or writes into (the frame walk's); its side entries kept for Part 2c.

#pragma once
#define UKL_WMID_F UKL_PRIVATE
#include <ukl/writer_mid.h>

typedef struct UklP2 {
    UklWMid w;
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
