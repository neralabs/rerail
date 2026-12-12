//! The gate (decision 0731 §2): what a program decides on the device. A condition on a word, a loop until a word
//! holds, a break under one, a grid made over a word, and a launch by kind's ranges are each a short program of this
//! bytecode, run by one thread of the runtime's gate kernel (`ukl/uglycl.h`, `uglycl_gate`) between the launches,
//! over the run's control words: the words, the queues' control, each condition's flag and each gated launch's
//! counts, which the next launch reads as an indirect launch's threadgroups. The host never reads them (decision 1).
//!
//! The bytecode is a stack machine of `u32`s: unsigned arithmetic that wraps, comparisons and logic of 0 and 1, a
//! quotient by 0 is 0. `run` is its reference, which the device's gate kernel equals (UglyCL's device tests).

use crate::{Cond, Expr};

pub const END: u32 = 0;
/// `CONST v`: pushes `v`.
pub const CONST: u32 = 1;
/// `LOAD slot`: pushes control word `slot`.
pub const LOAD: u32 = 2;
/// `STORE slot`: pops into control word `slot`.
pub const STORE: u32 = 3;
pub const ADD: u32 = 4;
pub const SUB: u32 = 5;
pub const MUL: u32 = 6;
/// `a / b`, 0 where `b` is 0.
pub const DIV: u32 = 7;
/// `ceil(a / b)`, 0 where `b` is 0.
pub const CEILDIV: u32 = 8;
pub const MIN: u32 = 9;
pub const MAX: u32 = 10;
pub const LT: u32 = 11;
pub const LE: u32 = 12;
pub const EQ: u32 = 13;
pub const NE: u32 = 14;
pub const GT: u32 = 15;
pub const GE: u32 = 16;
pub const AND: u32 = 17;
pub const OR: u32 = 18;
/// `NOT`: 1 where the top is 0, else 0.
pub const NOT: u32 = 19;

/// The most words a gate's program has, and the most values on its stack (the gate kernel's).
pub const MAX_WORDS: usize = 256;
pub const STACK: usize = 16;

/// A gate's program, as it is made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Code(pub Vec<u32>);

impl Code {
    pub fn konst(&mut self, v: u32) {
        self.0.extend([CONST, v]);
    }
    pub fn load(&mut self, slot: u32) {
        self.0.extend([LOAD, slot]);
    }
    pub fn store(&mut self, slot: u32) {
        self.0.extend([STORE, slot]);
    }
    pub fn op(&mut self, op: u32) {
        self.0.push(op);
    }
    pub fn extend(&mut self, c: &[u32]) {
        self.0.extend_from_slice(c);
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A host value as a constant of the gate's (a word is 32 bits).
pub fn word(v: i64, what: &str) -> Result<u32, String> {
    u32::try_from(v).map_err(|_| format!("{what} is {v}, not a word's value (0 to 2^32 - 1)"))
}

/// The deepest `code` takes its stack, or why it is not a program of the gate's (an operand missing, a stack past
/// `STACK`, more than `MAX_WORDS` words).
pub fn depth(code: &[u32]) -> Result<usize, String> {
    if code.len() > MAX_WORDS {
        return Err(format!("a gate of {} words, past its {MAX_WORDS}", code.len()));
    }
    let (mut d, mut most, mut i) = (0usize, 0usize, 0);
    while i < code.len() {
        let (pops, pushes, len) = match code[i] {
            CONST | LOAD => (0, 1, 2),
            STORE => (1, 0, 2),
            NOT => (1, 1, 1),
            ADD..=OR => (2, 1, 1),
            op => return Err(format!("{op} at {i} is no operation of the gate's")),
        };
        if i + len > code.len() {
            return Err(format!("operation {} at {i} without its operand", code[i]));
        }
        if d < pops {
            return Err(format!("operation {} at {i} on a stack of {d}", code[i]));
        }
        d = d - pops + pushes;
        most = most.max(d);
        i += len;
    }
    if most > STACK {
        return Err(format!("a gate's stack of {most}, past its {STACK}"));
    }
    Ok(most)
}

/// `code` run over `control`, as the gate kernel runs it: the reference.
pub fn run(code: &[u32], control: &mut [u32]) -> Result<(), String> {
    depth(code)?;
    run_in(code, control).map_err(|f| f.to_string())
}

/// The words a gate reads its code from, or reads and writes as its control words: 32-bit words, in a slice of them
/// or in a block's bytes (little-endian, `LeWords`).
pub trait Words {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn get(&self, i: usize) -> u32;
    fn set(&mut self, _i: usize, _v: u32) {
        unreachable!("code is read only")
    }
}

impl Words for [u32] {
    fn len(&self) -> usize {
        <[u32]>::len(self)
    }
    fn get(&self, i: usize) -> u32 {
        self[i]
    }
    fn set(&mut self, i: usize, v: u32) {
        self[i] = v;
    }
}

/// 32-bit little-endian words in bytes: a block's body, as a delta operation reads the run's control words and a
/// gate's code (`uglycl_gate`).
pub struct LeWords<B>(pub B);

impl<B: AsRef<[u8]> + AsMut<[u8]>> Words for LeWords<B> {
    fn len(&self) -> usize {
        self.0.as_ref().len() / 4
    }
    fn get(&self, i: usize) -> u32 {
        u32::from_le_bytes(self.0.as_ref()[4 * i..4 * i + 4].try_into().expect("4 bytes"))
    }
    fn set(&mut self, i: usize, v: u32) {
        self.0.as_mut()[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
    }
}

/// Code read in place from bytes (`LeWords` of a read-only body).
pub struct LeCode<'a>(pub &'a [u8]);

impl Words for LeCode<'_> {
    fn len(&self) -> usize {
        self.0.len() / 4
    }
    fn get(&self, i: usize) -> u32 {
        u32::from_le_bytes(self.0[4 * i..4 * i + 4].try_into().expect("4 bytes"))
    }
}

/// Why a gate stopped: an operation it has none of, one missing its operand, its stack past `STACK` or below none,
/// or a control word past the run's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    NoOperation(u32, usize),
    NoOperand(usize),
    Stack(usize),
    Control(u32, usize),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Fault::NoOperation(op, at) => write!(f, "{op} at {at} is no operation of the gate's"),
            Fault::NoOperand(at) => write!(f, "operation at {at} without its operand"),
            Fault::Stack(at) => write!(f, "the stack past {STACK} or below none at {at}"),
            Fault::Control(s, n) => write!(f, "control word {s} of {n}"),
        }
    }
}

