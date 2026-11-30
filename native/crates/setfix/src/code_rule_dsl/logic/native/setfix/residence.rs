//! The choices of a join's plan that name its shape, made once for both sites (the "Drop-in Join Classes" design's
//! shape catalogue): how the join program's stage reads an atom's input relation (`residence`: the device's
//! `resident` reads it so, and setfix's class names the atom's part by it, a view read through its reader a `View*`
//! part at both sites), and where a rule's tail is one witness per binding (`witness_at`).

use super::{InRel, JoinRule, Key, Src, Step};
use crate::code_rule_dsl::facts::rows::InBlock;
use crate::code_rule_dsl::facts::vtab::{DeviceView, HasWalk};
use rerail_ukl_rust::join_program::rec::{MAX_KEYS, MAX_TESTS, WITNESS_PROBES};

/// Where a stage reads an atom's relation, and what it found there.
pub enum Residence {
    /// A `has` axis probed by its columns, walked off the tape (decision 0353 step 5).
    Walked(HasWalk),
    /// Rows in a block, where they lie (decision 0325 step 3): the block, its columns.
    Placed(InBlock, usize),
    /// A view filtered by constants, read in place whole (decision 0353 step 4).
    Filtered(DeviceView),
    /// A view filtered by constants of a source in a block, read there whole (decision 0353 step 6).
    FilteredInBlock(InBlock),
    /// A whole view the device reads in place (decision 0353 step 4d).
    Whole(DeviceView),
    /// No rows.
    Empty,
    /// None of these: the stratum runs on the CPU (decision 0353 step 6, nothing uploaded).
    Refused,
}

impl Residence {
    /// Whether a stage reads it through its view's reader (a `View*` part's; an axis's walk is one).
    pub fn through_view(&self) -> bool {
        matches!(self, Residence::Walked(_) | Residence::Filtered(_) | Residence::Whole(_))
    }
}

/// A column `c` of `rel` at its owner's place: a whole view's at its source's (`None` where it reads none of them,
/// a `SELECT 1`'s).
pub fn owner_col(rel: &InRel, c: usize) -> Option<usize> {
    match &rel.view {
        Some(v) if v.whole() && rel.ndead == 0 => v.column_read(c),
        _ => Some(c),
    }
}

/// Rows of `rel` in a block, read where they lie: a whole view's source's (made whole where its rows are made on
/// lookup, decision 0431 §8), else the relation's own; the block and its columns.
pub fn placed(rel: &InRel) -> Option<(InBlock, usize)> {
    match &rel.view {
        Some(view) if view.whole() && rel.ndead == 0 => view.src.in_block_whole().filter(|b| b.rows as usize == rel.len() || view.src.made_on_lookup()).map(|b| (b, view.src.columns().len())),
        _ => rel.in_block().map(|b| (b, rel.k)),
    }
}

/// Whether `placed` answers a block, nothing made (`Source::whole_in_block`): a source made on lookup answers from
/// what it is; any other's `placed` makes nothing.
fn placed_known(rel: &InRel) -> bool {
    match &rel.view {
        Some(view) if view.whole() && rel.ndead == 0 && view.src.made_on_lookup() => view.src.whole_in_block(),
        _ => placed(rel).is_some(),
    }
}

/// Whether a stage reads `rel` through its view's reader (`residence(..).through_view()`), asked without making a row
/// (a shape named before any read: setfix's class plan): `residence`'s choices in its order, a block's asked by
/// `placed_known`.
pub fn through_view(rel: &InRel, cols: &[usize], keyed: bool) -> bool {
    let walked = rel.ndead == 0 && matches!(cols.iter().map(|&c| owner_col(rel, c)).collect::<Vec<_>>()[..], [Some(0)] | [Some(1)] | [Some(0), Some(1)] | [Some(1), Some(0)]);
    if rel.view.as_ref().filter(|_| walked).and_then(|v| v.src.has_walk()).is_some() {
        return true;
    }
    if placed_known(rel) {
        return false;
    }
    let filtered = rel.view.as_ref().filter(|v| keyed && rel.ndead == 0 && !v.whole() && !v.eqs().is_empty() && v.arity() == rel.k && cols.len() + v.eqs().len() <= MAX_KEYS);
    // A filtered view read in place; one in a block, or neither, is read otherwise (a filtered view is not whole).
    if filtered.is_some() {
        return filtered.is_some_and(|v| v.src.device_view().is_some());
    }
    let n = rel.len() - rel.ndead;
    matches!(&rel.view, Some(v) if v.whole() && rel.ndead == 0 && v.src.device_view().is_some_and(|d| d.rows == n))
}

