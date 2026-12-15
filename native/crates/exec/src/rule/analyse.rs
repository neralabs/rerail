//! A rule's analyses over its plain steps (the Class Executor plan, S4b2b): what its plan is edited by before it runs
//! (the splits at the last ".", the concatenations' inverses that hold, the sums and copies no one reads, the scalars'
//! bags, the orders a ranged probe reads) and what is read by step (each step's range, the texts made only to be looked
//! up, the keys that name at most one row, the lookups). The symbols' and inputs' facts are read through `PlanFacts`.
//! Setfix applies the edits (`Edit`) to its plan and binds each index and bag (`setfix::analysed`).

use std::collections::{BTreeSet, HashMap};

use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::logic::analysis::{
    Decision, bags,
    scalars::{Expression as E, Scalar, unused_sum},
};

use super::{Key, ScalarKind, Src, Step, Term};

/// An edit of a plan's step, as setfix applies it (`steps::Edit`, its index and bag bound there).
#[derive(Clone, Debug)]
pub enum Edit {
    /// The step's evaluation is elided.
    Unused(usize, Decision),
    /// The scalar step's summaries are its bag's.
    Bag(usize, Bag),
    /// The step probes its input through its index's order on its key then column `col` (`index_then`).
    Index(usize, usize),
    /// The split is at the last "." alone.
    Last(usize),
}

/// A scalar step's bag (`Edit::Bag`): its group columns, its tests, its value column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bag {
    pub columns: Vector<usize>,
    pub tests: Vec<(usize, usize)>,
    pub value: Option<usize>,
}

/// A view's facts an analysis reads (`PlanFacts::view`).
#[derive(Clone, Copy, Debug)]
pub struct ViewFacts {
    /// Neither its constants nor an id list filter it.
    pub whole: bool,
    /// Its source reads rows by their own id in batches, and its columns and constants fit a batch's read.
    pub own_batch: bool,
}

/// The facts the analyses read beyond the steps: the symbols' and the inputs'.
pub trait PlanFacts {
    /// Whether constant `c` is the text "." (and the empty text, `is_empty`).
    fn is_dot(&self, c: i64) -> bool;
    fn is_empty(&self, c: i64) -> bool;
    /// Input `n`'s view, where it is one.
    fn view(&self, n: usize) -> Option<ViewFacts>;
    /// Whether input `n`'s view's source reads its rows by their own id in the view's column `c`.
    fn reads_own(&self, n: usize, c: usize) -> bool;
    /// Whether input `n`'s view's source states its column `c` has at most one row a value.
    fn keys_rows(&self, n: usize, c: usize) -> bool;
    /// Whether input `n`'s view's source states `keys` name at most one row together (its constants with them).
    fn names_one_row(&self, n: usize, keys: &[(usize, Key)]) -> bool;
    /// Whether step `i`'s key (an input's, read through its index) has at most one live row a value, measured.
    fn measured_one(&self, i: usize) -> bool;
    /// Whether step `i`'s index can be read as its order on its key then a range's column: ordered, or keyless, and
    /// no such order yet.
    fn orders_then(&self, i: usize) -> bool;
}

/// t50 step 7: a split whose second part a later step requires to hold no "." (`split_dot`'s `!contains(x, ".")`) is
/// the split at the last "." (`Step::Split::last`): one split a row in place of one at every ".", and the test, true
/// by construction, is unused. The rows that go on are the same whoever else reads the part (`rf_via_import`'s
/// `$q = @cat($m, $x), @contains($x, ".") = 0, rf_imported($m, $x, $t)`: 76 splits of 22 names, 22 passing) or holds
/// it (the head). Where the part is read nowhere else it is not interned either (`probes`), so a walk up a dotted
/// name's prefixes makes no symbol a step but the prefix its row holds.
pub fn last_splits(steps: &[Step], f: &impl PlanFacts) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (i, st) in steps.iter().enumerate() {
        let Step::Split { b: Some(sb), last: false, .. } = st else { continue };
        let sb = *sb;
        let test = (i + 1..steps.len()).find(|&j| matches!(&steps[j], Step::Test { op, s: Key::Slot(s), p: Key::Const(dot), want: false, .. }
            if op.as_str() == "contains" && *s == sb && f.is_dot(*dot)));
        let Some(j) = test else { continue };
        edits.push(Edit::Last(i));
        edits.push(Edit::Unused(j, Decision::new(true, "a split at its last \".\" leaves none in its second part")));
    }
    edits
}

