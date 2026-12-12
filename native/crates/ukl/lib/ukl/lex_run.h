// ukl/lex_run.h: tier 1 from the bytes on the device (decision 0726), a launch a phase, the prefix sum of
// `lex_typed_in` on the device: nothing but the source and its length comes from the host.
//
// A thread a span (`blocks` blocks of 64 bytes, from the source's start in order), a block of `UKL_LANE_BITS` bytes a
// step, its carries and counts its own: no call crosses the lanes inside a span. A SIMD group's spans are a chunk;
// its lanes meet once a phase, a scan of their spans' sums, and the chunks meet in a tree (`<ukl/phases_run.h>`'s:
// a leaf stores its sum and arrives at its parent, the second child to arrive merging the two; a leaf's prefix is
// walked down from the top, the left siblings' sums merged in file order). The phases (`UKL_LEX_PH_*`):
//
//   CARRY   the carries' pass (`stage1_carry_w`) from every entry lane: the span's map (each entry lane's end lane,
//           4 bits an entry lane), stored; the group's maps composed, the chunk's a leaf of the maps' tree.
//   COUNT   the span's entry lane: the chunk's (the maps before it, from the file's start lane 0), then the group's
//           spans' before it; pass 2 (`stage1_from`) counting from it, nothing written: its records, each type's and
//           its newlines. Its entry and its counts' sum over the group's spans before it stored; the chunk's counts a
//           leaf of the counts' tree, whose root is the file's totals.
//   WRITE   the span's first places (the chunks' counts before it, its group's before it, each type's list after the
//           types before it); pass 2 from its entry writing its records and each type's records' numbers, and whether
//           it refuses; each of its records no type takes its token none (`Token::NOT`), in the pass: the token pass
//           writes every typed record's.
//   WRITE_G WRITE as the SIMD group's (`stage1_from_g`), a block a lane, a step the group's width of blocks, over the
//           chunk: from the chunk's entry (its first span's) and its first places (the chunks' counts before it).
//   WRITE_L WRITE a block at a time (`stage1_from_l`), its records into its thread's ring in threadgroup memory; after
//           each block its group writes each lane's new records out together, a lane's run at a time.
//
// The masks' shape (`<ukl/warp.h>`'s `UKL_T1_SHAPE` 2) has no COUNT: WRITE_G takes its chunk's entry from the maps'
// tree, writes each lane block's masks and ranks within the chunk (from 0), and stores the chunk's counts as a leaf
// of the counts' tree; then
//   BASES   each chunk's counts before it (the counts' tree's prefix), into its first span's words (`w[2..]`): its
//           first record, each type's and its first newline, which the token pass adds to a block's ranks; and the
//           long records whose next record is in a later chunk (`ukl_lex_longs`).
//
// The grammar's (the printer's): `ukl_lex_carry` (a span's map), `ukl_lex_from` (pass 2 of a span from an entry
// lane), declared here, and `UKL_LEX_LANES`, `UKL_LEX_TYPES`, `UKL_LEX_CARRIES` (its carries' type) defined before it
// is included.
//
// The pool (u32s, coherent): its header (`UKL_LEX_H` words: the host's layout, and what the phases say, which tier
// 2's kernels read), the maps' tree (a word a node, at `UKL_LEX_OM`), the spans' words (`UKL_LEX_SPAN` a span, at
// `UKL_LEX_OS`: its map, its entry lane, its counts' prefix in its group) and the counts' tree (`UKL_LEX_K` words a
// node, at `UKL_LEX_OP`). The arrivals: the maps' tree's nodes, then the counts' (`UKL_LEX_TREE` words each). A node
// is a message (`<ukl/msg.h>`, under the run's epoch): the second child to arrive reads the first's while both run.

#pragma once
#include <ukl/simd.h>
#include <ukl/warp.h>

#include <ukl/lex_pool.h>
#include <ukl/msg.h>

#define UKL_LEX_PH_CARRY 0u
#define UKL_LEX_PH_COUNT 1u
#define UKL_LEX_PH_WRITE 2u
#define UKL_LEX_PH_WRITE_G 3u
#define UKL_LEX_PH_WRITE_L 4u
#define UKL_LEX_PH_BASES 5u
#define UKL_LEX_NOT_KIND 4294967295u

