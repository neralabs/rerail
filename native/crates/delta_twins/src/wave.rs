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
/// now, uncapped). `gate` takes `MODE_LEVEL` for its round's start and `MODE_TERMS` for its terms' start.
pub const MODE_SINGLE: u32 = 0;
pub const MODE_COLD: u32 = 1;
pub const MODE_TERMS: u32 = 2;
pub const MODE_RECHECK: u32 = 3;
pub const MODE_LEVEL: u32 = 4;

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
/// A `map`'s regex rooms (R13 T10): the program's regex programs (read-write: `prepare` compiles a pattern it has none
/// for, `PG_*`), and the VM's scratch (read-write: `rx_at`).
pub const F_PROGS: usize = F_ATOMS + 1;
pub const F_RXSC: usize = F_PROGS + 1;
/// The value room, `head`'s after its map (read).
pub const H_VALS: usize = H_MAP + 1;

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
        ch::OP_ANTI => K_SEMI,
        ch::OP_GIVEN => K_SOURCE,
        ch::OP_CHECK => K_HEAD,
        ch::OP_ROWS => K_MAP,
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
    Doc { module: w(0) as i64, t, syms, vals }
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

/// Whether chain `x` is of the run's stratum (`RL_STRATUM_AT`; every chain is when it names none).
pub fn of_stratum(chb: &[u8], rels: &[u8], x: u32) -> bool {
    let s = word::<u32>(rels, RL_STRATUM_AT);
    s == ch::NONE32 || word::<u32>(chb, ch::chain_at(chb, x as usize) + 12) == s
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

/// Chain `x`'s wave (`chains::WAVE_*`).
pub fn wave_of(chb: &[u8], x: u32) -> u32 {
    word::<u32>(chb, ch::chain_at(chb, x as usize) + 20)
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

/// A probe's narrowing of the component's relation `e` (its rounds' output `own`) in a removal round's check: its level
/// column (its last) at most the level decided (`State::matching_below`, below the next; the device's `probe_below`).
/// None elsewhere.
fn below(env: &Env<'_>, e: usize, own: Option<u32>) -> Option<(ColumnIndex, i64)> {
    own.filter(|_| env.fix.capped()).map(|_| (ColumnIndex::new(rel(env.rels, e, RL_ARITY) as u16 - 1), i64::from(env.fix.level) + 1))
}

impl<'c> Env<'c> {
    pub fn new(chb: &'c [u8], table: &'c Table<'c>, docs: &'c [u8], rels: &'c [u8], fix: Fix<'c>, vals: &'c [u8]) -> Env<'c> {
        Env { chb, table, docs, rels, fix, vals, atoms: &[] }
    }

    /// Document `k` of the run, its value room the run's.
    pub fn doc(&self, k: usize) -> Doc<'c> {
        doc_at(self.table, self.docs, k, self.vals)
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
        return vl_value(d.vals, cols[f as usize] as usize + c as usize);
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
    if ch::loc_src(l) == SRC_VALUE {
        return vl_value(env.vals, t[T_COLS + f as usize] as usize + c);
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

/// `each_xmatch_on` with its known columns `kv` (`kv_of`, or a group's: §5a).
fn each_xmatch_kv(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY], f: &mut dyn FnMut(u32, i32) -> bool) {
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
        for id in s.state().matching_below(&pc[..n], &pv[..n], below(env, e, own)) {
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

/// `xmatch_bound` with its known columns `kv`.
fn xmatch_bound_kv(env: &Env<'_>, t: &[u32], st: &Step, side: u32, kv: [Option<i64>; ch::MAX_ARITY]) -> u32 {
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
        return s.state().matching_bound_below(&pc[..n], &pv[..n], below(env, e, own)) + run(own);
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
    let own = |s: &Step| s.side() == ch::SIDE_CHANGE || rel_find(env.rels, s.rel).is_none_or(|e| env.own(e).is_some());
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
fn seed_n(chb: &[u8], docs: &[u8], cands: &[u8], pick: &[u8], mode: u32) -> usize {
    let w = |at: usize| word::<u32>(chb, at) as usize;
    if mode != MODE_RECHECK && word::<u32>(cands, CD_ROUND_AT) != 0 && word::<u32>(cands, CD_DONE_AT) != 0 {
        return 0;
    }
    match mode {
        MODE_SINGLE => w(ch::CH_SINGLE_AT) * docs_len(docs),
        MODE_COLD => w(ch::CH_COLD_AT),
        // A round past the first that reads no input's change: its round chains alone (the terms' first), none when
        // their source holds no row.
        MODE_TERMS if word::<u32>(cands, CD_ROUND_AT) >= 2 && word::<u32>(cands, CD_PHASE_AT) != PH_READD => w(ch::CH_ROUNDS_AT) - terms_from(chb, cands),
        // The first round's terms: the round chains' source (the run's rows) is still empty, so past them.
        MODE_TERMS => w(ch::CH_TERMS_AT) - terms_from(chb, cands),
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
    seed_n(c.read(S_CHAIN), c.read(S_DOCS), c.read(S_CANDS), c.read(S_PICK), wave_p(c).mode) as u32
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
        for at in [CD_READ_AT, CD_PROBES_AT, CD_WRITTEN_AT, CD_SCANNED_AT] {
            set_word::<u64>(cands, at, 0);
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
                let single = word::<u32>(chb, ch::CH_SINGLE_AT) as usize;
                (list(ch::CH_SINGLE_AT, i % single), (i / single) as u32, 0)
            }
            MODE_COLD => (list(ch::CH_COLD_AT, i), 0, 0),
            MODE_TERMS => (list(ch::CH_TERMS_AT, terms_from(chb, cands) + i), 0, 0),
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
    if owner(&st) != k || k == K_HEAD || !of_stratum(chb, env.rels, t[T_CHAIN]) {
        return;
    }
    let cols = &t[T_COLS..T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize];
    if is_end(&st) {
        f(cols, 1);
        return;
    }
    // A map's step (a function's call, a match) is the map kernel's own count and write, never this.
    assert!(k != K_MAP, "the map kernel counts and writes its own");
    if wave_of(chb, t[T_CHAIN]) != ch::WAVE_SINGLE {
        return xoutputs(env, cands, t, cols, &st, p, f);
    }
    let d = env.doc(t[T_DOC] as usize);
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
    if owner(&st) != k || k == K_HEAD || !of_stratum(chb, env.rels, t[T_CHAIN]) {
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
    if wave_of(chb, t[T_CHAIN]) == ch::WAVE_SINGLE {
        let cols = &t[T_COLS..T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize];
        return match st.op {
            ch::OP_SOURCE | ch::OP_JOIN => match_bound(chb, &env.doc(t[T_DOC] as usize), cols, &st),
            ch::OP_SEMI | ch::OP_ANTI => 1,
            _ => exact(),
        };
    }
    match st.op {
        ch::OP_SOURCE => xmatch_bound(env, t, &st, st.side()),
        // A join's group: the fewest matches of its atoms (§5a).
        ch::OP_JOIN => proposer(env, t, &st, p).1,
        ch::OP_SEMI | ch::OP_ANTI => 1,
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
        let Some(_) = step_of(chb, t[T_CHAIN], p).filter(|st| owner(st) == K && K != K_HEAD && of_stratum(chb, rels, t[T_CHAIN])) else { continue };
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
            if let Some((_, k, len)) = room_entry(chb, fin, i, w.p) {
                room = (room.0 + k as usize, room.1 + if len == NONE32 { 0 } else { len as usize });
            }
        }
        (n, total, ends, owned, room)
    };
    let base = if w.open != 0 { 0 } else { frame_len(c.read(F_OUT)) };
    let ebase = frame_len(c.read(F_ENDS));
    if !c.reach(F_OUT, frame_bytes(stride, base + total)) || !c.reach(F_ENDS, frame_bytes(stride, ebase + ends)) {
        return;
    }
    // A map's values: an entry in the room each tuple that binds one (a match's, an entry each value of each row), a
    // text's bytes in the texts block after it.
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
            // A map's entry its text's place and length; a match's first entry its texts' first place (`write` places
            // each).
            let Some((col, k, len)) = room_entry(chb, fin, i, w.p) else { continue };
            let e = vl_at(x as usize);
            set_word::<u32>(vals, e + 8, if len == NONE32 { NONE32 } else { at });
            set_word::<u32>(vals, e + 12, if len == NONE32 { 0 } else { len });
            set_tuple_word(fin, i, T_COLS + col, x);
            x += k;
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
                && let Some(st) = step_of(chb, t[T_CHAIN], p).filter(|st| st.op == ch::OP_JOIN && wave_of(chb, t[T_CHAIN]) != ch::WAVE_SINGLE)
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
/// `map` (R13): `prepare` (one item: each regex step's program found or compiled, the VM's scratch placed), then a frame
/// operator's phases.
pub const MAP_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "prepare", items: |_| 1, run: map_prepare, again: None },
    TwinPhase { name: "count", items: frame_items, run: op_count::<K_MAP>, again: None },
    TwinPhase { name: "scan", items: |_| 1, run: op_scan::<K_MAP>, again: None },
    TwinPhase { name: "write", items: frame_items, run: op_write::<K_MAP>, again: None },
];

// ---- map (R13) ------------------------------------------------------------------------------------------------------

/// Map step `st`'s function (`chains::OP_MAP`'s `where`).
fn fn_of_step(st: &Step) -> fns::F {
    fns::F::of(st.wh & 0xFF).expect("a map step's function, the table's")
}

/// Symbol `v`'s text, in the atoms (`None`: no atom).
fn atom_text(atoms: &[u8], v: i64) -> Option<&[u8]> {
    u32::try_from(v).ok().and_then(|id| rerail_blocks::atoms::name_in(atoms, id)).map(str::as_bytes)
}

/// A tuple's regex reads (R13 T10): the programs block, its VM scratch (`F_RXSC`'s, at its offset; empty at a step
/// with no pattern), and the VM's steps.
pub struct RxIn<'a> {
    pub progs: &'a [u8],
    pub sc: &'a mut [u32],
    pub work: &'a core::cell::Cell<u64>,
}

/// Map step `st`'s call, its located values read by `at`: its function of its arguments (each entry but its last, of
/// the function's kinds: a text argument a symbol, read in the atoms), its value, a text's put into `out`; `None` where
/// an argument is of the other kind or the function has no value for them. A regex function's program is its
/// pattern's in `rx`'s programs block (`prepare` compiled it).
fn fn_call(atoms: &[u8], chb: &[u8], st: &Step, at: &dyn Fn(u32) -> i64, out: &mut Out<'_>, rx: &mut RxIn<'_>) -> Option<Value> {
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
    let Some((e, _)) = rx_of(st) else { return fns::call(f, &args[..kinds.len()], out) };
    let prog = pattern_prog(rx.progs, atoms, st, located(chb, st, e, at));
    fns::call_rx(f, &args[..kinds.len()], &mut fns::Rx { prog, sc: rx.sc, work: rx.work }, out)
}

/// Step `st`'s entry `e`'s value, read by `at` (a constant's own; 0: none).
fn located(chb: &[u8], st: &Step, e: usize, at: &dyn Fn(u32) -> i64) -> i64 {
    match st.col(chb, e) {
        (ch::TAG_READ, l, _) => at(l),
        (ch::TAG_SYM | ch::TAG_NUM, _, v) => v,
        _ => 0,
    }
}

/// Whether map step `st`'s call holds, its located values read by `at`, and its text's length where it binds a text
/// (`NONE32`: a number, or no value bound): its result bound by it (a value), tested (the value bound: a number equal,
/// a text the same as the symbol's), or `_` (a value).
fn fn_holds_at(atoms: &[u8], chb: &[u8], st: &Step, at: &dyn Fn(u32) -> i64, rx: &mut RxIn<'_>) -> Option<u32> {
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
            match fn_call(atoms, chb, st, at, &mut o, rx)? {
                Value::Text if tag == ch::TAG_BIND => Some(o.len() as u32),
                _ => Some(NONE32),
            }
        }
        (Some(w), fns::Kind::Number) => (fn_call(atoms, chb, st, at, &mut Out::count(), rx)? == Value::Number(w)).then_some(NONE32),
        (Some(w), fns::Kind::Text) => {
            let mut o = Out::compare(atom_text(atoms, w)?);
            fn_call(atoms, chb, st, at, &mut o, rx)?;
            o.matches().then_some(NONE32)
        }
    }
}

/// A reader of a step's located values: a column's value by its location.
type Located<'a> = &'a dyn Fn(u32) -> i64;

/// `f` with tuple `t`'s located values' reader: its document's (single-file) or its rows' (cross-file).
fn fn_with<R>(env: &Env<'_>, t: &[u32], f: &mut dyn FnMut(Located<'_>) -> R) -> R {
    let cols = &t[T_COLS..T_COLS + word::<u32>(env.chb, ch::CH_WIDEST_AT) as usize];
    if wave_of(env.chb, t[T_CHAIN]) == ch::WAVE_SINGLE {
        let d = env.doc(t[T_DOC] as usize);
        f(&|l| value_at(env.chb, &d, cols, l))
    } else {
        f(&|l| xvalue_at(env, t, l))
    }
}

// ---- regex steps (R13 T10) ------------------------------------------------------------------------------------------

/// The programs block (the program's, kept across its runs: a pattern's atom is never given out again, so its program
/// never goes stale): each regex pattern's program by its atom and how it is compiled (`rx_compile::C_*`), compiled
/// once by `prepare`. Its words: its entries; its table's capacity (a power of two, kept at most half full); the arena's
/// words used; the most scratch words a program it holds asks (`rx::scratch_words`); and the next compile's room in
/// words (doubled each time a compile is short). Then the table, an entry `PG_ENTRY` bytes: the atom (0: empty), `how`,
/// its program's first word in the arena (`NONE32`: regex refuses the pattern) and its words. The arena after it.
pub const PG_N_AT: usize = BODY_AT;
pub const PG_CAP_AT: usize = BODY_AT + 4;
pub const PG_USED_AT: usize = BODY_AT + 8;
pub const PG_SCRATCH_AT: usize = BODY_AT + 12;
pub const PG_ASK_AT: usize = BODY_AT + 16;
pub const PG_TABLE_AT: usize = BODY_AT + 64;
pub const PG_ENTRY: usize = 16;
pub const PG_FIRST_CAP: u32 = 64;
pub const PG_FIRST_ASK: u32 = 1024;

/// The arena's first byte in a programs block of table capacity `cap`.
pub const fn pg_arena_at(cap: usize) -> usize {
    PG_TABLE_AT + PG_ENTRY * cap
}

/// The bytes of an empty programs block (`progs_init`'s).
pub const PROGS_BYTES: usize = pg_arena_at(PG_FIRST_CAP as usize);

/// An empty programs block laid out in `b` (`PROGS_BYTES` at least): no entry, every slot empty.
pub fn progs_init(b: &mut [u8]) {
    for (at, v) in [(PG_N_AT, 0), (PG_CAP_AT, PG_FIRST_CAP), (PG_USED_AT, 0), (PG_SCRATCH_AT, 0), (PG_ASK_AT, PG_FIRST_ASK)] {
        set_word::<u32>(b, at, v);
    }
    for h in 0..PG_FIRST_CAP as usize {
        set_word::<u32>(b, PG_TABLE_AT + PG_ENTRY * h, 0);
    }
}

/// The table slot of `(atom, how)` in a table of capacity `cap` (a power of two, an empty slot in it): its own, or the
/// empty one it would take; whether it holds it.
fn pg_slot(progs: &[u8], cap: usize, atom: u32, how: u32) -> (usize, bool) {
    let mut h = (atom.wrapping_mul(0x9E37_79B1) ^ how.wrapping_mul(0x85EB_CA6B)) as usize & (cap - 1);
    loop {
        let e = PG_TABLE_AT + PG_ENTRY * h;
        match word::<u32>(progs, e) {
            0 => return (h, false),
            k if k == atom && word::<u32>(progs, e + 4) == how => return (h, true),
            _ => h = (h + 1) & (cap - 1),
        }
    }
}

/// The program of pattern `v` (an atom) compiled as `how`: `None` when not compiled yet; `Some(None)` when regex refuses
/// it, or `v` is no atom.
pub fn prog_of(progs: &[u8], v: i64, how: u32) -> Option<Option<&[u8]>> {
    let Some(atom) = u32::try_from(v).ok().filter(|&a| a != 0) else { return Some(None) };
    let cap = word::<u32>(progs, PG_CAP_AT) as usize;
    let (h, found) = pg_slot(progs, cap, atom, how);
    if !found {
        return None;
    }
    let e = PG_TABLE_AT + PG_ENTRY * h;
    let (at, n) = (word::<u32>(progs, e + 8), word::<u32>(progs, e + 12) as usize);
    let a = pg_arena_at(cap) + 4 * at as usize;
    Some((at != NONE32).then(|| &progs[a..a + 4 * n]))
}

/// The program step `st` runs with pattern value `v` (`rx_of`): `None` where `v` names no text (a number: no
/// program, which matches nothing) or regex refuses the pattern; else its program, which `prepare` compiled.
fn pattern_prog<'p>(progs: &'p [u8], atoms: &[u8], st: &Step, v: i64) -> Option<&'p [u8]> {
    let (_, how) = rx_of(st)?;
    atom_text(atoms, v)?;
    prog_of(progs, v, how).expect("a pattern's program, compiled by `prepare`")
}

/// Entry `(atom, how)` put into slot `h`: its program at arena word `at` (`NONE32`: refused), `n` words.
fn pg_put(progs: &mut [u8], h: usize, atom: u32, how: u32, at: u32, n: u32) {
    let e = PG_TABLE_AT + PG_ENTRY * h;
    for (x, v) in [atom, how, at, n].into_iter().enumerate() {
        set_word::<u32>(progs, e + 4 * x, v);
    }
}

/// The programs block's table doubled, within `room` bytes: its entries copied past the arena's new end, the arena
/// moved past the new table, every slot emptied, each entry put back. `Err`: the bytes it needs.
fn pg_grow(progs: &mut [u8], room: usize) -> Result<(), usize> {
    let (cap, used) = (word::<u32>(progs, PG_CAP_AT) as usize, word::<u32>(progs, PG_USED_AT) as usize);
    let (old, new) = (pg_arena_at(cap), pg_arena_at(2 * cap));
    let temp = new + 4 * used;
    if temp + PG_ENTRY * cap > room {
        return Err(temp + PG_ENTRY * cap);
    }
    progs.copy_within(PG_TABLE_AT..old, temp);
    progs.copy_within(old..old + 4 * used, new);
    for h in 0..2 * cap {
        set_word::<u32>(progs, PG_TABLE_AT + PG_ENTRY * h, 0);
    }
    for x in 0..cap {
        let e = temp + PG_ENTRY * x;
        let atom = word::<u32>(progs, e);
        if atom != 0 {
            let how = word::<u32>(progs, e + 4);
            let (h, _) = pg_slot(progs, 2 * cap, atom, how);
            let (at, n) = (word::<u32>(progs, e + 8), word::<u32>(progs, e + 12));
            pg_put(progs, h, atom, how, at, n);
        }
    }
    set_word::<u32>(progs, PG_CAP_AT, 2 * cap as u32);
    Ok(())
}

/// Pattern `pat` (atom `atom`) compiled as `how` into the programs block, within `room` bytes: its entry put (a
/// refusal's too), the table grown first when it would pass half full. A short compile asks twice the room and runs
/// again (the ask kept in the block for the next). `Err`: the bytes it needs.
fn pg_compile(progs: &mut [u8], room: usize, pat: &[u8], atom: u32, how: u32) -> Result<(), usize> {
    use fns::rx_compile::{Fail, compile, scratch_floor};
    if 2 * (word::<u32>(progs, PG_N_AT) as usize + 1) > word::<u32>(progs, PG_CAP_AT) as usize {
        pg_grow(progs, room)?;
    }
    let (cap, used) = (word::<u32>(progs, PG_CAP_AT) as usize, word::<u32>(progs, PG_USED_AT) as usize);
    let out_at = pg_arena_at(cap) + 4 * used;
    let (at, n) = loop {
        let ask = word::<u32>(progs, PG_ASK_AT) as usize;
        let need = out_at + 4 * ask + 4 * (scratch_floor(pat.len()) + ask);
        if need > room {
            return Err(need);
        }
        let (out, sc) = progs[out_at..need].split_at_mut(4 * ask);
        match compile(pat, how, rerail_blocks::gens::words_mut::<u32>(out, 0, ask), rerail_blocks::gens::words_mut::<u32>(sc, 0, sc.len() / 4)) {
            Ok(n) => break (used as u32, n as u32),
            Err(Fail::Refused) => break (NONE32, 0),
            Err(Fail::Short) => set_word::<u32>(progs, PG_ASK_AT, 2 * ask as u32),
        }
    };
    if at != NONE32 {
        let words = fns::rx::scratch_words(&progs[out_at..out_at + 4 * n as usize]) as u32;
        set_word::<u32>(progs, PG_USED_AT, (used + n as usize) as u32);
        set_word::<u32>(progs, PG_SCRATCH_AT, word::<u32>(progs, PG_SCRATCH_AT).max(words));
    }
    let (h, _) = pg_slot(progs, cap, atom, how);
    pg_put(progs, h, atom, how, at, n);
    set_word::<u32>(progs, PG_N_AT, word::<u32>(progs, PG_N_AT) + 1);
    Ok(())
}

/// A programs block's facts: its header (entries, capacity, arena words, scratch words, the next ask), then each entry
/// by its atom and `how`: its place, its words and its program's words.
#[cfg(any(test, feature = "facts"))]
pub fn progs_facts(progs: &[u8]) -> alloc::vec::Vec<alloc::vec::Vec<i64>> {
    let cap = word::<u32>(progs, PG_CAP_AT) as usize;
    let mut out = alloc::vec![[PG_N_AT, PG_CAP_AT, PG_USED_AT, PG_SCRATCH_AT, PG_ASK_AT].iter().map(|&at| i64::from(word::<u32>(progs, at))).collect::<alloc::vec::Vec<i64>>()];
    let mut rows: alloc::vec::Vec<alloc::vec::Vec<i64>> = (0..cap)
        .map(|h| PG_TABLE_AT + PG_ENTRY * h)
        .filter(|&e| word::<u32>(progs, e) != 0)
        .map(|e| {
            let w = |x: usize| word::<u32>(progs, e + 4 * x);
            let mut row: alloc::vec::Vec<i64> = (0..4).map(|x| i64::from(w(x))).collect();
            if w(2) != NONE32 {
                let a = pg_arena_at(cap) + 4 * w(2) as usize;
                row.extend((0..w(3) as usize).map(|k| i64::from(word::<u32>(progs, a + 4 * k))));
            }
            row
        })
        .collect();
    rows.sort();
    out.extend(rows);
    out
}

/// The VM's scratch room (`F_RXSC`): each tuple's offset in words, a word a tuple of the frame from `BODY_AT` (written
/// for a tuple at a regex step only), then each such tuple's scratch from `rx_at`.
pub fn rx_at(n: usize) -> usize {
    (BODY_AT + 4 * n).next_multiple_of(64)
}

/// Where step `st` reads a pattern (R13 T10): a match's (its entry 0, `match`'s compiled whole) or a regex function's,
/// and how it is compiled (`rx_compile::C_*`); `None`: no regex step.
pub fn rx_of(st: &Step) -> Option<(usize, u32)> {
    match st.op {
        ch::OP_ROWS => Some((0, if st.wh & ch::WH_ALL != 0 { 0 } else { fns::rx_compile::C_WHOLE })),
        ch::OP_MAP => {
            let f = fn_of_step(st);
            Some((f.pattern()?, f.how()))
        }
        _ => None,
    }
}

/// `map`'s `prepare` (one item): each tuple at a regex step (`rx_of`), its pattern's program found in the programs block
/// or compiled into it (`pg_compile`; the block grown and the phase run again when short), and its VM scratch placed
/// after those before it (its program's `rx::scratch_words`, none for a refused one); the scratch room grown to them.
/// O(the frame's tuples), and a compile's O(|p| + its program's words) once a pattern over the program's runs.
fn map_prepare(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    let (p, table) = (w.p, c.table);
    let n = frame_len(c.read(F_IN));
    if !c.reach(F_RXSC, rx_at(n)) {
        return;
    }
    let room = c.capacity(F_PROGS);
    let (mut need, mut running) = (0usize, 0usize);
    {
        let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, vals, atoms, fin], [progs, rxsc]) = c.views(MAP_READS, [F_PROGS, F_RXSC]);
        let env = Env { atoms, ..Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), vals) };
        for i in 0..n {
            let t = tuple(fin, i);
            let Some(st) = step_of(chb, t[T_CHAIN], p).filter(|st| owner(st) == K_MAP && of_stratum(chb, rels, t[T_CHAIN])) else { continue };
            let Some((e, how)) = rx_of(&st) else { continue };
            let v = fn_with(&env, &t, &mut |at| located(chb, &st, e, at));
            let Some(pat) = atom_text(atoms, v) else { continue };
            if prog_of(progs, v, how).is_none()
                && let Err(b) = pg_compile(progs, room, pat, v as u32, how)
            {
                need = b;
                break;
            }
            set_word::<u32>(rxsc, BODY_AT + 4 * i, running as u32);
            running += prog_of(progs, v, how).flatten().map_or(0, fns::rx::scratch_words);
        }
    }
    if need > 0 {
        c.reach(F_PROGS, need);
        return;
    }
    c.reach(F_RXSC, rx_at(n) + 4 * running);
}

