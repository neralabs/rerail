//! A run's class: its chain of parts, run where a class of them is built (`run_site`, at its site: setfix's), and the
//! parts' names of a shape's stage records as the device's catalogue holds them (`form_names`: the generator's).

use crate::parts::{EmitSetup, STEPS_MOST, Val};
use crate::parts::{AggSetup, FilterSetup, MapSetup, Program, ProbeSetup, ScanSetup, Site, TextLenSetup};
use crate::rowprog::{Bind, Read, RowProg, Src};
use crate::text::{MadeTextSetup, SubTextSetup, TextCmpSetup, TextIsSetup, TextOpSetup, TextTestSetup};
use crate::view::{NodeTextSetup, ViewSetup, WitnessSetup};

/// The slots a class's chunks hold (`Chunk`'s columns): a run whose stages reach a slot past them has no class.
pub const SLOTS: usize = 16;

/// The device's stage modes the parts are of (its `Stage::mode`).
const JOIN: u32 = 0;
const SEMI: u32 = 1;
const ANTI: u32 = 2;
const FILTER: u32 = 3;
const AGG: u32 = 4;
const STRCMP: u32 = 6;
const TEXTOP: u32 = 7;
const ROWTEXT: u32 = 10;
const WITNESS: u32 = 11;
/// A key's kind: a slot's value (else a constant's).
const KEY_SLOT: u32 = 1;
const NONE: u32 = u32::MAX;

/// A stage record's fields its part's name reads, as the device's catalogue of shapes holds them (`form_names`).
#[derive(Clone, Copy)]
pub struct Desc {
    /// What the plan made the stage (a pass and a map have records of no mode of their own).
    pub form: Form,
    pub mode: u32,
    /// Whether it reads a view (or the `has` axis) in place.
    pub viewed: bool,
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
    pub test_a: [u32; 8],
    pub test_b: [u32; 8],
    pub nops: u32,
    pub ops: [[u32; 4]; 64],
    pub ncols: u32,
    pub col_kind: [u32; 16],
    pub col_idx: [u32; 16],
    pub col_doc: [u32; 16],
    pub nparams: u32,
    pub par_kind: [u32; 16],
    pub par_slot: [u32; 16],
    pub par_doc: [u32; 16],
    pub par_const: [i64; 16],
    pub arith: [[u32; 4]; 8],
    pub outputs: [u32; 16],
    pub npassed: u32,
    pub passed: [u32; 16],
    pub last: u32,
    pub agg: [u32; 2],
}

/// A stage as the plan made it, where its record's mode does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A stage its record's mode says.
    Stage,
    /// A step another stage covers: its rows go on as they came.
    Pass,
    /// A map of its bindings' columns (`stage_map_range`).
    Map,
}

/// Every part's name (`Part::name`): the names a chain of parts is written in.
pub const PART_NAMES: &[&str] = &[
    "Scan", "TextLen", "Probe", "Anti", "Semi", "Filter", "Map", "Pass", "Agg", "SubText", "TextIs", "ViewScan", "ViewJoin", "ViewSemi", "ViewAnti",
    "NodeText", "MadeText", "TextCmp", "TextTest", "TextOp", "Witness", "Func",
];

