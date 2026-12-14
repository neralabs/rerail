//! Tier 2's step as a table: what `run_step` does from each place with each record, read off `run_step` itself.
//!
//! `run_step` (the loop a record at a time) is run here, on its own text, from every place over a record of every
//! class followed by a record of every class (a step reads its record and, for an empty pair, the next one). What it
//! does is one entry of the table: the place it reaches (or that it returns from its level, refuses, or ends the
//! file), the level it opens, its nodes in order, and the tests it makes of what a step cannot see (the file's last
//! record, its levels' bound, the file's end), which the table's reader makes.
//!
//! A device walks a run of records from every place at once by the table: each place's entry by its record's class
//! and the next one's, with no branch on the place (decision 0726's Part 1, the lanes). A level's return place is the
//! text's (its enclosing bracket's kind), the same for every place, so the table says only that the step returns.

use crate::bitlex_lex_rust::ukl::{E, parse};
use std::collections::{BTreeSet, HashMap};

/// An entry, one word: its next place (6 bits; `POP`: the step closed its level and returns to the place its enclosing
/// level's kind returns to; `DEAD`, `END` past the places), its tests (4 bits from bit 6), the file's last record's
/// class its test wants (6 bits from bit 10), its nodes' ops (4 bits each, from bit 16, the first lowest). Whether a
/// step opens a level is the text's (its record an opener, not of an empty pair), not the table's.
#[allow(dead_code)]
pub const NEXT_BITS: u32 = 6;
pub const POP: u32 = 63;
/// The ops: a node started at the record (a child of the level), at the record before (an empty pair's leaf), a level
/// opened at the record (a child, then a level deeper), a level closed, the record's token (its nodes, if any).
pub const OP_CHILD: u32 = 1;
pub const OP_CHILD_PREV: u32 = 2;
pub const OP_OPEN: u32 = 3;
pub const OP_CLOSE: u32 = 4;
pub const OP_TOKEN: u32 = 5;
/// The tests, each refusing the step where it fails: the levels' bound before its open, a level to close (the depth
/// above 0), the record the file's last, the file's last record of a class.
pub const CHECK_DEPTH_MAX: u32 = 1;
pub const CHECK_DEPTH_POS: u32 = 2;
pub const CHECK_END: u32 = 4;
pub const CHECK_LAST: u32 = 8;

/// The table: each byte's class (the bytes the step tests, each its own; the rest one class, the last) and the
/// entries, a word each, `places` rows of `classes * classes` (the record's class, then the next one's); each entry's
/// ops' arguments (`args`, two words: 16 bits an op, the first lowest) and what it leaves the last token's end (`e`);
/// each place's step at the file's end, past its last record (`end`, `end_args`); the token ops' node numbers (`tok`)
/// and a token's content's (`child`).
///
/// An op's argument: a node's number (`OP_CHILD`, `OP_CHILD_PREV`, `OP_OPEN`); a close's end (`END_*`); a token's
/// numbers' place in `tok` (`OP_TOKEN`: its node's number `tok[arg + kind]`, `kind` the token pass's).
pub struct Table {
    pub class: [u8; 256],
    pub classes: usize,
    pub places: usize,
    pub words: Vec<u32>,
    pub args: Vec<u32>,
    pub e: Vec<u8>,
    pub end: Vec<u32>,
    pub end_args: Vec<u32>,
    pub tok: Vec<u32>,
    pub child: u32,
}

/// A close's end: the last token's end at the step's entry, the record's token's end, the record's byte past it (a
/// closer's), the file's end.
pub const END_E: u32 = 0;
pub const END_TOKEN: u32 = 1;
pub const END_RECORD: u32 = 2;
pub const END_FILE: u32 = 3;
/// What a step leaves the last token's end: as it was, the record's token's end, the record's byte past it.
pub const E_KEEP: u8 = 0;
pub const E_TOKEN: u8 = 1;
pub const E_RECORD: u8 = 2;

#[derive(Debug)]
enum S {
    Loop(String, Vec<S>),
    If(E, Vec<S>, Vec<S>),
    Match(E, Vec<(Vec<Option<i64>>, Vec<S>)>),
    /// A token's walk, with its node numbers (the caller's, as each place gives them).
    Token(Vec<u32>),
    Line(String),
}

