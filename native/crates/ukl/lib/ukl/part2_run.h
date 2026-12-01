// ukl/part2_run.h: tier 2's Part 2b and Part 2c (decision 0726's four functions, version 4, step 3), after the
// grammar's walk printed over `UklP2` (`UKL_P2_STEP`). Written by hand: generic over the grammar.
//
// Three phases (`UKL_P2_PH_*`), a launch each: a thread a run, a thread a block, a thread a kept entry, the grid the
// widest file's by the files; the writer's region (its blocks made: `writer16::State::make_blocks`) and the scratch
// (`writer16::kept_init`'s) the file's own.
//
//   ROWS   Part 2b: each run's rows written once, by the grammar's walk from its place (Part 1's), its first node and
//          the start before it (Part 2a's), the frames open at its start it closes or writes into (the frame walk's),
//          the levels below its start B's; each side entry's row marked in its list's mask, the entry kept.
//   SIZE   Part 2c: each block's side area made for its lists' rows, its counts set; the blocks Part 1's nodes'.
//   PLACE  each kept entry at its rank among its list's rows, in its block's area.

#pragma once

#define UKL_P2_PH_ROWS 0u
#define UKL_P2_PH_SIZE 1u
#define UKL_P2_PH_PLACE 2u
// The frames a run reads from before it and opens, at most: its records times the most one step closes and opens, and
// the one it writes into.
#define UKL_P2_FRAMES (UKL_B_RUN * (UKL_P1_OPENS_MAX + UKL_P1_CLOSES_MAX) + 1u)
// A file's row for the phases: its writer's state's byte in the region, its scratch's word, its nodes.
#define UKL_P2_ROW 3u

// Run `j`'s rows into the writer at `t` (its state at byte 0), its side entries kept in `kept`.
UKL_INLINE void ukl_p2_lane(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t j, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept)
{
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t count = b->count, a = ukl_b_first(b, j);
    if (a >= count)
        return;
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    // Its place: a run past the file's end or its refusal writes nothing.
    uint32_t place = ukl_p1_span_place(b)[j];
    if (place >= UKL_P1_PLACES)
        return;
    UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * j;
    uint32_t n = rw[5], prev = rw[6] == UKL_P1_NONE ? 0u : rw[6];
    // The frames open at its start that it closes or writes into, outermost first: from the one below its low point.
    int32_t fd = (int32_t)rw[0], low = fd + (int32_t)rw[1], l0 = low > 0 ? low - 1 : 0;
    uint32_t f[UKL_WMID_FRAME * UKL_P2_FRAMES], nf = 0u;
    for (int32_t l = l0; l < fd && nf < UKL_P2_FRAMES; l++) {
        uint32_t x[4];
        ukl_p1_frame_at(b, j, (uint32_t)l, x);
        UKL_PRIVATE uint32_t* to = f + UKL_WMID_FRAME * nf;
        to[0] = x[0];
        to[1] = x[1];
        to[2] = x[2];
        to[3] = x[3];
        to[4] = 0u;
        nf++;
    }
    // Its levels: B's depth at its start, less an empty pair's it starts inside.
    int32_t dc = (int32_t)ukl_b_span(b, j)[0];
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, count, a, ukl_b_span(b, j)[5]);
    // The last token's end before it (`e`, the end a close at the run's start reads): its record before's, a closer's
    // byte past it or a token's end.
    uint32_t e = 0u;
    if (a > 0u) {
        uint32_t pp = UklP1Recs_get(&recs, a - 1u), c1 = UKL_B_BRACKET(b->src[UklP1Recs_get(&recs, a)]), c0 = UKL_B_BRACKET(b->src[pp]);
        if (c1 != 0u && c0 == c1 + 1u && ((c1 - 1u) & 1u) == 0u)
            dc--;
        if (c0 != 0u && ((c0 - 1u) & 1u) == 0u) {
            e = pp + 1u;
        } else {
            UklP1Recs before;
            ukl_p1_recs(&before, b, count, a - 1u, pp);
            uint32_t tn = 0u, tl = 0u, te = 0u;
            if (ukl_p1_token(&before, tokens, UKL_B_M(b)[UKL_LEX_ROOM], pp, &tn, &tl, &te) == 1u)
                e = te;
        }
    }
    UklP1Lx lx;
    lx.starts = &recs;
    lx.count = count;
    lx.len = b->n;
    UklP2 d;
    d.w = ukl_wmid_resume(t, 0u, n, prev, f, nf, kept);
    d.tokens = tokens;
    d.room = UKL_B_M(b)[UKL_LEX_ROOM];
    UklP1Ret ret;
    ret.lo = 0u;
    ret.hi = 0u;
    ret.base = (uint32_t)dc;
    uint32_t lowd = (uint32_t)dc;
    UklStepEntry en = ukl_step_entry(a, e, (uint32_t)dc, place);
    // The file's last run walks on past its last record: its end closes the root.
    uint32_t until = stop == count ? count + 1u : stop;
    for (uint32_t k = 0u; k <= stop - a + 1u; k++) {
        UklStepStop st = UKL_P2_STEP(b->src, lx, &d, en, &ret, lowd, until);
        if (st.kind != UKL_STEP_READ)
            break;
        // The level it returns into: its kind from B (the root's at depth 0).
        uint32_t depth = st.en.depth, kind = UKL_P1_ROOT;
        if (depth > 0u) {
            uint32_t at = ukl_b_open(b, j, (int32_t)ukl_b_span(b, j)[0], (int32_t)depth);
            kind = at == UKL_B_NONE ? UKL_P1_ROOT : (uint32_t)ukl_b_kinds(b)[at];
        }
        en = st.en;
        en.st = UKL_P1_CONT(kind);
        lowd = depth;
        ret.base = depth;
    }
}

// Thread `j` of phase `ph` of the file whose tier 1 row is `at`, its writer's region `wt` and row `row`
// (`UKL_P2_ROW` words), its scratch in `aux`.
UKL_INLINE void ukl_p2_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                              UKL_GLOBAL const uint32_t* row, uint32_t ph, uint32_t j)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = aux + row[1];
    if (ph == UKL_P2_PH_ROWS) {
        if (j < b.chunks * UKL_SIMD_WIDTH)
            ukl_p2_lane(&b, blk + at[4], j, t, kept);
        return;
    }
    if (ph == UKL_P2_PH_SIZE) {
        // A thread a block, its nodes Part 1's file total.
        uint32_t n = ukl_p1_sum(&b, b.chunks)[1];
        if (j < (n + CLIF_W_Z - 1u) / CLIF_W_Z || j == 0u)
            ukl_wmid_size(t, 0u, kept, j);
        return;
    }
    ukl_wmid_place(t, 0u, kept, j);
}