/// A text's parts as `str_concat` steps made it (`made`: each slot a concatenation bound or tested before), the empty
/// constants left out: a slot no concatenation made is its own part.
fn concat_parts_of(k: Key, made: &HashMap<usize, Vec<Key>>, f: &impl PlanFacts) -> Vec<Key> {
    match k {
        Key::Slot(x) => made.get(&x).cloned().unwrap_or_else(|| vec![k]),
        Key::Const(c) if f.is_empty(c) => Vec::new(),
        Key::Const(_) => vec![k],
    }
}

/// The concatenation inverses (`simplify::ConcatInverses`) a plan reaches with their part bound: `$x =
/// @str_between($v, before, after)` tested where `$v` is the concatenation of `before`, `$x` and `after`, as a
/// `str_concat` step before it bound or tested it. It holds of every row there, by construction (the inverse is for
/// the plan that reaches `$v` first), and is unused. Each one read the text it tests as a whole, two per dotted name:
/// `rf_method`, `rf_super_method` and `reach_edges` had no device form for it, and the CPU walk spent about a quarter
/// of its time a row on them (2026-11-29).
pub fn implied_inverses(steps: &[Step], f: &impl PlanFacts) -> Vec<Edit> {
    let mut made: HashMap<usize, Vec<Key>> = HashMap::default();
    let mut edits = Vec::new();
    for (i, st) in steps.iter().enumerate() {
        // A concatenation step of the plan's own (`Step::Cat`), as a `str_concat` call is.
        if let Step::Cat { a, b, out, bind: true } = st {
            let mut parts = concat_parts_of(*a, &made, f);
            parts.extend(concat_parts_of(*b, &made, f));
            made.insert(*out, parts);
            continue;
        }
        let Step::Func { name, args, out, bind, .. } = st else { continue };
        match (name.as_str(), &args[..]) {
            ("str_concat", [a, b]) => {
                let mut parts = concat_parts_of(*a, &made, f);
                parts.extend(concat_parts_of(*b, &made, f));
                made.insert(*out, parts);
            }
            ("str_between", [Key::Slot(v), before, after]) if !*bind => {
                let Some(whole) = made.get(v) else { continue };
                // The part it tests by its own parts too where a concatenation made it (`inventory`'s `$q = $c ++ "." ++
                // $name`, then `$id = $m ++ "::" ++ $q`): concatenation is associative, so the same parts are the same
                // text whichever way they were grouped.
                let mut parts = concat_parts_of(*before, &made, f);
                parts.extend(concat_parts_of(Key::Slot(*out), &made, f));
                parts.extend(concat_parts_of(*after, &made, f));
                if parts == *whole {
                    edits.push(Edit::Unused(i, Decision::new(true, "a concatenation's inverse tested where the concatenation of its part made the text")));
                }
            }
            _ => {}
        }
    }
    edits
}

