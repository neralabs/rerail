//! Evaluates a parsed Bitlex lexer over one input.
//!
//! Masks are word operations (`mask.rs`). Scans, counts, machines, run operations and every
//! operation inside a `hypotheses` block are evaluated byte by byte here: this file gives the
//! semantics; the branch-free lowerings in 03-bitlex.md §3 and 08-without-automata.md must agree
//! with it.

use crate::mask::Mask;
use crate::syntax::{Arg, Expr, Gram, MachineDef, NExpr, Stmt, TokenElem, TokenTest, UClass};
use std::collections::HashMap;

/// A state per byte: after the events at bytes `<= i` (`st`), before the event at `i` (`pre`),
/// and whether byte `i` was an event (`ev`).
#[derive(Clone)]
pub struct Scan {
    pub names: Vec<String>,
    pub groups: Vec<(String, Vec<String>)>,
    pub st: Vec<u8>,
    pub pre: Vec<u8>,
    pub ev: Mask,
    pub end: u8,
}

#[derive(Clone)]
pub enum Val {
    M(Mask),
    S(Scan),
    C(Vec<i32>),
    /// A number: each byte's value (`number`).
    N(Vec<u32>),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: String,
    pub start: usize,
    pub end: usize,
    /// A soft keyword's kind (its alias, else its word): the token keeps its own kind, and the grammar may take it
    /// as the keyword where it can take the keyword (`tree`). Its word is its text.
    pub soft: Option<String>,
    /// A mark (`mark K = E`): no width, before the token at `start`.
    pub mark: bool,
    /// A settling mark's (`, settles`): its least bit since the grammar token before, and
    /// whether its `drops` mask holds at the token's start (Q235). The extras before the bit
    /// are the nodes' that it is taken in; where it drops, the extra before the token goes.
    pub settle: Option<(usize, bool)>,
    /// The marks whose `loses` mask holds at this token's start: where a level asks for one
    /// of them here, the extra before the token is of no width, at its start (`tree`).
    pub lose: Vec<String>,
    /// The marks whose `refuses` question holds at this token's start (at the file's end, on
    /// the marks put there): where a level asks for one of them here, the file is refused.
    pub refuse: Vec<String>,
    /// A mark's: its `refuses taken` question holds at the token it is before, so a level
    /// that takes it refuses the file.
    pub refuse_taken: bool,
}

/// A `tree` section's grammar (docs/parser-generators/18-tree-as-grammar.md).
#[derive(Clone, Default)]
pub struct TreeDecl {
    /// Each `node` rule in order: kind, nested, content. The first is the root.
    pub rules: Vec<(String, bool, crate::syntax::Gram)>,
    /// Each `choice`: name, supertype, alternatives.
    pub choices: Vec<(String, Option<String>, crate::syntax::Gram)>,
    pub extra: Vec<String>,
    /// The tokens no rule takes (`untaken K`): `any` and `balanced` neither.
    pub untaken: Vec<String>,
    /// The root spans the whole file (`node K whole`): from byte 0, and it may hold no token.
    pub whole: bool,
    /// The marks (`hidden K`) taken where the grammar can take them, skipped elsewhere.
    pub hidden: Vec<String>,
    /// The marks' kinds, in the order declared.
    pub marks: Vec<String>,
    /// The soft keywords' kinds (`keywords K { … } soft { … }`).
    pub soft: Vec<String>,
    /// Each `refuse MARK in LEVEL …`: a hidden mark between a level's first token and its last
    /// refuses the file.
    pub refuse: Vec<(String, Vec<String>)>,
    /// The nested choices' names (`choice C nested`): levels of their own, as nested nodes.
    pub nested: Vec<String>,
    /// Each `reading NAME = …`, by name (`reread`).
    pub readings: Vec<(String, crate::syntax::Reading)>,
    /// The `remember` choices: the token each takes is its level's word (`as CHOICE`).
    pub remember: Vec<String>,
    /// The flags a level runs with (`flag F`, `with F A`, `unless F A`).
    pub flags: Vec<String>,
    /// Each `ending RULE K …`: what a nested level does with the node made last at it where it ends (decision 0668).
    pub endings: Vec<(String, String, crate::syntax::Ending)>,
    /// The `indented` levels (decision 0698): each holds the column of its first token, which a
    /// mark's `deeper` and `shallower` compare with. `tree::nodes` does not ask columns yet, and
    /// refuses a grammar that has them.
    pub indented: Vec<String>,
}

pub struct Output {
    /// The `tree` section, if the file has one.
    pub tree: Option<TreeDecl>,
    pub tokens: Vec<Token>,
    pub errors: Vec<String>,
    /// For each `rounds` block reached: a label and the rounds it took, the confirming one included.
    pub rounds: Vec<(String, usize)>,
    /// Every named value at the end, for checks against the oracles.
    pub vars: HashMap<String, Val>,
}

/// Segments of a `hypotheses` block, and the lane being evaluated.
struct Seg {
    first: Mask,
    last: Mask,
    lane: String,
}

struct TokDef {
    kind: String,
    start: Mask,
    through: Option<Mask>,
    last: Option<Mask>,
    /// A `read`'s regions with `open K`: each `K`, and the byte where a token ends open at the file's end
    /// (`TokenRule::open_ends`): there the token is a `K`.
    opens: Vec<(String, Mask)>,
}

pub struct Ev<'a> {
    src: &'a [u8],
    n: usize,
    /// With a prefix the file starts with (`Stmt::Prefix`), the stream's bytes: those after it.
    /// Classes, `~`, `next` and `back_fill` are cut to it, so no value has the prefix's bytes.
    stream: Option<Mask>,
    vars: HashMap<String, Val>,
    templates: HashMap<String, (Vec<String>, Vec<Stmt>)>,
    instances: HashMap<String, Vec<String>>,
    seg: Option<Seg>,
    lane_rejects: Vec<(String, Mask)>,
    lane_exit: Option<String>,
    errors: Vec<String>,
    rounds: Vec<(String, usize)>,
    prefix: String,
    toks: Vec<TokDef>,
    keywords: Vec<(String, Vec<(Vec<u8>, Option<String>)>, Vec<(Vec<u8>, Option<String>)>, bool)>,
    skip: Mask,
    /// Each `mark`, in the order declared: its kind, its bits, and whether the end has it.
    /// Each mark: its kind, its bits (none for a token mark), whether the end has it.
    marks: Vec<(String, Mask, bool)>,
    /// The token marks (`Stmt::TokenMark`), by their index in `marks`: the token before, then
    /// the run.
    token_marks: HashMap<usize, (Vec<TokenElem>, Vec<Vec<TokenElem>>)>,
    /// A mark's `unless after` words (`Stmt::Mark`), by its index in `marks`.
    unless: HashMap<usize, Vec<Vec<u8>>>,
    /// A settling mark's `drops` questions (`Stmt::Mark`, `GapPattern`), by its index in
    /// `marks`: none, where it has none.
    settles: HashMap<usize, Vec<crate::syntax::GapPattern>>,
    /// Each mark's `loses` questions, by its index in `marks`.
    loses: HashMap<usize, Vec<crate::syntax::GapPattern>>,
    /// Each mark's `refuses` questions, by its index in `marks`.
    refuses: HashMap<usize, Vec<crate::syntax::GapPattern>>,
    /// Each mark's `refuses taken` questions, by its index in `marks`.
    refuses_taken: HashMap<usize, Vec<crate::syntax::GapPattern>>,
    /// A mark's `else escape` reason (`Stmt::Mark`), by its index in `marks`.
    unplaced: HashMap<usize, String>,
    /// A mark's `before`s and `unless before`s (`Stmt::Mark`), by its index in `marks`: the
    /// tokens from the one after it, each with whether it is an `unless`.
    next: HashMap<usize, Vec<(bool, Vec<Vec<TokenElem>>)>>,
    tables: &'a HashMap<String, Vec<(u32, u32)>>,
    tree: Option<TreeDecl>,
    /// Each class's byte ranges, for `check`; and each `check`: a token kind and its grammar.
    byte_classes: HashMap<String, Vec<(u32, u32)>>,
    checks: Vec<(String, Gram)>,
    /// Each `escape … at KIND when …` (`Stmt::TokenEscape`): its reason, kind, test, mask, count.
    token_escapes: Vec<(String, String, TokenTest, Mask, u32)>,
    /// The marks' token tests (`MarkCheck`): the mark, `after`, the kind, the test, its mask,
    /// its count.
    mark_checks: Vec<(usize, bool, String, TokenTest, Mask, u32)>,
}

type R<T> = Result<T, String>;

/// Character ranges named `sym` in a tree-sitter `parser.c` (`static const TSCharacterRange`).
/// Expression nodes evaluated (each over the whole file), for cost estimates.
pub static OPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn load_table(parser_c: &str, sym: &str) -> R<Vec<(u32, u32)>> {
    let key = format!("{sym}[] = {{");
    let at = parser_c.find(&key).ok_or(format!("{sym} not in parser.c"))?;
    let body = &parser_c[at + key.len()..];
    let body = &body[..body.find("};").unwrap()];
    let lit = |s: &str| -> u32 {
        let s = s.trim();
        if let Some(h) = s.strip_prefix("0x") {
            u32::from_str_radix(h, 16).unwrap()
        } else if s.starts_with('\'') {
            let inner = &s[1..s.len() - 1];
            match inner {
                "\\\\" => b'\\' as u32,
                "\\'" => b'\'' as u32,
                _ => inner.chars().next().unwrap() as u32,
            }
        } else {
            s.parse().unwrap()
        }
    };
    let mut v = vec![];
    for part in body.split('}') {
        if let Some(p) = part.find('{') {
            let pair = &part[p + 1..];
            let (a, b) = pair.split_once(", ").ok_or("bad pair")?;
            v.push((lit(a), lit(b)));
        }
    }
    Ok(v)
}

impl<'a> Ev<'a> {
    pub fn run(prog: &[Stmt], src: &'a [u8], tables: &'a HashMap<String, Vec<(u32, u32)>>) -> R<Output> {
        let n = src.len();
        let stream = crate::syntax::prefix_of(prog)?.filter(|p| src.starts_with(p)).map(|p| Mask::from_fn(n, |i| i >= p.len()));
        let mut ev = Ev {
            src,
            n,
            stream,
            vars: HashMap::new(),
            templates: HashMap::new(),
            instances: HashMap::new(),
            seg: None,
            lane_rejects: vec![],
            lane_exit: None,
            errors: vec![],
            rounds: vec![],
            prefix: String::new(),
            toks: vec![],
            keywords: vec![],
            skip: Mask::zeros(n),
            marks: vec![],
            token_marks: HashMap::new(),
            next: HashMap::new(),
            unless: HashMap::new(),
            unplaced: HashMap::new(),
            settles: HashMap::new(),
            loses: HashMap::new(),
            refuses: HashMap::new(),
            refuses_taken: HashMap::new(),
            tables,
            tree: None,
            byte_classes: HashMap::new(),
            checks: vec![],
            token_escapes: vec![],
            mark_checks: vec![],
        };
        ev.exec(prog)?;
        let tokens = ev.finish()?;
        if let Some(tree) = &mut ev.tree {
            tree.marks = ev.marks.iter().map(|m| m.0.clone()).collect();
            tree.soft = ev.keywords.iter().flat_map(|k| k.2.iter().map(|(w, alias)| alias.clone().unwrap_or_else(|| String::from_utf8_lossy(w).into_owned()))).collect();
        }
        Ok(Output { tree: ev.tree, tokens, errors: ev.errors, rounds: ev.rounds, vars: ev.vars })
    }

