//! UglyCL (decision 0731): a program of UKL kernels and their launches, as text. A program names its buffers and
//! host scalars; each launch names a kernel, which binds its rows to the program's names by name. The checker holds a
//! program to the kernels' declared rows (`rerail_ukl_rows`): every bound row has its buffer, of its type and
//! with the access it needs, and every expression a launch evaluates has its names. The interpreted lowering
//! (`run`) walks the program and hands each launch to a `Launcher`, counting launches against the declared bound.
//!
//! ```text
//! program train_levels(levels: u32, naf: u32,
//!                      treeDepthInfo: word TreeDepthInfo,
//!                      buckets: inout W32)
//!   launches <= 7 * levels
//! {
//!   for d in 0 .. levels {
//!     getPartitionSplitsKernel
//!     if d == levels - 1 { break }
//!     clearBucketsKernel
//!   }
//! }
//! ```
//!
//! - **Parameters:** `name: u32` (or `i32`, `u64`, `i64`) is a host scalar; `name: in T`, `out T`, `inout T` is a
//!   buffer of `T`, as the kernels' rows write the type; `name: word T` is a device scalar (an `inout` buffer of one).
//! - **Statements:** a kernel's name is a launch; `for v in lo .. hi { }`; `if a OP b { }` (`==`, `!=`, `<`, `<=`,
//!   `>`, `>=`) on host scalars and loop variables only (the host reads no device data, decision 1); `break`.
//! - **Expressions:** integers, names, `+ - * /`, parentheses.

use rerail_ukl_rows::{Declared, DeclaredStruct};
use std::collections::{HashMap, HashSet};

/// A program parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub name: String,
    pub params: Vec<Param>,
    /// The bound on the launches of a run, over the host scalars.
    pub launches: Expr,
    pub body: Vec<Stmt>,
    /// The launches, by site (`Stmt::Launch`'s): each one's kernel.
    pub sites: Vec<String>,
}

/// A program's parameter.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParamKind {
    /// A host scalar of this type.
    Scalar(String),
    /// A buffer of elements of `ty`.
    Buffer { access: Access, ty: String },
}

