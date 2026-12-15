// ukl/lex_pool.h: the header of tier 1's pool on the device (`<ukl/lex_run.h>`, decision 0726): the host's layout,
// and what tier 1's phases say, which the token pass and tier 2's kernels read (the records, the refusal).

#pragma once
#include <ukl/backend.h>

#if defined(UKL_CPU) || defined(UKL_VEC)
typedef UKL_GLOBAL uint32_t* UklLexPool;
#else
typedef UKL_COHERENT uint32_t* UklLexPool;
#endif

#define UKL_LEX_H 32u
// Set by the host: the chunks (a SIMD group's spans each), the source's length, the blocks a span (a thread's); the
// spans' words' offset, the maps' tree's and the counts' tree's (`<ukl/lex_run.h>`).
#define UKL_LEX_CHUNKS 0u
#define UKL_LEX_LEN 1u
#define UKL_LEX_BLOCKS 2u
#define UKL_LEX_OS 3u
#define UKL_LEX_OM 4u
#define UKL_LEX_OP 5u
// Said by the phases: whether the file is refused, its records, its typed records (every type's), each type's.
#define UKL_LEX_REFUSED 8u
#define UKL_LEX_COUNT 9u
#define UKL_LEX_TYPED 10u
#define UKL_LEX_TYPE0 11u
// The token pass's: its tokens' nodes, summed (tier 2's room, with the records).
#define UKL_LEX_NODES 20u
// The run's epoch (the host's, new each run, never 0: `ukl_lex_meet`).
#define UKL_LEX_EPOCH 21u
// The records' room (`starts` holds it and three words more, `types` and `tokens` it), and the records a file
// needs past it (0: it fits): then no record is written, and the host runs it again with that room.
#define UKL_LEX_ROOM 22u
#define UKL_LEX_SHORT 23u
// The token pass's long tokens (`<ukl/token.h>`): how many it found, and the host's room for them.
#define UKL_LEX_LONGS 24u
#define UKL_LEX_LONG_ROOM 25u

// Tier 2's B (`<ukl/brackets.h>`): its area (words from the pool's start), the host's; the first byte a bracket refuses
// the file at (a min; all ones: none), set to none by the host; its kinds' arrays' room (bytes each), the host's.
#define UKL_LEX_B 26u
#define UKL_LEX_B_BAD 27u
#define UKL_LEX_B_ROOM 28u
// Part 1's area (`<ukl/part1_run.h>`): words from the pool's. The file's last record's start, plus one (B's COUNT's, a
// max; 0: none).
#define UKL_LEX_P1 29u
#define UKL_LEX_LAST 30u

// The file's newlines (the line index's `m`), said by the sums' root.
#define UKL_LEX_NEWLINES 31u

// The tokens' part (words from its start): the tokens' room (`UKL_LEX_ROOM` words, `<ukl/token.h>`), the long
// tokens' area (8 words each, `UKL_LEX_LONG_ROOM` of them), then the long records' state (`UKL_LONG_*`).
#define UKL_LEX_LONGS_AT(m) ((m)[UKL_LEX_ROOM] + 8u * (m)[UKL_LEX_LONG_ROOM])

// The long records' state: a record whose next record starts more than `UKL_LONG_L` bytes after it (or none follows,
// and the file ends so far after it) is long; its token is walked apart from the others (the long pass), in pieces of
// a chunk each. WRITE_G finds them (`<ukl/warp.h>`'s `ukl_g_put_long`, given its chunk's words: the next record in the
// step, or the next step's first), BASES those whose next record is in a later chunk; each is noted (`ukl_long_put`)
// with its bound alone. The long pass claims its pieces by its own counter, the records by the state's, and keeps a
// piece's summary at its chunk: at most one record of several pieces goes on through a chunk, and at most one starts
// in it and goes on past it, so two places a chunk hold them all. Its header's words (the host's but the counts):
#define UKL_LONG_L 0u          // the size past which a record is long (the grammar's `long N`; 0: none is)
#define UKL_LONG_OFF 1u        // the file's first byte past its prefix (a byte order mark's 3, else 0)
#define UKL_LONG_COUNT 2u      // the long records found
#define UKL_LONG_SHARED 3u     // those of more than `UKL_LONG_ALONE` pieces, the long pass's threads' to share
#define UKL_LONG_ROOM 4u       // the room for them
#define UKL_LONG_LIST 5u       // where the shared ones' list is (words from the header): a record's place a word
#define UKL_LONG_CHUNK 6u      // a chunk's bytes: a piece's
#define UKL_LONG_FORM 7u       // the long pass's form (`<ukl/long.h>`): 0 a thread a piece, 1 a SIMD group a piece
#define UKL_LONG_CLAIM 8u      // the long pass's claims of the shared records
#define UKL_LONG_LEN 9u        // the file's length
#define UKL_LONG_WORK 10u      // where the long records' work is (words from the header): `UKL_LONG_WORK_WORDS` each
#define UKL_LONG_SUMS 12u      // the pieces' summaries: two places a chunk (the long pass's, the grammar's words each)
#define UKL_LONG_LANE_ESCAPED 13u // tier 1's lane bit of a chunk's first byte escaped (its `LANE_ESCAPED`)
#define UKL_LONG_LANE_INSIDE 14u  // and of its first byte inside the region (`LANE_INSIDE`)
#define UKL_LONG_HEAD 16u      // then each chunk's words (`UKL_LONG_CHUNK_WORDS`, CARRY's at first, WRITE_G's): its last
                               // record so far and its first (none: all ones), the size, the state's place, and its
                               // entry lane (`UKL_LONG_C_LANE`: tier 1's state at its first byte, the long pass's)