    pub fn get_mask(&self, name: &str) -> Option<&Mask> {
        match self.vars.get(name) {
            Some(Val::M(m)) => Some(m),
            _ => None,
        }
    }

    fn exec(&mut self, prog: &[Stmt]) -> R<()> {
        for s in prog {
            self.stmt(s)?;
        }
        Ok(())
    }

    /// `m` cut to the stream (`stream`): as it is without a prefix.
    fn cut(&self, m: Mask) -> Mask {
        match &self.stream {
            Some(s) => m.and(s),
            None => m,
        }
    }

    fn err(&mut self, msg: &str, m: &Mask) {
        if let Some(i) = m.first() {
            self.errors.push(format!("{}{msg} (byte {i})", self.prefix));
        }
    }

    fn stmt(&mut self, s: &Stmt) -> R<()> {
        match s {
            Stmt::Lexer(_) => {}
            Stmt::Number(name, e) => {
                let v = self.number(e)?;
                self.vars.insert(name.clone(), Val::N(v));
            }
            Stmt::Class(name, items) => {
                self.byte_classes.insert(name.clone(), items.clone());
                let m = Mask::from_fn(self.n, |i| {
                    let b = self.src[i] as u32;
                    items.iter().any(|&(lo, hi)| lo <= b && b <= hi)
                });
                let m = self.cut(m);
                self.vars.insert(name.clone(), Val::M(m));
            }
            Stmt::Mask(name, e) => {
                let m = self.mask(e)?;
                self.vars.insert(name.clone(), Val::M(m));
            }
            Stmt::Reflect { name, a, an, b, bn, reset, start_lane } => {
                let (a, b) = (self.mask(a)?, self.mask(b)?);
                let reset = match reset {
                    Some(r) => self.mask(r)?,
                    None => Mask::zeros(self.n),
                };
                let names = vec!["out".to_string(), an.clone(), bn.clone()];
                let start = if *start_lane {
                    let seg = self.seg.as_ref().ok_or("`start lane` outside hypotheses")?;
                    names.iter().position(|x| *x == seg.lane).ok_or(format!("lane {} is no state of {name}", seg.lane))? as u8
                } else {
                    0
                };
                let first = self.seg.as_ref().map(|s| s.first.clone());
                let (mut st, mut pre, mut evm) = (vec![0u8; self.n], vec![0u8; self.n], Mask::zeros(self.n));
                let mut x = 0u8;
                for i in 0..self.n {
                    if i == 0 || first.as_ref().is_some_and(|f| f.get(i)) {
                        x = start
                    }
                    pre[i] = x;
                    if reset.get(i) {
                        x = 0
                    } else if a.get(i) {
                        x = (4 - x) % 3; // 1 - x mod 3
                        evm.set(i)
                    } else if b.get(i) {
                        x = (5 - x) % 3; // 2 - x mod 3
                        evm.set(i)
                    }
                    st[i] = x;
                }
                self.vars.insert(name.clone(), Val::S(Scan { names, groups: vec![], st, pre, ev: evm, end: x }));
            }
            Stmt::Count { name, up, down, reset, max } => {
                let (u, d) = (self.mask(up)?, self.mask(down)?);
                let reset = match reset {
                    Some(r) => self.mask(r)?,
                    None => Mask::zeros(self.n),
                };
                let first = self.seg.as_ref().map(|s| s.first.clone());
                let mut v = vec![0i32; self.n];
                let mut x = 0i32;
                for i in 0..self.n {
                    if first.as_ref().is_some_and(|f| f.get(i)) {
                        x = 0
                    }
                    if reset.get(i) {
                        x = 0
                    } else if u.get(i) {
                        x = (x + 1).min(*max as i32 + 1)
                    } else if d.get(i) && x > 0 {
                        x -= 1
                    }
                    v[i] = x;
                }
                let over = Mask::from_fn(self.n, |i| v[i] > *max as i32);
                let msg = format!("{name} exceeds max {max}");
                if self.seg.is_some() {
                    self.lane_rejects.push((msg, over));
                } else {
                    self.err(&msg, &over);
                }
                self.vars.insert(name.clone(), Val::C(v));
            }
            Stmt::Machine(name, def) => {
                let sc = self.machine(def)?;
                self.vars.insert(name.clone(), Val::S(sc));
            }
            Stmt::Block { name, params, body } => {
                self.templates.insert(name.clone(), (params.clone(), body.clone()));
            }
            Stmt::Inst { name, template, args } => self.instance(name, template, args)?,
            Stmt::Hyp { name, split, lanes, body } => self.hypotheses(name, split, lanes, body)?,
            Stmt::Reject(msg, e) => {
                let m = self.mask(e)?;
                if self.seg.is_none() {
                    return Err("reject outside hypotheses".into());
                }
                self.lane_rejects.push((msg.clone(), m));
            }
            Stmt::Exit(name) => self.lane_exit = Some(name.clone()),
            Stmt::Rounds { n: Some(n), body, .. } => self.rounds(*n, body)?,
            // Regions with a level: no fixed point of masks, walked (`RegionLevel`).
            Stmt::Rounds { n: None, regions: Some(r), .. } if r.level.is_some() => self.walk_regions(r)?,
            // The fixed point: a strictly causal body is right on a byte more each round, so it
            // settles within a round per byte, and one to confirm.
            Stmt::Rounds { n: None, body, .. } => {
                crate::syntax::strictly_causal(body)?;
                self.rounds(self.n + 2, body)?
            }
            Stmt::Carry(..) | Stmt::Next(..) => return Err("carry or next outside rounds".into()),
            Stmt::Ucode { over, classes } => {
                let over = self.mask(over)?;
                let mut ms: Vec<Mask> = classes.iter().map(|_| Mask::zeros(self.n)).collect();
                let mut i = 0;
                while i < self.n {
                    if !over.get(i) {
                        i += 1;
                        continue;
                    }
                    let (cp, len) = decode(&self.src[i..]);
                    for (k, (_, c)) in classes.iter().enumerate() {
                        let hit = match c {
                            UClass::Points(v) => v.iter().any(|&(lo, hi)| lo <= cp && cp <= hi),
                            UClass::Table(file, sym) => {
                                let t = self.tables.get(&format!("{file}:{sym}")).ok_or(format!("no table {file}:{sym}"))?;
                                t.iter().any(|&(lo, hi)| lo <= cp && cp <= hi)
                            }
                        };
                        if hit {
                            for j in i..(i + len).min(self.n) {
                                ms[k].set(j)
                            }
                        }
                    }
                    i += len;
                }
                for ((name, _), m) in classes.iter().zip(ms) {
                    self.vars.insert(name.clone(), Val::M(m));
                }
            }
            Stmt::Token { kind, start, through, last, rule } => {
                let start = self.mask(start)?;
                let through = match through {
                    Some(t) => Some(self.mask(t)?),
                    None => None,
                };
                let last = match last {
                    Some(l) => Some(self.mask(l)?),
                    None => None,
                };
                let mut opens = Vec::new();
                for (k, e) in rule.as_ref().map(|r| r.open_ends()).unwrap_or_default() {
                    opens.push((k, self.mask(&e)?));
                }
                self.toks.push(TokDef { kind: kind.clone(), start, through, last, opens });
            }
            Stmt::Keywords { kind, words, soft, required } => {
                self.keywords.push((kind.clone(), words.clone(), soft.clone(), *required));
            }
            Stmt::Skip(e) => {
                let m = self.mask(e)?;
                self.skip = self.skip.or(&m);
            }
            // Read at the start (`stream`).
            Stmt::Prefix(_) => {}
            // A backend's (`long_of`): no mask.
            Stmt::Long(_) => {}
            // A fact of the token loop: no mask of its own (decision 0607).
            Stmt::Assume { .. } | Stmt::AssumeEnds { .. } | Stmt::Speculate { .. } => {}
            Stmt::Tree { body, .. } => {
                self.tree.get_or_insert_with(TreeDecl::default);
                // `leaf K R` as the grammar's other elements say it (`desugar_leaves`).
                self.exec(&crate::syntax::desugar_leaves(body).map_err(|e| e.to_string())?)?;
            }
            Stmt::Node { kind, nested, whole, body, .. } => {
                let tree = self.tree.get_or_insert_with(TreeDecl::default);
                if tree.rules.is_empty() {
                    tree.whole = *whole;
                }
                tree.rules.push((kind.clone(), *nested, body.clone()));
            }
            Stmt::Choice { name, supertype, body, nested } => {
                let t = self.tree.get_or_insert_with(TreeDecl::default);
                t.choices.push((name.clone(), supertype.clone(), body.clone()));
                if *nested {
                    t.nested.push(name.clone());
                }
            }
            Stmt::Check { kind, body } => self.checks.push((kind.clone(), body.clone())),
            Stmt::TokenEscape { why, kind, test, expr, least } => {
                let m = self.mask(expr)?;
                self.token_escapes.push((why.clone(), kind.clone(), *test, m, *least));
            }
            Stmt::Extra(kinds) => self.tree.get_or_insert_with(TreeDecl::default).extra.extend(kinds.iter().cloned()),
            Stmt::Hidden(kinds) => self.tree.get_or_insert_with(TreeDecl::default).hidden.extend(kinds.iter().cloned()),
            Stmt::Untaken(kinds) => self.tree.get_or_insert_with(TreeDecl::default).untaken.extend(kinds.iter().cloned()),
            Stmt::Refuse { mark, levels } => self.tree.get_or_insert_with(TreeDecl::default).refuse.push((mark.clone(), levels.clone())),
            Stmt::Reading { name, reading } => self.tree.get_or_insert_with(TreeDecl::default).readings.push((name.clone(), reading.clone())),
            Stmt::Flags(names) => self.tree.get_or_insert_with(TreeDecl::default).flags.extend(names.iter().cloned()),
            Stmt::Remember(names) => self.tree.get_or_insert_with(TreeDecl::default).remember.extend(names.iter().cloned()),
            Stmt::Indented(names) => self.tree.get_or_insert_with(TreeDecl::default).indented.extend(names.iter().cloned()),
            // Applied by the parser (`A as IMPLIED` in the rule's body).
            Stmt::Implied { .. } => {}
            // The executors' (decision 0650): this evaluator refuses a file whose statement fails, as before.
            Stmt::Recover { .. } => {}
            Stmt::Ending { rule, kind, ending } => self.tree.get_or_insert_with(TreeDecl::default).endings.push((rule.clone(), kind.clone(), ending.clone())),
            Stmt::Mark { kind, at, end, unless, unplaced, checks, next, settles, drops, loses, refuses, refuses_taken, .. } => {
                let m = self.mask(at)?;
                if !refuses_taken.is_empty() {
                    self.refuses_taken.insert(self.marks.len(), refuses_taken.clone());
                }
                if !refuses.is_empty() {
                    self.refuses.insert(self.marks.len(), refuses.clone());
                }
                if !loses.is_empty() {
                    self.loses.insert(self.marks.len(), loses.clone());
                }
                if *settles {
                    self.settles.insert(self.marks.len(), drops.clone());
                }
                if !next.is_empty() {
                    self.next.insert(self.marks.len(), next.clone());
                }
                for c in checks {
                    let x = self.mask(&c.expr)?;
                    self.mark_checks.push((self.marks.len(), c.after, c.kind.clone(), c.test, x, c.least));
                }
                if !unless.is_empty() {
                    self.unless.insert(self.marks.len(), unless.clone());
                }
                if let Some(why) = unplaced {
                    self.unplaced.insert(self.marks.len(), why.clone());
                }
                self.marks.push((kind.clone(), m, *end));
            }
            Stmt::TokenMark { kind, before, seq, next } => {
                self.token_marks.insert(self.marks.len(), (before.clone(), seq.clone()));
                if !next.is_empty() {
                    self.next.insert(self.marks.len(), next.clone());
                }
                self.marks.push((kind.clone(), Mask::zeros(self.n), false));
            }
            Stmt::Error(msg, e) | Stmt::TokenError(msg, e) => {
                let m = self.mask(e)?;
                self.err(msg, &m);
            }
            // Recorded with the errors, so every tool counts it as a fallback, by its reason.
            Stmt::Escape(msg, e) => {
                let m = self.mask(e)?;
                self.err(&format!("escape: {msg}"), &m);
            }
        }
        Ok(())
    }

