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
// (NONE: none), its arity and its partition column (NONE: none).
typedef struct Layer {
    CBlk rows, parts, gone, order;
    uint32_t start, end, below, arity, pcol;
    // A delta (AD-004): `rows` is its runs block; `parts` and `gone` are unread.
    bool delta;
    // Where its reads are counted (`delta_work`; 0: nowhere): a value, and each step of a kill search, as the twins'.
    CLIF_BLOCK_SPACE uint32_t* work;
} Layer;

// Ids `lo..hi`.
typedef struct Span {
    uint32_t lo, hi;
} Span;

// Relation `rel`'s own row `id` in column `c`.
UKL_INLINE int64_t rel_get(CBlk rel, uint32_t id, uint32_t c) { return (int64_t)clif_rel_get(rel, 0u, id, c, 0u); }
UKL_INLINE uint32_t rel_start(CBlk rel) { return U32(rel, REL_BASE_ROWS_AT); }
UKL_INLINE uint32_t rel_end(CBlk rel) { return rel_start(rel) + clif_rel_len(rel, 0u); }

// Whether block `b` is a delta: a runs block on a chain.
UKL_INLINE bool is_delta(CBlk b) { return U32(b, RUNS_MAGIC_AT) == RUNS_MAGIC; }

// A delta's member below: its reference table's first entry (NONE: none).
UKL_INLINE uint32_t delta_below(CBlk b) { return U32(b, REFS_AT) == REFS_MAGIC && U32(b, REFS_AT + 4u) > 0u ? U32(b, REFS_AT + 8u) : NONE; }

// The first id of a delta whose member below is `below`: the ids below it, the deltas between it and the newest layer
// (each its pairs) and that layer's.
UKL_INLINE uint32_t delta_start(CBlk t, uint32_t below) {
    uint32_t s = 0u, k = below;
    while (k != NONE) {
        CBlk b = blk(t, k);
        if (!is_delta(b)) return s + rel_end(b + U64(b, LAYER_ROWS_AT));
        s += runs_len(b);
        k = delta_below(b);
    }
    return s;
}

// The member in block `id`: a layer, or a delta.
UKL_INLINE Layer layer_of(CBlk t, uint32_t id) {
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
        return l;
    }
    l.delta = false;
    l.rows = b + U64(b, LAYER_ROWS_AT);
    l.parts = b + U64(b, LAYER_PARTS_AT);
    l.gone = b + U64(b, LAYER_GONE_AT);
    l.start = rel_start(l.rows);
    l.end = rel_end(l.rows);
    l.below = (U32(l.rows, REL_FLAGS_AT) & REL_FAR_BASE) != 0u ? U32(l.rows, REL_BASE_BLOCK_AT) : NONE;
    l.arity = U32(b, LAYER_SHAPE_AT + SHAPE_ARITY_AT);
    l.pcol = U32(b, LAYER_SHAPE_AT + SHAPE_PARTITION_AT);
    l.order = b + LAYER_SHAPE_AT + SHAPE_ORDER_AT;
    return l;
}

// Own row `id`'s value in column `c`.
UKL_INLINE int64_t layer_get(Layer l, uint32_t id, uint32_t c) {
    delta_touch(l.work, 1u);
    return l.delta ? runs_get(l.rows, id - l.start, c) : rel_get(l.rows, id, c);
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
    for (uint32_t s = (uint32_t)h & mask;; s = (s + 1u) & mask) {
        uint32_t key = ukl_atomic_load(keys + s);
        if (key == 0u) return 0;
        bool same = true;
        for (uint32_t c = 0u; c < own.arity && same; c++) same = runs_get(d.rows, key - 1u, c) == layer_get(own, id, c);
        if (same) return runs_net_at(d.rows, s);
    }
}

