// ukl/delta/trace.h: a trace's state, read where its layers lie (`rerail_delta_core::layer` and `::trace`). A layer
// block holds three relations: its own rows, the partitions it changed (`parts(part, digest, added, gone, first,
// kills_at)`, sorted on the partition) and its kills by partition (`gone(part, id)`). Each layer continues the one
// below, found by its block id in the launch's table. A row is live when no layer above its own kills it.
//
// Rows are read by the relation reads written once in CLIF (`<ukl/reads/relation.h>`, decision 0310). Only the Open
// encoding is read here (`Shape::run`'s, every executor trace's): a layer's encoded rows have no reads here yet.
//
// A chain's newest members may be deltas (AD-004): δ runs blocks as their writers left them, each naming the member
// below it (its reference table's first entry), above every layer. A delta's ids continue the member below it, pair
// `k` its id `start + k`. Pair `k` is a row when it is its value's first and its value's net is positive; a delta
// kills a row below it whose value's net in it is negative (`<ukl/delta/runs.h>`'s value index). Nothing in a delta is
// sorted: a probe scans it, and a fold (merge) makes the deltas a layer when they are due.
#pragma once
#include <ukl/delta/op.h>
#include <ukl/delta/runs.h>
#include <ukl/reads/relation.h>

// A layer, read in place: its three relations, its shape's order columns, its own ids `start..end`, the block below
// (NONE: none), its arity and its partition column (NONE: none); its own rows' encoded form (`enc`, 0: its relation's
// rows) and its encoding (AD-005 step 4).
typedef struct Layer {
    CBlk rows, parts, gone, order, enc;
    uint32_t encoding;
    uint32_t start, end, below, arity, pcol;
    // A delta (AD-004): `rows` is its runs block; `parts` and `gone` are unread.
    bool delta;
    // Where its reads are counted (`delta_work`; 0: nowhere): a value, and each step of a kill search, as the twins'.
    CLIF_BLOCK_SPACE uint32_t* work;
} Layer;

#include <ukl/delta/packed.h>

// Relation `rel`'s own row `id` in column `c`.
UKL_INLINE int64_t rel_get(CBlk rel, uint32_t id, uint32_t c) { return (int64_t)clif_rel_get(rel, 0u, id, c, 0u); }
UKL_INLINE uint32_t rel_start(CBlk rel) { return U32(rel, REL_BASE_ROWS_AT); }
UKL_INLINE uint32_t rel_end(CBlk rel) { return rel_start(rel) + clif_rel_len(rel, 0u); }

// Whether block `b` is a delta: a runs block on a chain.
UKL_INLINE bool is_delta(CBlk b) { return U32(b, RUNS_MAGIC_AT) == RUNS_MAGIC; }

// The first id past layer block `b`'s own rows: its encoded form's count when it has one (`OwnRows::n`: its relation
// may hold none), else its relation's.
UKL_INLINE uint32_t layer_end(CBlk b) {
    CBlk rows = b + U64(b, LAYER_ROWS_AT);
    uint32_t encoding = U32(b, LAYER_SHAPE_AT + SHAPE_ENCODING_AT);
    if (encoding == ENC_OPEN || U64(b, LAYER_ENC_AT) == 0u) return rel_end(rows);
    return rel_start(rows) + U32(b + U64(b, LAYER_ENC_AT), encoding == ENC_RANGED ? RANGED_N_AT : PACKED_N_AT);
}

// A delta's member below: its reference table's first entry (NONE: none).
UKL_INLINE uint32_t delta_below(CBlk b) { return U32(b, REFS_AT) == REFS_MAGIC && U32(b, REFS_AT + 4u) > 0u ? U32(b, REFS_AT + 8u) : NONE; }

// The first id of a delta whose member below is `below`: the ids below it, the deltas between it and the newest layer
// (each its pairs) and that layer's.
UKL_INLINE uint32_t delta_start(DT t, uint32_t below) {
    uint32_t s = 0u, k = below;
    for (uint32_t step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        CBlk b = blk(t, k);
        if (!is_delta(b)) return s + layer_end(b);
        s += runs_len(b);
        k = delta_below(b);
    }
    return s;
}

// The member in block `id`: a layer, or a delta.
UKL_INLINE Layer layer_of(DT t, uint32_t id) {
    CBlk b = blk(t, id);
    Layer l;
    l.work = delta_work(t);
    if (is_delta(b)) {
        l.delta = true;
        l.rows = b;
        l.parts = b;
        l.gone = b;
        l.below = delta_below(b);
        l.start = delta_start(t, l.below);
        l.end = l.start + runs_len(b);
        l.arity = U32(b, RUNS_SHAPE_AT + SHAPE_ARITY_AT);
        l.pcol = U32(b, RUNS_SHAPE_AT + SHAPE_PARTITION_AT);
        l.order = b + RUNS_SHAPE_AT + SHAPE_ORDER_AT;
        l.enc = (CBlk)0;
        l.encoding = ENC_OPEN;
        return l;
    }
    l.delta = false;
    l.rows = b + U64(b, LAYER_ROWS_AT);
    l.parts = b + U64(b, LAYER_PARTS_AT);
    l.gone = b + U64(b, LAYER_GONE_AT);
    l.start = rel_start(l.rows);
    l.encoding = U32(b, LAYER_SHAPE_AT + SHAPE_ENCODING_AT);
    l.enc = l.encoding != ENC_OPEN && U64(b, LAYER_ENC_AT) != 0u ? b + U64(b, LAYER_ENC_AT) : (CBlk)0;
    l.end = layer_end(b);
    l.below = (U32(l.rows, REL_FLAGS_AT) & REL_FAR_BASE) != 0u ? U32(l.rows, REL_BASE_BLOCK_AT) : NONE;
    l.arity = U32(b, LAYER_SHAPE_AT + SHAPE_ARITY_AT);
    l.pcol = U32(b, LAYER_SHAPE_AT + SHAPE_PARTITION_AT);
    l.order = b + LAYER_SHAPE_AT + SHAPE_ORDER_AT;
    return l;
}

