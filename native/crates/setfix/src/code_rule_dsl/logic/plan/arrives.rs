//! The order a relation's rows arrive in (the design "Planned Row Orders", AD-005): a property of the writer
//! that makes them, carried from the order of what it reads, noted where the rows land (`runs::Sorted`), and read by
//! the plans of the relation's readers. No writer sorts its rows or scans them to find their order.

use crate::code_rule_dsl::logic::native::setfix::spec::{Arg, HeadTok, JoinItem, JoinSpec, Source, Tok};

/// How many runs a relation's rows arrive in, each in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    /// One run: every row in the order.
    One,
    /// A run a wave (a recursion's depths: each depth's rows made from the last depth's, in their order).
    PerWave,
    /// A run a part of what it read (a writer reading several runs, or several writers' rows).
    Many,
}

/// The order rows arrive in: on `cols` in turn (ascending, ties allowed), in `runs`. `fixed`: columns one value in
/// every row (a head's constant, a slot bound before the walk), in order wherever they stand in an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrives {
    pub cols: Vec<usize>,
    pub runs: Runs,
    pub fixed: Vec<usize>,
}

impl Arrives {
    /// The order a writer's rows arrive in when each is made from a row of this order, column `c` of it becoming the
    /// writer's column `to(c)` (`None`: not carried). Rows made from rows in order lie in order on the columns carried
    /// from the order's leading columns, up to the first that is not; a writer's rows from one read row are
    /// contiguous, so ties keep the read rows' order. The runs are the read rows'.
    pub fn carried(&self, to: impl Fn(usize) -> Option<usize>) -> Arrives {
        Arrives { cols: carried(&self.cols, &to), runs: self.runs, fixed: self.fixed.iter().filter_map(|&c| to(c)).collect() }
    }

    /// In order on `cols` alone, one run.
    pub fn on(cols: &[usize]) -> Arrives {
        Arrives { cols: cols.to_vec(), runs: Runs::One, fixed: Vec::new() }
    }

