//! The order a relation's rows arrive in (the design "Planned Row Orders", AD-005): a property of the writer
//! that makes them, carried from the order of what it reads, noted where the rows land (`runs::Sorted`), and read by
//! the plans of the relation's readers. No writer sorts its rows or scans them to find their order.

use crate::spec::{Arg, HeadTok, JoinItem, JoinSpec, Source, Tok};

/// How many runs a relation's rows arrive in, each in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Runs {
    /// One run: every row in the order.
    One,
    /// A run a wave (a recursion's depths: each depth's rows made from the last depth's, in their order).
    PerWave,
    /// A run a part of what it read (a writer reading several runs, or several writers' rows).
    Many,
    /// Each run of the first atom's rows cut where its leading column's node passes to a document whose key is below
    /// the last's (`of_join_documents`), so that the node's document is one value in a run, or rises with the node.
    Documents,
}

/// The order rows arrive in: on `cols` in turn (ascending, ties allowed; one column at least: there is no value for
/// none, and a writer whose rows carry no order has none, `None`, its plan writing them sorted), in `runs`. `fixed`: columns one value in
/// every row (a head's constant, a slot bound before the walk), in order wherever they stand in an order. `deps`:
/// columns each a function of others (an aggregate's value of its group, a call's of its arguments, a column
/// repeating another), one value among rows equal on those, so in order wherever they stand after them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Arrives {
    pub cols: Vec<usize>,
    pub runs: Runs,
    pub fixed: Vec<usize>,
    pub deps: Vec<(usize, Vec<usize>)>,
}

impl Arrives {
    /// The order a writer's rows arrive in when each is made from a row of this order, column `c` of it becoming the
    /// writer's column `to(c)` (`None`: not carried). Rows made from rows in order lie in order on the columns carried
    /// from the order's leading columns, up to the first that is not; a writer's rows from one read row are
    /// contiguous, so ties keep the read rows' order. The runs are the read rows'.
    /// `None`: no column of the order's leading ones is carried.
    pub fn carried(&self, to: impl Fn(usize) -> Option<usize>) -> Option<Arrives> {
        let cols = carried(&self.cols, &to);
        if cols.is_empty() {
            return None;
        }
        let deps = self.deps.iter().filter_map(|(c, on)| Some((to(*c)?, on.iter().map(|&d| to(d)).collect::<Option<Vec<_>>>()?))).collect();
        Some(Arrives { cols, runs: self.runs, fixed: self.fixed.iter().filter_map(|&c| to(c)).collect(), deps })
    }

    /// In order on `cols` alone, one run: `None` where `cols` names none.
    pub fn on(cols: &[usize]) -> Option<Arrives> {
        (!cols.is_empty()).then(|| Arrives { cols: cols.to_vec(), runs: Runs::One, fixed: Vec::new(), deps: Vec::new() })
    }

    /// Whether each run's rows lie in order on `want` (its columns in turn): `want`'s columns are the order's leading
    /// ones, each fixed column anywhere, and each column a function of others (`deps`) anywhere after those. A fixed
    /// column in the order is passed over: one value in a run, it orders nothing.
    pub fn holds(&self, want: &[usize]) -> bool {
        let cols: Vec<usize> = self.cols.iter().copied().filter(|c| !self.fixed.contains(c)).collect();
        let mut at = 0;
        for (i, c) in want.iter().enumerate() {
            if self.fixed.contains(c) {
                continue;
            }
            if cols.get(at) == Some(c) {
                at += 1;
                continue;
            }
            match self.deps.iter().find(|(d, _)| d == c) {
                Some((_, on)) if on.iter().all(|x| want[..i].contains(x)) => {}
                _ => return false,
            }
        }
        true
    }
}

/// The order a join's head rows arrive in, derived from its plan (step 2 of "Planned Row Orders"): its items walked
/// in plan order, a nested loop, each binding of the items before an item extended by that item's rows in the order
/// they come in.
///
/// `input(item, source, keyed)`: the order an atom's rows come in, its columns `keyed` bound (by a constant or a
/// slot bound before it): for the first atom, the scan's (`keyed` its constants); for a later one, the order of one
/// probe's rows (the probed index's columns past its key). `None`: in no order known.
///
/// The bindings lie in order on the slots the atoms bound in turn: the first atom's order, carried through its
/// arguments up to its first column it does not bind (a wildcard, an aggregate's own), then a later atom's order
/// after it while every slot bound so far is in the order or made from slots in it (a call's, a copy's, an
/// aggregate's value), so that bindings equal on the order are equal throughout and the later atom's rows order
/// their ties. Filters keep the order. The head's rows lie in the order carried through its terms
/// (`carried`); its constants and the slots bound before the walk (`pre`) are fixed. `skip`: an item left out (a
/// driver's atom whose slots are in `pre`). The runs are the first atom's.
///
/// `regroup(item)`: the slot an item's bindings are put in order by before it, a batch at a time (the walk's keyed
/// batch, decision 0706 E5: its key's first slot, ties in the order they came). The bindings then lie in order on
/// that slot, then on the order they came in where that was one run (a batch is a stretch of it), each batch a run.
///
/// `None`: the head's rows carry no order (no head, or none of its columns in the order's lead).
pub fn of_join(spec: &JoinSpec, pre: &[usize], skip: Option<usize>, input: &mut dyn FnMut(usize, &Source, &[usize]) -> Option<Arrives>,
               regroup: &mut dyn FnMut(usize) -> Option<usize>) -> Option<Arrives> {
    of_join_in(spec, pre, skip, input, regroup, false, None).head()
}

