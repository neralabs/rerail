// ukl/uglycl/gate.h: UglyCL's gate (decision 0731 §2), its interpreter: a stack machine of u32s over the run's
// control words (`rerail_uglycl::gate`, whose reference is `gate::run_in`). One definition, run by UglyCL's own kernel
// (`ukl/uglycl.h`'s `uglycl_gate`) and by the delta operation `uglycl_gate` (the delta executor's programs).

#pragma once
#include <ukl/bits.h>

// The gate's operations (`rerail_uglycl::gate`).
#define UGLYCL_END 0u
#define UGLYCL_CONST 1u
#define UGLYCL_LOAD 2u
#define UGLYCL_STORE 3u
#define UGLYCL_ADD 4u
#define UGLYCL_SUB 5u
#define UGLYCL_MUL 6u
#define UGLYCL_DIV 7u
#define UGLYCL_CEILDIV 8u
#define UGLYCL_MIN 9u
#define UGLYCL_MAX 10u
#define UGLYCL_LT 11u
#define UGLYCL_LE 12u
#define UGLYCL_EQ 13u
#define UGLYCL_NE 14u
#define UGLYCL_GT 15u
#define UGLYCL_GE 16u
#define UGLYCL_AND 17u
#define UGLYCL_OR 18u
#define UGLYCL_NOT 19u
// The gate's stack (`gate::STACK`): the host checks every program's depth before it is run (`gate::depth`), and
// every slot it names against the control words.
#define UGLYCL_STACK 16u

UKL_INLINE uint32_t uglycl_op(uint32_t op, uint32_t a, uint32_t b)
{
    switch (op) {
    case UGLYCL_ADD: return a + b;
    case UGLYCL_SUB: return a - b;
    case UGLYCL_MUL: return a * b;
    case UGLYCL_DIV: return b == 0u ? 0u : a / b;
    case UGLYCL_CEILDIV: return b == 0u ? 0u : a / b + (a % b != 0u ? 1u : 0u);
    case UGLYCL_MIN: return a < b ? a : b;
    case UGLYCL_MAX: return a > b ? a : b;
    case UGLYCL_LT: return a < b ? 1u : 0u;
    case UGLYCL_LE: return a <= b ? 1u : 0u;
    case UGLYCL_EQ: return a == b ? 1u : 0u;
    case UGLYCL_NE: return a != b ? 1u : 0u;
    case UGLYCL_GT: return a > b ? 1u : 0u;
    case UGLYCL_GE: return a >= b ? 1u : 0u;
    case UGLYCL_AND: return a != 0u && b != 0u ? 1u : 0u;
    case UGLYCL_OR: return a != 0u || b != 0u ? 1u : 0u;
    default: return 0u;
    }
}

// The gate's code run: its word `i` `CODE(i)` (`n` of them), control word `v` `CTL(v)` (an lvalue; `words` of them).
// `why` is set to how it stopped (`gate::Fault`'s kind): 0 at its end; 1 an operation it has none of; 2 an operation
// without its operand; 3 its stack past `UGLYCL_STACK` or below none; 4 a control word past `words`. A fault stops it
// where it is, every word written before it kept.
#define UGLYCL_GATE_RUN(CODE, n, CTL, words, why)                                                                       \
    do {                                                                                                               \
        uint32_t st_[UGLYCL_STACK];                                                                                    \
        uint32_t d_ = 0u, i_ = 0u;                                                                                     \
        (why) = 0u;                                                                                                    \
        while (i_ < (n)) {                                                                                             \
            uint32_t op_ = CODE(i_);                                                                                   \
            if (op_ == UGLYCL_CONST || op_ == UGLYCL_LOAD || op_ == UGLYCL_STORE) {                                    \
                if (i_ + 1u >= (n)) { (why) = 2u; break; }                                                             \
                uint32_t v_ = CODE(i_ + 1u);                                                                           \
                i_ += 2u;                                                                                              \
                if (op_ == UGLYCL_STORE) {                                                                             \
                    if (d_ == 0u) { (why) = 3u; break; }                                                               \
                    d_ -= 1u;                                                                                          \
                    if (v_ >= (words)) { (why) = 4u; break; }                                                          \
                    CTL(v_) = st_[d_];                                                                                 \
                } else {                                                                                               \
                    if (d_ == UGLYCL_STACK) { (why) = 3u; break; }                                                     \
                    if (op_ == UGLYCL_LOAD && v_ >= (words)) { (why) = 4u; break; }                                    \
                    st_[d_] = op_ == UGLYCL_CONST ? v_ : CTL(v_);                                                      \
                    d_ += 1u;                                                                                          \
                }                                                                                                      \
                continue;                                                                                              \
            }                                                                                                          \
            i_ += 1u;                                                                                                  \
            if (op_ == UGLYCL_NOT) {                                                                                   \
                if (d_ == 0u) { (why) = 3u; break; }                                                                   \
                st_[d_ - 1u] = st_[d_ - 1u] == 0u ? 1u : 0u;                                                           \
            } else if (op_ >= UGLYCL_ADD && op_ <= UGLYCL_OR) {                                                        \
                if (d_ < 2u) { (why) = 3u; break; }                                                                    \
                d_ -= 1u;                                                                                              \
                st_[d_ - 1u] = uglycl_op(op_, st_[d_ - 1u], st_[d_]);                                                  \
            } else {                                                                                                   \
                (why) = 1u;                                                                                            \
                break;                                                                                                 \
            }                                                                                                          \
        }                                                                                                              \
    } while (false)
