// ukl/part1.h: what tier 2's Part 1 walks keep (decision 0726's four functions, version 4), for the grammar's walk a
// record at a time (`run_step`), which the printer prints over these after this is included; `<ukl/part1_run.h>` runs
// it, after the printed walk.
//
//   UklP1Recs  the records' starts, read from tier 1's masks (the masks' shape keeps no list): a cursor at the walk's
//              record, the one before and after it; the file's last record found from the end; past the last, the
//              file's length (the list's end).
//   UklP1Ret   the levels' places (`ret[depth]`), a stack of the levels' kinds from `base` (a place is a function of its
//              level's kind, `UKL_P1_CONT`): registers, then private memory past them.
//   UklP1      the walk's `Out`: its nodes, the last one's start, and its frame summary (d, m, n, last): the change in
//              the writer's frame depth, its low point, the children started at the low point and the last of them.
//              It keeps the token pass's answers (`known`): a token's nodes counted, not walked.
//
// The grammar's (the printer's, defined before this is included): `UKL_P1_PLACES`, the walk's places; `UKL_P1_ROOT`, the
// root's kind; `UKL_P1_KIND_BITS`, a kind's bits (a power of two); `UKL_P1_CONT(k)`, kind `k`'s return place;
// `UKL_P1_KIND_OF(v)`, the kind whose return place is `v`.

#pragma once
#include <ukl/brackets.h>
#include <ukl/step.h>
#include <ukl/token.h>

#define UKL_P1_NONE 4294967295u
// A lane block's bytes: the host's (`UKL_LANE_BITS`), else the file's.
#ifdef UKL_LANE_BITS
#define UKL_P1_LB(b) ((uint32_t)UKL_LANE_BITS)
#else
#define UKL_P1_LB(b) ((b)->lb)
#endif

// The records' starts: B's view of the file (its source, masks, lane blocks), the records' count, the cursor.
typedef struct UklP1Recs {
    UKL_PRIVATE const UklB* b;
    uint32_t count;
    // The cursor's record and its start, the starts of the records before and after it (`NONE`: not read yet), the
    // file's last record's (B's), and where the record after the cursor's starts at the earliest (past its token).
    uint32_t cur, pos, prev, next, last, skip;
    // The cursor's lane block: its index, its records' mask; its token-bearing records' mask and its first token's
    // rank among the file's (`NONE`: not read yet). The types, the token-bearing ones; the chunk whose first token
    // `tbase` is (`NONE`: none yet).
    uint32_t q, mq, bq, rq, nt, bears, tchunk, tbase;
} UklP1Recs;

// The cursor's rare reads are functions of their own (`UKL_ONCE`): each one's loop inlined at every read of a record
// gave the walk's step its loops' exits at each (the Apple G13 back end numbers a function's in 8 bits: decision 0672).
// They take values, never the cursor's or B's address: a struct whose address an out-of-line function takes lives in
// memory, and each of its fields' reads is then a load in the walk's chain (on CUDA, 21 local loads a record).

// The first record at or after lane block `q`'s byte `p` (of the file's `nw` blocks, its masks `mk`, `slots` words a
// block, its first at `off`), or the file's length `n`.
UKL_ONCE uint32_t ukl_p1_from(UKL_GLOBAL const uint16_t* mk, uint32_t slots, uint32_t nw, uint32_t off, uint32_t lb, uint32_t n, uint32_t q, uint32_t p)
{
    if (q >= nw)
        return n;
    uint32_t m = (uint32_t)mk[slots * q] & ~((1u << p) - 1u);
    while (m == 0u) {
        q++;
        if (q >= nw)
            return n;
        m = mk[slots * q];
    }
    return off + lb * q + ukl_ctz32(m);
}
// The first record at or after byte `from`: from the cursor's block's mask where it is there, else from the masks.
UKL_INLINE uint32_t ukl_p1_seek(UKL_PRIVATE const UklP1Recs* r, uint32_t from)
{
    UKL_PRIVATE const UklB* b = r->b;
    uint32_t rel = from - b->off, q = rel / UKL_P1_LB(b), p = rel % UKL_P1_LB(b);
    if (q == r->q) {
        uint32_t m = r->mq & ~((1u << p) - 1u);
        if (m != 0u)
            return b->off + UKL_P1_LB(b) * q + ukl_ctz32(m);
        q++;
        p = 0u;
    }
    return ukl_p1_from(b->mk, b->slots, b->nw, b->off, UKL_P1_LB(b), b->n, q, p);
}
// The cursor's block to the one holding byte `pos`: its records' mask.
UKL_INLINE void ukl_p1_load(UKL_PRIVATE UklP1Recs* r, uint32_t pos)
{
    UKL_PRIVATE const UklB* b = r->b;
    uint32_t q = (pos - b->off) / UKL_P1_LB(b);
    if (q == r->q || pos >= b->n)
        return;
    r->q = q;
    r->mq = b->mk[b->slots * q];
    r->bq = UKL_P1_NONE;
}