/// Whether the keyed read at item `item`, of an order whose key columns are `key` in turn (its planned order's), reads
/// its keys in that order as its bindings arrive (`of_join`'s walk, stopped before the item): in one run (a run a wave:
/// a class run reads one wave's), led by the slots the key's columns hold, in turn, a constant's column or a fixed
/// slot's passed over (one value), one slot at least. A read so is `Merge<KeyLed>`: its order walked forward once,
/// not searched a key at a time (the Class Executor plan, S4c-r2).
pub fn merges(spec: &JoinSpec, pre: &[usize], skip: Option<usize>, input: &mut dyn FnMut(usize, &Source, &[usize]) -> Option<Arrives>,
              regroup: &mut dyn FnMut(usize) -> Option<usize>, item: usize, key: &[usize]) -> bool {
    let Walked::Before { order, runs, fixed, same } = of_join_in(spec, pre, skip, input, regroup, false, Some(item)) else { return false };
    if !matches!(runs, Some(Runs::One | Runs::PerWave)) {
        return false;
    }
    let Some(JoinItem::Atom { args, .. }) = spec.items.get(item) else { return false };
    let root = |mut s: usize| {
        while let Some(&t) = same.get(&s) {
            s = t;
        }
        s
    };
    let order: Vec<usize> = order.into_iter().filter(|s| !fixed.contains(s)).collect();
    let mut at = 0;
    for &c in key {
        match args.get(c) {
            Some(Arg::Tok(Tok::Int(_) | Tok::Sym(_))) => {}
            Some(Arg::Tok(Tok::Slot(s))) if fixed.contains(&root(*s)) => {}
            Some(Arg::Tok(Tok::Slot(s))) if order.get(at) == Some(&root(*s)) => at += 1,
            _ => return false,
        }
    }
    at > 0
}

/// Where a join's walk ended (`of_join_in`): its head's order, or, stopped before an item, the bindings' order then
/// (slots, each a root of its copies `same`), their runs (`None`: no atom read yet) and the slots fixed.
enum Walked {
    Head(Option<Arrives>),
    Before { order: Vec<usize>, runs: Option<Runs>, fixed: std::collections::HashSet<usize>, same: std::collections::HashMap<usize, usize> },
}

impl Walked {
    fn head(self) -> Option<Arrives> {
        match self {
            Walked::Head(a) => a,
            Walked::Before { .. } => unreachable!("a walk stopped before no item"),
        }
    }
}

/// `of_join` where each run of the first atom's rows is cut where the node its leading column holds passes to a document
/// whose key is below the last's (`Runs::Documents`): a document's nodes are one range of cells (`Cells::range`,
/// decision 0724 §9), so a run in order on a node holds each document's rows back to back, and in each run so cut the
/// node's document does not fall. Taken as fixed, it is in order wherever it stands: first, as it does not fall; after
/// the node (the order's first column), as one value for each node. That node's document (`docof(n, d)`, the item or
/// the view's atom, binding it or testing a slot bound before against it). `None` where no column of
/// the head is fixed so (the runs as they are give the same order, in fewer runs), or a keyed batch puts the bindings
/// in order (a batch may hold several documents' rows).
pub fn of_join_documents(spec: &JoinSpec, pre: &[usize], skip: Option<usize>, input: &mut dyn FnMut(usize, &Source, &[usize]) -> Option<Arrives>,
                         regroup: &mut dyn FnMut(usize) -> Option<usize>) -> Option<Arrives> {
    // No document of a node to fix: nothing to find.
    let docof = |item: &JoinItem| match item {
        JoinItem::DocOf { .. } => true,
        JoinItem::Atom { src: Source::Input(key), .. } => key.sql == "docof" || key.sql.ends_with(".docof"),
        _ => false,
    };
    if !spec.items.iter().any(docof) {
        return None;
    }
    of_join_in(spec, pre, skip, input, regroup, true, None).head()
}

