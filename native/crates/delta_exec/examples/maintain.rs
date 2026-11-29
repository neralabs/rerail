//! Decision 0328's spike: maintenance from the deltas alone, each relation a trace (decision 0736).
//!
//! The question (the user, 2026-11-17): with immutable blocks and deltas, is anything needed beyond reading the
//! deltas? Here a run keeps nothing but the relations themselves: no counts, no levels, no support relations, no
//! maintained forms. Each relation is a trace (`rerail_delta_exec::trace::Trace`): a chain of frozen layers, each
//! continuing the one below by block id, so a run writes only its change. The kept state, read in place through a
//! launch over the traces' heads, is the old state; each stratum's change is committed as its traces' new layers,
//! the new state; a relation's change in this run is read off its trace (`Trace::change`, in the change's size). At
//! the run's end each trace's layers of the run roll up into one, then the geometric policy merges the layers below
//! (`Trace::roll_up_run`): nothing is carried from run to run.
//!
//! The program, ten traces in five strata, over documents' `def`, `imp` and `call` rows:
//!
//! ```text
//! S1  edge(a, b)          :- imp(a, n), def(b, n), a != b.          a projection: many derivations a row
//!     defined(n)          :- def(_, n).                              the same
//! S2  unresolved(d, s, n) :- call(d, s, n), !defined(n).             a negation
//!     resolved(d, s, b)   :- call(d, s, n), imp(d, n), def(b, n).    three atoms, a projection
//! S3  reach(a, b)         :- edge(a, b).                             recursion
//!     reach(a, c)         :- reach(a, b), edge(b, c).
//! S4  tainted(a)          :- reach(a, b), unresolved(b, _, _).       over the recursive stratum
//!     uses(a, b)          :- resolved(a, _, b).
//! ```
//!
//! Each edit's change of each derived stratum is found five ways, each from the same old and new states (the
//! strata below committed), and the five must agree; it is committed once:
//!
//! - **again:** every derived stratum derived again into scratch, then diffed against the old state (what 0090 §4's
//!   threshold falls back to);
//! - **delta:** each non-recursive stratum joined from its reads' deltas (removed rows over the old state, added over
//!   the new), its removal candidates rechecked by a probe over the new state, and the recursive stratum derived
//!   again and diffed;
//! - **delta+dred:** the same, and the recursive stratum by overdelete and rederive, from the deltas alone;
//! - **delta+part:** the same, and the recursive stratum, partitioned by its first column (checked on the rules),
//!   derived again only for the keys the change reaches, each with its key bound;
//! - **delta+levels:** the same, and the recursive stratum by 0090's *levels, checked*: each row's level (one more
//!   than its derivation's highest), kept; a removal candidate survives when a derivation from lower levels does.
//!   The kept levels are the one piece of state beyond the relations. Here they are a side map computed outside the
//!   timed part (in a trace they would be a column, 0364); the levels the edit changes are counted.
//!
//! Every edit's state is checked against a derive from scratch, every relation's rows.
//!
//! The last edit is a big one: one document's every definition removed.
//!
//! Usage: `maintain [docs] [edits]`.

use rerail_blocks::bistate::{ColumnIndex, Read, RowId};
use rerail_blocks::gens::Table;
use rerail_blocks::layer::{ColType, IndexSpec, Shape};
use rerail_blocks::relation::View;
use rerail_blocks::{footprint, retired};
use rerail_delta_exec::dir::{BlockId, Directory, Launch};
use rerail_delta_exec::op::{Runner, Tiling};
use rerail_delta_exec::trace::{RollUp, Trace};
use std::collections::{BTreeMap, HashMap, HashSet};

// ---- the program ----

#[derive(Clone, Copy, Debug, PartialEq)]
enum T {
    V(usize),
    W,
}

#[derive(Clone, Debug)]
enum L {
    A(usize, Vec<T>),
    N(usize, Vec<T>),
    Ne(usize, usize),
}

#[derive(Clone, Debug)]
struct Rule {
    head: usize,
    args: Vec<T>,
    body: Vec<L>,
}

const DEF: usize = 0;
const IMP: usize = 1;
const CALL: usize = 2;
const EDGE: usize = 3;
const DEFINED: usize = 4;
const UNRES: usize = 5;
const RESOLVED: usize = 6;
const REACH: usize = 7;
const TAINTED: usize = 8;
const USES: usize = 9;
const INPUTS: [usize; 3] = [DEF, IMP, CALL];
const NREL: usize = 10;

/// A relation: its name, its stratum, its columns and the columns its trace's layers index (a hash index each).
struct Rel {
    name: &'static str,
    stratum: usize,
    arity: usize,
    index: &'static [u16],
}

const RELS: [Rel; NREL] = [
    Rel { name: "def", stratum: 0, arity: 2, index: &[0, 1] },
    Rel { name: "imp", stratum: 0, arity: 2, index: &[0, 1] },
    Rel { name: "call", stratum: 0, arity: 3, index: &[0, 2] },
    Rel { name: "edge", stratum: 1, arity: 2, index: &[0, 1] },
    Rel { name: "defined", stratum: 1, arity: 1, index: &[0] },
    Rel { name: "unresolved", stratum: 2, arity: 3, index: &[0, 2] },
    Rel { name: "resolved", stratum: 2, arity: 3, index: &[0, 2] },
    Rel { name: "reach", stratum: 3, arity: 2, index: &[0, 1] },
    Rel { name: "tainted", stratum: 4, arity: 1, index: &[0] },
    Rel { name: "uses", stratum: 4, arity: 2, index: &[0, 1] },
];
const NSTRATA: usize = 5;

fn in_stratum(s: usize) -> impl Iterator<Item = usize> {
    (0..NREL).filter(move |&r| RELS[r].stratum == s)
}

/// Relation `r`'s trace's shape: 32-bit columns in their order, partitioned by the first, a hash index of each of its
/// `index` columns.
fn shape(r: usize) -> Shape {
    let a = RELS[r].arity;
    Shape { indexes: RELS[r].index.iter().map(|&c| IndexSpec::Hash(vec![c])).collect(), ..Shape::run(vec![ColType::I32; a], (0..a as u16).collect(), Some(0)) }
}

fn program() -> Vec<Rule> {
    use L::*;
    use T::*;
    let r = |head, args: Vec<T>, body: Vec<L>, _nvars: usize| Rule { head, args, body };
    vec![
        r(EDGE, vec![V(0), V(1)], vec![A(IMP, vec![V(0), V(2)]), A(DEF, vec![V(1), V(2)]), Ne(0, 1)], 3),
        r(DEFINED, vec![V(0)], vec![A(DEF, vec![W, V(0)])], 1),
        r(UNRES, vec![V(0), V(1), V(2)], vec![A(CALL, vec![V(0), V(1), V(2)]), N(DEFINED, vec![V(2)])], 3),
        r(RESOLVED, vec![V(0), V(1), V(3)], vec![A(CALL, vec![V(0), V(1), V(2)]), A(IMP, vec![V(0), V(2)]), A(DEF, vec![V(3), V(2)])], 4),
        r(REACH, vec![V(0), V(1)], vec![A(EDGE, vec![V(0), V(1)])], 2),
        r(REACH, vec![V(0), V(2)], vec![A(REACH, vec![V(0), V(1)]), A(EDGE, vec![V(1), V(2)])], 3),
        r(TAINTED, vec![V(0)], vec![A(REACH, vec![V(0), V(1)]), A(UNRES, vec![V(1), W, W])], 2),
        r(USES, vec![V(0), V(1)], vec![A(RESOLVED, vec![V(0), W, V(1)])], 2),
    ]
}

// ---- sources: what a rule's atoms read ----

