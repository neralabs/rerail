//! A run's class from its stages' records: each record's part set up from its fields (`Desc`, the program's `Stage`
//! less what no part reads), and the chain of parts run where a class of them is built. What the executor and the lab
//! both call: the executor instead of the program's stages, the lab to hold it to the program's rows.

use crate::parts::{Emit, EmitSetup, Join, Probe, ProbeSetup, STEPS_MOST, Scan, ScanSetup, TextLen, TextLenSetup, Val};
use crate::parts::Anti;
use crate::text::{SubText, SubTextSetup, TextIs, TextIsSetup};
use rerail_blocks::relation::Relation;

/// The slots a class's chunks hold (`Chunk`'s columns): a run whose stages reach a slot past them has no class.
pub const SLOTS: usize = 9;

/// The program's stage modes the parts are of (`join_program::Stage::mode`).
const JOIN: u32 = 0;
const ANTI: u32 = 2;
const STRCMP: u32 = 6;
const TEXTOP: u32 = 7;
const ROWTEXT: u32 = 10;
/// A key's kind: a slot's value (else a constant's).
const KEY_SLOT: u32 = 1;
/// A bind's kind: the probed relation's column.
const BIND_RIGHT: u32 = 2;
const NONE: u32 = u32::MAX;

/// A stage record's fields a part reads, and the relation it reads where it lies, with its index's number there.
/// Made from a stage record of either the program's or the device's type (`desc!`: the two are one layout).
pub struct Desc<'a> {
    pub mode: u32,
    /// Its relation, its rows read whole where they lie (no view, axis, chain, dead rows or range of it); `None` for
    /// a stage of no relation, or one read otherwise (no class has it).
    pub rel: Option<&'a Relation>,
    pub index: usize,
    pub nkeys: u32,
    pub key_kind: [u32; 8],
    pub key_slot: [u32; 8],
    pub key_rcol: [u32; 8],
    pub key_const: [i64; 8],
    pub nbinds: u32,
    pub bind_kind: [u32; 16],
    pub bind_slot: [u32; 16],
    pub bind_idx: [u32; 16],
    pub ntests: u32,
    pub nops: u32,
    pub npassed: u32,
    pub last: u32,
    pub agg: [u32; 2],
}

/// A `Desc` of stage record `$s` (the program's `Stage` or the device's), its relation `$rel` and index `$index`.
#[macro_export]
macro_rules! desc {
    ($s:expr, $rel:expr, $index:expr) => {{
        let s = $s;
        $crate::class::Desc {
            mode: s.mode,
            rel: $rel,
            index: $index as usize,
            nkeys: s.nkeys,
            key_kind: s.key_kind,
            key_slot: s.key_slot,
            key_rcol: s.key_rcol,
            key_const: s.key_const,
            nbinds: s.nbinds,
            bind_kind: s.bind_kind,
            bind_slot: s.bind_slot,
            bind_idx: s.bind_idx,
            ntests: s.ntests,
            nops: s.nops,
            npassed: s.npassed,
            last: s.last,
            agg: s.agg,
        }
    }};
}

/// A part set up.
pub enum Part<'a> {
    Scan(ScanSetup<'a>),
    TextLen(TextLenSetup),
    Probe(ProbeSetup<'a, SLOTS>),
    Anti(ProbeSetup<'a, SLOTS>),
    SubText(SubTextSetup),
    TextIs(TextIsSetup),
}

impl Part<'_> {
    pub fn name(&self) -> &'static str {
        match self {
            Part::Scan(_) => "Scan",
            Part::TextLen(_) => "TextLen",
            Part::Probe(_) => "Probe",
            Part::Anti(_) => "Anti",
            Part::SubText(_) => "SubText",
            Part::TextIs(_) => "TextIs",
        }
    }

    /// The atoms it found no run holding (its stage's program then runs the stratum on the host).
    fn unheld(&self) -> u64 {
        match self {
            Part::TextLen(s) => s.unheld.get(),
            Part::SubText(s) => s.unheld.get(),
            Part::TextIs(s) => s.unheld.get(),
            _ => 0,
        }
    }
}

fn slot(x: u32) -> Result<usize, String> {
    if (x as usize) < SLOTS { Ok(x as usize) } else { Err(format!("slot {x} past a class's {SLOTS}")) }
}

fn key(d: &Desc, k: usize) -> Result<Val, String> {
    Ok(if d.key_kind[k] == KEY_SLOT { Val::Slot(slot(d.key_slot[k])?) } else { Val::Const(d.key_const[k]) })
}

/// Its binds of its relation's columns, each `(column, slot)`; an error for a bind of another kind.
fn rel_binds(d: &Desc) -> Result<Vec<(usize, usize)>, String> {
    (0..d.nbinds.min(16) as usize)
        .map(|b| if d.bind_kind[b] == BIND_RIGHT { Ok((d.bind_idx[b] as usize, slot(d.bind_slot[b])?)) } else { Err(format!("a bind of kind {}", d.bind_kind[b])) })
        .collect()
}

