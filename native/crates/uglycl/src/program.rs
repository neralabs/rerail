//! A program as the reader's nodes give it (`Parser`), and the programs a text holds linked into one (`link`): a call
//! of another program is that program's body, its parameters bound to the call's arguments.

use super::{Atom, Doc, Node};
use std::collections::HashMap;

/// A program parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub name: String,
    pub params: Vec<String>,
    /// Its words, rooms and queues (`word`, `room`, `queue`), the run's own memory.
    pub decls: Vec<Decl>,
    pub body: Vec<Stmt>,
    /// Each launch and library call, by site (`Stmt::Launch`'s and `Stmt::Library`'s index).
    pub sites: Vec<Call>,
    pub line: usize,
}

/// A program's own memory: a word (a value of the device's, which the host reads only at the end, decision 1), a
/// room (a buffer of the run's, its capacity a host expression) or a work queue.
#[derive(Clone, Debug, PartialEq)]
pub enum Decl {
    /// `(word name [type] [#:init v | #:init ((field v) ...)])`: a `uint32_t` or a structure of the kernels'. Without
    /// its type, it is its rows' (the checker's: every row it is passed to has one element type).
    Word { name: String, ty: Option<String>, init: Vec<(String, i64)>, line: usize },
    /// `(room name [type] #:capacity e [#:element-bytes b])`, its type as a word's.
    Room { name: String, ty: Option<String>, capacity: Expr, element_bytes: Option<i64>, line: usize },
    /// `(buffer name [type] #:count e [#:element-bytes b])`: a program-owned fixed-size working buffer (allocated
    /// uninitialized by the launcher, never parked or grown).
    Buffer { name: String, ty: Option<String>, count: Expr, element_bytes: Option<i64>, line: usize },
    /// `(queue name #:capacity e)`: `ukl/workqueue.h`'s linear queue of `e` items.
    Queue { name: String, capacity: Expr, line: usize },
}

impl Decl {
    pub fn name(&self) -> &str {
        match self {
            Decl::Word { name, .. } | Decl::Room { name, .. } | Decl::Buffer { name, .. } | Decl::Queue { name, .. } => name,
        }
    }
    pub fn line(&self) -> usize {
        match self {
            Decl::Word { line, .. } | Decl::Room { line, .. } | Decl::Buffer { line, .. } | Decl::Queue { line, .. } => *line,
        }
    }
}

/// A kernel call (or a library operator's): its kernel and its keyword arguments, in the program's order, and the
/// domain its grid is made over on the device (`#:over (dimension expression)`, an expression of words).
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub kernel: String,
    pub args: Vec<(String, Expr)>,
    pub over: Option<(String, Expr)>,
    /// `#:accumulates ((name default) ...)`: what a launch that may come up short (it writes a room) writes and
    /// reads, each reset to its default before every run of it, so that it runs again from its inputs (decision 0731
    /// §3). A word's default may be left out (`name`): its `#:init`.
    pub accumulates: Vec<Reset>,
    /// `...` among its arguments: each row not passed is bound by its name (`Call::scope`).
    pub rest: bool,
    /// The names `...` binds by, where the call was inlined from another program (`link`): each of that program's
    /// names, as the caller's expression. Empty: the program's own names.
    pub scope: Vec<(String, Expr)>,
    pub line: usize,
}

/// A buffer or word a phase (or a launch, a phase of its own) both reads and writes, written its default before each
/// of its runs (decision 0731 §3). `None`: a word's `#:init`.
#[derive(Clone, Debug, PartialEq)]
pub struct Reset {
    pub name: String,
    pub default: Option<Expr>,
}

