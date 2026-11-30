//! A class job's host side: a run's chain of stages run by its shape's class inside the join program, on the CPU
//! device (the "Drop-in Join Classes" design's device site). The program calls it through `ClassP`'s functions (the
//! executor, `rerail_ukl_rust::join_program`, lies below the classes), each given the job's parameters whole: its
//! `ClassP`, then the chain's stage records as the batch bound them (`records`). Each call makes its class from them
//! and runs it over the blocks the stages reach, as they lie; nothing else is held for it. The engine encodes the
//! job (`setfix::device`, `metal_join::Batch::class_item`); the join lab replays a capture of it, its functions alone
//! its own (`params`).
//!
//! Two forms, the stages' protocol:
//! - count, then scatter (`count`, `scatter`): its rows counted into its last stage's count word, the level's scan
//!   places its table from it, and the class runs again, its rows written there;
//! - grow (`grow`): the class runs straight into its last table's room, the rows past it counted, and the round's gate
//!   holds its count to that room, as it holds a stage's.

use crate::class::{Desc, Form, SLOTS};
use crate::few::Few;
use crate::parts::{Out, STEPS_MOST};
use crate::view::BoundStage;
use rerail_blocks::relation::Relation;
use rerail_ukl_rust::join_program::{ClassP, Stage, TextArena};

/// A text stage's counter flag: a symbol the atoms directory does not hold (or a node no read of its batch's tape
/// finds), its stratum then the host's (the engine's `metal_join::TEXTFN_UNHELD`).
pub const TEXT_UNHELD: u32 = 4;

/// A class job's `ClassP`: its functions, which read the rest of its parameters.
pub fn params() -> [u8; size_of::<ClassP>()] {
    let p = ClassP { count, scatter, grow };
    // SAFETY: `ClassP` is `repr(C)`: three function pointers, no padding.
    unsafe { std::mem::transmute::<ClassP, [u8; size_of::<ClassP>()]>(p) }
}

/// The class of the job whose parameters are `p`, run into `out` (made from its records' slots), its made texts into
/// the batch's arena `x` where given (a scatter's and a grow's: what its stages make there; a count's are its book's,
/// none written); its stages' counts into `totals` and their counters into `counters` where `words` (a count's and a
/// grow's, not a scatter's: it runs the count's rows again). Its rows.
///
/// # Safety
/// `p` is a class job's parameters (`records`'), what its records point at live; `words` are its run's, and what
/// `out` writes is its own.
unsafe fn run(p: *const u8, out: impl FnOnce(&[usize]) -> Out, x: Option<TextArena>, words: Option<(*mut u32, *mut u32)>) -> u64 {
    // SAFETY: the caller's.
    let mut stages = Vec::new();
    let c = unsafe { records(p, &|w| rerail_ukl_rust::join_program::named(w).cast_const(), &mut stages) }.expect("a class job's records");
    let out = out(&c.slots);
    let descs = &c.descs[..];
    // A fit was checked when the job was encoded (`class::fits`): parts that do not fit now are a fault.
    let mut parts = Few::new();
    crate::class::parts_in(descs, c.atoms, c.cache, &c.slots, x, &mut parts).unwrap_or_else(|e| panic!("a class job's parts: {e}"));
    let made = crate::class::run_into(&parts, &c.slots, out).unwrap_or_else(|e| panic!("a class job: {e}"));
    if let Some((totals, counters)) = words {
        let last = c.io.last().map_or(0, |io| io.1);
        for (k, &n) in made.counts.iter().enumerate() {
            let (i, o) = c.io[k];
            if i != o && o != last {
                // SAFETY: slot `o` of the run's totals (the caller's); a count past 32 bits saturates, as the
                // program's count word does.
                unsafe { *totals.add(o) = u32::try_from(n).unwrap_or(u32::MAX) };
            }
        }
        for (k, part) in parts.iter().enumerate() {
            let Some(w) = c.counter[k] else {
                assert_eq!(made.unheld[k], 0, "a text part's stage with no counter word");
                continue;
            };
            // SAFETY: its stage's counters' words of the run's counters (the caller's).
            unsafe {
                // An aggregate's word is a flag (its sum past 64 bits), as a text stage's are: set, not added.
                if part.name() == "Agg" {
                    *counters.add(w) |= made.passed[k].first().map_or(0, |&f| u32::from(f != 0));
                } else {
                    for (m, &n) in made.passed[k].iter().enumerate() {
                        *counters.add(w + m) = (*counters.add(w + m)).wrapping_add(n as u32);
                    }
                }
                if made.unheld[k] > 0 {
                    *counters.add(w) |= TEXT_UNHELD;
                }
            }
        }
    }
    made.out.len() as u64
}

