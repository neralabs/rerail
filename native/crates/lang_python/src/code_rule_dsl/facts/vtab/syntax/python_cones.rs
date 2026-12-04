//! Python's cone executors (decision 0765, `facts::vtab::syntax::cones`): Rust that makes a cone of python/scopes in
//! place of its rules, registered at load (`boot`). The rules stay the cone's definition and this Rust's oracle
//! (`tests::reference_tests`: the rules' rows and the executor's are equal).

use super::cones::{ExecCall, Executor};
use super::forms::{FormRows, KindSet, local_in};
use crate::code_rule_dsl::facts::core::NONE;
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::sync::Arc;

/// Python's executors.
pub const EXECUTORS: &[&dyn Executor] = &[&Look];

/// `python.look`: python/scopes' `look(n, x, s)` (LEGB: the scope reference `n` to `x` lands on), with `walk`,
/// `bound_in`, `scope_up`, the class-body cases (`cls_read`, `cls_early`, `cls_late`), the global ones (`gbind`,
/// `gbefore`), `otgt`, `ibind` and `lscope`, made from the bindings (`defn`, `asg`, `param`, `rotgt`, `ribind`,
/// `home`, `decl`, `rasg`, `rdefn`, `tgt`, `tscope`), the names (`nameref`, `tp_ref`) and their starts (`wstart`,
/// string annotations' included) as rows, and the tape's kinds, texts and nesting. Its cone's key is pinned
/// (`LOOK_KEY`): a change of those rules runs them, until the key and this Rust follow it.
pub struct Look;

/// The key of `look`'s cone (`program_image::cones::Graph::key`) with `wstart` read as rows: its twelve relations'
/// rules, as python/scopes has them.
pub const LOOK_KEY: [u8; 32] = [
    0x7b, 0x16, 0x7c, 0x24, 0x1c, 0x93, 0xe8, 0x1b, 0xd2, 0x98, 0x46, 0x40, 0xcb, 0x36, 0x31, 0x6e, 0xa7, 0xd4, 0x3a, 0xe0, 0xd3, 0xda, 0xbb, 0x51, 0xd9, 0x9c, 0x6e, 0xeb,
    0x36, 0x9f, 0x22, 0xc4,
];

const READS: &[&str] = &["wstart", "nameref", "tp_ref", "defn", "asg", "param", "rotgt", "ribind", "home", "decl", "rasg", "rdefn", "tgt", "tscope"];

/// scopes' `scope`, `comp_scope` (`lscope` is both), and `lfscope` (`fscope` and `comp_scope`: no class).
const SCOPE: &[&str] = &["module", "function_definition", "class_definition", "lambda"];
const COMP: &[&str] = &["list_comprehension", "set_comprehension", "dictionary_comprehension", "generator_expression"];
const LFSCOPE: &[&str] = &["module", "function_definition", "lambda", "list_comprehension", "set_comprehension", "dictionary_comprehension", "generator_expression"];

type Src = Arc<dyn crate::code_rule_dsl::facts::vtab::Source>;

fn rows<const W: usize>(r: &Src) -> Vec<[i64; W]> {
    (0..r.len()).map(|i| std::array::from_fn(|c| r.value(i, c))).collect()
}

/// A node cell's place on the batch's tapes: its document and local id, kinds, nesting and texts asked of it.
struct Tape<'b> {
    call: &'b ExecCall<'b>,
    memo: u32,
    class: KindSet<'static>,
    module: KindSet<'static>,
    ident: KindSet<'static>,
    lscope: KindSet<'static>,
    lfscope: KindSet<'static>,
    /// Each scope asked of (`scope`): whether it is a class, and its `scope_up`. A walk steps the same few scopes for
    /// every name read in them: each is placed on the tape once.
    scopes: FxHashMap<i64, (bool, Option<i64>)>,
    /// Cells placed (`at`): the profile's count.
    asks: u64,
}

const LSCOPE: &[&str] = &[
    "module",
    "function_definition",
    "class_definition",
    "lambda",
    "list_comprehension",
    "set_comprehension",
    "dictionary_comprehension",
    "generator_expression",
];