// The cursor at record `i`, its start `pos`.
UKL_INLINE void ukl_p1_recs(UKL_PRIVATE UklP1Recs* r, UKL_PRIVATE const UklB* b, uint32_t count, uint32_t i, uint32_t pos)
{
    UklBWords m = UKL_B_M(b);
    r->b = b;
    r->count = count;
    r->cur = i;
    r->pos = pos;
    r->prev = UKL_P1_NONE;
    r->next = UKL_P1_NONE;
    r->last = m[UKL_LEX_LAST] - 1u;
    r->skip = 0u;
    r->q = UKL_P1_NONE;
    r->nt = (m[7] >> 16) & 255u;
    r->bears = m[7] >> 24;
    r->tchunk = UKL_P1_NONE;
    ukl_p1_load(r, pos);
}

// The cursor to the next record; to record `i`.
UKL_INLINE void ukl_p1_step(UKL_PRIVATE UklP1Recs* r)
{
    r->prev = r->pos;
    r->pos = r->next != UKL_P1_NONE ? r->next : ukl_p1_seek(r, r->pos + 1u > r->skip ? r->pos + 1u : r->skip);
    r->next = UKL_P1_NONE;
    r->skip = 0u;
    r->cur++;
    ukl_p1_load(r, r->pos);
}

// Record `i`'s start (the walk reads the cursor's, the one before and after it, and the file's last).
UKL_INLINE uint32_t UklP1Recs_get(UKL_PRIVATE UklP1Recs* r, uint32_t i)
{
    UKL_PRIVATE const UklB* b = r->b;
    if (i >= r->count)
        return b->n;
    if (i + 1u == r->count)
        return r->last;
    // The walk reads forward a record at a time.
    while (r->cur < i)
        ukl_p1_step(r);
    if (i == r->cur)
        return r->pos;
    if (i + 1u == r->cur) {
        // By the ranks (`ukl_b_locate`): a scan back would cross a long token's blocks.
        if (r->prev == UKL_P1_NONE)
            r->prev = ukl_b_locate(b, i);
        return r->prev;
    }
    if (i == r->cur + 1u) {
        if (r->next == UKL_P1_NONE)
            r->next = ukl_p1_seek(r, r->pos + 1u > r->skip ? r->pos + 1u : r->skip);
        return r->next;
    }
    return b->n;
}

// Tier 1's records, as the walk's `lx`: the cursor, the count, the file's length.
typedef struct UklP1Lx {
    UKL_PRIVATE UklP1Recs* starts;
    uint32_t count;
    uint32_t len;
} UklP1Lx;

// The levels' places from `base`: a level's kind each (`UKL_P1_KIND_BITS`), the first `UKL_P1_REG` in registers.
#define UKL_P1_REG (128u / UKL_P1_KIND_BITS)
#define UKL_P1_RET_MEM (UKL_B_SPAN_MAX * UKL_P1_KIND_BITS > 128u ? (UKL_B_SPAN_MAX * UKL_P1_KIND_BITS - 128u + 31u) / 32u : 1u)
typedef struct UklP1Ret {
    uint64_t lo, hi;
    uint32_t base;
    uint32_t mem[UKL_P1_RET_MEM];
} UklP1Ret;