// Own row `id`'s value in column `c`.
UKL_SHARED int64_t layer_get(Layer l, uint32_t id, uint32_t c) {
    delta_touch(l.work, 1u);
    if (l.delta) return runs_get(l.rows, id - l.start, c);
    if (l.enc == (CBlk)0) return rel_get(l.rows, id, c);
    return l.encoding == ENC_RANGED ? ranged_get(l.enc, id - l.start, c) : packed_get(l.enc, id - l.start, c);
}

// Whether own id `id` is a row of its member: every layer's; a delta's pair, when it is its value's first and its
// value's net is positive.
UKL_INLINE bool own_alive(Layer l, uint32_t id) {
    if (!l.delta) return true;
    uint32_t k = id - l.start;
    return runs_first(l.rows, k) && runs_net(l.rows, k) > 0;
}

// The net of own row `id` of `own`'s value in delta `d`: 0 when no pair of `d` holds it.
UKL_INLINE int32_t delta_net_of(Layer d, Layer own, uint32_t id) {
    uint64_t h = KEY_SEED;
    for (uint32_t c = 0u; c < own.arity; c++) h = clif_rel_key_mix((CLIF_BLOCK_SPACE const uint8_t*)0, 0u, h, (uint64_t)layer_get(own, id, c));
    h = clif_rel_key_mix((CLIF_BLOCK_SPACE const uint8_t*)0, 0u, h, 0x5eedu);
    UKL_GLOBAL uint32_t* keys = runs_keys(d.rows);
    uint32_t mask = U32(d.rows, RUNS_MASK_AT);
#if !RERAIL_TRUST_MAPPED
    uint64_t limit = (uint64_t)mask + 1ull;
    for (uint64_t step = 0ull, s = (uint32_t)h & mask; step < limit; step++, s = (s + 1u) & mask) {
#else
    for (uint32_t s = (uint32_t)h & mask;; s = (s + 1u) & mask) {
#endif
        uint32_t key = ukl_atomic_load(keys + (uint32_t)s);
        if (key == 0u) return 0;
        bool same = true;
        for (uint32_t c = 0u; c < own.arity && same; c++) same = runs_get(d.rows, key - 1u, c) == layer_get(own, id, c);
        if (same) return runs_net_at(d.rows, (uint32_t)s);
    }
#if !RERAIL_TRUST_MAPPED
    return 0;
#endif
}

// Partition `p`'s entry in the layer's `parts`, or NONE when the layer did not change it.
UKL_INLINE uint32_t layer_part(Layer l, int64_t p) {
    uint32_t lo = rel_start(l.parts), hi = rel_end(l.parts), end = hi;
    while (lo < hi) {
        uint32_t m = lo + ((hi - lo) >> 1);
        if (rel_get(l.parts, m, 0u) < p) lo = m + 1u; else hi = m;
    }
    return lo < end && rel_get(l.parts, lo, 0u) == p ? lo : NONE;
}

// Partition `p`'s own rows: every own row when the trace has no partition, and every pair of a delta (whose rows lie
// in no order: its reader takes those of the partition).
UKL_INLINE Span layer_part_rows(Layer l, int64_t p) {
    Span s = {l.start, l.end};
    if (l.pcol == NONE || l.delta) return s;
    uint32_t e = layer_part(l, p);
    if (e == NONE) { s.hi = s.lo; return s; }
    uint64_t lo64 = (uint64_t)l.start + (uint64_t)(uint32_t)rel_get(l.parts, e, 4u);
    uint64_t hi64 = lo64 + (uint64_t)(uint32_t)rel_get(l.parts, e, 2u);
#if !RERAIL_TRUST_MAPPED
    if (lo64 > (uint64_t)l.end) lo64 = (uint64_t)l.end;
    if (hi64 > (uint64_t)l.end) hi64 = (uint64_t)l.end;
#endif
    s.lo = (uint32_t)lo64;
    s.hi = (uint32_t)hi64;
    return s;
}

// Whether the layer kills row `id` of partition `p`: a search of the partition's kills, ascending.
UKL_INLINE bool layer_kills(Layer l, int64_t p, uint32_t id) {
    uint32_t e = layer_part(l, p);
    if (e == NONE) return false;
    uint32_t g_start = rel_start(l.gone), g_end = rel_end(l.gone);
    uint64_t at64 = (uint64_t)g_start + (uint64_t)(uint32_t)rel_get(l.parts, e, 5u);
    uint64_t hi64 = at64 + (uint64_t)(uint32_t)rel_get(l.parts, e, 3u);
#if !RERAIL_TRUST_MAPPED
    if (at64 > (uint64_t)g_end || hi64 > (uint64_t)g_end) return false;
#endif
    uint32_t lo = (uint32_t)at64, hi = (uint32_t)hi64, end = hi;
    while (lo < hi) {
        uint32_t m = lo + ((hi - lo) >> 1);
        delta_touch(l.work, 1u);
        if ((uint32_t)rel_get(l.gone, m, 1u) < id) lo = m + 1u; else hi = m;
    }
    return lo < end && (uint32_t)rel_get(l.gone, lo, 1u) == id;
}

// Whether member `a`, above `own`, kills `own`'s row `id` of partition `p`: a layer by its kills, a delta by its
// value's net.
UKL_INLINE bool member_kills(Layer a, Layer own, int64_t p, uint32_t id) {
    return a.delta ? delta_net_of(a, own, id) < 0 : layer_kills(a, p, id);
}

// The state at layer `head`: its layers, newest first, into `ls` (at most MAX_LAYERS, as its state was checked when
// made); how many.
UKL_INLINE uint32_t state_layers(DT t, uint32_t head, UKL_PRIVATE Layer* ls) {
    uint32_t n = 0;
    for (uint32_t k = head; k != NONE && n < MAX_LAYERS; k = ls[n - 1u].below) ls[n++] = layer_of(t, k);
    return n;
}

// Whether row `id` of partition `p`, an own row of layer `k` of `ls`, is not a row of its member or is killed by a
// member above it.
UKL_INLINE bool killed_above(UKL_PRIVATE const Layer* ls, uint32_t k, int64_t p, uint32_t id) {
    if (!own_alive(ls[k], id)) return true;
    for (uint32_t j = 0u; j < k; j++)
        if (member_kills(ls[j], ls[k], p, id)) return true;
    return false;
}

// Whether own row `ia` of `a` comes before own row `ib` of `b` in the canonical order: by the shape's order columns.
UKL_INLINE bool row_before(Layer a, uint32_t ia, Layer b, uint32_t ib) {
    for (uint32_t k = 0u; k < a.arity; k++) {
        uint32_t c = a.order[k];
        int64_t x = layer_get(a, ia, c), y = layer_get(b, ib, c);
        if (x != y) return x < y;
    }
    return false;
}

// A state by its head alone (NONE: the empty state), each read a walk down its layers: what a kernel reads a row of
// one by, where order does not matter.

// The first id past the state's.
UKL_INLINE uint32_t state_end(DT t, uint32_t head) { return head == NONE ? 0u : layer_of(t, head).end; }

// The layer that holds own row `id`: its block, or NONE.
UKL_INLINE uint32_t state_owner(DT t, uint32_t head, uint32_t id) {
    for (uint32_t k = head, step = 0u; k != NONE && step < MAX_LAYERS; step++) {
        Layer l = layer_of(t, k);
        if (id >= l.start) return id < l.end ? k : NONE;
        k = l.below;
    }
    return NONE;
}

// Own row `id`'s partition: its value in the partition column (0 when the trace has none).
UKL_INLINE int64_t layer_part_of(Layer l, uint32_t id) { return l.pcol == NONE ? 0 : layer_get(l, id, l.pcol); }

// Row `id` in column `c`, of a row the state holds.
UKL_SHARED int64_t state_get(DT t, uint32_t head, uint32_t id, uint32_t c) {
    return layer_get(layer_of(t, state_owner(t, head, id)), id, c);
}

// Whether own row `id` of layer `l` (in block `own`) is live in the state at `head`: a row of its member, killed by
// no member above it.
UKL_INLINE bool own_live(DT t, uint32_t head, uint32_t own, Layer l, uint32_t id) {
    if (!own_alive(l, id)) return false;
    int64_t p = layer_part_of(l, id);
    for (uint32_t k = head, step = 0u; k != own && k != NONE && step < MAX_LAYERS; step++) {
        Layer a = layer_of(t, k);
        if (member_kills(a, l, p, id)) return false;
        k = a.below;
    }
    return true;
}

// Whether row `id` is live: an own row of a member, killed by no member above it.
UKL_LARGE bool state_live(DT t, uint32_t head, uint32_t id) {
    uint32_t own = state_owner(t, head, id);
    return own != NONE && own_live(t, head, own, layer_of(t, own), id);
}

// The layer's rows' index entry `x`, and the entries there are: its relation's directory (none for a delta).
UKL_INLINE CBlk layer_entry(Layer l, uint32_t x) { return l.rows + span_at(l.rows, REL_INDEXES_AT, 8u) + x * INDEX_BYTES; }
UKL_INLINE uint32_t layer_entries(Layer l) { return l.delta ? 0u : U32(l.rows, REL_NINDEX_AT); }
UKL_INLINE uint32_t entry_col(CBlk ix, uint32_t t) { return *(CLIF_BLOCK_SPACE const uint16_t*)(ix + INDEX_KEY_AT + 2u * t); }

// A probe of the state at `head` for the live rows whose key's `n` columns (at most `MAX_COLS`; none: every row)
// hold its values, as `trace::ProbeIter` reads them: each member in turn, newest first, by its indexes.
// A delta by its key index on the key's first column (`runs::key_cols`), else its pairs. A layer by the first that
// serves the key: the canonical order when the key is its first columns (a range by binary search); an `Order` whose
// key begins with the key's columns (`order::find`: its fences, then its prints; `Layer::order_range`); a packed
// layer's permutation index on the key's one column (`Layer::perm_range`); a hashed index
// on exactly the key's columns (its bucket); the canonical order's range on the key's columns it begins with; else
// its rows; none of a layer whose Bloom filter on the key's columns rules the key out. Every candidate is checked
// against the whole key. `probe_next` gives each match once, NONE past the last.
#define PROBE_RANGE 0u
#define PROBE_BUCKET 1u
#define PROBE_ROWS 2u
#define PROBE_KEYED 3u
#define PROBE_LISTED 4u
#define PROBE_PERM 5u
// The key lies where it was given, in no private array: its columns 4 bits each in one word, its values in the row
// they were taken from (row `gk` of runs `g`, its column `from`'s field), in a block's words (`flat`: the byte of the
// first, a column's value 8 bytes on), or one value or two (`v`, `v1`). With the
// key as private arrays of `MAX_COLS` (16) entries, indexed by its loops, the M5's Metal back end died compiling
// `replace_rows` and `anti_rows` (XPC_ERROR_CONNECTION_INTERRUPTED), as the M3's miscompiles private arrays (decision
// 0540).
typedef struct Probe {
    DT t;
    CBlk g;
    Layer l;
    int64_t v, v1;
    uint64_t cols, from;
    uint32_t gk, flat;
    // `ranged`: the key's columns a `PROBE_RANGE` lies in (past them, the range ends); `ids`: a `PROBE_LISTED`'s
    // order's ids, in its layer's rows, or a `PROBE_PERM`'s positions (`PIndex::perm`), in its encoded form; `x`: a
    // bucket's entry.
    uint32_t n, head, own, next, kind, x, i, end, ranged, ids, depth;
    // A delta's key index: where its places' nexts lie (`PROBE_KEYED`: `i` its next place plus one).
    uint64_t kn;
    // A column and an inclusive range a layer's run is narrowed to (`probe_within`; NONE: none).
    uint32_t lc;
    int64_t lo, hi;
} Probe;

UKL_INLINE Probe probe_none(DT t, uint32_t head) {
    Probe p;
    p.t = t;
    p.head = head;
    p.own = NONE;
    p.next = head;
    p.n = 0u;
    p.kind = PROBE_ROWS;
    p.x = NONE;
    p.i = 0u;
    p.end = 0u;
    p.ranged = 0u;
    p.ids = 0u;
    p.depth = MAX_LAYERS;
    p.kn = 0u;
    p.lc = NONE;
    p.lo = 0;
    p.hi = 0;
    p.g = (CBlk)0;
    p.gk = 0u;
    p.flat = NONE;
    p.v = 0;
    p.v1 = 0;
    p.cols = 0u;
    p.from = 0u;
    return p;
}

// The probe's key's column `j`, and its value.
UKL_INLINE uint32_t probe_col(UKL_PRIVATE const Probe* p, uint32_t j) { return (uint32_t)(p->cols >> (4u * j)) & (MAX_COLS - 1u); }
UKL_INLINE int64_t probe_val(UKL_PRIVATE const Probe* p, uint32_t j) {
    if (p->g == (CBlk)0) return j == 0u ? p->v : p->v1;
    if (p->flat != NONE) return I64(p->g, p->flat + 8u * j);
    return runs_get(p->g, p->gk, (uint32_t)(p->from >> (4u * j)) & (MAX_COLS - 1u));
}

// A probe of column `c` for `v`.
UKL_INLINE Probe probe_of(DT t, uint32_t head, uint32_t c, int64_t v) {
    Probe p = probe_none(t, head);
    p.n = 1u;
    p.cols = (uint64_t)c;
    p.v = v;
    return p;
}

// A probe of columns `c0` and `c1` for `v0` and `v1` (`chains`' rows of a rule, of a term: a range of the canonical
// order when they are its first columns).
UKL_INLINE Probe probe_of2(DT t, uint32_t head, uint32_t c0, int64_t v0, uint32_t c1, int64_t v1) {
    Probe p = probe_none(t, head);
    p.n = 2u;
    p.cols = (uint64_t)c0 | (uint64_t)c1 << 4u;
    p.v = v0;
    p.v1 = v1;
    return p;
}

// A probe of the key row `gk` of runs `g` holds in its `n` columns `cols` (4 bits a column).
UKL_INLINE Probe probe_of_cols(DT t, uint32_t head, CBlk g, uint32_t gk, uint64_t cols, uint32_t n) {
    Probe p = probe_none(t, head);
    p.n = n;
    p.g = g;
    p.gk = gk;
    p.cols = cols;
    p.from = cols;
    return p;
}

// A probe of the state's first `n` columns for the `n` values at byte `at` of block `g`, 8 bytes each: the whole key,
// however many columns (a head's row, its set entry's: the canonical order's range).
UKL_INLINE Probe probe_of_words(DT t, uint32_t head, CBlk g, uint32_t at, uint32_t n) {
    Probe p = probe_none(t, head);
    p.n = n;
    p.g = g;
    p.flat = at;
    for (uint32_t j = 0u; j < n; j++) p.cols |= (uint64_t)j << (4u * j);
    return p;
}

// A probe of the key the first `keyn` columns of row `gk` of runs `g` hold (none: every row).
UKL_INLINE Probe probe_of_key(DT t, uint32_t head, CBlk g, uint32_t gk, uint32_t keyn) {
    uint64_t cols = 0u;
    for (uint32_t j = 0u; j < keyn; j++) cols |= (uint64_t)j << (4u * j);
    return probe_of_cols(t, head, g, gk, cols, keyn);
}

// Row `id` of `l` against the probe's key on its first `m` columns: negative before it, 0 at it, positive past it.
UKL_INLINE int32_t probe_cmp(UKL_PRIVATE const Probe* p, Layer l, uint32_t id, uint32_t m) {
    for (uint32_t j = 0u; j < m; j++) {
        int64_t a = layer_get(l, id, probe_col(p, j)), b = probe_val(p, j);
        if (a != b) return a < b ? -1 : 1;
    }
    return 0;
}

// An order's id at position `i`, and its position compared on the key's first `m` columns.
UKL_INLINE uint32_t probe_id(UKL_PRIVATE const Probe* p, uint32_t i) { return U32(p->l.rows, p->ids + 4u * i); }
UKL_INLINE int32_t probe_cmp_at(UKL_PRIVATE const Probe* p, uint32_t i, uint32_t m) { return probe_cmp(p, p->l, probe_id(p, i), m); }

// The order at entry `ix` of the probe's layer: the positions whose rows hold the key (`order::find`): the span its
// fences give the key's lead (all of it, with none), then within it the span of the key's print among its prints
// when the key is its whole key (`print_span`), else a bisection.
UKL_INLINE void probe_order(UKL_PRIVATE Probe* p, CBlk ix) {
    CBlk r = p->l.rows;
    uint32_t base = (uint32_t)(ix - r), n = span_len(r, base + INDEX_ROWS_AT), nf = span_len(r, base + INDEX_FENCES_AT);
    p->ids = span_at(r, base + INDEX_ROWS_AT, 4u);
    uint32_t lo = 0u, hi = n;
    if (nf != 0u) {
        uint32_t fa = span_at(r, base + INDEX_FENCES_AT, 8u), a = 0u, b;
        while (a < nf && I64(r, fa + 8u * a) < probe_val(p, 0u)) a++;
        b = a;
        while (b < nf && I64(r, fa + 8u * b) == probe_val(p, 0u)) b++;
        uint64_t lo64 = (uint64_t)(a > 0u ? a - 1u : 0u) * (uint64_t)ORDER_FENCE;
        uint64_t hi64 = (uint64_t)b * (uint64_t)ORDER_FENCE;
        lo = lo64 < (uint64_t)n ? (uint32_t)lo64 : n;
        hi = hi64 < (uint64_t)n ? (uint32_t)hi64 : n;
    }
    uint32_t printed = U32(ix, INDEX_NCOLS_AT), np = span_len(r, base + INDEX_PRINTS_AT);
    if (np != 0u && hi <= np && p->n >= printed) {
        uint64_t h = ORDER_PRINT_SEED;
        for (uint32_t t = 0u; t < printed; t++) h = (h ^ (uint64_t)probe_val(p, t)) * ORDER_PRINT_MUL;
        uint32_t pa = span_at(r, base + INDEX_PRINTS_AT, 1u), pr = (uint32_t)(h >> 56), s = hi;
        for (uint32_t q = lo; q < hi; q++)
            if (r[pa + q] == pr && probe_cmp_at(p, q, printed) == 0) { s = q; break; }
        uint32_t e = s;
        if (s < hi) {
            e = s + 1u;
            while (e < hi && r[pa + e] == pr) e++;
            while (e > s + 1u && probe_cmp_at(p, e - 1u, printed) != 0) e--;
        }
        p->i = s;
        p->end = e;
        return;
    }
    while (lo < hi) {
        uint32_t m = lo + ((hi - lo) >> 1);
        if (probe_cmp_at(p, m, p->n) < 0) lo = m + 1u; else hi = m;
    }
    uint32_t e = lo;
    while (e < n && probe_cmp_at(p, e, p->n) == 0) e++;
    p->i = lo;
    p->end = e;
}

// The probe narrowed to `lo..=hi` on column `lc` (a removal check's level cap, 0364, `MIN..=` the level; a range
// probe's comparison, R14; `State::matching_within`): a layer whose canonical order, or an order, sorts the key's rows
// by `lc` next gives those in the range alone, O(log + the rows in it) (the joins design pass's §4.8: a comparison on an
// indexed column narrows the run). Its other members' rows outside it are still given: the reader's test drops them.
UKL_INLINE void probe_within(UKL_PRIVATE Probe* p, uint32_t lc, int64_t lo, int64_t hi) {
    p->lc = lc;
    p->lo = lo;
    p->hi = hi;
}

// Whether row `id` of layer `l` lies outside the probe's range: none of the probe's key, as a layer that narrows to the
// range never gives it (`ProbeIter`'s twin: a scan's row walked, a key bucket's read alone; a delta's bound past it).
UKL_INLINE bool probe_outside(UKL_PRIVATE const Probe* p, Layer l, uint32_t id) {
    if (p->lc == NONE) return false;
    int64_t v = layer_get(l, id, p->lc);
    return v < p->lo || v > p->hi;
}

// The narrowed run of layer `l` (`Layer::range_prefix_range`, then `Layer::range_order_range`): `p->kind`, `p->i` and
// `p->end` set, and true; false when no order of it sorts the key's rows by the probe's `lc` next.
UKL_LARGE bool probe_open_within(UKL_PRIVATE Probe* p, Layer l) {
    if (p->lc == NONE) return false;
    uint32_t n = p->n;
    // The canonical order: the key's range, by two bisections, then cut where `lc` reaches `lo` and where it passes `hi`.
    uint32_t m = 0u;
    while (m < n && m < l.arity && l.order[m] == probe_col(p, m)) m++;
    if (m == n && n < l.arity && l.order[n] == p->lc) {
        uint32_t lo = l.start, hi = l.end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (probe_cmp(p, l, mid, n) < 0) lo = mid + 1u; else hi = mid;
        }
        uint32_t first = lo;
        hi = l.end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (probe_cmp(p, l, mid, n) <= 0) lo = mid + 1u; else hi = mid;
        }
        uint32_t end = lo;
        lo = first;
        hi = end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (layer_get(l, mid, p->lc) < p->lo) lo = mid + 1u; else hi = mid;
        }
        uint32_t from = lo;
        hi = end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (layer_get(l, mid, p->lc) <= p->hi) lo = mid + 1u; else hi = mid;
        }
        p->kind = PROBE_RANGE;
        p->ranged = n;
        p->i = from;
        p->end = lo;
        return true;
    }
    // The first order whose key is the key's columns then `lc`: the key's run, then cut the same way.
    for (uint32_t x = 0u, ne = layer_entries(l); x < ne; x++) {
        CBlk ix = layer_entry(l, x);
        bool same = U32(ix, INDEX_ORDERED_AT) == INDEX_ORDER && U32(ix, INDEX_NCOLS_AT) > n && entry_col(ix, n) == p->lc;
        for (uint32_t t = 0u; t < n && same; t++) same = entry_col(ix, t) == probe_col(p, t);
        if (!same) continue;
        p->kind = PROBE_LISTED;
        if (n != 0u) {
            probe_order(p, ix);
        } else {
            CBlk r = l.rows;
            uint32_t base = (uint32_t)(ix - r);
            p->ids = span_at(r, base + INDEX_ROWS_AT, 4u);
            p->i = 0u;
            p->end = span_len(r, base + INDEX_ROWS_AT);
        }
        uint32_t lo = p->i, hi = p->end, end = p->end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (layer_get(l, probe_id(p, mid), p->lc) < p->lo) lo = mid + 1u; else hi = mid;
        }
        p->i = lo;
        hi = end;
        while (lo < hi) {
            uint32_t mid = lo + ((hi - lo) >> 1);
            if (layer_get(l, probe_id(p, mid), p->lc) <= p->hi) lo = mid + 1u; else hi = mid;
        }
        p->end = lo;
        return true;
    }
    return false;
}

