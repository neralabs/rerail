//! The ladder's generators (the *Delta Join Ladder*, §2, §4): programs from the features of the rungs reached, facts
//! over a small domain, and chains of edits drawn from the catalogue of edits that break delta engines. Fixed seeds:
//! a failure is printed whole and runs again the same.

use super::spec::{Fun, Lit, Op, Program, Rule, Term};
use super::{INPUTS, OUTPUTS};
use crate::contract::Chain;
use std::collections::BTreeSet;

/// The fewest and most values a case's facts and constants take (§2: 8 to 32), drawn for each seed: small, so rows
/// join, repeat and form cycles.
pub const DOMAIN: (i64, i64) = (8, 32);

/// A seeded stream of numbers, and the case's domain of values (`DOMAIN`), the stream's first draw, from its base (0;
/// from R13, `TEXT_FIRST`: each value one of the ladder's texts, `super::TEXTS`).
pub struct Rng {
    state: u64,
    domain: i64,
    base: i64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng { state: seed.wrapping_mul(0x2545_f491_4f6c_dd1d).wrapping_add(1), domain: DOMAIN.0, base: 0 };
        r.domain = DOMAIN.0 + r.below((DOMAIN.1 - DOMAIN.0 + 1) as usize) as i64;
        r
    }

    /// The stream with its values the ladder's texts' atoms (R13): `TEXT_FIRST + 0..domain`.
    pub fn texts(mut self) -> Rng {
        self.base = super::TEXT_FIRST;
        self
    }

    /// How many values the case's facts and constants take: `base..base + domain`.
    pub fn domain(&self) -> i64 {
        self.domain
    }

    /// `v` brought into the domain: its distance from the base, modulo the domain.
    pub fn wrap(&self, v: i64) -> i64 {
        self.base + (v - self.base).rem_euclid(self.domain)
    }

    pub fn word(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(self.state)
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
        self.base + self.below(self.domain as usize) as i64
    }
}

/// What a rung's programs may use (the *Delta Join Ladder*, §5): each rung adds one.
#[derive(Clone, Copy, Debug)]
pub struct Features {
    /// The most positive atoms that bind (R1: one; R2, R3: two; from R4: four, §2's most a body; R4's five-atom body is
    /// a named case).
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
    /// Mutual and non-linear recursion (R10): two heads in one recursive part, and a recursive rule that reads its part
    /// twice.
    pub mutual: bool,
    /// Recursion among strata (R11): a recursive part over a negated lower stratum, and a head above it that reads it
    /// counted (a projection) or negated.
    pub among: bool,
    /// Documents (R12): edits of one document, a document gone, a row moving document.
    pub docs: bool,
    /// Calls (R13): arithmetic and texts, each binding its result, testing it, or read backwards; values the ladder's
    /// texts (`Rng::texts`); edits that change a key's text (`Kind::Retext`).
    pub calls: bool,
}

impl Features {
    /// The features of every rung up to `rung`.
    pub fn of(rung: u32) -> Features {
        // R8's recursion only adds (its edits add rows): no negation, whose rows added take derivations away.
        Features {
            atoms: match rung { 0 | 1 => 1, 2 | 3 => 2, _ => 4 },
            self_join: rung >= 4,
            filters: rung >= 3,
            unions: rung >= 5,
            neg: rung == 7 || rung >= 9,
            strata: rung >= 6,
            recursion: rung >= 8,
            mutual: rung >= 10,
            among: rung >= 11,
            docs: rung >= 12,
            calls: rung >= 13,
        }
    }
}

/// A program of one to three rules over the schema, drawn from `f`; with recursion, one head's base rule and its
/// recursive rule besides. With R10's, the recursive rule may read its part twice, and its part may hold a second head
/// (mutual recursion: the rule reads the second head, whose rule reads the first); a program that negates its own
/// recursive part (not stratified, R11's refusal) is drawn again.
pub fn program(rng: &mut Rng, f: Features) -> Program {
    loop {
        let p = program_once(rng, f);
        if (!f.mutual || stratified(&p)) && (!f.calls || calls_outside_recursion(&p)) {
            return p;
        }
    }
}

