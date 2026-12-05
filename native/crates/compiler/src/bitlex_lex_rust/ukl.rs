//! Tier 1's passes as UKL (decision 0726): the lines tier 1's Rust is made of, printed as UKL C, a thread a chunk.
//!
//! Tier 1's passes are written in a narrow form: words of 64 bits a block, the 64-byte blocks' operations of
//! `rerail_simd8::portable` (`s::`, which `<ukl/blx64.h>` defines byte by byte), loops over the blocks and the lanes,
//! and a few shapes of their own (a lane met, a lane's end). The printer reads each function of the passes line by line
//! and prints each line as UKL, its expressions parsed and printed with every operation in parentheses (Rust's `&` binds
//! tighter than `==`, C's does not). A line it does not know is an error, so the form stays closed: a change to tier
//! 1's Rust that the printer does not take fails `json_rust_is_current`, never a kernel.
//!
//! Each name of the tier's (its functions, tables, constants, `Carries`) takes the prefix the caller gives, so several
//! tiers share a program. The kernels: `{p}ends` (pass 1, a chunk's end from each lane's entry) and `{p}from` (pass 2,
//! counting or writing, each type's records in one list from the offsets the caller gives).

use std::collections::HashMap;
use std::fmt::Write;

/// A value's type, as the printer keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ty {
    U64,
    U32,
    Bool,
    B64,
    /// A warp lane's mask (`M`, `<ukl/lane.h>`'s `ukl_lm`: `UKL_LANE_BITS` bits).
    Lm,
    /// A warp lane's block (`UklL`).
    L,
    Carries,
    /// A pointer, its C type.
    Ptr(String),
    /// The types' lists, one buffer (`types[t]` is it).
    Lists,
    /// An array of these.
    Arr(Box<Ty>),
    /// What tier 2's helpers write through (`Out`), its C struct.
    Out(String),
    /// A `Result<usize, u32>` (`{p}R`).
    Res,
    /// A pair of `u32`s (`marks`').
    Pair,
    /// A struct by value, its C name.
    Named(String),
    /// A part of the batch's block (`blk`, `UKL_GLOBAL uint32_t*`): a byte's offset (the sources'), a word's, or the
    /// types' lists (one part, `types[t]` is it). A `uint32_t`; the address formed where it is read, from the 32-bit
    /// sum, so no 64-bit pointer is held.
    Off8,
    Off32,
    OffLists,
    /// An array a walk keeps its own way (a library's struct `S`, by pointer): `a[k]` read as `S_get(a, k)`, written as
    /// `S_set(a, k, v)` (tier 2's lanes' records, read from tier 1's masks; their levels' places, a stack of kinds).
    Via(String),
}

