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
// The turn's window of records (`UKL_P2S_NEED`, from the one before lane 0's first to the one after the last lane's
// last): their starts, then their tokens' places in the tokens (`UKL_P1_NONE`: none), decoded by the group from Part
// 1's lane blocks.
#define UKL_P2S_NEED (UKL_SIMD_WIDTH * UKL_P2S_R + 2u)
#define UKL_P2S_WIN (UKL_P2S_FRAMES + 3u * UKL_SIMD_WIDTH)
// The rooms of the tape blocks a turn writes (`UKL_P2S_ROOMS_N` from the one holding its first node's before), read
// once a turn by the group: two words each.
#define UKL_P2S_ROOMS_N 4u
#define UKL_P2S_ROOMS (UKL_P2S_WIN + 2u * UKL_P2S_NEED)
// The window's round of blocks (`ukl_p2s_window`): each lane's block's first record in the round, its records, its
// token-bearing records, its first token's place.
#define UKL_P2S_WR (UKL_P2S_ROOMS + 2u * UKL_P2S_ROOMS_N)
#define UKL_P2S_SHARED (UKL_P2S_WR + 4u * UKL_SIMD_WIDTH)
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
    t.kind = r->kt & 127u;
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

// A token's nodes as written: 1 a leaf, 2 a leaf in (a node and its content: the token pass's `leaf_in`, kept in its
// word), else the rare list's.
UKL_INLINE uint32_t ukl_p2s_shape(UKL_PRIVATE const UklP2sRec* r)
{
    uint32_t tn = r->kt >> 8;
    return tn == 1u ? 1u : tn == 2u && ((r->kt >> 7) & 1u) != 0u ? 2u : 3u;
}

// Op `k` of a record's step and its argument.
UKL_INLINE uint32_t ukl_p2s_op(UKL_PRIVATE const UklP2sStep* t, uint32_t k) { return (t->word >> (16u + 4u * k)) & 15u; }
UKL_INLINE uint32_t ukl_p2s_arg(UKL_PRIVATE const UklP2sStep* t, uint32_t k) { return ((k < 2u ? t->a0 : t->a1) >> (16u * (k & 1u))) & 0xffffu; }

// Lane block `q`'s token-bearing records' mask and its first token's place in the tokens (`ukl_p1_tokens`'s).
UKL_INLINE uint32_t ukl_p2s_bears(UKL_PRIVATE const UklB* b, uint32_t q, UKL_PRIVATE uint32_t* rq)
{
    UklBWords m = UKL_B_M(b);
    uint32_t nt = (m[7] >> 16) & 255u, bears = m[7] >> 24, bm = 0u;
    for (uint32_t t = 0u; t < nt; t++)
        if (((bears >> t) & 1u) != 0u)
            bm |= b->mk[b->slots * q + 1u + t];
    *rq = ukl_p1_tbase(m, q / (UKL_SIMD_WIDTH * b->per), nt, bears) + b->mk[b->slots * q + nt + 4u];
    return bm;
}

// The token at the record starting at `pos` in lane block `q` (bit `p`): its place in the tokens, else `UKL_P1_NONE`.
UKL_INLINE uint32_t ukl_p2s_tok_at(UKL_PRIVATE const UklB* b, uint32_t pos)
{
    if (pos >= b->n)
        return UKL_P1_NONE;
    uint32_t q = (pos - b->off) / UKL_P1_LB(b), p = pos - b->off - UKL_P1_LB(b) * q, rq;
    uint32_t bm = ukl_p2s_bears(b, q, &rq);
    return ((bm >> p) & 1u) != 0u ? rq + ukl_popcount32(bm & ((1u << p) - 1u)) : UKL_P1_NONE;
}

