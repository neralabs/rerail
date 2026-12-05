//! The lexer of strata (decisions 0698 and 0732), written from the grammar's statements: tier 1's records made in
//! layers of masks, each layer read from the ones below it. It replaced `rerail-python-lean`'s hand-written `strata`
//! (item 93's spike), removed once each of 0698's items 93 to 128 was built here (decision 0732).
//!
//! 1. **Classes**: each 64-byte block's classes (each class a mask expression reads), by simdjson's nibble tables
//!    (`class_code`), a union of classes one bit test; and the bytes each `escaped(C)` of a class `C` escapes, by
//!    the odd-run trick with one carry bit from the block before (items 96, 101, 128). Every block's are made once
//!    for the text, in one pass, each block loaded where it is (the source is padded: no block copied).
//!
//! The strata are written for a lexer whose regions have a string reader with a `level` (0698's design of a template's
//! code); for another, none.

use ::bitlex::syntax::{Arg, Expr, Regions, Stmt};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

use super::{Rect, class_code, ident};

/// `out` (tier 1's text) and, for a grammar the strata are written for, the strata after it.
pub(super) fn with_strata(out: String, x: &super::Input<'_>) -> String {
    // A tier-1 function is found whatever its visibility: private, or public where another pass reads it.
    let text = strata(x, &|f: &str| match f.strip_prefix("\nfn ") {
        Some(rest) => ["\nfn ", "\npub fn ", "\npub(crate) fn "].iter().any(|v| out.contains(&format!("{v}{rest}"))),
        None => out.contains(f),
    });
    match text {
        Some(text) => out + &text,
        None => out,
    }
}

/// The regions the strata read: those with a string reader and a level, whose kinds the strata walk (no kind
/// with an `else`, `nests` or `open`: Kotlin's block comments nest, decisions 0625 and 0713, and its lexer stays the
/// token loop's).
fn regions(stmts: &[Stmt]) -> Option<&Regions> {
    stmts.iter().find_map(|s| match s {
        Stmt::Rounds { regions: Some(r), .. }
            if r.level.is_some() && !r.readers.is_empty() && !r.kinds.iter().any(|k| k.empty.is_some() || k.nests.is_some() || k.open.is_some()) =>
        {
            Some(r)
        }
        _ => None,
    })
}

/// Each name an expression reads, and each class an `escaped` reads.
fn names(e: &Expr, out: &mut BTreeSet<String>, escaped: &mut BTreeSet<String>) {
    match e {
        Expr::Name(n) => {
            out.insert(n.clone());
        }
        Expr::Empty => {}
        Expr::Not(a) => names(a, out, escaped),
        Expr::And(a, b) | Expr::Or(a, b) | Expr::Xor(a, b) => {
            names(a, out, escaped);
            names(b, out, escaped);
        }
        Expr::Call(f, args) => {
            for a in args {
                if let Arg::E(x) = a {
                    if let (true, Expr::Name(n)) = (f == "escaped", x) {
                        escaped.insert(n.clone());
                    }
                    names(x, out, escaped);
                }
            }
        }
        Expr::Test { arg, .. } => {
            if let Some(a) = arg {
                names(a, out, escaped);
            }
        }
    }
}

/// Every expression of the lexer's statements (the tree's apart), its regions' and its readers' included.
fn exprs(stmts: &[Stmt]) -> Vec<&Expr> {
    let mut v: Vec<&Expr> = Vec::new();
    for s in stmts {
        match s {
            Stmt::Mask(_, e) | Stmt::Skip(e) | Stmt::Error(_, e) | Stmt::TokenError(_, e) | Stmt::Escape(_, e) | Stmt::Carry(_, e) | Stmt::Next(_, e) => v.push(e),
            Stmt::Count { up, down, reset, .. } => {
                v.extend([up, down]);
                v.extend(reset);
            }
            Stmt::Token { start, through, last, rule, .. } => {
                v.push(start);
                v.extend(through);
                v.extend(last);
                match rule {
                    Some(::bitlex::syntax::TokenRule::Run(e) | ::bitlex::syntax::TokenRule::Pair(e)) => v.push(e),
                    Some(::bitlex::syntax::TokenRule::RunOnce(a, b)) => v.extend([a, b]),
                    Some(::bitlex::syntax::TokenRule::Pairs { mask, three, .. }) => {
                        v.push(mask);
                        v.extend(three);
                    }
                    _ => {}
                }
            }
            Stmt::Rounds { body, regions, .. } => {
                v.extend(exprs(body));
                if let Some(r) = regions {
                    for k in &r.kinds {
                        v.extend([&k.opener, &k.closer]);
                        v.extend(k.or.iter().map(|o| &o.0));
                    }
                    if let Some(l) = &r.level {
                        v.extend([&l.opens, &l.closes]);
                    }
                    for rd in &r.readers {
                        v.extend(rd.refusals.iter().filter_map(|f| f.expr.as_ref()));
                    }
                }
            }
            Stmt::Block { body, .. } | Stmt::Hyp { body, .. } => v.extend(exprs(body)),
            _ => {}
        }
    }
    v
}

/// The strata's Rust for the grammar, or none where they are not written for it.
/// `has` says whether tier 1's text holds a piece the strata read of it (a function, a constant).
fn strata(x: &super::Input<'_>, has: &dyn Fn(&str) -> bool) -> Option<String> {
    let stmts = x.stmts;
    regions(stmts)?;
    let classes: Vec<(&str, [bool; 256])> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Class(name, items) => {
                let mut set = [false; 256];
                for &(lo, hi) in items {
                    for b in lo..=hi.min(255) {
                        set[b as usize] = true;
                    }
                }
                Some((name.as_str(), set))
            }
            _ => None,
        })
        .collect();
    let (mut read, mut esc) = (BTreeSet::new(), BTreeSet::new());
    for e in exprs(stmts) {
        names(e, &mut read, &mut esc);
    }
    // Stratum 1: the classes the masks read, in the grammar's order, and the `escaped` of each class.
    let s1: Vec<&(&str, [bool; 256])> = classes.iter().filter(|(c, _)| read.contains(*c)).collect();
    let s1_esc: Vec<&str> = s1.iter().map(|(c, _)| *c).filter(|c| esc.contains(*c)).collect();
    let mut out = String::new();
    stratum1(&mut out, &s1, &s1_esc);
    let r = regions(stmts)?;
    let mut ms = Masks::new(stmts, &s1, &s1_esc, r);
    if let Err(e) = stratum2(&mut out, &mut ms, r) {
        panic!("the strata's stratum 2: {e}");
    }
    if let Err(e) = stratum2b(&mut out, &mut ms, r) {
        panic!("the strata's stratum 2, variant B: {e}");
    }
    if let Err(e) = stratum3(&mut out, &mut ms, stmts) {
        panic!("the strata's stratum 3: {e}");
    }
    ms.memo = true;
    if let Err(e) = stratum5(&mut out, &mut ms, x, has) {
        panic!("the strata's token starts: {e}");
    }
    ms.memo = false;
    carried(&mut out, &ms);
    derived(&mut out, &ms);
    out.push_str(&ms.functions);
    let out = out.replace("@PAD@", &ms.pad().to_string());
    Some(format!(
        "\n/// The lexer of strata (decisions 0698 and 0732): tier 1's records made in layers of masks, each read from the\n/// ones below it.\npub mod strata {{\n    #[allow(unused_imports)]\n    use super::s;\n    #[allow(unused_imports)]\n    use rerail_simd::prelude::*;\n    #[allow(unused_imports)]\n    use rerail_simd::Simd;\n{out}}}\n"
    ))
}

/// The masks stratum 5 reads, each made once a block from the strata below (items 119, 120, 124): stratum 5's code
/// reads their words, as it reads the carried masks'.
fn derived(out: &mut String, ms: &Masks<'_>) {
    let _ = writeln!(
        out,
        "\n    /// The masks stratum 5 reads, made once a block: {}.\n    pub const DERIVED: usize = {};\n\n    /// The masks stratum 5 reads of blocks `from..to` (of the strata `m`, its strata 1 to 4), after `out`'s.\n    pub fn derived_into(m: &M, from: usize, to: usize, out: &mut Vec<[u64; DERIVED]>) {{\n        for q in from..to {{\n            out.push([{}]);\n        }}\n    }}",
        ms.derived.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", "),
        ms.derived.len(),
        ms.derived.iter().map(|n| format!("m_{}(m, q)", ident(n))).collect::<Vec<_>>().join(", ")
    );
}

/// A class's bytes as a pattern (`matches!`).
fn pattern(set: &[bool; 256]) -> String {
    let mut parts = Vec::new();
    let mut b = 0usize;
    while b < 256 {
        if !set[b] {
            b += 1;
            continue;
        }
        let a = b;
        while b + 1 < 256 && set[b + 1] {
            b += 1;
        }
        parts.push(if a == b { format!("{a:#04x}") } else { format!("{a:#04x}..={b:#04x}") });
        b += 1;
    }
    if parts.is_empty() { "_ if false".to_owned() } else { parts.join(" | ") }
}

/// Stratum 1: a block's classes and escapes (`B`), its carries (`S1`), and a text's blocks made in one pass.
fn stratum1(out: &mut String, s1: &[&(&str, [bool; 256])], esc: &[&str]) {
    let mut pairs: Vec<Vec<Rect>> = Vec::new();
    let codes: Vec<String> = s1.iter().map(|(_, set)| class_code(&mut pairs, set)).collect();
    let _ = writeln!(out, "\n    /// Stratum 1 of a block: each class the masks read, a bit a byte (none past the file's end), and the bytes an odd\n    /// run of each class an `escaped` reads escapes (simdjson's odd-run trick).\n    #[derive(Clone, Copy, Default)]\n    pub struct B {{");
    for (c, _) in s1 {
        let _ = writeln!(out, "        /// Class `{c}`.\n        pub {}: u64,", ident(c));
    }
    for c in esc {
        let _ = writeln!(out, "        /// `escaped({c})`.\n        pub esc_{}: u64,", ident(c));
    }
    let _ = writeln!(out, "    }}\n");
    let zero: Vec<String> = s1.iter().map(|(c, _)| format!("{}: 0", ident(c))).chain(esc.iter().map(|c| format!("esc_{}: 0", ident(c)))).collect();
    let _ = writeln!(out, "    impl Zero for B {{\n        const ZERO: B = B {{ {} }};\n    }}\n", zero.join(", "));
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
        let _ = writeln!(out, "    /// Stratum 1's nibble tables, pair {p} (simdjson's `classify`): a byte's bit `b` is set in both where it is of bit\n    /// `b`'s high and low nibbles.\n    static LO_{p}: [u8; 16] = [{}];\n    static HI_{p}: [u8; 16] = [{}];\n", list(&lo), list(&hi));
    }
    let _ = writeln!(out, "    /// Stratum 1's carries into a block: of each `escaped`, whether the block's first byte is escaped by the run before.\n    #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]\n    pub struct S1 {{");
    for c in esc {
        let _ = writeln!(out, "        pub {}: u64,", ident(c));
    }
    let _ = writeln!(out, "    }}\n");
    let _ = writeln!(out, "    /// Stratum 1 of the block at `base` (the source padded: its 64 bytes loaded where they are), from the carries `k`\n    /// into it (left as those out of it).\n    #[inline(always)]\n    fn class_block(src: &[u8], n: usize, base: usize, k: &mut S1) -> B {{\n        let block: &[u8; 64] = src[base..base + 64].try_into().expect(\"the padded source\");\n        let lv = super::valid(n, base as isize);\n        let v = s::load(block);");
    for p in 0..pairs.len() {
        let _ = writeln!(out, "        let c{p} = s::classify(v, &LO_{p}, &HI_{p});");
    }
    for ((c, _), code) in s1.iter().zip(&codes) {
        let _ = writeln!(out, "        let {} = {code};", ident(c));
    }
    for c in esc {
        let c = ident(c);
        let _ = writeln!(out, "        let esc_{c} = super::escaped_step({c}, &mut k.{c});");
    }
    let at: Vec<String> = esc.iter().map(|c| format!("{}: odd(|c| matches!(c, {}))", ident(c), pattern(&s1.iter().find(|(d, _)| d == c).expect("a class of stratum 1").1))).collect();
    let fields: Vec<String> = s1.iter().map(|(c, _)| ident(c)).chain(esc.iter().map(|c| format!("esc_{}", ident(c)))).collect();
    let _ = writeln!(out, "        B {{ {} }}\n    }}\n", fields.join(", "));
    let _ = writeln!(
        out,
        "    /// Blocks `from..from + out.len()`'s stratum 1 written in `out`, from the carries `c` into block `from` (left as\n    /// those out of its last): a text's blocks each written once, in place.\n    pub fn classes_into(src: &[u8], n: usize, from: usize, c: &mut S1, out: &mut [B]) {{\n        for (j, b) in out.iter_mut().enumerate() {{\n            *b = class_block(src, n, 64 * (from + j), c);\n        }}\n    }}\n\n    /// Stratum 1's carries into block `q`, read from the bytes below it (item 98): of each `escaped`, whether the run of
    /// its class just below the block is odd.
    pub fn s1_at(buf: &[u8], q: usize) -> S1 {{
        let at = 64 * q;
        let odd = |is: fn(u8) -> bool| u64::from(buf[..at].iter().rev().take_while(|&&c| is(c)).count() % 2 == 1);
        S1 {{ @S1AT@ }}
    }}

    /// Stratum 1 of `buf[..n]` (padded, as `lex` reads it), a stratum's array of a block each, made once for the text in one pass (one\n    /// reservation, a write a block).\n    pub fn classes(buf: &[u8], n: usize) -> Vec<B> {{\n        let (mut c, nb) = (S1::default(), n.div_ceil(64));\n        let mut b = begun(nb);\n        b.extend((0..nb).map(|q| class_block(buf, n, 64 * q, &mut c)));\n        ended(&mut b);\n        b\n    }}\n"
    );
    *out = out.replace("@S1AT@", &at.join(", "));
    // The test build's check: each bit against its byte's class, each escape against the run of the class before it.
    let _ = writeln!(out, "    /// Where stratum 1 of `buf[..n]` is not its bytes' classes and escapes, byte by byte (a test build's check).\n    #[cfg(feature = \"test-hooks\")]\n    pub fn classes_differ(buf: &[u8], n: usize) -> Option<String> {{\n        let bs = classes(buf, n);\n        for i in 0..n {{\n            let (b, bit) = (&text(&bs)[i / 64], i % 64);\n            let c = buf[i];");
    for (c, set) in s1 {
        let _ = writeln!(out, "            if (b.{} >> bit & 1 == 1) != matches!(c, {}) {{\n                return Some(format!(\"class `{c}` at byte {{i}}\"));\n            }}", ident(c), pattern(set));
    }
    for c in esc {
        let set = &s1.iter().find(|(d, _)| d == c).expect("a class of stratum 1").1;
        let _ = writeln!(
            out,
            "            // `escaped({c})`: after an odd run of the class.\n            let run = (0..i).rev().take_while(|&j| matches!(buf[j], {p})).count();\n            if (b.esc_{k} >> bit & 1 == 1) != (run % 2 == 1) {{\n                return Some(format!(\"`escaped({c})` at byte {{i}}\"));\n            }}",
            p = pattern(set),
            k = ident(c)
        );
    }
    let _ = writeln!(out, "        }}\n        None\n    }}");
}

