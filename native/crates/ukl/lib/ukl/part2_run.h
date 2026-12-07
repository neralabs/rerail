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
//   STARTS, OPENERS  the frames open at each chunk's start, found once (decision 0726 §37): each chunk's levels
//          placed, a thread a chunk; each level's opener found up and down Part 1's tree, a thread a level.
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
// The frames open at each chunk's start (`ukl_p2_starts`), before the fix-up: each chunk's levels counted and placed,
// a thread a chunk; then each level's opener found, a thread a level.
#define UKL_P2_PH_STARTS 5u
#define UKL_P2_PH_OPENERS 6u
// The frames a run reads from before it and opens, at most: its records times the most one step closes and opens, and
// the one it writes into.
#define UKL_P2_FRAMES (UKL_B_RUN * (UKL_P1_OPENS_MAX + UKL_P1_CLOSES_MAX) + 1u)
// A file's row for the phases: its writer's state's byte in the region, its scratch's word, its nodes.
#define UKL_P2_ROW 3u

// Part 2b's lists (the host's buffer, `redo`): the SIMD groups the fix-up lists to be walked again (`UKL_P2_REDO`: their
// count, then each group's number at `UKL_P2_REDO_LIST`), and the frames open at each chunk's start (decision 0726
// §37): the levels placed (`UKL_P2_S_COUNT`), their room (`UKL_P2_S_ROOM`, the host's), the words where the chunks'
// rows (`UKL_P2_S_CW` words a chunk: its first level's place, `NONE` none; its first level; its levels) and the
// levels (`UKL_P2_S_EW` words a level: its opener, the run that pushed it, `NONE` none; the children the runs after it
// start in it; the last of them) start, the host's.
#define UKL_P2_REDO 0u
#define UKL_P2_S_COUNT 1u
#define UKL_P2_S_ROOM 2u
#define UKL_P2_S_CHUNKS 3u
#define UKL_P2_S_LEVELS 4u
#define UKL_P2_REDO_LIST 5u
#define UKL_P2_S_CW 3u
#define UKL_P2_S_EW 3u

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
// The levels no run before it in its chunk reaches are those open at the chunk's start: read from the chunk's levels
// (`st`, `ukl_p2_starts`'s) where it has them all, each its opener's frame with the children counted since added; else
// found up the tree.
UKL_INLINE void ukl_p2_frames(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* st, uint32_t r, int32_t l0, int32_t fd, UKL_PRIVATE uint32_t* f)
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
    if (top >= l0) {
        UKL_GLOBAL const uint32_t* ch = st + st[UKL_P2_S_CHUNKS] + UKL_P2_S_CW * c;
        int32_t lo = (int32_t)ch[1];
        if (ch[0] != UKL_P1_NONE && l0 >= lo && top < lo + (int32_t)ch[2]) {
            for (; top >= l0; top--) {
                UKL_GLOBAL const uint32_t* e = st + st[UKL_P2_S_LEVELS] + UKL_P2_S_EW * (ch[0] + (uint32_t)(top - lo));
                if (e[0] == UKL_P1_NONE)
                    ukl_p2_no_frame(f + UKL_WMID_FRAME * (uint32_t)(top - l0));
                else
                    ukl_p2_frame_of(b, e[0], top, e[1] + kids, last != UKL_P1_NONE ? last : e[2], f + UKL_WMID_FRAME * (uint32_t)(top - l0));
                kids = 0u;
                last = UKL_P1_NONE;
            }
            return;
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

// The levels open at chunk `c`'s start that its runs read (`ukl_p2_frames`), a thread a chunk (lane `lane`): from the
// one below its low point to its start's, `UKL_P2_FRAMES` at most; placed among all the chunks' by a SIMD group's sum
// and one atomic add, each level's chunk and level written for `ukl_p2_openers`. Past the room, the chunk has none (its
// runs search the tree, as without).
UKL_INLINE void ukl_p2_starts(UKL_PRIVATE const UklB* b, UKL_GLOBAL uint32_t* st, uint32_t c, uint32_t lane __UKL_PARAMS)
{
    uint32_t k = 0u, lo = 0u;
    if (c < b->chunks && ukl_p1_sum(b, c)[0] < UKL_P1_PLACES) {
        int32_t low, d = (int32_t)ukl_p1_sum(b, c)[2];
        uint32_t n, nl;
        ukl_p1_part(b, c, c, &low, &n, &nl);
        int32_t l = low > 0 ? low - 1 : 0;
        if (d > l) {
            lo = (uint32_t)l;
            k = (uint32_t)(d - l) < UKL_P2_FRAMES ? (uint32_t)(d - l) : UKL_P2_FRAMES;
        }
    }
    uint32_t before = ukl_sg_exclusive_sum(k, lane __UKL_ARGS), all = ukl_sg_sum(k __UKL_ARGS), base = 0u;
    if (lane == 0u && all != 0u)
        base = ukl_atomic_add(st + UKL_P2_S_COUNT, all);
    base = ukl_sg_shuffle(base, 0u __UKL_ARGS) + before;
    if (c >= b->chunks)
        return;
    UKL_GLOBAL uint32_t* ch = st + st[UKL_P2_S_CHUNKS] + UKL_P2_S_CW * c;
    uint32_t room = st[UKL_P2_S_ROOM];
    bool fits = k != 0u && base + k <= room;
    ch[0] = fits ? base : UKL_P1_NONE;
    ch[1] = lo;
    ch[2] = fits ? k : 0u;
    for (uint32_t q = 0u; q < k && base + q < room; q++) {
        UKL_GLOBAL uint32_t* e = st + st[UKL_P2_S_LEVELS] + UKL_P2_S_EW * (base + q);
        e[0] = fits ? c : UKL_P1_NONE;
        e[1] = lo + q;
    }
}
// Each level `ukl_p2_starts` placed, a thread a level from `i`, every `n`: its opener (`ukl_p1_opener_at`, from its
// chunk's first run), the children the runs between start in it and the last of them, over its chunk and level.
UKL_INLINE void ukl_p2_openers(UKL_PRIVATE const UklB* b, UKL_GLOBAL uint32_t* st, uint32_t i, uint32_t n)
{
    uint32_t count = st[UKL_P2_S_COUNT] < st[UKL_P2_S_ROOM] ? st[UKL_P2_S_COUNT] : st[UKL_P2_S_ROOM];
    for (; i < count; i += n) {
        UKL_GLOBAL uint32_t* e = st + st[UKL_P2_S_LEVELS] + UKL_P2_S_EW * i;
        uint32_t c = e[0];
        if (c == UKL_P1_NONE)
            continue;
        uint32_t kids = 0u, last = UKL_P1_NONE;
        uint32_t o = ukl_p1_opener_at(b, c * UKL_SIMD_WIDTH, e[1], &kids, &last);
        e[0] = o;
        e[1] = kids;
        e[2] = last;
    }
}

// Part 2b: Part 2a's walk again, writing (`ukl_p2_lane`), and its rare tokens' walks.
#include <ukl/part2_walk.h>

// Thread `j` of `nj` of phase `ph` of the file whose tier 1 row is `at`, its writer's region `wt` and row `row`
// (`UKL_P2_ROW` words), its scratch in `aux`, Part 2b's lists in `redo`.
UKL_INLINE void ukl_p2_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux,
                              UKL_GLOBAL const uint32_t* row, UKL_GLOBAL uint32_t* redo, uint32_t ph, uint32_t j, uint32_t nj, uint32_t lane __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || b.long_short != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    UKL_GLOBAL const uint8_t* t = wt + row[0];
    UKL_GLOBAL uint32_t* kept = ukl_p2_kept(aux, row);
    if (ph == UKL_P2_PH_STARTS) {
        ukl_p2_starts(&b, redo, j, lane __UKL_ARGS);
        return;
    }
    if (ph == UKL_P2_PH_OPENERS) {
        ukl_p2_openers(&b, redo, j, nj);
        return;
    }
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
