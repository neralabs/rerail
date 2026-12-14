// ukl/brackets.h: tier 2's B, the brackets (decision 0726's four functions, version 4), over tier 1's lexemes on the
// device: a thread a span, a span `UKL_B_RUN` records (tier 2 walks records: a span of bytes holds from none to dozens,
// and a SIMD group waits for its fullest), a SIMD group a chunk's spans. A span finds its first record by tier 1's
// ranks (`ukl_b_locate`: its lane blocks' first records' ranks, a binary search) and reads its records from tier 1's
// masks.
//
// Within a span a closer cancels the open before it; a closer with no open before it in the span is an anti-open. What
// is left is the span's bracket word: its anti-opens, then its opens. The word's counts (a, o) compose by cancelling
// one's opens against the next one's anti-opens:
//
//     (a, o) . (a', o') = (a + a' - c, o + o' - c)    where c = min(o, a')
//
// and a span's start depth is its prefix's o (its a: closers below the file's root). A chunk's spans merge in its SIMD
// group by shuffles; the chunks in a tree (`<ukl/lex_run.h>`'s form: a leaf stores its sum and arrives at its parent,
// the second child to arrive merging the two). Two phases (`UKL_B_PH_*`), a launch each:
//
//   COUNT  each span's records walked once, its opens' kinds on a stack: its word, the highest it goes above its start
//          (its peak), and its word's kinds pushed at its records' places (tier 1's ranks: from the span's first
//          record's, its anti-opens' kinds, then its opens'). A closer meeting an open of another kind in the span
//          refuses the file there. The chunk's word a leaf of the tree.
//   CHECK  each span's start depth from its prefix (its chunk's from the tree, its group's spans' before it by a
//          scan), and its anti-opens against the opens they meet, read from the kinds pushed, its records not walked
//          again: the level an anti-open closes was opened by the latest span before whose low point is below it
//          (`ukl_b_find`: back over its chunk's spans, then a walk on the tree), at its place among that span's opens.
//          Another kind, a closer below the root, an open past the levels' bound (its start depth and peak) refuse the
//          file; the span is walked again then, to find the byte. The last span's sum says whether a level is open at
//          the end.
//
// The file's refusal is the first byte a bracket refuses it at (a min): every walk before it is the serial one's.
//
// The grammar's (the printer's, defined before this is included): `UKL_B_BRACKET(b)`, a record's bracket by its first
// byte (0 none, else 1 + 2 * its level's kind, plus 1 where it opens); `UKL_B_KIND_BITS`, a kind's bits (a power of
// two, at most 8); `UKL_B_DEPTH`, the levels open at most.
//
// B's area in the pool (`<ukl/lex_pool.h>`'s `UKL_LEX_B`, the host's): the chunks' tree (a node a message of `UKL_B_W`
// values, `UKL_B_NW` words, under the run's epoch: COUNT's second child to arrive reads the first's while both run; twice
// the chunks and 64 nodes: the leaves, then each level's), each span's words (`UKL_B_SW`), the kinds pushed (a byte a
// record, `UKL_LEX_B_ROOM` bytes). The tree's arrivals after tier 1's two trees'.

#pragma once
#include <ukl/backend.h>
// The tree's nodes are messages (`<ukl/msg.h>`).
#include <ukl/msg.h>
#include <ukl/lex_pool.h>
#include <ukl/token.h>

#define UKL_B_PH_COUNT 0u
#define UKL_B_PH_CHECK 1u
// The walk again, to find a refusal's byte (CHECK's).
#define UKL_B_PH_FIND 2u

// A node's values: its word's anti-opens and opens; its words, a message of them.
#define UKL_B_W 2u
#define UKL_B_NW UKL_MSG_WORDS(UKL_B_W)
// A span's words: its start depth (CHECK's), its first record's place, its anti-opens and opens, its peak, its first
// record's byte (COUNT's).
#define UKL_B_SW 6u
// A span's records (the host's), and so its stack's depth at most. The stack's top 128 bits are registers; below them,
// opens spill to private memory (`UKL_B_STACK` words: a nest deeper than 128 bits' kinds in one span).
#ifndef UKL_B_RUN
#define UKL_B_RUN 32u
#endif
#define UKL_B_SPAN_MAX UKL_B_RUN
// Lane blocks with no record a walk reads in turn before it finds the next record's by the ranks.
#define UKL_B_SKIP 8u
#define UKL_B_REG (128u / UKL_B_KIND_BITS)
#define UKL_B_STACK (UKL_B_SPAN_MAX * UKL_B_KIND_BITS > 128u ? (UKL_B_SPAN_MAX * UKL_B_KIND_BITS - 128u + 31u) / 32u : 1u)
#define UKL_B_NONE 4294967295u
// A span with no opens: its peak.
#define UKL_B_NO_PEAK (-2147483647 - 1)