/// A part set up.
pub enum Part<'a, D: Site = Program> {
    Scan(ScanSetup<'a, D>),
    TextLen(TextLenSetup),
    Probe(ProbeSetup<'a, SLOTS, D>),
    Anti(ProbeSetup<'a, SLOTS, D>),
    Semi(ProbeSetup<'a, SLOTS, D>),
    Filter(FilterSetup),
    Map(MapSetup),
    Pass,
    Agg(AggSetup<'a, SLOTS, D>),
    SubText(SubTextSetup),
    TextIs(TextIsSetup),
    ViewScan(ViewSetup<'a, SLOTS, D>),
    ViewJoin(ViewSetup<'a, SLOTS, D>),
    ViewSemi(ViewSetup<'a, SLOTS, D>),
    ViewAnti(ViewSetup<'a, SLOTS, D>),
    NodeText(NodeTextSetup<'a>),
    MadeText(MadeTextSetup),
    TextCmp(TextCmpSetup),
    TextTest(TextTestSetup),
    TextOp(TextOpSetup),
    Witness(WitnessSetup<'a, D>),
    Func(crate::text::FuncSetup<'a>),
}

impl<D: Site> Part<'_, D> {
    pub fn name(&self) -> &'static str {
        match self {
            Part::Scan(_) => "Scan",
            Part::TextLen(_) => "TextLen",
            Part::Probe(_) => "Probe",
            Part::Anti(_) => "Anti",
            Part::Semi(_) => "Semi",
            Part::Filter(_) => "Filter",
            Part::Map(_) => "Map",
            Part::Pass => "Pass",
            Part::Agg(_) => "Agg",
            Part::SubText(_) => "SubText",
            Part::TextIs(_) => "TextIs",
            Part::ViewScan(_) => "ViewScan",
            Part::ViewJoin(_) => "ViewJoin",
            Part::ViewSemi(_) => "ViewSemi",
            Part::ViewAnti(_) => "ViewAnti",
            Part::NodeText(_) => "NodeText",
            Part::MadeText(_) => "MadeText",
            Part::TextCmp(_) => "TextCmp",
            Part::TextTest(_) => "TextTest",
            Part::TextOp(_) => "TextOp",
            Part::Witness(_) => "Witness",
            Part::Func(_) => "Func",
        }
    }

    /// Its lookups (a profile's), by its steps from its first: a probe's, an aggregate's, a view's; a witness's first
    /// atom's, then each probe's. None for a part that looks nothing up.
    pub fn lookups(&self) -> Vec<&crate::parts::Lookups> {
        match self {
            Part::Probe(s) | Part::Anti(s) | Part::Semi(s) => vec![&s.lookups],
            Part::Agg(s) => vec![&s.probe.lookups],
            Part::ViewScan(s) | Part::ViewJoin(s) | Part::ViewSemi(s) | Part::ViewAnti(s) => vec![&s.lookups],
            Part::Witness(s) => s.lookups.iter().collect(),
            _ => Vec::new(),
        }
    }

}

fn slot(x: u32) -> Result<usize, String> {
    if (x as usize) < SLOTS { Ok(x as usize) } else { Err(format!("slot {x} past a class's {SLOTS}")) }
}

/// Whether a run's first stage of `mode`, `nkeys` keys of kinds `key_kind`, is a join keyed by constants alone: its
/// matches its index's group of the keys, so it is named as a view's (`ViewScan`).
pub fn first_by_consts(mode: u32, nkeys: u32, key_kind: &[u32; 8]) -> bool {
    mode == JOIN && nkeys > 0 && key_kind[..nkeys.min(8) as usize].iter().all(|&k| k != KEY_SLOT)
}

/// Whether row-text stage `s` makes a text a `MadeText` part makes (`specs`'s rule).
fn made_text(s: &Desc) -> bool {
    let (op, f) = (s.agg[0] & 15, (s.agg[0] >> 16) & 255);
    let kinds_ok = |k: u32| k <= 3;
    let made = match op {
        0..=2 => kinds_ok((s.agg[1] >> 4) & 15),
        4 => matches!(f, 5 | 6 | 10 | 11) || (f == 12 && kinds_ok((s.agg[1] >> 4) & 15) && kinds_ok((s.agg[1] >> 8) & 15)),
        _ => false,
    };
    // Kept (bit 9) is the program's memo of a symbol's text in the rolling cache: the same text either way.
    made && kinds_ok(s.agg[1] & 15) && s.agg[0] & (3 << 10) == 0
}

/// Whether a text operand of kind `kind` (`txt_of`'s: a symbol, a cat of two, dotted or not, a made text) at key `k`
/// is one a part reads: a node's text (kind 4) was read through a stage's node view, which no class has (decision
/// 0724).
fn opnd(s: &Desc, kind: u32, k: usize) -> Result<(), String> {
    match kind {
        0 | 3 => key(s, k).map(drop),
        1 | 2 => key(s, k).and(key(s, k + 1)).map(drop),
        _ => Err("a node's text operand, read through a stage's node view".into()),
    }
}

fn key(d: &Desc, k: usize) -> Result<Val, String> {
    Ok(if d.key_kind[k] == KEY_SLOT { Val::Slot(slot(d.key_slot[k])?) } else { Val::Const(d.key_const[k]) })
}

/// A stage's row program (`RowProg`) from its record, its relation's columns read in its table after its keys'
/// (`keyed`, the relation's columns its keys are matched to): the further columns its table holds, and the program,
/// its columns their places in the table. An error for what no part reads: arithmetic of a node's order.
fn row_prog(d: &Desc, keyed: &[usize]) -> Result<(Vec<usize>, RowProg), String> {
    let mut cols: Vec<usize> = Vec::new();
    let mut at = |c: u32| -> usize {
        let c = c as usize;
        if let Some(i) = keyed.iter().position(|&k| k == c) {
            return i;
        }
        let i = cols.iter().position(|&x| x == c).unwrap_or_else(|| {
            cols.push(c);
            cols.len() - 1
        });
        keyed.len() + i
    };
    let mut p = RowProg::default();
    for i in 0..d.ntests.min(8) as usize {
        p.tests.push((at(d.test_a[i]), at(d.test_b[i])));
    }
    for k in 0..d.ncols.min(16) as usize {
        let src = if d.col_kind[k] == 0 { Src::Col(at(d.col_idx[k])) } else { Src::Slot(slot(d.col_idx[k])?) };
        p.cols.push(Read { src, doc: d.col_doc[k] != 0 });
    }
    for k in 0..d.nparams.min(16) as usize {
        let src = if d.par_kind[k] == 0 { Src::Const(d.par_const[k]) } else { Src::Slot(slot(d.par_slot[k])?) };
        p.pars.push(Read { src, doc: d.par_doc[k] != 0 });
    }
    p.ops = d.ops[..d.nops.min(64) as usize].to_vec();
    for o in &p.ops {
        let side_ok = |x: u32, par: bool| if par { (x & 0xffff) < d.nparams } else { x < d.ncols };
        if o[0] == 0 && !(side_ok(o[1], false) && side_ok(o[2], o[2] & 0x8000_0000 != 0)) {
            return Err(format!("an operation {o:?} past the record's columns or parameters"));
        }
    }
    let out = |b: u32| -> Result<u32, String> { d.outputs.get(b as usize).copied().ok_or_else(|| format!("an output {b} past 16")) };
    p.last = if d.last == NONE { None } else { Some(out(d.last)?) };
    for q in 0..d.npassed.min(16) as usize {
        p.passed.push(if d.passed[q] == NONE { None } else { Some(out(d.passed[q])?) });
    }
    for b in 0..d.nbinds.min(16) as usize {
        let (i, s) = (d.bind_idx[b], slot(d.bind_slot[b])?);
        let bind = match d.bind_kind[b] {
            0 => Bind::Read(*p.cols.get(i as usize).ok_or("a bind of a column past the record's")?),
            1 => Bind::Read(*p.pars.get(i as usize).ok_or("a bind of a parameter past the record's")?),
            3 => {
                let a = d.arith.get(i as usize).ok_or("a bind of arithmetic past the record's")?;
                if a[0] > 6 {
                    return Err("arithmetic of a node's order".into());
                }
                let side = |x: u32, par: bool| if par { x < d.nparams } else { x < d.ncols };
                if !(side(a[1], a[3] & 1 != 0) && side(a[2], a[3] & 2 != 0)) {
                    return Err(format!("arithmetic {a:?} past the record's columns or parameters"));
                }
                Bind::Arith(i as usize)
            }
            _ => Bind::Read(Read { src: Src::Col(at(i)), doc: false }),
        };
        p.binds.push((bind, s));
    }
    p.arith = d.arith.to_vec();
    Ok((cols, p))
}

/// A part's name as its stage's record makes it, with what a later stage's name reads of it (a made text's slot).
#[derive(Clone, Copy)]
enum Spec {
    Scan,
    TextLen,
    Probe,
    Anti,
    Semi,
    Filter,
    Map,
    Pass,
    Agg,
    SubText,
    TextIs,
    View { mode: u32, first: bool },
    NodeText,
    MadeText,
    TextCmp,
    TextTest,
    TextOp,
    Witness,
}

impl Spec {
    fn name(&self) -> &'static str {
        match self {
            Spec::Scan => "Scan",
            Spec::TextLen => "TextLen",
            Spec::Probe => "Probe",
            Spec::Anti => "Anti",
            Spec::Semi => "Semi",
            Spec::Filter => "Filter",
            Spec::Map => "Map",
            Spec::Pass => "Pass",
            Spec::Agg => "Agg",
            Spec::SubText => "SubText",
            Spec::TextIs => "TextIs",
            Spec::View { first: true, .. } => "ViewScan",
            Spec::View { mode: JOIN, .. } => "ViewJoin",
            Spec::View { mode: SEMI, .. } => "ViewSemi",
            Spec::View { .. } => "ViewAnti",
            Spec::NodeText => "NodeText",
            Spec::MadeText => "MadeText",
            Spec::TextCmp => "TextCmp",
            Spec::TextTest => "TextTest",
            Spec::TextOp => "TextOp",
            Spec::Witness => "Witness",
        }
    }
}

/// The parts of a shape's stages `d` as its catalogue's records give them (their forms, no relation read and no
/// constant's value): an error naming the first stage no part is of. A made text (`SubText`) is a range of its atom,
/// read only by the text test after it: a run that reads it otherwise has no class.
fn specs(d: &[Desc]) -> Result<Vec<Spec>, String> {
    let mut specs: Vec<Spec> = Vec::with_capacity(d.len());
    for (k, s) in d.iter().enumerate() {
        let at = |e: String| format!("stage {k} (mode {}): {e}", s.mode);
        let p = match (s.form, s.mode) {
            (Form::Pass, _) => Spec::Pass,
            (Form::Map, _) => {
                for b in 0..s.nbinds.min(16) as usize {
                    let k = s.bind_idx[b] as usize;
                    if s.bind_kind[b] == 1 {
                        if *s.par_kind.get(k).ok_or_else(|| at("a map's parameter past 16".into()))? != 0 {
                            slot(s.par_slot[k]).map_err(at)?;
                        }
                    } else {
                        slot(*s.col_idx.get(k).ok_or_else(|| at("a map's column past 16".into()))?).map_err(at)?;
                    }
                    slot(s.bind_slot[b]).map_err(at)?;
                }
                Spec::Map
            }
            // A filter's one candidate a binding: its program over the binding's slots, no relation's column read.
            (_, FILTER) => {
                let (cols, _) = row_prog(s, &[]).map_err(at)?;
                if !cols.is_empty() || s.nkeys > 0 || k == 0 {
                    return Err(at("a filter of keys, a relation's columns, or first".into()));
                }
                Spec::Filter
            }
            // An aggregate over a binding's matches by its keys (`aggregate`): its value bound, or its slot tested.
            (_, AGG) => {
                if s.nkeys == 0 || k == 0 || s.nbinds > 0 || s.agg[0] & 0xff > 3 {
                    return Err(at(format!("an aggregate of no keys, binds, first, or of kind {}", s.agg[0] & 0xff)));
                }
                let rcols = (0..s.nkeys.min(8) as usize).map(|i| key(s, i).map(|_| s.key_rcol[i] as usize)).collect::<Result<Vec<_>, String>>().map_err(at)?;
                let (_, prog) = row_prog(s, &rcols).map_err(at)?;
                if !prog.ops.is_empty() || prog.last.is_some() {
                    return Err(at("an aggregate's operations".into()));
                }
                slot(s.bind_slot[0]).map_err(at)?;
                Spec::Agg
            }
            // A view read in place: its matches its reader's (its keys, its tests), its program after.
            (_, m @ (JOIN | SEMI | ANTI)) if s.viewed => {
                let keys = (0..s.nkeys.min(8) as usize).map(|i| key(s, i)).collect::<Result<Vec<_>, String>>().map_err(at)?;
                let first = k == 0;
                if first && (m != JOIN || keys.iter().any(|v| matches!(v, Val::Slot(_)))) {
                    return Err(at("a view's scan of a slot's key, or a semi- or anti-join first".into()));
                }
                if !first && s.nkeys == 0 {
                    return Err(at("a view's probe of no keys".into()));
                }
                // Its tests are the reader's: its program reads no column for them.
                row_prog(&Desc { ntests: 0, ..*s }, &[]).map_err(at)?;
                Spec::View { mode: m, first }
            }
            // A witness (`witness_count_one`): its first atom by its keys, its probes' after it.
            (_, WITNESS) => {
                if k == 0 || s.nkeys == 0 || s.nbinds > 0 {
                    return Err(at("a witness first, of no keys, or of binds".into()));
                }
                (0..s.nkeys.min(8) as usize).try_for_each(|i| key(s, i).map(drop)).map_err(at)?;
                Spec::Witness
            }
            (_, m) => match m {
                JOIN if k == 0 && s.nkeys == 0 => {
                    row_prog(s, &[]).map_err(at)?;
                    Spec::Scan
                }
                JOIN | SEMI | ANTI if s.nkeys == 0 || k == 0 => return Err(at("a probe of no keys, or first".into())),
                JOIN | SEMI | ANTI => {
                    let rcols = (0..s.nkeys.min(8) as usize).map(|i| key(s, i).map(|_| s.key_rcol[i] as usize)).collect::<Result<Vec<_>, String>>().map_err(at)?;
                    row_prog(s, &rcols).map_err(at)?;
                    match s.mode {
                        JOIN => Spec::Probe,
                        SEMI => Spec::Semi,
                        _ => Spec::Anti,
                    }
                }
                // `strlen` of a symbol (`strcmp_value`'s `agg[0] == 1`, X a symbol).
                STRCMP if s.agg[0] == 1 && s.agg[1] & 15 == 0 && s.key_kind[0] == KEY_SLOT => {
                    slot(s.key_slot[0]).and(slot(s.bind_slot[0])).map_err(at)?;
                    Spec::TextLen
                }
                // `str_cmp` (`agg[0]` 0) or `instr` (2) of operands of a symbol, a cat of two or a made text
                // (`strcmp_value`'s; a catalogue's record, which holds no keys, any).
                STRCMP if matches!(s.agg[0], 0 | 2) && s.agg[1] & 15 <= 4 && s.agg[1] >> 4 <= 4 => {
                    if s.nkeys > 0 {
                        opnd(s, s.agg[1] & 15, 0).and(opnd(s, s.agg[1] >> 4, 2)).and(slot(s.bind_slot[0]).map(drop)).map_err(at)?;
                    }
                    Spec::TextCmp
                }
                // A substring of a symbol (`row_text`'s op 4, `text_range`'s f 3, 4 or 7), its value read only by the
                // test after it: neither found among the atoms nor kept where none is (bits 10, 11).
                ROWTEXT if s.agg[0] & 15 == 4 && matches!((s.agg[0] >> 16) & 255, 3 | 4 | 7) && s.agg[1] & 15 == 0 && s.key_kind[0] == KEY_SLOT && s.agg[0] & (3 << 10) == 0 => {
                    let to = slot(s.bind_slot[0]).map_err(at)?;
                    let read_next = d.get(k + 1).is_some_and(|n| n.mode == TEXTOP && n.agg[1] & 15 == 3 && n.key_kind[0] == KEY_SLOT && n.key_slot[0] as usize == to);
                    let read_later = d[(k + 2).min(d.len())..].iter().any(|n| (0..n.nkeys.min(8) as usize).any(|q| n.key_kind[q] == KEY_SLOT && n.key_slot[q] as usize == to));
                    if !read_next || read_later {
                        return Err(at("a made text read otherwise than by the text test after it".into()));
                    }
                    slot(s.key_slot[0]).and(key(s, 5).map(drop)).and(key(s, 6).map(drop)).map_err(at)?;
                    Spec::SubText
                }
                // A node's text whole (`rr_node_text_any`: op 4, function 10, of a node's text), neither kept, found
                // among the atoms nor kept where none is (bits 9 to 11), its value read by no later stage: a head's text.
                // A catalogue's record holds none of its keys or binds: it is named by its function alone.
                ROWTEXT if s.nkeys == 0 && s.agg[0] & 15 == 4 && (s.agg[0] >> 16) & 255 == 10 && s.agg[1] & 15 == 4 && s.agg[0] & (7 << 9) == 0 => Spec::NodeText,
                ROWTEXT if s.agg[0] & 15 == 4 && (s.agg[0] >> 16) & 255 == 10 && s.agg[1] & 15 == 4 && s.key_kind[0] == KEY_SLOT && s.agg[0] & (7 << 9) == 0 => {
                    let to = slot(s.bind_slot[0]).map_err(at)?;
                    let reads = |n: &Desc| {
                        (0..n.nkeys.min(8) as usize).any(|q| n.key_kind[q] == KEY_SLOT && n.key_slot[q] as usize == to)
                            || (0..n.ncols.min(16) as usize).any(|q| n.col_kind[q] != 0 && n.col_idx[q] as usize == to)
                            || (0..n.nparams.min(16) as usize).any(|q| n.par_kind[q] != 0 && n.par_slot[q] as usize == to)
                    };
                    if d[k + 1..].iter().any(reads) {
                        return Err(at("a node's text read by a later stage".into()));
                    }
                    slot(s.key_slot[0]).map_err(at)?;
                    Spec::NodeText
                }
                // A made text (`row_text`'s): a cat (op 0, dotted; op 1, `str_concat`), X whole (op 4, function 10),
                // a number's digits (functions 5 and 11), X between two texts (function 12) of operands of a symbol, a
                // cat of two or a made text; neither kept, found among the atoms nor kept where none is (bits 9 to
                // 11), its value read only as a later made text's operand or in the head.
                ROWTEXT if made_text(s) => {
                    if s.nkeys == 0 {
                        Spec::MadeText
                    } else {
                        let to = slot(s.bind_slot[0]).map_err(at)?;
                        opnd(s, s.agg[1] & 15, 0).map_err(at)?;
                        match (s.agg[0] & 15, (s.agg[0] >> 16) & 255) {
                            (0 | 1, _) => opnd(s, (s.agg[1] >> 4) & 15, 2),
                            // A replacement by a stage's automaton, which no class reads (decision 0724).
                            (2, _) => Err("a replacement by a stage's automaton".into()),
                            (_, 10) => Ok(()),
                            // `sql_replace`'s pattern and replacement are symbols (`txt_of`'s kind 0, keys 2 and 4).
                            (_, 6) => key(s, 2).and(key(s, 4)).map(drop),
                            (_, 12) => opnd(s, (s.agg[1] >> 4) & 15, 2).and(opnd(s, (s.agg[1] >> 8) & 15, 4)),
                            (_, f) => key(s, 5).map(drop).and(if f == 11 { key(s, 6).map(drop) } else { Ok(()) }),
                        }
                        .map_err(at)?;
                        // Read later only as a made text's operand: X (key 0) or Y (key 2) of an arena text's kind.
                        let as_operand = |n: &Desc, q: usize| {
                            (n.mode == ROWTEXT && made_text(n) && ((q == 0 && n.agg[1] & 15 == 3) || (q == 2 && n.agg[0] & 15 <= 1 && (n.agg[1] >> 4) & 15 == 3)))
                                || (n.mode == TEXTOP && q == 0 && n.agg[0] & 32 == 0 && n.agg[1] & 15 == 3 && (n.agg[1] >> 4) & 15 == 0)
                                || (n.mode == STRCMP && matches!(n.agg[0], 0 | 2) && ((q == 0 && n.agg[1] & 15 == 3) || (q == 2 && n.agg[1] >> 4 == 3)))
                                || (n.mode == ROWTEXT && n.agg[0] & 15 == 3 && q == 0 && n.agg[1] & 15 == 3)
                                || (n.mode == TEXTOP && q == 2 && n.agg[1] & 15 != 3 && n.agg[1] >> 4 == 3)
                        };
                        let misread = d[k + 1..].iter().any(|n| {
                            (0..n.nkeys.min(8) as usize).any(|q| n.key_kind[q] == KEY_SLOT && n.key_slot[q] as usize == to && !as_operand(n, q))
                                || (0..n.ncols.min(16) as usize).any(|q| n.col_kind[q] != 0 && n.col_idx[q] as usize == to)
                                || (0..n.nparams.min(16) as usize).any(|q| n.par_kind[q] != 0 && n.par_slot[q] as usize == to)
                        });
                        if misread {
                            return Err(at("a made text read by a later stage otherwise than as a made text's operand".into()));
                        }
                        Spec::MadeText
                    }
                }
                // A text test by the stage's automaton (`row_text`'s op 3, of a symbol, a cat or a made text; op 5, a
                // symbol's verdict): its rows those whose verdict is `want` (bit 8).
                ROWTEXT if matches!(s.agg[0] & 15, 3 | 5) && s.agg[1] & 15 <= 3 && s.agg[0] & (7 << 9) == 0 => {
                    if s.nkeys > 0 {
                        if s.agg[0] & 15 == 5 { key(s, 0).map(drop) } else { opnd(s, s.agg[1] & 15, 0) }.map_err(at)?;
                    }
                    Spec::TextTest
                }
                // A made text tested against a symbol (`textop_pass`: one pattern, no set of them).
                TEXTOP if s.agg[0] & 32 == 0 && s.agg[1] & 15 == 3 && (s.agg[1] >> 4) & 15 == 0 => match specs.last() {
                    Some(&Spec::SubText) | Some(&Spec::MadeText) => {
                        key(s, 2).map_err(at)?;
                        Spec::TextIs
                    }
                    _ => return Err(at("a text test of no made text before it".into())),
                },
                // A text test of others (`textop_pass`): X a symbol, a cat or a node's text, Y any operand.
                TEXTOP if s.agg[1] & 15 != 3 && s.agg[1] & 15 <= 4 && (s.agg[1] >> 4) <= 4 => {
                    if s.nkeys > 0 {
                        opnd(s, s.agg[1] & 15, 0).and(opnd(s, s.agg[1] >> 4, 2)).map_err(at)?;
                    }
                    Spec::TextOp
                }
                _ => return Err(at(format!("no part of it (agg {:?})", s.agg))),
            },
        };
        specs.push(p);
    }
    Ok(specs)
}

/// The parts' names of stages `d` as a shape's catalogue gives them (their records' forms, no relation read and no
/// constant's value): the parts its class is built of (`join-lab gen-classes`), or why no part is of one of them.
pub fn form_names(d: &[Desc]) -> Result<Vec<&'static str>, String> {
    Ok(specs(d)?.iter().map(Spec::name).collect())
}

/// The parts' names, as `rerail_join_shapes::parts` names them.
pub fn names<D: Site>(parts: &[Part<'_, D>]) -> Vec<&'static str> {
    parts.iter().map(Part::name).collect()
}

/// Whether a class of the parts `names` runs: one the generator built (`classes::BUILT`), else any chain of a source
/// and the parts after it (`run_any`), as many as a class's counts hold.
pub fn built(names: &[&str]) -> bool {
    generated(names) || chained(names)
}

/// Whether the generator built a class of the parts `names` (`classes::BUILT`): else it runs wired as it runs.
pub fn generated(names: &[&str]) -> bool {
    crate::classes::BUILT.contains(&names)
}

/// Whether `names` is a chain `run_any` runs: a source (`Scan`, `ViewScan`) first, then steps only, at most
/// `STEPS_MOST` in all (the emit one link past the last).
fn chained(names: &[&str]) -> bool {
    matches!(names.first(), Some(&("Scan" | "ViewScan"))) && names.len() <= STEPS_MOST && names[1..].iter().all(|n| PART_NAMES.contains(n) && !matches!(*n, "Scan" | "ViewScan"))
}

/// The profile's count of a rule's runs with no class (`RERAIL_PROF`), the reason after it: setfix's site's.
pub const UNFIT: &str = "setfix.class unfit: ";
/// The reason of a run whose parts fit but have no class built, the parts' names after it, by commas: what `join-lab
/// gen-classes --unfit` reads.
pub const UNBUILT: &str = "no class of the parts ";

/// The class of `parts` run at its own site (`Site`): its rows taken by `emit`'s sink, each step's rows in added to
/// `counts` (the step after the source's at 0), each part's own time to its place on `clock` (`Clock`; `()` keeps
/// none). False where no class of those parts is built.
pub fn run_site<D: Site, K: crate::parts::Clock>(parts: &[Part<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {
    crate::classes::run(parts, counts, clock, emit) || run_any(parts, counts, clock, emit)
}

/// Any chain of parts the generator built no class of (`chained`): the same run as a generated class's (`drive`),
/// its rest a part matched on its kind a chunk (`AnyRest`), not a type of its own. A generated class is only its
/// wiring: each part's step is one function for every class, so a chain wired here runs as one built would, its
/// parts' code compiled once for this rest. Its rest is on the stack: no allocation a run (a class run a binding at
/// a time makes a run a binding).
pub fn run_any<D: Site, K: crate::parts::Clock>(parts: &[Part<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {
    use crate::parts::drive;
    if !chained(&names(parts)) {
        return false;
    }
    let rest = AnyRest { parts, emit, at: 0, counts, clock };
    match &parts[0] {
        Part::Scan(s) => drive::<crate::parts::Scan<D>, _, _, SLOTS>(counts, clock, s, rest),
        Part::ViewScan(s) => drive::<crate::view::ViewScan<D>, _, _, SLOTS>(counts, clock, s, rest),
        _ => return false,
    }
    true
}

/// A link of `run_any`'s chain: a part (its step by its kind), the emit, or none (past the chain).
enum AnyLink<'s, 'a, 'e, D: Site> {
    Part(&'s Part<'a, D>),
    Emit(&'s EmitSetup<'e, D>),
    None,
}

/// The rest of `run_any`'s chain from link `at` (the part after the source's `at`th, then the emit): as `Then`, the
/// rows it takes counted at `at`, its own time charged to `at + 1` of `clock`; past the emit, as `Done`.
struct AnyRest<'r, 'a, 'e, D: Site, K: crate::parts::Clock> {
    parts: &'r [Part<'a, D>],
    emit: &'r EmitSetup<'e, D>,
    at: usize,
    counts: &'r [core::cell::Cell<u64>; STEPS_MOST],
    clock: &'r K,
}

impl<'r, 'a, 'e, D: Site, K: crate::parts::Clock> AnyRest<'r, 'a, 'e, D, K> {
    fn link(&self) -> AnyLink<'r, 'a, 'e, D> {
        match self.parts.get(self.at + 1) {
            Some(p) => AnyLink::Part(p),
            None if self.at + 1 == self.parts.len() => AnyLink::Emit(self.emit),
            None => AnyLink::None,
        }
    }
    fn next(&self) -> Self {
        Self { parts: self.parts, emit: self.emit, at: self.at + 1, counts: self.counts, clock: self.clock }
    }
}

/// Each step of a part's kind, as the generated classes wire it (`classes.rs`'s `run_chain!`).
macro_rules! any_step {
    ($self:expr, $f:ident, $($args:expr),*) => {{
        use crate::parts::{Agg, Anti, Emit, Filter, Map, Pass, Probe, Semi, Step, TextLen};
        use crate::text::{Func, MadeText, SubText, TextCmp, TextIs, TextOp, TextTest};
        use crate::view::{NodeText, ViewAnti, ViewJoin, ViewSemi, Witness};
        match $self {
            AnyLink::Part(p) => match p {
                Part::TextLen(s) => <TextLen as Step<SLOTS>>::$f(s, $($args),*),
                Part::Probe(s) => <Probe<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::Anti(s) => <Anti<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::Semi(s) => <Semi<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::Filter(s) => <Filter as Step<SLOTS>>::$f(s, $($args),*),
                Part::Map(s) => <Map as Step<SLOTS>>::$f(s, $($args),*),
                Part::Pass => <Pass as Step<SLOTS>>::$f(&(), $($args),*),
                Part::Agg(s) => <Agg<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::SubText(s) => <SubText as Step<SLOTS>>::$f(s, $($args),*),
                Part::TextIs(s) => <TextIs as Step<SLOTS>>::$f(s, $($args),*),
                Part::ViewJoin(s) => <ViewJoin<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::ViewSemi(s) => <ViewSemi<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::ViewAnti(s) => <ViewAnti<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::NodeText(s) => <NodeText as Step<SLOTS>>::$f(s, $($args),*),
                Part::MadeText(s) => <MadeText as Step<SLOTS>>::$f(s, $($args),*),
                Part::TextCmp(s) => <TextCmp as Step<SLOTS>>::$f(s, $($args),*),
                Part::TextTest(s) => <TextTest as Step<SLOTS>>::$f(s, $($args),*),
                Part::TextOp(s) => <TextOp as Step<SLOTS>>::$f(s, $($args),*),
                Part::Witness(s) => <Witness<D> as Step<SLOTS>>::$f(s, $($args),*),
                Part::Func(s) => <Func as Step<SLOTS>>::$f(s, $($args),*),
                Part::Scan(_) | Part::ViewScan(_) => unreachable!("a source past a chain's first part (`chained`)"),
            },
            AnyLink::Emit(e) => <Emit<D> as Step<SLOTS>>::$f(e, $($args),*),
            AnyLink::None => unreachable!("a link past the chain"),
        }
    }};
}

impl<D: Site, K: crate::parts::Clock> crate::parts::Rest<SLOTS> for AnyRest<'_, '_, '_, D, K> {
    fn take(&mut self, c: &mut crate::chunk::Chunk<SLOTS>) {
        let link = self.link();
        if matches!(link, AnyLink::None) {
            return;
        }
        let n = &self.counts[self.at];
        n.set(n.get() + c.live_count() as u64);
        let was = self.clock.to(self.at + 1);
        let mut next = self.next();
        any_step!(link, run, c, &mut next);
        self.clock.to(was);
    }
    fn ends(&mut self) {
        let link = self.link();
        if matches!(link, AnyLink::None) {
            return;
        }
        let was = self.clock.to(self.at + 1);
        let mut next = self.next();
        any_step!(link, end, &mut next);
        self.clock.to(was);
        next.ends();
    }
}