// A threadgroup's threads (the host's launch), and its threads' rings (`UKL_LEX_RING` words each, `<ukl/warp.h>`).
#define UKL_LEX_GROUP 64u
#define UKL_LEX_STAGE (UKL_LEX_GROUP * UKL_LEX_RING)

// A span's counts (its records, each type's, its newlines), and its words in the pool.
#define UKL_LEX_K (UKL_LEX_TYPES + 2u)
#define UKL_LEX_SPAN (UKL_LEX_K + 2u)

typedef struct UklLex {
    // The batch's block, and the file's parts in it: its source (a byte's offset), its pool, tier 1's records (with
    // their three words after), each type's records' numbers (one list after another) and each record's token (2
    // words, `<ukl/token.h>`; its none written here in the lists' shape), words' offsets. No pointer to a part held: each address is formed where it is
    // read, from the 32-bit sum.
    UKL_GLOBAL uint32_t* blk;
    uint32_t src, pool, starts, types, tokens;
    // The trees' arrivals (`ukl_lex_meet`).
    UKL_GLOBAL uint32_t* meet;
    // WRITE_L's: this thread's ring (`UKL_LEX_RING` words, its group's lanes' one after another).
    UKL_LOCAL uint32_t* stage;
    // WRITE_G's: its SIMD group's block of uniform words (`UKL_T1_UNI` 1, `<ukl/warp.h>`).
    UKL_LOCAL uint32_t* uni;
    // WRITE_G's: its SIMD group's stage of a step's records (`<ukl/warp.h>`'s `ukl_g_put_exact`).
    UKL_LOCAL uint32_t* gst;
} UklLex;

// File `f`'s parts (its row of the table: in the block, its source in bytes, then its pool, records, types and tokens
// in words; its arrivals in `meet`, in words).
UKL_INLINE void ukl_lex_file(UKL_PRIVATE UklLex* r, UKL_GLOBAL const uint32_t* at, UKL_GLOBAL uint32_t* blk, UKL_GLOBAL uint32_t* meet)
{
    r->blk = blk;
    r->src = at[0];
    r->pool = at[1];
    r->starts = at[2];
    r->types = at[3];
    r->tokens = at[4];
    r->meet = meet + at[5];
}

// WRITE_G's writes (a measurement's switch: 0 runs its pass counting, nothing written).
#ifndef UKL_T1_WG_WRITE
#define UKL_T1_WG_WRITE true
#endif

// The file's pool (its header's words, the trees, the spans' words): coherent, from the block where it is used.
// (A word written after a pass, as the refusal, is `blk[pool + k]`: its sum in 32 bits, so the pool's pointer from
// before the pass is not held through it.)
#define UKL_LEX_M(r) ((UklLexPool)((r)->blk + (r)->pool))

// Span `from..to`'s (blocks) map; pass 2 of it from entry lane `lane`: the counts at `at` (each place where `write`),
// its records and its types' written where `write`, and its newlines' bits into the line index's words at `lines`
// where `shape[3]` (`[L, high bits' word, low parts' word, on]`); whether it refuses.
UKL_INLINE uint32_t ukl_lex_carry(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to);
UKL_INLINE bool ukl_lex_from(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, uint32_t lane, UKL_PRIVATE uint32_t* at,
                             uint32_t starts, uint32_t types, bool write, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg);
// Entry lane `lane`'s carries; pass 2 of blocks `from..to` from carries `e` (its end there after), its records into this
// thread's ring; whether it refuses.
UKL_INLINE UKL_LEX_CARRIES ukl_lex_entry(uint32_t lane);
UKL_INLINE bool ukl_lex_from_l(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, UKL_PRIVATE UKL_LEX_CARRIES* e, UKL_PRIVATE uint32_t* at,
                               UKL_LOCAL uint32_t* ring, uint32_t types, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg);
// Pass 2 of a chunk as the SIMD group's, lane `sg`: the group's verdict.
UKL_INLINE bool ukl_lex_from_g(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, uint32_t sg, uint32_t lane, UKL_PRIVATE uint32_t* at,
                               uint32_t starts, uint32_t types, bool write, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg,
                               UKL_LOCAL uint32_t* uni, UKL_LOCAL uint32_t* gst);

