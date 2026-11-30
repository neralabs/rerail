//! Tier 1 as Rust, written by the Bitlex compiler from the grammar's lexer statements, in the lean
//! lexer's shape (`rerail_kotlin_lean::lex`), never lowered from the block program.
//!
//! - **Stage 1** (`stage1`), as the lean lexer's `Blocks::of`: one pass over the blocks, 64 bytes
//!   a step, on `rerail_simd8`'s backends. Each `class` is a compare where it is one byte, else
//!   its bits in nibble tables the compiler makes from its bytes (simdjson's `classify`); each
//!   `mask` not made of the regions is its expression's word at the block, from its operands':
//!   `prev` reads the block before, `next` the block after (so it runs a block behind), `fill`
//!   and `escaped` carry. The file's words are kept only of the masks a later stage reads, and
//!   an escape is tested at its block.
//! - **The masks made of the regions**, after them, a word at a time over the file's words.
//! - **The regions** (`regions H { … }`) are walked left to right, as the lean lexer reads a
//!   string or a comment: the first opener not hidden opens its region, which runs to its closer.
//! - **The token loop.** From the first byte the skip mask does not hold, the token whose start
//!   holds there, in the order the tokens are declared, is read to its last byte by its rule
//!   (`run`, `pair`, `read`), as the lean lexer's `token_at`; its code is its kind, its word and
//!   its marks, a gap mark's bit where its mask holds since the grammar token before.
//!
//! Tier 2 (`bitlex_rust`) reads the masks it splits a region by from tier 1's `Masks`, by name
//! (`readers`).

use ::bitlex::syntax::{Arg, Expr, Gram, PartLen, Region, Stmt, TokenRule, TokenTest};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

// Mounted by `rerail-bitlex` from the compiler's folder (`#[path]`): its submodules are found beside it.
#[path = "bitlex_lex_rust/bytes.rs"]
mod bytes;
#[path = "bitlex_lex_rust/interleave.rs"]
mod interleave;
#[path = "bitlex_lex_rust/reader.rs"]
mod reader;
#[path = "bitlex_lex_rust/middle.rs"]
pub mod middle;
#[path = "bitlex_lex_rust/chunked.rs"]
mod chunked;
#[path = "bitlex_lex_rust/strata.rs"]
mod strata;
#[path = "bitlex_lex_rust/layout.rs"]
mod layout;
#[path = "bitlex_lex_rust/sigil_arms.rs"]
mod sigil_arms;
// Tier 1's passes as UKL (decision 0726).
#[path = "bitlex_lex_rust/ukl.rs"]
pub mod ukl;

/// What the generator reads: the lexer's statements and the compiler's tables.
pub struct Input<'a> {
    pub stmts: &'a [Stmt],
    /// Each byte's record kind as a token's first byte (`Records::kinds`).
    pub kinds: &'a [u8],
    /// Each token row's own record kind, where its start gives it, not its first byte (a moved
    /// row, decision 0509): the `Stmt::Token`s in order.
    pub row_kinds: &'a [Option<u8>],
    /// The words a code names: word `i + 1` is `words[i]`.
    pub words: &'a [Vec<u8>],
    /// Each mark's bit in a code, the `Stmt::Mark`s and `Stmt::TokenMark`s in order; none for a
    /// mark tier 1 makes no bit of.
    pub mark_bits: &'a [Option<u8>],
    /// The extras' bits (`Records::extra`): the first every extra's, each later kind's its own.
    pub extra_bits: &'a [(u8, String)],
    /// The marks an extra keeps of its own gap (`Records::own`), by bit.
    pub own: u32,
    /// The code's token marks: each its bit, its mask and the word it needs (0: any).
    pub token_bits: &'a [(u8, CodeMask, u16)],
    /// The grammar's assumptions (decision 0607): its scope (`None` at every token's start, else
    /// in the tokens of a kind), a mask's name, what it reads as there, and whether the prover
    /// proved what tier 1 makes of it.
    pub assumed: &'a [(Option<String>, String, Expr, bool)],
    /// The masks assumed only at a region token's last byte (`assume … at ends`), each with
    /// whether the prover proved it.
    pub assumed_ends: &'a [(String, bool)],
    /// The mark bits tier 2 as one loop reads of a record's code, where it is written: where the loop reads the bytes,
    /// tier 1 writes no other token mark (decision 0623).
    pub tier2_reads: Option<u32>,
    /// The language's line terminators (decision 0612): tier 1 counts and writes their ends, the tape's line index.
    pub terminators: Option<rerail_tape_format::newlines::Terminators>,
}

/// The test that a candidate line end (one of `t`'s `last_bytes`, at `o`, the bytes padded past `n`) ends one of its
/// terminators (`Terminators::ends_at`), as Rust the UKL printer takes: a `\r` not before a `\n`, U+2028's and U+2029's
/// last bytes after `E2 80`, U+0085's after `C2`; a `\n` or a form feed alone. Empty where every candidate ends one.
fn ends_test(t: rerail_tape_format::newlines::Terminators) -> String {
    let mut any = Vec::new();
    for &b in t.last_bytes() {
        any.push(match b {
            b'\n' | 0x0c => format!("src[o] == {b:#04x}"),
            b'\r' => "src[o] == 0x0d && src[o + 1] != 0x0a".into(),
            0xa8 | 0xa9 => format!("src[o] == {b:#04x} && o >= 2 && src[o - 1] == 0x80 && src[o - 2] == 0xe2"),
            0x85 => "src[o] == 0x85 && o >= 1 && src[o - 1] == 0xc2".into(),
            _ => unreachable!("a terminator's last byte"),
        });
    }
    if t.last_bytes() == b"\n" {
        String::new()
    } else {
        format!(" && ({})", any.iter().map(|x| format!("({x})")).collect::<Vec<_>>().join(" || "))
    }
}

/// What the token loop knows of a mask at a byte: never, always, or a test there, as code.
#[derive(Clone)]
enum Known {
    No,
    Yes,
    Test(String),
}

impl Known {
    fn not(self) -> Known {
        match self {
            Known::No => Known::Yes,
            Known::Yes => Known::No,
            Known::Test(t) => Known::Test(negated(&t)),
        }
    }

    fn and(self, b: Known) -> Known {
        match (self, b) {
            (Known::No, _) | (_, Known::No) => Known::No,
            (Known::Yes, x) | (x, Known::Yes) => x,
            (Known::Test(a), Known::Test(b)) => Known::Test(joined(&a, &b, "&&")),
        }
    }

    fn or(self, b: Known) -> Known {
        match (self, b) {
            (Known::Yes, _) | (_, Known::Yes) => Known::Yes,
            (Known::No, x) | (x, Known::No) => x,
            (Known::Test(a), Known::Test(b)) => Known::Test(joined(&a, &b, "||")),
        }
    }

    fn xor(self, b: Known) -> Known {
        match (self, b) {
            (Known::No, x) | (x, Known::No) => x,
            (Known::Yes, x) | (x, Known::Yes) => x.not(),
            (Known::Test(a), Known::Test(b)) => Known::Test(format!("({a} != {b})")),
        }
    }

    fn code(&self) -> String {
        match self {
            Known::No => "false".to_owned(),
            Known::Yes => "true".to_owned(),
            Known::Test(t) => t.clone(),
        }
    }
}

/// `!t`, folded where `t` is a class test (`class_at`) or a negation, and wrapped where `t` is not
/// one term.
fn negated(t: &str) -> String {
    let is_lit = |r: &str| (0..=255u8).any(|b| bytes::lit(b) == r);
    for (eq, ne) in [(" == ", " != "), (" != ", " == ")] {
        if let Some(i) = t.find(eq)
            && t.starts_with("src[")
            && t[..i].ends_with(']')
            && is_lit(&t[i + eq.len()..])
        {
            return format!("{}{ne}{}", &t[..i], &t[i + eq.len()..]);
        }
    }
    if let Some(u) = t.strip_prefix('!')
        && term(u)
    {
        return u.to_owned();
    }
    if term(t) { format!("!{t}") } else { format!("!({t})") }
}

/// Whether Rust expression `t` is one term: a name, a call or a macro's, or in parentheses.
fn term(t: &str) -> bool {
    let head = t.find(['(', '[']).unwrap_or(t.len());
    if !t[..head].chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '!' || c == ':') || t[..head].contains("!!") {
        return false;
    }
    head == t.len() || (t.ends_with([')', ']']) && balanced_outer(&t[head..]))
}

/// Whether `u`'s first `(` closes at its end.
fn balanced_outer(u: &str) -> bool {
    let b = u.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\'' => {
                if let Some(j) = b[i + 1..].iter().take(6).position(|&c| c == b'\'') {
                    i += j + 2;
                    continue;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 && i + 1 < b.len() {
                    return false;
                }
            }
            _ => {}
        }
        i += 1;
    }
    true
}

/// Whether `src[at]` is one of `x`'s bytes, where it is one of `within`: of the fewer of the bytes it
/// is and is not.
fn class_at(at: &str, x: &[bool; 256], within: &[bool; 256]) -> Known {
    let inn: Vec<u8> = (0..=255u8).filter(|&b| within[usize::from(b)] && x[usize::from(b)]).collect();
    let out: Vec<u8> = (0..=255u8).filter(|&b| within[usize::from(b)] && !x[usize::from(b)]).collect();
    if inn.is_empty() {
        return Known::No;
    }
    if out.is_empty() {
        return Known::Yes;
    }
    let (set, neg) = if inn.len() <= out.len() { (inn, "") } else { (out, "!") };
    // Runs of bytes in a row, as ranges.
    let mut pats: Vec<String> = Vec::new();
    let mut i = 0;
    while i < set.len() {
        let mut j = i;
        while j + 1 < set.len() && set[j + 1] == set[j] + 1 {
            j += 1;
        }
        pats.push(match j - i {
            0 => bytes::lit(set[i]),
            1 => format!("{} | {}", bytes::lit(set[i]), bytes::lit(set[j])),
            _ => format!("{}..={}", bytes::lit(set[i]), bytes::lit(set[j])),
        });
        i = j + 1;
    }
    Known::Test(if set.len() == 1 {
        if neg.is_empty() { format!("src[{at}] == {}", pats[0]) } else { format!("src[{at}] != {}", pats[0]) }
    } else {
        format!("{neg}matches!(src[{at}], {})", pats.join(" | "))
    })
}

/// `a op b` (`op` `&&` or `||`), each operand once: the operands of `a` and `b` that are of `op`
/// themselves are read as theirs.
fn joined(a: &str, b: &str, op: &str) -> String {
    let mut terms: Vec<&str> = Vec::new();
    for t in operands(a, op).into_iter().chain(operands(b, op)) {
        if !terms.contains(&t) {
            terms.push(t);
        }
    }
    if terms.len() == 1 {
        return terms[0].to_owned();
    }
    format!("({})", terms.join(&format!(" {op} ")))
}

/// The operands of Rust expression `t` where it is `(x op y op …)` at its outer level, else `t`.
fn operands<'a>(t: &'a str, op: &str) -> Vec<&'a str> {
    let b = t.as_bytes();
    if b.first() != Some(&b'(') || b.last() != Some(&b')') {
        return vec![t];
    }
    let (mut depth, mut i, mut cuts, mut from) = (0i32, 0usize, Vec::new(), 1usize);
    while i < b.len() {
        match b[i] {
            // A byte or char literal (`b'('`, `'\x0a'`): skipped.
            b'\'' => {
                if let Some(j) = b[i + 1..].iter().take(6).position(|&c| c == b'\'') {
                    i += j + 2;
                    continue;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 && i + 1 < b.len() {
                    return vec![t];
                }
            }
            _ if depth == 1 && t[i..].starts_with(&format!(" {op} ")) => {
                cuts.push(&t[from..i]);
                from = i + op.len() + 2;
                i = from;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    if cuts.is_empty() {
        return vec![t];
    }
    cuts.push(&t[from..b.len() - 1]);
    cuts
}

/// A fill made of the regions that the token loop keeps, as the lean lexer keeps "a `;` since
/// the last token" (`fill(S, E)`, `S` a mask `X` or `prev(X)`, each the same over each part of a
/// token): its value and `X`'s at each token's last byte (`fill_I`, `xl_I`), from which the loop
/// knows it over the gap after (`fgap_I`) and at the byte before the next token (`fs_I`, `xs_I`).
struct LoopFill {
    /// The mask's name, where it is one; its expression's key.
    name: Option<String>,
    key: String,
    shown: String,
    prev: bool,
    x: Expr,
    /// `X` over the skipped bytes, as stage 1's (none: it holds at none of them).
    xg: Option<String>,
    /// `E` over the skipped bytes, as stage 1's, where it holds at some (none: at none of them).
    eg: Option<String>,
    /// `E` at every skipped byte: a gap stops the fill (`s > at`).
    eg_all: bool,
    /// For `fill(F & Y, ~F)`, `F`'s fill: each of `F`'s runs from its first `Y` on.
    within: Option<usize>,
    /// Kept for its `X` alone (`fill(prev(M), empty)`, `find_loop_fills`): read at a token's start,
    /// and no fill over a token's bytes.
    only_x: bool,
    /// `X` at every skipped byte.
    xg_all: bool,
    /// Each row's code for `fill_I` and `xl_I` after its token.
    rows: Vec<(usize, String, String)>,
    /// What each row knows of the fill, for a fill within it.
    info: Vec<RowFill>,
    /// Its start and its stop at a byte of code, as stage 1's; for a fill within one, `Y`.
    start0: Expr,
    stop0: Expr,
}

/// A kept fill over a row's token: at its first byte and its last; whether a start may hold over
/// its bytes after the first (`tail_starts`), and whether a stop does (`tail_stop`); for a region's
/// token, whether the fill is none after its first byte (`dies`).
struct RowFill {
    row: usize,
    at_s: Known,
    at_l: Known,
    tail_starts: bool,
    tail_stop: Known,
    region: bool,
    dies: bool,
}

/// How a region token ends, for what is before a byte outside the regions (`in_region_of`'s
/// shifts and fills): its kind; where its closer is after it, the closer's first bytes (the
/// byte after the token); the bytes its last bytes may be (`last[m]`: `m` bytes before the last).
struct End {
    k: usize,
    /// The closer's first byte, this many before the token's last (`-1`: after it).
    ext: i64,
    after: Option<Bytes>,
    last: [Bytes; 4],
}

/// A region token's last byte `l`, as one of its closers leaves it: the closer's first byte `c`
/// is `ext` bytes before `l` (`-1`: the closer is after the token, `outside`), the walk hides `h`
/// bytes from `c` (none for `outside`), and `closer` holds at `c`; the `body` bytes before `c`
/// are after the token's first.
struct Geo {
    k: usize,
    ext: i64,
    h: i64,
    closer: Expr,
    /// The bytes before `c` known to be after the token's first: its opener's bytes after its
    /// first that are no closer's.
    body: i64,
}

/// A fill the token loop keeps (`fill(prev(T), E)`, `T` assumed at ends): it opens at a region
/// token whose last byte `T` holds at, from the byte after it to the next byte of `E` (`c`), and
/// the escapes it decides, tested where it opens (code over `l` and `c`), at the starts in it (at
/// its first byte, at the others), at `c` where a token starts there, and where a token covers it.
struct Span {
    f: String,
    t: Expr,
    e: Expr,
    /// The rows it opens at (by row), each where, as code over `close` and `l`.
    opens_at: Vec<(usize, String)>,
    /// Where its stop is a region's opener (`o_K`, a template's `}`): the rows that read `K`,
    /// whose token ends it, and its checks over it there (decision 0600). Else none, its end
    /// found where it opens.
    ends_at: Vec<usize>,
    open: Vec<(String, String)>,
    starts: Vec<(String, Option<String>, Option<String>)>,
    at_end: Vec<(String, String)>,
    passed: Vec<(String, String)>,
}

/// A token mark's mask in the code (decision 0407), of the rows' starts (`Stmt::Token`s in
/// order): its bit at a record is the mask's at its first byte, with the word it needs.
#[derive(Clone, Debug)]
pub enum CodeMask {
    /// The first rows' starts, and the second's where there are any: a first element of kinds,
    /// at the grammar's tokens.
    Rows(Vec<usize>, Vec<usize>),
    /// No mask: the word alone.
    WordAlone,
    /// Never: tier 2 tests its tokens alone.
    Zero,
}

/// A region tier 2 reads in parts (`read K | … parts { … }`), and the masks tier 1 gives it, each
/// a field of tier 1's `Masks`.
pub struct Reader {
    /// Whether its regions are a sigil's reader's strings (`sigil`): tier 2 reads their pieces from the bytes, as the
    /// lean parser's `string_literal` reads one, and tier 1 writes no field of them.
    pub stops: bool,
    /// Its token's kind.
    pub kind: String,
    /// The field its tokens' starts are in: where tier 2 splits a record.
    pub open: String,
    /// The field of its closers' first bytes.
    pub close: String,
    pub regions: Vec<Region>,
    /// Each region's openers' field (`o_K`), where it has several: the region of a record.
    pub region_open: Vec<String>,
    /// Each region's second closer's field (`or C2`).
    pub region_or: Vec<Option<String>>,
    /// Each part: its kind, its start's field, and its bytes or its last's field.
    pub parts: Vec<(String, String, PartLen, Option<String>)>,
    /// Each part read by its check (`Parts::checked`, `P = E check else K`), by the part: its grammar and `K`. The
    /// part's start is `E`; at it the check's match is `P` through its end, else `K` one byte, as the lean lexer reads
    /// an escape at a backslash.
    pub checks: Vec<Option<(Gram, String)>>,
    /// With a `prefix` (`Parts::prefix`): the field of its regions' openers, where its first piece ends.
    pub open_last: Option<String>,
    pub content: String,
    /// Each closer of a kind of its own (`closes { K = E bytes N }`): its kind, its field, its bytes.
    pub closes: Vec<(String, String, u8)>,
    /// The fields and the expressions tier 1 makes them of.
    pub masks: Vec<(String, Expr)>,
}

/// A mask's field in `Masks`: a grammar name's own, else the reader's `rd{r}_{role}`. One mask is
/// one field, whichever readers read it: `all` holds each field made so far by its expression,
/// and the reader that makes a field first lists it in `masks`.
/// `e`'s factors of `&`, its names kept whole.
fn conjuncts(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::And(a, b) => {
            let mut v = conjuncts(a);
            v.extend(conjuncts(b));
            v
        }
        e => vec![e.clone()],
    }
}

/// The names among `e`'s terms of `|` (a row's run: `prev(hex_at) | hx`'s `hx`).
fn or_names(e: &Expr) -> Vec<String> {
    match e {
        Expr::Or(a, b) => {
            let mut v = or_names(a);
            v.extend(or_names(b));
            v
        }
        Expr::Name(n) => vec![n.clone()],
        _ => Vec::new(),
    }
}

/// Escape `e`'s anchor: a factor `X` (offset 0) or `prev(X)` (offset 1) of it, `X` made of last bytes of runs
/// (`Y & ~next(Y)`: their `Y`s), each narrowed or joined (`&`, `|`). Such an escape holds only at a run's last byte, or
/// the byte after: the last byte of a token whose rule runs `Y`, as the lean lexer's number reader refuses at its end.
fn anchor(e: &Expr, defs: &HashMap<String, Expr>) -> Option<(Vec<String>, u8)> {
    fn lasts(x: &Expr, defs: &HashMap<String, Expr>, depth: usize) -> Option<Vec<String>> {
        if depth > 16 {
            return None;
        }
        match x {
            Expr::Name(n) => lasts(defs.get(n)?, defs, depth + 1),
            Expr::And(a, b) => {
                // `Y & ~next(Y)`.
                if let (Expr::Name(y), Expr::Not(nx)) = (&**a, &**b)
                    && matches!(&**nx, Expr::Call(f, args) if f == "next" && matches!(args.as_slice(), [Arg::E(Expr::Name(z))] if z == y))
                {
                    return Some(vec![y.clone()]);
                }
                lasts(a, defs, depth + 1).or_else(|| lasts(b, defs, depth + 1))
            }
            Expr::Or(a, b) => {
                let mut v = lasts(a, defs, depth + 1)?;
                v.extend(lasts(b, defs, depth + 1)?);
                Some(v)
            }
            _ => None,
        }
    }
    fn factors<'a>(e: &'a Expr, defs: &'a HashMap<String, Expr>, out: &mut Vec<&'a Expr>, depth: usize) {
        match e {
            Expr::And(a, b) => {
                factors(a, defs, out, depth);
                factors(b, defs, out, depth);
            }
            // A name that is a run's last byte stays whole (`n_last`), else its factors.
            Expr::Name(n) if depth < 4 && lasts(e, defs, 0).is_none() && defs.get(n).is_some_and(|d| matches!(d, Expr::And(..))) => factors(&defs[n], defs, out, depth + 1),
            _ => out.push(e),
        }
    }
    let mut fs = Vec::new();
    factors(e, defs, &mut fs, 0);
    for f in &fs {
        if let Expr::Call(p, args) = f
            && p == "prev"
            && let [Arg::E(x)] | [Arg::E(x), Arg::N(1)] = args.as_slice()
            && let Some(ys) = lasts(x, defs, 0)
        {
            return Some((ys, 1));
        }
    }
    fs.iter().find_map(|f| lasts(f, defs, 0).map(|ys| (ys, 0)))
}

fn field_of(e: &Expr, r: usize, role: &str, masks: &mut Vec<(String, Expr)>, all: &mut Vec<(String, String)>) -> String {
    let key = format!("{e:?}");
    if let Some((f, _)) = all.iter().find(|(_, k)| *k == key) {
        return f.clone();
    }
    let name = match e {
        Expr::Name(n) => ident(n),
        _ => format!("rd{r}_{role}"),
    };
    all.push((name.clone(), key));
    masks.push((name.clone(), e.clone()));
    name
}

/// The error statements tier 2 tests at a region's escapes (`bitlex_piece_checks`): of a grammar whose one region read
/// in parts has one part of a fixed length, as tier 2's loop reads it.
pub fn piece_covers(stmts: &[Stmt]) -> Vec<usize> {
    match readers(stmts).as_slice() {
        [rd] => match rd.parts.as_slice() {
            [(_, start, PartLen::Bytes(_), _)] => crate::bitlex_piece_checks::piece_checks(stmts, start, None).map(|c| c.covers).unwrap_or_default(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// Each ring read in `code` (`r_NAME[q % RING]`, `[(q + RING - 1) % RING]`, `[(q + 1) % RING]`): its node and its
/// block's offset from the reader's.
fn ring_reads(code: &str, by_name: &HashMap<&str, usize>) -> Vec<(usize, i32)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(k) = code[at..].find("r_") {
        let start = at + k;
        at = start + 2;
        if start > 0 && code[..start].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let Some(open) = code[start..].find('[') else { break };
        let Some(&id) = by_name.get(&code[start + 2..start + open]) else { continue };
        let rest = &code[start + open + 1..];
        let off = if rest.starts_with("q % RING]") {
            0
        } else if rest.starts_with("(q + RING - 1) % RING]") {
            -1
        } else if rest.starts_with("(q + 1) % RING]") {
            1
        } else {
            continue;
        };
        out.push((id, off));
    }
    out
}

/// The blocks between a word's write (its stage `lx`) and its read (by stage `lr`, at `off` from the reader's block):
/// `None` where the writer's stage may have stopped by then.
fn age(lr: u32, lx: u32, off: i32) -> Option<u32> {
    if lr >= lx + 2 {
        return None;
    }
    u32::try_from(i64::from(lr) - i64::from(lx) - i64::from(off)).ok()
}

/// `code` (of a node of stage `lr`) with each ring read its local where it has one.
fn local_reads(code: &str, by_name: &HashMap<&str, usize>, nodes: &[Node], lr: u32) -> String {
    let mut out = String::new();
    let mut rest = code;
    loop {
        let reads = ring_reads(rest, by_name);
        let Some(&(id, off)) = reads.first() else { break };
        let name = &nodes[id].name;
        let index = match off {
            0 => "q % RING]",
            -1 => "(q + RING - 1) % RING]",
            _ => "(q + 1) % RING]",
        };
        let pat = format!("r_{name}[{index}");
        let k = rest.find(&pat).expect("the read found");
        out.push_str(&rest[..k]);
        match age(lr, nodes[id].lag, off) {
            Some(0) => {
                let _ = write!(out, "v_{name}");
            }
            Some(1) => {
                let _ = write!(out, "p_{name}");
            }
            _ => out.push_str(&pat),
        }
        rest = &rest[k + pat.len()..];
    }
    out.push_str(rest);
    out
}

/// `e`'s bits in a file of `n` bytes whose first `pre` are its `prefix`, where it reads the file's length alone (no
/// class): `~empty` is the file's bytes, `next` past the end nothing, each operation's bits in the file.
fn length_bits(e: &Expr, defs: &HashMap<String, Expr>, n: usize, pre: usize, depth: u32) -> Option<Vec<bool>> {
    if depth > 32 {
        return None;
    }
    let lv = |i: usize| i >= pre;
    let r = |x: &Expr| length_bits(x, defs, n, pre, depth + 1);
    Some(match e {
        Expr::Empty => vec![false; n],
        Expr::Name(m) => r(defs.get(m)?)?,
        Expr::Not(a) => r(a)?.iter().enumerate().map(|(i, b)| !b && lv(i)).collect(),
        Expr::And(a, b) => r(a)?.iter().zip(r(b)?).map(|(x, y)| *x && y).collect(),
        Expr::Or(a, b) => r(a)?.iter().zip(r(b)?).map(|(x, y)| *x || y).collect(),
        Expr::Xor(a, b) => r(a)?.iter().zip(r(b)?).map(|(x, y)| *x ^ y).collect(),
        Expr::Call(f, args) if f == "next" || f == "prev" => {
            let Some(Arg::E(a)) = args.first() else { return None };
            let k = match args.get(1) {
                None => 1,
                Some(Arg::N(k)) => usize::try_from(*k).ok()?,
                _ => return None,
            };
            let a = r(a)?;
            (0..n).map(|i| if f == "next" { i + k < n && a[i + k] } else { i >= k && a[i - k] && lv(i) }).collect()
        }
        _ => return None,
    })
}

/// The records tier 1 writes, as a mask of the grammar: the tokens' starts (but a region's inside tokens), their
/// common conjuncts once (`factored`), named where an error refuses the bytes they differ at (`refused_equal`).
fn records_of(stmts: &[Stmt]) -> Option<Expr> {
    let u = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Token { rule: Some(TokenRule::Inside(..)), .. } => None,
            Stmt::Token { start, .. } => Some(start.clone()),
            _ => None,
        })
        .reduce(|a, b| Expr::Or(Box::new(a), Box::new(b)))?;
    let f = factored(&u, stmts);
    Some(refused_equal(&f, stmts).unwrap_or(f))
}

/// A class's or a byte mask's bytes, where its byte decides it.
fn bytes_of_expr(e: &Expr, stmts: &[Stmt]) -> Option<[bool; 256]> {
    let mut set = [false; 256];
    for b in 0..=255u8 {
        set[usize::from(b)] = at_byte(e, b, stmts)?;
    }
    Some(set)
}

/// The bytes a token that runs over `run` (`run R`) may end before, as simdjson's `is_not_structural_or_whitespace`
/// is false at them: a byte no token starts at (skipped), or one a record may start at right after a byte of `run`
/// (each `prev(X)`, `X` holding all of `run`, true there; one holding none of it false). At any other byte after a run
/// no record starts and none is skipped: tier 1's records equal the tokens' starts but where an error refuses the
/// file (`refused_equal`), so the file is refused, and tier 2 refuses it there.
pub fn ends_after_run(stmts: &[Stmt], run: &Expr) -> Option<[bool; 256]> {
    let r = bytes_of_expr(run, stmts)?;
    let records = records_of(stmts)?;
    let mut ats = Vec::new();
    atoms(&records, stmts, &mut ats);
    if ats.len() > 16 {
        return None;
    }
    let forced: Vec<Option<bool>> = ats
        .iter()
        .map(|(_, e)| match e {
            Expr::Call(f, a) if f == "prev" => match a.as_slice() {
                [Arg::E(x)] | [Arg::E(x), Arg::N(1)] => {
                    let xs = bytes_of_expr(x, stmts)?;
                    if (0..256).all(|b| !r[b] || xs[b]) {
                        Some(true)
                    } else if (0..256).all(|b| !r[b] || !xs[b]) {
                        Some(false)
                    } else {
                        None
                    }
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    // The tokens outside a region (a region's inside ones start only inside it).
    let starts: Vec<&Expr> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Token { rule: Some(TokenRule::Inside(..)), .. } => None,
            Stmt::Token { start, .. } => Some(start),
            _ => None,
        })
        .collect();
    let mut ok = [false; 256];
    for b in 0..=255u8 {
        let skipped = starts.iter().all(|s| false_at(s, b, stmts));
        let starts_here = (0..1u32 << ats.len()).filter(|v| forced.iter().enumerate().all(|(i, f)| f.is_none_or(|f| (v >> i & 1 == 1) == f))).any(|v| at_atoms(&records, b, stmts, &ats, v) == Some(true));
        ok[usize::from(b)] = skipped || starts_here;
    }
    Some(ok)
}

/// The errors tier 2 tests at a run token's end, where its end test is `ends_after_run`'s: each holds only at a byte
/// right after one of the run's bytes (a conjunct `prev(X)`, `X` within the run's bytes), outside every region (a
/// conjunct `~T`, `T` a region's fill but its opener, `F ^ O`), and only at a byte the run may not end before and
/// does not run over. Such a byte is a run token's next (the run's bytes outside a region are tokens tier 2 reads, or
/// refuses), and tier 2 refuses it there, as simdjson refuses a scalar's dirty end (`[1"a"]`).
pub fn run_end_covers(stmts: &[Stmt]) -> Vec<usize> {
    let runs: Vec<&Expr> = stmts.iter().filter_map(|s| if let Stmt::Token { rule: Some(TokenRule::Run(r)), .. } = s { Some(r) } else { None }).collect();
    let [run] = runs.as_slice() else { return Vec::new() };
    let (Some(ok), Some(r)) = (ends_after_run(stmts, run), bytes_of_expr(run, stmts)) else { return Vec::new() };
    let def = |n: &str| stmts.iter().rev().find_map(|s| if let Stmt::Mask(m, e) = s && m == n { Some(e.clone()) } else { None });
    // Each region's fill (and the masks that are it alone) and its opener.
    let regions: Vec<(Vec<String>, Expr)> = readers(stmts)
        .iter()
        .flat_map(|rd| rd.regions.iter())
        .map(|g| {
            let mut fills = vec![format!("f_{}", g.kind)];
            for s in stmts {
                if let Stmt::Mask(m, Expr::Name(n)) = s
                    && fills.contains(n)
                {
                    fills.push(m.clone());
                }
            }
            (fills, g.opener.clone())
        })
        .collect();
    let tail = |t: &str| {
        let Some(Expr::Xor(a, b)) = def(t) else { return false };
        regions.iter().any(|(fills, o)| {
            let fill = |x: &Expr| matches!(x, Expr::Name(n) if fills.contains(n));
            let opener = |x: &Expr| format!("{x:?}") == format!("{o:?}");
            (fill(&a) && opener(&b)) || (fill(&b) && opener(&a))
        })
    };
    let mut out = Vec::new();
    for (i, s) in stmts.iter().enumerate() {
        let Stmt::Error(_, e) = s else { continue };
        let mut cs = Vec::new();
        fn conj(e: &Expr, out: &mut Vec<Expr>) {
            if let Expr::And(a, b) = e {
                conj(a, out);
                conj(b, out);
            } else {
                out.push(e.clone());
            }
        }
        conj(e, &mut cs);
        let resolve = |c: &Expr| match c {
            Expr::Name(n) => def(n).unwrap_or_else(|| c.clone()),
            c => c.clone(),
        };
        let after_run = cs.iter().any(|c| match resolve(c) {
            Expr::Call(f, a) if f == "prev" => match a.as_slice() {
                [Arg::E(x)] | [Arg::E(x), Arg::N(1)] => bytes_of_expr(x, stmts).is_some_and(|xs| (0..256).all(|b| !xs[b] || r[b])),
                _ => false,
            },
            _ => false,
        });
        let outside = cs.iter().any(|c| matches!(c, Expr::Not(t) if matches!(&**t, Expr::Name(n) if tail(n))));
        if after_run && outside && (0..=255u8).all(|b| false_at(e, b, stmts) || (!ok[usize::from(b)] && !r[usize::from(b)])) {
            out.push(i);
        }
    }
    out
}

/// Whether tier 1 refuses a file whose region `kind` is open at its end: an error `F & L`, `F` its fill (`f_KIND`, or
/// a mask that is it alone) and `L` the file's last byte. Then a read of the region in tier 2 meets its closer before
/// the file's end.
pub fn refuses_open_at_end(stmts: &[Stmt], kind: &str) -> bool {
    let f = format!("f_{kind}");
    let mut defs: HashMap<String, Expr> = HashMap::new();
    let mut prefix = 0;
    let mut fills = vec![f.clone()];
    for s in stmts {
        match s {
            Stmt::Mask(m, e) => {
                if matches!(e, Expr::Name(n) if fills.contains(n)) {
                    fills.push(m.clone());
                }
                defs.insert(m.clone(), e.clone());
            }
            Stmt::Prefix(b) => prefix = b.len(),
            _ => {}
        }
    }
    stmts.iter().any(|s| match s {
        Stmt::Error(_, Expr::And(a, b)) => {
            let fill = |x: &Expr| matches!(x, Expr::Name(n) if fills.contains(n));
            (fill(a) && is_last_byte(b, &defs, prefix)) || (fill(b) && is_last_byte(a, &defs, prefix))
        }
        _ => false,
    })
}

/// Whether `e` holds at the file's last byte alone (outside its `prefix`), at every length tried: of up to three
/// blocks, the `prefix` there or not.
fn is_last_byte(e: &Expr, defs: &HashMap<String, Expr>, pre: usize) -> bool {
    (1..=200).all(|n| {
        [0, pre].iter().filter(|&&p| p <= n).all(|&p| match length_bits(e, defs, n, p, 0) {
            Some(bits) => bits.iter().enumerate().all(|(i, b)| *b == (i + 1 == n && i >= p)),
            None => false,
        })
    })
}

/// The kinds of the grammar's string readers (`read R { … }`, decision 0698): tier 1 reads their tokens in pieces, as
/// the lean lexer's `string` pushes them, and tier 2 reads the pieces as records. A sigil's reader's are not: its
/// strings are regions as any other, one record each, their pieces tier 2's (as the lean parser's `string_literal`).
pub fn string_reader_kinds(stmts: &[Stmt]) -> Vec<String> {
    stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Rounds { regions: Some(rg), .. } => Some(rg.readers.iter().filter(|rd| rd.sigil.is_none()).flat_map(|rd| rd.kinds.iter().cloned()).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// The regions tier 2 reads in parts, in the order their tokens are declared: one a kind. A string reader's are not
/// (`string_reader_kinds`): tier 1 gives their pieces.
pub fn readers(stmts: &[Stmt]) -> Vec<Reader> {
    let mut out: Vec<Reader> = Vec::new();
    let mut starts: HashMap<String, Vec<Expr>> = HashMap::new();
    let mut all = Vec::new();
    let owned = string_reader_kinds(stmts);
    let sigil: Vec<String> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Rounds { regions: Some(rg), .. } => Some(rg.readers.iter().filter(|rd| rd.sigil.is_some()).flat_map(|rd| rd.kinds.iter().cloned()).collect::<Vec<_>>()),
            _ => None,
        })
        .flatten()
        .collect();
    for s in stmts {
        let Stmt::Token { kind, start, rule: Some(TokenRule::ReadParts(rs, parts)), .. } = s else { continue };
        if rs.iter().all(|r| owned.contains(&r.kind)) {
            continue;
        }
        starts.entry(kind.clone()).or_default().push(start.clone());
        if out.iter().any(|r| r.kind == *kind) {
            continue;
        }
        let r = out.len();
        let mut masks = Vec::new();
        let name = |x: String| Expr::Name(x);
        let or = |a: Expr, b: Expr| Expr::Or(Box::new(a), Box::new(b));
        // Its closers: each region's, outside the others' fills (a `"` in a raw string closes no
        // string), each past its opener's bytes, as the lowering's reader reads them.
        let closer = match rs.as_slice() {
            [one] => one.closers_past(&format!("o_{}", one.kind)),
            _ => rs
                .iter()
                .map(|q| rs.iter().filter(|o| o.kind != q.kind).fold(q.closers_past(&format!("o_{}", q.kind)), |c, o| Expr::And(Box::new(c), Box::new(Expr::Not(Box::new(name(format!("f_{}", o.kind))))))))
                .reduce(or)
                .expect("a region"),
        };
        let close = field_of(&closer, r, "close", &mut masks, &mut all);
        let region_open = if rs.len() > 1 { rs.iter().map(|q| field_of(&name(format!("o_{}", q.kind)), r, "in", &mut masks, &mut all)).collect() } else { Vec::new() };
        let region_or = rs.iter().enumerate().map(|(q, g)| g.or.as_ref().map(|(c2, _)| field_of(c2, r, &format!("or{q}"), &mut masks, &mut all))).collect();
        // A checked part's two (`P` and `K`) are one, at `E`.
        let mut parts_out = Vec::new();
        let mut checks = Vec::new();
        for (p, e, len) in &parts.parts {
            if parts.checked.iter().any(|c| c.3 == *p) {
                continue;
            }
            let i = parts_out.len();
            if let Some((_, at, g, other)) = parts.checked.iter().find(|c| c.0 == *p) {
                parts_out.push((p.clone(), field_of(at, r, &format!("part{i}"), &mut masks, &mut all), PartLen::Bytes(1), None));
                checks.push(Some((g.clone(), other.clone())));
                continue;
            }
            let start = field_of(e, r, &format!("part{i}"), &mut masks, &mut all);
            let last = match len {
                PartLen::Last(l) => Some(field_of(l, r, &format!("part{i}_last"), &mut masks, &mut all)),
                PartLen::Bytes(_) => None,
            };
            parts_out.push((p.clone(), start, len.clone(), last));
            checks.push(None);
        }
        let closes = parts.closes.iter().enumerate().map(|(j, (k, e, n))| (k.clone(), field_of(e, r, &format!("closes{j}"), &mut masks, &mut all), *n)).collect();
        let open_last = parts.prefix.as_ref().map(|_| {
            let o = rs.iter().map(|q| name(format!("o_{}", q.kind))).reduce(or).expect("a region");
            field_of(&o, r, "open_last", &mut masks, &mut all)
        });
        out.push(Reader { stops: rs.iter().all(|q| sigil.contains(&q.kind)), kind: kind.clone(), open: String::new(), close, regions: rs.clone(), region_open, region_or, parts: parts_out, checks, open_last, content: parts.content.clone(), closes, masks });
    }
    for (r, rd) in out.iter_mut().enumerate() {
        let open = starts[&rd.kind].iter().cloned().reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))).expect("a row");
        rd.open = field_of(&open, r, "open", &mut rd.masks, &mut all);
    }
    out
}

/// The record kind of a piece of reader `reader`'s region (`Stmt::Token` rows inside it): its
/// row's own, where its start gives it; `None`, its first byte's.
pub fn piece_kind(stmts: &[Stmt], row_kinds: &[Option<u8>], reader: &str, name: &str, closes: bool) -> Option<u8> {
    let rows = || stmts.iter().filter(|s| matches!(s, Stmt::Token { .. })).enumerate();
    // Its own row's kind; a row the records gave none (a closer of several readers, the records keep its kind at one
    // of them) has that piece's in another reader: a closer is one record kind in each reader that has it.
    let own = rows().find_map(|(i, s)| match s {
        Stmt::Token { kind, rule: Some(TokenRule::Inside(_, of, c, _)), .. } if kind == name && of == reader && *c == closes => Some(row_kinds.get(i).copied().flatten()),
        _ => None,
    })?;
    own.or_else(|| rows().find_map(|(i, s)| match s {
        Stmt::Token { kind, rule: Some(TokenRule::Inside(_, _, c, _)), .. } if kind == name && *c == closes => row_kinds.get(i).copied().flatten(),
        _ => None,
    }))
}

/// A name as a Rust identifier.
pub(crate) fn ident(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    const KEYWORDS: &[&str] = &[
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
    ];
    if KEYWORDS.contains(&s.as_str()) { format!("{s}_") } else { s }
}

/// A byte string's literal.
fn lit(bytes: &[u8]) -> String {
    bytes.iter().map(|&c| if c.is_ascii_alphanumeric() || c == b'_' { (c as char).to_string() } else { format!("\\x{c:02x}") }).collect()
}

/// An expression as the grammar writes it, for a comment.
fn show(e: &Expr) -> String {
    match e {
        Expr::Name(n) => n.clone(),
        Expr::Empty => "empty".to_owned(),
        Expr::Not(a) => format!("~{}", show_in(a)),
        Expr::And(a, b) => format!("{} & {}", show_in(a), show_in(b)),
        Expr::Or(a, b) => format!("{} | {}", show_in(a), show_in(b)),
        Expr::Xor(a, b) => format!("{} ^ {}", show_in(a), show_in(b)),
        Expr::Call(f, args) => {
            let args: Vec<String> = args
                .iter()
                .map(|a| match a {
                    Arg::E(e) => show(e),
                    Arg::N(k) => k.to_string(),
                    Arg::S(s) => format!("{:?}", String::from_utf8_lossy(s)),
                })
                .collect();
            format!("{f}({})", args.join(", "))
        }
        Expr::Test { target, method, .. } => format!("{target}.{method}(…)"),
    }
}

fn show_in(e: &Expr) -> String {
    match e {
        Expr::And(..) | Expr::Or(..) | Expr::Xor(..) => format!("({})", show(e)),
        _ => show(e),
    }
}

/// The word a mask's code is written in: stage 1's `u64`, or a warp lane's `M` (decision 0726: `M::BITS` bytes a lane,
/// 16, 32 or 64; `rerail_simd8::lane16` and the like), one text at every width.
#[derive(Clone, Copy)]
enum Word {
    U64,
    Lane,
}

impl Word {
    /// Its type.
    fn ty(self) -> &'static str {
        match self {
            Word::U64 => "u64",
            Word::Lane => "M",
        }
    }

    /// Its top bit's place: a carry out's shift.
    fn top(self) -> &'static str {
        match self {
            Word::U64 => "63",
            Word::Lane => "(M::BITS - 1)",
        }
    }

    /// Its bits less `k`: the shift that brings a word's last `k` bits to its first.
    fn less(self, k: u32) -> String {
        match self {
            Word::U64 => (64 - k).to_string(),
            Word::Lane => format!("(M::BITS - {k})"),
        }
    }

    /// The constant `c` as a word (a lane's: `c` truncated to its bits; a shift by `k` past them is the passes' error at
    /// build time, as a `prev` of more bytes than a lane has).
    fn of(self, c: &str) -> String {
        match self {
            Word::U64 => c.to_owned(),
            Word::Lane => format!("({}u64 as M)", c.trim_end_matches("u64")),
        }
    }

    /// `x`'s prefix XOR in place, its lines at `pad`: each bit the parity of its own and those below it.
    fn prefix_xor(self, x: &str, pad: &str) -> String {
        match self {
            Word::U64 => [1, 2, 4, 8, 16, 32].iter().map(|k| format!("{pad}{x} ^= {x} << {k};\n")).collect(),
            Word::Lane => format!("{pad}let mut k = 1;\n{pad}while k < M::BITS {{\n{pad}    {x} ^= {x} << k;\n{pad}    k *= 2;\n{pad}}}\n"),
        }
    }
}

/// A mask of stage 1 (`Gen::stage1`), the one pass over the blocks: its word at block `q`, from its
/// operands' words there.
struct Node {
    /// Its locals: the ring of its last words (`r_NAME`), and the file's words (`NAME`) where a later
    /// stage reads them (`kept`).
    name: String,
    /// Its comment: the statement or expression it is.
    what: String,
    /// Its word at block `q`, as code: `lv` is the block's bits in the file, an operand's word its
    /// ring's at `q` (`q + 1` for a `next`).
    code: String,
    /// Its code in a warp lane's word (`Word::Lane`): `code` with the word's width `M::BITS`, not 64.
    wide: String,
    /// The blocks it is behind the classes: a `next` reads its operand's block after, so it is one
    /// block behind it.
    lag: u32,
    kept: bool,
    /// Other vectors stage 1 stores its words in: a field of tier 2 the token loop then writes
    /// over the region tokens (`FieldWrite`), as the mask outside them.
    also: Vec<String>,
    /// A carry from block to block of its own (`fill`, `escaped`): `c_NAME`.
    carry: bool,
    /// A class's bytes: its code is made again where stage 1 writes it, in the tables of the classes it reads.
    class: Option<std::boxed::Box<[bool; 256]>>,
    /// The expression it is, where the loop may read it from the bytes instead (decision 0623, `bytes`).
    expr: Option<Expr>,
}

/// A row of the token loop, for `dispatch`: its start, the test build's checks where the loop
/// first reads an assumption, and its code (a block that makes its record).
/// Stage 1's code in its parts (`Gen::stage1_parts`).
struct Stage1Text {
    /// The classes' nibble tables and the byte-pair errors' tables.
    tables: String,
    /// `Stage1`, the masks it gives out.
    record: String,
    /// `write_indexes`, where it writes the records.
    indexes: String,
    /// Its function's first lines, to `nw`.
    header: String,
    /// The words it keeps over the blocks, and the masks it writes.
    decls: String,
    /// Its steps (`t`), as an expression, and how many blocks its last masks are behind the classes.
    steps: String,
    most: u32,
    /// A step's code: block `t`'s classes, and each mask of its own block behind them.
    body: String,
    /// The tests once after the last step.
    finals: String,
    /// The `Stage1` it gives, and its function's end.
    ret: String,
}

/// A row's read of its token's word (`RowArm::word`): `word_at` in its place where the word table is made.
const WORD_READ: &str = "word(&src[s..=l])";

struct RowArm {
    row: usize,
    /// Its first bytes, and those after its first it may hold.
    first: [bool; 256],
    tail: [bool; 256],
    /// The escapes at a token's start it tests first: each why and test.
    starts: Vec<(String, String)>,
    start: Expr,
    /// `start` as its kind's assumptions read it (`in KIND`), as its run is read: what holds at its token's first byte.
    start_read: Expr,
    check: String,
    /// Its code up to its record's marks, and the marks it always has.
    body: String,
    bits: u32,
    /// A row whose regions resume a string's (decision 0600): in place of its record, its last
    /// the open record's, and the loop on past it.
    resume: Option<String>,
    /// Whether a word may be its token: a grammar token's whose first byte may be its first and the rest its tail's.
    /// Only such a row reads its token's word, as the lean lexer reads only a word run's.
    word: bool,
    /// Whether it reads a region with `open K` (`Region::open`): its record, where `open_bad` is set, `K`'s, with no
    /// word and no marks.
    open: bool,
}

/// `dispatch`'s choices, by the first byte's group: the region opened, and the row.
struct Picks {
    open: String,
    rows: String,
    /// Each byte's pick, for one load (`TOKEN`, decision 0623): its row where its group picks one with no test, else
    /// the group's tests' arm (`rows.len() + group`), else none (`u8::MAX`); and the tested groups' arms. None past 254.
    by_byte: Option<([u8; 256], String)>,
    /// Whether the rows are picked by the openers themselves: no `open`.
    fused: bool,
}

/// A class's nibble-table bit: the high nibbles and the low nibbles it holds (one bit a nibble).
/// The ways a mask may hold (`Gen::cubes`): each the bytes it needs at offsets from where it
/// holds; an offset not named, any byte.
type Cubes = Vec<Way>;

/// A set of bytes, a bit each: what a mask's ways need at an offset (`Gen::cubes`), and the
/// bytes about a byte (`Ctx`). `b[i]` reads byte `i`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Bytes([u64; 4]);

impl Bytes {
    const ALL: Bytes = Bytes([!0; 4]);
    const NONE: Bytes = Bytes([0; 4]);

    fn of(b: &[bool; 256]) -> Bytes {
        let mut w = [0u64; 4];
        (0..256).filter(|&i| b[i]).for_each(|i| w[i >> 6] |= 1 << (i & 63));
        Bytes(w)
    }

    fn has(&self, i: usize) -> bool {
        self.0[i >> 6] >> (i & 63) & 1 != 0
    }

    fn bools(&self) -> [bool; 256] {
        std::array::from_fn(|i| self.has(i))
    }

    fn and(self, o: Bytes) -> Bytes {
        Bytes(std::array::from_fn(|k| self.0[k] & o.0[k]))
    }

    fn or(self, o: Bytes) -> Bytes {
        Bytes(std::array::from_fn(|k| self.0[k] | o.0[k]))
    }

    fn not(self) -> Bytes {
        Bytes(self.0.map(|w| !w))
    }

    fn any(&self) -> bool {
        self.0.iter().any(|&w| w != 0)
    }

    /// Some byte of both.
    fn meets(&self, o: &Bytes) -> bool {
        (0..4).any(|k| self.0[k] & o.0[k] != 0)
    }

    /// Every byte of `self` one of `o`'s.
    fn within(&self, o: &Bytes) -> bool {
        (0..4).all(|k| self.0[k] & !o.0[k] == 0)
    }
}

impl std::ops::Index<usize> for Bytes {
    type Output = bool;
    fn index(&self, i: usize) -> &bool {
        if self.has(i) { &true } else { &false }
    }
}

impl From<[bool; 256]> for Bytes {
    fn from(b: [bool; 256]) -> Bytes {
        Bytes::of(&b)
    }
}

/// One way a mask may hold (`Cubes`): the bytes it needs at some offsets from where it holds,
/// in the offsets' order, each offset once.
#[derive(Clone, Debug, Default)]
struct Way(Vec<(i64, Bytes)>);

impl Way {
    fn get(&self, d: &i64) -> Option<&Bytes> {
        self.0.iter().find(|(o, _)| o == d).map(|(_, b)| b)
    }

    fn contains_key(&self, d: &i64) -> bool {
        self.0.iter().any(|(o, _)| o == d)
    }

    fn iter(&self) -> impl Iterator<Item = (&i64, &Bytes)> {
        self.0.iter().map(|(d, b)| (d, b))
    }

    /// Its bytes at `d` narrowed to `b`'s: whether any are left.
    fn and_at(&mut self, d: i64, b: &Bytes) -> bool {
        match self.0.binary_search_by_key(&d, |(o, _)| *o) {
            Ok(i) => {
                self.0[i].1 = self.0[i].1.and(*b);
                self.0[i].1.any()
            }
            Err(i) => {
                self.0.insert(i, (d, *b));
                b.any()
            }
        }
    }
}

impl FromIterator<(i64, Bytes)> for Way {
    fn from_iter<I: IntoIterator<Item = (i64, Bytes)>>(it: I) -> Way {
        let mut v: Vec<(i64, Bytes)> = Vec::new();
        for (d, b) in it {
            match v.binary_search_by_key(&d, |(o, _)| *o) {
                Ok(i) => v[i].1 = b,
                Err(i) => v.insert(i, (d, b)),
            }
        }
        Way(v)
    }
}

/// An expression interned (`Gen::intern`), its operands by id: hashed and compared a node at a
/// time, not as a tree. Two expressions have one id where they are the same.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Shape {
    Empty,
    Name(u32),
    Not(u32),
    And(u32, u32),
    Or(u32, u32),
    Xor(u32, u32),
    /// A call: its function's name id, and its arguments.
    Call(u32, std::rc::Rc<[ArgShape]>),
    Test(std::rc::Rc<Expr>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum ArgShape {
    E(u32),
    N(u64),
    S(std::rc::Rc<[u8]>),
}
/// The ways each name may hold, as `Gen::cubes` reads it.
type ByteMemo = HashMap<String, std::rc::Rc<Cubes>>;

/// At most this many ways a mask may hold are kept apart; more are one, of the bytes any of
/// them needs at each offset all of them name.
const CUBES: usize = 16;

/// A field tier 2 reads in a region's tokens that the token loop writes, as each token's parts
/// know it: its variable, and for each region its value at the token's first byte, over its
/// body's ranges, over its closer (`RegionCheck`'s parts).
struct FieldWrite {
    var: String,
    parts: Vec<FieldPart>,
    /// Its value outside the regions, where it is not none: the field starts as it, and each
    /// region token puts its parts over its bytes.
    outside: Option<String>,
}

/// A field's value over one region's token: at its first byte, over its body's ranges, over its
/// closer, each a mask's code, `!` for all, or none.
struct FieldPart {
    why: String,
    at: Option<String>,
    body: Vec<(i64, Option<i64>, Option<String>)>,
    /// Over the closer (`closer_parts`): for each offset after the token's first (`None`: any
    /// other), the value at each of its bytes.
    closer: Vec<(Option<i64>, Vec<Option<String>>)>,
    /// Where the body is known only by both ends (`body2`): its value at byte `q` after the token's
    /// first and `t` before the closer, `[q - 1][t - 1]` (5 for 5 on), each `0`, `!` or a mask.
    grid: Option<Vec<Vec<String>>>,
}

/// An escape where a region's token reads it: its mask at the token's first byte, over ranges of
/// its body (from the byte `lo` after its first to `hi`, none: to the closer), over its closer.
#[derive(Clone)]
struct RegionCheck {
    why: String,
    at: Option<String>,
    body: Vec<(i64, Option<i64>, String, Expr)>,
    closer: Option<String>,
    /// A body's mask that is a fill's bytes and a test (`fill(A, E) & X`): `A`'s, `E`'s and `X`'s names, and `A` and `X`.
    run: Option<(String, String, String, Expr, Expr)>,
}

/// The bytes a mask is read at and those about it (`in_region_of`): offset `o` from it, -4 to 4,
/// is `self.0[o + 4]`, every byte beyond. It reads as its own byte's set.
#[derive(Clone)]
struct Ctx([Bytes; 9]);

impl Ctx {
    fn all() -> Ctx {
        Ctx([Bytes::ALL; 9])
    }

    fn of(b: impl Into<Bytes>) -> Ctx {
        let mut c = Ctx::all();
        c.0[4] = b.into();
        c
    }

    fn at(&self, o: i64) -> Bytes {
        usize::try_from(o + 4).ok().and_then(|i| self.0.get(i)).copied().unwrap_or(Bytes::ALL)
    }

    /// Its byte's set narrowed to `b`'s.
    fn and0(&self, b: &Bytes) -> Ctx {
        let mut c = self.clone();
        c.0[4] = c.0[4].and(*b);
        c
    }
}

impl std::ops::Deref for Ctx {
    type Target = Bytes;
    fn deref(&self) -> &Bytes {
        &self.0[4]
    }
}

/// The parts of a region token's body (`in_region_of`): its byte `q` (1 to 4) after the token's
/// first (`BODY_AT + q`), and its bytes from 5 on (`BODY_LATE`). Part 1 is any body byte.
const BODY_AT: u8 = 8;
const BODY_LATE: u8 = 5;

fn body_part(q: i64) -> u8 {
    if q >= 5 { BODY_LATE } else { BODY_AT + q as u8 }
}

/// The parts of a region token's closer where it is `d` (1 to 4, or 5 for 5 on) bytes after the
/// token's first: its byte `r` (0 to 3), `CLOSE_AT + 4 (d - 1) + r`. Part 2 is any closer byte,
/// wherever the closer is.
const CLOSE_AT: u8 = 32;

fn close_part(d: i64, r: i64) -> u8 {
    CLOSE_AT + 4 * (d.min(5) - 1) as u8 + r as u8
}

/// Whether part `p` is a byte of the closer.
fn is_closer(p: u8) -> bool {
    p == 2 || (CLOSE_AT..CLOSE_AT + 20).contains(&p)
}

/// The parts of a region token's body by both ends: its byte `q` (1 to 4, or 5 for 5 on) after
/// the token's first and `t` (likewise) before its closer's first, `BODY2_AT + 5 (q - 1) + t - 1`.
const BODY2_AT: u8 = 64;

fn body2(q: i64, t: i64) -> u8 {
    BODY2_AT + 5 * (q.min(5) - 1) as u8 + (t.min(5) - 1) as u8
}

/// `code` with each statement only a test build has (the one after `#[cfg(feature = "test-hooks")]`, to its `;` or its
/// block's close) and its comments left out: what a build without the hooks compiles, as names it reads.
fn without_test_build(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut lines = code.lines();
    while let Some(line) = lines.next() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        if line.trim() != "#[cfg(feature = \"test-hooks\")]" {
            out.push_str(&without_inline_checks(line.split(" // ").next().unwrap_or(line)));
            out.push('\n');
            continue;
        }
        let mut depth = 0i64;
        for l in lines.by_ref() {
            let t = l.trim();
            depth += t.matches('{').count() as i64 - t.matches('}').count() as i64;
            if depth <= 0 && (t.ends_with(';') || t.ends_with('}') || t.ends_with("};")) {
                break;
            }
        }
    }
    out
}

/// `line` with each statement a test build has inline (`{ let x = …; #[cfg(feature = "test-hooks")] assert_eq!(…); x }`)
/// left out, to its `;` outside its parentheses and strings.
fn without_inline_checks(line: &str) -> String {
    const GATE: &str = "#[cfg(feature = \"test-hooks\")]";
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(GATE) {
        out.push_str(&rest[..at]);
        let tail = &rest[at + GATE.len()..];
        let (mut depth, mut quoted, mut escaped, mut end) = (0i64, false, false, tail.len());
        for (k, c) in tail.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' if quoted => escaped = true,
                '"' => quoted = !quoted,
                _ if quoted => {}
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ';' if depth == 0 => {
                    end = k + 1;
                    break;
                }
                _ => {}
            }
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Whether `text` reads the variable `var` (not one whose name it starts).
/// The masks made after stage 1 (`body`): its escapes' tests as they are, and the regions' walk and
/// the masks of it in a block only a test build makes, which gives out those `rest` reads (the test
/// build's checks).
fn gate_walk(body: &str, rest: &str, passes: &[(String, Vec<String>)]) -> String {
    // Its statements, each with the comments before it.
    let mut stmts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i64;
    for line in body.lines() {
        let t = line.trim();
        // A pass's marker (`Gen::fuse`): a statement of its own, the masks it makes, in the walk's order.
        if t.starts_with("//~pass") && depth == 0 {
            if !cur.trim().is_empty() {
                stmts.push(std::mem::take(&mut cur));
            }
            stmts.push(format!("{line}\n"));
            continue;
        }
        cur.push_str(line);
        cur.push('\n');
        if t.starts_with("//") {
            continue;
        }
        depth += t.matches('{').count() as i64 - t.matches('}').count() as i64;
        if depth == 0 && (t.ends_with(';') || t.ends_with('}')) {
            stmts.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        stmts.push(cur);
    }
    let code_of = |st: &str| st.lines().map(str::trim).find(|l| !l.starts_with("//")).unwrap_or("").to_owned();
    let (keep, walk): (Vec<String>, Vec<String>) = stmts.into_iter().partition(|st| {
        let c = code_of(st);
        c.starts_with("let mut refused = escapes;") || c.starts_with("refused |=")
    });
    // An escape tested over the file that reads a mask the walk makes (Python's, of its regions): the walk is the
    // product's too, in its order, not a test build's alone.
    // The names a statement makes: its `let`'s, and every mask of a pass whose marker it holds (`Gen::fuse`).
    let made = |st: &String| -> Vec<String> {
        let c = code_of(st);
        let mut out: Vec<String> = passes.iter().filter(|(m, _)| st.contains(m.as_str())).flat_map(|(_, ns)| ns.iter().cloned()).collect();
        if let Some(r) = c.strip_prefix("let ") {
            let r = r.strip_prefix("mut ").unwrap_or(r);
            out.push(r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>());
        }
        out
    };
    if walk.iter().flat_map(made).any(|name| !name.is_empty() && keep.iter().any(|k| code_of(k).starts_with("refused |=") && uses(k, &name))) {
        return body.to_owned();
    }
    // A mask of the walk the rest's own code reads, its test build's checks aside (a token row's start test, where no
    // `assume … at starts` gives the row by its first byte): the walk is the product's, not a test build's alone.
    let product_rest = without_test_build(rest);
    if walk.iter().flat_map(made).any(|name| !name.is_empty() && uses(&product_rest, &name)) {
        return body.to_owned();
    }
    let mut out = keep.concat();
    if walk.is_empty() {
        return out;
    }
    // The names the walk makes that the rest reads.
    let mut names: Vec<String> = Vec::new();
    for st in &walk {
        for name in made(st) {
            if !name.is_empty() && (uses(rest, &name) || uses(&out, &name)) && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    let inner: String = walk.concat().lines().map(|l| if l.is_empty() { "\n".to_owned() } else { format!("    {l}\n") }).collect();
    let tuple = match names.as_slice() {
        [] => "()".to_owned(),
        [n] => n.clone(),
        ns => format!("({})", ns.join(", ")),
    };
    let _ = write!(out, "    // The regions' walk and the masks made of it: only a test build's checks read them.\n    #[cfg(feature = \"test-hooks\")]\n    let {tuple} = {{\n{inner}        {tuple}\n    }};\n");
    out
}

/// `code` with each refusal (`refused = true;` then `break;`) first a pause where stage 1 has blocks left to make
/// (decision 0619): what refuses the blocks made so far may hold past them.
fn pause_refusals(code: &str) -> String {
    let lines: Vec<&str> = code.lines().collect();
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if line.trim() == "refused = true;" && lines.get(i + 1).is_some_and(|n| n.trim() == "break;") {
            let pad = &line[..line.len() - line.trim_start().len()];
            let _ = writeln!(out, "{pad}if made < nw {{\n{pad}    wait = (2 * made - b).min(nw);\n{pad}    continue 'pass;\n{pad}}}");
        }
        out.push_str(line);
        out.push('\n');
    }
    if !code.ends_with('\n') {
        out.pop();
    }
    out
}

/// `code` with each search of a mask (`first_bit(&M, …)`) in the blocks stage 1 has made (`M[..made]`, decision 0619):
/// past them a mask is not made yet, so a search there would read every word to the file's end at each pause.
fn made_searches(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(i) = rest.find("first_bit(&") {
        let at = i + "first_bit(&".len();
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let name = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
        out.push_str(&rest[..name]);
        if rest[name..].starts_with(',') {
            out.push_str("[..made]");
        }
        rest = &rest[name..];
    }
    out.push_str(rest);
    out
}

fn uses(text: &str, var: &str) -> bool {
    text.match_indices(var).any(|(i, _)| {
        let before = text[..i].chars().next_back().is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let after = text[i + var.len()..].chars().next().is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        before && after
    })
}

/// Whether `e` reads fill `i` the loop keeps.
fn contains_fill(g: &Gen, e: &Expr, i: usize) -> bool {
    if g.fill_of(e) == Some(i) {
        return true;
    }
    match e {
        Expr::Name(n) => g.regional.contains(n) && g.defs.get(n).is_some_and(|d| contains_fill(g, d, i)),
        Expr::Not(a) => contains_fill(g, a, i),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => contains_fill(g, a, i) || contains_fill(g, b, i),
        _ => false,
    }
}

/// `e` with fill `i` the loop keeps as `to`.
fn subst_fill(g: &Gen, e: &Expr, i: usize, to: &Expr) -> Expr {
    if g.fill_of(e) == Some(i) {
        return to.clone();
    }
    match e {
        Expr::Name(n) if g.regional.contains(n) => match g.defs.get(n) {
            Some(d) if contains_fill(g, d, i) => subst_fill(g, d, i, to),
            _ => e.clone(),
        },
        Expr::Not(a) => Expr::Not(Box::new(subst_fill(g, a, i, to))),
        Expr::And(a, b) => Expr::And(Box::new(subst_fill(g, a, i, to)), Box::new(subst_fill(g, b, i, to))),
        Expr::Or(a, b) => Expr::Or(Box::new(subst_fill(g, a, i, to)), Box::new(subst_fill(g, b, i, to))),
        Expr::Xor(a, b) => Expr::Xor(Box::new(subst_fill(g, a, i, to)), Box::new(subst_fill(g, b, i, to))),
        _ => e.clone(),
    }
}

/// The fills in `e` (not inside another call's arguments but a fill's own).
fn fills_in(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(f, args) => {
            if f == "fill" {
                out.push(e.clone());
            }
            for a in args {
                if let Arg::E(a) = a {
                    fills_in(a, out);
                }
            }
        }
        Expr::Not(a) => fills_in(a, out),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
            fills_in(a, out);
            fills_in(b, out);
        }
        _ => {}
    }
}

fn widen(v: Cubes) -> Cubes {
    if v.len() <= CUBES {
        return v;
    }
    let mut c = v[0].clone();
    c.0.retain(|(d, _)| v.iter().all(|w| w.contains_key(d)));
    for w in &v[1..] {
        for (d, b) in c.0.iter_mut() {
            *b = b.or(w.get(d).copied().unwrap_or(Bytes::NONE));
        }
    }
    vec![c]
}

type Rect = (u16, u16);

struct Gen<'a> {
    x: &'a Input<'a>,
    /// The tests at a byte of the escapes made of `code` (`code_escape`), each where its bytes' factors hold: `code`
    /// asked of the region spans the loop has read (`code_of`).
    rare: Option<bytes::Bytes<'a>>,
    /// The body of `lex` so far, after stage 1: the regions and what reads them, in the
    /// statements' order.
    body: String,
    /// Each mask's local after stage 1, by its grammar name: the regions' and those made of them.
    names: HashMap<String, String>,
    /// Each expression made a local of its own after stage 1, by its text.
    temps: HashMap<String, String>,
    next: usize,
    /// Stage 1's masks, each after its operands.
    nodes: Vec<Node>,
    /// Each stage-1 mask, by its grammar name (`=NAME`) or its expression's text.
    node_of: HashMap<String, usize>,
    /// The names made of the regions (`regions H { … }`): read after stage 1, not in it.
    regional: std::collections::HashSet<String>,
    /// The nibble tables' bits, eight a pair of tables (`LO_P`, `HI_P`), as simdjson's `classify`.
    pairs: Vec<Vec<Rect>>,
    /// The escapes stage 1 tests: a bit of any refuses the file.
    sinks: Vec<(String, usize)>,
    /// The escapes that hold only at the file's last byte (`A & M`, `M` that byte): `A`'s mask, tested there once,
    /// after the pass (the lean lexer's test of the string open at the end).
    end_sinks: Vec<(String, usize)>,
    /// The regions (`regions H { … }`) as the token loop opens them at a token's start: each kind,
    /// its opener's local, and the regions it is `after` (by index: a template in one of them is
    /// the one the `after`s ask of, `template`). `None`: none, or one the loop does not
    /// open yet (`else E bytes M`).
    opens: Option<Vec<(String, String, Vec<usize>)>>,
    /// Each mask's expression, by name: what a token reads of one made of the regions.
    defs: HashMap<String, Expr>,
    /// The escapes over a region's bytes, tested where its token reads it (`in_region`), by
    /// region: each its reason and its masks at the start, after it to the closer, and over the
    /// closer.
    region_checks: Vec<Vec<RegionCheck>>,
    /// `prefix`'s bytes (decision 0335).
    prefix: Option<Vec<u8>>,
    /// Simdjson's stage 1 (no `skip`, every mask in the pass): the mask whose bits are the records, written as
    /// indexes at its block (`bit_indexer`), the source padded (`PADDING`) and each block loaded where it is.
    index: Option<usize>,
    /// The tokens' starts in simdjson's stage 1 (with `index`): each token's kind and the mask of its starts, its
    /// records' type (decision 0726: `lex_typed` writes the records of each type apart).
    types: Vec<(String, usize, Expr)>,
    /// Each type's: whether its records bear tokens, the token pass's to check and write (not a `pair empty` token's,
    /// whose byte is all it is): the masks' shape's tokens are theirs alone, dense, in record order.
    bears: Vec<bool>,
    /// What stage 1 writes from each block's bits: the records' mask and each error ORed (`sinks`), where none holds
    /// at the padding's byte past the end, its masks need not be the file's bits (`lv`).
    outputs: Vec<Expr>,
    /// Each toggle's node and the mask it toggles on.
    toggles: HashMap<usize, Expr>,
    /// The byte-pair errors in simdjson's `utf8_checker` form (`bitlex_pair_lookup`), in simdjson's stage 1.
    lookup: Option<crate::bitlex_pair_lookup::Lookup>,
    /// The escapes over the bytes outside every region token, tested over each token of code's
    /// bytes: each its reason and its mask there.
    /// … and its anchor (`anchor`): the runs whose last byte it holds at, and its offset from it in the mask.
    code_checks: Vec<(String, String, Expr, Option<(Vec<String>, i64)>, Vec<Expr>)>,
    /// Each class's bytes.
    class_bytes: HashMap<String, [bool; 256]>,
    /// The regions (`regions H { … }`) and the name of their hidden bytes.
    kinds: Vec<Region>,
    hidden: String,
    /// The regions' nest (`RegionNest`, decision 0621): its opener's and closer's masks, its
    /// levels, and the name of its `else`.
    nest: Option<(String, String, u8, String)>,
    /// The counts the token loop keeps (`token_scans`) that a template's close counts too (a region term `X &
    /// prev(f_K | …)`, `X` the `or` of each `K`: an interpolation's `{`): each count's name, its kinds' indexes, up
    /// (else down) and its bound.
    scan_templates: Vec<(String, Vec<usize>, bool, u32)>,
    /// A level's brackets (`regions … level`, decision 0698): its opens' and closes' masks, and how
    /// many templates nest. The token loop counts them in a template's code: a tail opens at level 0.
    level: Option<(String, String, u8)>,
    /// The walk's escape mask with a level (`else D`): where it holds is the walk's alone, in no region's parts.
    deep: Option<String>,
    /// The fills the token loop keeps.
    spans: Vec<Span>,
    /// The bytes the loop skips between tokens: no token starts at one.
    skipped: [bool; 256],
    /// The bytes a token's start is known to be one of (`dispatch`'s group); none: any not skipped.
    start_in: Option<[bool; 256]>,
    /// In the rows' pick by group (`start_in` the group's bytes): a start's parts its group decides, decided
    /// (`fold_start`).
    fold_pick: bool,
    /// The region a token's start opens, where it is known (a region token's row): `at_start` reads
    /// the regions' openers there as known.
    start_open: Option<usize>,
    /// The fills the loop keeps (`LoopFill`).
    fills: Vec<LoopFill>,
    /// Tier 2's fields the loop writes (`FieldWrite`).
    field_writes: Vec<FieldWrite>,
    /// Each region tier 2 reads in parts: its index (`opens`), its kind, its opener, its closer's search from its opener
    /// `s`, and its last byte from its closer `c` (`span`).
    t2_spans: Vec<(usize, String, String, String, String)>,
    /// How each region token may end (`End`), and the bytes its first bytes may be: what a
    /// byte outside the regions may have before and after it in a region.
    ends: Option<Vec<End>>,
    /// The fills shown to hold only in a body's bytes (`fill_kept`), by their key.
    fill_proofs: std::cell::RefCell<HashMap<String, bool>>,
    /// `in_region_of`'s values, by the mask's id (`intern`), the region, its part and the bytes about it: a mask's
    /// parts and the shifts' values at each part are asked again and again, so without it the walk grows as the
    /// parts' count to the depth of the shifts. Forgotten with the ids (`forget_cubes`, `forget_name`).
    region_values: std::cell::RefCell<HashMap<(u32, Option<usize>, u8, [Bytes; 9]), Option<Expr>>>,
    opener_at: [Bytes; 4],
    /// The escapes tested at each token's start; at the file's end, of a fill the loop keeps.
    start_checks: Vec<(String, Expr, [bool; 256])>,
    /// The escapes tested over each stretch of code between region tokens (`stretch_escape`):
    /// each term's shift and stage 1's mask of it.
    stretch_checks: Vec<(String, Vec<(i64, String)>)>,
    /// The escapes tested over a row's token's bytes after its first: why, the row, the test.
    tail_checks: Vec<(String, usize, String)>,
    /// The escapes at a gap's first byte (`gap_escape`): each tested at each token's start, and at the
    /// file's end.
    gap_escapes: Vec<(String, String)>,
    /// What the loop's chunked form needs of its string reader, where it has one (`reader_code`).
    chunk_reader: &'a std::cell::RefCell<Option<chunked::ReaderNest>>,
    /// The escapes made of `code` alone, tested after the loop of the bytes outside its region
    /// tokens (`code_l`, `code_escape`): their masks' lines, then their tests.
    code_after: String,
    end_checks: Vec<(String, usize)>,
    /// The expressions `cubes` has read, interned: each a `Shape` of interned operands, by id.
    shapes: std::cell::RefCell<Vec<Shape>>,
    shape_ids: std::cell::RefCell<rustc_hash::FxHashMap<Shape, u32>>,
    /// `regional_id`'s answers by shape id: 0 not asked, 1 no, 2 yes.
    regional_ids: std::cell::RefCell<Vec<u8>>,
    /// `opener_id`'s and `def_id`'s answers.
    opener_ids: std::cell::RefCell<Vec<u32>>,
    def_ids: std::cell::RefCell<Vec<u32>>,
    /// `is_end_name`'s answers by name id, likewise.
    end_names: std::cell::RefCell<Vec<u8>>,
    /// The names in `shapes`, by id.
    name_strs: std::cell::RefCell<Vec<String>>,
    name_ids: std::cell::RefCell<rustc_hash::FxHashMap<String, u32>>,
    /// `cubes` of each shape, kept across its calls: each call made its own memo again, and
    /// Kotlin's escapes asked it of the same masks some millions of times. A name only if not
    /// `tangled` (or a class): its ways are the same whichever call asks, a cycle's placeholder
    /// met only as its own; any other shape only if made from no tangled name, and not in a
    /// name's definition (`cube_open`). Forgotten where a name it read changes (`forget_name`),
    /// or the regions (`forget_cubes`).
    kept: std::cell::RefCell<Vec<Option<std::rc::Rc<Cubes>>>>,
    /// The tangled names `cubes` has read (`tangled`): a value that read one is not kept.
    cube_tangled: std::cell::Cell<u64>,
    /// The names whose definitions `cubes` is in.
    cube_open: std::cell::Cell<u32>,
    /// The names (by id) `cubes` and `exact_bytes` have looked up (`forget_name`).
    cube_read: std::cell::RefCell<Vec<bool>>,
    /// `tangled`'s names by id, made once (emptied with `kept`).
    tangles: std::cell::RefCell<Option<Vec<bool>>>,
    /// `opener_bytes`' answers, by region and offset (emptied with `kept`).
    opener_cache: std::cell::RefCell<HashMap<(usize, i64), Bytes>>,
    /// The passes over the file's words the masks made of the regions are made in (`fuse`), as stage 1 makes the rest
    /// in one pass over the blocks: each in the code where its marker is (`pass_marker`), the pass open last too.
    passes: Vec<Vec<PassNode>>,
    open_pass: Option<usize>,
    /// The passes of the masks made of the loop's `code_l` (`code_escape`): a lane of the token loop's, each a word at a
    /// time behind the loop (`render_passes`), not a pass after it.
    lane_passes: HashSet<usize>,
    /// Whether the masks made now are the lane's.
    in_lane: bool,
    /// Whether the token loop writes the regions' masks as the walk makes them (`lw_…`): every region a row reads,
    /// none with an `else` form, in the loop of the blocks (not the one pass).
    walk_writes: bool,
    /// The string readers' kinds (`read R { … }`): read by the reader's arms, no region's code (`reader`).
    reader_kinds: Vec<String>,
    /// The string readers.
    readers: Vec<::bitlex::syntax::StringReader>,
    /// Their interpolation's level: its brackets, its bound, its nest (`RegionLevel`).
    reader_level: Option<::bitlex::syntax::RegionLevel>,
    /// A count the token loop keeps reads the regions: its region tokens keep their closer (`close`, `region_scan`).
    region_counts: bool,
    /// A sigil's reader's kinds (Kotlin's strings and their tails), each whether a triple's and at two sigils: their
    /// closers found from stop to stop (`sclose`), as the lean lexer's `string_end`.
    sigil_ends: HashMap<String, (bool, bool)>,
    /// That reader's quote, escape, sigil and template opener, each one byte.
    sigil_bytes: Option<[u8; 4]>,
}

/// A mask of a pass over the file's words (`Gen::fuse`): its word at word `i` a local of the step (`w_NAME`), the word
/// before kept where a `prev` reads it (`p_NAME`), its words in a vector only where code outside the pass reads them.
struct PassNode {
    name: String,
    /// The statement it is, as the body's comment had it.
    comment: String,
    /// Its word at `i`: another pass's mask or the walk's at `X[i]`, this pass's at `w_X`.
    code: String,
    /// A carry from word to word of its own (`fill`, `escaped`, `toggle`): `c_NAME`.
    carry: bool,
    /// A later mask of the pass reads its word before (`prev`).
    prev: bool,
}

/// The token loop's head, where the lane (`Gen::lane_passes`) is stepped.
const LOOP_HEAD: &str = "    'tokens: while b < nw {\n        let base = b * 64;\n";

/// Where the lane's last words are made, after the token loop.
const LANE_DRAIN: &str = "    //~lane drain\n";

/// The line that stands for pass `k` in the code until it is written (`Gen::render_passes`).
fn pass_marker(k: usize) -> String {
    format!("    //~pass {k}\n")
}

/// The masks a word's code reads, each with how: `X[i]`, `prev(&X, i, K)`, `next(&X, i, K)`.
fn pass_operands(code: &str) -> Vec<(String, u8, u32)> {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    for (i, _) in code.match_indices("[i]") {
        let start = code[..i].rfind(|c: char| !ident(c)).map_or(0, |j| j + 1);
        if start < i {
            out.push((code[start..i].to_owned(), 0, 0));
        }
    }
    for (how, f) in [(1u8, "prev(&"), (2u8, "next(&")] {
        for (i, _) in code.match_indices(f) {
            let r = &code[i + f.len()..];
            let name: String = r.chars().take_while(|&c| ident(c)).collect();
            let k: String = r[name.len()..].trim_start_matches(", i, ").chars().take_while(|c| c.is_ascii_digit()).collect();
            out.push((name, how, k.parse().unwrap_or(1)));
        }
    }
    out
}

/// What a name means where a statement reads it: made of the regions or not, its local after stage 1,
/// its stage-1 mask. An error is written after every statement, so it reads its names as they were at it.
#[derive(Clone)]
struct Scope {
    regional: std::collections::HashSet<String>,
    names: HashMap<String, String>,
    node_of: HashMap<String, usize>,
}

/// The names `e` reads.
fn names_in(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Name(n) => out.push(n.clone()),
        Expr::Empty | Expr::Test { .. } => {}
        Expr::Not(a) => names_in(a, out),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
            names_in(a, out);
            names_in(b, out);
        }
        Expr::Call(_, args) => {
            for a in args {
                if let Arg::E(e) = a {
                    names_in(e, out);
                }
            }
        }
    }
}

/// The masks tier 2 finds a token's end by where tier 1 is simdjson's stage 1 (no `skip`), each a field of
/// `Masks`, by row: a run's (`run_K`), a pair's second byte (`pair_K`), a last byte's (`last_K`). A reader's are
/// `readers`'. One byte (`pair empty`, no rule) has none.
pub fn stage1_ends(stmts: &[Stmt]) -> Result<Vec<(String, Expr)>, String> {
    let mut out = Vec::new();
    for s in stmts {
        let Stmt::Token { kind, rule, last, .. } = s else { continue };
        let k = ident(kind);
        match (rule, last) {
            (Some(TokenRule::Run(r)), _) => out.push((format!("run_{k}"), r.clone())),
            (Some(TokenRule::Pair(Expr::Empty)), _) | (None, None) | (Some(TokenRule::ReadParts(..) | TokenRule::Inside(..)), _) => {}
            (Some(TokenRule::Pair(p)), _) => out.push((format!("pair_{k}"), p.clone())),
            (None, Some(l)) => out.push((format!("last_{k}"), l.clone())),
            (Some(other), _) => return Err(format!("tier 1 as Rust: `{kind}`'s rule {other:?} with no `skip` is not written yet")),
        }
    }
    Ok(out)
}

impl Gen<'_> {
    /// The names as they are here (`Scope`).
    fn scope(&self) -> Scope {
        Scope { regional: self.regional.clone(), names: self.names.clone(), node_of: self.node_of.clone() }
    }

    /// Whether name `n` means the same in `a` as now.
    fn same(&self, a: &Scope, n: &str) -> bool {
        let key = format!("={n}");
        a.regional.contains(n) == self.regional.contains(n) && a.names.get(n) == self.names.get(n) && a.node_of.get(&key) == self.node_of.get(&key)
    }

    /// `f` with the names as they were at `at`, where a name `e` reads means something else now (a
    /// class `high`, then a mask `high`): nothing made since of a name's new meaning is reused.
    fn in_scope<R>(&mut self, at: &Scope, e: &Expr, f: impl FnOnce(&mut Self) -> Result<R, String>) -> Result<R, String> {
        let mut read = Vec::new();
        names_in(e, &mut read);
        if read.iter().all(|n| self.same(at, n)) {
            return f(self);
        }
        let now = std::mem::replace(&mut self.regional, at.regional.clone());
        // What `in_region_of` read has changed.
        self.region_values.get_mut().clear();
        let names = std::mem::replace(&mut self.names, at.names.clone());
        let node_of = std::mem::replace(&mut self.node_of, at.node_of.clone());
        let temps = std::mem::take(&mut self.temps);
        let r = f(self);
        (self.regional, self.names, self.node_of, self.temps) = (now, names, node_of, temps);
        // What `in_region_of` read has changed.
        self.region_values.get_mut().clear();
        r
    }

    /// A local of `name`'s that no stage-1 mask and no other name has (a class `high_2` is `m_high_2`).
    fn fresh(&mut self, name: &str) -> String {
        let base = format!("m_{}", ident(name));
        let mut local = base.clone();
        while self.nodes.iter().any(|n| n.name == local) || self.names.values().any(|v| *v == local) {
            local = format!("{base}_{}", self.next);
            self.next += 1;
        }
        local
    }

    /// `name` is `local` from here; a name defined again leaves no part made of its old self to be read as its new.
    fn bind(&mut self, name: &str, local: String) {
        if self.names.insert(name.to_owned(), local).is_some() {
            self.temps.clear();
        }
    }

    /// The prefix's bytes out of block 0's bits (`prefix`, decision 0335): no class, `~` or token has them, and
    /// positions stay the file's. `lv` is a block's word (`word`) or the file's words.
    fn prefix_code(&self, word: bool, pad: &str) -> String {
        match &self.prefix {
            Some(b) => {
                let bytes = b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", ");
                let m = format!("!((1u64 << {}) - 1)", b.len());
                if word {
                    format!("{pad}// `prefix`: a file that starts with these bytes is read from after them.\n{pad}let lv = if q == 0 && src.starts_with(&[{bytes}]) {{ lv & {m} }} else {{ lv }};\n")
                } else {
                    format!("{pad}// `prefix`: a file that starts with these bytes is read from after them.\n{pad}if src.starts_with(&[{bytes}]) {{\n{pad}    lv[0] &= {m};\n{pad}}}\n")
                }
            }
            None => String::new(),
        }
    }

    /// Whether row `row`'s read keeps its closer (`close`): a fill the loop keeps opens after
    /// it, or it resumes a string's record, which a close at its template keeps open (and a count reads it there:
    /// `region_scan`).
    fn keeps_close(&self, row: usize, rule: &Option<TokenRule>) -> bool {
        self.spans.iter().any(|sp| sp.opens_at.iter().any(|(r, _)| *r == row)) || matches!(rule, Some(TokenRule::ReadParts(rs, _)) if rs.iter().all(|r| r.resumes))
    }

    /// Whether `e` reads a region's opener, fill or hidden bytes where they hold (`pos`: not under an odd number of `~`):
    /// then it may hold at a region token. `code = ~hidden & …` reads them where they do not.
    fn reads_regions_positively(&self, e: &Expr, pos: bool, seen: &mut HashSet<(String, bool)>) -> bool {
        match e {
            Expr::Name(n) => {
                let base = *n == self.hidden || self.kinds.iter().any(|q| *n == format!("o_{}", q.kind) || *n == format!("f_{}", q.kind));
                if base {
                    return pos;
                }
                if !seen.insert((n.clone(), pos)) {
                    return false;
                }
                self.defs.get(n).is_some_and(|d| self.reads_regions_positively(d, pos, seen))
            }
            Expr::Empty => false,
            Expr::Not(a) => self.reads_regions_positively(a, !pos, seen),
            Expr::And(a, b) | Expr::Or(a, b) => self.reads_regions_positively(a, pos, seen) || self.reads_regions_positively(b, pos, seen),
            Expr::Xor(a, b) => [a, b].iter().any(|x| self.reads_regions_positively(x, true, seen) || self.reads_regions_positively(x, false, seen)),
            Expr::Call(_, args) => args.iter().any(|a| matches!(a, Arg::E(x) if self.reads_regions_positively(x, pos, seen))),
            Expr::Test { .. } => true,
        }
    }

    /// Whether `e` reads a region's mask (`regional`): it is made after stage 1.
    fn regional(&self, e: &Expr) -> bool {
        match e {
            Expr::Name(n) => self.regional.contains(n),
            Expr::Empty => false,
            Expr::Not(a) => self.regional(a),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => self.regional(a) || self.regional(b),
            Expr::Call(_, args) => args.iter().any(|a| matches!(a, Arg::E(e) if self.regional(e))),
            // A count's frame: a pass over the count's bytes, as its bound's (`make`).
            Expr::Test { method, .. } => method == "frame",
        }
    }

    /// A stage-1 mask of its own, `name`'s, with its word's code and lag.
    fn push_node(&mut self, key: String, name: String, what: String, code: String, lag: u32, carry: bool) -> usize {
        let wide = code.clone();
        self.push_node_wide(key, name, what, code, wide, lag, carry)
    }

    /// `push_node` of a mask whose code differs in a warp lane's word: `wide` its code there.
    #[allow(clippy::too_many_arguments)]
    fn push_node_wide(&mut self, key: String, name: String, what: String, code: String, wide: String, lag: u32, carry: bool) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node { name, what, code, wide, lag, kept: false, carry, class: None, also: Vec::new(), expr: None });
        self.node_of.insert(key, id);
        id
    }

    /// Class `name` of bytes `set`: one compare where it is one byte, else its nibble-table bits,
    /// each a product of high nibbles and low nibbles, in the first pair of tables with room.
    fn class(&mut self, name: &str, set: &[bool; 256]) -> usize {
        let code = class_code(&mut self.pairs, set);
        let local = format!("m_{}", ident(name));
        let id = self.push_node(format!("={name}"), local, format!("class {name}"), code, 0, false);
        self.nodes[id].class = Some(std::boxed::Box::new(*set));
        self.nodes[id].expr = Some(Expr::Name(name.to_owned()));
        id
    }

    /// The one-byte class of `c`, for `text`.
    fn byte_node(&mut self, c: u8) -> usize {
        let key = format!("=byte {c:#04x}");
        if let Some(&id) = self.node_of.get(&key) {
            return id;
        }
        let code = format!("s::eq_mask(v, {c:#04x}) & lv");
        self.push_node(key, format!("b_{c:02x}"), format!("the byte {c:#04x}"), code, 0, false)
    }

    /// Stage 1's mask of `e`, made where it is new.
    fn node(&mut self, e: &Expr) -> Result<usize, String> {
        if let Expr::Name(n) = e {
            return self.node_of.get(&format!("={n}")).copied().ok_or_else(|| format!("tier 1 as Rust: `{n}` is no mask before it"));
        }
        let key = format!("{e:?}");
        if let Some(&id) = self.node_of.get(&key) {
            return Ok(id);
        }
        let name = format!("t{}", self.next);
        self.next += 1;
        // Its comment once its operands are made, to name them.
        let id = self.make_node(key, name, String::new(), e)?;
        self.nodes[id].what = self.brief(e);
        Ok(id)
    }

    /// `e` as its comment: a long one names the masks of stage 1 it reads.
    fn brief(&self, e: &Expr) -> String {
        let full = show(e);
        if full.len() <= 100 {
            return full;
        }
        fn go(g: &Gen, e: &Expr, top: bool) -> String {
            if !top
                && !matches!(e, Expr::Name(_))
                && let Some(&id) = g.node_of.get(&format!("{e:?}"))
            {
                return g.nodes[id].name.clone();
            }
            let inner = |a: &Expr| match a {
                Expr::And(..) | Expr::Or(..) | Expr::Xor(..) if !g.node_of.contains_key(&format!("{a:?}")) => format!("({})", go(g, a, false)),
                _ => go(g, a, false),
            };
            match e {
                Expr::Not(a) => format!("~{}", inner(a)),
                Expr::And(a, b) => format!("{} & {}", inner(a), inner(b)),
                Expr::Or(a, b) => format!("{} | {}", inner(a), inner(b)),
                Expr::Xor(a, b) => format!("{} ^ {}", inner(a), inner(b)),
                Expr::Call(f, args) => {
                    let args: Vec<String> = args
                        .iter()
                        .map(|a| match a {
                            Arg::E(e) => go(g, e, false),
                            Arg::N(k) => k.to_string(),
                            Arg::S(s) => format!("{:?}", String::from_utf8_lossy(s)),
                        })
                        .collect();
                    format!("{f}({})", args.join(", "))
                }
                _ => show(e),
            }
        }
        go(self, e, true)
    }

    /// Stage 1's mask `name` of `e`: a carried operation's step, else its word.
    fn make_node(&mut self, key: String, name: String, what: String, e: &Expr) -> Result<usize, String> {
        let id = self.make_node_of(key, name, what, e)?;
        self.nodes[id].expr = Some(e.clone());
        Ok(id)
    }

    fn make_node_of(&mut self, key: String, name: String, what: String, e: &Expr) -> Result<usize, String> {
        if let Expr::Call(f, args) = e {
            let ea = |i: usize| match args.get(i) {
                Some(Arg::E(e)) => Ok(e),
                _ => Err(format!("tier 1 as Rust: `{f}`'s argument {i} is no mask")),
            };
            match f.as_str() {
                "fill" => {
                    let (s, x) = (self.node(ea(0)?)?, self.node(ea(1)?)?);
                    let lag = self.nodes[s].lag.max(self.nodes[x].lag);
                    let (s, x) = (self.ring(s, "q"), self.ring(x, "q"));
                    // From each byte of `s` up to, not including, the next of `e`: one add, its carry
                    // the next block's.
                    let code = |w: Word| format!("{{\n        let (s, e) = ({s}, {x});\n        let b = !e | s;\n        let into = s.wrapping_add(b).wrapping_add(c_{name}) ^ s ^ b;\n        let f = s | (!e & into);\n        c_{name} = f >> {};\n        f & lv\n    }}", w.top());
                    let (code, wide) = (code(Word::U64), code(Word::Lane));
                    return Ok(self.push_node_wide(key, name, what, code, wide, lag, true));
                }
                // `escaped_from(b, o)`: a field's write in a region token, read only by the field's windows
                // (`field_on`, which knows the token's opener, and reads the run from after it). Its stage 1 mask, for
                // a test build, is `escaped(b)`'s: a product build has no stage 1, so a field write left as a read of it
                // does not compile there.
                "escaped" | "escaped_from" => {
                    let a = self.node(ea(0)?)?;
                    let lag = self.nodes[a].lag;
                    let a = self.ring(a, "q");
                    // simdjson's escaped bytes: each byte after an odd run, one carry bit.
                    let code = |w: Word| format!("{{\n        const ODD: {} = {};\n        let bs = {a};\n        let potential = bs & !c_{name};\n        let series = ((potential << 1) | ODD).wrapping_sub(potential);\n        let escape_and_terminal = series ^ ODD;\n        let escaped = escape_and_terminal ^ (bs | c_{name});\n        c_{name} = (escape_and_terminal & bs) >> {};\n        escaped & lv\n    }}", w.ty(), w.of("0xaaaa_aaaa_aaaa_aaaa"), w.top());
                    let (code, wide) = (code(Word::U64), code(Word::Lane));
                    return Ok(self.push_node_wide(key, name, what, code, wide, lag, true));
                }
                "toggle" => {
                    let a = self.node(ea(0)?)?;
                    let lag = self.nodes[a].lag;
                    let a = self.ring(a, "q");
                    // Each byte's parity of `a`'s bits up to it, the block before's carried (simdjson's `prefix_xor`).
                    let code = |w: Word| format!("{{\n        let mut x = {a};\n{}        let x = x ^ {}.wrapping_sub(c_{name});\n        c_{name} = x >> {};\n        x & lv\n    }}", w.prefix_xor("x", "        "), w.of("0u64"), w.top());
                    let operand = ea(0)?.clone();
                    let (code, wide) = (code(Word::U64), code(Word::Lane));
                    let id = self.push_node_wide(key, name, what, code, wide, lag, true);
                    self.toggles.insert(id, operand);
                    return Ok(id);
                }
                "text" => {
                    let Some(Arg::S(t)) = args.first() else { return Err("tier 1 as Rust: `text` needs a string".into()) };
                    // Its first byte here, each later one `k` bytes on.
                    let mut terms = Vec::new();
                    let mut wide = Vec::new();
                    for (k, &c) in t.iter().enumerate() {
                        let b = self.byte_node(c);
                        terms.push(if k == 0 { self.ring(b, "q") } else { self.shifted(b, "next", k as u32, Word::U64) });
                        wide.push(if k == 0 { self.ring(b, "q") } else { self.shifted(b, "next", k as u32, Word::Lane) });
                    }
                    let lag = u32::from(t.len() > 1);
                    let (code, wide) = (format!("{} & lv", terms.join(" & ")), format!("{} & lv", wide.join(" & ")));
                    return Ok(self.push_node_wide(key, name, what, code, wide, lag, false));
                }
                _ => {}
            }
        }
        let ((code, wide), lag) = self.pass_word(e)?;
        Ok(self.push_node_wide(key, name, what, code, wide, lag, false))
    }

    /// Mask `id`'s word at block `at`.
    fn ring(&self, id: usize, at: &str) -> String {
        format!("r_{}[{at} % RING]", self.nodes[id].name)
    }

    /// `prev(id, k)` or `next(id, k)`'s word at block `q`: its own shifted, and the bits from the
    /// block before or after.
    fn shifted(&self, id: usize, f: &str, k: u32, w: Word) -> String {
        if f == "prev" {
            format!("({} << {k} | {} >> {})", self.ring(id, "q"), self.ring(id, "(q + RING - 1)"), w.less(k))
        } else {
            format!("({} >> {k} | {} << {})", self.ring(id, "q"), self.ring(id, "(q + 1)"), w.less(k))
        }
    }

    /// `e`'s word at block `q` in stage 1, and in a warp lane's word (`Word::Lane`), and its lag.
    fn pass_word(&mut self, e: &Expr) -> Result<((String, String), u32), String> {
        let both = |w: String| (w.clone(), w);
        Ok(match e {
            Expr::Name(_) => {
                let id = self.node(e)?;
                (both(self.ring(id, "q")), self.nodes[id].lag)
            }
            Expr::Empty => (both("0".to_owned()), 0),
            Expr::Not(a) => {
                let ((w, v), l) = self.pass_word(a)?;
                let not = |w: String| if matches!(**a, Expr::And(..)) || matches!(**a, Expr::Not(_)) { format!("!({w}) & lv") } else { format!("!{w} & lv") };
                ((not(w), not(v)), l)
            }
            Expr::And(a, b) => {
                let (((x, xv), l), ((y, yv), m)) = (self.pass_word(a)?, self.pass_word(b)?);
                let p = |w: String, e: &Expr| if matches!(e, Expr::Not(_)) { format!("({w})") } else { w };
                ((format!("{} & {}", p(x, a), p(y, b)), format!("{} & {}", p(xv, a), p(yv, b))), l.max(m))
            }
            Expr::Or(a, b) => {
                let (((x, xv), l), ((y, yv), m)) = (self.pass_word(a)?, self.pass_word(b)?);
                ((format!("({x} | {y})"), format!("({xv} | {yv})")), l.max(m))
            }
            Expr::Xor(a, b) => {
                let (((x, xv), l), ((y, yv), m)) = (self.pass_word(a)?, self.pass_word(b)?);
                ((format!("({x} ^ {y})"), format!("({xv} ^ {yv})")), l.max(m))
            }
            Expr::Call(f, args) if f == "prev" || f == "next" => {
                let Some(Arg::E(a)) = args.first() else { return Err(format!("tier 1 as Rust: `{f}` needs a mask")) };
                let k = match args.get(1) {
                    None => 1,
                    Some(Arg::N(k)) if (1..64).contains(k) => *k as u32,
                    _ => return Err(format!("tier 1 as Rust: `{f}` by 1 to 63 bytes")),
                };
                let id = self.node(a)?;
                let l = self.nodes[id].lag;
                let (w, v) = (self.shifted(id, f, k, Word::U64), self.shifted(id, f, k, Word::Lane));
                // A `prev` takes bits from the block before, so past the file's end it holds there too.
                if f == "prev" { ((format!("{w} & lv"), format!("{v} & lv")), l) } else { ((w, v), l + 1) }
            }
            Expr::Call(f, _) if matches!(f.as_str(), "fill" | "escaped" | "escaped_from" | "text" | "toggle") => {
                let id = self.node(e)?;
                (both(self.ring(id, "q")), self.nodes[id].lag)
            }
            Expr::Call(f, _) => return Err(format!("tier 1 as Rust: `{f}` is not written yet")),
            Expr::Test { .. } => return Err(format!("tier 1 as Rust: `{}` is not written yet", show(e))),
        })
    }

    /// Stage 1, after the rest is written (it knows then which masks the rest reads): the nibble
    /// tables, and one pass over the blocks that makes every mask not made of the regions, a block
    /// at a time, each `lag` blocks behind the classes (`next` reads the block after), keeping
    /// the file's words of those read later and testing the escapes.
    fn stage1(&self) -> String {
        let p = self.stage1_parts(self.index.is_some());
        format!("{}{}{}{}{}    let mut refused = false;\n    for t in 0..{} {{\n{}    }}\n{}{}", p.tables, p.record, p.indexes, p.header, p.decls, p.steps, p.body, p.finals, p.ret)
    }

    /// Stage 1's code in its parts (`Stage1Text`): `stage1` writes them as a function of its own, and the one pass
    /// (decision 0619) writes its block's code where the token loop needs the block. `padded`: the source is padded,
    /// each block loaded where it is.
    /// The masks stage 1 writes (`live`), the nibble tables of the classes among them (`pairs`), and each mask's code
    /// (a class's in those tables).
    fn stage1_codes(&self) -> (Vec<bool>, Vec<Vec<Rect>>, Vec<String>) {
        // The masks stage 1 writes: those an escape, the records or a later stage reads (tier 2's words, `also`, among
        // them), and their operands.
        let mut live: Vec<bool> = self.nodes.iter().enumerate().map(|(i, n)| n.kept || !n.also.is_empty() || self.index == Some(i) || self.sinks.iter().chain(&self.end_sinks).any(|(_, s)| *s == i)).collect();
        for i in (0..self.nodes.len()).rev() {
            if live[i] {
                let code = &self.nodes[i].code;
                for (l, m) in live[..i].iter_mut().zip(&self.nodes) {
                    if code.contains(&format!("r_{}[", m.name)) {
                        *l = true;
                    }
                }
            }
        }
        // The classes' tables, of the classes it writes alone.
        let mut pairs: Vec<Vec<Rect>> = Vec::new();
        let codes: Vec<String> = self
            .nodes
            .iter()
            .zip(&live)
            .map(|(n, &l)| match &n.class {
                Some(set) if l => class_code(&mut pairs, set),
                _ => n.code.clone(),
            })
            .collect();
        (live, pairs, codes)
    }

    fn stage1_parts(&self, padded: bool) -> Stage1Text {
        let mut out = String::new();
        let (live, pairs, codes) = self.stage1_codes();
        for (p, rects) in pairs.iter().enumerate() {
            let (mut lo, mut hi) = ([0u8; 16], [0u8; 16]);
            for (b, &(h, l)) in rects.iter().enumerate() {
                for i in 0..16 {
                    if l >> i & 1 == 1 {
                        lo[i] |= 1 << b;
                    }
                    if h >> i & 1 == 1 {
                        hi[i] |= 1 << b;
                    }
                }
            }
            let list = |t: &[u8; 16]| t.iter().map(|b| format!("{b:#04x}")).collect::<Vec<_>>().join(", ");
            let _ = writeln!(out, "/// The classes' nibble tables, pair {p} (simdjson's `classify`): a byte's bit `b` is set in both where it is of bit `b`'s high and low nibbles.");
            let _ = writeln!(out, "static LO_{p}: [u8; 16] = [{}];\nstatic HI_{p}: [u8; 16] = [{}];\n", list(&lo), list(&hi));
        }
        if let Some(l) = &self.lookup {
            let list = |t: &[u8; 16]| t.iter().map(|b| format!("{b:#04x}")).collect::<Vec<_>>().join(", ");
            let whys: Vec<String> = l.covers.iter().map(|(_, w)| format!("`{w}`")).collect();
            let _ = writeln!(
                out,
                "/// The byte-pair errors ({}) as simdjson's `check_special_cases`: each rule a bit of the byte before's high\n/// nibble's table, its low nibble's, and this byte's high nibble's.\nstatic BYTE_1_HIGH: [u8; 16] = [{}];\nstatic BYTE_1_LOW: [u8; 16] = [{}];\nstatic BYTE_2_HIGH: [u8; 16] = [{}];\n/// `is_incomplete`'s `max_value`: past it, a block's last bytes leave a sequence open (255: never).\nstatic MAX_VALUE: [u8; 64] = [{}];\n",
                whys.join(", "),
                list(&l.byte_1_high),
                list(&l.byte_1_low),
                list(&l.byte_2_high),
                (0..64).map(|i| format!("{:#04x}", if i >= 61 { l.open[63 - i].map_or(0xff, |t| t - 1) } else { 0xff })).collect::<Vec<_>>().join(", ")
            );
        }
        let kept: Vec<&Node> = self.nodes.iter().filter(|n| n.kept).collect();
        let tables = std::mem::take(&mut out);
        out.push_str("/// Stage 1's masks a later stage reads, a bit a byte, and whether an escape holds.\nstruct Stage1 {\n");
        for n in &kept {
            let _ = writeln!(out, "    {}: Vec<u64>,", n.name);
        }
        if self.index.is_some() {
            out.push_str("    /// The records (simdjson's structural indexes), then `n`, `n` and 0; and their count.\n    starts: Vec<u32>,\n    count: usize,\n");
        }
        for a in self.nodes.iter().flat_map(|n| &n.also) {
            let _ = writeln!(out, "    {a}: Vec<u64>,");
        }
        out.push_str("    refused: bool,\n}\n\n");
        let record = std::mem::take(&mut out);
        let most = self.nodes.iter().zip(&live).filter(|(_, l)| **l).map(|(n, _)| n.lag).max().unwrap_or(0);
        // Each mask's words where its readers read them, by age (the blocks between its write and the read): this
        // block's a local (`v_`), the block before's another (`p_`), older ones a ring. A reader two stages or more
        // behind its operand reads a ring too: past the file's last block, the operand's stage stops first.
        let by_name: HashMap<&str, usize> = self.nodes.iter().enumerate().map(|(i, n)| (n.name.as_str(), i)).collect();
        // The block before's word: a local of its stage where only that stage reads it.
        let (mut needs_p, mut p_outer, mut needs_ring) = (vec![false; self.nodes.len()], vec![false; self.nodes.len()], vec![false; self.nodes.len()]);
        for i in (0..self.nodes.len()).filter(|&i| live[i]) {
            for (x, off) in ring_reads(&codes[i], &by_name) {
                match age(self.nodes[i].lag, self.nodes[x].lag, off) {
                    Some(0) => {}
                    Some(1) => {
                        needs_p[x] = true;
                        p_outer[x] |= self.nodes[i].lag != self.nodes[x].lag;
                    }
                    _ => needs_ring[x] = true,
                }
            }
        }
        let rings = needs_ring.iter().any(|r| *r);
        // No mask holds the file's bits (`lv`) where each block is the file's or the padding (no stage behind, the
        // source padded) and no output holds at the padding's byte, whatever the masks carried hold: a bit past the
        // end reaches no byte before it (shifts, toggles and carries go up), and no block follows the last. The
        // `prefix` is then skipped as simdjson skips a byte order mark: the blocks start after it.
        let bare = most == 0 && self.index.is_some() && self.outputs.iter().all(|e| false_at(e, b' ', self.x.stmts));
        // An end test of a toggle whose mask holds at no padding byte: its carry out of the last block is its value at
        // the file's last byte (simdjson's `finish`, `prev_in_string != 0`).
        let carried = |i: usize| bare && self.toggles.get(&i).is_some_and(|op| false_at(op, b' ', self.x.stmts));
        let mut outer: Vec<bool> = (0..self.nodes.len()).map(|i| needs_p[i] || (most == 0 && !carried(i) && self.end_sinks.iter().any(|(_, s)| *s == i))).collect();
        for i in (0..self.nodes.len()).filter(|&i| live[i]) {
            for (x, off) in ring_reads(&codes[i], &by_name) {
                if self.nodes[i].lag != self.nodes[x].lag && age(self.nodes[i].lag, self.nodes[x].lag, off).is_some() {
                    outer[x] = true;
                }
            }
        }
        let ring = (most as usize + 2).next_power_of_two();
        if most == 0 && self.index.is_some() {
            // simdjson's `bit_indexer::write`: four, then two at a time while the count goes past them, each test in
            // the one before, to 24, then one at a time.
            let mut stepped = String::new();
            for i in (4..24).step_by(2).rev() {
                let inner = std::mem::take(&mut stepped);
                stepped = format!("one(*count + {i});\none(*count + {});\n{}", i + 1, if inner.is_empty() { String::new() } else { format!("if {} < cnt {{\n{}}}\n", i + 2, indent(&inner, "    ")) });
            }
            let _ = write!(out, "/// Block bits `bits` from `base` as indexes at `si[*count..]` (simdjson's `bit_indexer::write`).\n///\n/// # Safety\n/// `si` has room for `*count` and 64 more.\n#[inline(always)]\nunsafe fn write_indexes(si: *mut u32, count: &mut usize, base: u32, mut bits: u64) {{\n    if bits == 0 {{\n        return;\n    }}\n    let cnt = bits.count_ones() as usize;\n    // SAFETY: the caller's: each write within `*count + 64`.\n    let mut one = |k: usize| unsafe {{\n        *si.add(k) = base.wrapping_add(bits.trailing_zeros());\n        bits &= bits.wrapping_sub(1);\n    }};\n    for k in 0..4 {{\n        one(*count + k);\n    }}\n    if 4 < cnt {{\n{}    }}\n    if 24 < cnt {{\n        for k in 24..cnt {{\n            one(*count + k);\n        }}\n    }}\n    *count += cnt;\n}}\n\n", indent(&stepped, "        "));
        }
        let off = |q: &str| if bare && self.prefix.is_some() { format!("off + 64 * {q}") } else { format!("64 * {q}") };
        let indexes = std::mem::take(&mut out);
        let _ = writeln!(
            out,
            "/// Stage 1: one pass over the blocks, 64 bytes a step, as the lean lexer's `Blocks::of`: the classes of block `t`{}, each mask a local of its block{}.\n#[inline(always)]\nunsafe fn stage1({}) -> Stage1 {{\n{}    let nw = n.div_ceil(64);",
            if most > 0 { ", each mask of block `t - lag` (a `next` reads the block after its operand's)" } else { "" },
            if rings { format!(", the block before's where it is read, its last {ring} words in a ring where older ones are") } else { " and the block before's where it is read".to_owned() },
            if self.index.is_some() { "src: &[u8], n: usize" } else { "src: &[u8]" },
            if self.index.is_some() { "" } else { "    let n = src.len();\n" }
        );
        if bare && let Some(b) = &self.prefix {
            let bytes = b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", ");
            out.truncate(out.len() - "    let nw = n.div_ceil(64);\n".len());
            let _ = writeln!(out, "    // `prefix`: a file that starts with these bytes is read from after them, its blocks from there (as simdjson\n    // reads past a byte order mark).\n    let off = if src.starts_with(&[{bytes}]) {{ {} }} else {{ 0 }};\n    let nw = (n - off).div_ceil(64);", b.len());
        }
        let header = std::mem::take(&mut out);
        if rings {
            let _ = writeln!(out, "    const RING: usize = {ring};");
        }
        if self.index.is_some() {
            // Room for a record a byte, and the slack of a block's unconditional writes.
            out.push_str("    let mut starts: Vec<u32> = Vec::with_capacity(n + 64 + 3);\n    let si = starts.as_mut_ptr();\n    let mut count = 0usize;\n");
        }
        for (i, n) in self.nodes.iter().enumerate().filter(|(i, _)| live[*i]) {
            if outer[i] {
                let _ = writeln!(out, "    let mut v_{} = 0u64;", n.name);
            }
            if p_outer[i] {
                let _ = writeln!(out, "    let mut p_{} = 0u64;", n.name);
            }
            if needs_ring[i] {
                let _ = writeln!(out, "    let mut r_{} = [0u64; RING];", n.name);
            }
            if n.carry {
                let _ = writeln!(out, "    let mut c_{} = 0u64;", n.name);
            }
        }
        if most > 0 {
            for (_, id) in &self.end_sinks {
                let _ = writeln!(out, "    let mut e_{} = 0u64;", self.nodes[*id].name);
            }
        }
        for n in &kept {
            let _ = writeln!(out, "    let mut {} = vec![0u64; nw];", n.name);
        }
        for a in self.nodes.iter().flat_map(|n| &n.also) {
            let _ = writeln!(out, "    let mut {a} = vec![0u64; nw];");
        }
        if self.lookup.is_some() {
            out.push_str("    // The byte-pair errors' check, simdjson's `utf8_checker`: the block before, the errors, and whether the block before left\n    // a sequence open.\n    let mut prev_input = s::splat(0);\n    let mut error = s::splat(0);\n    let mut prev_incomplete = s::splat(0);\n    let max_value = s::load(&MAX_VALUE);\n");
        }
        // The file's bits of each block (`lv`), once a block: a stage behind takes the block before's.
        if let Some(b) = &self.prefix
            && !bare
        {
            let bytes = b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", ");
            let _ = writeln!(out, "    // `prefix`: a file that starts with these bytes is read from after them.\n    let prefix = src.starts_with(&[{bytes}]);");
        }
        let lv_of = |q: &str, past: bool| {
            let mut c = if past { format!("if 64 * {q} + 64 <= n {{ !0u64 }} else if {q} < nw {{ (1u64 << (n % 64)) - 1 }} else {{ 0 }}") } else { format!("if 64 * {q} + 64 <= n {{ !0u64 }} else {{ (1u64 << (n % 64)) - 1 }}") };
            if let Some(b) = &self.prefix {
                c = format!("{{\n    let lv = {c};\n    if {q} == 0 && prefix {{ lv & !((1u64 << {}) - 1) }} else {{ lv }}\n}}", b.len());
            }
            c
        };
        if most > 0 {
            out.push_str("    let mut lv_1 = 0u64;\n");
        }
        if !self.sinks.is_empty() {
            out.push_str("    // The errors' bits in the blocks so far, ORed.\n    let mut errors = 0u64;\n");
        }
        if most == 0 && self.index.is_some() {
            out.push_str("    // The block before's records, written at the next block (simdjson's `prev_structurals`).\n    let mut prev_structurals = 0u64;\n");
        }
        let decls = std::mem::take(&mut out);
        let steps = if most == 0 { "nw".to_owned() } else { format!("nw + {most}") };
        if !bare {
            let _ = writeln!(out, "        // The block's bits inside the file (none past its end).\n        let lv_0 = {};", indent(&lv_of("t", most > 0), "        ").trim());
        }
        for lag in 0..=most {
            let ids: Vec<usize> = (0..self.nodes.len()).filter(|&i| live[i] && self.nodes[i].lag == lag).collect();
            if ids.is_empty() {
                continue;
            }
            let _ = writeln!(out, "        // {} behind the classes.", if lag == 0 { "The classes, and the masks no blocks".to_owned() } else { format!("The masks {lag} block{}", if lag == 1 { "" } else { "s" }) });
            // With no stage behind, every block is the file's: no guard.
            let (guard, lv) = match lag {
                0 if most == 0 => ("{\n            let q = t;".to_owned(), "lv_0".to_owned()),
                0 => ("if t <= nw {\n            let q = t;".to_owned(), "lv_0".to_owned()),
                1 => ("if t >= 1 && t - 1 <= nw {\n            let q = t - 1;".to_owned(), "lv_1".to_owned()),
                _ => (format!("if t >= {lag} && t - {lag} <= nw {{\n            let q = t - {lag};"), lv_of("q", true)),
            };
            let _ = writeln!(out, "        {guard}");
            if !bare {
                let _ = writeln!(out, "            let lv = {lv};");
            }
            if lag == 0 {
                if padded {
                    // The source padded: each block of the file loaded where it is (`PADDING` past its end).
                    if most == 0 {
                        let _ = writeln!(out, "            let b: &[u8; 64] = src[{0}..{0} + 64].try_into().expect(\"a padded block\");\n            let v = s::load(b);", off("q"));
                    } else {
                        let _ = writeln!(out, "            const NONE: [u8; 64] = [0u8; 64];\n            let b: &[u8; 64] = if q < nw {{ src[64 * q..64 * q + 64].try_into().expect(\"a padded block\") }} else {{ &NONE }};\n            let v = s::load(b);");
                    }
                } else {
                    let _ = writeln!(out, "            let b = if q < nw {{ block(src, q) }} else {{ [0u8; 64] }};\n            let v = s::load(&b);");
                }
                for p in 0..pairs.len() {
                    let _ = writeln!(out, "            let c{p} = s::classify(v, &LO_{p}, &HI_{p});");
                }
                if let Some(l) = &self.lookup {
                    out.push_str(&lookup_code(l));
                }
            }
            for i in ids {
                let n = &self.nodes[i];
                let code = local_reads(&codes[i], &by_name, &self.nodes, n.lag).replace(" & lv & lv", " & lv");
                let code = if bare { without_lv(&code) } else { code };
                let code = indent(&code, "            ");
                let code = code.trim();
                let unsafe_ = code.to_owned();
                // The block's word: a local of the block's code, or of the pass where it is read past it.
                let w = format!("v_{}", n.name);
                if needs_p[i] {
                    let _ = writeln!(out, "            {}p_{1} = v_{1};", if p_outer[i] { "" } else { "let " }, n.name);
                }
                let _ = writeln!(out, "            // {}\n            {}{w} = {unsafe_};", n.what, if outer[i] { "" } else { "let " });
                if needs_ring[i] {
                    let _ = writeln!(out, "            r_{}[q % RING] = {w};", n.name);
                }
                let stores: Vec<String> = n.kept.then(|| n.name.clone()).into_iter().chain(n.also.iter().cloned()).map(|v| format!("{v}[q] = {w};")).collect();
                if !stores.is_empty() {
                    let _ = writeln!(out, "            if q < nw {{\n                {}\n            }}", stores.join("\n                "));
                }
                // An error's bits, ORed into one word, tested after the pass (`index`'s `unescaped_chars_error`).
                for (why, _) in self.sinks.iter().filter(|(_, s)| *s == i) {
                    if most == 0 {
                        let _ = writeln!(out, "            // {why}\n            errors |= {w};");
                    } else {
                        let _ = writeln!(out, "            // {why}\n            if q < nw {{\n                errors |= {w};\n            }}");
                    }
                }
                if self.index == Some(i) {
                    // simdjson's `bit_indexer::write`: four indexes, four more where there are, then one at a time; each
                    // write past the count is written over by the next block's, or past the end.
                    let write = "let (base, cnt, mut bits) = ({B}, {W}.count_ones() as usize, {W});\n// SAFETY: `count + cnt` is at most `n`; the room is `n + 64 + 3`.\nunsafe {\n    for k in 0..4 {\n        *si.add(count + k) = base + bits.trailing_zeros();\n        bits &= bits.wrapping_sub(1);\n    }\n    if cnt > 4 {\n        for k in 4..8 {\n            *si.add(count + k) = base + bits.trailing_zeros();\n            bits &= bits.wrapping_sub(1);\n        }\n    }\n    let mut k = 8;\n    while k < cnt {\n        *si.add(count + k) = base + bits.trailing_zeros();\n        bits &= bits.wrapping_sub(1);\n        k += 1;\n    }\n}\ncount += cnt;\n";
                    let write = write.replace("{W}", &w).replace("{B}", &if bare && self.prefix.is_some() { "(off + 64 * q) as u32".to_owned() } else { "64 * q as u32".to_owned() });
                    let write = write.as_str();
                    if most == 0 {
                        // As `index`: the block before's records written at this block (`indexer.write(idx - 64,
                        // prev_structurals)`), the last block's after the pass, through one `write`.
                        let base = if bare && self.prefix.is_some() { "((off + 64 * q) as u32).wrapping_sub(64)" } else { "(64 * q as u32).wrapping_sub(64)" };
                        let _ = writeln!(out, "            // The block before's records (simdjson's `indexer.write(idx - 64, prev_structurals)`).\n            unsafe {{ write_indexes(si, &mut count, {base}, prev_structurals) }};\n            prev_structurals = {w};");
                    } else {
                        out.push_str("            // The records: the block's bits as indexes (simdjson's `bit_indexer::write`).\n");
                        let _ = write!(out, "            if q < nw {{\n{}            }}\n", indent(write, "                "));
                    }
                }
                // An end test's mask, its file's last block's word (the pass ends at it with no stage behind).
                if most > 0 && self.end_sinks.iter().any(|(_, s)| *s == i) {
                    let _ = writeln!(out, "            if q + 1 == nw {{\n                e_{} = {w};\n            }}", n.name);
                }
            }
            out.push_str("        }\n");
        }
        if most > 0 {
            out.push_str("        lv_1 = lv_0;\n");
        }
        let body = std::mem::take(&mut out);
        if most == 0 && self.index.is_some() {
            let base = if bare && self.prefix.is_some() { "((off + 64 * nw) as u32).wrapping_sub(64)" } else { "(64 * nw as u32).wrapping_sub(64)" };
            let _ = writeln!(out, "    // The last block's records (simdjson's `finish`).\n    unsafe {{ write_indexes(si, &mut count, {base}, prev_structurals) }};");
        }
        if !self.sinks.is_empty() {
            out.push_str("    // The errors, once.\n    refused |= errors != 0;\n");
        }
        // The tests at the file's last byte, once.
        for (why, id) in &self.end_sinks {
            let word = if most == 0 { format!("v_{}", self.nodes[*id].name) } else { format!("e_{}", self.nodes[*id].name) };
            if carried(*id) {
                let _ = writeln!(out, "    // {why}: the toggle carried out of the file's last block, once (simdjson's `finish`).\n    refused |= c_{} != 0;", self.nodes[*id].name);
                continue;
            }
            if bare && self.prefix.is_some() {
                let _ = writeln!(out, "    // {why}: at the file's last byte, once (its block's word, the pass's last).\n    refused |= n > off && {word} >> ((n - 1 - off) % 64) & 1 != 0;");
                continue;
            }
            let inside = match &self.prefix {
                Some(b) => format!(" && !(prefix && n <= {})", b.len()),
                None => String::new(),
            };
            let _ = writeln!(out, "    // {why}: at the file's last byte, once (its block's word, the pass's last).\n    refused |= n > 0{inside} && {word} >> ((n - 1) % 64) & 1 != 0;");
        }
        if self.lookup.is_some() {
            // The block past the file's end is zeros: an ASCII block, so the same test as there.
            out.push_str("    // The byte-pair errors (simdjson's `errors()`), and a sequence the file's last block leaves open (`check_eof`).\n    refused |= s::nonzero(s::or(error, prev_incomplete)) != 0;\n");
        }
        if self.index.is_some() {
            // simdjson's: the index ends in `n`, `n` and 0, so that stage 2 reads past its last record unchecked.
            out.push_str("    // SAFETY: `count` records written, and room for three more.\n    unsafe {\n        *si.add(count) = n as u32;\n        *si.add(count + 1) = n as u32;\n        *si.add(count + 2) = 0;\n        starts.set_len(count + 3);\n    }\n");
        }
        let finals = std::mem::take(&mut out);
        out.push_str("    Stage1 {\n");
        for n in &kept {
            let _ = writeln!(out, "        {},", n.name);
        }
        for a in self.nodes.iter().flat_map(|n| &n.also) {
            let _ = writeln!(out, "        {a},");
        }
        if self.index.is_some() {
            out.push_str("        starts,\n        count,\n");
        }
        let _ = write!(out, "        refused,\n    }}\n}}\n\nrerail_simd8::kernel! {{\n    fn stage1_best({}) -> Stage1 = stage1, on stage1_on;\n}}\n\n", if self.index.is_some() { "src: &[u8], n: usize" } else { "src: &[u8]" });
        Stage1Text { tables, record, indexes, header, decls, steps, most, body, finals, ret: out }
    }

    /// Stage 1 from the middle of a file (the design page "Lexing From the Middle"), in two passes over chunks of blocks,
    /// each chunk on its own (`lex_chunked`):
    ///
    /// 1. `stage1_sum`: a chunk's end and its counts (records, each type's, newlines) from every entry state at once
    ///    (`LANES`, each value of the carries): stage 1's superposition. A line no carry reaches is the bytes' alone and
    ///    runs once a block; a line a carry reaches runs once a lane. A lane whose carries are an earlier lane's at a
    ///    block's end stops: from there it is that lane. Their prefix sum (`sum_merge`) gives each chunk its one entry
    ///    and its first places.
    /// 2. `stage1_from`: from each chunk's entry, the chunk's records, as `stage1`'s, written at their places.
    ///
    /// Empty where stage 1 is not of the shape this writes (a stage behind the classes, a mask kept, a state of more
    /// than the carries).
    fn stage1_lanes(&self) -> String {
        let (live, pairs, codes) = self.stage1_codes();
        let most = self.nodes.iter().zip(&live).filter(|(_, l)| **l).map(|(n, _)| n.lag).max().unwrap_or(0);
        let Some(index) = self.index else { return String::new() };
        // Pass 2 writes each type's records too: their masks live in it, with their operands.
        let was = live.clone();
        let mut live = live;
        // (Each holds at no padding byte, as the records: a block past the end writes none.)
        if !self.types.iter().all(|(_, _, e)| false_at(e, b' ', self.x.stmts)) {
            return String::new();
        }
        for &(_, t, _) in &self.types {
            live[t] = true;
        }
        for i in (0..self.nodes.len()).rev() {
            if live[i] {
                let code = &self.nodes[i].code;
                for (l, m) in live[..i].iter_mut().zip(&self.nodes) {
                    if code.contains(&format!("r_{}[", m.name)) {
                        *l = true;
                    }
                }
            }
        }
        // (A class stage 1 does not write has no code in its tables.)
        if self.nodes.iter().enumerate().any(|(i, n)| live[i] && !was[i] && n.class.is_some()) {
            return String::new();
        }
        if most != 0 || self.nodes.iter().any(|n| n.kept || !n.also.is_empty()) {
            return String::new();
        }
        if !self.outputs.iter().all(|e| false_at(e, b' ', self.x.stmts)) {
            return String::new();
        }
        let by_name: HashMap<&str, usize> = self.nodes.iter().enumerate().map(|(i, n)| (n.name.as_str(), i)).collect();
        // The lines a carry reaches, in order, and the words read at the next block.
        let mut lane = vec![false; self.nodes.len()];
        let mut needs_p = vec![false; self.nodes.len()];
        for i in (0..self.nodes.len()).filter(|&i| live[i]) {
            let reads = ring_reads(&codes[i], &by_name);
            for &(x, off) in &reads {
                if age(0, 0, off) == Some(1) {
                    needs_p[x] = true;
                }
            }
            lane[i] = self.nodes[i].carry || reads.iter().any(|(x, _)| lane[*x]);
        }
        let carried = |i: usize| self.toggles.get(&i).is_some_and(|op| false_at(op, b' ', self.x.stmts));
        // A lane's state is its carries alone: no word of a lane's line read at the next block, no test at the end
        // but a carry's.
        if (0..self.nodes.len()).any(|i| lane[i] && needs_p[i]) || self.end_sinks.iter().any(|(_, s)| lane[*s] && !carried(*s)) {
            return String::new();
        }
        let carries: Vec<&str> = (0..self.nodes.len()).filter(|&i| live[i] && self.nodes[i].carry).map(|i| self.nodes[i].name.as_str()).collect();
        if carries.is_empty() || carries.len() > 4 {
            return String::new();
        }
        // A lane's line in pass 1: each carry its lane's word.
        let lane_code = |code: &str| -> String {
            let mut out = String::new();
            let mut rest = code;
            while let Some(k) = rest.find("c_") {
                let before_ok = !rest[..k].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
                let tail = &rest[k + 2..];
                let len = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(tail.len());
                out.push_str(&rest[..k + 2 + len]);
                if before_ok && carries.contains(&&tail[..len]) {
                    out.push_str("[l]");
                }
                rest = &tail[len..];
            }
            out.push_str(rest);
            out
        };
        let line = |i: usize, lanes: bool, out: &mut String, pad: &str| {
            let n = &self.nodes[i];
            let code = without_lv(&local_reads(&codes[i], &by_name, &self.nodes, 0).replace(" & lv & lv", " & lv"));
            let code = if lanes && lane[i] { lane_code(&code) } else { code };
            let code = indent(&code, pad);
            let code = code.trim();
            let code = code.to_owned();
            let outer = needs_p[i] || (!lane[i] || !lanes) && self.end_sinks.iter().any(|(_, s)| *s == i && !carried(*s));
            if needs_p[i] {
                let _ = writeln!(out, "{pad}let p_{0} = v_{0};", n.name);
            }
            let _ = writeln!(out, "{pad}// {}\n{pad}{}v_{} = {code};", n.what, if outer { "" } else { "let " }, n.name);
        };
        let off = if self.prefix.is_some() { "off + 64 * q" } else { "64 * q" };
        let head = |out: &mut String| {
            if let Some(b) = &self.prefix {
                let bytes = b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", ");
                let _ = writeln!(out, "    let off = if src.starts_with(&[{bytes}]) {{ {} }} else {{ 0 }};\n    let nw = (n - off).div_ceil(64);", b.len());
            } else {
                out.push_str("    let nw = n.div_ceil(64);\n");
            }
            out.push_str("    let to = to.min(nw);\n");
            for (i, n) in self.nodes.iter().enumerate().filter(|(i, _)| live[*i]) {
                if needs_p[i] || !lane[i] && self.end_sinks.iter().any(|(_, s)| *s == i) {
                    let _ = writeln!(out, "    let mut v_{} = 0u64;", n.name);
                }
            }
        };
        let load = |out: &mut String| {
            out.push_str("    for q in from.saturating_sub(1)..to {\n        // The block before the chunk: the words of the bytes alone it leaves the chunk's first block.\n        let warm = q < from;\n");
            let _ = writeln!(out, "        let b: &[u8; 64] = src[{off}..{off} + 64].try_into().expect(\"a padded block\");\n        let v = s::load(b);");
            for p in 0..pairs.len() {
                let _ = writeln!(out, "        let c{p} = s::classify(v, &LO_{p}, &HI_{p});");
            }
        };
        let mut out = String::new();
        let fields: String = carries.iter().map(|c| format!("    pub {c}: u64,\n")).collect();
        // The long pass's reading of a lane (a chunk's entry): the bit of the carry that is a byte's escape
        // (`escaped(B)`), and of the one that is a region's inside (`toggle(Q)`), where one carry is each (else 0).
        let carry_of = |f: &str| -> u32 {
            let ks: Vec<usize> = (0..self.nodes.len())
                .filter(|&i| live[i] && self.nodes[i].carry)
                .enumerate()
                .filter(|(_, i)| matches!(&self.nodes[*i].expr, Some(Expr::Call(g, _)) if g == f))
                .map(|(k, _)| k)
                .collect();
            if let [k] = ks.as_slice() { 1 << k } else { 0 }
        };
        let _ = write!(
            out,
            "/// A lane's carries as the long pass reads a chunk's entry: the bit of its byte's escape (`escaped`), and of its\n/// region's inside (`toggle`); 0 where no one carry is it.\npub const LANE_ESCAPED: u32 = {};\npub const LANE_INSIDE: u32 = {};\n\n",
            carry_of("escaped"),
            carry_of("toggle")
        );
        let _ = write!(
            out,
            "/// A chunk's entry or end state: each carry stage 1 holds from block to block, 0 or 1.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Carries {{\n{fields}}}\n\n/// The lanes `stage1_sum` runs at once: one for each value of the carries.\npub const LANES: usize = {};\n\n/// Lane `l`'s entry: carry `k` is bit `k` of `l`.\npub fn lane_carries(l: usize) -> Carries {{\n    Carries {{\n{}    }}\n}}\n\n/// The lane whose entry is `c`.\npub fn lane_of(c: Carries) -> usize {{\n    {}\n}}\n\n",
            1usize << carries.len(),
            carries.iter().enumerate().map(|(k, c)| format!("        {c}: (l >> {k} & 1) as u64,\n")).collect::<String>(),
            carries.iter().enumerate().map(|(k, c)| format!("(c.{c} as usize) << {k}")).collect::<Vec<_>>().join(" | ")
        );
        // Pass 1: from every entry at once, its end and its counts (stage 1's superposition).
        let nt = self.types.len();
        let sk = nt + 2;
        let nl = 1usize << carries.len();
        let terms = self.x.terminators.map(|t| (t.last_bytes().iter().map(|b| format!("s::eq_mask(v, {b:#04x})")).collect::<Vec<_>>().join(" | "), ends_test(t)));
        let _ = writeln!(
            out,
            "/// Pass 1 over blocks `from..to`, from every entry at once (entry `l` is `lane_carries(l)`): each entry's end, and its\n/// records, each type's and its newlines counted at `cnt[l * SUM_K..]` (`stage1_from`'s counts from that entry). The\n/// block before is read for the words of the bytes alone it leaves the chunk; each block's lines of the bytes run once,\n/// its lines of the carries once a lane. A lane whose carries are an earlier lane's at a block's end stops there: its\n/// end is that lane's, and its counts that lane's past there plus its own before.\n#[inline(always)]\nunsafe fn stage1_sum(src: &[u8], n: usize, from: usize, to: usize, cnt: &mut [usize; {}]) -> [Carries; LANES] {{\n    const RUN: usize = {nl};\n    const K: usize = {sk};",
            nl * sk
        );
        head(&mut out);
        for c in &carries {
            let _ = writeln!(out, "    let mut c_{c} = [0u64; RUN];");
        }
        let _ = writeln!(
            out,
            "    for l in 0..RUN {{\n{}    }}\n    let mut met: [Option<usize>; RUN] = [None; RUN];\n    // Each lane's met lane's counts when it met it.\n    let mut at_met = [0usize; {}];\n    for x in 0..RUN * K {{\n        cnt[x] = 0;\n        at_met[x] = 0;\n    }}\n    let mut nl = 0usize;",
            carries.iter().enumerate().map(|(k, c)| format!("        c_{c}[l] = (l >> {k} & 1) as u64;\n")).collect::<String>(),
            nl * sk
        );
        load(&mut out);
        for i in (0..self.nodes.len()).filter(|&i| live[i] && !lane[i]) {
            line(i, true, &mut out, "        ");
        }
        out.push_str("        if warm {\n            continue;\n        }\n");
        if let Some((cand, keep)) = &terms {
            let _ = writeln!(out, "        // The line ends (decision 0612): each terminator's last byte, the bytes' alone.\n        let mut nlm = {cand};\n        while nlm != 0 {{\n            let o = {off} + nlm.trailing_zeros() as usize;\n            nlm &= nlm - 1;\n            if o < n{keep} {{\n                nl += 1;\n            }}\n        }}");
        }
        out.push_str("        for l in 0..RUN {\n            if met[l].is_some() {\n                continue;\n            }\n");
        for i in (0..self.nodes.len()).filter(|&i| live[i] && lane[i]) {
            line(i, true, &mut out, "            ");
        }
        let _ = writeln!(out, "            cnt[l * K] += v_{}.count_ones() as usize;", self.nodes[index].name);
        for (t, &(_, ti, _)) in self.types.iter().enumerate() {
            let _ = writeln!(out, "            cnt[l * K + {}] += v_{}.count_ones() as usize;", t + 1, self.nodes[ti].name);
        }
        let same: Vec<String> = carries.iter().map(|c| format!("c_{c}[j] == c_{c}[l]")).collect();
        let _ = writeln!(
            out,
            "        }}\n        // A lane whose carries are an earlier lane's: from here on it is that lane.\n        for l in 1..RUN {{\n            for j in 0..l {{\n                if met[l].is_none() && met[j].is_none() && {} {{\n                    met[l] = Some(j);\n                    for x in 0..K {{\n                        at_met[l * K + x] = cnt[j * K + x];\n                    }}\n                }}\n            }}\n        }}\n    }}\n    // A lane that met another: that lane's counts past the meeting, after its own (each met lane's before it).\n    for l in 1..RUN {{\n        for j in 0..l {{\n            if met[l] == Some(j) {{\n                for x in 0..K {{\n                    cnt[l * K + x] = cnt[l * K + x] + cnt[j * K + x] - at_met[l * K + x];\n                }}\n            }}\n        }}\n    }}\n    for l in 0..RUN {{\n        cnt[l * K + K - 1] = nl;\n    }}\n    core::array::from_fn(|l| {{\n        let mut k = l;\n        while let Some(j) = met[k] {{\n            k = j;\n        }}\n        Carries {{\n{}        }}\n    }})\n}}\n",
            same.join(" && "),
            carries.iter().map(|c| format!("            {c}: c_{c}[k],\n")).collect::<String>()
        );
        let _ = writeln!(out, "rerail_simd8::kernel! {{\n    pub fn stage1_sum_best(src: &[u8], n: usize, from: usize, to: usize, cnt: &mut [usize; {}]) -> [Carries; LANES] = stage1_sum, on stage1_sum_on;\n}}\n", nl * sk);
        // The chunks' sums as records, and their merge: the prefix sum that resolves the superposition.
        let _ = writeln!(
            out,
            "/// The counts a lane: the records, each type's, the newlines.\npub const SUM_K: usize = {sk};\n/// A chunk's sum as words (`stage1_sum`'s): each entry lane's end lane, then each lane's counts (`SUM_K`).\npub const SUM_W: usize = {};\n\npub type Rec = u32;\n\n/// The sum that is `a` then `b`: lane `l` ends at `b`'s end of `a`'s, its counts `a`'s and then `b`'s from there.\n///\n/// # Safety\n/// `out` has room for `SUM_W` words, apart from `a` and `b`.\npub unsafe fn sum_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {{\n    for l in 0..LANES {{\n        let m = a[l] as usize;\n        unsafe {{ *out.add(l) = b[m] }};\n        for x in 0..SUM_K {{\n            unsafe {{ *out.add(LANES + l * SUM_K + x) = a[LANES + l * SUM_K + x] + b[LANES + m * SUM_K + x] }};\n        }}\n    }}\n}}\n\n/// The sum of no blocks: each lane its own end, no counts.\n///\n/// # Safety\n/// `out` has room for `SUM_W` words.\npub unsafe fn sum_unit(out: *mut Rec) {{\n    for l in 0..LANES {{\n        unsafe {{ *out.add(l) = l as u32 }};\n        for x in 0..SUM_K {{\n            unsafe {{ *out.add(LANES + l * SUM_K + x) = 0 }};\n        }}\n    }}\n}}\n",
            nl * (1 + sk)
        );
        // Pass 2.
        let _ = writeln!(
            out,
            "/// The records' types: the grammar's tokens, each a mask of its starts (decision 0726).\npub const TYPES: usize = {nt};\npub const TYPE_NAMES: [&str; TYPES] = [{}];\n/// Each type's: whether its records bear tokens (the masks' shape's tokens are theirs alone, dense, in record order).\npub const BEARS: [bool; TYPES] = [{}];\n/// The masks' shape: a lane block's 16-bit words (its records', each type's, its newlines', its first record's, first\n/// newline's and first token's ranks in its chunk).\npub const SLOTS: usize = {};\n/// The size from which a record's token is long (`long N`, the grammar's or the compiler's): its next record more\n/// than this many bytes after it, or the file's end where none follows. A long token is walked in pieces, apart.\npub const LONG: u32 = {};\n",
            self.types.iter().map(|(k, _, _)| format!("{k:?}")).collect::<Vec<_>>().join(", "),
            self.bears.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", "),
            (nt + 5).next_multiple_of(2),
            ::bitlex::syntax::long_of(self.x.stmts)
        );
        out.push_str("/// Block bits `bits` from `base` as indexes at `si[*count..]`, one write a bit: no write past the chunk's records.\n///\n/// # Safety\n/// `si` has room for `*count` and the bits' count.\n#[inline(always)]\nunsafe fn write_exact(si: *mut u32, count: &mut usize, base: u32, mut bits: u64) {\n    while bits != 0 {\n        // SAFETY: the caller's.\n        unsafe { *si.add(*count) = base.wrapping_add(bits.trailing_zeros()) };\n        bits &= bits.wrapping_sub(1);\n        *count += 1;\n    }\n}\n\n/// Of block bits `all` (its records, the first numbered `first`), those of `mine` as their records' numbers at\n/// `ti[*count..]`.\n///\n/// # Safety\n/// `ti` has room for `*count` and the bits of `mine`.\n#[inline(always)]\nunsafe fn write_numbers(ti: *mut u32, count: &mut usize, first: usize, all: u64, mut mine: u64) {\n    while mine != 0 {\n        let below = all & ((1u64 << mine.trailing_zeros()) - 1);\n        // SAFETY: the caller's.\n        unsafe { *ti.add(*count) = (first + below.count_ones() as usize) as u32 };\n        mine &= mine.wrapping_sub(1);\n        *count += 1;\n    }\n}\n\n/// Of block bits `all` (its records, the first numbered `first`), those of `mine` (the records no type takes) given\n/// the token none at `tk[record]` (`<ukl/token.h>`'s word: the tag `NONE`, 13): the token pass writes every typed\n/// record's.\n///\n/// # Safety\n/// `tk` has room for the records' tokens.\n#[inline(always)]\nunsafe fn write_none(tk: *mut u32, first: usize, all: u64, mut mine: u64) {\n    while mine != 0 {\n        let r = first + (all & ((1u64 << mine.trailing_zeros()) - 1)).count_ones() as usize;\n        // SAFETY: the caller's.\n        unsafe { *tk.add(r) = 13 };\n        mine &= mine.wrapping_sub(1);\n    }\n}\n\n");
        out.push_str("/// Word `k` of `p` ORed with `v`: a device's atomic OR (each newline's bits its own, a word shared at a chunk's\n/// ends).\n///\n/// # Safety\n/// Word `k` of `p` is the line index's.\n#[inline(always)]\nunsafe fn or_word(p: *mut u32, k: usize, v: u32) {\n    // SAFETY: the caller's.\n    unsafe { core::sync::atomic::AtomicU32::from_ptr(p.add(k)).fetch_or(v, core::sync::atomic::Ordering::Relaxed) };\n}\n\n/// Newline `i` (its rank) at byte `o` into the line index's words at `lines` (decision 0612, `LineSink::words`): its\n/// high bit at `(o >> L) + i` past word `shape[1]`, its low `L` bits (`L` is `shape[0]`) at bit `i * L` past word\n/// `shape[2]`. Each bit its newline's alone, ORed in.\n///\n/// # Safety\n/// `lines` is the index's words, `i` and `o` a newline's rank and offset.\n#[inline(always)]\nunsafe fn put_line(lines: *mut u32, shape: [u32; 4], i: usize, o: usize) {\n    let l = shape[0] as usize;\n    let h = (o >> l) + i;\n    unsafe { or_word(lines, shape[1] as usize + h / 32, 1u32 << (h % 32)) };\n    if l > 0 {\n        let part = (o & ((1usize << l) - 1)) as u64;\n        let bit = i * l;\n        let w = shape[2] as usize + bit / 32;\n        let sh = bit % 32;\n        unsafe { or_word(lines, w, (part << sh) as u32) };\n        if sh + l > 32 {\n            unsafe { or_word(lines, w + 1, (part >> (32 - sh)) as u32) };\n        }\n    }\n}\n\n");
        out.push_str("/// Pass 2 over blocks `from..to`, from entry `e`, run twice (decision 0726): counting (`write` false), the chunk's\n/// records and each type's added to `at` (the records, then each type's); then writing, each record at its index in\n/// the file (`starts`, from `at[0]`) and each type's records' numbers at their index among the type's (`types[t]`,\n/// from `at[1 + t]`); and each newline (a line terminator's last byte, the tape's line index's: decision 0612) its\n/// rank among them (from `at[1 + TYPES]`), its bits put in the index's words at `lines` where `shape[3]`. Whether the chunk refuses, and its end.\n#[inline(always)]\nunsafe fn stage1_from(src: &[u8], n: usize, from: usize, to: usize, e: Carries, at: &mut [usize; TYPES + 2], starts: *mut u32, types: [*mut u32; TYPES], write: bool, lines: *mut u32, shape: [u32; 4]) -> (bool, Carries) {\n");
        head(&mut out);
        for c in &carries {
            let _ = writeln!(out, "    let mut c_{c} = e.{c};");
        }
        if self.lookup.is_some() {
            out.push_str("    let mut prev_input = s::splat(0);\n    let mut error = s::splat(0);\n    let mut prev_incomplete = s::splat(0);\n    let max_value = s::load(&MAX_VALUE);\n");
        }
        out.push_str("    let mut errors = 0u64;\n    let si = starts;\n    let mut count = at[0];\n    // The block before's records, written at the next block (simdjson's `prev_structurals`), and its types'.\n    let mut prev_structurals = 0u64;\n");
        for t in 0..nt {
            let _ = writeln!(out, "    let mut tc_{t} = at[{}];\n    let mut prev_type_{t} = 0u64;", t + 1);
        }
        let _ = writeln!(out, "    let mut nl = at[{}];", nt + 1);
        // The block before's records and its types', written (or counted) at the next block and after the last.
        let flush = |base: &str| -> String {
            let mut w = format!("        if write {{\n            let first = count;\n            unsafe {{ write_exact(si, &mut count, {base}, prev_structurals) }};\n");
            for t in 0..nt {
                let _ = writeln!(w, "            unsafe {{ write_numbers(types[{t}], &mut tc_{t}, first, prev_structurals, prev_type_{t}) }};");
            }
            w.push_str("        } else {\n            count += prev_structurals.count_ones() as usize;\n");
            for t in 0..nt {
                let _ = writeln!(w, "            tc_{t} += prev_type_{t}.count_ones() as usize;");
            }
            w.push_str("        }\n");
            w
        };
        // The block before the chunk, apart from the loop (as `stage1` has no such block): the words of the bytes alone it
        // leaves the chunk's first block, and the byte-pair check's.
        let block = |out: &mut String, pad: &str| {
            let _ = writeln!(out, "{pad}let b: &[u8; 64] = src[{off}..{off} + 64].try_into().expect(\"a padded block\");\n{pad}let v = s::load(b);");
            for p in 0..pairs.len() {
                let _ = writeln!(out, "{pad}let c{p} = s::classify(v, &LO_{p}, &HI_{p});");
            }
            if let Some(l) = &self.lookup {
                out.extend(lookup_code(l).lines().map(|x| format!("{pad}{}\n", x.strip_prefix("            ").unwrap_or(x))));
            }
        };
        out.push_str("    if from > 0 {\n        let q = from - 1;\n");
        block(&mut out, "        ");
        // Every line of the bytes alone, those the carried words are made of among them (the rest the compiler drops).
        for i in (0..self.nodes.len()).filter(|&i| live[i] && !lane[i]) {
            line(i, false, &mut out, "        ");
        }
        if self.lookup.is_some() {
            out.push_str("        error = s::splat(0);\n");
        }
        out.push_str("    }\n    for q in from..to {\n");
        block(&mut out, "        ");
        // The line terminators' last bytes in the block (`Terminators::last_bytes`), each kept where it ends one.
        if let Some(t) = self.x.terminators {
            let cand = t.last_bytes().iter().map(|b| format!("s::eq_mask(v, {b:#04x})")).collect::<Vec<_>>().join(" | ");
            let keep = ends_test(t);
            let _ = writeln!(out, "        // The line ends (decision 0612): each terminator's last byte, its rank, and its bits in the index where `shape[3]`.\n        let mut nlm = {cand};\n        while nlm != 0 {{\n            let o = off + 64 * q + nlm.trailing_zeros() as usize;\n            nlm &= nlm - 1;\n            if o < n{keep} {{\n                if write && shape[3] != 0 {{\n                    unsafe {{ put_line(lines, shape, nl, o) }};\n                }}\n                nl += 1;\n            }}\n        }}");
        }
        // The lines in `stage1`'s order, each record and error where `stage1` has it.
        for i in (0..self.nodes.len()).filter(|&i| live[i]) {
            line(i, false, &mut out, "        ");
            let w = format!("v_{}", self.nodes[i].name);
            for (why, _) in self.sinks.iter().filter(|(_, s)| *s == i) {
                let _ = writeln!(out, "        // {why}\n        errors |= {w};");
            }
        }
        let base = format!("(({off}) as u32).wrapping_sub(64)");
        let _ = write!(out, "        // The block before's records (simdjson's `indexer.write(idx - 64, prev_structurals)`), and its types'.\n{}        prev_structurals = v_{};\n", flush(&base), self.nodes[index].name);
        for (t, &(_, ti, _)) in self.types.iter().enumerate() {
            let _ = writeln!(out, "        prev_type_{t} = v_{};", self.nodes[ti].name);
        }
        let _ = write!(out, "    }}\n    // The last block's records.\n    let q = to;\n    {{\n{}    }}\n    at[0] = count;\n", flush(&base));
        for t in 0..nt {
            let _ = writeln!(out, "    at[{}] = tc_{t};", t + 1);
        }
        let _ = writeln!(out, "    at[{}] = nl;", nt + 1);
        out.push_str("    let mut refused = errors != 0;\n");
        for (why, id) in &self.end_sinks {
            let name = &self.nodes[*id].name;
            if carried(*id) {
                let _ = writeln!(out, "    // {why}: the carry out of the file's last block.\n    refused |= to == nw && c_{name} != 0;");
            } else {
                let o = if self.prefix.is_some() { "off" } else { "0" };
                let _ = writeln!(out, "    // {why}: at the file's last byte.\n    refused |= to == nw && n > {o} && v_{name} >> ((n - 1 - {o}) % 64) & 1 != 0;");
            }
        }
        if self.lookup.is_some() {
            out.push_str("    // The byte-pair errors, and at the file's end a sequence left open.\n    refused |= s::nonzero(error) != 0 || to == nw && s::nonzero(prev_incomplete) != 0;\n");
        }
        let _ = writeln!(
            out,
            "    (refused, Carries {{\n{}    }})\n}}\n\nrerail_simd8::kernel! {{\n    pub fn stage1_from_best(src: &[u8], n: usize, from: usize, to: usize, e: Carries, at: &mut [usize; TYPES + 2], starts: *mut u32, types: [*mut u32; TYPES], write: bool, lines: *mut u32, shape: [u32; 4]) -> (bool, Carries) = stage1_from, on stage1_from_on;\n}}\n",
            carries.iter().map(|c| format!("        {c}: c_{c},\n")).collect::<String>()
        );
        // The passes as a warp's (`rerail_simd8::warp`, `<ukl/warp.h>`): a block a lane, the warp's width of blocks a
        // step. A line of the bytes alone reads the block before's words from the lane before (`w::up`, lane 0 the step
        // before's last lane's); a carry's in at each lane is the lanes' outs from an in of 0 and of 1 composed
        // (`w::ballot`, `w::carry_pick`), the step's out the in after its last lane; the records, each type's and the newlines each lane's at its
        // place among the lanes' (`w::exclusive_sum`). With one lane (the CPU's) each is `stage1_sum`'s and
        // `stage1_from`'s.
        let word = |code: &str, from: &str, to: &str| -> String {
            let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let mut out = String::new();
            let mut last = 0;
            for (i, _) in code.match_indices(from) {
                let end = i + from.len();
                if i < last || code[..i].chars().next_back().is_some_and(ident) || code[end..].chars().next().is_some_and(ident) {
                    continue;
                }
                out.push_str(&code[last..i]);
                out.push_str(to);
                last = end;
            }
            out.push_str(&code[last..]);
            out
        };
        // A mask's code in the lane's word (`Node::wide`; a class's is its tables', the same at every width).
        let wcode = |i: usize| -> String {
            let code = if self.nodes[i].class.is_some() { &codes[i] } else { &self.nodes[i].wide };
            without_lv(&local_reads(code, &by_name, &self.nodes, 0).replace(" & lv & lv", " & lv"))
        };
        // Line `i` at a step: its carry's in from the lanes' outs (`chunk` the step's in, written back its out), or the
        // words the next lane reads of it.
        // A carried line whose reads are of the bytes alone (no carry's but its own): its outs from an in of 0 and of
        // 1 are every entry lane's, made once a step.
        let shared = |i: usize| self.nodes[i].carry && ring_reads(&codes[i], &by_name).iter().all(|&(x, _)| x == i || !lane[x]);
        let wouts = |i: usize, out: &mut String, pad: &str| {
            let n = &self.nodes[i];
            let code = wcode(i);
            let c = format!("c_{}", n.name);
            let at = |k: &str| indent(&word(&code, &c, &format!("{k}_{}", n.name)), pad);
            let _ = writeln!(
                out,
                "{pad}// {}: its outs from an in of 0 and of 1, and the lanes' as ballots.\n{pad}let mut w0_{0} = 0 as M;\n{pad}let f0_{0} = {1};\n{pad}let mut w1_{0} = 1 as M;\n{pad}let f1_{0} = {2};\n{pad}let b0_{0} = w::ballot(w0_{0});\n{pad}let b1_{0} = w::ballot(w1_{0});",
                n.name,
                at("w0").trim(),
                at("w1").trim(),
            );
        };
        let wline = |i: usize, chunk: &str, out: &mut String, pad: &str, hoisted: bool| {
            let n = &self.nodes[i];
            let code = wcode(i);
            let _ = writeln!(out, "{pad}// {}", n.what);
            if n.carry && live[i] {
                // Its outs from an in of 0 and of 1 (`f0_`, `f1_`, `b0_`, `b1_`), here unless the entry lanes share
                // them; each lane's in from the lanes' outs, and the step's out (the in after its last lane), from the
                // two ballots alone; its word the one of its two its in picks.
                if !(hoisted && shared(i)) {
                    wouts(i, out, pad);
                }
                let _ = writeln!(
                    out,
                    "{pad}let wl_{0} = w::carry_pick(b0_{0}, b1_{0}, {chunk}, lane);\n{pad}{chunk} = w::carry_pick(b0_{0}, b1_{0}, {chunk}, last + 1);\n{pad}let v_{0} = if wl_{0} != 0 {{ f1_{0} }} else {{ f0_{0} }};",
                    n.name
                );
            } else {
                let _ = writeln!(out, "{pad}let v_{} = {};", n.name, indent(&code, pad).trim());
            }
            if needs_p[i] {
                let _ = writeln!(out, "{pad}let p_{0} = w::up(v_{0}, last_{0}, lane);\n{pad}last_{0} = w::at(v_{0}, last);", n.name);
            }
        };
        let wload = |out: &mut String, pad: &str, q: &str| {
            let o = if self.prefix.is_some() { format!("off + BYTES * {q}") } else { format!("BYTES * {q}") };
            let _ = writeln!(out, "{pad}let b: &[u8; BYTES] = src[{o}..{o} + BYTES].try_into().expect(\"a padded block\");\n{pad}let v = s::load(b);");
            for p in 0..pairs.len() {
                let _ = writeln!(out, "{pad}let c{p} = s::classify(v, &LO_{p}, &HI_{p});");
            }
        };
        let base_of = if self.prefix.is_some() { "off + BYTES * qb" } else { "BYTES * qb" };
        // The block before the chunk, every lane's the same: the words of the bytes alone it leaves the first lane.
        let warm = |out: &mut String, keep: &dyn Fn(usize) -> bool| {
            wload(out, "        ", "q");
            for i in (0..self.nodes.len()).filter(|&i| live[i] && !lane[i] && keep(i)) {
                let n = &self.nodes[i];
                if needs_p[i] {
                    let _ = writeln!(out, "        let p_{0} = last_{0};", n.name);
                }
                let _ = writeln!(out, "        // {}\n        let v_{} = {};", n.what, n.name, indent(&wcode(i), "        ").trim());
                if needs_p[i] {
                    let _ = writeln!(out, "        last_{0} = v_{0};", n.name);
                }
            }
        };
        let step = "    let width = w::width();\n    let mut q0 = from;\n    while q0 < to {\n        // This lane's block (a lane past the chunk reads its last, and counts and writes nothing), and the step's last\n        // lane in the chunk.\n        let q = q0 + lane;\n        let live = q < to;\n        let lm = if live { !(0 as M) } else { 0 as M };\n        let qb = if live { q } else { to - 1 };\n        let last = (to - 1 - q0).min(width - 1);\n";
        let lasts: String = (0..self.nodes.len()).filter(|&i| live[i] && needs_p[i]).map(|i| format!("    let mut last_{} = 0 as M;\n", self.nodes[i].name)).collect();
        // The lane's blocks: `BYTES` each; the chunk's ends, `from` and `to`, are 64-byte blocks (every width's).
        let off_line = match &self.prefix {
            Some(b) => format!("    let off = if src.starts_with(&[{}]) {{ {} }} else {{ 0 }};\n    let nw = (n - off).div_ceil(BYTES);\n", b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", "), b.len()),
            None => "    let nw = n.div_ceil(BYTES);\n".to_owned(),
        } + "    let from = from * (64 / BYTES);\n";
        let newlines = |out: &mut String| {
            if let Some((cand, keep)) = &terms {
                let o = if self.prefix.is_some() { "off + BYTES * qb" } else { "BYTES * qb" };
                let _ = writeln!(out, "        // The line ends (decision 0612): each terminator's last byte, the lane's.\n        let mut nlm = ({cand}) & lm;\n        let mut kept = 0 as M;\n        while nlm != 0 {{\n            let i = nlm.trailing_zeros();\n            let o = {o} + i as usize;\n            nlm &= nlm - 1;\n            if o < n{keep} {{\n                kept |= (1 as M) << i;\n            }}\n        }}");
            }
        };
        // The passes once, as a macro's items: each width's module (`w16`, `w32`, `w64`) has them in its lane's word
        // and block (`M`, `BYTES`, `s` its `rerail_simd8::lane16` and the like).
        out.push_str("/// Tier 1's warp passes, in a lane's word `M` and its block of `BYTES` bytes (`s`): each width's module's.\nmacro_rules! warp_passes {\n    () => {\n");
        // The lines a carry reads, itself among them, transitively: the carries' pass's lines alone.
        let mut cneed = vec![false; self.nodes.len()];
        for i in (0..self.nodes.len()).rev() {
            if live[i] && (self.nodes[i].carry || cneed[i]) {
                cneed[i] = true;
                for (x, _) in ring_reads(&codes[i], &by_name) {
                    cneed[x] = true;
                }
            }
        }
        // Pass 0: the carries alone, from every entry lane: each lane's end lane, the chunk's map of its entry lanes.
        let clasts: String = (0..self.nodes.len()).filter(|&i| live[i] && needs_p[i] && cneed[i]).map(|i| format!("    let mut last_{} = 0 as M;\n", self.nodes[i].name)).collect();
        let _ = writeln!(
            out,
            "/// `stage1_sum`'s carries alone, as a warp's, lane `lane` of it: each entry lane's end lane, no count made.\n///\n/// # Safety\n/// Every lane of the warp runs it, with the same arguments but `lane`.\n#[inline(always)]\npub unsafe fn stage1_carry_w(src: &[u8], n: usize, from: usize, to: usize, lane: usize) -> [Carries; LANES] {{\n    const RUN: usize = {nl};\n{off_line}    let to = (to * (64 / BYTES)).min(nw);\n{clasts}"
        );
        for c in &carries {
            let _ = writeln!(out, "    let mut c_{c} = [0 as M; RUN];");
        }
        let _ = writeln!(
            out,
            "    for l in 0..RUN {{\n{}    }}\n    let mut met: [Option<usize>; RUN] = [None; RUN];\n    if from > 0 && from - 1 < to {{\n        let q = from - 1;",
            carries.iter().enumerate().map(|(k, c)| format!("        c_{c}[l] = (l >> {k} & 1) as M;\n")).collect::<String>(),
        );
        warm(&mut out, &|i| cneed[i]);
        out.push_str("    }\n");
        out.push_str(step);
        wload(&mut out, "        ", "qb");
        for i in (0..self.nodes.len()).filter(|&i| live[i] && !lane[i] && cneed[i]) {
            wline(i, "", &mut out, "        ", false);
        }
        for i in (0..self.nodes.len()).filter(|&i| live[i] && lane[i] && cneed[i] && shared(i)) {
            wouts(i, &mut out, "        ");
        }
        for l in 0..nl {
            let _ = writeln!(out, "        {{\n            let l = {l};\n            if met[l].is_none() {{");
            for i in (0..self.nodes.len()).filter(|&i| live[i] && lane[i] && cneed[i]) {
                let chunk = format!("c_{}[l]", self.nodes[i].name);
                wline(i, &chunk, &mut out, "                ", true);
            }
            out.push_str("            }\n        }\n");
        }
        let _ = writeln!(
            out,
            "        // A lane whose carries are an earlier lane's at the step's end: from here on it is that lane.\n        for l in 1..RUN {{\n            for j in 0..l {{\n                if met[l].is_none() && met[j].is_none() && {} {{\n                    met[l] = Some(j);\n                }}\n            }}\n        }}\n        q0 += width;\n    }}\n    // A met lane's ends its root's (the lane it met already its root's).\n    for l in 1..RUN {{\n        for j in 0..l {{\n            if met[l] == Some(j) {{\n{}            }}\n        }}\n    }}\n    core::array::from_fn(|l| {{\n        Carries {{\n{}        }}\n    }})\n}}\n",
            same.join(" && "),
            carries.iter().map(|c| format!("                c_{c}[l] = c_{c}[j];\n")).collect::<String>(),
            carries.iter().map(|c| format!("            {c}: c_{c}[l] as u64,\n")).collect::<String>()
        );
        // Pass 1.
        let _ = writeln!(
            out,
            "/// `stage1_sum` as a warp's, lane `lane` of it: a block a lane, every lane given the warp's ends and counts.\n///\n/// # Safety\n/// Every lane of the warp runs it, with the same arguments but `lane`.\n#[inline(always)]\npub unsafe fn stage1_sum_w(src: &[u8], n: usize, from: usize, to: usize, lane: usize, cnt: &mut [usize; {}]) -> [Carries; LANES] {{\n    const RUN: usize = {nl};\n    const K: usize = {sk};\n{off_line}    let to = (to * (64 / BYTES)).min(nw);\n{lasts}",
            nl * sk
        );
        for c in &carries {
            let _ = writeln!(out, "    let mut c_{c} = [0 as M; RUN];");
        }
        let _ = writeln!(
            out,
            "    for l in 0..RUN {{\n{}    }}\n    let mut met: [Option<usize>; RUN] = [None; RUN];\n    // Each lane's counts (this lane's part); a lane that met another, its own less that lane's when it met it,\n    // wrapping, that lane's totals added at the end: no copy of the met lane's counts held.\n    for x in 0..RUN * K {{\n        cnt[x] = 0;\n    }}\n    let mut nl = 0usize;\n    if from > 0 && from - 1 < to {{\n        let q = from - 1;",
            carries.iter().enumerate().map(|(k, c)| format!("        c_{c}[l] = (l >> {k} & 1) as M;\n")).collect::<String>(),
        );
        warm(&mut out, &|_| true);
        out.push_str("    }\n");
        out.push_str(step);
        wload(&mut out, "        ", "qb");
        for i in (0..self.nodes.len()).filter(|&i| live[i] && !lane[i]) {
            wline(i, "", &mut out, "        ", false);
        }
        if terms.is_some() {
            newlines(&mut out);
            out.push_str("        nl += kept.count_ones() as usize;\n");
        }
        // The carried lines every entry lane shares: their outs once.
        for i in (0..self.nodes.len()).filter(|&i| live[i] && lane[i] && shared(i)) {
            wouts(i, &mut out, "        ");
        }
        // Each entry lane apart, its index a constant (its carries and counts registers, not memory indexed at run time).
        for l in 0..nl {
            let _ = writeln!(out, "        {{\n            let l = {l};\n            if met[l].is_none() {{");
            for i in (0..self.nodes.len()).filter(|&i| live[i] && lane[i]) {
                let chunk = format!("c_{}[l]", self.nodes[i].name);
                wline(i, &chunk, &mut out, "                ", true);
            }
            let _ = writeln!(out, "                cnt[l * K] += (v_{} & lm).count_ones() as usize;", self.nodes[index].name);
            for (t, &(_, ti, _)) in self.types.iter().enumerate() {
                let _ = writeln!(out, "                cnt[l * K + {}] += (v_{} & lm).count_ones() as usize;", t + 1, self.nodes[ti].name);
            }
            out.push_str("            }\n        }\n");
        }
        let _ = writeln!(
            out,
            "        // A lane whose carries are an earlier lane's at the step's end: from here on it is that lane.\n        for l in 1..RUN {{\n            for j in 0..l {{\n                if met[l].is_none() && met[j].is_none() && {} {{\n                    met[l] = Some(j);\n                    for x in 0..K {{\n                        cnt[l * K + x] = cnt[l * K + x].wrapping_sub(cnt[j * K + x]);\n                    }}\n                }}\n            }}\n        }}\n        q0 += width;\n    }}\n    // The warp's counts, its lanes' added.\n    for x in 0..RUN * K {{\n        cnt[x] = w::sum(cnt[x]);\n    }}\n    nl = w::sum(nl);\n    // A lane that met another: that lane's counts past the meeting, after its own (each met lane's before it).\n    for l in 1..RUN {{\n        for j in 0..l {{\n            if met[l] == Some(j) {{\n                for x in 0..K {{\n                    cnt[l * K + x] = cnt[l * K + x].wrapping_add(cnt[j * K + x]);\n                }}\n{}                }}\n            }}\n        }}\n    for l in 0..RUN {{\n        cnt[l * K + K - 1] = nl;\n    }}\n    core::array::from_fn(|l| {{\n        Carries {{\n{}        }}\n    }})\n}}\n",
            same.join(" && "),
            carries.iter().map(|c| format!("                // Its ends its root's (the lane it met already its root's): no index made at run time.\n                c_{c}[l] = c_{c}[j];\n")).collect::<String>(),
            carries.iter().map(|c| format!("            {c}: c_{c}[l] as u64,\n")).collect::<String>()
        );
        // Pass 2.
        let _ = writeln!(
            out,
            "/// `stage1_from` as a warp's, lane `lane` of it: a block a lane, each record, each type's and each newline written by\n/// its block's lane at its place among the lanes', and each record no type takes its token none at `tokens` (2 words a\n/// record; the token pass writes every typed record's). Every lane given the warp's counts, verdict and end.\n///\n/// # Safety\n/// Every lane of the warp runs it, with the same arguments but `lane`; `stage1_from`'s.\n#[inline(always)]\npub unsafe fn stage1_from_w(src: &[u8], n: usize, from: usize, to: usize, lane: usize, e: Carries, at: &mut [usize; TYPES + 2], starts: *mut u32, types: [*mut u32; TYPES], write: bool, lines: *mut u32, shape: [u32; 4], tokens: *mut u32, lg: u32) -> (bool, Carries) {{\n{off_line}    let to = (to * (64 / BYTES)).min(nw);\n{lasts}"
        );
        for c in &carries {
            let _ = writeln!(out, "    let mut c_{c} = e.{c} as M;");
        }
        if self.lookup.is_some() {
            out.push_str("    let mut error = s::splat(0);\n    // Whether the file's last block leaves a sequence open (its lane's).\n    let mut open = false;\n    let max_value = s::tail(&MAX_VALUE);\n");
        }
        out.push_str("    let mut errors = 0 as M;\n    let si = starts;\n    let mut count = at[0];\n");
        for t in 0..nt {
            let _ = writeln!(out, "    let mut tc_{t} = at[{}];", t + 1);
        }
        let _ = writeln!(out, "    let mut nl = at[{}];", nt + 1);
        for (_, id) in self.end_sinks.iter().filter(|(_, id)| !carried(*id)) {
            let _ = writeln!(out, "    let mut end_{} = 0 as M;", self.nodes[*id].name);
        }
        out.push_str("    if from > 0 {\n        let q = from - 1;\n");
        warm(&mut out, &|_| true);
        out.push_str("    }\n");
        out.push_str(step);
        wload(&mut out, "        ", "qb");
        if let Some(l) = &self.lookup {
            let o = if self.prefix.is_some() { "off + BYTES * qb" } else { "BYTES * qb" };
            let _ = writeln!(out, "        // The byte-pair check of the lane's block, the block before it read where it lies (none before the file's\n        // first): no block held from step to step.\n        let mut prev_input = s::splat(0);\n        if qb > 0 {{\n            let pb: &[u8; BYTES] = src[{o} - BYTES..{o}].try_into().expect(\"a padded block\");\n            prev_input = s::load(pb);\n        }}\n        let prev_incomplete = s::gt_bits(prev_input, max_value);\n        if live && qb + 1 == nw {{\n            open = s::nonzero(s::gt_bits(v, max_value)) != 0;\n        }}\n        if live {{");
            for x in lookup_code(l).lines() {
                let t = x.trim();
                if t == "prev_input = v;" || t == "prev_incomplete = s::gt_bits(v, max_value);" {
                    continue;
                }
                let _ = writeln!(out, "    {x}");
            }
            out.push_str("        }\n");
        }
        if terms.is_some() {
            newlines(&mut out);
            let o = if self.prefix.is_some() { "off + BYTES * qb" } else { "BYTES * qb" };
            let _ = writeln!(out, "        let k = kept.count_ones() as usize;\n        let nl_first = nl + w::exclusive_sum(k, lane);\n        if write && shape[3] != 0 {{\n            let mut r = nl_first;\n            let mut m = kept;\n            while m != 0 {{\n                let o = {o} + m.trailing_zeros() as usize;\n                m &= m - 1;\n                unsafe {{ put_line(lines, shape, r, o) }};\n                r += 1;\n            }}\n        }}\n        nl += w::sum(k);");
        }
        for i in (0..self.nodes.len()).filter(|&i| live[i]) {
            let chunk = format!("c_{}", self.nodes[i].name);
            wline(i, &chunk, &mut out, "        ", false);
            for (why, _) in self.sinks.iter().filter(|(_, s)| *s == i) {
                let _ = writeln!(out, "        // {why}\n        errors |= v_{} & lm;", self.nodes[i].name);
            }
            if self.end_sinks.iter().any(|(_, s)| *s == i && !carried(*s)) {
                let _ = writeln!(out, "        end_{0} = w::at(v_{0}, last);", self.nodes[i].name);
            }
        }
        if terms.is_none() {
            out.push_str("        let (kept, nl_first) = (lm & 0, 0usize);\n");
        }
        let _ = writeln!(out, "        // The lane's records and each type's, at their places among the lanes'.\n        let rec = v_{} & lm;\n        let k = rec.count_ones() as usize;\n        let first = count + w::exclusive_sum(k, lane);", self.nodes[index].name);
        for (t, &(_, ti, _)) in self.types.iter().enumerate() {
            let _ = writeln!(out, "        let ty_{t} = v_{} & lm;\n        let k_{t} = ty_{t}.count_ones() as usize;\n        let tw_{t} = tc_{t} + w::exclusive_sum(k_{t}, lane);", self.nodes[ti].name);
        }
        // The step's records and each type's numbers: the warp's runs (each lane's at its place in them), written by
        // the warp's stores (`w::put_exact`, `w::put_numbers`: the device's SIMD group writes each run out together).
        // The masks' shape (the device's `UKL_T1_SHAPE` 2, `w::put_mask`): the lane's block's records, each type's and
        // its newlines as masks, then its first record's and first newline's ranks, `slots` words of 16 bits a block.
        // Only a live lane's: a lane past the chunk reads the chunk's last block as its own, and its masks (none, as
        // its `lm`'s) at that block's place would race the live lane's (which store wins is the device's: the M1 Max
        // kept the live lane's, the M3 and M5 the idle lanes').
        let slots = (nt + 5).next_multiple_of(2);
        // Its first token's rank in its chunk: the token-bearing types' ranks' sum (`bears`).
        let toks = (0..nt).filter(|&t| self.bears[t]).map(|t| format!("tw_{t}")).collect::<Vec<_>>();
        let tok_first = if toks.is_empty() { "0usize".to_string() } else { toks.join(" + ") };
        let _ = writeln!(out, "        if write {{\n            if live {{\n                unsafe {{ w::put_mask(si, qb as u32, 0, {slots}, rec as u64) }};");
        for t in 0..nt {
            let _ = writeln!(out, "                unsafe {{ w::put_mask(si, qb as u32, {}, {slots}, ty_{t} as u64) }};", 1 + t);
        }
        let _ = writeln!(out, "                unsafe {{ w::put_mask(si, qb as u32, {}, {slots}, kept as u64) }};\n                unsafe {{ w::put_mask(si, qb as u32, {}, {slots}, first as u64) }};\n                unsafe {{ w::put_mask(si, qb as u32, {}, {slots}, nl_first as u64) }};\n                unsafe {{ w::put_mask(si, qb as u32, {}, {slots}, ({tok_first}) as u64) }};\n            }}", nt + 1, nt + 2, nt + 3, nt + 4);
        // The long records among the step's (the masks' shape's, `lg` its chunk's words of their state: every lane of
        // the warp, a lane past the chunk with none).
        let _ = writeln!(out, "            unsafe {{ w::put_long(lg, ({base_of}) as u32, rec as u64, lane) }};");
        let _ = writeln!(out, "            unsafe {{ w::put_exact(si, count, w::sum(k), first, ({base_of}) as u32, rec as u64, lane, qb as u32) }};");
        for t in 0..nt {
            let _ = writeln!(out, "            unsafe {{ w::put_numbers(types[{t}], tc_{t}, w::sum(k_{t}), tw_{t}, first, rec as u64, ty_{t} as u64, lane, qb as u32, {t}) }};");
        }
        // The records no type takes: their tokens none (the token pass writes every typed record's).
        let typed = (0..nt).map(|t| format!("ty_{t}")).collect::<Vec<_>>().join(" | ");
        let untyped = if nt == 0 { "rec".to_string() } else { format!("rec & !({typed})") };
        let _ = writeln!(out, "            let untyped = {untyped};\n            if w::lists() {{\n                unsafe {{ write_none(tokens, first, rec as u64, untyped as u64) }};\n            }}");
        out.push_str("        }\n        count += w::sum(k);\n");
        for t in 0..nt {
            let _ = writeln!(out, "        tc_{t} += w::sum(k_{t});");
        }
        out.push_str("        q0 += width;\n    }\n    at[0] = count;\n");
        for t in 0..nt {
            let _ = writeln!(out, "    at[{}] = tc_{t};", t + 1);
        }
        let _ = writeln!(out, "    at[{}] = nl;\n    let mut refused = w::any(errors != 0);", nt + 1);
        for (why, id) in &self.end_sinks {
            let name = &self.nodes[*id].name;
            if carried(*id) {
                let _ = writeln!(out, "    // {why}: the carry out of the file's last block.\n    refused |= to == nw && c_{name} != 0;");
            } else {
                let o = if self.prefix.is_some() { "off" } else { "0" };
                let _ = writeln!(out, "    // {why}: at the file's last byte.\n    refused |= to == nw && n > {o} && end_{name} >> ((n - 1 - {o}) % BYTES) & 1 != 0;");
            }
        }
        if self.lookup.is_some() {
            out.push_str("    // The byte-pair errors, and at the file's end a sequence left open.\n    refused |= w::any(s::nonzero(error) != 0 || open);\n");
        }
        let _ = writeln!(out, "    (refused, Carries {{\n{}    }})\n}}\n", carries.iter().map(|c| format!("        {c}: c_{c} as u64,\n")).collect::<String>());
        out.push_str("    };\n}\n\n");
        for b in [16, 32, 64] {
            let _ = writeln!(
                out,
                "/// Tier 1's warp passes with {b} bytes a lane, its masks `u{b}` (decision 0726).\npub mod w{b} {{\n    #![allow(unused_imports)]\n    use super::*;\n    use rerail_simd8::lane{b} as s;\n    use rerail_simd8::lane{b}::{{BYTES, M}};\n    warp_passes!();\n}}\n"
            );
        }
        let off_of = match &self.prefix {
            Some(b) => format!("if buf.starts_with(&[{}]) {{ {} }} else {{ 0 }}", b.iter().map(|x| format!("{x:#04x}")).collect::<Vec<_>>().join(", "), b.len()),
            None => "0".to_owned(),
        };
        let _ = writeln!(
            out,
            "/// The order a pass runs its chunks in: a permutation of `0..n`, asked once each time a pass runs them. Each chunk is\n/// on its own, so any order gives the same answer (`in_order`; the tests' random ones).\npub type Order<'a> = &'a dyn Fn(usize) -> Vec<usize>;\n\n/// The chunks in order.\npub fn in_order(n: usize) -> Vec<usize> {{\n    (0..n).collect()\n}}\n\n/// `f` of each of `n` chunks, run in `order`'s order: each chunk's result in its place.\nfn each<T>(n: usize, order: Order<'_>, mut f: impl FnMut(usize) -> T) -> Vec<T> {{\n    let mut out: Vec<Option<T>> = (0..n).map(|_| None).collect();\n    for c in order(n) {{\n        assert!(out[c].is_none(), \"a chunk run twice\");\n        out[c] = Some(f(c));\n    }}\n    out.into_iter().map(|x| x.expect(\"every chunk run\")).collect()\n}}\n\n/// Hillis and Steele's inclusive scan of `xs` by `op` (`op(a, b)`, `a` the earlier), each round's chunks in `order`'s\n/// order, the two buffers apart.\nfn scan<T: Clone>(xs: Vec<T>, order: Order<'_>, op: impl Fn(&T, &T) -> T) -> Vec<T> {{\n    let mut acc = xs;\n    let mut d = 1;\n    while d < acc.len() {{\n        let next = each(acc.len(), order, |c| if c < d {{ acc[c].clone() }} else {{ op(&acc[c - d], &acc[c]) }});\n        acc = next;\n        d *= 2;\n    }}\n    acc\n}}\n\n/// The records of `buf[..n]` from the middle: its blocks in chunks of `blocks`, each chunk's end and counts from every\n/// entry (pass 1), each chunk's one entry and its first places by a prefix sum of those, then each chunk's records\n/// from its entry (pass 2). Each pass's chunks are each on their own. The records are `lex`'s.\npub fn lex_chunked(buf: &[u8], n: usize, blocks: usize) -> Lexed {{\n    lex_typed(buf, n, blocks).lexed\n}}\n\n/// The records of `buf[..n]`, and each type's (`TYPES`): each a record's number, in order.\npub struct Typed {{\n    pub lexed: Lexed,\n    pub types: Vec<Vec<u32>>,\n}}\n\n/// `lex_chunked`'s records, and the records of each type apart (`lex_typed_in`, the chunks in order).\npub fn lex_typed(buf: &[u8], n: usize, blocks: usize) -> Typed {{\n    lex_typed_in(buf, n, blocks, &in_order)\n}}\n\n/// `lex_chunked`'s records, and the records of each type apart: L1 (`lex_count`) each chunk's end and its records',\n/// each type's and its newlines' counts from every entry, and their prefix sum (`sum_merge`); L2 (`Counted::write`)\n/// each written at its place (decision 0726). Every pass's chunks, and each round of its scans, in `order`'s order.\npub fn lex_typed_in(buf: &[u8], n: usize, blocks: usize, order: Order<'_>) -> Typed {{\n    lex_count(buf, n, blocks, order).write(None, order)\n}}\n\n/// L1 of `buf[..n]` (`lex_typed_in`): each chunk's entry, and its first places in the records, in each type's and among\n/// the newlines (the tape's line index, decision 0612), from the prefix sum of the chunks' sums.\npub struct Counted<'b> {{\n    buf: &'b [u8],\n    n: usize,\n    blocks: usize,\n    ends: Vec<[Carries; LANES]>,\n    entries: Vec<Carries>,\n    firsts: Vec<[usize; TYPES + 2]>,\n}}\n\n/// L1 of `buf[..n]`, its blocks in chunks of `blocks`: each chunk's sum from every entry, and their prefix sum.\npub fn lex_count<'b>(buf: &'b [u8], n: usize, blocks: usize, order: Order<'_>) -> Counted<'b> {{\n    assert!(buf.len() >= n + PADDING && buf[n..n + PADDING].chunks_exact(8).all(|w| w == b\"        \"), \"the source padded with spaces\");\n    let blocks = blocks.max(1);\n    let off = {off_of};\n    let nw = (n - off).div_ceil(64);\n    let chunks = nw.div_ceil(blocks);\n    // Each chunk's sum: from every entry, its end and its counts.\n    let sums: Vec<([Carries; LANES], Vec<Rec>)> = each(chunks, order, |c| {{\n        let mut cnt = [0usize; LANES * SUM_K];\n        let ends = stage1_sum_best(buf, n, c * blocks, c * blocks + blocks, &mut cnt);\n        let mut r: Vec<Rec> = ends.iter().map(|&e| lane_of(e) as Rec).collect();\n        r.extend(cnt.iter().map(|&x| x as Rec));\n        (ends, r)\n    }});\n    let (ends, recs): (Vec<[Carries; LANES]>, Vec<Vec<Rec>>) = sums.into_iter().unzip();\n    // Their prefix sum: each chunk's from the file's start, its entry and its first places the start lane's.\n    let pre = scan(recs, order, |a, b| {{\n        let mut o = vec![0; SUM_W];\n        // SAFETY: `o` has `SUM_W` words, apart from `a` and `b`.\n        unsafe {{ sum_merge(a, b, o.as_mut_ptr()) }};\n        o\n    }});\n    let start = lane_of(Carries::default());\n    let entries: Vec<Carries> = each(chunks, order, |c| if c == 0 {{ Carries::default() }} else {{ lane_carries(pre[c - 1][start] as usize) }});\n    let firsts: Vec<[usize; TYPES + 2]> = each(chunks + 1, order, |c| if c == 0 {{ [0; TYPES + 2] }} else {{ core::array::from_fn(|k| pre[c - 1][LANES + start * SUM_K + k] as usize) }});\n    Counted {{ buf, n, blocks, ends, entries, firsts }}\n}}\n\nimpl Counted<'_> {{\n    /// The source's newlines: the line index's `m`.\n    pub fn newlines(&self) -> usize {{\n        self.firsts[self.ends.len()][TYPES + 1]\n    }}\n\n    /// L3: each chunk's records, each type's, and where `lines` its newlines into the line index (begun there, its\n    /// samples and head after), each at its place.\n    pub fn write(&self, lines: Option<&mut rerail_tape_format::Vector<u8>>, order: Order<'_>) -> Typed {{\n        let Counted {{ buf, n, blocks, ref ends, ref entries, ref firsts }} = *self;\n        let chunks = ends.len();\n        let total = firsts[chunks];\n        let mut starts: Vec<u32> = Vec::with_capacity(total[0] + 3);\n        let mut types: Vec<Vec<u32>> = (0..TYPES).map(|t| Vec::with_capacity(total[t + 1])).collect();\n        let ptrs: [*mut u32; TYPES] = core::array::from_fn(|t| types[t].as_mut_ptr());\n        let si = starts.as_mut_ptr();\n        let sink = lines.map(|out| {{\n            let s = rerail_tape_format::newlines::LineSink::begin(out, n as u64, total[TYPES + 1] as u64);\n            (s, out as *mut rerail_tape_format::Vector<u8>)\n        }});\n        let (lw, shape) = sink.as_ref().map_or((core::ptr::null_mut(), [0; 4]), |s| s.0.words());\n        let refusals = each(chunks, order, |c| {{\n            let mut at = firsts[c];\n            let (r, end) = stage1_from_best(buf, n, c * blocks, c * blocks + blocks, entries[c], &mut at, si, ptrs, true, lw, shape);\n            debug_assert_eq!(end, ends[c][lane_of(entries[c])], \"pass 2 ends where pass 1 did\");\n            debug_assert_eq!(at, firsts[c + 1], \"pass 2 writes what it counted\");\n            r\n        }});\n        if let Some((s, out)) = sink {{\n            // SAFETY: the index's room, which nothing moved since `begin`.\n            s.finish(unsafe {{ &mut *out }}, blocks, order);\n        }}\n        let refused = refusals.iter().any(|&r| r);\n        // SAFETY: every place below the totals written, each once.\n        unsafe {{\n            starts.set_len(total[0]);\n            for (t, v) in types.iter_mut().enumerate() {{\n                v.set_len(total[t + 1]);\n            }}\n        }}\n        starts.extend([n as u32, n as u32, 0]);\n        Typed {{ lexed: Lexed {{ starts, count: total[0], len: n, refused }}, types }}\n    }}\n}}\n"
        );
        out
    }

    /// A local holding `e`'s words: stage 1's (kept), or, made of the regions, its own after them.
    fn val(&mut self, e: &Expr) -> Result<String, String> {
        if !self.regional(e) {
            let id = self.node(e)?;
            self.nodes[id].kept = true;
            return Ok(self.nodes[id].name.clone());
        }
        if let Expr::Name(n) = e {
            return self.names.get(n).cloned().ok_or_else(|| format!("tier 1 as Rust: `{n}` is no mask before it"));
        }
        let key = format!("{e:?}");
        if let Some(t) = self.temps.get(&key) {
            return Ok(t.clone());
        }
        let name = format!("t{}", self.next);
        self.next += 1;
        self.make(&name, e)?;
        self.temps.insert(key, name.clone());
        Ok(name)
    }

    /// `let NAME = e`, a word at a time; a carried operation by its own pass.
    fn make(&mut self, name: &str, e: &Expr) -> Result<(), String> {
        // `C.frame(a)`: whether the frame open before each byte was opened by a byte of `a`. One pass over the count's
        // bytes in order, its value and, per level, whether its opener was `a`'s (a bit each); the bytes from one of
        // them to the next read the frame open before the next.
        if let Expr::Test { target, method, arg: Some(a), .. } = e
            && method == "frame"
        {
            let Some((up, down)) = self.x.stmts.iter().find_map(|s| match s {
                Stmt::Count { name, up, down, reset: None, .. } if name == target => Some((up.clone(), down.clone())),
                _ => None,
            }) else {
                return Err(format!("tier 1 as Rust: `{target}.frame`: no count `{target}`"));
            };
            let both = Expr::Or(Box::new(up.clone()), Box::new(down));
            let shown = show(a);
            let (u, b, a) = (self.val(&up)?, self.val(&both)?, self.val(a)?);
            let _ = write!(
                self.body,
                "    // `{target}.frame({})`: the frame open before each byte opened by a byte of it.\n    let mut {name} = vec![0u64; nw];\n    {{\n        let (mut c, mut opened, mut from) = (0u32, 0u64, 0usize);\n        for (q, &word) in {b}.iter().enumerate() {{\n            let mut bits = word;\n            while bits != 0 {{\n                let i = bits.trailing_zeros();\n                bits &= bits - 1;\n                let x = 64 * q + i as usize;\n                if c > 0 && c < 64 && opened >> c & 1 == 1 {{\n                    set(&mut {name}, from, x + 1);\n                }}\n                if {u}[q] >> i & 1 == 1 {{\n                    c += 1;\n                    if c < 64 {{\n                        opened = opened & !(1 << c) | ({a}[q] >> i & 1) << c;\n                    }}\n                }} else {{\n                    c = c.saturating_sub(1);\n                }}\n                from = x + 1;\n            }}\n        }}\n        if c > 0 && c < 64 && opened >> c & 1 == 1 {{\n            set(&mut {name}, from, n);\n        }}\n    }}\n",
                shown
            );
            return Ok(());
        }
        if let Expr::Call(f, args) = e {
            let ea = |i: usize| match args.get(i) {
                Some(Arg::E(e)) => Ok(e),
                _ => Err(format!("tier 1 as Rust: `{f}`'s argument {i} is no mask")),
            };
            match f.as_str() {
                // The carried operations, a word at a time with a carry of their own, as stage 1's (`make_node`).
                "fill" => {
                    let (s, x) = (self.val(ea(0)?)?, self.val(ea(1)?)?);
                    let code = format!("{{\n            let (s, e) = ({s}[i], {x}[i]);\n            let b = !e | s;\n            let into = s.wrapping_add(b).wrapping_add(c_{name}) ^ s ^ b;\n            let f = s | (!e & into);\n            c_{name} = f >> 63;\n            f\n        }}");
                    self.fuse(name, code, true);
                    return Ok(());
                }
                "escaped" => {
                    let a = self.val(ea(0)?)?;
                    let code = format!("{{\n            const ODD: u64 = 0xaaaa_aaaa_aaaa_aaaa;\n            let bs = {a}[i];\n            let potential = bs & !c_{name};\n            let series = ((potential << 1) | ODD).wrapping_sub(potential);\n            let escape_and_terminal = series ^ ODD;\n            let escaped = escape_and_terminal ^ (bs | c_{name});\n            c_{name} = (escape_and_terminal & bs) >> 63;\n            escaped\n        }}");
                    self.fuse(name, code, true);
                    return Ok(());
                }
                "toggle" => {
                    let a = self.val(ea(0)?)?;
                    let code = format!("{{\n            let mut v = {a}[i];\n            v ^= v << 1;\n            v ^= v << 2;\n            v ^= v << 4;\n            v ^= v << 8;\n            v ^= v << 16;\n            v ^= v << 32;\n            let v = v ^ 0u64.wrapping_sub(c_{name});\n            c_{name} = v >> 63;\n            v\n        }}");
                    self.fuse(name, code, true);
                    return Ok(());
                }
                _ => {}
            }
        }
        let w = self.word(e)?;
        self.fuse(name, w, false);
        Ok(())
    }

    /// Mask `name`, its word at `i` `code`, in the pass open last where it may be: one more step of it, as stage 1 makes
    /// a mask a block at a time. Else in a new pass, here: where it reads a word after its own of the pass's (`next`),
    /// or a mask the code after the pass's start reads or writes (the walk's, the token loop's `code_l`), whose words
    /// the pass, where it is, would read before they are made.
    fn fuse(&mut self, name: &str, code: String, carry: bool) {
        // The statement's comment, written just before: the mask's own.
        let mut comment = String::new();
        if self.body.ends_with('\n') {
            let last = self.body[..self.body.len() - 1].rfind('\n').map_or(0, |i| i + 1);
            if self.body[last..].trim_start().starts_with("// ") && !self.body[last..].contains("//~pass") {
                comment = self.body[last..].to_owned();
                self.body.truncate(last);
            }
        }
        let ops = pass_operands(&code);
        let open = self.open_pass.filter(|&k| {
            let Some(at) = self.body.find(&pass_marker(k)) else { return false };
            let after = &self.body[at + pass_marker(k).len()..];
            if self.lane_passes.contains(&k) != self.in_lane {
                return false;
            }
            let mine = |n: &str| self.passes[k].iter().any(|x| x.name == n);
            // A mask of a pass after it: made after its marker too.
            let later = |n: &str| self.passes[k + 1..].iter().any(|p| p.iter().any(|x| x.name == n));
            ops.iter().all(|(n, how, _)| if mine(n) { *how != 2 } else { !uses(after, n) && !later(n) })
        });
        let k = match open {
            Some(k) => k,
            None => {
                self.passes.push(Vec::new());
                let k = self.passes.len() - 1;
                if self.in_lane {
                    self.lane_passes.insert(k);
                }
                self.body.push_str(&pass_marker(k));
                self.open_pass = Some(k);
                k
            }
        };
        let mut code = code;
        for (n, how, by) in &ops {
            let Some(j) = self.passes[k].iter().position(|x| x.name == *n) else { continue };
            if *how == 1 {
                code = code.replace(&format!("prev(&{n}, i, {by})"), &format!("(w_{n} << {by} | p_{n} >> {})", 64 - by));
                self.passes[k][j].prev = true;
            } else {
                code = replace_word(&code, &format!("{n}[i]"), &format!("w_{n}"));
            }
        }
        self.passes[k].push(PassNode { name: name.to_owned(), comment, code, carry, prev: false });
    }

    /// `text` with each pass's marker its code: one loop over the file's words, each mask a local of the step, its words
    /// kept in a vector where `readers`, `text` outside the pass or another pass reads them.
    fn render_passes(&self, text: &str, readers: &str) -> String {
        let mut text = text.to_owned();
        // The lane (`lane_passes`): its decls before the token loop, its steps in it and after it.
        let (mut lane_decl, mut lane_step, mut lanes) = (String::new(), String::new(), 0usize);
        for (k, nodes) in self.passes.iter().enumerate() {
            let marker = pass_marker(k);
            let Some(at) = text.find(&marker) else { continue };
            let lane = self.lane_passes.contains(&k) && text.contains(LOOP_HEAD);
            // A lane's escape is tested at each word, as the step makes it.
            let mut tests = String::new();
            if lane {
                for x in nodes {
                    let line = format!("    refused |= any(&{});\n", x.name);
                    if let Some(j) = text.find(&line) {
                        let comment = text[..j].rfind("\n    // ").map(|c| c + 1).filter(|&c| !text[c..j].trim_end().contains('\n'));
                        let from = comment.unwrap_or(j);
                        let why = text[from..j].to_owned();
                        text.replace_range(from..j + line.len(), "");
                        let _ = writeln!(tests, "{}            refused |= w_{} != 0;", indent(&why, "        "), x.name);
                    }
                }
            }
            let Some(at) = text.find(&marker).or(Some(at)) else { continue };
            let others: Vec<&str> = self.passes.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, p)| p.iter().map(|x| x.code.as_str())).collect();
            let stored: Vec<bool> = nodes.iter().map(|x| uses(&text, &x.name) || uses(readers, &x.name) || others.iter().any(|c| uses(c, &x.name))).collect();
            // Live: kept, tested, or read by a live mask of the pass.
            let mut live: Vec<bool> = nodes.iter().zip(&stored).map(|(x, s)| *s || uses(&tests, &format!("w_{}", x.name))).collect();
            for i in (0..nodes.len()).rev() {
                if live[i] {
                    for j in 0..i {
                        if uses(&nodes[i].code, &format!("w_{}", nodes[j].name)) || uses(&nodes[i].code, &format!("p_{}", nodes[j].name)) {
                            live[j] = true;
                        }
                    }
                }
            }
            // A carried word (`p_…`) where a live mask of the pass reads it.
            let carried: Vec<bool> = nodes.iter().zip(&live).map(|(x, l)| *l && x.prev && nodes.iter().zip(&live).any(|(y, ly)| *ly && uses(&y.code, &format!("p_{}", x.name)))).collect();
            let mut decl = String::new();
            let mut step = String::new();
            if live.iter().any(|l| *l) {
                let names: Vec<&str> = nodes.iter().zip(&stored).filter(|(_, s)| **s).map(|(x, _)| x.name.as_str()).collect();
                for n in &names {
                    let _ = writeln!(decl, "    let mut {n} = vec![0u64; nw];");
                }
                for ((x, l), p) in nodes.iter().zip(&live).zip(&carried) {
                    if *l && x.carry {
                        let _ = writeln!(decl, "    let mut c_{} = 0u64;", x.name);
                    }
                    if *p {
                        let _ = writeln!(decl, "    let mut p_{} = 0u64;", x.name);
                    }
                }
                for ((x, l), st) in nodes.iter().zip(&live).zip(&stored) {
                    if !*l {
                        continue;
                    }
                    if !x.comment.is_empty() {
                        step.push_str(&indent(&x.comment, "        "));
                    }
                    let _ = writeln!(step, "            let w_{} = {};", x.name, x.code.replace("\n", "\n    "));
                    if *st {
                        let _ = writeln!(step, "            {}[i] = w_{};", x.name, x.name);
                    }
                }
                step.push_str(&tests);
                for (x, p) in nodes.iter().zip(&carried) {
                    if *p {
                        let _ = writeln!(step, "            p_{} = w_{};", x.name, x.name);
                    }
                }
            }
            let mut out = String::new();
            if lane {
                if !step.is_empty() {
                    // Pass `lanes` of the lane makes word `lane - lanes`: the word after it is made by the pass before.
                    lane_decl.push_str(&decl);
                    let test = if lanes == 0 { "lane < nw".to_owned() } else { format!("lane >= {lanes} && lane - {lanes} < nw") };
                    let _ = write!(lane_step, "        if {test} {{\n            let i = lane - {lanes};\n{}        }}\n", indent(&step, "    "));
                    lanes += 1;
                }
                if lanes == 1 && !step.is_empty() {
                    out.push_str(LANE_DRAIN);
                }
            } else if !step.is_empty() {
                let names: Vec<&str> = nodes.iter().zip(&stored).filter(|(_, s)| **s).map(|(x, _)| x.name.as_str()).collect();
                let _ = writeln!(out, "    // A pass over the file's words: the masks below, each word a local of its step{}.", if names.is_empty() { String::new() } else { format!(", kept for what reads them later ({})", names.join(", ")) });
                out.push_str(&decl.lines().filter(|l| l.contains("vec![")).map(|l| format!("{l}\n")).collect::<String>());
                out.push_str("    {\n");
                out.push_str(&indent(&decl.lines().filter(|l| !l.contains("vec![")).map(|l| format!("{l}\n")).collect::<String>(), "    "));
                out.push_str("        for i in 0..nw {\n");
                out.push_str(&step);
                out.push_str("        }\n    }\n");
            }
            let at = text.find(&marker).unwrap_or(at);
            text.replace_range(at..at + marker.len(), &out);
        }
        if lanes > 0 {
            // The lane's words a step at a time: in the token loop, each word whose next the loop has passed (its
            // `code_l` final there: a region token clears its bytes before the loop moves past them); after it, the rest.
            let step = format!("    // The masks of the loop's code (`code_l`) and their escapes, a word at a time behind the loop, as the lean\n    // lexer's readers test a token's bytes as they read them: each pass a word behind the one before, whose next it reads.\n    let mut lane = 0usize;\n{lane_decl}");
            text = text.replacen(LOOP_HEAD, &format!("{step}{LOOP_HEAD}        // The lane, to the words the loop has passed.\n        while lane + 2 <= b {{\n{}            lane += 1;\n        }}\n", indent(&lane_step, "    ")), 1);
            text = text.replacen(LANE_DRAIN, &format!("    // The lane's words the loop left.\n    while lane < nw + {} {{\n{lane_step}        lane += 1;\n    }}\n", lanes - 1), 1);
        }
        text
    }

    /// `e`'s word `i`, as code.
    fn word(&mut self, e: &Expr) -> Result<String, String> {
        Ok(match e {
            Expr::Name(_) => format!("{}[i]", self.val(e)?),
            Expr::Empty => "0".to_owned(),
            // `!` binds tighter than `&`: an operand of `&`s is one word in parentheses.
            Expr::Not(a) => match **a {
                Expr::And(..) => format!("!({}) & lv[i]", self.word(a)?),
                _ => format!("!{} & lv[i]", self.paren(a)?),
            },
            Expr::And(a, b) => format!("{} & {}", self.paren(a)?, self.paren(b)?),
            Expr::Or(a, b) => format!("({} | {})", self.word(a)?, self.word(b)?),
            Expr::Xor(a, b) => format!("({} ^ {})", self.word(a)?, self.word(b)?),
            Expr::Call(f, args) if f == "prev" || f == "next" => {
                let Some(Arg::E(a)) = args.first() else { return Err(format!("tier 1 as Rust: `{f}` needs a mask")) };
                let k = match args.get(1) {
                    None => 1,
                    Some(Arg::N(k)) if (1..64).contains(k) => *k,
                    _ => return Err(format!("tier 1 as Rust: `{f}` by 1 to 63 bytes")),
                };
                format!("{f}(&{}, i, {k})", self.val(a)?)
            }
            // A carried operation: its own pass (`make`).
            Expr::Call(f, _) if matches!(f.as_str(), "fill" | "escaped" | "escaped_from" | "text") => format!("{}[i]", self.val(e)?),
            Expr::Call(f, _) => return Err(format!("tier 1 as Rust: `{f}` is not written yet")),
            Expr::Test { .. } => return Err(format!("tier 1 as Rust: `{}` is not written yet", show(e))),
        })
    }

    fn paren(&mut self, e: &Expr) -> Result<String, String> {
        let w = self.word(e)?;
        Ok(match e {
            Expr::Not(_) => format!("({w})"),
            _ => w,
        })
    }

    /// Whether `e` holds at a token's start `s`, as code, where the token loop knows the regions
    /// there (`opens`): the loop is never inside one, so the hidden bytes are none, and a region's
    /// opener and its fill hold at `s` where it opens there (`open`); a mask made of them, its
    /// expression there. `None`: `e` reads a region's mask elsewhere than at `s`.
    /// `e` with each part that holds at none of the start's bytes `u` none (`Empty`), and each that holds at all of
    /// them every byte (`~Empty`); a name stays a name, as the assumption writes it.
    fn fold_start(&mut self, e: &Expr, u: &[bool; 256]) -> Expr {
        let all = || Expr::Not(Box::new(Expr::Empty));
        let is_all = |x: &Expr| matches!(x, Expr::Not(y) if **y == Expr::Empty);
        match e {
            Expr::And(a, b) => {
                let (fa, fb) = (self.fold_start(a, u), self.fold_start(b, u));
                if fa == Expr::Empty || fb == Expr::Empty {
                    Expr::Empty
                } else if is_all(&fa) {
                    fb
                } else if is_all(&fb) {
                    fa
                } else {
                    Expr::And(Box::new(fa), Box::new(fb))
                }
            }
            Expr::Or(a, b) => {
                let (fa, fb) = (self.fold_start(a, u), self.fold_start(b, u));
                if is_all(&fa) || is_all(&fb) {
                    all()
                } else if fa == Expr::Empty {
                    fb
                } else if fb == Expr::Empty {
                    fa
                } else {
                    Expr::Or(Box::new(fa), Box::new(fb))
                }
            }
            Expr::Not(a) if **a != Expr::Empty => match self.fold_start(a, u) {
                Expr::Empty => all(),
                x if is_all(&x) => Expr::Empty,
                x => Expr::Not(Box::new(x)),
            },
            Expr::Empty => Expr::Empty,
            _ if is_all(e) => e.clone(),
            _ => {
                let at = self.bytes_at(e, 0, &mut HashMap::new());
                if (0..256).all(|i| !u[i] || !at[i]) {
                    return Expr::Empty;
                }
                if let Some(x) = self.exact_bytes(e)
                    && (0..256).all(|i| !u[i] || x[i])
                {
                    return all();
                }
                e.clone()
            }
        }
    }

    fn at_start(&mut self, e: &Expr) -> Result<Option<String>, String> {
        if !self.regional(e) {
            // A start is never a skipped byte, and is one of `start_in` where that is known: a
            // mask at none of those bytes is none there, one at every one of them is every start.
            let u: [bool; 256] = self.start_in.unwrap_or(std::array::from_fn(|i| !self.skipped[i]));
            let at = self.bytes_at(e, 0, &mut HashMap::new());
            if (0..256).all(|i| !u[i] || !at[i]) {
                return Ok(Some("false".to_owned()));
            }
            if (self.start_in.is_some() || self.skipped.iter().any(|&b| b))
                && let Some(x) = self.exact_bytes(e)
                && (0..256).all(|i| !u[i] || x[i])
            {
                return Ok(Some("true".to_owned()));
            }
            return Ok(Some(format!("bit(&{}, s)", self.val(e)?)));
        }
        // An assumption (decision 0607): the mask at a start is its expression.
        if let Expr::Name(n) = e
            && let Some((_, _, a, _)) = self.x.assumed.iter().find(|(sc, m, _, _)| sc.is_none() && m == n)
        {
            if self.regional(a) {
                return Err(format!("tier 1 as Rust: `assume … {n} = …` reads a region's mask"));
            }
            // In the rows' pick, its parts the group's bytes decide, decided (`punct` at a group of punctuation), as
            // the lean lexer's `match` on the first byte decides them; what is left read at the start.
            if self.fold_pick
                && let Some(u) = self.start_in
            {
                let f = self.fold_start(a, &u);
                return self.at_start(&f);
            }
            return self.at_start(a);
        }
        // Assumed at a region token's last byte: never a start where every region token is two
        // bytes at least (a closer is looked for after the opener; one outside after its body).
        if let Expr::Name(n) = e
            && self.is_end_name(n)
            && self.kinds.iter().all(|r| !r.outside || self.opener_body(r) >= 1)
        {
            return Ok(Some("false".to_owned()));
        }
        Ok(match e {
            Expr::Name(n) => {
                if self.reader_kinds.iter().any(|k| *n == format!("o_{k}") || *n == format!("f_{k}")) {
                    // A string reader's region: its arms read it, picked at its own token's start or its template's level 0.
                    Some("false".to_owned())
                } else if let Some(k) = self.opens.as_ref().and_then(|opens| opens.iter().position(|(kind, _, _)| *n == format!("o_{kind}") || *n == format!("f_{kind}"))) {
                    Some(match self.start_open {
                        Some(o) => (o == k).to_string(),
                        None => format!("open == {k}"),
                    })
                } else if self.kinds.iter().any(|r| *n == format!("o_{}", r.kind) || *n == format!("f_{}", r.kind) || r.empty.as_ref().is_some_and(|(e, _)| e == n)) {
                    // A region's mask where the loop numbers no regions (`opens`: a region opens no token of its own
                    // there): what the grammar states of it (`assume … at starts`), else unknown.
                    None
                } else if let Some(d) = self.defs.get(n).cloned() {
                    self.at_start(&d)?
                } else {
                    // The hidden bytes: none at a start.
                    Some("false".to_owned())
                }
            }
            Expr::Empty => Some("false".to_owned()),
            Expr::Not(a) => {
                let n = self.opens.as_ref().map_or(0, Vec::len);
                self.at_start(a)?.map(|a| match a.as_str() {
                    "false" => "true".to_owned(),
                    "true" => "false".to_owned(),
                    // No region opens here.
                    _ if regions_of(&a).is_some_and(|r| (0..n).all(|k| r.contains(&k))) => "open == usize::MAX".to_owned(),
                    _ => format!("!({a})"),
                })
            }
            Expr::And(a, b) => match (self.at_start(a)?, self.at_start(b)?) {
                (Some(a), _) | (_, Some(a)) if a == "false" => Some(a),
                (Some(a), Some(t)) | (Some(t), Some(a)) if t == "true" => Some(a),
                // One region of several where the region opened is one of them: that one.
                (Some(a), Some(b)) => Some(match (regions_of(&a), regions_of(&b)) {
                    (Some(x), Some(y)) if y.len() == 1 && x.contains(&y[0]) => b,
                    (Some(x), Some(y)) if x.len() == 1 && y.contains(&x[0]) => a,
                    _ => absorb(&a, &b),
                }),
                _ => None,
            },
            Expr::Or(a, b) => match (self.at_start(a)?, self.at_start(b)?) {
                (Some(a), _) | (_, Some(a)) if a == "true" => Some(a),
                (Some(a), Some(f)) | (Some(f), Some(a)) if f == "false" => Some(a),
                (Some(a), Some(b)) => Some(format!("({a} || {b})")),
                _ => None,
            },
            Expr::Xor(a, b) => match (self.at_start(a)?, self.at_start(b)?) {
                (Some(a), Some(b)) => Some(format!("({a} != {b})")),
                _ => None,
            },
            // A fill the loop keeps, or its `X`, at the byte before.
            Expr::Call(f, args) if f == "prev" && args.len() == 1 => match &args[0] {
                Arg::E(a) => match self.fill_of(a) {
                    Some(i) => Some(format!("fs_{i}")),
                    None => self.fill_x_of(a).map(|i| format!("xs_{i}")),
                },
                _ => None,
            },
            Expr::Call(..) | Expr::Test { .. } => None,
        })
    }

    /// The masks of the regions, not fills, that `e` reads at the byte before (`prev(M)`), its names'
    /// definitions read through.
    fn regional_prevs(&self, e: &Expr, out: &mut Vec<String>, depth: usize) {
        if depth > 16 {
            return;
        }
        match e {
            Expr::Name(n) => {
                if let Some(d) = self.defs.get(n) {
                    self.regional_prevs(&d.clone(), out, depth + 1);
                }
            }
            Expr::Call(f, args) if f == "prev" && args.len() == 1 => {
                if let Arg::E(Expr::Name(m)) = &args[0]
                    && self.regional(&Expr::Name(m.clone()))
                    && !matches!(self.defs.get(m), Some(Expr::Call(g, _)) if g == "fill")
                {
                    if !out.contains(m) {
                        out.push(m.clone());
                    }
                } else if let Arg::E(a) = &args[0] {
                    self.regional_prevs(a, out, depth + 1);
                }
            }
            Expr::Call(_, args) => {
                for a in args {
                    if let Arg::E(a) = a {
                        self.regional_prevs(a, out, depth + 1);
                    }
                }
            }
            Expr::Not(a) => self.regional_prevs(a, out, depth + 1),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
                self.regional_prevs(a, out, depth + 1);
                self.regional_prevs(b, out, depth + 1);
            }
            Expr::Empty | Expr::Test { .. } => {}
        }
    }

    /// `at_start` at region `k`'s opener: its region and its first bytes known.
    fn opener_start(&mut self, k: usize, e: &Expr) -> Result<Option<String>, String> {
        let ob = self.bytes_at(&self.kinds[k].opener.clone(), 0, &mut HashMap::new());
        let (was_in, was_open) = (self.start_in, self.start_open);
        let sb: [bool; 256] = std::array::from_fn(|i| ob[i] && !self.skipped[i] && was_in.is_none_or(|u| u[i]));
        self.start_in = Some(sb);
        self.start_open = Some(k);
        let v = self.at_start(e);
        (self.start_in, self.start_open) = (was_in, was_open);
        v
    }

    /// The fill the loop keeps that `e` is (its name, or its expression).
    fn fill_of(&self, e: &Expr) -> Option<usize> {
        match e {
            Expr::Name(n) => self.fills.iter().position(|f| f.name.as_deref() == Some(n.as_str())),
            Expr::Call(f, _) if f == "fill" => {
                let key = format!("{e:?}");
                self.fills.iter().position(|f| f.key == key)
            }
            _ => None,
        }
    }

    /// The fill the loop keeps of `prev(X)` whose `X` is `e`.
    fn fill_x_of(&self, e: &Expr) -> Option<usize> {
        let key = format!("{e:?}");
        self.fills.iter().position(|f| f.prev && format!("{:?}", f.x) == key)
    }

    /// Whether `e` is a fill the loop keeps, or one or its `X` a byte before.
    fn loop_read(&self, e: &Expr) -> bool {
        self.fill_of(e).is_some()
            || matches!(e, Expr::Call(f, args) if f == "prev" && args.len() == 1 && matches!(&args[0], Arg::E(a) if self.fill_of(a).is_some() || self.fill_x_of(a).is_some_and(|i| !self.fills[i].only_x)))
    }

    /// `e` with the fills the loop keeps (and their reads a byte before) as every byte: for the
    /// bytes it may hold at.
    fn fills_as_all(&self, e: &Expr) -> Expr {
        if self.loop_read(e) {
            return Expr::Not(Box::new(Expr::Empty));
        }
        match e {
            Expr::Name(n) if self.regional.contains(n) => match self.defs.get(n) {
                Some(d) if self.reads_fill(d) => self.fills_as_all(d),
                _ => e.clone(),
            },
            Expr::Not(a) => Expr::Not(Box::new(self.fills_as_all(a))),
            Expr::And(a, b) => Expr::And(Box::new(self.fills_as_all(a)), Box::new(self.fills_as_all(b))),
            Expr::Or(a, b) => Expr::Or(Box::new(self.fills_as_all(a)), Box::new(self.fills_as_all(b))),
            Expr::Xor(a, b) => Expr::Xor(Box::new(self.fills_as_all(a)), Box::new(self.fills_as_all(b))),
            _ => e.clone(),
        }
    }

    /// `e` with its reads of the masks the loop keeps for their `X` alone a byte before as every byte.
    fn x_only_as_all(&self, e: &Expr) -> Expr {
        match e {
            Expr::Call(f, args) if f == "prev" && args.len() == 1 && matches!(&args[0], Arg::E(a) if self.fill_x_of(a).is_some_and(|i| self.fills[i].only_x)) => Expr::Not(Box::new(Expr::Empty)),
            Expr::Not(a) => Expr::Not(Box::new(self.x_only_as_all(a))),
            Expr::And(a, b) => Expr::And(Box::new(self.x_only_as_all(a)), Box::new(self.x_only_as_all(b))),
            Expr::Or(a, b) => Expr::Or(Box::new(self.x_only_as_all(a)), Box::new(self.x_only_as_all(b))),
            Expr::Xor(a, b) => Expr::Xor(Box::new(self.x_only_as_all(a)), Box::new(self.x_only_as_all(b))),
            _ => e.clone(),
        }
    }

    /// Whether `e` reads a mask the loop keeps for its `X` alone (`LoopFill::only_x`) a byte before.
    fn reads_x_only(&self, e: &Expr) -> bool {
        match e {
            Expr::Call(f, args) if f == "prev" && args.len() == 1 => matches!(&args[0], Arg::E(a) if self.fill_x_of(a).is_some_and(|i| self.fills[i].only_x)),
            Expr::Not(a) => self.reads_x_only(a),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => self.reads_x_only(a) || self.reads_x_only(b),
            _ => false,
        }
    }

    /// Whether `e` reads a fill the loop keeps.
    fn reads_fill(&self, e: &Expr) -> bool {
        if self.loop_read(e) {
            return true;
        }
        match e {
            Expr::Name(n) => self.regional.contains(n) && self.defs.get(n).is_some_and(|d| self.reads_fill(d)),
            Expr::Not(a) => self.reads_fill(a),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => self.reads_fill(a) || self.reads_fill(b),
            _ => false,
        }
    }

    /// `e` over the gap before a token (`at` to `s - 1`) as code, where it is of stage 1 but for
    /// fills the loop keeps the same over the gap (`fgap_I`), each tested as both. Notes the
    /// `fgap_I` it reads in `used`.
    fn gap_code(&mut self, e: &Expr, used: &mut std::collections::BTreeSet<usize>) -> Result<Option<String>, String> {
        if matches!(e, Expr::Empty) {
            return Ok(Some("false".to_owned()));
        }
        if !self.regional(e) {
            // Every byte of the gap is a skipped one.
            let at = self.bytes_at(e, 0, &mut HashMap::new());
            if !(0..256).any(|i| at[i] && self.skipped[i]) {
                return Ok(Some("false".to_owned()));
            }
            if let Some(x) = self.exact_bytes(e)
                && (0..256).all(|i| !self.skipped[i] || x[i])
            {
                return Ok(Some("s > at".to_owned()));
            }
            return Ok(Some(format!("any_in(&{}, at, s - 1)", self.val(e)?)));
        }
        // `prev(F) & prev(C) & R`, `F` a fill the loop keeps, `C` bytes none skipped, `R` of stage
        // 1: the byte before is a record's, so the byte is the gap's first, and `F` there is its
        // value at the record before's last byte (`fill_i`).
        if let Some(code) = self.gap_after_record(e)? {
            return Ok(Some(code));
        }
        let Some(i) = (0..self.fills.len()).find(|&i| self.fills[i].xg.is_none() && self.fills[i].eg.is_none() && self.fills[i].within.is_none() && contains_fill(self, e, i)) else { return Ok(None) };
        let (one, none) = (simplify_all(subst_fill(self, e, i, &Expr::Not(Box::new(Expr::Empty)))), simplify_all(subst_fill(self, e, i, &Expr::Empty)));
        let (Some(a), Some(b)) = (self.gap_code(&one, used)?, self.gap_code(&none, used)?) else { return Ok(None) };
        used.insert(i);
        let f = Known::Test(format!("fgap_{i}"));
        let k = |c: String| if c == "false" { Known::No } else { Known::Test(c) };
        Ok(Some(f.clone().and(k(a)).or(f.not().and(k(b))).code()))
    }

    /// A gap mask `prev(F) & prev(C) & R` (`gap_code`) at the gap's first byte `at`, or `None`
    /// where `e` is not one.
    fn gap_after_record(&mut self, e: &Expr) -> Result<Option<String>, String> {
        fn conjuncts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
            match e {
                Expr::And(a, b) => {
                    conjuncts(a, out);
                    conjuncts(b, out);
                }
                _ => out.push(e),
            }
        }
        let mut cs = Vec::new();
        conjuncts(e, &mut cs);
        let prev_of = |c: &Expr| match c {
            Expr::Call(f, args) if f == "prev" && args.len() == 1 => match &args[0] {
                Arg::E(a) => Some(a.clone()),
                _ => None,
            },
            _ => None,
        };
        let (mut fill, mut class, mut rest) = (None, None, Vec::new());
        for c in cs {
            match prev_of(c) {
                Some(a) if fill.is_none() && self.fill_of(&a).is_some() => fill = self.fill_of(&a),
                Some(a) if class.is_none() && self.exact_bytes(&a).is_some_and(|b| (0..256).all(|i| !(b[i] && self.skipped[i]))) => class = Some(a),
                _ => rest.push(c.clone()),
            }
        }
        let (Some(i), Some(c)) = (fill, class) else { return Ok(None) };
        let rest = rest.into_iter().reduce(|a, b| Expr::And(Box::new(a), Box::new(b)));
        if rest.as_ref().is_some_and(|r| self.regional(r)) {
            return Ok(None);
        }
        let r = match rest {
            Some(r) => format!(" && bit(&{}, at)", self.val(&r)?),
            None => String::new(),
        };
        Ok(Some(format!("(s > at && at > 0 && fill_{i} && bit(&{}, at - 1){r})", self.val(&c)?)))
    }

    /// The bytes `e` holds at exactly (a class, or masks of classes), where it is so.
    /// The regions changed: every kept value of `cubes` is forgotten.
    fn forget_cubes(&self) {
        self.region_values.borrow_mut().clear();
        self.kept.borrow_mut().clear();
        self.regional_ids.borrow_mut().clear();
        self.end_names.borrow_mut().clear();
        self.def_ids.borrow_mut().clear();
        self.opener_ids.borrow_mut().clear();
        self.opener_cache.borrow_mut().clear();
        *self.tangles.borrow_mut() = None;
    }

    /// Name `n` was defined, made a class or made regional. The kept values read names only as
    /// `cubes` and `exact_bytes` look them up, so a name neither has looked up, and that no
    /// definition reads, changes none of them; else they are forgotten. The cycles are made again.
    fn forget_name(&self, n: &str) {
        self.region_values.borrow_mut().clear();
        *self.tangles.borrow_mut() = None;
        self.regional_ids.borrow_mut().clear();
        self.end_names.borrow_mut().clear();
        self.def_ids.borrow_mut().clear();
        self.opener_ids.borrow_mut().clear();
        let id = self.name_ids.borrow().get(n).copied();
        let read = id.is_some_and(|id| self.cube_read.borrow().get(id as usize).copied().unwrap_or(false)) || self.defs.iter().any(|(m, d)| m != n && mentions(d, n));
        if read {
            self.forget_cubes();
        }
    }

    /// Whether `cubes` of name `n` may depend on where it is asked from: `n` reaches a cycle of
    /// two names or more through the definitions. `cubes` reads a name being read as anything (its
    /// placeholder), so in such a cycle a name's ways depend on which of the cycle's names was
    /// read first. A name that reads only itself (a carry) meets its placeholder at the same
    /// place wherever it is asked from, and is not tangled.
    fn tangled(&self, n: u32) -> bool {
        if self.tangles.borrow().is_none() {
            let names = self.make_tangles();
            let ids: Vec<u32> = names.iter().map(|m| self.name_id(m)).collect();
            let mut t = vec![false; self.name_strs.borrow().len()];
            ids.iter().for_each(|&i| t[i as usize] = true);
            *self.tangles.borrow_mut() = Some(t);
        }
        // A name not interned when they were made is in no definition, and no cycle.
        self.tangles.borrow().as_ref().is_some_and(|t| t.get(n as usize).copied().unwrap_or(false))
    }

    /// `tangled`'s names: the strongly connected components of the names' reads.
    fn make_tangles(&self) -> std::collections::HashSet<String> {
        fn names_in(e: &Expr, out: &mut Vec<String>) {
            match e {
                Expr::Name(n) => out.push(n.clone()),
                Expr::Empty => {}
                Expr::Not(a) => names_in(a, out),
                Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
                    names_in(a, out);
                    names_in(b, out);
                }
                Expr::Call(_, args) => args.iter().for_each(|a| if let Arg::E(x) = a { names_in(x, out) }),
                Expr::Test { arg, .. } => arg.iter().for_each(|a| names_in(a, out)),
            }
        }
        // Each name's reads, as `cubes` follows them: a definition, or a region's opener.
        let mut reads: HashMap<String, Vec<String>> = HashMap::new();
        for (n, d) in &self.defs {
            let mut v = Vec::new();
            names_in(d, &mut v);
            reads.insert(n.clone(), v);
        }
        for r in &self.kinds {
            let mut v = Vec::new();
            names_in(&r.opener, &mut v);
            reads.insert(format!("o_{}", r.kind), v);
        }
        // The strongly connected components (Tarjan's), iteratively.
        let names: Vec<String> = reads.keys().cloned().collect();
        let index_of: HashMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
        let edges: Vec<Vec<usize>> = names.iter().map(|n| reads[n].iter().filter_map(|m| index_of.get(m.as_str()).copied()).collect()).collect();
        let n = names.len();
        let (mut index, mut low, mut on) = (vec![usize::MAX; n], vec![0; n], vec![false; n]);
        let (mut stack, mut next, mut comp) = (Vec::new(), 0usize, vec![usize::MAX; n]);
        let mut comps = 0;
        for root in 0..n {
            if index[root] != usize::MAX {
                continue;
            }
            let mut work: Vec<(usize, usize)> = vec![(root, 0)];
            while let Some(&(v, i)) = work.last() {
                if i == 0 && index[v] == usize::MAX {
                    index[v] = next;
                    low[v] = next;
                    next += 1;
                    stack.push(v);
                    on[v] = true;
                }
                if i < edges[v].len() {
                    work.last_mut().unwrap().1 += 1;
                    let w = edges[v][i];
                    if index[w] == usize::MAX {
                        work.push((w, 0));
                    } else if on[w] {
                        low[v] = low[v].min(index[w]);
                    }
                    continue;
                }
                work.pop();
                if let Some(&(u, _)) = work.last() {
                    low[u] = low[u].min(low[v]);
                }
                if low[v] == index[v] {
                    while let Some(w) = stack.pop() {
                        on[w] = false;
                        comp[w] = comps;
                        if w == v {
                            break;
                        }
                    }
                    comps += 1;
                }
            }
        }
        let mut size = vec![0usize; comps];
        comp.iter().for_each(|&c| size[c] += 1);
        // The names in a cycle of two or more, and every name that reaches one.
        let mut tangled: Vec<bool> = (0..n).map(|v| size[comp[v]] > 1).collect();
        let mut changed = true;
        while changed {
            changed = false;
            for v in 0..n {
                if !tangled[v] && edges[v].iter().any(|&w| tangled[w]) {
                    tangled[v] = true;
                    changed = true;
                }
            }
        }
        (0..n).filter(|&v| tangled[v]).map(|v| names[v].clone()).collect()
    }

    /// The bytes region `k`'s opener may be at `d` bytes on from its first (`bytes_at`, with a
    /// memo of its own), kept: `shift_before`'s `near` asks it for each way and offset a mask may
    /// hold, and Kotlin's escapes some millions of times.
    fn opener_bytes(&self, k: usize, d: i64) -> Bytes {
        if let Some(b) = self.opener_cache.borrow().get(&(k, d)) {
            return *b;
        }
        let b = self.bytes_at(&self.kinds[k].opener, d, &mut HashMap::new());
        self.opener_cache.borrow_mut().insert((k, d), b);
        b
    }

    /// `cubes` or `exact_bytes` looked up name `n` (`forget_name`).
    fn note_read(&self, n: u32) {
        let mut r = self.cube_read.borrow_mut();
        if r.len() <= n as usize {
            r.resize(n as usize + 1, false);
        }
        r[n as usize] = true;
    }

    /// Name `n`'s id in `shapes`.
    fn name_id(&self, n: &str) -> u32 {
        if let Some(&i) = self.name_ids.borrow().get(n) {
            return i;
        }
        let i = self.name_strs.borrow().len() as u32;
        self.name_strs.borrow_mut().push(n.to_owned());
        self.name_ids.borrow_mut().insert(n.to_owned(), i);
        i
    }

    fn shape_id(&self, s: Shape) -> u32 {
        if let Some(&i) = self.shape_ids.borrow().get(&s) {
            return i;
        }
        let i = self.shapes.borrow().len() as u32;
        self.shapes.borrow_mut().push(s.clone());
        self.shape_ids.borrow_mut().insert(s, i);
        i
    }

    /// `e`'s id: its shape's, its operands interned first.
    fn intern(&self, e: &Expr) -> u32 {
        let s = match e {
            Expr::Empty => Shape::Empty,
            Expr::Name(n) => Shape::Name(self.name_id(n)),
            Expr::Not(a) => Shape::Not(self.intern(a)),
            Expr::And(a, b) => Shape::And(self.intern(a), self.intern(b)),
            Expr::Or(a, b) => Shape::Or(self.intern(a), self.intern(b)),
            Expr::Xor(a, b) => Shape::Xor(self.intern(a), self.intern(b)),
            Expr::Call(f, args) => Shape::Call(
                self.name_id(f),
                args.iter()
                    .map(|a| match a {
                        Arg::E(x) => ArgShape::E(self.intern(x)),
                        Arg::N(k) => ArgShape::N(*k),
                        Arg::S(t) => ArgShape::S(t.as_slice().into()),
                    })
                    .collect(),
            ),
            Expr::Test { .. } => Shape::Test(std::rc::Rc::new(e.clone())),
        };
        self.shape_id(s)
    }

    /// Region `k`'s opener, interned (emptied with `kept`).
    fn opener_id(&self, k: usize) -> u32 {
        if let Some(&i) = self.opener_ids.borrow().get(k) {
            return i;
        }
        let ids: Vec<u32> = self.kinds.iter().map(|r| self.intern(&r.opener)).collect();
        let i = ids[k];
        *self.opener_ids.borrow_mut() = ids;
        i
    }

    /// Name id `n`'s definition `d`, interned (emptied wherever a name changes).
    fn def_id(&self, n: u32, d: &Expr) -> u32 {
        if let Some(&i) = self.def_ids.borrow().get(n as usize)
            && i != u32::MAX
        {
            return i;
        }
        let i = self.intern(d);
        let mut v = self.def_ids.borrow_mut();
        if v.len() <= n as usize {
            v.resize(n as usize + 1, u32::MAX);
        }
        v[n as usize] = i;
        i
    }

    /// `is_end_name` of name `name` (id `n`), kept (emptied wherever a name changes).
    fn is_end_id(&self, n: u32, name: &str) -> bool {
        if let Some(&r) = self.end_names.borrow().get(n as usize)
            && r != 0
        {
            return r == 2;
        }
        let r = self.is_end_name(name);
        let mut v = self.end_names.borrow_mut();
        if v.len() <= n as usize {
            v.resize(n as usize + 1, 0);
        }
        v[n as usize] = if r { 2 } else { 1 };
        r
    }

    /// Shape `id`.
    fn shape(&self, id: u32) -> Shape {
        self.shapes.borrow()[id as usize].clone()
    }

    /// Whether name id `f` is `name`.
    fn is_fn(&self, f: u32, name: &str) -> bool {
        self.name_strs.borrow()[f as usize] == name
    }

    /// `prev`'s or `next`'s operand and its count (`prev` negative), where call `f` of `args` is
    /// one: `exact`, the count a number or none.
    fn shift_of(&self, f: u32, args: &[ArgShape]) -> Option<(u32, i64, bool)> {
        let next = self.is_fn(f, "next");
        if !next && !self.is_fn(f, "prev") {
            return None;
        }
        let ArgShape::E(a) = args.first()? else { return None };
        let (k, exact) = match args.get(1) {
            None => (1, true),
            Some(ArgShape::N(k)) => (*k as i64, true),
            _ => (1, false),
        };
        Some((*a, if next { k } else { -k }, exact))
    }

    /// `regional` of interned expression `id`, kept (emptied wherever a name changes).
    fn regional_id(&self, id: u32) -> bool {
        if let Some(&r) = self.regional_ids.borrow().get(id as usize)
            && r != 0
        {
            return r == 2;
        }
        let r = match self.shape(id) {
            Shape::Name(n) => self.regional.contains(&self.name_strs.borrow()[n as usize]),
            Shape::Empty | Shape::Test(_) => false,
            Shape::Not(a) => self.regional_id(a),
            Shape::And(a, b) | Shape::Or(a, b) | Shape::Xor(a, b) => self.regional_id(a) || self.regional_id(b),
            Shape::Call(_, args) => args.iter().any(|a| matches!(a, ArgShape::E(x) if self.regional_id(*x))),
        };
        let mut v = self.regional_ids.borrow_mut();
        if v.len() <= id as usize {
            v.resize(id as usize + 1, 0);
        }
        v[id as usize] = if r { 2 } else { 1 };
        r
    }

    fn kept_of(&self, id: u32) -> Option<std::rc::Rc<Cubes>> {
        self.kept.borrow().get(id as usize).and_then(|c| c.clone())
    }

    fn keep(&self, id: u32, c: &std::rc::Rc<Cubes>) {
        let mut k = self.kept.borrow_mut();
        if k.len() <= id as usize {
            k.resize(id as usize + 1, None);
        }
        k[id as usize] = Some(c.clone());
    }

    fn exact_bytes(&self, e: &Expr) -> Option<Bytes> {
        self.exact_of(self.intern(e))
    }

    /// The bytes interned expression `id` holds at, where they are all it reads.
    fn exact_of(&self, id: u32) -> Option<Bytes> {
        let s = self.shapes.borrow()[id as usize].clone();
        match s {
            Shape::Empty => Some(Bytes::NONE),
            Shape::Name(n) => {
                self.note_read(n);
                let name = self.name_strs.borrow()[n as usize].clone();
                match self.class_bytes.get(&name) {
                    Some(b) => Some(Bytes::of(b)),
                    None if !self.regional.contains(&name) => self.defs.get(&name).and_then(|d| self.exact_bytes(d)),
                    None => None,
                }
            }
            Shape::Not(a) => self.exact_of(a).map(Bytes::not),
            Shape::And(a, b) => Some(self.exact_of(a)?.and(self.exact_of(b)?)),
            Shape::Or(a, b) => Some(self.exact_of(a)?.or(self.exact_of(b)?)),
            // One byte's text: its class.
            Shape::Call(f, args) if self.name_strs.borrow()[f as usize] == "text" => match &*args {
                [ArgShape::S(t)] if t.len() == 1 => {
                    let mut b = [false; 256];
                    b[t[0] as usize] = true;
                    Some(Bytes::of(&b))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// What a mask of stage 1 is at the bytes `at` of a token: none where it holds at none of
    /// them, every one where it holds exactly at all of them, else `test`.
    fn known_over(&self, e: &Expr, at: &[bool; 256], test: impl FnOnce() -> Option<String>) -> Option<Known> {
        let at = Bytes::of(at);
        let b = self.bytes_at(e, 0, &mut HashMap::new());
        if !at.meets(&b) {
            return Some(Known::No);
        }
        if let Some(x) = self.exact_bytes(e)
            && at.within(&x)
        {
            return Some(Known::Yes);
        }
        // `~X` where no way `X` may hold meets them.
        if let Expr::Not(x) = e
            && !at.meets(&self.bytes_at(x, 0, &mut HashMap::new()))
        {
            return Some(Known::Yes);
        }
        test().map(Known::Test)
    }

    /// `known_over` of `e` at a token's first byte (`sb` its bytes), with `v` its mask: where `e`
    /// is a class, a test of the byte, as the lean lexer's.
    fn known_first(&self, e: &Expr, sb: &[bool; 256], v: Option<&String>) -> Option<Known> {
        let k = self.known_over(e, sb, || v.map(|v| format!("bit(&{v}, s)")))?;
        match (&k, self.exact_bytes(e)) {
            (Known::Test(_), Some(x)) => Some(class_at("s", &x.bools(), sb)),
            _ => Some(k),
        }
    }

    /// `known_over` of `e` over a token's bytes after its first (`tb`), with `v` its mask: over an
    /// operator's few bytes (`Pairs`), where `e` is a class, a test of each byte.
    fn known_tail(&self, e: &Expr, tb: &[bool; 256], rule: &Option<TokenRule>, v: Option<&String>) -> Option<Known> {
        let k = self.known_over(e, tb, || v.map(|v| format!("any_in(&{v}, s + 1, l)")))?;
        let (Known::Test(_), Some(TokenRule::Pairs { pairs, .. })) = (&k, rule) else { return Some(k) };
        let x = self.exact_bytes(e).map(|x| x.bools());
        let most = pairs.iter().map(|p| p.len()).max().unwrap_or(1);
        let mut t = Known::No;
        for k in 1..most {
            // The pairs' bytes there, and at the byte before.
            let (mut at, mut before) = ([false; 256], [false; 256]);
            for p in pairs.iter().filter(|p| p.len() > k) {
                at[usize::from(p[k])] = true;
                before[usize::from(p[k - 1])] = true;
            }
            let here = if k == 1 { "l > s".to_owned() } else { format!("l >= s + {k}") };
            let test = match &x {
                Some(x) => class_at(&format!("s + {k}"), x, &at),
                None => {
                    let mut ctx = Ctx::of(at);
                    ctx.0[3] = before.into();
                    if !self.may_hold(e, &ctx) {
                        continue;
                    }
                    Known::Test(format!("bit(&{}, s + {k})", v?))
                }
            };
            t = t.or(Known::Test(here).and(test));
        }
        Some(t)
    }

    /// The fills made of the regions the loop can keep (`LoopFill`): `fill(X, E)` or
    /// `fill(prev(X), E)`, where `X` holds in no region and `E` in none after its start, `E`
    /// at no skipped byte, and each is the same over a token of code's bytes after its start.
    fn find_loop_fills(&mut self, rows: &[(usize, &Stmt)], exprs: &[(Option<String>, Expr)], escapes: &[Expr]) -> Result<(), String> {
        let n = self.opens.as_ref().map_or(0, Vec::len);
        let mut seen: Vec<String> = Vec::new();
        // A mask of the regions a fill or an escape reads at the byte before (`prev(M)`, as `r_first`'s `prev(code)`):
        // the loop keeps it as a fill's `X` is kept, at each token's last byte and before the next token
        // (`xl_I`, `xs_I`), by `fill(prev(M), empty)`, whose own value nothing reads.
        let mut before: Vec<(Option<String>, Expr)> = Vec::new();
        for e in exprs.iter().map(|(_, e)| e).filter(|e| matches!(e, Expr::Call(f, _) if f == "fill")).chain(escapes) {
            {
                let mut ms = Vec::new();
                self.regional_prevs(e, &mut ms, 0);
                for m in ms {
                    let kept = Expr::Call("fill".to_owned(), vec![Arg::E(Expr::Call("prev".to_owned(), vec![Arg::E(Expr::Name(m))])), Arg::E(Expr::Empty)]);
                    if !before.iter().any(|(_, b)| *b == kept) {
                        before.push((None, kept));
                    }
                }
            }
        }
        let only_x: Vec<String> = before.iter().map(|(_, e)| format!("{e:?}")).collect();
        let exprs: Vec<(Option<String>, Expr)> = before.into_iter().chain(exprs.iter().cloned()).collect();
        for (name, e) in &exprs {
            let Expr::Call(f, args) = e else { continue };
            let key = format!("{e:?}");
            if f != "fill" || seen.contains(&key) || !self.regional(e) {
                continue;
            }
            seen.push(key.clone());
            let [Arg::E(start), Arg::E(stop)] = args.as_slice() else { continue };
            let (prev, x) = match start {
                Expr::Call(p, pa) if p == "prev" && pa.len() == 1 => match &pa[0] {
                    Arg::E(a) => (true, a.clone()),
                    _ => continue,
                },
                // `prev(X, j)` is `prev(prev(X, j - 1))`.
                Expr::Call(p, pa) if p == "prev" && pa.len() == 2 => match (&pa[0], &pa[1]) {
                    (Arg::E(a), Arg::N(1)) => (true, a.clone()),
                    (Arg::E(a), Arg::N(2)) => (true, Expr::Call("prev".into(), vec![Arg::E(a.clone())])),
                    (Arg::E(a), Arg::N(j)) => (true, Expr::Call("prev".into(), vec![Arg::E(a.clone()), Arg::N(j - 1)])),
                    _ => continue,
                },
                a => (false, a.clone()),
            };
            if !prev && self.within_fill(&key, name, e, &x, stop, rows)? {
                continue;
            }
            let (Some(x0), Some(e0)) = (self.in_region(&x, None, 0), self.in_region(stop, None, 0)) else { continue };
            if self.regional(&x0) || self.regional(&e0) {
                continue;
            }
            let skipped = self.skipped;
            let Some(xg) = self.in_region_of(&x, None, 0, &Ctx::of(skipped), &mut HashMap::new()) else { continue };
            if self.regional(&xg) {
                continue;
            }
            let eb = self.bytes_at(&e0, 0, &mut HashMap::new());
            let eg = if (0..256).any(|i| eb[i] && skipped[i]) {
                // A stop at a skipped byte: read over the gap, where no start is.
                if !matches!(xg, Expr::Empty) {
                    continue;
                }
                let Some(g) = self.in_region_of(stop, None, 0, &Ctx::of(skipped), &mut HashMap::new()) else { continue };
                if self.regional(&g) {
                    continue;
                }
                Some((self.val(&g)?, self.exact_bytes(&g).is_some_and(|b| (0..256).all(|i| !skipped[i] || b[i]))))
            } else {
                None
            };
            let (eg, eg_all) = match eg {
                Some((g, a)) => (Some(g), a),
                None => (None, false),
            };
            let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
            let all = |v: Option<Expr>| matches!(v.map(simplify_all), Some(Expr::Not(b)) if matches!(*b, Expr::Empty));
            // `X` in no region, or at a region's opener alone where the loop knows it at a token's first byte
            // (`at_start`: of the bytes there, and of the fills it keeps at the byte before).
            let mut x_open: Vec<Option<String>> = vec![None; n];
            for (k, xo) in x_open.iter_mut().enumerate() {
                if !prev && (1..3).all(|part| none(self.in_region(&x, Some(k), part))) {
                    match self.in_region(&x, Some(k), 0) {
                        Some(Expr::Empty) => {}
                        Some(v) => *xo = self.opener_start(k, &v)?,
                        // The byte before the opener may be a region's: `X` as the loop knows it at the token's first byte.
                        None => *xo = self.opener_start(k, &x)?,
                    }
                }
            }
            if !(0..n).all(|k| x_open[k].is_some() || (0..3).all(|part| none(self.in_region(&x, Some(k), part)))) {
                continue;
            }
            // In each region, `E` at none of its bytes after the first (the fill stays), or at all
            // of them (it is none after the first).
            let dies: Vec<bool> = (0..n).map(|k| !(1..3).all(|part| none(self.in_region(stop, Some(k), part))) && (0..3).all(|part| all(self.in_region(stop, Some(k), part)))).collect();
            if !(0..n).all(|k| dies[k] || (1..3).all(|part| none(self.in_region(stop, Some(k), part)))) {
                continue;
            }
            let i = self.fills.len();
            let (xv, ev) = (if matches!(x0, Expr::Empty) { None } else { Some(self.val(&x0)?) }, if matches!(e0, Expr::Empty) { None } else { Some(self.val(&e0)?) });
            let s_at = |xs: Known| if prev { Known::Test(format!("xs_{i}")) } else { xs };
            let carry = Known::Test(format!("fs_{i}"));
            let mut codes = Vec::new();
            let mut info = Vec::new();
            let mut ok = true;
            // The rows whose values read their kind's assumptions.
            // The rows whose values read their kind's assumptions, and whether one of the starts' not proved.
            let mut assumed_rows: Vec<(usize, String, bool)> = Vec::new();
            let (e0_, x0_) = (e0.clone(), x0.clone());
            for (row, st) in rows {
                let Stmt::Token { kind, start, last, rule, .. } = st else { continue };
                if matches!(rule, Some(TokenRule::Inside(..))) {
                    continue;
                }
                // A start is never a skipped byte; its bytes as the grammar assumes them at starts.
                let sb = self.bytes_at(&self.start_assumed(start), 0, &mut HashMap::new());
                let sb: [bool; 256] = std::array::from_fn(|i| sb[i] && !self.skipped[i]);
                let regions: Vec<(Known, usize)> = match rule {
                    Some(TokenRule::Read(rs)) => rs.iter().filter_map(|r| self.kinds.iter().position(|q| q.kind == r.kind).map(|k| (if rs.len() > 1 { Known::Test(format!("open == {k}")) } else { Known::Yes }, k))).collect(),
                    Some(TokenRule::ReadParts(rs, _)) => match Self::row_region(start, rs).and_then(|r| self.kinds.iter().position(|q| q.kind == r.kind)) {
                        Some(k) => vec![(Known::Yes, k)],
                        None => {
                            ok = false;
                            break;
                        }
                    },
                    _ => Vec::new(),
                };
                let (fl, xl) = if !regions.is_empty() {
                    // A region token: `X` at none of its bytes, `E` at its start only, or at all of
                    // them.
                    let mut v = Known::No;
                    let mut v_s = Known::No;
                    let row_dies = regions.iter().all(|r| dies[r.1]);
                    for (cond, k) in regions {
                        // At its opener's byte.
                        let ob = self.bytes_at(&self.kinds[k].opener.clone(), 0, &mut HashMap::new());
                        let sb: [bool; 256] = std::array::from_fn(|i| sb[i] && ob[i]);
                        // `E` at the opener: of its bytes there, or as the loop knows it at a token's first
                        // byte (`at_start`) where the byte before may be a region's.
                        let es = match self.in_region(stop, Some(k), 0) {
                            Some(es) => Ok(es),
                            None => match self.opener_start(k, stop)? {
                                Some(t) => Err(Known::Test(t)),
                                None => {
                                    ok = false;
                                    break;
                                }
                            },
                        };
                        let es = match es {
                            Err(t) => Some(t),
                            Ok(es) if self.regional(&es) => None,
                            Ok(es) => {
                            let ev = if matches!(es, Expr::Empty) { String::new() } else { self.val(&es)? };
                            self.known_over(&es, &sb, || Some(format!("bit(&{ev}, s)")))
                            }
                        };
                        let Some(es) = es else {
                            ok = false;
                            break;
                        };
                        let xk = match &x_open[k] {
                            Some(t) if t == "true" => Known::Yes,
                            Some(t) if t == "false" => Known::No,
                            Some(t) => Known::Test(t.clone()),
                            None => Known::No,
                        };
                        let fk = s_at(xk).or(es.not().and(carry.clone()));
                        v_s = v_s.or(cond.clone().and(fk.clone()));
                        v = v.or(cond.and(if !dies[k] {
                            fk
                        } else if self.read_never_one_byte(rule, k) {
                            Known::No
                        } else {
                            fk.and(Known::Test("l == s".to_owned()))
                        }));
                    }
                    info.push(RowFill { row: *row, at_s: v_s, at_l: v.clone(), tail_starts: false, tail_stop: Known::No, region: true, dies: row_dies });
                    (v, Known::No)
                } else {
                    // A token of code: `X` and `E` stage 1's over its bytes, as the token's kind's assumptions
                    // read them (a test build checks the value where they are not proved).
                    let tb = self.row_tail_bytes(kind, rule, last);
                    let has_tail = (0..256).any(|i| tb[i]);
                    let bit = |v: &Option<String>, at: &str| v.as_ref().map(|v| format!("bit(&{v}, {at})"));
                    // At the first byte, the assumptions of the byte itself; after it, of the byte before too
                    // (a `prev` there reads the token's).
                    let (e0f, x0f) = (self.kind_read(kind, &e0, false), self.kind_read(kind, &x0, false));
                    let (e0, x0) = (self.kind_read(kind, &e0, true), self.kind_read(kind, &x0, true));
                    if e0 != e0_ || x0 != x0_ || e0f != e0_ || x0f != x0_ {
                        assumed_rows.push((*row, kind.clone(), false));
                    }
                    let xb = self.bytes_at(&x0, 0, &mut HashMap::new());
                    let (Some(es), Some(xs)) = (self.known_first(&e0f, &sb, ev.as_ref()), self.known_first(&x0f, &sb, xv.as_ref())) else {
                        ok = false;
                        break;
                    };
                    // `X` a part of the row's start (`int_at = num_start & …`): it holds at the first byte.
                    let xs = match (&xs, self.in_region(start, None, 0)) {
                        (Known::Test(_), Some(st)) => {
                            let (mut xf, mut sf) = (Vec::new(), Vec::new());
                            or_and(&x0f, &mut xf);
                            or_and(&st, &mut sf);
                            if !xf.is_empty() && xf.iter().all(|f| sf.contains(f)) { Known::Yes } else { xs }
                        }
                        _ => xs,
                    };
                    let fs = s_at(xs.clone()).or(es.not().and(carry.clone()));
                    if !has_tail {
                        info.push(RowFill { row: *row, at_s: fs.clone(), at_l: fs.clone(), tail_starts: false, tail_stop: Known::No, region: false, dies: false });
                        (fs, xs)
                    } else {
                        let Some(et) = self.known_tail(&e0, &tb, rule, ev.as_ref()) else {
                            ok = false;
                            break;
                        };
                        let all: [bool; 256] = std::array::from_fn(|i| sb[i] || tb[i]);
                        // `X` over the token's bytes after its first, the byte before each one of the token's: none
                        // there, where so (as `num_start`'s `~prev(w)` in a name).
                        let mut at_tail = Ctx::of(tb);
                        at_tail.0[3] = all.into();
                        let x_tail_none = matches!(self.in_region_of(&x, None, 0, &at_tail, &mut HashMap::new()), Some(Expr::Empty));
                        // For `prev(X)`, `X` over the token's bytes but its last (a fill starting after one
                        // of them): at its first byte, as the row's start reads the bytes about it, and after
                        // it, where the bytes about it are the token's. The byte after is one of the token's.
                        let none_at = |g: &Gen, e: &Expr, ctx: &Ctx| {
                            let Some(v) = g.in_region_of(e, None, 0, ctx, &mut HashMap::new()) else { return false };
                            matches!(v, Expr::Empty) || (!g.regional(&v) && !g.may_hold(&v, ctx))
                        };
                        let mut start_unproved = false;
                        let x_before_last_none = prev && {
                            let mut first = Ctx::of(sb);
                            first.0[5] = tb.into();
                            let mut after = Ctx::of(tb);
                            after.0[3] = all.into();
                            after.0[5] = tb.into();
                            // Or the grammar assumes it none at starts (`assume … at starts M = empty`).
                            let assumed = self.x.assumed.iter().find(|(sc, m, a, _)| sc.is_none() && matches!(a, Expr::Empty) && self.in_region(&Expr::Name(m.clone()), None, 0) == self.in_region(&x, None, 0));
                            if let Some((.., proved)) = assumed
                                && !proved
                            {
                                start_unproved = true;
                            }
                            (assumed.is_some() || none_at(self, &Expr::And(Box::new(x.clone()), Box::new(start.clone())), &first)) && none_at(self, &x, &after)
                        };
                        if x_before_last_none && start_unproved {
                            assumed_rows.push((*row, kind.clone(), true));
                        }
                        let tbx: [bool; 256] = if x_tail_none { [false; 256] } else { tb };
                        let over = |b: &[bool; 256], code: String| if (0..256).any(|i| b[i] && xb[i]) { Known::Test(code) } else { Known::No };
                        let xv_ = xv.clone().unwrap_or_default();
                        // `X` at the token's last byte: of the bytes there where it is the same at each.
                        let xt = match self.known_over(&x0, &tb, || bit(&xv, "l")) {
                            Some(k @ (Known::Yes | Known::No)) => k,
                            _ => over(&tb, format!("bit(&{xv_}, l)")),
                        };
                        let ft = match (&et, prev) {
                            (Known::Yes, true) => over(&all, format!("bit(&{xv_}, l - 1)")),
                            (Known::Yes, false) => xt.clone(),
                            (Known::No, true) if x_before_last_none => fs.clone(),
                            (Known::No, true) => fs.clone().or(over(&all, format!("any_in(&{xv_}, s, l - 1)"))),
                            (Known::No, false) => fs.clone().or(over(&tbx, format!("any_in(&{xv_}, s + 1, l)"))),
                            // A stop over some of its bytes: from the last, or the first byte's.
                            (Known::Test(_), _) => {
                                let ev_ = ev.clone().unwrap_or_default();
                                let (after, none) = if prev && x_before_last_none {
                                    (Known::No, fs.clone())
                                } else if prev {
                                    (over(&all, format!("any_in(&{xv_}, q - 1, l - 1)")), fs.clone().or(over(&all, format!("any_in(&{xv_}, s, l - 1)"))))
                                } else {
                                    (over(&tb, format!("any_in(&{xv_}, q, l)")), fs.clone().or(over(&tb, format!("any_in(&{xv_}, s + 1, l)"))))
                                };
                                let v = match after {
                                    // Nothing starts after the last stop: none where one is.
                                    Known::No => et.clone().not().and(none),
                                    after => Known::Test(format!("match last_in(&{ev_}, s + 1, l) {{ Some(q) => {}, None => {} }}", after.code(), none.code())),
                                };
                                // A run's bytes: where the run is read forward, it keeps the fill as it reads them
                                // (`run_fill`), from its value at the first byte.
                                // `X` and `E` as the token's kind reads them over its bytes.
                                match (&v, rule, prev) {
                                    (Known::Test(t), Some(TokenRule::Run(_)), false) if !matches!(x0, Expr::Empty) && !matches!(e0, Expr::Empty) => {
                                        let (xm, em) = (self.val(&x0)?, self.val(&e0)?);
                                        Known::Test(format!("run_fill(&{xm}, &{em}, {}, {t})", fs.code()))
                                    }
                                    _ => v,
                                }
                            }
                        };
                        let tail_starts = (0..256).any(|i| (if prev { all[i] } else { tbx[i] }) && xb[i]);
                        let pick = |a: Known, b: Known| {
                            let (a, b) = (a.code(), b.code());
                            if a == b { if a == "true" { Known::Yes } else if a == "false" { Known::No } else { Known::Test(a) } } else { Known::Test(format!("if l > s {{ {a} }} else {{ {b} }}")) }
                        };
                        // The fill's mask as the kind assumes it at the token's bytes (`in integer_literal as_run = empty`):
                        // its value at the last byte.
                        let assumed = self.x.assumed.iter().find(|a| a.0.as_deref() == Some(kind.as_str()) && (name.as_deref() == Some(a.1.as_str()) || self.defs.get(&a.1) == Some(e))).map(|a| &a.2);
                        // Not proved: a test build checks the fill against its mask, as the other reads of the assumptions.
                        if matches!(assumed, Some(Expr::Empty)) || matches!(assumed, Some(Expr::Not(a)) if matches!(**a, Expr::Empty)) {
                            assumed_rows.push((*row, kind.clone(), false));
                        }
                        let fl = match assumed {
                            Some(Expr::Empty) => Known::No,
                            Some(Expr::Not(a)) if matches!(**a, Expr::Empty) => Known::Yes,
                            _ => pick(ft, fs.clone()),
                        };
                        info.push(RowFill { row: *row, at_s: fs, at_l: fl.clone(), tail_starts, tail_stop: et, region: false, dies: false });
                        (fl, pick(xt, xs))
                    }
                };
                codes.push((*row, fl.code(), xl.code()));
            }
            if !ok {
                continue;
            }
            // Read as the kind's assumptions read it, not proved: a test build checks it against the mask. One
            // line: the unread masks' lines are dropped whole.
            if !assumed_rows.is_empty() {
                let fv = self.val(e)?;
                let mut done: Vec<usize> = Vec::new();
                for (row, kind, starts) in &assumed_rows {
                    let proved = !starts && self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind.as_str())).all(|a| a.3);
                    if let Some(c) = codes.iter_mut().find(|c| c.0 == *row)
                        && !proved
                        && !done.contains(row)
                    {
                        done.push(*row);
                        c.1 = format!("{{ let f = {}; #[cfg(feature = \"test-hooks\")] assert_eq!(f, bit(&{fv}, l), \"assume in {kind}: `{}` at the token's last byte {{l}}\"); f }}", c.1, self.brief(e));
                    }
                }
            }
            // `X` at every skipped byte: true over any gap.
            let xg_all = matches!(&xg, Expr::Not(a) if matches!(**a, Expr::Empty));
            let xg = if matches!(xg, Expr::Empty) { None } else { Some(self.val(&xg)?) };
            let start0 = if prev { Expr::Call("prev".into(), vec![Arg::E(x0.clone())]) } else { x0.clone() };
            let only_x = only_x.contains(&key);
            self.fills.push(LoopFill { name: name.clone(), key, shown: show(e), prev, x, xg, eg, eg_all, within: None, only_x, xg_all, rows: codes, info, start0, stop0: e0.clone() });
            // What `in_region_of` read has changed.
            self.region_values.get_mut().clear();
        }
        self.x_only_rows(rows);
        Ok(())
    }

    /// A row's start as the grammar assumes it at starts (`assume … at starts m = e`).
    fn start_assumed(&self, start: &Expr) -> Expr {
        match start {
            Expr::Name(n) => match self.x.assumed.iter().find(|(sc, m, _, _)| sc.is_none() && m == n) {
                Some((_, _, a, _)) => a.clone(),
                None => start.clone(),
            },
            _ => start.clone(),
        }
    }

    /// `e`'s terms by name: a name whose definition is a union, its terms.
    fn named_terms(&self, e: &Expr, out: &mut Vec<Expr>, depth: usize) {
        match e {
            Expr::Or(a, b) => {
                self.named_terms(a, out, depth + 1);
                self.named_terms(b, out, depth + 1);
            }
            Expr::Name(n) if depth < 16 && matches!(self.defs.get(n), Some(Expr::Or(..))) => {
                let d = self.defs[n].clone();
                self.named_terms(&d, out, depth + 1);
            }
            Expr::Empty => {}
            e => out.push(e.clone()),
        }
    }

    /// The masks the loop keeps for their `X` alone, at a token of code's last byte, by its row (once
    /// every fill is found): true where a term of `X` is a term of the row's run (a run holds at its
    /// last byte), a fill the loop keeps where the token neither starts nor stops it (its value at the
    /// start), none where a term holds at none of the token's bytes; each as the token's kind's
    /// assumptions read it. Else as found.
    fn x_only_rows(&mut self, rows: &[(usize, &Stmt)]) {
        for i in 0..self.fills.len() {
            if !self.fills[i].only_x {
                continue;
            }
            for (row, st) in rows {
                let Stmt::Token { kind, start, last, rule, .. } = st else { continue };
                if matches!(rule, Some(TokenRule::Inside(..) | TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                    continue;
                }
                let Some(k) = self.fills[i].rows.iter().position(|r| r.0 == *row) else { continue };
                let x = self.fills[i].x.clone();
                if let Some(xl) = self.x_at_last(kind, start, last, rule, *row, &x) {
                    // Read as the kind's assumptions read it, not proved: a test build checks it against the mask.
                    let proved = self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind.as_str())).all(|a| a.3);
                    self.fills[i].rows[k].2 = match (proved, self.val(&x)) {
                        // One line: the unread masks' lines are dropped whole.
                        (false, Ok(v)) => format!("{{ let x = {}; #[cfg(feature = \"test-hooks\")] assert_eq!(x, bit(&{v}, l), \"assume in {kind}: `{}` at the token's last byte {{l}}\"); x }}", xl.code(), self.brief(&x)),
                        _ => xl.code(),
                    };
                }
            }
        }
    }

    /// `x_only_rows`' value of `x` at the last byte of a token of row `row`, where it knows it.
    fn x_at_last(&mut self, kind: &str, start: &Expr, last: &Option<Expr>, rule: &Option<TokenRule>, row: usize, x: &Expr) -> Option<Known> {
        let mut terms = Vec::new();
        self.named_terms(&simplify_all(self.kind_names_of(kind, x, 0, true, false)), &mut terms, 0);
        let mut run = Vec::new();
        if let Some(TokenRule::Run(r)) = rule {
            self.named_terms(r, &mut run, 0);
        }
        if terms.iter().any(|t| run.contains(t)) {
            return Some(Known::Yes);
        }
        // Assumed of every byte of the token (`assume … in KIND x = ~empty`).
        if matches!(simplify_all(self.kind_names(kind, x, 0, false)), Expr::Not(a) if *a == Expr::Empty) {
            return Some(Known::Yes);
        }
        let tb = self.row_tail_bytes(kind, rule, last);
        let sb = self.bytes_at(&self.start_assumed(start), 0, &mut HashMap::new());
        let all: [bool; 256] = std::array::from_fn(|i| (sb[i] && !self.skipped[i]) || tb[i]);
        let mut at_tail = Ctx::of(tb);
        at_tail.0[3] = all.into();
        let none_at = |g: &Gen, e: &Expr, ctx: &Ctx| {
            let Some(v) = g.in_region_of(&simplify_all(g.kind_names(kind, e, 0, true)), None, 0, ctx, &mut HashMap::new()) else { return false };
            !g.regional(&v) && g.cubes(&v, &mut HashMap::new()).iter().all(|c| !c.iter().all(|(o, b)| ctx.at(*o).meets(b)))
        };
        let mut v = Known::No;
        for t in &terms {
            if let Some(j) = self.fill_of(t).filter(|&j| !self.fills[j].only_x && self.fills[j].within.is_none()) {
                let r = self.fills[j].info.iter().find(|r| r.row == row)?;
                let Expr::Call(_, fa) = t else { return None };
                let [Arg::E(fs), Arg::E(fe)] = fa.as_slice() else { return None };
                if r.region || (tb.iter().any(|&b| b) && !none_at(self, fs, &at_tail)) {
                    return None;
                }
                if !tb.iter().any(|&b| b) || none_at(self, fe, &at_tail) {
                    v = v.or(r.at_s.clone());
                } else if !self.exact_bytes(&simplify_all(self.kind_names(kind, fe, 0, true))).is_some_and(|x| Bytes::of(&tb).within(&x)) {
                    // Stopped at every byte after the first: none at the last.
                    return None;
                }
            } else if !none_at(self, t, &Ctx::of(all)) {
                return None;
            }
        }
        Some(v)
    }

    /// `fill(F & Y, ~F [| Z])` for a fill `F` the loop keeps and `Y`, `Z` of stage 1: each of
    /// `F`'s runs from its first `Y`, to a `Z`. It is none where `F` is, so over a gap it is its
    /// value at the token before's last byte while `F` holds; at a token's first byte `F & (Y |
    /// before & ~Z)`; over the token's bytes after, where no `F` starts and no `Z` is, `F` at its
    /// last byte and `Y` over them or its first byte's. `Z` holds at no skipped byte.
    fn within_fill(&mut self, key: &str, name: &Option<String>, e: &Expr, x: &Expr, stop: &Expr, rows: &[(usize, &Stmt)]) -> Result<bool, String> {
        // The stop's terms: `~F`, and the others `Z`.
        let mut terms = Vec::new();
        let mut todo = vec![stop];
        while let Some(t) = todo.pop() {
            match t {
                Expr::Or(a, b) => {
                    todo.push(b);
                    todo.push(a);
                }
                t => terms.push(t),
            }
        }
        let Some(fi) = terms.iter().position(|t| matches!(t, Expr::Not(f) if self.fill_of(f).is_some())) else { return Ok(false) };
        let Expr::Not(f) = terms.remove(fi) else { return Ok(false) };
        let Some(j) = self.fill_of(f) else { return Ok(false) };
        let z = terms.into_iter().cloned().reduce(|a, b| Expr::Or(Box::new(a), Box::new(b)));
        if z.as_ref().is_some_and(|z| self.regional(z)) {
            return Ok(false);
        }
        let zb = z.as_ref().map_or(Bytes::NONE, |z| self.bytes_at(z, 0, &mut HashMap::new()));
        if (0..256).any(|b| zb[b] && self.skipped[b]) {
            return Ok(false);
        }
        let zv = match &z {
            Some(z) => Some(self.val(z)?),
            None => None,
        };
        let y = match x {
            Expr::And(a, b) if self.fill_of(a) == Some(j) => b,
            Expr::And(a, b) if self.fill_of(b) == Some(j) => a,
            _ => return Ok(false),
        };
        if self.regional(y) || self.fills[j].xg.is_some() {
            return Ok(false);
        }
        let yb = self.bytes_at(y, 0, &mut HashMap::new());
        if (0..256).any(|b| yb[b] && self.skipped[b]) {
            return Ok(false);
        }
        let yv = if matches!(**y, Expr::Empty) { None } else { Some(self.val(y)?) };
        let i = self.fills.len();
        let carry = Known::Test(format!("fs_{i}"));
        let mut codes = Vec::new();
        let mut info = Vec::new();
        for (row, st) in rows {
            let Stmt::Token { kind, start, last, rule, .. } = st else { continue };
            if matches!(rule, Some(TokenRule::Inside(..))) {
                continue;
            }
            let Some(fr) = self.fills[j].info.iter().find(|r| r.row == *row) else { return Ok(false) };
            let (f_s, f_l, region, dies, tail_starts, tail_stop) = (fr.at_s.clone(), fr.at_l.clone(), fr.region, fr.dies, fr.tail_starts, fr.tail_stop.clone());
            // `F` at the last byte: the row has set `fill_J` (the fills' rows run in order).
            let f_l = match f_l {
                Known::Test(_) => Known::Test(format!("fill_{j}")),
                k => k,
            };
            let sb = self.bytes_at(start, 0, &mut HashMap::new());
            let sb: [bool; 256] = std::array::from_fn(|b| sb[b] && !self.skipped[b]);
            let Some(ys) = self.known_first(y, &sb, yv.as_ref()) else { return Ok(false) };
            // The stop `Z` at the first byte, and none over the bytes after.
            let zs = match &z {
                Some(z) => match self.known_first(z, &sb, zv.as_ref()) {
                    Some(k) => k,
                    None => return Ok(false),
                },
                None => Known::No,
            };
            // `Z` over the bytes after the first (a `->`'s `>`, a `..<`'s `<`): tested there. A
            // `Y` there comes after every `Z` there, and starts the fill again.
            let z_tail = match (&z, region) {
                (Some(z), false) => {
                    let tb = self.row_tail_bytes(kind, rule, last);
                    match self.known_tail(z, &tb, rule, zv.as_ref()) {
                        Some(Known::No) => None,
                        Some(k) => {
                            let yt = self.known_tail(y, &tb, rule, yv.as_ref()).unwrap_or(Known::No);
                            Some((k, yt))
                        }
                        None => return Ok(false),
                    }
                }
                _ => None,
            };
            let g_s = f_s.clone().and(ys.or(carry.clone().and(zs.not())));
            let g_l = if region {
                if !dies {
                    return Ok(false);
                }
                let k = match rule {
                    Some(TokenRule::Read(rs)) if rs.len() == 1 => self.kinds.iter().position(|q| q.kind == rs[0].kind),
                    Some(TokenRule::ReadParts(rs, _)) => Self::row_region(start, rs).and_then(|r| self.kinds.iter().position(|q| q.kind == r.kind)),
                    _ => None,
                };
                if k.is_some_and(|k| self.read_never_one_byte(rule, k)) { Known::No } else { g_s.clone().and(Known::Test("l == s".to_owned())) }
            } else {
                let tb = self.row_tail_bytes(kind, rule, last);
                if !(0..256).any(|b| tb[b]) {
                    g_s.clone()
                } else if !tail_starts {
                    let Some(yt) = self.known_tail(y, &tb, rule, yv.as_ref()) else { return Ok(false) };
                    f_l.clone().and(g_s.clone().or(yt))
                } else if matches!(self.known_over(y, &tb, || None), Some(Known::No)) {
                    // A start of `F` may be over them, and no `Y`: the first byte's while `F` holds,
                    // that is while no byte stops it but starts it.
                    if matches!(tail_stop, Known::No) {
                        g_s.clone()
                    } else {
                        let kill = Expr::And(Box::new(self.fills[j].stop0.clone()), Box::new(Expr::Not(Box::new(self.fills[j].start0.clone()))));
                        let kill = self.val(&kill)?;
                        g_s.clone().and(Known::Test(format!("!any_in(&{kill}, s + 1, l)")))
                    }
                } else {
                    return Ok(false);
                }
            };
            let g_l = match z_tail {
                Some((zt, yt)) => g_l.and(zt.not()).or(f_l.clone().and(yt)),
                None => g_l,
            };
            info.push(RowFill { row: *row, at_s: g_s, at_l: g_l.clone(), tail_starts: false, tail_stop: Known::No, region, dies });
            codes.push((*row, g_l.code(), Known::No.code()));
        }
        self.fills.push(LoopFill { name: name.clone(), key: key.to_owned(), shown: show(e), prev: false, x: x.clone(), xg: None, eg: None, eg_all: false, within: Some(j), only_x: false, xg_all: false, rows: codes, info, start0: (**y).clone(), stop0: z.unwrap_or(Expr::Empty) });
        // What `in_region_of` read has changed.
        self.region_values.get_mut().clear();
        Ok(true)
    }

    /// `e` in one part of a token that reads region `k` (decision 0556's step B): at its start
    /// (`part` 0), after it to the closer (1), over the closer (2); and outside every region token
    /// (`k` none). There the regions' masks are known: a region's opener holds at its start, its
    /// fill from there to the closer, the hidden bytes after its start through its closer, none
    /// of them outside. `None`: `e` reads one of them shifted or carried.
    fn in_region(&self, e: &Expr, k: Option<usize>, part: u8) -> Option<Expr> {
        let v = self.in_region_of(e, k, part, &Ctx::all(), &mut HashMap::new());
        // The body where it is one mask over its bytes at each offset.
        if v.is_none() && part == 1 && k.is_some() {
            let k = k?;
            let parts = self.body_parts(e, k)?;
            // From 5 on; at an offset before, the same, or none where it holds at none of the
            // opener's bytes there.
            let late = parts.last()?.clone();
            let key = format!("{late:?}");
            if parts.iter().enumerate().all(|(i, p)| format!("{p:?}") == key || matches!(p, Expr::Empty) && !self.fits_opener(&late, k, i as i64 + 1)) {
                return Some(late);
            }
        }
        v
    }

    /// Whether a way `e` may hold (its `cubes`) fits the bytes of a token of region `k`'s opener,
    /// at byte `q` after the token's first.
    fn fits_opener(&self, e: &Expr, k: usize, q: i64) -> bool {
        let Some(r) = self.kinds.get(k) else { return true };
        let mut memo = HashMap::new();
        let at: Vec<Bytes> = (0..4).map(|d| self.bytes_at(&r.opener, d, &mut memo)).collect();
        self.cubes(e, &mut memo).iter().any(|c| c.iter().all(|(o, b)| usize::try_from(q + o).ok().and_then(|d| at.get(d)).is_none_or(|x| x.meets(b))))
    }

    /// Whether a way `e` may hold fits the bytes of region `k`'s closer, at its byte `rr`.
    fn fits_closer(&self, e: &Expr, k: usize, rr: i64) -> bool {
        let Some(r) = self.kinds.get(k) else { return true };
        let mut memo = HashMap::new();
        let cubes = self.cubes(e, &mut memo);
        // Each closer over its own bytes: byte `rr` is a closer's only where it has more than
        // `rr` (decision 0699). `str2`'s `"` is one byte, its `$${` two: the byte after a `"`
        // is no closer's, and may be a name's letter.
        let mut alts = vec![(r.closer.clone(), i64::from(r.bytes))];
        if let Some((c2, m)) = &r.or {
            alts.push((c2.clone(), i64::from(*m)));
        }
        alts.iter().filter(|(_, n)| rr < (*n).max(1)).any(|(c, _)| {
            let at: Vec<Bytes> = (0..4).map(|d| self.bytes_at(c, d, &mut memo)).collect();
            cubes.iter().any(|cube| cube.iter().all(|(o, b)| usize::try_from(rr + o).ok().and_then(|d| at.get(d)).is_none_or(|x| x.meets(b))))
        })
    }

    /// The classes a mask of stage 1 reads, through the masks it names.
    fn classes_read(&self, e: &Expr, out: &mut std::collections::BTreeSet<String>) {
        match e {
            Expr::Name(n) if self.class_bytes.contains_key(n) => {
                out.insert(n.clone());
            }
            Expr::Name(n) => {
                if let Some(d) = self.defs.get(n) {
                    self.classes_read(d, out);
                }
            }
            Expr::Not(a) => self.classes_read(a, out),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
                self.classes_read(a, out);
                self.classes_read(b, out);
            }
            Expr::Call(_, args) => {
                for a in args {
                    if let Arg::E(x) = a {
                        self.classes_read(x, out);
                    }
                }
            }
            Expr::Empty | Expr::Test { .. } => {}
        }
    }

    /// The bytes' atoms: one byte of each set of bytes every class holds alike at.
    fn atoms(&self) -> Vec<u8> {
        let mut seen: HashMap<Vec<bool>, u8> = HashMap::new();
        let mut out = Vec::new();
        for b in 0..=255u8 {
            let sig: Vec<bool> = self.class_bytes.values().map(|c| c[usize::from(b)]).collect();
            if let std::collections::hash_map::Entry::Vacant(v) = seen.entry(sig) {
                v.insert(b);
                out.push(b);
            }
        }
        out
    }

    /// The offsets from a byte a mask of stage 1 reads, made of classes, shifts and logic; `None`
    /// for any other.
    fn window(&self, e: &Expr, at: i64, out: &mut std::collections::BTreeSet<i64>) -> Option<()> {
        match e {
            Expr::Empty => Some(()),
            Expr::Name(n) if self.class_bytes.contains_key(n) => {
                out.insert(at);
                Some(())
            }
            Expr::Name(n) if !self.regional.contains(n) => self.window(self.defs.get(n)?, at, out),
            Expr::Not(a) => self.window(a, at, out),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
                self.window(a, at, out)?;
                self.window(b, at, out)
            }
            Expr::Call(f, args) if f == "prev" || f == "next" => {
                let (Arg::E(a), j) = (args.first()?, match args.get(1) {
                    None => 1,
                    Some(Arg::N(j)) => *j as i64,
                    _ => return None,
                }) else { return None };
                self.window(a, if f == "prev" { at - j } else { at + j }, out)
            }
            _ => None,
        }
    }

    /// A mask of `window`'s kind at the byte `at`, the bytes about it `bytes`'.
    fn eval_at(&self, e: &Expr, at: i64, bytes: &HashMap<i64, u8>) -> Option<bool> {
        Some(match e {
            Expr::Empty => false,
            Expr::Name(n) if self.class_bytes.contains_key(n) => self.class_bytes[n][usize::from(*bytes.get(&at)?)],
            Expr::Name(n) if !self.regional.contains(n) => self.eval_at(self.defs.get(n)?, at, bytes)?,
            Expr::Not(a) => !self.eval_at(a, at, bytes)?,
            Expr::And(a, b) => self.eval_at(a, at, bytes)? && self.eval_at(b, at, bytes)?,
            Expr::Or(a, b) => self.eval_at(a, at, bytes)? || self.eval_at(b, at, bytes)?,
            Expr::Xor(a, b) => self.eval_at(a, at, bytes)? != self.eval_at(b, at, bytes)?,
            Expr::Call(f, args) if f == "prev" || f == "next" => {
                let j = match args.get(1) {
                    None => 1,
                    Some(Arg::N(j)) => *j as i64,
                    _ => return None,
                };
                let Some(Arg::E(a)) = args.first() else { return None };
                self.eval_at(a, if f == "prev" { at - j } else { at + j }, bytes)?
            }
            _ => return None,
        })
    }

    /// Whether `e` holds at each byte of `here` after each of `before`, whatever the bytes about
    /// them (over the atoms); `None` where not known.
    fn holds_after(&self, e: &Expr, before: &[bool; 256], here: &[bool; 256], atoms: &[u8]) -> Option<bool> {
        let mut offs = std::collections::BTreeSet::new();
        self.window(e, 0, &mut offs)?;
        let rest: Vec<i64> = offs.into_iter().filter(|o| *o != 0 && *o != -1).collect();
        if rest.len() > 3 {
            return None;
        }
        // `e` tells bytes apart only by the classes it reads: one byte of each of its atoms
        // in each set (of `atoms`, every class's), not each of every class's.
        let mut names = std::collections::BTreeSet::new();
        self.classes_read(e, &mut names);
        let sig = |b: u8| names.iter().map(|n| self.class_bytes[n][usize::from(b)]).collect::<Vec<bool>>();
        let pick = |set: &[bool; 256]| {
            let mut seen = std::collections::HashSet::new();
            atoms.iter().copied().filter(|&a| set[usize::from(a)] && seen.insert(sig(a))).collect::<Vec<u8>>()
        };
        let (ys, xs) = (pick(before), pick(here));
        let atoms = &pick(&[true; 256]);
        for &y in &ys {
            for &x in &xs {
                let mut n = vec![0usize; rest.len()];
                loop {
                    let mut bytes: HashMap<i64, u8> = HashMap::from([(-1, y), (0, x)]);
                    for (o, &i) in rest.iter().zip(&n) {
                        bytes.insert(*o, atoms[i]);
                    }
                    if !self.eval_at(e, 0, &bytes)? {
                        return Some(false);
                    }
                    // The next of the bytes about them.
                    let Some(i) = n.iter().position(|&i| i + 1 < atoms.len()) else { break };
                    n[i] += 1;
                    n[..i].iter_mut().for_each(|v| *v = 0);
                }
            }
        }
        Some(true)
    }

    /// Whether `fill(st, stop)` holds only at a body's bytes, and over a body is `fill(S, E)` of
    /// their values there. This holds where:
    /// - `st` holds at no byte outside the regions, at no token's first byte, at none of a
    ///   closer;
    /// - in each body where `st` holds (`S`, `E` its values there), the run stays in a set of
    ///   bytes `W`: `S`'s, and each byte at which `E` may not hold after one of `W`;
    /// - `E` at the closer's first byte holds after each byte of `W`, so no run leaves a body;
    /// - the opener's first byte is not one of `W`, so `fill(S, E)` over the file is none there,
    ///   and the two agree over the body.
    fn fill_kept(&self, st: &Expr, stop: &Expr) -> bool {
        let key = format!("{st:?} {stop:?}");
        if let Some(&v) = self.fill_proofs.borrow().get(&key) {
            return v;
        }
        // A cycle says no.
        self.fill_proofs.borrow_mut().insert(key.clone(), false);
        let v = self.fill_kept_of(st, stop).is_some();
        self.fill_proofs.borrow_mut().insert(key, v);
        v
    }

    fn fill_kept_of(&self, st: &Expr, stop: &Expr) -> Option<()> {
        let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
        if !none(self.in_region(st, None, 0)) {
            return None;
        }
        let atoms = self.atoms();
        let mut memo = HashMap::new();
        for (k, r) in self.kinds.iter().enumerate() {
            if !none(self.in_region(st, Some(k), 0)) || !self.closer_parts(st, k)?.iter().all(|(_, v)| v.iter().all(|v| matches!(v, Expr::Empty))) {
                return None;
            }
            let s1 = self.in_region(st, Some(k), 1).filter(|v| !self.regional(v))?;
            if matches!(s1, Expr::Empty) {
                continue;
            }
            let e1 = self.in_region(stop, Some(k), 1).filter(|v| !self.regional(v))?;
            // The run's bytes.
            let mut w = self.bytes_at(&s1, 0, &mut memo).bools();
            loop {
                let mut grew = false;
                for &a in &atoms {
                    if w[usize::from(a)] {
                        continue;
                    }
                    let one: [bool; 256] = std::array::from_fn(|i| i == usize::from(a));
                    if !self.holds_after(&e1, &w, &one, &atoms)? {
                        // Every byte of its atom.
                        let sig = |b: usize| self.class_bytes.values().map(|c| c[b]).collect::<Vec<bool>>();
                        let sa = sig(usize::from(a));
                        (0..256).filter(|&b| sig(b) == sa).for_each(|b| w[b] = true);
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            let ob = self.bytes_at(&r.opener, 0, &mut memo);
            if (0..256).any(|i| w[i] && ob[i]) {
                return None;
            }
            let cb = self.bytes_at(&r.closers(), 0, &mut memo);
            for (_, v) in self.closer_parts(stop, k)? {
                let e2 = v.first()?;
                if self.regional(e2) || !self.holds_after(e2, &w, &cb.bools(), &atoms)? {
                    return None;
                }
            }
        }
        Some(())
    }

    /// `e` over a token of region `k`'s closer: where the same at each of its bytes wherever it is,
    /// one value (`None` offset); else for each byte `r` of it (to its most bytes), where the closer
    /// is each offset `d` after the token's first that differs from 5 on's, and from 5 on (`None`).
    fn closer_parts(&self, e: &Expr, k: usize) -> Option<Vec<(Option<i64>, Vec<Expr>)>> {
        let r = self.kinds.get(k)?;
        let most = i64::from(r.bytes.max(r.or.as_ref().map_or(0, |o| o.1))).clamp(1, 4);
        if let Some(v) = self.in_region(e, Some(k), 2) {
            // None where it holds at none of the closer's bytes.
            let v = if (0..most).any(|rr| self.fits_closer(&v, k, rr)) { v } else { Expr::Empty };
            return Some(vec![(None, vec![v])]);
        }
        let at = |d: i64| (0..most).map(|rr| self.in_region_of(e, Some(k), close_part(d, rr), &Ctx::all(), &mut HashMap::new()).map(|v| if self.fits_closer(&v, k, rr) { v } else { Expr::Empty })).collect::<Option<Vec<_>>>();
        let late = at(5)?;
        let key = |v: &[Expr]| format!("{v:?}");
        let mut out = Vec::new();
        for d in 1..=4 {
            let v = at(d)?;
            if key(&v) != key(&late) {
                out.push((Some(d), v));
            }
        }
        out.push((None, late));
        Some(out)
    }

    /// `e` in a token of region `k`'s body: at its bytes 1 to 4 after the token's first, and from
    /// its byte 5 on.
    fn body_parts(&self, e: &Expr, k: usize) -> Option<Vec<Expr>> {
        (1..=4).map(body_part).chain([BODY_LATE]).map(|p| self.in_region_of(e, Some(k), p, &Ctx::all(), &mut HashMap::new())).collect()
    }

    /// `in_region` where the byte is one of `ctx` (the bytes the rest of a `&` holds at): a mask
    /// that holds at none of them is none there.
    fn in_region_of(&self, e: &Expr, k: Option<usize>, part: u8, ctx: &Ctx, memo: &mut ByteMemo) -> Option<Expr> {
        self.region_of(e, self.intern(e), k, part, ctx, memo)
    }

    /// `in_region_of` of `e`, interned as `id`, kept (`region_values`).
    fn region_of(&self, e: &Expr, id: u32, k: Option<usize>, part: u8, ctx: &Ctx, memo: &mut ByteMemo) -> Option<Expr> {
        let key = (id, k, part, ctx.0);
        if let Some(v) = self.region_values.borrow().get(&key) {
            return v.clone();
        }
        let v = self.region_once(e, id, k, part, ctx, memo);
        self.region_values.borrow_mut().insert(key, v.clone());
        v
    }

    /// `region_of`, worked out: its operands walked by their ids.
    fn region_once(&self, e: &Expr, id: u32, k: Option<usize>, part: u8, ctx: &Ctx, memo: &mut ByteMemo) -> Option<Expr> {
        let all = || Expr::Not(Box::new(Expr::Empty));
        let opens = self.opens.as_ref()?;
        // A region's start is its opener's first byte.
        let start_ctx: Ctx;
        let ctx = match (k, part) {
            (Some(k), 0) if k < self.kinds.len() => {
                let ob = bytes_in(&self.cubes_id(self.opener_id(k), memo), 0);
                start_ctx = ctx.and0(&ob);
                &start_ctx
            }
            _ => ctx,
        };
        let shape = self.shape(id);
        let here = bytes_in(&self.cubes_id(id, memo), 0);
        if !here.meets(ctx) {
            return Some(Expr::Empty);
        }
        // A fill the loop keeps, outside the regions: itself.
        if k.is_none() && self.loop_read(e) {
            return Some(e.clone());
        }
        // Outside the regions, a shift or a fill of masks made of them: of their values outside,
        // where what is in a region before or after the byte can not change it.
        if k.is_none()
            && self.regional_id(id)
            && let Expr::Call(f, args) = e
            && (f == "prev" || f == "next" || f == "fill")
        {
            if let [Arg::E(st), Arg::E(stop)] = args.as_slice()
                && f == "fill"
                && self.fill_kept(st, stop)
            {
                return Some(Expr::Empty);
            }
            return self.outside_shift(f, args, ctx, memo);
        }
        // In a region's part, likewise, of the masks' values in its parts.
        if let Some(kk) = k
            && self.regional_id(id)
            && let Expr::Call(f, args) = e
            && (f == "prev" || f == "next" || f == "fill")
        {
            return self.inside_shift(f, args, kk, part, ctx, memo);
        }
        Some(match e {
            // The walk's escape with a level: at brackets and closers the walk counts, told of no region's part.
            Expr::Name(n) if self.deep.as_ref() == Some(n) => return None,
            // Assumed at a region token's last byte: none outside one, nor before its closer.
            Expr::Name(n) if matches!(shape, Shape::Name(m) if self.is_end_id(m, n)) => {
                if k.is_none() || !is_closer(part) {
                    Expr::Empty
                } else {
                    return None;
                }
            }
            Expr::Name(n) if self.regional_id(id) => {
                let kind = |p: &str| opens.iter().position(|(q, _, _)| n.strip_prefix(p).and_then(|r| r.strip_prefix('_')) == Some(q.as_str()));
                let holds = if let Some(q) = kind("o") {
                    k == Some(q) && part == 0
                } else if let Some(q) = kind("f") {
                    k == Some(q) && !is_closer(part)
                } else if let Some(d) = self.defs.get(n) {
                    let Shape::Name(m) = shape else { unreachable!("a name's shape") };
                    return self.region_of(d, self.def_id(m, d), k, part, ctx, memo);
                } else {
                    // The hidden bytes.
                    k.is_some() && part > 0
                };
                if holds { all() } else { Expr::Empty }
            }
            Expr::Name(_) | Expr::Empty => e.clone(),
            Expr::Not(a) => {
                let Shape::Not(ia) = shape else { unreachable!("a `~`'s shape") };
                simplify(Expr::Not(Box::new(self.region_of(a, ia, k, part, ctx, memo)?)))
            }
            Expr::And(a, b) => {
                let Shape::And(ia, ib) = shape else { unreachable!("a `&`'s shape") };
                // Each side read where the other holds, at the byte and those about it.
                let mut ca = ctx.clone();
                let mut cb = ctx.clone();
                let (wa, wb) = (self.cubes_id(ia, memo), self.cubes_id(ib, memo));
                for o in -4..=4i64 {
                    let (x, y) = (bytes_in(&wa, o), bytes_in(&wb, o));
                    let i = (o + 4) as usize;
                    ca.0[i] = ca.0[i].and(y);
                    cb.0[i] = cb.0[i].and(x);
                }
                // A side that is none there: none, whatever the other.
                match (self.region_of(a, ia, k, part, &ca, memo), self.region_of(b, ib, k, part, &cb, memo)) {
                    (Some(Expr::Empty), _) | (_, Some(Expr::Empty)) => Expr::Empty,
                    (Some(x), Some(y)) => simplify(Expr::And(Box::new(x), Box::new(y))),
                    _ => return None,
                }
            }
            Expr::Or(a, b) | Expr::Xor(a, b) => {
                let (Shape::Or(ia, ib) | Shape::Xor(ia, ib)) = shape else { unreachable!("a `|`'s shape") };
                let (x, y) = (Box::new(self.region_of(a, ia, k, part, ctx, memo)?), Box::new(self.region_of(b, ib, k, part, ctx, memo)?));
                simplify(if matches!(e, Expr::Or(..)) { Expr::Or(x, y) } else { Expr::Xor(x, y) })
            }
            Expr::Call(..) if !self.regional_id(id) => e.clone(),
            // `escaped(a)` in a region token, after its first byte: the run of `a` before the byte, from the token's
            // bytes alone where `a`'s body value holds at none of the opener's (so its run can not reach before
            // the token).
            Expr::Call(f, args) if f == "escaped" && k.is_some() && part != 0 => return self.escaped_inside(args, k?, part, memo),
            Expr::Call(..) | Expr::Test { .. } => return None,
        })
    }

    /// `escaped(a)` (`args`) at part `part` of region `k`'s token (not its first byte): `escaped(b)`, `b` `a`'s value
    /// over the body, where `a` is none at the token's first byte, none at the opener's other bytes, and `b` holds at
    /// none of the opener's bytes: the run before the byte is the body's. At a closer byte past its first, likewise
    /// `a` none over the closer and `b` at none of its bytes before the last.
    fn escaped_inside(&self, args: &[Arg], k: usize, part: u8, memo: &mut ByteMemo) -> Option<Expr> {
        let [Arg::E(a)] = args else { return None };
        let r = self.kinds.get(k)?;
        let b = self.in_region(a, Some(k), 1).filter(|v| !self.regional(v))?;
        let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
        if !none(self.in_region_of(a, Some(k), 0, &Ctx::all(), memo)) {
            return None;
        }
        let bb = self.bytes_at(&b, 0, memo);
        let opens = i64::from(r.opens);
        if (1..opens).any(|q| !none(self.in_region_of(a, Some(k), body_part(q), &Ctx::all(), memo))) {
            return None;
        }
        // Where `b` may hold at an opener byte, the run is read from the byte after the opener (`escaped_from`).
        let from = (0..opens).any(|d| bb.meets(&self.opener_bytes(k, d)));
        if is_closer(part) {
            let most = i64::from(r.bytes.max(r.or.as_ref().map_or(0, |o| o.1)));
            let first = part != 2 && (part - CLOSE_AT) % 4 == 0;
            if most > 1 && !first {
                let closers = r.closers();
                if !none(self.in_region(a, Some(k), 2)) || (0..most - 1).any(|d| bb.meets(&self.bytes_at(&closers, d, memo))) {
                    return None;
                }
            }
        }
        if !from {
            return Some(Expr::Call("escaped".to_owned(), vec![Arg::E(b)]));
        }
        // The part's byte at a fixed offset `q` from the token's first: the run of `b` over the `q - opens` bytes after the
        // opener, an odd run of `j` ending before it (`prev(b, 1..=j)`, and `prev(b, j + 1)` not, unless the run reaches
        // the opener), a read of the bytes anywhere. Elsewhere `escaped_from`, which only a read that knows the token's
        // first byte makes (the field's windows, `field_on`; the token loop's reads of its bytes).
        let q = match part {
            p if (BODY_AT + 1..BODY_AT + 5).contains(&p) => Some(i64::from(p - BODY_AT)),
            p if is_closer(p) && p != 2 && (p - CLOSE_AT) / 4 < 4 => Some(i64::from((p - CLOSE_AT) / 4 + 1 + (p - CLOSE_AT) % 4)),
            p if (BODY2_AT..BODY2_AT + 25).contains(&p) && (p - BODY2_AT) / 5 < 4 => Some(i64::from((p - BODY2_AT) / 5 + 1)),
            _ => None,
        };
        let Some(q) = q else { return Some(Expr::Call("escaped_from".to_owned(), vec![Arg::E(b), Arg::N(opens as u64)])) };
        let room = q - opens;
        let prev = |i: i64| Expr::Call("prev".to_owned(), vec![Arg::E(b.clone()), Arg::N(i as u64)]);
        let mut runs = Expr::Empty;
        for j in (1..=room).step_by(2) {
            let mut t = prev(1);
            for i in 2..=j {
                t = Expr::And(Box::new(t), Box::new(prev(i)));
            }
            if j < room {
                t = Expr::And(Box::new(t), Box::new(Expr::Not(Box::new(prev(j + 1)))));
            }
            runs = if matches!(runs, Expr::Empty) { t } else { Expr::Or(Box::new(runs), Box::new(t)) };
        }
        Some(runs)
    }

    /// `prev`, `next` or `fill` (`f` of `args`) at a byte outside the regions that is one of
    /// `ctx`, as of the masks' values outside (`in_region_of`): `prev(a, j)` where the `j` bytes
    /// before, where they are in a region token at its end, are none `a` holds at, in it or
    /// out; `next(a, j)` likewise at a region token's start; `fill(s, e)` where `e` stops it at
    /// a region token's last byte (or at its closer after it), and `s` does not start it there.
    fn outside_shift(&self, f: &str, args: &[Arg], ctx: &Ctx, memo: &mut ByteMemo) -> Option<Expr> {
        self.shift_before(f, args, ctx, &|_| Bytes::ALL, 0, memo)
    }

    /// `outside_shift`, where the bytes `o` on from the byte are `near(o)`'s, and the `own` bytes before it are its
    /// token's (no other token ends in them).
    fn shift_before(&self, f: &str, args: &[Arg], ctx: &Ctx, near: &dyn Fn(i64) -> Bytes, own: i64, memo: &mut ByteMemo) -> Option<Expr> {
        let ends = self.ends.as_ref()?;
        let all = Bytes::ALL;
        let meets = |x: &Bytes, y: &Bytes| x.meets(y);
        // Whether some way `e` may hold at a byte of `ctx` fits the bytes `at(o)` the place
        // leaves `o` bytes on.
        let fits = |e: &Expr, at: &dyn Fn(i64) -> Bytes, memo: &mut ByteMemo| {
            self.cubes(e, memo).iter().any(|c| {
                let here = c.get(&0).copied().unwrap_or(all).and(**ctx);
                let at = |o: i64| at(o).and(near(o)).and(ctx.at(o));
                // The place fits the bytes about the byte too.
                meets(&here, &at(0)) && (-4..=4).all(|o| at(o).any()) && c.iter().all(|(o, b)| meets(b, &at(*o)))
            })
        };
        match (f, args) {
            ("prev" | "next", [Arg::E(a), rest @ ..]) => {
                let j = match rest {
                    [] => 1i64,
                    [Arg::N(j)] => *j as i64,
                    _ => return None,
                };
                let a0 = self.in_region_of(a, None, 0, &Ctx::all(), memo)?;
                if self.regional(&a0) {
                    return None;
                }
                let shifted = |x: &Expr| Expr::Call(f.to_owned(), std::iter::once(Arg::E(x.clone())).chain(rest.iter().cloned()).collect());
                let (e, e0) = (shifted(a), shifted(&a0));
                // Whether `a` is none in region `k`'s parts (its closer's only, or all three): the
                // same at each byte and end of a region, so asked once each.
                let mut none_of: HashMap<(usize, bool), bool> = HashMap::new();
                let mut none_in_region = |k: usize, closer: bool, memo: &mut ByteMemo| {
                    *none_of.entry((k, closer)).or_insert_with(|| {
                        let parts: &[u8] = if closer { &[2] } else { &[0, 1, 2] };
                        parts.iter().all(|&p| matches!(self.in_region_of(a, Some(k), p, &Ctx::all(), memo), Some(Expr::Empty)))
                    })
                };
                let none_in_any = f != "prev" && (0..self.kinds.len()).all(|k| [0u8, 1, 2].iter().all(|&p| matches!(self.in_region(a, Some(k), p), Some(Expr::Empty))));
                // The `j` bytes before (after) in a region token at its end (start): `a` there,
                // in it or as outside, holds in no way the bytes there fit.
                for m in 0..j {
                    // A token's last byte `j - m` before: none in the byte's own token's bytes.
                    if f == "prev" && m - j >= -own {
                        continue;
                    }
                    let ok = if f == "prev" {
                        ends.iter().all(|end| {
                            // `o` bytes on from the byte is `m - j - o` before the token's last.
                            let at = |o: i64| match m - j - o {
                                d @ 0..=3 => end.last[d as usize],
                                -1 => end.after.unwrap_or(all),
                                _ => all,
                            };
                            // `a` in the token there (its closer, where the byte is one of the
                            // closer's): none in it, or no way it holds fits.
                            let none_in = none_in_region(end.k, end.after.is_none() && m <= end.ext, memo);
                            (none_in || !fits(&e, &at, memo)) && !fits(&e0, &at, memo)
                        })
                    } else {
                        // `o` bytes on is `o - j + m` after the token's first.
                        let at = |o: i64| match o - j + m {
                            d @ 0..=3 => self.opener_at[d as usize],
                            _ => all,
                        };
                        // `a` in the token there: none in any region's part, or no way it holds fits.
                        (none_in_any || !fits(&e, &at, memo)) && !fits(&e0, &at, memo)
                    };
                    if !ok {
                        return None;
                    }
                }
                Some(simplify(e0))
            }
            ("fill", [Arg::E(st), Arg::E(stop)]) => {
                let (s0, e0) = (self.in_region_of(st, None, 0, &Ctx::all(), memo)?, self.in_region_of(stop, None, 0, &Ctx::all(), memo)?);
                if self.regional(&s0) || self.regional(&e0) {
                    return None;
                }
                // `e` holds at each of the bytes `yb`: of its exact bytes, or a `~X` where no way `X` may hold meets them.
                let stops = |s: &Expr, e: &Expr, yb: &Bytes, memo: &mut ByteMemo| {
                    !meets(&self.bytes_at(s, 0, memo), yb)
                        && (self.exact_bytes(e).is_some_and(|x| yb.within(&x)) || matches!(e, Expr::Not(x) if !meets(&self.bytes_at(x, 0, memo), yb)))
                };
                for end in ends {
                    // `s` (anywhere) does not start it there.
                    let ok = match &end.after {
                        // At the closer after the token, outside: `e` stops the fill there.
                        Some(b) => stops(st, &e0, b, memo),
                        // At the token's last byte, in its region.
                        None => match self.in_region(stop, Some(end.k), 2) {
                            Some(ei) if !self.regional(&ei) => stops(st, &ei, &end.last[0], memo),
                            _ => false,
                        },
                    };
                    if !ok {
                        return None;
                    }
                }
                Some(Expr::Call("fill".to_owned(), vec![Arg::E(s0), Arg::E(e0)]))
            }
            _ => None,
        }
    }

    /// `prev`, `next` or `fill` (`f` of `args`) at a byte of part `part` of a token of region
    /// `k` that is one of `ctx` (`in_region_of`): of the masks' values in the part the byte is in,
    /// where at each place a shift reaches another part (or out of the token) the mask's value
    /// there is the same, or no way it may hold fits the bytes there (the opener's from the
    /// token's first byte, the closers' from the closer's first).
    fn inside_shift(&self, f: &str, args: &[Arg], k: usize, part: u8, ctx: &Ctx, memo: &mut ByteMemo) -> Option<Expr> {
        let r = self.kinds.get(k)?;
        let (opener, closers) = (r.opener.clone(), r.closers());
        let all = Bytes::ALL;
        let meets = |x: &Bytes, y: &Bytes| x.meets(y);
        let fits = |e: &Expr, at: &dyn Fn(i64) -> Bytes, memo: &mut ByteMemo| {
            self.cubes(e, memo).iter().any(|c| {
                let here = c.get(&0).copied().unwrap_or(all).and(**ctx);
                let at = |o: i64| at(o).and(ctx.at(o));
                meets(&here, &at(0)) && (-4..=4).all(|o| at(o).any()) && c.iter().all(|(o, b)| meets(b, &at(*o)))
            })
        };
        // The bytes `d` on from the token's first byte, or from its closer's first.
        let from_open = |d: i64, memo: &mut ByteMemo| if (0..4).contains(&d) { self.bytes_at(&opener, d, memo) } else { all };
        let from_close = |d: i64, memo: &mut ByteMemo| if (0..4).contains(&d) { self.bytes_at(&closers, d, memo) } else { all };
        // The body as `in_region` reads it: by its bytes at each offset where it is one mask over them.
        let val = |a: &Expr, p: u8, memo: &mut ByteMemo| if p == 1 { self.in_region(a, Some(k), 1) } else { self.in_region_of(a, Some(k), p, &Ctx::all(), memo) }.filter(|v| !self.regional(v));
        let same = |a: &Option<Expr>, b: &Expr| a.as_ref() == Some(b);
        match (f, args) {
            ("prev" | "next", [Arg::E(a), rest @ ..]) => {
                let j = match rest {
                    [] => 1i64,
                    [Arg::N(j)] => *j as i64,
                    _ => return None,
                };
                let shifted = |x: &Expr| Expr::Call(f.to_owned(), std::iter::once(Arg::E(x.clone())).chain(rest.iter().cloned()).collect());
                let e = shifted(a);
                // A place where the shift reads another part (`there`, none: out of the token)
                // than `v`'s: the same value there, or no way it holds fits it.
                let safe = |v: &Expr, there: Option<Expr>, at: &dyn Fn(i64) -> Bytes, memo: &mut ByteMemo| same(&there, v) || (!fits(&e, at, memo) && !fits(&shifted(v), at, memo));
                if part == 0 {
                    // The token's first byte (its opener's): before it is as before a byte outside.
                    if f != "prev" {
                        return None;
                    }
                    let ob = self.bytes_at(&opener, 0, memo);
                    let c = ctx.and0(&ob);
                    let near = |o: i64| if (0..4).contains(&o) { self.opener_bytes(k, o) } else { all };
                    return self.shift_before(f, args, &c, &near, 0, memo);
                }
                // Every byte, at a byte in the token: every byte.
                let full = |v: Expr| if matches!(&v, Expr::Not(x) if matches!(**x, Expr::Empty)) { v } else { simplify(shifted(&v)) };
                // A body byte at a known offset from the token's first (`BODY_AT`), or from offset
                // 5 on (`BODY_LATE`): before it, the part of the byte `j` before.
                if f == "prev" && (9..=12).contains(&part) {
                    let q = i64::from(part) - 8;
                    let t = q - j;
                    return match t {
                        // Before the token: as before a byte outside, the token's bytes known.
                        ..0 => {
                            let near = |o: i64| if (0..4).contains(&(q + o)) { self.opener_bytes(k, q + o) } else { all };
                            self.shift_before(f, args, ctx, &near, q, memo)
                        }
                        0 => val(a, 0, memo).map(full),
                        t => val(a, body_part(t), memo).map(full),
                    };
                }
                // A body byte by both ends (`body2`): before it, further from the closer; after it,
                // nearer, or the closer's byte.
                if part >= BODY2_AT {
                    let (q, t) = (i64::from((part - BODY2_AT) / 5) + 1, i64::from((part - BODY2_AT) % 5) + 1);
                    // The same at each of the parts `p(o)` for `o` from `lo` to 5 on.
                    let same_over = |lo: i64, p: &dyn Fn(i64) -> u8, memo: &mut ByteMemo| {
                        let v = val(a, p(5), memo)?;
                        (lo >= 1 && (lo..5).all(|o| same(&val(a, p(o), memo), &v))).then(|| full(v))
                    };
                    if f == "prev" {
                        if q == 5 {
                            return same_over(5 - j, &|o| body2(o, t + j), memo);
                        }
                        return match q - j {
                            ..0 => {
                                let near = |o: i64| if (0..4).contains(&(q + o)) { self.opener_bytes(k, q + o) } else { all };
                                self.shift_before(f, args, ctx, &near, q, memo)
                            }
                            0 => val(a, 0, memo).map(full),
                            nq => val(a, body2(nq, t + j), memo).map(full),
                        };
                    }
                    if t == 5 {
                        return same_over(5 - j, &|o| body2(q + j, o), memo);
                    }
                    let shortest = i64::from(r.bytes.min(r.or.as_ref().map_or(r.bytes, |o| o.1)));
                    return match t - j {
                        nt @ 1.. => val(a, body2(q + j, nt), memo).map(full),
                        nt if -nt < shortest => val(a, close_part(q + t, -nt), memo).map(full),
                        _ => None,
                    };
                }
                // A closer byte `rr` with the closer `d` after the token's first: before it, the
                // closer's byte or the body's, at its offset.
                if f == "prev" && part >= CLOSE_AT {
                    let (d, rr) = (i64::from((part - CLOSE_AT) / 4) + 1, i64::from((part - CLOSE_AT) % 4));
                    if rr >= j {
                        return val(a, close_part(d, rr - j), memo).map(full);
                    }
                    let q = d + rr;
                    if d < 5 {
                        return match q - j {
                            ..0 => {
                                let near = |o: i64| if (0..4).contains(&(q + o)) { self.opener_bytes(k, q + o) } else { all };
                                self.shift_before(f, args, ctx, &near, q, memo)
                            }
                            0 => val(a, 0, memo).map(full),
                            t => val(a, body2(t, j - rr), memo).map(full),
                        };
                    }
                    // From 5 on: the body's bytes from `5 + rr - j` on, each the same.
                    let lo = 5 + rr - j;
                    let v = val(a, body2(5, j - rr), memo)?;
                    if lo < 1 || !(lo..=4).all(|o| same(&val(a, body2(o, j - rr), memo), &v)) {
                        return None;
                    }
                    return Some(full(v));
                }
                if f == "prev" && part == BODY_LATE {
                    let v = val(a, BODY_LATE, memo)?;
                    if j > 4 || !((5 - j).max(1)..=4).all(|o| same(&val(a, body_part(o), memo), &v)) {
                        return None;
                    }
                    return Some(full(v));
                }
                // From the closer, a shift before reads the body; one after, the byte `j` on.
                let at_part = match part {
                    2 if f == "prev" => 1,
                    9..=12 => body_part(i64::from(part) - 8 + j),
                    p => p,
                };
                let Some(v) = val(a, at_part, memo) else {
                    return None;
                };
                let v0 = val(a, 0, memo);
                if f == "prev" {
                    // From the token's first byte `q` on: `j - q` before it, out of it; at it, part 0.
                    let at_open: Vec<Bytes> = (0..8).map(|d| from_open(d - 4, memo)).collect();
                    for q in 1..=j {
                        let at = |o: i64| at_open.get((q + o + 4) as usize).copied().unwrap_or(all);
                        if !safe(&v, if q == j { v0.clone() } else { None }, &at, memo) {
                            return None;
                        }
                    }
                    if part == 2 {
                        // From the closer's first byte `r` on, `j` or more: in the closer, of the closers with more than
                        // `r` bytes (each over its own bytes, as `fits_closer` reads them).
                        let v2 = val(a, 2, memo);
                        let most = i64::from(r.bytes.max(r.or.as_ref().map_or(0, |o| o.1)));
                        for rr in j..most {
                            let mut long = Vec::new();
                            if i64::from(r.bytes) > rr {
                                long.push(r.closer.clone());
                            }
                            if let Some((c2, m)) = &r.or
                                && i64::from(*m) > rr
                            {
                                long.push(c2.clone());
                            }
                            let Some(cl) = long.into_iter().reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))) else { continue };
                            let at_close: Vec<Bytes> = (0..8).map(|d| if (0..4).contains(&(d - 4)) { self.bytes_at(&cl, d - 4, memo) } else { all }).collect();
                            let at = |o: i64| at_close.get((rr + o + 4) as usize).copied().unwrap_or(all);
                            if !safe(&v, v2.clone(), &at, memo) {
                                return None;
                            }
                        }
                    }
                } else {
                    if is_closer(part) {
                        return None;
                    }
                    // `q` before the closer's first byte: `j - q` on, in the closer.
                    let v2 = val(a, 2, memo);
                    let at_close: Vec<Bytes> = (0..8).map(|d| from_close(d - 4, memo)).collect();
                    for q in 1..=j {
                        let at = |o: i64| at_close.get((o - q + 4) as usize).copied().unwrap_or(all);
                        let there = if j - q < i64::from(r.bytes) && !r.outside { v2.clone() } else { None };
                        if !safe(&v, there, &at, memo) {
                            return None;
                        }
                    }
                }
                Some(full(v))
            }
            ("fill", [Arg::E(st), Arg::E(stop)]) => {
                // Kept to the bodies: none but in one, there of the body's values.
                if self.fill_kept(st, stop) {
                    if part == 0 || is_closer(part) {
                        return Some(Expr::Empty);
                    }
                    let (s1, e1) = (self.in_region(st, Some(k), 1)?, self.in_region(stop, Some(k), 1)?);
                    if matches!(s1, Expr::Empty) {
                        return Some(Expr::Empty);
                    }
                    return Some(Expr::Call("fill".to_owned(), vec![Arg::E(s1), Arg::E(e1)]));
                }
                // At the token's first byte `e` stops it and `s` does not start it, in its value
                // there and in the body's; in the body, of the body's values.
                let ob = self.bytes_at(&opener, 0, memo);
                let stops = |s: &Expr, e: &Expr, memo: &mut ByteMemo| !meets(&self.bytes_at(s, 0, memo), &ob) && self.exact_bytes(e).is_some_and(|x| ob.within(&x));
                let (s0, e0) = (val(st, 0, memo)?, val(stop, 0, memo)?);
                // Started in no part, and stopped at the token's first byte: none in it.
                let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
                if none(Some(s0.clone())) && none(val(st, 1, memo)) && none(val(st, 2, memo)) && self.exact_bytes(&e0).is_some_and(|x| ob.within(&x)) {
                    return Some(Expr::Empty);
                }
                if part == 0 {
                    return self.exact_bytes(&e0).is_some_and(|x| ob.within(&x)).then_some(s0);
                }
                if is_closer(part) {
                    return None;
                }
                let (s1, e1) = (val(st, 1, memo)?, val(stop, 1, memo)?);
                if !stops(st, &e0, memo) || !stops(&s1, &e1, memo) {
                    return None;
                }
                Some(Expr::Call("fill".to_owned(), vec![Arg::E(s1), Arg::E(e1)]))
            }
            _ => None,
        }
    }

    /// How the region tokens end (`End`), from each row that reads a region and its closers
    /// (`row_geos`), and the bytes their openers' first bytes may be.
    fn find_ends(&mut self, rows: &[(usize, &Stmt)]) -> Result<(), String> {
        let n = self.opens.as_ref().map_or(0, Vec::len);
        let mut ends = Vec::new();
        let mut seen = vec![false; n];
        for (_, st) in rows {
            let Stmt::Token { start, rule, .. } = st else { continue };
            let regions: Vec<(Region, Vec<(String, Expr, u8)>)> = match rule {
                Some(TokenRule::Read(rs)) => rs.iter().map(|r| (r.clone(), Vec::new())).collect(),
                Some(TokenRule::ReadParts(rs, parts)) => match Self::row_region(start, rs) {
                    Some(r) => vec![(r.clone(), parts.closes.clone())],
                    None => return Ok(()),
                },
                _ => continue,
            };
            for (r, closes) in regions {
                let Some(geos) = self.row_geos(&r, &closes)? else { return Ok(()) };
                for (_, g) in geos {
                    let mut memo = HashMap::new();
                    let last = std::array::from_fn(|m| self.bytes_at(&g.closer, g.ext - m as i64, &mut memo));
                    let after = (g.ext < 0).then(|| self.bytes_at(&g.closer, 0, &mut memo));
                    seen[g.k] = true;
                    ends.push(End { k: g.k, ext: g.ext, after, last });
                }
            }
        }
        // A region no row reads: it may end at any byte.
        if seen.iter().any(|s| !s) {
            return Ok(());
        }
        let mut memo = HashMap::new();
        let mut opener_at = [Bytes::NONE; 4];
        for r in &self.kinds {
            for (m, at) in opener_at.iter_mut().enumerate() {
                *at = at.or(self.bytes_at(&r.opener, m as i64, &mut memo));
            }
        }
        self.opener_at = opener_at;
        self.ends = Some(ends);
        // What `in_region_of` read has changed.
        self.region_values.get_mut().clear();
        Ok(())
    }

    /// The bytes `e` can hold at, `d` bytes on from where it holds (`d` < 0: before): the
    /// bytes of each way it may hold (its `Cubes`) there, together. Every byte where it says nothing.
    /// The token's first byte picks its region and its row as simdjson's `classify` picks a byte's
    /// class: the bytes split in groups, by which openers and rows may start at them and which
    /// start at every one of them; each group a few products of high and low nibbles, a bit each
    /// in two tables (`DISPATCH_LO`, `DISPATCH_HI`), so a byte's group is the lowest bit of
    /// `LO[c & 15] & HI[c >> 4]`. In a group, the openers and the rows that may start there are
    /// tested in their order, each as `at_start` reads it of the group's bytes: one that starts at
    /// every one of them is no test.
    fn dispatch(&mut self, rows: &[RowArm]) -> Result<(String, Picks, Vec<Vec<usize>>, Vec<Vec<String>>), String> {
        let opens: Vec<(String, Expr, Vec<usize>)> = match &self.opens {
            Some(o) => o.iter().map(|(kind, local, after)| (local.clone(), self.kinds.iter().find(|r| &r.kind == kind).map_or(Expr::Not(Box::new(Expr::Empty)), |r| r.opener.clone()), after.clone())).collect(),
            None => Vec::new(),
        };
        // Each arm's bytes, and those it holds at exactly.
        let mut memo = HashMap::new();
        let mut arm_bytes: Vec<([bool; 256], Option<[bool; 256]>)> = Vec::new();
        for (_, o, _) in &opens {
            arm_bytes.push((self.bytes_at(o, 0, &mut memo).bools(), if self.regional(o) { None } else { self.exact_bytes(o).map(|b| b.bools()) }));
        }
        for r in rows {
            arm_bytes.push((self.bytes_at(&r.start, 0, &mut memo).bools(), if self.regional(&r.start) { None } else { self.exact_bytes(&r.start).map(|b| b.bools()) }));
        }
        // The groups: the bytes alike in each arm.
        let mut groups: Vec<(Vec<u8>, [bool; 256])> = Vec::new();
        for c in 0..256usize {
            if self.skipped[c] {
                continue;
            }
            let sig: Vec<u8> = arm_bytes.iter().map(|(b, x)| if !b[c] { 0 } else if x.is_some_and(|x| x[c]) { 2 } else { 1 }).collect();
            if sig.iter().all(|&t| t == 0) {
                continue;
            }
            match groups.iter_mut().find(|g| g.0 == sig) {
                Some(g) => g.1[c] = true,
                None => {
                    let mut b = [false; 256];
                    b[c] = true;
                    groups.push((sig, b));
                }
            }
        }
        // Each group's products of nibbles: its high nibbles with the same low ones are one.
        let mut rects: Vec<(usize, u16, u16)> = Vec::new();
        for (g, (_, b)) in groups.iter().enumerate() {
            let mut lows = [0u16; 16];
            for c in 0..256 {
                if b[c] {
                    lows[c >> 4] |= 1 << (c & 15);
                }
            }
            let mut mine: Vec<(usize, u16, u16)> = Vec::new();
            for (h, &l) in lows.iter().enumerate() {
                if l == 0 {
                    continue;
                }
                match mine.iter_mut().find(|r| r.2 == l) {
                    Some(r) => r.1 |= 1 << h,
                    None => mine.push((g, 1 << h, l)),
                }
            }
            rects.extend(mine);
        }
        let ty = match rects.len() {
            0..=8 => "u8",
            9..=16 => "u16",
            17..=32 => "u32",
            33..=64 => "u64",
            k => return Err(format!("tier 1 as Rust: the first bytes' groups need {k} nibble products, past a table's 64")),
        };
        let (mut lo, mut hi) = ([0u64; 16], [0u64; 16]);
        for (bit, &(_, h, l)) in rects.iter().enumerate() {
            for n in 0..16 {
                if h >> n & 1 == 1 {
                    hi[n] |= 1 << bit;
                }
                if l >> n & 1 == 1 {
                    lo[n] |= 1 << bit;
                }
            }
        }
        let list = |t: &[u64; 16]| t.iter().map(|b| format!("{b:#x}")).collect::<Vec<_>>().join(", ");
        let tables = format!("/// The token's first byte's group (`dispatch`), as simdjson's `classify`: a byte's bit `r` is set in both where it is of product `r`'s high and low nibbles; each product is one group's.\nstatic DISPATCH_LO: [{ty}; 16] = [{}];\nstatic DISPATCH_HI: [{ty}; 16] = [{}];\n\n", list(&lo), list(&hi));
        // Each group's openers and rows, as `at_start` reads them of its bytes.
        let mut picks = Picks { open: String::new(), rows: String::new(), by_byte: None, fused: true };
        // Each group's chain, its fused chain, its bytes, how it is shown.
        let mut per: Vec<(Vec<(String, String)>, Vec<(String, String)>, [bool; 256], String)> = Vec::new();
        let mut fused_rows = String::new();
        let mut chains: Vec<Vec<usize>> = Vec::new();
        // The regions opened where each row is picked: of a group's, those no row before it in the
        // group's chain is picked at alone (`open == k`).
        let mut row_opens: Vec<Vec<String>> = vec![Vec::new(); rows.len()];
        for (g, (sig, b)) in groups.iter().enumerate() {
            let pats = rects.iter().enumerate().filter(|r| r.1.0 == g).map(|(bit, _)| bit.to_string()).collect::<Vec<_>>().join(" | ");
            let shown: String = (0..256u32).filter(|&c| b[c as usize]).map(|c| if (33..127).contains(&c) { char::from_u32(c).unwrap_or('?').to_string() } else { format!("\\x{c:02x}") }).collect();
            let exact = |i: usize| sig[i] == 2 && (0..256).all(|c| !b[c] || arm_bytes[i].1.is_some_and(|x| x[c]));
            let mut chain: Vec<(String, String)> = Vec::new();
            for (k, (local, _, after)) in opens.iter().enumerate() {
                if sig[k] == 0 {
                    continue;
                }
                let at = if exact(k) { "true".to_owned() } else { format!("bit(&{local}, s)") };
                // With a level, a tail opens only at level 0 of the template's code (`flat`).
                let flat = if self.level.is_some() { " && flat" } else { "" };
                let cond = if after.is_empty() { at } else { format!("({}){flat} && {at}", after.iter().map(|a| format!("template == {a}")).collect::<Vec<_>>().join(" || ")).replace(" && true", "") };
                chain.push((cond, k.to_string()));
            }
            // The regions a token here may open: those tested, to the first that is no test, or none.
            let mut may_open: Vec<String> = Vec::new();
            for (c, v) in &chain {
                may_open.push(v.clone());
                if c == "true" {
                    break;
                }
            }
            if chain.last().is_none_or(|(c, _)| c != "true") {
                may_open.push("usize::MAX".to_owned());
            }
            let open_chain = chain.clone();
            if !chain.is_empty() {
                let _ = write!(picks.open, "            // `{shown}`\n            {pats} => {},\n", if_chain(&chain, "usize::MAX", "            "));
            }
            self.start_in = Some(*b);
            self.fold_pick = true;
            let mut chain: Vec<(String, String)> = Vec::new();
            let mut left = may_open.clone();
            let mut reads: Vec<Option<String>> = Vec::new();
            // The rows that read a region first, then those of code, each in its order: the loop decides a region's
            // token by `open`, so a row of code is asked only where no region opens, and an at-starts assumption is
            // read only there (decision 0607), as the fused chain asks them.
            let mut order: Vec<(usize, String)> = Vec::new();
            for (i, r) in rows.iter().enumerate() {
                if sig[opens.len() + i] == 0 {
                    continue;
                }
                let st = match self.at_start(&r.start)? {
                    Some(t) => t,
                    None => format!("bit(&{}, s)", self.val(&r.start)?),
                };
                order.push((i, st));
            }
            self.fold_pick = false;
            let (mut order, code): (Vec<(usize, String)>, Vec<(usize, String)>) = order.into_iter().partition(|(_, st)| uses(st, "open"));
            order.extend(code);
            for (i, st) in order {
                let r = &rows[i];
                // A test of the region opened, of those it may be here.
                let st = match st.strip_prefix("open == ") {
                    Some(k) if !may_open.iter().any(|m| m == k) => "false".to_owned(),
                    Some(_) if may_open.len() == 1 => "true".to_owned(),
                    _ => st,
                };
                if st == "false" {
                    continue;
                }
                // The region the entry reads (none: a row of code; empty: a test of `open` not alone).
                reads.push(match st.strip_prefix("open == ") {
                    Some("usize::MAX") => None,
                    Some(k) if k.chars().all(|c| c.is_ascii_digit()) => Some(k.to_owned()),
                    Some(_) => Some(String::new()),
                    None if st == "true" && may_open.len() == 1 && may_open[0] != "usize::MAX" => Some(may_open[0].clone()),
                    None if uses(&st, "open") => Some(String::new()),
                    None => None,
                });
                let here: Vec<String> = match st.strip_prefix("open == ") {
                    Some(k) => left.iter().filter(|m| *m == k).cloned().collect(),
                    None => left.clone(),
                };
                for m in here {
                    if !row_opens[i].contains(&m) {
                        row_opens[i].push(m);
                    }
                }
                if let Some(k) = st.strip_prefix("open == ") {
                    left.retain(|m| m != k);
                }
                if st == "true" {
                    left.clear();
                }
                let st = if r.check.is_empty() { st } else { format!("{{{}\n                {st}\n            }}", r.check.replace("\n            ", "\n                ")) };
                chain.push((st, i.to_string()));
            }
            self.start_in = None;
            // Fused: each opener picks its region's row (the first that reads it), and with none
            // the code's rows follow, where every region's row is before every row of code.
            let code_from = reads.iter().position(Option::is_none).unwrap_or(reads.len());
            let ok = reads[code_from..].iter().all(Option::is_none)
                && reads[..code_from].iter().all(|k| k.as_ref().is_some_and(|k| !k.is_empty()))
                && may_open.iter().all(|m| m == "usize::MAX" || reads.iter().any(|k| k.as_deref() == Some(m.as_str())));
            if !ok {
                picks.fused = false;
            }
            let mut fkept: Vec<(String, String)> = Vec::new();
            if picks.fused {
                let mut fchain: Vec<(String, String)> = Vec::new();
                for (cond, k) in &open_chain {
                    let Some(e) = reads.iter().position(|r| r.as_deref() == Some(k.as_str())) else { continue };
                    let i: usize = chain[e].1.parse().unwrap_or(usize::MAX);
                    let r = &rows[i];
                    let st = if r.check.is_empty() { cond.clone() } else { format!("{{{}\n                {cond}\n            }}", r.check.replace("\n            ", "\n                ")) };
                    fchain.push((st, chain[e].1.clone()));
                }
                if may_open.iter().any(|m| m == "usize::MAX") {
                    // Reached where no opener holds: `open == usize::MAX` is so.
                    fchain.extend(chain[code_from..].iter().map(|(t, v)| (if t.ends_with("open == usize::MAX") { t.replace("open == usize::MAX", "true") } else { t.clone() }, v.clone())));
                }
                fkept = fchain.clone();
                if !fchain.is_empty() {
                    let _ = write!(fused_rows, "                // `{shown}`\n                {pats} => {},\n", if_chain(&fchain, "usize::MAX", "                "));
                }
            }
            per.push((chain.clone(), fkept, *b, shown.clone()));
            chains.push(chain.iter().map(|(_, v)| v.parse().unwrap_or(usize::MAX)).collect());
            if !chain.is_empty() {
                let _ = write!(picks.rows, "                // `{shown}`\n                {pats} => {},\n", if_chain(&chain, "usize::MAX", "                "));
            }
        }
        if picks.fused {
            picks.rows = fused_rows;
        }
        // By byte: a group's row where its chain's first is no test, else its arm.
        let tested = rows.len();
        let mut by = [u8::MAX; 256];
        let mut arms = String::new();
        let mut fits = tested + per.len() < 255;
        for (g, (chain, fchain, b, shown)) in per.iter().enumerate() {
            let ch = if picks.fused { fchain } else { chain };
            let v = match ch.first() {
                None => continue,
                Some((c, r)) if c == "true" => r.parse::<usize>().unwrap_or(usize::MAX),
                Some(_) => {
                    let _ = write!(arms, "                // `{shown}`\n                {} => {},\n", tested + g, if_chain(ch, "usize::MAX", "                "));
                    tested + g
                }
            };
            fits &= v < 255;
            for c in 0..256 {
                if b[c] {
                    by[c] = v as u8;
                }
            }
        }
        if fits {
            picks.by_byte = Some((by, arms));
        }
        Ok((tables, picks, chains, row_opens))
    }

    /// Whether `e` may hold at a byte, given the bytes about it (`ctx`): some way it holds
    /// (`cubes`) needs only bytes `ctx` allows at each offset.
    fn may_hold(&self, e: &Expr, ctx: &Ctx) -> bool {
        self.cubes(e, &mut HashMap::new()).iter().any(|c| {
            c.iter().all(|(&o, b)| b.meets(&ctx.at(o)))
        })
    }

    fn bytes_at(&self, e: &Expr, d: i64, memo: &mut ByteMemo) -> Bytes {
        bytes_in(&self.cubes(e, memo), d)
    }

    /// The ways `e` may hold, each the bytes it needs at some offsets from where it holds: a
    /// class's at its own byte; what a `prev` or a `next` reads, shifted; both sides of a `&`
    /// at once (a way whose bytes at an offset are none cannot be); either of a `|`. So `a & b`
    /// where `a` needs a digit after it and `b` a sign there is none.
    fn cubes(&self, e: &Expr, memo: &mut ByteMemo) -> std::rc::Rc<Cubes> {
        self.cubes_id(self.intern(e), memo)
    }

    /// `cubes` of interned expression `id`.
    fn cubes_id(&self, id: u32, memo: &mut ByteMemo) -> std::rc::Rc<Cubes> {
        let s = self.shapes.borrow()[id as usize].clone();
        match s {
            Shape::Empty => std::rc::Rc::new(Vec::new()),
            Shape::Name(n) => self.name_cubes(n, id, memo),
            s => {
                // In a name's definition, a value may read the name's placeholder: made, not kept.
                if self.cube_open.get() > 0 {
                    return self.cubes_made(&s, memo);
                }
                if let Some(r) = self.kept_of(id) {
                    return r;
                }
                let before = self.cube_tangled.get();
                let r = self.cubes_made(&s, memo);
                if self.cube_tangled.get() == before {
                    self.keep(id, &r);
                }
                r
            }
        }
    }

    /// `cubes` of name `n` (shape `id`).
    fn name_cubes(&self, n: u32, id: u32, memo: &mut ByteMemo) -> std::rc::Rc<Cubes> {
        let all = || std::rc::Rc::new(vec![Way::default()]);
        self.note_read(n);
        if let Some(r) = self.kept_of(id) {
            return r;
        }
        let name = self.name_strs.borrow()[n as usize].clone();
        if let Some(set) = self.class_bytes.get(&name) {
            let r = std::rc::Rc::new(vec![Way(vec![(0, Bytes::of(set))])]);
            self.keep(id, &r);
            return r;
        }
        let tangled = self.tangled(n);
        if tangled {
            self.cube_tangled.set(self.cube_tangled.get() + 1);
        }
        if let Some(r) = memo.get(&name) {
            return r.clone();
        }
        // A region's opener mark holds where its opener does.
        if let Some(r) = name.strip_prefix("o_").and_then(|kind| self.kinds.iter().find(|r| r.kind == kind)) {
            let opener = r.opener.clone();
            return self.cubes(&opener, memo);
        }
        // A name being read (a cycle) says nothing.
        memo.insert(name.clone(), all());
        self.cube_open.set(self.cube_open.get() + 1);
        let r = match self.defs.get(&name) {
            Some(def) => self.cubes(def, memo),
            None => all(),
        };
        self.cube_open.set(self.cube_open.get() - 1);
        memo.insert(name, r.clone());
        if !tangled {
            self.keep(id, &r);
        }
        r
    }

    /// `cubes` of a shape not a name, made.
    fn cubes_made(&self, s: &Shape, memo: &mut ByteMemo) -> std::rc::Rc<Cubes> {
        let one = |d: i64, b: Bytes| std::rc::Rc::new(vec![Way(vec![(d, b)])]);
        let all = || std::rc::Rc::new(vec![Way::default()]);
        let made = std::rc::Rc::new;
        match s {
            Shape::Empty => made(Vec::new()),
            Shape::Name(_) => unreachable!("names are `name_cubes`'"),
            // A class's complement, at its own byte, or shifted at the byte it reads (where the
            // class's bytes are exact); `~~a`, `a`'s; an exact mask's complement; else nothing known.
            Shape::Not(a) => match self.shape(*a) {
                Shape::Name(n) => {
                    self.note_read(n);
                    let name = self.name_strs.borrow()[n as usize].clone();
                    match self.class_bytes.get(&name) {
                        Some(set) => one(0, Bytes::of(set).not()),
                        None => all(),
                    }
                }
                Shape::Not(b) => self.cubes_id(b, memo),
                Shape::Call(f, args) => match self.shift_of(f, &args) {
                    Some((x, k, true)) => match self.exact_of(x) {
                        Some(b) => one(k, b.not()),
                        None => all(),
                    },
                    _ => all(),
                },
                // Of a mask whose bytes are exact (a union of classes): their complement.
                _ => match self.exact_of(*a) {
                    Some(b) => one(0, b.not()),
                    None => all(),
                },
            },
            Shape::And(a, b) => {
                let (x, y) = (self.cubes_id(*a, memo), self.cubes_id(*b, memo));
                let mut v = Vec::new();
                for p in x.iter() {
                    'q: for q in y.iter() {
                        let mut c = p.clone();
                        for (d, b) in q.iter() {
                            if !c.and_at(*d, b) {
                                continue 'q;
                            }
                        }
                        v.push(c);
                    }
                }
                made(widen(v))
            }
            Shape::Or(a, b) | Shape::Xor(a, b) => {
                let mut v = (*self.cubes_id(*a, memo)).clone();
                v.extend(self.cubes_id(*b, memo).iter().cloned());
                made(widen(v))
            }
            Shape::Call(f, args) => {
                // A fill holds at its start, or at a byte its stop is not at.
                if self.is_fn(*f, "fill") {
                    return match **args {
                        [ArgShape::E(a), ArgShape::E(e)] => {
                            let mut v = (*self.cubes_id(a, memo)).clone();
                            let not_e = self.shape_id(Shape::Not(e));
                            v.extend(self.cubes_id(not_e, memo).iter().map(|c| c.iter().filter(|(d, _)| **d == 0).map(|(d, b)| (*d, *b)).collect()));
                            made(widen(v))
                        }
                        _ => all(),
                    };
                }
                // `prev(a, k)` holds `k` bytes after `a`: `a`'s byte `d` is its `d - k`.
                if let Some((a, k, _)) = self.shift_of(*f, args) {
                    return made(self.cubes_id(a, memo).iter().map(|c| c.iter().map(|(d, b)| (d + k, *b)).collect()).collect());
                }
                match args.first() {
                    Some(ArgShape::S(t)) if self.is_fn(*f, "text") && !t.is_empty() => made(vec![t.iter().enumerate().map(|(i, &c)| (i as i64, Bytes::of(&std::array::from_fn(|j| j == usize::from(c))))).collect()]),
                    _ => all(),
                }
            }
            Shape::Test(_) => all(),
        }
    }

    /// Mask `e` as code over the bytes of a row's token: over a token of code, its value outside
    /// the regions, where that is stage 1's.
    fn row_val(&mut self, e: &Expr, rule: &Option<TokenRule>) -> Result<String, String> {
        if self.regional(e)
            && !matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..)))
            && let Some(o) = self.in_region(e, None, 0)
            && !self.regional(&o)
        {
            return self.val(&o);
        }
        self.val(e)
    }

    /// The bytes a token of a code row may have after its start: its run's (as its kind's
    /// assumptions read it), its pairs' second and third bytes, none for one byte; else any.
    fn row_tail_bytes(&mut self, kind: &str, rule: &Option<TokenRule>, last: &Option<Expr>) -> [bool; 256] {
        let mut memo = HashMap::new();
        match rule {
            Some(TokenRule::Pairs { pairs, .. }) => {
                let mut v = [false; 256];
                for p in pairs {
                    for &b in p.iter().skip(1) {
                        v[usize::from(b)] = true;
                    }
                }
                v
            }
            Some(TokenRule::Run(r)) => {
                let these: Vec<(&str, &Expr)> = self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind)).map(|a| (a.1.as_str(), &a.2)).collect();
                let read = if these.is_empty() { r.clone() } else { substitute(r, &these, &self.defs) };
                self.bytes_at(&read, 0, &mut memo).bools()
            }
            // A pair whose mask never holds is one byte (`pair empty`): no byte after its first.
            None if last.is_none() => [false; 256],
            Some(TokenRule::Pair(Expr::Empty)) => [false; 256],
            _ => [true; 256],
        }
    }

    /// Whether mask `n` holds only at a region token's last byte: assumed so (`assume … at
    /// ends`), or a `&` of one.
    fn is_end_name(&self, n: &str) -> bool {
        self.x.assumed_ends.iter().any(|(m, _)| m == n) || self.defs.get(n).is_some_and(|d| self.is_end(d))
    }

    fn is_end(&self, e: &Expr) -> bool {
        match e {
            Expr::Name(n) => self.is_end_name(n),
            Expr::And(a, b) => self.is_end(a) || self.is_end(b),
            _ => false,
        }
    }

    /// `e` at `d` bytes before a region token's last byte `l` (`d` < 0: after it), as its closer
    /// leaves it (`g`): the region's masks known from the closer back to the byte before it, and
    /// to the byte after the token; a mask of stage 1 its bit there, none where its bytes are not
    /// the closer's. `None`: not known there.
    fn at_end(&mut self, e: &Expr, d: i64, g: &Geo) -> Result<Option<Known>, String> {
        // The byte's place from the closer's first.
        let r = g.ext - d;
        if !self.regional(e) {
            if matches!(e, Expr::Empty) {
                return Ok(Some(Known::No));
            }
            // The bytes known: from the one before the closer to the token's last, or to the
            // closer after it (`outside`).
            // The closer itself, at its first byte (through names and shifts): it holds.
            let mut base = e.clone();
            let mut at = r;
            loop {
                if at == 0 && format!("{base:?}") == format!("{:?}", g.closer) {
                    return Ok(Some(Known::Yes));
                }
                match &base {
                    Expr::Name(n) if self.defs.contains_key(n) && !self.class_bytes.contains_key(n) => base = self.defs[n].clone(),
                    Expr::Call(f, args) if (f == "prev" || f == "next") && matches!(args.first(), Some(Arg::E(_))) => {
                        let k = match args.get(1) {
                            Some(Arg::N(k)) => *k as i64,
                            _ => 1,
                        };
                        at += if f == "prev" { -k } else { k };
                        let Some(Arg::E(a)) = args.first() else { unreachable!() };
                        base = a.clone();
                    }
                    _ => break,
                }
            }
            // Each byte known (`q`, from the closer's first), against what `e` needs there.
            let mut memo = HashMap::new();
            for q in -1..=g.ext.max(0) {
                let (ctx, need) = (self.bytes_at(&g.closer, q, &mut memo), self.bytes_at(e, q - r, &mut memo));
                if !(0..256).any(|i| ctx[i] && need[i]) {
                    return Ok(Some(Known::No));
                }
            }
            let pos = match d {
                0 => "l".to_owned(),
                d if d > 0 => format!("l - {d}"),
                d => format!("l + {}", -d),
            };
            let v = self.val(e)?;
            return Ok(Some(Known::Test(format!("bit(&{v}, {pos})"))));
        }
        Ok(match e {
            Expr::Name(n) => {
                let kind = |p: &str| self.kinds.iter().position(|q| *n == format!("{p}_{}", q.kind));
                // After the closer: the token's own bytes are no region's; the byte after it may
                // open one.
                let after = |r: i64| if r <= g.ext { Some(Known::No) } else { None };
                // From the token's first byte to the closer: its region's fill; after its first, no
                // opener and the hidden bytes.
                let body = r < 0 && r >= -g.body;
                let filled = r < 0 && r >= -g.body - 1;
                if let Some(q) = kind("o") {
                    if r >= g.h {
                        after(r)
                    } else if r >= 0 || body || (filled && q != g.k) {
                        Some(Known::No)
                    } else {
                        None
                    }
                } else if let Some(q) = kind("f") {
                    if r >= g.h {
                        after(r)
                    } else if r >= 0 {
                        Some(Known::No)
                    } else if filled {
                        Some(if q == g.k { Known::Yes } else { Known::No })
                    } else {
                        None
                    }
                } else if let Some(def) = self.defs.get(n).cloned() {
                    return self.at_end(&def, d, g);
                } else if *n == self.hidden {
                    // The closer's bytes; none after them to the byte after the token (an opener
                    // there is not hidden).
                    if r >= g.h {
                        if r <= g.ext + 1 { Some(Known::No) } else { None }
                    } else if r >= 0 || body {
                        Some(Known::Yes)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            Expr::Not(a) => self.at_end(a, d, g)?.map(Known::not),
            Expr::And(a, b) => match (self.at_end(a, d, g)?, self.at_end(b, d, g)?) {
                (Some(Known::No), _) | (_, Some(Known::No)) => Some(Known::No),
                (Some(x), Some(y)) => Some(x.and(y)),
                _ => None,
            },
            Expr::Or(a, b) => match (self.at_end(a, d, g)?, self.at_end(b, d, g)?) {
                (Some(Known::Yes), _) | (_, Some(Known::Yes)) => Some(Known::Yes),
                (Some(x), Some(y)) => Some(x.or(y)),
                _ => None,
            },
            Expr::Xor(a, b) => match (self.at_end(a, d, g)?, self.at_end(b, d, g)?) {
                (Some(x), Some(y)) => Some(x.xor(y)),
                _ => None,
            },
            Expr::Call(f, args) if f == "prev" || f == "next" => {
                let Some(Arg::E(a)) = args.first() else { return Ok(None) };
                let k = match args.get(1) {
                    Some(Arg::N(k)) => *k as i64,
                    _ => 1,
                };
                self.at_end(a, if f == "prev" { d + k } else { d - k }, g)?
            }
            Expr::Empty => Some(Known::No),
            Expr::Call(..) | Expr::Test { .. } => None,
        })
    }

    /// The closers a region token's read may end at, each its test over `close` (the closer's
    /// first byte) and where it leaves the token's last byte (`Geo`). `None`: a closer the walk's
    /// length of is not known from its bytes.
    fn row_geos(&mut self, r: &Region, closes: &[(String, Expr, u8)]) -> Result<Option<Vec<(String, Geo)>>, String> {
        let Some(k) = self.kinds.iter().position(|q| q.kind == r.kind) else { return Ok(None) };
        let body = self.opener_body(r);
        if r.outside {
            return Ok(Some(vec![("true".to_owned(), Geo { k, ext: -1, h: 0, closer: r.closer.clone(), body })]));
        }
        let mut alts = Vec::new();
        // The earlier closers' tests, each with its bytes: one that can not be at this one's byte
        // need not be tested.
        let mut before: Vec<(String, [bool; 256])> = Vec::new();
        let test = |before: &[(String, [bool; 256])], here: &[bool; 256], t: String| before.iter().filter(|(_, b)| (0..256).any(|i| b[i] && here[i])).map(|(t, _)| t.clone()).chain([t]).collect::<Vec<_>>().join(" && ");
        let mut memo = HashMap::new();
        for (_, e, n) in closes {
            let v = self.val(e)?;
            let mine = self.bytes_at(e, 0, &mut memo).bools();
            let h = match &r.or {
                Some((c2, m)) => {
                    let mut memo = HashMap::new();
                    let (be, bc) = (self.bytes_at(e, 0, &mut memo), self.bytes_at(c2, 0, &mut memo));
                    if (0..256).all(|i| !be[i] || bc[i]) {
                        i64::from(*m)
                    } else if (0..256).all(|i| !be[i] || !bc[i]) {
                        i64::from(r.bytes)
                    } else {
                        return Ok(None);
                    }
                }
                None => i64::from(r.bytes),
            };
            alts.push((test(&before, &mine, format!("bit(&{v}, close)")), Geo { k, ext: i64::from(*n) - 1, h, closer: e.clone(), body }));
            before.push((format!("!bit(&{v}, close)"), mine));
        }
        // The region's own closer where no part's took it: its alternatives but the parts'.
        let taken: Vec<String> = closes.iter().map(|(_, e, _)| format!("{e:?}")).collect();
        fn without(e: &Expr, taken: &[String]) -> Option<Expr> {
            if taken.contains(&format!("{e:?}")) {
                return None;
            }
            match e {
                Expr::Or(a, b) => match (without(a, taken), without(b, taken)) {
                    (Some(a), Some(b)) => Some(Expr::Or(Box::new(a), Box::new(b))),
                    (x, None) | (None, x) => x,
                },
                _ => Some(e.clone()),
            }
        }
        let own = without(&r.closer, &taken).unwrap_or(Expr::Empty);
        match &r.or {
            Some((c2, m)) => {
                let v = self.val(c2)?;
                // A closer a part's takes first: none of its own.
                if !closes.iter().any(|(_, e, _)| format!("{e:?}") == format!("{c2:?}")) {
                    let mine = self.bytes_at(c2, 0, &mut memo).bools();
                    alts.push((test(&before, &mine, format!("bit(&{v}, close)")), Geo { k, ext: i64::from(*m) - 1, h: i64::from(*m), closer: c2.clone(), body }));
                }
                let mine = self.bytes_at(&own, 0, &mut memo).bools();
                alts.push((test(&before, &mine, format!("!bit(&{v}, close)")), Geo { k, ext: i64::from(r.bytes) - 1, h: i64::from(r.bytes), closer: own.clone(), body }));
            }
            None => {
                let mine = self.bytes_at(&own, 0, &mut memo).bools();
                let t = before.iter().filter(|(_, b)| (0..256).any(|i| b[i] && mine[i])).map(|(t, _)| t.clone()).collect::<Vec<_>>().join(" && ");
                let t = if t.is_empty() { "true".to_owned() } else { t };
                alts.push((t, Geo { k, ext: i64::from(r.bytes) - 1, h: i64::from(r.bytes), closer: own.clone(), body }));
            }
        }
        Ok(Some(alts))
    }

    /// Region `r`'s opener's bytes after its first that no closer can be: the closer is after them.
    fn opener_body(&self, r: &Region) -> i64 {
        // Past its bytes (`Region::opens`) at least.
        let mut body = i64::from(r.opens) - 1;
        let mut memo = HashMap::new();
        let closers = self.bytes_at(&r.closers(), 0, &mut memo);
        while body < 8 {
            let at = self.bytes_at(&r.opener, body + 1, &mut memo);
            if (0..256).any(|i| at[i] && closers[i]) {
                break;
            }
            body += 1;
        }
        body
    }

    /// `T` at the last byte of a token of region `r` (over `close` and `l`), and whether it is
    /// none at the byte after it; `None` where not known.
    fn end_value(&mut self, t: &Expr, r: &Region, closes: &[(String, Expr, u8)]) -> Result<Option<Known>, String> {
        let Some(alts) = self.row_geos(r, closes)? else { return Ok(None) };
        let mut v = Known::No;
        for (test, g) in &alts {
            // At the byte after the token: none, or the loop does not know it there.
            if !matches!(self.at_end(t, -1, g)?, Some(Known::No)) {
                return Ok(None);
            }
            let Some(here) = self.at_end(t, 0, g)? else { return Ok(None) };
            let cond = if test == "true" {
                Known::Yes
            } else if test.contains("&&") {
                Known::Test(format!("({test})"))
            } else {
                Known::Test(test.clone())
            };
            v = v.or(cond.and(here));
        }
        Ok(Some(v))
    }

    /// `e` in one place of span `sp` (`fill(prev(T), E)`, its token's last byte `l` and `c` the
    /// next byte of `E` after `l + 1`): 0 at `l`, 1 at `l + 1`, 2 after it to `c`, 3 at `c`, 4
    /// elsewhere. `None`: `e` reads the span's masks otherwise, or another's.
    fn in_span(&self, e: &Expr, sp: &Span, at: u8) -> Option<Expr> {
        let all = || Expr::Not(Box::new(Expr::Empty));
        let of = |b: bool| if b { all() } else { Expr::Empty };
        let tname = match &sp.t {
            Expr::Name(n) => n.as_str(),
            _ => return None,
        };
        let reads = |e: &Expr| reads_mask(e, &sp.f, &self.defs) || reads_mask(e, tname, &self.defs) || self.x.assumed_ends.iter().any(|(m, _)| reads_mask(e, m, &self.defs));
        if at == 2 && format!("{e:?}") == format!("{:?}", sp.e) {
            return Some(Expr::Empty);
        }
        if !reads(e) {
            return Some(e.clone());
        }
        Some(match e {
            Expr::Name(n) if *n == sp.f => of(at == 1 || at == 2),
            Expr::Name(n) if n == tname => of(at == 0),
            Expr::Name(n) => match self.defs.get(n) {
                Some(d) if !self.is_end_name(n) || n == tname => return self.in_span(d, sp, at),
                _ => return None,
            },
            Expr::Not(a) => simplify(Expr::Not(Box::new(self.in_span(a, sp, at)?))),
            Expr::And(a, b) => simplify(Expr::And(Box::new(self.in_span(a, sp, at)?), Box::new(self.in_span(b, sp, at)?))),
            Expr::Or(a, b) => simplify(Expr::Or(Box::new(self.in_span(a, sp, at)?), Box::new(self.in_span(b, sp, at)?))),
            Expr::Xor(a, b) => simplify(Expr::Xor(Box::new(self.in_span(a, sp, at)?), Box::new(self.in_span(b, sp, at)?))),
            // The byte before: the span's at `l + 1` and after, to `c`; `T`'s at `l + 1`.
            Expr::Call(f, args) if f == "prev" && matches!(args.get(1), None | Some(Arg::N(1))) => match args.first() {
                Some(Arg::E(Expr::Name(n))) if *n == sp.f => of(at == 2 || at == 3),
                Some(Arg::E(Expr::Name(n))) if n == tname => of(at == 1),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// Whether `e` holds only at a region token's start (nowhere outside one, nor after its
    /// start).
    fn only_at_starts(&self, e: &Expr) -> bool {
        let n = self.opens.as_ref().map_or(0, Vec::len);
        matches!(self.in_region(e, None, 0), Some(Expr::Empty)) && (0..n).all(|k| matches!(self.in_region(e, Some(k), 1), Some(Expr::Empty)) && matches!(self.in_region(e, Some(k), 2), Some(Expr::Empty)))
    }

    /// Escape `why` of `e`, made of a span the token loop keeps, as its tests (`Span`): where
    /// it opens, at the starts in it, at its end.
    fn span_escape(&mut self, why: &str, e: &Expr, skip: Option<&Expr>) -> Result<bool, String> {
        for i in 0..self.spans.len() {
            let sp = &self.spans[i];
            let Some(places) = (0..5).map(|at| self.in_span(e, sp, at)).collect::<Option<Vec<Expr>>>() else { continue };
            let Ok([p0, p1, p2, p3, p4]) = <[Expr; 5]>::try_from(places) else { continue };
            if !matches!(p0, Expr::Empty) || !matches!(p4, Expr::Empty) {
                continue;
            }
            let stop = sp.e.clone();
            let mut memo = HashMap::new();
            let at_stop = self.bytes_at(&stop, 0, &mut memo);
            let skipped = skip.map(|k| self.bytes_at(k, 0, &mut memo)).unwrap_or(Bytes::NONE);
            if (0..256).any(|b| at_stop[b] && skipped[b]) {
                continue;
            }
            let mut open = Vec::new();
            let mut starts = None;
            let mut at_end = None;
            let mut passed = None;
            // In it, from `l + 1` to `c`: a mask of stage 1 tested where it opens; one only at
            // a region's start, at the starts in it.
            let (e1, e2) = (matches!(p1, Expr::Empty), matches!(p2, Expr::Empty));
            if !self.regional(&p1) && !self.regional(&p2) {
                if !e1 && !e2 && format!("{p1:?}") == format!("{p2:?}") {
                    open.push(format!("any_in(&{}, l + 1, c - 1)", self.val(&p1)?));
                } else {
                    if !e1 {
                        open.push(format!("bit(&{}, l + 1)", self.val(&p1)?));
                    }
                    if !e2 {
                        open.push(format!("any_in(&{}, l + 2, c - 1)", self.val(&p2)?));
                    }
                }
            } else if (e1 || self.only_at_starts(&p1)) && (e2 || self.only_at_starts(&p2)) {
                let first = if e1 { None } else { self.at_start(&p1)? };
                let rest = if e2 { None } else { self.at_start(&p2)? };
                if (!e1 && first.is_none()) || (!e2 && rest.is_none()) {
                    continue;
                }
                starts = Some((first, rest));
            } else {
                continue;
            }
            // At `c`: a mask of stage 1 tested where it opens; else at a start there, and where
            // a token covers it, its value inside a token there.
            if !matches!(p3, Expr::Empty) {
                if !self.regional(&p3) {
                    open.push(format!("c < n && bit(&{}, c)", self.val(&p3)?));
                } else {
                    let Some(here) = self.at_start(&p3)? else { continue };
                    let n = self.opens.as_ref().map_or(0, Vec::len);
                    let mut inside = vec![self.in_region_of(&p3, None, 0, &Ctx::of(at_stop), &mut HashMap::new())];
                    for k in 0..n {
                        for part in 1..3 {
                            inside.push(self.in_region_of(&p3, Some(k), part, &Ctx::of(at_stop), &mut HashMap::new()));
                        }
                    }
                    let Some(inside) = inside.into_iter().collect::<Option<Vec<Expr>>>() else { continue };
                    let inside = inside.into_iter().reduce(|a, b| simplify(Expr::Or(Box::new(a), Box::new(b)))).unwrap_or(Expr::Empty);
                    if self.regional(&inside) {
                        continue;
                    }
                    at_end = Some(here);
                    // Its byte is one of `E`'s: where it is `E`, it holds.
                    if format!("{inside:?}") == format!("{stop:?}") {
                        passed = Some("true".to_owned());
                    } else if !matches!(inside, Expr::Empty) {
                        passed = Some(format!("bit(&{}, c)", self.val(&inside)?));
                    }
                }
            }
            let sp = &mut self.spans[i];
            if !open.is_empty() {
                sp.open.push((why.to_owned(), open.join(" || ")));
            }
            if let Some((first, rest)) = starts {
                sp.starts.push((why.to_owned(), first, rest));
            }
            if let Some(h) = at_end {
                sp.at_end.push((why.to_owned(), h));
            }
            if let Some(p) = passed {
                sp.passed.push((why.to_owned(), p));
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// `e` with the masks token kind `kind` assumes (`assume … in KIND m = x`) as assumed, by name:
    /// a name whose definition reads one is its definition so read.
    fn kind_names(&self, kind: &str, e: &Expr, depth: usize, prev_in: bool) -> Expr {
        self.kind_names_of(kind, e, depth, false, prev_in)
    }

    /// `kind_names`; with `empties`, of the masks the kind assumes empty alone.
    fn kind_names_of(&self, kind: &str, e: &Expr, depth: usize, empties: bool, prev_in: bool) -> Expr {
        let r = |x: &Expr| Box::new(self.kind_names_of(kind, x, depth + 1, empties, prev_in));
        match e {
            Expr::Name(n) => {
                if let Some(a) = self.x.assumed.iter().find(|a| a.0.as_deref() == Some(kind) && a.1 == *n && (!empties || a.2 == Expr::Empty)) {
                    return a.2.clone();
                }
                match self.defs.get(n) {
                    Some(d) if depth < 16 => {
                        let read = self.kind_names_of(kind, d, depth + 1, empties, prev_in);
                        if read == *d { e.clone() } else { read }
                    }
                    _ => e.clone(),
                }
            }
            Expr::Not(a) => Expr::Not(r(a)),
            Expr::And(a, b) => Expr::And(r(a), r(b)),
            Expr::Or(a, b) => Expr::Or(r(a), r(b)),
            Expr::Xor(a, b) => Expr::Xor(r(a), r(b)),
            // The byte before, the token's (`prev_in`): as the byte's.
            Expr::Call(f, args) if prev_in && f == "prev" && args.len() == 1 && let Arg::E(x) = &args[0] => {
                Expr::Call(f.clone(), vec![Arg::E(self.kind_names_of(kind, x, depth + 1, empties, false))])
            }
            // Else a call reads bytes about the byte, which may be outside the token: as it is.
            _ => e.clone(),
        }
    }

    /// `e`, made of the masks in place (`in_region`), as token kind `kind`'s assumptions read it
    /// (`assume … in KIND m = x`): each assumed mask so made replaced where it is a part of it, and
    /// each term of a union assumed empty empty too.
    fn kind_read(&self, kind: &str, e: &Expr, prev_in: bool) -> Expr {
        let these: Vec<(String, Expr)> = self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind)).map(|a| (a.1.clone(), a.2.clone())).collect();
        let mut read = e.clone();
        for (m, to) in &these {
            if let (Some(from), Some(to)) = (self.in_region(&Expr::Name(m.clone()), None, 0), self.in_region(to, None, 0)) {
                read = replace_here(&read, &from, &to, prev_in);
                if to == Expr::Empty {
                    let mut ts = Vec::new();
                    or_terms(&from, &mut ts);
                    for t in ts.iter().filter(|_| ts.len() > 1) {
                        read = replace_here(&read, t, &Expr::Empty, prev_in);
                    }
                }
            }
        }
        simplify_all(read)
    }

    /// Escape `why` of `e`, which reads a fill the loop keeps and holds only at a token's start
    /// (at no skipped byte, none in a token of code after its start, none in a region after its
    /// start): tested at each start.
    fn start_escape(&mut self, why: &str, e: &Expr, rows: &[(usize, &Stmt)]) -> Result<bool, String> {
        if !self.reads_fill(e) && !self.reads_x_only(e) {
            return Ok(false);
        }
        let n = self.opens.as_ref().map_or(0, Vec::len);
        // Where it may hold: the masks kept for their `X` alone read as every byte, as the fills the loop keeps are.
        let wide = self.x_only_as_all(e);
        let Some(v) = self.in_region(&wide, None, 0) else { return Ok(false) };
        let at = self.bytes_at(&self.fills_as_all(&v), 0, &mut HashMap::new()).bools();
        if (0..256).any(|i| at[i] && self.skipped[i]) {
            return self.gap_escape(why, e, rows);
        }
        let mut tails = Vec::new();
        for (row, st) in rows {
            let Stmt::Token { kind, start, last, rule, .. } = st else { continue };
            if matches!(rule, Some(TokenRule::Inside(..) | TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                continue;
            }
            let tb = self.row_tail_bytes(kind, rule, last);
            if (0..256).any(|i| at[i] && tb[i]) {
                // Over the token's bytes after its first, where it is `A & prev(G)`.
                let sb = self.bytes_at(start, 0, &mut HashMap::new());
                let all: [bool; 256] = std::array::from_fn(|i| (sb[i] && !self.skipped[i]) || tb[i]);
                let Some(t) = self.tail_escape(e, *row, kind, &tb, &all)? else { return Ok(false) };
                if t != "false" {
                    tails.push((why.to_owned(), *row, t));
                }
            }
        }
        if !(0..n).all(|k| (1..3).all(|part| matches!(self.in_region(&wide, Some(k), part), Some(Expr::Empty)))) {
            return Ok(false);
        }
        let Some(here) = self.at_start(e)? else { return Ok(false) };
        if here != "false" {
            // Tested in each row it may hold at the start of, as the row's bytes read it.
            self.start_checks.push((why.to_owned(), e.clone(), at));
        }
        self.tail_checks.extend(tails);
        Ok(true)
    }

    /// Escape `why` of `e`, `prev(F) & prev(C) & R` for a fill `F` the loop keeps, `C` a class at no
    /// skipped byte and `R` of the bytes, which holds at skipped bytes: only at a gap's first byte
    /// (`at`, the token before's last byte `C`, which no gap byte is) or, where the gap is empty, at
    /// the token's first, so at `at` either way. Where a token's byte after its first may be `R`, `C`
    /// is none of the token's; in a region, none after its start. Tested at each token's start, as
    /// the lean parser asks what follows a token, and at the file's end.
    fn gap_escape(&mut self, why: &str, e: &Expr, rows: &[(usize, &Stmt)]) -> Result<bool, String> {
        let mut cs = Vec::new();
        or_and(e, &mut cs);
        let prev_of = |c: &Expr| match c {
            Expr::Call(f, args) if f == "prev" && args.len() == 1 => match &args[0] {
                Arg::E(a) => Some(a.clone()),
                _ => None,
            },
            _ => None,
        };
        let (mut fill, mut class, mut rest) = (None, None, Vec::new());
        for c in &cs {
            match prev_of(c) {
                Some(a) if fill.is_none() && self.fill_of(&a).is_some() => fill = self.fill_of(&a),
                Some(a) if class.is_none() && self.exact_bytes(&a).is_some_and(|b| (0..256).all(|i| !(b[i] && self.skipped[i]))) => class = Some(a),
                _ => rest.push(c.clone()),
            }
        }
        let (Some(i), Some(c)) = (fill, class) else { return Ok(false) };
        let Some(r) = rest.into_iter().reduce(|a, b| Expr::And(Box::new(a), Box::new(b))) else { return Ok(false) };
        let Some(r0) = self.in_region(&r, None, 0) else { return Ok(false) };
        // The bytes each may hold at: what a token's bytes may meet.
        let (rb, cb) = (self.bytes_at(&r0, 0, &mut HashMap::new()), self.bytes_at(&c, 0, &mut HashMap::new()));
        for (_, st) in rows {
            let Stmt::Token { kind, start, last, rule, .. } = st else { continue };
            if matches!(rule, Some(TokenRule::Inside(..) | TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                continue;
            }
            let tb = Bytes::of(&self.row_tail_bytes(kind, rule, last));
            let sb = self.bytes_at(&self.start_assumed(start), 0, &mut HashMap::new());
            if tb.meets(&rb) && (tb.meets(&cb) || sb.meets(&cb)) {
                return Ok(false);
            }
        }
        let n = self.opens.as_ref().map_or(0, Vec::len);
        // In a region after its start: a factor none there, or for each part the byte before may be in
        // (the part before, or the same), a `prev(Y)` whose `Y` is none there. A fill the loop keeps is
        // none after a region token's start where it is none at every region token's last byte (it is
        // the same over a region token's bytes after its start).
        let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
        let fill_after = |g: &Gen, y: &Expr| g.fill_of(y).is_some_and(|j| {
            let rs: Vec<&RowFill> = g.fills[j].info.iter().filter(|r| r.region).collect();
            !rs.is_empty() && rs.iter().all(|r| matches!(r.at_l, Known::No))
        });
        for k in 0..n {
            for part in 1..3u8 {
                let here = cs.iter().any(|f| none(self.in_region(f, Some(k), part)));
                let before = [part - 1, part].iter().all(|&p| {
                    cs.iter().any(|f| prev_of(f).is_some_and(|y| none(self.in_region(&y, Some(k), p)) || (p > 0 && fill_after(self, &y))))
                });
                if !here && !before {
                    return Ok(false);
                }
            }
        }
        let t = format!("at > 0 && at < n && fill_{i} && bit(&{}, at - 1) && bit(&{}, at)", self.val(&c)?, self.val(&r0)?);
        self.gap_escapes.push((why.replace('\n', "\\n").replace('\r', "\\r"), t));
        Ok(true)
    }

    /// `e`, `A & prev(G)` for `A` of stage 1 outside the regions and `G` a fill within `F`
    /// (`within_fill`), over a token of row `row`'s bytes after its first, where no `F` starts:
    /// `F` holds from the first byte to the first stop over them, `G` from the first byte or the
    /// first `Y` over them, so an `A` after one of them and up to that stop.
    fn tail_escape(&mut self, e: &Expr, row: usize, kind: &str, tb: &[bool; 256], all: &[bool; 256]) -> Result<Option<String>, String> {
        let mut factors = Vec::new();
        fn conj<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
            if let Expr::And(a, b) = e {
                conj(a, out);
                conj(b, out);
            } else {
                out.push(e);
            }
        }
        conj(e, &mut factors);
        let is_g = |g: &Gen, x: &Expr| match x {
            Expr::Call(p, pa) if p == "prev" && pa.len() == 1 => match &pa[0] {
                Arg::E(a) => g.fill_of(a).filter(|&i| g.fills[i].within.is_some()),
                _ => None,
            },
            _ => None,
        };
        // `A & prev(M)`, `M` kept for its `X` alone: `M` a byte before, over the token's bytes after its
        // first, is its terms there, each a fill the loop keeps that the token neither starts nor stops
        // (its value at the start) or one the token's kind assumes empty (`assume … in KIND`), as the
        // lean lexer tells a name's letters past ASCII as it reads the name (`name_end`'s `wide`).
        let xo: Vec<usize> = factors
            .iter()
            .filter_map(|x| match x {
                Expr::Call(p, pa) if p == "prev" && pa.len() == 1 => match &pa[0] {
                    Arg::E(a) => self.fill_x_of(a).filter(|&i| self.fills[i].only_x),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if let [i] = xo.as_slice() {
            let i = *i;
            let mut a = Expr::Not(Box::new(Expr::Empty));
            for x in &factors {
                let own = matches!(x, Expr::Call(p, pa) if p == "prev" && pa.len() == 1 && matches!(&pa[0], Arg::E(m) if self.fill_x_of(m) == Some(i)));
                if !own {
                    a = Expr::And(Box::new(a), Box::new((*x).clone()));
                }
            }
            let Some(a0) = self.in_region(&simplify_all(a), None, 0) else { return Ok(None) };
            if self.regional(&a0) || self.reads_fill(&a0) {
                return Ok(None);
            }
            let named = self.kind_names_of(kind, &self.fills[i].x.clone(), 0, true, true);
            let Some(m0) = self.in_region(&simplify_all(named.clone()), None, 0) else { return Ok(None) };
            let mut terms = Vec::new();
            or_terms(&m0, &mut terms);
            let mut at_s = Known::No;
            for t in terms.iter().filter(|t| !matches!(t, Expr::Empty)) {
                let Some(j) = self.fill_of(t).filter(|&j| !self.fills[j].only_x && self.fills[j].within.is_none()) else { return Ok(None) };
                let Some(r) = self.fills[j].info.iter().find(|r| r.row == row) else { return Ok(None) };
                // Over the bytes after the first, as the kind's assumptions read them, each byte before
                // one of the token's: the fill neither starts nor stops.
                let Expr::Call(_, fa) = t else { return Ok(None) };
                let [Arg::E(fs), Arg::E(fe)] = fa.as_slice() else { return Ok(None) };
                let mut at_tail = Ctx::of(*tb);
                at_tail.0[3] = (*all).into();
                // None where no way it may hold (`cubes`) fits the bytes there.
                let none = |g: &Gen, x: &Expr| {
                    let Some(v) = g.in_region_of(&simplify_all(g.kind_names(kind, x, 0, true)), None, 0, &at_tail, &mut HashMap::new()) else { return false };
                    !g.regional(&v) && g.cubes(&v, &mut HashMap::new()).iter().all(|c| !c.iter().all(|(o, b)| at_tail.at(*o).meets(b)))
                };
                if r.region || !none(self, fs) || !none(self, fe) {
                    return Ok(None);
                }
                at_s = at_s.or(r.at_s.clone());
            }
            if matches!(at_s, Known::No) || matches!(a0, Expr::Empty) {
                return Ok(Some("false".to_owned()));
            }
            let av = self.val(&a0)?;
            let t = at_s.and(Known::Test(format!("any_in(&{av}, s + 1, l)"))).code();
            // Read as the kind's assumptions read it, not proved: a test build checks it against the escape.
            let proved = self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind)).all(|a| a.3);
            if !proved {
                let ev = self.val(e)?;
                return Ok(Some(format!("{{ let t = {t};\n                #[cfg(feature = \"test-hooks\")]\n                assert_eq!(t, any_in(&{ev}, s + 1, l), \"assume in {kind}: an escape over the token's bytes after its first, by byte {{l}}\");\n                t }}")));
            }
            return Ok(Some(t));
        }
        let gs: Vec<usize> = factors.iter().filter_map(|x| is_g(self, x)).collect();
        let [i] = gs.as_slice() else { return Ok(None) };
        let i = *i;
        let mut a = Expr::Not(Box::new(Expr::Empty));
        for x in &factors {
            if is_g(self, x).is_none() {
                a = Expr::And(Box::new(a), Box::new((*x).clone()));
            }
        }
        let Some(a0) = self.in_region(&simplify_all(a), None, 0) else { return Ok(None) };
        if self.regional(&a0) || self.reads_fill(&a0) {
            return Ok(None);
        }
        let j = self.fills[i].within.unwrap_or_default();
        let (Some(fr), Some(gr)) = (self.fills[j].info.iter().find(|r| r.row == row), self.fills[i].info.iter().find(|r| r.row == row)) else { return Ok(None) };
        if fr.tail_starts || fr.region {
            return Ok(None);
        }
        let (f_s, g_s, stop) = (fr.at_s.clone(), gr.at_s.clone(), fr.tail_stop.clone());
        if matches!(f_s, Known::No) || matches!(a0, Expr::Empty) {
            return Ok(Some("false".to_owned()));
        }
        let av = self.val(&a0)?;
        let e1 = if matches!(stop, Known::No) {
            "l".to_owned()
        } else {
            format!("first_in(&{}, s + 1, l).unwrap_or(l)", self.val(&self.fills[j].stop0.clone())?)
        };
        let y = self.fills[i].start0.clone();
        let from_y = if matches!(y, Expr::Empty) { Known::No } else { Known::Test(format!("first_in(&{}, s + 1, e1).is_some_and(|y1| any_in(&{av}, y1 + 1, e1))", self.val(&y)?)) };
        let t = f_s.and(Known::Test(format!("{{ let e1 = {e1}; {} }}", g_s.and(Known::Test(format!("any_in(&{av}, s + 1, e1)"))).or(from_y).code())));
        Ok(Some(t.code()))
    }

    /// Escape `why` of `e`, each of its terms `prev(X, j) & Y` where `X` holds in no region's part and
    /// `Y` is a mask of stage 1: at a byte `j` after one outside the region tokens, `prev(X₀, j) & Y`
    /// (`X₀` its value there); else none. So it is tested over each stretch of code between region
    /// tokens, shifted by `j`, as the loop reaches a region token and after the loop.
    fn stretch_escape(&mut self, why: &str, e: &Expr) -> Result<bool, String> {
        if self.opens.is_none() || !self.regional(e) {
            return Ok(false);
        }
        let mut terms = vec![e.clone()];
        let mut flat = Vec::new();
        while let Some(t) = terms.pop() {
            match t {
                Expr::Or(a, b) => {
                    terms.push(*a);
                    terms.push(*b);
                }
                t => flat.push(t),
            }
        }
        let none = |v: Option<Expr>| matches!(v, Some(Expr::Empty));
        let mut out = Vec::new();
        let mut on_tokens = Vec::new();
        for t in flat {
            let mut cs = vec![t];
            let mut conj = Vec::new();
            while let Some(c) = cs.pop() {
                match c {
                    Expr::And(a, b) => {
                        cs.push(*a);
                        cs.push(*b);
                    }
                    c => conj.push(c),
                }
            }
            let (reg, rest): (Vec<Expr>, Vec<Expr>) = conj.into_iter().partition(|c| self.regional(c));
            let [Expr::Call(f, args)] = reg.as_slice() else { return Ok(false) };
            let (Some(Arg::E(x)), j) = (args.first(), match args.get(1) {
                None => 1,
                Some(Arg::N(j)) => *j as i64,
                _ => return Ok(false),
            }) else { return Ok(false) };
            if f != "prev" || j < 1 {
                return Ok(false);
            }
            // `X` in no part of any region.
            for k in 0..self.kinds.len() {
                if !none(self.in_region(x, Some(k), 0)) || !none(self.in_region(x, Some(k), 1)) || !self.closer_parts(x, k).is_some_and(|p| p.iter().all(|(_, v)| v.iter().all(|v| matches!(v, Expr::Empty)))) {
                    return Ok(false);
                }
            }
            let Some(x0) = self.in_region(x, None, 0).filter(|v| !self.regional(v)) else { return Ok(false) };
            let mut y = Expr::Not(Box::new(Expr::Empty));
            for r in &rest {
                y = Expr::And(Box::new(y), Box::new(r.clone()));
            }
            on_tokens.push(Expr::And(Box::new(x0.clone()), Box::new(Expr::Call("next".to_owned(), vec![Arg::E(simplify(y)), Arg::N(j as _)]))));
            let mut t = Expr::Call("prev".to_owned(), vec![Arg::E(x0), Arg::N(j as _)]);
            for r in rest {
                t = Expr::And(Box::new(t), Box::new(r));
            }
            out.push((j, simplify(t)));
        }
        // Where no `X₀` is a skipped byte, each holds at a byte of a token of code: tested over
        // each such token's bytes, `X₀ & next(Y, j)`, as the lean lexer reads the token.
        let skipped = self.skipped;
        if on_tokens.iter().all(|t| {
            let Expr::And(x0, _) = t else { return false };
            let b = self.bytes_at(x0, 0, &mut HashMap::new());
            !(0..256).any(|i| b[i] && skipped[i])
        }) {
            let mut v = Expr::Empty;
            for t in on_tokens {
                v = if matches!(v, Expr::Empty) { t } else { Expr::Or(Box::new(v), Box::new(t)) };
            }
            let v = simplify(v);
            let name = self.val(&v)?;
            // The mask is shifted back by its `prev`'s distance: its anchor too, where every term's is one.
            let js: Vec<i64> = out.iter().map(|(j, _)| *j).collect();
            let at = anchor(e, &self.defs).filter(|_| js.windows(2).all(|w| w[0] == w[1])).map(|(ys, a)| (ys, i64::from(a) - js.first().copied().unwrap_or(0)));
            self.code_checks.push((why.to_owned(), name, v, at, conjuncts(e)));
            return Ok(true);
        }
        let mut code = Vec::new();
        for (j, t) in out {
            code.push((j, self.val(&t)?));
        }
        self.stretch_checks.push((why.to_owned(), code));
        Ok(true)
    }

    /// `e` with each mask made of the regions written out by its definition, down to `code`, which
    /// is `code_l`; `None` where one is not so.
    fn of_code(&self, e: &Expr) -> Option<Expr> {
        if !self.regional(e) {
            return Some(e.clone());
        }
        Some(match e {
            Expr::Name(n) if n == "code" => Expr::Name("code_l".to_owned()),
            Expr::Name(n) => self.of_code(self.defs.get(n)?)?,
            Expr::Not(a) => Expr::Not(Box::new(self.of_code(a)?)),
            Expr::And(a, b) => Expr::And(Box::new(self.of_code(a)?), Box::new(self.of_code(b)?)),
            Expr::Or(a, b) => Expr::Or(Box::new(self.of_code(a)?), Box::new(self.of_code(b)?)),
            Expr::Xor(a, b) => Expr::Xor(Box::new(self.of_code(a)?), Box::new(self.of_code(b)?)),
            Expr::Call(f, args) => Expr::Call(f.clone(), args.iter().map(|a| match a {
                Arg::E(x) => self.of_code(x).map(Arg::E),
                a => Some(a.clone()),
            }).collect::<Option<Vec<_>>>()?),
            Expr::Empty | Expr::Test { .. } => return None,
        })
    }

    /// Whether `e` is made of the bytes alone: classes, texts and their shifts, no region's mask, no fill.
    fn bytes_only(&self, e: &Expr, depth: usize) -> bool {
        if depth > 32 {
            return false;
        }
        match e {
            Expr::Name(n) => n != "code" && !self.regional.contains(n) && self.defs.get(n).is_none_or(|d| self.bytes_only(d, depth + 1)),
            Expr::Not(a) => self.bytes_only(a, depth + 1),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => self.bytes_only(a, depth + 1) && self.bytes_only(b, depth + 1),
            Expr::Call(f, args) => matches!(f.as_str(), "prev" | "next" | "text") && args.iter().all(|a| !matches!(a, Arg::E(x) if !self.bytes_only(x, depth + 1))),
            Expr::Empty | Expr::Test { .. } => false,
        }
    }

    /// Escape `why` of `e`, made of the regions through `code` alone: after the loop, of the bytes
    /// outside its region tokens, which it records (`code_l`). The test build checks the record is
    /// the regions' `code`.
    fn code_escape(&mut self, why: &str, e: &Expr) -> Result<bool, String> {
        if self.opens.is_none() || !self.defs.contains_key("code") {
            return Ok(false);
        }
        let Some(x) = self.of_code(e) else { return Ok(false) };
        if !self.regional.contains("code_l") {
            self.regional.insert("code_l".to_owned());
            self.forget_name("code_l");
            self.names.insert("code_l".to_owned(), "code_l".to_owned());
        }
        let why_l = why.replace('\n', "\\n").replace('\r', "\\r");
        // Its factors of the bytes alone (`semicolon`, `prev(gt)`): where they hold, the escape is tested at the byte,
        // the rest read back from there, as the lean lexer looks at a `;`'s line only at the `;`.
        let bytes_part = conjuncts(e).into_iter().filter(|f| self.bytes_only(f, 0)).reduce(|a, b| Expr::And(Box::new(a), Box::new(b)));
        if let Some(bp) = bytes_part {
            let stmts = self.x.stmts;
            let rare = self.rare.get_or_insert_with(|| {
                let mut b = bytes::Bytes::new(stmts, HashMap::new(), HashMap::new());
                b.set_partial();
                b.code_fn = true;
                b.tag = "r";
                b
            });
            if let Ok(call) = rare.at(e, "q", 0) {
                let before = std::mem::take(&mut self.body);
                let v = self.val(&bp);
                let lines = std::mem::replace(&mut self.body, before);
                let v = v?;
                let k = self.next;
                self.next += 1;
                let _ = write!(self.code_after, "{lines}    let rare_{k}: Vec<u64> = (0..nw).map(|i| {v}[i]).collect();\n    // {why_l}\n    refused |= any_at(&rare_{k}, |q| {call});\n");
                return Ok(true);
            }
        }
        let before = std::mem::take(&mut self.body);
        let open = self.open_pass.take();
        self.in_lane = true;
        let v = self.val(&x);
        self.in_lane = false;
        self.open_pass = open;
        let lines = std::mem::replace(&mut self.body, before);
        let v = v?;
        let _ = write!(self.code_after, "{lines}    // {why_l}\n    refused |= any(&{v});\n");
        Ok(true)
    }

    /// Whether `e` is the file's last byte (`~next(~empty)`, or a mask of it): it is never in a
    /// region that closes, whose closer comes after it.
    fn is_last_byte(&self, e: &Expr) -> bool {
        match e {
            Expr::Name(n) => self.defs.get(n).is_some_and(|d| self.is_last_byte(d)),
            Expr::Not(a) => matches!(&**a, Expr::Call(f, args) if f == "next" && args.len() == 1 && matches!(&args[0], Arg::E(Expr::Not(x)) if matches!(**x, Expr::Empty))),
            _ => false,
        }
    }

    /// Escape `why` of `e`, made of the regions, as tests where each region's token reads it:
    /// where it holds nowhere outside a region token, and only in regions a token reads.
    fn region_escape(&mut self, why: &str, e: &Expr, read: &[usize], skip: Option<&Expr>) -> Result<bool, String> {
        let Some(n) = self.opens.as_ref().map(|o| o.len()) else { return Ok(false) };
        // Outside every region token: none, or a mask of stage 1 tested over each token of code
        // (the loop's bytes but the skipped ones, which it must hold at none of).
        let outside = match self.in_region(e, None, 0) {
            Some(Expr::Empty) => None,
            Some(v) if !self.regional(&v) => {
                let at = self.bytes_at(&v, 0, &mut HashMap::new());
                let skipped = skip.map(|k| self.bytes_at(k, 0, &mut HashMap::new())).unwrap_or(Bytes::NONE);
                // A skipped byte it may hold at: not one test a token.
                if (0..256).any(|i| at[i] && skipped[i]) {
                    return Ok(false);
                }
                Some(v)
            }
            _ => return Ok(false),
        };
        let mut found = Vec::new();
        // A region that closes has its closer after the file's last byte: at its start and in it, never.
        let kept = |x: Expr, closer: bool| if matches!(x, Expr::Empty) || (!closer && self.is_last_byte(&x)) { None } else { Some(x) };
        for k in 0..n {
            let mut parts: [Option<Expr>; 3] = [None, None, None];
            // The body: one mask, or one at each of its first bytes and one after.
            let mut body: Vec<(i64, Option<i64>, Expr)> = Vec::new();
            for part in 0..3u8 {
                match self.in_region(e, Some(k), part) {
                    Some(x) if part == 1 => {
                        if let Some(x) = kept(x, false) {
                            body.push((1, None, x));
                        }
                    }
                    Some(x) => parts[usize::from(part)] = kept(x, part == 2),
                    None if part == 1 => {
                        let Some(v) = self.body_parts(e, k) else { return Ok(false) };
                        for (i, x) in v.into_iter().enumerate() {
                            let q = i as i64 + 1;
                            let Some(x) = kept(x, false) else { continue };
                            match body.last_mut() {
                                Some((_, hi, y)) if format!("{y:?}") == format!("{x:?}") && *hi == Some(q - 1) => *hi = if q == 5 { None } else { Some(q) },
                                _ => body.push((q, if q == 5 { None } else { Some(q) }, x)),
                            }
                        }
                    }
                    None => return Ok(false),
                }
            }
            if parts.iter().any(Option::is_some) || !body.is_empty() {
                if !read.contains(&k) {
                    return Ok(false);
                }
                found.push((k, parts, body));
            }
        }
        if self.region_checks.len() < n {
            self.region_checks.resize(n, Vec::new());
        }
        for (k, parts, body) in found {
            let mut v: [Option<String>; 2] = [None, None];
            for (i, x) in [&parts[0], &parts[2]].into_iter().enumerate() {
                if let Some(x) = x {
                    v[i] = Some(self.val(x)?);
                }
            }
            let mut b = Vec::new();
            let mut run = None;
            for (lo, hi, x) in body {
                // `fill(A, E) & X`: the run from `A` to before `E` (`fill`), `X` at one of its bytes.
                if lo == 1 && hi.is_none() {
                    let cs = conjuncts(&x);
                    let fills: Vec<usize> = (0..cs.len()).filter(|&i| matches!(&cs[i], Expr::Call(f, a) if f == "fill" && a.len() == 2)).collect();
                    if let [i] = fills.as_slice()
                        && let Expr::Call(_, a) = &cs[*i]
                        && let [::bitlex::syntax::Arg::E(sa), ::bitlex::syntax::Arg::E(ea)] = a.as_slice()
                        && cs.len() > 1
                    {
                        let xs = cs.iter().enumerate().filter(|(j, _)| j != i).map(|(_, c)| c.clone()).reduce(|p, q| Expr::And(Box::new(p), Box::new(q))).expect("a test");
                        run = Some((self.val(sa)?, self.val(ea)?, self.val(&xs)?, sa.clone(), xs));
                    }
                }
                b.push((lo, hi, self.val(&x)?, x));
            }
            self.region_checks[k].push(RegionCheck { why: why.to_owned(), at: v[0].clone(), body: b, closer: v[1].clone(), run });
        }
        if let Some(v) = outside {
            let name = self.val(&v)?;
            let at = anchor(e, &self.defs).map(|(ys, a)| (ys, i64::from(a)));
            self.code_checks.push((why.to_owned(), name, v, at, conjuncts(e)));
        }
        Ok(true)
    }

    /// The tests of region `kind`'s escapes in its token's read, once its closer `c` and its last
    /// byte `last` are known; empty for none.
    fn region_tests(&self, kind: &str) -> String {
        let Some(k) = self.opens.as_ref().and_then(|o| o.iter().position(|(q, _, _)| q == kind)) else { return String::new() };
        let mut out = String::new();
        // A sigil's string (`sclose`): an escape over its whole body that holds only at a stop byte (`sstop`) is a test
        // at each stop, all of them in one walk from stop to stop, as the lean parser's `string_literal` tells each at
        // its byte.
        let stop = match (self.sigil_bytes, self.sigil_ends.contains_key(kind) && self.deep.is_none()) {
            (Some([q, e, d, _]), true) => Some(Bytes::of(&std::array::from_fn(|i| i == usize::from(q) || i == usize::from(e) || i == usize::from(d)))),
            _ => None,
        };
        let at_stops = |x: &Expr| stop.as_ref().is_some_and(|st| {
            let b = self.bytes_at(x, 0, &mut HashMap::new());
            (0..256).all(|i| !b.has(i) || st.has(i))
        });
        let mut walk: Vec<(String, String)> = Vec::new();
        for RegionCheck { why, at, body, closer, run } in self.region_checks.get(k).map(Vec::as_slice).unwrap_or(&[]) {
            if let (None, [(1, None, m, x)], None) = (at, body.as_slice(), closer)
                && at_stops(x)
            {
                walk.push((why.clone(), format!("bit(&{m}, q)")));
                continue;
            }
            // A fill from a stop: at the stop its start holds at, its bytes to before its end, as the lean lexer's
            // `name_end` reads a template's name; `X` holds at none of the start's bytes.
            if let (None, [(1, None, _, _)], None, Some((a, e, t, ax, tx))) = (at, body.as_slice(), closer, run)
                && at_stops(ax)
                && {
                    let (b, c) = (self.bytes_at(ax, 0, &mut HashMap::new()), self.bytes_at(tx, 0, &mut HashMap::new()));
                    (0..256).all(|i| !(b.has(i) && c.has(i)))
                }
            {
                walk.push((why.clone(), format!("(bit(&{a}, q) && (q + 1..c).take_while(|&r| !bit(&{e}, r)).any(|r| bit(&{t}, r)))")));
                continue;
            }
            let mut tests = Vec::new();
            match (at, body.as_slice()) {
                // The same mask at the start and after it: one range.
                (Some(a), [(1, None, i, _)]) if a == i => tests.push(format!("any_in(&{a}, s, c - 1)")),
                _ => {
                    if let Some(m) = at {
                        tests.push(format!("bit(&{m}, s)"));
                    }
                    for (lo, hi, m, _) in body {
                        tests.push(match hi {
                            None => format!("any_in(&{m}, s + {lo}, c - 1)"),
                            Some(h) if h == lo => format!("(s + {lo} < c && bit(&{m}, s + {lo}))"),
                            Some(h) => format!("any_in(&{m}, s + {lo}, (s + {h}).min(c - 1))"),
                        });
                    }
                }
            }
            if let Some(m) = closer {
                tests.push(format!("any_in(&{m}, c, last)"));
            }
            let _ = write!(out, "// {why}\nif {} {{\n    refused = true;\n    break;\n}}\n", tests.join(" || "));
        }
        if !walk.is_empty() {
            let whys = walk.iter().map(|(w, _)| format!("// {w}\n")).collect::<String>();
            let tests = walk.iter().map(|(_, m)| m.clone()).collect::<Vec<_>>().join(" || ");
            let _ = write!(out, "{whys}if sany(n, src, s + 1, c, |q: usize| {tests}) {{\n    refused = true;\n    break;\n}}\n");
        }
        out
    }

    /// Tier 2's reads of the region tokens it reads in parts (decision 0703 step 16), as JSON's tier 2 reads a string's
    /// pieces: of the bytes at the token, tier 1 keeping no mask of the file for them. A token's span (`span`: its region,
    /// opener, closer and last byte, as the walk reads it); whether a region opens at a byte (`opens`); and each field's
    /// word of 64 bytes (`field`), written as tier 1 wrote it over the token. Between `T2_BEGIN` and `T2_END`, where
    /// `bit_reads` reads their masks of the bytes.
    fn span_reads(&self, x: &Input, field_plan: &[(String, String)]) -> String {
        let opens: Vec<String> = self.opens.as_ref().map(|o| o.iter().map(|q| q.0.clone()).collect()).unwrap_or_default();
        let mut out = String::from(T2_BEGIN);
        out.push_str("/// The regions, by their order in `regions` (the walk's), and each reader's, in that order.\n#[allow(non_upper_case_globals, dead_code)]\npub mod regions {\n");
        for (k, name) in opens.iter().enumerate() {
            let _ = writeln!(out, "    pub const k_{name}: u8 = {k};");
        }
        for (r, rd) in readers(x.stmts).iter().enumerate() {
            let mut ks: Vec<usize> = rd.regions.iter().filter_map(|g| opens.iter().position(|o| *o == g.kind)).collect();
            ks.sort_unstable();
            let _ = writeln!(out, "    pub const READER_{r}: &[u8] = &[{}];", ks.iter().map(|k| format!("k_{}", opens[*k])).collect::<Vec<_>>().join(", "));
        }
        out.push_str("}\n\n/// The fields tier 2 reads a region token's parts by.\n#[allow(non_upper_case_globals, dead_code)]\npub mod fields {\n");
        for (i, (f, _)) in field_plan.iter().enumerate() {
            let _ = writeln!(out, "    pub const {f}: u8 = {i};");
        }
        out.push_str("}\n\n/// A region token tier 2 reads in parts: its region `k`, its opener's first byte `s`, its closer's first `c`, its last\n/// byte `last`.\n#[derive(Clone, Copy)]\npub struct Span {\n    pub k: u8,\n    pub s: usize,\n    pub c: usize,\n    pub last: usize,\n}\n\n");
        let mut seen = Vec::new();
        let mut span = String::new();
        let mut open = String::new();
        for (k, kind, o, search, last) in &self.t2_spans {
            if seen.contains(k) {
                continue;
            }
            seen.push(*k);
            let _ = write!(span, "        {k} => {{\n            // `{kind}`\n            if !bit(&{o}, s) {{\n                return None;\n            }}\n            let c = {search}?;\n            Some(Span {{ k, s, c, last: {last} }})\n        }}\n");
            let _ = writeln!(open, "        // `{kind}`\n        {k} => bit(&{o}, s),");
        }
        let _ = write!(out, "/// Region `k`'s token from its opener `s`, as the walk reads it: none where its opener does not hold there, or no\n/// closer follows.\n#[allow(unused_variables)]\nunsafe fn span_on(src: &[u8], k: u8, s: usize) -> Option<Span> {{\n    let n = src.len();\n    match k {{\n{span}        _ => None,\n    }}\n}}\n\nrerail_simd8::kernel! {{\n    /// Region `k`'s token from its opener `s` (`span_on`).\n    pub fn span(src: &[u8], k: u8, s: usize) -> Option<Span> = span_on, on span_on_best;\n}}\n\n");
        let _ = write!(out, "/// Whether region `k`'s opener holds at byte `s`.\n#[allow(unused_variables)]\nunsafe fn opens_on(src: &[u8], k: u8, s: usize) -> bool {{\n    let n = src.len();\n    match k {{\n{open}        _ => false,\n    }}\n}}\n\nrerail_simd8::kernel! {{\n    /// Whether region `k`'s opener holds at byte `s` (`opens_on`).\n    pub fn opens(src: &[u8], k: u8, s: usize) -> bool = opens_on, on opens_on_best;\n}}\n\n/// The token of the first region of `ks` (in the walk's order) whose opener holds at `s`.\npub fn open_at(src: &[u8], ks: &[u8], s: usize) -> Option<Span> {{\n    ks.iter().find(|&&k| opens(src, k, s)).and_then(|&k| span(src, k, s))\n}}\n\n");
        let per: Vec<Vec<(usize, String)>> = (0..opens.len()).map(|k| self.field_lines(k)).collect();
        // Who asks each field: tier 2's split, of its 64 bytes (`ffirst`, `fbit`).
        let mut by_window: HashSet<String> = HashSet::new();
        // A sigil's reader's strings tier 2 reads from the bytes (`stops`, the lean parser's `string_literal`): no field.
        for rd in readers(x.stmts).into_iter().filter(|rd| !rd.stops) {
            by_window.insert(rd.close.clone());
            by_window.extend(rd.parts.iter().filter_map(|p| p.3.clone()));
            by_window.extend(rd.open_last.iter().cloned());
            let tests = rd.parts.iter().map(|p| p.1.clone()).chain(rd.closes.iter().map(|c| c.1.clone())).chain(rd.region_or.iter().flatten().cloned());
            by_window.extend(tests);
        }
        let mut outer_arms = String::new();
        for (i, (f, v)) in field_plan.iter().enumerate() {
            if !by_window.contains(f) {
                continue;
            }
            let mut arms_f = String::new();
            let arms = &mut arms_f;
            let _ = write!(arms, "        {i} => {{\n            // `{f}`\n");
            match self.field_writes.iter().position(|fw| fw.var == *v) {
                Some(w) => {
                    if let Some(o) = &self.field_writes[w].outside {
                        let _ = writeln!(arms, "            put(&mut fwin, &{o}, p, p + 63);");
                    }
                    // The regions whose writes are the same: one arm.
                    let mut same: Vec<(Vec<usize>, String)> = Vec::new();
                    for (k, lines) in per.iter().enumerate() {
                        if let Some((_, l)) = lines.iter().find(|l| l.0 == w) {
                            match same.iter_mut().find(|(_, b)| b == l) {
                                Some((ks, _)) => ks.push(k),
                                None => same.push((vec![k], l.clone())),
                            }
                        }
                    }
                    let mut ks = String::new();
                    for (k, l) in &same {
                        let _ = write!(ks, "                {} => {{\n{}\n                }}\n", k.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(" | "), l.lines().map(|l| format!("                    {l}")).collect::<Vec<_>>().join("\n"));
                    }
                    if !ks.is_empty() {
                        let _ = write!(arms, "            match k {{\n{ks}                _ => {{}}\n            }}\n");
                    }
                }
                None => {
                    let _ = writeln!(arms, "            put(&mut fwin, &{v}, p, p + 63);");
                }
            }
            arms.push_str("        }\n");
            outer_arms.push_str(&arms_f);
        }
        let arms = outer_arms;
        let _ = write!(out, "/// Field `f`'s bits at the 64 bytes from `p` (a multiple of 64) in region token `sp`, as tier 1 wrote them over the token.\n#[allow(unused_variables, unused_mut)]\nunsafe fn field_on(f: u8, src: &[u8], sp: Span, p: usize) -> u64 {{\n    let n = src.len();\n    let Span {{ k, s, c, last }} = sp;\n    let mut fwin = 0u64;\n    match f {{\n{arms}        _ => {{}}\n    }}\n    fwin\n}}\n\nrerail_simd8::kernel! {{\n    /// Field `f`'s bits at the 64 bytes from `p` in region token `sp` (`field_on`).\n    pub fn field(f: u8, src: &[u8], sp: Span, p: usize) -> u64 = field_on, on field_on_best;\n}}\n\n");
        out.push_str(WIN_HELPERS);
        out.push_str(T2_END);
        out
    }

    /// Tier 2's fields over region `k`'s token (`field_writes`): each field's writes of its word `fwin`, from the token's
    /// opener `s`, its closer `c` and its last byte `last` (decision 0703 step 16: tier 2 asks them of the bytes).
    fn field_lines(&self, k: usize) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (i, fw) in self.field_writes.iter().enumerate() {
            let FieldPart { why, at, body, closer, grid } = &fw.parts[k];
            let f = "fwin";
            let _ = why;
            // A part none: nothing where the field starts as none, else its bits cleared.
            let w = |m: &Option<String>, a: String, b: String| match m.as_deref() {
                None => None,
                Some("0") => Some(format!("clear(&mut {f}, {a}, {b});")),
                Some("!") => Some(format!("set(&mut {f}, {a}, {b} + 1);")),
                Some(m) => Some(format!("put(&mut {f}, &{m}, {a}, {b});")),
            };
            let mut lines = Vec::new();
            lines.extend(w(at, "s".into(), "s".into()));
            for (lo, hi, m) in body {
                let b = match hi {
                    None => "c - 1".to_owned(),
                    Some(h) => format!("(s + {h}).min(c - 1)"),
                };
                lines.extend(w(m, format!("s + {lo}"), b));
            }
            // A body by both ends: its value from 5 on at both, then the bytes near each end.
            if let Some(g) = grid {
                let far = &g[4][4];
                let as_out = |m: &str| fw.outside.as_deref().unwrap_or("0") == m;
                let put = |m: &str, a: String, b: String| match m {
                    "0" => format!("clear(&mut {f}, {a}, {b});"),
                    "!" => format!("set(&mut {f}, {a}, {b} + 1);"),
                    m => format!("put(&mut {f}, &{m}, {a}, {b});"),
                };
                if !as_out(far) {
                    lines.push(put(far, "s + 1".into(), "c - 1".into()));
                }
                // Known by the closer alone: each byte near it.
                let by_end = g[..4].iter().all(|row| *row == g[4]);
                for q in (1..=4usize).filter(|_| !by_end) {
                    let row = &g[q - 1];
                    if row.iter().all(|m| m == far) {
                        continue;
                    }
                    let b = format!("s + {q}");
                    // The same wherever the closer is.
                    if row.iter().all(|m| *m == row[0]) {
                        lines.push(format!("if {b} < c {{\n    {}\n}}", put(&row[0], b.clone(), b.clone())));
                        continue;
                    }
                    let b = format!("s + {q}");
                    let mut m = format!("if {b} < c {{\n    match c - s - {q} {{\n");
                    for (t, v) in row.iter().enumerate() {
                        if v != far {
                            let arm = if t == 4 { "_".to_owned() } else { (t + 1).to_string() };
                            let _ = writeln!(m, "        {arm} => {{ {} }}", put(v, b.clone(), b.clone()));
                        }
                    }
                    if row[4] == *far {
                        m.push_str("        _ => {}\n");
                    }
                    m.push_str("    }\n}");
                    lines.push(m);
                }
                for t in 1..=4usize {
                    let v = &g[4][t - 1];
                    if v != far {
                        lines.push(format!("if c > s + {} {{\n    {}\n}}", if by_end { t } else { 4 + t }, put(v, format!("c - {t}"), format!("c - {t}"))));
                    }
                }
            }
            // The closer: its bytes' values, by where it is after the token's first.
            let close = |v: &[Option<String>]| -> Vec<String> {
                if v.iter().all(|m| *m == v[0]) {
                    return w(&v[0], "c".into(), "last".into()).into_iter().collect();
                }
                let at = |r: usize| if r == 0 { "c".to_owned() } else { format!("c + {r}") };
                v.iter().enumerate().filter_map(|(r, m)| w(m, at(r), if r == 0 { "c".to_owned() } else { format!("(c + {r}).min(last)") })).collect()
            };
            let arms: Vec<(Option<i64>, Vec<String>)> = closer.iter().map(|(d, v)| (*d, close(v))).filter(|(d, b)| d.is_some() || !b.is_empty()).collect();
            match arms.as_slice() {
                [] => {}
                [(None, b)] => lines.extend(b.iter().cloned()),
                [(Some(d), b)] => lines.push(format!("if c - s == {d} {{\n    {}\n}}", b.join("\n    "))),
                _ => {
                    let mut m = String::from("match c - s {\n");
                    for (d, b) in &arms {
                        let _ = writeln!(m, "    {} => {{\n        {}\n    }}", d.map_or("_".to_owned(), |d| d.to_string()), b.join("\n        "));
                    }
                    if arms.iter().all(|(d, _)| d.is_some()) {
                        m.push_str("    _ => {}\n");
                    }
                    m.push('}');
                    lines.push(m);
                }
            }
            if !lines.is_empty() {
                out.push((i, lines.join("\n")));
            }
        }
        out
    }

    /// Tier 2's fields (`readers`), each one mask of stage 1 where it is the same in every
    /// region's every part and outside them; else, where it is none outside them and known in
    /// each part, written by the token loop over each region token (`FieldWrite`). Each its
    /// code: the mask's or the loop's variable.
    fn plan_fields(&mut self, x: &Input) -> Result<Vec<(String, String)>, String> {
        let n = self.opens.as_ref().map_or(0, Vec::len);
        let mut out = Vec::new();
        for rd in readers(x.stmts) {
            for (f, e) in &rd.masks {
                if !self.regional(e) || n == 0 {
                    out.push((f.clone(), self.val(e)?));
                    continue;
                }
                let key = |v: &Expr| format!("{v:?}");
                let outside = self.in_region(e, None, 0).filter(|v| !self.regional(v));
                type Per = (Expr, Vec<(i64, Option<i64>, Expr)>, Vec<(Option<i64>, Vec<Expr>)>, Option<Vec<Vec<Expr>>>);
                let mut per: Vec<Per> = Vec::new();
                for k in 0..n {
                    let (Some(p0), Some(p2)) = (self.in_region(e, Some(k), 0), self.closer_parts(e, k)) else { break };
                    let (body, grid) = match self.in_region(e, Some(k), 1) {
                        Some(b) => (vec![(1, None, b)], None),
                        None => match self.body_parts(e, k) {
                            Some(v) => (v.into_iter().enumerate().map(|(i, b)| (i as i64 + 1, if i == 4 { None } else { Some(i as i64 + 1) }, b)).collect(), None),
                            // By both ends.
                            None => match (1..=5).map(|q| (1..=5).map(|t| self.in_region_of(e, Some(k), body2(q, t), &Ctx::all(), &mut HashMap::new())).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>() {
                                Some(g) => (Vec::new(), Some(g)),
                                None => break,
                            },
                        },
                    };
                    if self.regional(&p0) || p2.iter().any(|(_, v)| v.iter().any(|v| self.regional(v))) || body.iter().any(|b| self.regional(&b.2)) || grid.iter().flatten().flatten().any(|v| self.regional(v)) {
                        break;
                    }
                    per.push((p0, body, p2, grid));
                }
                // A regional mask the walk can not write in every region: its value is the masks'
                // fixed point's, which only a test build makes. Refused, not written so: a product
                // build of that Rust would not compile (decision 0699).
                let (Some(outside), true) = (outside, per.len() == n) else {
                    return Err(format!("the part mask `{f}` reads the regions, and the walk writes it in {} of their {n} kinds", per.len()));
                };
                let ko = key(&outside);
                if per.iter().all(|(p0, body, p2, grid)| key(p0) == ko && p2.iter().all(|(_, v)| v.iter().all(|v| key(v) == ko)) && body.iter().all(|b| key(&b.2) == ko) && grid.iter().flatten().flatten().all(|v| key(v) == ko)) {
                    out.push((f.clone(), self.val(&outside)?));
                    continue;
                }
                let all = |v: &Expr| matches!(v, Expr::Not(x) if matches!(**x, Expr::Empty));
                let var = format!("fw_{}", ident(f));
                let outside = if matches!(outside, Expr::Empty) {
                    None
                } else {
                    let id = self.node(&outside)?;
                    Some(self.nodes[id].name.clone())
                };
                let mut parts = Vec::new();
                for (k, (p0, body, p2, grid)) in per.into_iter().enumerate() {
                    // A region that does not nest: its closer `c` the first of its closers from `s + opens`, which so
                    // hold at none of the bytes from there to `c - 1`.
                    let r = self.kinds[k].clone();
                    let own = if r.nests.is_none() { Some(self.val(&r.closers())?) } else { None };
                    // `None`: as outside, nothing to write; `0`: none; `!`: all; else a mask.
                    let mut code = |v: &Expr| -> Result<Option<String>, String> {
                        Ok(match v {
                            v if key(v) == ko => None,
                            Expr::Empty => Some("0".to_owned()),
                            v if all(v) => Some("!".to_owned()),
                            v => Some(self.val(v)?),
                        })
                    };
                    let at = code(&p0)?;
                    let mut closer = Vec::new();
                    for (d, v) in p2 {
                        closer.push((d, v.iter().map(&mut code).collect::<Result<Vec<_>, _>>()?));
                    }
                    let mut b: Vec<(i64, Option<i64>, Option<String>)> = Vec::new();
                    for (lo, hi, v) in body {
                        let m = code(&v)?;
                        let m = if lo >= i64::from(r.opens) && m.is_some() && m == own { Some("0".to_owned()) } else { m };
                        match b.last_mut() {
                            Some((_, h, y)) if *y == m && h.is_some_and(|h| h == lo - 1) => *h = hi,
                            _ => b.push((lo, hi, m)),
                        }
                    }
                    // The grid's each value as written: as outside is the outside mask's.
                    let mut g = None;
                    if let Some(grid) = grid {
                        let mut rows = Vec::new();
                        for row in &grid {
                            let mut r = Vec::new();
                            for v in row {
                                r.push(code(v)?.unwrap_or_else(|| outside.clone().unwrap_or_else(|| "0".to_owned())));
                            }
                            rows.push(r);
                        }
                        g = Some(rows);
                    }
                    parts.push(FieldPart { why: format!("`{f}`, for tier 2"), at, body: b, closer, grid: g });
                }
                self.field_writes.push(FieldWrite { var: var.clone(), parts, outside });
                out.push((f.clone(), var));
            }
        }
        Ok(out)
    }

    /// The walk of `regions H { … }`, as the lean lexer reads strings and comments: from the
    /// start, the first opener not hidden (the first kind declared, at one byte) opens its region,
    /// which fills to its closer and hides the bytes after its opener through its closer's last.
    fn regions(&mut self, rg: &::bitlex::syntax::Regions) -> Result<(), String> {
        let ks = &rg.kinds;
        self.kinds = ks.clone();
        self.forget_cubes();
        // A sigil's reader (Kotlin's) declares regions read as any other: no reader's arms (`reader.rs`).
        self.readers = rg.readers.iter().filter(|rd| rd.sigil.is_none()).cloned().collect();
        self.reader_level = if self.readers.is_empty() { None } else { rg.level.clone() };
        self.reader_kinds = self.readers.iter().flat_map(|rd| rd.kinds.iter().cloned()).collect();
        // A sigil's reader's closers, from stop to stop, where its quote, escape, sigil and opener are a byte each.
        for rd in rg.readers.iter().filter(|rd| rd.sigil.is_some()) {
            let one = |m: &str| self.exact_bytes(&Expr::Name(m.to_owned())).and_then(|b| {
                let v: Vec<usize> = (0..256).filter(|&i| b[i]).collect();
                (v.len() == 1).then(|| v[0] as u8)
            });
            let (Some((d, _)), Some(i)) = (&rd.sigil, &rd.interpolation) else { continue };
            let (Some(q), Some(e), Some(d), Some(o)) = (rd.quotes.first().and_then(|q| one(q)), one(&rd.escape), one(d), one(&i.open)) else { continue };
            self.sigil_bytes = Some([q, e, d, o]);
            for k in &rd.kinds {
                let base = k.strip_suffix("_2").unwrap_or(k);
                self.sigil_ends.insert(k.clone(), (base.ends_with('3'), base.len() != k.len()));
            }
        }
        self.hidden = rg.hidden.clone();
        let mut opens = Vec::new();
        let mut closers = Vec::new();
        let mut ors = Vec::new();
        for r in ks {
            opens.push(self.val(&r.opener)?);
            closers.push(self.val(&r.closers())?);
            ors.push(match &r.or {
                Some((c2, m)) => Some((self.val(c2)?, *m)),
                None => None,
            });
        }
        // A level: its brackets, counted in a template's code (`block::Walk`'s level).
        let level = match &rg.level {
            Some(l) => {
                let (o, c) = (self.val(&l.opens)?, self.val(&l.closes)?);
                let nest = l.nest.as_ref().map_or(1, |x| x.0);
                self.level = Some((o.clone(), c.clone(), nest));
                Some((o, c, nest, l.max, format!("m_{}", ident(&l.deep)), l.deep.clone()))
            }
            None => None,
        };
        if ks.iter().all(|r| r.empty.is_none()) {
            let mut v = Vec::new();
            for (k, r) in ks.iter().enumerate() {
                let after = r.after.iter().map(|a| ks.iter().position(|q| q.kind == *a).ok_or_else(|| format!("tier 1 as Rust: region `{}` after no region `{a}`", r.kind))).collect::<Result<_, _>>()?;
                v.push((r.kind.clone(), opens[k].clone(), after));
            }
            self.opens = Some(v);
            // What `in_region_of` read has changed.
            self.region_values.get_mut().clear();
        }
        // One region whose closer is its opener, one byte, nothing else (a JSON string): its bytes are the parity of
        // the openers up to each (simdjson's `prefix_xor`), in stage 1, and so is every mask made of it.
        if let [r] = ks.as_slice()
            && format!("{:?}", r.opener) == format!("{:?}", r.closers())
            && r.bytes == 1
            && !r.outside
            && r.empty.is_none()
            && r.or.is_none()
            && r.after.is_empty()
        {
            let (f, o) = (format!("f_{}", r.kind), format!("o_{}", r.kind));
            let inside = Expr::Call("toggle".into(), vec![Arg::E(r.opener.clone())]);
            // Its word named as the grammar names it, where a mask is it alone (`in_string = f_str`, as simdjson's).
            let alias = self.x.stmts.iter().find_map(|s| match s {
                Stmt::Mask(m, Expr::Name(n)) if *n == f && !self.x.stmts.iter().any(|t| matches!(t, Stmt::Mask(m2, _) | Stmt::Class(m2, _) if m2 == m && !matches!(t, Stmt::Mask(_, Expr::Name(n2)) if *n2 == f))) => Some(m.clone()),
                _ => None,
            });
            let (local, what) = match &alias {
                Some(m) => (format!("m_{}", ident(m)), format!("{m}: the region `{}`'s opener to its closer, `toggle({})`", r.kind, show(&r.opener))),
                None => (format!("m_{}", ident(&f)), format!("{f}: a region's opener to its closer, `toggle({})`", show(&r.opener))),
            };
            self.make_node(format!("={f}"), local, what, &inside)?;
            let opener = Expr::And(Box::new(r.opener.clone()), Box::new(Expr::Name(f.clone())));
            self.make_node(format!("={o}"), format!("m_{}", ident(&o)), format!("{o}: its openers"), &opener)?;
            let hidden = Expr::Xor(Box::new(Expr::Name(f.clone())), Box::new(r.opener.clone()));
            self.make_node(format!("={}", rg.hidden), format!("m_{}", ident(&rg.hidden)), format!("{}: after its opener to its closer", rg.hidden), &hidden)?;
            return Ok(());
        }
        let hidden = format!("m_{}", ident(&rg.hidden));
        let _ = writeln!(self.body, "    // regions {} {{ … }}: the first opener not hidden opens its region, to its closer.", rg.hidden);
        let _ = writeln!(self.body, "    let mut {hidden} = vec![0u64; nw];");
        if let Some((_, _, _, _, deep, name)) = &level {
            let _ = writeln!(self.body, "    // `{name}`: a frame past the level's bound, a template past its nest, or a close with a template's frame on top.\n    let mut {deep} = vec![0u64; nw];");
        }
        for r in ks {
            let _ = writeln!(self.body, "    let mut m_o_{0} = vec![0u64; nw];\n    let mut m_f_{0} = vec![0u64; nw];", ident(&r.kind));
            if let Some((e, _)) = &r.empty {
                let _ = writeln!(self.body, "    let mut m_{} = vec![0u64; nw];", ident(e));
            }
            if let Some((_, e)) = &r.nests {
                let _ = writeln!(self.body, "    let mut m_{} = vec![0u64; nw];", ident(e));
            }
        }
        // The kind of string a template is in: kept only where a region can set it or read it (a second closer, an
        // `after`, a string resumed, the nest).
        let reads_template = rg.nest.is_some() || ks.iter().any(|r| r.or.is_some() || !r.after.is_empty() || r.resumes);
        let template = if reads_template { "\n        // The kind of string the template is in: the region closed last at its second closer (a template's `$`), of the kinds with no `after`.\n        let mut template = usize::MAX;" } else { "" };
        let frames = match &level {
            Some((_, _, nest, _, _, _)) => format!("\n        // The brackets open in the template's code, and every template's frames (its own and its brackets'), which `max` bounds.\n        let (mut level, mut total) = (0u8, 0u8);\n        // The templates around the one open: each its kind and level.\n        let mut around = [(usize::MAX, 0u8); {nest}];\n        let mut depth = 0usize;"),
            None => String::new(),
        };
        let _ = writeln!(self.body, "    {{\n        let mut at = 0usize;{template}{frames}\n        // Each kind's next opener, at or after where it was looked for (`n`: none).");
        if let Some(n) = &rg.nest {
            let (o, c) = (self.val(&n.opener)?, self.val(&n.closer)?);
            let deep = format!("m_{}", ident(&n.deep));
            let _ = writeln!(self.body, "        // The nest (decision 0621): its levels, each a template's kind or a bracket's `usize::MAX`, innermost last; the place of the last template's `{{`.\n        let mut nest = [usize::MAX; {}];\n        let mut depth = 0usize;\n        let mut tb = usize::MAX;", n.depth);
            self.body = self.body.replacen("    {\n        let mut at = 0usize;", &format!("    let mut {deep} = vec![0u64; nw];\n    {{\n        let mut at = 0usize;"), 1);
            self.nest = Some((o, c, n.depth, n.deep.clone()));
        }
        let firsts: Vec<String> = opens.iter().map(|o| format!("first_bit(&{o}, 0).unwrap_or(n)")).collect();
        let _ = writeln!(self.body, "        let mut nx = [{}];", firsts.join(", "));
        let _ = writeln!(self.body, "        loop {{\n            let (mut p, mut k) = (n, usize::MAX);");
        for (k, r) in ks.iter().enumerate() {
            let look = format!("            if nx[{k}] < at {{\n                nx[{k}] = first_bit(&{}, at).unwrap_or(n);\n            }}\n            if nx[{k}] < p {{\n                p = nx[{k}];\n                k = {k};\n            }}\n", opens[k]);
            if r.after.is_empty() {
                let _ = write!(self.body, "            // `{}`\n{look}", r.kind);
            } else {
                let after: Vec<String> = r.after.iter().map(|a| ks.iter().position(|q| q.kind == *a).map(|q| format!("template == {q}")).ok_or_else(|| format!("tier 1 as Rust: region `{}` after no region `{a}`", r.kind))).collect::<Result<_, _>>()?;
                let when = if level.is_some() { format!("({}) && level == 0", after.join(" || ")) } else { after.join(" || ") };
                let _ = write!(self.body, "            // `{}`, after {}\n            if {when} {{\n{}            }}\n", r.kind, r.after.join(" "), indent(&look, "    "));
            }
        }
        if let Some((o, c, d, deep)) = &self.nest {
            let deep = format!("m_{}", ident(deep));
            let _ = writeln!(self.body, "            // The nest: a bracket's `{{` (not a template's) or a level's closer before the next opener, where a level is open.\n            if depth > 0 {{\n                let b = match first_bit(&{o}, at) {{\n                    Some(x) if x == tb => first_bit(&{o}, x + 1).unwrap_or(n),\n                    x => x.unwrap_or(n),\n                }};\n                let c = first_bit(&{c}, at).unwrap_or(n);\n                if b < p && b < c {{\n                    if depth == {d} {{\n                        set(&mut {deep}, b, b + 1);\n                    }} else {{\n                        nest[depth] = usize::MAX;\n                        depth += 1;\n                    }}\n                    template = usize::MAX;\n                    at = b + 1;\n                    continue;\n                }}\n                if c < p {{\n                    depth -= 1;\n                    template = if depth > 0 {{ nest[depth - 1] }} else {{ usize::MAX }};\n                    at = c + 1;\n                    continue;\n                }}\n            }}");
        }
        if let Some((o, c, _, max, deep, _)) = &level {
            let _ = write!(self.body, "            // A bracket in a template's code before the opener: the level, then on past it.\n            if template != usize::MAX {{\n                let x = first_bit(&{o}, at).unwrap_or(n).min(first_bit(&{c}, at).unwrap_or(n));\n                if x < p {{\n                    if bit(&{o}, x) {{\n                        if total == {max} {{\n                            set(&mut {deep}, x, x + 1);\n                        }} else {{\n                            level += 1;\n                            total += 1;\n                        }}\n                    }} else if level == 0 {{\n                        set(&mut {deep}, x, x + 1);\n                    }} else {{\n                        level -= 1;\n                        total -= 1;\n                    }}\n                    at = x + 1;\n                    continue;\n                }}\n            }}\n");
        }
        let _ = writeln!(self.body, "            match k {{");
        for (k, r) in ks.iter().enumerate() {
            let (o, f) = (format!("m_o_{}", ident(&r.kind)), format!("m_f_{}", ident(&r.kind)));
            let c = &closers[k];
            // Its closer past the opener's bytes (`Region::opens`).
            let past = r.opens;
            let mut arm = String::new();
            let close = if r.outside {
                format!("                    let c = first_bit(&{c}, p + 1).unwrap_or(n);\n                    set(&mut {f}, p, c);\n                    set(&mut {hidden}, p + 1, c);\n                    at = c.max(p + 1);\n")
            } else {
                let last = match &ors[k] {
                    Some((c2, m)) if *m != r.bytes => format!("if bit(&{c2}, c) {{ c + {} }} else {{ c + {} }}", m - 1, r.bytes - 1),
                    Some(_) | None => format!("c + {}", r.bytes - 1),
                };
                // With a nest, a template's level: pushed, its `{` the byte after its second
                // closer's last (`tb`: `or C2 bytes M`, `M` bytes on).
                let tm = ors[k].as_ref().map_or(1, |(_, m)| *m);
                let push = |q: usize| match &self.nest {
                    Some((_, _, d, deep)) => format!("if depth == {d} {{\n                                        set(&mut m_{}, c + {tm}, c + {});\n                                    }} else {{\n                                        nest[depth] = {q};\n                                        depth += 1;\n                                    }}\n                                    tb = c + {tm};\n                                    template = {q};", ident(deep), tm + 1),
                    None => format!("template = {q};"),
                };
                let resumed = r.after.first().and_then(|a| ks.iter().position(|q| q.kind == *a)).unwrap_or(usize::MAX);
                // A plain kind's close at its second closer: a template opens in it.
                let last = match &ors[k] {
                    Some((c2, _)) if r.after.is_empty() => match &level {
                        // A template in a template's code: the outer one waits, to `nest` deep.
                        Some((_, _, nest, max, deep, _)) => format!("{{\n                                if bit(&{c2}, c) {{\n                                    if template != usize::MAX {{\n                                        if depth + 1 < {nest} {{\n                                            around[depth] = (template, level);\n                                            depth += 1;\n                                        }} else {{\n                                            set(&mut {deep}, c, c + 1);\n                                        }}\n                                    }}\n                                    if total == {max} {{\n                                        set(&mut {deep}, c, c + 1);\n                                    }} else {{\n                                        total += 1;\n                                    }}\n                                    (template, level) = ({k}, 0);\n                                }}\n                                {last}\n                            }}"),
                        None => format!("{{\n                                if bit(&{c2}, c) {{\n                                    {}\n                                }}\n                                {last}\n                            }}", push(k)),
                    },
                    // With a nest, a resuming kind's close at its second closer: its string's template.
                    Some((c2, _)) if r.resumes && self.nest.is_some() => format!("{{\n                                if bit(&{c2}, c) {{\n                                    {}\n                                }}\n                                {last}\n                            }}", push(resumed)),
                    // A resuming kind's close at its own closer: the string ended, and the template around it goes on (none: none open).
                    Some((c2, _)) if r.resumes && level.is_some() => format!("{{\n                                if !bit(&{c2}, c) {{\n                                    (template, level) = if depth > 0 {{\n                                        depth -= 1;\n                                        around[depth]\n                                    }} else {{\n                                        (usize::MAX, 0)\n                                    }};\n                                    total = total.saturating_sub(1);\n                                }}\n                                {last}\n                            }}"),
                    // A resuming kind's close at its own closer: the string ended, no template open.
                    Some((c2, _)) if r.resumes => format!("{{\n                                if !bit(&{c2}, c) {{\n                                    template = usize::MAX;\n                                }}\n                                {last}\n                            }}"),
                    _ => last,
                };
                let search = self.closer_from(r, &format!("p + {past}"), true)?.replace('\n', "\n        ");
                format!("                    match {search} {{\n                        Some(c) => {{\n                            let last = {last};\n                            set(&mut {f}, p, c);\n                            set(&mut {hidden}, p + 1, last + 1);\n                            at = last + 1;\n                        }}\n                        None => {{\n                            set(&mut {f}, p, n);\n                            set(&mut {hidden}, p + 1, n);\n                            at = n;\n                        }}\n                    }}\n")
            };
            // With a nest, a kind with `after` opens at the closer of its template's level.
            let pop = if self.nest.is_some() && !r.after.is_empty() { "                    depth -= 1;\n                    template = if depth > 0 { nest[depth - 1] } else { usize::MAX };\n" } else { "" };
            let _ = write!(arm, "                    set(&mut {o}, p, p + 1);\n{pop}{close}");
            let body = match &r.empty {
                // `else E bytes M`: with no closer after it in the file, no region: `E`, its first `M` bytes.
                Some((e, m)) => format!("                    if first_bit(&{c}, p + 1).is_none() {{\n                        set(&mut m_{e}, p, p + 1);\n                        set(&mut {hidden}, p + 1, p + {m});\n                        at = (p + {m}).max(p + 1);\n                    }} else {{\n{}                    }}\n", indent(&arm, "    "), e = ident(e)),
                None => arm,
            };
            let _ = write!(self.body, "                {k} => {{\n                    // `{} = {} .. {}`\n{body}                }}\n", r.kind, show(&r.opener), match &r.or { Some((c2, _)) => format!("{} or {}", show(&r.closer), show(c2)), None => show(&r.closer) });
        }
        let _ = writeln!(self.body, "                _ => break,\n            }}\n        }}\n    }}");
        self.names.insert(rg.hidden.clone(), hidden);
        self.regional.insert(rg.hidden.clone());
        self.forget_name(&rg.hidden);
        // The nest's `else`: no mask of the loop's (it refuses where it would push past its levels).
        if let Some(n) = &rg.nest {
            self.names.insert(n.deep.clone(), format!("m_{}", ident(&n.deep)));
        }
        if let Some((_, _, _, _, deep, name)) = &level {
            self.names.insert(name.clone(), deep.clone());
            self.forget_name(name);
            self.regional.insert(name.clone());
            // What `in_region_of` read has changed.
            self.region_values.get_mut().clear();
            self.deep = Some(name.clone());
        }
        for r in ks {
            self.names.insert(format!("o_{}", r.kind), format!("m_o_{}", ident(&r.kind)));
            self.names.insert(format!("f_{}", r.kind), format!("m_f_{}", ident(&r.kind)));
            self.regional.insert(format!("o_{}", r.kind));
            self.forget_name(&format!("o_{}", r.kind));
            self.regional.insert(format!("f_{}", r.kind));
            self.forget_name(&format!("f_{}", r.kind));
            if let Some((e, _)) = &r.empty {
                self.names.insert(e.clone(), format!("m_{}", ident(e)));
                self.regional.insert(e.clone());
                self.forget_name(e);
            }
            // A kind that nests: its `else`, no mask of the loop's (it refuses past its levels).
            if let Some((_, e)) = &r.nests {
                self.names.insert(e.clone(), format!("m_{}", ident(e)));
            }
        }
        // What `in_region_of` read has changed.
        self.region_values.get_mut().clear();
        Ok(())
    }

    /// The record kind of row `row`: its own, or its first byte's.
    fn kind_of(&self, row: usize) -> String {
        match self.x.row_kinds.get(row).copied().flatten() {
            Some(k) => format!("{k}"),
            None => "u32::from(KINDS[usize::from(src[s])])".to_owned(),
        }
    }

    /// A region's last byte from its closer's first, `c`, of a token read by its reader: a closer
    /// of a kind of its own (`closes`) its bytes, else the region's.
    /// Whether a row's read of region `k` is never one byte: it looks for the closer from the
    /// byte after the first, and its last byte is the closer's or after it, or, where it ends
    /// before its closer, the opener's second byte is no closer's.
    fn read_never_one_byte(&mut self, rule: &Option<TokenRule>, k: usize) -> bool {
        let kind = self.kinds[k].kind.clone();
        let r = match rule {
            Some(TokenRule::Read(rs) | TokenRule::ReadParts(rs, _)) => rs.iter().find(|r| r.kind == kind).cloned(),
            _ => None,
        };
        let Some(r) = r else { return false };
        if !r.outside {
            return true;
        }
        let opener = self.kinds[k].opener.clone();
        let o = self.bytes_at(&opener, 1, &mut HashMap::new());
        let c = self.bytes_at(&r.closers(), 0, &mut HashMap::new());
        !(0..256).any(|i| o[i] && c[i])
    }

    /// A read of a region of kind `kind` to its closer `c` (`found`, its last byte): where a kind
    /// with `after` names it, a close at its second closer opens a template in it (`template`), as
    /// the lean lexer's string reader keeps the string's kind over the template's code.
    /// Region `r`'s closer from byte `from` on, an `Option<usize>`: the first of its closers, or,
    /// where it nests itself (`Region::nests`), the first with no level open, an opener in it (not
    /// at a closer) opening one, as the lean lexer's `block_comment_end` counts. Past its levels
    /// the token loop refuses (`None`); the walk (`deep`) marks its `else` and opens none, as the
    /// rounds do.
    fn closer_from(&mut self, r: &Region, from: &str, deep: bool) -> Result<String, String> {
        if let (false, Some(&(triple, two))) = (deep, self.sigil_ends.get(&r.kind)) {
            return Ok(format!("sclose(n, src, {from}, {triple}, {two})"));
        }
        let c = self.val(&r.closers())?;
        let Some((d, e)) = r.nests.clone() else { return Ok(format!("first_bit(&{c}, {from})")) };
        let io = self.val(&Expr::And(Box::new(r.opener.clone()), Box::new(Expr::Not(Box::new(r.closers())))))?;
        let past = if deep { format!("set(&mut m_{}, o + 1, o + 2);", ident(&e)) } else { "break None;".to_owned() };
        Ok(format!("{{
                // `{k}` nests: an opener in it opens a level, a closer closes the innermost.
                let mut q = {from};
                let mut lv = 0usize;
                loop {{
                    let Some(c) = first_bit(&{c}, q) else {{ break None }};
                    if let Some(o) = first_bit(&{io}, q).filter(|&o| o < c) {{
                        if lv == {d} {{
                            {past}
                        }} else {{
                            lv += 1;
                        }}
                        q = o + 1;
                        continue;
                    }}
                    if lv == 0 {{
                        break Some(c);
                    }}
                    lv -= 1;
                    q = c + 1;
                }}
            }}", k = r.kind))
    }

    /// `e`'s disjuncts, through the names of the regions' masks defined as disjunctions (`o_t = o_ts1 | …`).
    fn scan_disjuncts(&self, e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Or(a, b) => {
                self.scan_disjuncts(a, out);
                self.scan_disjuncts(b, out);
            }
            Expr::Name(n) if self.regional(e) && matches!(self.defs.get(n), Some(Expr::Or(..))) => {
                let d = self.defs[n].clone();
                self.scan_disjuncts(&d, out);
            }
            _ => out.push(e.clone()),
        }
    }

    /// The kinds a template's close term is of (`X & prev(f_K | …)`, `X` each `K`'s `or`: the byte a string closes at
    /// to open its template), by their indexes; `None` where `e` is not one.
    fn template_term(&self, e: &Expr) -> Option<Vec<usize>> {
        let e = match e {
            Expr::Name(n) if !self.kinds.iter().any(|r| *n == format!("o_{}", r.kind) || *n == format!("f_{}", r.kind)) => self.defs.get(n)?.clone(),
            e => e.clone(),
        };
        let (Expr::And(a, b)) = &e else { return None };
        let (x, f) = match (&**a, &**b) {
            (x, Expr::Call(p, args)) | (Expr::Call(p, args), x) if p == "prev" && args.len() == 1 => match &args[0] {
                Arg::E(f) => (x, f.clone()),
                _ => return None,
            },
            _ => return None,
        };
        let mut names = Vec::new();
        self.scan_disjuncts(&f, &mut names);
        let mut ks = Vec::new();
        for n in &names {
            let Expr::Name(n) = n else { return None };
            let k = self.kinds.iter().position(|r| *n == format!("f_{}", r.kind))?;
            let (c2, _) = self.kinds[k].or.as_ref()?;
            if format!("{c2:?}") != format!("{x:?}") {
                return None;
            }
            ks.push(k);
        }
        (!ks.is_empty()).then_some(ks)
    }

    /// A region opener's term (`o_K`, or a disjunction of them): its test at a token's start (the region the loop
    /// opens there); `None` where `e` is not one.
    fn opener_term(&mut self, e: &Expr) -> Option<String> {
        let mut ds = Vec::new();
        self.scan_disjuncts(e, &mut ds);
        if !ds.iter().all(|d| matches!(d, Expr::Name(n) if self.kinds.iter().any(|r| *n == format!("o_{}", r.kind)))) {
            return None;
        }
        self.at_start(e).ok().flatten().filter(|t| t != "false" && t.contains("open"))
    }

    fn template_close(&mut self, kind: &str, found: String) -> Result<String, String> {
        let Some(k) = self.kinds.iter().position(|q| q.kind == kind) else { return Ok(found) };
        let named = self.kinds.iter().any(|q| q.after.iter().any(|a| a == kind));
        let Some((c2, _)) = self.kinds[k].or.clone().filter(|_| named && self.kinds[k].after.is_empty()) else { return Ok(found) };
        let c2 = self.val(&c2)?;
        // A sigil's string's template: at its closer's stop (`template_at`).
        let at_template = match self.sigil_ends.get(kind) {
            Some(&(_, two)) => format!("template_at(src, n, c, {two})"),
            None => format!("bit(&{c2}, c)"),
        };
        // Resumed (decision 0600): this token's record, the next pushed, stays open, over any
        // open already (a template in a template's code, decision 0621) as deep as the nest.
        let resumed = self.kinds.iter().any(|q| q.resumes && q.after.iter().any(|a| a == kind));
        // The template's record, pushed on the open records (`held`, the first `opened`, innermost last). With a level
        // (Python's), the template around it waits first, to `nest` deep (one past it: the walk's `deep` refuses the
        // file); with a nest (Kotlin's), its level is pushed.
        let wait = match (resumed, &self.level) {
            (true, Some((_, _, nest))) => format!("\n                        if template != usize::MAX && depth < {nest} {{\n                            frames[depth] = (template, level);\n                            depth += 1;\n                        }}\n                        level = 0;"),
            _ => String::new(),
        };
        let open = if resumed { "\n                        if opened == held.len() {\n                            refused = true;\n                            break;\n                        }\n                        held[opened] = len;\n                        opened += 1;" } else { "" };
        let push = match &self.nest {
            Some((_, _, d, _)) => format!("\n                        if depth == {d} {{\n                            refused = true;\n                            break;\n                        }}\n                        nest[depth] = {k};\n                        depth += 1;"),
            None => String::new(),
        };
        // The counts the loop keeps that count a template's `{` (`scan_templates`).
        let mut counts = String::new();
        for (name, ks, up, max) in &self.scan_templates {
            if ks.contains(&k) {
                let name = ident(name);
                if *up {
                    let _ = write!(counts, "\n                        c_{name} += 1;\n                        if c_{name} > {max} {{\n                            refused = true;\n                            break;\n                        }}");
                } else {
                    let _ = write!(counts, "\n                        c_{name} = c_{name}.saturating_sub(1);");
                }
            }
        }
        Ok(format!("{{\n                    if {at_template} {{{wait}\n                        template = {k};{push}{open}{counts}\n                    }}\n                    {}\n                }}", found.trim_start_matches(' ')))
    }

    fn closer_last(&mut self, r: &Region, closes: &[(String, Expr, u8)]) -> Result<String, String> {
        // A sigil's string's closer (`sclose`) stops only at its quote (a triple's last three) or at a template's
        // sigil: its last byte the quote's, or the template's `{`.
        if let Some(&(triple, two)) = self.sigil_ends.get(&r.kind) {
            return Ok(format!("if template_at(src, n, c, {two}) {{ c + {} }} else {{ c + {} }}", 1 + usize::from(two), 2 * usize::from(triple)));
        }
        let mut out = String::new();
        let k = self.kinds.iter().position(|q| q.kind == r.kind);
        for (_, e, n) in closes {
            // At the closer's first byte, the mask as the region knows it there.
            let at = k.and_then(|k| self.closer_parts(e, k)).and_then(|p| {
                let first: Vec<String> = p.iter().map(|(_, v)| format!("{:?}", v[0])).collect();
                first.iter().all(|f| *f == first[0]).then(|| p[0].1[0].clone())
            });
            let at = at.filter(|v| !self.regional(v));
            if matches!(at, Some(Expr::Empty)) {
                continue;
            }
            let v = self.val(at.as_ref().unwrap_or(e))?;
            let _ = write!(out, "if bit(&{v}, c) {{ c + {} }} else ", n - 1);
        }
        let own = match &r.or {
            Some((c2, m)) if *m != r.bytes => format!("if bit(&{}, c) {{ c + {} }} else {{ c + {} }}", self.val(c2)?, m - 1, r.bytes - 1),
            Some(_) | None => format!("c + {}", r.bytes - 1),
        };
        Ok(if out.is_empty() { own } else { format!("{out}{{ {own} }}") })
    }

    /// The region a row reads, by its start (`start & o_K`), or of its rule's one.
    /// Count `name` at a token reading one of regions `rs` (its parts' closers `closes`): down one where `down` holds at
    /// its start, up one where `up` holds at its last byte, as each closer leaves it (`row_geos`, `at_end`); neither in
    /// its body nor at its closer's other bytes. `Err`: where they hold otherwise, or are not known there.
    fn region_scan(&mut self, name: &str, up: &Expr, down: &Expr, max: u32, rs: &[Region], closes: &[(String, Expr, u8)]) -> Result<String, String> {
        let mut out = String::new();
        let c = ident(name);
        let unknown = |r: &Region, e: &Expr, place: &str| format!("tier 1 as Rust: count {name} at region {}: `{}` not known {place}", r.kind, show(e));
        for r in rs {
            let Some(k) = self.kinds.iter().position(|q| q.kind == r.kind) else { return Err(format!("tier 1 as Rust: count {name} at region {}, not one of the regions", r.kind)) };
            let (u0, u1) = (self.in_region(up, Some(k), 0).ok_or_else(|| unknown(r, up, "at its start"))?, self.in_region(up, Some(k), 1).ok_or_else(|| unknown(r, up, "in its body"))?);
            let (d0, d1) = (self.in_region(down, Some(k), 0).ok_or_else(|| unknown(r, down, "at its start"))?, self.in_region(down, Some(k), 1).ok_or_else(|| unknown(r, down, "in its body"))?);
            // In its body, before its first closer, none of its closers holds.
            fn alts(e: &Expr, out: &mut Vec<String>) {
                match e {
                    Expr::Or(a, b) => {
                        alts(a, out);
                        alts(b, out);
                    }
                    Expr::Name(n) => out.push(n.clone()),
                    _ => {}
                }
            }
            let mut cs = Vec::new();
            alts(&r.closers(), &mut cs);
            let none: Vec<(&str, &Expr)> = cs.iter().map(|c| (c.as_str(), &Expr::Empty)).collect();
            // At the byte itself only: a shifted mask may read the region's start, where a closer's bytes may be.
            fn shifts(e: &Expr) -> bool {
                match e {
                    Expr::Call(..) | Expr::Test { .. } => true,
                    Expr::Not(a) => shifts(a),
                    Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => shifts(a) || shifts(b),
                    _ => false,
                }
            }
            let body = |e: Expr| if shifts(&e) { e } else { simplify_all(substitute(&e, &none, &HashMap::new())) };
            let (u1, d1) = (body(u1), body(d1));
            if !matches!((&u0, &u1, &d1), (Expr::Empty, Expr::Empty, Expr::Empty)) {
                return Err(format!("tier 1 as Rust: count {name} at region {}: a count at its start's `up` or in its body is not written yet (up {} {}, down {})", r.kind, show(&u0), show(&u1), show(&d1)));
            }
            // At its closer: each closer's test, and the count's there.
            // A part's closer that holds at no closer of this region (as `closer_last` reads them): none of its.
            let mine: Vec<(String, Expr, u8)> = if rs.len() == 1 {
                closes.iter().filter(|(_, e, _)| {
                    let at = self.closer_parts(e, k).and_then(|p| {
                        let first: Vec<String> = p.iter().map(|(_, v)| format!("{:?}", v[0])).collect();
                        first.iter().all(|f| *f == first[0]).then(|| p[0].1[0].clone())
                    });
                    !matches!(at, Some(Expr::Empty))
                }).cloned().collect()
            } else {
                Vec::new()
            };
            let Some(geos) = self.row_geos(r, &mine)? else { return Err(unknown(r, up, "at its closers")) };
            let mut at_l = Known::No;
            // A closer outside the token (`outside`): its last byte is its body's.
            for (test, g) in geos.iter().filter(|(_, g)| g.ext >= 0) {
                for d in 0..=g.ext {
                    let Some(dn) = self.at_end(down, d, g)? else { return Err(unknown(r, down, "at its closer")) };
                    let Some(u) = self.at_end(up, d, g)? else { return Err(unknown(r, up, "at its closer")) };
                    if !matches!(dn, Known::No) || d > 0 && !matches!(u, Known::No) {
                        return Err(format!("tier 1 as Rust: count {name} at region {}: a count at its closer but its last byte's `up` is not written yet (byte {d} before its last: down {}, up {})", r.kind, dn.code(), u.code()));
                    }
                    if d == 0 {
                        let cond = if test == "true" { Known::Yes } else { Known::Test(format!("({test})")) };
                        at_l = at_l.or(cond.and(u));
                    }
                }
            }
            let only = if rs.len() > 1 { format!("bit(&{}, s) && ", self.val(&Expr::Name(format!("o_{}", r.kind)))?) } else { String::new() };
            match &d0 {
                Expr::Empty => {}
                e => {
                    let t = if matches!(e, Expr::Not(a) if matches!(**a, Expr::Empty)) { "true".to_owned() } else { format!("bit(&{}, s)", self.val(e)?) };
                    let _ = write!(out, "            // scan {name}: down at the region's start\n            if {only}{t} {{\n                c_{c} = c_{c}.saturating_sub(1);\n            }}\n");
                }
            }
            if !matches!(at_l, Known::No) {
                let _ = write!(out, "            // scan {name}: up at the region's last byte\n            if {only}{} {{\n                c_{c} += 1;\n                if c_{c} > {max} {{\n                    refused = true;\n                    break;\n                }}\n            }}\n", at_l.code());
            }
        }
        Ok(out.replace("if true {", "{").replace("&& true {", "{"))
    }

    fn row_region<'r>(start: &Expr, rs: &'r [Region]) -> Option<&'r Region> {
        if let [r] = rs {
            return Some(r);
        }
        let mut terms = vec![start];
        while let Some(t) = terms.pop() {
            match t {
                Expr::And(a, b) => {
                    terms.push(a);
                    terms.push(b);
                }
                // Where a `prefix`'s row reaches its opener (`Parts::reach`): `o_K | …`.
                Expr::Or(a, _) => terms.push(a),
                Expr::Name(n) => {
                    if let Some(r) = rs.iter().find(|r| *n == format!("o_{}", r.kind)) {
                        return Some(r);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// `lex`'s start: the file's sizes, and its words' bits inside the file (the prefix's out).
    fn lex_head(&self) -> String {
        format!(
            "/// `src`'s records.\npub fn lex(src: &[u8]) -> Lexed {{\n    let n = src.len();\n    let nw = n.div_ceil(64);\n    // Each word's bits inside the file.\n    let {}lv: Vec<u64> = (0..nw).map(|q| if 64 * q + 64 <= n {{ !0 }} else {{ (1u64 << (n % 64)) - 1 }}).collect();\n{}",
            if self.prefix.is_some() { "mut " } else { "" },
            self.prefix_code(false, "    ")
        )
    }

    /// Tier 1 with no `skip`: simdjson's stage 1. Its records are each token's first byte, the bits of the rows'
    /// starts (simdjson's structural indexes), each with its row's kind; tier 2 finds a token's end from the masks
    /// tier 1 gives it (`stage1_ends`, `readers`), as simdjson's stage 2 does.
    fn records(mut self, rows: &[(usize, &Stmt)]) -> Result<String, String> {
        let x = self.x;
        let mut all: Option<Expr> = None;
        let mut chain = String::new();
        // Every mask in the pass: the records too, there (simdjson's stage 1), with no kinds.
        // (After stage 1 then, only its escapes' verdict: every escape tested in the pass.)
        let in_pass = self.body.trim() == "let mut refused = escapes;";
        for (row, s) in rows {
            let Stmt::Token { kind, start, rule, .. } = s else { continue };
            if matches!(rule, Some(TokenRule::Inside(..))) {
                continue;
            }
            let st = if in_pass { String::new() } else { self.val(start)? };
            if in_pass {
                let f = factored(start, x.stmts);
                let t = self.node(&f)?;
                self.types.push((format!("{kind}"), t, f));
                self.bears.push(!matches!(rule, Some(TokenRule::Pair(Expr::Empty))));
            }
            let k = self.kind_of(*row);
            let _ = write!(chain, "{}if bit(&{st}, s) {{\n                // `{kind}`\n                {k}\n            }} ", if chain.is_empty() { "" } else { "else " });
            all = Some(match all.take() {
                Some(a) => Expr::Or(Box::new(a), Box::new(start.clone())),
                None => start.clone(),
            });
        }
        let all_e = factored(&all.ok_or("tier 1 as Rust: no token")?, x.stmts);
        let all_e = refused_equal(&all_e, x.stmts).unwrap_or(all_e);
        let all = if in_pass {
            self.index = Some(self.node(&all_e)?);
            self.outputs.push(all_e.clone());
            String::new()
        } else {
            self.val(&all_e)?
        };
        // The masks tier 2 reads: a reader's, then each row's end's.
        let mut fields: Vec<(String, Expr)> = readers(x.stmts).into_iter().flat_map(|r| r.masks).collect();
        fields.extend(stage1_ends(x.stmts)?);
        let mut used: Vec<String> = Vec::new();
        let mut fields_init = String::new();
        let mut decl = String::new();
        for (f, e) in fields.iter().filter(|_| !in_pass) {
            let v = self.val(e)?;
            let v = if used.contains(&v) { format!("{v}.clone()") } else { v };
            used.push(v.clone());
            let _ = writeln!(decl, "    pub {f}: Vec<u64>,");
            let _ = writeln!(fields_init, "            {f}: {v},");
        }
        let mut out = String::new();
        out.push_str("// Generated by native/crates/compiler/src/bitlex_lex_rust.rs: NEVER edit this file by hand; change the generator and write it again (RERAIL_BLESS=1). The Bitlex compiler's Rust from the grammar's lexer statements.\n\n#[allow(unused_imports)]\nuse rerail_simd8::portable as s;\n#[allow(unused_imports)]\nuse rerail_simd8::warp as w;\n\n");
        if !in_pass {
            let _ = write!(out, "/// The masks tier 2 reads, a bit a byte: those it finds a token's end by, and splits a region by.\npub struct Masks {{\n{decl}}}\n\n");
        }
        if in_pass {
            // Nothing after stage 1 reads a mask: simdjson's stage 1 writes its indexes alone.
            for n in &mut self.nodes {
                n.kept = false;
            }
            out.push_str("/// The bytes the source has past its end, spaces (simdjson's padding): tier 1 loads each block where it is, and\n/// tier 2 reads the byte at the index's last entries.\npub const PADDING: usize = 64;\n\n");
            out.push_str("/// Tier 1's records, simdjson's stage 1: each token's first byte (its structural index), then `len`, `len` and 0;\n/// their count; the file's length; and whether the file goes to tree-sitter. Tier 2 reads the rest from the bytes.\npub struct Lexed {\n    pub starts: Vec<u32>,\n    pub count: usize,\n    pub len: usize,\n    pub refused: bool,\n}\n\n");
            out.push_str(&self.stage1());
            out.push_str(&self.stage1_lanes());
            let kept: Vec<&str> = self.nodes.iter().filter(|n| n.kept).map(|n| n.name.as_str()).collect();
            let _ = write!(
                out,
                "/// The records of `buf[..n]`, its `PADDING` bytes after it spaces.\npub fn lex(buf: &[u8], n: usize) -> Lexed {{\n    assert!(buf.len() >= n + PADDING && buf[n..n + PADDING].chunks_exact(8).all(|w| w == b\"        \"), \"the source padded with spaces\");\n    // Stage 1: the records, and whether an escape holds.\n    let Stage1 {{ {}starts, count, refused }} = stage1_best(buf, n);\n    Lexed {{ starts, count, len: n, refused }}\n}}\n",
                kept.iter().map(|k| format!("{k}, ")).collect::<String>()
            );
            out.push_str(&used_helpers(&out));
            return Ok(out);
        }
        out.push_str("/// Tier 1's records, simdjson's stage 1: each token's first byte and its kind, the masks tier 2 reads, and whether the file goes to tree-sitter.\npub struct Lexed {\n    pub starts: Vec<u32>,\n    pub codes: Vec<u32>,\n    pub masks: Masks,\n    pub refused: bool,\n}\n\n");
        let kinds: Vec<String> = x.kinds.iter().map(|k| k.to_string()).collect();
        let _ = write!(out, "/// Each byte's record kind, as a token's first byte.\nconst KINDS: [u8; 256] = [{}];\n\n", kinds.join(", "));
        out.push_str(&self.stage1());
        out.push_str(&self.lex_head());
        let kept: Vec<&str> = self.nodes.iter().filter(|n| n.kept).map(|n| n.name.as_str()).collect();
        let _ = writeln!(out, "    // Stage 1: the masks the regions and the tokens read, and whether an escape holds.\n    let Stage1 {{ {}, refused: escapes }} = stage1_best(src);", kept.join(", "));
        out.push_str(&self.body);
        let _ = write!(
            out,
            "    // The tokens: each bit of a row's start, in order, its kind its row's.\n    let mut starts: Vec<u32> = Vec::with_capacity(n / 4 + 1);\n    let mut codes: Vec<u32> = Vec::with_capacity(n / 4 + 1);\n    for (q, &word) in {all}.iter().enumerate() {{\n        let mut bits = word;\n        while bits != 0 {{\n            let s = 64 * q + bits.trailing_zeros() as usize;\n            bits &= bits - 1;\n            let kind: u32 = {chain}else {{\n                0\n            }};\n            starts.push(s as u32);\n            codes.push(kind);\n        }}\n    }}\n    Lexed {{\n        starts,\n        codes,\n        masks: Masks {{\n{fields_init}        }},\n        refused,\n    }}\n}}\n"
        );
        // The passes over the file's words, in place: what reads their masks is all written now.
        let mut out = self.render_passes(&out, "");
        out.push_str(HELPERS);
        if self.body.contains("toggle(&") {
            out.push_str(TOGGLE);
        }
        Ok(out)
    }

    fn source(mut self) -> Result<String, String> {
        let x = self.x;
        // The classes: stage 1's, by its nibble tables (simdjson's `classify`).
        for s in x.stmts {
            if let Stmt::Class(name, items) = s {
                let mut set = [false; 256];
                for &(lo, hi) in items {
                    for c in lo..=hi {
                        set[c as usize] = true;
                    }
                }
                self.class(name, &set);
                self.class_bytes.insert(name.clone(), set);
                self.forget_name(name);
            }
        }
        let mut skip: Option<Expr> = None;
        let mut marks: Vec<&Stmt> = Vec::new();
        let mut rows: Vec<(usize, &Stmt)> = Vec::new();
        let mut row = 0usize;
        let mut escapes: Vec<(&str, &Expr, Scope)> = Vec::new();
        // The counts (`scan N = count(up, down) max M`), each an error past its bound.
        let mut counts: Vec<(&str, &Expr, &Expr, u32, Scope)> = Vec::new();
        let mut token_escapes: Vec<&Stmt> = Vec::new();
        for s in x.stmts {
            match s {
                // A token's check is tier 2's, in the token's arm.
                Stmt::Lexer(_) | Stmt::Class(..) | Stmt::Keywords { .. } | Stmt::TokenError(..) | Stmt::Tree { .. } | Stmt::Check { .. } | Stmt::Assume { .. } | Stmt::AssumeEnds { .. } | Stmt::Speculate { .. } => {}
                Stmt::Prefix(b) => self.prefix = Some(b.clone()),
                // A mask not made of the regions: stage 1's.
                Stmt::Mask(name, e) if !self.regional(e) => {
                    self.defs.insert(name.clone(), e.clone());
                    self.forget_name(name);
                    let id = match e {
                        Expr::Name(_) => self.node(e)?,
                        _ => {
                            let key = format!("{e:?}");
                            match self.node_of.get(&key) {
                                Some(&id) => id,
                                None => {
                                    let local = self.fresh(name);
                                    self.make_node(key, local, format!("mask {name} = {}", show(e)), e)?
                                }
                            }
                        }
                    };
                    self.node_of.insert(format!("={name}"), id);
                }
                Stmt::Mask(name, e) => {
                    self.regional.insert(name.clone());
                    self.forget_name(name);
                    self.defs.insert(name.clone(), e.clone());
                    self.forget_name(name);
                    let _ = writeln!(self.body, "    // mask {name} = {}", show(e));
                    // Its expression reads the names before it, so it is made before it is a name of the regions.
                    let v = match e {
                        Expr::Name(n) => self.val(&Expr::Name(n.clone()))?,
                        _ => {
                            // A name defined again (a class `high`, then a mask `high`) is a local of its own: what
                            // was made of the first keeps reading it.
                            let local = self.fresh(name);
                            self.make(&local, e)?;
                            local
                        }
                    };
                    self.regional.insert(name.clone());
                    // What `in_region_of` read has changed.
                    self.region_values.get_mut().clear();
                    self.bind(name, v);
                }
                Stmt::Rounds { regions: Some(rg), .. } => self.regions(rg)?,
                // Its names as they are here: a name defined again after it is not its.
                Stmt::Escape(why, e) | Stmt::Error(why, e) => escapes.push((why, e, self.scope())),
                Stmt::TokenEscape { .. } => token_escapes.push(s),
                Stmt::Count { name, up, down, reset: None, max } => {
                    if x.stmts.iter().any(|t| matches!(t, Stmt::Mask(_, e) | Stmt::Escape(_, e) | Stmt::Error(_, e) | Stmt::Skip(e) if { let mut v = Vec::new(); names_in(e, &mut v); v.contains(name) })) {
                        return Err(format!("tier 1 as Rust: count {name} read as a mask is not written yet"));
                    }
                    counts.push((name, up, down, *max, self.scope()));
                }
                Stmt::Skip(e) => {
                    skip = Some(match skip.take() {
                        Some(k) => Expr::Or(Box::new(k), Box::new(e.clone())),
                        None => e.clone(),
                    })
                }
                Stmt::Token { .. } => {
                    rows.push((row, s));
                    row += 1;
                }
                Stmt::Mark { .. } | Stmt::TokenMark { .. } => marks.push(s),
                other => return Err(format!("tier 1 as Rust: `{}` is not written yet", crate::bitlex_masks::statement(other))),
            }
        }
        // One pass (decision 0619): stage 1 makes the blocks as the token loop comes to need them, where the loop keeps
        // nothing over a token but its records and counts (no template's string, no fill kept over regions, no region
        // read in parts for tier 2), and the file is read from its first byte (no `prefix`).
        // A string reader's kinds (`read R { … }`, decision 0698) are its arms', which the loop reads as the lean lexer's
        // `string` does: their templates and parts are no region's.
        let owned = |k: &str| self.reader_kinds.iter().any(|q| q == k);
        let fused = skip.is_some()
            && self.prefix.is_none()
            && x.assumed_ends.is_empty()
            && self.kinds.iter().all(|r| owned(&r.kind) || !r.resumes && r.or.is_none() && r.after.is_empty())
            && !x.stmts.iter().any(|s| matches!(s, Stmt::Token { rule: Some(TokenRule::ReadParts(rs, _)), .. } if !rs.iter().all(|r| owned(&r.kind))));
        if !self.reader_kinds.is_empty() && !fused {
            return Err("tier 1 as Rust: a string reader in a loop that is not one pass is not written".into());
        }
        // The loop writes the regions' masks where it reads every region, as the walk makes them (`lw_…`).
        let read: Vec<&str> = x
            .stmts
            .iter()
            .filter_map(|s| match s {
                Stmt::Token { rule: Some(TokenRule::Read(rs) | TokenRule::ReadParts(rs, _)), .. } => Some(rs),
                _ => None,
            })
            .flatten()
            .map(|r| r.kind.as_str())
            .collect();
        self.walk_writes = !fused && !self.kinds.is_empty() && self.kinds.iter().all(|r| r.empty.is_none() && read.contains(&r.kind.as_str()));
        // The escapes and errors: a bit of any sends the file to tree-sitter.
        // Those not made of the regions, stage 1 tests a block at a time.
        // Those made of the regions where they hold only in a region a token reads: tests there.
        // With no `skip`, tier 1 is simdjson's stage 1 (`records`): no token reads a region in it, so each of the
        // regions' escapes is tested over the file.
        let records = skip.is_none() && marks.is_empty() && token_escapes.is_empty();
        // In simdjson's stage 1, the byte-pair errors are its `utf8_checker`, where they are its form.
        if records {
            self.lookup = crate::bitlex_pair_lookup::lookup(x.stmts, self.prefix.as_deref()).ok();
        }
        // In simdjson's stage 1, the errors at an escape are tier 2's, where it reads the escape (decision 0599).
        // A scalar's dirty end too: tier 2 tests it at the run's end (`run_end_covers`), as simdjson's stage 2.
        let pieces: Vec<usize> = if records { piece_covers(x.stmts).into_iter().chain(run_end_covers(x.stmts)).collect() } else { Vec::new() };
        let covered: Vec<*const Expr> = self
            .lookup
            .iter()
            .flat_map(|l| l.covers.iter().map(|(i, _)| i))
            .chain(pieces.iter())
            .filter_map(|i| match &x.stmts[*i] {
                Stmt::Error(_, e) | Stmt::Escape(_, e) => Some(e as *const Expr),
                _ => None,
            })
            .collect();
        let read: Vec<usize> = match &self.opens {
            Some(_) if records => Vec::new(),
            Some(o) => x
                .stmts
                .iter()
                .filter_map(|s| match s {
                    Stmt::Token { rule: Some(TokenRule::Read(rs) | TokenRule::ReadParts(rs, _)), .. } => Some(rs),
                    _ => None,
                })
                .flatten()
                .filter_map(|r| o.iter().position(|(k, _, _)| *k == r.kind))
                .collect(),
            None => Vec::new(),
        };
        // The fills the token loop keeps: `fill(prev(T), E)`, `T` assumed at a region token's
        // last byte, `E` stage 1's.
        if self.opens.is_some() {
            for s in x.stmts {
                let Stmt::Mask(name, Expr::Call(f, args)) = s else { continue };
                let [Arg::E(Expr::Call(p, pa)), Arg::E(stop)] = args.as_slice() else { continue };
                let [Arg::E(t @ Expr::Name(_))] = pa.as_slice() else { continue };
                // A stop that is regions' openers (`o_K | …`): the rows reading those regions end it.
                let mut ends_at = Vec::new();
                if self.regional(stop) {
                    fn openers(e: &Expr, out: &mut Vec<String>) -> bool {
                        match e {
                            Expr::Or(a, b) => openers(a, out) && openers(b, out),
                            Expr::Name(n) => n.strip_prefix("o_").is_some_and(|k| {
                                out.push(k.to_owned());
                                true
                            }),
                            _ => false,
                        }
                    }
                    let mut ks = Vec::new();
                    if !openers(stop, &mut ks) || !ks.iter().all(|k| self.kinds.iter().any(|q| q.kind == *k)) {
                        continue;
                    }
                    for (row, st) in &rows {
                        if let Stmt::Token { rule: Some(TokenRule::Read(rs) | TokenRule::ReadParts(rs, _)), .. } = st
                            && rs.iter().any(|r| ks.contains(&r.kind))
                        {
                            ends_at.push(*row);
                        }
                    }
                    if ends_at.is_empty() {
                        continue;
                    }
                }
                if !(f == "fill" && p == "prev" && self.is_end(t)) {
                    continue;
                }
                // Where it opens: `T` at the last byte of each row's region token, none after it.
                let mut opens_at = Vec::new();
                let mut known = true;
                for (row, st) in &rows {
                    let Stmt::Token { start, rule, .. } = st else { continue };
                    let regions: Vec<(Option<usize>, Region, Vec<(String, Expr, u8)>)> = match rule {
                        Some(TokenRule::Read(rs)) => rs.iter().map(|r| (if rs.len() > 1 { self.kinds.iter().position(|q| q.kind == r.kind) } else { None }, r.clone(), Vec::new())).collect(),
                        Some(TokenRule::ReadParts(rs, parts)) => match Self::row_region(start, rs) {
                            Some(r) => vec![(None, r.clone(), parts.closes.clone())],
                            None => {
                                known = false;
                                break;
                            }
                        },
                        _ => continue,
                    };
                    let mut v = Known::No;
                    for (k, r, closes) in &regions {
                        let Some(here) = self.end_value(t, r, closes)? else {
                            known = false;
                            break;
                        };
                        v = v.or(match k {
                            Some(k) => Known::Test(format!("open == {k}")).and(here),
                            None => here,
                        });
                    }
                    if !known {
                        break;
                    }
                    if !matches!(v, Known::No) {
                        opens_at.push((*row, v.code()));
                    }
                }
                if known {
                    self.spans.push(Span { f: name.clone(), t: t.clone(), e: stop.clone(), opens_at, ends_at, open: Vec::new(), starts: Vec::new(), at_end: Vec::new(), passed: Vec::new() });
                }
            }
        }
        // The fills the loop keeps (`LoopFill`): the masks and the escapes' fills.
        if self.opens.is_some() {
            self.skipped = match &skip {
                Some(k) => self.bytes_at(k, 0, &mut HashMap::new()).bools(),
                None => [false; 256],
            };
            let mut exprs: Vec<(Option<String>, Expr)> = Vec::new();
            for s in x.stmts {
                if let Stmt::Mask(name, e) = s {
                    exprs.push((Some(name.clone()), e.clone()));
                    let mut inner = Vec::new();
                    fills_in(e, &mut inner);
                    exprs.extend(inner.into_iter().filter(|f| format!("{f:?}") != format!("{e:?}")).map(|f| (None, f)));
                }
            }
            for (_, e, _) in &escapes {
                let mut inner = Vec::new();
                fills_in(e, &mut inner);
                exprs.extend(inner.into_iter().map(|f| (None, f)));
            }
            self.find_ends(&rows)?;
            let escape_exprs: Vec<Expr> = escapes.iter().map(|(_, e, _)| (*e).clone()).collect();
            self.find_loop_fills(&rows, &exprs, &escape_exprs)?;
        }
        let mut refuse = Vec::new();
        // A string reader's refusals are its arms' (`reader_refusals`), where they read its strings as the lean lexer does.
        let reader_whys: Vec<String> = self.readers.iter().flat_map(|rd| rd.escapes.iter().cloned()).collect();
        for (why, e, at) in escapes.iter().filter(|(why, e, _)| !covered.contains(&(*e as *const Expr)) && !reader_whys.iter().any(|w| w == why)) {
            let line = self.in_scope(at, e, |g| {
                // Past the nest's levels: the loop refuses where it would push one more.
                if let (Expr::Name(x), Some((.., deep))) = (e, &g.nest)
                    && x == deep
                {
                    return Ok(None);
                }
                // Past a kind's own levels, likewise (`Region::nests`).
                if let Expr::Name(x) = e
                    && g.kinds.iter().any(|r| r.nests.as_ref().is_some_and(|(_, d)| d == x))
                {
                    return Ok(None);
                }
                if !g.regional(e) {
                    // At the file's last byte alone: once, after the pass.
                    if let Expr::And(a, b) = e {
                        let (pre, defs) = (g.prefix.as_ref().map_or(0, Vec::len), &g.defs);
                        let other = if is_last_byte(b, defs, pre) { Some(a) } else if is_last_byte(a, defs, pre) { Some(b) } else { None };
                        if let Some(other) = other {
                            let id = g.node(other)?;
                            g.end_sinks.push((why.to_string(), id));
                            return Ok(None);
                        }
                    }
                    let id = g.node(e)?;
                    g.sinks.push((why.to_string(), id));
                    g.outputs.push((*e).clone());
                    return Ok(None);
                }
                if g.span_escape(why, e, skip.as_ref())? {
                    return Ok(None);
                }
                // At the file's last byte, a fill the loop keeps: tested after the loop.
                if let Expr::And(a, b) = e
                    && let Some(i) = [(a, b), (b, a)].iter().find_map(|(l, f)| if g.is_last_byte(l) { g.fill_of(f) } else { None })
                {
                    g.end_checks.push((why.to_string(), i));
                    return Ok(None);
                }
                if g.stretch_escape(why, e)? || g.start_escape(why, e, &rows)? || g.region_escape(why, e, &read, skip.as_ref())? || g.code_escape(why, e)? {
                    return Ok(None);
                }
                let v = g.val(e)?;
                Ok(Some(format!("    // {why}\n    refused |= any(&{v});\n")))
            })?;
            refuse.extend(line);
        }
        let _ = writeln!(self.body, "    let mut refused = escapes;");
        for r in &refuse {
            self.body.push_str(r);
        }
        // A count: its bits in order, as the token loop reads the starts, up one at `up` (where both hold, `up`'s),
        // down one at `down` and never below 0; past its bound, the file goes to tree-sitter.
        // A count in the token loop, where it has one (decision 0619): its bits in each token of code, whose bytes
        // hold no region's mask (a region opens only at a token's start, and its bytes are its token's), and at none of
        // the skipped bytes. Its name, its masks (`up`, then both) as stage 1 makes them, and its bound.
        let mut token_scans: Vec<(String, String, String, u32, [bool; 256])> = Vec::new();
        // The kept counts' ups by their form (a mark's `C.frame(a)` of its own up holds where it is past 0), and the
        // tests at a token's start of the region openers they count (`o_K`: the region the loop opens there), each
        // the count's name, the test and up (else down).
        let mut kept_ups: Vec<(String, String)> = Vec::new();
        // The counts a gap mark reads the frame of (`cb_C`, the count before the token).
        let mut frame_reads: Vec<String> = Vec::new();
        let mut scan_starts: Vec<(String, String, bool, u32)> = Vec::new();
        // Its `up` and `down` as written, where they read the regions too: at a region token, where they hold at its
        // start and at its closer (`region_scan`).
        let mut scan_regional: Vec<(String, Expr, Expr, u32)> = Vec::new();
        self.region_counts = false;
        if skip.is_some() {
            let regional: Vec<String> = self.kinds.iter().flat_map(|r| [format!("o_{}", r.kind), format!("f_{}", r.kind)].into_iter().chain(r.empty.iter().map(|(e, _)| e.clone()))).chain(std::iter::once(self.hidden.clone())).collect();
            let none: Vec<(&str, &Expr)> = regional.iter().map(|n| (n.as_str(), &Expr::Empty)).collect();
            let skipped = skip.as_ref().map(|k| self.bytes_at(k, 0, &mut HashMap::new())).unwrap_or(Bytes::NONE);
            counts.retain(|(name, up, down, max, at)| {
                let (u, d) = (substitute(up, &none, &self.defs), substitute(down, &none, &self.defs));
                let both = Expr::Or(Box::new(u.clone()), Box::new(d));
                let bytes = self.bytes_at(&both, 0, &mut HashMap::new());
                if self.regional(&both) || skipped.meets(&bytes) {
                    return true;
                }
                // Its terms of the regions alone (none of their bytes code): each one of the loop's events, a
                // template's close (`X & prev(f_K | …)`, `X` each `K`'s `or`) or a region's opener at a token's start
                // (`o_K`); with another, the count is stage 1's.
                // With a string reader, its arms step the count at its tokens instead (`scan_regional`).
                let mut templates = Vec::new();
                let mut starts = Vec::new();
                let read_by_arms = !self.readers.is_empty();
                for (e, is_up) in [(*up, true), (*down, false)].into_iter().filter(|_| !read_by_arms) {
                    let mut ds = Vec::new();
                    self.scan_disjuncts(e, &mut ds);
                    let ds: Vec<Expr> = ds.into_iter().filter(|d| self.regional(d)).collect();
                    for d in ds {
                        let alone = substitute(&d, &none, &self.defs);
                        if !self.bytes_at(&alone, 0, &mut HashMap::new()).bools().iter().all(|&b| !b) {
                            continue;
                        }
                        if let Some(ks) = self.template_term(&d) {
                            templates.push((ks, is_up));
                        } else if let Some(t) = self.opener_term(&d) {
                            starts.push((t, is_up));
                        } else {
                            return true;
                        }
                    }
                }
                match self.in_scope(at, &both, |g| Ok((g.val(&u)?, g.val(&both)?))) {
                    Ok((u, b)) => {
                        token_scans.push((name.to_string(), u, b, *max, bytes.bools()));
                        kept_ups.push((name.to_string(), format!("{:?}", *up)));
                        let whole = Expr::Or(Box::new((*up).clone()), Box::new((*down).clone()));
                        if !self.readers.is_empty() && self.reads_regions_positively(&whole, true, &mut HashSet::new()) {
                            scan_regional.push((name.to_string(), (*up).clone(), (*down).clone(), *max));
                        }
                        for (ks, is_up) in templates {
                            self.scan_templates.push((name.to_string(), ks, is_up, *max));
                        }
                        for (t, is_up) in starts {
                            scan_starts.push((name.to_string(), t, is_up, *max));
                        }
                        false
                    }
                    Err(_) => true,
                }
            });
        }
        self.region_counts = !scan_regional.is_empty();
        for (name, up, down, max, at) in &counts {
            let both = Expr::Or(Box::new((*up).clone()), Box::new((*down).clone()));
            let (u, b) = self.in_scope(at, &both, |g| Ok((g.val(up)?, g.val(&both)?)))?;
            let _ = write!(
                self.body,
                "    // scan {name} = count({}, {}) max {max}\n    {{\n        let mut c = 0u32;\n        'count: for (q, &word) in {b}.iter().enumerate() {{\n            let mut bits = word;\n            while bits != 0 {{\n                let i = bits.trailing_zeros();\n                bits &= bits - 1;\n                if {u}[q] >> i & 1 == 1 {{\n                    c += 1;\n                    if c > {max} {{\n                        refused = true;\n                        break 'count;\n                    }}\n                }} else {{\n                    c = c.saturating_sub(1);\n                }}\n            }}\n        }}\n    }}\n",
                show(up),
                show(down)
            );
        }
        // The gap marks: a mark of the code, its mask's bits since the grammar token before.
        struct Gap {
            bit: u8,
            mask: Option<String>,
            unless: Vec<u32>,
            name: String,
            /// The loop's accumulator of its mask (`GapAcc`), where it keeps one.
            acc: Option<usize>,
            /// A mask that holds at a grammar token's start where an accumulator's held since the
            /// record before (`rec_J`): `A & prev(fill(M, ~W))`, `W` every skipped byte, `M` the
            /// accumulator's (a token first on its line, after a line break), and `A` its test at
            /// the start (none where it holds at every start but an extra's, where no gap mark is
            /// written).
            rec: Option<(usize, Option<String>)>,
            /// `A`'s conjuncts that read no region, as expressions (`rec`).
            rec_at: Vec<Expr>,
            /// Its mask's one byte, where tier 2 may ask it of the bytes (decision 0623 step 5): kept by no
            /// accumulator, an extra keeps none of it, and no `else escape` reads it at the file's end.
            byte: Option<u8>,
            /// Its mask (under its `unless after`, `under_unless`).
            at: Expr,
            /// `X & C.eq(k)`: the loop's count `C` is `k` over the gap (`c_C == k`), its bits only at tokens.
            count: Option<String>,
        }
        /// A gap mark's mask made of the regions, kept by the loop as it reads (the lean lexer's
        /// "a line break since the token before"): whether it held since the grammar token before
        /// (`acc_J`) and since the record before (`rec_J`). Its mask over the skipped bytes, over
        /// a token of code's bytes (none in a region's after its start), and at a token's start.
        struct GapAcc {
            gap: Option<String>,
            code: Expr,
            here: String,
            own: bool,
            what: String,
            /// Its mask's bytes over the skipped bytes, where it is a set of bytes there (`None`: it reads a fill).
            set: Option<[bool; 256]>,
        }
        let mut accs: Vec<GapAcc> = Vec::new();
        let mut acc_of: HashMap<String, usize> = HashMap::new();
        // The fills the loop keeps whose value over the gap a gap mask reads.
        let mut fill_used: std::collections::BTreeSet<usize> = Default::default();
        let skipped = match &skip {
            Some(k) => self.bytes_at(k, 0, &mut HashMap::new()).bools(),
            None => [false; 256],
        };
        self.skipped = skipped;
        let mut gaps: Vec<Gap> = Vec::new();
        let mut unplaced_code = String::new();
        // The same where tier 2 asks the token tests (`tested`, decision 0655 step 6): each `else escape` mark's bit and
        // why; whether one reads a gap mask besides (then the tests stay the loop's).
        let mut unplaced_asks: Vec<(u8, String, String)> = Vec::new();
        let mut mark_names: HashMap<u8, String> = HashMap::new();
        let mut unplaced_masked = false;
        // Each mark's token tests: the kind, `after`, the test, the mask, the least, the bit.
        let mut tests: Vec<(String, bool, TokenTest, Expr, u32, u8)> = Vec::new();
        // The marks whose `unless after` their mask was taken under (`under_unless`): an extra's own holds it too.
        let mut absorbed = 0u32;
        for (m, s) in marks.iter().enumerate() {
            let Stmt::Mark { kind, at, unless, unplaced, checks, .. } = s else { continue };
            let Some(bit) = x.mark_bits.get(m).copied().flatten() else { continue };
            // `X & C.eq(k)`, `C` a count the token loop keeps: no bit of it is in the gap, so over the gap it is the count
            // after the token before, as the lean lexer's loop knows its bracket depth at a line break.
            let (at, count) = {
                fn split(e: &Expr, kept: &[String], out: &mut Vec<String>) -> Expr {
                    match e {
                        Expr::And(a, b) => {
                            let (a, b) = (split(a, kept, out), split(b, kept, out));
                            match (a, b) {
                                (Expr::Not(x), y) | (y, Expr::Not(x)) if matches!(*x, Expr::Empty) => y,
                                (a, b) => Expr::And(Box::new(a), Box::new(b)),
                            }
                        }
                        Expr::Test { target, method, k: Some(k), .. } if method == "eq" && kept.contains(target) => {
                            out.push(format!("g_{} == {k}", ident(target)));
                            Expr::Not(Box::new(Expr::Empty))
                        }
                        e => e.clone(),
                    }
                }
                let kept: Vec<String> = token_scans.iter().map(|t| t.0.clone()).collect();
                let mut eqs = Vec::new();
                let rest = split(at, &kept, &mut eqs);
                (rest, (!eqs.is_empty()).then(|| eqs.join(" && ")))
            };
            let at = &at;
            mark_names.insert(bit, kind.clone());
            // Under `unless after` one-byte tokens, none of their bytes is code in the gap: a code byte of one is a
            // grammar token, the one before (decision 0703). Its mask with those terms gone, so a mark that is its
            // carrier's there takes the carrier's accumulator (`DERIVED`).
            let mut after = [false; 256];
            for w in unless.iter().filter(|w| w.len() == 1) {
                after[usize::from(w[0])] = true;
            }
            let simpler = if after.iter().any(|&b| b) { under_unless(at, &after, x.stmts, 0) } else { at.clone() };
            if &simpler != at {
                absorbed |= 1 << bit;
            }
            let at = &simpler;
            // A mask made of the regions: kept by the loop where it is known in each place.
            let mut acc = None;
            if !matches!(at, Expr::Empty) && self.regional(at) && self.opens.is_some() {
                let key = format!("{at:?}");
                if let Some(&j) = acc_of.get(&key) {
                    acc = Some(j);
                } else {
                    // A count the loop keeps read by its frame (`C.frame(a)`, `a` its own up): the mask where the frame is
                    // open (the count before the token past 0, `cb_C`) and where it is not, each made as any other; one
                    // accumulator of the two.
                    let whole = if kept_ups.is_empty() { at.clone() } else { inline_frames(at, &kept_ups, &self.defs, 0) };
                    let mut frames = Vec::new();
                    kept_frames(&whole, &kept_ups, &mut frames);
                    for (_, c) in &frames {
                        if !frame_reads.contains(c) {
                            frame_reads.push(c.clone());
                        }
                    }
                    let cases: Vec<(Option<String>, Expr)> = match frames.as_slice() {
                        [] => vec![(None, whole.clone())],
                        [(t, c)] => vec![(Some(format!("cb_{} > 0", ident(c))), simplify_all(subst_expr(&whole, t, &Expr::Not(Box::new(Expr::Empty))))), (Some(format!("cb_{} == 0", ident(c))), simplify_all(subst_expr(&whole, t, &Expr::Empty)))],
                        _ => Vec::new(),
                    };
                    let mut made: Vec<(Option<String>, Option<String>, Expr, String, Option<[bool; 256]>)> = Vec::new();
                    for (when, at) in &cases {
                        let at = at;
                        let n = self.opens.as_ref().map_or(0, Vec::len);
                        let gap = self.in_region_of(at, None, 0, &Ctx::of(skipped), &mut HashMap::new());
                        let set = match &gap {
                            Some(Expr::Empty) => Some([false; 256]),
                            Some(g) if !self.regional(g) => self.exact_bytes(g).map(|b| std::array::from_fn(|i| b[i] && skipped[i])),
                            _ => None,
                        };
                        let code = self.in_region(at, None, 0);
                        let inside = (0..n).all(|k| (1..3).all(|part| matches!(self.in_region(at, Some(k), part), Some(Expr::Empty))));
                        let here = self.at_start(at)?;
                        // Over a token of code after its start, a mask that reads a fill the loop keeps
                        // must hold at none of its bytes.
                        let code = match code {
                            Some(c) if self.reads_fill(&c) => {
                                let b = self.bytes_at(&self.fills_as_all(&c), 0, &mut HashMap::new());
                                let clear = rows.iter().all(|(_, st)| match st {
                                    Stmt::Token { kind, last, rule, .. } if !matches!(rule, Some(TokenRule::Inside(..) | TokenRule::Read(_) | TokenRule::ReadParts(..))) => {
                                        let tb = self.row_tail_bytes(kind, rule, last);
                                        !(0..256).any(|i| b[i] && tb[i])
                                    }
                                    _ => true,
                                });
                                if clear { Some(Expr::Empty) } else { None }
                            }
                            c => c,
                        };
                        let gap = match gap {
                            Some(g) => self.gap_code(&g, &mut fill_used)?,
                            None => None,
                        };
                        let (Some(gap), Some(code), true, Some(here)) = (gap, code, inside, here) else { break };
                        if self.regional(&code) {
                            break;
                        }
                        made.push((when.clone(), if gap == "false" { None } else { Some(gap) }, code, here, set));
                    }
                    // The cases' masks over a token of code after its start, where they differ: none where no such token
                    // holds a byte of any (as a fill's, above).
                    if made.len() == cases.len() && made.iter().any(|m| format!("{:?}", m.2) != format!("{:?}", made[0].2)) {
                        let clear = made.iter().all(|m| {
                            let b = self.bytes_at(&m.2, 0, &mut HashMap::new());
                            rows.iter().all(|(_, st)| match st {
                                Stmt::Token { kind, last, rule, .. } if !matches!(rule, Some(TokenRule::Inside(..) | TokenRule::Read(_) | TokenRule::ReadParts(..))) => {
                                    let tb = self.row_tail_bytes(kind, rule, last);
                                    !(0..256).any(|i| b[i] && tb[i])
                                }
                                _ => true,
                            })
                        });
                        if clear {
                            for m in &mut made {
                                m.2 = Expr::Empty;
                            }
                        }
                    }
                    if !cases.is_empty() && made.len() == cases.len() && made.iter().all(|m| format!("{:?}", m.2) == format!("{:?}", made[0].2)) {
                        let k = |c: &str| if c == "false" { Known::No } else if c == "true" { Known::Yes } else { Known::Test(format!("({c})")) };
                        let join = |f: &dyn Fn(&(Option<String>, Option<String>, Expr, String, Option<[bool; 256]>)) -> String| -> String {
                            made.iter().map(|m| match &m.0 {
                                Some(w) => Known::Test(w.clone()).and(k(&f(m))),
                                None => k(&f(m)),
                            }).reduce(|a, b| a.or(b)).expect("a case").code()
                        };
                        let gap = join(&|m| m.1.clone().unwrap_or_else(|| "false".to_owned()));
                        let here = join(&|m| m.3.clone());
                        let gap = if gap == "false" { None } else { Some(gap) };
                        // A set of bytes only with no frame: a frame's mask is not its bytes alone.
                        let set = if frames.is_empty() { made[0].4 } else { None };
                        let what = self.brief(&whole);
                        accs.push(GapAcc { gap, code: made[0].2.clone(), here, own: false, what, set });
                        acc_of.insert(key, accs.len() - 1);
                        acc = Some(accs.len() - 1);
                    }
                }
                if let Some(j) = acc
                    && x.own >> bit & 1 == 1
                {
                    accs[j].own = true;
                }
            }
            // `A & prev(fill(M, ~W))`: the gap since the record before is skipped bytes alone, so
            // the fill holds before a start where `M` held in it.
            let mut rec = None;
            let mut rec_at = Vec::new();
            if acc.is_none()
                && let Expr::And(a, b) = at
            {
                for (st, f) in [(a, b), (b, a)] {
                    let Expr::Call(p, pa) = &**f else { continue };
                    let [Arg::E(fl)] = pa.as_slice() else { continue };
                    let Expr::Call(fname, fa) = fl else { continue };
                    let [Arg::E(m), Arg::E(Expr::Not(w))] = fa.as_slice() else { continue };
                    if p != "prev" || fname != "fill" {
                        continue;
                    }
                    let wb = self.bytes_at(w, 0, &mut HashMap::new());
                    let covers = (0..256).all(|i| !skipped[i] || wb[i]);
                    if let (Some(&j), true, Some(t)) = (acc_of.get(&format!("{m:?}")), covers, self.at_start(st)?)
                        && t != "false"
                    {
                        accs[j].own = true;
                        // `A`'s conjuncts that read no region, tested at the start; one that reads
                        // them holds at every start (a token's first byte is code or an opener's).
                        let mut parts = Vec::new();
                        let mut stack = vec![(**st).clone()];
                        while let Some(e) = stack.pop() {
                            match e {
                                Expr::And(a, b) => {
                                    stack.push(*a);
                                    stack.push(*b);
                                }
                                e if !self.regional(&e) => {
                                    parts.push(format!("bit(&{}, s)", self.val(&e)?));
                                    rec_at.push(e);
                                }
                                _ => {}
                            }
                        }
                        let _ = t;
                        rec = Some((j, (!parts.is_empty()).then(|| parts.join(" && "))));
                    }
                }
            }
            let mask = match at {
                Expr::Empty => None,
                _ if acc.is_some() || rec.is_some() => None,
                // A mask of the regions is made only by the regions' walk, which only a test build
                // makes (`gate_walk`): the loop must keep it, or the product build reads a name
                // it never makes.
                e if self.regional(e) && self.opens.is_some() => {
                    return Err(format!("tier 1 as Rust: mark {kind}'s mask `{}` is of the regions, and the loop does not keep it", self.brief(e)));
                }
                e => Some(self.val(e)?),
            };
            // `else escape`: a bit of it with no grammar token at or after it refuses, at the file's end.
            if let Some(why) = unplaced {
                unplaced_asks.push((bit, kind.clone(), why.clone()));
                unplaced_masked |= mask.is_some();
                let left = match &mask {
                    Some(m) => format!("pending >> {bit} & 1 == 1 || any_in(&{m}, from, n)"),
                    None => format!("pending >> {bit} & 1 == 1"),
                };
                let _ = write!(unplaced_code, "    // `{kind}`, else escape: {why}\n    if {left} {{\n        refused = true;\n    }}\n");
            }
            let unless = unless
                .iter()
                .map(|w| x.words.iter().position(|x| x == w).map(|i| i as u32 + 1).ok_or_else(|| format!("tier 1 as Rust: mark {kind}: `unless after` a word no code names")))
                .collect::<Result<_, _>>()?;
            for c in checks {
                tests.push((c.kind.clone(), c.after, c.test, c.expr.clone(), c.least, bit));
            }
            let byte = match (&mask, acc, unplaced, x.own >> bit & 1) {
                _ if count.is_some() => None,
                (Some(_), None, None, 0) => bytes_of_expr(at, x.stmts).and_then(|set| {
                    let mut one = (0..=255u8).filter(|&b| set[usize::from(b)]);
                    one.next().filter(|_| one.next().is_none())
                }),
                _ => None,
            };
            if count.is_some() && unplaced.is_some() {
                return Err(format!("tier 1 as Rust: mark {kind}: a count's `eq` with `else escape` is not written yet"));
            }
            gaps.push(Gap { bit, mask, unless, name: kind.clone(), acc, rec, rec_at, byte, at: at.clone(), count });
        }
        let skip = match &skip {
            Some(e) => self.val(e)?,
            None if records => return self.records(&rows),
            None => return Err("tier 1 as Rust: marks or token escapes with no `skip` are not written yet".into()),
        };
        let extras: Vec<&String> = {
            let mut v = Vec::new();
            for s in x.stmts {
                if let Stmt::Tree { body, .. } = s {
                    for t in body {
                        if let Stmt::Extra(ks) = t {
                            v.extend(ks.iter());
                        }
                    }
                }
            }
            v
        };
        // Tier 2's fields: the loop writes those its region tokens know (`plan_fields`).
        let field_plan = self.plan_fields(x)?;
        // The token loop: each top row's branch.
        let mut pair_fns = String::new();
        // The pairs rows with no triple: their function, and their pairs' bytes (for the block's mask, `pairs_masks`).
        let mut pair_rows: Vec<(String, Vec<(u8, u8)>)> = Vec::new();
        let mut checked: Vec<String> = Vec::new();
        // The gap accumulators a row's bytes after its start may hold.
        let mut tails: std::collections::BTreeSet<usize> = Default::default();
        // Each row's start, its test build's checks and its code: picked by `dispatch`.
        let mut row_arms: Vec<RowArm> = Vec::new();
        // The marks' token tests, for tier 2 to ask where it reads a mark (decision 0655 step 6): each one's bit, `after`,
        // its row's kind and its test; and each row's kind, whether an extra, its extra bits, its first bytes, its kind.
        let mut test_asks: Vec<(u8, bool, String, String)> = Vec::new();
        // The token tests a row's own read decides (`run R once D`, its test a count of `D` of one at least, at the
        // token): the run read its one `D` (`once`), as the lean lexer's number arm knows it read a `.`. Each its row's
        // kind and the test's bit.
        let mut once_asks: Vec<(String, u8)> = Vec::new();
        let mut row_ids: Vec<(String, bool, u32, [bool; 256], String)> = Vec::new();
        let mut region_kinds: Vec<u32> = Vec::new();
        let mut other_kinds: Vec<u32> = Vec::new();
        // Each row's rule where a common token's (decision 0655 step 4): a run of one mask (`run M`), a pair (`pairs F`:
        // the pairs mask `k_F`; `pair M`), one byte (`one`).
        let mut row_shapes: Vec<Option<String>> = Vec::new();
        // Every row's start: an escape with one as a factor holds only at a token's first byte.
        let row_starts: Vec<Expr> = rows.iter().filter_map(|(_, s)| if let Stmt::Token { start, .. } = s { Some(start.clone()) } else { None }).collect();
        // A string reader's rows (decision 0698): its string's, its tail's, its spec's, its conversion's, read by its arms.
        let reader_code = if self.readers.is_empty() {
            None
        } else {
            let mut own: Vec<String> = Vec::new();
            for rd in &self.readers {
                if let Some(i) = &rd.interpolation {
                    own.push(i.close_kind.clone());
                    own.extend(i.spec.iter().map(|x| x.0.clone()));
                    own.extend(i.conversion.iter().map(|x| x.0.clone()));
                }
            }
            let mut rr: Vec<(usize, String, Expr)> = Vec::new();
            for (row, s) in &rows {
                let Stmt::Token { kind, start, rule, .. } = s else { continue };
                let read = match rule {
                    Some(TokenRule::ReadParts(rs, _) | TokenRule::Read(rs)) => rs.iter().all(|r| self.reader_kinds.contains(&r.kind)),
                    _ => false,
                };
                if read || own.contains(kind) {
                    rr.push((*row, kind.clone(), start.clone()));
                }
            }
            let rc = self.reader_code(&rr, &scan_regional, &pair_fns)?;
            pair_fns.push_str(&rc.fns);
            Some(rc)
        };
        for (row, s) in &rows {
            let Stmt::Token { kind, start, last, rule, .. } = s else { continue };
            if matches!(rule, Some(TokenRule::Inside(..))) {
                continue;
            }
            let reader_row = reader_code.as_ref().and_then(|rc| rc.rows.iter().find(|r| r.0 == *row)).map(|r| (r.1.clone(), r.2.clone()));
            let picked = reader_code.as_ref().is_some_and(|rc| rc.picked.contains(row));
            if reader_code.as_ref().is_some_and(|rc| rc.skip.contains(row)) {
                continue;
            }
            let start = match &reader_code {
                Some(rc) if rc.head.0 == *row => &rc.head.1,
                _ => start,
            };
            let mut st = if picked {
                // Picked at its template's level 0 (`rd_pick`), never by its first byte.
                "false".to_owned()
            } else {
                match self.at_start(start)? {
                    Some(t) => t,
                    None => format!("bit(&{}, s)", self.val(start)?),
                }
            };
            // The at-starts assumptions the prover did not prove, checked in a test build where the
            // loop first reads them: at the first row whose start reads the mask, the rows before
            // it not starting here.
            let mut check = String::new();
            for (scope, name, e, proved) in self.x.assumed {
                if *proved || scope.is_some() || checked.contains(name) || !reads_mask(start, name, &self.defs) {
                    continue;
                }
                checked.push(name.clone());
                let Some(at) = self.at_start(e)? else { continue };
                let m = self.val(&Expr::Name(name.clone()))?;
                let _ = write!(check, "\n            // `assume … at starts {name} = {}`, not proved: a test build checks it.\n            #[cfg(feature = \"test-hooks\")]\n            assert_eq!(bit(&{m}, s), {at}, \"assume {name} at byte {{s}}\");", self.brief(e));
            }
            if !check.is_empty() {
                st = format!("{{{check}\n            {st}\n        }}");
            }
            // At a region token: a count whose `up` or `down` reads the regions, where it holds at the token's start
            // and at its closer, as the lean lexer counts an interpolation's `{` and `}` with the brackets of its loop.
            let mut region_scans = String::new();
            if let Some(TokenRule::Read(rs) | TokenRule::ReadParts(rs, _)) = rule {
                let (rs, closes): (Vec<Region>, Vec<(String, Expr, u8)>) = match rule {
                    Some(TokenRule::ReadParts(_, parts)) => (Self::row_region(start, rs).into_iter().cloned().collect(), parts.closes.clone()),
                    _ => (rs.clone(), Vec::new()),
                };
                for (name, up, down, max) in &scan_regional {
                    region_scans.push_str(&self.region_scan(name, up, down, *max, &rs, &closes)?);
                }
            }
            // A reader's arm counts at its own `{` and `}`.
            if reader_row.is_some() {
                region_scans.clear();
            }
            // Its closer kept (`close`) where the count reads it.
            let scan_close = region_scans.contains("close)");
            let k = self.kind_of(*row);
            let mut open_k: Option<String> = None;
            let (how, l) = match rule {
                _ if reader_row.is_some() => reader_row.clone().expect("a reader row"),
                Some(TokenRule::Run(r)) => {
                    // Its run as its kind's assumptions read it (`in KIND`, decision 0607).
                    let these: Vec<(&str, &Expr)> = x.assumed.iter().filter(|a| a.0.as_ref() == Some(kind)).map(|a| (a.1.as_str(), &a.2)).collect();
                    let read = if these.is_empty() { None } else { Some(substitute(r, &these, &self.defs)) };
                    match read {
                        Some(read) if !self.regional(&read) => {
                            let v = self.val(&read)?;
                            let proved = x.assumed.iter().filter(|a| a.0.as_ref() == Some(kind)).all(|a| a.3);
                            let check = if proved { String::new() } else { format!(";\n            // Not proved: a test build checks it against the rule over the file.\n            #[cfg(feature = \"test-hooks\")]\n            assert_eq!(run_last(&{}, s), l, \"assume in {kind} at byte {{s}}\")", self.val(r)?) };
                            (format!("run {}, read as {} (assumed)", show(r), self.brief(&read)), format!("run_last(&{v}, s){check}"))
                        }
                        _ => (format!("run {}", show(r)), format!("run_last(&{}, s)", self.val(r)?)),
                    }
                }
                Some(TokenRule::RunOnce(r, d)) => (format!("run {} once {}", show(r), show(d)), format!("run_once_last(&{}, &{}, s)", self.val(r)?, self.val(d)?)),
                // `pair empty`: no byte pairs, the token its first byte.
                Some(TokenRule::Pair(Expr::Empty)) => ("one byte".to_owned(), "s".to_owned()),
                Some(TokenRule::Pair(p)) => (format!("pair {}", show(p)), format!("s + usize::from(bit(&{}, s))", self.val(p)?)),
                Some(TokenRule::Pairs { pairs, .. }) => {
                    let f = format!("pair_{row}");
                    let mut two = Vec::new();
                    let mut three = Vec::new();
                    for p in pairs {
                        match p.as_slice() {
                            [a, b] => two.push(format!("[{a:#04x}, {b:#04x}]")),
                            [a, b, c] => three.push(format!("[{a:#04x}, {b:#04x}, {c:#04x}]")),
                            _ => return Err(format!("tier 1 as Rust: `{kind}`'s pair of {} bytes", p.len())),
                        }
                    }
                    if three.is_empty() {
                        pair_rows.push((f.clone(), pairs.iter().filter_map(|p| match p.as_slice() {
                            [a, b] => Some((*a, *b)),
                            _ => None,
                        }).collect()));
                    }
                    let third = if three.is_empty() { "0".to_owned() } else { format!("usize::from(matches!([a, b, c], {}))", three.join(" | ")) };
                    let _ = write!(pair_fns, "/// `{kind}`'s last byte from its first, `s`: its next where the two are a pair, and the one after where the three are a triple, as the lean lexer reads an operator.\nfn {f}(src: &[u8], s: usize) -> usize {{\n    let at = |i: usize| src.get(i).copied().unwrap_or(0);\n    let (a, b, c) = (at(s), at(s + 1), at(s + 2));\n    match [a, b] {{\n        {} => s + 1 + {third},\n        _ => s,\n    }}\n}}\n\n", if two.is_empty() { "[_, _] if false".to_owned() } else { two.join(" | ") });
                    ("pair".to_owned(), format!("{f}(src, s)"))
                }
                Some(TokenRule::Read(rs)) => {
                    let mut code = String::new();
                    // `open K`: `K`'s record kind, the kind of a byte it begins with (`KINDS`), or its row's own.
                    let open_kind = |this: &mut Self, name: &str| -> Result<String, String> {
                        let Some((r, start)) = rows.iter().find_map(|(r, q)| match q {
                            Stmt::Token { kind, start, .. } if kind == name => Some((*r, start.clone())),
                            _ => None,
                        }) else {
                            return Err(format!("tier 1 as Rust: `open {name}`, no such token"));
                        };
                        if let Some(k) = this.x.row_kinds.get(r).copied().flatten() {
                            return Ok(format!("{k}"));
                        }
                        let at = this.bytes_at(&start, 0, &mut HashMap::new());
                        let mut ks: Vec<u8> = (0..256).filter(|&i| at[i] && !this.skipped[i]).map(|i| this.x.kinds[i]).collect();
                        ks.sort_unstable();
                        ks.dedup();
                        match ks.as_slice() {
                            [k] => Ok(format!("{k}")),
                            _ => Err(format!("tier 1 as Rust: `open {name}`, a token of one record kind, not {}", ks.len())),
                        }
                    };
                    for r in rs.iter().filter(|r| r.open.is_some()) {
                        let k = open_kind(&mut self, r.open.as_deref().unwrap_or_default())?;
                        match &open_k {
                            Some(o) if *o != k => return Err(format!("tier 1 as Rust: `{kind}`'s regions open as two kinds")),
                            _ => open_k = Some(k),
                        }
                    }
                    for (i, r) in rs.iter().enumerate() {
                        // A region with `else E bytes M`: its opener with no closer after it is `E`'s, a token of `M` bytes
                        // (the records' reader's `ReadNone::Bytes`).
                        let o = match self.opens.as_ref().and_then(|v| v.iter().position(|(k, _, _)| *k == r.kind)) {
                            Some(k) => format!("open == {k}"),
                            None => {
                                // Where the loop numbers no regions: the region the token opens is the first whose
                                // opener holds at its start, which is never hidden (the loop is in no region); its
                                // `else` form (no closer after it) too, which `none` reads. A test build checks it
                                // against the regions' walk.
                                let at = self.at_start(&r.opener)?.ok_or_else(|| format!("tier 1 as Rust: region `{}`'s opener at a start reads a region", r.kind))?;
                                let walk = match &r.empty {
                                    Some((e, _)) => format!("bit(&{}, s) || bit(&{}, s)", self.val(&Expr::Name(format!("o_{}", r.kind)))?, self.val(&Expr::Name(e.clone()))?),
                                    None => format!("bit(&{}, s)", self.val(&Expr::Name(format!("o_{}", r.kind)))?),
                                };
                                format!("{{\n                #[cfg(feature = \"test-hooks\")]\n                assert_eq!({at}, {walk}, \"region `{}` opens at byte {{s}}\");\n                {at}\n            }}", r.kind)
                            }
                        };
                        let none = match &r.empty {
                            // In one pass (decision 0619), no closer in the blocks made so far is none in the file only
                            // once every block is made: before, the token is read again.
                            Some((_, m)) if fused => format!("{{\n                    if made < nw {{\n                        wait = (2 * made - b).min(nw);\n                        continue 'pass;\n                    }}\n                    s + {}\n                }}", m.saturating_sub(1)),
                            Some((_, m)) => format!("s + {},", m.saturating_sub(1)),
                            // `open K`: to the file's end, `K`'s token (the lean lexer's `Bad`), once every block is made.
                            None if r.open.is_some() && fused => "{\n                    if made < nw {\n                        wait = (2 * made - b).min(nw);\n                        continue 'pass;\n                    }\n                    open_bad = true;\n                    n - 1\n                }".to_owned(),
                            None if r.open.is_some() => "{\n                    open_bad = true;\n                    n - 1\n                }".to_owned(),
                            None => "{\n                    refused = true;\n                    break;\n                }".to_owned(),
                        };
                        let c = self.val(&r.closers())?;
                        let tests = self.region_tests(&r.kind);
                        let one = if r.outside && self.walk_writes {
                            // To its closer, or the file's end, outside it; its masks as the walk writes them.
                            let k = ident(&r.kind);
                            format!("{{\n                let c = first_bit(&{c}, s + 1).unwrap_or(n);\n                let last = c - 1;\n{}                set(&mut lw_o_{k}, s, s + 1);\n                set(&mut lw_f_{k}, s, c);\n                set(&mut lw_{h}, s + 1, c);\n                last\n            }}", indent(&tests, "                "), h = ident(&self.hidden))
                        } else if r.outside {
                            // To its closer, or the file's end, outside it.
                            if tests.is_empty() {
                                format!("first_bit(&{c}, s + 1).unwrap_or(n) - 1")
                            } else {
                                format!("{{\n                let c = first_bit(&{c}, s + 1).unwrap_or(n);\n                let last = c - 1;\n{}                last\n            }}", indent(&tests, "                "))
                            }
                        } else {
                            let found = self.closer_last(r, &[])?;
                            let some = if tests.is_empty() { found } else { format!("{{\n                    let last = {found};\n{}                    last\n                }}", indent(&tests, "                    ")) };
                            let some = self.template_close(&r.kind, some)?;
                            let some = if self.walk_writes { with_walk_writes(&some, &r.kind, &self.hidden, None) } else { some };
                            let some = if !(self.keeps_close(*row, rule) || scan_close) { some } else { with_close(&some) };
                            let search = self.closer_from(r, &format!("s + {}", r.opens), false)?;
                            format!("match {search} {{\n                Some(c) => {some},\n                None => {none}\n            }}")
                        };
                        if rs.len() == 1 {
                            code = one;
                        } else {
                            let _ = write!(code, "{}if {o} {{\n                {}\n            }} ", if i == 0 { "" } else { "else " }, indent(&one, "    ").trim_start());
                        }
                    }
                    if rs.len() > 1 {
                        code.push_str("else {\n                refused = true;\n                break;\n            }");
                    }
                    (format!("read {}", rs.iter().map(|r| r.kind.as_str()).collect::<Vec<_>>().join(" | ")), code)
                }
                Some(TokenRule::ReadParts(rs, parts)) => {
                    let r = Self::row_region(start, rs).ok_or_else(|| format!("tier 1 as Rust: `{kind}`'s row reads no one region"))?.clone();
                    let c = self.val(&r.closers())?;
                    let found = self.closer_last(&r, &parts.closes)?;
                    // Tier 2's span of the token (`span`): its closer and its last byte, of the bytes.
                    if let Some(k) = self.opens.as_ref().and_then(|o| o.iter().position(|(q, _, _)| *q == r.kind)) {
                        let search = self.closer_from(&r, &format!("s + {}", r.opens), false)?;
                        let open = self.val(&r.opener)?;
                        self.t2_spans.push((k, r.kind.clone(), open, search, found.clone()));
                    }
                    let tests = self.region_tests(&r.kind);
                    let found = if tests.is_empty() { found } else { format!("{{\n                    let last = {found};\n{}                    last\n                }}", indent(&tests, "                    ")) };
                    let found = self.template_close(&r.kind, found)?;
                    let found = if self.walk_writes {
                        let own = self.closer_last(&r, &[])?;
                        let token = self.closer_last(&r, &parts.closes)?;
                        with_walk_writes(&found, &r.kind, &self.hidden, (own != token).then_some(format!("({own})")).as_deref())
                    } else {
                        found
                    };
                    let found = if !(self.keeps_close(*row, rule) || scan_close) { found } else { with_close(&found) };
                    let search = self.closer_from(&r, &format!("s + {}", r.opens), false)?;
                    let _ = &c;
                    let read = format!("match {search} {{\n                Some(c) => {found},\n                None => {{\n                    refused = true;\n                    break;\n                }}\n            }}");
                    // Past a `prefix` (a string's letters): the region read from its opener, the record from the start.
                    let read = match &parts.prefix {
                        Some(_) => format!("{{\n                let s = first_bit(&{}, s).unwrap_or(s);\n                {}\n            }}", self.val(&Expr::Name(format!("o_{}", r.kind)))?, indent(&read, "    ").trim_start()),
                        None => read,
                    };
                    (format!("read {} parts, to its closer", r.kind), read)
                }
                None => match last {
                    Some(l) => (format!("last {}", show(l)), format!("first_bit(&{}, s).unwrap_or(s)", self.val(l)?)),
                    None => ("one byte".to_owned(), "s".to_owned()),
                },
                Some(TokenRule::Inside(..)) => unreachable!(),
            };
            // `check KIND = G`: the token's bytes must be `G`'s match, as the lean lexer reads a number by its grammar;
            // one that is not sends the file to tree-sitter.
            let (how, l) = match x.stmts.iter().find_map(|t| match t {
                Stmt::Check { kind: k, body } if k == kind => Some(body),
                _ => None,
            }) {
                Some(body) => {
                    let f = ident(kind);
                    if !pair_fns.contains(&format!("fn check_{f}(")) {
                        pair_fns.push_str(&crate::bitlex_check_rust::Checks::new(x.stmts, "tier 1 as Rust").check_fn(&f, kind, body, false)?);
                    }
                    (format!("{how}, checked"), format!("{{
                let l = {l};
                if check_{f}(&src[s..]) != Some(l + 1 - s) {{
                    refused = true;
                    break;
                }}
                l
            }}"))
                }
                None => (how, l),
            };
            let row_shape: Option<String> = match rule {
                Some(TokenRule::Run(r)) if l == format!("run_last(&{}, s)", self.val(r)?) => Some(format!("run {}", self.val(r)?)),
                Some(TokenRule::Pairs { .. }) if l == format!("pair_{row}(src, s)") && pair_rows.iter().any(|(f, _)| *f == format!("pair_{row}")) => Some(format!("pairs pair_{row}")),
                Some(TokenRule::Pair(p)) if l == format!("s + usize::from(bit(&{}, s))", self.val(p)?) => Some(format!("pair {}", self.val(p)?)),
                None | Some(TokenRule::Pair(Expr::Empty)) if l == "s" => Some("one".to_owned()),
                _ => None,
            };
            // Its kind's extra bits; its marks' token tests.
            let extra = extras.contains(&kind);
            let mut bits = 0u32;
            if extra {
                if let Some((b, _)) = x.extra_bits.first() {
                    bits |= 1 << b;
                }
                for (b, k) in x.extra_bits.iter().skip(1) {
                    if k == kind {
                        bits |= 1 << b;
                    }
                }
            }
            let mut hits = String::new();
            // Its kind's assumptions (`in KIND`, decision 0607), over its token's bytes.
            let these: Vec<(&str, &Expr)> = x.assumed.iter().filter(|a| a.0.as_ref() == Some(kind)).map(|a| (a.1.as_str(), &a.2)).collect();
            for (tk, after, test, v, least, bit) in &tests {
                if tk != kind {
                    continue;
                }
                let ever = if *least == 1 && matches!(test, TokenTest::Count) { run_terms(v, rule, kind, x.assumed, &self.defs) } else { None };
                let v = if these.is_empty() || !self.regional(v) { v.clone() } else { simplify_all(substitute(v, &these, &self.defs)) };
                let v = self.row_val(&v, rule)?;
                let holds = match test {
                    TokenTest::Count if let Some(m) = ever => format!("ever_in(&{v}, s, l, {m:#b})"),
                    TokenTest::Count => format!("count_in(&{v}, s, l) >= {least}"),
                    TokenTest::Run => format!("l + 1 - s >= {least} && first_clear(&{v}, s, s + {least}).is_none()"),
                    TokenTest::All => format!("l + 1 - s >= {least} && first_clear(&{v}, s, l + 1).is_none()"),
                };
                let at = if *after { 16 + u32::from(*bit) } else { u32::from(*bit) };
                let _ = write!(hits, "            if {holds} {{\n                hits |= 1 << {at};\n            }}\n");
                if let Some(TokenRule::RunOnce(_, d)) = rule
                    && !*after
                    && matches!(test, TokenTest::Count)
                    && *least == 1
                    && v == self.val(d)?
                {
                    once_asks.push((kind.clone(), *bit));
                }
                test_asks.push((*bit, *after, kind.clone(), holds));
            }
            // The gap masks the loop keeps, over a token of code's bytes after its start.
            if !matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                let tail = self.row_tail_bytes(kind, rule, last);
                for (j, a) in accs.iter().enumerate() {
                    let at = self.bytes_at(&a.code, 0, &mut HashMap::new());
                    if (0..256).any(|i| at[i] && tail[i]) {
                        let v = self.val(&a.code)?;
                        let _ = writeln!(hits, "            tail_{j} = any_in(&{v}, s + 1, l);");
                        tails.insert(j);
                    }
                }
            }
            // The fills the loop keeps that open after this token.
            for i in 0..self.spans.len() {
                let sp = &self.spans[i];
                if !sp.ends_at.is_empty() {
                    // Its end is a later token's start: open to it, checked there.
                    for (r, cond) in &sp.opens_at {
                        if r == row {
                            let _ = write!(hits, "            // `{}`: from the byte after `{}`, to the next of `{}`, a token's start.\n            if {cond} {{\n                span_{i} = (l + 1, usize::MAX);\n            }}\n", sp.f, show(&sp.t), show(&sp.e));
                        }
                    }
                    continue;
                }
                let stop = self.val(&self.spans[i].e.clone())?;
                let sp = &self.spans[i];
                for (r, cond) in &sp.opens_at {
                    if r != row {
                        continue;
                    }
                    let _ = write!(hits, "            // `{}`: from the byte after `{}`, to the next of `{}`.\n            if {cond} {{\n                let c = first_bit(&{stop}, l + 2).unwrap_or(n);\n", sp.f, show(&sp.t), show(&sp.e));
                    for (why, t) in &sp.open {
                        let _ = write!(hits, "                // {why}\n                if {t} {{\n                    refused = true;\n                    break;\n                }}\n");
                    }
                    let _ = write!(hits, "                span_{i} = (l + 1, c);\n            }}\n");
                }
            }
            // An at-ends mask the prover did not prove: a test build checks it holds at no byte
            // of a token but a region token's last.
            let region_row = matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..)));
            for (m, proved) in self.x.assumed_ends {
                if *proved {
                    continue;
                }
                let v = self.val(&Expr::Name(m.clone()))?;
                let to = if region_row { "l - 1" } else { "l" };
                let _ = write!(hits, "            // `assume … at ends {m}`, not proved: a test build checks it.\n            #[cfg(feature = \"test-hooks\")]\n            assert!(!any_in(&{v}, at, {to}), \"assume {m} at ends, by byte {{l}}\");\n");
            }
            // The fills the loop keeps, at this token's last byte.
            for (i, f) in self.fills.iter().enumerate() {
                if let Some((_, fl, xl)) = f.rows.iter().find(|r| r.0 == *row) {
                    if !f.only_x {
                        let _ = writeln!(hits, "            fill_{i} = {fl};");
                    }
                    if f.prev {
                        let _ = writeln!(hits, "            xl_{i} = {xl};");
                    }
                }
            }
            // The escapes over the token's bytes after its first.
            for (why, r, t) in &self.tail_checks {
                if r == row {
                    let _ = write!(hits, "            // {why}: over the token's bytes after its first.\n            if {t} {{\n                refused = true;\n                break;\n            }}\n");
                }
            }
            // The escapes outside the regions, over a token of code's bytes: at its first byte and
            // over the bytes after, where each may hold among the bytes about it.
            if !region_row {
                let sb = self.bytes_at(start, 0, &mut HashMap::new());
                let sb: [bool; 256] = std::array::from_fn(|i| sb[i] && !self.skipped[i]);
                let tb = self.row_tail_bytes(kind, rule, last);
                let in_token: [bool; 256] = std::array::from_fn(|i| sb[i] || tb[i]);
                let mut at_tail = Ctx::of(tb);
                at_tail.0[3] = in_token.into();
                // The row's run's terms: the masks whose last byte is its token's last (`anchor`).
                let run_terms: Vec<String> = match rule {
                    Some(TokenRule::Run(r) | TokenRule::RunOnce(r, _)) => or_names(r),
                    _ => Vec::new(),
                };
                for (why, v, e, at, facs) in &self.code_checks.clone() {
                    let first = self.may_hold(e, &Ctx::of(sb));
                    let after = (0..256).any(|i| tb[i]) && self.may_hold(e, &at_tail);
                    let test = match (first, after) {
                        (false, false) => None,
                        (true, false) => Some(format!("bit(&{v}, s)")),
                        (false, true) => Some(format!("any_in(&{v}, s + 1, l)")),
                        (true, true) => Some(format!("any_in(&{v}, s, l)")),
                    };
                    // One anchored at a run's last byte (`anchor`): tested there, once, in the rows whose run that is,
                    // as the lean lexer's number reader refuses at the number's end. Elsewhere it holds at none of a
                    // token's bytes: not proved, a test build checks it.
                    // One at a row's start (a factor is its `start`): at a token's first byte, the start of that row's token
                    // alone, as the lean lexer reads an operator from its first byte. Other rows' tokens start no such
                    // token: not proved, a test build checks it.
                    if let Some(f) = facs.iter().find(|f| row_starts.contains(f)) {
                        if f == start {
                            // The row holds its start at `s`: the escape's other factors there.
                            let rest = facs.iter().filter(|g| *g != f).fold(Expr::Not(Box::new(Expr::Empty)), |a, g| Expr::And(Box::new(a), Box::new(g.clone())));
                            let r = self.row_val(&simplify_all(rest), rule)?;
                            let _ = write!(hits, "            // {why}: at the token's first byte\n            if bit(&{r}, s) {{\n                refused = true;\n                break;\n            }}\n");
                        } else if let Some(t) = test {
                            let _ = write!(hits, "            // {why}: at no byte of this token (it holds at another's start), not proved: a test build checks it.\n            #[cfg(feature = \"test-hooks\")]\n            assert!(!({t}), \"escape at a token not its start's: {}\");\n", why.replace('"', "'").replace('\\', ""));
                        }
                        continue;
                    }
                    if let Some((ys, off)) = at {
                        if ys.iter().any(|y| run_terms.contains(y)) {
                            // Its masks as the token's kind's assumptions read them (`in KIND`, as its run): a test build
                            // checks the test so read against the rule's where an assumption is not proved.
                            // The check is made of the masks in place (`in_region`): each assumed mask so made is
                            // replaced where it is a part of it.
                            let read = self.kind_read(kind, e, true);
                            let proved = self.x.assumed.iter().filter(|a| a.0.as_deref() == Some(kind)).all(|a| a.3);
                            let w = if read == *e { v.clone() } else { self.row_val(&read, rule)? };
                            let byte = match off {
                                0 => "l".to_owned(),
                                k if *k > 0 => format!("l + {k}"),
                                k => format!("l - {}", -k),
                            };
                            let guard = match off {
                                0 => String::new(),
                                k if *k > 0 => format!("l + {k} < n && "),
                                k => format!("l >= {} && ", -k),
                            };
                            if w != *v && !proved {
                                let _ = write!(hits, "            // {why}, as `{kind}`'s assumptions read it: not proved, a test build checks it.\n            #[cfg(feature = \"test-hooks\")]\n            assert!(!({guard}true) || ({v}[({byte}) / 64] >> (({byte}) % 64) & 1 == 1) == bit(&{w}, {byte}), \"assume in {kind}: {} at byte {{l}}\");\n", why.replace('"', "'").replace('\\', ""));
                            }
                            let at = format!("{guard}bit(&{w}, {byte})");
                            let _ = write!(hits, "            // {why}: at the token's end, where it may hold\n            if {at} {{\n                refused = true;\n                break;\n            }}\n");
                        } else if let Some(t) = test {
                            let _ = write!(hits, "            // {why}: at no byte of this token (it holds at a run's end), not proved: a test build checks it.\n            #[cfg(feature = \"test-hooks\")]\n            assert!(!({t}), \"escape at a token not its anchor's: {}\");\n", why.replace('"', "'").replace('\\', ""));
                        }
                        continue;
                    }
                    let Some(test) = test else { continue };
                    let _ = write!(hits, "            // {why}\n            if {test} {{\n                refused = true;\n                break;\n            }}\n");
                }
            }
            for t in &token_escapes {
                let Stmt::TokenEscape { why, kind: tk, test, expr, least } = t else { continue };
                if tk != kind {
                    continue;
                }
                let ever = if *least == 1 && matches!(test, TokenTest::Count) { run_terms(expr, rule, kind, x.assumed, &self.defs) } else { None };
                let v = self.row_val(expr, rule)?;
                let holds = match test {
                    TokenTest::Count if let Some(m) = ever => format!("ever_in(&{v}, s, l, {m:#b})"),
                    TokenTest::Count => format!("count_in(&{v}, s, l) >= {least}"),
                    TokenTest::Run => format!("l + 1 - s >= {least} && first_clear(&{v}, s, s + {least}).is_none()"),
                    TokenTest::All => format!("l + 1 - s >= {least} && first_clear(&{v}, s, l + 1).is_none()"),
                };
                let _ = write!(hits, "            // {why}\n            if {holds} {{\n                refused = true;\n                break;\n            }}\n");
            }
            let _ = &st;
            // The escapes at a token's start that may hold at this row's, as its bytes read them.
            let mut first_tests: Vec<(String, String)> = Vec::new();
            let sb = self.bytes_at(start, 0, &mut HashMap::new());
            let sb: [bool; 256] = std::array::from_fn(|i| sb[i] && !self.skipped[i]);
            for (why, e, at) in self.start_checks.clone() {
                if !(0..256).any(|i| sb[i] && at[i]) {
                    continue;
                }
                self.start_in = Some(sb);
                let t = self.at_start(&e);
                self.start_in = None;
                let Some(t) = t? else { return Err(format!("tier 1 as Rust: the escape `{why}` at a start of `{kind}`")) };
                if t != "false" {
                    first_tests.push((why, t));
                }
            }
            let tail = if matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..))) { [true; 256] } else { self.row_tail_bytes(kind, rule, last) };
            // A read that resumes a string's record (decision 0600): no record, its last the open
            // one's, which a close at its template keeps open, as the lean lexer's string reader
            // goes on after the template's code; then the loop on past it, as after a record.
            let resume = match rule {
                Some(TokenRule::ReadParts(rs, _)) if rs.iter().all(|r| r.resumes) && reader_row.is_none() => {
                    let again = match rs.first().and_then(|r| r.or.clone()) {
                        // Closed at its quote: the string ended, and no template is open (`template`).
                        // With a level, the string ended: its record off the open ones, and the template around it goes on.
                        Some((c2, _)) if self.level.is_some() => format!("if !bit(&{}, close) {{\n                        opened -= 1;\n                        (template, level) = if depth > 0 {{\n                            depth -= 1;\n                            frames[depth]\n                        }} else {{\n                            (usize::MAX, 0)\n                        }};\n                    }}", self.val(&c2)?),
                        // The row's own region's string (`tail | rtail`: one a row).
                        Some((c2, _)) => match (self.nest.clone(), Self::row_region(start, rs).and_then(|r| r.after.first()).and_then(|a| self.kinds.iter().position(|q| q.kind == *a))) {
                            // With a nest the `}` closed its template's level (before the row); a
                            // close at its `$` opens its string's next.
                            (Some((_, _, d, _)), Some(q)) => format!("if {} {{\n                        if depth == {d} {{\n                            refused = true;\n                            break 'tokens;\n                        }}\n                        nest[depth] = {q};\n                        depth += 1;\n                        template = {q};\n                    }} else {{\n                        opened -= 1;\n                    }}", match Self::row_region(start, rs).and_then(|r| self.sigil_ends.get(&r.kind)) {
                                Some(&(_, two)) => format!("template_at(src, n, close, {two})"),
                                None => format!("bit(&{}, close)", self.val(&c2)?),
                            }),
                            _ => format!("if !bit(&{}, close) {{\n                        opened -= 1;\n                        template = usize::MAX;\n                    }}", self.val(&c2)?),
                        },
                        None => "opened -= 1;".to_owned(),
                    };
                    // Its bytes are a region token's, out of the code the loop keeps (`code_l`), as a record's are.
                    let code_l = if self.code_after.is_empty() { "" } else { "            clear(&mut code_l, s, l);\n" };
                    Some(format!("            // Resumes the open string's record: no record of its own.\n            match opened {{\n                0 => {{\n                    refused = true;\n                    break;\n                }}\n                _ => {{\n                    // SAFETY: record `held[opened - 1]` is written (`< len`).\n                    unsafe {{ (*out.add(held[opened - 1])).last = l as u32 }};\n                    {again}\n                }}\n            }}\n{code_l}            at = l + 1;\n            if at >= base + 64 {{\n                b = at / 64;\n                continue 'tokens;\n            }}\n            firsts &= !0u64 << (at - base);\n            continue;\n        }}"))
                }
                _ => None,
            };
            // In one pass (decision 0619): a token whose byte after it is in a block stage 1 has not made is read
            // again once it has made more (its distance from the token's block, again), as is one the blocks made so
            // far refuse; the token changed nothing yet.
            let (l, pause) = if fused {
                (pause_refusals(&made_searches(&l)), "            // The byte after the token in a block stage 1 has not made: it makes more, and the token is read again.\n            if l + 1 >= 64 * made && made < nw {\n                wait = (2 * made - b).min(nw);\n                continue 'pass;\n            }\n".to_owned())
            } else {
                (l, String::new())
            };
            // The counts in the token loop, at a token of code whose bytes may hold its: its bits in the token's bytes,
            // in order.
            let mut scans = region_scans;
            if !matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                for (name, u, both, max, _) in token_scans.iter().filter(|c| (0..256).any(|i| (sb[i] || tail[i]) && c.4[i])) {
                    let _ = write!(scans, "            // scan {name}: its bits in the token's bytes, all of them code\n            let mut q = s;\n            while let Some(i) = first_in(&{both}, q, l) {{\n                if bit(&{u}, i) {{\n                    c_{name} += 1;\n                    if c_{name} > {max} {{\n                        refused = true;\n                        break;\n                    }}\n                }} else {{\n                    c_{name} = c_{name}.saturating_sub(1);\n                }}\n                q = i + 1;\n            }}\n", name = ident(name));
                }
            }
            let word = !extra && x.words.iter().any(|w| w.first().is_some_and(|&c| sb[usize::from(c)]) && w[1..].iter().all(|&c| tail[usize::from(c)]));
            // A region open at the file's end (`open K`): `K`'s record, no word, no marks, none of the tests.
            let (decl, k, extra_is, hits) = match &open_k {
                Some(o) => ("            let mut open_bad = false;\n".to_owned(), if *o == k { k } else { format!("if open_bad {{ {o} }} else {{ {k} }}") }, if extra { "!open_bad".to_owned() } else { "false".to_owned() }, if hits.is_empty() { hits } else { format!("            if !open_bad {{\n{}            }}\n", indent(&hits, "    ")) }),
                None => (String::new(), k, extra.to_string(), hits),
            };
            row_ids.push((kind.clone(), extra, bits, sb, self.kind_of(*row)));
            // A region's token (a string, a character, a name in backticks): none of its bytes is code (`code_at`). Its
            // kinds: its own, or each of its first bytes' (`KINDS`).
            if !extra {
                let ks: Vec<u32> = match x.row_kinds.get(*row).copied().flatten() {
                    Some(k) => vec![u32::from(k)],
                    None => (0..256).filter(|&b| sb[b]).map(|b| u32::from(x.kinds[b])).collect(),
                };
                if matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..))) {
                    region_kinds.extend(ks);
                } else {
                    other_kinds.extend(ks);
                }
            }
            row_shapes.push(row_shape);
            let start_read = {
                let these: Vec<(&str, &Expr)> = x.assumed.iter().filter(|a| a.0.as_ref() == Some(kind)).map(|a| (a.1.as_str(), &a.2)).collect();
                if these.is_empty() { start.clone() } else { substitute(&start, &these, &self.defs) }
            };
            // A template's code's brackets, in a token of code whose bytes may hold one.
            if let Some(rc) = &reader_code
                && reader_row.is_none()
                && !matches!(rule, Some(TokenRule::Read(_) | TokenRule::ReadParts(..)))
                && (0..256).any(|i| (sb[i] || tail[i]) && rc.level_bytes[i])
            {
                scans.push_str(&rc.level);
            }
            let sb = if picked { [false; 256] } else { sb };
            row_arms.push(RowArm { resume, word, open: open_k.is_some(), row: *row, first: sb, tail, starts: first_tests, start: if picked { Expr::Empty } else { start.clone() }, start_read: if picked { Expr::Empty } else { start_read }, check, body: format!("{{\n            // `{kind}`: {how}\n{decl}            //~defs\n            //~spans\n            let l = {l};\n            let l = l.max(s);\n{pause}{scans}            //~passed\n{hits}            (l, {k}, {extra_is}, "), bits });
        }
        // Each gap mark's bit at a grammar token, and at an extra the marks it keeps of its own gap.
        let mut gap_code = String::new();
        let mut own_code = String::new();
        // The same where tier 2 asks the one-byte gap marks (`asked`) of the bytes: only the token tests' hits of them.
        let mut gap_asked = String::new();
        let mut asked: Vec<(u8, u8, String, String)> = Vec::new();
        // The same where tier 2 asks the token tests too (`tested`): no hits; and each gap mark's `unless`, by its bit.
        let mut gap_tested = String::new();
        let mut unless_of: HashMap<u8, String> = HashMap::new();
        // The gap marks of one mask (one accumulator, one mask, one record test): tier 1 writes the bit of one with no
        // `unless after`, its carrier, and tier 2 asks the others of it and the word before where a rule reads one
        // (`DERIVED`, decision 0703), as the lean lexer gives a token one line-break flag (`nl`) and the lean parser
        // asks `asi` of it. Not a mark with token tests, an `else escape`, an extra's own bits, or one asked of the bytes.
        // An extra keeps a mark of its own gap where its carrier is an extra's too: there it is the carrier's bit (an extra's
        // own bits have no `unless after`), as `carried` reads them.
        let plain = |g: &Gap| !tests.iter().any(|t| t.5 == g.bit) && !unplaced_asks.iter().any(|u| u.0 == g.bit) && g.byte.is_none() && (g.acc.is_some() || g.mask.is_some() || g.rec.is_some());
        let key = |g: &Gap| format!("{:?} {:?} {:?}", g.mask, g.acc, g.rec);
        let mut derived: Vec<(u8, u8, String)> = Vec::new();
        // Each mask's carrier: its mark of the lowest bit with no `unless after`.
        let carrier = |g: &Gap| gaps.iter().filter(|c| plain(c) && c.unless.is_empty() && key(c) == key(g) && x.own >> c.bit & 1 == x.own >> g.bit & 1).map(|c| c.bit).min();
        for g in gaps.iter().filter(|g| plain(g)) {
            if let Some(c) = carrier(g).filter(|&c| c != g.bit) {
                derived.push((g.bit, c, if g.unless.is_empty() { String::new() } else { format!(" && !matches!(before, {})", g.unless.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(" | ")) }));
            }
        }
        // The gap marks tier 2 asks of the spans between the records where a rule reads one (`SPANNED`, decision 0703), as
        // the lean parser asks whether two tokens touch (`adjacent`) and whether a line breaks since the token before
        // (`asi`): a mark held since the record before by a set of the skipped bytes, at a start a test of the bytes
        // there (a token first on its line); or held since the grammar token before at every skipped byte and at every
        // extra (`apart`). Not a mark with token tests, an `else escape`, an extra's own, a derived one or a carrier.
        // Each extra's regions (a comment's row reads its region): the regions the loop opens at an extra's start.
        let extra_regions: Vec<Option<Vec<String>>> = extras
            .iter()
            .map(|e| {
                x.stmts.iter().rev().find_map(|st| match st {
                    Stmt::Token { kind, rule: Some(TokenRule::Read(rs)), .. } if kind == *e => Some(rs.iter().map(|r| r.kind.clone()).collect()),
                    Stmt::Token { kind, .. } if kind == *e => Some(Vec::new()),
                    _ => None,
                })
            })
            .collect();
        let extra_opens: Option<std::collections::BTreeSet<usize>> = match &self.opens {
            Some(o)
                if extra_regions.iter().all(|r| r.as_ref().is_some_and(|r| !r.is_empty()))
                    && !x.stmts.iter().any(|st| matches!(st, Stmt::Token { kind, rule: Some(TokenRule::Read(rs)), .. } if !extras.contains(&kind) && rs.iter().any(|r| extra_regions.iter().flatten().flatten().any(|e| *e == r.kind)))) => Some((0..o.len()).filter(|&k| extra_regions.iter().flatten().flatten().any(|r| *r == o[k].0)).collect()),
            _ => None,
        };
        // Whether `here` holds at the start of every extra and of nothing else: the disjunction of the extras' `open == K`.
        let only_extras = |here: &str| -> bool {
            let Some(eo) = &extra_opens else { return false };
            if eo.is_empty() {
                return false;
            }
            let flat: String = here.chars().filter(|c| *c != '(' && *c != ')').collect();
            let ks: Option<std::collections::BTreeSet<usize>> = flat.split("||").map(|p| p.trim().strip_prefix("open == ").and_then(|k| k.parse().ok())).collect();
            ks.as_ref() == Some(eo)
        };
        let at_bytes = bytes::Bytes::new(x.stmts, HashMap::new(), HashMap::new());
        let mut code_bytes = bytes::Bytes::new(x.stmts, HashMap::new(), HashMap::new());
        code_bytes.set_partial();
        code_bytes.code_fn = true;
        let mut spanned: Vec<(u8, String, String)> = Vec::new();
        for g in &gaps {
            if tests.iter().any(|t| t.5 == g.bit) || unplaced_asks.iter().any(|u| u.0 == g.bit) || g.byte.is_some() || g.mask.is_some() || x.own >> g.bit & 1 == 1 || derived.iter().any(|d| d.0 == g.bit || d.1 == g.bit) {
                continue;
            }
            let unless = if g.unless.is_empty() { String::new() } else { format!(" && !matches!(before, {})", g.unless.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(" | ")) };
            let ranges = |set: &[bool; 256]| -> Vec<(u32, u32)> {
                let mut rs: Vec<(u32, u32)> = Vec::new();
                for b in 0..256u32 {
                    if set[b as usize] {
                        match rs.last_mut() {
                            Some(r) if r.1 + 1 == b => r.1 = b,
                            _ => rs.push((b, b)),
                        }
                    }
                }
                rs
            };
            let ask = if let Some((j, _)) = &g.rec
                && let Some(set) = accs[*j].set.filter(|b| b.iter().any(|&x| x))
            {
                let mut at = Vec::new();
                for e in &g.rec_at {
                    match at_bytes.at(e, "s", 0) {
                        Ok(t) => at.push(t),
                        Err(_) => {
                            at.clear();
                            at.push(String::new());
                            break;
                        }
                    }
                }
                if at.iter().any(String::is_empty) {
                    continue;
                }
                let test = bytes::pattern_test("c", &ranges(&set));
                let test = match ranges(&set).as_slice() {
                    [(lo, hi)] if lo == hi => format!("(src[lo..fwd].contains(&{lo:#04x}) || src[back..s].contains(&{lo:#04x}))"),
                    _ => format!("(src[lo..fwd].iter().chain(&src[back..s]).any(|&c| {test}))"),
                };
                let at: String = at.iter().map(|t| format!(" && {t}")).collect();
                format!("{test}{at}")
            } else if let Some(j) = g.acc
                && g.rec.is_none()
                && accs[j].set == Some(skipped)
                && !tails.contains(&j)
                && only_extras(&accs[j].here)
            {
                "back < s || fwd > lo || x".to_owned()
            } else if let Some(j) = g.acc
                && g.rec.is_none()
                && accs[j].set.is_none()
                && !region_kinds.is_empty()
                && !region_kinds.iter().any(|k| other_kinds.contains(k))
                && let Ok(t) = code_bytes.at(&g.at, "q", 0)
            {
                // Its mask at each byte since the grammar token before's first, `code` asked of the records (`code_at`):
                // a fill tier 1 kept over the gap, read back from the bytes as the lean lexer reads a run.
                format!("(from..s).any(|q| {t})")
            } else {
                continue;
            };
            spanned.push((g.bit, format!("{ask}{unless}"), g.name.clone()));
        }
        for g in &gaps {
            if spanned.iter().any(|d| d.0 == g.bit) {
                let _ = writeln!(gap_code, "                // `{}`: tier 2 asks it of the spans between the records (`SPANNED`)", g.name);
                let _ = writeln!(gap_asked, "                // `{}`: tier 2 asks it of the spans between the records (`SPANNED`)", g.name);
                let _ = writeln!(gap_tested, "                // `{}`: tier 2 asks it of the spans between the records (`SPANNED`)", g.name);
                continue;
            }
            if derived.iter().any(|d| d.0 == g.bit) {
                let _ = writeln!(gap_code, "                // `{}`: its carrier's bit (`DERIVED`)", g.name);
                let _ = writeln!(gap_asked, "                // `{}`: its carrier's bit (`DERIVED`)", g.name);
                let _ = writeln!(gap_tested, "                // `{}`: its carrier's bit (`DERIVED`)", g.name);
                continue;
            }
            // `C.eq(k)`: the count's test, before the gap's.
            let (cq, cq_paren) = match &g.count {
                Some(c) => (format!("{c} && "), true),
                None => (String::new(), false),
            };
            let grp = |x: String| if cq_paren { format!("{cq}({x})") } else { x };
            let since = match (&g.mask, g.acc) {
                _ if let Some((j, a)) = &g.rec => match a {
                    None => format!("tested >> {} & 1 == 1 || {}", g.bit, grp(format!("rec_{j}"))),
                    Some(a) => format!("tested >> {} & 1 == 1 || {}", g.bit, grp(format!("rec_{j} && {a}"))),
                },
                (_, Some(j)) => format!("tested >> {0} & 1 == 1 || {1}", g.bit, grp(format!("acc_{j}{}", if accs[j].here == "false" { String::new() } else { format!(" || here_{j}") }))),
                (Some(m), None) => format!("tested >> {0} & 1 == 1 || {1}any_in(&{m}, from, s)", g.bit, cq),
                (None, None) => format!("tested >> {} & 1 == 1", g.bit),
            };
            let unless = if g.unless.is_empty() { String::new() } else { format!(" && !matches!(before, {})", g.unless.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(" | ")) };
            if !unless.is_empty() {
                unless_of.insert(g.bit, unless.clone());
            }
            let untested = match (&g.mask, g.acc, g.byte) {
                (_, _, Some(_)) | (None, None, None) => None,
                (_, Some(j), None) => Some(grp(format!("acc_{j}{}", if accs[j].here == "false" { String::new() } else { format!(" || here_{j}") }))),
                (Some(m), None, None) => Some(format!("{cq}any_in(&{m}, from, s)")),
            };
            if let Some(since) = untested {
                let _ = write!(gap_tested, "                // `{}`\n                if ({since}){unless} {{\n                    marks |= 1 << {};\n                }}\n", g.name, g.bit);
            }
            let _ = write!(gap_code, "                // `{}`\n                if ({since}){unless} {{\n                    marks |= 1 << {};\n                }}\n", g.name, g.bit);
            match g.byte {
                Some(b) => {
                    let _ = write!(gap_asked, "                // `{}`\n                // Its gap's byte tier 2 asks (`gap`): here only the token tests' hits.\n                if (tested >> {1} & 1 == 1){unless} {{\n                    marks |= 1 << {1};\n                }}\n", g.name, g.bit);
                    asked.push((g.bit, b, unless.clone(), g.name.clone()));
                }
                None => {
                    let _ = write!(gap_asked, "                // `{}`\n                if ({since}){unless} {{\n                    marks |= 1 << {};\n                }}\n", g.name, g.bit);
                }
            }
            if x.own >> g.bit & 1 == 1 {
                if let Some(j) = g.acc {
                    let here = if accs[j].here == "false" { String::new() } else { format!(" || here_{j}") };
                    let _ = write!(own_code, "                if {} {{\n                    marks |= 1 << {};\n                }}\n", grp(format!("rec_{j}{here}")), g.bit);
                } else if let Some(m) = &g.mask {
                    let _ = write!(own_code, "                if {cq}any_in(&{m}, from_record, s) {{\n                    marks |= 1 << {};\n                }}\n", g.bit);
                }
            }
        }
        // The token marks of the code: each its mask's bit at a record's first byte, and its word.
        // A mark of rows alone is decided by the row the dispatch picks, where every row decides it
        // (`row_marks`).
        let mut token_code = String::new();
        // The same with only the marks tier 2 reads (`tier2_reads`), and the bits of the others.
        let mut token_read = String::new();
        let mut unread = 0u32;
        let tests_of = |code: &mut String, read: &mut String, unread: &mut u32, test: &str, bit: u32| {
            let line = format!("        if {test} {{\n            marks |= 1 << {bit};\n        }}\n");
            code.push_str(&line);
            if x.tier2_reads.is_none_or(|r| r >> bit & 1 == 1) {
                read.push_str(&line);
            } else {
                *unread |= 1 << bit;
            }
        };
        let mut row_marks: Vec<(u32, Vec<usize>, Vec<usize>, String)> = Vec::new();
        for (bit, mask, w) in x.token_bits {
            let starts = |rs: &[usize]| rs.iter().filter_map(|&r| rows.iter().find(|q| q.0 == r)).filter_map(|(_, s)| if let Stmt::Token { start, .. } = s { Some(start.clone()) } else { None }).reduce(|a, b| Expr::Or(Box::new(a), Box::new(b)));
            let word = if *w == 0 { String::new() } else { format!("word == {w}") };
            let at = match mask {
                CodeMask::Zero => continue,
                CodeMask::WordAlone => None,
                CodeMask::Rows(a, b) => {
                    let Some(e) = starts(a) else { continue };
                    let e = match starts(b) {
                        Some(g) => Expr::And(Box::new(e), Box::new(g)),
                        None => e,
                    };
                    Some(match self.at_start(&e)? {
                        Some(t) => t,
                        None => format!("bit(&{}, s)", self.val(&e)?),
                    })
                }
            };
            if at.as_deref() == Some("false") {
                continue;
            }
            let at = at.filter(|t| t != "true");
            let test = [at, (!word.is_empty()).then_some(word)].into_iter().flatten().collect::<Vec<_>>().join(" && ");
            if test.is_empty() {
                return Err(format!("tier 1 as Rust: token mark bit {bit} holds at every record"));
            }
            if let CodeMask::Rows(a, b) = mask
                && *w == 0
            {
                row_marks.push((u32::from(*bit), a.clone(), b.clone(), test));
                continue;
            }
            tests_of(&mut token_code, &mut token_read, &mut unread, &test, u32::from(*bit));
        }
        // The masks tier 2 reads (`readers`), as `plan_fields` made them.
        let mut fields: Vec<String> = Vec::new();
        let mut fields_init = String::new();
        for (f, v) in &field_plan {
            fields.push(f.clone());
            let _ = writeln!(fields_init, "            {f}: {v},");
        }
        let mut fw_decl = String::new();
        if self.walk_writes {
            let _ = writeln!(fw_decl, "    // The regions' masks as the walk makes them (`regions`), written as the loop reads each region: its opener, its\n    // fill to its closer, and the bytes it hides.\n    let mut lw_{} = vec![0u64; nw];", ident(&self.hidden));
            for r in &self.kinds {
                let _ = writeln!(fw_decl, "    let mut lw_o_{0} = vec![0u64; nw];\n    let mut lw_f_{0} = vec![0u64; nw];", ident(&r.kind));
            }
        }
        // The region a token's start opens, as the walk opens them (`regions`): the first declared whose
        // opener holds there, a kind `after` others where the region opened last of those with none is one.
        let mut open_code = String::new();
        // A count a gap mark reads (`C.eq(k)`): as it is after the token before, before this token's bytes count.
        for (name, ..) in &token_scans {
            let c = ident(name);
            if gaps.iter().any(|g| g.count.as_deref().is_some_and(|q| q.contains(&format!("g_{c} ")))) {
                let _ = write!(open_code, "        // The count `{name}` over the gap: as the token before left it.\n        let g_{c} = c_{c};\n");
            }
        }
        let (tables, picks, chains, row_opens) = self.dispatch(&row_arms)?;
        // Each mark of rows, at the row picked: a row of a set starts where the row picked is one,
        // and may where one is after it in a group's chain it is in (those before it do not start).
        for (bit, a, b, test) in &row_marks {
            let of = |p: usize, set: &[usize]| -> Option<bool> {
                if set.contains(&row_arms[p].row) {
                    return Some(true);
                }
                let after = chains.iter().filter(|c| c.contains(&p)).any(|c| c.iter().skip_while(|&&q| q != p).skip(1).any(|&q| set.contains(&row_arms[q].row)));
                if after { None } else { Some(false) }
            };
            let each: Vec<Option<bool>> = (0..row_arms.len()).map(|p| {
                let (x, y) = (of(p, a), if b.is_empty() { Some(true) } else { of(p, b) });
                match (x, y) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                }
            }).collect();
            if each.iter().all(Option::is_some) {
                for (p, v) in each.iter().enumerate() {
                    if *v == Some(true) {
                        row_arms[p].bits |= 1 << bit;
                    }
                }
            } else {
                tests_of(&mut token_code, &mut token_read, &mut unread, test, *bit);
            }
        }
        if let Some((o, c, _)) = &self.level
            && reader_code.is_none()
        {
            // The level before the token (a tail opens at 0), then the token's own bracket: the walk's, whose `deep` refuses a file it cannot count.
            let _ = write!(open_code, "        // The level of the template's code before the token: a tail opens only at 0.\n        let flat = level == 0;\n        if template != usize::MAX {{\n            if bit(&{o}, s) {{\n                level = level.saturating_add(1);\n            }} else if !flat && bit(&{c}, s) {{\n                level -= 1;\n            }}\n        }}\n");
        }
        open_code.push_str(GROUP_LINE);
        if self.opens.is_some() && !picks.fused && reader_code.is_none() {
            let _ = write!(open_code, "        // The region a token here opens, as the walk opens them: the first declared whose opener holds, a kind after others where the string the template is in (`template`) is one; of those whose opener may be the byte's.\n        let open = match group {{\n{}            _ => usize::MAX,\n        }};\n", picks.open);
        }
        // The counts the loop keeps, before the token: a gap's value of each (a gap mark's `C.frame`, past 0 where the
        // frame is open); then the region opener the token is, if one counts it.
        for (name, ..) in &token_scans {
            if frame_reads.iter().any(|n| n == name) {
                let _ = writeln!(open_code, "        let cb_{0} = c_{0};", ident(name));
            }
        }
        // Fused, the region a token opens is its row's: each row's arm steps the counts (below).
        for (name, t, up, max) in scan_starts.iter().filter(|_| !picks.fused) {
            let name = ident(name);
            if *up {
                let _ = write!(open_code, "        if {t} {{\n            c_{name} += 1;\n            if c_{name} > {max} {{\n                refused = true;\n            }}\n        }}\n");
            } else {
                let _ = write!(open_code, "        if {t} {{\n            c_{name} = c_{name}.saturating_sub(1);\n        }}\n");
            }
        }
        let mut span_decl = String::new();
        let mut span_after = String::new();
        // A span whose stop is a region's opener that the file ends in: its checks to the end.
        for (i, sp) in self.spans.iter().enumerate() {
            if sp.ends_at.is_empty() || sp.open.is_empty() {
                continue;
            }
            let mut t1 = String::new();
            for (why, t) in &sp.open {
                let _ = write!(t1, "        // {why}\n        if {t} {{\n            refused = true;\n        }}\n");
            }
            let _ = write!(span_after, "    // `{}` open at the file's end: to it.\n    if !refused && span_{i}.0 != usize::MAX && span_{i}.1 == usize::MAX {{\n        let (l, c) = (span_{i}.0 - 1, n);\n        let _ = (l, c);\n{t1}    }}\n", sp.f);
        }
        let mut acc_after = String::new();
        // The gap masks the loop keeps.
        // An accumulator no mark tier 1 writes reads (each asked by tier 2), none.
        let acc_live: Vec<bool> = (0..accs.len()).map(|j| accs[j].own || tails.contains(&j) || gaps.iter().any(|g| !spanned.iter().any(|d| d.0 == g.bit) && (g.acc == Some(j) || g.rec.as_ref().is_some_and(|r| r.0 == j)))).collect();
        for (j, a) in accs.iter().enumerate() {
            if !acc_live[j] {
                continue;
            }
            let what = &a.what;
            let _ = writeln!(span_decl, "    // Whether a gap mask (`{what}`) held since the grammar token before{}.\n    let mut acc_{j} = false;{}", if a.own { ", and since the record before" } else { "" }, if a.own { format!("\n    let mut rec_{j} = false;") } else { String::new() });
            if let Some(g) = &a.gap {
                let _ = write!(open_code, "        // The skipped bytes before the token, for the gap masks (none where there are none).\n        if {g} {{\n            acc_{j} = true;\n{}        }}\n", if a.own { format!("            rec_{j} = true;\n") } else { String::new() });
            }
            if a.here != "false" {
                if picks.fused {
                    // Each row's, as its region reads it.
                    let _ = writeln!(open_code, "        let here_{j}: bool;");
                } else {
                    let _ = writeln!(open_code, "        let here_{j} = {};", a.here);
                }
            }
            if tails.contains(&j) {
                let _ = writeln!(open_code, "        let mut tail_{j} = false;");
            }
            let tail = if tails.contains(&j) { format!("tail_{j}") } else { "false".to_owned() };
            let held = if a.here == "false" { format!("acc_{j}") } else { format!("(acc_{j} || here_{j})") };
            let now = if tail == "false" { format!("extra && {held}") } else { format!("if extra {{ {held} || {tail} }} else {{ {tail} }}") };
            let _ = write!(acc_after, "        // The gap mask `{what}`: on after a token the grammar skips; else from this token's bytes after its start.\n        acc_{j} = {now};\n{}", if a.own { format!("        rec_{j} = {tail};\n") } else { String::new() });
        }
        // The fills the loop keeps: each its first byte and its end (`usize::MAX`: none open), the
        // escapes at the starts in it, and at its end.
        if !self.spans.is_empty() || self.kinds.iter().any(|q| q.resumes) || self.region_counts {
            span_decl.push_str("    // The closer the region token read ends at, where a fill the loop keeps opens after it, or a read resumes a string's.\n    let mut close: usize;\n");
        }
        for (i, sp) in self.spans.iter().enumerate() {
            let _ = writeln!(span_decl, "    // `{}`'s first byte and the byte after it (none: `usize::MAX`).\n    let mut span_{i} = (usize::MAX, usize::MAX);", sp.f);
            let refuse = |why: &str, t: &str, pad: &str| if t == "true" { format!("{pad}// {why}\n{pad}refused = true;\n{pad}break;\n") } else { format!("{pad}// {why}\n{pad}if {t} {{\n{pad}    refused = true;\n{pad}    break;\n{pad}}}\n") };
            let mut here = String::new();
            for (why, t) in &sp.at_end {
                here.push_str(&refuse(why, t, "                "));
            }
            let mut passed = String::new();
            let mut after = String::new();
            for (why, t) in &sp.passed {
                passed.push_str(&refuse(why, t, "                "));
                let _ = if t == "true" { write!(after, "        // {why}\n        refused = true;\n") } else { write!(after, "        // {why}\n        if {t} {{\n            refused = true;\n        }}\n") };
            }
            let (mut first, mut rest) = (String::new(), String::new());
            for (why, f, r) in &sp.starts {
                if let Some(f) = f {
                    first.push_str(&refuse(why, f, "                "));
                }
                if let Some(r) = r {
                    rest.push_str(&refuse(why, r, "                "));
                }
            }
            let _ = (&here, &passed, &after, &first, &rest);
            let e = self.bytes_at(&sp.e.clone(), 0, &mut HashMap::new());
            for (p, arm) in row_arms.iter_mut().enumerate() {
                let opens = &row_opens[p];
                let fold = |t: &str| fold_open(t, opens);
                let refuse_at = |why: &str, t: &str, pad: &str| if t == "true" { format!("{pad}// {why}\n{pad}refused = true;\n{pad}break;\n") } else { format!("{pad}// {why}\n{pad}if {t} {{\n{pad}    refused = true;\n{pad}    break;\n{pad}}}\n") };
                let mut code = String::new();
                // Its end, at a token of a row that reads its stop's region: the checks over it,
                // from its first byte to the token's (`c`), then its end, before the starts' tests.
                if sp.ends_at.contains(&arm.row) {
                    let mut t1 = String::new();
                    for (why, t) in &sp.open {
                        t1.push_str(&refuse_at(why, t, "                "));
                    }
                    let _ = write!(code, "            if span_{i}.0 != usize::MAX && span_{i}.1 == usize::MAX && s >= span_{i}.0 {{\n                let (l, c) = (span_{i}.0 - 1, s);\n                let _ = (l, c);\n{t1}                span_{i}.1 = s;\n            }}\n");
                }
                // At the starts in it.
                let (mut f1, mut r1) = (String::new(), String::new());
                for (why, f, r) in &sp.starts {
                    if let Some(f) = f.as_deref().map(fold).filter(|t| t != "false") {
                        f1.push_str(&refuse_at(why, &f, "                "));
                    }
                    if let Some(r) = r.as_deref().map(fold).filter(|t| t != "false") {
                        r1.push_str(&refuse_at(why, &r, "                "));
                    }
                }
                if f1 == r1 && !f1.is_empty() {
                    let _ = write!(code, "            if s >= span_{i}.0 && s < span_{i}.1 {{\n{f1}            }}\n");
                } else if !f1.is_empty() || !r1.is_empty() {
                    let _ = write!(code, "            if s == span_{i}.0 && s < span_{i}.1 {{\n{f1}            }} else if s > span_{i}.0 && s < span_{i}.1 {{\n{r1}            }}\n");
                }
                // At its end, where its end byte is a first byte of the row's.
                if (0..256).any(|b| e[b] && arm.first[b]) {
                    let mut t1 = String::new();
                    for (why, t) in &sp.at_end {
                        let t = fold(t);
                        if t != "false" {
                            t1.push_str(&refuse_at(why, &t, "                "));
                        }
                    }
                    if !t1.is_empty() {
                        let c = if uses(&t1, "c") { format!("                let c = span_{i}.1;\n") } else { String::new() };
                        let _ = write!(code, "            if s == span_{i}.1 {{\n{c}{t1}            }}\n");
                    }
                }
                let at = arm.body.find("            //~spans\n").map_or(0, |k| k + "            //~spans\n".len());
                arm.body.insert_str(at, &code);
                // A token of the row's that covers its end.
                if (0..256).any(|b| e[b] && arm.tail[b]) {
                    let mut t1 = String::new();
                    for (why, t) in &sp.passed {
                        let t = fold(t);
                        if t != "false" {
                            t1.push_str(&refuse_at(why, &t, "                "));
                        }
                    }
                    if !t1.is_empty() {
                        let at = arm.body.find("            //~passed\n").map_or(0, |k| k + "            //~passed\n".len());
                        let c = if uses(&t1, "c") { format!("                let c = span_{i}.1;\n") } else { String::new() };
                        arm.body.insert_str(at, &format!("            // `{}`: this token covers its end.\n            if s < span_{i}.1 && span_{i}.1 <= l {{\n{c}{t1}            }}\n", sp.f));
                    }
                }
            }
        }
        for (p, arm) in row_arms.iter_mut().enumerate() {
            let opens = &row_opens[p];
            let mut code = String::new();
            // A row that resumes a string's record goes on to the next token before the record reads `here`.
            if picks.fused && arm.resume.is_none() {
                for (j, a) in accs.iter().enumerate() {
                    if a.here != "false" && acc_live[j] {
                        let _ = writeln!(code, "            here_{j} = {};", fold_open(&a.here, opens));
                    }
                }
            }
            // The counts stepped at the region opener this row is (`scan_starts`).
            for (name, t, up, max) in scan_starts.iter().filter(|_| picks.fused) {
                let t = fold_open(t, opens);
                let name = ident(name);
                match (t.as_str(), up) {
                    ("false", _) => {}
                    (_, true) => {
                        let _ = write!(code, "            if {t} {{\n                c_{name} += 1;\n                if c_{name} > {max} {{\n                    refused = true;\n                }}\n            }}\n");
                    }
                    (_, false) => {
                        let _ = write!(code, "            if {t} {{\n                c_{name} = c_{name}.saturating_sub(1);\n            }}\n");
                    }
                }
            }
            for (why, t) in &arm.starts {
                let t = if picks.fused || opens.len() == 1 { fold_open(t, opens) } else { t.clone() };
                if t != "false" {
                    let _ = write!(code, "            // {why}\n            if {t} {{\n                refused = true;\n                break;\n            }}\n");
                }
            }
            let at = arm.body.find("            //~spans\n").map_or(0, |k| k + "            //~spans\n".len());
            arm.body.insert_str(at, &code);
            // Fused, the row knows its region: it clears its own bytes of `code_l`.
            let clear = if picks.fused && !self.code_after.is_empty() { "            clear(&mut code_l, s, l);\n" } else { "" };
            arm.body = arm.body.replace("            //~spans\n", "").replace("            //~passed\n", "").replace("            //~code_l\n", clear);
            if picks.fused && uses(&arm.body, "open") {
                return Err(format!("tier 1 as Rust: row {} reads the region opened, which the rows' pick does not make", arm.row));
            }
        }
        let nest_step = match &self.nest {
            Some((o, c, d, _)) => format!("            // The nest: a bracket opens at a `{{` where a level is open; the innermost closes at a `}}` (a tail's row reads on past it).\n            if depth > 0 {{\n                if bit(&{o}, s) {{\n                    if depth == {d} {{\n                        refused = true;\n                        break;\n                    }}\n                    nest[depth] = usize::MAX;\n                    depth += 1;\n                    template = usize::MAX;\n                }} else if bit(&{c}, s) {{\n                    depth -= 1;\n                    template = if depth > 0 {{ nest[depth - 1] }} else {{ usize::MAX }};\n                }}\n            }}\n"),
            None => String::new(),
        };
        let branches = format!("{{\n            // The row: the first whose start holds, of those whose start may be the byte's.\n            let row = match group {{\n{}                _ => usize::MAX,\n            }};\n{nest_step}            match row {{\n{}                _ => {{\n                    // A byte no row takes: its group's tests, none of which holds.\n                    refused = true;\n                    break;\n                }}\n            }}\n        }}", picks.rows, row_arms.iter().enumerate().map(|(i, a)| format!("                {i} => {},\n", indent(&match &a.resume {
            // The body up to its record's tuple, then the resume.
            // Not fused, a row's bytes leave `code_l` after the row (`acc_after`), which a resume's
            // own `continue` passes by: it clears them itself (decision 0699).
            Some(r) => format!("{}{}{r}", a.body.rsplit_once("            (l, ").map_or(a.body.as_str(), |x| x.0), if !picks.fused && !self.code_after.is_empty() { "            clear(&mut code_l, s, l);\n" } else { "" }),
            None if a.open => {
                let or_none = |x: String| if x == "0" || x == "0x0" { x } else { format!("if open_bad {{ 0 }} else {{ {x} }}") };
                format!("{}{}, {})\n        }}", a.body, or_none(format!("{:#x}", a.bits)), or_none(if a.word { WORD_READ.to_owned() } else { "0".to_owned() }))
            }
            None => format!("{}{:#x}, {})\n        }}", a.body, a.bits, if a.word { WORD_READ } else { "0" }),
        }, "        ").trim_start())).collect::<String>());
        let mut fill_top = String::new();
        let mut fill_end = String::new();
        let nf = self.fills.len();
        let mut decl_of = vec![String::new(); nf];
        let mut formula_of = vec![String::new(); nf];
        for (i, f) in self.fills.iter().enumerate() {
            if f.only_x {
                // `X` alone: at the token before's last byte, and at the byte before the token.
                decl_of[i] = format!("    // `{}` at the last byte of the token before.\n    let mut xl_{i} = false;\n", self.brief(&f.x));
                let xs = match &f.xg {
                    _ if f.xg_all => format!("s > at || xl_{i}"),
                    Some(g) => format!("if s > at {{ bit(&{g}, s - 1) }} else {{ xl_{i} }}"),
                    None => format!("s == at && xl_{i}"),
                };
                formula_of[i] = xs.clone();
                let _ = writeln!(fill_top, "        // `{}` at the byte before the token.\n        let xs_{i} = {xs};", self.brief(&f.x));
                continue;
            }
            decl_of[i] = format!("    // `{}` at the last byte of the token before{}.\n    let mut fill_{i} = false;\n{}", f.shown, if f.prev { ", and its `X`" } else { "" }, if f.prev { format!("    let mut xl_{i} = false;\n") } else { String::new() });
            let (fs, xs, fgap) = match (f.prev, &f.xg) {
                _ if f.within.is_some() => (format!("fill_{i} && fs_{}", f.within.unwrap_or_default()), None, None),
                // A gap stops it, but where it starts at the gap's first byte and no byte after stops it.
                (true, None) if f.eg_all => (format!("if s > at {{ xl_{i} && s == at + 1 }} else {{ fill_{i} }}"), Some(format!("s == at && xl_{i}")), None),
                // The last stop in the gap (once a token, as the lean lexer's `skip` notes the gap): none, or
                // at its first byte where the fill starts there.
                (true, None) if f.eg.is_some() => {
                    let g = f.eg.clone().unwrap_or_default();
                    (format!("if s > at {{ match last_in(&{g}, at, s - 1) {{ None => xl_{i} || fill_{i}, Some(q) => q == at && xl_{i} }} }} else {{ fill_{i} }}"), Some(format!("s == at && xl_{i}")), None)
                }
                (false, None) if f.eg_all => (format!("fill_{i} && s == at"), None, None),
                (false, None) if f.eg.is_some() => (format!("fill_{i} && (s == at || !any_in(&{}, at, s - 1))", f.eg.clone().unwrap_or_default()), None, None),
                (true, None) => (format!("fill_{i} || (s > at && xl_{i})"), Some(format!("s == at && xl_{i}")), Some(format!("fill_{i} || xl_{i}"))),
                (true, Some(g)) => (format!("fill_{i} || (s > at && (xl_{i} || (s > at + 1 && any_in(&{g}, at, s - 2))))"), Some(if f.xg_all { format!("s > at || xl_{i}") } else { format!("if s > at {{ bit(&{g}, s - 1) }} else {{ xl_{i} }}") }), None),
                (false, None) => (format!("fill_{i}"), None, Some(format!("fill_{i}"))),
                (false, Some(g)) => (format!("fill_{i} || (s > at && any_in(&{g}, at, s - 1))"), None, None),
            };
            formula_of[i] = format!("{fs} {} {}", xs.clone().unwrap_or_default(), fgap.clone().unwrap_or_default());
            let _ = writeln!(fill_top, "        // `{}`: at the byte before the token.\n        let fs_{i} = {fs};", f.shown);
            if let Some(xs) = xs {
                let _ = writeln!(fill_top, "        let xs_{i} = {xs};");
            }
            if fill_used.contains(&i) {
                let fgap = fgap.ok_or_else(|| format!("tier 1 as Rust: `{}` read over a gap it is not the same over", f.shown))?;
                let _ = writeln!(fill_top, "        // Over the gap.\n        let fgap_{i} = {fgap};");
            }
            for (why, j) in &self.end_checks {
                if *j == i {
                    if uses(&fs, "s") {
                        let _ = write!(fill_end, "    // {why}\n    {{\n        let s = n;\n        if {fs} {{\n            refused = true;\n        }}\n    }}\n");
                    } else {
                        let _ = write!(fill_end, "    // {why}\n    if {fs} {{\n        refused = true;\n    }}\n");
                    }
                }
            }
        }
        // The regions' masks the loop wrote, the walk's in a test build.
        if self.walk_writes {
            let mut checks = String::new();
            let mut pairs = vec![(ident(&self.hidden), self.names.get(&self.hidden).cloned().unwrap_or_default())];
            for r in &self.kinds {
                for p in ["o", "f"] {
                    pairs.push((format!("{p}_{}", ident(&r.kind)), self.names.get(&format!("{p}_{}", r.kind)).cloned().unwrap_or_default()));
                }
            }
            for (lw, walk) in pairs {
                let _ = writeln!(checks, "        assert!(lw_{lw} == {walk}, \"the loop's `{lw}` is the walk's\");");
            }
            let _ = write!(span_after, "    #[cfg(feature = \"test-hooks\")]\n    if !refused {{\n{checks}    }}\n");
        }
        // The bytes outside the region tokens, for the escapes made of `code`.
        if !self.code_after.is_empty() {
            fw_decl.push_str("    // The bytes outside the region tokens (`code`), as the loop reads them.\n    let mut code_l = vec![!0u64; nw];\n");
            if !picks.fused {
                let _ = write!(acc_after, "        if open != usize::MAX {{\n            clear(&mut code_l, s, l);\n        }}\n");
            }
            let code = self.names.get("code").cloned().unwrap_or_default();
            let _ = write!(span_after, "    for (c, v) in code_l.iter_mut().zip(&lv) {{\n        *c &= v;\n    }}\n    #[cfg(feature = \"test-hooks\")]\n    if !refused {{\n        if let Some(q) = (0..nw).find(|&q| code_l[q] != {code}[q]) {{\n            panic!(\"code_l is not the regions' code in word {{q}} ({{:#x}} against {{:#x}}) of {{:?}}\", code_l[q], {code}[q], String::from_utf8_lossy(src));\n        }}\n    }}\n{}", one_pass_after(&self.code_after).unwrap_or_else(|| self.code_after.clone()));
        }
        // The escapes over each stretch of code: at a region token, the stretch before it; after
        // the loop, the last.
        if !self.stretch_checks.is_empty() {
            let mut at_region = Vec::new();
            for (why, terms) in &self.stretch_checks {
                let mid: Vec<String> = terms.iter().map(|(j, m)| format!("any_in(&{m}, code_from + {j}, (s + {}).min(n - 1))", j - 1)).collect();
                let end: Vec<String> = terms.iter().map(|(j, m)| format!("(code_from + {j} < n && any_in(&{m}, code_from + {j}, n - 1))")).collect();
                at_region.push(format!("            // {why}\n            if {} {{\n                refused = true;\n                break;\n            }}\n", mid.join(" || ")));
                let _ = write!(span_after, "    // {why}\n    if {} {{\n        refused = true;\n    }}\n", end.join(" || "));
            }
            let _ = write!(open_code, "        // The stretch of code since the region token before ends here.\n        if open != usize::MAX && s > code_from {{\n{}        }}\n", at_region.concat());
            let _ = write!(acc_after, "        if open != usize::MAX {{\n            code_from = l + 1;\n        }}\n");
            fw_decl.push_str("    // The first byte after the last region token.\n    let mut code_from = 0usize;\n");
        }
        // The fills something reads: a test, an escape, the end's check, or a fill so read; the
        // others' state and updates are left out.
        let owner = |line: &str| -> Option<usize> {
            let t = line.trim_start();
            let t = t.strip_prefix("fill_").or_else(|| t.strip_prefix("xl_"))?;
            let d: String = t.chars().take_while(char::is_ascii_digit).collect();
            if d.is_empty() || !t[d.len()..].starts_with(" = ") {
                return None;
            }
            d.parse().ok().filter(|&i| i < nf)
        };
        let mut other = String::new();
        let mut own_of = vec![String::new(); nf];
        for (why, t) in &self.gap_escapes {
            let _ = write!(open_code, "        // {why}: at the gap's first byte\n        if {t} {{\n            refused = true;\n            break 'tokens;\n        }}\n");
            let _ = write!(fill_end, "    // {why}: at the gap's first byte after the last token\n    if !refused && {t} {{\n        refused = true;\n    }}\n");
        }
        for piece in [&branches, &open_code, &gap_code, &own_code, &token_code] {
            for line in piece.lines() {
                match owner(line) {
                    Some(i) => own_of[i].push_str(line),
                    None => other.push_str(line),
                }
                other.push('\n');
            }
        }
        let reads = |text: &str, i: usize| ["fs_", "xs_", "fgap_", "fill_", "xl_"].iter().any(|p| uses(text, &format!("{p}{i}")));
        let mut live: Vec<bool> = (0..nf).map(|i| reads(&other, i) || self.end_checks.iter().any(|(_, j)| *j == i)).collect();
        loop {
            let mut grew = false;
            for i in 0..nf {
                if live[i] {
                    let text = format!("{} {}", own_of[i], formula_of[i]);
                    for (j, l) in live.iter_mut().enumerate() {
                        if !*l && reads(&text, j) {
                            *l = true;
                            grew = true;
                        }
                    }
                }
            }
            if !grew {
                break;
            }
        }
        let keep = |piece: &str| -> String { piece.lines().filter(|l| owner(l).is_none_or(|i| live[i])).map(|l| format!("{l}\n")).collect() };
        let (branches, gap_code, own_code, token_code) = (keep(&branches), keep(&gap_code), keep(&own_code), keep(&token_code));
        open_code = keep(&open_code);
        for i in 0..nf {
            if live[i] {
                span_decl.push_str(&decl_of[i]);
            }
        }
        // Only the reads of them the code makes: at the loop's top where code outside the rows'
        // arms reads one, else first in each arm that reads it (as the lean lexer reads `nl` where
        // it reads a `;`).
        let mut branches = branches;
        let mut defs: Vec<(String, String)> = Vec::new();
        let mut pending_comment = String::new();
        for line in fill_top.lines() {
            if line.trim_start().starts_with("//") {
                pending_comment = format!("{}\n", line.trim_start());
                continue;
            }
            let var = line.trim_start().trim_start_matches("let ").split(' ').next().unwrap_or("").to_owned();
            defs.push((var, format!("{pending_comment}{}\n", line.trim_start())));
            pending_comment.clear();
        }
        let mut segs: Vec<String> = branches.split("//~defs\n").map(str::to_owned).collect();
        for i in 0..segs.len() - 1 {
            let t = segs[i].trim_end_matches(' ').len();
            segs[i].truncate(t);
        }
        let mut outside = format!("{}{open_code}{gap_code}{own_code}{token_code}{acc_after}", segs[0]);
        let mut top_defs: Vec<String> = Vec::new();
        for (var, def) in defs.iter().rev() {
            if uses(&outside, var) {
                outside.push_str(def);
                top_defs.push(def.clone());
                continue;
            }
            if segs.iter().skip(1).all(|seg| uses(seg, var)) {
                outside.push_str(def);
                top_defs.push(def.clone());
                continue;
            }
            for seg in segs.iter_mut().skip(1) {
                if uses(seg, var) {
                    seg.insert_str(0, def);
                }
            }
        }
        let mut top = String::new();
        for d in top_defs.iter().rev() {
            top.push_str(&indent(d, "        "));
        }
        // Each arm's defs at its indent.
        for seg in segs.iter_mut().skip(1) {
            let body_at = seg.lines().find(|l| l.starts_with(' ') && l.trim_start().starts_with("// `")).map(|l| l.len() - l.trim_start().len()).unwrap_or(20);
            let n = seg.lines().take_while(|l| !l.starts_with(' ')).count();
            let lines: Vec<&str> = seg.lines().collect();
            let head: String = lines[..n].iter().map(|l| format!("{}{l}\n", " ".repeat(body_at))).collect();
            let tail: String = lines[n..].iter().map(|l| format!("{l}\n")).collect();
            *seg = format!("{head}{tail}");
        }
        branches = segs.concat();
        open_code.insert_str(0, &top);
        // Each mask the loop scans the gap before a token of, scanned once (`gap_NAME`), as the
        // lean lexer's `nl`.
        let mut scanned: Vec<String> = Vec::new();
        for piece in [&open_code, &branches, &gap_code, &own_code, &token_code, &acc_after] {
            let mut rest = piece.as_str();
            while let Some(i) = rest.find("any_in(&") {
                let after = &rest[i + 8..];
                let name: String = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if after[name.len()..].starts_with(", at, s - 1)") && !scanned.contains(&name) {
                    scanned.push(name.clone());
                }
                rest = &after[name.len()..];
            }
        }
        // The same for the last byte of a mask in the gap (`gap_last_NAME`).
        let mut scanned_last: Vec<String> = Vec::new();
        for piece in [&open_code, &branches, &gap_code, &own_code, &token_code, &acc_after] {
            let mut rest = piece.as_str();
            while let Some(i) = rest.find("match last_in(&") {
                let after = &rest[i + 15..];
                let name: String = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if after[name.len()..].starts_with(", at, s - 1)") && !scanned_last.contains(&name) {
                    scanned_last.push(name.clone());
                }
                rest = &after[name.len()..];
            }
        }
        let shared = |t: &str| -> String {
            let mut t = t.to_owned();
            for m in &scanned {
                t = t.replace(&format!("s > at && any_in(&{m}, at, s - 1)"), &format!("gap_{m}")).replace(&format!("any_in(&{m}, at, s - 1)"), &format!("gap_{m}"));
            }
            for m in &scanned_last {
                t = t.replace(&format!("match last_in(&{m}, at, s - 1)"), &format!("match gap_last_{m}"));
            }
            t
        };
        let mut defs = String::new();
        for m in &scanned {
            let _ = writeln!(defs, "        // Whether `{m}` holds in the gap before the token.\n        let gap_{m} = s > at && any_in(&{m}, at, s - 1);");
        }
        for m in &scanned_last {
            let _ = writeln!(defs, "        // The last byte of the gap before the token where `{m}` holds.\n        let gap_last_{m} = if s > at {{ last_in(&{m}, at, s - 1) }} else {{ None }};");
        }
        open_code = format!("{defs}{}", shared(&open_code));
        let (branches, gap_code, own_code, token_code) = (shared(&branches), shared(&gap_code), shared(&own_code), shared(&token_code));
        acc_after = shared(&acc_after);
        span_after.push_str(&fill_end);
        let mut out = String::new();
        out.push_str("// Generated by native/crates/compiler/src/bitlex_lex_rust.rs: NEVER edit this file by hand; change the generator and write it again (RERAIL_BLESS=1). The Bitlex compiler's Rust from the grammar's lexer statements.\n\n#[allow(unused_imports)]\nuse rerail_simd8::portable as s;\n#[allow(unused_imports)]\nuse rerail_simd8::warp as w;\n\n");
        if fields.is_empty() {
            // No region tier 2 reads in parts (decision 0619, as 0586's): no mask for it.
            out.push_str("/// A token's record (the lean lexer's `Tok`): its first and last byte, and its code (its kind, its word and its marks).\n#[derive(Clone, Copy)]\npub struct Rec {\n    pub start: u32,\n    pub last: u32,\n    pub code: u32,\n}\n\n/// Tier 1's records, one a grammar token; the comments (the extras) apart, as the lean lexer keeps its comments; and\n/// whether the file goes to tree-sitter.\npub struct Lexed {\n    pub recs: Vec<Rec>,\n    pub extras: Vec<Rec>,\n    pub refused: bool,\n}\n\n");
        } else {
            out.push_str("/// A token's record (the lean lexer's `Tok`): its first and last byte, and its code (its kind, its word and its marks).\n#[derive(Clone, Copy)]\npub struct Rec {\n    pub start: u32,\n    pub last: u32,\n    pub code: u32,\n}\n\n/// Tier 1's records, one a grammar token; the comments (the extras) apart, as the lean lexer keeps its comments; and\n/// whether the file goes to tree-sitter.\npub struct Lexed {\n    pub recs: Vec<Rec>,\n    pub extras: Vec<Rec>,\n    pub refused: bool,\n}\n\n");
            out.push_str(&self.span_reads(x, &field_plan));
        }
        let kinds: Vec<String> = x.kinds.iter().map(|k| k.to_string()).collect();
        let _ = write!(out, "/// Each byte's record kind, as a token's first byte.\nconst KINDS: [u8; 256] = [{}];\n\n", kinds.join(", "));
        let mut words = String::new();
        for (i, w) in x.words.iter().enumerate() {
            let _ = writeln!(words, "        b\"{}\" => {},", lit(w), i + 1);
        }
        let word_fn = format!("/// A token's word: the code of the word its bytes are, 0 for none.\nfn word(b: &[u8]) -> u32 {{\n    match b {{\n{words}        _ => 0,\n    }}\n}}\n\n");
        out.push_str(&word_fn);
        out.push_str(&pair_fns);
        if let Some([q, e, d, o]) = self.sigil_bytes {
            let _ = write!(out, r#"
/// Whether `test` holds at a stop byte (`sstop`) from `from` to before `to`: a sigil's string's escapes that hold only
/// at its stops, read from stop to stop as the lean parser's `string_literal` reads the string.
#[inline(always)]
#[allow(dead_code)]
fn sany(n: usize, src: &[u8], from: usize, to: usize, test: impl Fn(usize) -> bool) -> bool {{
    let mut q = from;
    while let Some(x) = sstop(n, src, q) {{
        if x >= to {{
            return false;
        }}
        if test(x) {{
            return true;
        }}
        q = x + 1;
    }}
    false
}}

/// The first byte from `at` a sigil's string stops at (`{qc}`, `{ec}` or `{dc}`), as the lean lexer's `string_stop`: the
/// stop bytes' bits a window of 64 at a time.
#[inline(always)]
pub(crate) fn sstop(n: usize, src: &[u8], at: usize) -> Option<usize> {{
    let mut p = at as isize;
    while p < n as isize {{
        if let Some((v, q)) = unsafe {{ window(src, n, p) }} {{
            let b = padded(s::eq_mask(v, {q:#04x}) | s::eq_mask(v, {e:#04x}) | s::eq_mask(v, {d:#04x}), q, p) & valid(n, p);
            if b != 0 {{
                return Some(p as usize + b.trailing_zeros() as usize);
            }}
        }}
        p += 64;
    }}
    None
}}

/// A sigil's string's closer from `from`, as the lean lexer's `string_end` reads one: from stop to stop (`sstop`), what
/// the stops before one escape kept while they are adjacent. The first quote no run of escapes escapes (in a triple,
/// the last three of a run of three quotes or more, which no escape escapes), or the first template's sigil (`{dc}`,
/// two where `two`) before its `{oc}` that no escape escapes and that follows no escaped `{dc}`. None past the file's end.
#[inline(always)]
fn sclose(n: usize, src: &[u8], from: usize, triple: bool, two: bool) -> Option<usize> {{
    // Odd: the run of escapes before the stop (`raw`), and of those that escape (`bs`: one after an escaped sigil does
    // not); the byte before the stop a sigil that escapes escape (`esc0`), and that escaping ones escape (`escd`).
    let (mut raw, mut bs, mut esc0, mut escd) = (false, false, false, false);
    let mut at = from;
    loop {{
        let i = sstop(n, src, at)?;
        if i != at {{
            (raw, bs, esc0, escd) = (false, false, false, false);
        }}
        match src[i] {{
            {q:#04x} if triple => {{
                let mut k = i + 1;
                while k < n && src[k] == {q:#04x} {{
                    k += 1;
                }}
                if k - i >= 3 {{
                    return Some(k - 3);
                }}
                (raw, bs, esc0, escd) = (false, false, false, false);
                at = k;
                continue;
            }}
            {q:#04x} => {{
                if !bs {{
                    return Some(i);
                }}
                (raw, bs, esc0, escd) = (false, false, false, false);
            }}
            {e:#04x} => {{
                bs = !esc0 && !bs;
                raw = !raw;
                (esc0, escd) = (false, false);
            }}
            _ => {{
                if !bs && !escd && (if two {{ i + 2 < n && src[i + 1] == {d:#04x} && src[i + 2] == {o:#04x} }} else {{ i + 1 < n && src[i + 1] == {o:#04x} }}) {{
                    return Some(i);
                }}
                (esc0, escd) = (raw, bs);
                (raw, bs) = (false, false);
            }}
        }}
        at = i + 1;
    }}
}}

/// Whether a sigil's string's template opens at `c`, where its closer stopped (`sclose`): `{dc}{oc}`, or `{dc}{dc}{oc}`
/// where `two`, as the lean lexer's `string_end` tells a `{dc}` before an `{oc}`.
#[inline(always)]
fn template_at(src: &[u8], n: usize, c: usize, two: bool) -> bool {{
    if two {{ c + 2 < n && src[c] == {d:#04x} && src[c + 1] == {d:#04x} && src[c + 2] == {o:#04x} }} else {{ c + 1 < n && src[c] == {d:#04x} && src[c + 1] == {o:#04x} }}
}}
"#, qc = char::from(q), ec = char::from(e), dc = char::from(d), oc = char::from(o));
        }
        let s1 = self.stage1_parts(fused);
        // Stage 1 as a function of its own, for the test build's walk: none where the loop reads the bytes (below).
        let mut alone_text = String::new();
        if fused {
            let alone = self.stage1_parts(false);
            // Stage 1 as a function of its own too, for the test build's walk alone.
            let test = "#[cfg(feature = \"test-hooks\")]\n";
            // Its nibble tables are the loop's too.
            out.push_str(&alone.tables);
            let _ = write!(
                alone_text,
                "{test}{}{test}{}{}    let mut refused = false;\n    for t in 0..{} {{\n{}    }}\n{}{}",
                alone.record,
                alone.header,
                alone.decls,
                alone.steps,
                alone.body,
                alone.finals,
                alone.ret.replacen("rerail_simd8::kernel!", &format!("{test}rerail_simd8::kernel!"), 1)
            );
            out.push_str(&alone_text);
        } else {
            out.push_str(&self.stage1());
        }
        out.push_str(&tables);
        if fused {
            // Its head once the loop's form is known (`from_bytes`, below).
            out.push_str(LEX_HEAD);
        } else {
            out.push_str(&self.lex_head());
        }
        let open_decl = if self.kinds.iter().any(|q| q.resumes) {
            let d = self.nest.as_ref().map(|n| n.2).or(self.level.as_ref().map(|l| l.2)).unwrap_or(1);
            format!("    // The strings' records templates left open (decisions 0600 and 0621), over their templates' code: the first `opened`, innermost last.\n    let mut held = [0usize; {d}];\n    let mut opened = 0usize;\n")
        } else {
            String::new()
        };
        let nest_decl = match &self.nest {
            Some((_, _, d, _)) => format!("    // The nest (decision 0621): its levels, each a template's kind or a bracket's `usize::MAX`, innermost last, as the lean lexer's `interpolation_end` counts a template's braces.\n    let mut nest = [usize::MAX; {d}];\n    let mut depth = 0usize;\n"),
            None => String::new(),
        };
        let level_decl = match &self.level {
            Some((_, _, nest)) => format!("    // The brackets open in the template's code; the templates around it, each its kind and level.\n    let mut level = 0u8;\n    let mut frames = [(usize::MAX, 0u8); {nest}];\n    let mut depth = 0usize;\n"),
            None => String::new(),
        };
        let span_decl = format!("{open_decl}{nest_decl}{level_decl}{span_decl}");
        let plain_decl_text = format!("{}{span_decl}", if self.opens.is_some() { "    // The kind of string the template is in, as the lean lexer's string reader keeps it over the template's code: the region read last that closed at its second closer (a template's `$`), of the kinds with no `after`.\n    let mut template = usize::MAX;\n" } else { "" });
        let kept: Vec<String> = self.nodes.iter().filter(|n| n.kept).map(|n| n.name.clone()).chain(self.nodes.iter().flat_map(|n| &n.also).map(|a| format!("mut {a}"))).collect();
        if !fused {
            let _ = writeln!(out, "    // Stage 1: the masks the regions and the tokens read, and whether an escape holds.\n    let Stage1 {{ {}, refused: escapes }} = stage1_best(src);", kept.join(", "));
        }
        let _ = &fields_init;
        let rest = format!("{plain_decl_text}{fw_decl}{open_code}{branches}{token_code}{own_code}{gap_code}{acc_after}{span_after}");
        // A refusal in the token loop leaves both its loops.
        let tokens = |t: &str| t.replace("break;\n", "break 'tokens;\n");
        let (open_code, branches, token_code, own_code, gap_code, acc_after) = (tokens(&open_code), tokens(&branches), tokens(&token_code), tokens(&own_code), tokens(&gap_code), tokens(&acc_after));
        // A token's row and record kind by one load (decision 0623 step 3, the lean lexer's `TOKEN`): its row where its first
        // byte picks one, else the arm of its group's tests. Where the rows' pick makes no region of its own.
        let token_form = picks.by_byte.as_ref().filter(|_| (self.opens.is_none() || picks.fused) && x.words.len() < 255).and_then(|(by, arms)| {
            let head = format!("let row = match group {{\n{}                _ => usize::MAX,\n            }};", tokens(&picks.rows));
            let pick = format!("let row = match pick {{\n                p if usize::from(p) < {} => usize::from(p),\n{}                _ => usize::MAX,\n            }};", row_arms.len(), tokens(arms));
            let one = "        // The token's row (or its first byte's group's tests) and its record kind, by one load (the lean lexer's `TOKEN`).\n        let (pick, kind1, word1) = TOKEN[usize::from(src[s])];\n";
            (open_code.contains(GROUP_LINE) && branches.contains(&head)).then(|| (open_code.replacen(GROUP_LINE, one, 1), branches.replacen(&head, &pick, 1).replace("u32::from(KINDS[usize::from(src[s])])", "u32::from(kind1)"), *by))
        });
        // The one pass with its masks read from the bytes where the loop reads them (decision 0623 step 1), as the lean
        // lexer's window: no stage 1, no mask of the whole file, and so no block to wait for. Where stage 1 tests
        // nothing of its own and every mask the loop reads has that form.
        // Tier 2 asks the marks' token tests where it reads a mark (decision 0655 step 6), as the lean parser asks what it
        // reads of a token: where the loop reads the bytes alone, each byte's kind is `TOKEN`'s, an `else escape` reads
        // no gap mask, and a token's row is known by its first byte (no two grammar rows with tests share one).
        let asking = token_form.is_some() && readers(x.stmts).is_empty() && !test_asks.is_empty() && !unplaced_masked && {
            let tested: Vec<&(String, bool, u32, [bool; 256], String)> = row_ids.iter().filter(|r| !r.1 && test_asks.iter().any(|a| a.2 == r.0)).collect();
            tested.iter().enumerate().all(|(i, a)| tested[i + 1..].iter().all(|b| (0..256).all(|c| !(a.3[c] && b.3[c]))))
        };
        // The loop in the lean lexer's shape (decision 0655 steps 4, 5): a block's token starts at once, the common tokens
        // (a word's run, an operator) before each rare start written by one load, and only the rare ones read by their
        // rows' `match`. Where tier 2 asks the marks (the loop keeps no gap state) and the loop keeps nothing else between
        // tokens: the rows each common, their rare starts' bytes, the run's mask, the pairs' rule.
        let lean_rows: Option<(Vec<bool>, [bool; 256], String, String)> = (|| {
            let (_, _, by) = token_form.as_ref()?;
            if !asking || [&token_read, &own_code, &gap_tested, &acc_after].iter().any(|c| !c.trim().is_empty()) || !plain_decl_text.is_empty() || !fw_decl.is_empty() || !span_after.is_empty() || !fields.is_empty() {
                return None;
            }
            // A row of one byte that records no word is common too, where none of its bytes is a word alone: the load's
            // word is none at them (the lean lexer's `BAD` of one byte, by its `TOKEN`).
            let wordless = |i: usize| row_shapes[i].as_deref() == Some("one") && (0..256).all(|c| !row_arms[i].first[c] || !x.words.iter().any(|w| w.as_slice() == [c as u8]));
            let mut common: Vec<bool> = row_arms.iter().enumerate().map(|(i, a)| row_shapes[i].is_some() && !row_ids[i].1 && a.bits == 0 && (a.word || wordless(i)) && !a.open && a.resume.is_none() && a.starts.is_empty()).collect();
            // One run's mask; one pairs' rule, else one-byte rows.
            // A word's run holds its first byte.
            let run = (0..common.len()).find(|&i| common[i] && row_shapes[i].as_deref().is_some_and(|s| s.starts_with("run ")) && (0..256).all(|c| !row_arms[i].first[c] || row_arms[i].tail[c]))?;
            let w = row_shapes[run].as_deref()?.strip_prefix("run ")?.to_owned();
            let pair = (0..common.len()).find(|&i| common[i] && row_shapes[i].as_deref().is_some_and(|s| s.starts_with("pair")));
            for i in 0..common.len() {
                let s = row_shapes[i].as_deref().unwrap_or_default();
                if common[i] && ((s.starts_with("run ") && i != run) || (s.starts_with("pair") && Some(i) != pair) || (s == "one" && pair.is_some_and(|p| (0..256).any(|c| row_arms[i].first[c] && row_arms[p].first[c])))) {
                    common[i] = false;
                }
            }
            // No other common token holds a byte of a word.
            let word = row_arms[run].tail;
            for i in 0..common.len() {
                if common[i] && i != run && (0..256).any(|c| (row_arms[i].first[c] || (row_shapes[i].as_deref() != Some("one") && row_arms[i].tail[c])) && word[c]) {
                    common[i] = false;
                }
            }
            let pair = match pair.filter(|&i| common[i]) {
                Some(i) => row_shapes[i].clone()?,
                None => "none".to_owned(),
            };
            let rare: [bool; 256] = std::array::from_fn(|c| !self.skipped[c] && !(usize::from(by[c]) < common.len() && common[usize::from(by[c])]));
            Some((common, rare, w, pair))
        })();
        // In the lean lexer's shape, a test its row's read decides is its record's bit, not tier 2's to ask (`once_hits`),
        // where tier 2 asks others still.
        if lean_rows.is_some() && test_asks.iter().any(|a| !once_asks.iter().any(|(k, b)| a.2 == *k && a.0 == *b && !a.1)) {
            test_asks.retain(|a| !once_asks.iter().any(|(k, b)| a.2 == *k && a.0 == *b && !a.1));
        } else {
            once_asks.clear();
        }
        // Each region's end from inside it, for lexing from the middle (`chunked_lean`): its name and its function.
        let mut enter_fns: Option<(Vec<(String, String)>, [bool; 256])> = None;
        // Each row's start as its run reads it, and its first bytes (`Bytes::row_start`).
        let row_starts: HashMap<String, Expr> = row_ids.iter().zip(&row_arms).map(|(r, a)| (r.0.clone(), a.start_read.clone())).collect();
        let row_firsts: HashMap<String, [bool; 256]> = row_ids.iter().zip(&row_arms).map(|(r, a)| (r.0.clone(), a.first)).collect();
        // Stage 1's checks after its blocks: none, or the escapes no token reads (`sinks`), which the loop reads.
        let finals_read = self.stage1_parts(true).finals.lines().all(|l| matches!(l.trim(), "" | "// The errors, once." | "refused |= errors != 0;"));
        // The counts' scans of the tokens' bytes, where the loop reads a count past them (a mark's `depth.eq(0)`, the
        // string reader's bound): kept, of the bytes; else none, tier 2's to count.
        let keep_scans = {
            let all = [&open_code, &branches, &token_code, &token_read, &own_code, &gap_code, &acc_after].iter().map(|t| bytes::strip_scans(t)).collect::<String>();
            token_scans.iter().any(|(name, ..)| uses(&all, &format!("c_{}", ident(name))))
        };
        let from_bytes = if fused && finals_read && !self.body.lines().any(|l| l.trim_start().starts_with("refused |=")) {
            let locals: HashMap<String, Expr> = self.nodes.iter().filter_map(|n| n.expr.clone().map(|e| (n.name.clone(), e))).collect();
            // Each class stage 1 writes, by the nibble tables the file holds (`stage1_codes`).
            let (live, _, codes) = self.stage1_codes();
            let class_code: HashMap<String, String> = self.nodes.iter().zip(&live).zip(&codes).filter(|((n, l), _)| **l && n.class.is_some()).filter_map(|((n, _), c)| n.what.strip_prefix("class ").map(|w| (w.to_owned(), c.clone()))).collect();
            let mut by = bytes::Bytes::new(x.stmts, locals, class_code);
            // Long tests written once, but where the loop's rows are picked by their guards' bytes as text (`one_pick`,
            // `chunked_lean`'s pass 1: a grammar with no string reader).
            by.share = !self.readers.is_empty();
            by.row_firsts = row_ids.iter().zip(&row_arms).map(|(r, a)| (r.0.clone(), a.first)).collect();
            by.row_start = row_starts.clone();
            let firsts: Vec<[bool; 256]> = row_arms.iter().map(|a| a.first).collect();
            let ask = if asking { token_tests_fn(&test_asks, &row_ids, &mark_names) } else { None };
            let mut go = || -> Result<_, String> {
                let mut pieces = Vec::new();
                // An operator's last byte by its bit in the block's pairs mask (`k_pairs_K`).
                let pairs_read = |t: &str| pair_rows.iter().fold(t.to_owned(), |t, (f, _)| t.replace(&format!("{f}(src, s)"), &format!("s + (k_{f} >> (s - base) & 1) as usize")));
                let alone = readers(x.stmts).is_empty();
                let (open_t, branches_t) = match &token_form {
                    Some((o, b, _)) => (o, b),
                    None => (&open_code, &branches),
                };
                // Where tier 2 asks the token tests (decision 0655 step 6), the loop makes no hits of them.
                let (branches_t, gap_t) = match &ask {
                    Some(_) => (&no_hits(branches_t), &gap_tested),
                    None => (branches_t, if alone { &gap_asked } else { &gap_code }),
                };
                // In the lean lexer's shape (decision 0655 steps 4, 5): the rows' `match` reads the rare tokens only (and the
                // common rows a group's tests pick), each read of the bytes from its first (its windows, its bytes), not of
                // the block's masks.
                // Each read of a mask in the lean lexer's form: its micro-lexer, or the bytes in a loop (decision 0655 step 7).
                by.lean = lean_rows.is_some();
                let branches_t = &match &lean_rows {
                    Some((common, ..)) => {
                        let picked = group_rows(branches_t);
                        once_hits(&without_rows(branches_t, &(0..common.len()).filter(|&i| common[i] && !picked.contains(&i)).collect::<Vec<_>>()), &once_asks, &mark_names)?
                    }
                    None => branches_t.clone(),
                };
                for (i, t) in [open_t, branches_t, if alone { &token_read } else { &token_code }, &own_code, gap_t, &acc_after].into_iter().enumerate() {
                    // A string's text: each arm's call of the one function (`string_text`).
                    let t = match &reader_code {
                        Some(rc) => reader::place_texts(t, &|k| rc.texts.get(k).cloned()),
                        None => t.clone(),
                    };
                    let t = bytes::strip_pauses(&pairs_read(&t));
                    let t = if keep_scans { t } else { bytes::strip_scans(&t) };
                    let t = if i == 1 && lean_rows.is_some() { by.rewrite_windows(&t)? } else { by.rewrite(&t)? };
                    let t = bytes::fuse_tests(&t, &by.escapes);
                    if uses(&t, "made") || uses(&t, "wait") || t.contains("'pass") {
                        return Err("a pause the loop still reads".into());
                    }
                    pieces.push(t);
                }
                // A row's region end and its tests in one window loop, where its first bytes start no escape.
                pieces[1] = bytes::fuse_read(&pieces[1], &firsts, &by.escapes, &by.escape_bytes);
                // The token tests tier 2 asks: each a test of the windows from the token's first byte.
                pieces.push(match &ask {
                    Some(a) => by.rewrite_windows(a)?,
                    None => String::new(),
                });
                let starts = by.starts(&skip)?;
                // The lean lexer's loop: its four masks, the bytes `skip` holds, a word's, a rare token's first, a pair's.
                pieces.push(match &lean_rows {
                    Some((_, rare, w, pair)) => {
                        let space = starts.strip_prefix('!').ok_or("the starts are no mask's complement")?.to_owned();
                        let kw = by.block_word(w);
                        let wfn = by.byte_test(w)?;
                        let kp = match pair.as_str() {
                            "none" => "0u64".to_owned(),
                            p if p.starts_with("pairs ") => format!("k_{}", &p[6..]),
                            p => by.block_word(&p[5..]),
                        };
                        by.rare = Some(*rare);
                        // (Each arm's `,` and the match's `;` on the line they end.)
                        let branches = indent(&pieces[1], "    ").replace("}\n    ,\n", "},\n").replace("}\n,\n", "},\n");
                        lean_loop(&space, &kw, &wfn, &kp, &indent(&pieces[0], "    "), branches.trim())
                    }
                    None => String::new(),
                });
                // The escapes no token reads (`sinks`): each over the gap and the token, every byte the loop passes (the
                // lean lexer's indent, read where its line breaks), and the gap after the last token once after the loop.
                let last = if reader_code.is_some() { "if rd_end != usize::MAX { rd_end } else { l }" } else { "l" };
                let (mut sink_loop, mut sink_end) = (String::new(), String::new());
                for (why, id) in &self.sinks {
                    let m = &self.nodes[*id].name;
                    let _ = write!(sink_loop, "        // {why}: in the gap and the token\n        if any_in(&{m}, at, {last}) {{\n            refused = true;\n            break 'tokens;\n        }}\n");
                    let _ = write!(sink_end, "    // {why}: in the gap after the last token\n    if at < n && any_in(&{m}, at, n - 1) {{\n        refused = true;\n    }}\n");
                }
                pieces.push(by.rewrite(&sink_loop)?);
                pieces.push(by.rewrite_windows(&sink_end)?);
                // The string reader's state, its pick and its check after the loop (`ReaderCode`), of the bytes as the rest.
                for (k, t) in reader_code.iter().flat_map(|rc| [(0, &rc.decl), (1, &rc.pick), (0, &rc.end)]) {
                    let t = bytes::strip_pauses(t);
                    let t = if k == 1 { by.rewrite(&t)? } else { by.rewrite_windows(&t)? };
                    if uses(&t, "made") || uses(&t, "wait") || t.contains("'pass") {
                        return Err("a pause the string reader still reads".into());
                    }
                    pieces.push(t);
                }
                // The string's text, once (`string_text`): of the bytes, as the reader's state.
                if let Some(rc) = &reader_code {
                    let t = by.rewrite_windows(&bytes::strip_pauses(&rc.text_fn))?;
                    if uses(&t, "made") || uses(&t, "wait") || t.contains("'pass") || uses(&t, "base") {
                        return Err("a pause or a block the string's text still reads".into());
                    }
                    pieces.push(t);
                }
                // The pairs masks the loop reads: of the block's classes, as its other masks (`Bytes::pairs`).
                by.pairs = pair_rows.iter().filter(|(f, _)| pieces.iter().any(|q| q.contains(&format!("k_{f}")))).cloned().collect();
                let (decl, words) = by.block_words();
                let head = if pieces[7].is_empty() { format!("{words}        let mut firsts = {starts}") } else { words };
                Ok((pieces, head, decl))
            };
            let made = go().ok();
            // A region the chunk's first byte is inside: its end is its closer's next from there, as the region's reader
            // finds it (`micro_first`). None where a region has a second closer or follows another (a template's).
            let opens = self.kinds.iter().try_fold([false; 256], |acc, r| by.first_bytes(&r.opener, 0).map(|b| std::array::from_fn(|c| acc[c] || b[c])));
            if let Some(opens) = opens
                && self.kinds.iter().all(|r| r.or.is_none() && r.after.is_empty())
            {
                enter_fns = self
                    .kinds
                    .iter()
                    .map(|r| {
                        let read = by.micro_first(&r.closer, "from")?;
                        // A quote no backslash escapes: from the run of backslashes before the chunk, which says whether
                        // its first byte is escaped.
                        let from = if read.starts_with("micro::string_end") { "start - run_before(src, start, b'\\\\')" } else { "start" };
                        let end = if r.outside { "p".to_owned() } else { format!("p + {}", r.bytes) };
                        let name = format!("enter_{}", ident(&r.kind));
                        let read = read.replace("&src[..n]", "&src[..lim]");
                        Some((
                            name.clone(),
                            format!("/// Where a `{k}` the chunk `start..end` is inside at its first byte ends: the byte after its closer's next in\n/// the chunk (`NONE` where none is: the next chunk's, by `fill_far`; the file's end where it is the last).\n#[inline]\nfn {name}(src: &[u8], n: usize, start: usize, end: usize) -> usize {{\n    // The closer's bytes past the chunk's end too, where one starts in it.\n    let lim = n.min(end + 3);\n    let from = {from};\n    match {read} {{\n        Some(p) if p < end => ({end_e}).min(n),\n        _ if end >= n => n,\n        _ => NONE,\n    }}\n}}\n\n", k = r.kind, end_e = end),
                        ))
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|e| (e, opens));
            }
            made.map(|(p, st, decl)| (p, st, by.code(), decl))
        } else {
            None
        };
        let (open_code, branches, token_code, own_code, gap_code, acc_after) = match &from_bytes {
            Some((p, ..)) => (p[0].clone(), p[1].clone(), p[2].clone(), p[3].clone(), p[4].clone(), p[5].clone()),
            None => (open_code, branches, token_code, own_code, gap_code, acc_after),
        };
        // A pass's marker makes every mask of the pass, for the walk's statements.
        let made: Vec<(String, Vec<String>)> = self.passes.iter().enumerate().map(|(k, p)| (pass_marker(k), p.iter().map(|x| x.name.clone()).collect())).collect();
        let walk = gate_walk(&self.body, &rest, &made);
        // The counts' words over the tokens.
        // No count where the loop reads the bytes (`strip_scans`).
        let scan_decl: String = if from_bytes.is_some() && !keep_scans { String::new() } else { token_scans.iter().map(|(name, ..)| format!("    let mut c_{} = 0u32;\n", ident(name))).collect() };
        if fused {
            let head = if from_bytes.is_some() {
                String::from("/// `src`'s records, in one pass over its blocks (decisions 0619, 0623): each block's token starts from its 64 bytes, and\n/// each mask a token reads from the bytes where it reads it, as the lean lexer reads its window's.\n#[inline(always)]\nunsafe fn lex_on(src: &[u8], n: usize) -> Lexed {\n    let nw = n.div_ceil(64);\n    let mut refused = false;\n")
            } else {
                format!(
                    "/// `src`'s records, in one pass over its blocks (decision 0619): stage 1 makes each block's masks as the token loop\n/// comes to need them, and the token loop reads its tokens from them, as the lean lexer's `lex_blocks` reads its\n/// blocks' masks.\n#[inline(always)]\nunsafe fn lex_on(src: &[u8], n: usize) -> Lexed {{\n    let nw = n.div_ceil(64);\n{}    let mut refused = false;\n    // Stage 1's next step, the blocks whose masks it has made, and those the token loop waits for.\n    let mut t = 0usize;\n    let mut made = 0usize;\n    let mut wait = nw.min(1);\n",
                    s1.decls
                )
            };
            out = out.replacen(LEX_HEAD, &head, 1);
        }
        // A token's word from one load (decision 0623 step 4): the padded source's, or one that stops at the file's end.
        let word_table = bytes::word_table(x.words, from_bytes.is_some());
        let (walk, loop_head, pass_end) = if fused && from_bytes.is_some() {
            // No stage 1, and no walk of the regions: the lean lexer's loop holds no checker. The tests hold the records
            // to the interpreter's (decision 0655 step 3).
            let decl = from_bytes.as_ref().map_or("", |f| f.3.as_str());
            (String::new(), format!("{decl}    'tokens: while b < nw {{\n"), "")
        } else if fused {
            // Stage 1 to the blocks the token loop waits for (every one, once it waits for the file's end), then its
            // tests once after its last step; a test build's walk; then the token loop, to a token in a block not made.
            let walk = walk.replacen("    let mut refused = escapes;\n", "", 1);
            let (keep, walk) = match walk.find("    // The regions' walk") {
                Some(k) => walk.split_at(k),
                None => (walk.as_str(), ""),
            };
            let keep = if keep.trim().is_empty() { String::new() } else { format!("        // The escapes after stage 1, once it has made every block.\n        if made == nw {{\n{}        }}\n", indent(keep, "        ")) };
            // The test build's walk, of its own stage 1 over the file: the pass reads it only in its checks.
            let walk = walk.replacen(
                " = {\n",
                &format!(" = {{\n        let Stage1 {{ {}, refused: _ }} = stage1_best(&src[..n]);\n        // Each word's bits inside the file.\n        let lv: Vec<u64> = (0..nw).map(|q| if 64 * q + 64 <= n {{ !0 }} else {{ (1u64 << (n % 64)) - 1 }}).collect();\n", kept.join(", ")),
                1,
            );
            let steps = &s1.steps;
            let stage = format!(
                "{walk}    'pass: loop {{\n        // Stage 1, to the blocks the token loop waits for: every one where it waits for the file's end.\n        while t < {steps} && (made < wait || wait == nw) {{\n{}            t += 1;\n            made = t.saturating_sub({}).min(nw);\n        }}\n        if t == {steps} {{\n{}        }}\n{keep}",
                indent(&s1.body, "    "),
                s1.most,
                indent(&s1.finals, "        ")
            );
            (stage, "    'tokens: loop {\n        if b >= made {\n            if made < nw {\n                // A block stage 1 has not made: it makes it first.\n                wait = (b + 1).min(nw);\n                continue 'pass;\n            }\n            break 'tokens;\n        }\n".to_owned(), "    break 'pass;\n    }\n")
        } else {
            (walk, "    'tokens: while b < nw {\n".to_owned(), "")
        };
        if !fused {
            out.push_str(&walk);
        }
        let lean = from_bytes.as_ref().map_or("", |f| f.0[7].as_str());
        if !lean.is_empty() {
            let _ = write!(
                out,
                "    // The tokens: each block's starts at once, the lean lexer's `lex_blocks`.\n    // Room for a record a byte, as the lean lexer's: each token's first byte is after the last's, so the writes need no check.\n    let mut recs: Vec<Rec> = Vec::with_capacity(n + 1);\n    let out = recs.as_mut_ptr();\n    // The comments, apart from the tokens, as the lean lexer's `comments`.\n    let mut extras: Vec<Rec> = Vec::new();\n    let mut len = 0usize;\n    // No token starts before `at`.\n    let mut at = 0usize;\n    let mut b = 0usize;\n{loop_head}        let base = b * 64;\n{words}{lean}        b += 1;\n    }}\n    // SAFETY: `len` records written.\n    unsafe {{ recs.set_len(len) }};\n    Lexed {{\n        recs,\n        extras,\n        refused,\n    }}\n}}\n",
                words = from_bytes.as_ref().map_or(String::new(), |f| f.1.clone()),
            );
            out.push_str(LEFT_TO_RIGHT);
        } else {
        let _ = write!(
            out,
            "    // The tokens: from the first byte `skip` does not hold, the token whose start holds there, to its last byte by its rule.\n    // Room for a record a byte, as the lean lexer's: each token's first byte is after the last's, so the writes need no check.\n    let mut recs: Vec<Rec> = Vec::with_capacity(n + 1);\n    let out = recs.as_mut_ptr();\n    // The comments, apart from the tokens, as the lean lexer's `comments`.\n    let mut extras: Vec<Rec> = Vec::new();\n    let mut len = 0usize;\n    let mut at = 0usize;\n    // The gap's start, since the grammar token before and since the record before; the grammar token before's word; the marks its tests carry to the next grammar token.\n    let (mut from, mut from_record, mut before, mut pending) = (0usize, 0usize, 0u32, 0u32);\n{plain_decl}{fw_decl}{scan_decl}    // The blocks of 64 bytes, and in each the bytes `skip` does not hold from the last token's end on: each a token's first byte (the lean lexer's `lex_blocks`).\n    let mut b = at / 64;\n{stage}{loop_head}        let base = b * 64;\n{block_starts} & (!0u64 << at.saturating_sub(base));\n        while firsts != 0 {{\n        let s = base + firsts.trailing_zeros() as usize;\n        if s >= n {{\n            break 'tokens;\n        }}\n{open_code}        let mut hits = 0u32;\n        let (l, kind, extra, mut marks, word): (usize, u32, bool, u32, u32) = {branches};\n        // The token marks: tier 2 tests the rest of each.\n{token_code}        if extra {{\n            // An extra keeps the marks of its own gap; its tests' hits go to the next grammar token.\n{own}            pending |= hits & 0xffff | hits >> 16;\n        }} else {{\n            let tested = pending | hits;\n{gap_code}            from = s + 1;\n            before = word;\n            pending = hits >> 16;\n        }}\n        from_record = s + 1;\n{acc_after}        let rec = Rec {{ start: s as u32, last: l as u32, code: kind | word << 8 | marks << 16 }};\n        if extra {{\n            extras.push(rec);\n        }} else {{\n            debug_assert!(len < n && l >= s, \"a token a byte at most\");\n            // SAFETY: `len < n`, the room reserved: a record's first byte is after the record before's last.\n            unsafe {{ out.add(len).write(rec) }};\n            len += 1;\n        }}\n        at = l + 1;\n        if at >= base + 64 {{\n            b = at / 64;\n            continue 'tokens;\n        }}\n        firsts &= !0u64 << (at - base);\n        }}\n        b += 1;\n    }}\n{pass_end}{unplaced_code}    let _ = (from, from_record, before, pending);\n{span_after}    // SAFETY: `len` records written.\n    unsafe {{ recs.set_len(len) }};\n    Lexed {{\n        recs,\n        extras,\n{masks_init}        refused,\n    }}\n}}\n",
            own = own_code,
            plain_decl = plain_decl_text,
            stage = if fused { walk.as_str() } else { "" },
            block_starts = match &from_bytes {
                Some((_, st, ..)) => st.clone(),
                None => format!("        let mut firsts = !{skip}[b]"),
            },
            masks_init = String::new(),
        );
        }
        // A string reader's (decision 0698): its state, its pick at a template's level 0, the pieces after its record.
        if let Some(rc) = &reader_code {
            // Of the bytes where the loop reads them (`from_bytes`), else of stage 1's masks.
            let (decl, pick, end) = match &from_bytes {
                Some((p, ..)) => (p[10].clone(), p[11].clone(), p[12].clone()),
                None => (rc.decl.clone(), rc.pick.clone(), rc.end.clone()),
            };
            let mut rd = pick;
            for (i, arm) in row_arms.iter().enumerate() {
                rd = rd.replace(&reader::arm_of(arm.row), &i.to_string());
            }
            for (from, to) in [
                ("    // The blocks of 64 bytes, and in each the bytes `skip` does not hold", format!("{decl}    // The blocks of 64 bytes, and in each the bytes `skip` does not hold")),
                ("        let mut hits = 0u32;\n        let (l, kind, extra, mut marks, word)", format!("{rd}        let mut hits = 0u32;\n        let (l, kind, extra, mut marks, word)")),
                ("            unsafe { out.add(len).write(rec) };\n            len += 1;\n", "            unsafe { out.add(len).write(rec) };\n            // A string's record is its first piece, its others after it (`more`), to its last byte (`rd_end`).\n            len += 1 + more;\n            more = 0;\n".to_owned()),
                ("        } else {\n            let tested = pending | hits;\n", "        } else if rd_bare {\n            // A string's tail: its gap is the next token's.\n            marks = 0;\n        } else {\n            let tested = pending | hits;\n".to_owned()),
                ("        from_record = s + 1;\n", "        if !rd_bare {\n            from_record = s + 1;\n        }\n".to_owned()),
                ("code: kind | word << 8 | marks << 16 };\n", "code: kind | if rd_bare { 0 } else { word << 8 } | marks << 16 };\n        rd_bare = false;\n".to_owned()),
                ("        at = l + 1;\n        if at >= base + 64 {", "        at = if rd_end != usize::MAX { rd_end } else { l } + 1;\n        rd_end = usize::MAX;\n        if at >= base + 64 {".to_owned()),
                ("    let _ = (from, from_record, before, pending);\n", format!("{end}    let _ = (from, from_record, before, pending);\n")),
            ] {
                if !out.contains(from) {
                    return Err(format!("tier 1 as Rust: a string reader's loop: no `{}`", from.trim()));
                }
                out = out.replacen(from, &to, 1);
            }
            // At a template's level 0, its `}`, its spec, its conversion are the reader's: the rows' pick only elsewhere.
            let anchor = "            };\n            match row {\n";
            let (Some(e), Some(p)) = (out.find(anchor), out.find("            let row = match ")) else { return Err("tier 1 as Rust: a string reader's loop: no rows' pick".into()) };
            if p > e {
                return Err("tier 1 as Rust: a string reader's loop: the rows' pick after its arms".into());
            }
            out.replace_range(e..e + anchor.len(), "            } };\n            match row {\n");
            out.insert_str(p + "            let row = ".len(), "if rd_pick != usize::MAX { rd_pick } else { ");
        }
        if let Some((p, ..)) = &from_bytes {
            // The escapes no token reads: before the loop's next start, and after the loop.
            if !p[8].is_empty() {
                let at = ["        at = if rd_end != usize::MAX { rd_end } else { l } + 1;\n", "        at = l + 1;\n"].into_iter().find(|a| out.contains(a)).ok_or("tier 1 as Rust: no next start for the escapes")?;
                out = out.replacen(at, &format!("{}{at}", p[8]), 1);
                let end = "    let _ = (from, from_record, before, pending);\n";
                if !out.contains(end) {
                    return Err("tier 1 as Rust: no loop's end for the escapes".into());
                }
                out = out.replacen(end, &format!("{}{end}", p[9]), 1);
            }
        }
        if from_bytes.is_some() {
            out = out.replacen(&alone_text, "", 1);
            out = no_test_checks(&out);
        }
        // Where tier 2 asks the token tests: no hits, nothing carried to the next grammar token; an `else escape` asks
        // them at the file's end.
        let asked_tests = from_bytes.as_ref().is_some_and(|f| !f.0[6].is_empty());
        if asked_tests {
            for (from, to) in [
                ("    // The gap's start, since the grammar token before and since the record before; the grammar token before's word; the marks its tests carry to the next grammar token.\n    let (mut from, mut from_record, mut before, mut pending) = (0usize, 0usize, 0u32, 0u32);\n", "    // The gap's start, since the grammar token before and since the record before; the grammar token before's word.\n    let (mut from, mut from_record, mut before) = (0usize, 0usize, 0u32);\n"),
                ("        let mut hits = 0u32;\n", ""),
                ("        // The token marks: tier 2 tests the rest of each.\n", "        // The token marks: tier 2 asks the rest of each, and the marks' token tests (`tested`).\n"),
                ("            // An extra keeps the marks of its own gap; its tests' hits go to the next grammar token.\n", "            // An extra keeps the marks of its own gap.\n"),
                ("            pending |= hits & 0xffff | hits >> 16;\n", ""),
                ("            let tested = pending | hits;\n", ""),
                ("            pending = hits >> 16;\n", ""),
                ("    let _ = (from, from_record, before, pending);\n", "    let _ = (from, from_record, before);\n"),
            ] {
                out = out.replacen(from, to, 1);
            }
            if !unplaced_code.is_empty() {
                out = out.replacen(&unplaced_code, "", 1);
                let mut end = String::new();
                for (bit, kind, why) in &unplaced_asks {
                    let _ = write!(end, "    // `{kind}`, else escape: {why}\n    if tested(&src[..n], &recs, &extras, len, {bit}) {{\n        refused = true;\n    }}\n");
                }
                out = out.replacen("    // SAFETY: `len` records written.\n    unsafe { recs.set_len(len) };\n", &format!("    // SAFETY: `len` records written.\n    unsafe {{ recs.set_len(len) }};\n{end}"), 1);
            }
            let body = &out[out.find("unsafe fn lex_on(").unwrap_or(0)..];
            if !body[..body.find("\n}\n").unwrap_or(body.len())].contains("marks |=") {
                out = out.replacen("let (l, kind, extra, mut marks, word)", "let (l, kind, extra, marks, word)", 1);
            }
            // The gap's start and the word before, where nothing in the loop reads them: the lean lexer keeps neither.
            let kept = [
                "    // The gap's start, since the grammar token before and since the record before; the grammar token before's word.\n    let (mut from, mut from_record, mut before) = (0usize, 0usize, 0u32);\n",
                "        // The token marks: tier 2 asks the rest of each, and the marks' token tests (`tested`).\n        if extra {\n            // An extra keeps the marks of its own gap.\n        } else {\n            from = s + 1;\n            before = word;\n        }\n        from_record = s + 1;\n",
                "    let _ = (from, from_record, before);\n",
            ];
            if kept.iter().all(|k| out.contains(k)) {
                let none = kept.iter().fold(out.clone(), |o, k| o.replacen(k, "", 1));
                let at = none.find("unsafe fn lex_on(").unwrap_or(0);
                let body = &none[at..];
                // Its code, not its comments.
                let body: String = body[..body.find("\n}\n").unwrap_or(body.len())].lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n").replace("::from(", "");
                if !["from", "from_record", "before"].iter().any(|v| uses(&body, v)) {
                    out = none;
                }
            }
        }
        if fused {
            out.push_str("\nrerail_simd8::kernel! {\n    fn lex_best(src: &[u8], n: usize) -> Lexed = lex_on, on lex_on_best;\n}\n\n/// The spaces after a file `lex` reads, as simdjson's `SIMDJSON_PADDING`: each block of it is loaded where it is.\npub const PADDING: usize = 64;\n\n/// The records of `buf[..n]`, its `PADDING` bytes after it spaces.\npub fn lex(buf: &[u8], n: usize) -> Lexed {\n    assert!(buf.len() >= n + PADDING && buf[n..n + PADDING].chunks_exact(8).all(|w| w == b\"        \"), \"the source padded with spaces\");\n    lex_best(buf, n)\n}\n");
        }
        if let Some((p, _, code, _)) = &from_bytes {
            out.push_str(code);
            if let Some(f) = p.get(13) {
                out.push('\n');
                out.push_str(f);
            }
            for (f, two) in &pair_rows {
                if !out.contains(&format!("k_{f} >>")) {
                    continue;
                }
                // Each pair's two tests and the pairs joined in the vectors, then one mask (lean's `pair`, of its one classify).
                let pairs: Vec<String> = two.iter().map(|(a, b)| format!("s::and(s::eq(v, s::splat({a:#04x})), s::eq(w, s::splat({b:#04x})))")).collect();
                let joined = pairs.iter().skip(1).fold(pairs.first().cloned().unwrap_or_default(), |acc, p| format!("s::or({acc},\n            {p})"));
                let test = [format!("s::to_bitmask({joined})")];
                // Its own loads only where the block's classes are not made (`Bytes::block_words`).
                if out.contains(&format!("w_{f}")) {
                    let _ = write!(out, "\n/// `{f}`'s pairs' first bytes in the block at `base`, as the lean lexer's `pair`: where a pair's two bytes are. A token\n/// never starts at a pair's second byte, so at a token's start this is the grammar's mask of pairs (read left to right).\n#[inline(always)]\nunsafe fn w_{f}(src: &[u8], base: usize) -> u64 {{\n    // The block and the one a byte on: in the padded source.\n    let at: &[u8; 64] = src[base..base + 64].try_into().expect(\"the padded source\");\n    let on: &[u8; 64] = src[base + 1..base + 65].try_into().expect(\"the padded source\");\n    // SAFETY: the caller's.\n    unsafe {{\n        let (v, w) = (s::load(at), s::load(on));\n        {}\n    }}\n}}\n", test.join("\n            | "));
                }
                // The function the mask replaces, where nothing calls it.
                if !out.contains(&format!("{f}(src, s)"))
                    && let Some(at) = out.find(&format!("`'s last byte from its first, `s`: its next where the two are a pair, and the one after where the three are a triple, as the lean lexer reads an operator.\nfn {f}("))
                {
                    let start = out[..at].rfind("/// `").unwrap_or(at);
                    let end = at + out[at..].find("\n}\n\n").map_or(0, |e| e + 4);
                    out.replace_range(start..end, "");
                }
            }
            if let Some((_, _, by)) = &token_form {
                let one = |c: usize| x.words.iter().position(|w| w.as_slice() == [c as u8]).map_or(0, |i| i + 1);
                let mut rows: Vec<(u8, u8, u8)> = (0..256).map(|c| (by[c], x.kinds[c], one(c) as u8)).collect();
                // A pair's entry (`256 + c`, `c` its first byte): its word by the load, as the lean lexer's `TOKEN[c +
                // 256]`. Where a first byte starts two pairs, the second byte picks (`+ 512`), as lean's `<:`.
                let mut alt = String::new();
                if out.contains("/*PAIR_ALT ") {
                    let pairs: Vec<(u8, u8)> = pair_rows.iter().flat_map(|(_, two)| two.iter().copied()).collect();
                    let code = |a: u8, b: u8| x.words.iter().position(|w| w.as_slice() == [a, b]).map_or(0, |i| i + 1) as u8;
                    // The second bytes that pick `+ 512`: the second pair's of each first byte that starts two.
                    let mut seconds: Vec<u8> = Vec::new();
                    for &(a, b) in &pairs {
                        if pairs.iter().take_while(|&&q| q != (a, b)).any(|q| q.0 == a) {
                            seconds.push(b);
                        }
                    }
                    let picks = |a: u8| pairs.iter().filter(|q| q.0 == a).map(|q| seconds.contains(&q.1)).collect::<Vec<_>>();
                    let ok = pairs.iter().all(|&(a, _)| {
                        let p = picks(a);
                        p.len() <= 2 && (p.len() < 2 || p[0] != p[1])
                    });
                    if !ok {
                        return Err("a first byte's pairs the second byte does not pick apart".into());
                    }
                    if !seconds.is_empty() {
                        rows.resize(1024, (u8::MAX, 0, 0));
                        let test = if seconds.len() == 1 { format!("src[s + 1] == {}", bytes::lit(seconds[0])) } else { format!("matches!(src[s + 1], {})", seconds.iter().map(|&b| bytes::lit(b)).collect::<Vec<_>>().join(" | ")) };
                        alt = format!(" | ({{p}} & usize::from({test})) << 9");
                    } else {
                        rows.resize(512, (u8::MAX, 0, 0));
                    }
                    for &(a, b) in &pairs {
                        let at = 256 + a as usize + if seconds.contains(&b) { 512 } else { 0 };
                        rows[at] = (by[a as usize], x.kinds[a as usize], code(a, b));
                    }
                }
                // A pair row's arm: its word by the load too, its pair `l - s`.
                if out.contains("/*PAIR_ALT ") {
                    let mut from = 0;
                    while let Some(at) = out[from..].find(" >> (s - base) & 1) as usize;\n").map(|a| a + from) {
                        from = at + 1;
                        let line = out[..at].rfind('\n').map_or(0, |l| l + 1);
                        if !out[line..at].trim_start().starts_with("let l = s + (") {
                            continue;
                        }
                        let end = out[at..].find(" => {").map_or(out.len(), |e| e + at);
                        if let Some(w) = out[at..end].find(WORD_READ).map(|w| w + at) {
                            out.replace_range(w..w + WORD_READ.len(), "u32::from(TOKEN[usize::from(src[s]) | (l - s) << 8/*PAIR_ALT (l - s)*/].2)");
                        }
                    }
                }
                while let Some(at) = out.find("/*PAIR_ALT ") {
                    let end = at + out[at..].find("*/").ok_or("an unclosed pair mark")? + 2;
                    let v = out[at + "/*PAIR_ALT ".len()..end - 2].to_owned();
                    out.replace_range(at..end, &alt.replace("{p}", &v));
                }
                let _ = write!(out, "\n/// Each byte's pick as a token's first byte, its record kind, and the code of the word it is alone (the lean lexer's\n/// `TOKEN`): the token's row where the byte picks one, else {} and its group's index, whose tests pick it; `u8::MAX`,\n/// none.{}\nstatic TOKEN: [(u8, u8, u8); {}] = {};\n", row_arms.len(), if rows.len() > 256 { " A pair's at `256 + c`, `c` its first byte, its code its word's (`+ 512` where its second byte picks it)." } else { "" }, rows.len(), table_block(&rows));
                // The tables the one load replaces, where nothing else reads them.
                if !out.contains("DISPATCH_LO[") {
                    out = out.replacen(&tables, "", 1);
                }
                if !out.contains("KINDS[")
                    && let Some(at) = out.find("/// Each byte's record kind, as a token's first byte.\nconst KINDS")
                {
                    let end = at + out[at..].find("];\n\n").map_or(0, |e| e + 4);
                    out.replace_range(at..end, "");
                }
            }
        }
        if let Some(t) = &word_table {
            // A token of one byte's word by `TOKEN`'s load, as the lean lexer's operators; a longer one's by the table.
            let read = if out.contains("let (pick, kind1, word1) = TOKEN[") { "if l == s { u32::from(word1) } else { word_at(src, s, l + 1 - s) }" } else { "word_at(src, s, l + 1 - s)" };
            out = out.replace(WORD_READ, read);
            out = out.replacen(&word_fn, "", 1);
            out.push_str(t);
        }
        if !out.contains("u32::from(word1)") {
            out = out.replace("let (pick, kind1, word1) = TOKEN[", "let (pick, kind1, _) = TOKEN[");
        }
        // The gap marks tier 2 asks of the bytes (decision 0623 step 5): where the loop reads the bytes, and no region is
        // read in parts (a piece's start is not its record's).
        let alone = from_bytes.is_some() && readers(x.stmts).is_empty();
        let (asked, unread) = if alone { (asked, unread) } else { (Vec::new(), 0) };
        let bits = asked.iter().fold(0u32, |m, a| m | 1 << a.0);
        // The marks whose token tests tier 2 asks (decision 0655 step 6).
        let tested_bits = match &from_bytes {
            Some((p, ..)) if !p[6].is_empty() => test_asks.iter().fold(0u32, |m, a| m | 1 << a.0),
            _ => 0,
        };
        let _ = write!(out, "\n/// The marks tier 1's records leave to tier 2 (decisions 0623, 0655): those it asks of the bytes (`ASKED`), those whose\n/// token tests it asks (`TESTED`), and the token marks its code reads no bit of (it asks them of the tokens).\npub const UNRECORDED: u32 = {:#x};\n", bits | tested_bits | unread | derived.iter().fold(0u32, |m, d| m | 1 << d.0) | spanned.iter().fold(0u32, |m, d| m | 1 << d.0));
        match &from_bytes {
            Some((p, ..)) if !p[6].is_empty() => {
                let unless: String = (0..32u8).filter(|b| tested_bits >> b & 1 == 1).filter_map(|b| unless_of.get(&b).map(|u| format!("        {b} => {},\n", u.trim_start_matches(" && ")))).collect();
                let unless = if unless.is_empty() { String::new() } else { format!("    // A mark's `unless after`: none at a token after those words.\n    let before = j.checked_sub(1).map_or(0, |p| recs[p].code >> 8 & 0xff);\n    let unless = match b {{\n{unless}        _ => true,\n    }};\n    if !unless {{\n        return false;\n    }}\n") };
                let _ = write!(
                    out,
                    "\n/// The marks whose token tests tier 2 asks where a rule reads the mark (decision 0655 step 6), as the lean parser asks\n/// what it reads of a token where it reads it: no record holds them.\npub const TESTED: u32 = {tested_bits:#x};\n\n/// Whether token `r` (an extra, where `extra`) holds a token test of mark `b`: one of the token after it (`after`), else\n/// one of its own. Its row by its first byte, its kind and whether it is an extra.\n#[inline(always)]\nunsafe fn token_test_on(src: &[u8], n: usize, r: &Rec, extra: bool, b: u32, after: bool) -> bool {{\n    let (s, l, kind) = (r.start as usize, r.last as usize, r.code & 0xff);\n    let _ = (l, kind);\n{}}}\n\nrerail_simd8::kernel! {{\n    fn token_test(src: &[u8], n: usize, r: &Rec, extra: bool, b: u32, after: bool) -> bool = token_test_on, on token_test_on_best;\n}}\n\n/// Whether a token test of mark `b` holds at grammar token `j` of `recs` (`recs.len()`: the file's end), as tier 1's loop\n/// carried them: `j`'s own, or one of the token after it at the grammar token before or at an extra (`xs`) between.\npub fn tested(src: &[u8], recs: &[Rec], xs: &[Rec], j: usize, b: u32) -> bool {{\n    let n = src.len();\n{unless}    let p = j.checked_sub(1);\n    let (from, to) = (p.map_or(0, |p| recs[p].start + 1), recs.get(j).map_or(u32::MAX, |r| r.start));\n    let k = xs.partition_point(|x| x.start < from);\n    (j < recs.len() && token_test(src, n, &recs[j], false, b, false))\n        || p.is_some_and(|p| token_test(src, n, &recs[p], false, b, true))\n        || xs[k..].iter().take_while(|x| x.start < to).any(|x| token_test(src, n, x, true, b, false) || token_test(src, n, x, true, b, true))\n}}\n",
                    p[6]
                );
            }
            _ => out.push_str("\n/// The marks whose token tests tier 2 asks (decision 0655 step 6): none, the records hold them.\npub const TESTED: u32 = 0;\n\n/// Whether a token test of mark `b` holds at grammar token `j`: never asked.\npub fn tested(src: &[u8], recs: &[Rec], xs: &[Rec], j: usize, b: u32) -> bool {\n    let _ = (src, recs, xs, j, b);\n    false\n}\n"),
        }
        let dbits = derived.iter().fold(0u32, |m, d| m | 1 << d.0);
        let _ = write!(out, "\n/// The gap marks tier 1 writes one bit for, the carrier's, the others of its mask asked of it where a rule reads one\n/// (decision 0703), as the lean parser asks `asi` of a token's `nl`.\npub const DERIVED: u32 = {dbits:#x};\n\n/// Whether derived mark `b` holds at a token whose marks are `marks`, after a token of word `before`.\n#[inline(always)]\npub fn derived(b: u32, marks: u32, before: u32) -> bool {{\n");
        if derived.is_empty() {
            out.push_str("    let _ = (b, marks, before);\n    false\n}\n");
        } else {
            if derived.iter().all(|d| d.2.is_empty()) {
                out.push_str("    let _ = before;\n");
            }
            out.push_str("    match b {\n");
            for (b, c, u) in &derived {
                let _ = writeln!(out, "        {b} => marks >> {c} & 1 == 1{u},");
            }
            out.push_str("        _ => false,\n    }\n}\n");
        }
        let _ = write!(out, "\n/// Marks `bits` with the carriers of the derived ones (`DERIVED`): an extra's own, read of its code, after a grammar\n/// token of word `before`. A mark whose mask holds its `unless after` (`under_unless`) holds none after those words.\n#[inline(always)]\npub const fn carried(before: u32, bits: u32) -> u32 {{\n    let _ = before;\n    let mut r = bits;\n");
        for (b, c, u) in &derived {
            let u = if absorbed >> b & 1 == 1 { u.clone() } else { String::new() };
            let _ = writeln!(out, "    if bits >> {b} & 1 == 1{u} {{\n        r |= 1 << {c};\n    }}");
        }
        out.push_str("    r\n}\n");
        let sbits = spanned.iter().fold(0u32, |m, d| m | 1 << d.0);
        let _ = write!(out, "\n/// The gap marks tier 2 asks of the spans between the records where a rule reads one (decision 0703), as the lean\n/// parser asks whether two tokens touch and whether a line breaks since the token before: tier 1 writes no bit of them.\npub const SPANNED: u32 = {sbits:#x};\n\n/// Whether spanned mark `b` holds at a grammar token starting at `s`: `ps` and `pe` the first byte and the byte after the\n/// grammar token before (0: none), `xend` the byte after the extra before (0: none), `before` the grammar token before's\n/// word.\n#[inline]\npub fn spanned(src: &[u8], ps: usize, pe: usize, xend: usize, s: usize, before: u32, b: u32, code: &dyn Fn(usize) -> bool) -> bool {{\n");
        if spanned.is_empty() {
            out.push_str("    let _ = (src, ps, pe, xend, s, before, b, code);\n    false\n}\n");
        } else {
            let rs = {
                let mut rs: Vec<(u32, u32)> = Vec::new();
                for b in 0..256u32 {
                    if skipped[b as usize] {
                        match rs.last_mut() {
                            Some(r) if r.1 + 1 == b => r.1 = b,
                            _ => rs.push((b, b)),
                        }
                    }
                }
                rs
            };
            let (sb, sf) = (bytes::pattern_test("src[back - 1]", &rs), bytes::pattern_test("src[fwd]", &rs));
            let _ = write!(out, "    let _ = before;\n    let n = src.len();\n    // The gap's skipped bytes, as the lean lexer reads a gap back from a token: from the record before's end (the\n    // grammar token before's, or the extra before's) to `s`, but a string's part read between, which is no record and\n    // carries the gap over (at most one: a grammar token follows each), from its first byte to its last, neither\n    // skipped. A token in a template of the grammar token before (`held`) has none since that string's part.\n    let held = pe > s;\n    let x = if held {{ xend > ps }} else {{ xend > pe }};\n    let lo = if x {{ xend }} else if held {{ ps + 1 }} else {{ pe }};\n    let mut back = s;\n    while back > lo && {sb} {{\n        back -= 1;\n    }}\n    let mut fwd = lo;\n    while !held && fwd < back && {sf} {{\n        fwd += 1;\n    }}\n    let _ = (x, code);\n    // A mask tier 1 kept over the gap: from the grammar token before's second byte (none: the file's first).\n    let from = if pe > 0 {{ ps + 1 }} else {{ 0 }};\n    let _ = from;\n    match b {{\n");
            for (bit, ask, name) in &spanned {
                let _ = writeln!(out, "        // `{name}`\n        {bit} => {ask},");
            }
            out.push_str("        _ => false,\n    }\n}\n");
        }
        out.push_str(&code_bytes.named_code());
        // The escapes made of `code` tested at their bytes (`code_escape`): their tests, and `code` of the spans.
        if let Some(r) = &self.rare {
            out.push_str(&r.named_code());
            out.push_str("/// Whether byte `q` is code: in none of the region tokens' spans read (`code_spans`, in order).\n#[inline]\n#[allow(dead_code)]\nfn code_of(spans: &[(usize, usize)], q: usize) -> bool {\n    let k = spans.partition_point(|&(a, _)| a <= q);\n    k == 0 || spans[k - 1].1 < q\n}\n\n");
        }
        // Whether a byte is code, of the records: no extra, nor a region's token, holds it.
        let mut rk = region_kinds.clone();
        rk.sort_unstable();
        rk.dedup();
        let kinds = if rk.is_empty() || rk.iter().any(|k| other_kinds.contains(k)) { "_ if false".to_owned() } else { rk.iter().map(u32::to_string).collect::<Vec<_>>().join(" | ") };
        let _ = write!(out, "\n/// Whether byte `q` is code, of tier 1's records (`recs`, the extras `xs`): no extra holds it, nor a token of a region\n/// (a string's, a character's, a name in backticks), as the grammar's `code` is none of a region's bytes.\npub fn code_at(recs: &[Rec], xs: &[Rec], q: usize) -> bool {{\n    let q = q as u32;\n    let within = |rs: &[Rec]| rs.partition_point(|r| r.start <= q).checked_sub(1).is_some_and(|k| rs[k].last >= q);\n    let k = recs.partition_point(|r| r.start <= q);\n    let region = k > 0 && recs[k - 1].last >= q && matches!(recs[k - 1].code & 0xff, {kinds});\n    !region && !within(xs)\n}}\n");
        let _ = write!(out, "\n/// The gap marks tier 2 asks of the bytes, where a rule asks one (decision 0623 step 5), by their bits: tier 1's\n/// records hold only its token tests' hits of them.\npub const ASKED: u32 = {bits:#x};\n\n/// Whether gap mark `b` holds over `src[from..to]`, the bytes since the grammar token before's first byte (`before` its\n/// word), as the lean parser asks whether a token is on a line.\n#[inline]\npub fn gap(src: &[u8], from: usize, to: usize, before: u32, b: u32) -> bool {{\n");
        if asked.is_empty() {
            out.push_str("    let _ = (src, from, to, before, b);\n    false\n}\n");
        } else {
            if asked.iter().all(|a| a.2.is_empty()) {
                out.push_str("    let _ = before;\n");
            }
            out.push_str("    match b {\n");
            for (bit, byte, unless, name) in &asked {
                let _ = writeln!(out, "        // `{name}`\n        {bit} => src[from..to].contains(&{byte:#04x}){unless},");
            }
            out.push_str("        _ => false,\n    }\n}\n");
        }
        // The passes over the file's words, in place: what reads their masks is all written now.
        out = self.render_passes(&out, "");
        out.push_str(HELPERS);
        if self.body.contains("toggle(&") {
            out.push_str(TOGGLE);
        }
        // Only what the loop calls, where it reads the bytes (decision 0655 step 3).
        if from_bytes.is_some() {
            out = drop_uncalled_fns(&out);
        }
        // One `match` of the rare tokens' first byte, a group's tests its guards (decision 0655 step 7).
        if let Some(o) = one_pick(&out) {
            out = tidy_lean(&o);
        }
        // Lexing from the middle: the token loop a block at a time, its lanes from each region a chunk may start in.
        if let Some((enters, opens)) = &enter_fns
            && let Some(t) = chunked::chunked_lean(&out, enters, opens)
        {
            out.push_str(&t);
            // The serial lexer the token loop from the middle (`lex_range`) run from the first block, as the lean lexer
            // has one loop.
            out = chunked::lean_one_loop(&out).unwrap_or(out);
        }
        // The lean lexer's micro-lexers, where a read is one (decision 0655 step 7).
        if out.lines().any(|l| !l.trim_start().starts_with("//") && l.contains("micro::"))
            && let Some(at) = out.find("\n\n")
        {
            out.insert_str(at + 2, "use rerail_simd8::micro;\n\n");
        }
        // The two-pass form: the one-byte tests of masks that read no region, of the bytes (decision 0703).
        if from_bytes.is_none() {
            let exprs: Vec<(String, Expr)> = self.nodes.iter().filter_map(|n| n.expr.clone().filter(|e| !self.regional(e)).map(|e| (n.name.clone(), e))).collect();
            out = interleave::bit_reads(&out, self.x.stmts, &exprs, &row_starts, &row_firsts);
        }
        // A string's text in place where the loop reads stage 1's masks: its markers gone.
        if reader_code.is_some() {
            out = reader::place_texts(&out, &|_| None);
        }
        // The state the loop never reads (a region's, where a reader reads the strings): not declared.
        if from_bytes.is_some() {
            out = bytes::drop_unread(&out);
        }
        Ok(out)
    }
}

/// The token loop's line that finds a token's first byte's group (`dispatch`).
const GROUP_LINE: &str = "        // The token's first byte's group, by the dispatch tables (simdjson's `classify`).\n        let c = src[s];\n        let group = (DISPATCH_LO[usize::from(c & 15)] & DISPATCH_HI[usize::from(c >> 4)]).trailing_zeros();\n";

/// Where the one pass's head goes, until its form is known.
const LEX_HEAD: &str = "\u{0}lex_on's head\u{0}";

/// The byte-pair errors' check of block `q` (its bytes `b`, its vector `v`), as simdjson's `utf8_checker::check_next_input`.
fn lookup_code(l: &crate::bitlex_pair_lookup::Lookup) -> String {
    let mut out = String::new();
    out.push_str("            // The byte-pair errors, as simdjson's `utf8_checker`: a block of ASCII holds one only where the block before left a\n            // sequence open.\n            if s::to_bitmask(v) == 0 {\n                error = s::or(error, prev_incomplete);\n            } else {\n");
    out.push_str("                // The byte before's nibbles and this byte's high nibble, each rule a bit (`check_special_cases`).\n                let p1 = s::prev(v, prev_input, 1);\n                let sc = s::and(s::and(s::lookup_16(s::high_nibbles(p1), &BYTE_1_HIGH), s::lookup_16(s::low_nibbles(p1), &BYTE_1_LOW)), s::lookup_16(s::high_nibbles(v), &BYTE_2_HIGH));\n");
    match l.xor {
        Some((x, y)) => {
            let _ = writeln!(out, "                // A continuation needed 2 or 3 bytes after a lead byte (`must_be_2_3_continuation`), against two in a row (bit 0x80).\n                let must23 = s::and(s::or(s::ge(s::prev(v, prev_input, 2), {x:#04x}), s::ge(s::prev(v, prev_input, 3), {y:#04x})), s::splat(0x80));\n                error = s::or(error, s::xor(sc, must23));");
        }
        None => out.push_str("                error = s::or(error, sc);\n"),
    }
    out.push_str("                // A sequence the block's last bytes leave open (`is_incomplete`): the bytes above `MAX_VALUE`'s.\n                prev_incomplete = s::gt_bits(v, max_value);\n            }\n            prev_input = v;\n");
    out
}

/// Whether `e` holds at a byte `b`, where that says (its classes, and the masks of them); `None` where it reads more.
/// `e` in a gap where no byte of `after` is code (`unless after` one-byte tokens): `code & C`, `C` a class of those
/// bytes, is none, and what it empties. A mask it changes is read through its definition; any other stays by name.
fn under_unless(e: &Expr, after: &[bool; 256], stmts: &[Stmt], depth: usize) -> Expr {
    if depth > 32 {
        return e.clone();
    }
    let r = |x: &Expr| under_unless(x, after, stmts, depth + 1);
    let none_but = |x: &Expr| bytes_of_expr(x, stmts).is_some_and(|set| set.iter().any(|&b| b) && (0..256).all(|i| !set[i] || after[i]));
    let code = |x: &Expr| matches!(x, Expr::Name(n) if n == "code");
    match e {
        Expr::Name(n) => match stmts.iter().rev().find_map(|s| match s {
            Stmt::Mask(m, x) if m == n => Some(x),
            _ => None,
        }) {
            Some(d) => {
                let s = r(d);
                if &s == d { e.clone() } else { s }
            }
            None => e.clone(),
        },
        Expr::And(a, b) if (code(a) && none_but(b)) || (code(b) && none_but(a)) => Expr::Empty,
        Expr::And(a, b) => match (r(a), r(b)) {
            (Expr::Empty, _) | (_, Expr::Empty) => Expr::Empty,
            (x, Expr::Not(n)) | (Expr::Not(n), x) if *n == Expr::Empty => x,
            (x, y) => Expr::And(Box::new(x), Box::new(y)),
        },
        Expr::Or(a, b) => match (r(a), r(b)) {
            (Expr::Empty, x) | (x, Expr::Empty) => x,
            (x, y) => Expr::Or(Box::new(x), Box::new(y)),
        },
        Expr::Not(a) => Expr::Not(Box::new(r(a))),
        Expr::Call(f, args) => {
            let args: Vec<Arg> = args.iter().map(|a| if let Arg::E(x) = a { Arg::E(r(x)) } else { a.clone() }).collect();
            let first_empty = matches!(args.first(), Some(Arg::E(Expr::Empty)));
            if first_empty && matches!(f.as_str(), "prev" | "next" | "fill") { Expr::Empty } else { Expr::Call(f.clone(), args) }
        }
        _ => e.clone(),
    }
}

pub(crate) fn at_byte(e: &Expr, b: u8, stmts: &[Stmt]) -> Option<bool> {
    let f = |x: &Expr| at_byte(x, b, stmts);
    match e {
        Expr::Name(n) => stmts.iter().rev().find_map(|s| match s {
            Stmt::Class(c, items) if c == n => Some(Some(items.iter().any(|&(lo, hi)| (lo..=hi).contains(&u32::from(b))))),
            Stmt::Mask(m, x) if m == n => Some(f(x)),
            _ => None,
        })?,
        Expr::Not(x) => f(x).map(|v| !v),
        Expr::And(x, y) => match (f(x), f(y)) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        },
        Expr::Or(x, y) => match (f(x), f(y)) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        },
        Expr::Xor(x, y) => Some(f(x)? ^ f(y)?),
        _ => None,
    }
}

/// The masks a start reads that its byte does not decide: each call (`escaped(B)`, `prev(X)`, …) and each name no
/// statement defines (a region's), by its text.
fn atoms(e: &Expr, stmts: &[Stmt], out: &mut Vec<(String, Expr)>) {
    match e {
        Expr::Name(n) => match stmts.iter().rev().find(|s| matches!(s, Stmt::Class(c, _) | Stmt::Mask(c, _) if c == n)) {
            Some(Stmt::Mask(_, x)) => atoms(x, stmts, out),
            Some(_) => {}
            None => {
                if !out.iter().any(|a| a.0 == *n) {
                    out.push((n.clone(), e.clone()));
                }
            }
        },
        Expr::Call(..) => {
            let k = format!("{e:?}");
            if !out.iter().any(|a| a.0 == k) {
                out.push((k, e.clone()));
            }
        }
        Expr::Not(x) => atoms(x, stmts, out),
        Expr::And(x, y) | Expr::Or(x, y) | Expr::Xor(x, y) => {
            atoms(x, stmts, out);
            atoms(y, stmts, out);
        }
        _ => {}
    }
}

/// Whether `e` is false at byte `b` whatever the masks its byte does not decide hold (`atoms`).
fn false_at(e: &Expr, b: u8, stmts: &[Stmt]) -> bool {
    let mut ats = Vec::new();
    atoms(e, stmts, &mut ats);
    ats.len() <= 16 && (0..1u32 << ats.len()).all(|v| at_atoms(e, b, stmts, &ats, v) == Some(false))
}

/// A mask's code with no `& lv` (the file's bits): `(!x)` left `!x`.
fn without_lv(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(k) = rest.find(" & lv") {
        let after = &rest[k + 5..];
        if after.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '[') {
            out.push_str(&rest[..k + 5]);
        } else {
            out.push_str(&rest[..k]);
        }
        rest = after;
    }
    out.push_str(rest);
    // `(!name)` is `!name`.
    let mut s = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(k) = rest.find("(!") {
        let tail = &rest[k + 2..];
        let id = tail.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(tail.len());
        if id > 0 && tail[id..].starts_with(')') {
            s.push_str(&rest[..k]);
            s.push('!');
            s.push_str(&tail[..id]);
            rest = &tail[id + 1..];
        } else {
            s.push_str(&rest[..k + 2]);
            rest = tail;
        }
    }
    s.push_str(rest);
    s
}

/// `e` at byte `b`, the atoms valued `v`; `None` where it reads what is neither.
fn at_atoms(e: &Expr, b: u8, stmts: &[Stmt], atoms: &[(String, Expr)], v: u32) -> Option<bool> {
    let f = |x: &Expr| at_atoms(x, b, stmts, atoms, v);
    let atom = |k: &str| atoms.iter().position(|a| a.0 == k).map(|i| v >> i & 1 == 1);
    match e {
        Expr::Name(n) => match stmts.iter().rev().find(|s| matches!(s, Stmt::Class(c, _) | Stmt::Mask(c, _) if c == n)) {
            Some(Stmt::Class(_, items)) => Some(items.iter().any(|&(lo, hi)| (lo..=hi).contains(&u32::from(b)))),
            Some(Stmt::Mask(_, x)) => f(x),
            _ => atom(n),
        },
        Expr::Call(..) => atom(&format!("{e:?}")),
        Expr::Not(x) => f(x).map(|v| !v),
        Expr::And(x, y) => Some(f(x)? & f(y)?),
        Expr::Or(x, y) => Some(f(x)? | f(y)?),
        Expr::Xor(x, y) => Some(f(x)? ^ f(y)?),
        _ => None,
    }
}

/// The records `u` as a mask the grammar names, where the two differ only at bytes an error of tier 1 refuses the
/// file at: simdjson's `structural_start`, where a token's start (a string's quote, the region's opener) is not the
/// mask's and an error refuses the bytes between.
///
/// Proved by enumeration: each byte, and each value of the atoms (`atoms`) the starts and errors read, where an
/// escaped byte's `B` is before it (`escaped(B)` makes `prev(X)` true for each class mask `X` holding `B`).
fn refused_equal(u: &Expr, stmts: &[Stmt]) -> Option<Expr> {
    let covered = piece_covers(stmts);
    let errors: Vec<&Expr> = stmts.iter().enumerate().filter(|(i, _)| !covered.contains(i)).filter_map(|(_, s)| if let Stmt::Error(_, e) = s { Some(e) } else { None }).collect();
    // The candidates: the masks the terms of `u` have as a conjunct.
    let mut names = Vec::new();
    fn conj(e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::And(a, b) => {
                conj(a, out);
                conj(b, out);
            }
            Expr::Or(a, b) => {
                conj(a, out);
                conj(b, out);
            }
            Expr::Name(n) => out.push(n.clone()),
            _ => {}
        }
    }
    conj(u, &mut names);
    names.dedup();
    let class_of = |x: &Expr| -> Option<[bool; 256]> {
        let mut set = [false; 256];
        for b in 0..=255u8 {
            set[usize::from(b)] = at_byte(x, b, stmts)?;
        }
        Some(set)
    };
    for n in names {
        if !stmts.iter().any(|s| matches!(s, Stmt::Mask(m, _) if *m == n)) {
            continue;
        }
        let m = Expr::Name(n.clone());
        let mut ats = Vec::new();
        atoms(u, stmts, &mut ats);
        atoms(&m, stmts, &mut ats);
        // Only the errors that read the atoms alone (and classes) can be weighed.
        let errs: Vec<&Expr> = errors
            .iter()
            .copied()
            .filter(|e| {
                let mut a = ats.clone();
                atoms(e, stmts, &mut a);
                a.len() == ats.len()
            })
            .collect();
        if ats.len() > 12 || errs.is_empty() {
            continue;
        }
        // `escaped(B)` before `prev(X)`, `B` within `X`.
        let mut implies = Vec::new();
        for (i, (_, ei)) in ats.iter().enumerate() {
            let Expr::Call(f, args) = ei else { continue };
            let [Arg::E(bx)] = args.as_slice() else { continue };
            if f != "escaped" {
                continue;
            }
            let Some(bset) = class_of(bx) else { continue };
            for (j, (_, ej)) in ats.iter().enumerate() {
                let Expr::Call(g, a2) = ej else { continue };
                let x = match a2.as_slice() {
                    [Arg::E(x)] | [Arg::E(x), Arg::N(1)] if g == "prev" => x,
                    _ => continue,
                };
                if let Some(xs) = class_of(x)
                    && (0..256).all(|c| !bset[c] || xs[c])
                {
                    implies.push((i, j));
                }
            }
        }
        let ok = (0..1u32 << ats.len()).filter(|v| implies.iter().all(|&(i, j)| v >> i & 1 == 0 || v >> j & 1 == 1)).all(|v| {
            (0..=255u8).all(|b| {
                let err = errs.iter().any(|e| at_atoms(e, b, stmts, &ats, v) == Some(true));
                err || at_atoms(u, b, stmts, &ats, v).is_some_and(|x| Some(x) == at_atoms(&m, b, stmts, &ats, v))
            })
        });
        if ok {
            return Some(m);
        }
    }
    None
}

/// `a | b | …` with the conjuncts every term has taken out once: `(a' | b' | …) & c`; `c` alone where `a' | b' | …`
/// is classes holding every byte `c` can hold (simdjson's `structural_start`: each token's start `structural_start &
/// C`, their union `structural_start`).
fn factored(e: &Expr, stmts: &[Stmt]) -> Expr {
    fn terms<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
        match e {
            Expr::Or(a, b) => {
                terms(a, out);
                terms(b, out);
            }
            e => out.push(e),
        }
    }
    fn conj(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::And(a, b) => {
                conj(a, out);
                conj(b, out);
            }
            e => out.push(e.clone()),
        }
    }
    let mut ts = Vec::new();
    terms(e, &mut ts);
    let cs: Vec<Vec<Expr>> = ts
        .iter()
        .map(|t| {
            let mut c = Vec::new();
            conj(t, &mut c);
            c
        })
        .collect();
    let key = |e: &Expr| format!("{e:?}");
    let common: Vec<Expr> = cs[0].iter().filter(|c| cs.iter().all(|t| t.iter().any(|x| key(x) == key(c)))).cloned().collect();
    // Each term keeps something past the common part, or the factoring says nothing.
    if ts.len() < 2 || common.is_empty() || cs.iter().any(|t| t.len() <= common.len()) {
        return e.clone();
    }
    let and = |v: Vec<Expr>| v.into_iter().reduce(|a, b| Expr::And(Box::new(a), Box::new(b))).expect("a conjunct");
    let rest = cs.into_iter().map(|t| and(t.into_iter().filter(|x| !common.iter().any(|c| key(c) == key(x))).collect())).reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))).expect("a term");
    let common = and(common);
    if (0..=255u8).all(|b| at_byte(&common, b, stmts) == Some(false) || at_byte(&rest, b, stmts) == Some(true)) {
        return common;
    }
    Expr::And(Box::new(rest), Box::new(common))
}

/// Class `set`'s code in stage 1: one compare where it is one byte, else its nibble-table bits, each a product of high
/// nibbles and low nibbles, in the first pair of `pairs` with room.
fn class_code(pairs: &mut Vec<Vec<Rect>>, set: &[bool; 256]) -> String {
    let bytes: Vec<u8> = (0..=255u8).filter(|&c| set[usize::from(c)]).collect();
    match bytes.as_slice() {
        [] => "0".to_owned(),
        [c] => format!("s::eq_mask(v, {c:#04x}) & lv"),
        _ => {
            // Its bytes by high nibble; the high nibbles with the same low ones are one bit.
            let mut lows = [0u16; 16];
            for &c in &bytes {
                lows[usize::from(c >> 4)] |= 1 << (c & 15);
            }
            let mut rects: Vec<Rect> = Vec::new();
            for (h, &l) in lows.iter().enumerate() {
                if l == 0 {
                    continue;
                }
                match rects.iter_mut().find(|r| r.1 == l) {
                    Some(r) => r.0 |= 1 << h,
                    None => rects.push((1 << h, l)),
                }
            }
            let mut tests = Vec::new();
            let mut left = rects;
            while !left.is_empty() {
                // The first pair with room for all it lacks of them, else a new pair.
                let fits = |p: &Vec<Rect>, rs: &[Rect]| p.len() + rs.iter().filter(|r| !p.contains(r)).count() <= 8;
                let p = match pairs.iter().position(|p| fits(p, &left)) {
                    Some(p) => p,
                    None => {
                        pairs.push(Vec::new());
                        pairs.len() - 1
                    }
                };
                let mut bits = 0u8;
                let mut rest = Vec::new();
                for r in left {
                    let pair = &mut pairs[p];
                    match pair.iter().position(|x| *x == r) {
                        Some(b) => bits |= 1 << b,
                        None if pair.len() < 8 => {
                            bits |= 1 << pair.len();
                            pair.push(r);
                        }
                        None => rest.push(r),
                    }
                }
                tests.push(format!("s::to_bitmask(s::test(c{p}, s::splat({bits:#04x})))"));
                left = rest;
            }
            if tests.len() == 1 { format!("{} & lv", tests[0]) } else { format!("({}) & lv", tests.join(" | ")) }
        }
    }
}

/// A read's arm at its closer `c` (`Some(c) => …`), its region's masks written as the walk writes them (`Gen::regions`):
/// its opener at `s`, its fill to the closer, the hidden bytes after its opener through the region's last (`lw_…`):
/// `region_last`, the walk's, where the token's closers are its parts' (a template's `${` to the region's `$`).
fn with_walk_writes(arm: &str, kind: &str, hidden: &str, region_last: Option<&str>) -> String {
    let k = ident(kind);
    let end = region_last.map_or_else(|| "last + 1".to_owned(), |l| format!("{l} + 1"));
    format!("{{\n                    let last = {arm};\n                    set(&mut lw_o_{k}, s, s + 1);\n                    set(&mut lw_f_{k}, s, c);\n                    set(&mut lw_{h}, s + 1, {end});\n                    last\n                }}", h = ident(hidden))
}

/// A read's arm at its closer `c` (`Some(c) => …`), keeping `c` as `close` first.
fn with_close(arm: &str) -> String {
    match arm.strip_prefix("{\n") {
        Some(rest) => format!("{{\n                    close = c;\n{rest}"),
        None => format!("{{\n                    close = c;\n                    {arm}\n                }}"),
    }
}

/// Whether `e` reads mask `name`, itself or through the masks it reads (`defs`).
pub fn reads_mask(e: &Expr, name: &str, defs: &HashMap<String, Expr>) -> bool {
    let e = substitute(e, &[(name, &Expr::Name(format!("{name}'")))], defs);
    fn has(e: &Expr, n: &str) -> bool {
        match e {
            Expr::Name(m) => m == n,
            Expr::Empty | Expr::Test { .. } => false,
            Expr::Not(a) => has(a, n),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => has(a, n) || has(b, n),
            Expr::Call(_, args) => args.iter().any(|a| matches!(a, Arg::E(e) if has(e, n))),
        }
    }
    has(&e, &format!("{name}'"))
}

/// Where a token's rule is a run (`fill`'s terms, `|`ed) and `test` a union of its terms, both as its kind's assumptions
/// read them (`in KIND`): the terms', a bit each in the order the run reads them (`Bytes::forward_run`). A test of
/// one byte of `test` over the token is then whether the run read one of them, as the lean lexer knows it read a
/// number's fraction (`ever_in`).
fn run_terms(test: &Expr, rule: &Option<TokenRule>, kind: &str, assumed: &[(Option<String>, String, Expr, bool)], defs: &HashMap<String, Expr>) -> Option<u32> {
    let Some(TokenRule::Run(r)) = rule else { return None };
    let these: Vec<(&str, &Expr)> = assumed.iter().filter(|a| a.0.as_deref() == Some(kind)).map(|a| (a.1.as_str(), &a.2)).collect();
    if these.is_empty() {
        return None;
    }
    fn ors(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Or(a, b) => {
                ors(a, out);
                ors(b, out);
            }
            e => out.push(e.clone()),
        }
    }
    let (mut terms, mut asked) = (Vec::new(), Vec::new());
    ors(&substitute(r, &these, defs), &mut terms);
    ors(&substitute(test, &these, defs), &mut asked);
    if terms.len() < 2 || terms.len() > 32 {
        return None;
    }
    asked.iter().try_fold(0u32, |m, a| terms.iter().position(|t| t == a).map(|k| m | 1 << k))
}

/// `e` with `assumed`'s masks read as their expressions (decision 0607's `in KIND`): each mask whose
/// expression reads one of them, by `defs`, written out to where it does; the others kept by name.
pub fn substitute(e: &Expr, assumed: &[(&str, &Expr)], defs: &HashMap<String, Expr>) -> Expr {
    fn reads(n: &str, assumed: &[(&str, &Expr)], defs: &HashMap<String, Expr>, memo: &mut HashMap<String, bool>) -> bool {
        if assumed.iter().any(|(a, _)| *a == n) {
            return true;
        }
        if let Some(&r) = memo.get(n) {
            return r;
        }
        memo.insert(n.to_owned(), false);
        let r = defs.get(n).is_some_and(|d| names_in(d).iter().any(|m| reads(m, assumed, defs, memo)));
        memo.insert(n.to_owned(), r);
        r
    }
    fn names_in(e: &Expr) -> Vec<String> {
        match e {
            Expr::Name(n) => vec![n.clone()],
            Expr::Empty | Expr::Test { .. } => Vec::new(),
            Expr::Not(a) => names_in(a),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => [names_in(a), names_in(b)].concat(),
            Expr::Call(_, args) => args.iter().flat_map(|a| if let Arg::E(e) = a { names_in(e) } else { Vec::new() }).collect(),
        }
    }
    fn go(e: &Expr, assumed: &[(&str, &Expr)], defs: &HashMap<String, Expr>, memo: &mut HashMap<String, bool>) -> Expr {
        match e {
            Expr::Name(n) => {
                if let Some((_, a)) = assumed.iter().find(|(a, _)| a == n) {
                    (*a).clone()
                } else if reads(n, assumed, defs, memo) {
                    go(&defs[n], assumed, defs, memo)
                } else {
                    e.clone()
                }
            }
            Expr::Empty | Expr::Test { .. } => e.clone(),
            Expr::Not(a) => simplify(Expr::Not(Box::new(go(a, assumed, defs, memo)))),
            Expr::And(a, b) => simplify(Expr::And(Box::new(go(a, assumed, defs, memo)), Box::new(go(b, assumed, defs, memo)))),
            Expr::Or(a, b) => simplify(Expr::Or(Box::new(go(a, assumed, defs, memo)), Box::new(go(b, assumed, defs, memo)))),
            Expr::Xor(a, b) => simplify(Expr::Xor(Box::new(go(a, assumed, defs, memo)), Box::new(go(b, assumed, defs, memo)))),
            Expr::Call(f, args) => Expr::Call(f.clone(), args.iter().map(|a| if let Arg::E(x) = a { Arg::E(go(x, assumed, defs, memo)) } else { a.clone() }).collect()),
        }
    }
    go(e, assumed, defs, &mut HashMap::new())
}

/// `e` with its constants folded: `empty` (none) and `~empty` (every byte).
/// `simplify` at each level of `e`, from its leaves.
/// `e` with each subexpression `target` is (by its form) as `with`.
fn subst_expr(e: &Expr, target: &Expr, with: &Expr) -> Expr {
    if format!("{e:?}") == format!("{target:?}") {
        return with.clone();
    }
    let s = |a: &Expr| Box::new(subst_expr(a, target, with));
    match e {
        Expr::Not(a) => Expr::Not(s(a)),
        Expr::And(a, b) => Expr::And(s(a), s(b)),
        Expr::Or(a, b) => Expr::Or(s(a), s(b)),
        Expr::Xor(a, b) => Expr::Xor(s(a), s(b)),
        Expr::Call(f, args) => Expr::Call(f.clone(), args.iter().map(|a| match a {
            Arg::E(x) => Arg::E(subst_expr(x, target, with)),
            a => a.clone(),
        }).collect()),
        e => e.clone(),
    }
}

/// `e` with each name whose definition reaches a frame of a count the loop keeps (`kept_frames`) as its definition,
/// so the frame is a term of `e` itself.
fn inline_frames(e: &Expr, ups: &[(String, String)], defs: &HashMap<String, Expr>, depth: u32) -> Expr {
    let r = |a: &Expr| Box::new(inline_frames(a, ups, defs, depth));
    match e {
        Expr::Name(n) if depth < 64 => match defs.get(n) {
            Some(d) => {
                let d = inline_frames(d, ups, defs, depth + 1);
                let mut fs = Vec::new();
                kept_frames(&d, ups, &mut fs);
                if fs.is_empty() { e.clone() } else { d }
            }
            None => e.clone(),
        },
        Expr::Not(a) => Expr::Not(r(a)),
        Expr::And(a, b) => Expr::And(r(a), r(b)),
        Expr::Or(a, b) => Expr::Or(r(a), r(b)),
        Expr::Xor(a, b) => Expr::Xor(r(a), r(b)),
        e => e.clone(),
    }
}

/// The frames of counts the loop keeps in `e` (`C.frame(a)`, `a` the count's own up, `ups`): each the test, and its
/// count's name. A frame then holds where the count is past 0.
fn kept_frames(e: &Expr, ups: &[(String, String)], out: &mut Vec<(Expr, String)>) {
    match e {
        Expr::Test { target, method, arg: Some(a), .. } if method == "frame" && ups.iter().any(|(n, u)| n == target && *u == format!("{a:?}")) => {
            if !out.iter().any(|(t, _)| format!("{t:?}") == format!("{e:?}")) {
                out.push((e.clone(), target.clone()));
            }
        }
        Expr::Not(a) => kept_frames(a, ups, out),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
            kept_frames(a, ups, out);
            kept_frames(b, ups, out);
        }
        Expr::Call(_, args) => {
            for a in args {
                if let Arg::E(x) = a {
                    kept_frames(x, ups, out);
                }
            }
        }
        _ => {}
    }
}

fn simplify_all(e: Expr) -> Expr {
    let s = |a: Box<Expr>| Box::new(simplify_all(*a));
    simplify(match e {
        Expr::Not(a) => Expr::Not(s(a)),
        Expr::And(a, b) => Expr::And(s(a), s(b)),
        Expr::Or(a, b) => Expr::Or(s(a), s(b)),
        Expr::Xor(a, b) => Expr::Xor(s(a), s(b)),
        e => e,
    })
}

fn simplify(e: Expr) -> Expr {
    let all = |x: &Expr| matches!(x, Expr::Not(a) if matches!(**a, Expr::Empty));
    match e {
        Expr::Not(a) => match *a {
            Expr::Not(b) => *b,
            a => Expr::Not(Box::new(a)),
        },
        Expr::Call(f, args) if (f == "prev" || f == "next") && matches!(args.first(), Some(Arg::E(Expr::Empty))) => Expr::Empty,
        // A fill whose start holds nowhere holds nowhere.
        Expr::Call(f, args) if f == "fill" && matches!(args.first(), Some(Arg::E(Expr::Empty))) => Expr::Empty,
        Expr::And(a, b) if a == b => *a,
        Expr::Or(a, b) if a == b => *a,
        Expr::And(a, b) => {
            if matches!(*a, Expr::Empty) || matches!(*b, Expr::Empty) {
                Expr::Empty
            } else if all(&a) {
                *b
            } else if all(&b) {
                *a
            } else {
                Expr::And(a, b)
            }
        }
        Expr::Or(a, b) => {
            if all(&a) || all(&b) {
                Expr::Not(Box::new(Expr::Empty))
            } else if matches!(*a, Expr::Empty) {
                *b
            } else if matches!(*b, Expr::Empty) {
                *a
            } else {
                Expr::Or(a, b)
            }
        }
        Expr::Xor(a, b) => {
            if matches!(*a, Expr::Empty) {
                *b
            } else if matches!(*b, Expr::Empty) {
                *a
            } else {
                Expr::Xor(a, b)
            }
        }
        e => e,
    }
}

/// The regions a start's test is one of (`open == K`, or several of those or'd), as `at_start` writes it.
fn regions_of(t: &str) -> Option<Vec<usize>> {
    let t = t.replace(['(', ')'], "");
    t.split(" || ").map(|x| x.strip_prefix("open == ").and_then(|k| k.parse().ok())).collect()
}

/// `s`'s lines at `p`.
/// The parts of `t` split at `op` (` && ` or ` || `) outside parentheses, its own outer ones
/// taken off.
fn parts_of<'a>(t: &'a str, op: &str) -> Vec<&'a str> {
    let inner = |t: &'a str| -> &'a str {
        if !(t.starts_with('(') && t.ends_with(')')) {
            return t;
        }
        // The outer parentheses are one pair where the depth is above 0 to the last byte.
        let mut depth = 0i32;
        for (i, c) in t.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 && i + 1 < t.len() {
                return t;
            }
        }
        &t[1..t.len() - 1]
    };
    let mut out = Vec::new();
    let mut todo = vec![inner(t)];
    while let Some(t) = todo.pop() {
        let (mut depth, mut from, mut split) = (0i32, 0usize, false);
        let b = t.as_bytes();
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'(' | b'{' | b'[' => depth += 1,
                b')' | b'}' | b']' => depth -= 1,
                _ if depth == 0 && t[i..].starts_with(op) => {
                    todo.push(inner(&t[from..i]));
                    from = i + op.len();
                    i = from;
                    split = true;
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        if split {
            todo.push(inner(&t[from..]));
        } else {
            out.push(t);
        }
    }
    out.reverse();
    out
}

/// `t` with each `open == K` known where the regions `opens` may be open (`usize::MAX`: none), and
/// what is then known of it.
fn fold_open(t: &str, opens: &[String]) -> String {
    let mut out = t.to_owned();
    let mut i = 0;
    while let Some(k) = out[i..].find("open == ") {
        let at = i + k;
        let v: String = out[at + 8..].chars().take_while(|c| c.is_alphanumeric() || *c == ':' || *c == '_').collect();
        let known = if !opens.contains(&v) {
            Some("false")
        } else if opens.len() == 1 {
            Some("true")
        } else {
            None
        };
        match known {
            Some(b) => {
                out.replace_range(at..at + 8 + v.len(), b);
                i = at + b.len();
            }
            None => i = at + 8 + v.len(),
        }
    }
    fold_bool(&out)
}

/// `t`, with its `true`s and `false`s taken in.
fn fold_bool(t: &str) -> String {
    let t = t.trim();
    for (op, unit, zero) in [(" || ", "false", "true"), (" && ", "true", "false")] {
        let ps = parts_of(t, op);
        if ps.len() > 1 {
            let mut kept: Vec<String> = Vec::new();
            for p in ps {
                let f = fold_bool(p);
                if f == zero {
                    return zero.to_owned();
                }
                if f != unit {
                    kept.push(f);
                }
            }
            return match kept.len() {
                0 => unit.to_owned(),
                1 => kept.pop().unwrap_or_default(),
                _ => format!("({})", kept.join(op)),
            };
        }
    }
    if let Some(inner) = t.strip_prefix('!') {
        return match fold_bool(inner).as_str() {
            "true" => "false".to_owned(),
            "false" => "true".to_owned(),
            f if f.starts_with('(') || !f.contains(' ') => format!("!{f}"),
            f => format!("!({f})"),
        };
    }
    let ps = parts_of(t, " && ");
    if ps.len() == 1 && ps[0] != t {
        return fold_bool(ps[0]);
    }
    t.to_owned()
}

/// `a && b`, each conjunct once, less a disjunction one of the others is a part of (`x && (x ||
/// y)` is `x`).
fn absorb(a: &str, b: &str) -> String {
    let mut cs: Vec<&str> = Vec::new();
    for c in parts_of(a, " && ").into_iter().chain(parts_of(b, " && ")) {
        if !cs.contains(&c) {
            cs.push(c);
        }
    }
    let keep: Vec<&str> = cs.iter().copied().filter(|c| {
        let ds = parts_of(c, " || ");
        !(ds.len() > 1 && cs.iter().any(|o| o != c && ds.contains(o)))
    }).collect();
    // A disjunction `parts_of` took out of its parentheses goes back in them: `&&` binds closer.
    let conj = |c: &str| if parts_of(c, " || ").len() > 1 { format!("({c})") } else { c.to_owned() };
    let mut out = String::new();
    for (i, c) in keep.iter().enumerate() {
        out = if i == 0 { conj(c) } else { format!("({out} && {})", conj(c)) };
    }
    out
}

/// `if a { x } else if b { y } else { none }` of `chain`, to its first test that is `true`.
fn if_chain(chain: &[(String, String)], none: &str, at: &str) -> String {
    let mut out = String::new();
    for (i, (c, v)) in chain.iter().enumerate() {
        // `true` after a test build's checks: the checks, then the value.
        let checks = c.strip_prefix('{').and_then(|b| b.trim_end().strip_suffix('}')).and_then(|b| b.trim_end().strip_suffix("true")).filter(|b| {
            let mut test = false;
            b.lines().map(str::trim).filter(|l| !l.is_empty()).all(|l| {
                let ok = l.starts_with("//") || l == "#[cfg(feature = \"test-hooks\")]" || (test && l.starts_with("assert"));
                test = l == "#[cfg(feature = \"test-hooks\")]";
                ok
            })
        });
        if c == "true" || checks.is_some() {
            let lines: String = checks.iter().flat_map(|b| b.lines()).map(str::trim).filter(|l| !l.is_empty()).map(|l| format!("{at}    {l}\n")).collect();
            if i == 0 && lines.is_empty() {
                return v.clone();
            }
            let _ = write!(out, "{}{{\n{lines}{at}    {v}\n{at}}}", if i == 0 { "" } else { "else " });
            return out;
        }
        let _ = write!(out, "{}if {c} {{\n{at}    {v}\n{at}}} ", if i == 0 { "" } else { "else " });
    }
    let _ = write!(out, "else {{\n{at}    {none}\n{at}}}");
    out
}

/// `t` without its blanks at its ends and the brackets around the whole of it.
fn bare(t: &str) -> &str {
    let mut t = t.trim();
    while t.starts_with('(') && t.ends_with(')') && bytes::closing(&t[1..]) == Some(t.len() - 2) {
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// The token loop's picks of a row (`match group {`), as the lean lexer's `match` of a token's first byte: in a chain of
/// tests (`if A {` … `} else if B {`), a test that is the negation of one before it (`!(A)`, or `A` after `!(A)`) holds
/// where it is asked, and is the chain's `else` (the `else` after it reached by none); and the arms whose values are the
/// same are one arm, its patterns each's (`11 | 13`, the two quotes).
fn picks_tidied(code: &str) -> String {
    let negates = |a: &str, b: &str| bare(a).strip_prefix('!').is_some_and(|x| bare(x) == bare(b));
    let mut out = String::new();
    // Each open chain: its indent, its tests, whether a test of it always holds.
    let mut chains: Vec<(usize, Vec<String>, bool)> = Vec::new();
    // The indent of the chain whose `else` none reaches, while its lines go.
    let mut skip: Option<usize> = None;
    for l in code.split_inclusive('\n') {
        let t = l.trim_end_matches('\n');
        let body = t.trim_start();
        let pad = t.len() - body.len();
        if let Some(p) = skip {
            if pad == p && body.starts_with('}') {
                skip = None;
                chains.retain(|ch| ch.0 < p);
                out.push_str(l);
            }
            continue;
        }
        let cond_of = |r: &str| r.strip_suffix(" {").map(str::to_owned);
        if let Some(c) = body.strip_prefix("} else if ").and_then(cond_of) {
            if let Some(ch) = chains.iter_mut().rev().find(|ch| ch.0 == pad) {
                if !ch.2 && ch.1.iter().any(|b| negates(&c, b) || negates(b, &c)) {
                    ch.2 = true;
                    let _ = writeln!(out, "{}}} else {{", &t[..pad]);
                    continue;
                }
                ch.1.push(c);
            }
        } else if body == "} else {" {
            if chains.iter().rev().find(|ch| ch.0 == pad).is_some_and(|ch| ch.2) {
                skip = Some(pad);
                continue;
            }
        } else if let Some(c) = body.split_once(" => if ").and_then(|(_, r)| cond_of(r)).or_else(|| body.strip_prefix("if ").and_then(cond_of)) {
            chains.retain(|ch| ch.0 < pad);
            chains.push((pad, vec![c], false));
        } else if body.starts_with('}') {
            chains.retain(|ch| ch.0 < pad);
        }
        out.push_str(l);
    }
    merged_picks(&out)
}

/// `code` with each `match group {`'s arms whose values are the same one arm (`picks_tidied`).
fn merged_picks(code: &str) -> String {
    let lines: Vec<&str> = code.split_inclusive('\n').collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        out.push_str(lines[i]);
        if !lines[i].trim_end().ends_with("match group {") {
            i += 1;
            continue;
        }
        let pad = lines[i].len() - lines[i].trim_start().len() + 4;
        let at = " ".repeat(pad);
        let head = format!("{at}// `");
        i += 1;
        // An arm's head: a comment of its bytes, then its patterns (the groups' numbers).
        let arm_at = |i: usize| lines[i].starts_with(&head) && lines.get(i + 1).and_then(|l| l.strip_prefix(&at)).is_some_and(|l| l.starts_with(|c: char| c.is_ascii_digit()));
        // The arms: its head, its value, to the next arm's head.
        let mut arms: Vec<(String, String, String)> = Vec::new();
        while i < lines.len() && arm_at(i) {
            let shown = lines[i].trim_end().strip_prefix(&head).and_then(|c| c.strip_suffix('`')).unwrap_or("").to_owned();
            i += 1;
            let Some((pats, first)) = lines.get(i).and_then(|l| l.strip_prefix(&at)).and_then(|l| l.split_once(" => ")) else { break };
            let mut value = first.to_owned();
            i += 1;
            while i < lines.len() && !arm_at(i) && !lines[i].starts_with(&format!("{at}_ =>")) && lines[i].len() - lines[i].trim_start().len() > pad - 4 {
                value.push_str(lines[i]);
                i += 1;
            }
            match arms.iter_mut().find(|a| a.2 == value) {
                Some(a) => {
                    a.0.push_str(&shown);
                    a.1 = format!("{} | {pats}", a.1);
                }
                None => arms.push((shown, pats.to_owned(), value)),
            }
        }
        for (shown, pats, value) in &arms {
            let _ = write!(out, "{head}{shown}`\n{at}{pats} => {value}");
        }
    }
    out
}

/// `text` with each `from` that is no part of a longer name (`uses`) `to`.
fn replace_word(text: &str, from: &str, to: &str) -> String {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut last = 0;
    for (i, _) in text.match_indices(from) {
        if i < last || text[..i].chars().next_back().is_some_and(ident) {
            continue;
        }
        out.push_str(&text[last..i]);
        out.push_str(to);
        last = i + from.len();
    }
    out.push_str(&text[last..]);
    out
}

fn indent(s: &str, p: &str) -> String {
    s.lines().map(|l| if l.is_empty() { "\n".to_owned() } else { format!("{p}{l}\n") }).collect()
}

/// The word operations the masks are made of, and the token loop's searches.
/// The helpers of `HELPERS` that `code` calls, outside its comments, and those they call.
fn used_helpers(code: &str) -> String {
    let called = |text: &str, name: &str| text.lines().filter(|l| !l.trim_start().starts_with("//")).any(|l| l.contains(&format!("{name}(")) && !l.contains(&format!("fn {name}(")));
    // Each helper: its doc comment, attributes and body, up to the next's.
    let mut parts: Vec<(String, String)> = Vec::new();
    for chunk in HELPERS.split("\n\n") {
        let Some(name) = chunk.lines().find_map(|l| l.strip_prefix("fn ")).and_then(|l| l.split(['(', '<']).next()) else { continue };
        parts.push((name.to_owned(), chunk.trim_matches('\n').to_owned()));
    }
    let mut keep = vec![false; parts.len()];
    let mut text = code.to_owned();
    loop {
        let mut more = false;
        for (k, (name, body)) in parts.iter().enumerate() {
            if !keep[k] && called(&text, name) {
                keep[k] = true;
                text.push_str(body);
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    parts.iter().zip(keep).filter(|(_, k)| *k).map(|((_, b), _)| format!("\n{b}\n")).collect()
}

const HELPERS: &str = r#"
/// Block `q`'s 64 bytes; the last block's past the file are 0x00.
#[inline(always)]
fn block(src: &[u8], q: usize) -> [u8; 64] {
    let at = 64 * q;
    match src.get(at..at + 64) {
        Some(b) => b.try_into().expect("64 bytes"),
        None => {
            let mut b = [0u8; 64];
            b[..src.len() - at].copy_from_slice(&src[at..]);
            b
        }
    }
}

/// `prev(x, k)`'s word `i`: each byte's bit from `k` bytes before.
#[inline(always)]
fn prev(x: &[u64], i: usize, k: u32) -> u64 {
    x[i] << k | if i > 0 { x[i - 1] >> (64 - k) } else { 0 }
}

/// `next(x, k)`'s word `i`: each byte's bit from `k` bytes after.
#[inline(always)]
fn next(x: &[u64], i: usize, k: u32) -> u64 {
    x[i] >> k | x.get(i + 1).map_or(0, |w| w << (64 - k))
}

/// `fill(s, e)`: from each byte of `s` up to, not including, the next of `e`; one add a word,
/// its carry the next word's.
fn fill(s: &[u64], e: &[u64]) -> Vec<u64> {
    let mut cin = 0u64;
    s.iter()
        .zip(e)
        .map(|(&s, &e)| {
            let b = !e | s;
            let into = s.wrapping_add(b).wrapping_add(cin) ^ s ^ b;
            let f = s | (!e & into);
            cin = f >> 63;
            f
        })
        .collect()
}

/// `escaped(x)`: simdjson's escaped bytes, each byte after an odd run of `x`'s, a word at a time
/// with one carry bit.
fn escaped(x: &[u64]) -> Vec<u64> {
    const ODD: u64 = 0xaaaa_aaaa_aaaa_aaaa;
    let mut carry = 0u64;
    x.iter()
        .map(|&bs| {
            if bs == 0 {
                return std::mem::take(&mut carry);
            }
            let potential = bs & !carry;
            let series = ((potential << 1) | ODD).wrapping_sub(potential);
            let escape_and_terminal = series ^ ODD;
            let escaped = escape_and_terminal ^ (bs | carry);
            carry = (escape_and_terminal & bs) >> 63;
            escaped
        })
        .collect()
}

/// Whether `x` holds anywhere.
fn any(x: &[u64]) -> bool {
    x.iter().any(|&w| w != 0)
}

/// Whether `x` holds at byte `i`.
#[inline(always)]
fn bit(x: &[u64], i: usize) -> bool {
    x.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
}

/// `x`'s first bit at or after byte `from`, a word at a time.
#[inline(always)]
fn first_bit(x: &[u64], from: usize) -> Option<usize> {
    let mut q = from / 64;
    let mut w = x.get(q)? & (!0u64 << (from % 64));
    while w == 0 {
        q += 1;
        w = *x.get(q)?;
    }
    Some(64 * q + w.trailing_zeros() as usize)
}

/// The first byte at or after `from` that `x` does not hold, before `n`.
#[inline(always)]
fn first_clear(x: &[u64], from: usize, n: usize) -> Option<usize> {
    let mut q = from / 64;
    if from >= n {
        return None;
    }
    let mut w = !x.get(q).copied().unwrap_or(0) & (!0u64 << (from % 64));
    while w == 0 {
        q += 1;
        if 64 * q >= n {
            return None;
        }
        w = !x.get(q).copied().unwrap_or(0);
    }
    let i = 64 * q + w.trailing_zeros() as usize;
    (i < n).then_some(i)
}

/// The last byte of the run of `r`'s bits after byte `s` with one bit of `d` in it at most: the second ends the
/// run before it, as a lexer reads a number's one `.` and stops at the next.
#[inline(always)]
fn run_once_last(r: &[u64], d: &[u64], s: usize) -> usize {
    let l = run_last(r, s);
    match first_in(d, s + 1, l).and_then(|p| first_in(d, p + 1, l)) {
        Some(q) => q - 1,
        None => l,
    }
}

/// The last byte of the run of `r`'s bits after byte `s`: `s` with none, a word at a time.
#[inline(always)]
fn run_last(r: &[u64], s: usize) -> usize {
    let mut i = s + 1;
    loop {
        let Some(&w) = r.get(i / 64) else { return i - 1 };
        let ones = (!(w >> (i % 64))).trailing_zeros() as usize;
        let left = 64 - i % 64;
        if ones < left {
            return i + ones - 1;
        }
        i += left;
    }
}

/// Whether `x` holds anywhere in bytes `a..=b` (none where `a > b`), its words to `b`'s alone read.
#[inline(always)]
fn any_in(x: &[u64], a: usize, b: usize) -> bool {
    first_in(x, a, b).is_some()
}

/// The first byte in `a..=b` that `x` holds, a word at a time.
fn first_in(x: &[u64], a: usize, b: usize) -> Option<usize> {
    if a > b {
        return None;
    }
    let mut q = a / 64;
    let mut w = x.get(q).copied().unwrap_or(0) & (!0u64 << (a % 64));
    loop {
        if q == b / 64 && b % 64 != 63 {
            w &= (1u64 << (b % 64 + 1)) - 1;
        }
        if w != 0 {
            return Some(64 * q + w.trailing_zeros() as usize);
        }
        if q == b / 64 {
            return None;
        }
        q += 1;
        w = x.get(q).copied().unwrap_or(0);
    }
}

/// The last byte in `a..=b` that `x` holds, a word at a time.
fn last_in(x: &[u64], a: usize, b: usize) -> Option<usize> {
    if a > b {
        return None;
    }
    let mut q = b / 64;
    let mut w = x.get(q).copied().unwrap_or(0);
    if b % 64 != 63 {
        w &= (1u64 << (b % 64 + 1)) - 1;
    }
    loop {
        if q == a / 64 {
            w &= !0u64 << (a % 64);
        }
        if w != 0 {
            return Some(64 * q + 63 - w.leading_zeros() as usize);
        }
        if q == a / 64 {
            return None;
        }
        q -= 1;
        w = x.get(q).copied().unwrap_or(0);
    }
}

/// Whether `x` holds at a byte of `a..=b`, a union of terms `_terms` of the run over them (`run_terms`).
#[inline(always)]
#[allow(dead_code)]
fn ever_in(x: &[u64], a: usize, b: usize, _terms: u32) -> bool {
    count_in(x, a, b) >= 1
}

/// `x`'s bits in bytes `a..=b`, a word at a time.
fn count_in(x: &[u64], a: usize, b: usize) -> u32 {
    let mut n = 0;
    for q in a / 64..=b / 64 {
        let mut w = x.get(q).copied().unwrap_or(0);
        if q == a / 64 {
            w &= !0u64 << (a % 64);
        }
        if q == b / 64 && b % 64 != 63 {
            w &= (1u64 << (b % 64 + 1)) - 1;
        }
        n += w.count_ones();
    }
    n
}

/// `v`'s bits at bytes `a..=b` made `m`'s.
#[inline(always)]
fn put(v: &mut [u64], m: &[u64], a: usize, b: usize) {
    let mut i = a;
    while i <= b {
        let (q, r) = (i / 64, i % 64);
        let k = (b + 1 - i).min(64 - r);
        let w = (if k == 64 { !0 } else { (1u64 << k) - 1 }) << r;
        v[q] = v[q] & !w | m[q] & w;
        i += k;
    }
}

/// `v`'s bits at bytes `a..=b` cleared.
#[inline(always)]
fn clear(v: &mut [u64], a: usize, b: usize) {
    let mut i = a;
    while i <= b {
        let (q, r) = (i / 64, i % 64);
        let k = (b + 1 - i).min(64 - r);
        v[q] &= !((if k == 64 { !0 } else { (1u64 << k) - 1 }) << r);
        i += k;
    }
}

/// Bytes `a..b` set in `v` (cut to its words).
#[inline(always)]
fn set(v: &mut [u64], a: usize, b: usize) {
    let b = b.min(64 * v.len());
    let mut i = a;
    while i < b {
        let (q, r) = (i / 64, i % 64);
        let k = (b - i).min(64 - r);
        v[q] |= (if k == 64 { !0 } else { (1u64 << k) - 1 }) << r;
        i += k;
    }
}
"#;

/// `toggle` over the file's words, where a mask made of the regions is one.
const TOGGLE: &str = r#"
/// Each byte's parity of `x`'s bits up to it (`toggle`), a word at a time, the word before's carried.
fn toggle(x: &[u64]) -> Vec<u64> {
    let mut carry = 0u64;
    x.iter()
        .map(|&w| {
            let mut v = w;
            v ^= v << 1;
            v ^= v << 2;
            v ^= v << 4;
            v ^= v << 8;
            v ^= v << 16;
            v ^= v << 32;
            let v = v ^ 0u64.wrapping_sub(carry);
            carry = v >> 63;
            v
        })
        .collect()
}
"#;

/// Tier 1's Rust, written from the lexer's statements.
pub fn tier1(x: &Input<'_>) -> Result<String, String> {
    let chunk_reader = std::cell::RefCell::new(None);
    Gen { x, rare: None, body: String::new(), names: HashMap::new(), temps: HashMap::new(), next: 0, nodes: Vec::new(), node_of: HashMap::new(), regional: Default::default(), pairs: Vec::new(), sinks: Vec::new(), end_sinks: Vec::new(), opens: None, defs: HashMap::new(), region_checks: Vec::new(), prefix: None, index: None, types: Vec::new(), outputs: Vec::new(), toggles: HashMap::new(), lookup: None, code_checks: Vec::new(), class_bytes: HashMap::new(), kinds: Vec::new(), hidden: String::new(), nest: None, scan_templates: Vec::new(), level: None, deep: None, passes: Vec::new(), open_pass: None, spans: Vec::new(), skipped: [false; 256], start_in: None, fold_pick: false, fills: Vec::new(), field_writes: Vec::new(), t2_spans: Vec::new(), ends: None, fill_proofs: Default::default(), region_values: Default::default(), opener_at: [Bytes::ALL; 4], start_checks: Vec::new(), stretch_checks: Vec::new(), tail_checks: Vec::new(), code_after: String::new(), end_checks: Vec::new(), shapes: Default::default(), regional_ids: Default::default(), opener_ids: Default::default(), def_ids: Default::default(), end_names: Default::default(), shape_ids: Default::default(), name_strs: Default::default(), name_ids: Default::default(), kept: Default::default(), cube_tangled: Default::default(), opener_cache: Default::default(), cube_open: Default::default(), tangles: Default::default(), cube_read: Default::default(), in_lane: false, lane_passes: HashSet::new(), walk_writes: false, region_counts: false, reader_kinds: Vec::new(), readers: Vec::new(), reader_level: None, start_open: None, gap_escapes: Vec::new(), bears: Vec::new(), sigil_ends: HashMap::new(), sigil_bytes: None, chunk_reader: &chunk_reader }.source().map(|t| chunked::with_chunks(interleave::lv_for_tests(interleave::stage1_for_tests(&interleave::generic_lex(&interleave::code_pass_in_loop(&interleave::interleave(&t).unwrap_or(t))))), chunk_reader.borrow().as_ref())).map(|t| interleave::unread_fns_for_tests(&interleave::stage1_for_tests(&interleave::stage1_live(&unread_windows_dropped(&t))))).map(|t| sigil_arms::sigil_arms_merged(&t)).map(|t| picks_tidied(&t)).and_then(|t| layout::with_layout(strata::with_strata(t, x), x))
}

/// `text` without the window functions (`w_`, `l_`, `wf_`, `af_`) nothing names: a test the token loop decides
/// otherwise (`at_run_end`) leaves the windows made for its first reading unread. Each with its doc and attributes,
/// until none is left so.
fn unread_windows_dropped(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let window = |l: &str| -> Option<String> {
        let rest = l.strip_prefix("unsafe fn ").or_else(|| l.strip_prefix("fn "))?;
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        ["w_", "l_", "wf_", "af_"].iter().any(|p| name.starts_with(p)).then_some(name)
    };
    let named = |lines: &[&str], name: &str| -> usize {
        lines
            .iter()
            .map(|l| {
                let b = l.as_bytes();
                l.match_indices(name)
                    .filter(|(i, _)| {
                        let before = i.checked_sub(1).map(|j| b[j]);
                        let after = b.get(i + name.len()).copied();
                        !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') && !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
                    })
                    .count()
            })
            .sum()
    };
    loop {
        let mut dropped = false;
        let mut i = 0;
        while i < lines.len() {
            if let Some(name) = window(lines[i])
                && let Some(end) = (i..lines.len()).find(|&j| lines[j] == "}")
                && named(&lines, &name) == 1
            {
                let mut start = i;
                while start > 0 && (lines[start - 1].starts_with("///") || lines[start - 1].starts_with("#[")) {
                    start -= 1;
                }
                lines.drain(start..=end);
                dropped = true;
                i = start;
                continue;
            }
            i += 1;
        }
        if !dropped {
            break;
        }
    }
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Whether `e` names `n`.
fn mentions(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Name(m) => m == n,
        Expr::Empty => false,
        Expr::Not(a) => mentions(a, n),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => mentions(a, n) || mentions(b, n),
        Expr::Call(_, args) => args.iter().any(|a| matches!(a, Arg::E(x) if mentions(x, n))),
        Expr::Test { arg, .. } => arg.as_deref().is_some_and(|a| mentions(a, n)),
    }
}

/// The bytes some way of `cubes` may be at `d` bytes on (`Gen::bytes_at`).
fn bytes_in(cubes: &Cubes, d: i64) -> Bytes {
    let mut v = Bytes::NONE;
    for c in cubes {
        match c.get(&d) {
            Some(b) => v = v.or(*b),
            None => return Bytes::ALL,
        }
    }
    v
}

/// `code` with no test build's checks (decision 0655 step 3): each `#[cfg(feature = "test-hooks")]` assert and the
/// comment that says why, and a block left holding its value alone (`if {\n    E\n} {`) as that value (`if E {`), as
/// the lean lexer holds no checker.
/// The lean lexer's `left_to_right`: a run of pairs' first bytes (`=>=`) read left to right.
/// `t` with its lines' common leading spaces removed.
fn dedent(t: &str) -> String {
    let k = t.lines().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    t.lines().map(|l| format!("{}\n", l.get(k..).unwrap_or(""))).collect()
}

const LEFT_TO_RIGHT: &str = "\n/// A run of pairs' first bytes (`=>=`), read left to right, as the lean lexer's: one whose first byte is the second of\n/// the one before is none.\n#[inline(always)]\nfn left_to_right(mut m: u64) -> u64 {\n    if m & m << 1 == 0 {\n        return m;\n    }\n    let mut kept = 0;\n    while m != 0 {\n        let i = m.trailing_zeros();\n        kept |= 1 << i;\n        m &= !(1 << i);\n        if i < 63 {\n            m &= !(1 << (i + 1));\n        }\n    }\n    kept\n}\n";

/// The token loop's block in the lean lexer's shape (decision 0655 steps 4, 5): the block's starts at once from its four
/// masks (`space`, the word's `kw`, `k_rare`, the pairs' `kp`); the run of common tokens before each rare start, each
/// by one load (`TOKEN`) and its word's run or its pair; each rare token by the rows' `match` (`open`, `branches`).
fn lean_loop(space: &str, kw: &str, wfn: &str, kp: &str, open: &str, branches: &str) -> String {
    format!(
        "        // The block's starts from its byte `k` on, as the lean lexer's: a byte `skip` does not hold, not a word's after its
        // first, not a pair's second (the pairs read left to right); and byte `k`, the byte after a token.
        let lv = valid(n, base as isize);
        let starts_from = |k: usize| {{
            let s = !{space} & lv & (!({kw} & {kw} << 1) & (!0u64 << k) | 1u64 << k);
            s & !(left_to_right({kp} & s) << 1)
        }};
        let mut starts = starts_from(at.saturating_sub(base));
        loop {{
            let rare = starts & k_rare;
            // The run: the starts before the next rare one, each a word or an operator, by one load (the lean lexer's
            // `TOKEN`): its kind, its word alone; a word's last byte by its run, an operator's by its pair.
            let mut run = starts & (rare.wrapping_sub(1) & !rare);
            while run != 0 {{
                let q = run.trailing_zeros() as usize;
                run &= run - 1;
                let s = base + q;
                let (l, kind1, word) = if {kw} >> q & 1 == 1 {{
                    // A word: its run, its code by its hash (a word of one byte's by the load).
                    let (_, kind1, word1) = TOKEN[usize::from(src[s])];
                    let l = word_last(n, base, {kw}, s, {wfn});
                    (l, kind1, if l == s {{ u32::from(word1) }} else {{ word_at(src, s, l + 1 - s) }})
                }} else {{
                    // An operator, one byte or a pair (`p`): its kind and code by one load, as the lean lexer's
                    // `TOKEN[c + 256]`.
                    let p = ({kp} >> q & 1) as usize;
                    let (_, kind1, word1) = TOKEN[usize::from(src[s]) | p << 8/*PAIR_ALT p*/];
                    (s + p, kind1, u32::from(word1))
                }};
                debug_assert!(len < n, \"a token a byte at most\");
                // SAFETY: `len < n`, the room reserved: a record's first byte is after the record before's last.
                unsafe {{ out.add(len).write(Rec {{ start: s as u32, last: l as u32, code: u32::from(kind1) | word << 8 }}) }};
                len += 1;
                if l + 1 >= base + 64 {{
                    // A token on past the block: the blocks from its end.
                    at = l + 1;
                    b = at / 64;
                    continue 'tokens;
                }}
            }}
            if rare == 0 {{
                break;
            }}
            // A rare token, read by its row: the lean lexer's `match` on its first byte.
            let s = base + rare.trailing_zeros() as usize;
{open}            let (l, kind, extra, marks, word): (usize, u32, bool, u32, u32) = {branches};
            let rec = Rec {{ start: s as u32, last: l as u32, code: kind | word << 8 | marks << 16 }};
            if extra {{
                extras.push(rec);
            }} else {{
                debug_assert!(len < n && l >= s, \"a token a byte at most\");
                // SAFETY: as the run's.
                unsafe {{ out.add(len).write(rec) }};
                len += 1;
            }}
            at = l + 1;
            if at >= base + 64 {{
                b = at / 64;
                continue 'tokens;
            }}
            starts = starts_from(at - base);
        }}
"
    )
}

/// The rows a group's tests pick, in the rows' `match` (`branches`): each a line of its own in the picks' arms.
fn group_rows(branches: &str) -> Vec<usize> {
    let picks = branches.split("match row {").next().unwrap_or_default();
    picks.lines().filter_map(|l| l.trim().parse::<usize>().ok()).collect()
}

/// The rows' `match` in the lean lexer's shape (decision 0655 step 7): one `match` on the first byte's pick (`TOKEN`), a
/// group's tests its arms' guards, and a region's openers (`//` or `/*`, one, two or three backticks) an arm each, as lean's
/// `b'/' if d == b'/'`: no row picked by the tests, then the same tests again in the row. None where the loop's text is
/// not of that form.
fn one_pick(out: &str) -> Option<String> {
    let head = "let (l, kind, extra, marks, word): (usize, u32, bool, u32, u32) = {\n";
    let at = out.find(head)?;
    let open = at + head.len() - 2;
    let close = closing_brace(out, open)?;
    let lines: Vec<&str> = out[open + 2..close].lines().collect();
    let pad = |l: &str| l.len() - l.trim_start().len();
    // The picks: `p if usize::from(p) < K => usize::from(p),`, each group's `G => if C {` chain of rows, `_ => usize::MAX`.
    let p0 = lines.iter().position(|l| l.trim() == "let row = match pick {")?;
    let ind = pad(lines[p0]);
    let p1 = (p0 + 1..lines.len()).find(|&i| pad(lines[i]) == ind && lines[i].trim() == "};")?;
    let mut direct = 0usize;
    // Each group: its comment, its byte's pick, its rows by their tests, its row where none holds.
    let mut groups: Vec<(String, String, Vec<(String, usize)>, Option<usize>)> = Vec::new();
    let mut comment = String::new();
    let mut i = p0 + 1;
    while i < p1 {
        let t = lines[i].trim();
        if let Some(k) = t.strip_prefix("p if usize::from(p) < ").and_then(|r| r.strip_suffix(" => usize::from(p),")) {
            direct = k.parse().ok()?;
        } else if t.starts_with("//") {
            comment = lines[i].to_owned();
        } else if t == "_ => usize::MAX," {
        } else if let Some((g, c)) = t.split_once(" => if ") {
            let mut chain = Vec::new();
            let mut cond = c.strip_suffix(" {")?.to_owned();
            let dflt;
            i += 1;
            loop {
                let v = lines[i].trim();
                let row = if v == "usize::MAX" { None } else { Some(v.parse::<usize>().ok()?) };
                let next = lines.get(i + 1)?.trim();
                match next.strip_prefix("} else if ").and_then(|c| c.strip_suffix(" {")) {
                    Some(c2) => {
                        chain.push((std::mem::replace(&mut cond, c2.to_owned()), row?));
                        i += 2;
                    }
                    None if next == "} else {" => {
                        chain.push((cond.clone(), row?));
                        dflt = if lines.get(i + 2)?.trim() == "usize::MAX" { None } else { Some(lines[i + 2].trim().parse().ok()?) };
                        if lines.get(i + 3)?.trim() != "}," {
                            return None;
                        }
                        i += 3;
                        break;
                    }
                    None => return None,
                }
            }
            groups.push((std::mem::take(&mut comment), g.to_owned(), chain, dflt));
        } else {
            return None;
        }
        i += 1;
    }
    // The rows: `K => {` … `},` and the last, `_ => {` … `}`.
    let m0 = (p1 + 1..lines.len()).find(|&i| lines[i].trim() == "match row {")?;
    let ai = pad(lines[m0]) + 4;
    let mut rows: Vec<(usize, Vec<&str>)> = Vec::new();
    let mut none_arm: Vec<&str> = Vec::new();
    let mut i = m0 + 1;
    while i < lines.len() && pad(lines[i]) >= ai {
        let t = lines[i].trim();
        let end = (i + 1..lines.len()).find(|&j| pad(lines[j]) == ai && lines[j].trim_start().starts_with('}'))?;
        if let Some(k) = t.strip_suffix(" => {").and_then(|k| k.parse::<usize>().ok()) {
            rows.push((k, lines[i + 1..end].to_vec()));
        } else if t == "_ => {" {
            none_arm = lines[i + 1..end].to_vec();
        } else {
            return None;
        }
        i = end + 1;
    }
    // Which rows a byte picks itself (`TOKEN`'s first of each byte under `direct`).
    // Its entries, `(pick, kind, word)`, in its `const` block (`table_block`).
    let table = out.split_once("static TOKEN: [(u8, u8, u8); ")?.1.split_once("\n};")?.0;
    let picked: Vec<usize> = table.split('(').skip(1).filter_map(|e| e.split_once(", ")?.0.parse::<usize>().ok()).filter(|&p| p < direct).collect();
    let norm = |c: &str| c.chars().filter(|c| !matches!(c, '(' | ')' | ' ')).collect::<String>();
    let body = |r: usize| rows.iter().find(|x| x.0 == r).map(|x| x.1.clone());
    let arm = |pat: &str, b: &[&str]| format!("{}{pat} => {{\n{}\n{}}},\n", " ".repeat(ai), b.join("\n"), " ".repeat(ai));
    let mut arms = String::new();
    let mut split: Vec<usize> = Vec::new();
    for (comment, g, chain, _) in &groups {
        if !comment.is_empty() {
            let _ = writeln!(arms, "{}{}", " ".repeat(ai), comment.trim());
        }
        for (c, r) in chain {
            let b = body(*r)?;
            // A region read by its openers' alternatives, which are the group's test: an arm each.
            let l0 = b.iter().position(|l| l.trim().starts_with("let l = if ") && l.trim().ends_with(" {"));
            let alts = l0.and_then(|l0| {
                let li = pad(b[l0]);
                let l1 = (l0 + 1..b.len()).find(|&j| pad(b[j]) == li && b[j].trim() == "};")?;
                let mut alts: Vec<(String, Vec<&str>)> = vec![(b[l0].trim().strip_prefix("let l = if ")?.strip_suffix(" {")?.to_owned(), Vec::new())];
                for &l in &b[l0 + 1..l1] {
                    if pad(l) == li && l.trim().starts_with("} else") {
                        let c = l.trim().strip_prefix("} else if ").and_then(|c| c.strip_suffix(" {")).unwrap_or("").to_owned();
                        alts.push((c, Vec::new()));
                    } else if !l.trim().is_empty() {
                        alts.last_mut()?.1.push(l);
                    }
                }
                // The last, none of the openers: a refusal, as the byte no token begins with.
                let last = alts.pop()?;
                (last.0.is_empty() && last.1.iter().any(|l| l.contains("refused = true"))).then_some(())?;
                (norm(c) == norm(&alts.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join("||"))).then_some((l0, l1, li, alts))
            });
            match alts {
                Some((l0, l1, li, alts)) => {
                    for (a, x) in alts {
                        let mut nb: Vec<String> = b[..l0].iter().map(|l| (*l).to_owned()).collect();
                        let mut first = true;
                        for (k, l) in x.iter().enumerate() {
                            let rel = pad(l).saturating_sub(li + 4);
                            let mut s = if first { format!("{}let l = {}", " ".repeat(li), l.trim_start()) } else { format!("{}{}", " ".repeat(li + rel), l.trim_start()) };
                            if k + 1 == x.len() {
                                s.push(';');
                            }
                            first = false;
                            nb.push(s);
                        }
                        nb.extend(b[l1 + 1..].iter().map(|l| (*l).to_owned()));
                        let mut text = nb.join("\n");
                        // A read that is never open: no `open_bad`, its record as when closed.
                        if !text.contains("open_bad = true") {
                            text = text.lines().filter(|l| l.trim() != "let mut open_bad = false;").collect::<Vec<_>>().join("\n").replace("!open_bad", "true");
                            while let Some(k) = text.find("if open_bad { 0 } else { ") {
                                let from = k + "if open_bad { 0 } else { ".len();
                                let Some(e) = text[from..].find(" }").map(|e| from + e) else { break };
                                let x = text[from..e].to_owned();
                                text.replace_range(k..e + 2, &x);
                            }
                        }
                        let _ = write!(arms, "{}{g} if {a} => {{\n{text}\n{}}},\n", " ".repeat(ai), " ".repeat(ai));
                    }
                    split.push(*r);
                }
                None => arms.push_str(&arm(&format!("{g} if {c}"), &b)),
            }
        }
    }
    // Each row: the bytes that pick it, and the groups it is the row of where none of their tests holds.
    for (r, b) in &rows {
        let mut pats: Vec<String> = Vec::new();
        if picked.contains(r) {
            pats.push(r.to_string());
        }
        pats.extend(groups.iter().filter(|g| g.3 == Some(*r)).map(|g| g.1.clone()));
        if pats.is_empty() {
            if !split.contains(r) && !groups.iter().any(|g| g.2.iter().any(|x| x.1 == *r)) {
                return None;
            }
            continue;
        }
        arms.push_str(&arm(&pats.join(" | "), b));
    }
    let _ = write!(arms, "{}_ => {{\n{}\n{}}}\n", " ".repeat(ai), none_arm.join("\n"), " ".repeat(ai));
    let new = format!("let (l, kind, extra, marks, word): (usize, u32, bool, u32, u32) = match pick {{\n{arms}{}}}", " ".repeat(ind));
    // Each arm a level out: the `match row` arms were one deeper than the one `match`'s.
    let new = dedent_from(&new, 4);
    Some(format!("{}{}{}", &out[..at], new, &out[close + 1..]))
}

/// The rare tokens' `match` with each group's tests as the lean lexer's arms make them (decision 0655 step 12): no
/// test of the first byte where the pick says it (one byte picks the group: `b'/' if d == b'/'`), and a group whose arms
/// are runs of one byte (one backtick, two, three) one arm that counts the run once and reads by its count (lean's
/// `k`), its arm of none the `match`'s. Else `out`.
fn counted_runs(out: &str) -> String {
    let Some(h) = out.find(" = match pick {\n") else { return out.to_owned() };
    let open = h + " = match pick {".len() - 1;
    let Some(close) = closing_brace(out, open) else { return out.to_owned() };
    let body = &out[open + 2..close];
    // The `}` line's indent, after the arms.
    let tail = &body[body.rfind('\n').map_or(0, |k| k + 1)..];
    let lines: Vec<&str> = body.lines().filter(|l| !l.trim().is_empty()).collect();
    let pad = |l: &str| l.len() - l.trim_start().len();
    let Some(ai) = lines.first().map(|l| pad(l)) else { return out.to_owned() };
    let table = out.split_once("static TOKEN: [(u8, u8, u8); ").and_then(|x| x.1.split_once("\n};")).map_or("", |x| x.0);
    // The one byte that picks group `g`, where one does (`t[b'/' as usize] = (13, `, no range of them).
    let alone = |g: &str| {
        let tag = format!(" = ({g}, ");
        let hits: Vec<&str> = table.lines().filter(|l| l.contains(&tag)).collect();
        match hits.as_slice() {
            [l] => l.trim().strip_prefix("t[").and_then(|r| r.split_once(" as usize]")).map(|x| x.0.to_owned()).filter(|b| b.starts_with("b'") || b.starts_with("0x")),
            _ => None,
        }
    };
    let norm = |c: &str| c.chars().filter(|c| !matches!(c, '(' | ')' | ' ')).collect::<String>();
    let strip = |mut c: String| {
        while c.starts_with('(') && c.ends_with(')') && closing_paren(&c, 0) == Some(c.len() - 1) {
            c = c[1..c.len() - 1].to_owned();
        }
        c
    };
    // The arms: their header lines, bodies and the comments before them.
    struct Arm {
        head: Vec<String>,
        pick: String,
        cond: Option<String>,
        body: Vec<String>,
    }
    let mut arms: Vec<Arm> = Vec::new();
    let mut lead: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if pad(l) == ai && l.trim().starts_with("//") {
            lead.push(l.to_owned());
            i += 1;
            continue;
        }
        let t = l.trim();
        let Some(h) = t.strip_suffix(" => {").filter(|_| pad(l) == ai) else { return out.to_owned() };
        let Some(end) = (i + 1..lines.len()).find(|&j| pad(lines[j]) == ai && lines[j].trim_start().starts_with('}')) else { return out.to_owned() };
        let (pick, cond) = match h.split_once(" if ") {
            Some((p, c)) => (p.to_owned(), Some(c.to_owned())),
            None => (h.to_owned(), None),
        };
        arms.push(Arm { head: std::mem::take(&mut lead), pick, cond, body: lines[i + 1..end].iter().map(|x| (*x).to_owned()).collect() });
        i = end + 1;
    }
    // No test of the byte the pick says.
    for a in &mut arms {
        let (Some(c), Some(b)) = (a.cond.clone(), alone(&a.pick)) else { continue };
        let first = format!("(src[s] == {b}) && ");
        if let Some(k) = c.find(&first) {
            let mut c2 = c.clone();
            c2.replace_range(k..k + first.len(), "");
            a.cond = Some(strip(c2));
        }
    }
    // A group of runs: arm `j` of its arms in order a run of `j` of byte `B` from the first.
    let run_of = |b: &str, j: usize| {
        let at = |i: usize| format!("s+{i}<n&&src[s+{i}]=={b}");
        let mut v: Vec<String> = (1..j).map(at).collect();
        v.push(format!("!{}", at(j)));
        v.join("&&")
    };
    let mut text = String::new();
    let none_body = arms.iter().find(|a| a.pick == "_").map(|a| a.body.clone());
    let mut k = 0;
    while k < arms.len() {
        let g = arms[k].pick.clone();
        let group: Vec<usize> = (k..arms.len()).take_while(|&x| arms[x].pick == g && arms[x].cond.is_some()).collect();
        let byte = alone(&g);
        let counted = group.len() >= 2 && byte.as_ref().is_some_and(|b| group.iter().enumerate().all(|(j, &x)| arms[x].cond.as_deref().map(norm) == Some(run_of(b, j + 1))));
        let sp = " ".repeat(ai);
        match (counted, &none_body) {
            (true, Some(none)) => {
                let b = byte.unwrap_or_default();
                for l in &arms[k].head {
                    let _ = writeln!(text, "{l}");
                }
                let _ = write!(text, "{sp}{g} => {{\n{sp}    // Its run of {b} counted once, read by its count (the lean lexer's `k`).\n{sp}    let mut k = 1;\n{sp}    while s + k < n && src[s + k] == {b} {{\n{sp}        k += 1;\n{sp}    }}\n{sp}    match k {{\n");
                for (j, &x) in group.iter().enumerate() {
                    let _ = writeln!(text, "{sp}        {} => {{", j + 1);
                    for l in &arms[x].body {
                        let _ = writeln!(text, "{}{l}", if l.is_empty() { "" } else { "        " });
                    }
                    let _ = writeln!(text, "{sp}        }}");
                }
                let _ = writeln!(text, "{sp}        _ => {{\n{sp}            // A run no arm reads.");
                for l in none.iter().filter(|l| !l.trim().starts_with("//")) {
                    let _ = writeln!(text, "{}{l}", if l.is_empty() { "" } else { "        " });
                }
                let _ = writeln!(text, "{sp}        }}\n{sp}    }}\n{sp}}},");
                k += group.len();
            }
            _ => {
                let a = &arms[k];
                for l in &a.head {
                    let _ = writeln!(text, "{l}");
                }
                let head = match &a.cond {
                    Some(c) => format!("{} if {c}", a.pick),
                    None => a.pick.clone(),
                };
                let _ = writeln!(text, "{sp}{head} => {{");
                for l in &a.body {
                    let _ = writeln!(text, "{l}");
                }
                let _ = writeln!(text, "{sp}}}{}", if a.pick == "_" { "" } else { "," });
                k += 1;
            }
        }
    }
    format!("{}{}{}{}", &out[..open + 2], text, tail, &out[close..])
}

/// The lean form's reads as hand-written Rust: a count that asks for one as `any`, a test of every byte as `all`, a
/// region's end found as it is (`c`, not `c + 0`), the run's next byte by its index (`l + 1`).
fn tidy_lean(out: &str) -> String {
    let out = counted_runs(out);
    let mut out = out.replace("Some(c) => c + 0,", "Some(c) => c,").replace("(l + 1) >= 1 && ", "").replace("(l + 1) - 1", "l").replace("(l + 1) + 1", "l + 2").replace("((l + 1) < n", "(l + 1 < n");
    // `(a..=b).filter(|&i| P).count() as u32 } >= 1`: whether one holds.
    while let Some(e) = out.find(".count() as u32 } >= 1") {
        let Some(f) = out[..e].rfind(".filter(|&i| ") else { break };
        out.replace_range(e..e + ".count() as u32 } >= 1".len(), " }");
        out.replace_range(f..f + ".filter(|&i| ".len(), ".any(|i| ");
    }
    // `(a..b).find(|&i| !(P)).is_none()`: whether every byte holds.
    while let Some(f) = out.find(".find(|&i| !(") {
        let open = f + ".find(|&i| !".len();
        let Some(close) = closing_paren(&out, open) else { break };
        if !out[close + 1..].starts_with(").is_none()") {
            break;
        }
        let p = out[open..=close].to_owned();
        out.replace_range(f..close + 1 + ").is_none()".len(), &format!(".all(|i| {p})"));
    }
    // `(!(P)).then_some(s).is_none()`: whether `P` holds.
    let mut from = 0;
    while let Some(f) = out[from..].find("(!(").map(|f| f + from) {
        from = f + 1;
        let open = f + 2;
        let Some(close) = closing_paren(&out, open) else { break };
        if out[close + 1..].starts_with(").then_some(s).is_none()") {
            let p = out[open..=close].to_owned();
            out.replace_range(f..close + 1 + ").then_some(s).is_none()".len(), &p);
        }
    }
    // A run of one byte at least from the token's first: always.
    out = out.replace(" && l + 1 - s >= 1 && ", " && ");
    // The token's last byte and kind, where the tests read both.
    if let Some(a) = out.find("    let _ = (l, kind);\n")
        && let Some(e) = out[a..].find("\n}\n").map(|e| e + a)
        && out[a..e].contains("kind ==")
        && out[a..e].contains("..=l)")
    {
        out.replace_range(a..a + "    let _ = (l, kind);\n".len(), "");
    }
    // A record's marks: none but an extra's own bit, which the extras' list says (decision 0655 step 9). The record is
    // its kind and word, as the lean lexer's `Tok`, and an extra its span in the list, as its `comments`.
    out = no_record_marks(&out);
    if out.contains("code: kind | word << 8 }") && !out.contains("marks << 16") {
        out = out.replace("its code (its kind, its word and its marks).", "its code (its kind and its word).");
    }
    // The token tests read no vector: a plain function, as the lean parser's tests of a token.
    if let Some(a) = out.find("unsafe fn token_test_on(")
        && let Some(d) = out[a..].find("\nrerail_simd8::kernel! {\n    fn token_test(").map(|d| d + a)
        && let Some(e) = out[d..].find("\n}\n").map(|e| e + d + 3)
        && !out[a..d].contains("s::")
        && !out[a..d].contains("<S>")
    {
        out.replace_range(d..e, "");
        out.replace_range(a..a + "unsafe fn token_test_on(".len(), "fn token_test(");
        out = out.replace("one of its own. Its row by its first byte, its kind and whether it is an extra.\n#[inline(always)]\nfn token_test(", "one of its own. Its row by its first byte, its kind and whether it is an extra.\nfn token_test(");
    }
    out
}

/// `out` with no marks in the rare tokens' records, where each arm's are none (`0x0`) or, at an extra, the extra's
/// bit alone (`true, B` or `!open_bad, if open_bad { 0 } else { B }`): the tuple's marks gone, the record its kind and
/// word, and the token tests' `r.code >> 16 & B == B` (an extra's bit) the `extra` before it. Else `out`.
fn no_record_marks(out: &str) -> String {
    const HEAD: &str = "let (l, kind, extra, marks, word): (usize, u32, bool, u32, u32) = match pick {";
    let Some(h) = out.find(HEAD) else { return out.to_owned() };
    let Some(e) = closing_brace(out, h + HEAD.len() - 1) else { return out.to_owned() };
    let mut bit: Option<String> = None;
    let mut arms: Vec<(usize, usize, String)> = Vec::new();
    let from = h + HEAD.len();
    for (at, _) in out[from..e].match_indices("(l, ") {
        let at = from + at;
        // An arm's record, a line of its own; not a binding's pattern (`let (l, once) =`).
        if !out[..at].rsplit('\n').next().is_some_and(|p| p.chars().all(char::is_whitespace)) {
            continue;
        }
        let Some(close) = closing_paren(out, at) else { return out.to_owned() };
        // Its five parts, split at its own commas.
        let inner = &out[at + 1..close];
        let mut parts = Vec::new();
        let (mut depth, mut from) = (0i32, 0usize);
        for (i, ch) in inner.char_indices() {
            match ch {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(inner[from..i].trim());
                    from = i + 1;
                }
                _ => {}
            }
        }
        parts.push(inner[from..].trim());
        if parts.len() != 5 {
            return out.to_owned();
        }
        let (extra, marks) = (parts[2], parts[3]);
        let own = match (extra, marks) {
            (_, "0x0" | "0") => None,
            ("true", b) if b.starts_with("0x") => Some(b.to_owned()),
            ("!open_bad", m) => m.strip_prefix("if open_bad { 0 } else { ").and_then(|r| r.strip_suffix(" }")).map(str::to_owned),
            _ => return out.to_owned(),
        };
        if let Some(b) = own {
            if bit.as_ref().is_some_and(|x| *x != b) {
                return out.to_owned();
            }
            bit = Some(b);
        }
        arms.push((at, close, format!("({}, {}, {}, {})", parts[0], parts[1], parts[2], parts[4])));
    }
    let mut s = out.to_owned();
    for (at, close, t) in arms.into_iter().rev() {
        s.replace_range(at..=close, &t);
    }
    s = s.replace(HEAD, "let (l, kind, extra, word): (usize, u32, bool, u32) = match pick {");
    s = s.replace("let rec = Rec { start: s as u32, last: l as u32, code: kind | word << 8 | marks << 16 };", "let rec = Rec { start: s as u32, last: l as u32, code: kind | word << 8 };");
    if let Some(b) = bit {
        s = s.replace(&format!("extra && r.code >> 16 & {b} == {b} && "), "extra && ");
    }
    s
}

/// The index of the `)` closing the `(` at `open`.
fn closing_paren(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The index of the `}` closing the `{` at `open`.
fn closing_brace(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i);
                }
            }
            _ => {}
        }
    }
    None
}

/// `s`'s lines after its first, `k` spaces less indented.
fn dedent_from(s: &str, k: usize) -> String {
    let mut out = String::new();
    for (i, l) in s.split_inclusive('\n').enumerate() {
        let lead = l.len() - l.trim_start_matches(' ').len();
        out.push_str(if i == 0 { l } else { &l[lead.min(k)..] });
    }
    out
}

/// The rows' `match` (`branches`) without the arms of rows `drop`.
fn without_rows(branches: &str, drop: &[usize]) -> String {
    let mut out = branches.to_owned();
    for i in drop {
        let Some(at) = out.find("match row {") else { break };
        let head = format!("\n                {i} => {{\n");
        let Some(s) = out[at..].find(&head).map(|k| at + k + 1) else { continue };
        let Some(e) = out[s..].find("\n,\n").map(|k| s + k + 3) else { continue };
        out.replace_range(s..e, "");
    }
    out
}

/// A byte's test of being in `set`, as a `matches!` of its ranges.
fn byte_set_test(b: &str, set: &[bool; 256]) -> String {
    let mut arms = Vec::new();
    let mut c = 0;
    while c < 256 {
        if !set[c] {
            c += 1;
            continue;
        }
        let lo = c;
        while c + 1 < 256 && set[c + 1] {
            c += 1;
        }
        arms.push(if lo == c { bytes::lit(lo as u8) } else { format!("{}..={}", bytes::lit(lo as u8), bytes::lit(c as u8)) });
        c += 1;
    }
    match arms.as_slice() {
        [] => "false".to_owned(),
        [one] if !one.contains("..=") => format!("({b} == {one})"),
        _ => format!("matches!({b}, {})", arms.join(" | ")),
    }
}

/// `rows` as a `const` block, as the lean lexer builds its tables: a byte's most common entry everywhere, then each run
/// of bytes of the same entry (a loop where it is longer than one byte), each pair's entry.
fn table_block(rows: &[(u8, u8, u8)]) -> String {
    let mut counts: HashMap<(u8, u8, u8), usize> = HashMap::new();
    for r in &rows[..rows.len().min(256)] {
        *counts.entry(*r).or_default() += 1;
    }
    let dflt = *counts.iter().max_by_key(|&(r, c)| (*c, std::cmp::Reverse(*r))).map(|(r, _)| r).unwrap_or(&(0, 0, 0));
    let name = |i: usize| match i {
        0..=255 => format!("{} as usize", bytes::lit(i as u8)),
        _ => format!("{} + {} as usize", i & !0xff, bytes::lit(i as u8)),
    };
    let mut out = format!("{{\n    let mut t = [{dflt:?}; {}];\n", rows.len());
    let mut i = 0;
    while i < rows.len() {
        // A pair's slot no pair has is never read.
        if rows[i] == dflt || (i >= 256 && rows[i] == (u8::MAX, 0, 0)) {
            i += 1;
            continue;
        }
        let lo = i;
        while i + 1 < rows.len() && (i + 1) % 256 != 0 && rows[i + 1] == rows[lo] {
            i += 1;
        }
        if lo == i {
            let _ = writeln!(out, "    t[{}] = {:?};", name(lo), rows[lo]);
        } else {
            let _ = writeln!(out, "    let mut c = {};\n    while c <= {} {{\n        t[c] = {:?};\n        c += 1;\n    }}", name(lo), name(i), rows[lo]);
        }
        i += 1;
    }
    out.push_str("    t\n}");
    out
}

/// The body of the token tests tier 2 asks (`token_test_on`, decision 0655 step 6): a `match` on the mark's bit, each arm
/// its tests at the rows they are of, each row known by its first byte, its kind and whether it is an extra (its extra
/// bits). In the whole file's form: the bytes' form rewrites it. None where a test's row is not found.
fn token_tests_fn(asks: &[(u8, bool, String, String)], rows: &[(String, bool, u32, [bool; 256], String)], names: &HashMap<u8, String>) -> Option<String> {
    let mut bits: Vec<u8> = asks.iter().map(|a| a.0).collect();
    bits.sort_unstable();
    bits.dedup();
    let mut out = String::from("    match b {\n");
    for b in bits {
        // Each row's tests of the mark, `after` or not: one arm, its tests joined.
        let mut rows_of: Vec<(&String, bool, Vec<&String>)> = Vec::new();
        for (_, after, kind, holds) in asks.iter().filter(|a| a.0 == b) {
            match rows_of.iter_mut().find(|r| r.0 == kind && r.1 == *after) {
                Some(r) => r.2.push(holds),
                None => rows_of.push((kind, *after, vec![holds])),
            }
        }
        let mut arms = Vec::new();
        for (kind, after, holds) in rows_of {
            let (_, extra, xb, first, k) = rows.iter().find(|r| r.0 == *kind)?;
            let who = if *extra { format!("extra && r.code >> 16 & {xb:#x} == {xb:#x}") } else { format!("!extra && kind == {}", k.replace("u32::from(KINDS[usize::from(src[s])])", "u32::from(TOKEN[usize::from(src[s])].1)")) };
            let holds = if holds.len() == 1 { holds[0].clone() } else { format!("({})", holds.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(" || ")) };
            arms.push(format!("({}after && {who} && {} && {holds})", if after { "" } else { "!" }, byte_set_test("src[s]", first)));
        }
        let name = names.get(&b).map_or(String::new(), |n| format!("        // `{n}`\n"));
        let _ = writeln!(out, "{name}        {b} => {},", arms.join("\n            || "));
    }
    out.push_str("        _ => false,\n    }\n");
    Some(out)
}

/// `code` (the rows' `match`) with no hits of the marks' token tests (`if T { hits |= 1 << B; }`), which tier 2 asks
/// (decision 0655 step 6), nor a test of an open region left with nothing in it.
/// The rows' arms with each test its row's read decides (`once_asks`: its row's kind, its mark's bit) its record's bit:
/// the run read with its one `D` (`run_once_hit`, `once`), and the bit in the record's kind, as the lean lexer's number
/// arm writes `FLOAT` where it read a `.`. Tier 2 reads the bit from the record (`TESTED` holds it not).
fn once_hits(code: &str, once_asks: &[(String, u8)], names: &HashMap<u8, String>) -> Result<String, String> {
    let mut out = code.to_owned();
    for (kind, bit) in once_asks {
        let head = format!("// `{kind}`: run ");
        let at = out.find(&head).ok_or_else(|| format!("`{kind}`'s arm is not its run's"))?;
        let read = out[at..].find("let l = run_once_last(&").map(|r| r + at).ok_or_else(|| format!("`{kind}`'s arm reads no run once"))?;
        out.replace_range(read..read + "let l = run_once_last(&".len(), "let (l, once) = run_once_hit(&");
        let past = read + "let (l, once) = run_once_hit(&".len();
        let tuple = out[past..].find("(l, ").map(|t| t + past).ok_or_else(|| format!("`{kind}`'s arm has no record"))?;
        let line = out[..tuple].rfind('\n').map_or(0, |i| i + 1);
        let pad = out[line..tuple].to_owned();
        if !pad.chars().all(char::is_whitespace) {
            return Err(format!("`{kind}`'s record is not a line of its own"));
        }
        let k_from = tuple + "(l, ".len();
        let mut depth = 0i32;
        let k_len = out[k_from..]
            .char_indices()
            .find(|&(_, c)| {
                depth += i32::from(matches!(c, '(' | '{' | '[')) - i32::from(matches!(c, ')' | '}' | ']'));
                c == ',' && depth == 0
            })
            .map(|(i, _)| i)
            .ok_or_else(|| format!("`{kind}`'s record has no kind"))?;
        let k = out[k_from..k_from + k_len].trim().to_owned();
        let name = names.get(bit).map_or_else(|| format!("mark {bit}"), |n| format!("`{n}`"));
        out.replace_range(line..k_from + k_len, &format!("{pad}// {name}: the run's one byte read (`once`), its record's bit, as the lean lexer writes its kind.\n{pad}(l, {k} | u32::from(once) << {}", 16 + u32::from(*bit)));
    }
    Ok(out)
}

fn no_hits(code: &str) -> String {
    let lines: Vec<&str> = code.split_inclusive('\n').collect();
    let mut keep: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if i + 2 < lines.len() && lines[i].trim_end().ends_with(" {") && lines[i + 1].trim_start().starts_with("hits |= 1 << ") && lines[i + 2].trim() == "}" {
            i += 3;
            continue;
        }
        keep.push(lines[i]);
        i += 1;
    }
    let mut out = String::new();
    let mut i = 0;
    while i < keep.len() {
        if i + 1 < keep.len() && keep[i].trim() == "if !open_bad {" && keep[i + 1].trim() == "}" {
            i += 2;
            continue;
        }
        out.push_str(keep[i]);
        i += 1;
    }
    out
}

fn no_test_checks(code: &str) -> String {
    let lines: Vec<&str> = code.lines().collect();
    let mut kept: Vec<String> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if t == "#[cfg(feature = \"test-hooks\")]" && lines.get(i + 1).is_some_and(|n| n.trim_start().starts_with("assert")) {
            if kept.last().is_some_and(|l| l.trim_start().starts_with("//") && l.contains("test build")) {
                kept.pop();
            }
            i += 2;
            continue;
        }
        kept.push(lines[i].to_owned());
        i += 1;
    }
    let mut out: Vec<String> = Vec::with_capacity(kept.len());
    let mut i = 0;
    while i < kept.len() {
        if kept[i].ends_with("if {") && i + 2 < kept.len() && kept[i + 2].trim_start() == "} {" {
            let head = &kept[i][..kept[i].len() - 1];
            out.push(format!("{head}{} {{", kept[i + 1].trim()));
            i += 3;
            continue;
        }
        out.push(kept[i].clone());
        i += 1;
    }
    let mut s = out.join("\n");
    if code.ends_with('\n') {
        s.push('\n');
    }
    s
}

/// `code` with no top-level function that nothing names: its doc and attributes with it, again until none is left, as
/// the lean lexer holds only what its loop calls.
fn drop_uncalled_fns(code: &str) -> String {
    let mut lines: Vec<String> = code.lines().map(str::to_owned).collect();
    loop {
        // Each top-level function and one-line `static`: its first line (its doc's), its last line, its name.
        let mut items: Vec<(usize, usize, String)> = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            let l = &lines[i];
            let name = l.strip_prefix("unsafe fn ").or_else(|| l.strip_prefix("fn ")).map(|r| r.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("").to_owned());
            let table = l.strip_prefix("static ").filter(|_| l.ends_with(';')).and_then(|r| r.split_once(':')).map(|(n, _)| n.to_owned());
            if let Some(name) = table {
                let mut first = i;
                while first > 0 && lines[first - 1].starts_with("///") {
                    first -= 1;
                }
                items.push((first, i, name));
                i += 1;
                continue;
            }
            if let Some(name) = name.filter(|n| !n.is_empty()) {
                let mut first = i;
                while first > 0 && (lines[first - 1].starts_with("///") || lines[first - 1].starts_with("#[")) {
                    first -= 1;
                }
                let Some(end) = (i..lines.len()).find(|&j| lines[j] == "}") else { break };
                items.push((first, end, name));
                i = end + 1;
                continue;
            }
            i += 1;
        }
        // A call of the function: its name and `(`, `(`, or the name given (`= lex_on, on …;`, as `dispatch!` takes
        // it); a table's name read (`&LO_0,`, `RARE_0.0`). Not in a comment, not a method's (`.any(`), not in its own
        // body (a variable of the same name is no call, nor is the function calling itself).
        let named = |n: &str, own: (usize, usize)| {
            lines
                .iter()
                .enumerate()
                .filter(|&(j, l)| !(own.0..=own.1).contains(&j) && !l.trim_start().starts_with("//"))
                .map(|(_, l)| {
                    l.match_indices(n)
                        .filter(|&(k, _)| {
                            let before = l[..k].chars().next_back();
                            !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') && {
                                let rest = &l[k + n.len()..];
                                rest.starts_with(['(', ',', ';']) || rest.starts_with("::<") || (n.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_') && !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
                            }
                        })
                        .count()
                })
                .sum::<usize>()
        };
        let gone: Vec<(usize, usize)> = items.iter().filter(|(a, b, n)| named(n, (*a, *b)) == 0).map(|&(a, b, _)| (a, b)).collect();
        if gone.is_empty() {
            break;
        }
        for &(a, b) in gone.iter().rev() {
            // The blank line after it too.
            let b = if lines.get(b + 1).is_some_and(|l| l.is_empty()) { b + 1 } else { b };
            lines.drain(a..=b);
        }
    }
    // The blank line before a last function gone too.
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let mut s = lines.join("\n");
    if code.ends_with('\n') {
        s.push('\n');
    }
    s
}


/// The escapes made of `code` after the token loop (`code_escape`) as passes over the words, each of their masks a
/// word, not a vector of the file's (decision 0703): a mask's `prev` its word and the word before's, a `fill` its
/// carry, an `any` the word tested. Each was its own pass over the file, a vector each. A mask read past its word
/// (`next`) ends the pass before the read, and a mask a later pass reads is kept as a vector too. None where a line is
/// not one of those forms: the part as it was.
fn one_pass_after(code: &str) -> Option<String> {
    enum L<'a> {
        Note(&'a str),
        Pass(&'a str, &'a str),
        Fill(&'a str, &'a str, &'a str),
        Any(&'a str),
        At(&'a str, &'a str),
        Mark(&'a str),
    }
    let mut lines = Vec::new();
    for l in code.lines() {
        let t = l.trim_start();
        // A fused pass's marker (`pass_marker`): its pass makes whole vectors, so it ends the pass before it and
        // stands between the two.
        if t.starts_with("//~pass ") {
            lines.push(L::Mark(l));
        } else if t.starts_with("//") {
            lines.push(L::Note(t));
        } else if let Some(r) = t.strip_prefix("let ") && let Some((name, r)) = r.split_once(": Vec<u64> = (0..nw).map(|i| ") && let Some(e) = r.strip_suffix(").collect();") {
            lines.push(L::Pass(name, e));
        } else if let Some(r) = t.strip_prefix("let ") && let Some((name, r)) = r.split_once(" = fill(&") && let Some((a, b)) = r.strip_suffix(");").and_then(|r| r.split_once(", &")) {
            lines.push(L::Fill(name, a, b));
        } else if let Some(x) = t.strip_prefix("refused |= any(&").and_then(|r| r.strip_suffix(");")) {
            lines.push(L::Any(x));
        } else if let Some((x, call)) = t.strip_prefix("refused |= any_at(&").and_then(|r| r.strip_suffix(");")).and_then(|r| r.split_once(", |q| ")) {
            lines.push(L::At(x, call));
        } else if !t.is_empty() {
            return None;
        }
    }
    let is_id = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // Each occurrence of `pat` not inside a longer name, replaced.
    let bounded = |e: &str, pat: &str, to: &str| -> String {
        let mut out = String::new();
        let mut rest = e;
        while let Some(p) = rest.find(pat) {
            let ok = rest[..p].chars().next_back().is_none_or(|c| !is_id(c));
            out.push_str(&rest[..p]);
            out.push_str(if ok { to } else { pat });
            rest = &rest[p + pat.len()..];
        }
        out.push_str(rest);
        out
    };
    let reads = |e: &str, t: &str| e.contains(&format!("&{t}, ")) || { let x = bounded(e, &format!("{t}[i]"), "\u{1}"); x.contains('\u{1}') };
    // The passes: each line's, a new one where a line reads past its word a mask of the pass.
    let mut seg = vec![0usize; lines.len()];
    let mut of: HashMap<&str, usize> = HashMap::new();
    let mut cur = 0;
    let mut here: Vec<&str> = Vec::new();
    for (k, l) in lines.iter().enumerate() {
        if matches!(l, L::Mark(_)) && seg[..k].iter().any(|&s| s == cur) {
            cur += 1;
            here.clear();
        }
        let (name, e) = match l {
            L::Pass(n, e) => (Some(*n), Some(*e)),
            L::Fill(n, _, _) => (Some(*n), None),
            _ => (None, None),
        };
        if let Some(e) = e
            && here.iter().any(|t| e.contains(&format!("next(&{t}, ")))
        {
            cur += 1;
            here.clear();
        }
        seg[k] = cur;
        if let Some(n) = name {
            of.insert(n, cur);
            here.push(n);
        }
    }
    let masks: Vec<&str> = of.keys().copied().collect();
    if masks.len() < 2 {
        return None;
    }
    // A mask a later pass reads, or an `any` in a later pass: kept as a vector too (`_v`).
    let mut kept: std::collections::HashSet<&str> = Default::default();
    for (k, l) in lines.iter().enumerate() {
        let text: Vec<&str> = match l {
            L::Pass(_, e) => vec![*e],
            L::Fill(_, a, b) => vec![*a, *b],
            L::Any(x) | L::At(x, _) => vec![*x],
            L::Note(_) | L::Mark(_) => vec![],
        };
        for t in &masks {
            if of[t] < seg[k] && text.iter().any(|e| reads(e, t) || e == t) {
                kept.insert(t);
            }
        }
    }
    let mut out = String::new();
    let last = *seg.last().unwrap_or(&0);
    for p in 0..=last {
        let mine: Vec<&str> = masks.iter().copied().filter(|t| of[t] == p).collect();
        let mut body = String::new();
        let mut prevs: Vec<String> = Vec::new();
        let mut fills: Vec<&str> = Vec::new();
        // A mask's word in this pass: its own (this pass's), its vector's (an earlier one's), or the outer vector's.
        let read = |e: &str, prevs: &mut Vec<String>| -> String {
            let mut e = e.to_owned();
            for t in &masks {
                if of[t] < p {
                    e = bounded(&e, &format!("{t}[i]"), &format!("{t}_v[i]"));
                    e = e.replace(&format!("&{t}, "), &format!("&{t}_v, "));
                } else if of[t] == p {
                    for k in 1..64 {
                        let call = format!("prev(&{t}, i, {k})");
                        if e.contains(&call) {
                            if !prevs.iter().any(|x| x == t) {
                                prevs.push((*t).to_owned());
                            }
                            e = e.replace(&call, &format!("({t} << {k} | {t}_p >> {})", 64 - k));
                        }
                    }
                    e = bounded(&e, &format!("{t}[i]"), t);
                }
            }
            e
        };
        let word = |x: &str| -> String {
            match of.get(x) {
                Some(&q) if q == p => x.to_owned(),
                Some(_) => format!("{x}_v[i]"),
                None => format!("{x}[i]"),
            }
        };
        for (k, l) in lines.iter().enumerate().filter(|(k, _)| seg[*k] == p) {
            let _ = k;
            match l {
                L::Mark(_) => {}
                L::Note(t) => {
                    let _ = writeln!(body, "        {t}");
                }
                L::Pass(n, e) => {
                    let _ = writeln!(body, "        let {n} = {};", read(e, &mut prevs));
                }
                L::Fill(n, a, b) => {
                    let _ = writeln!(body, "        let {n} = {{\n            let (s, e) = ({}, {});\n            let b = !e | s;\n            let f = s | (!e & (s.wrapping_add(b).wrapping_add({n}_c) ^ s ^ b));\n            {n}_c = f >> 63;\n            f\n        }};", word(a), word(b));
                    fills.push(n);
                }
                L::Any(x) => {
                    let _ = writeln!(body, "        refused |= {} != 0;", word(x));
                }
                // At each byte the escape's bytes hold at, the escape: `code` of the region spans read.
                L::At(x, call) => {
                    let _ = writeln!(body, "        {{\n            let mut h = {};\n            let code = &|q: usize| bit(&code_l, q);\n            while h != 0 {{\n                let q = 64 * i + h.trailing_zeros() as usize;\n                h &= h - 1;\n                refused |= {call};\n            }}\n        }}", word(x));
                }
            }
            if let L::Pass(n, _) | L::Fill(n, _, _) = l
                && kept.contains(n)
            {
                let _ = writeln!(body, "        {n}_v[i] = {n};");
            }
        }
        // A fused pass the escapes read, before the pass that reads it.
        for l in lines.iter().zip(&seg).filter(|x| *x.1 == p) {
            if let L::Mark(m) = l.0 {
                let _ = writeln!(out, "{m}");
            }
        }
        let _ = writeln!(out, "    // The escapes made of `code`: one pass over the words, each mask a word ({} masks).", mine.len());
        for t in mine.iter().filter(|t| kept.contains(*t)) {
            let _ = writeln!(out, "    let mut {t}_v = vec![0u64; nw];");
        }
        prevs.sort();
        for t in &prevs {
            let _ = writeln!(out, "    let mut {t}_p = 0u64;");
        }
        for f in &fills {
            let _ = writeln!(out, "    let mut {f}_c = 0u64;");
        }
        let _ = write!(out, "    for i in 0..nw {{\n{body}");
        for t in &prevs {
            let _ = writeln!(out, "        {t}_p = {t};");
        }
        out.push_str("    }\n");
    }
    Some(out)
}

/// Where tier 1's reads for tier 2 of the region tokens begin and end (`span_reads`, `bit_reads`).
pub(crate) const T2_BEGIN: &str = "// Tier 2's reads of the region tokens it reads in parts (decision 0703 step 16), of the bytes.\n";
pub(crate) const T2_END: &str = "// The end of tier 2's reads of the region tokens.\n\n";

/// A field's word at the 64 bytes from `p` (`fwin`), written as `wput`, `set` and `clear` write a mask of the file.
const WIN_HELPERS: &str = r#"/// Word `v` of the 64 bytes from `p`: its bits at bytes `a..=b` those of the windows `w` gives (`wput`'s).
#[inline(always)]
fn win_put(v: &mut u64, p: usize, a: usize, b: usize, mut w: impl FnMut(isize, &mut u64) -> u64) {
    let (a, b) = (a.max(p), b.min(p + 63));
    if a > b {
        return;
    }
    let m = (if b - a == 63 { !0 } else { (1u64 << (b - a + 1)) - 1 }) << (a - p);
    *v = *v & !m | w(p as isize, &mut 0) & m;
}

/// Word `v` of the 64 bytes from `p`: its bits at bytes `a..b` set (`set`'s).
#[inline(always)]
fn win_set(v: &mut u64, p: usize, a: usize, b: usize) {
    let (a, b) = (a.max(p), b.min(p + 64));
    if a >= b {
        return;
    }
    *v |= (if b - a == 64 { !0 } else { (1u64 << (b - a)) - 1 }) << (a - p);
}

/// Word `v` of the 64 bytes from `p`: its bits at bytes `a..=b` cleared (`clear`'s).
#[inline(always)]
fn win_clear(v: &mut u64, p: usize, a: usize, b: usize) {
    let (a, b) = (a.max(p), b.min(p + 63));
    if a > b {
        return;
    }
    *v &= !((if b - a == 63 { !0 } else { (1u64 << (b - a + 1)) - 1 }) << (a - p));
}

"#;

/// `e` with each part equal to `from` made `to`, outside calls: a call reads bytes about the byte (`prev`, `next`,
/// `fill`), which a kind's assumptions, of its token's bytes, do not speak of.
/// With `prev_in`, the byte before is the token's too: in a `prev(X)` of one byte, its `X`, read as the byte's.
fn replace_here(e: &Expr, from: &Expr, to: &Expr, prev_in: bool) -> Expr {
    if e == from {
        return to.clone();
    }
    let r = |x: &Expr| Box::new(replace_here(x, from, to, prev_in));
    match e {
        Expr::Not(a) => Expr::Not(r(a)),
        Expr::And(a, b) => Expr::And(r(a), r(b)),
        Expr::Or(a, b) => Expr::Or(r(a), r(b)),
        Expr::Xor(a, b) => Expr::Xor(r(a), r(b)),
        Expr::Call(f, args) if prev_in && f == "prev" && args.len() == 1 && let Arg::E(x) = &args[0] => {
            Expr::Call(f.clone(), vec![Arg::E(replace_here(x, from, to, false))])
        }
        _ => e.clone(),
    }
}

/// The terms of a union, each in `out`.
fn or_terms(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Or(a, b) => {
            or_terms(a, out);
            or_terms(b, out);
        }
        e => out.push(e.clone()),
    }
}

/// `e`'s factors: the operands of its `&`s.
fn or_and(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::And(a, b) => {
            or_and(a, out);
            or_and(b, out);
        }
        e => out.push(e.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// JSON's records are `structural_start` where the tokens' starts differ from it only where an error refuses the
    /// file (`refused_equal`): without the error, not.
    #[test]
    fn records_are_structural_start_where_an_error_refuses_the_rest() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../json_parser/json-simdjson.bitlex");
        let source = std::fs::read_to_string(path).expect("reads");
        let stmts = ::bitlex::syntax::parse(&source).expect("parses");
        let starts = |stmts: &[Stmt]| stmts.iter().filter_map(|s| match s {
            Stmt::Token { rule: Some(TokenRule::Inside(..)), .. } => None,
            Stmt::Token { start, .. } => Some(start.clone()),
            _ => None,
        }).reduce(|a, b| Expr::Or(Box::new(a), Box::new(b))).expect("a token");
        let u = factored(&starts(&stmts), &stmts);
        assert!(matches!(refused_equal(&u, &stmts), Some(Expr::Name(n)) if n == "structural_start"));
        let without: Vec<Stmt> = stmts.into_iter().filter(|s| !matches!(s, Stmt::Error(why, _) if why == "a string right after a scalar")).collect();
        assert!(refused_equal(&factored(&starts(&without), &without), &without).is_none(), "no error refuses a quote after a scalar");
    }

    /// JSON's tier 1 refuses a string open at the end (its fill, as `in_string`, at the last byte): without that
    /// error, not.
    #[test]
    fn json_refuses_a_string_open_at_the_end() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../json_parser/json-simdjson.bitlex");
        let stmts = ::bitlex::syntax::parse(&std::fs::read_to_string(path).expect("reads")).expect("parses");
        assert!(refuses_open_at_end(&stmts, "str"));
        let without: Vec<Stmt> = stmts.into_iter().filter(|s| !matches!(s, Stmt::Error(why, _) if why == "a string open at the end of the file")).collect();
        assert!(!refuses_open_at_end(&without, "str"));
    }

    /// The dirty end of a scalar (`[1"a"]`) is tier 2's (`run_end_covers`): JSON's error "a string right after a
    /// scalar" is the one covered, and `ends_after_run` is simdjson's structural or whitespace. On every file of up to
    /// five bytes of `1"\ [a`, by the grammar's reference evaluator: where the error holds, a run token ends before a
    /// byte it may not end before (tier 2 refuses there); and where one does, the file is refused (an error, or the
    /// tree), so tier 2's refusal is the grammar's.
    #[test]
    fn a_scalars_dirty_end_is_tier_2s() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../json_parser/json-simdjson.bitlex");
        let stmts = ::bitlex::syntax::parse(&std::fs::read_to_string(path).expect("reads")).expect("parses");
        let covered = run_end_covers(&stmts);
        assert_eq!(covered.len(), 1);
        assert!(matches!(&stmts[covered[0]], Stmt::Error(why, _) if why == "a string right after a scalar"));
        let run = stmts.iter().find_map(|s| if let Stmt::Token { rule: Some(TokenRule::Run(r)), .. } = s { Some(r.clone()) } else { None }).expect("a run");
        let (ok, r) = (ends_after_run(&stmts, &run).expect("the ends"), bytes_of_expr(&run, &stmts).expect("its bytes"));
        let structural_or_ws = |b: u8| b"{}[],: \t\n\r".contains(&b);
        assert!((0..=255u8).all(|b| ok[usize::from(b)] == structural_or_ws(b)), "simdjson's structural or whitespace");
        let tables = HashMap::new();
        let alphabet = b"1\"\\ [a";
        let (mut files, mut dirty) = (0, 0);
        for len in 1..=5u32 {
            for k in 0..(alphabet.len() as u32).pow(len) {
                let src: Vec<u8> = (0..len).map(|d| alphabet[(k / (alphabet.len() as u32).pow(d)) as usize % alphabet.len()]).collect();
                let out = ::bitlex::eval::Ev::run(&stmts, &src, &tables).expect("runs");
                let error = out.errors.iter().any(|e| e == "a string right after a scalar");
                let ends_dirty = out.tokens.iter().any(|t| !t.mark && ["number", "true", "false", "null"].contains(&t.kind.as_str()) && src.get(t.end).is_some_and(|&b| !ok[usize::from(b)] && !r[usize::from(b)]));
                assert!(!error || ends_dirty, "{:?}: the error, and no run's dirty end", String::from_utf8_lossy(&src));
                if ends_dirty {
                    let refused = !out.errors.is_empty() || out.tree.as_ref().is_none_or(|d| ::bitlex::tree::nodes(d, &out.tokens, src.len()).is_err());
                    assert!(refused, "{:?}: a run's dirty end in a file the grammar takes", String::from_utf8_lossy(&src));
                    dirty += 1;
                }
                files += 1;
            }
        }
        assert!(dirty > 100, "{dirty} of {files}");
    }

    /// The regions' walk is a test build's alone only where only a test build's checks read its masks: a mask the
    /// token loop reads outside a check (a row's start test, with no `assume … at starts` to give the row by its first
    /// byte) keeps the walk in every build. UglyCL's grammar without its assumptions built only with `test-hooks`.
    #[test]
    fn a_walk_the_product_reads_is_not_gated() {
        let body = "    let mut t4 = vec![0u64; nw];\n    {\n        t4[0] = 1;\n    }\n";
        let checked_only = "        #[cfg(feature = \"test-hooks\")]\n        assert_eq!(bit(&t4, s), true, \"assume at byte {s}\");\n";
        let gated = gate_walk(body, checked_only, &[]);
        assert!(gated.contains("#[cfg(feature = \"test-hooks\")]\n    let t4 = {"), "a walk only checks read is a test build's:\n{gated}");
        let inline = "                    xl_3 = { let x = true; #[cfg(feature = \"test-hooks\")] assert_eq!(x, bit(&t4, l), \"at {l}\"); x };\n";
        assert_ne!(gate_walk(body, &format!("{checked_only}{inline}"), &[]), body, "an inline check's read is a test build's");
        let block = "        #[cfg(feature = \"test-hooks\")]\n        if !refused {\n            assert!(bit(&t4, 3));\n        }\n";
        assert_ne!(gate_walk(body, &format!("{checked_only}{block}"), &[]), body, "a gated block's read is a test build's");
        let read = "                5 => if bit(&t4, s) {\n                    3\n                } else {\n";
        assert_eq!(gate_walk(body, &format!("{checked_only}{read}"), &[]), body, "a walk the loop reads is the product's");
    }

    /// A mask's `& lv` dropped: where it ends an operand, and `(!x)` then `!x`; not where `lv` begins a longer name.
    #[test]
    fn without_lv_drops_the_files_bits() {
        assert_eq!(without_lv("(v_m_op | v_m_scalar & (!v_m_follows & lv)) & (!v_m_string_tail & lv)"), "(v_m_op | v_m_scalar & !v_m_follows) & !v_m_string_tail");
        assert_eq!(without_lv("{\n    x & lv\n}"), "{\n    x\n}");
        assert_eq!(without_lv("a & lv_1 & lvx & lv[i]"), "a & lv_1 & lvx & lv[i]");
        assert_eq!(without_lv("!(a | b) & lv"), "!(a | b)");
    }

    /// JSON's records and errors hold at no space whatever the carried masks hold; a class holding the space does.
    #[test]
    fn outputs_false_at_the_padding() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../json_parser/json-simdjson.bitlex");
        let stmts = ::bitlex::syntax::parse(&std::fs::read_to_string(path).expect("reads")).expect("parses");
        let name = |n: &str| Expr::Name(n.to_owned());
        assert!(false_at(&name("structural_start"), b' ', &stmts));
        assert!(false_at(&Expr::And(Box::new(name("in_string")), Box::new(name("control"))), b' ', &stmts));
        assert!(!false_at(&name("ws"), b' ', &stmts));
        assert!(!false_at(&name("in_string"), b' ', &stmts), "a carried mask is free");
    }
}
