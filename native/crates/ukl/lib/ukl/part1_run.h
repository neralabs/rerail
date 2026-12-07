// ukl/part1_run.h: tier 2's Part 1 on the device (decision 0726's four functions, version 4): each span (B's: a run
// of `UKL_B_RUN` records) walked from every place at once by the grammar's step as a table (`UKL_P1_TABLE`, the
// generator's, read off `run_step`: a place's entry by its record's class and the next one's), a lane a span; the
// spans' records composed, a chunk's in threadgroup memory, the chunks in a tree. Its sum resolves each chunk's place
// from the file's start, and each span's. Where the file's walk is refused, the span it is refused in is walked again
// by the walk itself (`UKL_P1_STEP`, the printer's `run_step`), for the byte.
//
// A place's record (`UKL_P1_W` words): where the walk from it ends (a place, `UKL_P1_REFUSED` or `UKL_P1_ENDS`); its
// nodes; its frame summary (the change in frame depth, its low point, the children at the low point and the last of
// them, a node's number from the start); the last node's start; a word unused. Records compose per place: place `l` of
// `a` then `b` is `a`'s then `b`'s place where `a`'s ends,
//
//     m'' = min(m, d + m'),  n'' = (m == m'' ? n : 0) + (d + m' == m'' ? n' : 0),
//     last'' = d + m' == m'' and last' is some ? last' : (m == m'' ? last : none)
//
// (the frame summary's merge), the counts added.
//
// The levels a step closes into are the text's (a level's kind is its opener's bracket's): the same for every place,
// one stack a lane, its levels below the span's start B's (`ukl_b_open`). An empty pair (an opener its closer next) is
// no level: the walk takes it as one leaf.
//
// Two phases (`UKL_P1_PH_*`), a launch each, a threadgroup a chunk (`ukl_p1_thread`, one SIMD group):
//   WALK  each lane its span from every place, its records into threadgroup memory and its end places (a byte a place);
//         then a lane a place, the chunk's spans composed in order, the chunk's leaf of the tree (`<ukl/lex_run.h>`'s
//         form).
//   SUM   each chunk's sum from the file's start (place 0 through the tree's prefix) and each span's place from it; the
//         span the file's walk is refused in walked again from its place, the byte into the file's word.
//
// Part 1's area in the pool (`<ukl/lex_pool.h>`'s `UKL_LEX_P1`, the host's, laid out by B's spans of the records'
// room): the tree (`UKL_P1_PLACES` records a node), each chunk's sum (a record: its place, then what is before it) and
// the file's after them, each span's place (a word), each span's end places (a byte a place, `UKL_P1_MAP_W` words a
// span), the byte the file is refused at. The tree's arrivals after B's.
//
// The printer defines, before this is included: `UKL_P1_STEP` (the walk), `UKL_P1_CLASS(b)` (a byte's class),
// `UKL_P1_CLASSES`, `UKL_P1_TABLE(k)` (the table's word `k`) and its encoding (`UKL_P1_T_*`).

#pragma once
#include <ukl/part1.h>

// A measurement's probe (the host's `RERAIL_P1_PROBE`): 1 no places walked, 2 no tokens read, 4 no runs composed, 5 no
// records walked, 7 no levels' kinds found, 8 neither, 9 none searched outside the group (no records walked).
#ifndef UKL_P1_PROBE
#define UKL_P1_PROBE 0
#endif
#ifndef UKL_P1_LOOKBACK
#define UKL_P1_LOOKBACK 0
#endif
#define UKL_P1_PH_WALK 0u
#define UKL_P1_PH_SUM 1u
#define UKL_P1_W 8u
#define UKL_P1_REFUSED UKL_P1_PLACES
#define UKL_P1_ENDS (UKL_P1_PLACES + 1u)
#define UKL_P1_MAP_W ((UKL_P1_PLACES + 3u) / 4u)
// A lane's levels' kinds below its run's start (a byte each, the start's first): as many as a run can close, and its
// start's.
#define UKL_P1_LV (UKL_B_RUN + 1u)
// WALK's threadgroup memory: a lane's slots' records (`ukl_p1_row`), the lanes' masks of their places, the lanes'
// levels' kinds. It bounds the groups a core holds, and a walk waits on its loads: it is kept small (the table is read
// where the program holds it, 20 MB of JSON on the M5 1.95 -> 1.38 ms against it staged here).
// A slot's row there: its end place, its depth and low point from its start (a run's: within `UKL_B_RUN` of 0) in
// one word, 8, 12 and 12 bits; its nodes, the children at its low point, the last of them, the last node's start.
#define UKL_P1_RW 5u
// The places a run is walked from: those its first record can be at (`UKL_P1_REACH`), in as many slots as a column has
// at most. A place's mask is a 32-bit word's.
#define UKL_P1_SLOTS UKL_P1_REACH_MAX
// The slots the walk steps: the lookback's one (`UKL_P1_LOOKBACK`), else every one.
#define UKL_P1_WALKED (UKL_P1_LOOKBACK ? 1u : UKL_P1_SLOTS)
#if UKL_B_RUN > 2047
#error "Part 1's rows keep a run's depth in 12 bits"
#endif
#define UKL_P1_ROWS (UKL_SIMD_WIDTH * UKL_P1_SLOTS * UKL_P1_RW)
#define UKL_P1_SHARED (UKL_P1_ROWS + UKL_SIMD_WIDTH + (UKL_SIMD_WIDTH * UKL_P1_LV + 3u) / 4u)
// A lane's mask's flag: its run empty, every place its own.
#define UKL_P1_IDENT 0x80000000u

