//! A lean Java parser for the tape alone: tree-sitter-java's tape, as the engine encodes its trees
//! (named-only, decision 0140's writer), written as the parse goes. The same approach as
//! `rerail-python-lean`, `rerail-ecma-lean` and `rerail-rust-lean`: it stands in for tree-sitter
//! where a file parses; a file it cannot read exactly is left to tree-sitter (`Refusal`), which also
//! recovers from errors. There is one behavior: tree-sitter's tape, or a refusal.
//!
//! - **Stage 1** (`block`) gives the lexer its byte classes 64 bytes a step (`rerail-simd8`).
//! - **The lexer** (`lex`) reads a token where the parser asks; every word is a name with a word
//!   code from one hash probe, and the parser decides where it is a keyword (tree-sitter's keyword
//!   extraction). tree-sitter-java has no external scanner.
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
pub const TAPE_TAG: u8 = 18;

/// The line terminators of the language's ecosystem (decision 0612).
pub const TERMINATORS: rerail_tape_format::newlines::Terminators = rerail_tape_format::newlines::Terminators::Newlines;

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
    &["expression"],
    &["expression", "primary_expression"],
    &["_literal", "expression", "primary_expression"],
    &["primary_expression"],
    &["_literal", "primary_expression"],
    &["statement"],
    &["statement", "declaration"],
    &["_unannotated_type"],
    &["_type", "_unannotated_type"],
    &["_type"],
    &["module_directive"],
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

/// The tape of `src`: tree-sitter-java's, as the engine encodes it. `Err` where the parser leaves
/// the file to tree-sitter (a syntax error, a construct it does not read exactly).
pub fn tape(src: &[u8]) -> Result<Tape, Refusal> {
    if src.len() >= u32::MAX as usize / 2 {
        return Err(Refusal::TooLarge);
    }
    parse::parse(src)
}

/// [`tape`], the parser's writer writing to `finish`'s target and finished by it: format 16 or 16z, written by its ops
/// as the parse goes (`Writer::finish_16`, decision 0434).
pub fn tape_into<T>(src: &[u8], finish: &mut dyn rerail_tape_format::Sink<T>) -> Result<T, Refusal> {
    let mut kept = rerail_tape_format::Kept::new(finish);
    tape_into_kept(src, &mut kept).map(|()| kept.take())
}

/// `tape_into` writing through `Sink<()>` (`rerail_tape_format::Kept`): the parse is one instance, compiled in this
/// crate (optimized in dev builds), whatever the caller's output.
#[inline(never)]
fn tape_into_kept(src: &[u8], finish: &mut dyn rerail_tape_format::Sink<()>) -> Result<(), Refusal> {
    if src.len() >= u32::MAX as usize / 2 {
        return Err(Refusal::TooLarge);
    }
    parse::parse_into(src, finish)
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
        assert_eq!(unkey(key(K::LineComment, 0, 0, true)), (K::LineComment as u16, 0, 0, true));
        assert!(key(kinds::LAST, f::VALUE, 9, true) < 1 << 19);
    }

    #[test]
    fn interpolation_drops_lookahead_extras_lexed_past_rbrace() {
        for src in [
            b"class C { String s = STR.\"\\{a}://b\"; }\n".as_slice(),
            b"class C { String s = STR.\"\\{a /* keep */}://b\"; }\n".as_slice(),
            b"class C { String s = STR.\"\"\"\n  \\{a}\n  // c\n  \\{b}\n  \"\"\"; }\n".as_slice(),
            b"class C { String s = STR.\"\\{STR.\"\\{a}://b\"}://c\"; }\n".as_slice(),
        ] {
            let t = tape(src).unwrap_or_else(|e| panic!("expected parse for {:?}: {e:?}", String::from_utf8_lossy(src)));
            assert!(!tape_text(&t).is_empty());
        }
        // Comments inside an interpolation expression stay; `//` in the string body after `}` is not a comment.
        let text = tape_text(&tape(b"class C { String s = STR.\"\\{a /* keep */}://b\"; }\n").unwrap());
        assert!(text.contains("block_comment"), "comment inside interpolation lost:\n{text}");
        assert!(!text.contains("line_comment"), "string body after interpolation lexed as comment:\n{text}");
    }
}