/// How a program lets its kernels use a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    In,
    Out,
    InOut,
    /// A device scalar: one element, read and written.
    Word,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// Launch site `site` (an index into `Program::sites`).
    Launch { site: usize },
    For { var: String, lo: Expr, hi: Expr, body: Vec<Stmt> },
    If { cond: Cond, then: Vec<Stmt> },
    Break,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cond {
    pub op: String,
    pub a: Expr,
    pub b: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int(i64),
    Name(String),
    Bin(char, Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn eval(&self, env: &HashMap<String, i64>) -> Result<i64, String> {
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
}

impl Cond {
    fn holds(&self, env: &HashMap<String, i64>) -> Result<bool, String> {
        let (a, b) = (self.a.eval(env)?, self.b.eval(env)?);
        Ok(match self.op.as_str() {
            "==" => a == b,
            "!=" => a != b,
            "<" => a < b,
            "<=" => a <= b,
            ">" => a > b,
            ">=" => a >= b,
            _ => unreachable!(),
        })
    }
}

// --- The parser.

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Int(i64),
    Sym(&'static str),
}

/// A token and its line.
type Spanned = (Tok, usize);

const SYMS: [&str; 20] = ["..", "==", "!=", "<=", ">=", "<", ">", "(", ")", "{", "}", "[", "]", ":", ",", ";", "+", "-", "*", "/"];

fn lex(text: &str) -> Result<Vec<Spanned>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split("//").next().unwrap_or("");
        let b = line.as_bytes();
        let mut i = 0;
        'next: while i < b.len() {
            let c = b[i];
            if c.is_ascii_whitespace() {
                i += 1;
                continue;
            }
            if c.is_ascii_alphabetic() || c == b'_' {
                let end = i + b[i..].iter().position(|c| !(c.is_ascii_alphanumeric() || *c == b'_')).unwrap_or(b.len() - i);
                out.push((Tok::Ident(line[i..end].to_owned()), n + 1));
                i = end;
                continue;
            }
            if c.is_ascii_digit() {
                let end = i + b[i..].iter().position(|c| !c.is_ascii_digit()).unwrap_or(b.len() - i);
                out.push((Tok::Int(line[i..end].parse().map_err(|e| format!("line {}: {e}", n + 1))?), n + 1));
                i = end;
                continue;
            }
            for s in SYMS {
                if line[i..].starts_with(s) {
                    out.push((Tok::Sym(s), n + 1));
                    i += s.len();
                    continue 'next;
                }
            }
            return Err(format!("line {}: unexpected {:?}", n + 1, c as char));
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Spanned>,
    at: usize,
    sites: Vec<String>,
}

impl Parser {
    fn line(&self) -> usize {
        self.toks.get(self.at).or(self.toks.last()).map_or(0, |t| t.1)
    }
    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("line {}: {what}", self.line()))
    }
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at).map(|t| &t.0)
    }
    fn sym(&mut self, s: &str) -> Result<(), String> {
        match self.peek() {
            Some(Tok::Sym(t)) if *t == s => {
                self.at += 1;
                Ok(())
            }
            _ => self.err(&format!("expected `{s}`")),
        }
    }
    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(t)) if *t == s)
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Tok::Ident(t)) => {
                let t = t.clone();
                self.at += 1;
                Ok(t)
            }
            _ => self.err("expected a name"),
        }
    }
    fn keyword(&mut self, k: &str) -> Result<(), String> {
        match self.peek() {
            Some(Tok::Ident(t)) if t == k => {
                self.at += 1;
                Ok(())
            }
            _ => self.err(&format!("expected `{k}`")),
        }
    }

    fn program(&mut self) -> Result<Program, String> {
        self.keyword("program")?;
        let name = self.ident()?;
        self.sym("(")?;
        let mut params = Vec::new();
        while !self.is_sym(")") {
            let pname = self.ident()?;
            self.sym(":")?;
            let first = self.ident()?;
            let kind = match first.as_str() {
                "in" | "out" | "inout" | "word" => {
                    let access = match first.as_str() {
                        "in" => Access::In,
                        "out" => Access::Out,
                        "inout" => Access::InOut,
                        _ => Access::Word,
                    };
                    ParamKind::Buffer { access, ty: self.ident()? }
                }
                "u32" | "i32" | "u64" | "i64" => ParamKind::Scalar(first),
                t => return self.err(&format!("{pname}: `{t}` is not a scalar type or in, out, inout, word")),
            };
            params.push(Param { name: pname, kind });
            if !self.is_sym(")") {
                self.sym(",")?;
            }
        }
        self.sym(")")?;
        self.keyword("launches")?;
        self.sym("<=")?;
        let launches = self.expr()?;
        let body = self.block()?;
        if self.at < self.toks.len() {
            return self.err("text after the program");
        }
        Ok(Program { name, params, launches, body, sites: std::mem::take(&mut self.sites) })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.sym("{")?;
        let mut out = Vec::new();
        while !self.is_sym("}") {
            if self.peek().is_none() {
                return self.err("a block without its `}`");
            }
            out.push(self.stmt()?);
            if self.is_sym(";") {
                self.at += 1;
            }
        }
        self.sym("}")?;
        Ok(out)
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        let word = self.ident()?;
        Ok(match word.as_str() {
            "for" => {
                let var = self.ident()?;
                self.keyword("in")?;
                let lo = self.expr()?;
                self.sym("..")?;
                let hi = self.expr()?;
                Stmt::For { var, lo, hi, body: self.block()? }
            }
            "if" => {
                let a = self.expr()?;
                let op = match self.peek() {
                    Some(Tok::Sym(s @ ("==" | "!=" | "<" | "<=" | ">" | ">="))) => s.to_string(),
                    _ => return self.err("expected a comparison"),
                };
                self.at += 1;
                let b = self.expr()?;
                Stmt::If { cond: Cond { op, a, b }, then: self.block()? }
            }
            "break" => Stmt::Break,
            kernel => {
                self.sites.push(kernel.to_owned());
                Stmt::Launch { site: self.sites.len() - 1 }
            }
        })
    }

    fn expr(&mut self) -> Result<Expr, String> {
        let mut e = self.term()?;
        while let Some(Tok::Sym(op @ ("+" | "-"))) = self.peek() {
            let op = op.chars().next().unwrap();
            self.at += 1;
            e = Expr::Bin(op, Box::new(e), Box::new(self.term()?));
        }
        Ok(e)
    }

    fn term(&mut self) -> Result<Expr, String> {
        let mut e = self.atom()?;
        while let Some(Tok::Sym(op @ ("*" | "/"))) = self.peek() {
            let op = op.chars().next().unwrap();
            self.at += 1;
            e = Expr::Bin(op, Box::new(e), Box::new(self.atom()?));
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Expr, String> {
        match self.peek().cloned() {
            Some(Tok::Int(i)) => {
                self.at += 1;
                Ok(Expr::Int(i))
            }
            Some(Tok::Ident(n)) => {
                self.at += 1;
                Ok(Expr::Name(n))
            }
            Some(Tok::Sym("(")) => {
                self.at += 1;
                let e = self.expr()?;
                self.sym(")")?;
                Ok(e)
            }
            _ => self.err("expected an expression"),
        }
    }
}

/// `text` parsed.
pub fn parse(text: &str) -> Result<Program, String> {
    Parser { toks: lex(text)?, at: 0, sites: Vec::new() }.program()
}

// --- The checker.

/// Whether a row of this kind binds a program's buffer, and if it does, whether the kernel may write it.
pub fn binds(access: &str) -> Option<bool> {
    match access {
        "ROBUFFER" | "CONSTBUFFER" => Some(false),
        "RWBUFFER" | "WOBUFFER" | "OUTBUF" | "ROOM" | "WORD" | "SCRATCH" => Some(true),
        _ => None,
    }
}

/// The names in a row's expression text (a bound, a grid, a default): identifiers not followed by `(` (a call, such
/// as `ceilDiv`).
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

/// `program` held to the kernels' declarations: every difference, or none.
pub fn check(program: &Program, kernels: &[Declared], structs: &[DeclaredStruct]) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    let mut seen = HashSet::new();
    for p in &program.params {
        if !seen.insert(p.name.as_str()) {
            errs.push(format!("{}: {} is a parameter twice", program.name, p.name));
        }
    }
    let scalars: HashSet<&str> = program.params.iter().filter(|p| matches!(p.kind, ParamKind::Scalar(_))).map(|p| p.name.as_str()).collect();
    let buffers: HashMap<&str, (Access, &str)> = program
        .params
        .iter()
        .filter_map(|p| match &p.kind {
            ParamKind::Buffer { access, ty } => Some((p.name.as_str(), (*access, ty.as_str()))),
            _ => None,
        })
        .collect();
    let mut names = Vec::new();
    program.launches.names(&mut names);
    for n in names {
        if !scalars.contains(n) {
            errs.push(format!("{}: the launch bound names {n}, which is not a host scalar", program.name));
        }
    }
    check_body(program, &program.body, &scalars, &buffers, &mut Vec::new(), kernels, structs, &mut errs);
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

#[allow(clippy::too_many_arguments)]
fn check_body<'a>(
    program: &'a Program,
    body: &'a [Stmt],
    scalars: &HashSet<&'a str>,
    buffers: &HashMap<&str, (Access, &str)>,
    vars: &mut Vec<&'a str>,
    kernels: &[Declared],
    structs: &[DeclaredStruct],
    errs: &mut Vec<String>,
) {
    let host = |n: &str, vars: &[&str]| scalars.contains(n) || vars.contains(&n);
    for s in body {
        match s {
            Stmt::For { var, lo, hi, body } => {
                let mut names = Vec::new();
                lo.names(&mut names);
                hi.names(&mut names);
                for n in names {
                    if !host(n, vars) {
                        errs.push(format!("{}: loop {var}'s range names {n}, which is not a host scalar", program.name));
                    }
                }
                vars.push(var);
                check_body(program, body, scalars, buffers, vars, kernels, structs, errs);
                vars.pop();
            }
            Stmt::If { cond, then } => {
                let mut names = Vec::new();
                cond.a.names(&mut names);
                cond.b.names(&mut names);
                for n in names {
                    if !host(n, vars) {
                        errs.push(format!("{}: a condition names {n}: a condition reads host scalars only", program.name));
                    }
                }
                check_body(program, then, scalars, buffers, vars, kernels, structs, errs);
            }
            Stmt::Break => {}
            Stmt::Launch { site } => {
                let kname = &program.sites[*site];
                let Some(k) = kernels.iter().find(|k| k.name == kname) else {
                    errs.push(format!("{}: no kernel {kname} is declared", program.name));
                    continue;
                };
                check_launch(program, k, scalars, buffers, vars, structs, errs);
            }
        }
    }
}

