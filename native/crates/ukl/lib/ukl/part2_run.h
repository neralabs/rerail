// ukl/part2_run.h: tier 2's Part 2b and Part 2c (decision 0726's four functions, version 4, step 3), after the
// grammar's primitive walk printed over `UklP2` (`UKL_P2_PRIMITIVE`, the rare tokens'). Written by hand: generic over
// the grammar.
//
// Four phases (`UKL_P2_PH_*`), a launch each: a thread a run, a thread a rare token, a thread a block, a thread a kept
// entry, the grid the widest file's by the files; the writer's region (its blocks made: `writer16::State::make_blocks`) and the scratch
// (`writer16::kept_init`'s) the file's own.
//
//   ROWS   Part 2b, its own kernel (`ukl_p2_group`, a SIMD group 32 runs: `<ukl/part2_walk.h>`): each run walked
//          once from its place, its first node and the start before it (SUM's), writing every cell but those on the
//          frames open at its start into its group's write image, stored after, and keeping those as its deferred
//          cells. Each side entry's row marked in its list's mask, the entry kept.
//   FIX    Part 2b's fix-up, a thread a run (`ukl_p2_fixup`): a run's deferred cells written from the frames open at its
//          start (the frame walk's); the SIMD groups with a run whose cells ran past its words listed, and walked
//          again by the walk's kernel.
//   RARE   Part 2b's tokens of more than their node and content, walked by the grammar's primitive.
//   SIZE   Part 2c: each block's side area made for its lists' rows, its counts set; the blocks Part 1's nodes'.
//   PLACE  each kept entry at its rank among its list's rows, in its block's area.

#pragma once

#define UKL_P2_PH_ROWS 0u
#define UKL_P2_PH_SIZE 1u
#define UKL_P2_PH_PLACE 2u
// Part 2b's rare tokens (`<ukl/part2_walk.h>`), a thread an entry kept, after its rows.
#define UKL_P2_PH_RARE 3u
#define UKL_P2_PH_FIX 4u
// The frames a run reads from before it and opens, at most: its records times the most one step closes and opens, and
// the one it writes into.
#define UKL_P2_FRAMES (UKL_B_RUN * (UKL_P1_OPENS_MAX + UKL_P1_CLOSES_MAX) + 1u)
// A file's row for the phases: its writer's state's byte in the region, its scratch's word, its nodes.
#define UKL_P2_ROW 3u