// Whether layer `k`'s rows may hold the probe's key (`Layer::may_hold`): false only when a Bloom index on exactly the
// key's columns rules it out (`blocks::bloom`: the key's value, or its digest for several, hashed).
UKL_INLINE bool probe_may(UKL_PRIVATE const Probe* p, uint32_t k) {
    CBlk b = blk(p->t, k), sh = b + LAYER_SHAPE_AT;
    uint32_t nx = U32(sh, SHAPE_NIDX_AT);
#if !RERAIL_TRUST_MAPPED
    if (nx > MAX_IX) nx = MAX_IX;
#endif
    for (uint32_t x = 0u; x < nx; x++) {
        uint32_t at = SHAPE_INDEXES_AT + x * SHAPE_INDEX_BYTES, nk = U32(sh, at + 4u);
        uint64_t desc = U64(b, LAYER_BLOOMS_AT + 8u * x);
        bool same = (U32(sh, at) & IX_BLOOM) != 0u && nk == p->n && desc != 0u;
        for (uint32_t t = 0u; t < nk && same; t++) same = sh[at + 8u + t] == probe_col(p, t);
        if (!same) continue;
        int64_t key = probe_val(p, 0u);
        if (p->n > 1u) {
            uint64_t h = KEY_SEED;
            for (uint32_t t = 0u; t < p->n; t++) h = clif_rel_key_mix((CBlk)0, 0u, h, (uint64_t)probe_val(p, t));
            key = (int64_t)clif_rel_key_mix((CBlk)0, 0u, h, 0x5eedu);
        }
        if (clif_bloom_may(b, (uint32_t)desc, clif_bloom_hash((CBlk)0, 0u, (uint64_t)key)) == 0u) return false;
    }
    return true;
}