fn num(s: &str) -> Option<i64> {
    let s = s.replace('_', "");
    let s = s.trim_end_matches("usize").trim_end_matches("u32").trim_end_matches("u8").trim_end_matches("u64");
    match s.strip_prefix("0x") {
        Some(h) => i64::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

struct P<'a> {
    l: Vec<&'a str>,
    k: usize,
}

impl P<'_> {
    fn err<X>(&self, w: &str) -> Result<X, String> {
        Err(format!("tier 2's table: {w}, at `{}`", self.l.get(self.k).copied().unwrap_or("the end")))
    }
    /// Statements to the line that closes their block (left for the caller).
    fn block(&mut self) -> Result<Vec<S>, String> {
        let mut out = Vec::new();
        while self.k < self.l.len() {
            let t = self.l[self.k].trim();
            if t.starts_with('}') {
                return Ok(out);
            }
            if t.is_empty() || t.starts_with("//") {
                self.k += 1;
                continue;
            }
            self.k += 1;
            if let Some(lab) = t.strip_suffix(": loop {") {
                let b = self.block()?;
                self.k += 1;
                out.push(S::Loop(lab.to_string(), b));
            } else if let Some(c) = t.strip_prefix("if ").and_then(|c| c.strip_suffix(" {")) {
                let then = self.block()?;
                let close = self.l[self.k].trim();
                self.k += 1;
                let els = if close == "} else {" {
                    let b = self.block()?;
                    self.k += 1;
                    b
                } else {
                    Vec::new()
                };
                out.push(S::If(parse(c)?, then, els));
            } else if t.starts_with("e = match unsafe {") {
                // A token's walk: its record taken whole (the token pass's answer), its refusal the step's; its node
                // numbers the call's last argument.
                let codes = t.rsplit_once(", [").and_then(|(_, r)| r.split_once(']')).map(|(c, _)| c).ok_or_else(|| format!("tier 2's table: a token's numbers, at `{t}`"))?;
                let codes: Vec<u32> = codes.split(", ").map(|c| c.trim().parse::<u32>().map_err(|_| format!("tier 2's table: a token's number `{c}`"))).collect::<Result<_, _>>()?;
                while self.k < self.l.len() && self.l[self.k].trim() != "};" {
                    self.k += 1;
                }
                self.k += 1;
                out.push(S::Token(codes));
            } else if let Some(x) = t.strip_prefix("match ").and_then(|c| c.strip_suffix(" {")) {
                let x = parse(x)?;
                let mut arms = Vec::new();
                loop {
                    let a = self.l.get(self.k).map(|a| a.trim()).unwrap_or("");
                    if a.starts_with('}') {
                        self.k += 1;
                        break;
                    }
                    if a.is_empty() || a.starts_with("//") {
                        self.k += 1;
                        continue;
                    }
                    let Some((pats, body)) = a.split_once(" => ") else { return self.err("an arm") };
                    let pats: Vec<Option<i64>> = pats.split(" | ").map(|p| if p == "_" { Ok(None) } else { num(p).map(Some).ok_or(()) }).collect::<Result<_, _>>().or_else(|_| self.err("an arm's pattern"))?;
                    self.k += 1;
                    let b = if body == "{" {
                        let b = self.block()?;
                        self.k += 1;
                        b
                    } else if body == "{}" {
                        Vec::new()
                    } else if let Some(lab) = body.strip_suffix(": loop {") {
                        let b = self.block()?;
                        self.k += 1;
                        vec![S::Loop(lab.to_string(), b)]
                    } else {
                        vec![S::Line(body.trim_end_matches(',').to_string())]
                    };
                    arms.push((pats, b));
                }
                out.push(S::Match(x, arms));
            } else {
                out.push(S::Line(t.trim_end_matches(';').to_string()));
            }
        }
        Ok(out)
    }
}

/// A value as the step's run here holds it: a number, or what a step cannot know (relative to its entry).
#[derive(Clone, Copy, Debug, PartialEq)]
enum V {
    N(i64),
    /// The depth, by its change in the step.
    Depth(i64),
    /// The levels' bound, the records' count, the file's last record's first byte.
    Max,
    Count,
    Last,
    /// Record `k`'s start (`k` relative to the step's record).
    Start(i64),
    /// The last token's end at the step's entry, the record's token's end, the record's byte past it, the file's end.
    EIn,
    TokEnd,
    End0,
    Len,
    Any,
}

