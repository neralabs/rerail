//! A lean Go parser for the tape alone: tree-sitter-go's tape, as the engine encodes its trees
//! (named-only, decision 0140's writer), written as the parse goes. The same approach as
//! `rerail-java-lean` and `rerail-rust-lean`: it stands in for tree-sitter where a file parses; a
//! file it cannot read exactly is left to tree-sitter (`Refusal`), which also recovers from errors.
//! There is one behavior: tree-sitter's tape, or a refusal.
//!
//! - **Stage 1** (`block`) gives the lexer its byte classes 64 bytes a step (`rerail-simd8`).
//! - **The lexer** (`lex`) reads a token where the parser asks; every word is a name with a word
//!   code from one probe of the keyword switch, and the parser decides where it is a keyword
//!   (tree-sitter's keyword extraction). Each token says where a `\n` before it is: Go's
//!   terminator, a token where the parse state takes one. tree-sitter-go has no external scanner.
//! - **The parser** (`parse`) is recursive descent, writing each node in preorder as it opens, with
//!   its code (kind, field, supertypes); a node found after its first child (an operator after its
//!   left operand) is put before it (`Writer::insert`). Only the tokens tree-sitter's tape stores
//!   are written: the engine's implied-token automata say which (`kinds::DROPPED`, and a gap's
//!   delimiters by its shape).
//! - **Extras** (comments) are written when the parse next opens a node or reads a token, at the
//!   node then open.
//!
//! A node's key is the parser's own (`key`): a kind from `KINDS`, a field from `FIELDS`, a set of
//! supertypes from `CLASSES`, and the extra flag. The engine maps each to its grammar's ids by name.

mod block;
mod kinds;
mod lex;
mod parse;

#[cfg(test)]
mod oracle;

pub use kinds::{FIELDS, K, KINDS, f};
pub use lex::Refusal;
/// A tape this crate writes (`tape`): format 16 in its language's table, numbered by names (`sink`; decision 0631).
pub type Tape = rerail_tape_format::f16::Finished;

/// The language's tape tag.
pub const TAPE_TAG: u8 = 27;

/// The line terminators of the language's ecosystem (decision 0612).
pub const TERMINATORS: rerail_tape_format::newlines::Terminators = rerail_tape_format::newlines::Terminators::Lf;

/// Key `key`'s names, as the grammar names them: what its number in its language's table is found by (decision
/// 0631; `sink`, and the engine's `formats::lean_named`). `None` for a key the parser does not write.
pub fn names(key: u32) -> Option<rerail_tape_format::KeyNames> {
    let (kind, field, class, extra) = unkey(key);
    let (kind, named) = *KINDS.get(usize::from(kind))?;
    Some(rerail_tape_format::KeyNames {
        kind,
        named,
        field: FIELDS.get(usize::from(field)).copied()?,
        flags: if extra { rerail_tape_format::CODE_EXTRA } else { 0 },
        classes: if extra { &[] } else { CLASSES.get(usize::from(class)).copied()? },
    })
}

/// The crate's own sink (decision 0631): format 16, each key numbered in the language's table by its names (`names`),
/// as the engine numbers the parser's keys (its `formats::lean_named`): one numbering, so the tapes are the same.
pub fn sink() -> rerail_tape_format::Named {
    rerail_tape_format::Named::new(TAPE_TAG, TERMINATORS, names)
}

/// `sink`'s tape: its tree is the language's (a code its table lacks is the parser's bug).
pub(crate) fn written(t: Result<Tape, String>) -> Tape {
    t.unwrap_or_else(|e| panic!("the parser's tree is no format 16 tape of its language's table: {e}"))
}

/// The supertype sets a node is in, as the tape names them (in the tape's order).
pub const CLASSES: &[&[&str]] = &[
    &[],
    &["_expression"],
    &["_simple_type"],
    &["_statement"],
    &["_simple_statement"],
    &["_statement", "_simple_statement"],
];

/// The supertype-set value that marks an extra (a comment: no field, no supertypes). The writer's
/// keys are 19 bits: kind 9, field 6, set 4.
pub const EXTRA_CLASS: u8 = 15;

/// A node's key in the writer: its kind, field, supertype set (`CLASSES`), and the extra flag (set
/// `EXTRA_CLASS`).
#[inline(always)]
pub const fn key(kind: K, field: u8, class: u8, extra: bool) -> u32 {
    let class = if extra { EXTRA_CLASS } else { class };
    kind as u32 | (field as u32) << 9 | (class as u32) << 15
}

