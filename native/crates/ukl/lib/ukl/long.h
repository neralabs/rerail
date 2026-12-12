// ukl/long.h: the long pass. Each long record (`<ukl/lex_pool.h>`'s `UKL_LONG_*`: WRITE_G and BASES note a record
// whose next record starts more than the grammar's `long N` bytes after it) has its token walked here, in pieces of
// a chunk each, beside the token pass (which skips it): a thread a piece, or a SIMD group a piece (a lane a span of
// it) in a file of fewer pieces than threads (the host's choice, `UKL_LONG_FORM`); claimed by the record's own
// counter, the records by the state's; each piece's summary kept at its chunk; the piece done last combines the
// record's in order and writes its token (`<ukl/token.h>`) at its place among the tokens.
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
//   UKL_LONG_ESC                     the region's escape byte (its pieces' first, the escape of itself)
// A chunk's entry lane's bits (its first byte escaped, inside the region) are tier 1's, in the state's header
// (`UKL_LONG_LANE_ESCAPED`, `UKL_LONG_LANE_INSIDE`).

#pragma once
#include <ukl/msg.h>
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

// A region piece from any byte `lo` of the record from `s` (its state's header `h`): tier 1's state at its chunk's
// first byte (the chunk's entry lane), else inside the region (a piece past its closer is one the merge leaves out)
// and escaped by the parity of the escape bytes before it (`UKL_LONG_ESC`, itself one escaped), counted back no
// further than its chunk's first byte (then its lane's bit) or the token's content's: a chunk at most.
UKL_INLINE void ukl_long_region_at(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t lo, uint32_t hi, uint32_t off, UKL_GLOBAL const uint32_t* h,
                                   UKL_PRIVATE uint32_t* w)
{
    uint32_t cb = h[UKL_LONG_CHUNK], c = (lo - off) / cb, c0 = off + c * cb;
    uint32_t lane = h[UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * c + UKL_LONG_C_LANE];
    if (lo == s || lo == c0) {
        ukl_long_region(src, s, lo, hi, (lane & h[UKL_LONG_LANE_INSIDE]) != 0u, (lane & h[UKL_LONG_LANE_ESCAPED]) != 0u, w);
        return;
    }
    uint32_t stop = s + 1u > c0 ? s + 1u : c0, j = lo, run = 0u;
    while (j > stop && src[j - 1u] == UKL_LONG_ESC) {
        j--;
        run++;
    }
    bool esc = (run & 1u) != 0u;
    if (j == c0 && c0 > s && (lane & h[UKL_LONG_LANE_ESCAPED]) != 0u)
        esc = !esc;
    ukl_long_region(src, s, lo, hi, true, esc, w);
}

