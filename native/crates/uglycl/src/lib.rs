//! UglyCL (decision 0731): a program of UKL kernel launches, written in Scheme. A program is one R7RS `define` of a
//! procedure; its parameters are the run's buffers and host scalars. A kernel launch is a call of the kernel with an
//! argument for each of its rows, by keyword (`#:row value`, Racket's and Guile's keyword arguments), so nothing is
//! bound implicitly:
//!
//! ```scheme
//! (define (levels n-levels nab buckets depth)
//!   (do ((d 0 (+ d 1)))
//!       ((= d n-levels))
//!     (splitKernel #:buckets buckets #:depthInfo depth)
//!     (when (< d (- n-levels 1))
//!       (clearKernel #:buckets buckets #:nab nab))))
//! ```
//!
//! - **Forms:** `define` (the program), `do` counting one variable by 1 up to a bound, `when`, `unless`, `if` (both
//!   arms), `begin`, and kernel calls. Expressions are integers, names, `+ - *` and `quotient`; conditions are `= < <=
//!   > >=`, and `not`, `and`, `or` of them.
//! - **The checker** (`check`) holds every call to its kernel's declared rows (`rerail_ukl_rows`): each buffer row is
//!   passed a parameter; a parameter is passed to rows of one element type, and is a buffer or a scalar, never both;
//!   each scalar the kernel's launch facts, threadgroup rows or `ARGS` fields use is passed, unless it is a tuneable
//!   or the kernel's solver learns it from what is passed; no keyword names anything else. A condition or a loop's
//!   range reads host scalars only (the host reads no device data, decision 1). The checker derives the program's
//!   launch bound from its loops.
//! - **The interpreted lowering** (`run`) walks the program and hands each launch, its buffers and scalars bound,
//!   to a `Launcher`; a run past the derived bound is an error.

use rerail_ukl_rows::{Declared, DeclaredStruct};
use std::collections::HashMap;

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
        Ok(rerail_tape_format::Sixteen { lang: lang(), terminators: rerail_tape_format::newlines::Terminators::Newlines, tag: 0, z: false, blocks: false, number, rooms: None, sha256: None })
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

// --- The program.

/// A program parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
    /// Each launch, by site (`Stmt::Launch`'s index).
    pub sites: Vec<Call>,
}

/// A kernel call: its kernel and its keyword arguments, in the program's order.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub kernel: String,
    pub args: Vec<(String, Expr)>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Launch(usize),
    /// `(do ((var lo (+ var 1))) ((= var hi)) body...)`.
    Do { var: String, lo: Expr, hi: Expr, body: Vec<Stmt>, line: usize },
    If { cond: Cond, then: Vec<Stmt>, otherwise: Vec<Stmt>, line: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    Cmp(String, Expr, Expr),
    Not(Box<Cond>),
    And(Vec<Cond>),
    Or(Vec<Cond>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int(i64),
    Name(String),
    /// `+ - *` or `/` (`quotient`), over two operands.
    Bin(char, Box<Expr>, Box<Expr>),
}

pub type Env = HashMap<String, i64>;

impl Expr {
    pub fn eval(&self, env: &Env) -> Result<i64, String> {
        Ok(match self {
            Expr::Int(i) => *i,
            Expr::Name(n) => *env.get(n).ok_or_else(|| format!("{n} is not known"))?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (a.eval(env)?, b.eval(env)?);
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' if b == 0 => return Err("division by zero".into()),
                    '/' => a / b,
                    _ => unreachable!(),
                }
            }
        })
    }

    fn names<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Expr::Int(_) => {}
            Expr::Name(n) => out.push(n),
            Expr::Bin(_, a, b) => {
                a.names(out);
                b.names(out);
            }
        }
    }

    fn bin(op: char, a: Expr, b: Expr) -> Expr {
        match (op, &a, &b) {
            ('*', Expr::Int(1), _) | ('+', Expr::Int(0), _) => b,
            ('*', _, Expr::Int(1)) | ('+' | '-', _, Expr::Int(0)) => a,
            ('*', Expr::Int(0), _) | ('*', _, Expr::Int(0)) => Expr::Int(0),
            ('+', Expr::Int(x), Expr::Int(y)) => Expr::Int(x + y),
            _ => Expr::Bin(op, Box::new(a), Box::new(b)),
        }
    }
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Int(i) => write!(f, "{i}"),
            Expr::Name(n) => write!(f, "{n}"),
            Expr::Bin('/', a, b) => write!(f, "(quotient {a} {b})"),
            Expr::Bin(op, a, b) => write!(f, "({op} {a} {b})"),
        }
    }
}