/// The masks' compiler: a mask expression's value at block `q` (a Rust expression of `m: &M` and the block's index),
/// each name a stratum's field or a function of the masks the grammar defines (`m_NAME`), written as it is read.
struct Masks<'a> {
    /// Each mask's definition, by name: the last before the regions for the masks the regions read, else the last.
    defs: HashMap<String, &'a Expr>,
    classes: BTreeSet<String>,
    escaped: BTreeSet<String>,
    /// Each region's mask (`o_K`, `f_K`, the hidden bytes, the level's), as stratum 2's field.
    region: HashMap<String, String>,
    /// The counts (`scan C = count(…)`): stratum 3's.
    counts: BTreeSet<String>,
    /// The masks written as functions, and their text.
    written: BTreeSet<String>,
    functions: String,
    /// The carried masks (`fill`, `escaped` of a mask): each one's key, its call, and its arguments' code at block `q`,
    /// inner ones first; and each key's index.
    carried: Vec<(String, &'static str, Vec<String>)>,
    carried_at: HashMap<String, usize>,
    /// Whether a mask's name is read from its words made once a block (stratum 5's code: items 119, 120, 124), and
    /// those masks, each one's index.
    memo: bool,
    derived: Vec<String>,
    derived_at: HashMap<String, usize>,
    /// The blocks the code read so far reaches below and above the block it is made at (`prev`'s and `next`'s), and each
    /// mask function's: a stratum's array holds `PAD` blocks past each end of the text, so no read of it is tested.
    reach: (i32, i32),
    fn_reach: HashMap<String, (i32, i32)>,
}

impl<'a> Masks<'a> {
    fn new(stmts: &'a [Stmt], s1: &[&(&str, [bool; 256])], esc: &[&str], r: &Regions) -> Masks<'a> {
        let mut defs: HashMap<String, &Expr> = HashMap::new();
        for s in stmts {
            if let Stmt::Mask(name, e) = s {
                defs.insert(name.clone(), e);
            }
        }
        let mut region = HashMap::new();
        for (k, kind) in r.kinds.iter().enumerate() {
            region.insert(format!("o_{}", kind.kind), format!("o[{k}]"));
            region.insert(format!("f_{}", kind.kind), format!("f[{k}]"));
        }
        region.insert(r.hidden.clone(), "hidden".to_owned());
        if let Some(l) = &r.level {
            region.insert(l.deep.clone(), "deep".to_owned());
            if let Some((_, a, b)) = &l.nest {
                region.insert(a.clone(), "d0".to_owned());
                region.insert(b.clone(), "d1".to_owned());
            }
        }
        let counts = stmts.iter().filter_map(|s| if let Stmt::Count { name, .. } = s { Some(name.clone()) } else { None }).collect();
        Masks { defs, classes: s1.iter().map(|(c, _)| (*c).to_owned()).collect(), escaped: esc.iter().map(|c| (*c).to_owned()).collect(), region, counts, written: BTreeSet::new(), functions: String::new(), carried: Vec::new(), carried_at: HashMap::new(), memo: false, derived: Vec::new(), derived_at: HashMap::new(), reach: (0, 0), fn_reach: HashMap::new() }
    }

    /// A read at block `q` of code whose own reach is `r`: `q`'s offset from the block the code is made at is its `prev`s'
    /// and `next`s'.
    fn read(&mut self, q: &str, r: (i32, i32)) {
        let at = (q.matches(".wrapping_add(1)").count() + q.matches(" + 1").count()) as i32 - q.matches(".wrapping_sub(1)").count() as i32;
        self.reach = (self.reach.0.min(at + r.0), self.reach.1.max(at + r.1));
    }

    /// The blocks a stratum's array holds past each end of the text: the farthest any read reaches.
    fn pad(&self) -> i32 {
        let derived = self.derived.iter().filter_map(|n| self.fn_reach.get(n)).fold(self.reach, |a, r| (a.0.min(r.0), a.1.max(r.1)));
        (-derived.0).max(derived.1).max(1)
    }

    /// `e`'s value at block `q`.
    fn val(&mut self, e: &Expr, q: &str) -> Result<String, String> {
        let shift = |args: &[Arg]| -> Result<u32, String> {
            match args.get(1) {
                None => Ok(1),
                Some(Arg::N(k)) if (1..64).contains(k) => Ok(*k as u32),
                Some(a) => Err(format!("a shift of {a:?}")),
            }
        };
        Ok(match e {
            Expr::Name(n) if self.region.contains_key(n) => {
                self.read(q, (0, 0));
                format!("m.r({q}).{}", self.region[n])
            }
            Expr::Name(n) if self.defs.contains_key(n) => {
                self.function(n)?;
                if self.memo {
                    self.read(q, (0, 0));
                    let i = match self.derived_at.get(n) {
                        Some(&i) => i,
                        None => {
                            self.derived.push(n.clone());
                            self.derived_at.insert(n.clone(), self.derived.len() - 1);
                            self.derived.len() - 1
                        }
                    };
                    format!("m.dw({i}, {q})")
                } else {
                    self.read(q, self.fn_reach[n.as_str()]);
                    format!("m_{}(m, {q})", ident(n))
                }
            }
            Expr::Name(n) if self.classes.contains(n) => {
                self.read(q, (0, 0));
                format!("m.b({q}).{}", ident(n))
            }
            Expr::Name(n) => return Err(format!("`{n}`: no class, mask or region")),
            Expr::Empty => "0u64".to_owned(),
            Expr::Not(a) => format!("(!{} & m.lv({q}))", self.val(a, q)?),
            Expr::And(a, b) => format!("({} & {})", self.val(a, q)?, self.val(b, q)?),
            Expr::Or(a, b) => format!("({} | {})", self.val(a, q)?, self.val(b, q)?),
            Expr::Xor(a, b) => format!("({} ^ {})", self.val(a, q)?, self.val(b, q)?),
            Expr::Call(f, args) if f == "prev" => {
                let Some(Arg::E(x)) = args.first() else { return Err("prev's mask".into()) };
                let k = shift(args)?;
                format!("({} << {k} | {} >> {})", self.val(x, q)?, self.val(x, &format!("{q}.wrapping_sub(1)"))?, 64 - k)
            }
            Expr::Call(f, args) if f == "next" => {
                let Some(Arg::E(x)) = args.first() else { return Err("next's mask".into()) };
                let k = shift(args)?;
                format!("({} >> {k} | {} << {})", self.val(x, q)?, self.val(x, &format!("{q}.wrapping_add(1)"))?, 64 - k)
            }
            Expr::Call(f, args) if f == "escaped" && matches!(args.first(), Some(Arg::E(Expr::Name(c))) if self.escaped.contains(c)) => {
                let Some(Arg::E(Expr::Name(c))) = args.first() else { unreachable!() };
                self.read(q, (0, 0));
                format!("m.b({q}).esc_{}", ident(c))
            }
            Expr::Call(f, args) if f == "escaped" || f == "fill" => {
                let key = format!("{e:?}");
                let i = match self.carried_at.get(&key) {
                    Some(&i) => i,
                    None => {
                        let want = if f == "fill" { 2 } else { 1 };
                        let mut code = Vec::new();
                        // A carried mask's arguments are made in its pass, before the masks made once.
                        let memo = std::mem::replace(&mut self.memo, false);
                        for a in args {
                            let Arg::E(x) = a else {
                                self.memo = memo;
                                return Err(format!("{f}'s argument {a:?}"));
                            };
                            let v = self.val(x, "q");
                            code.push(match v {
                                Ok(v) => v,
                                Err(e) => {
                                    self.memo = memo;
                                    return Err(e);
                                }
                            });
                        }
                        self.memo = memo;
                        if code.len() != want {
                            return Err(format!("{f} of {} arguments", code.len()));
                        }
                        self.carried.push((key.clone(), if f == "fill" { "fill" } else { "escaped" }, code));
                        self.carried_at.insert(key, self.carried.len() - 1);
                        self.carried.len() - 1
                    }
                };
                self.read(q, (0, 0));
                format!("m.fw({i}, {q})")
            }
            Expr::Test { target, method, k, other: None, .. } if self.counts.contains(target) && method == "eq" && k.unwrap_or(0) == 0 => {
                self.read(q, (0, 0));
                format!("m.c({q}).{}0", ident(target))
            }
            e => return Err(format!("not yet a stratum's: {e:?}")),
        })
    }

    /// Mask `n` written as a function of the strata (`m_NAME`), once.
    fn function(&mut self, n: &str) -> Result<(), String> {
        if !self.written.insert(n.to_owned()) {
            return Ok(());
        }
        let e = self.defs[n];
        let memo = std::mem::replace(&mut self.memo, false);
        let reach = std::mem::take(&mut self.reach);
        let body = self.val(e, "q");
        self.memo = memo;
        let own = std::mem::replace(&mut self.reach, reach);
        self.fn_reach.insert(n.to_owned(), own);
        let body = body?;
        // Made at every block it is read at, inside the padding too, and none past the text: no test of `q`.
        let _ = writeln!(self.functions, "\n    /// Mask `{n}` at block `q` (none past the text).\n    #[inline(always)]\n    fn m_{}(m: &M, q: usize) -> u64 {{\n        ({body}) & m.inside(q)\n    }}", ident(n));
        Ok(())
    }
}

/// Stratum 2: the regions walked left to right over their masks (variant A, as the reference evaluator walks them:
/// `bitlex::eval`'s `walk_regions`), each region's opener the lowest bit of the openers past the last region, its
/// closer one search of its closers' masks; a block's `o_K`, `f_K`, hidden bytes, and the level's.
fn stratum2(out: &mut String, ms: &mut Masks<'_>, r: &Regions) -> Result<(), String> {
    let level = r.level.as_ref().ok_or("a level")?;
    let nk = r.kinds.len();
    let mut ins = Vec::new();
    let mut closers = Vec::new();
    let mut seconds = Vec::new();
    for k in &r.kinds {
        if k.empty.is_some() || k.nests.is_some() || k.open.is_some() {
            return Err(format!("kind `{}`: an `else`, `nests` or `open`, not walked yet", k.kind));
        }
        ins.push(ms.val(&k.opener, "q")?);
        let c = ms.val(&k.closer, "q")?;
        match &k.or {
            Some((c2, _)) => {
                let c2 = ms.val(c2, "q")?;
                closers.push(format!("{c} | {c2}"));
                seconds.push(c2);
            }
            None => {
                closers.push(c);
                seconds.push("0u64".into());
            }
        }
    }
    let (opens, closes) = (ms.val(&level.opens, "q")?, ms.val(&level.closes, "q")?);
    let plain = |a: &str| r.kinds.iter().position(|q| q.kind == a).ok_or_else(|| format!("`after {a}`: no kind"));
    let mut after = Vec::new();
    for k in &r.kinds {
        let v: Vec<String> = k.after.iter().map(|a| plain(a).map(|i| i.to_string())).collect::<Result<_, _>>()?;
        after.push(format!("&[{}]", v.join(", ")));
    }
    let list = |f: &dyn Fn(&::bitlex::syntax::Region) -> String| r.kinds.iter().map(f).collect::<Vec<_>>().join(", ");
    let nest = level.nest.as_ref().map_or(1, |x| usize::from(x.0));
    let _ = writeln!(
        out,
        r#"
    /// The blocks each stratum's array holds past each end of the text, every one zero (as `PADDING` is past the source):
    /// the farthest a mask's `prev`s and `next`s reach from a block of the text, so no read of a stratum is tested.
    pub const PAD: usize = @PAD@;

    /// A stratum's block where nothing holds: the padding's.
    pub trait Zero: Copy {{
        const ZERO: Self;
    }}

    impl Zero for R {{
        const ZERO: R = R {{ o: [0; KINDS], f: [0; KINDS], hidden: 0, deep: 0, d0: 0, d1: 0 }};
    }}

    impl Zero for u64 {{
        const ZERO: u64 = 0;
    }}

    impl<const K: usize> Zero for [u64; K] {{
        const ZERO: [u64; K] = [0; K];
    }}

    /// A stratum's array begun: the `PAD` blocks before the text, room for the text's `nb` and the `PAD` after.
    pub fn begun<T: Zero>(nb: usize) -> Vec<T> {{
        let mut v = Vec::with_capacity(nb + 2 * PAD);
        v.resize(PAD, T::ZERO);
        v
    }}

    /// A stratum's array ended: the `PAD` blocks after the text's.
    pub fn ended<T: Zero>(v: &mut Vec<T>) {{
        v.resize(v.len() + PAD, T::ZERO);
    }}

    /// A stratum's array of `nb` blocks, each zero.
    pub fn zeroed<T: Zero>(nb: usize) -> Vec<T> {{
        vec![T::ZERO; nb + 2 * PAD]
    }}

    /// The text's blocks of a stratum's array (past its padding).
    pub fn text<T>(v: &[T]) -> &[T] {{
        &v[PAD..v.len() - PAD]
    }}

    /// The text's blocks of a stratum's array, to write.
    pub fn text_mut<T>(v: &mut [T]) -> &mut [T] {{
        let n = v.len();
        &mut v[PAD..n - PAD]
    }}

    /// The text's strata as the masks' functions read them: stratum 1's blocks, stratum 2's and 3's, each a stratum's
    /// array (`PAD` blocks past each end of the text), none before each is made.
    #[derive(Clone, Copy)]
    pub struct M<'a> {{
        n: usize,
        b: &'a [B],
        r: &'a [R],
        c: &'a [C],
        /// The carried masks (`carried`), each one's blocks in turn, each its own stratum's array.
        f: &'a [u64],
        /// The masks stratum 5 reads, made once a block (`derived`).
        d: &'a [[u64; DERIVED]],
    }}

