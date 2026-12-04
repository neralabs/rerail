// ukl/msg.h: a message, the one form in which a thread or a group hands data to another while both run (the WebGPU
// design page, "Hand-offs"). Its writer sets its values under a tag and releases them before the store that tells
// others (its own protocol's: a flag, a state, a claim, a count, a queue's slot); its reader, having seen that store,
// acquires the message and gets each value under the tag it expects. A get may say "not yet": the reader waits a
// bounded time, or takes its fallback. Every backend keeps one source; each lowers the message to what is correct
// on it:
//
// - Metal, CUDA, HIP, OpenCL C 3.0's devices, the CPU's: a value is a plain word. A release and an acquire are device
//   fences, and a get always has its value: the fences order it against the protocol's store and load.
// - WebGPU, and OpenCL C 1.2's devices (`UKL_NO_DEVICE_FENCE`: `mem_fence` orders a work-item's own accesses alone),
//   whose host lays out the doubled words (`rerail_device::device::msg_words`): WGSL has no fence, and its atomics are relaxed, which order no word against another; a single word,
//   though, is always read whole. So a value is two words, each its 16-bit half under the 16-bit tag, written and
//   read as atomics, and a get has its value only once both of its words carry the tag. A release and an acquire are
//   nothing. Correct under WebGPU's memory model, with no fence and no barrier.
//
// The rules, the same on every backend:
// - A tag is 1 to 65535. A message's storage is zeroed before its first tag (0 is no tag), and each value is set
//   once a tag; a later tag may reuse the storage (a reader of the earlier one then gets "not yet" on WebGPU, and
//   its protocol word says so elsewhere).
// - What a reader expects a value under is known to it: the run's epoch, a phase, a round, a slot's turn.
// - A message's words are read and written by these operations only. `ukl_msg_release` and `ukl_msg_acquire` (and
//   `ukl_share_*`, below) are the library's only device fences: no other code orders memory between groups.
// - Storage: `UKL_MSG_WORDS(n)` words for `n` values; a 64-bit value is two. Coherent (`UKL_COHERENT`): Metal sees
//   another group's plain stores in a dispatch only in coherent memory, after the fences.
#pragma once
#include <ukl/backend.h>

typedef struct {
    UKL_COHERENT uint32_t* w;
} UklMsg;

UKL_INLINE UklMsg ukl_msg(UKL_COHERENT uint32_t* w)
{
    UklMsg m;
    m.w = w;
    return m;
}

// The tag of `x` (a run's epoch, a round, a turn): 1 to 65535, never 0.
UKL_INLINE uint32_t ukl_msg_tag(uint32_t x) { return x % 65535u + 1u; }

#if defined(UKL_WEBGPU) || defined(UKL_NO_DEVICE_FENCE)
#define UKL_MSG_WORDS(n) (2u * (n))

UKL_INLINE void ukl_msg_set(UklMsg m, uint32_t i, uint32_t v, uint32_t tag)
{
    uint32_t t = tag << 16;
    ukl_atomic_store(&m.w[2u * i], t | (v & 0xffffu));
    ukl_atomic_store(&m.w[2u * i + 1u], t | (v >> 16));
}
UKL_INLINE bool ukl_msg_get(UklMsg m, uint32_t i, uint32_t tag, UKL_PRIVATE uint32_t* v)
{
    uint32_t lo = ukl_atomic_load(&m.w[2u * i]), hi = ukl_atomic_load(&m.w[2u * i + 1u]);
    *v = (lo & 0xffffu) | (hi << 16);
    return (lo >> 16) == tag && (hi >> 16) == tag;
}
UKL_INLINE void ukl_msg_release(UklMsg m) { (void)m; }
UKL_INLINE void ukl_msg_acquire(UklMsg m) { (void)m; }
#else
#define UKL_MSG_WORDS(n) (n)

UKL_INLINE void ukl_msg_set(UklMsg m, uint32_t i, uint32_t v, uint32_t tag)
{
    (void)tag;
    m.w[i] = v;
}
UKL_INLINE bool ukl_msg_get(UklMsg m, uint32_t i, uint32_t tag, UKL_PRIVATE uint32_t* v)
{
    (void)tag;
    *v = m.w[i];
    return true;
}
UKL_INLINE void ukl_msg_release(UklMsg m)
{
    (void)m;
    ukl_msg_fence_device();
}
UKL_INLINE void ukl_msg_acquire(UklMsg m)
{
    (void)m;
    ukl_msg_fence_device();
}
#endif

// Plain data shared between groups within a dispatch (an array filled, a group's results, a cache's blocks: more than a
// message's few values): where the backend orders it, `UKL_SHARE` is 1 and the data's writer calls
// `ukl_share_release()` before the store that tells others, its reader `ukl_share_acquire()` after the load that saw
// it. On WebGPU and OpenCL C 1.2's devices nothing orders it: `UKL_SHARE` is 0 and neither is defined, so code that shares so takes its other
// path there (reading only what earlier dispatches wrote: the library's and the runtime's dispatch boundary), and
// code that does not ask does not compile.
// `UKL_SHARE_OFF`: a test's, on a backend that does share (CUDA, OpenCL), to run the protocols kept for WebGPU where
// WebGPU does not run (`rerail-tape-format`'s `the_device_reads_16z_through_a_cache_turned_between_dispatches`).
#if defined(UKL_WEBGPU) || defined(UKL_NO_DEVICE_FENCE) || defined(UKL_SHARE_OFF)
#define UKL_SHARE 0
#else
#define UKL_SHARE 1
UKL_INLINE void ukl_share_release() { ukl_msg_fence_device(); }
UKL_INLINE void ukl_share_acquire() { ukl_msg_fence_device(); }
// Both: code written where one fence orders either way (CLIF's `fence`, the reads' generated code).
UKL_INLINE void ukl_share_fence() { ukl_msg_fence_device(); }
#endif

// The common protocol: one flag word that holds the tag once the values are set (`post`), and is seen holding it
// before they are read (`open`).
UKL_INLINE void ukl_msg_post(UklMsg m, UKL_GLOBAL uint32_t* flag, uint32_t tag)
{
    ukl_msg_release(m);
    ukl_atomic_store(flag, tag);
}
UKL_INLINE bool ukl_msg_open(UklMsg m, UKL_GLOBAL uint32_t* flag, uint32_t tag)
{
    if (ukl_atomic_load(flag) != tag)
        return false;
    ukl_msg_acquire(m);
    return true;
}