/// How a launch by kind gives each kind's kernel its items (decision 0731 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A count phase and a scan give each kind its range; its kernel is launched over that range alone.
    Compacted,
    /// Each kind's kernel walks the whole list and takes its own kind's items.
    Strided,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Launch(usize),
    /// A library operator (`scan`, `segmented-scan`, `compact`, `histogram`, `radix-sort`) at its site.
    Library(usize),
    /// `(do ((var lo (+ var 1))) ((= var hi)) body...)`.
    Do { var: String, lo: Expr, hi: Expr, body: Vec<Stmt>, line: usize },
    /// `(loop #:most m [#:until c] body ...)`: the body at most `m` times, each time first testing `c` (stopping where
    /// it holds). `(drain q #:most m (worker ...))` is `(loop #:most m #:until (= q.active 0) (worker ...))`.
    Loop { most: Expr, until: Option<Cond>, body: Vec<Stmt>, line: usize },
    If { cond: Cond, then: Vec<Stmt>, otherwise: Vec<Stmt>, line: usize },
    /// `(break)`: out of the innermost `do` or `loop`.
    Break { line: usize },
    /// `(seed q #:from buffer #:count n)`: the queue made to hold `buffer`'s first `n` items, nothing else.
    Seed { queue: String, from: String, count: Expr, line: usize },
    /// `(by-kind #:kinds kinds #:n n [#:form f] (code (kernel ...)) ...)`: one launch over the list of `n` items whose
    /// kinds are `kinds`, each arm's kernel over its kind's items.
    ByKind { kinds: String, n: Expr, form: Option<Form>, arms: Vec<(Expr, usize)>, line: usize },
    /// `(call program #:param value ...)`: gone once the text's programs are linked (`link`).
    Call { program: String, args: Vec<(String, Expr)>, line: usize },
    /// `(phase [#:accumulates ((name default) ...)] body ...)`: launches the run parks after once, at its end, and runs
    /// again together where a room they write came up short (decision 0731 §3). A launch that writes a room outside
    /// a phase is a phase of its own.
    Phase { accumulates: Vec<Reset>, body: Vec<Stmt>, line: usize },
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
    /// A name: a parameter, a loop variable, or a word's (`w`, `w.field`) or a queue's (`q.active`, `q.capacity`); or
    /// `(at w)`, word `w`'s first control word's index, a host value (named `@w`): what a kernel that writes the
    /// word in a buffer of control words is told.
    Name(String),
    /// `+ - *`, `/` (`quotient`), `%` (`remainder`), `<` (`shl`), `m` (`min`) or `M` (`max`), over two operands.
    Bin(char, Box<Expr>, Box<Expr>),
    /// `(slice buf elem-offset)`: a buffer (parameter, working buffer, or room) at element offset `elem-offset`.
    Slice(String, Box<Expr>),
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
                    '%' if b == 0 => return Err("division by zero".into()),
                    '%' => a % b,
                    '<' => a.wrapping_shl(b.clamp(0, 62) as u32),
                    'm' => a.min(b),
                    'M' => a.max(b),
                    _ => unreachable!(),
                }
            }
            Expr::Slice(n, _) => return Err(format!("(slice {n} ...) is a buffer, not a scalar")),
        })
    }

    pub(crate) fn names<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Expr::Int(_) => {}
            Expr::Name(n) => out.push(n),
            Expr::Bin(_, a, b) => {
                a.names(out);
                b.names(out);
            }
            Expr::Slice(_, off) => off.names(out),
        }
    }

    pub(crate) fn bin(op: char, a: Expr, b: Expr) -> Expr {
        match (op, &a, &b) {
            ('*', Expr::Int(1), _) | ('+', Expr::Int(0), _) => b,
            ('*', _, Expr::Int(1)) | ('+' | '-', _, Expr::Int(0)) => a,
            ('*', Expr::Int(0), _) | ('*', _, Expr::Int(0)) => Expr::Int(0),
            ('+', Expr::Int(x), Expr::Int(y)) => Expr::Int(x + y),
            ('*', Expr::Int(x), Expr::Int(y)) => Expr::Int(x * y),
            _ => Expr::Bin(op, Box::new(a), Box::new(b)),
        }
    }

    /// The expression with each name `m` maps replaced (a word's field through its word's: `w.f` as `m[w].f`).
    fn subst(&self, m: &HashMap<String, Expr>) -> Result<Expr, String> {
        Ok(match self {
            Expr::Int(i) => Expr::Int(*i),
            Expr::Name(n) if n.starts_with('@') => match m.get(&n[1..]) {
                Some(Expr::Name(b)) => Expr::Name(format!("@{b}")),
                Some(e) => return Err(format!("(at {}): {} is bound to {e}, no word", &n[1..], &n[1..])),
                None => Expr::Name(n.clone()),
            },
            Expr::Name(n) => match (m.get(n), n.split_once('.')) {
                (Some(e), _) => e.clone(),
                (None, Some((base, field))) => match m.get(base) {
                    Some(Expr::Name(b)) => Expr::Name(format!("{b}.{field}")),
                    Some(e) => return Err(format!("{n}: {base} is bound to {e}, which has no fields")),
                    None => Expr::Name(n.clone()),
                },
                (None, None) => Expr::Name(n.clone()),
            },
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(a.subst(m)?), Box::new(b.subst(m)?)),
            Expr::Slice(n, off) => {
                let off = off.subst(m)?;
                match m.get(n) {
                    Some(Expr::Name(b)) => Expr::Slice(b.clone(), Box::new(off)),
                    Some(Expr::Slice(b, base)) => Expr::Slice(b.clone(), Box::new(Expr::bin('+', (**base).clone(), off))),
                    Some(e) => return Err(format!("(slice {n} ...): {n} is bound to {e}, not a buffer")),
                    None => Expr::Slice(n.clone(), Box::new(off)),
                }
            }
        })
    }
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Int(i) => write!(f, "{i}"),
            Expr::Name(n) if n.starts_with('@') => write!(f, "(at {})", &n[1..]),
            Expr::Name(n) => write!(f, "{n}"),
            Expr::Bin('/', a, b) => write!(f, "(quotient {a} {b})"),
            Expr::Bin('%', a, b) => write!(f, "(remainder {a} {b})"),
            Expr::Bin('<', a, b) => write!(f, "(shl {a} {b})"),
            Expr::Bin('m', a, b) => write!(f, "(min {a} {b})"),
            Expr::Bin('M', a, b) => write!(f, "(max {a} {b})"),
            Expr::Bin(op, a, b) => write!(f, "({op} {a} {b})"),
            Expr::Slice(n, off) => write!(f, "(slice {n} {off})"),
        }
    }
}