typedef struct UklB {
    // The batch's block, and the file's pool in it (words), its source and its lane blocks' masks.
    UKL_GLOBAL uint32_t* blk;
    uint32_t pool;
    UKL_GLOBAL const uint8_t* src;
    UKL_GLOBAL const uint16_t* mk;
    // The tree's arrivals.
    UKL_GLOBAL uint32_t* meet;
    // The file's chunks and spans (its records'), B's area (words from the pool's), its tree's nodes and its spans' as
    // the area is laid out (by the records' room: the host's); the records; the source's length, its first byte past a
    // byte order mark, a lane block's bytes and 16-bit words, tier 1's span's lane blocks, the file's lane blocks.
    uint32_t chunks, spans, b, tree, lspans, count, n, off, lb, slots, per, nw;
    // 1 where the run came up short of a long room, its long tokens' or its long records' (`ukl_lex_long_short`): some
    // tokens were not written, and the host runs the file again; no phase after the token pass reads a token then.
    uint32_t long_short;
} UklB;

// The pool's words as B reads them: plainly (what earlier launches wrote: the header, tier 1's words, COUNT's spans for
// CHECK), but for the tree's nodes, which are messages (`ukl_b_get`).
typedef UKL_GLOBAL uint32_t* UklBWords;
#define UKL_B_M(r) ((UklBWords)((r)->blk + (r)->pool))

// File `at`'s B (its row of the table: its source in bytes, its pool, records, types, tokens in words; its arrivals in
// `meet`, in words).
UKL_INLINE void ukl_b_file(UKL_PRIVATE UklB* r, UKL_GLOBAL uint32_t* blk, UKL_GLOBAL uint32_t* meet, UKL_GLOBAL const uint32_t* at)
{
    r->blk = blk;
    r->pool = at[1];
    UklBWords m = UKL_B_M(r);
    r->src = (UKL_GLOBAL const uint8_t*)blk + at[0];
    r->mk = (UKL_GLOBAL const uint16_t*)(blk + at[2]);
    // Spans of `UKL_B_RUN` records, a SIMD group's a chunk (one at least): the file's, and the room's (the area's).
    r->count = m[UKL_LEX_COUNT];
    uint32_t sc = (r->count + UKL_B_RUN - 1u) / UKL_B_RUN, sr = (m[UKL_LEX_ROOM] + UKL_B_RUN - 1u) / UKL_B_RUN;
    r->chunks = sc > 0u ? (sc + UKL_SIMD_WIDTH - 1u) / UKL_SIMD_WIDTH : 1u;
    r->spans = r->chunks * UKL_SIMD_WIDTH;
    uint32_t lchunks = sr > 0u ? (sr + UKL_SIMD_WIDTH - 1u) / UKL_SIMD_WIDTH : 1u;
    r->lspans = lchunks * UKL_SIMD_WIDTH;
    r->tree = 2u * lchunks + 64u;
    // The arrivals: after tier 1's two trees', B's tree's, then Part 1's.
    r->meet = meet + at[5] + 2u * (2u * m[UKL_LEX_CHUNKS] + 64u);
    r->b = m[UKL_LEX_B];
    r->n = m[UKL_LEX_LEN];
    r->off = (r->src[0] == 0xefu && r->src[1] == 0xbbu && r->src[2] == 0xbfu) ? 3u : 0u;
    r->lb = m[7] & 255u;
    r->slots = (m[7] >> 8) & 255u;
    r->per = m[UKL_LEX_BLOCKS] * 64u / r->lb;
    r->nw = r->n > r->off ? (r->n - r->off + r->lb - 1u) / r->lb : 0u;
    r->long_short = ukl_lex_long_short(m, blk + at[4]) ? 1u : 0u;
}

// Node `x` of the tree (a message), span `s`'s words, and the kinds pushed.
UKL_INLINE UklMsg ukl_b_node(UKL_PRIVATE const UklB* r, uint32_t x)
{
    return ukl_msg((UKL_COHERENT uint32_t*)(r->blk + r->pool + r->b + UKL_B_NW * x));
}
UKL_INLINE UklBWords ukl_b_span(UKL_PRIVATE const UklB* r, uint32_t s)
{
    return UKL_B_M(r) + r->b + UKL_B_NW * r->tree + UKL_B_SW * s;
}
UKL_INLINE UKL_GLOBAL uint8_t* ukl_b_kinds(UKL_PRIVATE const UklB* r)
{
    return (UKL_GLOBAL uint8_t*)(r->blk + r->pool + r->b + UKL_B_NW * r->tree + UKL_B_SW * r->lspans);
}

