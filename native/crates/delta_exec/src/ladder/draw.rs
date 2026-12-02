//! The ladder's generators (the *Delta Join Ladder*, §2, §4): programs from the features of the rungs reached, facts
//! over a small domain, and chains of edits drawn from the catalogue of edits that break delta engines. Fixed seeds:
//! a failure is printed whole and runs again the same.

use super::spec::{Lit, Op, Program, Rule, Term};
use super::{INPUTS, OUTPUTS};
use crate::contract::Chain;
use std::collections::BTreeSet;

/// The values facts and constants take: small, so rows join, repeat and form cycles.
pub const DOMAIN: i64 = 5;

/// A seeded stream of numbers.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d).wrapping_add(1))
    }

    pub fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(self.0)
    }

    /// A number below `n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.word() % n.max(1) as u64) as usize
    }

    /// True `p` percent of the time.
    pub fn odds(&mut self, p: u64) -> bool {
        self.word() % 100 < p
    }

    pub fn value(&mut self) -> i64 {
        self.below(DOMAIN as usize) as i64
    }
}

/// What a rung's programs may use (the *Delta Join Ladder*, §5): each rung adds one.
#[derive(Clone, Copy, Debug)]
pub struct Features {
    /// The most positive atoms that bind (R1: one; R2, R3: two; R4: four).
    pub atoms: usize,
    /// A relation read twice in a body (R4).
    pub self_join: bool,
    /// Comparisons and fully bound atoms (R3).
    pub filters: bool,
    /// Several rules of one head (R5).
    pub unions: bool,
    /// Negated atoms (R7).
    pub neg: bool,
    /// Bodies that read lower heads (R6): a rule of output `h` may read outputs before it.
    pub strata: bool,
    /// A linear recursion (R8): a head with a rule that reads it once.
    pub recursion: bool,
}

impl Features {
    /// The features of every rung up to `rung`.
    pub fn of(rung: u32) -> Features {
        // R8's recursion only adds (its edits add rows): no negation, whose rows added take derivations away.
        Features { atoms: match rung { 0 | 1 => 1, 2 | 3 => 2, _ => 4 }, self_join: rung >= 4, filters: rung >= 3, unions: rung >= 5, neg: rung == 7 || rung >= 9, strata: rung >= 6, recursion: rung >= 8 }
    }
}

/// A program of one to three rules over the schema, drawn from `f`; with recursion, one head's base rule and its
/// recursive rule besides.
pub fn program(rng: &mut Rng, f: Features) -> Program {
    let n = 1 + rng.below(3);
    let mut rules = Vec::new();
    let mut heads = BTreeSet::new();
    if f.recursion {
        let h = rng.below(OUTPUTS.len());
        heads.insert(h);
        rules.push(rule(rng, f, h, false));
        rules.push(rule(rng, f, h, true));
    }
    for _ in 0..n {
        let free: Vec<usize> = (0..OUTPUTS.len()).filter(|h| f.unions || !heads.contains(h)).collect();
        let Some(&h) = free.get(rng.below(free.len())) else { break };
        heads.insert(h);
        rules.push(rule(rng, f, h, false));
    }
    Program { rules }
}

