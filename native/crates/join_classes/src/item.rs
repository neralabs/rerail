//! A class item's host side: a rule of a program of rounds run by its shape's class inside the program, on the CPU
//! device. The program calls it through `ClassP`'s functions (the executor, `rerail_ukl_rust::join_program`, lies
//! below the classes); its class reads its own relation's delta as the round left it (its `Scan` reads the delta's
//! length when it runs) and writes its rows where the round's union reads them. The engine makes one from its run
//! (`setfix::device::class_item`), the join lab from a capture's records of it (`records`): both run this.
//!
//! Two forms (the engine's `RERAIL_CLASS_ITEM`):
//! - count then copy (`count`, `scatter`): the class runs into rows of its own, the level's scan places the rule's
//!   last table from that count, and the scatter copies the rows there;
//! - grow (`grow`): the class runs straight into the last table's room (the rows guessed), and the round's gate holds
//!   its count to that room, as it holds a stage's.

use crate::class::{Desc, Form, Part};
use crate::parts::Out;
use crate::view::BoundStage;
use rerail_blocks::relation::Relation;
use rerail_ukl_rust::join_program::{ClassP, Stage};
use std::cell::{Cell, RefCell};

/// A rule's class as its round's item runs it: its parts made when it first runs (its probes' indexes are built by
/// then, in its level's index phase), then each round's rows.
pub struct Item {
    parts: RefCell<Option<Vec<Part<'static>>>>,
    descs: Vec<Desc<'static>>,
    atoms: *const u8,
    cache: *const u8,
    /// The slots its rows hold (the head's), each its column of the rule's last table.
    slots: Vec<usize>,
    /// Its stages' tables (in, out), the last's its rows'; their counters' first words.
    io: Vec<(usize, usize)>,
    counter: Vec<Option<usize>>,
    last: usize,
    /// Its rows guessed: its own rows' first room (count), or its table's (grow).
    guess: usize,
    /// A count's rows, until its scatter copies them.
    out: RefCell<Option<Out>>,
    /// Each stage's counters as its parts have counted them so far (theirs add up over the rounds).
    seen: RefCell<Vec<Vec<u64>>>,
    unheld: Cell<u64>,
    /// Why a round's class failed, for its maker to read when the program is done.
    failed: RefCell<Option<String>>,
}

impl Item {
    /// The item of a run whose stages `descs` describe, its atoms' directory `atoms` and rolling cache `cache` (the
    /// text parts'), its rows' slots `slots`, its stages' tables `io` and counters `counter`, guessed `guess` rows.
    ///
    /// # Safety
    /// What `descs`, `atoms` and `cache` point at lives as long as the item; the program that calls it is done before
    /// the item is dropped.
    pub unsafe fn new(descs: Vec<Desc<'_>>, atoms: *const u8, cache: *const u8, slots: &[usize], io: &[(usize, usize)], counter: &[Option<usize>], guess: usize) -> Item {
        // SAFETY: the caller's: what the descriptions borrow outlives the item.
        let descs: Vec<Desc<'static>> = unsafe { std::mem::transmute::<Vec<Desc<'_>>, Vec<Desc<'static>>>(descs) };
        Item {
            parts: RefCell::new(None),
            seen: RefCell::new(vec![Vec::new(); descs.len()]),
            descs,
            atoms,
            cache,
            slots: slots.to_vec(),
            io: io.to_vec(),
            counter: counter.to_vec(),
            last: io.last().map_or(0, |io| io.1),
            guess: guess.max(1),
            out: RefCell::new(None),
            unheld: Cell::new(0),
            failed: RefCell::new(None),
        }
    }

    /// Its program item's parameters: its functions, and itself as their state (boxed: its address stays).
    pub fn params(self: &Box<Self>) -> [u8; size_of::<ClassP>()] {
        let p = ClassP { count, scatter, grow, ctx: std::ptr::from_ref::<Item>(self).cast() };
        // SAFETY: `ClassP` is `repr(C)`: three function pointers and a pointer, no padding.
        unsafe { std::mem::transmute::<ClassP, [u8; size_of::<ClassP>()]>(p) }
    }

    /// Why a round's class failed, if one did.
    pub fn failed(&self) -> Option<String> {
        self.failed.borrow().clone()
    }

