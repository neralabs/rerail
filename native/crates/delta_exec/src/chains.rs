//! `chains` on the host (the join phase's build, J1): its signature, its twin registered as its reference
//! (`rerail_delta_twins::chains`), and the call that lowers a program's K-form into its chain block, once each time the
//! program changes. The host reads the block's answer: the chains, the longest one's steps (the positions the join
//! operators launch for) and the patterns the program probes its traces by (the indexes its traces need), or the
//! rules it refuses.

use crate::dir::{BlockId, Directory};
use crate::kform::RELATIONS;
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table, word};
use rerail_delta_twins::Params;
use rerail_delta_twins::chains::{self as twin, ChainsP, PlanP};

/// The chain block's reservation: the chains a program's lowering can grow it to (address space, resident as written).
pub const CHAINS_RESERVE: usize = 256 << 20;

const fn ph(name: &'static str, across: Across, output: Output, bounds: &'static [Bound]) -> Phase {
    Phase { name, found: Found::Fixed, unit: Unit::Lane, inside: Inside::Nothing, across, output, bounds }
}

/// Names (one item), count (an item a rule; its items' words grown into), scan (one item: the places, the block grown
/// to the chains' room), place (an item a rule, at its places), finish (one item).
static CHAINS_PHASES: [Phase; 5] = [
    ph("names", Across::Nothing, Output::InPlace, &[]),
    ph("count", Across::Nothing, Output::ByIndex, &[Bound::Capacity(Over::Grow)]),
    ph("scan", Across::Ordered, Output::ByScan, &[Bound::Capacity(Over::Grow)]),
    ph("place", Across::Nothing, Output::ByScan, &[]),
    ph("finish", Across::Ordered, Output::InPlace, &[]),
];

/// `chains`: read facts (the eight K-form relations' heads; the layers below each by reference) · read the atoms ·
/// read the language's table · rw the chain block.
pub static CHAINS: Signature = Signature::of(
    &crate::op::interfaces::CHAINS,
    ParamsLayout::of::<ChainsP>(),
    &CHAINS_PHASES,
    Independence::Along("rules: a rule's chains are its own"),
    chains_facts,
);

/// The chain block's facts by meaning: its counters, names, the language's symbols and the single-file chains; the
/// cross-file wave's lists in order (cold chains, terms with their round chains first, recheck chains); its patterns;
/// each rule's item; each chain of a rule
/// not refused, its words (a refused rule's chains are partly written, and none of them is read).
pub fn chains_facts(_: &Table<'_>, _: usize, ch: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    let w = |at: usize| i64::from(word::<u32>(ch, at));
    let mut rows = vec![
        [
            twin::CH_RULES_AT,
            twin::CH_CHAINS_AT,
            twin::CH_LONGEST_AT,
            twin::CH_REFUSED_AT,
            twin::CH_WHY_AT,
            twin::CH_MODULE_AT,
            twin::CH_RULE_AT,
            twin::CH_PATTERNS_AT,
            twin::CH_WIDEST_AT,
            twin::CH_SINGLE_AT,
            twin::CH_UNPORTED_AT,
            twin::CH_ROUNDS_AT,
        ]
        .iter()
        .map(|&at| w(at))
        .collect(),
        (0..twin::NAMES).map(|k| w(twin::CH_NAMES_AT + 4 * k)).collect::<Vec<_>>(),
        (0..twin::KINDS + twin::FIELDS).map(|k| w(twin::CH_LSYMS_AT + 4 * k)).collect::<Vec<_>>(),
        twin::singles(ch).map(i64::from).collect::<Vec<_>>(),
    ];
    rows.extend([twin::CH_COLD_AT, twin::CH_TERMS_AT, twin::CH_RECHECKS_AT].map(|at| twin::list(ch, at).map(i64::from).collect::<Vec<_>>()));
    rows.extend(twin::patterns(ch).map(|(r, a, m)| vec![-1, i64::from(r), i64::from(a), i64::from(m)]));
    for i in 0..word::<u32>(ch, twin::CH_RULES_AT) as usize {
        let (first, n, why) = twin::item(ch, i);
        rows.push(vec![-2, i as i64, i64::from(first), i64::from(n), i64::from(why)]);
        if why == 0 {
            for x in first..first + n {
                rows.push([-3, i64::from(x)].into_iter().chain(twin::chain_words_at(ch, twin::chain_at(ch, x as usize)).map(i64::from)).collect());
            }
        }
    }
    rows
}

/// Order (an item a chain).
static PLAN_ORDER_PHASES: [Phase; 1] = [ph("order", Across::Nothing, Output::InPlace, &[])];

/// `plan_order` (the *Priced Chain Orders* page, §3): read facts (the K-form, as `chains`) · read the atoms · read the
/// language's table · rw the chain block (each line rewritten in place) · read the relations a wave binds (their heads)
/// · rw the memo.
pub static PLAN_ORDER: Signature = Signature::of(
    &crate::op::interfaces::PLAN_ORDER,
    ParamsLayout::of::<PlanP>(),
    &PLAN_ORDER_PHASES,
    Independence::Along("chains: a line's order and its chain are its own"),
    plan_order_facts,
);