// The maps: each entry lane's end lane, 4 bits an entry lane; none's (each lane its own), and `a` then `b`.
UKL_INLINE uint32_t ukl_lex_map_unit(void)
{
    uint32_t u = 0u;
    for (uint32_t l = 0u; l < UKL_LEX_LANES; l++)
        u |= l << (4u * l);
    return u;
}
UKL_INLINE uint32_t ukl_lex_map_then(uint32_t a, uint32_t b)
{
    uint32_t o = 0u;
    for (uint32_t l = 0u; l < UKL_LEX_LANES; l++)
        o |= ((b >> (4u * ((a >> (4u * l)) & 15u))) & 15u) << (4u * l);
    return o;
}

// The trees: the maps' (`t` 0, a word a node) and the counts' (`t` 1, `UKL_LEX_K` words a node), each `UKL_LEX_TREE`
// nodes (leaves first, then each level's).
#define UKL_LEX_TREE(m) (2u * (m)[UKL_LEX_CHUNKS] + 64u)
UKL_INLINE UklMsg ukl_lex_node(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t x)
{
    UKL_COHERENT uint32_t* m = (UKL_COHERENT uint32_t*)UKL_LEX_M(r);
    return ukl_msg(t == 0u ? m + m[UKL_LEX_OM] + x * UKL_MSG_WORDS(1u) : m + m[UKL_LEX_OP] + x * UKL_MSG_WORDS(UKL_LEX_K));
}
// The run's tag: its epoch's.
UKL_INLINE uint32_t ukl_lex_tag(UKL_PRIVATE UklLex* r) { return ukl_msg_tag(UKL_LEX_M(r)[UKL_LEX_EPOCH]); }
// A node's word `k` set; read, once its writer's arrival is seen or a phase after (a bounded wait: on WebGPU its
// words may arrive after the arrival they come before).
#define UKL_LEX_SPIN (1u << 20)
UKL_INLINE void ukl_lex_set(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t x, uint32_t k, uint32_t v)
{
    ukl_msg_set(ukl_lex_node(r, t, x), k, v, ukl_lex_tag(r));
}
UKL_INLINE uint32_t ukl_lex_get(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t x, uint32_t k)
{
    UklMsg n = ukl_lex_node(r, t, x);
    uint32_t tag = ukl_lex_tag(r), v = 0u;
    for (uint32_t i = 0u; i < UKL_LEX_SPIN && !ukl_msg_get(n, k, tag, &v); i++) {
    }
    return v;
}
// A span's words.
UKL_INLINE UKL_COHERENT uint32_t* ukl_lex_span(UKL_PRIVATE UklLex* r, uint32_t s)
{
    UKL_COHERENT uint32_t* m = (UKL_COHERENT uint32_t*)UKL_LEX_M(r);
    return m + m[UKL_LEX_OS] + s * UKL_LEX_SPAN;
}
// Tree `t`'s node `x` arrived at: whether its other child arrived first (`<ukl/phases_run.h>`'s `meet`: the run's
// epoch exchanged into its word, which only ever holds an epoch).
UKL_INLINE bool ukl_lex_meet(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t x)
{
    uint32_t epoch = UKL_LEX_M(r)[UKL_LEX_EPOCH];
    UklMsg n = ukl_lex_node(r, t, x);
    ukl_msg_release(n);
    bool last = ukl_atomic_exchange(&r->meet[t * UKL_LEX_TREE(UKL_LEX_M(r)) + x], epoch) == epoch;
    if (last)
        ukl_msg_acquire(n);
    return last;
}