/// The sums and slot copies no one reads (preserving lazy scalar range checks where a binding has no observable use):
/// each one's step and the proof that eliding it observes nothing.
pub fn sums(steps: &[Step], head: &[Term]) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut live = BTreeSet::new();
    for term in head {
        match term {
            Term::Slot(s) => {
                live.insert(*s);
            }
            Term::Cat(a, b) => {
                live.extend([*a, *b]);
            }
            Term::Const(_) => {}
        }
    }
    for (position, step) in steps.iter().enumerate().rev() {
        let proof = match step {
            Step::Scalar { kind: ScalarKind::Sum, out, bind, .. } => Some(unused_sum(!*bind, live.contains(out))),
            Step::Let { a, .. } if !live.contains(a) => Some(Decision::new(true, "An unused slot copy introduces no observation of its input")),
            // A concatenation is made of any two texts: one no step reads tests nothing (the parts of an implied
            // inverse, `implied_inverses`), a plan's own (`Step::Cat`) or a call's.
            Step::Cat { out, bind: true, .. } if !live.contains(out) => Some(Decision::new(true, "An unread concatenation introduces no observation of its parts")),
            Step::Func { name, out, bind: true, .. } if name.as_str() == "str_concat" && !live.contains(out) => {
                Some(Decision::new(true, "An unread concatenation introduces no observation of its parts"))
            }
            _ => None,
        };
        if let Some(proof) = proof.filter(|p| p.proven) {
            rerail_prof::code_rule_dsl::logic::profile::decision("native scalar use", || serde_json::json!({"step":position,"proof":proof}).to_string());
            edits.push(Edit::Unused(position, proof));
            continue;
        }
        let mut read = |key: &Key| {
            if let Key::Slot(s) = key {
                live.insert(*s);
            }
        };
        match step {
            Step::Atom { keys, .. } => {
                for (_, k) in keys {
                    read(k);
                }
            }
            Step::Scalar { keys, out, bind, bound, .. } => {
                for (_, k) in keys {
                    read(k);
                }
                if let Some((b, _)) = bound {
                    read(b);
                }
                if !*bind {
                    read(&Key::Slot(*out));
                }
            }
            Step::StrJoin { keys, out, bind, .. } => {
                for (_, k) in keys {
                    read(k);
                }
                if !*bind {
                    read(&Key::Slot(*out));
                }
            }
            Step::Cat { a, b, out, bind } => {
                read(a);
                read(b);
                if !*bind {
                    read(&Key::Slot(*out));
                }
            }
            Step::Split { whole, a, b, ka, kb, .. } => {
                read(whole);
                if a.is_none() {
                    read(ka);
                }
                if b.is_none() {
                    read(kb);
                }
            }
            Step::Eq { a, b } | Step::Ne { a, b } | Step::Lt { a, b, .. } | Step::Doc { a, b, .. } => {
                read(a);
                read(b);
            }
            Step::Let { b, .. } => read(b),
            Step::Func { args, out, bind, .. } => {
                for k in args {
                    read(k);
                }
                if !*bind {
                    read(&Key::Slot(*out));
                }
            }
            Step::DocOf { n, out, bind } => {
                read(n);
                if !*bind {
                    read(&Key::Slot(*out));
                }
            }
            Step::Test { s, p, .. } => {
                read(s);
                read(p);
            }
            Step::In { a, .. } => read(a),
            Step::Unused { .. } => {}
        }
    }
    edits
}