/// The memo's facts: each entry's price, key order's, its state, joins, order, bases and rows; and the chain block's.
pub fn plan_order_facts(table: &Table<'_>, slot: usize, b: &[u8], part: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::CHAIN_BLOCK {
        return chains_facts(table, slot, b, part);
    }
    let n = b.len().saturating_sub(twin::MEMO_AT) / twin::MEMO_ENTRY;
    (0..n)
        .map(|x| {
            let e = twin::MEMO_AT + twin::MEMO_ENTRY * x;
            let mut row = vec![x as i64, word::<u64>(b, e + twin::ME_PRICE) as i64, word::<u64>(b, e + twin::ME_KEY_PRICE) as i64, i64::from(word::<u32>(b, e + twin::ME_STATE)), i64::from(word::<u32>(b, e + twin::ME_JOINS))];
            row.extend((0..twin::MAX_STEPS).map(|y| i64::from(b[e + twin::ME_ORDER + y])));
            row.extend((0..twin::MAX_STEPS).map(|y| i64::from(b[e + twin::ME_BASIS + y])));
            row.extend((0..twin::MAX_STEPS).map(|y| i64::from(word::<u32>(b, e + twin::ME_ROWS + 4 * y))));
            row
        })
        .collect()
}

/// The module's operations declared from their UKL interfaces, and their twins registered as their references.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let chains = reg.declare(&CHAINS)?;
    reg.register_reference(Version::twin(chains, "chains twin", twin::CHAINS_PHASES, &CHAINS_PHASES))?;
    let plan = reg.declare(&PLAN_ORDER)?;
    reg.register_reference(Version::twin(plan, "plan_order twin", twin::PLAN_ORDER_PHASES, &PLAN_ORDER_PHASES))?;
    Ok(())
}

/// A program's chain block, and its answer.
pub struct Chains {
    pub block: BlockId,
    pub answer: twin::Answer,
    /// The patterns its chains probe their traces by, each its relation's symbol, its arity and its bound columns (a
    /// bit a column): the indexes the traces need (the *Join Phase Build* page, §7), read once with the answer.
    pub patterns: Vec<(u32, u32, u32)>,
    /// The K-form relations' heads it was lowered from and the atoms its names were found in: what `plan_order` lowers
    /// a line again from.
    pub kform: [Option<BlockId>; RELATIONS.len()],
    pub atoms: BlockId,
}

/// The chain block's first room: its counters, and a guess of a program's items and chains (`count` and `scan` grow it
/// to what they need).
pub fn first_room() -> usize {
    twin::CH_ITEMS_AT - BODY_AT + (64 << 10)
}

/// The launch's slots and params for the K-form relations' heads `heads` (`None`: empty), the atoms and the language's
/// table, into the chain block `ch`; the empty relations' blocks made, for the caller to let go.
pub fn launch_of(dir: &mut Directory, heads: &[Option<BlockId>; RELATIONS.len()], atoms: BlockId, lang: BlockId, ch: BlockId) -> (Vec<BlockId>, [u8; ChainsP::SIZE], Vec<BlockId>) {
    let mut empties = Vec::new();
    let mut slots: Vec<BlockId> = heads
        .iter()
        .map(|h| {
            h.unwrap_or_else(|| {
                // An empty relation: its slot a facts block of nothing, which the launch reads as `NONE` and never reads.
                let e = dir.make(kind::FACTS, 8);
                empties.push(e);
                e
            })
        })
        .collect();
    slots.extend([atoms, lang, ch]);
    let id = |k: usize| heads[k].map_or(twin::NONE, |b| u64::from(b.0));
    let mut p = [0u8; ChainsP::SIZE];
    ChainsP { k_rule: id(0), k_step: id(1), k_arg: id(2), k_var: id(3), k_str: id(4), k_num: id(5), k_wild: id(6), k_order: id(7) }.write(&mut p);
    (slots, p, empties)
}

/// A memo for `chains`' lines (the operator's cache, 0686 §6.1): an entry a chain, each written by `plan_order`.
pub fn memo_of(dir: &mut Directory, chains: &Chains) -> BlockId {
    dir.make(kind::CONTROL, twin::memo_bytes(chains.answer.chains as usize))
}

/// `plan_order`'s params for `chains` (its K-form's heads) and a test's `seed` (0: none).
pub fn plan_params(chains: &Chains, seed: u64) -> [u8; PlanP::SIZE] {
    let id = |k: usize| chains.kform[k].map_or(twin::NONE, |b| u64::from(b.0));
    let mut p = [0u8; PlanP::SIZE];
    PlanP { k_rule: id(0), k_step: id(1), k_arg: id(2), k_var: id(3), k_str: id(4), k_num: id(5), k_wild: id(6), k_order: id(7), seed }.write(&mut p);
    p
}