impl Cond {
    fn holds(&self, env: &Env) -> Result<bool, String> {
        Ok(match self {
            Cond::Cmp(op, a, b) => {
                let (a, b) = (a.eval(env)?, b.eval(env)?);
                match op.as_str() {
                    "=" => a == b,
                    "<" => a < b,
                    "<=" => a <= b,
                    ">" => a > b,
                    ">=" => a >= b,
                    _ => unreachable!(),
                }
            }
            Cond::Not(c) => !c.holds(env)?,
            Cond::And(cs) => {
                for c in cs {
                    if !c.holds(env)? {
                        return Ok(false);
                    }
                }
                true
            }
            Cond::Or(cs) => {
                for c in cs {
                    if c.holds(env)? {
                        return Ok(true);
                    }
                }
                false
            }
        })
    }

    fn names<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Cond::Cmp(_, a, b) => {
                a.names(out);
                b.names(out);
            }
            Cond::Not(c) => c.names(out),
            Cond::And(cs) | Cond::Or(cs) => cs.iter().for_each(|c| c.names(out)),
        }
    }
}

// --- The parser: the reader's nodes as a program.

fn err<T>(n: &Node, what: impl std::fmt::Display) -> Result<T, String> {
    Err(format!("line {}: {what}", n.line()))
}

struct Parser {
    sites: Vec<Call>,
}

impl Parser {
    fn program(&mut self, n: &Node) -> Result<Program, String> {
        let items = n.items();
        if n.head() != Some("define") || items.len() < 3 || !items[1].is_list() {
            return err(n, "a program is `(define (name parameter ...) body ...)`");
        }
        let sig = &items[1];
        let mut names = Vec::new();
        for p in &sig.items() {
            match p.sym() {
                Some(s) => names.push(s.to_owned()),
                None => return err(p, "a program's name and parameters are names"),
            }
        }
        if names.is_empty() {
            return err(sig, "a program has a name");
        }
        let name = names.remove(0);
        let body = self.body(&items[2..])?;
        Ok(Program { name, params: names, body, sites: std::mem::take(&mut self.sites) })
    }

    fn body(&mut self, ns: &[Node]) -> Result<Vec<Stmt>, String> {
        let mut out = Vec::new();
        for n in ns {
            self.stmt(n, &mut out)?;
        }
        Ok(out)
    }

    fn stmt(&mut self, n: &Node, out: &mut Vec<Stmt>) -> Result<(), String> {
        let Some(head) = n.head() else { return err(n, "a statement is a form or a kernel call") };
        let items = n.items();
        match head {
            "begin" => out.extend(self.body(&items[1..])?),
            "do" => out.push(self.do_loop(n)?),
            "when" | "unless" => {
                let Some(c) = items.get(1) else { return err(n, format!("`{head}` without its condition")) };
                let mut cond = self.cond(c)?;
                if head == "unless" {
                    cond = Cond::Not(Box::new(cond));
                }
                out.push(Stmt::If { cond, then: self.body(&items[2..])?, otherwise: Vec::new(), line: n.line() });
            }
            "if" => {
                if items.len() != 4 {
                    return err(n, "`if` takes a condition and both its arms (`when` takes one)");
                }
                let cond = self.cond(&items[1])?;
                let then = self.body(&items[2..3])?;
                let otherwise = self.body(&items[3..4])?;
                out.push(Stmt::If { cond, then, otherwise, line: n.line() });
            }
            "define" | "let" | "let*" | "letrec" | "set!" | "lambda" => return err(n, format!("`{head}` is not a form of a program's body")),
            kernel => {
                let mut args: Vec<(String, Expr)> = Vec::new();
                let mut i = 1;
                while i < items.len() {
                    let Atom::Kw(k) = items[i].atom() else {
                        return err(&items[i], format!("{kernel}: each argument is by keyword (`#:row value`)"));
                    };
                    let Some(v) = items.get(i + 1) else { return err(n, format!("{kernel}: #:{k} without its value")) };
                    if args.iter().any(|(a, _)| a == k) {
                        return err(v, format!("{kernel}: #:{k} twice"));
                    }
                    args.push((k.to_owned(), self.expr(v)?));
                    i += 2;
                }
                self.sites.push(Call { kernel: kernel.to_owned(), args, line: n.line() });
                out.push(Stmt::Launch(self.sites.len() - 1));
            }
        }
        Ok(())
    }

