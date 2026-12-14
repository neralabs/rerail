//! The join operators (the join phase's build, §5 and §7: J2, J3): the frames of a wave, and the five operators that
//! move them from one step position to the next, over one document's views (the single-file wave) or over the traces
//! a run binds (the cross-file wave).
//!
//! A frame is a scratch block of tuples, each a chain's derivation so far: its chain, its document (its place in the
//! docs block; a recheck tuple's candidate), its sign, a tag (the operator that owns it at this position, and its count
//! or place), then one row id a column the chain has added (a view's row id is its node, a trace's its `RowId` in the
//! state its step read). Values are never copied into it: a column's value is read through its row id where the tape
//! or the trace lies. Every frame of a wave has one stride: the tag's words and the widest chain's columns.
//!
//! `seed` writes frame 0 by its mode (a tuple for each single-file chain and each document; for each cold chain; for
//! each term chain; or for each candidate and recheck chain) and empties the ends frame. Then, a position at a time up
//! to the longest chain's end, each frame operator launches once over the frame: `source` and `join` (a view probed by
//! its bound columns: a bound node read where it lies, a bound parent's children walked, else every node; a trace
//! probed on its step's side by its bound columns, or its change walked, each row with its sign; each match a tuple,
//! the row a column when the step adds one), `semi` (the same probe, a tuple kept when a match exists, or when none
//! does for a `not`), `filter` (a comparison of two terms; and a chain's end, moved into the ends frame), `map` (a
//! function's call, R13: a tuple kept where the function has a value for its arguments, its value written once into
//! the run's value room and its index there the frame column the step adds, or tested against a result bound), each
//! appending its tuples to the next frame (`open`: the first to write it). At the longest chain's end `filter` moves
//! the last ends, and `head` launches once a group of outputs over the ends frame.
//!
//! A term's change is its source's (each row added +1, each gone −1). Its steps before the source in key order read
//! the rows kept (live in both states), and those after it the side of the tuple's sign: a row added joins the after
//! state, a row gone the before state (0678 step 5). So each derivation gained or lost is in one term at most, with its
//! sign: a +1 tuple a derivation of the after state alone, a −1 one of the before state alone.
//!
//! A head writes each row once. In the single-file wave a row is +1 into its K-form relation's δ runs. In the
//! cross-file wave a head is kept by its kind ("Changes in their size" §A): a counted relation (one of its rules
//! projects a body variable away) sums its derivations' signs a row, its count before read by one probe of its counts,
//! and its row comes when its count leaves 0 and goes when it reaches 0, its counts' rows −1 before and +1 after. A set
//! relation (every rule keeps every body variable, so its recheck is a keyed probe a step) writes a row derived +1
//! unless the head's before state holds it, and makes the before state's row a candidate when a derivation is lost and
//! none gained (0328's gain rule); a recheck chain rederives a candidate over the after side and marks it, and
//! `retract` writes −1 for each candidate no recheck derived.
//!
//! Each frame operator has three phases: `count` (a lane a tuple: its outputs, its tag), `scan` (one item: each owned
//! tuple's place, the next frame and the ends frame grown to them) and `write` (a lane a tuple). `head` has six:
//! `count` (its candidates; a recheck's mark), `size` (the set's table), `claim` (each row into the set, a counted
//! row's signs summed), `settle` (a counted row's count before; the gain rule), `scan` (each relation's places claimed
//! in its runs, the counts' and the candidates' in theirs) and `write`. The operators count the run's work (P1's
//! counters) in the candidates' header.

use crate::chains::{self as ch, CHAIN_WORDS, COL_WORDS, FCOL_NONE, KFORM, NONE32, SRC_DOC, SRC_VALUE, STEP_WORDS, VIEW_DOC, VIEW_NODE_COL};
use crate::functions::{self as fns, Out, Value};
use crate::tape::Reads;
use crate::window;
use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::bistate::{ColumnIndex, Read, RowId};
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::layer::{Runs, ShapeW, runs_claim_in, runs_set_in};
use rerail_blocks::relation::View;

crate::params! {
    /// The step position the launch runs, whether it opens the frame it writes (its first writer), the wave's mode
    /// (`seed`'s: which chains it starts) and the group of output relations a `head` or `retract` writes (`OUTS` a
    /// group).
    pub struct WaveP {
        pub p: u32,
        pub open: u32,
        pub mode: u32,
        pub group: u32,
    }
}

crate::params! {
    /// `gate`'s: the wave's mode and the component's group of outputs, as `WaveP`'s; and where the run's word `more`
    /// lies among its control words (an UglyCL program's `(at more)`), which the gate writes: whether rounds are left.
    pub struct WaveGateP {
        pub mode: u32,
        pub group: u32,
        pub more_at: u32,
    }
}

/// `seed`'s modes: the single-file chains over the documents; the cross-file wave's cold chains, its terms, or its
/// recheck chains over the candidates (0328's, every candidate's outside a recursive component); or a round's check
/// of its component's candidates (Δfix's removal: those of the level decided, capped below it; then the rows gone for
/// now, uncapped). `gate` takes `MODE_LEVEL` for its round's start and `MODE_TERMS` for its terms' start. A delta's
/// rederive pass (R14, S4c): the seeded body chains over its rederive candidates (`CS_REDERIVE`, a `min` or `max`
/// group whose window emptied while values lay past it), each group built again in a window twice its room. A delta's
/// rebuild (`MODE_BUILD`), its first pass when its stage's cache was read as ∅: the windowed bodies' cold chains over
/// the before states, the windows made again in the cache, no row written.
pub const MODE_SINGLE: u32 = 0;
pub const MODE_COLD: u32 = 1;
pub const MODE_TERMS: u32 = 2;
pub const MODE_RECHECK: u32 = 3;
pub const MODE_LEVEL: u32 = 4;
pub const MODE_REDERIVE: u32 = 5;
pub const MODE_BUILD: u32 = 6;

/// A frame's words: its tuples, its stride (u32s a tuple), then its tuples.
pub const FR_N_AT: usize = BODY_AT;
pub const FR_STRIDE_AT: usize = BODY_AT + 4;
pub const FR_TUPLES_AT: usize = BODY_AT + 64;
/// A tuple's words: its chain, its document (a recheck tuple's: its candidate), its sign, its tag, then its columns.
pub const T_CHAIN: usize = 0;
pub const T_DOC: usize = 1;
pub const T_SIGN: usize = 2;
pub const T_TAG: usize = 3;
pub const T_COLS: usize = 4;
/// A tag: the operator that owns the tuple, four bits up top; its count, then its place, below.
pub const TAG_SHIFT: u32 = 28;
pub const TAG_MASK: u32 = (1 << TAG_SHIFT) - 1;
/// A head tuple whose relation's runs had no room, or that writes nothing: no place.
pub const UNPLACED: u32 = TAG_MASK;
/// A counted row's claimant whose row neither comes nor goes (its count moves, and stays above 0 or at it).
pub const NOROW: u32 = TAG_MASK - 1;
/// The widest tuple: the tag's words and a column a step.
pub const MAX_STRIDE: usize = T_COLS + ch::MAX_STEPS;

/// A tuple, read: its words.
pub type Tuple = [u32; MAX_STRIDE];
/// An aggregate's probe of its `G` that reads an empty group as one row of 0 (R14, S4; `chains::WH_EMPTY`): the frame
/// column of the empty cell. `EMPTY_NONE` where no row holds the key (its key read where the probe bound it, its value
/// 0); `id | EMPTY_ROW` for the empty cell's change beside row `id` of the change, whose key it shares (its value 0, its
/// key `id`'s, read in the state that holds `id`). A trace's row ids stay below `EMPTY_ROW`; `RUN_ROW` is the bit above.
pub const EMPTY_ROW: u32 = 1 << 30;
pub const EMPTY_NONE: u32 = EMPTY_ROW | (EMPTY_ROW - 1);

/// A head's row, read: its columns (its arity the head step's).
pub type Row = [i64; ch::MAX_ARITY];

/// A frame's bytes for `n` tuples of `stride` words.
pub const fn frame_bytes(stride: usize, n: usize) -> usize {
    FR_TUPLES_AT + 4 * stride * n
}

/// The head's set: its table's entries (a power of two) and its rows' width, then the table, `SET_WORDS` words an
/// entry: its claimant's place plus one (0 empty), and for a counted row the sum of its derivations' signs, its count
/// before (`settle`'s) and its counts' place in their runs (`scan`'s); then each entry's row (`set_row_at`).
pub const SET_CAP_AT: usize = BODY_AT;
/// The most columns of the set's candidates' head rows: the width of each entry's row.
pub const SET_WIDTH_AT: usize = BODY_AT + 4;
pub const SET_TABLE_AT: usize = BODY_AT + 64;
pub const SET_WORDS: usize = 4;
pub const SET_CLAIM: usize = 0;
pub const SET_SUM: usize = 1;
pub const SET_C0: usize = 2;
pub const SET_CPLACE: usize = 3;
/// A recursive relation's row (a set row, whose count words are none): the least level its round's claimants gave
/// it, as `LEVEL_TOP` less it (0: none yet), each claimant's by an atomic max. So its level is not the claimant's race.
pub const SET_LEVEL: usize = 2;
pub const LEVEL_TOP: u32 = u32::MAX;

/// The relations a cross-file wave reads and writes, bound by its run (a control block the host writes, each head named
/// by it): their count, then an entry each, `RL_WORDS` words: its symbol (its name, as the chains' steps name it), its
/// trace's arity, its before and after heads (block ids; `NONE32`: the empty state), its output (the δ runs it is
/// written into, `OUTS` a group: `NONE32`, none), its kind and, for the document set, the blobs' rows' head.
pub const RL_N_AT: usize = BODY_AT;
pub const RL_AT: usize = BODY_AT + 64;
pub const RL_WORDS: usize = 8;
pub const RL_SYM: usize = 0;
pub const RL_ARITY: usize = 1;
pub const RL_BEFORE: usize = 2;
pub const RL_AFTER: usize = 3;
pub const RL_OUT: usize = 4;
pub const RL_KIND: usize = 5;
pub const RL_BLOBS: usize = 6;
/// A counted head's entry: the entry of the relation its rows' derivation counts are kept in (`NONE32`: none, a head
/// kept as a set and rechecked). That relation's rows are the head's columns and the count, an output of the wave.
pub const RL_COUNTS: usize = 7;
/// A relation's kind: a trace read as it lies, or the document set read as `doc(d, path, module)`: its row's
/// document and path, and its module's symbol where its symbols blob lies.
pub const KIND_TRACE: u32 = 0;
pub const KIND_DOCS: u32 = 1;
/// The document set's columns `doc` reads (`l1::tape_shape`'s): its path's symbol, and its symbols blob's four words.
pub const DOC_PATH_COL: usize = 1;
pub const DOC_SYMS_COL: usize = 11;

/// The shapes' table's place: each output's runs shape (a `ShapeW`), by its output, what `head` and `retract` begin
/// its runs with (a `RUNS` row's `rel`).
pub const RL_SHAPES_AT: usize = BODY_AT + 4;
/// The run's stratum (a chain's, `k_order`'s): the run's frame operators own its chains' tuples alone, so the seed's
/// tuples of any other stratum end at its first step (Δphase: a stratum a wave). `NONE32`: every chain's.
pub const RL_STRATUM_AT: usize = BODY_AT + 8;
/// The run's part of its stratum (R14, S4: the *Incremental Primitives* page, §11 "S4, in detail"): its rules' own
/// chains (`chains::PART_RULE`), its aggregates' contexts' (`PART_CONTEXT`) or their bodies' (`PART_BODY`). An
/// aggregate's parts are stages of their own before their rule's, each reading folded traces.
pub const RL_PART_AT: usize = BODY_AT + 12;
pub const SHAPE_BYTES: usize = core::mem::size_of::<ShapeW>();

/// The shapes' table's place in a relations block of `n` entries, and the block's bytes with `outs` shapes.
pub const fn shapes_place(n: usize) -> usize {
    (RL_AT + 4 * RL_WORDS * n).next_multiple_of(8)
}
pub const fn rels_bytes(n: usize, outs: usize) -> usize {
    shapes_place(n) + SHAPE_BYTES * outs
}

/// Where output `out`'s shape lies in a relations block.
pub fn shape_at(rels: &[u8], out: usize) -> usize {
    word::<u32>(rels, RL_SHAPES_AT) as usize + SHAPE_BYTES * out
}

/// The candidates (0328): their count, why the wave refused (0: it did not), then an entry each, `CD_WORDS` words
/// (`CW_*`): its relation's entry, its row id in that relation's before state, whether a recheck derived it (for a
/// component's, the highest `LEVEL_TOP − level` its derivations gave), its place in its relation's runs (`retract`'s),
/// and for a recursive component's (Δfix's removal), its level in the before state and its state (`CS_*`).
pub const CD_N_AT: usize = BODY_AT;
pub const CD_WHY_AT: usize = BODY_AT + 4;
/// The run's work (P1's counters, `contract::Work`), three u64s in the candidates' header: the rows its steps read
/// (their matches), the probes they made (a tuple a step that reads a relation or a view), and the rows its heads and
/// retractions wrote. A run's first seed zeroes them; each operator's one-item phase adds its own.
pub const CD_READ_AT: usize = BODY_AT + 8;
pub const CD_PROBES_AT: usize = BODY_AT + 16;
pub const CD_WRITTEN_AT: usize = BODY_AT + 24;
/// A recursive component's words (Δfix's adds, the *Δfix by Levels* page's revision 3; the siblings' `RND_*`): the
/// round under way (1 the first), whether the rounds are over (`FIX_DONE`: a round added nothing; `FIX_STOP`: a runs
/// block outgrew its room, and the step runs again at a room grown), and the component's map's entries (0: not sized
/// yet). Then for each output of the component's group (`OUTS`), two words: the start of the last round's rows in its
/// runs (`LO`) and the rows before this round (`N`): the round's source is its rows `LO..N`. The run's first seed
/// writes them; `gate` alone moves them.
pub const CD_ROUND_AT: usize = BODY_AT + 32;
pub const CD_DONE_AT: usize = BODY_AT + 36;
pub const CD_MAPCAP_AT: usize = BODY_AT + 40;
/// Δfix's phase (`PH_*`), the level its removal decides (`L`), and the lowest pending level as the gate's reduction
/// finds it (`LEVEL_TOP − level`, the highest; 0: none pending).
pub const CD_PHASE_AT: usize = BODY_AT + 44;
pub const CD_LEVEL_AT: usize = BODY_AT + 48;
pub const CD_LOWEST_AT: usize = BODY_AT + 52;
/// The rows the run's steps read from a relation's state by no key (a probe that binds no column walks its whole side),
/// a u64 beside the run's work: the only reads by which an edit's work can reach rows unrelated to it, as a doubled
/// state's disjoint copy (C8's no growth, AD-028). A run's first seed zeroes it; each frame operator's write adds its own.
pub const CD_SCANNED_AT: usize = BODY_AT + 56;
/// Δfix's phases (0364): adds (a cold run's from its first round, a delta's once its removal is over); removal, a
/// level a round, lowest first (a delta's first); and the adds' first round, which levels the rows gone for now again
/// and reads the inputs' rows added.
pub const PH_ADDS: u32 = 0;
pub const PH_REMOVE: u32 = 1;
pub const PH_READD: u32 = 2;
pub const CD_FIX_AT: usize = BODY_AT + 64;
pub const FIX_DONE: u32 = 1;
pub const FIX_STOP: u32 = 2;
/// For each output of the group (`OUTS`), the rows ending its round's rows that are risen rows' +1s (`retract`'s: a
/// round places its rows' −1s first, then their +1s). A removal round's terms take the rows `LO..N − UP` as their
/// source: a risen row's readers are found through its −1 (`Fix::removing`), and its +1 is read by no term there.
pub const CD_UP_AT: usize = BODY_AT + 128;
pub const CD_AT: usize = BODY_AT + 160;
pub const CD_WORDS: usize = 8;
pub const CW_REL: usize = 0;
pub const CW_ROW: usize = 1;
pub const CW_DERIVED: usize = 2;
pub const CW_PLACE: usize = 3;
pub const CW_LEVEL: usize = 4;
pub const CW_STATE: usize = 5;
/// A rising candidate's +1's place in its relation's runs (its −1's at `CW_PLACE`).
pub const CW_UP: usize = 6;
/// A candidate's state: not a recursive component's (0328's recheck decides it); a component's, pending its level's
/// round; kept (a derivation from below); gone for now (its −1 written); levelled again (its +1 written).
pub const CS_NONE: u32 = 0;
pub const CS_PENDING: u32 = 1;
pub const CS_KEPT: u32 = 2;
pub const CS_GONE: u32 = 3;
pub const CS_READDED: u32 = 4;
/// A `min` or `max` group to rederive (R14, S4c): its row of the aggregate's `G` in the before state (`CW_ROW`), which
/// the rederive pass's seeded body chain is given. No recheck or retraction reads it.
pub const CS_REDERIVE: u32 = 8;

pub const fn cands_bytes(n: usize) -> usize {
    CD_AT + 4 * CD_WORDS * n
}

/// Why a wave refuses: a cross-file head whose relation the run binds no output; (2, J3's refusal of a negation's
/// term, retired: J4 runs it); a count below none; counts bound outside their head's group.
pub const WHY_HEAD_UNBOUND: u32 = 1;
pub const WHY_NEG_TERM: u32 = 2;
pub const WHY_COUNT_BELOW: u32 = 3;
pub const WHY_COUNTS_GROUP: u32 = 4;
pub const WHY_FIX_PATTERNS: u32 = 5;
pub const WHY_DEPTH: u32 = 6;
pub const WHY: [&str; 7] = [
    "",
    "a cross-file head whose relation the run binds no output",
    "a term whose source is a negation",
    "a counted row whose derivations went below none",
    "a counted head whose counts the run binds in another group of outputs",
    "a recursive component its bodies probe by more than PX_MAX patterns",
    "a recursion past MAX_ROUNDS (1024) rounds",
];

/// A run's recursion depth limit: its rounds past the first pass, at most. The gate refuses a round past it
/// (`WHY_DEPTH`), on the device, whatever bounds the language puts on recursion.
pub const MAX_ROUNDS: u32 = 1024;

/// The output relations a `head` or `retract` launch writes: a runs slot each.
pub const OUTS: usize = KFORM;

/// The slots of `seed`.
pub const S_CHAIN: usize = 0;
pub const S_DOCS: usize = 1;
pub const S_OUT: usize = 2;
pub const S_CANDS: usize = 3;
pub const S_ENDS: usize = 4;
/// The round's candidates to check (`gate`'s pick list), which a check's seed reads.
pub const S_PICK: usize = 5;
/// The run's value room (read-write): each pass's seed empties it, a pass's frames reading only its own values.
pub const S_VALS: usize = 6;
pub const S_TEXTS: usize = 7;
/// The stage's cache (read): whether `cache_open` found it holding the run's before (`MODE_BUILD` seeds nothing then).
pub const S_CACHE: usize = 8;
/// The slots of a frame operator (the language's table: the device's tape reads).
pub const F_CHAIN: usize = 0;
pub const F_IN: usize = 1;
pub const F_DOCS: usize = 2;
pub const F_LANG: usize = 3;
pub const F_OUT: usize = 4;
pub const F_RELS: usize = 5;
pub const F_CANDS: usize = 6;
/// The ends frame: each chain's end, moved there by `filter` at the position it reaches it; `head` reads it.
pub const F_ENDS: usize = 7;
/// The runs of the recursive component's group of outputs (the launch's `group`), from `F_RUNS`: a round's rows read
/// where they lie (each of none's when the run has no component).
pub const F_RUNS: usize = 8;
/// The component's map (`H_MAP`'s): which of its kept rows are present, a round's own reads' test.
pub const F_MAP: usize = F_RUNS + OUTS;
/// The plan's memo (`chains::MEMO_ENTRY` a chain): `scan` adds each tuple it owns to its line's counts at the step, a
/// binding and its matches (the *Priced Chain Orders* page, §3: what the line measured, read by `plan_lines`).
pub const F_MEMO: usize = F_MAP + 1;
/// The slots of `head`: the output relations' runs from `H_RUNS` (the single-file wave's: `kform::RELATIONS`' order).
pub const H_CHAIN: usize = 0;
pub const H_IN: usize = 1;
pub const H_DOCS: usize = 2;
pub const H_LANG: usize = 3;
pub const H_SET: usize = 4;
pub const H_RUNS: usize = 5;
pub const H_RELS: usize = H_RUNS + OUTS;
pub const H_CANDS: usize = H_RELS + 1;
/// The component's map: each row its rounds wrote, by its key (Δfix's distinct rows across rounds; the siblings' maps).
pub const H_MAP: usize = H_CANDS + 1;
/// The run's value room (R13; the *Incremental Primitives* page, §9), each frame operator's after its memo (read; a
/// `map`'s read-write): a function's values, each written once where its map step computes it.
pub const F_VALS: usize = F_MEMO + 1;
/// A `map`'s further slots: the room's texts' bytes (read-write) and the atoms (read: a text argument's bytes, by its
/// symbol).
pub const F_TEXTS: usize = F_VALS + 1;
pub const F_ATOMS: usize = F_TEXTS + 1;
/// The value room, `head`'s after its map (read).
pub const H_VALS: usize = H_MAP + 1;
/// The stage's cache (read-write): its windowed heads' windows (R14, S4c; `window`).
pub const H_CACHE: usize = H_VALS + 1;

/// The value room's words: its entries' count and the entries `intern_made` has given their atoms; then each entry,
/// `VL_WORDS` words: its value (a number; a text's atom once interned, `VL_NEW` before), its text's place in the
/// texts block and its length (`NONE32`: a number).
pub const VL_N_AT: usize = BODY_AT;
pub const VL_DONE_AT: usize = BODY_AT + 4;
pub const VL_AT: usize = BODY_AT + 64;
pub const VL_WORDS: usize = 4;
pub const VL_NEW: u64 = u64::MAX;
/// The texts block's words: its bytes so far, then the bytes from `VT_AT`.
pub const VT_N_AT: usize = BODY_AT;
pub const VT_AT: usize = BODY_AT + 8;

/// Entry `x`'s byte in the value room.
pub const fn vl_at(x: usize) -> usize {
    VL_AT + 4 * VL_WORDS * x
}

/// Entry `x`'s value.
pub fn vl_value(vals: &[u8], x: usize) -> i64 {
    word::<u64>(vals, vl_at(x)) as i64
}

#[cfg(any(test, feature = "facts"))]
/// A value room's facts: its header (entries, entries interned), then each entry's value, text place and length.
pub fn vals_facts(vals: &[u8]) -> alloc::vec::Vec<alloc::vec::Vec<i64>> {
    let n = word::<u32>(vals, VL_N_AT) as usize;
    let mut out = alloc::vec![[VL_N_AT, VL_DONE_AT].iter().map(|&at| i64::from(word::<u32>(vals, at))).collect::<alloc::vec::Vec<i64>>()];
    out.extend((0..n).map(|x| alloc::vec![vl_value(vals, x), i64::from(word::<u32>(vals, vl_at(x) + 8)), i64::from(word::<u32>(vals, vl_at(x) + 12))]));
    out
}

/// A texts block's facts: its bytes so far.
#[cfg(any(test, feature = "facts"))]
pub fn texts_facts(texts: &[u8]) -> alloc::vec::Vec<alloc::vec::Vec<i64>> {
    let n = word::<u32>(texts, VT_N_AT) as usize;
    alloc::vec![texts[VT_AT..VT_AT + n].iter().map(|&b| i64::from(b)).collect()]
}

/// The slots of `gate`: the relations bound, the candidates (the component's words), the group's runs from `G_RUNS`.
pub const G_RELS: usize = 0;
pub const G_CANDS: usize = 1;
pub const G_RUNS: usize = 2;
/// The pick list: the round's candidates to check (`pick`'s), their count then their places among the candidates.
pub const G_PICK: usize = G_RUNS + OUTS;
/// The run's control words (an UglyCL program's), where the gate writes `more` (`WaveGateP::more_at`).
pub const G_MORE: usize = G_PICK + 1;
pub const PK_N_AT: usize = BODY_AT;
pub const PK_AT: usize = BODY_AT + 64;
/// The slots of `retract`.
pub const R_RELS: usize = 0;
pub const R_CANDS: usize = 1;
pub const R_RUNS: usize = 2;
/// The component's map, which a round's settled candidates set (`MODE_LEVEL`).
pub const R_MAP: usize = R_RUNS + OUTS;

/// The kernels, by the operator code their tags carry: `semi` owns `not` too, `source` the given step, `head` the
/// check.
pub const K_SOURCE: u32 = ch::OP_SOURCE;
pub const K_JOIN: u32 = ch::OP_JOIN;
pub const K_SEMI: u32 = ch::OP_SEMI;
pub const K_FILTER: u32 = ch::OP_FILTER;
pub const K_HEAD: u32 = ch::OP_HEAD;
pub const K_MAP: u32 = ch::OP_MAP;

/// The kernel that runs a step of operator `op`.
pub const fn kernel_of(op: u32) -> u32 {
    match op {
        ch::OP_ANTI | ch::OP_COUNT => K_SEMI,
        ch::OP_GIVEN => K_SOURCE,
        ch::OP_CHECK => K_HEAD,
        _ => op,
    }
}

/// A document of the launch, read where it lies: its module (the views' first column), its tape's reads and its
/// symbols block.
pub struct Doc<'t> {
    pub module: i64,
    pub t: Reads<'t>,
    pub syms: &'t [u8],
    /// The run's value room: a function's values a frame column reads (`SRC_VALUE`).
    pub vals: &'t [u8],
    /// A relation's row's cell (R14, S4d: a single-file chain's step on a relation, `SRC_TRACE`), by its location: the
    /// tuple's reader, set where the tuple is known (`Env::tdoc`).
    pub rows: Option<&'t dyn Fn(u32) -> i64>,
}

/// Document `k` of the docs block `docs`, its blocks reached through the descriptor table; the run's value room `vals`.
pub fn doc_at<'t>(table: &Table<'t>, docs: &[u8], k: usize, vals: &'t [u8]) -> Doc<'t> {
    use crate::k0::{DOC_WORDS, DOCS_AT};
    let w = |i: usize| word::<u64>(docs, DOCS_AT + 8 * (DOC_WORDS * k + i));
    let source = table.block(w(1) as u32).expect("a source's block, reached by reference");
    let tape = table.block(w(2) as u32).expect("a tape's block, reached by reference");
    let src = core::str::from_utf8(&source[w(4) as usize..(w(4) + w(5)) as usize]).expect("a source the file layer checked is UTF-8");
    let t = Reads::in_place(&tape[w(6) as usize..(w(6) + w(7)) as usize], src).expect("a tape the parser wrote");
    let syms = table.block(w(3) as u32).expect("a symbols block, reached by reference");
    Doc { module: w(0) as i64, t, syms, vals, rows: None }
}

/// The documents of a docs block.
pub fn docs_len(docs: &[u8]) -> usize {
    word::<u64>(docs, crate::k0::DOCS_N_AT) as usize
}

impl Doc<'_> {
    /// Whether node `n` is a row of view `v` (`tape::TapeView`'s rows).
    pub fn live(&self, v: u32, n: usize) -> bool {
        let r = &self.t;
        match v {
            0 | 1 => true,
            2 => r.node(n).1 != 0 && r.parent(n).is_some(),
            3 => r.counted(n) && r.parent(n).is_some(),
            4 => crate::intern::text(self.syms, n) != 0,
            5 => r.has_value(n),
            _ => n == 0,
        }
    }

    /// Column `c` of node `n`'s row of view `v`, its kinds' and fields' symbols the chain block's (`tape::TapeView`'s
    /// cells).
    pub fn cell(&self, chb: &[u8], v: u32, n: usize, c: usize) -> i64 {
        let r = &self.t;
        let lsym = |k: usize| i64::from(word::<u32>(chb, ch::CH_LSYMS_AT + 4 * k));
        match (v, c) {
            (_, 0) => self.module,
            (6, 1) => i64::from(crate::intern::doc_syms(self.syms).0),
            (6, 2) => i64::from(crate::intern::doc_syms(self.syms).1),
            (0 | 1, 2) => lsym(r.node(n).0 as usize),
            (0, 3) => i64::from(r.start(n)),
            (0, 4) => i64::from(r.end(n)),
            (2 | 3, 1) => r.parent(n).map_or(-1, |x| x as i64),
            (2, 2) => lsym(ch::KINDS + r.node(n).1 as usize),
            (3, 3) => r.parent(n).map_or(-1, |x| r.index(x, n)),
            (4, 2) => i64::from(crate::intern::text(self.syms, n)),
            (5, 2) => r.number(n).unwrap_or_else(|| i64::from(crate::intern::value(self.syms, n))),
            _ => n as i64,
        }
    }
}