    fn instance(&mut self, name: &str, template: &str, args: &[Expr]) -> R<()> {
        let (params, body) = self.templates.get(template).cloned().ok_or(format!("no block {template}"))?;
        if params.len() != args.len() {
            return Err(format!("{name}: {} arguments for {} parameters", args.len(), params.len()));
        }
        let vals: Vec<Mask> = args.iter().map(|a| self.mask(a)).collect::<R<_>>()?;
        let mut defined = params.clone();
        body.iter().for_each(|s| s.defines(&mut defined));
        let saved: Vec<(String, Option<Val>)> = defined.iter().map(|d| (d.clone(), self.vars.remove(d))).collect();
        for (p, v) in params.iter().zip(vals) {
            self.vars.insert(p.clone(), Val::M(v));
        }
        let new_prefix = format!("{}{name}: ", self.prefix);
        let old_prefix = std::mem::replace(&mut self.prefix, new_prefix);
        let r = self.exec(&body);
        self.prefix = old_prefix;
        r?;
        for d in &defined {
            if let Some(v) = self.vars.remove(d) {
                self.vars.insert(format!("{name}.{d}"), v);
            }
        }
        for (d, v) in saved {
            if let Some(v) = v {
                self.vars.insert(d, v);
            }
        }
        let inst = self.instances.entry(template.to_string()).or_default();
        if !inst.iter().any(|x| x == name) {
            inst.push(name.to_string());
        }
        Ok(())
    }

    /// Regions walked left to right, as the backends walk them (`block::Walk`), with a level
    /// (`RegionLevel`): their `o_K`, `f_K`, `else`s, hidden bytes and deep brackets.
    fn walk_regions(&mut self, r: &crate::syntax::Regions) -> R<()> {
        let n = self.n;
        let level = r.level.as_ref().expect("a level");
        let (opens, closes) = (self.mask(&level.opens)?, self.mask(&level.closes)?);
        let mut ins = Vec::new();
        for k in &r.kinds {
            let second = match &k.or {
                Some((c2, m)) => Some((self.mask(c2)?, *m)),
                None => None,
            };
            let closer = self.mask(&k.closer)?;
            let all = match &second {
                Some((c2, _)) => closer.or(c2),
                None => closer.clone(),
            };
            ins.push((self.mask(&k.opener)?, all, second));
        }
        // A kind that nests itself (`Region::nests`, decision 0625): its openers in it that are no
        // closer, each a level one byte on, and its `else` past its levels.
        let inner: Vec<Option<Mask>> = ins.iter().zip(&r.kinds).map(|((o, c, _), k)| k.nests.as_ref().map(|_| o.andnot(c))).collect();
        let mut too_deep: Vec<Mask> = r.kinds.iter().map(|_| Mask::zeros(n)).collect();
        // The first bit of `m` in `from..to`, a word at a time.
        let next = |m: &Mask, from: usize, to: usize| {
            let (mut i, to) = (from, to.min(n));
            while i < to {
                let w = m.w[i / 64] >> (i % 64);
                if w != 0 {
                    return Some(i + w.trailing_zeros() as usize).filter(|&b| b < to);
                }
                i = (i / 64 + 1) * 64;
            }
            None
        };
        let (mut hidden, mut deep) = (Mask::zeros(n), Mask::zeros(n));
        let mut open: Vec<Mask> = r.kinds.iter().map(|_| Mask::zeros(n)).collect();
        let mut fill = open.clone();
        let mut empty = open.clone();
        let set = |m: &mut Mask, a: usize, b: usize| (a..b.min(n)).for_each(|i| m.set(i));
        let plain = |k: &str| r.kinds.iter().position(|q| q.kind == k).expect("verified: a kind");
        let (mut resume, mut last, mut lv) = (0usize, None::<usize>, 0u8);
        let nest = level.nest.as_ref().map_or(1, |x| usize::from(x.0));
        let mut around: Vec<(Option<usize>, u8)> = Vec::new();
        // The frames open in templates' code, the templates' and the brackets': `max` bounds them.
        let mut total = 0u8;
        let (mut d0, mut d1) = (Mask::zeros(n), Mask::zeros(n));
        loop {
            let mut best: Option<(usize, usize)> = None;
            for (k, kind) in r.kinds.iter().enumerate() {
                if !kind.after.is_empty() && !(lv == 0 && last.is_some_and(|l| kind.after.iter().any(|a| plain(a) == l))) {
                    continue;
                }
                if let Some(t) = next(&ins[k].0, resume, n).filter(|&t| best.is_none_or(|b| t < b.0)) {
                    best = Some((t, k));
                }
            }
            if last.is_some() {
                let limit = best.map_or(n, |b| b.0);
                let (o, c) = (next(&opens, resume, limit), next(&closes, resume, limit));
                if let Some(b) = o.into_iter().chain(c).min() {
                    if o == Some(b) {
                        if total == level.max {
                            deep.set(b);
                        } else {
                            lv += 1;
                            total += 1;
                        }
                    } else if lv == 0 {
                        // A close with a template's frame on top.
                        deep.set(b);
                    } else {
                        lv -= 1;
                        total -= 1;
                    }
                    resume = b + 1;
                    continue;
                }
            }
            let Some((t, k)) = best else { break };
            let kind = &r.kinds[k];
            // Its closer past its opener's bytes (`Region::opens`); one that nests itself, the
            // first with no level of it open (`Region::nests`): an opener in it at `p` opens one
            // at `p + 1`, which a closer from `p + 2` on closes, the innermost first.
            let closer = match (&kind.nests, &inner[k]) {
                (Some((levels, _)), Some(io)) => {
                    let (mut lv, mut from_o, mut from_c) = (0u8, t + 1, t + usize::from(kind.opens));
                    loop {
                        let c = next(&ins[k].1, from_c, n);
                        if let Some(p) = next(io, from_o, c.map_or(n, |c| c - 1)).filter(|&p| p + 1 < n) {
                            if lv == *levels {
                                too_deep[k].set(p + 1);
                            } else {
                                lv += 1;
                            }
                            from_o = p + 1;
                            continue;
                        }
                        match c {
                            Some(c) if lv > 0 => {
                                lv -= 1;
                                from_c = c + 1;
                            }
                            c => break c,
                        }
                    }
                }
                _ => next(&ins[k].1, t + usize::from(kind.opens), n),
            };
            if let (Some((_, m)), None) = (&kind.empty, closer) {
                empty[k].set(t);
                set(&mut hidden, t + 1, t + usize::from(*m));
                resume = t + usize::from(*m);
                continue;
            }
            open[k].set(t);
            if level.nest.is_some() {
                let depth = if kind.resumes { around.len() } else if last.is_some() { around.len() + 1 } else { 0 };
                if depth & 1 != 0 {
                    d0.set(t);
                }
                if depth & 2 != 0 {
                    d1.set(t);
                }
            }
            let Some(c) = closer else {
                set(&mut fill[k], t, n);
                set(&mut hidden, t + 1, n);
                break;
            };
            set(&mut fill[k], t, c);
            let wide = ins[k].2.as_ref().filter(|(c2, _)| c2.get(c)).map(|x| x.1);
            if kind.after.is_empty() && wide.is_some() {
                if last.is_some() {
                    if around.len() + 1 < nest {
                        around.push((last, lv));
                    } else {
                        deep.set(c);
                    }
                }
                if total == level.max {
                    deep.set(c);
                } else {
                    total += 1;
                }
                (last, lv) = (Some(k), 0);
            }
            if kind.resumes && wide.is_none() {
                (last, lv) = around.pop().unwrap_or((None, 0));
                total = total.saturating_sub(1);
            }
            let to = if kind.outside { c } else { c + usize::from(wide.unwrap_or(kind.bytes)) };
            set(&mut hidden, t + 1, to);
            resume = to.max(t + 1);
        }
        for (k, kind) in r.kinds.iter().enumerate() {
            self.vars.insert(format!("o_{}", kind.kind), Val::M(open[k].clone()));
            self.vars.insert(format!("f_{}", kind.kind), Val::M(fill[k].clone()));
            if let Some((e, _)) = &kind.empty {
                self.vars.insert(e.clone(), Val::M(empty[k].clone()));
            }
            if let Some((_, e)) = &kind.nests {
                self.vars.insert(e.clone(), Val::M(std::mem::replace(&mut too_deep[k], Mask::zeros(0))));
            }
        }
        self.vars.insert(r.hidden.clone(), Val::M(hidden));
        self.vars.insert(level.deep.clone(), Val::M(deep));
        if let Some((_, a, b)) = &level.nest {
            self.vars.insert(a.clone(), Val::M(d0));
            self.vars.insert(b.clone(), Val::M(d1));
        }
        Ok(())
    }

