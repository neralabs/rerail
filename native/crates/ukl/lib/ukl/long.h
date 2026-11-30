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
// stops (`1 << 31 | (j - lo) << 5 | q`: before byte `j`, in state `q`). The states meet within a few bytes: each is
// stepped until all live ones are one, which is then walked alone.
UKL_INLINE void ukl_long_check(UKL_GLOBAL const uint8_t* src, uint32_t lo, uint32_t hi, UKL_PRIVATE uint32_t* w)
{
    uint32_t st[UKL_LONG_STATES];
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++)
        st[q] = q;
    uint32_t j = lo, one = UKL_LONG_NONE;
    for (; j < hi && one == UKL_LONG_NONE; j++) {
        uint32_t b = src[j], live = UKL_LONG_NONE;
        bool many = false;
        for (uint32_t q = 0u; q < UKL_LONG_STATES; q++) {
            if ((st[q] >> 31) != 0u)
                continue;
            uint32_t n = UKL_LONG_STEP(st[q], b);
            st[q] = n == 255u ? (1u << 31) | ((j - lo) << 5) | st[q] : n;
            if (n != 255u) {
                many |= live != UKL_LONG_NONE && live != n;
                live = n;
            }
        }
        if (!many)
            one = live == UKL_LONG_NONE ? 0xfffffffeu : live;
    }
    // One state live (or none): it alone to the piece's end.
    if (one != UKL_LONG_NONE && one != 0xfffffffeu) {
        uint32_t q = one, stop = UKL_LONG_NONE;
        for (; j < hi; j++) {
            uint32_t n = UKL_LONG_STEP(q, src[j]);
            if (n == 255u) {
                stop = (1u << 31) | ((j - lo) << 5) | q;
                break;
            }
            q = n;
        }
        for (uint32_t p = 0u; p < UKL_LONG_STATES; p++)
            if ((st[p] >> 31) == 0u)
                st[p] = stop != UKL_LONG_NONE ? stop : q;
    }
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++)
        w[q] = st[q];
}

// Piece `i`'s summary's word `k`: the thread's own (`one`) where the record has one piece, else at its chunk's place
// in `sums` (two a chunk: a record's first piece's, and the piece of the record that goes on through it).
#define UKL_LONG_W(i, c, k) (np == 1u ? one[k] : sums[(2u * (c) + ((i) == 0u ? 1u : 0u)) * UKL_LONG_SUM_WORDS + (k)])

// The record's token from its pieces' summaries, into `t`.
UKL_INLINE void ukl_long_combine(UKL_GLOBAL const uint8_t* src, uint32_t arm, uint32_t s, uint32_t e, uint32_t off, uint32_t cb, uint32_t np,
                                 UKL_COHERENT uint32_t* sums, UKL_PRIVATE const uint32_t* one, UKL_PRIVATE uint32_t* t)
{
    uint32_t c0 = (s - off) / cb;
    if (arm == 1u) {
        uint32_t nodes = 0u, last = 0u, end = 0u, err = UKL_LONG_NONE, a = 0u;
        for (uint32_t i = 0u; i < np && end == 0u && err == UKL_LONG_NONE; i++) {
            uint32_t cond = UKL_LONG_W(i, c0 + i, UKL_LONG_S_COND), x = UKL_LONG_W(i, c0 + i, UKL_LONG_S_ERR);
            if (cond != UKL_LONG_NONE && a != cond) {
                err = cond;
                break;
            }
            if (x != UKL_LONG_NONE) {
                err = x;
                break;
            }
            uint32_t m = UKL_LONG_W(i, c0 + i, UKL_LONG_S_NODES);
            nodes += m;
            if (m != 0u)
                last = UKL_LONG_W(i, c0 + i, UKL_LONG_S_LAST);
            end = UKL_LONG_W(i, c0 + i, UKL_LONG_S_END);
            a = UKL_LONG_W(i, c0 + i, UKL_LONG_S_OUT);
        }
        if (err != UKL_LONG_NONE) {
            t[4] = err;
        } else {
            t[0] = end;
            t[1] = UKL_LONG_REGION_KIND;
            t[2] = nodes;
            t[3] = last;
        }
        return;
    }
    // The check's: state 0 at the token's first byte, through each piece's map to where it stops (else at `e`).
    uint32_t q = 0u, j = e;
    for (uint32_t i = 0u; i < np; i++) {
        uint32_t lo, hi, c;
        ukl_long_piece_at(s, e, off, cb, i, &lo, &hi, &c);
        uint32_t v = UKL_LONG_W(i, c, q);
        if ((v >> 31) != 0u) {
            j = lo + ((v >> 5) & 0x3ffffffu);
            q = v & 31u;
            break;
        }
        q = v;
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

// The long pass's work of thread `g` of `threads` for a file: the long records' state at `h` (in the tokens' part
// `tokens`, its source `src`, its pool `lx`, its masks `mk`, `slots` 16-bit words a lane block): pieces claimed until
// none is left; each record's token written by its last piece's thread. Its nodes, summed into the pool.
UKL_INLINE uint32_t ukl_long_run(UKL_GLOBAL const uint8_t* src, UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens,
                                 UKL_GLOBAL uint32_t* h)
{
    uint32_t big = h[UKL_LONG_L], off = h[UKL_LONG_OFF], cb = h[UKL_LONG_CHUNK], count = h[UKL_LONG_COUNT], nodes = 0u;
    if (big == 0u || count == 0u || count > h[UKL_LONG_ROOM])
        return 0u;
    uint32_t lb = lx[7] & 255u, slots = (lx[7] >> 8) & 255u, nt = (lx[7] >> 16) & 255u, bears = lx[7] >> 24;
    UKL_GLOBAL uint32_t* work = h + h[UKL_LONG_WORK];
    UKL_COHERENT uint32_t* sums = (UKL_COHERENT uint32_t*)(h + h[UKL_LONG_SUMS]);
    for (;;) {
        uint32_t k = ukl_atomic_poll(&h[UKL_LONG_CLAIM]);
        if (k >= count)
            break;
        UKL_GLOBAL uint32_t* wk = work + UKL_LONG_WORK_WORDS * k;
        uint32_t s = wk[0], e = wk[1], np = ukl_long_pieces(s, e, off, cb);
        uint32_t i = ukl_atomic_add(&wk[2], 1u);
        if (i >= np) {
            ukl_atomic_max(&h[UKL_LONG_CLAIM], k + 1u);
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
            // Its summary: kept at its chunk's place where the record has more pieces (the last one done combines
            // them), else combined at once.
            uint32_t w[UKL_LONG_SUM_WORDS];
            uint32_t lane = i == 0u ? 0u : h[UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * c + UKL_LONG_C_LANE];
            if (arm == 1u)
                ukl_long_region(src, s, lo, hi, (lane & h[UKL_LONG_LANE_INSIDE]) != 0u, (lane & h[UKL_LONG_LANE_ESCAPED]) != 0u, w);
            else
                ukl_long_check(src, lo, hi, w);
            if (np > 1u) {
                // Coherent: the group that combines reads it (Apple's GPUs keep a plain store in the writing core's
                // cache, where another core's coherent read may not find it).
                UKL_COHERENT uint32_t* at = sums + (2u * c + (i == 0u ? 1u : 0u)) * UKL_LONG_SUM_WORDS;
                for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                    at[x] = w[x];
                ukl_fence_device();
                if (ukl_atomic_add(&wk[3], 1u) + 1u != np)
                    continue;
                ukl_fence_device();
            }
            ukl_long_combine(src, arm, s, e, off, cb, np, sums, w, t);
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