    impl<'a> M<'a> {{
        /// The strata of the text of `n` bytes: each a stratum's array of its blocks, or none (not made yet). The one test
        /// of their lengths: every read after it is of a block the padding holds.
        pub fn new(n: usize, b: &'a [B], r: &'a [R], c: &'a [C], f: &'a [u64], d: &'a [[u64; DERIVED]]) -> M<'a> {{
            let w = n.div_ceil(64) + 2 * PAD;
            assert!(b.len() == w && [r.len(), c.len(), d.len()].iter().all(|&l| l == 0 || l == w) && f.len() % w == 0 && f.len() <= CARRIED * w, "the strata padded");
            M {{ n, b, r, c, f, d }}
        }}

        /// The text's bytes.
        pub fn n(&self) -> usize {{
            self.n
        }}

        /// The text's blocks.
        #[inline(always)]
        pub fn nb(&self) -> usize {{
            self.b.len() - 2 * PAD
        }}

        /// Block `q` of the stratum's array `v` (`q` from `-PAD`, wrapped, to `nb + PAD`).
        #[inline(always)]
        fn at<T>(v: &[T], q: usize) -> &T {{
            let i = q.wrapping_add(PAD);
            debug_assert!(i < v.len(), "a stratum read past its padding, or before it is made");
            // SAFETY: `new` tested the arrays' lengths, `nb + 2 * PAD`, and the masks' code reads blocks of the text
            // and the blocks its `prev`s and `next`s reach, `PAD` at most past either end (the generator's `reach`).
            unsafe {{ v.get_unchecked(i) }}
        }}

        /// Stratum 1 at block `q`.
        #[inline(always)]
        pub fn b(&self, q: usize) -> &B {{
            Self::at(self.b, q)
        }}

        /// Stratum 2 at block `q`.
        #[inline(always)]
        pub fn r(&self, q: usize) -> &R {{
            Self::at(self.r, q)
        }}

        /// Stratum 3 at block `q`.
        #[inline(always)]
        pub fn c(&self, q: usize) -> &C {{
            Self::at(self.c, q)
        }}

        /// Mask `i` of those made once a block, at block `q` (none past the text).
        #[inline(always)]
        fn dw(&self, i: usize, q: usize) -> u64 {{
            Self::at(self.d, q)[i]
        }}

        /// Carried mask `i` at block `q` (none past the text; its pass made).
        #[inline(always)]
        fn fw(&self, i: usize, q: usize) -> u64 {{
            let j = (i * self.b.len()).wrapping_add(q).wrapping_add(PAD);
            debug_assert!(j < self.f.len() && q.wrapping_add(PAD) < self.b.len(), "a carried mask read past its padding, or before its pass");
            // SAFETY: as `at`'s, each carried mask its own stratum's array in `f`.
            unsafe {{ *self.f.get_unchecked(j) }}
        }}

        /// Every bit where block `q` is the text's, else none.
        #[inline(always)]
        fn inside(&self, q: usize) -> u64 {{
            u64::from(q < self.nb()).wrapping_neg()
        }}

        /// The bits of block `q` inside the text, with no branch: its bytes before the text's end (`k`, 0 to 64), the low
        /// `k` bits (all 64 from the carry of the shift's 64th).
        #[inline(always)]
        fn lv(&self, q: usize) -> u64 {{
            let k = (self.n as isize).wrapping_sub(q.wrapping_mul(64) as isize).clamp(0, 64) as u32;
            ((1u64 << (k & 63)).wrapping_sub(1) | u64::from(k >> 6).wrapping_neg()) & self.inside(q)
        }}
    }}

    /// The regions' kinds, in the grammar's order: {names}.
    pub const KINDS: usize = {nk};
    /// Each kind's name.
    pub const KIND_NAMES: [&str; KINDS] = [{quoted}];
    /// The kinds each kind opens only after (its region closed at their second closer before it: a tail's string).
    const AFTER: [&[usize]; KINDS] = [{after}];
    /// Each kind resumes the token whose template it closes (a tail).
    const RESUMES: [bool; KINDS] = [{resumes}];
    /// Its closer is not its own (a line comment's line end).
    const OUTSIDE: [bool; KINDS] = [{outside}];
    /// Its closer's bytes, and its second closer's (0: none).
    const BYTES: [usize; KINDS] = [{bytes}];
    const OR_BYTES: [usize; KINDS] = [{or_bytes}];
    /// The level's bound, and how many templates nest.
    const MAX: u8 = {max};
    const NEST: usize = {nest};

    /// Stratum 2 of a block: each kind's openers taken (`o`) and its regions' fills (`f`), the bytes the regions hide,
    /// the level's deep bytes (`deep`), and the depth bits at each region's opener (`d0`, `d1`).
    #[derive(Clone, Copy, Default)]
    pub struct R {{
        pub o: [u64; KINDS],
        pub f: [u64; KINDS],
        pub hidden: u64,
        pub deep: u64,
        pub d0: u64,
        pub d1: u64,
    }}

    /// A block's openers, closers (either closer) and second closers of each kind, and the level's opens and closes.
    struct Ends {{
        ins: [u64; KINDS],
        all: [u64; KINDS],
        second: [u64; KINDS],
        opens: u64,
        closes: u64,
    }}

    #[inline(always)]
    fn ends(m: &M, q: usize) -> Ends {{
        Ends {{ ins: [{ins}], all: [{closers}], second: [{seconds}], opens: {opens}, closes: {closes} }}
    }}

    /// The first bit in `from..to` of the mask whose block `q` is `w(q)`.
    #[inline(always)]
    fn first(from: usize, to: usize, w: impl Fn(usize) -> u64) -> Option<usize> {{
        let mut i = from;
        while i < to {{
            let bits = w(i / 64) >> (i % 64);
            if bits != 0 {{
                return Some(i + bits.trailing_zeros() as usize).filter(|&b| b < to);
            }}
            i = (i / 64 + 1) * 64;
        }}
        None
    }}

    /// Bits `a..b` set of the field `f` picks of each block.
    #[inline(always)]
    fn set(r: &mut [R], a: usize, b: usize, f: impl Fn(&mut R) -> &mut u64) {{
        let mut i = a;
        while i < b {{
            let (q, o) = (i / 64, i % 64);
            let k = (b - i).min(64 - o);
            let bits = if k == 64 {{ !0 }} else {{ ((1u64 << k) - 1) << o }};
            *f(&mut r[q]) |= bits;
            i += k;
        }}
    }}

    /// Stratum 2 of the text whose stratum 1 is `b`: the regions walked left to right (variant A).
    pub fn regions(n: usize, b: &[B]) -> Vec<R> {{
        let m = M::new(n, b, &[], &[], &[], &[]);
        let e: Vec<Ends> = (0..m.nb()).map(|q| ends(&m, q)).collect();
        let mut r = zeroed(m.nb());
        walk(&e, text_mut(&mut r), n, 0, usize::MAX);
        r
    }}

    /// The regions walked from byte `from`, where none is open (no template, no bracket of one), their bits written in
    /// `r`: up to the first byte at or past `until` where a region has closed and none is open again (returned), else to
    /// the text's end (`n`).
    fn walk(e: &[Ends], r: &mut [R], n: usize, from: usize, until: usize) -> usize {{
        let (mut resume, mut last, mut lv) = (from, None::<usize>, 0u8);
        let mut around: Vec<(Option<usize>, u8)> = Vec::with_capacity(NEST);
        // The frames open in templates' code, the templates' and the brackets': `MAX` bounds them.
        let mut total = 0u8;
        loop {{
            // The lowest opener past `resume` of the kinds that may open there.
            let mut best: Option<(usize, usize)> = None;
            for k in 0..KINDS {{
                if !AFTER[k].is_empty() && !(lv == 0 && last.is_some_and(|l| AFTER[k].contains(&l))) {{
                    continue;
                }}
                if let Some(t) = first(resume, best.map_or(n, |b| b.0), |q| e[q].ins[k]) {{
                    best = Some((t, k));
                }}
            }}
            if last.is_some() {{
                // In a template's code: its brackets before the opener.
                let limit = best.map_or(n, |b| b.0);
                let (o, c) = (first(resume, limit, |q| e[q].opens), first(resume, limit, |q| e[q].closes));
                if let Some(at) = o.into_iter().chain(c).min() {{
                    if o == Some(at) {{
                        if total == MAX {{
                            set(r, at, at + 1, |x| &mut x.deep);
                        }} else {{
                            lv += 1;
                            total += 1;
                        }}
                    }} else if lv == 0 {{
                        // A close with a template's frame on top.
                        set(r, at, at + 1, |x| &mut x.deep);
                    }} else {{
                        lv -= 1;
                        total -= 1;
                    }}
                    resume = at + 1;
                    continue;
                }}
            }}
            let Some((t, k)) = best else {{ break }};
            let closer = first(t + 1, n, |q| e[q].all[k]);
            set(r, t, t + 1, |x| &mut x.o[k]);
            if NEST > 1 {{
                let depth = if RESUMES[k] {{ around.len() }} else if last.is_some() {{ around.len() + 1 }} else {{ 0 }};
                if depth & 1 != 0 {{
                    set(r, t, t + 1, |x| &mut x.d0);
                }}
                if depth & 2 != 0 {{
                    set(r, t, t + 1, |x| &mut x.d1);
                }}
            }}
            let Some(c) = closer else {{
                set(r, t, n, |x| &mut x.f[k]);
                set(r, t + 1, n, |x| &mut x.hidden);
                break;
            }};
            set(r, t, c, |x| &mut x.f[k]);
            let wide = (OR_BYTES[k] != 0 && e[c / 64].second[k] >> (c % 64) & 1 == 1).then_some(OR_BYTES[k]);
            if AFTER[k].is_empty() && wide.is_some() {{
                // A template opens at its second closer.
                if last.is_some() {{
                    if around.len() + 1 < NEST {{
                        around.push((last, lv));
                    }} else {{
                        set(r, c, c + 1, |x| &mut x.deep);
                    }}
                }}
                if total == MAX {{
                    set(r, c, c + 1, |x| &mut x.deep);
                }} else {{
                    total += 1;
                }}
                (last, lv) = (Some(k), 0);
            }}
            if RESUMES[k] && wide.is_none() {{
                // Its string ends: the template around it goes on.
                (last, lv) = around.pop().unwrap_or((None, 0));
                total = total.saturating_sub(1);
            }}
            let to = if OUTSIDE[k] {{ c }} else {{ c + wide.unwrap_or(BYTES[k]) }};
            set(r, t + 1, to.min(n), |x| &mut x.hidden);
            resume = to.max(t + 1);
            if last.is_none() && total == 0 && resume >= until {{
                return resume;
            }}
        }}
        n
    }}

    /// Stratum 2's mask of a name the regions make (`o_K`, `f_K`, the hidden bytes, the level's), a block each.
    pub fn region_mask(r: &[R], name: &str) -> Option<Vec<u64>> {{
        let pick: fn(&R) -> u64 = match name {{
{picks}
            _ => return None,
        }};
        Some(text(r).iter().map(pick).collect())
    }}
"#,
        names = r.kinds.iter().map(|k| format!("`{}`", k.kind)).collect::<Vec<_>>().join(", "),
        quoted = list(&|k| format!("\"{}\"", k.kind)),
        after = after.join(", "),
        resumes = list(&|k| k.resumes.to_string()),
        outside = list(&|k| k.outside.to_string()),
        bytes = list(&|k| k.bytes.to_string()),
        or_bytes = list(&|k| k.or.as_ref().map_or(0, |o| o.1).to_string()),
        max = level.max,
        ins = ins.join(", "),
        closers = closers.join(", "),
        seconds = seconds.join(", "),
        picks = {
            let mut v: Vec<(&String, &String)> = ms.region.iter().collect();
            v.sort();
            v.iter().map(|(n, f)| format!("            \"{n}\" => |r| r.{f},")).collect::<Vec<_>>().join("\n")
        },
    );
    Ok(())
}

