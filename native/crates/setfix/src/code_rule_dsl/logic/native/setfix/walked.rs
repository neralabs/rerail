//! `RERAIL_CLASS_DUMP=<dir>`: every join that walks with classes on (`class_site::Mode::On` or `Check`), written as
//! one JSON line at its component's close (`<dir>/walked-<pid>.jsonl`), with what the join lab needs to give it a
//! class mechanically (`join-lab walked`): the rule as the step profile names it (`shape_key`: `work.tsv`'s join, so
//! its CPU there weighs it), its steps' shapes and tail, why it walked and how often, the step its chain refused at,
//! its class plan or wanted chain of parts (a chain of parts it has but no generated class of feeds `join-lab
//! gen-classes --walked`), and its planning and execution feedback: per step the planner's estimate against the rows
//! that entered and left it, the walk's CPU there and its lookups. A record's totals are its own (`Walked`), kept
//! beside the join's counts, which the planner takes as it replans.

use super::{JoinRule, LOOKUPS};
use std::sync::Mutex;

/// What a walked join's runs came to, since its component opened (`JoinRule::walked`).
#[derive(Default)]
pub(super) struct Walked {
    /// Each reason it walked, and its runs for it.
    why: Vec<(&'static str, u64)>,
    /// Its walks: per step the rows in and out, then the CPU (ns) per step, the head's last and then outside's.
    runs: u64,
    rows: Vec<[u64; 2]>,
    ns: Vec<u64>,
}

std::thread_local! {
    /// A test's dump directory (`with_dump`), over `RERAIL_CLASS_DUMP`'s.
    static OVER: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// `RERAIL_CLASS_DUMP`'s directory, read once.
fn env_dir() -> Option<&'static std::path::Path> {
    static DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| std::env::var_os("RERAIL_CLASS_DUMP").map(Into::into)).as_deref()
}

/// The dump's directory: a test's (`with_dump`), else `RERAIL_CLASS_DUMP`'s.
fn dir() -> Option<std::path::PathBuf> {
    OVER.with(|o| o.borrow().clone()).or_else(|| env_dir().map(Into::into))
}

/// Whether walked joins are dumped.
pub(super) fn on() -> bool {
    env_dir().is_some() || OVER.with(|o| o.borrow().is_some())
}

/// Runs `f` dumping walked joins into `dir` on this thread (a test's).
#[cfg(test)]
pub(super) fn with_dump<R>(dir: &std::path::Path, f: impl FnOnce() -> R) -> R {
    OVER.with(|o| *o.borrow_mut() = Some(dir.to_owned()));
    let r = f();
    OVER.with(|o| *o.borrow_mut() = None);
    r
}

/// Join `j` walked, classes on, for `why`: its record begun, the reason counted.
pub(super) fn why(j: &JoinRule, why: &'static str) {
    let mut g = j.walked.lock().unwrap_or_else(|e| e.into_inner());
    let w = g.get_or_insert_with(Default::default);
    match w.why.iter_mut().find(|(r, _)| *r == why) {
        Some((_, n)) => *n += 1,
        None => w.why.push((why, 1)),
    }
}

/// A walk of `j` ended: its rows in and out of each step, where `j` has a record (it walked with classes on).
pub(super) fn rows(j: &JoinRule, counts: impl Iterator<Item = [u64; 2]>) {
    let mut g = j.walked.lock().unwrap_or_else(|e| e.into_inner());
    let Some(w) = g.as_mut() else { return };
    w.runs += 1;
    for (k, c) in counts.enumerate() {
        if w.rows.len() <= k {
            w.rows.resize(k + 1, [0; 2]);
        }
        w.rows[k][0] += c[0];
        w.rows[k][1] += c[1];
    }
}

