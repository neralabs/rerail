//! The ladder's checkers (the *Delta Join Ladder*, §3), generic over the bench they run on: the CPU's twins, a device's
//! runner or a mixed one. Each returns the first invariant it finds broken, named by its id.
//!
//! - C1 (L2): a cold run at every state of the chain gives the oracle's rows, counts included (C7's).
//! - C2 to C5 (L1, L3, L4, L5): the contract's harness, its reference the cold run that C1 holds to the oracle.
//! - C6 (L8): the chain with its steps composed in pairs keeps every law too; a pair that undoes itself is the identity.
//! - C8 (P1): each edit costs the same over the state doubled (a disjoint copy beside it), where the oracle says the
//!   copy changes none of its outputs; and C11's launches: every step that is not the identity makes its chains'
//!   launches for each round its data runs, a + b × its rounds' gates with the same a and b at every step.
//! - C12 holds wherever these run in the crate's tests: the heap watch fails any twin's allocation (the computation;
//!   the host's bookkeeping of blocks and launches may take the heap, 0736's rule).

use super::draw::{Rng, states};
use super::spec::{Program, Texts};
use super::{INPUTS, OUTPUTS};
use crate::contract::{Bench, Chain, Drops, Instance, InPort, apply, harness_on};
use crate::dir::BlockId;
use crate::sym::Atoms;
use std::collections::BTreeSet;

type Rows = BTreeSet<Vec<i64>>;


/// A broken invariant: its id, and what was found.
#[derive(Debug)]
pub struct Broken {
    pub id: &'static str,
    pub what: String,
}

fn broken(id: &'static str, what: impl Into<String>) -> Broken {
    Broken { id, what: what.into() }
}

/// The oracle's outputs over the inputs' live rows `live`, their values' texts `texts`, in the schema's output order:
/// each derived relation's rows, then each counted one's rows with their counts (a set head's counts port is empty).
pub fn expected(prog: &Program, live: &[Rows], texts: &dyn Texts) -> Result<Vec<Rows>, String> {
    let db = INPUTS.iter().zip(live).map(|(&(n, _), rows)| (n.to_string(), rows.clone())).collect();
    let e = prog.eval(&db, texts)?;
    let mut out: Vec<Rows> = OUTPUTS.iter().map(|&(n, _)| e.rows.get(n).cloned().unwrap_or_default()).collect();
    for &(n, _) in &OUTPUTS {
        out.push(e.counts.get(n).map(|c| c.iter().map(|(r, k)| r.iter().copied().chain([*k]).collect()).collect()).unwrap_or_default());
    }
    Ok(out)
}

/// C1 to C7 of `prog` over `chain` on `bench`.
pub fn laws(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain) -> Result<(), Broken> {
    laws_against(bench, atoms, prog, prog, chain)
}

/// `laws` of the engine's lowering of `engine`, held to the oracle's `prog`: two programs only to show the checkers
/// catch an engine that computes something else.
pub fn laws_against(bench: &mut Bench, atoms: Atoms, engine: &Program, prog: &Program, chain: &Chain) -> Result<(), Broken> {
    let op = super::op(bench, atoms, engine).map_err(|e| broken("lowering", e))?;
    let shapes = crate::contract::DeltaOp::ports(&op).ins.into_iter().map(|p| p.shape).collect::<Vec<_>>();
    // C6: the chain with its steps composed in pairs, from the first step and from the second, so that every edit and
    // its undo compose (to the identity, which C4 then holds).
    for (id, chain) in [("C1-C5", chain.clone()), ("C6", super::draw::coalesced(chain, 0)), ("C6", super::draw::coalesced(chain, 1))] {
        let (mut ins, heads) = crate::contract::inputs_with(bench, &shapes, &crate::contract::in_patterns(&op), &chain).map_err(|e| broken("setup", e))?;
        // C1: the cold run at each state is the oracle's (its texts the atoms' after the run: the texts it made).
        for (k, live) in states(&chain).iter().enumerate() {
            let at: Vec<_> = ins.iter().zip(&heads[k]).map(|(t, h)| (t, *h)).collect();
            let got = apply(&op, &mut bench.cx(), &at, &[]).map_err(|e| broken("C1", format!("state {k}: {e}")))?;
            let want = expected(prog, live, &super::AtomTexts::of(&bench.dir, atoms)).map_err(|e| broken("oracle", e))?;
            if got != want {
                return Err(broken("C1", format!("state {k} ({id}): the cold run's rows\n  {}\nwant the oracle's\n  {}", show(&got), show(&want))));
            }
        }
        let globals = vec![Vec::new(); heads.len()];
        harness_on(&op, bench, &mut ins, &heads, &globals, Drops::Each, None).map_err(|b| broken(if id == "C6" { "C6" } else { law_id(b.law) }, format!("step {} ({}): {}", b.step, b.law, b.what)))?;
    }
    Ok(())
}