impl Ty {
    fn c(&self, p: &str) -> String {
        match self {
            Ty::U64 => "uint64_t".into(),
            Ty::U32 => "uint32_t".into(),
            Ty::Bool => "bool".into(),
            Ty::B64 => "UklB64".into(),
            Ty::Lm => "ukl_lm".into(),
            Ty::L => "UklL".into(),
            Ty::Carries => format!("{p}Carries"),
            Ty::Ptr(c) => c.clone(),
            Ty::Lists => "UKL_GLOBAL uint32_t*".into(),
            Ty::Arr(t) => t.c(p),
            Ty::Out(c) => format!("UKL_PRIVATE {c}*"),
            Ty::Res => format!("{p}R"),
            Ty::Pair => "uint32_t".into(),
            Ty::Named(c) => c.clone(),
            Ty::Off8 | Ty::Off32 | Ty::OffLists => "uint32_t".into(),
            Ty::Via(s) => format!("UKL_PRIVATE {s}*"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Id(String),
    Num(String),
    Str,
    /// A byte string's bytes (`b"…"`).
    Bytes(Vec<u8>),
    P(&'static str),
}

const PUNCT: &[&str] = &[
    "<<=", ">>=", "..=", "..", "::", "=>", "?", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=", "|=", "&=", "^=", "*=", "(", ")", "[", "]", "{", "}", ",", ".", ";", ":", "&", "|",
    "^", "!", "+", "-", "*", "/", "%", "<", ">", "=",
];

pub(crate) fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    'next: while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'b' && b.get(i + 1) == Some(&b'"') {
            let j = i + 2 + b[i + 2..].iter().position(|c| *c == b'"').ok_or("an open byte string")?;
            out.push(Tok::Bytes(b[i + 2..j].to_vec()));
            i = j + 1;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let j = i + b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            out.push(Tok::Id(s[i..j].into()));
            i = j;
            continue;
        }
        if c.is_ascii_digit() {
            let j = i + b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            out.push(Tok::Num(s[i..j].into()));
            i = j;
            continue;
        }
        if c == b'"' {
            let j = i + 1 + b[i + 1..].iter().position(|c| *c == b'"').ok_or("an open string")?;
            out.push(Tok::Str);
            i = j + 1;
            continue;
        }
        for p in PUNCT {
            if s[i..].starts_with(p) {
                out.push(Tok::P(p));
                i += p.len();
                continue 'next;
            }
        }
        return Err(format!("a character the printer does not take: {:?}", c as char));
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub(crate) enum E {
    Num(String),
    Id(String),
    Path(String, String),
    Un(&'static str, Box<E>),
    Bin(&'static str, Box<E>, Box<E>),
    Cast(Box<E>, String),
    Call(Box<E>, Vec<E>),
    Method(Box<E>, String, Vec<E>),
    Field(Box<E>, String),
    Index(Box<E>, Box<E>),
    Array(Vec<E>),
    If(Box<E>, Box<E>, Box<E>),
    /// `a..b` or `a..=b` (the last `true`).
    Range(Box<E>, Box<E>, bool),
    /// `matches!(x, p | q | a..=b)`: its patterns, each a low and a high.
    Matches(Box<E>, Vec<(E, E)>),
    /// `x?`.
    Try(Box<E>),
    Tuple(Vec<E>),
    /// `x[a..b]`, `x[a..]`.
    Slice(Box<E>, Box<E>, Option<Box<E>>),
    Bytes(Vec<u8>),
}

pub(crate) struct Parser {
    pub(crate) t: Vec<Tok>,
    pub(crate) i: usize,
}

fn binding(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
        "|" => 4,
        "^" => 5,
        "&" => 6,
        "<<" | ">>" => 7,
        "+" | "-" => 8,
        "*" | "/" | "%" => 9,
        _ => return None,
    })
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn is(&self, p: &str) -> bool {
        matches!(self.peek(), Some(Tok::P(q)) if *q == p)
    }
    fn eat(&mut self, p: &str) -> Result<(), String> {
        if self.is(p) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected `{p}` at {:?}", self.peek()))
        }
    }
    fn id(&mut self) -> Result<String, String> {
        match self.peek().cloned() {
            Some(Tok::Id(s)) => {
                self.i += 1;
                Ok(s)
            }
            t => Err(format!("expected a name at {t:?}")),
        }
    }
    pub(crate) fn expr(&mut self, min: u8) -> Result<E, String> {
        let mut a = self.unary()?;
        loop {
            if matches!(self.peek(), Some(Tok::Id(k)) if k == "as") {
                self.i += 1;
                let t = self.id()?;
                a = E::Cast(Box::new(a), t);
                continue;
            }
            let Some(Tok::P(op)) = self.peek().cloned() else { break };
            let Some(bp) = binding(op) else { break };
            if bp < min {
                break;
            }
            self.i += 1;
            let b = self.expr(bp + 1)?;
            a = E::Bin(op, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn unary(&mut self) -> Result<E, String> {
        for op in ["!", "-", "*", "&"] {
            if self.is(op) {
                self.i += 1;
                if op == "&" && matches!(self.peek(), Some(Tok::Id(k)) if k == "mut") {
                    self.i += 1;
                }
                let e = self.unary()?;
                return Ok(E::Un(op, Box::new(e)));
            }
        }
        self.postfix()
    }
    fn args(&mut self) -> Result<Vec<E>, String> {
        let mut v = Vec::new();
        self.eat("(")?;
        while !self.is(")") {
            if matches!(self.peek(), Some(Tok::Str)) {
                self.i += 1;
            } else {
                v.push(self.expr(0)?);
            }
            if self.is(",") {
                self.i += 1;
            }
        }
        self.eat(")")?;
        Ok(v)
    }
    fn postfix(&mut self) -> Result<E, String> {
        let mut a = self.primary()?;
        loop {
            if self.is(".") {
                self.i += 1;
                let m = match self.peek().cloned() {
                    Some(Tok::Id(s)) => s,
                    Some(Tok::Num(s)) => s,
                    t => return Err(format!("expected a field at {t:?}")),
                };
                self.i += 1;
                if self.is("(") {
                    let args = self.args()?;
                    a = E::Method(Box::new(a), m, args);
                } else {
                    a = E::Field(Box::new(a), m);
                }
            } else if self.is("[") {
                self.i += 1;
                if self.is("..") {
                    self.i += 1;
                    self.eat("]")?;
                    a = E::Slice(Box::new(a), Box::new(E::Num("0".into())), None);
                    continue;
                }
                let k = self.expr(0)?;
                if self.is("..") {
                    self.i += 1;
                    let end = if self.is("]") { None } else { Some(Box::new(self.expr(0)?)) };
                    self.eat("]")?;
                    a = E::Slice(Box::new(a), Box::new(k), end);
                    continue;
                }
                self.eat("]")?;
                a = E::Index(Box::new(a), Box::new(k));
            } else if self.is("?") {
                self.i += 1;
                a = E::Try(Box::new(a));
            } else if self.is("(") {
                let args = self.args()?;
                a = E::Call(Box::new(a), args);
            } else {
                break;
            }
        }
        Ok(a)
    }
    fn primary(&mut self) -> Result<E, String> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.i += 1;
                Ok(E::Num(n))
            }
            Some(Tok::Id(k)) if k == "unsafe" && matches!(self.t.get(self.i + 1), Some(Tok::P("{"))) => {
                self.i += 2;
                let e = self.expr(0)?;
                self.eat("}")?;
                Ok(e)
            }
            Some(Tok::Id(k)) if k == "if" => {
                self.i += 1;
                let c = self.expr(0)?;
                self.eat("{")?;
                let a = self.expr(0)?;
                self.eat("}")?;
                if !matches!(self.peek(), Some(Tok::Id(k)) if k == "else") {
                    return Err("an `if` value without `else`".into());
                }
                self.i += 1;
                self.eat("{")?;
                let b = self.expr(0)?;
                self.eat("}")?;
                Ok(E::If(Box::new(c), Box::new(a), Box::new(b)))
            }
            Some(Tok::Id(k)) if k == "matches" && matches!(self.t.get(self.i + 1), Some(Tok::P("!"))) => {
                self.i += 2;
                self.eat("(")?;
                let x = self.expr(0)?;
                self.eat(",")?;
                let mut pats = Vec::new();
                loop {
                    let lo = self.expr(5)?;
                    let hi = if self.is("..=") {
                        self.i += 1;
                        self.expr(5)?
                    } else {
                        lo.clone()
                    };
                    pats.push((lo, hi));
                    if self.is("|") {
                        self.i += 1;
                        continue;
                    }
                    break;
                }
                self.eat(")")?;
                Ok(E::Matches(Box::new(x), pats))
            }
            Some(Tok::Bytes(v)) => {
                self.i += 1;
                Ok(E::Bytes(v))
            }
            Some(Tok::Id(k)) => {
                self.i += 1;
                if self.is("::") {
                    self.i += 1;
                    let f = self.id()?;
                    return Ok(E::Path(k, f));
                }
                Ok(E::Id(k))
            }
            Some(Tok::P("(")) => {
                self.i += 1;
                let e = self.expr(0)?;
                if self.is("..=") || self.is("..") {
                    let incl = self.is("..=");
                    self.i += 1;
                    let b = self.expr(0)?;
                    self.eat(")")?;
                    return Ok(E::Range(Box::new(e), Box::new(b), incl));
                }
                if self.is(",") {
                    let mut v = vec![e];
                    while self.is(",") {
                        self.i += 1;
                        v.push(self.expr(0)?);
                    }
                    self.eat(")")?;
                    return Ok(E::Tuple(v));
                }
                self.eat(")")?;
                Ok(e)
            }
            Some(Tok::P("[")) => {
                self.i += 1;
                let mut v = Vec::new();
                while !self.is("]") {
                    v.push(self.expr(0)?);
                    if self.is(",") {
                        self.i += 1;
                    }
                }
                self.eat("]")?;
                Ok(E::Array(v))
            }
            t => Err(format!("an expression the printer does not take, at {t:?}")),
        }
    }
}

/// `s` parsed whole as one expression.
pub(crate) fn parse(s: &str) -> Result<E, String> {
    let mut p = Parser { t: lex(s)?, i: 0 };
    let e = p.expr(0)?;
    if p.i != p.t.len() {
        return Err(format!("`{s}`: more after its expression ({:?})", p.peek()));
    }
    Ok(e)
}

/// A function's names, types and constants, as it is printed.
pub(crate) struct Fx<'a> {
    pub(crate) p: &'a str,
    /// The tier's names: functions, tables, constants, with their prefix.
    pub(crate) names: &'a HashMap<String, String>,
    /// The tier's functions' return types.
    pub(crate) returns: &'a HashMap<String, Ty>,
    /// The scopes' names and types, innermost last.
    pub(crate) scopes: Vec<Vec<(String, Ty)>>,
    /// The function's own constants, their values and types.
    pub(crate) consts: HashMap<String, (String, Ty)>,
    /// The statements a line's expression needs before it (a `?`'s test, an array argument's room).
    pub(crate) pre: std::cell::RefCell<String>,
    pub(crate) tmp: std::cell::Cell<u32>,
    /// Whether the walk's `Out` keeps the token pass's answers (`known`), and its C struct.
    pub(crate) known: bool,
    pub(crate) out: String,
    /// The records' starts kept their own way (`Ty::Via`, its struct): the walk's `lx.starts` and `starts`.
    pub(crate) recs: Option<String>,
    /// The warp's calls' prefix: `ukl_w_` (a thread's own span, `<ukl/warp.h>`'s warp of one lane) or `ukl_g_` (the
    /// SIMD group's, a block a lane).
    pub(crate) warp: &'static str,
    /// A warp pass's (tier 1's `stage1_sum_w`, `stage1_from_w`): `s::` is a lane's block's (`<ukl/lane.h>`), its masks
    /// and the warp's words `ukl_lm`.
    pub(crate) lane: bool,
    /// The SIMD group's pass (`stage1_from_g`): its words the same in every lane (`uni_kind`), each a slot printed as
    /// `UKL_UNI*_DECLARE`, `_SET` and `_GET` (the variants' macros: registers, the group's block in threadgroup memory,
    /// a lane each of one register, or recomputed where read), with its type and, recomputed, its value's text.
    pub(crate) uni_on: bool,
    /// The functions (their C names) that take the batch's block (`blk`, first): their parts as offsets in it.
    pub(crate) blk_fns: &'a std::collections::HashSet<String>,
    /// The byte classes (`byte_classes`' names): in the SIMD group's pass each is called as its group form
    /// (`{p}{name}_g(v, v_rounds, lane)`).
    pub(crate) classes: &'a std::collections::HashSet<String>,
    pub(crate) uni: std::cell::RefCell<HashMap<String, (usize, Ty, Option<String>)>>,
    /// A name read as itself while its own value's text is printed (a parameter's first assignment, recomputed).
    pub(crate) raw: std::cell::RefCell<Option<String>>,
}

impl Fx<'_> {
    /// A uniform word's family of macros (`UKL_UNI` held, `UKL_UNID` held but read where lanes diverge, `UKL_UNIR`
    /// recomputable, `UKL_UNIRP` a recomputable pointer), or none: the group pass's carried counts, carries and the
    /// words before, and its bounds.
    pub(crate) fn uni_kind(&self, n: &str) -> Option<&'static str> {
        if !self.uni_on {
            return None;
        }
        match n {
            "count" | "nl" | "q0" => Some("UKL_UNI"),
            "n" => Some("UKL_UNID"),
            "off" | "nw" | "from" | "to" => Some("UKL_UNIR"),
            "si" => Some("UKL_UNIRP"),
            _ if n.starts_with("tc_") || n.starts_with("c_m_") || n.starts_with("last_m_") => Some("UKL_UNI"),
            _ => None,
        }
    }
    /// Element `k` of `o` (its type `t`): the block's byte or word at offset `o` plus `k`, the sum taken in 32 bits;
    /// a pointer's `o[k]`.
    pub(crate) fn at(t: &Ty, o: &str, k: &str) -> String {
        match t {
            Ty::Off8 => format!("((UKL_GLOBAL const uint8_t*)blk)[({o} + {k})]"),
            Ty::Off32 => format!("blk[({o} + {k})]"),
            _ => format!("{o}[{k}]"),
        }
    }
    /// A uniform word's read.
    pub(crate) fn uni_get(&self, n: &str) -> Option<String> {
        if self.raw.borrow().as_deref() == Some(n) {
            return None;
        }
        let k = self.uni_kind(n)?;
        let u = self.uni.borrow();
        let (s, t, rc) = u.get(n)?;
        Some(match rc {
            Some(rc) => format!("{k}_GET({}, {s}, ({rc}))", t.c(self.p)),
            None => format!("{k}_GET({}, {s})", t.c(self.p)),
        })
    }
    /// A uniform word's declaration (its first) or assignment (`op` `=` or compound) of `rhs`: its statement.
    pub(crate) fn uni_assign(&self, n: &str, t: &Ty, op: &str, rhs: &E) -> Result<Option<String>, String> {
        let Some(k) = self.uni_kind(n) else { return Ok(None) };
        let rec = k.starts_with("UKL_UNIR");
        let old = self.uni.borrow().get(n).cloned();
        let mut st = String::new();
        let (s, t) = match &old {
            Some((s, t, _)) => (*s, t.clone()),
            None => {
                let s = self.uni.borrow().len();
                st.push_str(&format!("{k}_DECLARE({}, {s}); ", t.c(self.p)));
                (s, t.clone())
            }
        };
        // A recomputed word's value: its text, its own name read as itself (a parameter's first value). A held word's
        // own reads in its value are its slot's.
        *self.raw.borrow_mut() = (rec || old.is_none()).then(|| n.to_string());
        let r = self.c(rhs);
        *self.raw.borrow_mut() = None;
        let r = r?;
        let v = match op {
            "=" => r,
            _ => {
                if rec {
                    return Err(format!("the uniform `{n}` recomputed, assigned again"));
                }
                let get = self.uni_get(n).ok_or("a uniform's read")?;
                format!("({get} {} ({r}))", op.trim_end_matches('='))
            }
        };
        if rec && old.as_ref().is_some_and(|(_, _, rc)| rc.as_deref() != Some(n)) {
            return Err(format!("the uniform `{n}` recomputed, assigned again"));
        }
        self.uni.borrow_mut().insert(n.to_string(), (s, t.clone(), rec.then(|| v.clone())));
        st.push_str(&format!("{k}_SET({}, {s}, {v});", t.c(self.p)));
        Ok(Some(st))
    }
    /// The statements hoisted for the line printed last, taken.
    pub(crate) fn take_pre(&self) -> String {
        std::mem::take(&mut *self.pre.borrow_mut())
    }
    fn fresh(&self) -> String {
        let k = self.tmp.get();
        self.tmp.set(k + 1);
        format!("t{k}_")
    }
    pub(crate) fn var(&self, n: &str) -> Option<&Ty> {
        self.scopes.iter().rev().flat_map(|s| s.iter().rev()).find(|(k, _)| k == n).map(|(_, t)| t)
    }
    /// In the SIMD group's pass, a loaded block's rounds (`ukl_g_rounds`, declared beside it): the name of `x`'s, where
    /// `x` is such a block.
    pub(crate) fn rounds_of(&self, x: Option<&E>) -> Option<String> {
        let Some(E::Id(v)) = x else { return None };
        let r = format!("{v}_rounds");
        (self.uni_on && self.scopes.iter().any(|s| s.iter().any(|(n, _)| *n == r))).then_some(r)
    }

    pub(crate) fn in_this_scope(&self, n: &str) -> bool {
        self.scopes.last().is_some_and(|s| s.iter().any(|(k, _)| k == n))
    }
    pub(crate) fn declare(&mut self, n: &str, t: Ty) {
        self.scopes.last_mut().expect("a scope").push((n.into(), t));
    }
    pub(crate) fn name(&self, n: &str) -> String {
        self.names.get(n).cloned().unwrap_or_else(|| n.into())
    }

    pub(crate) fn ty(&self, e: &E) -> Ty {
        match e {
            E::Num(n) => {
                let d = n.replace('_', "");
                let d = ["u64", "usize", "u32", "u8"].iter().fold(d.as_str(), |d, s| d.strip_suffix(s).unwrap_or(d)).to_string();
                let wide = d.strip_prefix("0x").map_or_else(|| d.parse::<u64>().ok(), |h| u64::from_str_radix(h, 16).ok()).is_some_and(|v| v > u64::from(u32::MAX));
                if n.ends_with("u64") || wide { Ty::U64 } else { Ty::U32 }
            }
            E::Id(n) => match self.consts.get(n) {
                Some((_, t)) => t.clone(),
                None => self.var(n).cloned().unwrap_or(Ty::U32),
            },
            E::Path(m, f) if m == "w" => match f.as_str() {
                "at" | "up" | "carry_pick" if self.lane => Ty::Lm,
                "at" | "up" | "carry_pick" | "ballot" => Ty::U64,
                "at_v" | "up_v" if self.lane => Ty::L,
                "at_v" | "up_v" => Ty::B64,
                "any" => Ty::Bool,
                _ => Ty::U32,
            },
            // `M::BITS`.
            E::Path(m, _) if m == "M" => Ty::U32,
            E::Path(_, f) => match f.as_str() {
                "eq_mask" | "to_bitmask" | "nonzero" if self.lane => Ty::Lm,
                "eq_mask" | "to_bitmask" | "nonzero" => Ty::U64,
                _ if self.lane => Ty::L,
                _ => Ty::B64,
            },
            E::Un("!", a) => self.ty(a),
            E::Un("*", a) => match self.ty(a) {
                Ty::Ptr(c) if c.contains("uint64_t") => Ty::U64,
                _ => Ty::U32,
            },
            E::Un(_, a) => self.ty(a),
            E::Bin(op, a, b) => match *op {
                "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => Ty::Bool,
                "<<" | ">>" => self.ty(a),
                _ => {
                    let (x, y) = (self.ty(a), self.ty(b));
                    if x == Ty::U64 || y == Ty::U64 {
                        Ty::U64
                    } else if x == Ty::Lm || y == Ty::Lm {
                        Ty::Lm
                    } else if x == Ty::Bool && y == Ty::Bool {
                        Ty::Bool
                    } else {
                        Ty::U32
                    }
                }
            },
            E::Cast(_, t) => cast_ty(t),
            E::Call(f, _) => match &**f {
                E::Id(n) => self.returns.get(n).cloned().unwrap_or(Ty::U32),
                E::Path(m, _) if m != "s" && m != "w" => cast_ty(m),
                E::Path(..) => self.ty(f),
                _ => Ty::U32,
            },
            E::Method(a, m, _) => match m.as_str() {
                "count_ones" | "trailing_zeros" => Ty::U32,
                "is_some" | "is_none" | "starts_with" | "contains" => Ty::Bool,
                "get_unchecked" => Ty::U32,
                _ => self.ty(a),
            },
            E::Range(..) | E::Bytes(_) => Ty::U32,
            E::Matches(..) => Ty::Bool,
            E::Try(_) => Ty::U32,
            E::Tuple(_) => Ty::Pair,
            E::Slice(a, ..) => match self.ty(a) {
                Ty::Ptr(c) => Ty::Ptr(c),
                Ty::Via(v) => Ty::Via(v),
                Ty::Off8 => Ty::Off8,
                _ => Ty::Ptr("UKL_GLOBAL const uint8_t*".into()),
            },
            E::Field(a, f) => match self.ty(a) {
                Ty::Named(c) if c.ends_with("Lx") && f == "starts" => match &self.recs {
                    Some(r) => Ty::Via(r.clone()),
                    None => Ty::Ptr("UKL_GLOBAL const uint32_t*".into()),
                },
                Ty::Named(_) => Ty::U32,
                _ => Ty::U64,
            },
            E::Index(a, _) => match self.ty(a) {
                Ty::Arr(t) => *t,
                Ty::Via(_) => Ty::U32,
                Ty::Ptr(c) if c.contains("uint64_t") => Ty::U64,
                _ => Ty::U32,
            },
            E::Array(_) => Ty::U32,
            E::If(_, a, _) => self.ty(a),
        }
    }

    pub(crate) fn c(&self, e: &E) -> Result<String, String> {
        Ok(match e {
            E::Num(n) => {
                let d: String = n.replace('_', "");
                let digits = ["u64", "usize", "u32", "u8"].iter().fold(d.as_str(), |d, s| d.strip_suffix(s).unwrap_or(d)).to_string();
                if self.ty(e) == Ty::U64 { format!("{digits}ull") } else { format!("{digits}u") }
            }
            E::Id(n) if n == "None" => "UKL_NONE".into(),
            E::Id(n) => match self.consts.get(n) {
                Some((v, _)) => v.clone(),
                // A local or a parameter is itself, whatever a function of its name is printed as.
                None if self.var(n).is_some() => self.uni_get(n).unwrap_or_else(|| n.clone()),
                None => self.name(n),
            },
            E::Call(f, args) if matches!(&**f, E::Id(n) if n == "Ok" || n == "Err" || n == "Some") => {
                let E::Id(n) = &**f else { unreachable!("a name") };
                let x = self.c(args.first().ok_or("a value of nothing")?)?;
                match n.as_str() {
                    "Some" => x,
                    "Ok" => format!("{}ok({x})", self.p),
                    _ => format!("{}err({x})", self.p),
                }
            }
            // `u32::from(x)` and the like: a cast.
            E::Call(f, args) if matches!(&**f, E::Path(m, n) if m != "s" && n == "from") => {
                let E::Path(m, _) = &**f else { unreachable!("a path") };
                let x = args.first().ok_or("`from` of nothing")?;
                format!("(({})({}))", cast_ty(m).c(self.p), self.c(x)?)
            }
            E::Path(m, f) => match m.as_str() {
                "s" if self.lane => format!("ukl_l_{f}"),
                "s" => format!("ukl_b64_{f}"),
                "M" if f == "BITS" => "UKL_LM_BITS".into(),
                // The warp's calls across its lanes (`rerail_simd8::warp`, `<ukl/warp.h>`).
                "w" => format!("{}{f}", self.warp),
                _ => return Err(format!("a path the printer does not take: {m}::{f}")),
            },
            E::Un("!", a) => {
                if self.ty(a) == Ty::Bool {
                    format!("(!{})", self.c(a)?)
                } else if self.ty(a) == Ty::Lm {
                    // A lane's word narrower than C's `int` is promoted: each operation that sets bits above it is
                    // cut back to it.
                    format!("((ukl_lm)(~{}))", self.c(a)?)
                } else {
                    format!("(~{})", self.c(a)?)
                }
            }
            // A table's address is the table, a local array's the array (its first word's); a local's is its address.
            E::Un("&", a) => match &**a {
                E::Id(n) if self.names.contains_key(n) => self.name(n),
                E::Id(_) if matches!(self.ty(a), Ty::Arr(_)) => self.c(a)?,
                E::Slice(..) => self.c(a)?,
                _ => format!("(&{})", self.c(a)?),
            },
            E::Un("*", a) if self.ty(a) == Ty::Off32 => format!("blk[{}]", self.c(a)?),
            // A record's start kept its own way (`Ty::Via`): `*starts.get_unchecked(i)` read through its struct.
            E::Un("*", a) if matches!(&**a, E::Method(x, m, args) if m == "get_unchecked" && args.len() == 1 && matches!(self.ty(x), Ty::Via(_))) => {
                let E::Method(x, _, args) = &**a else { unreachable!() };
                let Ty::Via(v) = self.ty(x) else { unreachable!() };
                format!("{v}_get({}, {})", self.c(x)?, self.c(&args[0])?)
            }
            E::Un(op, a) => format!("({op}{})", self.c(a)?),
            // `x[a..b] == *b"…"`: each byte.
            E::Bin("==", a, b) if matches!((&**a, &**b), (E::Slice(_, _, Some(_)), E::Un("*", y)) if matches!(&**y, E::Bytes(_))) => {
                let (E::Slice(x, k, _), E::Un(_, y)) = (&**a, &**b) else { unreachable!("a slice") };
                let E::Bytes(bytes) = &**y else { unreachable!("bytes") };
                let t = self.ty(x);
                let (x, k) = (self.c(x)?, self.c(k)?);
                let v: Vec<String> = bytes.iter().enumerate().map(|(j, b)| format!("{} == {b:#04x}u", Self::at(&t, &x, &format!("{k} + {j}u")))).collect();
                format!("({})", v.join(" && "))
            }
            E::Bin(op @ ("<<" | "+" | "-" | "*"), a, b) if self.ty(e) == Ty::Lm => format!("((ukl_lm)({} {op} {}))", self.c(a)?, self.c(b)?),
            E::Bin(op, a, b) => format!("({} {op} {})", self.c(a)?, self.c(b)?),
            E::Cast(a, t) => format!("(({})({}))", cast_ty(t).c(self.p), self.c(a)?),
            // A word of the line index ORed (`or_word`): the device's atomic OR.
            E::Call(f, args) if matches!(&**f, E::Id(n) if n == "or_word") && args.len() == 3 => {
                if self.ty(&args[0]) == Ty::Off32 {
                    format!("ukl_atomic_or(&blk[({} + {})], {})", self.c(&args[0])?, self.c(&args[1])?, self.c(&args[2])?)
                } else {
                    format!("ukl_atomic_or(&({})[{}], {})", self.c(&args[0])?, self.c(&args[1])?, self.c(&args[2])?)
                }
            }
            // The warp's stores (`w::put_exact`, `w::put_numbers`): the block first; the SIMD group's with its stage
            // (`gst`) last; a thread's ring's (its records' part threadgroup memory: `stage1_from_l`) the ring's own.
            E::Call(f, args) if matches!(&**f, E::Path(m, n) if m == "w" && (n == "put_exact" || n == "put_numbers" || n == "put_mask" || n == "put_long")) => {
                let E::Path(_, n) = &**f else { unreachable!("a path") };
                let mut v = args.iter().map(|a| self.c(a)).collect::<Result<Vec<_>, _>>()?;
                if matches!(self.ty(&args[0]), Ty::Ptr(t) if t.starts_with("UKL_LOCAL")) {
                    format!("ukl_ring_{n}({})", v.join(", "))
                } else {
                    v.insert(0, "blk".into());
                    if self.warp == "ukl_g_" {
                        v.push("gst".into());
                    }
                    // The SIMD group's long records take its ballot and shuffle: the group's state where it is
                    // emulated (OpenCL's, `__UKL_ARGS`).
                    let sg = if self.warp == "ukl_g_" && n == "put_long" { " __UKL_ARGS" } else { "" };
                    format!("{}{n}({}{sg})", self.warp, v.join(", "))
                }
            }
            E::Call(f, args) => {
                let fx_f = f;
                // `s::load` of a table: the table's.
                let f = match &**f {
                    E::Path(m, n) if m == "s" && n == "load" && matches!(args.first(), Some(E::Un("&", _))) => "ukl_b64_load_t".to_string(),
                    _ => self.c(f)?,
                };
                // An array argument: its room, before the line.
                let mut v = Vec::new();
                for a in args {
                    if let E::Array(xs) = a {
                        let t = self.fresh();
                        let xs = xs.iter().map(|x| self.c(x)).collect::<Result<Vec<_>, _>>()?;
                        let _ = writeln!(self.pre.borrow_mut(), "uint32_t {t}[{}] = {{{}}};", xs.len(), xs.join(", "));
                        v.push(t);
                    } else {
                        v.push(self.c(a)?);
                    }
                }
                if self.blk_fns.contains(&f) {
                    v.insert(0, "blk".into());
                }
                // The SIMD group's pass: a block's byte compare and its classes as the group's (`<ukl/warp.h>`'s
                // `UKL_L_BALLOT`), with the block's rounds (declared at its load).
                if let Some(rounds) = self.rounds_of(args.first()) {
                    match &**fx_f {
                        E::Path(m, n) if m == "s" && n == "eq_mask" && v.len() == 2 => return Ok(format!("ukl_g_eq_mask({}, {rounds}, lane, {})", v[0], v[1])),
                        E::Id(n) if self.classes.contains(n) && v.len() == 1 => return Ok(format!("{f}_g({}, {rounds}, lane)", v[0])),
                        _ => {}
                    }
                }
                format!("{f}({})", v.join(", "))
            }
            // `x?`: its result's test before the line, its value in it.
            E::Try(x) => {
                let t = self.fresh();
                let x = self.c(x)?;
                let _ = writeln!(self.pre.borrow_mut(), "{p}R {t} = {x};\nif (!{t}.ok)\nreturn {t};", p = self.p);
                format!("{t}.v")
            }
            E::Matches(x, pats) => {
                let x = self.c(x)?;
                let mut v = Vec::new();
                for (lo, hi) in pats {
                    let (l, h) = (self.c(lo)?, self.c(hi)?);
                    v.push(if l == h { format!("{x} == {l}") } else { format!("({x} >= {l} && {x} <= {h})") });
                }
                format!("({})", v.join(" || "))
            }
            E::Slice(a, k, None) if matches!(&**k, E::Num(z) if z == "0") => self.c(a)?,
            E::Slice(a, k, None) => format!("({} + {})", self.c(a)?, self.c(k)?),
            E::Range(..) | E::Tuple(_) | E::Slice(..) | E::Bytes(_) => return Err("a range, tuple, slice or byte string the printer does not take here".into()),
            E::Method(a, m, args) if matches!(self.ty(a), Ty::Out(_)) => {
                let Ty::Out(c) = self.ty(a) else { unreachable!("an out") };
                let mut v = vec![self.c(a)?];
                for x in args {
                    v.push(self.c(x)?);
                }
                format!("{c}_{m}({})", v.join(", "))
            }
            E::Method(a, m, args) => {
                let x = if matches!(&**a, E::Range(..)) { String::new() } else { self.c(a)? };
                let arg = |k: usize| args.get(k).ok_or_else(|| format!("`{m}` without its argument")).and_then(|e| self.c(e));
                let wide = self.ty(a) == Ty::U64;
                let lm = self.ty(a) == Ty::Lm;
                match m.as_str() {
                    "wrapping_sub" | "wrapping_add" | "wrapping_mul" if lm => format!("((ukl_lm)({x} {} {}))", &m[9..].replace("sub", "-").replace("add", "+").replace("mul", "*"), arg(0)?),
                    "wrapping_sub" => format!("({x} - {})", arg(0)?),
                    "wrapping_add" => format!("({x} + {})", arg(0)?),
                    "wrapping_mul" => format!("({x} * {})", arg(0)?),
                    "trailing_zeros" if lm => format!("ukl_lm_ctz({x})"),
                    "count_ones" if lm => format!("ukl_lm_popcount({x})"),
                    "trailing_zeros" => format!("{}({x})", if wide { "ukl_ctz64" } else { "ukl_ctz32" }),
                    "count_ones" => format!("{}({x})", if wide { "ukl_popcount64" } else { "ukl_popcount32" }),
                    "div_ceil" => {
                        let k = arg(0)?;
                        format!("(({x} + {k} - 1u) / {k})")
                    }
                    "min" => {
                        let y = arg(0)?;
                        format!("({x} < {y} ? {x} : {y})")
                    }
                    "max" => {
                        let y = arg(0)?;
                        format!("({x} > {y} ? {x} : {y})")
                    }
                    "saturating_sub" => {
                        let y = arg(0)?;
                        format!("({x} > {y} ? {x} - {y} : 0u)")
                    }
                    "is_some" => format!("({x} != UKL_NONE)"),
                    "is_none" => format!("({x} == UKL_NONE)"),
                    // A lane's ring in threadgroup memory (`stage1_from_l`'s records): its word `k` at `k` modulo its
                    // room (`UKL_LEX_RING`, a power of two).
                    "add" if matches!(self.ty(a), Ty::Ptr(t) if t.starts_with("UKL_LOCAL")) => format!("({x} + (({}) & (UKL_LEX_RING - 1u)))", arg(0)?),
                    "add" => format!("({x} + {})", arg(0)?),
                    "get_unchecked" if matches!(self.ty(a), Ty::Off8 | Ty::Off32) => format!("({x} + {})", arg(0)?),
                    "get_unchecked" => format!("(&{x}[{}])", arg(0)?),
                    // `(a..=b).contains(&x)`.
                    "contains" => {
                        let E::Range(lo, hi, incl) = &**a else { return Err("`contains` of no range".into()) };
                        let y = match args.first() {
                            Some(E::Un("&", y)) => self.c(y)?,
                            Some(y) => self.c(y)?,
                            None => return Err("`contains` of nothing".into()),
                        };
                        format!("({y} >= {} && {y} {} {})", self.c(lo)?, if *incl { "<=" } else { "<" }, self.c(hi)?)
                    }
                    // `src.starts_with(&[a, b, c])`: its first bytes.
                    "starts_with" => {
                        let Some(E::Un("&", arr)) = args.first() else { return Err("`starts_with` of no bytes".into()) };
                        let E::Array(bytes) = &**arr else { return Err("`starts_with` of no bytes".into()) };
                        let mut v = Vec::new();
                        let t = self.ty(a);
                        for (k, b) in bytes.iter().enumerate() {
                            v.push(format!("{} == {}", Self::at(&t, &x, &format!("{k}")), self.c(b)?));
                        }
                        format!("({})", v.join(" && "))
                    }
                    _ => return Err(format!("a method the printer does not take: `{m}`")),
                }
            }
            E::Field(a, f) => format!("{}.{f}", self.c(a)?),
            E::Index(a, k) => {
                let t = self.ty(a);
                if let Ty::Via(v) = &t {
                    return Ok(format!("{v}_get({}, {})", self.c(a)?, self.c(k)?));
                }
                if t == Ty::Lists || t == Ty::OffLists {
                    self.c(a)?
                } else if t == Ty::Off8 || t == Ty::Off32 {
                    Self::at(&t, &self.c(a)?, &self.c(k)?)
                } else {
                    format!("{}[{}]", self.c(a)?, self.c(k)?)
                }
            }
            E::Array(_) => return Err("an array value the printer does not take".into()),
            E::If(c, a, b) => format!("({} ? {} : {})", self.c(c)?, self.c(a)?, self.c(b)?),
        })
    }
}

