//! A run's class from its stages' records: each record's part set up from its fields (`Desc`, the program's `Stage`
//! less what no part reads), and the chain of parts run where a class of them is built. What the executor and the lab
//! both call: the executor instead of the program's stages, the lab to hold it to the program's rows.

use crate::few::Few;
use crate::parts::{EmitSetup, KEYS, Out, PASSED, ProbeSetup, SCAN_COLS, STEPS_MOST, ScanSetup, TextLenSetup, Val};
use crate::parts::{AggSetup, FilterSetup, MapSetup};
use crate::rowprog::{RCOLS, Range, Read, RowProg, Src};
use crate::site::{ProgramSite, Site};
use crate::text::{Make, MadeTextSetup, Opnd, ProgramTexts, SubTextSetup, TextCmpSetup, TextIsSetup, TextOpSetup, TextTestSetup, Texts};
use crate::view::{BoundStage, NodeTextSetup, ViewSetup, WKey, WitnessSetup};
use rerail_blocks::relation::Relation;
use rerail_ukl_rust::join_program::{Stage, rec};

/// The slots a class's chunks hold (`Chunk`'s columns): a run whose stages reach a slot past them has no class.
pub const SLOTS: usize = 12;

/// The program's stage modes the parts are of (`join_program::Stage::mode`).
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
/// A stage's range's bits (the program's `Stage::rng`): a lower end, it in; an upper end, it in; a document's nodes.
const RNG_LO: u32 = 1;
const RNG_LO_IN: u32 = 2;
const RNG_HI: u32 = 4;
const RNG_HI_IN: u32 = 8;
const RNG_DOC: u32 = 16;
const NONE: u32 = u32::MAX;

/// The witness probes a stage has at most (`Desc::witness`): a record's (`rec::WITNESS_PROBES`, the plans' bound).
pub const WITNESS_MOST: usize = rerail_ukl_rust::join_program::rec::WITNESS_PROBES;

/// A stage's record as a part reads it, where it lies (`s`: the job's parameters, the batch's encoding, a catalogue's
/// entry), with what the record does not say: the relation it reads where it lies, its index's number there, its view
/// and witness probes as the device bound them. Its record's fields are read through it (`Deref`).
#[derive(Clone)]
pub struct Desc<'a> {
    pub s: &'a Stage,
    /// What the plan made the stage (a pass and a map have records of no mode of their own).
    pub form: Form,
    /// Its relation, its rows read whole where they lie (no view, axis, chain, dead rows or range of it); `None` for
    /// a stage of no relation, or one read otherwise (no class has it).
    pub rel: Option<&'a Relation>,
    pub index: usize,
    /// Whether it reads a view (or the `has` axis) in place, and the view as the device bound it (`BoundStage`); a
    /// catalogue's stage has none to read (`form_names`).
    pub viewed: bool,
    pub view: Option<BoundStage<'a>>,
    /// A witness's probes after its first atom, each its record as the device bound it (`WitnessSetup`); a
    /// catalogue's stage has none to read.
    pub witness: Few<BoundStage<'a>, WITNESS_MOST>,
    /// A row text's automaton as its stage reads it (`Job::g`'s bytes, live while the class runs) and its numbers
    /// (`P[1..5]`: its scratch's states, a test table's parts); a catalogue's stage has none.
    pub auto: Option<(*const u8, [u32; 4])>,
    /// A row text's id in the store's rolling cache (a test's verdicts, or its text functions' texts: `P[5]`).
    pub cache_id: Option<u32>,
}

impl core::ops::Deref for Desc<'_> {
    type Target = Stage;
    #[inline(always)]
    fn deref(&self) -> &Stage {
        self.s
    }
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

/// A `Desc` of stage record `$s` (a `&Stage` where it lies), its relation `$rel` and index `$index`, of form `$form`
/// (`Form::Stage` where none is given), its view `$view` (none where none is given).
#[macro_export]
macro_rules! desc {
    ($s:expr, $rel:expr, $index:expr) => {
        $crate::desc!($s, $rel, $index, $crate::class::Form::Stage)
    };
    ($s:expr, $rel:expr, $index:expr, $form:expr) => {
        $crate::desc!($s, $rel, $index, $form, None)
    };
    ($s:expr, $rel:expr, $index:expr, $form:expr, $view:expr) => {{
        let view: Option<$crate::view::BoundStage<'_>> = $view;
        $crate::class::Desc { s: $s, form: $form, rel: $rel, index: $index as usize, viewed: view.is_some(), view, witness: $crate::few::Few::new(), auto: None, cache_id: None }
    }};
}