/// Each scalar step's bag, by the same proof SQL's uses (`Edit::Bag`): physical steps adapted to SQL's bag proof, a
/// lookup's slots local to its consumer.
pub fn bags(steps: &[Step]) -> Vec<Edit> {
    let mut previous = BTreeSet::new();
    let mut positions = Vec::new();
    let mut inputs = Vec::new();
    for (step, s) in steps.iter().enumerate() {
        match s {
            Step::Func { out, .. } | Step::Cat { out, .. } | Step::DocOf { out, .. } | Step::StrJoin { out, .. } => {
                previous.insert(*out);
            }
            Step::Split { a, b, .. } => {
                previous.extend(a.iter().chain(b).copied());
            }
            Step::Let { a, b: Key::Slot(b) } if previous.contains(b) => {
                previous.insert(*a);
            }
            // A bounded min or max (decision 0511) depends on its probe's bound: it shares no bag.
            Step::Scalar { bound: Some(_), out, .. } => {
                previous.insert(*out);
                continue;
            }
            _ => {}
        }
        let Step::Scalar { src, keys, tests, col, kind, out, .. } = s else { continue };
        // An input by its number in the rule: one object, as its steps first read it.
        let source = match src {
            Src::In(n) => format!("input:{n}"),
            Src::Full(r) | Src::FullMulti(r, _) => format!("full:{r}"),
            Src::Delta(r) => format!("delta:{r}"),
        };
        let dependent = keys.iter().any(|(_, k)| matches!(k, Key::Slot(s) if previous.contains(s)));
        previous.insert(*out);
        positions.push(step);
        inputs.push((
            bags::Site { rule: 0, head: "native join".into(), scalar: step },
            Scalar {
                kind: *kind,
                source,
                keys: keys.iter().map(|(c, _)| E::Column(*c)).collect(),
                lookup: keys.iter().map(|(_, k)| match k {
                    Key::Slot(s) => E::Column(*s),
                    Key::Const(v) => E::Integer(*v),
                }).collect(),
                predicates: tests.iter().map(|(a, b)| E::Apply("=".into(), vec![E::Column(*a), E::Column(*b)])).collect(),
                value: col.map_or(E::Integer(1), E::Column),
                dependent,
                non_null: true,
            },
        ));
    }
    let analysis = bags::analyze(inputs);
    let mut edits = Vec::new();
    for family in &analysis.bags.families {
        if !analysis.bags.inputs[family.witness].same_bag(&analysis.bags.inputs[family.witness]).proven {
            continue;
        }
        let value = match analysis.bags.inputs[family.witness].value {
            E::Column(c) => Some(c),
            _ => None,
        };
        for &member in &family.members {
            if let Step::Scalar { keys, tests, .. } = &steps[positions[member]] {
                edits.push(Edit::Bag(positions[member], Bag { columns: keys.iter().map(|(c, _)| *c).collect(), tests: tests.clone(), value }));
            }
        }
    }
    rerail_prof::code_rule_dsl::logic::profile::decision("native scalar summaries", || {
        serde_json::json!({
            "analysis": analysis,
            "execution": "One count, exact sum and extrema fold per demanded bag and lookup key; pure compatible consumers reuse it",
            "storage_boundary": "Immutable input object, or component row count and visible delta range; dependent consumers do not reuse summaries",
            "sum_range_check": "At each scalar use, after exact accumulation",
        })
        .to_string()
    });
    edits
}

/// A probed atom's range of one column (`ranges`): its ends, each a key and whether it is in the range; `doc`, the
/// nodes of the document its low end names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ranged {
    pub col: usize,
    pub lo: Option<(Key, bool)>,
    pub hi: Option<(Key, bool)>,
    pub doc: bool,
}

rerail_section::plain_archive!(Ranged);

/// Per step, a positive probed atom's range (`Ranged`): `line($p, $l, _)` probed by `$p`, then `$l > $a, $l < $b`
/// with `$a` and `$b` bound before it, reads only the rows of `$p` between them where an order of `line` holds `$l`
/// after `$p`. The comparisons stay as filters: a range read only narrows the candidates. A zero count's helper over
/// the lines between a decorator and a later def read each pair's file's every line.
pub fn ranges(steps: &[Step]) -> Vec<Option<Ranged>> {
    ranges_from(steps, &[])
}

