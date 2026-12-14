//! The `.rerail` text as written: tokens, and statements before lowering (`lower`) or checking (`check`).
//!
//! Soufflé's grammar, with the additions `docs/rule-syntax/lib/core.rerail` lists: patterns (``n ~ `…` ``), named regex
//! groups in `match`, `must`/`may` heads, `.violation` with `fix` lines, `=> edits`, `join … by … sep`, and
//! `ordered by` on a declaration. The policy directives (`.policy`, `.mode`, `.scope`, …) are settings: each is kept
//! as its text, up to the end of its line. Two JSON forms stay for what has no Datalog form yet: the matcher term
//! `ast(n, { … })` and the policy document `.policy { … }`.

use crate::Error;
use crate::tape::{self, Field, Kind, Tree};
use std::cell::Cell;

/// A token, its text borrowed from the source: a string is copied only when it holds an escape (`Str`), and the
/// parser copies a token's text once, into the statement it makes.
#[derive(Clone, Debug, PartialEq)]
pub enum Tok<'s> {
    Id(&'s str),
    Str(std::borrow::Cow<'s, str>),
    Num(i64),
    /// A decimal number, as written (`0.0`).
    Float(&'s str),
    /// A backtick literal's content: a code pattern or a fix template.
    Tick(&'s str),
    /// `#include` and other `#` lines.
    Hash(&'s str),
    P(&'static str),
    /// What the lexer could not read (`lex`): only a taped parse sees one.
    Bad,
    Eof,
}

pub(crate) const PUNCT: [&str; 31] = [
    ":-", "=>", "!=", "<=", ">=", "<:", "->", "(", ")", ",", ".", ";", ":", "=", "<", ">", "!", "{", "}", "|", "@", "*", "[", "]", "-", "+",
    "/", "%", "~", "^", "&",
];

/// The punctuation a token starting with bytes `c`, `d` is (`d` 0 at the end of the text), as the first entry of
/// `PUNCT` it starts with: a two-byte one first. By the first byte, not by trying each entry (a byte compare apiece
/// was most of the lexer's time).
fn punct(c: u8, d: u8) -> Option<&'static str> {
    let two = match (c, d) {
        (b':', b'-') => 0,
        (b'=', b'>') => 1,
        (b'!', b'=') => 2,
        (b'<', b'=') => 3,
        (b'>', b'=') => 4,
        (b'<', b':') => 5,
        (b'-', b'>') => 6,
        _ => match crate::lean_scalar::PUNCT1[c as usize] {
            0 => return None,
            k => k as usize - 1,
        },
    };
    Some(PUNCT[two])
}

/// A token, and the byte range it spans.
pub type Spanned<'s> = (Tok<'s>, usize, usize);

/// A string literal's escapes: `\"`, `\\`, `\n`, `\t`, `\r`, `\u{…}` and JSON's `\uXXXX`. Any other backslash is
/// kept with the character after it, so a regex reads as written (`"\d+\.py"`).
pub fn unescape(body: &str) -> Result<String, String> {
    let mut out = String::with_capacity(body.len());
    unescape_each(body, |c| out.push(c)).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Why a string literal's escape is not one (`unescape_each`), naming the escape's hex digits as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadEscape<'s> {
    Hex(&'s str),
    CodePoint(&'s str),
    Surrogate,
}

impl core::fmt::Display for BadEscape<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BadEscape::Hex(h) => write!(f, "bad \\u escape {h:?}"),
            BadEscape::CodePoint(h) => write!(f, "bad code point {h:?}"),
            BadEscape::Surrogate => write!(f, "bad surrogate pair"),
        }
    }
}

/// A string literal's body unescaped (`unescape`'s escapes), each character given to `out` in turn, read where the
/// body lies: nothing gathered.
pub fn unescape_each<'s>(body: &'s str, mut out: impl FnMut(char)) -> Result<(), BadEscape<'s>> {
    let mut chars = body.char_indices().peekable();
    // The byte the next character starts at.
    let here = |chars: &mut core::iter::Peekable<core::str::CharIndices<'_>>| chars.peek().map_or(body.len(), |x| x.0);
    while let Some((_, c)) = chars.next() {
        if c != '\\' {
            out(c);
            continue;
        }
        match chars.next().map(|x| x.1) {
            Some('"') => out('"'),
            Some('\\') => out('\\'),
            Some('n') => out('\n'),
            Some('t') => out('\t'),
            Some('r') => out('\r'),
            Some('u') => {
                let at = here(&mut chars);
                let rest = &body[at..];
                // `\u{…}`: the digits to its `}` (the rest when it has none), the `}` consumed; else four characters.
                let (hex, used) = if let Some(r) = rest.strip_prefix('{') {
                    r.find('}').map_or((r, rest.len()), |e| (&r[..e], e + 2))
                } else {
                    let e = rest.char_indices().nth(4).map_or(rest.len(), |x| x.0);
                    (&rest[..e], e)
                };
                while here(&mut chars) < at + used {
                    chars.next();
                }
                let code = u32::from_str_radix(hex, 16).map_err(|_| BadEscape::Hex(hex))?;
                // A JSON surrogate pair: a high surrogate, then a low one (another escape is its own character).
                if (0xD800..0xDC00).contains(&code) && chars.peek().map(|x| x.1) == Some('\\') {
                    let at = here(&mut chars);
                    let rest = &body[at..];
                    let e = rest.char_indices().nth(6).map_or(rest.len(), |x| x.0);
                    if let Some(low) = rest[..e].strip_prefix("\\u").and_then(|h| u32::from_str_radix(h, 16).ok()).filter(|low| (0xDC00..0xE000).contains(low)) {
                        for _ in 0..6 {
                            chars.next();
                        }
                        let joined = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                        out(char::from_u32(joined).ok_or(BadEscape::Surrogate)?);
                        continue;
                    }
                }
                out(char::from_u32(code).ok_or(BadEscape::CodePoint(hex))?);
            }
            Some(other) => {
                out('\\');
                out(other);
            }
            None => out('\\'),
        }
    }
    Ok(())
}

/// A string as an `.rerail` literal, read back by `unescape` as the same string.
pub fn quote(s: &str) -> String {
    // Most strings need no escape: copied whole.
    if !s.chars().any(|c| matches!(c, '"' | '\\') || c.is_control()) {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        out.push_str(s);
        out.push('"');
        return out;
    }
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// What the lexer reads: the tokens, the comments' spans (a tape's extras), and the first error. A token the lexer
/// cannot read is `Tok::Bad`; an unterminated string, backtick literal or comment is one `Bad` to the end of the file.
pub struct Lexed<'s> {
    pub toks: Vec<Spanned<'s>>,
    pub comments: Vec<(usize, usize)>,
    pub error: Option<(usize, Error)>,
}

pub fn tokens(src: &str) -> Result<Vec<Spanned<'_>>, Error> {
    let lexed = lex(src);
    match lexed.error {
        Some((_, error)) => Err(error),
        None => Ok(lexed.toks),
    }
}

