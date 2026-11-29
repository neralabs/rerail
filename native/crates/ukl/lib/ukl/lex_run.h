// ukl/lex_run.h: tier 1 from the bytes on the device (decision 0726), a launch a phase, the prefix sum of
// `lex_typed_in` on the device: nothing but the source and its length comes from the host.
//
// The phases (`UKL_LEX_PH_*`), a SIMD group a chunk (`blocks` blocks of 64 bytes each, a block a lane, the group's
// width of blocks a step: the grammar's warp passes), the grid the chunks' lanes:
//
//   SUM     pass 1 (`stage1_sum`): from every entry lane at once, the chunk's end lane and its counts (its records,
//           each type's, its newlines): stage 1's superposition, a leaf of the sums' tree, composed by the grammar's
//           merge (`sum_merge`: a lane's end is the next chunk's end of it, its counts the next chunk's from there
//           added). The root is the file's sum: from the file's start lane, the totals, and the records ended.
//   WRITE   the chunk's sum of the chunks before it, walked down from the top: from the file's start lane, its entry
//           lane and its first places (each type's list after the types before it); pass 2 (`stage1_from`) writing its
//           records and each type's records' numbers there, and whether it refuses; each of its records' token none
//           (`Token::NOT`), the token pass writing those of its types' records after.
//
// The tree is `<ukl/phases_run.h>`'s: a leaf stores its record and arrives at its parent, the second child to arrive
// merging the two, so the root's record is the file's; a leaf's prefix is walked down from the top, a right child its
// parent's after its left sibling's record.
//
// The grammar's (the printer's): `ukl_lex_sum` (a chunk's sum, every lane of its group calling it), `ukl_lex_merge` and
// `ukl_lex_unit` (the sums' merge and unit), `ukl_lex_from` (pass 2 from an entry lane, every lane calling it), declared
// here, and `UKL_LEX_LANES`, `UKL_LEX_TYPES`,
// `UKL_LEX_W` (a sum's words) and `UKL_LEX_SK` (a lane's counts) defined before it is included.
//
// The pool (u32s, coherent): its header (`UKL_LEX_H` words: the host's layout, and what the phases say, which tier
// 2's kernels read), then the sums' tree (`UKL_LEX_W` words a node).

#pragma once
#include <ukl/simd.h>

#include <ukl/lex_pool.h>

#define UKL_LEX_PH_SUM 0u
#define UKL_LEX_PH_WRITE 1u
#define UKL_LEX_NOT_KIND 4294967295u

typedef struct UklLex {
    UKL_GLOBAL const uint8_t* src;
    UklLexPool m;
    // Tier 1's records (with their three words after), each type's records' numbers (one list after another), and
    // each record's token (5 words), its none written here.
    UKL_GLOBAL uint32_t* starts;
    UKL_GLOBAL uint32_t* types;
    UKL_GLOBAL uint32_t* tokens;
    // The tree's arrivals (`ukl_lex_meet`).
    UKL_GLOBAL uint32_t* meet;
    // The thread's SIMD group's stage: a word for each byte of a step (`UKL_SIMD_WIDTH` lanes' blocks), where pass 2
    // puts a step's records, then each type's, before the group writes them out a word a lane.
    UKL_LOCAL uint32_t* stage;
    uint32_t phase;
} UklLex;

// A threadgroup's threads (the host's launch), and its stage's words: each of its SIMD groups' own.
#define UKL_LEX_GROUP 64u
#define UKL_LEX_STAGE (UKL_LEX_GROUP * UKL_LANE_BYTES)

// Chunk `from..to`'s (blocks) sum at `out` (`UKL_LEX_W` words, lane 0's write); the sum `a` then `b` at `out` (never `a`
// or `b`); the sum of no blocks; pass 2 from entry lane `lane`, lane `sg` of the chunk's group: the counts at `at` (each place where `write`), its records and
// its types' written where `write`, and its newlines' bits into the line index's words at `lines` where `shape[3]`
// (`[L, high bits' word, low parts' word, on]`); whether it refuses.
UKL_INLINE void ukl_lex_sum(UKL_GLOBAL const uint8_t* src, uint32_t n, uint32_t from, uint32_t to, uint32_t sg, UKL_COHERENT uint32_t* out);
UKL_INLINE void ukl_lex_merge(UKL_COHERENT const uint32_t* a, UKL_COHERENT const uint32_t* b, UKL_COHERENT uint32_t* out);
UKL_INLINE void ukl_lex_unit(UKL_COHERENT uint32_t* out);
UKL_INLINE bool ukl_lex_from(UKL_GLOBAL const uint8_t* src, uint32_t n, uint32_t from, uint32_t to, uint32_t sg, uint32_t lane, UKL_PRIVATE uint32_t* at,
                             UKL_GLOBAL uint32_t* starts, UKL_GLOBAL uint32_t* types, bool write, UKL_GLOBAL uint32_t* lines,
                             UKL_PRIVATE const uint32_t* shape, UKL_LOCAL uint32_t* stage);

