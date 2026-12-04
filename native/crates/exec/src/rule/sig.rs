//! A join class's signature from the plan (the Class Executor plan, S4c, reworked S4c-r1): its chain of parts
//! (`rule::chain`), each reading part's form the one its step's read is planned by (`WriterPlan::layouts`, `StepRead`,
//! `part_form`), and the head's write from the writer's planned write (`WriterPlan::emit`). The class executor's
//! `prepare` computes it, setfix not called; it is the plan's, not today's layouts' (`class_site::signature`'s), and
//! where the two differ that is reported, not required away.

use std::ops::Deref;

use rerail_join_forms::{ClassSig, Emit, Form, PartSig, Unfit};
use rerail_jp_rowprog::{Bind, RowProg, Src as Col};

use super::analyse::Ranged;
use super::fuse::{Fused, record_prog};
use super::{Chain, Key, Kind, ScalarKind, Step};
use crate::{StepRead, WriterPlan};

/// What a signature reads of a run beyond its plan: how it is driven (once, or for bindings `ys`), the slots preset,
/// whether it collects its rows or sets them aside, whether its head is written (a component relation's, not
/// collected) and a lattice's, a cut's rows left (`cut`; `cut_first`: of its first scan's source), the walk's screen
/// of its first scan, a level's pairs.
#[derive(Clone, Copy, Debug, Default)]
pub struct SigRun<'a> {
    pub once: bool,
    pub ys: &'a [usize],
    pub preset: &'a [(usize, i64)],
    pub collecting: bool,
    pub collects: bool,
    pub written: bool,
    pub lattice: bool,
    pub cut: bool,
    pub cut_first: bool,
    pub screened: bool,
    pub paired: bool,
}

/// A class run's signature (`ClassSig`) and how its parts take the chain's: each part's kind and steps (the first,
/// how many; a first atom read for each binding is a scan of the bindings, no step, then the atom's probe), and
/// whether its first part scans its bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sig {
    pub sig: ClassSig,
    pub kinds: Vec<Kind>,
    pub spans: Vec<(usize, usize)>,
    pub bindings_first: bool,
}

/// Whether a row program reads a document (`Read::doc`): a based cell's document is its chunk's cells', which no form
/// reads yet.
fn reads_docs(p: &RowProg) -> bool {
    p.cols.iter().chain(&p.pars).any(|r| r.doc) || p.binds.iter().any(|(b, _)| matches!(b, Bind::Read(r) if r.doc))
}

/// Whether fused program `f` reads a document, as a part's record holds it (`filter`: a filter's or leading filters'
/// record, else an atom's), and the slots it reads (a column of its row its slot, a parameter's slot), `val` a slot's
/// preset value where it has one.
fn fused_reads<V>(f: &Fused<V>, filter: bool, preset_of: &dyn Fn(usize) -> Option<i64>) -> (bool, Vec<usize>) {
    let mut slots: Vec<usize> = Vec::new();
    let mut prog = RowProg::default();
    {
        let slots = std::cell::RefCell::new(&mut slots);
        let place = |c: usize| {
            let s = &mut **slots.borrow_mut();
            if !s.contains(&c) {
                s.push(c);
            }
            Col::Col(c)
        };
        let made = record_prog(f, &mut |c| place(c), &mut |k| Ok(match k {
            Key::Const(v) => Col::Const(v),
            Key::Slot(s) => match preset_of(s) {
                Some(v) => Col::Const(v),
                None => place(s),
            },
        }), filter, &mut prog);
        made.expect("a planned part's program fits its record (`chain`)");
    }
    (reads_docs(&prog), slots)
}

/// A first scan's range's ends, a slot's its preset value: `Err` where an end is a slot none presets.
fn range_ends(r: &Ranged, preset_of: &dyn Fn(usize) -> Option<i64>) -> Result<(), &'static str> {
    let end = |e: Option<(Key, bool)>| match e {
        Some((Key::Slot(x), _)) if preset_of(x).is_none() => Err("a first scan's range of a slot no preset holds: no form"),
        _ => Ok(()),
    };
    end(r.lo)?;
    end(r.hi)
}