/// A part set up, at its site `D` (the parts that read a site's relations, its `Scan`, probes and aggregates; the
/// view parts are the program's, `StageReader`'s).
#[allow(clippy::large_enum_variant, reason = "each part's setup is held where it stays, on its run's stack: boxing it puts a heap block a part a run")]
pub enum Part<'a, D: Site = ProgramSite> {
    Scan(ScanSetup<'a, D>),
    TextLen(TextLenSetup<'a, D>),
    Probe(ProbeSetup<'a, SLOTS, D>),
    Anti(ProbeSetup<'a, SLOTS, D>),
    Semi(ProbeSetup<'a, SLOTS, D>),
    Filter(FilterSetup<'a>),
    Map(MapSetup),
    Pass,
    Agg(AggSetup<'a, SLOTS, D>),
    SubText(SubTextSetup<'a, D>),
    TextIs(TextIsSetup<'a, D>),
    ViewScan(ViewSetup<'a, SLOTS, D>),
    ViewJoin(ViewSetup<'a, SLOTS, D>),
    ViewSemi(ViewSetup<'a, SLOTS, D>),
    ViewAnti(ViewSetup<'a, SLOTS, D>),
    NodeText(NodeTextSetup<'a, D>),
    MadeText(MadeTextSetup<'a, D>),
    TextCmp(TextCmpSetup<'a, D>),
    TextTest(TextTestSetup<'a, D>),
    TextOp(TextOpSetup<'a, D>),
    Witness(WitnessSetup<'a, D>),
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
        }
    }

    /// Its stage's counters (the program's `stage_count_one`'s): its matches, then each passed count; none for a part
    /// that counts none.
    pub fn passed(&self) -> Few<u64, PASSED> {
        match self {
            Part::Scan(s) => s.passed.borrow().clone(),
            Part::Probe(s) => s.passed.borrow().clone(),
            Part::Filter(s) => s.passed.borrow().clone(),
            Part::ViewScan(s) | Part::ViewJoin(s) => s.passed.borrow().clone(),
            Part::Witness(s) => s.passed.borrow().clone(),
            // An aggregate's counter: set where a sum passed 64 bits.
            Part::Agg(s) => Few::of(&[u64::from(s.over.get())]),
            _ => Few::new(),
        }
    }

    /// The atoms it found no run holding (its stage's program then runs the stratum on the host).
    fn unheld(&self) -> u64 {
        match self {
            Part::TextLen(s) => s.unheld.get(),
            Part::SubText(s) => s.unheld.get(),
            Part::TextIs(s) => s.unheld.get(),
            Part::NodeText(s) => s.unheld.get(),
            Part::MadeText(s) => s.unheld.get(),
            Part::TextCmp(s) => s.unheld.get(),
            Part::TextTest(s) => s.unheld.get(),
            Part::TextOp(s) => s.unheld.get(),
            _ => 0,
        }
    }
}

fn slot(x: u32) -> Result<usize, String> {
    if (x as usize) < SLOTS { Ok(x as usize) } else { Err(format!("slot {x} past a class's {SLOTS}")) }
}

/// Whether a run's first stage of `mode`, `nkeys` keys of kinds `key_kind`, is a join keyed by constants alone: its
/// matches the program's reader's (its index's group of the keys, `StageReader::scan`), so it is bound as a view's
/// (`ViewScan`) wherever its relation lies.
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

/// A text operand of kind `kind` (`txt_of`'s: a symbol, a cat of two, dotted or not, a made text) at key `k`.
fn opnd(s: &Desc, kind: u32, k: usize) -> Result<Opnd, String> {
    Ok(match kind {
        0 => Opnd::Sym(key(s, k)?),
        1 | 2 => Opnd::Cat(key(s, k)?, key(s, k + 1)?, kind == 1),
        3 => Opnd::Made(key(s, k)?),
        // A node's text: read through the stage's node view, bound as its record (`Desc::view`).
        _ => {
            s.view.ok_or("a node's text with no node view bound")?;
            Opnd::Node(key(s, k)?)
        }
    })
}

fn key(d: &Desc, k: usize) -> Result<Val, String> {
    Ok(if d.key_kind[k] == KEY_SLOT { Val::Slot(slot(d.key_slot[k])?) } else { Val::Const(d.key_const[k]) })
}

/// A stage's row program (`RowProg`) from its record, its relation's columns read in its table after its keys'
/// (`keyed`, the relation's columns its keys are matched to): the further columns its table holds, and the program,
/// its columns their places in the table. An error for what no part reads: arithmetic of a node's order.
///
/// Its operations and arithmetic are its record's, read where they lie. `tested`: its tests its own (a view's are
/// its reader's).
fn row_prog<'a>(d: &Desc<'a>, keyed: &[usize], tested: bool) -> Result<(Few<usize, SCAN_COLS>, RowProg<'a>), String> {
    let mut cols: Few<usize, SCAN_COLS> = Few::new();
    let mut map = [0u8; RCOLS];
    let mut past = None;
    // Relation column `c`'s place: a key's, else its place after the keys' in the columns read (`cols`).
    let mut at = |c: u32| {
        let c = c as usize;
        if c >= RCOLS {
            past = Some(format!("a stage's program of column {c}, past a part's {RCOLS}"));
            return;
        }
        let place = match keyed.iter().position(|&k| k == c) {
            Some(i) => i,
            None => {
                keyed.len()
                    + cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                        if cols.room_for(1) {
                            cols.push(c);
                        } else {
                            past = Some(format!("a stage's program of columns past a part's {SCAN_COLS}"));
                        }
                        cols.len().saturating_sub(1)
                    })
            }
        };
        map[c] = place as u8;
    };
    if tested {
        for i in 0..d.ntests.min(8) as usize {
            at(d.test_a[i]);
            at(d.test_b[i]);
        }
    }
    // Its range (the program's `in_range`, a match's test with its keys' and its columns'): each end a key value past
    // its keys, as the program reads it (`range_ends`). A document's nodes are a cell's document, which no part reads.
    let mut range = None;
    if d.rng != 0 {
        if d.rng & RNG_DOC != 0 {
            return Err("a range of a document's nodes (a cell's document)".into());
        }
        let mut k = d.nkeys as usize;
        let mut end = |on: u32, inc: u32| -> Result<Option<(Read, bool)>, String> {
            if d.rng & on == 0 {
                return Ok(None);
            }
            let v = key(d, k & 7)?;
            k += 1;
            let src = match v {
                Val::Slot(s) => Src::Slot(s),
                Val::Const(x) => Src::Const(x),
            };
            Ok(Some((Read { src, doc: false }, d.rng & inc != 0)))
        };
        let lo = end(RNG_LO, RNG_LO_IN)?;
        let hi = end(RNG_HI, RNG_HI_IN)?;
        at(d.rng_col);
        range = Some((lo, hi));
    }
    for k in 0..d.ncols.min(16) as usize {
        // A column of the row (`rec::RIGHT`) or a slot of the binding (`rec::LEFT`); a call the stage computes or a
        // lookup it asks (`rec::CALL`..`rec::LOOKED`, the device's own fusion) is no part's read.
        match d.col_kind[k] {
            rec::RIGHT => {
                at(d.col_idx[k]);
            }
            rec::LEFT => {
                slot(d.col_idx[k])?;
            }
            kind => return Err(format!("a column of kind {kind} (a call or a lookup the stage computes)")),
        }
    }
    for k in 0..d.nparams.min(16) as usize {
        if d.par_kind[k] != 0 {
            slot(d.par_slot[k])?;
        }
    }
    let s: &'a Stage = d.s;
    for o in &s.ops[..d.nops.min(64) as usize] {
        let side_ok = |x: u32, par: bool| if par { (x & 0xffff) < d.nparams } else { x < d.ncols };
        if o[0] == 0 && !(side_ok(o[1], false) && side_ok(o[2], o[2] & 0x8000_0000 != 0)) {
            return Err(format!("an operation {o:?} past the record's columns or parameters"));
        }
    }
    let out = |b: u32| -> Result<u32, String> { d.outputs.get(b as usize).copied().ok_or_else(|| format!("an output {b} past 16")) };
    if d.last != NONE {
        out(d.last)?;
    }
    for q in 0..d.npassed.min(16) as usize {
        if d.passed[q] != NONE {
            out(d.passed[q])?;
        }
    }
    for b in 0..d.nbinds.min(16) as usize {
        let i = d.bind_idx[b];
        slot(d.bind_slot[b])?;
        match d.bind_kind[b] {
            0 if i >= d.ncols.min(16) => return Err("a bind of a column past the record's".into()),
            1 if i >= d.nparams.min(16) => return Err("a bind of a parameter past the record's".into()),
            0 | 1 => {}
            3 => {
                let a = d.arith.get(i as usize).ok_or("a bind of arithmetic past the record's")?;
                if a[0] > 6 {
                    return Err("arithmetic of a node's order".into());
                }
                let side = |x: u32, par: bool| if par { x < d.nparams } else { x < d.ncols };
                if !(side(a[1], a[3] & 1 != 0) && side(a[2], a[3] & 2 != 0)) {
                    return Err(format!("arithmetic {a:?} past the record's columns or parameters"));
                }
            }
            _ => at(i),
        }
    }
    if let Some(e) = past {
        return Err(e);
    }
    let range = range.map(|(lo, hi)| Range { col: map[d.rng_col as usize & (RCOLS - 1)] as usize, lo, hi });
    Ok((cols, RowProg::of(s, map, tested, range)))
}

/// A row program of stage record `s` (`row_prog`'s, its tests its own), its relation's columns read after its keys'
/// (`keyed`): what a site's part runs of a record the site encoded itself (setfix's fused atoms,
/// `rowcode::encode_program`), read where the record lies.
pub fn record_prog<'a>(s: &'a Stage, keyed: &[usize]) -> Result<(Few<usize, SCAN_COLS>, RowProg<'a>), String> {
    row_prog(&crate::desc!(s, None, 0), keyed, true)
}

/// The slots stages `..upto` bind, in order.
fn bound(d: &[Desc], upto: usize) -> Few<usize, SLOTS> {
    // A bit a slot (a class's slots are below 64), in order.
    let mut b = 0u64;
    let mut put = |x: u32| {
        if (x as usize) < SLOTS {
            b |= 1 << x;
        }
    };
    for s in &d[..upto] {
        s.bind_slot[..s.nbinds.min(16) as usize].iter().for_each(|&x| put(x));
        if matches!(s.mode, STRCMP | ROWTEXT) || (s.mode == AGG && (s.agg[0] >> 8) & 1 != 0) {
            put(s.bind_slot[0]);
        }
    }
    (0..SLOTS).filter(|&x| b >> x & 1 != 0).collect()
}

/// A part as its stage's record sets it up, before its relation's columns are read (`parts` builds it): what the
/// executor checks a run's stages by while the indexes they probe are still to be built.
enum Spec<'a> {
    Scan { cols: Few<usize, SCAN_COLS>, prog: RowProg<'a> },
    TextLen { from: usize, to: usize },
    Probe { keys: Few<(Val, usize), KEYS>, cols: Few<usize, SCAN_COLS>, prog: RowProg<'a>, carry: Few<usize, SLOTS> },
    Anti { keys: Few<(Val, usize), KEYS>, cols: Few<usize, SCAN_COLS>, prog: RowProg<'a> },
    Semi { keys: Few<(Val, usize), KEYS>, cols: Few<usize, SCAN_COLS>, prog: RowProg<'a> },
    Filter(RowProg<'a>),
    Map(Few<(Read, usize), 16>),
    Pass,
    Agg { keys: Few<(Val, usize), KEYS>, cols: Few<usize, SCAN_COLS>, prog: RowProg<'a>, kind: u32, col: Option<usize>, bind: bool, slot: usize },
    SubText { f: u32, from: usize, n0: Val, n1: Val, to: usize },
    TextIs { src: usize, range: usize, y: Val, op: u32, keep: bool, made: bool },
    /// A view's part (`view`): its keys' values, the view's columns its program reads, its program; a join's carry.
    View { mode: u32, first: bool, keys: Few<Val, 8>, cols: Few<usize, SCAN_COLS>, prog: RowProg<'a>, carry: Few<usize, SLOTS> },
    NodeText { from: usize, to: usize },
    MadeText { x: Opnd, make: Make, to: usize },
    TextCmp { f: u32, x: Opnd, y: Opnd, to: usize },
    TextTest { x: Opnd, want: bool, verdict: bool },
    TextOp { x: Opnd, y: Opnd, op: u32, keep: bool, split: bool, host: bool },
    Witness { keys: Few<Val, 8>, probes: Few<(Few<WKey, 8>, bool), WITNESS_MOST> },
}

impl Spec<'_> {
    fn name(&self) -> &'static str {
        match self {
            Spec::Scan { .. } => "Scan",
            Spec::TextLen { .. } => "TextLen",
            Spec::Probe { .. } => "Probe",
            Spec::Anti { .. } => "Anti",
            Spec::Semi { .. } => "Semi",
            Spec::Filter(_) => "Filter",
            Spec::Map(_) => "Map",
            Spec::Pass => "Pass",
            Spec::Agg { .. } => "Agg",
            Spec::SubText { .. } => "SubText",
            Spec::TextIs { .. } => "TextIs",
            Spec::View { first: true, .. } => "ViewScan",
            Spec::View { mode: JOIN, .. } => "ViewJoin",
            Spec::View { mode: SEMI, .. } => "ViewSemi",
            Spec::View { .. } => "ViewAnti",
            Spec::NodeText { .. } => "NodeText",
            Spec::MadeText { .. } => "MadeText",
            Spec::TextCmp { .. } => "TextCmp",
            Spec::TextTest { .. } => "TextTest",
            Spec::TextOp { .. } => "TextOp",
            Spec::Witness { .. } => "Witness",
        }
    }
}

/// The parts' specs of a run's stages `d`, its rows the slots `out`: an error naming the first stage no part is of. A
/// made text (`SubText`) is a range of its atom, read only by the text test after it: a run that reads it otherwise
/// (or keeps it) has no class.
fn each_spec<'a>(d: &[Desc<'a>], out: &[usize], forms: bool, mut each: impl FnMut(usize, Spec<'a>)) -> Result<(), String> {
    if d.len() >= STEPS_MOST {
        return Err(format!("{} stages, past a class's {}", d.len(), STEPS_MOST - 1));
    }
    let mut last = Last::None;
    for k in 0..d.len() {
        let p = spec(d, k, out, forms, last)?;
        last = match p {
            Spec::SubText { from, to, .. } => Last::SubText { from, to },
            Spec::MadeText { to, .. } => Last::MadeText { to },
            _ => Last::None,
        };
        each(k, p);
    }
    for &o in out {
        slot(o as u32)?;
    }
    Ok(())
}

/// What a text test reads of the spec before it (`spec`'s `last`): a made text's slots.
#[derive(Clone, Copy)]
enum Last {
    None,
    SubText { from: usize, to: usize },
    MadeText { to: usize },
}

/// Stage `k`'s spec of the run's stages `d` (`each_spec`'s), `last` what the spec before it made.
fn spec<'a>(d: &[Desc<'a>], k: usize, out: &[usize], forms: bool, last: Last) -> Result<Spec<'a>, String> {
    let s = &d[k];
    {
        let at = |e: String| format!("stage {k} (mode {}): {e}", s.mode);
        let p = match (s.form, s.mode) {
            (Form::Pass, _) => Spec::Pass,
            (Form::Map, _) => Spec::Map(
                (0..s.nbinds.min(16) as usize)
                    .map(|b| {
                        let k = s.bind_idx[b] as usize;
                        let x = if s.bind_kind[b] == 1 {
                            let src = if *s.par_kind.get(k).ok_or("a map's parameter past 16")? == 0 { Src::Const(s.par_const[k]) } else { Src::Slot(slot(s.par_slot[k])?) };
                            Read { src, doc: s.par_doc[k] != 0 }
                        } else {
                            Read { src: Src::Slot(slot(*s.col_idx.get(k).ok_or("a map's column past 16")?)?), doc: s.col_doc[k] != 0 }
                        };
                        Ok((x, slot(s.bind_slot[b])?))
                    })
                    .collect::<Result<Few<_, 16>, String>>()
                    .map_err(at)?,
            ),
            // A filter's one candidate a binding: its program over the binding's slots, no relation's column read.
            (_, FILTER) => {
                let (cols, prog) = row_prog(s, &[], true).map_err(at)?;
                if !cols.is_empty() || s.nkeys > 0 || k == 0 {
                    return Err(at("a filter of keys, a relation's columns, or first".into()));
                }
                Spec::Filter(prog)
            }
            // An aggregate over a binding's matches by its keys (`aggregate`): its value bound, or its slot tested.
            (_, AGG) => {
                if s.rel.is_none() && !forms {
                    return Err(at("no relation read where it lies".into()));
                }
                if s.nkeys == 0 || k == 0 || s.nbinds > 0 || s.agg[0] & 0xff > 3 {
                    return Err(at(format!("an aggregate of no keys, binds, first, or of kind {}", s.agg[0] & 0xff)));
                }
                let keys = (0..s.nkeys.min(8) as usize).map(|i| Ok((key(s, i)?, s.key_rcol[i] as usize))).collect::<Result<Few<_, KEYS>, String>>().map_err(at)?;
                let rcols: Few<usize, KEYS> = keys.iter().map(|k| k.1).collect();
                let (mut cols, prog) = row_prog(s, &rcols, true).map_err(at)?;
                let kind = s.agg[0] & 0xff;
                let col = if s.agg[1] == NONE || kind == 0 {
                    None
                } else {
                    let c = s.agg[1] as usize;
                    Some(rcols.iter().position(|&k| k == c).unwrap_or_else(|| {
                        cols.iter().position(|&x| x == c).map_or_else(
                            || {
                                cols.push(c);
                                rcols.len() + cols.len() - 1
                            },
                            |i| rcols.len() + i,
                        )
                    }))
                };
                if !prog.ops().is_empty() || prog.last().is_some() {
                    return Err(at("an aggregate's operations".into()));
                }
                Spec::Agg { keys, cols, prog, kind, col, bind: (s.agg[0] >> 8) & 1 != 0, slot: slot(s.bind_slot[0]).map_err(at)? }
            }
            // A view read in place: its matches the program's reader's (its keys, its tests), its program after.
            (_, m @ (JOIN | SEMI | ANTI)) if s.viewed => {
                if s.view.is_none() && !forms {
                    return Err(at("a view not bound".into()));
                }
                let keys = (0..s.nkeys.min(8) as usize).map(|i| key(s, i)).collect::<Result<Few<_, 8>, String>>().map_err(at)?;
                let first = k == 0;
                if first && (m != JOIN || keys.iter().any(|v| matches!(v, Val::Slot(_)))) {
                    return Err(at("a view's scan of a slot's key, or a semi- or anti-join first".into()));
                }
                if !first && s.nkeys == 0 {
                    return Err(at("a view's probe of no keys".into()));
                }
                // Its tests are the reader's: its program reads no column for them.
                let (cols, prog) = row_prog(s, &[], false).map_err(at)?;
                Spec::View { mode: m, first, keys, cols, prog, carry: bound(d, k) }
            }
            // A witness (`witness_count_one`): its first atom by its keys, its probes' after it, read through the
            // program's readers (a relation, a view or the axis alike), its bindings out as they came.
            (_, WITNESS) => {
                if k == 0 || s.nkeys == 0 || s.nbinds > 0 {
                    return Err(at("a witness first, of no keys, or of binds".into()));
                }
                // Its probes are its bound records' (`Desc::witness`; the plan's record counts none, `Batch::witness`
                // sets its count).
                if !forms && s.view.is_none() {
                    return Err(at("a witness not bound".into()));
                }
                let keys = (0..s.nkeys.min(8) as usize).map(|i| key(s, i)).collect::<Result<Few<_, 8>, String>>().map_err(at)?;
                let probes = s
                    .witness
                    .iter()
                    .map(|b| {
                        let st = b.stage;
                        let keys = (0..st.nkeys.min(8) as usize)
                            .map(|i| match st.key_kind[i] {
                                KEY_SLOT => slot(st.key_slot[i]).map(WKey::Slot),
                                2 => Ok(WKey::Col(st.key_slot[i])),
                                _ => Ok(WKey::Const(st.key_const[i])),
                            })
                            .collect::<Result<Few<_, 8>, String>>()?;
                        if st.nkeys == 0 || !matches!(st.mode, SEMI | ANTI | JOIN) {
                            return Err(format!("a witness's probe of mode {} or of no keys", st.mode));
                        }
                        Ok((keys, st.mode == ANTI))
                    })
                    .collect::<Result<Few<_, WITNESS_MOST>, String>>()
                    .map_err(at)?;
                Spec::Witness { keys, probes }
            }
            (_, m) => match m {
            JOIN | SEMI | ANTI if s.rel.is_none() && !forms => return Err(at("no relation read where it lies".into())),
            JOIN if k == 0 && s.nkeys == 0 => {
                let (cols, prog) = row_prog(s, &[], true).map_err(at)?;
                // A scan's program reads no slot: none is bound before it.
                if prog.range().is_some_and(Range::reads_slots) {
                    return Err(at("a scan's range bound by a slot".into()));
                }
                Spec::Scan { cols, prog }
            }
            // A first join keyed by its run's bindings (its input table's slots; setfix's preset ones): a scan of each
            // binding's rows as its shape is named (`form_names`), which no part reads at the program's site.
            JOIN if k == 0 && forms => {
                let (cols, prog) = row_prog(s, &[], true).map_err(at)?;
                Spec::Scan { cols, prog }
            }
            JOIN | SEMI | ANTI if s.nkeys == 0 || k == 0 => return Err(at("a probe of no keys, or first".into())),
            JOIN | SEMI | ANTI => {
                let keys = (0..s.nkeys.min(8) as usize).map(|i| Ok((key(s, i)?, s.key_rcol[i] as usize))).collect::<Result<Few<_, KEYS>, String>>().map_err(at)?;
                let n = s.rel.map_or(0, |r| r.indexes.as_slice().len());
                if s.index >= n && !forms {
                    return Err(at(format!("index {} of a relation of {n}", s.index)));
                }
                let rcols: Few<usize, KEYS> = keys.iter().map(|k| k.1).collect();
                let (cols, prog) = row_prog(s, &rcols, true).map_err(at)?;
                match s.mode {
                    JOIN => Spec::Probe { keys, cols, prog, carry: bound(d, k) },
                    SEMI => Spec::Semi { keys, cols, prog },
                    _ => Spec::Anti { keys, cols, prog },
                }
            }
            // `strlen` of a symbol (`strcmp_value`'s `agg[0] == 1`, X a symbol).
            STRCMP if s.agg[0] == 1 && s.agg[1] & 15 == 0 && s.key_kind[0] == KEY_SLOT => Spec::TextLen { from: slot(s.key_slot[0]).map_err(at)?, to: slot(s.bind_slot[0]).map_err(at)? },
            // `str_cmp` (`agg[0]` 0) or `instr` (2) of operands of a symbol, a cat of two or a made text
            // (`strcmp_value`'s; a catalogue's record, which holds no keys, any).
            STRCMP if matches!(s.agg[0], 0 | 2) && s.agg[1] & 15 <= 4 && s.agg[1] >> 4 <= 4 => {
                if forms && s.nkeys == 0 {
                    let o = Opnd::Sym(Val::Const(0));
                    Spec::TextCmp { f: s.agg[0], x: o, y: o, to: 0 }
                } else {
                    let x = opnd(s, s.agg[1] & 15, 0).map_err(at)?;
                    let y = opnd(s, s.agg[1] >> 4, 2).map_err(at)?;
                    Spec::TextCmp { f: s.agg[0], x, y, to: slot(s.bind_slot[0]).map_err(at)? }
                }
            }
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
            // A node's text whole (`rr_node_text_any`: op 4, function 10, of a node's text), neither kept, found among the
            // atoms nor kept where none is (bits 9 to 11), its value read by no later stage: a head's text.
            // A catalogue's record holds none of its keys or binds (`form_names`): it is named by its function alone.
            ROWTEXT if forms && s.nkeys == 0 && s.agg[0] & 15 == 4 && (s.agg[0] >> 16) & 255 == 10 && s.agg[1] & 15 == 4 && s.agg[0] & (7 << 9) == 0 => Spec::NodeText { from: 0, to: 0 },
            ROWTEXT if s.agg[0] & 15 == 4 && (s.agg[0] >> 16) & 255 == 10 && s.agg[1] & 15 == 4 && s.key_kind[0] == KEY_SLOT && s.agg[0] & (7 << 9) == 0 => {
                if s.view.is_none() && !forms {
                    return Err(at("a node's text with no node view bound".into()));
                }
                let to = slot(s.bind_slot[0]).map_err(at)?;
                let reads = |n: &Desc| {
                    (0..n.nkeys.min(8) as usize).any(|q| n.key_kind[q] == KEY_SLOT && n.key_slot[q] as usize == to)
                        || (0..n.ncols.min(16) as usize).any(|q| n.col_kind[q] != 0 && n.col_idx[q] as usize == to)
                        || (0..n.nparams.min(16) as usize).any(|q| n.par_kind[q] != 0 && n.par_slot[q] as usize == to)
                };
                if d[k + 1..].iter().any(reads) {
                    return Err(at("a node's text read by a later stage".into()));
                }
                Spec::NodeText { from: slot(s.key_slot[0]).map_err(at)?, to }
            }
            // A made text (`row_text`'s): a cat (op 0, dotted; op 1, `str_concat`), X whole (op 4, function 10), a
            // number's digits (functions 5 and 11), X between two texts (function 12) of operands of a symbol, a cat of two or a made text; neither kept,
            // found among the atoms nor kept where none is (bits 9 to 11), its value read only as a later made text's
            // operand or in the head.
            ROWTEXT if made_text(s) => {
                if forms && s.nkeys == 0 {
                    let o = Opnd::Sym(Val::Const(0));
                    Spec::MadeText { x: o, make: Make::Copy, to: 0 }
                } else {
                    let to = slot(s.bind_slot[0]).map_err(at)?;
                    let opnd = |kind: u32, k: usize| opnd(s, kind, k);
                    let x = opnd(s.agg[1] & 15, 0).map_err(at)?;
                    let make = match (s.agg[0] & 15, (s.agg[0] >> 16) & 255) {
                        (op @ (0 | 1), _) => Make::Cat { dot: op == 0, y: opnd((s.agg[1] >> 4) & 15, 2).map_err(at)? },
                        (2, _) => {
                            let (g, _) = s.auto.ok_or_else(|| at("a replacement with no automaton bound".into()))?;
                            Make::Replace { g, y: opnd((s.agg[1] >> 4) & 15, 2).map_err(at)? }
                        }
                        (_, 10) => Make::Copy,
                        // `sql_replace`'s pattern and replacement are symbols (`txt_of`'s kind 0, keys 2 and 4).
                        (_, 6) => Make::LitReplace { y: Opnd::Sym(key(s, 2).map_err(at)?), z: Opnd::Sym(key(s, 4).map_err(at)?) },
                        (_, 12) => Make::Between { y: opnd((s.agg[1] >> 4) & 15, 2).map_err(at)?, z: opnd((s.agg[1] >> 8) & 15, 4).map_err(at)? },
                        (_, f) => Make::Digits { n: key(s, 5).map_err(at)?, width: if f == 11 { Some(key(s, 6).map_err(at)?) } else { None } },
                    };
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
                    Spec::MadeText { x, make, to }
                }
            }
            // A text test by the stage's automaton (`row_text`'s op 3, of a symbol, a cat or a made text; op 5, a
            // symbol's verdict): its rows those whose verdict is `want` (bit 8).
            ROWTEXT if matches!(s.agg[0] & 15, 3 | 5) && s.agg[1] & 15 <= 3 && s.agg[0] & (7 << 9) == 0 => {
                if !forms && s.auto.is_none() {
                    return Err(at("a text test with no automaton bound".into()));
                }
                let (verdict, want) = (s.agg[0] & 15 == 5, (s.agg[0] >> 8) & 1 != 0);
                let x = if forms && s.nkeys == 0 { Opnd::Sym(Val::Const(0)) } else if verdict { Opnd::Sym(key(s, 0).map_err(at)?) } else { opnd(s, s.agg[1] & 15, 0).map_err(at)? };
                Spec::TextTest { x, want, verdict }
            }
            // A made text tested against a symbol (`textop_pass`: one pattern, no set of them).
            TEXTOP if s.agg[0] & 32 == 0 && s.agg[1] & 15 == 3 && (s.agg[1] >> 4) & 15 == 0 => match last {
                Last::SubText { from, to } => Spec::TextIs { src: from, range: to, y: key(s, 2).map_err(at)?, op: (s.agg[0] >> 1) & 3, keep: s.agg[0] & 1 != 0, made: false },
                // A `MadeText`'s value (in a catalogue's record, which holds no keys, any).
                Last::MadeText { to } if forms || (s.key_kind[0] == KEY_SLOT && s.key_slot[0] as usize == to) => {
                    Spec::TextIs { src: to, range: to, y: key(s, 2).map_err(at)?, op: (s.agg[0] >> 1) & 3, keep: s.agg[0] & 1 != 0, made: true }
                }
                _ => return Err(at("a text test of no made text before it".into())),
            },
            // A text test of others (`textop_pass`): X a symbol, a cat or a node's text, Y any operand.
            TEXTOP if s.agg[1] & 15 != 3 && s.agg[1] & 15 <= 4 && (s.agg[1] >> 4) <= 4 => {
                let (x, y) = if forms && s.nkeys == 0 {
                    (Opnd::Sym(Val::Const(0)), Opnd::Sym(Val::Const(0)))
                } else {
                    (opnd(s, s.agg[1] & 15, 0).map_err(at)?, opnd(s, s.agg[1] >> 4, 2).map_err(at)?)
                };
                Spec::TextOp { x, y, op: (s.agg[0] >> 1) & 3, keep: s.agg[0] & 1 != 0, split: s.agg[0] & 32 != 0, host: s.agg[0] & 64 != 0 }
            }
            _ => return Err(at(format!("no part of it (agg {:?})", s.agg))),
            },
        };
        Ok(p)
    }
}

/// The parts' names of stages `d` as a shape's catalogue gives them (their records' forms, no relation read and no
/// constant's value): the parts its class is built of (`join-lab gen-classes`), or why no part is of one of them.
pub fn form_names(d: &[Desc]) -> Result<Vec<&'static str>, String> {
    let mut names = Vec::with_capacity(d.len());
    each_spec(d, &[], true, |_, p| names.push(p.name()))?;
    Ok(names)
}

/// The parts' names of a run's stages `d` (its rows the slots `out`) where a class of them is built: what the
/// executor checks a run by before its relations' indexes are built. An error names why there is none.
pub fn fits(d: &[Desc], out: &[usize]) -> Result<Vec<&'static str>, String> {
    let mut names = Vec::with_capacity(d.len());
    each_spec(d, out, false, |_, p| names.push(p.name()))?;
    if !built(&names) {
        return Err(format!("{UNBUILT}{}", names.join(",")));
    }
    Ok(names)
}

/// A chain's shape as the class catalogue names it, from either site's choice (`fits`, setfix's class plan): its
/// parts' names by commas, a class built of them or not (`UNBUILT`'s); none where its stages make no chain of parts.
/// The name both sites must give a rule (the "Drop-in Join Classes" design's shape-mapping test).
pub fn shape_name(chosen: &Result<Vec<&'static str>, String>) -> Option<String> {
    match chosen {
        Ok(names) => Some(names.join(",")),
        Err(why) => why.strip_prefix(UNBUILT).map(str::to_owned),
    }
}

/// The profile's count of runs with no class (`RERAIL_PROF`), each by its reason: `fits`'s error after it.
pub const UNFIT: &str = "device.class unfit: ";
/// `fits`'s error for parts that fit but have no class built, the parts' names after it, by commas: what `join-lab
/// gen-classes --unfit` reads.
pub const UNBUILT: &str = "no class of the parts ";

/// The parts of a run's stages `d`, its texts read through the atoms' directory `atoms`, its rows the slots `out`
/// (`specs`), each probe's relation's columns read.
///
/// `cache` is the store's rolling cache (decision 0478 R3: the verdicts and kept texts the program reads and keeps),
/// null where none is: a verdict and a kept text are then made each time.
pub fn parts<'a>(d: &[Desc<'a>], atoms: *const u8, cache: *const u8, out: &[usize], parts: &mut Few<Part<'a>, STEPS_MOST>) -> Result<(), String> {
    parts_in(d, atoms, cache, out, None, parts)
}

/// `parts`, their made texts made into the batch's text arena `arena` where given (a class job's scatter or grow:
/// `Book::in_arena`), as its stages make them. Each part is set up where it stays, in `parts` (the caller's).
pub fn parts_in<'a>(d: &[Desc<'a>], atoms: *const u8, cache: *const u8, out: &[usize], arena: Option<rerail_ukl_rust::join_program::TextArena>, parts: &mut Few<Part<'a>, STEPS_MOST>) -> Result<(), String> {
    let book: Texts = crate::text::Book::in_arena(arena);
    // The node view the run's nodes' texts are read through: a text stage's (one binding of the nodes a run).
    let nodes = d.iter().find(|s| matches!(s.mode, ROWTEXT | TEXTOP | STRCMP) && s.view.is_some()).map_or(core::ptr::null(), |s| s.view.expect("a view").stage as *const _);
    let texts = ProgramTexts { atoms, book, nodes };
    parts.clear();
    each_spec(d, out, false, |k, p| {
            let s = &d[k];
            let rel = || s.rel.expect("its relation");
            parts.push(match p {
                Spec::Scan { cols, prog } => Part::Scan(ScanSetup::new(rel(), &cols, prog)),
                Spec::TextLen { from, to } => Part::TextLen(TextLenSetup { texts: texts.clone(), from, to, unheld: Default::default() }),
                Spec::Probe { keys, cols, prog, carry } => Part::Probe(ProbeSetup::new(rel(), s.index, &keys, &cols, prog).carrying(&carry)),
                Spec::Anti { keys, cols, prog } => Part::Anti(ProbeSetup::new(rel(), s.index, &keys, &cols, prog)),
                Spec::Semi { keys, cols, prog } => Part::Semi(ProbeSetup::new(rel(), s.index, &keys, &cols, prog)),
                Spec::Filter(prog) => Part::Filter(FilterSetup::new(prog)),
                Spec::Map(binds) => Part::Map(MapSetup { binds }),
                Spec::Pass => Part::Pass,
                Spec::Agg { keys, cols, prog, kind, col, bind, slot } => {
                    Part::Agg(AggSetup { probe: ProbeSetup::new(rel(), s.index, &keys, &cols, prog), kind, col, bind, slot, over: Default::default() })
                }
                Spec::SubText { f, from, n0, n1, to } => Part::SubText(SubTextSetup { texts: texts.clone(), f, from, n0, n1, to, unheld: Default::default() }),
                Spec::TextIs { src, range, y, op, keep, made } => {
                    let t = TextIsSetup::new(texts.clone(), src, range, y, op, keep);
                    Part::TextIs(if made { t.of_made() } else { t })
                }
                Spec::Witness { keys, probes } => {
                    // SAFETY: the relations a witness's records bind are live while its run is (the caller's buffers).
                    let probes = probes.iter().zip(&s.witness).map(|((k, anti), b)| (*b, k.clone(), *anti));
                    Part::Witness(unsafe { WitnessSetup::new(s.view.expect("a bound witness"), &keys, probes) })
                }
                Spec::NodeText { from, to } => {
                    let texts = ProgramTexts { nodes: s.view.expect("a bound node view").stage, ..texts.clone() };
                    Part::NodeText(NodeTextSetup::new(texts, from, to))
                }
                Spec::MadeText { x, make, to } => {
                    // Kept (bit 9): by its functions' id and key 7's symbol in the rolling cache.
                    let kept = (s.agg[0] & (1 << 9) != 0 && !cache.is_null()).then(|| (cache, s.cache_id.expect("a kept text's functions"), key(s, 7).expect("a kept text's symbol")));
                    Part::MadeText(MadeTextSetup::new(texts.clone(), x, make, to).kept(kept))
                }
                Spec::TextCmp { f, x, y, to } => Part::TextCmp(TextCmpSetup { texts: texts.clone(), f, x, y, to, unheld: Default::default() }),
                Spec::TextOp { x, y, op, keep, split, host } => Part::TextOp(TextOpSetup { texts: texts.clone(), x, y, op, keep, split, host, unheld: Default::default() }),
                Spec::TextTest { x, want, verdict } => {
                    let (g, n) = s.auto.expect("a bound automaton");
                    // SAFETY: a stage's automaton is live while its run is (`Desc::auto`).
                    let test = unsafe { rerail_ukl_rust::join_program::TextTest::new(g, n[1]) };
                    let kept = (verdict && !cache.is_null()).then(|| (cache, s.cache_id.expect("a verdict's test")));
                    Part::TextTest(TextTestSetup { texts: texts.clone(), test, x, want, verdict, kept, unheld: Default::default() })
                }
                Spec::View { mode, first, keys, cols, prog, carry } => {
                    // SAFETY: the view a stage's record binds is live while its run is (the caller's buffers).
                    let v = unsafe { ViewSetup::new(s.view.expect("a bound view"), &keys, &cols, prog, &carry) };
                    match (first, mode) {
                        (true, _) => Part::ViewScan(v),
                        (_, JOIN) => Part::ViewJoin(v),
                        (_, SEMI) => Part::ViewSemi(v),
                        _ => Part::ViewAnti(v),
                    }
                }
            });
    })
}

/// What a class's run made: its rows (`Out`: written where its consumer reads them, or counted), each stage's rows
/// out (as the program's stage counts them), its counters, and the atoms each part found no run holding (a text read
/// the program leaves to the host).
pub struct Made {
    pub out: Out,
    pub counts: Few<u64, STEPS_MOST>,
    /// Each stage's counters (`Part::passed`): its matches, then each passed count (none for a stage of none).
    pub passed: Few<Few<u64, PASSED>, STEPS_MOST>,
    /// Each stage's atoms unheld (`Part::unheld`).
    pub unheld: Few<u64, STEPS_MOST>,
    /// Its made texts (`NodeText`'s and `MadeText`'s), each where its source lies or held: none where no part made
    /// one.
    pub texts: Option<Texts>,
}

impl Made {
    /// The bytes of made text `v` (a `NodeText` part's value): none for a value no part made.
    ///
    /// # Safety
    ///
    /// The sources its texts lie in are live (its run's views').
    pub unsafe fn text(&self, v: i64) -> Option<&[u8]> {
        // SAFETY: as this function's.
        unsafe { self.texts.as_ref()?.borrow().get(v) }
    }

    /// Its rows held, row by row (a test's comparison).
    pub fn rows(&self) -> Vec<i64> {
        let cols = self.out.cols();
        (0..self.out.held()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }
}

/// The parts' names, as `rerail_join_shapes::parts` names them.
pub fn names(parts: &[Part]) -> Vec<&'static str> {
    parts.iter().map(Part::name).collect()
}

/// Whether a class of the parts `names` is built (`classes::BUILT`, the generator's).
pub fn built(names: &[&str]) -> bool {
    crate::classes::BUILT.contains(&names)
}

/// The class of `parts`, run: its rows' slots `out`, written to `made` (into its consumer's table, or counted: `Out`).
/// The classes built are the generator's (`classes`, each `Join<..>` a type of its own); other parts are an error
/// naming them.
pub fn run_into(parts: &[Part], out: &[usize], made: Out) -> Result<Made, String> {
    let emit = EmitSetup { slots: Few::of(out), out: &made };
    let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
    if !crate::classes::run(parts, &counts, &crate::parts::NoClock, &emit) {
        return Err(format!("{UNBUILT}{}", names(parts).join(",")));
    }
    drop(emit);
    let texts = parts.iter().find_map(|p| match p {
        Part::NodeText(s) => Some(s.texts.book.clone()),
        Part::MadeText(s) => Some(s.texts.book.clone()),
        _ => None,
    });
    Ok(Made { out: made, counts: counts[..parts.len()].iter().map(core::cell::Cell::get).collect(), passed: parts.iter().map(Part::passed).collect(), unheld: parts.iter().map(Part::unheld).collect(), texts })
}