/// `plan_order` (one launch): each line of `chains` priced over the relations a wave binds `rels` (`wave::rels_block`)
/// and its joins put in the order priced cheapest, key order on a tie; or, with a test's `seed`, an order drawn for it.
/// Each chain rewritten where it lies; the memo `memo` holds each line's order, price and bases.
pub fn plan_order(ops: &Runner, dir: &mut Directory, chains: &Chains, rels: BlockId, memo: BlockId, seed: u64) -> Result<(), String> {
    let lang = crate::intern::language(ops, dir)?;
    let (mut slots, _, empties) = launch_of(dir, &chains.kform, chains.atoms, lang, chains.block);
    slots.extend([rels, memo]);
    let ran = ops.run(dir, &PLAN_ORDER, &slots, &plan_params(chains, seed), Tiling::WHOLE);
    for e in empties {
        dir.release(e);
    }
    ran
}

thread_local! {
    /// A test of the lowering (`PlanP::seed`; 0: none): each chain's joins lowered in an order drawn from it, set for
    /// the test's own thread (`with_drawn_orders`).
    static ORDER_SEED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn order_seed() -> u64 {
    ORDER_SEED.with(std::cell::Cell::get)
}

/// `f` run with every chain this thread lowers in an order drawn from `seed` (0: key order): every order must give
/// the same answers.
pub fn with_drawn_orders<R>(seed: u64, f: impl FnOnce() -> R) -> R {
    let was = ORDER_SEED.with(|s| s.replace(seed));
    let r = f();
    ORDER_SEED.with(|s| s.set(was));
    r
}

/// The chain block of the program whose K-form relations' heads are `heads` (`None`: empty, in `kform::RELATIONS`'
/// order), its names found in `atoms`: one launch. Its answer read once; a refused program's first refusal named, with
/// how many rules it refuses, and its block let go.
pub fn chains(ops: &Runner, dir: &mut Directory, heads: &[Option<BlockId>; RELATIONS.len()], atoms: BlockId) -> Result<Chains, String> {
    let lang = crate::intern::language(ops, dir)?;
    let ch = dir.make_capped(kind::CONTROL, first_room(), 0, CHAINS_RESERVE);
    let (slots, p, empties) = launch_of(dir, heads, atoms, lang, ch);
    let ran = ops.run(dir, &CHAINS, &slots, &p, Tiling::WHOLE);
    for e in empties {
        dir.release(e);
    }
    // The counters, eight words read alone: rules and chains, longest and refused, why and module, rule and patterns,
    // the patterns' table, the directory and end, widest and single, the list and unported. A refused launch is over
    // with them written (`finish`): its refusal is named from them.
    let read = (|| {
        const { assert!(twin::CH_RULES_AT.is_multiple_of(8) && twin::CH_PATTERNS_AT == twin::CH_RULES_AT + 28 && twin::CH_UNPORTED_AT == twin::CH_RULES_AT + 60) };
        const { assert!(twin::CH_PCAP_AT == twin::CH_RULES_AT + 32 && twin::CH_PTABLE_AT == twin::CH_PCAP_AT + 4) };
        let [rc, lr, wm, rp, pt, _, ws, lu] = dir.words::<8>("chains", ch, twin::CH_RULES_AT)?;
        let lo = |x: u64| x as u32;
        let hi = |x: u64| (x >> 32) as u32;
        let why = lo(wm);
        let answer = twin::Answer {
            chains: hi(rc),
            longest: lo(lr),
            patterns: hi(rp),
            refused: hi(lr),
            first: (why != 0).then(|| (i64::from(hi(wm) as i32), i64::from(lo(rp)), twin::WHY[why as usize])),
            single: hi(ws),
            unported: hi(lu),
        };
        match (answer.first, ran) {
            (Some((m, r, why)), _) => Err(format!("chains refused: module {m} rule {r}: {why} ({} rules refused)", answer.refused)),
            (None, Err(e)) => Err(e),
            (None, Ok(())) => {
                // The patterns' table, its entries read once: each a relation's symbol (0: an empty entry), and its
                // arity and bound columns.
                let (pcap, ptable) = (lo(pt) as usize, hi(pt) as usize);
                let t = dir.read_range("chains", ch, ptable, 8 * pcap)?;
                let w = |at: usize| u32::from_le_bytes(t.bytes()[at..at + 4].try_into().expect("a word"));
                let patterns = (0..pcap).map(|e| (w(8 * e), w(8 * e + 4))).filter(|&(r, _)| r != 0).map(|(r, am)| (r, am & 0xFFFF, am >> 16)).collect();
                Ok((answer, patterns))
            }
        }
    })();
    match read {
        Ok((answer, patterns)) => {
            let chains = Chains { block: ch, answer, patterns, kform: *heads, atoms };
            // A test's drawn orders (`with_drawn_orders`): each line's joins in an order drawn for it, by `plan_order`.
            let seed = order_seed();
            if seed != 0 {
                let rels = crate::wave::rels_block(dir, &[], &[], None)?;
                let memo = memo_of(dir, &chains);
                let ran = plan_order(ops, dir, &chains, rels, memo, seed);
                dir.release(rels);
                dir.release(memo);
                ran?;
            }
            Ok(chains)
        }
        Err(e) => {
            dir.release(ch);
            Err(e)
        }
    }
}

#[cfg(test)]
#[path = "chains_tests.rs"]
mod tests;