// A check piece of the token from `s`, summarized into `w`: from each state of the check's automaton it can start in
// (state 0 at the token's first byte, else those a step on the byte before enters), the state at `hi`, or where it
// stops (`1 << 31 | (j - lo) << 5 | q`: before byte `j`, in state `q`). Only the distinct live states are stepped
// (each start state's place among them, `at`), and a run of bytes whose classes every live state loops on (`loops`,
// a bit a class, made again where they change) is passed at once (a long number's digits, whose states stay three:
// its integer's, its fraction's, its exponent's).
UKL_INLINE void ukl_long_check(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t lo, uint32_t hi, UKL_PRIVATE uint32_t* w)
{
    // The states the piece can start in: the token's first state at its first byte, else those a step on the byte
    // before enters (the others never read: a stop at the piece's start).
    uint32_t at[UKL_LONG_STATES], d[UKL_LONG_STATES], nd = 0u, can = 1u;
    if (lo != s) {
        uint32_t k = UKL_LONG_CLASS(src[lo - 1u]);
        can = 0u;
        for (uint32_t p = 0u; p < UKL_LONG_STATES; p++) {
            uint32_t n = UKL_LONG_NEXT(p, k);
            if (n != 255u)
                can |= 1u << n;
        }
    }
    for (uint32_t q = 0u; q < UKL_LONG_STATES; q++) {
        at[q] = nd;
        w[q] = UKL_LONG_NONE;
        if (((can >> q) & 1u) != 0u)
            d[nd++] = q;
        else
            w[q] = (1u << 31) | q;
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
UKL_INLINE void ukl_long_merge(uint32_t arm, UKL_PRIVATE uint32_t* a, uint32_t alo, UKL_PRIVATE const uint32_t* b, uint32_t blo)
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

// A kept summary's word `x` (a message, `<ukl/msg.h>`: another group's, under `tag`), once its writer's count is seen
// (a bounded wait: on WebGPU its words may arrive after the count).
#define UKL_LONG_SPIN (1u << 20)
UKL_INLINE uint32_t ukl_long_get(UklMsg b, uint32_t x, uint32_t tag)
{
    uint32_t v = 0u;
    for (uint32_t i = 0u; i < UKL_LONG_SPIN && !ukl_msg_get(b, x, tag, &v); i++) {
    }
    return v;
}
UKL_INLINE void ukl_long_keep(UklMsg b, uint32_t tag, UKL_PRIVATE const uint32_t* w)
{
    for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
        ukl_msg_set(b, x, w[x], tag);
}

// The same, `b` a kept summary under `tag` (read whole first).
UKL_INLINE void ukl_long_merge_kept(uint32_t arm, UKL_PRIVATE uint32_t* a, uint32_t alo, UklMsg b, uint32_t tag, uint32_t blo)
{
    uint32_t t[UKL_LONG_SUM_WORDS];
    for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
        t[x] = ukl_long_get(b, x, tag);
    ukl_long_merge(arm, a, alo, t, blo);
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
// on through it). A message: a piece's under the run's first tag, a block's merged (in its first piece's place) under
// its second.
#define UKL_LONG_SUM(c, first) ukl_msg(sums + (2u * (c) + ((first) ? 1u : 0u)) * UKL_MSG_WORDS(UKL_LONG_SUM_WORDS))

// A long record: its work, bounds, pieces, and its token's place (`tok` its lane block's token bits, `jb` the block,
// `p` its bit: the token pass's).
typedef struct UklLong {
    UKL_GLOBAL uint32_t* wk;
    uint32_t s, e, np, tok, jb, p;
} UklLong;

// Record `k` of the state at `h` (its pool `lx`, its masks `mk`): whether it bears a token.
UKL_INLINE bool ukl_long_record(UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* h, uint32_t k, UKL_PRIVATE UklLong* r)
{
    uint32_t off = h[UKL_LONG_OFF], lb = lx[7] & 255u, slots = (lx[7] >> 8) & 255u, nt = (lx[7] >> 16) & 255u, bears = lx[7] >> 24;
    r->wk = h + h[UKL_LONG_WORK] + UKL_LONG_WORK_WORDS * k;
    r->s = r->wk[0];
    r->e = r->wk[1];
    r->np = ukl_long_pieces(r->s, r->e, off, h[UKL_LONG_CHUNK]);
    r->jb = (r->s - off) / lb;
    r->p = (r->s - off) % lb;
    r->tok = 0u;
    for (uint32_t t = 0u; t < nt; t++)
        if (((bears >> t) & 1u) != 0u)
            r->tok |= mk[slots * r->jb + 1u + t];
    return ((r->tok >> r->p) & 1u) != 0u;
}

// The record's token `t` at its place (the token pass's: its chunk's first token, BASES's, its lane block's rank, the
// tokens before it in the block). Its nodes.
UKL_INLINE uint32_t ukl_long_put_token(UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens, UKL_PRIVATE const UklLong* r,
                                       UKL_PRIVATE const uint32_t* t)
{
    uint32_t lb = lx[7] & 255u, slots = (lx[7] >> 8) & 255u, nt = (lx[7] >> 16) & 255u, bears = lx[7] >> 24, cw = 0u;
    uint32_t ch = r->jb / (UKL_SIMD_WIDTH * lx[UKL_LEX_BLOCKS] * (64u / lb));
    UKL_COHERENT const uint32_t* sw = lx + lx[UKL_LEX_OS] + ch * UKL_SIMD_WIDTH * lx[6];
    for (uint32_t ty = 0u; ty < nt; ty++)
        if (((bears >> ty) & 1u) != 0u)
            cw += sw[3u + ty];
    uint32_t k0 = cw + mk[slots * r->jb + nt + 4u] + ukl_popcount32(r->tok & ((1u << r->p) - 1u));
    ukl_token_put(lx, tokens, lx[UKL_LEX_ROOM], k0, r->s, t);
    return t[2];
}

// Piece `i` (chunk `c`) of record `r` done, its summary `w`: the record's only piece's token at once; else kept at its
// chunk's place (a message: the thread that merges reads it while its writer runs), its block's count at its first
// chunk's words (the record's first block's, or a block going on through the
// record), and the thread that does a block's last piece merges it into its first piece's place, the one that does
// the record's last block the blocks', and writes the token. Its nodes.
UKL_INLINE uint32_t ukl_long_finish(UKL_GLOBAL const uint8_t* src, UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens,
                                    UKL_GLOBAL uint32_t* h, uint32_t arm, UKL_PRIVATE const UklLong* r, uint32_t i, uint32_t c, UKL_PRIVATE uint32_t* w)
{
    uint32_t off = h[UKL_LONG_OFF], cb = h[UKL_LONG_CHUNK], s = r->s, e = r->e, np = r->np, base = s;
    UKL_COHERENT uint32_t* sums = (UKL_COHERENT uint32_t*)(h + h[UKL_LONG_SUMS]);
    uint32_t piece = ukl_msg_tag(2u * lx[UKL_LEX_EPOCH]), block = ukl_msg_tag(2u * lx[UKL_LEX_EPOCH] + 1u);
    if (np > 1u) {
        UklMsg at = UKL_LONG_SUM(c, i == 0u);
        ukl_long_keep(at, piece, w);
        ukl_msg_release(at);
        uint32_t c0 = (s - off) / cb, bk = i / UKL_LONG_BLOCK, i0 = bk * UKL_LONG_BLOCK;
        uint32_t i1 = i0 + UKL_LONG_BLOCK < np ? i0 + UKL_LONG_BLOCK : np;
        UKL_GLOBAL uint32_t* cnt = h + UKL_LONG_HEAD + UKL_LONG_CHUNK_WORDS * (c0 + i0) + (bk == 0u ? UKL_LONG_C_FIRST : UKL_LONG_C_ON);
        if (ukl_atomic_add(cnt, 1u) + 1u != i1 - i0)
            return 0u;
        ukl_msg_acquire(at);
        uint32_t blo, x0, xc;
        ukl_long_piece_at(s, e, off, cb, i0, &blo, &x0, &xc);
        UklMsg first = UKL_LONG_SUM(c0 + i0, i0 == 0u);
        for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
            w[x] = ukl_long_get(first, x, piece);
        for (uint32_t y = i0 + 1u; y < i1; y++) {
            uint32_t plo, ph, pc;
            ukl_long_piece_at(s, e, off, cb, y, &plo, &ph, &pc);
            ukl_long_merge_kept(arm, w, blo, UKL_LONG_SUM(pc, false), piece, plo);
        }
        uint32_t nb = (np + UKL_LONG_BLOCK - 1u) / UKL_LONG_BLOCK;
        if (nb > 1u) {
            ukl_long_keep(first, block, w);
            ukl_msg_release(first);
            if (ukl_atomic_add(&r->wk[3], 1u) + 1u != nb)
                return 0u;
            ukl_msg_acquire(first);
            UklMsg b0 = UKL_LONG_SUM(c0, true);
            for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                w[x] = ukl_long_get(b0, x, block);
            if (arm == 1u) {
                for (uint32_t y = 1u; y < nb; y++) {
                    uint32_t plo, ph, pc;
                    ukl_long_piece_at(s, e, off, cb, y * UKL_LONG_BLOCK, &plo, &ph, &pc);
                    ukl_long_merge_kept(arm, w, s, UKL_LONG_SUM(pc, false), block, plo);
                }
            } else {
                // State 0 through the blocks' maps, its stop an offset from its block's first byte (a record's
                // offsets would pass the stop's 26 bits).
                uint32_t v = w[0];
                for (uint32_t y = 1u; y < nb && (v >> 31) == 0u; y++) {
                    uint32_t ph, pc;
                    ukl_long_piece_at(s, e, off, cb, y * UKL_LONG_BLOCK, &base, &ph, &pc);
                    v = ukl_long_get(UKL_LONG_SUM(pc, false), v, block);
                }
                w[0] = v;
            }
        }
    }
    uint32_t t[6] = {0u, UKL_LONG_NONE, 0u, 0u, UKL_LONG_NONE, 0u};
    ukl_long_token(src, arm, s, e, base, w, t);
    return ukl_long_put_token(lx, mk, tokens, r, t);
}

// The next piece of worker `g` of `workers` (`*own` its next record of its own): first the records of a few pieces,
// its own from its place on (a claim of a record a worker, so many short ones never wait on each other), then the
// shared records' pieces, the records claimed in turn. Its record (`*k`) and piece, or none left (`UKL_LONG_NONE`).
UKL_INLINE uint32_t ukl_long_claim(UKL_GLOBAL uint32_t* h, uint32_t workers, UKL_PRIVATE uint32_t* own, UKL_PRIVATE uint32_t* k)
{
    uint32_t off = h[UKL_LONG_OFF], cb = h[UKL_LONG_CHUNK], count = h[UKL_LONG_COUNT], shared = h[UKL_LONG_SHARED];
    UKL_GLOBAL uint32_t* work = h + h[UKL_LONG_WORK];
    UKL_GLOBAL const uint32_t* list = h + h[UKL_LONG_LIST];
    for (;;) {
        uint32_t at = 0u;
        if (*own < count) {
            *k = *own;
        } else {
            at = ukl_atomic_poll(&h[UKL_LONG_CLAIM]);
            if (at >= shared)
                return UKL_LONG_NONE;
            *k = list[at];
        }
        UKL_GLOBAL uint32_t* wk = work + UKL_LONG_WORK_WORDS * *k;
        uint32_t np = ukl_long_pieces(wk[0], wk[1], off, cb);
        if (*own < count && np > UKL_LONG_ALONE) {
            *own += workers;
            continue;
        }
        uint32_t i = ukl_atomic_add(&wk[2], 1u);
        if (i < np)
            return i;
        if (*own < count)
            *own += workers;
        else
            ukl_atomic_max(&h[UKL_LONG_CLAIM], at + 1u);
    }
}

// Piece `i` of long record `k` begun: its record (`r`) and arm (`arm`), and whether it has a piece to walk. A token
// the token pass walks (its bytes short, white space after it) has none: its first piece's token alone, written where
// `writer`, its nodes added to `nodes`.
UKL_INLINE bool ukl_long_begin(UKL_GLOBAL const uint8_t* src, UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens,
                               UKL_GLOBAL uint32_t* h, uint32_t k, uint32_t i, bool writer, UKL_PRIVATE UklLong* r,
                               UKL_PRIVATE uint32_t* arm, UKL_PRIVATE uint32_t* nodes)
{
    if (!ukl_long_record(lx, mk, h, k, r))
        return false;
    uint32_t b = src[r->s];
    *arm = UKL_LONG_ARM(b);
    if (*arm != 0u)
        return true;
    if (i == 0u && writer) {
        uint32_t t[6] = {0u, UKL_LONG_NONE, 0u, 0u, UKL_LONG_NONE, 0u};
        UKL_LONG_SHORT(src, r->s, b, t);
        *nodes += ukl_long_put_token(lx, mk, tokens, r, t);
    }
    return false;
}

// The long pass of a file (its long records' state at `h`, in the tokens' part `tokens`; its source `src`, its pool
// `lx`, its masks `mk`), thread `j` of `threads` (lane `ln` of its SIMD group), in the host's form (`UKL_LONG_FORM`):
// - a thread a piece (0), where the file has more pieces than the pass has threads: each thread walks its piece;
// - a SIMD group a piece (1), where it has fewer: lane 0 claims, each lane walks a span of the piece's chunk
//   (`UKL_SIMD_WIDTH` of them, the region's state at its first byte by `ukl_long_region_at`, the check's from the
//   states the byte before allows), and the lanes' summaries are merged by shuffles into lane 0's, the piece's.
// Each record's token written by the thread that does its last piece. Its nodes, summed into the pool.
// The two forms are two loops: a thread's leaves its loop on its own, where its SIMD group's lanes reach no
// operation together; the group's piece is lane 0's, the same in every lane (the CPU's vector path holds a SIMD
// group's lanes to that, decision 0567 §3).
UKL_INLINE uint32_t ukl_long_run(UKL_GLOBAL const uint8_t* src, UklLexPool lx, UKL_GLOBAL const uint16_t* mk, UKL_GLOBAL uint32_t* tokens,
                                 UKL_GLOBAL uint32_t* h, uint32_t j, uint32_t threads, uint32_t ln __UKL_PARAMS)
{
    uint32_t big = h[UKL_LONG_L], off = h[UKL_LONG_OFF], cb = h[UKL_LONG_CHUNK], count = h[UKL_LONG_COUNT], nodes = 0u;
    if (big == 0u || count == 0u || count > h[UKL_LONG_ROOM])
        return 0u;
    bool group = h[UKL_LONG_FORM] != 0u;
    uint32_t workers = group ? threads / UKL_SIMD_WIDTH : threads, own = group ? j / UKL_SIMD_WIDTH : j;
    if (!group) {
        for (;;) {
            uint32_t k = 0u, i = ukl_long_claim(h, workers, &own, &k);
            if (i == UKL_LONG_NONE)
                break;
            UklLong r;
            uint32_t arm = 0u;
            if (!ukl_long_begin(src, lx, mk, tokens, h, k, i, true, &r, &arm, &nodes))
                continue;
            uint32_t lo, hi, c, w[UKL_LONG_SUM_WORDS];
            ukl_long_piece_at(r.s, r.e, off, cb, i, &lo, &hi, &c);
            if (arm == 1u)
                ukl_long_region_at(src, r.s, lo, hi, off, h, w);
            else
                ukl_long_check(src, r.s, lo, hi, w);
            nodes += ukl_long_finish(src, lx, mk, tokens, h, arm, &r, i, c, w);
        }
        return nodes;
    }
    for (;;) {
        uint32_t k = 0u, i = 0u;
        if (ln == 0u)
            i = ukl_long_claim(h, workers, &own, &k);
        i = ukl_sg_shuffle(i, 0u __UKL_ARGS);
        k = ukl_sg_shuffle(k, 0u __UKL_ARGS);
        if (i == UKL_LONG_NONE)
            break;
        UklLong r;
        uint32_t arm = 0u;
        if (!ukl_long_begin(src, lx, mk, tokens, h, k, i, ln == 0u, &r, &arm, &nodes))
            continue;
        uint32_t lo, hi, c, w[UKL_LONG_SUM_WORDS];
        ukl_long_piece_at(r.s, r.e, off, cb, i, &lo, &hi, &c);
        // The lane's span of the piece's chunk, within the piece; an empty one's summary none (`live` 0).
        uint32_t sp = cb / UKL_SIMD_WIDTH, slo = off + c * cb + ln * sp, shi = slo + sp;
        slo = slo > lo ? slo : lo;
        shi = shi < hi ? shi : hi;
        uint32_t live = slo < shi ? 1u : 0u, mylo = slo;
        for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
            w[x] = 0u;
        if (live != 0u) {
            if (arm == 1u)
                ukl_long_region_at(src, r.s, slo, shi, off, h, w);
            else
                ukl_long_check(src, r.s, slo, shi, w);
        }
        for (uint32_t d = 1u; d < UKL_SIMD_WIDTH; d <<= 1u) {
            uint32_t bw[UKL_LONG_SUM_WORDS];
            for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                bw[x] = ukl_sg_shuffle_down(w[x], d __UKL_ARGS);
            uint32_t blive = ukl_sg_shuffle_down(live, d __UKL_ARGS), blo = ukl_sg_shuffle_down(mylo, d __UKL_ARGS);
            if ((ln & (2u * d - 1u)) == 0u && blive != 0u) {
                if (live == 0u) {
                    for (uint32_t x = 0u; x < UKL_LONG_SUM_WORDS; x++)
                        w[x] = bw[x];
                    live = 1u;
                    mylo = blo;
                } else {
                    ukl_long_merge(arm, w, mylo, bw, blo);
                }
            }
        }
        if (ln == 0u)
            nodes += ukl_long_finish(src, lx, mk, tokens, h, arm, &r, i, c, w);
    }
    return nodes;
}