    /// Whether each run's rows lie in order on `want` (its columns in turn): `want`'s columns not fixed are the
    /// order's leading ones.
    pub fn holds(&self, want: &[usize]) -> bool {
        let mut at = 0;
        for c in want {
            if self.fixed.contains(c) {
                continue;
            }
            if self.cols.get(at) != Some(c) {
                return false;
            }
            at += 1;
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
pub fn of_join(spec: &JoinSpec, pre: &[usize], skip: Option<usize>, input: &mut dyn FnMut(usize, &Source, &[usize]) -> Option<Arrives>,
               regroup: &mut dyn FnMut(usize) -> Option<usize>) -> Arrives {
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
    // The slots atoms bound (not made from others): bindings equal on the order are one binding while each is in it.
    let mut free: HashSet<usize> = HashSet::new();
    let mut runs: Option<Runs> = None;
    let mut head: Option<&Vec<HeadTok>> = None;
    for (at, item) in spec.items.iter().enumerate() {
        if Some(at) == skip {
            continue;
        }
        let slot_of = |t: &Tok| match t {
            Tok::Slot(s) => Some(*s),
            _ => None,
        };
        if let Some(s) = regroup(at) {
            let s = root(&same, s);
            let kept = if runs.is_none_or(|r| r == Runs::One) { std::mem::take(&mut order) } else { Vec::new() };
            order = std::iter::once(s).chain(kept.into_iter().filter(|&x| x != s)).collect();
            runs = Some(Runs::Many);
        }
        let open = free.iter().all(|s| order.contains(s));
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
                free.extend(new.iter().map(|&s| root(&same, s)));
                bound.extend(new);
            }
            // A slot made from bound ones, one value a binding: an aggregate's, a call's, a copy's.
            JoinItem::Count { out, .. } | JoinItem::Extreme { out, .. } | JoinItem::StrJoin { out, .. } | JoinItem::Cat { out, .. }
            | JoinItem::Func { out, .. } | JoinItem::DocOf { out, .. } => {
                if let Some(s) = slot_of(out) {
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
    let Some(head) = head else { return Arrives { cols: Vec::new(), runs: Runs::One, fixed: Vec::new() } };
    let at_head = |s: usize| head.iter().position(|t| matches!(t, HeadTok::Tok(Tok::Slot(x)) if root(&same, *x) == s));
    let fixed: Vec<usize> = head.iter().enumerate().filter(|(_, t)| match t {
        HeadTok::Tok(Tok::Int(_) | Tok::Sym(_)) => true,
        HeadTok::Tok(Tok::Slot(s)) => fixed_slots.contains(&root(&same, *s)),
        _ => false,
    }).map(|(p, _)| p).collect();
    Arrives { cols: carried(&order, at_head), runs: runs.unwrap_or(Runs::One), fixed }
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
        let a = Arrives { cols: vec![0, 1, 2], runs: Runs::PerWave, fixed: vec![2] };
        assert_eq!(a.carried(|c| (c != 1).then_some(c)), Arrives { cols: vec![0], runs: Runs::PerWave, fixed: vec![2] });
    }

    /// A join's head order, each atom's rows in the order `orders` gives by its item (`None`: in no order).
    fn derived(text: &str, orders: &[Option<&[usize]>]) -> Arrives {
        let spec = JoinSpec::parse(text).expect("a join's text");
        of_join(&spec, &[], None, &mut |at, _, _| orders.get(at).copied().flatten().map(Arrives::on), &mut |_| None)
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
        assert_eq!(derived("pos d0 v0 v1\nhead v0 v1", &[None]).cols, Vec::<usize>::new());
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
        let a = of_join(&spec, &[], None, &mut |at, _, _| Some(Arrives { cols: if at == 0 { vec![0, 1] } else { vec![1] }, runs: Runs::PerWave, fixed: Vec::new() }), &mut |_| None);
        assert_eq!((a.cols, a.runs), (vec![0, 1, 2], Runs::PerWave));
        // A driver's atom skipped, its slots bound before: the probe's rows of one key, in its order.
        let mut keys = Vec::new();
        let a = of_join(&spec, &[0, 1], Some(0), &mut |at, _, keyed| { keys.push((at, keyed.to_vec())); Some(Arrives::on(&[1])) }, &mut |_| None);
        assert_eq!(keys, vec![(1, vec![0])]);
        assert_eq!((a.cols, a.fixed), (vec![2], vec![0, 1]));
    }

    /// A keyed batch (the walk's, E5) puts its bindings in order on its key's slot, their ties in the order they
    /// came where that was one run; each batch is a run.
    #[test]
    fn a_keyed_batch_orders_its_bindings_by_its_key_then_as_they_came() {
        let spec = JoinSpec::parse("pos d0 v0 v1\npos c1 v1 v2\npos c2 v2 v3\nhead v0 v1 v2 v3").expect("a join's text");
        let scan = |at: usize| match at { 0 => Some(Arrives::on(&[0, 1])), 1 | 2 => Some(Arrives::on(&[1])), _ => None };
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at), &mut |at| (at == 1).then_some(1));
        assert_eq!((a.cols, a.runs), (vec![1, 0, 2, 3], Runs::Many));
        // A second batch's bindings come from several of the first's runs: its key alone orders them, and its ties
        // are not one binding, so the probe after it orders none.
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at), &mut |at| match at { 1 => Some(1), 2 => Some(2), _ => None });
        assert_eq!(a.cols, vec![2]);
        // A batch of a scan in several runs (a wave's): its key alone.
        let a = of_join(&spec, &[], None, &mut |at, _, _| scan(at).map(|a| Arrives { runs: Runs::PerWave, ..a }), &mut |at| (at == 1).then_some(1));
        assert_eq!(a.cols, vec![1]);
    }
}
