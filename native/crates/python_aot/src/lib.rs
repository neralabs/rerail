//! Python's parser as Rust, written by the Bitlex compiler from the grammar, never by hand: tier 1
//! (`tier1.rs`) from the lexer's statements (`rerail_bitlex::bitlex_lex_rust`), tier 2
//! (`tier2.rs`) from the tree rules (`rerail_bitlex::bitlex_rust`).
//! `rerail-python-parser`'s `rust_is_current` test checks they are the compiler's output, and
//! writes them again with `RERAIL_BLESS=1`. Tier 1 reads the bytes and writes the records (each
//! token's first and last byte and its code); tier 2 reads them and writes the tape.
//! `rerail-python-parser`'s tests read every text they check through it too, against the lean
//! parser's tape, and tier 1's records against the interpreter's.

#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables)]
mod tier1;

#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables)]
mod tier2;

pub use tier1::{DERIVED, Entry, IN_FLIGHT, Lexed, PADDING, Rec, SPANNED, Summary, UNRECORDED, apply, carried, code_at, compose, derived, entries, entries_waits, lex, lex_chunked, serial_entries, spanned, summaries};
/// The lexer of strata (decisions 0698, 0732), written by the compiler as tier 1's records in layers of masks.
pub use tier1::strata;
/// The supertypes a key's class bits name (`rerail_tape_format::Writer::classes`), ascending.
pub use tier2::SUPERS;

/// The tape of `buf[..n]`, written to `finish`'s target and finished by it (decision 0434), or the byte the parser
/// refused it at (0: tier 1 sends it to tree-sitter). `buf` is the file padded, as simdjson's: `PADDING` spaces after
/// it (`padded`), so that tier 1 loads each block where it is. Each code's key is the parser's (`unkey`), which the
/// sink numbers by its names (decision 0631).
pub fn parse<F: rerail_tape_format::Finish>(buf: &[u8], n: usize, finish: &mut F) -> Result<F::Out, u32> {
    tier2::parse(&buf[..n], &tier1::lex(buf, n), finish)
}

/// `src` padded for `parse`: a buffer of it and `PADDING` spaces (a caller that reads files makes its buffer so).
pub fn padded(src: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(src.len() + PADDING);
    b.extend_from_slice(src);
    b.resize(src.len() + PADDING, b' ');
    b
}

/// A key's kind and field (the grammar's ids), its flags (`CODE_EXTRA`), and the supertypes its class bits name
/// (bit `CLASS_SHIFT + j`: `SUPERS[j]`), ascending.
pub fn unkey(key: u32) -> (u16, u16, u8, impl Iterator<Item = u16>) {
    use rerail_tape_format::{CLASS_SHIFT, KIND_BITS};
    let classes = (0..SUPERS.len()).filter(move |&j| key >> (CLASS_SHIFT + j as u32) & 1 != 0).map(|j| SUPERS[j]);
    ((key & ((1 << KIND_BITS) - 1)) as u16, (key >> KIND_BITS & 0x3f) as u16, (key >> 16 & 0x7) as u8, classes)
}
