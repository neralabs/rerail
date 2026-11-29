//! JSON's parser in simdjson's structure as Rust (`json_parser/json-simdjson.bitlex`), written by the Bitlex
//! compiler from the grammar, never by hand: tier 1 (`tier1.rs`) from its lexer statements
//! (`rerail_bitlex::bitlex_lex_rust`, simdjson's stage 1: each token's first byte), tier 2 (`tier2.rs`) from its
//! tree rules in one loop (`rerail_bitlex::bitlex_rust::tier2_loop`, simdjson's stage 2), writing format 16.
//! `rerail-parser-tests`' `json_rust_is_current` checks they are the compiler's output, and writes them again with
//! `RERAIL_BLESS=1`; its tests check the tapes against the JIT's.

#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables, unused_assignments)]
mod tier1;

#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables, unused_assignments)]
mod tier2;

pub use tier1::{Carries, LANES, Lexed, PADDING, Rec, SUM_K, SUM_W, TYPE_NAMES, TYPES, Typed, lane_carries, lane_of, Counted, lex, lex_chunked, lex_count, lex_typed, lex_typed_in, stage1_from_best, stage1_sum_best, sum_merge, sum_unit};
/// The code table tier 2's numbers are of: each number's kind, field and supertypes.
pub use tier2::{ENTRIES, WIDTHS};
/// The device program's layout (`<ukl/t2_phases.h>`): its words, its trees' and arrays' numbers.
pub mod layout {
    pub use crate::tier2::{LAY_AROOM, LAY_ARRAYS, LAY_HEAD, LAY_MS, LAY_NA, LAY_NT, LAY_ROOM, LAY_TREES, LAY_WIDTHS, O_AT, O_ANTI, O_CONTAINER, O_DEPTH, O_EITEMS, O_EVENTS, O_FRAMES, O_FRAME_OF, O_HEAD_AT, O_ITEMS, O_KIDS, O_OPENS, O_SHAPE_AT, O_SHIST, O_SK1, O_SK2, O_SSUMS, O_SV1, O_SV2, O_ZITEMS, O_ZKIND, O_ZL, O_ZR, O_ZREP, O_ZSTART, O_ZSTORED, T_B, T_BR, T_P1, T_P3, T_P5, T_P8A, T_P8B, T_PART1, T_Z3, T_ZH, t2_layout};
}
/// Tier 1's passes as UKL, printed from its Rust (decision 0726; `bitlex_lex_rust::ukl`, held by `json_rust_is_current`):
/// kernel `json_t1_lex`, its two phases (`<ukl/lex_run.h>`).
pub const TIER1_UKL: &str = include_str!("tier1.uglykl");
/// Tier 2's passes as UKL, printed from its Rust (decision 0726): kernels `json_t2_tokens`, and tier 2 as phases'
/// `json_t2_phases` and `json_t2_zphases`.
pub const TIER2_UKL: &str = include_str!("tier2.uglykl");

/// Tier 2 from the middle (decision 0726): the walk from any place, and tier 2 as phases over chunks of records.
pub mod middle {
    pub use crate::tier2::{At, CONT, CYCLE, CYCLES, Entry, Frame, NONE, Out, RETS, ROOT, Stop, TOKEN_FIRSTS, Token, each, in_order, token_at, tokens, Order, run_step, write_step, parse_phases, Phases, prefix, STEP_PLACES, STEP_RETS, STEP_CYCLES, STEP_CONT, STEP_CYCLE, STEP_DEPTH};
    /// Tier 2 as phases: each phase's summary and its merge.
    pub mod phases {
        pub use crate::tier2::{B_W, Depth, Event, FRAME_W, Item, Kids, L_E, L_END, L_FO, L_LAST, L_LOW, L_N, L_NET, L_NODES, L_START, LANE_W, Last, SHAPE_W, Shape, STEP_ENDS, STEP_REFUSED, b_check, b_find, b_kind, b_merge, b_run, b_unit, b_write, f_find, lane_cat, lane_unit, part1_merge, part1_sum, part1_unit, shape_words, tree_of};
    }
}

/// The tape of `buf[..n]` into `w` (a format 16 writer of a language whose table is `ENTRIES`), or the byte the parser
/// refused it at (0: tier 1 sends it to tree-sitter). `buf` is the file padded, as simdjson's: `PADDING` spaces after
/// it, so that tier 1 loads each block where it is and tier 2 reads past the last record unchecked.
pub fn parse(buf: &[u8], n: usize, w: &mut rerail_tape_format::f16::Writer) -> Result<(), u32> {
    parse_lexed(buf, &tier1::lex(buf, n), w)
}

/// `parse`'s tier 2 alone, on tier 1's records of `buf` (`lex`).
pub fn parse_lexed(buf: &[u8], lexed: &Lexed, w: &mut rerail_tape_format::f16::Writer) -> Result<(), u32> {
    tier2::parse(buf, lexed, w)
}

/// `src` padded for `parse`: a buffer of it and `PADDING` spaces (a caller that reads files makes its buffer so).
pub fn padded(src: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(src.len() + PADDING);
    b.extend_from_slice(src);
    b.resize(src.len() + PADDING, b' ');
    b
}

#[cfg(test)]
mod tests;