// The counts' root: the file's totals, and the records ended.
UKL_INLINE void ukl_lex_root(UKL_PRIVATE UklLex* r, uint32_t top)
{
    UklLexPool m = UKL_LEX_M(r);
    uint32_t count = ukl_lex_get(r, 1u, top, 0u), typed = 0u;
    for (uint32_t k = 1u; k <= UKL_LEX_TYPES; k++) {
        uint32_t v = ukl_lex_get(r, 1u, top, k);
        m[UKL_LEX_TYPE0 + k - 1u] = v;
        typed += v;
    }
    m[UKL_LEX_NEWLINES] = ukl_lex_get(r, 1u, top, UKL_LEX_TYPES + 1u);
    m[UKL_LEX_TYPED] = typed;
    m[UKL_LEX_COUNT] = count;
    // Past the room: what the file needs, and nothing written.
    if (count + 3u > m[UKL_LEX_ROOM] || typed > m[UKL_LEX_ROOM]) {
        m[UKL_LEX_SHORT] = count + 3u;
        return;
    }
    uint32_t n = m[UKL_LEX_LEN];
    // (The masks' shape has no records' list to end.)
    if (UKL_T1_SHAPE == 2)
        return;
    r->blk[r->starts + count] = n;
    r->blk[r->starts + count + 1u] = n;
    r->blk[r->starts + count + 2u] = 0u;
}

// Tree `t`'s leaf `i`, its sum stored: up while this item is the second child to arrive.
UKL_INLINE void ukl_lex_up(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t i)
{
    UklLexPool m = UKL_LEX_M(r);
    uint32_t lv = m[UKL_LEX_CHUNKS], base = 0u, w = t == 0u ? 1u : UKL_LEX_K;
    for (uint32_t level = 0u; level < 40u; level++) {
        if (lv <= 1u) {
            if (t == 1u)
                ukl_lex_root(r, base);
            return;
        }
        uint32_t up = base + lv, p = i >> 1;
        bool two = 2u * p + 1u < lv;
        if (two && !ukl_lex_meet(r, t, up + p))
            return;
        uint32_t a = base + 2u * p, b = a + 1u;
        if (!two) {
            for (uint32_t k = 0u; k < w; k++)
                ukl_lex_set(r, t, up + p, k, ukl_lex_get(r, t, a, k));
        } else if (t == 0u) {
            ukl_lex_set(r, t, up + p, 0u, ukl_lex_map_then(ukl_lex_get(r, t, a, 0u), ukl_lex_get(r, t, b, 0u)));
        } else {
            for (uint32_t k = 0u; k < w; k++)
                ukl_lex_set(r, t, up + p, k, ukl_lex_get(r, t, a, k) + ukl_lex_get(r, t, b, k));
        }
        base = up;
        lv = (lv + 1u) >> 1;
        i = p;
    }
}

// Leaf `i`'s prefix in tree `t` (the sums before it, merged in file order), walked down from the top: the maps' (`t`
// 0) returned, the counts' (`t` 1) at `s`.
UKL_INLINE uint32_t ukl_lex_path(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t i, UKL_PRIVATE uint32_t* s)
{
    UklLexPool m = UKL_LEX_M(r);
    uint32_t n = m[UKL_LEX_CHUNKS], lv = n, levels = 0u, map = ukl_lex_map_unit();
    for (; levels < 40u && lv > 1u; levels++)
        lv = (lv + 1u) >> 1;
    for (uint32_t k = 0u; k < UKL_LEX_K; k++)
        s[k] = 0u;
    for (uint32_t l = levels; l > 0u; l--) {
        uint32_t below = 0u, size = n;
        for (uint32_t k = 0u; k + 1u < l; k++) {
            below += size;
            size = (size + 1u) >> 1;
        }
        uint32_t c = i >> (l - 1u);
        if (c % 2u == 0u)
            continue;
        if (t == 0u) {
            map = ukl_lex_map_then(map, ukl_lex_get(r, t, below + c - 1u, 0u));
        } else {
            for (uint32_t k = 0u; k < UKL_LEX_K; k++)
                s[k] += ukl_lex_get(r, t, below + c - 1u, k);
        }
    }
    return map;
}

// The group's maps composed over its lanes up to this one (`sg`), this one's among them.
UKL_INLINE uint32_t ukl_lex_scan_maps(uint32_t map, uint32_t sg __UKL_PARAMS)
{
    for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d <<= 1) {
        uint32_t before = ukl_sg_shuffle_up(map, d __UKL_ARGS);
        if (sg >= d)
            map = ukl_lex_map_then(before, map);
    }
    return map;
}