    fn rounds(&mut self, n: usize, body: &[Stmt]) -> R<()> {
        let carries: Vec<(&String, &Expr)> = body.iter().filter_map(|s| if let Stmt::Carry(a, e) = s { Some((a, e)) } else { None }).collect();
        let nexts: Vec<(&String, &Expr)> = body.iter().filter_map(|s| if let Stmt::Next(a, e) = s { Some((a, e)) } else { None }).collect();
        let label = format!("{}rounds({})", self.prefix, carries.first().map(|c| c.0.as_str()).unwrap_or(""));
        for (name, e) in &carries {
            let m = self.mask(e)?;
            self.vars.insert((*name).clone(), Val::M(m));
        }
        let err_mark = self.errors.len();
        let rej_mark = self.lane_rejects.len();
        let rest: Vec<Stmt> = body.iter().filter(|s| !matches!(s, Stmt::Carry(..) | Stmt::Next(..))).cloned().collect();
        for r in 1..=n {
            self.errors.truncate(err_mark);
            self.lane_rejects.truncate(rej_mark);
            self.exec(&rest)?;
            let next: Vec<Mask> = nexts.iter().map(|(_, e)| self.mask(e)).collect::<R<_>>()?;
            let mut changed = Mask::zeros(self.n);
            for ((name, _), m) in nexts.iter().zip(&next) {
                let cur = match self.vars.get(*name) {
                    Some(Val::M(c)) => c,
                    _ => return Err(format!("next {name}: no carry of that name")),
                };
                changed = changed.or(&cur.xor(m));
            }
            if std::env::var("BITLEX_TRACE").is_ok_and(|v| label.contains(&v)) {
                let show = |m: &Mask| m.ones_iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
                for ((name, _), m) in nexts.iter().zip(&next) {
                    eprintln!("{label} round {r}: next {name} = [{}]", show(m));
                }
            }
            if !changed.any() {
                self.rounds.push((label, r));
                return Ok(());
            }
            if r == n {
                self.rounds.push((label.clone(), n + 1));
                if self.seg.is_some() {
                    self.lane_rejects.push((format!("{label} did not settle"), changed));
                } else {
                    self.errors.push(format!("{label} did not settle in {n}"));
                }
                return Ok(());
            }
            for ((name, _), m) in nexts.iter().zip(next) {
                self.vars.insert((*name).clone(), Val::M(m));
            }
        }
        Ok(())
    }

    fn hypotheses(&mut self, name: &str, split: &Expr, lanes: &[String], body: &[Stmt]) -> R<()> {
        if self.seg.is_some() {
            return Err("nested hypotheses".into());
        }
        let n = self.n;
        if n == 0 {
            // No segments: evaluate once so every name is defined, over no bytes.
            self.seg = Some(Seg { first: Mask::zeros(0), last: Mask::zeros(0), lane: lanes[0].clone() });
            let r = self.exec(body);
            self.seg = None;
            return r;
        }
        let split = self.mask(split)?;
        let mut first = split.prev(1);
        first.set(0);
        let mut last = split.clone();
        last.set(n - 1);
        let starts: Vec<usize> = first.ones_iter().collect();
        let seg_of = |i: usize| starts.partition_point(|&s| s <= i) - 1;
        let mut defined = vec![];
        body.iter().for_each(|s| s.defines(&mut defined));
        let saved: Vec<(String, Option<Val>)> = defined.iter().map(|d| (d.clone(), self.vars.remove(d))).collect();
        let mut lane_vals: Vec<HashMap<String, Val>> = vec![];
        let mut exits: Vec<Vec<usize>> = vec![];
        let mut rejects: Vec<Vec<Option<String>>> = vec![];
        let err_mark = self.errors.len();
        for lane in lanes {
            self.seg = Some(Seg { first: first.clone(), last: last.clone(), lane: lane.clone() });
            self.lane_rejects.clear();
            self.lane_exit = None;
            let r = self.exec(body);
            self.seg = None;
            r?;
            if self.errors.len() > err_mark {
                return Err(format!("errors inside hypotheses {name}: {:?}", &self.errors[err_mark..]));
            }
            let exit = self.lane_exit.clone().ok_or(format!("hypotheses {name}: no exit"))?;
            let sc = match self.vars.get(&exit) {
                Some(Val::S(s)) => s.clone(),
                _ => return Err(format!("exit {exit}: not a scan")),
            };
            let map: Vec<usize> = sc.names.iter().map(|s| lanes.iter().position(|l| l == s).unwrap_or(usize::MAX)).collect();
            exits.push(starts.iter().enumerate().map(|(k, _)| {
                let e = if k + 1 < starts.len() { starts[k + 1] - 1 } else { n - 1 };
                map[sc.st[e] as usize]
            }).collect());
            let mut rj: Vec<Option<String>> = vec![None; starts.len()];
            for (msg, m) in &self.lane_rejects {
                for i in m.ones_iter() {
                    let k = seg_of(i);
                    if rj[k].is_none() {
                        rj[k] = Some(msg.clone())
                    }
                }
            }
            rejects.push(rj);
            let mut vals = HashMap::new();
            for d in &defined {
                if let Some(v) = self.vars.remove(d) {
                    vals.insert(d.clone(), v);
                }
            }
            lane_vals.push(vals);
        }
        for (d, v) in saved {
            if let Some(v) = v {
                self.vars.insert(d, v);
            }
        }
        // The real lane of each segment: a walk here; a scan of 3-state maps when lowered.
        let mut lane = 0usize;
        let mut lane_of = vec![0u8; n];
        for k in 0..starts.len() {
            let e = if k + 1 < starts.len() { starts[k + 1] } else { n };
            for x in &mut lane_of[starts[k]..e] {
                *x = lane as u8
            }
            if let Some(msg) = &rejects[lane][k] {
                self.errors.push(format!("{}{name}: {msg} (byte {})", self.prefix, starts[k]));
                lane = 0;
            } else {
                lane = exits[lane][k];
                if lane == usize::MAX {
                    return Err(format!("hypotheses {name}: exit state is no lane"));
                }
            }
        }
        if lane != 0 {
            self.errors.push(format!("{}{name}: the file ends in lane {}", self.prefix, lanes[lane]));
        }
        let sel: Vec<Mask> = (0..lanes.len()).map(|l| Mask::from_fn(n, |i| lane_of[i] as usize == l)).collect();
        for d in &defined {
            let vs: Vec<&Val> = lane_vals.iter().filter_map(|m| m.get(d)).collect();
            if vs.len() != lanes.len() {
                continue;
            }
            let v = match vs[0] {
                Val::M(_) => {
                    let mut out = Mask::zeros(n);
                    for (l, v) in vs.iter().enumerate() {
                        if let Val::M(m) = v {
                            out = out.or(&m.and(&sel[l]))
                        }
                    }
                    Val::M(out)
                }
                Val::C(_) => Val::C((0..n).map(|i| if let Val::C(c) = vs[lane_of[i] as usize] { c[i] } else { 0 }).collect()),
                Val::N(_) => Val::N((0..n).map(|i| if let Val::N(c) = vs[lane_of[i] as usize] { c[i] } else { 0 }).collect()),
                Val::S(s0) => {
                    let mut s = s0.clone();
                    for i in 0..n {
                        if let Val::S(sl) = vs[lane_of[i] as usize] {
                            s.st[i] = sl.st[i];
                            s.pre[i] = sl.pre[i];
                            if sl.ev.get(i) {
                                s.ev.set(i)
                            } else {
                                s.ev.clear(i)
                            }
                        }
                    }
                    s.end = s.st[n - 1];
                    Val::S(s)
                }
            };
            self.vars.insert(d.clone(), v);
        }
        Ok(())
    }

    fn machine(&mut self, def: &MachineDef) -> R<Scan> {
        if self.seg.is_some() {
            return Err("machines inside hypotheses are not supported".into());
        }
        let evs: Vec<Mask> = def.events.iter().map(|(_, e)| self.mask(e)).collect::<R<_>>()?;
        let sidx = |s: &str| def.states.iter().position(|x| x == s).ok_or(format!("no state {s}"));
        let ns = def.states.len();
        let nsym = def.events.len();
        let err_state = def.states.iter().position(|x| x == "error");
        let mut table = vec![vec![usize::MAX; nsym]; ns];
        for (st, syms, to) in &def.rules {
            let (a, b) = (sidx(st)?, sidx(to)?);
            for sy in syms {
                if sy == "any" {
                    continue;
                }
                let k = def.events.iter().position(|e| &e.0 == sy).ok_or(format!("no event {sy}"))?;
                table[a][k] = b;
            }
        }
        for (st, syms, to) in &def.rules {
            if syms.iter().any(|s| s == "any") {
                let (a, b) = (sidx(st)?, sidx(to)?);
                for k in 0..nsym {
                    if table[a][k] == usize::MAX {
                        table[a][k] = b
                    }
                }
            }
        }
        for s in 0..ns {
            for k in 0..nsym {
                if table[s][k] == usize::MAX {
                    table[s][k] = s
                }
            }
        }
        if let Some(e) = err_state {
            table[e] = vec![e; nsym];
        }
        let mut x = sidx(&def.start)?;
        let (mut st, mut pre, mut evm) = (vec![0u8; self.n], vec![0u8; self.n], Mask::zeros(self.n));
        for i in 0..self.n {
            pre[i] = x as u8;
            if let Some(k) = evs.iter().position(|m| m.get(i)) {
                x = table[x][k];
                evm.set(i);
            }
            st[i] = x as u8;
        }
        let end = x as u8;
        let mut sc = Scan { names: def.states.clone(), groups: def.groups.clone(), st, pre, ev: evm, end };
        // `final` is checked by the lexer's own error statements; record it for `final()`.
        sc.groups.push(("__final".into(), def.finals.clone()));
        Ok(sc)
    }

    fn state_set(&self, sc: &Scan, names: &[String]) -> R<Vec<bool>> {
        let mut v = vec![false; sc.names.len()];
        for nm in names {
            if let Some(i) = sc.names.iter().position(|x| x == nm) {
                v[i] = true;
            } else if let Some((_, g)) = sc.groups.iter().find(|g| &g.0 == nm) {
                for s in g {
                    v[sc.names.iter().position(|x| x == s).ok_or(format!("no state {s}"))?] = true;
                }
            } else {
                return Err(format!("no state or group {nm}"));
            }
        }
        Ok(v)
    }