/// Stratum 3: each count (`scan C = count(U, D) max N`) a block at a time, a prefix sum over its 64 lanes (four
/// registers of 16, each its four shifted adds, the count carried in added first), clamped at 0 as a count is by a
/// prefix minimum where the sum goes below it (one test skips it), and past `N` a refusal (item 95). Out comes where
/// it is 0 after each byte (`C.eq(0)`).
fn stratum3(out: &mut String, ms: &mut Masks<'_>, stmts: &[Stmt]) -> Result<(), String> {
    let counts: Vec<(&String, &Expr, &Expr, u32)> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Count { name, up, down, reset: None, max } => Some(Ok((name, up, down, *max))),
            Stmt::Count { name, .. } => Some(Err(format!("count `{name}`: a reset, not a stratum's yet"))),
            _ => None,
        })
        .collect::<Result<_, _>>()?;
    let _ = writeln!(out, "\n    /// Stratum 3 of a block: where each count is 0 after the byte.\n    #[derive(Clone, Copy, Default)]\n    pub struct C {{");
    for (name, ..) in &counts {
        let _ = writeln!(out, "        /// `{name}.eq(0)`.\n        pub {}0: u64,", ident(name));
    }
    let _ = writeln!(out, "    }}\n\n    impl Zero for C {{\n        const ZERO: C = C {{ {} }};\n    }}", counts.iter().map(|(name, ..)| format!("{}0: 0", ident(name))).collect::<Vec<_>>().join(", "));
    if counts.is_empty() {
        let _ = writeln!(out, "\n    pub fn counts(n: usize, b: &[B], r: &[R]) -> (Vec<C>, bool) {{\n        let _ = (n, r);\n        (zeroed(b.len() - 2 * PAD), false)\n    }}");
        return Ok(());
    }
    if counts.iter().any(|c| c.3 > 100) {
        return Err("a count's bound past 100: its lanes are bytes".into());
    }
    out.push_str(
        r#"
    type L = Simd<u8, 16>;
    type D = Simd<i8, 16>;

    /// A block's mask as its 64 lanes, four registers of 16: -1 where the bit is set, else 0. Each byte of the mask is
    /// spread over 8 lanes by one table lookup, and each lane keeps its own bit.
    #[inline(always)]
    fn lanes(m: u64) -> [D; 4] {
        let b = m.to_le_bytes();
        let t = L::from_array([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 0, 0, 0, 0, 0, 0, 0, 0]);
        let bit = L::from_array([1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);
        let r = |k: u8| {
            let ix = L::from_array([2 * k, 2 * k, 2 * k, 2 * k, 2 * k, 2 * k, 2 * k, 2 * k, 2 * k + 1, 2 * k + 1, 2 * k + 1, 2 * k + 1, 2 * k + 1, 2 * k + 1, 2 * k + 1, 2 * k + 1]);
            (t.swizzle_dyn(ix) & bit).simd_ne(L::splat(0)).to_int()
        };
        [r(0), r(1), r(2), r(3)]
    }

    /// A register's inclusive prefix sum: four shifted adds.
    #[inline(always)]
    fn prefix_sum(x: D) -> D {
        let x = x + x.shift_elements_right::<1>(0);
        let x = x + x.shift_elements_right::<2>(0);
        let x = x + x.shift_elements_right::<4>(0);
        x + x.shift_elements_right::<8>(0)
    }

    /// A register's inclusive prefix minimum: four shifted minimums.
    #[inline(always)]
    fn prefix_min(x: D) -> D {
        let x = x.simd_min(x.shift_elements_right::<1>(i8::MAX));
        let x = x.simd_min(x.shift_elements_right::<2>(i8::MAX));
        let x = x.simd_min(x.shift_elements_right::<4>(i8::MAX));
        x.simd_min(x.shift_elements_right::<8>(i8::MAX))
    }

    /// One block of a count from `carry` (`up` adds one, else `down` takes one away, none below 0): the bits where it
    /// is 0 after the byte, the count carried out (at most `max + 1`), and whether it passes `max`. A block with
    /// neither is one test.
    #[inline(always)]
    fn count_block(up: u64, down: u64, carry: i8, max: i8) -> (u64, i8, bool) {
        if up | down == 0 {
            return (if carry == 0 { !0 } else { 0 }, carry, false);
        }
        let (u, d) = (lanes(up), lanes(down & !up));
        let mut s = [D::splat(0); 4];
        let mut c = D::splat(carry);
        for k in 0..4 {
            s[k] = prefix_sum(d[k] - u[k]) + c;
            c = D::splat(s[k][15]);
        }
        let neg = (s[0].simd_min(s[1]).simd_min(s[2].simd_min(s[3]))).simd_lt(D::splat(0)).any();
        if neg {
            let mut m = D::splat(0);
            for x in &mut s {
                let pm = prefix_min(*x).simd_min(m);
                m = D::splat(pm[15]);
                *x -= pm;
            }
        }
        let over = (s[0].simd_max(s[1]).simd_max(s[2].simd_max(s[3]))).simd_gt(D::splat(max)).any();
        let z = |x: D| x.simd_eq(D::splat(0)).to_bitmask() as u64 & 0xffff;
        (z(s[0]) | z(s[1]) << 16 | z(s[2]) << 32 | z(s[3]) << 48, s[3][15].min(max + 1), over)
    }
"#,
    );
    out.push_str(
        r#"
    /// A count's run over a range of bytes (item 98), from the count `x` before it: `max(x, lo) + add` after it, and its
    /// highest `max(x + p, q)` in it (past the bound: refused). Runs compose (`then`), so a chunk's is its blocks'.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Run {
        pub lo: i32,
        pub add: i32,
        pub p: i32,
        pub q: i32,
    }

    impl Run {
        /// No bytes.
        pub const NONE: Run = Run { lo: 0, add: 0, p: i32::MIN / 2, q: i32::MIN / 2 };

        /// This run, then `b`.
        #[inline(always)]
        pub fn then(self, b: Run) -> Run {
            Run { lo: self.lo.max(b.lo - self.add), add: self.add + b.add, p: self.p.max(b.p + self.add), q: self.q.max(b.p + self.lo + self.add).max(b.q) }
        }

        /// The count after the run from `x`, and its highest in it.
        #[inline(always)]
        pub fn apply(self, x: i32) -> (i32, i32) {
            (x.max(self.lo) + self.add, (x + self.p).max(self.q))
        }
    }

    /// A block's run of a count (`up` adds one, else `down` takes one away, none below 0), from the prefix sums of its
    /// lanes: the sum, its lowest (`lo` = minus it, at least 0), its highest, and the highest from a count of 0.
    #[inline(always)]
    pub fn count_run(up: u64, down: u64) -> Run {
        if up | down == 0 {
            return Run::NONE;
        }
        let (u, d) = (lanes(up), lanes(down & !up));
        let mut s = [D::splat(0); 4];
        let mut c = D::splat(0);
        for k in 0..4 {
            s[k] = prefix_sum(d[k] - u[k]) + c;
            c = D::splat(s[k][15]);
        }
        let sum = i32::from(s[3][15]);
        let (mut low, mut high, mut from0) = (0i32, i32::MIN / 2, i32::MIN / 2);
        let mut m = D::splat(0);
        for x in &s {
            let pm = prefix_min(*x).simd_min(m);
            m = D::splat(pm[15]);
            low = low.min(i32::from(pm[15]));
            high = high.max(i32::from(x.reduce_max()));
            from0 = from0.max(i32::from((*x - pm).reduce_max()));
        }
        Run { lo: -low, add: sum, p: high, q: from0 }
    }
"#,
    );
    let mut ups = Vec::new();
    for (_, up, down, _) in &counts {
        ups.push((ms.val(up, "q")?, ms.val(down, "q")?));
    }
    let _ = writeln!(out, "\n    /// Stratum 3 of the text whose strata 1 and 2 are `b` and `r`, a block each, and whether a count passes its bound\n    /// (the file is refused).\n    pub fn counts(n: usize, b: &[B], r: &[R]) -> (Vec<C>, bool) {{\n        let m = M::new(n, b, r, &[], &[], &[]);\n        let mut c = begun(m.nb());\n        let over = counts_in(&m, 0, m.nb(), &mut [0; COUNTS], &mut c);\n        ended(&mut c);\n        (c, over)\n    }}\n\n    /// Stratum 3 of blocks `from..to` after `out`'s, from the counts `k` before them (left as those after them), and\n    /// whether a count passes its bound.\n    pub fn counts_in(m: &M, from: usize, to: usize, k: &mut [i8; COUNTS], out: &mut Vec<C>) -> bool {{\n        let mut over = false;\n        for q in from..to {{");
    for (i, ((name, _, _, max), (up, down))) in counts.iter().zip(&ups).enumerate() {
        let k = ident(name);
        let _ = writeln!(out, "            // `{name}`\n            let (z_{k}, c_{k}, o_{k}) = count_block({up}, {down}, k[{i}], {max});\n            k[{i}] = c_{k};\n            over |= o_{k};");
    }
    let fields: Vec<String> = counts.iter().map(|(name, ..)| format!("{k}0: z_{k} & m.lv(q)", k = ident(name))).collect();
    let _ = writeln!(out, "            out.push(C {{ {} }});\n        }}\n        over\n    }}", fields.join(", "));
    let _ = writeln!(out, "\n    /// Each count's bound.\n    pub const MAXES: [i8; COUNTS] = [{}];\n\n    /// Each count's run over blocks `from..to` (their blocks' composed).\n    pub fn run_in(m: &M, from: usize, to: usize) -> [Run; COUNTS] {{\n        let mut x = [Run::NONE; COUNTS];\n        for q in from..to {{\n            let r = [{}];\n            for i in 0..COUNTS {{\n                x[i] = x[i].then(r[i]);\n            }}\n        }}\n        x\n    }}", counts.iter().map(|c| c.3.to_string()).collect::<Vec<_>>().join(", "), ups.iter().map(|(u, d)| format!("count_run({u}, {d})")).collect::<Vec<_>>().join(", "));
    let _ = writeln!(out, "\n    /// The counts, in the grammar's order: {}.\n    pub const COUNTS: usize = {};\n\n    /// Each block's run of each count (`Run`), from strata 1 and 2.\n    pub fn runs(n: usize, b: &[B], r: &[R]) -> Vec<[Run; COUNTS]> {{\n        let m = &M::new(n, b, r, &[], &[], &[]);\n        (0..m.nb()).map(|q| [{}]).collect()\n    }}", counts.iter().map(|c| format!("`{}`", c.0)).collect::<Vec<_>>().join(", "), counts.len(), ups.iter().map(|(u, d)| format!("count_run({u}, {d})")).collect::<Vec<_>>().join(", "));
    Ok(())
}

