//! The classes on a capture (the design's §4): a run's chain of parts (`rerail_join_classes::class`) set up from its
//! stage records (`chain`), run over the relations where the launch left them, and held to the rows the program wrote.
//! The executor sets them up from its own stage records the same way (`rerail_join_classes::desc!`).

use crate::chain::Chain;
use rerail_blocks::relation::Relation;
use rerail_join_classes::class::{self, Desc, Made};
use rerail_ukl_rust::join_program::{Record, Stage};

fn stage(r: &Record) -> &Stage {
    // SAFETY: a record's stage, in the launch's buffers, which its `Loaded` holds.
    unsafe { &*r.stage }
}

/// The relation a record reads where its rows lie whole (`rel_get`'s): none for a view's, an axis's, a chain's, or
/// one read with dead rows or a range.
fn rel(r: &Record) -> Option<&Relation> {
    let s = stage(r);
    if r.r.is_null() || s.r_view != 0 || s.v_has != 0 || s.v_parent != 0 {
        return None;
    }
    // SAFETY: its descriptor, at `r_at` in its block, which the launch's memory holds.
    let rel = unsafe { &*(r.r.add(s.r_at as usize) as *const Relation) };
    (!rel.continues() && s.r_dead == 0 && s.r_from == 0 && s.r_len == 0).then_some(rel)
}

/// The chain's first `upto` records' descriptions.
fn descs(chain: &Chain, upto: usize) -> Vec<Desc<'_>> {
    chain.records[..upto]
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let s = stage(r);
            // A view's stage, or a row text's that reads nodes' texts through its node view (`v_dir`).
            // A witness reads its first atom and its probes through the program's readers, a relation or a view alike.
            let witness = s.mode == 11;
            let by_consts = k == 0 && rerail_join_classes::class::first_by_consts(s.mode, s.nkeys, &s.key_kind);
            let view = (witness || by_consts || s.r_view != 0 || s.v_has != 0 || (matches!(s.mode, 6 | 7 | 10) && !s.v_dir.is_null())).then_some(rerail_join_classes::view::BoundStage { stage: s, r: r.r, rf: r.rf });
            let mut d = rerail_join_classes::desc!(s, rel(r), s.r_index, rerail_join_classes::class::Form::Stage, view);
            // SAFETY: a probe's record, in the launch's buffers, which its `Loaded` holds.
            d.auto = r.auto;
            d.cache_id = r.kept.map(|k| k.1);
            d.witness = r.witness.iter().map(|&(b, w, wf)| rerail_join_classes::view::BoundStage { stage: unsafe { &*b }, r: w, rf: wf }).collect();
            d
        })
        .collect()
}

/// The launch's atoms' directory, as its first stage that reads symbols' texts binds it (another job binds none).
fn atoms(chain: &Chain) -> *const u8 {
    chain.records.iter().find(|r| matches!(stage(r).mode, 6 | 7 | 10)).map_or(chain.records[0].d, |r| r.d)
}

/// The launch's rolling cache, as its row texts' jobs bind it: null where none of the chain's does.
fn cache(chain: &Chain) -> *const u8 {
    chain.records.iter().find_map(|r| r.kept.map(|k| k.0)).unwrap_or(core::ptr::null())
}

/// The parts of a chain's first `upto` records, by name; the first record no part is of, named.
pub fn parts(chain: &Chain, upto: usize, slots: &[usize]) -> Result<Vec<&'static str>, String> {
    let d = descs(chain, upto);
    class::parts(&d, atoms(chain), cache(chain), slots).map(|p| class::names(&p))
}

/// The class of a chain's first `upto` records, run: its rows' `slots`, room made for as many as the program
/// guessed its last of them makes (its table's rows, `cap_out`).
///
/// `distinct`: its rows made distinct as it writes them, into a table of the rows guessed as the device's consumer
/// gives it (`setfix::device::run_classes`); the table returned beside them, which their first rows lie in.
pub fn run(chain: &Chain, upto: usize, slots: &[usize], distinct: bool) -> Result<(Made, Vec<i64>), String> {
    let d = descs(chain, upto);
    let parts = class::parts(&d, atoms(chain), cache(chain), slots)?;
    let guess = chain.records[..upto.min(chain.records.len())].last().map_or(1, |r| stage(r).cap_out as usize);
    if !distinct {
        return Ok((class::run(&parts, slots, guess)?, Vec::new()));
    }
    let cap = guess.max(1);
    // Written before read: its rows' room, never zeroed (the consumer's table, as a fresh buffer is).
    let mut table: Vec<i64> = Vec::with_capacity(slots.len().max(1) * cap);
    // SAFETY: `table`'s buffer holds `slots.len() * cap` values, written only by the class; it is returned beside
    // the rows, its buffer unmoved (a `Vec`'s heap).
    let out = unsafe { rerail_join_classes::parts::Out::into(slots.len(), table.as_mut_ptr(), cap) }.distinct(guess);
    Ok((class::run_into(&parts, slots, out)?, table))
}