    /// A number's values, one per byte, directly: the reference the planes are checked by.
    fn number(&self, e: &NExpr) -> R<Vec<u32>> {
        let n = self.n;
        Ok(match e {
            NExpr::Position => (0..n).map(|i| i as u32).collect(),
            NExpr::Name(nm) => match self.lookup(nm)?.as_slice() {
                [Val::N(v)] => v.clone(),
                _ => return Err(format!("{nm} is not a number")),
            },
            NExpr::Sub(a, b) => self.number(a)?.iter().zip(&self.number(b)?).map(|(x, y)| x.wrapping_sub(*y)).collect(),
            NExpr::Fill { s, e, v, back } => {
                if self.seg.is_some() {
                    return Err("a number in hypotheses".into());
                }
                let (s, e, v) = (self.mask(s)?, self.mask(e)?, self.number(v)?);
                let mut out = vec![0u32; n];
                let mut from: Option<u32> = None;
                let order: Box<dyn Iterator<Item = usize>> = if *back { Box::new((0..n).rev()) } else { Box::new(0..n) };
                for i in order {
                    if s.get(i) {
                        from = Some(v[i]);
                    } else if e.get(i) {
                        from = None;
                    }
                    out[i] = from.unwrap_or(0);
                }
                out
            }
        })
    }

    fn lookup(&self, name: &str) -> R<Vec<&Val>> {
        if let Some((t, rest)) = name.split_once("*.") {
            let insts = self.instances.get(t).ok_or(format!("no instances of {t}"))?;
            return insts.iter().map(|i| self.vars.get(&format!("{i}.{rest}")).ok_or(format!("no {i}.{rest}"))).collect();
        }
        Ok(vec![self.vars.get(name).ok_or(format!("undefined: {name}"))?])
    }

    fn seg_prev(&self, a: &Mask, k: usize) -> Mask {
        let m = a.prev(k);
        match &self.seg {
            Some(s) if k > 0 => m.andnot(&s.first.span(k)),
            _ => m,
        }
    }
    fn seg_next(&self, a: &Mask, k: usize) -> Mask {
        let m = a.next(k);
        match &self.seg {
            Some(s) if k > 0 => {
                let mut cut = s.last.clone();
                for j in 1..k {
                    cut = cut.or(&s.last.next(j));
                }
                m.andnot(&cut)
            }
            _ => m,
        }
    }