UKL_INLINE UklBWords ukl_p1_area(UKL_PRIVATE const UklB* b)
{
    return UKL_B_M(b) + UKL_B_M(b)[UKL_LEX_P1];
}
// Node `x` of the tree: coherent while WALK merges it (another threadgroup's, in this launch), plain in SUM.
UKL_INLINE UklLexPool ukl_p1_node(UKL_PRIVATE const UklB* b, uint32_t x)
{
    return (UklLexPool)(b->blk + b->pool + UKL_B_M(b)[UKL_LEX_P1]) + UKL_P1_W * UKL_P1_PLACES * x;
}
UKL_INLINE UklBWords ukl_p1_node_p(UKL_PRIVATE const UklB* b, uint32_t x)
{
    return ukl_p1_area(b) + UKL_P1_W * UKL_P1_PLACES * x;
}
UKL_INLINE UklBWords ukl_p1_sum(UKL_PRIVATE const UklB* b, uint32_t c)
{
    return ukl_p1_area(b) + UKL_P1_W * UKL_P1_PLACES * b->tree + UKL_P1_W * c;
}
UKL_INLINE UklBWords ukl_p1_span_place(UKL_PRIVATE const UklB* b)
{
    return ukl_p1_area(b) + UKL_P1_W * UKL_P1_PLACES * b->tree + UKL_P1_W * (b->lspans / UKL_SIMD_WIDTH + 1u);
}
UKL_INLINE UklBWords ukl_p1_map(UKL_PRIVATE const UklB* b, uint32_t s)
{
    return ukl_p1_span_place(b) + b->lspans + UKL_P1_MAP_W * s;
}
// Each span's own record from its place (Part 2a's, `UKL_P1_RUNW` words): its start depth (the writer's, from the
// file's start), its low point from there, the children it starts at that low point and the last of them (the file's
// node), its frames' place among Part 2a's, its first node, the start of the node before it (`NONE`: none).
#define UKL_P1_RUNW 7u
UKL_INLINE UklBWords ukl_p1_runs(UKL_PRIVATE const UklB* b)
{
    return ukl_p1_map(b, b->lspans);
}
// The byte the file's walk is refused at (`NONE`: none, or not yet found).
UKL_INLINE UklBWords ukl_p1_err(UKL_PRIVATE const UklB* b)
{
    return ukl_p1_runs(b) + UKL_P1_RUNW * b->lspans;
}
// Part 2a's frames (`UKL_P1_FW` words each: the node, its children so far, its last child, its start): their room (the
// host's), the frames the file pushes (SUM's: past the room, the host runs it again with that), the frames.
#define UKL_P1_FW 4u
UKL_INLINE UklBWords ukl_p1_frames(UKL_PRIVATE const UklB* b)
{
    return ukl_p1_err(b) + 1u;
}

// Each span's slots' rows (WALK's, `UKL_P1_SRW` words: its places' mask, then a row a place it walked from, in the
// mask's order: `ukl_p1_row`'s), which SUM reads at the span's place: the walk from it, without walking it again. After
// the frames' room. Part 2b's runs' deferred cells (`<ukl/part2_walk.h>`'s `UKL_P2D_W` words a run) use the same words
// after SUM.
#define UKL_P1_SRW (1u + UKL_P1_SLOTS * UKL_P1_RW)
UKL_INLINE UklBWords ukl_p1_slot_rows(UKL_PRIVATE const UklB* b)
{
    UklBWords f = ukl_p1_frames(b);
    return f + 2u + UKL_P1_FW * f[0];
}

// Lane `l`'s record with nothing walked.
UKL_INLINE void ukl_p1_unit(UKL_PRIVATE uint32_t* x, uint32_t l)
{
    x[0] = l;
    x[1] = 0u;
    x[2] = 0u;
    x[3] = 0u;
    x[4] = 0u;
    x[5] = UKL_P1_NONE;
    x[6] = UKL_P1_NONE;
    x[7] = 0u;
}
// `x` then `y` (the lane `x` ends at), into `x`.
#define UKL_P1_THEN(x, y)                                                                                              \
    {                                                                                                                  \
        int32_t d_ = (int32_t)x[2], m_ = (int32_t)x[3], m2_ = (int32_t)y[3] + d_;                                     \
        int32_t mm_ = m_ < m2_ ? m_ : m2_;                                                                             \
        uint32_t n_ = (m_ == mm_ ? x[4] : 0u) + (m2_ == mm_ ? y[4] : 0u);                                             \
        uint32_t last_ = (m2_ == mm_ && y[5] != UKL_P1_NONE) ? y[5] + x[1] : (m_ == mm_ ? x[5] : UKL_P1_NONE);        \
        x[0] = y[0];                                                                                                   \
        x[1] += y[1];                                                                                                  \
        x[2] = (uint32_t)(d_ + (int32_t)y[2]);                                                                         \
        x[3] = (uint32_t)mm_;                                                                                          \
        x[4] = n_;                                                                                                     \
        x[5] = last_;                                                                                                  \
        x[6] = y[6] != UKL_P1_NONE ? y[6] : x[6];                                                                      \
        x[7] += y[7];                                                                                                  \
    }

// Span `j`'s walk from place `l` by the walk itself (`UKL_P1_STEP`) into `x` (the token pass's answers `tokens`, the
// file's): from its first record to the next span's, its parser depth B's less the level of an empty pair it starts
// inside (its first record the closer, the record before the opener: every bracket level has an empty form); a level
// below its start read from B (its kind's return place), the walk then going on. Its byte refused at into `*err`.
UKL_INLINE void ukl_p1_lane(UKL_PRIVATE const UklB* fb, UKL_GLOBAL const uint32_t* tokens, uint32_t j, uint32_t l, UKL_PRIVATE uint32_t* x, UKL_PRIVATE uint32_t* err)
{
    // The view's own descriptor (its pointers and counts): the out-of-line step takes its address (in `d`), which
    // would keep the kernel's in memory, and every read of it a load, on the hot path too.
    UklB bv = *fb;
    UKL_PRIVATE const UklB* b = &bv;
    uint32_t count = b->count, a = ukl_b_first(b, j);
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    int32_t dc = (int32_t)ukl_b_span(b, j)[0];
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, count, a, a < stop ? ukl_b_span(b, j)[5] : b->n);
    if (a > 0u && a < stop) {
        uint32_t c1 = UKL_B_BRACKET(b->src[UklP1Recs_get(&recs, a)]), c0 = UKL_B_BRACKET(b->src[UklP1Recs_get(&recs, a - 1u)]);
        if (c1 != 0u && c0 == c1 + 1u && ((c1 - 1u) & 1u) == 0u)
            dc--;
    }
    UklP1Lx lx;
    lx.starts = &recs;
    lx.count = count;
    lx.len = b->n;
    UklP1 d;
    ukl_p1_out(&d, b, tokens);
    UklP1Ret ret;
    ret.lo = 0u;
    ret.hi = 0u;
    ret.base = (uint32_t)dc;
    uint32_t low = (uint32_t)dc;
    UklStepEntry en = ukl_step_entry(a, 0u, (uint32_t)dc, l);
    ukl_p1_unit(x, l);
    for (uint32_t k = 0u; k <= stop - a + 1u; k++) {
        UklStepStop st = UKL_P1_STEP(b->src, lx, &d, en, &ret, low, stop);
        if (st.kind == UKL_STEP_READ) {
            // The level it returns into: its kind from B (the root's at depth 0).
            uint32_t depth = st.en.depth, kind = UKL_P1_ROOT;
            if (depth > 0u) {
                uint32_t at = ukl_b_open(b, j, (int32_t)ukl_b_span(b, j)[0], (int32_t)depth);
                kind = at == UKL_B_NONE ? UKL_P1_ROOT : (uint32_t)ukl_b_kinds(b)[at];
            }
            en = st.en;
            en.st = UKL_P1_CONT(kind);
            low = depth;
            ret.base = depth;
            continue;
        }
        x[0] = st.kind == UKL_STEP_AT ? st.en.st : st.kind == UKL_STEP_OK ? UKL_P1_ENDS : UKL_P1_REFUSED;
        *err = st.kind == UKL_STEP_ERR ? st.err : UKL_P1_NONE;
        break;
    }
    x[1] = d.nodes;
    x[2] = (uint32_t)d.fd;
    x[3] = (uint32_t)d.fm;
    x[4] = d.fn_;
    x[5] = d.flast;
    x[6] = d.last_start;
    x[7] = (uint32_t)(d.fd - d.fm);
}

