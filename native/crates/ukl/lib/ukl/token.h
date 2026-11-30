// ukl/token.h: a record's token as the token pass stores it on the device (decision 0726), in two words, and the
// long ones whole. `rerail_simd8::token` is the same format in Rust (its `pack` and `unpack`), for the host.
//
// A token is the token pass's five words: its end, its first node's kind, its nodes, its last node's start, the
// byte it is refused at (`NONE` where it is not; a record no token starts: kind and refusal `NONE`, the rest 0).
// Stored at record `r`'s two words `tokens[2r..]`, the second's low byte its tag:
//   0..0xfc  a token: word 0 its end and its last node's start past its own start (16 bits each), word 1 its kind
//            and its nodes (24 bits, from bit 8);
//   0xfd     refused: word 0 the byte refused at past its start;
//   0xfe     no token;
//   0xff     long (a field past its bits): word 0 its slot among the file's long tokens, five words each after the
//            records' (the pool's `UKL_LEX_LONGS` counts them; past `UKL_LEX_LONG_ROOM` none is written, and the
//            host runs the file again with room for them all).

#pragma once
#include <ukl/lex_pool.h>

#define UKL_TOKEN_REFUSED 0xfdu
#define UKL_TOKEN_NONE 0xfeu
#define UKL_TOKEN_LONG 0xffu

// Record `r`'s token `t` (its five words), its start `s`, into `tokens` (the file's, `room` records' two words, then
// the long ones), the file's pool `lx`.
// Byte `q` (below 20) of the 5 little-endian words `w0`..`w4`: a lane block's bytes read once as aligned words (the
// token pass's first bytes), each picked without an array (private byte arrays misread on the M3).
UKL_INLINE uint32_t ukl_w5_byte(uint32_t w0, uint32_t w1, uint32_t w2, uint32_t w3, uint32_t w4, uint32_t q)
{
    uint32_t v = q < 4u ? w0 : q < 8u ? w1 : q < 12u ? w2 : q < 16u ? w3 : w4;
    return (v >> ((q & 3u) * 8u)) & 255u;
}

UKL_INLINE void ukl_token_put(UklLexPool lx, UKL_GLOBAL uint32_t* tokens, uint32_t room, uint32_t r, uint32_t s, UKL_PRIVATE const uint32_t* t)
{
    const uint32_t none = 0xffffffffu;
    uint32_t w0, w1;
    if (t[1] == none && t[4] == none) {
        w0 = 0u;
        w1 = UKL_TOKEN_NONE;
    } else if (t[4] != none && t[4] >= s) {
        w0 = t[4] - s;
        w1 = UKL_TOKEN_REFUSED;
    } else if (t[4] == none && t[0] >= s && t[0] - s < 65536u && t[3] >= s && t[3] - s < 65536u && t[1] < UKL_TOKEN_REFUSED && t[2] < (1u << 24)) {
        w0 = (t[0] - s) | ((t[3] - s) << 16);
        w1 = t[1] | (t[2] << 8);
    } else {
        uint32_t slot = ukl_atomic_add(&lx[UKL_LEX_LONGS], 1u);
        w0 = slot;
        w1 = UKL_TOKEN_LONG;
        if (slot < lx[UKL_LEX_LONG_ROOM])
            for (uint32_t k = 0u; k < 5u; k++)
                tokens[2u * room + 5u * slot + k] = t[k];
    }
    tokens[2u * r] = w0;
    tokens[2u * r + 1u] = w1;
}
