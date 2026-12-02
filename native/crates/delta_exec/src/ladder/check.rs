//! The ladder's checkers (the *Delta Join Ladder*, §3), generic over the bench they run on: the CPU's twins, a device's
//! runner or a mixed one. Each returns the first invariant it finds broken, named by its id.
//!
//! - C1 (L2): a cold run at every state of the chain gives the oracle's rows, counts included (C7's).
//! - C2 to C5 (L1, L3, L4, L5): the contract's harness, its reference the cold run that C1 holds to the oracle.
//! - C6 (L8): the chain with its steps composed in pairs keeps every law too; a pair that undoes itself is the identity.
//! - C8 (P1): each edit costs the same over the state doubled (a disjoint copy beside it), where the oracle says the
//!   copy changes none of its outputs; and C11's launches: every step that is not the identity makes the same.
//! - C12 holds wherever these run in the crate's tests: the heap watch fails any twin's allocation.

use super::draw::{Rng, states};
use super::spec::Program;
use super::{INPUTS, OUTPUTS, input_shapes};
use crate::contract::{Bench, Chain, Instance, InPort, apply, harness_on, inputs_of};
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

/// The oracle's outputs over the inputs' live rows `live`, in the schema's output order: each derived relation's
/// rows, then each counted one's rows with their counts (a set head's counts port is empty).
pub fn expected(prog: &Program, live: &[Rows]) -> Result<Vec<Rows>, String> {
    let db = INPUTS.iter().zip(live).map(|(&(n, _), rows)| (n.to_string(), rows.clone())).collect();
    let e = prog.eval(&db)?;
    let mut out: Vec<Rows> = OUTPUTS.iter().map(|&(n, _)| e.rows.get(n).cloned().unwrap_or_default()).collect();
    for &(n, _) in &OUTPUTS {
        out.push(e.counts.get(n).map(|c| c.iter().map(|(r, k)| r.iter().copied().chain([*k]).collect()).collect()).unwrap_or_default());
    }
    Ok(out)
}

/// C1 to C6 of `prog` over `chain` on `bench`, its cache dropped at step `drop_at`.
pub fn laws(bench: &mut Bench, atoms: Atoms, prog: &Program, chain: &Chain, drop_at: usize) -> Result<(), Broken> {
    laws_against(bench, atoms, prog, prog, chain, drop_at)
}

/// `laws` of the engine's lowering of `engine`, held to the oracle's `prog`: two programs only to show the checkers
/// catch an engine that computes something else.
pub fn laws_against(bench: &mut Bench, atoms: Atoms, engine: &Program, prog: &Program, chain: &Chain, drop_at: usize) -> Result<(), Broken> {
    let op = super::op(bench, atoms, engine).map_err(|e| broken("lowering", e))?;
    for (id, chain) in [("C1-C5", chain.clone()), ("C6", super::draw::coalesced(chain))] {
        let (mut ins, heads) = inputs_of(bench, &input_shapes(), &chain).map_err(|e| broken("setup", e))?;
        // C1: the cold run at each state is the oracle's.
        for (k, live) in states(&chain).iter().enumerate() {
            let want = expected(prog, live).map_err(|e| broken("oracle", e))?;
            let at: Vec<_> = ins.iter().zip(&heads[k]).map(|(t, h)| (t, *h)).collect();
            let got = apply(&op, &mut bench.cx(), &at, &[]).map_err(|e| broken("C1", format!("state {k}: {e}")))?;
            if got != want {
                return Err(broken("C1", format!("state {k} ({id}): the cold run's rows\n  {}\nwant the oracle's\n  {}", show(&got), show(&want))));
            }
        }
        let globals = vec![Vec::new(); heads.len()];
        harness_on(&op, bench, &mut ins, &heads, &globals, drop_at.min(chain.len()), None).map_err(|b| broken(if id == "C6" { "C6" } else { b.law }, format!("step {}: {}", b.step, b.what)))?;
    }
    Ok(())
}

/// The outputs, named, for a failure's message.
pub fn show(rows: &[Rows]) -> String {
    let names: Vec<String> = OUTPUTS.iter().map(|o| o.0.to_string()).chain(OUTPUTS.iter().map(|o| format!("{}#counts", o.0))).collect();
    names.iter().zip(rows).filter(|(_, r)| !r.is_empty()).map(|(n, r)| format!("{n} {r:?}")).collect::<Vec<_>>().join("\n  ")
}