/// `code` run over `control` with a stack of its own (`STACK` words, never allocated): what the gate kernel and the
/// delta operation's twin (`uglycl_gate`) run.
pub fn run_in<C: Words + ?Sized, W: Words + ?Sized>(code: &C, control: &mut W) -> Result<(), Fault> {
    let mut st = [0u32; STACK];
    let (mut d, mut i, n) = (0usize, 0usize, code.len());
    let slot = |s: u32, n: usize| if (s as usize) < n { Ok(s as usize) } else { Err(Fault::Control(s, n)) };
    while i < n {
        let op = code.get(i);
        match op {
            CONST | LOAD | STORE if i + 1 >= n => return Err(Fault::NoOperand(i)),
            CONST | LOAD => {
                if d == STACK {
                    return Err(Fault::Stack(i));
                }
                st[d] = if op == CONST { code.get(i + 1) } else { control.get(slot(code.get(i + 1), control.len())?) };
                d += 1;
                i += 2;
                continue;
            }
            STORE => {
                if d == 0 {
                    return Err(Fault::Stack(i));
                }
                d -= 1;
                let at = slot(code.get(i + 1), control.len())?;
                control.set(at, st[d]);
                i += 2;
                continue;
            }
            NOT => {
                if d == 0 {
                    return Err(Fault::Stack(i));
                }
                st[d - 1] = u32::from(st[d - 1] == 0);
            }
            ADD..=OR => {
                if d < 2 {
                    return Err(Fault::Stack(i));
                }
                let (a, b) = (st[d - 2], st[d - 1]);
                d -= 1;
                st[d - 1] = match op {
                    ADD => a.wrapping_add(b),
                    SUB => a.wrapping_sub(b),
                    MUL => a.wrapping_mul(b),
                    DIV => a.checked_div(b).unwrap_or(0),
                    CEILDIV => a.checked_div(b).map_or(0, |q| q + u32::from(!a.is_multiple_of(b))),
                    MIN => a.min(b),
                    MAX => a.max(b),
                    LT => u32::from(a < b),
                    LE => u32::from(a <= b),
                    EQ => u32::from(a == b),
                    NE => u32::from(a != b),
                    GT => u32::from(a > b),
                    GE => u32::from(a >= b),
                    AND => u32::from(a != 0 && b != 0),
                    OR => u32::from(a != 0 || b != 0),
                    _ => unreachable!("ADD..=OR"),
                };
            }
            op => return Err(Fault::NoOperation(op, i)),
        }
        i += 1;
    }
    Ok(())
}

/// What a name of an expression the gate computes is: a control word, or a value the host knows.
pub enum Value {
    Slot(u32),
    Host(i64),
}