// The probe's layer `k` opened: its candidates.
UKL_LARGE void probe_open(UKL_PRIVATE Probe* p, uint32_t k) {
    Layer l = layer_of(p->t, k);
    p->l = l;
    p->own = k;
    p->next = l.below;
    p->i = l.start;
    p->end = l.end;
    p->kind = PROBE_ROWS;
    if (l.end == l.start || (p->n == 0u && p->lc == NONE)) return;
    if (l.delta) {
        if (p->n == 0u) return;
        // A delta's key index's bucket, on a key column (`runs::key_cols`), else its pairs.
        uint64_t kix = probe_col(p, 0u) < MAX_COLS ? U64(l.rows, RUNS_KIX_AT + 8u * probe_col(p, 0u)) : 0u;
        if (kix == 0u) return;
        uint32_t mask = U32(l.rows, RUNS_MASK_AT);
        p->kind = PROBE_KEYED;
        p->kn = delta_key_next_at(kix, mask);
        p->i = U32(l.rows, kix + 4ul * (uint64_t)delta_key_slot(probe_val(p, 0u), mask));
        // Bound `key_next` chain traversal to `cap` steps so a cyclic chain cannot hang a GPU thread.
        p->end = U32(l.rows, RUNS_CAP_AT);
        return;
    }
    if (p->n != 0u && !probe_may(p, k)) {
        p->end = p->i;
        return;
    }
    if (probe_open_within(p, l)) return;
    if (p->n == 0u) return;
    // The key's columns the canonical order begins with.
    uint32_t m = 0u;
    while (m < p->n && m < l.arity && l.order[m] == probe_col(p, m)) m++;
    // An order first, then a packed layer's permutation index on the key's one column, then a hashed index (each pass
    // in the directory's order).
    for (uint32_t pass = 0u; pass < 2u && m < p->n; pass++) {
        if (pass == 1u && p->n == 1u && l.enc != (CBlk)0 && l.encoding != ENC_RANGED) {
            CBlk ix = packed_perm(l.enc, probe_col(p, 0u));
            if (ix != (CBlk)0) {
                Span s = perm_span(ix, probe_val(p, 0u));
                p->kind = PROBE_PERM;
                p->ids = (uint32_t)(ix + PIX_PERM_AT - l.enc);
                p->i = s.lo;
                p->end = s.hi;
                return;
            }
        }
        for (uint32_t x = 0u, ne = layer_entries(l); x < ne; x++) {
            CBlk ix = layer_entry(l, x);
            uint32_t nk = U32(ix, INDEX_NCOLS_AT), ord = U32(ix, INDEX_ORDERED_AT);
            bool same = pass == 0u ? ord == INDEX_ORDER && nk >= p->n : ord == 0u && nk == p->n;
            for (uint32_t t = 0u; t < p->n && same; t++) same = entry_col(ix, t) == probe_col(p, t);
            if (!same) continue;
            if (pass == 0u) {
                p->kind = PROBE_LISTED;
                probe_order(p, ix);
                return;
            }
            uint64_t h = KEY_SEED;
            for (uint32_t t = 0u; t < p->n; t++) h = clif_rel_key_mix(l.rows, 0u, h, (uint64_t)probe_val(p, t));
            uint64_t g = clif_rel_group(l.rows, 0u, x, h);
            p->kind = PROBE_BUCKET;
            p->x = x;
            p->i = (uint32_t)(g >> 32);
            p->end = p->i + (uint32_t)g;
            return;
        }
    }
    if (m == 0u) return;
    // The range of the key's columns the order begins with, by its lower bound (as `Read::matching`).
    uint32_t lo = l.start, hi = l.end;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        if (probe_cmp(p, l, mid, m) < 0) lo = mid + 1u; else hi = mid;
    }
    p->kind = PROBE_RANGE;
    p->ranged = m;
    p->i = lo;
}