fn check_launch(
    program: &Program,
    k: &Declared,
    scalars: &HashSet<&str>,
    buffers: &HashMap<&str, (Access, &str)>,
    vars: &[&str],
    structs: &[DeclaredStruct],
    errs: &mut Vec<String>,
) {
    let at = |e: String| format!("{}: {}: {e}", program.name, k.name);
    // What the launch knows: the host scalars and loop variables, the kernel's tuneables, and what its solver learns.
    let mut known: HashSet<&str> = scalars.iter().copied().chain(vars.iter().copied()).collect();
    for r in k.rows.iter().filter(|r| r.access == "TUNE") {
        known.insert(r.name);
    }
    loop {
        let before = known.len();
        for r in k.rows.iter().filter(|r| r.access == "SOLVE") {
            let rhs = expr_names(r.bounds);
            if rhs.iter().all(|n| known.contains(n)) {
                known.insert(r.name);
            } else if known.contains(r.name) && rhs.len() == 1 {
                known.insert(rhs[0]);
            }
        }
        if known.len() == before {
            break;
        }
    }
    for r in k.rows {
        if let Some(writes) = binds(r.access) {
            match buffers.get(r.name) {
                None => errs.push(at(format!("its row {} is no buffer of the program", r.name))),
                Some((access, ty)) => {
                    if *ty != r.ty {
                        errs.push(at(format!("{} is {ty} in the program, {} in the kernel", r.name, r.ty)));
                    }
                    if writes && *access == Access::In {
                        errs.push(at(format!("it writes {} ({}), which the program has as `in`", r.name, r.access)));
                    }
                    if r.access == "WORD" && *access != Access::Word {
                        errs.push(at(format!("{} is a word in the kernel, not in the program", r.name)));
                    }
                }
            }
            continue;
        }
        let needed: Vec<&str> = match r.access {
            "DOMAIN" | "GRID" | "TUNE" | "RWLOCAL" | "LOCAL" => expr_names(r.bounds),
            "SOLVE" => continue,
            "LITERAL" | "TUNEABLE" => vec![r.name],
            "ARGS" => match structs.iter().find(|s| s.name == r.ty) {
                Some(s) => s.fields.to_vec(),
                None => {
                    errs.push(at(format!("its structure {} is not declared", r.ty)));
                    continue;
                }
            },
            _ => continue,
        };
        for n in needed {
            if !known.contains(n) {
                errs.push(at(format!("its {} row {} needs {n}, which the launch does not know", r.access, r.name)));
            }
        }
    }
}