/// Stratum 2, variant B (item 95): a block's regions from a fixed sequence of bit operations, no step inside it, in
/// three layers, each a machine carried from block to block:
///
/// 1. triples: the runs of exactly three of a quote no escape escapes, a machine of three states (none, and a triple of
///    each quote) whose bytes' functions are composed by Kogge–Stone;
/// 2. one-line strings: each quote outside the triples swaps none and its string (by the prefix XOR of each quote where
///    no quote of one lies in a string of the other, else the machine), a line end no escape escapes ends one;
/// 3. comments: from each opener in none outside them to its closer, by one addition's carries.
///
/// Each layer reads the ones below it as if the ones above were not there; where that would be wrong a mask says so
/// (a run of four quotes, a triple's opener in a string or a comment, a string open at a line end that ends no comment,
/// an escaped quote outside the regions), and so does a string of the interpolation's flag that holds an interpolation's
/// opener: there the regions are walked by variant A, from the last byte B knows none is open, to the first byte past
/// it where none is again, and B goes on from there. Written for a reader of two quotes with triples and one comment's
/// kind (a closer of one class `outside`); for another, B is A alone.
fn stratum2b(out: &mut String, ms: &mut Masks<'_>, r: &Regions) -> Result<(), String> {
    let rd = &r.readers[0];
    let comments: Vec<(usize, &::bitlex::syntax::Region)> = r.kinds.iter().enumerate().filter(|(_, k)| k.outside).collect();
    let fit = rd.quotes.len() == 2 && rd.triple && comments.len() == 1 && rd.interpolation.is_some();
    let names = |e: &Expr| matches!(e, Expr::Name(_));
    if !fit || !names(&comments[0].1.opener) || !names(&comments[0].1.closer) {
        let _ = writeln!(out, "\n    /// Stratum 2 of the text whose stratum 1 is `b` (variant B: none written for this grammar, so variant A).\n    pub fn regions_b(n: usize, b: &[B]) -> (Vec<R>, usize) {{\n        (regions(n, b), 0)\n    }}\n\n    /// Stratum 2 by chunks (none written for this grammar: read serially).\n    pub fn regions_chunked(n: usize, b: &[B], _blocks: usize, _counts: &mut Counts) -> Vec<R> {{\n        regions(n, b)\n    }}");
        return Ok(());
    }
    let kind = |name: String| r.kinds.iter().position(|k| k.kind == name).ok_or(format!("no kind `{name}`"));
    let x = |q: &str| q.chars().next().unwrap_or('q').to_string();
    let (qx, qy) = (&rd.quotes[0], &rd.quotes[1]);
    let (x1, y1, x3, y3) = (kind(format!("{}1", x(qx)))?, kind(format!("{}1", x(qy)))?, kind(format!("{}3", x(qx)))?, kind(format!("{}3", x(qy)))?);
    let (fx1, fy1, fx3, fy3) = (kind(format!("f{}1", x(qx)))?, kind(format!("f{}1", x(qy)))?, kind(format!("f{}3", x(qx)))?, kind(format!("f{}3", x(qy)))?);
    let ck = comments[0].0;
    let flag = format!("{}_q", rd.interpolation.as_ref().expect("checked").flag);
    let (vqx, vqy) = (ms.val(&Expr::Name(qx.clone()), "q")?, ms.val(&Expr::Name(qy.clone()), "q")?);
    let (nqx, nqy) = (ms.val(&Expr::Name(qx.clone()), "q + 1")?, ms.val(&Expr::Name(qy.clone()), "q + 1")?);
    let (pqx, pqy) = (ms.val(&Expr::Name(qx.clone()), "q.wrapping_sub(1)")?, ms.val(&Expr::Name(qy.clone()), "q.wrapping_sub(1)")?);
    let esc = format!("esc_{}", ident(&rd.escape));
    // Its reads reach as far as `nqx`'s and `pqx`'s.
    let vesc = |q: &str| format!("m.b({q}).{esc}");
    let (open, close) = (ms.val(&comments[0].1.opener, "q")?, ms.val(&comments[0].1.closer, "q")?);
    let fq = ms.val(&Expr::Name(flag.clone()), "q")?;
    let iopen = ms.val(&Expr::Name("i_open".into()), "q")?;
    let (tx1, ty1, tx3, ty3) = (kind(format!("t{}1", x(qx)))?, kind(format!("t{}1", x(qy)))?, kind(format!("t{}3", x(qx)))?, kind(format!("t{}3", x(qy)))?);
    let spec = kind("spec".into())?;
    let mut v = |n: &str, at: &str| ms.val(&Expr::Name(n.into()), at);
    let (opens, closes, rbrace, nrbrace, colon, lbrace, lf) = (v("opens", "q")?, v("closes", "q")?, v("rbrace", "q")?, v("rbrace", "q + 1")?, v("colon", "q")?, v("lbrace", "q")?, v("lf", "q")?);
    let _ = write!(
        out,
        r#"
    /// A machine of three states over a block's 64 bytes, none (0), X (1) and Y (2): at a bit of `ex` none and X swap,
    /// at one of `ey` none and Y, at one of `r` X and Y become none. Each byte's function is two bit planes a start state
    /// (the state's code after the byte, low bit and high bit), and the functions of the bytes are composed by
    /// Kogge–Stone: six rounds, in each every byte's function after the function of the bytes `d` below it, by masks.
    /// Out comes each start state's planes of the state after each byte.
    #[inline(always)]
    fn machine(ex: u64, ey: u64, r: u64) -> [[u64; 2]; 3] {{
        let mut f = [[ex, ey], [!(ex | r), 0], [0, !(ey | r)]];
        macro_rules! round {{
            ($d:expr) => {{{{
                let low = !(!0u64 << $d);
                let mut g = [[0u64; 2]; 3];
                for (s, gs) in g.iter_mut().enumerate() {{
                    // The state after the bytes `d` below, from start state `s` (`s` itself below the block's start).
                    let wl = (f[s][0] << $d) | if s == 1 {{ low }} else {{ 0 }};
                    let wh = (f[s][1] << $d) | if s == 2 {{ low }} else {{ 0 }};
                    let wc = !(wl | wh);
                    for k in 0..2 {{
                        gs[k] = (wc & f[0][k]) | (wl & f[1][k]) | (wh & f[2][k]);
                    }}
                }}
                f = g;
            }}}};
        }}
        round!(1);
        round!(2);
        round!(4);
        round!(8);
        round!(16);
        round!(32);
        f
    }}

    /// The planes of the state after each byte from start state `s`, and the state after the block's last byte.
    #[inline(always)]
    fn run_from(f: &[[u64; 2]; 3], s: u8) -> (u64, u64, u8) {{
        let [lo, hi] = f[usize::from(s)];
        (lo, hi, ((lo >> 63) | ((hi >> 63) << 1)) as u8)
    }}

    /// Bit `i` the parity of `x`'s bits `0..=i`: six shifted XORs.
    #[inline(always)]
    fn prefix_xor(x: u64) -> u64 {{
        let x = x ^ (x << 1);
        let x = x ^ (x << 2);
        let x = x ^ (x << 4);
        let x = x ^ (x << 8);
        let x = x ^ (x << 16);
        x ^ (x << 32)
    }}

    /// The one-line strings' machine's shortcut: each quote's strings by a prefix XOR of its quotes (simdjson's), where
    /// no quote of one lies in a string of the other and no string is open at an `r`; else none.
    #[inline(always)]
    fn by_parity(ex: u64, ey: u64, r: u64, s: u8) -> Option<(u64, u64, u8)> {{
        let lo = prefix_xor(ex) ^ if s == 1 {{ !0 }} else {{ 0 }};
        let hi = prefix_xor(ey) ^ if s == 2 {{ !0 }} else {{ 0 }};
        let (lb, hb) = (lo << 1 | u64::from(s == 1), hi << 1 | u64::from(s == 2));
        if (ex & hb) | (ey & lb) | (r & (lo | hi)) != 0 {{
            return None;
        }}
        Some((lo, hi, ((lo >> 63) | ((hi >> 63) << 1)) as u8))
    }}

    /// The planes of a state that holds from `s` until the first bit of `r` (where it becomes none), with no other
    /// events.
    #[inline(always)]
    fn hold(s: u8, r: u64) -> (u64, u64, u8) {{
        let until = if r == 0 {{ !0 }} else {{ !(!0u64 << r.trailing_zeros()) }};
        let (lo, hi) = (if s == 1 {{ until }} else {{ 0 }}, if s == 2 {{ until }} else {{ 0 }});
        (lo, hi, ((lo >> 63) | ((hi >> 63) << 1)) as u8)
    }}

    /// The bits of run `run` from each bit of `s` on (`fill(s, ~run)`), `cin` the fill's carry from the block before (left
    /// as the one out of this block).
    #[inline(always)]
    fn run_fill(s: u64, run: u64, cin: &mut u64) -> u64 {{
        let (a, b) = (s, run | s);
        let c = a.wrapping_add(b).wrapping_add(*cin) ^ a ^ b;
        let f = s | (run & c);
        *cin = f >> 63;
        f
    }}

    /// Variant B's carries into a block: the triples' and the one-line strings' machines' states, whether the open one
    /// is of the interpolation's flag (a fill's carry each), the comments' carry, and the bytes a triple's closer from the
    /// block before takes (bits 0 and 1). None open: all 0.
    #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
    pub struct RB {{
        pub t0: u8,
        pub tf: u64,
        pub s0: u8,
        pub sf: u64,
        pub cc: u64,
        pub taken: u64,
        /// Where the block starts: in strings and code (0), an interpolation's code (1), its format spec (2).
        pub m: u8,
        /// The kind of string the interpolation is in (1 to 4, `TAILS`), its code's bracket level, and whether the
        /// string open (`t0`, `s0`) is its tail.
        pub tk: u8,
        pub lv: u8,
        pub tail: u8,
    }}

    /// Variant B over block `q`'s bytes `live` (those from where none is open on), from the carries `k` into it (left as
    /// those out of it): its regions' bits ORed into `r`. False where B's reading is wrong (nothing written).
    #[inline(always)]
    fn b_block(m: &M, q: usize, live: u64, k: &mut RB, r: &mut R) -> bool {{
        match b_shared(m, q, live) {{
            Some(z) => b_lane(&z, k, r) == 0,
            None => false,
        }}
    }}

    /// What variant B reads of block `q`'s bytes `live` whatever its carries (item 100's shared layers, made once a
    /// block for every lane): the quotes no escape escapes and their runs of three, the triples' machine, the line
    /// ends, the comments' openers, the escaped quotes, the flag and the interpolations' openers. None where a run of
    /// four quotes or more is in it (B's reading is wrong).
    #[derive(Clone, Copy)]
    pub struct Sh {{
        qx: u64,
        qy: u64,
        r3x: u64,
        r3y: u64,
        /// The triples' machine run from each of its states (item 115).
        t: [(u64, u64, u8); 3],
        close: u64,
        rr: u64,
        esc: u64,
        open: u64,
        qesc: u64,
        fq: u64,
        iopen: u64,
        opens: u64,
        closes: u64,
        rbrace: u64,
        colon: u64,
        /// The byte before each `}}` (a format spec's closer), and the bytes a spec may not hold.
        spec_c: u64,
        bad_spec: u64,
    }}

    #[inline(always)]
    fn b_shared(m: &M, q: usize, live: u64) -> Option<Sh> {{
        let whole = live == !0;
        // The quotes no escape escapes, and the block's and its neighbours' (none below `live`).
        let (qx, qy) = (({vqx}) & !({esc_q}) & live, ({vqy}) & !({esc_q}) & live);
        let (nx, ny) = (({nqx}) & !({esc_n}), ({nqy}) & !({esc_n}));
        let (px, py) = if whole {{ (({pqx}) & !({esc_p}), ({pqy}) & !({esc_p})) }} else {{ (0, 0) }};
        let runs = |q: u64, nq: u64, pq: u64| {{
            let (q1, q2, q3) = (q >> 1 | nq << 63, q >> 2 | nq << 62, q >> 3 | nq << 61);
            (q & q1 & q2 & !(q << 1 | pq >> 63) & !q3, q & q1 & q2 & q3)
        }};
        let (r3x, r4x) = runs(qx, nx, px);
        let (r3y, r4y) = runs(qy, ny, py);
        if r4x | r4y != 0 {{
            return None;
        }}
        let r3 = r3x | r3y;
        let close = ({close}) & live;
        Some(Sh {{
            qx,
            qy,
            r3x,
            r3y,
            t: if r3 == 0 {{
                [hold(0, 0), hold(1, 0), hold(2, 0)]
            }} else {{
                let m3 = machine(r3x, r3y, 0);
                [run_from(&m3, 0), run_from(&m3, 1), run_from(&m3, 2)]
            }},
            close,
            rr: close & !({esc_q}),
            esc: {esc_q},
            open: ({open}) & live,
            qesc: (({vqx}) | ({vqy})) & ({esc_q}) & live,
            fq: {fq},
            iopen: ({iopen}) & live,
            opens: ({opens}) & live,
            closes: ({closes}) & live,
            rbrace: ({rbrace}) & live,
            colon: ({colon}) & live,
            spec_c: (({rbrace}) >> 1 | ({nrbrace}) << 63) & live,
            bad_spec: (({lbrace}) | ({lf})) & live,
        }})
    }}

    /// What B's layers read of a block (its masks shifted so a segment starts at bit 0), from the carries `k`.
    #[derive(Clone, Copy)]
    struct Lay {{
        t_open: u64,
        tl: u64,
        th: u64,
        ta: u64,
        t_close: u64,
        ex: u64,
        ey: u64,
        sl: u64,
        sh: u64,
        s_open: u64,
        s_close: u64,
        in1: u64,
        comment: u64,
        cstart: u64,
        ft: u64,
        fs: u64,
        t1: u8,
        s1: u8,
        tf: u64,
        sf: u64,
        cc: u64,
        wrong: u64,
        /// The interpolations' openers in a string of the flag.
        iev: u64,
    }}

    /// B's three layers over a block from what it reads whatever its carries (`z`), from the carries `k`.
    #[inline(always)]
    fn layers(z: &Sh, k: &RB) -> Lay {{
        let Sh {{ qx, qy, r3x, r3y, close, rr, .. }} = *z;
        // 1. Triples.
        let r3 = r3x | r3y;
        let (tl, th, t1) = z.t[usize::from(k.t0)];
        let ta = tl | th;
        let tb = ta << 1 | u64::from(k.t0 != 0);
        let t_close = r3 & tb & !ta;
        let t_open = r3 & !tb;
        let tr = tb | ta | t_close << 1 | t_close << 2 | k.taken;
        // 2. One-line strings, outside the triples; a line end no escape escapes ends one.
        let (ex, ey) = (qx & !tr, qy & !tr);
        let (sl, sh, s1) = if ex | ey == 0 {{ hold(k.s0, rr) }} else {{ by_parity(ex, ey, rr, k.s0).unwrap_or_else(|| run_from(&machine(ex, ey, rr), k.s0)) }};
        let sa = sl | sh;
        let sb = sa << 1 | u64::from(k.s0 != 0);
        // 3. Comments: an opener in none outside the strings generates, every byte but a closer propagates.
        let g = z.open & !tr & !sb;
        let a = !close | g;
        let (x, o1) = a.overflowing_add(g);
        let (x, o2) = x.overflowing_add(k.cc);
        let cin = k.cc;
        let comment = g | (a & (x ^ a ^ g));
        let cstart = g & !(comment << 1 | cin);
        let lend = comment << 1 | cin;
        // The layers' guesses, checked.
        let wrong = (t_open & (sb | comment)) | (rr & sb & !tr & !lend) | (close & z.esc & sb & lend) | (z.qesc & !tr & !sb & !comment);
        // Each region's kind, at its opener: of the flag or not, filled over its run.
        let fq = z.fq;
        let (mut tf, mut sf) = (k.tf, k.sf);
        let ft = run_fill(t_open & fq, ta, &mut tf);
        let s_open = (ex | ey) & !sb & !comment;
        let in1 = sa & !comment;
        let fs = run_fill(s_open & fq, in1, &mut sf);
        let (sl, sh) = (sl & !comment, sh & !comment);
        let iev = z.iopen & ((ft & ta & !t_open) | (fs & in1 & !s_open));
        let s_close = (ex | ey) & sb & !sa & !comment;
        Lay {{ t_open, tl, th, ta, t_close, ex, ey, sl, sh, s_open, s_close, in1, comment, cstart, ft, fs, t1, s1, tf, sf, cc: u64::from(o1 | o2), wrong, iev }}
    }}

    /// The layers' regions `l` written into `r` at bit `pos` on: their fills and openers below `kf`, their hidden bytes
    /// below `kh`; the bits `cr` (a string carried in) are a tail's, of kind `tail`; `taken` the hidden bits a triple's
    /// closer from the block before takes.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn put(l: &Lay, z: &Sh, kf: u64, kh: u64, cr: u64, tail: usize, pos: u32, taken: u64, r: &mut R) {{
        let fq = z.fq;
        let (ft, fs) = (l.ft, l.fs);
        let (tl, th, sl, sh) = (l.tl & !cr & kf, l.th & !cr & kf, l.sl & !cr & kf, l.sh & !cr & kf);
        r.o[{x3}] |= (l.t_open & z.r3x & !fq & kf) << pos;
        r.o[{fx3}] |= (l.t_open & z.r3x & fq & kf) << pos;
        r.o[{y3}] |= (l.t_open & z.r3y & !fq & kf) << pos;
        r.o[{fy3}] |= (l.t_open & z.r3y & fq & kf) << pos;
        r.f[{x3}] |= (tl & !ft) << pos;
        r.f[{fx3}] |= (tl & ft) << pos;
        r.f[{y3}] |= (th & !ft) << pos;
        r.f[{fy3}] |= (th & ft) << pos;
        r.o[{x1}] |= (l.s_open & l.ex & !fq & kf) << pos;
        r.o[{fx1}] |= (l.s_open & l.ex & fq & kf) << pos;
        r.o[{y1}] |= (l.s_open & l.ey & !fq & kf) << pos;
        r.o[{fy1}] |= (l.s_open & l.ey & fq & kf) << pos;
        r.f[{x1}] |= (sl & !fs) << pos;
        r.f[{fx1}] |= (sl & fs) << pos;
        r.f[{y1}] |= (sh & !fs) << pos;
        r.f[{fy1}] |= (sh & fs) << pos;
        r.o[{ck}] |= (l.cstart & kf) << pos;
        r.f[{ck}] |= (l.comment & kf) << pos;
        if cr != 0 {{
            r.f[tail] |= (cr & kf) << pos;
        }}
        r.hidden |= ((((l.ta & !l.t_open) | l.t_close | l.t_close << 1 | l.t_close << 2 | (l.in1 & !l.s_open) | l.s_close | (l.comment & !l.cstart)) & kh) << pos) | taken;
    }}

    /// The template kinds (1 to 4: the flag's strings of X, Y, X's triples, Y's) each tail's kind.
    const TAILS: [usize; 5] = [0, {tx1}, {ty1}, {tx3}, {ty3}];

    /// The carries in the tail of template kind `tk` (its string open, of the flag).
    #[inline(always)]
    fn tail_rb(tk: u8) -> RB {{
        match tk {{
            1 | 2 => RB {{ s0: tk, sf: 1, tk, tail: 1, ..RB::default() }},
            _ => RB {{ t0: tk - 2, tf: 1, tk, tail: 1, ..RB::default() }},
        }}
    }}

    /// What B reads whatever its carries, its masks shifted down by `p` (a segment's bytes from bit 0; the bytes past
    /// the block none of them, which leave every layer as it is).
    #[inline(always)]
    fn shifted(z: &Sh, p: u32) -> Sh {{
        if p == 0 {{
            return *z;
        }}
        let (r3x, r3y) = (z.r3x >> p, z.r3y >> p);
        Sh {{
            qx: z.qx >> p,
            qy: z.qy >> p,
            r3x,
            r3y,
            t: if r3x | r3y == 0 {{
                [hold(0, 0), hold(1, 0), hold(2, 0)]
            }} else {{
                let m3 = machine(r3x, r3y, 0);
                [run_from(&m3, 0), run_from(&m3, 1), run_from(&m3, 2)]
            }},
            close: z.close >> p,
            rr: z.rr >> p,
            esc: z.esc >> p,
            open: z.open >> p,
            qesc: z.qesc >> p,
            fq: z.fq >> p,
            iopen: z.iopen >> p,
            opens: z.opens >> p,
            closes: z.closes >> p,
            rbrace: z.rbrace >> p,
            colon: z.colon >> p,
            spec_c: z.spec_c >> p,
            bad_spec: z.bad_spec >> p,
        }}
    }}

    /// Variant B's layers over a block from what it reads whatever its carries (`z`), from the carries `k` (left as
    /// those out of it): its regions' bits ORed into `r`. 0, else why B's reading is wrong (a `WHY_*`).
    #[inline(always)]
    fn b_lane(z: &Sh, k: &mut RB, r: &mut R) -> u8 {{
        if k.m == 0 && k.tail == 0 {{
            let l = layers(z, k);
            if l.iev == 0 {{
                if l.wrong != 0 {{
                    return WHY_GUESS;
                }}
                put(&l, z, !0, !0, 0, 0, 0, k.taken, r);
                *k = RB {{ t0: l.t1, tf: l.tf, s0: l.s1, sf: l.sf, cc: l.cc, taken: l.t_close >> 62 | l.t_close >> 63, ..RB::default() }};
                return 0;
            }}
        }}
        b_segments(z, k, r)
    }}

    /// Variant B over a block that an interpolation is in (item 104): its segments one after another, each read by the
    /// layers from the bit it starts at. In strings, to the first interpolation's opener in one of the flag; in an
    /// interpolation's code, its strings by the layers and its brackets by their level, to its `}}` (the tail) or its
    /// format spec's `:` at level 0; in a format spec, to the byte before its `}}`. What B leaves to variant A: an
    /// interpolation in one in code, a comment in code, past `MAX` frames, a `{{` or a line end in a spec (each refused).
    fn b_segments(z0: &Sh, k: &mut RB, r: &mut R) -> u8 {{
        let mut pos = 0u32;
        let mut c = *k;
        while pos < 64 {{
            let z = shifted(z0, pos);
            let taken = if pos == 0 {{ c.taken }} else {{ 0 }};
            match c.m {{
                0 => {{
                    let l = layers(&z, &c);
                    let run = if c.tk >= 3 {{ l.ta }} else {{ l.in1 }};
                    let cr = if c.tail != 0 {{ run & !run.wrapping_add(1) }} else {{ 0 }};
                    let tail = TAILS[usize::from(c.tk)];
                    if l.iev == 0 {{
                        if l.wrong != 0 {{
                            return WHY_GUESS;
                        }}
                        put(&l, &z, !0, !0, cr, tail, pos, taken, r);
                        let tc = l.t_close << pos;
                        let still = c.tail != 0 && cr >> 63 == 1;
                        *k = RB {{ t0: l.t1, tf: l.tf, s0: l.s1, sf: l.sf, cc: l.cc, taken: tc >> 62 | tc >> 63, m: 0, tk: if still {{ c.tk }} else {{ 0 }}, lv: 0, tail: u8::from(still) }};
                        return 0;
                    }}
                    // The string closes at the interpolation's `{{` (its hidden bytes through it); its code follows.
                    let e = l.iev.trailing_zeros();
                    let below = !(!0u64 << e);
                    if l.wrong & below != 0 {{
                        return WHY_GUESS;
                    }}
                    put(&l, &z, below, below | 1 << e, cr, tail, pos, taken, r);
                    let tk = if l.ta >> e & 1 == 1 {{
                        if l.tl >> e & 1 == 1 {{ 3 }} else {{ 4 }}
                    }} else if l.sl >> e & 1 == 1 {{
                        1
                    }} else {{
                        2
                    }};
                    c = RB {{ m: 1, tk, ..RB::default() }};
                    pos += e + 1;
                }}
                1 => {{
                    let l = layers(&z, &c);
                    // The bytes of the code's regions, and its brackets, spec and tail outside them by level.
                    let cover = l.tl | l.th | l.sl | l.sh | l.comment | (l.ta & !l.t_open) | l.t_close | l.t_close << 1 | l.t_close << 2 | (l.in1 & !l.s_open) | l.s_close;
                    let (op, cl, co) = (z.opens & !cover, z.closes & !cover, z.colon & !cover);
                    let mut bits = op | cl | co;
                    let (mut lv, mut ev, mut to_spec) = (c.lv, 64u32, false);
                    while bits != 0 {{
                        let b = bits.trailing_zeros();
                        bits &= bits - 1;
                        if op >> b & 1 == 1 {{
                            if 1 + lv >= MAX {{
                                return WHY_NEST;
                            }}
                            lv += 1;
                        }} else if cl >> b & 1 == 1 {{
                            if lv == 0 {{
                                if z.rbrace >> b & 1 == 1 {{
                                    ev = b;
                                    break;
                                }}
                                return WHY_NEST;
                            }}
                            lv -= 1;
                        }} else if lv == 0 {{
                            (ev, to_spec) = (b, true);
                            break;
                        }}
                    }}
                    let keep = if ev == 64 {{ !0 }} else {{ !(!0u64 << ev) }};
                    if (l.iev | l.comment) & keep != 0 {{
                        return WHY_NEST;
                    }}
                    if l.wrong & keep != 0 {{
                        return WHY_GUESS;
                    }}
                    put(&l, &z, keep, keep, 0, 0, pos, taken, r);
                    // A region opened in an interpolation's code is one deep.
                    r.d0 |= ((l.t_open | l.s_open) & keep) << pos;
                    if ev == 64 {{
                        let tc = l.t_close << pos;
                        *k = RB {{ t0: l.t1, tf: l.tf, s0: l.s1, sf: l.sf, cc: l.cc, taken: tc >> 62 | tc >> 63, m: 1, tk: c.tk, lv, tail: 0 }};
                        return 0;
                    }}
                    let bit = 1u64 << (ev + pos);
                    if to_spec {{
                        r.o[{spec}] |= bit;
                        r.f[{spec}] |= bit;
                        r.d0 |= bit;
                        c = RB {{ m: 2, tk: c.tk, ..RB::default() }};
                    }} else {{
                        let t = TAILS[usize::from(c.tk)];
                        r.o[t] |= bit;
                        r.f[t] |= bit;
                        c = tail_rb(c.tk);
                    }}
                    pos += ev + 1;
                }}
                _ => {{
                    if z.spec_c == 0 {{
                        if z.bad_spec != 0 {{
                            return WHY_NEST;
                        }}
                        r.f[{spec}] |= !0 << pos;
                        r.hidden |= !0 << pos;
                        *k = c;
                        return 0;
                    }}
                    let e = z.spec_c.trailing_zeros();
                    let below = !(!0u64 << e);
                    if z.bad_spec & (below | 1 << e) != 0 {{
                        return WHY_NEST;
                    }}
                    r.f[{spec}] |= below << pos;
                    r.hidden |= (below | 1 << e) << pos;
                    c = RB {{ m: 1, tk: c.tk, ..RB::default() }};
                    pos += e + 1;
                }}
            }}
        }}
        *k = c;
        0
    }}

    /// Variant B over blocks `from..to` written in `r` (block `from` its first), from the carries `k` into block `from`
    /// (left as those out of block `to - 1`): each stratum run over a range of blocks from its carries (item 97). False
    /// where B's reading is wrong.
    pub fn regions_b_in(n: usize, b: &[B], from: usize, to: usize, k: &mut RB, r: &mut [R]) -> bool {{
        let m = M::new(n, b, &[], &[], &[], &[]);
        for q in from..to {{
            let mut x = R::default();
            if !b_block(&m, q, !0, k, &mut x) {{
                return false;
            }}
            r[q - from] = x;
        }}
        true
    }}

    /// Bits `from..` of blocks `from / 64..` cleared, of every field.
    fn clear_from(r: &mut [R], from: usize) {{
        let (q0, o) = (from / 64, from % 64);
        if q0 >= r.len() {{
            return;
        }}
        let keep = !(!0u64 << o);
        let x = &mut r[q0];
        for v in x.o.iter_mut().chain(x.f.iter_mut()).chain([&mut x.hidden, &mut x.deep, &mut x.d0, &mut x.d1]) {{
            *v &= keep;
        }}
        for x in &mut r[q0 + 1..] {{
            *x = R::default();
        }}
    }}

    /// Stratum 2 of the text whose stratum 1 is `b`, by variant B where it reads the regions and variant A where it does
    /// not: the blocks, and how many B read.
    pub fn regions_b(n: usize, b: &[B]) -> (Vec<R>, usize) {{
        let m = M::new(n, b, &[], &[], &[], &[]);
        let mut r = zeroed(m.nb());
        let mut s = Serial::default();
        let by_b = serial_to(&m, &mut Vec::new(), text_mut(&mut r), &mut s, usize::MAX, 1);
        (r, by_b)
    }}

    /// The serial reading's state: B's carries, the block it reads next, the first byte B reads (past variant A's
    /// walk), the last byte before which no region is open.
    #[derive(Clone, Copy, Default)]
    struct Serial {{
        k: RB,
        q: usize,
        live_from: usize,
        safe: usize,
    }}

    /// The serial reading from `s` (`e` the blocks' ends, made the first time variant A walks) until a block at or past
    /// `until` that starts a chunk of `step` blocks where B reads whole, or the text's end; how many blocks B read.
    fn serial_to(m: &M, e: &mut Vec<Ends>, r: &mut [R], s: &mut Serial, until: usize, step: usize) -> usize {{
        let (n, nb) = (m.n, m.nb());
        let Serial {{ mut k, mut q, mut live_from, mut safe }} = *s;
        let mut by_b = 0;
        while q < nb && !(q >= until && q % step == 0 && live_from <= 64 * q) {{
            if k == RB::default() {{
                safe = (64 * q).max(live_from);
            }}
            let live = if live_from > 64 * q {{ !0u64 << (live_from - 64 * q) }} else {{ !0 }};
            let mut x = r[q];
            if b_block(m, q, live, &mut k, &mut x) && (q + 1 < nb || k == RB::default()) {{
                r[q] = x;
                by_b += 1;
                q += 1;
                continue;
            }}
            // Variant A from `safe`, past this block.
            if e.is_empty() {{
                *e = (0..nb).map(|q| ends(m, q)).collect();
            }}
            clear_from(r, safe);
            let to = walk(e, r, n, safe, 64 * q + 64);
            if to >= n {{
                q = nb;
                break;
            }}
            (k, q, live_from) = (RB::default(), to / 64, to);
        }}
        *s = Serial {{ k, q, live_from, safe }};
        by_b
    }}

    /// The values of variant B's carries a chunk can be entered with, a lane each (item 100): the triples' machine's
    /// state (3), the one-line strings' (3), the comment's carry, the triple closer's taken bits (4), the triple's and
    /// the string's flags.
    /// Then a tail of each template kind (4), its format spec (4), its code at each level below `MAX` (none of the code's
    /// regions open).
    pub const LANES: usize = 288 + 8 + 4 * MAX as usize;

    /// The lanes B's reading is wrong in, by cause (item 111): `WRONG + WHY_*`; a lane stays in its.
    pub const WRONG: u16 = LANES as u16;
    /// A run of four quotes or more in a block.
    pub const WHY_QUOTES: u8 = 1;
    /// A layer's guess of where a region is, wrong (a triple's opener in a string, an escaped line end or quote).
    pub const WHY_GUESS: u8 = 2;
    /// An interpolation B leaves to variant A: one in an interpolation's code, a comment in code, past `MAX` frames, a
    /// `{{` or a line end in a format spec.
    pub const WHY_NEST: u8 = 3;
    /// A region open at the text's end.
    pub const WHY_END: u8 = 4;
    /// A chunk left in an interpolation where no lane is (its code's regions open).
    pub const WHY_LANE: u8 = 5;
    /// The causes.
    pub const WHYS: usize = 6;

    /// Lane `l`'s carries.
    pub fn lane_rb(l: usize) -> RB {{
        let mx = usize::from(MAX);
        match l {{
            0..288 => {{
                let l = l as u64;
                RB {{ t0: (l / 96) as u8, s0: (l / 32 % 3) as u8, cc: l / 16 & 1, taken: l / 4 & 3, tf: l / 2 & 1, sf: l & 1, ..RB::default() }}
            }}
            288..292 => tail_rb((l - 287) as u8),
            292..296 => RB {{ m: 2, tk: (l - 291) as u8, ..RB::default() }},
            _ => RB {{ m: 1, tk: ((l - 296) / mx + 1) as u8, lv: ((l - 296) % mx) as u8, ..RB::default() }},
        }}
    }}

    /// The lane of carries `k`, if one is.
    pub fn rb_lane(k: &RB) -> Option<usize> {{
        let mx = usize::from(MAX);
        if k.m == 0 && k.tail == 0 {{
            debug_assert!(k.t0 < 3 && k.s0 < 3 && k.cc < 2 && k.taken < 4 && k.tf < 2 && k.sf < 2 && k.tk == 0 && k.lv == 0, "a lane's carries");
            return Some(usize::from(k.t0) * 96 + usize::from(k.s0) * 32 + (k.cc * 16 + k.taken * 4 + k.tf * 2 + k.sf) as usize);
        }}
        let tk = usize::from(k.tk);
        let l = match k.m {{
            0 => 287 + tk,
            2 => 291 + tk,
            _ => 296 + (tk - 1) * mx + usize::from(k.lv),
        }};
        (usize::from(k.lv) < mx && lane_rb(l) == *k).then_some(l)
    }}

    /// Pass 1 of chunk `from..to` (blocks of the text whose stratum 1 is `b`): from each lane, the lane it leaves in,
    /// `WRONG` where B's reading from it is wrong (the text's last chunk: or a region is open at its end).
    pub fn summary(n: usize, b: &[B], from: usize, to: usize) -> ([u16; LANES], usize) {{
        let m = M::new(n, b, &[], &[], &[], &[]);
        // The lanes on tracks (item 116): each lane's track, the tracks' carries, each read once a block; tracks that
        // meet are one; a track B reads wrongly on is `WRONG`'s.
        let mut track: [u16; LANES] = core::array::from_fn(|l| l as u16);
        let mut ks: Vec<RB> = (0..LANES).map(lane_rb).collect();
        let mut x = R::default();
        let mut runs = 0usize;
        // Each lane's track in the block's next tracks (`u16::MAX`: none yet), the entries a block set cleared after it.
        let mut at_lane = [u16::MAX; LANES];
        for q in from..to {{
            let z = b_shared(&m, q, !0);
            runs += ks.len();
            let mut next: Vec<RB> = Vec::with_capacity(ks.len());
            let mut to_next: Vec<u16> = Vec::with_capacity(ks.len());
            for k in &ks {{
                let mut k = *k;
                let why = match &z {{
                    Some(z) => b_lane(z, &mut k, &mut x),
                    None => WHY_QUOTES,
                }};
                if why != 0 {{
                    to_next.push(WRONG + u16::from(why));
                    continue;
                }}
                let at = match rb_lane(&k) {{
                    Some(l) => {{
                        if at_lane[l] == u16::MAX {{
                            at_lane[l] = next.len() as u16;
                            next.push(k);
                        }}
                        at_lane[l]
                    }}
                    // Carries no lane is (a region open in an interpolation's code): found among the tracks'.
                    None => next.iter().position(|j| *j == k).unwrap_or_else(|| {{
                        next.push(k);
                        next.len() - 1
                    }}) as u16,
                }};
                to_next.push(at);
            }}
            for k in &next {{
                if let Some(l) = rb_lane(k) {{
                    at_lane[l] = u16::MAX;
                }}
            }}
            for t in &mut track {{
                if *t < WRONG {{
                    *t = to_next[usize::from(*t)];
                }}
            }}
            ks = next;
        }}
        let map = core::array::from_fn(|l| match track[l] {{
            t if t >= WRONG => t,
            t if to == m.nb() && ks[usize::from(t)] != RB::default() => WRONG + u16::from(WHY_END),
            t => rb_lane(&ks[usize::from(t)]).map_or(WRONG + u16::from(WHY_LANE), |l| l as u16),
        }});
        (map, runs)
    }}

    /// Stratum 2 by chunks of `blocks` blocks: each chunk's map over the lanes (pass 1); each chunk's entry by
    /// look-back, the lane the chunk before leaves in (pass 3); each chunk's regions from its entry by its map's lane
    /// (pass 2). A chunk whose map is wrong from its entry waits for the one before: it is read serially (`serial_to`,
    /// variant A where B's reading is wrong), to the first chunk after it entered with B's carries known. How many
    /// chunks the maps read.
    pub fn regions_chunked(n: usize, b: &[B], blocks: usize, counts: &mut Counts) -> Vec<R> {{
        let m = M::new(n, b, &[], &[], &[], &[]);
        let (nb, step) = (m.nb(), blocks.max(1));
        let chunks: Vec<(usize, usize)> = (0..nb).step_by(step).map(|f| (f, (f + step).min(nb))).collect();
        let mut padded = zeroed(nb);
        let r = text_mut(&mut padded);
        let (mut s, mut e) = (Serial::default(), Vec::new());
        // In waves of `IN_FLIGHT` chunks (items 118, 125): each wave's maps, then its chunks in order.
        let mut sums: Vec<[u16; LANES]> = Vec::with_capacity(IN_FLIGHT);
        for wave in chunks.chunks(IN_FLIGHT) {{
            sums.clear();
            for &(f, t) in wave {{
                let (map, runs) = summary(n, b, f, t);
                counts.track_runs += runs;
                sums.push(map);
            }}
            for (&(f, t), sum) in wave.iter().zip(&sums) {{
                if s.q > f {{
                    continue;
                }}
                let at = rb_lane(&s.k).map_or(WRONG + u16::from(WHY_LANE), |l| sum[l]);
                if at >= WRONG {{
                    serial_to(&m, &mut e, r, &mut s, t, step);
                    counts.waits += 1;
                    counts.why[usize::from(at - WRONG)] += 1;
                    continue;
                }}
                for q in f..t {{
                    if s.k == RB::default() {{
                        s.safe = 64 * q;
                    }}
                    let read = b_block(&m, q, !0, &mut s.k, &mut r[q]);
                    debug_assert!(read, "a lane the map read");
                }}
                (s.q, s.live_from) = (t, 64 * t);
                counts.by_maps += 1;
            }}
        }}
        padded
    }}