/// A relation's rows, read by the columns a probe binds. `f` returns false to stop; `probe` returns false if stopped.
trait Src {
    fn probe(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&[i64]) -> bool) -> bool;
    fn contains(&self, row: &[i64]) -> bool {
        let cols: Vec<usize> = (0..row.len()).collect();
        !self.probe(&cols, row, &mut |_| false)
    }
}

/// A trace's state, read where its layers lie (`relation::View::chain`): a probe by its layers' indexes
/// (`Read::matching`), a scan in its canonical order (`Read::scan`).
struct TSrc<'a>(View<'a>);

impl Src for TSrc<'_> {
    fn probe(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&[i64]) -> bool) -> bool {
        let v = &self.0;
        let a = v.arity();
        let mut row = [0i64; 8];
        let mut emit = |id: RowId| -> bool {
            for (c, cell) in row.iter_mut().enumerate().take(a) {
                *cell = Read::get(v, id, ColumnIndex::new(c as u16));
            }
            f(&row[..a])
        };
        if cols.is_empty() {
            return Read::scan(v).all(&mut emit);
        }
        let cs: Vec<ColumnIndex> = cols.iter().map(|&c| ColumnIndex::new(c as u16)).collect();
        Read::matching(v, &cs, key).all(&mut emit)
    }
}

/// Rows in memory, with a hash index per column: a fixpoint's rows while it runs, and the sets maintenance builds.
#[derive(Default)]
struct Mem {
    rows: Vec<Vec<i64>>,
    set: HashSet<Vec<i64>>,
    by: Vec<HashMap<i64, Vec<u32>>>,
}

impl Mem {
    fn new(arity: usize) -> Mem {
        Mem { by: (0..arity).map(|_| HashMap::new()).collect(), ..Mem::default() }
    }
    fn insert(&mut self, row: &[i64]) -> bool {
        if self.set.contains(row) {
            return false;
        }
        let id = self.rows.len() as u32;
        for (c, &v) in row.iter().enumerate() {
            self.by[c].entry(v).or_default().push(id);
        }
        self.rows.push(row.to_vec());
        self.set.insert(row.to_vec());
        true
    }
    fn has(&self, row: &[i64]) -> bool {
        self.set.contains(row)
    }
}

impl Src for Mem {
    fn probe(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&[i64]) -> bool) -> bool {
        let ok = |r: &[i64]| cols.iter().zip(key).all(|(&c, &k)| r[c] == k);
        if let Some((&c, &k)) = cols.iter().zip(key).next() {
            for &id in self.by[c].get(&k).map(Vec::as_slice).unwrap_or(&[]) {
                let r = &self.rows[id as usize];
                if ok(r) && !f(r) {
                    return false;
                }
            }
        } else {
            for r in &self.rows {
                if !f(r) {
                    return false;
                }
            }
        }
        true
    }
    fn contains(&self, row: &[i64]) -> bool {
        self.has(row)
    }
}

/// A frozen relation less some rows, plus others: a recursive stratum's rows while it is maintained.
struct Overlay<'a> {
    base: &'a dyn Src,
    minus: &'a HashSet<Vec<i64>>,
    plus: &'a Mem,
}

impl Src for Overlay<'_> {
    fn probe(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&[i64]) -> bool) -> bool {
        let minus = self.minus;
        self.base.probe(cols, key, &mut |r| minus.contains(r) || f(r)) && self.plus.probe(cols, key, f)
    }
    fn contains(&self, row: &[i64]) -> bool {
        self.plus.has(row) || (!self.minus.contains(row) && self.base.contains(row))
    }
}

/// A relation not readable here (not made yet): a rule that reads it is a bug of the driver.
struct Missing;
impl Src for Missing {
    fn probe(&self, _: &[usize], _: &[i64], _: &mut dyn FnMut(&[i64]) -> bool) -> bool {
        panic!("a read of a relation not made yet")
    }
}
static MISSING: Missing = Missing;

// ---- the evaluator: one rule, any sources ----

/// Joins `rule`'s literals in `todo` (a bit per literal) under `env`, over `srcs` (one per relation), calling `out`
/// with each binding. The next literal is a filter whose variables are bound, else the atom with the most bound
/// columns. Returns false if `out` stopped it.
fn solve(rule: &Rule, todo: u32, env: &mut [Option<i64>; 8], srcs: &[&dyn Src], stats: &mut Stats, out: &mut dyn FnMut(&[Option<i64>; 8]) -> bool) -> bool {
    if todo == 0 {
        return out(env);
    }
    let bound = |t: &T, env: &[Option<i64>; 8]| match t {
        T::V(v) => env[*v].is_some(),
        T::W => false,
    };
    let lits: Vec<usize> = (0..rule.body.len()).filter(|i| todo >> i & 1 == 1).collect();
    // A filter first.
    for &i in &lits {
        match &rule.body[i] {
            L::Ne(x, y) if env[*x].is_some() && env[*y].is_some() => {
                return env[*x] == env[*y] || solve(rule, todo & !(1 << i), env, srcs, stats, out);
            }
            L::N(r, args) if args.iter().all(|t| matches!(t, T::W) || bound(t, env)) => {
                let (cols, key): (Vec<usize>, Vec<i64>) = args.iter().enumerate().filter_map(|(c, t)| match t {
                    T::V(v) => Some((c, env[*v].unwrap())),
                    T::W => None,
                }).unzip();
                stats.probes += 1;
                let exists = !srcs[*r].probe(&cols, &key, &mut |_| false);
                return exists || solve(rule, todo & !(1 << i), env, srcs, stats, out);
            }
            _ => {}
        }
    }
    let pick = lits.iter().copied().filter(|&i| matches!(rule.body[i], L::A(..))).max_by_key(|&i| match &rule.body[i] {
        L::A(_, args) => (args.iter().filter(|t| bound(t, env)).count(), usize::MAX - i),
        _ => unreachable!(),
    });
    let Some(i) = pick else { panic!("rule {rule:?}: a negation or comparison of an unbound variable") };
    let L::A(r, args) = &rule.body[i] else { unreachable!() };
    let (cols, key): (Vec<usize>, Vec<i64>) = args.iter().enumerate().filter_map(|(c, t)| match t {
        T::V(v) => env[*v].map(|x| (c, x)),
        T::W => None,
    }).unzip();
    stats.probes += 1;
    let rest = todo & !(1 << i);
    srcs[*r].probe(&cols, &key, &mut |row| {
        stats.rows += 1;
        let mut set = [usize::MAX; 8];
        let mut n = 0;
        let mut ok = true;
        for (c, t) in args.iter().enumerate() {
            if let T::V(v) = t {
                match env[*v] {
                    Some(x) if x != row[c] => {
                        ok = false;
                        break;
                    }
                    Some(_) => {}
                    None => {
                        env[*v] = Some(row[c]);
                        set[n] = *v;
                        n += 1;
                    }
                }
            }
        }
        let go = !ok || solve(rule, rest, env, srcs, stats, out);
        for &v in &set[..n] {
            env[v] = None;
        }
        go
    })
}

fn head_of(rule: &Rule, env: &[Option<i64>; 8]) -> Vec<i64> {
    rule.args.iter().map(|t| match t {
        T::V(v) => env[*v].expect("a head variable bound"),
        T::W => unreachable!("a head wildcard"),
    }).collect()
}