// The chunk after `c` with a record (the counts' tree's leaves, from `c`'s up and down again), or none.
UKL_INLINE uint32_t ukl_lex_next_chunk(UKL_PRIVATE UklLex* r, uint32_t c)
{
    UklLexPool m = UKL_LEX_M(r);
    uint32_t n = m[UKL_LEX_CHUNKS], lv = n, base = 0u, i = c, h = 0u;
    for (;; h++) {
        if ((i & 1u) == 0u && i + 1u < lv && ukl_lex_get(r, 1u, base + i + 1u, 0u) != 0u) {
            i += 1u;
            break;
        }
        if (lv <= 1u || h >= 40u)
            return 0xffffffffu;
        base += lv;
        lv = (lv + 1u) >> 1;
        i >>= 1;
    }
    // Down to its first leaf with a record: each level's first node from the leaves up.
    for (; h > 0u; h--) {
        uint32_t b = 0u, size = n;
        for (uint32_t k = 0u; k + 1u < h; k++) {
            b += size;
            size = (size + 1u) >> 1;
        }
        i *= 2u;
        if (ukl_lex_get(r, 1u, b + i, 0u) == 0u)
            i += 1u;
    }
    return i;
}

// The long records' state (`<ukl/lex_pool.h>`), words in the block: none in the lists' shape.
UKL_INLINE uint32_t ukl_lex_long_at(UKL_PRIVATE UklLex* r)
{
    return UKL_T1_SHAPE == 2 ? r->tokens + UKL_LEX_LONGS_AT(UKL_LEX_M(r)) : 0u;
}

// Chunk `c`'s words of the long records' state (`UKL_LONG_HEAD`, words in the block), 0 where none.
UKL_INLINE uint32_t ukl_lex_long_st(UKL_PRIVATE UklLex* r, uint32_t c)
{
    uint32_t lg = ukl_lex_long_at(r);
    return lg == 0u ? 0u : lg + UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * c;
}

// BASES's long records: chunk `c`'s last record (WRITE_G's), its next the next chunk's first (the next chunk's own
// where it has records, else the next with any from the counts' tree), or the file's end.
UKL_INLINE void ukl_lex_longs(UKL_PRIVATE UklLex* r, uint32_t c)
{
    uint32_t lg = ukl_lex_long_at(r);
    if (lg == 0u)
        return;
    UKL_GLOBAL uint32_t* h = r->blk + lg;
    UKL_GLOBAL uint32_t* st = h + UKL_LONG_HEAD;
    const uint32_t none = 0xffffffffu, cw = UKL_LONG_CHUNK_WORDS;
    uint32_t big = h[UKL_LONG_L], pend = st[cw * c];
    if (big == 0u || pend == none)
        return;
    uint32_t next = c + 1u < UKL_LEX_M(r)[UKL_LEX_CHUNKS] ? st[cw * (c + 1u) + 1u] : h[UKL_LONG_LEN];
    if (next == none) {
        uint32_t d = ukl_lex_next_chunk(r, c);
        next = d == none ? h[UKL_LONG_LEN] : st[cw * d + 1u];
    }
    if (next - pend > big)
        ukl_long_put(r->blk, lg, pend, next);
}