    fn mask(&self, e: &Expr) -> R<Mask> {
        let n = self.n;
        if !matches!(e, Expr::Name(_) | Expr::Empty) {
            OPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(match e {
            Expr::Empty => Mask::zeros(n),
            Expr::Name(nm) => {
                if let Some(s) = &self.seg {
                    if nm == "first" {
                        return Ok(s.first.clone());
                    }
                    if nm == "last" {
                        return Ok(s.last.clone());
                    }
                }
                let vs = self.lookup(nm)?;
                let mut out = Mask::zeros(n);
                for v in vs {
                    match v {
                        Val::M(m) => out = out.or(m),
                        _ => return Err(format!("{nm} is not a mask")),
                    }
                }
                out
            }
            Expr::Not(a) => self.cut(self.mask(a)?.not()),
            Expr::And(a, b) => self.mask(a)?.and(&self.mask(b)?),
            Expr::Or(a, b) => self.mask(a)?.or(&self.mask(b)?),
            Expr::Xor(a, b) => self.mask(a)?.xor(&self.mask(b)?),
            Expr::Test { target, method, from, to, k, other, arg } => {
                let vs = self.lookup(target)?;
                let mut out = Mask::zeros(n);
                for v in vs {
                    let m = match (v, method.as_str()) {
                        (Val::S(sc), "in") => {
                            let set = self.state_set(sc, from)?;
                            Mask::from_fn(n, |i| set[sc.st[i] as usize])
                        }
                        (Val::S(sc), "on") => {
                            let (a, b) = (self.state_set(sc, from)?, self.state_set(sc, to)?);
                            Mask::from_fn(n, |i| sc.ev.get(i) && a[sc.pre[i] as usize] && b[sc.st[i] as usize])
                        }
                        (Val::S(sc), "final") => {
                            let set = self.state_set(sc, from)?;
                            if set[sc.end as usize] { Mask::ones(n) } else { Mask::zeros(n) }
                        }
                        (Val::S(sc), "reached") => {
                            let set = self.state_set(sc, from)?;
                            if sc.st.iter().any(|&s| set[s as usize]) { Mask::ones(n) } else { Mask::zeros(n) }
                        }
                        (Val::C(c), "eq" | "ge") => {
                            let o: Option<&Vec<i32>> = match other {
                                Some(o) => match self.vars.get(o) {
                                    Some(Val::C(oc)) => Some(oc),
                                    _ => return Err(format!("{o} is not a count")),
                                },
                                None => None,
                            };
                            let kk = k.unwrap_or(0) as i32;
                            let ge = method == "ge";
                            Mask::from_fn(n, |i| {
                                let r = o.map(|o| o[i]).unwrap_or(kk);
                                if ge { c[i] >= r } else { c[i] == r }
                            })
                        }
                        (Val::C(c), "frame" | "since") => {
                            // A stack of the frames open before each byte: its opener is in M
                            // (frame), or a byte of M has been seen at its own level (since).
                            let m = self.mask(arg.as_ref().ok_or("frame/since needs a mask")?)?;
                            let mut out = Mask::zeros(n);
                            let mut stack: Vec<bool> = vec![];
                            let mut before = 0i32;
                            let first = self.seg.as_ref().map(|s| &s.first);
                            for i in 0..n {
                                if first.is_some_and(|f| f.get(i)) {
                                    stack.clear();
                                    before = 0
                                }
                                if stack.last() == Some(&true) {
                                    out.set(i)
                                }
                                let after = c[i];
                                if after > before {
                                    stack.push(method == "frame" && m.get(i));
                                } else if after < before {
                                    stack.truncate(after.max(0) as usize);
                                } else if method == "since" && m.get(i) {
                                    if let Some(t) = stack.last_mut() {
                                        *t = true
                                    }
                                }
                                before = after;
                            }
                            out
                        }
                        _ => return Err(format!("{target}.{method}: wrong kind of value")),
                    };
                    out = out.or(&m);
                }
                out
            }
            Expr::Call(f, args) => {
                let ea = |i: usize| -> R<Mask> {
                    match args.get(i) {
                        Some(Arg::E(e)) => self.mask(e),
                        _ => Err(format!("{f}: argument {i} must be a mask")),
                    }
                };
                let na = |i: usize, d: u64| -> R<usize> {
                    match args.get(i) {
                        Some(Arg::N(v)) => Ok(*v as usize),
                        None => Ok(d as usize),
                        _ => Err(format!("{f}: argument {i} must be a number")),
                    }
                };
                let num = |i: usize| -> R<Vec<u32>> {
                    match args.get(i) {
                        Some(Arg::E(Expr::Name(nm))) if nm == "position" => self.number(&NExpr::Position),
                        Some(Arg::E(Expr::Name(nm))) => self.number(&NExpr::Name(nm.clone())),
                        Some(Arg::N(k)) if *k <= u64::from(u32::MAX) => Ok(vec![*k as u32; n]),
                        _ => Err(format!("{f}: argument {i} must be a number's name or a constant below 2^32")),
                    }
                };
                match f.as_str() {
                    // A number's compares: `a >= b`, `a > b`, unsigned.
                    "at_least" | "above" => {
                        let (a, b) = (num(0)?, num(1)?);
                        let strict = f == "above";
                        Mask::from_fn(n, |i| if strict { a[i] > b[i] } else { a[i] >= b[i] })
                    }
                    "prev" => self.seg_prev(&ea(0)?, na(1, 1)?),
                    "next" => self.cut(self.seg_next(&ea(0)?, na(1, 1)?)),
                    "starts" => {
                        let a = ea(0)?;
                        a.andnot(&self.seg_prev(&a, 1))
                    }
                    "lasts" => {
                        let a = ea(0)?;
                        a.andnot(&self.seg_next(&a, 1))
                    }
                    "after" => {
                        let a = ea(0)?;
                        self.seg_prev(&a, 1).andnot(&a)
                    }
                    "span" => {
                        let (a, k) = (ea(0)?, na(1, 1)?);
                        let mut out = a.clone();
                        for j in 1..k {
                            out = out.or(&self.seg_prev(&a, j));
                        }
                        out
                    }
                    "toggle" => {
                        let a = ea(0)?;
                        match &self.seg {
                            None => a.toggle(),
                            Some(s) => {
                                let mut out = Mask::zeros(n);
                                let mut p = false;
                                for i in 0..n {
                                    if s.first.get(i) {
                                        p = false
                                    }
                                    p ^= a.get(i);
                                    if p {
                                        out.set(i)
                                    }
                                }
                                out
                            }
                        }
                    }
                    "fill" => {
                        let (s, mut e) = (ea(0)?, ea(1)?);
                        if let Some(sg) = &self.seg {
                            e = e.or(&sg.first);
                        }
                        Mask::fill(&s, &e)
                    }
                    "back_fill" => {
                        let (s, mut e) = (ea(0)?, ea(1)?);
                        if let Some(sg) = &self.seg {
                            e = e.or(&sg.last);
                        }
                        self.cut(Mask::back_fill(&s, &e))
                    }
                    // simdjson's escaped bytes; `after_odd_run` is the ones outside the run.
                    "after_odd_run" | "escaped" => {
                        let a = ea(0)?;
                        let all = f == "escaped";
                        match &self.seg {
                            None if all => a.escaped(),
                            None => a.after_odd_run(),
                            Some(s) => {
                                let mut out = Mask::zeros(n);
                                let mut run = 0;
                                for i in 0..n {
                                    if s.first.get(i) {
                                        run = 0
                                    }
                                    if run % 2 == 1 && (all || !a.get(i)) {
                                        out.set(i)
                                    }
                                    run = if a.get(i) { run + 1 } else { 0 };
                                }
                                out
                            }
                        }
                    }
                    "text" => {
                        let Some(Arg::S(t)) = args.first() else { return Err("text needs a string".into()) };
                        Mask::from_fn(n, |i| self.src[i..].starts_with(t))
                    }
                    "aligned" | "head" => {
                        let a = ea(0)?;
                        // head(a, C): the first C bytes of each run, C a count read before the run.
                        let by_count: Option<&Vec<i32>> = match args.get(1) {
                            Some(Arg::E(Expr::Name(c))) => match self.vars.get(c) {
                                Some(Val::C(v)) => Some(v),
                                _ => None,
                            },
                            _ => None,
                        };
                        let k = if by_count.is_some() { 0 } else { na(1, 1)? };
                        let mut lim = k;
                        let mut out = Mask::zeros(n);
                        let first = self.seg.as_ref().map(|s| &s.first);
                        let mut off = 0usize;
                        for i in 0..n {
                            if !a.get(i) {
                                continue;
                            }
                            if i == 0 || !a.get(i - 1) || first.is_some_and(|f| f.get(i)) {
                                off = 0;
                                if let Some(c) = by_count {
                                    lim = if i == 0 { 0 } else { c[i - 1].max(0) as usize };
                                }
                            } else {
                                off += 1
                            }
                            let hit = if f == "aligned" { off % k == 0 } else { off < lim };
                            if hit {
                                out.set(i)
                            }
                        }
                        out
                    }
                    "line_has" => {
                        let (a, nl) = (ea(0)?, ea(1)?);
                        let mut out = Mask::zeros(n);
                        let mut has = false;
                        for i in 0..n {
                            has |= a.get(i);
                            if nl.get(i) {
                                if has {
                                    out.set(i)
                                }
                                has = false
                            }
                        }
                        out
                    }
                    "at_end" => {
                        let a = ea(0)?;
                        if n > 0 && a.get(n - 1) { Mask::ones(n) } else { Mask::zeros(n) }
                    }
                    _ => return Err(format!("unknown operation {f}")),
                }
            }
        })
    }

    fn finish(&mut self) -> R<Vec<Token>> {
        let n = self.n;
        let mut kind_at: Vec<u32> = vec![0; n]; // 1 + index into kinds
        let mut kinds: Vec<String> = vec![];
        let mut throughs: Vec<Option<Mask>> = vec![];
        let mut lasts: Vec<Option<Mask>> = vec![];
        let mut opens: Vec<&[(String, Mask)]> = vec![];
        let mut overlap: Option<String> = None;
        for t in &self.toks {
            kinds.push(t.kind.clone());
            throughs.push(t.through.clone());
            lasts.push(t.last.clone());
            opens.push(&t.opens);
            let k = kinds.len() as u32;
            for i in t.start.ones_iter() {
                if kind_at[i] != 0 && overlap.is_none() {
                    overlap = Some(format!("tokens {} and {} both start at byte {i}", kinds[kind_at[i] as usize - 1], t.kind));
                }
                kind_at[i] = k;
            }
        }
        if let Some(o) = overlap {
            self.errors.push(o);
        }
        let mut toks = vec![];
        let mut covered = Mask::zeros(n);
        for i in 0..n {
            if kind_at[i] == 0 {
                continue;
            }
            let k = kind_at[i] as usize - 1;
            let mut end = i + 1;
            if let Some(t) = &throughs[k] {
                while end < n && t.get(end) && kind_at[end] == 0 {
                    end += 1
                }
            } else if let Some(l) = &lasts[k] {
                // Through the first bit of `last` at or after the start.
                let mut e = i;
                while e < n && !l.get(e) {
                    e += 1
                }
                end = (e + 1).min(n);
            }
            for j in i..end {
                covered.set(j)
            }
            // A region open at the file's end: its `open` kind's token (`Region::open`).
            let kind = opens[k].iter().find(|(_, m)| end == n && m.get(n - 1)).map_or(&kinds[k], |(o, _)| o).clone();
            toks.push(Token { kind, start: i, end, soft: None, mark: false, settle: None, lose: vec![], refuse: vec![], refuse_taken: false });
        }
        // A token that starts inside the one before (tier 2 refuses it too).
        if let Some(w) = toks.windows(2).find(|w| w[1].start < w[0].end) {
            self.errors.push(format!("token {} starts inside {} (byte {})", w[1].kind, w[0].kind, w[1].start));
        }
        let gap = self.cut(covered.or(&self.skip).not());
        if let Some(i) = gap.first() {
            self.errors.push(format!("byte {i} is in no token"));
        }
        // Each token test over its kind's tokens' bytes, before the keywords rename them.
        let passes = |t: &Token, test: &TokenTest, m: &Mask, least: u32| {
            let n = least as usize;
            match test {
                TokenTest::Count => (t.start..t.end).filter(|&i| m.get(i)).count() >= n,
                TokenTest::Run => t.end - t.start >= n && (t.start..t.start + n).all(|i| m.get(i)),
                TokenTest::All => t.end - t.start >= n && (t.start..t.end).all(|i| m.get(i)),
            }
        };
        let mut failed = Vec::new();
        for (why, kind, test, m, least) in &self.token_escapes {
            for t in toks.iter().filter(|t| &t.kind == kind) {
                if passes(t, test, m, *least) {
                    failed.push(format!("escape: {why} (byte {})", t.start));
                }
            }
        }
        self.errors.extend(failed);
        // The marks' token tests: each passing token a bit of its mark, at its first byte or
        // the byte after its last (`after`).
        let mut checked: Vec<(usize, usize)> = Vec::new();
        for (k, after, kind, test, m, least) in &self.mark_checks {
            for t in toks.iter().filter(|t| &t.kind == kind) {
                if passes(t, test, m, *least) {
                    checked.push((*k, if *after { t.end } else { t.start }));
                }
            }
        }
        // Each token's kind as its rule made it, before a keyword names it: a token mark's kind
        // holds at either, as the compiler's code keeps the rule's kind with the keyword's word.
        let lexed: Vec<String> = toks.iter().map(|t| t.kind.clone()).collect();
        for (kind, words, soft, required) in &self.keywords {
            for t in toks.iter_mut().filter(|t| &t.kind == kind) {
                let text = &self.src[t.start..t.end];
                if let Some((w, alias)) = words.iter().find(|(w, _)| w == text) {
                    t.kind = alias.clone().unwrap_or_else(|| String::from_utf8_lossy(w).into_owned());
                } else if let Some((w, alias)) = soft.iter().find(|(w, _)| w == text) {
                    t.soft = Some(alias.clone().unwrap_or_else(|| String::from_utf8_lossy(w).into_owned()));
                } else if *required {
                    self.errors.push(format!("{kind} {:?} is no keyword (byte {})", String::from_utf8_lossy(text), t.start));
                }
            }
        }
        for (kind, g) in &self.checks {
            for t in toks.iter().filter(|t| &t.kind == kind) {
                let text = &self.src[t.start..t.end];
                if !byte_ends(g, text, 0, &self.byte_classes)?.contains(&text.len()) {
                    self.errors.push(format!("{kind} {:?} fails its check (byte {})", String::from_utf8_lossy(text), t.start));
                }
            }
        }
        if self.marks.is_empty() {
            return Ok(toks);
        }
        // A trial read (`E reads R`) reads a grammar rule from a token: tier 2's, which the marks here, read before the
        // tree, can not answer. The reference refuses such a grammar's files.
        let trial = |s: &[Vec<TokenElem>]| s.iter().flatten().any(|x| matches!(x, TokenElem::Reads(_)));
        if self.token_marks.values().any(|(_, s)| trial(s)) || self.next.values().flatten().any(|(_, s)| trial(s)) {
            self.errors.push("a trial read (`reads R`): tier 2's, read of a rule the reference's marks do not read".into());
            return Ok(toks);
        }
        // A kept mark (`E keeps M`) holds where a mark was taken, which the tree decides: tier 2's too.
        let keeps = |s: &[Vec<TokenElem>]| s.iter().flatten().any(|x| matches!(x, TokenElem::Keeps(_)));
        if self.token_marks.values().any(|(_, s)| keeps(s)) || self.next.values().flatten().any(|(_, s)| keeps(s)) {
            self.errors.push("a kept mark (`keeps M`): tier 2's, held where the tree takes its keeper".into());
            return Ok(toks);
        }
        // Each mark before the first grammar token (not an extra) at or after each of its bits.
        let extra = self.tree.as_ref().map_or(&[][..], |t| &t.extra[..]);
        let grammar: Vec<usize> = (0..toks.len()).filter(|&i| !extra.contains(&toks[i].kind)).collect();
        let mut before: Vec<Vec<bool>> = vec![vec![false; self.marks.len()]; toks.len()];
        // Each mark's least bit before each token, and after the last (a settling mark's place).
        let mut least: Vec<Vec<usize>> = vec![vec![usize::MAX; self.marks.len()]; toks.len()];
        let mut least_end = vec![self.n; self.marks.len()];
        // A token mark: at each grammar token that begins its run, after its token before.
        // A choice at a token: its kind (or the rule's, a keyword's token: `lexed`), or its text
        // as a word (its kind's spelling, a keyword's, or its soft word). `~`: none of its
        // choices, and never the file's end.
        // A soft keyword's word is its text (its `soft` its kind, an alias where it has one).
        let src = &self.src[..];
        let one = |i: usize, c: &TokenElem| match c {
            TokenElem::Kind(k) => &toks[i].kind == k || &lexed[i] == k,
            TokenElem::Word(w) => toks[i].kind.as_bytes() == w.as_slice() || toks[i].soft.is_some() && &src[toks[i].start..toks[i].end] == w.as_slice(),
            TokenElem::Not(_) | TokenElem::End | TokenElem::Many(..) | TokenElem::Without(_) | TokenElem::With(_) | TokenElem::Starting(_) | TokenElem::Reads(_) | TokenElem::Keeps(_) => false,
        };
        // Each mark's bit at each grammar token, as its record holds it (`TokenElem::Without`):
        // its mask's bits (and its tests') lifted to the next grammar token, its `unless after`
        // applied; no `before`.
        let mut coded: Vec<Vec<bool>> = vec![vec![false; self.marks.len()]; toks.len()];
        for (k, (_, m, _)) in self.marks.iter().enumerate() {
            let unless: Vec<&Vec<u8>> = self.unless.get(&k).map_or(vec![], |ws| ws.iter().collect());
            for i in m.ones_iter().chain(checked.iter().filter(|c| c.0 == k).map(|c| c.1)) {
                let g = grammar.partition_point(|&t| toks[t].start < i);
                if g > 0 && unless.iter().any(|w| toks[grammar[g - 1]].kind.as_bytes() == w.as_slice() || toks[grammar[g - 1]].soft.is_some() && &src[toks[grammar[g - 1]].start..toks[grammar[g - 1]].end] == w.as_slice()) {
                    continue;
                }
                if let Some(&t) = grammar.get(g) {
                    coded[t][k] = true;
                }
            }
        }
        let names: Vec<&String> = self.marks.iter().map(|(kind, _, _)| kind).collect();
        let without = |t: usize, e: &[TokenElem]| e.iter().all(|c| match c {
            TokenElem::Without(m) => !names.iter().position(|n| *n == m).is_some_and(|k| coded[t][k]),
            TokenElem::With(m) => names.iter().position(|n| *n == m).is_some_and(|k| coded[t][k]),
            TokenElem::Starting(b) => b.contains(&self.src[toks[t].start]),
            _ => true,
        });
        let is = |t: Option<usize>, e: &[TokenElem]| match (e, t) {
            // A run's `~` with marks (`(~(C) without M)*`): none of the choices, each mark's question.
            ([TokenElem::Not(inner), marks @ ..], Some(t)) => !inner.iter().any(|c| one(t, c)) && without(t, marks),
            ([TokenElem::Not(_), ..], None) => false,
            (_, None) => e.contains(&TokenElem::End),
            (_, Some(t)) => e.iter().any(|c| one(t, c)) && without(t, e),
        };
        // A run of elements from the grammar token `g` on: each at the next grammar token, a run
        // (`Many`) any number of its choices and the elements after it from any of them on.
        let gn = grammar.len();
        let at_g = |g: usize, e: &[TokenElem]| is(grammar.get(g).copied(), e);
        let follows = |g: usize, seq: &[Vec<TokenElem>]| seq_holds(g, seq, gn, &at_g);
        for (&k, (pre, seq)) in &self.token_marks {
            for g in 0..grammar.len() {
                let run = follows(g, seq);
                // `after ~E`: none of `E`'s before, or no token before (the file's first).
                let after = pre.is_empty() || (g > 0 && is(Some(grammar[g - 1]), pre)) || (g == 0 && matches!(pre.as_slice(), [TokenElem::Not(_)]));
                // Its other `before`s: any one of them holds it too (decision 0633); `unless
                // before`: none where one of its runs follows.
                let nexts = self.next.get(&k).map_or(&[][..], |n| n.as_slice());
                let other = nexts.iter().any(|(u, s)| !u && follows(g, s));
                let kept = !nexts.iter().any(|(u, s)| *u && follows(g, s));
                if (run && after || other) && kept {
                    before[grammar[g]][k] = true;
                    least[grammar[g]][k] = toks[grammar[g]].start;
                }
            }
        }
        let mut escapes = Vec::new();
        for (k, (_, m, _)) in self.marks.iter().enumerate() {
            let unless: Vec<TokenElem> = self.unless.get(&k).map_or(vec![], |ws| ws.iter().cloned().map(TokenElem::Word).collect());
            let bits: Vec<usize> = m.ones_iter().chain(checked.iter().filter(|c| c.0 == k).map(|c| c.1)).collect();
            for i in bits {
                let g = grammar.partition_point(|&t| toks[t].start < i);
                // `unless after`: none where the grammar token before is one of its words.
                if g > 0 && !unless.is_empty() && is(Some(grammar[g - 1]), &unless) {
                    continue;
                }
                match grammar.get(g) {
                    // `before`, `unless before`: the tokens from the one after.
                    Some(_) if self.next.get(&k).is_some_and(|n| !nexts_hold(n, &|seq| follows(g, seq))) => {}
                    Some(&t) => {
                        before[t][k] = true;
                        least[t][k] = least[t][k].min(i);
                    }
                    // `else escape`: no grammar token at or after the bit.
                    None => {
                        least_end[k] = least_end[k].min(i);
                        if let Some(why) = self.unplaced.get(&k) {
                            escapes.push(format!("escape: {why} (byte {i})"));
                        }
                    }
                }
            }
        }
        self.errors.extend(escapes);
        // The `drops` and `loses` questions (`GapPattern`, decision 0451), at each grammar
        // token: over the records as the lexer wrote them, extras included. An extra's marks are
        // those of its own gap, from the byte after the start of the record before to its start
        // (`Records::extra`); a grammar token's, as its record holds them (`coded`).
        let is_extra = |i: usize| extra.contains(&toks[i].kind);
        let raw_bit = |i: usize, k: usize| {
            if is_extra(i) {
                let from = if i == 0 { 0 } else { toks[i - 1].start + 1 };
                (from..=toks[i].start.min(self.n.saturating_sub(1))).any(|b| b < self.n && self.marks[k].1.get(b))
            } else {
                coded[i][k]
            }
        };
        let raw_is = |i: Option<usize>, e: &[TokenElem]| match (e, i) {
            // `~E` before the first record holds, as a token mark's `after ~E`.
            ([TokenElem::Not(_)], None) => true,
            ([TokenElem::Not(inner)], Some(i)) => !inner.iter().any(|c| one(i, c)),
            (_, None) => false,
            (_, Some(i)) => {
                let chosen = !e.iter().any(|c| matches!(c, TokenElem::Kind(_) | TokenElem::Word(_)));
                (chosen || e.iter().any(|c| one(i, c)))
                    && e.iter().all(|c| match c {
                        TokenElem::With(m) => names.iter().position(|n| n == &m).is_some_and(|k| raw_bit(i, k)),
                        TokenElem::Without(m) => !names.iter().position(|n| n == &m).is_some_and(|k| raw_bit(i, k)),
                        TokenElem::Starting(b) => b.contains(&self.src[toks[i].start]),
                        _ => true,
                    })
            }
        };
        let pattern_holds = |p: &crate::syntax::GapPattern, t: usize| {
            let a = p.after.len();
            // `since`: from the grammar token before (none: before the file's first), each
            // before the token.
            let g = (0..t).rev().find(|&i| !is_extra(i)).map_or(0, |g| g + 1);
            let after = |j: usize, e: &[TokenElem]| if p.since { (g + j).checked_sub(1).map_or(true, |i| i < t) && raw_is((g + j).checked_sub(1), e) } else { raw_is((t + j).checked_sub(a), e) };
            p.after.iter().enumerate().all(|(j, e)| after(j, e)) && p.before.iter().enumerate().all(|(j, e)| raw_is(Some(t + j).filter(|&i| i < toks.len()), e))
        };
        // None of the `unless` entries, and one of the others.
        let asks = |ps: &[crate::syntax::GapPattern], t: usize| !ps.is_empty() && !ps.iter().any(|p| p.unless && pattern_holds(p, t)) && ps.iter().any(|p| !p.unless && pattern_holds(p, t));
        let drop_at: Vec<Vec<bool>> = (0..toks.len()).map(|t| (0..self.marks.len()).map(|k| !is_extra(t) && self.settles.get(&k).is_some_and(|d| asks(d, t))).collect()).collect();
        let lose_at: Vec<Vec<bool>> = (0..toks.len()).map(|t| (0..self.marks.len()).map(|k| !is_extra(t) && self.loses.get(&k).is_some_and(|l| asks(l, t))).collect()).collect();
        let refuse_taken_at: Vec<Vec<bool>> = (0..=toks.len()).map(|t| (0..self.marks.len()).map(|k| (t == toks.len() || !is_extra(t)) && self.refuses_taken.get(&k).is_some_and(|r| asks(r, t))).collect()).collect();
        let refuse_at: Vec<Vec<bool>> = (0..=toks.len()).map(|t| (0..self.marks.len()).map(|k| (t == toks.len() || !is_extra(t)) && self.refuses.get(&k).is_some_and(|l| asks(l, t))).collect()).collect();
        let settle = |k: usize, bit: usize, at: Option<usize>| self.settles.get(&k).map(|_| (bit, at.is_some_and(|t| drop_at[t][k])));
        let n_toks = toks.len();
        let mut out = Vec::with_capacity(toks.len());
        for (t, mut tok) in toks.into_iter().enumerate() {
            for (k, (kind, _, _)) in self.marks.iter().enumerate() {
                if before[t][k] {
                    let refuse_taken = refuse_taken_at[t][k];
                    out.push(Token { kind: kind.clone(), start: tok.start, end: tok.start, soft: None, mark: true, settle: settle(k, least[t][k].min(tok.start), Some(t)), lose: vec![], refuse: vec![], refuse_taken });
                }
                if lose_at[t][k] {
                    tok.lose.push(kind.clone());
                }
                if refuse_at[t][k] {
                    tok.refuse.push(kind.clone());
                }
            }
            out.push(tok);
        }
        // A bit after the last grammar token's start puts no mark; `, end` puts one at the end.
        for (k, (kind, _, end)) in self.marks.iter().enumerate() {
            if *end {
                // The marks asked at the end that refuse there, on each mark put at the end.
                let refuse = self.marks.iter().enumerate().filter(|&(j, _)| refuse_at[n_toks][j]).map(|(_, m)| m.0.clone()).collect();
                out.push(Token { kind: kind.clone(), start: self.n, end: self.n, soft: None, mark: true, settle: settle(k, least_end[k], None), lose: vec![], refuse, refuse_taken: refuse_taken_at[n_toks][k] });
            }
        }
        Ok(out)
    }
}

/// Whether `seq` holds from grammar token `g` on (of `n`): each element at the next token, a
/// run (`TokenElem::Many`) any number of its choices, then the elements after it from any of
/// them on. `at(g, e)`: element `e` at token `g` (`g == n`: past the last).
fn seq_holds(g: usize, seq: &[Vec<TokenElem>], n: usize, at: &dyn Fn(usize, &[TokenElem]) -> bool) -> bool {
    let Some((e, rest)) = seq.split_first() else { return true };
    if let [TokenElem::Many(set, nests, ending)] = e.as_slice() {
        // The depths it counts (`Nest`): the rest only where each is 0; a closer at 0 ends it.
        let mut depth = vec![0u32; nests.len()];
        let mut q = g;
        loop {
            // `ending`: its last token (the one before it, where it took none) one of them.
            let ends = ending.is_empty() || (q > 0 && at(q - 1, ending));
            if depth.iter().all(|&d| d == 0) && ends && seq_holds(q, rest, n, at) {
                return true;
            }
            // Inside a depth it takes whole (`Nest::whole`), any token.
            let inside = depth.iter().zip(nests).any(|(&d, nest)| nest.whole && d > 0);
            if q >= n || !inside && !at(q, set) {
                return false;
            }
            for (d, nest) in depth.iter_mut().zip(nests) {
                if at(q, &nest.close) {
                    if *d == 0 {
                        return false;
                    }
                    *d -= 1;
                } else if at(q, &nest.open) {
                    *d += 1;
                }
            }
            q += 1;
        }
    }
    at(g.min(n), e) && (g >= n || seq_holds(g + 1, rest, n, at))
}

/// Whether a mark's `before`s and `unless before`s hold (`Stmt::Mark`'s `next`): none of the
/// `unless` ones, and one of the others where it has any.
fn nexts_hold(next: &[(bool, Vec<Vec<TokenElem>>)], holds: &dyn Fn(&[Vec<TokenElem>]) -> bool) -> bool {
    let (unless, before): (Vec<_>, Vec<_>) = next.iter().partition(|(u, _)| *u);
    !unless.iter().any(|(_, s)| holds(s)) && (before.is_empty() || before.iter().any(|(_, s)| holds(s)))
}

/// One UTF-8 character: its code point and length. An invalid sequence is one byte, U+FFFD.
fn decode(b: &[u8]) -> (u32, usize) {
    let c = b[0];
    let (len, init) = match c {
        0x00..=0x7f => return (c as u32, 1),
        0xc0..=0xdf => (2, (c & 0x1f) as u32),
        0xe0..=0xef => (3, (c & 0x0f) as u32),
        0xf0..=0xf7 => (4, (c & 0x07) as u32),
        _ => return (0xfffd, 1),
    };
    if b.len() < len || !b[1..len].iter().all(|&x| x & 0xc0 == 0x80) {
        return (0xfffd, 1);
    }
    (b[1..len].iter().fold(init, |a, &x| (a << 6) | (x & 0x3f) as u32), len)
}

/// Where a `check` grammar may end over `text` from byte `at`: every way, so no order matters.
/// Its names are byte classes; its literals, bytes.
fn byte_ends(g: &Gram, text: &[u8], at: usize, classes: &HashMap<String, Vec<(u32, u32)>>) -> R<Vec<usize>> {
    let union = |a: &mut Vec<usize>, b: Vec<usize>| {
        for x in b {
            if !a.contains(&x) {
                a.push(x);
            }
        }
    };
    Ok(match g {
        Gram::Lit(s) => text[at..].starts_with(s.as_bytes()).then_some(at + s.len()).into_iter().collect(),
        Gram::Sym(name) => {
            let ranges = classes.get(name).ok_or(format!("check: `{name}` is no class"))?;
            match text.get(at) {
                Some(&b) if ranges.iter().any(|&(lo, hi)| lo <= b as u32 && b as u32 <= hi) => vec![at + 1],
                _ => vec![],
            }
        }
        Gram::Seq(items) => {
            let mut here = vec![at];
            for item in items {
                let mut next = vec![];
                for p in here {
                    union(&mut next, byte_ends(item, text, p, classes)?);
                }
                here = next;
            }
            here
        }
        Gram::Alt(alts) => {
            let mut out = vec![];
            for a in alts {
                union(&mut out, byte_ends(a, text, at, classes)?);
            }
            out
        }
        Gram::Opt(a) => {
            let mut out = vec![at];
            union(&mut out, byte_ends(a, text, at, classes)?);
            out
        }
        Gram::Star(a) | Gram::Plus(a) => {
            let mut out = if matches!(g, Gram::Star(_)) { vec![at] } else { vec![] };
            let mut frontier = byte_ends(a, text, at, classes)?;
            while let Some(p) = frontier.pop() {
                if out.contains(&p) {
                    continue;
                }
                out.push(p);
                frontier.extend(byte_ends(a, text, p, classes)?.into_iter().filter(|&q| q > p));
            }
            out
        }
        Gram::Field(..) | Gram::Retag(..) | Gram::Inner { .. } | Gram::Merge(..) | Gram::Wrap { .. } | Gram::Relabel { .. } | Gram::Fold { .. } | Gram::Reread { .. } | Gram::Balanced { .. } | Gram::Any(_) | Gram::As(..) | Gram::Flag { .. } | Gram::Unless { .. } | Gram::Leaf { .. } => return Err("check: a tree's notation in a byte grammar".into()),
    })
}

#[cfg(test)]
mod run_tests {
    use super::*;