impl Cond {
    pub fn holds(&self, env: &Env) -> Result<bool, String> {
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

    pub(crate) fn names<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Cond::Cmp(_, a, b) => {
                a.names(out);
                b.names(out);
            }
            Cond::Not(c) => c.names(out),
            Cond::And(cs) | Cond::Or(cs) => cs.iter().for_each(|c| c.names(out)),
        }
    }

    fn subst(&self, m: &HashMap<String, Expr>) -> Result<Cond, String> {
        Ok(match self {
            Cond::Cmp(op, a, b) => Cond::Cmp(op.clone(), a.subst(m)?, b.subst(m)?),
            Cond::Not(c) => Cond::Not(Box::new(c.subst(m)?)),
            Cond::And(cs) => Cond::And(cs.iter().map(|c| c.subst(m)).collect::<Result<_, _>>()?),
            Cond::Or(cs) => Cond::Or(cs.iter().map(|c| c.subst(m)).collect::<Result<_, _>>()?),
        })
    }
}

/// The library's operators, called as kernels are (their rows: `crate::LIBRARY`).
pub const LIBRARY_OPS: [&str; 5] = ["scan", "segmented-scan", "compact", "histogram", "radix-sort"];

// --- The parser: the reader's nodes as a program.

fn err<T>(n: &Node, what: impl std::fmt::Display) -> Result<T, String> {
    Err(format!("line {}: {what}", n.line()))
}

struct Parser {
    sites: Vec<Call>,
}

/// Keyword arguments: each `#:name` and its value.
type Keywords<'d> = Vec<(&'d str, Node<'d>)>;

/// The keyword arguments at `items[from..]`, up to the first item that is not a keyword: each `#:name` and its value,
/// and where they end.
fn keywords<'d>(what: &str, items: &[Node<'d>], from: usize) -> Result<(Keywords<'d>, usize), String> {
    let mut out: Vec<(&str, Node)> = Vec::new();
    let mut i = from;
    while let Some(Atom::Kw(k)) = items.get(i).map(Node::atom) {
        let Some(v) = items.get(i + 1) else { return err(&items[i], format!("{what}: #:{k} without its value")) };
        if out.iter().any(|(a, _)| *a == k) {
            return err(v, format!("{what}: #:{k} twice"));
        }
        out.push((k, *v));
        i += 2;
    }
    Ok((out, i))
}

/// The value of keyword `k` among `kws`.
fn kw<'d>(kws: &[(&str, Node<'d>)], k: &str) -> Option<Node<'d>> {
    kws.iter().find(|(a, _)| *a == k).map(|(_, v)| *v)
}