/// A chain's step at byte `s` of the chain block.
#[derive(Clone, Copy)]
pub struct Step {
    pub s: usize,
    pub op: u32,
    pub rel: u32,
    pub arity: usize,
    pub wh: u32,
    pub adds: u32,
}

impl Step {
    fn at(chb: &[u8], s: usize) -> Step {
        let w = |i: usize| word::<u32>(chb, s + 4 * i);
        Step { s, op: w(0), rel: w(1), arity: w(2) as usize, wh: w(3), adds: w(6) }
    }

    /// Column `i`'s entry: its tag, location and value.
    pub fn col(&self, chb: &[u8], i: usize) -> (u32, u32, i64) {
        let e = self.s + 4 * (STEP_WORDS + COL_WORDS * i);
        let v = i64::from(word::<u32>(chb, e + 8)) | i64::from(word::<u32>(chb, e + 12)) << 32;
        (word::<u32>(chb, e), word::<u32>(chb, e + 4), v)
    }

    /// The view it reads.
    pub fn view(&self) -> u32 {
        self.wh & 0xFF
    }

    /// The side it reads (`chains::SIDE_*`).
    pub fn side(&self) -> u32 {
        self.wh >> 8 & 0xFF
    }

    pub fn neg(&self) -> bool {
        self.wh >> 16 & 1 != 0
    }

    /// Its group (a join's, §5a): a bit an offset after it, 1 to 8 (`chains::WH_GROUP_*`).
    pub fn group(&self) -> u32 {
        (self.wh & ch::WH_GROUP_MASK) >> ch::WH_GROUP_SHIFT
    }
}

/// Chain `x`'s step at position `p`: its end (its head, or a recheck's check) at its steps' count and at every
/// position past it.
pub fn step_of(chb: &[u8], x: u32, p: u32) -> Option<Step> {
    if x == HOLE {
        return None;
    }
    let o = ch::chain_at(chb, x as usize);
    let steps = word::<u32>(chb, o + 24);
    let mut s = o + 4 * CHAIN_WORDS;
    for _ in 0..p.min(steps) {
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(chb, s + 8) as usize);
    }
    Some(Step::at(chb, s))
}

/// Whether chain `x` is of the run's: of its stratum (`RL_STRATUM_AT`; every chain is when it names none) and its part
/// (`RL_PART_AT`, R14 S4), and an aggregate's part's chain a cold one in a cold pass (`mode`), a term in a terms pass
/// (its list holds both, its rules' own chains lists of their own).
/// A seeded body chain (S4c) runs in the rederive pass alone; a rebuild (`MODE_BUILD`) runs the cold chains that end at
/// a windowed head alone.
pub fn of_run(chb: &[u8], rels: &[u8], x: u32, mode: u32) -> bool {
    let (s, at) = (word::<u32>(rels, RL_STRATUM_AT), ch::chain_at(chb, x as usize));
    let part = chain_part(chb, x);
    let cold = matches!(mode, MODE_COLD | MODE_BUILD);
    let wave = word::<u32>(chb, at + 20);
    let pass = if wave == ch::WAVE_REDERIVE {
        mode == MODE_REDERIVE
    } else if ch::single_wave(wave) {
        mode == MODE_SINGLE
    } else {
        (word::<u32>(chb, at + 16) == ch::NONE32) == cold
    };
    let built = mode != MODE_BUILD || windowed_chain(chb, x);
    (s == ch::NONE32 || word::<u32>(chb, at + 12) == s) && part == word::<u32>(rels, RL_PART_AT) && (part == ch::PART_RULE || pass) && built && formed(chb, x)
}

/// Whether chain `x` runs in its aggregate's form (S5): a rank's body's own cold chain where its form is the range's,
/// its rank chain and its count chain where it is the rank's (`AR_FORM`); any other chain.
pub fn formed(chb: &[u8], x: u32) -> bool {
    let at = ch::chain_at(chb, x as usize);
    let form = ch::chain_agg_word(chb, x as usize, ch::AR_FORM) == ch::FORM_RANK;
    match word::<u32>(chb, at + 20) {
        ch::WAVE_BODY | ch::WAVE_SINGLE_BODY => !form || word::<u32>(chb, at + 16) != ch::NONE32,
        ch::WAVE_RANK_BODY | ch::WAVE_RANK | ch::WAVE_SINGLE_RANK_BODY | ch::WAVE_SINGLE_RANK => form,
        _ => true,
    }
}

/// Chain `x`'s part of its stratum (R14, S4): an aggregate's context's, its body's (a rank's chain too, S5), a rank's
/// count chain's (S5, its pass of its own), or its rule's own.
pub fn chain_part(chb: &[u8], x: u32) -> u32 {
    match wave_of(chb, x) {
        ch::WAVE_CONTEXT | ch::WAVE_SINGLE_CONTEXT => ch::PART_CONTEXT,
        ch::WAVE_BODY | ch::WAVE_REDERIVE | ch::WAVE_SINGLE_BODY | ch::WAVE_RANK_BODY | ch::WAVE_SINGLE_RANK_BODY => ch::PART_BODY,
        ch::WAVE_RANK | ch::WAVE_SINGLE_RANK => ch::PART_RANK,
        _ => ch::PART_RULE,
    }
}

/// Whether step `st` ends its chain (a head, or a recheck's check).
pub fn is_end(st: &Step) -> bool {
    matches!(st.op, ch::OP_HEAD | ch::OP_CHECK)
}

/// The kernel that owns a tuple whose step is `st`: its step's, but a chain's end is `filter`'s, which moves it into
/// the ends frame. So `head` runs once a run, over the ends frame, its set holding the run's rows.
pub fn owner(st: &Step) -> u32 {
    if is_end(st) { K_FILTER } else { kernel_of(st.op) }
}

/// Whether a head step's relation is counted (`chains::COUNTED`).
pub fn counted(st: &Step) -> bool {
    st.wh & ch::COUNTED != 0
}

/// Whether a head step is an aggregate's `group` (R14, S4): a `count` or `sum` body's head `G(X, w)` (`chains::
/// HEAD_AGG_SHIFT`, its operator), whose rows are a group's value, `X` its key and `w` each binding's weight (1, or
/// the summed value). Its derivations claim an entry by `X` and sum `sign · w`; a changed group writes `−(X, v0)` and
/// `+(X, v1)`, each where it is not 0 (`G` holds no 0: the probe's empty cell reads it).
pub fn grouped(st: &Step) -> bool {
    st.op == ch::OP_HEAD && matches!((st.wh & ch::HEAD_AGG_MASK) >> ch::HEAD_AGG_SHIFT, ch::AGG_COUNT | ch::AGG_SUM)
}

/// Chain `x`'s wave (`chains::WAVE_*`).
pub fn wave_of(chb: &[u8], x: u32) -> u32 {
    word::<u32>(chb, ch::chain_at(chb, x as usize) + 20)
}

/// Whether tuple `t`'s step `st` reads its document (R14, S4d): a single-file chain's step but one on a relation (a
/// context's `C`, an aggregate's `G`), which reads a trace state as a cross-file step does.
pub fn view_step(chb: &[u8], t: &[u32], st: &Step) -> bool {
    ch::single_wave(wave_of(chb, t[T_CHAIN])) && !(matches!(st.op, ch::OP_SOURCE | ch::OP_JOIN | ch::OP_SEMI | ch::OP_ANTI | ch::OP_COUNT) && st.view() == ch::WHERE_TRACE)
}

/// The step of chain `x` that adds frame column `f`.
pub fn adder(chb: &[u8], x: u32, f: u32) -> Step {
    let mut p = 0;
    loop {
        let st = step_of(chb, x, p).expect("a frame column some step added");
        if st.adds == f {
            return st;
        }
        p += 1;
    }
}

// ---- the relations bound -------------------------------------------------------------------------------------------

/// The relations a relations block binds.
pub fn rels_len(rels: &[u8]) -> usize {
    word::<u32>(rels, RL_N_AT) as usize
}

/// Entry `e`'s word `w`.
pub fn rel(rels: &[u8], e: usize, w: usize) -> u32 {
    word::<u32>(rels, RL_AT + 4 * (RL_WORDS * e + w))
}

/// The entry bound to relation `sym` (a symbol: 0, none).
pub fn rel_find(rels: &[u8], sym: u32) -> Option<usize> {
    (0..rels_len(rels)).find(|&e| sym != 0 && rel(rels, e, RL_SYM) == sym)
}

/// Entry `e` written (the host's binding: tests and the run's).
pub fn put_rel(rels: &mut [u8], e: usize, words: [u32; RL_WORDS]) {
    for (w, v) in words.into_iter().enumerate() {
        set_word::<u32>(rels, RL_AT + 4 * (RL_WORDS * e + w), v);
    }
}

/// What a tuple's reads need: the chain block, the launch's table, the docs block and the relations bound; and in a
/// run with a recursive component (Δfix's rounds), the round's words and its group's runs.
#[derive(Clone, Copy)]
pub struct Env<'c> {
    pub chb: &'c [u8],
    pub table: &'c Table<'c>,
    pub docs: &'c [u8],
    pub rels: &'c [u8],
    pub fix: Fix<'c>,
    /// The run's value room (`SRC_VALUE`'s values), and the atoms (a `map`'s text arguments; empty elsewhere).
    pub vals: &'c [u8],
    pub atoms: &'c [u8],
}

/// A run's rounds, as a launch reads them (the candidates' words, `CD_ROUND_AT`): the round under way (0: a run of no
/// rounds), its phase and the level its removal decides, the component's group, each of its outputs' round source
/// (`LO..N` of its runs) and its runs; the candidates and the component's map (which kept rows are present); and the
/// pass the launch runs (its seed's mode).
#[derive(Clone, Copy)]
pub struct Fix<'c> {
    pub round: u32,
    pub phase: u32,
    pub level: u32,
    pub group: u32,
    pub range: [(u32, u32); OUTS],
    /// Each output's rows ending its round's rows that are risen rows' +1s (`CD_UP_AT`).
    pub up: [u32; OUTS],
    pub runs: [&'c [u8]; OUTS],
    pub cands: &'c [u8],
    pub map: &'c [u8],
    pub pass: u32,
}

impl<'c> Fix<'c> {
    /// No rounds: a single-file wave's, a retraction's.
    pub const NONE: Fix<'static> = Fix { round: 0, phase: PH_ADDS, level: 0, group: 0, range: [(0, 0); OUTS], up: [0; OUTS], runs: [&[]; OUTS], cands: &[], map: &[], pass: 0 };

    /// The rounds' words in `cands`, the group's runs `runs`, the component's map `map`, for a pass of mode `pass`.
    pub fn of(cands: &'c [u8], group: u32, runs: [&'c [u8]; OUTS], map: &'c [u8], pass: u32) -> Fix<'c> {
        Fix { cands, map, pass, ..Fix::bare(cands, group, runs) }
    }

    /// The rounds' words alone, for a launch that writes the candidates (its map unread).
    pub fn bare(cands: &[u8], group: u32, runs: [&'c [u8]; OUTS]) -> Fix<'c> {
        let range = core::array::from_fn(|k| (word::<u32>(cands, CD_FIX_AT + 8 * k), word::<u32>(cands, CD_FIX_AT + 8 * k + 4)));
        let w = |at: usize| word::<u32>(cands, at);
        let up = core::array::from_fn(|k| w(CD_UP_AT + 4 * k));
        Fix { round: w(CD_ROUND_AT), phase: w(CD_PHASE_AT), level: w(CD_LEVEL_AT), group, range, up, runs, cands: &[], map: &[], pass: MODE_TERMS }
    }

    /// Output `k`'s runs, when begun (a block no head has written yet holds nothing).
    pub fn runs(&self, k: usize) -> Option<Runs<'c>> {
        Runs::of(self.runs[k])
    }

    /// Whether the pass reads the inputs' changes: a run's first (and every pass of a run of no rounds), and the adds'
    /// first round's (`PH_READD`). Any other round reads its component's change alone.
    pub fn inputs(&self) -> bool {
        self.round <= 1 || self.phase == PH_READD
    }

    /// Whether a tuple of sign `sign` from an input's change runs in this pass, in a chain whose head is the
    /// component's set head (`own`) or another's. A component's set head takes the rows gone in the first round
    /// (its removal's candidates) and the rows added in the adds' first: a row added while the removal is under way
    /// would hide a row gone for now that it derives. Any other head takes both in the first round.
    pub fn wants(&self, sign: i32, own: bool) -> bool {
        match (self.round, own) {
            (0, _) => true,
            (1, false) => true,
            (1, true) if self.phase == PH_REMOVE => sign < 0,
            (1, true) => true,
            (_, true) => self.phase == PH_READD && sign > 0,
            (_, false) => false,
        }
    }

    /// Whether the pass is a removal round's check: its component's reads capped at the level it decides (its rows
    /// below it, and those at it that are not the round's candidates).
    pub fn capped(&self) -> bool {
        self.pass == MODE_LEVEL && self.phase == PH_REMOVE
    }

    /// Whether the pass is a removal round's terms: they find the readers of the rows gone or risen, through the
    /// derivations the before state held. A row the run added there is a risen row's new level, which no such
    /// derivation read: none is a source and none a step's match, and a row risen in this round is read at its old
    /// level, as a row gone in it is (`Env::present`).
    pub fn removing(&self) -> bool {
        self.pass == MODE_TERMS && self.phase == PH_REMOVE && self.round != 0
    }

    /// Output `k`'s round's rows a round's source reads (`LO..N`, less the risen rows' +1s ending them in a removal).
    pub fn source(&self, k: usize) -> (u32, u32) {
        let (lo, n) = self.range[k];
        (lo, if self.removing() { n - self.up[k] } else { n })
    }
}

/// Step `st`'s probe's narrowing for tuple `t` (`State::matching_within`, an inclusive range of a column; the device's
/// `wv_within`): in a removal round's check, the component's relation `e` (its rounds' output `own`) to its level column
/// (its last) at most the level decided; else a range probe's (R14, `chains::range_of`), the range its filter's
/// comparison leaves the column it binds, the filter's other term read for `t`. None elsewhere. (The planner ranges no
/// read of a rule's own recursive part, so the two never meet: the cap would win.)
fn within(env: &Env<'_>, t: &[u32], st: &Step, e: usize, own: Option<u32>) -> Option<(ColumnIndex, i64, i64)> {
    if own.is_some() && env.fix.capped() {
        return Some((ColumnIndex::new(rel(env.rels, e, RL_ARITY) as u16 - 1), i64::MIN, i64::from(env.fix.level)));
    }
    let (q, j, c) = ch::range_of(env.chb, st.s)?;
    let tc = env.probe_col(e, c as usize)?;
    let f = Step::at(env.chb, q);
    let v = xknown(env, t, &f, 1 - j as usize).expect("a range's bound term");
    let (lo, hi) = range_bounds(f.wh & 0xFF, j == 0, v);
    Some((ColumnIndex::new(tc as u16), lo, hi))
}

/// The inclusive range of the values `x` for which comparison `code` (`<`, `<=`, `>`, `>=`: `compare`'s 2 to 5) holds,
/// `x code v` when `first`, else `v code x`; empty (`lo > hi`) when none does. `compare` is the meaning: a signed order.
pub const fn range_bounds(code: u32, first: bool, v: i64) -> (i64, i64) {
    // `v < x` is `x > v`: the converse.
    let code = if first {
        code
    } else {
        match code {
            2 => 4,
            3 => 5,
            4 => 2,
            _ => 3,
        }
    };
    match code {
        2 if v == i64::MIN => (i64::MAX, i64::MIN),
        2 => (i64::MIN, v - 1),
        3 => (i64::MIN, v),
        4 if v == i64::MAX => (i64::MAX, i64::MIN),
        4 => (v + 1, i64::MAX),
        _ => (v, i64::MAX),
    }
}

impl<'c> Env<'c> {
    pub fn new(chb: &'c [u8], table: &'c Table<'c>, docs: &'c [u8], rels: &'c [u8], fix: Fix<'c>, vals: &'c [u8]) -> Env<'c> {
        Env { chb, table, docs, rels, fix, vals, atoms: &[] }
    }

    /// Document `k` of the run, its value room the run's.
    pub fn doc(&self, k: usize) -> Doc<'c> {
        doc_at(self.table, self.docs, k, self.vals)
    }

    /// Single-file tuple `t`'s document, the rows of its steps on relations read through `rows` (R14, S4d: `xvalue_at`
    /// of the tuple).
    pub fn tdoc<'a>(&'a self, t: &[u32], rows: &'a dyn Fn(u32) -> i64) -> Doc<'a> {
        Doc { rows: Some(rows), ..self.doc(t[T_DOC] as usize) }
    }

    /// Entry `e`'s output in the component's group, when it is the run's own (an output a chain reads: a recursive
    /// component's relation).
    pub fn own(&self, e: usize) -> Option<usize> {
        let out = rel(self.rels, e, RL_OUT);
        (out != NONE32 && out / OUTS as u32 == self.fix.group).then_some(out as usize % OUTS)
    }

    /// Entry `e`'s output in the component's group when a run of rounds reads its kept rows only where present (a
    /// levelled output's).
    fn rounds_own(&self, e: usize) -> Option<u32> {
        self.own(e).map(|k| k as u32).filter(|&k| self.fix.round != 0 && levelled(self.rels, self.fix.group * OUTS as u32 + k))
    }

    /// Whether row `id` of the component's relation `e` (its output `k`), in its kept state `s`, is present: no round
    /// wrote its key (a row gone for now, risen, or levelled again, which a round's source reads), and in a removal
    /// round's check, its level is at most the level decided and, at it, it is no candidate (0364's cap: a row at the
    /// level that is none of its round's candidates keeps the derivation from below that gave it its level, so a check
    /// that reads it derives the next level at most). With `gone`, a row this round's source holds gone (`LO..N`, −1),
    /// or, in a removal round's terms, risen, is present too: a step past a gone row's source in key order joins the
    /// before state (0328 §3), so a derivation of two rows gone in one round is lost by the term whose source is the
    /// first.
    fn present(&self, e: usize, k: u32, s: &View<'_>, id: RowId, gone: bool) -> bool {
        let arity = rel(self.rels, e, RL_ARITY) as usize - 1;
        let at = self.fix.capped() && Read::get(s, id, ColumnIndex::new(arity as u16)) == i64::from(self.fix.level);
        if self.fix.capped() && Read::get(s, id, ColumnIndex::new(arity as u16)) > i64::from(self.fix.level) {
            return false;
        }
        let mut key = [0i64; ch::MAX_ARITY];
        for (c, v) in key.iter_mut().enumerate().take(arity) {
            *v = self.cell(e, s, id, c);
        }
        match map_slot(self, k, &key[..arity]) {
            Ok((_, x)) if x & MAP_CAND != 0 => !at,
            Ok((_, x)) => {
                let (place, (lo, n)) = ((x & MAP_PLACE) - 1, self.fix.range[k as usize]);
                gone && (lo..n).contains(&place) && (self.fix.removing() || self.fix.runs(k as usize).is_some_and(|r| r.diff(place as usize) < 0))
            }
            Err(_) => true,
        }
    }

    /// Entry `e`'s head on `side` (a change's: its after state for a row added, `sign` > 0, its before state for one
    /// gone). A component's relation is read at its kept state (the rows of it present, `present`), its rows this run
    /// wrote only as a round's source. In a pass that reads no input's change every other relation is at its after
    /// state: a round's terms are those over the component's change alone.
    fn head(&self, e: usize, side: u32, sign: i32) -> u32 {
        if rel(self.rels, e, RL_OUT) != NONE32 {
            return rel(self.rels, e, RL_BEFORE);
        }
        if !self.fix.inputs() {
            return rel(self.rels, e, RL_AFTER);
        }
        match side {
            ch::SIDE_AFTER | ch::SIDE_KEPT => rel(self.rels, e, RL_AFTER),
            ch::SIDE_BEFORE => rel(self.rels, e, RL_BEFORE),
            _ if sign > 0 => rel(self.rels, e, RL_AFTER),
            _ => rel(self.rels, e, RL_BEFORE),
        }
    }

    /// Entry `e`'s state at `head`, its layers reached by reference (`None`: the empty state).
    fn state(&self, e: usize, head: u32) -> Option<View<'c>> {
        (head != NONE32).then(|| View::chain(self.table, Some(head), rel(self.rels, e, RL_ARITY) as usize).expect("a bound relation's state, its layers reached by reference"))
    }

    /// The trace column relation `e`'s column `c` is read from (`None`: the document set's module, read where its
    /// symbols lie).
    fn probe_col(&self, e: usize, c: usize) -> Option<usize> {
        if rel(self.rels, e, RL_KIND) != KIND_DOCS {
            return Some(c);
        }
        match c {
            0 => Some(0),
            1 => Some(DOC_PATH_COL),
            _ => None,
        }
    }

    /// Column `c` of row `id` of relation `e`'s state `s`.
    fn cell(&self, e: usize, s: &View<'_>, id: RowId, c: usize) -> i64 {
        match self.probe_col(e, c) {
            Some(tc) => Read::get(s, id, ColumnIndex::new(tc as u16)),
            None => self.doc_module(e, s, id),
        }
    }

    /// A document set row's module symbol: its symbols blob found by its name where the blobs' rows lie, read there.
    fn doc_module(&self, e: usize, s: &View<'_>, id: RowId) -> i64 {
        let blobs = View::chain(self.table, Some(rel(self.rels, e, RL_BLOBS)), crate::k0::BLOB_ARITY).expect("the blobs' rows, their layers reached by reference");
        let w = core::array::from_fn(|k| Read::get(s, id, ColumnIndex::new((DOC_SYMS_COL + k) as u16)));
        let (b, at, len) = crate::k0::blob_at(&blobs, w).expect("a document's symbols blob, named by the blobs' rows");
        let syms = self.table.block(b).expect("a symbols block, reached by reference");
        i64::from(crate::intern::doc_syms(&syms[at as usize..(at + len) as usize]).1)
    }
}

// ---- reads of a tuple ----------------------------------------------------------------------------------------------

/// The value at location `l` for a tuple of columns `cols` in document `d`: a view's cell at the node its frame column
/// holds (`doc`'s, the document's row), or the document.
pub fn value_at(chb: &[u8], d: &Doc<'_>, cols: &[u32], l: u32) -> i64 {
    let (f, src, c) = (ch::loc_fcol(l), ch::loc_src(l), ch::loc_col(l));
    if src == SRC_DOC {
        return d.module;
    }
    if src == SRC_VALUE {
        return vl_value(d.vals, cols[f as usize] as usize);
    }
    if src == ch::SRC_COUNT {
        return i64::from(cols[f as usize]);
    }
    if src == ch::SRC_TRACE {
        return (d.rows.expect("a relation's row read where its tuple is known"))(l);
    }
    assert!(src < ch::VIEWS as u32, "a single-file location in a view");
    let n = if src == VIEW_DOC || f == FCOL_NONE { 0 } else { cols[f as usize] as usize };
    d.cell(chb, src, n, c as usize)
}

/// The known value of a step's column `i` (one it reads, a constant), if any.
fn known(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step, i: usize) -> Option<i64> {
    match st.col(chb, i) {
        (ch::TAG_READ, l, _) => Some(value_at(chb, d, cols, l)),
        (ch::TAG_SYM | ch::TAG_NUM, _, v) => Some(v),
        _ => None,
    }
}

/// The value at location `l` for cross-file tuple `t`: the cell of the row its frame column holds, in the state the
/// step that added the column read (a change's by the tuple's sign; a negation's change, whose sign is its key's
/// flip, the other).
pub fn xvalue_at(env: &Env<'_>, t: &[u32], l: u32) -> i64 {
    let (f, c) = (ch::loc_fcol(l), ch::loc_col(l) as usize);
    // A single-file tuple's location in its document (a view's cell, the document, a value): its document's (S4d).
    if ch::loc_src(l) != ch::SRC_TRACE && ch::single_wave(wave_of(env.chb, t[T_CHAIN])) {
        let cols = &t[T_COLS..T_COLS + word::<u32>(env.chb, ch::CH_WIDEST_AT) as usize];
        return value_at(env.chb, &env.doc(t[T_DOC] as usize), cols, l);
    }
    if ch::loc_src(l) == SRC_VALUE {
        return vl_value(env.vals, t[T_COLS + f as usize] as usize);
    }
    if ch::loc_src(l) == ch::SRC_COUNT {
        return i64::from(t[T_COLS + f as usize]);
    }
    let st = adder(env.chb, t[T_CHAIN], f);
    let e = rel_find(env.rels, st.rel).expect("a relation the run binds");
    // A round's source row: a place in its output's runs.
    if st.side() == ch::SIDE_CHANGE
        && let Some(k) = env.own(e)
    {
        return env.fix.runs(k).expect("a round's rows, written").get(t[T_COLS + f as usize] as usize, c);
    }
    // A row the run added, found by a pattern index: a place in its output's runs.
    let id = t[T_COLS + f as usize];
    if id & RUN_ROW != 0
        && let Some(k) = env.rounds_own(e)
    {
        return env.fix.runs(k as usize).expect("a run's rows, written").get((id & !RUN_ROW) as usize, c);
    }
    let sign = if st.side() == ch::SIDE_CHANGE && st.neg() { -(t[T_SIGN] as i32) } else { t[T_SIGN] as i32 };
    // The empty cell (R14, S4): its value 0; its key, its change's row's, in the state that holds that row (the cell's
    // change has the row's opposite sign). A key the probe bound is read where it was bound, never here.
    if st.wh & ch::WH_EMPTY != 0 && id & EMPTY_ROW != 0 {
        if c == st.arity - 1 {
            return 0;
        }
        assert_ne!(id, EMPTY_NONE, "an empty cell's key read where its probe bound it");
        let s = env.state(e, env.head(e, st.side(), -sign)).expect("a change row's state");
        return env.cell(e, &s, RowId::new(id & !EMPTY_ROW), c);
    }
    let s = env.state(e, env.head(e, st.side(), sign)).expect("a row's state");
    env.cell(e, &s, RowId::new(id), c)
}

/// The known value of a cross-file step's column `i` for tuple `t`, if any.
fn xknown(env: &Env<'_>, t: &[u32], st: &Step, i: usize) -> Option<i64> {
    match st.col(env.chb, i) {
        (ch::TAG_READ, l, _) => Some(xvalue_at(env, t, l)),
        (ch::TAG_SYM | ch::TAG_NUM, _, v) => Some(v),
        _ => None,
    }
}

/// Each node of the view step `st`'s view whose row agrees with its known columns and its columns tested against its
/// own row, in node order, until `f` says stop: the view probed as `tape::TapeView` probes (a bound node read where
/// it lies, a bound parent's children walked, else every node).
pub fn each_match(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step, f: &mut dyn FnMut(usize) -> bool) {
    let v = st.view();
    if known(chb, d, cols, st, 0).is_some_and(|x| x != d.module) {
        return;
    }
    let len = d.t.len();
    let fits = |n: usize| {
        d.live(v, n)
            && (0..st.arity).all(|i| match st.col(chb, i) {
                (ch::TAG_SAME, l, _) => d.cell(chb, v, n, i) == d.cell(chb, v, n, ch::loc_col(l) as usize),
                _ => known(chb, d, cols, st, i).is_none_or(|k| d.cell(chb, v, n, i) == k),
            })
    };
    let node = if v == VIEW_DOC { None } else { known(chb, d, cols, st, VIEW_NODE_COL[v as usize] as usize) };
    if v == VIEW_DOC {
        if fits(0) {
            f(0);
        }
    } else if let Some(n) = node {
        if let Ok(n) = usize::try_from(n)
            && n < len
            && fits(n)
        {
            f(n);
        }
    } else if let (Some(p), 2 | 3) = (known(chb, d, cols, st, 1), v) {
        if let Ok(p) = usize::try_from(p)
            && p < len
        {
            for n in d.t.children(p) {
                if fits(n) && !f(n) {
                    return;
                }
            }
        }
    } else {
        for n in 0..len {
            if fits(n) && !f(n) {
                return;
            }
        }
    }
}

