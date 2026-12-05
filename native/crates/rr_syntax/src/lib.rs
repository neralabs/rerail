//! The rule engine's `.rerail` parser, in a crate of its own so that the parsers' tests can check
//! against it without the engine: a `.rerail` file's statements (`syntax`) and its tree, numbered
//! by the tape's kinds table (`tape`, decision 0061). The engine (`code_rule_dsl::logic::rr`)
//! re-exports both under the same names.

pub mod lean;
#[doc(hidden)]
pub mod lean_scalar;
mod micro;
pub mod syntax;
pub mod tape;

/// The tape's format and its in-place readers (`f16`, `tape::Tape`), for the readers of this crate's tapes.
pub use rerail_tape_format as tape_format;

/// A `.rerail` file that does not parse: the engine's `Error::Syntax`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Syntax(String),
}

/// A `.rerail` file's tree, as its tape holds it (decision 0061): its nodes in preorder, comments
/// as extras, and an ERROR leaf for each statement that does not parse: a file the engine refuses
/// to run still has a tape.
///
/// Written by the lean parser (`lean::tape`, docs/parser-generators/30) in `RERAIL_TAPE`'s format (decisions 0140,
/// 0434, 0631, AD-011: `rerail_tape_format::Writer`), each statement's nodes passed to the writer's ops as the parse
/// commits them, with no statements built and no conversion after it. It is `engine_tape`'s tree written by the same
/// ops, byte for byte (`lean_tape_is_the_engines`, every `.rerail` file of the repository and seven cuts of each).
/// `Err` only for a code the language's table lacks.
pub fn tape(src: &str) -> Result<rerail_tape_format::f16::Written, String> {
    lean::tape(src)
}

/// The rr grammar's identity, as a store keys a tape by its content and its grammar (decision 0736, *Operations* §5:
/// "a tape by (content, grammar)"): its tag, its version and its tape format. The version is the parser's own sources
/// (the lean parser, its scalar and micro-lexers, the tape's kinds and the syntax), hashed: an edit of any of them is
/// another grammar, whose tapes are made again. The format is its family's magic (16's, 16z's or 17's), and the
/// run's format (`RERAIL_TAPE`: 17p, 17, 17b ... lay their tapes apart) is hashed into the version.
pub fn grammar() -> [i64; 3] {
    use sha2::Digest as _;
    let format = rerail_tape_format::Format::from_env();
    let mut h = sha2::Sha256::new();
    h.update(format.name().as_bytes());
    for part in [&include_bytes!("lean.rs")[..], include_bytes!("lean_scalar.rs"), include_bytes!("micro.rs"), include_bytes!("tape.rs"), include_bytes!("syntax.rs")] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    let d: [u8; 32] = h.finalize().into();
    let word = |b: &[u8]| i64::from_le_bytes(b.try_into().expect("eight bytes")) & i64::MAX;
    let magic = match format {
        rerail_tape_format::Format::F16 => rerail_tape_format::f16::MAGIC16,
        rerail_tape_format::Format::F16Z => rerail_tape_format::f16::MAGIC16Z,
        rerail_tape_format::Format::F17(_) => rerail_tape_format::f16::MAGIC17,
    };
    [word(b"rr\0\0\0\0\0\0"), word(&d[..8]), word(magic)]
}

/// [`tape`], written in `room` (`lean::tape_in`): the tape lies where the parser wrote it.
pub fn tape_in(src: &str, format: rerail_tape_format::Format, room: std::sync::Arc<dyn rerail_tape_format::VectorRoom>) -> Result<rerail_tape_format::f16::Written, String> {
    lean::tape_in(src, format, room)
}

/// [`tape_in`], with the deepest the parser's stack of open nodes went (the `parse` operation bounds it).
pub fn tape_in_deep(src: &str, format: rerail_tape_format::Format, room: std::sync::Arc<dyn rerail_tape_format::VectorRoom>) -> Result<(rerail_tape_format::f16::Written, u32), String> {
    lean::tape_in_deep(src, format, room)
}

/// `text` as the lean parser and the engine read what a checker's parser (the generated parser) read, its leaves
/// `(start, end)`: where a string leaf holds a `\\u` escape, its `u` a backslash (an escaped backslash, of the
/// escape's length), and an integer leaf past an `i64` its digits `0…01`. The lean parser writes `Bad` for a `\\u`
/// that is no code point and an integer past an `i64`, as the engine's `unescape` and `parse` refuse them; the
/// generated parser reads a string and a number, as a checker does (decision 0655 step 13). The rest of `text`, and
/// so of the tapes, is the same.
#[cfg(any(test, feature = "test-hooks"))]
pub fn as_lean_reads(text: &str, leaves: impl IntoIterator<Item = (usize, usize)>) -> String {
    let mut b = text.as_bytes().to_vec();
    for (start, end) in leaves {
        if end <= start || end > b.len() {
            continue;
        }
        if b[start] == b'"' {
            let mut esc = false;
            for c in &mut b[start + 1..end - 1] {
                let was = *c;
                if esc && was == b'u' {
                    *c = b'\\';
                }
                esc = !esc && was == b'\\';
            }
        } else if b[start..end].iter().all(u8::is_ascii_digit) && text[start..end].parse::<i64>().is_err() {
            b[start..end - 1].fill(b'0');
            b[end - 1] = b'1';
        }
    }
    String::from_utf8(b).expect("ASCII bytes for ASCII bytes")
}

/// The tree as the statement parser makes it (`syntax::Parser::taped`, flattened): the lean
/// parser's oracle.
pub fn engine_tape(src: &str) -> Vec<tape::Node> {
    let mut parser = syntax::Parser::taped(src);
    // A taped parse reads on past an error; what it could not read is in the tree.
    let _ = parser.statements();
    parser.into_tape().0
}

// The browser build has no JIT: wasm/cranelift-jit stands in under the same name (wasm/README.md).
#[cfg(target_family = "wasm")]
extern crate cranelift_jit_wasm as cranelift_jit;
// cratify: mounts (tools/cratify/mounts.py; generated, do not edit) begin
extern crate self as rerail_rr_syntax;
#[path = "code_rule_dsl"]
pub mod code_rule_dsl {
    #[path = "logic"]
    pub mod logic {
        #[path = "front"]
        pub mod front {
            pub mod ast;
            pub mod name;
            #[allow(unused_imports)]
            use std::collections::{BTreeMap, BTreeSet};
            #[allow(unused_imports)]
            use std::fmt;
            #[allow(unused_imports)]
            pub(in crate::code_rule_dsl) use crate::code_rule_dsl::logic::front::name::Name;
            #[allow(unused_imports)]
            pub(in crate::code_rule_dsl) use crate::code_rule_dsl::logic::front::ast::{AXIS, AggOp, DESCENDANTS, EVERY_KIND, GLOBAL, LIBRARY, LatticeDecl, NEAREST, Native, OPTION_GLOB, QUALIFIERS, RESERVED, SCOPE_NOT, SpanIn, Value, axis, globals, is_axis, is_transduced, near_child, transduced_columns, NEAREST_CHILD, NEAR_CHILD_TYPES};
        }
    }
    #[allow(unused_imports)]
    use napi::Result;
    #[allow(unused_imports)]
    use napi_derive::napi;
    #[allow(unused_imports)]
    use serde_json::Value;
    #[allow(unused_imports)]
    use std::sync::Arc;
}
// cratify: mounts end