// The run's tag: its epoch's.
UKL_INLINE uint32_t ukl_b_tag(UKL_PRIVATE const UklB* r) { return ukl_msg_tag(UKL_B_M(r)[UKL_LEX_EPOCH]); }
// Node `x`'s value `k` set; read, once its writer's arrival is seen or a launch after (a bounded wait: on WebGPU its
// words may arrive after the arrival they come before).
#define UKL_B_SPIN (1u << 20)
UKL_INLINE void ukl_b_set(UKL_PRIVATE const UklB* r, uint32_t x, uint32_t k, uint32_t v)
{
    ukl_msg_set(ukl_b_node(r, x), k, v, ukl_b_tag(r));
}
UKL_INLINE uint32_t ukl_b_get(UKL_PRIVATE const UklB* r, uint32_t x, uint32_t k)
{
    UklMsg n = ukl_b_node(r, x);
    uint32_t tag = ukl_b_tag(r), v = 0u;
    for (uint32_t i = 0u; i < UKL_B_SPIN && !ukl_msg_get(n, k, tag, &v); i++) {
    }
    return v;
}

// Span `s`'s first record's place among the file's records (the file's count past its last).
UKL_INLINE uint32_t ukl_b_first(UKL_PRIVATE const UklB* r, uint32_t s)
{
    return s < (r->count + UKL_B_RUN - 1u) / UKL_B_RUN ? s * UKL_B_RUN : r->count;
}

// Lane block `q`'s first record's place among the file's records (tier 1's: its chunk's first record, BASES's, and its
// rank in the chunk).
UKL_INLINE uint32_t ukl_b_rank(UKL_PRIVATE const UklB* r, uint32_t q)
{
    UklBWords m = UKL_B_M(r);
    uint32_t nt = (m[7] >> 16) & 255u;
    return m[m[UKL_LEX_OS] + (q / (UKL_SIMD_WIDTH * r->per)) * UKL_SIMD_WIDTH * m[6] + 2u] + r->mk[r->slots * q + nt + 2u];
}

// The lane block holding record `a` (a record of the file's): the last whose first record's place is at most `a` (a
// binary search over the ranks, which only grow).
UKL_INLINE uint32_t ukl_b_block(UKL_PRIVATE const UklB* r, uint32_t a)
{
    uint32_t lo = 0u, hi = r->nw;
    while (hi - lo > 1u) {
        uint32_t mid = (lo + hi) >> 1;
        if (ukl_b_rank(r, mid) <= a)
            lo = mid;
        else
            hi = mid;
    }
    return lo;
}

// Record `a`'s first byte: its lane block, then its record bits.
UKL_INLINE uint32_t ukl_b_locate(UKL_PRIVATE const UklB* r, uint32_t a)
{
    uint32_t lo = ukl_b_block(r, a);
    uint32_t mk = r->mk[r->slots * lo];
    for (uint32_t k = a - ukl_b_rank(r, lo); k > 0u; k--)
        mk &= mk - 1u;
    return r->off + r->lb * lo + ukl_ctz32(mk);
}

// The file refused at byte `at` by a bracket (the first such byte, by a min).
UKL_INLINE void ukl_b_refuse(UKL_PRIVATE const UklB* r, uint32_t at)
{
    ukl_atomic_min(&r->blk[r->pool + UKL_LEX_B_BAD], at);
}

// Node `x` arrived at: whether its other child arrived first (`<ukl/lex_run.h>`'s `ukl_lex_meet`): this child's node
// released before, the other's acquired after.
UKL_INLINE bool ukl_b_meet(UKL_PRIVATE const UklB* r, uint32_t x)
{
    uint32_t epoch = UKL_B_M(r)[UKL_LEX_EPOCH];
    UklMsg n = ukl_b_node(r, x);
    ukl_msg_release(n);
    bool last = ukl_atomic_exchange(&r->meet[x], epoch) == epoch;
    if (last)
        ukl_msg_acquire(n);
    return last;
}

// `s` then `(a0, a1)`, into `s`; `(a0, a1)` then `s`, into `s`.
UKL_INLINE void ukl_b_then(UKL_PRIVATE uint32_t* s, uint32_t a0, uint32_t a1)
{
    uint32_t c = s[1] < a0 ? s[1] : a0;
    s[0] = s[0] + a0 - c;
    s[1] = s[1] + a1 - c;
}
UKL_INLINE void ukl_b_after(UKL_PRIVATE uint32_t* s, uint32_t a0, uint32_t a1)
{
    uint32_t t[2] = {a0, a1};
    ukl_b_then(t, s[0], s[1]);
    s[0] = t[0];
    s[1] = t[1];
}