/// An upper bound on `each_match`'s matches, from the tape's links alone (no node's cells read): a document's row
/// one; a known node's one (none past the tape); a known parent's children, its child links followed (a view of a
/// node's children, 2 or 3); else every node of the document, what the walk reads.
pub fn match_bound(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step) -> u32 {
    let v = st.view();
    if known(chb, d, cols, st, 0).is_some_and(|x| x != d.module) {
        return 0;
    }
    let len = d.t.len();
    let inside = |x: i64| usize::try_from(x).ok().filter(|&x| x < len);
    if v == VIEW_DOC {
        return 1;
    }
    if let Some(n) = known(chb, d, cols, st, VIEW_NODE_COL[v as usize] as usize) {
        return u32::from(inside(n).is_some());
    }
    if let (Some(p), 2 | 3) = (known(chb, d, cols, st, 1), v) {
        return inside(p).map_or(0, |p| d.t.children(p).count() as u32);
    }
    len as u32
}

/// Each row of the cross-file step `st`'s relation that agrees with its known columns for tuple `t` and with its
/// columns tested against its own row, with its sign, until `f` says stop: on its side, a probe of the state by the
/// known columns a trace column holds; on its change, each row added (+1) then each gone (−1).
pub fn each_xmatch(env: &Env<'_>, t: &[u32], st: &Step, f: &mut dyn FnMut(u32, i32) -> bool) {
    each_xmatch_on(env, t, st, st.side(), f);
}

/// A rank's count (S5, `OP_COUNT`) for tuple `t`: the rows of `K`'s after state (one folded layer, its rows in its
/// canonical order, each live) whose first columns are its entries' values but the last (`X'`) and whose next (`i`)
/// holds its comparison against the last's (`j`), `[lo, hi]` the comparison's range (`range_bounds`). The rows are
/// narrowed a column at a time: within the rows that agree on the columns before, two binary searches of column `c`
/// for `X'`'s value there, then two of `i`'s for the range. Each entry's value is read once, and each search reads
/// one cell a row it reads, in place (each row walked): O(|X'| log k) for k rows.
pub fn rank_count(env: &Env<'_>, t: &[u32], st: &Step) -> u32 {
    let Some(e) = rel_find(env.rels, st.rel) else { return 0 };
    let Some(s) = env.state(e, rel(env.rels, e, RL_AFTER)) else { return 0 };
    let nk = st.arity - 1;
    let cmp = (st.wh & ch::WH_COUNT_MASK) >> ch::WH_COUNT_SHIFT;
    let (lo, hi) = range_bounds(cmp & ch::RK_CODE_MASK, cmp & ch::RK_FIRST != 0, xknown(env, t, st, nk).expect("a count's entries known"));
    if lo > hi {
        return 0;
    }
    // The first row of `a..b` whose column `c` is at or past `v` (`past`: past it); the rows of `a..b` agree on the
    // columns before `c`, so they lie in `c`'s order.
    let first = |a: u32, b: u32, c: usize, v: i64, past: bool| {
        let (mut a, mut b) = (a, b);
        while a < b {
            let mid = a + (b - a) / 2;
            env.table.walk(1);
            let id = RowId::new(mid);
            debug_assert!(Read::live(&s, id), "a folded layer's rows, each live");
            let x = env.cell(e, &s, id, c);
            if if past { x <= v } else { x < v } { a = mid + 1 } else { b = mid }
        }
        a
    };
    let (mut a, mut b) = (0u32, Read::end(&s).get());
    for c in 0..nk {
        let v = xknown(env, t, st, c).expect("a count's entries known");
        a = first(a, b, c, v, false);
        b = first(a, b, c, v, true);
        if a == b {
            return 0;
        }
    }
    first(a, b, nk, hi, true) - first(a, b, nk, lo, false)
}

/// Whether a row of `st`'s relation on side `side` matches tuple `t`.
fn xexists(env: &Env<'_>, t: &[u32], st: &Step, side: u32) -> bool {
    let mut found = false;
    each_xmatch_on(env, t, st, side, &mut |_, _| {
        found = true;
        false
    });
    found
}

/// Step `st`'s known columns for tuple `t` over relation `e`, and its probe: its first two known columns that lie in
/// the trace, as the device probes (`wv_xprobe`); the rest by `fits`.
struct XKey {
    kv: [Option<i64>; ch::MAX_ARITY],
    pc: [ColumnIndex; ch::MAX_ARITY],
    pv: [i64; ch::MAX_ARITY],
    n: usize,
}

/// Step `st`'s known columns for tuple `t` (`xknown`), those it reads from frame column `unknown` left unknown (a group's
/// member's before the group: its join's column is not written yet; `NONE32`, none).
fn kv_of(env: &Env<'_>, t: &[u32], st: &Step, unknown: u32) -> [Option<i64>; ch::MAX_ARITY] {
    core::array::from_fn(|i| match (i < st.arity).then(|| st.col(env.chb, i)) {
        Some((ch::TAG_READ, l, _)) if ch::loc_fcol(l) == unknown => None,
        Some(_) => xknown(env, t, st, i),
        None => None,
    })
}

fn xkey(env: &Env<'_>, st: &Step, e: usize, kv: [Option<i64>; ch::MAX_ARITY]) -> XKey {
    let mut k = XKey { kv, pc: [ColumnIndex::new(0); ch::MAX_ARITY], pv: [0i64; ch::MAX_ARITY], n: 0 };
    for i in 0..st.arity {
        if let (Some(v), Some(tc), true) = (k.kv[i], env.probe_col(e, i), k.n < 2) {
            (k.pc[k.n], k.pv[k.n]) = (ColumnIndex::new(tc as u16), v);
            k.n += 1;
        }
    }
    k
}

/// `each_xmatch` on side `side`.
fn each_xmatch_on(env: &Env<'_>, t: &[u32], st: &Step, side: u32, f: &mut dyn FnMut(u32, i32) -> bool) {
    each_xmatch_kv(env, t, st, side, kv_of(env, t, st, NONE32), f);
}

/// `each_xmatch_on` with its known columns `kv` (`kv_of`, or a group's: §5a); an aggregate's probe of its `G` with its
/// empty cell (`each_ematch`).
fn each_xmatch_kv(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY], f: &mut dyn FnMut(u32, i32) -> bool) {
    if st.wh & ch::WH_EMPTY != 0 {
        each_ematch(env, t, st, side, kv, f);
    } else {
        each_row_match(env, t, st, side, kv, f);
    }
}

/// Whether relation `e`'s state at `head` holds a row whose first `n` columns are `key`: one probe by them.
fn holds_key(env: &Env<'_>, e: usize, head: u32, key: &[i64]) -> bool {
    let Some(s) = env.state(e, head) else { return false };
    let cols: [ColumnIndex; ch::MAX_ARITY] = core::array::from_fn(|c| ColumnIndex::new(c as u16));
    Read::matching(&s, &cols[..key.len()], key).next().is_some()
}

/// `each_xmatch_kv` for an aggregate's probe of its `G` (R14, S4: `WH_EMPTY`, a `count` or `sum` probed by every
/// shared variable), whose group with no row reads as one row of 0. On a side: the rows that fit, then the empty cell
/// (`EMPTY_NONE`) when the state holds no row of the key (the kept side: neither state) and 0 fits the value. On the
/// change: each row added or gone whose key fits, itself where its value fits, and the empty cell's change beside it
/// where the other state holds no row of its key and 0 fits (`id | EMPTY_ROW`, the opposite sign). So `G` stores no
/// row of 0, and a term sees the probe's answer change as it does. One probe of the other state a change row.
fn each_ematch(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY], f: &mut dyn FnMut(u32, i32) -> bool) {
    let Some(e) = rel_find(env.rels, st.rel) else { return };
    let vc = st.arity - 1;
    let zero = kv[vc].is_none_or(|v| v == 0);
    if side != ch::SIDE_CHANGE {
        let mut go = true;
        each_row_match(env, t, st, side, kv, &mut |id, sign| {
            go = f(id, sign);
            go
        });
        if !go || !zero {
            return;
        }
        let key: [i64; ch::MAX_ARITY] = core::array::from_fn(|c| kv[c].unwrap_or(0));
        let empty = if side == ch::SIDE_KEPT {
            !holds_key(env, e, env.head(e, ch::SIDE_BEFORE, 1), &key[..vc]) && !holds_key(env, e, env.head(e, ch::SIDE_AFTER, 1), &key[..vc])
        } else {
            !holds_key(env, e, env.head(e, side, t[T_SIGN] as i32), &key[..vc])
        };
        if empty {
            f(EMPTY_NONE, 1);
        }
        return;
    }
    let mut kx = kv;
    kx[vc] = None;
    each_row_match(env, t, st, side, kx, &mut |id, sign| {
        let s = env.state(e, env.head(e, side, sign)).expect("a change row's state");
        let key: [i64; ch::MAX_ARITY] = core::array::from_fn(|c| if c < vc { env.cell(e, &s, RowId::new(id), c) } else { 0 });
        if kv[vc].is_none_or(|v| v == env.cell(e, &s, RowId::new(id), vc)) && !f(id, sign) {
            return false;
        }
        if zero && !holds_key(env, e, env.head(e, side, -sign), &key[..vc]) {
            assert_eq!(id & (EMPTY_ROW | RUN_ROW), 0, "a trace's row id below the empty cell's bit");
            return f(id | EMPTY_ROW, -sign);
        }
        true
    });
}

/// `each_xmatch_kv`'s rows: no empty cell.
fn each_row_match(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY], f: &mut dyn FnMut(u32, i32) -> bool) {
    let Some(e) = rel_find(env.rels, st.rel) else { return };
    let XKey { kv, pc, pv, n } = xkey(env, st, e, kv);
    let fits = |s: &View<'_>, id: RowId| {
        (0..st.arity).all(|i| match st.col(env.chb, i) {
            (ch::TAG_SAME, l, _) => env.cell(e, s, id, i) == env.cell(e, s, id, ch::loc_col(l) as usize),
            _ => kv[i].is_none_or(|k| env.cell(e, s, id, i) == k),
        })
    };
    if side == ch::SIDE_CHANGE {
        // A component's change is the round's rows (`LO..N` of its runs); after the first round, any other's is none.
        if let Some(k) = env.own(e) {
            let (lo, n) = env.fix.source(k);
            let Some(r) = env.fix.runs(k).filter(|_| lo < n) else { return };
            let rfits = |i: usize| {
                (0..st.arity).all(|c| match st.col(env.chb, c) {
                    (ch::TAG_SAME, l, _) => r.get(i, c) == r.get(i, ch::loc_col(l) as usize),
                    _ => kv[c].is_none_or(|k| r.get(i, c) == k),
                })
            };
            for i in lo as usize..n as usize {
                env.table.walk(1);
                if rfits(i) && !f(i as u32, r.diff(i)) {
                    return;
                }
            }
            return;
        }
        if !env.fix.inputs() {
            return;
        }
    }
    if side != ch::SIDE_CHANGE {
        let own = env.rounds_own(e);
        let Some(s) = env.state(e, env.head(e, side, t[T_SIGN] as i32)) else {
            // No kept rows: a component's are the run's alone.
            if let Some(k) = own {
                each_run_match(env, k, st, &kv, f);
            }
            return;
        };
        // A step past a gone row's source joins the before state: a component's rows this round's source holds gone too.
        let gone = side == ch::SIDE_SIGNED && (t[T_SIGN] as i32) < 0;
        // The kept rows: the after state's, live in the before state too.
        let before = if side == ch::SIDE_KEPT { Some(env.state(e, rel(env.rels, e, RL_BEFORE))) } else { None };
        // No before state: no row is kept, none probed (as the device: `wv_xwalk`).
        if matches!(before, Some(None)) {
            return;
        }
        let kept = |id: RowId| match &before {
            None => true,
            Some(None) => false,
            Some(Some(b)) => id < Read::end(b) && Read::live(b, id),
        };
        for id in s.state().matching_within(&pc[..n], &pv[..n], within(env, t, st, e, own)) {
            if kept(id) && fits(&s, id) && own.is_none_or(|k| env.present(e, k, &s, id, gone)) && !f(id.get(), 1) {
                return;
            }
        }
        // A component's rows the run added: its pattern's bucket walked (each a place in its runs, `RUN_ROW` marked).
        if let Some(k) = own {
            each_run_match(env, k, st, &kv, f);
        }
        return;
    }
    // The change walked as the device walks it (`wv_xwalk`, which also leaves out a sign no pass takes), each row it
    // examines counted (P1's touched rows): the
    // after state's ids past the before state's end (+1); then each member above the before state, its kills (a
    // layer's) or its pairs gone (a delta's, each found in the state below it by a probe of its whole row), or, when
    // the after state's members do not reach the before state's head, the before state's ids walked (−1).
    let (bh, ah) = (rel(env.rels, e, RL_BEFORE), rel(env.rels, e, RL_AFTER));
    let (before, after) = (env.state(e, bh), env.state(e, ah));
    // Each sign only in the passes that take it (`Fix::wants`): none walked at all when neither does.
    let up = if st.neg() { -1 } else { 1 };
    let oc = own_set_chain(env, t[T_CHAIN]);
    let (adds, goes) = (env.fix.wants(up, oc), env.fix.wants(-up, oc));
    let Some(a) = after else {
        // Every row gone: a probe of no key, every row walked.
        if let Some(b) = before.filter(|_| goes) {
            for id in Read::matching(&b, &[], &[]) {
                if fits(&b, id) && !f(id.get(), -1) {
                    return;
                }
            }
        }
        return;
    };
    let bend = before.as_ref().map_or(0, |b| Read::end(b).get());
    for id in bend..if adds { Read::end(&a).get() } else { bend } {
        env.table.walk(1);
        let id = RowId::new(id);
        if Read::live(&a, id) && fits(&a, id) && !f(id.get(), 1) {
            return;
        }
    }
    let Some(b) = before.filter(|_| goes) else { return };
    let arity = rel(env.rels, e, RL_ARITY) as usize;
    let chain = |h: Option<u32>| rerail_blocks::layer::State::chain(env.table, h, arity).expect("a bound relation's state, its layers reached by reference");
    let sa = chain(Some(ah));
    let gone = |id: u32, below: Option<u32>| id < bend && chain(below).live(id) && fits(&b, RowId::new(id));
    if let Some(above) = sa.above(Some(&chain(Some(bh)))) {
        for &m in above.as_slice() {
            match sa.member(m) {
                rerail_blocks::layer::Member::Layer(l) => {
                    let below = l.below().map(|(b, _)| b);
                    for &id in l.kills() {
                        env.table.walk(1);
                        if gone(id, below) && !f(id, -1) {
                            return;
                        }
                    }
                }
                rerail_blocks::layer::Member::Delta(d) => {
                    let below = chain(d.below());
                    for i in 0..d.n() {
                        env.table.walk(1);
                        if !d.runs.first(i) || d.runs.net(i) >= 0 {
                            continue;
                        }
                        let cols: [ColumnIndex; ch::MAX_ARITY] = core::array::from_fn(|c| ColumnIndex::new(c as u16));
                        let key: [i64; ch::MAX_ARITY] = core::array::from_fn(|c| if c < arity { d.runs.get(i, c) } else { 0 });
                        let found = below.matching(&cols[..arity], &key[..arity]).map(RowId::get).find(|&id| (0..arity).all(|c| below.get(id, c) == key[c]));
                        if let Some(id) = found
                            && gone(id, d.below())
                            && !f(id, -1)
                        {
                            return;
                        }
                    }
                }
            }
        }
        return;
    }
    for id in 0..bend {
        env.table.walk(1);
        let id = RowId::new(id);
        if Read::live(&b, id) && !Read::live(&a, id) && fits(&b, id) && !f(id.get(), -1) {
            return;
        }
    }
}

/// Each row of output `k`'s runs that the run added (+1) and that agrees with step `st`'s known columns `kv` and its
/// repeats, found by its pattern's index (`px_*`: one bucket walked), until `f` says stop; in a removal round's check,
/// those at most the level decided (each final there: a row risen to it, or below); in a removal round's terms, none
/// (`Fix::removing`).
fn each_run_match(env: &Env<'_>, k: u32, st: &Step, kv: &[Option<i64>; ch::MAX_ARITY], f: &mut dyn FnMut(u32, i32) -> bool) {
    if env.fix.removing() {
        return;
    }
    let Some((r, b, nx)) = run_bucket(env, k, st, kv) else { return };
    let map = env.fix.map;
    let level = r.head.shape.arity() - 1;
    let fits = |i: usize| {
        (0..st.arity).all(|c| match st.col(env.chb, c) {
            (ch::TAG_SAME, l, _) => r.get(i, c) == r.get(i, ch::loc_col(l) as usize),
            _ => kv[c].is_none_or(|v| r.get(i, c) == v),
        })
    };
    let mut x = word::<u32>(map, b);
    while x != 0 {
        let i = (x - 1) as usize;
        // The bucket's rows of the key (its other keys are the table's load, not the run's rows).
        if (0..st.arity).all(|c| kv[c].is_none_or(|v| r.get(i, c) == v)) {
            env.table.walk(1);
        }
        let under = !env.fix.capped() || r.get(i, level) <= i64::from(env.fix.level);
        if r.diff(i) > 0 && under && fits(i) && !f(i as u32 | RUN_ROW, 1) {
            return;
        }
        x = word::<u32>(map, nx + 4 * i);
    }
}

/// Output `k`'s runs, and the byte of the bucket of its pattern's index (`px_*`) that holds step `st`'s key `kv`, with
/// where the index keeps each place's next (`None`: no index, or no pattern the run's terms probe).
fn run_bucket<'r>(env: &Env<'r>, k: u32, st: &Step, kv: &[Option<i64>; ch::MAX_ARITY]) -> Option<(Runs<'r>, usize, usize)> {
    let (map, cap) = (env.fix.map, word::<u32>(env.fix.cands, CD_MAPCAP_AT) as usize);
    let r = env.fix.runs(k as usize).filter(|_| cap != 0)?;
    let mask = known_mask(env.chb, st);
    let p = (0..word::<u32>(map, px_at(cap)) as usize).find(|&p| px_word(map, cap, p, PX_K) == k && px_word(map, cap, p, PX_MASK) == mask)?;
    let (nb, nx) = (px_word(map, cap, p, PX_NB), px_word(map, cap, p, PX_NEXT) as usize);
    let b = px_word(map, cap, p, PX_BUCKETS) as usize + 4 * (px_hash(k, mask, |c| kv[c].expect("a known column")) & (nb - 1)) as usize;
    Some((r, b, nx))
}

/// The places of the key in the bucket `each_run_match` walks: its links followed and its keys compared, as a hash
/// index's lookup compares them (the rows' signs, levels and repeats are the walk's: the bound's slack).
fn run_bound(env: &Env<'_>, k: u32, st: &Step, kv: &[Option<i64>; ch::MAX_ARITY]) -> u32 {
    if env.fix.removing() {
        return 0;
    }
    let Some((r, b, nx)) = run_bucket(env, k, st, kv) else { return 0 };
    let (map, mut x, mut n) = (env.fix.map, word::<u32>(env.fix.map, b), 0);
    while x != 0 {
        let i = (x - 1) as usize;
        n += u32::from((0..st.arity).all(|c| kv[c].is_none_or(|v| r.get(i, c) == v)));
        x = word::<u32>(map, nx + 4 * i);
    }
    n
}

/// An upper bound on `each_xmatch_on`'s matches for tuple `t` on side `side`, from the indexes and the change's
/// extents alone (the joins design pass's F6: a count phase counts each tuple's run, found through the index, and visits
/// no row; the write walks it once): the round's rows, a probe's runs (`View::matching_bound`) and the component's
/// bucket, the change's new ids and the members' kills or pairs above the before state (or its ids). A candidate the
/// walk turns down is the bound's slack: a hole of the frame.
fn xmatch_bound(env: &Env<'_>, t: &[u32], st: &Step, side: u32) -> u32 {
    xmatch_bound_kv(env, t, st, side, kv_of(env, t, st, NONE32))
}

/// `xmatch_bound` with its known columns `kv`; an aggregate's probe of its `G` (R14, S4: `WH_EMPTY`) one more on a side
/// (its empty cell), twice on the change (each row's empty cell beside it).
fn xmatch_bound_kv(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY]) -> u32 {
    let n = row_bound(env, t, st, side, kv);
    match (st.wh & ch::WH_EMPTY != 0, side == ch::SIDE_CHANGE) {
        (false, _) => n,
        (true, false) => n + 1,
        (true, true) => 2 * n,
    }
}

/// `xmatch_bound_kv`'s rows: no empty cell.
fn row_bound(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY]) -> u32 {
    let Some(e) = rel_find(env.rels, st.rel) else { return 0 };
    let XKey { kv, pc, pv, n } = xkey(env, st, e, kv);
    if side == ch::SIDE_CHANGE {
        if let Some(k) = env.own(e) {
            let (lo, n) = env.fix.source(k);
            return if env.fix.runs(k).is_some() && lo < n { n - lo } else { 0 };
        }
        if !env.fix.inputs() {
            return 0;
        }
    }
    if side != ch::SIDE_CHANGE {
        let own = env.rounds_own(e);
        let run = |k: Option<u32>| k.map_or(0, |k| run_bound(env, k, st, &kv));
        let Some(s) = env.state(e, env.head(e, side, t[T_SIGN] as i32)) else { return run(own) };
        if side == ch::SIDE_KEPT && env.state(e, rel(env.rels, e, RL_BEFORE)).is_none() {
            return 0;
        }
        return s.state().matching_bound_within(&pc[..n], &pv[..n], within(env, t, st, e, own)) + run(own);
    }
    let (bh, ah) = (rel(env.rels, e, RL_BEFORE), rel(env.rels, e, RL_AFTER));
    let (before, after) = (env.state(e, bh), env.state(e, ah));
    let up = if st.neg() { -1 } else { 1 };
    let oc = own_set_chain(env, t[T_CHAIN]);
    let (adds, goes) = (env.fix.wants(up, oc), env.fix.wants(-up, oc));
    let Some(a) = after else {
        return before.filter(|_| goes).map_or(0, |b| b.matching_bound(&[], &[]));
    };
    let bend = before.as_ref().map_or(0, |b| Read::end(b).get());
    let mut bound = if adds { Read::end(&a).get() - bend } else { 0 };
    if before.is_none() || !goes {
        return bound;
    }
    let arity = rel(env.rels, e, RL_ARITY) as usize;
    let chain = |h: Option<u32>| rerail_blocks::layer::State::chain(env.table, h, arity).expect("a bound relation's state, its layers reached by reference");
    let sa = chain(Some(ah));
    match sa.above(Some(&chain(Some(bh)))) {
        Some(above) => {
            for &m in above.as_slice() {
                bound += match sa.member(m) {
                    rerail_blocks::layer::Member::Layer(l) => l.kills().len() as u32,
                    rerail_blocks::layer::Member::Delta(d) => d.n() as u32,
                };
            }
        }
        None => bound += bend,
    }
    bound
}

/// Join `st` at position `p` of tuple `t`'s chain, and its group (§5a): the atom that proposes for `t`, the one of
/// fewest matches by what is bound before the group, each counted by its run's length (`xmatch_bound`: no row walked),
/// the join on a tie (`None`: the join); with that fewest, and the members probed. A member or a join of the run's own
/// relation proposes never: a row the run added is found by the run's pattern index, which holds its terms' patterns,
/// not a member's before the group.
fn proposer(env: &Env<'_>, t: &[u32], st: &Step, p: u32) -> (Option<Step>, u32, u32) {
    let mine = xmatch_bound(env, t, st, st.side());
    // An aggregate's probe of its `G` (its empty cell no row a member gives) neither proposes nor is proposed for.
    let own = |s: &Step| s.side() == ch::SIDE_CHANGE || s.wh & ch::WH_EMPTY != 0 || rel_find(env.rels, s.rel).is_none_or(|e| env.own(e).is_some());
    if st.op != ch::OP_JOIN || st.group() == 0 || own(st) {
        return (None, mine, 0);
    }
    let (mut best, mut probed) = ((None, mine), 0);
    for d in 0..8 {
        if st.group() >> d & 1 == 0 {
            continue;
        }
        let Some(m) = step_of(env.chb, t[T_CHAIN], p + 1 + d) else { break };
        if own(&m) {
            continue;
        }
        probed += 1;
        let n = xmatch_bound_kv(env, t, &m, m.side(), kv_of(env, t, &m, st.adds));
        if n < best.1 {
            best = (Some(m), n);
        }
    }
    (best.0, best.1, probed)
}

/// Each match of join `st` for tuple `t` proposed by its group's member `m` (§5a): `m`'s matches by what is bound
/// before the group walked, each setting the join's columns it binds from `m`'s row, and the join probed by its whole
/// key: its rows, each with its sign; until `f` says stop.
fn each_proposed(env: &Env<'_>, t: &[u32], st: &Step, m: &Step, f: &mut dyn FnMut(u32, i32) -> bool) {
    let Some(e) = rel_find(env.rels, m.rel) else { return };
    let Some(s) = env.state(e, env.head(e, m.side(), t[T_SIGN] as i32)) else { return };
    let mut go = true;
    each_xmatch_kv(env, t, m, m.side(), kv_of(env, t, m, st.adds), &mut |b, _| {
        let mut kv = kv_of(env, t, st, NONE32);
        for c in 0..m.arity {
            if let (ch::TAG_READ, l, _) = m.col(env.chb, c)
                && ch::loc_fcol(l) == st.adds
            {
                kv[ch::loc_col(l) as usize] = Some(env.cell(e, &s, RowId::new(b), c));
            }
        }
        each_xmatch_kv(env, t, st, st.side(), kv, &mut |id, sign| {
            go = f(id, sign);
            go
        });
        go
    });
}

/// The lowest row of relation `e`'s state at `head` that agrees with row `id` of its state at `mine` on negated step
/// `st`'s variables, and fits its constants and repeats (`None`: none, or the empty state): probed by its key, its
/// variables and its constants (a pattern of the chains'), its first two.
fn key_lowest(env: &Env<'_>, st: &Step, e: usize, mine: &View<'_>, id: RowId, head: u32) -> Option<RowId> {
    let s = env.state(e, head)?;
    let (mut pc, mut pv, mut n) = ([ColumnIndex::new(0); ch::MAX_ARITY], [0i64; ch::MAX_ARITY], 0usize);
    let mut vars = [false; ch::MAX_ARITY];
    for (i, var) in vars.iter_mut().enumerate().take(st.arity) {
        let (tag, _, v) = st.col(env.chb, i);
        *var = tag == ch::TAG_BIND;
        let key = match tag {
            ch::TAG_BIND => Some(env.cell(e, mine, id, i)),
            ch::TAG_SYM | ch::TAG_NUM => Some(v),
            _ => None,
        };
        // Its first two that lie in the trace, as the device probes (`wv_key_lowest`); the rest by `fits`.
        if let (Some(k), Some(tc), true) = (key, env.probe_col(e, i), n < 2) {
            (pc[n], pv[n]) = (ColumnIndex::new(tc as u16), k);
            n += 1;
        }
    }
    let fits = |r: RowId| {
        (0..st.arity).all(|i| match st.col(env.chb, i) {
            (ch::TAG_SAME, l, _) => env.cell(e, &s, r, i) == env.cell(e, &s, r, ch::loc_col(l) as usize),
            (ch::TAG_SYM | ch::TAG_NUM, _, v) => env.cell(e, &s, r, i) == v,
            _ => !vars[i] || env.cell(e, &s, r, i) == env.cell(e, mine, id, i),
        })
    };
    Read::matching(&s, &pc[..n], &pv[..n]).filter(|&r| fits(r)).min()
}

