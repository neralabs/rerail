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
//! the phases that walk the rows another walked.

use super::check::{Broken, PhaseRow};
use crate::contract::Work;
use std::io::Write;

/// The trace's columns.
pub const HEADER: &str = "case\tprogram\tkeyed\tsize\tedit\tstage\tatoms\tedited\td_out\ttouched\tread\tprobes\twritten\twalked\tphase\tlaunches\titems\tphase_walked\tlaw\twhat";

/// The trace's file, where the mode is on.
fn file() -> Option<std::path::PathBuf> {
    std::env::var_os("RERAIL_LADDER_TRACE").map(Into::into)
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
    let Some(path) = file() else { return };
    let fresh = std::fs::metadata(&path).map_or(true, |m| m.len() == 0);
    let mut text = String::new();
    if fresh {
        text.push_str(HEADER);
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

/// One edit's stages at one size (`N` or `2N`): each stage's work and phases, under the edit's measure in its parts.
pub fn edit(case: Case<'_>, size: &str, edit: usize, measure: (u64, u64, u64), stages: &[(&Work, u64, &[PhaseRow])]) {
    if !on() {
        return;
    }
    let (label, program) = (field(case.label), field(&case.program.to_string()));
    let (atoms, keyed) = (case.program.atoms(), u8::from(case.program.keyed()));
    let mut lines = Vec::new();
    for (s, (w, walked, phases)) in stages.iter().enumerate() {
        let head = format!("{label}\t{program}\t{keyed}\t{size}\t{edit}\t{s}\t{atoms}\t{}\t{}\t{}\t{}\t{}\t{}\t{walked}", measure.0, measure.1, measure.2, w.rows_read, w.probes, w.rows_written);
        for p in phases.iter() {
            lines.push(format!("{head}\t{}\t{}\t{}\t{}\t\t", field(&p.0), p.1, p.2, p.3));
        }
    }
    append(&lines);
}

/// A broken case: its law and what broke.
pub fn broken(label: &str, program: &super::spec::Program, b: &Broken) {
    if !on() {
        return;
    }
    let none = "\t".repeat(15);
    append(&[format!("{}\t{}\t{}{none}\t{}\t{}", field(label), field(&program.to_string()), u8::from(program.keyed()), b.id, field(&b.what))]);
}
