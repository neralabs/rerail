//! The classes on a capture (the design's §4): a run's chain of parts (`rerail_join_classes`) set up from its stage
//! records (`chain`), run over the relations where the launch left them, and held to the rows the program wrote.

use crate::chain::Chain;
use rerail_blocks::relation::Relation;
use rerail_join_classes::parts::{EmitSetup, ScanSetup, TextLenSetup};
use rerail_join_classes::{Anti, Emit, Join, Probe, ProbeSetup, Scan, TextLen, Val};
use rerail_ukl_rust::join_program::{Record, Stage};

/// The class's slots (`Chunk`'s columns): the most a shape's stages bind.
pub const SLOTS: usize = 9;

fn stage(r: &Record) -> &Stage {
    // SAFETY: a record's stage, in the launch's buffers, which its `Loaded` holds.
    unsafe { &*r.stage }
}

/// The relation a record reads, where its block holds its descriptor (`rel_get`'s).
fn rel(r: &Record) -> Result<&Relation, String> {
    let s = stage(r);
    if r.r.is_null() || s.r_view != 0 || s.v_has != 0 {
        return Err(format!("job {}: no relation (a view's)", r.job));
    }
    // SAFETY: its descriptor, at `r_at` in its block, which the launch's memory holds.
    let rel = unsafe { &*(r.r.add(s.r_at as usize) as *const Relation) };
    if rel.continues() || s.r_dead != 0 || s.r_from != 0 || s.r_len != 0 {
        return Err(format!("job {}: a relation of a chain, dead rows or a range (no part reads them yet)", r.job));
    }
    Ok(rel)
}

/// A record's binds of its relation's columns, each `(column, slot)`; an error for a bind of another kind.
fn rel_binds(r: &Record) -> Result<Vec<(usize, usize)>, String> {
    let s = stage(r);
    (0..s.nbinds.min(16) as usize)
        .map(|b| if s.bind_kind[b] == 2 { Ok((s.bind_idx[b] as usize, s.bind_slot[b] as usize)) } else { Err(format!("job {}: bind {b} of kind {} (no part makes it yet)", r.job, s.bind_kind[b])) })
        .collect()
}

/// A scan's setup: a scan's record (no keys) whose binds are its relation's columns.
pub fn scan_of(r: &Record) -> Result<ScanSetup<'_>, String> {
    let s = stage(r);
    if s.nkeys != 0 || s.ntests != 0 || s.nops != 0 {
        return Err(format!("job {}: a scan with keys, tests or ops", r.job));
    }
    Ok(ScanSetup { rel: rel(r)?, cols: rel_binds(r)? })
}

/// A `names` stage's setup: a symbol's characters (`strcmp_value`'s `agg[0] == 1` of a symbol, `agg[1] & 15 == 0`).
pub fn text_len_of(r: &Record) -> Result<TextLenSetup, String> {
    let s = stage(r);
    if s.mode != 6 || s.agg[0] != 1 || s.agg[1] & 15 != 0 || s.key_kind[0] != 1 {
        return Err(format!("job {}: a names stage of another operation (agg {:?})", r.job, s.agg));
    }
    Ok(TextLenSetup { atoms: r.d, from: s.key_slot[0] as usize, to: s.bind_slot[0] as usize, unheld: Default::default() })
}

/// A probe's setup: a join's or an anti-join's record by a hashed index, with no tests, ops or screen it needs.
pub fn probe_of(r: &Record) -> Result<ProbeSetup<'_, SLOTS>, String> {
    let s = stage(r);
    if s.ntests != 0 || s.nops != 0 || s.last != u32::MAX || s.v_parent != 0 {
        return Err(format!("job {}: a probe with tests, ops or a parent's walk", r.job));
    }
    let keys = (0..s.nkeys.min(8) as usize).map(|i| (if s.key_kind[i] == 1 { Val::Slot(s.key_slot[i] as usize) } else { Val::Const(s.key_const[i]) }, s.key_rcol[i] as usize)).collect();
    let binds = if s.mode == 0 { rel_binds(r)? } else { Vec::new() };
    Ok(ProbeSetup::new(rel(r)?, s.r_index as usize, keys, binds))
}

/// What a class's run made: its rows' columns (one a slot of `slots`), and its atoms no run held.
pub struct Made {
    pub cols: Vec<Vec<i64>>,
    pub unheld: u64,
}

/// The parts of a chain's first `upto` records, by their stages' modes, where a class of them is built: the part
/// names, as `rerail_join_shapes::parts` names them.
pub fn parts(chain: &Chain, upto: usize) -> Vec<&'static str> {
    chain.records[..upto]
        .iter()
        .enumerate()
        .map(|(k, r)| match (k, stage(r).mode) {
            (0, 0) => "Scan",
            (_, 6) => "TextLen",
            (_, 0) => "Probe",
            (_, 2) => "Anti",
            _ => "?",
        })
        .collect()
}

/// The class of a chain's first `upto` records, run: its rows' `slots`. The classes built are those of the shapes
/// replayed (each `Join<..>` a type of its own); a chain of other parts is an error naming them.
pub fn run(chain: &Chain, upto: usize, slots: &[usize]) -> Result<Made, String> {
    let r = &chain.records;
    let mut cols = Vec::new();
    let emit = EmitSetup { slots: slots.to_vec(), out: core::cell::RefCell::new(&mut cols) };
    let unheld;
    match parts(chain, upto).as_slice() {
        // s-3b1dfa1126dc106e's first six stages.
        ["Scan", "TextLen", "Probe", "Probe", "Anti", "Probe"] => {
            let (scan, len) = (scan_of(&r[0])?, text_len_of(&r[1])?);
            // Each probe's matches carry the slots bound before it.
            let (p2, p3) = (probe_of(&r[2])?.carrying(chain.bound(2)), probe_of(&r[3])?.carrying(chain.bound(3)));
            let (a4, p5) = (probe_of(&r[4])?, probe_of(&r[5])?.carrying(chain.bound(5)));
            Join::<(Scan, TextLen, Probe, Probe, Anti, Probe, Emit)>::run::<SLOTS>(&scan, &len, &p2, &p3, &a4, &p5, &emit);
            unheld = len.unheld.get();
        }
        other => return Err(format!("no class of the parts {other:?}")),
    }
    drop(emit);
    Ok(Made { cols, unheld })
}

impl Made {
    /// Its rows, row by row.
    pub fn rows(&self) -> Vec<i64> {
        (0..self.cols.first().map_or(0, Vec::len)).flat_map(|r| self.cols.iter().map(move |c| c[r])).collect()
    }
}

/// A class's rows, row by row (`Made::rows`), and its atoms no run held.
pub struct Rows {
    pub rows: Vec<i64>,
    pub unheld: u64,
}
