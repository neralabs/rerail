// ukl/long.h: the long pass. Each long record (`<ukl/lex_pool.h>`'s `UKL_LONG_*`: WRITE_G and BASES note a record
// whose next record starts more than the grammar's `long N` bytes after it) has its token walked here, in pieces of
// a chunk each, beside the token pass (which skips it): a thread a piece, claimed by the record's own counter, the
// records by the state's; each piece's summary kept at its chunk; the piece done last combines the record's in order
// and writes its token (`<ukl/token.h>`) at its place among the tokens.
//
// The grammar's, defined before the include (the tier 2 template's, from tier 2's Rust):
//   UKL_LONG_ARM(b)                  a token's first byte's arm: 0 the token pass's walk, 1 the region's pieces, 2 the
//                                    check's automaton
//   UKL_LONG_REGION_KIND, UKL_LONG_CHECK_KIND   the two arms' first node's number (the token's kind)
//   UKL_LONG_PIECE(src, s, lo, hi, esc, a, out) the region's piece (`one_loop`'s `{kind}_piece`): its result's `ok`,
//                                    else the byte it is refused at (`.v`)
//   UKL_LONG_STEP(q, b), UKL_LONG_STATES, UKL_LONG_FINAL   the check's automaton (`bitlex_check_rust`)
//   UKL_LONG_CLASS(b), UKL_LONG_NEXT(q, k), UKL_LONG_CLASSES   its byte's class (`b` a loaded byte: the macro may
//                                    read it more than once), its step by a class, its classes (32 at most)
//   UKL_LONG_ENDS(b)                 whether the check's token may end before byte `b`
//   UKL_LONG_SHORT(src, s, b, t)     the token pass's walk of the token at `s` (its first byte `b`) into `t`
//   UKL_LONG_SUM_WORDS               a piece's summary's words (at least the automaton's states and 6)
// A chunk's entry lane's bits (its first byte escaped, inside the region) are tier 1's, in the state's header
// (`UKL_LONG_LANE_ESCAPED`, `UKL_LONG_LANE_INSIDE`).

#pragma once
#include <ukl/backend.h>
#include <ukl/lex_pool.h>
#include <ukl/token.h>

#define UKL_LONG_NONE 0xffffffffu

// A region piece's summary: its nodes, its last node's start, its end (0: its closer is past it), its checks' state
// past it, the byte it is refused at, and the byte a refusal is at unless the piece before's state is it (`cond`: the
// rest then the walk from that state's).
#define UKL_LONG_S_NODES 0u
#define UKL_LONG_S_LAST 1u
#define UKL_LONG_S_END 2u
#define UKL_LONG_S_OUT 3u
#define UKL_LONG_S_ERR 4u
#define UKL_LONG_S_COND 5u

// Record `k`'s pieces: one a chunk of its bytes (`s..e`), the chunks from the file's first byte past its prefix.
UKL_INLINE uint32_t ukl_long_pieces(uint32_t s, uint32_t e, uint32_t off, uint32_t cb)
{
    return (e - 1u - off) / cb - (s - off) / cb + 1u;
}

// Piece `i` of the record from `s`: its bytes `lo..hi`, its chunk `c`.
UKL_INLINE void ukl_long_piece_at(uint32_t s, uint32_t e, uint32_t off, uint32_t cb, uint32_t i, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi,
                                  UKL_PRIVATE uint32_t* c)
{
    *c = (s - off) / cb + i;
    *lo = i == 0u ? s : off + *c * cb;
    uint32_t end = off + (*c + 1u) * cb;
    *hi = end < e ? end : e;
}

