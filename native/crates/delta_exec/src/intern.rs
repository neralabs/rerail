//! `intern` on the host (decision 0736, B5; *0736: Operations* §10): its signature, its twin registered as its
//! reference, and the call that runs it over a changed document. Its layout and its twin are
//! `rerail_delta_twins::intern`.

use crate::dir::{BlockId, Directory};
use crate::files::{BlobId, BlobRows, Placed};
use crate::op::{Across, Found, Independence, Inside, Output, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use crate::sym::Atoms;
use rerail_blocks::atoms::{count_in, name_in};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table, set_word};
use rerail_delta_twins::Params;
use rerail_delta_twins::intern::{self as twin, InternP};

/// *0736: Operations* §10's shape: the symbols block's head (one item, AD-003 A4: its header written by the operation
/// that fills it, the nodes' count among it), a hash build (shape 18: an item a node, each name probed in the atoms'
/// hash table, found ids written in place; its count the head's), then a scan for new ids (shape 10: in node order,
/// after the hash phase).
static INTERN_PHASE: [Phase; 2] = [
    Phase { name: "hash", found: Found::Indirect, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::InPlace, bounds: &[] },
    Phase { name: "scan", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Ordered, output: Output::ByScan, bounds: &[] },
];

/// The UKL version's shape (`ukl/intern.uglykl`): the head one lane; the hash phase a lane a node; the scan one
/// threadgroup, its items in rounds of the group's threads, in order.
pub(crate) static INTERN_UKL: [Phase; 2] = [
    Phase { unit: Unit::Lane, ..INTERN_PHASE[0] },
    Phase { inside: Inside::GroupMemory, ..INTERN_PHASE[1] },
];

/// `intern`: read the document's source and tape (their blocks, which may be one) · rw the atoms · rw the document's
/// symbols block · read the language's table (`intern::write_language`) · read the names the answer gives it.
pub static INTERN: Signature = Signature::of(
    &crate::op::interfaces::INTERN,
    ParamsLayout::of::<InternP>(),
    &INTERN_PHASE,
    Independence::Not("one writer of the atoms"),
    intern_facts,
);

/// The written slots' facts by meaning: the atoms' strings by id (by their bytes), and the document's nodes' symbols.
pub fn intern_facts(_: &Table<'_>, slot: usize, bytes: &[u8], sealed: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::ATOMS => (1..1 + count_in(bytes)).map(|id| {
            let mut r = vec![i64::from(id)];
            r.extend(name_in(bytes, id).unwrap_or("").bytes().map(i64::from));
            r
        }).collect(),
        _ => {
            // The symbols block as its scan sealed it (its nodes', 8 bytes each).
            let bytes = &bytes[..BODY_AT + sealed.expect("intern's scan seals its symbols block")];
            let (p, m) = twin::doc_syms(bytes);
            let mut rows = vec![vec![-1, i64::from(p), i64::from(m)]];
            rows.extend((0..twin::count(bytes)).map(|n| vec![n as i64, i64::from(twin::text(bytes, n)), i64::from(twin::value(bytes, n))]));
            rows
        }
    }
}

/// The module's operations declared, each from its UKL interface, and their twins registered as references: the
/// runner's registry (`Runner::new`), the one place they are registered.
static LANGUAGE_PHASE: [Phase; 1] = [Phase { name: "write", found: Found::Fixed, unit: Unit::Lane, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByIndex, bounds: &[] }];

/// `language` (AD-003 B9): write control (the language's table, `twin::write_language`), once a directory.
pub static LANGUAGE: Signature = Signature::of(&crate::op::interfaces::LANGUAGE, ParamsLayout::of::<twin::LanguageP>(), &LANGUAGE_PHASE, Independence::Along("one table"), table_facts);

/// The language table's facts: its words, a row each.
pub fn table_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    (BODY_AT..bytes.len() / 4 * 4).step_by(4).map(|at| vec![i64::from(rerail_blocks::gens::word::<u32>(bytes, at))]).collect()
}

/// `intern_made`'s shape (R13: `intern` over the texts a run's functions made): the hash phase a lane an entry past
/// those done, each text probed in the atoms' hash table, found ids written in place; then the scan, one item, in the
/// room's order.
static MADE_PHASE: [Phase; 2] = [
    Phase { name: "hash", found: Found::Indirect, unit: Unit::Lane, inside: Inside::Nothing, across: Across::Nothing, output: Output::InPlace, bounds: &[] },
    Phase { name: "scan", found: Found::Fixed, unit: Unit::Lane, inside: Inside::Nothing, across: Across::Ordered, output: Output::InPlace, bounds: &[] },
];

/// `intern_made`: rw a wave's value room · read its texts · rw the atoms.
pub static INTERN_MADE: Signature = Signature::of(
    &crate::op::interfaces::INTERN_MADE,
    ParamsLayout::of::<rerail_delta_twins::NoParams>(),
    &MADE_PHASE,
    Independence::Not("one writer of the atoms"),
    made_facts,
);

/// `intern_made`'s written slots by meaning: the room's header and each entry (its value, text place and length), and
/// the atoms' strings by id (`intern_facts`').
pub fn made_facts(t: &Table<'_>, slot: usize, bytes: &[u8], sealed: Option<usize>) -> Vec<Vec<i64>> {
    use rerail_delta_twins::wave as w;
    if slot == twin::MADE_ATOMS {
        return intern_facts(t, twin::ATOMS, bytes, sealed);
    }
    w::vals_facts(bytes)
}

pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let made = reg.declare(&INTERN_MADE)?;
    reg.register_reference(Version::twin(made, "intern_made twin", twin::INTERN_MADE, &MADE_PHASE))?;
    let intern = reg.declare(&INTERN)?;
    reg.register_reference(Version::twin(intern, "intern twin", twin::INTERN, &INTERN_PHASE))?;
    let language = reg.declare(&LANGUAGE)?;
    reg.register_reference(Version::twin(language, "language twin", twin::LANGUAGE, &LANGUAGE_PHASE))?;
    Ok(())
}

/// Interns the document whose source and tape lie at `src` and `tape`, answered at `path` as
/// `module`: its symbols block (node → symbol), made here where the directory keeps what lasts, written by `intern`
/// (which adds its new names to `atoms`), frozen and housed as a blob.
#[allow(clippy::too_many_arguments)]
pub fn intern(ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, atoms: Atoms, src: Placed, tape: Placed, path: &str, module: &str) -> Result<BlobId, String> {
    intern_at(ops, dir, blobs, atoms, src, tape, path, module, Tiling::WHOLE)
}

/// `intern` with its hash phase's items run in tiles of `tiling` (its scan is one item, in node order).
#[allow(clippy::too_many_arguments)]
pub fn intern_at(ops: &Runner, dir: &mut Directory, blobs: &mut BlobRows, atoms: Atoms, src: Placed, tape: Placed, path: &str, module: &str, tiling: Tiling) -> Result<BlobId, String> {
    let (id, slots, p, _) = launch(ops, dir, atoms, src, tape, path, module)?;
    let ran = ops.run(dir, &INTERN, &slots, &p, tiling);
    dir.release(slots[twin::NAMES]);
    let made = (|| {
        ran?;
        // Its blob is housed by its bytes (`house` reads them: a host point, which waits for the batch writing them,
        // AD-002). So the batch is done first, and with it the scan's seal (its meter, read back with the batch): the
        // block is frozen at that length, and housed at it.
        dir.flush_for("house", &[id])?;
        dir.freeze(id)?;
        let len = dir.sealed_len(id).ok_or("intern's symbols block: its operation said no length")?;
        // New when its row names this block (a symbols block of the same bytes before it keeps its row): house's word.
        let (s, new) = blobs.house_added(ops, dir, &[Placed { block: id, at: BODY_AT, len }])?[0];
        Ok::<_, String>((s, new))
    })();
    match made {
        Ok((s, new)) => {
            if !new {
                dir.release(id);
            }
            Ok(s)
        }
        Err(e) => {
            dir.release(id);
            Err(e)
        }
    }
}

/// `intern`'s launch over the document at `src` and `tape`: its symbols block made (kept where the directory keeps
/// what lasts: a pure answer, kept by key, D4, while the store's atoms keep their ids), written whole by the
/// operation (AD-003 A4); the names the answer gives it, the host's own input; its slots, its params and the symbols
/// block's body bytes reserved. The caller lets the names block go once the launch is made.
pub(crate) fn launch(ops: &Runner, dir: &mut Directory, atoms: Atoms, src: Placed, tape: Placed, path: &str, module: &str) -> Result<(BlockId, [BlockId; 6], [u8; InternP::SIZE], usize), String> {
    let lang = language(ops, dir)?;
    // Reserved from the length the host holds (AD-003 A4: the host reserves, the operation writes): the tape's bounds
    // its nodes (each takes a byte of its codes at least), 8 bytes a node past the two symbols. The scan seals the body
    // it used (`twin::syms_bytes` of the tape's node count), and the freeze keeps that.
    let body = twin::NODES_AT - BODY_AT + 8 * tape.len;
    // The names block (`twin::NAMES`): the path's and the module's lengths, then their bytes.
    let names = ops.input(dir, kind::CONTROL, 8 + path.len() + module.len(), |b| {
        set_word::<u32>(b, twin::GIVEN_PATH_LEN_AT, path.len() as u32);
        set_word::<u32>(b, twin::GIVEN_MODULE_LEN_AT, module.len() as u32);
        b[twin::GIVEN_AT..twin::GIVEN_AT + path.len()].copy_from_slice(path.as_bytes());
        b[twin::GIVEN_AT + path.len()..twin::GIVEN_AT + path.len() + module.len()].copy_from_slice(module.as_bytes());
    })?;
    let id = match dir.make_placed(dir.lasting(), kind::FACTS, body, 0) {
        Ok(id) => id,
        Err(e) => {
            dir.release(names);
            return Err(e);
        }
    };
    let mut p = [0u8; InternP::SIZE];
    InternP { src_at: src.at as u64, src_len: src.len as u64, tape_at: tape.at as u64, tape_len: tape.len as u64 }.write(&mut p);
    Ok((id, [src.block, tape.block, atoms.0, id, lang, names], p, body))
}

/// The `.rerail` language's table for `intern`'s kernels: made once a directory by the `language` operation (AD-003
/// B9: as any frozen block, A4, by the operation that fills it), frozen.
pub(crate) fn language(ops: &Runner, dir: &mut Directory) -> Result<BlockId, String> {
    if let Some(id) = dir.language {
        return Ok(id);
    }
    let id = dir.make(kind::CONTROL, twin::language_bytes());
    let mut p = [0u8; twin::LanguageP::SIZE];
    twin::LanguageP { pad: 0 }.write(&mut p);
    if let Err(e) = ops.run(dir, &LANGUAGE, &[id], &p, Tiling::WHOLE) {
        dir.release(id);
        return Err(e);
    }
    dir.freeze(id)?;
    dir.language = Some(id);
    Ok(id)
}

#[cfg(test)]
#[path = "intern_tests.rs"]
mod tests;