/// `e` as code that pushes its value, each name as `name` says.
pub fn expr(e: &Expr, name: &dyn Fn(&str) -> Result<Value, String>, out: &mut Code) -> Result<(), String> {
    match e {
        Expr::Int(i) => out.konst(word(*i, "a number")?),
        Expr::Name(n) => match name(n)? {
            Value::Slot(s) => out.load(s),
            Value::Host(v) => out.konst(word(v, n)?),
        },
        Expr::Bin(op, a, b) => {
            expr(a, name, out)?;
            expr(b, name, out)?;
            out.op(match op {
                '+' => ADD,
                '-' => SUB,
                '*' => MUL,
                '/' => DIV,
                'm' => MIN,
                'M' => MAX,
                _ => return Err(format!("operator {op} is host-only (not a gate operation)")),
            });
        }
        Expr::Slice(n, _) => return Err(format!("(slice {n} ...) is a buffer, not a gate value")),
    }
    Ok(())
}

/// `c` as code that pushes 1 where it holds, else 0.
pub fn cond(c: &Cond, name: &dyn Fn(&str) -> Result<Value, String>, out: &mut Code) -> Result<(), String> {
    match c {
        Cond::Cmp(op, a, b) => {
            expr(a, name, out)?;
            expr(b, name, out)?;
            out.op(match op.as_str() {
                "=" => EQ,
                "<" => LT,
                "<=" => LE,
                ">" => GT,
                ">=" => GE,
                _ => unreachable!(),
            });
        }
        Cond::Not(c) => {
            cond(c, name, out)?;
            out.op(NOT);
        }
        Cond::And(cs) | Cond::Or(cs) => {
            let op = if matches!(c, Cond::And(_)) { AND } else { OR };
            match cs.split_first() {
                None => out.konst(u32::from(op == AND)),
                Some((first, rest)) => {
                    cond(first, name, out)?;
                    for c in rest {
                        cond(c, name, out)?;
                        out.op(op);
                    }
                }
            }
        }
    }
    Ok(())
}

/// A guard of a launch: a control word (a condition's flag, a loop's) that holds, or (`negated`) does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    pub slot: u32,
    pub negated: bool,
}

/// Code that pushes 1 where every guard of `chain` holds, else 0.
pub fn chain(chain: &[Guard], out: &mut Code) {
    out.konst(1);
    for g in chain {
        // The flag as 0 or 1: `NOT` is the negated guard, `NOT NOT` the guard.
        out.load(g.slot);
        out.op(NOT);
        if !g.negated {
            out.op(NOT);
        }
        out.op(AND);
    }
}

// --- A kernel's grid as the device makes it: its `GRID groups` row, over the knowns of its launch.

