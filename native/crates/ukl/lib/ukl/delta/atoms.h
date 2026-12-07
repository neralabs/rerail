// ukl/delta/atoms.h: an atoms block (`rerail_blocks::atoms`, decision 0401), found in and appended to where it lies.
// Its root is at the block header's root word; its four regions are self-relative spans (`RelSpan`) from it. A slot
// of its table is a hash's high half, then the id plus one (0: empty), probed linearly. One writer appends; a reader
// trusts only the count it reads.
#pragma once
#ifndef RERAIL_TRUST_MAPPED
#define RERAIL_TRUST_MAPPED 0
#endif
#include <ukl/delta/text.h>
#include <ukl/reads/relation.h>

// A text's hash, as `rerail_blocks::hash_bytes` makes it: its bytes as little-endian words from a seed, the last
// zero-padded, then its length, each folded in by the key mix (`rerail_delta_core::hash::mix`, the one definition:
// the CLIF's `rel_key_mix`, its block and slot unread).
UKL_INLINE uint64_t atom_mix(uint64_t h, uint64_t v) { return clif_rel_key_mix(0, 0u, h, v); }
UKL_INLINE uint64_t atom_hash(Text x) {
    uint64_t h = 0x243F6A8885A308D3ull, w = 0u;
    uint32_t at = x.at, u, n, len = 0u;
    while ((n = text_next(x, &at, &u)) != 0u && n != TEXT_BAD)
        for (uint32_t k = 0u; k < n; k++, len++) {
            w |= (uint64_t)(u >> (8u * k) & 0xFFu) << (8u * (len % 8u));
            if (len % 8u == 7u) { h = atom_mix(h, w); w = 0u; }
        }
    if (len % 8u != 0u) h = atom_mix(h, w);
    return atom_mix(h, len);
}

// An atoms block: its bytes, and its root's offset. Its offsets, counts and ids are of 32 bits, as a block's are
// (its words of 64 read at their low halves, every device little-endian): of 64, each lane's search and append were
// 64-bit operations in vector code. Only a text's hash is of 64 (`rerail_blocks::hash_bytes`'s).
typedef struct Atoms {
    Blk b;
    uint32_t r;
} Atoms;

UKL_INLINE Atoms atoms_of(Blk b) { Atoms a = {b, U32(b, ATOMS_ROOT_WORD)}; return a; }
// Root word `f`: a count, a capacity, a length, a mask or an id, each below 2^32 (its low half).
UKL_INLINE uint32_t atoms_word(Atoms a, uint32_t f) { return U32(a.b, a.r + f); }

// Where the span at root field `f` starts, its targets aligned to `align` (`Rel<T, R32>`: units of `align` from the
// field, aligned down).
UKL_INLINE uint32_t atoms_span(Atoms a, uint32_t f, uint32_t align) {
    uint32_t field = a.r + f;
    // Widen to int64_t (matching `span_at`) so offsets across the full 4 GiB block avoid signed int32_t UB.
    return (uint32_t)((int64_t)(field & ~(align - 1u)) + (int64_t)I32(a.b, field) * (int64_t)align);
}
UKL_INLINE uint32_t atoms_end(Atoms a, uint32_t i) { return U32(a.b, atoms_span(a, ATOMS_ENDS_AT, 8u) + 8u * i); }

// Whether atom `i` (from its first) is the text's value.
UKL_INLINE bool atom_is(Atoms a, uint32_t i, Text x) {
    uint32_t s = atoms_span(a, ATOMS_STRINGS_AT, 1u), k = i == 0u ? 0u : atoms_end(a, i - 1u), end = atoms_end(a, i);
#if !RERAIL_TRUST_MAPPED
    if (end < k) return false;
#endif
    uint32_t at = x.at, u, n;
    while ((n = text_next(x, &at, &u)) != 0u && n != TEXT_BAD)
        for (uint32_t j = 0u; j < n; j++, k++)
            if (k >= end || a.b[s + k] != (u >> (8u * j) & 0xFFu)) return false;
    return n == 0u && k == end;
}

