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

pub use tier1::{Carries, LANES, LANE_ESCAPED, LANE_INSIDE, Lexed, PADDING, Rec, BEARS, LONG, SLOTS, SUM_K, SUM_W, TYPE_NAMES, TYPES, Typed, lane_carries, lane_of, Counted, lex, lex_chunked, lex_count, lex_typed, lex_typed_in, stage1_from_best, stage1_sum_best, sum_merge, sum_unit, w16, w32, w64};
/// The code table tier 2's numbers are of: each number's kind, field and supertypes.
pub use tier2::{ENTRIES, WIDTHS};
/// The names of `ENTRIES`' kinds and fields, by id (the generator's ids).
pub use tier2::{FIELD_NAMES, KIND_NAMES};
/// The number's check and its automaton (`bitlex_check_rust`), and the string's piece: the long pass walks a long
/// token's pieces by them.
pub use tier2::{BRACKET, BRACKET_BITS, LONG_SUM_WORDS, NUMBER_FINAL, check_number, number_step, string_piece};
/// Tier 1's passes as UKL, printed from its Rust (decision 0726; `bitlex_lex_rust::ukl`, held by `json_rust_is_current`):
/// kernels `json_t1_sum` and `json_t1_write`, its two phases (`<ukl/lex_run.h>`).
pub const TIER1_UKL: &str = include_str!("tier1.uglykl");
/// Tier 2's passes as UKL, printed from its Rust (decision 0726): kernel `json_t2_tokens`.
pub const TIER2_UKL: &str = include_str!("tier2.uglykl");

/// Tier 2 from the middle (decision 0726): the walk from any place.
pub mod middle {
    pub use crate::tier2::{At, CONT, CYCLE, CYCLES, Entry, Frame, NONE, Out, RETS, ROOT, Stop, TOKEN_FIRSTS, Token, each, in_order, Order, token_at, tokens, run_step, write_step, STEP_PLACES, STEP_RETS, STEP_CYCLES, STEP_CONT, STEP_CYCLE, STEP_DEPTH, STEP_CLASS, STEP_CLASSES, STEP_TABLE, STEP_REACH, STEP_REACH_MAX, STEP_OPENS_MAX, STEP_CLOSES_MAX, STEP_POP, STEP_OP_CHILD, STEP_OP_CHILD_PREV, STEP_OP_OPEN, STEP_OP_CLOSE, STEP_OP_TOKEN, STEP_CHECK_DEPTH_MAX, STEP_CHECK_DEPTH_POS, STEP_CHECK_END, STEP_CHECK_LAST, STEP_ARGS, STEP_E, STEP_END, STEP_END_ARGS, STEP_TOKEN_CODES, STEP_TOKEN_CHILD, STEP_END_E, STEP_END_TOKEN, STEP_END_RECORD, STEP_END_FILE, STEP_E_KEEP, STEP_E_TOKEN, STEP_E_RECORD};
}

/// The tape of `buf[..n]` into `w` (a format 16 writer of a language whose table is `ENTRIES`), or the byte the parser
/// refused it at (0: tier 1 sends it to tree-sitter). `buf` is the file padded, as simdjson's: `PADDING` spaces after
/// it, so that tier 1 loads each block where it is and tier 2 reads past the last record unchecked.
pub fn parse(buf: &[u8], n: usize, w: &mut rerail_tape_format::f16::Writer) -> Result<(), u32> {
    parse_lexed(buf, &tier1::lex(buf, n), w)
}

/// `parse`, into a writer of another language: `numbers` is its number of each of `ENTRIES`'.
pub fn parse_numbered(buf: &[u8], n: usize, w: &mut rerail_tape_format::f16::Writer, numbers: &[u32]) -> Result<(), u32> {
    tier2::parse(buf, &tier1::lex(buf, n), w, numbers)
}

/// `parse`'s tier 2 alone, on tier 1's records of `buf` (`lex`).
pub fn parse_lexed(buf: &[u8], lexed: &Lexed, w: &mut rerail_tape_format::f16::Writer) -> Result<(), u32> {
    tier2::parse(buf, lexed, w, &[])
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