// A region piece, summarized into `w`: walked from tier 1's state at `lo` (the chunk's entry lane at a chunk's
// first byte, the token's start at the first piece); a refusal in its first bytes walked again from the state that
// clears it (a `\u` high half's low half the piece before checked).
UKL_INLINE void ukl_long_region(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t lo, uint32_t hi, bool inside, bool escaped, UKL_PRIVATE uint32_t* w)
{
    uint32_t out[4] = {0u, 0u, 0u, 0u};
    w[UKL_LONG_S_ERR] = UKL_LONG_NONE;
    w[UKL_LONG_S_COND] = UKL_LONG_NONE;
    if (lo != s && !inside) {
        // The region closed before the piece.
        for (uint32_t k = 0u; k < 4u; k++)
            w[k] = 0u;
        return;
    }
    bool esc = lo != s && escaped;
    UKL_LONG_R x = UKL_LONG_PIECE(src, s, lo, hi, esc, 0u, out);
    if (!x.ok && x.v < lo + 8u && lo != s) {
        uint32_t y = x.v;
        x = UKL_LONG_PIECE(src, s, lo, hi, esc, y, out);
        w[UKL_LONG_S_COND] = y;
    }
    for (uint32_t k = 0u; k < 4u; k++)
        w[k] = out[k];
    if (!x.ok)
        w[UKL_LONG_S_ERR] = x.v;
}

// A check piece, summarized into `w`: from each state of the check's automaton, the state at `hi`, or where it
// stops (`1 << 31 | (j - lo) << 5 | q`: before byte `j`, in state `q`). Only the distinct live states are stepped
// (each start state's place among them, `at`), and a run of bytes whose classes every live state loops on (`loops`,
// a bit a class, made again where they change) is passed at once (a long number's digits, whose states stay three:
// its integer's, its fraction's, its exponent's).
UKL_INLINE void ukl_long_check(UKL_GLOBAL const uint8_t* src, uint32_t lo, uint32_t hi, UKL_PRIVATE uint32_t* w)
{
    uint32_t at[UKL_LONG_STATES], d[UKL_LONG_STATES], nd = UKL_LONG_STATES;
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++) {
        at[q] = q;
        d[q] = q;
        w[q] = UKL_LONG_NONE;
    }
    uint32_t j = lo, loops = 0u;
    bool made = false;
    while (j < hi && nd != 0u) {
        if (!made) {
            loops = 0u;
            for (uint32_t c = 0u; c < UKL_LONG_CLASSES; c++) {
                bool all = true;
                for (uint32_t k = 0u; k < nd; k++)
                    all = all && UKL_LONG_NEXT(d[k], c) == d[k];
                loops |= all ? 1u << c : 0u;
            }
            made = true;
        }
        // 32 bytes a step, each one's test apart (as `<ukl/blx64.h>`'s `ukl_b32_marks`: the loads at once); the
        // sources are padded past their end, and a run past `hi` leaves the states as they are at it.
        while (j < hi) {
            uint32_t m = 0u;
            for (uint32_t i = 0u; i < 32u; i++) {
                uint32_t b = src[j + i];
                m |= (((loops >> UKL_LONG_CLASS(b)) & 1u) ^ 1u) << i;
            }
            if (m != 0u) {
                j += ukl_ctz32(m);
                break;
            }
            j += 32u;
        }
        if (j >= hi)
            break;
        uint32_t b0 = src[j], cl = UKL_LONG_CLASS(b0);
        made = false;
        // Each distinct state's next: its place among the next ones, or its stop.
        uint32_t nn[UKL_LONG_STATES], to[UKL_LONG_STATES], n2 = 0u;
        for (uint32_t k = 0u; k < nd; k++) {
            uint32_t n = UKL_LONG_NEXT(d[k], cl);
            if (n == 255u) {
                to[k] = (1u << 31) | ((j - lo) << 5) | d[k];
                continue;
            }
            uint32_t x = 0u;
            while (x < n2 && nn[x] != n)
                x++;
            if (x == n2)
                nn[n2++] = n;
            to[k] = x;
        }
        for (uint32_t q = 0u; q < UKL_LONG_STATES; q++) {
            if (w[q] != UKL_LONG_NONE)
                continue;
            uint32_t v = to[at[q]];
            if ((v >> 31) != 0u)
                w[q] = v;
            else
                at[q] = v;
        }
        for (uint32_t k = 0u; k < n2; k++)
            d[k] = nn[k];
        nd = n2;
        j++;
    }
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++)
        if (w[q] == UKL_LONG_NONE)
            w[q] = d[at[q]];
}