/// Tuple `i`'s VM scratch at step `st` with pattern value `pattern` (`prepare`'s; empty at a step with no program).
fn rx_scratch<'a>(rxsc: &'a mut [u8], progs: &[u8], atoms: &[u8], n: usize, i: usize, st: &Step, pattern: i64) -> &'a mut [u32] {
    let words = pattern_prog(progs, atoms, st, pattern).map_or(0, fns::rx::scratch_words);
    let at = rx_at(n) + 4 * word::<u32>(rxsc, BODY_AT + 4 * i) as usize;
    if words == 0 { &mut [] } else { rerail_blocks::gens::words_mut::<u32>(rxsc, at, words) }
}

/// A match's value in a row: a number (its ordinal, start or end), or a group's text (its bytes' span in the text).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowVal {
    Num(i64),
    Text(usize, usize),
}

/// Whether a match of match step `st` (its spans in the VM's scratch `sc`, `pos` its ordinal, start and end) holds
/// over text `x`: each entry past the text not `_` present (`match_all`'s places, a group the match took part in), and
/// equal to the value it reads or repeats or the constant it holds. The values it binds, in order, into `vals`.
#[allow(clippy::too_many_arguments)]
fn row_holds(atoms: &[u8], chb: &[u8], st: &Step, at: Located<'_>, p: &[u8], sc: &[u32], x: &[u8], pos: [i64; 3], vals: &mut [RowVal; ch::MAX_ARITY]) -> bool {
    let base = crate::k0::groups_at(st.wh & ch::WH_ALL != 0, 2) as usize;
    let same = |v: RowVal, w: i64| match v {
        RowVal::Num(n) => n == w,
        RowVal::Text(a, b) => atom_text(atoms, w) == Some(&x[a..b]),
    };
    let mut j = 0;
    for c in 2..st.arity {
        let (tag, l, k) = st.col(chb, c);
        if tag == ch::TAG_WILD {
            continue;
        }
        let v = if c < base {
            RowVal::Num(pos[c - 2])
        } else {
            let Some((a, b)) = fns::rx::named(p, (c - base) as u32).and_then(|g| fns::rx::group_span(p, sc, g)) else { return false };
            RowVal::Text(a, b)
        };
        let holds = match tag {
            ch::TAG_BIND => {
                vals[j] = v;
                j += 1;
                true
            }
            ch::TAG_READ => same(v, at(l)),
            ch::TAG_SAME => vals[ch::loc_col(l) as usize] == v,
            ch::TAG_SYM => matches!(v, RowVal::Text(..)) && same(v, k),
            ch::TAG_NUM => v == RowVal::Num(k),
            _ => false,
        };
        if !holds {
            return false;
        }
    }
    true
}