// Chunk `i`'s lanes stored as its leaf: up while SIMD group 0 (lane `l` its place) is the second child to arrive.
UKL_INLINE void ukl_p1_up(UKL_PRIVATE const UklB* b, uint32_t i, uint32_t l __UKL_PARAMS)
{
    uint32_t lv = b->chunks, base = 0u;
    for (uint32_t level = 0u; level < 40u && lv > 1u; level++) {
        uint32_t up = base + lv, p = i >> 1;
        bool two = 2u * p + 1u < lv;
        uint32_t go = 1u;
        // Every lane's stores of the node before the arrival (lane 0's).
        ukl_sg_barrier();
        if (two && l == 0u)
            go = ukl_b_meet(b, b->tree + up + p) ? 1u : 0u;
        go = ukl_sg_shuffle(go, 0u __UKL_ARGS);
        if (go == 0u)
            return;
        if (l < UKL_P1_PLACES) {
            UklLexPool a = ukl_p1_node(b, base + 2u * p) + UKL_P1_W * l;
            uint32_t x[UKL_P1_W];
            for (uint32_t k = 0u; k < UKL_P1_W; k++)
                x[k] = a[k];
            if (two && x[0] < UKL_P1_PLACES) {
                UklLexPool y = ukl_p1_node(b, base + 2u * p + 1u) + UKL_P1_W * x[0];
                uint32_t z[UKL_P1_W];
                for (uint32_t k = 0u; k < UKL_P1_W; k++)
                    z[k] = y[k];
                UKL_P1_THEN(x, z);
            }
            UklLexPool to = ukl_p1_node(b, up + p) + UKL_P1_W * l;
            for (uint32_t k = 0u; k < UKL_P1_W; k++)
                to[k] = x[k];
        }
        base = up;
        lv = (lv + 1u) >> 1;
        i = p;
    }
}

// Chunk `c`'s sum from the file's start (place 0 through the tree's nodes before it, in file order) into `x`.
UKL_INLINE void ukl_p1_prefix(UKL_PRIVATE const UklB* b, uint32_t c, UKL_PRIVATE uint32_t* x)
{
    uint32_t at[40], n = 0u, lv = b->chunks, base = 0u, i = c;
    for (uint32_t level = 0u; level < 40u && lv > 1u; level++) {
        if ((i & 1u) != 0u)
            at[n++] = base + i - 1u;
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
    ukl_p1_unit(x, 0u);
    for (uint32_t k = n; k > 0u; k--) {
        if (x[0] >= UKL_P1_PLACES)
            return;
        UklBWords y = ukl_p1_node_p(b, at[k - 1u]) + UKL_P1_W * x[0];
        uint32_t z[UKL_P1_W];
        for (uint32_t q = 0u; q < UKL_P1_W; q++)
            z[q] = y[q];
        UKL_P1_THEN(x, z);
    }
}

// Lane `l`'s byte `p` of the 5 words `w0`..`w4` (a span's end places).
UKL_INLINE uint32_t ukl_p1_byte(uint32_t w0, uint32_t w1, uint32_t w2, uint32_t w3, uint32_t w4, uint32_t p)
{
    uint32_t v = p < 4u ? w0 : p < 8u ? w1 : p < 12u ? w2 : p < 16u ? w3 : w4;
    return (v >> ((p & 3u) * 8u)) & 255u;
}

// A slot's record's counts: a node started at `start` (a child of the frame open: at the low point, counted there).
#define UKL_P1_CHILD(p, start)                                                                                         \
    {                                                                                                                  \
        if (fd[p] == fm[p]) {                                                                                          \
            fn_[p]++;                                                                                                  \
            fl[p] = nodes[p];                                                                                          \
        }                                                                                                              \
        nodes[p]++;                                                                                                    \
        ls[p] = (start);                                                                                               \
    }

#if UKL_P1_PLACES > 31
#error "Part 1's walk keeps its places' candidates in a 32-bit mask"
#endif

// The kinds of the levels below run `j`'s start `start` (lane `sg` of its SIMD group, every lane here) into `lv`, a
// byte each, the start's level first: those it can close (its anti-opens `ao`, B's) and its start's. The level `l` a
// run before it opened is the latest one's whose low point (its start depth less its anti-opens, B's) is below `l`
// (`ukl_b_find`'s rule), its kind B's among that run's opens. Those of the group's runs: one pass back over the lanes.
// Those open at the group's first run's start (below every earlier lane's low point): one range for the group, each
// level searched by all its lanes at once (`ukl_b_find_group`). `live`: the lane has a run; `lowme`, `kb`:
// its low point, its opens' first kind's place. The root's level (0) is none of them: the walk's own.
UKL_INLINE void ukl_p1_levels(UKL_PRIVATE const UklB* b, uint32_t j, uint32_t sg, bool live, int32_t start, int32_t lowme, uint32_t kb, uint32_t ao,
                              UKL_LOCAL uint8_t* lv __UKL_PARAMS)
{
    uint32_t n = 0u, nl = live && start > 0 ? (ao + 1u < (uint32_t)start ? ao + 1u : (uint32_t)start) : 0u;
    UKL_GLOBAL const uint8_t* kinds = ukl_b_kinds(b);
    for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d++) {
        uint32_t x = sg >= d ? sg - d : sg;
        int32_t lx = (int32_t)ukl_sg_shuffle((uint32_t)lowme, x __UKL_ARGS);
        uint32_t kx = ukl_sg_shuffle(kb, x __UKL_ARGS);
        if (sg >= d)
            while (n < nl && lx < start - (int32_t)n) {
                lv[n] = kinds[kx + (uint32_t)(start - (int32_t)n - lx - 1)];
                n++;
            }
    }
    // The rest, open at the group's start: from the highest any lane wants down to the lowest, the SIMD group's (its
    // reductions, in the signed order: the sign bit flipped, as unsigned).
    int32_t hi = n < nl ? start - (int32_t)n : -1, lo = n < nl ? start - (int32_t)nl + 1 : 0x7fffffff;
    hi = (int32_t)(ukl_sg_max((uint32_t)hi ^ 0x80000000u __UKL_ARGS) ^ 0x80000000u);
    lo = (int32_t)(ukl_sg_min((uint32_t)lo ^ 0x80000000u __UKL_ARGS) ^ 0x80000000u);
    if (hi < 1 || UKL_P1_PROBE == 9)
        return;
    // A level a turn, the group's lanes searching it together (`ukl_b_find_group`).
    for (int32_t l = hi; l >= lo; l--) {
        uint32_t e = ukl_b_find_group(b, j / UKL_SIMD_WIDTH, l, sg __UKL_ARGS), kind = UKL_P1_ROOT;
        if (e != UKL_B_NONE) {
            UklBWords w = ukl_b_span(b, e);
            kind = kinds[w[1] + w[2] + (uint32_t)(l - ((int32_t)w[0] - (int32_t)w[2]) - 1)];
        }
        if (n < nl && start - (int32_t)n == l) {
            lv[n] = (uint8_t)kind;
            n++;
        }
    }
}