/// Whether row `id` of a negated step's change (added, `sign` > 0, in the after state; gone, in the before) stands for
/// its key's flip (D3): its key's match came (none before it) or went (none after it), and it is the key's lowest row
/// in its own state, so each key flips once.
fn flips(env: &Env<'_>, st: &Step, id: u32, sign: i32) -> bool {
    let e = rel_find(env.rels, st.rel).expect("a relation the run binds");
    let (mine, other) = if sign > 0 { (RL_AFTER, RL_BEFORE) } else { (RL_BEFORE, RL_AFTER) };
    let m = env.state(e, rel(env.rels, e, mine)).expect("a changed row's state");
    let id = RowId::new(id);
    key_lowest(env, st, e, &m, id, rel(env.rels, e, other)).is_none() && key_lowest(env, st, e, &m, id, rel(env.rels, e, mine)) == Some(id)
}

fn compare(code: u32, a: i64, b: i64) -> bool {
    match code {
        0 => a == b,
        1 => a != b,
        2 => a < b,
        3 => a <= b,
        4 => a > b,
        _ => a >= b,
    }
}

/// Whether a filter step holds for a tuple: its two terms compared by its code.
pub fn holds(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step) -> bool {
    let (a, b) = (known(chb, d, cols, st, 0).expect("a filter's terms bound"), known(chb, d, cols, st, 1).expect("a filter's terms bound"));
    compare(st.wh & 0xFF, a, b)
}

/// The head's row for a tuple: each column a constant or a value read through its location.
pub fn head_row(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step) -> Row {
    let mut r = [0i64; ch::MAX_ARITY];
    for (i, x) in r.iter_mut().enumerate().take(st.arity) {
        *x = known(chb, d, cols, st, i).expect("a head's columns bound");
    }
    r
}

/// The head's row for cross-file tuple `t`.
pub fn xhead_row(env: &Env<'_>, t: &[u32], st: &Step) -> Row {
    let mut r = [0i64; ch::MAX_ARITY];
    for (i, x) in r.iter_mut().enumerate().take(st.arity) {
        *x = xknown(env, t, st, i).expect("a head's columns bound");
    }
    r
}

/// The row of relation `e`'s before state that holds `row` (its every column), if any.
pub fn held_before(env: &Env<'_>, e: usize, row: &[i64]) -> Option<RowId> {
    let s = env.state(e, rel(env.rels, e, RL_BEFORE))?;
    held_in(&s, row)
}

/// A head row's place in the set's table: its output, its sign and its columns mixed.
pub fn row_hash(port: u32, row: &[i64]) -> u32 {
    let mut h = 0x9E37_79B9u32 ^ port;
    for &v in row {
        h = (h ^ v as u32).wrapping_mul(0x85EB_CA77);
        h = (h ^ (v >> 32) as u32).wrapping_mul(0xC2B2_AE3D);
    }
    h ^ h >> 15
}

/// A frame's tuples, and its stride.
pub fn frame_len(fr: &[u8]) -> usize {
    word::<u32>(fr, FR_N_AT) as usize
}
pub fn frame_stride(fr: &[u8]) -> usize {
    word::<u32>(fr, FR_STRIDE_AT) as usize
}

/// Tuple `i`'s words (its stride's; the rest 0).
pub fn tuple(fr: &[u8], i: usize) -> Tuple {
    let st = frame_stride(fr);
    let mut t = [0u32; MAX_STRIDE];
    for (w, x) in t.iter_mut().enumerate().take(st) {
        *x = word::<u32>(fr, FR_TUPLES_AT + 4 * (st * i + w));
    }
    t
}

/// Tuple `i`'s tag.
pub fn tag(fr: &[u8], i: usize) -> u32 {
    word::<u32>(fr, FR_TUPLES_AT + 4 * (frame_stride(fr) * i + T_TAG))
}

fn set_tuple_word(fr: &mut [u8], i: usize, w: usize, v: u32) {
    let st = frame_stride(fr);
    set_word::<u32>(fr, FR_TUPLES_AT + 4 * (st * i + w), v);
}

/// The stride the chain block's frames take.
pub fn stride_of(chb: &[u8]) -> usize {
    T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize
}

/// The candidates, and candidate `k`'s word `w`.
pub fn cands_len(cands: &[u8]) -> usize {
    word::<u32>(cands, CD_N_AT) as usize
}
pub fn cand(cands: &[u8], k: usize, w: usize) -> u32 {
    word::<u32>(cands, CD_AT + 4 * (CD_WORDS * k + w))
}
fn set_cand(cands: &mut [u8], k: usize, w: usize, v: u32) {
    set_word::<u32>(cands, CD_AT + 4 * (CD_WORDS * k + w), v);
}

fn wave_p(c: &Ctx<'_, '_, '_>) -> WaveP {
    <WaveP as crate::Params>::read(c.params)
}

/// A refusal, its why in the candidates block (the first kept).
fn refuse(c: &mut Ctx<'_, '_, '_>, cands_slot: usize, why: u32) {
    let ([], [cands]) = c.views([], [cands_slot]);
    if word::<u32>(cands, CD_WHY_AT) == 0 {
        set_word::<u32>(cands, CD_WHY_AT, why);
    }
    c.meter.fault.get_or_insert(crate::Fault::Refused(why));
}

// ---- the run's work ------------------------------------------------------------------------------------------------

/// The run's work, as its operators counted it in the candidates' header: rows read, probes, rows written.
pub fn work_of(cands: &[u8]) -> [u64; 4] {
    [word::<u64>(cands, CD_READ_AT), word::<u64>(cands, CD_PROBES_AT), word::<u64>(cands, CD_WRITTEN_AT), word::<u64>(cands, CD_SCANNED_AT)]
}

fn add_work(cands: &mut [u8], at: usize, n: u64) {
    set_word::<u64>(cands, at, word::<u64>(cands, at) + n);
}

// ---- seed ---------------------------------------------------------------------------------------------------------

/// The tuples a seed of mode `mode` writes: none for a round past the rounds' end; a check's, its pick list's
/// candidates' (none in the adds).
fn seed_n(chb: &[u8], docs: &[u8], cands: &[u8], pick: &[u8], cache: &[u8], mode: u32) -> usize {
    let w = |at: usize| word::<u32>(chb, at) as usize;
    if mode != MODE_RECHECK && mode != MODE_REDERIVE && word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_DONE_AT) != 0 {
        return 0;
    }
    match mode {
        // The rederive pass (S4c): each seeded body chain against each candidate (its given step keeps a rederive
        // candidate of its `G`).
        MODE_REDERIVE => w(ch::CH_DERIVES_AT) * cands_len(cands),
        // A rebuild: the aggregates' parts' chains (`of_run` keeps the cold ones that end at a windowed head), none when
        // the cache held the run's before.
        MODE_BUILD if crate::cache::held(cache) => 0,
        MODE_BUILD => w(ch::CH_AGGS_AT),
        // A document's rules' own chains, then its aggregates' parts' (R14, S4d: `of_run` keeps the pass's part's).
        MODE_SINGLE => (w(ch::CH_SINGLE_AT) + w(ch::CH_SAGGS_AT)) * docs_len(docs),
        // A cold run's chains, then the aggregates' parts' (R14, S4: `of_run` keeps the run's part's cold ones).
        MODE_COLD => w(ch::CH_COLD_AT) + w(ch::CH_AGGS_AT),
        // A round past the first that reads no input's change: its round chains alone (the terms' first), none when
        // their source holds no row.
        MODE_TERMS if word::<u32>(cands, CD_ROUND_AT) >= 2 && word::<u32>(cands, CD_PHASE_AT) != PH_READD => w(ch::CH_ROUNDS_AT) - terms_from(chb, cands),
        // The first round's terms: the round chains' source (the run's rows) is still empty, so past them.
        // The first round's terms, then the aggregates' parts' (`of_run` keeps the run's part's terms).
        MODE_TERMS => w(ch::CH_TERMS_AT) - terms_from(chb, cands) + w(ch::CH_AGGS_AT),
        MODE_LEVEL if word::<u32>(cands, CD_PHASE_AT) == PH_ADDS => 0,
        // A run of rounds checks its pick list's candidates; a run of none, 0328's every candidate.
        _ if word::<u32>(cands, CD_ROUND_AT) != 0 => w(ch::CH_RECHECKS_AT) * word::<u32>(pick, PK_N_AT) as usize,
        _ => w(ch::CH_RECHECKS_AT) * cands_len(cands),
    }
}

/// The first of the terms a terms seed reads: past the round chains when their source holds no row (a run of rounds'
/// first round, or a round whose rows are none: each output's `LO..N`, less a removal's risen +1s, `Fix::source`), else
/// the first.
fn terms_from(chb: &[u8], cands: &[u8]) -> usize {
    let removing = word::<u32>(cands, CD_PHASE_AT) == PH_REMOVE;
    let none = (0..OUTS).all(|k| {
        let (lo, n) = (word::<u32>(cands, CD_FIX_AT + 8 * k), word::<u32>(cands, CD_FIX_AT + 8 * k + 4));
        lo + if removing { word::<u32>(cands, CD_UP_AT + 4 * k) } else { 0 } >= n
    });
    if word::<u32>(cands, CD_ROUND_AT) == 1 || none { word::<u32>(chb, ch::CH_ROUNDS_AT) as usize } else { 0 }
}

fn seed_items(c: &Ctx<'_, '_, '_>) -> u32 {
    seed_n(c.read(S_CHAIN), c.read(S_DOCS), c.read(S_CANDS), c.read(S_PICK), c.read(S_CACHE), wave_p(c).mode) as u32
}

/// `open`: one item. The run's first seed (its `open` param) empties the candidates, starts the run's work and its
/// rounds (the first under way when the run has a recursive component: its `group` param is then 1 past the
/// component's group; 0 when it has none), a delta's in its removal and a cold run's in its adds. Frame 0's header
/// (its tuples, by its mode, and its stride), the frame grown to them; the ends frame and the value room emptied.
fn seed_open(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    if w.open != 0 {
        let ([], [cands]) = c.views([], [S_CANDS]);
        set_word::<u32>(cands, CD_N_AT, 0);
        set_word::<u32>(cands, CD_WHY_AT, 0);
        // `open` 2: a pass after the run's rebuild (`MODE_BUILD`), its work kept.
        if w.open == 1 {
            for at in [CD_READ_AT, CD_PROBES_AT, CD_WRITTEN_AT, CD_SCANNED_AT] {
                set_word::<u64>(cands, at, 0);
            }
        }
        // The group's: `seed`'s group param is 1 + the component's group when the run has one.
        set_word::<u32>(cands, CD_ROUND_AT, u32::from(w.group != 0));
        set_word::<u32>(cands, CD_DONE_AT, 0);
        set_word::<u32>(cands, CD_MAPCAP_AT, 0);
        set_word::<u32>(cands, CD_PHASE_AT, if w.mode == MODE_COLD { PH_ADDS } else { PH_REMOVE });
        set_word::<u32>(cands, CD_LEVEL_AT, 0);
        set_word::<u32>(cands, CD_LOWEST_AT, 0);
        for k in 0..2 * OUTS {
            set_word::<u32>(cands, CD_FIX_AT + 4 * k, 0);
        }
        for k in 0..OUTS {
            set_word::<u32>(cands, CD_UP_AT + 4 * k, 0);
        }
    }
    let n = seed_items(c) as usize;
    let stride = stride_of(c.read(S_CHAIN));
    if !c.reach(S_OUT, frame_bytes(stride, n)) || !c.reach(S_ENDS, frame_bytes(stride, 0)) || !c.reach(S_VALS, VL_AT) || !c.reach(S_TEXTS, VT_AT) {
        return;
    }
    let ([], [out, ends, vals, texts]) = c.views([], [S_OUT, S_ENDS, S_VALS, S_TEXTS]);
    set_word::<u32>(out, FR_N_AT, n as u32);
    set_word::<u32>(out, FR_STRIDE_AT, stride as u32);
    set_word::<u32>(ends, FR_N_AT, 0);
    set_word::<u32>(ends, FR_STRIDE_AT, stride as u32);
    set_word::<u32>(vals, VL_N_AT, 0);
    set_word::<u32>(vals, VL_DONE_AT, 0);
    set_word::<u32>(texts, VT_N_AT, 0);
}

/// `seed`: a lane a tuple, at its own place: a (document, single-file chain), a cold chain, a term, or a (candidate,
/// recheck chain), its candidate's row id its column 0.
fn seed(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let mode = wave_p(c).mode;
    let ([chb, cands, pick], [out]) = c.views([S_CHAIN, S_CANDS, S_PICK], [S_OUT]);
    let stride = frame_stride(out);
    let list = |at: usize, i: usize| word::<u32>(chb, word::<u32>(chb, at + 4) as usize + 4 * i);
    for i in tile.items() {
        let (x, doc, col0) = match mode {
            MODE_SINGLE => {
                let (single, parts) = (word::<u32>(chb, ch::CH_SINGLE_AT) as usize, word::<u32>(chb, ch::CH_SAGGS_AT) as usize);
                let j = i % (single + parts);
                (if j < single { list(ch::CH_SINGLE_AT, j) } else { list(ch::CH_SAGGS_AT, j - single) }, (i / (single + parts)) as u32, 0)
            }
            MODE_COLD => {
                let n = word::<u32>(chb, ch::CH_COLD_AT) as usize;
                (if i < n { list(ch::CH_COLD_AT, i) } else { list(ch::CH_AGGS_AT, i - n) }, 0, 0)
            }
            MODE_TERMS => {
                // A round past the first seeds its round chains alone (`seed_n`), all below the terms' count.
                let n = word::<u32>(chb, ch::CH_TERMS_AT) as usize - terms_from(chb, cands);
                (if i < n { list(ch::CH_TERMS_AT, terms_from(chb, cands) + i) } else { list(ch::CH_AGGS_AT, i - n) }, 0, 0)
            }
            MODE_BUILD => (list(ch::CH_AGGS_AT, i), 0, 0),
            MODE_REDERIVE => {
                let r = word::<u32>(chb, ch::CH_DERIVES_AT) as usize;
                (list(ch::CH_DERIVES_AT, i % r), (i / r) as u32, cand(cands, i / r, CW_ROW))
            }
            _ => {
                let r = word::<u32>(chb, ch::CH_RECHECKS_AT) as usize;
                // A run of rounds' candidate from its pick list; a run of none's, every candidate.
                let k = if word::<u32>(cands, CD_ROUND_AT) != 0 { word::<u32>(pick, PK_AT + 4 * (i / r)) as usize } else { i / r };
                (list(ch::CH_RECHECKS_AT, i % r), k as u32, cand(cands, k, CW_ROW))
            }
        };
        let at = FR_TUPLES_AT + 4 * stride * i;
        for w in 0..stride {
            set_word::<u32>(out, at + 4 * w, 0);
        }
        set_word::<u32>(out, at + 4 * T_CHAIN, x);
        set_word::<u32>(out, at + 4 * T_DOC, doc);
        set_word::<u32>(out, at + 4 * T_SIGN, 1);
        if stride > T_COLS {
            set_word::<u32>(out, at + 4 * T_COLS, col0);
        }
    }
}

pub const SEED_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "open", items: |_| 1, run: seed_open, again: None },
    TwinPhase { name: "seed", items: seed_items, run: seed, again: None },
];

// ---- the frame operators -------------------------------------------------------------------------------------------

fn frame_items(c: &Ctx<'_, '_, '_>) -> u32 {
    frame_len(c.read(F_IN)) as u32
}

/// Whether tuple `i` of `fin` reaches its chain's end at position `p` (`filter` moves it into the ends frame).
pub fn ends_here(chb: &[u8], fin: &[u8], i: usize, p: u32) -> bool {
    let t = tuple(fin, i);
    step_of(chb, t[T_CHAIN], p).is_some_and(|st| is_end(&st))
}

/// Whether kernel `k`'s step probes a relation or a view (P1's probes): `source`, `join` and `semi` do.
pub const fn probes(k: u32) -> bool {
    matches!(k, K_SOURCE | K_JOIN | K_SEMI)
}

/// Tuple `t`'s outputs at position `p` under kernel `k`, in order, each its columns and its sign's factor (none when
/// `t` is no tuple of `k`'s at `p`); `f` until it says stop. A chain's end is its own one output, moved.
fn outputs(env: &Env<'_>, cands: &[u8], t: &[u32], p: u32, k: u32, f: &mut dyn FnMut(&[u32], i32) -> bool) {
    let chb = env.chb;
    let Some(st) = step_of(chb, t[T_CHAIN], p) else { return };
    if owner(&st) != k || k == K_HEAD || !of_run(chb, env.rels, t[T_CHAIN], env.fix.pass) {
        return;
    }
    let cols = &t[T_COLS..T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize];
    if is_end(&st) {
        f(cols, 1);
        return;
    }
    // A function's call: the tuple, where it holds (its value's index in the room the column it adds, `scan`'s).
    if k == K_MAP {
        if fn_holds(env, t, &st).is_some() {
            f(cols, 1);
        }
        return;
    }
    if !view_step(chb, t, &st) {
        return xoutputs(env, cands, t, cols, &st, p, f);
    }
    let rows = |l: u32| xvalue_at(env, t, l);
    let d = env.tdoc(t, &rows);
    match k {
        K_SOURCE | K_JOIN => {
            let mut out = [0u32; MAX_STRIDE - T_COLS];
            out[..cols.len()].copy_from_slice(cols);
            each_match(chb, &d, cols, &st, &mut |n| {
                if st.adds != NONE32 {
                    out[st.adds as usize] = n as u32;
                }
                f(&out[..cols.len()], 1)
            });
        }
        K_SEMI => {
            let mut found = false;
            each_match(chb, &d, cols, &st, &mut |_| {
                found = true;
                false
            });
            if found != st.neg() {
                f(cols, 1);
            }
        }
        _ => {
            if holds(chb, &d, cols, &st) {
                f(cols, 1);
            }
        }
    }
}

/// A frame's hole: a place a step's count gave a tuple and its write did not fill (F6: the count is the tuple's runs'
/// length, the write its matches). Its chain is none, so no step reads it (`step_of`); its other words are 0.
pub const HOLE: u32 = NONE32;

/// An upper bound on tuple `t`'s outputs at position `p` under kernel `k`, what its write fills: the count phase's
/// (the joins design pass's F6). A source's or a join's matches by its runs' lengths through the indexes, no row
/// visited (`xmatch_bound`), or a single-file step's by the tape's links (`match_bound`); a semi-join's or an
/// anti-join's one; a filter's, a given row's and a chain's end, exact (no row walked).
fn bound(env: &Env<'_>, cands: &[u8], t: &[u32], p: u32, k: u32) -> u32 {
    let chb = env.chb;
    let Some(st) = step_of(chb, t[T_CHAIN], p) else { return 0 };
    if owner(&st) != k || k == K_HEAD || !of_run(chb, env.rels, t[T_CHAIN], env.fix.pass) {
        return 0;
    }
    let exact = || {
        let mut n = 0u32;
        outputs(env, cands, t, p, k, &mut |_, _| {
            n += 1;
            true
        });
        n
    };
    if is_end(&st) {
        return exact();
    }
    if view_step(chb, t, &st) {
        let cols = &t[T_COLS..T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize];
        let rows = |l: u32| xvalue_at(env, t, l);
        return match st.op {
            ch::OP_SOURCE | ch::OP_JOIN => match_bound(chb, &env.tdoc(t, &rows), cols, &st),
            ch::OP_SEMI | ch::OP_ANTI => 1,
            _ => exact(),
        };
    }
    match st.op {
        ch::OP_SOURCE => xmatch_bound(env, t, &st, st.side()),
        // A join's group: the fewest matches of its atoms (§5a).
        ch::OP_JOIN => proposer(env, t, &st, p).1,
        ch::OP_SEMI | ch::OP_ANTI | ch::OP_COUNT => 1,
        _ => exact(),
    }
}

/// `outputs` of a cross-file tuple (a cold chain's, a term's, a recheck's) at position `p`.
fn xoutputs(env: &Env<'_>, cands: &[u8], t: &[u32], cols: &[u32], st: &Step, p: u32, f: &mut dyn FnMut(&[u32], i32) -> bool) {
    match st.op {
        ch::OP_GIVEN => {
            // The candidate's row, when this recheck chain's head is its relation and the row fits its constants.
            let k = t[T_DOC] as usize;
            let Some(e) = rel_find(env.rels, st.rel) else { return };
            if cand(cands, k, CW_REL) as usize != e || !checked_here(&env.fix, cands, k) {
                return;
            }
            let s = env.state(e, rel(env.rels, e, RL_BEFORE)).expect("a candidate's state");
            let id = RowId::new(cols[0]);
            let fits = (0..st.arity).all(|i| match st.col(env.chb, i) {
                (ch::TAG_SAME, l, _) => env.cell(e, &s, id, i) == env.cell(e, &s, id, ch::loc_col(l) as usize),
                (ch::TAG_SYM | ch::TAG_NUM, _, v) => env.cell(e, &s, id, i) == v,
                _ => true,
            });
            if fits {
                f(cols, 1);
            }
        }
        ch::OP_SOURCE | ch::OP_JOIN => {
            let mut out = [0u32; MAX_STRIDE - T_COLS];
            out[..cols.len()].copy_from_slice(cols);
            // A negation's change (D3): a key whose match went is +1 ("none after" minus "none before"), one whose
            // match came −1.
            let neg = st.neg();
            // An input's change: its tuples in the pass their sign and their chain's head take (`Fix::wants`).
            let input = st.side() == ch::SIDE_CHANGE && rel_find(env.rels, st.rel).is_some_and(|e| env.own(e).is_none());
            let own = input && own_set_chain(env, t[T_CHAIN]);
            let mut emit = |id: u32, sign: i32| {
                if neg && !flips(env, st, id, sign) {
                    return true;
                }
                if input && !env.fix.wants(if neg { -sign } else { sign }, own) {
                    return true;
                }
                if st.adds != NONE32 {
                    out[st.adds as usize] = id;
                }
                f(&out[..cols.len()], if neg { -sign } else { sign })
            };
            // A join's group's proposer (§5a): its member's matches, the join probed by its whole key for each.
            match proposer(env, t, st, p).0 {
                Some(m) => each_proposed(env, t, st, &m, &mut emit),
                None => each_xmatch(env, t, st, &mut emit),
            }
        }
        ch::OP_COUNT => {
            // A rank's count (S5): its frame column the count, where it is not 0.
            let n = rank_count(env, t, st);
            if n != 0 {
                let mut out = [0u32; MAX_STRIDE - T_COLS];
                out[..cols.len()].copy_from_slice(cols);
                out[st.adds as usize] = n;
                f(&out[..cols.len()], 1);
            }
        }
        ch::OP_SEMI | ch::OP_ANTI => {
            // A `not` on the kept side holds where no match is in either state.
            let found = if st.neg() && st.side() == ch::SIDE_KEPT {
                xexists(env, t, st, ch::SIDE_AFTER) || xexists(env, t, st, ch::SIDE_BEFORE)
            } else {
                xexists(env, t, st, st.side())
            };
            if found != st.neg() {
                f(cols, 1);
            }
        }
        _ => {
            let (a, b) = (xknown(env, t, st, 0).expect("a filter's terms bound"), xknown(env, t, st, 1).expect("a filter's terms bound"));
            if compare(st.wh & 0xFF, a, b) {
                f(cols, 1);
            }
        }
    }
}

/// `count`: a lane a tuple of the frame: its outputs' bound under kernel `k` (`bound`: no row walked), its tag.
/// A frame operator's reads: the chain block, the docs, the relations, the candidates, then the group's runs.
const FRAME_READS: [usize; 6 + OUTS] = [F_CHAIN, F_DOCS, F_RELS, F_CANDS, F_RUNS, F_RUNS + 1, F_RUNS + 2, F_RUNS + 3, F_RUNS + 4, F_RUNS + 5, F_RUNS + 6, F_RUNS + 7, F_MAP, F_VALS];
const _: () = assert!(OUTS == 8, "FRAME_READS lists a runs slot for each output of a group");

/// Whether chain `x` ends at the component's set head (a levelled output of its group, not counted).
fn own_set_chain(env: &Env<'_>, x: u32) -> bool {
    let Some(st) = step_of(env.chb, x, u32::MAX).filter(|st| st.op == ch::OP_HEAD && !counted(st)) else { return false };
    rel_find(env.rels, st.rel).and_then(|e| env.own(e)).is_some_and(|k| levelled(env.rels, env.fix.group * OUTS as u32 + k as u32))
}

/// Whether candidate `k` is the pass's to check: 0328's recheck takes those outside a recursive component; a removal
/// round's check those pending at the level it decides; the adds' first round's those gone for now.
fn checked_here(fix: &Fix<'_>, cands: &[u8], k: usize) -> bool {
    let state = cand(cands, k, CW_STATE);
    match fix.pass {
        MODE_LEVEL if fix.phase == PH_REMOVE => state == CS_PENDING && cand(cands, k, CW_LEVEL) == fix.level,
        MODE_LEVEL => state == CS_GONE,
        MODE_REDERIVE => state == CS_REDERIVE,
        _ => state == CS_NONE,
    }
}

fn op_count<const K: u32>(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let p = w.p;
    let table = c.table;
    if K == K_MAP {
        return map_count(c, tile);
    }
    let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, vals], [fin]) = c.views(FRAME_READS, [F_IN]);
    let env = Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), vals);
    for i in tile.items() {
        let t = tuple(fin, i);
        let Some(_) = step_of(chb, t[T_CHAIN], p).filter(|st| owner(st) == K && K != K_HEAD && of_run(chb, rels, t[T_CHAIN], w.mode)) else { continue };
        set_tuple_word(fin, i, T_TAG, K << TAG_SHIFT | bound(&env, cands, &t, p, K));
    }
}

/// `scan`: one item. Each tuple kernel `k` owns, its place from its count: a chain's end in the ends frame (after its
/// tuples so far), any other in the next frame (after its tuples so far, or from none when the launch opens it); both
/// grown to them. The run's work: a probe a tuple a step that probes (the rows its steps read: `write`'s).
fn op_scan<const K: u32>(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    let stride = stride_of(c.read(F_CHAIN));
    let (n, total, ends, owned, room) = {
        let (chb, fin) = (c.read(F_CHAIN), c.read(F_IN));
        let n = frame_len(fin);
        let (mut total, mut ends, mut owned, mut room) = (0usize, 0usize, 0u64, (0usize, 0usize));
        for i in 0..n {
            let g = tag(fin, i);
            if g >> TAG_SHIFT != K {
                continue;
            }
            if ends_here(chb, fin, i, w.p) {
                ends += (g & TAG_MASK) as usize;
            } else {
                total += (g & TAG_MASK) as usize;
                owned += 1;
            }
            if let Some((_, len)) = room_entry(chb, fin, i, w.p) {
                room = (room.0 + 1, room.1 + if len == NONE32 { 0 } else { len as usize });
            }
        }
        (n, total, ends, owned, room)
    };
    let base = if w.open != 0 { 0 } else { frame_len(c.read(F_OUT)) };
    let ebase = frame_len(c.read(F_ENDS));
    if !c.reach(F_OUT, frame_bytes(stride, base + total)) || !c.reach(F_ENDS, frame_bytes(stride, ebase + ends)) {
        return;
    }
    // A map's values: an entry in the room each tuple that binds one, a text's bytes in the texts block after it.
    let (vbase, tbase) = if K == K_MAP {
        (word::<u32>(c.read(F_VALS), VL_N_AT) as usize, word::<u32>(c.read(F_TEXTS), VT_N_AT) as usize)
    } else {
        (0, 0)
    };
    if K == K_MAP && (!c.reach(F_VALS, vl_at(vbase + room.0)) || !c.reach(F_TEXTS, VT_AT + tbase + room.1)) {
        return;
    }
    // Past its growth (a scan grown runs again), each tuple it owns into its line's memo entry: a binding of the step
    // it is at (a chain's end: one reaching its head), and the rows its step's probe walks (its count's bound).
    {
        let ([chb, fin], [memo]) = c.views([F_CHAIN, F_IN], [F_MEMO]);
        for i in 0..frame_len(fin) {
            let g = tag(fin, i);
            let x = tuple(fin, i)[T_CHAIN];
            if g >> TAG_SHIFT != K || x == HOLE || w.p as usize >= ch::MAX_STEPS {
                continue;
            }
            let e = ch::MEMO_AT + ch::MEMO_ENTRY * x as usize + 4 * w.p as usize;
            set_word::<u32>(memo, e + ch::ME_SEEN, word::<u32>(memo, e + ch::ME_SEEN).saturating_add(1));
            if !ends_here(chb, fin, i, w.p) {
                set_word::<u32>(memo, e + ch::ME_FOUND, word::<u32>(memo, e + ch::ME_FOUND).saturating_add(g & TAG_MASK));
            }
        }
    }
    if K == K_MAP {
        let ([chb], [fin, vals, texts]) = c.views([F_CHAIN], [F_IN, F_VALS, F_TEXTS]);
        let (mut x, mut at) = (vbase as u32, tbase as u32);
        for i in 0..n {
            let Some((col, len)) = room_entry(chb, fin, i, w.p) else { continue };
            let e = vl_at(x as usize);
            set_word::<u32>(vals, e + 8, if len == NONE32 { NONE32 } else { at });
            set_word::<u32>(vals, e + 12, if len == NONE32 { 0 } else { len });
            set_tuple_word(fin, i, T_COLS + col, x);
            x += 1;
            at += if len == NONE32 { 0 } else { len };
        }
        set_word::<u32>(vals, VL_N_AT, x);
        set_word::<u32>(texts, VT_N_AT, at);
    }
    let ([chb], [fin, out, endf, cands]) = c.views([F_CHAIN], [F_IN, F_OUT, F_ENDS, F_CANDS]);
    let (mut place, mut eplace) = (base as u32, ebase as u32);
    for i in 0..n {
        let g = tag(fin, i);
        if g >> TAG_SHIFT == K {
            let at = if ends_here(chb, fin, i, w.p) { &mut eplace } else { &mut place };
            set_tuple_word(fin, i, T_TAG, K << TAG_SHIFT | *at);
            *at += g & TAG_MASK;
        }
    }
    set_word::<u32>(out, FR_N_AT, place);
    set_word::<u32>(out, FR_STRIDE_AT, stride as u32);
    set_word::<u32>(endf, FR_N_AT, eplace);
    set_word::<u32>(endf, FR_STRIDE_AT, stride as u32);
    if probes(K) {
        add_work(cands, CD_PROBES_AT, owned);
    }
}