UKL_INLINE void UklP1Ret_set(UKL_PRIVATE UklP1Ret* r, uint32_t depth, uint32_t v)
{
    const uint32_t kb = UKL_P1_KIND_BITS, mask = (1u << kb) - 1u;
    uint32_t k = depth - r->base, kind = UKL_P1_KIND_OF(v);
    if (k < UKL_P1_REG) {
        uint32_t bit = k * kb;
        if (bit < 64u)
            r->lo = (r->lo & ~((uint64_t)mask << bit)) | ((uint64_t)kind << bit);
        else
            r->hi = (r->hi & ~((uint64_t)mask << (bit - 64u))) | ((uint64_t)kind << (bit - 64u));
        return;
    }
    uint32_t bit = (k - UKL_P1_REG) * kb;
    if ((bit >> 5) < UKL_P1_RET_MEM)
        r->mem[bit >> 5] = (r->mem[bit >> 5] & ~(mask << (bit & 31u))) | (kind << (bit & 31u));
}
UKL_INLINE uint32_t UklP1Ret_get(UKL_PRIVATE UklP1Ret* r, uint32_t depth)
{
    const uint32_t kb = UKL_P1_KIND_BITS, mask = (1u << kb) - 1u;
    uint32_t k = depth - r->base, kind;
    if (k < UKL_P1_REG) {
        uint32_t bit = k * kb;
        kind = (uint32_t)((bit < 64u ? r->lo >> bit : r->hi >> (bit - 64u)) & mask);
    } else {
        uint32_t bit = (k - UKL_P1_REG) * kb;
        kind = (bit >> 5) < UKL_P1_RET_MEM ? (r->mem[bit >> 5] >> (bit & 31u)) & mask : UKL_P1_ROOT;
    }
    return UKL_P1_CONT(kind);
}

// The walk's `Out`: the nodes started, the last one's start; the writer's frame depth `fd` from the start, its low point
// `fm`, the children started at it `fn_` and the last of them `flast` (a node's number from the start, `NONE`: none).
// The token pass's answers: the dense tokens (`tokens`, their room), the file's pool.
typedef struct UklP1 {
    uint32_t nodes, last_start;
    int32_t fd, fm;
    uint32_t fn_, flast;
    UKL_PRIVATE const UklB* b;
    UKL_GLOBAL const uint32_t* tokens;
    uint32_t room;
} UklP1;

UKL_INLINE void ukl_p1_out(UKL_PRIVATE UklP1* d, UKL_PRIVATE const UklB* b, UKL_GLOBAL const uint32_t* tokens)
{
    d->nodes = 0u;
    d->last_start = UKL_P1_NONE;
    d->fd = 0;
    d->fm = 0;
    d->fn_ = 0u;
    d->flast = UKL_P1_NONE;
    d->b = b;
    d->tokens = tokens;
    d->room = UKL_B_M(b)[UKL_LEX_ROOM];
}

// A node started at `start`: a child of the frame open (at the low point, counted there).
UKL_INLINE void ukl_p1_child(UKL_PRIVATE UklP1* d, uint32_t start)
{
    if (d->fd == d->fm) {
        d->fn_++;
        d->flast = d->nodes;
    }
    d->nodes++;
    d->last_start = start;
}
// Part 1 counts and writes no tape: the walk's own numbers (as the Rust pass 1's `Out::number`).
UKL_INLINE uint32_t UklP1_number(UKL_PRIVATE UklP1* d, uint32_t number) { (void)d; return number; }
UKL_INLINE void UklP1_open(UKL_PRIVATE UklP1* d, uint32_t number, uint64_t start)
{
    ukl_p1_child(d, (uint32_t)start);
    d->fd++;
}
UKL_INLINE void UklP1_leaf(UKL_PRIVATE UklP1* d, uint32_t number, uint64_t start, uint64_t end)
{
    ukl_p1_child(d, (uint32_t)start);
}
UKL_INLINE void UklP1_leaf_in(UKL_PRIVATE UklP1* d, uint32_t number, uint32_t child, uint64_t start, uint64_t cs, uint64_t ce, uint64_t end)
{
    ukl_p1_child(d, (uint32_t)start);
    d->nodes++;
    d->last_start = (uint32_t)cs;
}
UKL_INLINE void UklP1_close(UKL_PRIVATE UklP1* d, uint64_t end)
{
    d->fd--;
    if (d->fd < d->fm) {
        d->fm = d->fd;
        d->fn_ = 0u;
        d->flast = UKL_P1_NONE;
    }
}

// The cursor's block's tokens: its token-bearing records, its first token's rank (its chunk's first: its first span's
// words, BASES's, the token-bearing types' counts; its rank in the chunk).
UKL_ONCE uint32_t ukl_p1_tbase(UklBWords m, uint32_t ch, uint32_t nt, uint32_t bears)
{
    UklBWords sw = m + m[UKL_LEX_OS] + ch * UKL_SIMD_WIDTH * m[6];
    uint32_t cw = 0u;
    for (uint32_t t = 0u; t < nt; t++)
        if (((bears >> t) & 1u) != 0u)
            cw += sw[3u + t];
    return cw;
}
UKL_INLINE void ukl_p1_tokens(UKL_PRIVATE UklP1Recs* r)
{
    UKL_PRIVATE const UklB* b = r->b;
    uint32_t q = r->q, nt = r->nt, bm = 0u, ch = q / (UKL_SIMD_WIDTH * b->per);
    for (uint32_t t = 0u; t < nt; t++)
        if (((r->bears >> t) & 1u) != 0u)
            bm |= b->mk[b->slots * q + 1u + t];
    if (ch != r->tchunk) {
        r->tchunk = ch;
        r->tbase = ukl_p1_tbase(UKL_B_M(b), ch, nt, r->bears);
    }
    r->bq = bm;
    r->rq = r->tbase + b->mk[b->slots * q + nt + 4u];
}

