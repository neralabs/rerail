//! `core.rerail`'s base relations (decision 0046), as `docs/rule-syntax/lib/core.rerail` states them, read off the same
//! core facts as T's (`super`): what a node's own text and children say, per language.
//!
//! - **Lines** (`Lines`): a document's line starts, by the terminators the tools count: `\n`, `\r\n` and a lone
//!   `\r` for Python (CPython's tokenizer, Ruff), `\n` elsewhere (tree-sitter, ESLint). `line`, `end_line`, `col`,
//!   `src_line` and `line_count` all read it, so they agree.
//! - **Spans** past the nodes: a document's anonymous tokens, its whole text (`source`) and each line
//!   (`src_line`), numbered after its nodes, so `text`, `line`, `end_line`, `col` and `docof` take either.
//! - **Literals** (`literal`): `str`, `strprefix`, `value`, `value_type`, `name` and `comment` of a node,
//!   from its kind and its text alone. Python strings decode as the engine's Python values do
//!   (`value::python::str_value`); JavaScript strings as ECMAScript's (`value::ecma`); the others by the common
//!   escapes, as rrlab's extractor does (`docs/rule-syntax/tools/rrlab`).
//! - **`str_part`** (Python): the str constants CPython builds from a literal, pieces split at an f-string's
//!   fields.

use crate::code_rule_dsl::facts::core::FactsIn;
use rerail_blocks::vector::Vector;
use super::{Dialect, Projected, Relation};

/// What a family reads of its own documents' core.rerail facts, registered at load by the crate that knows it: the
/// literals it decodes itself, its syntax verdict, and its strings' constant parts. Defaults: the common reading.
pub trait DialectFacts: Send + Sync {
    /// The literal facts of a node of `kind` with source `text`, where the family reads them itself (`.rerail`'s);
    /// `None`: the common reading.
    fn literal(&self, kind: &str, text: &str) -> Option<Literal> {
        let _ = (kind, text);
        None
    }
    /// A string literal's decoded body (`prefix` its letters, lowercased), where the family decodes it itself.
    fn string_body(&self, prefix: &str, text: &str) -> Option<String> {
        let _ = (prefix, text);
        None
    }
    /// Each node's value, by node id, of a document of tape tag `tag` and text `source`, where the family's parser
    /// gives values the node's text does not (a format string's: `literal::format_tape::values`).
    fn node_values(&self, tag: u8, source: &str) -> Vec<Option<(String, &'static str)>> {
        let _ = (tag, source);
        Vec::new()
    }
    /// A document's syntax verdict where the family gives its own (`verdict`); `None`: the tree's first error.
    fn verdict(&self, f: FactsIn<'_>) -> Option<Result<Option<(u32, String)>, String>> {
        let _ = f;
        None
    }
    /// The constant parts of the string literal at `local` (`str_part`; `words`: for `str_part_word`), as
    /// (value, node, spec, offset).
    fn str_parts(&self, p: &Projected, dialect: &Dialect, local: u32, words: bool) -> Vec<(String, i64, u8, usize)> {
        let _ = (p, dialect, local, words);
        Vec::new()
    }
    /// Whether `c` is a word character of `str_part_word`'s words.
    fn is_word(&self, c: u32) -> bool {
        char::from_u32(c).is_some_and(char::is_alphanumeric)
    }
}

static DIALECT_FACTS: [std::sync::OnceLock<&'static dyn DialectFacts>; Family::COUNT] =
    [const { std::sync::OnceLock::new() }; Family::COUNT];

/// Registers `family`'s reading of its facts; the first registration holds.
pub fn register_dialect_facts(family: Family, facts: &'static dyn DialectFacts) {
    let _ = DIALECT_FACTS[family as usize].set(facts);
}

/// `family`'s registered reading, if any.
fn dialect_facts(family: Family) -> Option<&'static dyn DialectFacts> {
    DIALECT_FACTS[family as usize].get().copied()
}
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

/// A document's text may be long: `text` holds a node's when it is at most this many bytes, or the node is
/// token-like (a leaf, a comment, a string literal). Longer texts have no symbol: interning them all is
/// `O(bytes × depth)` per file, and a test on them is the text layer's file scan (decision 0042 §3).
pub const TEXT_INLINE: usize = 256;

/// A language's literal and line rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Python,
    Ecma,
    Php,
    Rust,
    /// `.rerail` rule files (decision 0061).
    Rr,
    /// Python's format strings (decision 0176): `percent-format` and `brace-format` guests.
    Format,
    Other,
}

impl Family {
    /// How many families there are.
    const COUNT: usize = 7;

    pub(super) fn of(label: Option<&str>) -> Self {
        match label {
            Some("python") => Self::Python,
            Some("javascript" | "typescript" | "tsx" | "vue") => Self::Ecma,
            Some("php" | "blade") => Self::Php,
            Some("rust") => Self::Rust,
            Some("rr") => Self::Rr,
            Some("percent-format" | "brace-format" | "eslint-directive") => Self::Format,
            _ => Self::Other,
        }
    }
}

/// Where a document's lines end in a run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breaks {
    /// `\n`, a `\r` before it left out of the line's text: a document read as text, and the languages below do not
    /// name.
    Newline,
    /// `\r\n`, a lone `\r` and `\n` (Ruff's).
    Python,
    /// `\r\n`, a lone `\r`, `\n`, U+2028 and U+2029: where the dialect's adapter declares ESLint's terminators
    /// (`lines::Terminators::Eslint`), as the JSON engine's spans and ESLint count its lines.
    Eslint,
}

impl Breaks {
    /// The lines of a document in `dialect` (`None`: read as text).
    #[allow(dead_code)]
    pub(super) fn of(dialect: Option<&Dialect>) -> Self {
        match dialect {
            Some(d) if super::from_tape_tag(d.tag).map(crate::code_rule_dsl::lines::terminators) == Some(crate::code_rule_dsl::lines::Terminators::Eslint) => Self::Eslint,
            Some(d) if d.family == Family::Python => Self::Python,
            _ => Self::Newline,
        }
    }

    /// The terminator at byte `i` of `b`: where the line's text ends and the next line starts.
    fn at(self, b: &[u8], i: usize) -> Option<(usize, usize)> {
        let length = match (b[i], b.get(i + 1)) {
            (b'\r', Some(b'\n')) => 2,
            (b'\n', _) => 1,
            (b'\r', _) if self != Self::Newline => 1,
            // U+2028 and U+2029: E2 80 A8 and E2 80 A9.
            (0xE2, Some(0x80)) if self == Self::Eslint && matches!(b.get(i + 2), Some(0xA8 | 0xA9)) => 3,
            _ => return None,
        };
        Some((i, i + length))
    }
}

/// A document's lines: where each starts and where its text ends (before its terminator).
pub struct Lines {
    source: std::sync::Arc<String>,
    breaks: Breaks,
    index: std::sync::OnceLock<LineIndex>,
}
struct LineIndex {
    starts: Vec<u32>,
    ends: Vec<u32>,
}