// --- The interpreted lowering.

/// What runs a program's launches: the grid runtime binds each launch's rows from the program's buffers, which it
/// holds, and from the host scalars it is given.
pub trait Launcher {
    /// Launches `kernel` at `site`, the host scalars and loop variables as they are.
    fn launch(&mut self, site: usize, kernel: &str, scalars: &HashMap<String, i64>) -> Result<(), String>;
}

/// A run's account: the launches it made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub launches: u64,
}

enum Flow {
    Next,
    Break,
}

/// `program` run with these host scalars: each launch handed to `launcher`, a run past the program's launch bound an
/// error.
pub fn run(program: &Program, scalars: &[(&str, i64)], launcher: &mut dyn Launcher) -> Result<Report, String> {
    let mut env: HashMap<String, i64> = HashMap::new();
    for p in &program.params {
        if matches!(p.kind, ParamKind::Scalar(_)) {
            let v = scalars.iter().find(|(n, _)| *n == p.name).ok_or_else(|| format!("{}: no value for {}", program.name, p.name))?.1;
            env.insert(p.name.clone(), v);
        }
    }
    let bound = program.launches.eval(&env).map_err(|e| format!("{}: its launch bound: {e}", program.name))?;
    let mut report = Report::default();
    walk(program, &program.body, &mut env, launcher, bound, &mut report)?;
    Ok(report)
}

fn walk(program: &Program, body: &[Stmt], env: &mut HashMap<String, i64>, launcher: &mut dyn Launcher, bound: i64, report: &mut Report) -> Result<Flow, String> {
    for s in body {
        match s {
            Stmt::Launch { site } => {
                report.launches += 1;
                if report.launches as i64 > bound {
                    return Err(format!("{}: launch {} past the program's bound of {bound}", program.name, report.launches));
                }
                launcher.launch(*site, &program.sites[*site], env).map_err(|e| format!("{}: {}: {e}", program.name, program.sites[*site]))?;
            }
            Stmt::For { var, lo, hi, body } => {
                let (lo, hi) = (lo.eval(env)?, hi.eval(env)?);
                let outer = env.get(var).copied();
                for i in lo..hi {
                    env.insert(var.clone(), i);
                    if let Flow::Break = walk(program, body, env, launcher, bound, report)? {
                        break;
                    }
                }
                match outer {
                    Some(v) => env.insert(var.clone(), v),
                    None => env.remove(var),
                };
            }
            Stmt::If { cond, then } => {
                if cond.holds(env)? && let Flow::Break = walk(program, then, env, launcher, bound, report)? {
                    return Ok(Flow::Break);
                }
            }
            Stmt::Break => return Ok(Flow::Break),
        }
    }
    Ok(Flow::Next)
}

#[cfg(test)]
mod tests;