/// `kws` holds only keywords of `allowed`.
fn only(n: &Node, what: &str, kws: &[(&str, Node)], allowed: &[&str]) -> Result<(), String> {
    match kws.iter().find(|(k, _)| !allowed.contains(k)) {
        Some((k, v)) => err(v, format!("{what}: #:{k} is not one of its keywords ({})", allowed.iter().map(|a| format!("#:{a}")).collect::<Vec<_>>().join(" "))),
        None => {
            let _ = n;
            Ok(())
        }
    }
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
        // Its declarations first, then its statements.
        let mut decls = Vec::new();
        let mut at = 2;
        while let Some(d) = items.get(at).filter(|d| matches!(d.head(), Some("word" | "room" | "buffer" | "queue"))) {
            decls.push(self.decl(d)?);
            at += 1;
        }
        let body = self.body(&items[at..])?;
        Ok(Program { name, params: names, decls, body, sites: std::mem::take(&mut self.sites), line: n.line() })
    }

    fn decl(&mut self, n: &Node) -> Result<Decl, String> {
        let items = n.items();
        let head = n.head().unwrap_or_default();
        let line = n.line();
        let name = items.get(1).and_then(Node::sym).ok_or_else(|| format!("line {line}: `({head} name ...)`: its name"))?.to_owned();
        match head {
            "word" => {
                let ty = items.get(2).and_then(Node::sym).map(str::to_owned);
                let (kws, end) = keywords(&format!("word {name}"), &items, if ty.is_some() { 3 } else { 2 })?;
                only(n, &format!("word {name}"), &kws, &["init"])?;
                if end != items.len() {
                    return err(&items[end], format!("word {name}: `(word name [type] [#:init v])`"));
                }
                let init = match kw(&kws, "init") {
                    None => Vec::new(),
                    Some(v) => match v.atom() {
                        Atom::Int(i) => vec![(String::new(), i)],
                        Atom::List => v
                            .items()
                            .iter()
                            .map(|f| match &f.items()[..] {
                                [k, x] => match (k.sym(), x.atom()) {
                                    (Some(k), Atom::Int(x)) => Ok((k.to_owned(), x)),
                                    _ => err(f, format!("word {name}: a field's value is `(field number)`")),
                                },
                                _ => err(f, format!("word {name}: a field's value is `(field number)`")),
                            })
                            .collect::<Result<_, _>>()?,
                        _ => return err(&v, format!("word {name}: #:init is a number, or `((field number) ...)`")),
                    },
                };
                Ok(Decl::Word { name, ty, init, line })
            }
            "room" => {
                let ty = items.get(2).and_then(Node::sym).map(str::to_owned);
                let (kws, end) = keywords(&format!("room {name}"), &items, if ty.is_some() { 3 } else { 2 })?;
                only(n, &format!("room {name}"), &kws, &["capacity", "element-bytes"])?;
                let Some(c) = kw(&kws, "capacity").filter(|_| end == items.len()) else { return err(n, format!("room {name}: `(room name [type] #:capacity e)`")) };
                let element_bytes = match kw(&kws, "element-bytes").map(|b| b.atom()) {
                    None => None,
                    Some(Atom::Int(b)) => Some(b),
                    Some(_) => return err(n, format!("room {name}: #:element-bytes is a number")),
                };
                Ok(Decl::Room { name, ty, capacity: self.expr(&c)?, element_bytes, line })
            }
            "buffer" => {
                let ty = items.get(2).and_then(Node::sym).map(str::to_owned);
                let (kws, end) = keywords(&format!("buffer {name}"), &items, if ty.is_some() { 3 } else { 2 })?;
                only(n, &format!("buffer {name}"), &kws, &["count", "element-bytes"])?;
                let Some(c) = kw(&kws, "count").filter(|_| end == items.len()) else { return err(n, format!("buffer {name}: `(buffer name [type] #:count e)`")) };
                let element_bytes = match kw(&kws, "element-bytes").map(|b| b.atom()) {
                    None => None,
                    Some(Atom::Int(b)) => Some(b),
                    Some(_) => return err(n, format!("buffer {name}: #:element-bytes is a number")),
                };
                Ok(Decl::Buffer { name, ty, count: self.expr(&c)?, element_bytes, line })
            }
            _ => {
                let (kws, end) = keywords(&format!("queue {name}"), &items, 2)?;
                only(n, &format!("queue {name}"), &kws, &["capacity"])?;
                let Some(c) = kw(&kws, "capacity").filter(|_| end == items.len()) else { return err(n, format!("queue {name}: `(queue name #:capacity e)`")) };
                Ok(Decl::Queue { name, capacity: self.expr(&c)?, line })
            }
        }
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
        let line = n.line();
        match head {
            "begin" => out.extend(self.body(&items[1..])?),
            "do" => out.push(self.do_loop(n)?),
            "when" | "unless" => {
                let Some(c) = items.get(1) else { return err(n, format!("`{head}` without its condition")) };
                let mut cond = self.cond(c)?;
                if head == "unless" {
                    cond = Cond::Not(Box::new(cond));
                }
                out.push(Stmt::If { cond, then: self.body(&items[2..])?, otherwise: Vec::new(), line });
            }
            "if" => {
                if items.len() != 4 {
                    return err(n, "`if` takes a condition and both its arms (`when` takes one)");
                }
                let cond = self.cond(&items[1])?;
                let then = self.body(&items[2..3])?;
                let otherwise = self.body(&items[3..4])?;
                out.push(Stmt::If { cond, then, otherwise, line });
            }
            "loop" => {
                let (kws, end) = keywords("loop", &items, 1)?;
                only(n, "loop", &kws, &["most", "until"])?;
                let Some(most) = kw(&kws, "most") else { return err(n, "a loop declares its most turns: `(loop #:most m [#:until c] body ...)`") };
                let until = kw(&kws, "until").map(|c| self.cond(&c)).transpose()?;
                out.push(Stmt::Loop { most: self.expr(&most)?, until, body: self.body(&items[end..])?, line });
            }
            "break" => {
                if items.len() != 1 {
                    return err(n, "`(break)` takes nothing");
                }
                out.push(Stmt::Break { line });
            }
            "seed" => {
                let queue = items.get(1).and_then(Node::sym).ok_or_else(|| format!("line {line}: `(seed queue #:from buffer #:count n)`"))?.to_owned();
                let (kws, end) = keywords("seed", &items, 2)?;
                only(n, "seed", &kws, &["from", "count"])?;
                let (Some(from), Some(count)) = (kw(&kws, "from").and_then(|f| f.sym().map(str::to_owned)), kw(&kws, "count")) else {
                    return err(n, "`(seed queue #:from buffer #:count n)`");
                };
                if end != items.len() {
                    return err(&items[end], "`(seed queue #:from buffer #:count n)`");
                }
                out.push(Stmt::Seed { queue, from, count: self.expr(&count)?, line });
            }
            "drain" => {
                let shape = "`(drain queue #:most m (worker #:row value ...))`";
                let queue = items.get(1).and_then(Node::sym).ok_or_else(|| format!("line {line}: {shape}"))?.to_owned();
                let (kws, end) = keywords("drain", &items, 2)?;
                only(n, "drain", &kws, &["most"])?;
                let (Some(most), [worker]) = (kw(&kws, "most"), &items[end..]) else { return err(n, shape) };
                let site = self.call(worker)?;
                let until = Cond::Cmp("=".into(), Expr::Name(format!("{queue}.active")), Expr::Int(0));
                out.push(Stmt::Loop { most: self.expr(&most)?, until: Some(until), body: vec![Stmt::Launch(site)], line });
            }
            "by-kind" => {
                let shape = "`(by-kind #:kinds kinds #:n n [#:form compacted|strided] (code (kernel ...)) ...)`";
                let (kws, end) = keywords("by-kind", &items, 1)?;
                only(n, "by-kind", &kws, &["kinds", "n", "form"])?;
                let (Some(kinds), Some(count)) = (kw(&kws, "kinds").and_then(|k| k.sym().map(str::to_owned)), kw(&kws, "n")) else { return err(n, shape) };
                let form = match kw(&kws, "form").map(|f| f.atom()) {
                    None => None,
                    Some(Atom::Sym("compacted")) => Some(Form::Compacted),
                    Some(Atom::Sym("strided")) => Some(Form::Strided),
                    Some(_) => return err(n, "by-kind: #:form is `compacted` or `strided`"),
                };
                let mut arms = Vec::new();
                for a in &items[end..] {
                    let [code, call] = &a.items()[..] else { return err(a, format!("by-kind: an arm is `(code (kernel ...))`: {shape}")) };
                    arms.push((self.expr(code)?, self.call(call)?));
                }
                if arms.is_empty() {
                    return err(n, format!("by-kind without arms: {shape}"));
                }
                out.push(Stmt::ByKind { kinds, n: self.expr(&count)?, form, arms, line });
            }
            "phase" => {
                let (kws, end) = keywords("phase", &items, 1)?;
                only(n, "phase", &kws, &["accumulates"])?;
                let accumulates = match kw(&kws, "accumulates") {
                    Some(v) => self.resets("phase", &v)?,
                    None => Vec::new(),
                };
                out.push(Stmt::Phase { accumulates, body: self.body(&items[end..])?, line });
            }
            "call" => {
                let program = items.get(1).and_then(Node::sym).ok_or_else(|| format!("line {line}: `(call program #:param value ...)`"))?.to_owned();
                let (kws, end) = keywords(&format!("call {program}"), &items, 2)?;
                if end != items.len() {
                    return err(&items[end], format!("call {program}: each argument is by keyword (`#:param value`)"));
                }
                let args = kws.iter().map(|(k, v)| Ok(((*k).to_owned(), self.expr(v)?))).collect::<Result<_, String>>()?;
                out.push(Stmt::Call { program, args, line });
            }
            "word" | "room" | "buffer" | "queue" => return err(n, format!("`{head}` is a declaration: a program's declarations come before its statements")),
            "define" | "let" | "let*" | "letrec" | "set!" | "lambda" => return err(n, format!("`{head}` is not a form of a program's body")),
            op if LIBRARY_OPS.contains(&op) => {
                let site = self.call(n)?;
                out.push(Stmt::Library(site));
            }
            _ => {
                let site = self.call(n)?;
                out.push(Stmt::Launch(site));
            }
        }
        Ok(())
    }

    /// `#:accumulates ((name default) ...)`: each a name and its default (a host expression), or a word's name alone.
    fn resets(&mut self, what: &str, v: &Node) -> Result<Vec<Reset>, String> {
        let shape = format!("{what}: #:accumulates is `((name default) ...)`, or a word's `name` alone (its #:init)");
        if !v.is_list() {
            return err(v, shape);
        }
        let mut out = Vec::new();
        for x in v.items() {
            if let Some(name) = x.sym() {
                out.push(Reset { name: name.to_owned(), default: None });
                continue;
            }
            let [name, d] = &x.items()[..] else { return err(&x, shape) };
            let Some(name) = name.sym() else { return err(&x, shape) };
            out.push(Reset { name: name.to_owned(), default: Some(self.expr(d)?) });
        }
        Ok(out)
    }

    /// A kernel call, `(kernel #:row value ... [...] [#:over (dimension expression)])`, as a site.
    fn call(&mut self, n: &Node) -> Result<usize, String> {
        let Some(kernel) = n.head() else { return err(n, "a kernel call is `(kernel #:row value ...)`") };
        let items = n.items();
        let mut args: Vec<(String, Expr)> = Vec::new();
        let mut over = None;
        let mut accumulates: Option<Vec<Reset>> = None;
        let mut rest = false;
        let mut i = 1;
        while i < items.len() {
            if items[i].atom() == Atom::Sym("...") {
                if rest {
                    return err(&items[i], format!("{kernel}: `...` twice"));
                }
                rest = true;
                i += 1;
                continue;
            }
            let Atom::Kw(k) = items[i].atom() else {
                return err(&items[i], format!("{kernel}: each argument is by keyword (`#:row value`), or `...` (each row not passed bound by its name)"));
            };
            let Some(v) = items.get(i + 1) else { return err(n, format!("{kernel}: #:{k} without its value")) };
            if args.iter().any(|(a, _)| a == k) || (k == "over" && over.is_some()) || (k == "accumulates" && accumulates.is_some()) {
                return err(v, format!("{kernel}: #:{k} twice"));
            }
            if k == "accumulates" {
                accumulates = Some(self.resets(kernel, v)?);
            } else if k == "over" {
                let [d, e] = &v.items()[..] else { return err(v, format!("{kernel}: #:over is `(dimension expression)`")) };
                let Some(d) = d.sym() else { return err(v, format!("{kernel}: #:over is `(dimension expression)`")) };
                over = Some((d.to_owned(), self.expr(e)?));
            } else {
                args.push((k.to_owned(), self.expr(v)?));
            }
            i += 2;
        }
        self.sites.push(Call { kernel: kernel.to_owned(), args, over, accumulates: accumulates.unwrap_or_default(), rest, scope: Vec::new(), line: n.line() });
        Ok(self.sites.len() - 1)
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
            Atom::List if n.head() == Some("at") => match &n.items()[1..] {
                [w] if w.sym().is_some() => Ok(Expr::Name(format!("@{}", w.sym().expect("a symbol")))),
                _ => err(n, "`(at w)` takes a word's name"),
            },
            Atom::List if n.head() == Some("slice") => match &n.items()[1..] {
                [b, off] if b.sym().is_some() => Ok(Expr::Slice(b.sym().expect("a symbol").to_owned(), Box::new(self.expr(off)?))),
                _ => err(n, "`(slice buffer offset)` takes a buffer name and an element offset expression"),
            },
            Atom::List => {
                let op = match n.head() {
                    Some("+") => '+',
                    Some("-") => '-',
                    Some("*") => '*',
                    Some("quotient") => '/',
                    Some("remainder") => '%',
                    Some("shl") => '<',
                    Some("min") => 'm',
                    Some("max") => 'M',
                    _ => return err(n, "an expression is a number, a name, or `+ - * quotient remainder shl min max` of them"),
                };
                let args = n.items()[1..].iter().map(|a| self.expr(a)).collect::<Result<Vec<_>, _>>()?;
                match (op, args.len()) {
                    ('-', 1) => Ok(Expr::Bin('-', Box::new(Expr::Int(0)), Box::new(args[0].clone()))),
                    (_, 0 | 1) | ('/' | '%' | '<', 3..) => err(n, "an operation takes two operands (`+`, `-`, `*`, `min` and `max` more)"),
                    _ => Ok(args.into_iter().reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b))).unwrap()),
                }
            }
        }
    }
}