/// Match step `st`'s rows for a tuple, its located values read by `at`, its program `prog` (`None`: regex refuses the
/// pattern, which matches nothing) and the VM's scratch `rx`: `match`'s one whole match (its program compiled whole,
/// searched from the text's start) or each of `match_all`'s, in order (regex's iteration, `rx::next_match`), each that
/// holds (`row_holds`) given to `each` with the text and the values it binds; with `first`, the first alone. How many
/// held. A text that is none (a number) matches nothing.
#[allow(clippy::too_many_arguments)]
fn rows_walk(atoms: &[u8], chb: &[u8], st: &Step, at: Located<'_>, prog: Option<&[u8]>, rx: &mut RxIn<'_>, first: bool, each: &mut dyn FnMut(&[u8], &[RowVal])) -> u32 {
    let (Some(p), Some(x)) = (prog, atom_text(atoms, located(chb, st, 1, at)).filter(|_| matches!(st.col(chb, 1).0, ch::TAG_READ | ch::TAG_SYM))) else { return 0 };
    let all = st.wh & ch::WH_ALL != 0;
    let binds = (2..st.arity).filter(|&c| st.col(chb, c).0 == ch::TAG_BIND).count();
    let mut vals = [RowVal::Num(0); ch::MAX_ARITY];
    let (mut walk, mut held, mut ordinal, mut byte, mut chars) = (fns::rx::Walk::NEW, 0u32, 0i64, 0usize, 0i64);
    loop {
        let hit = if all { fns::rx::next_match(p, x, &mut walk, rx.sc, rx.work) } else { fns::rx::search(p, x, 0, true, rx.sc, rx.work) };
        if !hit {
            break;
        }
        let (a, b) = fns::rx::group_span(p, rx.sc, 0).expect("a match's span");
        let start = chars + i64::from(fns::rx::scalars(x, byte, a));
        let end = start + i64::from(fns::rx::scalars(x, a, b));
        (byte, chars) = (b, end);
        if row_holds(atoms, chb, st, at, p, rx.sc, x, [ordinal, start, end], &mut vals) {
            held += 1;
            each(x, &vals[..binds]);
            if first {
                break;
            }
        }
        ordinal += 1;
        if !all {
            break;
        }
    }
    held
}