/// The ladder's id of the contract harness's law (§3): L2's cold start is C1's, L1's square C2, L3's drift C3, L4's
/// identity C4, L5's cache C5, S2's sets C7.
fn law_id(law: &'static str) -> &'static str {
    match law {
        "L2" => "C1",
        "L1" => "C2",
        "L3" => "C3",
        "L4" => "C4",
        "L5" => "C5",
        "S2" => "C7",
        other => other,
    }
}

/// The outputs, named, for a failure's message.
pub fn show(rows: &[Rows]) -> String {
    let names: Vec<String> = OUTPUTS.iter().map(|o| o.0.to_string()).chain(OUTPUTS.iter().map(|o| format!("{}#counts", o.0))).collect();
    names.iter().zip(rows).filter(|(_, r)| !r.is_empty()).map(|(n, r)| format!("{n} {r:?}")).collect::<Vec<_>>().join("\n  ")
}

/// The state at the end of `base` (one step from ∅), then the same with a disjoint copy beside it (each value plus
/// `COPY`: a ladder text's atom its copy's, `super::copy_text`), each followed by `edits` kept to set changes of the base.
pub fn doubled(base: &Chain, edits: &Chain) -> [Chain; 2] {
    let live = states(base).pop().expect("a state");
    let first: Vec<Vec<(Vec<i64>, i32)>> = live.iter().map(|rows| rows.iter().map(|r| (r.clone(), 1)).collect()).collect();
    let mut now = live.clone();
    let mut edits = edits.clone();
    for step in &mut edits {
        for (p, rows) in step.iter_mut().enumerate() {
            rows.retain(|(r, d)| if *d > 0 { now[p].insert(r.clone()) } else { now[p].remove(r) });
        }
    }
    let copy: Vec<Vec<(Vec<i64>, i32)>> = first.iter().map(|rows| rows.iter().map(|(r, d)| (r.iter().map(|v| v + super::COPY).collect(), *d)).collect()).collect();
    let both: Vec<Vec<(Vec<i64>, i32)>> = first.iter().zip(&copy).map(|(a, b)| a.iter().chain(b).cloned().collect()).collect();
    [first, both].map(|start| std::iter::once(start).chain(edits.iter().cloned()).collect())
}

/// The oracle's change of every output at each step of `chain` (the rows that came and went, counts' included).
fn output_changes(prog: &Program, chain: &Chain, texts: &dyn Texts) -> Result<Vec<usize>, Broken> {
    let outs: Vec<Vec<Rows>> = states(chain).iter().map(|l| expected(prog, l, texts)).collect::<Result<_, _>>().map_err(|e| broken("oracle", e))?;
    Ok(outs.windows(2).map(|w| w[0].iter().zip(&w[1]).map(|(a, b)| a.symmetric_difference(b).count()).sum()).collect())
}

/// The operator's own phases of a step's ledger, as (operation.phase, launches, items): the wave's operations and its
/// one host read. The traces' folds are the traces' (by size, amortized: their own law), not the program's; a device
/// launch's `reads` is the validation word's count, not a phase.
fn own_phases(ledger: Vec<crate::dir::PhaseWork>) -> Vec<PhaseRow> {
    // A device launch's reads and walked rows are its pseudo-phase `reads`' (one word a launch): its walked rows kept,
    // its launch not counted twice.
    ledger
        .into_iter()
        .filter(|p| p.op.starts_with("wave_") || p.phase == "host")
        .map(|p| (format!("{}.{}", p.op, p.phase), if p.phase == "reads" { 0 } else { p.launches }, p.items, p.walked))
        .collect()
}

/// A step's log-structured work, from its whole ledger: the versions its probes read that no fold had removed
/// (`PhaseWork::unfolded`), and the rows its traces' consolidates and roll-up merges took in. It is the traces' (their
/// layers fold by size), so an edit's own work leaves it out; C8 counts it over the run's total (`amortized_k`).
pub fn lsm(ledger: &[crate::dir::PhaseWork]) -> u64 {
    ledger.iter().map(|p| p.unfolded + if p.phase == "rows in" && (p.op == "merge" || p.op == "consolidate") { p.items } else { 0 }).sum()
}

/// A step's work the run amortizes, from its whole ledger: its log-structured work (`lsm`) and its plan's (the items of
/// `plan_lines` and `plan_order`, the *Priced Chain Orders* page: a line planned again only on its growth rule).
pub fn amortized(ledger: &[crate::dir::PhaseWork]) -> u64 {
    lsm(ledger) + ledger.iter().filter(|p| p.op.starts_with("plan_")).map(|p| p.items).sum::<u64>()
}

/// C8's k over the whole run, its log-structured work amortized: every step's work, the cold run's included, with each
/// step's log-structured work (`lsm`), over every step's measure.
pub fn amortized_k(prog: &Program, chain: &Chain, works: &[StepWork], lsm: &[u64], texts: &dyn Texts) -> Result<f64, String> {
    let m: u64 = measures(prog, chain, texts)?.iter().sum();
    let work: u64 = works.iter().zip(lsm).map(|(w, l)| w.0 + w.1 + w.2 + w.4 + l).sum();
    Ok(work as f64 / m.max(1) as f64)
}

/// C8 over the whole run: `amortized_k` within `K_PER_ATOM` for each of the program's atoms (where it is keyed).
fn amortized_holds(prog: &Program, chain: &Chain, works: &[StepWork], lsm: &[u64], texts: &dyn Texts) -> Result<(), Broken> {
    let k = if prog.keyed() { amortized_k(prog, chain, works, lsm, texts).map_err(|e| broken("oracle", e))? } else { 0.0 };
    if k > K_PER_ATOM * prog.atoms() as f64 {
        let m = measures(prog, chain, texts).map_err(|e| broken("oracle", e))?;
        return Err(broken("C8", format!("the run's k {k:.2}, its log-structured work amortized, past {K_PER_ATOM} for each of the program's {} atoms: (rows read, probes, rows written, rows walked) and log-structured work {:?} over measures {m:?}", prog.atoms(), works.iter().zip(lsm).map(|(w, l)| ((w.0, w.1, w.2, w.4), *l)).collect::<Vec<_>>())));
    }
    Ok(())
}

/// A phase's (name, launches, items, rows walked) in an edit's ledger: the rows walked are P1's touched rows, each
/// candidate a probe examined and each row a walk of a change or a round's runs read. An index's probe walks its key's
/// rows, the same at N and 2N; a scan walks the state.
pub type PhaseRow = (String, u64, u64, u64);

/// A ledger's rows walked.
fn walked(own: &[PhaseRow]) -> u64 {
    own.iter().map(|l| l.3).sum()
}

/// A ledger's wave launches.
fn wave_launches(own: &[PhaseRow]) -> u64 {
    own.iter().filter(|l| l.0.starts_with("wave_")).map(|l| l.1).sum()
}

/// A ledger's launches of Δfix's gate (two a round, and a delta's recheck's): what its rounds are counted by.
fn gates(own: &[PhaseRow]) -> u64 {
    own.iter().filter(|l| l.0 == "wave_gate.gate").map(|l| l.1).sum()
}

/// C11: whether the steps' (gates, launches) lie on one line, launches = a + b × gates: each step's launches its
/// chains' for each round its data runs, nothing launched for the data otherwise.
fn one_line(points: &BTreeSet<(u64, u64)>) -> bool {
    let p: Vec<(i128, i128)> = points.iter().map(|&(g, l)| (i128::from(g), i128::from(l))).collect();
    let Some(&(g0, l0)) = p.first() else { return true };
    let Some(&(g1, l1)) = p.iter().find(|q| q.0 != g0) else { return p.iter().all(|q| q.1 == l0) };
    p.iter().all(|&(g, l)| (l - l0) * (g1 - g0) == (l1 - l0) * (g - g0))
}

/// A step's work: rows read, probes, rows written, and the wave's launches.
/// A step's work: (rows read, probes, rows written, launches, rows walked, rows read by no key).
pub type StepWork = (u64, u64, u64, u64, u64, u64);

/// C8's runs at N and 2N (`doubling`): each size's steps' work, each step's amortized work, and whether C8 compares.
pub type Doubled = (Vec<Vec<StepWork>>, Vec<Vec<u64>>, bool);

/// C8's runs and C11: `prog` over the last state of `base`, then over that state and a disjoint copy of it (each value
/// plus `COPY`), each followed by the same `edits` (restricted to set changes of the base), each step planned at its end
/// (`planned`); every edit that is not the identity makes its chains' launches for each round its data runs
/// (`one_line`), reading the host at most once, and the identity launches nothing (C4). Each size's steps' work and
/// amortized work (`guarantees` checks them), and whether C8 compares the sizes: the program keyed (no edit touches
/// the copy) and the oracle's output change of every edit the same at N and 2N.
pub fn doubling(bench: &mut Bench, atoms: Atoms, prog: &Program, base: &Chain, edits: &Chain, case: &str) -> Result<Doubled, Broken> {
    let mut works: Vec<Vec<StepWork>> = Vec::new();
    let mut changes: Vec<Vec<usize>> = Vec::new();
    let mut ledgers: Vec<Vec<Vec<PhaseRow>>> = Vec::new();
    let mut lsms: Vec<Vec<u64>> = Vec::new();
    for (size, chain) in ["N", "2N"].into_iter().zip(doubled(base, edits)) {
        changes.push(output_changes(prog, &chain, &super::AtomTexts::of(&bench.dir, atoms))?);
        let parts = if super::trace::on() { measure_parts(prog, &chain, &super::AtomTexts::of(&bench.dir, atoms)).map_err(|e| broken("oracle", e))? } else { Vec::new() };
        // Lowered a size: its plan (its lines' orders, their memo, the patterns' table) the run's own.
        let op = super::op(bench, atoms, prog).map_err(|e| broken("lowering", e))?;
        let shapes = crate::contract::DeltaOp::ports(&op).ins.into_iter().map(|p| p.shape).collect::<Vec<_>>();
        let mut feed = crate::contract::Feed::new(&shapes, &crate::contract::in_patterns(&op), &chain).map_err(|e| broken("setup", e))?;
        let mut inst = Instance::new(&op, &mut bench.dir).map_err(|e| broken("setup", e))?;
        let mut w = Vec::new();
        let mut phases = Vec::new();
        let mut l = Vec::new();
        bench.dir.take_work();
        bench.dir.validate(true);
        super::trace::start();
        for (k, step) in chain.iter().enumerate() {
            // The step's change fed (the driver's push, not the program's work).
            let before = feed.push(&bench.ops, &mut bench.dir, k).map_err(|e| broken("setup", e))?;
            let launched = bench.ops.launches();
            let got = {
                let ports: Vec<InPort<'_>> = feed.ins().iter().enumerate().map(|(p, t)| (t, before[p], feed.heads[p])).collect();
                inst.step(&op, &mut bench.cx(), &ports, &[], None).map_err(|e| broken("C8", format!("step {k}: {e}")))?
            };
            planned(bench, &op, &mut feed, &before, &mut inst.outs).map_err(|e| broken("C8", format!("step {k}'s plan: {e}")))?;
            if before == feed.heads && bench.ops.launches() != launched {
                return Err(broken("C4", format!("step {k}, the identity, launched {} times, its plan's included", bench.ops.launches() - launched)));
            }
            let whole = bench.dir.take_work();
            l.push(amortized(&whole));
            let ledger = own_phases(whole);
            super::trace::step(k);
            let launches = wave_launches(&ledger);
            let host: u64 = ledger.iter().filter(|l| l.0.ends_with(".host")).map(|l| l.1).sum();
            if host > 1 {
                return Err(broken("C11", format!("step {k} read the host {host} times")));
            }
            w.push((got.rows_read, got.probes, got.rows_written, launches, walked(&ledger), scanned(&got)));
            if let Some(&m) = parts.get(k) {
                super::trace::edit(super::trace::Case { label: case, program: prog }, size, k, &super::trace::change(step), m, &[(&got, walked(&ledger), &ledger, *l.last().expect("this step's"))]);
            }
            phases.push(ledger);
        }
        super::trace::stop();
        bench.dir.validate(false);
        works.push(w);
        ledgers.push(phases);
        lsms.push(l);
    }
    let compared = prog.keyed() && changes[0][1..] == changes[1][1..];
    let launches: BTreeSet<(u64, u64)> = doubled(base, edits)[0][1..].iter().zip(works[0][1..].iter().zip(&ledgers[0][1..])).filter(|(e, _)| super::draw::changes(e)).map(|(_, (w, l))| (gates(l), w.3)).collect();
    if !one_line(&launches) {
        let each: Vec<String> = works[0][1..].iter().zip(&ledgers[0][1..]).map(|(w, l)| format!("{}: {l:?}", w.3)).collect();
        return Err(broken("C11", format!("the edits' (gates, launches) lie on no one line: {launches:?}\n  {}", each.join("\n  "))));
    }
    Ok((works, lsms, compared))
}

/// The rows a run's steps read from a relation's state by no key (`contract::SCANNED`).
pub fn scanned(w: &crate::contract::Work) -> u64 {
    w.excess.iter().filter(|e| e.0 == crate::contract::SCANNED).map(|e| e.1).sum()
}

/// C8: the complexity guarantees (the ladder's P1; the *Priced Chain Orders* page, §8), at N and at 2N, over `works`
/// and each step's amortized work `amortized` (its traces' log-structured work, its plan's, its whole folds) of the
/// runs `runs`. Edit by edit, P1's bound: each edit's own work (rows read, probes, rows written, rows walked) within
/// `K_PER_ATOM` an atom of its measure (|δin| + |δout| + |touched|), where the program is keyed. Amortized: the run's
/// total, its amortized work included, within the bound of its total measure (`amortized_holds`). And where C8
/// `compared` (keyed, the oracle's change the same at N and 2N), no growth (P1, AD-028): no edit at 2N reads a row of
/// the disjoint copy. Every copy value is `COPY` past every value of the base (a text's, its copy's atom), its edits and the program's constants (a
/// keyed program writes no head constant a body reads, `Program::keyed`: the copy's derived rows would share it), so a
/// probe by any key never reaches the copy: only a read of a state by no key does, and the wave counts those rows
/// (`wave::CD_SCANNED_AT`). The work is not compared between the sizes: a priced plan follows the state's statistics,
/// so the same edit can take a different keyed order at 2N, at a cost that differs by a few rows and reads nothing of
/// the copy. C8's k at N.
pub fn guarantees(prog: &Program, runs: &[Chain], works: &[Vec<StepWork>], amortized: &[Vec<u64>], compared: bool, texts: &dyn Texts) -> Result<f64, Broken> {
    let mut at_n = 0.0;
    for (s, size) in ["N", "2N"].into_iter().enumerate() {
        amortized_holds(prog, &runs[s], &works[s], &amortized[s], texts).map_err(|b| broken(b.id, format!("at {size}: {}", b.what)))?;
        let k = if prog.keyed() { k_of(prog, &runs[s], &works[s], texts).map_err(|e| broken("oracle", e))? } else { 0.0 };
        if k > K_PER_ATOM * prog.atoms() as f64 {
            let m = measures(prog, &runs[s], texts).map_err(|e| broken("oracle", e))?;
            let each: Vec<String> = works[s].iter().zip(&m).enumerate().skip(1).map(|(i, (w, m))| format!("edit {i}: {:?} over {m}", (w.0, w.1, w.2, w.4))).collect();
            return Err(broken("C8", format!("at {size}: k {k:.2} past {K_PER_ATOM} for each of the program's {} atoms; (rows read, probes, rows written, rows walked): {}", prog.atoms(), each.join("; "))));
        }
        if s == 0 {
            at_n = k;
        }
    }
    if compared && let Some((k, w)) = works[1].iter().enumerate().skip(1).find(|(_, w)| w.5 > 0) {
        let each: Vec<String> = (1..works[0].len()).map(|k| format!("edit {k}: {:?} at N, {:?} at 2N", works[0][k], works[1][k])).collect();
        return Err(broken("C8", format!("the edits' own work grew with the state: edit {k} at 2N read {} rows of a state by no key, the copy's among them; (rows read, probes, rows written, launches, rows walked, rows read by no key): {}", w.5, each.join("; "))));
    }
    Ok(at_n)
}

/// A step's end (the *Priced Chain Orders* page, P6; planned after the wave): `op`'s program planned for the next step
/// (`wave::plan_step`) over its inputs `feed`, each bound between its head before the step and its head now, and its
/// outputs `outs` at their heads now (their befores are their roll-ups' to let go); each trace the plan lists folded
/// whole, so the next step probes none by a scan. An identity step (no input changed) plans nothing: it launches
/// nothing (C4).
fn planned<P: crate::contract::PortSet>(bench: &mut Bench, op: &crate::wave::Cross<P>, feed: &mut crate::contract::Feed<'_>, ins_before: &[Option<BlockId>], outs: &mut [crate::trace::Trace]) -> Result<(), String> {
    if ins_before == feed.heads.as_slice() {
        return Ok(());
    }
    let ports = crate::contract::DeltaOp::ports(op);
    let mut rels: Vec<(u32, usize, Option<BlockId>, Option<BlockId>)> = Vec::new();
    for (p, port) in ports.ins.iter().enumerate() {
        rels.push((op.ins[p], port.shape.columns.len(), ins_before[p], feed.heads[p]));
    }
    for (k, port) in ports.outs.iter().enumerate() {
        rels.push((op.outs[k], port.shape.columns.len(), None, outs[k].head()));
    }
    let folds = crate::wave::plan_step(&bench.ops, &mut bench.dir, &op.chains, &rels)?;
    for (p, s) in op.ins.iter().enumerate() {
        if folds.contains(s) {
            feed.fold_whole(&bench.ops, &mut bench.dir, p)?;
        }
    }
    for (k, s) in op.outs.iter().enumerate() {
        if folds.contains(s) {
            outs[k].fold_whole(&bench.ops, &mut bench.dir, crate::op::Tiling::WHOLE)?;
        }
    }
    Ok(())
}

/// P1's measure of each edit of `chain`: |δin| + |δout| + |touched|, by the oracle. Touched: the rows every derivation
/// reads (of any relation: a recursive one's own rows too) that reads a row the edit changed, or that is a derivation
/// in one of the two states only (a negation's flip, a removal's).
pub fn measures(prog: &Program, chain: &Chain, texts: &dyn Texts) -> Result<Vec<u64>, String> {
    Ok(measure_parts(prog, chain, texts)?.into_iter().map(|(e, d, t)| e + d + t).collect())
}

/// Each step's measure in its parts: the rows it edits, its output change (δout), and the rows its changed
/// derivations, and the derivations that read an edited row, read (touched).
pub fn measure_parts(prog: &Program, chain: &Chain, texts: &dyn Texts) -> Result<Vec<(u64, u64, u64)>, String> {
    let states = states(chain);
    let dbs: Vec<super::spec::Db> = states
        .iter()
        .map(|live| {
            let db = INPUTS.iter().zip(live).map(|(&(n, _), rows)| (n.to_string(), rows.clone())).collect();
            prog.eval(&db, texts).map(|e| e.rows)
        })
        .collect::<Result<_, _>>()?;
    let derivs = |db: &super::spec::Db| -> BTreeSet<super::spec::Derivation> { prog.rules.iter().flat_map(|r| super::spec::derivations(r, db, texts).into_iter().map(|(h, reads)| (std::iter::once(h.len() as i64).chain(h).collect(), reads))).collect() };
    let mut out = Vec::new();
    for (k, step) in chain.iter().enumerate() {
        let edited: BTreeSet<(String, Vec<i64>)> = step.iter().enumerate().flat_map(|(p, rows)| rows.iter().map(move |(r, _)| (INPUTS[p].0.to_string(), r.clone()))).collect();
        let (before, after) = (derivs(&dbs[k]), derivs(&dbs[k + 1]));
        let mut touched: BTreeSet<&(String, Vec<i64>)> = BTreeSet::new();
        for d in before.symmetric_difference(&after).chain(before.iter().chain(&after).filter(|d| d.1.iter().any(|x| edited.contains(x)))) {
            touched.extend(d.1.iter());
        }
        let empty = BTreeSet::new();
        let d_out: usize = OUTPUTS.iter().map(|&(n, _)| dbs[k].get(n).unwrap_or(&empty).symmetric_difference(dbs[k + 1].get(n).unwrap_or(&empty)).count()).sum();
        out.push((edited.len() as u64, d_out as u64, touched.len() as u64));
    }
    Ok(out)
}

/// C8's k, recorded (AD-010): an edit's work is at most this many times its measure for each atom of the program (an
/// edit runs a term for each). Found largest at 5.5 over 1,200 cases of R1 to R7; raised to 6.5 by the user
/// (2026-12-04, AD-028) when C8 came to compare every connected program: the five-atom path body needs 6.4 (a dead end
/// every order walks), R6's seed 6 6.2. Never raised without the user.
pub const K_PER_ATOM: f64 = 6.5;

/// The largest of each edit's work over its measure (`measures`), past the first step (the state's own from ∅).
pub fn k_of(prog: &Program, chain: &Chain, works: &[StepWork], texts: &dyn Texts) -> Result<f64, String> {
    let m = measures(prog, chain, texts)?;
    Ok(works.iter().zip(&m).skip(1).map(|(w, &m)| (w.0 + w.1 + w.2 + w.4) as f64 / m.max(1) as f64).fold(0.0, f64::max))
}

/// One grid case of rung `rung` at `seed`: a program, a chain and the edits doubled; every checker, and whether C8
/// compared, C8's k (0 where the program is not keyed), the program's atoms and its longest body. Its failure is the
/// case printed whole, ready to be a named case.
pub fn grid_case(bench: &mut Bench, atoms: Atoms, rung: u32, seed: u64) -> Result<(bool, f64, usize, usize), String> {
    let (prog, chain, edits, kinds) = drawn_case(rung, seed);
    let label = format!("R{rung} seed {seed}");
    let (compared, k) = case(bench, atoms, &prog, &chain, &edits, &label).map_err(|b| format!("{label}: {} broken: {}\nkinds: {kinds:?}\n{}", b.id, b.what, pasted(&prog, &chain, &edits)))?;
    Ok((compared, k, prog.atoms(), prog.longest()))
}

/// Grid case `seed` of rung `rung`, drawn: its program, its chain, the edits doubled for C8, and the chain's kinds.
pub fn drawn_case(rung: u32, seed: u64) -> (Program, Chain, Chain, Vec<super::draw::Kind>) {
    let f = super::draw::Features::of(rung);
    let rng = Rng::new(seed ^ (u64::from(rung) << 32));
    let mut rng = if f.calls { rng.texts() } else { rng };
    // Every other seed draws until its program is keyed, so C8 compares one case in eight at least at every rung (a
    // program with recursion, from R8, is drawn keyed one time in ten; one with negations, a few times in sixteen).
    let prog = loop {
        let p = super::draw::program(&mut rng, f);
        if seed % 2 == 1 || p.keyed() {
            break p;
        }
    };
    // Chains of 4 to 8 steps (§2), their kinds the rung's (`draw::kinds`).
    let steps = 4 + rng.below(5);
    let draw = super::draw::kinds(f);
    let (chain, kinds) = super::draw::chain_of(&mut rng, steps, &draw);
    let (edits, _) = super::draw::chain_of(&mut rng, 5, &draw);
    (prog, chain, edits, kinds)
}

/// The checkers of answers alone over `prog` and `chain` (the oracle, the laws, C6's pairs; no C8): what every order a
/// chain's joins run in must give (the *Priced Chain Orders* page, P1).
pub fn answers(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain) -> Result<(), Broken> {
    if super::spec::reads_heads(prog) {
        strata_run(bench, atoms, prog, chain)?;
        for alone in [0, 1] {
            strata_run(bench, atoms, prog, &super::draw::coalesced(chain, alone)).map_err(|b| broken("C6", format!("{}: {}", b.id, b.what)))?;
        }
        return Ok(());
    }
    laws(bench, atoms, prog, chain)
}

/// A case as a named test's call (`named`), to paste.
pub fn pasted(prog: &Program, chain: &Chain, edits: &Chain) -> String {
    use super::draw::chain_text;
    format!("named({:?},\n    {:?},\n    {:?});", prog.to_string(), chain_text(chain), chain_text(edits))
}

/// Every checker over one case: `prog` over `chain`, then the edits `edits` over its last state at N and 2N (C8).
/// With whether C8 compared, and C8's k (0 where the program is not keyed).
pub fn case(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain, edits: &Chain, label: &str) -> Result<(bool, f64), Broken> {
    let traced = |b: Broken| {
        super::trace::broken(label, prog, &b);
        b
    };
    // A program whose bodies read its own heads runs as strata (R6), staged; one that reads inputs alone, as one wave.
    if super::spec::reads_heads(prog) {
        return strata_laws(bench, atoms, prog, chain, edits, label).map_err(traced);
    }
    laws(bench, atoms, prog, chain).map_err(traced)?;
    let (works, amortized, compared) = doubling(bench, atoms, prog, chain, edits, label).map_err(traced)?;
    let k = guarantees(prog, &doubled(chain, edits), &works, &amortized, compared, &super::AtomTexts::of(&bench.dir, atoms)).map_err(traced)?;
    Ok((compared, k))
}

/// A named case (§1): `program`'s text, its chain and its edits as `draw::chain_text` writes them, every checker; its
/// failure names the checker.
pub fn named(bench: &mut Bench, atoms: Atoms, program: &str, chain: &str, edits: &str) -> Result<(bool, f64), String> {
    let prog = super::spec::parse(program)?;
    let (chain, edits) = (super::draw::parse_chain(chain)?, super::draw::parse_chain(edits)?);
    case(bench, atoms, &prog, &chain, &edits, "named").map_err(|b| format!("{} broken: {}\n{}", b.id, b.what, pasted(&prog, &chain, &edits)))
}

/// `chain` over the staged pipeline's inputs: the schema's, then the empty inputs (`super::staged_shapes`).
fn staged_chain(chain: &Chain) -> Chain {
    let empties = super::staged_shapes::<false>().len() - INPUTS.len();
    chain.iter().map(|step| step.iter().cloned().chain(std::iter::repeat_n(Vec::new(), empties)).collect()).collect()
}

/// Each edit of a staged run: each stage's work, its wave's launches (`own_phases`), and its phases.
pub type StagedWork = Vec<Vec<(crate::contract::Work, u64, Vec<PhaseRow>, u64)>>;

/// Whether `prog` has a recursive head: it runs over levelled outputs (`super::Layered<true>`), Δfix's rounds.
pub fn has_recursion(prog: &Program) -> bool {
    prog.heads().iter().any(|h| prog.recursive(h))
}

/// `prog` staged by strata (Δphase) over `chain` on `bench`: L6 (each stratum's output the composed function's at
/// every state, and a stratum whose every input is the identity cut off: no work, no launch), C1 (the composed
/// outputs the oracle's) and, for a program with recursion, C13. With each step's stages, by the chain's steps.
pub fn strata_run(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain) -> Result<StagedWork, Broken> {
    strata_run_ends(bench, atoms, prog, chain).map(|r| r.0)
}

/// `strata_run`, and each step's end's work the run amortizes (`amortized`: the outputs' roll-ups, the plan, the
/// traces it folds whole), by the chain's steps.
pub fn strata_run_ends(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain) -> Result<(StagedWork, Vec<u64>), Broken> {
    if has_recursion(prog) { strata_run_as::<true>(bench, atoms, prog, chain) } else { strata_run_as::<false>(bench, atoms, prog, chain) }
}

/// C13 at state `k` (0364): each recursive row's level, as the threaded pipeline holds it, has a witness from below
/// (a derivation whose rows of its own part are all of lower levels); after the first edit (from ∅) each is the
/// oracle's cold level.
fn levels_hold(prog: &Program, k: usize, live: &[Rows], whole: &[Vec<Rows>], producer: &[Option<usize>], texts: &dyn Texts) -> Result<(), Broken> {
    let db = INPUTS.iter().zip(live).map(|(&(n, _), rows)| (n.to_string(), rows.clone())).collect();
    let e = prog.eval(&db, texts).map_err(|e| broken("oracle", e))?;
    let mut levels: std::collections::BTreeMap<String, std::collections::BTreeMap<Vec<i64>, u32>> = Default::default();
    for (j, &(name, n)) in OUTPUTS.iter().enumerate() {
        if let (Some(t), true) = (producer[j], prog.recursive(name)) {
            levels.insert(name.into(), whole[t][j].iter().map(|r| (r[..n].to_vec(), r[n] as u32)).collect());
        }
    }
    for (name, rows) in &levels {
        if k == 1 && e.levels.get(name).is_some_and(|cold| cold != rows) {
            return Err(broken("C13", format!("{name}'s levels after the first edit (from ∅): {rows:?}, want the cold levels {:?}", e.levels[name])));
        }
        for (row, &l) in rows {
            if l == 0 || prog.witness(name, row, l, &e.rows, &levels, texts).is_none() {
                return Err(broken("C13", format!("state {k}: {name}{row:?} at level {l} has no derivation from rows below it ({rows:?})")));
            }
        }
    }
    Ok(())
}

fn strata_run_as<const LV: bool>(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain) -> Result<(StagedWork, Vec<u64>), Broken> {
    let st = super::staged::<LV>(bench, atoms, prog).map_err(|e| broken("lowering", e))?;
    let wide = staged_chain(chain);
    let mut feed = crate::contract::Feed::new(&st.shapes, &st.patterns, &wide).map_err(|e| broken("setup", e))?;
    let mut stages: Vec<Box<dyn crate::contract::Stage + '_>> = Vec::new();
    for w in &st.waves {
        stages.push(Box::new(crate::contract::Staged::new(w, &mut bench.dir).map_err(|e| broken("setup", e))?));
    }
    let live = states(chain);
    let n = st.waves.len();
    let mut steps: StagedWork = Vec::new();
    // Each state's composed outputs and the stages' whole outputs, held to the oracle after the run (its texts the
    // atoms' then: the texts the run made).
    let mut seen: Vec<(usize, Vec<Rows>, Vec<Vec<Rows>>)> = Vec::new();
    bench.dir.validate(true);
    super::trace::start();
    let mut check = |k: usize, composed: &[Vec<Rows>], at: &[crate::contract::StageStep], whole: &[Vec<Rows>]| -> Result<(), crate::contract::Broken> {
        let mut got: Vec<Rows> = vec![Rows::new(); 2 * OUTPUTS.len()];
        for (j, p) in st.producer.iter().enumerate() {
            if let Some(t) = *p {
                got[j] = composed[t][j].clone();
                got[OUTPUTS.len() + j] = composed[t][OUTPUTS.len() + j].clone();
            }
        }
        seen.push((k, got, whole.to_vec()));
        // The steps by the chain's: state 0 is ∅, before its first.
        if k == 0 {
            return Ok(());
        }
        super::trace::keep(k - 1, at.iter().flat_map(|s| s.3.iter().cloned()).collect());
        steps.push(at.iter().map(|(w, _, l, _)| {
            let own = own_phases(l.clone());
            (w.clone(), wave_launches(&own), own, lsm(l))
        }).collect());
        Ok(())
    };
    // The step's end (P6): the program planned for the next step over every relation its waves read or write, an input
    // bound between its head at the last step's end and now, an output at its head now (`planned`); each trace the
    // plan lists folded whole.
    let mut last_in = vec![None; st.shapes.len()];
    let out_ports = <super::Layered<LV> as crate::contract::PortSet>::ports().outs;
    let mut plan_end = |cx: &mut crate::contract::Cx<'_>, feed: &mut crate::contract::Feed<'_>, stages: &mut [Box<dyn crate::contract::Stage + '_>]| -> Result<(), String> {
        // An identity step (no input changed) plans nothing: it launches nothing (C4).
        if last_in == feed.heads {
            return Ok(());
        }
        let mut rels: Vec<(u32, usize, Option<BlockId>, Option<BlockId>)> = Vec::new();
        for (p, pat) in st.patterns.iter().enumerate() {
            if let Some((_, s)) = *pat {
                rels.push((s, st.shapes[p].columns.len(), last_in[p], feed.heads[p]));
            }
        }
        for (j, t) in st.producer.iter().enumerate() {
            if let Some(t) = *t {
                let tr = &stages[t].instance().outs[j];
                rels.push((st.waves[t].outs[j], out_ports[j].shape.columns.len(), None, tr.head()));
            }
        }
        let folds = crate::wave::plan_step(cx.ops, cx.dir, &st.waves[0].chains, &rels)?;
        for (p, pat) in st.patterns.iter().enumerate() {
            if pat.is_some_and(|(_, s)| folds.contains(&s)) {
                feed.fold_whole(cx.ops, cx.dir, p)?;
            }
        }
        for (j, t) in st.producer.iter().enumerate() {
            if let Some(t) = *t
                && folds.contains(&st.waves[t].outs[j])
            {
                stages[t].instance_mut().outs[j].fold_whole(cx.ops, cx.dir, crate::op::Tiling::WHOLE)?;
            }
        }
        last_in.clone_from(&feed.heads);
        Ok(())
    };
    let mut ends: Vec<u64> = Vec::new();
    let mut end = |cx: &mut crate::contract::Cx<'_>, feed: &mut crate::contract::Feed<'_>, stages: &mut [Box<dyn crate::contract::Stage + '_>]| -> Result<(), String> {
        let planned = plan_end(cx, feed, stages);
        // The step's end's work (its outputs' roll-ups, the plan, the folds whole), the run's to amortize.
        ends.push(amortized(&cx.dir.take_work()));
        planned
    };
    let ran = crate::contract::pipeline_laws_with(bench, &mut feed, &vec![Vec::new(); wide.len() + 1], &mut stages, &st.wires, &vec![Vec::new(); n], &mut check, &mut end);
    super::trace::stop();
    bench.dir.validate(false);
    let texts = super::AtomTexts::of(&bench.dir, atoms);
    for (k, got, whole) in &seen {
        let at = |b: Broken| broken(b.id, format!("step {k}: {}", b.what));
        let want = expected(prog, &live[*k], &texts).map_err(|e| at(broken("oracle", e)))?;
        if *got != want {
            return Err(at(broken("C1", format!("state {k}: the composed strata's rows\n  {}\nwant the oracle's\n  {}", show(got), show(&want)))));
        }
        if LV {
            levels_hold(prog, *k, &live[*k], whole, &st.producer, &texts).map_err(at)?;
        }
    }
    ran.map_err(|b| broken(b.law, format!("step {}: {}", b.step, b.what)))?;
    // The steps by the chain's: state 0's end (∅) amortizes nothing.
    Ok((steps, ends.get(1..).unwrap_or_default().to_vec()))
}

/// R6's checkers of `prog` over `chain` and `edits`: `strata_run` over the chain and over it with its steps paired
/// (C6); then C8 over the doubled state (`guarantees`, over the stages' summed work and each step's amortized work,
/// its end's included) and C11 (each stage's wave launches its chains' for each round its data runs, `one_line`, at
/// every edit it was not cut off at). With whether C8 compared, and k.
pub fn strata_laws(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain, edits: &Chain, case: &str) -> Result<(bool, f64), Broken> {
    strata_run(bench, atoms, prog, chain)?;
    for alone in [0, 1] {
        strata_run(bench, atoms, prog, &super::draw::coalesced(chain, alone)).map_err(|b| broken("C6", format!("{}: {}", b.id, b.what)))?;
    }
    let runs = doubled(chain, edits);
    let mut works = Vec::new();
    let mut ends: Vec<Vec<u64>> = Vec::new();
    let mut changes = Vec::new();
    for (size, c) in ["N", "2N"].into_iter().zip(&runs) {
        changes.push(output_changes(prog, c, &super::AtomTexts::of(&bench.dir, atoms))?);
        let (staged, ended) = strata_run_ends(bench, atoms, prog, c)?;
        if super::trace::on() {
            // The staged steps are the chain's: step k the edit from state k to k + 1 (as `k_of` reads them).
            let parts = measure_parts(prog, c, &super::AtomTexts::of(&bench.dir, atoms)).map_err(|e| broken("oracle", e))?;
            for (k, stages) in staged.iter().enumerate() {
                let rows: Vec<(&crate::contract::Work, u64, &[PhaseRow], u64)> = stages.iter().map(|s| (&s.0, walked(&s.2), s.2.as_slice(), s.3)).collect();
                super::trace::edit(super::trace::Case { label: case, program: prog }, size, k, &super::trace::change(&c[k]), parts.get(k).copied().unwrap_or_default(), &rows);
            }
        }
        works.push(staged);
        ends.push(ended);
    }
    let compared = prog.keyed() && changes[0][1..] == changes[1][1..];
    let stages = works[0].first().map_or(0, Vec::len);
    for s in 0..stages {
        let made: BTreeSet<(u64, u64)> = works[0][1..].iter().map(|w| (gates(&w[s].2), w[s].1)).filter(|&(_, l)| l > 0).collect();
        if !one_line(&made) {
            // The phases whose launches differ between the first edit of the fewest and the first of the most.
            let edit = |n: (u64, u64)| works[0][1..].iter().position(|w| (gates(&w[s].2), w[s].1) == n).map_or(0, |k| k + 1);
            let (lo, hi) = (edit(*made.first().expect("two")), edit(*made.last().expect("two")));
            let launches = |k: usize| works[0][k][s].2.iter().map(|p| (p.0.clone(), p.1)).collect::<std::collections::BTreeMap<_, _>>();
            let (a, b) = (launches(lo), launches(hi));
            let diff: Vec<String> = a.keys().chain(b.keys()).collect::<BTreeSet<_>>().into_iter().filter(|p| a.get(*p) != b.get(*p)).map(|p| format!("{p} {:?} at edit {lo}, {:?} at edit {hi}", a.get(p), b.get(p))).collect();
            return Err(broken("C11", format!("stage {s}'s edits' (gates, launches) lie on no one line: {made:?}; {}", diff.join("; "))));
        }
    }
    // The stages' work summed a step, and each step's amortized work: its stages' log-structured work and its end's.
    let summed: Vec<Vec<StepWork>> = works.iter().map(|ws| ws.iter().map(|w| w.iter().fold((0, 0, 0, 0, 0, 0), |a, s| (a.0 + s.0.rows_read, a.1 + s.0.probes, a.2 + s.0.rows_written, a.3 + s.1, a.4 + walked(&s.2), a.5 + scanned(&s.0)))).collect()).collect();
    let amortized: Vec<Vec<u64>> = works.iter().zip(&ends).map(|(ws, e)| ws.iter().enumerate().map(|(k, w)| w.iter().map(|s| s.3).sum::<u64>() + e.get(k).copied().unwrap_or(0)).collect()).collect();
    let k = guarantees(prog, &runs, &summed, &amortized, compared, &super::AtomTexts::of(&bench.dir, atoms))?;
    Ok((compared, k))
}

/// R8's program: a closure (`reach(x, z) :- reach(x, y), edge(y, z)`, in the schema's names).
pub const R8_PROGRAM: &str = "q(x, y) :- e(x, y).\nq(x, z) :- q(x, y), e(y, z).\n";

/// R10's programs: two relations in one component (mutual recursion: `q` and `r` reach each other, each rule reading
/// the part once), and a body that reads its part twice (non-linear: a round's source one atom, the other probing the
/// run's rows by their pattern's index).
pub const R10_PROGRAMS: [&str; 2] = [
    "q(x, y) :- e(x, y).\nr(x, z) :- q(x, y), f(y, z).\nq(x, z) :- r(x, y), e(y, z).\n",
    "q(x, y) :- e(x, y).\nq(x, z) :- q(x, y), q(y, z).\n",
];

/// R11's program: a recursive part over a negated lower stratum (`p`), a counted head above it (`r`, a projection of
/// `q`) and a negation above it (`s`).
pub const R11_PROGRAM: &str = "p(x) :- g(x).\nq(x, y) :- e(x, y), !p(y).\nq(x, z) :- q(x, y), e(y, z), !p(z).\nr(x, x) :- q(x, _).\ns(x, y, y) :- e(x, y), !q(y, x).\n";

/// R12's program: a cross-file join (`e`'s document is its first column, `f`'s its own), a head that projects the
/// document away (counted), a closure across documents and a negation of another document's rows.
pub const R12_PROGRAM: &str = "q(x, z) :- e(x, y), f(y, z).\np(y) :- e(_, y).\nr(x, y) :- e(x, y).\nr(x, z) :- r(x, y), e(y, z).\ns(x, y, y) :- f(x, y), !e(y, x).\n";

/// R13's named cases (the *Incremental Primitives* page, §9), each a program, its chain and its edits
/// (`draw::chain_text`'s form): a made text interned by two documents; a text gone and back keeps its atom; an
/// arithmetic filter flipped by a rewrite; a concatenation run backwards.
pub const R13_CASES: [(&str, &str, &str); 8] = [
    ("q(d, t) :- e(d, a), t = @str_concat(a, \"z\").\n", "+e(1, \"a\") +e(2, \"a\") +e(2, \"b\"); -e(1, \"a\"); -e(2, \"a\"); +e(1, \"a\")", "+e(3, \"a\"); -e(2, \"b\"); +e(2, \"b\") -e(3, \"a\")"),
    ("q(d, u) :- e(d, a), u = @sql_upper(a).\n", "+e(1, \"xa\") +e(1, \"b\"); -e(1, \"xa\"); +e(1, \"xa\")", "+e(2, \"xa\"); -e(1, \"b\"); -e(2, \"xa\")"),
    (
        "q(x, y) :- e(x, y), y = x + 2.\np(x) :- e(x, y), z = y * 2, z > 10.\n",
        "+e(1, 3) +e(2, 3) +e(4, 6); -e(2, 3) +e(2, 4); -e(1, 3) +e(1, 6); -e(4, 6) +e(4, 5)",
        "+e(5, 7); -e(1, 6) +e(1, 3); -e(5, 7)",
    ),
    (
        "q(x, s) :- e(x, t), t = @str_concat(s, \"b\").\n",
        "+e(1, \"ab\") +e(2, \"xb\") +e(3, \"ba\"); -e(3, \"ba\") +e(3, \"bab\"); -e(1, \"ab\") +e(1, \"abb\"); -e(2, \"xb\") +e(2, \"XB\")",
        "+e(5, \"cb\"); -e(1, \"abb\"); +e(1, \"bb\")",
    ),
    // T10: `match`, its whole text, binding a group, reading one bound before it, and negated.
    (
        "q(d, a) :- e(d, s), match(\"(?P<a>a+)b+\", s).\np(d) :- e(d, s), !match(\"a.*\", s).\nr(d, a) :- f(d, a), e(d, s), match(\"(?P<a>a+)b+\", s).\n",
        "+e(1, \"ab\") +e(2, \"bab\") +e(3, \"aab\") +f(1, \"a\") +f(3, \"a\"); -e(1, \"ab\") +e(1, \"abb\") +f(3, \"aa\"); -e(3, \"aab\"); +e(3, \"abab\") +e(2, \"ab\")",
        "+e(4, \"aab\"); -e(2, \"bab\"); +e(2, \"bb\") -e(4, \"aab\")",
    ),
    // T10: `match_all`'s rows: each match its ordinal and a group, or its start.
    (
        "s(d, k, b) :- e(d, x), match_all(\"(?P<b>[ab])b\", x, k, _, _).\nr(d, t) :- e(d, x), match_all(\"b+\", x, _, t, _).\n",
        "+e(1, \"abab\") +e(2, \"bab\"); +e(3, \"bb\") -e(2, \"bab\"); -e(1, \"abab\") +e(1, \"abb\")",
        "+e(4, \"bab\"); -e(3, \"bb\"); +e(3, \"abab\") -e(4, \"bab\")",
    ),
    // T10: the regex functions: a replacement's `$1`, a folded test, a pattern regex refuses (`rx` 0), a count, a group
    // by its number.
    (
        "q(d, y) :- e(d, x), y = @rx_replace(x, \"a(b?)\", \"[$1]\").\np(d) :- e(d, x), 1 = @irx(x, \"^ab\"), 0 = @rx(x, \"(\").\nr(d, n) :- e(d, x), n = @count_matches(\"a\", x).\ns(d, x, y) :- e(d, x), y = @rx_extract(x, \"(a)(b)\", 2).\n",
        "+e(1, \"AB\") +e(2, \"bab\") +e(3, \"aB\"); -e(2, \"bab\") +e(2, \"abab\"); -e(1, \"AB\") +e(1, \"xa\")",
        "+e(4, \"ab\"); -e(3, \"aB\"); +e(3, \"AB\") -e(4, \"ab\")",
    ),
    // T10: a group by its name, a replacement, and patterns from data (each compiled when a wave first reads it).
    (
        "q(d, y) :- e(d, x), y = @rx_group(x, \"(?P<g>b+)a\", \"g\").\nr(d, y) :- e(d, x), y = @replace_all(x, \"b\", \"x\").\np(d) :- f(d, re), e(d, x), match(re, x).\ns(d, re, n) :- f(d, re), e(d, x), n = @count_matches(re, x).\n",
        "+e(1, \"bab\") +e(2, \"aba\") +f(1, \"b\") +f(2, \"aba\"); +f(1, \"ab\"); -e(2, \"aba\") +e(2, \"ab\"); -f(1, \"b\")",
        "+f(2, \"ab\"); +e(1, \"abab\"); -f(2, \"aba\") -e(1, \"bab\")",
    ),
];

/// P7's heavy key (the *Priced Chain Orders* page, §5a): its program, its chain and its edits (`draw::chain_text`'s
/// form). `e(1, _)` a hundred rows, `f(1, _)` three: `g(1)` coming binds `x`, and `f`, in `e`'s group, proposes.
pub fn heavy_key_case() -> (&'static str, String, &'static str) {
    let heavy: String = (0..100).map(|y| format!("+e(1, {y}) ")).collect();
    let chain = format!("{heavy}+f(1, 3) +f(1, 7) +f(1, 200) +g(2) +e(2, 3) +f(2, 3); +g(1); -f(1, 7) +f(1, 9); -g(1)");
    ("q(x, y) :- g(x), e(x, y), f(x, y).\n", chain, "+g(1); -f(1, 3); -g(1) +f(1, 3)")
}

/// P8's case (the *Priced Chain Orders* page): `q(x, y) :- g(x), e(x, y), f(x, _).` with `.shape f bound y` (decision
/// 0137). `g`'s term would test `f` as soon as `g` binds `x`; the hint holds it back until `e` binds `y`. `f`'s term,
/// whose change is `f`, is never held back. A chain, and the edits past it.
pub fn hint_case() -> (&'static str, &'static str, &'static str) {
    (
        "q(x, y) :- g(x), e(x, y), f(x, _).\n.shape f bound y\n",
        "+e(1, 2) +e(1, 3) +f(1, 5) +f(1, 6) +e(2, 4) +g(2); +g(1); -f(1, 5); -e(1, 2) +f(2, 8)",
        "+g(3) +e(3, 1) +f(3, 1); -g(1); +g(1) -f(2, 8)",
    )
}

/// R0's programs: J3's four rules and J4's two negations, in the schema's names.
pub const R0_PROGRAMS: [&str; 2] = [
    "q(x, z) :- e(x, y), e(y, z).\nr(x, t) :- e(x, y), f(y, t), t != 3.\ns(x, y, t) :- e(x, y), f(y, t).\np(x) :- e(x, _).\n",
    "q(x, y) :- e(x, y), !f(y, _).\np(x) :- e(x, y), !f(y, 3), !e(y, x).\n",
];

/// R6's program: three strata, a counted head read by a set head, a stratum whose change cancels.
pub const R6_PROGRAM: &str = "q(x, y) :- e(x, y).\nr(x, x) :- q(x, x).\ns(x, x, x) :- r(x, _).\np(x) :- q(x, _).\n";

/// One case of a fixed program `text` at `seed`: a chain of eight edits and five more doubled; every checker (as
/// strata where its bodies read its heads), C8 required to compare where the program is keyed.
pub fn program_case(bench: &mut Bench, atoms: Atoms, text: &str, seed: u64) -> Result<(), String> {
    let prog = super::spec::parse(text)?;
    let mut rng = Rng::new(seed);
    let (chain, kinds) = super::draw::chain(&mut rng, 8);
    let (edits, _) = super::draw::chain(&mut rng, 5);
    let label = format!("named seed {seed}");
    let fail = |b: Broken| {
        super::trace::broken(&label, &prog, &b);
        format!("seed {seed}: {} broken: {}\nprogram:\n{prog}kinds: {kinds:?}\nchain: {chain:?}", b.id, b.what)
    };
    let compared = if super::spec::reads_heads(&prog) {
        strata_laws(bench, atoms, &prog, &chain, &edits, &label).map_err(fail)?.0
    } else {
        laws(bench, atoms, &prog, &chain).map_err(fail)?;
        let (works, amortized, compared) = doubling(bench, atoms, &prog, &chain, &edits, &label).map_err(fail)?;
        guarantees(&prog, &doubled(&chain, &edits), &works, &amortized, compared, &super::AtomTexts::of(&bench.dir, atoms)).map_err(fail)?;
        compared
    };
    if prog.keyed() && !compared {
        return Err(format!("seed {seed}: C8 compared nothing\nprogram:\n{prog}"));
    }
    Ok(())
}