    /// The class run once, into `out`: its stages' counts into `totals` (all but its last's) and the counters they
    /// passed this round added to `counters`. Its rows.
    ///
    /// # Safety
    /// `totals` and `counters` are the run's words.
    unsafe fn run(&self, totals: *mut u32, counters: *mut u32, out: Out) -> Result<Out, String> {
        let mut parts = self.parts.borrow_mut();
        if parts.is_none() {
            *parts = Some(crate::class::parts(&self.descs, self.atoms, self.cache, &self.slots)?);
        }
        let made = crate::class::run_into(parts.as_ref().expect("its parts"), &self.slots, out)?;
        if made.unheld > self.unheld.get() {
            return Err("a text read of a symbol the atoms directory does not hold".to_owned());
        }
        self.unheld.set(made.unheld);
        for (k, &n) in made.counts.iter().enumerate() {
            let (i, o) = self.io[k];
            if i != o && o != self.last {
                // SAFETY: slot `o` of the run's totals (the caller's).
                unsafe { *totals.add(o) = u32::try_from(n).map_err(|_| format!("a class's stage of {n} rows past a count's 32 bits"))? };
            }
        }
        let mut seen = self.seen.borrow_mut();
        for (k, passed) in made.passed.iter().enumerate() {
            let before = std::mem::replace(&mut seen[k], passed.clone());
            if let Some(c) = self.counter[k] {
                for (m, &n) in passed.iter().enumerate() {
                    let d = n - before.get(m).copied().unwrap_or(0);
                    // SAFETY: its stage's counters' words of the run's counters (the caller's).
                    unsafe { *counters.add(c + m) = (*counters.add(c + m)).wrapping_add(d as u32) };
                }
            }
        }
        Ok(made.out)
    }

    fn fail(&self, why: String) {
        self.failed.borrow_mut().get_or_insert(why);
    }
}

/// `ClassP::count`: the class run into rows of its own, held for its scatter; their count.
unsafe extern "C" fn count(ctx: *const u8, totals: *mut u32, counters: *mut u32) -> u64 {
    // SAFETY: `ctx` is the item `params` gave it, which the program's run holds.
    let it = unsafe { &*ctx.cast::<Item>() };
    // SAFETY: the program's words for the run.
    match unsafe { it.run(totals, counters, Out::new(it.slots.len(), it.guess)) } {
        Ok(out) => {
            let n = out.len() as u64;
            *it.out.borrow_mut() = Some(out);
            n
        }
        Err(why) => {
            it.fail(why);
            0
        }
    }
}

/// `ClassP::scatter`: the rows its count held into the table its count placed, each slot's column at its slot's.
unsafe extern "C" fn scatter(ctx: *const u8, o: *mut i64, cap: u32, at: u32) {
    // SAFETY: as `count`'s.
    let it = unsafe { &*ctx.cast::<Item>() };
    let Some(out) = it.out.borrow_mut().take() else { return };
    let (cap, at) = (cap as usize, at as usize);
    let n = out.len().min(cap.saturating_sub(at));
    for (k, &s) in it.slots.iter().enumerate() {
        // SAFETY: the table holds `cap` rows a slot (its count placed it, `n` of them its rows past `at`).
        out.read(k, 0, unsafe { std::slice::from_raw_parts_mut(o.add(s * cap + at), n) });
    }
}

/// `ClassP::grow`: the class run straight into the table's room, each slot's column at its slot's; its rows (more
/// than the room where it made more: the gate stops the program there).
unsafe extern "C" fn grow(ctx: *const u8, totals: *mut u32, counters: *mut u32, o: *mut i64, cap: u32) -> u64 {
    // SAFETY: as `count`'s.
    let it = unsafe { &*ctx.cast::<Item>() };
    // SAFETY: the table's room is `cap` rows a slot, its slots' columns written by this item alone.
    let out = unsafe { Out::into_cols(&it.slots, o, cap as usize) };
    // SAFETY: the program's words for the run.
    match unsafe { it.run(totals, counters, out) } {
        Ok(out) => out.len() as u64,
        Err(why) => {
            it.fail(why);
            0
        }
    }
}

// ---- Its records in a capture: what the join lab makes it from. ----
//
// A captured class item's parameters are its `ClassP` and, after it, its records (the engine writes them while it
// captures: `metal_join::Batch::class_item`), every word that holds an address one its job reaches, so the capture
// binds each again where the replay places what it points into. All u64 words:
//
//   RECORDS_MAGIC, its slots' count, the slots, its stages' count, each stage's (in, out), each stage's counter's
//   first word (`NO_COUNTER`: none), its rows guessed;
//   then each stage's record: its flags (`VIEW`, `WHOLE`, `PASS`, `MAP`, `AUTO`), its index, its relation's block and far
//   base (0: none, its own), its rolling cache's id (`NO_CACHE`: none), its witness probes' count, its stage record
//   (`Stage`, as the stage binds it), then each probe's block, far base and record.

/// The first word of a captured class item's records, after its `ClassP`.
pub const RECORDS_MAGIC: u64 = u64::from_le_bytes(*b"CLASSREC");
/// A stage read as a view's (`Desc::view`): its record the device's bound one.
pub const VIEW: u64 = 1;
/// A stage whose relation is read whole where it lies (`Desc::rel`).
pub const WHOLE: u64 = 2;
/// A pass's stage (`Form::Pass`).
pub const PASS: u64 = 4;
/// A map's stage (`Form::Map`).
pub const MAP: u64 = 8;
/// A row text's stage: its automaton and cache, which a capture does not record (the lab refuses its item).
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
    pub witness: Vec<(&'a Stage, *const u8, *const u8)>,
}

