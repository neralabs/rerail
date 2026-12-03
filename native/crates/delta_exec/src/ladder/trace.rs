//! The ladder's trace mode: where the work goes, for every case a run checks, so that every place an edit's work
//! outgrows its measure is found in one sweep, not one failure at a time.
//!
//! `RERAIL_LADDER_TRACE=FILE` makes every C8 run (`check::doubling`, `check::strata_laws`) append to `FILE`, at N and
//! at 2N, one row for each edit, stage and operation phase: the edit's measure in its parts (rows edited, δout, rows
//! touched: `check::measure_parts`), the stage's work (rows read, probes, rows written, rows walked) and the phase's
//! (launches, items, rows walked), with whether the program is keyed (C8 compares N and 2N only then); and each broken
//! case one row (its law and what broke). The rows are tab-separated, headed by `HEADER`. `ladder::tests::trace_sweep`
//! runs every rung and the named programs under it, and `scripts/check/ladder_trace.py FILE` ranks what it found: the
//! edits past C8's k, each phase's rows walked against the measure, the phases whose work grows with the state, and
//! the phases that walk the rows another walked. Each edit's turns, in the order run (`dir::TurnWork`: the operation and
//! phase, its launch's params words, its items and rows walked), go to `FILE.turns`, headed by `TURNS_HEADER`: where
//! an edit's work goes, launch by launch.

use super::check::{Broken, PhaseRow};
use crate::contract::Work;
use crate::dir::TurnWork;
use std::cell::RefCell;
use std::io::Write;

/// The trace's columns.
pub const HEADER: &str = "case\tprogram\tkeyed\tsize\tedit\tstage\tatoms\tedited\td_out\ttouched\tread\tprobes\twritten\twalked\tlsm\tphase\tlaunches\titems\tphase_walked\tlaw\twhat\tchange";

/// The turns' columns.
pub const TURNS_HEADER: &str = "case\tprogram\tsize\tedit\tseq\top\tphase\tp\topen\tmode\tgroup\titems\twalked";

/// The trace's file, where the mode is on.
fn file() -> Option<std::path::PathBuf> {
    std::env::var_os("RERAIL_LADDER_TRACE").map(Into::into)
}

/// The turns' file, beside the trace's.
fn turns_file() -> Option<std::path::PathBuf> {
    file().map(|f| {
        let mut s = f.into_os_string();
        s.push(".turns");
        s.into()
    })
}

std::thread_local! {
    /// A run's turns, by the chain's step (`step`).
    static TURNS: RefCell<Vec<Vec<TurnWork>>> = const { RefCell::new(Vec::new()) };
}

/// A run's turn log started (where the mode is on): its steps' turns kept from here.
pub fn start() {
    if on() {
        crate::dir::log_turns(true);
        TURNS.with(|t| t.borrow_mut().clear());
    }
}

/// The turns since the last `step` (or `start`) kept as the chain's step `k`'s.
pub fn step(k: usize) {
    if on() {
        keep(k, crate::dir::take_turns());
    }
}

/// `turns` kept as the chain's step `k`'s.
pub fn keep(k: usize, turns: Vec<TurnWork>) {
    if !on() {
        return;
    }
    TURNS.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() <= k {
            t.resize(k + 1, Vec::new());
        }
        t[k] = turns;
    });
}

/// The turn log turned off.
pub fn stop() {
    crate::dir::log_turns(false);
}

/// Whether the trace mode is on.
pub fn on() -> bool {
    file().is_some()
}

/// One field: no tabs or line ends.
fn field(s: &str) -> String {
    s.replace(['\t', '\n'], " ").trim().to_string()
}

/// `lines` appended to the trace in one write (a sweep's threads append whole cases), the header first in a new file.
fn append(lines: &[String]) {
    append_to(file(), HEADER, lines);
}

fn append_to(path: Option<std::path::PathBuf>, header: &str, lines: &[String]) {
    let Some(path) = path else { return };
    let fresh = std::fs::metadata(&path).map_or(true, |m| m.len() == 0);
    let mut text = String::new();
    if fresh {
        text.push_str(header);
        text.push('\n');
    }
    for l in lines {
        text.push_str(l);
        text.push('\n');
    }
    let written = std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut f| f.write_all(text.as_bytes()));
    if let Err(e) = written {
        panic!("the ladder's trace {}: {e}", path.display());
    }
}

/// A traced case: its label (`R5 seed 7`, a named program's) and its program.
#[derive(Clone, Copy)]
pub struct Case<'a> {
    pub label: &'a str,
    pub program: &'a super::spec::Program,
}

/// An edit's rows, as the trace shows them: each input row it adds (`+`) or removes (`-`), `e(1, 2)+`.
pub fn change(step: &[Vec<(Vec<i64>, i32)>]) -> String {
    let mut out = Vec::new();
    for (p, rows) in step.iter().enumerate() {
        for (row, d) in rows {
            let cols: Vec<String> = row.iter().map(i64::to_string).collect();
            out.push(format!("{}({}){}", super::INPUTS[p].0, cols.join(", "), if *d > 0 { "+" } else { "-" }));
        }
    }
    out.join(" ")
}

/// One edit's stages at one size (`N` or `2N`): each stage's work and phases, under the edit's measure in its parts,
/// with its rows (`change`).
pub fn edit(case: Case<'_>, size: &str, edit: usize, change: &str, measure: (u64, u64, u64), stages: &[(&Work, u64, &[PhaseRow], u64)]) {
    if !on() {
        return;
    }
    let (label, program, change) = (field(case.label), field(&case.program.to_string()), field(change));
    let (atoms, keyed) = (case.program.atoms(), u8::from(case.program.keyed()));
    let mut lines = Vec::new();
    for (s, (w, walked, phases, lsm)) in stages.iter().enumerate() {
        let head = format!("{label}\t{program}\t{keyed}\t{size}\t{edit}\t{s}\t{atoms}\t{}\t{}\t{}\t{}\t{}\t{}\t{walked}\t{lsm}", measure.0, measure.1, measure.2, w.rows_read, w.probes, w.rows_written);
        for p in phases.iter() {
            lines.push(format!("{head}\t{}\t{}\t{}\t{}\t\t\t{change}", field(&p.0), p.1, p.2, p.3));
        }
    }
    append(&lines);
    let turns = TURNS.with(|t| t.borrow().get(edit).cloned().unwrap_or_default());
    let rows: Vec<String> = turns
        .iter()
        .enumerate()
        .map(|(i, w)| format!("{label}\t{program}\t{size}\t{edit}\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", w.op, w.phase, w.params[0], w.params[1], w.params[2], w.params[3], w.items, w.walked))
        .collect();
    append_to(turns_file(), TURNS_HEADER, &rows);
}

/// A broken case: its law and what broke.
pub fn broken(label: &str, program: &super::spec::Program, b: &Broken) {
    if !on() {
        return;
    }
    let none = "\t".repeat(16);
    append(&[format!("{}\t{}\t{}{none}\t{}\t{}\t", field(label), field(&program.to_string()), u8::from(program.keyed()), b.id, field(&b.what))]);
}
