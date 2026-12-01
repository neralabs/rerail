// ukl/part2_scan_run.h: tier 2's Part 2b as map, prefix sum, write (decision 0726, Part 2b design v2), after
// `<ukl/part2_run.h>` and the grammar's tables (the printer's `UKL_P2S_*`). Written by hand: generic over the grammar.
//
// A SIMD group a chunk (its `UKL_SIMD_WIDTH` runs), in turns of whole runs, `UKL_P2S_R` records a lane:
//
//   map    each lane its records in order: its place (Part 2a's byte), its entry in the step's table by its class and
//          the next one's, its token's answer; its nodes' numbers, their levels in the lane's stack (`UklFsLane`), its
//          last node's start, the last token's end it leaves.
//   scan   the lanes' frame summaries (`ukl_fs_scan`, each round kept), their nodes, their last node's start and last
//          token's end over the SIMD group; each level's nodes before a lane by the walk back (`ukl_fs_base`), the
//          frames open at the turn's start (Part 2a's, a lane a level) where the walk reaches it.
//   write  each lane its nodes' cells: code, gap, checkpoint, the link of the node before; a close's length and size.
//          A token of more nodes than a node and its content (a string with escapes) is kept on the rare list (two
//          entries in the scratch, tagged `UKL_P2S_RARE`), walked by its own thread after (`ukl_p2s_rare`).
//
// Nothing in the write depends on another lane's text but through the scan, so every lane takes the same steps.

#pragma once

// Records a lane: a turn (`UKL_SIMD_WIDTH` lanes) whole runs, a run whole turns' lanes. Two, by measurement (decision
// 0726 §29: 200 MB of ordinary JSON on the GB10, four 34 ms, two 24, one 31): a lane's levels, their tables and its
// stack's shifts grow with its records, the scans' share of a record shrinks with them.
#if UKL_B_RUN % 2u == 0u && (UKL_SIMD_WIDTH * 2u) % UKL_B_RUN == 0u
#define UKL_P2S_R 2u
#elif UKL_SIMD_WIDTH % UKL_B_RUN == 0u
#define UKL_P2S_R 1u
#else
#define UKL_P2S_R UKL_B_RUN
#endif
// The levels a lane's stack holds: a record moves the depth by its most opens or closes.
#define UKL_P2S_MOVE (UKL_P1_OPENS_MAX > UKL_P1_CLOSES_MAX ? UKL_P1_OPENS_MAX : UKL_P1_CLOSES_MAX)
#define UKL_FS_J (UKL_P2S_R * UKL_P2S_MOVE + 1u)
#include <ukl/part2_scan.h>

// The SIMD group's threadgroup words: the lanes' levels' tables (`ukl_fs_base` reads them), each lane's levels' bases
// (`UKL_P2S_BW` words a level: nodes, last, its start), a round of the frames open at the turn's start (a lane a frame:
// children, last child, its start).
#define UKL_P2S_BW 3u
#define UKL_P2S_BASES (UKL_FS_TABS(UKL_SIMD_WIDTH))
#define UKL_P2S_FRAMES (UKL_P2S_BASES + UKL_P2S_BW * (UKL_FS_J + 1u) * UKL_SIMD_WIDTH)
#define UKL_P2S_SHARED (UKL_P2S_FRAMES + 3u * UKL_SIMD_WIDTH)
// MEASURE(p2s): each part's SM cycles (clock64), a warp's summed over its turns, added by each warp into the 16
// words past the file's row (the host zeroes them a round; `RERAIL_P2S_CLK` prints them in json_tier1_pathological).
// CUDA only; 1 to measure (decision 0726 §30).
#define UKL_P2S_CLK 0
#if UKL_P2S_CLK && defined(UKL_CUDA) && !defined(UKL_HIP)
#define UKL_P2S_C(k) do { long long c_ = clock64(); ck[k] += c_ > tc ? (unsigned long long)(c_ - tc) : 0ull; ck[8] += c_ > tc ? 0ull : 1ull; tc = c_; } while (0)
#define UKL_P2S_CP , UKL_PRIVATE unsigned long long* ck
#define UKL_P2S_CA , ck
#define UKL_P2S_CON 1
#define UKL_P2S_KP , UKL_GLOBAL uint32_t* clk
#define UKL_P2S_KA , (UKL_GLOBAL uint32_t*)(at + 6)
#else
#define UKL_P2S_KP
#define UKL_P2S_KA
#define UKL_P2S_C(k) do { } while (0)
#define UKL_P2S_CP
#define UKL_P2S_CA
#define UKL_P2S_CON 0
#endif
// The rare list's tag (an entry's list, past the side lists'): its first entry's, its second's.
#define UKL_P2S_RARE 4u
#define UKL_P2S_RARE2 5u

