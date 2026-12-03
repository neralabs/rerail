//! UglyCL (decision 0731): a program of UKL kernel launches, written in Scheme. A program is an R7RS `define` of a
//! procedure; its parameters are the run's buffers and host scalars. A kernel launch is a call of the kernel: an
//! argument for a row is by keyword (`#:row value`, Racket's and Guile's keyword arguments: the kernel's row, then the
//! program's name or expression), and `...` binds each row not passed by its name (the program's name spelled as the
//! row, or in Scheme's spelling: `#:numRows` by `num-rows`). A room's control words and a scratch row not passed are
//! the run's:
//!
//! ```scheme
//! (define (levels n-levels naf nab buckets)
//!   (word depth)
//!   (do ((d 0 (+ d 1)))
//!       ((= d n-levels))
//!     (splitKernel #:depthInfo depth ...)
//!     (when (> depth.numActivePartitions 0)
//!       (clearKernel #:bucketsOut buckets ... #:over (bucket depth.numActiveBuckets)))))
//! ```
//!
//! - **Declarations** (first in a body): `(word w [type])`, a value of the device's (a `uint32_t`, or a structure the
//!   kernels reflect, read by its fields, `w.field`); `(room r [type] #:capacity e)`, a buffer of the run's (a word's
//!   and a room's type, left out, is that of the rows it is passed to); `(queue q #:capacity e)`, a work queue
//!   (`ukl/workqueue.h`), its rows `q.slots` and `q.control`, its control words `q.head`, `q.tail`, `q.active` and
//!   `q.overflow`, and `q.capacity`, a host value.
//! - **Statements:** kernel calls (`#:over (dimension e)`: its grid made over `e`, an expression of words, on the
//!   device); `begin`; `do` counting one variable by 1 up to a bound; `(loop #:most m [#:until c] body ...)`;
//!   `(break)`; `when`, `unless`, `if`; `(seed q #:from b #:count n)`; `(drain q #:most m (worker ...))`, a loop
//!   until the queue has no item active; `(by-kind #:kinds k #:n n [#:form f] (code (kernel ...)) ...)`, the
//!   multi-kernel launch (decision 0731 §4); the library's operators (`scan`, `segmented-scan`, `compact`,
//!   `histogram`, `radix-sort`); `(call program #:param value ...)` of another program of the text; and `(phase
//!   [#:accumulates ((name default) ...)] body ...)`, launches parked after once and run again together where a room
//!   they write came up short, what they read and write written its default first (decision 0731 §3).
//! - **Expressions** are integers, names, `+ - *`, `quotient`, `min` and `max`; conditions are `= < <= > >=`, and
//!   `not`, `and`, `or` of them. A condition, a loop's end and a grid over a word may read words: the device decides
//!   them (`gate`). The host reads host scalars only, and the device's words only at the end and at parks (decision
//!   1). `(at w)` is word `w`'s place among the control words, a host value.
//! - **A loop the device ends** is launched in batches of turns (`Launcher::batch`: 1, 1, 2, 4, ...), a park after
//!   each reading the guards it runs under, never to its most: a loop of `R` turns launches at most `2R + 1`.
//! - **The checker** (`check`) holds every call to its kernel's declared rows (`rerail_ukl_rows`) or the library's
//!   (`LIBRARY`): each buffer row is passed a parameter, a word, a room or a queue's, of its type, and a `WORD` row a
//!   word; a parameter is passed to rows of one element type, and is a buffer or a scalar, never both; each scalar the
//!   kernel's launch facts, threadgroup rows or `ARGS` fields use is passed, unless it is a tuneable or the kernel's
//!   solver learns it from what is passed; no keyword names anything else. It derives the program's launch bound
//!   from its loops.
//! - **The interpreted lowering** (`run`) walks the program and hands each launch to a `Launcher`: what the host
//!   decides it decides, and what the device decides is gated (`lower`); a run past the derived bound is an error.


// --- The reader: the grammar's tape (`uglycl.bitlex`).

// The Bitlex compiler's Rust from the grammar (`rerail-parser-tests`' `uglycl_rust_is_current` writes them), never
// written by hand: tier 1 from its lexer statements, tier 2 from its tree rules, which writes format 16.
#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables, unused_assignments)]
mod tier1;
#[rustfmt::skip]
#[allow(clippy::all, unused_parens, unused_mut, dead_code, unreachable_code, unused_variables, unused_assignments)]
mod tier2;

use rerail_tape_format::tape::Tape as _;

/// The format 16 table of the grammar's nodes: each kind tier 2 writes (`tier2::k`), a comment as an extra. A program's
/// tape is read where it is made, never stored, so it has no tag of the shipped tables'.
pub fn lang() -> &'static rerail_tape_format::f16::Lang {
    static LANG: std::sync::OnceLock<rerail_tape_format::f16::Lang> = std::sync::OnceLock::new();
    LANG.get_or_init(|| {
        use rerail_tape_format::tape::{CodeTable, Entry};
        let entry = |kind, flags| Entry { kind, field: 0, flags, alias: None, classes: Vec::new() };
        let mut entries: Vec<Entry> = [tier2::k::PROGRAM, tier2::k::LIST, tier2::k::SYMBOL, tier2::k::KEYWORD, tier2::k::NUMBER].map(|k| entry(k, 0)).into();
        entries.push(entry(tier2::k::COMMENT, rerail_tape_format::CODE_EXTRA));
        rerail_tape_format::f16::Lang::new(CodeTable::new(entries), [1, 1, 1], 1).expect("the grammar's table")
    })
}