// Run `r`'s frames of levels `l0..fd` (the writer's: 0 the root's) open at its start, outermost first, into `f`
// (`UKL_WMID_FRAME` words each), all in one walk back (`ukl_p1_frame_at`'s, every level at once): back over the runs
// before it in its chunk, then up Part 1's tree from its chunk. A level is found at the first run or node whose low
// point reaches it; the low point only falls going back, so the levels are found from the innermost out, each run's
// and node's words read once for all of them (a walk a level read each the levels' times over). The children counted
// from the runs and nodes between are the innermost unfound level's alone: a run or node past which a level below it
// is unfound has its low point above that level's next. A level found at a node of the tree is found down from it, as
// `frame_at` does.
UKL_INLINE void ukl_p2_frame_of(UKL_PRIVATE const UklB* b, uint32_t e, int32_t l, uint32_t kids, uint32_t last, UKL_PRIVATE uint32_t* f)
{
    UKL_GLOBAL const uint32_t* w = ukl_p1_runs(b) + UKL_P1_RUNW * e;
    UklBWords fr = ukl_p1_frames(b) + 2u + UKL_P1_FW * (w[4] + (uint32_t)(l - ((int32_t)w[0] + (int32_t)w[1])));
    f[0] = fr[0];
    f[1] = fr[1] + kids;
    f[2] = last != UKL_P1_NONE ? last : fr[2];
    f[3] = fr[3];
    f[4] = 0u;
}
UKL_INLINE void ukl_p2_no_frame(UKL_PRIVATE uint32_t* f)
{
    f[0] = f[1] = f[2] = f[3] = UKL_P1_NONE;
    f[4] = 0u;
}
UKL_INLINE void ukl_p2_frames(UKL_PRIVATE const UklB* b, uint32_t r, int32_t l0, int32_t fd, UKL_PRIVATE uint32_t* f)
{
    UKL_GLOBAL const uint32_t* runs = ukl_p1_runs(b);
    uint32_t c = r / UKL_SIMD_WIDTH, kids = 0u, last = UKL_P1_NONE;
    int32_t top = fd - 1;
    for (uint32_t s = r; s > c * UKL_SIMD_WIDTH && top >= l0; s--) {
        UKL_GLOBAL const uint32_t* w = runs + UKL_P1_RUNW * (s - 1u);
        int32_t low = (int32_t)w[0] + (int32_t)w[1];
        for (; top >= low && top >= l0; top--) {
            ukl_p2_frame_of(b, s - 1u, top, kids, last, f + UKL_WMID_FRAME * (uint32_t)(top - l0));
            kids = 0u;
            last = UKL_P1_NONE;
        }
        if (low == top + 1) {
            kids += w[2];
            if (last == UKL_P1_NONE)
                last = w[3];
        }
    }
    // Up the tree: node `i` of each level's left sibling, its first node `base`.
    uint32_t lv = b->chunks, base = 0u, i = c;
    for (uint32_t h = 0u; top >= l0 && h < 40u && lv > 1u; h++) {
        if ((i & 1u) != 0u) {
            int32_t low;
            uint32_t n, nl;
            ukl_p1_part(b, base + i - 1u, (i - 1u) << h, &low, &n, &nl);
            for (; top >= low && top >= l0; top--) {
                // Down from the node to its rightmost chunk that reaches `top`, then back over that chunk's runs.
                uint32_t t = i - 1u, k = h, bk = base, dk = kids, dl = last;
                for (; k > 0u; k--) {
                    uint32_t size = (b->chunks + (1u << (k - 1u)) - 1u) >> (k - 1u), rc = 2u * t + 1u;
                    bk -= size;
                    t = 2u * t;
                    if (rc < size) {
                        int32_t cl;
                        uint32_t cn, cnl;
                        ukl_p1_part(b, bk + rc, rc << (k - 1u), &cl, &cn, &cnl);
                        if (cl <= top) {
                            t = rc;
                            continue;
                        }
                        if (cl == top + 1) {
                            dk += cn;
                            if (dl == UKL_P1_NONE)
                                dl = cnl;
                        }
                    }
                }
                uint32_t e = ukl_p1_back(runs, t * UKL_SIMD_WIDTH + UKL_SIMD_WIDTH, t * UKL_SIMD_WIDTH, top, &dk, &dl);
                if (e == UKL_P1_NONE)
                    ukl_p2_no_frame(f + UKL_WMID_FRAME * (uint32_t)(top - l0));
                else
                    ukl_p2_frame_of(b, e, top, dk, dl, f + UKL_WMID_FRAME * (uint32_t)(top - l0));
                kids = 0u;
                last = UKL_P1_NONE;
            }
            if (low == top + 1) {
                kids += n;
                if (last == UKL_P1_NONE)
                    last = nl;
            }
        }
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
    // Levels no run before reaches: none (`frame_at`'s).
    for (; top >= l0; top--)
        ukl_p2_no_frame(f + UKL_WMID_FRAME * (uint32_t)(top - l0));
}

// Part 2b: Part 2a's walk again, writing (`ukl_p2_lane`), and its rare tokens' walks.
#include <ukl/part2_walk.h>

// Thread `j` of phase `ph` of the file whose tier 1 row is `at`, its writer's region `wt` and row `row`
// (`UKL_P2_ROW` words), its scratch in `aux`.
UKL_INLINE void ukl_p2_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                              UKL_GLOBAL const uint32_t* row, UKL_GLOBAL uint32_t* redo, uint32_t ph, uint32_t j, uint32_t lane __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = ukl_p2_kept(aux, row);
    if (ph == UKL_P2_PH_FIX) {
        ukl_p2_fixup(&b, j, t, kept, redo, lane __UKL_ARGS);
        return;
    }
    if (ph == UKL_P2_PH_RARE) {
        ukl_p2_rare(&b, blk + at[4], t, kept, j);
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