/// Match step `st`'s count for a tuple (`rows_walk`), and its rows' texts' bytes: a positive one that binds, its rows;
/// one that binds nothing, whether one holds; a negated one, whether none does.
fn rows_count(atoms: &[u8], chb: &[u8], st: &Step, at: Located<'_>, prog: Option<&[u8]>, rx: &mut RxIn<'_>) -> (u32, u32) {
    let mut bytes = 0u32;
    let test = st.neg() || st.adds == NONE32;
    let held = rows_walk(atoms, chb, st, at, prog, rx, test, &mut |_, vals| {
        for v in vals {
            if let RowVal::Text(a, b) = *v {
                bytes += (b - a) as u32;
            }
        }
    });
    if st.neg() { (u32::from(held == 0), 0) } else if test { (held.min(1), 0) } else { (held, bytes) }
}

/// Match step `st`'s bound entries: each row's values in the room.
fn rows_binds(chb: &[u8], st: &Step) -> u32 {
    (2..st.arity).filter(|&c| st.col(chb, c).0 == ch::TAG_BIND).count() as u32
}

/// Tuple `i` of `fin` at position `p`'s room entries, when its step binds values and holds (its count past none): the
/// frame column the step adds, its entries (a map's one; a match's, its rows' bound entries), and its texts' bytes
/// (`NONE32`: a map's number). Its count's, in `count`'s scratch: the column `count` left the bytes in (`scan` writes
/// the first entry's index there).
fn room_entry(chb: &[u8], fin: &[u8], i: usize, p: u32) -> Option<(usize, u32, u32)> {
    let g = tag(fin, i);
    if g >> TAG_SHIFT != K_MAP || g & TAG_MASK == 0 {
        return None;
    }
    let t = tuple(fin, i);
    let st = step_of(chb, t[T_CHAIN], p).filter(|st| matches!(st.op, ch::OP_MAP | ch::OP_ROWS) && st.adds != NONE32 && !st.neg())?;
    let k = if st.op == ch::OP_ROWS { (g & TAG_MASK) * rows_binds(chb, &st) } else { 1 };
    Some((st.adds as usize, k, t[T_COLS + st.adds as usize]))
}