"#,
        esc_q = vesc("q"),
        esc_n = vesc("q + 1"),
        esc_p = vesc("q.wrapping_sub(1)"),
    );
    Ok(())
}

/// Stratum 4: the carried masks (`fill`, an `escaped` of a mask): each one pass over the blocks, a carry from block to
/// block, in the order the masks read them (an inner one's pass before the one that reads it).
fn carried(out: &mut String, ms: &Masks<'_>) {
    let _ = writeln!(
        out,
        r#"
    /// `fill(s, e)` at a block from the carry `c` into it (left as the one out of it): each bit of `s`, and each bit after
    /// one it sets where `e` does not hold.
    #[inline(always)]
    fn fill_step(s: u64, e: u64, c: &mut u64) -> u64 {{
        let b = !e | s;
        let carries = s.wrapping_add(b).wrapping_add(*c) ^ s ^ b;
        let f = s | (!e & carries);
        *c = f >> 63;
        f
    }}

    /// The carried masks, in the order they are made: {n}.
    pub const CARRIED: usize = {n};

    /// Stratum 4 of the text whose strata 1 to 3 are `b`, `r` and `c`: each carried mask's blocks in turn.
    pub fn carried(n: usize, b: &[B], r: &[R], c: &[C]) -> Vec<u64> {{
        let w = b.len();
        let mut f: Vec<u64> = vec![0; CARRIED * w];
        for i in 0..CARRIED {{
            // Each pass reads the masks made before it, and writes its own array's text.
            let (below, mine) = f.split_at_mut(i * w);
            let m = M::new(n, b, r, c, below, &[]);
            let mut k = 0u64;
            for (q, x) in text_mut(&mut mine[..w]).iter_mut().enumerate() {{
                *x = carried_word(&m, i, q, &mut k);
            }}
        }}
        f
    }}

    /// Carried mask `i` at block `q` of the text whose strata are `m` (its masks before `i` made), from the carry `k`
    /// into the block (left as the one out of it).
    #[inline(always)]
    pub fn carried_word(m: &M, i: usize, q: usize, k: &mut u64) -> u64 {{
        let w = match i {{"#,
        n = ms.carried.len()
    );
    for (i, (key, call, args)) in ms.carried.iter().enumerate() {
        let step = if *call == "fill" { format!("fill_step({}, {}, k)", args[0], args[1]) } else { format!("super::escaped_step({}, k)", args[0]) };
        let short: String = key.chars().take(100).collect();
        let _ = writeln!(out, "            // `{}`.\n            {i} => {step},", short.replace('`', "'"));
    }
    out.push_str("            _ => unreachable!(),\n        };\n        w & m.lv(q)\n    }\n");
}

/// Stratum 5: each token statement's starts and its end (`last`, `through`), as masks of the strata below, and the walk
/// that reads them, as the reference evaluator's (`bitlex::eval`'s `finish`): each start a token of the last statement
/// whose start holds it, its end the first bit of its `last` at or after it, or the run of its `through`.
fn stratum5(out: &mut String, ms: &mut Masks<'_>, x: &super::Input<'_>, has: &dyn Fn(&str) -> bool) -> Result<(), String> {
    let stmts = x.stmts;
    // Tier 1's word of a token's bytes, its own or tier 2's too (`pub(crate)`, decision 0721 step 94).
    let words = has("fn word_at(src: &[u8], s: usize, len: usize) -> u32 {");
    let unrecorded = has("\npub const UNRECORDED: u32 = ");
    let toks: Vec<_> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Token { kind, start, through, last, rule } => Some((kind, start, through, last, rule.as_ref().map(|r| r.open_ends()).unwrap_or_default())),
            _ => None,
        })
        .collect();
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    let mut stops = Vec::new();
    let mut end_by = Vec::new();
    for (k, (kind, start, through, last, opens)) in toks.iter().enumerate() {
        starts.push(ms.val(start, "q")?);
        let open = opens
            .iter()
            .map(|(o, e)| Ok(format!("if end == n && ({}) >> ((n - 1) % 64) & 1 == 1 {{ {o:?} }} else ", ms.val(e, "((n - 1) / 64)")?)))
            .collect::<Result<String, String>>()?;
        let (stop, by) = match (through, last) {
            (Some(t), _) => (format!("!({}) & m.lv(q) | any", ms.val(t, "q")?), 2u8),
            (None, Some(l)) => (ms.val(l, "q")?, 1),
            (None, None) => ("0".to_owned(), 0),
        };
        stops.push(stop);
        end_by.push(by.to_string());
        ends.push(format!("            {k} => {open}{kind:?},"));
    }
    let nt = toks.len();
    let _ = writeln!(
        out,
        r#"
    /// The token statements, in the grammar's order.
    pub const TOKENS: usize = {nt};

    /// Each token statement's starts at block `q`.
    #[inline(always)]
    fn starts(m: &M, q: usize) -> [u64; TOKENS] {{
        [{starts}]
    }}

    /// Each token statement's stops at block `q` (`any`: the block's starts of every statement): its `last`'s bits, or
    /// the bits its `through` run stops at (none past it, or a start).
    #[inline(always)]
    fn stops(m: &M, q: usize, any: u64) -> [u64; TOKENS] {{
        let _ = any;
        [{stops}]
    }}

    /// How each token statement ends: at the first stop at or after its start (1), at the first stop after it (2), at
    /// its start's byte (0).
    const END_BY: [u8; TOKENS] = [{end_by}];

    /// Stratum 5's masks of a block (item 124): each token statement's starts and stops, made once a block and read by
    /// the tokens, their ends and the layout.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct S5 {{
        pub st: [u64; TOKENS],
        pub sp: [u64; TOKENS],
    }}

    /// Stratum 5's masks of blocks `from..to` after `out`'s.
    pub fn s5_into(m: &M, from: usize, to: usize, out: &mut Vec<S5>) {{
        for q in from..to {{
            let st = starts(m, q);
            let any = st.iter().fold(0, |a, w| a | w);
            out.push(S5 {{ st, sp: stops(m, q, any) }});
        }}
    }}

    /// Each token of the text whose strata 1 to 4 are `b`, `r`, `c` and `f`: its kind (before a keyword names it), its
    /// first byte and the byte past its last; and whether two statements' starts hold at a byte (the file is refused).
    pub fn tokens(n: usize, b: &[B], r: &[R], c: &[C], f: &[u64]) -> (Vec<Tok>, bool) {{
        let nb = b.len() - 2 * PAD;
        let mut d = begun(nb);
        derived_into(&M::new(n, b, r, c, f, &[]), 0, nb, &mut d);
        ended(&mut d);
        let m = M::new(n, b, r, c, f, &d);
        let mut s5 = Vec::with_capacity(nb);
        s5_into(&m, 0, nb, &mut s5);
        let mut out = Vec::new();
        let both = tokens_in(&m, &s5, 0, nb, &mut out);
        (out, both)
    }}

    /// The tokens that start in blocks `from..to` of the text whose strata are `m` (stratum 5's masks `s5`), after
    /// `out`'s: each start is a token whatever the tokens before it, so a range of blocks needs no entry; and whether
    /// two statements' starts hold at a byte.
    pub fn tokens_in(m: &M, s5: &[S5], from: usize, to: usize, out: &mut Vec<Tok>) -> bool {{
        let mut both = false;
        for q in from..to {{
            let st = &s5[q].st;
            let mut seen = 0u64;
            for w in st {{
                both |= seen & w != 0;
                seen |= w;
            }}
            let mut bits = seen;
            while bits != 0 {{
                let bit = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let i = 64 * q + bit;
                let k = (0..TOKENS).rev().find(|&k| st[k] >> bit & 1 == 1).expect("a start");
                let end = match END_BY[k] {{
                    1 => first(i, m.n, |q| s5[q].sp[k]).map_or(m.n, |e| e + 1),
                    2 => first(i + 1, m.n, |q| s5[q].sp[k]).unwrap_or(m.n),
                    _ => i + 1,
                }};
                out.push(Tok {{ k, kind: kind_of(m, k, end), start: i, end }});
            }}
        }}
        both
    }}

    /// The kind of token statement `k`'s token that ends at `end`.
    fn kind_of(m: &M, k: usize, end: usize) -> &'static str {{
        let n = m.n;
        let _ = (n, end);
        match k {{
{ends}
            _ => unreachable!(),
        }}
    }}"#,
        nt = nt,
        starts = starts.join(",\n         "),
        stops = stops.join(",\n         "),
        end_by = end_by.join(", "),
        ends = ends.join("\n")
    );
    // The records: each token's kind (its row's, else its first byte's), its word (a row's that may be a word: not a
    // region's nor a string's piece, nor an extra), an extra's bits, as tier 1's token loop writes them.
    let extras: Vec<&String> = stmts.iter().filter_map(|s| if let Stmt::Tree { body, .. } = s { Some(body) } else { None }).flatten().filter_map(|t| if let Stmt::Extra(ks) = t { Some(ks) } else { None }).flatten().collect();
    let (mut kind_of, mut extra, mut worded) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (kind, _, _, _, _)) in toks.iter().enumerate() {
        kind_of.push(x.row_kinds.get(i).copied().flatten().map_or("255".to_owned(), |k| k.to_string()));
        let mut bits = 0u32;
        if extras.contains(kind) {
            if let Some((b, _)) = x.extra_bits.first() {
                bits |= 1 << b;
            }
            for (b, k) in x.extra_bits.iter().skip(1) {
                if k == *kind {
                    bits |= 1 << b;
                }
            }
        }
        extra.push(format!("{bits:#x}"));
        let Stmt::Token { rule, .. } = &stmts.iter().filter(|s| matches!(s, Stmt::Token { .. })).nth(i).expect("a token") else { unreachable!() };
        let region = matches!(rule, Some(::bitlex::syntax::TokenRule::Read(_) | ::bitlex::syntax::TokenRule::ReadParts(..) | ::bitlex::syntax::TokenRule::Inside(..)));
        worded.push((!region && !extras.contains(kind)).to_string());
    }
    let word = if words { "super::word_at(src, t.start, t.end - t.start)" } else { "0" };
    // The refusals, as the reference evaluator's errors: each `error` and `escape` mask's bits; a byte in no token
    // nor `skip`; a token that starts inside the one before; a check's grammar its token's bytes fail; a token of a kind
    // whose keywords are required that is none.
    let mut errors = Vec::new();
    let mut skip: Option<Expr> = None;
    let mut tests = String::new();
    for st in stmts {
        match st {
            Stmt::Error(_, e) | Stmt::TokenError(_, e) | Stmt::Escape(_, e) => errors.push(ms.val(e, "q")?),
            Stmt::Skip(e) => skip = Some(match skip.take() { Some(s) => Expr::Or(Box::new(s), Box::new(e.clone())), None => e.clone() }),
            Stmt::Check { kind, .. } => {
                let f = format!("check_{}", ident(kind));
                // Its own or tier 2's too (`pub`: the long pass walks a long token's pieces by it).
                if !has(&format!("fn {f}(b: &[u8]) -> Option<usize> {{")) {
                    return Err(format!("`check {kind}`: no `{f}` in tier 1"));
                }
                let _ = writeln!(tests, "            if t.kind == {kind:?} && super::{f}(&src[t.start..]) != Some(t.end - t.start) {{\n                refused = true;\n            }}");
            }
            Stmt::Keywords { kind, soft, required: true, .. } => {
                if !soft.is_empty() {
                    return Err(format!("the required keywords of `{kind}` with soft ones"));
                }
                let _ = writeln!(tests, "            if t.kind == {kind:?} && word == 0 {{\n                refused = true;\n            }}");
            }
            Stmt::TokenEscape { why, .. } => return Err(format!("the token escape `{why}` in the strata")),
            Stmt::Mark { unplaced: Some(why), .. } => return Err(format!("the mark escape `{why}` in the strata")),
            _ => {}
        }
    }
    let gap = match &skip {
        Some(e) => format!("!({}) & m.lv(q)", ms.val(e, "q")?),
        None => "m.lv(q)".to_owned(),
    };
    let errors = if errors.is_empty() { "0".to_owned() } else { errors.join("\n                | ") };
    // The marks tier 1 writes a bit of: each one's mask before a grammar token (since the grammar token before), and
    // each of its token tests (a token's bit before the next grammar token); an extra's own gap's bits (`own`).
    let mut layout: Vec<(String, Vec<u8>)> = Vec::new();
    let mut own_marks = String::new();
    let mut checks = String::new();
    let mut n_marks = 0usize;
    for st in stmts {
        let (at, checks_of, unless) = match st {
            Stmt::Mark { at, checks, unless, .. } => (Some(at), &checks[..], &unless[..]),
            Stmt::TokenMark { .. } => (None, &[][..], &[][..]),
            _ => continue,
        };
        let i = n_marks;
        n_marks += 1;
        let Some(bit) = x.mark_bits.get(i).copied().flatten() else { continue };
        let Some(at) = at else { return Err("a token mark's bit in tier 1's code".into()) };
        if !unless.is_empty() {
            return Err("a mark's `unless` in tier 1's code".into());
        }
        if !matches!(at, Expr::Empty) {
            let v = ms.val(at, "q")?;
            match layout.iter_mut().find(|(c, _)| *c == v) {
                Some((_, bits)) => bits.push(bit),
                None => layout.push((v.clone(), vec![bit])),
            }
            if x.own >> bit & 1 == 1 {
                let _ = writeln!(own_marks, "                if first(gap, t.start, |q| {v}).is_some() {{\n                    marks |= 1 << {bit};\n                }}");
            }
        }
        for ch in checks_of {
            let v = ms.val(&ch.expr, "q")?;
            let least = ch.least;
            let holds = match ch.test {
                ::bitlex::syntax::TokenTest::Count => format!("count(t.start, t.end, |q| {v}) >= {least}"),
                ::bitlex::syntax::TokenTest::Run => format!("t.end - t.start >= {least} && count(t.start, t.start + {least}, |q| {v}) == {least}"),
                ::bitlex::syntax::TokenTest::All => format!("t.end - t.start >= {least} && count(t.start, t.end, |q| {v}) == t.end - t.start"),
            };
            let _ = writeln!(checks, "            if t.kind == {:?} && {holds} {{\n                {} |= 1 << {bit};\n            }}", ch.kind, if ch.after { "pending" } else { "hits" });
        }
    }
    // The layout: each distinct mask of a mark, its bits at the grammar tokens' starts where it holds since the grammar
    // token before, `G & (A | prev(fill(A & !G, G)))`, a block at a time from one carry bit.
    let at_marks: String = layout
        .iter()
        .enumerate()
        .map(|(i, (_, bits))| format!("                if lw[{i}] >> (t.start % 64) & 1 == 1 {{\n                    marks |= {:#x};\n                }}\n", bits.iter().fold(0u32, |m, b| m | 1 << b)))
        .collect();
    let layout_words: String = layout
        .iter()
        .enumerate()
        .map(|(i, (v, bits))| format!("            // The mask of marks {bits:?}.\n            {{\n                let a = {v};\n                let c0 = k[{i}];\n                let f = fill_step(a & !g, g, &mut k[{i}]);\n                g & (a | f << 1 | c0)\n            }},\n"))
        .collect();
    let _ = writeln!(
        out,
        r#"
    /// The layout's masks: each a distinct mask of the marks the records hold a bit of.
    pub const LAYOUT: usize = {nl};

    /// The grammar tokens' starts at block `q` (no extra's), of stratum 5's masks `s5`.
    #[inline(always)]
    fn grammar_starts(s5: &[S5], q: usize) -> u64 {{
        let st = &s5[q].st;
        (0..TOKENS).filter(|&k| EXTRA[k] == 0).fold(0, |a, k| a | st[k])
    }}

    /// The layout at block `q`: of each mask, the grammar tokens' starts it holds a bit since the grammar token before
    /// of, from the carries `k` into the block (a bit of it since the last grammar token's start; left as those out of
    /// it).
    #[inline(always)]
    pub fn layout_word(m: &M, s5: &[S5], q: usize, k: &mut [u64; LAYOUT]) -> [u64; LAYOUT] {{
        let g = grammar_starts(s5, q);
        let _ = (&g, &k);
        [
{layout_words}        ]
    }}

    /// The layout of blocks `from..to` after `out`'s, from the carries `k` (left as those after them).
    pub fn layout_in(m: &M, s5: &[S5], from: usize, to: usize, k: &mut [u64; LAYOUT], out: &mut Vec<[u64; LAYOUT]>) {{
        for q in from..to {{
            out.push(layout_word(m, s5, q, k));
        }}
    }}"#,
        nl = layout.len()
    );
    let _ = writeln!(
        out,
        r#"
    /// A token: its statement, its kind (before a keyword names it), its first byte and the byte past its last.
    #[derive(Clone, Copy, Debug)]
    pub struct Tok {{
        pub k: usize,
        pub kind: &'static str,
        pub start: usize,
        pub end: usize,
    }}

    /// Each token statement's record kind (`u8::MAX`: its first byte's, `FIRST_KIND`).
    const KIND_OF: [u8; TOKENS] = [{kind_of}];
    /// Each byte's record kind, as a token's first byte.
    const FIRST_KIND: [u8; 256] = [{first}];
    /// Each token statement's extra bits (none: a grammar token).
    const EXTRA: [u32; TOKENS] = [{extra}];
    /// Whether a token statement's token may be a word.
    const WORDED: [bool; TOKENS] = [{worded}];

    /// The bits in `from..to` of the mask whose block `q` is `w(q)`.
    #[inline(always)]
    fn count(from: usize, to: usize, w: impl Fn(usize) -> u64) -> usize {{
        let mut i = from;
        let mut k = 0;
        while i < to {{
            let (q, o) = (i / 64, i % 64);
            let take = (to - i).min(64 - o);
            let bits = w(q) >> o;
            k += (if take == 64 {{ bits }} else {{ bits & ((1u64 << take) - 1) }}).count_ones() as usize;
            i += take;
        }}
        k
    }}

    /// Tier 1's records of the tokens `ts` of the text whose strata are `m` (its source `src`, padded): each a grammar
    /// token's, an extra's apart, with its marks.
    pub fn records(src: &[u8], m: &M, ts: &[Tok], over: bool) -> super::Lexed {{
        let nb = m.nb();
        let mut d = Vec::new();
        if m.d.is_empty() {{
            d = begun(nb);
            derived_into(m, 0, nb, &mut d);
            ended(&mut d);
        }}
        let m = &M {{ d: if m.d.is_empty() {{ &d }} else {{ m.d }}, ..*m }};
        let mut out = super::Lexed {{ recs: Vec::with_capacity(ts.len()), extras: Vec::new(), refused: over || refused_in(m, 0, nb) }};
        let mut w = Walk::default();
        let mut lay = Vec::with_capacity(nb);
        let mut s5 = Vec::with_capacity(nb);
        s5_into(m, 0, nb, &mut s5);
        layout_in(m, &s5, 0, nb, &mut [0; LAYOUT], &mut lay);
        records_in(src, m, &lay, ts, &mut w, &mut out);
        records_end(m, &w, &mut out);
        out
    }}

    /// Whether an error's or an escape's mask holds in blocks `from..to`.
    pub fn refused_in(m: &M, from: usize, to: usize) -> bool {{
        (from..to).any(|q| {{
            ({errors}) != 0
        }})
    }}

    /// What the records' writer carries from a token to the next: the byte past the tokens before, past the token
    /// before, and the token tests' bits for the next grammar token.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Walk {{
        pub past: usize,
        pub gap: usize,
        pub pending: u32,
    }}

    /// The bytes after the last token: none outside `skip` (else the file is refused).
    pub fn records_end(m: &M, w: &Walk, out: &mut super::Lexed) {{
        if first(w.past, m.n, |q| {gap}).is_some() {{
            out.refused = true;
        }}
    }}

    /// A token's tests: the bits it gives the next grammar token, and those it holds itself.
    #[inline(always)]
    fn tests(m: &M, t: &Tok) -> (u32, u32) {{
        let (mut pending, mut hits) = (0u32, 0u32);
        let _ = (m, &mut pending, &mut hits);
{checks}        (pending, hits)
    }}

    /// What a run of tokens does to the records' writer (item 99), whatever its state before them: the byte past them
    /// all, the byte past the last, whether a grammar token is among them, and the test bits after the last one (all
    /// of the run's where none is).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct WalkRun {{
        pub end: usize,
        pub last: Option<usize>,
        pub grammar: bool,
        pub bits: u32,
    }}

    /// The run of tokens `ts`.
    pub fn walk_run(m: &M, ts: &[Tok]) -> WalkRun {{
        let mut w = WalkRun::default();
        for t in ts {{
            let (after, hits) = tests(m, t);
            w.end = w.end.max(t.end);
            w.last = Some(t.end);
            if EXTRA[t.k] != 0 {{
                w.bits |= after | hits;
            }} else {{
                (w.grammar, w.bits) = (true, 0);
            }}
        }}
        w
    }}

    impl Walk {{
        /// The writer's state after the run `r` from this one.
        pub fn then(self, r: &WalkRun) -> Walk {{
            Walk {{ past: self.past.max(r.end), gap: r.last.unwrap_or(self.gap), pending: if r.grammar {{ r.bits }} else {{ self.pending | r.bits }} }}
        }}
    }}

    /// The records of the tokens `ts` after `out`'s (the layout `lay`, a block each), from the writer's state `w` (left
    /// as it is after them).
    pub fn records_in(src: &[u8], m: &M, lay: &[[u64; LAYOUT]], ts: &[Tok], w: &mut Walk, out: &mut super::Lexed) {{
        let Walk {{ mut past, mut gap, mut pending }} = *w;
        let mut refused = false;
        for t in ts {{
            let mut marks = 0u32;
            let (after, hits) = tests(m, t);
            pending |= after;
            if EXTRA[t.k] != 0 {{
{own_marks}                pending |= hits;
            }} else {{
                let lw = lay[t.start / 64];
{at_marks}                marks |= pending | hits;
                pending = 0;
            }}
            gap = t.end;
            let kind = match KIND_OF[t.k] {{
                u8::MAX => FIRST_KIND[usize::from(src[t.start])],
                k => k,
            }};
            let word = if WORDED[t.k] {{ {word} }} else {{ 0 }};
            // A token inside the one before; a byte in no token before it.
            if t.start < past || first(past, t.start, |q| {gap}).is_some() {{
                refused = true;
            }}
            past = past.max(t.end);
{tests}
            let rec = super::Rec {{ start: t.start as u32, last: (t.end - 1) as u32, code: u32::from(kind) | word << 8 | (EXTRA[t.k] | marks & !{unrecorded}) << 16 }};
            if EXTRA[t.k] != 0 {{
                out.extras.push(rec);
            }} else {{
                out.recs.push(rec);
            }}
        }}
        out.refused |= refused;
        *w = Walk {{ past, gap, pending }};
    }}"#,
        kind_of = kind_of.join(", "),
        checks = checks,
        own_marks = own_marks,
        at_marks = at_marks,
        errors = errors,
        gap = gap,
        tests = tests,
        unrecorded = if unrecorded { "super::UNRECORDED" } else { "0" },
        first = x.kinds.iter().map(u8::to_string).collect::<Vec<_>>().join(", "),
        extra = extra.join(", "),
        worded = worded.join(", ")
    );
    out.push_str(LEX_CHUNKED);
    Ok(())
}