/// The slots stages `..upto` bind, in order.
fn bound(d: &[Desc], upto: usize) -> Vec<usize> {
    let mut b = std::collections::BTreeSet::new();
    for s in &d[..upto] {
        b.extend(s.bind_slot[..s.nbinds.min(16) as usize].iter().map(|&x| x as usize));
        if matches!(s.mode, STRCMP | ROWTEXT) {
            b.insert(s.bind_slot[0] as usize);
        }
    }
    b.into_iter().filter(|&x| x < SLOTS).collect()
}

/// A part as its stage's record sets it up, before its relation's columns are read (`parts` builds it): what the
/// executor checks a run's stages by while the indexes they probe are still to be built.
enum Spec {
    Scan(Vec<(usize, usize)>),
    TextLen { from: usize, to: usize },
    Probe { keys: Vec<(Val, usize)>, binds: Vec<(usize, usize)>, carry: Vec<usize> },
    Anti { keys: Vec<(Val, usize)> },
    SubText { f: u32, from: usize, n0: Val, n1: Val, to: usize },
    TextIs { src: usize, range: usize, y: Val, op: u32, keep: bool },
}

impl Spec {
    fn name(&self) -> &'static str {
        match self {
            Spec::Scan(_) => "Scan",
            Spec::TextLen { .. } => "TextLen",
            Spec::Probe { .. } => "Probe",
            Spec::Anti { .. } => "Anti",
            Spec::SubText { .. } => "SubText",
            Spec::TextIs { .. } => "TextIs",
        }
    }
}

/// The parts' specs of a run's stages `d`, its rows the slots `out`: an error naming the first stage no part is of. A
/// made text (`SubText`) is a range of its atom, read only by the text test after it: a run that reads it otherwise
/// (or keeps it) has no class.
fn specs(d: &[Desc], out: &[usize]) -> Result<Vec<Spec>, String> {
    let mut specs: Vec<Spec> = Vec::with_capacity(d.len());
    for (k, s) in d.iter().enumerate() {
        let at = |e: String| format!("stage {k} (mode {}): {e}", s.mode);
        let plain = s.ntests == 0 && s.nops == 0 && s.npassed == 0 && s.last == NONE;
        let p = match s.mode {
            JOIN | ANTI if !plain => return Err(at("tests, operations or passed counts".into())),
            JOIN | ANTI if s.rel.is_none() => return Err(at("no relation read where it lies".into())),
            JOIN if k == 0 && s.nkeys == 0 => Spec::Scan(rel_binds(s).map_err(at)?),
            JOIN | ANTI if s.nkeys == 0 || k == 0 => return Err(at("a probe of no keys, or first".into())),
            JOIN | ANTI => {
                let keys = (0..s.nkeys.min(8) as usize).map(|i| Ok((key(s, i)?, s.key_rcol[i] as usize))).collect::<Result<Vec<_>, String>>().map_err(at)?;
                let n = s.rel.map_or(0, |r| r.indexes.as_slice().len());
                if s.index >= n {
                    return Err(at(format!("index {} of a relation of {n}", s.index)));
                }
                if s.mode == JOIN { Spec::Probe { keys, binds: rel_binds(s).map_err(at)?, carry: bound(d, k) } } else { Spec::Anti { keys } }
            }
            // `strlen` of a symbol (`strcmp_value`'s `agg[0] == 1`, X a symbol).
            STRCMP if s.agg[0] == 1 && s.agg[1] & 15 == 0 && s.key_kind[0] == KEY_SLOT => Spec::TextLen { from: slot(s.key_slot[0]).map_err(at)?, to: slot(s.bind_slot[0]).map_err(at)? },
            // A substring of a symbol (`row_text`'s op 4, `text_range`'s f 3, 4 or 7), its value read only by the test
            // after it: neither found among the atoms nor kept where none is (bits 10, 11).
            ROWTEXT if s.agg[0] & 15 == 4 && matches!((s.agg[0] >> 16) & 255, 3 | 4 | 7) && s.agg[1] & 15 == 0 && s.key_kind[0] == KEY_SLOT && s.agg[0] & (3 << 10) == 0 => {
                let to = slot(s.bind_slot[0]).map_err(at)?;
                let read_next = d.get(k + 1).is_some_and(|n| n.mode == TEXTOP && n.agg[1] & 15 == 3 && n.key_kind[0] == KEY_SLOT && n.key_slot[0] as usize == to);
                let read_later = d[(k + 2).min(d.len())..].iter().any(|n| (0..n.nkeys.min(8) as usize).any(|q| n.key_kind[q] == KEY_SLOT && n.key_slot[q] as usize == to));
                if !read_next || read_later || out.contains(&to) {
                    return Err(at("a made text read otherwise than by the text test after it".into()));
                }
                Spec::SubText { f: (s.agg[0] >> 16) & 255, from: slot(s.key_slot[0]).map_err(at)?, n0: key(s, 5).map_err(at)?, n1: key(s, 6).map_err(at)?, to }
            }
            // A made text tested against a symbol (`textop_pass`: one pattern, no set of them).
            TEXTOP if s.agg[0] & 32 == 0 && s.agg[1] & 15 == 3 && (s.agg[1] >> 4) & 15 == 0 => match specs.last() {
                Some(&Spec::SubText { from, to, .. }) => Spec::TextIs { src: from, range: to, y: key(s, 2).map_err(at)?, op: (s.agg[0] >> 1) & 3, keep: s.agg[0] & 1 != 0 },
                _ => return Err(at("a text test of no made text before it".into())),
            },
            _ => return Err(at(format!("no part of it (agg {:?})", s.agg))),
        };
        specs.push(p);
    }
    for &o in out {
        slot(o as u32)?;
    }
    Ok(specs)
}