#[derive(Clone, Debug, PartialEq)]
enum Flow {
    Next,
    Continue(String),
    At,
    Read,
    Ok,
    Err,
}

#[derive(Clone)]
struct St {
    i: i64,
    st: i64,
    depth: i64,
    ret: HashMap<i64, i64>,
    vars: HashMap<String, V>,
    ops: Vec<u32>,
    /// Each op's argument (its node's number, its close's end, its token's numbers).
    args: Vec<Arg>,
    checks: u32,
    last_class: u32,
    push: Option<u32>,
    steps: u32,
}

#[derive(Clone, Debug)]
enum Arg {
    Code(u32),
    End(u32),
    Token(Vec<u32>),
}

struct Run<'a> {
    /// The record's byte and the next one's (record 1 the step's; record 0 the one before, of no class tested).
    bytes: [u8; 3],
    cont: &'a [u8],
    class: &'a [u8; 256],
    /// The step at the file's end: its record past the last (the records' count), never read.
    at_end: bool,
}

impl Run<'_> {
    fn val(&self, s: &St, e: &E) -> Result<V, String> {
        Ok(match e {
            E::Num(n) => V::N(num(n).ok_or(format!("tier 2's table: `{n}`"))?),
            E::Id(n) => match n.as_str() {
                "i" => V::N(s.i),
                "st" => V::N(s.st),
                "depth" => V::Depth(s.depth),
                "low" => V::Depth(0),
                "stop" => V::N(2),
                "DEPTH" => V::Max,
                "count" if self.at_end => V::N(1),
                "count" => V::Count,
                "len" => V::Len,
                _ => s.vars.get(n).copied().unwrap_or(V::Any),
            },
            E::Cast(x, _) => self.val(s, x)?,
            E::Bin(op, a, b) => {
                let (a, b) = (self.val(s, a)?, self.val(s, b)?);
                match (op, a, b) {
                    (&"+", V::N(x), V::N(y)) => V::N(x + y),
                    (&"-", V::N(x), V::N(y)) => V::N(x - y),
                    (&"-", V::Count, V::N(1)) => V::Count,
                    (&"+", V::Start(0), V::N(1)) => V::End0,
                    _ => V::Any,
                }
            }
            E::Index(a, k) => match (&**a, self.val(s, k)?) {
                (E::Id(n), V::N(k)) if n == "starts" => V::Start(k - 1),
                (E::Id(n), V::Count) if n == "starts" => V::Last,
                (E::Id(n), V::Last) if n == "src" => V::Last,
                (E::Id(n), V::Depth(d)) if n == "ret" => V::N(*s.ret.get(&d).ok_or("tier 2's table: a level's return place read below the step's levels")?),
                _ => V::Any,
            },
            E::Call(f, args) => match (&**f, args.as_slice()) {
                (E::Id(n), [_, _, k]) if n == "peek" => match self.val(s, k)? {
                    V::N(k) if self.at_end && k >= 1 => return Err("tier 2's table: a record past the file's end read".into()),
                    V::N(k) => V::N(self.bytes.get(k as usize).copied().unwrap_or(0) as i64),
                    _ => return Err("tier 2's table: a record read by no number".into()),
                },
                (E::Id(n), [_, _, k]) if n == "at" => match self.val(s, k)? {
                    V::N(k) => V::Start(k - 1),
                    _ => V::Any,
                },
                _ => V::Any,
            },
            _ => V::Any,
        })
    }

    /// A test's value: known, or a test the table's reader makes (its check), true where it refuses.
    fn test(&self, s: &mut St, e: &E) -> Result<Option<bool>, String> {
        let check = |c: u32, refuses: bool, op: &str| -> Option<(u32, bool)> { Some((c, if op == "==" { refuses } else { !refuses })) };
        if let E::Bin(op, a, b) = e {
            if *op == "||" || *op == "&&" {
                let a = self.test(s, a)?;
                return Ok(match (*op, a) {
                    ("||", Some(true)) => Some(true),
                    ("&&", Some(false)) => Some(false),
                    ("||", Some(false)) | ("&&", Some(true)) => self.test(s, b)?,
                    _ => return Err("tier 2's table: a test of what the step cannot know, joined".into()),
                });
            }
            let (x, y) = (self.val(s, a)?, self.val(s, b)?);
            let known = |x: i64, y: i64| match *op {
                "==" => x == y,
                "!=" => x != y,
                "<" => x < y,
                ">" => x > y,
                "<=" => x <= y,
                ">=" => x >= y,
                _ => false,
            };
            let c = match (x, y) {
                (V::N(x), V::N(y)) => return Ok(Some(known(x, y))),
                (V::Depth(x), V::Depth(y)) => return Ok(Some(known(x, y))),
                (V::Depth(0), V::Max) => check(CHECK_DEPTH_MAX, true, op),
                (V::Depth(0), V::N(0)) => check(CHECK_DEPTH_POS, true, op),
                // The step's record is the file's (before its count); the one after it the file's end, or not.
                (V::N(x), V::Count) if x <= 1 => return Ok(Some(known(0, 1))),
                (V::N(2), V::Count) => check(CHECK_END, false, op),
                (V::Last, V::N(b)) => {
                    s.last_class = self.class[b as usize] as u32;
                    check(CHECK_LAST, false, op)
                }
                _ => None,
            };
            let Some((c, refuses_when_true)) = c else { return Err(format!("tier 2's table: a test it does not take ({x:?} {op} {y:?})")) };
            // Assumed passed: the branch that refuses is the table's reader's.
            s.checks |= c;
            return Ok(Some(!refuses_when_true));
        }
        match self.val(s, e)? {
            V::N(x) => Ok(Some(x != 0)),
            _ => Err("tier 2's table: a test it does not take".into()),
        }
    }

    fn block(&self, s: &mut St, b: &[S]) -> Result<Flow, String> {
        for x in b {
            s.steps += 1;
            if s.steps > 10_000 {
                return Err("tier 2's table: a step that does not end".into());
            }
            let f = self.stmt(s, x)?;
            if f != Flow::Next {
                return Ok(f);
            }
        }
        Ok(Flow::Next)
    }

    fn stmt(&self, s: &mut St, x: &S) -> Result<Flow, String> {
        match x {
            S::Loop(lab, b) => loop {
                match self.block(s, b)? {
                    Flow::Continue(l) if &l == lab => continue,
                    Flow::Next => continue,
                    f => return Ok(f),
                }
            },
            S::If(c, then, els) => {
                let refuses = matches!(c, E::Bin(..)) && {
                    let mut probe = s.clone();
                    probe.checks = 0;
                    self.test(&mut probe, c)?;
                    probe.checks != 0
                };
                let v = self.test(s, c)?.ok_or("tier 2's table: a test")?;
                if refuses {
                    // A test the reader makes: the branch it takes where the test fails must refuse.
                    let mut probe = s.clone();
                    let other = if v { els } else { then };
                    if self.block(&mut probe, other)? != Flow::Err {
                        return Err("tier 2's table: a test of what the step cannot know whose failing branch does not refuse".into());
                    }
                }
                self.block(s, if v { then } else { els })
            }
            S::Match(e, arms) => {
                let v = match self.val(s, e)? {
                    V::N(v) => v,
                    _ => return Err("tier 2's table: a match on what the step cannot know".into()),
                };
                for (pats, b) in arms {
                    if pats.iter().any(|p| p.is_none_or(|p| p == v)) {
                        return self.block(s, b);
                    }
                }
                Err(format!("tier 2's table: no arm takes {v}"))
            }
            S::Token(codes) => {
                if s.i != 1 || self.at_end {
                    return Err("tier 2's table: a token past the step's record".into());
                }
                s.ops.push(OP_TOKEN);
                s.args.push(Arg::Token(codes.clone()));
                s.vars.insert("e".into(), V::TokEnd);
                s.i += 1;
                Ok(Flow::Next)
            }
            S::Line(l) => self.line(s, l),
        }
    }

    fn line(&self, s: &mut St, l: &str) -> Result<Flow, String> {
        if let Some(r) = l.strip_prefix("return Stop::") {
            return Ok(if r.starts_with("At(") {
                Flow::At
            } else if r.starts_with("Read(") {
                Flow::Read
            } else if r.starts_with("Done(Ok(") {
                Flow::Ok
            } else if r.starts_with("Done(Err(") {
                Flow::Err
            } else {
                return Err(format!("tier 2's table: `{l}`"));
            });
        }
        if let Some(lab) = l.strip_prefix("continue ") {
            return Ok(Flow::Continue(lab.to_string()));
        }
        if l == "unreachable!()" {
            return Err("tier 2's table: an unreachable arm reached".into());
        }
        if let Some((lhs, rhs)) = l.split_once(" += ").or_else(|| l.split_once(" -= ")) {
            let d = num(rhs).ok_or(format!("tier 2's table: `{l}`"))? * if l.contains(" -= ") { -1 } else { 1 };
            match lhs {
                "i" => s.i += d,
                "depth" => s.depth += d,
                _ => return Err(format!("tier 2's table: `{l}`")),
            }
            return Ok(Flow::Next);
        }
        if let Some((lhs, rhs)) = l.split_once(" = ") {
            let lhs = lhs.trim_start_matches("let ").trim_start_matches("mut ");
            let v = self.val(s, &parse(rhs)?)?;
            match lhs {
                "st" => match v {
                    V::N(v) => s.st = v,
                    _ => return Err(format!("tier 2's table: `{l}`")),
                },
                "ret[depth]" => {
                    let V::N(v) = v else { return Err(format!("tier 2's table: `{l}`")) };
                    let kind = self.cont.iter().position(|&c| c as i64 == v).ok_or(format!("tier 2's table: a return place of no kind, `{l}`"))?;
                    if s.push.replace(kind as u32).is_some() || s.depth != 0 {
                        return Err("tier 2's table: a step that opens two levels".into());
                    }
                    s.ret.insert(s.depth, v);
                }
                n if !n.contains(['[', '.', '(']) => {
                    s.vars.insert(n.to_string(), v);
                }
                _ => return Err(format!("tier 2's table: `{l}`")),
            }
            return Ok(Flow::Next);
        }
        // The walk's calls of its `Out`: the nodes.
        let E::Call(f, args) = parse(l)? else { return Err(format!("tier 2's table: `{l}`")) };
        let E::Id(f) = &*f else { return Err(format!("tier 2's table: `{l}`")) };
        let start = |k: usize| -> Result<u32, String> {
            match self.val(s, &args[k])? {
                V::Start(0) => Ok(OP_CHILD),
                V::Start(-1) => Ok(OP_CHILD_PREV),
                v => Err(format!("tier 2's table: a node's start the table does not take ({v:?}), `{l}`")),
            }
        };
        let code = |k: usize| -> Result<Arg, String> {
            match self.val(s, &args[k])? {
                V::N(c) if (0..0xffff).contains(&c) => Ok(Arg::Code(c as u32)),
                v => Err(format!("tier 2's table: a node's number it does not take ({v:?}), `{l}`")),
            }
        };
        let (op, arg) = match f.as_str() {
            "open" => match start(2)? {
                OP_CHILD => (OP_OPEN, code(1)?),
                _ => return Err(format!("tier 2's table: a level opened before its record, `{l}`")),
            },
            "leaf" => {
                // An empty pair's leaf: from its opener (the record before) to past its closer (the step's record).
                if self.val(s, &args[3])? != V::End0 {
                    return Err(format!("tier 2's table: a leaf's end the table does not take, `{l}`"));
                }
                (start(2)?, code(1)?)
            }
            "close" => (
                OP_CLOSE,
                Arg::End(match self.val(s, &args[1])? {
                    V::EIn => END_E,
                    V::TokEnd => END_TOKEN,
                    V::End0 => END_RECORD,
                    V::Len => END_FILE,
                    v => return Err(format!("tier 2's table: a close's end it does not take ({v:?}), `{l}`")),
                }),
            ),
            _ => return Err(format!("tier 2's table: a call it does not take, `{l}`")),
        };
        s.ops.push(op);
        s.args.push(arg);
        Ok(Flow::Next)
    }
}

