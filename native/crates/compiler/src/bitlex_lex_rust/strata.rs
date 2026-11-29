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
use std::collections::BTreeSet;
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
    Some(format!(
        "\n/// The lexer of strata (decisions 0698 and 0732): tier 1's records made in layers of masks, each read from the\n/// ones below it.\npub mod strata {{\n    #[allow(unused_imports)]\n    use super::s;\n{out}}}\n"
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
