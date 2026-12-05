// ukl/msg.h: a message, the one form in which a thread or a group hands data to another (the WebGPU design page,
// "Hand-offs between groups"). Its writer sets its values under a tag, then posts it; its reader opens it under the
// tag it expects and gets each value, either of which may say "not yet" (the reader waits a bounded time, or takes
// its fallback). Every backend keeps one source; each lowers the message to what is correct on it:
//
// - Metal, CUDA, HIP, OpenCL, the CPU's: the values are plain words after one flag word. A post is a device fence,
//   then the tag stored in the flag; an open is the flag loaded, and on its tag a device fence. A get is a plain load.
// - WebGPU: WGSL has no fence, and its atomics are relaxed, which order no word against another; a single word, though,
//   is always read whole. So each value is two words, each its 16-bit half under the 16-bit tag, written and read
//   as atomics: a value is taken only once both of its words carry the tag. Correct under WebGPU's memory model,
//   with no fence and no barrier; a post is nothing, and an open says yes (its gets say whether each value is there).
//
// The rules, the same on every backend:
// - A tag is 1 to 65535. A message's storage is zeroed before its first tag (0 is no tag), and each value is set
//   once a tag. A tag may follow another in the same storage; a reader of the old tag then gets "not yet".
// - The writer's sets are done before its post: one thread's own, or a group's after a group barrier, its one
//   thread posting.
// - Storage: `UKL_MSG_WORDS(n)` words for `n` values.
#pragma once
#include <ukl/backend.h>

typedef struct {
    UKL_GLOBAL uint32_t* w;
} UklMsg;

UKL_INLINE UklMsg ukl_msg(UKL_GLOBAL uint32_t* w)
{
    UklMsg m;
    m.w = w;
    return m;
}

#if defined(UKL_WEBGPU)
#define UKL_MSG_WORDS(n) (2u * (n))

UKL_INLINE void ukl_msg_set(UklMsg m, uint32_t i, uint32_t v, uint32_t tag)
{
    uint32_t t = tag << 16;
    ukl_atomic_store(&m.w[2u * i], t | (v & 0xffffu));
    ukl_atomic_store(&m.w[2u * i + 1u], t | (v >> 16));
}
UKL_INLINE void ukl_msg_post(UklMsg m, uint32_t tag)
{
    (void)m;
    (void)tag;
}
UKL_INLINE bool ukl_msg_open(UklMsg m, uint32_t tag)
{
    (void)m;
    (void)tag;
    return true;
}
UKL_INLINE bool ukl_msg_get(UklMsg m, uint32_t i, uint32_t tag, UKL_PRIVATE uint32_t* v)
{
    uint32_t lo = ukl_atomic_load(&m.w[2u * i]), hi = ukl_atomic_load(&m.w[2u * i + 1u]);
    *v = (lo & 0xffffu) | (hi << 16);
    return (lo >> 16) == tag && (hi >> 16) == tag;
}
#else
#define UKL_MSG_WORDS(n) ((n) + 1u)

UKL_INLINE void ukl_msg_set(UklMsg m, uint32_t i, uint32_t v, uint32_t tag)
{
    (void)tag;
    m.w[1u + i] = v;
}
UKL_INLINE void ukl_msg_post(UklMsg m, uint32_t tag)
{
    ukl_fence_device();
    ukl_atomic_store(&m.w[0], tag);
}
UKL_INLINE bool ukl_msg_open(UklMsg m, uint32_t tag)
{
    if (ukl_atomic_load(&m.w[0]) != tag)
        return false;
    ukl_fence_device();
    return true;
}
UKL_INLINE bool ukl_msg_get(UklMsg m, uint32_t i, uint32_t tag, UKL_PRIVATE uint32_t* v)
{
    (void)tag;
    *v = m.w[1u + i];
    return true;
}
#endif
