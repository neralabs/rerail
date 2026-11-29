//! A class job's host side: a run of the join program run by its shape's class inside the program, on the CPU
//! device, in place of the run's stages (the design "Drop-in Join Classes"). The program calls it through `ClassP`'s
//! functions (the executor, `rerail_ukl_rust::join_program`, lies below the classes), its parameters `ClassP` and,
//! after it, the chain's stage records as the batch encoded them (`records`): each call makes the class from them,
//! so the job reads what the stages would, where they would, when they would. The engine puts its functions and its
//! environment (`Env`: the atoms' directory and rolling cache its text parts read) into the `ClassP`
//! (`setfix::device::class_item`); the join lab puts its own into a captured launch's.
//!
//! Two forms (the engine's `RERAIL_CLASS_ITEM`):
//! - count then scatter (`count`, `scatter`): the class counts its rows into its count word, the level's scan places
//!   the rule's last table from that count, and the scatter runs the class again, its rows written there;
//! - grow (`grow`): the class runs straight into the last table's room (the rows guessed), and the round's gate holds
//!   its count to that room, as it holds a stage's.

use crate::class::{Desc, Form};
use crate::parts::Out;
use crate::view::BoundStage;
use rerail_blocks::relation::Relation;
use crate::text::Book;
use rerail_ukl_rust::join_program::{ClassArena, ClassP, Stage};
use std::cell::RefCell;

/// What a class job's functions read past its records: the atoms' directory and the rolling cache its text parts
/// read (null where none does), and why a run of it failed, for its maker to read when the program is done.
pub struct Env {
    atoms: *const u8,
    cache: *const u8,
    failed: RefCell<Option<String>>,
    /// The names of the parts its class was made of, once a run made it (`class::names`).
    parts: RefCell<Vec<&'static str>>,
}

impl Env {
    /// An environment of the atoms' directory `atoms` and the rolling cache `cache` (null: none read).
    ///
    /// # Safety
    /// What `atoms` and `cache` point at lives as long as the environment; the program that calls its functions is
    /// done before it is dropped.
    pub unsafe fn new(atoms: *const u8, cache: *const u8) -> Env {
        Env { atoms, cache, failed: RefCell::new(None), parts: RefCell::new(Vec::new()) }
    }

    /// A class job's `ClassP`: the functions, and this environment as their state (boxed: its address stays).
    pub fn params(self: &Box<Self>) -> [u8; size_of::<ClassP>()] {
        let p = ClassP { count, scatter, grow, ctx: std::ptr::from_ref::<Env>(self).cast() };
        // SAFETY: `ClassP` is `repr(C)`: three function pointers and a pointer, no padding.
        unsafe { std::mem::transmute::<ClassP, [u8; size_of::<ClassP>()]>(p) }
    }

    /// Why a run of a class job failed, if one did.
    pub fn failed(&self) -> Option<String> {
        self.failed.borrow().clone()
    }