    /// `(do ((var lo (+ var 1))) ((= var hi)) body...)`: the loops a program has.
    fn do_loop(&mut self, n: &Node) -> Result<Stmt, String> {
        let shape = "a loop is `(do ((v lo (+ v 1))) ((= v hi)) body ...)`";
        let items = n.items();
        let (Some(specs), Some(test)) = (items.get(1), items.get(2)) else { return err(n, shape) };
        let [spec] = &specs.items()[..] else { return err(n, shape) };
        let [v, lo, step] = &spec.items()[..] else { return err(spec, shape) };
        let Some(var) = v.sym() else { return err(v, shape) };
        let steps = step.items();
        let step_ok = step.head() == Some("+") && steps.len() == 3 && steps[1].sym() == Some(var) && steps[2].atom() == Atom::Int(1);
        let [t] = &test.items()[..] else { return err(test, shape) };
        let tests = t.items();
        let test_ok = matches!(t.head(), Some("=" | ">=")) && tests.len() == 3 && tests[1].sym() == Some(var);
        if !step_ok || !test_ok {
            return err(n, shape);
        }
        Ok(Stmt::Do { var: var.to_owned(), lo: self.expr(lo)?, hi: self.expr(&tests[2])?, body: self.body(&items[3..])?, line: n.line() })
    }

    fn cond(&mut self, n: &Node) -> Result<Cond, String> {
        let items = n.items();
        match n.head() {
            Some(op @ ("=" | "<" | "<=" | ">" | ">=")) if items.len() == 3 => Ok(Cond::Cmp(op.to_owned(), self.expr(&items[1])?, self.expr(&items[2])?)),
            Some("not") if items.len() == 2 => Ok(Cond::Not(Box::new(self.cond(&items[1])?))),
            Some(op @ ("and" | "or")) => {
                let cs = items[1..].iter().map(|c| self.cond(c)).collect::<Result<Vec<_>, _>>()?;
                Ok(if op == "and" { Cond::And(cs) } else { Cond::Or(cs) })
            }
            _ => err(n, "a condition is a comparison (`= < <= > >=`), or `not`, `and`, `or` of them"),
        }
    }

    fn expr(&mut self, n: &Node) -> Result<Expr, String> {
        match n.atom() {
            Atom::Int(i) => Ok(Expr::Int(i)),
            Atom::Sym(s) => Ok(Expr::Name(s.to_owned())),
            Atom::Kw(k) => err(n, format!("#:{k} where a value goes")),
            Atom::List => {
                let op = match n.head() {
                    Some("+") => '+',
                    Some("-") => '-',
                    Some("*") => '*',
                    Some("quotient") => '/',
                    _ => return err(n, "an expression is a number, a name, or `+ - * quotient` of them"),
                };
                let args = n.items()[1..].iter().map(|a| self.expr(a)).collect::<Result<Vec<_>, _>>()?;
                match (op, args.len()) {
                    ('-', 1) => Ok(Expr::Bin('-', Box::new(Expr::Int(0)), Box::new(args[0].clone()))),
                    (_, 0 | 1) | ('/', 3..) => err(n, "an operation takes two operands (`+`, `-` and `*` more)"),
                    _ => Ok(args.into_iter().reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b))).unwrap()),
                }
            }
        }
    }
}

/// `text` parsed: one program, read from its tape.
pub fn parse(text: &str) -> Result<Program, String> {
    let tape = tape(text)?;
    let d = Doc { r: tape.reader(lang())?, text };
    // The root is the grammar's `program`, its data the text's.
    let nodes = Node { d: &d, i: 0 }.items();
    match &nodes[..] {
        [n] => Parser { sites: Vec::new() }.program(n),
        [] => Err("no program".into()),
        [_, n, ..] => err(n, "one program a text"),
    }
}

// --- The checker.

/// Whether a row of this kind binds a buffer, and if it does, whether the kernel may write it.
pub fn binds(access: &str) -> Option<bool> {
    match access {
        "ROBUFFER" | "CONSTBUFFER" => Some(false),
        "RWBUFFER" | "WOBUFFER" | "OUTBUF" | "ROOM" | "WORD" | "SCRATCH" => Some(true),
        _ => None,
    }
}