/// A key's kind, field, supertype set and extra flag (`key`'s inverse).
pub const fn unkey(key: u32) -> (u16, u8, u8, bool) {
    let class = ((key >> 15) & 0xf) as u8;
    let extra = class == EXTRA_CLASS;
    ((key & 0x1ff) as u16, ((key >> 9) & 0x3f) as u8, if extra { 0 } else { class }, extra)
}

/// The tape of `src`: tree-sitter-go's, as the engine encodes it. `Err` where the parser leaves
/// the file to tree-sitter (a syntax error, a construct it does not read exactly).
pub fn tape(src: &[u8]) -> Result<Tape, Refusal> {
    tape_within(src, &|| false)
}

/// [`tape`] within `budget` (`true`: spent): a parse past its budget, or one buffering more tokens
/// than the file has bytes, is refused (`Refusal::Stopped`).
pub fn tape_within(src: &[u8], budget: &dyn Fn() -> bool) -> Result<Tape, Refusal> {
    if src.len() >= u32::MAX as usize / 2 {
        return Err(Refusal::TooLarge);
    }
    parse::parse(src, rerail_tape_format::guard::Guard::new(src.len(), budget))
}

/// [`tape`], the parser's writer writing to `finish`'s target and finished by it: format 16 or 16z, written by its ops
/// as the parse goes (`Writer::finish_16`, decision 0434).
pub fn tape_into<T>(src: &[u8], finish: &mut dyn rerail_tape_format::Sink<T>) -> Result<T, Refusal> {
    if src.len() >= u32::MAX as usize / 2 {
        return Err(Refusal::TooLarge);
    }
    parse::parse_into(src, finish)
}

/// The tokens of `src`, lexed alone (no parse), as the parser's buffer lexes them: their count,
/// and comments; `None` where the lexer refuses one. For the cost examples (`*_costs lex`).
#[doc(hidden)]
pub fn lex_only(src: &[u8]) -> Option<(usize, usize)> {
    let lx = lex::Lexer::new(src);
    let (mut at, mut n, mut extras, mut toks) = (0, 0, Vec::new(), Vec::with_capacity(16));
    loop {
        toks.clear();
        at = lx.run(at, &mut extras, &mut toks, 16);
        n += toks.len();
        match toks.last() {
            Some(t) if t.kind == lex::T::Eof && t.word == u8::MAX => return None,
            Some(t) if t.kind == lex::T::Eof => return Some((n, extras.len())),
            _ => {}
        }
    }
}

/// A tape as plain text, as the engine's `python_tape_plain` writes one (the oracle's form): a node
/// a line, indented by depth, its kind, field, flags, supertypes and span.
pub fn tape_text(tape: &Tape) -> String {
    tape.tape.text().unwrap_or_else(|e| panic!("a tape this crate wrote: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_fit_the_keys() {
        assert!(KINDS.len() < 512 && FIELDS.len() <= 64 && CLASSES.len() < EXTRA_CLASS as usize);
        assert_eq!(KINDS.len(), kinds::LAST as usize + 1);
        assert_eq!(unkey(key(K::Identifier, f::NAME, 6, false)), (K::Identifier as u16, f::NAME, 6, false));
        assert_eq!(unkey(key(K::Comment, 0, 0, true)), (K::Comment as u16, 0, 0, true));
        assert!(key(kinds::LAST, f::VALUE, 9, true) < 1 << 19);
    }

    #[test]
    fn type_instantiation_requires_a_type_operand() {
        // Fuzz regression: `y[xi,]` parses `y` as an identifier first; `literal_type` must rekind it to
        // `type_identifier` (and refuse non-type operands) before wrapping under `field('type', $._type)` of
        // `type_instantiation_expression` (key 0x3e49 is absent from format-16 table 27.tsv).
        let src = b"package a\n\nvar (\n\ta = F[int](x)\n\tb = pkg.F[T](x)\n\tc = f(y[xi,] )\n\td = G[:pkg.T](x, y)\n\te1= (*T)(p)\nTide\tm = a[1:2:3]\n\tn = x.(T)\n)\n";
        let t = tape(src).expect("valid Go type instantiation rekinded to type_identifier");
        let text = tape_text(&t);
        assert!(text.contains("type_instantiation_expression"), "{text}");
        assert!(tape(b"package a\nvar x = f()[T, U]\n").is_err());
    }
}