/// `write`: a lane a tuple kernel `k` owns: its outputs, at its place (a chain's end in the ends frame), each its sign
/// times the factor its row gave; then a hole at each place its bound gave it past them (`HOLE`). The run's work: the
/// rows a source's or a join's step read, its outputs (a chain's end carried on reads none).
fn op_write<const K: u32>(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let p = w.p;
    let table = c.table;
    if K == K_MAP {
        return map_write(c, tile);
    }
    let mut reads = [F_IN; 7 + OUTS];
    reads[..6 + OUTS].copy_from_slice(&FRAME_READS);
    let (mut read, mut extra, mut scanned) = (0u64, 0u64, 0u64);
    {
        let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, vals, fin], [out, endf]) = c.views(reads, [F_OUT, F_ENDS]);
        let env = Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), vals);
        let stride = frame_stride(out);
        for i in tile.items() {
            let t = tuple(fin, i);
            if t[T_TAG] >> TAG_SHIFT != K {
                continue;
            }
            let end_here = ends_here(chb, fin, i, p);
            let dest: &mut [u8] = if end_here { &mut *endf } else { &mut *out };
            let first = (t[T_TAG] & TAG_MASK) as usize;
            let end = first + bound(&env, cands, &t, p, K) as usize;
            let mut at = first;
            outputs(&env, cands, &t, p, K, &mut |cols, sign| {
                assert!(at < end, "a tuple's outputs past its count's bound (F6: its runs' length)");
                let o = FR_TUPLES_AT + 4 * stride * at;
                let s = (t[T_SIGN] as i32 * sign) as u32;
                for (w, v) in [t[T_CHAIN], t[T_DOC], s, 0].into_iter().chain(cols.iter().copied()).enumerate() {
                    set_word::<u32>(dest, o + 4 * w, v);
                }
                at += 1;
                true
            });
            if probes(K) && K != K_SEMI && !end_here {
                read += (at - first) as u64;
                // A read of a state by no key: every row of its side (C8's no growth).
                if step_of(chb, t[T_CHAIN], p).is_some_and(|st| scans(chb, &st)) {
                    scanned += (at - first) as u64;
                }
            }
            // A join's group (§5a): its members' counts, a probe each, and, where a member proposed, the join's probe
            // by its whole key for each of its matches (its count's bound).
            if K == K_JOIN
                && !end_here
                && let Some(st) = step_of(chb, t[T_CHAIN], p).filter(|st| st.op == ch::OP_JOIN && !view_step(chb, &t, st))
            {
                let (m, n, probed) = proposer(&env, &t, &st, p);
                extra += u64::from(probed) + if m.is_some() { u64::from(n) } else { 0 };
            }
            for h in at..end {
                let o = FR_TUPLES_AT + 4 * stride * h;
                for w in 0..stride {
                    set_word::<u32>(dest, o + 4 * w, if w == T_CHAIN { HOLE } else { 0 });
                }
            }
        }
    }
    if read > 0 {
        let ([], [cands]) = c.views([], [F_CANDS]);
        add_work(cands, CD_READ_AT, read);
    }
    if extra > 0 {
        let ([], [cands]) = c.views([], [F_CANDS]);
        add_work(cands, CD_PROBES_AT, extra);
    }
    if scanned > 0 {
        let ([], [cands]) = c.views([], [F_CANDS]);
        add_work(cands, CD_SCANNED_AT, scanned);
    }
}

/// Whether step `st` reads a relation's state by no key: a trace's side other than the change, no column known (bound,
/// or a constant), so its probe walks the whole side.
pub fn scans(chb: &[u8], st: &Step) -> bool {
    matches!(st.op, ch::OP_SOURCE | ch::OP_JOIN) && st.view() == ch::WHERE_TRACE && st.side() != ch::SIDE_CHANGE && known_mask(chb, st) == 0
}

macro_rules! frame_phases {
    ($name:ident, $k:expr) => {
        pub const $name: &[TwinPhase] = &[
            TwinPhase { name: "count", items: frame_items, run: op_count::<{ $k }>, again: None },
            TwinPhase { name: "scan", items: |_| 1, run: op_scan::<{ $k }>, again: None },
            TwinPhase { name: "write", items: frame_items, run: op_write::<{ $k }>, again: None },
        ];
    };
}
frame_phases!(SOURCE_PHASES, K_SOURCE);
frame_phases!(JOIN_PHASES, K_JOIN);
frame_phases!(SEMI_PHASES, K_SEMI);
frame_phases!(FILTER_PHASES, K_FILTER);
frame_phases!(MAP_PHASES, K_MAP);

// ---- map (R13) ------------------------------------------------------------------------------------------------------

/// Map step `st`'s function (`chains::OP_MAP`'s `where`).
fn fn_of_step(st: &Step) -> fns::F {
    fns::F::of(st.wh & 0xFF).expect("a map step's function, the table's")
}

/// Symbol `v`'s text, in the atoms (`None`: no atom).
fn atom_text(atoms: &[u8], v: i64) -> Option<&[u8]> {
    u32::try_from(v).ok().and_then(|id| rerail_blocks::atoms::name_in(atoms, id)).map(str::as_bytes)
}

/// Map step `st`'s call, its located values read by `at`: its function of its arguments (each entry but its last, of
/// the function's kinds: a text argument a symbol, read in the atoms), its value, a text's put into `out`; `None` where
/// an argument is of the other kind or the function has no value for them.
fn fn_call(atoms: &[u8], chb: &[u8], st: &Step, at: &dyn Fn(u32) -> i64, out: &mut Out<'_>) -> Option<Value> {
    let f = fn_of_step(st);
    let kinds = f.sig().args;
    let mut args = [fns::Arg::Number(0); 3];
    for (i, k) in kinds.iter().enumerate() {
        let (tag, l, v) = st.col(chb, i);
        args[i] = match (tag, k) {
            (ch::TAG_READ, fns::Kind::Number) => fns::Arg::Number(at(l)),
            (ch::TAG_READ, fns::Kind::Text) => fns::Arg::Text(atom_text(atoms, at(l))?),
            (ch::TAG_NUM, fns::Kind::Number) => fns::Arg::Number(v),
            (ch::TAG_SYM, fns::Kind::Text) => fns::Arg::Text(atom_text(atoms, v)?),
            (ch::TAG_EMPTY, fns::Kind::Text) => fns::Arg::Text(b""),
            _ => return None,
        };
    }
    fns::call(f, &args[..kinds.len()], out)
}

/// Whether map step `st`'s call holds, its located values read by `at`, and its text's length where it binds a text
/// (`NONE32`: a number, or no value bound): its result bound by it (a value), tested (the value bound: a number equal,
/// a text the same as the symbol's), or `_` (a value).
fn fn_holds_at(atoms: &[u8], chb: &[u8], st: &Step, at: &dyn Fn(u32) -> i64) -> Option<u32> {
    let ret = fn_of_step(st).sig().ret;
    let (tag, l, v) = st.col(chb, st.arity - 1);
    let want = match tag {
        ch::TAG_READ => Some(at(l)),
        ch::TAG_SYM if ret == fns::Kind::Text => Some(v),
        ch::TAG_NUM if ret == fns::Kind::Number => Some(v),
        ch::TAG_SYM | ch::TAG_NUM => return None,
        _ => None,
    };
    match (want, ret) {
        (None, _) => {
            let mut o = Out::count();
            match fn_call(atoms, chb, st, at, &mut o)? {
                Value::Text if tag == ch::TAG_BIND => Some(o.len() as u32),
                _ => Some(NONE32),
            }
        }
        (Some(w), fns::Kind::Number) => (fn_call(atoms, chb, st, at, &mut Out::count())? == Value::Number(w)).then_some(NONE32),
        (Some(w), fns::Kind::Text) => {
            let mut o = Out::compare(atom_text(atoms, w)?);
            fn_call(atoms, chb, st, at, &mut o)?;
            o.matches().then_some(NONE32)
        }
    }
}

/// `fn_holds_at` for tuple `t`, its values located in its document (single-file) or its rows (cross-file).
fn fn_holds(env: &Env<'_>, t: &[u32], st: &Step) -> Option<u32> {
    fn_with(env, t, &mut |at| fn_holds_at(env.atoms, env.chb, st, at))
}

/// A reader of a step's located values: a column's value by its location.
type Located<'a> = &'a dyn Fn(u32) -> i64;

/// `f` with tuple `t`'s located values' reader: its document's (single-file) or its rows' (cross-file).
fn fn_with<R>(env: &Env<'_>, t: &[u32], f: &mut dyn FnMut(Located<'_>) -> R) -> R {
    let cols = &t[T_COLS..T_COLS + word::<u32>(env.chb, ch::CH_WIDEST_AT) as usize];
    if ch::single_wave(wave_of(env.chb, t[T_CHAIN])) {
        let rows = |l: u32| xvalue_at(env, t, l);
        let d = env.tdoc(t, &rows);
        f(&|l| value_at(env.chb, &d, cols, l))
    } else {
        f(&|l| xvalue_at(env, t, l))
    }
}

/// Tuple `i` of `fin` at position `p`'s room entry, when its map step binds a value and holds (its count 1): the frame
/// column the step adds, and its text's length (`NONE32`: a number). Its count's, in `count`'s scratch: the column
/// `count` left the text's length in (`scan` writes the entry's index there).
fn room_entry(chb: &[u8], fin: &[u8], i: usize, p: u32) -> Option<(usize, u32)> {
    let g = tag(fin, i);
    if g >> TAG_SHIFT != K_MAP || g & TAG_MASK == 0 {
        return None;
    }
    let t = tuple(fin, i);
    let st = step_of(chb, t[T_CHAIN], p).filter(|st| st.op == ch::OP_MAP && st.adds != NONE32)?;
    Some((st.adds as usize, t[T_COLS + st.adds as usize]))
}

/// A `map` launch's reads: a frame operator's, then the atoms and the frame in.
const MAP_READS: [usize; 8 + OUTS] = [F_CHAIN, F_DOCS, F_RELS, F_CANDS, F_RUNS, F_RUNS + 1, F_RUNS + 2, F_RUNS + 3, F_RUNS + 4, F_RUNS + 5, F_RUNS + 6, F_RUNS + 7, F_MAP, F_VALS, F_ATOMS, F_IN];

/// `map`'s `count`: a lane a tuple: whether its call holds (its count, one or none), and where it binds a value, its
/// text's length (`NONE32`: a number) in the column it adds (scratch: no step has read it yet).
fn map_count(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let (p, table) = (w.p, c.table);
    let mut reads = [F_IN; 7 + OUTS];
    reads.copy_from_slice(&MAP_READS[..7 + OUTS]);
    let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, vals, atoms], [fin]) = c.views(reads, [F_IN]);
    let env = Env { atoms, ..Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), vals) };
    for i in tile.items() {
        let t = tuple(fin, i);
        let Some(st) = step_of(chb, t[T_CHAIN], p).filter(|st| owner(st) == K_MAP && of_run(chb, rels, t[T_CHAIN], w.mode)) else { continue };
        let held = fn_holds(&env, &t, &st);
        set_tuple_word(fin, i, T_TAG, K_MAP << TAG_SHIFT | u32::from(held.is_some()));
        if let (Some(len), true) = (held, st.adds != NONE32) {
            set_tuple_word(fin, i, T_COLS + st.adds as usize, len);
        }
    }
}

/// `map`'s `write`: a lane a tuple it owns: where its call holds, the tuple at its place in the next frame, and where
/// it binds a value, the value written into its room entry (a text's bytes at its place in the texts block, its
/// atom `intern_made`'s: `VL_NEW` until then). The run's work: a row a tuple it keeps.
fn map_write(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let (p, table) = (w.p, c.table);
    let mut reads = [F_IN; 7 + OUTS];
    reads[..5 + OUTS].copy_from_slice(&MAP_READS[..5 + OUTS]);
    reads[5 + OUTS] = F_ATOMS;
    let mut read = 0u64;
    {
        let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, atoms, fin], [out, vals, texts]) = c.views(reads, [F_OUT, F_VALS, F_TEXTS]);
        let stride = frame_stride(out);
        for i in tile.items() {
            let t = tuple(fin, i);
            if t[T_TAG] >> TAG_SHIFT != K_MAP {
                continue;
            }
            let st = step_of(chb, t[T_CHAIN], p).expect("a tuple's map step");
            let room = (st.adds != NONE32).then(|| t[T_COLS + st.adds as usize] as usize);
            // Its call again (its count's): a text written where `scan` placed it.
            let value = {
                let env = Env { atoms, ..Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), &*vals) };
                if fn_holds(&env, &t, &st).is_none() {
                    continue;
                }
                room.map(|x| {
                    let (tp, tl) = (word::<u32>(env.vals, vl_at(x) + 8) as usize, word::<u32>(env.vals, vl_at(x) + 12) as usize);
                    let mut o = if tp == NONE32 as usize { Out::count() } else { Out::into(&mut texts[VT_AT + tp..VT_AT + tp + tl]) };
                    match fn_with(&env, &t, &mut |at| fn_call(atoms, chb, &st, at, &mut o)) {
                        Some(Value::Number(v)) => v as u64,
                        _ => VL_NEW,
                    }
                })
            };
            if let (Some(x), Some(v)) = (room, value) {
                set_word::<u64>(vals, vl_at(x), v);
            }
            let o = FR_TUPLES_AT + 4 * stride * (t[T_TAG] & TAG_MASK) as usize;
            for (w, v) in [t[T_CHAIN], t[T_DOC], t[T_SIGN], 0].into_iter().chain(t[T_COLS..stride].iter().copied()).enumerate() {
                set_word::<u32>(out, o + 4 * w, v);
            }
            read += 1;
        }
    }
    if read > 0 {
        let ([], [cands]) = c.views([], [F_CANDS]);
        add_work(cands, CD_READ_AT, read);
    }
}

// ---- head ---------------------------------------------------------------------------------------------------------

fn head_items(c: &Ctx<'_, '_, '_>) -> u32 {
    frame_len(c.read(H_IN)) as u32
}

/// How a tuple of the ends frame ends its chain.
#[derive(Clone, Copy)]
pub enum End {
    /// A head writing into output `out` (its runs slot in the launch's group); `e` its relation's entry (`None`: a
    /// single-file chain's K-form port); `counts`, a counted head's: its counts' entry and their output in the group.
    Head { st: Step, out: u32, e: Option<usize>, counts: Option<(usize, u32)> },
    /// A cross-file head whose relation the run binds no output.
    Unbound,
    /// A counted head whose counts the run binds in no output of its group.
    Misbound,
    /// A recheck chain's end: its candidate derived.
    Check,
}

/// How tuple `t` ends its chain (its step at position `p`, the longest chain's end, is its end), if in group `group`.
pub fn end_of(chb: &[u8], rels: &[u8], t: &[u32], p: u32, group: u32) -> Option<End> {
    let st = step_of(chb, t[T_CHAIN], p).filter(is_end)?;
    if st.op == ch::OP_CHECK {
        return Some(End::Check);
    }
    // A `min` or `max` body's head (S4c) writes its aggregate's `G` alone (its window the stage's cache's).
    if windowed(&st) && wave_of(chb, t[T_CHAIN]) != ch::WAVE_SINGLE {
        let Some(ge) = agg_entry(rels, st.rel, ch::AGG_G).filter(|&e| rel(rels, e, RL_OUT) != NONE32) else { return Some(End::Unbound) };
        let out = rel(rels, ge, RL_OUT);
        return (out / OUTS as u32 == group).then_some(End::Head { st, out: out % OUTS as u32, e: Some(ge), counts: None });
    }
    let (out, e) = if wave_of(chb, t[T_CHAIN]) == ch::WAVE_SINGLE {
        (word::<u32>(chb, ch::chain_at(chb, t[T_CHAIN] as usize) + 44), None)
    } else {
        let Some(e) = rel_find(rels, st.rel).filter(|&e| rel(rels, e, RL_OUT) != NONE32) else { return Some(End::Unbound) };
        (rel(rels, e, RL_OUT), Some(e))
    };
    if out == NONE32 || out / OUTS as u32 != group {
        return None;
    }
    // A single-file part's counted head (a context's `C`, S4d) is a set's: its document computed whole, nothing before.
    let counts = match e {
        Some(e) if counted(&st) && !ch::single_wave(wave_of(chb, t[T_CHAIN])) => {
            let ce = rel(rels, e, RL_COUNTS);
            let cout = if ce == NONE32 { NONE32 } else { rel(rels, ce as usize, RL_OUT) };
            if cout == NONE32 || cout / OUTS as u32 != group {
                return Some(End::Misbound);
            }
            Some((ce as usize, cout % OUTS as u32))
        }
        _ => None,
    };
    Some(End::Head { st, out: out % OUTS as u32, e, counts })
}

/// A head launch's reads, by slot: the chain block, the docs, the relations, the candidates, the group's runs (a
/// round's source rows, read where they lie) and the component's map.
const HEAD_READS: [usize; 6 + OUTS] = [H_CHAIN, H_DOCS, H_RELS, H_CANDS, H_RUNS, H_RUNS + 1, H_RUNS + 2, H_RUNS + 3, H_RUNS + 4, H_RUNS + 5, H_RUNS + 6, H_RUNS + 7, H_MAP, H_VALS];

/// The `head` launch's Env from its reads (`HEAD_READS` first).
fn henv<'c>(table: &'c Table<'c>, r: &[&'c [u8]], group: u32) -> Env<'c> {
    Env::new(r[0], table, r[1], r[2], Fix::of(r[3], group, core::array::from_fn(|k| r[4 + k]), r[4 + OUTS], MODE_TERMS), r[5 + OUTS])
}

/// `HEAD_READS`, then the ends frame and the set.
const HEAD_READS_ENDS: [usize; 8 + OUTS] = [H_CHAIN, H_DOCS, H_RELS, H_CANDS, H_RUNS, H_RUNS + 1, H_RUNS + 2, H_RUNS + 3, H_RUNS + 4, H_RUNS + 5, H_RUNS + 6, H_RUNS + 7, H_MAP, H_VALS, H_IN, H_SET];

/// Whether output `out` (of every group's) is a recursive relation's: its shape keeps a level column (0364).
pub fn levelled(rels: &[u8], out: u32) -> bool {
    word::<ShapeW>(rels, shape_at(rels, out as usize)).level_col().is_some()
}

/// Tuple `t`'s level (0364; Δfix's adds, revision 3): one past the highest level of the component's rows its
/// derivation read (a kept row's level column; a round's source row's, in its runs), 1 when it read none.
pub fn level_of(env: &Env<'_>, t: &[u32]) -> i64 {
    let mut level = 0i64;
    let mut p = 0;
    while let Some(st) = step_of(env.chb, t[T_CHAIN], p).filter(|st| !is_end(st)) {
        p += 1;
        // A check's given row is the candidate's own, not a row its derivation reads.
        if st.adds == NONE32 || st.view() != ch::WHERE_TRACE || st.op == ch::OP_GIVEN {
            continue;
        }
        let Some(e) = rel_find(env.rels, st.rel).filter(|&e| rel(env.rels, e, RL_OUT) != NONE32 && levelled(env.rels, rel(env.rels, e, RL_OUT))) else { continue };
        let id = t[T_COLS + st.adds as usize];
        let l = match env.own(e).filter(|_| st.side() == ch::SIDE_CHANGE) {
            Some(k) => {
                let r = env.fix.runs(k).expect("a round's rows, written");
                r.get(id as usize, r.head.shape.arity() - 1)
            }
            // A row the run added, found by a pattern index (`RUN_ROW`): its place in its output's runs.
            None if id & RUN_ROW != 0 && env.rounds_own(e).is_some() => {
                let r = env.fix.runs(env.rounds_own(e).expect("a component's") as usize).expect("a run's rows, written");
                r.get((id & !RUN_ROW) as usize, r.head.shape.arity() - 1)
            }
            None => {
                let s = env.state(e, env.head(e, st.side(), t[T_SIGN] as i32)).expect("a kept row's state");
                Read::get(&s, RowId::new(id), ColumnIndex::new(rel(env.rels, e, RL_ARITY) as u16 - 1))
            }
        };
        level = level.max(l);
    }
    level + 1
}

/// The component's map (`H_MAP`): `CD_MAPCAP_AT` entries from `MAP_AT`, each a key the run knows, found by its hash:
/// its output in the group three bits from `MAP_SHIFT`, and below them a row a round wrote (its place in that output's
/// runs plus one: added, gone for now, or levelled again, its latest) or, with `MAP_CAND`, a kept row a candidate (its
/// place in the candidates plus one). 0: empty.
/// The map's keys' count (`CD_MAPCAP_AT`'s, written beside them so the map reads alone), then its keys.
pub const MAP_CAP_AT: usize = BODY_AT;
pub const MAP_AT: usize = BODY_AT + 8;
pub const MAP_SHIFT: u32 = 28;
pub const MAP_CAND: u32 = 1 << 31;
pub const MAP_PLACE: u32 = (1 << MAP_SHIFT) - 1;

/// The run's rows indexed by the patterns its bodies probe them by (R10: a body that reads its recursive part past its
/// source, `q(x, z) :- q(x, y), q(y, z)`), in the map's block past its keys (`px_at`): their count, then `PX_MAX`
/// entries of `PX_WORDS` (the output in the group, the bound columns' mask, its buckets' count, where its buckets and its
/// next words lie), then each pattern's buckets (a place plus one: the newest row of the bucket; 0, none) and a next
/// word for each place of its output's runs (the row before it in its bucket). A row the run adds (+1) is pushed on its
/// bucket for each pattern of its output as it is written, an exchange on a device: a probe walks one bucket, O(1 +
/// its matches) whatever the run's size. The patterns are read off the terms once, when the map is sized.
pub const PX_MAX: usize = 8;
pub const PX_WORDS: usize = 5;
pub const PX_K: usize = 0;
pub const PX_MASK: usize = 1;
pub const PX_NB: usize = 2;
pub const PX_BUCKETS: usize = 3;
pub const PX_NEXT: usize = 4;
/// A frame column's row id that is a place in a component's runs (a row the run added, found by a pattern index), not
/// a kept row's id.
pub const RUN_ROW: u32 = 1 << 31;

/// Where the pattern indexes' count lies in a map of `cap` keys.
pub const fn px_at(cap: usize) -> usize {
    MAP_AT + 4 * cap
}

/// Word `w` of pattern `p`'s entry in a map of `cap` keys.
pub fn px_word(map: &[u8], cap: usize, p: usize, w: usize) -> u32 {
    word::<u32>(map, px_at(cap) + 4 + 4 * (PX_WORDS * p + w))
}

/// The mask of the columns step `st` knows (a read, a symbol or a number): the pattern it probes its relation by.
pub fn known_mask(chb: &[u8], st: &Step) -> u32 {
    (0..st.arity).filter(|&i| matches!(st.col(chb, i).0, ch::TAG_READ | ch::TAG_SYM | ch::TAG_NUM)).fold(0, |m, i| m | 1 << i)
}

/// A row's bucket hash under pattern `(k, mask)`: its masked columns' values, `value(c)` column `c`'s.
pub fn px_hash(k: u32, mask: u32, value: impl Fn(usize) -> i64) -> u32 {
    let mut vals = [0i64; ch::MAX_ARITY];
    let mut n = 0;
    for c in 0..ch::MAX_ARITY {
        if mask >> c & 1 != 0 {
            vals[n] = value(c);
            n += 1;
        }
    }
    row_hash(k | mask << 8, &vals[..n])
}

/// The patterns group `group`'s component is probed by: each step past a term's source or a check's given row that
/// reads a levelled output of the group, its output and its known columns' mask, each once (`None`: more than
/// `PX_MAX`). A check reads the rows the run added as a term does: a row risen in a removal is read only so (no round
/// takes it as a source), at its new level.
pub fn px_patterns(chb: &[u8], rels: &[u8], group: u32) -> Option<([(u32, u32); PX_MAX], usize)> {
    let (mut pats, mut n) = ([(0u32, 0u32); PX_MAX], 0usize);
    for x in ch::list(chb, ch::CH_TERMS_AT).chain(ch::list(chb, ch::CH_RECHECKS_AT)) {
        let mut p = 1;
        while let Some(st) = step_of(chb, x, p).filter(|st| !is_end(st)) {
            p += 1;
            if st.view() != ch::WHERE_TRACE || st.op == ch::OP_GIVEN || st.op == ch::OP_FILTER || st.side() == ch::SIDE_CHANGE {
                continue;
            }
            let Some(e) = rel_find(rels, st.rel) else { continue };
            let out = rel(rels, e, RL_OUT);
            if out == NONE32 || out / OUTS as u32 != group || !levelled(rels, out) {
                continue;
            }
            let pat = (out % OUTS as u32, known_mask(chb, &st));
            if pats[..n].contains(&pat) {
                continue;
            }
            if n == PX_MAX {
                return None;
            }
            pats[n] = pat;
            n += 1;
        }
    }
    Some((pats, n))
}

/// A map's facts by meaning: its keys' count, its entries as a set (where a key lies is the device's race), and each
/// pattern index's words, then each bucket's places as a set (their order in it the writers' race).
#[cfg(any(test, feature = "facts"))]
pub fn map_facts(map: &[u8]) -> alloc::vec::Vec<alloc::vec::Vec<i64>> {
    use alloc::vec::Vec;
    if map.len() < MAP_AT {
        return Vec::new();
    }
    let cap = word::<u32>(map, MAP_CAP_AT) as usize;
    if cap == 0 {
        return Vec::new();
    }
    let mut entries: Vec<i64> = (0..cap).map(|h| i64::from(word::<u32>(map, MAP_AT + 4 * h))).filter(|&x| x != 0).collect();
    entries.sort_unstable();
    let mut rows = alloc::vec![alloc::vec![cap as i64], entries];
    for p in 0..word::<u32>(map, px_at(cap)) as usize {
        rows.push((0..PX_WORDS).map(|w| i64::from(px_word(map, cap, p, w))).collect());
        let (nb, buckets, nx) = (px_word(map, cap, p, PX_NB) as usize, px_word(map, cap, p, PX_BUCKETS) as usize, px_word(map, cap, p, PX_NEXT) as usize);
        for b in 0..nb {
            let mut places = Vec::new();
            let mut x = word::<u32>(map, buckets + 4 * b);
            while x != 0 {
                places.push(i64::from(x - 1));
                x = word::<u32>(map, nx + 4 * (x - 1) as usize);
            }
            if !places.is_empty() {
                places.sort_unstable();
                places.insert(0, b as i64);
                rows.push(places);
            }
        }
    }
    rows
}