// The token pass's answer at the record starting at `pos`: 1 a token (its kind, nodes, last node's start, end), else 0.
UKL_INLINE uint32_t ukl_p2s_token(UKL_PRIVATE UklP1Recs* starts, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t pos, UKL_PRIVATE uint32_t* kind,
                                  UKL_PRIVATE uint32_t* nodes, UKL_PRIVATE uint32_t* last, UKL_PRIVATE uint32_t* end)
{
    UKL_PRIVATE const UklB* b = starts->b;
    if (pos >= b->n)
        return 0u;
    ukl_p1_load(starts, pos);
    uint32_t q = starts->q, p = pos - b->off - UKL_P1_LB(b) * q;
    if (starts->bq == UKL_P1_NONE)
        ukl_p1_tokens(starts);
    uint32_t bm = starts->bq;
    if (((bm >> p) & 1u) == 0u)
        return 0u;
    uint32_t w = tokens[starts->rq + ukl_popcount32(bm & ((1u << p) - 1u))];
    uint32_t tag = w & 15u;
    if (tag == UKL_TOKEN_NONE || tag == UKL_TOKEN_REFUSED)
        return 0u;
    if (tag == UKL_TOKEN_LONG) {
        UKL_GLOBAL const uint32_t* t = tokens + room + UKL_TOKEN_LONG_WORDS * (w >> 4);
        if (t[6] != UKL_P1_NONE)
            return 0u;
        *end = t[2];
        *kind = t[3];
        *nodes = t[4];
        *last = t[5];
    } else {
        *kind = tag;
        *nodes = (w >> 4) & 15u;
        *last = pos + ((w >> 8) & 255u);
        *end = pos + (w >> 16);
    }
    return 1u;
}

// The latest value not `UKL_FS_NONE` among the lanes before this one (`NONE`: none).
UKL_INLINE uint32_t ukl_p2s_latest_before(uint32_t v, uint32_t lane __UKL_PARAMS)
{
    UKL_UNROLL
    for (uint32_t s = 1u; s < UKL_SIMD_WIDTH; s <<= 1) {
        uint32_t y = ukl_sg_shuffle(v, lane >= s ? lane - s : lane __UKL_ARGS);
        if (lane >= s && v == UKL_FS_NONE)
            v = y;
    }
    uint32_t x = ukl_sg_shuffle(v, lane > 0u ? lane - 1u : 0u __UKL_ARGS);
    return lane > 0u ? x : UKL_FS_NONE;
}

// Word `w` of level `k`'s base (`bt`: a lane's bases), `k` a lane's own: past the levels, none (0 nodes).
UKL_INLINE uint32_t ukl_p2s_base(UKL_LOCAL const uint32_t* bt, int32_t k, uint32_t w)
{
    if (k < 0 || k > (int32_t)UKL_FS_J)
        return w == 0u ? 0u : UKL_FS_NONE;
    return bt[UKL_P2S_BW * (uint32_t)k + w];
}

// A record's step as the map read it, kept for the write: its start, its entry (`UKL_P2S_X_*`), its token's answer.
// The entry's words are the tables' again at the write (constants), not registers held across the scan.
#define UKL_P2S_X_NONE 0xffffffffu
#define UKL_P2S_X_END 0x80000000u
typedef struct UklP2sRec {
    uint32_t pos, x, te, tl, kt;
} UklP2sRec;

// A record's step from its entry: its ops (`word`), their arguments, what it leaves the last token's end.
typedef struct UklP2sStep {
    uint32_t word, a0, a1, eff, kind, tn;
} UklP2sStep;
UKL_INLINE UklP2sStep ukl_p2s_step(UKL_PRIVATE const UklP2sRec* r)
{
    UklP2sStep t;
    t.kind = r->kt & 255u;
    t.tn = r->kt >> 8;
    t.eff = UKL_P2S_E_KEEP;
    t.word = UKL_P1_PLACES;
    t.a0 = t.a1 = 0u;
    if (r->x == UKL_P2S_X_NONE)
        return t;
    if ((r->x & UKL_P2S_X_END) != 0u) {
        uint32_t p = r->x & ~UKL_P2S_X_END;
        t.word = UKL_P2S_END(p);
        t.a0 = UKL_P2S_END_ARGS(2u * p);
        t.a1 = UKL_P2S_END_ARGS(2u * p + 1u);
    } else {
        t.word = UKL_P1_TABLE(r->x);
        t.a0 = UKL_P2S_ARGS(2u * r->x);
        t.a1 = UKL_P2S_ARGS(2u * r->x + 1u);
        t.eff = UKL_P2S_E(r->x);
    }
    if ((t.word & 63u) == UKL_P1_PLACES)
        t.word = UKL_P1_PLACES;
    return t;
}