// The text's id (its hash `h`), or NONE. A slot is the id plus one (0: empty), then the hash's high half.
UKL_INLINE uint32_t atoms_find(Atoms a, Text x, uint64_t h) {
    uint32_t first = atoms_word(a, ATOMS_FIRST_AT), end = first + atoms_word(a, ATOMS_COUNT_AT), mask = atoms_word(a, ATOMS_MASK_AT);
    uint32_t table = atoms_span(a, ATOMS_TABLE_AT, 8u), tag = (uint32_t)(h >> 32);
#if !RERAIL_TRUST_MAPPED
    uint64_t limit = (uint64_t)mask + 1ull;
    for (uint64_t step = 0ull, i = (uint32_t)h & mask; step < limit; step++, i = (i + 1u) & mask) {
#else
    for (uint32_t i = (uint32_t)h & mask;; i = (i + 1u) & mask) {
#endif
        uint32_t v = U32(a.b, table + 8u * (uint32_t)i);
        if (v == 0u) return NONE;
        uint32_t id = v - 1u;
        if (U32(a.b, table + 8u * (uint32_t)i + 4u) == tag && id >= first && id < end && atom_is(a, id - first, x)) return id;
    }
#if !RERAIL_TRUST_MAPPED
    return NONE;
#endif
}

// Atom `n`'s hash `h` placed in the table (`h & mask` probed on), id `id`.
UKL_INLINE void atoms_place(Atoms a, uint32_t id, uint64_t h) {
    uint32_t table = atoms_span(a, ATOMS_TABLE_AT, 8u), mask = atoms_word(a, ATOMS_MASK_AT), i = (uint32_t)h & mask;
#if !RERAIL_TRUST_MAPPED
    uint64_t limit = (uint64_t)mask + 1ull;
    uint64_t step = 0ull;
    while (U32(a.b, table + 8u * i) != 0u) {
        step++;
        if (step >= limit) return;
        i = (i + 1u) & mask;
    }
#else
    while (U32(a.b, table + 8u * i) != 0u) i = (i + 1u) & mask;
#endif
    U32(a.b, table + 8u * i + 4u) = (uint32_t)(h >> 32);
    U32(a.b, table + 8u * i) = id + 1u;
}

// A root word `f` set to `v` (below 2^32).
UKL_INLINE void atoms_set(Atoms a, uint32_t f, uint32_t v) { U64(a.b, a.r + f) = (uint64_t)v; }

// The text appended (its hash `h`), by the block's one writer: its id, or NONE when the block is full.
UKL_INLINE uint32_t atoms_append(Atoms a, Text x, uint64_t h) {
    uint32_t n = atoms_word(a, ATOMS_COUNT_AT), at = atoms_word(a, ATOMS_BYTES_LEN_AT), mask = atoms_word(a, ATOMS_MASK_AT);
    uint32_t len = text_len(x), placed = atoms_word(a, ATOMS_PLACED_AT);
    uint32_t bcap = atoms_word(a, ATOMS_BYTES_CAP_AT);
    if (n >= atoms_word(a, ATOMS_CAP_AT) || at > bcap || len > bcap - at || placed >= (uint32_t)(((uint64_t)mask + 1ul) / 4ul * 3ul)) return NONE;
    uint32_t id = atoms_word(a, ATOMS_FIRST_AT) + n;
    uint32_t s = atoms_span(a, ATOMS_STRINGS_AT, 1u) + at;
    uint32_t xa = x.at, u, m;
    while ((m = text_next(x, &xa, &u)) != 0u && m != TEXT_BAD)
        for (uint32_t j = 0u; j < m; j++) a.b[s++] = (uint8_t)(u >> (8u * j));
    U64(a.b, atoms_span(a, ATOMS_ENDS_AT, 8u) + 8u * n) = (uint64_t)(at + len);
    U64(a.b, atoms_span(a, ATOMS_HASHES_AT, 8u) + 8u * n) = h;
    atoms_set(a, ATOMS_PLACED_AT, placed + 1u);
    atoms_place(a, id, h);
    atoms_set(a, ATOMS_BYTES_LEN_AT, at + len);
    atoms_set(a, ATOMS_COUNT_AT, n + 1u);
    return id;
}

// The text's id, made when it has none (NONE: the block is full).
UKL_INLINE uint32_t atoms_put(Atoms a, Text x) {
    uint64_t h = atom_hash(x);
    uint32_t id = atoms_find(a, x, h);
    return id != NONE ? id : atoms_append(a, x, h);
}