/// Output `k`'s row `row` (its key's columns), at `place` in its runs, pushed on its bucket of each of its patterns.
fn px_insert(map: &mut [u8], cap: usize, k: u32, place: u32, row: &[i64]) {
    for p in 0..word::<u32>(map, px_at(cap)) as usize {
        if px_word(map, cap, p, PX_K) != k {
            continue;
        }
        let (mask, nb) = (px_word(map, cap, p, PX_MASK), px_word(map, cap, p, PX_NB));
        let b = px_word(map, cap, p, PX_BUCKETS) as usize + 4 * (px_hash(k, mask, |c| row[c]) & (nb - 1)) as usize;
        let nx = px_word(map, cap, p, PX_NEXT) as usize;
        set_word::<u32>(map, nx + 4 * place as usize, word::<u32>(map, b));
        set_word::<u32>(map, b, place + 1);
    }
}

/// The map's slot and entry holding output `k`'s key `key` (a row's columns less its level): `Err` the first empty
/// slot from its hash (`None`: the map is not sized).
pub fn map_slot(env: &Env<'_>, k: u32, key: &[i64]) -> Result<(usize, u32), Option<usize>> {
    let cap = if env.fix.cands.is_empty() { 0 } else { word::<u32>(env.fix.cands, CD_MAPCAP_AT) as usize };
    if cap == 0 {
        return Err(None);
    }
    let mut h = row_hash(k, key) as usize & (cap - 1);
    loop {
        let x = word::<u32>(env.fix.map, MAP_AT + 4 * h);
        if x == 0 {
            return Err(Some(h));
        }
        if x >> MAP_SHIFT & 7 == k && map_holds(env, k, x, key) {
            return Ok((h, x));
        }
        h = (h + 1) & (cap - 1);
    }
}

/// Whether entry `x` of output `k` holds key `key`: its row's columns, in the runs or the candidate's kept row.
fn map_holds(env: &Env<'_>, k: u32, x: u32, key: &[i64]) -> bool {
    let place = (x & MAP_PLACE) as usize - 1;
    if x & MAP_CAND != 0 {
        let e = cand(env.fix.cands, place, CW_REL) as usize;
        let s = env.state(e, rel(env.rels, e, RL_BEFORE)).expect("a candidate's kept state");
        let id = RowId::new(cand(env.fix.cands, place, CW_ROW));
        return key.iter().enumerate().all(|(c, &v)| env.cell(e, &s, id, c) == v);
    }
    let r = env.fix.runs(k as usize).expect("a row the map holds, written");
    key.iter().enumerate().all(|(c, &v)| r.get(place, c) == v)
}

/// The slot of the map that output `k`'s key `key` takes: the one holding it, or its first empty one.
fn map_place(env: &Env<'_>, k: u32, key: &[i64]) -> usize {
    match map_slot(env, k, key) {
        Ok((h, _)) => h,
        Err(h) => h.expect("a run of rounds' map, sized"),
    }
}

/// Tuple `t`'s head row, ending at `st`.
fn row_of(env: &Env<'_>, t: &[u32], st: &Step) -> Row {
    let widest = word::<u32>(env.chb, ch::CH_WIDEST_AT) as usize;
    if wave_of(env.chb, t[T_CHAIN]) == ch::WAVE_SINGLE {
        let rows = |l: u32| xvalue_at(env, t, l);
        let d = env.tdoc(t, &rows);
        head_row(env.chb, &d, &t[T_COLS..T_COLS + widest], st)
    } else {
        xhead_row(env, t, st)
    }
}

/// `count`: a lane a tuple: one that ends its chain at a head of the group a candidate (any other untagged); a recheck's
/// end marks its candidate derived, with the highest `LEVEL_TOP − level` of its derivations (a recursive row's level
/// when it is levelled again, 0364). A cross-file head of no output bound, or a counted one of no counts bound in its
/// group, is refused.
fn head_count(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    let mut why = 0;
    for i in tile.items() {
        let check = {
            let (r, [fin]) = c.views(HEAD_READS, [H_IN]);
            let env = henv(table, &r, w.group);
            let t = tuple(fin, i);
            // Every tuple's tag its own: a head of the group's a candidate, any other none (another group's launch
            // may have tagged it).
            let (mut g, mut check) = (0, None);
            match end_of(r[0], r[2], &t, w.p, w.group) {
                Some(End::Head { .. }) => g = K_HEAD << TAG_SHIFT | 1,
                Some(End::Check) => check = Some((t[T_DOC] as usize, LEVEL_TOP - level_of(&env, &t) as u32)),
                Some(End::Unbound) => why = WHY_HEAD_UNBOUND,
                Some(End::Misbound) => why = WHY_COUNTS_GROUP,
                None => {}
            }
            set_tuple_word(fin, i, T_TAG, g);
            check
        };
        if let Some((k, d)) = check {
            let ([], [cands]) = c.views([], [H_CANDS]);
            set_cand(cands, k, CW_DERIVED, cand(cands, k, CW_DERIVED).max(d));
        }
    }
    if why != 0 {
        refuse(c, H_CANDS, why);
    }
}

/// The byte of the set's entry `e`'s word `w`.
pub const fn slot_at(e: usize, w: usize) -> usize {
    SET_TABLE_AT + 4 * (SET_WORDS * e + w)
}

/// The byte of the set's entry `e`'s row: its claimant's head row, every column (`claim`'s), past the table of `cap`
/// entries, `width` columns an entry. The key the head's probes of a before state take whole, so that a probe finds
/// its row, whatever its first columns hold (a constant of the head's: every row's).
pub const fn set_row_at(cap: usize, width: usize, e: usize) -> usize {
    slot_at(cap, 0) + 8 * width * e
}

/// `size`: one item. The set's table, twice the candidates (a power of two, 16 the least), emptied, and its rows as
/// wide as the widest head row; with windowed heads (S4c), its group table, twice their candidates, emptied, and the
/// rows as wide as a group's or a value's slots past its key.
fn head_size(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = wave_p(c).p;
    let (cand, width, wins) = {
        let (fin, chb) = (c.read(H_IN), c.read(H_CHAIN));
        let heads = (0..frame_len(fin)).filter(|&i| tag(fin, i) >> TAG_SHIFT == K_HEAD);
        heads.fold((0usize, 0usize, 0usize), |(n, w, g), i| match step_of(chb, tuple(fin, i)[T_CHAIN], p) {
            Some(st) if windowed(&st) => (n + 1, w.max(st.arity + VR_SLOTS).max(st.arity - 1 + GR_SLOTS), g + 1),
            st => (n + 1, w.max(st.map_or(0, |st| st.arity)), g),
        })
    };
    let cap = (2 * cand).max(16).next_power_of_two();
    let gcap = if wins > 0 { (2 * wins).max(16).next_power_of_two() } else { 0 };
    if !c.reach(H_SET, set_bytes(cap, width, gcap)) {
        return;
    }
    let ([], [set]) = c.views([], [H_SET]);
    set_word::<u32>(set, SET_CAP_AT, cap as u32);
    set_word::<u32>(set, SET_WIDTH_AT, width as u32);
    set_word::<u32>(set, SET_GCAP_AT, gcap as u32);
    for e in 0..cap * SET_WORDS {
        set_word::<u32>(set, SET_TABLE_AT + 4 * e, 0);
    }
    let l = SetL::of(set);
    for e in 0..gcap * SET_WORDS {
        set_word::<u32>(set, l.gslot(0, 0) + 4 * e, 0);
    }
}

/// A head tuple's key in the set: its output with its sign (bit 31 for −1; none for a counted row, whose signs are
/// summed), its row and arity, its relation's entry and its counts'.
#[derive(Clone, Copy)]
struct Key {
    port: u32,
    row: Row,
    arity: usize,
    e: Option<usize>,
    counts: Option<(usize, u32)>,
    sign: i32,
    /// A `group`'s (`grouped`): its key is `X`, the row's columns but the last (`arity` theirs), its weight
    /// `sign · row[arity]`.
    grouped: bool,
    /// A windowed head's (S4c): its signs summed by `(X, x)`, as a counted row's.
    windowed: bool,
}

fn key_of(env: &Env<'_>, rels: &[u8], fin: &[u8], i: usize, p: u32, group: u32) -> Key {
    let t = tuple(fin, i);
    let Some(End::Head { st, out, e, counts }) = end_of(env.chb, rels, &t, p, group) else { unreachable!("a candidate ends its chain at a head") };
    let sign = t[T_SIGN] as i32;
    let (grouped, windowed) = (grouped(&st), windowed(&st));
    let neg = if counts.is_none() && !grouped && !windowed { u32::from(sign < 0) << 31 } else { 0 };
    Key { port: out | neg, row: row_of(env, &t, &st), arity: st.arity - usize::from(grouped), e, counts, sign, grouped, windowed }
}

/// A `group`'s 64-bit sum at its entry `h`: words `SET_SUM` (low) and `SET_C0` (high), added to by its derivations
/// (the device's two 32-bit atomic adds, a carry into the high word when the low wraps: `wv_add64`).
fn group_sum(set: &[u8], h: usize) -> i64 {
    (u64::from(word::<u32>(set, slot_at(h, SET_SUM))) | u64::from(word::<u32>(set, slot_at(h, SET_C0))) << 32) as i64
}

/// A `group`'s value before at its entry `h`, `settle`'s (0: no row of its key): its set row's last column, past `X`.
fn group_v0(set: &[u8], h: usize, nx: usize) -> i64 {
    let (cap, width) = (word::<u32>(set, SET_CAP_AT) as usize, word::<u32>(set, SET_WIDTH_AT) as usize);
    word::<i64>(set, set_row_at(cap, width, h) + 8 * nx)
}

/// A `group`'s claimant's key, its entry and its value before and after, when tuple `i` is one.
fn group_claim(env: &Env<'_>, rels: &[u8], fin: &[u8], set: &[u8], i: usize, p: u32, group: u32) -> Option<(Key, usize, i64, i64)> {
    if tag(fin, i) >> TAG_SHIFT != K_HEAD {
        return None;
    }
    let t = tuple(fin, i);
    let Some(End::Head { st, .. }) = end_of(env.chb, rels, &t, p, group) else { return None };
    if !grouped(&st) {
        return None;
    }
    let k = key_of(env, rels, fin, i, p, group);
    let h = find(env, rels, fin, set, k.port, &k.row[..k.arity], p, group)?;
    if word::<u32>(set, slot_at(h, SET_CLAIM)) != i as u32 + 1 {
        return None;
    }
    let v0 = group_v0(set, h, k.arity);
    Some((k, h, v0, v0.wrapping_add(group_sum(set, h))))
}

/// The rows a `group` writes: `−(X, v0)` where `v0` is not 0, `+(X, v1)` where `v1` is not 0, none when they are equal.
const fn group_rows(v0: i64, v1: i64) -> u32 {
    if v0 == v1 { 0 } else { (v0 != 0) as u32 + (v1 != 0) as u32 }
}

/// The set's entry holding key `port` and `row` (its every column), probed from its hash: `Some` its entry, or `None`
/// at the first empty one.
#[allow(clippy::too_many_arguments)] // The head's reads, as `key_of` takes them, and the key.
fn find(env: &Env<'_>, rels: &[u8], fin: &[u8], set: &[u8], port: u32, row: &[i64], p: u32, group: u32) -> Option<usize> {
    let mask = word::<u32>(set, SET_CAP_AT) as usize - 1;
    let mut h = row_hash(port, row) as usize & mask;
    loop {
        let k = word::<u32>(set, slot_at(h, SET_CLAIM));
        if k == 0 {
            return None;
        }
        let o = key_of(env, rels, fin, k as usize - 1, p, group);
        if o.port == port && o.row[..o.arity] == *row {
            return Some(h);
        }
        h = (h + 1) & mask;
    }
}

/// `claim`: a lane a candidate: its row into the set's table (open addressing, an entry a candidate's place plus one),
/// unless another candidate holds it (its output, sign and row), when it writes nothing (`UNPLACED`). Whichever claims
/// a row first is its claimant (the device claims by compare-and-swap): the rows written are the same. A counted row's
/// every candidate adds its sign to the entry's sum. A set row derived (+1) that the head's before state holds writes
/// nothing, and one lost (−1) that it does not hold.
fn head_claim(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    let (r, [fin, set]) = c.views(HEAD_READS, [H_IN, H_SET]);
    let env = henv(table, &r, w.group);
    let rels = r[2];
    let mask = word::<u32>(set, SET_CAP_AT) as usize - 1;
    for i in tile.items() {
        if tag(fin, i) >> TAG_SHIFT != K_HEAD {
            continue;
        }
        let k = key_of(&env, rels, fin, i, w.p, w.group);
        let row = &k.row[..k.arity];
        let mut h = row_hash(k.port, row) as usize & mask;
        let claimed = loop {
            let at = slot_at(h, SET_CLAIM);
            let x = word::<u32>(set, at);
            if x == 0 {
                set_word::<u32>(set, at, i as u32 + 1);
                // Its row, the key its probes take whole (`set_row_at`).
                let (cap, width) = (mask + 1, word::<u32>(set, SET_WIDTH_AT) as usize);
                for (j, &v) in row.iter().enumerate() {
                    set_word::<i64>(set, set_row_at(cap, width, h) + 8 * j, v);
                }
                break true;
            }
            let o = key_of(&env, rels, fin, x as usize - 1, w.p, w.group);
            if o.port == k.port && o.row[..o.arity] == *row {
                break false;
            }
            h = (h + 1) & mask;
        };
        // A windowed head's derivation (S4c) claims its group's entry too, by `X`.
        if let Some(wn) = win_of(env.chb, rels, &tuple(fin, i), w.p, w.group) {
            let (l, x) = (SetL::of(set), &row[..wn.nx]);
            let mut g = row_hash(wn.gout, x) as usize & (l.gcap - 1);
            loop {
                let at = l.gslot(g, SET_CLAIM);
                let o = word::<u32>(set, at);
                if o == 0 {
                    set_word::<u32>(set, at, i as u32 + 1);
                    for (j, &v) in x.iter().enumerate() {
                        set_word::<i64>(set, l.grow(g) + 8 * j, v);
                    }
                    break;
                }
                if group_key(&env, rels, fin, o as usize - 1, w.p, w.group).is_some_and(|(out, r)| out == wn.gout && r[..wn.nx] == *x) {
                    break;
                }
                g = (g + 1) & (l.gcap - 1);
            }
        }
        let writes = if k.grouped {
            // A `group`'s derivation: its weight into its entry's 64-bit sum.
            let sum = group_sum(set, h).wrapping_add(i64::from(k.sign).wrapping_mul(k.row[k.arity]));
            set_word::<u32>(set, slot_at(h, SET_SUM), sum as u32);
            set_word::<u32>(set, slot_at(h, SET_C0), (sum >> 32) as u32);
            claimed
        } else if k.counts.is_some() || k.windowed {
            let at = slot_at(h, SET_SUM);
            set_word::<u32>(set, at, word::<u32>(set, at).wrapping_add(k.sign as u32));
            claimed
        } else {
            let out = k.port & !(1 << 31);
            let levels = levelled(rels, w.group * OUTS as u32 + out);
            if levels {
                let at = slot_at(h, SET_LEVEL);
                let l = LEVEL_TOP - level_of(&env, &tuple(fin, i)) as u32;
                set_word::<u32>(set, at, word::<u32>(set, at).max(l));
            }
            let held = || k.e.is_some_and(|e| held_before(&env, e, row).is_some());
            if levels && env.fix.round != 0 {
                // A component's key once in the run (0364, Δfix): a row lost is a candidate when its key is not yet
                // known (`settle` asks whether it is kept, and at a level its lost derivations held); a row derived is
                // written when not kept, or when gone for now and not levelled again (its entry the row gone).
                let entry = map_slot(&env, out, row).ok().map(|(_, x)| x);
                claimed
                    && match (k.sign < 0, entry) {
                        (true, None) => true,
                        (true, Some(_)) => false,
                        (false, None) => !held(),
                        (false, Some(x)) => x & MAP_CAND == 0 && env.fix.runs(out as usize).expect("a row the map holds").diff((x & MAP_PLACE) as usize - 1) < 0,
                    }
            } else {
                claimed && k.e.is_none_or(|_| held() == (k.sign < 0))
            }
        };
        if !writes {
            set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | UNPLACED);
        }
    }
}

/// A counted row's count in its counts' before state (0: none).
pub fn count_before(env: &Env<'_>, ce: usize, row: &[i64]) -> i64 {
    let Some(s) = env.state(ce, rel(env.rels, ce, RL_BEFORE)) else { return 0 };
    held_in(&s, row).map_or(0, |id| Read::get(&s, id, ColumnIndex::new(row.len() as u16)))
}

/// The row of state `s` whose first columns hold `row`: one probe by all of them (the device's from the set's entry,
/// `wv_held_in`), the canonical order's range on the whole key.
fn held_in(s: &View<'_>, row: &[i64]) -> Option<RowId> {
    let cols: [ColumnIndex; ch::MAX_ARITY] = core::array::from_fn(|c| ColumnIndex::new(c as u16));
    Read::matching(s, &cols[..row.len()], row).next()
}

/// `settle`: a lane a claimant, once every sign is summed. A counted row: its count before, by one probe of its counts;
/// its row written only when its count leaves 0 or reaches it (`NOROW` else). A set row lost (−1) that this run also
/// derived (+1) is no candidate (0328's gain rule). A component's row lost in a run of rounds is a candidate only when
/// the before state holds it at a level one of its lost derivations reached (the least its claimants gave, `claim`'s):
/// a derivation above its level held it at none, and its level stands on its others (0364's witness).
fn head_settle(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    let mut refused = false;
    {
        let (r, [fin, set, cache]) = c.views(HEAD_READS, [H_IN, H_SET, H_CACHE]);
        let (env, rels) = (henv(table, &r, w.group), r[2]);
        for i in tile.items() {
            if tag(fin, i) != K_HEAD << TAG_SHIFT | 1 {
                continue;
            }
            let k = key_of(&env, rels, fin, i, w.p, w.group);
            let row = &k.row[..k.arity];
            if k.grouped {
                // A `group`: its value before, one probe of its relation's before state by `X` (0: none), into its set
                // row's last column; no row written where its sum is 0.
                let h = find(&env, rels, fin, set, k.port, row, w.p, w.group).expect("a claimant's entry");
                let v0 = k.e.and_then(|e| {
                    let s = env.state(e, rel(rels, e, RL_BEFORE))?;
                    held_in(&s, row).map(|id| Read::get(&s, id, ColumnIndex::new(k.arity as u16)))
                });
                let (cap, width) = (word::<u32>(set, SET_CAP_AT) as usize, word::<u32>(set, SET_WIDTH_AT) as usize);
                set_word::<i64>(set, set_row_at(cap, width, h) + 8 * k.arity, v0.unwrap_or(0));
                if group_sum(set, h) == 0 {
                    set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | NOROW);
                }
                continue;
            }
            if let Some(wn) = win_of(env.chb, rels, &tuple(fin, i), w.p, w.group) {
                refused |= !settle_windowed(&env, rels, fin, set, cache, i, &wn, &k, w.mode, w.p, w.group);
                continue;
            }
            match k.counts {
                Some((ce, _)) => {
                    let h = find(&env, rels, fin, set, k.port, row, w.p, w.group).expect("a claimant's entry");
                    let c0 = count_before(&env, ce, row);
                    let c1 = c0 + i64::from(word::<u32>(set, slot_at(h, SET_SUM)) as i32);
                    if c1 < 0 {
                        refused = true;
                        continue;
                    }
                    set_word::<u32>(set, slot_at(h, SET_C0), c0 as u32);
                    if (c0 == 0) == (c1 == 0) {
                        set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | NOROW);
                    }
                }
                None if k.sign < 0 && k.e.is_some() => {
                    let out = k.port & !(1 << 31);
                    let gain = find(&env, rels, fin, set, out, row, w.p, w.group).is_some();
                    let unheld = levelled(rels, w.group * OUTS as u32 + out) && env.fix.round != 0 && {
                        let e = k.e.expect("a lost row's relation");
                        let h = find(&env, rels, fin, set, k.port, row, w.p, w.group).expect("a claimant's entry");
                        let least = i64::from(LEVEL_TOP - word::<u32>(set, slot_at(h, SET_LEVEL)));
                        held_before(&env, e, row).is_none_or(|id| {
                            let s = env.state(e, rel(rels, e, RL_BEFORE)).expect("a kept row's state");
                            least > Read::get(&s, id, ColumnIndex::new(rel(rels, e, RL_ARITY) as u16 - 1))
                        })
                    };
                    if gain || unheld {
                        set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | UNPLACED);
                    }
                }
                None => {}
            }
        }
    }
    if refused {
        refuse(c, H_CANDS, WHY_COUNT_BELOW);
    }
}

/// A counted claimant's entry, its sum and its counts before and after, when tuple `i` is one.
fn counted_claim(env: &Env<'_>, rels: &[u8], fin: &[u8], set: &[u8], i: usize, p: u32, group: u32) -> Option<(Key, usize, i64, i64)> {
    let g = tag(fin, i);
    if g >> TAG_SHIFT != K_HEAD {
        return None;
    }
    let t = tuple(fin, i);
    let Some(End::Head { counts: Some(_), .. }) = end_of(env.chb, rels, &t, p, group) else { return None };
    let k = key_of(env, rels, fin, i, p, group);
    let h = find(env, rels, fin, set, k.port, &k.row[..k.arity], p, group)?;
    if word::<u32>(set, slot_at(h, SET_CLAIM)) != i as u32 + 1 {
        return None;
    }
    let sum = i64::from(word::<u32>(set, slot_at(h, SET_SUM)) as i32);
    let c0 = i64::from(word::<u32>(set, slot_at(h, SET_C0)));
    Some((k, h, c0, c0 + sum))
}

/// `scan`: one item. The lost rows' places among the candidates (the block grown to them); each counted row's counts'
/// places, its count before gone and its count after added; then each output's rows claimed in its runs at once, each
/// writer's place in the frame's order (`UNPLACED`: its runs had no room; the claim counts what was needed, and the
/// driver runs the step again). The rows written are the run's work.
fn head_scan(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    let table = c.table;
    // A writer: its output, and whether it is a candidate (a set row lost). A `group`'s claimant writes its rows
    // apart (`group_claim`).
    let writer = |chb: &[u8], rels: &[u8], fin: &[u8], i: usize| {
        (tag(fin, i) == K_HEAD << TAG_SHIFT | 1)
            .then(|| {
                let t = tuple(fin, i);
                let Some(End::Head { st, out, counts, .. }) = end_of(chb, rels, &t, w.p, w.group) else { unreachable!("a writer ends its chain at a head") };
                (!grouped(&st)).then_some((out, counts.is_none() && (t[T_SIGN] as i32) < 0))
            })
            .flatten()
    };
    let (mut n, mut cn, mut lost) = ([0u32; OUTS], [0u32; OUTS], 0u32);
    {
        let (r, []) = c.views(HEAD_READS_ENDS, []);
        let env = henv(table, &r, w.group);
        let (chb, rels, fin, set) = (r[0], r[2], r[6 + OUTS], r[7 + OUTS]);
        for i in 0..frame_len(fin) {
            match writer(chb, rels, fin, i) {
                Some((_, true)) => lost += 1,
                Some((out, false)) => n[out as usize] += 1,
                None => {}
            }
            if let Some((Key { counts: Some((_, cout)), .. }, _, c0, c1)) = counted_claim(&env, rels, fin, set, i, w.p, w.group)
                && c0 != c1
            {
                cn[cout as usize] += u32::from(c0 > 0) + u32::from(c1 > 0);
            }
            if tag(fin, i) == K_HEAD << TAG_SHIFT | 1
                && let Some((k, _, v0, v1)) = group_claim(&env, rels, fin, set, i, w.p, w.group)
            {
                n[(k.port & !(1 << 31)) as usize] += group_rows(v0, v1);
            }
            // A windowed group's claimant (S4c): its `G` rows, its rederive candidate.
            if let Some((wn, g, _)) = group_claimant(&env, rels, fin, set, i, w.p, w.group) {
                let rows = GroupRows::of(set, &wn, g, w.mode);
                n[wn.gout as usize] += rows.rows();
                lost += u32::from(rows.cand);
            }
        }
    }
    let mut cbase = cands_len(c.read(H_CANDS)) as u32;
    if lost > 0 && !c.reach(H_CANDS, cands_bytes(cbase as usize + lost as usize)) {
        return;
    }
    // The component's map, sized once in the run (its first round's head): twice the rows its outputs' runs hold, so
    // it is never full (a run past its room runs again, at a room grown). Reached before any place is claimed: a scan
    // that returns for room has claimed none.
    // Its keys: the rows the runs can hold, and the kept rows (each at most a candidate). Past them, the run's rows'
    // pattern indexes (`px_at`): a bucket table of twice its output's runs' room a pattern, and a next word a place.
    let sized = {
        let (cands, rels, chb) = (c.read(H_CANDS), c.read(H_RELS), c.read(H_CHAIN));
        let own = |k: usize| levelled(rels, w.group * OUTS as u32 + k as u32);
        (word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_MAPCAP_AT) == 0 && (0..OUTS).any(own)).then(|| {
            let rows: usize = (0..OUTS).filter(|&k| own(k)).filter_map(|k| Runs::of(c.read(H_RUNS + k)).map(|r| r.head.cap as usize)).sum();
            let kept: usize = (0..rels_len(rels))
                .filter(|&e| rel(rels, e, RL_OUT) != NONE32 && rel(rels, e, RL_OUT) / OUTS as u32 == w.group && own(rel(rels, e, RL_OUT) as usize % OUTS))
                .filter(|&e| rel(rels, e, RL_BEFORE) != NONE32)
                .map(|e| View::chain(table, Some(rel(rels, e, RL_BEFORE)), rel(rels, e, RL_ARITY) as usize).map_or(0, |v| Read::end(&v).get() as usize))
                .sum();
            let cap = (2 * (rows + kept)).max(16).next_power_of_two();
            let pats = px_patterns(chb, rels, w.group);
            let mut at = px_at(cap) + 4 + 4 * PX_WORDS * PX_MAX;
            let mut entries = [[0u32; PX_WORDS]; PX_MAX];
            if let Some((pats, n)) = pats {
                for (q, &(k, mask)) in pats[..n].iter().enumerate() {
                    let places = Runs::of(c.read(H_RUNS + k as usize)).map_or(0, |r| r.head.cap as usize);
                    let nb = (2 * places).max(16).next_power_of_two();
                    entries[q] = [k, mask, nb as u32, at as u32, (at + 4 * nb) as u32];
                    at += 4 * (nb + places);
                }
            }
            (cap, pats.map(|p| p.1), entries, at)
        })
    };
    if let Some((cap, pats, entries, end)) = sized {
        let Some(n) = pats else {
            refuse(c, H_CANDS, WHY_FIX_PATTERNS);
            return;
        };
        if !c.reach(H_MAP, end) {
            return;
        }
        let ([], [map, cands]) = c.views([], [H_MAP, H_CANDS]);
        for h in 0..cap {
            set_word::<u32>(map, MAP_AT + 4 * h, 0);
        }
        set_word::<u32>(map, MAP_CAP_AT, cap as u32);
        set_word::<u32>(map, px_at(cap), n as u32);
        for (q, e) in entries[..n].iter().enumerate() {
            for (x, &v) in e.iter().enumerate() {
                set_word::<u32>(map, px_at(cap) + 4 + 4 * (PX_WORDS * q + x), v);
            }
            for b in 0..e[PX_NB] as usize {
                set_word::<u32>(map, e[PX_BUCKETS] as usize + 4 * b, 0);
            }
        }
        set_word::<u32>(cands, CD_MAPCAP_AT, cap as u32);
    }
    // Each output's rows: a head's, or a counted head's counts (a relation of its own, never a head's slot too).
    let (mut base, mut cbases) = ([UNPLACED; OUTS], [UNPLACED; OUTS]);
    for k in 0..OUTS {
        let ([], [runs]) = c.views([], [H_RUNS + k]);
        if n[k] > 0 {
            base[k] = runs_claim_in(runs, n[k]).unwrap_or(UNPLACED);
        }
        if cn[k] > 0 {
            cbases[k] = runs_claim_in(runs, cn[k]).unwrap_or(UNPLACED);
        }
    }
    let ([chb, docs, rels, r0, r1, r2, r3, r4, r5, r6, r7, vals], [fin, cands, set]) =
        c.views([H_CHAIN, H_DOCS, H_RELS, H_RUNS, H_RUNS + 1, H_RUNS + 2, H_RUNS + 3, H_RUNS + 4, H_RUNS + 5, H_RUNS + 6, H_RUNS + 7, H_VALS], [H_IN, H_CANDS, H_SET]);
    let env = Env::new(chb, table, docs, rels, Fix::bare(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7]), vals);
    let mut written = 0u64;
    for i in 0..frame_len(fin) {
        if let Some((Key { counts: Some((_, cout)), .. }, h, c0, c1)) = counted_claim(&env, rels, fin, set, i, w.p, w.group)
            && c0 != c1
        {
            let b = &mut cbases[cout as usize];
            set_word::<u32>(set, slot_at(h, SET_CPLACE), *b);
            let rows = u32::from(c0 > 0) + u32::from(c1 > 0);
            if *b != UNPLACED {
                *b += rows;
                written += u64::from(rows);
            }
        }
        // A `group`'s claimant: its rows' first place (`NOROW` kept: none).
        if tag(fin, i) == K_HEAD << TAG_SHIFT | 1
            && let Some((k, _, v0, v1)) = group_claim(&env, rels, fin, set, i, w.p, w.group)
        {
            let b = &mut base[(k.port & !(1 << 31)) as usize];
            let place = *b;
            if *b != UNPLACED {
                *b += group_rows(v0, v1);
                written += u64::from(group_rows(v0, v1));
            }
            set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | place);
            continue;
        }
        let place = match writer(chb, rels, fin, i) {
            Some((_, true)) => {
                cbase += 1;
                Some(cbase - 1)
            }
            Some((out, false)) => {
                let b = &mut base[out as usize];
                let place = *b;
                if *b != UNPLACED {
                    *b += 1;
                    written += 1;
                }
                Some(place)
            }
            None => None,
        };
        if let Some(place) = place {
            set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | place);
        }
        // A windowed group's claimant: its group's places, after its value's.
        if let Some((wn, g, _)) = group_claimant(&env, rels, fin, set, i, w.p, w.group) {
            let rows = GroupRows::of(set, &wn, g, w.mode);
            written += place_group(set, g, &wn, &rows, &mut base, &mut cbase);
        }
    }
    set_word::<u32>(cands, CD_N_AT, cbase);
    add_work(cands, CD_WRITTEN_AT, written);
}

