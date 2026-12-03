// ukl/rel_far.h: a relation's row read through its chain's far link (decision 0353 step 6: a kept relation, or an
// export's first batch's rows, in another block; the rows after it in this one).
//
// A chain has one far link at most (`Rows::links`, `Part::far_link`), in the chain's own block: the relation whose base
// lies in another block (`FAR_BASE`), named there by block and offset (`base_block`, the block's descriptor, decision
// 0740; `base_off`, the base's descriptor's offset from that block's first byte), as a trace's layer names the one
// below it (`<ukl/delta/trace.h>`). A kernel resolves that reference among the blocks its launch binds (decision
// 0749), never an address or an address's difference: ids below the link's `base_rows` are the far base's, read
// there; the rest are the chain's own, read in its block. Each read is the generated one (`clif_rel_get`), walking
// one block's relations alone (its far argument 0), from that block's first byte: a relation's chunks lie anywhere in
// its block, below its descriptor too, at offsets a read adds to the block's first byte in 32 bits (a read from the
// descriptor's own address wrapped past 4 GB for chunks below it, and read nothing).
//
// The descriptor's offsets are `rerail_delta_core::relation::Relation`'s, held to it by `rerail-clif`'s
// `rel_far_offsets_are_the_relations`.
#pragma once
#include <ukl/clif.h>
#include <ukl/reads/relation.h>

#define UKL_REL_BASE_ROWS_AT 8u
#define UKL_REL_BASE_OFF_AT 144u
#define UKL_REL_BASE_BLOCK_AT 208u
#define UKL_REL_BASE_LEASE_AT 212u

// The far base's block's reference (its descriptor in the high 32 bits, the block's first byte's offset from the
// descriptor's in the low: `base_block_at`, a lease's in its region), of the far link at `link`: what the kernel
// resolves against its bound blocks. The base lies `ukl_far_off` into it.
UKL_INLINE uint64_t ukl_far_block(CLIF_BLOCK_SPACE const uint8_t* link) {
    uint64_t desc = *(CLIF_BLOCK_SPACE const uint32_t*)(link + UKL_REL_BASE_BLOCK_AT);
    uint64_t lease = *(CLIF_BLOCK_SPACE const uint32_t*)(link + UKL_REL_BASE_LEASE_AT);
    return desc << 32 | lease;
}

// The far base's offset from its own block's first byte (`base_off`).
UKL_INLINE uint32_t ukl_far_off(CLIF_BLOCK_SPACE const uint8_t* link) {
    return (uint32_t)*(CLIF_BLOCK_SPACE const uint64_t*)(link + UKL_REL_BASE_OFF_AT);
}

// The ids the far base holds (the link's `base_rows`): ids below it are read there.
UKL_INLINE uint32_t ukl_far_rows(CLIF_BLOCK_SPACE const uint8_t* link) {
    return *(CLIF_BLOCK_SPACE const uint32_t*)(link + UKL_REL_BASE_ROWS_AT);
}

// Row `id`'s column `c` of the relation at `rel` of block `t`: in the far base, `far_at` into block `far` (its first
// byte), when `id` is below `frows`, else in `t`. `frows` 0: a chain in `t` alone.
UKL_INLINE uint64_t ukl_rel_get_far(CLIF_BLOCK_SPACE const uint8_t* t, uint32_t rel, CLIF_BLOCK_SPACE const uint8_t* far, uint32_t far_at, uint32_t frows, uint32_t id, uint32_t c) {
    return id < frows ? clif_rel_get(far, far_at, id, c, 0ul) : clif_rel_get(t, rel, id, c, 0ul);
}
