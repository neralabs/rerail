//! What each run of a replayed launch made, read where the program left it, by stages or by its class job alike: its
//! last table's rows, its stages' rows out (`totals`) and its counters. Two captures of one launch, its runs by their
//! stages and by their class jobs (`RERAIL_JOIN_CLASSES=off` and `on`, the same `RERAIL_JOIN_CAPTURE_ONLY`), are held
//! to each other run by run (`same`): the "Drop-in Join Classes" design's device equivalence.

use crate::{Engine, Loaded, Wave};
use rerail_ukl_rust::join_program::{Stage, class_jobs};

/// A value of a run's rows: a number, or a made text by its bytes (its value is where it lies in its batch's arena).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Val {
    N(i64),
    Text(Vec<u8>),
}

/// What a run made (`Loaded::outputs`).
#[derive(Debug)]
pub struct RunOut {
    /// Its shape, its rule's key and its stratum (its label's).
    pub shape: String,
    pub rule: String,
    pub stratum: u64,
    /// Run by its class job (else by its stages).
    pub class: bool,
    /// Its rows' slots: a class job's, the slots it writes (its head's); a stage chain's, all its last stage's.
    pub slots: Vec<usize>,
    /// Its rows, each a value a slot of `slots`.
    pub rows: Vec<Vec<Val>>,
    /// Each stage's rows out: `(slot, rows)` of its stages that make a table.
    pub totals: Vec<(usize, u32)>,
    /// Its counters' words.
    pub counters: Vec<u32>,
}

/// A label's rule's key, a class job's as its stages' (`rule class:<key>`).
fn key(rule: &str) -> String {
    rule.trim_start_matches("rule ").trim_start_matches("class:").to_owned()
}

/// A stage's counter words (its `Run::counter` width): a flag word for an aggregate and a stage that reads names, else
/// its count and each passed count.
fn counter_width(s: &Stage) -> usize {
    if matches!(s.mode, 4 | 6 | 7 | 10) { 1 } else { 1 + s.npassed as usize }
}

/// Value `v` of a run whose batch's text arena is `a` (null: none): an arena text's bytes, else the number.
///
/// # Safety
///
/// `a` is the launch's arena, where the lab placed it.
unsafe fn val(a: *const u32, v: i64) -> Val {
    if v < 0 && v != -1 && !a.is_null() {
        let off = ((v as u64) >> 24) & ((1u64 << 39) - 1);
        let len = (v & 0xff_ffff) as u64;
        // SAFETY: the arena's header's room word, then its bytes past its 16-byte header (the caller's).
        unsafe {
            if off + len <= u64::from(*a.add(1)) {
                return Val::Text(std::slice::from_raw_parts(a.cast::<u8>().add(16 + off as usize), len as usize).to_vec());
            }
        }
    }
    Val::N(v)
}

/// The rows of a table of room `cap` at `o` (slot `k`'s column at `o + k * cap`), `n` of them, over `slots`.
///
/// # Safety
///
/// The table holds `cap` rows of each slot of `slots`; `a` as `val`'s.
unsafe fn rows(o: *const i64, cap: usize, n: usize, slots: &[usize], a: *const u32) -> Vec<Vec<Val>> {
    // SAFETY: the caller's.
    (0..n.min(cap)).map(|t| slots.iter().map(|&k| unsafe { val(a, *o.add(k * cap + t)) }).collect()).collect()
}