/// A rule of output `head`; `own`, a recursive one: its first atom its head's relation (read once: a linear recursion).
fn rule(rng: &mut Rng, f: Features, head: usize, own: bool) -> Rule {
    let mut bound: Vec<String> = Vec::new();
    let mut body = Vec::new();
    let atoms = 1 + rng.below(f.atoms);
    let mut used = BTreeSet::new();
    // The relations a body reads: the inputs, and with strata the outputs before its head's.
    let rels: Vec<(&str, usize)> = INPUTS.iter().copied().chain(OUTPUTS[..if f.strata { head } else { 0 }].iter().copied()).collect();
    for i in 0..atoms {
        let choices: Vec<usize> = (0..rels.len()).filter(|r| f.self_join || !used.contains(r)).collect();
        let r = if own && i == 0 { usize::MAX } else { choices[rng.below(choices.len())] };
        used.insert(r);
        let (name, arity) = if r == usize::MAX { OUTPUTS[head] } else { rels[r] };
        let mut args = Vec::new();
        let mut here: Vec<String> = Vec::new();
        for _ in 0..arity {
            let t = if i > 0 && !bound.is_empty() && rng.odds(50) {
                Term::Var(bound[rng.below(bound.len())].clone())
            } else if !here.is_empty() && rng.odds(10) {
                // A variable repeated in its atom.
                Term::Var(here[rng.below(here.len())].clone())
            } else if rng.odds(12) {
                Term::Wild
            } else if rng.odds(12) {
                Term::Num(rng.value())
            } else {
                let v = format!("v{}", bound.len() + here.len());
                here.push(v.clone());
                Term::Var(v)
            };
            args.push(t);
        }
        bound.extend(here);
        body.push(Lit::Atom { rel: name.into(), args, neg: false });
    }
    let pick = |rng: &mut Rng, bound: &[String]| -> Term {
        if !bound.is_empty() && rng.odds(80) { Term::Var(bound[rng.below(bound.len())].clone()) } else { Term::Num(rng.value()) }
    };
    if f.filters {
        for _ in 0..rng.below(3) {
            if bound.is_empty() {
                break;
            }
            let a = Term::Var(bound[rng.below(bound.len())].clone());
            let b = pick(rng, &bound);
            body.push(Lit::Cmp { a, op: Op::ALL[rng.below(6)], b });
        }
        if rng.odds(30) {
            // A fully bound atom: a test.
            let r = rng.below(INPUTS.len());
            let args = (0..INPUTS[r].1).map(|_| pick(rng, &bound)).collect();
            body.push(Lit::Atom { rel: INPUTS[r].0.into(), args, neg: false });
        }
    }
    if f.neg {
        for _ in 0..rng.below(3) {
            let r = rng.below(rels.len());
            let args = (0..rels[r].1).map(|_| if rng.odds(25) { Term::Wild } else { pick(rng, &bound) }).collect();
            body.push(Lit::Atom { rel: rels[r].0.into(), args, neg: true });
        }
    }
    let args = (0..OUTPUTS[head].1).map(|_| pick(rng, &bound)).collect();
    Rule { head: OUTPUTS[head].0.into(), args, body }
}

/// An edit's kind (the *Delta Join Ladder*, §4), named in a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    FromEmpty,
    Add,
    Remove,
    Both,
    Identity,
    ToEmpty,
    Rewrite,
    Undo,
}

/// A chain of `steps` edits of the schema's inputs, the first from ∅, each step's kind drawn from the rest; each a set
/// change of the live rows.
pub fn chain(rng: &mut Rng, steps: usize) -> (Chain, Vec<Kind>) {
    chain_of(rng, steps, &[Kind::Add, Kind::Remove, Kind::Both, Kind::Identity, Kind::ToEmpty, Kind::Rewrite, Kind::Undo])
}

/// A chain whose edits only add (R8: Δfix's adds), the first from ∅.
pub fn adding(rng: &mut Rng, steps: usize) -> (Chain, Vec<Kind>) {
    chain_of(rng, steps, &[Kind::Add, Kind::Identity])
}