/// The names in a row's expression text (a bound, a grid, a default): identifiers not followed by `(` (a call, such
/// as `ceilDiv`) or `.`, nor after a `.`.
fn expr_names(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if (b[i].is_ascii_alphabetic() || b[i] == b'_') && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'.')) {
            let end = i + b[i..].iter().position(|c| !(c.is_ascii_alphanumeric() || *c == b'_')).unwrap_or(b.len() - i);
            let next = text[end..].trim_start();
            if !next.starts_with('(') && !next.starts_with('.') {
                out.push(&text[i..end]);
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// The scalars kernel `k`'s launch is passed: those it must be (the names its launch facts, threadgroup rows and
/// `ARGS` fields use, less its tuneables and what its solver learns from the rest), and those it may be (any it
/// uses: a tuneable passed overrides its default).
fn scalar_inputs(k: &'static Declared, structs: &'static [DeclaredStruct]) -> Result<(Vec<&'static str>, Vec<&'static str>), String> {
    let mut used: Vec<&'static str> = Vec::new();
    for r in k.rows {
        let names: Vec<&'static str> = match r.access {
            "DOMAIN" | "GRID" | "TUNE" | "RWLOCAL" | "LOCAL" => expr_names(r.bounds),
            "LITERAL" | "TUNEABLE" => vec![r.name],
            "ARGS" => structs.iter().find(|s| s.name == r.ty).ok_or_else(|| format!("{}: its structure {} is not declared", k.name, r.ty))?.fields.to_vec(),
            _ => continue,
        };
        for n in names {
            if !used.contains(&n) {
                used.push(n);
            }
        }
    }
    let tune: Vec<&'static str> = k.rows.iter().filter(|r| r.access == "TUNE").map(|r| r.name).collect();
    let mut need: Vec<&'static str> = used.iter().copied().filter(|n| !tune.contains(n)).collect();
    // A solved name is not passed when its row's other names all are (in the rows' order: of `a == b + 1` and
    // `b == a - 1`, the first is used, and `b` is passed).
    for r in k.rows.iter().filter(|r| r.access == "SOLVE") {
        let rhs = expr_names(r.bounds);
        if need.contains(&r.name) && !rhs.contains(&r.name) && rhs.iter().all(|n| need.contains(n) || tune.contains(n)) {
            need.retain(|n| *n != r.name);
        }
    }
    for t in tune {
        if !used.contains(&t) {
            used.push(t);
        }
    }
    Ok((need, used))
}

/// A parameter's kind, as the program's uses make it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A host scalar.
    Scalar,
    /// A buffer of elements of `ty`, written by some launch, or only read.
    Buffer { ty: String, written: bool },
    /// Not used.
    Unused,
}

/// A launch's argument, bound.
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    /// The program's parameter of this index.
    Buffer(usize),
    Scalar(Expr),
}

/// A program checked: each parameter's kind, each site's kernel and its arguments bound to its rows, and the launch
/// bound derived from its loops (over its scalar parameters).
#[derive(Clone, Debug)]
pub struct Checked {
    pub program: Program,
    pub kinds: Vec<Kind>,
    pub kernels: Vec<&'static Declared>,
    /// Each site's arguments: the row (or scalar) name and what it is bound to.
    pub bindings: Vec<Vec<(&'static str, Bound)>>,
    pub launches: Expr,
}

impl Checked {
    /// The parameter named `name`'s index.
    pub fn param(&self, name: &str) -> Option<usize> {
        self.program.params.iter().position(|p| p == name)
    }
}

/// `program` held to the kernels' declarations: the checked program, or every difference.
pub fn check(program: Program, kernels: &'static [Declared], structs: &'static [DeclaredStruct]) -> Result<Checked, Vec<String>> {
    let mut c = Checker { program: &program, kernels, structs, errs: Vec::new(), kinds: vec![Kind::Unused; program.params.len()], sites: vec![None; program.sites.len()] };
    for (i, p) in program.params.iter().enumerate() {
        if program.params[..i].contains(p) {
            c.errs.push(format!("{}: {p} is a parameter twice", program.name));
        }
    }
    // Every site's buffers first (they give the parameters their kinds), then the scalars each statement reads.
    for s in 0..program.sites.len() {
        c.site(s);
    }
    let launches = c.body(&program.body, &mut Vec::new());
    let Checker { errs, kinds, sites, .. } = c;
    if !errs.is_empty() {
        return Err(errs);
    }
    let (kernels_of, bindings) = sites.into_iter().map(Option::unwrap).unzip();
    Ok(Checked { program, kinds, kernels: kernels_of, bindings, launches })
}

type Site = (&'static Declared, Vec<(&'static str, Bound)>);