// The token pass's answer at token place `k` (`ukl_p2s_tok_at`'s) for the record starting at `pos`: 1 a token (its
// kind, with 128 where it is a leaf in its delimiters alone; its nodes, last node's start, end), else 0.
UKL_INLINE uint32_t ukl_p2s_token(UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t k, uint32_t pos, UKL_PRIVATE uint32_t* kind,
                                  UKL_PRIVATE uint32_t* nodes, UKL_PRIVATE uint32_t* last, UKL_PRIVATE uint32_t* end)
{
    if (k == UKL_P1_NONE)
        return 0u;
    uint32_t w = tokens[k];
    uint32_t tag = w & 15u;
    if (tag == UKL_TOKEN_NONE || tag == UKL_TOKEN_REFUSED)
        return 0u;
    if (tag == UKL_TOKEN_LONG) {
        UKL_GLOBAL const uint32_t* t = tokens + room + UKL_TOKEN_LONG_WORDS * (w >> 4);
        if (t[6] != UKL_P1_NONE)
            return 0u;
        *end = t[2];
        *kind = t[3] | (t[7] != 0u ? 128u : 0u);
        *nodes = t[4];
        *last = t[5];
    } else {
        uint32_t f = (w >> 4) & 15u;
        *kind = tag | (f == 0u ? 128u : 0u);
        *nodes = f == 0u ? 2u : f;
        *last = pos + ((w >> 8) & 255u);
        *end = pos + (w >> 16);
    }
    return 1u;
}

// The start of the record before run-start record `t0` (`t0` itself for the file's first): the run's first's from its
// span word, then the nearest record back, the group reading a block a lane back from it (by the ranks past that).
UKL_INLINE uint32_t ukl_p2s_first(UKL_PRIVATE const UklB* b, uint32_t t0, uint32_t lane __UKL_PARAMS)
{
    uint32_t pr = t0 + 1u == b->count ? UKL_B_M(b)[UKL_LEX_LAST] - 1u : ukl_b_span(b, t0 / UKL_B_RUN)[5];
    if (t0 == 0u)
        return pr;
    uint32_t lb = UKL_P1_LB(b), q0 = (pr - b->off) / lb, p0 = pr - b->off - lb * q0;
    uint32_t m = lane <= q0 ? (uint32_t)b->mk[b->slots * (q0 - lane)] : 0u;
    if (lane == 0u)
        m &= (1u << p0) - 1u;
    uint32_t at = ukl_sg_min(m != 0u ? lane : UKL_SIMD_WIDTH __UKL_ARGS);
    uint32_t mm = ukl_sg_shuffle(m, at < UKL_SIMD_WIDTH ? at : 0u __UKL_ARGS);
    if (at < UKL_SIMD_WIDTH)
        return b->off + lb * (q0 - at) + 31u - ukl_clz32(mm);
    return ukl_b_locate(b, t0 - 1u);
}

// Lane block `qj`'s words a window reads, all loaded at once: its records, its token-bearing records, its first
// token's place in the tokens (its place in its chunk and that chunk's first token's).
UKL_INLINE void ukl_p2s_blockw(UKL_PRIVATE const UklB* b, uint32_t qj, UKL_PRIVATE uint32_t* m, UKL_PRIVATE uint32_t* bm, UKL_PRIVATE uint32_t* rq)
{
    *m = *bm = *rq = 0u;
    if (qj >= b->nw)
        return;
    UklBWords mw = UKL_B_M(b);
    uint32_t nt = (mw[7] >> 16) & 255u, bears = mw[7] >> 24;
    UKL_GLOBAL const uint16_t* bw = b->mk + b->slots * qj;
    UklBWords sw = mw + mw[UKL_LEX_OS] + (qj / (UKL_SIMD_WIDTH * b->per)) * UKL_SIMD_WIDTH * mw[6];
    *m = bw[0];
    *rq = bw[nt + 4u];
    for (uint32_t t = 0u; t < nt; t++)
        if (((bears >> t) & 1u) != 0u) {
            *bm |= bw[1u + t];
            *rq += sw[3u + t];
        }
}

// A turn's reads that need nothing of the turn before but its window's first record: loaded a turn ahead, in flight
// while that turn works. Its window's first round (its first block, its first record's bit there, the lane's block's
// words), its run's words (its first node, the start before it, the frames open), the lane's records' entries (places and classes).
typedef struct UklP2sPre {
    uint32_t q, from, m, bm, rq;
    uint32_t n0, prev0, fd0;
    uint32_t pl[UKL_P2S_R + 1u];
} UklP2sPre;