pub(crate) fn cast_ty(t: &str) -> Ty {
    match t {
        "u64" => Ty::U64,
        "M" => Ty::Lm,
        "bool" => Ty::Bool,
        _ => Ty::U32,
    }
}

/// A parameter's type, from its Rust type.
fn param_ty(t: &str) -> Result<Ty, String> {
    param_ty_of(t, "")
}

/// A parameter's type, `&mut D` the walk's `Out`, `out` (its C struct).
fn param_ty_of(t: &str, out: &str) -> Result<Ty, String> {
    if t == "&mut D" && !out.is_empty() {
        return Ok(Ty::Out(out.into()));
    }
    // The levels' places: the chunk's room.
    if t.starts_with("&mut [u8; ") {
        return Ok(Ty::Ptr("UKL_GLOBAL uint8_t*".into()));
    }
    Ok(match t {
        "u64" => Ty::U64,
        "u32" | "usize" => Ty::U32,
        "bool" => Ty::Bool,
        "Carries" => Ty::Carries,
        "&[u8]" => Ty::Ptr("UKL_GLOBAL const uint8_t*".into()),
        "&[u32]" => Ty::Ptr("UKL_GLOBAL const uint32_t*".into()),
        "u8" => Ty::U32,
        _ if t.starts_with("[u32; ") => Ty::Ptr("UKL_PRIVATE const uint32_t*".into()),
        "*mut u32" => Ty::Ptr("UKL_GLOBAL uint32_t*".into()),
        // A tree's record words (`<ukl/lex_run.h>`'s): what other groups of the launch read, coherent.
        "&[Rec]" => Ty::Ptr("UKL_COHERENT const uint32_t*".into()),
        "*mut Rec" => Ty::Ptr("UKL_COHERENT uint32_t*".into()),
        "&mut usize" => Ty::Ptr("UKL_PRIVATE uint32_t*".into()),
        _ if t.starts_with("&mut [usize;") || t.starts_with("&mut [u32; ") => Ty::Ptr("UKL_PRIVATE uint32_t*".into()),
        _ if t.starts_with("[*mut u32;") => Ty::Lists,
        _ => return Err(format!("a parameter type the printer does not take: `{t}`")),
    })
}

/// What a frame closes to.
enum Frame {
    Plain,
    /// A block whose value is the named variable's.
    Value(String),
    /// A struct's fields, each `{target}.field = …`, then the line `after`.
    Fields(String, String),
    /// A `match`, as tests in turn of its value's variable: whether an arm is printed yet.
    Match(String, bool),
    /// An arm of a `match`: its block (a loop's, closed with it, where `true`).
    Arm(bool),
    /// A loop, its label.
    Loop(Option<String>),
    /// A `match` of a `Result` as a value: its target and the result's variable.
    ResMatch(String, String),
}

/// Function `name`'s body (`lines`, after its signature line, to its closing brace), printed.
#[allow(clippy::too_many_lines)]
fn body(fx: &mut Fx<'_>, lines: &[&str], ret: &str, out: &mut String) -> Result<(), String> {
    let mut frames: Vec<Frame> = vec![Frame::Plain];
    let lanes = fx.name("LANES");
    // Where the line before was printed, for the statements its expressions hoisted; the braces of a block skipped.
    let mut mark = 0usize;
    let mut skip = 0i32;
    let mut matches = 0u32;
    // The labels of the loops met, a jump's word one past its place.
    let mut labels: Vec<String> = Vec::new();
    for raw in lines {
        let pre = fx.take_pre();
        if !pre.is_empty() {
            let line = &out[mark..];
            if line.starts_with('}') || line.starts_with("while") {
                return Err(format!("as UKL: a test hoisted before `{}`", line.lines().next().unwrap_or("")));
            }
            out.insert_str(mark, &pre);
        }
        mark = out.len();
        // A walk's stop as its constructors' calls.
        let stopped = raw
            .trim()
            .replace("Stop::At(Entry { i, e, depth, st })", "ukl_step_at(i, e, depth, st)")
            .replace("Stop::Read(Entry { i, e, depth, st })", "ukl_step_read(i, e, depth, st)")
            .replace("Stop::Done(Ok(()))", "ukl_step_ok()")
            .replace("Stop::Done(Err(", "ukl_step_err((");
        let l = stopped.as_str();
        let why = |e: String| format!("as UKL: `{l}`: {e}");
        if skip > 0 {
            skip += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            continue;
        }
        if l.is_empty() || l.starts_with("debug_assert") || l.starts_with("let _ = ") {
            continue;
        }
        // A `match` of a result as a value: its error's arm returns, its value's is the target's.
        if let Some(Frame::ResMatch(_, r)) = frames.last() {
            let r = r.clone();
            if let Some(v) = l.strip_prefix("Ok(").and_then(|x| x.split_once(") => ")) {
                if v.1.trim_end_matches(',') != v.0 {
                    return Err(why("an `Ok` arm that is not its value".into()));
                }
                continue;
            }
            if let Some((x, rest)) = l.strip_prefix("Err(").and_then(|x| x.split_once(") => ")) {
                let stmt = statement(fx, rest.trim_end_matches(',')).map_err(why)?;
                let _ = writeln!(out, "if (!{r}.ok) {{\nuint32_t {x} = {r}.v;\n{stmt}\n}}");
                continue;
            }
        }
        if let Some((target, x)) = l.strip_suffix(" {").and_then(|r| r.split_once(" = match ")) {
            let e = parse(x).map_err(why)?;
            let r = fx.fresh();
            let _ = writeln!(out, "{}R {r} = {};", fx.p, fx.c(&e).map_err(why)?);
            frames.push(Frame::ResMatch(target.into(), r));
            continue;
        }
        // A labelled loop's `continue`: the innermost loop's own, else the jump word set and each loop left up to it.
        if let Some(label) = l.strip_prefix("continue '").and_then(|r| r.strip_suffix(';')) {
            let inner = frames.iter().rev().find_map(|f| if let Frame::Loop(x) = f { Some(x.clone()) } else { None }).ok_or_else(|| why("a `continue` outside a loop".into()))?;
            if inner.as_deref() == Some(label) {
                out.push_str("continue;\n");
            } else {
                let id = labels.iter().position(|x| x == label).ok_or_else(|| why("a label not open".into()))? + 1;
                let _ = writeln!(out, "jmp_ = {id}u;\nbreak;");
            }
            continue;
        }
        // The token pass's answer, where the walk's `Out` keeps none: the walk reads the token itself. Where it keeps
        // them, its `known` takes the record and gives the token's result.
        if l.starts_with("if let Some(t) = d.known(") {
            if fx.known {
                let o = fx.out.clone();
                // The library's: 0 none, 1 the token's end, 2 the byte it is refused at.
                let _ = writeln!(out, "{{\nuint32_t kv_ = 0u, kk_ = {o}_known(d, starts, ip, &kv_);\nif (kk_ == 1u)\nreturn {p}ok(kv_);\nif (kk_ == 2u)\nreturn {p}err(kv_);\n}}", p = fx.p);
            }
            skip = 1;
            continue;
        }
        // The token pass's answer of a token of two nodes at most (`short`), where the walk's `Out` keeps the answers:
        // the library's 1 (its end and nodes) or 0. Where it keeps none, the block is left out.
        if let Some(arg) = l.strip_prefix("if let Some((te, tn)) = d.short(").and_then(|r| r.strip_suffix(") {")) {
            if fx.known {
                let o = fx.out.clone();
                let _ = writeln!(out, "uint32_t te = 0u, tn = 0u;\nif ({o}_short(d, starts, {}, &te, &tn)) {{", fx.c(&parse(arg).map_err(why)?).map_err(why)?);
                frames.push(Frame::Plain);
                fx.scopes.push(Vec::new());
                fx.declare("te", Ty::U32);
                fx.declare("tn", Ty::U32);
            } else {
                skip = 1;
            }
            continue;
        }
        // A `match`'s arms.
        if let Some(Frame::Match(v, armed)) = frames.last() {
            let (v, armed) = (v.clone(), *armed);
            if l != "}" && !l.starts_with("//") {
                let (pat, rest) = l.split_once(" => ").ok_or_else(|| why("an arm".into()))?;
                let (pat, guard) = match pat.split_once(" if ") {
                    Some((p, g)) => (p, Some(g)),
                    None => (pat, None),
                };
                let mut cond = if pat == "_" {
                    None
                } else if let Some(x) = pat.strip_prefix("Some(").and_then(|r| r.strip_suffix(')')) {
                    if armed {
                        return Err(why("a `Some` arm after the first".into()));
                    }
                    let _ = writeln!(out, "uint32_t {x} = {v};");
                    fx.declare(x, Ty::U32);
                    Some(format!("({v} != UKL_NONE)"))
                } else {
                    Some(fx.c(&parse(&format!("matches!({v}, {pat})")).map_err(why)?).map_err(why)?)
                };
                if let Some(g) = guard {
                    let g = fx.c(&parse(g).map_err(why)?).map_err(why)?;
                    cond = Some(match cond {
                        Some(c) => format!("({c} && {g})"),
                        None => g,
                    });
                }
                let head = match (&cond, armed) {
                    (Some(c), false) => format!("if ({c})"),
                    (Some(c), true) => format!("else if ({c})"),
                    (None, false) => String::new(),
                    (None, true) => "else".into(),
                };
                if let Some(Frame::Match(_, a)) = frames.last_mut() {
                    *a = true;
                }
                if rest == "{" {
                    let _ = writeln!(out, "{head} {{");
                    frames.push(Frame::Arm(false));
                    fx.scopes.push(Vec::new());
                } else if let Some(label) = rest.strip_prefix('\'').and_then(|r| r.strip_suffix(": loop {")) {
                    let _ = writeln!(out, "{head} {{\nwhile (true) {{");
                    frames.push(Frame::Arm(true));
                    fx.scopes.push(Vec::new());
                    if !labels.iter().any(|x| x == label) {
                        labels.push(label.into());
                    }
                    frames.push(Frame::Loop(Some(label.into())));
                    fx.scopes.push(Vec::new());
                } else if rest == "unreachable!()," {
                    let _ = writeln!(out, "{head} {{}}");
                } else if rest == "{}" {
                    let _ = writeln!(out, "{head} {{}}");
                } else {
                    let x = rest.strip_suffix(',').ok_or_else(|| why("an arm's end".into()))?;
                    let stmt = if x.starts_with("return ") || x.starts_with("continue") || x.starts_with("break") {
                        statement(fx, x).map_err(why)?
                    } else {
                        format!("return {};", fx.c(&parse(x).map_err(why)?).map_err(why)?)
                    };
                    let _ = writeln!(out, "{head} {{\n{stmt}\n}}");
                }
                continue;
            }
        }
        if l.starts_with("//") {
            let _ = writeln!(out, "{l}");
            continue;
        }
        // The block's ends.
        if l == "}" || l == "};" || l == "})" || l == "}," {
            let f = frames.pop().ok_or_else(|| why("a brace too many".into()))?;
            if !matches!(f, Frame::Fields(..) | Frame::ResMatch(..)) {
                fx.scopes.pop();
            }
            match f {
                Frame::Fields(_, after) => {
                    let _ = writeln!(out, "{after}");
                }
                Frame::ResMatch(target, r) => {
                    let _ = writeln!(out, "{target} = {r}.v;");
                }
                Frame::Loop(_) => {
                    out.push_str("}\n");
                    // A jump past it: taken by the loop it names, else on out.
                    if !labels.is_empty() {
                        match frames.iter().rev().find_map(|f| if let Frame::Loop(x) = f { Some(x.clone()) } else { None }) {
                            Some(Some(outer)) => {
                                let id = labels.iter().position(|x| *x == outer).map_or(0, |k| k + 1);
                                let _ = writeln!(out, "if (jmp_ != 0u) {{\nif (jmp_ == {id}u) {{\njmp_ = 0u;\ncontinue;\n}}\nbreak;\n}}");
                            }
                            Some(None) => out.push_str("if (jmp_ != 0u)\nbreak;\n"),
                            None => {}
                        }
                    }
                    // A loop that was its arm's body: the arm too.
                    if l == "}," && matches!(frames.last(), Some(Frame::Arm(true))) {
                        frames.pop();
                        fx.scopes.pop();
                        out.push_str("}\n");
                    }
                }
                _ => out.push_str("}\n"),
            }
            continue;
        }
        if let Some(Frame::Fields(target, _)) = frames.last() {
            let (f, v) = l.trim_end_matches(',').split_once(": ").ok_or_else(|| why("a field without its value".into()))?;
            let v = parse(v).map_err(why)?;
            let _ = writeln!(out, "{target}.{f} = {};", fx.c(&v).map_err(why)?);
            continue;
        }
        if l == "{" {
            frames.push(Frame::Plain);
            fx.scopes.push(Vec::new());
            out.push_str("{\n");
            continue;
        }
        if l == "} else {" {
            fx.scopes.pop();
            fx.scopes.push(Vec::new());
            out.push_str("} else {\n");
            continue;
        }
        if l == "continue;" || l == "break;" {
            let _ = writeln!(out, "{l}");
            continue;
        }
        if l == "loop {" {
            out.push_str("while (true) {\n");
            frames.push(Frame::Loop(None));
            fx.scopes.push(Vec::new());
            continue;
        }
        if let Some(label) = l.strip_prefix('\'').and_then(|r| r.strip_suffix(": loop {")) {
            if labels.is_empty() {
                out.push_str("uint32_t jmp_ = 0u;\n");
            }
            if !labels.iter().any(|x| x == label) {
                labels.push(label.into());
            }
            out.push_str("while (true) {\n");
            frames.push(Frame::Loop(Some(label.into())));
            fx.scopes.push(Vec::new());
            continue;
        }
        if let Some(x) = l.strip_prefix("match ").and_then(|r| r.strip_suffix(" {")) {
            let e = parse(x).map_err(why)?;
            let v = format!("m{matches}_");
            matches += 1;
            let _ = writeln!(out, "{{\n{} {v} = {};", fx.ty(&e).c(fx.p), fx.c(&e).map_err(why)?);
            frames.push(Frame::Match(v, false));
            fx.scopes.push(Vec::new());
            continue;
        }
        if let Some(x) = l.strip_prefix("return ").and_then(|r| r.strip_suffix(';')) {
            let _ = writeln!(out, "return {};", fx.c(&parse(x).map_err(why)?).map_err(why)?);
            continue;
        }
        // Two values bound at once: a pair's, or the bytes' marks (`marks`).
        if let Some((lhs, rhs)) = l.strip_prefix("let ").unwrap_or(l).split_once(" = ").filter(|(lhs, _)| lhs.starts_with('(')) {
            let names: Vec<&str> = lhs.trim_matches(|c| c == '(' || c == ')').split(", ").map(|n| n.strip_prefix("mut ").unwrap_or(n)).collect();
            let rhs = rhs.strip_suffix(';').ok_or_else(|| why("a pair without its `;`".into()))?;
            let e = parse(rhs).map_err(why)?;
            match e {
                E::Call(f, args) if matches!(&*f, E::Id(n) if n == "marks") && args.len() == 4 && names.len() == 2 => {
                    for n in &names {
                        if l.starts_with("let ") && !fx.in_this_scope(n) {
                            let _ = writeln!(out, "uint32_t {n};");
                            fx.declare(n, Ty::U32);
                        }
                    }
                    let a = args.iter().map(|a| fx.c(a)).collect::<Result<Vec<_>, _>>().map_err(why)?;
                    let _ = writeln!(out, "ukl_b32_marks({} + {}, {}, {}, &{}, &{});", a[0], a[1], a[2], a[3], names[0], names[1]);
                }
                E::Tuple(vals) if vals.len() == names.len() => {
                    let cs = vals.iter().map(|v| fx.c(v)).collect::<Result<Vec<_>, _>>().map_err(why)?;
                    for ((n, v), c) in names.iter().zip(&vals).zip(&cs) {
                        if fx.in_this_scope(n) || !l.starts_with("let ") {
                            let _ = writeln!(out, "{n} = {c};");
                        } else {
                            let t = fx.ty(v);
                            let _ = writeln!(out, "{} {n} = {c};", t.c(fx.p));
                            fx.declare(n, t);
                        }
                    }
                }
                _ => return Err(why("a pair the printer does not take".into())),
            }
            continue;
        }
        // A struct's value: the function's, a lane's end, or the pass's end with its verdict.
        if l == "Carries {" {
            let c = fx.name("Carries");
            match ret {
                "ends" => frames.push(Frame::Fields("ends_out[l]".into(), String::new())),
                _ => {
                    let _ = writeln!(out, "{c} r_;");
                    frames.push(Frame::Fields("r_".into(), "return r_;".into()));
                }
            }
            continue;
        }
        if let Some(v) = l.strip_prefix("(").and_then(|r| r.strip_suffix(", Carries {")) {
            let v = parse(v).map_err(why)?;
            frames.push(Frame::Fields("(*end_out)".into(), format!("return {};", fx.c(&v).map_err(why)?)));
            continue;
        }
        if l == "core::array::from_fn(|l| {" {
            frames.push(Frame::Plain);
            fx.scopes.push(vec![("l".into(), Ty::U32)]);
            let _ = writeln!(out, "for (uint32_t l = 0u; l < {lanes}; l++) {{");
            continue;
        }
        if let Some(r) = l.strip_prefix("const ") {
            let (n, v) = r.split_once(": ").and_then(|(n, r)| r.split_once(" = ").map(|(_, v)| (n, v))).ok_or_else(|| why("a constant".into()))?;
            let v = v.trim_end_matches(';');
            let e = parse(v).map_err(why)?;
            let c = fx.c(&e).map_err(why)?;
            let t = fx.ty(&e);
            fx.consts.insert(n.into(), (c, t));
            continue;
        }
        if let Some(r) = l.strip_prefix("for ").and_then(|r| r.strip_suffix(" {")) {
            let (v, range) = r.split_once(" in ").ok_or_else(|| why("a loop".into()))?;
            let (a, b) = range.split_once("..").ok_or_else(|| why("a loop's range".into()))?;
            let (a, b) = (parse(a).map_err(why)?, parse(b).map_err(why)?);
            let _ = writeln!(out, "for (uint32_t {v} = {}; {v} < {}; {v}++) {{", fx.c(&a).map_err(why)?, fx.c(&b).map_err(why)?);
            frames.push(Frame::Loop(None));
            fx.scopes.push(vec![(v.into(), Ty::U32)]);
            continue;
        }
        if let Some(r) = l.strip_prefix("while let Some(").and_then(|r| r.strip_suffix(" {")) {
            let (v, x) = r.split_once(") = ").ok_or_else(|| why("a `while let`".into()))?;
            let x = fx.c(&parse(x).map_err(why)?).map_err(why)?;
            let _ = writeln!(out, "while ({x} != UKL_NONE) {{\nuint32_t {v} = {x};");
            frames.push(Frame::Loop(None));
            fx.scopes.push(vec![(v.into(), Ty::U32)]);
            continue;
        }
        if let Some(c) = l.strip_prefix("while ").and_then(|r| r.strip_suffix(" {")) {
            let _ = writeln!(out, "while ({}) {{", fx.c(&parse(c).map_err(why)?).map_err(why)?);
            frames.push(Frame::Loop(None));
            fx.scopes.push(Vec::new());
            continue;
        }
        if let Some(c) = l.strip_prefix("if ").and_then(|r| r.strip_suffix(" {")) {
            let _ = writeln!(out, "if ({}) {{", fx.c(&parse(c).map_err(why)?).map_err(why)?);
            frames.push(Frame::Plain);
            fx.scopes.push(Vec::new());
            continue;
        }
        if let Some(c) = l.strip_prefix("} else if ").and_then(|r| r.strip_suffix(" {")) {
            fx.scopes.pop();
            fx.scopes.push(Vec::new());
            let _ = writeln!(out, "}} else if ({}) {{", fx.c(&parse(c).map_err(why)?).map_err(why)?);
            continue;
        }
        // `x = (0..l).find(|&k| c);`: the first `k` below `l` where `c` holds, else none.
        if let Some((x, r)) = l.split_once(" = (0..") {
            let (bound, r) = r.split_once(").find(|&").ok_or_else(|| why("a search".into()))?;
            let (k, c) = r.split_once("| ").ok_or_else(|| why("a search's test".into()))?;
            let c = c.strip_suffix(");").ok_or_else(|| why("a search's end".into()))?;
            let x = fx.c(&parse(x).map_err(why)?).map_err(why)?;
            let bound = fx.c(&parse(bound).map_err(why)?).map_err(why)?;
            fx.scopes.push(vec![(k.into(), Ty::U32)]);
            let c = fx.c(&parse(c).map_err(why)?).map_err(why)?;
            fx.scopes.pop();
            let _ = writeln!(out, "{x} = UKL_NONE;\nfor (uint32_t {k} = 0u; {k} < {bound}; {k}++) {{\nif ({c}) {{\n{x} = {k};\nbreak;\n}}\n}}");
            continue;
        }
        if let Some(r) = l.strip_prefix("let ") {
            let r = r.strip_prefix("mut ").unwrap_or(r);
            let (lhs, rhs) = r.split_once(" = ").ok_or_else(|| why("a `let` without its value".into()))?;
            let (name, annot) = match lhs.split_once(": ") {
                Some((n, t)) => (n, Some(t)),
                None => (lhs, None),
            };
            // A block's value.
            if rhs == "{" {
                let t = if fx.lane { Ty::Lm } else { Ty::U64 };
                let _ = writeln!(out, "{} {name};\n{{", t.c(fx.p));
                fx.declare(name, t);
                frames.push(Frame::Value(name.into()));
                fx.scopes.push(Vec::new());
                continue;
            }
            let rhs = rhs.strip_suffix(';').ok_or_else(|| why("a `let` without its `;`".into()))?;
            // A block of the padded source, where it lies.
            if annot == Some("&[u8; 64]") || annot == Some("&[u8; BYTES]") {
                let (from, _) = rhs.strip_prefix("src[").and_then(|r| r.split_once("..")).ok_or_else(|| why("a block's bytes".into()))?;
                let from = fx.c(&parse(from).map_err(why)?).map_err(why)?;
                let src = E::Id("src".into());
                if fx.ty(&src) == Ty::Off8 {
                    let _ = writeln!(out, "UKL_GLOBAL const uint8_t* {name} = ((UKL_GLOBAL const uint8_t*)blk) + ({} + {from});", fx.c(&src).map_err(why)?);
                } else {
                    let _ = writeln!(out, "UKL_GLOBAL const uint8_t* {name} = src + {from};");
                }
                fx.declare(name, Ty::Ptr("UKL_GLOBAL const uint8_t*".into()));
                continue;
            }
            // A lane's: none yet.
            if let Some(n) = annot.and_then(|a| a.strip_prefix("[Option<usize>; ")).and_then(|a| a.strip_suffix(']')) {
                let n = fx.c(&parse(n).map_err(why)?).map_err(why)?;
                let _ = writeln!(out, "uint32_t {name}[{n}];\nfor (uint32_t i_ = 0u; i_ < {n}; i_++)\n{name}[i_] = UKL_NONE;");
                fx.declare(name, Ty::Arr(Box::new(Ty::U32)));
                continue;
            }
            // `[x; n]`: an array of `x`.
            if let Some((x, n)) = rhs.strip_prefix('[').and_then(|r| r.strip_suffix(']')).and_then(|r| r.split_once("; ")) {
                let (x, n) = (parse(x).map_err(why)?, parse(n).map_err(why)?);
                let t = fx.ty(&x);
                let (xc, nc) = (fx.c(&x).map_err(why)?, fx.c(&n).map_err(why)?);
                let _ = writeln!(out, "{} {name}[{nc}];\nfor (uint32_t i_ = 0u; i_ < {nc}; i_++)\n{name}[i_] = {xc};", t.c(fx.p));
                fx.declare(name, Ty::Arr(Box::new(t)));
                continue;
            }
            let e = parse(rhs).map_err(why)?;
            let t = match annot {
                Some(a) => param_ty(a).map_err(why)?,
                None => fx.ty(&e),
            };
            if let Some(st) = fx.uni_assign(name, &t, "=", &e).map_err(why)? {
                if !fx.in_this_scope(name) {
                    fx.declare(name, t);
                }
                let _ = writeln!(out, "{st}");
                continue;
            }
            let c = fx.c(&e).map_err(why)?;
            if fx.in_this_scope(name) {
                let _ = writeln!(out, "{name} = {c};");
            } else {
                let _ = writeln!(out, "{} {name} = {c};", t.c(fx.p));
                fx.declare(name, t);
            }
            // The SIMD group's pass: a lane's block loaded, its rounds beside it (`<ukl/warp.h>`'s `ukl_g_rounds`: the
            // step's bytes a byte a lane, where `UKL_L_BALLOT`), for its compares and classes.
            if fx.uni_on && fx.ty(&E::Id(name.into())) == Ty::L {
                if let E::Call(f, args) = &e {
                    if let (E::Path(m, n), [E::Id(b)]) = (&**f, args.as_slice()) {
                        if m == "s" && n == "load" {
                            let r = format!("{name}_rounds");
                            let _ = writeln!(out, "UklL {r} = ukl_g_rounds(blk, {b}, lane, {name});");
                            fx.declare(&r, Ty::L);
                        }
                    }
                }
            }
            continue;
        }
        // A statement: `unsafe { … };` is its call.
        let s = l.strip_prefix("unsafe { ").and_then(|r| r.strip_suffix(" };")).map_or_else(|| l.to_string(), |r| format!("{r};"));
        if s.ends_with(';') {
            let st = statement(fx, &s).map_err(why)?;
            let _ = writeln!(out, "{st}");
            continue;
        }
        // A block's value: its variable's.
        if let Some(Frame::Value(v)) = frames.last() {
            let e = parse(l).map_err(why)?;
            let _ = writeln!(out, "{v} = {};", fx.c(&e).map_err(why)?);
            continue;
        }
        // The function's value.
        if frames.len() == 1 {
            let e = parse(l).map_err(why)?;
            let c = fx.c(&e).map_err(why)?;
            if ret == "void" {
                let _ = writeln!(out, "{c};");
            } else {
                let _ = writeln!(out, "return {c};");
            }
            continue;
        }
        return Err(why("a line the printer does not take".into()));
    }
    let pre = fx.take_pre();
    out.insert_str(mark, &pre);
    if frames.len() != 1 {
        return Err(format!("as UKL: {} blocks left open", frames.len() - 1));
    }
    Ok(())
}