UKL_LARGE uint32_t probe_next(UKL_PRIVATE Probe* p) {
    for (;;) {
        while (p->kind == PROBE_KEYED && p->i != 0u) {
#if !RERAIL_TRUST_MAPPED
            if (p->end == 0u) { p->i = 0u; break; }
            p->end--;
#endif
            uint32_t k = p->i - 1u, id = p->l.start + k;
            p->i = U32(p->l.rows, p->kn + 4ul * (uint64_t)k);
            // Walked: each live row of the key (`Probe`'s twin: a version killed above is read, not walked). A key
            // bucket holds other keys too (its table's load, not the state's rows): its key's alone.
            if (probe_cmp(p, p->l, id, p->n) != 0 || probe_outside(p, p->l, id)) continue;
            if (own_live(p->t, p->head, p->own, p->l, id)) { delta_walk(p->l.work, 1u); return id; }
            // A version killed above, no fold has removed yet: the trace's log-structured work (`State::unfold`).
            delta_unfold(p->l.work, 1u);
        }
        while (p->kind != PROBE_KEYED && p->i < p->end) {
            uint32_t id = p->kind == PROBE_BUCKET ? clif_rel_group_row(p->l.rows, 0u, p->x, p->i)
                        : p->kind == PROBE_LISTED ? probe_id(p, p->i)
                        : p->kind == PROBE_PERM ? p->l.start + (uint32_t)ic_get(p->l.enc + p->ids, p->i)
                        : p->i;
            p->i++;
            if (id < p->l.start || id >= p->l.end) continue;
            if (p->kind == PROBE_RANGE && probe_cmp(p, p->l, id, p->ranged) != 0) {
                p->i = p->end;
                continue;
            }
            // Walked: each candidate not of the key (a scan's rows), and each live row of it.
            if (probe_cmp(p, p->l, id, p->n) != 0 || probe_outside(p, p->l, id)) { delta_walk(p->l.work, 1u); continue; }
            if (own_live(p->t, p->head, p->own, p->l, id)) { delta_walk(p->l.work, 1u); return id; }
            delta_unfold(p->l.work, 1u);
        }
        if (p->next == NONE) return NONE;
#if !RERAIL_TRUST_MAPPED
        if (p->depth == 0u) { p->next = NONE; return NONE; }
        p->depth--;
#endif
        probe_open(p, p->next);
    }
}

