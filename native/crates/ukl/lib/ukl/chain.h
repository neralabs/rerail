// ukl/chain.h: a chain of dispatches, each sized by the one before on the device (decision 0674).
//
// A chain is one kernel dispatched once a phase, in order, in one submission (`rerail_accel::gpu::join::Pass::
// chain_at`): dispatch `d`'s threadgroups are the three words at the host's offset for it, read when the dispatch
// starts (Metal's indirect dispatch; the CPU reads them when the launch runs; where a GPU has none, the shim's
// re-dispatcher runs the count's groups on a fixed number launched). Every group dispatched has its work: no group
// takes from a queue, and none waits for another. The order between dispatches is the device's.
//
// Who sizes the next dispatch is the kernel's: one group of a dispatch, its finisher (the last of its groups to
// finish, `ukl_chain_count`), writes the next dispatch's counts (`ukl_chain_set`) and whatever the next reads to know
// what it is. A count of 0 runs no group, so no finisher: the chain ends there, the dispatches after it left at the
// zeroes the host wrote. The finisher is the last of its dispatch's groups, so every group has read what it reads at
// its start before the finisher writes the next's.
//
// Where plain data is not shared within a dispatch (`UKL_SHARE` 0, `<ukl/msg.h>`: WebGPU), the last group cannot see
// the others' writes: it sizes the next dispatch at one group (`UKL_CHAIN_LATER`) and notes in the kernel's own words
// that it finishes there; that group, a dispatch later, sees every write and is the finisher. The chain takes a
// dispatch more a phase there, and none elsewhere (`UKL_CHAIN_LATER` never said). A dispatch of one group has no other
// group: its writes are ordered for its own threads by its barrier, an earlier dispatch's by the dispatch's start, so
// its last count is the finisher there too (`alone`), and no dispatch is added.

#pragma once
#include <ukl/backend.h>
#include <ukl/msg.h>

// A group's count (`ukl_chain_count`): not the last; the last, the finisher; the last, whose dispatch the next
// dispatch, one group, finishes (`UKL_SHARE` 0 only).
#define UKL_CHAIN_NOT 0u
#define UKL_CHAIN_LAST 1u
#define UKL_CHAIN_LATER 2u

// The finisher's: the dispatch whose counts are `counts` runs `groups` groups along x (0: none, the chain ends).
UKL_INLINE void ukl_chain_set(UKL_GLOBAL uint32_t* counts, uint32_t groups)
{
    ukl_atomic_store(&counts[0], groups);
    ukl_atomic_store(&counts[1], 1u);
    ukl_atomic_store(&counts[2], 1u);
}

// One thread of a group, after the group's writes and a device barrier: counts the group finished (`done`) and says
// whether it is the last of `groups` groups (`UKL_CHAIN_*`); `next` the next dispatch's counts; `alone` whether the
// group is its dispatch's only one (where plain data is not shared within a dispatch, the last such count is
// `UKL_CHAIN_LAST`: every write it orders is its own or an earlier dispatch's). Its writes are seen by the finisher's
// reads after (the share's release before the count, the finisher's acquire after it).
UKL_INLINE uint32_t ukl_chain_count(UKL_GLOBAL uint32_t* done, uint32_t groups, UKL_GLOBAL uint32_t* next, bool alone)
{
#if UKL_SHARE
    (void)next;
    (void)alone;
    ukl_share_release();
    if (ukl_atomic_add(done, 1u) + 1u != groups)
        return UKL_CHAIN_NOT;
    ukl_share_acquire();
    return UKL_CHAIN_LAST;
#else
    if (ukl_atomic_add(done, 1u) + 1u != groups)
        return UKL_CHAIN_NOT;
    if (alone)
        return UKL_CHAIN_LAST;
    ukl_chain_set(next, 1u);
    return UKL_CHAIN_LATER;
#endif
}