/// A walk of `j`'s CPU (ns) by place (`StepClock::end`'s: each step's, the head's, outside's).
pub(super) fn cpu(j: &JoinRule, ns: impl Iterator<Item = u64>) {
    let mut g = j.walked.lock().unwrap_or_else(|e| e.into_inner());
    let Some(w) = g.as_mut() else { return };
    for (k, x) in ns.enumerate() {
        if w.ns.len() <= k {
            w.ns.resize(k + 1, 0);
        }
        w.ns[k] += x;
    }
}

/// The record of join `j` (`probe`: `delta at k`, `whole` or `driver`), of component `component`, making `head`;
/// `None` where it never walked with classes on. Its record is taken: a component's close writes it once.
pub(super) fn record(j: &JoinRule, component: &str, head: &str, probe: &str) -> Option<serde_json::Value> {
    use serde_json::json;
    let w = j.walked.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    let rule = super::shape_key(j);
    let named: Vec<&str> = rule.split(" , ").collect();
    let n = j.steps.len();
    let plan = j.class.get().and_then(|p| p.as_ref().ok()).map(|p| p.parts());
    let (chain, chain_refused) = match super::class_site::wanted_parts(j) {
        Ok(c) => (Some(c), None),
        Err(e) => (None, Some(e)),
    };
    let steps: Vec<serde_json::Value> = (0..n)
        .map(|k| {
            let lookups: Vec<u64> = j.step_lookups.get(k).map_or_else(Vec::new, |l| l.iter().map(super::Count::get).collect());
            json!({
                "named": named.get(k).copied().unwrap_or("?"),
                "shape": super::shape_token(&j.steps[k]),
                "est": j.est.get(k).copied(),
                "rows_in": w.rows.get(k).map_or(0, |r| r[0]),
                "rows_out": w.rows.get(k).map_or(0, |r| r[1]),
                "ns": w.ns.get(k).copied().unwrap_or(0),
                "lookups": lookups,
            })
        })
        .collect();
    debug_assert!(LOOKUPS > 0);
    Some(json!({
        "v": 1,
        "component": component,
        "head": head,
        "probe": probe,
        "rule": rule,
        "tail": super::tail(j),
        "nslots": j.nslots,
        "why": w.why.iter().map(|&(r, k)| json!({"reason": r, "runs": k})).collect::<Vec<_>>(),
        "refused_step": super::class_site::refused_at(j),
        "plan": plan,
        "chain": chain,
        "chain_refused": chain_refused,
        "generated": chain.as_ref().is_some_and(|c| rerail_join_classes::class::generated(c)),
        "runs_any": chain.as_ref().is_some_and(|c| rerail_join_classes::class::built(c)),
        "runs": w.runs,
        "walk_ns": w.ns.iter().sum::<u64>(),
        "head_ns": w.ns.get(n).copied().unwrap_or(0),
        "outside_ns": w.ns.get(n + 1).copied().unwrap_or(0),
        "steps": steps,
    }))
}

/// Writes `records` as lines of `<dir>/walked-<pid>.jsonl`, appended (a file kept open for each directory).
pub(super) fn write(records: Vec<serde_json::Value>) {
    use std::io::Write;
    static FILES: Mutex<Vec<(std::path::PathBuf, std::fs::File)>> = Mutex::new(Vec::new());
    let Some(dir) = dir() else { return };
    if records.is_empty() {
        return;
    }
    let mut g = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let at = match g.iter().position(|(d, _)| *d == dir) {
        Some(i) => i,
        None => {
            let path = dir.join(format!("walked-{}.jsonl", std::process::id()));
            match std::fs::create_dir_all(&dir).and_then(|()| std::fs::OpenOptions::new().create(true).append(true).open(&path)) {
                Ok(f) => {
                    g.push((dir.clone(), f));
                    g.len() - 1
                }
                Err(e) => {
                    eprintln!("class dump: {}: {e}", path.display());
                    return;
                }
            }
        }
    };
    let mut out = String::new();
    for r in records {
        out.push_str(&r.to_string());
        out.push('\n');
    }
    if let Err(e) = g[at].1.write_all(out.as_bytes()) {
        eprintln!("class dump: {e}");
    }
}