// The node number a record's op `o` (its argument `arg`) gives: a token's by its kind.
UKL_INLINE uint32_t ukl_p2s_code(UKL_PRIVATE const UklP2sStep* t, uint32_t op, uint32_t arg)
{
    return op == UKL_P1_T_OP_TOKEN ? UKL_P2S_TOKEN_CODE(arg + t->kind) : arg;
}

// A token's nodes as written: 1 a leaf, 2 a leaf in (a node and its content), else the rare list's.
UKL_INLINE uint32_t ukl_p2s_shape(UKL_PRIVATE const UklB* b, uint32_t pos, uint32_t tn)
{
    if (tn == 1u)
        return 1u;
    if (tn == 2u && b->src[pos + 1u] != 0x5cu)
        return 2u;
    return 3u;
}

// Op `k` of a record's step and its argument.
UKL_INLINE uint32_t ukl_p2s_op(UKL_PRIVATE const UklP2sStep* t, uint32_t k) { return (t->word >> (16u + 4u * k)) & 15u; }
UKL_INLINE uint32_t ukl_p2s_arg(UKL_PRIVATE const UklP2sStep* t, uint32_t k) { return ((k < 2u ? t->a0 : t->a1) >> (16u * (k & 1u))) & 0xffffu; }

// The record `o` records after the one starting at `pos` (a record): forward over the lane blocks' masks.
UKL_INLINE uint32_t ukl_p2s_select(UKL_PRIVATE const UklB* b, uint32_t pos, uint32_t o)
{
    uint32_t rel = pos - b->off, q = rel / UKL_P1_LB(b);
    uint32_t m = (uint32_t)b->mk[b->slots * q] & ~((1u << (rel % UKL_P1_LB(b))) - 1u);
    while (ukl_popcount32(m) <= o) {
        o -= ukl_popcount32(m);
        q++;
        if (q >= b->nw)
            return b->n;
        m = b->mk[b->slots * q];
    }
    for (; o > 0u; o--)
        m &= m - 1u;
    return b->off + UKL_P1_LB(b) * q + ukl_ctz32(m);
}

// The record before the one starting at `pos` (not the file's first): back over the masks.
UKL_INLINE uint32_t ukl_p2s_before(UKL_PRIVATE const UklB* b, uint32_t pos)
{
    uint32_t rel = pos - b->off, q = rel / UKL_P1_LB(b);
    uint32_t m = (uint32_t)b->mk[b->slots * q] & ((1u << (rel % UKL_P1_LB(b))) - 1u);
    while (m == 0u && q > 0u) {
        q--;
        m = b->mk[b->slots * q];
    }
    return b->off + UKL_P1_LB(b) * q + 31u - ukl_clz32(m);
}

// Frame `fi` open at run `j0`'s start (its children `fi` levels below; `fd0` frames open there), as a turn uses it:
// its children, its last child and that one's start (the next inner frame's node's start), from Part 2a's. Below the
// root's, the root's own (one child, node 0); below that, none.
UKL_INLINE void ukl_p2s_frame(UKL_PRIVATE const UklB* b, uint32_t j0, int32_t fd0, uint32_t fi, UKL_PRIVATE uint32_t* kids, UKL_PRIVATE uint32_t* last,
                              UKL_PRIVATE uint32_t* lstart)
{
    int32_t lvl = fd0 - 1 - (int32_t)fi;
    *kids = 0u;
    *last = UKL_FS_NONE;
    *lstart = 0u;
    if (lvl < -1)
        return;
    uint32_t fw[2u * UKL_WMID_FRAME];
    int32_t lo = lvl < 0 ? 0 : lvl, hi = lvl + 2 < fd0 ? lvl + 2 : fd0;
    if (hi > lo)
        ukl_p2_frames(b, j0, lo, hi, fw);
    // The next inner frame's node: the last child's start.
    if (lvl + 1 < fd0)
        *lstart = fw[UKL_WMID_FRAME * (uint32_t)(lvl + 1 - lo) + 3u];
    if (lvl < 0) {
        *kids = 1u;
        *last = 0u;
        return;
    }
    *kids = fw[1];
    *last = fw[2] == CLIF_W_NONE ? UKL_FS_NONE : fw[2];
}