/// Whether no rule that reads a relation of its own head's recursive part calls a function (R13): a call there could
/// make values without end. A rule drawn with its own recursion has none (`rule`); a mutual one formed by rules drawn
/// apart may.
fn calls_outside_recursion(p: &Program) -> bool {
    let strata = p.strata();
    p.rules.iter().all(|r| {
        let part = strata.iter().find(|s| s.contains(&r.head));
        let reads_own = r.body.iter().any(|l| matches!(l, Lit::Atom { rel, .. } if part.is_some_and(|s| s.contains(rel))));
        !reads_own || !r.body.iter().any(|l| matches!(l, Lit::Call { .. }))
    })
}

/// Whether no rule negates a relation of its own head's recursive part.
fn stratified(p: &Program) -> bool {
    p.strata().iter().all(|part| p.rules.iter().filter(|r| part.contains(&r.head)).all(|r| !r.body.iter().any(|l| matches!(l, Lit::Atom { rel, neg: true, .. } if part.contains(rel)))))
}

fn program_once(rng: &mut Rng, f: Features) -> Program {
    let n = 1 + rng.below(3);
    let mut rules = Vec::new();
    let mut heads = BTreeSet::new();
    if f.recursion {
        // Among strata (R11): the part's head has an output below it and one above.
        let h = if f.among { 1 + rng.below(OUTPUTS.len() - 2) } else { rng.below(OUTPUTS.len()) };
        let low = f.among.then(|| rng.below(h));
        if let Some(low) = low {
            heads.insert(low);
            rules.push(rule(rng, f, low, None));
        }
        heads.insert(h);
        rules.push(rule(rng, f, h, None));
        let (twice, mutual) = if f.mutual { (rng.odds(40), rng.odds(40)) } else { (false, false) };
        if mutual {
            let other = (h + 1 + rng.below(OUTPUTS.len() - 1)) % OUTPUTS.len();
            heads.insert(other);
            rules.push(rule(rng, f, h, Some((other, twice))));
            rules.push(rule(rng, f, other, Some((h, false))));
        } else {
            rules.push(rule(rng, f, h, Some((h, twice))));
        }
        if let Some(low) = low {
            // The part's recursive rule negates the lower stratum; a head above reads the part, counted or negated.
            let at = rules.len() - 1;
            let neg = negated(rng, &rules[at], low);
            rules[at].body.push(neg);
            let up = h + 1 + rng.below(OUTPUTS.len() - 1 - h);
            heads.insert(up);
            let mut r = rule(rng, f, up, None);
            if rng.odds(50) {
                let lit = negated(rng, &r, h);
                r.body.push(lit);
            } else {
                // Read whole, its columns projected away: a counted head's derivations.
                let args = (0..OUTPUTS[h].1).map(|i| if i == 0 { Term::Var("w0".into()) } else { Term::Wild }).collect();
                r.body.insert(0, Lit::Atom { rel: OUTPUTS[h].0.into(), args, neg: false });
            }
            rules.push(r);
        }
    }
    for _ in 0..n {
        let free: Vec<usize> = (0..OUTPUTS.len()).filter(|h| f.unions || !heads.contains(h)).collect();
        let Some(&h) = free.get(rng.below(free.len())) else { break };
        heads.insert(h);
        rules.push(rule(rng, f, h, None));
    }
    Program { rules }
}

/// A negation of output `out` in rule `r`: each argument a variable its atoms bind, a number or `_`.
fn negated(rng: &mut Rng, r: &Rule, out: usize) -> Lit {
    let bound: Vec<String> = r.body.iter().filter_map(|l| if let Lit::Atom { args, neg: false, .. } = l { Some(args) } else { None }).flatten().filter_map(|t| if let Term::Var(v) = t { Some(v.clone()) } else { None }).collect();
    let args = (0..OUTPUTS[out].1)
        .map(|_| if !bound.is_empty() && rng.odds(75) { Term::Var(bound[rng.below(bound.len())].clone()) } else if rng.odds(50) { Term::Wild } else { Term::Num(rng.value()) })
        .collect();
    Lit::Atom { rel: OUTPUTS[out].0.into(), args, neg: true }
}