/// `ClassP::count`: the class run, its rows counted; their count.
unsafe extern "C" fn count(p: *const u8, totals: *mut u32, counters: *mut u32) -> u64 {
    // SAFETY: the program's: its job's parameters and its run's words.
    unsafe { run(p, |slots| Out::counting(slots.len()), None, Some((totals, counters))) }
}

/// `ClassP::scatter`: the class run again, its rows written into the table its count placed, from row `at`, its made
/// texts into the arena `x`.
unsafe extern "C" fn scatter(p: *const u8, o: *mut i64, cap: u32, at: u32, x: *const TextArena) {
    let (cap, at) = (cap as usize, at.min(cap) as usize);
    // SAFETY: as `count`'s; the table holds `cap` rows a slot, its slots' columns' rows `at..` this job's alone: each
    // column's from `o + slot * cap + at`, `cap - at` rows of it.
    unsafe { run(p, |slots| Out::into_cols(slots, o.add(at), cap).with_room(cap - at), x.as_ref().copied(), None) };
}

/// `ClassP::grow`: the class run straight into the table's room, each slot's column at its slot's; its rows (more than
/// the room where it made more, those counted alone: the gate stops the program there); its made texts into the arena
/// `x`.
unsafe extern "C" fn grow(p: *const u8, totals: *mut u32, counters: *mut u32, o: *mut i64, cap: u32, x: *const TextArena) -> u64 {
    // SAFETY: as `count`'s; the table's room is `cap` rows a slot, its slots' columns written by this job alone.
    unsafe { run(p, |slots| Out::into_cols(slots, o, cap as usize), x.as_ref().copied(), Some((totals, counters))) }
}

// ---- Its records: what each call makes its class from. ----
//
// A class job's parameters are its `ClassP` and, after it, its records (`metal_join::Batch::class_item` writes them),
// every word that holds an address one its job reaches, so a capture binds each again where the replay places what
// it points into. All u64 words:
//
//   RECORDS_MAGIC, the atoms directory's root (its text parts' reads, 0: none), the rolling cache (0: none), its
//   slots' count, the slots, its stages' count, each stage's (in, out), each stage's counter's first word
//   (`NO_COUNTER`: none);
//   then each stage's record: its flags (`VIEW`, `WHOLE`, `PASS`, `MAP`, `AUTO`), its index, its relation's block and far
//   base (0: none, its own), its rolling cache's id (`NO_CACHE`: none), its automaton (0: none) and its numbers (two
//   words, two u32 each), its witness probes' count, its stage record (`Stage`, as the stage binds it), then each
//   probe's block, far base and record.

/// The first word of a class job's records, after its `ClassP`.
pub const RECORDS_MAGIC: u64 = u64::from_le_bytes(*b"CLASSRE2");
/// A stage read as a view's (`Desc::view`): its record the device's bound one.
pub const VIEW: u64 = 1;
/// A stage whose relation is read whole where it lies (`Desc::rel`).
pub const WHOLE: u64 = 2;
/// A pass's stage (`Form::Pass`).
pub const PASS: u64 = 4;
/// A map's stage (`Form::Map`).
pub const MAP: u64 = 8;
/// A row text's stage with an automaton (`Desc::auto`).
pub const AUTO: u64 = 16;
pub const NO_COUNTER: u64 = u64::MAX;
pub const NO_CACHE: u64 = u64::MAX;

/// A class job's records: what its text parts read, its rows' slots, its stages' tables and counters, and its stages'
/// descriptions (`Desc`), each its record where the job's parameters hold it (nothing on the heap, nothing copied).
pub struct Captured<'a> {
    pub atoms: *const u8,
    pub cache: *const u8,
    pub slots: Few<usize, SLOTS>,
    pub io: Few<(usize, usize), STEPS_MOST>,
    pub counter: Few<Option<usize>, STEPS_MOST>,
    pub descs: Few<Desc<'a>, STEPS_MOST>,
}