impl<'b> Tape<'b> {
    fn new(call: &'b ExecCall<'b>) -> Tape<'b> {
        Tape {
            call,
            memo: 0,
            class: KindSet::new(&["class_definition"]),
            module: KindSet::new(&["module"]),
            ident: KindSet::new(&["identifier"]),
            lscope: KindSet::new(LSCOPE),
            lfscope: KindSet::new(LFSCOPE),
            scopes: FxHashMap::default(),
            asks: 0,
        }
    }
    /// Cell `n`'s document and local id.
    fn at(&mut self, n: i64) -> Option<(usize, u32)> {
        self.asks += 1;
        let batch = self.call.batch();
        let (d, _) = batch.cell_at(n, &mut self.memo)?;
        let mut hint = NONE;
        let mut memo = self.memo;
        let l = local_in(batch, &batch.docs[d], n, &mut memo, &mut hint)?;
        Some((d, l))
    }
    fn kind(&mut self, n: i64) -> Option<u32> {
        let (d, l) = self.at(n)?;
        let p = &self.call.batch().docs[d];
        Some(p.f().kind(p.node(l)))
    }
    fn is(&mut self, n: i64, which: fn(&mut Self) -> &mut KindSet<'static>) -> bool {
        self.kind(n).is_some_and(|k| which(self).has(k))
    }
    fn text(&mut self, n: i64) -> Option<String> {
        let (d, l) = self.at(n)?;
        let p = &self.call.batch().docs[d];
        Some(p.f().text(p.node(l)).to_owned())
    }
    /// `within(n, b)`: n lies strictly inside b's subtree.
    fn within(&mut self, n: i64, b: i64) -> bool {
        let (Some((dn, ln)), Some((db, lb))) = (self.at(n), self.at(b)) else { return false };
        if dn != db {
            return false;
        }
        let p = &self.call.batch().docs[dn];
        let (x, y) = (p.node(lb), p.node(ln));
        y > x && y < p.f().subtree_end(x)
    }
    /// Scope `s`: whether it is a class, and its `scope_up`.
    fn scope(&mut self, s: i64) -> (bool, Option<i64>) {
        if let Some(&known) = self.scopes.get(&s) {
            return known;
        }
        let known = (self.is(s, |t| &mut t.class), self.scope_up(s));
        self.scopes.insert(s, known);
        known
    }
    /// `scope_up(s, p)`: s of an `lscope` kind, p its nearest strict ancestor of an `lfscope` kind.
    fn scope_up(&mut self, s: i64) -> Option<i64> {
        if !self.is(s, |t| &mut t.lscope) {
            return None;
        }
        // Its parents climbed to the first of an `lfscope` kind: a scope's depth, never its document's size.
        let (d, l) = self.at(s)?;
        let p = &self.call.batch().docs[d];
        let f = p.f();
        let mut up = p.parent(l as usize);
        while up != NONE && !self.lfscope.has(f.kind(p.node(up))) {
            up = p.parent(up as usize);
        }
        (up != NONE).then(|| p.global(up))
    }
}