/// A rule of output `head`; `own`, a recursive one: its first atom output `own.0`'s relation (its head's, or another of
/// its part), read once (a linear recursion), or with `own.1` again at a later atom.
fn rule(rng: &mut Rng, f: Features, head: usize, own: Option<(usize, bool)>) -> Rule {
    let mut bound: Vec<String> = Vec::new();
    let mut body = Vec::new();
    let mut atoms = 1 + rng.below(f.atoms);
    // A part read twice: at a later atom too.
    let again = match own {
        Some((_, true)) => {
            atoms = atoms.max(2);
            Some(1 + rng.below(atoms - 1))
        }
        _ => None,
    };
    let mut used = BTreeSet::new();
    // The relations a body reads: the inputs, and with strata the outputs before its head's.
    let rels: Vec<(&str, usize)> = INPUTS.iter().copied().chain(OUTPUTS[..if f.strata { head } else { 0 }].iter().copied()).collect();
    for i in 0..atoms {
        let choices: Vec<usize> = (0..rels.len()).filter(|r| f.self_join || !used.contains(r)).collect();
        let r = if own.is_some() && (i == 0 || again == Some(i)) { usize::MAX } else { choices[rng.below(choices.len())] };
        used.insert(r);
        let (name, arity) = if r == usize::MAX { OUTPUTS[own.map_or(head, |o| o.0)] } else { rels[r] };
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
    // Calls (R13), in rules that are not recursive (a call in a recursion makes values without end): each binds its
    // result, tests it, or reads backwards (a `+`, `-` or `@str_concat` whose result is bound binds an operand).
    if f.calls && own.is_none() && !bound.is_empty() {
        for _ in 0..rng.below(3) {
            let g = Fun::ALL[rng.below(Fun::ALL.len())];
            let (kinds, text) = g.sig();
            let operand = |rng: &mut Rng, bound: &[String], as_text: bool| -> Term {
                if rng.odds(75) {
                    Term::Var(bound[rng.below(bound.len())].clone())
                } else if as_text {
                    Term::Str(super::TEXTS[rng.below(super::TEXTS.len())].to_string())
                } else {
                    Term::Num(rng.below(4) as i64 + 1)
                }
            };
            let mut args: Vec<Term> = kinds.iter().map(|&k| operand(rng, &bound, k)).collect();
            let fresh = format!("v{}", bound.len());
            let out = if g.inverse() && rng.odds(25) {
                // Backwards: the result a bound variable, an operand a new one.
                let i = rng.below(args.len());
                args[i] = Term::Var(fresh.clone());
                bound.push(fresh);
                Term::Var(bound[rng.below(bound.len() - 1)].clone())
            } else if rng.odds(55) {
                bound.push(fresh.clone());
                Term::Var(fresh)
            } else if rng.odds(60) {
                Term::Var(bound[rng.below(bound.len())].clone())
            } else if text {
                Term::Str(super::TEXTS[rng.below(super::TEXTS.len())].to_string())
            } else {
                Term::Num(rng.below(8) as i64)
            };
            body.push(Lit::Call { f: g, args, out });
        }
    }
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
    Rule { head: OUTPUTS[head].0.into(), args, body, shapes: Vec::new() }
}

/// An edit's kind (the *Delta Join Ladder*, §4), named in a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    FromEmpty,
    Add,
    Remove,
    Both,
    Identity,
    /// The identity by value (§4): every live row read again, each gone and added in one step, as a module read again
    /// whole whose rows are equal; its layer cancels.
    Again,
    ToEmpty,
    Rewrite,
    Undo,
    /// A relation read twice, changed (R4): rows of one pair input that join one another in one step (`a → b`,
    /// `b → c`, a loop `c → c`) and a live row of it gone, so a body that reads it twice meets the step's change on
    /// both of its reads.
    SelfJoin,
    /// A head row derived twice, one derivation lost (R5): a live row of a pair input gone where the other pair input
    /// holds it too (two rules of a union) or another row of its input shares its first column (a projection's two
    /// derivations); where none does, the row added to the other pair input, a second derivation for a later step.
    Twice,
    /// A negation's match flipped (R7, D3's change term): a row of `e` or `f` taken as the key of another input (the
    /// other pair input the whole row, `g` its first column). The key's match comes (added where that input lacks
    /// it), goes (its last match taken), or comes on a value no input holds (a row of `e` or `f` and its key added in
    /// one step: a key labelled anew). Drawn again, or undone, a match that came in one step goes in the next.
    Flip,
    /// The ring (R9, 0364's reason for levels), on a pair input as a graph: a live edge `(x, y)` into a cycle that
    /// does not reach `x` taken (the ring's way in: none of its rows has support from below); where none is, a ring of
    /// three added off a live node, for a later step to cut off.
    Ring,
    /// A deep cut (R9), on a pair input as a graph: the middle edge of its longest path (four edges or more) taken,
    /// every row across the cut gone a level a round; where none is that long, a path of six edges added off a live
    /// node. Undone, each row comes back, levelled again.
    DeepCut,
    /// A row's support taken while another derivation holds (R10): a live row `(a, b)` of a pair input gone, and a way
    /// round it, `(a, c)` and `(c, b)`, added in the same step; a head row it derived goes for now and comes back at a
    /// higher level.
    Support,
    /// One document of many edited (R12): rows of one document, its first column's value, gone and added in every input.
    Document,
    /// A document gone (R12): every row of one document, in every input.
    DocumentGone,
    /// A row moves document (R12): a live row gone and the same row in another document added, so a head that projects
    /// the document away keeps its row, its support moved.
    Moves,
    /// A key's text changed (R13): a live row gone and the row with its last column another text added, one related to
    /// it where one is (the same letters in another case, or one a prefix or suffix of the other), so a call's result
    /// changes a little or not at all.
    Retext,
}