/// The records after a class job's `ClassP` at `p` (its parameters): none where they are not a class job's. Its
/// addresses are references (decision 0737: `slot << 32 | offset`, the engine's `Job::names`), as are its stage
/// records' places, which the program relocates as every job's: each made the address it names by `at` (the running
/// program's table of bases, `join_program::named`, or a replay's bound again). Its stages are read from `stages`, the
/// records' copies in their host form (`Stage::placed`), which it fills.
///
/// # Safety
/// `p` is a class job's parameters, as the program (or the replay) placed them; `at` gives the address each of its
/// references names.
pub unsafe fn records<'a>(p: *const u8, at: &dyn Fn(u64) -> *const u8, stages: &'a mut Vec<Stage>) -> Option<Captured<'a>> {
    let place = at;
    let mut at = p.wrapping_add(size_of::<ClassP>()).cast::<u64>();
    // SAFETY: the caller's: its parameters, laid out as above.
    let next = |at: &mut *const u64| unsafe {
        let w = at.read_unaligned();
        *at = at.add(1);
        w
    };
    if next(&mut at) != RECORDS_MAGIC {
        return None;
    }
    let (atoms, cache) = (place(next(&mut at)), place(next(&mut at)));
    let n = next(&mut at) as usize;
    let slots: Few<usize, SLOTS> = (0..n).map(|_| next(&mut at) as usize).collect();
    let ns = next(&mut at) as usize;
    let io: Few<(usize, usize), STEPS_MOST> = (0..ns).map(|_| (next(&mut at) as usize, next(&mut at) as usize)).collect();
    let counter: Few<Option<usize>, STEPS_MOST> = (0..ns).map(|_| Some(next(&mut at)).filter(|&c| c != NO_COUNTER).map(|c| c as usize)).collect();
    stages.clear();
    // SAFETY: as above: a record after its words; its copy in its host form, its index in `stages`.
    let mut stage = |at: &mut *const u64| unsafe {
        let s = &*at.cast::<Stage>();
        *at = at.cast::<u8>().add(size_of::<Stage>()).cast::<u64>();
        stages.push(s.placed(place));
        stages.len() - 1
    };
    let halves = |w: u64| [w as u32, (w >> 32) as u32];
    // Each stage's words, its record's index, and its witness probes' (index, block, far base).
    type Witness = Vec<(usize, *const u8, *const u8)>;
    let mut each: Vec<(u64, usize, *const u8, *const u8, u64, *const u8, [u32; 2], [u32; 2], usize, Witness)> = Vec::with_capacity(ns);
    for _ in 0..ns {
        let (flags, index, r, rf, cache) = (next(&mut at), next(&mut at) as usize, place(next(&mut at)), place(next(&mut at)), next(&mut at));
        let (auto, a01, a23) = (place(next(&mut at)), halves(next(&mut at)), halves(next(&mut at)));
        let nw = next(&mut at) as usize;
        let s = stage(&mut at);
        let mut witness = Vec::with_capacity(nw);
        for _ in 0..nw {
            let (wr, wf) = (place(next(&mut at)), place(next(&mut at)));
            witness.push((stage(&mut at), wr, wf));
        }
        each.push((flags, index, r, rf, cache, auto, a01, a23, s, witness));
    }
    let stages: &'a [Stage] = stages;
    let mut descs = Few::new();
    for (flags, index, r, rf, cache, auto, a01, a23, s, witness) in each {
        let s = &stages[s];
        let form = if flags & PASS != 0 {
            Form::Pass
        } else if flags & MAP != 0 {
            Form::Map
        } else {
            Form::Stage
        };
        // SAFETY: its descriptor, at `r_at` in its block, which the job reaches.
        let rel: Option<&Relation> = (flags & WHOLE != 0 && !r.is_null()).then(|| unsafe { &*(r.add(s.r_at as usize) as *const Relation) });
        let view = (flags & VIEW != 0).then_some(BoundStage { stage: s, r, rf });
        let mut d = crate::desc!(s, rel, index, form, view);
        d.cache_id = (cache != NO_CACHE).then_some(cache as u32);
        d.auto = (!auto.is_null()).then_some((auto, [a01[0], a01[1], a23[0], a23[1]]));
        d.witness = witness.into_iter().map(|(w, wr, wf)| BoundStage { stage: &stages[w], r: wr, rf: wf }).collect();
        descs.push(d);
    }
    Some(Captured { atoms, cache, slots, io, counter, descs })
}

/// A class job's records' words: its head (`atoms`, `cache` the addresses its text parts read, 0 for none; its slots,
/// its stages' tables and counters), then each stage's words before its record and its witness probes' (`Rec`'s, each
/// `(r, rf, record)`). What `metal_join::Batch::class_item` writes after its `ClassP`, its addresses named.
pub fn head_words(atoms: u64, cache: u64, slots: &[usize], io: &[(usize, usize)], counter: &[Option<usize>]) -> Vec<u64> {
    let mut w = vec![RECORDS_MAGIC, atoms, cache, slots.len() as u64];
    w.extend(slots.iter().map(|&c| c as u64));
    w.push(io.len() as u64);
    w.extend(io.iter().flat_map(|&(i, o)| [i as u64, o as u64]));
    w.extend(counter.iter().map(|c| c.map_or(NO_COUNTER, |c| c as u64)));
    w
}