/// Every head `rule` derives with literal `seed` bound to each of `rows` (the rest over `srcs`). A positive seed is
/// that atom's row; a negated seed binds its variables and is still checked over `srcs`.
fn from_seed(rule: &Rule, seed: usize, rows: &[Vec<i64>], srcs: &[&dyn Src], stats: &mut Stats, out: &mut dyn FnMut(Vec<i64>)) {
    let all = (1u32 << rule.body.len()) - 1;
    let (args, neg) = match &rule.body[seed] {
        L::A(_, a) => (a, false),
        L::N(_, a) => (a, true),
        L::Ne(..) => return,
    };
    let todo = if neg { all } else { all & !(1 << seed) };
    for row in rows {
        let mut env = [None; 8];
        let mut ok = true;
        for (c, t) in args.iter().enumerate() {
            if let T::V(v) = t {
                match env[*v] {
                    Some(x) if x != row[c] => ok = false,
                    _ => env[*v] = Some(row[c]),
                }
            }
        }
        if ok {
            solve(rule, todo, &mut env, srcs, stats, &mut |e| {
                out(head_of(rule, e));
                true
            });
        }
    }
}

/// Whether `rule` derives `head` over `srcs`: its body probed with the head's variables bound.
fn derives(rule: &Rule, head: &[i64], srcs: &[&dyn Src], stats: &mut Stats) -> bool {
    let mut env = [None; 8];
    for (t, &x) in rule.args.iter().zip(head) {
        if let T::V(v) = t {
            if env[*v].is_some_and(|y| y != x) {
                return false;
            }
            env[*v] = Some(x);
        }
    }
    stats.rechecks += 1;
    !solve(rule, (1 << rule.body.len()) - 1, &mut env, srcs, stats, &mut |_| false)
}

fn reads(rule: &Rule, r: usize) -> bool {
    rule.body.iter().any(|l| matches!(l, L::A(x, _) | L::N(x, _) if *x == r))
}

#[derive(Default, Clone, Copy)]
struct Stats {
    probes: u64,
    rows: u64,
    rechecks: u64,
    candidates: u64,
    kills: u64,
    adds: u64,
    level_writes: u64,
}

// ---- the documents ----