/// `ranges`, with the slots in `bound` bound before the first step (a rest whose first step was taken off, its row's).
pub fn ranges_from(steps: &[Step], bound: &[usize]) -> Vec<Option<Ranged>> {
    let mut before: Vector<usize> = bound.iter().copied().collect();
    steps.iter().enumerate().map(|(i, st)| {
        let r = match st {
            // A first scan of an input (no key) too, where its rows are in the column's order.
            Step::Atom { neg: false, keys, binds, src, .. } if !keys.is_empty() || !matches!(src, Src::FullMulti(..)) => {
                let known = |k: &Key| match *k { Key::Const(_) => true, Key::Slot(s) => before.contains(&s) };
                let mut found: Option<Ranged> = None;
                for later in &steps[i + 1..] {
                    // `docof` of a column this atom binds, tested against a document bound before it: the column's
                    // range is the document's nodes (`Ranged::doc`). A mode line's `docof($n, $d)`, `$d` bound, then
                    // `qn($n, $q)`, read every node of `$d` to probe `qn` by each (433 of a move's 15 reach rows'
                    // documents, for 50 of `qn`'s rows).
                    if let Step::DocOf { out, n: Key::Slot(x), bind: false } = later
                        && before.contains(out)
                        && found.is_none()
                        && let Some(&(col, _)) = binds.iter().find(|&&(_, s)| s == *x)
                    {
                        found = Some(Ranged { col, lo: Some((Key::Slot(*out), true)), hi: Some((Key::Slot(*out), false)), doc: true });
                        continue;
                    }
                    let Step::Lt { a, b, or_eq } = later else { continue };
                    // `a < b`: a bound slot below the column is its lower end, above it its upper end.
                    let (col, end, upper) = match (a, b) {
                        (Key::Slot(x), y) if known(y) => match binds.iter().find(|&&(_, s)| s == *x) { Some(&(c, _)) => (c, *y, true), None => continue },
                        (y, Key::Slot(x)) if known(y) => match binds.iter().find(|&&(_, s)| s == *x) { Some(&(c, _)) => (c, *y, false), None => continue },
                        _ => continue,
                    };
                    let r = found.get_or_insert(Ranged { col, lo: None, hi: None, doc: false });
                    if r.col != col || r.doc { continue; }
                    let slot = if upper { &mut r.hi } else { &mut r.lo };
                    if slot.is_none() { *slot = Some((end, *or_eq)); }
                }
                found
            }
            // A bounded min or max (decision 0511) of a keyed group: its bound is the range of its value column, read
            // as a ranged probe's where its index orders a key's rows by that column after the keys (`index_then`);
            // its extreme is then at an end of each run. rf_fn_seen's latest binding before a read folded its whole
            // scope's bindings for each of 886,905 reads, 1.1 s.
            Step::Scalar { keys, col: Some(c), kind, bound: Some((limit, strict)), .. } if !keys.is_empty() && matches!(kind, ScalarKind::Max | ScalarKind::Min) => {
                let end = Some((*limit, !*strict));
                Some(if *kind == ScalarKind::Max { Ranged { col: *c, lo: None, hi: end, doc: false } } else { Ranged { col: *c, lo: end, hi: None, doc: false } })
            }
            _ => None,
        };
        before.extend(super::bound_by(st));
        r
    }).collect()
}

/// A ranged probe of a derived input reads the order on its key then the range's column (`Edit::Index`, its index's
/// `index_then`), where its index can be read so (`PlanFacts::orders_then`).
pub fn ordered(steps: &[Step], ranges: &[Option<Ranged>], f: &impl PlanFacts) -> Vec<Edit> {
    steps.iter().zip(ranges).enumerate().filter_map(|(i, (st, r))| match (st, r) {
        (Step::Atom { src: Src::In(_), .. } | Step::Scalar { src: Src::In(_), .. }, Some(r)) => f.orders_then(i).then_some(Edit::Index(i, r.col)),
        _ => None,
    }).collect()
}