// Run `j`'s walk by the table (the token pass's answers `tokens`) from every place its first record can be at, at once,
// a slot each: the places a step on the record before it goes to (its column's, `UKL_P1_REACH`), the place its
// enclosing level's kind returns to when that step closes a level; the file's first record's, the root's start. Its
// slots' records into `out` (`UKL_P1_SLOTS` of them), their places' mask into `*om` (`ukl_p1_row` reads a place's),
// every place's end into `mw` (`UKL_P1_MAP_W` words). The levels are the text's: its depth B's at its start (less an
// empty pair's it starts inside), the kinds of those it opens on a stack, those below its start B's (`ukl_p1_levels`,
// in `lv`); a level a closer closes returns every place to its enclosing level's kind's place.
#if UKL_P1_LOOKBACK
// Record `a`'s place by the sibling tables (`UKL_S2_*`, decision 0726 §48), `k` the kind of its level: the two records
// before it (at `pp` and `p1`; its own at `pos`) among its level's, a level opened between them its opener's step (its
// kind's return place). A spike: in place of the places a run can start at (`UKL_P1_REACH`), the one it does.
UKL_INLINE bool ukl_p1_lb_open(uint32_t c, uint32_t n) { return c != 0u && ((c - 1u) & 1u) != 0u && n + 1u != c; }
UKL_INLINE uint32_t ukl_p1_lb_label(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t i, uint32_t at, uint32_t next)
{
    UklP1Recs r;
    ukl_p1_recs(&r, b, b->count, i, at);
    uint32_t tn = 0u, tl = 0u, te = 0u;
    uint32_t tk = ukl_p1_token(&r, tokens, room, at, &tn, &tl, &te) == 1u ? 1u : 0u;
    return (UKL_P1_CLASS(b->src[at]) * UKL_P1_CLASSES + UKL_P1_CLASS(b->src[next])) * 2u + tk;
}
UKL_INLINE uint32_t ukl_p1_lookback(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t a, uint32_t p1, uint32_t pos, uint32_t k)
{
    uint32_t c1 = UKL_B_BRACKET(b->src[p1]), c0 = UKL_B_BRACKET(b->src[pos]);
    if (ukl_p1_lb_open(c1, c0))
        return UKL_S2_START((c1 - 1u) >> 1);
    uint32_t pp = a >= 2u ? ukl_b_locate(b, a - 2u) : 0u, c2 = a >= 2u ? UKL_B_BRACKET(b->src[pp]) : 0u;
    bool closer1 = c1 != 0u && ((c1 - 1u) & 1u) == 0u;
    if (closer1 && c2 != c1 + 1u)
        return UKL_P1_CONT(k);
    uint32_t id1 = UKL_S2_ID(ukl_p1_lb_label(b, tokens, room, a - 1u, p1, pos)), id2 = UKL_S2_START_ID;
    if (a >= 2u && !ukl_p1_lb_open(c2, c1)) {
        bool closer2 = c2 != 0u && ((c2 - 1u) & 1u) == 0u;
        uint32_t c3 = a >= 3u ? UKL_B_BRACKET(b->src[ukl_b_locate(b, a - 3u)]) : 0u;
        if (closer2 && c3 != c2 + 1u) {
            uint32_t e = UKL_P1_TABLE(UKL_P1_CONT(k) * UKL_P1_CLASSES * UKL_P1_CLASSES + UKL_P1_CLASS(b->src[p1]) * UKL_P1_CLASSES + UKL_P1_CLASS(b->src[pos]));
            return (e & 63u) < UKL_P1_PLACES ? e & 63u : UKL_P1_REFUSED;
        }
        id2 = UKL_S2_ID(ukl_p1_lb_label(b, tokens, room, a - 2u, pp, p1));
    }
    return UKL_S2_LB(k, id2, id1);
}
#endif

