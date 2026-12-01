// ukl/step.h: a tier 2 walk's state at a place and where it stops, as the generated Rust's `Entry` and `Stop` (decision
// 0726): the printer prints a grammar's `run_step` over these.
//
// An entry: the next record, the last token's end, the levels open, the place. A stop (`kind`): at a place at or past
// its end (`UKL_STEP_AT`), where it closes a level it does not know (`UKL_STEP_READ`: its place then the level's to
// read), the file's end (`UKL_STEP_OK`), or its refusal at byte `err` (`UKL_STEP_ERR`).

#pragma once
#include <ukl/backend.h>

// A walk that keeps the token pass's answers reads a token itself only where there is none: the token's walk then, a
// function of its own (`UKL_ONCE`: compiled once and called; a kernel may define it as `UKL_INLINE`).
#ifndef UKL_KNOWN_WALK
#define UKL_KNOWN_WALK UKL_ONCE
#endif
// A token's walk past the token pass's answer of one or two nodes (`short`): a string with escapes. Out of line on every
// back end, called on copies of the walk's state (the printer's), so a kernel that inlines its walks keeps their state
// in registers.
#ifndef UKL_RARE_WALK
#define UKL_RARE_WALK UKL_ONCE
#endif
// A walk's step (`run_step`) run from a kernel's loop: a function of its own, compiled once and called. Its exits are
// many (a return a place's refusal): inlined into the kernel, Part 1's had 287 loop exits, past the 255 the Apple G13
// back end numbers (decision 0672).
#ifndef UKL_STEP_FN
#define UKL_STEP_FN UKL_ONCE
#endif

#define UKL_STEP_AT 0u
#define UKL_STEP_READ 1u
#define UKL_STEP_OK 2u
#define UKL_STEP_ERR 3u

typedef struct UklStepEntry {
    uint32_t i;
    uint32_t e;
    uint32_t depth;
    uint32_t st;
} UklStepEntry;

typedef struct UklStepStop {
    uint32_t kind;
    UklStepEntry en;
    uint32_t err;
} UklStepStop;

UKL_INLINE UklStepEntry ukl_step_entry(uint32_t i, uint32_t e, uint32_t depth, uint32_t st)
{
    UklStepEntry en;
    en.i = i;
    en.e = e;
    en.depth = depth;
    en.st = st;
    return en;
}
UKL_INLINE UklStepStop ukl_step_of(uint32_t kind, UklStepEntry en, uint32_t err)
{
    UklStepStop r;
    r.kind = kind;
    r.en = en;
    r.err = err;
    return r;
}
UKL_INLINE UklStepStop ukl_step_at(uint32_t i, uint32_t e, uint32_t depth, uint32_t st) { return ukl_step_of(UKL_STEP_AT, ukl_step_entry(i, e, depth, st), 0u); }
UKL_INLINE UklStepStop ukl_step_read(uint32_t i, uint32_t e, uint32_t depth, uint32_t st) { return ukl_step_of(UKL_STEP_READ, ukl_step_entry(i, e, depth, st), 0u); }
UKL_INLINE UklStepStop ukl_step_ok(void) { return ukl_step_of(UKL_STEP_OK, ukl_step_entry(0u, 0u, 0u, 0u), 0u); }
UKL_INLINE UklStepStop ukl_step_err(uint32_t x) { return ukl_step_of(UKL_STEP_ERR, ukl_step_entry(0u, 0u, 0u, 0u), x); }