impl Lines {
    /// Python `str.splitlines()` line boundaries (`clone_line`): CRLF is one boundary; LF, CR, VT, FF, FS, GS, RS,
    /// NEL, U+2028 and U+2029 also split; empty input yields no lines and a terminal boundary adds no trailing line.
    fn split_python(src: &str) -> impl Iterator<Item = &str> {
        let mut chars = src.char_indices().peekable();
        let mut start = 0;
        std::iter::from_fn(move || {
            while let Some((at, c)) = chars.next() {
                if matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}') {
                    let line = &src[start..at];
                    start = at + c.len_utf8();
                    if c == '\r' && chars.peek().is_some_and(|(_, c)| *c == '\n') {
                        let (at, _) = chars.next().unwrap();
                        start = at + 1;
                    }
                    return Some(line);
                }
            }
            if start < src.len() {
                let line = &src[start..];
                start = src.len();
                Some(line)
            } else {
                None
            }
        })
    }
    /// A line ends at `breaks`' terminators. A last line without a terminator counts, and so an empty file has one
    /// empty line (Ruff, ESLint and the JSON engine report a finding in it at line 1); a lone `\r` that ends a
    /// `Breaks::Newline` document is left out of its last line's text.
    pub fn new(src: &str, breaks: Breaks) -> Self {
        // A borrowed, one-shot source is indexed immediately without copying its text.
        Self { source: std::sync::Arc::new(String::new()), breaks, index: std::sync::OnceLock::from(Self::build(src, breaks)) }
    }
    /// The lines of `source`, a document in `dialect` (`None`: read as text), indexed on first use.
    #[allow(dead_code)]
    pub(super) fn shared(source: std::sync::Arc<String>, dialect: Option<&Dialect>) -> Self {
        Self { source, breaks: Breaks::of(dialect), index: Default::default() }
    }
    /// Each line's first byte, from line 1 (the device's `Loc` views read them in a chunk block).
    #[allow(dead_code)]
    pub(super) fn starts(&self) -> &[u32] {
        &self.index().starts
    }
    fn index(&self) -> &LineIndex {
        self.index.get_or_init(|| {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "projection lines".into());
            Self::build(&self.source, self.breaks)
        })
    }
    fn build(src: &str, breaks: Breaks) -> LineIndex {
        let b = src.as_bytes();
        let (mut starts, mut ends) = (vec![0u32], Vec::new());
        let mut i = 0;
        while i < b.len() {
            match breaks.at(b, i) {
                Some((text_end, next)) => {
                    ends.push(text_end as u32);
                    starts.push(next as u32);
                    i = next;
                }
                None => i += 1,
            }
        }
        let last = *starts.last().unwrap() as usize;
        if last < b.len() || b.is_empty() {
            let end = if breaks == Breaks::Newline && b.last() == Some(&b'\r') { b.len() - 1 } else { b.len() };
            ends.push(end.max(last) as u32);
        } else {
            starts.pop();
        }
        LineIndex { starts, ends }
    }
    /// Physical lines, as `src_line` numbers them.
    pub fn count(&self) -> usize {
        self.index().ends.len()
    }
    /// Line `l`'s text, `[start, end)`, from 1.
    pub fn span(&self, l: usize) -> [u32; 2] {
        [self.index().starts[l - 1], self.index().ends[l - 1]]
    }
    /// The 1-based line holding byte `at`.
    pub fn line(&self, at: u32) -> u32 {
        self.index().starts.partition_point(|&s| s <= at).max(1) as u32
    }
    /// A span's first line, last line (of its last character) and 0-based start column (bytes).
    pub fn place(&self, [start, end]: [u32; 2]) -> (u32, u32, u32) {
        let line = self.line(start);
        let last = if end > start { self.line(end - 1) } else { line };
        (line, last, start - self.index().starts[line as usize - 1])
    }
}

/// Punctuation a node's tokens leave out (`tree_digest`'s): brackets, quotes and separators are structure, not operators.
pub(super) fn is_punct(t: &str) -> bool {
    matches!(t, "(" | ")" | "[" | "]" | "{" | "}" | "," | ";" | ":" | "." | "\"" | "'" | "`")
}

/// Whether a node of `kind` is a definition unit (decision 0083 §0): the unit of identity and change, whose own code
/// `def_digest` hashes. A document's root is one too.
pub(super) fn is_unit(family: Family, kind: &str) -> bool {
    match family {
        Family::Python => matches!(kind, "function_definition" | "class_definition"),
        _ => false,
    }
}

/// A unit's name: the text of its first named child that is an identifier (Python's `def f`, `class C`).
pub(super) fn unit_name<'a>(f: FactsIn<'a>, dialect: &Dialect, id: u32) -> Option<&'a str> {
    f.children(id).iter().copied().find(|&c| f.named(c) && dialect.name(f, c) == "identifier").map(|c| f.text(c))
}

pub fn is_comment(kind: &str) -> bool {
    kind.contains("comment")
}

/// A comment's text without its marker (`#`, `//`, `/* */`, `<!-- -->`, `--`), trimmed.
pub fn comment_body(t: &str) -> &str {
    let t = t.trim_end();
    let body = if let Some(r) = t.strip_prefix("/*") {
        r.strip_suffix("*/").unwrap_or(r)
    } else if let Some(r) = t.strip_prefix("<!--") {
        r.strip_suffix("-->").unwrap_or(r)
    } else {
        ["//", "#", "--"].iter().find_map(|m| t.strip_prefix(m)).unwrap_or(t)
    };
    body.trim()
}

pub(super) fn is_spread(kind: &str) -> bool {
    matches!(kind, "spread_element" | "list_splat" | "dictionary_splat" | "spread_expression" | "variadic_unpacking")
}

/// Whether a node of `kind` has a `name` of its text (`name`): an identifier, or a dotted chain.
fn name_chain(kind: &str) -> bool {
    kind.contains("identifier")
        || matches!(kind, "member_expression" | "attribute" | "dotted_name" | "scoped_identifier" | "field_expression" | "qualified_name" | "nested_identifier" | "name")
}

/// What a kind of `family` is to `name` (`granules::NAME`, `granules::VARIABLE`): the one definition `node_name` reads
/// and its language's table holds by code for the device (`Dialect::granule_kind`, `view_kind_flags`).
pub fn name_flags(family: Family, kind: &str) -> u8 {
    if is_comment(kind) {
        0
    } else if name_chain(kind) {
        super::granules::NAME
    } else if family == Family::Rr && kind == "variable" {
        super::granules::VARIABLE
    } else {
        0
    }
}

/// `name`: an identifier's text, or a dotted chain's without spaces, when it holds only name characters.
pub fn name(kind: &str, text: &str) -> Option<String> {
    if !name_chain(kind) {
        return None;
    }
    name_of_text(text)
}

/// A `name` kind's name: its text less its spaces, where it holds only name characters (letters and digits, `_`, `$`,
/// `.`, `:`, `\\`) and some. The device's form (`join_stages`' `TEXTFN_NODE_NAME`) reads ASCII alone.
pub fn name_of_text(text: &str) -> Option<String> {
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_whitespace() {
            continue;
        }
        if !(c.is_alphanumeric() || matches!(c, '_' | '$' | '.' | ':' | '\\')) {
            return None;
        }
        s.push(c);
    }
    (!s.is_empty()).then_some(s)
}