/// A chain whose steps after the first are of the kinds `draw`.
pub fn chain_of(rng: &mut Rng, steps: usize, draw: &[Kind]) -> (Chain, Vec<Kind>) {
    let mut live: Vec<BTreeSet<Vec<i64>>> = vec![BTreeSet::new(); INPUTS.len()];
    let mut chain: Chain = Vec::new();
    let mut kinds = Vec::new();
    let row = |rng: &mut Rng, p: usize| -> Vec<i64> { (0..INPUTS[p].1).map(|_| rng.value()).collect() };
    for s in 0..steps {
        let kind = if s == 0 { Kind::FromEmpty } else { draw[rng.below(draw.len())] };
        let mut step: Vec<Vec<(Vec<i64>, i32)>> = vec![Vec::new(); INPUTS.len()];
        let add = |rng: &mut Rng, live: &mut Vec<BTreeSet<Vec<i64>>>, step: &mut Vec<Vec<(Vec<i64>, i32)>>, p: usize, n: usize| {
            for _ in 0..n {
                let r = row(rng, p);
                if !live[p].contains(&r) && !step[p].iter().any(|(x, _)| *x == r) {
                    step[p].push((r, 1));
                }
            }
        };
        let remove = |rng: &mut Rng, live: &BTreeSet<Vec<i64>>, step: &mut Vec<(Vec<i64>, i32)>, n: usize| {
            for r in live.iter().filter(|_| rng.below(live.len().max(1)) < n) {
                step.push((r.clone(), -1));
            }
        };
        match kind {
            Kind::FromEmpty => {
                for p in 0..INPUTS.len() {
                    let n = 4 + rng.below(8);
                    add(rng, &mut live, &mut step, p, n);
                }
            }
            Kind::Add => {
                let p = rng.below(INPUTS.len());
                let n = 1 + rng.below(4);
                add(rng, &mut live, &mut step, p, n);
            }
            Kind::Remove => {
                let p = rng.below(INPUTS.len());
                remove(rng, &live[p], &mut step[p], 2);
            }
            Kind::Both => {
                let (a, b) = (rng.below(INPUTS.len()), rng.below(INPUTS.len()));
                remove(rng, &live[a], &mut step[a], 1);
                let n = 1 + rng.below(3);
                add(rng, &mut live, &mut step, b, n);
                add(rng, &mut live, &mut step, a, 1);
            }
            Kind::Identity => {}
            Kind::ToEmpty => {
                let p = rng.below(INPUTS.len());
                step[p] = live[p].iter().map(|r| (r.clone(), -1)).collect();
            }
            Kind::Rewrite => {
                // A live row gone and another on its first column added, in one step.
                let p = rng.below(INPUTS.len());
                if let Some(r) = live[p].iter().nth(rng.below(live[p].len().max(1))).cloned() {
                    let mut n = r.clone();
                    let last = n.len() - 1;
                    n[last] = (n[last] + 1 + rng.value()) % DOMAIN;
                    step[p].push((r, -1));
                    if !live[p].contains(&n) {
                        step[p].push((n, 1));
                    }
                }
            }
            Kind::Undo => {
                if let Some(last) = chain.last() {
                    step = last.iter().map(|rows| rows.iter().map(|(r, d)| (r.clone(), -d)).collect()).collect();
                }
            }
        }
        for (p, rows) in step.iter().enumerate() {
            for (r, d) in rows {
                if *d > 0 {
                    live[p].insert(r.clone());
                } else {
                    live[p].remove(r);
                }
            }
        }
        chain.push(step);
        kinds.push(kind);
    }
    (chain, kinds)
}

/// Each port's live rows at each state of `chain` (the first, ∅).
pub fn states(chain: &Chain) -> Vec<Vec<BTreeSet<Vec<i64>>>> {
    let ports = chain.first().map_or(INPUTS.len(), Vec::len);
    let mut live = vec![BTreeSet::new(); ports];
    let mut out = vec![live.clone()];
    for step in chain {
        for (p, rows) in step.iter().enumerate() {
            for (r, d) in rows {
                if *d > 0 {
                    assert!(live[p].insert(r.clone()), "a chain adds a live row");
                } else {
                    assert!(live[p].remove(r), "a chain removes a row not live");
                }
            }
        }
        out.push(live.clone());
    }
    out
}

/// `chain` with each pair of steps from the first composed into one (L8): a pair that undoes itself is the identity.
pub fn coalesced(chain: &Chain) -> Chain {
    chain
        .chunks(2)
        .map(|pair| {
            (0..pair[0].len())
                .map(|p| {
                    let mut sum: std::collections::BTreeMap<Vec<i64>, i32> = std::collections::BTreeMap::new();
                    for step in pair {
                        for (r, d) in &step[p] {
                            *sum.entry(r.clone()).or_default() += d;
                        }
                    }
                    sum.into_iter().filter(|(_, d)| *d != 0).collect()
                })
                .collect()
        })
        .collect()
}