impl Loaded {
    /// Each of its runs' outputs (`RunOut`), in its labels' order: a run by its stages its chain's (`chains`, in their
    /// first records' order), a class job's (`rule class:…`) its job's (`class_jobs`, in job order). Read after its
    /// run.
    pub fn outputs(&self) -> Result<Vec<RunOut>, String> {
        let items = self.wave.regions.iter().find(|r| r.role == "items").map_or(0, |r| r.len / 16);
        let argv = self.binds_argv();
        // SAFETY: the program's buffers' addresses where the lab placed them, its items region `items` long.
        let mut jobs = unsafe { class_jobs(argv.as_ptr(), items) }.into_iter();
        let mut chains = self.chains().into_iter();
        let mut out = Vec::new();
        for l in &self.wave.labels {
            let class = l.rule.contains("class:");
            let (shape, rule, stratum) = (l.shape.clone(), key(&l.rule), l.stratum);
            if class {
                let j = jobs.next().ok_or_else(|| format!("{}: a class job's label with no class job left", l.rule))?;
                // SAFETY: the job's parameters and words, where the lab placed them, its references named through its
                // table of bases, bound again.
                let place = |w: u64| unsafe { rerail_ukl_rust::join_program::resolved(argv.as_ptr(), w) }.cast_const();
                let mut stages = Vec::new();
                let c = unsafe { rerail_join_classes::item::records(j.p, &place, &mut stages) }.ok_or_else(|| format!("job {}: no records", j.job))?;
                // SAFETY: as above; its record is its table's.
                let s = unsafe { &*j.stage };
                let n = unsafe { *j.totals.add(s.out_slot as usize) } as usize;
                let width = c.descs.iter().zip(&c.counter).filter_map(|(d, w)| w.map(|w| w + counter_width(d.s))).max().unwrap_or(0);
                out.push(RunOut {
                    shape,
                    rule,
                    stratum,
                    class,
                    rows: unsafe { rows(j.o, s.cap_out as usize, n, &c.slots, j.a) },
                    slots: c.slots.to_vec(),
                    totals: c.io.iter().filter(|io| io.0 != io.1).map(|&(_, o)| (o, unsafe { *j.totals.add(o) })).collect(),
                    counters: (0..width).map(|w| unsafe { *j.counters.add(w) }).collect(),
                });
                continue;
            }
            let ch = chains.next().ok_or_else(|| format!("{}: a run's label with no chain left", l.rule))?;
            // Its label counts a witness's probes' records too.
            let n = ch.records.iter().map(|r| 1 + r.witness.len()).sum::<usize>();
            if l.records != 0 && n != l.records {
                return Err(format!("{}: {n} stage records, its label's {}", l.rule, l.records));
            }
            let last = ch.records.last().ok_or_else(|| format!("{}: a chain of no records", l.rule))?;
            let s = ch.stage(ch.records.len() - 1);
            let slots: Vec<usize> = (0..crate::chain::width(s)).collect();
            // SAFETY: the chain's records' words, where the lab placed them.
            let n = unsafe { *last.totals.add(s.out_slot as usize) } as usize;
            let width = (0..ch.records.len()).map(|k| ch.stage(k)).filter(|s| s.counter != u32::MAX).map(|s| s.counter as usize + counter_width(s)).max().unwrap_or(0);
            out.push(RunOut {
                shape,
                rule,
                stratum,
                class,
                rows: unsafe { rows(last.o, s.cap_out as usize, n, &slots, last.a) },
                slots,
                // A map's record names no table of its own (its rows its input's, bound in place).
                totals: (0..ch.records.len()).filter(|&k| crate::chain::item_kind(&ch.records[k]) != "map").map(|k| ch.stage(k)).filter(|s| s.in_slot != s.out_slot).map(|s| (s.out_slot as usize, unsafe { *last.totals.add(s.out_slot as usize) })).collect(),
                counters: (0..width).map(|w| unsafe { *last.counters.add(w) }).collect(),
            });
        }
        Ok(out)
    }
}

/// Run `s` by its stages held to run `c` by its class job: its rows on the class's slots, as a multiset (each table's
/// rows in the order its maker wrote them), its stages' rows out, its counters. The first difference.
pub fn differ(s: &RunOut, c: &RunOut) -> Option<String> {
    let at: Vec<usize> = c.slots.iter().filter_map(|k| s.slots.iter().position(|x| x == k)).collect();
    if at.len() != c.slots.len() {
        return Some(format!("the class's slots {:?} past the stages' {}", c.slots, s.slots.len()));
    }
    let mut a: Vec<Vec<Val>> = s.rows.iter().map(|r| at.iter().map(|&i| r[i].clone()).collect()).collect();
    let mut b = c.rows.clone();
    a.sort_unstable();
    b.sort_unstable();
    if a != b {
        let only = |x: &[Vec<Val>], y: &[Vec<Val>]| x.iter().find(|r| y.binary_search(r).is_err()).cloned();
        return Some(format!("rows: {} by stages, {} by class; one only the stages' {:?}, one only the class's {:?}", a.len(), b.len(), only(&a, &b), only(&b, &a)));
    }
    if s.totals != c.totals {
        return Some(format!("stages' rows out {:?}, the class's {:?}", s.totals, c.totals));
    }
    if s.counters != c.counters {
        return Some(format!("counters {:?}, the class's {:?}", s.counters, c.counters));
    }
    None
}

/// A launch's runs, its pairing key: each run's rule, stratum and work (its inputs' rows: a stratum runs in many
/// launches, each over its batch's inputs), in order.
fn runs_of(w: &Wave) -> Vec<(String, u64, u64)> {
    w.labels.iter().map(|l| (key(&l.rule), l.stratum, l.work)).collect()
}

/// A launch replayed on the program's engine (the CPU device's Rust), held to its capture's after-image, and its runs'
/// outputs.
fn replayed(w: &Wave) -> Result<(Vec<RunOut>, String), String> {
    let mut l = w.load_on(Engine::Program).map_err(|e| format!("{}: {e}", w.name()))?;
    l.run_on(Engine::Program).map_err(|e| format!("{}: {e}", w.name()))?;
    let diffs = l.compare(!w.exact_on(Engine::Program)).map_err(|e| format!("{}: {e}", w.name()))?;
    let differing = crate::Replay { ran: Default::default(), diffs }.differing();
    Ok((l.outputs()?, differing))
}