/// A captured class item's records: its rows' slots, its stages' tables and counters, its rows guessed, its stages.
pub struct Captured<'a> {
    pub slots: Vec<usize>,
    pub io: Vec<(usize, usize)>,
    pub counter: Vec<Option<usize>>,
    pub guess: usize,
    pub stages: Vec<Rec<'a>>,
}

/// The records after a class item's `ClassP` at `p` bound again to addresses: in a launch's parameters each place they
/// hold is a reference into its table of bases `bases` (decision 0737: the program's relocation made it one), which a
/// host's records hold as an address (`records` reads them so). Each block and far base, and each stage record's view
/// directory, kind set and node directory, made the address it names. False where it has no records.
///
/// # Safety
/// `p` is a class item's parameters, as the replay placed them, writable; `bases` the launch's table of bases, every
/// reference they hold one of its slots.
pub unsafe fn bind_records(p: *mut u8, bases: *const *mut u8) -> bool {
    let mut at = p.wrapping_add(size_of::<ClassP>()).cast::<u64>();
    // SAFETY: the caller's: its parameters, laid out as `records` reads them.
    let next = |at: &mut *mut u64| unsafe {
        let w = at.read_unaligned();
        *at = at.add(1);
        w
    };
    // SAFETY: as above; a reference's slot is one of the table's.
    let bound = |w: u64| if w == 0 { 0 } else { unsafe { (*bases.add((w >> 32) as usize)).add(w as u32 as usize) as u64 } };
    // SAFETY: as above: a word of its records, a reference made its address.
    let bind = |at: *mut u64| unsafe { at.write_unaligned(bound(at.read_unaligned())) };
    // SAFETY: as above: a stage record after its words, its view places bound.
    let stage = |at: &mut *mut u64| unsafe {
        let s = at.cast::<u8>();
        for o in [core::mem::offset_of!(Stage, v_dir), core::mem::offset_of!(Stage, v_set), core::mem::offset_of!(Stage, n_dir)] {
            bind(s.add(o).cast::<u64>());
        }
        *at = s.add(size_of::<Stage>()).cast::<u64>();
    };
    if next(&mut at) != RECORDS_MAGIC {
        return false;
    }
    let n = next(&mut at) as usize;
    at = at.wrapping_add(n);
    let ns = next(&mut at) as usize;
    // Its stages' tables and counters, and its guess.
    at = at.wrapping_add(3 * ns + 1);
    for _ in 0..ns {
        // Its flags and index; its relation's block and far base (bound); its cache's id; its probes' count.
        at = at.wrapping_add(2);
        bind(at);
        bind(at.wrapping_add(1));
        at = at.wrapping_add(3);
        let nw = next(&mut at) as usize;
        stage(&mut at);
        for _ in 0..nw {
            bind(at);
            bind(at.wrapping_add(1));
            at = at.wrapping_add(2);
            stage(&mut at);
        }
    }
    true
}

/// The records after a class item's `ClassP` at `p` (its parameters): none where it has none (an item not captured).
///
/// # Safety
/// `p` is a class item's parameters, as the replay placed them, its addresses bound again.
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
        let (flags, index, r, rf, cache, nw) = (next(&mut at), next(&mut at) as usize, next(&mut at) as *const u8, next(&mut at) as *const u8, next(&mut at), next(&mut at) as usize);
        let s = stage(&mut at);
        let mut witness = Vec::with_capacity(nw);
        for _ in 0..nw {
            let (wr, wf) = (next(&mut at) as *const u8, next(&mut at) as *const u8);
            witness.push((stage(&mut at), wr, wf));
        }
        stages.push(Rec { flags, index, stage: s, r, rf, cache_id: (cache != NO_CACHE).then_some(cache as u32), witness });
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
                d.witness = r.witness.iter().map(|&(stage, r, rf)| BoundStage { stage, r, rf }).collect();
                d
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A trailer as the engine writes it (`metal_join::Batch::class_item`) reads back whole: its head, each stage's
    /// flags, index, addresses, cache id and record, a witness's probes.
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
        words(&mut p, &[VIEW | PASS, 0, 0x1000, 0, NO_CACHE, 0]);
        p.extend(stage(1));
        words(&mut p, &[WHOLE, 2, 0x2000, 0x3000, 9, 1]);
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
        assert_eq!((b.flags, b.index, b.r as usize, b.rf as usize, b.cache_id, b.witness.len()), (WHOLE, 2, 0x2000, 0x3000, Some(9), 1));
        let first = |s: &Stage| unsafe { *std::ptr::from_ref(s).cast::<u8>() };
        assert_eq!((first(a.stage), first(b.stage), first(b.witness[0].0)), (1, 2, 3));
        assert_eq!((b.witness[0].1 as usize, b.witness[0].2 as usize), (0x4000, 0));
    }

    /// Parameters with no trailer (an item encoded while not capturing) have no records.
    #[test]
    fn no_trailer_no_records() {
        let p = vec![0u64; size_of::<ClassP>() / 8 + 1];
        // SAFETY: its `ClassP` and a word past it.
        assert!(unsafe { records(p.as_ptr().cast::<u8>()) }.is_none());
    }
}