fn rng(mut x: u64) -> impl FnMut() -> u64 {
    move || {
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

const PACKAGE: u64 = 20;
const NAMES: u64 = 64;

/// A document's rows: `def(d, n)`, `imp(d, n)`, `call(d, site, n)`, each sorted.
#[derive(Clone)]
struct Doc {
    rows: [Vec<Vec<i64>>; 3],
}

fn import_name(d: u64, r: &mut impl FnMut() -> u64) -> i64 {
    let p = d / PACKAGE;
    // 5% from the package before: the recursion crosses packages.
    let p = if p > 0 && r().is_multiple_of(20) { p - 1 } else { p };
    ((p * PACKAGE + r() % PACKAGE) * NAMES + r() % NAMES) as i64
}

fn make_doc(d: u64) -> Doc {
    let mut r = rng(d << 20);
    let mut def: Vec<Vec<i64>> = (0..40).map(|_| vec![d as i64, (d * NAMES + r() % NAMES) as i64]).collect();
    let mut imp: Vec<Vec<i64>> = (0..40).map(|_| vec![d as i64, import_name(d, &mut r)]).collect();
    def.sort();
    def.dedup();
    imp.sort();
    imp.dedup();
    let mut call: Vec<Vec<i64>> = (0..120)
        .map(|s| {
            let x = r() % 10;
            let n = if x < 7 { imp[(r() % imp.len() as u64) as usize][1] } else if x < 9 { def[(r() % def.len() as u64) as usize][1] } else { import_name(d, &mut r) };
            vec![d as i64, s, n]
        })
        .collect();
    call.sort();
    Doc { rows: [def, imp, call] }
}

/// A small edit of `doc`: one definition, one import and one call changed.
fn edit(doc: &mut Doc, d: u64, seed: u64) {
    let mut r = rng(seed);
    let [def, imp, call] = &mut doc.rows;
    let i = (r() % def.len() as u64) as usize;
    def[i][1] = (d * NAMES + r() % NAMES) as i64;
    let i = (r() % imp.len() as u64) as usize;
    imp[i][1] = import_name(d, &mut r);
    let i = (r() % call.len() as u64) as usize;
    call[i][2] = import_name(d, &mut r);
    for rows in [def, imp, call] {
        rows.sort();
        rows.dedup();
    }
}

// ---- the kept state: a trace a relation ----

/// Each relation of a state as a source (`Missing` where not made).
fn srcs_of<S: Src>(views: &[Option<S>]) -> Vec<&dyn Src> {
    views.iter().map(|v| v.as_ref().map_or(&MISSING as &dyn Src, |v| v as &dyn Src)).collect()
}

/// Semi-naive: the rules' heads in `rels` (held in `mems`, read as they grow), from `start` (rows already in `mems`,
/// the first wave's delta) or from the rules that read none of `rels`. Other relations are read in `srcs`.
fn fixpoint(rules: &[&Rule], rels: &[usize], srcs: &[&dyn Src], mems: &mut BTreeMap<usize, Mem>, start: Option<BTreeMap<usize, Vec<Vec<i64>>>>, stats: &mut Stats) {
    let mut delta: BTreeMap<usize, Vec<Vec<i64>>> = match start {
        Some(d) => d,
        None => {
            let mut d: BTreeMap<usize, Vec<Vec<i64>>> = BTreeMap::new();
            for rule in rules.iter().filter(|r| !rels.iter().any(|&h| reads(r, h))) {
                let mut found = Vec::new();
                solve(rule, (1 << rule.body.len()) - 1, &mut [None; 8], srcs, stats, &mut |e| {
                    found.push(head_of(rule, e));
                    true
                });
                for h in found {
                    if mems.get_mut(&rule.head).unwrap().insert(&h) {
                        d.entry(rule.head).or_default().push(h);
                    }
                }
            }
            d
        }
    };
    while delta.values().any(|d| !d.is_empty()) {
        let mut next: BTreeMap<usize, Vec<Vec<i64>>> = BTreeMap::new();
        for rule in rules {
            for (i, l) in rule.body.iter().enumerate() {
                let L::A(r, _) = l else { continue };
                let Some(rows) = delta.get(r).filter(|_| rels.contains(r)) else { continue };
                let mut found = Vec::new();
                {
                    let mut srcs = srcs.to_vec();
                    for (&m, mem) in mems.iter() {
                        srcs[m] = mem;
                    }
                    from_seed(rule, i, rows, &srcs, stats, &mut |h| found.push(h));
                }
                for h in found {
                    if mems.get_mut(&rule.head).unwrap().insert(&h) {
                        next.entry(rule.head).or_default().push(h);
                    }
                }
            }
        }
        delta = next;
    }
}

/// Every relation derived from the documents, in memory: the oracle, and the cold run's rows.
fn derive(prog: &[Rule], docs: &[Doc], stats: &mut Stats) -> Vec<Mem> {
    let mut mems: Vec<Mem> = (0..NREL).map(|r| Mem::new(RELS[r].arity)).collect();
    for (k, &r) in INPUTS.iter().enumerate() {
        for row in docs.iter().flat_map(|d| &d.rows[k]) {
            mems[r].insert(row);
        }
    }
    for s in 1..NSTRATA {
        let rels: Vec<usize> = in_stratum(s).collect();
        let rules: Vec<&Rule> = prog.iter().filter(|r| rels.contains(&r.head)).collect();
        let mut own: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
        {
            let srcs: Vec<&dyn Src> = (0..NREL).map(|r| if RELS[r].stratum < s { &mems[r] as &dyn Src } else { &MISSING }).collect();
            fixpoint(&rules, &rels, &srcs, &mut own, None, stats);
        }
        for (r, m) in own {
            mems[r] = m;
        }
    }
    mems
}

/// A relation's change in this run, read off its trace: the rows it lost and gained.
#[derive(Default)]
struct Change {
    removed: Vec<Vec<i64>>,
    added: Vec<Vec<i64>>,
}

/// Rows to write into a trace: each with its diff (`-1` a row killed, `1` a row added).
type Pairs = BTreeMap<usize, Vec<(Vec<i64>, i32)>>;

/// The kept state: a trace a relation, its layers' blocks in `dir`, committed by `ops` (the CPU's runner). Its traces
/// never roll up while a run goes (`RollUp::Never`): a run's before is a layer of its chain until the run's changes are
/// read; `end` rolls the run up.
struct Kept {
    ops: Runner,
    dir: Directory,
    traces: Vec<Trace>,
}

impl Kept {
    fn new() -> Kept {
        Kept {
            ops: Runner::new().expect("the CPU's runner"),
            dir: Directory::default(),
            traces: (0..NREL).map(|r| Trace::new(&shape(r)).expect("a trace's shape").with_roll_up(RollUp::Never)).collect(),
        }
    }

    fn heads(&self) -> Vec<Option<BlockId>> {
        self.traces.iter().map(Trace::head).collect()
    }

    /// A launch over the traces' heads: their layers, read where they lie while it is held.
    fn launch(&self) -> Launch {
        let ids: Vec<BlockId> = self.heads().into_iter().flatten().collect();
        self.dir.read("maintain", &ids).expect("a launch over the traces")
    }

    /// Each relation's state in `table` (`None` where `made` says it is not made yet).
    fn states<'t>(&self, table: &'t Table<'t>, made: impl Fn(usize) -> bool) -> Vec<Option<TSrc<'t>>> {
        (0..NREL).map(|r| made(r).then(|| TSrc(self.traces[r].state(table, self.traces[r].head()).expect("a trace's state")))).collect()
    }

    /// `pairs` written into `rels`' traces and committed, each one's new layer over its head, in one launch.
    fn commit(&mut self, rels: &[usize], pairs: &Pairs) {
        for &r in rels {
            if let Some(p) = pairs.get(&r).filter(|p| !p.is_empty()) {
                self.traces[r].write(&self.ops, &mut self.dir, p).expect("the rows written");
            }
        }
        let mut ts: Vec<&mut Trace> = self.traces.iter_mut().enumerate().filter(|(r, _)| rels.contains(r)).map(|(_, t)| t).collect();
        Trace::commit_open(&self.ops, &mut self.dir, &mut ts, Tiling::WHOLE).expect("the layers committed");
    }

    /// Each of `rels`' change since `before` (its heads at the run's start), read off its trace in the change's size.
    fn changes(&self, rels: &[usize], before: &[Option<BlockId>], into: &mut [Change]) {
        let l = self.launch();
        let table = l.table();
        for &r in rels {
            let t = &self.traces[r];
            let b = t.change(&table, before[r], t.head()).expect("a trace's change");
            let row = |v: &View, id: RowId| -> Vec<i64> { (0..RELS[r].arity).map(|c| Read::get(v, id, ColumnIndex::new(c as u16))).collect() };
            let removed = b.gone().map(|id| row(b.before().expect("a row gone from the state before"), id)).collect();
            let added = b.added().map(|id| row(b.after(), id)).collect();
            into[r] = Change { removed, added };
        }
    }

    /// The run's end: each trace's layers since `before` rolled up into one, then the geometric policy below it.
    fn end(&mut self, before: &[Option<BlockId>]) {
        for (r, t) in self.traces.iter_mut().enumerate() {
            t.roll_up_run(&self.ops, &mut self.dir, before[r], Tiling::WHOLE).expect("the run rolled up");
        }
    }

    /// Each relation's rows, sorted: the check against the derive from scratch.
    fn rows(&self) -> Vec<Vec<Vec<i64>>> {
        let l = self.launch();
        let table = l.table();
        self.states(&table, |_| true)
            .iter()
            .map(|v| {
                let mut rows = Vec::new();
                v.as_ref().unwrap().probe(&[], &[], &mut |r| {
                    rows.push(r.to_vec());
                    true
                });
                rows.sort();
                rows
            })
            .collect()
    }

    /// Each trace's layers.
    fn layers(&self) -> Vec<usize> {
        let l = self.launch();
        let table = l.table();
        self.traces.iter().map(|t| t.state(&table, t.head()).expect("a trace's state").layers().count()).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Again,
    Delta,
    DeltaDred,
    DeltaPart,
    DeltaLevels,
}

const WAYS: [Way; 5] = [Way::Again, Way::Delta, Way::DeltaDred, Way::DeltaPart, Way::DeltaLevels];

/// `rows` each sorted, without the relations of none: two ways' results compared.
fn sorted(mut rows: Rows) -> Rows {
    rows.retain(|_, v| !v.is_empty());
    rows.values_mut().for_each(|v| v.sort());
    rows
}

/// One edit's run on `kept`: the inputs' changes committed, then each derived stratum's change found every way from
/// the same states (the old state, and the new one of the strata below), checked equal, and committed as its
/// traces' new layers; at the end the run rolled up. Returns each way's instructions of the derived strata, and its
/// statistics.
fn maintained(kept: &mut Kept, prog: &[Rule], docs: &[Doc], edited: &[usize], lv: &Levels) -> ([u64; 5], [Stats; 5]) {
    let before = kept.heads();
    let l_old = kept.launch();
    let t_old = l_old.table();
    let old_views = kept.states(&t_old, |_| true);
    let old = srcs_of(&old_views);
    let mut changes: Vec<Change> = (0..NREL).map(|_| Change::default()).collect();
    // The inputs: the edited documents' rows diffed against the old state's.
    let mut pairs = Pairs::new();
    for (k, &r) in INPUTS.iter().enumerate() {
        let p = pairs.entry(r).or_default();
        for &d in edited {
            let mut was: Vec<Vec<i64>> = Vec::new();
            old[r].probe(&[0], &[d as i64], &mut |row| {
                was.push(row.to_vec());
                true
            });
            was.sort();
            let now = &docs[d].rows[k];
            let (mut i, mut j) = (0, 0);
            while i < was.len() || j < now.len() {
                match (was.get(i), now.get(j)) {
                    (Some(a), Some(b)) if a == b => (i, j) = (i + 1, j + 1),
                    (Some(a), Some(b)) if a < b => {
                        p.push((a.clone(), -1));
                        i += 1;
                    }
                    (Some(a), None) => {
                        p.push((a.clone(), -1));
                        i += 1;
                    }
                    (_, Some(b)) => {
                        p.push((b.clone(), 1));
                        j += 1;
                    }
                    (None, None) => unreachable!(),
                }
            }
        }
    }
    kept.commit(&INPUTS, &pairs);
    kept.changes(&INPUTS, &before, &mut changes);
    let mut insn = [0u64; 5];
    let mut stats = [Stats::default(); 5];
    for s in 1..NSTRATA {
        let rels: Vec<usize> = in_stratum(s).collect();
        let rules: Vec<&Rule> = prog.iter().filter(|r| rels.contains(&r.head)).collect();
        let recursive = rules.iter().any(|r| rels.iter().any(|&h| reads(r, h)));
        let moved = rules.iter().any(|r| (0..NREL).any(|x| reads(r, x) && (!changes[x].removed.is_empty() || !changes[x].added.is_empty())));
        let mut pairs = Pairs::new();
        if moved {
            let l_new = kept.launch();
            let t_new = l_new.table();
            let new_views = kept.states(&t_new, |r| RELS[r].stratum < s);
            let new = srcs_of(&new_views);
            let mut first: Option<(Rows, Rows)> = None;
            for (w, &way) in WAYS.iter().enumerate() {
                let st = &mut stats[w];
                let t0 = retired();
                let (kill, add) = match (way, recursive) {
                    (Way::Again, _) | (Way::Delta, true) => again(&rules, &rels, &new, &old, st),
                    (_, false) => by_deltas(&rules, &rels, &changes, &old, &new, st),
                    (Way::DeltaDred, true) => dred(&rules, &rels, &changes, &old, &new, st),
                    (Way::DeltaPart, true) => match partition_col(&rules, &rels) {
                        true => by_partition(&rules, &rels, &changes, &old, &new, st),
                        false => again(&rules, &rels, &new, &old, st),
                    },
                    (Way::DeltaLevels, true) => by_levels(&rules, &rels, &changes, &old, &new, lv, st),
                };
                insn[w] += retired() - t0;
                let got = (sorted(kill), sorted(add));
                st.kills += got.0.values().map(|v| v.len() as u64).sum::<u64>();
                st.adds += got.1.values().map(|v| v.len() as u64).sum::<u64>();
                match &first {
                    None => first = Some(got),
                    Some(f) => assert!(*f == got, "stratum {s}, {way:?}: a change not again's"),
                }
            }
            let (kill, add) = first.expect("a way");
            for &r in &rels {
                let p = pairs.entry(r).or_default();
                p.extend(kill.get(&r).into_iter().flatten().map(|row| (row.clone(), -1)));
                p.extend(add.get(&r).into_iter().flatten().map(|row| (row.clone(), 1)));
            }
        }
        kept.commit(&rels, &pairs);
        kept.changes(&rels, &before, &mut changes);
    }
    drop(old);
    drop(old_views);
    drop(l_old);
    kept.end(&before);
    (insn, stats)
}

type Rows = BTreeMap<usize, Vec<Vec<i64>>>;

/// The stratum derived again into scratch from the new state, and diffed against the old state's rows.
fn again(rules: &[&Rule], rels: &[usize], new: &[&dyn Src], old: &[&dyn Src], stats: &mut Stats) -> (Rows, Rows) {
    let mut mems: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
    fixpoint(rules, rels, new, &mut mems, None, stats);
    let (mut kill, mut add) = (Rows::new(), Rows::new());
    for &r in rels {
        let mem = &mems[&r];
        let mut old_rows = HashSet::new();
        old[r].probe(&[], &[], &mut |row| {
            if !mem.has(row) {
                kill.entry(r).or_default().push(row.to_vec());
            }
            old_rows.insert(row.to_vec());
            true
        });
        for row in &mem.rows {
            if !old_rows.contains(row) {
                add.entry(r).or_default().push(row.clone());
            }
        }
    }
    (kill, add)
}

/// A non-recursive stratum from its reads' deltas. Candidates for removal: the heads a removed row (or a row added
/// to a negated read) took part in, over the old state. Each is rechecked over the new state, and killed when no
/// rule derives it. Additions: the heads an added row (or a row removed from a negated read) makes over the new
/// state, less those the old state holds.
fn by_deltas(rules: &[&Rule], rels: &[usize], changes: &[Change], old: &[&dyn Src], new: &[&dyn Src], stats: &mut Stats) -> (Rows, Rows) {
    let mut cand: BTreeMap<usize, HashSet<Vec<i64>>> = BTreeMap::new();
    let mut ins: BTreeMap<usize, HashSet<Vec<i64>>> = BTreeMap::new();
    for rule in rules {
        for (i, l) in rule.body.iter().enumerate() {
            let (r, neg) = match l {
                L::A(r, _) => (*r, false),
                L::N(r, _) => (*r, true),
                L::Ne(..) => continue,
            };
            let ch = &changes[r];
            let (lose, gain) = if neg { (&ch.added, &ch.removed) } else { (&ch.removed, &ch.added) };
            if !lose.is_empty() {
                let c = cand.entry(rule.head).or_default();
                from_seed(rule, i, lose, old, stats, &mut |h| _ = c.insert(h));
            }
            if !gain.is_empty() {
                let c = ins.entry(rule.head).or_default();
                from_seed(rule, i, gain, new, stats, &mut |h| _ = c.insert(h));
            }
        }
    }
    let (mut kill, mut add) = (Rows::new(), Rows::new());
    for &r in rels {
        let ins_r = ins.remove(&r).unwrap_or_default();
        for h in cand.remove(&r).unwrap_or_default() {
            stats.candidates += 1;
            if ins_r.contains(&h) || !old[r].contains(&h) {
                continue;
            }
            if !rules.iter().filter(|x| x.head == r).any(|x| derives(x, &h, new, stats)) {
                kill.entry(r).or_default().push(h);
            }
        }
        for h in ins_r {
            if !old[r].contains(&h) {
                add.entry(r).or_default().push(h);
            }
        }
    }
    (kill, add)
}

/// A recursive stratum by delete and rederive, from the deltas alone. Overdelete: the old rows a removed read
/// reached, and what they reach in turn, over the old state. Rederive: of those, the rows some rule still derives
/// directly over the new state, the stratum's own rows being the old ones less the overdeleted. Insert: semi-naive
/// from those and the added reads, over that state.
fn dred(rules: &[&Rule], rels: &[usize], changes: &[Change], old: &[&dyn Src], new: &[&dyn Src], stats: &mut Stats) -> (Rows, Rows) {
    let own = |r: usize| rels.contains(&r);
    // Overdelete, over the old state.
    let mut del: BTreeMap<usize, HashSet<Vec<i64>>> = rels.iter().map(|&r| (r, HashSet::new())).collect();
    let mut wave: Rows = Rows::new();
    let old_has = |r: usize, h: &[i64]| old[r].contains(h);
    for rule in rules {
        for (i, l) in rule.body.iter().enumerate() {
            let (r, neg) = match l {
                L::A(r, _) => (*r, false),
                L::N(r, _) => (*r, true),
                L::Ne(..) => continue,
            };
            if own(r) {
                continue;
            }
            let lose = if neg { &changes[r].added } else { &changes[r].removed };
            if lose.is_empty() {
                continue;
            }
            let mut found = Vec::new();
            from_seed(rule, i, lose, old, stats, &mut |h| found.push(h));
            for h in found {
                if old_has(rule.head, &h) && del.get_mut(&rule.head).unwrap().insert(h.clone()) {
                    wave.entry(rule.head).or_default().push(h);
                }
            }
        }
    }
    while wave.values().any(|w| !w.is_empty()) {
        let mut next = Rows::new();
        for rule in rules {
            for (i, l) in rule.body.iter().enumerate() {
                let L::A(r, _) = l else { continue };
                let Some(rows) = wave.get(r).filter(|_| own(*r)) else { continue };
                let mut found = Vec::new();
                from_seed(rule, i, rows, old, stats, &mut |h| found.push(h));
                for h in found {
                    if old_has(rule.head, &h) && del.get_mut(&rule.head).unwrap().insert(h.clone()) {
                        next.entry(rule.head).or_default().push(h);
                    }
                }
            }
        }
        wave = next;
    }
    stats.candidates += del.values().map(|d| d.len() as u64).sum::<u64>();
    // Rederive, one pass over the new state with the stratum's rows the old less `del`: the overdeleted rows some
    // rule still derives directly. What they support comes back in the insert phase, as additions do.
    let mut plus: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
    let mut start = Rows::new();
    {
        let overlays: Vec<(usize, Overlay)> = rels.iter().map(|&r| (r, Overlay { base: old[r], minus: &del[&r], plus: &plus[&r] })).collect();
        let mut srcs = new.to_vec();
        for (r, o) in &overlays {
            srcs[*r] = o;
        }
        for &r in rels {
            for h in &del[&r] {
                if rules.iter().filter(|x| x.head == r).any(|x| derives(x, h, &srcs, stats)) {
                    start.entry(r).or_default().push(h.clone());
                }
            }
        }
        // Insert: what the added reads make over that state.
        for rule in rules {
            for (i, l) in rule.body.iter().enumerate() {
                let (r, neg) = match l {
                    L::A(r, _) => (*r, false),
                    L::N(r, _) => (*r, true),
                    L::Ne(..) => continue,
                };
                if own(r) {
                    continue;
                }
                let gain = if neg { &changes[r].removed } else { &changes[r].added };
                if gain.is_empty() {
                    continue;
                }
                from_seed(rule, i, gain, &srcs, stats, &mut |h| {
                    if !srcs[rule.head].contains(&h) {
                        start.entry(rule.head).or_default().push(h);
                    }
                });
            }
        }
    }
    let mut start2 = Rows::new();
    for (r, hs) in start {
        for h in hs {
            if plus.get_mut(&r).unwrap().insert(&h) {
                start2.entry(r).or_default().push(h);
            }
        }
    }
    // The semi-naive waves over overlays whose `plus` grows: one wave at a time.
    let mut delta = start2;
    while delta.values().any(|d| !d.is_empty()) {
        let mut next = Rows::new();
        let mut found_all: Vec<(usize, Vec<i64>)> = Vec::new();
        {
            let overlays: Vec<(usize, Overlay)> = rels.iter().map(|&r| (r, Overlay { base: old[r], minus: &del[&r], plus: &plus[&r] })).collect();
            let mut srcs = new.to_vec();
            for (r, o) in &overlays {
                srcs[*r] = o;
            }
            for rule in rules {
                for (i, l) in rule.body.iter().enumerate() {
                    let L::A(r, _) = l else { continue };
                    let Some(rows) = delta.get(r).filter(|_| own(*r)) else { continue };
                    from_seed(rule, i, rows, &srcs, stats, &mut |h| {
                        if !srcs[rule.head].contains(&h) {
                            found_all.push((rule.head, h));
                        }
                    });
                }
            }
        }
        for (r, h) in found_all {
            if plus.get_mut(&r).unwrap().insert(&h) {
                next.entry(r).or_default().push(h);
            }
        }
        delta = next;
    }
    // Kills: overdeleted and not back. Adds: in `plus` and not rows of the old state (a rederived row is one).
    let (mut kill, mut add) = (Rows::new(), Rows::new());
    for &r in rels {
        for h in &del[&r] {
            if !plus[&r].has(h) {
                kill.entry(r).or_default().push(h.clone());
            }
        }
        for h in &plus[&r].rows {
            if !del[&r].contains(h) && !old_has(r, h) {
                add.entry(r).or_default().push(h.clone());
            }
        }
    }
    (kill, add)
}

/// Whether the stratum is partitioned by its relations' first column: in every rule, the head's first argument is a
/// variable that is the first argument of every atom of the stratum's own relations. Then a key's rows depend only
/// on rows of the same key and on other strata.
fn partition_col(rules: &[&Rule], rels: &[usize]) -> bool {
    rules.iter().all(|r| match r.args.first() {
        Some(T::V(x)) => r.body.iter().all(|l| match l {
            L::A(a, args) | L::N(a, args) if rels.contains(a) => args.first() == Some(&T::V(*x)),
            _ => true,
        }),
        _ => false,
    })
}

/// A recursive stratum partitioned by its first column, from the deltas: the keys a changed read reaches (the heads'
/// first columns its rows make, over the old state for removed rows and over the new for added ones) are derived
/// again, each with its key bound, and diffed against the old state's rows of those keys. No other key is read.
fn by_partition(rules: &[&Rule], rels: &[usize], changes: &[Change], old: &[&dyn Src], new: &[&dyn Src], stats: &mut Stats) -> (Rows, Rows) {
    let own = |r: usize| rels.contains(&r);
    let mut keys: HashSet<i64> = HashSet::new();
    for rule in rules {
        for (i, l) in rule.body.iter().enumerate() {
            let (r, neg) = match l {
                L::A(r, _) => (*r, false),
                L::N(r, _) => (*r, true),
                L::Ne(..) => continue,
            };
            if own(r) {
                continue;
            }
            let (lose, gain) = if neg { (&changes[r].added, &changes[r].removed) } else { (&changes[r].removed, &changes[r].added) };
            // A seed's heads over the old state: the stratum's own atoms read the old state.
            from_seed(rule, i, lose, old, stats, &mut |h| _ = keys.insert(h[0]));
            // Over the new state the own atoms are not known yet; the old state's rows stand in. A key the change
            // reaches only through rows the edit adds is reached through an earlier key's rows, already a key here.
            from_seed(rule, i, gain, &mixed(old, new, rels), stats, &mut |h| _ = keys.insert(h[0]));
        }
    }
    stats.candidates += keys.len() as u64;
    let (mut kill, mut add) = (Rows::new(), Rows::new());
    for &k in &keys {
        let mut mems: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
        let mut start = Rows::new();
        for rule in rules.iter().filter(|r| !rels.iter().any(|&h| reads(r, h))) {
            let T::V(x) = rule.args[0] else { unreachable!() };
            let mut env = [None; 8];
            env[x] = Some(k);
            let mut found = Vec::new();
            solve(rule, (1 << rule.body.len()) - 1, &mut env, new, stats, &mut |e| {
                found.push(head_of(rule, e));
                true
            });
            for h in found {
                if mems.get_mut(&rule.head).unwrap().insert(&h) {
                    start.entry(rule.head).or_default().push(h);
                }
            }
        }
        fixpoint(rules, rels, new, &mut mems, Some(start), stats);
        for &r in rels {
            let mem = &mems[&r];
            let mut was = HashSet::new();
            old[r].probe(&[0], &[k], &mut |row| {
                if !mem.has(row) {
                    kill.entry(r).or_default().push(row.to_vec());
                }
                was.insert(row.to_vec());
                true
            });
            for row in &mem.rows {
                if !was.contains(row) {
                    add.entry(r).or_default().push(row.clone());
                }
            }
        }
    }
    (kill, add)
}

/// The new state for the other strata's relations and the old state's for the stratum's own.
fn mixed<'a>(old: &[&'a dyn Src], new: &[&'a dyn Src], rels: &[usize]) -> Vec<&'a dyn Src> {
    (0..NREL).map(|r| if rels.contains(&r) { old[r] } else { new[r] }).collect()
}

/// Each recursive stratum's rows and their levels: a base rule's rows 1, a row first derived in wave `k` level `k`.
type Levels = BTreeMap<usize, HashMap<Vec<i64>, u32>>;

/// The levels of the recursive strata of the state `old`, from scratch (outside the timed part: in a trace a column,
/// kept, 0364).
fn levels_of(old: &[&dyn Src], prog: &[Rule]) -> Levels {
    let mut out = Levels::new();
    let mut st = Stats::default();
    for s in 1..NSTRATA {
        let rels: Vec<usize> = in_stratum(s).collect();
        let rules: Vec<&Rule> = prog.iter().filter(|r| rels.contains(&r.head)).collect();
        if !rules.iter().any(|r| rels.iter().any(|&h| reads(r, h))) {
            continue;
        }
        let views: Vec<&dyn Src> = (0..NREL).map(|r| if RELS[r].stratum < s { old[r] } else { &MISSING as &dyn Src }).collect();
        let mut mems: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
        let mut lv: BTreeMap<usize, HashMap<Vec<i64>, u32>> = rels.iter().map(|&r| (r, HashMap::new())).collect();
        let mut delta = Rows::new();
        for rule in rules.iter().filter(|r| !rels.iter().any(|&h| reads(r, h))) {
            let mut found = Vec::new();
            solve(rule, (1 << rule.body.len()) - 1, &mut [None; 8], &views, &mut st, &mut |e| {
                found.push(head_of(rule, e));
                true
            });
            for h in found {
                if mems.get_mut(&rule.head).unwrap().insert(&h) {
                    lv.get_mut(&rule.head).unwrap().insert(h.clone(), 1);
                    delta.entry(rule.head).or_default().push(h);
                }
            }
        }
        let mut k = 1;
        while delta.values().any(|d| !d.is_empty()) {
            k += 1;
            let mut next = Rows::new();
            for rule in &rules {
                for (i, l) in rule.body.iter().enumerate() {
                    let L::A(r, _) = l else { continue };
                    let Some(rows) = delta.get(r).filter(|_| rels.contains(r)) else { continue };
                    let mut found = Vec::new();
                    {
                        let mut srcs = views.clone();
                        for (&m, mem) in mems.iter() {
                            srcs[m] = mem;
                        }
                        from_seed(rule, i, rows, &srcs, &mut st, &mut |h| found.push(h));
                    }
                    for h in found {
                        if mems.get_mut(&rule.head).unwrap().insert(&h) {
                            lv.get_mut(&rule.head).unwrap().insert(h.clone(), k);
                            next.entry(rule.head).or_default().push(h);
                        }
                    }
                }
            }
            delta = next;
        }
        out.extend(lv);
    }
    out
}

/// A stratum's own relation read below a level: its rows (less `minus`, plus `plus`) whose level is under `bound`.
struct Below<'a> {
    base: &'a dyn Src,
    minus: &'a HashSet<Vec<i64>>,
    plus: &'a Mem,
    lv: &'a HashMap<Vec<i64>, u32>,
    bound: &'a std::cell::Cell<u32>,
}

impl Below<'_> {
    fn level(&self, r: &[i64]) -> u32 {
        self.lv.get(r).copied().unwrap_or(u32::MAX)
    }
}

impl Src for Below<'_> {
    fn probe(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&[i64]) -> bool) -> bool {
        let b = self.bound.get();
        let minus = self.minus;
        self.base.probe(cols, key, &mut |r| minus.contains(r) || self.level(r) >= b || f(r))
            && self.plus.probe(cols, key, &mut |r| self.level(r) >= b || f(r))
    }
}