/// What a literal node gives: `strprefix`, `str`, and `value` with its `value_type`.
#[derive(Default, Debug, PartialEq)]
pub struct Literal {
    pub prefix: Option<String>,
    pub str: Option<String>,
    pub value: Option<(String, &'static str)>,
}

/// Whether a node of `kind` with `children` has a part other than constant text (a Python `interpolation`, a PHP
/// `encapsed_string`'s variable).
fn interpolated(f: FactsIn<'_>, dialect: &Dialect, kind: &str, children: &[u32]) -> bool {
    let named_child = |k: &dyn Fn(&str) -> bool| children.iter().any(|&c| f.named(c) && k(dialect.name(f, c)));
    match (dialect.family, kind) {
        (Family::Python, _) => named_child(&|k| k == "interpolation"),
        (Family::Php, "encapsed_string") => named_child(&|k| !matches!(k, "string_content" | "escape_sequence")),
        _ => false,
    }
}

/// Tape node `id`'s string literal's content (`str(n, s)` in `core.rerail`'s shape), as `CoreRows::node` reads it: none
/// for a comment or a node that is no string. What `str`'s answer on request reads (decision 0353 step 3, 0174).
pub fn node_str(f: FactsIn<'_>, dialect: &Dialect, id: u32) -> Option<String> {
    let kind = dialect.name(f, id);
    if is_comment(kind) {
        return None;
    }
    literal(dialect.family, kind, f.text(id), interpolated(f, dialect, kind, &f.children(id))).str
}

/// Tape node `id`'s literal value for unvalued languages (`rr_value_lit`'s value), matching `CoreRows::node`.
pub fn node_literal_value(f: FactsIn<'_>, dialect: &Dialect, id: u32) -> Option<String> {
    let kind = dialect.name(f, id);
    if is_comment(kind) {
        return None;
    }
    literal(dialect.family, kind, f.text(id), interpolated(f, dialect, kind, &f.children(id))).value.map(|(v, _)| v)
}

/// Tape node `id`'s `name(n, s)` in `core.rerail`'s shape: an identifier's text, or a dotted chain's (`name`), or an
/// rr `variable`'s text; none for a comment. What `CoreRows::node` makes and `@rr_node_name` reads (decision 0353 step 3).
pub fn node_name(f: FactsIn<'_>, dialect: &Dialect, id: u32) -> Option<String> {
    let kind = dialect.name(f, id);
    match name_flags(dialect.family, kind) {
        super::granules::NAME => name_of_text(f.text(id)),
        super::granules::VARIABLE => Some(f.text(id).to_owned()),
        _ => None,
    }
}

/// Tape node `id`'s `comment(n, s)`: a comment's text without its marker; none for another node (`@rr_node_comment`).
pub fn node_comment<'f>(f: FactsIn<'f>, dialect: &Dialect, id: u32) -> Option<&'f str> {
    is_comment(dialect.name(f, id)).then(|| comment_body(f.text(id)))
}

/// Tape node `id`'s `strprefix(n, p)`: a literal's prefix letters, lowercased; none for a comment or a node that is no
/// literal with a prefix (`@rr_node_strprefix`).
pub fn node_strprefix(f: FactsIn<'_>, dialect: &Dialect, id: u32) -> Option<String> {
    let kind = dialect.name(f, id);
    if is_comment(kind) {
        return None;
    }
    literal(dialect.family, kind, f.text(id), interpolated(f, dialect, kind, &f.children(id))).prefix
}

/// The literal facts of a node of `kind` with source `text`; `interpolated` when it has a part other than
/// constant text (a Python `interpolation`, a PHP `encapsed_string`'s variable).
pub fn literal(family: Family, kind: &str, text: &str, interpolated: bool) -> Literal {
    if let Some(own) = dialect_facts(family).and_then(|facts| facts.literal(kind, text)) {
        return own;
    }
    let mut out = Literal::default();
    match (family, kind) {
        (_, k) if STRING_KINDS.contains(&k) => {
            let Some((prefix, body)) = string_contents(family, text) else { return out };
            let ty = if family == Family::Python { "str" } else { "string" };
            if !interpolated {
                if !prefix.contains('f') {
                    out.value = Some((body.clone(), ty));
                }
                out.str = Some(body);
            }
            out.prefix = Some(prefix);
        }
        (Family::Ecma, "template_string") => {
            if !text.contains("${") && text.len() >= 2 {
                let body = crate::code_rule_dsl::language::base(crate::code_rule_dsl::language::Family::Ecma).cooked_template(&text[1..text.len() - 1]).unwrap_or_else(|| unescape(&text[1..text.len() - 1]));
                out.value = Some((body.clone(), "string"));
                out.str = Some(body);
            }
        }
        (Family::Ecma, "number") => out.value = js_number(text).map(|v| (v, "number")),
        (Family::Python, "integer") => {
            let t = text.replace('_', "").to_lowercase();
            out.value = int_value(t.trim_end_matches(['l', 'j'])).map(|v| (v, "int"));
        }
        (Family::Python, "float") => out.value = Some((text.to_owned(), "float")),
        (Family::Rust | Family::Php, "integer_literal" | "integer") => {
            let t: String = text.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>().replace('_', "").to_lowercase();
            // A Rust literal's type suffix (`0x10u8`, `5usize`) is no digit.
            let t = ["u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"]
                .iter()
                .find_map(|s| t.strip_suffix(s).filter(|d| !d.is_empty()))
                .unwrap_or(&t);
            out.value = int_value(t).map(|v| (v, "int"));
        }
        (_, "true" | "false") => out.value = Some((kind.to_owned(), "boolean")),
        (Family::Python, "none") => out.value = Some(("None".to_owned(), "NoneType")),
        (Family::Ecma, "null") => out.value = Some(("null".to_owned(), "null")),
        (Family::Ecma, "undefined") => out.value = Some(("undefined".to_owned(), "undefined")),
        (Family::Rust, "boolean_literal") => out.value = Some((text.to_owned(), "bool")),
        _ => {}
    }
    out
}

/// The kinds of string literals `literal` decodes (a family's own literals aside, `DialectFacts::literal`).
pub const STRING_KINDS: [&str; 5] = ["string", "string_literal", "raw_string_literal", "encapsed_string", "interpreted_string_literal"];

/// A string literal's text split, with nothing decoded: its prefix letters (as written), whether it is raw (an `r`
/// among them), and its body between its quotes, where it has quotes at both ends.
fn string_split(family: Family, text: &str) -> (&str, bool, Option<&str>) {
    let p = text.bytes().take_while(u8::is_ascii_alphabetic).count();
    let (prefix, rest) = text.split_at(p);
    let raw = prefix.bytes().any(|b| b.eq_ignore_ascii_case(&b'r'));
    let rest = if family == Family::Rust && raw { rest.trim_matches('#') } else { rest };
    let body = ["\"\"\"", "'''", "\"", "'", "`"]
        .iter()
        .find(|q| rest.len() >= 2 * q.len() && rest.starts_with(**q) && rest.ends_with(**q))
        .map(|q| &rest[q.len()..rest.len() - q.len()]);
    (prefix, raw, body)
}