// The SIMD group's words `s` scanned in lane order: each lane's merge of the lanes up to it, its own among them.
UKL_INLINE void ukl_b_scan(UKL_PRIVATE uint32_t* s, uint32_t sg __UKL_PARAMS)
{
    for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d <<= 1) {
        uint32_t u0 = ukl_sg_shuffle_up(s[0], d __UKL_ARGS), u1 = ukl_sg_shuffle_up(s[1], d __UKL_ARGS);
        if (sg >= d)
            ukl_b_after(s, u0, u1);
    }
}

// Chunk `i`'s word stored as its leaf: up while this thread is the second child to arrive.
UKL_INLINE void ukl_b_up(UKL_PRIVATE const UklB* r, uint32_t i)
{
    uint32_t lv = r->chunks, base = 0u;
    for (uint32_t level = 0u; level < 40u && lv > 1u; level++) {
        uint32_t up = base + lv, p = i >> 1;
        bool two = 2u * p + 1u < lv;
        if (two && !ukl_b_meet(r, up + p))
            return;
        uint32_t a = base + 2u * p;
        uint32_t s[2] = {ukl_b_get(r, a, 0u), ukl_b_get(r, a, 1u)};
        if (two)
            ukl_b_then(s, ukl_b_get(r, a + 1u, 0u), ukl_b_get(r, a + 1u, 1u));
        ukl_b_set(r, up + p, 0u, s[0]);
        ukl_b_set(r, up + p, 1u, s[1]);
        base = up;
        lv = (lv + 1u) >> 1;
        i = p;
    }
}

