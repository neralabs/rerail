//! A stratum's joins on the device (decision 0095, step 4): the native join plan run by Metal, when the placement
//! planner puts the stratum there (`plan::placement`, under the Metal binding).
//!
//! **What runs where.** The planner writes the stratum's spec as for the CPU, with one more line, `device`. At
//! `open`, each of its seed joins is compiled into device stages (`compile`). A stratum the device cannot run is
//! refused whole, with the step that stopped it (`refused`): it then runs on the CPU, and the profile names the
//! reason. Nothing is rerouted silently. The device takes:
//!
//! - an atom over an input relation or a lower stratum's relation, read by its bound keys (or whole), with its
//!   column tests: a join stage;
//! - a negated atom, or an atom that binds nothing: an anti- or semi-join stage, by the same keys;
//! - the filters fused after an atom (`rowcode`: `lt`, `le`, `eq`, `ne`, `in`, `deq`, `dne`, `docof`, `let`): the
//!   CPU's own row program, run in the join stage per candidate; filters after a step that binds nothing run as a
//!   filter stage over the bindings, by the same program form;
//! - `let` and `docof` that bind a slot: a map, in place;
//! - a head of slots and constants.
//!
//! It does not take string joins, text tests, computed text (`cat`, text functions), gates or requests: the forms
//! (recursion), gates or requests: the forms `DEVICE_FORMS` lacks.
//!
//! **One submission per stratum.** Every seed join of the stratum is encoded into one `metal_join::Batch`; no device
//! cache holds a relation across strata (decision 0450 step 3: a view's indexes are in its own block). A stage
//! whose rows overflow the space its table was given is run again from that stage with the exact size, in one more
//! submission for every rule that overflowed.
//!
//! **The same result.** The head rows go into the store exactly as the CPU's do (a row already there, or found twice,
//! is dropped by the store's own set), and each step's observed counts (the bindings that entered it and that it
//! passed on) are the CPU's, so the replanner sees the same fanouts.

use rerail_blocks::vector::Vector;
use super::{InRel, Interner, JoinRule, Key, Src, Step, Store, Term, Fresh, is_dead, rowcode, thread_cpu};
use crate::code_rule_dsl::transducer::packed::metal_join as mj;
use crate::code_rule_dsl::transducer::packed::join_capture as mj_capture;
use crate::code_rule_dsl::logic::device::{ColumnStats, StatColumn};
use crate::code_rule_dsl::logic::device::caps;
use crate::code_rule_dsl::logic::profile;
use crate::code_rule_dsl::facts::rows::{InRelations, Part};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Weak};
use std::time::Instant;
pub use crate::code_rule_dsl::logic::device::{Report};

/// The most rows a table is given before its stage has run once (a guess; an overflow runs it again exactly).
const GUESS_MAX: usize = 1 << 21;
impl Plan {
    /// The head columns it makes texts into (its arena's).
    pub(in crate::code_rule_dsl) fn made_columns(&self) -> Vec<usize> {
        self.arena.iter().enumerate().filter(|(_, a)| **a).map(|(c, _)| c).collect()
    }

    /// Whether every head column of arena texts is found (`found`): its rows are the head's but for texts no atom is.
    fn texts_found(&self) -> bool {
        self.arena.iter().zip(&self.found).all(|(&a, &f)| !a || f)
    }

    /// Whether a head column holds arena texts the host names from their texts (none found on the device).
    fn texts_named(&self) -> bool {
        !self.texts_found()
    }

    /// The bytes its tables are expected to take and the rows its stages are expected to make (its planned work),
    /// from the planner's estimates (`est`, sized as `table_rows` sizes them): what its stratum reserves before it
    /// encodes (`admit`). A stage without an estimate counts none.
    fn expected(&self) -> (usize, f64) {
        let row = 8 * self.nslots.max(1);
        let most = table_max() / row;
        self.est.iter().flatten().fold((0, 0.0), |(bytes, work), &e| (bytes + row * (((e * EST_MARGIN).ceil() as usize).max(16)).min(most), work + e))
    }
}

/// The reservation for `rules`' tables (`admit`): it fits, or the run ends with the memory it needs.
fn admitted(rules: &[(&Plan, &JoinRule, usize)]) -> rerail_accel::gpu::shared::Admitted {
    rerail_accel::gpu::shared::admit(rules.iter().map(|r| r.0.expected().0).sum())
}

/// A join stage's table, in rows, before it runs: the growth the stage was seen to have (`seen`, rows out a row in);
/// else the planner's estimate of its rows (`est`, `JoinRule::est`) with a margin; else twice its input (`cap_in`).
/// Q203: doubling each stage's input compounded down a plan, and a cold run's tables were a hundred times their rows,
/// refused past the device's budget. A `scan` (no keys, one binding in) holds its relation's rows (`nr`) at most. An
/// overflow runs the stage again exactly.
fn table_rows(cap_in: usize, nr: usize, scan: bool, seen: Option<f64>, est: Option<f64>) -> usize {
    let seen = seen.map(|r| ((cap_in as f64 * r * 1.25).ceil() as usize).max(16));
    let est = est.filter(|_| !rerail_accel::gpu::shared::q180_off("est")).map(|e| ((e * EST_MARGIN).ceil() as usize).max(16));
    if scan {
        return seen.or(est).map_or(nr, |e| e.min(nr)).max(1);
    }
    seen.or(est).unwrap_or(cap_in.saturating_mul(2)).min(cap_in.saturating_mul(nr.max(1))).clamp(1, GUESS_MAX.max(cap_in))
}

/// A table sized by the planner's estimate holds this many times it: the estimates miss by about that (rr_token_req's
/// first step: 2,848 expected, 7,453 made), and an overflow runs the stage again exactly.
const EST_MARGIN: f64 = 2.0;
/// The device's buffers share the Metal budget (`metal_buffer_limit`, 512 MB by default; decision 0126) with the
/// buffer pool and the other lanes. The device joins keep within about a quarter of it at the default (their sizes
/// below are those at 512 MB, scaled with the budget, `metal_share`):
/// the most bytes one binding table is expected to take: past it a warning is counted (decision 0728), the rule runs;
fn table_max() -> usize { rerail_accel::budget::metal_share(48 << 20) }
/// the most bytes a component's units' tables may take to share the wave (`submit_units`): past it each runs as a
/// stratum of its own;
fn batch_max() -> usize { rerail_accel::budget::metal_share(64 << 20) }
/// The largest text arena a batch runs again with; past it, the stratum's texts are made on the host.
fn arena_max() -> usize { rerail_accel::budget::metal_share(64 << 20) }
/// the budget a wave must have left to take a stratum or a component's units: with less, each runs in a submission
/// of its own, whose buffers go back when it ends.
fn headroom() -> usize { rerail_accel::budget::metal_share(48 << 20) }

/// How a stage reads.
#[derive(Clone)]
enum Kind {
    /// A step that does nothing (`Unused`).
    Pass,
    /// Slots set in place.
    Map,
    /// The row program over the bindings.
    Filter,
    /// An atom: its relation and key columns, in key order; and its lookups (`mj::Stage::nlooks`, `look_blocks`):
    /// each fused step's relation, key columns and probe block.
    Atom { rel: Arc<InRel>, cols: Vector<usize>, looks: Vec<(Arc<InRel>, Vector<usize>, mj::Stage)> },
    /// An atom over the component's own relation `rel` (recursion, `fixpoint`): its last round's new rows
    /// (`delta`) or all of them, kept on the device by the rounds (`Own`).
    Own { rel: usize, delta: bool, cols: Vector<usize> },
    /// A text test of a symbol by its table, its verdicts in the store's one rolling cache (decision 0478 step 2d).
    Verdict { table: Arc<crate::code_rule_dsl::text::table::Table>, test: u32 },
    /// A stage that reads names (`str_cmp`, a cat compared): its symbols' bytes read in place through the batch's
    /// atoms directory (decision 0478 step 2e).
    Names,
    /// A made text per row (`mj::ROWTEXT`: a cat, a regex's replacement, a text function, a text test of one), a SIMD
    /// group a row, its symbols' bytes read in place (decision 0478 step 2e), with its automaton; `kept`, the id its
    /// text is kept by in the one rolling cache (`mj::ROW_KEPT`), with the source symbol (0 when it keeps none);
    /// `nodes`, a node's text's (`mj::TEXTFN_NODE_TEXT*`): the run's binding of the nodes it reads, whose batch's `node`
    /// view the stage reads the node's text through, where it lies (decision 0287 §2).
    RowText { auto: RowAuto, kept: u32, nodes: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> },
    /// The rule's steps past the one that binds the head (`setfix::tail`): an atom over `rel` (by its key columns
    /// `cols`) and the atoms after it (`rest`: each relation, its key columns and its probe), run as one witness per
    /// binding (`mj::WITNESS`, decision 0277), as the CPU's walk runs them (decision 0229).
    Witness { rel: Arc<InRel>, cols: Vector<usize>, rest: Vec<(Arc<InRel>, Vector<usize>, mj::Stage)> },
}

/// A `Kind::RowText` stage's automaton.
#[derive(Clone, Debug)]
enum RowAuto {
    None,
    /// A text test's table (`text::table`), keyed by its plans.
    Test { table: Arc<crate::code_rule_dsl::text::table::Table>, key: String },
    /// `replace_all` of regex `pattern` by `with` (symbols).
    Replace { pattern: i64, with: i64 },
    /// `rx_group` of regex `pattern`'s group `name` (symbols), or `rx_extract`'s by its number (`index`): its program
    /// (decision 0688).
    Group { pattern: i64, name: i64, index: bool },
}

/// Whether a stage makes texts into the arena (its counter word says when the arena was full).
fn makes_text(mode: u32) -> bool {
    mode == mj::ROWTEXT
}

/// Whether stage `d` makes texts into the batch's arena: a text function's (`makes_text`), or a join's row program
/// making a node's text by its bind (`mj::makes_texts`). Its run's texts are its batch's arena's.
fn arena_texts(d: &mj::Stage) -> bool {
    makes_text(d.mode) || mj::makes_texts(d)
}

/// Whether a stage of `mode` reads symbols' texts (through the batch's atoms directory, decision 0478 step 2e): a made
/// text, a text op, `str_cmp`. Each has a counter word for what it finds the host's.
fn reads_names(mode: u32) -> bool {
    matches!(mode, mj::ROWTEXT | mj::TEXTOP | mj::STRCMP)
}

/// The batch's atoms directory, made (or made again, the store's atoms grown) for a stage that reads symbols' texts.
fn dev_atoms(batch: &mut mj::Batch, names: &Interner) -> Result<(), String> {
    let atoms = &names.atoms;
    batch.atoms(atoms.runs()).map_err(|e| format!("{e:?}: the atoms directory"))?;
    batch.kept(|| mj::DevKept::new(atoms.kept())).map_err(|e| format!("{e:?}: the rolling cache"))
}

/// Whether two steps' bindings of the long-text nodes (each node read's own, `Step::Func`'s `texts`) bind one source:
/// a comparison of two nodes' order reads two keys, each step bound apart, through one binding.
fn same_nodes(a: &Arc<super::NodeTexts>, b: &Arc<super::NodeTexts>) -> bool {
    use super::NodeTexts::{At, Held};
    Arc::ptr_eq(a, b)
        || match (&**a, &**b) {
            (Held(x), Held(y)) => Arc::ptr_eq(x, y),
            (At(x), At(y)) => x.ptr_eq(y),
            _ => false,
        }
}

/// The source the binding of the long-text nodes `nodes` binds, where it is bound.
fn node_source(nodes: &super::NodeTexts) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    use crate::code_rule_dsl::facts::vtab::{bound_source_in, syntax::LONG_TEXT_NODES};
    match nodes {
        super::NodeTexts::Held(source) => Some(Arc::clone(source)),
        super::NodeTexts::At(at) => at.upgrade().and_then(|d| bound_source_in(&d, LONG_TEXT_NODES)),
    }
}

/// The node view the binding of the long-text nodes `nodes` reads nodes' texts through
/// (`Source::node_texts_in_place`), where it is in place.
fn node_view(nodes: &super::NodeTexts) -> Option<crate::code_rule_dsl::facts::vtab::ViewInPlace> {
    use crate::code_rule_dsl::facts::vtab::Source;
    let Some(source) = node_source(nodes) else {
        crate::code_rule_dsl::logic::profile::decision("node texts read in place (rr_node_text_any)", || "refused: no long-text source bound".to_owned());
        return None;
    };
    source.node_texts_in_place()
}

/// A `ROWTEXT` stage of op `op` (`mj::ROW_*`, with a test's verdict wanted at bit 8) over operands `x` and `y` (a
/// symbol, a held cat's text, an arena text).
fn row_stage(first: usize, op: u32, x: Key, y: Key, auto: RowAuto, deferred: &HashMap<usize, (Key, Key, u32)>, origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>) -> Result<PStage, String> {
    let mut st = text_stage(mj::ROWTEXT, first, op, x, y, deferred, origin, known)?;
    if !matches!(st.kind, Kind::Names) {
        return Err("a made text's operands of no names".into());
    }
    st.kind = Kind::RowText { auto, kept: 0, nodes: None };
    Ok(st)
}

/// The id a chain of text functions keeps its texts by (`keep_text`'s: a step `/{function}{constants:?}`, by the
/// rule's function names, so the CPU names a chain as the device does): process-wide, by the automata block's index.
pub(in crate::code_rule_dsl) fn text_fns_id(chain: &str) -> Option<u32> {
    crate::code_rule_dsl::text::automata::text_functions(chain)
}

/// What a text function stage `d` of `x` keeps its text by (decision 0478 step 2e): when `x` is an input column's
/// symbol, or a kept text of one (`kept`'s, by its slot), and every other argument a constant, the chain of functions
/// from that symbol (`step` the last, its constants in it) and its id. The stage then looks its text up by (id,
/// source symbol, key 7) in the one rolling cache, and keeps what it makes (`mj::ROW_KEPT`).
fn keep_text(d: &mut mj::Stage, x: Key, consts: Option<Vector<i64>>, step: &str, origin: &[Option<(Arc<InRel>, usize)>], kept: &HashMap<usize, (usize, String)>) -> Option<(u32, (usize, String))> {
    let consts = consts?;
    let Key::Slot(x) = x else { return None };
    let (src, chain) = match d.agg[1] & 15 {
        mj::OPND_SYM if origin.get(x).is_some_and(Option::is_some) => (x, String::new()),
        mj::OPND_ARENA => kept.get(&x).cloned()?,
        _ => return None,
    };
    let chain = format!("{chain}/{step}{consts:?}");
    let id = text_fns_id(&chain)?;
    d.agg[0] |= mj::ROW_KEPT;
    d.key_kind[7] = mj::SLOT;
    d.key_slot[7] = src as u32;
    Some((id, (src, chain)))
}

thread_local! {
    /// The step that first bound each slot of the rule being compiled (its name): what a refusal of a slot names.
    static BINDER: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The slots of the rule being compiled whose values are arena texts (`mj::ROWTEXT`'s).
    static ARENA: std::cell::RefCell<Vector<usize>> = const { std::cell::RefCell::new(rerail_blocks::vector::Vector::new()) };
    /// The slots of the rule being compiled an atom over the component's own relation bound from a column of
    /// symbols (`compile`'s `own_syms`): atoms, read as texts where the atoms blocks hold them.
    static OWN_SYMS: std::cell::RefCell<Vector<usize>> = const { std::cell::RefCell::new(rerail_blocks::vector::Vector::new()) };
    /// The arena slots of the rule being compiled that hold a node's text (`rr_node_text_any` made into the arena),
    /// each with the slot of its node and whether a join's bind makes it (`mj::ARITH_NODE_TEXT`, `device_call`):
    /// (text, node, bound).
    // state: not relation data
    static NODE_TEXT_OF: std::cell::RefCell<Vec<(usize, usize, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether slot `x` of the rule being compiled holds a symbol of the component's own relation (`OWN_SYMS`).
fn is_own_sym(x: usize) -> bool {
    OWN_SYMS.with_borrow(|a| a.contains(&x))
}

/// Whether slot `x` of the rule being compiled holds an arena text (a text function's value).
fn is_arena(x: usize) -> bool {
    ARENA.with_borrow(|a| a.contains(&x))
}

/// Whether function `name` may read texts the rule made after its first (`caps::TextFn::reads_made_texts`).
fn reads_made_texts(name: &str) -> bool {
    matches!(caps::device_fn(name), Some(caps::DeviceFn::Text { f, .. }) if f.reads_made_texts())
}

/// A text function the device makes (`mj::TEXTFN_*`), its text arguments then its numbers (`caps`' table).
fn text_function(name: &str) -> Option<(u32, usize, usize)> {
    use caps::TextFn::*;
    let caps::DeviceFn::Text { f, texts, nums } = caps::device_fn(name)? else { return None };
    let f = match f {
        Lower => mj::TEXTFN_LOWER,
        AsciiLower => mj::TEXTFN_ASCII_LOWER,
        AsciiUpper => mj::TEXTFN_ASCII_UPPER,
        Head => mj::TEXTFN_HEAD,
        Dir => mj::TEXTFN_DIR,
        Substr => mj::TEXTFN_SUBSTR,
        SqlSubstr => mj::TEXTFN_SQL_SUBSTR,
        Slice => mj::TEXTFN_SLICE,
        ToString => mj::TEXTFN_TO_STRING,
        ZeroPad => mj::TEXTFN_ZERO_PAD,
        StrBetween => mj::TEXTFN_STR_BETWEEN,
        PkgUp => mj::TEXTFN_PKG_UP,
        // `rr_node_text_any` read where it lies is `compile`'s own branch (`mj::OPND_NODE`), made by `TEXTFN_COPY` of it
        // where the head or a key reads it; this, its text made, where a text function's text is (a chain of them).
        NodeTextAny => mj::TEXTFN_NODE_TEXT_ANY,
        NodeText => mj::TEXTFN_NODE_TEXT,
        // `rx_extract` is `rx_group` of the group by its number: its program is the stage's automaton.
        RxGroup | RxExtract => mj::TEXTFN_RX_GROUP,
        Replace => mj::TEXTFN_REPLACE,
        JoinNonempty => mj::TEXTFN_JOIN_NONEMPTY,
        Nfkc => mj::TEXTFN_NFKC,
        NodeName => mj::TEXTFN_NODE_NAME,
        NodeOpAt => mj::TEXTFN_NODE_OP_AT,
        NodeValue => mj::TEXTFN_NODE_VALUE,
        Trim => mj::TEXTFN_TRIM,
        LTrim => mj::TEXTFN_LTRIM,
        TrimSet => mj::TEXTFN_TRIM_SET,
        LTrimSet => mj::TEXTFN_LTRIM_SET,
        RTrimSet => mj::TEXTFN_RTRIM_SET,
    };
    Some((f, texts, nums))
}

/// The texts of `keys` (slots an input column bound, or constants), for a stage that reads names: the columns and
/// the constants, into `d`'s keys `0..` as slots or constants.
fn text_keys(d: &mut mj::Stage, keys: &[Key], origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>, what: &str) -> Result<Kind, String> {
    let (mut cols, mut consts): (Vec<(Arc<InRel>, usize)>, Vector<i64>) = (Vec::new(), rerail_blocks::vector::Vector::new());
    for (k, a) in keys.iter().enumerate() {
        // A slot a `let` filled with a constant is that constant.
        let a = match *a {
            Key::Slot(x) => known.get(&x).map_or(Key::Slot(x), |&c| Key::Const(c)),
            c => c,
        };
        match a {
            Key::Slot(x) if is_arena(x) || is_own_sym(x) => {
                // An arena text: its value says where its bytes are. A symbol of the component's own relation: its
                // bytes read where the atoms blocks hold them, as an input column's are.
                d.key_kind[k] = mj::SLOT;
                d.key_slot[k] = x as u32;
            }
            Key::Slot(x) => {
                let Some(o) = origin.get(x).cloned().flatten() else {
                    let by = BINDER.with_borrow(|b| b.get(x).copied().unwrap_or("nothing"));
                    return Err(format!("{what} of a slot no input relation's column bound (bound by {by}) has no device form"));
                };
                if !cols.iter().any(|(r, c)| Arc::ptr_eq(r, &o.0) && *c == o.1) {
                    cols.push(o);
                }
                d.key_kind[k] = mj::SLOT;
                d.key_slot[k] = x as u32;
            }
            Key::Const(c) => {
                consts.push(c);
                d.key_kind[k] = mj::CONST;
                d.key_const[k] = c;
            }
        }
    }
    // The symbols' bytes are read where the atoms blocks hold them: nothing of the columns is uploaded.
    let _ = (cols, consts);
    Ok(Kind::Names)
}

#[derive(Clone)]
struct PStage {
    /// The first step it covers, and how many.
    first: usize,
    span: usize,
    kind: Kind,
    desc: mj::Stage,
    /// Fused steps whose passes the stage counts (`Stage::npassed`).
    npassed: usize,
}

/// What bounds a head column's values: a column of an input relation (`InRel::col_range`), or of a relation of the
/// component (its rules' bounds, to a fixed point).
#[derive(Clone)]
pub(in crate::code_rule_dsl) enum HeadFrom {
    In(Arc<InRel>, usize),
    Own(usize, usize),
}

/// A join rule's device plan.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct Plan {
    stages: Vec<PStage>,
    head: Vec<Option<i64>>,
    head_slots: Vector<usize>,
    /// Per head column, what bounds its values: a column of an input relation or of the component's own, or none (a
    /// constant's column, or a value computed). The head's sort packs its key to these bounds (`head_bounds`).
    head_from: Vec<Option<HeadFrom>>,
    /// Per head column, whether its values are arena texts (a text function's), stored as symbols as the rows are.
    arena: Vec<bool>,
    /// Per head column of arena texts, the head column of the node whose text it is (`rr_node_text_any`'s), where
    /// the head holds the node: its symbol is the node's term's atom (decision 0706 E1), with no hash of the text.
    arena_node: Vec<Option<usize>>,
    /// Per head column of arena texts, whether the device found its atoms (`ROW_FIND_TEXT`, `found_heads`): its
    /// values are symbols, and texts (one value a content) where no atom was, which the host names once the rows are
    /// placed (`name_found`).
    found: Vec<bool>,
    nslots: usize,
    nsteps: usize,
    /// The rule's spec, hashed: its stages' observed fanouts are kept by it (`GROWTH`), for the next chunk's guesses.
    key: u64,
    /// Per stage, the rows the planner expects out of it (its last step's, `JoinRule::est`): its table's size before
    /// a growth has been seen.
    est: Vec<Option<f64>>,
    /// The run's binding of the long-text nodes its nodes' texts are read through (`mj::OPND_NODE`), where a stage
    /// reads one.
    nodes: Option<Arc<super::NodeTexts>>,
    /// The chunk's node cells (`JoinRule::cells`, decision 0724 §9): the node view a stage reads a based cell's
    /// document through (`Cells::node_view`).
    cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>,
}

fn step_name(s: &Step) -> &'static str {
    match s {
        Step::Unused { .. } => "unused",
        Step::Atom { .. } => "atom",
        Step::Cat { .. } => "cat",
        Step::Split { .. } => "split",
        Step::Eq { .. } => "eq",
        Step::Lt { .. } => "lt",
        Step::Scalar { .. } => "aggregate",
        Step::Let { .. } => "let",
        Step::Ne { .. } => "ne",
        // The engine's own names (`strings::functions`, `strings::TESTS`), which the view's texts are.
        Step::Func { name, .. } => crate::code_rule_dsl::logic::strings::functions::signature(name).map_or("a function", |f| f.0),
        Step::Doc { .. } => "document test",
        Step::DocOf { .. } => "docof",
        Step::Test { op, .. } => crate::code_rule_dsl::logic::strings::TESTS.iter().find(|&&t| t == op.as_str()).copied().unwrap_or("a text test"),
        Step::In { .. } => "in",
        Step::StrJoin { .. } => "string join",
    }
}

/// The device's operation for an integer function the native engine computes (`strings::functions`' names).
pub(in crate::code_rule_dsl) fn arith_op(name: &str) -> Option<u32> {
    use caps::Arith::*;
    let caps::DeviceFn::Arith(op) = caps::device_fn(name)? else { return None };
    Some(match op {
        Add => mj::ARITH_ADD,
        Sub => mj::ARITH_SUB,
        Mul => mj::ARITH_MUL,
        Div => mj::ARITH_DIV,
        Mod => mj::ARITH_MOD,
        Max => mj::ARITH_MAX,
        Min => mj::ARITH_MIN,
    })
}

/// A step's fusion as the device runs it: the filters after its atom, not the tests of an input the CPU's walk asks
/// in the chunk (`rowcode::Test`), nor the calls it computes (`rowcode::Word::Call`).
fn fused_at(j: &JoinRule, i: usize) -> Option<std::borrow::Cow<'_, rowcode::Fused>> {
    j.device_fused_at(i)
}

/// A call the device computes in the stage that reads its arguments (`rowcode::Word::Call`, an arithmetic entry the
/// stage's program reads, `mj::CALL`): integer arithmetic of two numbers, or a node's preorder key
/// (`@rr_node_order`) through the run's one binding of the long-text nodes (`nodes`), in a stage that reads no view
/// (its `v_dir` is then the node view's, `bind_node_texts`). Not one of another call's value (the executors read a
/// call's arguments as columns, one level), of an arena text or a held cat.
///
/// With `made` (a join's stage, of a component whose rounds make no texts one value a content), a node's text
/// (`@rr_node_text_any`) the head reads alone, made into the batch's arena by the head's bind (`mj::ARITH_NODE_TEXT`),
/// not a copy stage of its own: through the same binding of the long-text nodes, read in place (`node_view`; a stage
/// that reads another view reads them through its `n_dir`), never an atom's key (its atom found, `ROW_FIND`) or a text
/// another step reads.
fn device_call(j: &JoinRule, s: &Step, over_view: bool, nodes: Option<&Arc<super::NodeTexts>>, deferred: &HashMap<usize, (Key, Key, u32)>, made: bool) -> bool {
    use crate::code_rule_dsl::logic::strings::functions::Kind as K;
    let Step::Func { name, kinds, args, bind: true, texts, .. } = s else { return false };
    let called = |x: usize| j.steps.iter().any(|t| matches!(t, Step::Func { out, bind: true, .. } if *out == x));
    if args.iter().any(|a| matches!(*a, Key::Slot(x) if called(x) || is_arena(x) || deferred.contains_key(&x))) {
        return false;
    }
    if name.as_str() == "rr_node_order" {
        return !over_view && matches!(args[..], [Key::Slot(_)]) && texts.as_ref().is_some_and(|h| nodes.is_none_or(|b| same_nodes(b, j.bound(h))));
    }
    if name.as_str() == "rr_node_text_any" {
        // Not where heads' made texts are found (`found_heads`, decision 0735): every batch's arena is then one value a
        // content (`texts_canonical`), which a stage making texts never writes (`mj::makes_texts`): its copy stage.
        let (true, Some(h), [Key::Slot(_)]) = (made && !found_heads(), texts.as_ref(), &args[..]) else { return false };
        let Step::Func { out, .. } = s else { return false };
        let h = j.bound(h);
        let Some(at) = j.steps.iter().position(|t| std::ptr::eq(t, s)) else { return false };
        let finds = j.probes.get(at).is_some_and(|p| p & super::PROBE_OUT != 0);
        let read = j.steps[at + 1..].iter().any(|t| mentions(t, *out)) || j.out.iter().any(|t| matches!(*t, Term::Cat(x, y) if x == *out || y == *out));
        let in_head = j.out.iter().any(|t| matches!(*t, Term::Slot(x) if x == *out));
        if finds || read || !in_head || nodes.is_some_and(|b| !same_nodes(b, h)) {
            return false;
        }
        return node_view(h).is_some();
    }
    arith_op(name).is_some() && args.len() == 2 && kinds.iter().all(|k| *k == K::Number)
}

/// The binding of the long-text nodes the node-order calls of `f` read through (`device_call`), into `nodes`.
fn call_nodes(j: &JoinRule, f: &rowcode::Fused, after: &[Step], nodes: &mut Option<Arc<super::NodeTexts>>) {
    for c in &f.calls {
        if let Step::Func { name, texts, .. } = &after[c.at]
            && let Some(h) = texts.as_ref()
            && matches!(name.as_str(), "rr_node_order" | "rr_node_text_any")
        {
            *nodes = Some(j.bound(h).clone());
        }
        // A node's text made by the head's bind: an arena text, whose symbol the head's decode takes from its node's
        // term (decision 0706 E1, `Plan::arena_node`).
        if let Step::Func { name, out, args, .. } = &after[c.at]
            && name.as_str() == "rr_node_text_any"
            && let [Key::Slot(n)] = args[..]
        {
            ARENA.with_borrow_mut(|a| a.push(*out));
            NODE_TEXT_OF.with_borrow_mut(|t| t.push((*out, n, true)));
        }
    }
}

/// The program's columns, parameters, operations and outputs of a fused row program, into `d`; the source of a
/// column (`Word::Col(c)`) is `kind` (a candidate's column, or the binding's slot `c`). A call's (`Word::Call(k)`,
/// `device_call`) is arithmetic entry `k` (`mj::CALL`), and whether it has a value its own column (`Word::Has(k)`,
/// `mj::CALLED`); its step in `after` (the steps the program fused), its operands the program's columns and
/// parameters (a constant one a parameter of its own).
fn program(d: &mut mj::Stage, f: &rowcode::Fused, kind: u32, after: &[Step]) -> Result<(), String> {
    use rerail_compiler::block::{BlockOp, CmpOp, Rhs};
    if f.columns.len() > mj::MAX_COLS || f.params.len() > mj::MAX_PARAMS || f.program.ops().len() > mj::MAX_OPS || f.program.outputs().len() > mj::MAX_OUTPUTS || f.steps > mj::MAX_OUTPUTS || f.binds.len() > mj::MAX_BINDS {
        return Err("a row program larger than a stage holds".into());
    }
    for (k, w) in f.columns.iter().enumerate() {
        let (c, doc, kind) = match *w {
            rowcode::Word::Col(c) => (c, 0, kind),
            rowcode::Word::Doc(c) => (c, 1, kind),
            rowcode::Word::Call(c) => (c, 0, mj::CALL),
            rowcode::Word::Has(c) => (c, 0, mj::CALLED),
            // A lookup's (`look_blocks`): its column, narrowed where the run holds its relation (`narrowed_looks`).
            rowcode::Word::Look(t, c) => ((t << 16) | c, 0, mj::LOOK),
            rowcode::Word::Held(t) => (t, 0, mj::LOOKED),
            rowcode::Word::Bound { .. } => unreachable!("the device's fusion spans no rows (`fused_at`)"),
        };
        d.col_kind[k] = kind;
        d.col_idx[k] = c as u32;
        d.col_doc[k] = doc;
    }
    d.ncols = f.columns.len() as u32;
    for (k, p) in f.params.iter().enumerate() {
        match p.key {
            Key::Slot(s) => { d.par_kind[k] = mj::SLOT; d.par_slot[k] = s as u32; }
            Key::Const(c) => { d.par_kind[k] = mj::CONST; d.par_const[k] = c; }
        }
        d.par_doc[k] = u32::from(p.doc);
    }
    d.nparams = f.params.len() as u32;
    if f.calls.len() > mj::MAX_ARITH {
        return Err("more calls than a stage computes".into());
    }
    for (k, c) in f.calls.iter().enumerate() {
        let Step::Func { name, args, .. } = &after[c.at] else { unreachable!("a call's step") };
        let op = match name.as_str() {
            "rr_node_order" => mj::ARITH_NODE_ORDER,
            "rr_node_text_any" => mj::ARITH_NODE_TEXT,
            _ => arith_op(name).ok_or_else(|| format!("the function {name} has no device form"))?,
        };
        let mut operands = [0u32; 2];
        let mut sources = 0u32;
        for (n, a) in args.iter().enumerate().take(2) {
            match *a {
                Key::Slot(x) => match c.args.iter().find(|&&(s, _)| s == x).map(|&(_, b)| b) {
                    Some(rowcode::Bind::Column(col)) => operands[n] = col as u32,
                    Some(rowcode::Bind::Param(p)) => {
                        operands[n] = p as u32;
                        sources |= 1 << n;
                    }
                    None => unreachable!("a call's slot argument is the program's"),
                },
                Key::Const(v) => {
                    let p = d.nparams as usize;
                    if p == mj::MAX_PARAMS {
                        return Err("a row program larger than a stage holds".into());
                    }
                    d.par_kind[p] = mj::CONST;
                    d.par_const[p] = v;
                    d.par_doc[p] = 0;
                    d.nparams += 1;
                    operands[n] = p as u32;
                    sources |= 1 << n;
                }
            }
        }
        d.arith[k] = [op, operands[0], operands[1], sources];
    }
    for (x, op) in f.program.ops().iter().enumerate() {
        d.ops[x] = match *op {
            BlockOp::Cmp { col, op, rhs, width } => {
                let b = match rhs { Rhs::Col(c) => u32::from(c), Rhs::Param(p) => mj::RHS_PARAM | u32::from(p) };
                let o = match op { CmpOp::Eq => 0, CmpOp::Ne => 1, CmpOp::Lt => 2, CmpOp::Le => 3 };
                [mj::OP_CMP, u32::from(col), b, o | (u32::from(width) << 8)]
            }
            BlockOp::Const(0) => [mj::OP_CONST, 0, 0, 0],
            BlockOp::Const(u64::MAX) => [mj::OP_CONST, 1, 0, 0],
            BlockOp::Not(a) => [mj::OP_NOT, u32::from(a), 0, 0],
            BlockOp::And(a, b) => [mj::OP_AND, u32::from(a), u32::from(b), 0],
            BlockOp::Or(a, b) => [mj::OP_OR, u32::from(a), u32::from(b), 0],
            BlockOp::Xor(a, b) => [mj::OP_XOR, u32::from(a), u32::from(b), 0],
            BlockOp::AndNot(a, b) => [mj::OP_ANDNOT, u32::from(a), u32::from(b), 0],
            other => return Err(format!("a row program's {other:?}")),
        };
    }
    d.nops = f.program.ops().len() as u32;
    for (k, &o) in f.program.outputs().iter().enumerate() {
        d.outputs[k] = u32::from(o);
    }
    d.noutputs = f.program.outputs().len() as u32;
    for (m, p) in f.passed.iter().enumerate() {
        d.passed[m] = p.map_or(mj::NONE, |k| k as u32);
    }
    d.npassed = f.steps as u32;
    d.last = f.last as u32;
    Ok(())
}

/// The binds of a fused program, into `d` (an identity bind of a slot to itself, a filter's, is left out).
fn binds(d: &mut mj::Stage, f: &rowcode::Fused, filter: bool) {
    let mut n = 0;
    for &(slot, b) in &f.binds {
        let (kind, idx) = match b { rowcode::Bind::Column(k) => (mj::BIND_COLUMN, k), rowcode::Bind::Param(k) => (mj::BIND_PARAM, k) };
        if filter && kind == mj::BIND_COLUMN && f.columns[idx] == rowcode::Word::Col(slot) {
            continue;
        }
        d.bind_slot[n] = slot as u32;
        d.bind_kind[n] = kind;
        d.bind_idx[n] = idx as u32;
        n += 1;
    }
    d.nbinds = n as u32;
}

/// Whether the device can read `rel` whole for an atom with `keys` bound: a source that makes its rows on lookup (an
/// axis, `within`) is read by the CPU a key at a time, and the device's upload would make every row of it. So too a
/// source whose scan reads more than the rows it gives (`Source::scan_cost`: a text test before its batch is made
/// whole tests every string, every document made, where a lookup tests the keys alone). Read whole (no keys), the CPU
/// makes them all too, and the device takes it.
fn readable(rel: &InRel, keys: usize) -> Result<(), String> {
    super::device_readable(rel, keys, true).map_err(String::from)
}

/// Step `i`'s range into stage `d`, where the CPU's read takes only its rows (`JoinRule::range_read`): a candidate
/// outside it is none, as the CPU never reads it, so each step's rows are the CPU's. Its ends are values of the binding
/// past its keys (`key_kind[nkeys..]`); its column the probed relation's, as a key's is.
fn range_of(j: &JoinRule, i: usize, d: &mut mj::Stage) -> Result<(), String> {
    let Some(r) = j.range_read(i) else { return Ok(()) };
    let mut at = d.nkeys as usize;
    let mut end = |d: &mut mj::Stage, k: Key| -> Result<(), String> {
        if at >= mj::MAX_KEYS {
            return Err("a range past a stage's keys".into());
        }
        match k {
            Key::Slot(s) => { d.key_kind[at] = mj::SLOT; d.key_slot[at] = s as u32; }
            Key::Const(v) => { d.key_kind[at] = mj::CONST; d.key_const[at] = v; }
        }
        at += 1;
        Ok(())
    };
    d.rng_col = r.col as u32;
    if r.doc {
        end(d, r.lo.ok_or("a document's range of no document")?.0)?;
        d.rng = mj::RNG_DOC;
        return Ok(());
    }
    let mut g = 0;
    if let Some((k, eq)) = r.lo {
        end(d, k)?;
        g |= mj::RNG_LO | if eq { mj::RNG_LO_IN } else { 0 };
    }
    if let Some((k, eq)) = r.hi {
        end(d, k)?;
        g |= mj::RNG_HI | if eq { mj::RNG_HI_IN } else { 0 };
    }
    d.rng = g;
    Ok(())
}

/// The witness form of `j`'s steps from `i` (decision 0277), where every slot the head reads is bound before `i`
/// (`setfix::tail`): an atom over an input relation that binds slots, then at most `mj::WITNESS_PROBES` atoms (or
/// negated atoms) over input relations keyed by slots bound before `i`, constants or the first atom's columns, none
/// with a fused program. Each binding needs one row of them, not all: the device's breadth-first stages would make
/// every one (PostHog: 10.6 M rows for 7,086 documents' keys at one step). `None` for any other shape.
fn witness_stage(j: &JoinRule, i: usize, bound: &[bool]) -> Option<PStage> {
    if i < super::tail(j) {
        return None;
    }
    let Step::Atom { src: Src::In(rel, _), neg: false, keys, binds, tests } = &j.steps[i] else { return None };
    let rel = j.bound(rel);
    let rest = &j.steps[i + 1..];
    if binds.is_empty() || fused_at(j, i).is_some() || rest.len() > mj::WITNESS_PROBES || keys.len() > mj::MAX_KEYS || tests.len() > mj::MAX_TESTS {
        return None;
    }
    readable(rel, keys.len()).ok()?;
    let key_of = |d: &mut mj::Stage, k: usize, c: usize, key: Key| {
        d.key_rcol[k] = c as u32;
        match key {
            Key::Slot(s) => { d.key_kind[k] = mj::SLOT; d.key_slot[k] = s as u32; }
            Key::Const(v) => { d.key_kind[k] = mj::CONST; d.key_const[k] = v; }
        }
    };
    let tests_of = |d: &mut mj::Stage, tests: &[(usize, usize)]| {
        for (k, &(a, b)) in tests.iter().enumerate() {
            d.test_a[k] = a as u32;
            d.test_b[k] = b as u32;
        }
        d.ntests = tests.len() as u32;
    };
    let mut d = mj::Stage { mode: mj::WITNESS, ..mj::Stage::default() };
    for (k, &(c, key)) in keys.iter().enumerate() {
        key_of(&mut d, k, c, key);
    }
    d.nkeys = keys.len() as u32;
    tests_of(&mut d, tests);
    range_of(j, i, &mut d).ok()?;
    let mut probes = Vec::new();
    for (m, st) in rest.iter().enumerate() {
        let Step::Atom { src: Src::In(r, _), neg, keys: bk, tests: bt, .. } = st else { return None };
        let r = j.bound(r);
        if fused_at(j, i + 1 + m).is_some() || bk.len() > mj::MAX_KEYS || bt.len() > mj::MAX_TESTS || readable(r, bk.len()).is_err() {
            return None;
        }
        let mut b = mj::Stage { mode: if *neg { mj::ANTI } else { mj::SEMI }, ..mj::Stage::default() };
        for (k, &(c, key)) in bk.iter().enumerate() {
            key_of(&mut b, k, c, key);
            if let Key::Slot(s) = key && !bound.get(s).copied().unwrap_or(false) {
                // A slot the first atom binds: its column of the candidate row.
                let &(ca, _) = binds.iter().find(|&&(_, x)| x == s)?;
                b.key_kind[k] = mj::ACOL;
                b.key_slot[k] = ca as u32;
            }
        }
        b.nkeys = bk.len() as u32;
        tests_of(&mut b, bt);
        probes.push((r.clone(), bk.iter().map(|&(c, _)| c).collect(), b));
    }
    let cols = keys.iter().map(|&(c, _)| c).collect();
    Some(PStage { first: i, span: j.steps.len() - i, kind: Kind::Witness { rel: rel.clone(), cols, rest: probes }, desc: d, npassed: 0 })
}

/// The probe blocks of a fused program's tests (`rowcode::fused_looking`, `mj::Stage::nlooks`): each test's step of
/// `after` (an atom of an input whose keys name one row, or a test that binds nothing), its relation, key columns and
/// block. A key reads a slot bound before the atom (`SLOT`), a constant, the candidate's column (`ACOL`), or an
/// earlier lookup's (`LCOL`: `k << 16 | c`); an atom's column tests are its block's. `None` where one is not a stage's
/// probe: then the stage fuses only its calls.
fn look_blocks(j: &JoinRule, f: &rowcode::Fused, after: &[Step]) -> Option<Vec<(Arc<InRel>, Vector<usize>, mj::Stage)>> {
    let mut out = Vec::new();
    for t in &f.tests {
        let Step::Atom { src: Src::In(rel, _), neg, keys, tests, .. } = &after[t.at] else { return None };
        let rel = j.bound(rel);
        if t.view.is_some() || keys.len() > mj::MAX_KEYS || tests.len() > mj::MAX_TESTS || readable(rel, keys.len()).is_err() {
            return None;
        }
        // A text test's relation (`strtest_k(s)`, decision 0037) is no lookup: its rows are every string of the batch
        // that passes, and reading them makes every document. Its own stage tests the symbol where its bytes lie
        // (`Kind::Verdict`).
        if rel.view.as_ref().is_some_and(|v| v.src.text_matcher().is_some()) {
            return None;
        }
        let mut b = mj::Stage { mode: if *neg { mj::ANTI } else { mj::SEMI }, ..mj::Stage::default() };
        for (k, &(c, key)) in keys.iter().enumerate() {
            b.key_rcol[k] = c as u32;
            let (kind, slot, v) = match key {
                Key::Const(v) => (mj::CONST, 0, v),
                Key::Slot(x) => match t.slots.iter().find(|&&(y, _)| y == x).map(|&(_, b)| b) {
                    Some(rowcode::Bind::Column(w)) => match f.columns[w] {
                        rowcode::Word::Col(cc) => (mj::ACOL, cc as u32, 0),
                        rowcode::Word::Look(u, cc) => (mj::LCOL, ((u << 16) | cc) as u32, 0),
                        _ => return None,
                    },
                    Some(rowcode::Bind::Param(p)) => match f.params[p] {
                        rowcode::Param { key: Key::Slot(y), doc: false } => (mj::SLOT, y as u32, 0),
                        rowcode::Param { key: Key::Const(v), doc: false } => (mj::CONST, 0, v),
                        _ => return None,
                    },
                    // The slot itself, bound before the atom.
                    None => (mj::SLOT, x as u32, 0),
                },
            };
            (b.key_kind[k], b.key_slot[k], b.key_const[k]) = (kind, slot, v);
        }
        b.nkeys = keys.len() as u32;
        for (k, &(a, c)) in tests.iter().enumerate() {
            b.test_a[k] = a as u32;
            b.test_b[k] = c as u32;
        }
        b.ntests = tests.len() as u32;
        out.push((rel.clone(), keys.iter().map(|&(c, _)| c).collect(), b));
    }
    Some(out)
}

/// `j`'s device plan, or the step the device cannot run. `own_texts`: the component's own columns whose values are
/// arena texts (decision 0307: a `shortlex_min` relation's value, made by its rules' rounds into one arena; decision
/// 0659: a recursive set head's column its rules make texts into), as (relation, column); `head`, `j`'s head relation:
/// a name its head puts in one of those columns is copied into the arena, so every value of the column is a made text.
pub(in crate::code_rule_dsl) fn compile(j: &JoinRule, spec: &str, own_texts: &[(usize, usize)], own_syms: &[(usize, usize)], head: usize) -> Result<Plan, String> {
    let mut bound = vec![false; j.nslots];
    // Where each slot's value came from: a column of an input relation (a text test's terms are its symbols).
    let mut origin: Vec<Option<(Arc<InRel>, usize)>> = vec![None; j.nslots];
    // Where a slot's value came from when it is a column of the component's own relation (relation, column): with
    // `origin`, what bounds a head column's values (`Plan::head_from`).
    let mut own_origin: Vec<Option<(usize, usize)>> = vec![None; j.nslots];
    // Slots a `let` filled with a constant (a text stage reads the constant).
    let mut known: HashMap<usize, i64> = HashMap::new();
    BINDER.with_borrow_mut(|b| {
        b.clear();
        b.resize(j.nslots, "nothing");
        let mut seen = vec![false; j.nslots];
        for st in &j.steps {
            for x in 0..j.nslots {
                if !seen[x] && binds_slot(st, x) {
                    seen[x] = true;
                    b[x] = match st {
                        Step::Atom { src: Src::In(..), .. } => "an input relation's atom",
                        Step::Atom { .. } => "an own relation's atom",
                        other => step_name(other),
                    };
                }
            }
        }
    });
    ARENA.with_borrow_mut(|a| a.clear());
    NODE_TEXT_OF.with_borrow_mut(Vec::clear);
    OWN_SYMS.with_borrow_mut(|a| a.clear());
    // Slots whose texts are text functions of an input column's symbols, made once per symbol: the column, the slot
    // that bound the symbol, and the functions.
    // `cat`s held back, by the slot they bind: each read only by an `eq` or `ne` after, which compares names.
    let mut deferred: HashMap<usize, (Key, Key, u32)> = HashMap::new();
    // The binding of the long-text nodes a node's text is read through (`Step::Func`'s `texts`).
    let mut nodes: Option<Arc<super::NodeTexts>> = None;
    // The arena texts kept in the rolling cache: by slot, the source symbol's slot and the chain of functions.
    let mut kept_texts: HashMap<usize, (usize, String)> = HashMap::new();
    // Slots past the rule's own: texts the device makes that no step binds (a compared cat's).
    let mut extra = j.nslots;
    let mut stages = Vec::new();
    let mut i = 0;
    while i < j.steps.len() {
        let step = &j.steps[i];
        // The rest of the body as one witness per binding, where it takes that shape (decision 0277).
        // Not where an atom is keyed by a made text, which it compares as a text (below), not by value.
        let made_key = |s: &Step| matches!(s, Step::Atom { keys, .. } if keys.iter().any(|(_, k)| matches!(k, Key::Slot(x) if is_arena(*x) || deferred.contains_key(x))));
        if matches!(step, Step::Atom { .. }) && !j.steps[i..].iter().any(made_key) && let Some(w) = witness_stage(j, i, &bound) {
            stages.push(w);
            i = j.steps.len();
            continue;
        }
        match step {
            Step::Unused { .. } => {
                stages.push(PStage { first: i, span: 1, kind: Kind::Pass, desc: mj::Stage::default(), npassed: 0 });
                i += 1;
            }
            Step::Atom { src: Src::In(rel, _), neg, keys, binds, tests }
                if binds.is_empty()
                    && tests.is_empty()
                    && matches!(keys.as_slice(), [(0, Key::Slot(x))] if origin.get(*x).cloned().flatten().is_some())
                    && j.bound(rel).view.as_ref().and_then(|v| v.src.text_matcher()).is_some() =>
            {
                // A text test's relation (`strtest_k(s)`, decision 0037) keyed by a symbol an input relation's column
                // bound: the symbol tested by the test's automaton where its bytes lie, its verdict kept in the
                // store's rolling cache, as a `Step::Test` is (decision 0478 step 2d). Its rows are never read: they
                // are every string of the batch that passes, and making them tests every string and makes every
                // document of the batch.
                let [(_, Key::Slot(x))] = keys.as_slice() else { unreachable!("keyed by one slot") };
                let m = j.bound(rel).view.as_ref().and_then(|v| v.src.text_matcher()).expect("a text test's matcher");
                let table = crate::code_rule_dsl::text::table::table(m.plans()).map_err(|e| format!("the text test {rel:?} has no device form: {e}"))?;
                let test = crate::code_rule_dsl::text::table::test_id(m.plans()).ok_or("the automata block's index is full")?;
                let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
                d.agg = [mj::ROW_VERDICT | u32::from(!*neg) << 8, 0];
                d.nkeys = 1;
                d.key_kind[0] = 1;
                d.key_slot[0] = *x as u32;
                stages.push(PStage { first: i, span: 1, kind: Kind::Verdict { table, test }, desc: d, npassed: 0 });
                i += 1;
            }
            Step::Atom { src, neg, keys, binds: atom_binds, tests } => {
                let own = match src {
                    Src::In(rel, _) => {
                        readable(j.bound(rel), keys.len())?;
                        None
                    }
                    Src::Delta(r) => Some((*r, true)),
                    // Probed by two keys or more (`Src::FullMulti`): its live index of those columns, as one key's.
                    Src::Full(r) | Src::FullMulti(r, _) => Some((*r, false)),
                };
                if keys.len() > mj::MAX_KEYS || tests.len() > mj::MAX_TESTS || atom_binds.len() > mj::MAX_BINDS {
                    return Err("an atom with more keys, tests or binds than a stage holds".into());
                }
                // An own column of arena texts (decision 0307) is read as the binding's text, never matched by value:
                // one text made in two rounds has two values. Keyed by a value besides other keys, the column is bound
                // into a slot of its own (past the rule's slots), an arena text, and compared with the value as texts
                // (`TEXTOP`) after the probe by the other keys.
                let mut own_compared: Vec<(usize, Key)> = Vec::new();
                let mut unfused = false;
                let mut text_keyed: Vec<(usize, usize)> = Vec::new();
                if let Some((rel, _)) = own && own_texts.iter().any(|&(r, _)| r == rel) {
                    let text = |c: usize| own_texts.contains(&(rel, c));
                    let other_keys = keys.iter().filter(|&&(c, _)| !text(c)).count();
                    if keys.iter().any(|&(c, _)| text(c)) && other_keys == 0 {
                        return Err("a made text across rounds as an own relation's only key (decision 0307: read only as a text)".into());
                    }
                    if tests.iter().any(|&(a, b)| text(a) || text(b)) || fused_at(j, i).is_some() && keys.iter().any(|&(c, _)| text(c)) || *neg && keys.iter().any(|&(c, _)| text(c)) {
                        return Err("a made text across rounds tested, or matched in a negated or fused atom (decision 0307: read only as a text)".into());
                    }
                    // Bound by a fused atom, the text is read by its own steps after the atom's, not in the fused
                    // program (which reads its columns as values).
                    unfused = atom_binds.iter().any(|&(c, _)| text(c));
                    for &(_, s) in atom_binds.iter().filter(|&&(c, _)| text(c)) {
                        ARENA.with_borrow_mut(|x| x.push(s));
                    }
                    for &(c, k) in keys.iter().filter(|&&(c, _)| text(c)) {
                        let tmp = extra;
                        extra += 1;
                        ARENA.with_borrow_mut(|x| x.push(tmp));
                        text_keyed.push((c, tmp));
                        own_compared.push((tmp, k));
                    }
                }
                let keys: Vec<(usize, Key)> = keys.iter().copied().filter(|&(c, _)| !text_keyed.iter().any(|&(t, _)| t == c)).collect();
                // A made text as a key (an arena text, a held cat's): no symbol names it yet, so the relation is
                // probed by its other keys, that column bound into a slot of its own (past the rule's slots), and
                // compared with the text as texts (`TEXTOP`). Symbols are interned once, so at most one row of a
                // binding's passes, as the probe by value would have passed it.
                let by_text: Vec<(usize, usize)> = keys.iter().filter_map(|&(c, k)| match k {
                    Key::Slot(x) if is_arena(x) || deferred.contains_key(&x) => Some((c, x)),
                    _ => None,
                }).collect();
                let mut keys: Vec<(usize, Key)> = keys.iter().copied().filter(|&(c, _)| !by_text.iter().any(|&(t, _)| t == c)).collect();
                let mut atom_binds: Vec<(usize, usize)> = atom_binds.iter().copied().chain(text_keyed.iter().copied()).collect();
                if atom_binds.len() > mj::MAX_BINDS {
                    return Err("an atom with more keys, tests or binds than a stage holds".into());
                }
                let mut compared = None;
                match by_text[..] {
                    [] => {}
                    [_] => {
                        if *neg && own.is_some() {
                            return Err("a made text as a negated own atom's key has no device form".into());
                        }
                        if !*neg && own.is_some() || !own_compared.is_empty() {
                            return Err("a made text as a key of the component's own relation has no device form".into());
                        }
                    }
                    _ => return Err("an atom keyed by several made texts has no device form".into()),
                }
                match by_text[..] {
                    [(c, x)] if keys.is_empty() || *neg => {
                        // A made text as the atom's only key: the atom it is, found by its hash in the atoms
                        // directory (`ROW_FIND`, decision 0666) into a slot of its own (a stage that counts no step),
                        // and no row where none is: an input relation's column holds atoms, so a text no atom is is in
                        // no row of it, as the CPU's probe by its interned value finds none. The atom is then probed
                        // by that value. A negated atom's (beside its other keys too): a text no atom is keeps its
                        // binding (`ROW_FIND_NONE`, value -1, in no row), and the negation passes it.
                        let tmp = extra;
                        extra += 1;
                        stages.push(find_stage(i, tmp, Key::Slot(x), *neg, &deferred, &origin, &known)?);
                        if tmp >= bound.len() {
                            bound.resize(tmp + 1, false);
                        }
                        bound[tmp] = true;
                        keys.push((c, Key::Slot(tmp)));
                    }
                    [(c, x)] => {
                        if atom_binds.len() >= mj::MAX_BINDS {
                            return Err("an atom with more keys, tests or binds than a stage holds".into());
                        }
                        extra += 1;
                        atom_binds.push((c, extra - 1));
                        compared = Some((extra - 1, x));
                    }
                    _ => {}
                }
                let mut d = mj::Stage { mode: if *neg { mj::ANTI } else if atom_binds.is_empty() { mj::SEMI } else { mj::JOIN }, ..mj::Stage::default() };
                let fused_ok = compared.is_none() && own_compared.is_empty() && !unfused;
                for (k, &(c, key)) in keys.iter().enumerate() {
                    d.key_rcol[k] = c as u32;
                    match key {
                        Key::Slot(s) => { d.key_kind[k] = mj::SLOT; d.key_slot[k] = s as u32; }
                        Key::Const(v) => { d.key_kind[k] = mj::CONST; d.key_const[k] = v; }
                    }
                }
                d.nkeys = keys.len() as u32;
                for (k, &(a, b)) in tests.iter().enumerate() {
                    d.test_a[k] = a as u32;
                    d.test_b[k] = b as u32;
                }
                d.ntests = tests.len() as u32;
                range_of(j, i, &mut d)?;
                let mut span = 1;
                let mut npassed = 0;
                // The calls after it computed in the stage (`device_call`), where the CPU's fusion takes the atom.
                let over_view = matches!(src, Src::In(rel, _) if j.bound(rel).view.is_some());
                // And its one-row lookups and tests found in the stage (`look_blocks`), as the CPU's fusion finds them.
                let after = &j.steps[i + 1..];
                // A node's text its head reads, made in the stage where no round of the component makes texts one
                // value a content (decision 0659's canonical arena, a copy stage's).
                let made = own_texts.is_empty() && own.is_none();
                let calls = |s: &Step| device_call(j, s, over_view, nodes.as_ref(), &deferred, made);
                let calling = match (j.fused_at(i), &j.steps[i]) {
                    (Some(_), Step::Atom { binds, .. }) => {
                        // Only an input's atom carries its lookups' blocks (`Kind::Atom::looks`): an own relation's
                        // stage (`Kind::Own`) leaves its tests to their own stages.
                        let plain = &j.plain.steps[i + 1..];
                        let looking = own.is_none().then(|| rowcode::fused_looking(binds, plain, j.lookups.get(i + 1..).unwrap_or(&[]), &|at| calls(&after[at]), mj::WITNESS_PROBES)
                            .filter(|f| !f.tests.is_empty())
                            .and_then(|f| Some((look_blocks(j, &f, after)?, f)))).flatten();
                        looking.or_else(|| rowcode::fused_calling(binds, plain, &|at| calls(&after[at])).filter(|f| !f.calls.is_empty()).map(|f| (Vec::new(), f)))
                    }
                    _ => None,
                };
                let (looks, calling) = match calling {
                    Some((looks, f)) => (looks, Some(f)),
                    None => (Vec::new(), None),
                };
                let mut looks = Some(looks);
                match calling.map(std::borrow::Cow::Owned).or_else(|| fused_at(j, i)) {
                    Some(f) if d.mode == mj::JOIN && fused_ok => {
                        program(&mut d, &f, mj::RIGHT, &j.steps[i + 1..])?;
                        d.nlooks = f.tests.len() as u32;
                        // A slot a lookup binds came from its relation's column, as an atom's does.
                        for &(x, b) in &f.binds {
                            if let rowcode::Bind::Column(w) = b
                                && let rowcode::Word::Look(t, c) = f.columns[w]
                                && let Some((rel, _, _)) = looks.as_ref().and_then(|l| l.get(t))
                            {
                                if x >= origin.len() {
                                    origin.resize(x + 1, None);
                                }
                                origin[x] = Some((rel.clone(), c));
                            }
                        }
                        call_nodes(j, &f, &j.steps[i + 1..], &mut nodes);
                        binds(&mut d, &f, false);
                        for &(s, _) in &f.binds { bound[s] = true; }
                        span += f.steps;
                        npassed = f.steps;
                    }
                    _ => {
                        for (k, &(c, s)) in atom_binds.iter().enumerate() {
                            d.bind_slot[k] = s as u32;
                            d.bind_kind[k] = mj::BIND_RIGHT;
                            d.bind_idx[k] = c as u32;
                            if s >= bound.len() {
                                bound.resize(s + 1, false);
                            }
                            bound[s] = true;
                        }
                        d.nbinds = atom_binds.len() as u32;
                    }
                }
                if !*neg {
                    for &(c, s) in atom_binds.iter() {
                        if s >= origin.len() {
                            origin.resize(s + 1, None);
                        }
                        origin[s] = match src { Src::In(rel, _) => Some((j.bound(rel).clone(), c)), _ => None };
                        if s >= own_origin.len() {
                            own_origin.resize(s + 1, None);
                        }
                        own_origin[s] = match src { Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => Some((*r, c)), Src::In(..) => None };
                        if own_origin[s].is_some_and(|at| own_syms.contains(&at)) && !is_arena(s) {
                            OWN_SYMS.with_borrow_mut(|a| a.push(s));
                        }
                    }
                }
                let cols = keys.iter().map(|&(c, _)| c).collect();
                let kind = match (own, src) {
                    // A stage that reads lookups reads their blocks, which only an input's atom holds.
                    (Some(_), _) if d.nlooks > 0 => return Err(format!("step {i}: an own relation's stage with {} lookups, which it holds no blocks for", d.nlooks)),
                    (Some((rel, delta)), _) => Kind::Own { rel, delta, cols },
                    (None, Src::In(rel, _)) => Kind::Atom { rel: j.bound(rel).clone(), cols, looks: if d.nlooks > 0 { looks.take().unwrap_or_default() } else { Vec::new() } },
                    (None, _) => unreachable!("an own source has its relation"),
                };
                if let Some((tmp, x)) = compared {
                    // The step counted once, by its comparison.
                    stages.push(PStage { first: i, span: 0, kind, desc: d, npassed: 0 });
                    stages.push(textop(i, mj::TEXT_EQ, true, Key::Slot(tmp), Key::Slot(x), &deferred, &origin, &known)?);
                } else if !own_compared.is_empty() {
                    // The step counted once, by its last comparison.
                    stages.push(PStage { first: i, span: 0, kind, desc: d, npassed: 0 });
                    let last = own_compared.len() - 1;
                    for (n, &(tmp, k)) in own_compared.iter().enumerate() {
                        let mut t = textop(i, mj::TEXT_EQ, true, Key::Slot(tmp), k, &deferred, &origin, &known)?;
                        if n < last {
                            t.span = 0;
                        }
                        stages.push(t);
                    }
                } else {
                    stages.push(PStage { first: i, span, kind, desc: d, npassed });
                }
                i += span;
            }
            // A min or max bounded by its probe (decision 0511): the device has no fold that reads the bound, so the
            // stratum stays on the CPU. Folding it as a plain min or max gave the group's extreme past the bound.
            Step::Scalar { bound: Some(_), .. } => return Err("an aggregate bounded by its probe (decision 0511)".into()),
            Step::Scalar { src, keys, tests, col, kind, out, bind, .. } => {
                // An aggregate: each binding's matching rows folded where they lie, in the relation's sort by the
                // keys (one row out per binding with a value). A sum past 64 bits is refused at run time.
                use crate::code_rule_dsl::logic::analysis::scalars::Kind as K;
                let fold = match kind {
                    K::Count => mj::AGG_COUNT,
                    K::Sum => mj::AGG_SUM,
                    K::Min => mj::AGG_MIN,
                    K::Max => mj::AGG_MAX,
                    #[allow(unreachable_patterns)]
                    _ => return Err("an aggregate the device does not fold".into()),
                };
                if keys.len() > mj::MAX_KEYS || tests.len() > mj::MAX_TESTS {
                    return Err("an aggregate with more keys or tests than a stage holds".into());
                }
                let mut d = mj::Stage { mode: mj::AGG, ..mj::Stage::default() };
                for (k, &(c, key)) in keys.iter().enumerate() {
                    d.key_rcol[k] = c as u32;
                    match key {
                        Key::Slot(s) => { d.key_kind[k] = mj::SLOT; d.key_slot[k] = s as u32; }
                        Key::Const(v) => { d.key_kind[k] = mj::CONST; d.key_const[k] = v; }
                    }
                }
                d.nkeys = keys.len() as u32;
                for (k, &(a, b)) in tests.iter().enumerate() {
                    d.test_a[k] = a as u32;
                    d.test_b[k] = b as u32;
                }
                d.ntests = tests.len() as u32;
                d.agg = [fold | (u32::from(*bind) << 8), col.map_or(mj::NONE, |c| c as u32)];
                d.bind_slot[0] = *out as u32;
                if *bind {
                    if *out >= bound.len() {
                        bound.resize(*out + 1, false);
                    }
                    bound[*out] = true;
                }
                let cols = keys.iter().map(|&(c, _)| c).collect();
                let kind = match src {
                    Src::In(rel, _) => {
                        let rel = j.bound(rel);
                        readable(rel, keys.len())?;
                        Kind::Atom { rel: rel.clone(), cols, looks: Vec::new() }
                    }
                    Src::Delta(r) => Kind::Own { rel: *r, delta: true, cols },
                    Src::Full(r) | Src::FullMulti(r, _) => Kind::Own { rel: *r, delta: false, cols },
                };
                stages.push(PStage { first: i, span: 1, kind, desc: d, npassed: 0 });
                i += 1;
            }
            Step::StrJoin { src, keys, tests, x, by, sep, out, bind } => {
                // A string join (decision 0661): each binding's matching rows of `src`, found as an aggregate's are,
                // their names joined in the order of one number column into the arena, a SIMD group a binding
                // (`mj::ROW_STRJOIN`). A name ordered by its text, or past a group's lanes, is the host's at run time.
                if !*bind {
                    return Err("a string join's value tested (not bound) has no device form".into());
                }
                if !x.1 {
                    return Err("a string join of numbers has no device form".into());
                }
                if by.len() + 1 > mj::STRJOIN_COLS {
                    return Err("a string join ordered by more columns than a stage holds".into());
                }
                if keys.len() > mj::MAX_KEYS || tests.len() > mj::MAX_TESTS {
                    return Err("a string join with more keys or tests than a stage holds".into());
                }
                let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
                for (k, &(c, key)) in keys.iter().enumerate() {
                    d.key_rcol[k] = c as u32;
                    match key {
                        Key::Slot(s) => { d.key_kind[k] = mj::SLOT; d.key_slot[k] = s as u32; }
                        Key::Const(v) => { d.key_kind[k] = mj::CONST; d.key_const[k] = v; }
                    }
                }
                d.nkeys = keys.len() as u32;
                for (k, &(a, b)) in tests.iter().enumerate() {
                    d.test_a[k] = a as u32;
                    d.test_b[k] = b as u32;
                }
                d.ntests = tests.len() as u32;
                // Column 0 its x, then its `by` columns in order; `agg[1]` bit c: column c holds symbols (ordered by
                // their names' bytes), else numbers (by value).
                (d.col_kind[0], d.col_idx[0]) = (mj::RIGHT, x.0 as u32);
                let mut syms = u32::from(x.1);
                for (k, &(c, sym)) in by.iter().enumerate() {
                    (d.col_kind[1 + k], d.col_idx[1 + k]) = (mj::RIGHT, c as u32);
                    syms |= u32::from(sym) << (1 + k);
                }
                d.ncols = 1 + by.len() as u32;
                d.par_const[0] = *sep;
                d.agg = [mj::ROW_STRJOIN, syms];
                d.bind_slot[0] = *out as u32;
                if *out >= bound.len() {
                    bound.resize(*out + 1, false);
                }
                bound[*out] = true;
                ARENA.with_borrow_mut(|a| a.push(*out));
                let cols = keys.iter().map(|&(c, _)| c).collect();
                let kind = match src {
                    Src::In(rel, _) => {
                        readable(j.bound(rel), keys.len())?;
                        Kind::Atom { rel: j.bound(rel).clone(), cols, looks: Vec::new() }
                    }
                    Src::Delta(r) => Kind::Own { rel: *r, delta: true, cols },
                    Src::Full(r) | Src::FullMulti(r, _) => Kind::Own { rel: *r, delta: false, cols },
                };
                stages.push(PStage { first: i, span: 1, kind, desc: d, npassed: 0 });
                i += 1;
            }
            Step::Test { op, s, p, want, .. }
                if literal_test(op).is_some() && (matches!(p, Key::Slot(_)) || [s, p].iter().any(|k| matches!(k, Key::Slot(x) if deferred.contains_key(x) || is_arena(*x)))) =>
            {
                // A literal test whose pattern is bound (or a cat's text): the two texts compared on the device a
                // word at a time, pairwise, as `strings::test` does: a constant set split into its members, a bound
                // pattern holding the set separator refused (`TEXT_BOUND`: no set).
                let bound = if matches!(p, Key::Slot(_)) { mj::TEXT_BOUND } else { 0 };
                let op = literal_test(op).expect("a literal test") | mj::TEXT_SPLIT | bound;
                stages.push(textop(i, op, *want, *p, *s, &deferred, &origin, &known)?);
                i += 1;
            }
            Step::Test { op, s: Key::Slot(x), matcher, want, .. } if is_arena(*x) || deferred.contains_key(x) => {
                // A text test by automaton of a made text (an arena text, a held cat's): its table walked per row, a
                // SIMD group a row, 32 bytes at a time (`ROWTEXT`).
                let Some(m) = matcher.as_ref().map(|h| j.bound(h)) else { return Err(format!("the text test @{op} of a pattern that is not a constant has no device form")) };
                let table = crate::code_rule_dsl::text::table::table(m.plans()).map_err(|e| format!("the text test @{op} has no device form: {e}"))?;
                let key = m.plans().iter().map(|p| p.key.0.as_str()).collect::<Vec<_>>().join(",");
                stages.push(row_stage(i, mj::ROW_TEST | u32::from(*want) << 8, Key::Slot(*x), Key::Slot(*x), RowAuto::Test { table, key }, &deferred, &origin, &known)?);
                i += 1;
            }
            Step::Test { op, s, matcher, want, .. } => {
                // A text test with constant patterns, of a slot an input relation's column bound (a symbol): its
                // verdict read from the store's one rolling cache, else made by the test's automaton over the symbol's
                // bytes where the atoms blocks hold them, and kept there (decision 0478 step 2d).
                let Some(m) = matcher.as_ref().map(|h| j.bound(h)) else { return Err(format!("the text test @{op} of a pattern that is not a constant has no device form")) };
                let Key::Slot(x) = *s else { return Err(format!("the text test @{op} of a constant has no device form")) };
                if origin.get(x).cloned().flatten().is_none() {
                    return Err(format!("the text test @{op} of a slot no input relation's column bound has no device form"));
                }
                let table = crate::code_rule_dsl::text::table::table(m.plans()).map_err(|e| format!("the text test @{op} has no device form: {e}"))?;
                let test = crate::code_rule_dsl::text::table::test_id(m.plans()).ok_or("the automata block's index is full")?;
                let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
                d.agg = [mj::ROW_VERDICT | u32::from(*want) << 8, 0];
                d.nkeys = 1;
                d.key_kind[0] = 1;
                d.key_slot[0] = x as u32;
                stages.push(PStage { first: i, span: 1, kind: Kind::Verdict { table, test }, desc: d, npassed: 0 });
                i += 1;
            }
            Step::Let { .. } | Step::DocOf { bind: true, .. } => {
                // Consecutive binds of slots: one map, each bind reading the slots as the ones before it left them.
                let mut d = mj::Stage::default();
                let mut n = 0;
                while let Some(s) = j.steps.get(i + n) {
                    let (out, src, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n: src, bind: true } => (out, src, true),
                        _ => break,
                    };
                    if n == mj::MAX_BINDS {
                        break;
                    }
                    d.bind_slot[n] = out as u32;
                    d.bind_idx[n] = n as u32;
                    match src {
                        Key::Slot(x) => {
                            d.bind_kind[n] = mj::BIND_COLUMN;
                            d.col_kind[n] = mj::LEFT;
                            d.col_idx[n] = x as u32;
                            d.col_doc[n] = u32::from(doc);
                        }
                        Key::Const(c) => {
                            d.bind_kind[n] = mj::BIND_PARAM;
                            d.par_kind[n] = mj::CONST;
                            d.par_const[n] = c;
                            d.par_doc[n] = u32::from(doc);
                        }
                    }
                    bound[out] = true;
                    if out >= origin.len() {
                        origin.resize(out + 1, None);
                    }
                    origin[out] = match (doc, src) { (false, Key::Slot(x)) => origin.get(x).cloned().flatten(), _ => None };
                    if out >= own_origin.len() {
                        own_origin.resize(out + 1, None);
                    }
                    own_origin[out] = match (doc, src) { (false, Key::Slot(x)) => own_origin.get(x).copied().flatten(), _ => None };
                    if matches!(src, Key::Slot(x) if is_arena(x)) {
                        if doc {
                            return Err("a document of an arena text has no device form".into());
                        }
                        ARENA.with_borrow_mut(|a| a.push(out));
                    }
                    match (doc, src) {
                        (false, Key::Const(c)) => known.insert(out, c),
                        (false, Key::Slot(x)) => known.get(&x).copied().and_then(|c| known.insert(out, c)),
                        _ => known.remove(&out),
                    };
                    n += 1;
                }
                d.nbinds = n as u32;
                stages.push(PStage { first: i, span: n, kind: Kind::Map, desc: d, npassed: 0 });
                i += n;
            }
            _ if joined(step).is_some() => {
                let (out, a, b, bind, form) = joined(step).expect("a joined text");
                // A text made of two names. Read only by comparisons (`eq`, `ne`, literal tests, `str_cmp`,
                // `strlen`), it is held: compared where it is read, from its parts. Read by the head or a text
                // function, it is made into the batch's arena (`TEXTFN_COPY`), as a text function's text is. Bound
                // already, it is that comparison here.
                let later: Vec<&Step> = j.steps[i + 1..].iter().filter(|s| mentions(s, out)).collect();
                let in_head = j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == out));
                let in_head_cat = j.out.iter().any(|t| matches!(*t, Term::Cat(x, y) if x == out || y == out));
                let made = [a, b].iter().any(|k| matches!(k, Key::Slot(s) if deferred.contains_key(s) || is_arena(*s)));
                // Bound and read only as positive atoms' keys (`PROBE_OUT`): the atom the text is (`ROW_FIND`), as a
                // text function's.
                let finds = bind && j.probes.get(i).is_some_and(|p| p & super::PROBE_OUT != 0);
                // Read as its parts: comparisons, and what reads a text a SIMD group a row (`ROWTEXT`: a text test by
                // automaton, a regex's replacement, a cat).
                let compares = |s: &&Step| held_reader(s, out);
                if made && !bind {
                    // A cat of a made text compared with a bound slot: made per row into the arena in a slot of its
                    // own (a stage that counts no step), then compared with it as texts (`TEXTOP`).
                    let tmp = extra;
                    extra += 1;
                    let op = if form == mj::CAT_PLAIN { mj::ROW_CONCAT } else { mj::ROW_CAT };
                    let mut st = row_stage(i, op, a, b, RowAuto::None, &deferred, &origin, &known)?;
                    st.desc.bind_slot[0] = tmp as u32;
                    st.span = 0;
                    stages.push(st);
                    if tmp >= bound.len() {
                        bound.resize(tmp + 1, false);
                    }
                    bound[tmp] = true;
                    ARENA.with_borrow_mut(|x| x.push(tmp));
                    stages.push(textop(i, mj::TEXT_EQ, true, Key::Slot(tmp), Key::Slot(out), &deferred, &origin, &known)?);
                } else if made {
                    // A cat of a made text (an arena text, a held cat's): made per row into the arena, a SIMD group a
                    // row (`ROWTEXT`). Read by a head's cat, that cat reads it from the arena.
                    if let Some(s) = later.iter().find(|s| !arena_reader(s, out) && !matches!(s, Step::Atom { neg: false, .. })) {
                        return Err(format!("a cat's text read by {} has no device form", step_name(s)));
                    }
                    let op = if form == mj::CAT_PLAIN { mj::ROW_CONCAT } else { mj::ROW_CAT };
                    let mut st = row_stage(i, op, a, b, RowAuto::None, &deferred, &origin, &known)?;
                    st.desc.bind_slot[0] = out as u32;
                    if finds {
                        st.desc.agg[0] |= mj::ROW_FIND;
                    }
                    stages.push(st);
                    if out >= bound.len() {
                        bound.resize(out + 1, false);
                    }
                    bound[out] = true;
                    if !finds {
                        ARENA.with_borrow_mut(|x| x.push(out));
                    }
                } else if bind && !in_head && !in_head_cat && later.iter().all(compares) {
                    deferred.insert(out, (a, b, form));
                    stages.push(PStage { first: i, span: 1, kind: Kind::Pass, desc: mj::Stage::default(), npassed: 0 });
                } else if bind {
                    if let Some(s) = later.iter().find(|s| !arena_reader(s, out) && !matches!(s, Step::Atom { neg: false, .. })) {
                        return Err(format!("a cat's text read by {} has no device form", step_name(s)));
                    }
                    let mut st = copy_stage(i, out, a, b, form, &origin, &known)?;
                    if finds {
                        st.desc.agg[0] |= mj::ROW_FIND;
                    }
                    stages.push(st);
                    if out >= bound.len() {
                        bound.resize(out + 1, false);
                    }
                    bound[out] = true;
                    if !finds {
                        ARENA.with_borrow_mut(|x| x.push(out));
                    }
                } else {
                    let mut held = HashMap::new();
                    held.insert(usize::MAX, (a, b, form));
                    stages.push(textop(i, mj::TEXT_EQ, true, Key::Slot(usize::MAX), Key::Slot(out), &held, &origin, &known)?);
                }
                i += 1;
            }
            Step::Eq { a, b } | Step::Ne { a, b } if [a, b].iter().any(|k| matches!(k, Key::Slot(s) if deferred.contains_key(s) || is_arena(*s))) => {
                stages.push(textop(i, mj::TEXT_EQ, matches!(step, Step::Eq { .. }), *a, *b, &deferred, &origin, &known)?);
                i += 1;
            }
            _ if matches!(step, Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { bind: false, .. } | Step::In { .. })
                || device_call(j, step, false, nodes.as_ref(), &deferred, false) =>
            {
                // The filters over the bindings: the row program `rowcode` makes for an atom's, with every slot
                // bound so far a column of its own, and the calls among them (`device_call`). A stage that takes no
                // program (a semi-join's) leaves its calls to one, which starts at the first (the arm below).
                let slots: Vec<(usize, usize)> = (0..bound.len()).filter(|&s| bound[s] && !deferred.contains_key(&s)).map(|s| (s, s)).collect();
                // Up to the first step that reads a held cat's text (its own stage).
                let stop = (i..j.steps.len())
                    .find(|&k| deferred.keys().copied().chain(ARENA.with_borrow(Clone::clone)).any(|x| mentions(&j.steps[k], x)))
                    .unwrap_or(j.steps.len());
                // With the calls after them the stage computes (`device_call`): its rows are bindings, no view's.
                let fused = rowcode::fused_calling(&slots, &j.plain.steps[i..stop], &|at| device_call(j, &j.steps[i + at], false, nodes.as_ref(), &deferred, false));
                let Some(f) = fused else { return Err(format!("{} has no device form", step_name(step))) };
                let mut d = mj::Stage { mode: mj::FILTER, ..mj::Stage::default() };
                program(&mut d, &f, mj::LEFT, &j.steps[i..stop])?;
                call_nodes(j, &f, &j.steps[i..stop], &mut nodes);
                binds(&mut d, &f, true);
                for &(s, _) in &f.binds { bound[s] = true; }
                stages.push(PStage { first: i, span: f.steps, kind: Kind::Filter, desc: d, npassed: f.steps });
                i += f.steps;
            }
            Step::Func { name, args, out, bind: true, .. } if matches!(caps::device_fn(name), Some(caps::DeviceFn::Names { .. })) => {
                // A function of names: the order of two (compared a word of eight bytes at a time) or one's
                // characters, their texts those of the columns that bound the slots (and the constants').
                let Some(caps::DeviceFn::Names { f, .. }) = caps::device_fn(name) else { unreachable!("a function of names") };
                let f = match f { caps::Names::Cmp => mj::NAMES_CMP, caps::Names::Len => mj::NAMES_LEN, caps::Names::Instr => mj::NAMES_INSTR };
                let y = args.get(1).copied().unwrap_or(args[0]);
                let mut st = text_stage(mj::STRCMP, i, f, args[0], y, &deferred, &origin, &known)?;
                st.desc.bind_slot[0] = *out as u32;
                if *out >= bound.len() {
                    bound.resize(*out + 1, false);
                }
                bound[*out] = true;
                stages.push(st);
                i += 1;
            }
            Step::Func { name, args, out, bind: true, .. } if matches!(name.as_str(), "replace_all" | "rx_replace") && args.len() == 3 && matches!(args[0], Key::Slot(_)) => {
                // A regex's replacement in a symbol's text (read in place, decision 0478 step 2e) or a made text (an
                // arena text, a held cat's): per row, a SIMD group a row, 32 bytes at a time (`ROWTEXT`), into the
                // arena.
                let konst = |k: Key| match k {
                    Key::Const(c) => Some(c),
                    Key::Slot(x) => known.get(&x).copied(),
                };
                let (Some(pattern), Some(with)) = (konst(args[1]), konst(args[2])) else {
                    return Err(format!("the function {name} of a regex or replacement that is not a constant has no device form"));
                };
                let later: Vec<&Step> = j.steps[i + 1..].iter().filter(|s| mentions(s, *out)).collect();
                if let Some(s) = later.iter().find(|s| !arena_reader(s, *out)) {
                    return Err(format!("the function {name}'s text read by {} has no device form", step_name(s)));
                }
                let mut st = row_stage(i, mj::ROW_REPLACE, args[0], Key::Const(with), RowAuto::Replace { pattern, with }, &deferred, &origin, &known)?;
                st.desc.bind_slot[0] = *out as u32;
                if let Some((id, chain)) = keep_text(&mut st.desc, args[0], Some(rerail_blocks::vector![pattern, with]), name, &origin, &kept_texts) {
                    st.kind = Kind::RowText { auto: RowAuto::Replace { pattern, with }, kept: id, nodes: None };
                    kept_texts.insert(*out, chain);
                }
                stages.push(st);
                if *out >= bound.len() {
                    bound.resize(*out + 1, false);
                }
                bound[*out] = true;
                ARENA.with_borrow_mut(|a| a.push(*out));
                i += 1;
            }
            Step::Func { name, .. } if matches!(name.as_str(), "replace_all" | "rx_replace") => {
                return Err(format!("the function {name} of a constant text, or of a regex or replacement not a constant, has no device form"));
            }
            Step::Func { name, args, out, bind, texts, .. } if name.as_str() == "rr_node_text_any" => {
                // A node's text: its numbered node's span of its document's source, read where both lie through the
                // batch's node view (`mj::OPND_NODE`, decision 0353), never made where it is only compared. Held
                // (`deferred`, as a cat's parts are) and read as an operand by each comparison, text test, text
                // function and cat after; made into the arena (`TEXTFN_COPY` of it) only where the head or an
                // atom's key reads it (its atom then, `ROW_FIND`, where it is a positive atom's key alone).
                let (Some(h), [Key::Slot(n)]) = (texts.as_ref(), &args[..]) else { return Err(format!("the function {name} of no node slot, or with no node reads bound")) };
                let n = *n;
                if !bound.get(n).copied().unwrap_or(false) || is_arena(n) || deferred.contains_key(&n) {
                    return Err(format!("the function {name} of a slot no node is bound in"));
                }
                let h = j.bound(h).clone();
                if nodes.as_ref().is_some_and(|b| !same_nodes(b, &h)) {
                    return Err(format!("the function {name} through two bindings of the long-text nodes"));
                }
                nodes = Some(h);
                let held = (Key::Slot(n), Key::Slot(n), mj::NODE_TEXT);
                let later: Vec<&Step> = j.steps[i + 1..].iter().filter(|s| mentions(s, *out)).collect();
                let in_head = j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == *out) || matches!(*t, Term::Cat(x, y) if x == *out || y == *out));
                let finds = *bind && j.probes.get(i).is_some_and(|p| p & super::PROBE_OUT != 0);
                // Read where it is: by the readers of a held cat's text, and a text function of it.
                let reads_held = |s: &&Step| {
                    held_reader(s, *out)
                        || matches!(s, Step::Func { name, args, bind: true, .. } if text_function(name).is_some_and(|(_, nt, _)| nt > 0) && matches!(args.first(), Some(Key::Slot(x)) if x == out) && !args[1..].iter().any(|a| matches!(a, Key::Slot(x) if x == out)))
                };
                if !*bind {
                    // Compared with its bound slot, as texts.
                    let mut one = HashMap::new();
                    one.insert(usize::MAX, held);
                    stages.push(textop(i, mj::TEXT_EQ, true, Key::Slot(usize::MAX), Key::Slot(*out), &one, &origin, &known)?);
                } else if !in_head && !finds && later.iter().all(reads_held) {
                    deferred.insert(*out, held);
                    stages.push(PStage { first: i, span: 1, kind: Kind::Pass, desc: mj::Stage::default(), npassed: 0 });
                } else {
                    if let Some(s) = later.iter().find(|s| !arena_reader(s, *out) && !matches!(s, Step::Atom { .. })) {
                        return Err(format!("the function {name}'s text read by {} has no device form", step_name(s)));
                    }
                    let mut st = copy_stage(i, *out, Key::Slot(n), Key::Slot(n), mj::NODE_TEXT, &origin, &known)?;
                    if finds {
                        st.desc.agg[0] |= mj::ROW_FIND;
                    }
                    stages.push(st);
                    if *out >= bound.len() {
                        bound.resize(*out + 1, false);
                    }
                    bound[*out] = true;
                    if !finds {
                        ARENA.with_borrow_mut(|a| a.push(*out));
                        NODE_TEXT_OF.with_borrow_mut(|t| t.push((*out, n, false)));
                    }
                }
                i += 1;
            }
            Step::Func { name, args, out, bind, texts, .. } if text_function(name).is_some() => {
                // A text function: its text made into the batch's arena (or a range of its argument's), its value
                // where the text is. Read by text tests, `str_cmp`, `strlen`, other text functions and the head (as a
                // symbol), as a held cat's text is. Compared with a bound slot (not bound), it is made into a slot of
                // its own (past the rule's slots, a stage that counts no step), then compared with it as texts
                // (`TEXTOP`), as a cat of a made text is.
                let (f, ntexts, nnums) = text_function(name).expect("a text function");
                if args.len() != ntexts + nnums {
                    return Err(format!("the function {name} of {} arguments", args.len()));
                }
                // Bound and read only as positive atoms' keys (the CPU's `PROBE_OUT`: a text no atom is matches no
                // row): its value is the atom the text is, found in the atoms directory (`ROW_FIND`, decision 0666),
                // and no row where none is, as the CPU drops it at the function. A symbol: its atoms probe by value,
                // one keyed by it alone too. Read by a negated atom too, it is made: the atom's own find stage keeps
                // a text no atom is (`ROW_FIND_NONE`), and the negation passes it.
                let finds = *bind && j.probes.get(i).is_some_and(|p| p & super::PROBE_OUT != 0);
                let target = if *bind {
                    let later: Vec<&Step> = j.steps[i + 1..].iter().filter(|s| mentions(s, *out)).collect();
                    if let Some(s) = later.iter().find(|s| !arena_reader(s, *out) && !matches!(s, Step::Atom { .. })) {
                        return Err(format!("the function {name}'s text read by {} has no device form", step_name(s)));
                    }
                    *out
                } else {
                    extra += 1;
                    extra - 1
                };
                let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
                // Each text's kind (`OPND_*`): a symbol, a held cat (read from its parts) or an arena text.
                let mut kinds = [mj::OPND_SYM; 3];
                let kind = if ntexts > 0 {
                    // X (keys 0, 1), Y (keys 2, 3) and Z (keys 4, 5), each a text or a held cat's two parts.
                    let mut keys = Vec::with_capacity(2 * ntexts);
                    for (t, &a) in args[..ntexts].iter().enumerate() {
                        match a {
                            Key::Slot(x) if is_arena(x) => {
                                keys.extend([a, a]);
                                kinds[t] = mj::OPND_ARENA;
                            }
                            Key::Slot(x) if let Some(&(pa, pb, form)) = deferred.get(&x) => {
                                keys.extend([pa, pb]);
                                kinds[t] = held_kind(form);
                            }
                            _ => keys.extend([a, a]),
                        }
                    }
                    // A made prefix or suffix (`str_between` of a cat, as a cat compared with a bound text inverts to:
                    // `n = str_between(c, cat(l, "/"), "")`) or a made part (`join_nonempty`'s); another function's
                    // pattern or replacement is a name.
                    if !reads_made_texts(name) && kinds[1..].iter().any(|&k| k != mj::OPND_SYM) {
                        return Err(format!("the function {name}'s pattern or replacement made by the rule has no device form"));
                    }
                    text_keys(&mut d, &keys, &origin, &known, &format!("the function {name}"))?
                } else {
                    Kind::Names
                };
                let xk = kinds[0] | kinds[1] << 4 | kinds[2] << 8;
                // The numbers (keys 5 and 6).
                for (n, a) in args[ntexts..].iter().enumerate() {
                    let k = 5 + n;
                    let a = match *a {
                        Key::Slot(x) => known.get(&x).map_or(Key::Slot(x), |&c| Key::Const(c)),
                        c => c,
                    };
                    match a {
                        Key::Slot(x) if is_arena(x) || deferred.contains_key(&x) => return Err(format!("the function {name} of a text where a number is")),
                        Key::Slot(x) => {
                            d.key_kind[k] = mj::SLOT;
                            d.key_slot[k] = x as u32;
                        }
                        Key::Const(c) => {
                            d.key_kind[k] = mj::CONST;
                            d.key_const[k] = c;
                        }
                    }
                }
                d.agg = [mj::ROW_MAP | f << 16, xk];
                d.bind_slot[0] = target as u32;
                // A node's text: read through the run's binding of the nodes (`texts`), whose batch's `node` view the
                // stage reads it by (decision 0287 §2).
                let node_text = matches!(f, mj::TEXTFN_NODE_TEXT_ANY | mj::TEXTFN_NODE_TEXT | mj::TEXTFN_NODE_NAME | mj::TEXTFN_NODE_OP_AT | mj::TEXTFN_NODE_VALUE);
                let nodes = if node_text {
                    let nodes = texts.as_ref().and_then(|h| match &**j.plan.bound(h) {
                        super::NodeTexts::Held(n) => Some(Arc::clone(n)),
                        super::NodeTexts::At(at) => at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES)),
                    });
                    Some(nodes.ok_or_else(|| format!("the function {name} with no binding of the nodes it reads has no device form"))?)
                } else {
                    None
                };
                if finds {
                    d.agg[0] |= mj::ROW_FIND;
                }
                let konst = |k: &Key| match *k {
                    Key::Const(c) => Some(c),
                    Key::Slot(x) => known.get(&x).copied(),
                };
                // A capture group's program is the stage's automaton (decision 0688): its regex and group constants.
                let auto = if f == mj::TEXTFN_RX_GROUP {
                    let (Some(pattern), Some(group)) = (konst(&args[1]), konst(&args[2])) else {
                        return Err(format!("the function {name} of a regex or group that is not a constant has no device form"));
                    };
                    RowAuto::Group { pattern, name: group, index: name.as_str() == "rx_extract" }
                } else {
                    RowAuto::None
                };
                let mut kind = if node_text {
                    Kind::RowText { auto: RowAuto::None, kept: 0, nodes }
                } else if matches!(auto, RowAuto::None) {
                    kind
                } else {
                    Kind::RowText { auto: auto.clone(), kept: 0, nodes: None }
                };
                if ntexts > 0
                    && !finds
                    && let Some((id, chain)) = keep_text(&mut d, args[0], args[1..].iter().map(konst).collect(), name, &origin, &kept_texts) {
                        kind = Kind::RowText { auto, kept: id, nodes: None };
                        kept_texts.insert(target, chain);
                    }
                if target >= bound.len() {
                    bound.resize(target + 1, false);
                }
                bound[target] = true;
                if !finds {
                    ARENA.with_borrow_mut(|a| a.push(target));
                }
                if *bind {
                    stages.push(PStage { first: i, span: 1, kind, desc: d, npassed: 0 });
                } else {
                    stages.push(PStage { first: i, span: 0, kind, desc: d, npassed: 0 });
                    stages.push(textop(i, mj::TEXT_EQ, true, Key::Slot(target), Key::Slot(*out), &deferred, &origin, &known)?);
                }
                i += 1;
            }
            Step::Func { name, args, out, bind, texts, .. } if name.as_str() == "rr_node_order" => {
                // A node's preorder key (`node_order`'s `k`, a comparison of two nodes' order): a filter whose bind
                // reads it off the node's tape through the batch's node view (`mj::ARITH_NODE_ORDER`, its `v_dir`),
                // as a node's text is read; a node the view does not number has none, and its row is dropped, as
                // the host's read drops it.
                let (Some(h), [Key::Slot(n)]) = (texts.as_ref(), &args[..]) else { return Err(format!("the function {name} of no node slot, or with no node reads bound")) };
                let n = *n;
                if !*bind || !bound.get(n).copied().unwrap_or(false) || is_arena(n) || deferred.contains_key(&n) {
                    return Err(format!("the function {name} of a slot no node is bound in, or its value tested"));
                }
                let h = j.bound(h).clone();
                if nodes.as_ref().is_some_and(|b| !same_nodes(b, &h)) {
                    return Err(format!("the function {name} through two bindings of the long-text nodes"));
                }
                nodes = Some(h);
                let mut d = mj::Stage { mode: mj::FILTER, ..mj::Stage::default() };
                d.col_kind[0] = mj::LEFT;
                d.col_idx[0] = n as u32;
                d.ncols = 1;
                d.arith[0] = [mj::ARITH_NODE_ORDER, 0, 0, 0];
                d.bind_slot[0] = *out as u32;
                d.bind_kind[0] = mj::BIND_ARITH;
                d.bind_idx[0] = 0;
                d.nbinds = 1;
                d.npassed = 1;
                if *out >= bound.len() {
                    bound.resize(*out + 1, false);
                }
                bound[*out] = true;
                stages.push(PStage { first: i, span: 1, kind: Kind::Filter, desc: d, npassed: 1 });
                i += 1;
            }
            Step::Func { name, kinds, args, out, bind, .. } => {
                // Integer arithmetic: a filter of its own whose bind computes the value (`mj::BIND_ARITH`); a row
                // where it has none is dropped, as on the CPU.
                let op = arith_op(name).filter(|_| kinds.iter().all(|k| *k == crate::code_rule_dsl::logic::strings::functions::Kind::Number) && args.len() == 2);
                let Some(op) = op else { return Err(format!("the function {name} has no device form")) };
                if !*bind {
                    return Err(format!("the function {name}'s value tested (not bound) has no device form"));
                }
                let mut d = mj::Stage { mode: mj::FILTER, ..mj::Stage::default() };
                let mut ops = [0u32; 2];
                let mut sources = 0u32;
                for (k, a) in args.iter().enumerate() {
                    match *a {
                        Key::Slot(x) => {
                            if !bound.get(x).copied().unwrap_or(false) {
                                return Err(format!("the function {name} of an unbound slot"));
                            }
                            let c = d.ncols as usize;
                            d.col_kind[c] = mj::LEFT;
                            d.col_idx[c] = x as u32;
                            d.ncols += 1;
                            ops[k] = c as u32;
                        }
                        Key::Const(v) => {
                            let p = d.nparams as usize;
                            d.par_kind[p] = mj::CONST;
                            d.par_const[p] = v;
                            d.nparams += 1;
                            ops[k] = p as u32;
                            sources |= 1 << k;
                        }
                    }
                }
                d.arith[0] = [op, ops[0], ops[1], sources];
                d.bind_slot[0] = *out as u32;
                d.bind_kind[0] = mj::BIND_ARITH;
                d.bind_idx[0] = 0;
                d.nbinds = 1;
                d.npassed = 1;
                if *out >= bound.len() {
                    bound.resize(*out + 1, false);
                }
                bound[*out] = true;
                stages.push(PStage { first: i, span: 1, kind: Kind::Filter, desc: d, npassed: 1 });
                i += 1;
            }
            other => return Err(format!("{} has no device form", step_name(other))),
        }
    }
    let head_rel = head;
    let mut head = Vec::new();
    let mut head_slots = rerail_blocks::vector::Vector::new();
    let mut head_from = Vec::new();
    let mut arena = Vec::new();
    let mut found = Vec::new();
    let mut nslots = extra;
    // A head no recursive component keeps texts in (decisions 0307, 0659) takes its made texts as the atoms they are,
    // found on the device, else as texts one value a content, which the host names once placed (`found_heads`).
    let finds = found_heads() && own_texts.iter().all(|&(r, _)| r != head_rel);
    for (c, t) in j.out.iter().enumerate() {
        // A column of made texts (decision 0659) takes no name: a name is copied into the arena (`TEXTFN_COPY`), so
        // equal texts are one value however they came.
        let texts = own_texts.contains(&(head_rel, c));
        let name = match *t {
            Term::Slot(s) if texts && !is_arena(s) => Some(Key::Slot(s)),
            Term::Const(v) if texts => Some(Key::Const(v)),
            _ => None,
        };
        match *t {
            _ if name.is_some() => {
                let k = name.expect("a name");
                let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
                let kind = text_keys(&mut d, &[k, k], &origin, &known, "a name into a column of made texts")?;
                d.agg = [mj::ROW_MAP | mj::TEXTFN_COPY << 16, mj::OPND_SYM];
                d.bind_slot[0] = nslots as u32;
                stages.push(PStage { first: j.steps.len(), span: 0, kind, desc: d, npassed: 0 });
                head.push(None);
                head_slots.push(nslots);
                // A made text: unbounded (`head_bounds`).
                head_from.push(None);
                arena.push(true);
                found.push(false);
                nslots += 1;
            }
            Term::Slot(s) if finds && is_arena(s) && !bound_node_text(s, &j.out) => {
                // Its atom found as it is made, where only the head reads it (`ROW_FIND_TEXT` on the stage that makes
                // it: no copy); else by a stage of its own after the steps, into a slot of its own.
                let read_after = j.steps.iter().any(|st| mentions(st, s) && !binds_slot(st, s));
                let maker = stages.iter().rposition(|st| st.desc.mode == mj::ROWTEXT && st.desc.bind_slot[0] as usize == s && st.desc.agg[0] & mj::ROW_FIND == 0);
                let slot = match maker {
                    Some(m) if !read_after && j.out.iter().filter(|t| matches!(t, Term::Slot(x) if *x == s)).count() == 1 => {
                        stages[m].desc.agg[0] |= mj::ROW_FIND | mj::ROW_FIND_TEXT;
                        s
                    }
                    _ => {
                        let mut st = find_stage(j.steps.len(), nslots, Key::Slot(s), false, &deferred, &origin, &known)?;
                        st.desc.agg[0] |= mj::ROW_FIND_TEXT;
                        stages.push(st);
                        nslots += 1;
                        nslots - 1
                    }
                };
                head.push(None);
                head_slots.push(slot);
                head_from.push(None);
                arena.push(true);
                found.push(true);
            }
            Term::Slot(s) => {
                head.push(None);
                head_slots.push(s);
                head_from.push(match (origin.get(s).cloned().flatten(), own_origin.get(s).copied().flatten()) {
                    (Some((r, c)), _) => Some(HeadFrom::In(r, c)),
                    (None, Some((r, c))) => Some(HeadFrom::Own(r, c)),
                    _ => None,
                });
                arena.push(is_arena(s));
                found.push(false);
            }
            Term::Const(c) => {
                head.push(Some(c));
                head_slots.push(0);
                head_from.push(None);
                arena.push(false);
                found.push(false);
            }
            Term::Cat(x, y) => {
                // `cat` in the head: made into the arena, in a slot of its own after the steps (a stage that counts
                // no step); of a made text (an arena text, a held cat's), a SIMD group a row (`ROWTEXT`).
                let mut st = if [x, y].iter().any(|&s| is_arena(s) || deferred.contains_key(&s)) {
                    let mut st = row_stage(j.steps.len(), mj::ROW_CAT, Key::Slot(x), Key::Slot(y), RowAuto::None, &deferred, &origin, &known)?;
                    st.desc.bind_slot[0] = nslots as u32;
                    st
                } else {
                    copy_stage(j.steps.len(), nslots, Key::Slot(x), Key::Slot(y), mj::CAT_DOT, &origin, &known)?
                };
                st.span = 0;
                if finds {
                    // Its atom found as it is made (`ROW_FIND_TEXT`): only the head reads it.
                    st.desc.agg[0] |= mj::ROW_FIND | mj::ROW_FIND_TEXT;
                }
                stages.push(st);
                head.push(None);
                head_slots.push(nslots);
                head_from.push(None);
                arena.push(true);
                found.push(finds);
                nslots += 1;
            }
        }
    }
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = rustc_hash::FxHasher::default();
        spec.hash(&mut h);
        h.finish()
    };
    let est = stages.iter().map(|s| j.from.get(s.first + s.span.max(1) - 1).and_then(|&p| j.est.get(p)).copied().filter(|e| e.is_finite() && *e >= 0.0)).collect();
    let arena_node = j.out.iter().zip(&arena).map(|(t, &a)| {
        let Term::Slot(s) = *t else { return None };
        let node = NODE_TEXT_OF.with_borrow(|of| of.iter().find(|&&(x, _, _)| x == s).map(|&(_, n, _)| n)).filter(|_| a)?;
        j.out.iter().position(|t| matches!(*t, Term::Slot(x) if x == node))
    }).collect();
    Ok(Plan { stages, head, head_slots, head_from, arena, arena_node, found, nslots, nsteps: j.steps.len(), key, est, nodes, cells: j.cells.clone() })
}

/// Whether slot `s` holds a node's text a join's bind makes (`device_call`) whose node the head holds (`out`): its
/// symbol is the node's term's atom (`Plan::arena_node`, decision 0706 E1), never found.
fn bound_node_text(s: usize, out: &[Term]) -> bool {
    NODE_TEXT_OF.with_borrow(|of| of.iter().any(|&(x, n, bound)| x == s && bound && out.iter().any(|t| matches!(*t, Term::Slot(y) if y == n))))
}

/// Whether `step` binds slot `x`.
fn binds_slot(step: &Step, x: usize) -> bool {
    match step {
        Step::Atom { binds, neg: false, .. } => binds.iter().any(|&(_, s)| s == x),
        Step::Scalar { out, bind, .. } | Step::StrJoin { out, bind, .. } => *bind && *out == x,
        Step::Cat { out, bind, .. } | Step::Func { out, bind, .. } | Step::DocOf { out, bind, .. } => *bind && *out == x,
        Step::Let { a, .. } => *a == x,
        Step::Split { a, b, .. } => *a == Some(x) || *b == Some(x),
        _ => false,
    }
}

/// Whether `step` reads slot `x`.
fn mentions(step: &Step, x: usize) -> bool {
    step.mentions(x)
}

/// The literal text tests the device runs of any texts (`mj::TEXTOP`): `equals`, `prefix`, `suffix`.
fn literal_test(op: &str) -> Option<u32> {
    match op {
        "equals" => Some(mj::TEXT_EQ),
        "prefix" => Some(mj::TEXT_PREFIX),
        "suffix" => Some(mj::TEXT_SUFFIX),
        _ => None,
    }
}

/// A `TEXTOP` stage: test `op` (`mj::TEXT_*`, with `mj::TEXT_SPLIT` for a text test) of pattern `x` and subject `y`,
/// each a symbol or a held cat's text (`deferred`).
fn textop(first: usize, op: u32, want: bool, x: Key, y: Key, deferred: &HashMap<usize, (Key, Key, u32)>, origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>) -> Result<PStage, String> {
    text_stage(mj::TEXTOP, first, u32::from(want) | op << 1, x, y, deferred, origin, known)
}

/// A stage of mode `mode` over operands `x` and `y` (keys 0, 1 and 2, 3), each a symbol or a held cat's text, its
/// `agg[0]` given.
fn text_stage(mode: u32, first: usize, agg0: u32, x: Key, y: Key, deferred: &HashMap<usize, (Key, Key, u32)>, origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>) -> Result<PStage, String> {
    let operand = |k: Key| match k {
        Key::Slot(s) if deferred.contains_key(&s) => {
            let (a, b, form) = deferred[&s];
            (a, b, held_kind(form))
        }
        Key::Slot(s) if is_arena(s) => (k, k, mj::OPND_ARENA),
        k => (k, k, mj::OPND_SYM),
    };
    let ((xa, xb, xk), (ya, yb, yk)) = (operand(x), operand(y));
    let mut d = mj::Stage { mode, ..mj::Stage::default() };
    let kind = text_keys(&mut d, &[xa, xb, ya, yb], origin, known, if mode == mj::TEXTOP { "a text test" } else { "a function of names" })?;
    d.agg = [agg0, xk | yk << 4];
    Ok(PStage { first, span: 1, kind, desc: d, npassed: 0 })
}

/// A held text's operand kind (`mj::OPND_*`) by its form: a cat's (`mj::CAT_DOT`, `mj::CAT_PLAIN`) or a node's text
/// (`mj::NODE_TEXT`).
fn held_kind(form: u32) -> u32 {
    match form {
        mj::CAT_PLAIN => mj::OPND_PLAIN,
        mj::NODE_TEXT => mj::OPND_NODE,
        _ => mj::OPND_DOT,
    }
}

/// Whether `s` reads a held text in slot `out` where it is, as its operand (`deferred`): a comparison (`eq`, `ne`,
/// a literal test, `str_cmp`, `strlen`), what reads a text a SIMD group a row (`ROWTEXT`: a text test by automaton, a
/// regex's replacement, a cat).
fn held_reader(s: &Step, out: usize) -> bool {
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(name.as_str(), "str_cmp" | "rr_strlen"))
        || matches!(s, Step::Test { op, .. } if literal_test(op).is_some())
        || matches!(s, Step::Test { p, matcher: rerail_section::ArchivedOption::Some(_), .. } if !matches!(p, Key::Slot(x) if *x == out))
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(name.as_str(), "replace_all" | "rx_replace") && arena_reader(s, out))
        || matches!(s, Step::Func { name, args, bind: true, .. } if reads_made_texts(name) && args.len() == 3 && arena_reader(s, out) && !matches!(args[0], Key::Slot(x) if x == out))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// A text made of two names, unless it is bound already: its slot, the two parts, whether it binds, and its form
/// (`mj::CAT_DOT`: `cat`'s, the second alone when the first is empty, else joined by "."; `mj::CAT_PLAIN`:
/// `str_concat`'s, the two together).
fn joined(step: &Step) -> Option<(usize, Key, Key, bool, u32)> {
    match step {
        Step::Cat { out, a, b, bind } => Some((*out, *a, *b, *bind, mj::CAT_DOT)),
        Step::Func { name, args, out, bind, .. } if name.as_str() == "str_concat" && args.len() == 2 => Some((*out, args[0], args[1], *bind, mj::CAT_PLAIN)),
        _ => None,
    }
}

/// Whether `step` reads slot `x`'s arena text as the device can: a comparison, a literal test of it (not as a
/// pattern), `str_cmp`, `strlen`, a `let`, or a text function's text argument.
fn arena_reader(step: &Step, x: usize) -> bool {
    let me = |k: &Key| matches!(k, Key::Slot(s) if *s == x);
    match step {
        Step::Eq { .. } | Step::Ne { .. } | Step::Let { .. } => true,
        Step::Func { name, bind: true, .. } if matches!(caps::device_fn(name), Some(caps::DeviceFn::Names { .. })) => true,
        Step::Test { op, p, matcher, .. } => (literal_test(op).is_some() || matcher.is_some()) && !me(p),
        // A cat of it, bound or compared with a bound slot (made into the arena, then compared as texts).
        Step::Cat { .. } => true,
        Step::Func { name, .. } if name.as_str() == "str_concat" => true,
        Step::Func { name, args, bind: true, .. } if caps::device_fn(name) == Some(caps::DeviceFn::RegexReplace) => args.len() == 3 && me(&args[0]) && !args[1..].iter().any(me),
        // An atom keyed by it (one key of several), compared with the column as texts.
        Step::Atom { neg: false, keys, binds, .. } => keys.iter().any(|(_, k)| me(k)) && keys.len() > 1 && !binds.iter().any(|&(_, s)| s == x),
        // `str_between`'s prefix or suffix, `join_nonempty`'s parts (each read of its own kind), its value bound, or
        // compared with a bound slot (made into a slot of its own, then compared as texts: `inventory`'s
        // `str_between(n, "", cat(..))`).
        Step::Func { name, args, out, .. } if reads_made_texts(name) && args.len() == 3 && *out != x && args[1..].iter().any(me) => true,
        // A text function of it, bound or compared with a bound slot; or compared with it (as texts).
        Step::Func { name, args, out, bind, .. } => {
            text_function(name).is_some_and(|(_, nt, _)| nt > 0) && (me(&args[0]) && !args[1..].iter().any(me) || !*bind && *out == x && !args.iter().any(me))
        }
        _ => false,
    }
}

/// A positive atom reads a made text as a key: by the atom it is (`ROW_FIND`) where atoms alone read it, else compared
/// as texts beside the atom's other keys, or found by a stage of its own (`find_stage`) where it is the only key.
///
/// A `ROW_FIND` stage of made text `x` (an arena text, a held cat's, a node's): the atom the text is, found by its
/// hash in the atoms directory, into slot `out`, and no row where none is (decision 0666). It counts no step: the
/// atom keyed by it counts its own.
fn find_stage(first: usize, out: usize, x: Key, keep_none: bool, deferred: &HashMap<usize, (Key, Key, u32)>, origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>) -> Result<PStage, String> {
    let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
    let (keys, xk) = match x {
        Key::Slot(s) if is_arena(s) => ([x, x], mj::OPND_ARENA),
        Key::Slot(s) if let Some(&(a, b, form)) = deferred.get(&s) => ([a, b], held_kind(form)),
        _ => return Err("a made text's atom found of no made text".into()),
    };
    let kind = text_keys(&mut d, &keys, origin, known, "a made text's atom")?;
    d.agg = [mj::ROW_MAP | mj::TEXTFN_COPY << 16 | mj::ROW_FIND | if keep_none { mj::ROW_FIND_NONE } else { 0 }, xk];
    d.bind_slot[0] = out as u32;
    Ok(PStage { first, span: 0, kind, desc: d, npassed: 0 })
}

/// A `TEXTFN_COPY` stage: the text of `a` and `b` by `form` (`cat`'s or `str_concat`'s) made into the arena, its
/// value into slot `out`.
fn copy_stage(first: usize, out: usize, a: Key, b: Key, form: u32, origin: &[Option<(Arc<InRel>, usize)>], known: &HashMap<usize, i64>) -> Result<PStage, String> {
    let mut d = mj::Stage { mode: mj::ROWTEXT, ..mj::Stage::default() };
    let kind = text_keys(&mut d, &[a, b], origin, known, "cat")?;
    d.agg = [mj::ROW_MAP | mj::TEXTFN_COPY << 16, held_kind(form)];
    d.bind_slot[0] = out as u32;
    Ok(PStage { first, span: 1, kind, desc: d, npassed: 0 })
}

/// Column `c` of `rel` among its owner's columns: a whole view's, its source's.
fn owner_col(rel: &InRel, c: usize) -> usize {
    crate::code_rule_dsl::logic::native::setfix::owner_col(rel, c)
}

/// The screen of a stage of `rel` (decision 0488): the kept filter of the first of `d`'s keys' columns (the
/// relation's own, before `narrowed`) whose sketch keeps one, where its sketches count every row (as the CPU's screen
/// borrows it: `join_filter`), bound where it lies in its block. `None` for a view's rows, or no such key.
fn screen_of(rel: &InRel, d: &mj::Stage) -> Result<Option<mj::Screen>, String> {
    if !crate::code_rule_dsl::logic::bloom::kept_keys_read() || !matches!(d.mode, mj::JOIN | mj::SEMI | mj::ANTI | mj::AGG | mj::WITNESS) {
        return Ok(None);
    }
    for k in 0..(d.nkeys as usize).min(mj::MAX_KEYS) {
        let Some(kept) = rel.kept_keys(d.key_rcol[k] as usize) else { continue };
        let b = kept.in_block();
        let device = rerail_accel_gpu::gpu::join::device()?;
        let held = rerail_accel_gpu::gpu::join::Held::kept(b.facts().block.device_buffer(device)?, Box::new(kept.clone()));
        return Ok(Some(mj::Screen { held: Rc::new(held), at: u32::try_from(b.at()).map_err(|_| "a filter past 4 GB of its block")?, key: k as u32 }));
    }
    Ok(None)
}

/// The columns of the relation an atom's stage reads (`d`'s keys, column tests, binds, row program and fold): the
/// device holds only these of it (decision 0277).
fn right_cols(d: &mj::Stage) -> Vector<usize> {
    let mut out: Vector<usize> = rerail_blocks::vector::Vector::new();
    out.extend(d.key_rcol[..d.nkeys as usize].iter().map(|&c| c as usize));
    for k in 0..d.ntests as usize {
        out.extend([d.test_a[k] as usize, d.test_b[k] as usize]);
    }
    out.extend((0..d.nbinds as usize).filter(|&k| d.bind_kind[k] == mj::BIND_RIGHT).map(|k| d.bind_idx[k] as usize));
    out.extend((0..d.ncols as usize).filter(|&k| d.col_kind[k] == mj::RIGHT).map(|k| d.col_idx[k] as usize));
    if d.mode == mj::AGG && d.agg[1] != mj::NONE {
        out.push(d.agg[1] as usize);
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// `d` reading the relation's columns where the device holds them: column `c` at `at[c]` (`right_cols`' columns).
fn narrowed(mut d: mj::Stage, at: &[u32]) -> mj::Stage {
    let m = |c: u32| at[c as usize];
    for k in 0..d.nkeys as usize {
        d.key_rcol[k] = m(d.key_rcol[k]);
    }
    for k in 0..d.ntests as usize {
        (d.test_a[k], d.test_b[k]) = (m(d.test_a[k]), m(d.test_b[k]));
    }
    for k in 0..d.nbinds as usize {
        if d.bind_kind[k] == mj::BIND_RIGHT {
            d.bind_idx[k] = m(d.bind_idx[k]);
        }
    }
    for k in 0..d.ncols as usize {
        if d.col_kind[k] == mj::RIGHT {
            d.col_idx[k] = m(d.col_idx[k]);
        }
    }
    if d.mode == mj::AGG && d.agg[1] != mj::NONE {
        d.agg[1] = m(d.agg[1]);
    }
    d
}

/// `d`'s lookup columns (`mj::LOOK`) reading their relations' columns where the device holds them: lookup k's column
/// `c` at `at[k][c]`.
fn narrowed_looks(mut d: mj::Stage, at: &[Vector<u32>]) -> mj::Stage {
    for x in 0..d.ncols as usize {
        if d.col_kind[x] == mj::LOOK {
            let w = d.col_idx[x];
            d.col_idx[x] = (w & !0xffff) | at[(w >> 16) as usize][(w & 0xffff) as usize];
        }
    }
    d
}

thread_local! {
    static LAST: RefCell<Option<Report>> = const { RefCell::new(None) };
}

/// The waves flushed whose completion this thread keeps for a stratum still to resume.
#[cfg(test)]
fn waves_kept() -> usize {
    FLUSHED.with_borrow(HashMap::len)
}

/// Decisions 0603 and 0648's test, of every stratum the device runs in a test build: a stratum is one program, its
/// launches that program's stacks (and its arenas' remaps, a parked claim's or text's), with its budget's relaunches.
/// A retry for capacity is accepted: a stage run again from its exact count (`reruns`), an arena that filled, a head
/// past the room guessed for it placed by a program of its own. Each grows a room to what was measured, so their
/// number is small by construction; `RETRIES_MAX` refuses only a runaway, never a retry. The check is of the design
/// (no program per round or per rule, no launch outside the ledger), not of how well a room was guessed.
/// `RERAIL_ONE_LAUNCH_CHECK=log` prints one line a stratum instead, to count them. A device whose arenas cannot grow
/// in place (`rerail_device::device::reserve_grows`) runs a stratum again past them, and is not checked.
fn one_launch(rep: &Report) {
    /// Retries for capacity past which a stratum is a runaway: each at least doubles a room.
    #[cfg(any(test, feature = "test-hooks"))]
    const RETRIES_MAX: u32 = 32;
    #[cfg(any(test, feature = "test-hooks"))]
    if rep.dispatches != 0 && rerail_accel_gpu::gpu::join::device().is_ok_and(rerail_device::device::reserve_grows) {
        // A stratum is one program, and a second where its text heads are placed once named (`place`'s `texts`); a
        // wave's first stratum's report holds the wave's, one a stratum, and its naming program, one a wave. Past
        // that, retries for capacity.
        let retries = rep.reruns + if rep.waved != 0 { 0 } else { rep.programs.saturating_sub(1 + rep.named) };
        let launches = rep.programs + rep.relaunches + rep.remaps;
        let budget = rep.launch_items.max(1);
        // Without a retry every dispatch is the program's; a retry's are its own, counted in the ledger as reruns.
        let accounted = retries > 0 || rep.dispatches == launches;
        let ok = rep.named <= 1 && retries <= RETRIES_MAX && accounted && u64::from(rep.relaunches) <= rep.taken / budget + u64::from(rep.programs + rep.reruns);
        if crate::code_rule_dsl::logic::profile::var("RERAIL_ONE_LAUNCH_CHECK").is_ok_and(|v| v == "log") {
            eprintln!("ONE_LAUNCH {} programs {} reruns {} arena_reruns {} texts {} rounds {} gpu_seconds {:.6}", if ok { "ok" } else { "breach" }, rep.programs, rep.reruns, rep.arena_reruns, rep.made, rep.rounds, rep.gpu_seconds);
            if !ok {
                eprintln!("ONE_LAUNCH breach report: {rep:?}");
            }
        } else if !ok {
            // The launch budget's payload, which every catch of a job's or a submission's panic raises again or ends
            // the process on (`exec::OverBudget`): a plain panic was made the stratum's error, and the run went on.
            std::panic::panic_any(rerail_accel::exec::OverBudget(format!("a stratum past one launch, its budget's relaunches and {RETRIES_MAX} retries for capacity (decisions 0603, 0674): {rep:?}")));
        }
    }
    let _ = rep;
}

/// The report of the last stratum the device ran or refused on this thread (taken).
pub(in crate::code_rule_dsl) fn take_report() -> Option<Report> {
    LAST.with_borrow_mut(Option::take)
}

#[cfg(feature = "test-hooks")]
thread_local! {
    /// The set heads' dedups as their selector chose them (`choose`): each program's, and each class head's one
    /// choice for its rules: its head's and its type.
    static CHOSEN: std::cell::RefCell<Vec<(usize, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(feature = "test-hooks")]
thread_local! {
    /// The strata this thread ran apart from their wave, its budget spent (`headroom`, decision 0095).
    static APART: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The strata this thread ran apart from their wave, the device's budget spent (in a test process, by other tests'
/// leases too).
#[cfg(feature = "test-hooks")]
pub(in crate::code_rule_dsl) fn ran_apart() -> u32 {
    APART.get()
}

/// The set heads' dedups this thread's runs chose (`choose`): each program's, each class head's.
#[cfg(feature = "test-hooks")]
pub(in crate::code_rule_dsl) fn take_chosen() -> Vec<(usize, String)> {
    CHOSEN.with_borrow_mut(std::mem::take)
}

/// A set head's held filter (`mj::Words::stats`), read in place: its words from word `ST_HF`, two a word.
pub(in crate::code_rule_dsl) struct HeldFilter<'a> {
    pub(in crate::code_rule_dsl) w: &'a mj::Words,
    pub(in crate::code_rule_dsl) len: usize,
}

impl HeldFilter<'_> {
    pub(in crate::code_rule_dsl) fn of(w: &mj::Words) -> HeldFilter<'_> {
        HeldFilter { w, len: w.get(mj::ST_HFW) as usize }
    }
}

impl crate::code_rule_dsl::logic::bloom::Words for HeldFilter<'_> {
    fn len(&self) -> usize {
        self.len
    }
    fn word(&self, i: usize) -> u64 {
        u64::from(self.w.get(mj::ST_HF + 2 * i)) | u64::from(self.w.get(mj::ST_HF + 2 * i + 1)) << 32
    }
}

/// Head `h`'s dedup statistics as its last round of rows left them, for the profile: its counts, and its hash pass's
/// estimates (decision 0747): its distinct rows (its registers), its relation's rows (its held filter), and the rows
/// of its batch its relation holds (its distinct rows, as a share of its rows its held filter passed). Each of its
/// sample's (`ST_SAMPLE`), scaled to its whole.
fn dedup_stats(h: usize, codec: u32, st: &mj::Words) -> crate::code_rule_dsl::logic::profile::DedupStats {
    use crate::code_rule_dsl::logic::bloom::Words as _;
    let held = HeldFilter::of(st);
    let hashed = st.get(mj::ST_HASHED) != 0;
    let scale = 1u32 << st.get(mj::ST_SAMPLE).min(31);
    let distinct = hashed.then(|| super::sketch::hll_distinct((0..256).map(|r| st.get(mj::ST_REG + r).min(255) as u8)).saturating_mul(scale as usize));
    let (rows_in, may) = (st.get(mj::ST_LAST), st.get(mj::ST_LAST_MAY).saturating_mul(scale));
    crate::code_rule_dsl::logic::profile::DedupStats {
        head: h,
        rows_in,
        firsts: st.get(mj::ST_LAST + 1),
        held: st.get(mj::ST_LAST + 2),
        kept: st.get(mj::ST_LAST + 3),
        may_held: may,
        rounds: st.get(mj::ST_ROUNDS),
        codec,
        distinct,
        held_keys: (held.len > 0).then(|| held.keys() * f64::from(scale)),
        overlap: distinct.filter(|_| held.len > 0 && rows_in > 0).map(|d| d as f64 * f64::from(may) / f64::from(rows_in)),
    }
}

/// Each head's dedup statistics from its classes' distinct phases (decision 0747, `StratumRan::dedup`,
/// `RoundsRan::dedup`): rule `i`'s head `heads[of[i]]`, its emit `emits[i]` (its codec: a bitmap's `3`); their rows in,
/// firsts, held and kept summed over the head's rules, over `rounds` rounds. No estimate: the classes keep no sample's
/// registers or filter.
fn class_dedup_stats(heads: &[usize], of: &[usize], emits: &[&rerail_join_classes::device::ClassPart], counts: &[[u32; 4]], rounds: u32) -> Vec<crate::code_rule_dsl::logic::profile::DedupStats> {
    let mut out: Vec<crate::code_rule_dsl::logic::profile::DedupStats> = Vec::new();
    for ((&at, e), c) in of.iter().zip(emits).zip(counts) {
        let h = heads[at];
        let codec = if e.dedup == DedupMethod::BitmapSort.code() { 3 } else { e.dcodec };
        let s = match out.iter_mut().find(|s| s.head == h) {
            Some(s) => s,
            None => {
                out.push(crate::code_rule_dsl::logic::profile::DedupStats { head: h, rows_in: 0, firsts: 0, held: 0, kept: 0, may_held: 0, rounds, codec, distinct: None, held_keys: None, overlap: None });
                out.last_mut().expect("pushed")
            }
        };
        s.rows_in += c[0];
        s.firsts += c[1];
        s.held += c[2];
        s.kept += c[3];
    }
    out
}

/// The parts of classes `cs` that walk a view by its kind's lists (`CPW_KIND`, the program's `by_kind`).
fn kind_walks<'c>(cs: impl Iterator<Item = &'c super::DeviceClass>) -> u32 {
    cs.flat_map(|c| &c.parts).filter(|p| p.is_view() && p.vwalk == rerail_join_classes::device::CPW_KIND).count() as u32
}

/// Notes that the device refused the stratum being opened or run: it runs on the CPU, and the profile names why.
pub(in crate::code_rule_dsl) fn refuse(why: String) {
    LAST.with_borrow_mut(|l| *l = Some(Report { refused: Some(why), ..Report::default() }));
}

/// A rule's state in a batch: its tables by totals slot, their capacities, its words.
struct Run<'p> {
    /// Its own copy: a run waiting for its wave outlives the borrow of the component's plans.
    plan: Rc<Plan>,
    _plan: std::marker::PhantomData<&'p Plan>,
    /// Each stage's input and output slots (a pass and a map keep their input's).
    io: Vec<(usize, usize)>,
    tables: Vec<Option<mj::Table>>,
    caps: Vector<usize>,
    totals: mj::Words,
    counters: mj::Words,
    /// Each stage's first counter (`None`: it counts no fused steps).
    counter: Vec<Option<usize>>,
    rels: Vec<Option<(Rc<mj::DevRel>, Option<Rc<mj::DevIndex>>)>>,
    /// Per atom stage, where its relation's columns lie in the device's copy (`resident`).
    places: Vec<Option<Vector<u32>>>,
    /// Per witness stage, its probes' relations, sorts and descriptors (their columns where the copies hold them); per
    /// atom stage with lookups (`Kind::Atom::looks`), its lookups'.
    probes: Vec<Option<Vec<(Rc<mj::DevRel>, Option<Rc<mj::DevIndex>>, mj::Stage)>>>,
    /// Per atom stage with lookups, where each lookup's relation's columns lie (`resident`): its program's lookup
    /// columns read them there (`narrowed_looks`).
    look_places: Vec<Option<Vec<Vector<u32>>>>,
    /// Each stage's screen: its relation's kept filter of a key's column (`screen_of`, decision 0488).
    screens: Vec<Option<mj::Screen>>,
    /// Per atom stage, the constants its stage adds as keys: a filtered view's read in place whole (`resident`).
    consts: Vec<Consts>,
    /// The head's distinct rows (a column per slot of `uniq_cols`), made on the device after the last stage; their
    /// count is `totals`' last word.
    uniq: Option<mj::Table>,
    uniq_cols: Vector<usize>,
    /// Its head's rows left as its last stage wrote them, not made distinct (`uniq` none): a round's rule of a set
    /// head, whose union is made distinct less the rows the head holds (`encode_live_tail`), once for every rule's.
    raw: bool,
    /// Its head's rows' key in its relation's first order (t58 increment A, `run_key`), its parts its `uniq_cols`'
    /// columns: they are then made distinct by sorting, in that order, not by a hash table.
    key: Option<mj::SortKey>,
    /// The text arena its text functions made their texts into (its batch's, shared with the batch's other jobs).
    arena: Option<Rc<mj::Arena>>,
    /// Its stratum's identity across runs (`Store::stratum`), which the join lab's captures name it by.
    stratum: u64,
    /// Whether its made texts in `uniq` are symbols now (`name_texts`): named once.
    named: std::cell::Cell<bool>,
    /// Its join's shape's name (`shape_of`), made once its stages are encoded: its launches' labels name it.
    shape: std::cell::OnceCell<String>,
    /// Per stage, its keyless atom's ranged scan (`JoinRule::ranged_scan`): its rows those of the range, as the
    /// CPU's scan reads them, searched in the column's order where they lie (`mj::Stage::g_how`).
    ranged: Vec<Option<super::RangedScan>>,
}

/// `d`, a keyless stage over `rel` (its columns at `place`), reading the rows of its range `g` alone: two searches of
/// them in its column's order on the device (`scan_rows`), the rows themselves or its order in the relation's
/// directory. As it was where neither is there to search.
fn ranged(mut d: mj::Stage, g: &super::RangedScan, rel: &mj::DevRel, place: Option<&[u32]>) -> mj::Stage {
    let col = place.map_or(g.col as u32, |at| at[g.col]);
    if d.nkeys != 0 || col == mj::NONE || rel.rows != g.rows as usize {
        return d;
    }
    let order = if g.sorted { None } else { rel.order_on(col) };
    if !g.sorted && order.is_none() {
        return d;
    }
    (d.g_how, d.g_col, d.g_ends) = (if g.sorted { 1 } else { 2 }, col, 0);
    if let Some(i) = order {
        d.r_index = i;
    }
    // Each end as the first row not below a key: `x >= a` (`a` in the range) or `x > a`; `x <= b` or `x < b`.
    match g.lo.map(|(a, eq)| if eq { Some(a) } else { a.checked_add(1) }) {
        None => {}
        Some(Some(a)) => (d.g_lo, d.g_ends) = (a, d.g_ends | 1),
        // Past every value: no row.
        Some(None) => (d.g_lo, d.g_hi, d.g_ends) = (i64::MAX, i64::MIN, 3),
    }
    if d.g_ends != 3 && let Some(Some(b)) = g.hi.map(|(b, eq)| if eq { b.checked_add(1) } else { Some(b) }) {
        (d.g_hi, d.g_ends) = (b, d.g_ends | 2);
    }
    d
}

/// `rel`'s rows where they lie in a block, and the columns there: a flat relation's (its dead rows marked by its
/// dead rows' delta, `InBlock::dead`, which the kernels skip), or a whole view's source's (the vtab's `Relation`).
fn placed(rel: &Arc<InRel>) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
    crate::code_rule_dsl::logic::native::setfix::device_placed(rel)
}

// A stage's keys, as setfix's naming of a shape counts them (`setfix::device_read`).
const _: () = assert!(mj::MAX_KEYS == crate::code_rule_dsl::logic::native::setfix::STAGE_KEYS);
const _: () = assert!(mj::MAX_TESTS == crate::code_rule_dsl::logic::native::setfix::STAGE_TESTS);
const _: () = assert!(mj::WITNESS_PROBES == crate::code_rule_dsl::logic::native::setfix::WITNESS_PROBES);


/// A filtered view's constants (`View::eqs`) as keys its stage adds (`with_consts`): each one's column where the
/// device reads it, and its value.
type Consts = Vec<(u32, i64)>;

/// A stage's descriptor `d` with `consts` as keys past its own: a probe's index is built over its key columns and
/// theirs (`resident`), and every candidate is checked against them (`matches`).
fn with_consts(mut d: mj::Stage, consts: &[(u32, i64)]) -> mj::Stage {
    for &(c, v) in consts {
        let k = d.nkeys as usize;
        (d.key_kind[k], d.key_const[k], d.key_rcol[k]) = (mj::CONST, v, c);
        d.nkeys += 1;
    }
    d
}

/// The device's handle to `rel`'s columns `need` and `cols` for a stage of mode `mode`, its index by `cols` (none
/// when it has no keys), where each of its columns lies in the handle (`mj::NONE`: not held), and the constants its
/// stage adds as keys (a filtered view's). Nothing is kept of it between strata (decision 0478 steps 1 and 3): rows
/// in a block, and a view read in place, are read where they lie, their indexes found in their blocks (or built there
/// by `batch`). Nothing is uploaded (decision 0353 step 6): rows read neither way refuse the stratum (`Err`), which
/// runs on the CPU.
#[allow(clippy::type_complexity)]
/// A probe's index, counted (`rep.sorts`, `rep.sort_hits`) and, profiled, by its relation and key columns: built by
/// this batch, or found where an earlier one built it (a measurement aid for which indexes the strata build).
fn index_counted(rel: &Arc<InRel>, ix: &mj::DevIndex, rep: &mut Report) {
    index_counted_as(|| match &rel.view {
        Some(view) => format!("{} ({})", view.of().unwrap_or("view"), view.src.columns().join(",")),
        None => rel.table_name().unwrap_or("?").to_owned(),
    }, ix, rep);
}

/// Indexes built: ahead of the strata that probe them (`build_index`, decision 0707), and by a stratum's own batch.
static INDEX_BUILDS: [std::sync::atomic::AtomicU64; 2] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];

thread_local! {
    /// Whether this thread builds indexes ahead (`build_index`).
    static BUILDING_AHEAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Test hook: each index a stratum's own batch built, by what and by `stratum` (the profile's path: none where profiling
/// is off).
#[cfg(feature = "test-hooks")]
static STRATUM_BUILDS: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// Test hook: `STRATUM_BUILDS` so far.
#[cfg(feature = "test-hooks")]
pub(in crate::code_rule_dsl) fn stratum_builds() -> Vec<(String, String)> {
    STRATUM_BUILDS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Test hook: the indexes built so far, ahead and by strata (`INDEX_BUILDS`).
pub(in crate::code_rule_dsl) fn index_builds() -> [u64; 2] {
    INDEX_BUILDS.each_ref().map(|a| a.load(std::sync::atomic::Ordering::Relaxed))
}

/// `index_counted` of an index named by `what`.
fn index_counted_as(what: impl FnOnce() -> String, ix: &mj::DevIndex, rep: &mut Report) {
    if ix.built { rep.sorts += 1 } else { rep.sort_hits += 1 }
    if ix.built {
        INDEX_BUILDS[usize::from(!BUILDING_AHEAD.get())].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    #[cfg(feature = "test-hooks")]
    if ix.built && !BUILDING_AHEAD.get() {
        let p = crate::code_rule_dsl::logic::profile::current_path();
        let at = p.split('/').rev().find_map(|c| c.strip_prefix("stratum ")).unwrap_or("").to_owned();
        STRATUM_BUILDS.lock().unwrap_or_else(|e| e.into_inner()).push((format!("{} by {:?}", what(), ix.cols), at));
        return;
    }
    if crate::code_rule_dsl::logic::profile::on() {
        let what: String = what().chars().take(80).collect();
        // Where: the planner's build ahead (decision 0707) or the stratum whose batch asked.
        let p = crate::code_rule_dsl::logic::profile::current_path();
        let at = if p.contains("an index built ahead") { "ahead".to_owned() } else { p.split('/').rev().find_map(|c| c.strip_prefix("stratum ")).map_or("?", |c| c.trim_end_matches(" (in a job)")).chars().take(40).collect() };
        let how = if ix.built { "built" } else { "found" };
        crate::code_rule_dsl::prof::count_named_args(format_args!("device.index {how}: {what} by {:?} @ {at}", ix.cols), ix.rows);
        crate::code_rule_dsl::prof::count_named_args(format_args!("device.indexes {how}: {what} by {:?} @ {at}", ix.cols), 1);
    }
}

/// Whether a stage probing `rel` by `cols` would walk it on the tape (`resident`'s first branch), where its source has
/// a walk (`Source::has_walk`).
fn walked_by(rel: &Arc<InRel>, cols: &[usize]) -> bool {
    super::device_walked(rel, cols)
}

fn resident(rel: &Arc<InRel>, need: &[usize], cols: &[usize], mode: u32, batch: &mut mj::Batch, rep: &mut Report) -> Result<(Rc<mj::DevRel>, Option<Rc<mj::DevIndex>>, Vector<u32>, Consts), String> {
    // Where it is read (`setfix::device_read`, the choice a class's name of its stage follows too).
    use crate::code_rule_dsl::logic::native::setfix::DeviceRead;
    let read = crate::code_rule_dsl::logic::native::setfix::device_read(rel, cols, matches!(mode, mj::JOIN | mj::SEMI | mj::ANTI | mj::AGG | mj::WITNESS), mj::MAX_KEYS);
    let walked = walked_by(rel, cols);
    // A measurement aid: why a containment or axis view probed here is not walked.
    if crate::code_rule_dsl::logic::profile::on()
        && let Some(v) = rel.view.as_ref()
        && let Some(of) = v.of().filter(|o| o.contains("within") || o.contains("has") || o.contains("nearest") || o.contains("inside"))
    {
        let why = if !walked { "its columns or dead rows" } else if v.src.has_walk().is_none() { "no walk of its source" } else { "walked" };
        crate::code_rule_dsl::prof::count_named_args(format_args!("device.walk {why}: {} by {cols:?} ndead {} src {}", of.chars().take(60).collect::<String>(), rel.ndead, v.src.as_any().map_or("?", |a| if a.is::<crate::code_rule_dsl::facts::vtab::syntax::within::Within>() { "Within" } else if a.is::<crate::code_rule_dsl::facts::vtab::syntax::values::Layered>() { "Layered" } else { "other" })), 1);
    }
    // A measurement aid: a `node` view probed by its kind, by its source.
    if crate::code_rule_dsl::logic::profile::on()
        && let Some(v) = rel.view.as_ref()
        && v.src.columns().get(2).is_some_and(|c| c == "kind")
        && v.src.columns().len() == 5
        && cols.iter().any(|&c| owner_col(rel, c) == 2)
    {
        use crate::code_rule_dsl::facts::vtab::syntax::values::Layered;
        let src = v.src.as_any().map_or("?", |a| match a.downcast_ref::<Layered>() {
            Some(l) if l.values_admitted() => "layered, values admitted",
            Some(_) => "layered, none admitted",
            None => "the batch's",
        });
        let by: Vec<usize> = cols.iter().map(|&c| owner_col(rel, c)).collect();
        crate::code_rule_dsl::prof::count_named_args(format_args!("device.bykind {src} by {by:?} whole {}", v.whole()), rel.len());
    }
    // A walked axis (`has`, `inside`, `nearest`, containment) probed by its columns is read off the tape (decision 0353
    // step 5): a stage walks each binding's rows there (`mj::Batch::by_has`), nothing made, uploaded or indexed. First:
    // where its pairs were solved into a block, an index of them is not built either (`device_read`). Containment
    // (`within`) is `has` of every kind, and `inside` and `nearest` the same walks; probed by both columns, the node's
    // climb.
    if read == DeviceRead::Axis {
        let w = rel.view.as_ref().and_then(|v| v.src.has_walk()).expect("a walked axis");
        let dev = Rc::new(mj::DevRel::has(w.nodes, w.view, &w.kinds, w.axis).map_err(|e| format!("{e:?}: a has axis read off the tape"))?);
        rep.in_place += 1;
        crate::code_rule_dsl::prof::count(["device.view_read.has", "device.view_read.inside", "device.view_read.nearest", "device.view_read.within"][w.axis as usize], 1);
        let place: Vector<u32> = (0..rel.k).map(|c| match owner_col(rel, c) { at @ (0 | 1) => at as u32, _ => mj::NONE }).collect();
        let by: Vec<usize> = cols.iter().map(|&c| place[c] as usize).collect();
        let ix = batch.by_has(&dev, &by).map_err(|e| format!("{e:?}: a has probe"))?.ok_or("a has axis probed by neither of its columns")?;
        return Ok((dev, Some(Rc::new(ix)), place, Vec::new()));
    }
    // Rows in a block are read where they lie (decision 0325 step 3).
    if read == DeviceRead::Block {
        let (b, ncols) = placed(rel).expect("rows in a block");
        let dev = Rc::new(mj::DevRel::in_block(&b, ncols).map_err(|e| format!("{e:?}: a relation in its block"))?);
        rep.in_place += 1;
        // Every column of the owner, at its own place.
        let place: Vector<u32> = (0..rel.k).map(|c| owner_col(rel, c) as u32).collect();
        if cols.is_empty() {
            return Ok((dev, None, place, Vec::new()));
        }
        let by: Vector<usize> = cols.iter().map(|&c| place[c] as usize).collect();
        let ix = Rc::new(batch.index(&dev, &by).map_err(|e| format!("{e:?}: an index of {} rows", dev.rows))?);
        index_counted(rel, &ix, rep);
        return Ok((dev, Some(ix), place, Vec::new()));
    }
    // A view filtered by constants is read in place whole (decision 0353 step 4): its constants are keys its stage adds
    // (`with_consts`), so a probe's index is over its key columns and theirs and every candidate is checked against
    // them; nothing of it is uploaded. Where a stage checks no keys (a filter's), or the keys are more than a stage
    // holds, it has no device form (below: nothing is uploaded, decision 0353 step 6), and its stratum runs on the CPU.
    // A view of no source column for each of its relation's (`SELECT 1 ... WHERE`, a gate's: whether rows are there)
    // has no place to read each column at: it goes on below.
    if read == DeviceRead::FilteredView {
        let view = rel.view.as_ref().expect("a filtered view");
        let d = view.src.device_view().expect("a view the device reads in place");
        let ncols = view.src.columns().len();
        let dev = Rc::new(mj::DevRel::view_in(d.home, ncols, d.rows, d.in_place).map_err(|e| format!("{e:?}: a filtered view read in place"))?);
        rep.in_place += 1;
        crate::code_rule_dsl::prof::count(["device.view_read.filtered.node", "device.view_read.filtered.child", "device.view_read.filtered.field", "device.view_read.filtered.core", "device.view_read.filtered.axis", "device.view_read.filtered.line", "device.view_read.filtered.end_line", "device.view_read.filtered.col", "device.view_read.filtered.docof", "device.view_read.filtered.tline", "device.view_read.filtered.tape", "device.view_read.filtered.depth", "device.view_read.filtered.order"].get(d.view as usize).copied().unwrap_or("device.view_read.filtered.other"), d.rows);
        // Each column at its source's place (`owner_col` maps a whole view's alone); one it reads none of (`SELECT 1`'s,
        // whether rows are there) at none.
        let place: Vector<u32> = (0..rel.k).map(|c| view.column_read(c).map_or(mj::NONE, |s| s as u32)).collect();
        let consts: Consts = view.eqs().iter().map(|&(c, v)| (c as u32, v)).collect();
        let by: Vec<usize> = cols.iter().map(|&c| place[c] as usize).collect();
        // `child` probed by its parent: its children off the tape, the constants checked on each (decision 0353 step 4c).
        if let Some(ix) = batch.by_parent(&dev, &by).map_err(|e| format!("{e:?}: a parent probe"))? {
            return Ok((dev, Some(Rc::new(ix)), place, consts));
        }
        // By its own id: its one row, the constants checked on it.
        if let Some(ix) = batch.by_own(&dev, &by).map_err(|e| format!("{e:?}: a probe by own id"))? {
            return Ok((dev, Some(Rc::new(ix)), place, consts));
        }
        // `def_unit` by its unit: the unit's nodes off the tape, the constants checked on each.
        if let Some(ix) = batch.by_unit(&dev, &by).map_err(|e| format!("{e:?}: a probe by unit"))? {
            crate::code_rule_dsl::prof::count("device.view_walk.unit", 1);
            return Ok((dev, Some(Rc::new(ix)), place, consts));
        }
        let keyed: Vec<usize> = by.iter().copied().chain(consts.iter().map(|&(c, _)| c as usize)).collect();
        // `node` by its kind (a constant's or a key's): its batches' lists, the others checked on each (decision 0706
        // step 0).
        if let Some(ix) = batch.by_kind(&dev, &keyed, view.src.kind_table()).map_err(|e| format!("{e:?}: a probe by kind"))? {
            crate::code_rule_dsl::prof::count("device.view_read.by_kind", 1);
            rep.kind_walks += 1;
            return Ok((dev, Some(Rc::new(ix)), place, consts));
        }
        let ix = Rc::new(batch.index(&dev, &keyed).map_err(|e| format!("{e:?}: an index of a filtered view's {} rows", dev.rows))?);
        index_counted(rel, &ix, rep);
        return Ok((dev, Some(ix), place, consts));
    }
    // A view filtered by constants of a source in a block is read there whole (decision 0353 step 6), as a view the
    // device reads in place is: its constants keys its stage adds.
    if read == DeviceRead::FilteredBlock {
        let view = rel.view.as_ref().expect("a filtered view");
        let b = view.src.in_block().expect("a filtered view's source in a block");
        let ncols = view.src.columns().len();
        let dev = Rc::new(mj::DevRel::in_block(&b, ncols).map_err(|e| format!("{e:?}: a filtered relation in its block"))?);
        rep.in_place += 1;
        crate::code_rule_dsl::prof::count("device.view_read.filtered.in_block", b.rows as usize);
        // A column it reads none of (`SELECT 1`'s, whether rows are there) at no place.
        let place: Vector<u32> = (0..rel.k).map(|c| view.column_read(c).map_or(mj::NONE, |s| s as u32)).collect();
        let consts: Consts = view.eqs().iter().map(|&(c, v)| (c as u32, v)).collect();
        let keyed: Vec<usize> = cols.iter().map(|&c| place[c] as usize).chain(consts.iter().map(|&(c, _)| c as usize)).collect();
        let ix = Rc::new(batch.index(&dev, &keyed).map_err(|e| format!("{e:?}: an index of a filtered relation's {} rows", dev.rows))?);
        index_counted(rel, &ix, rep);
        return Ok((dev, Some(ix), place, consts));
    }
    let n = rel.len() - rel.ndead;
    // A whole view the device reads in place (decision 0353 step 4).
    let made = match &rel.view {
        Some(view) if read == DeviceRead::WholeView => view.src.device_view(),
        _ => None,
    };
    let (dev, held): (mj::DevRel, Vector<usize>) = match made.as_ref().map(|d| (d.view, d.in_place.clone(), d.home.clone())) {
        // A view the views' reads answer is read in place (decision 0353 step 4d): its relation of no columns, which
        // the view's source holds, keeps its indexes (decision 0478 step 3); every column is the view's own.
        Some((view, v, home)) => {
            let ncols = rel.view.as_ref().map_or(0, |view| view.src.columns().len());
            let dev = mj::DevRel::view_in(home, ncols, n, v).map_err(|e| format!("{e:?}: a view of {n} rows read in place"))?;
            rep.in_place += 1;
            // By the view's device code (`device_chunk::VIEW_*`), as `view_made` counts them.
            crate::code_rule_dsl::prof::count(["device.view_read.node", "device.view_read.child", "device.view_read.field", "device.view_read.core", "device.view_read.axis", "device.view_read.line", "device.view_read.end_line", "device.view_read.col", "device.view_read.docof", "device.view_read.tline", "device.view_read.tape", "device.view_read.depth", "device.view_read.order", "device.view_read.op", "device.view_read.doc", "device.view_read.visit", "device.view_read.text", "device.view_read.unit"].get(view as usize).copied().unwrap_or("device.view_read.other"), n);
            (dev, (0..ncols).collect())
        }
        // No rows: an empty relation of the device's own, nothing read.
        None if n == 0 => {
            let mut want: Vector<usize> = need.iter().chain(cols).map(|&c| owner_col(rel, c)).collect();
            want.sort_unstable();
            want.dedup();
            (mj::DevRel::empty(want.len(), 0).map_err(|e| format!("{e:?}: an empty relation"))?, want)
        }
        // Nothing is uploaded (decision 0353 step 6): rows neither in a block nor read in place refuse the stratum,
        // which runs on the CPU, reading them where they lie. Counted by why and by the relation's columns or name.
        None => {
            let why = match &rel.view {
                _ if rel.ndead > 0 => "dead rows",
                Some(view) if !view.whole() => match (view.src.in_block().is_some(), view.src.device_view().is_some(), mode) {
                    (_, true, mj::JOIN | mj::SEMI | mj::ANTI | mj::AGG | mj::WITNESS) => "filtered by constants, more keys than a stage holds",
                    (_, true, _) => "filtered by constants, a stage of no keys",
                    (true, _, mj::JOIN | mj::SEMI | mj::ANTI | mj::AGG | mj::WITNESS) => "filtered by constants, in a block",
                    (true, _, _) => "filtered by constants, in a block, a stage of no keys",
                    (false, false, _) => "filtered by constants, in no block",
                },
                Some(view) if view.src.in_block().is_some() => "in a block of other rows",
                Some(view) if view.src.device_view().is_some() => "read in place, of other rows",
                Some(_) => "in no block, not read in place",
                None => "rows in no block",
            };
            let what: String = match &rel.view {
                Some(view) => view.src.columns().join(","),
                None => rel.table_name().unwrap_or("?").to_owned(),
            };
            let what: String = what.chars().take(60).collect();
            let name = rel.view.as_ref().and_then(|v| v.name()).unwrap_or("");
            crate::code_rule_dsl::prof::count_named_args(format_args!("device.not_in_place ({why}): {what} {name}"), n);
            return Err(format!("a relation not read in place ({why}: {what}) has no device form"));
        }
    };
    let dev = Rc::new(dev);
    let place: Vector<u32> = (0..rel.k).map(|c| held.iter().position(|&w| w == owner_col(rel, c)).map_or(mj::NONE, |p| p as u32)).collect();
    if cols.is_empty() {
        return Ok((dev, None, place, Vec::new()));
    }
    let by: Vector<usize> = cols.iter().map(|&c| place[c] as usize).collect();
    // `child` probed by its parent: its children off the tape, no index of the view (decision 0353 step 4c).
    if let Some(ix) = batch.by_parent(&dev, &by).map_err(|e| format!("{e:?}: a parent probe"))? {
        return Ok((dev, Some(Rc::new(ix)), place, Vec::new()));
    }
    // By its own id: its one row, no index of the view.
    if let Some(ix) = batch.by_own(&dev, &by).map_err(|e| format!("{e:?}: a probe by own id"))? {
        return Ok((dev, Some(Rc::new(ix)), place, Vec::new()));
    }
    // `def_unit` by its unit: the unit's nodes off the tape, no index of the view.
    if let Some(ix) = batch.by_unit(&dev, &by).map_err(|e| format!("{e:?}: a probe by unit"))? {
        crate::code_rule_dsl::prof::count("device.view_walk.unit", 1);
        return Ok((dev, Some(Rc::new(ix)), place, Vec::new()));
    }
    // `node` by its kind: its batches' lists, no index of the view (decision 0706 step 0).
    if let Some(ix) = batch.by_kind(&dev, &by, rel.view.as_ref().and_then(|v| v.src.kind_table())).map_err(|e| format!("{e:?}: a probe by kind"))? {
        crate::code_rule_dsl::prof::count("device.view_read.by_kind", 1);
        rep.kind_walks += 1;
        return Ok((dev, Some(Rc::new(ix)), place, Vec::new()));
    }
    let ix = Rc::new(batch.index(&dev, &by).map_err(|e| format!("{e:?}: an index of {} rows", dev.rows))?);
    // Found where a stratum before built it (a view's, in its block), or built here.
    index_counted(rel, &ix, rep);
    Ok((dev, Some(ix), place, Vec::new()))
}

/// Decision 0209 §6 on the device, with decision 0261: columns' statistics in one batch
/// (`rerail_accel_gpu::gpu::join::column_stats_of`). A relation in its block is read in place, its column where it
/// lies; any other's values are gathered on the host. Also how many columns were read in place.
pub fn column_stats(cols: &[StatColumn<'_>], k: usize) -> Result<(Vec<ColumnStats>, usize), String> {
    use rerail_accel_gpu::gpu::join::{StatCol, column_stats_of};
    let devs: Vec<Option<(Rc<mj::DevRel>, usize)>> = cols
        .iter()
        .map(|c| {
            let StatColumn::Rel(rel, col) = c else { return None };
            // A relation in its block: its column where it lies (decision 0478 step 1). Any other's is gathered.
            let (b, ncols) = placed(rel)?;
            let at = owner_col(rel, *col);
            (at < ncols).then(|| mj::DevRel::in_block(&b, ncols).ok().map(|d| (Rc::new(d), at))).flatten()
        })
        .collect();
    let gathered: Vec<Option<Vector<i64>>> = cols
        .iter()
        .zip(&devs)
        .map(|(c, d)| match (c, d) {
            (StatColumn::Rel(rel, col), None) => Some(column_values(rel, *col)),
            _ => None,
        })
        .collect();
    let stat: Vec<StatCol<'_>> = cols
        .iter()
        .zip(&devs)
        .zip(&gathered)
        .map(|((c, d), g)| match (c, d, g) {
            (StatColumn::Values(v), _, _) => StatCol::Host(v),
            // Every relation the device holds lies in a block (decision 0325 step 5), read there.
            (StatColumn::Rel(..), Some((d, at)), _) => StatCol::Device { buffer: &d.held().buffer, at: d.at as usize, rows: d.rows, col: Some(*at as u32), far: d.far_or(&d.held().buffer), link: d.far_link_at() },
            (_, _, g) => StatCol::Host(g.as_deref().expect("gathered")),
        })
        .collect();
    let made = column_stats_of(&stat, k)?;
    let in_place = devs.iter().filter(|d| d.is_some()).count();
    Ok((made.into_iter().map(|m| ColumnStats { rows: m.rows, ndv: m.ndv, sq: m.sq, cube: m.cube, top: m.top }).collect(), in_place))
}

/// Column `col` of `rel`'s live rows, in row order (as the resident upload lays them out).
fn column_values(rel: &InRel, col: usize) -> Vector<i64> {
    let n = rel.len();
    let live = (0..n).filter(|&id| rel.ndead == 0 || !is_dead(&rel.dead, id as u32));
    if rel.view.is_none() {
        live.map(|id| rel.value(id, col)).collect()
    } else {
        live.map(|id| rel.at(id).read().at(col)).collect()
    }
}

/// Regex `regex`'s automata for its replacements on the device (`text::table::Replacer`), where the automata block
/// holds them (decision 0478 step 2c), and their states. Refused for a regex the device has no automata for.
fn automata(regex: &str) -> Result<(Rc<mj::DevBytes>, u32), String> {
    let r = crate::code_rule_dsl::text::table::replacer(regex).map_err(|e| format!("replace_all has no device form: {e}"))?;
    Ok((Rc::new(mj::DevBytes::of(&r.automaton).map_err(|e| format!("{e:?}"))?), r.states))
}

/// A `ROWTEXT` stage's automaton on the device and `Batch::row_stage`'s numbers for it ([its scratch's states, a
/// test table's parts, 0, 0]), where the automata block holds it.
fn row_automaton(auto: &RowAuto, names: &Interner) -> Result<Option<(Rc<mj::DevBytes>, [u32; 4])>, String> {
    Ok(match auto {
        RowAuto::None => None,
        RowAuto::Replace { pattern, with } => {
            if names.name(*with).contains('$') {
                return Err("replace_all with a replacement naming a group ($) has no device form".into());
            }
            let (a, states) = automata(&names.name(*pattern))?;
            Some((a, [states, 0, 0, 0]))
        }
        RowAuto::Group { pattern, name, index } => {
            use crate::code_rule_dsl::text::table::{Group, group_program};
            let group = if *index { Group::Index(usize::try_from(*name).map_err(|_| "rx_extract of a negative group has no device form")?) } else { Group::Name(names.name(*name).to_string()) };
            let g = group_program(&names.name(*pattern), &group).map_err(|e| format!("a regex's group has no device form: {e}"))?;
            Some((Rc::new(mj::DevBytes::of(&g.automaton).map_err(|e| format!("{e:?}"))?), [g.scratch, 0, 0, 0]))
        }
        RowAuto::Test { table, .. } => {
            let b = Rc::new(mj::DevBytes::of(&table.automaton).map_err(|e| format!("{e:?}"))?);
            Some((b, [table.states, table.parts, 0, 0]))
        }
    })
}

/// Column `col`'s distinct values, of its live rows.
fn column_symbols(rel: &InRel, col: usize) -> Vector<i64> {
    let mut seen = std::collections::HashSet::new();
    let mut ids = rerail_blocks::vector::Vector::new();
    for id in 0..rel.len() {
        if is_dead(&rel.dead, id as u32) {
            continue;
        }
        let v = if rel.view.is_none() { rel.value(id, col) } else { rel.at(id).read().at(col) };
        if seen.insert(v) {
            ids.push(v);
        }
    }
    ids
}

impl<'p> Run<'p> {
    /// Its words (`totals`, `counters`) from `slab`: the runs of one encoding share their buffers.
    fn new(plan: &Plan, j: &JoinRule, stratum: u64, slab: &mut mj::WordsSlab) -> Result<Run<'p>, String> {
        let mut io = Vec::new();
        let mut slot = 0;
        let mut counter = Vec::new();
        let mut ncounters = 0;
        for s in &plan.stages {
            match s.kind {
                Kind::Pass | Kind::Map => io.push((slot, slot)),
                Kind::Filter | Kind::Atom { .. } | Kind::Own { .. } | Kind::Verdict { .. } | Kind::Names | Kind::RowText { .. } | Kind::Witness { .. } => {
                    io.push((slot, slot + 1));
                    slot += 1;
                }
            }
            if s.desc.mode == mj::AGG || reads_names(s.desc.mode) {
                // Its word: set when a sum passed 64 bits, a made text's part is past what a made value holds, or a
                // symbol's text is the host's (`TEXTFN_*`).
                counter.push(Some(ncounters));
                ncounters += 1;
            } else if s.npassed > 0 || mj::makes_texts(&s.desc) {
                // Its rows matched and each step's passed; one making nodes' texts, a word past them (`unheld_word`).
                counter.push(Some(ncounters));
                ncounters += 1 + s.npassed + usize::from(mj::makes_texts(&s.desc));
            } else {
                counter.push(None);
            }
        }
        let totals = slab.zeroed(slot + 2).map_err(|e| format!("{e:?}: the totals of {} stages", slot + 2))?;
        totals.set(0, 1);
        let counters = slab.zeroed(ncounters.max(1)).map_err(|e| format!("{e:?}: {} counters", ncounters.max(1)))?;
        let mut tables: Vec<Option<mj::Table>> = (0..=slot).map(|_| None).collect();
        tables[0] = Some(mj::Table::one(slab, plan.nslots, &[]).map_err(|e| format!("{e:?}"))?);
        let mut caps = rerail_blocks::vector![0; slot + 1];
        caps[0] = 1;
        let mut uniq_cols: Vector<usize> = rerail_blocks::vector::Vector::new();
        for (h, &s) in plan.head.iter().zip(&plan.head_slots) {
            if h.is_none() && !uniq_cols.contains(&s) {
                uniq_cols.push(s);
            }
        }
        if uniq_cols.len() > 16 {
            return Err("a head of more than 16 slots".into());
        }
        Ok(Run { plan: Rc::new(plan.clone()), _plan: std::marker::PhantomData, io, tables, caps, totals, counters, counter, rels: vec![None; plan.stages.len()], places: vec![None; plan.stages.len()], look_places: vec![None; plan.stages.len()], screens: vec![None; plan.stages.len()], key: None, consts: vec![Vec::new(); plan.stages.len()], probes: vec![None; plan.stages.len()], uniq: None, uniq_cols, raw: false, arena: None, stratum, shape: std::cell::OnceCell::new(), named: std::cell::Cell::new(false),
                 ranged: plan.stages.iter().map(|s| match &s.kind {
                     Kind::Atom { cols, .. } | Kind::Witness { cols, .. } if cols.is_empty() => j.ranged_scan(s.first),
                     _ => None,
                 }).collect() })
    }

    /// The space for stage `k`'s rows out, from its input's space.
    fn guess(&self, k: usize, cap_in: usize, nr: usize, own: &HashMap<(u64, usize), f64>) -> usize {
        let s = &self.plan.stages[k];
        match &s.kind {
            Kind::Atom { .. } | Kind::Own { .. } if s.desc.mode == mj::JOIN => {
                // The component's own rounds' growth, else the stage's as filed before its chunk (decision 0478 step 7).
                let seen = own.get(&(self.plan.key, k)).copied().or_else(|| crate::code_rule_dsl::logic::plan::joins::growth(self.plan.key, k));
                table_rows(cap_in, nr, s.desc.nkeys == 0 && cap_in == 1, seen, self.plan.est.get(k).copied().flatten())
            }
            _ => cap_in,
        }
    }

    /// The indexes stages `from..` probe, found again for `batch`, which encodes them again (`encode_levels`): an index
    /// the batch they were first encoded in built may have gone back when it was done (`mj::Batch::again`).
    fn indexes_again(&mut self, from: usize, batch: &mut mj::Batch) -> Result<(), String> {
        self.named.set(false);
        for k in from..self.plan.stages.len() {
            if let Some((dev, Some(ix))) = &mut self.rels[k] {
                *ix = batch.again(dev, ix).map_err(|e| format!("{e:?}: an index found again"))?;
            }
            for (dev, ix, _) in self.probes[k].iter_mut().flatten() {
                if let Some(ix) = ix {
                    *ix = batch.again(dev, ix).map_err(|e| format!("{e:?}: a probe's index found again"))?;
                }
            }
        }
        Ok(())
    }

    /// Encodes stage `k` into `batch`, queued in its level (`encode_levels`); the component's own relations are
    /// `own`'s.
    fn encode_stage(&mut self, k: usize, batch: &mut mj::Batch, rep: &mut Report, own: &mut Own, names: &Interner) -> Result<(), String> {
        {
            let plan = Rc::clone(&self.plan);
            let s = &plan.stages[k];
            // A based cell's document is its page's in the node view's directory (decision 0724 §9): the chunk's,
            // over its values too (`Cells::node_view`). A stage that reads one with none bound read every cell's
            // document as none. A stage that reads nodes' texts binds its own (the long-text nodes', the same). With
            // no cells (a program over no batch), a value's document is its high word, as the host's.
            if mj::reads_cell_documents(&s.desc) && !mj::reads_node_texts(&s.desc) && let Some(cells) = plan.cells.as_ref() {
                let view = cells.node_view(Arc::clone(cells) as Arc<dyn std::any::Any + Send + Sync>).ok_or("a cell's document with no node view in place (its batch's directory on no device)")?;
                batch.node_texts(view).map_err(|e| format!("{e:?}: the node view"))?;
            }
            let (i, o) = self.io[k];
            match &s.kind {
                Kind::Pass => {}
                Kind::Map => {
                    let t = self.tables[i].as_ref().expect("the map's table");
                    batch.map(s.desc, t, i, &self.totals).map_err(|e| format!("{e:?}"))?;
                }
                Kind::Filter | Kind::Atom { .. } | Kind::Own { .. } | Kind::Verdict { .. } | Kind::Names | Kind::RowText { .. } | Kind::Witness { .. } => {
                    if let Err(why) = self.bind_stage(k, batch, rep, Some(own))? {
                        return Err(why.into());
                    }
                    let right = self.rels[k].as_ref().map(|(r, ix)| (&**r, ix.as_deref()));
                    let cap_in = self.caps[i];
                    if self.caps[o] == 0 {
                        // A view chosen by constants is read over its source's every row (`reads_source`): its rows
                        // are the view's own, which the constants choose. Sized by its source's, a scan's table held
                        // every row of `child` (the join scratch held at most rose from 93 to 141 MB, ab116). An own
                        // relation's rows are as many as it holds now (`Own::now`).
                        let nr = match &s.kind {
                            Kind::Atom { rel, .. } | Kind::Witness { rel, .. } if !self.consts[k].is_empty() => Some(rel.rows_guess()),
                            Kind::Own { rel, delta, .. } => own.now.get(&(*rel, *delta)).copied(),
                            _ => None,
                        };
                        self.caps[o] = self.guess(k, cap_in, nr.or(right.map(|r| r.0.rows)).unwrap_or(0), &own.growth);
                    }
                    let cap = self.caps[o];
                    // Past one table's share of the budget: a warning, counted, never a refusal (decision 0728).
                    if 8 * self.plan.nslots.max(1) * cap > table_max() {
                        crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "binding tables past one table's share of the Metal budget (decision 0728: a warning)", 1);
                    }
                    // Placed by its program (decision 0603 step 5): its rows' room the device's, from the rows its
                    // level counts; `cap` its rows as guessed.
                    let out = batch.table(self.plan.nslots, cap).map_err(|e| format!("{e:?}: a binding table of {cap} rows, {} slots", self.plan.nslots))?;
                    if let Some(c) = self.counter[k] {
                        for w in c..c + 1 + if s.desc.mode == mj::AGG || reads_names(s.desc.mode) { 0 } else { s.npassed + usize::from(mj::makes_texts(&s.desc)) } {
                            self.counters.set(w, 0);
                        }
                    }
                    if arena_texts(&s.desc) && k == self.first_textfn().unwrap_or(usize::MAX) {
                        // Its texts, and those of the text functions after it, go into this batch's arena: one value
                        // a content where its head's are found (`ROW_FIND_TEXT`).
                        self.arena = Some(batch.arena().map_err(|e| format!("{e:?}"))?);
                    }
                    if reads_names(s.desc.mode) {
                        dev_atoms(batch, names)?;
                    }
                    if mj::reads_node_texts(&s.desc) {
                        let nodes = self.plan.nodes.as_deref().expect("a plan reading nodes' texts binds their reads");
                        let view = node_view(nodes).ok_or("a node's text with no node view in place (its batch's directory on no device)")?;
                        batch.node_texts(view).map_err(|e| format!("{e:?}: the node view"))?;
                    }
                    let left = self.tables[i].as_ref().expect("the stage's input");
                    if s.desc.mode == mj::ROWTEXT {
                        // Its automaton, and its id in the one rolling cache: a test's (its verdicts) or the
                        // functions' (their texts).
                        let (auto, id) = match &s.kind {
                            Kind::RowText { auto, kept, .. } => (row_automaton(auto, names)?, *kept),
                            Kind::Verdict { table, test } => {
                                let a = Rc::new(mj::DevBytes::of(&table.automaton).map_err(|e| format!("{e:?}"))?);
                                (Some((a, [table.states, table.parts, 0, 0])), *test)
                            }
                            _ => (None, 0),
                        };
                        // A string join reads its relation by its keys, as a stage does (narrowed to the columns the
                        // device holds, its view's constants as keys).
                        let desc = if s.desc.agg[0] & 15 == mj::ROW_STRJOIN {
                            with_consts(self.places[k].as_deref().map_or(s.desc, |at| narrowed(s.desc, at)), &self.consts[k])
                        } else {
                            s.desc
                        };
                        batch.row_stage(desc, left, auto.as_ref().map(|(b, p)| (&**b, *p)), id, right, None, i, o, &self.totals, &self.counters, self.counter[k], &out)
                    } else {
                        let mut desc = with_consts(self.places[k].as_deref().map_or(s.desc, |at| narrowed(s.desc, at)), &self.consts[k]);
                        // A keyless stage's range read by two searches where its rows lie (`ranged`).
                        if let (Some(g), Some((rel, None))) = (&self.ranged[k], &self.rels[k]) {
                            desc = ranged(desc, g, rel, self.places[k].as_deref());
                        }
                        let desc = self.look_places[k].as_deref().map_or(desc, |at| narrowed_looks(desc, at));
                        let rest: Vec<(mj::Stage, &mj::DevRel, Option<&mj::DevIndex>)> = self.probes[k].iter().flatten().map(|(r, ix, b)| (*b, &**r, ix.as_deref())).collect();
                        if matches!(s.kind, Kind::Witness { .. }) {
                            batch.witness(desc, left, right.ok_or("a witness with no relation")?, self.screens[k].as_ref(), &rest, i, o, &self.totals, &out)
                        } else {
                            batch.stage(desc, left, right, &rest, self.screens[k].as_ref(), i, o, &self.totals, &self.counters, self.counter[k], &out)
                        }
                    }
                    .map_err(|e| format!("{e:?}: a stage's space for {cap_in} rows"))?;
                    self.tables[o] = Some(out);
                }
            }
        }
        Ok(())
    }

    /// Stage `k`'s relations made resident, once, as its stage reads them: an atom's where it lies (or a view read in
    /// place, `resident`), a witness's (`witness_resident`), a round's own relation's delta (`Own::get`, `own` a
    /// round's), a node's text's node view (decision 0287 §2). Its class job's records are bound from them, as its
    /// stage's are (`records`). Why it cannot be: no rows of its own relation, or a node view the device does not read.
    fn bind_stage(&mut self, k: usize, batch: &mut mj::Batch, rep: &mut Report, own: Option<&mut Own>) -> Result<Result<(), &'static str>, String> {
        let plan = Rc::clone(&self.plan);
        let s = &plan.stages[k];
        match (&s.kind, &self.rels[k]) {
            (Kind::Atom { rel, cols, looks }, None) => {
                // Its columns its program reads and those its lookups key on (`ACOL`).
                let mut need = right_cols(&s.desc);
                for (_, _, b) in looks {
                    need.extend((0..b.nkeys as usize).filter(|&q| b.key_kind[q] == mj::ACOL).map(|q| b.key_slot[q] as usize));
                }
                let (dev, ix, place, consts) = resident(rel, &need, cols, s.desc.mode, batch, rep)?;
                self.screens[k] = screen_of(rel, &s.desc)?;
                if !looks.is_empty() {
                    // Each lookup's columns: its own reads, those the program reads (`LOOK`), those a later
                    // lookup keys on (`LCOL`).
                    let read = |u: usize| -> Vec<usize> {
                        let mut v: Vec<usize> = (0..s.desc.ncols as usize).filter(|&x| s.desc.col_kind[x] == mj::LOOK && (s.desc.col_idx[x] >> 16) as usize == u).map(|x| (s.desc.col_idx[x] & 0xffff) as usize).collect();
                        for (_, _, b) in looks {
                            v.extend((0..b.nkeys as usize).filter(|&q| b.key_kind[q] == mj::LCOL && (b.key_slot[q] >> 16) as usize == u).map(|q| (b.key_slot[q] & 0xffff) as usize));
                        }
                        v
                    };
                    let mut probes = Vec::new();
                    let mut lplaces: Vec<Vector<u32>> = Vec::new();
                    for (u, (r, bcols, b)) in looks.iter().enumerate() {
                        let mut bneed = right_cols(b);
                        bneed.extend(read(u));
                        bneed.sort_unstable();
                        bneed.dedup();
                        let (bdev, bix, bplace, bconsts) = resident(r, &bneed, bcols, b.mode, batch, rep)?;
                        let mut b = with_consts(narrowed(*b, &bplace), &bconsts);
                        for q in 0..b.nkeys as usize {
                            if b.key_kind[q] == mj::ACOL {
                                b.key_slot[q] = place[b.key_slot[q] as usize];
                            } else if b.key_kind[q] == mj::LCOL {
                                let w = b.key_slot[q];
                                let at: &Vector<u32> = &lplaces[(w >> 16) as usize];
                                b.key_slot[q] = (w & !0xffff) | at[(w & 0xffff) as usize];
                            }
                        }
                        probes.push((bdev, bix, b));
                        lplaces.push(bplace);
                    }
                    self.probes[k] = Some(probes);
                    self.look_places[k] = Some(lplaces);
                }
                self.rels[k] = Some((dev, ix));
                self.places[k] = Some(place);
                self.consts[k] = consts;
            }
            (Kind::Witness { .. }, None) => self.witness_resident(k, batch, rep)?,
            (Kind::Own { rel, delta, cols }, None) => {
                let Some(d) = (match own {
                    Some(own) => own.get(*rel, *delta, cols, batch, rep)?,
                    None => None,
                }) else {
                    return Ok(Err("an own relation with no rows"));
                };
                self.rels[k] = Some(d);
            }
            (Kind::RowText { nodes: Some(nodes), .. }, None) => {
                // A node's text is read through its batch's `node` view in place (decision 0287 §2): the stage's probed
                // relation, which binds the directory and makes its slabs, the sources' among them, resident. Where
                // the device does not read every source, the host does.
                let Some((n, view)) = nodes.node_view() else { return Ok(Err("a node's text where the device does not read its batch's sources")) };
                let dev = mj::DevRel::view(5, n, view).map_err(|e| format!("{e:?}: the node view a node's text is read through"))?;
                rep.in_place += 1;
                self.rels[k] = Some((Rc::new(dev), None));
            }
            _ => {}
        }
        Ok(Ok(()))
    }

    /// Witness stage `k`'s relations made resident (`resident`): its first atom's, with the columns its stage reads and
    /// those its probes key on, and each probe's, its keys of the first atom's columns at their places there.
    fn witness_resident(&mut self, k: usize, batch: &mut mj::Batch, rep: &mut Report) -> Result<(), String> {
        let plan = Rc::clone(&self.plan);
        let s = &plan.stages[k];
        let Kind::Witness { rel, cols, rest } = &s.kind else { return Ok(()) };
        let mut need = right_cols(&s.desc);
        for (_, _, b) in rest {
            need.extend((0..b.nkeys as usize).filter(|&q| b.key_kind[q] == mj::ACOL).map(|q| b.key_slot[q] as usize));
        }
        let (dev, ix, place, consts) = resident(rel, &need, cols, s.desc.mode, batch, rep)?;
        self.screens[k] = screen_of(rel, &s.desc)?;
        let mut probes = Vec::new();
        for (r, bcols, b) in rest {
            let (bdev, bix, bplace, bconsts) = resident(r, &right_cols(b), bcols, b.mode, batch, rep)?;
            let mut b = with_consts(narrowed(*b, &bplace), &bconsts);
            for q in 0..b.nkeys as usize {
                if b.key_kind[q] == mj::ACOL {
                    b.key_slot[q] = place[b.key_slot[q] as usize];
                }
            }
            probes.push((bdev, bix, b));
        }
        self.rels[k] = Some((dev, ix));
        self.places[k] = Some(place);
        self.consts[k] = consts;
        self.probes[k] = Some(probes);
        Ok(())
    }

    /// Encodes its head's rows made distinct, as the store keeps them (fewer rows back to the host), after its last
    /// stage.
    fn encode_head(&mut self, batch: &mut mj::Batch) -> Result<(), String> {
        if self.raw {
            return Ok(());
        }
        let last = self.io.last().map_or(0, |io| io.1);
        let table = self.tables[last].as_ref().expect("the last table");
        // Its room: the guess while its batch runs, the rows the device wrote once it is done (a stage not run again).
        let room = table.room();
        let uniq = batch.table(self.uniq_cols.len(), room).map_err(|e| format!("{e:?}: the head's table of {room} rows"))?;
        match &self.key {
            Some(key) => batch.dedup_sorted(table, &self.uniq_cols, last, self.totals.len - 1, &self.totals, &uniq, None, key),
            None => batch.dedup(table, &self.uniq_cols, last, self.totals.len - 1, &self.totals, &uniq),
        }
        .map_err(|e| format!("{e:?}: the head's dedup over {room} rows"))?;
        self.uniq = Some(uniq);
        Ok(())
    }

}

/// Encodes `runs` (each with its first stage) into `batch`, level-major (decision 0601): every run's stage at a depth
/// before any run's next, then their heads' dedups. A batch launches a level at a time (`mj::Batch::flush`), each
/// kernel once for its level's jobs, so a stratum's launches are its depths', not its rules'. The component's own
/// relations are `own`'s.
fn encode_levels(runs: &mut [(&mut Run<'_>, usize)], batch: &mut mj::Batch, rep: &mut Report, own: &mut Own, names: &Interner) -> Result<(), String> {
    // The batch's arena, shared by its runs' texts, one value a content where a run's head's are found
    // (`ROW_FIND_TEXT`): asked before any run's first text makes it.
    if runs.iter().any(|(r, _)| r.plan.found.iter().any(|&f| f)) {
        batch.texts_canonical().map_err(|_| "a found head's texts in an arena made plain")?;
    }
    let depth = runs.iter().map(|(r, _)| r.plan.stages.len()).max().unwrap_or(0);
    // Each run's stage records (`mj::Batch::records`, where it captures): its label's count.
    let mut records = vec![0usize; runs.len()];
    for k in 0..depth {
        for (x, (r, from)) in runs.iter_mut().enumerate() {
            if k >= *from && k < r.plan.stages.len() {
                let before = batch.records;
                r.encode_stage(k, batch, rep, own, names)?;
                records[x] += batch.records - before;
            }
        }
    }
    // Each head made distinct from its last table.
    for (r, _) in runs.iter_mut() {
        r.encode_head(batch)?;
    }
    // The join lab's captures (`join_capture`): each run's shape, rule, work (its inputs' rows) and stage records,
    // named on the launch that runs it.
    if batch.capturing() {
        for (x, (r, _)) in runs.iter().enumerate() {
            let work = r.rels.iter().flatten().map(|(rel, _)| rel.rows as u64).sum::<u64>().max(1);
            let shape = r.shape.get_or_init(|| shape_of(r, &r.plan).name()).clone();
            let rule = format!("rule {:016x}", r.plan.key);
            batch.label(mj_capture::Label { shape, rule, work, stratum: r.stratum, records: records[x] });
        }
        batch.records = 0;
    }
    Ok(())
}

impl<'p> Run<'p> {
    /// Its first text function's stage: a run that runs again in a new batch runs again from it (or before), its
    /// texts all in the new batch's arena.
    fn first_textfn(&self) -> Option<usize> {
        self.plan.stages.iter().position(|s| arena_texts(&s.desc))
    }

    /// Whether it makes texts into its arena: a text stage's, or its head's.
    fn makes_texts(&self) -> bool {
        self.plan.stages.iter().any(|s| makes_text(s.desc.mode)) || self.plan.arena.iter().any(|&a| a)
    }

    /// Whether its texts found the arena full and it could not grow (`mj::Arena::grow`): its jobs wanted past its room.
    fn arena_full(&self) -> bool {
        self.plan.stages.iter().any(|s| arena_texts(&s.desc)) && self.arena.as_ref().is_some_and(|a| a.wanted() > a.cap())
    }

    /// Why its rows are not the CPU's, once it ran: an aggregate's sum past 64 bits (the CPU's fold holds 128).
    fn failed(&self) -> Option<String> {
        let set = |mode| self.plan.stages.iter().zip(&self.counter).any(|(s, c)| s.desc.mode == mode && c.is_some_and(|c| self.counters.get(c) != 0));
        if set(mj::AGG) {
            return Some("an aggregate's sum past 64 bits".to_owned());
        }
        if self.plan.stages.iter().zip(&self.counter).any(|(s, c)| makes_text(s.desc.mode) && c.is_some_and(|c| self.counters.get(c) & mj::TEXTFN_HOST != 0))
        {
            return Some("lower of a name past ASCII (Unicode's mapping is the host's)".to_owned());
        }
        if self.arena_full() {
            return Some(format!("its texts past the device's text arena of {} bytes", arena_max()));
        }
        let bit = |b: u32| self.plan.stages.iter().zip(&self.counter).any(|(s, c)| reads_names(s.desc.mode) && c.is_some_and(|c| self.counters.get(c) & b != 0));
        // A join's node text (`mj::ARITH_NODE_TEXT`) of a node the node view does not hold: its word past its counts.
        if self.plan.stages.iter().zip(&self.counter).any(|(s, c)| !reads_names(s.desc.mode) && mj::makes_texts(&s.desc) && c.is_some_and(|c| self.counters.get(c + 1 + s.npassed) & mj::TEXTFN_UNHELD != 0)) {
            return Some("a node's text no read of its batch's tape finds (a comment no node is, or a node of no document of the batch's)".to_owned());
        }
        if bit(mj::TEXTFN_UNHELD) {
            // A node's text no tape read finds sets the same bit (`OPND_NODE`): a comment no node is, or a node of
            // no document of the batch's.
            let nodes = self.plan.stages.iter().zip(&self.counter).any(|(s, c)| reads_names(s.desc.mode) && mj::reads_node_texts(&s.desc) && c.is_some_and(|c| self.counters.get(c) & mj::TEXTFN_UNHELD != 0));
            return Some(if nodes { "a node's text no read of its batch's tape finds (a comment no node is, or a node of no document of the batch's)" } else { "a text read of a symbol the atoms directory does not hold" }.to_owned());
        }
        if self.plan.stages.iter().zip(&self.counter).any(|(s, c)| s.desc.mode == mj::TEXTOP && c.is_some_and(|c| self.counters.get(c) & mj::TEXTFN_HOST != 0)) {
            return Some("a text test of a bound pattern holding the set separator (a set of patterns)".to_owned());
        }
        // A 16z view's blocks: a read that found no room in its batch's cache read the dead entry (0353 step 4b). A
        // witness stage's views (`probes`) as much as a scanned one's: a membership whose read found no room would fail
        // its row, and the stratum's rows go missing with nothing refused.
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if self.rels.iter().flatten().map(|(r, _)| r).chain(self.probes.iter().flatten().flatten().map(|(r, ..)| r)).filter_map(|r| r.view.as_ref()).any(|v| v.cache_failed() > v.failed) {
            return Some("a 16z block found no room in its batch's cache".to_owned());
        }
        None
    }

    /// The device bytes of its tables.
    fn bytes(&self) -> usize {
        self.tables.iter().chain(std::iter::once(&self.uniq)).flatten().map(mj::Table::bytes).sum()
    }

    /// The first stage whose rows overflowed its table, with its true count; the counts of every stage before are
    /// final. A placed table's room is its rows (decision 0603 step 5): never past, before its batch is done or after
    /// (`Table::device_sized`; `placed` is false once it is done, and its count is then past the host's guess).
    fn overflow(&self) -> Option<(usize, usize)> {
        self.plan.stages.iter().enumerate().find_map(|(k, _)| {
            let (i, o) = self.io[k];
            if i == o || self.tables[o].as_ref().is_some_and(mj::Table::device_sized) {
                return None;
            }
            let n = self.totals.get(o) as usize;
            (n > self.caps[o]).then_some((k, n))
        })
    }
}

/// Runs the seed joins `rules` (each: its plan, its rule, its head relation) on the device, their head rows into
/// `fresh` as the CPU's run would add them. Returns each rule's head rows (before the store's set). The rules go in
/// as few submissions as their tables' space allows (`BATCH_MAX`): one, for most strata.
pub(in crate::code_rule_dsl) fn run(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    run_(rules, store, names, fresh)
}

fn run_(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    let why = match classes(rules, store, names) {
        Ok(cs) => return on_lane("stratum join classes", rules.len(), || run_classes(rules, cs, store, names, fresh)),
        Err(why) => why,
    };
    let rows = on_lane("stratum joins", rules.len(), || run_here(rules, store, names, fresh))?;
    LAST.with_borrow_mut(|l| {
        if let Some(r) = l {
            r.classes_refused = Some(why);
        }
    });
    Ok(rows)
}

/// Decision 0724 step 4: the stratum's live rules (`live`) as the device's join classes run them, each its class's
/// one chain of phases (`rerail_join_classes::device::run`) reading its inputs where their blocks hold them, with the
/// head's rows it holds already, where it holds some, in their block: or why one has none, counted (the stratum is
/// then the join program's).
fn classes(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner) -> Result<Vec<(usize, super::DeviceClass, Option<crate::code_rule_dsl::facts::rows::InBlock>)>, &'static str> {
    let refuse = |why: &'static str| {
        crate::code_rule_dsl::logic::lanes::prof::count("join classes (decision 0724)", why, 1);
        Err(why)
    };
    let mut out = Vec::new();
    for k in live(rules) {
        let (_, j, h) = rules[k];
        let c = match super::device_class(j, &[], &super::Inputs, &names.atoms) {
            Ok(c) => c,
            Err(why) => return refuse(why),
        };
        let rel = &store.rels[h];
        let held = if rel.n == 0 {
            None
        } else {
            let Some(b) = rel.in_block() else { return refuse("a head whose rows are in no one block") };
            Some(b)
        };
        out.push((k, c, held));
    }
    Ok(out)
}

/// The hashed indexes a stratum's classes probe that their relations have not built (`DeviceClass::wants`), and the
/// every-column index of the rows a head holds: built in the classes' own launch (`IndexBuild`, `parts.uglykl`'s
/// `class_index`, the fixes' "index builds in the classes"), in room reserved in their blocks under each block's index
/// lock (`Facts::ix`), as the join program's builds are (`Batch::index`). Marked built once the launch's work is done
/// (`built`); given back where it never ran (dropped before).
#[derive(Default)]
struct ClassIndexes {
    rooms: Vec<(crate::code_rule_dsl::facts::rows::InBlock, rerail_blocks::relation::IndexRoom)>,
    hits: u32,
    done: bool,
    /// The indexes its classes read that another launch or batch built: found built, or taken from a build another
    /// batch committed (`Report::class_indexes_found`).
    found: u32,
    /// Its builds told to their blocks (`tell`): another batch's probe takes one (`InFlight`) rather than build it
    /// again.
    told: bool,
}

impl ClassIndexes {
    /// `b`'s index on `key` (its rows `0..b.rows`), the rule's block `slot` it lies in: found built, taken from
    /// another batch's build, one this stratum builds already, or room reserved for it, its build added to `builds`.
    fn index(&mut self, b: &crate::code_rule_dsl::facts::rows::InBlock, key: &[u16], slot: usize, builds: &mut Vec<rerail_join_classes::device::IndexBuild>) -> Result<usize, String> {
        use rerail_blocks::relation::RelationW;
        let r = b.relation();
        if let Some((_, room)) = self.rooms.iter().find(|(x, room)| Arc::ptr_eq(&x.facts, &b.facts) && x.at == b.at && room.key[..room.ncols] == *key && room.rows_n == b.rows) {
            return Ok(room.index);
        }
        let taken = {
            let mut held = b.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(i) = r.find_index_from(key, 0, b.rows) {
                self.hits += 1;
                self.found += 1;
                return Ok(i);
            }
            match held.iter_mut().find(|f| f.at == b.at && f.room.key[..f.room.ncols] == *key && f.room.from == 0 && f.room.rows_n == b.rows) {
                // Another batch's build, its work committed: taken (never given back while lent), waited for below.
                Some(f) => {
                    f.lent += 1;
                    self.hits += 1;
                    Some((f.room, f.done.clone(), f.whole.clone()))
                }
                None => {
                    // SAFETY: under the block's index lock; the relation's rows `0..b.rows` are written (an input's).
                    let room = unsafe { r.try_reserve_index_from(&b.facts.block, key, 0, b.rows) }.ok_or("no room in its block for an index the classes build")?;
                    let n32 = |x: usize, what: &str| u32::try_from(x).map_err(|_| format!("an index's {what} past 4 GB of its block"));
                    builds.push(rerail_join_classes::device::IndexBuild {
                        block: slot,
                        rel: n32(b.at, "relation")?,
                        first: 0,
                        n: b.rows,
                        key: key.to_vec(),
                        mask: u32::try_from(room.mask).map_err(|_| "an index of more than 2^32 buckets")?,
                        offs: n32(room.offs, "buckets")?,
                        rows: n32(room.rows, "rows")?,
                        marks: n32(room.marks, "marks")?,
                    });
                    let index = room.index;
                    self.rooms.push((b.clone(), room));
                    return Ok(index);
                }
            }
        };
        let (room, done, whole) = taken.expect("taken");
        if !rerail_accel_gpu::gpu::join::Submitted::watching(&done).wait_ok().1 || !whole() {
            return Err("an index another batch's build left unbuilt".into());
        }
        self.found += 1;
        Ok(room.index)
    }

    /// Its builds, their launch's work committed (`done`, the wave's batch's submission), told to their blocks
    /// (`Facts::ix`), as the join program's are (`Batch::submit_open`): a probe of a batch committed after takes one
    /// (`index`), waiting on `done`, rather than build it again. A launch that runs again on its own (a room ran past)
    /// builds none again: its first's builds are its.
    fn tell(&mut self, done: &Arc<rerail_accel::gpu::shared::Flushed>) {
        for (b, room) in &self.rooms {
            let mut held = b.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            held.push(crate::code_rule_dsl::facts::rows::InFlight { at: b.at, room: *room, done: Arc::clone(done), lent: 0, whole: Arc::new(|| true) });
        }
        self.told = !self.rooms.is_empty();
    }

    /// `b`'s build of `room` taken from its block's builds told (`tell`), under its index lock (`held`): whether another
    /// batch took it (its work reads it, so its room is never given back).
    fn forget(&self, b: &crate::code_rule_dsl::facts::rows::InBlock, room: &rerail_blocks::relation::IndexRoom, held: &mut Vec<crate::code_rule_dsl::facts::rows::InFlight>) -> bool {
        let mut lent = false;
        if self.told {
            held.retain(|f| {
                let this = f.at == b.at && f.room.index == room.index;
                lent |= this && f.lent > 0;
                !this
            });
        }
        lent
    }

    /// Each class's wanted indexes (`DeviceClass::wants`) found or reserved, its parts' index set: each class's builds.
    fn of_classes<'c>(&mut self, cs: impl Iterator<Item = &'c mut super::DeviceClass>) -> Result<Vec<Vec<rerail_join_classes::device::IndexBuild>>, String> {
        let mut all = Vec::new();
        for c in cs {
            // Keyed relation parts not in `wants` already found their index built in `device_class` (`index_or_wanted`).
            let probed = c.parts[..c.chain.len()].iter().filter(|p| p.nkeys > 0 && !p.is_view() && p.map == u32::MAX && p.hof == u32::MAX).count();
            self.hits += probed.saturating_sub(c.wants.len()) as u32;
            let mut builds = Vec::new();
            for (part, at, key) in std::mem::take(&mut c.wants) {
                let b = c.blocks[at].clone();
                c.parts[part].index = self.index(&b, &key, at, &mut builds)? as u32;
            }
            all.push(builds);
        }
        Ok(all)
    }

    /// The launch's work done: each index it built marked built, or given back where another batch built it meanwhile
    /// (a later probe finds that one). How many it built.
    fn built(&mut self) -> u32 {
        use rerail_blocks::relation::RelationW;
        let n = self.rooms.len() as u32;
        for (b, room) in std::mem::take(&mut self.rooms) {
            let r = b.relation();
            let mut held = b.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            let lent = self.forget(&b, &room, &mut held);
            let other = r.find_index_from(&room.key[..room.ncols], room.from, room.rows_n).is_some_and(|i| i != room.index);
            // Built, and another batch read it, but another's is the relation's: its room kept, never found.
            if other && lent {
                continue;
            }
            // SAFETY: the launch's work, which built it, has completed; `b` keeps the relation.
            unsafe {
                if other {
                    r.give_back_index(&b.facts.block, &room);
                } else {
                    r.index_built(&room);
                }
            }
        }
        self.done = true;
        n
    }
}

impl Drop for ClassIndexes {
    /// Rooms of a launch that never ran (or failed): given back.
    fn drop(&mut self) {
        use rerail_blocks::relation::RelationW;
        if self.done {
            return;
        }
        for (b, room) in std::mem::take(&mut self.rooms) {
            let mut held = b.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            // Taken by another batch, whose work reads it after this one's: its room kept, never found (not built).
            if self.forget(&b, &room, &mut held) {
                continue;
            }
            // SAFETY: no work reads or writes it now; no reader was given it outside the launch.
            unsafe { b.relation().give_back_index(&b.facts.block, &room) };
        }
    }
}

/// The rules `classes` ran on the device, the stratum one launch (`join_classes::device::run_stratum`): each head's
/// rows written into one relation of its own (`Part::for_writes`), distinct across its rules and none the head holds
/// (their every-column index found or built first), the lot `fresh` takes. Rows per head, at its first rule's place.
fn run_classes(rules: &[(&Plan, &JoinRule, usize)], cs: Vec<(usize, super::DeviceClass, Option<crate::code_rule_dsl::facts::rows::InBlock>)>, store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device join classes".into());
    // The wave's work first, as a batch of its own commits it (`direct_batch`, Q48): the indexes the classes find
    // may be its.
    commit_wave()?;
    let st = ClassStratum::new(rules, cs, store, names, Some(fresh))?;
    let ran = {
        let (runs, hruns) = st.runs();
        rerail_join_classes::device::run_stratum(&runs, &hruns)?
    };
    let rep = Report { rules: rules.len() as u32, ..Report::default() };
    st.finish(rules, ran, rep, fresh)
}

/// A stratum the join classes run (`run_classes`, or a wave's `submit_` to `resume_`): its live rules' classes, each
/// head's relation of its own (the rows it holds and their index), each rule's head and its queues' first room.
struct ClassStratum {
    cs: Vec<(usize, super::DeviceClass, Option<crate::code_rule_dsl::facts::rows::InBlock>)>,
    heads: Vec<(usize, Part, crate::code_rule_dsl::facts::rows::InBlock, Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>)>,
    of: Vec<usize>,
    most: Vec<usize>,
    /// The atoms' directory its text parts read symbols through, where a rule has one.
    atoms: Option<rerail_join_classes::device::Atoms>,
    /// The automata its text tests walk (their block), where a rule has one, and the store's atoms whose one rolling
    /// cache keeps their verdicts.
    automata: Option<(Arc<crate::code_rule_dsl::text::automata::Automata>, Arc<crate::content_store::atoms::Atoms>)>,
    /// The store's atoms, which name its heads' made texts no atom was (`name_class_texts`).
    store_atoms: Arc<crate::content_store::atoms::Atoms>,
    /// Each head's relation's first order, where its launch sorts its rows into it (`HeadRun::sort`): every column, a
    /// set head's (no fold), of no made texts (named after the launch, a text's value is no symbol yet).
    sorts: Vec<Option<Vec<u32>>>,
    /// Each head's first order where its rules make texts (every column, no fold): sorted into it on the device once
    /// the host has named them (`name_class_texts`, then `sort_head`), so its rows lie in an order (AD-015).
    named_sorts: Vec<Option<Vec<u32>>>,
    /// The indexes its launch builds (`ClassIndexes`), and each rule's builds (`RuleRun::indexes`).
    indexes: ClassIndexes,
    builds: Vec<Vec<rerail_join_classes::device::IndexBuild>>,
    /// Each rule's views read in place (`view_binds`).
    views: Vec<Option<rerail_join_classes::device::ViewBinds>>,
}

/// What `c`'s views read in place reach (`DeviceClass::views`), bound among its run's slots, its kernel compiled for
/// their tape format as the program's stages are (`metal_join::view_source`); its `has` axes' sets made. None where it
/// reads none.
fn view_binds(c: &super::DeviceClass) -> Result<Option<rerail_join_classes::device::ViewBinds>, String> {
    let Some(first) = c.views.first() else { return Ok(None) };
    let mut b = rerail_join_classes::device::ViewBinds {
        format: if c.views.iter().all(|v| v.1.format == first.1.format) { first.1.format } else { 0 },
        ..Default::default()
    };
    if b.format != 0 {
        let at = std::mem::offset_of!(rerail_clif::view::TapeView, format);
        b.prelude = format!("#define clif_view(v,a) (((a)=={at}u)?{}u:(v)[(a)/4u])\n", b.format);
    }
    for (part, v, has) in &c.views {
        b.reads.extend(v.buffers.iter().cloned());
        b.fixed.extend(v.fixed.iter().cloned());
        b.caches.extend(v.caches.iter().filter_map(|z| z.buffer.clone()));
        if let Some(kinds) = has {
            b.has_set(*part, kinds)?;
        }
    }
    Ok(Some(b))
}

/// Whether a read of `c`'s views found no room in its batch's 16z cache (decision 0353 step 4b): it read the dead
/// entry, and its stratum's rows are the CPU's, as the program's stage refuses them (`Run::refused`).
fn view_misread(c: &super::DeviceClass) -> bool {
    c.views.iter().any(|v| v.1.cache_failed() > v.1.failed)
}

/// A head's `n` rows said sorted by its launch (`HeadRun::sort`), checked to lie strictly ascending in `order` (its
/// relation's first order), each row against the one before: the store takes them as they lie and sorts nothing.
#[cfg(feature = "test-hooks")]
fn lies_in_order(part: &Part, n: u32, order: &[u32]) -> Result<(), String> {
    runs_in_order(part, 0, n, order)
}

/// `lies_in_order` of rows `from..end` (a round's run).
#[cfg(feature = "test-hooks")]
fn runs_in_order(part: &Part, from: u32, end: u32, order: &[u32]) -> Result<(), String> {
    let key = |i: u32| order.iter().map(|&c| part.get(i, c as usize)).collect::<Vec<i64>>();
    for i in from.saturating_add(1)..end {
        if key(i - 1) >= key(i) {
            return Err(format!("a head said sorted on the device: row {i} {:?} not after row {} {:?}", key(i), i - 1, key(i - 1)));
        }
    }
    Ok(())
}

/// Whether a stratum's heads are sorted on the device into their first order (`ClassStratum::sorts`). Off with
/// `RERAIL_CLASSES_SORT=host` (the store then sorts them as it settles), for a test or a measure.
fn head_sorted() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASSES_SORT").ok().is_none_or(|v| v != "host")
}

/// The atoms' directory of the store's atoms now, for classes whose parts read or make texts (`texts`; none else).
fn class_atoms(texts: bool, names: &Interner) -> Result<Option<rerail_join_classes::device::Atoms>, String> {
    if !texts {
        return Ok(None);
    }
    rerail_join_classes::device::Atoms::new(names.atoms.runs()).map(Some).map_err(|e| format!("{e}: the atoms directory"))
}

impl ClassStratum {
    fn new(rules: &[(&Plan, &JoinRule, usize)], cs: Vec<(usize, super::DeviceClass, Option<crate::code_rule_dsl::facts::rows::InBlock>)>, store: &Store, names: &Interner, fresh: Option<&[Fresh]>) -> Result<ClassStratum, String> {
        // The stratum's heads, each its relation of its own, the rows it holds and their index.
        let mut heads: Vec<(usize, Part, crate::code_rule_dsl::facts::rows::InBlock, Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>)> = Vec::new();
        // Each rule's rows out, guessed: a chain that does not fan out makes at most its scan's rows; one that does,
        // the planner's estimate of its last stage (`EST_MARGIN` over), at least its scan's. A head's first room
        // their sum, so its stratum is one launch where the guess holds (past it, the room grows and it is launched
        // again).
        let guess = |k: usize, c: &super::DeviceClass| {
            let scanned = c.blocks.first().map_or(0, |b| b.rows as usize);
            if !c.chain.contains(&"Probe") {
                return scanned;
            }
            // A guess at most `GUESS_MOST`: past it, its room grows to what the launch wanted.
            rules[k].0.est.iter().rev().flatten().next().map_or(scanned, |&e| ((e * EST_MARGIN).ceil() as usize).min(rerail_join_classes::device::GUESS_MOST).max(scanned))
        };
        let mut room: Vec<(usize, usize)> = Vec::new();
        for (k, c, _) in &cs {
            let h = rules[*k].2;
            match room.iter_mut().find(|r| r.0 == h) {
                Some(r) => r.1 += guess(*k, c),
                None => room.push((h, guess(*k, c))),
            }
        }
        let mut of = Vec::with_capacity(cs.len());
        for (k, _, held) in &cs {
            let h = rules[*k].2;
            let at = match heads.iter().position(|x| x.0 == h) {
                Some(at) => at,
                None => {
                    let rows = room.iter().find(|r| r.0 == h).map_or(1, |r| r.1).max(1);
                    // Beside the head's rows (the wave's lot placed last, else its relation's), so a reader binds
                    // them and these as one relation (`Rows::links`).
                    let part = store.rels[h].part_beside(fresh.and_then(|f| f[h].last_placed()), rows);
                    let hb = part.in_block(0);
                    // Its every-column index found or built in the launch (below).
                    let held = held.as_ref().map(|b| (b.clone(), 0));
                    heads.push((h, part, hb, held));
                    heads.len() - 1
                }
            };
            of.push(at);
        }
        // Each head's dedup chosen from its class rules' facts (decision 0747, `rerail_join_classes::dedup`): the rules
        // of a head share its distinct table, so the facts are theirs.
        // Its key (`HeadKey`, decision 0747 step 3): every column of its first order, packed under its bounds (its
        // rules' and the rows it holds, `head_bounds`), of no made text (an arena's value, no bounds).
        let bounds = head_bounds(rules, store);
        let key_of = |h: usize| {
            let rel = &store.rels[h];
            let order = rel.first_order();
            let whole = order.len() == rel.k && (0..rel.k).all(|c| order.contains(&c));
            let made = cs.iter().any(|(k, c, _)| rules[*k].2 == h && !c.made.is_empty());
            (whole && !made && !rel.folds()).then(|| bounds.get(&h).and_then(|b| HeadKey::of(order, b))).flatten()
        };
        let dedup_of = |h: usize| {
            let into: Vec<&JoinRule> = cs.iter().filter(|(k, ..)| rules[*k].2 == h).map(|(k, ..)| rules[*k].1).collect();
            let key = key_of(h);
            let facts = DedupFacts {
                at_most_one: super::one_row_of_constants(into.iter().copied()),
                proven: into.len() == 1 && super::makes_distinct_rows(into[0], store),
                bitmap: key.as_ref().is_some_and(|k| k.bits <= rerail_join_classes::dedup::BITMAP_BITS_MAX),
                key_bits: key.as_ref().map(|k| k.bits),
                ..DedupFacts::default()
            };
            let chosen = choose(&facts);
            crate::code_rule_dsl::logic::profile::decision("class set dedup", || format!("{}: {facts:?}", chosen.name()));
            // The head's one choice, its rules' (`take_chosen`).
            #[cfg(feature = "test-hooks")]
            CHOSEN.with_borrow_mut(|c| c.push((h, format!("{}: {facts:?}", chosen.name()))));
            (chosen, key)
        };
        let dedups: Vec<(rerail_join_classes::dedup::DedupChoice, Option<HeadKey>)> = heads.iter().map(|(h, ..)| dedup_of(*h)).collect();
        let mut cs = cs;
        // The indexes its probes read that are not built, and the held rows' every-column index (as the join program
        // indexes them): found, or built in the launch before its rules.
        let mut indexes = ClassIndexes::default();
        let mut builds = indexes.of_classes(cs.iter_mut().map(|(_, c, _)| c))?;
        for (i, ((_, c, _), &at)) in cs.iter_mut().zip(&of).enumerate() {
            let k = store.rels[heads[at].0].k;
            let slot = c.blocks.len() + 1;
            let (_, _, hb, held) = &mut heads[at];
            let emit = c.parts.last_mut().expect("an emit's record");
            emit.rel = hb.at as u64;
            let (chosen, key) = &dedups[at];
            // Its key packed as its codec says (a bitmap's its bits); one its codec cannot hold (64 bits: no word's
            // compare and swap claims it) keeps places, a bitmap's that cannot a table.
            *emit = emit.deduped(chosen.method);
            let bits = chosen.method == DedupMethod::BitmapSort;
            match key.as_ref().and_then(|key| emit.keyed(chosen.codec, &key.parts)) {
                Some(keyed) => *emit = keyed,
                None if bits => *emit = emit.deduped(DedupMethod::Whole),
                None => {}
            }
            let bits = emit.dedup == DedupMethod::BitmapSort.code();
            if let Some((b, index)) = held {
                if bits {
                    // Its held rows as bits (`class_bits`): no index of them read.
                    *emit = emit.holding_bits(b.at as u64).killed(b.dead as u64);
                    continue;
                }
                let all: Vec<u16> = (0..k as u16).collect();
                *index = indexes.index(b, &all, slot, &mut builds[i])?;
                // The rows it holds, their dead ones marked by their kills' bits (`InRel::in_block`).
                *emit = emit.holding(b.at as u64, *index).killed(b.dead as u64);
            }
        }
        // A rule's queues' first room: the most rows the planner expects of a stage of it.
        let most = cs.iter().map(|(k, ..)| rules[*k].0.est.iter().flatten().fold(0.0_f64, |m, &e| m.max(e * EST_MARGIN)).ceil() as usize).collect();
        let atoms = class_atoms(cs.iter().any(|c| c.1.texts), names)?;
        let automata = cs.iter().any(|c| c.1.automata || c.1.kept).then(|| (crate::code_rule_dsl::text::automata::automata(), Arc::clone(&names.atoms)));
        // Each head's first order where it is sorted on the device: by its launch, or, where its rules make texts, once
        // they are named (`named_sorts`).
        let (sorts, named_sorts): (Vec<Option<Vec<u32>>>, Vec<Option<Vec<u32>>>) = heads.iter().map(|(h, ..)| {
            let rel = &store.rels[*h];
            let order = rel.first_order();
            let whole = order.len() == rel.k && (0..rel.k).all(|c| order.contains(&c));
            let made = cs.iter().any(|(k, c, _)| rules[*k].2 == *h && !c.made.is_empty());
            let order = (whole && !rel.folds() && head_sorted()).then(|| order.iter().map(|&c| c as u32).collect::<Vec<u32>>());
            if made { (None, order) } else { (order, None) }
        }).unzip();
        let views = cs.iter().map(|(_, c, _)| view_binds(c)).collect::<Result<_, String>>()?;
        Ok(ClassStratum { cs, heads, of, most, atoms, automata, store_atoms: Arc::clone(&names.atoms), sorts, named_sorts, indexes, builds, views })
    }

    /// Its rules and heads as the device runs them.
    fn runs(&self) -> (Vec<rerail_join_classes::device::RuleRun<'_>>, Vec<rerail_join_classes::device::HeadRun<'_>>) {
        use rerail_join_classes::device::{HeadRun, RuleRun};
        let runs = self.cs.iter().zip(&self.of).zip(&self.most).zip(&self.builds).zip(&self.views).map(|(((((_, c, _), &at), &most), builds), views)| RuleRun { chain: &c.chain, parts: &c.parts, blocks: c.blocks.iter().map(|b| &*b.facts.block).collect(), fars: c.fars.iter().map(|f| f.as_ref().map(|(f, at)| (&*f.block, *at as u32))).collect(), head: at, guess: most, atoms: self.atoms.as_ref().filter(|_| c.texts), automata: self.automata.as_ref().filter(|_| c.automata).map(|a| a.0.block()), kept: self.automata.as_ref().filter(|_| c.automata || c.kept).map(|a| (a.1.kept().block(), a.1.kept().at())), indexes: builds, screens: c.screens.iter().map(|k| &*k.in_block().facts().block).collect(), views: views.as_ref() }).collect();
        let hruns = self.heads.iter().zip(&self.sorts).map(|((_, _, hb, held), sort)| HeadRun { block: &hb.facts.block, rel: hb.relation(), held: held.as_ref().map(|(b, _)| &*b.facts.block), rows: 0, sort: sort.as_deref(), lat: None }).collect();
        (runs, hruns)
    }

    /// Its run done (`ran`): each head's rows to `fresh`, as they lie; `rep` its report so far. Rows per head, at its
    /// first rule's place.
    fn finish(mut self, rules: &[(&Plan, &JoinRule, usize)], ran: rerail_join_classes::device::StratumRan, mut rep: Report, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
        // The launch's work is done: the indexes it built are its relations' now.
        rep.class_indexes = self.indexes.built();
        rep.sort_hits += self.indexes.hits;
        rep.class_indexes_found = self.indexes.found;
        let count = |what: &'static str, n: u64| crate::code_rule_dsl::logic::lanes::prof::count("join classes (decision 0724)", what, n);
        if ran.over {
            return Err("a sum past 64 bits in a join class".into());
        }
        if self.cs.iter().any(|(_, c, _)| view_misread(c)) {
            return Err("a 16z block found no room in its batch's cache".into());
        }
        let ClassStratum { cs, heads, store_atoms, sorts, named_sorts, of: self_of, .. } = self;
        #[cfg(feature = "test-hooks")]
        let sorts_of: HashMap<usize, Vec<u32>> = heads.iter().zip(&sorts).filter_map(|((h, ..), s)| Some((*h, s.clone()?))).collect();
        #[cfg(not(feature = "test-hooks"))]
        drop(sorts);
        let mut out = rerail_blocks::vector![0; rules.len()];
        rep.classes = cs.len() as u32;
        let hs: Vec<usize> = heads.iter().map(|x| x.0).collect();
        let emits: Vec<&rerail_join_classes::device::ClassPart> = cs.iter().map(|(_, c, _)| c.parts.last().expect("an emit")).collect();
        rep.dedups.extend(class_dedup_stats(&hs, &self_of, &emits, &ran.dedup, 1));
        // Each rule's counts per step, as its class's on the CPU (`DeviceClass::step_counts`).
        for ((k, c, _), (counts, passed)) in cs.iter().zip(ran.counts.iter().zip(&ran.passed)) {
            class_counted(rules[*k].0.key, rules[*k].1, c, counts, passed);
        }
        // Every relation a class reads is read in its block, where it lies.
        rep.in_place = cs.iter().map(|c| c.1.blocks.len() as u32).sum();
        // Its views walked by a kind's lists (`CPW_KIND`, the program's `by_kind`).
        rep.kind_walks += kind_walks(cs.iter().map(|c| &c.1));
        // Its launches: its first, and those run again where a room ran past (retries for capacity, `reruns`); each
        // a dispatch of its own, a wave's counted with the wave's.
        rep.programs += ran.launches - ran.regrown;
        rep.reruns += ran.regrown;
        if rep.waved == 0 {
            rep.dispatches += ran.launches;
        }
        rep.gpu_seconds += ran.seconds;
        rep.wait_wall += ran.wait;
        rep.rows = ran.rows.iter().map(|&n| u64::from(n)).sum();
        count("rules run as their classes", cs.len() as u64);
        count("launches", u64::from(ran.launches));
        count("head rows written", rep.rows);
        for ((((h, part, hb, _), &n), sorted), named_order) in heads.into_iter().zip(&ran.rows).zip(ran.sorted.iter().copied().chain(std::iter::repeat(false))).zip(named_sorts) {
            // The rows the run claimed, the part's own (`written` takes them from none).
            hb.relation().rows.len.store(0, std::sync::atomic::Ordering::Release);
            drop(hb);
            // SAFETY: the run is done, and wrote every value of its `n` rows, within the rows reserved.
            unsafe { part.written(n) };
            // Its columns of made texts no atom was: named now, each text one value (the classes kept it one).
            let mut cols: Vec<usize> = cs.iter().filter(|c| rules[c.0].2 == h).flat_map(|c| c.1.made.iter().copied()).collect();
            cols.sort_unstable();
            cols.dedup();
            if !cols.is_empty() {
                let arena = ran.arena.as_ref().ok_or("a head of made texts of a launch with no arena")?;
                rep.made += name_class_texts(arena, &part, n as usize, &cols, &store_atoms)? as u64;
            }
            // A head of made texts, named now: sorted into its first order where its rows lie, by a pass of its own
            // (`sort_head`), as a launch sorts a head of none.
            let named = match named_order {
                Some(order) if n > 0 => {
                    let hb = part.in_block(0);
                    let done = rerail_join_classes::device::sort_head(&hb.facts.block, hb.relation(), &order)?;
                    drop(hb);
                    if done {
                        count("heads of made texts sorted on the device once named", 1);
                    }
                    done.then_some(order)
                }
                _ => None,
            };
            // Sorted into its relation's first order by its launch (`HeadRun::sort`) or once named: taken as they lie,
            // nothing sorted on the host.
            if sorted || named.is_some() {
                count("heads sorted on the device", 1);
                rep.sorted_heads += 1;
                #[cfg(feature = "test-hooks")]
                lies_in_order(&part, n, match &named {
                    Some(order) => order,
                    None => sorts_of.get(&h).ok_or("a head sorted with no order")?,
                })?;
                fresh[h].place_in_order(super::Placed::Part(part));
            } else {
                fresh[h].place(super::Placed::Part(part), None);
            }
            let first = cs.iter().find(|c| rules[c.0].2 == h).map(|c| c.0).expect("a head's rule");
            out[first] = u64::from(n);
        }
        LAST.with_borrow_mut(|l| *l = Some(rep));
        Ok(out)
    }
}

/// `f`, a stratum's work on the device, as one job of the Metal binding's GPU lane (`Executor::inline`): its
/// submissions on the lane's scoreboard with the device's seconds as its `gpu run` phase.
fn on_lane<R>(form: &'static str, rules: usize, f: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    let ex = crate::code_rule_dsl::logic::lanes::executor_for(true);
    ex.inline(rerail_accel::Lane::Gpu, form, rules as f64, || {
        let r = f();
        if let Some(gpu) = LAST.with_borrow(|l| l.as_ref().map(|r| r.gpu_seconds)) {
            rerail_accel::score::add("gpu run", 0.0, gpu);
        }
        r
    })
}

/// Decision 0707's indexes as items (decision 0730): the stages of `plan` whose index is built ahead of the strata
/// that probe it, each with its index's key (`ahead_key`) and its relation's rows: a stage's atom's (`None`), and each
/// of its lookups' (`Some(u)`, `Kind::Atom::looks`), whose probes read an index of their own. A relation not read where
/// it lies (its stratum's upload, a copy of its own) is left to its stratum.
pub(in crate::code_rule_dsl) fn index_stages(plan: &Plan) -> Vec<(usize, Option<usize>, String, usize)> {
    let mut out = Vec::new();
    for (i, s) in plan.stages.iter().enumerate() {
        let Kind::Atom { rel, cols, looks } = &s.kind else { continue };
        let probed = std::iter::once((None, rel, cols, s.desc.mode)).chain(looks.iter().enumerate().map(|(u, (r, c, b))| (Some(u), r, c, b.mode)));
        for (look, rel, cols, mode) in probed {
            // An axis its stage walks on the tape has no index to build; asking where its rows lie (`read_in_place`)
            // would solve the whole axis on the host, ahead of the level (`Within::in_block`): 2,000 samples of the
            // build ahead on `all` (2026-11-27).
            if cols.is_empty() || walked_by(rel, cols) && rel.view.as_ref().is_some_and(|v| v.src.has_walk().is_some()) {
                continue;
            }
            if crate::code_rule_dsl::logic::profile::on() {
                let what = match &rel.view {
                    Some(view) => format!("{} ({})", view.of().unwrap_or("view"), view.src.columns().join(",")),
                    None => rel.table_name().unwrap_or("?").to_owned(),
                };
                let ok = read_in_place(rel) || filtered_in_place(rel, cols);
                crate::code_rule_dsl::prof::count_named_args(format_args!("device.ahead {}: {what} by {cols:?}", if ok { "offered" } else { "not in place" }), 1);
            }
            if !(read_in_place(rel) || filtered_in_place(rel, cols)) {
                continue;
            }
            out.push((i, look, ahead_key(rel, cols, mode), rel.len()));
        }
    }
    out
}

/// What the index a stage probing `rel` by `cols` reads is of (`resident`'s branches): the block its rows lie in, or
/// the view's source and its constants, and the columns. Two strata's stages with one key read one index: it is built
/// once (decision 0730).
fn ahead_key(rel: &Arc<InRel>, cols: &[usize], mode: u32) -> String {
    if let Some((b, _)) = placed(rel) {
        let by: Vec<usize> = cols.iter().map(|&c| owner_col(rel, c)).collect();
        return format!("block {:p}+{} rows {} by {by:?}", Arc::as_ptr(&b.facts), b.at, b.rows);
    }
    match &rel.view {
        Some(v) => format!("view {:p} {:?} by {cols:?} mode {mode}", Arc::as_ptr(&v.src) as *const u8, v.eqs()),
        None => format!("rel {:p} by {cols:?}", Arc::as_ptr(rel)),
    }
}

/// Builds the index of stage `stage` of `plan`, or of its lookup `look` (`index_stages`), in a batch of its own, done
/// before it returns: each stratum that probes it then finds it built (`find_index_from`), and none builds its own
/// (decision 0707). Concurrent
/// strata each built the index no committed batch had, one given back when both were done (12.2 M of the 44 M rows
/// indexed over the data layer's 50 files): the caller builds each key once (decision 0730). How many it built.
pub(in crate::code_rule_dsl) fn build_index(plan: &Plan, stage: usize, look: Option<usize>) -> Result<usize, String> {
    on_lane("index builds", 1, || {
        let _in = in_device();
        let _span = crate::code_rule_dsl::logic::profile::span(|| "an index built ahead (decision 0730)".into());
        BUILDING_AHEAD.set(true);
        struct Ahead;
        impl Drop for Ahead {
            fn drop(&mut self) {
                BUILDING_AHEAD.set(false);
            }
        }
        let _ahead = Ahead;
        let _tag = rerail_ukl_rust::stage_prof::on().then(|| StageTag(rerail_ukl_rust::stage_prof::set_tag(rerail_ukl_rust::stage_prof::intern("(build ahead)"))));
        let Some(s) = plan.stages.get(stage) else { return Ok(0) };
        let Kind::Atom { rel, cols, looks } = &s.kind else { return Ok(0) };
        // The atom's index, or a lookup's (`index_stages`): its relation, key columns and probe block.
        let (rel, cols, desc) = match look {
            None => (rel, cols, &s.desc),
            Some(u) => match looks.get(u) {
                Some((r, c, b)) => (r, c, b),
                None => return Ok(0),
            },
        };
        let mut batch = direct_batch(None)?;
        let mut rep = Report::default();
        // One its stratum cannot read either is refused there, with why.
        let held = resident(rel, &right_cols(desc), cols, desc.mode, &mut batch, &mut rep).ok();
        batch.finish().map_err(|e| format!("{e:?}"))?;
        drop(held);
        Ok(rep.sorts as usize)
    })
}

/// Whether a stage probing `rel` by `cols` reads it as a view filtered by its constants, in place (`resident`'s first
/// branch: the constants keys of its index beside `cols`). Left to its stratum, `field(a, "left", n)` was not built
/// ahead: 11,669 of the stages the build ahead was offered on `all` (2026-11-27).
fn filtered_in_place(rel: &Arc<InRel>, cols: &[usize]) -> bool {
    rel.view.as_ref().is_some_and(|v| rel.ndead == 0 && !v.whole() && !v.eqs().is_empty() && v.arity() == rel.k && cols.len() + v.eqs().len() <= mj::MAX_KEYS && v.src.device_view().is_some())
}

/// Whether a stage reads `rel` where it lies (`resident`): in its block, or a whole view its directory reads.
fn read_in_place(rel: &Arc<InRel>) -> bool {
    if placed(rel).is_some() {
        return true;
    }
    match &rel.view {
        Some(v) if rel.ndead == 0 && v.whole() => v.src.device_view().is_some_and(|d| d.rows == rel.len()),
        _ => false,
    }
}

/// The rules that can make rows (none of them reads an empty input, `reads_empty_input`), by their places.
fn live(rules: &[(&Plan, &JoinRule, usize)]) -> Vector<usize> {
    (0..rules.len()).filter(|&k| !super::reads_empty_input(rules[k].1)).collect()
}

/// Rows per rule: the live rules' (`live`) at their places, none for the others.
fn spliced(n: usize, live: &[usize], rows: Vector<u64>) -> Vector<u64> {
    let mut out = rerail_blocks::vector![0; n];
    for (&k, r) in live.iter().zip(rows) {
        out[k] = r;
    }
    out
}

/// The thread's `stage_prof` tag before a device run's, put back as it ends.
struct StageTag(u32);

impl Drop for StageTag {
    fn drop(&mut self) {
        rerail_ukl_rust::stage_prof::set_tag(self.0);
    }
}

fn run_here(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    // A rule over an empty input makes no row, and its steps see none: it is not encoded, as the CPU does not walk it.
    let live = live(rules);
    if live.len() < rules.len() {
        let some: Vec<(&Plan, &JoinRule, usize)> = live.iter().map(|&k| rules[k]).collect();
        return run_here(&some, store, names, fresh).map(|rows| spliced(rules.len(), &live, rows));
    }
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device joins".into());
    // A measurement aid (`RERAIL_STAGE_PROF`): the join program's items counted by the stratum they are this one's.
    let _tag = rerail_ukl_rust::stage_prof::on().then(|| {
        let p = crate::code_rule_dsl::logic::profile::current_path();
        let name = p.split('/').rev().find_map(|c| c.strip_prefix("stratum ")).map_or(p.as_str(), |c| c.trim_end_matches(" (in a job)"));
        StageTag(rerail_ukl_rust::stage_prof::set_tag(rerail_ukl_rust::stage_prof::intern(name)))
    });
    let c0 = thread_cpu();
    let mut rep = Report { rules: rules.len() as u32, stages: rules.iter().map(|r| r.0.stages.len() as u32).sum(), ..Report::default() };
    let out = match group(rules, store, names, fresh, &mut rep) {
        // Out of device buffers: the relations kept resident and the pool's free buffers give theirs back, once, and
        // the stratum runs again.
        Err(e) if e.contains("BackendCapacity") => {
            mj::give_back();
            group(rules, store, names, fresh, &mut rep)?
        }
        r => r?,
    };
    rep.encode_cpu = (thread_cpu() - c0 - rep.wait_cpu - rep.decode_cpu).max(0.0);
    let rows: u64 = rep.rows;
    crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "head rows read back", rows);
    one_launch(&rep);
    LAST.with_borrow_mut(|l| *l = Some(rep));
    Ok(out)
}

thread_local! {
    /// The waves flushed, by number: their completion (or why they failed), and the device's seconds not yet
    /// counted by a stratum.
    /// With the bytes its programs' claims wanted where they passed their arena (0: none) and whether a gate stopped a
    /// program, for each of its strata.
    static FLUSHED: RefCell<HashMap<u64, Result<(Option<mj::Done>, usize, bool), String>>> = RefCell::new(HashMap::new());
    /// Strata waiting for their wave, by ticket: their encoded runs, their wave, their report so far.
    // state: bookkeeping (strata parked until their wave completes; no relation's rows).
    static SUSPENDED: RefCell<HashMap<u64, Parked>> = RefCell::new(HashMap::new());
    /// Join class strata waiting for their wave, by ticket: their wave, their classes and heads, their launch encoded.
    // state: bookkeeping (strata parked until their wave completes; their heads' relations are theirs, unread).
    static CLASS_SUSPENDED: RefCell<HashMap<u64, (u64, ClassStratum, rerail_join_classes::device::Launch)>> = RefCell::new(HashMap::new());
    /// Each open or flushed wave's join class launches (a chain each, `submit_classes`): among the wave's launches,
    /// which its first program stratum counts (`tally`, `one_launch`).
    static WAVE_CLASSES: RefCell<HashMap<u64, u32>> = RefCell::new(HashMap::new());
    /// How many device strata this thread is inside (`InDevice`): nested when a wait ran another job's.
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A device stratum under way on this thread (`run_here`, `submit_`, `resume_`, `fixpoint_here`). When the outermost
/// one ends and no stratum of the thread waits for its wave, the thread's join scratch is given back
/// (`join::scratch_return`, Q203): to the device, which frees it once the command buffers that hold it completed. The
/// next stratum's sorts lease theirs anew.
///
/// It is the stratum's evaluation of the launch budget (`rerail_accel::gpu::launch`), or the caller's when it is in
/// one: every launch of its joins, of its rounds and of its stages run again (those a rerun's, decision 0540) is
/// charged to it, and past it is the hard failure (decision 0601).
struct InDevice(#[allow(dead_code, reason = "held: the stratum's evaluation")] rerail_accel::gpu::launch::LaunchScope);

fn in_device() -> InDevice {
    DEPTH.with(|d| d.set(d.get() + 1));
    InDevice(rerail_accel::gpu::launch::LaunchScope::enter())
}

impl Drop for InDevice {
    fn drop(&mut self) {
        let outer = DEPTH.with(|d| {
            d.set(d.get() - 1);
            d.get() == 0
        });
        if outer && SUSPENDED.with_borrow(HashMap::is_empty) && CLASS_SUSPENDED.with_borrow(HashMap::is_empty) {
            let n = rerail_accel_gpu::gpu::join::scratch_return();
            if n > 0 {
                crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "join scratch given back (MB)", (n >> 20) as u64);
            }
        }
    }
}

/// The waves' and the tickets' numbers, of the process. A parked stratum can resume on another thread than the one it
/// was submitted on (a job run while its thread waited, which joined a wave that thread had open, `plan::issue`). That
/// thread's `SUSPENDED` must then miss it, and a miss refuses the stratum to the CPU. With numbers of one thread, it
/// found that thread's own stratum of the same number instead, and resumed it with these rules: a panic on a rule
/// index, or another stratum's rows.
static WAVES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static TICKETS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A batch of its own (not the wave's), with a text arena of `arena` bytes when given. The thread's open wave is
/// committed first: the relations kept resident (`resident`, `verdicts`, the texts) take their sorts, indexes and
/// verdicts from the batch that first asked for them, often the wave, and the cache hands them out at once. A batch
/// committed before the wave would read them unwritten (Q48: a stratum run apart, beside a wave it did not join,
/// read its inputs' sorts empty). The queue is one, so the wave's work, committed first, runs first.
fn direct_batch(arena: Option<usize>) -> Result<mj::Batch, String> {
    commit_wave()?;
    match arena {
        Some(cap) => mj::Batch::with_arena(cap),
        None => mj::Batch::new(),
    }
    .map_err(|e| format!("{e:?}"))
}

/// A batch of its own over `arena`, a recursive component's text arena (decision 0307), its rounds' texts going into
/// it; the thread's open wave committed first, as `direct_batch`'s (Q48).
fn shared_batch(arena: &Rc<mj::Arena>) -> Result<mj::Batch, String> {
    commit_wave()?;
    mj::Batch::with_shared_arena(Rc::clone(arena)).map_err(|e| format!("{e:?}"))
}

/// The level's wave (decision 0113 §3): the strata placed on the device encode their joins into its batch and wait
/// for it, so a level's strata wait once. Its number and its batch. It is the job's open submission
/// (`lanes::wave::with_open`, decision 0386), not its thread's: a job nested on a thread opens a wave of its own, and
/// the wave is finished by the job that opened it.
type Wave = (u64, mj::Batch);

/// The job's open wave, committed (`direct_batch`). Its batch holds no open command buffer between strata (`submit`
/// commits before it returns, decision 0386): this commits only what a stratum's own encoding left.
fn commit_wave() -> Result<(), String> {
    crate::code_rule_dsl::logic::lanes::wave::with_open::<Wave, _>(|w| match w {
        Some((_, wave)) => wave.commit_open().map_err(|e| format!("{e:?}")),
        None => Ok(()),
    })
}

/// The job's wave opened where none is (`lanes::wave::with_open`), its flush deferred: its batch finished once, kept
/// for the strata that wait on it (program strata's and join class strata's).
fn open_wave() -> Result<(), String> {
    use crate::code_rule_dsl::logic::lanes::wave::with_open;
    // A process that did not make the pool (`threads::configure`: a test's) gets the job scopes at its first wave.
    crate::code_rule_dsl::logic::lanes::wave::install_job_scope();
    let opened = with_open::<Wave, _>(|w| w.is_none());
    if opened {
        let n = WAVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        with_open::<Wave, _>(|w| -> Result<(), String> {
            // Its arena address space mapped as its claims reach it, as `group`'s: a claim past its pages parks and
            // the program goes on, never a rerun. Host-read, as its strata's heads may be read on the host.
            let mut batch = mj::Batch::new().map_err(|e| format!("{e:?}"))?;
            batch.arena_reserved(true);
            // Its strata share its arena: one value a content where heads' made texts are found.
            if found_heads() {
                batch.texts_canonical().map_err(|e| format!("{e:?}"))?;
            }
            *w = Some((n, batch));
            Ok(())
        })?;
        crate::code_rule_dsl::logic::lanes::wave::defer(Box::new(move || {
            let Some((n, mut batch)) = with_open::<Wave, _>(Option::take) else { return Ok(()) };
            // Its strata's launches were charged as each encoded (`in_device`); what it commits here is checked in an
            // evaluation of its own.
            let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
            let done = on_lane("stratum joins (a wave)", 1, || batch.finish().map_err(|e| format!("{e:?}")));
            // A failed wave fails its strata, which then run on the CPU: the flush itself goes on.
            // Kept for the strata that wait on it; a wave none waits on (its work held, unread) keeps nothing.
            if SUSPENDED.with_borrow(|s| s.values().any(|v| v.wave == n)) || CLASS_SUSPENDED.with_borrow(|s| s.values().any(|v| v.0 == n)) {
                FLUSHED.with_borrow_mut(|f| f.insert(n, done.map(|d| {
                    let full = if d.arena_full { d.arena_wanted.max(1) } else { 0 };
                    let stopped = d.stopped;
                    (Some(d), full, stopped)
                })));
            }
            Ok(())
        }));
    }
    Ok(())
}

/// A stratum's joins encoded into the level's open command buffer, to wait for the wave (`lanes::wave::flush`
/// commits it once, for every stratum in it): its ticket for `resume`. `None` when they do not all fit one
/// submission's space (the stratum then runs on its own, `run`).
pub(in crate::code_rule_dsl) fn submit(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner) -> Result<Option<u64>, String> {
    submit_(rules, store, names)
}

fn submit_(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner) -> Result<Option<u64>, String> {
    // A stratum the join classes run: its first launch encoded into the wave's batch.
    if let Ok(cs) = classes(rules, store, names) {
        return submit_classes(rules, cs, store, names);
    }
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device joins (to the wave)".into());
    // A wave holds its strata's buffers to the level's end: with the budget's headroom gone (the wave's own leases
    // count, `device_bytes_left`), this stratum runs in a submission of its own, whose buffers go back when it ends.
    // Idle pooled buffers count there as held, so room is made of them first: buffers other work left idle (a
    // stratum run before, another lane's) are not the wave's spent budget.
    rerail_accel::gpu::shared::trim_idle_for(headroom());
    if mj::device_bytes_left() < headroom() {
        crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "strata run apart: the wave's budget was spent", 1);
        #[cfg(feature = "test-hooks")]
        APART.set(APART.get() + 1);
        return Ok(None);
    }
    // As `run_here`: a rule over an empty input is not encoded; `resume` gives it no rows.
    let live = live(rules);
    let some: Vec<(&Plan, &JoinRule, usize)> = live.iter().map(|&k| rules[k]).collect();
    let rules = &some[..];
    let c0 = thread_cpu();
    let mut rep = Report { rules: rules.len() as u32, stages: rules.iter().map(|r| r.0.stages.len() as u32).sum(), ..Report::default() };
    // Its relations' rows had before the wave is borrowed: the encode reads their lengths inside it (`resident`), and a
    // relation the planner measured on a sample (decision 0494's `MadeRows::sampled`) makes its documents then, on the
    // pool, whose jobs enter wave scopes of their own on this thread (`lanes::wave::enter`: the borrow held, a panic).
    // Before its room is reserved, too: made holding it, the batch's blocks kept other strata short (ab190:
    // `ruff_safe_operand` refused, 193 MB short, 1.1 s on the CPU).
    made_before_encoding(rules);
    // Its tables' room, reserved whole before anything is encoded: a wait for it holds no command buffer (0386).
    let _room = admitted(rules);
    use crate::code_rule_dsl::logic::lanes::wave::with_open;
    // A process that did not make the pool (`threads::configure`: a test's) gets the job scopes at its first wave.
    // Its arena address space mapped as its claims reach it, as `group`'s: a claim past its pages parks and the
    // program goes on, never a rerun. A failed wave fails its strata, which then run on the CPU. Kept for the strata
    // that wait on it; a wave none waits on (its work held, unread) keeps nothing (`open_wave`).
    open_wave()?;
    // Encoded and committed before it returns (decision 0386): the wave's batch holds its strata's committed command
    // buffers, waited for once when the wave is flushed, and no open one. An open command buffer outliving this call
    // would be held by a thread that then waits, or goes idle: past the queue's 64, every thread asking for one waits.
    let encoded = with_open::<Wave, _>(|w| {
        let (n, batch) = w.as_mut().expect("the open wave");
        let runs = encode_runs(rules, batch, &mut rep, names, store);
        if runs.is_err() {
            // Half encoded into the wave's batch, beside its other strata's work: the wave fails, and its strata run
            // on the CPU.
            batch.spoil();
        }
        // Its heads' rows placed by its own program (`encode_place`), as `run`'s; its rows' rooms fresh, as `resume`
        // finds them.
        let fresh: Vec<Fresh> = vec![Fresh::default(); store.rels.len()];
        let pre = match &runs {
            Ok(r) => encode_place(r, rules, store, &fresh, &mut rep, batch),
            _ => Ok(None),
        };
        if pre.is_err() {
            // Half encoded into the wave's batch (and its runs queued before it): spoil before committing so
            // nothing launches against rooms or runs dropped on error.
            batch.spoil();
        }
        let committed = if runs.is_ok() && pre.is_ok() {
            batch.commit_open().map_err(|e| format!("{e:?}"))
        } else {
            Ok(())
        };
        runs.and_then(|runs| pre.and_then(|pre| committed.map(|()| (*n, runs, pre))))
    })?;
    let (wave, runs, pre) = encoded;
    rep.encode_cpu = thread_cpu() - c0;
    let t = TICKETS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    let texts = text_heads(&runs, rules, store, names);
    SUSPENDED.with_borrow_mut(|s| s.insert(t, Parked { runs, wave, rep, live, pre, texts, named: None }));
    // Its stratum resumes on this thread, which holds its runs and its wave (`lanes::wave::kept_here`).
    crate::code_rule_dsl::logic::lanes::wave::joined();
    Ok(Some(t))
}

/// A stratum that waited for its wave (`submit`'s `ticket`), finished: as `run`, from the flushed submission.
pub(in crate::code_rule_dsl) fn resume(ticket: u64, rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    resume_(ticket, rules, store, names, fresh)
}

fn resume_(ticket: u64, rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    if let Some(parked) = CLASS_SUSPENDED.with_borrow_mut(|s| s.remove(&ticket)) {
        return resume_classes(parked, rules, fresh);
    }
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device joins (after the wave)".into());
    let Some(Parked { runs, wave, mut rep, live, pre, texts, named }) = SUSPENDED.with_borrow_mut(|s| s.remove(&ticket)) else { return Err("a stratum's device joins were not submitted".into()) };
    let all = rules.len();
    let some: Vec<(&Plan, &JoinRule, usize)> = live.iter().map(|&k| rules[k]).collect();
    let rules = &some[..];
    let done = FLUSHED.with_borrow_mut(|f| match f.get_mut(&wave) {
        None => Err("a stratum's wave was not flushed".to_owned()),
        Some(Err(e)) => Err(e.clone()),
        // The wave's device seconds, counted once (by its first stratum); its arena's state, every stratum's.
        Some(Ok((d, full, stopped))) => Ok((d.take(), *full, *stopped)),
    });
    // The wave's last stratum to resume lets its entry go: a wave's strata all wait on the thread that opened it, and
    // none joins it once flushed.
    let class_launches = WAVE_CLASSES.with_borrow(|c| c.get(&wave).copied().unwrap_or(0));
    forget_flushed(wave);
    let (done, full, stopped) = done?;
    let first = done.is_some();
    if let Some(d) = done {
        tally(&mut rep, &d);
        // The wave's class strata's launches, among its dispatches.
        rep.programs += class_launches;
    }
    rep.waved = 1;
    let c0 = thread_cpu();
    // The wave's first stratum to resume names and places every text head of the wave, in one program (`name_wave`),
    // where no program of it stopped and its arena held its texts: the others find theirs placed.
    let named = match named {
        Some(n) => Some(n),
        None if first && full == 0 && !stopped => name_wave(wave, &runs, &texts, &mut rep)?,
        None => None,
    };
    // A gate that stopped a program of the wave (a head's rows past their room): its heads placed again, by `place`.
    let out = complete(runs, rules, store, names, fresh, &mut rep, full, pre.filter(|_| !stopped), named)?;
    rep.encode_cpu += (thread_cpu() - c0 - rep.decode_cpu).max(0.0);
    let rows: u64 = rep.rows;
    crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "head rows read back", rows);
    one_launch(&rep);
    LAST.with_borrow_mut(|l| *l = Some(rep));
    Ok(spliced(all, &live, out))
}

/// The wave's last stratum to resume lets its entry go: a wave's strata all wait on the thread that opened it, and
/// none joins it once flushed.
fn forget_flushed(wave: u64) {
    if !SUSPENDED.with_borrow(|s| s.values().any(|v| v.wave == wave)) && !CLASS_SUSPENDED.with_borrow(|s| s.values().any(|v| v.0 == wave)) {
        FLUSHED.with_borrow_mut(|f| f.remove(&wave));
        WAVE_CLASSES.with_borrow_mut(|c| c.remove(&wave));
    }
}

/// A join class stratum's first launch encoded into the level's wave (`submit`): its ticket for `resume`. Run apart
/// (`None`) where the wave's budget was spent, as a program stratum is.
fn submit_classes(rules: &[(&Plan, &JoinRule, usize)], cs: Vec<(usize, super::DeviceClass, Option<crate::code_rule_dsl::facts::rows::InBlock>)>, store: &Store, names: &Interner) -> Result<Option<u64>, String> {
    use crate::code_rule_dsl::logic::lanes::wave::with_open;
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device join classes (to the wave)".into());
    if mj::device_bytes_left() < headroom() {
        crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "strata run apart: the wave's budget was spent", 1);
        #[cfg(feature = "test-hooks")]
        APART.set(APART.get() + 1);
        return Ok(None);
    }
    let mut st = ClassStratum::new(rules, cs, store, names, None)?;
    let launch = {
        let (runs, hruns) = st.runs();
        let mut launch = rerail_join_classes::device::Launch::new(&runs, &hruns)?;
        crate::code_rule_dsl::logic::lanes::wave::install_job_scope();
        open_wave()?;
        let wave = with_open::<Wave, _>(|w| -> Result<(u64, Option<Arc<rerail_accel::gpu::shared::Flushed>>), String> {
            let (n, batch) = w.as_mut().expect("the open wave");
            let encoded = batch.class_pass().map_err(|e| format!("{e:?}")).and_then(|pass| launch.encode(&runs, &hruns, pass));
            if encoded.is_err() {
                // Half encoded into the wave's batch, beside its other strata's work: the wave fails, and its strata
                // run on the CPU.
                batch.spoil();
            }
            encoded?;
            batch.commit_open().map_err(|e| format!("{e:?}"))?;
            WAVE_CLASSES.with_borrow_mut(|c| *c.entry(*n).or_default() += 1);
            Ok((*n, batch.last_committed()))
        })?;
        (wave, launch)
    };
    let ((wave, done), launch) = launch;
    // Its index builds, committed, told to their blocks: a stratum run apart meanwhile takes them (Q48).
    if let Some(done) = done {
        st.indexes.tell(&done);
    }
    let t = TICKETS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    CLASS_SUSPENDED.with_borrow_mut(|s| s.insert(t, (wave, st, launch)));
    crate::code_rule_dsl::logic::lanes::wave::joined();
    Ok(Some(t))
}

/// A join class stratum that waited for its wave (`submit_classes`), finished: its launch read, launched again on
/// its own where a room ran past, its heads' rows to `fresh`.
fn resume_classes(parked: (u64, ClassStratum, rerail_join_classes::device::Launch), rules: &[(&Plan, &JoinRule, usize)], fresh: &mut [Fresh]) -> Result<Vector<u64>, String> {
    let (wave, st, mut launch) = parked;
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device join classes (after the wave)".into());
    let done = FLUSHED.with_borrow_mut(|f| match f.get_mut(&wave) {
        None => Err("a stratum's wave was not flushed".to_owned()),
        Some(Err(e)) => Err(e.clone()),
        // The wave's device seconds, counted once: by a program stratum of it where one waits (with the wave's
        // launches, `tally`), else by its first class stratum.
        Some(Ok((d, _, _))) if !SUSPENDED.with_borrow(|s| s.values().any(|v| v.wave == wave)) => Ok(d.take().map_or(0.0, |d| d.gpu_seconds)),
        Some(Ok(_)) => Ok(0.0),
    });
    forget_flushed(wave);
    let seconds = done?;
    let ran = {
        let (runs, hruns) = st.runs();
        match launch.after(&runs, &hruns, seconds)? {
            Some(ran) => ran,
            None => launch.run(&runs, &hruns)?,
        }
    };
    let rep = Report { rules: rules.len() as u32, waved: 1, ..Report::default() };
    st.finish(rules, ran, rep, fresh)
}

/// `rules`, run as one program: their head rows as `run`'s.
fn group(rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh], rep: &mut Report) -> Result<Vector<u64>, String> {
    let before = rep.clone();
    // Encoded again where its encoding grew a block its work had bound (`Done::rewrapped`): a head's room grows the
    // block its relation shares with those the joins read, wrapped anew at another device address, and one launch
    // reaching a block through two wraps misreads on G15 (`mj::Batch::queue`). Cut there, the stratum would be two
    // launches (decision 0603: a stratum is one launch); encoded again, every bind takes the grown wrap.
    for _ in 0..REWRAPS_MOST {
        let room = admitted(rules);
        let mut batch = direct_batch(None)?;
        batch.again_on_rewrap();
        let span = crate::code_rule_dsl::logic::profile::span(|| "encode".into());
        let runs = encode_runs(rules, &mut batch, rep, names, store)?;
        // Its heads' rows placed in the same program (decision 0603: a stratum is one launch), from the device's counts.
        let pre = encode_place(&runs, rules, store, fresh, rep, &mut batch)?;
        drop(span);
        // Its arena is address space mapped as its claims reach it (`mj::Batch::arena_reserved`): a claim past it maps
        // more, and nothing runs again. Where the host reads a placed table of it (a head read back, every head not
        // placed by the program), one the host reads (on Metal a wrapped one, not private storage).
        let placed_all = pre.as_ref().is_some_and(|p| p.heads.len() == runs.iter().zip(rules).map(|(_, r)| r.2).collect::<std::collections::BTreeSet<_>>().len());
        batch.arena_reserved(!placed_all);
        drop(room);
        let (t0, w0) = (Instant::now(), thread_cpu());
        let span = crate::code_rule_dsl::logic::profile::span(|| "run the program".into());
        let done = batch.finish().map_err(|e| format!("{e:?}"))?;
        drop(span);
        if done.rewrapped {
            // Nothing of it ran: its heads' rooms given back, and its report the encoding's to come.
            if let Some(pre) = pre {
                for (_, room, _, _, _) in pre.pending {
                    // SAFETY: the batch is finished, and wrote no row of the room (none of its work ran).
                    drop(unsafe { written(room, 0) });
                }
            }
            *rep = before.clone();
            crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "a stratum encoded again, its encoding having grown a block its work bound", 1);
            continue;
        }
        rep.wait_wall += t0.elapsed().as_secs_f64();
        rep.wait_cpu += thread_cpu() - w0;
        tally(rep, &done);
        let full = if done.arena_full { done.arena_wanted.max(1) } else { 0 };
        let _span = crate::code_rule_dsl::logic::profile::span(|| "complete (rows into the store)".into());
        return complete(runs, rules, store, names, fresh, rep, full, pre.filter(|_| !done.stopped), None);
    }
    Err(format!("a stratum's encoding grew a block its work had bound {REWRAPS_MOST} times"))
}

/// The encodings of a stratum (`group`) at most: each grows the blocks its work binds to what it reaches, so a second
/// finds them wrapped whole.
const REWRAPS_MOST: usize = 3;

/// Each relation the rules' stages read, made as `resident` reads it (`len`, and a view's source's), outside the wave.
fn made_before_encoding(rules: &[(&Plan, &JoinRule, usize)]) {
    let made = |rel: &Arc<InRel>| {
        if let Some(v) = &rel.view {
            v.src.len();
        }
        rel.len();
    };
    for (plan, _, _) in rules {
        for s in &plan.stages {
            match &s.kind {
                Kind::Atom { rel, looks, .. } => {
                    made(rel);
                    looks.iter().for_each(|(r, _, _)| made(r));
                }
                Kind::Witness { rel, rest, .. } => {
                    made(rel);
                    rest.iter().for_each(|(r, _, _)| made(r));
                }
                _ => {}
            }
        }
    }
}

fn encode_runs(rules: &[(&Plan, &JoinRule, usize)], batch: &mut mj::Batch, rep: &mut Report, names: &Interner, store: &Store) -> Result<Vec<Run<'static>>, String> {
    // A lease past the Metal budget ends the run here, naming the `--metal-mb` it needs (decision 0126).
    rerail_accel::gpu::shared::within_budget(|| encode_runs_bounded(rules, batch, rep, names, store))
}

fn encode_runs_bounded(rules: &[(&Plan, &JoinRule, usize)], batch: &mut mj::Batch, rep: &mut Report, names: &Interner, store: &Store) -> Result<Vec<Run<'static>>, String> {
    let _h = crate::code_rule_dsl::logic::lanes::prof::host("device join (decision 0095)", "encode: uploads, sorts, stages");
    // Every rule, encoded together, level-major: their stages at each depth launch together (decision 0601), the
    // stratum one program (decision 0603). Its tables lie in its program's arena, whose pages are mapped as its claims
    // reach them (`mj::Batch::table`), so no guess of their bytes splits the rules: a split by one (past 64 MB) made
    // a stratum two programs over the whole tree (decision 0740).
    let mut slab = mj::WordsSlab::new();
    let mut runs = rules.iter().map(|(plan, j, _)| Run::new(plan, j, store.stratum, &mut slab)).collect::<Result<Vec<Run<'static>>, String>>()?;
    // Each head's rows made distinct in its first order where its bounds pack it (t58 increment A).
    let bounds = head_bounds(rules, store);
    for (r, (plan, _, h)) in runs.iter_mut().zip(rules) {
        r.key = bounds.get(h).and_then(|b| run_key(plan, &r.uniq_cols, &store.rels[*h], b));
    }
    // On a refusal the runs go, with the stages encoded: the passes that reach their buffers hold them until their
    // work completes (decision 0491 step 2).
    encode_levels(&mut runs.iter_mut().map(|r| (r, 0)).collect::<Vec<_>>(), batch, rep, &mut Own::default(), names)?;
    Ok(runs)
}

/// Commits `batch` and waits for it, the wait and the device's seconds into `rep`. The bytes its programs' claims
/// wanted where they passed their arena (`Done::arena_full`), else 0.
fn finish_timed(batch: &mut mj::Batch, rep: &mut Report) -> Result<usize, String> {
    let (t0, w0) = (Instant::now(), thread_cpu());
    let done = batch.finish().map_err(|e| format!("{e:?}"))?;
    rep.wait_wall += t0.elapsed().as_secs_f64();
    rep.wait_cpu += thread_cpu() - w0;
    tally(rep, &done);
    Ok(if done.arena_full { done.arena_wanted.max(1) } else { 0 })
}

/// Runs whose submission completed, finished: an overflowing stage run again from its exact count (in a batch of
/// their own), then the rows into the store (`fresh`) and each step's counts. `rules` are the runs' rules, in order.
/// `full`: the bytes its program's claims wanted where they passed its arena (decision 0603 step 5): every run again
/// from its first stage, in an arena of twice that.
/// `pre`: its heads' rows as its own program placed them (`encode_place`), taken where no run ran again (else placed
/// again, from the rows the runs made then).
#[allow(clippy::too_many_arguments)]
fn complete(mut runs: Vec<Run<'static>>, rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh], rep: &mut Report, mut full: usize,
            pre: Option<PrePlaced>, named: Option<Named>) -> Result<Vector<u64>, String> {
    let reruns0 = rep.reruns;
    let mut pending: Vector<usize> = (0..runs.len()).collect();
    let mut batch: Option<mj::Batch> = None;
    loop {
        if full > 0 {
            rep.reruns += pending.len() as u32;
            let b = match &mut batch {
                Some(b) => b,
                None => batch.insert(direct_batch(None)?),
            };
            b.arena_floor(2 * full);
            let _rerun = rerail_accel::gpu::launch::rerun();
            for &k in &pending {
                runs[k].indexes_again(0, b)?;
            }
            let mut todo: Vec<(&mut Run<'static>, usize)> = runs.iter_mut().enumerate().filter(|(k, _)| pending.contains(k)).map(|(_, r)| (r, 0)).collect();
            encode_levels(&mut todo, b, rep, &mut Own::default(), names)?;
            full = finish_timed(b, rep)?;
            continue;
        }
        let mut again = Vec::new();
        // An arena that filled: the bytes its jobs wanted (every run in its batch shares it), for the next batch's.
        let mut arena = 0;
        for &k in &pending {
            let r = &mut runs[k];
            let over = r.overflow();
            let wanted = r.arena.as_ref().map_or(0, |a| a.wanted());
            let full = r.arena_full() && wanted <= arena_max();
            if over.is_none() && !full {
                continue;
            }
            let mut from = usize::MAX;
            if let Some((s, n)) = over {
                let o = r.io[s].1;
                r.caps[o] = n;
                // The stages after it are sized again from the exact count.
                for later in s + 1..r.plan.stages.len() {
                    let (i, o2) = r.io[later];
                    if i != o2 {
                        r.caps[o2] = 0;
                    }
                }
                from = s;
            }
            if full {
                arena = arena.max(wanted);
            }
            // Its texts all in the next batch's arena: from its first text function, when that is before.
            if let Some(f) = r.first_textfn() {
                from = from.min(f);
            }
            again.push((k, from));
        }
        if again.is_empty() {
            if let Some(why) = runs.iter().find_map(Run::failed) {
                return Err(why);
            }
            break;
        }
        rep.reruns += again.len() as u32;
        pending = again.iter().map(|&(k, _)| k).collect();
        if arena > 0 {
            rep.arena_reruns += 1;
        }
        if arena > 0 || batch.is_some() && again.iter().any(|&(k, _)| runs[k].first_textfn().is_some()) {
            // Texts made again go into a new batch's arena (as big as the last one's jobs asked, when it filled).
            batch = None;
        }
        let b = match &mut batch {
            Some(b) => b,
            None => batch.insert(direct_batch(Some(arena.max(mj::ARENA_START)))?),
        };
        // A run again is a rerun (decision 0540): its launches charge the run's reruns' budget.
        let _rerun = rerail_accel::gpu::launch::rerun();
        for &(k, s) in &again {
            runs[k].indexes_again(s, b)?;
        }
        let mut todo: Vec<(&mut Run<'static>, usize)> =
            runs.iter_mut().enumerate().filter_map(|(k, r)| again.iter().find(|a| a.0 == k).map(|&(_, s)| (r, s))).collect();
        encode_levels(&mut todo, b, rep, &mut Own::default(), names)?;
        full = finish_timed(b, rep)?;
    }
    // Each head's rows written in place, in a relation of a block, which the store takes as they lie (decision 0325
    // step 4); the heads `place` cannot take read back below.
    let mut placed = match pre {
        Some(pre) if rep.reruns == reruns0 => pre.claim(rep),
        _ => place(&runs, rules, store, fresh, rep, None)?,
    };
    // Its text heads, placed once the host named their texts: by its wave's naming program, where that placed them
    // (`name_wave`, none of its runs run again since), else by a program of its own.
    match named.filter(|_| rep.reruns == reruns0) {
        Some(n) => {
            for &(h, held) in &n.held {
                if store.rels[h].n != held || fresh[h].lots().next().is_some() {
                    return Err(format!("a text head's rows changed while its stratum waited for its wave ({} rows, {held} then)", store.rels[h].n));
                }
            }
            placed.absorb(n.placed);
        }
        None => placed.absorb(place(&runs, rules, store, fresh, rep, Some(names.atoms()))?),
    }
    // The found heads' texts no atom was, named where their rows lie.
    name_found(&runs, rules, &placed, names.atoms(), rep)?;
    // The rows into the store, and each step's counts.
    let d0 = thread_cpu();
    let _h = crate::code_rule_dsl::logic::lanes::prof::host("device join (decision 0095)", "decode: rows into the store");
    let mut out = rerail_blocks::vector::Vector::with_capacity(runs.len());
    for (r, &(plan, j, head)) in runs.iter().zip(rules) {
        let last = r.io.last().map_or(0, |io| io.1);
        let n = r.totals.get(last) as usize;
        let distinct = r.totals.get(r.totals.len - 1) as usize;
        if placed.contains(&head) {
            out.push(n as u64);
            rep.rows += n as u64;
            let _ = counted(r, plan, j, rep);
            continue;
        }
        let cols: Vec<&[i64]> = plan
            .head_slots
            .iter()
            .map(|s| {
                let c = r.uniq_cols.iter().position(|u| u == s).unwrap_or(0);
                r.uniq.as_ref().expect("the head's distinct rows").column(c, distinct)
            })
            .collect();
        let mut row = vec![0i64; plan.head.len()];
        let rel = &store.rels[head];
        rep.distinct += distinct as u64;
        // The arena texts in the head, stored as symbols, all at once.
        // By an integer hash: a std map's SipHash at every value and again at every row was 0.79 s of the 2.1 s this
        // decode took on m3's `all` (the join program on the CPU), more than the rows' writes into the store.
        let arena: Vec<Option<rustc_hash::FxHashMap<i64, i64>>> = plan.arena.iter().enumerate().map(|(c, &a)| -> Result<Option<rustc_hash::FxHashMap<i64, i64>>, String> {
            if !a {
                return Ok(None);
            }
            if plan.found[c] {
                // Symbols already, but for the texts no atom was.
                let texts: Vector<i64> = cols[c].iter().copied().filter(|&v| v < 0).collect();
                return text_symbols(r, &texts, None, names.atoms(), rep).map(Some);
            }
            text_symbols(r, cols[c], plan.arena_node[c].map(|nc| cols[nc]), names.atoms(), rep).map(Some)
        }).collect::<Result<_, _>>()?;
        // Each column's values by row, read in step (a constant head's column is not read).
        let mut values: Vec<_> = cols.iter().map(|col| col.iter().copied()).collect();
        for _ in 0..distinct {
            for (c, h) in plan.head.iter().enumerate() {
                row[c] = h.unwrap_or_else(|| values[c].next().expect("a value at each distinct row"));
                if let Some(m) = &arena[c] {
                    row[c] = if plan.found[c] { m.get(&row[c]).copied().unwrap_or(row[c]) } else { m[&row[c]] };
                }
            }
            if !rel.contains(&row) {
                fresh[head].add(&row, rel);
            }
        }
        out.push(n as u64);
        rep.rows += n as u64;
        let _ = counted(r, plan, j, rep);
    }
    drop(_h);
    rep.decode_cpu += thread_cpu() - d0;
    // The placed heads' rows into the store: their parts, as the device wrote them.
    for (h, part, sorted) in placed.into_parts() {
        if sorted { fresh[h].place_in_order(part) } else { fresh[h].place(part, None) }
    }
    Ok(out)
}

/// The heads whose rows `place` wrote in place, and where it wrote them.
#[derive(Default)]
struct PlacedHeads {
    /// Each head's rows placed, and whether they are in its first order (t58 increment A: the host takes them so).
    parts: Vec<(usize, super::Placed, bool)>,
    heads: Vector<usize>,
}

impl PlacedHeads {
    fn contains(&self, head: &usize) -> bool {
        self.heads.contains(head)
    }
    fn into_parts(self) -> Vec<(usize, super::Placed, bool)> {
        self.parts
    }
    fn absorb(&mut self, other: PlacedHeads) {
        self.heads.extend(other.heads);
        self.parts.extend(other.parts);
    }
}

/// Where the device writes `n` new rows of `rel` (`k` columns), whose rows written so far and not yet taken are
/// `fresh`'s: after the last of those (a stratum's earlier group's, for the same head), else past its tail's rows, in
/// room reserved in their block (decision 0384 step 3: the relation stays one, and a reader binds it whole), else a
/// relation of their own (`Part::for_writes`) that becomes its tail. The rows' place, and the relation bound for the
/// writes. `room`: the rows reserved now, at most `n` (a head whose rows are mapped as they are reached reserves its
/// first room, and `place_growth` the rest); the relation bound for the writes holds `n`.
fn head_room(rel: &super::Rel, fresh: &super::Fresh, k: usize, n: usize, room: usize) -> Result<(super::Placed, mj::DevRel, usize), String> {
    head_room_in(&|| rel.wave_room(), fresh.last_placed(), k, n, room)
}

/// `head_room`'s, of a head whose wave room is `wave`'s and whose last lot not taken is `last`.
fn head_room_in(wave: &dyn Fn() -> Arc<crate::code_rule_dsl::facts::rows::WaveRoom>, last: Option<&super::Placed>, k: usize, n: usize, room: usize) -> Result<(super::Placed, mj::DevRel, usize), String> {
    let (bound, n) = (n, room.min(n));
    // Past an earlier lot's rows where its block has room for them (the relation stays one, and a reader binds it
    // whole).
    let room = match last {
        Some(super::Placed::Part(p)) => p.room(n),
        Some(super::Placed::Tail { lent, n: written }) => lent.after(*written, n),
        Some(super::Placed::Wave { .. }) | None => None,
    };
    if let Some(lent) = room {
        let at = lent.at;
        // Mapped as reached, where its block could not hold its bound: its bound reserved now.
        if n < bound && !lent.tail().could_hold(u64::from(at) + bound as u64) {
            drop(lent);
            return head_room_in(wave, last, k, bound, bound);
        }
        let dst = mj::DevRel::in_block(&lent.tail().in_block(at + bound as u32), k).map_err(|e| format!("{e:?}: a head's tail in its block"))?;
        crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "heads' rows written into their own tail", 1);
        return Ok((super::Placed::Tail { lent: std::sync::Arc::new(lent), n: 0 }, dst, at as usize));
    }
    // Else in the wave's room the CPU's rows of the wave are written into too (decision 0353 step 6): its tail's own
    // where its block has room, else regions of its own, nothing moved. Its bound's slots claimed (the relation
    // bound for the writes holds them), its memory mapped as its rows reach it (`place_growth`).
    let wave = wave();
    // Its first room's memory reserved alone where its rows are mapped as reached (`place_growth`), as a tail's is.
    let slots = u32::try_from(bound).map_err(|_| format!("{bound} rows of a head"))?;
    let (r, row) = wave.claim_room(slots, n as u32);
    let dst = mj::DevRel::in_block(&wave.part(r).in_block(row + bound as u32), k).map_err(|e| format!("{e:?}: a head's wave room in its block"))?;
    crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "heads' rows written into their wave's room", 1);
    // `n`: the slots claimed, until the rows written are known (`written`).
    Ok((super::Placed::Wave { room: wave, r, row, n: bound as u32 }, dst, row as usize))
}


/// A head's room's first `rows` rows (its guess, as Metal maps its first room) made real memory on the host, where the
/// device would fault each page in itself, several times slower (`rerail_device::device::populates`: on a GB10,
/// `seeds ×10`'s program took 15 ms of GPU time with its head's pages faulted in by the device, 8.9 ms with them
/// populated first; decision 0731). Its rows past them are made as written.
fn populate_room(room: &super::Placed, at: usize, rows: usize) {
    let Ok(device) = rerail_accel_gpu::gpu::join::device() else { return };
    if !rerail_device::device::populates(device) {
        return;
    }
    let part = match room {
        super::Placed::Tail { lent, .. } => lent.tail(),
        super::Placed::Wave { room, r, .. } => room.part(*r),
        super::Placed::Part(_) => return,
    };
    // SAFETY: each span lies in the part's block, a mapping of this process's.
    part.spans(at as u64, (at + rows) as u64, |p, len| unsafe { rerail_device::device::populate(device, p, len) });
}

/// `room` (`head_room`'s) with its `n` rows written: the rows the store takes.
///
/// # Safety
/// The batch that wrote them is finished, and wrote every value of rows `0..n` of the room (`n` within it).
unsafe fn written(room: super::Placed, n: usize) -> super::Placed {
    match room {
        // SAFETY: the caller's.
        super::Placed::Part(part) => {
            unsafe { part.written(n as u32) };
            super::Placed::Part(part)
        }
        super::Placed::Tail { lent, .. } => super::Placed::Tail { lent, n: n as u32 },
        // The room's slots past them given back where they are the last claimed (else they lie unwritten, past the
        // rows the wave's end lays out).
        super::Placed::Wave { room, r, row, n: claimed } => {
            let _ = room.give_back(r, row + n as u32, claimed - n as u32);
            super::Placed::Wave { room, r, row, n: n as u32 }
        }
    }
}

/// The heads' rows a stratum's program placed (`encode_place`): each head's room, its count's word and slot, and its
/// bound; and what the work read, held until the program is done.
struct PrePlaced {
    heads: Vector<usize>,
    /// Each head's room, its count's slot and words, and whether its rows are in its first order (t58 increment A).
    pending: Vec<(usize, super::Placed, usize, mj::Words, bool)>,
    _hold: (Vec<mj::Table>, Vec<(mj::DevRel, mj::DevIndex)>),
}

impl PrePlaced {
    /// Its heads' rows as the finished program wrote them.
    fn claim(self, rep: &mut Report) -> PlacedHeads {
        let mut placed = PlacedHeads { heads: self.heads, parts: Vec::new() };
        for (h, room, slot, words, sorted) in self.pending {
            let n = words.get(slot) as usize;
            // SAFETY: the program is finished, and its gate held each head's rows within the room `head_room`
            // reserved; `place_rows` wrote every column of rows `0..n`.
            let part = unsafe { written(room, n) };
            rep.distinct += n as u64;
            rep.placed += n as u64;
            placed.parts.push((h, part, sorted));
        }
        placed
    }
}

/// The bytes of a head's room past which `encode_place` leaves the head to `place`: a block's room is real memory on
/// Metal once bound.
const PLACE_ROOM_BYTES: usize = REACH_BYTES;

/// The rows under which a head's room is reserved whole (`place_first`): a few pages.
const ALONE_ROWS: usize = 4096;

/// A placed head's first room (`encode_place`): its bound, where a mapped page is not real memory or its bound is
/// small (under `ALONE_ROWS` rows: in the run's block, a few pages); else twice the rows its rules' tables were
/// encoded for (`guess`), at least `ALONE_ROWS`, within its bound. A test build's `RERAIL_ROOMS_MAPPED=N`: `N` rows.
fn place_first(rooms: Option<usize>, bound: usize, guess: usize) -> usize {
    match rooms {
        Some(n) if n > 0 => n.min(bound),
        Some(_) if bound > ALONE_ROWS => guess.saturating_mul(2).max(ALONE_ROWS).min(bound),
        _ => bound,
    }
}

/// A placed head's room's growth (`mj::RoomGrow`), its new rows read by `new`: its rows past `at` in `room`'s relation
/// mapped twice what they need (at least twice what is mapped), within `bound`, in place in their block. Past what
/// its block has, an error: the program stops there, and `place` places the head.
fn place_growth(room: &super::Placed, at: usize, first: usize, bound: usize, new: impl Fn() -> u32 + 'static) -> mj::RoomGrow {
    let part = match room {
        super::Placed::Part(p) => p.clone(),
        super::Placed::Tail { lent, .. } => lent.tail().clone(),
        super::Placed::Wave { room, r, .. } => room.part(*r).clone(),
    };
    let now = std::cell::Cell::new(first);
    Box::new(move || {
        let need = new() as usize;
        if need <= now.get() || need > bound {
            return Ok(None);
        }
        let to = (2 * need).max(2 * now.get()).min(bound);
        if !part.reserve_room((at + to) as u64) {
            return Err(format!("a placed head of {to} rows past its block's room"));
        }
        now.set(to);
        Ok(Some(mj::Grown { cap: to, rels: vec![(part.facts().clone(), part.rel_at() as u64, (at + to) as u32)], maps: Vec::new() }))
    })
}

/// Each head's columns' bounds (least, greatest), for the rows its rules can make: a constant's column its value, an
/// input relation's column its rows' (`InRel::col_range`), a column of a relation of the component that relation's
/// bounds, and the rows each head holds already (`Rel::ranges`); to a fixed point, as a recursive head's rows come from
/// its own. A value computed (a text made, a view's column) is unbounded: `[MIN, MAX]`. `[MAX, MIN]`: no rows.
pub(in crate::code_rule_dsl) fn head_bounds(rules: &[(&Plan, &JoinRule, usize)], store: &Store) -> HashMap<usize, Vec<[i64; 2]>> {
    const ALL: [i64; 2] = [i64::MIN, i64::MAX];
    let join = |a: [i64; 2], b: [i64; 2]| [a[0].min(b[0]), a[1].max(b[1])];
    let mut b: HashMap<usize, Vec<[i64; 2]>> = HashMap::new();
    for r in rules {
        b.entry(r.2).or_insert_with(|| store.rels[r.2].ranges.clone());
    }
    loop {
        let mut changed = false;
        for (plan, _, h) in rules {
            for c in 0..plan.head.len() {
                let v = match (plan.head[c], &plan.head_from[c]) {
                    (Some(k), _) => [k, k],
                    (None, Some(HeadFrom::In(r, col))) => r.col_range(*col).unwrap_or(ALL),
                    (None, Some(HeadFrom::Own(r, col))) => b.get(r).map_or_else(|| store.rels[*r].ranges.get(*col).copied().unwrap_or(ALL), |v| v.get(*col).copied().unwrap_or(ALL)),
                    (None, None) => ALL,
                };
                let cur = b.get_mut(h).expect("each head's bounds");
                let n = join(cur[c], v);
                if n != cur[c] {
                    cur[c] = n;
                    changed = true;
                }
            }
        }
        if !changed {
            return b;
        }
    }
}

/// A head's rows' sort key (t58 increment A): its first order (`Rel::first_order`), packed most significant first:
/// each column of the order as its value less its least, in the bits its bounds need (none for a column of one
/// value): an order is by value (decision 0187 P1). Its rows sorted by it are in the
/// order the host notes them in, so the host takes them as they lie.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::code_rule_dsl) struct HeadKey {
    /// (column, least, bits), most significant first.
    pub parts: Vec<(usize, i64, u32)>,
    pub bits: u32,
}

impl HeadKey {
    /// The key of `order`'s rows under `bounds` (a column's least and greatest), where it fits 64 bits.
    pub(in crate::code_rule_dsl) fn of(order: &[usize], bounds: &[[i64; 2]]) -> Option<HeadKey> {
        let mut parts = Vec::with_capacity(order.len());
        let mut bits = 0;
        for &c in order {
            let [lo, hi] = *bounds.get(c)?;
            // No rows: one value's width.
            let span = if hi < lo { 0 } else { hi.wrapping_sub(lo) as u64 };
            let w = 64 - span.leading_zeros();
            parts.push((c, if hi < lo { 0 } else { lo }, w));
            bits += w;
        }
        (bits <= 64).then_some(HeadKey { parts, bits })
    }
}

/// A run's head rows' key (t58 increment A): its head's `HeadKey` under `bounds`, each part the column of its run's
/// distinct rows (`uniq_cols`) that holds it. A column this rule makes a constant holds one value of its rows: no
/// bits, so none where its bounds give it some (another rule's values).
fn run_key(plan: &Plan, uniq_cols: &[usize], rel: &super::Rel, bounds: &[[i64; 2]]) -> Option<mj::SortKey> {
    if rel.folds() || rel.k == 0 || rel.k > 16 || plan.head.len() != rel.k || plan.arena.iter().any(|&a| a) {
        return None;
    }
    let hk = HeadKey::of(rel.first_order(), bounds)?;
    let mut parts = Vec::with_capacity(hk.parts.len());
    for &(c, lo, w) in &hk.parts {
        match plan.head[c] {
            Some(_) if w == 0 => {}
            Some(_) => return None,
            None => parts.push((uniq_cols.iter().position(|&u| u == plan.head_slots[c])? as u32, w, lo)),
        }
    }
    Some(mj::SortKey { parts, bits: hk.bits, presorted: false })
}

/// `place`'s work encoded into the stratum's own program, after its joins (decision 0603: a stratum is one launch):
/// each head's union of its rules' distinct rows from their counts on the device (`append_rows`, a placed table),
/// made distinct, less the rows the head holds, placed into room for the rows the head can reach (`reach`, within
/// `PLACE_ROOM_BYTES`; else eight times the rows guessed, within it). A gate holds each head's rows within that room;
/// past it the program stops there, and the heads are placed by `place` once the runs are done. None where no head
/// can be placed so (the heads `place` leaves to the rows read back): `place` then.
fn encode_place(runs: &[Run<'static>], rules: &[(&Plan, &JoinRule, usize)], store: &Store, fresh: &[Fresh], rep: &mut Report, b: &mut mj::Batch) -> Result<Option<PrePlaced>, String> {
    let mut all = encode_place_units(&[(runs, rules, store, fresh)], rep, b)?;
    Ok(all.pop().flatten())
}

/// One unit's runs, rules, store and fresh rooms, as `encode_place` takes them.
type PlaceUnit<'a, 'p> = (&'a [Run<'static>], &'a [(&'p Plan, &'p JoinRule, usize)], &'a Store, &'a [Fresh]);

/// `encode_place` for each of `units` (a stratum's runs over its store), level-major: every one's unions, then their
/// distinct rows, then each less the rows its head holds, one gate of every one's checks, then every one's rows
/// placed.
fn encode_place_units(units: &[PlaceUnit<'_, '_>], rep: &mut Report, b: &mut mj::Batch) -> Result<Vec<Option<PrePlaced>>, String> {
    fn e(e: impl std::fmt::Debug) -> String {
        format!("{e:?}")
    }
    /// A head of a unit placed: its rows as far as they are made, their count's slot, its words, its bound, whether
    /// its rows are made distinct by a key, and whether one rule's run sorted them.
    struct Head {
        u: usize,
        h: usize,
        from: Vec<usize>,
        guess: usize,
        rows: mj::Table,
        slot: Option<usize>,
        words: mj::Words,
        bound: usize,
        key: Option<mj::SortKey>,
        one_sorted: bool,
    }
    let mut pres: Vec<PrePlaced> = Vec::with_capacity(units.len());
    let mut heads_all: Vec<Head> = Vec::new();
    // Every unit's unions: its rules' distinct rows, in its head's columns, their counts the device's.
    for (u, &(runs, rules, store, _)) in units.iter().enumerate() {
        let mut heads: Vec<usize> = rules[..runs.len()].iter().map(|r| r.2).collect();
        heads.sort_unstable();
        heads.dedup();
        let (reaches, _) = reach(&rules[..runs.len()], &heads, store);
        // Each head's bounds, for its rows' sort key (t58 increment A).
        let bounds = head_bounds(&rules[..runs.len()], store);
        let mut pre = PrePlaced { heads: Vector::new(), pending: Vec::new(), _hold: (Vec::new(), Vec::new()) };
        for h in heads {
            let rel = &store.rels[h];
            let k = rel.k;
            let from: Vec<usize> = (0..runs.len()).filter(|&x| rules[x].2 == h).collect();
            // A head whose made texts the host names is read back (`complete`): its rows are the host's once the batch is done.
            if from.iter().any(|&x| rules[x].0.texts_named()) || rel.folds() || k == 0 || k > 16 || (rel.n > 0 && k > mj::MAX_KEYS) {
                continue;
            }
            let guess: usize = from.iter().map(|&x| runs[x].uniq.as_ref().map_or(0, |u| u.cap)).sum();
            // Its room: the rows it can reach, where they fit `PLACE_ROOM_BYTES`; else those bytes' rows, the gate
            // holding the rows to them. Address space either way: a first room (`place_first`) the rows' guess where
            // a mapped page is real memory, grown as they reach it (`place_growth`); its bound whole where mapping
            // commits nothing (the CPU backend's pages are committed as touched). A bound of the guess stopped the
            // program at it, past which a head of rows in all made the stratum's program again apart (`place`): two
            // programs, not one (decision 0603; the data layer's `ast_walk` and `mf_walk`, 2026-11-27,
            // `a_heads_rows_past_its_guessed_room_stay_one_program`).
            let most = PLACE_ROOM_BYTES / (8 * k);
            let bound = reaches.get(&h).copied().map_or(most, |r| r.min(most)).max(1);
            pre.heads.push(h);
            if guess == 0 {
                continue;
            }
            // The union, in the head's columns, its rows the rules' counts on the device (appended below, every
            // unit's at once).
            let union = b.table(k, guess).map_err(e)?;
            let words = mj::Words::zeroed(3).map_err(e)?;
            // Its rows' key in its first order, where its bounds pack it in 64 bits (t58 increment A): made distinct
            // in that order, so the host takes them as they lie (the stage less its held rows, and the place, keep it).
            // Never for a head with arena texts (`name_found` rewrites negative handles to atom IDs in place, which
            // would break any sort order).
            let has_arena = from.iter().any(|&x| rules[x].0.arena.iter().any(|&a| a));
            let key = (!has_arena)
                .then(|| bounds.get(&h).and_then(|bd| HeadKey::of(rel.first_order(), bd)))
                .flatten()
                .map(|hk| mj::SortKey {
                    parts: hk.parts.iter().map(|&(c, lo, w)| (c as u32, w, lo)).collect(),
                    bits: hk.bits,
                    presorted: false,
                });
            // Made distinct: one rule's rows are already, and in the first order where its run sorted them (`run_key`).
            let one_sorted = from.len() == 1 && runs[from[0]].key.is_some();
            let key = key.filter(|_| from.len() > 1);
            heads_all.push(Head { u, h, from, guess, rows: union, slot: Some(0), words, bound, key, one_sorted });
        }
        pres.push(pre);
    }
    // Every union's rows appended: every sum, then every copy (`append_rows_each`).
    {
        let cols: Vec<Vec<Vec<mj::Col>>> = heads_all.iter().map(|hd| {
            let (runs, rules) = (units[hd.u].0, units[hd.u].1);
            hd.from.iter().map(|&x| {
                let (plan, r) = (rules[x].0, &runs[x]);
                plan.head.iter().zip(&plan.head_slots).map(|(c, s)| match c {
                    Some(v) => mj::Col::Const(*v),
                    None => mj::Col::From(r.uniq_cols.iter().position(|u| u == s).unwrap_or(0)),
                }).collect()
            }).collect()
        }).collect();
        let srcs: Vec<Vec<(&mj::Table, usize, &mj::Words, usize, &[mj::Col])>> = heads_all.iter().zip(&cols).map(|(hd, cols)| {
            let runs = units[hd.u].0;
            hd.from.iter().zip(cols).map(|(&x, c)| {
                let r = &runs[x];
                let u = r.uniq.as_ref().expect("the head's distinct rows");
                (u, u.cap, &r.totals, r.totals.len - 1, c.as_slice())
            }).collect()
        }).collect();
        let unions: Vec<mj::AppendRows<'_>> = heads_all.iter().zip(&srcs).map(|(hd, s)| (s.as_slice(), &hd.rows, (&hd.words, 0))).collect();
        b.append_rows_each(&unions).map_err(e)?;
    }
    // Every union of more than one rule's rows made distinct.
    for hd in &mut heads_all {
        if hd.from.len() <= 1 {
            continue;
        }
        let k = units[hd.u].2.rels[hd.h].k;
        let all: Vector<usize> = (0..k).collect();
        let distinct = b.table(k, hd.guess).map_err(e)?;
        match &hd.key {
            Some(key) => b.dedup_sorted(&hd.rows, &all, 0, 1, &hd.words, &distinct, None, key).map_err(e)?,
            None => b.dedup(&hd.rows, &all, 0, 1, &hd.words, &distinct).map_err(e)?,
        }
        let union = std::mem::replace(&mut hd.rows, distinct);
        pres[hd.u]._hold.0.push(union);
        hd.slot = Some(1);
    }
    // Each less the rows its head holds, read where they lie.
    for hd in &mut heads_all {
        let rel = &units[hd.u].2.rels[hd.h];
        let k = rel.k;
        let Some(held) = rel.in_block().filter(|_| rel.n > 0) else { continue };
        let all: Vector<usize> = (0..k).collect();
        let dev = mj::DevRel::in_block(&held, k).map_err(|e| format!("{e:?}: a relation in its block"))?;
        let ix = b.index(&dev, &all).map_err(|e| format!("{e:?}: an index of {} rows", dev.rows))?;
        rep.in_place += 1;
        index_counted_as(|| "a head's own rows (less those it holds)".into(), &ix, rep);
        let mut d = mj::Stage { mode: mj::ANTI, nkeys: k as u32, ..mj::Stage::default() };
        for c in 0..k {
            d.key_rcol[c] = c as u32;
            d.key_kind[c] = mj::SLOT;
            d.key_slot[c] = c as u32;
        }
        let fresh_rows = b.table(k, hd.guess).map_err(e)?;
        let counters = mj::Words::zeroed(1).map_err(e)?;
        b.stage(d, &hd.rows, Some((&dev, Some(&ix))), &[], None, hd.slot.unwrap_or(0), 2, &hd.words, &counters, None, &fresh_rows).map_err(e)?;
        let rows = std::mem::replace(&mut hd.rows, fresh_rows);
        pres[hd.u]._hold.0.push(rows);
        pres[hd.u]._hold.1.push((dev, ix));
        hd.slot = Some(2);
    }
    // Each head's room reserved: its bound, or where a mapped page is real memory (`mj::rooms_mapped`), its first
    // room (`place_first`), mapped further as its rows reach it.
    let rooms = mj::rooms_mapped();
    let mut placed = Vec::with_capacity(heads_all.len());
    for hd in heads_all {
        let (store, fresh) = (units[hd.u].2, units[hd.u].3);
        let k = store.rels[hd.h].k;
        let first = place_first(rooms, hd.bound, hd.rows.cap);
        let (room, dst, at) = head_room(&store.rels[hd.h], &fresh[hd.h], k, hd.bound, first)?;
        populate_room(&room, at, hd.rows.cap.min(first));
        placed.push((hd, first, room, dst, at));
    }
    // The gate, one for the wave's units: each head's rows within its bound, before any is written there; and within
    // its first room, where it is less: past it the program parks, its room grows (`place_growth`), and it goes on.
    let mut checks: Vec<(mj::At<'_>, Option<mj::At<'_>>, usize)> = Vec::new();
    let mut grows: Vec<(usize, mj::RoomGrow)> = Vec::new();
    for (hd, first, room, _, at) in &placed {
        let slot = hd.slot.unwrap_or(0);
        checks.push((mj::At::Word(&hd.words, slot), None, hd.bound));
        if *first < hd.bound {
            grows.push((checks.len(), place_growth(room, *at, *first, hd.bound, hd.words.reader(slot))));
            checks.push((mj::At::Word(&hd.words, slot), None, *first));
        }
    }
    b.gate_rooms(&checks, grows).map_err(e)?;
    drop(checks);
    for (hd, _, room, dst, at) in placed {
        let k = units[hd.u].2.rels[hd.h].k;
        let ident: Vec<mj::Col> = (0..k).map(mj::Col::From).collect();
        b.place_rows(mj::Rows::Table(&hd.rows), hd.bound, hd.slot, &hd.words, &ident, dst, at).map_err(|e| format!("{e:?}: a head's rows placed"))?;
        let pre = &mut pres[hd.u];
        pre._hold.0.push(hd.rows);
        pre.pending.push((hd.h, room, hd.slot.unwrap_or(0), hd.words, hd.key.is_some() || hd.one_sorted));
    }
    Ok(pres.into_iter().map(|p| (!p.heads.is_empty()).then_some(p)).collect())
}

/// Each head's rows from `runs` (finished), written in place on the device (decision 0325 step 4): the union of its
/// rules' distinct rows (each rule's head columns, constants among them), made distinct when more than one rule makes
/// them, less the rows the head holds (read where they lie, its dead rows skipped), into a relation of a block whose
/// chunks the host reserved for them all (a rule's distinct count is known here, between the passes). The store then
/// takes that relation as it lies (`Fresh::place`): no row is read back. One submission for the stratum's heads.
///
/// A head is left to the rows read back (not in the result) when it folds (a lattice), or when the rows it holds have
/// more columns than a probe's keys. `texts`: `None`, the heads none of whose rules makes texts; else only those
/// (`text_placeable`), their texts named first in place (`name_texts`, symbols of `texts`' table), in a program of
/// their own after the stratum's (`Report::named`).
fn place(runs: &[Run<'static>], rules: &[(&Plan, &JoinRule, usize)], store: &Store, fresh: &[Fresh], rep: &mut Report, texts: Option<&Arc<crate::content_store::atoms::Atoms>>) -> Result<PlacedHeads, String> {
    let mut placed = PlacedHeads::default();
    let mut heads: Vector<usize> = rules[..runs.len()].iter().map(|r| r.2).collect();
    heads.sort_unstable();
    heads.dedup();
    let mut batch: Option<mj::Batch> = None;
    let mut pending: Vec<(usize, super::Placed, Option<usize>, usize, mj::Words)> = Vec::new();
    let mut hold = Hold::default();
    for h in heads {
        let rel = &store.rels[h];
        let k = rel.k;
        let xs: Vec<usize> = (0..runs.len()).filter(|&x| rules[x].2 == h).collect();
        let makes = xs.iter().any(|&x| rules[x].0.texts_named());
        // A found head's texts are values of one arena: its runs' all (a run made again made its texts in another).
        let one_arena = xs.windows(2).all(|w| match (&runs[w[0]].arena, &runs[w[1]].arena) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        });
        match texts {
            None if makes || !one_arena || rel.folds() || k == 0 || k > 16 || (rel.n > 0 && k > mj::MAX_KEYS) => continue,
            Some(_) if !makes || !text_placeable(rel, xs.iter().map(|&x| rules[x].0)) => continue,
            _ => {}
        }
        if let Some(atoms) = texts {
            for &x in &xs {
                name_texts(&runs[x], atoms, rep)?;
            }
        }
        placed.heads.push(h);
        let from: Vec<(&Run<'static>, usize)> = xs.iter().map(|&x| (&runs[x], runs[x].totals.get(runs[x].totals.len - 1) as usize)).collect();
        let cap: usize = from.iter().map(|f| f.1).sum();
        if cap == 0 {
            continue;
        }
        let b = match &mut batch {
            Some(b) => b,
            None => batch.insert(direct_batch(None)?),
        };
        // Less the rows the head holds, and those other writers placed for it that the store has not taken yet
        // (`Fresh::placed`), each read where it lies. The store takes every lot as it lies: left out, a lot repeated an earlier one's rows (t50
        // step 9, Metal at 512 MB: `xd_raw_parameter_annotation`'s two rules in two groups, about twice its rows in
        // 13 of 36 chunks).
        let mut against: Vec<(crate::code_rule_dsl::facts::rows::InBlock, usize, usize)> = Vec::new();
        if rel.n > 0
            && let Some(held) = rel.in_block()
        {
            let n = held.rows as usize;
            against.push((held, 0, n));
        }
        for lot in fresh[h].lots() {
            against.push(lot_rows(lot));
        }
        encode_head_place(b, k, cap, &from, &against, rep, &mut hold, |cap| head_room(rel, &fresh[h], k, cap, cap), &mut pending, h)?;
    }
    if let Some(mut b) = batch {
        finish_timed(&mut b, rep)?;
        if texts.is_some() {
            rep.named += 1;
        }
    }
    drop(hold);
    for (h, room, slot, cap, words) in pending {
        placed.parts.push((h, claim_placed(room, slot, cap, &words, rep), false));
    }
    Ok(placed)
}

/// What `place`'s and `name_wave`'s work reads, held until their program is done.
#[derive(Default)]
struct Hold(Vec<mj::Table>, Vec<(mj::DevRel, mj::DevIndex)>);

/// A lot of a head's rows not yet taken (`Fresh::lots`), where it lies: its relation in its block, and the rows of it
/// that are the lot's.
fn lot_rows(lot: &super::Placed) -> (crate::code_rule_dsl::facts::rows::InBlock, usize, usize) {
    match lot {
        super::Placed::Part(p) => (p.in_block(p.len()), 0, p.len() as usize),
        // The tail's rows to the lot's last: the relation's own there, then the lot's.
        super::Placed::Tail { lent, n } => (lent.tail().in_block(lent.at + n), 0, (lent.at + n) as usize),
        // Its slots of the wave's room: other lots' and the CPU's rows of the wave lie around them.
        super::Placed::Wave { room, r, row, n } => (room.part(*r).in_block(row + n), *row as usize, *n as usize),
    }
}

/// One head's rows placed, encoded into `b`: the union of its runs' distinct rows (`from`: each run and its rows),
/// in the head's columns (constants among them), made distinct when more than one run makes them, less each of
/// `against` (a relation in its block, and its rows from and count), into the room `room` reserves for `cap` rows.
/// Into `pending`: the head `h`, its room, its count's slot (`None`: the union's, `cap`), its cap and its words.
#[allow(clippy::too_many_arguments)]
fn encode_head_place(b: &mut mj::Batch, k: usize, cap: usize, from: &[(&Run<'static>, usize)], against: &[(crate::code_rule_dsl::facts::rows::InBlock, usize, usize)], rep: &mut Report, hold: &mut Hold,
                     room: impl FnOnce(usize) -> Result<(super::Placed, mj::DevRel, usize), String>,
                     pending: &mut Vec<(usize, super::Placed, Option<usize>, usize, mj::Words)>, h: usize) -> Result<(), String> {
    // The union, in the head's columns.
    let union = mj::Table::new(k, cap).map_err(|e| format!("{e:?}: a union of {cap} rows"))?;
    let mut at = 0;
    for &(r, n) in from {
        let plan = &*r.plan;
        let cols: Vec<mj::Col> = plan.head.iter().zip(&plan.head_slots).map(|(c, s)| match c {
            Some(v) => mj::Col::Const(*v),
            None => mj::Col::From(r.uniq_cols.iter().position(|u| u == s).unwrap_or(0)),
        }).collect();
        b.copy_rows(mj::Rows::Table(r.uniq.as_ref().expect("the head's distinct rows")), n, &cols, mj::Rows::Table(&union), at).map_err(|e| format!("{e:?}"))?;
        at += n;
    }
    // Its counts: the union's (0), its distinct rows' (1), then each subtraction's.
    let words = mj::Words::zeroed(2 + against.len().max(1)).map_err(|e| format!("{e:?}"))?;
    words.set(0, cap as u32);
    let all: Vector<usize> = (0..k).collect();
    // Made distinct: one rule's rows are already, but for its texts named (two arena values of one text are one
    // symbol).
    let named = from.iter().any(|(r, _)| r.named.get());
    let (mut rows, mut slot) = if from.len() > 1 || named {
        let distinct = mj::Table::new(k, cap).map_err(|e| format!("{e:?}"))?;
        b.dedup(&union, &all, 0, 1, &words, &distinct).map_err(|e| format!("{e:?}"))?;
        hold.0.push(union);
        (distinct, Some(1))
    } else {
        (union, None)
    };
    for (j, (held, from, n)) in against.iter().enumerate() {
        let dev = mj::DevRel::in_block_from(held, k, *from, *n).map_err(|e| format!("{e:?}: a relation in its block"))?;
        let ix = b.index(&dev, &all).map_err(|e| format!("{e:?}: an index of {} rows", dev.rows))?;
        rep.in_place += 1;
        index_counted_as(|| "a head's own rows (less those it holds)".into(), &ix, rep);
        let mut d = mj::Stage { mode: mj::ANTI, nkeys: k as u32, ..mj::Stage::default() };
        for c in 0..k {
            d.key_rcol[c] = c as u32;
            d.key_kind[c] = mj::SLOT;
            d.key_slot[c] = c as u32;
        }
        let fresh_rows = mj::Table::new(k, cap).map_err(|e| format!("{e:?}"))?;
        let counters = mj::Words::zeroed(1).map_err(|e| format!("{e:?}"))?;
        // A stage reads its bindings' count from its in-slot: the union's is the cap (slot 0).
        b.stage(d, &rows, Some((&dev, Some(&ix))), &[], None, slot.unwrap_or(0), 2 + j, &words, &counters, None, &fresh_rows).map_err(|e| format!("{e:?}"))?;
        hold.0.push(std::mem::replace(&mut rows, fresh_rows));
        hold.1.push((dev, ix));
        slot = Some(2 + j);
    }
    let (room, dst, at) = room(cap)?;
    let ident: Vec<mj::Col> = (0..k).map(mj::Col::From).collect();
    b.place_rows(mj::Rows::Table(&rows), cap, slot, &words, &ident, dst, at).map_err(|e| format!("{e:?}: a head's rows placed"))?;
    hold.0.push(rows);
    pending.push((h, room, slot, cap, words));
    Ok(())
}

/// A placed head's room (`encode_head_place`'s), its rows written: the rows the store takes.
fn claim_placed(room: super::Placed, slot: Option<usize>, cap: usize, words: &mj::Words, rep: &mut Report) -> super::Placed {
    let n = slot.map_or(cap, |s| words.get(s) as usize).min(cap);
    // SAFETY: the batch is finished, and `place_rows` wrote every column of rows `0..n` of the room (`n` within
    // `cap`, the rows its room reserved).
    let part = unsafe { written(room, n) };
    rep.distinct += n as u64;
    rep.placed += n as u64;
    part
}

/// Whether a head whose rules (`plans`) make texts can be placed on the device once they are named (`place`'s
/// `texts`): it does not fold, its rows' width is a probe's keys', the rows it holds lie in one block, and each rule's
/// texts are columns of its distinct rows (not a constant).
fn text_placeable<'a>(rel: &super::Rel, mut plans: impl Iterator<Item = &'a Plan>) -> bool {
    let k = rel.k;
    !rel.folds() && k > 0 && k <= mj::MAX_KEYS && (rel.n == 0 || rel.in_block().is_some())
        && plans.all(|p| p.head.len() == k && p.arena.iter().zip(&p.head).all(|(&a, h)| !a || h.is_none()))
}

/// The symbols of run `r`'s made texts `vals` (arena values, a column of its distinct rows): a node's text whose node
/// the head holds (`nodes`: that column) its term's atom (decision 0706 E1), the rest interned in `atoms`, all at once.
/// By an integer hash: a std map's SipHash at every value and again at every row was 0.79 s of the 2.1 s the decode
/// took on m3's `all` (the join program on the CPU), more than the rows' writes into the store.
fn text_symbols(r: &Run<'_>, vals: &[i64], nodes: Option<&[i64]>, atoms: &Arc<crate::content_store::atoms::Atoms>, rep: &mut Report) -> Result<rustc_hash::FxHashMap<i64, i64>, String> {
    let plan = &*r.plan;
    let ar = r.arena.as_ref().ok_or("an arena text with no arena")?;
    let text = |v: i64| ar.text(v);
    let mut symbols: rustc_hash::FxHashMap<i64, i64> = rustc_hash::FxHashMap::default();
    if let (Some(nodes), Some(source)) = (nodes, plan.nodes.as_deref().and_then(node_source)) {
        use crate::code_rule_dsl::facts::vtab::Source as _;
        // The run's table: its address and its database (an atom of the source's only where it is that table's).
        let at = (Arc::as_ptr(atoms).cast::<()>(), atoms.database());
        for (&v, &node) in vals.iter().zip(nodes) {
            if !symbols.contains_key(&v)
                && let Some(a) = source.node_atom("rr_node_text_any", node, true, &|_| None, at)
            {
                super::count_term_atom_for_tests();
                symbols.insert(v, a);
            }
        }
    }
    // The rest, each once, in the order they lie (the host never sorts): a value's first sight marks it in `symbols`,
    // its symbol written once interned.
    let mut rest: Vector<i64> = Vector::new();
    for &v in vals {
        if let std::collections::hash_map::Entry::Vacant(e) = symbols.entry(v) {
            e.insert(-1);
            rest.push(v);
        }
    }
    let strs = rest.iter().map(|&v| {
        let b = text(v).ok_or("an arena text past its arena")?;
        std::str::from_utf8(b).map_err(|_| "an arena text that is not UTF-8".to_owned())
    }).collect::<Result<Vec<&str>, String>>()?;
    let ids = atoms.intern_all(&strs).map_err(|e| format!("the arena texts' symbols: {e}"))?;
    rep.made += strs.len() as u64;
    symbols.extend(rest.into_iter().zip(ids).map(|(v, id)| (v, i64::from(id))));
    Ok(symbols)
}

/// Run `r`'s made texts named in place, in its head's distinct rows (`uniq`): each column of arena values rewritten to
/// their symbols (`text_symbols`), so its rows are the head's and can be placed (`place`'s `texts`).
fn name_texts(r: &Run<'_>, atoms: &Arc<crate::content_store::atoms::Atoms>, rep: &mut Report) -> Result<(), String> {
    if r.named.replace(true) {
        return Ok(());
    }
    let plan = &*r.plan;
    let distinct = r.totals.get(r.totals.len - 1) as usize;
    let uniq = r.uniq.as_ref().ok_or("a text head's run with no distinct rows")?;
    let slot = |c: usize| r.uniq_cols.iter().position(|u| *u == plan.head_slots[c]).unwrap_or(0);
    let mut named: Vec<usize> = Vec::new();
    for (c, &a) in plan.arena.iter().enumerate() {
        if !a || plan.found[c] || plan.head[c].is_some() || named.contains(&slot(c)) {
            continue;
        }
        let s = slot(c);
        named.push(s);
        let symbols = text_symbols(r, uniq.column(s, distinct), plan.arena_node[c].map(|nc| uniq.column(slot(nc), distinct)), atoms, rep)?;
        uniq.rewrite(s, distinct, |v| symbols[&v]);
    }
    Ok(())
}

/// Whether heads' made texts are found on the device (decision 0735: `ROW_FIND_TEXT`, in the stratum's one program),
/// or named by the host and placed by a program after it (`place`'s `texts`, a wave's in one, `name_wave`).
/// `RERAIL_TEXT_HEADS=named` for the second, read once.
pub(in crate::code_rule_dsl) fn found_heads() -> bool {
    mj::found_heads()
}

/// The rows of a placed lot where they lie: their part, the first, and how many.
fn placed_rows(p: &super::Placed) -> (&crate::code_rule_dsl::facts::rows::Part, u32, u32) {
    match p {
        super::Placed::Part(part) => (part, 0, part.len()),
        super::Placed::Tail { lent, n } => (lent.tail(), lent.at, *n),
        super::Placed::Wave { room, r, row, n } => (room.part(*r), *row, *n),
    }
}

/// The texts no atom was of the found heads' rows placed (`placed`; `Plan::found`), named where the rows lie: each
/// such value (an arena text, one a content) its symbol, interned at once, written in its place (`Part::put`). The
/// rest of the rows' values are the atoms the device found.
fn name_found(runs: &[Run<'static>], rules: &[(&Plan, &JoinRule, usize)], placed: &PlacedHeads, atoms: &Arc<crate::content_store::atoms::Atoms>, rep: &mut Report) -> Result<(), String> {
    for (h, part, _) in &placed.parts {
        let xs: Vec<usize> = (0..runs.len()).filter(|&x| rules[x].2 == *h).collect();
        let k = xs.first().map_or(0, |&x| rules[x].0.head.len());
        let cols: Vec<usize> = (0..k).filter(|&c| xs.iter().any(|&x| rules[x].0.found.get(c).copied().unwrap_or(false))).collect();
        let Some(ar) = xs.iter().find_map(|&x| runs[x].arena.as_ref()) else { continue };
        if cols.is_empty() {
            continue;
        }
        let (p, from, n) = placed_rows(part);
        // Each text once, in the order the rows lie (the host never sorts): its place among them by its value.
        let mut texts: Vector<i64> = Vector::new();
        let mut place: rustc_hash::FxHashMap<i64, usize> = rustc_hash::FxHashMap::default();
        for &c in &cols {
            for i in from..from + n {
                let v = p.get(i, c);
                if v < 0 && let std::collections::hash_map::Entry::Vacant(e) = place.entry(v) {
                    e.insert(texts.len());
                    texts.push(v);
                }
            }
        }
        if texts.is_empty() {
            continue;
        }
        let strs = texts.iter().map(|&v| {
            let b = ar.text(v).ok_or("an arena text past its arena")?;
            std::str::from_utf8(b).map_err(|_| "an arena text that is not UTF-8".to_owned())
        }).collect::<Result<Vec<&str>, String>>()?;
        let ids = atoms.intern_all(&strs).map_err(|e| format!("the arena texts' symbols: {e}"))?;
        rep.made += strs.len() as u64;
        for &c in &cols {
            for i in from..from + n {
                let v = p.get(i, c);
                if v < 0 {
                    let at = *place.get(&v).ok_or("a text placed that was not named")?;
                    // SAFETY: the program that placed the rows is finished, and the store has not taken them: no
                    // reader or other writer touches them.
                    unsafe { p.put(i, c, i64::from(ids[at])) };
                }
            }
        }
    }
    Ok(())
}

/// A stratum waiting for its wave (`submit`, `submit_units`), by ticket: its encoded runs, its wave, its report so far,
/// its live rules, its heads its program placed, its text heads (`TextHead`), and those its wave's naming program
/// placed (`name_wave`).
struct Parked {
    runs: Vec<Run<'static>>,
    wave: u64,
    rep: Report,
    live: Vector<usize>,
    pre: Option<PrePlaced>,
    texts: Vec<TextHead>,
    named: Option<Named>,
}

/// A parked stratum's head whose rules make texts, as its wave's naming program places it (`name_wave`): its
/// relation's width, the rows it holds (where they lie), its wave room, its runs, and the symbols' table.
struct TextHead {
    h: usize,
    k: usize,
    n: usize,
    held: Option<crate::code_rule_dsl::facts::rows::InBlock>,
    wave: Arc<crate::code_rule_dsl::facts::rows::WaveRoom>,
    from: Vector<usize>,
    atoms: Arc<crate::content_store::atoms::Atoms>,
}

/// A parked stratum's text heads placed by its wave's naming program: the rows each held then (the stratum checks its
/// heads still hold them), and where the rows went.
struct Named {
    held: Vec<(usize, usize)>,
    placed: PlacedHeads,
}

/// The text heads of a stratum encoded (`runs` of `rules`) that its wave's naming program can place (`text_placeable`).
fn text_heads(runs: &[Run<'static>], rules: &[(&Plan, &JoinRule, usize)], store: &Store, names: &Interner) -> Vec<TextHead> {
    let mut heads: Vector<usize> = rules[..runs.len()].iter().filter(|r| r.0.texts_named()).map(|r| r.2).collect();
    heads.sort_unstable();
    heads.dedup();
    heads.into_iter().filter_map(|h| {
        let rel = &store.rels[h];
        let from: Vector<usize> = (0..runs.len()).filter(|&x| rules[x].2 == h).collect();
        text_placeable(rel, from.iter().map(|&x| rules[x].0)).then(|| TextHead {
            h,
            k: rel.k,
            n: rel.n,
            held: if rel.n > 0 { rel.in_block() } else { None },
            wave: rel.wave_room(),
            from,
            atoms: Arc::clone(names.atoms()),
        })
    }).collect()
}

/// The wave's text heads named and placed, in one program for the whole wave (its second): `this` (the stratum
/// resuming first, `runs` and `texts`) and every stratum of the wave still parked, each whose runs run again from
/// none of their stages (else its text heads are its own, `complete`'s). `this`' placed heads; the others' into their
/// `Parked::named`. The program's launches are `rep`'s, the wave's first stratum's (`Report::named`).
fn name_wave(wave: u64, runs: &[Run<'static>], texts: &[TextHead], rep: &mut Report) -> Result<Option<Named>, String> {
    let ready = |runs: &[Run<'static>]| runs.iter().all(|r| r.overflow().is_none() && !r.arena_full() && r.failed().is_none());
    let mut others: Vec<(u64, Parked)> = SUSPENDED.with_borrow_mut(|s| {
        let ts: Vec<u64> = s.iter().filter(|(_, v)| v.wave == wave && !v.texts.is_empty() && v.named.is_none() && ready(&v.runs)).map(|(t, _)| *t).collect();
        ts.into_iter().map(|t| (t, s.remove(&t).expect("a parked stratum"))).collect()
    });
    let mine = !texts.is_empty() && ready(runs);
    let result = (|| -> Result<(Option<Named>, Vec<Option<Named>>), String> {
        let strata: Vec<(&[Run<'static>], &[TextHead])> = mine.then_some((runs, texts)).into_iter().chain(others.iter().map(|(_, p)| (&p.runs[..], &p.texts[..]))).collect();
        if strata.is_empty() {
            return Ok((None, Vec::new()));
        }
        let mut b = direct_batch(None)?;
        let mut hold = Hold::default();
        let mut pendings: Vec<Vec<(usize, super::Placed, Option<usize>, usize, mj::Words)>> = Vec::with_capacity(strata.len());
        let mut any = false;
        for (runs, texts) in &strata {
            let mut pending = Vec::new();
            for t in texts.iter() {
                for &x in &t.from {
                    name_texts(&runs[x], &t.atoms, rep)?;
                }
                let from: Vec<(&Run<'static>, usize)> = t.from.iter().map(|&x| (&runs[x], runs[x].totals.get(runs[x].totals.len - 1) as usize)).collect();
                let cap: usize = from.iter().map(|f| f.1).sum();
                if cap == 0 {
                    continue;
                }
                any = true;
                let against: Vec<_> = t.held.iter().map(|held| (held.clone(), 0, held.rows as usize)).collect();
                let (k, h) = (t.k, t.h);
                encode_head_place(&mut b, k, cap, &from, &against, rep, &mut hold, |cap| head_room_in(&|| Arc::clone(&t.wave), None, k, cap, cap), &mut pending, h)?;
            }
            pendings.push(pending);
        }
        if any {
            finish_timed(&mut b, rep)?;
            rep.named += 1;
        }
        drop(hold);
        let mut nameds = strata.iter().zip(pendings).map(|((_, texts), pending)| {
            let mut placed = PlacedHeads { heads: texts.iter().map(|t| t.h).collect(), parts: Vec::new() };
            for (h, room, slot, cap, words) in pending {
                placed.parts.push((h, claim_placed(room, slot, cap, &words, rep), false));
            }
            Some(Named { held: texts.iter().map(|t| (t.h, t.n)).collect(), placed })
        }).collect::<Vec<_>>();
        let this = if mine { nameds.remove(0) } else { None };
        Ok((this, nameds))
    })();
    // The others parked again, each with its heads placed (none on a failure: each places its own).
    let (this, nameds) = match result {
        Ok(r) => r,
        Err(e) => {
            SUSPENDED.with_borrow_mut(|s| s.extend(others));
            return Err(e);
        }
    };
    for ((_, p), n) in others.iter_mut().zip(nameds) {
        p.named = n;
    }
    SUSPENDED.with_borrow_mut(|s| s.extend(others));
    crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "waves whose text heads one program placed", 1);
    Ok(this)
}

/// The most rounds a recursive component runs on the device before it is refused (and runs on the CPU).
const ROUNDS_MAX: usize = 4096;

/// A recursive component's relations on the device, between its rounds (`fixpoint`): each one's rows so far and its
/// last round's new rows, and their sorts by the key columns the probes read them by.
#[derive(Default)]
struct Own {
    total: HashMap<usize, Rc<mj::DevRel>>,
    delta: HashMap<usize, Rc<mj::DevRel>>,
    sorts: HashMap<(usize, bool, Vector<usize>), Rc<mj::DevIndex>>,
    /// The growths its rounds saw (`counted`), by rule and stage: a round's next is guessed from them, in the
    /// component's own order, before the run's memo as filed (decision 0478 step 7).
    growth: HashMap<(u64, usize), f64>,
    /// Each relation's keys (`delta`: its last round's), every one a stage of the component's plans probes it by: its
    /// deltas are made with room for an index of each, so no probe is refused for want of room
    /// (decision 0353 step 6). A total grows in a block with room for its indexes (`SetHead`).
    keys: HashMap<(usize, bool), Vec<Vector<usize>>>,
    /// Each live relation's rows (`delta`: its delta's) as the last program left them (`device_rounds`): a stage's
    /// guess of its rows out reads these, not the relation's bound.
    now: HashMap<(usize, bool), usize>,
}

impl Own {
    /// Each relation's keys (`Own::keys`) gathered from the component's plans.
    fn keyed<'a>(plans: impl Iterator<Item = &'a Plan>) -> HashMap<(usize, bool), Vec<Vector<usize>>> {
        let mut keys: HashMap<(usize, bool), Vec<Vector<usize>>> = HashMap::new();
        let mut add = |at: (usize, bool), cols: Vector<usize>| {
            let ks = keys.entry(at).or_default();
            if !cols.is_empty() && !ks.contains(&cols) {
                ks.push(cols);
            }
        };
        for plan in plans {
            for s in &plan.stages {
                if let Kind::Own { rel, delta, cols } = &s.kind {
                    add((*rel, *delta), cols.clone());
                }
            }
        }
        keys
    }

    /// How many indexes relation `rel`'s (`delta`: its last round's) has room for.
    fn room(&self, rel: usize, delta: bool) -> usize {
        self.keys.get(&(rel, delta)).map_or(1, |k| k.len().max(1))
    }

    /// Relation `rel`'s rows (`delta`: its last round's) and their sort by `cols`, encoded into `batch` the first
    /// time a round asks; `None` when it has no rows.
    fn get(&mut self, rel: usize, delta: bool, cols: &[usize], batch: &mut mj::Batch, rep: &mut Report) -> Result<Option<(Rc<mj::DevRel>, Option<Rc<mj::DevIndex>>)>, String> {
        let Some(dev) = (if delta { &self.delta } else { &self.total }).get(&rel).cloned() else { return Ok(None) };
        if dev.rows == 0 {
            return Ok(None);
        }
        if cols.is_empty() {
            return Ok(Some((dev, None)));
        }
        let key = (rel, delta, Vector::from(cols));
        // A sort an earlier round's batch made is found again where its relation keeps it (`mj::Batch::again`): that
        // batch may have given it back (another batch built the same one, or its builder was cut by an overflow), and
        // a given-back index reads no rows. The cache handed it out as it was before: the next round's probes then
        // derived nothing from it.
        if let Some(ix) = self.sorts.get(&key).cloned() {
            let ix = batch.again(&dev, &ix).map_err(|e| format!("{e:?}: an index of {} rows found again", dev.rows))?;
            index_counted_as(|| "a recursive stratum's own relation (its room, not rows built)".into(), &ix, rep);
            self.sorts.insert(key, ix.clone());
            return Ok(Some((dev, Some(ix))));
        }
        let ix = Rc::new(batch.index(&dev, cols).map_err(|e| format!("{e:?}: an index of {} rows", dev.rows))?);
        index_counted_as(|| "a recursive stratum's own relation (its room, not rows built)".into(), &ix, rep);
        self.sorts.insert(key, ix.clone());
        Ok(Some((dev, Some(ix))))
    }

    /// Whether every own relation `plan` reads has rows: a probe over one without reads nothing, and is not run.
    fn ready(&self, plan: &Plan) -> bool {
        plan.stages.iter().all(|s| match &s.kind {
            Kind::Own { rel, delta, .. } => (if *delta { &self.delta } else { &self.total }).get(rel).is_some_and(|d| d.rows > 0),
            _ => true,
        })
    }
}

/// Whether `plan` reads the component's own relations (a delta probe's plan).
pub(in crate::code_rule_dsl) fn reads_own(plan: &Plan) -> bool {
    plan.stages.iter().any(|s| matches!(s.kind, Kind::Own { .. }))
}

/// A round's rules encoded into `batch`: each one's head rows made distinct on the device, with their count. A rule
/// over an own relation with no rows, or over an empty input (`reads_empty_input`), is not run (`None`).
#[allow(clippy::too_many_arguments)]
fn round_runs<'p>(rules: &[(&'p Plan, &JoinRule, usize)], own: &mut Own, names: &Interner, rep: &mut Report, batch: &mut mj::Batch, sizes: &HashMap<(usize, usize), usize>, store: &Store,
                  bounds: &HashMap<usize, Vec<[i64; 2]>>, set_head: &dyn Fn(usize) -> bool) -> Result<Vec<Option<Run<'p>>>, String> {
    let mut runs: Vec<Option<Run<'p>>> = Vec::with_capacity(rules.len());
    let mut slab = mj::WordsSlab::new();
    for (x, (plan, j, h)) in rules.iter().enumerate() {
        if !own.ready(plan) || super::reads_empty_input(j) {
            runs.push(None);
            continue;
        }
        let mut r = Run::new(plan, j, store.stratum, &mut slab)?;
        // A set head's rule leaves its rows as its last stage wrote them: its head's union is made distinct less the
        // rows the head holds, once (`encode_live_tail`), so made distinct here too its rows were made so twice.
        r.raw = set_head(*h);
        // Its head's rows made distinct in its first order where its bounds pack it (t58 increment A).
        r.key = bounds.get(h).and_then(|b| run_key(plan, &r.uniq_cols, &store.rels[*h], b)).filter(|_| !r.raw);
        // Its tables' rows as a program of rounds sized them (`device_rounds`), else guessed as it encodes.
        for (o, c) in r.caps.iter_mut().enumerate().skip(1) {
            if let Some(&n) = sizes.get(&(x, o)) {
                *c = n;
            }
        }
        runs.push(Some(r));
    }
    // The round's rules level-major, their stages at each depth launched together (decision 0601).
    encode_levels(&mut runs.iter_mut().flatten().map(|r| (r, 0)).collect::<Vec<_>>(), batch, rep, own, names)?;
    Ok(runs)
}

/// Head `h`'s rows of a round from every rule of `rules` that makes it (`runs`), end to end in one table on the device
/// (`append_rows`), their count in slot 0 of words of 3 (`[union, distinct, new]`), and the rows guessed: none when no
/// rule of it ran. The table is placed by its rows (decision 0603 step 5d); the head gate bounds them
/// (`encode_live_tail`).
fn union_of(runs: &[Option<Run<'_>>], rules: &[(&Plan, &JoinRule, usize)], h: usize, store: &Store, named: &HashMap<i64, i64>, batch: &mut mj::Batch) -> Result<Option<(mj::Table, mj::Words, usize)>, String> {
    let text_head = matches!(store.rels[h].device_lattice(), Some(Ok((3, ..))));
    let k = store.rels[h].k;
    let from: Vec<(usize, &Run<'_>)> = runs.iter().enumerate().filter_map(|(x, r)| r.as_ref().filter(|_| rules[x].2 == h).map(|r| (x, r))).collect();
    // A run not run again in a round a gate stopped keeps its rows of the finished batch: their room is the rows the
    // device wrote (`Table::room`), not the guess.
    // Each rule's head rows: made distinct (`Run::uniq`), or as its last stage wrote them (`Run::raw`); and their
    // count's slot of its totals.
    fn rows_of<'a>(r: &'a Run<'_>) -> Option<(&'a mj::Table, usize)> {
        if r.raw {
            let last = r.io.last().map_or(0, |io| io.1);
            r.tables[last].as_ref().map(|t| (t, last))
        } else {
            r.uniq.as_ref().map(|u| (u, r.totals.len - 1))
        }
    }
    let cap: usize = from.iter().map(|(_, r)| rows_of(r).map_or(0, |(t, _)| t.room())).sum();
    if cap == 0 {
        return Ok(None);
    }
    let union = batch.table(k, cap).map_err(|e| format!("{e:?}: a union of {cap} rows"))?;
    let words = mj::Words::zeroed(3).map_err(|e| format!("{e:?}"))?;
    let cols: Vec<Vec<mj::Col>> = from.iter().map(|(x, r)| {
        let plan = rules[*x].0;
        plan.head.iter().zip(&plan.head_slots).enumerate().map(|(col, (c, s))| match c {
            // A shortlex_min value named as a constant: its text in the arena (decision 0307).
            Some(v) if col == k - 1 && text_head => mj::Col::Const(named[v]),
            Some(v) => mj::Col::Const(*v),
            // The slot's column of its distinct rows; of its last stage's rows, the slot itself.
            None => {
                let at = r.uniq_cols.iter().position(|u| u == s).unwrap_or(0);
                mj::Col::From(if r.raw { r.uniq_cols.get(at).copied().unwrap_or(0) } else { at })
            }
        }).collect()
    }).collect();
    let srcs: Vec<(&mj::Table, usize, &mj::Words, usize, &[mj::Col])> = from.iter().zip(&cols).map(|((_, r), c)| {
        let (t, slot) = rows_of(r).expect("the head's rows");
        (t, t.room(), &r.totals, slot, c.as_slice())
    }).collect();
    batch.append_rows(&srcs, &union, (&words, 0)).map_err(|e| format!("{e:?}"))?;
    Ok(Some((union, words, cap)))
}

/// The gate after a round's joins (`mj::Batch::gate`): every stage's table of every run, by its room.
fn round_gate(runs: &[Option<Run<'_>>], batch: &mut mj::Batch) -> Result<(), String> {
    // A placed table's room is its rows: not checked.
    let checks: Vec<(mj::At<'_>, Option<mj::At<'_>>, usize)> = runs
        .iter()
        .flatten()
        // A class item's stages but its last have no tables (the class holds their rows).
        .flat_map(|r| {
            r.io.iter().filter(|(i, o)| i != o && !r.tables[*o].as_ref().is_some_and(mj::Table::placed)).map(move |&(_, o)| (mj::At::Word(&r.totals, o), None, r.caps[o]))
        })
        .collect();
    batch.gate(&checks).map_err(|e| format!("{e:?}"))
}

/// The `Done` of a batch's work into `rep`.
fn tally(rep: &mut Report, done: &mj::Done) {
    rep.submissions += done.submissions;
    rep.dispatches += done.dispatches;
    rep.relaunches += done.relaunches;
    rep.remaps += done.remaps;
    rep.room_remaps += done.room_remaps;
    rep.maps_grown += done.maps_grown;
    rep.taken += done.taken;
    rep.chained += done.chained[0];
    rep.chained_groups += done.chained[1];
    rep.chained_one += done.chained[2];
    rep.programs += done.programs;
    if done.launch_items != 0 {
        rep.launch_items = if rep.launch_items == 0 { done.launch_items } else { rep.launch_items.min(done.launch_items) };
    }
    rep.gpu_seconds += done.gpu_seconds;
    rep.levels += done.levels;
    rep.screened += done.screened;
}

/// A recursive component's fixpoint on the device: its seed joins `seeds` once, then its delta joins `deltas` in
/// rounds, each round's new rows (made distinct, less the rows the relation has) its next delta, until a round makes
/// none. Each relation's rows stay on the device between rounds; the host reads one count per relation a round, and
/// the new rows once, at the end, into `fresh` as the CPU's waves would add them. `heads` are the component's
/// relations, which must be empty when it starts. Returns each rule's rows made, seeds then deltas, and whether the
/// device reached the fixpoint: a round too narrow for the device hands the component back (decision 0657, `narrow`),
/// its rows so far in `fresh` for the CPU's waves to go on from.
pub(in crate::code_rule_dsl) fn fixpoint(seeds: &[(&Plan, &JoinRule, usize)], deltas: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<(Vector<u64>, bool), String> {
    fixpoint_(seeds, deltas, heads, store, names, fresh)
}

fn fixpoint_(seeds: &[(&Plan, &JoinRule, usize)], deltas: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<(Vector<u64>, bool), String> {
    // A measurement aid (`RERAIL_STAGE_PROF`): the rounds' items counted by their stratum, as a stratum's joins' are.
    let _tag = rerail_ukl_rust::stage_prof::on().then(|| {
        let p = crate::code_rule_dsl::logic::profile::current_path();
        let name = p.split('/').rev().find_map(|c| c.strip_prefix("stratum ")).map_or(p.as_str(), |c| c.trim_end_matches(" (in a job)"));
        StageTag(rerail_ukl_rust::stage_prof::set_tag(rerail_ukl_rust::stage_prof::intern(&format!("{name} (rounds)"))))
    });
    let why = match fixable(heads, store) {
        Ok(()) => match on_lane("stratum class rounds", seeds.len() + deltas.len(), || fixpoint_classes(seeds, deltas, heads, store, names, fresh))? {
            Ok(r) => return Ok(r),
            Err(why) => why,
        },
        Err(why) => why,
    };
    let r = on_lane("stratum rounds", seeds.len() + deltas.len(), || fixpoint_here(seeds, deltas, heads, store, names, fresh))?;
    LAST.with_borrow_mut(|l| {
        if let Some(r) = l {
            r.classes_refused = Some(why);
        }
    });
    Ok(r)
}

/// Whether a recursive component's rounds may run as join classes (`fixpoint_classes`, which refuses it where a
/// rule has no class on the device): its heads empty, each a set or a lattice the device folds (`run_rounds`'
/// `HeadRun::lat`), which keeps no levels (a row's round is its key's last change, which its marks hold only a launch).
fn fixable(heads: &[usize], store: &Store) -> Result<(), &'static str> {
    let refuse = |why: &'static str| {
        crate::code_rule_dsl::logic::lanes::prof::count("join classes (decision 0724)", why, 1);
        Err(why)
    };
    for &h in heads {
        match store.rels[h].device_lattice() {
            Some(Err(_)) => return refuse("a recursive component's lattice head of a fold the device has not"),
            Some(Ok(_)) if store.rels[h].keeps_levels() => return refuse("a recursive component's lattice head keeping levels"),
            _ => {}
        }
        if store.rels[h].n != 0 {
            return refuse("a recursive component's head holding rows");
        }
    }
    Ok(())
}

/// A recursive component's heads as its classes read them (`CompRows`): each head's one relation (`parts`), its
/// place among the heads, and the maps of their rows its probes ask for (`run_rounds`' `maps`).
struct Comp<'a> {
    heads: &'a [usize],
    blocks: &'a [crate::code_rule_dsl::facts::rows::InBlock],
    maps: std::cell::RefCell<Vec<rerail_join_classes::device::MapOf>>,
}

impl super::CompRows for Comp<'_> {
    fn head(&self, r: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        let i = self.heads.iter().position(|&h| h == r)?;
        Some((self.blocks[i].clone(), i))
    }
    fn map(&self, h: usize, cols: &[u32], delta: bool) -> usize {
        let of = rerail_join_classes::device::MapOf { head: h, cols: cols.to_vec(), delta };
        let mut maps = self.maps.borrow_mut();
        maps.iter().position(|m| *m == of).unwrap_or_else(|| {
            maps.push(of);
            maps.len() - 1
        })
    }
}

/// A recursive component's fixpoint as join classes (decision 0724, step 4): each head one relation of its own, in
/// a block with room to grow (`HEAD_ROOM`); its seeds' and delta rules' classes made once, then its rounds on the
/// device, many a launch (`run_rounds`: a gate between two, the heads' maps for the probes of them), until a round
/// makes none. Where a rule has no class on the device, the component is the CPU's (`Err`, before any launch). Each
/// head's rows go to `fresh` as they lie, each with its round where the head keeps levels. Rows per rule, seeds then
/// deltas, and that it reached the fixpoint.
fn fixpoint_classes(seeds: &[(&Plan, &JoinRule, usize)], deltas: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<Result<(Vector<u64>, bool), &'static str>, String> {
    use rerail_join_classes::device::{HeadRun, RuleRun, run_rounds};
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device class rounds".into());
    let count = |what: &'static str, n: u64| crate::code_rule_dsl::logic::lanes::prof::count("join classes (decision 0724)", what, n);
    let parts: Vec<Part> = heads.iter().map(|&h| Part::for_writes_with_room(store.rels[h].k, 1, HEAD_ROOM).map_err(|e| format!("a recursive head's relation: {e}"))).collect::<Result<_, _>>()?;
    let blocks: Vec<crate::code_rule_dsl::facts::rows::InBlock> = parts.iter().map(|p| p.in_block(0)).collect();
    let comp = Comp { heads, blocks: &blocks, maps: std::cell::RefCell::new(Vec::new()) };
    // Each live rule's class (seeds, then deltas: `at` its place among them), its head's place.
    let mut cs = Vec::new();
    for (at, seed, rules) in [(0, true, seeds), (seeds.len(), false, deltas)] {
        for k in live(rules) {
            let (_, j, h) = rules[k];
            let i = heads.iter().position(|&x| x == h).ok_or("a rule's head outside its component")?;
            match super::device_class(j, &[], &comp, &names.atoms) {
                Ok(mut c) => {
                    c.parts.last_mut().expect("an emit's record").rel = blocks[i].at as u64;
                    cs.push((at + k, seed, c, i));
                }
                Err(why) => {
                    count(why, 1);
                    return Ok(Err(why));
                }
            }
        }
    }
    // Made texts in its heads (a rule's emit makes one): each launch's arena kept across its rounds, and its heads'
    // columns of symbols named once it is done (`run_rounds`'s `name`), so the next launch starts from symbols. A made
    // text's value is its atom where one is, else one value a content (`cp_head_texts`): equal texts are equal values
    // across rounds. Its heads' rows neither sorted on the device nor keyed packed: values named after are neither's.
    let texts = cs.iter().any(|c| !c.2.made.is_empty());
    let text_cols: Vec<Vec<usize>> = heads.iter().map(|&h| if texts { store.rels[h].symbol_cols() } else { Vec::new() }).collect();
    // Each head's fold where it is a lattice (decision 0124): min's and max's values compared as numbers, so none a
    // made text (its arena value is no symbol's order); shortlex_min's compared as texts, flat's as values (a made
    // text's one value a content).
    let lats: Vec<Option<rerail_join_classes::device::Lattice>> = heads.iter().map(|&h| store.rels[h].device_lattice().and_then(Result::ok).map(|(code, top, after)| rerail_join_classes::device::Lattice { code, top, after })).collect();
    if texts && heads.iter().zip(&lats).zip(&text_cols).any(|((&h, l), cols)| l.is_some_and(|l| l.code < 2) && cols.contains(&(store.rels[h].k - 1))) {
        let why = "a recursive min or max lattice of made texts";
        count(why, 1);
        return Ok(Err(why));
    }
    // Each head's dedup chosen from its rules' facts (decision 0747, `rerail_join_classes::dedup`), its key packed where
    // its codec holds it: no bitmap (its bits would outlive a round a launch stops, `run_rounds`).
    let all: Vec<(&Plan, &JoinRule, usize)> = seeds.iter().chain(deltas).copied().collect();
    let bounds = head_bounds(&all, store);
    let chosen: Vec<(DedupChoice, Option<HeadKey>)> = heads.iter().map(|&h| {
        let rel = &store.rels[h];
        let order = rel.first_order();
        let whole = order.len() == rel.k && (0..rel.k).all(|c| order.contains(&c));
        let key = (whole && !rel.folds() && !texts).then(|| bounds.get(&h).and_then(|b| HeadKey::of(order, b))).flatten();
        let into: Vec<&JoinRule> = all.iter().filter(|r| r.2 == h).map(|r| r.1).collect();
        let facts = DedupFacts {
            at_most_one: super::one_row_of_constants(into.iter().copied()),
            proven: into.len() == 1 && super::makes_distinct_rows(into[0], store),
            key_bits: key.as_ref().map(|k| k.bits),
            ..DedupFacts::default()
        };
        let chosen = choose(&facts);
        crate::code_rule_dsl::logic::profile::decision("class set dedup", || format!("{}: {facts:?}", chosen.name()));
        // The head's one choice, its rules' (`take_chosen`).
        #[cfg(feature = "test-hooks")]
        CHOSEN.with_borrow_mut(|c| c.push((h, format!("{}: {facts:?}", chosen.name()))));
        (chosen, key)
    }).collect();
    for (_, _, c, i) in &mut cs {
        let emit = c.parts.last_mut().expect("an emit's record");
        let (choice, key) = &chosen[*i];
        *emit = emit.deduped(choice.method);
        if let Some(keyed) = key.as_ref().and_then(|key| emit.keyed(choice.codec, &key.parts)) {
            *emit = keyed;
        }
    }
    // The indexes its probes of inputs read that are not built: built in its first launch, before its rules.
    let mut indexes = ClassIndexes::default();
    let builds = indexes.of_classes(cs.iter_mut().map(|(_, _, c, _)| c))?;
    let atoms = class_atoms(cs.iter().any(|c| c.2.texts), names)?;
    let automata = cs.iter().any(|c| c.2.automata).then(crate::code_rule_dsl::text::automata::automata);
    let kept = names.atoms.kept();
    let views = cs.iter().map(|(_, _, c, _)| view_binds(c)).collect::<Result<Vec<_>, String>>()?;
    let runs = |seed: bool| cs.iter().zip(&builds).zip(&views).filter(|((c, _), _)| c.1 == seed).map(|(((_, _, c, i), builds), views)| RuleRun { chain: &c.chain, parts: &c.parts, blocks: c.blocks.iter().map(|b| &*b.facts.block).collect(), fars: c.fars.iter().map(|f| f.as_ref().map(|(f, at)| (&*f.block, *at as u32))).collect(), head: *i, guess: 0, atoms: atoms.as_ref().filter(|_| c.texts), automata: automata.as_ref().filter(|_| c.automata).map(|a| a.block()), kept: (c.automata || c.kept).then(|| (kept.block(), kept.at())), indexes: builds, screens: c.screens.iter().map(|k| &*k.in_block().facts().block).collect(), views: views.as_ref() }).collect::<Vec<_>>();
    let (sr, dr) = (runs(true), runs(false));
    // Each head's rows as measured before its run (decision 0747 step 5, `set_rows_before`): its room made at once.
    // Each round's rows sorted into its first order on the device where it is a set's of every column's order (no
    // made texts: a recursive head of them is the CPU's).
    let orders: Vec<Option<Vec<u32>>> = heads.iter().map(|&h| {
        let rel = &store.rels[h];
        let order = rel.first_order();
        let whole = order.len() == rel.k && (0..rel.k).all(|c| order.contains(&c));
        (whole && !rel.folds() && !texts && head_sorted()).then(|| order.iter().map(|&c| c as u32).collect())
    }).collect();
    let hruns: Vec<HeadRun<'_>> = blocks.iter().zip(heads).zip(&orders).zip(&lats).map(|(((b, &h), o), &lat)| HeadRun { block: &b.facts.block, rel: b.relation(), held: None, rows: set_rows_before(&store.rels[h]), sort: o.as_deref(), lat }).collect();
    let maps = comp.maps.borrow().clone();
    // A narrow seed round hands the component back to the CPU (decision 0657), where its heads keep no levels: its
    // first launch the seed round alone, its work the rows its parts made; the CPU's waves go on from its rows.
    let narrow = if heads.iter().all(|&h| !store.rels[h].keeps_levels()) { narrow_work() } else { 0 };
    let mut go_on = |r: &rerail_join_classes::device::RoundsRan| narrow == 0 || r.rounds != 1 || r.counts.iter().flatten().map(|&c| u64::from(c)).sum::<u64>() >= u64::from(narrow);
    // A launch's made texts in its heads' rows so far, named where they lie.
    let store_atoms = &names.atoms;
    let mut name = |a: &rerail_join_classes::device::Arena, rows: &[u32]| -> Result<u64, String> {
        let mut named = 0;
        for ((b, cols), &n) in blocks.iter().zip(&text_cols).zip(rows) {
            if cols.is_empty() || n == 0 {
                continue;
            }
            let r = &b.relation().rows;
            // SAFETY: the launch is done; this thread alone writes the head's rows `0..n`, claimed and written by it.
            named += named_where(n as usize, cols, |x, c| r.get(x, c), |x, c, v| unsafe { rerail_blocks::rows::RowsW::put(r, x, c, v) }, |v| v < 0, |v| a.text(v), store_atoms).map_err(|e| format!("a recursive head's texts: {e}"))?;
        }
        Ok(named as u64)
    };
    let ran = run_rounds(&sr, &dr, &hruns, &maps, if narrow > 0 { 1 } else { 0 }, &mut go_on, texts.then_some(&mut name as &mut dyn FnMut(&rerail_join_classes::device::Arena, &[u32]) -> Result<u64, String>))?;
    if cs.iter().any(|(_, _, c, _)| view_misread(c)) {
        return Err("a 16z block found no room in its batch's cache".into());
    }
    drop((sr, dr, hruns));
    let (class_indexes, class_indexes_found) = (indexes.built(), indexes.found);
    let sort_hits = indexes.hits;
    if ran.over {
        return Err("a sum past 64 bits in a join class".into());
    }
    let mut made = rerail_blocks::vector![0u64; seeds.len() + deltas.len()];
    let order = cs.iter().filter(|c| c.1).chain(cs.iter().filter(|c| !c.1));
    for ((k, _, c, _), (counts, passed)) in order.zip(ran.counts.iter().zip(&ran.passed)) {
        made[*k] = u64::from(*counts.last().unwrap_or(&0));
        // Its counts per step, summed over the rounds, as one run's (`counted`'s).
        let (plan, j) = if *k < seeds.len() { (seeds[*k].0, seeds[*k].1) } else { (deltas[*k - seeds.len()].0, deltas[*k - seeds.len()].1) };
        class_counted(plan.key, j, c, counts, passed);
    }
    let mut rep = Report { rules: (seeds.len() + deltas.len()) as u32, class_indexes, class_indexes_found, sort_hits, ..Report::default() };
    {
        // Its heads' dedup statistics, its rules in the rounds' order (seeds, then deltas).
        let ordered: Vec<&(usize, bool, super::DeviceClass, usize)> = cs.iter().filter(|c| c.1).chain(cs.iter().filter(|c| !c.1)).collect();
        let of: Vec<usize> = ordered.iter().map(|c| c.3).collect();
        let emits: Vec<&rerail_join_classes::device::ClassPart> = ordered.iter().map(|c| c.2.parts.last().expect("an emit")).collect();
        rep.dedups.extend(class_dedup_stats(heads, &of, &emits, &ran.dedup, ran.rounds));
    }
    // Its launches: those of its rounds, and those run again from a round that stopped at a room (retries for
    // capacity, `reruns`); each a dispatch.
    rep.programs += ran.launches - ran.regrown;
    rep.reruns += ran.regrown;
    rep.dispatches += ran.launches;
    rep.gpu_seconds += ran.seconds;
    rep.wait_wall += ran.wait;
    rep.made += ran.named;
    rep.rounds = ran.rounds;
    rep.classes = cs.len() as u32;
    rep.kind_walks += kind_walks(cs.iter().map(|c| &c.2));
    rep.handed = !ran.done;
    rep.maps_grown = ran.grown;
    rep.rows = ran.rows.iter().map(|&m| u64::from(m)).sum();
    // Every row distinct as made, and written where it lies, in its head's block.
    (rep.distinct, rep.placed) = (rep.rows, rep.rows);
    count("class rounds", u64::from(ran.rounds));
    count("class round launches", u64::from(ran.launches));
    drop(cs);
    drop(blocks);
    let mut rep_sorted = 0u32;
    for (((&h, part), (&m, starts)), (sorted, order)) in heads.iter().zip(parts).zip(ran.rows.iter().zip(&ran.starts)).zip(ran.sorted.iter().copied().zip(&orders)) {
        // The rows the rounds claimed, the part's own (`written` takes them from none).
        part.in_block(0).relation().rows.len.store(0, std::sync::atomic::Ordering::Release);
        // SAFETY: the launches are done, and wrote every value of their `m` rows, within the rows reserved.
        unsafe { part.written(m) };
        // Its rows, for a later chunk's room of it (`joins::set_rows`, decision 0747 step 5: `set_rows_before`).
        crate::code_rule_dsl::logic::plan::joins::note_set_rows(set_rows_key(&store.rels[h]), f64::from(m));
        // Each row's round, the seeds' the first (the CPU's waves' levels, seeds 1).
        let rounds = store.rels[h].keeps_levels().then(|| (0..m).map(|x| starts.partition_point(|&s| s <= x) as u32).collect());
        if sorted {
            // Each round's rows sorted on the device: runs in its first order, taken as they lie.
            let ends = starts.iter().copied().skip(1).chain([m]);
            let runs: Vec<u32> = starts.iter().zip(ends).map(|(&s, e)| e.saturating_sub(s)).filter(|&n| n > 0).collect();
            count("heads sorted on the device", 1);
            rep_sorted += 1;
            #[cfg(feature = "test-hooks")]
            for (&s, e) in starts.iter().zip(starts.iter().copied().skip(1).chain([m])) {
                runs_in_order(&part, s, e, order.as_deref().ok_or("a head sorted with no order")?)?;
            }
            #[cfg(not(feature = "test-hooks"))]
            let _ = order;
            fresh[h].place_in_runs(super::Placed::Part(part), rounds, runs);
        } else {
            fresh[h].place(super::Placed::Part(part), rounds);
        }
    }
    count("component rows written", rep.rows);
    rep.sorted_heads = rep_sorted;
    LAST.with_borrow_mut(|l| *l = Some(rep));
    Ok(Ok((made, ran.done)))
}

/// A lattice head of a device fixpoint (decision 0384 step 5): its fold; its relation, made at its first round, with
/// room in its block to grow there; its rows held (`had`); its key map, in its block.
struct LatHead { code: mj::LatCode, part: Option<Part>, had: usize, map: Option<super::keys::KeyMap> }

/// A lattice head's block's room past its first round's rows: address space, memory only as its rows and key map are
/// written. A head past it refuses its stratum.
const LAT_ROOM: usize = 256 << 20;

/// The room a recursive set head's relation has in its block to grow, round after round (`SetHead`): address space,
/// memory only as its rows and indexes are written.
const HEAD_ROOM: usize = LAT_ROOM;

/// A recursive component's set head on the device: its one relation, in a block of the run's life, its rows so far
/// claimed and each round's new rows written past them (never moved; its indexes forgotten as it grows, so a round's
/// probes build them of its rows then). The store takes it as it lies (`Fresh::place`).
///
/// Its map (`map`, decision 0567): its rows by key, as a lattice head's key map is laid out, in its block. Each program
/// places its rows in it first (`mj::Batch::set_map`), at twice its rows and twice what a round adds (`LiveHead::room`),
/// within twice its bound; a round's new rows are its union made distinct less the rows the
/// map holds, each placed in it as the row it becomes (`mj::Batch::dedup_less`), so a round's work is its own rows',
/// not the head's. The dedup places them before the head gate, so its map does not grow within a program: a gate's
/// check stops a round whose rows pass half its places, and the next program's map is made for its rows.
///
/// Its held bitmap instead (`bits`, t58 increment A), where its rows' sort key (`set_key`) leaves few enough index bits:
/// a bit for every row its bounds allow, set from its rows at each program's start (`mj::Batch::set_bits`). A round's
/// new rows are then its union sorted, each kept where it differs from the one before and its bit is clear, and its
/// bit set (`mj::Batch::dedup_sorted`): no map, and the rows in the head's first order.
#[derive(Default)]
struct SetHead {
    part: Option<Part>,
    map: Option<super::keys::KeyMap>,
    bits: Option<(Vector<u32>, u32)>,
    /// Its dedup's statistics (decision 0747, `mj::Words::stats`): its rounds' counts, kept across its programs, its
    /// batch's registers and filter, and its held rows' filter. Made with its map or bitmap, again as its map grows.
    stats: Option<mj::Words>,
    /// Its map's codec (decision 0747, step 3; `mj::SET_*`), and a packed one's key and its bits (`set_pack_key`):
    /// chosen with its map each program, from its bounds then (`mj::set_codec` of its bits, as `choose`'s).
    codec: u32,
    key: Option<mj::SortKey>,
    key_bits: Option<u32>,
}

/// The held rows a set head may have (its bound, its map's) from which its dedup statistics sample their keys
/// (`mj::Words::stats`): its sample's then 4096 or more, its registers' and its filter's error a few percent.
const SAMPLE_ROWS: usize = 1 << 16;

/// The sample of a set head's dedup statistics (`mj::Words::stats`) for a head of `rows` held rows at most: 1 in 16
/// from `SAMPLE_ROWS`, else every key; a test build's `RERAIL_STATS_SAMPLE` its own.
fn stats_sample(rows: usize) -> u32 {
    #[cfg(feature = "test-hooks")]
    if let Some(s) = std::env::var("RERAIL_STATS_SAMPLE").ok().and_then(|v| v.parse().ok()) {
        return s;
    }
    if rows >= SAMPLE_ROWS { 4 } else { 0 }
}

/// Whether a test build keeps no hash-pass estimates (`RERAIL_STATS_OFF`): its rounds' counts alone (a toggle to tell them apart).
fn stats_off() -> bool {
    cfg!(feature = "test-hooks") && std::env::var_os("RERAIL_STATS_OFF").is_some()
}

/// A key map where it lies, for the device to bind.
fn map_at(m: &super::keys::KeyMap) -> mj::LatMap<'_> {
    mj::LatMap { home: m.facts().expect("a map in a block"), at: m.words().offset(), places: m.places(), bytes: 4 * m.words().len(), grows: None, stats: None, codec: mj::SET_IDFP, key: None, method: mj::SetMethod::Claim, filtered: false }
}

/// A set head's map where it lies, with its statistics.
fn set_map_at(s: &SetHead) -> mj::LatMap<'_> {
    mj::LatMap { stats: s.stats.as_ref(), codec: s.codec, key: s.key.as_ref(), ..map_at(s.map.as_ref().expect("its map")) }
}

/// A held bitmap where it lies, for the device to bind.
fn bits_at((words, bits): &(Vector<u32>, u32)) -> mj::HeldBits<'_> {
    mj::HeldBits { home: words.facts().expect("a bitmap in a block"), at: words.offset(), bits: *bits, stats: None }
}

/// A recursive set head's rows' sort key, over its columns (t58 increment A): its first order under `bounds` (its
/// rules' fixed point, `head_bounds`), where its index bits fit a held bitmap (`mj::HELD_BITS_MAX`).
/// A set head's map's packing key and its bits (decision 0747, step 3): its bounds' `HeadKey` where every column of its
/// is a part and its index fits 63 bits, its rows then packed in its map's places (`mj::set_codec`: 31 bits a
/// `SET_P32`'s, 63 a `SET_P64`'s); else none, a row id and fingerprint a place (`SET_IDFP`).
fn set_pack_key(rel: &super::Rel, bounds: Option<&Vec<[i64; 2]>>) -> (Option<u32>, Option<mj::SortKey>) {
    let key = (|| {
        if rel.folds() || rel.k == 0 || rel.k > 8 {
            return None;
        }
        let order = rel.first_order();
        let hk = HeadKey::of(order, bounds?)?;
        let key = mj::SortKey { parts: hk.parts.iter().map(|&(c, lo, w)| (c as u32, w, lo)).collect(), bits: hk.bits, presorted: false };
        (order.len() == rel.k && key.index_bits() <= 63 && key.parts.iter().all(|&(_, w, _)| w < 64)).then_some(key)
    })();
    (key.as_ref().map(mj::SortKey::index_bits), key)
}

// A set head's dedup is chosen from its facts by the one definition every engine reads (decision 0747, steps 5 and 6):
// `rerail_join_classes::dedup`. The CPU join program's choices (parts by hash, a sorted run, a key of its head's) went
// with that program (decision 0724): the classes' distinct phase, on the CPU and the device, takes these choices.
use rerail_join_classes::dedup::{DedupChoice, DedupFacts, DedupMethod, choose};

/// A set head's dedup's method as its map reads it (`mj::LatMap::method`).
fn set_method(c: &DedupChoice) -> mj::SetMethod {
    match c.method {
        DedupMethod::One => mj::SetMethod::One,
        DedupMethod::Proven => mj::SetMethod::Proven,
        DedupMethod::Whole | DedupMethod::BitmapSort => mj::SetMethod::Claim,
    }
}

/// The rows an earlier chunk's component of a set head ended with (`joins::set_rows`), none where none did.
fn set_rows_before(rel: &super::Rel) -> usize {
    crate::code_rule_dsl::logic::plan::joins::set_rows(set_rows_key(rel)).map_or(0, |r| r.max(0.0) as usize)
}

/// A set head's key in the run's memo of its rows (`joins::set_rows_key`).
fn set_rows_key(rel: &super::Rel) -> u64 {
    crate::code_rule_dsl::logic::plan::joins::set_rows_key(rel.table())
}

// A head's facts (`one_row_of_constants`, `makes_distinct_rows`) are setfix's, the CPU's and the device's one
// definition (decision 0747 step 5).

fn set_key(rel: &super::Rel, bounds: Option<&Vec<[i64; 2]>>) -> Option<mj::SortKey> {
    if rel.folds() || rel.k == 0 || rel.k > 8 {
        return None;
    }
    let order = rel.first_order();
    let hk = HeadKey::of(order, bounds?)?;
    let key = mj::SortKey { parts: hk.parts.iter().map(|&(c, lo, w)| (c as u32, w, lo)).collect(), bits: hk.bits, presorted: false };
    (order.len() == rel.k && key.index_bits() <= mj::HELD_BITS_MAX).then_some(key)
}

fn fixpoint_here(seeds: &[(&Plan, &JoinRule, usize)], deltas: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<(Vector<u64>, bool), String> {
    let _in = in_device();
    let _span = crate::code_rule_dsl::logic::profile::span(|| "device fixpoint".into());
    let c0 = thread_cpu();
    let mut rep = Report { rules: (seeds.len() + deltas.len()) as u32, stages: seeds.iter().chain(deltas).map(|r| r.0.stages.len() as u32).sum(), ..Report::default() };
    // A made text crosses rounds only as a `shortlex_min` relation's value (decision 0307): its fold compares texts,
    // so one text made in two rounds (two arena values) is one value to it. Anywhere else its rounds would join or
    // make distinct texts by their arena values.
    let text_head = |h: usize| matches!(store.rels[h].device_lattice(), Some(Ok((3, ..))));
    // A set head's columns its rules make texts into (decision 0659): every round's in one arena, each text one value
    // a content there (`mj::Arena::canonical`), so its dedup, its indexes and its readers compare texts as words.
    let mut set_texts: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(plan, _, h) in seeds.iter().chain(deltas) {
        if store.rels[h].device_lattice().is_none() {
            for c in plan.made_columns() {
                let cols = set_texts.entry(h).or_default();
                if !cols.contains(&c) {
                    cols.push(c);
                }
            }
        }
    }
    let text_cols = |h: usize| -> Vec<usize> { if text_head(h) { vec![store.rels[h].k - 1] } else { set_texts.get(&h).cloned().unwrap_or_default() } };
    for &(plan, _, h) in seeds.iter().chain(deltas) {
        let cols = text_cols(h);
        let makes = plan.stages.iter().any(|s| arena_texts(&s.desc)) || plan.arena.iter().any(|&a| a);
        if makes && store.rels[h].device_lattice().is_some() && !(text_head(h) && plan.arena.iter().enumerate().all(|(c, &a)| !a || cols.contains(&c))) {
            return Err("a made text in a recursive component's lattice outside a shortlex_min value (its rounds would fold texts by their arena values)".into());
        }
        // Each rule puts a made text or a named one in each such column: a name its rule bound would be another value
        // of the same text.
        if let Some(&c) = cols.iter().find(|&&c| !plan.arena.get(c).copied().unwrap_or(false) && plan.head.get(c).copied().flatten().is_none()) {
            return Err(format!("a column of made texts (column {c}) its rule neither makes nor names (decisions 0307, 0659)"));
        }
    }
    // The component's text arena, every round's (decision 0307), and the texts its rules name as constants there; its
    // texts one value a content where a set head keeps them (decision 0659).
    let shared: Option<Rc<mj::Arena>> = if !set_texts.is_empty() {
        Some(Rc::new(mj::Arena::canonical(arena_max()).map_err(|e| format!("{e:?}: the component's text arena"))?))
    } else if heads.iter().any(|&h| text_head(h)) {
        Some(Rc::new(mj::Arena::new(arena_max()).map_err(|e| format!("{e:?}: the component's text arena"))?))
    } else {
        None
    };
    let mut named: HashMap<i64, i64> = HashMap::new();
    if let Some(a) = &shared {
        for &(plan, _, h) in seeds.iter().chain(deltas) {
            for c in text_cols(h) {
                if let Some(Some(v)) = plan.head.get(c).copied() && !named.contains_key(&v) {
                    let text = u32::try_from(v).ok().and_then(|atom| names.atoms().with_str(atom, |t| t.as_bytes().to_vec())).ok_or("a made text's constant that is no symbol")?;
                    named.insert(v, a.put(&text).ok_or("the component's text arena too small for its constants")?);
                }
            }
        }
    }
    for &h in heads {
        let rel = &store.rels[h];
        if rel.n > 0 {
            return Err("a recursive component whose relations have rows before its run".into());
        }
        if rel.k > mj::MAX_KEYS {
            return Err(format!("a recursive relation of {} columns (the device's keys hold {})", rel.k, mj::MAX_KEYS));
        }
    }
    let mut own = Own { keys: Own::keyed(seeds.iter().chain(deltas).map(|r| r.0)), ..Own::default() };
    // A lattice head folds each round by key on the device (decision 0124), into its one relation through its key map
    // in its block (decision 0384 step 5).
    let mut lattices: HashMap<usize, LatHead> = HashMap::new();
    // A set head's one relation, grown round after round in its block (`SetHead`).
    let mut sets: HashMap<usize, SetHead> = HashMap::new();
    // Each head's bounds over every rule of the component (a recursive head's from its own, to a fixed point): its
    // rows' sort keys' (t58 increment A).
    let bounds = head_bounds(&seeds.iter().chain(deltas).copied().collect::<Vec<_>>(), store);
    for &h in heads {
        if let Some(lat) = store.rels[h].device_lattice() {
            let (code, top, after) = lat?;
            lattices.insert(h, LatHead { code: mj::LatCode { code, top, after }, part: None, had: 0, map: None });
        }
    }
    // A head that keeps levels (decision 0311): each row's round, its level. A set head's rows are appended a round
    // at a time, so its rounds are kept here by row; a lattice head's are a column of its total (`lat_merge`'s).
    let leveled = |h: usize| store.rels[h].keeps_levels();
    let mut set_levels: HashMap<usize, Vector<u32>> = HashMap::new();
    let mut set_runs: HashMap<usize, Vec<u32>> = HashMap::new();
    let mut made = rerail_blocks::vector![0u64; seeds.len() + deltas.len()];
    // Every round on the device, the seed round's first: a program of them (`device_rounds`, decision 0603), whose
    // rounds go on across its launches.
    let mut rounds = 0;
    // A round's work under which the component goes back to the CPU (decision 0657): one whose heads are sets that
    // keep no levels, whose rows the CPU's waves take as they lie and go on from.
    let narrow = if heads.iter().all(|&h| !lattices.contains_key(&h) && !leveled(h)) { narrow_work() } else { 0 };
    {
        let mut lp = Looped { own: &mut own, rep: &mut rep, lattices: &mut lattices, sets: &mut sets, set_levels: &mut set_levels, set_runs: &mut set_runs, made: &mut made, rounds: &mut rounds, narrow, bounds: &bounds };
        device_rounds(seeds, deltas, heads, store, names, &named, shared.as_ref(), &mut lp)?;
    }
    // A set head's relation as it lies (decision 0325 step 4): every row new (its relation had none before the run),
    // grown in its block round after round, each row with its round where the head keeps levels. Nothing copied.
    drop(own);
    // What the rounds kept beside the heads' rows (a set head's dedup map and bitmap), done with: released beside the
    // component, not on its thread (`device_rounds`' deltas).
    let mut beside: Vec<(Option<super::keys::KeyMap>, Option<(Vector<u32>, u32)>)> = Vec::new();
    for &h in heads {
        let Some(SetHead { part: Some(part), map, bits, stats, codec, .. }) = sets.remove(&h) else { continue };
        beside.push((map, bits));
        if let Some(st) = stats {
            rep.dedups.push(dedup_stats(h, codec, &st));
        }
        let n = part.len() as usize;
        // Its rows, for a later chunk's map of it (`joins::set_rows`).
        crate::code_rule_dsl::logic::plan::joins::note_set_rows(set_rows_key(&store.rels[h]), n as f64);
        if n == 0 {
            continue;
        }
        // Its columns of made texts stored as their symbols, where the values lie (decision 0659): each text one
        // value, so each row stays distinct.
        if let (Some(a), Some(cols)) = (shared.as_ref(), set_texts.get(&h)) {
            intern_texts(a, &part, n, cols, names)?;
        }
        // Its last round's indexes are of every row, in its block: the store's readers find them (decision 0325).
        let rounds = set_levels.get(&h).filter(|_| leveled(h)).map(|r| (0..n).map(|x| r.get(x).copied().unwrap_or(0)).collect());
        // Each round's rows a run in the head's first order where its dedup sorted them (`set_key`).
        match set_runs.remove(&h).filter(|r| r.iter().map(|&x| x as usize).sum::<usize>() == n) {
            Some(runs) => fresh[h].place_in_runs(super::Placed::Part(part), rounds, runs),
            None => fresh[h].place(super::Placed::Part(part), rounds),
        }
        rep.distinct += n as u64;
        rep.placed += n as u64;
    }
    // A lattice head's relation as it lies (decision 0384 step 5): one live row a key, folded in place round after
    // round, taken by the store with its key map. Nothing read back.
    let d0 = thread_cpu();
    for &h in heads {
        let Some(LatHead { part: Some(part), had, map: Some(map), .. }) = lattices.remove(&h) else { continue };
        if had == 0 {
            continue;
        }
        let k = store.rels[h].k;
        // A shortlex_min value is an arena text (decision 0307): stored as its symbol, put where the value lies.
        if let Some(a) = shared.as_ref().filter(|_| text_head(h)) {
            intern_texts(a, &part, had, &[k - 1], names)?;
        }
        // Each row's round where the head keeps levels: its key's slot's.
        let rounds = leveled(h).then(|| {
            let mut r = rerail_blocks::vector![0u32; had];
            for (row, _, round) in map.each() {
                r[row as usize] = round;
            }
            r
        });
        fresh[h].place_folded(super::Placed::Part(part), rounds, map);
        rep.distinct += had as u64;
        rep.placed += had as u64;
    }
    beside.extend(sets.drain().map(|(_, s)| (s.map, s.bits)));
    release_beside(beside);
    rep.decode_cpu += thread_cpu() - d0;
    rep.rounds = rounds as u32;
    rep.encode_cpu = (thread_cpu() - c0 - rep.wait_cpu - rep.decode_cpu).max(0.0);
    one_launch(&rep);
    let fixed = !rep.handed;
    if rep.handed {
        crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "recursive components handed back to the CPU (decision 0657)", 1);
    }
    LAST.with_borrow_mut(|l| *l = Some(rep));
    Ok((made, fixed))
}

/// `intern_texts` of a join class's head (decision 0724): the made texts of its columns `cols` in its first `n` rows,
/// in its launch's arena (`StratumRan::arena`), named, each its symbol where its value lies: how many texts it named.
fn name_class_texts(a: &rerail_join_classes::device::Arena, part: &Part, n: usize, cols: &[usize], atoms: &crate::content_store::atoms::Atoms) -> Result<usize, String> {
    named_in_place(part, n, cols, |v| v < 0, |v| a.text(v), atoms).map_err(|e| format!("a join class's head's texts: {e}"))
}

/// Columns `cols` of `part`'s first `n` rows, arena texts of `a`, stored as their symbols where they lie: the
/// distinct texts interned at once. A value that is no arena text (a symbol, a lattice's top) stays as it is.
fn intern_texts(a: &mj::Arena, part: &Part, n: usize, cols: &[usize], names: &Interner) -> Result<(), String> {
    named_in_place(part, n, cols, |v| v & mj::ARENA_TEXT != 0 && v != -1, |v| a.text(v), names.atoms()).map(|_| ()).map_err(|e| format!("the component's texts: {e}"))
}

/// Columns `cols` of `part`'s first `n` rows: each value that is a made text (`is_text`; its bytes `text`) stored as
/// its symbol where it lies, the distinct texts interned at once, each once in the order the rows lie (the host never
/// sorts). How many texts it named.
fn named_in_place<'a>(part: &Part, n: usize, cols: &[usize], is_text: impl Fn(i64) -> bool, text: impl Fn(i64) -> Option<&'a [u8]>, atoms: &crate::content_store::atoms::Atoms) -> Result<usize, String> {
    // SAFETY: the caller's (`named_in_place`'s callers hold the part's rows alone).
    named_where(n, cols, |x, c| part.get(x, c), |x, c, v| unsafe { part.put(x, c, v) }, is_text, text, atoms)
}

/// `named_in_place` over rows read and written by `get` and `put`: a relation's where it lies (a recursive head's
/// between its launches, `fixpoint_classes`).
fn named_where<'a>(n: usize, cols: &[usize], get: impl Fn(u32, usize) -> i64, put: impl Fn(u32, usize, i64), is_text: impl Fn(i64) -> bool, text: impl Fn(i64) -> Option<&'a [u8]>, atoms: &crate::content_store::atoms::Atoms) -> Result<usize, String> {
    // The columns' distinct texts, interned at once.
    let mut values: Vector<i64> = Vector::new();
    let mut symbols: rustc_hash::FxHashMap<i64, i64> = rustc_hash::FxHashMap::default();
    for &c in cols {
        for x in 0..n as u32 {
            let v = get(x, c);
            if is_text(v) && let std::collections::hash_map::Entry::Vacant(e) = symbols.entry(v) {
                e.insert(-1);
                values.push(v);
            }
        }
    }
    let strs = values.iter().map(|&v| {
        let b = text(v).ok_or("a made text past the arena")?;
        std::str::from_utf8(b).map_err(|_| "an arena text that is not UTF-8".to_owned())
    }).collect::<Result<Vec<&str>, String>>()?;
    let ids = atoms.intern_all(&strs).map_err(|e| format!("their symbols: {e}"))?;
    symbols.extend(values.into_iter().zip(ids).map(|(v, id)| (v, i64::from(id))));
    for &c in cols {
        for x in 0..n as u32 {
            if let Some(&id) = symbols.get(&get(x, c)) {
                put(x, c, id);
            }
        }
    }
    Ok(symbols.len())
}

/// The rows a round's stages make under which the CPU does the round's work in less time than a device round costs
/// (decision 0657, `placement::narrow_round_work`). `RERAIL_DEVICE_NARROW` sets it (0: never hand back), for a test or
/// a measure. The library's tests run the device's rounds on small inputs to test them, so there it is none unless a
/// test sets it.
fn narrow_work() -> u32 {
    let default = if cfg!(test) { 0 } else { crate::code_rule_dsl::logic::plan::placement::narrow_round_work() as u32 };
    crate::code_rule_dsl::logic::profile::var("RERAIL_DEVICE_NARROW").ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// The address space a recursive head's delta reserves in its block (`Part::for_writes_with_room`): room for its rows
/// and their indexes to grow in place, never moved.
const DELTA_ROOM: usize = LAT_ROOM;

/// Programs of rounds a component encodes at most: one more each time a gate stops a round past its tables' or its
/// heads' room, each with room past what that round needed.
const PROGRAMS_MAX: usize = 64;

/// What `fixpoint_here` keeps across a component's rounds, for its rounds on the device (`device_rounds`).
struct Looped<'a> {
    own: &'a mut Own,
    rep: &'a mut Report,
    lattices: &'a mut HashMap<usize, LatHead>,
    sets: &'a mut HashMap<usize, SetHead>,
    set_levels: &'a mut HashMap<usize, Vector<u32>>,
    /// A sorted set head's rows' runs (`set_key`): each round's new rows, a run in its first order.
    set_runs: &'a mut HashMap<usize, Vec<u32>>,
    made: &'a mut [u64],
    rounds: &'a mut usize,
    /// A round's work under which it hands the component back (`narrow_work`; 0: never).
    narrow: u32,
    /// Each head's bounds (`head_bounds`, over the component's rules): its rows' sort keys'.
    bounds: &'a HashMap<usize, Vec<[i64; 2]>>,
}

/// A head in a program of rounds (decision 0603 step 3): its relation and its two deltas, each grown in place in its
/// block. A round reads one delta (its side) and writes the other. `bound`: its relation's rows at most within the
/// program (a gate stops a round that could pass it); `room`: what a round adds, as guessed (twice what a stopped
/// one saw); `slack`: each delta's room, its relation's room past its rows when the program starts, within its bound:
/// a round's new rows (a lattice head's changed ones too) are at most those, so only the bound stops a round.
/// `mapped`: its rows' room as reserved, within its bound: where a mapped page is real memory (`mj::rooms_mapped`), a
/// set head's rows, its deltas' and its live indexes' are mapped as its rounds reach them, its gate's room growing
/// them between launches (`Batch::gate_rooms`); else its bound. `len`: its rows when the program started.
struct LiveHead {
    total: Part,
    deltas: [Part; 2],
    bound: usize,
    room: usize,
    slack: usize,
    mapped: usize,
    len: usize,
    /// Its rows mapped as its program's gates' rooms grew them (`room_growth`): one for all its rounds' gates.
    mapped_now: Rc<std::cell::Cell<usize>>,
    /// A lattice head's key map as its rooms grew it: its offset in its block and its places now, its keys held when
    /// the program began, and the maps grown (the last its map once the program is done).
    lat_map: Option<LatGrowing>,
    /// A set head's map (`SetHead::map`) as its own room grew it (`map_growth`), as `lat_map`.
    set_map: Option<LatGrowing>,
}

/// A lattice head's key map growing with its rows within a program (`room_growth`, `Batch::lattice_tail`).
struct LatGrowing {
    now: Rc<std::cell::Cell<(u64, usize)>>,
    had: usize,
    grown: Rc<std::cell::RefCell<Vec<super::keys::KeyMap>>>,
}

impl LiveHead {
    /// Its deltas' rows mapped: a round's new rows at most within its mapped room.
    fn slack_mapped(&self) -> usize {
        self.mapped - self.len
    }

    /// Its live indexes' buckets: four a row of its rows mapped, or where its whole bound is mapped (a CPU device's,
    /// `mj::rooms_mapped` none) of the rows it held when the program began and its first room; at most its bound's
    /// keys and `LIVE_BUCKETS`, at least its rows'. Each round's build of each index writes an offset a bucket
    /// (`ix_offs_range`): a bound's (`LIVE_BUCKETS` wherever it is past them, every head's since its bound is
    /// `REACH_BYTES` of rows at least) was 65536 offsets a round for a head of a few hundred rows. Its rows grow past
    /// them in later rounds, each bucket's more (a reader checks each row's key).
    fn buckets(&self) -> usize {
        let rows = if self.mapped < self.bound { self.mapped } else { (self.len + self.room).min(self.bound) };
        (4 * rows).min(self.bound).min(LIVE_BUCKETS).max(rows).next_power_of_two().max(1)
    }

    /// Its live indexes' rows and buckets where they are not its bound's (`DevRel::mapped`): `rows` the relation's.
    fn indexed(&self, rows: usize) -> Option<(usize, usize)> {
        (self.mapped < self.bound || self.buckets() < self.bound).then(|| (rows, self.buckets()))
    }
}

/// A live relation's index's buckets at most past its first rows mapped (`LiveHead::buckets`): its rows grow into them
/// (a reader checks each row's key), 4 bytes a bucket.
const LIVE_BUCKETS: usize = 1 << 16;

/// A relation's bytes at most whose reach (`reach`) is its program's bound outright (`device_rounds`): a block's
/// room is real memory on Metal once bound, so a reach past this is a bound grown by what the rounds make.
const REACH_BYTES: usize = 64 << 20;

/// The rows each head of a recursive component can reach at most (decision 0603's fewer reruns): the product of its
/// columns' values at most. A column's values are those its rules copy into it: of a slot, a positive atom's column
/// that binds or keys it (the one of fewest values), a `let` of a constant or another slot; a head's own column through
/// the component's rules (a set of the base columns and constants it reaches, so a column copied into itself adds
/// nothing). A base column's values are its relation's rows at most. A head's rows are also at most its rules'
/// bindings, where no rule reads the component's own relations: the product of its positive atoms' rows (a split's
/// rows more: none). None for a head bounded neither way.
///
/// And the bytes a round's tables can reach in the program's arena (`arena`, none where a slot is unbounded so): each
/// rule's stage tables, a stage's rows at most the product of the values of the slots bound by then, its slots' words
/// a row (decision 0603 5c: rows × slots × 8 bytes), and its head's: its union's rows (its bindings') and its
/// distinct and new rows (its head's reach at most). The arena is emptied at each round's end, so a round's claims are all it holds.
/// An input's rows at most, where it holds them (`reach`): none for a view, whose rows are its documents' as they are
/// made (decision 0494: a document, a guest's too, made when first read), so the rows it holds now bound nothing a
/// stratum reaches through it (the data layer's SBC beside cpl, 2026-11-28: a head bound at a view's 10,482 rows
/// placed 10,485, and its program stopped at the bound, two programs).
fn input_rows(rel: &InRel) -> Option<usize> {
    rel.view.is_none().then(|| rel.rows() + rel.ndead)
}

fn reach(rules: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store) -> (HashMap<usize, usize>, Option<usize>) {
    use std::collections::BTreeSet;
    // A base column (its relation, by address or store index, and its column) with its rows, or a constant.
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    enum Of {
        Col(usize, usize, usize),
        Const(i64),
    }
    type Dom = Option<BTreeSet<Of>>;
    fn size(d: &BTreeSet<Of>) -> usize {
        d.iter().map(|o| if let Of::Col(_, _, n) = o { *n } else { 1 }).fold(0usize, usize::saturating_add)
    }
    let mut dom: HashMap<(usize, usize), Dom> = HashMap::new();
    for &h in heads {
        for c in 0..store.rels[h].k {
            dom.insert((h, c), Some(BTreeSet::new()));
        }
    }
    let src_dom = |j: &JoinRule, dom: &HashMap<(usize, usize), Dom>, src: &Src, col: usize| -> Dom {
        match src {
            Src::In(rel, _) => {
                let rel = j.bound(rel);
                Some([Of::Col(Arc::as_ptr(rel) as usize, col, input_rows(rel)?)].into())
            }
            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => match dom.get(&(*r, col)) {
                Some(d) => d.clone(),
                None => Some([Of::Col(usize::MAX - *r, col, store.rels[*r].n)].into()),
            },
        }
    };
    fn slot_dom(j: &JoinRule, s: usize, dom: &HashMap<(usize, usize), Dom>, src_dom: &dyn Fn(&JoinRule, &HashMap<(usize, usize), Dom>, &Src, usize) -> Dom, depth: usize) -> Dom {
        if depth > 8 {
            return None;
        }
        let mut best: Dom = None;
        let mut take = |d: Dom| {
            if let Some(d) = d
                && best.as_ref().is_none_or(|b| size(&d) < size(b))
            {
                best = Some(d);
            }
        };
        for step in &j.steps {
            match step {
                Step::Atom { src, neg: false, keys, binds, .. } => {
                    for &(col, slot) in binds {
                        if slot == s {
                            take(src_dom(j, dom, src, col));
                        }
                    }
                    for (col, k) in keys {
                        if matches!(k, Key::Slot(x) if *x == s) {
                            take(src_dom(j, dom, src, *col));
                        }
                    }
                }
                Step::Let { a, b } if *a == s => take(match b {
                    Key::Const(v) => Some([Of::Const(*v)].into()),
                    Key::Slot(x) => slot_dom(j, *x, dom, src_dom, depth + 1),
                }),
                _ => {}
            }
        }
        best
    }
    // To a fixpoint: a head's columns' sets only grow, within the base columns and constants its rules name.
    for _ in 0..4 * dom.len() + 4 {
        let mut changed = false;
        for &(_, j, h) in rules {
            for (c, t) in j.out.iter().enumerate() {
                let add: Dom = match t {
                    Term::Slot(x) => slot_dom(j, *x, &dom, &src_dom, 0),
                    Term::Const(v) => Some([Of::Const(*v)].into()),
                    Term::Cat(..) => None,
                };
                let Some(cur) = dom.get_mut(&(h, c)) else { continue };
                match (cur.as_mut(), add) {
                    (None, _) => {}
                    (Some(_), None) => {
                        *cur = None;
                        changed = true;
                    }
                    (Some(set), Some(add)) => {
                        let n = set.len();
                        set.extend(add);
                        changed |= set.len() != n;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    // A rule's bindings at most, where none of its steps reads the component's own relations (which grow): the
    // product of its positive atoms' rows, every other step making a binding at most of one (a split, more: none).
    let in_component = |src: &Src| matches!(src, Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) if heads.contains(r));
    let bindings = |j: &JoinRule| -> Option<usize> {
        let mut rows = 1usize;
        for step in &j.steps {
            match step {
                Step::Atom { src, neg: false, .. } if in_component(src) => return None,
                Step::Atom { src, neg: false, .. } => {
                    let n = match src {
                        Src::In(rel, _) => input_rows(j.bound(rel))?,
                        Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].n,
                    };
                    rows = rows.saturating_mul(n);
                }
                Step::Split { .. } => return None,
                _ => {}
            }
        }
        Some(rows)
    };
    let heads: HashMap<usize, usize> = heads
        .iter()
        .filter_map(|&h| {
            let cols = (|| {
                let mut rows = 1usize;
                for c in 0..store.rels[h].k {
                    rows = rows.saturating_mul(size(dom[&(h, c)].as_ref()?));
                }
                Some(rows)
            })();
            let made = rules.iter().filter(|r| r.2 == h).map(|r| bindings(r.1)).try_fold(0usize, |a, b| b.map(|b| a.saturating_add(b)));
            match (cols, made) {
                (Some(a), Some(b)) => Some((h, a.min(b))),
                (a, b) => a.or(b).map(|r| (h, r)),
            }
        })
        .collect();
    let reach_of = |h: usize| heads.get(&h).copied();
    let arena = (|| {
        let mut bytes = 0usize;
        for &(_, j, h) in rules {
            let mut bound: BTreeSet<usize> = BTreeSet::new();
            let mut rows = 1usize;
            for step in &j.steps {
                let mut new: Vec<usize> = Vec::new();
                match step {
                    Step::Atom { neg: false, binds, .. } => new.extend(binds.iter().map(|&(_, s)| s)),
                    Step::Let { a, .. } => new.push(*a),
                    _ => continue,
                }
                for s in new {
                    if bound.insert(s) {
                        rows = rows.saturating_mul(size(slot_dom(j, s, &dom, &src_dom, 0).as_ref()?));
                    }
                }
                bytes = bytes.saturating_add(rows.saturating_mul(8 * j.nslots.max(1)));
            }
            // Its union holds its bindings' head rows; its distinct and new rows, its head's reach at most.
            let k = 8 * j.out.len().max(1);
            let head = reach_of(h).map_or(rows, |r| r.min(rows));
            bytes = bytes.saturating_add(rows.saturating_mul(k)).saturating_add(head.saturating_mul(2 * k));
        }
        Some(bytes)
    })();
    (heads, arena)
}

/// A program's first arena's bytes at most that a round's reach (`reach`) maps outright: its pages are real memory on
/// Metal once mapped, so past this the arena is mapped from the host's guess and grows as its claims reach it.
const ARENA_REACH_BYTES: usize = 256 << 20;

/// What a program of rounds reads and writes besides its relations, held until its launches are done; each
/// template's heads' ends, read when a gate stopped a round.
#[derive(Default)]
struct Kept {
    tables: Vec<mj::Table>,
    rels: Vec<Rc<mj::DevRel>>,
    maps: Vec<super::keys::KeyMap>,
    bits: Vec<Vector<u32>>,
    ends: Vec<Vec<HeadEnd>>,
    words: Vec<mj::Words>,
}

/// A head's round (`encode_live_tail`): the words of its rows' counts (`[union, distinct, new]`; a set head's distinct
/// rows are its new ones, `dedup_less`), a lattice head's counters (`[changed, new]`), and the delta it writes.
struct HeadEnd {
    head: usize,
    words: mj::Words,
    lat: Option<mj::Words>,
    delta: Rc<mj::DevRel>,
    /// Its union's room (`union_of`'s): past it, its gate stopped the round.
    cap: usize,
}

impl HeadEnd {
    /// Its count the head gate reads (`encode_live_tail`): a set head's new rows, a lattice head's rows folded.
    fn slot(&self) -> usize {
        if self.lat.is_some() { 0 } else { 2 }
    }
}

/// The rounds after a component's first, on the device (decision 0603 step 3): a program of two rounds' templates (a
/// round reads one side of each head's deltas and writes the other), each a round's joins over the component's
/// relations as the device claims their rows, a gate on their tables' and heads' room, the heads' new rows onto their
/// relations and into the deltas, and the round's end, which claims them and goes on to the other template. Its rounds
/// go on across its launches, each its workers' budgets' (decision 0603 point 5); with no new rows the program ends.
/// Its arena is address space mapped as its claims reach it (`mj::Batch::arena_reserved`): it never stops a round. A gate that stops a round: the tables grow to the counts seen, and a program is encoded again from
/// that round (decision 0540's rerun).
#[allow(clippy::too_many_arguments)]
fn device_rounds<'p>(seeds: &[(&'p Plan, &JoinRule, usize)], deltas: &[(&'p Plan, &JoinRule, usize)], heads: &[usize], store: &Store, names: &Interner, named: &HashMap<i64, i64>,
                     shared: Option<&Rc<mj::Arena>>, lp: &mut Looped<'_>) -> Result<(), String> {
    fn e(e: impl std::fmt::Debug) -> String {
        format!("{e:?}")
    }
    let leveled = |h: usize| store.rels[h].keeps_levels() && !lp.lattices.contains_key(&h);
    // The round counted on the device: the next round's number.
    let round = mj::Words::zeroed(1).map_err(e)?;
    round.set(0, (*lp.rounds + 1) as u32);
    let start = *lp.rounds + 1;
    let all: Vec<(&Plan, &JoinRule, usize)> = seeds.iter().chain(deltas).copied().collect();
    let (reaches, arena_reach) = reach(&all, heads, store);
    // A set head's new rows by round, where it keeps levels (decision 0311), or where a round's are sorted (a held
    // bitmap's, `set_key`): each round's rows then a run in its first order, which the host takes so.
    let mut logs: HashMap<usize, mj::Words> = HashMap::new();
    let bounds = lp.bounds;
    let sorted = |h: usize| !store.rels[h].folds() && store.rels[h].device_lattice().is_none() && set_key(&store.rels[h], bounds.get(&h)).is_some();
    let (leveled_heads, sorted_heads): (Vec<usize>, Vec<usize>) = (heads.iter().copied().filter(|&h| leveled(h)).collect(), heads.iter().copied().filter(|&h| sorted(h)).collect());
    for &h in leveled_heads.iter().chain(&sorted_heads) {
        logs.insert(h, mj::Words::zeroed(ROUNDS_MAX + 2).map_err(e)?);
    }
    // Each rule's counts summed over the rounds (its run's totals'), and its tables' rows (a program's every round's);
    // the seed round's apart, and its runs once it has run.
    let mut sums: Vec<Option<mj::Words>> = (0..deltas.len()).map(|_| None).collect();
    let mut sizes: HashMap<(usize, usize), usize> = HashMap::new();
    let mut ssums: Vec<Option<mj::Words>> = (0..seeds.len()).map(|_| None).collect();
    let mut ssizes: HashMap<(usize, usize), usize> = HashMap::new();
    let mut seed_runs: Option<Vec<Option<Run<'p>>>> = None;
    // Each head's relation (made where an earlier run of the component left none) and its deltas.
    let mut live: HashMap<usize, LiveHead> = HashMap::new();
    // The heads' relations made now lie in one block, the first's (`Part::for_writes_beside`), which the device reads
    // as one (`Rows::links`).
    let mut beside: Option<Part> = None;
    for &h in heads {
        let k = store.rels[h].k;
        let total = match lp.lattices.get(&h) {
            Some(lh) => lh.part.clone(),
            None => lp.sets.get(&h).and_then(|s| s.part.clone()),
        };
        let total = match total {
            Some(p) => p,
            None => {
                let p = match beside.as_ref().and_then(|b| Part::for_writes_beside(b, k, 1)) {
                    Some(p) => p,
                    None => Part::for_writes_with_room(k, 1, if lp.lattices.contains_key(&h) { LAT_ROOM } else { HEAD_ROOM }).map_err(|e| format!("a recursive head's relation: {e}"))?,
                };
                beside.get_or_insert_with(|| p.clone());
                match lp.lattices.get_mut(&h) {
                    Some(lh) => lh.part = Some(p.clone()),
                    None => lp.sets.entry(h).or_default().part = Some(p.clone()),
                }
                p
            }
        };
        let fresh = || Part::for_writes_with_room(k, 1, DELTA_ROOM).map_err(|e| format!("a recursive head's delta: {e}"));
        live.insert(h, LiveHead { total, deltas: [fresh()?, fresh()?], bound: 0, room: 1024, slack: 0, mapped: 0, len: 0, mapped_now: Rc::default(), lat_map: None, set_map: None });
    }
    let mut side = 0;
    let mut programs = 0;
    let mut rerun: Option<rerail_accel::gpu::launch::Rerun> = None;
    // Its programs' arenas' bytes at least (decision 0603 step 5): what a round's tables can reach where it fits
    // `ARENA_REACH_BYTES`, so its claims map no more pages, and twice what a stopped one's claims wanted.
    let mut floor = arena_reach.filter(|&b| b <= ARENA_REACH_BYTES).unwrap_or(0);
    // Whether its heads' rows are mapped as its rounds reach them (`LiveHead::mapped`).
    let rooms = mj::rooms_mapped();
    loop {
        programs += 1;
        if programs > PROGRAMS_MAX {
            return Err(format!("a recursive component's rounds encoded past {PROGRAMS_MAX} times"));
        }
        // Each head's room for the program: the rows it can reach where they fit `REACH_BYTES`; else its rows now and
        // twice what a round could add, and `REACH_BYTES` of rows at least, within its reach; its deltas' its room past
        // its rows now. A head of no reach (a column of made texts, decision 0659: a text grows round after round) has
        // `REACH_BYTES` of rows at least too. Reserved and mapped as its rounds reach them, as a bounded head's are: a
        // bound of its rows now and twice a round's stopped the program past it, and it ran again (decisions 0603,
        // 0648: the points-to component's three programs).
        for (&h, l) in live.iter_mut() {
            let len = l.total.len() as usize;
            let grown = 2 * (len + l.room);
            l.bound = match reaches.get(&h) {
                Some(&r) if r.saturating_mul(8 * store.rels[h].k) <= REACH_BYTES => r,
                Some(&r) => grown.max(REACH_BYTES / (8 * store.rels[h].k)).min(r),
                None => grown.max(REACH_BYTES / (8 * store.rels[h].k)),
            }
            .max(len + 1);
            l.slack = l.bound - len;
            // Its rows mapped (`LiveHead::mapped`): where a mapped page is real memory, a set head's its rows now and
            // twice what a round could add (or a test's rows past them), within its bound; else its bound.
            l.len = len;
            l.mapped = match rooms {
                Some(first) => (len + if first == 0 { len + 2 * l.room } else { first }).min(l.bound),
                None => l.bound,
            };
            l.mapped_now = Rc::new(std::cell::Cell::new(l.mapped));
            // A lattice head's map grows with its rows (its place once the program's first growth made it): as its
            // rooms grow them, or, its rows mapped to its bound, as its own gate finds it half full (`lat_grows`).
            l.lat_map = lp.lattices.get(&h).map(|lh| LatGrowing { now: Rc::default(), had: lh.had, grown: Rc::default() });
            // A set head's map (`SetHead::map`, its key too wide for a held bitmap) grows with its rows too, on any
            // device: it is made for its rows, not its bound (`set_grows`).
            l.set_map = (!lp.lattices.contains_key(&h) && set_key(&store.rels[h], lp.bounds.get(&h)).is_none()).then(|| LatGrowing { now: Rc::default(), had: 0, grown: Rc::default() });
            if !l.total.reserve(l.mapped as u64) || !l.deltas.iter().all(|d| d.reserve(l.slack_mapped() as u64)) {
                return Err(format!("a recursive head of {} rows past its block's room", l.mapped));
            }
            // Its indexes are the last program's, of rows it read then: each round builds its own.
            for p in std::iter::once(&l.total).chain(&l.deltas) {
                // SAFETY: no work is in flight (the last program's launches are done); its sorts are dropped below.
                unsafe { p.forget_indexes() };
            }
            lp.own.now.insert((h, false), len);
            lp.own.now.insert((h, true), l.deltas[side].len() as usize);
        }
        lp.own.sorts.clear();
        let r0 = round.get(0) as usize;
        let mut batch = match shared {
            Some(a) => shared_batch(a)?,
            None => direct_batch(None)?,
        };
        batch.arena_floor(floor);
        batch.arena_reserved(false);
        batch.again_on_rewrap();
        let mut kept = Kept::default();
        // Encoded, not launched, on an error: dropped with its batch, which nothing ran. The seed round first, until it
        // has run.
        let seeding = seed_runs.is_none().then_some((seeds, &mut ssizes, &mut ssums[..]));
        let (seeded, templates) = encode_program(seeding, deltas, heads, store, names, named, shared, lp, &live, &mut sizes, &mut sums, &logs, side, &round, &mut batch, &mut kept)?;
        let (t0, w0) = (Instant::now(), thread_cpu());
        let done = batch.finish().map_err(e)?;
        if done.rewrapped {
            // Its encoding grew a head's block past the wrap its relations had bound (`Done::rewrapped`): nothing
            // ran, and it is encoded again, every bind of the grown wrap.
            continue;
        }
        // A lattice head's map as its rooms grew it: the last grown, its keys all placed in it (the program's tail).
        for (&h, g) in live.iter().flat_map(|(h, l)| l.lat_map.iter().chain(&l.set_map).map(move |g| (h, g))) {
            let mut grown = g.grown.borrow_mut();
            if let Some(last) = grown.pop() {
                match (lp.lattices.get_mut(&h), lp.sets.get_mut(&h)) {
                    (Some(lh), _) => kept.maps.extend(lh.map.replace(last)),
                    (None, Some(set)) => kept.maps.extend(set.map.replace(last)),
                    (None, None) => kept.maps.push(last),
                }
            }
            kept.maps.extend(grown.drain(..));
        }
        lp.rep.wait_wall += t0.elapsed().as_secs_f64();
        lp.rep.wait_cpu += thread_cpu() - w0;
        tally(lp.rep, &done);
        if let Some(why) = seeded.iter().flat_map(|s| &s.0).chain(templates.iter().flatten()).flatten().find_map(Run::failed) {
            return Err(why);
        }
        // The seed round stopped (`r0`'s) or ran.
        let r = round.get(0) as usize;
        let had_seed = seeded.is_some();
        let seed_stopped = done.stopped && had_seed && r == r0;
        let mut seed_ends = None;
        if let Some((runs, ends)) = seeded {
            if seed_stopped {
                seed_ends = Some((runs, ends));
            } else {
                seed_runs = Some(runs);
            }
        }
        if done.past_rounds {
            return Err(format!("a recursive component past {ROUNDS_MAX} rounds"));
        }
        // Ended, or handed back to the CPU after a narrow round (decision 0657): its rows so far are its heads'.
        if done.ended || done.narrow {
            lp.rep.handed = done.narrow && !done.ended;
            // The rules' counts, summed over the rounds, as one run's each (`counted`): the seeds' then the deltas'.
            let mut runs: Vec<Option<Run<'_>>> = templates.into_iter().next().expect("a program's templates");
            let seeds_ran = seed_runs.take().expect("the seed round ran");
            for (base, rules, runs, sums) in [(0, seeds, seeds_ran, &mut ssums), (seeds.len(), deltas, std::mem::take(&mut runs), &mut sums)] {
                for (x, mut r) in runs.into_iter().enumerate() {
                    let (Some(r), Some(sum)) = (r.as_mut(), sums[x].take()) else { continue };
                    let (plan, j, _) = rules[x];
                    r.totals = sum;
                    let last = r.io.last().map_or(0, |io| io.1);
                    lp.rep.rows += u64::from(r.totals.get(last));
                    lp.made[base + x] += u64::from(r.totals.get(r.totals.len - 1));
                    for (k, g) in counted(r, plan, j, lp.rep) {
                        lp.own.growth.insert((plan.key, k), g);
                    }
                }
            }
            break;
        }
        if !done.stopped {
            return Err("a program of rounds left undone".into());
        }
        // A gate stopped round `r`: the seed round (`r0`, where the program ran it), else the template `(r - r1) %
        // 2`, `r1` the program's first round of templates. Its tables past their room grow to the counts seen (twice:
        // the rounds after it make more), its heads' rounds to their new rows (the head gate's, which ran where the
        // tables' passed), and a program is encoded again from it, reading its delta; its relations' bounds are made
        // again from their rows.
        // Its arena past its room: the next program's is twice what its claims wanted (decision 0603 step 5).
        if done.arena_full {
            floor = floor.max(2 * done.arena_wanted).max(batch.floor());
        }
        let (runs, ends, sizes) = match &seed_ends {
            Some((runs, ends)) => (runs, ends, &mut ssizes),
            None => {
                let r1 = r0 + usize::from(had_seed);
                let t = (r - r1) % 2;
                side ^= t;
                (&templates[t], &kept.ends[t], &mut sizes)
            }
        };
        for end in ends {
            let l = live.get_mut(&end.head).expect("a head");
            l.room = l.room.max(2 * end.words.get(end.slot()) as usize);
        }
        for (x, run) in runs.iter().enumerate() {
            let Some(run) = run else { continue };
            if let Some((s, n)) = run.overflow() {
                sizes.insert((x, run.io[s].1), 2 * n);
                for later in s + 1..run.plan.stages.len() {
                    let (i, o) = run.io[later];
                    if i != o {
                        sizes.remove(&(x, o));
                    }
                }
            }
        }
        drop(kept);
        lp.rep.reruns += 1;
        rerun.get_or_insert_with(rerail_accel::gpu::launch::rerun);
    }
    drop(rerun);
    // The rounds' rows claimed where they lie: a set head's levels by round, a lattice head's rows and keys.
    let end = round.get(0) as usize;
    *lp.rounds = end - 1;
    for (h, log) in &logs {
        if sorted_heads.contains(h) {
            lp.set_runs.entry(*h).or_default().extend((start..end).map(|r| log.get(r)).filter(|&n| n > 0));
        }
        if !leveled_heads.contains(h) {
            continue;
        }
        let lv = lp.set_levels.entry(*h).or_default();
        for r in start..end {
            let n = log.get(r) as usize;
            lv.resize(lv.len() + n, r as u32);
        }
    }
    for (&h, lh) in lp.lattices.iter_mut() {
        lh.had = live[&h].total.len() as usize;
        lh.map.as_mut().expect("its key map").held(lh.had);
    }
    lp.own.total.clear();
    lp.own.delta.clear();
    lp.own.sorts.clear();
    // Its heads' deltas, done with: released beside the component, not on its thread, which a later stratum waits for
    // (the cross part's chain runs through `flow0`'s: 114 of its fixpoint's 470 samples on a Mac were their pages and
    // indexes given back here). No work reaches them now: every program's batch has finished.
    release_beside(live.into_values().flat_map(|l| l.deltas).collect::<Vec<Part>>());
    Ok(())
}

/// Memory a recursive component is done with (its deltas, its set heads' maps), released on a thread of its own, not
/// the component's, which the strata after it wait for: giving pages back is the OS's work, and it was a quarter of
/// `flow0`'s fixpoint on a Mac (the cross part's chain ends with it). Not a pool's job: one spawned from a pool's
/// thread goes on that thread's own queue, and it ran it at its next wait (30 of the fixpoint's 369 samples). A
/// thread a component: a few hundred a run. Where no thread can be made, it is released here.
fn release_beside<T: Send + 'static>(what: T) {
    let what = std::sync::Mutex::new(Some(what));
    let what = std::sync::Arc::new(what);
    let theirs = what.clone();
    if rerail_accel::exec::service("rerail-release", None, move || drop(theirs.lock().map(|mut w| w.take()))).is_err() {
        drop(what.lock().map(|mut w| w.take()));
    }
}

/// A program of rounds (`device_rounds`) encoded into `batch`: a lattice head's key map grown to its bound; the seed
/// round where the seeds have not run (`seeding`: their rules, sizes and sums), writing the deltas of `side`; then two
/// rounds' templates, the first reading the deltas of `side`, each with its end. The seed round's runs and ends, and
/// each template's runs.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn encode_program<'p>(seeding: Option<(&[(&'p Plan, &JoinRule, usize)], &mut HashMap<(usize, usize), usize>, &mut [Option<mj::Words>])>, deltas: &[(&'p Plan, &JoinRule, usize)], heads: &[usize],
                      store: &Store, names: &Interner, named: &HashMap<i64, i64>, shared: Option<&Rc<mj::Arena>>, lp: &mut Looped<'_>, live: &HashMap<usize, LiveHead>,
                      sizes: &mut HashMap<(usize, usize), usize>, sums: &mut [Option<mj::Words>], logs: &HashMap<usize, mj::Words>, side: usize, round: &mj::Words, batch: &mut mj::Batch,
                      kept: &mut Kept) -> Result<(Option<(Vec<Option<Run<'p>>>, Vec<HeadEnd>)>, Vec<Vec<Option<Run<'p>>>>), String> {
    fn e(e: impl std::fmt::Debug) -> String {
        format!("{e:?}")
    }
    lp.own.total.clear();
    for (&h, l) in live {
        lp.own.total.insert(h, live_rel(&l.total, l.bound, store.rels[h].k, l.indexed(l.mapped))?);
    }
    // A lattice head's key map with room for its rows mapped at half full: grown once, before the rounds fold into it,
    // and by the program's tail as its rooms grow. Where its rows are mapped to its bound (a device whose pages are
    // committed as touched: `mj::rooms_mapped`), not its bound's: its first phase writes every slot, so a map of its
    // bound's places was every page of it touched by every program (the GB10's `leveled dist`: 8.4 M places, 96 MB,
    // for 81 rows, 135-150 ms of its 160 ms on the device). It is made for its rows and twice what a round adds, as a
    // set head's is, and grows as its gate finds it half full (`lat_grows`, `map_growth`).
    for (&h, lh) in lp.lattices.iter_mut() {
        let l = &live[&h];
        let need = if l.mapped < l.bound { 2 * l.mapped } else { 2 * (2 * (l.len + l.room)).min(l.bound) }.next_power_of_two().max(16);
        if lh.map.as_ref().is_some_and(|m| m.places() >= need) {
            continue;
        }
        let part = &live[&h].total;
        // SAFETY: `lat_hclear_one` writes every slot before any read.
        let words = unsafe { crate::code_rule_dsl::facts::rows::unwritten_in(Some(&part.home()), need * super::keys::SLOT) };
        let map = super::keys::KeyMap::of(words, lh.had);
        // Its keys so far placed again in it (none where its first round made none).
        batch.lattice_grow(&lp.own.total[&h], store.rels[h].k - 1, map_at(&map), lh.map.as_ref().map(map_at)).map_err(e)?;
        kept.maps.extend(lh.map.replace(map));
    }
    // A set head's map with room at half full for its rows and what its rounds add (not its bound's: a head of no
    // reach has `REACH_BYTES` of rows, and its map would be emptied whole by every program), its rows placed in it
    // again: a round its gate stopped in the last program may have placed rows it never wrote.
    for (&h, l) in live {
        if lp.lattices.contains_key(&h) {
            continue;
        }
        let set = lp.sets.entry(h).or_default();
        // A held bitmap where its key allows one (`SetHead::bits`), made again where its index bits changed.
        if let Some(key) = set_key(&store.rels[h], lp.bounds.get(&h)) {
            let b = key.index_bits();
            if set.bits.as_ref().is_none_or(|x| x.1 != b) {
                // SAFETY: `lat_hclear_one` (`set_bits`'s first phase, code 6) writes every word before any read.
                let words = unsafe { crate::code_rule_dsl::facts::rows::unwritten_in::<u32>(Some(&l.total.home()), mj::HeldBits::words_for(b)) };
                kept.bits.extend(set.bits.replace((words, b)).map(|x| x.0));
            }
            if set.stats.is_none() {
                set.stats = Some(mj::Words::stats(false, 0, 0).map_err(e)?);
            }
            batch.set_bits(&lp.own.total[&h], l.len, bits_at(set.bits.as_ref().expect("its bitmap")), &key).map_err(e)?;
            continue;
        }
        // Its rows and twice what a round adds (`LiveHead::room`: twice what a stopped round saw), or the rows an earlier
        // chunk's component of it ended with (`joins::set_rows`, decision 0747 step 5), within its bound: the round its
        // map stopped fits the next program's, and a map of a head as large as before is made so, not grown to it.
        let before = set_rows_before(&store.rels[h]);
        let need = (2 * (2 * (l.len + l.room)).max(before).min(l.bound)).next_power_of_two().max(16);
        // Its codec from its bounds now (`set_pack_key`): its map's places its codec's words.
        (set.key_bits, set.key) = set_pack_key(&store.rels[h], lp.bounds.get(&h));
        set.codec = mj::set_codec(set.key_bits);
        let w = mj::set_slot(set.codec);
        if set.map.as_ref().is_none_or(|m| m.places() < need || m.slot() != w) {
            // SAFETY: `lat_hclear_one` (`set_map`'s first phase) writes every slot before any read.
            let words = unsafe { crate::code_rule_dsl::facts::rows::unwritten_in(Some(&l.total.home()), need * w) };
            kept.maps.extend(set.map.replace(super::keys::KeyMap::of_slots(words, 0, w)));
        }
        // Its statistics: registers, and a held filter of its bound's rows (its map grows within a program, its filter
        // not: `kept_words_for`'s most); made again where its bound passed its filter, its last round's counts carried.
        let held_keys = l.bound.max(need / 2);
        // Its keys sampled (1 in 16) where its held rows may be many (`SAMPLE_ROWS`): its hash pass's estimates, its
        // placings' filter and its filter's clear at a sixteenth of the rows, every one where they are few.
        let sample = stats_sample(held_keys);
        if set.stats.as_ref().is_none_or(|st| st.get(mj::ST_HASHED) == 0 || st.get(mj::ST_SAMPLE) != sample || (st.get(mj::ST_HFW) as usize) < crate::code_rule_dsl::logic::bloom::kept_words_for(held_keys >> sample)) {
            let st = if stats_off() { mj::Words::stats(false, 0, 0) } else { mj::Words::stats(true, held_keys, sample) }.map_err(e)?;
            if let Some(old) = set.stats.take() {
                for i in mj::ST_LAST..mj::ST_HASHED {
                    st.set(i, old.get(i));
                }
                kept.words.push(old);
            }
            set.stats = Some(st);
        }
        batch.set_map(&lp.own.total[&h], l.len, set_map_at(set)).map_err(e)?;
    }
    for (&h, lh) in lp.lattices.iter() {
        if let (Some(g), Some(m)) = (&live[&h].lat_map, &lh.map) {
            let m = map_at(m);
            g.now.set((m.at as u64, m.places));
        }
    }
    for &h in live.keys().filter(|&&h| set_grows(lp, live, h)) {
        let m = map_at(lp.sets[&h].map.as_ref().expect("its map"));
        live[&h].set_map.as_ref().expect("its growth").now.set((m.at as u64, m.places));
    }
    // The seed round: its rules read no delta, and its rows are the first round's delta, which template 0 reads.
    let seeded = match seeding {
        Some((seeds, ssizes, ssums)) => Some(encode_round(seeds, None, side, None, heads, store, names, named, shared, lp, live, ssizes, ssums, logs, round, batch, kept)?),
        None => None,
    };
    // The indexes the delta rules probe their inputs by, built here, before the rounds' first phase: a round's end
    // jumps back to that phase, and an index a template's stage built in its own phases was built again each round
    // (`flow0`'s inputs, 0.95 M rows: 13.4 M rows indexed over its 29 rounds, a third of its time, 2026-11-29). The
    // templates' stages find them built in this batch (`Batch::index`).
    inputs_first(deltas, batch, lp.rep);
    let first = batch.next_phase().map_err(e)?;
    let mut templates = Vec::new();
    for t in 0..2 {
        let (runs, ends) = encode_round(deltas, Some(side ^ t), side ^ t ^ 1, (t == 1).then_some(first), heads, store, names, named, shared, lp, live, sizes, sums, logs, round, batch, kept)?;
        kept.ends.push(ends);
        templates.push(runs);
    }
    // Its tail: each lattice head whose rows are mapped as reached, its map grown with them (`Batch::lattice_tail`).
    let growing: Vec<usize> = lp.lattices.keys().copied().filter(|&h| lat_grows(lp, live, h)).collect();
    let set_growing: Vec<usize> = live.keys().copied().filter(|&h| set_grows(lp, live, h)).collect();
    if !growing.is_empty() || !set_growing.is_empty() {
        let (round_word, one) = (mj::Words::zeroed(1).map_err(e)?, mj::Words::zeroed(1).map_err(e)?);
        one.set(0, 1);
        let mut tail = Vec::new();
        for &h in &growing {
            let map = lp.lattices[&h].map.as_ref().expect("its key map");
            let most = (2 * live[&h].bound).next_power_of_two().max(16);
            tail.push((h, &*lp.own.total[&h], store.rels[h].k - 1, map_at(map), most, false));
        }
        // A set head's map: its rows a key of all its columns (code 4's), its places its codec's.
        for &h in &set_growing {
            let most = (2 * live[&h].bound).next_power_of_two().max(16);
            tail.push((h, &*lp.own.total[&h], store.rels[h].k, set_map_at(&lp.sets[&h]), most, true));
        }
        batch.lattice_tail(&tail, &round_word, &one).map_err(e)?;
        kept.words.extend([round_word, one]);
    }
    kept.rels.extend(lp.own.total.values().cloned());
    Ok((seeded, templates))
}

/// Builds into `batch` the index of each input `rules`' stages probe where it lies (`index_stages`' kinds: read in
/// place, by its key columns), in the phases before the rounds'. One its stage cannot read is left to it, and refused
/// there with why.
fn inputs_first(rules: &[(&Plan, &JoinRule, usize)], batch: &mut mj::Batch, rep: &mut Report) {
    for (plan, _, _) in rules {
        let mut probe = |rel: &Arc<InRel>, need: &[usize], cols: &[usize], mode: u32| {
            if cols.is_empty() || walked_by(rel, cols) && rel.view.as_ref().is_some_and(|v| v.src.has_walk().is_some()) || !(read_in_place(rel) || filtered_in_place(rel, cols)) {
                return;
            }
            drop(resident(rel, need, cols, mode, batch, rep));
        };
        for s in &plan.stages {
            match &s.kind {
                Kind::Atom { rel, cols, looks } => {
                    probe(rel, &right_cols(&s.desc), cols, s.desc.mode);
                    // Its one-row lookups' relations, each probed by its own keys (`Kind::Atom::looks`).
                    for (r, bcols, b) in looks {
                        probe(r, &right_cols(b), bcols, b.mode);
                    }
                }
                Kind::Witness { rest, .. } => {
                    for (r, bcols, b) in rest {
                        probe(r, &right_cols(b), bcols, b.mode);
                    }
                }
                _ => {}
            }
        }
    }
}

/// A recursive relation in its block as the device claims its rows, at most `rows`.
/// Head `l`'s room's growth for one of its rounds' gates (`mj::RoomGrow`), its round's new rows read by `new`: its rows
/// mapped past its rows and those, twice what they need (at least twice its room), within its bound; its deltas' with
/// them. Its rounds' gates share what it maps (`LiveHead::mapped_now`): a gate whose cap is behind it is given it.
fn room_growth(h: usize, l: &LiveHead, new: impl Fn() -> u32 + 'static) -> mj::RoomGrow {
    let (total, deltas, bound, len0, now) = (l.total.clone(), l.deltas.clone(), l.bound, l.len, l.mapped_now.clone());
    let lat = l.lat_map.as_ref().map(|m| (m.now.clone(), m.had, m.grown.clone()));
    let cap = std::cell::Cell::new(l.mapped);
    Box::new(move || {
        let need = total.len() as usize + new() as usize;
        // Past its room, within its bound (past it, the bound's check stops the round): mapped further.
        let (mut rels, mut maps) = (Vec::new(), Vec::new());
        if need > now.get() && need <= bound {
            let to = (2 * need).max(2 * now.get()).min(bound);
            if !total.reserve(to as u64) || !deltas.iter().all(|d| d.reserve((to - len0) as u64)) {
                return Err(format!("a recursive head of {to} rows past its block's room"));
            }
            now.set(to);
            rels = std::iter::once((&total, to)).chain(deltas.iter().map(|d| (d, to - len0))).map(|(p, rows)| (p.facts().clone(), p.rel_at() as u64, rows as u32)).collect();
            // A lattice head's key map: room for its rows mapped at half full, a new map in its block, its keys placed
            // again in it by the program's tail.
            if let Some((map, had, grown)) = &lat {
                let (old_at, old_places) = map.get();
                let places = (2 * to).next_power_of_two().max(16);
                if places > old_places {
                    // SAFETY: the tail's growth (`lat_hclear_one`) writes every slot before any read.
                    let words = unsafe { crate::code_rule_dsl::facts::rows::unwritten_in(Some(&total.home()), places * super::keys::SLOT) };
                    let m = super::keys::KeyMap::of(words, *had);
                    let (at, addr, bytes) = (m.words().offset() as u64, m.words().as_ptr() as usize, 4 * m.words().len());
                    map.set((at, places));
                    grown.borrow_mut().push(m);
                    maps.push(mj::MapGrown { key: h, at, places, old_at, old_places, addr, bytes });
                }
            }
        }
        if now.get() <= cap.get() {
            return Ok(None);
        }
        cap.set(now.get());
        Ok(Some(mj::Grown { cap: now.get(), rels, maps }))
    })
}

/// Whether head `h`'s set map grows within its program (`SetHead::map`): its key too wide for a held bitmap, and its
/// map, made for its rows, at half its places short of its bound. Its dedup then reads it only (`mj::Batch::dedup_less`
/// of a map that grows), its round's rows are placed in it after its gate (`mj::Batch::set_place`), and a gate's room
/// grows it (`map_growth`).
fn set_grows(lp: &Looped<'_>, live: &HashMap<usize, LiveHead>, h: usize) -> bool {
    !lp.lattices.contains_key(&h) && live[&h].set_map.is_some() && lp.sets.get(&h).and_then(|s| s.map.as_ref()).is_some_and(|m| m.places() / 2 < live[&h].bound)
}

/// Whether lattice head `h`'s key map grows within its program: as its rooms grow its rows (`room_growth`), or, its rows
/// mapped to its bound, its map made for its rows at half its places short of its bound (`map_growth`). Its fold then
/// reads its map where the growth put it (`mj::LatMap::grows`), and the program's tail places its keys again.
fn lat_grows(lp: &Looped<'_>, live: &HashMap<usize, LiveHead>, h: usize) -> bool {
    let l = &live[&h];
    lp.lattices.get(&h).is_some_and(|lh| l.mapped < l.bound || lh.map.as_ref().is_some_and(|m| m.places() / 2 < l.bound))
}

/// Head `l`'s map's growth (`g`: a set head's, `SetHead::map`, or a lattice head's whose rows are mapped to its bound,
/// its keys held `had`) for its round's gate (`mj::RoomGrow`), its round's new rows read by `new`: past half its
/// places, a map of four times its rows' places (within twice its bound) in its block, its rows placed again in it by
/// the program's tail (`mj::Batch::lattice_tail`), and its readers re-pointed (`mj::Grown::maps`). Its rounds' gates
/// share its map (`LatGrowing::now`): a gate whose cap is behind it is given its half.
fn map_growth(h: usize, l: &LiveHead, g: &LatGrowing, had: usize, w: usize, new: impl Fn() -> u32 + 'static) -> mj::RoomGrow {
    let total = l.total.clone();
    let (now, grown) = (g.now.clone(), g.grown.clone());
    let most = (2 * l.bound).next_power_of_two().max(16);
    let cap = std::cell::Cell::new(now.get().1 / 2);
    Box::new(move || {
        let need = total.len() as usize + new() as usize;
        let (old_at, old_places) = now.get();
        let places = (4 * need).next_power_of_two().min(most);
        if 2 * need <= old_places || places <= old_places {
            // Grown by another round's gate: this one's cap brought to it.
            if old_places / 2 > cap.get() {
                cap.set(old_places / 2);
                return Ok(Some(mj::Grown { cap: old_places / 2, rels: Vec::new(), maps: Vec::new() }));
            }
            return Ok(None);
        }
        // SAFETY: the tail's growth (`lat_hclear_one`) writes every slot before any read.
        let words = unsafe { crate::code_rule_dsl::facts::rows::unwritten_in(Some(&total.home()), places * w) };
        let m = super::keys::KeyMap::of_slots(words, had, w);
        let (at, addr, bytes) = (m.words().offset() as u64, m.words().as_ptr() as usize, 4 * m.words().len());
        now.set((at, places));
        grown.borrow_mut().push(m);
        cap.set(places / 2);
        // Its block, wrapped again where the map grew it past its wrap (`Kit::grow_rooms`); no rows of it reserved.
        let rels = vec![(total.facts().clone(), total.rel_at() as u64, 0)];
        Ok(Some(mj::Grown { cap: places / 2, rels, maps: vec![mj::MapGrown { key: h, at, places, old_at, old_places, addr, bytes }] }))
    })
}

fn live_rel(p: &Part, rows: usize, k: usize, mapped: Option<(usize, usize)>) -> Result<Rc<mj::DevRel>, String> {
    let d = mj::DevRel::in_block(&p.in_block(rows as u32), k).map_err(|e| format!("{e:?}: a recursive relation in its block"))?.live();
    // Mapped as its rounds reach it: its indexes' room for its rows mapped (`LiveHead::mapped`).
    Ok(Rc::new(match mapped {
        Some((m, buckets)) => d.mapped(m, buckets),
        None => d,
    }))
}

/// One round of a program of rounds (`encode_program`): `rules`' joins over the component's relations as the device
/// claims their rows, reading the deltas of side `reads` (none: the seed round's rules read none); the gate on its
/// tables' room; its heads' new rows into the deltas of side `writes` (`encode_live_tail`); and its end: its heads'
/// new rows claimed onto their relations, its deltas' lengths, its words emptied for the next round, its runs' counts
/// summed (`sums`), on to phase `next` (none: the phase after it). Its runs and its heads' ends.
#[allow(clippy::too_many_arguments)]
fn encode_round<'p>(rules: &[(&'p Plan, &JoinRule, usize)], reads: Option<usize>, writes: usize, next: Option<u32>, heads: &[usize], store: &Store, names: &Interner, named: &HashMap<i64, i64>,
                    shared: Option<&Rc<mj::Arena>>, lp: &mut Looped<'_>, live: &HashMap<usize, LiveHead>, sizes: &mut HashMap<(usize, usize), usize>, sums: &mut [Option<mj::Words>],
                    logs: &HashMap<usize, mj::Words>, round: &mj::Words, batch: &mut mj::Batch, kept: &mut Kept) -> Result<(Vec<Option<Run<'p>>>, Vec<HeadEnd>), String> {
    fn e(e: impl std::fmt::Debug) -> String {
        format!("{e:?}")
    }
    lp.own.delta.clear();
    lp.own.sorts.clear();
    if let Some(reads) = reads {
        for (&h, l) in live {
            lp.own.delta.insert(h, live_rel(&l.deltas[reads], l.slack, store.rels[h].k, l.indexed(if l.mapped < l.bound { l.slack_mapped() } else { l.slack }))?);
        }
    }
    let lattices = &*lp.lattices;
    let runs = round_runs(rules, lp.own, names, lp.rep, batch, sizes, store, lp.bounds, &|h| !lattices.contains_key(&h))?;
    // The other template's tables as this one's: every round of the program alike.
    for (x, r) in runs.iter().enumerate() {
        for (o, &c) in r.iter().flat_map(|r| r.caps.iter().enumerate().skip(1)) {
            if c > 0 {
                sizes.insert((x, o), c);
            }
        }
    }
    // The gate: every stage's table by its room.
    round_gate(&runs, batch)?;
    let ends = encode_live_tail(&runs, rules, heads, store, lp, live, writes, round, named, shared, batch, kept)?;
    for (x, r) in runs.iter().enumerate() {
        if let (Some(r), None) = (r, &sums[x]) {
            sums[x] = Some(mj::Words::zeroed(r.totals.len).map_err(e)?);
        }
    }
    let mut ops: Vec<mj::RoundOp<'_>> = Vec::new();
    for end in &ends {
        let total = mj::At::Len(&lp.own.total[&end.head]);
        let (changed, added) = match &end.lat {
            Some(c) => (mj::At::Word(c, 0), mj::At::Word(c, 1)),
            None => (mj::At::Word(&end.words, 2), mj::At::Word(&end.words, 2)),
        };
        ops.push(mj::RoundOp::Add(total, added));
        ops.push(mj::RoundOp::Set(mj::At::Len(&end.delta), changed));
        ops.push(mj::RoundOp::Any(changed));
        if let Some(log) = logs.get(&end.head) {
            ops.push(mj::RoundOp::Log(log, added));
        }
        ops.push(mj::RoundOp::Zero(&end.words, 0, 3));
        if let Some(c) = end.lat.as_ref() {
            ops.push(mj::RoundOp::Zero(c, 0, c.len));
        }
    }
    for (x, r) in runs.iter().enumerate() {
        let Some(r) = r else { continue };
        // The round's work: the rows each of its stages made (decision 0657), read before its totals are emptied.
        if lp.narrow > 0 {
            for &(i, o) in &r.io {
                if i != o {
                    ops.push(mj::RoundOp::Work(mj::At::Word(&r.totals, o)));
                }
            }
        }
        ops.push(mj::RoundOp::Sum(sums[x].as_ref().expect("its sums"), &r.totals));
        ops.push(mj::RoundOp::Zero(&r.totals, 1, r.totals.len - 1));
    }
    batch.round_end(&ops, round, ROUNDS_MAX as u32, lp.narrow, next).map_err(e)?;
    drop(ops);
    Ok((runs, ends))
}

/// A round's heads in a program of rounds (`encode_program`), after its joins: each head's rows from every rule that
/// makes it (`union_of`), a set head's made distinct less the rows its map holds (`SetHead::map`, its relation's as
/// the device claimed them); a gate on each head's room (its delta's for a round's rows, its relation's bound for them past its
/// rows); then a set head's new rows past its rows (`append_live`) and into its delta of side `writes`, a lattice
/// head's folded into its relation through its key map, its changed rows into that delta. Their counts the device's,
/// claimed by the round's end.
#[allow(clippy::too_many_arguments)]
fn encode_live_tail(runs: &[Option<Run<'_>>], rules: &[(&Plan, &JoinRule, usize)], heads: &[usize], store: &Store, lp: &mut Looped<'_>, live: &HashMap<usize, LiveHead>, writes: usize,
                    round: &mj::Words, named: &HashMap<i64, i64>, shared: Option<&Rc<mj::Arena>>, batch: &mut mj::Batch, kept: &mut Kept) -> Result<Vec<HeadEnd>, String> {
    fn e(e: impl std::fmt::Debug) -> String {
        format!("{e:?}")
    }
    // A head's rows of the round, before its gate: its union (and a set head's new rows).
    struct Made {
        end: HeadEnd,
        union: mj::Table,
        cap: usize,
        fresh: Option<mj::Table>,
    }
    // Head `h`'s delta of side `writes`, live: its room the head gate's.
    let into = |h: usize| -> Result<mj::DevRel, String> {
        let l = &live[&h];
        Ok(mj::DevRel::in_block(&l.deltas[writes].in_block(l.slack as u32), store.rels[h].k).map_err(|e| format!("{e:?}: a delta in its block"))?.live())
    };
    let mut made = Vec::new();
    for &h in heads {
        let k = store.rels[h].k;
        let Some((union, words, cap)) = union_of(runs, rules, h, store, named, batch)? else { continue };
        let delta = Rc::new(into(h)?);
        if lp.lattices.contains_key(&h) {
            made.push(Made { end: HeadEnd { head: h, words, lat: Some(mj::Words::zeroed(2).map_err(e)?), delta, cap }, union, cap, fresh: None });
            continue;
        }
        // Made distinct, less the rows its relation holds (its map's, `SetHead::map`): its new rows, their count the
        // words' third, which the head gate reads.
        let all: Vec<usize> = (0..k).collect();
        // A map that grows is placed after the gate from its new rows' hashes, which the dedup writes past their
        // columns (`mj::Batch::set_place`).
        let fresh = batch.table(k + usize::from(set_grows(lp, live, h)), cap).map_err(e)?;
        let set = lp.sets.get(&h).ok_or("a set head")?;
        // Its dedup chosen from its facts (decision 0747, step 5).
        let sorted_key = set_key(&store.rels[h], lp.bounds.get(&h));
        let facts = DedupFacts {
            at_most_one: super::one_row_of_constants(rules.iter().filter(|r| r.2 == h).map(|r| r.1)),
            proven: rules.iter().filter(|r| r.2 == h).count() == 1 && rules.iter().any(|r| r.2 == h && super::makes_distinct_rows(r.1, store)),
            bitmap: set.bits.is_some() && sorted_key.is_some(),
            key_bits: set.key_bits,
            map_bytes: set.map.as_ref().map_or(0, |m| 4 * m.places() * m.slot()),
            held_filter: set.stats.as_ref().is_some_and(|st| st.get(mj::ST_HFW) != 0 && st.get(mj::ST_HASHED) != 0),
        };
        let chosen = choose(&facts);
        crate::code_rule_dsl::logic::profile::decision("set dedup", || format!("{}: {facts:?}", chosen.name()));
        #[cfg(feature = "test-hooks")]
        CHOSEN.with_borrow_mut(|c| c.push((h, format!("{}: {facts:?}", chosen.name()))));
        // Sorted, less its held bitmap's rows (`SetHead::bits`): one rule's rows come in its order already, made
        // distinct by its run's sort under the same bounds (`run_key`).
        match (set.bits.as_ref().filter(|_| chosen.method == DedupMethod::BitmapSort), sorted_key) {
            (Some(bits), Some(mut key)) => {
                let mut from = rules.iter().zip(runs).filter_map(|(r, run)| run.as_ref().filter(|_| r.2 == h));
                key.presorted = match (from.next(), from.next()) {
                    (Some(run), None) => !run.raw && run.key.as_ref().is_some_and(|rk| rk.bits == key.bits),
                    _ => false,
                };
                batch.dedup_sorted(&union, &all, 0, 2, &words, &fresh, Some(mj::HeldBits { stats: set.stats.as_ref(), ..bits_at(bits) }), &key).map_err(e)?;
            }
            _ => {
                set.map.as_ref().ok_or("a set head's map")?;
                debug_assert_eq!(chosen.codec, set.codec, "its map's codec, its facts'");
                let map = mj::LatMap { grows: set_grows(lp, live, h).then_some(h), method: set_method(&chosen), filtered: chosen.filtered, ..set_map_at(set) };
                batch.dedup_less(&union, &all, 0, 2, &words, &fresh, Some((&lp.own.total[&h], map))).map_err(e)?;
            }
        }
        made.push(Made { end: HeadEnd { head: h, words, lat: None, delta, cap }, union, cap, fresh: Some(fresh) });
    }
    // The head gate: a round's rows past its relation's rows within its bound (a lattice head's union's rows: its new
    // keys and its changed rows at most). Its delta's room is its relation's past its rows when the program started
    // (`LiveHead::slack`), so within the bound the round's rows fit it. Where its rows are mapped as reached
    // (`LiveHead::mapped`), a second check of its room: past it the program parks, and its growth reserves its rows,
    // its deltas' and its live indexes' further (twice what it needs, within its bound) and the program goes on.
    let mut checks: Vec<(mj::At<'_>, Option<mj::At<'_>>, usize)> = Vec::new();
    let mut rooms_grow: Vec<(usize, mj::RoomGrow)> = Vec::new();
    for m in &made {
        let (l, n) = (&live[&m.end.head], mj::At::Word(&m.end.words, m.end.slot()));
        let total = &lp.own.total[&m.end.head];
        checks.push((mj::At::Len(total), Some(n), l.bound));
        if l.mapped < l.bound {
            rooms_grow.push((checks.len(), room_growth(m.end.head, l, m.end.words.reader(m.end.slot()))));
            checks.push((mj::At::Len(total), Some(mj::At::Word(&m.end.words, m.end.slot())), l.mapped));
        }
        // A set head's map (`SetHead::map`), made for the program's rows: its rows at most half its places, past
        // them the program parks and its map grows (`map_growth`), its rows placed in it again by the program's
        // tail. Its dedup only read it (its rows are placed after this gate, `set_place`), so it holds written rows.
        if m.fresh.is_some() && set_grows(lp, live, m.end.head) {
            let map = lp.sets[&m.end.head].map.as_ref().expect("its map");
            let half = map.places() / 2;
            let g = l.set_map.as_ref().expect("a set head's map growing");
            rooms_grow.push((checks.len(), map_growth(m.end.head, l, g, 0, map.slot(), m.end.words.reader(m.end.slot()))));
            checks.push((mj::At::Len(total), Some(mj::At::Word(&m.end.words, m.end.slot())), half));
        }
        // A lattice head's map, its rows mapped to its bound: the same, its keys and changed rows at most half its
        // places (`lat_grows`).
        if m.fresh.is_none() && l.mapped >= l.bound && lat_grows(lp, live, m.end.head) {
            let map = lp.lattices[&m.end.head].map.as_ref().expect("its key map");
            let half = map.places() / 2;
            let g = l.lat_map.as_ref().expect("a lattice head's map growing");
            rooms_grow.push((checks.len(), map_growth(m.end.head, l, g, g.had, map.slot(), m.end.words.reader(m.end.slot()))));
            checks.push((mj::At::Len(total), Some(mj::At::Word(&m.end.words, m.end.slot())), half));
        }
    }
    batch.gate_rooms(&checks, rooms_grow).map_err(e)?;
    drop(checks);
    let mut ends = Vec::new();
    // The folds together, then their rows' copies: a fold may not run twice, and the claims of the arena are all
    // before them (theirs at their level's start; after them, copies only).
    let mut copies = Vec::new();
    for Made { end, union, cap, fresh } in made {
        let h = end.head;
        let k = store.rels[h].k;
        let ident: Vec<mj::Col> = (0..k).map(mj::Col::From).collect();
        let total = lp.own.total[&h].clone();
        match (fresh, &end.lat) {
            (None, Some(counters)) => {
                let lh = &lp.lattices[&h];
                let changed = batch.table(k, cap).map_err(e)?;
                let lv = store.rels[h].keeps_levels().then_some(mj::LatLevel::Word(round));
                let map = mj::LatMap { grows: lat_grows(lp, live, h).then_some(h), ..map_at(lh.map.as_ref().expect("its key map")) };
                batch.lattice_fold(&union, cap, &total, 0, k - 1, lh.code, map, mj::MapFirst::Ready, counters, &changed, shared.map(|a| &**a), lv, Some((&end.words, 0))).map_err(e)?;
                copies.push((changed, cap, ends.len(), ident));
            }
            (Some(fresh), _) => {
                batch.append_live(mj::Rows::Table(&fresh), cap, (2, &end.words), &ident, &total).map_err(e)?;
                if set_grows(lp, live, h) {
                    let map = mj::LatMap { grows: Some(h), ..set_map_at(&lp.sets[&h]) };
                    batch.set_place(&total, &fresh, cap, (2, &end.words), map).map_err(e)?;
                }
                batch.place_rows(mj::Rows::Table(&fresh), cap, Some(2), &end.words, &ident, into(h)?, 0).map_err(e)?;
                kept.tables.push(fresh);
            }
            (None, None) => unreachable!("a set head's new rows"),
        }
        kept.tables.push(union);
        kept.rels.push(total);
        ends.push(end);
    }
    for (changed, cap, at, ident) in copies {
        let end: &HeadEnd = &ends[at];
        batch.place_rows(mj::Rows::Table(&changed), cap, Some(0), end.lat.as_ref().expect("a lattice head's counters"), &ident, into(end.head)?, 0).map_err(e)?;
        kept.tables.push(changed);
    }
    Ok(ends)
}

/// Each step's observed counts after `r` ran, as the CPU's walk makes them, into `j`'s (the replanner's fanouts),
/// and the growth seen, for the next chunk's guesses.
/// The run's counts into its rule's, and the growth each stage saw, for the next runs' guesses: (stage, rows out per
/// row of its input's space), filed into the joins' memo too.
/// A stage mode's name in `shapes.yaml`.
fn mode_name(mode: u32) -> &'static str {
    match mode {
        mj::JOIN => "join",
        mj::SEMI => "semi",
        mj::ANTI => "anti",
        mj::FILTER => "filter",
        mj::AGG => "agg",
        mj::STRCMP => "names",
        mj::TEXTOP => "textop",
        9 => "textfn",
        mj::ROWTEXT => "rowtext",
        mj::WITNESS => "witness",
        _ => "other",
    }
}

/// Run `r`'s join as a join shape (`rerail_join_shapes`, the join lab's catalogue): its stages as encoded, each with
/// how its input is read, its constants counted and not kept.
fn shape_of(r: &Run<'_>, plan: &Plan) -> rerail_join_shapes::Shape {
    use rerail_join_shapes::{Input, StageForm};
    let stages = plan.stages.iter().enumerate().map(|(k, s)| {
        let d = &s.desc;
        let kind = match &s.kind {
            Kind::Pass => "pass",
            Kind::Map => "map",
            Kind::Filter => "filter",
            Kind::Atom { .. } => "atom",
            Kind::Own { .. } => "own",
            Kind::Verdict { .. } => "verdict",
            Kind::Names => "names",
            Kind::RowText { .. } => "rowtext",
            Kind::Witness { .. } => "witness",
        };
        let input = match (&s.kind, &r.rels[k]) {
            (Kind::Pass | Kind::Map | Kind::Filter, _) => Input::None,
            (Kind::Own { delta, .. }, _) => Input::Own { delta: *delta },
            (_, Some((rel, ix))) => {
                let walk = ix.as_ref().map_or(0, |i| i.walk());
                if rel.is_axis() {
                    Input::Axis { walk }
                } else if let Some(v) = &rel.view {
                    // The view's number is its read's (`ViewInPlace::kind`): the plan's record has it only once encoded.
                    Input::View { view: v.kind, parent: walk == 1 }
                } else if rel.at == 0 {
                    Input::Words
                } else {
                    Input::Derived { arity: rel.cols as u32, dead: rel.dead != 0, from: rel.from != 0 || rel.is_live(), indexed: ix.is_some() }
                }
            }
            (_, None) => Input::None,
        };
        let n = |x: u32, max: usize| (x as usize).min(max);
        let keys: Vec<[u32; 3]> = (0..n(d.nkeys, mj::MAX_KEYS)).map(|q| [d.key_kind[q], d.key_slot[q], d.key_rcol[q]]).collect();
        let params: Vec<[u32; 3]> = (0..n(d.nparams, mj::MAX_PARAMS)).map(|q| [d.par_kind[q], d.par_slot[q], d.par_doc[q]]).collect();
        StageForm {
            kind,
            mode: d.mode,
            mode_name: mode_name(d.mode),
            input: Some(input),
            span: s.span as u32,
            key_consts: keys.iter().filter(|k| k[0] == mj::CONST).count() as u32 + r.consts[k].len() as u32,
            par_consts: params.iter().filter(|p| p[0] == mj::CONST).count() as u32,
            keys,
            tests: (0..n(d.ntests, mj::MAX_TESTS)).map(|q| [d.test_a[q], d.test_b[q]]).collect(),
            ops: d.ops[..n(d.nops, mj::MAX_OPS)].to_vec(),
            params,
            binds: (0..n(d.nbinds, mj::MAX_BINDS)).map(|q| [d.bind_slot[q], d.bind_kind[q], d.bind_idx[q]]).collect(),
            cols: (0..n(d.ncols, mj::MAX_COLS)).map(|q| [d.col_kind[q], d.col_idx[q], d.col_doc[q]]).collect(),
            outputs: d.outputs[..n(d.noutputs, mj::MAX_OUTPUTS)].to_vec(),
            passed: d.passed[..n(d.npassed, mj::MAX_OUTPUTS)].to_vec(),
            agg: d.agg,
            arith: d.arith.iter().take_while(|a| **a != [0; 4]).copied().collect(),
            screened: r.screens[k].is_some(),
        }
    }).collect();
    rerail_join_shapes::Shape {
        slots: plan.nslots as u32,
        stages,
        head: plan.head.iter().enumerate().map(|(c, h)| if h.is_some() { None } else { plan.head_slots.get(c).map(|&s| s as u32) }).collect(),
        made_texts: plan.arena.clone(),
    }
}

/// A class's run on the device (its parts' rows out `counts` and passed counts `passed`, `StratumRan`'s) into its
/// rule's counts per step, one run's, as the CPU's class adds them (`class_site::run`); and, profiled, into the join
/// lab's catalogue (`profile::join_shape`) as its class's shape, its chain of parts, each part's rows in and out (a
/// class of the same chain over other relations the same shape), rule `rule`'s.
fn class_counted(rule: u64, j: &JoinRule, c: &super::DeviceClass, counts: &[u32], passed: &[Vec<u32>]) {
    if rerail_prof::code_rule_dsl::logic::profile::on() {
        let parts = &counts[..c.chain.len().min(counts.len())];
        let rows: Vec<[u64; 2]> = parts.iter().enumerate().map(|(p, &o)| [u64::from(if p == 0 { o } else { parts[p - 1] }), u64::from(o)]).collect();
        let name = format!("class {}", c.chain.join(" "));
        let form = || c.chain.iter().map(|p| format!("  - part: {p}\n")).collect::<String>();
        rerail_prof::code_rule_dsl::logic::profile::join_shape(name, form, &format!("rule {rule:016x}"), &rows);
    }
    for (x, m) in j.counts.iter().zip(c.step_counts(1, counts, passed)) {
        x[0].set(x[0].get() + m[0]);
        x[1].set(x[1].get() + m[1]);
    }
}

fn counted(r: &Run<'_>, plan: &Plan, j: &JoinRule, rep: &mut Report) -> Vec<(usize, f64)> {
    if rerail_prof::code_rule_dsl::logic::profile::on() {
        // The join lab's catalogue: this run's shape, and its stages' rows in and out.
        let get = |slot: usize| if slot == 0 { 1u64 } else { u64::from(r.totals.get(slot)) };
        let rows: Vec<[u64; 2]> = r.io.iter().map(|&(i, o)| [get(i), get(o)]).collect();
        let shape = shape_of(r, plan);
        rerail_prof::code_rule_dsl::logic::profile::join_shape(shape.name(), || shape.yaml("  "), &format!("rule {:016x}", plan.key), &rows);
    }
    let mut grew = Vec::new();
    // Counts as the CPU's walk makes them: each stage's entries are the rows out of the stage before.
    let get = |slot: usize| if slot == 0 { 1u64 } else { u64::from(r.totals.get(slot)) };
    if plan.nsteps > 0 {
        let c = &j.counts[0][0];
        c.set(c.get() + 1);
    }
    // Walked as these stages walk it: a stage's steps after its first enter no step of their own (`plan_unwalked`).
    j.on_device.set(1);
    for s in &plan.stages {
        for at in s.first + 1..s.first + s.span {
            if let Some(c) = j.in_stage.get(at) {
                c.set(1);
            }
        }
    }
    for (k, s) in plan.stages.iter().enumerate() {
        let (i, o) = r.io[k];
        let n_in = get(i);
        let n_out = get(o);
        rep.bindings += if i != o { n_out } else { 0 };
        let vals: Vector<u64> = match (&s.kind, r.counter[k]) {
            _ if s.span == 0 => rerail_blocks::vector::Vector::new(),
            (Kind::Pass | Kind::Map, _) => rerail_blocks::vector![n_in; s.span],
            // One witness per binding: every step of the rest passes the bindings that have one.
            (Kind::Witness { .. }, _) => rerail_blocks::vector![n_out; s.span],
            _ if matches!(s.desc.mode, mj::AGG | mj::ROWTEXT) => rerail_blocks::vector![n_out],
            (Kind::Atom { .. } | Kind::Own { .. }, Some(c)) => (0..=s.npassed).map(|m| u64::from(r.counters.get(c + m))).collect(),
            (Kind::Filter, Some(c)) => (1..=s.npassed).map(|m| u64::from(r.counters.get(c + m))).collect(),
            _ => rerail_blocks::vector![n_out],
        };
        for (m, v) in vals.into_iter().enumerate() {
            let at = s.first + m;
            let c = &j.counts[at][1];
            c.set(c.get() + v);
            if let Some(next) = j.counts.get(at + 1) {
                next[0].set(next[0].get() + v);
            }
        }
        // The growth seen, for the next runs' guesses.
        if i != o && r.caps[i] > 0 {
            let g = n_out as f64 / r.caps[i] as f64;
            crate::code_rule_dsl::logic::plan::joins::note_growth(plan.key, k, g);
            grew.push((k, g));
        }
    }
    grew
}

#[cfg(test)]
pub mod tests;
#[cfg(test)]
mod parity;