/// A string literal's prefix letters, lowercased, and its decoded contents.
pub(super) fn string_contents(family: Family, text: &str) -> Option<(String, String)> {
    let (p, raw, body) = string_split(family, text);
    let prefix = p.to_lowercase();
    if let Some(v) = dialect_facts(family).and_then(|facts| facts.string_body(&prefix, text)) {
        return Some((prefix, v));
    }
    let body = body?;
    let v = if raw {
        body.to_owned()
    } else if family == Family::Python {
        py_unescape(body)
    } else {
        unescape(body)
    };
    Some((prefix, v))
}

/// Whether `literal(family, kind, text, _)` gives a prefix, with nothing decoded where the family has no literals of
/// its own: a string kind's text in quotes (`string_split`).
pub fn string_prefixed(family: Family, kind: &str, text: &str) -> bool {
    let facts = dialect_facts(family);
    if let Some(own) = facts.and_then(|facts| facts.literal(kind, text)) {
        return own.prefix.is_some();
    }
    if !STRING_KINDS.contains(&kind) {
        return false;
    }
    let (p, _, body) = string_split(family, text);
    body.is_some() || facts.is_some_and(|facts| facts.string_body(&p.to_lowercase(), text).is_some())
}

/// A Python literal's escapes, as the language reference gives them: unknown escapes keep their backslash, octal up
/// to three digits, `\x`, `\u`, `\U`, a backslash-newline joins lines. For bytes and f-string pieces, which
/// `str_value` does not decode.
pub fn py_unescape(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let hex = |c: &[char], i: usize, n: usize| -> Option<char> {
        if i + n > c.len() {
            return None;
        }
        let h: String = c[i..i + n].iter().collect();
        u32::from_str_radix(&h, 16).ok().and_then(char::from_u32)
    };
    while i < c.len() {
        if c[i] != '\\' || i + 1 >= c.len() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = c[i + 1];
        i += 2;
        match e {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            'a' => out.push('\u{7}'),
            'b' => out.push('\u{8}'),
            'f' => out.push('\u{c}'),
            'v' => out.push('\u{b}'),
            '\\' | '\'' | '"' => out.push(e),
            '\n' => {}
            '\r' => {
                if c.get(i) == Some(&'\n') {
                    i += 1;
                }
            }
            '0'..='7' => {
                let mut v = e.to_digit(8).unwrap_or(0);
                let mut k = 0;
                while k < 2 && i < c.len() && c[i].is_digit(8) {
                    v = v * 8 + c[i].to_digit(8).unwrap_or(0);
                    i += 1;
                    k += 1;
                }
                out.push(char::from_u32(v).unwrap_or('\u{fffd}'));
            }
            'x' | 'u' | 'U' => {
                let n = match e {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                match hex(&c, i, n) {
                    Some(ch) => {
                        out.push(ch);
                        i += n;
                    }
                    None => {
                        out.push('\\');
                        out.push(e);
                    }
                }
            }
            _ => {
                out.push('\\');
                out.push(e);
            }
        }
    }
    out
}

/// The common C-like escapes (`\n`, `\t`, `\xHH`, `\u{…}`, `\uHHHH`, …); an unknown escape gives its character.
pub(super) fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('0') => out.push('\0'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            Some('v') => out.push('\u{b}'),
            Some('x') => {
                let h: String = it.by_ref().take(2).collect();
                if let Some(c) = u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                    out.push(c);
                }
            }
            Some('u') => {
                let h: String = if it.peek() == Some(&'{') {
                    it.next();
                    it.by_ref().take_while(|c| *c != '}').collect()
                } else {
                    it.by_ref().take(4).collect()
                };
                if let Some(c) = u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                    out.push(c);
                }
            }
            Some('\n') => {}
            Some(o) => out.push(o),
            None => out.push('\\'),
        }
    }
    out
}

/// An integer literal's value in decimal (`0x`, `0o`, `0b` read).
pub(super) fn int_value(t: &str) -> Option<String> {
    let (radix, digits) = if let Some(r) = t.strip_prefix("0x") {
        (16, r)
    } else if let Some(r) = t.strip_prefix("0o") {
        (8, r)
    } else if let Some(r) = t.strip_prefix("0b") {
        (2, r)
    } else {
        (10, t)
    };
    u128::from_str_radix(digits, radix).ok().map(|v| v.to_string())
}

/// A JavaScript number literal's value as `Number.prototype.toString` writes it (integers exactly; others in Rust's
/// shortest round-trip form, which agrees for ordinary literals).
pub(super) fn js_number(t: &str) -> Option<String> {
    let t = t.replace('_', "");
    if let Some(b) = t.strip_suffix('n') {
        return int_value(&b.to_lowercase());
    }
    let l = t.to_lowercase();
    if l.starts_with("0x") || l.starts_with("0o") || l.starts_with("0b") {
        return int_value(&l);
    }
    if l.len() > 1 && l.starts_with('0') && l.chars().all(|c| c.is_ascii_digit()) {
        return if l.chars().any(|c| c == '8' || c == '9') {
            Some(l.trim_start_matches('0').to_owned())
        } else {
            u128::from_str_radix(&l[1..], 8).ok().map(|v| v.to_string())
        };
    }
    let f: f64 = l.parse().ok()?;
    Some(if f.fract() == 0.0 && f.abs() < 1e21 { format!("{}", f as i128) } else { format!("{f}") })
}

/// The error a batch reading CPython's facts of document `path` fails with, where `ast.parse` raises no `SyntaxError`.
pub fn failure(path: &str, raised: &str) -> crate::content_store::StoreError {
    crate::content_store::StoreError::Invalid(format!("{path}: CPython's ast.parse raises {raised}"))
}

/// A shared native grammar verdict. Raw text projections do not request it.
/// Without `python-syntax-error` (the browser build), Python's verdict is tree-sitter's, as for the other languages:
/// it misses what tree-sitter accepts and CPython does not (Python 2's `print "x"`). `Err`: `ast.parse` raises no
/// `SyntaxError` but another exception, which fails the batch (`python_syntax::failure`).
pub(super) fn verdict(f: FactsIn<'_>, dialect: &Dialect) -> Result<Option<(u32, String)>, String> {
    // A family's own verdict: Python's CPython's, a `.rerail` file's the one running it gives. A program no file of
    // its language is (a rule's pattern, decision 0495 §3) has its tape's.
    if !f.tape_verdict
        && let Some(own) = dialect_facts(dialect.family).and_then(|facts| facts.verdict(f))
    {
        return own;
    }
    Ok(first_error(f, &|id| dialect.name(f, id)))
}

/// The first error of a document, in preorder: its line and message (`syntax_error/3`). tree-sitter's ERROR and
/// MISSING nodes. Python uses its demanded, cached native grammar verdict instead.
pub(super) fn first_error(f: FactsIn<'_>, kind_name: &dyn Fn(u32) -> &'static str) -> Option<(u32, String)> {
    if !f.syntax_errors() {
        return None;
    }
    (0..f.len() as u32).find_map(|id| {
        let flags = f.flags(id);
        let (missing, error) = (flags & 4 != 0, flags & 8 != 0);
        (missing || error).then(|| {
            let msg = if missing { format!("missing {}", kind_name(id)) } else { "syntax error".to_owned() };
            (f.start_line(id), msg)
        })
    })
}