/// The edit kinds a rung's chains draw after their first (§4): R1's add, remove, identity (by value too), to ∅,
/// rewrite and undo; both sides from R2's two atoms; a relation read twice from R4's self-joins; two derivations from
/// R5's unions; a negation's flip from R7; the ring and a deep cut from R9's removals; another support from R10; the documents' from R12. R8's
/// recursion only adds (Δfix's adds).
pub fn kinds(f: Features) -> Vec<Kind> {
    if f.recursion && !f.neg {
        return vec![Kind::Add, Kind::Identity, Kind::Again];
    }
    let mut k = vec![Kind::Add, Kind::Remove, Kind::Identity, Kind::Again, Kind::ToEmpty, Kind::Rewrite, Kind::Undo];
    if f.atoms >= 2 {
        k.push(Kind::Both);
    }
    if f.self_join {
        k.push(Kind::SelfJoin);
    }
    if f.unions {
        k.push(Kind::Twice);
    }
    if f.neg {
        k.push(Kind::Flip);
    }
    if f.recursion {
        k.extend([Kind::Ring, Kind::DeepCut]);
    }
    if f.mutual {
        k.push(Kind::Support);
    }
    if f.docs {
        k.extend([Kind::Document, Kind::DocumentGone, Kind::Moves]);
    }
    if f.calls {
        k.push(Kind::Retext);
    }
    k
}