pub fn lex(src: &str) -> Lexed<'_> {
    let bytes = src.as_bytes();
    let (mut pos, mut out, mut comments, mut error) = (0, Vec::new(), Vec::new(), None);
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut bad = |out: &mut Vec<Spanned<'_>>, start: usize, end: usize, what: &str| {
        out.push((Tok::Bad, start, end));
        if error.is_none() {
            error = Some((start, Error::Syntax(format!("{what} at line {}", line_of(src, start)))));
        }
    };
    loop {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let start = pos;
        let rest = &src[pos..];
        let (c, d) = (bytes[pos], bytes.get(pos + 1).copied().unwrap_or(0));
        if c == b'/' && d == b'/' {
            pos += rest.find('\n').unwrap_or(rest.len());
            comments.push((start, pos));
            continue;
        }
        if c == b'/' && d == b'*' {
            match rest.find("*/") {
                Some(e) => {
                    pos += e + 2;
                    comments.push((start, pos));
                    continue;
                }
                None => {
                    bad(&mut out, start, src.len(), "unterminated comment");
                    break;
                }
            }
        }
        if c == b'"' {
            let mut end = pos + 1;
            while end < bytes.len() && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            if end >= bytes.len() {
                bad(&mut out, start, src.len(), "unterminated string");
                break;
            }
            let body = &src[pos + 1..end];
            // Borrowed unless it holds an escape.
            let value = if body.contains('\\') { unescape(body).map(std::borrow::Cow::Owned) } else { Ok(std::borrow::Cow::Borrowed(body)) };
            match value {
                Ok(value) => out.push((Tok::Str(value), start, end + 1)),
                Err(e) => bad(&mut out, start, end + 1, &e),
            }
            pos = end + 1;
        } else if c == b'`' {
            let n = bytes[pos..].iter().take_while(|&&b| b == b'`').count();
            let fence = &src[pos..pos + n];
            let body_start = pos + n;
            // Two backticks with no closing pair are the empty literal (`replace(c, ``)`).
            let close = match src[body_start..].find(fence) {
                Some(c) => c + body_start,
                None if n == 2 => {
                    out.push((Tok::Tick(""), start, pos + 2));
                    pos += 2;
                    continue;
                }
                None => {
                    bad(&mut out, start, src.len(), "unterminated backtick literal");
                    break;
                }
            };
            let mut body = &src[body_start..close];
            if n > 1 {
                body = body.strip_prefix(' ').unwrap_or(body);
                body = body.strip_suffix(' ').unwrap_or(body);
            }
            out.push((Tok::Tick(body), start, close + n));
            pos = close + n;
        } else if c.is_ascii_digit() {
            let end = pos + bytes[pos..].iter().take_while(|b| b.is_ascii_digit()).count();
            // `1.5`: a `.` between digits; `0.` ends a clause.
            if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
                let end = end + 1 + bytes[end + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
                out.push((Tok::Float(&src[pos..end]), start, end));
                pos = end;
                continue;
            }
            match src[pos..end].parse() {
                Ok(value) => out.push((Tok::Num(value), start, end)),
                Err(_) => bad(&mut out, start, end, "bad number"),
            }
            pos = end;
        } else if c == b'#' {
            let end = pos + 1 + bytes[pos + 1..].iter().take_while(|&&b| ident(b)).count();
            out.push((Tok::Hash(&src[pos + 1..end]), start, end));
            pos = end;
        } else if let Some(p) = punct(c, d) {
            out.push((Tok::P(p), start, pos + p.len()));
            pos += p.len();
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let end = pos + bytes[pos..].iter().take_while(|&&b| ident(b)).count();
            out.push((Tok::Id(&src[pos..end]), start, end));
            pos = end;
        } else {
            let end = pos + rest.chars().next().map_or(1, char::len_utf8);
            bad(&mut out, start, end, &format!("bad input {:?}", &rest[..rest.char_indices().nth(10).map_or(rest.len(), |(i, _)| i)]));
            pos = end;
        }
    }
    Lexed { toks: out, comments, error }
}

/// The terminators a rule file's lines end at: the rr language's (its adapter's `TERMINATORS`, decision 0612), so a
/// parser's line is the line a finding in the file names.
pub const TERMINATORS: rerail_tape_format::newlines::Terminators = rerail_tape_format::newlines::Terminators::Newlines;

/// The line of byte `pos`, from 1.
pub fn line_of(src: &str, pos: usize) -> usize {
    Lines::of(src).line(pos)
}

/// A rule file's lines (decision 0612): its own line index, in the tape's format, read by the tape's reads, so a
/// position's line is a search of the index, not a count from the start (which made a long file quadratic).
pub struct Lines(rerail_tape_format::newlines::Lines);

impl Lines {
    pub fn of(src: &str) -> Self {
        Lines(rerail_tape_format::newlines::Lines::of(src.as_bytes(), TERMINATORS))
    }