/// `core.rerail`'s relations of a batch, as rows with string indexes (`Batch::build`'s `string`) until the batch's
/// strings are interned.
#[derive(Default)]
pub(super) struct CoreRows {
    /// The per-node relations no rule reads (`Batch::build`, from the projection): their rows are not made.
    pub(super) skip: Skip,
    /// The values of the format string document being read (decision 0176: `literal::format_tape::values`), by
    /// node id, with the document's source they were read off: one parse a document, not one a node.
    format_values: Option<(std::sync::Arc<crate::code_rule_dsl::tape::Text>, Vec<Option<(String, &'static str)>>)>,

    name: Vector<[i64; 2]>,
    str: Vector<[i64; 2]>,
    strprefix: Vector<[i64; 2]>,
    /// `value(n, v)` with v's `value_type` t: (n, v, t).
    value: Vector<[i64; 3]>,
    comment: Vector<[i64; 2]>,
    syntax_error: Vector<[i64; 3]>,
    source: Vector<[i64; 2]>,
    src_line: Vector<[i64; 3]>,
    /// `clone_line(d, i, l, before, after)` (`logic::strings::clone_lines`).
    clone_line: Vector<[i64; 5]>,
    line_count: Vector<[i64; 2]>,
    str_part: Vector<[i64; 5]>,
    str_part_start: Vector<[i64; 4]>,
    str_part_word: Vector<[i64; 5]>,
    /// `def_digest(n, h)`: each definition unit's own-content hash (`digests`).
    def_digest: Vector<[i64; 2]>,
    ast_match: Vector<[i64; 4]>,
}

impl CoreRows {
    /// The bytes of its rows so far (a copy's size, decision 0353's row 7).
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of_val(self.name.as_slice()) + std::mem::size_of_val(self.str.as_slice()) + std::mem::size_of_val(self.strprefix.as_slice()) + std::mem::size_of_val(self.value.as_slice()) + std::mem::size_of_val(self.comment.as_slice()) + std::mem::size_of_val(self.syntax_error.as_slice()) + std::mem::size_of_val(self.source.as_slice()) + std::mem::size_of_val(self.src_line.as_slice()) + std::mem::size_of_val(self.clone_line.as_slice()) + std::mem::size_of_val(self.line_count.as_slice()) + std::mem::size_of_val(self.str_part.as_slice()) + std::mem::size_of_val(self.str_part_start.as_slice()) + std::mem::size_of_val(self.str_part_word.as_slice()) + std::mem::size_of_val(self.def_digest.as_slice()) + std::mem::size_of_val(self.ast_match.as_slice())
    }
}

/// `node`'s relations a program does not read, each family's rows left unmade (all made by default). Measured on
/// struct and values (237 files): every node's operators, siblings, names and literals were made for programs that
/// read few of them.
/// The nodes `CoreRows::node` visits (`CoreRows::visits`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Visits {
    All,
    None,
}

#[derive(Default)]
pub(super) struct Skip {
    pub(super) comment: bool,
    pub(super) name: bool,
    /// `str`, `strprefix`, `value`, `static_value`, `value_type`.
    pub(super) literal: bool,
    /// `str`'s strings, where the literals are read for another relation: each literal's contents interned.
    pub(super) str: bool,
    /// The literal values (`value`, `static_value`, `value_type_of`, `static_value_type_of`, `value_type`, `rr_value_lit`), likewise.
    pub(super) literal_value: bool,
    /// `str`, `strprefix`, `value` rows themselves. `literal` may be off for `text` alone (a prefix makes a node
    /// token-like), which reads no literal's value: 139 k of execution_authority_bypass's strings were string values.
    pub(super) literal_rows: bool,
}

/// Every match of `re` in `text`, each named group (and the whole match, group 0) that takes part: (match, group,
/// start, end), byte offsets in `text`. `rx_span`'s scan (`Extra::document`).
pub(super) fn scan(re: &regex::Regex, names: &[Option<&str>], text: &str) -> std::sync::Arc<[(u32, u32, u32, u32)]> {
    let mut out = Vec::new();
    for (j, caps) in re.captures_iter(text).enumerate() {
        for (g, name) in names.iter().enumerate() {
            if name.is_none() {
                continue;
            }
            if let Some(m) = caps.get(g) {
                out.push((j as u32, g as u32, m.start() as u32, m.end() as u32));
            }
        }
    }
    out.into()
}

/// A pattern `rx_span` runs: over which spans, its text, its regex, and over a document's source or lines its
/// block program (`transducer::packed::regex_block`), which marks where a match can end.
pub(super) type SpanPattern<'a> = (crate::code_rule_dsl::logic::front::ast::SpanIn, &'a str, regex::Regex, Option<std::sync::Arc<dyn crate::code_rule_dsl::facts::span_prefilter::SpanEnds>>);

/// Texts past this are scanned where they are, not kept in `Extra::rx_memo`.
pub(super) const RX_MEMO_TEXT: usize = 4096;

/// Which numbered nodes have `text` (decision 0656 step 4): `text` is a view (`View::Text`), its node rows the
/// nodes the projection's walk marks (`Item::Text`), so no row is made and no text interned until a rule reads it.
/// A node has text where a rule reads the text of a node like it (`Projection::text_nodes`: its kind, its field,
/// its parent's; every node where that is `None`), within the inline bound (`TEXT_INLINE`), or past it where it is
/// token-like (no child, a comment, a literal with a prefix) or of a kind a rule reads at any length
/// (`Projection::long_text`, `long_text_any`).
pub(super) struct TextRows {
    projection: Arc<super::Projection>,
    /// The rules' text demand (`Projection::text_nodes`) as the dialect's codes.
    codes: Option<super::NodesOf>,
    /// By kind code: a node of it has text at any length (a kind read at any length, a comment).
    always: Vec<bool>,
    /// By kind code: a node of it longer than the inline bound may have text as a literal (`string_prefixed`).
    string: Vec<bool>,
}

impl TextRows {
    /// What `projection` reads of the text of `dialect`'s nodes, as tables by kind code: made once a batch and
    /// dialect (`made::Context::text_rows`), not once a document.
    pub(super) fn new(projection: &Arc<super::Projection>, dialect: &Dialect) -> Self {
        let p = projection.as_ref();
        let kinds = 0..dialect.catalog.kind_count() as u16;
        let own = dialect_facts(dialect.family).is_some();
        TextRows {
            codes: p.text_nodes.as_ref().map(|n| n.of_dialect(dialect)),
            always: kinds.clone().map(|k| Self::always_of(p, dialect.code_name(k))).collect(),
            string: kinds.map(|k| own || STRING_KINDS.contains(&dialect.code_name(k))).collect(),
            projection: Arc::clone(projection),
        }
    }
    fn always_of(p: &super::Projection, kind: &str) -> bool {
        p.long_text_any || p.long_text.contains(kind) || is_comment(kind)
    }
    /// Whether tape node `id` of `f`, of kind code `code` (`Dialect::code`, read once by the walk), has text: one
    /// whose text a rule reads, a leaf or within the inline bound or a string literal (`string_prefixed`), or of a kind
    /// read at any length. Read by its kind's code, whether it has children, and only then its positions (its length);
    /// a long string literal's quotes alone, nothing decoded.
    /// `field` is its field, and `parent` its parent's kind's code and field, which the walk holds.
    pub(super) fn has(&self, f: FactsIn<'_>, dialect: &Dialect, id: u32, code: u16, field: u16, parent: impl FnOnce() -> Option<(u16, u16)>) -> bool {
        // Its text, read once where an answer needs it.
        let text = std::cell::OnceCell::new();
        let text = || *text.get_or_init(|| f.text(id));
        if let (Some(nodes), Some(codes)) = (&self.projection.text_nodes, &self.codes)
            && !codes.reads_known(nodes, dialect, code, field, parent, text)
        {
            return false;
        }
        let at = usize::from(code);
        // A code past the tables (ERROR's): by its name.
        let (always, string) = match (self.always.get(at), self.string.get(at)) {
            (Some(&a), Some(&s)) => (a, s),
            _ => {
                let kind = dialect.code_name(code);
                (Self::always_of(&self.projection, kind), dialect_facts(dialect.family).is_some() || STRING_KINDS.contains(&kind))
            }
        };
        if always {
            return true;
        }
        if f.subtree_end(id) == id + 1 {
            return true;
        }
        let text = text();
        text.len() <= TEXT_INLINE || string && string_prefixed(dialect.family, dialect.code_name(code), text)
    }
}