// Chunk `c`, lane `sg` of its group: span `c * UKL_SIMD_WIDTH + sg`.
UKL_INLINE void ukl_lex_item(UKL_PRIVATE UklLex* r, uint32_t ph, uint32_t c, uint32_t sg __UKL_PARAMS)
{
    UklLexPool m = UKL_LEX_M(r);
    uint32_t span = c * UKL_SIMD_WIDTH + sg, n = m[UKL_LEX_LEN], blocks = m[UKL_LEX_BLOCKS], from = span * blocks, to = from + blocks;
    // The source's blocks (at least: a byte-order mark's 3 bytes counted), past which a span is empty.
    uint32_t blocks_in = (n + 63u) / 64u;
    UKL_COHERENT uint32_t* w = ukl_lex_span(r, span);
    // (The line index's words: the device's line phases, decision 0726's step 4; none yet.)
    uint32_t none[4] = {0u, 0u, 0u, 0u}, at[UKL_LEX_K];
    if (ph == UKL_LEX_PH_CARRY) {
        uint32_t map = ukl_lex_carry(r->blk, r->src, n, from, to);
        w[0] = map;
        uint32_t all = ukl_sg_shuffle(ukl_lex_scan_maps(map, sg __UKL_ARGS), UKL_SIMD_WIDTH - 1u __UKL_ARGS);
        if (sg == 0u) {
            ukl_lex_set(r, 0u, c, 0u, all);
            ukl_lex_up(r, 0u, c);
            // The chunk's words of the long records' state: no record yet, the size, the state's place, the long pass's
            // counts.
            uint32_t lg = ukl_lex_long_at(r), st = ukl_lex_long_st(r, c);
            if (lg != 0u) {
                r->blk[st] = 0xffffffffu;
                r->blk[st + 1u] = 0xffffffffu;
                r->blk[st + 2u] = r->blk[lg + UKL_LONG_L];
                r->blk[st + 3u] = lg;
                r->blk[st + UKL_LONG_C_FIRST] = 0u;
                r->blk[st + UKL_LONG_C_ON] = 0u;
            }
        }
        return;
    }
    if (ph == UKL_LEX_PH_COUNT) {
        // Its entry lane: the chunk's, from the file's start lane (0), then its group's spans' before it.
        uint32_t chunk = ukl_lex_path(r, 0u, c, at) & 15u;
        uint32_t upto = ukl_lex_scan_maps(w[0], sg __UKL_ARGS), before = ukl_sg_shuffle_up(upto, 1u __UKL_ARGS);
        if (sg == 0u)
            before = ukl_lex_map_unit();
        uint32_t lane = (before >> (4u * chunk)) & 15u;
        for (uint32_t k = 0u; k < UKL_LEX_K; k++)
            at[k] = 0u;
        if (from < blocks_in)
            ukl_lex_from(r->blk, r->src, n, from, to, lane, at, r->starts, r->types, false, r->starts, none, r->tokens, 0u);
        w[1] = lane;
        for (uint32_t k = 0u; k < UKL_LEX_K; k++) {
            w[2u + k] = ukl_sg_exclusive_sum(at[k], sg __UKL_ARGS);
            uint32_t all = ukl_sg_sum(at[k] __UKL_ARGS);
            if (sg == 0u)
                ukl_lex_set(r, 1u, c, k, all);
        }
        if (sg == 0u)
            ukl_lex_up(r, 1u, c);
        return;
    }
    if (ph == UKL_LEX_PH_BASES) {
        if (sg == 0u) {
            ukl_lex_path(r, 1u, c, at);
            for (uint32_t k = 0u; k < UKL_LEX_K; k++)
                w[2u + k] = at[k];
            ukl_lex_longs(r, c);
        }
        return;
    }
    if (UKL_T1_SHAPE == 2 && ph == UKL_LEX_PH_WRITE_G) {
        // The masks' shape: the chunk's entry lane from the file's start lane (0), its ranks from 0, its counts a
        // leaf of the counts' tree.
        uint32_t chunk = ukl_lex_path(r, 0u, c, at) & 15u, span0 = c * UKL_SIMD_WIDTH * blocks;
        for (uint32_t k = 0u; k < UKL_LEX_K; k++)
            at[k] = 0u;
        if (ukl_lex_from_g(r->blk, r->src, n, span0, span0 + UKL_SIMD_WIDTH * blocks, sg, chunk, at, r->starts, r->starts, UKL_T1_WG_WRITE, r->starts, none, r->tokens, ukl_lex_long_st(r, c), r->uni, r->gst) && sg == 0u)
            ukl_atomic_or(&r->blk[r->pool + UKL_LEX_REFUSED], 1u);
        if (sg == 0u) {
            // The chunk's entry lane, where the long pass resumes a token's walk at its first byte.
            uint32_t st = ukl_lex_long_st(r, c);
            if (st != 0u)
                r->blk[st + UKL_LONG_C_LANE] = chunk;
            for (uint32_t k = 0u; k < UKL_LEX_K; k++)
                ukl_lex_set(r, 1u, c, k, at[k]);
            ukl_lex_up(r, 1u, c);
        }
        return;
    }
    // Its first places: the chunks' before it, its group's spans' before it (WRITE_G: the chunk's, its first span's
    // none), each type's list after the types before.
    ukl_lex_path(r, 1u, c, at);
    uint32_t before = 0u;
    if (ph != UKL_LEX_PH_WRITE_G)
        for (uint32_t k = 0u; k < UKL_LEX_K; k++)
            at[k] += w[2u + k];
    for (uint32_t k = 1u; k <= UKL_LEX_TYPES; k++) {
        at[k] += before;
        before += m[UKL_LEX_TYPE0 + k - 1u];
    }
    if (ph == UKL_LEX_PH_WRITE_G) {
        uint32_t chunk = ukl_lex_span(r, c * UKL_SIMD_WIDTH)[1], span0 = c * UKL_SIMD_WIDTH * blocks;
        if (ukl_lex_from_g(r->blk, r->src, n, span0, span0 + UKL_SIMD_WIDTH * blocks, sg, chunk, at, r->starts, r->types, UKL_T1_WG_WRITE, r->starts, none, r->tokens, 0u, r->uni, r->gst) && sg == 0u)
            ukl_atomic_or(&r->blk[r->pool + UKL_LEX_REFUSED], 1u);
    } else if (ph == UKL_LEX_PH_WRITE_L) {
        // A block at a time (each lane's the same count of calls), each lane's records into its ring, then the group's
        // rings written out, a lane's run at a time, the group's lanes its words.
        UKL_LEX_CARRIES e = ukl_lex_entry(w[1]);
        bool refused = false;
        UKL_LOCAL uint32_t* rings = r->stage - sg * UKL_LEX_RING;
        for (uint32_t b = from; b < to; b++) {
            uint32_t was = at[0];
            if (b < blocks_in)
                refused |= ukl_lex_from_l(r->blk, r->src, n, b, b + 1u, &e, at, r->stage, r->types, r->starts, none, r->tokens, 0u);
            ukl_sg_barrier();
            for (uint32_t k = 0u; k < UKL_SIMD_WIDTH; k++) {
                uint32_t lo = ukl_sg_shuffle(was, k __UKL_ARGS), hi = ukl_sg_shuffle(at[0], k __UKL_ARGS);
                UKL_LOCAL const uint32_t* ring = rings + k * UKL_LEX_RING;
                for (uint32_t j = lo + sg; j < hi; j += UKL_SIMD_WIDTH)
                    r->blk[r->starts + j] = ring[j & (UKL_LEX_RING - 1u)];
            }
            ukl_sg_barrier();
        }
        if (refused)
            ukl_atomic_or(&r->blk[r->pool + UKL_LEX_REFUSED], 1u);
    } else if (from < blocks_in && ukl_lex_from(r->blk, r->src, n, from, to, w[1], at, r->starts, r->types, true, r->starts, none, r->tokens, 0u)) {
        ukl_atomic_or(&r->blk[r->pool + UKL_LEX_REFUSED], 1u);
    }
    // (Each record no type takes got its token none in the pass, `write_none`; the token pass writes every typed
    // record's.)
}

// Thread `t` of phase `ph`'s grid: lane `t % UKL_SIMD_WIDTH` of chunk `t / UKL_SIMD_WIDTH`'s group; none past the
// chunks, and the writes none past the records' room (each a group's whole). The phase is each kernel's constant,
// passed as a value: a compiler that builds only the side a constant condition takes (the CPU's vector path,
// rerail-ukl-vec's `ssa`) then builds only the kernel's own phase.
UKL_INLINE void ukl_lex_thread(UKL_PRIVATE UklLex* r, uint32_t t, uint32_t ph __UKL_PARAMS)
{
    uint32_t c = t / UKL_SIMD_WIDTH, sg = t % UKL_SIMD_WIDTH;
    if (c >= UKL_LEX_M(r)[UKL_LEX_CHUNKS])
        return;
    if (ph >= UKL_LEX_PH_WRITE && ukl_atomic_poll(&UKL_LEX_M(r)[UKL_LEX_SHORT]) != 0u)
        return;
    ukl_lex_item(r, ph, c, sg __UKL_ARGS);
}