// Turn `t0`'s reads ahead, its window's first record starting at `ps`.
UKL_INLINE UklP2sPre ukl_p2s_pre(UKL_PRIVATE const UklB* b, uint32_t t0, uint32_t ps, uint32_t lane)
{
    UklP2sPre x;
    uint32_t count = b->count, lb = UKL_P1_LB(b);
    x.q = ps >= b->n ? b->nw : (ps - b->off) / lb;
    x.from = ps >= b->n ? 0u : ps - b->off - lb * x.q;
    x.n0 = x.prev0 = x.fd0 = 0u;
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_P2S_R; k++)
        x.pl[k] = 0xffffu;
    if (t0 >= count) {
        x.m = x.bm = x.rq = 0u;
        return x;
    }
    ukl_p2s_blockw(b, x.q + lane, &x.m, &x.bm, &x.rq);
    UklBWords rw = ukl_p1_runs(b) + UKL_P1_RUNW * (t0 / UKL_B_RUN);
    x.n0 = rw[5];
    x.prev0 = rw[6] == UKL_P1_NONE ? 0u : rw[6];
    x.fd0 = rw[0];
    UKL_GLOBAL const uint16_t* pb = (UKL_GLOBAL const uint16_t*)ukl_p1_rec_places(b);
    uint32_t a = t0 + lane * UKL_P2S_R;
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_P2S_R; k++) {
        uint32_t i = a + k;
        if (i < count && k < UKL_P2S_R)
            x.pl[k] = pb[ukl_p1_place_at(i)];
        else if (i == count && a < count)
            x.pl[k] = pb[ukl_p1_place_at(count - 1u) + 1u];
    }
    return x;
}

// The `n`th set bit of `m` (`n` below its count): by halves.
UKL_INLINE uint32_t ukl_p2s_nth_bit(uint32_t m, uint32_t n)
{
    uint32_t at = 0u;
    UKL_UNROLL
    for (uint32_t w = 16u; w != 0u; w >>= 1) {
        uint32_t lo = ukl_popcount32(m & ((1u << w) - 1u));
        if (n >= lo) {
            n -= lo;
            m >>= w;
            at += w;
        } else {
            m &= (1u << w) - 1u;
        }
    }
    return at;
}

// The turn's window: records `wb` to `wb + UKL_P2S_NEED - 1` (the first's block and its own words in `pre`), their
// starts and tokens' places into `win`. The group reads the lane blocks side by side from the first's, a block a
// lane, and counts each block's records by a scan; then the round's records are spread over the lanes, a record a
// lane (each finds its block by a search of the counts, `wr`), so no lane writes a block's records one by one. A round
// of blocks without a record (a long token's) is passed by the ranks (`ukl_b_block`). The file's last record starts where tier 1 says (`UKL_LEX_LAST`),
// past it the file's end. Every lane takes the same rounds.
UKL_INLINE void ukl_p2s_window(UKL_PRIVATE const UklB* b, uint32_t wb, UKL_PRIVATE const UklP2sPre* pre, uint32_t lane, UKL_LOCAL uint32_t* win,
                               UKL_LOCAL uint32_t* wr __UKL_PARAMS)
{
    uint32_t count = b->count, lb = UKL_P1_LB(b);
    uint32_t want = wb + UKL_P2S_NEED < count - 1u ? wb + UKL_P2S_NEED : count - 1u;
    uint32_t c = wb, q = pre->q, from = pre->from, drop = 0u;
    uint32_t m = pre->m, bm = pre->bm, rq = pre->rq;
    bool ahead = true;
    while (c < want && q < b->nw) {
        uint32_t qj = q + lane;
        if (!ahead)
            ukl_p2s_blockw(b, qj, &m, &bm, &rq);
        ahead = false;
        if (lane == 0u) {
            m &= ~((1u << from) - 1u);
            for (uint32_t k = 0u; k < drop; k++)
                m &= m - 1u;
        }
        uint32_t pc = ukl_popcount32(m);
        uint32_t ex = ukl_sg_exclusive_sum(pc, lane __UKL_ARGS);
        uint32_t tot = ukl_sg_shuffle(ex + pc, UKL_SIMD_WIDTH - 1u __UKL_ARGS);
        wr[lane] = ex;
        wr[UKL_SIMD_WIDTH + lane] = m;
        wr[2u * UKL_SIMD_WIDTH + lane] = bm;
        wr[3u * UKL_SIMD_WIDTH + lane] = rq;
        ukl_sg_barrier();
        uint32_t take = want - c < tot ? want - c : tot;
        for (uint32_t e = lane; e < take; e += UKL_SIMD_WIDTH) {
            // Its block: the last whose first is at most `e` (one with records: the next's first is past `e`).
            uint32_t j = 0u;
            UKL_UNROLL
            for (uint32_t h = UKL_SIMD_WIDTH / 2u; h != 0u; h >>= 1)
                if (wr[j + h] <= e)
                    j += h;
            uint32_t mj = wr[UKL_SIMD_WIDTH + j], bj = wr[2u * UKL_SIMD_WIDTH + j];
            uint32_t p = ukl_p2s_nth_bit(mj, e - wr[j]);
            win[c + e - wb] = b->off + lb * (q + j) + p;
            win[UKL_P2S_NEED + c + e - wb] = ((bj >> p) & 1u) != 0u ? wr[3u * UKL_SIMD_WIDTH + j] + ukl_popcount32(bj & ((1u << p) - 1u)) : UKL_P1_NONE;
        }
        ukl_sg_barrier();
        c += tot;
        if (tot != 0u || q + UKL_SIMD_WIDTH >= b->nw) {
            q += UKL_SIMD_WIDTH;
            from = drop = 0u;
        } else {
            // A long token's blocks: to the block holding record `c`, past its records before it.
            q = ukl_b_block(b, c);
            from = 0u;
            drop = c - ukl_b_rank(b, q);
        }
    }
    // The file's last record and past it.
    uint32_t lastp = UKL_B_M(b)[UKL_LEX_LAST] - 1u;
    for (uint32_t k = lane; k < UKL_P2S_NEED; k += UKL_SIMD_WIDTH) {
        uint32_t i = wb + k;
        if (i + 1u == count) {
            win[k] = lastp;
            win[UKL_P2S_NEED + k] = ukl_p2s_tok_at(b, lastp);
        } else if (i >= count) {
            win[k] = b->n;
            win[UKL_P2S_NEED + k] = UKL_P1_NONE;
        }
    }
    ukl_sg_barrier();
}