#define UKL_LEX_K (UKL_LEX_TYPES + 2u)

// Node `x`'s record (leaves first, then each level's nodes).
UKL_INLINE UKL_COHERENT uint32_t* ukl_lex_node(UKL_PRIVATE UklLex* r, uint32_t x) { return (UKL_COHERENT uint32_t*)r->m + r->m[UKL_LEX_OM] + x * UKL_LEX_W; }
// Node `x` arrived at: whether its other child arrived first (`<ukl/phases_run.h>`'s `meet`: the run's epoch exchanged
// into its word, which only ever holds an epoch).
UKL_INLINE bool ukl_lex_meet(UKL_PRIVATE UklLex* r, uint32_t x)
{
    uint32_t epoch = r->m[UKL_LEX_EPOCH];
    ukl_fence_device();
    bool last = ukl_atomic_exchange(&r->meet[x], epoch) == epoch;
    ukl_fence_device();
    return last;
}

// The root, its record the file's sum: from the file's start lane (0), the totals, and the records ended.
UKL_INLINE void ukl_lex_root(UKL_PRIVATE UklLex* r, uint32_t top)
{
    UklLexPool m = r->m;
    UKL_COHERENT const uint32_t* s = ukl_lex_node(r, top);
    uint32_t count = s[UKL_LEX_LANES], typed = 0u;
    for (uint32_t k = 1u; k <= UKL_LEX_TYPES; k++) {
        m[UKL_LEX_TYPE0 + k - 1u] = s[UKL_LEX_LANES + k];
        typed += s[UKL_LEX_LANES + k];
    }
    m[UKL_LEX_NEWLINES] = s[UKL_LEX_LANES + UKL_LEX_TYPES + 1u];
    m[UKL_LEX_TYPED] = typed;
    m[UKL_LEX_COUNT] = count;
    // Past the room: what the file needs, and nothing written.
    if (count + 3u > m[UKL_LEX_ROOM] || typed > m[UKL_LEX_ROOM]) {
        m[UKL_LEX_SHORT] = count + 3u;
        return;
    }
    uint32_t n = m[UKL_LEX_LEN];
    r->starts[count] = n;
    r->starts[count + 1u] = n;
    r->starts[count + 2u] = 0u;
}

// Leaf `i`, its record stored: up while this item is the second child to arrive.
UKL_INLINE void ukl_lex_up(UKL_PRIVATE UklLex* r, uint32_t i)
{
    UklLexPool m = r->m;
    uint32_t lv = m[UKL_LEX_CHUNKS], base = 0u;
    for (uint32_t level = 0u; level < 40u; level++) {
        if (lv <= 1u) {
            ukl_lex_root(r, base);
            return;
        }
        uint32_t up = base + lv, p = i >> 1;
        bool two = 2u * p + 1u < lv;
        if (two && !ukl_lex_meet(r, up + p))
            return;
        UKL_COHERENT uint32_t* to = ukl_lex_node(r, up + p);
        if (two) {
            ukl_lex_merge(ukl_lex_node(r, base + 2u * p), ukl_lex_node(r, base + 2u * p + 1u), to);
        } else {
            UKL_COHERENT const uint32_t* a = ukl_lex_node(r, base + 2u * p);
            for (uint32_t k = 0u; k < UKL_LEX_W; k++)
                to[k] = a[k];
        }
        base = up;
        lv = (lv + 1u) >> 1;
        i = p;
    }
}