/// How a stage reads `rel`, probed by its columns `cols`, as a stage of mode `keyed` (one that checks keys: a join,
/// semi-, anti-join, aggregate or witness) reads it. In this order: an axis walked, rows in a block, a filtered view
/// in place, a filtered view's source in a block, a whole view in place, no rows, else refused.
pub fn residence(rel: &InRel, cols: &[usize], keyed: bool) -> Residence {
    let walked = rel.ndead == 0 && matches!(cols.iter().map(|&c| owner_col(rel, c)).collect::<Vec<_>>()[..], [Some(0)] | [Some(1)] | [Some(0), Some(1)] | [Some(1), Some(0)]);
    if let Some(w) = rel.view.as_ref().filter(|_| walked).and_then(|v| v.src.has_walk()) {
        return Residence::Walked(w);
    }
    if let Some((b, n)) = placed(rel) {
        return Residence::Placed(b, n);
    }
    let filtered = rel.view.as_ref().filter(|v| keyed && rel.ndead == 0 && !v.whole() && !v.eqs().is_empty() && v.arity() == rel.k && cols.len() + v.eqs().len() <= MAX_KEYS);
    if let Some(view) = filtered {
        if let Some(d) = view.src.device_view() {
            return Residence::Filtered(d);
        }
        if let Some(b) = view.src.in_block().filter(|b| b.rows as usize == view.src.len()) {
            return Residence::FilteredInBlock(b);
        }
    }
    let n = rel.len() - rel.ndead;
    match &rel.view {
        Some(v) if v.whole() && rel.ndead == 0 && let Some(d) = v.src.device_view().filter(|d| d.rows == n) => Residence::Whole(d),
        _ if n == 0 => Residence::Empty,
        _ => Residence::Refused,
    }
}

/// Whether a stage can read `rel` by `keys` keys: not an atom read by keys over a relation made on lookup whose rows
/// are not all made (a kind-set axis or containment is made whole by the batch's solve, and read so: decision 0277).
/// A walked axis (`has`, `inside`, `nearest`, containment) probed by either key or both is read off the tape
/// (decision 0353 step 5, `residence`): nothing is made. Asked first: `complete_rows` chooses the batch's solve.
pub fn readable(rel: &InRel, keys: usize) -> Result<(), String> {
    match &rel.view {
        Some(v) if (1..=2).contains(&keys) && rel.ndead == 0 && v.src.has_walk().is_some() => Ok(()),
        Some(v) if keys > 0 && v.src.made_on_lookup() && !v.src.complete_rows() => Err("an atom read by keys over a relation made on lookup".into()),
        // A source whose scan reads more than the rows it gives (`Source::scan_cost`: a text test before its batch is
        // made whole tests every string, every document made, where a lookup tests the keys alone).
        Some(v) if keys > 0 && v.src.scan_cost() > 1.0 => Err("an atom read by keys over a relation whose scan makes more than its rows".into()),
        _ => Ok(()),
    }
}

/// Whether `j`'s steps from `i` take the witness form (decision 0277), where every slot the head reads is bound before
/// `i` (`tail`): an atom over an input relation that binds slots, then at most `WITNESS_PROBES` atoms (or negated
/// atoms) over input relations, none with a fused program (`JoinRule::program_fusion`), each of at most `MAX_KEYS`
/// keys and `MAX_TESTS` tests, each readable by its keys. Each binding needs one row of them, not all. (The device
/// takes it also only where no atom is keyed by a text it makes: its text stages' own choice.)
pub fn witness_at(j: &JoinRule, i: usize) -> bool {
    if i < super::tail(j) {
        return false;
    }
    let Step::Atom { src: Src::In(rel, _), neg: false, keys, binds, tests } = &j.steps[i] else { return false };
    let rest = &j.steps[i + 1..];
    if binds.is_empty() || j.program_fusion(i).is_some() || rest.len() > WITNESS_PROBES || keys.len() > MAX_KEYS || tests.len() > MAX_TESTS || readable(j.bound(rel), keys.len()).is_err() {
        return false;
    }
    // A probe's slot key bound before `i`, or by the first atom (read as its candidate's column).
    let known = |s: usize| j.steps[..i].iter().any(|st| binds_slot(st, s)) || binds.iter().any(|&(_, x)| x == s);
    rest.iter().enumerate().all(|(m, st)| {
        matches!(st, Step::Atom { src: Src::In(r, _), keys: bk, tests: bt, .. }
            if j.program_fusion(i + 1 + m).is_none() && bk.len() <= MAX_KEYS && bt.len() <= MAX_TESTS && readable(j.bound(r), bk.len()).is_ok()
                && bk.iter().all(|&(_, k)| !matches!(k, Key::Slot(s) if !known(s))))
    })
}

/// Whether `step` binds slot `x`.
pub fn binds_slot(step: &Step, x: usize) -> bool {
    match step {
        Step::Atom { binds, neg: false, .. } => binds.iter().any(|&(_, s)| s == x),
        Step::Scalar { out, bind, .. } | Step::StrJoin { out, bind, .. } => *bind && *out == x,
        Step::Cat { out, bind, .. } | Step::Func { out, bind, .. } | Step::DocOf { out, bind, .. } => *bind && *out == x,
        Step::Let { a, .. } => *a == x,
        Step::Split { a, b, .. } => *a == Some(x) || *b == Some(x),
        _ => false,
    }
}