/// The walk of `of_join` (`documents`: `of_join_documents`'), stopped before item `stop` where one is given.
fn of_join_in(spec: &JoinSpec, pre: &[usize], skip: Option<usize>, input: &mut dyn FnMut(usize, &Source, &[usize]) -> Option<Arrives>,
              regroup: &mut dyn FnMut(usize) -> Option<usize>, documents: bool, stop: Option<usize>) -> Walked {
    use std::collections::{HashMap, HashSet};
    let mut bound: HashSet<usize> = pre.iter().copied().collect();
    let fixed_slots: HashSet<usize> = pre.iter().copied().collect();
    let mut fixed_slots = fixed_slots;
    // A slot copied from another (`eq` binding it): its order is the other's.
    let mut same: HashMap<usize, usize> = HashMap::new();
    let root = |same: &HashMap<usize, usize>, mut s: usize| {
        while let Some(&t) = same.get(&s) {
            s = t;
        }
        s
    };
    let mut order: Vec<usize> = Vec::new();
    // A slot made from others, one value a binding (an aggregate's of its group, a call's of its arguments): those.
    let mut made: HashMap<usize, Vec<usize>> = HashMap::new();
    // The slots atoms bound (not made from others): bindings equal on the order are one binding while each is in it.
    let mut free: HashSet<usize> = HashSet::new();
    let mut runs: Option<Runs> = None;
    // An atom read so far whose rows can give one binding more than once (`repeats`): no later atom's columns
    // extend the order.
    let mut closed = false;
    let mut head: Option<&Vec<HeadTok>> = None;
    // `documents`: the slot the first atom's leading column binds (its runs cut by its node's document), and the
    // slots fixed as that node's document.
    let mut lead: Option<usize> = None;
    let mut of_lead: HashSet<usize> = HashSet::new();
    for (at, item) in spec.items.iter().enumerate() {
        if Some(at) == skip {
            continue;
        }
        let slot_of = |t: &Tok| match t {
            Tok::Slot(s) => Some(*s),
            _ => None,
        };
        if let Some(s) = regroup(at) {
            if documents {
                return Walked::Head(None);
            }
            let s = root(&same, s);
            let kept = if runs.is_none_or(|r| r == Runs::One) { std::mem::take(&mut order) } else { Vec::new() };
            order = std::iter::once(s).chain(kept.into_iter().filter(|&x| x != s)).collect();
            runs = Some(Runs::Many);
        }
        if Some(at) == stop {
            return Walked::Before { order, runs, fixed: fixed_slots, same };
        }
        let open = !closed && free.iter().all(|s| order.contains(s));
        // The document of the node the first atom's runs are cut by: one value in a run, bound so or tested equal to it.
        let lead_doc = |n: &Tok, d: &Tok| match (lead, n, d) {
            (Some(l), Tok::Slot(n), Tok::Slot(d)) if root(&same, *n) == l => Some(root(&same, *d)),
            _ => None,
        };
        let docof_atom = match item {
            JoinItem::Atom { neg: false, src: Source::Input(key), args } if key.sql == "docof" || key.sql.ends_with(".docof") => match args.as_slice() {
                [Arg::Tok(n), Arg::Tok(d)] => lead_doc(n, d),
                _ => None,
            },
            JoinItem::DocOf { out, n } => lead_doc(n, out),
            _ => None,
        };
        if let Some(d) = docof_atom {
            fixed_slots.insert(d);
            of_lead.insert(d);
            bound.insert(d);
            continue;
        }
        match item {
            JoinItem::Atom { neg: false, src, args } => {
                let keyed: Vec<usize> = args.iter().enumerate().filter(|(_, a)| match a {
                    Arg::Tok(Tok::Int(_) | Tok::Sym(_)) => true,
                    Arg::Tok(Tok::Slot(s)) => bound.contains(s),
                    _ => false,
                }).map(|(c, _)| c).collect();
                let new: Vec<usize> = args.iter().filter_map(|a| match a {
                    Arg::Tok(Tok::Slot(s)) if !bound.contains(s) => Some(*s),
                    _ => None,
                }).collect();
                let arrives = input(at, src, &keyed);
                if runs.is_none() {
                    runs = Some(arrives.as_ref().map_or(Runs::Many, |a| a.runs));
                    if documents && let Some(&c) = arrives.as_ref().and_then(|a| a.cols.first()) && !keyed.contains(&c)
                        && let Some(Arg::Tok(Tok::Slot(s))) = args.get(c)
                    {
                        lead = Some(root(&same, *s));
                    }
                }
                if open && let Some(a) = &arrives {
                    for &c in &a.cols {
                        if keyed.contains(&c) {
                            continue;
                        }
                        match args.get(c) {
                            Some(Arg::Tok(Tok::Slot(s))) => {
                                let s = root(&same, *s);
                                if !order.contains(&s) {
                                    order.push(s);
                                }
                            }
                            _ => break,
                        }
                    }
                }
                // Rows differing only in a column it does not bind (`_`) give its binding again, after one another
                // where its order leads with what it binds: a later atom's rows for that binding then come again, in
                // their order again, so the order goes no further.
                closed |= !new.is_empty() && args.iter().any(|a| matches!(a, Arg::Tok(Tok::Wild)));
                free.extend(new.iter().map(|&s| root(&same, s)));
                bound.extend(new);
            }
            // A slot made from bound ones, one value a binding: an aggregate's, a call's, a copy's.
            JoinItem::Count { out, .. } | JoinItem::Extreme { out, .. } | JoinItem::StrJoin { out, .. } | JoinItem::Cat { out, .. }
            | JoinItem::Func { out, .. } | JoinItem::DocOf { out, .. } => {
                let toks: Vec<&Tok> = match item {
                    JoinItem::Count { args, .. } | JoinItem::StrJoin { args, .. } => args.iter().filter_map(|a| match a { Arg::Tok(t) => Some(t), _ => None }).collect(),
                    JoinItem::Extreme { args, bound: b, .. } => args.iter().filter_map(|a| match a { Arg::Tok(t) => Some(t), _ => None }).chain(b.as_ref().map(|(t, _)| t)).collect(),
                    JoinItem::Cat { a, b, .. } => vec![a, b],
                    JoinItem::Func { args, .. } => args.iter().collect(),
                    JoinItem::DocOf { n, .. } => vec![n],
                    _ => Vec::new(),
                };
                if let Some(s) = slot_of(out) && !bound.contains(&s) {
                    made.insert(s, toks.iter().filter_map(|t| slot_of(t)).map(|x| root(&same, x)).collect());
                    bound.insert(s);
                }
            }
            JoinItem::Eq { a, b, ne: false } => {
                let (sa, sb) = (slot_of(a), slot_of(b));
                let unbound = |s: Option<usize>| s.filter(|s| !bound.contains(s));
                match (unbound(sa), unbound(sb)) {
                    (Some(x), None) => {
                        match sb {
                            Some(y) => { same.insert(x, y); }
                            None => { fixed_slots.insert(x); }
                        }
                        bound.insert(x);
                    }
                    (None, Some(y)) => {
                        match sa {
                            Some(x) => { same.insert(y, x); }
                            None => { fixed_slots.insert(y); }
                        }
                        bound.insert(y);
                    }
                    _ => {}
                }
            }
            JoinItem::Head(terms) => head = Some(terms),
            // Filters: a negated atom, a comparison, a test.
            _ => {}
        }
    }
    let Some(head) = head else { return Walked::Head(None) };
    let at_head = |s: usize| head.iter().position(|t| matches!(t, HeadTok::Tok(Tok::Slot(x)) if root(&same, *x) == s));
    let fixed: Vec<usize> = head.iter().enumerate().filter(|(_, t)| match t {
        HeadTok::Tok(Tok::Int(_) | Tok::Sym(_)) => true,
        HeadTok::Tok(Tok::Slot(s)) => fixed_slots.contains(&root(&same, *s)),
        _ => false,
    }).map(|(p, _)| p).collect();
    // A made slot's slots it is made of, down to those no item made (a fixed one is one value: none).
    fn base(s: usize, made: &HashMap<usize, Vec<usize>>, fixed: &HashSet<usize>, out: &mut Vec<usize>, depth: usize) -> bool {
        if fixed.contains(&s) {
            return true;
        }
        match made.get(&s) {
            Some(on) if depth < 16 => on.iter().all(|&x| base(x, made, fixed, out, depth + 1)),
            Some(_) => false,
            None => {
                if !out.contains(&s) {
                    out.push(s);
                }
                true
            }
        }
    }
    let mut deps: Vec<(usize, Vec<usize>)> = Vec::new();
    for (p, t) in head.iter().enumerate() {
        if fixed.contains(&p) {
            continue;
        }
        let slots: Vec<usize> = match t {
            HeadTok::Tok(Tok::Slot(s)) => {
                let r = root(&same, *s);
                // A column repeating an earlier one.
                if let Some(q) = at_head(r) && q != p {
                    deps.push((p, vec![q]));
                    continue;
                }
                if !made.contains_key(&r) {
                    continue;
                }
                vec![r]
            }
            HeadTok::Cat(a, b) => vec![root(&same, *a), root(&same, *b)],
            _ => continue,
        };
        let mut on = Vec::new();
        if slots.iter().all(|&x| base(x, &made, &fixed_slots, &mut on, 0)) && let Some(at) = on.iter().map(|&x| at_head(x)).collect::<Option<Vec<usize>>>() {
            deps.push((p, at));
        }
    }
    let cols = carried(&order, at_head);
    if documents {
        let by_lead = head.iter().any(|t| matches!(t, HeadTok::Tok(Tok::Slot(s)) if of_lead.contains(&root(&same, *s))));
        return Walked::Head((by_lead && !cols.is_empty()).then(|| Arrives { cols, runs: Runs::Documents, fixed, deps }));
    }
    Walked::Head((!cols.is_empty()).then(|| Arrives { cols, runs: runs.unwrap_or(Runs::One), fixed, deps }))
}