// Summary `b` (of the bytes from `blo`) after summary `a` (from `alo`), into `a`: a region's, its walk on unless `a`
// ended or erred, `b`'s condition on `a`'s state past it; a check's, the maps composed (a stop in `b` kept as an
// offset from `alo`).
UKL_INLINE void ukl_long_merge(uint32_t arm, UKL_PRIVATE uint32_t* a, uint32_t alo, UKL_COHERENT const uint32_t* b, uint32_t blo)
{
    if (arm == 1u) {
        if (a[UKL_LONG_S_ERR] != UKL_LONG_NONE || a[UKL_LONG_S_END] != 0u)
            return;
        uint32_t cond = b[UKL_LONG_S_COND];
        if (cond != UKL_LONG_NONE && a[UKL_LONG_S_OUT] != cond) {
            a[UKL_LONG_S_ERR] = cond;
            return;
        }
        if (b[UKL_LONG_S_ERR] != UKL_LONG_NONE) {
            a[UKL_LONG_S_ERR] = b[UKL_LONG_S_ERR];
            return;
        }
        a[UKL_LONG_S_NODES] += b[UKL_LONG_S_NODES];
        if (b[UKL_LONG_S_NODES] != 0u)
            a[UKL_LONG_S_LAST] = b[UKL_LONG_S_LAST];
        a[UKL_LONG_S_END] = b[UKL_LONG_S_END];
        a[UKL_LONG_S_OUT] = b[UKL_LONG_S_OUT];
        return;
    }
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++) {
        uint32_t x = a[q];
        if ((x >> 31) != 0u)
            continue;
        uint32_t y = b[x];
        a[q] = (y >> 31) != 0u ? (1u << 31) | ((((y >> 5) & 0x3ffffffu) + (blo - alo)) << 5) | (y & 31u) : y;
    }
}

// The token from the record's summary `w` (from its first byte `s`; `e` its bound; a check's stop an offset from
// `base`), into `t`.
UKL_INLINE void ukl_long_token(UKL_GLOBAL const uint8_t* src, uint32_t arm, uint32_t s, uint32_t e, uint32_t base, UKL_PRIVATE const uint32_t* w, UKL_PRIVATE uint32_t* t)
{
    if (arm == 1u) {
        if (w[UKL_LONG_S_ERR] != UKL_LONG_NONE) {
            t[4] = w[UKL_LONG_S_ERR];
        } else {
            t[0] = w[UKL_LONG_S_END];
            t[1] = UKL_LONG_REGION_KIND;
            t[2] = w[UKL_LONG_S_NODES];
            t[3] = w[UKL_LONG_S_LAST];
        }
        return;
    }
    // The check's: state 0 at the token's first byte, to where it stops (else at `e`).
    uint32_t v = w[0], q = v, j = e;
    if ((v >> 31) != 0u) {
        j = base + ((v >> 5) & 0x3ffffffu);
        q = v & 31u;
    }
    if (((UKL_LONG_FINAL >> q) & 1u) != 0u && UKL_LONG_ENDS(src[j])) {
        t[0] = j;
        t[1] = UKL_LONG_CHECK_KIND;
        t[2] = 1u;
        t[3] = s;
    } else {
        t[4] = s;
    }
}

// The pieces a block (`UKL_LONG_BLOCK` of a record's pieces): the thread that does a block's last piece merges its
// pieces' summaries into its first piece's place, and the one that does the record's last block merges the blocks'.
#define UKL_LONG_BLOCK 64u

// A piece's or a block's summary's place: two a chunk (a record's first piece's, and the piece of the record that goes
// on through it).
#define UKL_LONG_SUM(c, first) (sums + (2u * (c) + ((first) ? 1u : 0u)) * UKL_LONG_SUM_WORDS)