// Run `j`'s turn of `UKL_SIMD_WIDTH` lanes from record `t0` (a run's first), lane `lane` its records: map, scan, write.
UKL_INLINE void ukl_p2s_turn(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t t0, bool first, uint32_t lane,
                             UKL_PRIVATE UklWMid* d, UKL_LOCAL uint32_t* tabs UKL_P2S_CP __UKL_PARAMS)
{
#if UKL_P2S_CON
    long long tc = clock64();
#endif
    uint32_t count = b->count, j0 = t0 / UKL_B_RUN;
    UKL_GLOBAL const uint8_t* pb = (UKL_GLOBAL const uint8_t*)ukl_p1_rec_places(b);
    UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * j0;
    uint32_t n0 = rw[5], prev0 = rw[6] == UKL_P1_NONE ? 0u : rw[6];
    int32_t fd0 = (int32_t)rw[0];
    // The lane's records, and the file's end after its last where it holds the last.
    uint32_t a = t0 + lane * UKL_P2S_R;
    uint32_t z = a + UKL_P2S_R < count ? a + UKL_P2S_R : count;
    bool live = a < count, ends = live && z == count;
    // Map: each record's step, read once.
    UklP2sRec rec[UKL_P2S_R + 1u];
    uint32_t nrec = 0u, cnt = 0u, lstart = UKL_FS_NONE, eend = UKL_FS_NONE;
    UklFsLane s;
    ukl_fs_lane_init(&s);
    UklP1Recs recs;
    // The start of the record before the one the map is at.
    uint32_t before = 0u;
    // The last token's end before the turn (lane 0's): its record before's, a closer's byte past it or a token's end.
    uint32_t ebefore = 0u;
    if (live) {
        // From the record before the lane's: an empty pair's leaf at its first starts there.
        // Its first record from its run's (Part 1's span words): forward over the masks, not a search of the file.
        uint32_t a1 = a > 0u ? a - 1u : 0u, run = a / UKL_B_RUN, o = a % UKL_B_RUN;
        uint32_t pr = ukl_b_span(b, run)[5], pa = o == 0u ? pr : ukl_p2s_select(b, pr, o);
        ukl_p1_recs(&recs, b, count, a1, a > 0u ? ukl_p2s_before(b, pa) : pa);
        UKL_P2S_C(9);
        if (a > 0u) {
            // Past its token, as the walk reads on.
            uint32_t pp = UklP1Recs_get(&recs, a1), c0 = UKL_B_BRACKET(b->src[pp]);
            before = pp;
            uint32_t k2 = 0u, tn = 0u, tl = 0u, te = 0u;
            uint32_t tk = ukl_p2s_token(&recs, tokens, room, pp, &k2, &tn, &tl, &te);
            if (tk == 1u)
                recs.skip = te;
            ebefore = c0 != 0u && ((c0 - 1u) & 1u) == 0u ? pp + 1u : tk == 1u ? te : 0u;
        }
    }
    UKL_P2S_C(0);
    // The record before the lane's first (an empty pair's leaf at it starts there).
    uint32_t bfirst = before;
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_P2S_R; k++) {
        uint32_t i = a + k;
        bool at_end = ends && i == count;
        if (!live || (i >= z && !at_end))
            continue;
        UklP2sRec r;
        r.x = UKL_P2S_X_NONE;
        r.te = r.tl = r.kt = 0u;
        if (at_end) {
            uint32_t p = count == 0u ? 0u : (uint32_t)pb[ukl_p1_place_at(count - 1u) + 1u];
            r.pos = b->n;
            if (p < UKL_P1_PLACES)
                r.x = UKL_P2S_X_END | p;
        } else {
            uint32_t p = (uint32_t)pb[ukl_p1_place_at(i)];
            r.pos = UklP1Recs_get(&recs, i);
            if (p < UKL_P1_PLACES) {
                uint32_t kind = 0u, tn = 0u;
                UKL_P2S_C(1);
                if (ukl_p2s_token(&recs, tokens, room, r.pos, &kind, &tn, &r.tl, &r.te) == 1u) {
                    recs.skip = r.te;
                    r.kt = kind | (tn << 8);
                }
                UKL_P2S_C(10);
                uint32_t nb = b->src[UklP1Recs_get(&recs, i + 1u)];
                r.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + UKL_P1_CLASS(b->src[r.pos]) * UKL_P1_CLASSES + UKL_P1_CLASS(nb);
            }
        }
        UklP2sStep t = ukl_p2s_step(&r);
        // Its events.
        for (uint32_t o = 0u; o < 4u; o++) {
            uint32_t op = ukl_p2s_op(&t, o);
            if (op == 0u)
                break;
            if (op == UKL_P1_T_OP_CLOSE) {
                ukl_fs_lane_close(&s);
                continue;
            }
            uint32_t st = op == UKL_P1_T_OP_CHILD_PREV ? before : r.pos;
            ukl_fs_lane_node(&s, n0 + cnt, st);
            if (op == UKL_P1_T_OP_TOKEN) {
                uint32_t sh = ukl_p2s_shape(b, r.pos, t.tn);
                cnt += sh == 3u ? t.tn : sh;
                lstart = sh == 1u ? r.pos : sh == 2u ? r.pos + 1u : r.tl;
            } else {
                cnt++;
                lstart = st;
            }
            if (op == UKL_P1_T_OP_OPEN)
                ukl_fs_lane_open(&s);
        }
        if (t.eff == UKL_P2S_E_TOKEN)
            eend = r.te;
        else if (t.eff == UKL_P2S_E_RECORD)
            eend = r.pos + 1u;
        rec[k] = r;
        nrec = k + 1u;
        before = r.pos;
    }
    UKL_P2S_C(1);
    // Scan: the lanes' summaries, nodes, last node's start, last token's end, depth.
    uint32_t x0 = n0 + ukl_sg_exclusive_sum(cnt, lane __UKL_ARGS);
    // The map numbered the lane's nodes from the turn's first; from the lane's own first now the count before it is in.
    UKL_UNROLL
    for (uint32_t j = 0u; j < UKL_FS_J; j++)
        if (s.last[j] != UKL_FS_NONE)
            s.last[j] += x0 - n0;
    uint32_t ps0 = ukl_p2s_latest_before(lstart, lane __UKL_ARGS);
    uint32_t e0 = ukl_p2s_latest_before(eend, lane __UKL_ARGS);
    UklFs r5[UKL_FS_ROUNDS_MAX];
    UklFs incl = ukl_fs_scan(ukl_fs_lane_sum(&s), r5, lane __UKL_ARGS);
    // Every lane shuffles (CUDA's shuffles take the whole group), lane 0 from itself.
    uint32_t ldv = ukl_sg_shuffle((uint32_t)incl.d, lane > 0u ? lane - 1u : 0u __UKL_ARGS);
    int32_t ld = lane > 0u ? (int32_t)ldv : 0;
    ukl_fs_lane_table(&s, tabs, lane);
    if (ps0 == UKL_FS_NONE)
        ps0 = prev0;
    uint32_t eb = ukl_sg_shuffle(ebefore, 0u __UKL_ARGS);
    if (e0 == UKL_FS_NONE)
        e0 = eb;
    ukl_sg_barrier();
    UKL_P2S_C(2);
    // Each level's nodes before the lane (level `k` below its start, to below its lowest): the walk back, into the
    // lane's bases.
    UKL_LOCAL uint32_t* bt = tabs + UKL_P2S_BASES + UKL_P2S_BW * (UKL_FS_J + 1u) * lane;
    UKL_LOCAL uint32_t* ft = tabs + UKL_P2S_FRAMES;
    uint32_t below = 0u;
    uint32_t most = ukl_sg_max(live ? (uint32_t)(1 - s.m) : 0u __UKL_ARGS);
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_FS_J; k++) {
        if (k > most)
            continue;
        UklFsBase bb = ukl_fs_base(r5, lane, -(int32_t)k, tabs __UKL_ARGS);
        bt[UKL_P2S_BW * k] = bb.n;
        bt[UKL_P2S_BW * k + 1u] = bb.last;
        bt[UKL_P2S_BW * k + 2u] = bb.lstart;
        if (bb.below)
            below |= 1u << k;
    }
    UKL_P2S_C(3);
    // Where the walk reaches the turn's start, the frames open there: `ft[f]`, the frame `f` levels below it, for the
    // first `UKL_SIMD_WIDTH` (its children, its last child, that one's start). The chunk's first turn reads them from
    // Part 2a's, a lane a frame; each later turn has the turn before's ends (below). A frame past them is Part 2a's,
    // read by the lane that needs it (a descent of more levels than lanes).
    if (first) {
        uint32_t fk, fl, fs;
        ukl_p2s_frame(b, j0, fd0, lane, &fk, &fl, &fs);
        ft[3u * lane] = fk;
        ft[3u * lane + 1u] = fl;
        ft[3u * lane + 2u] = fs;
        ukl_sg_barrier();
    }
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_FS_J; k++) {
        int32_t fi = (int32_t)k - ld;
        if (k > most || ((below >> k) & 1u) == 0u || fi < 0)
            continue;
        uint32_t fk, fl, fs;
        if ((uint32_t)fi < UKL_SIMD_WIDTH) {
            UKL_LOCAL const uint32_t* fe = ft + 3u * (uint32_t)fi;
            fk = fe[0];
            fl = fe[1];
            fs = fe[2];
        } else {
            ukl_p2s_frame(b, j0, fd0, (uint32_t)fi, &fk, &fl, &fs);
        }
        bt[UKL_P2S_BW * k] += fk;
        if (bt[UKL_P2S_BW * k + 1u] == UKL_FS_NONE) {
            bt[UKL_P2S_BW * k + 1u] = fl;
            bt[UKL_P2S_BW * k + 2u] = fs;
        }
    }
    // The frames open at the next turn's start (lane `f`: `f` levels below this turn's end): the walk back from past
    // the last lane, and where it reaches this turn's start, the frame open there.
    {
        int32_t dt = (int32_t)ukl_sg_shuffle((uint32_t)incl.d, UKL_SIMD_WIDTH - 1u __UKL_ARGS);
        UklFsBase eb = ukl_fs_base(r5, UKL_SIMD_WIDTH, -(int32_t)lane, tabs __UKL_ARGS);
        int32_t fi = (int32_t)lane - dt;
        if (eb.below && fi >= 0) {
            uint32_t fk, fl, fs;
            if ((uint32_t)fi < UKL_SIMD_WIDTH) {
                UKL_LOCAL const uint32_t* fe = ft + 3u * (uint32_t)fi;
                fk = fe[0];
                fl = fe[1];
                fs = fe[2];
            } else {
                ukl_p2s_frame(b, j0, fd0, (uint32_t)fi, &fk, &fl, &fs);
            }
            eb.n += fk;
            if (eb.last == UKL_FS_NONE) {
                eb.last = fl;
                eb.lstart = fs;
            }
        }
        ukl_sg_barrier();
        ft[3u * lane] = eb.n;
        ft[3u * lane + 1u] = eb.last;
        ft[3u * lane + 2u] = eb.lstart;
    }
    UKL_P2S_C(4);
    // Write: each record's nodes' cells, a close's length and size.
    ukl_fs_lane_init(&s);
    uint32_t xn = x0, prev = ps0, e = e0, bp = bfirst;
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_P2S_R; k++) {
        if (k >= nrec)
            continue;
        UklP2sRec r = rec[k];
        UklP2sStep t = ukl_p2s_step(&r);
        uint32_t i = a + k;
        uint32_t ein = e;
        for (uint32_t o = 0u; o < 4u; o++) {
            uint32_t op = ukl_p2s_op(&t, o);
            if (op == 0u)
                break;
            uint32_t arg = ukl_p2s_arg(&t, o);
            // The parent, or a close's node: the last node a level up (in the lane, else before it).
            bool f1 = ((s.full >> 1) & 1u) != 0u;
            uint32_t p = s.last[1], ps = s.lstart[1];
            if (p == UKL_FS_NONE && f1) {
                p = ukl_p2s_base(bt, 1 - s.d, 1u);
                ps = ukl_p2s_base(bt, 1 - s.d, 2u);
            }
            if (op == UKL_P1_T_OP_CLOSE) {
                uint32_t end = arg == UKL_P2S_END_E ? ein : arg == UKL_P2S_END_TOKEN ? r.te : arg == UKL_P2S_END_RECORD ? r.pos + 1u : b->n;
                if (p != UKL_FS_NONE) {
                    uint32_t pb2 = p / CLIF_W_Z, size = xn - p;
                    uint64_t rm = ukl_wmid_room(d, pb2);
                    ukl_wmid_put_in(d, rm, pb2, 2u, p % CLIF_W_Z, (uint64_t)(end - ps));
                    if (size > 1u)
                        ukl_wmid_put_in(d, rm, pb2, 0u, p % CLIF_W_Z, (uint64_t)size << 1);
                }
                ukl_fs_lane_close(&s);
                continue;
            }
            // A node: its rank and last sibling (in the lane, else its level's before it).
            bool f0 = (s.full & 1u) != 0u;
            uint32_t rank = s.kids[0] + (f0 ? ukl_p2s_base(bt, -s.d, 0u) : 0u), last = s.last[0];
            if (last == UKL_FS_NONE && f0)
                last = ukl_p2s_base(bt, -s.d, 1u);
            uint32_t st = op == UKL_P1_T_OP_CHILD_PREV ? bp : r.pos;
            uint32_t code = ukl_p2s_code(&t, op, arg), sh = op == UKL_P1_T_OP_TOKEN ? ukl_p2s_shape(b, r.pos, t.tn) : 1u;
            uint32_t xi = xn;
            if (sh == 3u) {
                // The rare list: its record, number, node, parent, rank, last sibling and the start before it.
                uint32_t kk = ukl_atomic_add(d->kept + UKL_WMID_K_COUNT, 2u);
                if (kk + 1u < d->kept[UKL_WMID_K_ROOM]) {
                    UKL_GLOBAL uint32_t* en = d->kept + ukl_wmid_pool(d->kept) + (uint64_t)kk * UKL_WMID_K_ENTRY;
                    en[0] = i;
                    en[1] = UKL_P2S_RARE | (code << 3);
                    en[2] = xi;
                    en[3] = p;
                    en[4] = rank;
                    en[5] = UKL_P2S_RARE2;
                    en[6] = last;
                    en[7] = xi == 0u ? st : prev;
                }
                prev = r.tl;
                xn += t.tn;
            } else {
                uint32_t bq = xi / CLIF_W_Z, jq = xi % CLIF_W_Z;
                if (bq != d->hb || xi == 0u)
                    ukl_wmid_hold(d, bq);
                // The link of the node before: its parent's first child's, or the last sibling's.
                if (xi > 0u && p != UKL_FS_NONE && xi - 1u != p) {
                    uint64_t v = rank % CLIF_W_K == 0u ? ((uint64_t)(xi - p) << 2) | 3u : ((uint64_t)(xi - last) << 2) | 1u;
                    uint32_t b1 = (xi - 1u) / CLIF_W_Z;
                    ukl_wmid_put_in(d, b1 == bq ? d->room : ukl_wmid_room(d, b1), b1, 0u, (xi - 1u) % CLIF_W_Z, v);
                }
                ukl_wmid_code(d, jq, code);
                ukl_wmid_put(d, 1u, jq, xi == 0u ? 0u : (uint64_t)(st - prev));
                if (jq % CLIF_W_K == 0u)
                    ukl_wmid_checkpoint(d, jq, st);
                prev = st;
                xn++;
                if (op == UKL_P1_T_OP_CHILD || op == UKL_P1_T_OP_CHILD_PREV) {
                    ukl_wmid_put(d, 2u, jq, (uint64_t)(r.pos + 1u - st));
                } else if (op == UKL_P1_T_OP_TOKEN) {
                    ukl_wmid_put(d, 2u, jq, (uint64_t)(r.te - st));
                    if (sh == 2u) {
                        // Its content: the node's first child, so no link describes it.
                        ukl_wmid_put(d, 0u, jq, 2u << 1);
                        uint32_t ci = xn, cb = ci / CLIF_W_Z, cj = ci % CLIF_W_Z, cs = st + 1u;
                        if (cb != d->hb)
                            ukl_wmid_hold(d, cb);
                        ukl_wmid_code(d, cj, UKL_P2S_CHILD);
                        ukl_wmid_put(d, 1u, cj, (uint64_t)(cs - st));
                        if (cj % CLIF_W_K == 0u)
                            ukl_wmid_checkpoint(d, cj, cs);
                        ukl_wmid_put(d, 2u, cj, (uint64_t)(r.te - 1u - cs));
                        prev = cs;
                        xn++;
                    }
                }
            }
            ukl_fs_lane_node(&s, xi, st);
            if (op == UKL_P1_T_OP_OPEN)
                ukl_fs_lane_open(&s);
        }
        if (t.eff == UKL_P2S_E_TOKEN)
            e = r.te;
        else if (t.eff == UKL_P2S_E_RECORD)
            e = r.pos + 1u;
        bp = r.pos;
    }
    ukl_sg_barrier();
    UKL_P2S_C(5);
}