impl Executor for Look {
    fn name(&self) -> &'static str {
        "python.look"
    }
    fn version(&self) -> u32 {
        1
    }
    fn key(&self) -> [u8; 32] {
        LOOK_KEY
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        &[("look", &["node", "sym", "node"])]
    }
    fn reads(&self) -> &'static [&'static str] {
        READS
    }
    fn tape(&self) -> &'static [&'static str] {
        &["kind"]
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        let read = |n: &str| call.read(n).cloned();
        let mut tape = Tape::new(call);
        // Each phase's span (the profile's work.tsv), one open at a time.
        let mut span = None;
        let mut phase = |name: &'static str| {
            span = None;
            span = Some(crate::code_rule_dsl::logic::profile::span(|| format!("python.look: {name}")));
        };
        phase("names and starts read");
        // nameref(n, x), wstart(n, s), tp_ref(n, x).
        let mut names: FxHashMap<i64, Vec<i64>> = FxHashMap::default();
        for [n, x] in rows::<2>(&read("nameref")?) {
            names.entry(n).or_default().push(x);
        }
        let mut starts: Vec<[i64; 2]> = rows::<2>(&read("wstart")?);
        starts.sort_unstable();
        starts.dedup();
        let tp_ref: FxHashSet<[i64; 2]> = rows::<2>(&read("tp_ref")?).into_iter().collect();
        phase("bindings read");
        // The bindings by (scope, name): defn's definitions, asg's assignments; param's, otgt's and ibind's pairs.
        let mut defn: FxHashMap<[i64; 2], Vec<i64>> = FxHashMap::default();
        for [s, x, f] in rows::<3>(&read("defn")?) {
            defn.entry([s, x]).or_default().push(f);
        }
        let mut asg: FxHashMap<[i64; 2], Vec<i64>> = FxHashMap::default();
        for [s, x, _, a] in rows::<4>(&read("asg")?) {
            asg.entry([s, x]).or_default().push(a);
        }
        let param: FxHashSet<[i64; 2]> = rows::<3>(&read("param")?).into_iter().map(|[f, x, _]| [f, x]).collect();
        let mut home: FxHashMap<[i64; 2], Vec<i64>> = FxHashMap::default();
        for [s, x, t] in rows::<3>(&read("home")?) {
            home.entry([s, x]).or_default().push(t);
        }
        let moved = |pairs: Vec<[i64; 2]>| -> FxHashSet<[i64; 2]> {
            pairs.into_iter().flat_map(|[s, x]| home.get(&[s, x]).into_iter().flatten().map(move |&t| [t, x])).collect()
        };
        // otgt(t, x) :- rotgt(s, x), home(s, x, t). ibind(t, x, _) :- ribind(s, x, _), home(s, x, t).
        let otgt = moved(rows::<2>(&read("rotgt")?));
        let ibind = moved(rows::<3>(&read("ribind")?).into_iter().map(|[s, x, _]| [s, x]).collect());
        // gbind(s, x, b): s declares x global (decl to a module) and binds it at b: an assignment, a definition, or an
        // identifier target of x whose scope is s.
        phase("globals");
        let mut global: FxHashSet<[i64; 2]> = FxHashSet::default();
        for [s, x, m] in rows::<3>(&read("decl")?) {
            if tape.is(m, |t| &mut t.module) {
                global.insert([s, x]);
            }
        }
        let mut gbind: FxHashMap<[i64; 2], Vec<i64>> = FxHashMap::default();
        if !global.is_empty() {
            for [s, x, _, b] in rows::<4>(&read("rasg")?) {
                if global.contains(&[s, x]) {
                    gbind.entry([s, x]).or_default().push(b);
                }
            }
            for [s, x, b] in rows::<3>(&read("rdefn")?) {
                if global.contains(&[s, x]) {
                    gbind.entry([s, x]).or_default().push(b);
                }
            }
            // The global names' texts, to meet a target's.
            let xs: Vec<i64> = global.iter().map(|&[_, x]| x).collect::<FxHashSet<_>>().into_iter().collect();
            let texts = (call.call.texts)(&xs)?;
            let by_text: FxHashMap<&str, i64> = texts.iter().map(String::as_str).zip(xs.iter().copied()).collect();
            let tgt: FxHashSet<i64> = rows::<1>(&read("tgt")?).into_iter().map(|[t]| t).collect();
            for [t, s] in rows::<2>(&read("tscope")?) {
                if !tgt.contains(&t) || !tape.is(t, |k| &mut k.ident) {
                    continue;
                }
                let Some(x) = tape.text(t).and_then(|text| by_text.get(text.as_str()).copied()) else { continue };
                if global.contains(&[s, x]) {
                    gbind.entry([s, x]).or_default().push(t);
                }
            }
        }
        phase("starts' scopes placed");
        // The names `__qualname__` and `__module__`, which a class binds: their atoms, among the names read from a class.
        let class_names: Vec<i64> = {
            let mut xs: FxHashSet<i64> = FxHashSet::default();
            for &[n, s] in &starts {
                if tape.scope(s).0 {
                    xs.extend(names.get(&n).into_iter().flatten().copied());
                }
            }
            xs.into_iter().collect()
        };
        phase("class names' texts asked");
        let texts = (call.call.texts)(&class_names)?;
        let magic: FxHashSet<i64> = class_names.iter().zip(&texts).filter(|(_, t)| *t == "__qualname__" || *t == "__module__").map(|(&x, _)| x).collect();
        phase("walk");
        let (mut walked, mut steps) = (0u64, 0u64);
        let mut out: Vec<[i64; 3]> = Vec::new();
        let mut walk: Vec<i64> = Vec::new();
        for &[n, s0] in &starts {
            for &x in names.get(&n).into_iter().flatten() {
                if tp_ref.contains(&[n, x]) {
                    continue;
                }
                walked += 1;
                walk.clear();
                walk.push(s0);
                let mut at = 0;
                while at < walk.len() {
                    let s = walk[at];
                    at += 1;
                    steps += 1;
                    let (is_class, up) = tape.scope(s);
                    let bound = defn.contains_key(&[s, x])
                        || asg.contains_key(&[s, x])
                        || param.contains(&[s, x])
                        || otgt.contains(&[s, x])
                        || ibind.contains(&[s, x])
                        || (is_class && magic.contains(&x));
                    let gbefore = gbind.get(&[s, x]).is_some_and(|bs| bs.iter().any(|&b| b < n && !tape.within(n, b)));
                    let cls_late = bound
                        && is_class
                        // cls_read(n, x, s): s is a start of n (a class).
                        && starts.binary_search(&[n, s]).is_ok()
                        && !otgt.contains(&[s, x])
                        && !ibind.contains(&[s, x])
                        && !magic.contains(&x)
                        && !defn.get(&[s, x]).is_some_and(|fs| fs.iter().any(|&f| f < n))
                        && !asg.get(&[s, x]).is_some_and(|as_| as_.iter().any(|&a| a < n && !tape.within(n, a)));
                    if (bound && !cls_late) || (!bound && gbefore) {
                        out.push([n, x, s]);
                    }
                    if ((!bound && !gbefore) || cls_late)
                        && let Some(p) = up
                        && !walk.contains(&p)
                    {
                        walk.push(p);
                    }
                }
            }
        }
        phase("sorted");
        out.sort_unstable();
        out.dedup();
        drop(span);
        crate::code_rule_dsl::logic::profile::decision("python.look's batches", || {
            format!("{} starts, {} names walked, {} scopes stepped, {} scopes placed, {} cells placed, {} class names texted, {} rows", starts.len(), walked, steps, tape.scopes.len(), tape.asks, class_names.len(), out.len())
        });
        Ok(Arc::new(out))
    }
    fn rows(&self, value: &(dyn Any + Send + Sync), _exit: usize, out: &mut FormRows) -> Result<(), String> {
        let look = value.downcast_ref::<Vec<[i64; 3]>>().ok_or("python.look: a value of another executor")?;
        for &[n, x, s] in look {
            out.push(&[n, FormRows::atom(x), s]);
        }
        Ok(())
    }
}