// The long pass's work of thread `g` of `threads` for a file: the long records' state at `h` (in the tokens' part
// `tokens`, its source `src`, its pool `lx`, its masks `mk`, `slots` 16-bit words a lane block): pieces claimed until
// none is left; each record's token written by its last piece's thread. Its nodes, summed into the pool.
UKL_INLINE uint32_t ukl_long_run(UKL_GLOBAL const uint8_t* src, UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens,
                                 UKL_GLOBAL uint32_t* h, uint32_t g, uint32_t threads)
{
    uint32_t big = h[UKL_LONG_L], off = h[UKL_LONG_OFF], cb = h[UKL_LONG_CHUNK], count = h[UKL_LONG_COUNT], nodes = 0u;
    if (big == 0u || count == 0u || count > h[UKL_LONG_ROOM])
        return 0u;
    uint32_t lb = lx[7] & 255u, slots = (lx[7] >> 8) & 255u, nt = (lx[7] >> 16) & 255u, bears = lx[7] >> 24;
    UKL_GLOBAL uint32_t* work = h + h[UKL_LONG_WORK];
    UKL_COHERENT uint32_t* sums = (UKL_COHERENT uint32_t*)(h + h[UKL_LONG_SUMS]);
    // First the records of a few pieces, thread `g`'s from its place on (one claim of a record a thread, so many short
    // ones never wait on each other); then the shared records' pieces, the records claimed in turn.
    uint32_t own = g, shared = h[UKL_LONG_SHARED];
    UKL_GLOBAL const uint32_t* list = h + h[UKL_LONG_LIST];
    for (;;) {
        uint32_t k, at = 0u;
        if (own < count) {
            k = own;
        } else {
            at = ukl_atomic_poll(&h[UKL_LONG_CLAIM]);
            if (at >= shared)
                break;
            k = list[at];
        }
        UKL_GLOBAL uint32_t* wk = work + UKL_LONG_WORK_WORDS * k;
        uint32_t s = wk[0], e = wk[1], np = ukl_long_pieces(s, e, off, cb);
        if (own < count && np > UKL_LONG_ALONE) {
            own += threads;
            continue;
        }
        uint32_t i = ukl_atomic_add(&wk[2], 1u);
        if (i >= np) {
            if (own < count)
                own += threads;
            else
                ukl_atomic_max(&h[UKL_LONG_CLAIM], at + 1u);
            continue;
        }
        // Its token's place: a record of a token-bearing type has one (the token pass's: its chunk's first, its
        // lane block's rank, the tokens before it in the block); another has none, and nothing is walked.
        uint32_t jb = (s - off) / lb, p = (s - off) % lb, tok = 0u;
        for (uint32_t t = 0u; t < nt; t++)
            if (((bears >> t) & 1u) != 0u)
                tok |= mk[slots * jb + 1u + t];
        if (((tok >> p) & 1u) == 0u)
            continue;
        uint32_t b = src[s], arm = UKL_LONG_ARM(b);
        uint32_t lo, hi, c;
        ukl_long_piece_at(s, e, off, cb, i, &lo, &hi, &c);
        uint32_t t[5] = {0u, UKL_LONG_NONE, 0u, 0u, UKL_LONG_NONE};
        if (arm == 0u) {
            // A token the token pass walks (its bytes short, white space after it): its first piece alone.
            if (i != 0u)
                continue;
            UKL_LONG_SHORT(src, s, b, t);
        } else {
            // Its summary: kept at its chunk's place where the record has more pieces, else its token's at once.
            uint32_t w[UKL_LONG_SUM_WORDS], base = s;
            uint32_t lane = i == 0u ? 0u : h[UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * c + UKL_LONG_C_LANE];
            if (arm == 1u)
                ukl_long_region(src, s, lo, hi, (lane & h[UKL_LONG_LANE_INSIDE]) != 0u, (lane & h[UKL_LONG_LANE_ESCAPED]) != 0u, w);
            else
                ukl_long_check(src, lo, hi, w);
            if (np > 1u) {
                // Coherent: the group that merges reads it (Apple's GPUs keep a plain store in the writing core's
                // cache, where another core's coherent read may not find it).
                UKL_COHERENT uint32_t* at = UKL_LONG_SUM(c, i == 0u);
                for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                    at[x] = w[x];
                ukl_fence_device();
                // Its block's count (at its first chunk's words: the record's first block's, or a block going on
                // through the record), done by the thread that does its last piece.
                uint32_t c0 = (s - off) / cb, bk = i / UKL_LONG_BLOCK, i0 = bk * UKL_LONG_BLOCK;
                uint32_t i1 = i0 + UKL_LONG_BLOCK < np ? i0 + UKL_LONG_BLOCK : np;
                UKL_GLOBAL uint32_t* cnt = h + UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * (c0 + i0) + (bk == 0u ? UKL_LONG_C_FIRST : UKL_LONG_C_ON);
                if (ukl_atomic_add(cnt, 1u) + 1u != i1 - i0)
                    continue;
                ukl_fence_device();
                uint32_t blo, x0, xc;
                ukl_long_piece_at(s, e, off, cb, i0, &blo, &x0, &xc);
                UKL_COHERENT uint32_t* first = UKL_LONG_SUM(c0 + i0, i0 == 0u);
                for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                    w[x] = first[x];
                for (uint32_t y = i0 + 1u; y < i1; y++) {
                    uint32_t plo, ph, pc;
                    ukl_long_piece_at(s, e, off, cb, y, &plo, &ph, &pc);
                    ukl_long_merge(arm, w, blo, UKL_LONG_SUM(pc, false), plo);
                }
                uint32_t nb = (np + UKL_LONG_BLOCK - 1u) / UKL_LONG_BLOCK;
                if (nb > 1u) {
                    for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                        first[x] = w[x];
                    ukl_fence_device();
                    if (ukl_atomic_add(&wk[3], 1u) + 1u != nb)
                        continue;
                    ukl_fence_device();
                    UKL_COHERENT uint32_t* b0 = UKL_LONG_SUM(c0, true);
                    for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                        w[x] = b0[x];
                    if (arm == 1u) {
                        for (uint32_t y = 1u; y < nb; y++) {
                            uint32_t plo, ph, pc;
                            ukl_long_piece_at(s, e, off, cb, y * UKL_LONG_BLOCK, &plo, &ph, &pc);
                            ukl_long_merge(arm, w, s, UKL_LONG_SUM(pc, false), plo);
                        }
                    } else {
                        // State 0 through the blocks' maps, its stop an offset from its block's first byte (a
                        // record's offsets would pass the stop's 26 bits).
                        uint32_t v = w[0];
                        for (uint32_t y = 1u; y < nb && (v >> 31) == 0u; y++) {
                            uint32_t ph, pc;
                            ukl_long_piece_at(s, e, off, cb, y * UKL_LONG_BLOCK, &base, &ph, &pc);
                            v = UKL_LONG_SUM(pc, false)[v];
                        }
                        w[0] = v;
                    }
                }
            }
            ukl_long_token(src, arm, s, e, base, w, t);
        }
        uint32_t cw = 0u, k0 = 0u;
        {
            // The place: its chunk's first token (BASES's, its first span's words from `w[3]`), its lane block's rank.
            uint32_t ch = jb / (UKL_SIMD_WIDTH * lx[UKL_LEX_BLOCKS] * (64u / lb));
            UKL_COHERENT const uint32_t* sw = lx + lx[UKL_LEX_OS] + ch * UKL_SIMD_WIDTH * lx[6];
            for (uint32_t ty = 0u; ty < nt; ty++)
                if (((bears >> ty) & 1u) != 0u)
                    cw += sw[3u + ty];
            k0 = cw + mk[slots * jb + nt + 4u] + ukl_popcount32(tok & ((1u << p) - 1u));
        }
        ukl_token_put(lx, tokens, lx[UKL_LEX_ROOM], k0, s, t);
        nodes += t[2];
    }
    return nodes;
}