impl CoreRows {
    /// The nodes `node` visits: every node where it makes a row of one, else none. No node is visited for its
    /// text (`text` is a view, `TextRows`) or its operators (`op` is a view, `op_at` a node read: `tree::node_operators`).
    pub(super) fn visits(&self, wants_parts: bool, wants_part_starts: bool, wants_words: bool) -> Visits {
        let s = &self.skip;
        // A literal's value (`rr_value_lit`, `value`'s eager half) is made at every node too: where `name` and
        // `comment` are node reads (decision 0353 row 7) and only it is made, a walk of no node made none.
        let only_these = s.comment && s.name && s.literal_rows && s.literal_value
            && !(wants_parts || wants_part_starts || wants_words);
        if only_these { Visits::None } else { Visits::All }
    }

    /// The per-node relations the walk makes, as the profile names them (`node rows`' spans).
    pub(super) fn making(&self, wants_parts: bool, wants_part_starts: bool, wants_words: bool, long_texts: bool) -> String {
        let s = &self.skip;
        let named = [
            (!s.comment, "comment"),
            (!s.name, "name"),
            (!s.literal, "literal"),
            (!s.literal_rows, "literal rows"),
            (!s.literal_value, "literal values"),
            (wants_parts, "parts"),
            (wants_part_starts, "part starts"),
            (wants_words, "words"),
            (long_texts, "rr_long_text_node"),
        ];
        let made: Vec<&str> = named.iter().filter(|(on, _)| *on).map(|(_, n)| *n).collect();
        if made.is_empty() { "none".into() } else { made.join(", ") }
    }

    /// Whether `visits` takes a node.
    pub(super) fn visited(&self, visits: Visits) -> bool {
        match visits {
            Visits::All => true,
            Visits::None => false,
        }
    }