UKL_INLINE void ukl_p1_run(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t j, UKL_LOCAL uint32_t* out,
                           UKL_LOCAL uint32_t* om, UKL_PRIVATE uint32_t* mw, UKL_LOCAL uint8_t* lv, uint32_t sg __UKL_PARAMS)
{
    UklBWords m = UKL_B_M(b);
    uint32_t count = b->count, a = ukl_b_first(b, j);
    uint32_t stop = a + UKL_B_RUN < count ? a + UKL_B_RUN : count;
    // A slot's place (`PLACES`: none), its place now and its counts.
    uint32_t pl[UKL_P1_SLOTS], cur[UKL_P1_SLOTS], nodes[UKL_P1_SLOTS], ls[UKL_P1_SLOTS], fn_[UKL_P1_SLOTS], fl[UKL_P1_SLOTS];
    int32_t fd[UKL_P1_SLOTS], fm[UKL_P1_SLOTS];
    UKL_UNROLL
    for (uint32_t p = 0u; p < UKL_P1_SLOTS; p++) {
        pl[p] = UKL_P1_PLACES;
        cur[p] = UKL_P1_REFUSED;
        nodes[p] = 0u;
        ls[p] = UKL_P1_NONE;
        fn_[p] = 0u;
        fl[p] = UKL_P1_NONE;
        fd[p] = 0;
        fm[p] = 0;
    }
    bool live = a < stop;
    uint32_t places = UKL_P1_IDENT;
    int32_t dcb = 0, depth = 0, lowme = 0x7fffffff;
    uint32_t pos = 0u, ppos = UKL_P1_NONE, kb = 0u, ao = 0u;
    bool pe = false;
    UklP1Recs recs;
    if (live) {
        UklBWords w = ukl_b_span(b, j);
        dcb = (int32_t)w[0];
        depth = dcb;
        lowme = dcb - (int32_t)w[2];
        kb = w[1] + w[2];
        // B counted the levels the run closes below its start (its anti-opens): their kinds are found before the walk.
        ao = w[2];
        ukl_p1_recs(&recs, b, count, a, w[5]);
        pos = w[5];
        ppos = a > 0u ? UklP1Recs_get(&recs, a - 1u) : UKL_P1_NONE;
        // An empty pair it starts inside: its opener no level.
        if (a > 0u) {
            uint32_t c1 = UKL_B_BRACKET(b->src[pos]), c0 = UKL_B_BRACKET(b->src[ppos]);
            pe = c1 != 0u && c0 == c1 + 1u && ((c1 - 1u) & 1u) == 0u;
            if (pe)
                depth--;
        }
    }
    // The kinds of the levels below the run's start, the group's lanes together.
#if UKL_P1_PROBE != 7 && UKL_P1_PROBE != 8
    ukl_p1_levels(b, j, sg, live, depth, lowme, kb, ao, lv __UKL_ARGS);
#endif
    if (live) {
        // The floor of the run's own levels (`st` holds those above it): its start's depth, lowered as it closes
        // levels below; those at the floor and under it the text's before the run.
        int32_t base = depth, start = depth;
        // The places it can start at, into the slots (in order: a place's slot its mask's bits below it).
        uint32_t mask = 1u;
#if UKL_P1_LOOKBACK
        if (a > 0u) {
            uint32_t pl0 = ukl_p1_lookback(b, tokens, m[UKL_LEX_ROOM], a, ppos, pos, start > 0 ? (uint32_t)lv[0] : UKL_P1_ROOT);
            mask = pl0 < UKL_P1_PLACES ? 1u << pl0 : 0u;
        }
        if (false) {
#else
        if (a > 0u) {
#endif
            uint32_t r = UKL_P1_REACH(UKL_P1_CLASS(b->src[ppos]) * UKL_P1_CLASSES + UKL_P1_CLASS(b->src[pos]));
            mask = r & 0x7fffffffu;
            if ((r >> 31) != 0u)
                mask |= 1u << UKL_P1_CONT(start > 0 ? (uint32_t)lv[0] : UKL_P1_ROOT);
        }
        places = mask;
        UKL_UNROLL
        for (uint32_t p = 0u; p < UKL_P1_SLOTS; p++)
            if (mask != 0u) {
                pl[p] = ukl_ctz32(mask);
                cur[p] = pl[p];
                mask &= mask - 1u;
            }
        UklBStack st;
        st.lo = 0u;
        st.hi = 0u;
        st.sp = 0u;
        uint32_t room = m[UKL_LEX_ROOM], lastc = UKL_P1_CLASS(b->src[m[UKL_LEX_LAST] - 1u]);
        // A record's byte: the step before it read it as its next.
        uint32_t nbyte = b->src[pos];
        for (uint32_t i = a; i < (UKL_P1_PROBE == 5 || UKL_P1_PROBE == 8 || UKL_P1_PROBE == 9 ? a : stop); i++) {
            pos = UklP1Recs_get(&recs, i);
            uint32_t byte = nbyte, tn = 0u, tl = 0u, te = 0u;
#if UKL_P1_PROBE == 2
            uint32_t tk = 1u;
#else
            uint32_t tk = ukl_p1_token(&recs, tokens, room, pos, &tn, &tl, &te);
#endif
            // The next record past the token (its bytes hold none).
            if (tk == 1u)
                recs.skip = te;
            nbyte = b->src[UklP1Recs_get(&recs, i + 1u)];
            uint32_t col = UKL_P1_CLASS(byte) * UKL_P1_CLASSES + UKL_P1_CLASS(nbyte);
            uint32_t code = UKL_B_BRACKET(byte), ncode = UKL_B_BRACKET(nbyte);
            bool opener = code != 0u && ((code - 1u) & 1u) != 0u, closer = code != 0u && !opener;
            bool eo = opener && ncode + 1u == code, ec = closer && pe;
            // A level closed here: the place its enclosing level's kind returns to.
            uint32_t popc = UKL_P1_REFUSED;
            if (closer && !ec && depth > 0) {
                int32_t d2 = depth - 1;
                uint32_t kind = UKL_P1_ROOT;
                if (d2 > base)
                    kind = ukl_b_at(&st, (uint32_t)(d2 - base - 1));
                else if (d2 > 0 && start - d2 < (int32_t)UKL_P1_LV)
                    kind = lv[start - d2];
                popc = UKL_P1_CONT(kind);
            }
            bool last = i + 1u == count, top = depth == (int32_t)UKL_B_DEPTH, bottom = depth == 0;
            // Every place, the loop unrolled (its arrays registers).
#if UKL_P1_PROBE == 1
            cur[0] ^= col + popc + tk;
#else
            UKL_UNROLL
            for (uint32_t p = 0u; p < UKL_P1_WALKED; p++) {
                uint32_t c = cur[p];
                if (c >= UKL_P1_PLACES)
                    continue;
                uint32_t e0 = UKL_P1_TABLE(c * UKL_P1_CLASSES * UKL_P1_CLASSES + col), e1 = (e0 >> 6) & 15u, nx = e0 & 63u;
                bool dead = nx == UKL_P1_PLACES || ((e1 & UKL_P1_T_CHECK_DEPTH_MAX) != 0u && top) || ((e1 & UKL_P1_T_CHECK_DEPTH_POS) != 0u && bottom) ||
                            ((e1 & UKL_P1_T_CHECK_END) != 0u && !last) || ((e1 & UKL_P1_T_CHECK_LAST) != 0u && ((e0 >> 10) & 63u) != lastc);
                for (uint32_t o = e0 >> 16; o != 0u && !dead; o >>= 4) {
                    uint32_t op = o & 15u;
                    if (op == UKL_P1_T_OP_CHILD)
                        UKL_P1_CHILD(p, pos)
                    else if (op == UKL_P1_T_OP_CHILD_PREV)
                        UKL_P1_CHILD(p, ppos)
                    else if (op == UKL_P1_T_OP_OPEN) {
                        UKL_P1_CHILD(p, pos)
                        fd[p]++;
                    } else if (op == UKL_P1_T_OP_CLOSE) {
                        fd[p]--;
                        if (fd[p] < fm[p]) {
                            fm[p] = fd[p];
                            fn_[p] = 0u;
                            fl[p] = UKL_P1_NONE;
                        }
                    } else if (tk != 1u)
                        dead = true;
                    else if (tn > 0u) {
                        UKL_P1_CHILD(p, pos)
                        nodes[p] += tn - 1u;
                        ls[p] = tl;
                    }
                }
                cur[p] = dead ? UKL_P1_REFUSED : nx == UKL_P1_T_POP ? popc : nx;
            }
#endif
            // The text's levels after the record.
            if (opener && !eo) {
                ukl_b_push(&st, (code - 1u) >> 1);
                depth++;
            } else if (closer && !ec && depth > 0) {
                if (depth > base)
                    ukl_b_pop(&st);
                else
                    base = depth - 1;
                depth--;
            }
            pe = eo;
            ppos = pos;
        }
    }
    // Its slots' records and the mask of their places (an empty run: none, every place its own).
    *om = places;
    UKL_UNROLL
    for (uint32_t p = 0u; p < UKL_P1_SLOTS; p++) {
        UKL_LOCAL uint32_t* x = out + UKL_P1_RW * p;
        x[0] = (cur[p] & 255u) | (((uint32_t)fd[p] & 4095u) << 8) | (((uint32_t)fm[p] & 4095u) << 20);
        x[1] = nodes[p];
        x[2] = fn_[p];
        x[3] = fl[p];
        x[4] = ls[p];
    }
    // Every place's end, a byte each: its slot's, refused where none (an empty run: its own).
    for (uint32_t k = 0u; k < UKL_P1_MAP_W; k++) {
        uint32_t v = 0u;
        for (uint32_t q = 0u; q < 4u && 4u * k + q < UKL_P1_PLACES; q++)
            v |= (live ? UKL_P1_REFUSED : 4u * k + q) << (8u * q);
        UKL_UNROLL
        for (uint32_t p = 0u; p < UKL_P1_SLOTS; p++)
            if (pl[p] < UKL_P1_PLACES && (pl[p] >> 2) == k)
                v = (v & ~(255u << (8u * (pl[p] & 3u)))) | ((cur[p] & 255u) << (8u * (pl[p] & 3u)));
        mw[k] = v;
    }
}

// A run's record from place `p`, its places' mask `m` and its slots' rows at `r` (in threadgroup memory, or stored:
// `UKL_P1_ROW_OF`'s two forms): its slot's, if it walked from `p`; else refused, or `p` itself, no node, where the run
// is empty.
#define UKL_P1_ROW_OF(name, SPACE)                                                                                     \
    UKL_INLINE void name(uint32_t m, SPACE const uint32_t* rows, uint32_t p, UKL_PRIVATE uint32_t* y)                  \
    {                                                                                                                  \
        if ((m & UKL_P1_IDENT) == 0u && p < UKL_P1_PLACES && ((m >> p) & 1u) != 0u) {                                  \
            SPACE const uint32_t* r = rows + UKL_P1_RW * ukl_popcount32(m & ((1u << p) - 1u));                         \
            uint32_t w = r[0];                                                                                         \
            y[0] = w & 255u;                                                                                           \
            y[1] = r[1];                                                                                               \
            y[2] = (uint32_t)((int32_t)(w << 12) >> 20);                                                               \
            y[3] = (uint32_t)((int32_t)w >> 20);                                                                       \
            y[4] = r[2];                                                                                               \
            y[5] = r[3];                                                                                               \
            y[6] = r[4];                                                                                               \
            y[7] = y[2] - y[3];                                                                                        \
            return;                                                                                                    \
        }                                                                                                              \
        y[0] = (m & UKL_P1_IDENT) != 0u ? p : UKL_P1_REFUSED;                                                          \
        y[1] = 0u;                                                                                                     \
        y[2] = 0u;                                                                                                     \
        y[3] = 0u;                                                                                                     \
        y[4] = 0u;                                                                                                     \
        y[5] = UKL_P1_NONE;                                                                                            \
        y[6] = UKL_P1_NONE;                                                                                            \
        y[7] = 0u;                                                                                                     \
    }
UKL_P1_ROW_OF(ukl_p1_row_of, UKL_LOCAL)
UKL_P1_ROW_OF(ukl_p1_row_stored, UKL_GLOBAL)
// Run `s`'s record from place `p`, from WALK's threadgroup memory `sh`.
UKL_INLINE void ukl_p1_row(UKL_LOCAL const uint32_t* sh, uint32_t s, uint32_t p, UKL_PRIVATE uint32_t* y)
{
    ukl_p1_row_of(sh[UKL_P1_ROWS + s], sh + UKL_P1_RW * UKL_P1_SLOTS * s, p, y);
}

// Tree node `x` (its chunks from `lo`) from its start: its low point (the writer's depth, from the file's start), the
// children it starts there and the last of them (the file's node).
UKL_INLINE void ukl_p1_part(UKL_PRIVATE const UklB* b, uint32_t x, uint32_t lo, UKL_PRIVATE int32_t* low, UKL_PRIVATE uint32_t* n,
                            UKL_PRIVATE uint32_t* last)
{
    UklBWords s = ukl_p1_sum(b, lo);
    if (s[0] >= UKL_P1_PLACES) {
        *low = 0x7fffffff;
        *n = 0u;
        *last = UKL_P1_NONE;
        return;
    }
    UklBWords w = ukl_p1_node_p(b, x) + UKL_P1_W * s[0];
    *low = (int32_t)s[2] + (int32_t)w[3];
    *n = w[4];
    *last = w[5] == UKL_P1_NONE ? UKL_P1_NONE : s[1] + w[5];
}
// Runs `from - 1` down to `to` (Part 2a's records), nearest first: the first whose low point reaches level `l` (its
// index; `NONE`: none), the children those after it start at depth `l + 1` added to `*kids`, the nearest last child.
UKL_INLINE uint32_t ukl_p1_back(UKL_GLOBAL const uint32_t* runs, uint32_t from, uint32_t to, int32_t l, UKL_PRIVATE uint32_t* kids, UKL_PRIVATE uint32_t* last)
{
    for (uint32_t s = from; s > to; s--) {
        UKL_GLOBAL const uint32_t* w = runs + UKL_P1_RUNW * (s - 1u);
        int32_t low = (int32_t)w[0] + (int32_t)w[1];
        if (low <= l)
            return s - 1u;
        if (low == l + 1) {
            *kids += w[2];
            if (*last == UKL_P1_NONE)
                *last = w[3];
        }
    }
    return UKL_P1_NONE;
}
// The span that pushed the frame of level `l` (the writer's: 0 the root's) open at span `r`'s start (`NONE`: none): the
// latest span before `r` whose low point reaches `l` (Part 2a's); the children the spans between start at depth `l + 1`
// added to `*kids`, the nearest last child into `*last` where it has none. That span found by the spans before `r` in
// its chunk, then Part 1's tree: up through each left sibling (its record at its start's place, the sum's) till one
// reaches `l`, then down to its last chunk that does.
UKL_INLINE uint32_t ukl_p1_opener_at(UKL_PRIVATE const UklB* b, uint32_t r, uint32_t l, UKL_PRIVATE uint32_t* kids_, UKL_PRIVATE uint32_t* last_)
{
    UKL_GLOBAL const uint32_t* runs = ukl_p1_runs(b);
    uint32_t kids = *kids_, last = *last_, c = r / UKL_SIMD_WIDTH;
    int32_t li = (int32_t)l;
    uint32_t e = ukl_p1_back(runs, r, c * UKL_SIMD_WIDTH, li, &kids, &last);
    if (e == UKL_P1_NONE) {
        uint32_t lv = b->chunks, base = 0u, i = c, level = 0u, found = UKL_P1_NONE, bases[40], lvs[40];
        for (; level < 40u && lv > 1u; level++) {
            bases[level] = base;
            lvs[level] = lv;
            if ((i & 1u) != 0u) {
                int32_t low;
                uint32_t n, nl;
                ukl_p1_part(b, base + i - 1u, (i - 1u) << level, &low, &n, &nl);
                if (low <= li) {
                    found = i - 1u;
                    break;
                }
                if (low == li + 1) {
                    kids += n;
                    if (last == UKL_P1_NONE)
                        last = nl;
                }
            }
            base += lv;
            lv = (lv + 1u) >> 1;
            i >>= 1;
        }
        if (found != UKL_P1_NONE) {
            uint32_t t = found;
            for (uint32_t k = level; k > 0u; k--) {
                uint32_t rc = 2u * t + 1u;
                if (rc < lvs[k - 1u]) {
                    int32_t low;
                    uint32_t n, nl;
                    ukl_p1_part(b, bases[k - 1u] + rc, rc << (k - 1u), &low, &n, &nl);
                    if (low <= li) {
                        t = rc;
                        continue;
                    }
                    if (low == li + 1) {
                        kids += n;
                        if (last == UKL_P1_NONE)
                            last = nl;
                    }
                }
                t = 2u * t;
            }
            e = ukl_p1_back(runs, t * UKL_SIMD_WIDTH + UKL_SIMD_WIDTH, t * UKL_SIMD_WIDTH, li, &kids, &last);
        }
    }
    *kids_ = kids;
    *last_ = last;
    return e;
}
// The frame of level `l` open at span `r`'s start, into `f` (its node, its children so far, its last child, its start;
// all `NONE`: none): pushed by its opener (`ukl_p1_opener_at`), at `l` less its low point among its pushes, the
// children the spans between start at depth `l + 1` added.
UKL_INLINE void ukl_p1_frame_at(UKL_PRIVATE const UklB* b, uint32_t r, uint32_t l, UKL_PRIVATE uint32_t* f)
{
    UKL_GLOBAL const uint32_t* runs = ukl_p1_runs(b);
    uint32_t kids = 0u, last = UKL_P1_NONE;
    int32_t li = (int32_t)l;
    uint32_t e = ukl_p1_opener_at(b, r, l, &kids, &last);
    if (e == UKL_P1_NONE) {
        f[0] = f[1] = f[2] = f[3] = UKL_P1_NONE;
        return;
    }
    UKL_GLOBAL const uint32_t* w = runs + UKL_P1_RUNW * e;
    UklBWords fr = ukl_p1_frames(b) + 2u + UKL_P1_FW * (w[4] + (uint32_t)(li - ((int32_t)w[0] + (int32_t)w[1])));
    f[0] = fr[0];
    f[1] = fr[1] + kids;
    f[2] = last != UKL_P1_NONE ? last : fr[2];
    f[3] = fr[3];
}

// Thread `lid` of chunk `c`'s threadgroup (one SIMD group) in phase `ph` (lane `sg`), its records in threadgroup memory
// `sh` (`UKL_P1_SHARED` words). Every lane reaches the group's barriers and shuffles: what a group skips, it skips
// whole (a file refused, a chunk past the file's).
//   WALK  lane `s` the chunk's span `s` from every place (`ukl_p1_run`), its records into `sh`, its end places stored;
//         then lane `l` place `l` through the spans' records in order, the chunk's leaf.
//   SUM   lane 0 the chunk's sum from the file's start (and the file's, after the last chunk), lane `s` span `s`'s place
//         from it through the spans' end places by shuffles; the span the walk is refused in walked again.
UKL_INLINE void ukl_p1_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL uint32_t* meet, UKL_GLOBAL const uint32_t* at, uint32_t ph, uint32_t c, uint32_t lid,
                              uint32_t sg, UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, meet, at);
    UklBWords m = UKL_B_M(&b);
    if (c >= b.chunks || m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || b.long_short != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE)
        return;
    UKL_GLOBAL const uint32_t* tokens = blk + at[4];
    if (ph == UKL_P1_PH_WALK) {
        uint32_t j = c * UKL_SIMD_WIDTH + sg, mw[UKL_P1_MAP_W], x[UKL_P1_W], y[UKL_P1_W];
        // No refusal found yet (SUM's).
        if (c == 0u && sg == 0u)
            ukl_p1_err(&b)[0] = UKL_P1_NONE;
        UKL_LOCAL uint8_t* lv = (UKL_LOCAL uint8_t*)(sh + UKL_P1_ROWS + UKL_SIMD_WIDTH) + UKL_P1_LV * sg;
        ukl_p1_run(&b, tokens, j, sh + UKL_P1_RW * UKL_P1_SLOTS * sg, sh + UKL_P1_ROWS + sg, mw, lv, sg __UKL_ARGS);
        UklBWords mp = ukl_p1_map(&b, j);
        for (uint32_t k = 0u; k < UKL_P1_MAP_W; k++)
            mp[k] = mw[k];
        // Its slots' rows stored, those it walked alone, for SUM at its place.
        {
            uint32_t om = sh[UKL_P1_ROWS + sg], used = (om & UKL_P1_IDENT) != 0u ? 0u : ukl_popcount32(om);
            UklBWords sr = ukl_p1_slot_rows(&b) + UKL_P1_SRW * j;
            UKL_LOCAL const uint32_t* rows = sh + UKL_P1_RW * UKL_P1_SLOTS * sg;
            sr[0] = om;
            for (uint32_t k = 0u; k < UKL_P1_RW * used && k < UKL_P1_RW * UKL_P1_SLOTS; k++)
                sr[1u + k] = rows[k];
        }
        ukl_tg_barrier();
        // The chunk's map: lane `l` place `l` through the spans' records in order.
        if (sg < UKL_P1_PLACES) {
            ukl_p1_row(sh, 0u, sg, x);
            for (uint32_t s = 1u; s < (UKL_P1_PROBE == 4 ? 1u : UKL_SIMD_WIDTH) && x[0] < UKL_P1_PLACES; s++) {
                ukl_p1_row(sh, s, x[0], y);
                UKL_P1_THEN(x, y);
            }
            UklLexPool leaf = ukl_p1_node(&b, c) + UKL_P1_W * sg;
            for (uint32_t q = 0u; q < UKL_P1_W; q++)
                leaf[q] = x[q];
        }
        ukl_p1_up(&b, c, sg __UKL_ARGS);
        return;
    }
    // SUM: lane 0 the chunk's sum (and the file's, after the last chunk's); every lane its span's end places.
    uint32_t x[UKL_P1_W];
    if (sg == 0u) {
        ukl_p1_prefix(&b, c, x);
        UklBWords to = ukl_p1_sum(&b, c);
        for (uint32_t k = 0u; k < UKL_P1_W; k++)
            to[k] = x[k];
        if (c + 1u == b.chunks) {
            uint32_t y[UKL_P1_W];
            for (uint32_t k = 0u; k < UKL_P1_W; k++)
                y[k] = x[k];
            if (y[0] < UKL_P1_PLACES) {
                UklBWords z = ukl_p1_node_p(&b, c) + UKL_P1_W * y[0];
                uint32_t v[UKL_P1_W];
                for (uint32_t k = 0u; k < UKL_P1_W; k++)
                    v[k] = z[k];
                UKL_P1_THEN(y, v);
            }
            UklBWords all = ukl_p1_sum(&b, b.chunks);
            for (uint32_t k = 0u; k < UKL_P1_W; k++)
                all[k] = y[k];
        }
    }
    uint32_t span = c * UKL_SIMD_WIDTH + sg, mw[5] = {0u, 0u, 0u, 0u, 0u};
    UklBWords mp = ukl_p1_map(&b, span);
    for (uint32_t k = 0u; k < UKL_P1_MAP_W && k < 5u; k++)
        mw[k] = mp[k];
    uint32_t place = ukl_sg_shuffle(sg == 0u ? x[0] : 0u, 0u __UKL_ARGS), mine = place;
    for (uint32_t s = 0u; s < UKL_SIMD_WIDTH; s++) {
        uint32_t next = place < UKL_P1_PLACES ? ukl_p1_byte(mw[0], mw[1], mw[2], mw[3], mw[4], place) : place;
        if (sg == s)
            mine = place;
        place = ukl_sg_shuffle(next, s __UKL_ARGS);
    }
    ukl_p1_span_place(&b)[span] = mine;
    // The span the file's walk is refused in: walked again from its place, by the walk itself, for the byte.
    if (mine < UKL_P1_PLACES && ukl_p1_byte(mw[0], mw[1], mw[2], mw[3], mw[4], mine) == UKL_P1_REFUSED) {
        uint32_t z[UKL_P1_W], err = UKL_P1_NONE;
        ukl_p1_lane(&b, tokens, span, mine, z, &err);
        ukl_p1_err(&b)[0] = err;
    }
    // Part 2a: the span's record from its place, WALK's (its slots' rows, stored); the frames it leaves open counted
    // in order after the chunk's (its sum's) and the earlier spans' (a scan), pushed by Part 2b's walk; their nodes the
    // file's (the same way).
    uint32_t one[UKL_P1_W];
    {
        UklBWords sr = ukl_p1_slot_rows(&b) + UKL_P1_SRW * span;
        ukl_p1_row_stored(sr[0], sr + 1u, mine, one);
        if (ukl_b_first(&b, span) >= b.count)
            one[0] = mine;
    }
    uint32_t nodes = ukl_sg_shuffle(sg == 0u ? x[1] : 0u, 0u __UKL_ARGS) + ukl_sg_exclusive_sum(one[1], sg __UKL_ARGS);
    uint32_t fat = ukl_sg_shuffle(sg == 0u ? x[7] : 0u, 0u __UKL_ARGS) + ukl_sg_exclusive_sum(one[7], sg __UKL_ARGS);
    UklBWords fw = ukl_p1_frames(&b);
    UklBWords rw = ukl_p1_runs(&b) + UKL_P1_RUNW * span;
    rw[0] = ukl_sg_shuffle(sg == 0u ? x[2] : 0u, 0u __UKL_ARGS) + ukl_sg_exclusive_sum(one[2], sg __UKL_ARGS);
    rw[1] = one[3];
    rw[2] = one[4];
    rw[3] = one[5] == UKL_P1_NONE ? UKL_P1_NONE : nodes + one[5];
    rw[4] = fat;
    rw[5] = nodes;
    // The last start before it: the latest span's before it that starts a node, else the chunk's (its sum's).
    uint32_t ls = one[6];
    for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d <<= 1) {
        uint32_t o = ukl_sg_shuffle(ls, sg >= d ? sg - d : sg __UKL_ARGS);
        if (sg >= d && ls == UKL_P1_NONE)
            ls = o;
    }
    uint32_t before = ukl_sg_shuffle(ls, sg > 0u ? sg - 1u : 0u __UKL_ARGS), cls = ukl_sg_shuffle(sg == 0u ? x[6] : 0u, 0u __UKL_ARGS);
    rw[6] = sg > 0u && before != UKL_P1_NONE ? before : cls;
    if (c + 1u == b.chunks && sg == UKL_SIMD_WIDTH - 1u)
        fw[1] = fat + one[7];
}
