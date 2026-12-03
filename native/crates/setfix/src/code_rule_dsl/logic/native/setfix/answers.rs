//! SPIKE (searches shared across chunks, "Pricing a Join's Searches" step 6): a step's answers by key, so a key asked
//! again is not searched again. A step reads a held relation (`Src::In`), fixed while its stratum runs; the table holds
//! each key's candidate ids as the search found them (the step still checks and reads each row).
//!
//! `RERAIL_ANSWERS` picks where a table lives, which is what its coordination costs:
//! - `off` (the default): none;
//! - `run`: the probe state's own (`LastProbe`), one per morsel and walk: no coordination, and a key another morsel or
//!   an earlier walk asked is searched again;
//! - `walk`: `run`'s, read after a table the step's earlier walks made (`Share::frozen`), read without a lock while a
//!   walk runs; a run's own keys are merged into it once, as the run ends (one lock, a copy of the table);
//! - `shared`: one table for the step, every ask and every new key under its lock.
//!
//! A table is the relation's while the relation is the same (`Stamp`: where its rows are and how many): a later run of
//! the stratum over another relation starts it again.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use rerail_blocks::vector::Vector;


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode { Off, Run, Walk, Shared }

pub(super) fn mode() -> Mode {
    static M: OnceLock<Mode> = OnceLock::new();
    *M.get_or_init(|| match std::env::var("RERAIL_ANSWERS").as_deref() {
        Ok("run") => Mode::Run,
        Ok("walk") => Mode::Walk,
        Ok("shared") => Mode::Shared,
        _ => Mode::Off,
    })
}

/// The most candidates a key's answer keeps: a key with more is searched each time.
pub(super) const MOST: usize = 256;

type Map<V> = rustc_hash::FxHashMap<Box<[i64]>, V>;
/// A key's candidate ids (`candidates`).
pub(super) type Ids = Arc<Vector<u32>>;
/// A lookup's answer (`cands::look`): the values it binds, by column, or none where no row holds the key.
pub(super) type Look = Option<Arc<[i64]>>;

/// The relation a table's answers are of: its rows' address and count.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Stamp(usize, usize);
impl Stamp {
    pub(super) fn of(rel: &super::InRel) -> Stamp { Stamp(rel as *const _ as usize, rel.len()) }
}

/// A join step's tables kept across its runs (`walk`, `shared`), and what they cost.
pub struct Share<V> {
    /// Off for the rest of the run: its first `TRIAL` asks hit less than a quarter of the time.
    off: std::sync::atomic::AtomicBool,
    frozen: Mutex<Option<(Stamp, Arc<Map<V>>)>>,
    shared: Mutex<Option<(Stamp, Map<V>)>>,
    pub(super) tally: Mutex<Tally>,
    /// The step's name in the report (`label`): its counts are printed as the step is let go.
    pub(super) label: OnceLock<String>,
}
impl<V> Default for Share<V> {
    fn default() -> Self { Share { off: Default::default(), frozen: Mutex::new(None), shared: Mutex::new(None), tally: Mutex::default(), label: OnceLock::new() } }
}
impl<V> Drop for Share<V> {
    fn drop(&mut self) {
        let t = *self.tally.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner);
        if t.hits + t.misses > 0 && let Some(l) = self.label.get() {
            eprintln!("ANSWERS-END {:?} {l}: hits {} frozen {} misses {} too_many {} merges {} merge_ms {:.2} lock_ms {:.2}", mode(), t.hits, t.frozen_hits, t.misses, t.too_many, t.merges, t.merge_ns as f64 / 1e6, t.lock_ns as f64 / 1e6);
        }
    }
}

/// Counted per step, reported with the profile (`report`).
#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Tally {
    pub hits: u64,
    pub frozen_hits: u64,
    pub misses: u64,
    pub too_many: u64,
    /// Time in the merge at a run's end (`walk`) and under the lock (`shared`), ns.
    pub merge_ns: u64,
    pub lock_ns: u64,
    pub merges: u64,
}

/// A probe state's table (`LastProbe::answers`).
pub(super) struct Table<V: Clone> {
    to: Option<Arc<Share<V>>>,
    stamp: Stamp,
    mine: Map<V>,
    frozen: Option<Arc<Map<V>>>,
    loaded: bool,
    tally: Tally,
}
impl<V: Clone> Default for Table<V> {
    fn default() -> Self { Table::with(None) }
}

