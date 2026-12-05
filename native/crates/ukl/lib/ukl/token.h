// ukl/token.h: a record's token as the token pass stores it on the device (decision 0726), in one word, and the
// long ones whole. `rerail_simd8::token` is the same format in Rust (its `pack` and `unpack`), for the host.
//
// A token is the token pass's five words: its end, its first node's kind, its nodes, its last node's start, the
// byte it is refused at (`NONE` where it is not; a record no token starts: kind and refusal `NONE`, the rest 0); and
// a sixth the device keeps beside them: 1 where the token is a leaf in its delimiters alone (`leaf_in`'s two nodes, the
// token's and its content's), else 0 (the long pass's region tokens: 0).
// Stored as one word `tokens[r]` (`r` its record's in the lists' shape, its place among the dense tokens in the
// masks'), its low 4 bits its tag:
//   0..12  a token, its kind: bits 4..7 its nodes (0: two, a leaf in its delimiters), 8..15 its last node's start
//          past its own start, 16..31 its end past its start (most tokens: a leaf, or a leaf in its delimiters, short);
//   13     no token;
//   14     refused: bits 4..31 the byte refused at past its start;
//   15     long (a field past its bits): bits 4..31 its slot in the file's long tokens' area.
//
// The long tokens' area: after the tokens' room, `UKL_TOKEN_LONG_WORDS` words a long token, each on its own (a kernel
// over the area alone, launched apart from the token pass, has all it needs): its record's start, its token's place,
// then its five words, then its sixth. The pool's `UKL_LEX_LONGS` counts them; past `UKL_LEX_LONG_ROOM` none is written, and the host
// runs the file again with room for them all.

#pragma once
#include <ukl/lex_pool.h>

#define UKL_TOKEN_KINDS 13u
#define UKL_TOKEN_NONE 13u
#define UKL_TOKEN_REFUSED 14u
#define UKL_TOKEN_LONG 15u
#define UKL_TOKEN_LONG_WORDS 8u

// Byte `q` (below 20) of the 5 little-endian words `w0`..`w4`: a lane block's bytes read once as aligned words (the
// token pass's first bytes), each picked without an array (private byte arrays misread on the M3).
UKL_INLINE uint32_t ukl_w5_byte(uint32_t w0, uint32_t w1, uint32_t w2, uint32_t w3, uint32_t w4, uint32_t q)
{
    uint32_t v = q < 4u ? w0 : q < 8u ? w1 : q < 12u ? w2 : q < 16u ? w3 : w4;
    return (v >> ((q & 3u) * 8u)) & 255u;
}

// Record `r`'s token `t` (its six words), its start `s`, into `tokens` (the file's, `room` words, then the long
// ones), the file's pool `lx`.
UKL_INLINE void ukl_token_put(UklLexPool lx, UKL_GLOBAL uint32_t* tokens, uint32_t room, uint32_t r, uint32_t s, UKL_PRIVATE const uint32_t* t)
{
    const uint32_t none = 0xffffffffu;
    uint32_t w;
    if (t[1] == none && t[4] == none) {
        w = UKL_TOKEN_NONE;
    } else if (t[4] != none && t[4] >= s && t[4] - s < (1u << 28)) {
        w = UKL_TOKEN_REFUSED | ((t[4] - s) << 4);
    } else if (t[4] == none && t[0] >= s && t[0] - s < 65536u && t[3] >= s && t[3] - s < 256u && t[1] < UKL_TOKEN_KINDS && t[2] < 16u) {
        w = t[1] | ((t[5] != 0u && t[2] == 2u ? 0u : t[2]) << 4) | ((t[3] - s) << 8) | ((t[0] - s) << 16);
    } else {
        // The pool is coherent (`UklLexPool`, volatile): OpenCL's C has no overload for it, so it is cast, as at the other
        // atomics on it.
        uint32_t slot = ukl_atomic_add((UKL_GLOBAL uint32_t*)&lx[UKL_LEX_LONGS], 1u);
        w = UKL_TOKEN_LONG | (slot << 4);
        if (slot < lx[UKL_LEX_LONG_ROOM]) {
            UKL_GLOBAL uint32_t* at = tokens + room + UKL_TOKEN_LONG_WORDS * slot;
            at[0] = s;
            at[1] = r;
            for (uint32_t k = 0u; k < 5u; k++)
                at[2u + k] = t[k];
            at[7] = t[5];
        }
    }
    tokens[r] = w;
}