/// The names a launch of `k` knows: the scalars it is passed, then each tuneable not passed at its default, and each
/// solved name its row gives (`SOLVE`), as the rows order them.
pub fn knowns(k: &'static rerail_ukl_rows::Declared, scalars: &[(&'static str, i64)]) -> Vec<(&'static str, i64)> {
    let mut known: Vec<(&'static str, i64)> = scalars.to_vec();
    // A row may name one after it: turns until nothing more is learned.
    for _ in 0..k.rows.len() + 1 {
        let mut learned = false;
        for r in k.rows.iter().filter(|r| matches!(r.access, "TUNE" | "SOLVE")) {
            if known.iter().any(|(n, _)| *n == r.name) {
                continue;
            }
            let look = |n: &str| known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
            if let Ok(v) = RowExpr::parse(r.bounds).and_then(|e| e.eval(&look))
                && let [v] = v[..]
            {
                known.push((r.name, v));
                learned = true;
            }
        }
        if !learned {
            break;
        }
    }
    known
}

/// An expression of a row's (`[ceilDiv(n, threads), 1]`): numbers, names, `+ - * /`, calls of `ceilDiv`, `min`,
/// `max`, and a list at the top.
#[derive(Clone, Debug, PartialEq)]
pub enum RowExpr {
    Int(i64),
    Name(String),
    Bin(char, Box<RowExpr>, Box<RowExpr>),
    Call(String, Vec<RowExpr>),
    List(Vec<RowExpr>),
}

impl RowExpr {
    pub fn parse(src: &str) -> Result<RowExpr, String> {
        let toks: Vec<char> = src.chars().filter(|c| !c.is_whitespace()).collect();
        let mut p = RowParser { s: &toks, i: 0, src };
        let e = p.expr()?;
        if p.i != toks.len() {
            return Err(format!("{src}: unexpected {:?}", toks[p.i]));
        }
        Ok(e)
    }

    /// Its value, each name's from `known`.
    pub fn eval(&self, known: &dyn Fn(&str) -> Option<i64>) -> Result<Vec<i64>, String> {
        match self {
            RowExpr::List(es) => es.iter().map(|e| e.eval1(known)).collect(),
            e => Ok(vec![e.eval1(known)?]),
        }
    }

    fn eval1(&self, known: &dyn Fn(&str) -> Option<i64>) -> Result<i64, String> {
        Ok(match self {
            RowExpr::Int(i) => *i,
            RowExpr::Name(n) => known(n).ok_or_else(|| format!("{n} is not known"))?,
            RowExpr::Bin(op, a, b) => {
                let (a, b) = (a.eval1(known)?, b.eval1(known)?);
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    _ if b == 0 => return Err("a quotient by 0".into()),
                    _ => a / b,
                }
            }
            RowExpr::Call(f, args) => {
                let v = args.iter().map(|a| a.eval1(known)).collect::<Result<Vec<_>, _>>()?;
                match (f.as_str(), &v[..]) {
                    ("ceilDiv", [a, b]) if *b != 0 => (a + b - 1) / b,
                    ("min", [a, b]) => *a.min(b),
                    ("max", [a, b]) => *a.max(b),
                    _ => return Err(format!("{f} of {} values", v.len())),
                }
            }
            RowExpr::List(_) => return Err("a list inside an expression".into()),
        })
    }

    /// Code that pushes each value of the list (or the one value), each name as `name` says.
    pub fn code(&self, name: &dyn Fn(&str) -> Result<Value, String>) -> Result<Vec<Code>, String> {
        match self {
            RowExpr::List(es) => es.iter().map(|e| e.code1(name)).collect(),
            e => Ok(vec![e.code1(name)?]),
        }
    }

    fn code1(&self, name: &dyn Fn(&str) -> Result<Value, String>) -> Result<Code, String> {
        let mut out = Code::default();
        self.emit(name, &mut out)?;
        Ok(out)
    }

    fn emit(&self, name: &dyn Fn(&str) -> Result<Value, String>, out: &mut Code) -> Result<(), String> {
        match self {
            RowExpr::Int(i) => out.konst(word(*i, "a row's number")?),
            RowExpr::Name(n) => match name(n)? {
                Value::Slot(s) => out.load(s),
                Value::Host(v) => out.konst(word(v, n)?),
            },
            RowExpr::Bin(op, a, b) => {
                a.emit(name, out)?;
                b.emit(name, out)?;
                out.op(match op {
                    '+' => ADD,
                    '-' => SUB,
                    '*' => MUL,
                    _ => DIV,
                });
            }
            RowExpr::Call(f, args) => {
                let op = match (f.as_str(), args.len()) {
                    ("ceilDiv", 2) => CEILDIV,
                    ("min", 2) => MIN,
                    ("max", 2) => MAX,
                    _ => return Err(format!("{f} of {} values is not the gate's", args.len())),
                };
                for a in args {
                    a.emit(name, out)?;
                }
                out.op(op);
            }
            RowExpr::List(_) => return Err("a list inside an expression".into()),
        }
        Ok(())
    }
}

struct RowParser<'a> {
    s: &'a [char],
    i: usize,
    src: &'a str,
}

impl RowParser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: char) -> Result<(), String> {
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("{}: {c} expected at {}", self.src, self.i))
        }
    }
    fn expr(&mut self) -> Result<RowExpr, String> {
        if self.peek() == Some('[') {
            self.i += 1;
            let mut es = vec![self.sum()?];
            while self.peek() == Some(',') {
                self.i += 1;
                es.push(self.sum()?);
            }
            self.eat(']')?;
            return Ok(RowExpr::List(es));
        }
        self.sum()
    }
    fn sum(&mut self) -> Result<RowExpr, String> {
        let mut a = self.product()?;
        while let Some(op @ ('+' | '-')) = self.peek() {
            self.i += 1;
            a = RowExpr::Bin(op, Box::new(a), Box::new(self.product()?));
        }
        Ok(a)
    }
    fn product(&mut self) -> Result<RowExpr, String> {
        let mut a = self.atom()?;
        while let Some(op @ ('*' | '/')) = self.peek() {
            self.i += 1;
            a = RowExpr::Bin(op, Box::new(a), Box::new(self.atom()?));
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<RowExpr, String> {
        match self.peek() {
            Some('(') => {
                self.i += 1;
                let e = self.sum()?;
                self.eat(')')?;
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() => {
                let s = self.i;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.i += 1;
                }
                Ok(RowExpr::Int(self.s[s..self.i].iter().collect::<String>().parse().map_err(|e| format!("{}: {e}", self.src))?))
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                let s = self.i;
                while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                    self.i += 1;
                }
                let name: String = self.s[s..self.i].iter().collect();
                if self.peek() == Some('(') {
                    self.i += 1;
                    let mut args = vec![self.sum()?];
                    while self.peek() == Some(',') {
                        self.i += 1;
                        args.push(self.sum()?);
                    }
                    self.eat(')')?;
                    return Ok(RowExpr::Call(name, args));
                }
                Ok(RowExpr::Name(name))
            }
            c => Err(format!("{}: unexpected {c:?} at {}", self.src, self.i)),
        }
    }
}