// Partition `p`'s entry in the layer's `parts`, or NONE when the layer did not change it.
UKL_INLINE uint32_t layer_part(Layer l, int64_t p) {
    uint32_t lo = rel_start(l.parts), hi = rel_end(l.parts), end = hi;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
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
    s.lo = l.start + (uint32_t)rel_get(l.parts, e, 4u);
    s.hi = s.lo + (uint32_t)rel_get(l.parts, e, 2u);
    return s;
}

// Whether the layer kills row `id` of partition `p`: a search of the partition's kills, ascending.
UKL_INLINE bool layer_kills(Layer l, int64_t p, uint32_t id) {
    uint32_t e = layer_part(l, p);
    if (e == NONE) return false;
    uint32_t at = rel_start(l.gone) + (uint32_t)rel_get(l.parts, e, 5u), n = (uint32_t)rel_get(l.parts, e, 3u);
    uint32_t lo = at, hi = at + n;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        delta_touch(l.work, 1u);
        if ((uint32_t)rel_get(l.gone, m, 1u) < id) lo = m + 1u; else hi = m;
    }
    return lo < at + n && (uint32_t)rel_get(l.gone, lo, 1u) == id;
}

// Whether member `a`, above `own`, kills `own`'s row `id` of partition `p`: a layer by its kills, a delta by its
// value's net.
UKL_INLINE bool member_kills(Layer a, Layer own, int64_t p, uint32_t id) {
    return a.delta ? delta_net_of(a, own, id) < 0 : layer_kills(a, p, id);
}