/// The design's S5, as setfix's `back_at_extreme`: step `i` is a least or a most of column `c` over a group, bound to
/// slot `out` (bounded, or with no bag), and step `i + 1` joins the same relation (`same`) back at it: positive,
/// keyed by the group's keys and `c` at `out`, its rows tested by all of the group's tests. That step's rows are then
/// the group's rows at the extreme, which step `i` read already.
pub fn back_at_extreme(steps: &[Step], i: usize, same: &dyn Fn(&Src, &Src) -> bool) -> bool {
    let (Some(Step::Scalar { src, keys, tests, col: Some(c), kind, out, bag, bound, .. }), Some(Step::Atom { src: s2, neg: false, keys: k2, tests: t2, .. })) = (steps.get(i), steps.get(i + 1)) else { return false };
    if !matches!(kind, ScalarKind::Max | ScalarKind::Min) || (bound.is_none() && *bag) {
        return false;
    }
    same(src, s2)
        && k2.iter().any(|(kc, k)| kc == c && *k == Key::Slot(*out))
        && keys.iter().all(|(kc, k)| k2.iter().any(|(c2, k2)| c2 == kc && k == k2))
        && tests.iter().all(|t| t2.contains(t))
}

/// Read by `probes`: a text looked up only (`PROBE_OUT`; a split's parts, `PROBE_A`, `PROBE_B`).
pub const PROBE_OUT: u8 = 1;
pub const PROBE_A: u8 = 2;
pub const PROBE_B: u8 = 4;
/// Read by nothing (`UNREAD_OUT`, `_A`, `_B`): the text must exist (a function's NULL ends the branch) but needs no
/// atom, nor a lookup: the slot holds 0. `match("(?<m>…): *(?<rest>.*)", l)` binds `rest` for no reader.
pub const UNREAD_OUT: u8 = 8;
pub const UNREAD_A: u8 = 16;
pub const UNREAD_B: u8 = 32;
/// Read only as text (decision 0228): every later reader is a `cat`'s part or a text function's text argument, so
/// the text is held in the join's scratch for its branch, as the device holds one in its arena, and needs no atom.
/// The findings' JSON is one text of thirty pieces: each piece was an atom.
pub const TEXT_OUT: u8 = 64;

/// Which texts the steps make only to look them up: a `@dot`, a text function's result or a split's part whose slot no
/// head reads, and every later step reads only as a key of a positive atom. Such a text needs no atom of its own: one
/// with no atom (found as interning finds one, none made) is in no row, and the join's branch ends there. Interned
/// instead, every split of every qualified name and every `@dot` probe was a new atom (12.7 M over PostHog, 789 MB in
/// the store). A step that tests its result against a bound slot (`bind: false`) probes whatever reads the slot: a
/// text that is no atom is no bound slot's value.
pub fn probes(steps: &[Step], out: &[Term]) -> Vec<u8> {
    let in_head = |x: usize| out.iter().any(|t| match t { Term::Slot(s) => *s == x, Term::Cat(a, b) => *a == x || *b == x, Term::Const(_) => false });
    // `unread`, `probe` or 0 by what reads slot `x` after step `from`. A positive atom reads a slot only as a key
    // (`mentions`); any other reader (a test of its name, a negative atom, which must see a miss as "no row") needs it.
    let use_of = |from: usize, x: usize, unread: u8, probe: u8| {
        if in_head(x) {
            return 0;
        }
        let mut readers = steps[from + 1..].iter().filter(|step| step.mentions(x)).peekable();
        if readers.peek().is_none() {
            return unread;
        }
        if readers.all(|step| matches!(step, Step::Atom { neg: false, .. })) { probe } else { 0 }
    };
    // Whether every reader of slot `x` after step `from` reads it as text alone (`TEXT_OUT`).
    let as_text = |from: usize, x: usize| {
        let me = |k: &Key| matches!(k, Key::Slot(s) if *s == x);
        let mut readers = steps[from + 1..].iter().filter(|step| step.mentions(x)).peekable();
        !in_head(x) && readers.peek().is_some() && readers.all(|step| match step {
            Step::Cat { out, a, b, .. } => *out != x && (me(a) || me(b)),
            Step::Func { kinds, args, out, .. } => *out != x && args.iter().zip(kinds.iter()).all(|(a, k)| !me(a) || *k == super::Of::Text),
            _ => false,
        })
    };
    steps.iter().enumerate().map(|(i, step)| match step {
        Step::Cat { bind: false, .. } | Step::Func { bind: false, .. } => PROBE_OUT,
        Step::Cat { out, bind: true, .. } | Step::Func { out, bind: true, .. } if as_text(i, *out) => TEXT_OUT,
        Step::Cat { out, bind: true, .. } | Step::Func { out, bind: true, .. } => use_of(i, *out, UNREAD_OUT, PROBE_OUT),
        Step::Split { a, b, .. } => a.map_or(0, |x| use_of(i, x, UNREAD_A, PROBE_A)) | b.map_or(0, |x| use_of(i, x, UNREAD_B, PROBE_B)),
        _ => 0,
    }).collect()
}