/// The order a relation's rows arrive in from all its writers (its rules, a recursion's seed and its waves): each
/// writer's rows a run of their own, so in runs (`Many`, or one writer's own), on the longest of a writer's order's
/// leading columns every writer's rows hold (`Arrives::holds`), fixed where every writer's are. `None`: they share no
/// leading column.
pub fn together(first: &Arrives, rest: &[Arrives]) -> Option<Arrives> {
    if rest.is_empty() {
        return Some(first.clone());
    }
    let writers: Vec<&Arrives> = std::iter::once(first).chain(rest).collect();
    let mut cols: Vec<usize> = Vec::new();
    for w in &writers {
        let mut c = w.cols.clone();
        while !writers.iter().all(|x| x.holds(&c)) {
            c.pop();
        }
        if c.len() > cols.len() {
            cols = c;
        }
    }
    let fixed = first.fixed.iter().copied().filter(|c| writers.iter().all(|w| w.fixed.contains(c))).collect();
    let deps = first.deps.iter().filter(|d| writers.iter().all(|w| w.deps.contains(d))).cloned().collect();
    (!cols.is_empty()).then_some(Arrives { cols, runs: Runs::Many, fixed, deps })
}

/// `Arrives::carried` of bare columns: `order`'s leading columns as `to` carries them, up to the first it does not
/// (a column carried twice is in order already, and is not repeated).
pub fn carried(order: &[usize], to: impl Fn(usize) -> Option<usize>) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(order.len());
    for &c in order {
        let Some(t) = to(c) else { break };
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// `carried` where the writer's row is the read row with column `replaced` made anew (a closure's walk: its walking
/// column), every other column kept where it is.
pub fn carried_but(order: &[usize], replaced: usize) -> Vec<usize> {
    carried(order, |c| (c != replaced).then_some(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An order carried through a writer keeps its leading columns as the writer places them, up to the first the
    /// writer does not carry.
    #[test]
    fn an_order_is_carried_up_to_its_first_column_not_carried() {
        assert_eq!(carried_but(&[0, 1, 2, 3], 2), vec![0, 1]);
        assert_eq!(carried_but(&[0, 1, 2, 3], 0), Vec::<usize>::new());
        assert_eq!(carried_but(&[1, 0], 2), vec![1, 0]);
        // A head `h(b, a)` of a read row `(a, b)` in order on `[0, 1]`: in order on `[1, 0]`.
        assert_eq!(carried(&[0, 1], |c| Some(1 - c)), vec![1, 0]);
        // A head that keeps `b` alone: in order on nothing (its rows in `a`'s order, not `b`'s).
        assert_eq!(carried(&[0, 1], |c| (c == 1).then_some(0)), Vec::<usize>::new());
        let a = Arrives { cols: vec![0, 1, 2], runs: Runs::PerWave, fixed: vec![2], deps: Vec::new() };
        assert_eq!(a.carried(|c| (c != 1).then_some(c)), Some(Arrives { cols: vec![0], runs: Runs::PerWave, fixed: vec![2], deps: Vec::new() }));
        // A head that drops the order's first column: no order, none recorded.
        assert_eq!(a.carried(|c| (c != 0).then_some(c)), None);
        assert_eq!(Arrives::on(&[]), None);
    }

    /// A join's head order, each atom's rows in the order `orders` gives by its item (`None`: in no order). `None`:
    /// its head's rows carry none.
    fn derived_or(text: &str, orders: &[Option<&[usize]>]) -> Option<Arrives> {
        let spec = JoinSpec::parse(text).expect("a join's text");
        of_join(&spec, &[], None, &mut |at, _, _| orders.get(at).copied().flatten().and_then(Arrives::on), &mut |_| None)
    }

    /// `derived_or`, where the head's rows carry an order.
    fn derived(text: &str, orders: &[Option<&[usize]>]) -> Arrives {
        derived_or(text, orders).expect("an order of the head's rows")
    }

    /// Whether a probe's keys come as its bindings arrive (`merges`), each atom's rows in the order `orders` gives:
    /// led by its key's slots in its order's column order, one run.
    fn merged(text: &str, orders: &[Option<&[usize]>], runs: Runs, item: usize, key: &[usize]) -> bool {
        let spec = JoinSpec::parse(text).expect("a join's text");
        merges(&spec, &[], None, &mut |at, _, _| orders.get(at).copied().flatten().and_then(Arrives::on).map(|a| Arrives { runs, ..a }), &mut |_| None, item, key)
    }

    /// A probe whose bindings arrive led by its key's slots, in its order's column order, one run (or a wave's), merges;
    /// another order, several runs, a key slot not leading, or no order, does not. Constants and fixed slots pass.
    #[test]
    fn a_probe_merges_where_its_bindings_arrive_led_by_its_key() {
        let probe = "pos d0 v0 v1\npos c1 v0 v2\nhead v0 v1 v2";
        assert!(merged(probe, &[Some(&[0, 1])], Runs::One, 1, &[0]));
        assert!(merged(probe, &[Some(&[0, 1])], Runs::PerWave, 1, &[0]));
        assert!(!merged(probe, &[Some(&[0, 1])], Runs::Many, 1, &[0]));
        assert!(!merged(probe, &[Some(&[1, 0])], Runs::One, 1, &[0]));
        assert!(!merged(probe, &[None], Runs::One, 1, &[0]));
        // A key of two slots: in the order's column order only.
        let two = "pos d0 v0 v1\npos c1 v0 v1 v2\nhead v0 v1 v2";
        assert!(merged(two, &[Some(&[0, 1])], Runs::One, 1, &[0, 1]));
        assert!(!merged(two, &[Some(&[0, 1])], Runs::One, 1, &[1, 0]));
        // A constant in the key passes.
        let constant = "pos d0 v0 v1\npos c1 i:3 v0 v2\nhead v0 v1 v2";
        assert!(merged(constant, &[Some(&[0, 1])], Runs::One, 1, &[0, 1]));
        // A copy's slot is its source's.
        let copy = "pos d0 v0 v1\neq v3 v0\npos c1 v3 v2\nhead v0 v1 v2";
        assert!(merged(copy, &[Some(&[0, 1])], Runs::One, 2, &[0]));
    }

    /// A scan alone: its order through the head's columns, up to the first the head drops.
    #[test]
    fn a_scans_order_is_carried_to_the_head() {
        assert_eq!(derived("pos d0 v0 v1\nhead v1 v0", &[Some(&[0, 1])]).cols, vec![1, 0]);
        assert_eq!(derived("pos d0 v0 v1 v2\nhead v0 v2", &[Some(&[0, 1, 2])]).cols, vec![0]);
        // A wildcard ends the order: the rows' ties on it are not ordered on what follows.
        assert_eq!(derived("pos d0 v0 _ v2\nhead v0 v2", &[Some(&[0, 1, 2])]).cols, vec![0]);
        // A constant column is one value: passed over.
        assert_eq!(derived("pos d0 i:3 v1 v2\nhead v1 v2", &[Some(&[0, 1, 2])]).cols, vec![0, 1]);
        assert_eq!(derived_or("pos d0 v0 v1\nhead v0 v1", &[None]), None);
    }

    /// A probe after a scan orders the scan's ties only while the scan's bindings are in the order whole.
    #[test]
    fn a_probes_order_extends_the_scans_while_its_bindings_are_ordered_whole() {
        let probe = "pos d0 v0 v1\npos c1 v1 v2\nhead v0 v1 v2";
        assert_eq!(derived(probe, &[Some(&[0, 1]), Some(&[1])]).cols, vec![0, 1, 2]);
        // The scan in order on its first column alone: rows tied on it are not one binding.
        assert_eq!(derived(probe, &[Some(&[0]), Some(&[1])]).cols, vec![0]);
        // The probe's rows in no order: the scan's order alone.
        assert_eq!(derived(probe, &[Some(&[0, 1]), None]).cols, vec![0, 1]);
        // A probe binding two slots, in order on one: the next probe's ties are not ordered.
        let two = "pos d0 v0\npos c1 v0 v1 v2\npos c2 v2 v3\nhead v0 v1 v2 v3";
        assert_eq!(derived(two, &[Some(&[0]), Some(&[0, 1]), Some(&[1])]).cols, vec![0, 1]);
        assert_eq!(derived(two, &[Some(&[0]), Some(&[0, 1, 2]), Some(&[0, 1])]).cols, vec![0, 1, 2, 3]);
    }

    /// A scan skipping a column (`_`) gives a binding once a row it skips: a probe's rows for it come again, so its
    /// order goes no further than the scan's own (the class's `pn_rf_mlive_n_rr_dk`, whose head rows broke it).
    #[test]
    fn a_binding_given_again_ends_the_order_at_its_atom() {
        let repeated = "pos d0 v0 v1 _\npos c1 v1 v2\nhead v0 v1 v2";
        assert_eq!(derived(repeated, &[Some(&[0, 1, 2]), Some(&[1])]).cols, vec![0, 1]);
        // An atom that binds nothing is a test: one answer a binding, the order goes on.
        let test = "pos d0 v0 v1\npos c2 v1 _\npos c1 v1 v2\nhead v0 v1 v2";
        assert_eq!(derived(test, &[Some(&[0, 1]), None, Some(&[1])]).cols, vec![0, 1, 2]);
    }

    /// Filters keep the order; a slot made from ordered ones keeps the next atom's rows ordering their ties; a copy's
    /// slot is in its source's place; a head's constants are fixed.
    #[test]
    fn filters_calls_copies_and_constants_keep_the_order() {
        let filtered = "pos d0 v0 v1\nneg c1 v1\nlt v0 v1\nfunc strlen v2 v1\npos c2 v0 v3\nhead v0 v1 v2 v3";
        assert_eq!(derived(filtered, &[Some(&[0, 1]), None, None, None, Some(&[1])]).cols, vec![0, 1, 3]);
        let copy = "pos d0 v0 v1\neq v2 v0\nhead v2 v1 i:7";
        let a = derived(copy, &[Some(&[0, 1])]);
        assert_eq!((a.cols.clone(), a.fixed.clone()), (vec![0, 1], vec![2]));
        assert!(a.holds(&[2, 0, 1]) && a.holds(&[0, 2, 1]) && a.holds(&[0]) && !a.holds(&[1, 0]));
    }

    /// The runs are the first atom's; a slot bound before the walk is fixed, and an atom keyed by it reads one probe.
    #[test]
    fn the_runs_are_the_first_atoms_and_bound_slots_are_fixed() {
        let spec = JoinSpec::parse("pos d0 v0 v1\npos c1 v1 v2\nhead v0 v1 v2").expect("a join's text");
        let a = of_join(&spec, &[], None, &mut |at, _, _| Some(Arrives { cols: if at == 0 { vec![0, 1] } else { vec![1] }, runs: Runs::PerWave, fixed: Vec::new(), deps: Vec::new() }), &mut |_| None).unwrap();
        assert_eq!((a.cols, a.runs), (vec![0, 1, 2], Runs::PerWave));
        // A driver's atom skipped, its slots bound before: the probe's rows of one key, in its order.
        let mut keys = Vec::new();
        let a = of_join(&spec, &[0, 1], Some(0), &mut |at, _, keyed| { keys.push((at, keyed.to_vec())); Arrives::on(&[1]) }, &mut |_| None).unwrap();
        assert_eq!(keys, vec![(1, vec![0])]);
        assert_eq!((a.cols, a.fixed), (vec![2], vec![0, 1]));
    }

    /// A scan's runs cut where its leading column's node passes to another document (`of_join_documents`): that node's
    /// document is one value in a run, fixed, so a head `(d, n)` of `docof(n, d)` lies in order in each run, whether
    /// `docof` is the item or the view's atom. Not where the head holds no such document, its node does not lead the
    /// scan's order, or a keyed batch puts the bindings in order (a batch may span documents).
    #[test]
    fn a_scans_runs_cut_by_document_fix_its_leading_nodes_document() {
        use crate::spec::hex;
        let scan = |at: usize, _: &Source, _: &[usize]| (at == 0).then(|| Arrives::on(&[0, 1])).flatten();
        let item = JoinSpec::parse("pos d0 v0 v1\ndocof v2 v0\nhead v2 v0 v1").expect("a join's text");
        let lying = of_join(&item, &[], None, &mut scan.clone(), &mut |_| None).expect("its order as its runs lie");
        assert!(lying.cols == vec![1, 2] && !lying.holds(&[0, 1, 2]), "as its runs lie, (n, x), the document after the node: {lying:?}");
        let a = of_join_documents(&item, &[], None, &mut scan.clone(), &mut |_| None).expect("cut by document");
        assert_eq!((&a.cols, &a.fixed, a.runs), (&vec![1, 2], &vec![0], Runs::Documents));
        assert!(a.holds(&[0, 1, 2]), "in order on (d, n, x) in each run");
        let view = JoinSpec::parse(&format!("pos d0 v0 v1\npos t:x:{}:{}:ii v0 v2\nhead v2 v0 v1", hex("docof"), hex("n, d"))).expect("a join's text");
        assert!(of_join_documents(&view, &[], None, &mut scan.clone(), &mut |_| None).is_some_and(|a| a.fixed == vec![0] && a.holds(&[0, 1, 2])), "the view's atom");
        // `module_names(d, m, n) :- raw_module_name(w, d, n), docof(w, d), …`: the scan's `d` tested against `w`'s document.
        let tested = JoinSpec::parse("pos d0 v0 v1 v2\ndocof v1 v0\nhead v1 v0 v2").expect("a join's text");
        let scan3 = |at: usize, _: &Source, _: &[usize]| (at == 0).then(|| Arrives::on(&[0, 1, 2])).flatten();
        assert!(!of_join(&tested, &[], None, &mut scan3.clone(), &mut |_| None).unwrap().holds(&[0, 1, 2]));
        assert!(of_join_documents(&tested, &[], None, &mut scan3.clone(), &mut |_| None).is_some_and(|a| a.fixed == vec![0] && a.holds(&[0, 1, 2])), "a document tested");
        let no_doc = JoinSpec::parse("pos d0 v0 v1\ndocof v2 v0\nhead v0 v1").expect("a join's text");
        assert_eq!(of_join_documents(&no_doc, &[], None, &mut scan.clone(), &mut |_| None), None, "no column of the head fixed so");
        let not_lead = JoinSpec::parse("pos d0 v0 v1\ndocof v2 v1\nhead v2 v0 v1").expect("a join's text");
        assert_eq!(of_join_documents(&not_lead, &[], None, &mut scan.clone(), &mut |_| None), None, "the document of a node not leading the scan's order");
        let probed = JoinSpec::parse("pos d0 v0 v1\npos c1 v1 v3\ndocof v2 v0\nhead v2 v0 v3").expect("a join's text");
        let input = |at: usize, _: &Source, _: &[usize]| Arrives::on(if at == 0 { &[0, 1] } else { &[1] });
        assert_eq!(of_join_documents(&probed, &[], None, &mut input.clone(), &mut |at| (at == 1).then_some(1)), None, "a keyed batch");
        assert!(of_join_documents(&probed, &[], None, &mut input.clone(), &mut |_| None).is_some(), "the probe's rows in order");
    }

    /// A recursion's waves: a rule reading its relation's delta, which arrives a run a wave, makes its rows a run a
    /// wave in the delta's order carried; the relation's rows, its seed's and its waves', are runs on what both hold.
    #[test]
    fn a_recursions_waves_and_two_rules_give_their_relations_order() {
        let step = JoinSpec::parse("pos d0 v0 v1\npos c1 v1 v2\nhead v0 v1 v2").expect("a join's text");
        let wave = of_join(&step, &[], None, &mut |at, _, _| match at {
            0 => Some(Arrives { cols: vec![0, 1, 2], runs: Runs::PerWave, fixed: Vec::new(), deps: Vec::new() }),
            _ => Arrives::on(&[1]),
        }, &mut |_| None).unwrap();
        assert_eq!((wave.cols.clone(), wave.runs), (vec![0, 1, 2], Runs::PerWave));
        let seed = JoinSpec::parse("pos r:00 v0 v1 i:5\nhead v0 v1 i:5").expect("a join's text");
        let seed = of_join(&seed, &[], None, &mut |_, _, _| Arrives::on(&[0, 1, 2]), &mut |_| None).unwrap();
        assert_eq!((seed.cols.clone(), seed.fixed.clone()), (vec![0, 1], vec![2]));
        // Both writers' rows hold `[0, 1, 2]` (the seed's third column is one value): the relation's runs do too.
        let all = together(&seed, &[wave]).unwrap();
        assert_eq!((all.cols.clone(), all.runs, all.fixed.clone()), (vec![0, 1, 2], Runs::Many, Vec::new()));
        // Two rules, one in order on `[1, 0]`: the relation's runs on nothing they share.
        let other = Arrives::on(&[1, 0]).unwrap();
        assert_eq!(together(&seed, &[other]), None);
    }

    /// An aggregate's value, a call's, a repeated column: each a function of columns before it in the head, so the
    /// head's order holds with it there (AD-012).
    #[test]
    fn a_value_made_of_ordered_columns_is_in_order_after_them() {
        let count = derived("pos d0 v0 v1 v2 _\ncount d0 v0 v1 v2 _ v3\nhead v0 v1 v2 v3", &[Some(&[0, 1, 2, 3])]);
        assert_eq!(count.cols, vec![0, 1, 2]);
        assert!(count.holds(&[0, 1, 2, 3]) && !count.holds(&[0, 1, 3, 2]));
        let min = derived("pos d0 v0 v1 _\nmin d0 v0 v1 _ 2 v2\nhead v0 v1 v2", &[Some(&[0, 1, 2])]);
        assert!(min.holds(&[0, 1, 2]));
        // A count of its group's first column: in order right after it.
        let by_first = derived("pos d0 v0 v1\ncount d0 v0 _ v2\nhead v0 v2 v1", &[Some(&[0, 1])]);
        assert!(by_first.holds(&[0, 1, 2]) && by_first.holds(&[0, 2]));
        assert!(!by_first.holds(&[1, 0]));
        let repeat = derived("pos d0 v0 v1 v2\nhead v0 v1 v2 v1", &[Some(&[0, 1, 2])]);
        assert!(repeat.holds(&[0, 1, 2, 3]) && repeat.holds(&[0, 1, 3, 2]));
        let call = derived("pos d0 v0 v1\nfunc strlen v2 v1\nhead v0 v1 v2", &[Some(&[0, 1])]);
        assert!(call.holds(&[0, 1, 2]) && !call.holds(&[0, 2, 1]));
    }

    /// A keyed batch (the walk's, E5) puts its bindings in order on its key's slot, their ties in the order they
    /// came where that was one run; each batch is a run.
    #[test]
    fn a_keyed_batch_orders_its_bindings_by_its_key_then_as_they_came() {
        let spec = JoinSpec::parse("pos d0 v0 v1\npos c1 v1 v2\npos c2 v2 v3\nhead v0 v1 v2 v3").expect("a join's text");
        let scan = |at: usize| match at { 0 => Arrives::on(&[0, 1]), 1 | 2 => Arrives::on(&[1]), _ => None };
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at), &mut |at| (at == 1).then_some(1)).unwrap();
        assert_eq!((a.cols, a.runs), (vec![1, 0, 2, 3], Runs::Many));
        // A second batch's bindings come from several of the first's runs: its key alone orders them, and its ties
        // are not one binding, so the probe after it orders none.
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at), &mut |at| match at { 1 => Some(1), 2 => Some(2), _ => None }).unwrap();
        assert_eq!(a.cols, vec![2]);
        // A batch of a scan in several runs (a wave's): its key alone.
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at).map(|a| Arrives { runs: Runs::PerWave, ..a }), &mut |at| (at == 1).then_some(1)).unwrap();
        assert_eq!(a.cols, vec![1]);
    }
}