/// The level a derivation of `rule` under `env` gives: one more than its own atoms' highest (their rows rebuilt from
/// `env`), 1 when it reads none of them.
fn level_of(rule: &Rule, env: &[Option<i64>; 8], rels: &[usize], lv: &BTreeMap<usize, HashMap<Vec<i64>, u32>>) -> u32 {
    let mut top = 0;
    for l in &rule.body {
        if let L::A(r, args) = l
            && rels.contains(r)
        {
            let row: Vec<i64> = args.iter().map(|t| match t {
                T::V(v) => env[*v].unwrap(),
                T::W => panic!("a wildcard in a recursive atom: its row cannot be rebuilt"),
            }).collect();
            top = top.max(lv[r][&row]);
        }
    }
    top + 1
}

/// A recursive stratum by *levels, checked* (0090). Candidates: the old rows a removed read took part in, over the
/// old state. In level order, each survives when some rule derives it from rows of lower level that survive (and the
/// new state's other reads); a row that does not is killed, and the rows it took part in become candidates in turn.
/// Then the killed rows some rule derives at any level, and the added reads' heads, are inserted semi-naive, each at
/// one more than its derivation's highest level. Kept rows keep their levels.
fn by_levels(rules: &[&Rule], rels: &[usize], changes: &[Change], old: &[&dyn Src], new: &[&dyn Src], lv0: &Levels, stats: &mut Stats) -> (Rows, Rows) {
    let own = |r: usize| rels.contains(&r);
    let old_has = |r: usize, h: &[i64]| lv0[&r].contains_key(h);
    let mut lv: Levels = rels.iter().map(|&r| (r, lv0[&r].clone())).collect();
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(u32, usize, Vec<i64>)>> = Default::default();
    let mut seen: HashSet<(usize, Vec<i64>)> = HashSet::new();
    let mut push = |heap: &mut std::collections::BinaryHeap<_>, r: usize, h: Vec<i64>, lv: &Levels| {
        if old_has(r, &h) && seen.insert((r, h.clone())) {
            heap.push(std::cmp::Reverse((lv[&r][&h], r, h)));
        }
    };
    for rule in rules {
        for (i, l) in rule.body.iter().enumerate() {
            let (r, neg) = match l {
                L::A(r, _) => (*r, false),
                L::N(r, _) => (*r, true),
                L::Ne(..) => continue,
            };
            if own(r) {
                continue;
            }
            let lose = if neg { &changes[r].added } else { &changes[r].removed };
            let mut found = Vec::new();
            from_seed(rule, i, lose, old, stats, &mut |h| found.push(h));
            for h in found {
                push(&mut heap, rule.head, h, &lv);
            }
        }
    }
    let mut killed: BTreeMap<usize, HashSet<Vec<i64>>> = rels.iter().map(|&r| (r, HashSet::new())).collect();
    let empty: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
    let bound = std::cell::Cell::new(0u32);
    while let Some(std::cmp::Reverse((l, r, h))) = heap.pop() {
        stats.candidates += 1;
        let survives = {
            let belows: Vec<(usize, Below)> = rels.iter().map(|&x| (x, Below { base: old[x], minus: &killed[&x], plus: &empty[&x], lv: &lv[&x], bound: &bound })).collect();
            let mut srcs = new.to_vec();
            for (x, b) in &belows {
                srcs[*x] = b;
            }
            bound.set(l);
            rules.iter().filter(|x| x.head == r).any(|x| derives(x, &h, &srcs, stats))
        };
        if survives {
            continue;
        }
        killed.get_mut(&r).unwrap().insert(h.clone());
        for rule in rules {
            for (i, a) in rule.body.iter().enumerate() {
                if !matches!(a, L::A(x, _) if *x == r) {
                    continue;
                }
                let mut found = Vec::new();
                from_seed(rule, i, std::slice::from_ref(&h), old, stats, &mut |x| found.push(x));
                for x in found {
                    if !killed[&rule.head].contains(&x) {
                        push(&mut heap, rule.head, x, &lv);
                    }
                }
            }
        }
    }
    // Insert: the killed rows derivable at any level, and the added reads' heads, then semi-naive. A row's level is
    // one more than its derivation's highest.
    let mut plus: BTreeMap<usize, Mem> = rels.iter().map(|&r| (r, Mem::new(RELS[r].arity))).collect();
    for &r in rels {
        for h in &killed[&r] {
            lv.get_mut(&r).unwrap().remove(h);
        }
    }
    let mut wave: Vec<(usize, Vec<i64>, u32)> = Vec::new();
    {
        let overlays: Vec<(usize, Overlay)> = rels.iter().map(|&r| (r, Overlay { base: old[r], minus: &killed[&r], plus: &plus[&r] })).collect();
        let mut srcs = new.to_vec();
        for (r, o) in &overlays {
            srcs[*r] = o;
        }
        let all = |rule: &Rule| (1u32 << rule.body.len()) - 1;
        for &r in rels {
            for h in &killed[&r] {
                for rule in rules.iter().filter(|x| x.head == r) {
                    let mut env = [None; 8];
                    for (t, &x) in rule.args.iter().zip(h) {
                        if let T::V(v) = t {
                            env[*v] = Some(x);
                        }
                    }
                    let mut best = None::<u32>;
                    solve(rule, all(rule), &mut env, &srcs, stats, &mut |e| {
                        let l = level_of(rule, e, rels, &lv);
                        best = Some(best.map_or(l, |b| b.min(l)));
                        true
                    });
                    if let Some(l) = best {
                        wave.push((r, h.clone(), l));
                    }
                }
            }
        }
        for rule in rules {
            for (i, l) in rule.body.iter().enumerate() {
                let (r, neg) = match l {
                    L::A(r, _) => (*r, false),
                    L::N(r, _) => (*r, true),
                    L::Ne(..) => continue,
                };
                if own(r) {
                    continue;
                }
                let gain = if neg { &changes[r].removed } else { &changes[r].added };
                let L::A(_, args) = &rule.body[i] else { continue };
                for row in gain {
                    let mut env = [None; 8];
                    for (t, &x) in args.iter().zip(row) {
                        if let T::V(v) = t {
                            env[*v] = Some(x);
                        }
                    }
                    solve(rule, all(rule) & !(1 << i), &mut env, &srcs, stats, &mut |e| {
                        let h = head_of(rule, e);
                        if !srcs[rule.head].contains(&h) {
                            wave.push((rule.head, h, level_of(rule, e, rels, &lv)));
                        }
                        true
                    });
                }
            }
        }
    }
    let mut level_writes = 0u64;
    let mut delta = Rows::new();
    for (r, h, l) in wave {
        if plus.get_mut(&r).unwrap().insert(&h) {
            lv.get_mut(&r).unwrap().insert(h.clone(), l);
            level_writes += 1;
            delta.entry(r).or_default().push(h);
        }
    }
    while delta.values().any(|d| !d.is_empty()) {
        let mut found_all: Vec<(usize, Vec<i64>, u32)> = Vec::new();
        {
            let overlays: Vec<(usize, Overlay)> = rels.iter().map(|&r| (r, Overlay { base: old[r], minus: &killed[&r], plus: &plus[&r] })).collect();
            let mut srcs = new.to_vec();
            for (r, o) in &overlays {
                srcs[*r] = o;
            }
            for rule in rules {
                for (i, l) in rule.body.iter().enumerate() {
                    let L::A(r, args) = l else { continue };
                    let Some(rows) = delta.get(r).filter(|_| own(*r)) else { continue };
                    for row in rows {
                        let mut env = [None; 8];
                        for (t, &x) in args.iter().zip(row) {
                            if let T::V(v) = t {
                                env[*v] = Some(x);
                            }
                        }
                        solve(rule, ((1u32 << rule.body.len()) - 1) & !(1 << i), &mut env, &srcs, stats, &mut |e| {
                            let h = head_of(rule, e);
                            if !srcs[rule.head].contains(&h) {
                                found_all.push((rule.head, h, level_of(rule, e, rels, &lv)));
                            }
                            true
                        });
                    }
                }
            }
        }
        let mut next = Rows::new();
        for (r, h, l) in found_all {
            if plus.get_mut(&r).unwrap().insert(&h) {
                lv.get_mut(&r).unwrap().insert(h.clone(), l);
                level_writes += 1;
                next.entry(r).or_default().push(h);
            }
        }
        delta = next;
    }
    stats.level_writes += level_writes;
    let (mut kill, mut add) = (Rows::new(), Rows::new());
    for &r in rels {
        for h in &killed[&r] {
            if !plus[&r].has(h) {
                kill.entry(r).or_default().push(h.clone());
            }
        }
        for h in &plus[&r].rows {
            if !killed[&r].contains(h) && !old_has(r, h) {
                add.entry(r).or_default().push(h.clone());
            }
        }
    }
    (kill, add)
}