/// Why step `i`'s key names at most one row, or `None` (a component's relation, or no such key known):
/// - every column bound, or none bound in a negation (a test: one answer, whether its row is there);
/// - a view's column whose rows the source reads by their own id (`reads_own`), or that it states has at most one row
///   a value (`keys_rows`: `docof(n, d)` by `n`), bound; or columns it states name one row together
///   (`names_one_row`: `child(p, c, 0)` by `p` and the place);
/// - a derived input's key whose every value has at most one live row, measured (`measured_one`).
pub fn at_most_one(steps: &[Step], i: usize, f: &impl PlanFacts) -> Option<&'static str> {
    let Some(Step::Atom { src: Src::In(n), keys, binds, neg, .. }) = steps.get(i) else { return None };
    if binds.is_empty() || *neg {
        return Some("a test");
    }
    let slot = |k: Key| matches!(k, Key::Slot(_));
    match f.view(*n) {
        Some(v) => ((v.whole && keys.iter().any(|&(c, k)| slot(k) && (f.reads_own(*n, c) || f.keys_rows(*n, c))))
            || (keys.iter().any(|&(_, k)| slot(k)) && f.names_one_row(*n, keys)))
            .then_some("a view's key"),
        None => f.measured_one(i).then_some("measured"),
    }
}

/// Per step, whether it is a lookup, not ranged: its rows are one row, a value computed from the key, not a loop over
/// candidates. A fused chunk reads its rows' with the chunk's others as computed columns, and no lookup starts a fused
/// scan. `RERAIL_LOOKUPS=off` (a measurement aid, the run's setting) makes none. Three kinds:
/// - an atom of a view whose source reads its rows by their own id in a column the step's keys bind (`reads_own`): a
///   chunk reads them as one batch, and the walk batches it as any node read;
/// - an atom of a view whose keys name at most one row together (`names_one_row`: `child(p, c, 0)` by its parent and
///   place), one bound, that binds columns: a chunk asks it a row at a time, the walk probes it;
/// - an atom of a derived input whose key names at most one row (`one`, measured) and that binds columns: a chunk asks
///   it at once by the key's value-keyed index, and the walk probes it.
pub fn lookups(steps: &[Step], ranges: &[Option<Ranged>], one: &[bool], f: &impl PlanFacts) -> Vec<bool> {
    let on = rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LOOKUPS").map_or(true, |v| v != "off"));
    steps.iter().enumerate().map(|(i, st)| {
        let Step::Atom { src: Src::In(n), keys, binds, neg, .. } = st else { return false };
        on && ranges.get(i).is_none_or(Option::is_none) && match f.view(*n) {
            Some(v) => (v.own_batch && keys.iter().any(|&(c, k)| matches!(k, Key::Slot(_)) && f.reads_own(*n, c)))
                || (!binds.is_empty() && !*neg && keys.iter().any(|&(_, k)| matches!(k, Key::Slot(_))) && f.names_one_row(*n, keys)),
            None => !binds.is_empty() && !*neg && one.get(i).copied().unwrap_or(false),
        }
    }).collect()
}