/// One statement (`s`, its `;` with it): an assignment, a `return`, a `continue` or `break`, or a call.
fn statement(fx: &Fx<'_>, s: &str) -> Result<String, String> {
    let s = s.strip_suffix(';').unwrap_or(s);
    if s == "continue" || s == "break" {
        return Ok(format!("{s};"));
    }
    if let Some(x) = s.strip_prefix("return ") {
        return Ok(format!("return {};", fx.c(&parse(x)?)?));
    }
    let toks = lex(s)?;
    let at = toks.iter().position(|t| matches!(t, Tok::P(p) if ["=", "+=", "-=", "|=", "&=", "^=", "<<=", ">>=", "*="].contains(p)));
    Ok(match at {
        Some(k) => {
            let Tok::P(op) = toks[k] else { unreachable!("an assignment") };
            let mut p = Parser { t: toks[..k].to_vec(), i: 0 };
            let lhs = p.expr(0)?;
            let mut q = Parser { t: toks[k + 1..].to_vec(), i: 0 };
            let rhs = q.expr(0)?;
            if p.i != p.t.len() || q.i != q.t.len() {
                return Err("an assignment the printer does not take".into());
            }
            if let E::Id(n) = &lhs {
                let t = fx.var(n).cloned().unwrap_or(Ty::U32);
                if let Some(st) = fx.uni_assign(n, &t, op, &rhs)? {
                    return Ok(st);
                }
            }
            if let E::Index(a, k) = &lhs
                && let Ty::Via(v) = fx.ty(a)
            {
                if op != "=" {
                    return Err(format!("`{op}` to a kept array the printer does not take"));
                }
                return Ok(format!("{v}_set({}, {}, {});", fx.c(a)?, fx.c(k)?, fx.c(&rhs)?));
            }
            format!("{} {op} {};", fx.c(&lhs)?, fx.c(&rhs)?)
        }
        None => format!("{};", fx.c(&parse(s)?)?),
    })
}

/// The text of the item that starts at line `at` (its signature) to its closing brace at the line's start.
fn item<'a, 'b>(lines: &'b [&'a str], at: usize) -> Result<&'b [&'a str], String> {
    // Its braces counted, outside comments and strings.
    let mut depth = 0i32;
    for (k, l) in lines.iter().enumerate().skip(at) {
        let code = l.split("//").next().unwrap_or("");
        let mut in_str = false;
        for ch in code.chars() {
            match ch {
                '"' => in_str = !in_str,
                '{' if !in_str => depth += 1,
                '}' if !in_str => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 && k > at {
            return Ok(&lines[at + 1..k]);
        }
    }
    Err("an item without its end".into())
}

/// Tier 1's Rust (`rust`, as `bitlex_lex_rust` writes it) as UKL: its tables, its `Carries`, its passes' functions and
/// their kernels, each name prefixed with `p`.
pub fn tier1(rust: &str, p: &str) -> Result<String, String> {
    let (rust, classes) = byte_classes(rust, p)?;
    let lines: Vec<&str> = rust.lines().collect();
    let mut names: HashMap<String, String> = HashMap::new();
    let mut returns: HashMap<String, Ty> = HashMap::new();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// Generated by native/crates/compiler/src/bitlex_lex_rust/ukl.rs from tier 1's Rust: NEVER edit this file by hand; change the generator and write it again\n// (RERAIL_BLESS=1). Tier 1's warp passes\n// as UKL: a SIMD group a chunk, a block of `UKL_LANE_BITS` bytes a lane (16, 32 or 64: `<ukl/lane.h>`; the Rust's `w16`,\n// `w32` and `w64` are one text), a launch a phase (decision 0726).\n\n#pragma once\n#include <ukl/memory.h>\n#include <ukl/warp.h>\n"
    );
    // The constants, the tables and the carries.
    let mut fields: Vec<String> = Vec::new();
    let (mut lanes, mut types) = (None, None);
    for (k, l) in lines.iter().enumerate() {
        if let Some(r) = l.strip_prefix("pub const ").and_then(|r| r.strip_suffix(';')) {
            // The counts (the names' and the like are the host's).
            let Some((n, v)) = r.split_once(": usize = ") else { continue };
            if v.parse::<u32>().is_ok() {
                names.insert(n.into(), format!("{p}{n}"));
                let _ = writeln!(out, "#define {p}{n} {v}u");
                match n {
                    "LANES" => lanes = Some(v.to_string()),
                    "TYPES" => types = Some(v.to_string()),
                    _ => {}
                }
            }
        } else if let Some(r) = l.strip_prefix("static ").and_then(|r| r.strip_suffix("];")) {
            let (n, r) = r.split_once(": [u8; ").ok_or_else(|| format!("tier 1 as UKL: a table `{n}`", n = &l[..l.len().min(40)]))?;
            let (len, vals) = r.split_once("] = [").ok_or("tier 1 as UKL: a table's bytes")?;
            names.insert(n.into(), format!("{p}{n}"));
            let _ = writeln!(out, "UKL_TABLE uint8_t {p}{n}[{len}] = {{{vals}}};");
        } else if *l == "pub struct Carries {" {
            for f in item(&lines, k)? {
                let f = f.trim().strip_prefix("pub ").and_then(|f| f.strip_suffix(": u64,")).ok_or_else(|| format!("tier 1 as UKL: a carry `{f}`"))?;
                fields.push(f.into());
            }
        }
    }
    let (Some(_), Some(_)) = (lanes, types) else { return Err("tier 1 as UKL: no LANES or TYPES".into()) };
    if fields.is_empty() {
        return Err("tier 1 as UKL: no carries".into());
    }
    names.insert("Carries".into(), format!("{p}Carries"));
    let _ = writeln!(out, "\ntypedef struct {p}Carries {{");
    for f in &fields {
        let _ = writeln!(out, "    uint64_t {f};");
    }
    let _ = writeln!(out, "}} {p}Carries;\n");
    // Each class a block's test reads, of its bytes (`byte_classes`).
    for (name, body) in &classes {
        names.insert(name.clone(), format!("{p}{name}"));
        returns.insert(name.clone(), Ty::Lm);
        out.push_str(body);
    }
    // The functions of the passes, in their order.
    let wanted = ["lane_carries", "write_exact", "write_numbers", "write_none", "put_line", "stage1_carry_w", "stage1_from_w"];
    for f in wanted {
        names.insert(f.into(), format!("{p}{f}"));
    }
    // A lane's bytes (`rerail_simd8::lane16`'s `BYTES` and the like): `<ukl/lane.h>`'s, by `UKL_LANE_BITS`.
    names.insert("BYTES".into(), "UKL_LANE_BYTES".into());
    returns.insert("lane_carries".into(), Ty::Carries);
    // Pass 2 three times: a thread's span's (`stage1_from_w`, the counts and the writes), the SIMD group's
    // (`stage1_from_g`, the writes, a block a lane, each step's runs staged and written out together: `ukl_g_put_*`),
    // and a thread's span's with its records into its ring in threadgroup memory (`stage1_from_l`, `ukl_ring_put_exact`:
    // `<ukl/lex_run.h>` writes the group's rings out together).
    let mut blk_fns = std::collections::HashSet::new();
    let class_names: std::collections::HashSet<String> = classes.iter().map(|(n, _)| n.clone()).collect();
    let variants = [("stage1_from_w", "stage1_from_g", "ukl_g_"), ("stage1_from_w", "stage1_from_l", "ukl_w_")];
    for (f, fname, warp) in wanted.iter().map(|&f| (f, f, "ukl_w_")).chain(variants) {
        let local = fname.ends_with("_l");
        let at = lines
            .iter()
            .position(|l| (l.starts_with("fn ") || l.starts_with("pub fn ") || l.starts_with("unsafe fn ") || l.starts_with("pub unsafe fn ")) && l.contains(&format!("fn {f}(")))
            .ok_or_else(|| format!("tier 1 as UKL: no `{f}`"))?;
        let sig = lines[at];
        // Its parameters: to the parenthesis that closes the first; then its return type.
        let open = sig.find('(').ok_or("tier 1 as UKL: a signature")?;
        let mut d = 0;
        let close = sig[open..]
            .char_indices()
            .find(|&(_, ch)| {
                d += match ch {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                d == 0
            })
            .map(|(k, _)| open + k)
            .ok_or("tier 1 as UKL: a signature's end")?;
        let ps = &sig[open + 1..close];
        let rett = sig[close..].strip_prefix(") -> ").map(|r| r.trim_end_matches(" {"));
        let mut params: Vec<(String, Ty)> = Vec::new();
        // Its parameters (split at the commas outside brackets).
        let mut depth = 0;
        let mut cur = String::new();
        let mut parts = Vec::new();
        for ch in ps.chars() {
            match ch {
                '[' | '(' | '<' => depth += 1,
                ']' | ')' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(ch);
        }
        parts.push(cur);
        for part in parts {
            let part = part.trim();
            let part = part.strip_prefix("mut ").unwrap_or(part);
            let (n, t) = part.split_once(": ").ok_or_else(|| format!("tier 1 as UKL: a parameter `{part}`"))?;
            let ty = if local && (n == "si" || n == "starts") { Ty::Ptr("UKL_LOCAL uint32_t*".into()) } else { param_ty(t)? };
            params.push((n.into(), ty));
        }
        let (cret, kind) = match rett {
            None => ("void".to_string(), "void"),
            Some("Carries") => (format!("{p}Carries"), "value"),
            Some(r) if r.starts_with("[Carries;") => {
                params.push(("ends_out".into(), Ty::Ptr(format!("UKL_PRIVATE {p}Carries*"))));
                ("void".to_string(), "ends")
            }
            Some("(bool, Carries)") => {
                params.push(("end_out".into(), Ty::Ptr(format!("UKL_PRIVATE {p}Carries*"))));
                ("bool".to_string(), "verdict")
            }
            Some(r) => return Err(format!("tier 1 as UKL: a return type `{r}`")),
        };
        if fname == "stage1_from_g" {
            params.push(("uni".into(), Ty::Ptr("UKL_LOCAL uint32_t*".into())));
            // Its SIMD group's stage of a step's records (`<ukl/warp.h>`'s `ukl_g_put_exact`).
            params.push(("gst".into(), Ty::Ptr("UKL_LOCAL uint32_t*".into())));
        }
        // Its parts of the batch's block (the source, the records, the types' lists, the line index's words): offsets
        // in it, the block first.
        for (_, t) in params.iter_mut() {
            *t = match &*t {
                Ty::Ptr(c) if c == "UKL_GLOBAL const uint8_t*" => Ty::Off8,
                Ty::Ptr(c) if c == "UKL_GLOBAL uint32_t*" => Ty::Off32,
                Ty::Lists => Ty::OffLists,
                t => t.clone(),
            };
        }
        if params.iter().any(|(_, t)| matches!(t, Ty::Off8 | Ty::Off32 | Ty::OffLists)) {
            params.insert(0, ("blk".into(), Ty::Ptr("UKL_GLOBAL uint32_t*".into())));
            blk_fns.insert(format!("{p}{fname}"));
        }
        let plist = params.iter().map(|(n, t)| format!("{} {n}", t.c(p))).collect::<Vec<_>>().join(", ");
        let _ = writeln!(out, "UKL_INLINE {cret} {p}{fname}({plist})\n{{");
        let lane = f == "stage1_carry_w" || f == "stage1_from_w";
        let mut fx = Fx { p, names: &names, returns: &returns, scopes: vec![params], consts: HashMap::new(), pre: Default::default(), tmp: Default::default(), known: false, out: String::new(), recs: None, lane, warp, uni_on: fname == "stage1_from_g", blk_fns: &blk_fns, classes: &class_names, uni: Default::default(), raw: Default::default() };
        // The group pass's uniform parameters: their slots, from their values.
        let mut text = String::new();
        if fx.uni_on {
            text.push_str("UKL_UNI_BEGIN\n");
            let ps: Vec<(String, Ty)> = fx.scopes[0].clone();
            for (n, t) in ps {
                if let Some(st) = fx.uni_assign(&n, &t, "=", &E::Id(n.clone()))? {
                    text.push_str(&st);
                    text.push('\n');
                }
            }
        }
        body(&mut fx, item(&lines, at)?, kind, &mut text)?;
        out.push_str(&text);
        out.push_str("}\n\n");
        if fx.uni_on {
            let _ = writeln!(out, "// The group pass's uniform words' slots.\n#define UKL_T1_UNI_N {}u\n", fx.uni.borrow().len());
        }
    }
    // The program (`<ukl/lex_run.h>`): its hooks, from the passes, and its kernels.
    let c = format!("{p}Carries");
    let lane_of = fields.iter().enumerate().map(|(k, f)| format!("((uint32_t)(e[l].{f} & 1u) << {k}u)")).collect::<Vec<_>>().join(" | ");
    let _ = write!(
        out,
        r#"#define UKL_LEX_LANES {p}LANES
#define UKL_LEX_TYPES {p}TYPES
#define UKL_LEX_CARRIES {p}Carries
#include <ukl/lex_run.h>

// Entry lane `lane`'s carries (`lane_carries`).
UKL_INLINE {c} ukl_lex_entry(uint32_t lane) {{ return {p}lane_carries(lane); }}

// Pass 2 (`stage1_from_l`) of blocks `from..to` from carries `e` (its end there after): its records into this thread's
// ring `ring` (`UKL_LEX_RING` words), each type's records' numbers at `types`; whether it refuses.
UKL_INLINE bool ukl_lex_from_l(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, UKL_PRIVATE {c}* e, UKL_PRIVATE uint32_t* at,
                               UKL_LOCAL uint32_t* ring, uint32_t types, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg)
{{
    {c} end;
    bool refused = {p}stage1_from_l(blk, src, n, from, to, 0u, *e, at, ring, types, true, lines, shape, tokens, lg, &end);
    *e = end;
    return refused;
}}

// The carries' pass (`stage1_carry_w`) of a span (blocks `from..to`): its map, each entry lane's end lane (`lane_of`),
// 4 bits an entry lane.
UKL_INLINE uint32_t ukl_lex_carry(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to)
{{
    {c} e[{p}LANES];
    {p}stage1_carry_w(blk, src, n, from, to, 0u, e);
    uint32_t map = 0u;
    for (uint32_t l = 0u; l < {p}LANES; l++)
        map |= ({lane_of}) << (4u * l);
    return map;
}}

// Pass 2 (`stage1_from_w`) of a span, from entry lane `lane` (`lane_carries`): its counts from `at` on, its records and
// its types' written where `write`; whether it refuses.
UKL_INLINE bool ukl_lex_from(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, uint32_t lane, UKL_PRIVATE uint32_t* at,
                             uint32_t starts, uint32_t types, bool write, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg)
{{
    {c} end;
    return {p}stage1_from_w(blk, src, n, from, to, 0u, {p}lane_carries(lane), at, starts, types, write, lines, shape, tokens, lg, &end);
}}

// Pass 2 (`stage1_from_g`) of a chunk (blocks `from..to`) as the SIMD group's, a block a lane (lane `sg`), from entry
// lane `lane`: the group's verdict.
UKL_INLINE bool ukl_lex_from_g(UKL_GLOBAL uint32_t* blk, uint32_t src, uint32_t n, uint32_t from, uint32_t to, uint32_t sg, uint32_t lane, UKL_PRIVATE uint32_t* at,
                               uint32_t starts, uint32_t types, bool write, uint32_t lines, UKL_PRIVATE const uint32_t* shape, uint32_t tokens, uint32_t lg, UKL_LOCAL uint32_t* uni,
                               UKL_LOCAL uint32_t* gst)
{{
    {c} end;
    return {p}stage1_from_g(blk, src, n, from, to, sg, {p}lane_carries(lane), at, starts, types, write, lines, shape, tokens, lg, &end, uni, gst);
}}

// The kernels' occupancy where `UKL_T1_RESIDENT` is set (the threads resident on a core, their registers fitting them:
// `UKL_BOUNDS`); none by default.
#ifdef UKL_T1_RESIDENT
#undef UKL_KERNEL_ATTR
#define UKL_KERNEL_ATTR UKL_BOUNDS(UKL_LEX_GROUP, UKL_T1_RESIDENT)
#endif
// Their spills into shared memory where `UKL_T1_SMEM_SPILL` is set (CUDA's, with the bounds); none by default.
#ifdef UKL_T1_SMEM_SPILL
#undef UKL_KERNEL_PROLOGUE
#define UKL_KERNEL_PROLOGUE UKL_SMEM_SPILL
#endif

typedef struct {p}LArgs {{
    uint32_t n;
    uint32_t phase;
}} {p}LArgs;
UKL_REFLECT_STRUCT({p}LArgs, n, phase)

// Tier 1 from the bytes (`<ukl/lex_run.h>`) of a batch's files, a kernel a phase (CARRY, COUNT, and WRITE a span a
// lane, WRITE_G a block a lane or WRITE_L a span a lane through its ring): a SIMD group
// a chunk, a lane a span of it, the grid the widest file's chunks' lanes by the files. File `f`'s row of `files` is
// where its parts lie: in the batch's block `blk`, its source (a byte's offset: the block's sources first, under 4 GiB),
// then its pool, records, types and tokens (words'); its arrivals in `meet` (words': only ever epochs, apart).
// (`args.phase` is the kernel's own.)
UKL_DEFINE_KERNEL(tier1, {p}carry,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_CARRY);
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}

UKL_DEFINE_KERNEL(tier1, {p}count,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_COUNT);
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}

// The masks' shape's (`<ukl/warp.h>`'s `UKL_T1_SHAPE` 2) chunks' first records (`<ukl/lex_run.h>`'s BASES).
UKL_DEFINE_KERNEL(tier1, {p}bases,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_BASES);
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}

UKL_DEFINE_KERNEL(tier1, {p}write,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_WRITE);
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}

UKL_DEFINE_KERNEL(tier1, {p}write_g,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               SHARED,   uint32_t, uni,    UKL_T1_UNI_WORDS,
               SHARED,   uint32_t, gst,    (UKL_T1_STAGE ? UKL_LEX_GROUP * UKL_LANE_BYTES : 1u),
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   ,
               LID0,     uint32_t, lid,    )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_WRITE_G);
    r.uni = uni + (UKL_T1_UNI == 1 ? (lid / UKL_SIMD_WIDTH) * UKL_T1_UNI_N : 0u);
    r.gst = gst + (UKL_T1_STAGE ? (lid / UKL_SIMD_WIDTH) * UKL_SIMD_WIDTH * UKL_LANE_BYTES : 0u);
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}