/// One line a launch: `a`'s and `b`'s (two captures of it) each replayed and held to its after-image, then their runs
/// held to each other (`differ`): their rows, rows out and counters. The launches of `a` paired with `b`'s by their
/// runs (`runs_of`); a launch of either with no pair is listed as such; last, the shapes held by their class jobs.
/// Whether all were the same.
pub fn same(a: &[Wave], b: &[Wave]) -> (bool, Vec<String>) {
    let mut lines = Vec::new();
    let mut ok = true;
    let mut taken = vec![false; b.len()];
    let mut shapes = std::collections::BTreeMap::<String, (usize, usize)>::new();
    for wa in a {
        let Some(x) = (0..b.len()).find(|&x| !taken[x] && runs_of(&b[x]) == runs_of(wa)) else {
            lines.push(format!("{:<16} unpaired: no launch of the other capture runs its {} runs", wa.name(), wa.labels.len()));
            continue;
        };
        taken[x] = true;
        let wb = &b[x];
        let line = match (replayed(wa), replayed(wb)) {
            (Ok((oa, da)), Ok((ob, db))) => {
                let mut why = Vec::new();
                if !da.is_empty() {
                    why.push(format!("{} against its after-image: {da}", wa.name()));
                }
                if !db.is_empty() {
                    why.push(format!("{} against its after-image: {db}", wb.name()));
                }
                let classed = ob.iter().filter(|r| r.class).count() + oa.iter().filter(|r| r.class).count();
                for (x, y) in oa.iter().zip(&ob) {
                    // Stages' against a class job's, whichever capture holds which.
                    let d = if x.class && !y.class { differ(y, x) } else { differ(x, y) };
                    if let Some(d) = d {
                        why.push(format!("rule {} (stratum {:016x}): {d}", x.rule, x.stratum));
                    }
                }
                for r in oa.iter().chain(&ob).filter(|r| r.class) {
                    let e = shapes.entry(r.shape.clone()).or_default();
                    e.0 += 1;
                    e.1 += r.rows.len();
                }
                if why.is_empty() {
                    format!("{:<16} {:<16} same   {} runs, {classed} by class jobs, {} rows", wa.name(), wb.name(), oa.len(), oa.iter().map(|r| r.rows.len()).sum::<usize>())
                } else {
                    ok = false;
                    format!("{:<16} {:<16} DIFFERS {}", wa.name(), wb.name(), why.join("; "))
                }
            }
            (Err(e), _) | (_, Err(e)) => {
                ok = false;
                format!("{:<16} FAILED {e}", wa.name())
            }
        };
        lines.push(line);
    }
    let held: Vec<String> = shapes.iter().map(|(s, (n, rows))| format!("{s} ({n} runs, {rows} rows)")).collect();
    lines.push(format!("{} shapes held by their class jobs: {}", held.len(), held.join(" ")));
    (ok, lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(class: bool, slots: Vec<usize>, rows: Vec<Vec<i64>>, counters: Vec<u32>) -> RunOut {
        RunOut { shape: "s".into(), rule: "r".into(), stratum: 0, class, slots, rows: rows.into_iter().map(|r| r.into_iter().map(Val::N).collect()).collect(), totals: vec![(1, 2)], counters }
    }

    /// A stage chain's rows, held on the class's slots, are the class's in any order; a counter that differs is named.
    #[test]
    fn a_runs_rows_are_held_on_the_classs_slots_in_any_order() {
        let stages = run(false, vec![0, 1, 2], vec![vec![1, 9, 10], vec![2, 8, 20]], vec![3, 1]);
        let class = run(true, vec![2, 0], vec![vec![20, 2], vec![10, 1]], vec![3, 1]);
        assert_eq!(differ(&stages, &class), None);
        let other = run(true, vec![2, 0], vec![vec![20, 2], vec![10, 3]], vec![3, 1]);
        assert!(differ(&stages, &other).is_some_and(|d| d.starts_with("rows")));
        let counted = run(true, vec![2, 0], vec![vec![20, 2], vec![10, 1]], vec![3, 2]);
        assert!(differ(&stages, &counted).is_some_and(|d| d.starts_with("counters")));
    }

    /// A made text's value read by its bytes in its arena; another value as it is.
    #[test]
    fn a_made_texts_value_is_its_bytes() {
        // An arena: its claimed bytes, its room, two header words, then "abcdef".
        let mut a = vec![6u32, 64, 0, 0];
        a.extend([u32::from_le_bytes(*b"abcd"), u32::from_le_bytes(*b"ef\0\0")]);
        a.resize(20, 0);
        let v = (0x8000_0000_0000_0000u64 | (2u64 << 24) | 3) as i64;
        // SAFETY: a plain arena of 64 bytes past its header.
        assert_eq!(unsafe { val(a.as_ptr(), v) }, Val::Text(b"cde".to_vec()));
        assert_eq!(unsafe { val(a.as_ptr(), -1) }, Val::N(-1));
        assert_eq!(unsafe { val(a.as_ptr(), 7) }, Val::N(7));
    }
}