/// The table of `run_step` (its text, `step`), its places and its levels' return places by kind (`cont`).
pub fn table(step: &str, places: usize, cont: &[u8]) -> Result<Table, String> {
    let lines: Vec<&str> = step.lines().collect();
    let at = lines.iter().position(|l| l.trim() == "'run: loop {").ok_or("tier 2's table: no 'run loop")?;
    let mut p = P { l: lines.clone(), k: at };
    let body = p.block()?;
    // The bytes the step tests, each a class; the rest the last.
    let mut tested = BTreeSet::new();
    for w in step.split(|c: char| !c.is_ascii_alphanumeric()) {
        if let Some(h) = w.strip_prefix("0x")
            && let Ok(b) = u8::from_str_radix(h, 16)
        {
            tested.insert(b);
        }
    }
    let classes = tested.len() + 1;
    let mut class = [tested.len() as u8; 256];
    let mut rep = Vec::new();
    for (k, &b) in tested.iter().enumerate() {
        class[b as usize] = k as u8;
        rep.push(b);
    }
    rep.push((0u8..=255).find(|b| !tested.contains(b)).ok_or("tier 2's table: every byte tested")?);
    if places >= POP as usize - 2 || cont.len() > 255 || classes > 64 {
        return Err("tier 2's table: too many places or kinds".into());
    }
    let (dead, end) = (places as u32, places as u32 + 1);
    let mut words = Vec::with_capacity(places * classes * classes);
    let (mut args, mut es, mut tok) = (Vec::new(), Vec::new(), Vec::<u32>::new());
    // An entry's ops' arguments, two words (a token's numbers placed in `tok`, each list once).
    let pack = |a: &[Arg], tok: &mut Vec<u32>| -> [u32; 2] {
        let mut w = [0u32; 2];
        for (k, a) in a.iter().enumerate() {
            let v = match a {
                Arg::Code(c) | Arg::End(c) => *c,
                Arg::Token(codes) => match tok.windows(codes.len()).position(|x| x == codes.as_slice()) {
                    Some(at) => at as u32,
                    None => {
                        tok.extend_from_slice(codes);
                        (tok.len() - codes.len()) as u32
                    }
                },
            };
            w[k / 2] |= v << (16 * (k % 2));
        }
        w
    };
    let fresh = |place: usize| St { i: 1, st: place as i64, depth: 0, ret: HashMap::new(), vars: HashMap::from([("e".to_string(), V::EIn)]), ops: Vec::new(), args: Vec::new(), checks: 0, last_class: 0, push: None, steps: 0 };
    let e_of = |s: &St| -> Result<u8, String> {
        match s.vars.get("e") {
            Some(V::EIn) => Ok(E_KEEP),
            Some(V::TokEnd) => Ok(E_TOKEN),
            Some(V::End0) => Ok(E_RECORD),
            v => Err(format!("tier 2's table: a step leaves the last token's end {v:?}")),
        }
    };
    for place in 0..places {
        for a in 0..classes {
            for b in 0..classes {
                let run = Run { bytes: [rep[classes - 1], rep[a], rep[b]], cont, class: &class, at_end: false };
                let mut s = fresh(place);
                let f = run.block(&mut s, &body)?;
                let next = match f {
                    Flow::At if s.i == 2 => s.st as u32,
                    Flow::At => return Err(format!("tier 2's table: place {place}'s step takes {} records", s.i - 1)),
                    Flow::Read if s.depth == -1 && s.i == 2 => POP,
                    Flow::Read => return Err("tier 2's table: a step that closes two levels".into()),
                    Flow::Ok => end,
                    Flow::Err => dead,
                    f => return Err(format!("tier 2's table: a step that ends by {f:?}")),
                };
                if next == dead {
                    words.push(dead);
                    args.extend_from_slice(&[0, 0]);
                    es.push(E_KEEP);
                    continue;
                }
                if s.ops.len() > 4 {
                    return Err("tier 2's table: a step of more than four nodes' ops".into());
                }
                let ops = s.ops.iter().enumerate().fold(0u32, |w, (k, &o)| w | o << (16 + 4 * k));
                words.push(next | s.checks << 6 | s.last_class << 10 | ops);
                args.extend_from_slice(&pack(&s.args, &mut tok));
                es.push(e_of(&s)?);
            }
        }
    }
    // Each place's step at the file's end (its record the count, never read): the file's end where it closes the
    // walk, else refused.
    let (mut ends, mut end_args) = (Vec::with_capacity(places), Vec::with_capacity(2 * places));
    for place in 0..places {
        let run = Run { bytes: [rep[classes - 1], rep[classes - 1], rep[classes - 1]], cont, class: &class, at_end: true };
        let mut s = fresh(place);
        match run.block(&mut s, &body) {
            Ok(Flow::Ok) if s.ops.len() <= 4 && !s.ops.contains(&OP_TOKEN) => {
                ends.push(end | s.ops.iter().enumerate().fold(0u32, |w, (k, &o)| w | o << (16 + 4 * k)));
                end_args.extend_from_slice(&pack(&s.args, &mut tok));
            }
            _ => {
                ends.push(dead);
                end_args.extend_from_slice(&[0, 0]);
            }
        }
    }
    if tok.len() > 0xffff {
        return Err("tier 2's table: too many token numbers".into());
    }
    Ok(Table { class, classes, places, words, args, e: es, end: ends, end_args, tok, child: 0 })
}