// An upper bound on the rows the probe gives, from its indexes alone (`State::matching_bound`, in its order of them; the
// joins design pass's F6: a count phase counts a run's length through the index and visits no row): each layer's
// candidates of the key, none where its Bloom index rules the key out: the range of the canonical order the whole key
// begins (two bisections), an order's, a packed layer's permutation's, a hashed index's group, or all its rows; a
// delta's key bucket's places of the key (its links followed and its keys compared, as a hash index's lookup), or all
// its pairs. Candidates not live are the bound's slack.
UKL_LARGE uint32_t probe_bound(UKL_PRIVATE Probe* p) {
    uint32_t total = 0u;
    for (uint32_t k = p->head, lstep = 0u; k != NONE && lstep < MAX_LAYERS; lstep++) {
        Layer l = layer_of(p->t, k);
        uint32_t id = k, len = l.end - l.start;
        k = l.below;
        p->l = l;
        if (len == 0u) continue;
        if (l.delta) {
            uint64_t kix = p->n != 0u ? U64(l.rows, RUNS_KIX_AT + 8u * probe_col(p, 0u)) : 0u;
            if (kix == 0u) { total += len; continue; }
            uint32_t mask = U32(l.rows, RUNS_MASK_AT), cap = U32(l.rows, RUNS_CAP_AT);
            uint64_t kn = delta_key_next_at(kix, mask);
            for (uint32_t y = U32(l.rows, kix + 4ul * (uint64_t)delta_key_slot(probe_val(p, 0u), mask)), ystep = 0u;
                 y != 0u && ystep < cap;
                 y = U32(l.rows, kn + 4ul * (uint64_t)(y - 1u)), ystep++)
                if (probe_cmp(p, l, l.start + y - 1u, p->n) == 0 && !probe_outside(p, l, l.start + y - 1u)) total++;
            continue;
        }
        if (p->n != 0u && !probe_may(p, id)) continue;
        if (probe_open_within(p, l)) { total += p->end - p->i; continue; }
        if (p->n == 0u) { total += len; continue; }
        uint32_t m = 0u;
        while (m < p->n && m < l.arity && l.order[m] == probe_col(p, m)) m++;
        if (m == p->n) {
            uint32_t lo = l.start, hi = l.end;
            while (lo < hi) {
                uint32_t mid = lo + ((hi - lo) >> 1);
                if (probe_cmp(p, l, mid, m) < 0) lo = mid + 1u; else hi = mid;
            }
            uint32_t first = lo;
            hi = l.end;
            while (lo < hi) {
                uint32_t mid = lo + ((hi - lo) >> 1);
                if (probe_cmp(p, l, mid, m) <= 0) lo = mid + 1u; else hi = mid;
            }
            total += lo - first;
            continue;
        }
        uint32_t got = NONE;
        for (uint32_t x = 0u, ne = layer_entries(l); x < ne && got == NONE; x++) {
            CBlk ix = layer_entry(l, x);
            bool same = U32(ix, INDEX_ORDERED_AT) == INDEX_ORDER && U32(ix, INDEX_NCOLS_AT) >= p->n;
            for (uint32_t t = 0u; t < p->n && same; t++) same = entry_col(ix, t) == probe_col(p, t);
            if (!same) continue;
            probe_order(p, ix);
            got = p->end - p->i;
        }
        if (got == NONE && p->n == 1u && l.enc != (CBlk)0 && l.encoding != ENC_RANGED) {
            CBlk ix = packed_perm(l.enc, probe_col(p, 0u));
            if (ix != (CBlk)0) {
                Span sp = perm_span(ix, probe_val(p, 0u));
                got = sp.hi - sp.lo;
            }
        }
        for (uint32_t x = 0u, ne = layer_entries(l); x < ne && got == NONE; x++) {
            CBlk ix = layer_entry(l, x);
            bool same = U32(ix, INDEX_ORDERED_AT) == 0u && U32(ix, INDEX_NCOLS_AT) == p->n;
            for (uint32_t t = 0u; t < p->n && same; t++) same = entry_col(ix, t) == probe_col(p, t);
            if (!same) continue;
            uint64_t h = KEY_SEED;
            for (uint32_t t = 0u; t < p->n; t++) h = clif_rel_key_mix(l.rows, 0u, h, (uint64_t)probe_val(p, t));
            got = (uint32_t)clif_rel_group(l.rows, 0u, x, h);
        }
        total += got == NONE ? len : got;
    }
    return total;
}