/// A copy of a probe state starts a table of its own, merged into the same step's.
impl<V: Clone> Clone for Table<V> {
    fn clone(&self) -> Self { Table::with(self.to.clone()) }
}

impl<V: Clone> Table<V> {
    pub(super) fn of(to: &Arc<Share<V>>) -> Table<V> {
        if mode() == Mode::Off { return Table::default() }
        Table::with(Some(to.clone()))
    }

    fn with(to: Option<Arc<Share<V>>>) -> Table<V> {
        Table { to, stamp: Stamp::default(), mine: Map::default(), frozen: None, loaded: false, tally: Tally::default() }
    }

    /// Whether the step keeps answers: it has a table, not let go (`Share::off`).
    pub(super) fn on(&self) -> bool { self.to.as_ref().is_some_and(|t| !t.off.load(std::sync::atomic::Ordering::Relaxed)) }

    /// The answer to `key` of relation `stamp`, if this table holds it.
    pub(super) fn get(&mut self, stamp: Stamp, key: &[i64]) -> Option<V> {
        if !self.on() { return None }
        let asks = self.tally.hits + self.tally.misses;
        if chosen_steps().is_none() && asks == rerail_join_classes::parts::TRIAL && self.tally.hits * 4 < asks {
            if let Some(t) = &self.to { t.off.store(true, std::sync::atomic::Ordering::Relaxed) }
            return None;
        }
        if self.stamp != stamp {
            self.flush();
            self.stamp = stamp;
            self.loaded = false;
        }
        let to = self.to.as_ref()?;
        match mode() {
            Mode::Off => None,
            Mode::Shared => {
                let t0 = Instant::now();
                let g = to.shared.lock().unwrap();
                let hit = match &*g {
                    Some((s, m)) if *s == stamp => m.get(key).cloned(),
                    _ => None,
                };
                drop(g);
                self.tally.lock_ns += t0.elapsed().as_nanos() as u64;
                if hit.is_some() { self.tally.hits += 1 } else { self.tally.misses += 1 }
                hit
            }
            Mode::Run | Mode::Walk => {
                if let Some(a) = self.mine.get(key) {
                    self.tally.hits += 1;
                    return Some(a.clone());
                }
                if mode() == Mode::Walk {
                    if !self.loaded {
                        self.loaded = true;
                        self.frozen = to.frozen.lock().unwrap().as_ref().filter(|(s, _)| *s == stamp).map(|(_, m)| m.clone());
                    }
                    if let Some(a) = self.frozen.as_ref().and_then(|m| m.get(key)) {
                        self.tally.hits += 1;
                        self.tally.frozen_hits += 1;
                        return Some(a.clone());
                    }
                }
                self.tally.misses += 1;
                None
            }
        }
    }

    /// `key`'s answer `a` kept.
    pub(super) fn put(&mut self, key: &[i64], a: V) {
        if !self.on() { return }
        let Some(to) = self.to.as_ref() else { return };
        match mode() {
            Mode::Off => {}
            Mode::Shared => {
                let t0 = Instant::now();
                let mut g = to.shared.lock().unwrap();
                if g.as_ref().is_none_or(|(s, _)| *s != self.stamp) { *g = Some((self.stamp, Map::default())); }
                g.as_mut().unwrap().1.insert(key.into(), a);
                drop(g);
                self.tally.lock_ns += t0.elapsed().as_nanos() as u64;
            }
            Mode::Run | Mode::Walk => { self.mine.insert(key.into(), a); }
        }
    }

    /// An answer not kept: it had too many candidates (`MOST`).
    pub(super) fn too_many(&mut self) { self.tally.too_many += 1 }

    /// A run's keys merged into the step's frozen table (`walk`), and its counts into the step's.
    fn flush(&mut self) {
        let Some(to) = self.to.clone() else { return };
        if mode() == Mode::Walk && !self.mine.is_empty() {
            let t0 = Instant::now();
            let mut g = to.frozen.lock().unwrap();
            let mut m: Map<V> = match g.take() {
                Some((s, m)) if s == self.stamp => Arc::try_unwrap(m).unwrap_or_else(|m| (*m).clone()),
                _ => Map::default(),
            };
            for (k, v) in self.mine.drain() { m.entry(k).or_insert(v); }
            *g = Some((self.stamp, Arc::new(m)));
            drop(g);
            self.tally.merge_ns += t0.elapsed().as_nanos() as u64;
            self.tally.merges += 1;
        }
        self.mine.clear();
        self.frozen = None;
        let t = std::mem::take(&mut self.tally);
        let mut s = to.tally.lock().unwrap();
        s.hits += t.hits;
        s.frozen_hits += t.frozen_hits;
        s.misses += t.misses;
        s.too_many += t.too_many;
        s.merge_ns += t.merge_ns;
        s.lock_ns += t.lock_ns;
        s.merges += t.merges;
    }
}

