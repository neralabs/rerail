// ukl/delta/parts.h: a parts block (`rerail_delta_twins::drop`): the partitions an operation names, opened by the host,
// put where they lie, then sealed (sorted, each once) before another reads them.
#pragma once
#include <ukl/delta/op.h>
#include <ukl/group.h>

#define PART(ps, k) I64(ps, PARTS_AT + 8u * (k))

UKL_INLINE uint32_t parts_len(CBlk ps) { return (uint32_t)U64(ps, PARTS_N_AT); }
UKL_INLINE int64_t parts_get(CBlk ps, uint32_t k) { return PART(ps, k); }
UKL_INLINE void parts_put(Blk ps, uint32_t k, int64_t p) { PART(ps, k) = p; }

// The first `n` places sealed by the threads of a group (every one calls it, as at a barrier): sorted in place by a
// bitonic network whose comparators all put the lesser first (each stage's first step pairs its block's ends, `flip`),
// so a pair past `n` is never touched and `n` need not be a power of two; then each partition once, by a scan of the
// places that differ from the one before them. How many it lists.
UKL_INLINE uint32_t parts_seal(Blk ps, uint32_t n, uint32_t lid, uint32_t lsz, UKL_LOCAL uint32_t* scratch __UKL_PARAMS) {
    n = ukl_tg_agree(n, lid, scratch);
    uint64_t m64 = 1ul;
    while (m64 < (uint64_t)n) m64 <<= 1;
    for (uint64_t k64 = 2ul; k64 <= m64; k64 <<= 1) {
        for (uint64_t j64 = k64 >> 1; j64 > 0ul; j64 >>= 1) {
            for (uint64_t i64 = (uint64_t)lid; i64 < m64 / 2ul; i64 += (uint64_t)lsz) {
                uint64_t blk = i64 / j64, off = i64 % j64;
                uint64_t a64 = j64 == (k64 >> 1) ? blk * k64 + off : blk * 2ul * j64 + off;
                uint64_t b64 = j64 == (k64 >> 1) ? blk * k64 + k64 - 1ul - off : a64 + j64;
                if (b64 >= (uint64_t)n) continue;
                uint32_t a = (uint32_t)a64, b = (uint32_t)b64;
                int64_t x = PART(ps, a), y = PART(ps, b);
                if (x > y) {
                    PART(ps, a) = y;
                    PART(ps, b) = x;
                }
            }
            ukl_tg_barrier_device();
        }
    }
    // A round's places read before any is written: a place written is at most the one it came from, and one past the
    // round's first is never written while a duplicate lies before it.
    uint32_t kept = 0u;
    for (uint32_t base = 0u; base < n; base += lsz) {
        uint32_t a = base + lid;
        int64_t v = a < n ? PART(ps, a) : 0;
        bool keep = a < n && (a == 0u || PART(ps, a - 1u) != v);
        UklScan s = ukl_tg_exclusive_sum(keep ? 1u : 0u, lid, lsz, scratch __UKL_ARGS);
        ukl_tg_barrier_device();
        if (keep) PART(ps, kept + s.exclusive) = v;
        kept += s.total;
        ukl_tg_barrier_device();
    }
    if (lid == 0u) {
        U64(ps, BODY_AT) = 16u + 8u * kept;
        U64(ps, PARTS_N_AT) = kept;
    }
    return kept;
}