// Chunk `i`'s prefix (the words of the chunks before it, merged in file order) into `s`: up from its leaf, each left
// sibling's merged before what is gathered.
UKL_INLINE void ukl_b_path(UKL_PRIVATE const UklB* r, uint32_t i, UKL_PRIVATE uint32_t* s)
{
    s[0] = 0u;
    s[1] = 0u;
    uint32_t lv = r->chunks, base = 0u;
    for (uint32_t level = 0u; level < 40u && lv > 1u; level++) {
        if ((i & 1u) != 0u) {
            uint32_t a = base + i - 1u;
            ukl_b_after(s, ukl_b_get(r, a, 0u), ukl_b_get(r, a, 1u));
        }
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
}

// A word's (anti-opens `a`, opens `o`) low point, its span ending at depth `end`: its start depth less its anti-opens.
UKL_INLINE int32_t ukl_b_low(uint32_t a, uint32_t o, int32_t end)
{
    return end - ((int32_t)o - (int32_t)a) - (int32_t)a;
}

// The span that opened level `l` (1-based: the depth its open leaves) at span `c`'s start (its start depth `dc`), or
// none; its low point into `low`. The span that opened it is the latest before `c` whose low point is below `l`:
// back over `c`'s chunk's spans before it; then up the tree from its chunk while each left sibling stays at `l` or
// above (the depth at its end known from `dc` and what is skipped), down to the rightmost chunk below it, and back
// over that chunk's spans.
UKL_INLINE uint32_t ukl_b_find(UKL_PRIVATE const UklB* r, uint32_t c, int32_t dc, int32_t l, UKL_PRIVATE int32_t* low)
{
    int32_t end = dc;
    uint32_t first = c - c % UKL_SIMD_WIDTH;
    for (uint32_t x = c; x > first; x--) {
        UklBWords w = ukl_b_span(r, x - 1u);
        *low = ukl_b_low(w[2], w[3], end);
        if (*low < l)
            return x - 1u;
        end -= (int32_t)w[3] - (int32_t)w[2];
    }
    uint32_t lv = r->chunks, base = 0u, i = c / UKL_SIMD_WIDTH, h = 0u;
    for (;; h++) {
        if ((i & 1u) != 0u) {
            uint32_t x0 = ukl_b_get(r, base + i - 1u, 0u), x1 = ukl_b_get(r, base + i - 1u, 1u);
            if (ukl_b_low(x0, x1, end) < l) {
                i -= 1u;
                break;
            }
            end -= (int32_t)x1 - (int32_t)x0;
        }
        if (lv <= 1u || h >= 40u)
            return UKL_B_NONE;
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
    // Down: node `i` of level `h` (its level's first node `base`), its span ending at depth `end`; its right child
    // first. Level `k`'s nodes are the chunks over 2^k, rounded up.
    for (; h > 0u; h--) {
        uint32_t size = (r->chunks + (1u << (h - 1u)) - 1u) >> (h - 1u);
        base -= size;
        uint32_t right = 2u * i + 1u;
        i = 2u * i;
        if (right < size) {
            uint32_t x0 = ukl_b_get(r, base + right, 0u), x1 = ukl_b_get(r, base + right, 1u);
            if (ukl_b_low(x0, x1, end) < l) {
                i = right;
                continue;
            }
            end -= (int32_t)x1 - (int32_t)x0;
        }
    }
    for (uint32_t x = (i + 1u) * UKL_SIMD_WIDTH; x > i * UKL_SIMD_WIDTH; x--) {
        UklBWords w = ukl_b_span(r, x - 1u);
        *low = ukl_b_low(w[2], w[3], end);
        if (*low < l)
            return x - 1u;
        end -= (int32_t)w[3] - (int32_t)w[2];
    }
    return UKL_B_NONE;
}

// `ukl_b_find` by a SIMD group, every lane at once with the same chunk `c` and level `l`: the span that opened level `l`
// at chunk `c`'s start (the latest before it whose low point is below `l`), or none. A low point is absolute (its
// first span's start depth less its anti-opens), so no step waits on the one before it for its depth: the way up a
// height a lane, the nearest left sibling below `l` by a ballot; down a node at a time while more than a group's
// chunks are under it; then its chunks, then the chunk's spans, a lane each, by ballots.
UKL_INLINE int32_t ukl_b_span_low(UKL_PRIVATE const UklB* r, uint32_t s)
{
    UklBWords w = ukl_b_span(r, s);
    return (int32_t)w[0] - (int32_t)w[2];
}
UKL_INLINE int32_t ukl_b_node_low(UKL_PRIVATE const UklB* r, uint32_t base, uint32_t k, uint32_t h)
{
    return (int32_t)ukl_b_span(r, (k << h) * UKL_SIMD_WIDTH)[0] - (int32_t)ukl_b_get(r, base + k, 0u);
}
UKL_INLINE uint32_t ukl_b_find_group(UKL_PRIVATE const UklB* r, uint32_t c, int32_t l, uint32_t lane __UKL_PARAMS)
{
    // Up: lane `h` the left sibling at height `h` of `c`'s way, if it has one.
    uint32_t lv = r->chunks, base = 0u;
    for (uint32_t t = 0u; t < lane; t++) {
        base += lv;
        lv = (lv + 1u) >> 1;
    }
    uint32_t i = lane < 32u ? c >> lane : 0u;
    bool below = (i & 1u) != 0u && ukl_b_node_low(r, base, i - 1u, lane) < l;
    uint64_t up = (uint64_t)ukl_sg_ballot(below __UKL_ARGS);
    if (up == 0u)
        return UKL_B_NONE;
    uint32_t h = ukl_ctz64(up), k = (c >> h) - 1u;
    base = 0u;
    for (uint32_t t = 0u; t < h; t++)
        base += (r->chunks + (1u << t) - 1u) >> t;
    // Down while more chunks than lanes are under it: its right child if that one goes below `l`.
    while ((1u << h) > UKL_SIMD_WIDTH) {
        h--;
        uint32_t size = (r->chunks + (1u << h) - 1u) >> h, right = 2u * k + 1u;
        base -= size;
        k = right < size && ukl_b_node_low(r, base, right, h) < l ? right : 2u * k;
    }
    // Its chunks, then the latest's spans, a lane each.
    uint32_t ch = (k << h) + lane;
    uint64_t m = (uint64_t)ukl_sg_ballot(lane < (1u << h) && ch < r->chunks && ukl_b_node_low(r, 0u, ch, 0u) < l __UKL_ARGS);
    if (m == 0u)
        return UKL_B_NONE;
    ch = (k << h) + 63u - ukl_clz64(m);
    m = (uint64_t)ukl_sg_ballot(ukl_b_span_low(r, ch * UKL_SIMD_WIDTH + lane) < l __UKL_ARGS);
    return m == 0u ? UKL_B_NONE : ch * UKL_SIMD_WIDTH + 63u - ukl_clz64(m);
}

// The open of level `l` at span `c`'s start (its start depth `dc`): its place among the kinds pushed (its span's
// opens follow its anti-opens from its first record's place), or none.
UKL_INLINE uint32_t ukl_b_open(UKL_PRIVATE const UklB* r, uint32_t c, int32_t dc, int32_t l)
{
    int32_t low = 0;
    uint32_t e = ukl_b_find(r, c, dc, l, &low);
    if (e == UKL_B_NONE)
        return UKL_B_NONE;
    UklBWords w = ukl_b_span(r, e);
    return w[1] + w[2] + (uint32_t)(l - low - 1);
}

// A span's stack of kinds (`UKL_B_KIND_BITS` each): its top `UKL_B_REG` in two registers (the top in `lo`'s low bits),
// the rest below them in `mem`.
typedef struct UklBStack {
    uint64_t lo, hi;
    uint32_t sp;
    uint32_t mem[UKL_B_STACK];
} UklBStack;

UKL_INLINE void ukl_b_push(UKL_PRIVATE UklBStack* st, uint32_t kind)
{
    const uint32_t kb = UKL_B_KIND_BITS;
    if (st->sp >= UKL_B_REG) {
        // The registers' bottom kind into memory, at its depth.
        uint32_t out = (uint32_t)(st->hi >> (64u - kb)) & ((1u << kb) - 1u), bit = (st->sp - UKL_B_REG) * kb;
        uint32_t mask = ((1u << kb) - 1u) << (bit & 31u);
        st->mem[bit >> 5] = (st->mem[bit >> 5] & ~mask) | (out << (bit & 31u));
    }
    st->hi = (st->hi << kb) | (st->lo >> (64u - kb));
    st->lo = (st->lo << kb) | (uint64_t)kind;
    st->sp++;
}
UKL_INLINE uint32_t ukl_b_pop(UKL_PRIVATE UklBStack* st)
{
    const uint32_t kb = UKL_B_KIND_BITS;
    uint32_t kind = (uint32_t)st->lo & ((1u << kb) - 1u);
    st->lo = (st->lo >> kb) | (st->hi << (64u - kb));
    st->hi >>= kb;
    st->sp--;
    if (st->sp >= UKL_B_REG) {
        uint32_t bit = (st->sp - UKL_B_REG) * kb;
        st->hi |= (uint64_t)((st->mem[bit >> 5] >> (bit & 31u)) & ((1u << kb) - 1u)) << (64u - kb);
    }
    return kind;
}
// Its kind at depth `k` from the bottom (0: the outermost).
UKL_INLINE uint32_t ukl_b_at(UKL_PRIVATE const UklBStack* st, uint32_t k)
{
    const uint32_t kb = UKL_B_KIND_BITS;
    uint32_t below = st->sp > UKL_B_REG ? st->sp - UKL_B_REG : 0u;
    if (k < below)
        return (st->mem[(k * kb) >> 5] >> ((k * kb) & 31u)) & ((1u << kb) - 1u);
    uint32_t from_top = (st->sp - 1u - k) * kb;
    uint64_t w = from_top < 64u ? st->lo >> from_top : st->hi >> (from_top - 64u);
    return (uint32_t)w & ((1u << kb) - 1u);
}

// A span's kinds pushed, in order from its first record's place, gathered a word at a time: a word wholly the span's
// a plain store; the words it shares with the spans beside it (its first and last) by atomics on its own bytes.
typedef struct UklBOut {
    UKL_GLOBAL uint32_t* kinds;
    uint32_t word, v, set;
} UklBOut;

UKL_INLINE void ukl_b_flush(UKL_PRIVATE UklBOut* o)
{
    if (o->set == 0xffffffffu)
        o->kinds[o->word] = o->v;
    else if (o->set != 0u) {
        ukl_atomic_and(&o->kinds[o->word], ~o->set);
        ukl_atomic_or(&o->kinds[o->word], o->v);
    }
    o->set = 0u;
    o->v = 0u;
}
UKL_INLINE void ukl_b_put(UKL_PRIVATE UklBOut* o, uint32_t place, uint32_t kind)
{
    if (place >> 2 != o->word) {
        ukl_b_flush(o);
        o->word = place >> 2;
    }
    o->v |= kind << (8u * (place & 3u));
    o->set |= 255u << (8u * (place & 3u));
}

// A span's walk (its first record `first`, at byte `pos0`): its records' brackets in order, its opens' kinds on a
// stack. COUNT: its anti-opens, opens and peak into `ao` (the peak: the most its depth goes above its start after an
// open), its kinds pushed from `first`, a closer meeting another kind's open in the span refused. FIND (its start
// depth `dc`): its anti-open `j` (none: `UKL_B_NONE`) and an open past the levels' bound refused.
UKL_INLINE void ukl_b_walk(UKL_PRIVATE const UklB* r, uint32_t ph, uint32_t first, uint32_t pos0, int32_t dc, uint32_t j, UKL_PRIVATE uint32_t* ao)
{
    UklBStack st;
    st.lo = 0u;
    st.hi = 0u;
    st.sp = 0u;
    uint32_t a = 0u, bad = UKL_B_NONE, room = UKL_B_M(r)[UKL_LEX_B_ROOM];
    int32_t peak = UKL_B_NO_PEAK;
    UklBOut out;
    out.kinds = (UKL_GLOBAL uint32_t*)ukl_b_kinds(r);
    out.word = first >> 2;
    out.v = 0u;
    out.set = 0u;
    // The lane blocks' masks read two ahead, their bytes one ahead (16 of them, a block with records: read once, as the
    // 5 aligned words that hold them), so a block's reads are in flight while the one before it is walked.
    // Its records: `UKL_B_RUN` of them from `first`, the file's at most; from `pos`'s lane block.
    uint32_t left = first < r->count ? (r->count - first < UKL_B_RUN ? r->count - first : UKL_B_RUN) : 0u, last = UKL_B_NONE;
    uint32_t want = left, empty = 0u;
    uint32_t q0 = left > 0u ? (pos0 - r->off) / r->lb : r->nw, q1 = r->nw, from = left > 0u ? pos0 - r->off - r->lb * q0 : 0u;
    uint32_t mq = q0 < q1 ? r->mk[r->slots * q0] & (0xffffu << from) : 0u, mn = q0 + 1u < q1 ? r->mk[r->slots * (q0 + 1u)] : 0u;
    uint32_t n0 = 0u, n1 = 0u, n2 = 0u, n3 = 0u, n4 = 0u;
#define UKL_B_WORDS(q, x0, x1, x2, x3, x4)                                                                          \
    {                                                                                                              \
        UKL_GLOBAL const uint8_t* b_ = r->src + r->off + r->lb * (q);                                              \
        UKL_GLOBAL const uint32_t* lw_ = (UKL_GLOBAL const uint32_t*)(b_ - (uint32_t)((uint64_t)b_ & 3u));        \
        x0 = lw_[0];                                                                                               \
        x1 = lw_[1];                                                                                               \
        x2 = lw_[2];                                                                                               \
        x3 = lw_[3];                                                                                               \
        x4 = lw_[4];                                                                                               \
    }
    if (r->lb == 16u && mq != 0u)
        UKL_B_WORDS(q0, n0, n1, n2, n3, n4)
    for (uint32_t q = q0; q < q1 && left > 0u; q++) {
        uint32_t m = mq, w0 = n0, w1 = n1, w2 = n2, w3 = n3, w4 = n4;
        mq = mn;
        mn = q + 2u < q1 ? r->mk[r->slots * (q + 2u)] : 0u;
        if (r->lb == 16u && mq != 0u)
            UKL_B_WORDS(q + 1u, n0, n1, n2, n3, n4)
        if (m == 0u) {
            // A long stretch with no record (inside a long token): to its next record's block by the ranks.
            if (++empty > UKL_B_SKIP) {
                uint32_t t = ukl_b_block(r, first + want - left);
                if (t > q + 1u) {
                    q = t - 1u;
                    mq = r->mk[r->slots * t];
                    mn = t + 1u < q1 ? r->mk[r->slots * (t + 1u)] : 0u;
                    if (r->lb == 16u && mq != 0u)
                        UKL_B_WORDS(t, n0, n1, n2, n3, n4)
                }
                empty = 0u;
            }
            continue;
        }
        empty = 0u;
        uint32_t at = r->off + r->lb * q;
        UKL_GLOBAL const uint8_t* lb = r->src + at;
        uint32_t o = (uint32_t)((uint64_t)lb & 3u);
        for (; m != 0u && left > 0u; m &= m - 1u) {
            uint32_t p = ukl_ctz32(m), pos = at + p;
            left--;
            last = pos;
            uint32_t code = UKL_B_BRACKET(r->lb == 16u ? ukl_w5_byte(w0, w1, w2, w3, w4, o + p) : (uint32_t)lb[p]);
            if (code == 0u)
                continue;
            uint32_t kind = (code - 1u) >> 1;
            if (((code - 1u) & 1u) != 0u) {
                ukl_b_push(&st, kind);
                int32_t up = (int32_t)st.sp - (int32_t)a;
                peak = up > peak ? up : peak;
                if (ph == UKL_B_PH_FIND && dc + up > (int32_t)UKL_B_DEPTH)
                    bad = bad < pos ? bad : pos;
            } else if (st.sp > 0u) {
                if (ukl_b_pop(&st) != kind && ph == UKL_B_PH_COUNT)
                    bad = bad < pos ? bad : pos;
            } else {
                if (ph == UKL_B_PH_COUNT && first + a < room)
                    ukl_b_put(&out, first + a, kind);
                if (ph == UKL_B_PH_FIND && a == j)
                    bad = bad < pos ? bad : pos;
                a++;
            }
        }
    }
#undef UKL_B_WORDS
    if (ph == UKL_B_PH_COUNT) {
        // The span's last record's start, for the file's (`UKL_LEX_LAST`, its start plus 1: Part 1's).
        if (last != UKL_B_NONE && first + UKL_B_RUN >= r->count)
            r->blk[r->pool + UKL_LEX_LAST] = last + 1u;
        for (uint32_t k = 0u; k < st.sp; k++)
            if (first + a + k < room)
                ukl_b_put(&out, first + a + k, ukl_b_at(&st, k));
        ukl_b_flush(&out);
    }
    ao[0] = a;
    ao[1] = st.sp;
    ao[2] = (uint32_t)peak;
    if (bad != UKL_B_NONE)
        ukl_b_refuse(r, bad);
}

// Thread `j` of phase `ph`'s grid, lane `sg` of its SIMD group: span `j` of the file at `at` (none past its spans, nor
// where tier 1 refused it or its records passed their room; a SIMD group's spans one chunk's, all of them or none).
UKL_INLINE void ukl_b_thread(UKL_GLOBAL uint32_t* blk, UKL_GLOBAL uint32_t* meet, UKL_GLOBAL const uint32_t* at, uint32_t ph, uint32_t j, uint32_t sg __UKL_PARAMS)
{
    UklB r;
    ukl_b_file(&r, blk, meet, at);
    UklBWords m = UKL_B_M(&r);
    if (j >= r.spans || m[UKL_LEX_REFUSED] != 0u || m[UKL_LEX_SHORT] != 0u || r.long_short != 0u)
        return;
    uint32_t c = j / UKL_SIMD_WIDTH;
    UklBWords w = ukl_b_span(&r, j);
    if (ph == UKL_B_PH_COUNT) {
        uint32_t ao[3], first = ukl_b_first(&r, j), pos = first < r.count ? ukl_b_locate(&r, first) : r.n;
        ukl_b_walk(&r, ph, first, pos, 0, UKL_B_NONE, ao);
        w[1] = first;
        w[2] = ao[0];
        w[3] = ao[1];
        w[4] = ao[2];
        w[5] = pos;
        uint32_t s[2] = {ao[0], ao[1]};
        ukl_b_scan(s, sg __UKL_ARGS);
        if (sg == UKL_SIMD_WIDTH - 1u) {
            ukl_b_set(&r, c, 0u, s[0]);
            ukl_b_set(&r, c, 1u, s[1]);
            ukl_b_up(&r, c);
        }
        return;
    }
    // CHECK. Its prefix: its chunk's (lane 0's walk of the tree, to every lane), then its group's spans' before it.
    uint32_t p[2] = {0u, 0u}, a = w[2], o = w[3];
    if (sg == 0u)
        ukl_b_path(&r, c, p);
    uint32_t s[2] = {a, o};
    ukl_b_scan(s, sg __UKL_ARGS);
    uint32_t e0 = ukl_sg_shuffle_up(s[0], 1u __UKL_ARGS), e1 = ukl_sg_shuffle_up(s[1], 1u __UKL_ARGS);
    p[0] = ukl_sg_shuffle(p[0], 0u __UKL_ARGS);
    p[1] = ukl_sg_shuffle(p[1], 0u __UKL_ARGS);
    if (sg != 0u)
        ukl_b_then(p, e0, e1);
    // Its start depth (where a closer went below the root before it, that closer refused the file).
    int32_t dc = (int32_t)p[1] - (int32_t)p[0];
    w[0] = (uint32_t)dc;
    // The last span: a level open at the end refuses the file there.
    if (j + 1u == r.spans) {
        ukl_b_then(p, a, o);
        if (p[1] != 0u)
            ukl_b_refuse(&r, r.n);
    }
    // Past a refusal already found (COUNT's) a span has nothing to say: the first refusal is before it.
    if (m[UKL_LEX_B_BAD] < w[5])
        return;
    // Its anti-opens against the opens they meet (anti-open `k` closes level `dc - k`; from `dc` on, below the root),
    // and its peak against the levels' bound. The levels a span opened, down to its low point, are its opens in order:
    // a walk a span met, not a level.
    UKL_GLOBAL const uint8_t* kinds = ukl_b_kinds(&r);
    uint32_t first = w[1], room = m[UKL_LEX_B_ROOM], bad = UKL_B_NONE, x = UKL_B_NONE;
    int32_t low = 0;
    for (uint32_t k = 0u; k < a; k++) {
        int32_t l = dc - (int32_t)k;
        if (l <= 0) {
            bad = k;
            break;
        }
        if (x == UKL_B_NONE || l <= low) {
            uint32_t e = ukl_b_find(&r, j, dc, l, &low);
            if (e == UKL_B_NONE) {
                bad = k;
                break;
            }
            UklBWords we = ukl_b_span(&r, e);
            x = we[1] + we[2] + (uint32_t)(l - low - 1);
        } else
            x--;
        if (x >= room || first + k >= room || kinds[x] != kinds[first + k]) {
            bad = k;
            break;
        }
    }
    int32_t peak = (int32_t)w[4];
    bool deep = peak != UKL_B_NO_PEAK && dc + peak > (int32_t)UKL_B_DEPTH;
    if (bad != UKL_B_NONE || deep) {
        uint32_t ao[3];
        ukl_b_walk(&r, UKL_B_PH_FIND, first, w[5], dc, bad, ao);
    }
}