// Chunk `c` of the file `b` (a SIMD group, its lane `lane`): its turns, each a turn's records written.
UKL_INLINE void ukl_p2s_chunk(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t c, uint32_t lane, UKL_GLOBAL const uint8_t* t,
                              UKL_GLOBAL uint32_t* kept, UKL_LOCAL uint32_t* tabs UKL_P2S_KP __UKL_PARAMS)
{
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t count = b->count, room = UKL_B_M(b)[UKL_LEX_ROOM];
    uint32_t nof[UKL_WMID_FRAME];
    UklWMid d = ukl_wmid_resume(t, 0u, 0u, 0u, nof, 0u, kept);
#if UKL_P2S_CON
    unsigned long long ck[11] = {0ull, 0ull, 0ull, 0ull, 0ull, 0ull, 0ull, 0ull, 0ull, 0ull, 0ull};
#endif
    for (uint32_t u = 0u; u < UKL_B_RUN / UKL_P2S_R; u++) {
        uint32_t t0 = c * UKL_SIMD_WIDTH * UKL_B_RUN + u * UKL_SIMD_WIDTH * UKL_P2S_R;
        if (t0 >= count || ukl_p1_span_place(b)[t0 / UKL_B_RUN] >= UKL_P1_PLACES)
            break;
        ukl_p2s_turn(b, tokens, room, t0, u == 0u, lane, &d, tabs UKL_P2S_CA __UKL_ARGS);
#if UKL_P2S_CON
        ck[6]++;
        ck[7] += (count - t0 < UKL_SIMD_WIDTH * UKL_P2S_R ? count - t0 : UKL_SIMD_WIDTH * UKL_P2S_R);
#endif
    }
#if UKL_P2S_CON
    if (lane == 0u) {
        // Past the file's row (the host's 16 words, zeroed): each part's cycles / 64, the turns, the records.
        UKL_GLOBAL uint32_t* w = clk;
        for (int k = 0; k < 11; k++)
            atomicAdd(&w[k], (uint32_t)(k < 6 || k > 8 ? ck[k] >> 6 : ck[k]));
    }
#endif
}