/// The parts' names of a run's stages `d` (its rows the slots `out`) where a class of them is built: what the
/// executor checks a run by before its relations' indexes are built. An error names why there is none.
pub fn fits(d: &[Desc], out: &[usize]) -> Result<Vec<&'static str>, String> {
    let names: Vec<&'static str> = specs(d, out)?.iter().map(Spec::name).collect();
    if !built(&names) {
        return Err(format!("no class of the parts {names:?}"));
    }
    Ok(names)
}

/// The parts of a run's stages `d`, its texts read through the atoms' directory `atoms`, its rows the slots `out`
/// (`specs`), each probe's relation's columns read.
pub fn parts<'a>(d: &[Desc<'a>], atoms: *const u8, out: &[usize]) -> Result<Vec<Part<'a>>, String> {
    let specs = specs(d, out)?;
    Ok(specs
        .into_iter()
        .zip(d)
        .map(|(p, s)| {
            let rel = || s.rel.expect("its relation");
            match p {
                Spec::Scan(cols) => Part::Scan(ScanSetup { rel: rel(), cols }),
                Spec::TextLen { from, to } => Part::TextLen(TextLenSetup { atoms, from, to, unheld: Default::default() }),
                Spec::Probe { keys, binds, carry } => Part::Probe(ProbeSetup::new(rel(), s.index, keys, binds).carrying(carry)),
                Spec::Anti { keys } => Part::Anti(ProbeSetup::new(rel(), s.index, keys, Vec::new())),
                Spec::SubText { f, from, n0, n1, to } => Part::SubText(SubTextSetup { atoms, f, from, n0, n1, to, unheld: Default::default() }),
                Spec::TextIs { src, range, y, op, keep } => Part::TextIs(TextIsSetup { atoms, src, range, y, op, keep, unheld: Default::default() }),
            }
        })
        .collect())
}

/// What a class's run made: its rows (a column a slot of its `out`), each stage's rows out (as the program's stage
/// counts them), and the atoms no run held (a text read the program leaves to the host).
pub struct Made {
    pub cols: Vec<Vec<i64>>,
    pub counts: Vec<u64>,
    pub unheld: u64,
}

impl Made {
    /// Its rows, row by row.
    pub fn rows(&self) -> Vec<i64> {
        (0..self.cols.first().map_or(0, Vec::len)).flat_map(|r| self.cols.iter().map(move |c| c[r])).collect()
    }
}

/// The parts' names, as `rerail_join_shapes::parts` names them.
pub fn names(parts: &[Part]) -> Vec<&'static str> {
    parts.iter().map(Part::name).collect()
}

/// Whether a class of the parts `names` is built.
pub fn built(names: &[&str]) -> bool {
    matches!(
        names,
        ["Scan", "TextLen", "Probe", "Probe", "Anti", "Probe"] | ["Scan", "TextLen", "Probe", "Probe", "Anti", "Probe", "Anti", "SubText", "TextIs"]
    )
}

/// The class of `parts`, run: its rows' slots `out`. The classes built are the shapes' that have one (each `Join<..>`
/// a type of its own); other parts are an error naming them.
pub fn run(parts: &[Part], out: &[usize]) -> Result<Made, String> {
    use Part as P;
    let mut cols = Vec::new();
    let emit = EmitSetup { slots: out.to_vec(), out: core::cell::RefCell::new(&mut cols) };
    let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
    match parts {
        // s-3b1dfa1126dc106e's first six stages (the lab's oracle of them).
        [P::Scan(a), P::TextLen(b), P::Probe(c), P::Probe(d), P::Anti(e), P::Probe(f)] => {
            Join::<(Scan, TextLen, Probe, Probe, Anti, Probe, Emit)>::run_counted::<SLOTS>(&counts, a, b, c, d, e, f, &emit)
        }
        // s-3b1dfa1126dc106e (`public_candidate`): its substring of a name tested against a symbol after its joins.
        [P::Scan(a), P::TextLen(b), P::Probe(c), P::Probe(d), P::Anti(e), P::Probe(f), P::Anti(g), P::SubText(h), P::TextIs(i)] => {
            Join::<(Scan, TextLen, Probe, Probe, Anti, Probe, Anti, SubText, TextIs, Emit)>::run_counted::<SLOTS>(&counts, a, b, c, d, e, f, g, h, i, &emit)
        }
        _ => return Err(format!("no class of the parts {:?}", names(parts))),
    }
    drop(emit);
    Ok(Made { cols, counts: counts[..parts.len()].iter().map(core::cell::Cell::get).collect(), unheld: parts.iter().map(Part::unheld).sum() })
}