/// A step's work: rows read, probes, rows written, and the wave's launches.
pub type StepWork = (u64, u64, u64, u64);

/// C8 and C11: `prog` over the last state of `base`, then over that state and a disjoint copy of it (each value plus
/// 1000), each followed by the same `edits` (restricted to set changes of the base). Where the program is keyed (no
/// edit touches the copy) and the oracle's output change of every edit is the same at N and 2N, each edit's work is
/// too, phase by phase; and every edit that is not the identity makes as many of the wave's launches as every other (a
/// program's launches are its chains', not its data's), reading the host at most once. With whether C8 compared.
pub fn doubling(bench: &mut Bench, atoms: Atoms, prog: &Program, base: &Chain, edits: &Chain) -> Result<(Vec<StepWork>, bool), Broken> {
    let op = super::op(bench, atoms, prog).map_err(|e| broken("lowering", e))?;
    let live = states(base).pop().expect("a state");
    let first: Vec<Vec<(Vec<i64>, i32)>> = live.iter().map(|rows| rows.iter().map(|r| (r.clone(), 1)).collect()).collect();
    let mut now = live.clone();
    let mut edits = edits.clone();
    for step in &mut edits {
        for (p, rows) in step.iter_mut().enumerate() {
            rows.retain(|(r, d)| if *d > 0 { now[p].insert(r.clone()) } else { now[p].remove(r) });
        }
    }
    let copy: Vec<Vec<(Vec<i64>, i32)>> = first.iter().map(|rows| rows.iter().map(|(r, d)| (r.iter().map(|v| v + 1000).collect(), *d)).collect()).collect();
    let doubled: Vec<Vec<(Vec<i64>, i32)>> = first.iter().zip(&copy).map(|(a, b)| a.iter().chain(b).cloned().collect()).collect();
    let mut works: Vec<Vec<StepWork>> = Vec::new();
    let mut changes: Vec<Vec<usize>> = Vec::new();
    let mut ledgers: Vec<Vec<Vec<(String, u64, u64)>>> = Vec::new();
    for start in [first, doubled] {
        let chain: Chain = std::iter::once(start).chain(edits.iter().cloned()).collect();
        // The oracle's output change at each edit.
        let outs: Vec<Vec<Rows>> = states(&chain).iter().map(|l| expected(prog, l)).collect::<Result<_, _>>().map_err(|e| broken("oracle", e))?;
        changes.push(outs.windows(2).map(|w| w[0].iter().zip(&w[1]).map(|(a, b)| a.symmetric_difference(b).count()).sum()).collect());
        let (ins, heads) = inputs_of(bench, &input_shapes(), &chain).map_err(|e| broken("setup", e))?;
        let mut inst = Instance::new(&op, &mut bench.dir).map_err(|e| broken("setup", e))?;
        let mut w = Vec::new();
        let mut phases = Vec::new();
        bench.dir.take_work();
        bench.dir.validate(true);
        for k in 0..chain.len() {
            let ports: Vec<InPort<'_>> = ins.iter().enumerate().map(|(p, t)| (t, heads[k][p], heads[k + 1][p])).collect();
            let got = inst.step(&op, &mut bench.cx(), &ports, &[], None).map_err(|e| broken("C8", format!("step {k}: {e}")))?;
            // The operator's own phases: the wave's operations, and its one host read. The traces' folds are the
            // traces' (by size, amortized: their own law), not the program's.
            // A device launch's `reads` is the validation word's count, not a phase.
            let ledger: Vec<(String, u64, u64)> = bench.dir.take_work().into_iter().filter(|p| (p.op.starts_with("wave_") || p.phase == "host") && p.phase != "reads").map(|p| (format!("{}.{}", p.op, p.phase), p.launches, p.items)).collect();
            let launches = ledger.iter().filter(|l| l.0.starts_with("wave_")).map(|l| l.1).sum();
            let host: u64 = ledger.iter().filter(|l| l.0.ends_with(".host")).map(|l| l.1).sum();
            if host > 1 {
                return Err(broken("C11", format!("step {k} read the host {host} times")));
            }
            w.push((got.rows_read, got.probes, got.rows_written, launches));
            phases.push(ledger);
        }
        bench.dir.validate(false);
        works.push(w);
        ledgers.push(phases);
    }
    let compared = prog.keyed() && changes[0][1..] == changes[1][1..];
    let mixed = bench.ops.mixed_launches().is_some();
    if compared {
        for k in 1..works[0].len() {
            // A mixed runner places each launch by its seed, and the CPU and a device count a phase's items apart:
            // its phases compare only where every launch runs in one place.
            if works[0][k] != works[1][k] || (!mixed && ledgers[0][k] != ledgers[1][k]) {
                let diff: Vec<String> = ledgers[0][k].iter().zip(&ledgers[1][k]).filter(|(a, b)| a != b).map(|(a, b)| format!("{} (launches, items) {:?} at N, {:?} at 2N", a.0, (a.1, a.2), (b.1, b.2))).collect();
                return Err(broken("C8", format!("edit {k}'s work grew with the state: (rows read, probes, rows written, launches) {:?} at N, {:?} at 2N; {}", works[0][k], works[1][k], diff.join("; "))));
            }
        }
    }
    let launches: BTreeSet<u64> = edits.iter().zip(&works[0][1..]).filter(|(e, _)| e.iter().any(|r| !r.is_empty())).map(|(_, w)| w.3).collect();
    if launches.len() > 1 {
        let each: Vec<String> = works[0][1..].iter().zip(&ledgers[0][1..]).map(|(w, l)| format!("{}: {l:?}", w.3)).collect();
        return Err(broken("C11", format!("the edits made different numbers of the wave's launches: {launches:?}\n  {}", each.join("\n  "))));
    }
    Ok((works[0].clone(), compared))
}