UKL_DEFINE_KERNEL(tier1, {p}write_l,
               ARGS,     {p}LArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[blk]",
               RWBUFFER, uint32_t, meet,   "[tn]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               SHARED,   uint32_t, stage,  UKL_LEX_STAGE,
               GID0,     uint32_t, gid,    ,
               GID1,     uint32_t, file,   ,
               LID0,     uint32_t, lid,    )
{{
    UklLex r;
    ukl_lex_file(&r, files + 6u * file, blk, meet, UKL_LEX_PH_WRITE_L);
    r.stage = stage + lid * UKL_LEX_RING;
    ukl_lex_thread(&r, gid __UKL_ARGS);
}}
"#
    );
    Ok(out)
}

/// Tier 1's Rust with each class test of a block (`s::to_bitmask(s::test(cP, s::splat(K)))`, `cP` the block's
/// classes by nibble tables `LO_P` and `HI_P`) a test of the class's bytes, a word at a time (`class_P_K(v)`, its C
/// printed here: each run of the bytes a SWAR range or equality in a lane's block, `<ukl/lane.h>`'s `ukl_swar32_*`), and the
/// classifications no test reads gone. The device has no byte shuffle: a nibble table is a loop a byte.
fn byte_classes(rust: &str, p: &str) -> Result<(String, Vec<(String, String)>), String> {
    let table = |n: &str| -> Option<Vec<u8>> {
        let l = rust.lines().find(|l| l.starts_with(&format!("static {n}: [u8; 16] = [")))?;
        let v = l.split_once("= [")?.1.strip_suffix("];")?;
        v.split(", ").map(|x| u8::from_str_radix(x.trim_start_matches("0x"), 16).ok()).collect()
    };
    let mut text = rust.to_string();
    let mut classes: Vec<(String, String)> = Vec::new();
    for c in 0.. {
        let (Some(lo), Some(hi)) = (table(&format!("LO_{c}")), table(&format!("HI_{c}"))) else { break };
        let mut k = 0;
        while let Some(at) = text[k..].find(&format!("s::to_bitmask(s::test(c{c}, s::splat(")) {
            let at = k + at;
            let from = at + format!("s::to_bitmask(s::test(c{c}, s::splat(").len();
            let end = text[from..].find(")))").ok_or("tier 1 as UKL: a class test's end")? + from;
            let bits = u8::from_str_radix(text[from..end].trim_start_matches("0x"), 16).map_err(|_| format!("tier 1 as UKL: a class test `{}`", &text[from..end]))?;
            let name = format!("class_{c}_{bits:02x}");
            if !classes.iter().any(|(n, _)| *n == name) {
                // The class's bytes, in runs.
                let set: Vec<bool> = (0..256usize).map(|b| lo[b & 15] & hi[b >> 4] & bits != 0).collect();
                let mut tests = Vec::new();
                let mut b = 0;
                while b < 256 {
                    if !set[b] {
                        b += 1;
                        continue;
                    }
                    let mut e = b;
                    // A run stays within a half (below 0x80, or from it).
                    while e + 1 < 256 && set[e + 1] && (e + 1) != 0x80 {
                        e += 1;
                    }
                    tests.push(if b == e { format!("ukl_swar32_eq(x, {b:#04x}u)") } else { format!("ukl_swar32_in(x, {b:#04x}u, {e:#04x}u)") });
                    b = e + 1;
                }
                let test = if tests.is_empty() { "0u".to_string() } else { tests.join(" | ") };
                // The same test of a byte, for the group pass's rounds (`<ukl/warp.h>`'s `UKL_L_BALLOT`).
                let btest = byte_test(&set);
                let body = format!("// Bit `i`: byte `i` of the lane's block is of class `c{c} & {bits:#04x}`, its bytes' runs a word at a time.\nUKL_INLINE ukl_lm {p}{name}(UklL v)\n{{\n    UklL a;\n    for (uint32_t j = 0u; j < UKL_LW; j++) {{\n        uint32_t x = v.w[j];\n        a.w[j] = {test};\n    }}\n    return ukl_l_gather_high(a);\n}}\n\n");
                let gbody = format!("// The same, a byte a lane in the SIMD group's rounds where `UKL_L_BALLOT` (`<ukl/warp.h>`).\nUKL_INLINE ukl_lm {p}{name}_g(UklL v, UklL t, uint32_t lane)\n{{\n#if UKL_L_BALLOT\n    ukl_lm m = (ukl_lm)0u;\n    for (uint32_t r = 0u; r < UKL_LANE_BYTES; r++) {{\n        uint32_t x = ukl_g_round_byte(t, r);\n        m = ukl_g_round_take(m, {btest}, r, lane);\n    }}\n    return m;\n#else\n    return {p}{name}(v);\n#endif\n}}\n\n");
                classes.push((name.clone(), body + &gbody));
            }
            text.replace_range(at..end + 3, &format!("{name}(v)"));
            k = at;
        }
        // The classification, where nothing reads it now.
        if !text.contains(&format!("(c{c},")) && !text.contains(&format!("(c{c})")) {
            let line = format!("let c{c} = s::classify(v, &LO_{c}, &HI_{c});");
            text = text.lines().filter(|l| l.trim() != line).map(|l| format!("{l}\n")).collect();
        }
    }
    Ok((text, classes))
}

/// Byte `x`'s test of being in `set` (C, `x` a `uint32_t`): each run a range or an equality.
fn byte_test(set: &[bool]) -> String {
    let mut tests = Vec::new();
    let mut b = 0;
    while b < 256 {
        if !set[b] {
            b += 1;
            continue;
        }
        let mut e = b;
        while e + 1 < 256 && set[e + 1] {
            e += 1;
        }
        tests.push(if b == e { format!("(x == {b:#04x}u)") } else { format!("((x - {b:#04x}u) <= {:#04x}u)", e - b) });
        b = e + 1;
    }
    if tests.is_empty() { "false".to_string() } else { tests.join(" | ") }
}

/// The line where function `f` starts (`fn f(` or `fn f<`).
fn find_fn(lines: &[&str], f: &str) -> Result<usize, String> {
    lines
        .iter()
        .position(|l| {
            let l = l.trim_start_matches("pub ").trim_start_matches("unsafe ");
            l.starts_with(&format!("fn {f}(")) || l.starts_with(&format!("fn {f}<"))
        })
        .ok_or_else(|| format!("as UKL: no `{f}`"))
}

/// Function `f` of `lines` printed as `{name}` (its walk's `Out` the C struct `out`, where it takes one).
fn print_fn(lines: &[&str], f: &str, name: &str, out_c: &str, p: &str, names: &HashMap<String, String>, returns: &HashMap<String, Ty>, out: &mut String) -> Result<(), String> {
    print_fn_via(lines, f, name, out_c, None, p, names, returns, out)
}