/// A stage's words before its record (`records`' order): its flags, index, relation's block and far base, cache id,
/// automaton and its numbers, witness probes' count.
#[allow(clippy::too_many_arguments)]
pub fn stage_words(flags: u64, index: u64, r: u64, rf: u64, cache: Option<u32>, auto: Option<(u64, [u32; 4])>, witnesses: usize) -> [u64; 9] {
    let (a, n) = auto.unwrap_or((0, [0; 4]));
    let pair = |x: u32, y: u32| u64::from(x) | u64::from(y) << 32;
    [flags, index, r, rf, cache.map_or(NO_CACHE, u64::from), a, pair(n[0], n[1]), pair(n[2], n[3]), witnesses as u64]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records as the engine writes them (`metal_join::Batch::class_item`) read back whole: its head, each stage's
    /// flags, index, addresses, cache id, automaton and record, a witness's probes.
    #[test]
    fn records_read_back_whole() {
        let n = size_of::<Stage>();
        let stage = |mode: u8| {
            let mut b = vec![0u8; n];
            b[0] = mode;
            b
        };
        let mut p = vec![0u8; size_of::<ClassP>()];
        let words = |p: &mut Vec<u8>, ws: &[u64]| p.extend(ws.iter().flat_map(|w| w.to_ne_bytes()));
        words(&mut p, &head_words(0x7000, 0x8000, &[3, 5], &[(0, 1), (1, 2)], &[None, Some(7)]));
        words(&mut p, &stage_words(VIEW | PASS, 0, 0x1000, 0, None, None, 0));
        p.extend(stage(1));
        words(&mut p, &stage_words(VIEW | AUTO, 2, 0x2000, 0x3000, Some(9), Some((0x5000, [1, 2, 3, 4])), 1));
        p.extend(stage(2));
        words(&mut p, &[0x4000, 0]);
        p.extend(stage(3));
        // An 8-byte-aligned copy, as the program's parameters lie.
        let mut aligned = vec![0u64; p.len().div_ceil(8)];
        // SAFETY: into a buffer of at least its bytes.
        unsafe { std::ptr::copy_nonoverlapping(p.as_ptr(), aligned.as_mut_ptr().cast::<u8>(), p.len()) };
        // SAFETY: records laid out as `records` reads them.
        let mut stages = Vec::new();
        let c = unsafe { records(aligned.as_ptr().cast::<u8>(), &|w| w as *const u8, &mut stages) }.expect("its magic");
        assert_eq!((c.atoms as usize, c.cache as usize), (0x7000, 0x8000));
        assert_eq!(c.slots[..], [3, 5]);
        assert_eq!(c.io[..], [(0, 1), (1, 2)]);
        assert_eq!(c.counter[..], [None, Some(7)]);
        assert_eq!(c.descs.len(), 2);
        let (a, b) = (&c.descs[0], &c.descs[1]);
        let (va, vb) = (a.view.expect("a view's"), b.view.expect("a view's"));
        assert_eq!((a.form, a.index, va.r as usize, va.rf as usize, a.cache_id, a.auto.is_none(), a.witness.len(), a.rel.is_none()), (Form::Pass, 0, 0x1000, 0, None, true, 0, true));
        assert_eq!((b.form, b.index, vb.r as usize, vb.rf as usize, b.cache_id, b.witness.len()), (Form::Stage, 2, 0x2000, 0x3000, Some(9), 1));
        assert_eq!(b.auto.map(|(a, n)| (a as usize, n)), Some((0x5000, [1, 2, 3, 4])));
        let first = |s: &Stage| unsafe { *std::ptr::from_ref(s).cast::<u8>() };
        assert_eq!((first(a.s), first(b.s), first(b.witness[0].stage)), (1, 2, 3));
        assert_eq!((b.witness[0].r as usize, b.witness[0].rf as usize), (0x4000, 0));
    }

    /// Parameters with no records (not a class job's) have none.
    #[test]
    fn no_records_no_class() {
        let p = vec![0u64; size_of::<ClassP>() / 8 + 1];
        // SAFETY: its `ClassP` and a word past it.
        let mut stages = Vec::new();
        assert!(unsafe { records(p.as_ptr().cast::<u8>(), &|w| w as *const u8, &mut stages) }.is_none());
    }
}