/// A `map` launch's reads: a frame operator's, then the atoms and the frame in.
const MAP_READS: [usize; 8 + OUTS] = [F_CHAIN, F_DOCS, F_RELS, F_CANDS, F_RUNS, F_RUNS + 1, F_RUNS + 2, F_RUNS + 3, F_RUNS + 4, F_RUNS + 5, F_RUNS + 6, F_RUNS + 7, F_MAP, F_VALS, F_ATOMS, F_IN];

/// `map`'s `count`: a lane a tuple: whether its call holds (its count, one or none), and where it binds a value, its
/// text's length (`NONE32`: a number) in the column it adds (scratch: no step has read it yet); a match's rows
/// (`rows_count`), their texts' bytes in its column.
fn map_count(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let (p, table) = (w.p, c.table);
    let n = frame_len(c.read(F_IN));
    let mut reads = [F_IN; 7 + OUTS + 1];
    reads[..7 + OUTS].copy_from_slice(&MAP_READS[..7 + OUTS]);
    reads[7 + OUTS] = F_PROGS;
    let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, vals, atoms, progs], [fin, rxsc]) = c.views(reads, [F_IN, F_RXSC]);
    let env = Env { atoms, ..Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), vals) };
    let work = core::cell::Cell::new(0);
    for i in tile.items() {
        let t = tuple(fin, i);
        let Some(st) = step_of(chb, t[T_CHAIN], p).filter(|st| owner(st) == K_MAP && of_stratum(chb, rels, t[T_CHAIN])) else { continue };
        let pattern = rx_of(&st).map_or(0, |(e, _)| fn_with(&env, &t, &mut |at| located(chb, &st, e, at)));
        let mut rx = RxIn { progs, sc: rx_scratch(rxsc, progs, atoms, n, i, &st, pattern), work: &work };
        let (k, len) = if st.op == ch::OP_ROWS {
            let prog = pattern_prog(progs, atoms, &st, pattern);
            fn_with(&env, &t, &mut |at| rows_count(atoms, chb, &st, at, prog, &mut rx))
        } else {
            let held = fn_with(&env, &t, &mut |at| fn_holds_at(atoms, chb, &st, at, &mut rx));
            (u32::from(held.is_some()), held.unwrap_or(NONE32))
        };
        set_tuple_word(fin, i, T_TAG, K_MAP << TAG_SHIFT | k);
        if k > 0 && st.adds != NONE32 && !st.neg() {
            set_tuple_word(fin, i, T_COLS + st.adds as usize, len);
        }
    }
}