/// A kernel's groups (its `GRID groups` row), or none.
pub fn groups_row(k: &rerail_ukl_rows::Declared) -> Option<&'static str> {
    k.rows.iter().find(|r| r.access == "GRID" && r.name == "groups").map(|r| r.bounds)
}

/// A launch's grid made over a word: its kernel (its `GRID groups` row), its dimension's extent named in its rows, the
/// code of that extent's value on the device, and the launch's other knowns.
pub struct Over<'a> {
    pub kernel: &'a rerail_ukl_rows::Declared,
    pub extent: &'a str,
    pub value: &'a [u32],
    pub known: &'a dyn Fn(&str) -> Option<i64>,
}

/// The code that writes a gated launch's three counts at `counts`: each of its groups' dimensions where every guard
/// of `chain` holds, else 0. A dimension is `most[d]` (the groups the host planned), or, where the launch is made
/// over a word (`over`), its `GRID groups` row's value with the extent the device's and the rest of its names known,
/// at most `most[d]`. Dimensions past the row's (or `most`'s) are 1.
pub fn counts(counts: u32, chain_of: &[Guard], most: &[u64], over: Option<&Over>) -> Result<Code, String> {
    let dims: Vec<Code> = match over {
        None => most
            .iter()
            .map(|&m| {
                let mut c = Code::default();
                c.konst(word(m as i64, "a launch's groups")?);
                Ok(c)
            })
            .collect::<Result<_, String>>()?,
        Some(o) => {
            let k = o.kernel;
            let row = groups_row(k).ok_or_else(|| format!("{}: no `GRID groups` row to make its grid over {}", k.name, o.extent))?;
            let name = |n: &str| -> Result<Value, String> { (o.known)(n).map(Value::Host).ok_or_else(|| format!("{}: {n}, in its groups, is not known", k.name)) };
            let parsed = RowExpr::parse(row)?;
            let mut dims = Vec::new();
            for d in parsed_dims(&parsed) {
                let mut c = Code::default();
                emit_with(d, &name, o.extent, o.value, &mut c)?;
                dims.push(c);
            }
            dims
        }
    };
    let mut out = Code::default();
    for d in 0..3 {
        match dims.get(d) {
            Some(c) => {
                out.extend(&c.0);
                // At most what the host planned (an indirect launch's counts past it are not allowed).
                if over.is_some() {
                    out.konst(word(*most.get(d).unwrap_or(&1) as i64, "a launch's groups")?);
                    out.op(MIN);
                }
            }
            None => out.konst(1),
        }
        chain(chain_of, &mut out);
        out.op(MUL);
        out.store(counts + d as u32);
    }
    depth(&out.0)?;
    Ok(out)
}

fn parsed_dims(e: &RowExpr) -> Vec<&RowExpr> {
    match e {
        RowExpr::List(es) => es.iter().collect(),
        e => vec![e],
    }
}

/// `e`'s code, the name `extent` as `value`'s code and the others as `name` says.
fn emit_with(e: &RowExpr, name: &dyn Fn(&str) -> Result<Value, String>, extent: &str, value: &[u32], out: &mut Code) -> Result<(), String> {
    match e {
        RowExpr::Name(n) if n == extent => {
            out.extend(value);
            Ok(())
        }
        RowExpr::Bin(op, a, b) => {
            emit_with(a, name, extent, value, out)?;
            emit_with(b, name, extent, value, out)?;
            out.op(match op {
                '+' => ADD,
                '-' => SUB,
                '*' => MUL,
                _ => DIV,
            });
            Ok(())
        }
        RowExpr::Call(f, args) => {
            let op = match (f.as_str(), args.len()) {
                ("ceilDiv", 2) => CEILDIV,
                ("min", 2) => MIN,
                ("max", 2) => MAX,
                _ => return Err(format!("{f} of {} values is not the gate's", args.len())),
            };
            for a in args {
                emit_with(a, name, extent, value, out)?;
            }
            out.op(op);
            Ok(())
        }
        e => e.emit(name, out),
    }
}