/// A reading part's form (§5.2) from its step's planned read `r`: a scan's every row (`OneRun`), or under its range
/// through a planned order led by the range's column (`Ranged`); a keyed read's planned form, `Ranged` where `range`
/// (the column a comparison ranges its rows on: a probe's range's, a bounded min or max's column) is its planned order's
/// next, else `Merge<KeyLed>` where its bindings arrive led by its key (`StepRead::merge`) and are the walk's own
/// (`walked`: a run once from its own scan, not a caller's bindings). `Err`: why no form reads it.
pub fn part_form(kind: Kind, range: Option<usize>, r: &StepRead, walked: bool) -> Result<Form, &'static str> {
    r.rows?;
    if kind == Kind::Scan {
        return Ok(if range.is_some() && r.ranged { Form::RangedScan } else { Form::OneRun });
    }
    Ok(match r.form? {
        Form::SearchKeyLed if range.is_some() && range == r.next => Form::Ranged,
        Form::SearchKeyLed if r.merge && walked && kind != Kind::Agg => Form::MergeKeyLed,
        form => form,
    })
}

/// The class signature of a run of `chain` (over `steps`, their ranges `ranges`), as writer plan `w` states its reads
/// and its write, the run as `run` drives it; or the step whose layout no form of its part reads (`Unfit`).
pub fn signature<F, V>(chain: &Chain<F>, steps: &[Step], ranges: &[Option<Ranged>], w: &WriterPlan, run: &SigRun<'_>) -> Result<Sig, Unfit>
where
    F: Deref<Target = Fused<V>>,
{
    let no = |step: usize, part: &'static str, why: &'static str| Err(Unfit { step, part, why });
    if !run.once && run.cut {
        return no(0, "Scan", "the rows a cut left, for each value: no form");
    }
    if run.paired {
        return no(0, "Scan", "a level's pairs: no Pairs form");
    }
    // Its parts for a walk that collects, or offers: one that offers with no cut takes every row (a joined head, made
    // of every row's slots, aside).
    let kinds = if run.collecting { chain.kinds.as_deref() } else { chain.cut.as_deref().or(chain.kinds.as_deref().filter(|_| chain.cat_head.is_empty())) };
    let Some(kinds) = kinds else { return no(0, "Scan", "no chain of its parts for the walk's form") };
    let preset_of = |s: usize| run.preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let read = |i: usize| w.layouts.iter().find(|(at, _)| *at == i).map(|(_, r)| r);
    let spans = &chain.steps[..kinds.len()];
    let bindings_first = kinds[0] == Kind::Bindings
        || (kinds[0] == Kind::Scan && (!run.once || matches!(&steps[spans[0].0], Step::Atom { neg, keys, .. } if *neg || !keys.is_empty())));
    let (mut parts, mut ks, mut ss) = (Vec::with_capacity(kinds.len() + 1), Vec::with_capacity(kinds.len() + 1), Vec::with_capacity(kinds.len() + 1));
    let mut scanned = false;
    // The bindings each probe reads are the walk's own, in the order its plan derives: a run once from its own scan.
    let walked = run.once && !bindings_first;
    for (q, &(i, span)) in spans.iter().enumerate() {
        let (mut kind, fused) = (kinds[q], chain.fused[q].as_deref());
        let step = &steps[i];
        if q == 0 && kind == Kind::Scan && bindings_first {
            parts.push(PartSig { part: "Scan", forms: vec![Form::Bindings] });
            ks.push(Kind::Bindings);
            ss.push((i, 0));
            kind = if matches!(step, Step::Atom { neg: true, .. }) { Kind::Anti } else { Kind::Probe };
        }
        ks.push(kind);
        ss.push((i, span));
        let stated = || read(i).ok_or("a step's read the plan does not state: no form");
        let forms = match kind {
            Kind::Bindings => {
                let (docs, slots) = fused_reads(fused.expect("leading filters' program"), true, &preset_of);
                if docs {
                    return no(i, "Scan", "a leading filter's document read: no form reads a chunk's cells");
                }
                if slots.iter().any(|&c| preset_of(c).is_none() && !run.ys.contains(&c)) {
                    return no(i, "Scan", "a leading filter of a slot no binding binds: no form");
                }
                vec![Form::Bindings]
            }
            Kind::Filter => {
                if let Some(f) = fused
                    && fused_reads(f, true, &preset_of).0
                {
                    return no(i, "Filter", "a filter's document read: no form reads a chunk's cells");
                }
                Vec::new()
            }
            Kind::Map => {
                if steps[i..i + span].iter().any(|s| matches!(s, Step::DocOf { bind: true, .. })) {
                    return no(i, "Map", "a map's document read: no form reads a chunk's cells");
                }
                Vec::new()
            }
            Kind::Pass | Kind::MadeText | Kind::TextIs | Kind::TextOp => Vec::new(),
            Kind::Agg => {
                let &Step::Scalar { col, kind: fold, bound, .. } = step else { unreachable!("an aggregate's part") };
                let range = col.filter(|_| bound.is_some() && matches!(fold, ScalarKind::Min | ScalarKind::Max));
                match stated().and_then(|r| part_form(kind, range, r, walked)) {
                    Ok(f) => vec![f],
                    Err(why) => return no(i, "Agg", why),
                }
            }
            Kind::Witness => {
                // Its probes, then its first atom: each through an order planned leading with its key.
                let key_led = |r: Option<&StepRead>| match r.ok_or("a step's read the plan does not state: no form").and_then(|r| r.rows.and(r.form))? {
                    Form::SearchKeyLed => Ok(()),
                    _ => Err("a witness's read by no key-led order: no form"),
                };
                for at in i + 1..steps.len() {
                    if let Err(why) = key_led(read(at)) {
                        return no(i, "Witness", why);
                    }
                }
                if let Err(why) = key_led(read(i)) {
                    return no(i, "Witness", why);
                }
                vec![Form::SearchKeyLed]
            }
            Kind::Scan | Kind::Probe | Kind::Anti | Kind::Semi => {
                let range = ranges.get(i).copied().flatten();
                if range.is_some_and(|r| r.doc) {
                    return no(i, kind.name(), "an atom a document's nodes range: no DocNodes form");
                }
                if let Some(f) = fused
                    && fused_reads(f, false, &preset_of).0
                {
                    return no(i, kind.name(), "an atom's document read: no form reads a chunk's cells");
                }
                let r: &StepRead = match stated() {
                    Ok(r) => r,
                    Err(why) => return no(i, kind.name(), why),
                };
                if kind == Kind::Scan {
                    scanned = true;
                    if let Some(g) = &range
                        && let Err(why) = range_ends(g, &preset_of)
                    {
                        return no(i, "Scan", why);
                    }
                }
                match part_form(kind, range.map(|g| g.col), r, walked) {
                    // Rows a cut or the walk's screen lists: their ids, written sorted.
                    Ok(_) if kind == Kind::Scan && (run.cut_first || run.screened) => vec![Form::Ids],
                    Ok(f) => vec![f],
                    Err(why) => return no(i, kind.name(), why),
                }
            }
            other => return no(i, other.name(), "no form of its part"),
        };
        parts.push(PartSig { part: kind.name(), forms });
    }
    let first_form = parts[0].forms.first().copied();
    if !scanned && !bindings_first {
        return no(0, "Scan", "no scan first: no form");
    }
    // A head of made texts (interned at the head) collects its rows. Rows put aside, a listed first scan's and the
    // bindings' carry no planned order: the writer writes them sorted. Else the writer's planned write.
    let emit = if run.collects || !chain.made_head.is_empty() {
        Emit::Collect
    } else if run.lattice {
        Emit::Lattice
    } else if !run.written || first_form == Some(Form::Ids) || bindings_first {
        Emit::WriterSorted
    } else {
        w.emit
    };
    Ok(Sig { sig: ClassSig { parts, emit }, kinds: ks, spans: ss, bindings_first })
}

#[cfg(test)]
mod tests;