#define UKL_LONG_CHUNK_WORDS 8u
#define UKL_LONG_C_LANE 4u
#define UKL_LONG_C_FIRST 5u    // the long pass's count of a record's first block's pieces done (the record starting in it)
#define UKL_LONG_C_ON 6u       // and of the block going on through it, of a record started before
#define UKL_LONG_WORK_WORDS 4u
// A long record of this many pieces at most is walked by one thread: the threads take the records a thread each,
// and share the pieces of the longer ones alone (claimed in turn, by `UKL_LONG_CLAIM`).
#define UKL_LONG_ALONE 4u // a long record's start, its next record's (its bound), its pieces claimed, and done

// Whether a run came up short of a long room, given its pool `m` and its tokens' part: its long tokens past their area's
// room (`<ukl/token.h>`: such a token's word names a slot the area does not hold), or its long records past the long
// records' (`ukl_long_put` notes none past it, so the long pass writes no token for them, and the token pass leaves a
// long record's to it). Those tokens' words are then never written this run; the host runs the file again with room
// for them all (`Lex::done`), and the phases after the token pass read no token till then.
UKL_INLINE bool ukl_lex_long_short(UKL_GLOBAL const uint32_t* m, UKL_GLOBAL const uint32_t* tokens)
{
    UKL_GLOBAL const uint32_t* h = tokens + UKL_LEX_LONGS_AT(m);
    return m[UKL_LEX_LONGS] > m[UKL_LEX_LONG_ROOM] || h[UKL_LONG_COUNT] > h[UKL_LONG_ROOM];
}

// Long record `s` (its next record at `e`) into the long records' work of the state at `lg` (words in `blk`). Past
// the room nothing is written: the host runs the file again with room for them all.
UKL_INLINE void ukl_long_put(UKL_GLOBAL uint32_t* blk, uint32_t lg, uint32_t s, uint32_t e)
{
    UKL_GLOBAL uint32_t* h = blk + lg;
    uint32_t slot = ukl_atomic_add(&h[UKL_LONG_COUNT], 1u);
    if (slot >= h[UKL_LONG_ROOM])
        return;
    UKL_GLOBAL uint32_t* wk = h + h[UKL_LONG_WORK] + UKL_LONG_WORK_WORDS * slot;
    wk[0] = s;
    wk[1] = e;
    wk[2] = 0u;
    wk[3] = 0u;
    // A record of a few pieces is one thread's (its place's, `<ukl/long.h>`); a longer one's pieces are shared.
    uint32_t cb = h[UKL_LONG_CHUNK], off = h[UKL_LONG_OFF];
    if ((e - 1u - off) / cb - (s - off) / cb + 1u > UKL_LONG_ALONE)
        h[h[UKL_LONG_LIST] + ukl_atomic_add(&h[UKL_LONG_SHARED], 1u)] = slot;
}

// Whether the record at bit `p` of a lane block (its record mask at `mk[0]`, the blocks after it at `mk[slots * d]`,
// `after` of them in the file; `lb` bytes a block) is long, the token pass's test of its token (the long pass walks
// it): its block's last record, its next record's start more than `big` bytes after its own (`s`; the file's end `n`
// where none follows). The blocks after are read until a record, or past the size.
UKL_INLINE bool ukl_long_is(UKL_GLOBAL const uint16_t* mk, uint32_t slots, uint32_t p, uint32_t lb, uint32_t after, uint32_t s, uint32_t n, uint32_t big)
{
    if (big == 0u || ((uint32_t)mk[0] >> p) > 1u)
        return false;
    for (uint32_t d = 1u; d <= after; d++) {
        uint32_t r = mk[slots * d], at = s - p + lb * d;
        if (r != 0u)
            return at + ukl_ctz32(r) - s > big;
        if (at + lb - s > big)
            return true;
    }
    return n - s > big;
}