/// The table as tier 2's Rust: `STEP_CLASS`, `STEP_CLASSES`, `STEP_TABLE` and its encoding's constants.
/// Each column's candidates (a record's class, then the next one's): the places a step on the record can go to, a bit
/// each (every place's, when they pass 31), and bit 31 when one of them closes its level (its next place its enclosing
/// level's kind's). The place before a record is one of its previous record's column's: a walk from a record need take
/// no other. And the most a column has, the closing one counted once.
pub fn reach(t: &Table) -> (Vec<u32>, usize) {
    let n = t.classes * t.classes;
    let mut out = vec![0u32; n];
    let mut most = 0;
    for (col, m) in out.iter_mut().enumerate() {
        for p in 0..t.places {
            let next = (t.words[p * n + col] & 63) as usize;
            if next == POP as usize {
                *m |= 1 << 31;
            } else if next < t.places {
                *m |= if t.places < 31 { 1 << next } else { (1 << 31) - 1 };
            }
        }
        let k = if t.places < 31 { (*m & !(1 << 31)).count_ones() as usize } else { t.places } + (*m >> 31) as usize;
        most = most.max(k.min(t.places));
    }
    (out, most)
}

/// The most frames one step opens (its ops' `OP_OPEN`s): a walk of `r` records opens at most `r` times as many, the
/// bound of the frames it keeps (Part 2a's).
pub fn opens(t: &Table) -> usize {
    t.words.iter().map(|w| (0..4).map(|k| (w >> (16 + 4 * k)) & 15).take_while(|&o| o != 0).filter(|&o| o == OP_OPEN).count()).max().unwrap_or(0).max(1)
}