struct Checker<'p> {
    program: &'p Program,
    kernels: &'static [Declared],
    structs: &'static [DeclaredStruct],
    errs: Vec<String>,
    kinds: Vec<Kind>,
    sites: Vec<Option<Site>>,
}

impl Checker<'_> {
    fn at(&self, line: usize, what: String) -> String {
        format!("{}: line {line}: {what}", self.program.name)
    }

    fn site(&mut self, s: usize) {
        let prog = self.program;
        let call = &prog.sites[s];
        let Some(k) = self.kernels.iter().find(|k| k.name == call.kernel) else {
            self.errs.push(self.at(call.line, format!("no kernel {} is declared", call.kernel)));
            return;
        };
        let (need, may) = match scalar_inputs(k, self.structs) {
            Ok(x) => x,
            Err(e) => return self.errs.push(self.at(call.line, e)),
        };
        let mut bound = Vec::new();
        for r in k.rows.iter().filter(|r| binds(r.access).is_some()) {
            let Some((_, e)) = call.args.iter().find(|(a, _)| a == r.name) else {
                self.errs.push(self.at(call.line, format!("{}: no argument for its buffer #:{}", k.name, r.name)));
                continue;
            };
            let Some(i) = (match e {
                Expr::Name(p) => prog.params.iter().position(|q| q == p),
                _ => None,
            }) else {
                self.errs.push(self.at(call.line, format!("{}: #:{} is a buffer: pass it a parameter", k.name, r.name)));
                continue;
            };
            let writes = binds(r.access) == Some(true);
            let p = &prog.params[i];
            match &mut self.kinds[i] {
                kind @ Kind::Unused => *kind = Kind::Buffer { ty: r.ty.to_owned(), written: writes },
                Kind::Buffer { ty, written } => {
                    if ty != r.ty {
                        let e = format!("{}: line {}: {p} is passed as {} to {}'s #:{}, and as {ty} before", prog.name, call.line, r.ty, k.name, r.name);
                        self.errs.push(e);
                    }
                    *written |= writes;
                }
                Kind::Scalar => unreachable!("scalars are found after every site's buffers"),
            }
            bound.push((r.name, Bound::Buffer(i)));
        }
        for n in &need {
            if !call.args.iter().any(|(a, _)| a == n) {
                self.errs.push(self.at(call.line, format!("{}: no argument for #:{n}, which its rows use", k.name)));
            }
        }
        for (a, e) in &call.args {
            if k.rows.iter().any(|r| r.name == a && binds(r.access).is_some()) {
                continue;
            }
            match may.iter().find(|m| *m == a) {
                Some(&name) => bound.push((name, Bound::Scalar(e.clone()))),
                None => self.errs.push(self.at(call.line, format!("{}: #:{a} is none of its buffers or the scalars its rows use", k.name))),
            }
        }
        self.sites[s] = Some((k, bound));
    }

    /// The names an expression of the host reads: each a scalar parameter (made one if unused) or a loop variable.
    fn scalars(&mut self, names: Vec<&str>, vars: &[&str], line: usize, what: &str) {
        let prog = self.program;
        for n in names {
            if vars.contains(&n) {
                continue;
            }
            match prog.params.iter().position(|p| p == n) {
                None => self.errs.push(self.at(line, format!("{what} names {n}, which is no parameter or loop variable"))),
                Some(i) => match &self.kinds[i] {
                    Kind::Buffer { .. } => self.errs.push(self.at(line, format!("{what} names {n}, a buffer: the host reads scalars only"))),
                    _ => self.kinds[i] = Kind::Scalar,
                },
            }
        }
    }

    /// Checks the scalars `body` reads, and gives its launch bound.
    fn body<'a>(&mut self, body: &'a [Stmt], vars: &mut Vec<&'a str>) -> Expr {
        let prog = self.program;
        let mut total = Expr::Int(0);
        for s in body {
            let n = match s {
                Stmt::Launch(site) => {
                    let call = &prog.sites[*site];
                    let scalar_args: Vec<(String, Vec<&str>)> = match &self.sites[*site] {
                        Some((_, b)) => b
                            .iter()
                            .filter_map(|(row, x)| match x {
                                Bound::Scalar(_) => call.args.iter().find(|(a, _)| a == row).map(|(a, e)| {
                                    let mut names = Vec::new();
                                    e.names(&mut names);
                                    (a.clone(), names)
                                }),
                                Bound::Buffer(_) => None,
                            })
                            .collect(),
                        None => Vec::new(),
                    };
                    for (a, names) in scalar_args {
                        self.scalars(names, vars, call.line, &format!("{}'s #:{a}", call.kernel));
                    }
                    Expr::Int(1)
                }
                Stmt::Do { var, lo, hi, body, line } => {
                    let mut names = Vec::new();
                    lo.names(&mut names);
                    hi.names(&mut names);
                    self.scalars(names, vars, *line, &format!("loop {var}'s range"));
                    vars.push(var);
                    let inner = self.body(body, vars);
                    vars.pop();
                    Expr::bin('*', Expr::bin('-', hi.clone(), lo.clone()), inner)
                }
                Stmt::If { cond, then, otherwise, line } => {
                    let mut names = Vec::new();
                    cond.names(&mut names);
                    self.scalars(names, vars, *line, "a condition");
                    // A bound over the scalars, not their values: both arms.
                    let (a, b) = (self.body(then, vars), self.body(otherwise, vars));
                    Expr::bin('+', a, b)
                }
            };
            total = Expr::bin('+', total, n);
        }
        total
    }
}