// Rare list entry `k` (its first: `UKL_P2S_RARE`): the token at its record walked by the grammar's walk (`UklP2`), from
// its node, its parent's frame (its rank and last sibling) and the start before it.
UKL_INLINE void ukl_p2s_rare(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, UKL_GLOBAL const uint8_t* t, UKL_GLOBAL uint32_t* kept, uint32_t k)
{
    if (k + 1u >= kept[UKL_WMID_K_COUNT] || k + 1u >= kept[UKL_WMID_K_ROOM])
        return;
    UKL_GLOBAL const uint32_t* en = kept + ukl_wmid_pool(kept) + (uint64_t)k * UKL_WMID_K_ENTRY;
    if ((en[1] & 7u) != UKL_P2S_RARE)
        return;
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t i = en[0], code = en[1] >> 3;
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, b->count, i, ukl_b_locate(b, i));
    uint32_t f[2u * UKL_WMID_FRAME];
    f[0] = en[3];
    f[1] = en[4];
    f[2] = en[6] == UKL_FS_NONE ? CLIF_W_NONE : en[6];
    f[3] = 0u;
    f[4] = 0u;
    UklP2 d;
    d.w = ukl_wmid_resume(t, 0u, en[2], en[7], f, en[3] == UKL_FS_NONE ? 0u : 1u, kept);
    d.tokens = tokens;
    d.room = UKL_B_M(b)[UKL_LEX_ROOM];
    uint32_t n[UKL_P2_PRIM_N];
    for (uint32_t q = 0u; q < UKL_P2_PRIM_N; q++)
        n[q] = code;
    uint32_t ip = i;
    UKL_P2_PRIMITIVE(b->src, &recs, &d, &ip, n);
}

// The file at tier 1 row `at`, chunk `c`'s SIMD group (Part 2b's rows), its writer's region `wt` and row `row`, its
// scratch in `aux`.
UKL_INLINE void ukl_p2s_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint8_t* wt, UKL_GLOBAL uint32_t* aux, UKL_GLOBAL const uint32_t* row,
                               uint32_t c, uint32_t lane, UKL_LOCAL uint32_t* tabs __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, blk, at);
    UklBWords m = UKL_B_M(&b);
    if (m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE || ukl_p1_err(&b)[0] != UKL_P1_NONE)
        return;
    if (c >= b.chunks)
        return;
    ukl_p2s_chunk(&b, blk + at[4], c, lane, wt + row[0], aux + row[1], tabs UKL_P2S_KA __UKL_ARGS);
}