// The first live row whose column `c` is `v` in the probe's order, or NONE: the row a key is taken once at.
UKL_LARGE uint32_t state_first(DT t, uint32_t head, uint32_t c, int64_t v) {
    Probe p = probe_of(t, head, c, v);
    return probe_next(&p);
}
UKL_INLINE bool state_has(DT t, uint32_t head, uint32_t c, int64_t v) { return state_first(t, head, c, v) != NONE; }

// A member's candidates for a change past a state below it (`semi_change`'s): a layer's kills, a delta's pairs.
UKL_INLINE uint32_t member_kills_n(Layer l) { return l.delta ? l.end - l.start : rel_end(l.gone) - rel_start(l.gone); }

// The id member `l` kills as its candidate `i`, or NONE: a layer's `i`th kill; for a delta's pair `i` that is its
// value's first with a negative net, the live row of the state below it that holds the value (a probe of its key,
// each match compared on every column).
UKL_LARGE uint32_t member_kill(DT t, Layer l, uint32_t i) {
    if (!l.delta) return (uint32_t)rel_get(l.gone, rel_start(l.gone) + i, 1u);
    if (!runs_first(l.rows, i) || runs_net(l.rows, i) >= 0) return NONE;
    Probe p = probe_of_key(t, l.below, l.rows, i, l.arity);
    for (uint32_t id = probe_next(&p); id != NONE; id = probe_next(&p)) {
        bool same = true;
        for (uint32_t c = 0u; c < l.arity && same; c++) same = layer_get(p.l, id, c) == runs_get(l.rows, i, c);
        if (same) return id;
    }
    return NONE;
}

// A trace between two states (`before` NONE: cold): row `id` gone, added, or kept.
typedef struct Bi {
    uint32_t before, after;
} Bi;
UKL_INLINE bool bi_gone(DT t, Bi s, uint32_t id) { return state_live(t, s.before, id) && !state_live(t, s.after, id); }
UKL_INLINE bool bi_added(DT t, Bi s, uint32_t id) { return state_live(t, s.after, id) && !state_live(t, s.before, id); }
UKL_INLINE bool bi_kept(DT t, Bi s, uint32_t id) { return state_live(t, s.before, id) && state_live(t, s.after, id); }