    /// The line of byte `pos`, from 1.
    pub fn line(&self, pos: usize) -> usize {
        self.0.line(pos) + 1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    Var(String),
    Wild,
    Num(i64),
    /// A decimal number, as written.
    Float(String),
    Str(String),
    Tick(String),
    /// `@f(…)` (`functor`), or a Soufflé built-in function such as `cat(…)`.
    Call { name: String, functor: bool, args: Vec<Term> },
    Bin { op: &'static str, l: Box<Term>, r: Box<Term> },
    /// `count : { … }`, `min x : { … }`, `join x by k sep "," : { … }`.
    Agg { op: String, over: Option<Box<Term>>, by: Vec<Term>, sep: Option<String>, body: Vec<Lit> },
    /// A JSON object argument, as written: `ast(n, { … })`.
    Json(String),
    /// `NAME: v`, an `ast` capture.
    Named(String, Box<Term>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    Atom { rel: String, args: Vec<Term>, neg: bool },
    Cmp { l: Term, op: &'static str, r: Term },
    /// `n ~ `pattern``, or `n ~ `context` at "kind"`: the pattern is the node of that kind in the parsed context
    /// (ast-grep's `pattern: {context, selector}`), for a snippet that does not parse alone (`except: pass`).
    Pattern { subject: Term, pattern: String, selector: Option<String>, neg: bool },
    /// `( a ; b )`: alternatives, each a conjunction.
    Group { alts: Vec<Vec<Lit>>, neg: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub modal: Option<String>,
    pub rel: String,
    pub args: Vec<Term>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Include(String),
    /// `.decl r(c: t, …)` and the words after it on its line (`widen 64`, `must, may`, `ordered by earlier`).
    Decl { name: String, cols: Vec<(String, String)>, tail: Vec<String> },
    Edit { name: String },
    Functor { name: String },
    Type { name: String },
    /// `.input a, b`; `params`: the relations given with Soufflé's I/O parameters, `.input r(IO=json, …)`, and
    /// the parameters' text.
    Io { output: bool, names: Vec<String>, params: Vec<(String, String)> },
    /// `.lattice L<base> { Op -> term, … }`.
    Lattice { name: String, base: String, ops: Vec<(String, Term)> },
    Pragma(Vec<String>),
    /// `.violation V(at: place, …) "message"`, its `fix` lines, its `suppress` lines, and `options { … }`.
    /// `code {c}` names the column holding the finding's code (`in "re"`: the codes it may produce), `code "X"` gives
    /// it, and `tag {t}` names an extra key field. `cross_file` after the columns makes its findings the run's.
    Violation {
        name: String,
        cols: Vec<(String, String)>,
        code: Option<Code>,
        code_in: Option<String>,
        tag: Option<String>,
        /// Declared `cross_file` (decision 0729 rule 3): its findings are the run's, as a `.decl`'s qualifier says.
        cross_file: bool,
        message: String,
        fixes: Vec<Fix>,
        suppress: Vec<Suppress>,
    },
    /// `.policy { … }`: a policy document in JSON.
    Policy(serde_json::Value),
    /// A setting directive (`.policy "id" revision 1`, `.mode`, `.scope`, …): its name and its text.
    Setting { key: String, text: String },
    Clause { heads: Vec<Head>, body: Vec<Lit>, edits: Vec<Term> },
    /// `.test name [exactly]` … `.end` (decision 0130): a test of the file's rules, its statements (`.fixture`,
    /// `.expect`: settings; the test's own declarations and clauses) in order. Lowering never reads it; only testing
    /// mode does (`logic::rr::testing`).
    Test { name: String, exactly: bool, uses: Vec<String>, items: Vec<Statement> },
    /// `.fixtures name` … `.end` (decision 0130): what the tests that name it in `uses` read (`.fixture`s, `.given`s,
    /// facts and rules). Like a test, never the program's.
    Fixtures { name: String, items: Vec<Statement> },
}

/// A `.violation`'s code: a column's value (`code {c}`), or a constant (`code "E501"`).
#[derive(Clone, Debug, PartialEq)]
pub enum Code {
    Column(String),
    Constant(String),
}

/// A `.violation`'s `suppress TOOL "rule", … [over {c}]` line: the tool comments that silence its findings, and the
/// column whose lines are read for them besides `at`'s.
#[derive(Clone, Debug, PartialEq)]
pub struct Suppress {
    pub tool: String,
    pub rules: Vec<String>,
    pub over: Option<String>,
}

/// A `.violation`'s `fix [safe] F "title"` line: the fix relation it offers.
#[derive(Clone, Debug, PartialEq)]
pub struct Fix {
    pub name: String,
    pub safe: bool,
    pub title: String,
}

/// A statement and the line it starts on.
pub type Statement = (Item, usize);

/// Reads statements; `taped` also builds the file's tree (decision 0061). Each production that makes a node opens it
/// at its first token and closes it after its last; tokens become leaves as they are read. Without a tree every
/// tree step does nothing.
pub struct Parser<'s> {
    src: &'s str,
    lines: Lines,
    toks: Vec<Spanned<'s>>,
    i: usize,
    /// Inside an aggregate's value or key, where `x :` ends the term (`agg_part`).
    no_named: bool,
    tree: Option<Tree>,
    comments: Vec<(usize, usize)>,
    /// Where the last `fail` was, in bytes.
    failed_at: Cell<usize>,
    /// The first error, and where it is: the lexer's, else the first statement's that did not parse.
    error: Option<(usize, Error)>,
    /// What each backtracking choice decided, by the token it was made at.
    choices: Choices,
}

/// What a backtracking choice (a group or a term, an aggregate or a variable, a call or an aggregate) decided, by
/// the token it was made at. A choice depends on the tokens from there and on `no_named` alone, so it decides the
/// same each time the parse comes back to that token: the path it rejected is tried there once, not again under
/// each enclosing choice that parses its text twice (which made nested parentheses cost 2^depth).
#[derive(Default)]
pub(crate) struct Choices(Vec<u8>);

impl Choices {
    /// A `(` read as a group was not one: it is a term (one bit for each `no_named`).
    pub(crate) const GROUP_IS_TERM: u8 = 1;
    /// `min (…)` read as a call was an aggregate (one bit for each `no_named`).
    pub(crate) const CALL_IS_AGGREGATE: u8 = 4;
    /// An aggregate's word with no `(` after it was looked ahead from: `AGGREGATE` holds what it is.
    pub(crate) const AGGREGATE_KNOWN: u8 = 16;
    pub(crate) const AGGREGATE: u8 = 32;

    /// `bit`, the one for `no_named` when the choice depends on it.
    pub(crate) fn of(bit: u8, no_named: bool) -> u8 {
        bit << u8::from(no_named)
    }

    pub(crate) fn get(&self, at: usize, bit: u8) -> bool {
        self.0.get(at).is_some_and(|c| c & bit != 0)
    }

    pub(crate) fn set(&mut self, at: usize, bit: u8) {
        if self.0.len() <= at {
            self.0.resize(at + 1, 0);
        }
        self.0[at] |= bit;
    }
}

/// Where a parse can go back to: the token, and the tree's state.
struct Save {
    i: usize,
    tree: Option<tape::Mark>,
}

impl<'s> Parser<'s> {
    pub fn new(src: &'s str) -> Result<Self, Error> {
        Ok(Self { src, lines: Lines::of(src), toks: tokens(src)?, i: 0, no_named: false, tree: None, comments: Vec::new(), failed_at: Cell::new(0), error: None, choices: Choices::default() })
    }

    /// A parser that builds the file's tree, and reads on past a statement that does not parse (`recover`).
    pub fn taped(src: &'s str) -> Self {
        let lexed = lex(src);
        Self {
            src,
            lines: Lines::of(src),
            toks: lexed.toks,
            i: 0,
            no_named: false,
            tree: Some(Tree::new(src.len())),
            comments: lexed.comments,
            failed_at: Cell::new(0),
            error: lexed.error,
            choices: Choices::default(),
        }
    }

    /// The tree read, in preorder with its comments (`tape::flatten`), and the first error.
    pub fn into_tape(self) -> (Vec<tape::Node>, Option<(usize, Error)>) {
        let nodes = self.tree.as_ref().map_or_else(Vec::new, |tree| tape::flatten(tree, &self.comments));
        (nodes, self.error)
    }

    fn peek(&self) -> &Tok<'s> {
        self.peek_at(0)
    }

    fn peek_at(&self, k: usize) -> &Tok<'s> {
        self.toks.get(self.i + k).map_or(&Tok::Eof, |t| &t.0)
    }

    fn is_p(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::P(q) if *q == p)
    }

    fn is_p_at(&self, k: usize, p: &str) -> bool {
        matches!(self.peek_at(k), Tok::P(q) if *q == p)
    }

    fn is_id(&self, id: &str) -> bool {
        matches!(self.peek(), Tok::Id(s) if *s == id)
    }

    fn start(&self) -> usize {
        self.toks.get(self.i).map_or(self.src.len(), |t| t.1)
    }

    fn line(&self) -> usize {
        self.lines.line(self.start())
    }

    /// The line of the token before the next one.
    fn last_line(&self) -> usize {
        self.i.checked_sub(1).and_then(|i| self.toks.get(i)).map_or(0, |t| self.lines.line(t.2.saturating_sub(1)))
    }

    fn fail<T>(&self, what: &str) -> Result<T, Error> {
        let at = self.start();
        self.failed_at.set(at);
        let near: String = self.src[at..].chars().take(40).collect();
        Err(Error::Syntax(format!("line {}: expected {what}, got {:?} near {near:?}", self.lines.line(at), self.peek())))
    }

    // The tree's steps.

    fn save(&self) -> Save {
        Save { i: self.i, tree: self.tree.as_ref().map(|tree| tree.mark(self.i)) }
    }

    fn restore(&mut self, save: Save) {
        self.i = save.i;
        if let (Some(tree), Some(mark)) = (&mut self.tree, save.tree) {
            tree.reset(mark);
        }
    }

    fn open(&mut self, kind: Kind) {
        let at = self.start();
        if let Some(tree) = &mut self.tree {
            tree.push(kind as u16, at, at, true);
        }
    }

    fn close(&mut self) {
        let end = self.i.checked_sub(1).and_then(|i| self.toks.get(i)).map_or(0, |t| t.2);
        if let Some(tree) = &mut self.tree {
            tree.close(end);
        }
    }

    fn here(&self) -> usize {
        self.tree.as_ref().map_or(0, Tree::here)
    }

    fn wrap(&mut self, from: usize, kind: Kind) {
        if let Some(tree) = &mut self.tree {
            tree.wrap(from, kind as u16);
        }
    }

    /// Gives the open node's last child `field`.
    fn field(&mut self, field: Field) {
        if let Some(tree) = &mut self.tree
            && let Some(last) = tree.last()
        {
            tree.nodes[last as usize].field = field as u16;
        }
    }

    /// A leaf of `kind` over tokens `from..to`.
    fn leaf_over(&mut self, kind: u16, from: usize, to: usize) {
        if let Some(tree) = &mut self.tree
            && from < to
            && to <= self.toks.len()
        {
            tree.push(kind, self.toks[from].1, self.toks[to - 1].2, false);
        }
    }

    /// The next token, as a leaf of `kind`.
    fn bump_as(&mut self, kind: Kind) {
        self.leaf_over(kind as u16, self.i, self.i + 1);
        self.i += 1;
    }

    /// The anonymous token `text` at token `at`.
    fn anon_over(&mut self, text: &str, at: usize) {
        if self.tree.is_some() {
            let kind = tape::anonymous(text).unwrap_or(Kind::Identifier as u16);
            self.leaf_over(kind, at, at + 1);
        }
    }

    /// The next token, a token the grammar implies: the tape leaves it out (a named-only tape, decision 0161;
    /// `docs/parser-generators/32-named-only-rr-tapes.md`). The kind and the named children say where it is.
    fn implied(&mut self) {
        self.i += 1;
    }

    /// The next token, as an anonymous leaf (punctuation, a reserved word): a token the tape stores.
    fn anon(&mut self) {
        if self.tree.is_some() {
            let kind = match self.peek() {
                Tok::P(p) => tape::anonymous(p),
                Tok::Id(s) => tape::anonymous(s),
                Tok::Hash(h) => tape::anonymous(&format!("#{h}")),
                _ => None,
            };
            self.leaf_over(kind.unwrap_or(Kind::Identifier as u16), self.i, self.i + 1);
        }
        self.i += 1;
    }

    /// The next token as one of a line's words (a modifier, a setting's argument), given `field` if it is named.
    fn word(&mut self, field: Field) -> Result<(), Error> {
        let kind = match self.peek() {
            Tok::Id(_) => Kind::Identifier,
            Tok::Num(_) => Kind::Number,
            Tok::Float(_) => Kind::Float,
            Tok::Str(_) => Kind::String,
            Tok::Tick(_) => Kind::CodeLiteral,
            Tok::Bad => return self.fail("a word"),
            Tok::P(_) | Tok::Hash(_) | Tok::Eof => {
                self.anon();
                return Ok(());
            }
        };
        self.bump_as(kind);
        self.field(field);
        Ok(())
    }

    // Tokens.

    /// The punctuation `p`, implied: the tape leaves it out.
    fn p(&mut self, p: &str) -> Result<(), Error> {
        if self.is_p(p) {
            self.implied();
            Ok(())
        } else {
            self.fail(&format!("{p:?}"))
        }
    }

    /// The punctuation `p`, stored: where the named children do not say it is there.
    fn p_stored(&mut self, p: &str) -> Result<(), Error> {
        if self.is_p(p) {
            self.anon();
            Ok(())
        } else {
            self.fail(&format!("{p:?}"))
        }
    }

    fn id(&mut self) -> Result<String, Error> {
        match self.peek().clone() {
            Tok::Id(s) => {
                self.bump_as(Kind::Identifier);
                Ok(s.to_owned())
            }
            _ => self.fail("an identifier"),
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        match self.peek().clone() {
            Tok::Str(s) => {
                self.bump_as(Kind::String);
                Ok(s.into_owned())
            }
            _ => self.fail("a string"),
        }
    }

    /// Items separated by commas, up to `close`, each given `field`.
    fn list<T>(&mut self, close: &str, field: Field, mut item: impl FnMut(&mut Self) -> Result<T, Error>) -> Result<Vec<T>, Error> {
        let mut out = Vec::new();
        if self.is_p(close) {
            return Ok(out);
        }
        out.push(item(self)?);
        self.field(field);
        while self.is_p(",") {
            self.implied();
            out.push(item(self)?);
            self.field(field);
        }
        Ok(out)
    }

    /// The text of a balanced `{ … }`, braces included. Its tokens make no leaves: the caller makes one.
    fn braces(&mut self) -> Result<String, Error> {
        let start = self.start();
        if !self.is_p("{") {
            return self.fail("\"{\"");
        }
        self.i += 1;
        let mut depth = 1;
        while depth > 0 {
            match self.peek() {
                Tok::P("{") => depth += 1,
                Tok::P("}") => depth -= 1,
                Tok::Eof => return self.fail("a closing brace"),
                Tok::Bad => return self.fail("a closing brace"),
                _ => {}
            }
            self.i += 1;
        }
        Ok(self.src[start..self.toks[self.i - 1].2].to_owned())
    }

    /// `{ … }` as one `json_object` leaf, given `field`.
    fn json(&mut self, field: Field) -> Result<String, Error> {
        let from = self.i;
        let text = self.braces()?;
        self.leaf_over(Kind::JsonObject as u16, from, self.i);
        self.field(field);
        Ok(text)
    }

    /// `{c}`: a column named in braces (`code {c}`, `tag {t}`, `over {n}`), its name an identifier given `field`.
    fn brace_column(&mut self, field: Field) -> Result<String, Error> {
        let from = self.i;
        let text = self.braces()?;
        if self.i - from == 3 && matches!(self.toks[from + 1].0, Tok::Id(_)) {
            // `{` and `}` around one name are implied.
            self.leaf_over(Kind::Identifier as u16, from + 1, from + 2);
            self.field(field);
        } else {
            self.leaf_over(Kind::RawText as u16, from, self.i);
            self.field(field);
        }
        Ok(text.trim_start_matches('{').trim_end_matches('}').trim().to_owned())
    }

    /// A type: `number`, `node`, `flat<>`, `shortlex_min<>`.
    fn ty(&mut self) -> Result<String, Error> {
        self.open(Kind::Type);
        let mut t = self.id()?;
        self.field(Field::Name);
        // `<` and `>` around an argument are implied; `<>` is stored.
        if self.is_p("<") {
            let inner = if self.is_p_at(1, ">") {
                self.anon();
                self.anon();
                String::new()
            } else {
                self.implied();
                let inner = self.id()?;
                self.field(Field::Argument);
                self.p(">")?;
                inner
            };
            t = format!("{t}<{inner}>");
        }
        self.close();
        Ok(t)
    }

    fn columns(&mut self) -> Result<Vec<(String, String)>, Error> {
        self.open(Kind::ColumnList);
        self.p("(")?;
        let cols = self.list(")", Field::Column, |p| {
            p.open(Kind::Column);
            let c = p.id()?;
            p.field(Field::Name);
            p.p(":")?;
            let t = p.ty()?;
            p.field(Field::Type);
            p.close();
            Ok((c, t))
        })?;
        self.p(")")?;
        self.close();
        self.field(Field::Columns);
        Ok(cols)
    }

    /// `( term, … )`, given the field `arguments`.
    fn arguments(&mut self) -> Result<Vec<Term>, Error> {
        self.open(Kind::ArgumentList);
        self.p("(")?;
        let args = self.list(")", Field::Argument, Self::term)?;
        self.p(")")?;
        self.close();
        self.field(Field::Arguments);
        Ok(args)
    }

    /// The words left on the current line: a declaration's modifiers, each a leaf given `field`.
    fn rest_of_line(&mut self, line: usize, field: Field) -> Result<Vec<String>, Error> {
        let mut out = Vec::new();
        while !matches!(self.peek(), Tok::Eof) && self.line() == line {
            out.push(match self.peek() {
                Tok::Id(s) => (*s).to_owned(),
                Tok::Num(n) => n.to_string(),
                Tok::Float(f) => (*f).to_owned(),
                Tok::Str(s) => s.to_string(),
                Tok::P(p) => (*p).to_owned(),
                other => format!("{other:?}"),
            });
            self.word(field)?;
        }
        Ok(out)
    }

    /// The tokens left on the current line, as one `raw_text` leaf given `field`.
    fn raw_line(&mut self, line: usize, field: Field) -> Result<(), Error> {
        let from = self.i;
        while !matches!(self.peek(), Tok::Eof) && self.line() == line {
            if *self.peek() == Tok::Bad {
                return self.fail("a word");
            }
            self.i += 1;
        }
        self.leaf_over(Kind::RawText as u16, from, self.i);
        self.field(field);
        Ok(())
    }

    pub fn statements(&mut self) -> Result<Vec<Statement>, Error> {
        let mut out = Vec::new();
        while *self.peek() != Tok::Eof {
            let line = self.line();
            let save = self.save();
            match self.statement(line) {
                Ok(item) => out.push((item, line)),
                Err(error) if self.tree.is_some() => self.recover(save, error),
                Err(error) => return Err(error),
            }
        }
        Ok(out)
    }

    /// After a statement that did not parse: one ERROR leaf from its first token to where parsing resumes, the next
    /// `#include`, a `.word` at the start of a line, or the token after the next `.` that ends a clause.
    fn recover(&mut self, save: Save, error: Error) {
        if self.error.is_none() {
            self.error = Some((self.failed_at.get(), error));
        }
        let first = save.i;
        self.restore(save);
        let line_start = |at: usize| self.src[..at].bytes().rev().take_while(|b| !TERMINATORS.last_bytes().contains(b)).all(|b| b.is_ascii_whitespace());
        let mut k = first + 1;
        while k < self.toks.len() {
            match &self.toks[k].0 {
                Tok::Hash(_) => break,
                Tok::P(".") if matches!(self.toks.get(k + 1).map(|t| &t.0), Some(Tok::Id(_))) && line_start(self.toks[k].1) => break,
                Tok::P(".") => {
                    k += 1;
                    break;
                }
                _ => k += 1,
            }
        }
        let k = k.min(self.toks.len());
        self.leaf_over(tape::ERROR, first, k);
        self.i = k;
    }

    fn statement(&mut self, line: usize) -> Result<Item, Error> {
        if let Tok::Hash(h) = self.peek().clone() {
            self.open(Kind::Include);
            self.implied();
            if h != "include" {
                return self.fail("#include");
            }
            let path = self.string()?;
            self.field(Field::Path);
            self.close();
            Ok(Item::Include(path))
        } else if self.is_p(".") && matches!(self.peek_at(1), Tok::Id(d) if *d == "test" || *d == "fixtures") {
            self.test()
        } else if self.is_p(".") && matches!(self.peek_at(1), Tok::Id(d) if *d == "end") {
            self.fail("a `.test` or `.fixtures` before its `.end`")
        } else if self.is_p(".")
            && let Tok::Id(d) = self.peek_at(1).clone()
        {
            let policy = d == "policy" && self.is_p_at(2, "{");
            let kind = match d {
                "decl" => Kind::Declaration,
                "edit" => Kind::EditDeclaration,
                "functor" => Kind::FunctorDeclaration,
                "type" => Kind::TypeDeclaration,
                "input" | "output" => Kind::IoDirective,
                "lattice" => Kind::LatticeDeclaration,
                "pragma" => Kind::Pragma,
                "violation" => Kind::ViolationDeclaration,
                "policy" if policy => Kind::PolicyDocument,
                _ => Kind::Setting,
            };
            self.open(kind);
            match tape::directive(d).filter(|_| kind != Kind::Setting) {
                // A directive's `.word` is implied by its kind, but `.input` and `.output`, which share one.
                // Under a kind whose tail may hold any punctuation (a declaration's, a functor's
                // modifiers), a `.` is not implied anywhere: its `.` is stored, its word implied.
                Some(keyword) => {
                    if kind == Kind::IoDirective {
                        self.leaf_over(keyword, self.i, self.i + 2);
                        self.i += 2;
                    } else if matches!(kind, Kind::Declaration | Kind::FunctorDeclaration) {
                        self.anon();
                        self.implied();
                    } else {
                        self.i += 2;
                    }
                }
                // A setting's `.`: stored, as its arguments may hold a `.`.
                None => {
                    self.anon();
                    self.bump_as(Kind::Identifier);
                    self.field(Field::Name);
                }
            }
            let item = self.directive(line, d.to_owned())?;
            self.close();
            Ok(item)
        } else {
            self.clause()
        }
    }

    /// `.test name [exactly] [uses a, b]` or `.fixtures name`, its statements, `.end` (decision 0130). The kind
    /// implies `.test` (`.fixtures`), `uses`, its commas and `.end`.
    fn test(&mut self) -> Result<Item, Error> {
        let test = matches!(self.peek_at(1), Tok::Id(d) if *d == "test");
        self.open(if test { Kind::TestBlock } else { Kind::FixturesBlock });
        self.implied();
        self.implied();
        let name = self.id()?;
        self.field(Field::Name);
        let exactly = test && self.is_id("exactly");
        if exactly {
            self.bump_as(Kind::Identifier);
            self.field(Field::Modifier);
        }
        let mut uses = Vec::new();
        if test && self.is_id("uses") {
            self.implied();
            uses.push(self.id()?);
            self.field(Field::Argument);
            while self.is_p(",") {
                self.implied();
                uses.push(self.id()?);
                self.field(Field::Argument);
            }
        }
        let mut items = Vec::new();
        loop {
            if *self.peek() == Tok::Eof {
                return self.fail("`.end`");
            }
            if self.is_p(".") && matches!(self.peek_at(1), Tok::Id(d) if *d == "end") {
                self.implied();
                self.implied();
                break;
            }
            if self.is_p(".") && matches!(self.peek_at(1), Tok::Id(d) if *d == "test" || *d == "fixtures") {
                return self.fail("`.end` (tests and fixtures do not nest)");
            }
            let line = self.line();
            let item = self.statement(line)?;
            self.field(Field::Body);
            items.push((item, line));
        }
        self.close();
        Ok(if test { Item::Test { name, exactly, uses, items } } else { Item::Fixtures { name, items } })
    }

    /// A directive's statement, after its `.word`.
    fn directive(&mut self, line: usize, d: String) -> Result<Item, Error> {
        Ok(match d.as_str() {
            "decl" => {
                let name = self.id()?;
                self.field(Field::Name);
                let cols = self.columns()?;
                let at = self.last_line();
                Item::Decl { name, cols, tail: self.rest_of_line(at, Field::Modifier)? }
            }
            "edit" => {
                let name = self.id()?;
                self.field(Field::Name);
                self.columns()?;
                Item::Edit { name }
            }
            "functor" => {
                let name = self.id()?;
                self.field(Field::Name);
                self.columns()?;
                // Stored: a functor's modifiers may hold a `:`.
                self.p_stored(":")?;
                self.ty()?;
                self.field(Field::ReturnType);
                let at = self.last_line();
                self.rest_of_line(at, Field::Modifier)?;
                Item::Functor { name }
            }
            "type" => {
                let name = self.id()?;
                self.field(Field::Name);
                let at = self.last_line();
                self.raw_line(at, Field::Definition)?;
                Item::Type { name }
            }
            "input" | "output" => {
                let mut params = Vec::new();
                let names = self.list(".", Field::Relation, |p| {
                    p.open(Kind::IoRelation);
                    let name = p.id()?;
                    p.field(Field::Name);
                    if p.is_p("(") {
                        let start = p.start();
                        // The parentheses around parameters are implied; `()` is stored.
                        let open = p.i;
                        p.i += 1;
                        let from = p.i;
                        let mut depth = 1;
                        while depth > 0 {
                            match p.peek() {
                                Tok::P("(") => depth += 1,
                                Tok::P(")") => depth -= 1,
                                Tok::Eof | Tok::Bad => return p.fail("a closing parenthesis"),
                                _ => {}
                            }
                            p.i += 1;
                        }
                        let close = p.i - 1;
                        if from == close {
                            // `()`: the `(` takes the field.
                            p.anon_over("(", open);
                            p.field(Field::Parameters);
                            p.anon_over(")", close);
                        } else {
                            p.leaf_over(Kind::RawText as u16, from, close);
                            p.field(Field::Parameters);
                        }
                        let text = p.src[start + 1..p.toks[close].1].to_owned();
                        params.push((name.clone(), text));
                    }
                    p.close();
                    Ok(name)
                })?;
                Item::Io { output: d == "output", names, params }
            }
            "lattice" => {
                let name = self.id()?;
                self.field(Field::Name);
                self.p("<")?;
                let base = if self.is_p(">") {
                    String::new()
                } else {
                    let base = self.id()?;
                    self.field(Field::Base);
                    base
                };
                self.p(">")?;
                self.p("{")?;
                let ops = self.list("}", Field::Operation, |p| {
                    p.open(Kind::LatticeOperation);
                    let op = p.id()?;
                    p.field(Field::Name);
                    p.p("->")?;
                    // A functor named, not called: `Lub -> @shortlex_min`.
                    if p.is_p("@") && matches!(p.peek_at(1), Tok::Id(_)) && !p.is_p_at(2, "(") {
                        p.open(Kind::FunctorCall);
                        p.implied();
                        let name = p.id()?;
                        p.field(Field::Function);
                        p.close();
                        p.field(Field::Value);
                        p.close();
                        return Ok((op, Term::Call { name, functor: true, args: Vec::new() }));
                    }
                    let t = p.term()?;
                    p.field(Field::Value);
                    p.close();
                    Ok((op, t))
                })?;
                self.p("}")?;
                Item::Lattice { name, base, ops }
            }
            "pragma" => {
                let mut words = Vec::new();
                while let Tok::Str(_) = self.peek() {
                    words.push(self.string()?);
                    self.field(Field::Argument);
                }
                Item::Pragma(words)
            }
            "violation" => {
                let name = self.id()?;
                self.field(Field::Name);
                let cols = self.columns()?;
                let cross_file = self.is_id("cross_file");
                if cross_file {
                    self.bump_as(Kind::Identifier);
                    self.field(Field::Modifier);
                }
                // `code {c}`: the finding's code, from a column (`in "re"` after it: the codes it may produce);
                // `code "X"`: a constant code; `tag {t}`: an extra key field.
                let (mut code, mut code_in, mut tag) = (None, None, None);
                loop {
                    if self.is_id("code") && matches!(self.peek_at(1), Tok::Str(_)) {
                        self.implied();
                        code = Some(Code::Constant(self.string()?));
                        self.field(Field::Code);
                    } else if (self.is_id("code") || self.is_id("tag")) && self.is_p_at(1, "{") {
                        let is_code = self.is_id("code");
                        self.open(if is_code { Kind::CodeColumn } else { Kind::TagColumn });
                        self.implied();
                        let column = self.brace_column(Field::Column)?;
                        if is_code {
                            code = Some(Code::Column(column));
                            if self.is_id("in") && matches!(self.peek_at(1), Tok::Str(_)) {
                                self.implied();
                                code_in = Some(self.string()?);
                                self.field(Field::Codes);
                            }
                        } else {
                            tag = Some(column);
                        }
                        self.close();
                        self.field(if is_code { Field::Code } else { Field::Tag });
                    } else {
                        break;
                    }
                }
                let message = self.string()?;
                self.field(Field::Message);
                let (mut fixes, mut suppress) = (Vec::new(), Vec::new());
                // Continuation lines: `fix [safe] name "…"`, `suppress TOOL "rule", …`, `options { … }`.
                loop {
                    if self.is_id("fix") && matches!(self.peek_at(1), Tok::Id(_)) {
                        self.open(Kind::FixLine);
                        // `fix` is stored, as `fix safe` is stored whole; and `safe`, as nothing
                        // else says it is there.
                        self.anon();
                        let safe = self.is_id("safe") && matches!(self.peek_at(1), Tok::Id(_));
                        if safe {
                            self.anon();
                        }
                        let name = self.id()?;
                        self.field(Field::Relation);
                        let title = self.string()?;
                        self.field(Field::Description);
                        self.close();
                        self.field(Field::Fix);
                        fixes.push(Fix { name, safe, title });
                    } else if self.is_id("suppress") && matches!(self.peek_at(1), Tok::Id(_)) && matches!(self.peek_at(2), Tok::Str(_)) {
                        self.open(Kind::SuppressLine);
                        self.implied();
                        let tool = self.id()?;
                        self.field(Field::Tool);
                        let mut rules = vec![self.string()?];
                        self.field(Field::Rule);
                        while self.is_p(",") && matches!(self.peek_at(1), Tok::Str(_)) {
                            self.implied();
                            rules.push(self.string()?);
                            self.field(Field::Rule);
                        }
                        // `over {c}`: the comment is read on the lines of column c's node too.
                        let mut over = None;
                        if self.is_id("over") && self.is_p_at(1, "{") {
                            self.implied();
                            over = Some(self.brace_column(Field::Over)?);
                        }
                        self.close();
                        self.field(Field::Suppress);
                        suppress.push(Suppress { tool, rules, over });
                    } else if self.is_id("options") && self.is_p_at(1, "{") {
                        self.implied();
                        self.json(Field::Options)?;
                    } else {
                        break;
                    }
                }
                Item::Violation { name, cols, code, code_in, tag, cross_file, message, fixes, suppress }
            }
            "policy" if self.is_p("{") => {
                let text = self.json(Field::Document)?;
                Item::Policy(serde_json::from_str(&text).map_err(|e| Error::Syntax(format!("line {line}: bad .policy document: {e}")))?)
            }
            _ => {
                // A setting: its text to the end of the line, and any `{ … }` it opens; a line that ends in `,`
                // goes on to the next.
                let start = self.start();
                let mut end = start;
                let mut line = line;
                while !matches!(self.peek(), Tok::Eof) && (self.line() == line || (self.i > 0 && self.toks[self.i - 1].0 == Tok::P(","))) {
                    line = self.line();
                    if self.is_p("{") {
                        self.json(Field::Argument)?;
                    } else {
                        self.word(Field::Argument)?;
                    }
                    end = self.toks[self.i - 1].2;
                }
                Item::Setting { key: d, text: self.src[start..end.max(start)].to_owned() }
            }
        })
    }

    fn head(&mut self) -> Result<Head, Error> {
        self.open(Kind::Head);
        let modal = if (self.is_id("must") || self.is_id("may")) && matches!(self.peek_at(1), Tok::Id(_)) {
            let Tok::Id(modal) = self.peek().clone() else { unreachable!() };
            self.anon();
            self.field(Field::Modal);
            Some(modal.to_owned())
        } else {
            None
        };
        let rel = self.id()?;
        self.field(Field::Relation);
        let args = self.arguments()?;
        self.close();
        Ok(Head { modal, rel, args })
    }

    fn clause(&mut self) -> Result<Item, Error> {
        self.open(Kind::Clause);
        let mut heads = vec![self.head()?];
        self.field(Field::Head);
        while self.is_p(",") {
            self.implied();
            heads.push(self.head()?);
            self.field(Field::Head);
        }
        let mut body = Vec::new();
        if self.is_p(":-") {
            self.implied();
            let alts = self.disjunction()?;
            self.field(Field::Body);
            body = if alts.len() == 1 { alts.into_iter().next().expect("one") } else { vec![Lit::Group { alts, neg: false }] };
        }
        let mut edits = Vec::new();
        if self.is_p("=>") {
            self.implied();
            edits = self.list(".", Field::Edit, Self::term)?;
        }
        self.p(".")?;
        self.close();
        Ok(Item::Clause { heads, body, edits })
    }

    /// A body: a `conjunction`, or a `disjunction` of them where a `;` follows the first.
    fn disjunction(&mut self) -> Result<Vec<Vec<Lit>>, Error> {
        let from = self.here();
        let mut alts = vec![self.conjunction()?];
        if self.is_p(";") {
            self.wrap(from, Kind::Disjunction);
            self.field(Field::Alternative);
            while self.is_p(";") {
                self.implied();
                alts.push(self.conjunction()?);
                self.field(Field::Alternative);
            }
            self.close();
        }
        Ok(alts)
    }

    fn conjunction(&mut self) -> Result<Vec<Lit>, Error> {
        self.open(Kind::Conjunction);
        let mut out = vec![self.literal()?];
        self.field(Field::Literal);
        while self.is_p(",") {
            self.implied();
            out.push(self.literal()?);
            self.field(Field::Literal);
        }
        self.close();
        Ok(out)
    }

    fn literal(&mut self) -> Result<Lit, Error> {
        if self.is_p("!") {
            self.open(Kind::Negation);
            self.implied();
            let inner = self.literal()?;
            self.field(Field::Operand);
            self.close();
            return Ok(match inner {
                Lit::Atom { rel, args, neg } => Lit::Atom { rel, args, neg: !neg },
                Lit::Pattern { subject, pattern, selector, neg } => Lit::Pattern { subject, pattern, selector, neg: !neg },
                Lit::Group { alts, neg } => Lit::Group { alts, neg: !neg },
                Lit::Cmp { .. } => return self.fail("an atom after !"),
            });
        }
        let term = Choices::of(Choices::GROUP_IS_TERM, self.no_named);
        if self.is_p("(") && !self.choices.get(self.i, term) {
            // A group `( a ; b )`, or a parenthesized term that a comparison follows: `(a - b) * 10 > o`. A `(` found
            // to be a term is read as one when the parse comes back to it (`Choices`).
            let save = self.save();
            self.open(Kind::Group);
            self.implied();
            let group = self.disjunction().and_then(|alts| {
                self.field(Field::Body);
                self.p(")").map(|()| alts)
            });
            let term_follows = matches!(self.peek(), Tok::P("=" | "!=" | "<" | "<=" | ">" | ">=" | "+" | "-" | "*" | "/" | "%"));
            match group {
                Ok(alts) if !term_follows => {
                    self.close();
                    return Ok(Lit::Group { alts, neg: false });
                }
                _ => {
                    self.restore(save);
                    self.choices.set(self.i, term);
                }
            }
        }
        let from = self.here();
        let l = self.term()?;
        if self.is_p("~") {
            self.wrap(from, Kind::PatternMatch);
            self.field(Field::Subject);
            self.implied();
            let pattern = match self.peek().clone() {
                Tok::Tick(t) => t.to_owned(),
                _ => return self.fail("a backtick pattern"),
            };
            self.bump_as(Kind::CodeLiteral);
            self.field(Field::Pattern);
            let mut selector = None;
            if self.is_id("at") && matches!(self.peek_at(1), Tok::Str(_)) {
                self.implied();
                if let Tok::Str(s) = self.peek().clone() {
                    selector = Some(s.into_owned());
                }
                self.bump_as(Kind::String);
                self.field(Field::Selector);
            }
            self.close();
            return Ok(Lit::Pattern { subject: l, pattern, selector, neg: false });
        }
        let op = match self.peek() {
            Tok::P(p @ ("=" | "!=" | "<" | "<=" | ">" | ">=")) => *p,
            _ => {
                return match l {
                    Term::Call { name, functor: false, args } => {
                        self.retag_atom();
                        Ok(Lit::Atom { rel: name, args, neg: false })
                    }
                    _ => self.fail("an atom or a comparison"),
                };
            }
        };
        self.wrap(from, Kind::Comparison);
        self.field(Field::Left);
        self.anon();
        self.field(Field::Operator);
        let r = self.term()?;
        self.field(Field::Right);
        self.close();
        Ok(Lit::Cmp { l, op, r })
    }

    /// The `call` just read is a literal: an `atom`, whose function is its `relation`.
    fn retag_atom(&mut self) {
        if let Some(tree) = &mut self.tree
            && let Some(call) = tree.last()
        {
            tree.nodes[call as usize].kind = Kind::Atom as u16;
            let children = tree.nodes[call as usize].children.clone();
            for child in children {
                let node = &mut tree.nodes[child as usize];
                if node.field == Field::Function as u16 {
                    node.field = Field::Relation as u16;
                }
            }
        }
    }

    pub fn term(&mut self) -> Result<Term, Error> {
        let from = self.here();
        let mut l = self.product()?;
        while let Tok::P(op @ ("+" | "-")) = self.peek() {
            let op = *op;
            self.wrap(from, Kind::BinaryExpression);
            self.field(Field::Left);
            self.anon();
            self.field(Field::Operator);
            let r = self.product()?;
            self.field(Field::Right);
            self.close();
            l = Term::Bin { op, l: Box::new(l), r: Box::new(r) };
        }
        Ok(l)
    }

    fn product(&mut self) -> Result<Term, Error> {
        let from = self.here();
        let mut l = self.primary()?;
        while let Tok::P(op @ ("*" | "/" | "%")) = self.peek() {
            let op = *op;
            self.wrap(from, Kind::BinaryExpression);
            self.field(Field::Left);
            self.anon();
            self.field(Field::Operator);
            let r = self.primary()?;
            self.field(Field::Right);
            self.close();
            l = Term::Bin { op, l: Box::new(l), r: Box::new(r) };
        }
        Ok(l)
    }

    /// An aggregate, from its operator word `op`: `count : { … }`, `min x : { … }`, `join x by k sep "," : { … }`.
    fn aggregate(&mut self, op: String) -> Result<Term, Error> {
        self.open(Kind::Aggregate);
        // `count` is implied: the only aggregate with a body alone. Any other word is stored.
        if op == "count" && self.is_p_at(1, ":") {
            self.implied();
        } else {
            self.anon();
            self.field(Field::Operator);
        }
        let over = if self.is_p(":") {
            None
        } else {
            let over = self.agg_part()?;
            self.field(Field::Value);
            Some(Box::new(over))
        };
        let (mut by, mut sep) = (Vec::new(), None);
        // `by` and `sep` are stored (`by (k)` is stored whole, so `by` is wherever it stands); the
        // parentheses around keys too (`by (k)` is not `by k`).
        let mut keys_closed = false;
        if self.is_id("by") {
            self.anon();
            if self.is_p("(") {
                self.anon();
                by = self.list(")", Field::Key, Self::term)?;
                self.p_stored(")")?;
                keys_closed = true;
            } else {
                by.push(self.agg_part()?);
                self.field(Field::Key);
            }
        }
        if self.is_id("sep") {
            self.anon();
            sep = Some(self.string()?);
            self.field(Field::Separator);
            keys_closed = false;
        }
        // The `:` is stored: `by (k) : {` holds it beside a stored `)`, so the gap is stored whole,
        // and under an aggregate a `:` is then stored everywhere. The `{` is stored in that gap
        // alone (after a key list's `)` with no `sep`); elsewhere it is implied.
        self.p_stored(":")?;
        if keys_closed {
            self.p_stored("{")?;
        } else {
            self.p("{")?;
        }
        let alts = self.disjunction()?;
        self.field(Field::Body);
        self.p("}")?;
        self.close();
        let body = if alts.len() == 1 { alts.into_iter().next().expect("one") } else { vec![Lit::Group { alts, neg: false }] };
        Ok(Term::Agg { op, over, by, sep, body })
    }

    fn primary(&mut self) -> Result<Term, Error> {
        let (t, kind) = match self.peek().clone() {
            Tok::Num(n) => (Term::Num(n), Kind::Number),
            Tok::Float(f) => (Term::Float(f.to_owned()), Kind::Float),
            Tok::Str(s) => (Term::Str(s.into_owned()), Kind::String),
            Tok::Tick(t) => (Term::Tick(t.to_owned()), Kind::CodeLiteral),
            // A negative literal is one token: `-1` is a `number` that spans the sign.
            Tok::P("-") if matches!(self.peek_at(1), Tok::Num(_) | Tok::Float(_)) => {
                let from = self.i;
                let term = match self.peek_at(1).clone() {
                    Tok::Num(n) => Term::Num(-n),
                    Tok::Float(f) => Term::Float(format!("-{f}")),
                    _ => unreachable!(),
                };
                let kind = if matches!(term, Term::Num(_)) { Kind::Number } else { Kind::Float };
                self.i += 2;
                self.leaf_over(kind as u16, from, from + 2);
                return Ok(term);
            }
            // `-x`, `-f(x)`: zero minus it.
            Tok::P("-") => {
                // The `-` is implied: a unary expression has no other operator.
                self.open(Kind::UnaryExpression);
                self.implied();
                let operand = self.primary()?;
                self.field(Field::Operand);
                self.close();
                return Ok(Term::Bin { op: "-", l: Box::new(Term::Num(0)), r: Box::new(operand) });
            }
            Tok::P("(") => {
                self.open(Kind::ParenthesizedExpression);
                self.implied();
                let t = self.term()?;
                self.field(Field::Expression);
                self.p(")")?;
                self.close();
                return Ok(t);
            }
            Tok::P("{") => return Ok(Term::Json(self.json(Field::None)?)),
            Tok::P("@") => {
                self.open(Kind::FunctorCall);
                self.implied();
                let name = self.id()?;
                self.field(Field::Function);
                let args = self.arguments()?;
                self.close();
                return Ok(Term::Call { name, functor: true, args });
            }
            Tok::Id("_") => (Term::Wild, Kind::Wildcard),
            Tok::Id(s) if s == "count" && self.is_p_at(1, ":") => return self.aggregate(s.to_owned()),
            // `min (a, b)`: a call, unless a `:` follows the parentheses (`min (a + b) : { … }`).
            Tok::Id(s) if matches!(s, "min" | "max" | "sum" | "product" | "mean" | "join") && self.is_p_at(1, "(") => return self.call_or_aggregate(s.to_owned()),
            // `sum x : {…}`, `sum strlen(x) - strlen(a) : {…}`, `join x by k sep "," : {…}`: an aggregate over a term,
            // when a `:`, `by` or `sep` follows it; otherwise a variable named like an aggregate.
            Tok::Id(s) if matches!(s, "min" | "max" | "sum" | "product" | "mean" | "join") && !matches!(self.peek_at(1), Tok::P("," | ")" | "=" | "!=" | "<" | ">" | "<=" | ">=" | "+" | "-" | "*" | "/" | "%" | "." | ";" | "}")) => {
                let aggregate = if self.choices.get(self.i, Choices::AGGREGATE_KNOWN) {
                    self.choices.get(self.i, Choices::AGGREGATE)
                } else {
                    let save = self.save();
                    self.i += 1;
                    let aggregate = self.agg_part().is_ok() && (self.is_p(":") || self.is_id("by") || self.is_id("sep"));
                    self.restore(save);
                    self.choices.set(self.i, if aggregate { Choices::AGGREGATE_KNOWN | Choices::AGGREGATE } else { Choices::AGGREGATE_KNOWN });
                    aggregate
                };
                if aggregate {
                    return self.aggregate(s.to_owned());
                }
                (Term::Var(s.to_owned()), Kind::Variable)
            }
            Tok::Id(s) if self.is_p_at(1, "(") => {
                self.open(Kind::Call);
                self.bump_as(Kind::Identifier);
                self.field(Field::Function);
                let args = self.arguments()?;
                self.close();
                return Ok(Term::Call { name: s.to_owned(), functor: false, args });
            }
            Tok::Id(s) if self.is_p_at(1, ":") && !self.no_named => {
                self.open(Kind::NamedArgument);
                self.bump_as(Kind::Identifier);
                self.field(Field::Name);
                self.implied();
                let value = self.term()?;
                self.field(Field::Value);
                self.close();
                return Ok(Term::Named(s.to_owned(), Box::new(value)));
            }
            Tok::Id(s) => (Term::Var(s.to_owned()), Kind::Variable),
            _ => return self.fail("a term"),
        };
        self.bump_as(kind);
        Ok(t)
    }

    /// An aggregate's value or key: a term, in which `x :` is a variable followed by the aggregate's `:`, not an
    /// `ast` capture.
    fn agg_part(&mut self) -> Result<Term, Error> {
        let named = std::mem::replace(&mut self.no_named, true);
        let t = self.term();
        self.no_named = named;
        t
    }

    /// `min (a, b)`: a call, or an aggregate `min (a + b) : { … }` when a `:` follows the parentheses.
    fn call_or_aggregate(&mut self, op: String) -> Result<Term, Error> {
        let aggregate = Choices::of(Choices::CALL_IS_AGGREGATE, self.no_named);
        if self.choices.get(self.i, aggregate) {
            return self.aggregate(op);
        }
        let save = self.save();
        self.open(Kind::Call);
        self.bump_as(Kind::Identifier);
        self.field(Field::Function);
        let args = self.arguments()?;
        self.close();
        if self.is_p(":") {
            self.restore(save);
            self.choices.set(self.i, aggregate);
            return self.aggregate(op);
        }
        Ok(Term::Call { name: op, functor: false, args })
    }
}

impl Term {
    /// The variables in the term, patterns' and templates' `$X` included.
    pub fn vars(&self, out: &mut Vec<String>) {
        match self {
            Term::Var(v) => out.push(v.clone()),
            Term::Tick(t) => out.extend(tick_vars(t)),
            Term::Call { args, .. } => args.iter().for_each(|a| a.vars(out)),
            Term::Bin { l, r, .. } => {
                l.vars(out);
                r.vars(out);
            }
            Term::Named(_, t) => t.vars(out),
            Term::Agg { over, by, body, .. } => {
                over.iter().for_each(|o| o.vars(out));
                by.iter().for_each(|b| b.vars(out));
                body.iter().for_each(|l| l.vars(out));
            }
            Term::Wild | Term::Num(_) | Term::Float(_) | Term::Str(_) | Term::Json(_) => {}
        }
    }
}

impl Lit {
    /// The variables of this literal's own scope: not those only inside an aggregate's body, which are that
    /// body's own unless they appear outside it too (Soufflé's scoping).
    pub fn scope_vars(&self, out: &mut Vec<String>) {
        fn term(t: &Term, out: &mut Vec<String>) {
            match t {
                Term::Agg { .. } => {}
                Term::Call { args, .. } => args.iter().for_each(|a| term(a, out)),
                Term::Bin { l, r, .. } => {
                    term(l, out);
                    term(r, out);
                }
                Term::Named(_, t) => term(t, out),
                t => t.vars(out),
            }
        }
        match self {
            Lit::Atom { args, .. } => args.iter().for_each(|a| term(a, out)),
            Lit::Cmp { l, r, .. } => {
                term(l, out);
                term(r, out);
            }
            Lit::Group { alts, .. } => alts.iter().flatten().for_each(|l| l.scope_vars(out)),
            l @ Lit::Pattern { .. } => l.vars(out),
        }
    }

    pub fn vars(&self, out: &mut Vec<String>) {
        match self {
            Lit::Atom { args, .. } => args.iter().for_each(|a| a.vars(out)),
            Lit::Cmp { l, r, .. } => {
                l.vars(out);
                r.vars(out);
            }
            Lit::Pattern { subject, pattern, .. } => {
                subject.vars(out);
                out.extend(tick_vars(pattern));
            }
            Lit::Group { alts, .. } => alts.iter().flatten().for_each(|l| l.vars(out)),
        }
    }
}

/// The `$X`, `$$$X` names in a pattern or template.
pub fn tick_vars(t: &str) -> Vec<String> {
    let b = t.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            let mut j = i;
            while j < b.len() && b[j] == b'$' {
                j += 1;
            }
            let k = j + b[j..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            if k > j && (b[j].is_ascii_alphabetic() || b[j] == b'_') {
                out.push(t[j..k].to_owned());
            }
            i = k.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod punct_tests {
    /// Punctuation by its first bytes is the first entry of `PUNCT` the text starts with, for every pair of bytes.
    #[test]
    fn punctuation_by_byte_is_the_first_entry_it_starts_with() {
        for c in 1..=255u8 {
            for d in 0..=255u8 {
                let text = [c, d];
                let text = if d == 0 { &text[..1] } else { &text[..] };
                let scan = super::PUNCT.iter().copied().find(|p| text.starts_with(p.as_bytes()));
                assert_eq!(super::punct(c, d), scan, "{text:?}");
            }
        }
    }
}

#[cfg(test)]
mod unescape_tests {
    /// A high surrogate joins only a low one after it: before another escape (a character, or a second high
    /// surrogate) it is a code point of its own, which a string cannot hold. Found by the edited corpus
    /// (`lean_tape_is_the_engines_on_edited_files`): `"\uD800A"` took 0xDC00 from 0x41.
    #[test]
    fn a_surrogate_pairs_only_with_a_low_one() {
        assert_eq!(super::unescape("\\uD83D\\uDE00"), Ok("\u{1F600}".to_owned()));
        assert!(super::unescape("\\uD800\\u0041").is_err());
        assert!(super::unescape("\\uD800\\uD800").is_err());
        assert!(super::unescape("\\uD800\\uE000").is_err());
    }

    /// A `\u` surrogate pair is one character; a high surrogate before any other `\u` escape is no pair, and a
    /// lone surrogate is refused, not read past (`low - 0xDC00` took a high surrogate's second half as low).
    #[test]
    fn a_surrogate_pair_joins_only_a_low_half() {
        assert_eq!(super::unescape(r"😀").as_deref(), Ok("\u{1F600}"));
        assert!(super::unescape(r"\uD83DA").is_err());
        assert!(super::unescape(r"\uD83D\uD83D").is_err());
        assert!(super::unescape(r"\uD83D").is_err());
    }

    #[test]
    fn a_surrogate_pair_is_joined_and_a_high_surrogate_before_another_escape_is_an_error() {
        assert_eq!(super::unescape(r"\uD83D\uDE00").as_deref(), Ok("\u{1F600}"));
        assert_eq!(super::unescape(r"\u00e9").as_deref(), Ok("\u{e9}"));
        for text in [r"\uD83DA", r"\uD83D\uD83D", r"\uD83D"] {
            assert!(super::unescape(text).is_err(), "{text}");
        }
    }
}