    /// Node `local`'s rows: what its anonymous children, its kind and its own text give.
    /// `id` is its tape node (`Projected::node`) and `n` its id (`Projected::global`), which the caller's walk holds.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn node(&mut self, p: &Projected, dialect: &Dialect, local: u32, id: u32, n: i64, string: &mut dyn FnMut(&str) -> usize, wants_parts: bool, wants_part_starts: bool, wants_words: bool) {
        let f = p.f();
        let kind = dialect.name(f, id);
        let text = f.text(id);
        let children = f.children(id);
        // `op` is the projection's view (`View::Op`: `Item::Op`), `op_at` `tree::node_operators`': no row is made.
        if is_comment(kind) {
            if !self.skip.comment
                && let Some(body) = node_comment(f, dialect, id)
            {
                self.comment.push([n, string(body) as i64]);
            }
        } else {
            if !self.skip.name
                && let Some(s) = node_name(f, dialect, id)
            {
                self.name.push([n, string(&s) as i64]);
            }
            let read_literal = !self.skip.literal;
            let interpolated = read_literal && interpolated(f, dialect, kind, &children);
            let mut lit = if read_literal { literal(dialect.family, kind, text, interpolated) } else { Literal::default() };
            // A format string's node: its value is its parser's (an `error`'s message, a `field_name`'s argument).
            if read_literal
                && dialect.family == Family::Format
                && let Some(own) = dialect_facts(Family::Format)
            {
                if self.format_values.as_ref().is_none_or(|(src, _)| !std::sync::Arc::ptr_eq(src, &f.source)) {
                    self.format_values = Some((std::sync::Arc::clone(&f.source), own.node_values(dialect.tag, &f.source)));
                }
                lit.value = self.format_values.as_ref().and_then(|(_, v)| v.get(id as usize).cloned().flatten());
            }
            if let Some(prefix) = &lit.prefix
                && !self.skip.literal_rows
            {
                self.strprefix.push([n, string(prefix) as i64]);
            }
            if !self.skip.str && let Some(v) = &lit.str {
                self.str.push([n, string(v) as i64]);
            }
            if !self.skip.literal_value && let Some((v, ty)) = &lit.value {
                self.value.push([n, string(v) as i64, string(ty) as i64]);
            }
            if dialect.family == Family::Python
                && (wants_parts || wants_part_starts || wants_words)
                && (kind == "concatenated_string" || kind == "string" && f.parent(id).is_none_or(|q| dialect.name(f, q) != "concatenated_string"))
            {
                // A word-only reader also gets coordinates from this pass. It never interns full values.
                let own = dialect_facts(dialect.family);
                let parts = |words: bool| own.map_or_else(Vec::new, |own| own.str_parts(p, dialect, local, words));
                let word_parts = if wants_words { parts(true) } else { Vec::new() };
                if wants_words {
                    for (i, (v, at, spec, _)) in word_parts.iter().enumerate() {
                        for word in v.split(|c: char| !own.is_some_and(|own| own.is_word(u32::from(c)))).filter(|s| !s.is_empty()) {
                            self.str_part_word.push([n, i as i64, string(word) as i64, *at, i64::from(*spec)]);
                        }
                    }
                }
                let position_parts = if wants_parts || wants_part_starts && !wants_words { parts(false) }
                    else if wants_part_starts { word_parts } else { Vec::new() };
                for (i, (v, at, spec, offset)) in position_parts.into_iter().enumerate() {
                    if wants_parts {
                        self.str_part.push([n, i as i64, string(&v) as i64, at, i64::from(spec)]);
                    }
                    if wants_part_starts {
                        // `at` is a node id: its low bits (`position_of`) are a preorder index only under preorder ids.
                        let Some(at_local) = p.local_of(p.position_of(at)) else { continue };
                        let absolute = f.start(p.node(at_local)) + offset as u32;
                        let (line, _, col) = p.extra.as_ref().expect("core spans").lines.place([absolute, absolute]);
                        self.str_part_start.push([n, i as i64, i64::from(line), i64::from(col)]);
                    }
                }
            }
        }
    }

    /// A withheld document's one row: its first error (`verdict`).
    pub(super) fn withheld(&mut self, p: &Projected, (l, msg): &(u32, String), string: &mut dyn FnMut(&str) -> usize) {
        self.syntax_error.push([i64::from(p.key()), i64::from(*l), string(msg) as i64]);
    }

    /// A file's `clone_line` rows: its lines split as Python `str.splitlines()`, those a duplicate-code check counts,
    /// each with its index among them and the rolling hash before and after it (`logic::strings::clone_lines`).
    pub(super) fn clone_lines(&mut self, p: &Projected, hash_comments: bool) {
        let key = i64::from(p.key());
        let rows = crate::code_rule_dsl::logic::strings::clone_lines::clone_lines(hash_comments, Lines::split_python(&p.f().source));
        self.clone_line.extend(rows.into_iter().map(|[i, l, before, after]| [key, i, l, before, after]));
    }

    /// A document's rows: its source and lines (a file's own, `own_text`; a guest's text is part of its file's). Their
    /// text, and its tokens', is the `text` view's (`Projected::text_spans`).
    pub(super) fn document(&mut self, p: &Projected, own_text: bool, projection: &super::Projection) {
        let x = p.extra.as_ref().expect("core.rerail's spans");
        let key = i64::from(p.key());
        let lines_span = crate::code_rule_dsl::logic::profile::span(|| "lines".into());
        if own_text {
            let source = p.len() + x.tokens;
            if projection.wants("source") { self.source.push([key, p.global(source)]); }
            if projection.wants("src_line") {
                for l in 1..=x.lines.count() { self.src_line.push([key, l as i64, p.global(source + l as u32)]); }
            }
            if projection.wants("line_count") { self.line_count.push([key, x.lines.counted() as i64]); }
        }
        drop(lines_span);
    }

    /// `ast_match(p, n, g, c)`: AST pattern `p` (``n ~ `p` ``, `rr::lower`) matches node `n`, and its metavariable
    /// `g` captured node `c`; capture "" is `n` itself. ast-grep matches each pattern over the document's tree once;
    /// a match is the projected node of its kind and byte range (the outermost, when nodes share both).
    pub(super) fn patterns(&mut self, p: &Projected, tape: Option<&crate::code_rule_dsl::tape::TapeDoc>, dialect: &Dialect, lang: crate::code_rule_dsl::language::GrammarDialect, patterns: &[(&str, ast_grep_core::matcher::Pattern)], string: &mut dyn FnMut(&str) -> usize) {
        if patterns.is_empty() {
            return;
        }
        let f = p.f();
        let mut at: std::collections::HashMap<(u32, u32, &str), u32> = std::collections::HashMap::new();
        for (local, id) in p.nodes() {
            at.entry((f.start(id), f.end(id), dialect.name(f, id))).or_insert(local);
        }
        // A pattern is a tape, its implied tokens left out (decision 0161's `tape::pattern_doc`): it is matched over the
        // document's tape, kept for it or encoded here from tree-sitter's parse, not over tree-sitter's tree.
        let tape = match tape {
            Some(t) => t.clone(),
            None => match crate::code_rule_dsl::tape::pattern_doc(lang, &f.source) {
                Ok((t, _)) => t,
                Err(_) => return,
            },
        };
        let tree = ast_grep_core::AstGrep::doc(tape);
        let node_of = |n: &ast_grep_core::Node<'_, _>| {
            let r = n.range();
            at.get(&(r.start as u32, r.end as u32, &*n.kind())).map(|&local| p.global(local))
        };
        let empty = string("") as i64;
        for (text, pattern) in patterns {
            let pat = string(text) as i64;
            let names = single_metavars(text);
            for m in tree.root().find_all(pattern) {
                let Some(n) = node_of(&m) else { continue };
                let captures: Option<Vec<(i64, i64)>> = names
                    .iter()
                    .map(|name| m.get_env().get_match(name).and_then(node_of).map(|c| (string(name) as i64, c)))
                    .collect();
                let Some(captures) = captures else { continue };
                self.ast_match.push([pat, n, empty, n]);
                self.ast_match.extend(captures.into_iter().map(|(g, c)| [pat, n, g, c]));
            }
        }
    }
    /// `def_digest(n, h)` (decision 0083 §0): one row per definition unit, the document's root and each node `is_unit`
    /// names, hashing the unit's own code (`digests`). `tree_digest` is a view of the tape (`tape_rows::TreeDigest`).
    pub(super) fn def_digests(&mut self, p: &Projected, dialect: &Dialect, string: &mut dyn FnMut(&str) -> usize) {
        let f = p.f();
        let (_, own) = digests(f, dialect, false, true);
        let mut text = [0u8; 64];
        for (local, id, n) in p.node_ids() {
            if local == 0 || is_unit(dialect.family, dialect.name(f, id)) {
                self.def_digest.push([n, string(hex_into(&own[id as usize], &mut text)) as i64]);
            }
        }
    }

    /// `text` rows made beside these: the text of `Extra`'s spans (`granules::ExtraSpan`), which `core_rr`'s `text` has not.
    /// The literal values (n, v, v's type) of the nodes of documents `docs`, each node's document's key `key_of`'s (a
    /// node's cell names it by its page, decision 0724 §9): where `Extra`'s W's values are bound, a document W reads no
    /// values of (`Dialect::values`) has these.
    pub(super) fn values_of<'a>(&'a self, docs: &'a HashSet<u32>, key_of: impl Fn(i64) -> Option<u32> + 'a) -> impl Iterator<Item = [i64; 3]> + 'a {
        self.value.iter().filter(move |r| key_of(r[0]).is_some_and(|k| docs.contains(&k))).copied()
    }

    /// The relations, the strings' indexes made atoms by `atom`.
    pub(super) fn relations(self, atom: &dyn Fn(i64) -> i64) -> Vec<(&'static str, Relation)> {
        fn make<const N: usize>(columns: &[&str], rows: &[[i64; N]], sym: [bool; N], atom: &dyn Fn(i64) -> i64) -> Relation {
            // A document at a time, by the first column (`syntax::written`'s runs).
            let mut r = Relation::new(columns, rerail_blocks::order::Order::on(0, &[])).with_atoms(&sym);
            let mut row = [0i64; N];
            for v in rows {
                for i in 0..N {
                    row[i] = if sym[i] { atom(v[i]) } else { v[i] };
                }
                r.push(&row);
            }
            r
        }
        let node_sym = |rows: &[[i64; 2]]| make(&["n", "s"], rows, [false, true], atom);
        let pair = |columns: &[&str; 2], rows: &[[i64; 2]]| make(columns, rows, [false, false], atom);
        let value: Vector<[i64; 2]> = self.value.iter().map(|&[n, v, _]| [n, v]).collect();
        let value_type_of: Vector<[i64; 2]> = self.value.iter().map(|&[n, _, t]| [n, t]).collect();
        let mut value_type: Vector<[i64; 2]> = self.value.iter().map(|&[_, v, t]| [v, t]).collect::<HashSet<_>>().into_iter().collect();
        value_type.sort_unstable();
        vec![

            ("name", node_sym(&self.name)),
            ("str", node_sym(&self.str)),
            ("strprefix", node_sym(&self.strprefix)),
            // Named as `Extra`'s W's values are, which a batch binds instead where the program reads them.
            ("value", make(&["n", "v"], &value, [false, true], atom)),
            ("static_value", make(&["n", "v"], &value, [false, true], atom)),
            ("value_type_of", make(&["n", "t"], &value_type_of, [false, true], atom)),
            ("static_value_type_of", make(&["n", "t"], &value_type_of, [false, true], atom)),
            ("value_type", make(&["v", "t"], &value_type, [true, true], atom)),
            ("comment", node_sym(&self.comment)),
            ("syntax_error", make(&["d", "l", "msg"], &self.syntax_error, [false, false, true], atom)),
            ("source", pair(&["d", "sp"], &self.source)),
            ("src_line", make(&["d", "l", "sp"], &self.src_line, [false, false, false], atom)),
            ("clone_line", make(&["d", "i", "l", "before", "after"], &self.clone_line, [false; 5], atom)),
            ("line_count", pair(&["d", "k"], &self.line_count)),
            ("str_part", make(&["lit", "i", "v", "at", "spec"], &self.str_part, [false, false, true, false, false], atom)),
            ("str_part_word", make(&["lit", "i", "w", "at", "spec"], &self.str_part_word, [false, false, true, false, false], atom)),
            ("str_part_start", make(&["lit", "i", "l", "c"], &self.str_part_start, [false; 4], atom)),
            ("def_digest", node_sym(&self.def_digest)),
            ("ast_match", make(&["p", "n", "g", "c"], &self.ast_match, [true, false, true, false], atom)),
        ]
    }
}