// Block `bq`'s room: from the turn's (`rt`, from block `lo`), else from the writer's table.
UKL_INLINE uint64_t ukl_p2s_room(UKL_PRIVATE const UklWMid* d, UKL_LOCAL const uint32_t* rt, uint32_t lo, uint32_t bq)
{
    uint32_t k = bq - lo;
    if (bq >= lo && k < UKL_P2S_ROOMS_N)
        return (uint64_t)rt[2u * k] | ((uint64_t)rt[2u * k + 1u] << 32);
    return ukl_wmid_room(d, bq);
}
UKL_INLINE void ukl_p2s_hold(UKL_PRIVATE UklWMid* d, UKL_LOCAL const uint32_t* rt, uint32_t lo, uint32_t bq)
{
    d->room = ukl_p2s_room(d, rt, lo, bq);
    d->hb = bq;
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
UKL_INLINE void ukl_p2s_turn(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t nblk, uint32_t t0, bool first, uint32_t lane,
                             UKL_PRIVATE UklWMid* d, UKL_LOCAL uint32_t* tabs, UKL_PRIVATE UklP2sPre* pre UKL_P2S_CP __UKL_PARAMS)
{
#if UKL_P2S_CON
    long long tc = clock64();
#endif
    uint32_t count = b->count, j0 = t0 / UKL_B_RUN;
    // The turn's reads made a turn ahead (a chunk's first turn: now).
    uint32_t wb = t0 > 0u ? t0 - 1u : 0u;
    if (first)
        *pre = ukl_p2s_pre(b, t0, ukl_p2s_first(b, t0, lane __UKL_ARGS), lane);
    uint32_t n0 = pre->n0, prev0 = pre->prev0;
    int32_t fd0 = (int32_t)pre->fd0;
    // The lane's records, and the file's end after its last where it holds the last.
    uint32_t a = t0 + lane * UKL_P2S_R;
    uint32_t z = a + UKL_P2S_R < count ? a + UKL_P2S_R : count;
    bool live = a < count, ends = live && z == count;
    // Map: each record's step, read once.
    UklP2sRec rec[UKL_P2S_R + 1u];
    uint32_t nrec = 0u, cnt = 0u, lstart = UKL_FS_NONE, eend = UKL_FS_NONE;
    UklFsLane s;
    ukl_fs_lane_init(&s);
    // The rooms of the tape blocks the turn writes, read once by the group (in flight through the map and scans): from
    // the one holding the node before its first (the first's link).
    UKL_LOCAL uint32_t* rt = tabs + UKL_P2S_ROOMS;
    uint32_t rlo = n0 > 0u ? (n0 - 1u) / CLIF_W_Z : 0u;
    if (lane < UKL_P2S_ROOMS_N && rlo + lane < nblk) {
        uint64_t rm = ukl_wmid_room(d, rlo + lane);
        rt[2u * lane] = (uint32_t)rm;
        rt[2u * lane + 1u] = (uint32_t)(rm >> 32);
    }
    // The window: the turn's records, decoded by the group (`ukl_p2s_window`). The next turn's starts at this one's
    // last record but one, so its reads ahead go now.
    UKL_LOCAL uint32_t* win = tabs + UKL_P2S_WIN;
    ukl_p2s_window(b, wb, pre, lane, win, tabs + UKL_P2S_WR __UKL_ARGS);
    uint32_t t1 = t0 + UKL_SIMD_WIDTH * UKL_P2S_R;
    UklP2sPre nx = ukl_p2s_pre(b, t1, win[t1 - 1u - wb], lane);
    UKL_P2S_C(9);
    // The start of the record before the one the map is at.
    uint32_t before = 0u;
    // The last token's end before the turn (lane 0's): its record before's, a closer's byte past it or a token's end.
    uint32_t ebefore = 0u;
    if (live && a > 0u) {
        // From the record before the lane's: an empty pair's leaf at its first starts there.
        uint32_t pp = win[a - 1u - wb], c0 = UKL_B_BRACKET(b->src[pp]);
        before = pp;
        uint32_t k2 = 0u, tn = 0u, tl = 0u, te = 0u;
        uint32_t tk = ukl_p2s_token(tokens, room, win[UKL_P2S_NEED + a - 1u - wb], pp, &k2, &tn, &tl, &te);
        ebefore = c0 != 0u && ((c0 - 1u) & 1u) == 0u ? pp + 1u : tk == 1u ? te : 0u;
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
            uint32_t p = pre->pl[k] & 255u;
            r.pos = b->n;
            if (p < UKL_P1_PLACES)
                r.x = UKL_P2S_X_END | p;
        } else {
            uint32_t p = pre->pl[k] & 255u;
            r.pos = win[i - wb];
            if (p < UKL_P1_PLACES) {
                uint32_t kind = 0u, tn = 0u;
                UKL_P2S_C(1);
                if (ukl_p2s_token(tokens, room, win[UKL_P2S_NEED + i - wb], r.pos, &kind, &tn, &r.tl, &r.te) == 1u)
                    r.kt = kind | (tn << 8);
                UKL_P2S_C(10);
                // Its step's entry: the place and the byte classes Part 2a's walk stored (no byte of the source read).
                r.x = p * UKL_P1_CLASSES * UKL_P1_CLASSES + (pre->pl[k] >> 8);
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
                uint32_t sh = ukl_p2s_shape(&r);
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
                    uint64_t rm = ukl_p2s_room(d, rt, rlo, pb2);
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
            uint32_t code = ukl_p2s_code(&t, op, arg), sh = op == UKL_P1_T_OP_TOKEN ? ukl_p2s_shape(&r) : 1u;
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
                    ukl_p2s_hold(d, rt, rlo, bq);
                // The link of the node before: its parent's first child's, or the last sibling's.
                if (xi > 0u && p != UKL_FS_NONE && xi - 1u != p) {
                    uint64_t v = rank % CLIF_W_K == 0u ? ((uint64_t)(xi - p) << 2) | 3u : ((uint64_t)(xi - last) << 2) | 1u;
                    uint32_t b1 = (xi - 1u) / CLIF_W_Z;
                    ukl_wmid_put_in(d, b1 == bq ? d->room : ukl_p2s_room(d, rt, rlo, b1), b1, 0u, (xi - 1u) % CLIF_W_Z, v);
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
                            ukl_p2s_hold(d, rt, rlo, cb);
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
    *pre = nx;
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
    UklP2sPre pre;
    // The file's tape blocks (Part 1's node total's).
    uint32_t nblk = (ukl_p1_sum(b, b->chunks)[1] + CLIF_W_Z - 1u) / CLIF_W_Z;
    for (uint32_t u = 0u; u < UKL_B_RUN / UKL_P2S_R; u++) {
        uint32_t t0 = c * UKL_SIMD_WIDTH * UKL_B_RUN + u * UKL_SIMD_WIDTH * UKL_P2S_R;
        if (t0 >= count || ukl_p1_span_place(b)[t0 / UKL_B_RUN] >= UKL_P1_PLACES)
            break;
        ukl_p2s_turn(b, tokens, room, nblk, t0, u == 0u, lane, &d, tabs, &pre UKL_P2S_CA __UKL_ARGS);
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
