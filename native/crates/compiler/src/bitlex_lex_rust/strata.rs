//! The lexer of strata (decisions 0698 and 0732), written from the grammar's statements: tier 1's records made in
//! layers of masks, each layer read from the ones below it, as `rerail-python-lean`'s hand-written `strata` (the
//! reference, item 93's spike) makes them.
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
pub(super) fn with_strata(out: String, stmts: &[Stmt]) -> String {
    match strata(stmts) {
        Some(text) => out + &text,
        None => out,
    }
}

/// The regions the strata read: those with a string reader and a level.
fn regions(stmts: &[Stmt]) -> Option<&Regions> {
    stmts.iter().find_map(|s| match s {
        Stmt::Rounds { regions: Some(r), .. } if r.level.is_some() && !r.readers.is_empty() => Some(r),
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
                    if f == "escaped" {
                        if let Expr::Name(n) = x {
                            escaped.insert(n.clone());
                        }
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
fn strata(stmts: &[Stmt]) -> Option<String> {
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
    if let Err(e) = stratum3(&mut out, &mut ms, stmts) {
        panic!("the strata's stratum 3: {e}");
    }
    out.push_str(&ms.functions);
    Some(format!(
        "\n/// The lexer of strata (decisions 0698 and 0732): tier 1's records made in layers of masks, each read from the\n/// ones below it.\npub mod strata {{\n    #[allow(unused_imports)]\n    use super::s;\n    #[allow(unused_imports)]\n    use rerail_simd::prelude::*;\n    #[allow(unused_imports)]\n    use rerail_simd::Simd;\n{out}}}\n"
    ))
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
    let fields: Vec<String> = s1.iter().map(|(c, _)| ident(c)).chain(esc.iter().map(|c| format!("esc_{}", ident(c)))).collect();
    let _ = writeln!(out, "        B {{ {} }}\n    }}\n", fields.join(", "));
    let _ = writeln!(
        out,
        "    /// Blocks `from..from + out.len()`'s stratum 1 written in `out`, from the carries `c` into block `from` (left as\n    /// those out of its last): a text's blocks each written once, in place.\n    pub fn classes_into(src: &[u8], n: usize, from: usize, c: &mut S1, out: &mut [B]) {{\n        for (j, b) in out.iter_mut().enumerate() {{\n            *b = class_block(src, n, 64 * (from + j), c);\n        }}\n    }}\n\n    /// Stratum 1 of `buf[..n]` (padded, as `lex` reads it), a block each, made once for the text in one pass (one\n    /// reservation, a write a block).\n    pub fn classes(buf: &[u8], n: usize) -> Vec<B> {{\n        let mut c = S1::default();\n        (0..n.div_ceil(64)).map(|q| class_block(buf, n, 64 * q, &mut c)).collect()\n    }}\n"
    );
    // The test build's check: each bit against its byte's class, each escape against the run of the class before it.
    let _ = writeln!(out, "    /// Where stratum 1 of `buf[..n]` is not its bytes' classes and escapes, byte by byte (a test build's check).\n    #[cfg(feature = \"test-hooks\")]\n    pub fn classes_differ(buf: &[u8], n: usize) -> Option<String> {{\n        let bs = classes(buf, n);\n        for i in 0..n {{\n            let (b, bit) = (&bs[i / 64], i % 64);\n            let c = buf[i];");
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
        Masks { defs, classes: s1.iter().map(|(c, _)| (*c).to_owned()).collect(), escaped: esc.iter().map(|c| (*c).to_owned()).collect(), region, counts, written: BTreeSet::new(), functions: String::new() }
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
            Expr::Name(n) if self.region.contains_key(n) => format!("m.r.get({q}).map_or(0, |r| r.{})", self.region[n]),
            Expr::Name(n) if self.defs.contains_key(n) => {
                self.function(n)?;
                format!("m_{}(m, {q})", ident(n))
            }
            Expr::Name(n) if self.classes.contains(n) => format!("m.b.get({q}).map_or(0, |b| b.{})", ident(n)),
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
            Expr::Call(f, args) if f == "escaped" => match args.first() {
                Some(Arg::E(Expr::Name(c))) if self.escaped.contains(c) => format!("m.b.get({q}).map_or(0, |b| b.esc_{})", ident(c)),
                a => return Err(format!("escaped({a:?}) of no class")),
            },
            Expr::Test { target, method, k, other: None, .. } if self.counts.contains(target) && method == "eq" && k.unwrap_or(0) == 0 => format!("m.c.get({q}).map_or(0, |c| c.{}0)", ident(target)),
            e => return Err(format!("not yet a stratum's: {e:?}")),
        })
    }

    /// Mask `n` written as a function of the strata (`m_NAME`), once.
    fn function(&mut self, n: &str) -> Result<(), String> {
        if !self.written.insert(n.to_owned()) {
            return Ok(());
        }
        let e = self.defs[n];
        let body = self.val(e, "q")?;
        let _ = writeln!(self.functions, "\n    /// Mask `{n}` at block `q` (none past the text).\n    #[inline(always)]\n    fn m_{}(m: &M, q: usize) -> u64 {{\n        if q >= m.b.len() {{\n            return 0;\n        }}\n        {body}\n    }}", ident(n));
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
    /// The text's strata as the masks' functions read them: stratum 1's blocks, stratum 2's and 3's (none before each
    /// is made).
    pub struct M<'a> {{
        pub n: usize,
        pub b: &'a [B],
        pub r: &'a [R],
        pub c: &'a [C],
    }}

    impl M<'_> {{
        /// The bits of block `q` inside the text.
        #[inline(always)]
        fn lv(&self, q: usize) -> u64 {{
            if q < self.b.len() {{ super::valid(self.n, (64 * q) as isize) }} else {{ 0 }}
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

    /// Stratum 2 of the text whose stratum 1 is `b`: the regions walked left to right.
    pub fn regions(n: usize, b: &[B]) -> Vec<R> {{
        let m = M {{ n, b, r: &[], c: &[] }};
        let e: Vec<Ends> = (0..b.len()).map(|q| ends(&m, q)).collect();
        let mut r = vec![R::default(); b.len()];
        let (mut resume, mut last, mut lv) = (0usize, None::<usize>, 0u8);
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
                            set(&mut r, at, at + 1, |x| &mut x.deep);
                        }} else {{
                            lv += 1;
                            total += 1;
                        }}
                    }} else if lv == 0 {{
                        // A close with a template's frame on top.
                        set(&mut r, at, at + 1, |x| &mut x.deep);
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
            set(&mut r, t, t + 1, |x| &mut x.o[k]);
            if NEST > 1 {{
                let depth = if RESUMES[k] {{ around.len() }} else if last.is_some() {{ around.len() + 1 }} else {{ 0 }};
                if depth & 1 != 0 {{
                    set(&mut r, t, t + 1, |x| &mut x.d0);
                }}
                if depth & 2 != 0 {{
                    set(&mut r, t, t + 1, |x| &mut x.d1);
                }}
            }}
            let Some(c) = closer else {{
                set(&mut r, t, n, |x| &mut x.f[k]);
                set(&mut r, t + 1, n, |x| &mut x.hidden);
                break;
            }};
            set(&mut r, t, c, |x| &mut x.f[k]);
            let wide = (OR_BYTES[k] != 0 && e[c / 64].second[k] >> (c % 64) & 1 == 1).then_some(OR_BYTES[k]);
            if AFTER[k].is_empty() && wide.is_some() {{
                // A template opens at its second closer.
                if last.is_some() {{
                    if around.len() + 1 < NEST {{
                        around.push((last, lv));
                    }} else {{
                        set(&mut r, c, c + 1, |x| &mut x.deep);
                    }}
                }}
                if total == MAX {{
                    set(&mut r, c, c + 1, |x| &mut x.deep);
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
            set(&mut r, t + 1, to.min(n), |x| &mut x.hidden);
            resume = to.max(t + 1);
        }}
        r
    }}

    /// Stratum 2's mask of a name the regions make (`o_K`, `f_K`, the hidden bytes, the level's), a block each.
    pub fn region_mask(r: &[R], name: &str) -> Option<Vec<u64>> {{
        let pick: fn(&R) -> u64 = match name {{
{picks}
            _ => return None,
        }};
        Some(r.iter().map(pick).collect())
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
    let _ = writeln!(out, "    }}");
    if counts.is_empty() {
        let _ = writeln!(out, "\n    pub fn counts(n: usize, b: &[B], r: &[R]) -> (Vec<C>, bool) {{\n        let _ = (n, r);\n        (vec![C::default(); b.len()], false)\n    }}");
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
    let mut ups = Vec::new();
    for (_, up, down, _) in &counts {
        ups.push((ms.val(up, "q")?, ms.val(down, "q")?));
    }
    let _ = writeln!(out, "\n    /// Stratum 3 of the text whose strata 1 and 2 are `b` and `r`, a block each, and whether a count passes its bound\n    /// (the file is refused).\n    pub fn counts(n: usize, b: &[B], r: &[R]) -> (Vec<C>, bool) {{\n        let m = &M {{ n, b, r, c: &[] }};\n        let mut over = false;");
    for (name, ..) in &counts {
        let _ = writeln!(out, "        let mut k_{} = 0i8;", ident(name));
    }
    let _ = writeln!(out, "        let c = (0..b.len())\n            .map(|q| {{");
    for ((name, _, _, max), (up, down)) in counts.iter().zip(&ups) {
        let k = ident(name);
        let _ = writeln!(out, "                // `{name}`\n                let (z_{k}, c_{k}, o_{k}) = count_block({up}, {down}, k_{k}, {max});\n                k_{k} = c_{k};\n                over |= o_{k};");
    }
    let fields: Vec<String> = counts.iter().map(|(name, ..)| format!("{k}0: z_{k} & m.lv(q)", k = ident(name))).collect();
    let _ = writeln!(out, "                C {{ {} }}\n            }})\n            .collect();\n        (c, over)\n    }}", fields.join(", "));
    Ok(())
}