    /// A run that counts depths (Q339), as `type_args_end` does: the rest only where `<` and `(`
    /// are closed, and a closer at depth 0 ends the run.
    #[test]
    fn a_run_counts_its_depths() {
        use crate::syntax::Nest;
        let w = |s: &str| TokenElem::Word(s.as_bytes().to_vec());
        let set = vec![TokenElem::Kind("name".into()), w("<"), w(">"), w("("), w(")"), w(",")];
        let nests = vec![Nest { open: vec![w("<")], close: vec![w(">")], whole: false }, Nest { open: vec![w("(")], close: vec![w(")")], whole: false }];
        let seq = vec![vec![w("<")], vec![TokenElem::Many(set.clone(), nests, vec![])], vec![w(">")], vec![w("(")]];
        let flat = vec![vec![w("<")], vec![TokenElem::Many(set, vec![], vec![])], vec![w(">")], vec![w("(")]];
        let holds = |seq: &[Vec<TokenElem>], text: &str| {
            let toks: Vec<&str> = text.split(' ').collect();
            let at = |i: usize, e: &[TokenElem]| {
                let t = toks.get(i).copied().unwrap_or("");
                e.iter().any(|c| match c {
                    TokenElem::Word(x) => x.as_slice() == t.as_bytes(),
                    TokenElem::Kind(_) => !t.is_empty() && t.chars().all(|c| c.is_ascii_lowercase()),
                    _ => false,
                })
            };
            seq_holds(0, seq, toks.len(), &at)
        };
        for (text, want, flat_want) in [
            ("< a > (", true, true),
            ("< a < b > , c > (", true, true),
            // The first `>` closes: what follows it is no `(`.
            ("< a > c > (", false, true),
            ("< a ) > (", false, true),
            ("< ( a > b ) > (", false, true),
        ] {
            assert_eq!(holds(&seq, text), want, "{text}");
            assert_eq!(holds(&flat, text), flat_want, "{text}, no depths");
        }
        // A depth it takes whole (decision 0633): names and parentheses at depth 0, any token
        // inside them, then `=`.
        let paren = Nest { open: vec![w("(")], close: vec![w(")")], whole: true };
        let whole = vec![vec![TokenElem::Kind("name".into())], vec![TokenElem::Many(vec![TokenElem::Kind("name".into()), w("("), w(")")], vec![paren], vec![])], vec![w("=")]];
        for (text, want) in [("a ( b < c ) =", true), ("a ( ( < ) ) d =", true), ("a < b =", false), ("a ( b =", false), ("a ) =", false)] {
            assert_eq!(holds(&whole, text), want, "{text}, whole");
        }
    }
}

#[cfg(test)]
mod rounds_tests {
    use super::*;