/// The programs `text` holds, each read from its tape, none linked.
pub fn parse_programs(text: &str) -> Result<Vec<Program>, String> {
    let tape = super::tape(text)?;
    let d = Doc { r: tape.reader(super::lang())?, text };
    // The root is the grammar's `program`, its data the text's.
    let nodes = Node { d: &d, i: 0 }.items();
    if nodes.is_empty() {
        return Err("no program".into());
    }
    let mut out: Vec<Program> = Vec::new();
    for n in &nodes {
        let p = Parser { sites: Vec::new() }.program(n)?;
        if out.iter().any(|q| q.name == p.name) {
            return err(n, format!("a second program {}", p.name));
        }
        out.push(p);
    }
    Ok(out)
}

/// `text` parsed: its first program, each call of another program of the text linked in (`link`).
pub fn parse(text: &str) -> Result<Program, String> {
    let programs = parse_programs(text)?;
    link(&programs, &programs[0].name)
}

/// Program `entry` of `programs` with each call of another program replaced by that program's body: its
/// parameters bound to the call's arguments (a buffer to a name, a scalar to an expression), its words, rooms,
/// queues and loop variables its own (renamed `program~k~name`), its sites the caller's.
pub fn link(programs: &[Program], entry: &str) -> Result<Program, String> {
    let p = programs.iter().find(|p| p.name == entry).ok_or_else(|| format!("no program {entry}"))?;
    let mut out = Program { name: p.name.clone(), params: p.params.clone(), decls: p.decls.clone(), body: Vec::new(), sites: p.sites.clone(), line: p.line };
    let mut calls = 0;
    out.body = inline(programs, &p.body, &mut out, &mut vec![p.name.clone()], &mut calls, &HashMap::new(), 0)?;
    Ok(out)
}