/// `MAINTAIN_EDGES=DIR`: `edge`'s rows of state `n` to `DIR/edge-<n>.tsv` (the cold state 00, then each edit's), for
/// counting yes/no/maybe on this closure (`scripts/profiling/o125/recursion/ynm_reach.py`).
fn dump_edges(rows: &[Vec<Vec<i64>>], n: usize) {
    let Ok(dir) = std::env::var("MAINTAIN_EDGES") else { return };
    let out: String = rows[EDGE].iter().map(|r| format!("{}\t{}\n", r[0], r[1])).collect();
    std::fs::write(format!("{dir}/edge-{n:02}.tsv"), out).expect("write the edges");
}

/// Each relation's rows of a derive in memory, sorted.
fn rows_of(mems: &[Mem]) -> Vec<Vec<Vec<i64>>> {
    mems.iter()
        .map(|m| {
            let mut rows = m.rows.clone();
            rows.sort();
            rows
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ndocs: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(300);
    let nedits: usize = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(8);
    let prog = program();
    let mut docs: Vec<Doc> = (0..ndocs).map(make_doc).collect();

    let mut st = Stats::default();
    let t = retired();
    let mut kept = Kept::new();
    let mems = derive(&prog, &docs, &mut st);
    // A stratum's traces a commit, as a run's: each trace's `consolidate` is about 20 launches of an evaluation's 200.
    let pairs: Pairs = mems.iter().enumerate().map(|(r, m)| (r, m.rows.iter().map(|row| (row.clone(), 1)).collect())).collect();
    for s in 0..NSTRATA {
        kept.commit(&in_stratum(s).collect::<Vec<_>>(), &pairs);
    }
    kept.end(&[None; NREL]);
    let cold_insn = retired() - t;
    dump_edges(&rows_of(&mems), 0);
    let sizes: Vec<String> = (0..NREL).map(|r| format!("{} {}", RELS[r].name, mems[r].rows.len())).collect();
    println!("{ndocs} documents; cold {:.1} M insn; rows: {}", cold_insn as f64 / 1e6, sizes.join(", "));

    let mut r = rng(11);
    let mut sum = [0u64; 5];
    println!("{:>4} {:>5} {:>10} {:>10} {:>10} {:>10} {:>10}  part: keys, rechecks, kills, adds; dred: overdeleted, rechecks; levels: candidates, level writes", "edit", "doc", "again M", "delta M", "+dred M", "+part M", "+levels M");
    for e in 1..=nedits + 1 {
        let d = (r() % ndocs) as usize;
        if e == nedits + 1 {
            // The big edit: a document's every definition removed (a module deleted), its importers' edges gone.
            docs[d].rows[0].clear();
            println!("     (a big edit: every definition of doc {d} removed)");
        } else {
            edit(&mut docs[d], d as u64, 1000 + e as u64);
        }
        let mut so = Stats::default();
        let want = rows_of(&derive(&prog, &docs, &mut so));
        dump_edges(&want, e);
        let lv = {
            let l = kept.launch();
            let table = l.table();
            let views = kept.states(&table, |_| true);
            levels_of(&srcs_of(&views), &prog)
        };
        let (insn, stats) = maintained(&mut kept, &prog, &docs, &[d], &lv);
        let got = kept.rows();
        for (i, (a, b)) in got.iter().zip(&want).enumerate() {
            assert!(a == b, "edit {e}: {} differs from the derive from scratch ({} rows, {} wanted)", RELS[i].name, a.len(), b.len());
        }
        for (s, x) in sum.iter_mut().zip(insn) {
            *s += x;
        }
        let m = |i: usize| insn[i] as f64 / 1e6;
        let (part, dred, levels) = (&stats[3], &stats[2], &stats[4]);
        println!("{e:>4} {d:>5} {:>10.2} {:>10.2} {:>10.2} {:>10.2} {:>10.2}  {}, {}, {}, {}; {}, {}; {}, {}", m(0), m(1), m(2), m(3), m(4), part.candidates, part.rechecks, part.kills, part.adds, dred.candidates, dred.rechecks, levels.candidates, levels.level_writes);
    }
    for (way, insn) in WAYS.iter().zip(sum) {
        println!("{way:>12?}: mean {:.2} M insn an edit's derived strata", insn as f64 / 1e6 / (nedits + 1) as f64);
    }
    let layers: Vec<String> = kept.layers().iter().enumerate().map(|(r, n)| format!("{} {n}", RELS[r].name)).collect();
    println!("layers after the roll-ups: {}", layers.join(", "));
    println!("checks: every edit, every way's change of every stratum equal, every relation equal to the derive from scratch; footprint {} MB", footprint() >> 20);
}