// The place in the tokens of the token at the record starting at `pos` (the cursor's file's), else `UKL_P1_NONE`.
UKL_INLINE uint32_t ukl_p1_token_at(UKL_PRIVATE UklP1Recs* starts, uint32_t pos)
{
    UKL_PRIVATE const UklB* b = starts->b;
    if (pos >= b->n)
        return UKL_P1_NONE;
    // The record's block (the file's last record is read apart from the cursor's walk: its block loaded here; any
    // block's mask is the cursor's to seek in).
    ukl_p1_load(starts, pos);
    uint32_t q = starts->q, p = pos - b->off - UKL_P1_LB(b) * q;
    if (starts->bq == UKL_P1_NONE)
        ukl_p1_tokens(starts);
    uint32_t bm = starts->bq;
    if (((bm >> p) & 1u) == 0u)
        return UKL_P1_NONE;
    return starts->rq + ukl_popcount32(bm & ((1u << p) - 1u));
}

// The token pass's answer at the record starting at `pos` (the cursor's file's): 0 none, 1 a token (its nodes, its last
// node's start, its end), 2 refused (the byte, into `*end`).
UKL_INLINE uint32_t ukl_p1_token(UKL_PRIVATE UklP1Recs* starts, UKL_GLOBAL const uint32_t* tokens, uint32_t room, uint32_t pos, UKL_PRIVATE uint32_t* nodes,
                                 UKL_PRIVATE uint32_t* last, UKL_PRIVATE uint32_t* end)
{
    uint32_t k = ukl_p1_token_at(starts, pos);
    if (k == UKL_P1_NONE)
        return 0u;
    uint32_t w = tokens[k];
    uint32_t tag = w & 15u;
    if (tag == UKL_TOKEN_NONE)
        return 0u;
    if (tag == UKL_TOKEN_REFUSED) {
        *end = pos + (w >> 4);
        return 2u;
    }
    if (tag == UKL_TOKEN_LONG) {
        UKL_GLOBAL const uint32_t* t = tokens + room + UKL_TOKEN_LONG_WORDS * (w >> 4);
        if (t[6] != UKL_P1_NONE) {
            *end = t[6];
            return 2u;
        }
        *end = t[2];
        *nodes = t[4];
        *last = t[5];
    } else {
        *nodes = ((w >> 4) & 15u) == 0u ? 2u : (w >> 4) & 15u;
        *last = pos + ((w >> 8) & 255u);
        *end = pos + (w >> 16);
    }
    return 1u;
}

// Part 1's tokens are answered by `known` before their walk: none is left to `short`.
UKL_INLINE uint32_t UklP1_short(UKL_PRIVATE UklP1* d, UKL_PRIVATE UklP1Recs* starts, uint32_t i, UKL_PRIVATE uint32_t* te, UKL_PRIVATE uint32_t* tn) { return 0u; }

// The token pass's answer at record `*ip` (the walk's `known`): 0 none, 1 its token counted (its end into `*v`, the
// walk past it), 2 refused (its byte into `*v`).
UKL_INLINE uint32_t UklP1_known(UKL_PRIVATE UklP1* d, UKL_PRIVATE UklP1Recs* starts, UKL_PRIVATE uint32_t* ip, UKL_PRIVATE uint32_t* v)
{
    uint32_t i = *ip, pos = UklP1Recs_get(starts, i), nodes = 0u, last = 0u, end = 0u;
    uint32_t k = ukl_p1_token(starts, d->tokens, d->room, pos, &nodes, &last, &end);
    if (k == 0u)
        return 0u;
    *ip = i + 1u;
    *v = end;
    if (k == 2u)
        return 2u;
    if (nodes > 0u) {
        ukl_p1_child(d, pos);
        d->nodes += nodes - 1u;
        d->last_start = last;
    }
    // The next record starts past the token (its bytes hold none: the cursor reads from its end).
    starts->skip = end;
    return 1u;
}