/// A key's number in `lang`'s table (the writer's `Sixteen::number`): its kind and flags, as `rerail_tape_format::key`
/// lays them.
fn number(key: u32) -> Option<u32> {
    let kind_mask = (1u32 << rerail_tape_format::KIND_BITS) - 1;
    let e = rerail_tape_format::tape::Entry { kind: (key & kind_mask) as u16, field: (key & 0xffff) as u16 >> rerail_tape_format::KIND_BITS, flags: (key >> 16 & 7) as u8, alias: None, classes: Vec::new() };
    lang().number(&e)
}

/// The writer's target and finish: format 16, in a vector of its own.
struct Sink;

impl rerail_tape_format::Finish for Sink {
    type Out = Result<rerail_tape_format::f16::Finished, String>;
    fn target(&self) -> rerail_tape_format::Target {
        let number = std::sync::Arc::new(number);
        Ok(rerail_tape_format::Sixteen { lang: lang(), terminators: rerail_tape_format::newlines::Terminators::Newlines, tag: 0, z: false, blocks: false, number, room: None, rooms: None, sha256: None })
    }
    fn finish<L: rerail_tape_format::Layout>(&mut self, mut w: rerail_tape_format::Writer<L>) -> Result<Self::Out, rerail_tape_format::Redo> {
        w.finish_16_laid(None)
    }
}

/// The name of a kind of the reader's tape (`tier2::KIND_NAMES`: the grammar's names).
pub fn kind_name(kind: u16) -> Option<&'static str> {
    tier2::KIND_NAMES.iter().find(|(k, _)| *k == kind).map(|(_, n)| *n)
}

/// `text`'s tape, as the grammar's generated parser writes it (format 16, read with `lang`), or where it refused the
/// text.
pub fn tape(text: &str) -> Result<rerail_tape_format::f16::Tape16, String> {
    let n = text.len();
    let mut buf = Vec::with_capacity(n + tier1::PADDING);
    buf.extend_from_slice(text.as_bytes());
    buf.resize(n + tier1::PADDING, b' ');
    let lexed = tier1::lex(&buf, n);
    let line = |b: u32| text[..(b as usize).min(n)].bytes().filter(|&c| c == b'\n').count() + 1;
    match tier2::parse(&buf[..n], &lexed, &mut Sink) {
        Err(0) => Err("line 1: not a program: a byte no program has".into()),
        Err(b) => Err(format!("line {}: not an s-expression from here (byte {b})", line(b))),
        Ok(f) => match f?.tape {
            rerail_tape_format::f16::Written::F16(t) => Ok(t),
            rerail_tape_format::f16::Written::F16Z(_) => unreachable!("16z was not asked for"),
        },
    }
}

/// A program's tape, read: its nodes' kinds, spans and children, where the tape has them.
struct Doc<'t> {
    r: rerail_tape_format::f16::F16<'t>,
    text: &'t str,
}

/// A datum: a node of the tape.
#[derive(Clone, Copy)]
struct Node<'d> {
    d: &'d Doc<'d>,
    i: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Atom<'t> {
    Sym(&'t str),
    Int(i64),
    /// `#:name`.
    Kw(&'t str),
    List,
}

impl<'d> Node<'d> {
    fn kind(&self) -> u16 {
        self.d.r.table().entry(self.d.r.code(self.i)).kind
    }
    fn text(&self) -> &'d str {
        let (s, e) = self.d.r.span(self.i);
        &self.d.text[s as usize..e as usize]
    }
    fn atom(&self) -> Atom<'d> {
        match self.kind() {
            tier2::k::LIST => Atom::List,
            tier2::k::KEYWORD => Atom::Kw(&self.text()[2..]),
            // The grammar checks a number's digits: only its size is left.
            tier2::k::NUMBER => self.text().parse().map_or(Atom::Sym(self.text()), Atom::Int),
            _ => Atom::Sym(self.text()),
        }
    }
    fn line(&self) -> usize {
        let s = self.d.r.start(self.i) as usize;
        self.d.text[..s].bytes().filter(|&c| c == b'\n').count() + 1
    }
    /// A list's data, the comments passed over.
    fn items(&self) -> Vec<Node<'d>> {
        let extra = |i: usize| self.d.r.table().entry(self.d.r.code(i)).flags & rerail_tape_format::CODE_EXTRA != 0;
        rerail_tape_format::tape::children(&self.d.r, self.i).filter(|&i| !extra(i)).map(|i| Node { d: self.d, i }).collect()
    }
    fn sym(&self) -> Option<&'d str> {
        match self.atom() {
            Atom::Sym(s) => Some(s),
            _ => None,
        }
    }
    fn is_list(&self) -> bool {
        self.kind() == tier2::k::LIST
    }
    /// The list's head symbol.
    fn head(&self) -> Option<&'d str> {
        if self.is_list() { self.items().first().and_then(Node::sym) } else { None }
    }
}

// --- The program, its checker and its lowering.

mod check;
pub mod gate;
mod lower;
mod program;

pub use check::{binds, check, kebab, Checked, Kind, Named, Phase, Queue, Ref, ResetAt, Room, Site, Word, LIBRARY, QUEUE_FIELDS};
pub use lower::{run, run_kept, Arg, Gated, Launch, Launcher, Layout, Report, RoomLayout, Rooms, Runtime, BY_KIND_STRIDED, RERUNS, ROOM_MARGIN};
pub use program::{link, parse, parse_programs, Call, Cond, Decl, Env, Expr, Form, Program, Reset, Stmt, LIBRARY_OPS};

#[cfg(test)]
mod tests;