    /// The names of the parts its class was made of (`class::names`), once a run of it made it; none before.
    pub fn parts(&self) -> Vec<&'static str> {
        self.parts.borrow().clone()
    }

    fn fail(&self, why: String) {
        self.failed.borrow_mut().get_or_insert(why);
    }

    /// The class of the job whose parameters are `p`, made from its records, run once into `out`: its stages' rows
    /// counted into `totals` (all but its last's) and the counters they passed added to `counters`, where `counted`.
    /// Its rows. Its made texts go into `ar`'s arena where the job binds one, else into its own book.
    ///
    /// # Safety
    /// `p` is a class job's parameters, its records after its `ClassP`; `totals` and `counters` the run's words.
    /// `ar` is null or the program's arena for the job (`ClassArena`), live while it runs; `keeps`: its rows are
    /// written (a scatter's, a grow's), its texts then made there.
    unsafe fn run(&self, p: *const u8, ar: *const ClassArena, keeps: bool, totals: *mut u32, counters: *mut u32, counted: bool, out: impl FnOnce(&[usize]) -> Out) -> Result<Out, String> {
        // SAFETY: the caller's.
        let c = unsafe { records(p) }.ok_or("a class job with no records")?;
        let descs = c.descs();
        // Its made texts into the program's arena, where its job binds one (as its stages' go there), when its rows
        // are kept: a count's are not, its texts its own book's (none claimed twice, by its count and its scatter).
        let book = match unsafe { ar.as_ref() }.filter(|ar| !ar.a.is_null() && keeps) {
            // SAFETY: the program's arena, live while it runs the job (`ClassArena`'s).
            Some(&ar) => unsafe { Book::in_arena(ar) },
            None => Default::default(),
        };
        let parts = crate::class::parts_in(&descs, self.atoms, self.cache, &c.slots, book)?;
        if self.parts.borrow().is_empty() {
            *self.parts.borrow_mut() = crate::class::names(&parts);
        }
        let made = crate::class::run_into(&parts, &c.slots, out(&c.slots))?;
        if made.unheld > 0 {
            return Err("a text read of a symbol the atoms directory does not hold".to_owned());
        }
        if !counted {
            return Ok(made.out);
        }
        let last = c.io.last().map_or(0, |io| io.1);
        for (k, &n) in made.counts.iter().enumerate() {
            let (i, o) = c.io[k];
            if i != o && o != last {
                // SAFETY: slot `o` of the run's totals (the caller's).
                unsafe { *totals.add(o) = u32::try_from(n).map_err(|_| format!("a class's stage of {n} rows past a count's 32 bits"))? };
            }
        }
        // None where it runs again for its texts (`join_program::text_item`): its passes are counted.
        if counters.is_null() {
            return Ok(made.out);
        }
        for (k, passed) in made.passed.iter().enumerate() {
            if let Some(w) = c.counter[k] {
                for (m, &n) in passed.iter().enumerate() {
                    // SAFETY: its stage's counters' words of the run's counters (the caller's).
                    unsafe { *counters.add(w + m) = (*counters.add(w + m)).wrapping_add(n as u32) };
                }
            }
        }
        Ok(made.out)
    }
}

/// `ClassP::count`: the class run, its rows counted (none held); their count.
unsafe extern "C" fn count(ctx: *const u8, p: *const u8, ar: *const ClassArena, totals: *mut u32, counters: *mut u32) -> u64 {
    // SAFETY: `ctx` is the environment `params` gave it, which the program's maker holds.
    let env = unsafe { &*ctx.cast::<Env>() };
    // SAFETY: the program's parameters and words for the job.
    match unsafe { env.run(p, ar, false, totals, counters, true, |slots| Out::counting(slots.len())) } {
        Ok(out) => out.len() as u64,
        Err(why) => {
            env.fail(why);
            0
        }
    }
}

/// `ClassP::scatter`: the class run again, its rows written into the table its count placed (`cap` rows a slot, each
/// slot's column at its slot's), from row `at`.
unsafe extern "C" fn scatter(ctx: *const u8, p: *const u8, ar: *const ClassArena, o: *mut i64, cap: u32, at: u32) {
    // SAFETY: as `count`'s.
    let env = unsafe { &*ctx.cast::<Env>() };
    // SAFETY: the table holds `cap` rows a slot, placed from the count for this job's rows alone; no words counted.
    let run = unsafe { env.run(p, ar, true, core::ptr::null_mut(), core::ptr::null_mut(), false, |slots| Out::into_cols_from(slots, o, cap as usize, at as usize)) };
    if let Err(why) = run {
        env.fail(why);
    }
}

/// `ClassP::grow`: the class run straight into the table's room, each slot's column at its slot's; its rows (more
/// than the room where it made more: the gate stops the program there).
unsafe extern "C" fn grow(ctx: *const u8, p: *const u8, ar: *const ClassArena, totals: *mut u32, counters: *mut u32, o: *mut i64, cap: u32) -> u64 {
    // SAFETY: as `count`'s.
    let env = unsafe { &*ctx.cast::<Env>() };
    // SAFETY: the table's room is `cap` rows a slot, its slots' columns written by this job alone; the program's words.
    match unsafe { env.run(p, ar, true, totals, counters, true, |slots| Out::into_cols(slots, o, cap as usize)) } {
        Ok(out) => out.len() as u64,
        Err(why) => {
            env.fail(why);
            0
        }
    }
}