/// `body` (of a program whose sites start at `base` in `out`, its names mapped by `m`) with its calls inlined.
fn inline(programs: &[Program], body: &[Stmt], out: &mut Program, stack: &mut Vec<String>, calls: &mut usize, m: &HashMap<String, Expr>, base: usize) -> Result<Vec<Stmt>, String> {
    let rename = |n: &String| -> Result<String, String> {
        match m.get(n) {
            Some(Expr::Name(x)) => Ok(x.clone()),
            Some(e) => Err(format!("{n} is bound to {e}, not a name")),
            None => Ok(n.clone()),
        }
    };
    let mut res = Vec::new();
    for s in body {
        res.push(match s {
            Stmt::Launch(site) => Stmt::Launch(site + base),
            Stmt::Library(site) => Stmt::Library(site + base),
            Stmt::Do { var, lo, hi, body, line } => {
                Stmt::Do { var: rename(var)?, lo: lo.subst(m)?, hi: hi.subst(m)?, body: inline(programs, body, out, stack, calls, m, base)?, line: *line }
            }
            Stmt::Loop { most, until, body, line } => Stmt::Loop {
                most: most.subst(m)?,
                until: until.as_ref().map(|c| c.subst(m)).transpose()?,
                body: inline(programs, body, out, stack, calls, m, base)?,
                line: *line,
            },
            Stmt::If { cond, then, otherwise, line } => Stmt::If {
                cond: cond.subst(m)?,
                then: inline(programs, then, out, stack, calls, m, base)?,
                otherwise: inline(programs, otherwise, out, stack, calls, m, base)?,
                line: *line,
            },
            Stmt::Break { line } => Stmt::Break { line: *line },
            Stmt::Phase { accumulates, body, line } => Stmt::Phase {
                accumulates: accumulates.iter().map(|r| Ok(Reset { name: rename(&r.name)?, default: r.default.as_ref().map(|d| d.subst(m)).transpose()? })).collect::<Result<_, String>>()?,
                body: inline(programs, body, out, stack, calls, m, base)?,
                line: *line,
            },
            Stmt::Seed { queue, from, count, line } => Stmt::Seed { queue: rename(queue)?, from: rename(from)?, count: count.subst(m)?, line: *line },
            Stmt::ByKind { kinds, n, form, arms, line } => Stmt::ByKind {
                kinds: rename(kinds)?,
                n: n.subst(m)?,
                form: *form,
                arms: arms.iter().map(|(c, site)| Ok((c.subst(m)?, site + base))).collect::<Result<_, String>>()?,
                line: *line,
            },
            Stmt::Call { program, args, line } => {
                let at = |what: String| format!("{}: line {line}: {what}", stack[0]);
                if stack.contains(program) {
                    return Err(at(format!("{program} calls itself (through {})", stack.join(" → "))));
                }
                let Some(callee) = programs.iter().find(|p| &p.name == program) else { return Err(at(format!("no program {program}"))) };
                *calls += 1;
                let k = *calls;
                let mut cm: HashMap<String, Expr> = HashMap::new();
                for (a, _) in args {
                    if !callee.params.contains(a) {
                        return Err(at(format!("call {program}: #:{a} is none of its parameters")));
                    }
                }
                for prm in &callee.params {
                    let Some((_, e)) = args.iter().find(|(a, _)| a == prm) else { return Err(at(format!("call {program}: no argument for its parameter #:{prm}"))) };
                    cm.insert(prm.clone(), e.subst(m)?);
                }
                // The callee's own names: its declarations and its loop variables.
                let own = |n: &str| Expr::Name(format!("{program}~{k}~{n}"));
                for d in &callee.decls {
                    cm.insert(d.name().to_owned(), own(d.name()));
                }
                let mut vars = Vec::new();
                loop_vars(&callee.body, &mut vars);
                for v in vars {
                    cm.insert(v.clone(), own(&v));
                }
                for d in &callee.decls {
                    let name = format!("{program}~{k}~{}", d.name());
                    out.decls.push(match d {
                        Decl::Word { ty, init, line, .. } => Decl::Word { name, ty: ty.clone(), init: init.clone(), line: *line },
                        Decl::Room { ty, capacity, element_bytes, line, .. } => Decl::Room { name, ty: ty.clone(), capacity: capacity.subst(&cm)?, element_bytes: *element_bytes, line: *line },
                        Decl::Buffer { ty, count, element_bytes, line, .. } => Decl::Buffer { name, ty: ty.clone(), count: count.subst(&cm)?, element_bytes: *element_bytes, line: *line },
                        Decl::Queue { capacity, line, .. } => Decl::Queue { name, capacity: capacity.subst(&cm)?, line: *line },
                    });
                }
                let cbase = out.sites.len();
                for c in &callee.sites {
                    let args = c.args.iter().map(|(a, e)| Ok((a.clone(), e.subst(&cm)?))).collect::<Result<_, String>>().map_err(at)?;
                    let over = c.over.as_ref().map(|(d, e)| Ok::<_, String>((d.clone(), e.subst(&cm)?))).transpose().map_err(at)?;
                    let accumulates = c
                        .accumulates
                        .iter()
                        .map(|r| {
                            let name = match cm.get(&r.name) {
                                Some(Expr::Name(x)) => x.clone(),
                                Some(e) => return Err(at(format!("#:accumulates {} is bound to {e}, not a name", r.name))),
                                None => r.name.clone(),
                            };
                            Ok(Reset { name, default: r.default.as_ref().map(|d| d.subst(&cm)).transpose().map_err(at)? })
                        })
                        .collect::<Result<_, String>>()?;
                    // `...` binds by the callee's names: each as the caller's expression (an inlined call's, through
                    // its own scope).
                    let scope = if !c.rest {
                        Vec::new()
                    } else if !c.scope.is_empty() {
                        c.scope.iter().map(|(n, e)| Ok((n.clone(), e.subst(&cm)?))).collect::<Result<_, String>>().map_err(at)?
                    } else {
                        let mut names: Vec<String> = callee.params.clone();
                        names.extend(callee.decls.iter().map(|d| d.name().to_owned()));
                        let mut vars = Vec::new();
                        loop_vars(&callee.body, &mut vars);
                        names.extend(vars);
                        names.iter().map(|n| (n.clone(), cm.get(n).cloned().unwrap_or_else(|| Expr::Name(n.clone())))).collect()
                    };
                    out.sites.push(Call { kernel: c.kernel.clone(), args, over, accumulates, rest: c.rest, scope, line: c.line });
                }
                stack.push(program.clone());
                let b = inline(programs, &callee.body, out, stack, calls, &cm, cbase)?;
                stack.pop();
                res.extend(b);
                continue;
            }
        });
    }
    Ok(res)
}

/// The loop variables of `body`, each once.
pub(crate) fn loop_vars_of(body: &[Stmt], out: &mut Vec<String>) {
    loop_vars(body, out);
}

fn loop_vars(body: &[Stmt], out: &mut Vec<String>) {
    for s in body {
        match s {
            Stmt::Do { var, body, .. } => {
                if !out.contains(var) {
                    out.push(var.clone());
                }
                loop_vars(body, out);
            }
            Stmt::Loop { body, .. } => loop_vars(body, out),
            Stmt::If { then, otherwise, .. } => {
                loop_vars(then, out);
                loop_vars(otherwise, out);
            }
            Stmt::Phase { body, .. } => loop_vars(body, out),
            _ => {}
        }
    }
}