// --- The interpreted lowering.

/// What runs a program's launches: kernel `kernel` at `site`, each of its buffer rows bound to the program's
/// parameter of an index, and its scalars' values by name.
pub trait Launcher {
    fn launch(&mut self, site: usize, kernel: &'static Declared, buffers: &[(&'static str, usize)], scalars: &[(&'static str, i64)]) -> Result<(), String>;
}

/// A run's account: the launches it made, and the bound they were held to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub launches: u64,
    pub bound: i64,
}

/// `checked` run with these values of its scalar parameters: each launch handed to `launcher`.
pub fn run(checked: &Checked, scalars: &[(&str, i64)], launcher: &mut dyn Launcher) -> Result<Report, String> {
    let p = &checked.program;
    let mut env = Env::new();
    for (i, name) in p.params.iter().enumerate() {
        if checked.kinds[i] == Kind::Scalar {
            let v = scalars.iter().find(|(n, _)| n == name).ok_or_else(|| format!("{}: no value for {name}", p.name))?.1;
            env.insert(name.clone(), v);
        }
    }
    let bound = checked.launches.eval(&env).map_err(|e| format!("{}: its launch bound: {e}", p.name))?;
    let mut report = Report { launches: 0, bound };
    walk(checked, &p.body, &mut env, launcher, &mut report)?;
    Ok(report)
}

fn walk(c: &Checked, body: &[Stmt], env: &mut Env, launcher: &mut dyn Launcher, report: &mut Report) -> Result<(), String> {
    let name = &c.program.name;
    for s in body {
        match s {
            Stmt::Launch(site) => {
                report.launches += 1;
                if report.launches as i64 > report.bound {
                    return Err(format!("{name}: launch {} past the program's bound of {}", report.launches, report.bound));
                }
                let mut buffers = Vec::new();
                let mut scalars = Vec::new();
                for (row, b) in &c.bindings[*site] {
                    match b {
                        Bound::Buffer(i) => buffers.push((*row, *i)),
                        Bound::Scalar(e) => scalars.push((*row, e.eval(env)?)),
                    }
                }
                let k = c.kernels[*site];
                launcher.launch(*site, k, &buffers, &scalars).map_err(|e| format!("{name}: {}: {e}", k.name))?;
            }
            Stmt::Do { var, lo, hi, body, .. } => {
                let (lo, hi) = (lo.eval(env)?, hi.eval(env)?);
                let outer = env.get(var).copied();
                for i in lo..hi {
                    env.insert(var.clone(), i);
                    walk(c, body, env, launcher, report)?;
                }
                match outer {
                    Some(v) => env.insert(var.clone(), v),
                    None => env.remove(var),
                };
            }
            Stmt::If { cond, then, otherwise, .. } => {
                let arm = if cond.holds(env)? { then } else { otherwise };
                walk(c, arm, env, launcher, report)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