/// `print_fn`, the walk's records and its levels' places kept their own way where `via` names their structs (the
/// records' `{x}Recs`, the levels'; `Ty::Via`), tier 1's records then `{x}Lx`, and the walk's `Out` keeping the token
/// pass's answers (`known`).
#[allow(clippy::too_many_arguments)]
fn print_fn_via(lines: &[&str], f: &str, name: &str, out_c: &str, via: Option<(&str, &str)>, p: &str, names: &HashMap<String, String>, returns: &HashMap<String, Ty>, out: &mut String) -> Result<(), String> {
    let at = find_fn(lines, f)?;
    let sig = lines[at];
    let open = sig.find('(').ok_or("as UKL: a signature")?;
    let mut d = 0;
    let close = sig[open..]
        .char_indices()
        .find(|&(_, ch)| {
            d += match ch {
                '(' | '[' => 1,
                ')' | ']' => -1,
                _ => 0,
            };
            d == 0
        })
        .map(|(k, _)| open + k)
        .ok_or("as UKL: a signature's end")?;
    let rett = sig[close..].strip_prefix(") -> ").map(|r| r.trim_end_matches(" {"));
    let mut params: Vec<(String, Ty)> = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    let mut parts = Vec::new();
    for ch in sig[open + 1..close].chars() {
        match ch {
            '[' | '(' | '<' => depth += 1,
            ']' | ')' | '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    parts.push(cur);
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let part = part.strip_prefix("mut ").unwrap_or(part);
        let (n, t) = part.split_once(": ").ok_or_else(|| format!("as UKL: a parameter `{part}`"))?;
        // The walk's: tier 1's records and its place, by value.
        let ty = match (t, via) {
            ("&crate::tier1::Lexed", Some((r, _))) => Ty::Named(format!("{}Lx", r.trim_end_matches("Recs"))),
            ("&[u32]", Some((r, _))) if n == "starts" => Ty::Via(r.into()),
            (_, Some((_, l))) if n == "ret" && t.starts_with("&mut [u8; ") => Ty::Via(l.into()),
            _ => match t {
            "&crate::tier1::Lexed" => Ty::Named(format!("{p}Lx")),
            "Entry" => Ty::Named("UklStepEntry".into()),
            // The records' starts the walks read: `UKL_T2_RECS`, tier 1's list or the thread's own word by its shape.
            "&[u32]" if n == "starts" => Ty::Ptr("UKL_T2_RECS uint32_t*".into()),
            _ => param_ty_of(t, out_c)?,
            },
        };
        params.push((n.into(), ty));
    }
    let (cret, kind) = match rett {
        Some("Stop") => ("UklStepStop".to_string(), "stop"),
        None => ("void".to_string(), "void"),
        Some("Result<usize, u32>") => (format!("{p}R"), "value"),
        Some("Option<usize>" | "usize" | "u32" | "u8") => ("uint32_t".to_string(), "value"),
        Some("bool") => ("bool".to_string(), "value"),
        Some(r) => return Err(format!("as UKL: `{f}`'s return type `{r}`")),
    };
    let plist = params.iter().map(|(n, t)| format!("{} {n}", t.c(p))).collect::<Vec<_>>().join(", ");
    let args = params.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ");
    let no_blk = std::collections::HashSet::new();
    let mut fx = Fx { p, names, returns, scopes: vec![params.clone()], consts: HashMap::new(), pre: Default::default(), tmp: Default::default(), known: via.is_some(), out: out_c.to_string(), recs: via.map(|(r, _)| r.to_string()), lane: false, warp: "ukl_w_", uni_on: false, blk_fns: &no_blk, classes: &no_blk, uni: Default::default(), raw: Default::default() };
    let mut text = String::new();
    body(&mut fx, item(lines, at)?, kind, &mut text).map_err(|e| format!("`{f}`: {e}"))?;
    // Past the walk's loop, which every way out of returns from.
    if kind == "stop" {
        let _ = writeln!(text, "return ukl_step_err(UKL_NONE);");
    }
    // A walk that keeps the token pass's answers (`known`) reads a token itself only where it has none: the answer's
    // read inlined where the walk calls it, the token's own walk compiled once and called (a walk's places inline its
    // token walkers at each: in tier 2's Part 1 they were most of its code, its instruction fetches a third of its
    // stalls on the GB10).
    let head = "{\nuint32_t kv_ = 0u, kk_ = ";
    if let (true, Some(end)) = (fx.known && text.starts_with(head), text.find("\n}\n")) {
        let (ask, rest) = text.split_at(end + 3);
        // A walk that writes the token pass's answer of a token of one or two nodes first (`short`: a string without
        // escapes, however long) is past it only for the rest (a string with escapes): that answer inlined beside
        // `known`, the walk called past it, out of line, on copies of the cursor and the records (their addresses
        // taken by no call, they stay in registers). Each string's escape walk inlined at each place it is read was
        // most of Part 2b's code (141 K instructions on the GB10, instruction fetch half its stalls).
        if let Some(short) = short_prefix(rest) {
            let mut call = String::from("{\n");
            let mut back = String::new();
            let mut cargs = Vec::new();
            for (n, t) in &params {
                let c = t.c(p);
                match c.strip_prefix("UKL_PRIVATE ").and_then(|b| b.strip_suffix('*')).filter(|b| !b.contains("const")) {
                    Some(base) => {
                        let _ = writeln!(call, "{} {n}_c = *{n};", base.trim());
                        let _ = writeln!(back, "*{n} = {n}_c;");
                        cargs.push(format!("&{n}_c"));
                    }
                    None => cargs.push(n.clone()),
                }
            }
            let _ = write!(call, "{cret} r_ = {name}_walk({});\n{back}return r_;\n}}\n", cargs.join(", "));
            let _ = writeln!(out, "UKL_RARE_WALK {cret} {name}_walk({plist})\n{{\n{rest}}}\n\nUKL_INLINE {cret} {name}({plist})\n{{\n{ask}{{\n{short}}}\n{call}}}\n");
            return Ok(());
        }
        let _ = writeln!(out, "UKL_KNOWN_WALK {cret} {name}_walk({plist})\n{{\n{rest}}}\n\nUKL_INLINE {cret} {name}({plist})\n{{\n{ask}return {name}_walk({args});\n}}\n");
        return Ok(());
    }
    // A walk's step for a kernel's loop (`<ukl/step.h>`'s `UKL_STEP_FN`): a function of its own.
    let attr = if via.is_some() && kind == "stop" { "UKL_STEP_FN" } else { "UKL_INLINE" };
    let _ = writeln!(out, "{attr} {cret} {name}({plist})\n{{\n{text}}}\n");
    Ok(())
}

/// A walk's text up to and through its `short` answer (the token pass's answer of a token of one or two nodes, which
/// returns from the walk where it holds; `one_loop`'s string read prints it after the token's first record): the
/// statements before it and its `if`, whole. None where the walk has none.
fn short_prefix(rest: &str) -> Option<&str> {
    let mark = rest.find("// The token pass's answer, where the writer keeps it and the token is the node alone")?;
    let at = mark + rest[mark..].find("\nif (")? + 1;
    let mut depth = 0i32;
    for (k, ch) in rest[at..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let end = at + k + 1;
                    return Some(&rest[..end + rest[end..].find('\n').map_or(0, |e| e + 1)]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Part 2b in structural form (`<ukl/part2_struct.h>`, decision 0726 §48): its sibling tables, from the step table, and
/// its kernel. A record's place, among its level's records (its siblings: a level opened between two is the record
/// that opens it, which steps its level to its kind's return place), is fixed by its level's kind and the two records
/// before it: `S2_START` each kind's first record's place (the root's the walk's start), `S2_ID` a record's label (its
/// byte's class, the next record's, whether it bears a token) as the step it is, `S2_LB` the place after two such
/// steps from any place of the kind (the first a level's start where the record is its level's second), the places'
/// count where none. An error where two records do not fix it.
#[allow(clippy::too_many_lines)]
fn sibling_tables(lines: &[&str], p: &str) -> Result<String, String> {
    let why = |w: String| format!("Part 2b's sibling tables: {w}");
    let arr = |name: &str| -> Result<Vec<u32>, String> {
        let r = lines.iter().find_map(|l| l.strip_prefix(&format!("pub static {name}: ["))).ok_or_else(|| why(format!("no `{name}`")))?;
        let r = r.split_once("= [").and_then(|(_, r)| r.strip_suffix("];")).ok_or_else(|| why(format!("`{name}`")))?;
        r.split(", ")
            .map(|v| {
                let v = v.replace('_', "");
                v.strip_prefix("0x").map_or_else(|| v.parse().ok(), |h| u32::from_str_radix(h, 16).ok()).ok_or_else(|| why(format!("`{name}`'s `{v}`")))
            })
            .collect()
    };
    let konst = |n: &str| -> Result<usize, String> {
        lines.iter().find_map(|l| l.strip_prefix(&format!("pub const {n}: usize = ")).and_then(|v| v.trim_end_matches(';').parse().ok())).ok_or_else(|| why(format!("no `{n}`")))
    };
    let cont: Vec<usize> = lines
        .iter()
        .find_map(|l| l.strip_prefix("pub const STEP_CONT: &[u8] = &[").and_then(|r| r.strip_suffix("];")))
        .ok_or_else(|| why("no `STEP_CONT`".into()))?
        .split(", ")
        .map(|v| v.parse().map_err(|_| why(format!("`STEP_CONT`'s `{v}`"))))
        .collect::<Result<_, _>>()?;
    let (table, class, bracket) = (arr("STEP_TABLE")?, arr("STEP_CLASS")?, arr("BRACKET")?);
    let (c, places, kinds) = (konst("STEP_CLASSES")?, konst("STEP_PLACES")?, cont.len());
    let (root, pop, op_open, op_token) = (kinds - 1, 63usize, 3u32, 5u32);
    // Each class's bracket: an opener's kind, a closer's kind (every byte of a bracket's class that bracket).
    let (mut opens, mut closes) = (vec![None; c], vec![None; c]);
    for (b, &code) in bracket.iter().enumerate() {
        let cl = class[b] as usize;
        if code == 0 {
            if opens[cl].is_some() || closes[cl].is_some() {
                return Err(why(format!("class {cl} is a bracket's and not")));
            }
            continue;
        }
        let k = Some(((code - 1) >> 1) as usize);
        let (mine, other) = if (code - 1) & 1 != 0 { (&mut opens, &closes) } else { (&mut closes, &opens) };
        if mine[cl].is_some_and(|x| Some(x) != k) || other[cl].is_some() {
            return Err(why(format!("class {cl} is two brackets'")));
        }
        mine[cl] = k;
    }
    // The classes a token can start at (`TOKEN_FIRSTS`' bytes'): a record of another bears none.
    let mut bears = vec![false; c];
    let firsts = lines.iter().find_map(|l| l.strip_prefix("pub const TOKEN_FIRSTS: &[(u8, u8)] = &[").and_then(|r| r.strip_suffix("];"))).ok_or_else(|| why("no `TOKEN_FIRSTS`".into()))?;
    for pair in firsts.split("), ") {
        let (lo, hi) = pair.trim_matches(|ch| ch == '(' || ch == ')').split_once(", ").ok_or_else(|| why(format!("`TOKEN_FIRSTS`' `{pair}`")))?;
        let byte = |v: &str| u8::from_str_radix(v.trim_start_matches("0x"), 16).map_err(|_| why(format!("`TOKEN_FIRSTS`' `{v}`")));
        for b in byte(lo)?..=byte(hi)? {
            bears[class[b as usize] as usize] = true;
        }
    }
    let entry = |pl: usize, cl: usize, n: usize| table[(pl * c + cl) * c + n];
    let has = |e: u32, op: u32| (0..4).any(|i| (e >> (16 + 4 * i)) & 15 == op);
    let labels = 2 * c * c;
    // The step label `l` takes from place `pl` in a level of kind `k`.
    let step = |k: usize, pl: usize, l: usize| -> Option<usize> {
        let (cl, n, tk) = (l / 2 / c, l / 2 % c, l % 2 == 1);
        let e = entry(pl, cl, n);
        let nx = (e & 63) as usize;
        if nx == places || (has(e, op_token) && !tk) || (tk && !bears[cl]) {
            return None;
        }
        if opens[cl].is_some() && closes[n] != opens[cl] {
            return has(e, op_open).then_some(cont[k]);
        }
        (nx < places && nx != pop).then_some(nx)
    };
    let mut start = vec![0usize; kinds];
    for (k, s) in start.iter_mut().enumerate().take(root) {
        let mut at = std::collections::BTreeSet::new();
        for pl in 0..places {
            for cl in (0..c).filter(|&cl| opens[cl] == Some(k)) {
                for n in (0..c).filter(|&n| closes[n] != Some(k)) {
                    let e = entry(pl, cl, n);
                    if has(e, op_open) && ((e & 63) as usize) < places {
                        at.insert((e & 63) as usize);
                    }
                }
            }
        }
        *s = match at.len() {
            1 => *at.first().unwrap_or(&0),
            _ => return Err(why(format!("kind {k}'s first places {at:?}"))),
        };
    }
    // Each kind's places, from its start.
    let reach: Vec<Vec<usize>> = (0..kinds)
        .map(|k| {
            let mut seen = vec![false; places];
            let mut todo = vec![start[k]];
            seen[start[k]] = true;
            while let Some(pl) = todo.pop() {
                for l in 0..labels {
                    if let Some(q) = step(k, pl, l).filter(|&q| !seen[q]) {
                        seen[q] = true;
                        todo.push(q);
                    }
                }
            }
            (0..places).filter(|&q| seen[q]).collect()
        })
        .collect();
    // A label's id: labels of the same steps from every place of every kind are one.
    let mut ids: Vec<usize> = Vec::new();
    let mut reps: Vec<usize> = Vec::new();
    let mut sigs: Vec<Vec<Option<usize>>> = Vec::new();
    for l in 0..labels {
        let sig: Vec<Option<usize>> = (0..kinds).flat_map(|k| (0..places).map(move |pl| (k, pl))).map(|(k, pl)| step(k, pl, l)).collect();
        let id = sigs.iter().position(|s| *s == sig).unwrap_or_else(|| {
            sigs.push(sig);
            reps.push(l);
            sigs.len() - 1
        });
        ids.push(id);
    }
    let n_ids = reps.len();
    let mut lb = Vec::with_capacity(kinds * (n_ids + 1) * n_ids);
    for k in 0..kinds {
        for a in 0..=n_ids {
            for &rb in &reps {
                let from: Vec<usize> = if a == n_ids { vec![start[k]] } else { reach[k].iter().filter_map(|&q| step(k, q, reps[a])).collect() };
                let mut to: Vec<usize> = from.iter().filter_map(|&q| step(k, q, rb)).collect();
                to.sort_unstable();
                to.dedup();
                lb.push(match to.as_slice() {
                    [] => places,
                    [one] => *one,
                    _ => return Err(why(format!("kind {k}: places {to:?} after labels {} and {rb}", if a == n_ids { "start".into() } else { reps[a].to_string() }))),
                });
            }
        }
    }
    let list = |v: &[usize]| v.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
    let of_kind: String = (0..root).map(|k| format!("k == {k}u ? {}u : ", start[k])).collect();
    Ok(format!(
        r#"
// Part 2b in structural form (`<ukl/part2_struct.h>`, decision 0726 §48): a record's place by its level's kind and the
// two records before it among its siblings (`S2_START`, `S2_ID`, `S2_LB`), its phases a thread an item between the
// host's scans and sorts, the arrays bound by phase.
UKL_TABLE uint8_t {p}S2_ID[{labels}] = {{{}}};
UKL_TABLE uint8_t {p}S2_LB[{}] = {{{}}};
UKL_INLINE uint32_t {p}s2_start(uint32_t k) {{ return {of_kind}{}u; }}
#define UKL_S2_IDS {n_ids}u
#define UKL_S2_START_ID {n_ids}u
#define UKL_S2_START(k) {p}s2_start(k)
#define UKL_S2_ID(l) ((uint32_t){p}S2_ID[l])
#define UKL_S2_LB(k, a, b) ((uint32_t){p}S2_LB[((k) * (UKL_S2_IDS + 1u) + (a)) * UKL_S2_IDS + (b)])
#include <ukl/part2_struct.h>

UKL_DEFINE_KERNEL(tier2, {p}s2,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, aux,    "[n]",
               ROBUFFER, uint32_t, rows,   "[3 * nf]",
               RWBUFFER, uint32_t, a0,     "[n]",
               RWBUFFER, uint32_t, a1,     "[n]",
               RWBUFFER, uint32_t, a2,     "[n]",
               RWBUFFER, uint32_t, a3,     "[n]",
               RWBUFFER, uint32_t, a4,     "[n]",
               RWBUFFER, uint32_t, a5,     "[n]",
               RWBUFFER, uint32_t, a6,     "[n]",
               RWBUFFER, uint32_t, a7,     "[n]",
               RWBUFFER, uint32_t, a8,     "[n]",
               RWBUFFER, uint32_t, a9,     "[n]",
               RWBUFFER, uint32_t, a10,    "[n]",
               RWBUFFER, uint32_t, a11,    "[n]",
               RWBUFFER, uint32_t, a12,    "[n]",
               RWBUFFER, uint32_t, a13,    "[n]",
               RWBUFFER, uint32_t, a14,    "[n]",
               RWBUFFER, uint32_t, a15,    "[n]",
               GID0,     uint32_t, j,      ,
               TGID1,    uint32_t, file,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_s2_thread(blk, files + 6u * file, wt, aux, rows + UKL_P2_ROW * file, args.phase, args.n, j, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12,
                  a13, a14, a15);
#endif
}}

// Part 2b by chunks (`<ukl/part2_chunk.h>`): a SIMD group a chunk of Part 1's, a run a round; its phase pass A (the
// frames each run leaves open) or B (the cells).
#include <ukl/part2_chunk.h>

UKL_DEFINE_KERNEL(tier2, {p}c2,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, aux,    "[n]",
               ROBUFFER, uint32_t, rows,   "[3 * nf]",
               ROBUFFER, uint32_t, redo,   "[n]",
               ROBUFFER, uint32_t, rpos,   "[n]",
               ROBUFFER, uint32_t, rtok,   "[n]",
               RWBUFFER, uint32_t, hd,     "[n]",
               SHARED,   uint32_t, sh,     UKL_C2_SHARED,
               TGID0,    uint32_t, c,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_c2_group(blk, files + 6u * file, wt, aux, rows + UKL_P2_ROW * file, redo, rpos, rtok, hd, args.phase, c, lane, sh __UKL_ARGS);
#endif
}}
"#,
        list(&ids),
        lb.len(),
        list(&lb),
        start[root],
    ))
}

/// A byte class table of `lines` (`static {name}: [u8; 256]`) as tests of its runs of one class (`b` the byte): its
/// class without a read of memory (a table in constant memory read at 32 lanes' bytes is read a lane at a time). None
/// where the table has more than 16 runs.
fn class_ranges(lines: &[&str], name: &str) -> Option<String> {
    let vals = lines.iter().find_map(|l| l.strip_prefix(&format!("pub static {name}: [u8; 256] = [")).and_then(|r| r.strip_suffix("];")))?;
    let vals: Vec<u32> = vals.split(", ").map(|v| v.replace('_', "").parse().ok()).collect::<Option<_>>()?;
    let mut runs = Vec::new();
    let mut b = 0;
    while b < vals.len() {
        let mut e = b;
        while e + 1 < vals.len() && vals[e + 1] == vals[b] {
            e += 1;
        }
        if vals[b] != 0 {
            runs.push((b, e, vals[b]));
        }
        b = e + 1;
    }
    if runs.len() > 16 {
        return None;
    }
    let mut out = String::from("(");
    for (lo, hi, v) in runs {
        if lo == hi {
            let _ = write!(out, "(b) == {lo:#x}u ? {v}u : ");
        } else {
            let _ = write!(out, "((uint32_t)(b) - {lo:#x}u) <= {}u ? {v}u : ", hi - lo);
        }
    }
    out.push_str("0u)");
    Some(out)
}

/// The tables of `lines` (`static X: [u8 | u32; N] = [...];`), each `UKL_TABLE`, its name prefixed.
fn tables(lines: &[&str], p: &str, names: &mut HashMap<String, String>, out: &mut String) -> Result<(), String> {
    for l in lines {
        let Some(r) = l.strip_prefix("static ").or_else(|| l.strip_prefix("pub static ")).and_then(|r| r.strip_suffix("];")) else { continue };
        let (n, r) = r.split_once(": [").ok_or("as UKL: a table")?;
        let (t, r) = r.split_once("; ").ok_or("as UKL: a table's type")?;
        let (len, vals) = r.split_once("] = [").ok_or("as UKL: a table's values")?;
        let (ct, suffix) = match t {
            "u8" => ("uint8_t", ""),
            "u32" => ("uint32_t", "u"),
            _ => return Err(format!("as UKL: a table of `{t}`")),
        };
        let vals: Vec<String> = vals.split(", ").map(|v| format!("{}{suffix}", v.replace('_', ""))).collect();
        names.insert(n.into(), format!("{p}{n}"));
        let _ = writeln!(out, "UKL_TABLE {ct} {p}{n}[{len}] = {{{}}};", vals.join(", "));
    }
    Ok(())
}

/// Tier 2's token pass (stage 2, decision 0726) as UKL, from tier 2's Rust (`rust`, as `one_loop` writes it): the
/// primitive's helpers printed for the pass's `Out` (`{p}Tok`, the first node's number, the nodes, the last one's
/// start) and its kernel `{p}tokens`, a thread a record: the token at each record of `list` (tier 1's type lists, one
/// buffer), its five words (`end`, `kind`, `nodes`, `last`, `err`) at the record's place in `tokens`.
pub fn tier2(rust: &str, p: &str) -> Result<String, String> {
    let lines: Vec<&str> = rust.lines().collect();
    let mut names: HashMap<String, String> = HashMap::new();
    let mut returns: HashMap<String, Ty> = HashMap::new();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// Generated by native/crates/compiler/src/bitlex_lex_rust/ukl.rs from tier 2's Rust: NEVER edit this file by hand; change the generator and write it again\n// (RERAIL_BLESS=1). Tier 2's passes as\n// UKL (decision 0726): the token pass, a thread a record.\n\n#pragma once\n#include <ukl/blx64.h>\n#include <ukl/memory.h>\n#include <ukl/simd.h>\n#include <ukl/lex_pool.h>\n#include <ukl/token.h>\n"
    );
    tables(&lines, p, &mut names, &mut out)?;
    let depth = lines
        .iter()
        .find_map(|l| l.strip_prefix("const DEPTH: usize = ").and_then(|r| r.strip_suffix(';')))
        .ok_or("as UKL: no DEPTH")?;
    names.insert("DEPTH".into(), format!("{p}DEPTH"));
    let _ = writeln!(out, "#define {p}DEPTH {depth}u");
    // The language's cell widths (the Rust's `WIDTHS`, its `Fixed` cells): the writer from the middle's arrays at
    // constant widths (`<ukl/writer_mid.h>`), each cell one store.
    let widths: Vec<&str> = lines
        .iter()
        .find_map(|l| l.strip_prefix("pub const WIDTHS: [usize; 3] = [").and_then(|r| r.strip_suffix("];")))
        .ok_or("as UKL: no WIDTHS")?
        .split(", ")
        .collect();
    for (a, w) in widths.iter().enumerate() {
        let _ = writeln!(out, "#define UKL_WMID_W{a} {w}u");
    }
    // The primitive: its name and its numbers' count; the tokens' first bytes.
    let prim = lines
        .iter()
        .find_map(|l| l.strip_prefix("unsafe fn ").and_then(|r| r.split_once("<D: Out>(")).map(|(n, _)| n).filter(|n| n.ends_with("_primitive")))
        .ok_or("as UKL: no primitive")?;
    let arity: usize = lines[find_fn(&lines, prim)?]
        .split_once("n: [u32; ")
        .and_then(|(_, r)| r.split_once(']'))
        .and_then(|(k, _)| k.parse().ok())
        .ok_or("as UKL: the primitive's numbers")?;
    let firsts = lines
        .iter()
        .find_map(|l| l.strip_prefix("pub const TOKEN_FIRSTS: &[(u8, u8)] = &[").and_then(|r| r.strip_suffix("];")))
        .ok_or("as UKL: no TOKEN_FIRSTS")?;
    let mut tests = Vec::new();
    for pair in firsts.trim_start_matches('(').trim_end_matches(')').split("), (") {
        let (a, z) = pair.split_once(", ").ok_or("as UKL: a first byte's range")?;
        tests.push(if a == z { format!("b == {a}u") } else { format!("(b >= {a}u && b <= {z}u)") });
    }
    let _ = write!(
        out,
        r#"
#define {p}NONE 4294967295u

// A `Result<usize, u32>`: its value, or the byte it is refused at.
typedef struct {p}R {{
    bool ok;
    uint32_t v;
}} {p}R;
UKL_INLINE {p}R {p}ok(uint32_t v)
{{
    {p}R r;
    r.ok = true;
    r.v = v;
    return r;
}}
UKL_INLINE {p}R {p}err(uint32_t v)
{{
    {p}R r;
    r.ok = false;
    r.v = v;
    return r;
}}

// The token pass's `Out`: the first node's number, the nodes, the last one's start, whether its first nodes are a
// leaf in its delimiters (`leaf_in`'s: with two nodes, the token is that leaf alone).
typedef struct {p}Tok {{
    uint32_t kind;
    uint32_t nodes;
    uint32_t last;
    uint32_t inner;
}} {p}Tok;
UKL_INLINE void {p}Tok_node(UKL_PRIVATE {p}Tok* d, uint32_t number, uint64_t start)
{{
    if (d->nodes == 0u)
        d->kind = number;
    d->nodes += 1u;
    d->last = (uint32_t)start;
}}
// A kind's number in the writer's language (`Out::number`): the device writes `ENTRIES`' own, as the serial walk with no
// table.
UKL_INLINE uint32_t {p}Tok_number(UKL_PRIVATE {p}Tok* d, uint32_t number) {{ (void)d; return number; }}
UKL_INLINE void {p}Tok_open(UKL_PRIVATE {p}Tok* d, uint32_t number, uint64_t start) {{ {p}Tok_node(d, number, start); }}
UKL_INLINE void {p}Tok_leaf(UKL_PRIVATE {p}Tok* d, uint32_t number, uint64_t start, uint64_t end) {{ {p}Tok_node(d, number, start); }}
UKL_INLINE void {p}Tok_leaf_in(UKL_PRIVATE {p}Tok* d, uint32_t number, uint32_t child, uint64_t start, uint64_t cs, uint64_t ce, uint64_t end)
{{
    d->inner = d->nodes == 0u ? 1u : 0u;
    {p}Tok_node(d, number, start);
    {p}Tok_node(d, number, cs);
}}
UKL_INLINE void {p}Tok_close(UKL_PRIVATE {p}Tok* d, uint64_t end) {{}}

"#
    );
    // The helpers: those of no walk once, the walk's for its `Out`.
    let plain = ["ends", "check_number", "number_end", "at", "peek"];
    let walk = ["open", "leaf", "leaf_in", "close", "token", "string", prim];
    for f in plain {
        names.insert(f.into(), format!("{p}{f}"));
    }
    for f in walk {
        names.insert(f.into(), format!("{p}{f}_Tok"));
    }
    for f in ["number_end", "string", prim] {
        returns.insert(f.into(), Ty::Res);
    }
    returns.insert("ends".into(), Ty::Bool);
    // The records' starts the walks read (`UKL_T2_RECS`): tier 1's list, or in the masks' shape (`<ukl/warp.h>`'s
    // `UKL_T1_SHAPE` 2) the token's own start alone, in the thread's word (a walk reads its first record's only).
    out.push_str("// Tier 1's stored shape (`<ukl/warp.h>`'s), the masks' where unset.\n#ifndef UKL_T1_SHAPE\n#define UKL_T1_SHAPE 2\n#endif\n#ifndef UKL_T2_RECS\n#if UKL_T1_SHAPE == 2\n#define UKL_T2_RECS UKL_PRIVATE const\n#else\n#define UKL_T2_RECS UKL_GLOBAL const\n#endif\n#endif\n\n");
    let mut fns = String::new();
    for f in plain {
        print_fn(&lines, f, &format!("{p}{f}"), "", p, &names, &returns, &mut fns)?;
    }
    for f in walk {
        print_fn(&lines, f, &format!("{p}{f}_Tok"), &format!("{p}Tok"), p, &names, &returns, &mut fns)?;
    }
    // The long pass's (`<ukl/long.h>`): the region's piece walker, the check's automaton, the primitive's arms.
    let piece = lines.iter().find_map(|l| l.strip_prefix("pub unsafe fn ").and_then(|r| r.split_once("_piece(")).map(|(n, _)| format!("{n}_piece")));
    let step = lines.iter().find_map(|l| l.strip_prefix("pub fn ").and_then(|r| r.split_once("_step(q: u32, b: u8)")).map(|(n, _)| n.to_string()));
    let mut long = String::new();
    if let (Some(piece), Some(check)) = (&piece, &step) {
        names.insert(piece.clone(), format!("{p}{piece}"));
        returns.insert(piece.clone(), Ty::Res);
        let st = format!("{check}_step");
        names.insert(st.clone(), format!("{p}{st}"));
        let mut more = String::new();
        print_fn(&lines, piece, &format!("{p}{piece}"), "", p, &names, &returns, &mut more)?;
        print_fn(&lines, &st, &format!("{p}{st}"), "", p, &names, &returns, &mut more)?;
        out.push_str(&fns);
        fns = more;
        let up = check.to_uppercase();
        let konst = |n: &str| lines.iter().find_map(|l| l.strip_prefix(&format!("pub const {n}: ")).and_then(|r| r.split_once(" = ")).map(|(_, v)| v.trim_end_matches(';').to_string())).ok_or(format!("as UKL: no `{n}`"));
        let (fin, states, classes, words) = (konst(&format!("{up}_FINAL"))?, konst(&format!("{up}_STATES"))?, konst(&format!("{up}_CLASSES"))?, konst("LONG_SUM_WORDS")?);
        let esc = konst(&format!("{}_LEAD", piece.trim_end_matches("_piece").to_uppercase()))?;
        let class = class_ranges(&lines, &format!("{up}_CLASS")).unwrap_or_else(|| format!("((uint32_t){p}{up}_CLASS[b])"));
        // The primitive's arms: a first byte's pattern (`0x22 =>`, `0x2d | 0x30..=0x39 =>`), the region's read or the
        // check's end after it; each one's first node's number (`n[k]`).
        let at = find_fn(&lines, prim)?;
        let (mut region, mut checked) = (None, None);
        for (k, l) in lines[at..].iter().enumerate().take_while(|(k, l)| *k == 0 || !(l.starts_with("fn ") || l.starts_with("pub ") || l.starts_with("unsafe fn "))) {
            let Some(pat) = l.strip_suffix(" => {") else { continue };
            let next = lines[at + k + 1];
            let test = pat
                .split(" | ")
                .map(|a| match a.split_once("..=") {
                    Some((lo, hi)) => format!("(b >= {lo}u && b <= {hi}u)"),
                    None => format!("b == {a}u"),
                })
                .collect::<Vec<_>>()
                .join(" || ");
            let num = |l: &str| l.split_once("n[").and_then(|(_, r)| r.split_once(']')).and_then(|(k, _)| k.parse::<u32>().ok());
            if next.contains(&format!(" {}(src, starts, d, &mut i, [n[", piece.trim_end_matches("_piece"))) {
                region = Some((test, num(next).ok_or("as UKL: the region arm's number")?));
            } else {
                // The check's end in the arm (after the token pass's answer, where the writer keeps one), then its leaf's
                // number.
                let arm: Vec<&str> = lines[at + k + 1..].iter().copied().take_while(|l| !l.ends_with(" => {")).collect();
                if let Some(j) = arm.iter().position(|l| l.contains(&format!("{check}_end(src, s)"))) {
                    checked = Some((test, arm[j + 1..].iter().find_map(|l| num(l)).ok_or("as UKL: the check arm's number")?));
                }
            }
        }
        let (Some((rt, rk)), Some((ct, ck))) = (region, checked) else { return Err("as UKL: the primitive's region and check arms".into()) };
        let _ = write!(
            long,
            "// The long pass's grammar (`<ukl/long.h>`): the primitive's arms by a token's first byte (the region's, the check's),\n// its piece walker, its automaton.\n#define UKL_LONG_R {p}R\n#define UKL_LONG_ARM(b) (({rt}) ? 1u : ({ct}) ? 2u : 0u)\n#define UKL_LONG_REGION_KIND {rk}u\n#define UKL_LONG_CHECK_KIND {ck}u\n#define UKL_LONG_PIECE(src, s, lo, hi, esc, a, out) {p}{piece}(src, s, lo, hi, esc, a, out)\n#define UKL_LONG_STEP(q, b) {p}{st}(q, b)\n#define UKL_LONG_CLASS(b) {class}\n#define UKL_LONG_NEXT(q, k) ((uint32_t){p}{up}_NEXT[(q) * {classes}u + (k)])\n#define UKL_LONG_STATES {states}u\n#define UKL_LONG_CLASSES {classes}u\n#define UKL_LONG_FINAL {fin}u\n#define UKL_LONG_ENDS(b) {p}ends(b)\n#define UKL_LONG_SUM_WORDS {words}u\n#define UKL_LONG_ESC {esc}u\n#define UKL_LONG_SHORT(src, s, b, t) {p}long_short(src, s, b, t)\n"
        );
    }
    out.push_str(&fns);
    let nums = (0..arity).map(|k| format!("{k}u")).collect::<Vec<_>>().join(", ");
    let _ = write!(
        out,
        r#"typedef struct {p}TArgs {{
    uint32_t n;
    uint32_t count;
}} {p}TArgs;
UKL_REFLECT_STRUCT({p}TArgs, n, count)

// The token at the record starting at `s`, its first byte `b`, written as token `r` (its record's in the lists'
// shape, its place among the tokens in the masks'); its nodes. The tokens' room `room` is the pool's,
// read once a thread: through the pool (coherent, for tier 1's groups) every token waited on a system-scope load
// (the GB10's token pass, ncu: 30% of its stall samples).
UKL_INLINE uint32_t {p}token_of(UKL_GLOBAL const uint8_t* src, UKL_T2_RECS uint32_t* starts, uint32_t i, uint32_t s, UklLexPool lx, UKL_GLOBAL uint32_t* tokens, uint32_t room, uint32_t b, uint32_t r)
{{
    uint32_t t[6] = {{0u, {p}NONE, 0u, 0u, {p}NONE, 0u}};
    if ({firsts}) {{
        {p}Tok d;
        d.kind = 0u;
        d.nodes = 0u;
        d.last = 0u;
        d.inner = 0u;
        uint32_t nn[{arity}] = {{{nums}}};
        {p}R x = {p}{prim}_Tok(src, starts, &d, &i, nn);
        if (x.ok) {{
            t[0] = x.v;
            t[1] = d.kind;
            t[2] = d.nodes;
            t[3] = d.last;
            t[5] = d.inner;
        }} else {{
            t[4] = x.v;
        }}
    }}
    ukl_token_put(lx, tokens, room, r, s, t);
    return t[2];
}}

#ifndef UKL_T2_BY_TYPE
#define UKL_T2_BY_TYPE 1
#endif
#if UKL_T1_SHAPE == 2
// The masks' shape's: lane block `q`'s tokens (its records' of the token-bearing types, `bears`' bits; no other record
// has one), written; their nodes. Its masks are `slots` 16-bit words at `mk` (its records', each of `nt` types', its
// newlines', its first record's, first newline's and first token's ranks in its chunk), its chunk's first token
// `tbase`, its bytes from `at` in the source. The tokens are dense: a token's place is its chunk's first, its block's
// rank, and the tokens before it in the block.
//
// A long record's token (`<ukl/lex_pool.h>`'s `ukl_long_is`: the size `big`, the file's `n` bytes, `after` lane blocks
// after this one) is the long pass's (`<ukl/long.h>`): skipped.
UKL_INLINE uint32_t {p}tokens_of(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint16_t* mk, uint32_t nt, uint32_t bears, uint32_t tbase, uint32_t at, UklLexPool lx, UKL_GLOBAL uint32_t* tokens, uint32_t room,
                                 uint32_t big, uint32_t after, uint32_t n)
{{
    uint32_t tok = 0u, nodes = 0u, k0 = tbase + mk[nt + 4u], lbb = lx[7] & 255u, sl = (lx[7] >> 8) & 255u;
    for (uint32_t t = 0u; t < nt; t++)
        if (((bears >> t) & 1u) != 0u)
            tok |= mk[1u + t];
    // The lane block's 16 bytes, read once as the 5 aligned words that hold them: each record's first byte from them,
    // not a load of its own at the head of its walk (the GB10's token pass, ncu: a record's chain of loads, its first
    // byte's the longest wait).
    UKL_GLOBAL const uint8_t* lb = src + at;
    uint32_t o = (uint32_t)((uint64_t)lb & 3u);
    UKL_GLOBAL const uint32_t* lw = (UKL_GLOBAL const uint32_t*)(lb - o);
    uint32_t w0 = lw[0], w1 = lw[1], w2 = lw[2], w3 = lw[3], w4 = lw[4];
    // A type at a time (`UKL_T2_BY_TYPE`, 1 where unset), so that a SIMD group's lanes walk the same type's tokens
    // together; else each token in order.
#if UKL_T2_BY_TYPE
    for (uint32_t t = 0u; t < nt; t++) {{
        if (((bears >> t) & 1u) == 0u)
            continue;
        for (uint32_t m = mk[1u + t]; m != 0u; m &= m - 1u) {{
            uint32_t p = ukl_ctz32(m);
            if (ukl_long_is(mk, sl, p, lbb, after, at + p, n, big))
                continue;
            uint32_t one[1] = {{at + p}};
            nodes += {p}token_of(src, one, 0u, at + p, lx, tokens, room, ukl_w5_byte(w0, w1, w2, w3, w4, o + p), k0 + ukl_popcount32(tok & ((1u << p) - 1u)));
        }}
    }}
#else
    uint32_t k = k0;
    for (uint32_t m = tok; m != 0u; m &= m - 1u, k++) {{
        uint32_t p = ukl_ctz32(m);
        if (ukl_long_is(mk, sl, p, lbb, after, at + p, n, big))
            continue;
        uint32_t one[1] = {{at + p}};
        nodes += {p}token_of(src, one, 0u, at + p, lx, tokens, room, ukl_w5_byte(w0, w1, w2, w3, w4, o + p), k);
    }}
#endif
    return nodes;
}}
#else
// The token at record `list[j]` (the token pass's), written; its nodes.
UKL_INLINE uint32_t {p}token_at(UKL_GLOBAL const uint8_t* src, UKL_GLOBAL const uint32_t* starts, UKL_GLOBAL const uint32_t* list, UklLexPool lx, UKL_GLOBAL uint32_t* tokens, uint32_t room, uint32_t j)
{{
    uint32_t r = list[j];
    uint32_t b = src[starts[r]];
    uint32_t t[6] = {{0u, {p}NONE, 0u, 0u, {p}NONE, 0u}};
    if ({firsts}) {{
        {p}Tok d;
        d.kind = 0u;
        d.nodes = 0u;
        d.last = 0u;
        d.inner = 0u;
        uint32_t i = r;
        uint32_t nn[{arity}] = {{{nums}}};
        {p}R x = {p}{prim}_Tok(src, starts, &d, &i, nn);
        if (x.ok) {{
            t[0] = x.v;
            t[1] = d.kind;
            t[2] = d.nodes;
            t[3] = d.last;
            t[5] = d.inner;
        }} else {{
            t[4] = x.v;
        }}
    }}
    ukl_token_put(lx, tokens, room, r, starts[r], t);
    return t[2];
}}
#endif

// Stage 2: the token at record `list[j]`, read on its own (`token_at`): its end, its first node's number among the
// primitive's alternatives, its nodes, the last one's start, or the byte it is refused at (`err`, else `NONE`). The
// list is tier 1's types' (`<ukl/lex_run.h>`), as many as its pool says (`lexed`); the grid `args.n` threads a file,
// at least that many, by the batch's files (`files`, tier 1's rows: the source's place in bytes, then its pool's,
// records', types' and tokens' in words). A record that starts no token keeps the none tier 1 wrote. The tokens'
// nodes are summed in the pool (`UKL_LEX_NODES`, a SIMD group's sum an add): with the records, tier 2's room for the
// tape's nodes.
UKL_DEFINE_KERNEL(tier2, {p}tokens,
               ARGS,     {p}TArgs, args,   ,
               ROBUFFER, uint8_t,  src,    "[n + 64]",
               ROBUFFER, uint32_t, starts, "[count + 3]",
               ROBUFFER, uint32_t, list,   "[n]",
               RWBUFFER, uint32_t, lexed,  "[32]",
               RWBUFFER, uint32_t, tokens, "[count]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, j,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
    UKL_GLOBAL const uint32_t* at = files + 6u * file;
    UKL_GLOBAL uint32_t* lx = lexed + at[1];
    // Every lane goes on to the group's sum.
#if UKL_T1_SHAPE == 2
    // The masks' shape: a thread a lane block (`j`), its chunk's first record from its first span's words (the
    // header's layout: word 6 a span's words, word 7 the lane block's bytes, its 16-bit words and the types).
    UKL_GLOBAL const uint8_t* s8 = src + at[0];
    uint32_t n = lx[UKL_LEX_LEN], lb = lx[7] & 255u, slots = (lx[7] >> 8) & 255u, nt = (lx[7] >> 16) & 255u, bears = lx[7] >> 24;
    uint32_t off = (s8[0] == 0xefu && s8[1] == 0xbbu && s8[2] == 0xbfu) ? 3u : 0u;
    bool mine = j < (n - off + lb - 1u) / lb && lx[UKL_LEX_REFUSED] == 0u && lx[UKL_LEX_SHORT] == 0u;
    uint32_t nodes = 0u;
    if (mine) {{
        // Its chunk's first token: the token-bearing types' firsts (BASES's, its first span's words from `w[3]`).
        uint32_t c = j / (UKL_SIMD_WIDTH * lx[UKL_LEX_BLOCKS] * (64u / lb));
        UKL_GLOBAL const uint32_t* w = lx + lx[UKL_LEX_OS] + c * UKL_SIMD_WIDTH * lx[6];
        uint32_t tbase = 0u;
        for (uint32_t t = 0u; t < nt; t++)
            if (((bears >> t) & 1u) != 0u)
                tbase += w[3u + t];
        uint32_t nw = (n - off + lb - 1u) / lb, big = (tokens + at[4] + UKL_LEX_LONGS_AT(lx))[UKL_LONG_L];
        nodes = {p}tokens_of(s8, (UKL_GLOBAL const uint16_t*)(starts + at[2]) + slots * j, nt, bears, tbase, off + lb * j, (UklLexPool)lx, tokens + at[4], lx[UKL_LEX_ROOM], big, nw - 1u - j, n);
    }}
#else
    bool mine = j < args.n && j < lx[UKL_LEX_TYPED] && lx[UKL_LEX_REFUSED] == 0u && lx[UKL_LEX_SHORT] == 0u;
    uint32_t nodes = mine ? {p}token_at(src + at[0], starts + at[2], list + at[3], (UklLexPool)lx, tokens + at[4], lx[UKL_LEX_ROOM], j) : 0u;
#endif
    uint32_t sum = ukl_sg_sum(nodes __UKL_ARGS);
    if (lane == 0u && sum != 0u)
        ukl_atomic_add(&((UklLexPool)lx)[UKL_LEX_NODES], sum);
}}