/// The most frames one step closes (its ops' `OP_CLOSE`s): a walk of `r` records closes at most `r` times as many of
/// those open at its start, the bound of the frames it reads from before it (Part 2b's).
pub fn closes(t: &Table) -> usize {
    t.words.iter().map(|w| (0..4).map(|k| (w >> (16 + 4 * k)) & 15).take_while(|&o| o != 0).filter(|&o| o == OP_CLOSE).count()).max().unwrap_or(0).max(1)
}

pub fn text(t: &Table) -> String {
    let class: Vec<String> = t.class.iter().map(|c| c.to_string()).collect();
    let words: Vec<String> = t.words.iter().map(|w| format!("{w:#x}")).collect();
    let (reach, most) = reach(t);
    let reach: Vec<String> = reach.iter().map(|w| format!("{w:#x}")).collect();
    let mut out = format!(
        "/// `run_step`'s record classes: each byte the step tests its own, the rest the last.\npub static STEP_CLASS: [u8; 256] = [{}];\n\n/// The record classes' count.\npub const STEP_CLASSES: usize = {};\n\n/// `run_step` as a table (`compiler::bitlex_rust::one_loop::table`): from each place, by its record's class and the\n/// next one's, a word: its next place (`STEP_POP`: its level closed; past the places: refused, the file's end), its\n/// tests (`STEP_CHECK_*`, from bit 6), the file's last record's class they want (from bit 10), its nodes' ops (4 bits\n/// each from bit 16).\npub static STEP_TABLE: [u32; {}] = [{}];\n\n/// The table's encoding.\npub const STEP_POP: u32 = {POP};\npub const STEP_OP_CHILD: u32 = {OP_CHILD};\npub const STEP_OP_CHILD_PREV: u32 = {OP_CHILD_PREV};\npub const STEP_OP_OPEN: u32 = {OP_OPEN};\npub const STEP_OP_CLOSE: u32 = {OP_CLOSE};\npub const STEP_OP_TOKEN: u32 = {OP_TOKEN};\npub const STEP_CHECK_DEPTH_MAX: u32 = {CHECK_DEPTH_MAX};\npub const STEP_CHECK_DEPTH_POS: u32 = {CHECK_DEPTH_POS};\npub const STEP_CHECK_END: u32 = {CHECK_END};\npub const STEP_CHECK_LAST: u32 = {CHECK_LAST};\n",
        class.join(", "),
        t.classes,
        t.words.len(),
        words.join(", ")
    );
    out.push_str(&format!(
        "\n/// The place before a record is one of its previous record's column's (`compiler::bitlex_rust::one_loop::table::reach`):\n/// a bit a place, bit 31 when a step closes its level (the place its enclosing level's kind's). And the most a column has.\npub static STEP_REACH: [u32; {}] = [{}];\npub const STEP_REACH_MAX: usize = {most};\n\n/// The most frames one step opens (`compiler::bitlex_rust::one_loop::table::opens`).\npub const STEP_OPENS_MAX: usize = {};\n\n/// The most frames one step closes (`compiler::bitlex_rust::one_loop::table::closes`).\npub const STEP_CLOSES_MAX: usize = {};\n",
        t.classes * t.classes,
        reach.join(", "),
        opens(t),
        closes(t)
    ));
    let hex = |v: &[u32]| v.iter().map(|w| format!("{w:#x}")).collect::<Vec<_>>().join(", ");
    let e: Vec<String> = t.e.iter().map(|v| v.to_string()).collect();
    let tok: Vec<String> = t.tok.iter().map(|v| v.to_string()).collect();
    out.push_str(&format!(
        "\n/// Each entry's ops' arguments (`compiler::bitlex_rust::one_loop::table`), two words an entry, 16 bits an op: a node's\n/// number (`STEP_OP_CHILD`, `STEP_OP_CHILD_PREV`, `STEP_OP_OPEN`), a close's end (`STEP_END_*`), a token's numbers' place in\n/// `STEP_TOKEN_CODES` (`STEP_OP_TOKEN`: its node's number there plus the token pass's kind).\npub static STEP_ARGS: [u32; {}] = [{}];\n\n/// What each entry leaves the last token's end (`STEP_E_*`).\npub static STEP_E: [u8; {}] = [{}];\n\n/// Each place's step at the file's end (past its last record): the file's end (its ops) or refused; its ops' arguments.\npub static STEP_END: [u32; {}] = [{}];\npub static STEP_END_ARGS: [u32; {}] = [{}];\n\n/// The token ops' node numbers, a list a call (its kinds' in order).\npub static STEP_TOKEN_CODES: [u32; {}] = [{}];\n\n/// A token's content's number (a node of one child, `leaf_in`'s).\npub const STEP_TOKEN_CHILD: u32 = {};\n\n/// A close's end: the last token's end at the step's entry, the record's token's end, its byte past it, the file's end.\npub const STEP_END_E: u32 = {END_E};\npub const STEP_END_TOKEN: u32 = {END_TOKEN};\npub const STEP_END_RECORD: u32 = {END_RECORD};\npub const STEP_END_FILE: u32 = {END_FILE};\n/// What a step leaves the last token's end: as it was, the record's token's end, the record's byte past it.\npub const STEP_E_KEEP: u8 = {E_KEEP};\npub const STEP_E_TOKEN: u8 = {E_TOKEN};\npub const STEP_E_RECORD: u8 = {E_RECORD};\n",
        t.args.len(),
        hex(&t.args),
        t.e.len(),
        e.join(", "),
        t.end.len(),
        hex(&t.end),
        t.end_args.len(),
        hex(&t.end_args),
        t.tok.len().max(1),
        if tok.is_empty() { "0".to_string() } else { tok.join(", ") },
        t.child
    ));
    out
}