impl<V: Clone> Drop for Table<V> {
    fn drop(&mut self) { self.flush() }
}

/// SPIKE (within a chunk, "Pricing a Join's Searches" step 2): `RERAIL_CHUNK_SHARE=on` answers a chunk's row whose key
/// an earlier row of the chunk asked from that row (`cands::ask_derived_chunk`), not by its own search.
pub(super) fn chunk_share() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("RERAIL_CHUNK_SHARE").is_ok_and(|v| v == "on"))
}

/// SPIKE: `RERAIL_LOOKS=on` keeps a lookup's answers (`cands::look`), its bound values, beside its candidates' table.
pub(super) fn looks() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("RERAIL_LOOKS").is_ok_and(|v| v == "on"))
}

/// SPIKE: a join step's table of a class probe's held places across chunks (`ProbeSetup::remembering`), for the
/// relation it was made for (`Stamp`), and its counts printed as the step is let go.
pub struct Places<V = Arc<[u32]>> {
    r: Mutex<Option<(Stamp, Arc<rerail_join_classes::parts::Remembered<V>>)>>,
    pub(super) label: OnceLock<String>,
}
impl<V> Default for Places<V> {
    fn default() -> Self { Places { r: Mutex::new(None), label: OnceLock::new() } }
}

impl<V> Places<V> {
    /// The table for relation `stamp` (a new one where it was another's), where tables are kept (`RERAIL_ANSWERS`).
    pub(super) fn for_rel(&self, stamp: Stamp) -> Option<Arc<rerail_join_classes::parts::Remembered<V>>> {
        use rerail_join_classes::parts::{Remember, Remembered};
        let m = match mode() { Mode::Off => return None, Mode::Run => Remember::Run, Mode::Walk => Remember::Walk, Mode::Shared => Remember::Shared };
        let mut g = self.r.lock().unwrap();
        match &*g {
            Some((s, r)) if *s == stamp => Some(r.clone()),
            _ => {
                let r = Arc::new(Remembered::new(m, chosen_steps().is_none()));
                *g = Some((stamp, r.clone()));
                Some(r)
            }
        }
    }
    pub(super) fn tally(&self) -> Option<rerail_join_classes::parts::RememberTally> {
        self.r.lock().unwrap().as_ref().map(|(_, r)| *r.tally.lock().unwrap())
    }
}

impl<V> Drop for Places<V> {
    fn drop(&mut self) {
        if let (Some(t), Some(l)) = (self.tally(), self.label.get()) && t.hits + t.misses > 0 {
            eprintln!("PLACES-END {:?} {l}: hits {} frozen {} misses {} merges {} merge_ms {:.2} lock_ms {:.2}", mode(), t.hits, t.frozen_hits, t.misses, t.merges, t.merge_ns as f64 / 1e6, t.lock_ns as f64 / 1e6);
        }
    }
}

/// SPIKE: the steps a profile chose for tables (`RERAIL_ANSWERS_STEPS`: a file of lines `step<TAB>join's shape key`,
/// `shape_key`'s), standing in for the planner's choice by observed searches; without it, every step's table, each
/// let go where its first asks rarely hit (`TRIAL`).
pub(super) fn chosen_steps() -> Option<&'static rustc_hash::FxHashSet<(usize, String)>> {
    static S: OnceLock<Option<rustc_hash::FxHashSet<(usize, String)>>> = OnceLock::new();
    S.get_or_init(|| {
        let f = std::env::var("RERAIL_ANSWERS_STEPS").ok()?;
        let text = std::fs::read_to_string(f).ok()?;
        Some(text.lines().filter_map(|l| { let (a, b) = l.split_once('\t')?; Some((a.parse().ok()?, b.to_string())) }).collect())
    }).as_ref()
}