"#,
        firsts = tests.join(" || "),
    );
    if !long.is_empty() {
        out.push_str(&long);
        let _ = write!(
            out,
            r#"
// The token pass's walk of the token at `s` (its first byte `b`) into `t`, for the long pass: a token whose record is
// long for the white space after it.
UKL_INLINE void {p}long_short(UKL_GLOBAL const uint8_t* src, uint32_t s, uint32_t b, UKL_PRIVATE uint32_t* t)
{{
    if ({firsts}) {{
        {p}Tok d;
        d.kind = 0u;
        d.nodes = 0u;
        d.last = 0u;
        d.inner = 0u;
        uint32_t one[1] = {{s}};
        uint32_t i = 0u;
        uint32_t nn[{arity}] = {{{nums}}};
        {p}R x = {p}{prim}_Tok(src, one, &d, &i, nn);
        if (x.ok) {{
            t[0] = x.v;
            t[1] = d.kind;
            t[2] = d.nodes;
            t[3] = d.last;
            t[5] = d.inner;
        }} else {{
            t[4] = x.v;
        }}
    }}
}}
#include <ukl/long.h>

// The long pass (`<ukl/long.h>`): each file's long records' tokens, walked in pieces by its threads (`args.n` a file,
// the grid by the files), beside the token pass, which skips them. Their nodes summed in the pool, as the token
// pass's.
UKL_DEFINE_KERNEL(tier2, {p}long,
               ARGS,     {p}TArgs, args,   ,
               ROBUFFER, uint8_t,  src,    "[n + 64]",
               ROBUFFER, uint32_t, starts, "[count + 3]",
               RWBUFFER, uint32_t, lexed,  "[32]",
               RWBUFFER, uint32_t, tokens, "[count]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, j,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
    UKL_GLOBAL const uint32_t* at = files + 6u * file;
    UKL_GLOBAL uint32_t* lx = lexed + at[1];
    uint32_t nodes = 0u;
#if UKL_T1_SHAPE == 2
    if (lx[UKL_LEX_REFUSED] == 0u && lx[UKL_LEX_SHORT] == 0u)
        nodes = ukl_long_run(src + at[0], (UklLexPool)lx, (UKL_GLOBAL const uint16_t*)(starts + at[2]), tokens + at[4], tokens + at[4] + UKL_LEX_LONGS_AT(lx), j, args.n, lane __UKL_ARGS);
#endif
    uint32_t sum = ukl_sg_sum(nodes __UKL_ARGS);
    if (lane == 0u && sum != 0u)
        ukl_atomic_add(&((UklLexPool)lx)[UKL_LEX_NODES], sum);
}}
"#,
            firsts = tests.join(" || "),
        );
    }
    // B, the brackets (`<ukl/brackets.h>`): a record's bracket by its first byte (`BRACKET`, printed with the tables),
    // a kind's bits, the levels open at most; its kernel a thread a span, a phase a launch.
    let bits = lines
        .iter()
        .find_map(|l| l.strip_prefix("pub const BRACKET_BITS: u32 = ").and_then(|r| r.strip_suffix(';')))
        .ok_or("as UKL: no BRACKET_BITS")?;
    // A record's bracket by its first byte: where the grammar has few bracket bytes, compares on the byte (selects, no
    // memory: a table's reads at different bytes in a SIMD group take turns); else the table.
    let table: Vec<u32> = lines
        .iter()
        .find_map(|l| l.strip_prefix("pub static BRACKET: [u8; 256] = [").and_then(|r| r.strip_suffix("];")))
        .ok_or("as UKL: no BRACKET")?
        .split(", ")
        .map(|v| v.parse::<u32>().map_err(|e| format!("as UKL: BRACKET: {e}")))
        .collect::<Result<_, _>>()?;
    let brackets: Vec<(usize, u32)> = table.iter().copied().enumerate().filter(|&(_, c)| c != 0).collect();
    let bracket = if brackets.len() <= 16 {
        let chain: String = brackets.iter().map(|(b, c)| format!("b == {b:#04x}u ? {c}u : ")).collect();
        format!("UKL_INLINE uint32_t {p}b_bracket(uint32_t b) {{ return {chain}0u; }}\n#define UKL_B_BRACKET(b) {p}b_bracket(b)")
    } else {
        format!("#define UKL_B_BRACKET(b) ((uint32_t){p}BRACKET[b])")
    };
    let b_out = &mut out;
    let _ = write!(
        b_out,
        r#"
// B, the brackets (`<ukl/brackets.h>`): a record's bracket by its first byte, a level kind's bits, the levels open at
// most.
{bracket}
#define UKL_B_KIND_BITS {bits}u
#define UKL_B_DEPTH {p}DEPTH
#include <ukl/brackets.h>

typedef struct {p}BArgs {{
    uint32_t n;
    uint32_t phase;
}} {p}BArgs;
UKL_REFLECT_STRUCT({p}BArgs, n, phase)

// B's phase `args.phase` (`UKL_B_PH_*`) of each file's spans (tier 1's, a thread each, a SIMD group a chunk's:
// `args.n` threads a file, at least its spans; the grid by the batch's files), in the batch's block (`blk`, the files'
// parts at their rows of `files`) and its trees' arrivals (`meet`).
UKL_DEFINE_KERNEL(tier2, {p}b,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               RWBUFFER, uint32_t, meet,   "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               GID0,     uint32_t, j,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_b_thread(blk, meet, files + 6u * file, args.phase, j, lane __UKL_ARGS);
#endif
}}
"#
    );
    // Part 1 (`<ukl/part1.h>`, `<ukl/part1_run.h>`): the walk a record at a time (`run_step`) printed for the lanes'
    // `Out` (`UklP1`: the token pass's answers kept), its records and levels kept their own way (`Ty::Via`); each
    // level kind's return place (`STEP_CONT`, the root's last), and the kind of a place.
    if find_fn(&lines, "run_step").is_ok() {
        let konst = |n: &str| lines.iter().find_map(|l| l.strip_prefix(&format!("pub const {n}: ")).and_then(|r| r.split_once(" = ")).map(|(_, v)| v.trim_end_matches(';').to_string())).ok_or(format!("as UKL: no `{n}`"));
        let places = konst("STEP_PLACES")?;
        let cont: Vec<u32> = konst("STEP_CONT")?.trim_start_matches("&[").trim_end_matches(']').split(", ").map(|v| v.parse().map_err(|_| format!("as UKL: STEP_CONT `{v}`"))).collect::<Result<_, _>>()?;
        let root = cont.len() - 1;
        let bits = (cont.len() as u32).next_power_of_two().trailing_zeros().max(1).next_power_of_two();
        let of_kind = (0..root).map(|k| format!("k == {k}u ? {}u : ", cont[k])).collect::<String>();
        let of_place = (0..root).map(|k| format!("v == {}u ? {k}u : ", cont[k])).collect::<String>();
        let mut table = format!("#define UKL_P1_CLASS(b) {p}STEP_CLASS[b]\n#define UKL_P1_CLASSES {}u\n#define UKL_P1_TABLE(k) {p}STEP_TABLE[k]\n#define UKL_P1_REACH(k) {p}STEP_REACH[k]\n#define UKL_P1_REACH_MAX {}u\n#define UKL_P1_OPENS_MAX {}u\n#define UKL_P1_CLOSES_MAX {}u\n", konst("STEP_CLASSES")?, konst("STEP_REACH_MAX")?, konst("STEP_OPENS_MAX")?, konst("STEP_CLOSES_MAX")?);
        for c in ["POP", "OP_CHILD", "OP_CHILD_PREV", "OP_OPEN", "OP_CLOSE", "OP_TOKEN", "CHECK_DEPTH_MAX", "CHECK_DEPTH_POS", "CHECK_END", "CHECK_LAST"] {
            let _ = writeln!(table, "#define UKL_P1_T_{c} {}u", konst(&format!("STEP_{c}"))?);
        }
        let _ = write!(
            out,
            "\n// Part 1, the lanes (`<ukl/part1.h>`): the walk's places, a level kind's bits and its return place (the root's\n// last), the kind of a return place; the walk's step as a table (`STEP_TABLE`, `STEP_CLASS`) and its encoding.\n{table}#define UKL_P1_PLACES {places}u\n#define UKL_P1_ROOT {root}u\n#define UKL_P1_KIND_BITS {bits}u\nUKL_INLINE uint32_t {p}p1_cont(uint32_t k) {{ return {of_kind}{}u; }}\nUKL_INLINE uint32_t {p}p1_kind_of(uint32_t v) {{ return {of_place}{root}u; }}\n#define UKL_P1_CONT(k) {p}p1_cont(k)\n#define UKL_P1_KIND_OF(v) {p}p1_kind_of(v)\n#include <ukl/part1.h>\n\n",
            cont[root]
        );
        let mut names = names.clone();
        let reads = ["at", "peek"];
        let walk = ["open", "leaf", "leaf_in", "close", "token", "string", prim, "run_step"];
        for f in reads.iter().chain(&walk) {
            names.insert(f.to_string(), format!("{p}{f}_P1"));
        }
        returns.entry("run_step".into()).or_insert(Ty::U32);
        let via = Some(("UklP1Recs", "UklP1Ret"));
        let mut fns = String::new();
        for f in reads {
            print_fn_via(&lines, f, &format!("{p}{f}_P1"), "", via, p, &names, &returns, &mut fns)?;
        }
        for f in walk {
            print_fn_via(&lines, f, &format!("{p}{f}_P1"), "UklP1", via, p, &names, &returns, &mut fns)?;
        }
        out.push_str(&fns);
        // The sibling tables before Part 1 (which starts each run at its place by them, `UKL_P1_LOOKBACK`), Part 2b in
        // structural form's kernel with Part 2's.
        let s2 = sibling_tables(&lines, p)?;
        let (s2t, s2) = s2.split_at(s2.find("#include <ukl/part2_struct.h>").ok_or("as UKL: the sibling tables")?);
        let _ = write!(
            out,
            r#"{s2t}
// Part 1's run (`<ukl/part1_run.h>`): a SIMD group a chunk, a lane a run of records walked from every place by the
// step's table, then a lane a place composing the chunk's runs; its phases (`UKL_P1_PH_*`) a launch each, the grid
// the widest file's chunks by the files. `run_step` refinds the byte where a run is refused.
#define UKL_P1_STEP(src, lx, d, en, ret, low, stop) {p}run_step_P1(src, lx, d, en, ret, low, stop)
#include <ukl/part1_run.h>

UKL_DEFINE_KERNEL(tier2, {p}p1,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               RWBUFFER, uint32_t, meet,   "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               SHARED,   uint32_t, sh,     UKL_P1_SHARED,
               TGID0,    uint32_t, c,      ,
               TGID1,    uint32_t, file,   ,
               LID0,     uint32_t, lid,    ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_p1_thread(blk, meet, files + 6u * file, args.phase, c, lid, lane, sh __UKL_ARGS);
#endif
}}

// Part 2b and 2c (`<ukl/part2.h>`, `<ukl/part2_run.h>`): the primitive's walk printed for the writer from the middle
// (`UklP2`), for the rare tokens; each run's rows written once by Part 2a's walk again; its side entries placed.
#include <ukl/part2.h>
"#
        );
        let mut fns = String::new();
        let mut names2 = names.clone();
        for f in reads.iter().chain(&walk) {
            names2.insert(f.to_string(), format!("{p}{f}_P2"));
        }
        for f in reads {
            print_fn_via(&lines, f, &format!("{p}{f}_P2"), "", via, p, &names2, &returns, &mut fns)?;
        }
        // The rare tokens' walk: the primitive and what it calls, not the record's step (the runs are walked by the
        // step table, `<ukl/part2_walk.h>`).
        for f in walk.iter().filter(|f| **f != "run_step") {
            print_fn_via(&lines, f, &format!("{p}{f}_P2"), "UklP2", via, p, &names2, &returns, &mut fns)?;
        }
        out.push_str(&fns);
        let (s_child, s_end_e, s_end_token, s_end_record) = (konst("STEP_TOKEN_CHILD")?, konst("STEP_END_E")?, konst("STEP_END_TOKEN")?, konst("STEP_END_RECORD")?);
        let (s_e_keep, s_e_token, s_e_record) = (konst("STEP_E_KEEP")?, konst("STEP_E_TOKEN")?, konst("STEP_E_RECORD")?);
        let _ = write!(
            out,
            r#"
// Part 2b by the step table (`<ukl/part2_walk.h>`): each entry's ops' arguments (`STEP_ARGS`), what it leaves the
// last token's end (`STEP_E`), the file's end's step (`STEP_END`), a token's numbers and its content's; the
// primitive's walk for the rare tokens.
#define UKL_P2_ARGS(k) {p}STEP_ARGS[k]
#define UKL_P2_E(k) ((uint32_t){p}STEP_E[k])
#define UKL_P2_END(k) {p}STEP_END[k]
#define UKL_P2_END_ARGS(k) {p}STEP_END_ARGS[k]
#define UKL_P2_TOKEN_CODE(k) {p}STEP_TOKEN_CODES[k]
#define UKL_P2_CHILD {s_child}u
#define UKL_P2_END_E {s_end_e}u
#define UKL_P2_END_TOKEN {s_end_token}u
#define UKL_P2_END_RECORD {s_end_record}u
#define UKL_P2_E_KEEP {s_e_keep}u
#define UKL_P2_E_TOKEN {s_e_token}u
#define UKL_P2_E_RECORD {s_e_record}u
#define UKL_P2_PRIMITIVE(src, starts, d, ip, n) {p}{prim}_P2(src, starts, d, ip, n)
#define UKL_P2_PRIM_N {arity}u
#include <ukl/part2_run.h>

// Part 2b: a SIMD group 32 runs, their cells gathered in its write image (`<ukl/part2_walk.h>`); its phase the walk,
// or the groups the fix-up listed in `redo` walked again.
UKL_DEFINE_KERNEL(tier2, {p}p2w,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, aux,    "[n]",
               ROBUFFER, uint32_t, rows,   "[3 * nf]",
               ROBUFFER, uint32_t, redo,   "[n]",
               SHARED,   uint32_t, sh,     UKL_P2_SHARED,
               TGID0,    uint32_t, c,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_p2_groups(blk, files + 6u * file, wt, aux, rows + UKL_P2_ROW * file, redo, args.phase, c, args.n, lane, sh __UKL_ARGS);
#endif
}}