/// One grid case of rung `rung` at `seed`: a program, a chain and the edits doubled; every checker, and whether C8
/// compared. Its failure is the case printed whole, ready to be a named case.
pub fn grid_case(bench: &mut Bench, atoms: Atoms, rung: u32, seed: u64) -> Result<bool, String> {
    let mut rng = Rng::new(seed ^ (u64::from(rung) << 32));
    let prog = super::draw::program(&mut rng, super::draw::Features::of(rung));
    let steps = 4 + rng.below(4);
    let (chain, kinds) = super::draw::chain(&mut rng, steps);
    let (edits, _) = super::draw::chain(&mut rng, 5);
    let drop_at = 1 + rng.below(steps);
    let fail = |b: Broken| format!("R{rung} seed {seed}: {} broken: {}\nprogram:\n{prog}kinds: {kinds:?}\nchain: {chain:?}", b.id, b.what);
    laws(bench, atoms, &prog, &chain, drop_at).map_err(fail)?;
    Ok(doubling(bench, atoms, &prog, &chain, &edits).map_err(fail)?.1)
}

/// R0's programs: J3's four rules and J4's two negations, in the schema's names.
pub const R0_PROGRAMS: [&str; 2] = [
    "q(x, z) :- e(x, y), e(y, z).\nr(x, t) :- e(x, y), f(y, t), t != 3.\ns(x, y, t) :- e(x, y), f(y, t).\np(x) :- e(x, _).\n",
    "q(x, y) :- e(x, y), !f(y, _).\np(x) :- e(x, y), !f(y, 3), !e(y, x).\n",
];

/// One case of a fixed program `text` at `seed`: a chain of eight edits and five more doubled; every checker, C8
/// required to compare where the program is keyed.
pub fn program_case(bench: &mut Bench, atoms: Atoms, text: &str, seed: u64) -> Result<(), String> {
    let prog = super::spec::parse(text)?;
    let mut rng = Rng::new(seed);
    let (chain, kinds) = super::draw::chain(&mut rng, 8);
    let (edits, _) = super::draw::chain(&mut rng, 5);
    let fail = |b: Broken| format!("seed {seed}: {} broken: {}\nprogram:\n{prog}kinds: {kinds:?}\nchain: {chain:?}", b.id, b.what);
    laws(bench, atoms, &prog, &chain, 1 + seed as usize % 7).map_err(fail)?;
    let (_, compared) = doubling(bench, atoms, &prog, &chain, &edits).map_err(fail)?;
    if prog.keyed() && !compared {
        return Err(format!("seed {seed}: C8 compared nothing\nprogram:\n{prog}"));
    }
    Ok(())
}
