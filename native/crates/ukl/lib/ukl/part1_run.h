// ukl/part1_run.h: tier 2's Part 1 on the device (decision 0726's four functions, version 4): each span of tier 1's
// walked by the grammar's walk a record at a time (`UKL_P1_STEP`, the printer's `run_step` over `<ukl/part1.h>`'s
// kept things) from every place at once, a place a lane; the lanes' records composed, a chunk's spans in threadgroup
// memory, the chunks in a tree. Its sum resolves each chunk's place from the file's start, and each span's.
//
// A lane's record (`UKL_P1_W` words): where the walk from its place ends (a place, `UKL_P1_REFUSED` or `UKL_P1_ENDS`);
// its nodes; its frame summary (the change in frame depth, its low point, the children at the low point and the last
// of them, a node's number from the start); the last node's start; the byte it is refused at. Records compose per
// lane: lane `l` of `a` then `b` is `a`'s then `b`'s lane where `a`'s ends,
//
//     m'' = min(m, d + m'),  n'' = (m == m'' ? n : 0) + (d + m' == m'' ? n' : 0),
//     last'' = d + m' == m'' and last' is some ? last' : (m == m'' ? last : none)
//
// (the frame summary's merge), the counts added.
//
// Two phases (`UKL_P1_PH_*`), a launch each, a threadgroup a chunk (`ukl_p1_thread`):
//   WALK  each span from each place, a lane a place (its levels below its start read from B's kinds: `ukl_b_open`);
//         each span's end place a byte for each place; the chunk's lanes composed a leaf of the tree (`<ukl/lex_run.h>`'s
//         form).
//   SUM   each chunk's sum from the file's start (place 0 through the tree's prefix) and each span's place from it.
//
// Part 1's area in the pool (`<ukl/lex_pool.h>`'s `UKL_LEX_P1`, the host's): the tree (`UKL_P1_PLACES` records a node,
// twice the chunks and 64 nodes), each chunk's sum (a record: its place, then what is before it) and the file's after
// them, each span's place
// (a word), each span's end places (a byte a place, `UKL_P1_MAP_W` words a span). The tree's arrivals after B's.
// The printer defines `UKL_P1_STEP` (the walk) before this is included.

#pragma once
#include <ukl/part1.h>

#define UKL_P1_PH_WALK 0u
#define UKL_P1_PH_SUM 1u
#define UKL_P1_W 8u
#define UKL_P1_REFUSED UKL_P1_PLACES
#define UKL_P1_ENDS (UKL_P1_PLACES + 1u)
#define UKL_P1_MAP_W ((UKL_P1_PLACES + 3u) / 4u)
// WALK's SIMD groups a chunk, each one's spans, its threadgroup memory's words (a record a SIMD group and place).
#define UKL_P1_WARPS 4u
#define UKL_P1_SPANS (UKL_SIMD_WIDTH / UKL_P1_WARPS)
#define UKL_P1_SHARED (UKL_P1_WARPS * UKL_P1_PLACES * UKL_P1_W)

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
    return ukl_p1_area(b) + UKL_P1_W * UKL_P1_PLACES * b->tree + UKL_P1_W * (b->chunks + 1u);
}
UKL_INLINE UklBWords ukl_p1_map(UKL_PRIVATE const UklB* b, uint32_t s)
{
    return ukl_p1_span_place(b) + b->spans + UKL_P1_MAP_W * s;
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
    x[7] = UKL_P1_NONE;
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
        x[7] = y[7];                                                                                                   \
    }

// Span `j`'s walk from place `l` into `x` (the token pass's answers `tokens`, the file's): from its first record to the next span's, its parser depth B's less the
// level of an empty pair it starts inside (its first record the closer, the record before the opener: every bracket
// level has an empty form); a level below its start read from B (its kind's return place), the walk then going on.
UKL_INLINE void ukl_p1_lane(UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens, uint32_t j, uint32_t l, UKL_PRIVATE uint32_t* x)
{
    UklBWords m = UKL_B_M(b);
    uint32_t count = m[UKL_LEX_COUNT], a = ukl_b_first(b, j);
    uint32_t stop = j + 1u < b->spans && (j + 1u) * b->per < b->nw ? ukl_b_first(b, j + 1u) : count;
    if (j * b->per >= b->nw)
        a = count;
    int32_t dc = (int32_t)ukl_b_span(b, j)[0];
    UklP1Recs recs;
    ukl_p1_recs(&recs, b, count, a, a < stop ? ukl_p1_from(b, j * b->per, 0u) : b->n);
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
        x[7] = st.kind == UKL_STEP_ERR ? st.err : UKL_P1_NONE;
        break;
    }
    x[1] = d.nodes;
    x[2] = (uint32_t)d.fd;
    x[3] = (uint32_t)d.fm;
    x[4] = d.fn_;
    x[5] = d.flast;
    x[6] = d.last_start;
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