// The state at layer `head`: its layers, newest first, into `ls` (at most MAX_LAYERS, as its state was checked when
// made); how many.
UKL_INLINE uint32_t state_layers(CBlk t, uint32_t head, UKL_PRIVATE Layer* ls) {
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
UKL_INLINE uint32_t state_end(CBlk t, uint32_t head) { return head == NONE ? 0u : layer_of(t, head).end; }

// The layer that holds own row `id`: its block, or NONE.
UKL_INLINE uint32_t state_owner(CBlk t, uint32_t head, uint32_t id) {
    for (uint32_t k = head; k != NONE;) {
        Layer l = layer_of(t, k);
        if (id >= l.start) return id < l.end ? k : NONE;
        k = l.below;
    }
    return NONE;
}

// Own row `id`'s partition: its value in the partition column (0 when the trace has none).
UKL_INLINE int64_t layer_part_of(Layer l, uint32_t id) { return l.pcol == NONE ? 0 : layer_get(l, id, l.pcol); }

// Row `id` in column `c`, of a row the state holds.
UKL_INLINE int64_t state_get(CBlk t, uint32_t head, uint32_t id, uint32_t c) {
    return layer_get(layer_of(t, state_owner(t, head, id)), id, c);
}

// Whether own row `id` of layer `l` (in block `own`) is live in the state at `head`: a row of its member, killed by
// no member above it.
UKL_INLINE bool own_live(CBlk t, uint32_t head, uint32_t own, Layer l, uint32_t id) {
    if (!own_alive(l, id)) return false;
    int64_t p = layer_part_of(l, id);
    for (uint32_t k = head; k != own;) {
        Layer a = layer_of(t, k);
        if (member_kills(a, l, p, id)) return false;
        k = a.below;
    }
    return true;
}

// Whether row `id` is live: an own row of a member, killed by no member above it.
UKL_INLINE bool state_live(CBlk t, uint32_t head, uint32_t id) {
    uint32_t own = state_owner(t, head, id);
    return own != NONE && own_live(t, head, own, layer_of(t, own), id);
}

// The layer's rows' hashed index on column `c` alone, or NONE (`Relation::find_index` of `[c]`): none for a delta.
UKL_INLINE uint32_t layer_index_on(Layer l, uint32_t c) {
    if (l.delta) return NONE;
    uint32_t f = REL_INDEXES_AT, at = (uint32_t)((int64_t)(f & ~7u) + (int64_t)I32(l.rows, f) * 8);
    for (uint32_t x = 0u, n = U32(l.rows, REL_NINDEX_AT); x < n; x++) {
        CBlk ix = l.rows + at + x * INDEX_BYTES;
        if (U32(ix, INDEX_NCOLS_AT) == 1u && U32(ix, INDEX_ORDERED_AT) == 0u && *(CLIF_BLOCK_SPACE const uint16_t*)(ix + INDEX_KEY_AT) == c) return x;
    }
    return NONE;
}

// A probe of the state at `head` for the live rows whose column `c` is `v`, as `trace::ProbeIter` reads them: each
// layer in turn, newest first, by its indexes: a range by binary search when `c` leads the canonical order (its rows
// lie in that order), a hashed index's bucket on `c` alone, else its rows. `probe_next` gives each match once, NONE
// past the last.
#define PROBE_RANGE 0u
#define PROBE_BUCKET 1u
#define PROBE_ROWS 2u
#define PROBE_KEYED 3u
// A probe of column `c` for `v`; or (`keyn` past 1) of a key, the first `keyn` columns of row `gk` of runs `g`: where
// a layer's order begins with the key's columns, its rows of that key are one range, found by the key's lower bound
// (as the twin's `Read::matching`), not by its first column's alone.
typedef struct Probe {
    CBlk t, g;
    Layer l;
    int64_t v;
    uint32_t head, own, next, c, kind, x, i, end, gk, keyn, ranged;
    // A delta's key index: where its places' nexts lie (`PROBE_KEYED`: `i` its next place plus one).
    uint64_t kn;
} Probe;

UKL_INLINE Probe probe_of(CBlk t, uint32_t head, uint32_t c, int64_t v) {
    Probe p;
    p.t = t;
    p.head = head;
    p.own = NONE;
    p.next = head;
    p.c = c;
    p.v = v;
    p.kind = PROBE_ROWS;
    p.x = NONE;
    p.i = 0u;
    p.end = 0u;
    p.g = (CBlk)0;
    p.gk = 0u;
    p.keyn = 1u;
    p.ranged = 1u;
    p.kn = 0u;
    return p;
}

// A probe of the key the first `keyn` columns of row `gk` of runs `g` hold (none: every row).
UKL_INLINE Probe probe_of_key(CBlk t, uint32_t head, CBlk g, uint32_t gk, uint32_t keyn) {
    Probe p = probe_of(t, head, 0u, keyn == 0u ? 0 : runs_get(g, gk, 0u));
    if (keyn > 1u) {
        p.g = g;
        p.gk = gk;
        p.keyn = keyn;
    }
    return p;
}

// Own row `m` of `l` against the probe's key on its first `n` columns: negative before it, 0 at it, positive past it.
UKL_INLINE int32_t probe_key_cmp(UKL_PRIVATE const Probe* p, Layer l, uint32_t m, uint32_t n) {
    for (uint32_t j = 0u; j < n; j++) {
        int64_t a = layer_get(l, m, j), b = runs_get(p->g, p->gk, j);
        if (a != b) return a < b ? -1 : 1;
    }
    return 0;
}

// The probe's layer `k` opened: its candidates.
UKL_INLINE void probe_open(UKL_PRIVATE Probe* p, uint32_t k) {
    Layer l = layer_of(p->t, k);
    p->l = l;
    p->own = k;
    p->next = l.below;
    p->i = l.start;
    p->end = l.end;
    p->kind = PROBE_ROWS;
    if (l.end == l.start) return;
    if (l.delta) {
        // A delta's key index's bucket, on a key column (`runs::key_cols`), else its pairs.
        uint64_t kix = p->c < MAX_COLS ? U64(l.rows, RUNS_KIX_AT + 8u * p->c) : 0u;
        if (kix == 0u) return;
        uint32_t mask = U32(l.rows, RUNS_MASK_AT);
        p->kind = PROBE_KEYED;
        p->kn = delta_key_next_at(kix, mask);
        p->i = U32(l.rows, kix + 4u * delta_key_slot(p->v, mask));
        p->end = 0u;
        return;
    }
    if (l.order[0] == p->c) {
        // The key's columns the order begins with: its range is theirs.
        uint32_t n = 1u;
        if (p->c == 0u)
            while (n < p->keyn && l.order[n] == n) n++;
        uint32_t lo = l.start, hi = l.end;
        while (lo < hi) {
            uint32_t m = (lo + hi) / 2u;
            bool before = n > 1u ? probe_key_cmp(p, l, m, n) < 0 : layer_get(l, m, p->c) < p->v;
            if (before) lo = m + 1u; else hi = m;
        }
        p->kind = PROBE_RANGE;
        p->ranged = n;
        p->i = lo;
        return;
    }
    uint32_t x = layer_index_on(l, p->c);
    if (x == NONE) return;
    uint64_t g = clif_rel_group(l.rows, 0u, x, clif_rel_key_mix(l.rows, 0u, KEY_SEED, (uint64_t)p->v));
    p->kind = PROBE_BUCKET;
    p->x = x;
    p->i = (uint32_t)(g >> 32);
    p->end = p->i + (uint32_t)g;
}

UKL_INLINE uint32_t probe_next(UKL_PRIVATE Probe* p) {
    for (;;) {
        while (p->kind == PROBE_KEYED && p->i != 0u) {
            uint32_t k = p->i - 1u, id = p->l.start + k;
            p->i = U32(p->l.rows, p->kn + 4u * k);
            if (layer_get(p->l, id, p->c) != p->v) continue;
            if (own_live(p->t, p->head, p->own, p->l, id)) return id;
        }
        while (p->i < p->end) {
            uint32_t id = p->kind == PROBE_BUCKET ? clif_rel_group_row(p->l.rows, 0u, p->x, p->i) : p->i;
            p->i++;
            if (id < p->l.start || id >= p->l.end) continue;
            bool off = p->kind == PROBE_RANGE && p->ranged > 1u ? probe_key_cmp(p, p->l, id, p->ranged) != 0 : layer_get(p->l, id, p->c) != p->v;
            if (off) {
                if (p->kind == PROBE_RANGE) p->i = p->end;
                continue;
            }
            if (own_live(p->t, p->head, p->own, p->l, id)) return id;
        }
        if (p->next == NONE) return NONE;
        probe_open(p, p->next);
    }
}

// The first live row whose column `c` is `v` in the probe's order, or NONE: the row a key is taken once at.
UKL_INLINE uint32_t state_first(CBlk t, uint32_t head, uint32_t c, int64_t v) {
    Probe p = probe_of(t, head, c, v);
    return probe_next(&p);
}
UKL_INLINE bool state_has(CBlk t, uint32_t head, uint32_t c, int64_t v) { return state_first(t, head, c, v) != NONE; }

// A member's candidates for a change past a state below it (`semi_change`'s): a layer's kills, a delta's pairs.
UKL_INLINE uint32_t member_kills_n(Layer l) { return l.delta ? l.end - l.start : rel_end(l.gone) - rel_start(l.gone); }

// The id member `l` kills as its candidate `i`, or NONE: a layer's `i`th kill; for a delta's pair `i` that is its
// value's first with a negative net, the live row of the state below it that holds the value (a probe of its key,
// each match compared on every column).
UKL_INLINE uint32_t member_kill(CBlk t, Layer l, uint32_t i) {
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
UKL_INLINE bool bi_gone(CBlk t, Bi s, uint32_t id) { return state_live(t, s.before, id) && !state_live(t, s.after, id); }
UKL_INLINE bool bi_added(CBlk t, Bi s, uint32_t id) { return state_live(t, s.after, id) && !state_live(t, s.before, id); }
UKL_INLINE bool bi_kept(CBlk t, Bi s, uint32_t id) { return state_live(t, s.before, id) && state_live(t, s.after, id); }