/// A set row lost: its relation's entry, its row in the before state, and its kept level (a component's; else 0).
type Lost = (usize, RowId, u32);

/// `write`: a lane a tuple of the head. A set row derived: at its place in its output's runs, its tuple's sign the
/// diff; a set row lost: a candidate, its relation's entry and its row in the before state (a recursive component's
/// pending, with its kept level, and in the map). A counted row's claimant: its row +1 when its count leaves 0 and −1
/// when it reaches 0, and in its counts' runs its count before −1 and its count after +1 (each where it is above 0).
fn head_write(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    for i in tile.items() {
        write_group(c, i, w.p, w.group, w.mode);
        let (out, mut row, mut arity, place, sign, cand_row, counted, own, slot) = {
            let (r, []) = c.views(HEAD_READS_ENDS, []);
            let env = henv(table, &r, w.group);
            let (chb, rels, fin, set) = (r[0], r[2], r[6 + OUTS], r[7 + OUTS]);
            let t = tuple(fin, i);
            if t[T_TAG] >> TAG_SHIFT != K_HEAD {
                continue;
            }
            let Some(End::Head { st, out, e, counts }) = end_of(chb, rels, &t, w.p, w.group) else { continue };
            let place = t[T_TAG] & TAG_MASK;
            // A windowed head's value: no row of its own (its group's, `write_group`).
            if windowed(&st) {
                continue;
            }
            if grouped(&st) {
                // A `group`'s claimant: `−(X, v0)` then `+(X, v1)`, each where it is not 0, from its place.
                let Some((k, _, v0, v1)) = group_claim(&env, rels, fin, set, i, w.p, w.group) else { continue };
                if place == UNPLACED || place == NOROW {
                    continue;
                }
                let mut row = k.row;
                let ([], [runs]) = c.views([], [H_RUNS + out as usize]);
                let mut at = place;
                for (v, diff) in [(v0, -1), (v1, 1)] {
                    if v != 0 {
                        row[k.arity] = v;
                        runs_set_in(runs, at, &row[..=k.arity], diff);
                        at += 1;
                    }
                }
                continue;
            }
            // A recursive relation's row carries its level, its last column (0364); and, in a run of rounds, is kept in
            // the component's map, so no later round writes it again.
            let level = levelled(rels, w.group * OUTS as u32 + out).then(|| {
                if counts.is_some() {
                    return level_of(&env, &t);
                }
                // The least its round's claimants gave the row (`claim`'s): its claimant's `find` reaches it.
                let k = key_of(&env, rels, fin, i, w.p, w.group);
                let h = find(&env, rels, fin, set, k.port, &k.row[..k.arity], w.p, w.group).expect("a claimant's entry");
                i64::from(LEVEL_TOP - word::<u32>(set, slot_at(h, SET_LEVEL)))
            });
            let own = level.is_some() && env.fix.round != 0;
            let (out, row, arity, place, sign, cand_row, counted, e): (u32, Row, usize, u32, i32, Option<Lost>, _, _) = if counts.is_some() {
                let Some((k, h, c0, c1)) = counted_claim(&env, rels, fin, set, i, w.p, w.group) else { continue };
                let cplace = word::<u32>(set, slot_at(h, SET_CPLACE));
                (out, k.row, k.arity, place, if c0 == 0 { 1 } else { -1 }, None, Some((k.counts.expect("counted").1, cplace, c0, c1)), None)
            } else {
                if place == UNPLACED {
                    continue;
                }
                let row = row_of(&env, &t, &st);
                let sign = t[T_SIGN] as i32;
                let cand_row = (sign < 0).then(|| {
                    let e = e.expect("a lost row's relation");
                    let id = held_before(&env, e, &row[..st.arity]).expect("a lost row the before state holds");
                    // A component's candidate: its kept level.
                    let lv = if own {
                        let s = env.state(e, rel(rels, e, RL_BEFORE)).expect("a kept row's state");
                        Read::get(&s, id, ColumnIndex::new(rel(rels, e, RL_ARITY) as u16 - 1)) as u32
                    } else {
                        0
                    };
                    (e, id, lv)
                });
                (out, row, st.arity, place, sign, cand_row, None, e)
            };
            // A component's key: the map's slot it takes. A row derived takes its key's entry when the before state
            // holds it (a probe, as the device asks it: `wv_map_set`'s `known`), else an empty slot.
            let slot = (own && counted.is_none()).then(|| {
                if sign > 0 {
                    let known = e.is_some_and(|e| held_before(&env, e, &row[..arity]).is_some());
                    debug_assert_eq!(known, map_slot(&env, out, &row[..arity]).is_ok(), "a key the map holds is one the before state holds");
                }
                map_place(&env, out, &row[..arity])
            });
            (out, row, arity, place, sign, cand_row, counted, (own, level), slot)
        };
        // The key's columns, then the level: what the runs hold (`arity` the key's, `row[..arity + 1]` written).
        let key = arity;
        if let Some(l) = own.1 {
            row[arity] = l;
            arity += 1;
        }
        if let Some((cout, cplace, c0, c1)) = counted {
            if place != UNPLACED && place != NOROW {
                let ([], [runs]) = c.views([], [H_RUNS + out as usize]);
                runs_set_in(runs, place, &row[..arity], sign);
            }
            if c0 != c1 && cplace != UNPLACED {
                let ([], [runs]) = c.views([], [H_RUNS + cout as usize]);
                let mut at = cplace;
                let mut with = [0i64; ch::MAX_ARITY + 1];
                with[..key].copy_from_slice(&row[..key]);
                for (count, diff) in [(c0, -1), (c1, 1)] {
                    if count > 0 {
                        with[key] = count;
                        runs_set_in(runs, at, &with[..=key], diff);
                        at += 1;
                    }
                }
            }
            continue;
        }
        match cand_row {
            Some((e, id, lv)) => {
                let ([], [cands]) = c.views([], [H_CANDS]);
                let state = if own.0 { CS_PENDING } else { CS_NONE };
                for (w, v) in [e as u32, id.get(), 0, UNPLACED, lv, state, 0, 0].into_iter().enumerate() {
                    set_cand(cands, place as usize, w, v);
                }
                if let Some(h) = slot {
                    map_set(c, H_MAP, h, MAP_CAND | out << MAP_SHIFT | (place + 1));
                }
            }
            None => {
                let ([], [runs]) = c.views([], [H_RUNS + out as usize]);
                runs_set_in(runs, place, &row[..arity], sign);
                if let Some(h) = slot {
                    map_set(c, H_MAP, h, out << MAP_SHIFT | (place + 1));
                    if sign > 0 {
                        let ([cands], [map]) = c.views([H_CANDS], [H_MAP]);
                        px_insert(map, word::<u32>(cands, CD_MAPCAP_AT) as usize, out, place, &row[..key]);
                    }
                }
            }
        }
    }
}

/// The component's map (slot `map` of the launch) at slot `h`: entry `x`, a key's first or its latest (the device's
/// by compare-and-swap on an empty slot, a store on its own; a key is written once a launch, `claim`'s).
fn map_set(c: &mut Ctx<'_, '_, '_>, map: usize, h: usize, x: u32) {
    let ([], [map]) = c.views([], [map]);
    set_word::<u32>(map, MAP_AT + 4 * h, x);
}

// ---- min and max: a group's window (R14, S4c) ----------------------------------------------------------------------

/// A head step's aggregate's operator (`chains::AGG_*`; 0: none).
pub fn head_op(st: &Step) -> u32 {
    (st.wh & ch::HEAD_AGG_MASK) >> ch::HEAD_AGG_SHIFT
}

/// Whether a head step is a `min` or `max` body's (R14, S4c): `M(X, x)`, its derivations' signs summed by `(X, x)`
/// into its group's window (the stage's cache's, `window`), its group's extreme written to the aggregate's `G`.
pub fn windowed(st: &Step) -> bool {
    st.op == ch::OP_HEAD && matches!(head_op(st), ch::AGG_MIN | ch::AGG_MAX)
}

/// Whether chain `x` ends at a windowed head.
pub fn windowed_chain(chb: &[u8], x: u32) -> bool {
    step_of(chb, x, u32::MAX).is_some_and(|st| windowed(&st))
}

/// Whether a pass of mode `mode` keeps its windowed heads' windows in the stage's cache: a delta's terms, its rederive,
/// and a rebuild from the before states (`MODE_BUILD`). A cold run (the plain function) keeps none: each group's
/// extreme is its values' nearest.
pub const fn keeps(mode: u32) -> bool {
    matches!(mode, MODE_TERMS | MODE_REDERIVE | MODE_BUILD)
}

/// The aggregate's relation `part` (`chains::AGG_*`) beside its `M`, `m`: its entry, when the run binds it.
fn agg_entry(rels: &[u8], m: u32, part: u32) -> Option<usize> {
    rel_find(rels, m - ch::AGG_M + part)
}

/// The set's group table (S4c): its entries (0: none), past the rows of the head's table. An entry a group of a
/// windowed head, claimed by `X`: its claimant (a tuple, plus one); the window's change in values (`GW_DW`) and in the
/// bindings past it (`GW_DN`), 32-bit sums (the device's atomic adds); its entering values' list (`GW_LIST`: a value
/// entry plus one, 0 at its end; each value's next in its row, `VR_LINK`), linked by `settle` in any order and sorted
/// by the group's lane (`window`), so its links are its values' alone.
pub const SET_GCAP_AT: usize = BODY_AT + 8;
pub const GW_DW: usize = SET_SUM;
pub const GW_DN: usize = SET_C0;
pub const GW_LIST: usize = SET_CPLACE;
/// A group entry's row past its key `X` (8 bytes a slot): which of the cache's record and `G`'s row held the group
/// before (`HAS_*`), its window's values and bindings past it before (`w0 | n0 << 32`; a rederive's: none), the
/// window's room this step, its far end and its extreme before, its entering values (a 32-bit sum, `settle`'s); then
/// the lane's: its values and bindings past them after, its extreme after, its fate (`FATE_*`); `scan`'s places: `G`'s
/// rows' and its rederive candidate's.
pub const GR_HAS: usize = 0;
pub const GR_S0: usize = 1;
pub const GR_CAP: usize = 2;
pub const GR_FAR0: usize = 3;
pub const GR_G0: usize = 4;
pub const GR_NE: usize = 5;
pub const GR_S1: usize = 6;
pub const GR_G1: usize = 7;
pub const GR_FATE: usize = 8;
pub const GR_GP: usize = 9;
pub const GR_CAND: usize = 10;
pub const GR_SLOTS: usize = 11;
pub const HAS_REC: i64 = 1;
pub const HAS_G0: i64 = 2;
/// A group's fate: its window kept, the group gone (no binding left), or to rederive (its window emptied while
/// bindings lay past it: no `G` row this pass, a candidate for the rederive pass).
pub const FATE_KEEP: u32 = 0;
pub const FATE_GONE: u32 = 1;
pub const FATE_REDERIVE: u32 = 2;
/// A windowed value's entry's row past `(X, x)`: its next in its group's entering list (`GW_LIST`'s) and its group
/// entry.
pub const VR_LINK: usize = 0;
pub const VR_GROUP: usize = 1;
pub const VR_SLOTS: usize = 2;

/// The set's layout: its table's entries, its rows' width (8 bytes a column), its group table's entries.
#[derive(Clone, Copy)]
struct SetL {
    cap: usize,
    width: usize,
    gcap: usize,
}

impl SetL {
    fn of(set: &[u8]) -> SetL {
        SetL { cap: word::<u32>(set, SET_CAP_AT) as usize, width: word::<u32>(set, SET_WIDTH_AT) as usize, gcap: word::<u32>(set, SET_GCAP_AT) as usize }
    }
    fn row(&self, h: usize) -> usize {
        set_row_at(self.cap, self.width, h)
    }
    fn gslot(&self, g: usize, w: usize) -> usize {
        set_row_at(self.cap, self.width, self.cap) + 4 * (SET_WORDS * g + w)
    }
    fn grow(&self, g: usize) -> usize {
        set_row_at(self.cap, self.width, self.cap) + 4 * SET_WORDS * self.gcap + 8 * self.width * g
    }
}

/// The set's bytes past its header: the table and its rows, then the group table and its rows.
pub const fn set_bytes(cap: usize, width: usize, gcap: usize) -> usize {
    set_row_at(cap, width, cap) + gcap * (4 * SET_WORDS + 8 * width)
}

/// A windowed head's aggregate (S4c): its operator, its key's columns, its `M` (the cache's entries' name), `G`'s
/// entry and output (in the group), and its window's first room (its record's `AR_CAP0`).
#[derive(Clone, Copy)]
struct Win {
    op: u32,
    nx: usize,
    m: u32,
    ge: usize,
    gout: u32,
    cap0: u32,
}

/// Tuple `t`'s windowed head's aggregate, when it ends at one in group `group` (`end_of` checked `G` bound there).
fn win_of(chb: &[u8], rels: &[u8], t: &[u32], p: u32, group: u32) -> Option<Win> {
    let Some(End::Head { st, out, e: Some(ge), .. }) = end_of(chb, rels, t, p, group) else { return None };
    if !windowed(&st) {
        return None;
    }
    let (item, a) = (word::<u32>(chb, ch::chain_at(chb, t[T_CHAIN] as usize) + 36) as usize, ((st.rel & 0xFF) / ch::AGG_PARTS) as usize);
    Some(Win { op: head_op(&st), nx: st.arity - 1, m: st.rel, ge, gout: out, cap0: ch::agg_word(chb, item, a, ch::AR_CAP0) })
}

/// Tuple `j`'s group key, when it ends at a windowed head: its `G`'s output and its row (`X` its first columns).
fn group_key(env: &Env<'_>, rels: &[u8], fin: &[u8], j: usize, p: u32, group: u32) -> Option<(u32, Row)> {
    let t = tuple(fin, j);
    let Some(End::Head { st, out, .. }) = end_of(env.chb, rels, &t, p, group) else { return None };
    windowed(&st).then(|| (out, row_of(env, &t, &st)))
}

/// The group table's entry holding `G`'s output `gout`'s group `x`, probed from its hash: its entry, or `None` at the
/// first empty one.
#[allow(clippy::too_many_arguments)] // The head's reads, as `find` takes them, and the key.
fn group_find(env: &Env<'_>, rels: &[u8], fin: &[u8], set: &[u8], gout: u32, x: &[i64], p: u32, group: u32) -> Option<usize> {
    let l = SetL::of(set);
    let mask = l.gcap - 1;
    let mut g = row_hash(gout, x) as usize & mask;
    loop {
        let k = word::<u32>(set, l.gslot(g, SET_CLAIM));
        if k == 0 {
            return None;
        }
        if group_key(env, rels, fin, k as usize - 1, p, group).is_some_and(|(o, r)| o == gout && r[..x.len()] == *x) {
            return Some(g);
        }
        g = (g + 1) & mask;
    }
}

/// Tuple `i`'s group entry when it claimed one (its head windowed), with its aggregate and its row.
fn group_claimant(env: &Env<'_>, rels: &[u8], fin: &[u8], set: &[u8], i: usize, p: u32, group: u32) -> Option<(Win, usize, Row)> {
    let t = tuple(fin, i);
    if t[T_TAG] >> TAG_SHIFT != K_HEAD {
        return None;
    }
    let w = win_of(env.chb, rels, &t, p, group)?;
    let (_, row) = group_key(env, rels, fin, i, p, group)?;
    let g = group_find(env, rels, fin, set, w.gout, &row[..w.nx], p, group)?;
    (word::<u32>(set, SetL::of(set).gslot(g, SET_CLAIM)) == i as u32 + 1).then_some((w, g, row))
}

/// Group entry `g`'s slot `slot` (`GR_*`), its key `nx` columns.
fn gr(set: &[u8], g: usize, nx: usize, slot: usize) -> i64 {
    word::<i64>(set, SetL::of(set).grow(g) + 8 * (nx + slot))
}
fn set_gr(set: &mut [u8], g: usize, nx: usize, slot: usize, v: i64) {
    let at = SetL::of(set).grow(g) + 8 * (nx + slot);
    set_word::<i64>(set, at, v);
}
/// Value entry `h`'s slot `slot` (`VR_*`), its row `(X, x)` of `nx + 1` columns.
fn vr(set: &[u8], h: usize, nx: usize, slot: usize) -> i64 {
    word::<i64>(set, SetL::of(set).row(h) + 8 * (nx + 1 + slot))
}
fn set_vr(set: &mut [u8], h: usize, nx: usize, slot: usize, v: i64) {
    let at = SetL::of(set).row(h) + 8 * (nx + 1 + slot);
    set_word::<i64>(set, at, v);
}

/// A claimed value's count after: its count before (`SET_C0`, `settle`'s) and its signs' sum.
fn value_c1(set: &[u8], h: usize) -> i64 {
    i64::from(word::<u32>(set, slot_at(h, SET_C0))) + i64::from(word::<u32>(set, slot_at(h, SET_SUM)) as i32)
}

/// `HEAD_READS`, then the stage's cache (a windowed head's windows).
const HEAD_READS_CACHE: [usize; 7 + OUTS] = [H_CHAIN, H_DOCS, H_RELS, H_CANDS, H_RUNS, H_RUNS + 1, H_RUNS + 2, H_RUNS + 3, H_RUNS + 4, H_RUNS + 5, H_RUNS + 6, H_RUNS + 7, H_MAP, H_VALS, H_CACHE];

/// `groups`: a lane a tuple; a group's claimant (its head windowed): the group's state before, one probe of the
/// cache's group table by `(M, X)` (none: a new group, its room `cap₀`), into its entry's row. A rederive pass's group is
/// built fresh (nothing before) at twice its room; a cold run's keeps no window.
fn head_groups(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    let (r, [fin, set]) = c.views(HEAD_READS_CACHE, [H_IN, H_SET]);
    let (env, rels, cache) = (henv(table, &r, w.group), r[2], r[6 + OUTS]);
    for i in tile.items() {
        let Some((wn, g, row)) = group_claimant(&env, rels, fin, set, i, w.p, w.group) else { continue };
        let rec = if keeps(w.mode) { window::gfind(cache, wn.m, &row[..wn.nx]) } else { None };
        let (has, s0, cap, far, g0) = match rec {
            Some(e) => {
                let has = HAS_REC | if window::gf(cache, e, window::GE_FLAGS) & window::GF_G != 0 { HAS_G0 } else { 0 };
                let (cap, g0) = (i64::from(window::gf(cache, e, window::GE_CAP)), window::gv(cache, e, window::GE_G));
                if w.mode == MODE_REDERIVE {
                    (has, 0, 2 * cap, 0, g0)
                } else {
                    let s0 = i64::from(window::gf(cache, e, window::GE_W)) | i64::from(window::gf(cache, e, window::GE_N)) << 32;
                    (has, s0, cap, window::gv(cache, e, window::GE_FAR), g0)
                }
            }
            None => (0, 0, i64::from(wn.cap0), 0, 0),
        };
        for (slot, v) in [(GR_HAS, has), (GR_S0, s0), (GR_CAP, cap), (GR_FAR0, far), (GR_G0, g0), (GR_NE, 0)] {
            set_gr(set, g, wn.nx, slot, v);
        }
    }
}

/// `settle` of a windowed value's claimant (its count's sum done): in a group with bindings past its window, a value
/// past its far end moves the group's `n` alone; any other its support before (one probe of the cache's value table;
/// none in a rederive, whose group is fresh), its support after written where the window holds it (a value whose
/// support reaches 0 stays in its heap, dead, its entry's support 0), and it enters the window (its support leaves 0:
/// the group's `w` up one, the value linked into its entering list) or leaves it (`w` down one). No row of it is
/// written: its group's lane writes `G`. Whether its count went below 0.
#[allow(clippy::too_many_arguments)]
fn settle_windowed(env: &Env<'_>, rels: &[u8], fin: &mut [u8], set: &mut [u8], cache: &mut [u8], i: usize, wn: &Win, k: &Key, mode: u32, p: u32, group: u32) -> bool {
    let row = &k.row[..k.arity];
    let h = find(env, rels, fin, set, k.port, row, p, group).expect("a claimant's entry");
    let (x, v) = (&row[..wn.nx], row[wn.nx]);
    let g = group_find(env, rels, fin, set, wn.gout, x, p, group).expect("a value's group");
    set_vr(set, h, wn.nx, VR_GROUP, g as i64);
    set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | NOROW);
    let l = SetL::of(set);
    let n0 = (gr(set, g, wn.nx, GR_S0) as u64 >> 32) as u32;
    let sum = word::<u32>(set, slot_at(h, SET_SUM));
    let add = |set: &mut [u8], at: usize, d: u32| set_word::<u32>(set, at, word::<u32>(set, at).wrapping_add(d));
    if mode != MODE_REDERIVE && n0 > 0 && window::farther(wn.op, v, gr(set, g, wn.nx, GR_FAR0)) {
        add(set, l.gslot(g, GW_DN), sum);
        set_word::<u32>(set, slot_at(h, SET_C0), 0);
        set_word::<u32>(set, slot_at(h, SET_SUM), 0);
        return true;
    }
    let e = if keeps(mode) && mode != MODE_REDERIVE { window::vfind(cache, wn.m, x, v) } else { None };
    let c0 = e.map_or(0, |e| i64::from(window::support(cache, e)));
    let c1 = c0 + i64::from(sum as i32);
    if c1 < 0 {
        return false;
    }
    set_word::<u32>(set, slot_at(h, SET_C0), c0 as u32);
    if let Some(e) = e.filter(|_| c0 > 0) {
        window::set_support(cache, e, c1 as u32);
    }
    if c0 == 0 && c1 > 0 {
        add(set, l.gslot(g, GW_DW), 1);
        let at = l.gslot(g, GW_LIST);
        let next = word::<u32>(set, at);
        set_word::<u32>(set, at, h as u32 + 1);
        set_vr(set, h, wn.nx, VR_LINK, i64::from(next));
        let ne = l.grow(g) + 8 * (wn.nx + GR_NE);
        add(set, ne, 1);
    } else if c0 > 0 && c1 == 0 {
        add(set, l.gslot(g, GW_DW), u32::MAX);
    }
    true
}

/// `room`: one item, in a pass that keeps windows. The step's need, from its groups' claimants: a group the cache does
/// not hold (and a rederive's) a heap of `HEAP_ROOM` times its room, a new group entry, and a value entry an entering
/// value at most. The window laid out again when it does not hold them (`window::needs`), the cache grown to it.
fn head_room(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    if !keeps(w.mode) {
        return;
    }
    let table = c.table;
    let layout = {
        let (r, []) = c.views(HEAD_READS_ENDS_CACHE, []);
        let env = henv(table, &r, w.group);
        let (rels, fin, set, cache) = (r[2], r[6 + OUTS], r[7 + OUTS], r[8 + OUTS]);
        let (mut nx, mut ng, mut nv, mut need, mut any) = (0usize, 0usize, 0usize, 0usize, false);
        for i in 0..frame_len(fin) {
            let Some((wn, g, _)) = group_claimant(&env, rels, fin, set, i, w.p, w.group) else { continue };
            any = true;
            nx = nx.max(wn.nx);
            let has = gr(set, g, wn.nx, GR_HAS);
            nv += gr(set, g, wn.nx, GR_NE) as u32 as usize;
            if has & HAS_REC == 0 || w.mode == MODE_REDERIVE {
                ng += usize::from(has & HAS_REC == 0);
                need += 8 * (window::HEAP_ROOM as usize) * gr(set, g, wn.nx, GR_CAP) as usize;
            }
        }
        if any { window::needs(cache, nx, ng, nv, need).map(|l| (l, window::reach(cache, &l))) } else { None }
    };
    if let Some((l, reach)) = layout {
        if !c.reach(H_CACHE, reach) {
            return;
        }
        let ([], [cache]) = c.views([], [H_CACHE]);
        window::relayout(cache, &l);
    }
}

/// `HEAD_READS_ENDS`, then the stage's cache.
const HEAD_READS_ENDS_CACHE: [usize; 9 + OUTS] = [H_CHAIN, H_DOCS, H_RELS, H_CANDS, H_RUNS, H_RUNS + 1, H_RUNS + 2, H_RUNS + 3, H_RUNS + 4, H_RUNS + 5, H_RUNS + 6, H_RUNS + 7, H_MAP, H_VALS, H_IN, H_SET, H_CACHE];

/// Value entry `at + 1`'s value, and its next in its group's entering list (0: its end).
fn entering(set: &[u8], at: u32, nx: usize) -> (i64, u32) {
    let h = at as usize - 1;
    (word::<i64>(set, SetL::of(set).row(h) + 8 * nx), vr(set, h, nx, VR_LINK) as u32)
}