// tests: a test the engine hosts (it reads above this crate; tools/cratify/test-hosts.tsv)

/// A pattern's single-node metavariables (`$X`, not `$$$X` nor `$_X`), each once, in order.
pub fn single_metavars(pattern: &str) -> Vec<String> {
    let b = pattern.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'$' {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && b[j] == b'$' {
            j += 1;
        }
        let k = j + b[j..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
        let name = &pattern[j..k];
        if j - i == 1 && name.starts_with(|c: char| c.is_ascii_uppercase()) && !out.iter().any(|x| x == name) {
            out.push(name.to_owned());
        }
        i = k.max(i + 1);
    }
    out
}

/// `tree_digest(n, h)` (`@tree_digest(n)`): a structural hash of n's subtree, without
/// positions. This is not CPython ast.dump serialization. A node hashes its kind, and its children's field and hash in order; a leaf, or a literal with a
/// static value, its text or value. Comments and punctuation are left out, and a parenthesized expression is
/// the expression inside, so `(a)` and `a`, `'x'` and `"x"`, or `0x10` and `16`, hash the same. Each node's hash
/// (by tape node) is a 64-character symbol (`hex`); a hash not asked for is zeros.
///
/// `def_digest(n, h)` (decision 0083 §0): one row per definition unit, the document's root and each node `is_unit`
/// names, hashing the unit's own code. It is `tree_digest`'s hash with each nested unit replaced by its kind and
/// name, so editing a method's body changes the method's digest and not its class's or its module's.
pub fn digests(f: FactsIn<'_>, dialect: &Dialect, trees: bool, units: bool) -> (Vector<[u8; 32]>, Vector<[u8; 32]>) {
    use sha2::{Digest, Sha256};
    // Children have greater ids than their parent (preorder), so one pass from the end sees them first.
    // Each only when asked for: a node's 32 bytes each (the measure of `tree_digest` alone allocated both, and a
    // child list and 32 strings a node: 252 MB of heap for 2 reads at the M3's 300-file run, ab220).
    let mut hash: Vector<[u8; 32]> = if trees { rerail_blocks::vector![[0; 32]; f.len()] } else { Vector::new() };
    // The same hash, each nested unit standing for its kind and name.
    let mut own: Vector<[u8; 32]> = if units { rerail_blocks::vector![[0; 32]; f.len()] } else { Vector::new() };
    let mut kept: Vector<u32> = Vector::new();
    let unit = |id: u32| is_unit(dialect.family, dialect.name(f, id));
    let placeholder = |id: u32| -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(b"unit\0");
        h.update(dialect.name(f, id).as_bytes());
        h.update([0]);
        h.update(unit_name(f, dialect, id).unwrap_or_default().as_bytes());
        h.finalize().into()
    };
    for id in (0..f.len() as u32).rev() {
        let kind = dialect.name(f, id);
        kept.clear();
        kept.extend(f.children(id).iter().copied().filter(|&c| {
            let k = dialect.name(f, c);
            !is_comment(k) && (f.named(c) || !is_punct(k))
        }));
        if kind == "parenthesized_expression" && kept.len() == 1 {
            if trees {
                hash[id as usize] = hash[kept[0] as usize];
            }
            if units {
                own[id as usize] = own[kept[0] as usize];
            }
            continue;
        }
        let interpolated = dialect.family == Family::Python
            && kept.iter().any(|&c| f.named(c) && dialect.name(f, c) == "interpolation");
        // Each hash only when its relation is read: a node's two SHA-256s were most of a projection that
        // reads `def_digest` alone (struct's), 1.5 s of 2.8 s on 237 files.
        let (mut h, mut o) = (trees.then(Sha256::new), units.then(Sha256::new));
        for x in [h.as_mut(), o.as_mut()].into_iter().flatten() {
            x.update(kind.as_bytes());
            x.update([0]);
        }
        match literal(dialect.family, kind, f.text(id), interpolated).value {
            Some((value, ty)) => {
                for x in [h.as_mut(), o.as_mut()].into_iter().flatten() {
                    x.update(b"=");
                    x.update(ty.as_bytes());
                    x.update([0]);
                    x.update(value.as_bytes());
                }
            }
            None if kept.is_empty() => {
                for x in [h.as_mut(), o.as_mut()].into_iter().flatten() {
                    x.update(b"'");
                    x.update(f.text(id).as_bytes());
                }
            }
            None => {
                for &c in &kept {
                    if let Some(h) = h.as_mut() {
                        h.update(f.field(c).to_le_bytes());
                        h.update(hash[c as usize]);
                    }
                    if let Some(o) = o.as_mut() {
                        o.update(f.field(c).to_le_bytes());
                        o.update(if unit(c) { placeholder(c) } else { own[c as usize] });
                    }
                }
            }
        }
        if let Some(h) = h {
            hash[id as usize] = h.finalize().into();
        }
        if let Some(o) = o {
            own[id as usize] = o.finalize().into();
        }
    }
    (hash, own)
}

/// A digest's symbol: its 32 bytes in hex.
pub fn hex(h: &[u8; 32]) -> String {
    hex_into(h, &mut [0; 64]).to_owned()
}

/// A digest's 64-bit value, `@tree_digest`'s: its first 8 bytes, big-endian, so the number's 16 hex digits are the
/// first of its 64 (`@tree_digest_hex`).
pub fn digest_value(h: &[u8; 32]) -> i64 {
    i64::from_be_bytes(h[..8].try_into().expect("8 bytes"))
}

/// A digest's symbol written into `out`, no allocation: its 32 bytes in hex.
pub fn hex_into<'a>(h: &[u8; 32], out: &'a mut [u8; 64]) -> &'a str {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for (i, b) in h.iter().enumerate() {
        out[2 * i] = DIGITS[usize::from(b >> 4)];
        out[2 * i + 1] = DIGITS[usize::from(b & 15)];
    }
    std::str::from_utf8(out).expect("hex digits")
}