    /// Strings `"…"` with `\` escapes and `//` comments, each hiding the other's openers: the
    /// first opener wins. One carry: the comments' bytes, which hide quotes.
    const LEXER: &str = r#"
lexer t
class quote = '"'
class backslash = '\\'
class slash = '/'
class lf = '\n'
mask q0 = quote & ~escaped(backslash)
rounds until settled {
  carry hidden = empty
  mask q = q0 & ~hidden
  mask s = toggle(q)
  # The second slash of a `//` whose first is in no string.
  mask open = slash & prev(slash & ~s)
  mask line = fill(open, lf)
  next hidden = line
}
mask comment = line | (slash & next(open))
"#;

    /// The engine's way: a byte at a time, the first opener winning. The string's bytes (its
    /// opening quote to its last byte before the closing one) and the comment's (`//` to the
    /// line's end).
    fn oracle(src: &[u8]) -> (Vec<bool>, Vec<bool>) {
        // A quote after an odd run of backslashes is escaped: inside a string, as the engine's
        // skip of two; in code, where the engine refuses a backslash, as the lexer's mask.
        let mut esc = vec![false; src.len()];
        let mut run = 0;
        for (i, &b) in src.iter().enumerate() {
            esc[i] = run % 2 == 1;
            run = if b == b'\\' { run + 1 } else { 0 };
        }
        let (mut s, mut c) = (vec![false; src.len()], vec![false; src.len()]);
        let mut i = 0;
        while i < src.len() {
            if src[i] == b'"' && !esc[i] {
                s[i] = true;
                i += 1;
                while i < src.len() && !(src[i] == b'"' && !esc[i]) {
                    s[i] = true;
                    i += 1;
                }
                i += 1;
            } else if src[i] == b'/' && src.get(i + 1) == Some(&b'/') {
                while i < src.len() && src[i] != b'\n' {
                    c[i] = true;
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        (s, c)
    }

    #[test]
    fn the_fixed_point_is_the_first_opener_winning() {
        let prog = crate::syntax::parse(LEXER).expect("parses");
        let tables = HashMap::new();
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut most = 0;
        for len in (0..300).step_by(3) {
            let src: Vec<u8> = (0..len)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    b"\"//\\\na "[(seed % 7) as usize]
                })
                .collect();
            let out = Ev::run(&prog, &src, &tables).unwrap_or_else(|e| panic!("{e}"));
            let mask = |n: &str| match out.vars.get(n) {
                Some(Val::M(m)) => (0..src.len()).map(|i| m.get(i)).collect::<Vec<bool>>(),
                _ => panic!("{n}"),
            };
            let (s, c) = oracle(&src);
            assert_eq!((mask("s"), mask("comment")), (s, c), "{:?}", String::from_utf8_lossy(&src));
            most = most.max(out.rounds.iter().map(|r| r.1).max().unwrap_or(0));
        }
        assert!(most > 2, "the inputs interleave: some take more than one round and a confirming one");
    }

    #[test]
    fn a_body_that_reads_a_carry_at_its_own_byte_is_refused() {
        let loose = LEXER.replace("next hidden = line", "next hidden = line | q");
        let prog = crate::syntax::parse(&loose).expect("parses");
        let e = Ev::run(&prog, b"\"a\"", &HashMap::new()).err().expect("refused");
        assert!(e.contains("no `prev` on the way"), "{e}");
        let ahead = LEXER.replace("mask line = fill(open, lf)", "mask line = fill(open, lf) | next(s)");
        let prog = crate::syntax::parse(&ahead).expect("parses");
        let e = Ev::run(&prog, b"\"a\"", &HashMap::new()).err().expect("refused");
        assert!(e.contains("`next` of a value a carry reaches"), "{e}");
    }

    /// `munch`'s masks give the tokens a sequential longest match gives, and a chain longer than
    /// the bound is an error, never a wrong split.
    #[test]
    fn munch_is_the_longest_match_left_to_right() {
        const OPS: &[&str] = &["<<=", ">>=", "...", "->", "<<", ">>", "<=", ">=", "--", "++", "-=", "<", ">", "=", "-", "+", "."];
        let lits: String = OPS.iter().map(|o| format!(" \"{o}\"")).collect();
        let text = format!("lexer m\nclass opc = '<' '>' '=' '-' '+' '.'\nclass sp = ' '\nmunch op over opc {{{lits} }}\nskip sp\n");
        let prog = crate::syntax::parse(&text).expect("parses");
        let tables = HashMap::new();
        let longest = |src: &[u8]| {
            let mut out = Vec::new();
            let mut i = 0;
            while i < src.len() {
                if src[i] == b' ' {
                    i += 1;
                    continue;
                }
                let l = OPS.iter().filter(|o| src[i..].starts_with(o.as_bytes())).map(|o| o.len()).max().expect("an operator");
                out.push((i, i + l));
                i += l;
            }
            out
        };
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let (mut chains, mut read) = (0, 0);
        for len in 0..400 {
            let src: Vec<u8> = (0..len % 24)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    b"<>=-+. "[(seed % 7) as usize]
                })
                .collect();
            let out = Ev::run(&prog, &src, &tables).unwrap_or_else(|e| panic!("{e}"));
            if out.errors.iter().any(|e| e.contains("chain of operators")) {
                chains += 1;
                continue;
            }
            assert!(out.errors.is_empty(), "{:?}: {:?}", String::from_utf8_lossy(&src), out.errors);
            let got: Vec<(usize, usize)> = out.tokens.iter().map(|t| (t.start, t.end)).collect();
            assert_eq!(got, longest(&src), "{:?}", String::from_utf8_lossy(&src));
            read += 1;
        }
        assert!(read > 200 && chains > 0, "{read} read, {chains} chains refused");
    }
}