/// `map`'s `write`: a lane a tuple it owns: where its call holds, the tuple at its place in the next frame, and where
/// it binds a value, the value written into its room entry (a text's bytes at its place in the texts block, its
/// atom `intern_made`'s: `VL_NEW` until then); a match's rows (`rows_walk` again), each its tuple with the column it
/// adds its first room entry, its values in its entries, a text's bytes from the first entry's place (`scan`'s). A
/// tuple's reads lie before its entries (an earlier position's), so the room is read below them and written from them.
/// The run's work: a row a tuple it keeps.
fn map_write(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let w = wave_p(c);
    let (p, table) = (w.p, c.table);
    let n = frame_len(c.read(F_IN));
    let mut reads = [F_IN; 7 + OUTS + 1];
    reads[..5 + OUTS].copy_from_slice(&MAP_READS[..5 + OUTS]);
    reads[5 + OUTS] = F_ATOMS;
    reads[6 + OUTS] = F_IN;
    reads[7 + OUTS] = F_PROGS;
    let mut read = 0u64;
    {
        let ([chb, docs, rels, cands, r0, r1, r2, r3, r4, r5, r6, r7, map, atoms, fin, progs], [out, vals, texts, rxsc]) = c.views(reads, [F_OUT, F_VALS, F_TEXTS, F_RXSC]);
        let stride = frame_stride(out);
        let work = core::cell::Cell::new(0);
        for i in tile.items() {
            let t = tuple(fin, i);
            if t[T_TAG] >> TAG_SHIFT != K_MAP {
                continue;
            }
            let st = step_of(chb, t[T_CHAIN], p).expect("a tuple's map step");
            let room = (st.adds != NONE32 && !st.neg()).then(|| t[T_COLS + st.adds as usize] as usize);
            let place = (t[T_TAG] & TAG_MASK) as usize;
            let put = |out: &mut [u8], at: usize, col: Option<usize>| {
                let o = FR_TUPLES_AT + 4 * stride * at;
                for (w, v) in [t[T_CHAIN], t[T_DOC], t[T_SIGN], 0].into_iter().chain(t[T_COLS..stride].iter().copied()).enumerate() {
                    set_word::<u32>(out, o + 4 * w, v);
                }
                if let Some(x) = col {
                    set_word::<u32>(out, o + 4 * (T_COLS + st.adds as usize), x as u32);
                }
            };
            let split = if st.op == ch::OP_ROWS { room.map_or(vals.len(), vl_at) } else { vals.len() };
            let (lo, hi) = vals.split_at_mut(split);
            let env = Env { atoms, ..Env::new(chb, table, docs, rels, Fix::of(cands, w.group, [r0, r1, r2, r3, r4, r5, r6, r7], map, w.mode), &*lo) };
            let pattern = rx_of(&st).map_or(0, |(e, _)| fn_with(&env, &t, &mut |at| located(chb, &st, e, at)));
            let mut rx = RxIn { progs, sc: rx_scratch(rxsc, progs, atoms, n, i, &st, pattern), work: &work };
            if st.op == ch::OP_ROWS {
                let prog = pattern_prog(progs, atoms, &st, pattern);
                let Some(x0) = room else {
                    // A test: the tuple as it came, where it holds.
                    if fn_with(&env, &t, &mut |at| rows_count(atoms, chb, &st, at, prog, &mut rx)).0 > 0 {
                        put(out, place, None);
                        read += 1;
                    }
                    continue;
                };
                // Each row: its tuple, its values in its entries from the room's first, its texts from the first's place.
                let (mut r, mut e, mut cursor) = (0usize, 0usize, word::<u32>(hi, 8) as usize);
                fn_with(&env, &t, &mut |at| {
                    rows_walk(atoms, chb, &st, at, prog, &mut rx, false, &mut |x, row| {
                        put(out, place + r, Some(x0 + e));
                        for v in row {
                            let o = 4 * VL_WORDS * e;
                            let (value, at, len) = match *v {
                                RowVal::Num(k) => (k as u64, NONE32, 0),
                                RowVal::Text(a, b) => {
                                    texts[VT_AT + cursor..VT_AT + cursor + (b - a)].copy_from_slice(&x[a..b]);
                                    cursor += b - a;
                                    (VL_NEW, (cursor - (b - a)) as u32, (b - a) as u32)
                                }
                            };
                            set_word::<u64>(hi, o, value);
                            set_word::<u32>(hi, o + 8, at);
                            set_word::<u32>(hi, o + 12, len);
                            e += 1;
                        }
                        r += 1;
                    })
                });
                read += r as u64;
                continue;
            }
            // Its call again (its count's): a text written where `scan` placed it.
            if fn_with(&env, &t, &mut |at| fn_holds_at(atoms, chb, &st, at, &mut rx)).is_none() {
                continue;
            }
            let value = room.map(|x| {
                let (tp, tl) = (word::<u32>(env.vals, vl_at(x) + 8) as usize, word::<u32>(env.vals, vl_at(x) + 12) as usize);
                let mut o = if tp == NONE32 as usize { Out::count() } else { Out::into(&mut texts[VT_AT + tp..VT_AT + tp + tl]) };
                match fn_with(&env, &t, &mut |at| fn_call(atoms, chb, &st, at, &mut o, &mut rx)) {
                    Some(Value::Number(v)) => v as u64,
                    _ => VL_NEW,
                }
            });
            if let (Some(x), Some(v)) = (room, value) {
                set_word::<u64>(lo, vl_at(x), v);
            }
            put(out, place, None);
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
    let (out, e) = if wave_of(chb, t[T_CHAIN]) == ch::WAVE_SINGLE {
        (word::<u32>(chb, ch::chain_at(chb, t[T_CHAIN] as usize) + 44), None)
    } else {
        let Some(e) = rel_find(rels, st.rel).filter(|&e| rel(rels, e, RL_OUT) != NONE32) else { return Some(End::Unbound) };
        (rel(rels, e, RL_OUT), Some(e))
    };
    if out == NONE32 || out / OUTS as u32 != group {
        return None;
    }
    let counts = match e {
        Some(e) if counted(&st) => {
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
        let d = env.doc(t[T_DOC] as usize);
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
/// wide as the widest head row.
fn head_size(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = wave_p(c).p;
    let (cand, width) = {
        let (fin, chb) = (c.read(H_IN), c.read(H_CHAIN));
        let heads = (0..frame_len(fin)).filter(|&i| tag(fin, i) >> TAG_SHIFT == K_HEAD);
        heads.fold((0usize, 0usize), |(n, w), i| (n + 1, w.max(step_of(chb, tuple(fin, i)[T_CHAIN], p).map_or(0, |st| st.arity))))
    };
    let cap = (2 * cand).max(16).next_power_of_two();
    if !c.reach(H_SET, set_row_at(cap, width, cap)) {
        return;
    }
    let ([], [set]) = c.views([], [H_SET]);
    set_word::<u32>(set, SET_CAP_AT, cap as u32);
    set_word::<u32>(set, SET_WIDTH_AT, width as u32);
    for e in 0..cap * SET_WORDS {
        set_word::<u32>(set, SET_TABLE_AT + 4 * e, 0);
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
}

fn key_of(env: &Env<'_>, rels: &[u8], fin: &[u8], i: usize, p: u32, group: u32) -> Key {
    let t = tuple(fin, i);
    let Some(End::Head { st, out, e, counts }) = end_of(env.chb, rels, &t, p, group) else { unreachable!("a candidate ends its chain at a head") };
    let sign = t[T_SIGN] as i32;
    let neg = if counts.is_none() { u32::from(sign < 0) << 31 } else { 0 };
    Key { port: out | neg, row: row_of(env, &t, &st), arity: st.arity, e, counts, sign }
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
        let writes = if k.counts.is_some() {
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
        let (r, [fin, set]) = c.views(HEAD_READS, [H_IN, H_SET]);
        let (env, rels) = (henv(table, &r, w.group), r[2]);
        for i in tile.items() {
            if tag(fin, i) != K_HEAD << TAG_SHIFT | 1 {
                continue;
            }
            let k = key_of(&env, rels, fin, i, w.p, w.group);
            let row = &k.row[..k.arity];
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
    // A writer: its output, and whether it is a candidate (a set row lost).
    let writer = |chb: &[u8], rels: &[u8], fin: &[u8], i: usize| {
        (tag(fin, i) == K_HEAD << TAG_SHIFT | 1).then(|| {
            let t = tuple(fin, i);
            let Some(End::Head { out, counts, .. }) = end_of(chb, rels, &t, w.p, w.group) else { unreachable!("a writer ends its chain at a head") };
            (out, counts.is_none() && (t[T_SIGN] as i32) < 0)
        })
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
        let place = match writer(chb, rels, fin, i) {
            Some((_, true)) => {
                cbase += 1;
                cbase - 1
            }
            Some((out, false)) => {
                let b = &mut base[out as usize];
                let place = *b;
                if *b != UNPLACED {
                    *b += 1;
                    written += 1;
                }
                place
            }
            None => continue,
        };
        set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | place);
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

pub const HEAD_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "count", items: head_items, run: head_count, again: None },
    TwinPhase { name: "size", items: |_| 1, run: head_size, again: None },
    TwinPhase { name: "claim", items: head_items, run: head_claim, again: None },
    TwinPhase { name: "settle", items: head_items, run: head_settle, again: None },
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