/// A group's entering list from `head` (a value entry plus one), sorted in place nearest first: a bottom-up merge sort
/// of its links (O(m log m), no room past them; its order its values', distinct in a group, so any claim order sorts it
/// to the same links). Its head after.
fn sort_entering(set: &mut [u8], mut head: u32, nx: usize, op: u32) -> u32 {
    let mut k = 1usize;
    while head != 0 {
        let (mut p, mut tail, mut first, mut merges) = (head, 0u32, 0u32, 0usize);
        while p != 0 {
            merges += 1;
            let (mut q, mut ps) = (p, 0usize);
            while ps < k && q != 0 {
                ps += 1;
                q = entering(set, q, nx).1;
            }
            let mut qs = k;
            while ps > 0 || (qs > 0 && q != 0) {
                let from_p = ps > 0 && (qs == 0 || q == 0 || !window::nearer(op, entering(set, q, nx).0, entering(set, p, nx).0));
                let e = if from_p {
                    ps -= 1;
                    let e = p;
                    p = entering(set, p, nx).1;
                    e
                } else {
                    qs -= 1;
                    let e = q;
                    q = entering(set, q, nx).1;
                    e
                };
                if tail == 0 {
                    first = e;
                } else {
                    set_vr(set, tail as usize - 1, nx, VR_LINK, i64::from(e));
                }
                tail = e;
            }
            p = q;
        }
        set_vr(set, tail as usize - 1, nx, VR_LINK, 0);
        head = first;
        if merges <= 1 {
            break;
        }
        k *= 2;
    }
    head
}

/// Group entry `g`'s heap's live end (`near`: its extreme; else its far end), its dead values there popped and their
/// entries let go (each once): the value, and the heap's length after; `None` for a heap of no live value.
fn live_end(cache: &mut [u8], g: usize, wn: &Win, x: &[i64], mut len: usize, near: bool) -> (Option<i64>, usize) {
    let h = window::Heap::of(cache, g, wn.op);
    while len > 0 {
        let v = if near { h.near_end(cache) } else { h.far_end(cache, len) };
        let e = window::vfind(cache, wn.m, x, v).expect("a heap's value has its entry");
        if window::support(cache, e) > 0 {
            return (Some(v), len);
        }
        window::vremove(cache, e);
        len = if near { h.pop_near(cache, len).1 } else { h.pop_far(cache, len).1 };
    }
    (None, 0)
}

/// Group entry `g`'s heap emptied, each value's entry let go (a group gone, or to rederive: every value in it dead).
fn empty_heap(cache: &mut [u8], g: usize, wn: &Win, x: &[i64]) {
    let (h, len) = (window::Heap::of(cache, g, wn.op), window::gf(cache, g, window::GE_LEN) as usize);
    let mut len = len;
    while len > 0 {
        let v = h.near_end(cache);
        let e = window::vfind(cache, wn.m, x, v).expect("a heap's value has its entry");
        window::vremove(cache, e);
        len = h.pop_near(cache, len).1;
    }
    window::set_gf(cache, g, window::GE_LEN, 0);
}

/// `window`: a lane a tuple; a group's claimant (its head windowed), once its values settled: its entering list sorted
/// in place, nearest first (`sort_entering`); then, in a pass that keeps windows, on its group's heap in the cache (a new
/// group's added; a rederive's given its doubled room): rebuilt from its live values when its dead pass them; each
/// entering value into the window while it has room, else past its far end's live value (that one dropped: its support
/// into `n`), else itself past it (its support into `n`); its extreme its near end's live value. Gone with no value left
/// and none past; to rederive with none left and bindings past it (its heap emptied). A cold run's group: its extreme
/// the list's first. The work: the list's sort, O(log cap) an entering value, each dead or dropped value popped once.
fn head_window(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let table = c.table;
    let (r, [fin, set, cache]) = c.views(HEAD_READS, [H_IN, H_SET, H_CACHE]);
    let (env, rels) = (henv(table, &r, w.group), r[2]);
    for i in tile.items() {
        let Some((wn, g, row)) = group_claimant(&env, rels, fin, set, i, w.p, w.group) else { continue };
        let (nx, op, x) = (wn.nx, wn.op, &row[..wn.nx]);
        let l = SetL::of(set);
        let s0 = gr(set, g, nx, GR_S0) as u64;
        let (w0, n0) = (s0 as u32, (s0 >> 32) as u32);
        let w1 = i64::from(w0) + i64::from(word::<u32>(set, l.gslot(g, GW_DW)) as i32);
        let mut n = i64::from(n0) + i64::from(word::<u32>(set, l.gslot(g, GW_DN)) as i32);
        let ne = i64::from(gr(set, g, nx, GR_NE) as u32);
        assert!(w1 >= ne && n >= 0, "a window's values and the bindings past it");
        let ents = sort_entering(set, word::<u32>(set, l.gslot(g, GW_LIST)), nx, op);
        set_word::<u32>(set, l.gslot(g, GW_LIST), ents);
        let cap = gr(set, g, nx, GR_CAP);
        let (mut fate, mut g1) = (FATE_KEEP, 0i64);
        let mut live: i64;
        if !keeps(w.mode) {
            // A cold run: its extreme the nearest value.
            assert!(ents != 0, "a cold group's value");
            (live, g1) = (w1, entering(set, ents, nx).0);
        } else {
            let e = match window::gfind(cache, wn.m, x) {
                Some(e) if w.mode == MODE_REDERIVE => {
                    window::regroup(cache, e, cap as u32);
                    e
                }
                Some(e) => e,
                None => window::gadd(cache, wn.m, x, cap as u32),
            };
            let heap = window::Heap::of(cache, e, op);
            let mut len = window::gf(cache, e, window::GE_LEN) as usize;
            // Its live values, the entering ones still out: those before, less those that left.
            live = w1 - ne;
            if len as i64 - live > live {
                len = window::rebuild(cache, e, op, wn.m, x);
            }
            let mut at = ents;
            while at != 0 {
                let (v, next) = entering(set, at, nx);
                let sup = value_c1(set, at as usize - 1);
                at = next;
                let room = live < cap || {
                    let (far, l2) = live_end(cache, e, &wn, x, len, false);
                    len = l2;
                    let far = far.expect("a full window's far end");
                    let nearer = window::nearer(op, v, far);
                    if nearer {
                        // Its far end dropped: its support past the window.
                        let fe = window::vfind(cache, wn.m, x, far).expect("a live value's entry");
                        n += i64::from(window::support(cache, fe));
                        window::vremove(cache, fe);
                        len = heap.pop_far(cache, len).1;
                        live -= 1;
                    }
                    nearer
                };
                // Its entry looked up after the far end's dead values went (one may be its own).
                let held = window::vfind(cache, wn.m, x, v);
                match (room, held) {
                    // Into the window: a value its heap holds dead takes its support again; another is pushed.
                    (true, Some(ve)) => window::set_support(cache, ve, sup as u32),
                    (true, None) => {
                        len = heap.push(cache, len, v);
                        window::vadd(cache, wn.m, x, v, sup as u32);
                    }
                    // Past it: its support into `n` (a dead value of the heap stays dead).
                    (false, _) => n += sup,
                }
                live += i64::from(room);
            }
            window::set_gf(cache, e, window::GE_LEN, len as u32);
            if live == 0 {
                fate = if n == 0 { FATE_GONE } else { FATE_REDERIVE };
                assert!(fate != FATE_REDERIVE || w.mode != MODE_REDERIVE, "a rederived group holds a value");
                empty_heap(cache, e, &wn, x);
                if fate == FATE_GONE {
                    window::gremove(cache, e);
                } else {
                    window::set_gf(cache, e, window::GE_W, 0);
                    window::set_gf(cache, e, window::GE_N, n as u32);
                }
            } else {
                let (near, l2) = live_end(cache, e, &wn, x, len, true);
                let (far, l3) = live_end(cache, e, &wn, x, l2, false);
                g1 = near.expect("a window's extreme");
                window::set_gf(cache, e, window::GE_LEN, l3 as u32);
                window::set_gf(cache, e, window::GE_W, live as u32);
                window::set_gf(cache, e, window::GE_N, n as u32);
                window::set_gv(cache, e, window::GE_G, g1);
                window::set_gv(cache, e, window::GE_FAR, far.expect("a window's far end"));
                let flags = window::gf(cache, e, window::GE_FLAGS);
                window::set_gf(cache, e, window::GE_FLAGS, flags | window::GF_G);
            }
        }
        assert!(live <= i64::from(u32::MAX) && n <= i64::from(u32::MAX), "a window's counts in 32 bits");
        for (slot, v) in [(GR_S1, live | n << 32), (GR_G1, g1), (GR_FATE, i64::from(fate))] {
            set_gr(set, g, nx, slot, v);
        }
    }
}

/// A windowed group's rows (its fate's): `G`'s values before and after, each where it is written (none where equal);
/// whether it is a rederive candidate. A rebuild (`MODE_BUILD`) writes none.
#[derive(Clone, Copy)]
struct GroupRows {
    g: (Option<i64>, Option<i64>),
    cand: bool,
}

impl GroupRows {
    fn of(set: &[u8], wn: &Win, g: usize, mode: u32) -> GroupRows {
        let nx = wn.nx;
        if mode == MODE_BUILD {
            return GroupRows { g: (None, None), cand: false };
        }
        let g0 = (gr(set, g, nx, GR_HAS) & HAS_G0 != 0).then(|| gr(set, g, nx, GR_G0));
        match gr(set, g, nx, GR_FATE) as u32 {
            FATE_GONE => GroupRows { g: (g0, None), cand: false },
            FATE_REDERIVE => GroupRows { g: (None, None), cand: true },
            _ => {
                let g1 = gr(set, g, nx, GR_G1);
                GroupRows { g: if g0 == Some(g1) { (None, None) } else { (g0, Some(g1)) }, cand: false }
            }
        }
    }
    fn rows(&self) -> u32 {
        u32::from(self.g.0.is_some()) + u32::from(self.g.1.is_some())
    }
}

/// A windowed group's places (`scan`'s, in the frame's order after its claimant's own): `G`'s rows' and its rederive
/// candidate's (`UNPLACED`: none, or no room).
fn place_group(set: &mut [u8], g: usize, wn: &Win, rows: &GroupRows, base: &mut [u32; OUTS], cbase: &mut u32) -> u64 {
    let b = &mut base[wn.gout as usize];
    let n = rows.rows();
    let gp = if n == 0 { UNPLACED } else { *b };
    let mut written = 0;
    if n > 0 && *b != UNPLACED {
        *b += n;
        written = u64::from(n);
    }
    let cand = if rows.cand {
        *cbase += 1;
        *cbase - 1
    } else {
        UNPLACED
    };
    set_gr(set, g, wn.nx, GR_GP, i64::from(gp));
    set_gr(set, g, wn.nx, GR_CAND, i64::from(cand));
    written
}

/// `write` of a windowed group's claimant's group (its places `scan`'s): `G`'s rows, and its rederive candidate (`G`'s
/// row before, by one probe of `G`'s before state: the seeded body chain's given step reads its key).
fn write_group(c: &mut Ctx<'_, '_, '_>, i: usize, p: u32, group: u32, mode: u32) {
    let table = c.table;
    let (wn, row, rows, gp, cand) = {
        let (r, []) = c.views(HEAD_READS_ENDS, []);
        let env = henv(table, &r, group);
        let (rels, fin, set) = (r[2], r[6 + OUTS], r[7 + OUTS]);
        let Some((wn, g, row)) = group_claimant(&env, rels, fin, set, i, p, group) else { return };
        let rows = GroupRows::of(set, &wn, g, mode);
        let cand = rows.cand.then(|| {
            let s = env.state(wn.ge, rel(rels, wn.ge, RL_BEFORE)).expect("G's before state");
            (gr(set, g, wn.nx, GR_CAND) as u32, held_in(&s, &row[..wn.nx]).expect("a rederived group's G row"))
        });
        (wn, row, rows, gr(set, g, wn.nx, GR_GP) as u32, cand)
    };
    if gp != UNPLACED {
        let mut out = row;
        let ([], [runs]) = c.views([], [H_RUNS + wn.gout as usize]);
        let mut at = gp;
        for (v, diff) in [(rows.g.0, -1), (rows.g.1, 1)] {
            if let Some(v) = v {
                out[wn.nx] = v;
                runs_set_in(runs, at, &out[..=wn.nx], diff);
                at += 1;
            }
        }
    }
    if let Some((k, id)) = cand.filter(|&(k, _)| k != UNPLACED) {
        let ([], [cands]) = c.views([], [H_CANDS]);
        for (w, v) in [wn.ge as u32, id.get(), 0, UNPLACED, 0, CS_REDERIVE, 0, 0].into_iter().enumerate() {
            set_cand(cands, k as usize, w, v);
        }
    }
}

pub const HEAD_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "count", items: head_items, run: head_count, again: None },
    TwinPhase { name: "size", items: |_| 1, run: head_size, again: None },
    TwinPhase { name: "claim", items: head_items, run: head_claim, again: None },
    TwinPhase { name: "groups", items: head_items, run: head_groups, again: None },
    TwinPhase { name: "settle", items: head_items, run: head_settle, again: None },
    TwinPhase { name: "room", items: |_| 1, run: head_room, again: None },
    TwinPhase { name: "window", items: head_items, run: head_window, again: None },
    TwinPhase { name: "scan", items: |_| 1, run: head_scan, again: None },
    TwinPhase { name: "write", items: head_items, run: head_write, again: None },
];

// ---- retract -------------------------------------------------------------------------------------------------------

fn retract_items(c: &Ctx<'_, '_, '_>) -> u32 {
    cands_len(c.read(R_CANDS)) as u32
}

/// A candidate's states while a round settles it (`retract`'s `MODE_LEVEL`): its −1 placed (gone for now once
/// written), its +1 placed (levelled again once written).
pub const CS_GOING: u32 = 5;
pub const CS_COMING: u32 = 6;
/// A candidate whose removal round's check derived it at the next level alone (from the rows at its level that are
/// none of the round's candidates): its −1 at its kept level and its +1 at the next placed, the two its round writes.
pub const CS_RISING: u32 = 7;

/// Candidate `k`'s output in group `group` and the rows it writes, when the pass settles it: 0328's (`MODE_RECHECK`),
/// one outside a recursive component no recheck derived (its −1); a round's (`MODE_LEVEL`), one `scan` set going (its
/// −1), coming (its +1) or rising (its −1, then its +1).
fn settled(rels: &[u8], cands: &[u8], k: usize, group: u32, mode: u32) -> Option<(u32, u32)> {
    let out = rel(rels, cand(cands, k, CW_REL) as usize, RL_OUT);
    if out / OUTS as u32 != group {
        return None;
    }
    let state = cand(cands, k, CW_STATE);
    let rows = match mode {
        MODE_LEVEL if state == CS_GOING || state == CS_COMING => 1,
        MODE_LEVEL if state == CS_RISING => 2,
        MODE_RECHECK if state == CS_NONE && cand(cands, k, CW_DERIVED) == 0 => 1,
        _ => return None,
    };
    Some((out % OUTS as u32, rows))
}

/// `scan`: one item. A round's (`MODE_LEVEL`) decisions first: in the removal, each candidate pending at the level
/// decided is kept when a check derived it at the level, rising when at the next alone, else going; in the adds' first
/// round, each gone for now that a check derived is coming. Then each output's candidates settled, their places claimed in its runs at once; the rows
/// placed are the run's work.
fn retract_scan(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    let (g, mode) = (w.group, w.mode);
    if mode == MODE_LEVEL {
        let ([], [cands]) = c.views([], [R_CANDS]);
        let (phase, level) = (word::<u32>(cands, CD_PHASE_AT), word::<u32>(cands, CD_LEVEL_AT));
        if word::<u32>(cands, CD_ROUND_AT) == 0 || word::<u32>(cands, CD_DONE_AT) != 0 {
            return;
        }
        for k in 0..cands_len(cands) {
            let (state, d) = (cand(cands, k, CW_STATE), cand(cands, k, CW_DERIVED));
            let derived = d != 0;
            let next = match phase {
                PH_REMOVE if state == CS_PENDING && cand(cands, k, CW_LEVEL) == level => match d {
                    0 => CS_GOING,
                    d if LEVEL_TOP - d <= level => CS_KEPT,
                    _ => CS_RISING,
                },
                PH_READD if state == CS_GONE && derived => CS_COMING,
                _ => state,
            };
            set_cand(cands, k, CW_STATE, next);
        }
    }
    let (mut n, mut ups) = ([0u32; OUTS], [0u32; OUTS]);
    {
        let (rels, cands) = (c.read(R_RELS), c.read(R_CANDS));
        for k in 0..cands_len(cands) {
            if let Some((out, rows)) = settled(rels, cands, k, g, mode) {
                n[out as usize] += rows;
                ups[out as usize] += u32::from(sides(cand(cands, k, CW_STATE)).1);
            }
        }
    }
    let mut base = [UNPLACED; OUTS];
    for k in 0..OUTS {
        if n[k] > 0 {
            let ([], [runs]) = c.views([], [R_RUNS + k]);
            base[k] = runs_claim_in(runs, n[k]).unwrap_or(UNPLACED);
        }
    }
    let ([rels], [cands]) = c.views([R_RELS], [R_CANDS]);
    // Each output's −1s first, then its +1s: the round's rows end with the +1s (`CD_UP_AT`).
    let mut written = 0u64;
    for up in [false, true] {
        for k in 0..cands_len(cands) {
            let Some((out, _)) = settled(rels, cands, k, g, mode) else { continue };
            let (down, rises) = sides(cand(cands, k, CW_STATE));
            let skip = if up { !rises } else { !down };
            if skip {
                continue;
            }
            let b = &mut base[out as usize];
            set_cand(cands, k, if up && down { CW_UP } else { CW_PLACE }, *b);
            if *b != UNPLACED {
                *b += 1;
                written += 1;
            }
        }
    }
    if mode == MODE_LEVEL {
        for (k, &u) in ups.iter().enumerate() {
            set_word::<u32>(cands, CD_UP_AT + 4 * k, u);
        }
    }
    add_work(cands, CD_WRITTEN_AT, written);
}

/// A settled candidate's rows by its state: whether it writes a −1 (gone, or a risen row's old level), and whether a
/// +1 (levelled again, or a risen row's new level).
fn sides(state: u32) -> (bool, bool) {
    (state != CS_COMING, state == CS_COMING || state == CS_RISING)
}

/// `retract`'s reads: the relations, the candidates, the group's runs and the component's map.
const RETRACT_READS: [usize; 3 + OUTS] = [R_RELS, R_CANDS, R_RUNS, R_RUNS + 1, R_RUNS + 2, R_RUNS + 3, R_RUNS + 4, R_RUNS + 5, R_RUNS + 6, R_RUNS + 7, R_MAP];

/// `write`: a lane a candidate settled: its row, read in its relation's before state, −1 at its place (with its kept
/// level, a component's); or a component's row levelled again, +1 at its place at the level its check gave; or a row
/// risen, both, its −1 then its +1. A round's last row is its key's latest in the map, and its candidate gone for now
/// or levelled again (risen: on its patterns' buckets, as a row levelled again, for the checks that read it).
fn retract_write(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let (g, mode) = (w.group, w.mode);
    let table = c.table;
    for k in tile.items() {
        let (out, mut row, arity, place, last, state, level, slot) = {
            let (r, []) = c.views(RETRACT_READS, []);
            let (rels, cands) = (r[0], r[1]);
            let Some((out, _)) = settled(rels, cands, k, g, mode) else { continue };
            let place = cand(cands, k, CW_PLACE);
            if place == UNPLACED || (cand(cands, k, CW_STATE) == CS_RISING && cand(cands, k, CW_UP) == UNPLACED) {
                continue;
            }
            let e = cand(cands, k, CW_REL) as usize;
            let env = Env::new(&[], table, &[], rels, Fix::of(cands, g, core::array::from_fn(|q| r[2 + q]), r[2 + OUTS], mode), &[]);
            let s = env.state(e, rel(rels, e, RL_BEFORE)).expect("a candidate's state");
            let arity = rel(rels, e, RL_ARITY) as usize;
            let mut row = [0i64; ch::MAX_ARITY + 1];
            for (col, x) in row.iter_mut().enumerate().take(arity) {
                *x = Read::get(&s, RowId::new(cand(cands, k, CW_ROW)), ColumnIndex::new(col as u16));
            }
            let slot = (mode == MODE_LEVEL).then(|| map_place(&env, out, &row[..arity - 1]));
            // A row levelled again or risen: its key at the level its check's derivations gave.
            let state = cand(cands, k, CW_STATE);
            let last = if state == CS_RISING { cand(cands, k, CW_UP) } else { place };
            (out, row, arity, place, last, state, i64::from(LEVEL_TOP - cand(cands, k, CW_DERIVED)), slot)
        };
        let (down, up) = sides(state);
        let ([], [runs]) = c.views([], [R_RUNS + out as usize]);
        if down {
            runs_set_in(runs, place, &row[..arity], -1);
        }
        if up {
            row[arity - 1] = level;
            runs_set_in(runs, last, &row[..arity], 1);
        }
        if let Some(h) = slot {
            map_set(c, R_MAP, h, out << MAP_SHIFT | (last + 1));
            let ([], [cands, map]) = c.views([], [R_CANDS, R_MAP]);
            set_cand(cands, k, CW_STATE, if up { CS_READDED } else { CS_GONE });
            if up {
                px_insert(map, word::<u32>(cands, CD_MAPCAP_AT) as usize, out, last, &row[..arity - 1]);
            }
        }
    }
}

pub const RETRACT_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "scan", items: |_| 1, run: retract_scan, again: None },
    TwinPhase { name: "write", items: retract_items, run: retract_write, again: None },
];

// ---- gate ----------------------------------------------------------------------------------------------------------

/// The candidates `gate`'s reduction reads: a round's start in its removal (`MODE_LEVEL`), while its rounds are on.
fn gate_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let cands = c.read(G_CANDS);
    let on = word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_DONE_AT) == 0 && word::<u32>(cands, CD_PHASE_AT) == PH_REMOVE;
    if gate_p(c).mode == MODE_LEVEL && on { cands_len(cands) as u32 } else { 0 }
}

fn gate_p(c: &Ctx<'_, '_, '_>) -> WaveGateP {
    <WaveGateP as crate::Params>::read(c.params)
}

/// `lowest`: a lane a candidate. A component's candidate pending: its level into the lowest pending (`CD_LOWEST_AT`,
/// the highest `LEVEL_TOP − level`; the device's by atomic max).
fn gate_lowest(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let ([], [cands]) = c.views([], [G_CANDS]);
    for k in tile.items() {
        if cand(cands, k, CW_STATE) == CS_PENDING {
            let l = LEVEL_TOP - cand(cands, k, CW_LEVEL);
            set_word::<u32>(cands, CD_LOWEST_AT, word::<u32>(cands, CD_LOWEST_AT).max(l));
        }
    }
}

/// `gate`: one item, Δfix's finisher (the *Δfix by Levels* page's revision 3, adapted from the siblings'
/// `class_gate`). Once the rounds are over it does nothing; a refusal ends them. A round's start (`MODE_LEVEL`): a runs
/// block past its room stops them (`FIX_STOP`: the step runs again at a room grown); in the removal the round decides
/// the lowest level pending (0364), or, with none pending, the adds begin, their first round levelling the rows gone for
/// now again; in the adds (and after their first round), a round whose terms wrote nothing is the fixpoint
/// (`FIX_DONE`). Its terms' start
/// (`MODE_TERMS`): each recursive output's source moves on to the rows written since the last (`LO` its rows then, `N`
/// its rows now). Every operation of the round reads these words: none is a host param.
fn gate(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    gate_round(c);
    // Whether rounds are left, in the run's word `more`: what its loop of rounds ends on.
    let more_at = BODY_AT + 4 * gate_p(c).more_at as usize;
    let ([cands], [ctl]) = c.views([G_CANDS], [G_MORE]);
    let more = word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_DONE_AT) == 0;
    if more_at + 4 <= ctl.len() {
        set_word::<u32>(ctl, more_at, u32::from(more));
    }
}

fn gate_round(c: &mut Ctx<'_, '_, '_>) {
    let w = gate_p(c);
    let g = w.group;
    // A check's start (a round's, or 0328's recheck's in a run of rounds): its pick list emptied, its room the
    // candidates' (reached first, so a gate run again for room moves no word twice). 0328's moves no word.
    if w.mode == MODE_LEVEL || w.mode == MODE_RECHECK {
        let n = cands_len(c.read(G_CANDS));
        if !c.reach(G_PICK, PK_AT + 4 * n) {
            return;
        }
        let ([], [pick]) = c.views([], [G_PICK]);
        set_word::<u32>(pick, PK_N_AT, 0);
        if w.mode == MODE_RECHECK {
            return;
        }
    }
    let ([rels, r0, r1, r2, r3, r4, r5, r6, r7], [cands]) =
        c.views([G_RELS, G_RUNS, G_RUNS + 1, G_RUNS + 2, G_RUNS + 3, G_RUNS + 4, G_RUNS + 5, G_RUNS + 6, G_RUNS + 7], [G_CANDS]);
    if word::<u32>(cands, CD_ROUND_AT) == 0 || word::<u32>(cands, CD_DONE_AT) != 0 {
        return;
    }
    if word::<u32>(cands, CD_WHY_AT) != 0 {
        set_word::<u32>(cands, CD_DONE_AT, FIX_DONE);
        return;
    }
    let (mut more, mut stop) = (false, false);
    for (k, runs) in [r0, r1, r2, r3, r4, r5, r6, r7].into_iter().enumerate() {
        if !levelled(rels, g * OUTS as u32 + k as u32) {
            continue;
        }
        let (n, needed) = Runs::of(runs).map_or((0, 0), |r| (r.len() as u32, r.needed()));
        let at = CD_FIX_AT + 8 * k;
        let was = word::<u32>(cands, at + 4);
        stop |= needed > 0;
        more |= n > was;
        if w.mode == MODE_TERMS {
            set_word::<u32>(cands, at, was);
            set_word::<u32>(cands, at + 4, n);
        }
    }
    if w.mode == MODE_TERMS {
        return;
    }
    if stop {
        set_word::<u32>(cands, CD_DONE_AT, FIX_STOP);
        return;
    }
    match word::<u32>(cands, CD_PHASE_AT) {
        PH_REMOVE => {
            let lowest = word::<u32>(cands, CD_LOWEST_AT);
            set_word::<u32>(cands, CD_LOWEST_AT, 0);
            if lowest != 0 {
                set_word::<u32>(cands, CD_LEVEL_AT, LEVEL_TOP - lowest);
            } else {
                set_word::<u32>(cands, CD_PHASE_AT, PH_READD);
            }
        }
        _ => {
            set_word::<u32>(cands, CD_PHASE_AT, PH_ADDS);
            if !more {
                set_word::<u32>(cands, CD_DONE_AT, FIX_DONE);
                return;
            }
        }
    }
    // The depth limit: a round past MAX_ROUNDS is refused, and the rounds end.
    let round = word::<u32>(cands, CD_ROUND_AT);
    if round >= MAX_ROUNDS {
        set_word::<u32>(cands, CD_DONE_AT, FIX_DONE);
        refuse(c, G_CANDS, WHY_DEPTH);
        return;
    }
    set_word::<u32>(cands, CD_ROUND_AT, round + 1);
}

/// The candidates `pick` reads: a round's start, in its removal or the adds' first round, while its rounds are on; or
/// 0328's recheck's start in a run of rounds.
fn pick_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let cands = c.read(G_CANDS);
    let on = word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_DONE_AT) == 0;
    let picks = match gate_p(c).mode {
        MODE_LEVEL => word::<u32>(cands, CD_PHASE_AT) != PH_ADDS,
        MODE_RECHECK => true,
        _ => false,
    };
    if on && picks { cands_len(cands) as u32 } else { 0 }
}

/// `pick`: a lane a candidate. One the check takes (`checked_here`'s: 0328's outside a recursive component; pending
/// at the level decided; gone for now in the adds' first round) into the pick list (the device's by an atomic count),
/// which the check seeds from.
fn gate_pick(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let mode = gate_p(c).mode;
    let ([cands], [pick]) = c.views([G_CANDS], [G_PICK]);
    let fix = Fix { phase: word::<u32>(cands, CD_PHASE_AT), level: word::<u32>(cands, CD_LEVEL_AT), pass: mode, ..Fix::NONE };
    for k in tile.items() {
        if checked_here(&fix, cands, k) {
            let n = word::<u32>(pick, PK_N_AT);
            set_word::<u32>(pick, PK_AT + 4 * n as usize, k as u32);
            set_word::<u32>(pick, PK_N_AT, n + 1);
        }
    }
}

pub const GATE_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "lowest", items: gate_items, run: gate_lowest, again: None },
    TwinPhase { name: "gate", items: |_| 1, run: gate, again: None },
    TwinPhase { name: "pick", items: pick_items, run: gate_pick, again: None },
];