// ---- Its records: what each call makes the class from. ----
//
// A class job's parameters are its `ClassP` and, after it, its records (`metal_join::Batch::class_item`), every word
// that holds an address one its job reaches, so a capture binds each again where the replay places what it points
// into. All u64 words:
//
//   RECORDS_MAGIC, its slots' count, the slots, its stages' count, each stage's (in, out), each stage's counter's
//   first word (`NO_COUNTER`: none), its rows guessed;
//   then each stage's record: its flags (`VIEW`, `WHOLE`, `PASS`, `MAP`, `AUTO`), its index, its relation's block and far
//   base (0: none, its own), its rolling cache's id (`NO_CACHE`: none), its row text's automaton's address (0: none)
//   and its four numbers, its witness probes' count, its stage record (`Stage`, as the stage binds it), then each
//   probe's block, far base and record.

/// The first word of a class job's records, after its `ClassP`.
pub const RECORDS_MAGIC: u64 = u64::from_le_bytes(*b"CLASSREC");
/// A stage read as a view's (`Desc::view`): its record the device's bound one.
pub const VIEW: u64 = 1;
/// A stage whose relation is read whole where it lies (`Desc::rel`).
pub const WHOLE: u64 = 2;
/// A pass's stage (`Form::Pass`).
pub const PASS: u64 = 4;
/// A map's stage (`Form::Map`).
pub const MAP: u64 = 8;
/// A row text's stage: its automaton (its address in the records) and cache, which a capture does not hold (the lab
/// refuses its job).
pub const AUTO: u64 = 16;
pub const NO_COUNTER: u64 = u64::MAX;
pub const NO_CACHE: u64 = u64::MAX;

/// One stage of a captured item, as its records hold it.
pub struct Rec<'a> {
    pub flags: u64,
    pub index: usize,
    pub stage: &'a Stage,
    pub r: *const u8,
    pub rf: *const u8,
    pub cache_id: Option<u32>,
    /// A row text's automaton as its stage reads it (`Job::g`) and its numbers (`Desc::auto`).
    pub auto: Option<(*const u8, [u32; 4])>,
    pub witness: Vec<(&'a Stage, *const u8, *const u8)>,
}

/// A class job's records: its rows' slots, its stages' tables and counters, its rows guessed, its stages.
pub struct Captured<'a> {
    pub slots: Vec<usize>,
    pub io: Vec<(usize, usize)>,
    pub counter: Vec<Option<usize>>,
    pub guess: usize,
    pub stages: Vec<Rec<'a>>,
}

/// The records after a class job's `ClassP` at `p` (its parameters): none where it has none.
///
/// # Safety
/// `p` is a class job's parameters, as the program (or a replay, its addresses bound again) placed them.
pub unsafe fn records<'a>(p: *const u8) -> Option<Captured<'a>> {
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
    let n = next(&mut at) as usize;
    let slots: Vec<usize> = (0..n).map(|_| next(&mut at) as usize).collect();
    let ns = next(&mut at) as usize;
    let io: Vec<(usize, usize)> = (0..ns).map(|_| (next(&mut at) as usize, next(&mut at) as usize)).collect();
    let counter: Vec<Option<usize>> = (0..ns).map(|_| Some(next(&mut at)).filter(|&c| c != NO_COUNTER).map(|c| c as usize)).collect();
    let guess = next(&mut at) as usize;
    let mut stages = Vec::with_capacity(ns);
    // SAFETY: as above: a record after its words.
    let stage = |at: &mut *const u64| unsafe {
        let s = &*at.cast::<Stage>();
        *at = at.cast::<u8>().add(size_of::<Stage>()).cast::<u64>();
        s
    };
    for _ in 0..ns {
        let (flags, index, r, rf, cache) = (next(&mut at), next(&mut at) as usize, next(&mut at) as *const u8, next(&mut at) as *const u8, next(&mut at));
        let (g, nums) = (next(&mut at) as *const u8, [0; 4].map(|_| next(&mut at) as u32));
        let nw = next(&mut at) as usize;
        let s = stage(&mut at);
        let mut witness = Vec::with_capacity(nw);
        for _ in 0..nw {
            let (wr, wf) = (next(&mut at) as *const u8, next(&mut at) as *const u8);
            witness.push((stage(&mut at), wr, wf));
        }
        stages.push(Rec { flags, index, stage: s, r, rf, cache_id: (cache != NO_CACHE).then_some(cache as u32), auto: (!g.is_null()).then_some((g, nums)), witness });
    }
    Some(Captured { slots, io, counter, guess, stages })
}

