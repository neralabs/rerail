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
// Part 2b's rare tokens (`<ukl/part2_scan_run.h>`), a thread an entry kept, after its rows.
#define UKL_P2_PH_RARE 3u
// The frames a run reads from before it and opens, at most: its records times the most one step closes and opens, and
// the one it writes into.
#define UKL_P2_FRAMES (UKL_B_RUN * (UKL_P1_OPENS_MAX + UKL_P1_CLOSES_MAX) + 1u)
// B's levels a run finds the kinds of at its start, at most (the rest by `ukl_b_open` at their READ).
#define UKL_P2_KINDS (UKL_B_RUN + 1u)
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

// Run `j`'s kinds of B's levels `lo..dc` (1-based: the depth its open leaves) open at its start (its start depth `dc`),
// into `kinds` (a byte each, from `lo`), all in one walk back (`ukl_b_open`'s, every level at once, as `ukl_p2_frames`
// finds the frames): the levels the walk returns into at a READ, read there from `kinds` and not by a search a READ.
UKL_INLINE uint32_t ukl_p2_kind_of(UKL_PRIVATE const UklB* b, uint32_t e, int32_t l, int32_t low)
{
    UklBWords w = ukl_b_span(b, e);
    return (uint32_t)ukl_b_kinds(b)[w[1] + w[2] + (uint32_t)(l - low - 1)];
}
UKL_INLINE void ukl_p2_kinds(UKL_PRIVATE const UklB* b, uint32_t j, int32_t dc, int32_t lo, UKL_PRIVATE uint8_t* kinds)
{
    int32_t end = dc, top = dc;
    uint32_t first = j - j % UKL_SIMD_WIDTH;
    for (uint32_t x = j; x > first && top >= lo; x--) {
        UklBWords w = ukl_b_span(b, x - 1u);
        int32_t low = ukl_b_low(w[2], w[3], end);
        for (; top > low && top >= lo; top--)
            kinds[top - lo] = (uint8_t)ukl_p2_kind_of(b, x - 1u, top, low);
        end -= (int32_t)w[3] - (int32_t)w[2];
    }
    uint32_t lv = b->chunks, base = 0u, i = j / UKL_SIMD_WIDTH;
    for (uint32_t h = 0u; top >= lo && h < 40u && lv > 1u; h++) {
        if ((i & 1u) != 0u) {
            UklBWords x = ukl_b_node(b, base + i - 1u);
            int32_t low = ukl_b_low(x[0], x[1], end);
            for (; top > low && top >= lo; top--) {
                // Down from the node to its rightmost chunk below `top`, then back over that chunk's spans.
                uint32_t t = i - 1u, k = h, bk = base, kind = UKL_P1_ROOT;
                int32_t ke = end;
                for (; k > 0u; k--) {
                    uint32_t size = (b->chunks + (1u << (k - 1u)) - 1u) >> (k - 1u), right = 2u * t + 1u;
                    bk -= size;
                    t = 2u * t;
                    if (right < size) {
                        UklBWords y = ukl_b_node(b, bk + right);
                        if (ukl_b_low(y[0], y[1], ke) < top) {
                            t = right;
                            continue;
                        }
                        ke -= (int32_t)y[1] - (int32_t)y[0];
                    }
                }
                for (uint32_t s = (t + 1u) * UKL_SIMD_WIDTH; s > t * UKL_SIMD_WIDTH; s--) {
                    UklBWords w = ukl_b_span(b, s - 1u);
                    int32_t sl = ukl_b_low(w[2], w[3], ke);
                    if (sl < top) {
                        kind = ukl_p2_kind_of(b, s - 1u, top, sl);
                        break;
                    }
                    ke -= (int32_t)w[3] - (int32_t)w[2];
                }
                kinds[top - lo] = (uint8_t)kind;
            }
            end -= (int32_t)x[1] - (int32_t)x[0];
        }
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
    for (; top >= lo; top--)
        kinds[top - lo] = (uint8_t)UKL_P1_ROOT;
}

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
    int32_t fe = fd < l0 + (int32_t)UKL_P2_FRAMES ? fd : l0 + (int32_t)UKL_P2_FRAMES;
    if (fe > l0) {
        ukl_p2_frames(b, j, l0, fe, f);
        nf = (uint32_t)(fe - l0);
    }
    // Its levels: B's depth at its start, less an empty pair's it starts inside. The kinds of B's levels it can return
    // into (from its low point to its start), found at once.
    int32_t dc = (int32_t)ukl_b_span(b, j)[0];
    int32_t bd = dc, blo = dc - (int32_t)ukl_b_span(b, j)[2];
    blo = blo > 1 ? blo : 1;
    blo = blo > bd - (int32_t)UKL_P2_KINDS + 1 ? blo : bd - (int32_t)UKL_P2_KINDS + 1;
    uint8_t bk[UKL_P2_KINDS];
    if (bd >= blo)
        ukl_p2_kinds(b, j, bd, blo, bk);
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
        if (depth > 0u && (int32_t)depth >= blo && (int32_t)depth <= bd) {
            kind = bk[(int32_t)depth - blo];
        } else if (depth > 0u) {
            uint32_t at = ukl_b_open(b, j, bd, (int32_t)depth);
            kind = at == UKL_B_NONE ? UKL_P1_ROOT : (uint32_t)ukl_b_kinds(b)[at];
        }
        en = st.en;
        en.st = UKL_P1_CONT(kind);
        lowd = depth;
        ret.base = depth;
    }
}

// Part 2b as map, prefix sum, write (`ukl_p2s_thread`), and its rare tokens' walks.
#include <ukl/part2_scan_run.h>
// Part 2b as Part 2a's walk again, writing (`ukl_p2w_lane`).
#include <ukl/part2_walk.h>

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
    if (ph == UKL_P2_PH_WALK) {
        if (j < b.chunks * UKL_SIMD_WIDTH)
            ukl_p2w_lane(&b, blk + at[4], j, t, kept);
        return;
    }
    if (ph == UKL_P2_PH_RARE) {
        ukl_p2s_rare(&b, blk + at[4], t, kept, j);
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