UKL_DEFINE_KERNEL(tier2, {p}p2,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, aux,    "[n]",
               ROBUFFER, uint32_t, rows,   "[3 * nf]",
               RWBUFFER, uint32_t, redo,   "[n]",
               TGID0,    uint32_t, c,      ,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    ukl_p2_thread(blk, files + 6u * file, wt, aux, rows + UKL_P2_ROW * file, redo, args.phase, c * UKL_SIMD_WIDTH + lane, args.n * UKL_SIMD_WIDTH, lane __UKL_ARGS);
#endif
}}
{s2}
// The finish (`<ukl/finish_run.h>`): MAKE, F1, F2 + Z1 and Z2, a lane an item (`{p}fin`), and 16z's three, a SIMD
// group an item with its LZ4 table in threadgroup memory (`{p}zfin`); each phase's items taken by ticket, the grid's
// rows the files.
#include <ukl/finish_run.h>

UKL_DEFINE_KERNEL(tier2, {p}fin,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, pool,   "[n]",
               RWBUFFER, uint32_t, meet,   "[n]",
               RWBUFFER, uint32_t, arrays, "[n]",
               RWBUFFER, uint8_t,  z,      "[n]",
               ROBUFFER, uint32_t, rows,   "[5 * nf]",
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    UklPh r;
    ukl_fin_init(&r, blk, files + 6u * file, wt, pool, meet, arrays, z, (UKL_LOCAL uint32_t*)0, rows + UKL_FIN_ROW * file, args.phase);
    ukl_ph_worker(&r, lane __UKL_ARGS);
#endif
}}

UKL_DEFINE_KERNEL(tier2, {p}zfin,
               ARGS,     {p}BArgs, args,   ,
               RWBUFFER, uint32_t, blk,    "[n]",
               ROBUFFER, uint32_t, files,  "[6 * nf]",
               RWBUFFER, uint8_t,  wt,     "[n]",
               RWBUFFER, uint32_t, pool,   "[n]",
               RWBUFFER, uint32_t, meet,   "[n]",
               RWBUFFER, uint32_t, arrays, "[n]",
               RWBUFFER, uint8_t,  z,      "[n]",
               ROBUFFER, uint32_t, rows,   "[5 * nf]",
               SHARED,   uint32_t, table,  UKL_LZ4E_TABLE,
               TGID1,    uint32_t, file,   ,
               LANE,     uint16_t, lane,   )
{{
#if UKL_T1_SHAPE == 2
    UklPh r;
    ukl_fin_init(&r, blk, files + 6u * file, wt, pool, meet, arrays, z, table, rows + UKL_FIN_ROW * file, args.phase);
    ukl_ph_worker_sg(&r, lane __UKL_ARGS);
#endif
}}
"#
        );
    }
    Ok(out)
}

/// JSON's tier 1 as UKL (`json_aot`'s `tier1.uglykl`) is this printer's of JSON's tier 1 Rust as checked in
/// (`json_aot`'s `tier1.rs`, which parser_tests' `json_rust_is_current` holds to the grammar): a change to the printer
/// is a change to the file. `RERAIL_BLESS=1` writes it again.
#[cfg(test)]
#[test]
fn json_tier1_ukl_is_this_printers() {
    let dir = format!("{}/../json_aot/src", env!("CARGO_MANIFEST_DIR"));
    let rust = std::fs::read_to_string(format!("{dir}/tier1.rs")).unwrap();
    let ukl = tier1(&rust, "json_t1_").unwrap_or_else(|e| panic!("{e}"));
    let path = format!("{dir}/tier1.uglykl");
    if std::env::var_os("RERAIL_BLESS").is_some() {
        std::fs::write(&path, &ukl).unwrap();
    }
    assert!(std::fs::read_to_string(&path).unwrap() == ukl, "{path} is not this printer's: RERAIL_BLESS=1 writes it again");
}