/// A chain of `steps` edits of the schema's inputs, the first from ∅, each step's kind drawn from R7's (`kinds`);
/// each a set change of the live rows.
pub fn chain(rng: &mut Rng, steps: usize) -> (Chain, Vec<Kind>) {
    chain_of(rng, steps, &kinds(Features::of(7)))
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
            Kind::Again => {
                for (p, rows) in live.iter().enumerate() {
                    step[p] = rows.iter().flat_map(|r| [(r.clone(), -1), (r.clone(), 1)]).collect();
                }
            }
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
                    let v = n[last] + 1 + rng.value();
                    n[last] = rng.wrap(v);
                    step[p].push((r, -1));
                    if !live[p].contains(&n) {
                        step[p].push((n, 1));
                    }
                }
            }
            Kind::SelfJoin => {
                let p = rng.below(2);
                remove(rng, &live[p], &mut step[p], 1);
                let (a, b, c) = (rng.value(), rng.value(), rng.value());
                for n in [vec![a, b], vec![b, c], vec![c, c]] {
                    if !live[p].contains(&n) && !step[p].iter().any(|(x, _)| *x == n) {
                        step[p].push((n, 1));
                    }
                }
            }
            Kind::Twice => {
                let p = rng.below(2);
                let q = 1 - p;
                let twice: Vec<&Vec<i64>> = live[p].iter().filter(|r| live[q].contains(*r) || live[p].iter().any(|o| o != *r && o[0] == r[0])).collect();
                if let Some(r) = twice.get(rng.below(twice.len().max(1))).map(|r| (*r).clone()) {
                    step[p].push((r, -1));
                } else if let Some(r) = live[p].iter().nth(rng.below(live[p].len().max(1))).cloned() {
                    step[q].push((r, 1));
                }
            }
            Kind::Flip => {
                let (p, q) = [(0, 1), (1, 0), (0, 2), (1, 2)][rng.below(4)];
                let key = |r: &Vec<i64>| if q == 2 { vec![r[0]] } else { r.clone() };
                let matched: Vec<Vec<i64>> = live[q].iter().filter(|k| live[p].iter().any(|r| key(r) == **k)).cloned().collect();
                // The drawn form first, then the others: a step is empty only where no form can flip.
                let first = rng.below(3);
                for form in (0..3).map(|i| (first + i) % 3) {
                    if form == 0 && !matched.is_empty() {
                        step[q].push((matched[rng.below(matched.len())].clone(), -1));
                        break;
                    }
                    if form == 1 {
                        let held: BTreeSet<i64> = live.iter().flatten().flatten().copied().collect();
                        let d = rng.domain();
                        if let Some(v) = (0..d)
                            .map(|i| {
                                let v = rng.value() + i;
                                rng.wrap(v)
                            })
                            .find(|v| !held.contains(v))
                        {
                            let r = vec![v, rng.value()];
                            step[p].push((r.clone(), 1));
                            step[q].push((key(&r), 1));
                            break;
                        }
                    }
                    if form == 2 {
                        let lacking: Vec<Vec<i64>> = live[p].iter().map(&key).filter(|k| !live[q].contains(k)).collect();
                        if let Some(k) = lacking.get(rng.below(lacking.len().max(1))).cloned() {
                            step[q].push((k, 1));
                            break;
                        }
                    }
                }
            }
            Kind::Ring => {
                let p = rng.below(2);
                let g = &live[p];
                let ways: Vec<Vec<i64>> = g.iter().filter(|r| on_cycle(g, r[1]) && !reaches(g, r[1], r[0])).cloned().collect();
                if let Some(r) = ways.get(rng.below(ways.len().max(1))).cloned() {
                    step[p].push((r, -1));
                } else if let Some(a) = g.iter().nth(rng.below(g.len().max(1))).map(|r| r[1]) {
                    let (b, c, d) = (rng.value(), rng.value(), rng.value());
                    for n in [vec![a, b], vec![b, c], vec![c, d], vec![d, b]] {
                        if !g.contains(&n) && !step[p].iter().any(|(x, _)| *x == n) {
                            step[p].push((n, 1));
                        }
                    }
                }
            }
            Kind::DeepCut => {
                let p = rng.below(2);
                let path = longest_path(&live[p]);
                if path.len() >= 4 {
                    step[p].push((path[path.len() / 2].clone(), -1));
                } else if let Some(mut a) = live[p].iter().nth(rng.below(live[p].len().max(1))).map(|r| r[1]) {
                    for _ in 0..6 {
                        let n = vec![a, rng.value()];
                        if !live[p].contains(&n) && !step[p].iter().any(|(x, _)| *x == n) {
                            step[p].push((n.clone(), 1));
                        }
                        a = n[1];
                    }
                }
            }
            Kind::Support => {
                let p = rng.below(2);
                if let Some(r) = live[p].iter().nth(rng.below(live[p].len().max(1))).cloned() {
                    let c = rng.value();
                    step[p].push((r.clone(), -1));
                    for n in [vec![r[0], c], vec![c, r[1]]] {
                        if n != r && !live[p].contains(&n) && !step[p].iter().any(|(x, _)| *x == n) {
                            step[p].push((n, 1));
                        }
                    }
                }
            }
            Kind::Document => {
                let d = rng.value();
                for p in 0..INPUTS.len() {
                    remove(rng, &live[p].iter().filter(|r| r[0] == d).cloned().collect(), &mut step[p], 1);
                    for _ in 0..rng.below(3) {
                        let mut r = row(rng, p);
                        r[0] = d;
                        if !live[p].contains(&r) && !step[p].iter().any(|(x, _)| *x == r) {
                            step[p].push((r, 1));
                        }
                    }
                }
            }
            Kind::DocumentGone => {
                let docs: BTreeSet<i64> = live.iter().flatten().map(|r| r[0]).collect();
                if let Some(&d) = docs.iter().nth(rng.below(docs.len().max(1))) {
                    for p in 0..INPUTS.len() {
                        step[p] = live[p].iter().filter(|r| r[0] == d).map(|r| (r.clone(), -1)).collect();
                    }
                }
            }
            Kind::Moves => {
                let p = rng.below(INPUTS.len());
                if let Some(r) = live[p].iter().nth(rng.below(live[p].len().max(1))).cloned() {
                    let mut n = r.clone();
                    let d = rng.domain();
                    let v = r[0] + 1 + rng.below(d as usize - 1) as i64;
                    n[0] = rng.wrap(v);
                    if !live[p].contains(&n) {
                        step[p].push((r, -1));
                        step[p].push((n, 1));
                    }
                }
            }
            Kind::Retext => {
                let p = 1 + rng.below(INPUTS.len() - 1);
                let p = if INPUTS[p].1 < 2 { 0 } else { p };
                if let Some(r) = live[p].iter().nth(rng.below(live[p].len().max(1))).cloned() {
                    let last = r.len() - 1;
                    let text = |v: i64| usize::try_from(v - super::TEXT_FIRST).ok().and_then(|k| super::TEXTS.get(k).copied());
                    let related: Vec<usize> = match text(r[last]) {
                        Some(t) => (0..super::TEXTS.len())
                            .filter(|&k| {
                                let o = super::TEXTS[k];
                                o != t && (o.eq_ignore_ascii_case(t) || o.starts_with(t) || t.starts_with(o) || o.ends_with(t) || t.ends_with(o))
                            })
                            .collect(),
                        None => Vec::new(),
                    };
                    let mut n = r.clone();
                    n[last] = match related.get(rng.below(related.len().max(1))) {
                        Some(&k) => super::TEXT_FIRST + k as i64,
                        None => {
                            let v = r[last] + 1 + rng.below(rng.domain() as usize - 1) as i64;
                            rng.wrap(v)
                        }
                    };
                    if !live[p].contains(&n) {
                        step[p].push((r, -1));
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
        // A set change: its rows gone, then its rows added (a row read again is both).
        for rows in &mut step {
            rows.sort_by_key(|(_, d)| *d);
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

/// `chain` with its first `alone` steps as they are, then each pair of steps composed into one (L8): a pair that
/// undoes itself is the identity.
pub fn coalesced(chain: &Chain, alone: usize) -> Chain {
    let (first, rest) = chain.split_at(alone.min(chain.len()));
    first.iter().cloned().chain(rest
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
        }))
        .collect()
}

/// Whether a step changes its inputs by value: a pair whose row is not also gone and added again (a layer that does
/// not cancel).
pub fn changes(step: &[Vec<(Vec<i64>, i32)>]) -> bool {
    step.iter().any(|rows| {
        let mut sum: std::collections::BTreeMap<&[i64], i32> = std::collections::BTreeMap::new();
        for (r, d) in rows {
            *sum.entry(r).or_default() += d;
        }
        sum.values().any(|&d| d != 0)
    })
}

/// Whether `to` is reached from `from` along the edges `g` (pairs `(from, to)`), in one edge or more.
fn reaches(g: &BTreeSet<Vec<i64>>, from: i64, to: i64) -> bool {
    let (mut seen, mut next) = (BTreeSet::new(), vec![from]);
    while let Some(v) = next.pop() {
        for r in g.iter().filter(|r| r[0] == v) {
            if r[1] == to {
                return true;
            }
            if seen.insert(r[1]) {
                next.push(r[1]);
            }
        }
    }
    false
}

/// Whether node `v` lies on a cycle of the edges `g`.
fn on_cycle(g: &BTreeSet<Vec<i64>>, v: i64) -> bool {
    reaches(g, v, v)
}

/// The longest simple path along the edges `g`, its edges in order: a search from every node, at most 16 edges deep
/// and 4,096 edges tried in all (a generator's, over a few dozen edges).
fn longest_path(g: &BTreeSet<Vec<i64>>) -> Vec<Vec<i64>> {
    fn walk(g: &BTreeSet<Vec<i64>>, v: i64, path: &mut Vec<Vec<i64>>, best: &mut Vec<Vec<i64>>, budget: &mut u32) {
        if path.len() > best.len() {
            *best = path.clone();
        }
        if path.len() >= 16 {
            return;
        }
        for r in g.iter().filter(|r| r[0] == v) {
            if *budget == 0 {
                return;
            }
            *budget -= 1;
            if r[1] == r[0] || path.iter().any(|e| e[0] == r[1]) || path.first().is_some_and(|e| e[0] == r[1]) {
                continue;
            }
            path.push(r.clone());
            walk(g, r[1], path, best, budget);
            path.pop();
        }
    }
    let (mut best, mut budget) = (Vec::new(), 4096u32);
    for v in g.iter().map(|r| r[0]).collect::<BTreeSet<_>>() {
        walk(g, v, &mut Vec::new(), &mut best, &mut budget);
    }
    best
}

/// A chain as text, a case's to paste (`parse_chain`): its steps split by `;`, each a pair `+rel(v, ...)` (added) or
/// `-rel(v, ...)` (gone) of the schema's inputs; an empty step, the identity.
pub fn chain_text(chain: &Chain) -> String {
    let step = |s: &Vec<Vec<(Vec<i64>, i32)>>| -> String {
        let pairs: Vec<String> = s.iter().enumerate().flat_map(|(p, rows)| rows.iter().map(move |(r, d)| format!("{}{}({})", if *d > 0 { '+' } else { '-' }, INPUTS[p].0, r.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")))).collect();
        pairs.join(" ")
    };
    chain.iter().map(step).collect::<Vec<_>>().join("; ")
}

/// The chain `chain_text` wrote: its steps by `;`, each pair `+rel(v, ...)` or `-rel(v, ...)`, a step's rows gone
/// before its rows added.
pub fn parse_chain(text: &str) -> Result<Chain, String> {
    let mut chain: Chain = Vec::new();
    for st in text.split(';') {
        let mut step: Vec<Vec<(Vec<i64>, i32)>> = vec![Vec::new(); INPUTS.len()];
        let mut rest = st.trim();
        while !rest.is_empty() {
            let d = match rest.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return Err(format!("a pair starts with + or -: {rest}")),
            };
            let (head, tail) = rest[1..].split_once(')').ok_or_else(|| format!("a pair ends with ): {rest}"))?;
            let (rel, vals) = head.split_once('(').ok_or_else(|| format!("a pair is rel(values): {head}"))?;
            let p = INPUTS.iter().position(|i| i.0 == rel.trim()).ok_or_else(|| format!("{rel}: no input of the schema"))?;
            // A value: a number, or one of the ladder's texts (R13), `"ab"`: its atom id.
            let value = |v: &str| match v.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
                Some(t) => super::TEXTS.iter().position(|x| *x == t).map(|k| super::TEXT_FIRST + k as i64).ok_or_else(|| format!("{v}: not one of the ladder's texts")),
                None => v.parse::<i64>().map_err(|e| format!("{v}: {e}")),
            };
            let row: Vec<i64> = vals.split(',').map(|v| value(v.trim())).collect::<Result<_, _>>()?;
            if row.len() != INPUTS[p].1 {
                return Err(format!("{rel} has {} columns: {head})", INPUTS[p].1));
            }
            step[p].push((row, d));
            rest = tail.trim_start();
        }
        for rows in &mut step {
            rows.sort_by_key(|(_, d)| *d);
        }
        chain.push(step);
    }
    Ok(chain)
}
