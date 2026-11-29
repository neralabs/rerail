//! A class item: a rule of a program of rounds run by its shape's generated class (`rerail_join_classes`) inside the
//! program, on the CPU device. The program's item calls the class through `ClassP`'s functions here (the executor,
//! `rerail_ukl_rust::join_program`, lies below the classes); the class reads its own relation's delta as the round left
//! it (its `Scan` reads the delta's length when it runs) and writes its rows where the round's union reads them.
//!
//! Two forms, chosen by `RERAIL_CLASS_ITEM` (`count`, the default, or `grow`):
//! - count then copy: the item's count runs the class into rows of its own, the level's scan places the rule's last
//!   table from that count, and the item's scatter copies the rows there;
//! - grow: the item runs the class straight into the last table's room (the rows guessed), and the round's gate holds
//!   its count to that room, as it holds a stage's (past it, the component runs again at its exact size).

use super::mj;
use rerail_join_classes::class::{Desc, Part};
use rerail_join_classes::parts::Out;
use rerail_ukl_rust::join_program::ClassP;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Whether a class item grows into its table's room (`RERAIL_CLASS_ITEM=grow`), else counts then copies.
pub(super) fn grows() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "grow")
}

/// Whether class items are off (`RERAIL_CLASS_ITEM=off`): a round's rules run by their stages.
pub(super) fn off() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "off")
}

/// A rule's class as its round's item runs it: its parts made when it first runs (its probes' indexes are built by
/// then, in its level's index phase), then each round's rows. Fields drop in order: its parts before what they read.
pub(super) struct ClassItem {
    parts: RefCell<Option<Vec<Part<'static>>>>,
    descs: Vec<Desc<'static>>,
    dir: rerail_blocks::atoms::AtomsDir,
    cache: *const u8,
    /// The slots its rows hold (the head's), each its column of the rule's last table.
    slots: Vec<usize>,
    /// Its stages' tables (`Run::io`), the last's its rows'; their counters' first words (`Run::counter`).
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
    /// Why a round's class failed, for the host to read when the program is done (`Run::failed`).
    pub(super) failed: RefCell<Option<String>>,
    /// What its parts read: its stages' relations (the delta's, the probes'), held past them.
    _held: Vec<Rc<mj::DevRel>>,
}

impl ClassItem {
    /// The item of a run whose stages `descs` describe (`Run::descs`), its rows' slots `slots`, guessed `guess` rows;
    /// `held` the relations they read.
    ///
    /// # Safety
    /// What `descs` point at (the run's views' records, its automata, the relations in `held`) lives as long as the
    /// item; the program that calls it is done before the item is dropped.
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn new(descs: Vec<Desc<'_>>, atoms: &[rerail_blocks::atoms::Run], cache: *const u8, slots: &[usize], io: &[(usize, usize)], counter: &[Option<usize>], guess: usize, held: Vec<Rc<mj::DevRel>>) -> ClassItem {
        // SAFETY: the caller's: what the descriptions borrow outlives the item.
        let descs: Vec<Desc<'static>> = unsafe { std::mem::transmute::<Vec<Desc<'_>>, Vec<Desc<'static>>>(descs) };
        ClassItem {
            parts: RefCell::new(None),
            seen: RefCell::new(vec![Vec::new(); descs.len()]),
            descs,
            dir: rerail_blocks::atoms::AtomsDir::host(atoms),
            cache,
            slots: slots.to_vec(),
            io: io.to_vec(),
            counter: counter.to_vec(),
            last: io.last().map_or(0, |io| io.1),
            guess: guess.max(1),
            out: RefCell::new(None),
            unheld: Cell::new(0),
            failed: RefCell::new(None),
            _held: held,
        }
    }

    /// Its program item's parameters: its functions, and itself as their state (boxed: its address stays).
    pub(super) fn params(self: &Box<Self>) -> Vec<u8> {
        let p = ClassP { count, scatter, grow, ctx: std::ptr::from_ref::<ClassItem>(self).cast() };
        // SAFETY: `ClassP` is `repr(C)`: three function pointers and a pointer, no padding.
        unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&p).cast::<u8>(), size_of::<ClassP>()) }.to_vec()
    }

    /// The class run once, into `out`: its stages' counts into `totals` (all but its last's) and the counters they
    /// passed this round added to `counters`. Its rows.
    ///
    /// # Safety
    /// `totals` and `counters` are the run's words (`Run::totals`, `Run::counters`).
    unsafe fn run(&self, totals: *mut u32, counters: *mut u32, out: Out) -> Result<Out, String> {
        let mut parts = self.parts.borrow_mut();
        if parts.is_none() {
            *parts = Some(rerail_join_classes::class::parts(&self.descs, self.dir.root(), self.cache, &self.slots)?);
        }
        let made = rerail_join_classes::class::run_into(parts.as_ref().expect("its parts"), &self.slots, out)?;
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
    let it = unsafe { &*ctx.cast::<ClassItem>() };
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
    let it = unsafe { &*ctx.cast::<ClassItem>() };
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
    let it = unsafe { &*ctx.cast::<ClassItem>() };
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