/// The strata by chunks (items 97, 98, 118, 124, 125): each stratum's chunks from their entries, each entry found by
/// look-back over the chunks before (their maps or runs), every stratum's masks made once for the text and read by
/// the passes above.
const LEX_CHUNKED: &str = r#"
    /// The chunks a wave's maps are made for before its chunks are read in order (items 118, 125).
    pub const IN_FLIGHT: usize = 32;

    /// What the strata by chunks did (item 113): the chunks; those stratum 2's maps read, and those read serially (a
    /// chunk whose map is wrong from its entry: it waits for the one before); the runs of B's lanes' tracks over the
    /// blocks of the maps.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Counts {
        pub chunks: usize,
        pub by_maps: usize,
        pub waits: usize,
        /// The waits by why the chunk's map is wrong from its entry (`WHY_*`).
        pub why: [usize; WHYS],
        pub track_runs: usize,
    }

    /// The strata's passes, in order, for a run stopped after one (item 113's `Stage`).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Stage {
        Classes,
        Regions,
        Counts,
        Carried,
        Starts,
        Layout,
        Records,
    }

    /// Tier 1's records of `src[..n]` (padded) by chunks of `blocks` blocks, and what the chunks did.
    pub fn lex_chunked(src: &[u8], n: usize, blocks: usize) -> (super::Lexed, Counts) {
        lex_chunked_to(src, n, blocks, Stage::Records)
    }

    /// `lex_chunked` stopped after stage `to` (the records none before `Records`).
    pub fn lex_chunked_to(src: &[u8], n: usize, blocks: usize, to: Stage) -> (super::Lexed, Counts) {
        let nb = n.div_ceil(64);
        let chunks: Vec<(usize, usize)> = (0..nb).step_by(blocks.max(1)).map(|f| (f, (f + blocks.max(1)).min(nb))).collect();
        let mut counts = Counts { chunks: chunks.len(), ..Counts::default() };
        let stopped = |counts: Counts| (super::Lexed { recs: Vec::new(), extras: Vec::new(), refused: false }, counts);
        // Stratum 1: each chunk from its carries read from the bytes below it.
        let mut b = begun(nb);
        for &(f, t) in &chunks {
            let mut k = s1_at(src, f);
            for q in f..t {
                b.push(class_block(src, n, 64 * q, &mut k));
            }
        }
        ended(&mut b);
        if to == Stage::Classes {
            return stopped(counts);
        }
        // Stratum 2.
        let r = regions_chunked(n, &b, blocks, &mut counts);
        if to == Stage::Regions {
            return stopped(counts);
        }
        // Stratum 3: each chunk's run (pass 1), the counts before each by look-back over the runs (pass 3), each
        // chunk's from them (pass 2).
        let m = M::new(n, &b, &r, &[], &[], &[]);
        let mut c = begun(nb);
        let (mut x, mut over) = ([0i32; COUNTS], false);
        for wave in chunks.chunks(IN_FLIGHT) {
            let runs: Vec<[Run; COUNTS]> = wave.iter().map(|&(f, t)| run_in(&m, f, t)).collect();
            for (&(f, t), run) in wave.iter().zip(&runs) {
                let mut k: [i8; COUNTS] = core::array::from_fn(|i| x[i].min(i32::from(MAXES[i]) + 1) as i8);
                over |= counts_in(&m, f, t, &mut k, &mut c);
                for i in 0..COUNTS {
                    x[i] = run[i].apply(x[i]).0;
                }
            }
        }
        ended(&mut c);
        if to == Stage::Counts {
            return stopped(counts);
        }
        // Stratum 4: each carried mask in turn; each chunk's carry out from either carry in (pass 1), the carry into
        // each by look-back (pass 3), each chunk's words from it (pass 2).
        let w = b.len();
        let mut fw: Vec<u64> = vec![0; CARRIED * w];
        for i in 0..CARRIED {
            // Each pass reads the masks made before it, and writes its own array's text.
            let (below, mine) = fw.split_at_mut(i * w);
            let mine = text_mut(&mut mine[..w]);
            let m = M::new(n, &b, &r, &c, below, &[]);
            let mut k = 0u64;
            for wave in chunks.chunks(IN_FLIGHT) {
                let outs: Vec<[u64; 2]> = wave
                    .iter()
                    .map(|&(f, t)| {
                        core::array::from_fn(|c0| {
                            let mut k = c0 as u64;
                            for q in f..t {
                                carried_word(&m, i, q, &mut k);
                            }
                            k
                        })
                    })
                    .collect();
                for (&(f, t), o) in wave.iter().zip(&outs) {
                    let after = o[k as usize];
                    for q in f..t {
                        mine[q] = carried_word(&m, i, q, &mut k);
                    }
                    debug_assert_eq!(k, after, "a chunk's carry out of its lane");
                }
            }
        }
        if to == Stage::Carried {
            return stopped(counts);
        }
        // Stratum 5: each chunk's tokens (a start is a token whatever is before it), its refusals' masks, its records
        // from the writer's state the chunk before leaves.
        // The masks stratum 5 reads, each chunk's blocks' once (no entry: a block's are of the strata below).
        let mut d = begun(nb);
        let below = M::new(n, &b, &r, &c, &fw, &[]);
        for &(f, t) in &chunks {
            derived_into(&below, f, t, &mut d);
        }
        ended(&mut d);
        let m = M::new(n, &b, &r, &c, &fw, &d);
        // Stratum 5's masks, each chunk's once (no entry: a block's are of the strata below).
        let mut s5 = Vec::with_capacity(nb);
        for &(f, t) in &chunks {
            s5_into(&m, f, t, &mut s5);
        }
        if to == Stage::Starts {
            return stopped(counts);
        }
        // The layout: each chunk's carries out from either carry in, of every mask at once (pass 1), the carries into
        // each by look-back (pass 3), each chunk's words from them (pass 2).
        let (mut lay, mut k) = (Vec::with_capacity(nb), [0u64; LAYOUT]);
        for wave in chunks.chunks(IN_FLIGHT) {
            let outs: Vec<[[u64; LAYOUT]; 2]> = wave
                .iter()
                .map(|&(f, t)| {
                    core::array::from_fn(|c0| {
                        let mut k = [c0 as u64; LAYOUT];
                        for q in f..t {
                            layout_word(&m, &s5, q, &mut k);
                        }
                        k
                    })
                })
                .collect();
            for (&(f, t), o) in wave.iter().zip(&outs) {
                let after: [u64; LAYOUT] = core::array::from_fn(|i| o[k[i] as usize][i]);
                layout_in(&m, &s5, f, t, &mut k, &mut lay);
                debug_assert_eq!(k, after, "a chunk's layout carries out of its lanes");
            }
        }
        if to == Stage::Layout {
            return stopped(counts);
        }
        let mut out = super::Lexed { recs: Vec::new(), extras: Vec::new(), refused: over };
        // Each chunk's records on its own (item 99): its tokens (no entry), its run of the writer (pass 1), each one's
        // writer's state by look-back from the runs (pass 3), its records from that state (pass 2).
        let mut w = Walk::default();
        for wave in chunks.chunks(IN_FLIGHT) {
            let mut toks: Vec<Vec<Tok>> = Vec::with_capacity(wave.len());
            for &(f, t) in wave {
                let mut ts = Vec::new();
                out.refused |= tokens_in(&m, &s5, f, t, &mut ts) || refused_in(&m, f, t);
                toks.push(ts);
            }
            let runs: Vec<WalkRun> = toks.iter().map(|ts| walk_run(&m, ts)).collect();
            for (ts, run) in toks.iter().zip(&runs) {
                let entry = w;
                w = entry.then(run);
                let mut at = entry;
                records_in(src, &m, &lay, ts, &mut at, &mut out);
                debug_assert_eq!(at, w, "a chunk's writer's state out of its run");
            }
        }
        records_end(&m, &w, &mut out);
        (out, counts)
    }
"#;