// Leaf `i`'s prefix (the records before it, merged in file order) at `s`, walked down from the top (`t` its scratch).
UKL_INLINE void ukl_lex_path(UKL_PRIVATE UklLex* r, uint32_t i, UKL_COHERENT uint32_t* s, UKL_COHERENT uint32_t* t)
{
    UklLexPool m = r->m;
    uint32_t n = m[UKL_LEX_CHUNKS], lv = n, levels = 0u;
    for (; levels < 40u && lv > 1u; levels++)
        lv = (lv + 1u) >> 1;
    ukl_lex_unit(s);
    for (uint32_t l = levels; l > 0u; l--) {
        uint32_t below = 0u, size = n;
        for (uint32_t k = 0u; k + 1u < l; k++) {
            below += size;
            size = (size + 1u) >> 1;
        }
        uint32_t c = i >> (l - 1u);
        if (c % 2u == 0u)
            continue;
        ukl_lex_merge(s, ukl_lex_node(r, below + c - 1u), t);
        for (uint32_t k = 0u; k < UKL_LEX_W; k++)
            s[k] = t[k];
    }
}

// Chunk `c`, lane `sg` of its group.
UKL_INLINE void ukl_lex_item(UKL_PRIVATE UklLex* r, uint32_t ph, uint32_t c, uint32_t sg)
{
    UklLexPool m = r->m;
    uint32_t n = m[UKL_LEX_LEN], blocks = m[UKL_LEX_BLOCKS], from = c * blocks, to = from + blocks;
    if (ph == UKL_LEX_PH_SUM) {
        ukl_lex_sum(r->src, n, from, to, sg, ukl_lex_node(r, c));
        if (sg == 0u)
            ukl_lex_up(r, c);
        return;
    }
    // Its prefix, in its own words of the pool (`2 * UKL_LEX_W` a chunk past the tree), each lane the same.
    UKL_COHERENT uint32_t* s = (UKL_COHERENT uint32_t*)m + m[UKL_LEX_OP] + 2u * UKL_LEX_W * c;
    ukl_lex_path(r, c, s, s + UKL_LEX_W);
    // From the file's start lane (0): its entry lane and its first places, each type's list after the types before it.
    uint32_t lane = s[0], at[UKL_LEX_K];
    for (uint32_t k = 0u; k < UKL_LEX_K; k++)
        at[k] = s[UKL_LEX_LANES + k];
    uint32_t before = 0u;
    for (uint32_t k = 1u; k <= UKL_LEX_TYPES; k++) {
        at[k] += before;
        before += m[UKL_LEX_TYPE0 + k - 1u];
    }
    uint32_t first = at[0], mine = ukl_lex_node(r, c)[UKL_LEX_LANES + lane * UKL_LEX_SK];
    // (The line index's words: the device's line phases, decision 0726's step 4; none yet.)
    uint32_t none[4] = {0u, 0u, 0u, 0u};
    if (ukl_lex_from(r->src, n, from, to, sg, lane, at, r->starts, r->types, true, r->starts, none, r->stage) && sg == 0u)
        ukl_atomic_or(&m[UKL_LEX_REFUSED], 1u);
    // Its records' tokens none, until the token pass writes its types': a record a lane.
    for (uint32_t j = first + sg; j < first + mine; j += UKL_SIMD_WIDTH) {
        r->tokens[5u * j] = 0u;
        r->tokens[5u * j + 1u] = UKL_LEX_NOT_KIND;
        r->tokens[5u * j + 2u] = 0u;
        r->tokens[5u * j + 3u] = 0u;
        r->tokens[5u * j + 4u] = UKL_LEX_NOT_KIND;
    }
}

// Thread `t` of phase `r->phase`'s grid: lane `t % UKL_SIMD_WIDTH` of chunk `t / UKL_SIMD_WIDTH`'s group; none past the
// chunks, and the writes none past the records' room (each a group's whole).
UKL_INLINE void ukl_lex_thread(UKL_PRIVATE UklLex* r, uint32_t t)
{
    uint32_t ph = r->phase, c = t / UKL_SIMD_WIDTH, sg = t % UKL_SIMD_WIDTH;
    if (c >= r->m[UKL_LEX_CHUNKS])
        return;
    if (ph == UKL_LEX_PH_WRITE && ukl_atomic_poll(&r->m[UKL_LEX_SHORT]) != 0u)
        return;
    ukl_lex_item(r, ph, c, sg);
}