// Thread `lid` of chunk `c`'s threadgroup in phase `ph` (lane `sg` of its SIMD group), its records in threadgroup memory
// `sh` (`UKL_P1_SHARED` words). Every thread of a group reaches its barrier and its shuffles: what a group skips, it
// skips whole (a file refused, a chunk past the file's).
//   WALK  `UKL_P1_WARPS` SIMD groups a chunk, SIMD group `w` its spans `UKL_P1_SPANS * w` on, in turn: lane `l` walks
//         each from place `l` (all the lanes at the same record: one path where their walks agree), the span's end
//         places stored, its map composed onto the group's by shuffles; the groups' maps then the chunk's leaf.
//   SUM   one SIMD group a chunk: lane 0 the chunk's sum from the file's start, the spans' places from it, lane `s`
//         span `s`'s, through the spans' end places by shuffles.
UKL_INLINE void ukl_p1_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL uint32_t* meet, UKL_GLOBAL const uint32_t* at, uint32_t ph, uint32_t c, uint32_t lid,
                              uint32_t sg, UKL_LOCAL uint32_t* sh __UKL_PARAMS)
{
    UklB b;
    ukl_b_file(&b, blk, meet, at);
    UklBWords m = UKL_B_M(&b);
    if (c >= b.chunks || m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || m[UKL_LEX_B_BAD] != UKL_B_NONE)
        return;
    if (ph == UKL_P1_PH_WALK) {
        uint32_t w = lid / UKL_SIMD_WIDTH, acc[UKL_P1_W], x[UKL_P1_W], y[UKL_P1_W];
        ukl_p1_unit(acc, sg);
        for (uint32_t k = 0u; k < UKL_P1_SPANS; k++) {
            uint32_t j = c * UKL_SIMD_WIDTH + w * UKL_P1_SPANS + k;
            ukl_p1_unit(x, sg);
            if (sg < UKL_P1_PLACES)
                ukl_p1_lane(&b, blk + at[4], j, sg, x);
            // The span's end places, a byte a place: word `q` from lanes `4q` to `4q + 3`.
            uint32_t e0 = ukl_sg_shuffle(x[0], (4u * sg) & (UKL_SIMD_WIDTH - 1u) __UKL_ARGS);
            uint32_t e1 = ukl_sg_shuffle(x[0], (4u * sg + 1u) & (UKL_SIMD_WIDTH - 1u) __UKL_ARGS);
            uint32_t e2 = ukl_sg_shuffle(x[0], (4u * sg + 2u) & (UKL_SIMD_WIDTH - 1u) __UKL_ARGS);
            uint32_t e3 = ukl_sg_shuffle(x[0], (4u * sg + 3u) & (UKL_SIMD_WIDTH - 1u) __UKL_ARGS);
            if (sg < UKL_P1_MAP_W)
                ukl_p1_map(&b, j)[sg] = (e0 & 255u) | (e1 & 255u) << 8 | (e2 & 255u) << 16 | (e3 & 255u) << 24;
            // The group's map then the span's: lane `l`'s, then the span's lane where it ends.
            uint32_t from = acc[0] < UKL_P1_PLACES ? acc[0] : 0u;
            for (uint32_t q = 0u; q < UKL_P1_W; q++)
                y[q] = ukl_sg_shuffle(x[q], from __UKL_ARGS);
            if (sg < UKL_P1_PLACES && acc[0] < UKL_P1_PLACES)
                UKL_P1_THEN(acc, y);
        }
        if (sg < UKL_P1_PLACES)
            for (uint32_t q = 0u; q < UKL_P1_W; q++)
                sh[(w * UKL_P1_PLACES + sg) * UKL_P1_W + q] = acc[q];
        ukl_tg_barrier();
        if (w != 0u)
            return;
        // The chunk's map: SIMD group 0, lane `l` place `l` through the groups' maps in order.
        if (sg < UKL_P1_PLACES) {
            for (uint32_t q = 0u; q < UKL_P1_W; q++)
                x[q] = sh[sg * UKL_P1_W + q];
            for (uint32_t g = 1u; g < UKL_P1_WARPS && x[0] < UKL_P1_PLACES; g++) {
                for (uint32_t q = 0u; q < UKL_P1_W; q++)
                    y[q] = sh[(g * UKL_P1_PLACES + x[0]) * UKL_P1_W + q];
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
}