impl<'a> Captured<'a> {
    /// Its stages' descriptions, as the engine's run makes them (`setfix::device::Run::descs`).
    pub fn descs(&self) -> Vec<Desc<'a>> {
        self.stages
            .iter()
            .map(|r| {
                let form = if r.flags & PASS != 0 {
                    Form::Pass
                } else if r.flags & MAP != 0 {
                    Form::Map
                } else {
                    Form::Stage
                };
                // SAFETY: its descriptor, at `r_at` in its block, which the capture's replay holds.
                let rel: Option<&Relation> = (r.flags & WHOLE != 0 && !r.r.is_null()).then(|| unsafe { &*(r.r.add(r.stage.r_at as usize) as *const Relation) });
                let view = (r.flags & VIEW != 0).then_some(BoundStage { stage: r.stage, r: r.r, rf: r.rf });
                let mut d = crate::desc!(r.stage, rel, r.index, form, view);
                d.cache_id = r.cache_id;
                d.auto = r.auto;
                d.witness = r.witness.iter().map(|&(stage, r, rf)| BoundStage { stage, r, rf }).collect();
                d
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records as the engine writes them (`metal_join::Batch::class_item`) read back whole: their head, each stage's
    /// flags, index, addresses, cache id, automaton and record, a witness's probes.
    #[test]
    fn records_read_the_trailer_back() {
        let n = size_of::<Stage>();
        let stage = |mode: u8| {
            let mut b = vec![0u8; n];
            b[0] = mode;
            b
        };
        let mut p = vec![0u8; size_of::<ClassP>()];
        let words = |p: &mut Vec<u8>, ws: &[u64]| p.extend(ws.iter().flat_map(|w| w.to_ne_bytes()));
        words(&mut p, &[RECORDS_MAGIC, 2, 3, 5, 2, 0, 1, 1, 2, NO_COUNTER, 7, 64]);
        words(&mut p, &[VIEW | PASS, 0, 0x1000, 0, NO_CACHE, 0, 0, 0, 0, 0, 0]);
        p.extend(stage(1));
        words(&mut p, &[WHOLE | AUTO, 2, 0x2000, 0x3000, 9, 0x5000, 1, 2, 3, 4, 1]);
        p.extend(stage(2));
        words(&mut p, &[0x4000, 0]);
        p.extend(stage(3));
        // An 8-byte-aligned copy, as the program's parameters lie.
        let mut aligned = vec![0u64; p.len().div_ceil(8)];
        // SAFETY: into a buffer of at least its bytes.
        unsafe { std::ptr::copy_nonoverlapping(p.as_ptr(), aligned.as_mut_ptr().cast::<u8>(), p.len()) };
        // SAFETY: a trailer laid out as `records` reads it.
        let c = unsafe { records(aligned.as_ptr().cast::<u8>()) }.expect("its magic");
        assert_eq!(c.slots, [3, 5]);
        assert_eq!(c.io, [(0, 1), (1, 2)]);
        assert_eq!(c.counter, [None, Some(7)]);
        assert_eq!(c.guess, 64);
        assert_eq!(c.stages.len(), 2);
        let (a, b) = (&c.stages[0], &c.stages[1]);
        assert_eq!((a.flags, a.index, a.r as usize, a.rf as usize, a.cache_id, a.witness.len()), (VIEW | PASS, 0, 0x1000, 0, None, 0));
        assert_eq!((b.flags, b.index, b.r as usize, b.rf as usize, b.cache_id, b.witness.len()), (WHOLE | AUTO, 2, 0x2000, 0x3000, Some(9), 1));
        assert_eq!((a.auto.is_none(), b.auto.map(|(g, n)| (g as usize, n))), (true, Some((0x5000, [1, 2, 3, 4]))));
        let first = |s: &Stage| unsafe { *std::ptr::from_ref(s).cast::<u8>() };
        assert_eq!((first(a.stage), first(b.stage), first(b.witness[0].0)), (1, 2, 3));
        assert_eq!((b.witness[0].1 as usize, b.witness[0].2 as usize), (0x4000, 0));
    }

    /// Parameters with no records after their `ClassP` have none.
    #[test]
    fn no_trailer_no_records() {
        let p = vec![0u64; size_of::<ClassP>() / 8 + 1];
        // SAFETY: its `ClassP` and a word past it.
        assert!(unsafe { records(p.as_ptr().cast::<u8>()) }.is_none());
    }
}
