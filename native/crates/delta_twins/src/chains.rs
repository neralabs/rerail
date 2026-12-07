//! `chains` (decision 0736; the join phase's build, §4, J1): a program's K-form lowered into its chains, the data the
//! join operators run. It applies the Bootstrap's §3 sentences and nothing else: a rule's steps in key order; a
//! variable bound at its first occurrence and read at every later one; an `atom` step a join on its bound columns
//! (a test when it binds nothing), a `not` step a semi-join with `neg`, a `cmp` step a filter. A chain runs its tests
//! as soon as their variables are bound (the joins design pass's §4.2 and §4.8: every filter, semi-join and anti-join at
//! the outermost level where its last variable is bound): after its first step, each next step is the first test in
//! key order (`is_test`), else the first step left in key order. A step's side is its place in key order's.
//!
//! A rule whose atoms all read one document's views runs in that document's single-file wave: one chain, every step
//! on its document's tape. Any other rule runs in the cross-file wave: its chain over every step's after side (a cold
//! run's), and a chain a term, one for each step that reads a relation (a body's change is a sum of terms: term `i`
//! starts from step `i`'s change, the steps before it read their after side, those past it their before side).
//!
//! A chain is its steps in the order they run, each step its operator, its relation (a view, or a trace by its name)
//! and side, its key `(k, j)`, the frame column it adds (a row id: a view's node, a trace's `RowId`) and each column's
//! entry: a variable it binds, one it reads (where: a frame column, the relation read through it, and that
//! relation's column), one it tests against its own row, a constant or `_`. The chain is its own binding table: a
//! variable is found where an earlier entry bound it. The pattern a step probes a trace by (its bound columns) is
//! listed once a relation (`finish`): the indexes the program's traces need.
//!
//! Refused, naming the rule (every refused rule listed, the first by module and rule): a chain longer than
//! `MAX_STEPS`; a step or head wider than `MAX_ARITY`; a cross-file rule that steps on a view of nodes (node ids never
//! cross files; `doc` holds none); a `not` or `cmp` that reads a variable no earlier step bound; a head variable no
//! step binds; a comparison of no known operator; an argument that is no term; a rule that negates its own recursive
//! part (recursion through negation: no stratum order runs it); an aggregate in a single-file rule, of no form R14
//! maintains, whose context cannot bind a variable its body tests, or whose body or context reaches its rule's
//! recursive part. A refused program sets the launch's refusal (AD-002).
//!
//! Slots: the eight K-form relations' heads (read; the layers below each by reference), the atoms (read: the names it
//! compares), the language's table (read: their texts, for the UKL), and the chain block (write).
//!
//! An aggregate (R14, S3; the *Incremental Primitives* page, §11) is a step `(k, -1)` named by its operator, its body
//! the rule's steps `(k, 0..)`. Its rule is lowered in parts, each its own chains: the rule (its body left out, its step
//! a probe of the aggregate's `G` by its shared variables, binding its result), the aggregate's context (where its
//! body only tests a shared variable: the rule's other steps that bind it, into `C`, counted) and its body (with `C` a
//! literal, into the rows `group` sums, or `min` and `max`'s values `M`, counted). Each aggregate's analysis is a record
//! of the chain block (`analyse`), read where it lies by the lowering and the planner (`Rv`).
//!
//! Phases: `names` (one item: the names' symbols), `count` (an item a `k_rule` row: its aggregates), `aggs` (one item:
//! the aggregates' records' room), `measure` (an item a rule: its aggregates analysed, its chains' sizes), `scan` (one
//! item: each rule's place, the directory, the patterns' table), `place` (an item a rule: its chains written),
//! `finish` (one item: the patterns, the refusals, the lists, the longest chain).

use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::atoms::find_in;
use rerail_blocks::bistate::{ColumnIndex, Read, RowId};
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::maps::hash_bytes;
use rerail_blocks::relation::View;

crate::params! {
    /// The K-form relations' heads, in `kform::RELATIONS`' order (block ids in the descriptor table; `NONE`: empty).
    pub struct ChainsP {
        pub k_rule: u64,
        pub k_step: u64,
        pub k_arg: u64,
        pub k_var: u64,
        pub k_str: u64,
        pub k_num: u64,
        pub k_wild: u64,
        pub k_order: u64,
        pub k_shape: u64,
    }
}

/// No head, no value.
pub const NONE: u64 = u64::MAX;
pub const NONE32: u32 = u32::MAX;

/// The slots: the relations' heads, then these.
pub const ATOMS: usize = R;
pub const LANG: usize = R + 1;
pub const CHAIN_BLOCK: usize = R + 2;

/// The K-form relations, as `kform::RELATIONS` lists them, and their arities.
const R: usize = 9;
const ARITY: [usize; R] = [3, 6, 6, 3, 3, 3, 2, 2, 6];
const RULE: usize = 0;
const STEP: usize = 1;
const ARG: usize = 2;
const VAR: usize = 3;
const STR: usize = 4;
const NUM: usize = 5;
const WILD: usize = 6;
const ORDER: usize = 7;
const SHAPE: usize = 8;

/// The longest body a chain is built for, and the widest step.
pub const MAX_STEPS: usize = 64;
pub const MAX_ARITY: usize = 16;

/// The names it compares, in order: the views (`tape::View::ALL`'s), the comparisons' operators, the K-form's
/// relations the single-file wave writes (`kform::RELATIONS`' first eight: no rule derives `k_shape`), a join shape
/// hint's setting and waits (`shape`, `after`, `bound`: `k0_pass` reads them, `k_shape` holds the waits), K-form's step kinds
/// (`intern::STEP_KINDS`). The first `CHAIN_NAMES` are the language's names before its step kinds
/// (`intern::language_names`).
pub const CHAIN_NAMES: [&str; 24] = [
    "node", "kind", "field", "child", "text", "value", "doc", "=", "!=", "<", "<=", ">", ">=", "k_rule", "k_step", "k_arg", "k_var", "k_str", "k_num", "k_wild", "k_order", "shape",
    "after", "bound",
];
pub const NAMES: usize = CHAIN_NAMES.len() + crate::intern::STEP_KINDS.len() + AGG_OPS.len();
/// The aggregates' operators R14 maintains (the *Incremental Primitives* page, §11), named past the step kinds: an
/// aggregate's step is named by its operator. Their codes are their places plus one (`AGG_COUNT` ..).
pub const AGG_OPS: [&str; 4] = ["count", "sum", "min", "max"];
pub const AGG_COUNT: u32 = 1;
pub const AGG_SUM: u32 = 2;
pub const AGG_MIN: u32 = 3;
pub const AGG_MAX: u32 = 4;
/// The first operator's name.
pub const N_COUNT: usize = CHAIN_NAMES.len() + crate::intern::STEP_KINDS.len();
/// An atom (a step kind).
pub const N_ATOM: usize = CHAIN_NAMES.len();
/// The K-form's relations' first name, and their count.
pub const N_KFORM: usize = 13;
pub const KFORM: usize = 8;
/// A join shape hint's setting (`.shape`), and its waits: a literal of a relation joined (`after`), a variable bound
/// (`bound`).
pub const N_SHAPE: usize = 21;
pub const N_AFTER: usize = 22;
pub const N_BOUND: usize = 23;
pub const N_NOT: usize = CHAIN_NAMES.len() + 1;
pub const N_CMP: usize = CHAIN_NAMES.len() + 2;
/// A function's call (`fn`; R13, the *Incremental Primitives* page §9).
pub const N_FN: usize = CHAIN_NAMES.len() + 3;
/// An aggregate (`agg`; R14, the *Incremental Primitives* page §11).
pub const N_AGG: usize = CHAIN_NAMES.len() + 4;
/// The comparison `=`, which a function's call is read from (`v = @f(…)`).
pub const N_EQ: usize = 7;
const _: () = assert!(CHAIN_NAMES[N_EQ].len() == 1 && CHAIN_NAMES[N_EQ].as_bytes()[0] == b'=');
/// The views: their arities, and the column holding the node a row is (`NONE32`: `doc`, a row the document).
pub const VIEWS: usize = 7;
pub const VIEW_DOC: u32 = 6;
const VIEW_ARITY: [usize; VIEWS] = [5, 3, 4, 4, 3, 3, 3];
pub const VIEW_NODE_COL: [u32; VIEWS] = [1, 1, 3, 2, 1, 1, NONE32];

/// The chain block's words, at `BODY_AT` (u32s): the names' symbols (0: an atom the atoms lack; room for 40); the rules (the
/// `k_rule` rows counted), the chains, the longest chain's steps (P), the refused rules and the first refusal (why,
/// module, rule), the patterns and their table's entries and place, the directory's place and the block's used end;
/// the widest frame (the columns a chain adds, the most), the single-file chains and their list's place, and the
/// chains whose head is no K-form relation; the language's symbols (each kind's, then each field's, by code: what a
/// view's `kind` and `field` columns hold); then each rule's item.
pub const CH_NAMES_AT: usize = BODY_AT;
pub const CH_RULES_AT: usize = BODY_AT + 160;
pub const CH_CHAINS_AT: usize = BODY_AT + 164;
pub const CH_LONGEST_AT: usize = BODY_AT + 168;
pub const CH_REFUSED_AT: usize = BODY_AT + 172;
pub const CH_WHY_AT: usize = BODY_AT + 176;
pub const CH_MODULE_AT: usize = BODY_AT + 180;
pub const CH_RULE_AT: usize = BODY_AT + 184;
pub const CH_PATTERNS_AT: usize = BODY_AT + 188;
pub const CH_PCAP_AT: usize = BODY_AT + 192;
pub const CH_PTABLE_AT: usize = BODY_AT + 196;
pub const CH_DIR_AT: usize = BODY_AT + 200;
pub const CH_END_AT: usize = BODY_AT + 204;
pub const CH_WIDEST_AT: usize = BODY_AT + 208;
pub const CH_SINGLE_AT: usize = BODY_AT + 212;
pub const CH_SLIST_AT: usize = BODY_AT + 216;
pub const CH_UNPORTED_AT: usize = BODY_AT + 220;
/// The cross-file wave's lists (their counts and places, in the single-file list's room after it): the cold chains
/// (a rule's chain over every step's after side), the term chains and the recheck chains.
pub const CH_COLD_AT: usize = BODY_AT + 224;
pub const CH_CLIST_AT: usize = BODY_AT + 228;
pub const CH_TERMS_AT: usize = BODY_AT + 232;
pub const CH_TLIST_AT: usize = BODY_AT + 236;
pub const CH_RECHECKS_AT: usize = BODY_AT + 240;
pub const CH_RLIST_AT: usize = BODY_AT + 244;
/// The round chains (the *Δfix by Levels* page's §4): the terms whose source is their head's own relation, first in the
/// terms' list, their count here. A round past the first that reads no input's change runs these alone.
pub const CH_ROUNDS_AT: usize = BODY_AT + 248;
/// The map steps of the chains lowered (R13): a wave's program runs `map` and `intern_made` at each position only when
/// there are some.
pub const CH_MAPS_AT: usize = BODY_AT + 252;
/// The aggregates' chains (R14, S3): their list's length and place (the contexts' chains, then the bodies'); the
/// aggregates' records' place (`AGG_BYTES` each, a rule's back to back from its item's first: `ITEM_RECORD`) and how
/// many there are.
pub const CH_AGGS_AT: usize = BODY_AT + 256;
pub const CH_ALIST_AT: usize = BODY_AT + 260;
pub const CH_ADESC_AT: usize = BODY_AT + 264;
pub const CH_NAGGS_AT: usize = BODY_AT + 268;
/// A single-file rule's aggregates' chains: their list's length and place (the contexts' chains, then the bodies'),
/// run a document at a time before the single-file chains (S4).
pub const CH_SAGGS_AT: usize = BODY_AT + 272;
pub const CH_SALIST_AT: usize = BODY_AT + 276;
/// The seeded body chains (S4c, `WAVE_REDERIVE`): their list's length and place.
pub const CH_DERIVES_AT: usize = BODY_AT + 280;
pub const CH_DLIST_AT: usize = BODY_AT + 284;
/// The language's kinds and fields (`tape::KIND_NAMES`', `FIELD_NAMES`': code 0 named by none), and their symbols'
/// place.
pub const KINDS: usize = rerail_rr_syntax::tape::KIND_NAMES.len();
pub const FIELDS: usize = rerail_rr_syntax::tape::FIELD_NAMES.len();
pub const CH_LSYMS_AT: usize = BODY_AT + 288;
const _: () = assert!(NAMES * 4 <= CH_RULES_AT - CH_NAMES_AT && CH_DLIST_AT < CH_LSYMS_AT);
/// The names a call of a function may use (`functions::names`, the language's): each one's symbol (0: an atom the
/// atoms lack), then its words (`functions::name_words`), `CH_FN_BYTES` a name.
pub const CH_FNS_AT: usize = CH_LSYMS_AT + 4 * (KINDS + FIELDS);
pub const CH_FN_BYTES: usize = 4 * (1 + crate::functions::NAME_WORDS);
/// Each rule's item, four words: `count` writes its chain's words, its chains, its steps and its trace steps (the low
/// and high half), and why it is refused (0: not); `scan` its first chain's number in place of its words; `place`
/// a refusal its walk found.
pub const CH_ITEMS_AT: usize = (CH_FNS_AT + CH_FN_BYTES * crate::functions::NAMES).next_multiple_of(16);
/// An item's words: its chains' room (`measure`; `scan` makes it its first chain), its chains, its steps and trace steps
/// (`measure`; `finish` makes it its flags), why it is refused, its aggregates (`count`, R14) and its first aggregate's
/// record's number (`aggs`).
pub const ITEM_BYTES: usize = 24;
pub const ITEM_AGGS: usize = 16;
pub const ITEM_RECORD: usize = 20;

/// An aggregate's record (R14, S3; `measure` writes it, once a program, and `lower` and the planner read it where it
/// lies): its key `k` (its step's `(k, -1)`, its body's `(k, 0..)`), its operator (`AGG_COUNT` ..), its place among
/// its rule's aggregates (its relations' names: `agg_rel`), its shared variables' count; which of them its context
/// binds (its relation `C`'s columns, a bit a variable) and which its body only tests (a bit a variable; none: no
/// context); its context's steps (a bit a key `k` of its rule's: a step `(k, -1)`, two words); its context's chains
/// and its body's; a `min` or `max`'s window's first room (`cap₀`: S4c, the most extreme values a group's window holds
/// before its first rederive); its rank's word (`AR_RANK`, S5: 0, none) and the form its cold run takes (`AR_FORM`,
/// S5: `FORM_RANK`, or 0, the range's; a rank's starts at the rank's, which a single-file rule's keeps, and the planner
/// prices the two for a cross-file rule's); then its shared variables' names, `MAX_ARITY` of them, in the order its body
/// first reads them, and a rank's key variable `i` in the slot past them.
pub const AGG_BYTES: usize = AR_X + 8 * MAX_ARITY;
pub const AR_K: usize = 0;
pub const AR_OP: usize = 4;
pub const AR_A: usize = 8;
pub const AR_NX: usize = 12;
pub const AR_CMASK: usize = 16;
pub const AR_TMASK: usize = 20;
pub const AR_STEPS: usize = 24;
pub const AR_CCHAINS: usize = 32;
pub const AR_BCHAINS: usize = 36;
pub const AR_CAP0: usize = 40;
pub const AR_RANK: usize = 44;
pub const AR_FORM: usize = 48;
pub const AR_X: usize = 56;
/// `AR_FORM`'s rank form (S5): the rank chain, `K` folded, a count a context row.
pub const FORM_RANK: u32 = 1;

/// A rank's word (R14, S5; the *Incremental Primitives* page, "S5, in detail"): a `count` whose body tests its one
/// context variable `j` (its only tested variable, every shared one bound by its context) by one comparison `i op j`
/// alone, `i` a variable of the body's own. Its comparison's code (`<` .. `>=`: 2 to 5; 0, no rank form), whether `i`
/// is its first entry, its step `(k, s)`, `j`'s place among the shared variables, and `K`'s widest arity. The form
/// chosen is a word of its own (`AR_FORM`): the planner's lane writes it and no lane of the planner reads it.
pub const RK_CODE_MASK: u32 = 0x7;
pub const RK_FIRST: u32 = 1 << 3;
pub const RK_STEP_SHIFT: u32 = 4;
pub const RK_STEP_MASK: u32 = 0x3F << RK_STEP_SHIFT;
pub const RK_J_SHIFT: u32 = 10;
pub const RK_J_MASK: u32 = 0x1F << RK_J_SHIFT;
pub const RK_ARITY_SHIFT: u32 = 16;
pub const RK_ARITY_MASK: u32 = 0xFF << RK_ARITY_SHIFT;
const _: () = assert!(MAX_STEPS <= 64 && MAX_ARITY < 32);
/// A `min` or `max`'s first window room until the planner chooses it (the *Incremental Primitives* page, §11 "S4, in
/// detail": a constant in the chain block, in each aggregate's record; S6 measures the groups).
pub const AGG_CAP0: u32 = 16;

/// A chain's words (u32s): its module, rule and head; its stratum (`k_order`'s; `NONE32`: none); its term (the source
/// step's place in key order; `NONE32`: the chain over every step); its wave (`WAVE_SINGLE`, `WAVE_CROSS`,
/// `WAVE_RECHECK`); its steps;
/// its frame's width (the columns its steps add); its head's arity; its rule's item; its place among its rule's
/// chains; its head's K-form relation (`NONE32`: none, `finish`'s). Then its steps, then its head, a step of its own.
pub const CHAIN_WORDS: usize = 12;
/// A step's words: its operator, its relation (a symbol: a view's name, a trace's, a comparison's operator, the
/// head's), its arity, where it reads (a view, `WHERE_TRACE`, or a comparison's code; its side a byte up, `neg` two),
/// its key `(k, j)`, the frame column it adds (`NONE32`: none) and its pattern (a bit a column bound). Then its
/// columns' entries.
pub const STEP_WORDS: usize = 8;
/// A column's entry: its tag, its location (a frame column, a source two bytes up and a column three: `loc`) and
/// its value (a variable's name, a constant), two words.
pub const COL_WORDS: usize = 4;

pub const OP_SOURCE: u32 = 1;
pub const OP_JOIN: u32 = 2;
pub const OP_SEMI: u32 = 3;
pub const OP_ANTI: u32 = 4;
pub const OP_FILTER: u32 = 5;
pub const OP_HEAD: u32 = 6;
/// A recheck chain's first step: the candidate's row of the head's relation, given in its frame column 0 (a row id of
/// the head's before state), its columns bound there and its constants tested.
pub const OP_GIVEN: u32 = 7;
/// A recheck chain's end: its candidate derived.
pub const OP_CHECK: u32 = 8;
/// A function's call (R13; the *Incremental Primitives* page §9): its `where` the function (`functions::F`), read
/// forwards or by an inverse; its entries the function's arguments, then its result. A result it binds is its frame
/// column's (`adds`): the index of its value in the wave's value room (`SRC_VALUE`). A result bound already, or a
/// constant, is tested against the value; `_` asks only that it has one.
pub const OP_MAP: u32 = 9;
/// A rank's count (R14, S5): its relation `K`'s after state, one folded layer (its rows in its canonical order, each
/// live), its entries `X'`'s values then `j`'s; the rows of `K` whose first columns are `X'` and whose next, `i`, holds
/// the comparison (`WH_COUNT_*`) against `j`, counted by two binary searches over the rows' cells. Its frame column (it
/// adds one) holds the count, read at `SRC_COUNT`; a count of 0 ends the tuple. `semi`'s kernel runs it.
pub const OP_COUNT: u32 = 10;

/// A chain's wave: the single-file wave's, the cross-file wave's (a cold chain or a term), or a recheck chain (0328: a
/// head row a lost derivation made a candidate, derived again over the after side or retracted).
pub const WAVE_SINGLE: u32 = 0;
pub const WAVE_CROSS: u32 = 1;
pub const WAVE_RECHECK: u32 = 2;
/// An aggregate's context's chains and its body's (R14, S3): cross-file chains run before the stage's own (S4), whose
/// heads are the aggregate's relations (`agg_rel`).
pub const WAVE_CONTEXT: u32 = 3;
pub const WAVE_BODY: u32 = 4;
/// A single-file rule's aggregate's context's chain and its body's: single-file chains, run over each document before
/// the single-file chains (S4); their heads the document's `C`, `G` or `M`.
pub const WAVE_SINGLE_CONTEXT: u32 = 5;
pub const WAVE_SINGLE_BODY: u32 = 6;
/// A rank's chains (S5): its rank chain, the body without its context's literal and its comparison, its head `K` (every
/// variable the body binds, `X'` then `i` first, and a `_` of a source or join a column of its own: a row a binding); its
/// count chain, `source C; count K; head G(X, n)`, run in a pass of its own (`PART_RANK`) once `K` is folded. Then the
/// single-file wave's.
pub const WAVE_RANK_BODY: u32 = 8;
pub const WAVE_RANK: u32 = 9;
pub const WAVE_SINGLE_RANK_BODY: u32 = 10;
pub const WAVE_SINGLE_RANK: u32 = 11;
/// A `min` or `max` body's seeded chain (S4c): its group's key given (`R_a(X)`: a rederive candidate's row of the
/// aggregate's `G` before, at key `(k, -3)`), then the body's steps over the after states, its head the body's `M`. Run in the
/// rederive pass alone (`MODE_REDERIVE`), for the groups whose window emptied while values lay past it.
pub const WAVE_REDERIVE: u32 = 7;

/// Whether wave `w` is the single-file wave's: a rule's own chain, or its aggregates' (none of them planned).
pub const fn single_wave(w: u32) -> bool {
    matches!(w, WAVE_SINGLE | WAVE_SINGLE_CONTEXT | WAVE_SINGLE_BODY | WAVE_SINGLE_RANK_BODY | WAVE_SINGLE_RANK)
}

/// Whether the planner plans a chain of wave `w`: a cross-file chain's but a seeded body chain's (its key given, its
/// steps in key order: a pass that runs where a window emptied) and a rank's count chain (a source and a count: no
/// join to order).
pub const fn planned(w: u32) -> bool {
    !single_wave(w) && w != WAVE_REDERIVE && w != WAVE_RANK
}

pub const TAG_BIND: u32 = 1;
pub const TAG_READ: u32 = 2;
pub const TAG_SAME: u32 = 3;
pub const TAG_SYM: u32 = 4;
pub const TAG_NUM: u32 = 5;
pub const TAG_WILD: u32 = 6;
/// The empty text: an inverse's argument (`@str_concat` read backwards by `str_between`, `functions::Src::Empty`).
pub const TAG_EMPTY: u32 = 7;

/// A location's sources past the views: a function's value (its frame column the value's index in the wave's value
/// room), the trace of the step that added its frame column, and the run's document.
pub const SRC_VALUE: u32 = 0xFD;
/// A count's location (S5): its frame column's word is the value.
pub const SRC_COUNT: u32 = 0xFC;
pub const SRC_TRACE: u32 = 0xFE;
pub const SRC_DOC: u32 = 0xFF;
/// A frame column of none.
pub const FCOL_NONE: u32 = 0xFF;
pub const WHERE_TRACE: u32 = 0xFF;

pub const SIDE_AFTER: u32 = 0;
pub const SIDE_BEFORE: u32 = 1;
pub const SIDE_CHANGE: u32 = 2;
/// A term's step past its source in key order: the tuple's side, by its sign (0328 §3): a row added joins the after
/// state, a row gone the before state.
pub const SIDE_SIGNED: u32 = 3;
/// A term's step before its source in key order: the rows kept, live in both states (0678 step 5). So each derivation
/// gained or lost is in one term at most, and a term's change is the least one: a count stays exact.
pub const SIDE_KEPT: u32 = 4;

/// A head step's `where` word: its relation counted (`finish`'s), a bit three bytes up. A cross-file relation is
/// counted when one of its rules projects a body variable away ("Changes in their size" §A; 0678 step 9): its rows'
/// derivation counts are kept in a relation of their own, and its rules have no recheck chain.
pub const COUNTED: u32 = 1 << 24;
/// A body's head's aggregate (R14, S3): its operator's code (`AGG_COUNT` ..) at these bits of its head's `where` word.
/// `group` (S4) sums its rows into the aggregate's `G`; a `min` or `max` head is `M`, counted.
pub const HEAD_AGG_SHIFT: u32 = 25;
pub const HEAD_AGG_MASK: u32 = 0x7 << HEAD_AGG_SHIFT;

/// The aggregates' relations (R14, S3): named by the chain block, past every atom (atoms count up from 0, far below
/// 2^31): `G` (a row a group, the aggregate's value its last column), `M` (`min` and `max`'s body's head, whose name
/// keys its values' claims: a group's window is its stage's cache's, S4c), `C` (the context) and `K` (a rank's
/// bindings, S5), by the rule's item and the aggregate's place among its rule's, four names a place.
pub const AGG_REL: u32 = 1 << 31;
pub const AGG_G: u32 = 0;
pub const AGG_M: u32 = 1;
pub const AGG_C: u32 = 2;
pub const AGG_K: u32 = 3;
pub const AGG_PARTS: u32 = 4;
/// The most aggregates a rule holds (each a step and a literal of its body at least), and the most rules a chain block
/// names aggregates' relations for.
pub const MAX_AGGS: usize = MAX_STEPS / 2;
pub const MAX_AGG_ITEMS: usize = 1 << 23;
pub const fn agg_rel(item: usize, a: usize, part: u32) -> u32 {
    AGG_REL | (item as u32) << 8 | (AGG_PARTS * a as u32 + part)
}

pub const WHY_TOO_LONG: u32 = 1;
pub const WHY_TOO_WIDE: u32 = 2;
pub const WHY_CROSS_VIEW: u32 = 3;
pub const WHY_NOT_UNBOUND: u32 = 4;
pub const WHY_CMP_UNBOUND: u32 = 5;
pub const WHY_HEAD_UNBOUND: u32 = 6;
pub const WHY_BAD_OP: u32 = 7;
pub const WHY_BAD_TERM: u32 = 8;
/// A rule that negates a relation of its own recursive part (its head, or one that reaches it): recursion through
/// negation, which no stratum order can run (R11).
pub const WHY_NEG_RECURSIVE: u32 = 9;
/// A call of a name no function of the table has with that many arguments (`functions::by_name`): the functions that
/// read the tape are R15's, the world's R19's.
pub const WHY_FN_UNKNOWN: u32 = 10;
/// A function's call whose arguments no earlier step binds, and that no inverse reads from its result.
pub const WHY_FN_UNBOUND: u32 = 11;
/// An aggregate whose body or context reaches its rule's recursive part (not stratified, as `WHY_NEG_RECURSIVE`).
pub const WHY_AGG_RECURSIVE: u32 = 12;
/// An aggregate of no form R14 maintains (`join`, `product`, `mean`).
pub const WHY_AGG_FORM: u32 = 13;
/// An aggregate's shared variable that neither its body nor the rule's other literals bind.
pub const WHY_AGG_UNBOUND: u32 = 14;

/// Why a rule is refused, by its code.
pub const WHY: [&str; 15] = [
    "",
    "a body longer than a chain is built for",
    "a step or head wider than a chain is built for",
    "a cross-file rule that steps on a view of nodes",
    "a negation of a variable no earlier step binds",
    "a comparison of a variable no earlier step binds",
    "a head variable no step binds",
    "a comparison of no known operator",
    "an argument that is no term",
    "a negation of its own recursive part (recursion through negation: not stratified)",
    "a call of no function the table holds (the tape's are R15's, the world's R19's)",
    "a function's call whose arguments no earlier step binds",
    "an aggregate of its own recursive part (recursion through an aggregate: not stratified)",
    "an aggregate of no form R14 maintains (join, product, mean)",
    "an aggregate's shared variable that neither its body nor its rule's other literals bind",
];

/// A location's word.
pub const fn loc(fcol: u32, src: u32, col: u32) -> u32 {
    fcol | src << 8 | col << 16
}
pub const fn loc_fcol(l: u32) -> u32 {
    l & 0xFF
}
pub const fn loc_src(l: u32) -> u32 {
    l >> 8 & 0xFF
}
pub const fn loc_col(l: u32) -> u32 {
    l >> 16 & 0xFF
}

/// A chain's words for `steps` steps of `cols` columns in all and a head of `head` columns.
pub const fn chain_words(steps: usize, cols: usize, head: usize) -> usize {
    CHAIN_WORDS + STEP_WORDS * (steps + 1) + COL_WORDS * (cols + head)
}

fn col(c: usize) -> ColumnIndex {
    ColumnIndex::new(c as u16)
}

/// The K-form relations' states, through the launch's table.
struct Kf<'t> {
    v: [Option<View<'t>>; R],
}

impl<'t> Kf<'t> {
    fn of(table: &'t Table<'t>, p: &ChainsP) -> Kf<'t> {
        let heads = [p.k_rule, p.k_step, p.k_arg, p.k_var, p.k_str, p.k_num, p.k_wild, p.k_order, p.k_shape];
        Kf { v: core::array::from_fn(|r| (heads[r] != NONE).then(|| View::chain(table, Some(heads[r] as u32), ARITY[r]).expect("a K-form relation's state, its layers reached by reference"))) }
    }

    fn get(&self, r: usize, id: RowId, c: usize) -> i64 {
        Read::get(self.v[r].as_ref().expect("a state"), id, col(c))
    }

    /// Each live row of relation `r` whose first two columns are `a` and `b`.
    fn each2(&self, r: usize, a: i64, b: i64, f: &mut dyn FnMut(RowId)) {
        let Some(v) = self.v[r].as_ref() else { return };
        let (cols, key) = ([col(0), col(1)], [a, b]);
        for id in Read::matching(v, &cols, &key) {
            f(id);
        }
    }

    /// The first live row of relation `r` whose first two columns are `a` and `b`.
    fn first2(&self, r: usize, a: i64, b: i64) -> Option<RowId> {
        let v = self.v[r].as_ref()?;
        let (cols, key) = ([col(0), col(1)], [a, b]);
        Read::matching(v, &cols, &key).next()
    }

    /// Module `m`'s stratum, `k_order`'s (`NONE32`: none).
    fn stratum(&self, m: i64) -> u32 {
        let Some(v) = self.v[ORDER].as_ref() else { return NONE32 };
        let (cols, key) = ([col(0)], [m]);
        Read::matching(v, &cols, &key).next().map_or(NONE32, |id| Read::get(v, id, col(1)) as u32)
    }

    /// Term `t` of module `m`: its tag (`TAG_BIND` a variable's, `TAG_SYM`, `TAG_NUM`, `TAG_WILD`; 0: none) and value.
    fn term(&self, m: i64, t: i64) -> (u32, i64) {
        if let Some(id) = self.first2(VAR, m, t) {
            return (TAG_BIND, self.get(VAR, id, 2));
        }
        if let Some(id) = self.first2(STR, m, t) {
            return (TAG_SYM, self.get(STR, id, 2));
        }
        if let Some(id) = self.first2(NUM, m, t) {
            return (TAG_NUM, self.get(NUM, id, 2));
        }
        if self.first2(WILD, m, t).is_some() {
            return (TAG_WILD, 0);
        }
        (0, 0)
    }

    /// Rule `rule`'s argument `i` of step `(k, j)` (the head's: `(-1, -1)`): its term.
    fn arg(&self, m: i64, rule: i64, k: i64, j: i64, i: usize) -> Option<i64> {
        self.arg_at(m, rule, k, j, i as i64)
    }

    /// Step `id`'s entry `i`: its argument `i`, but a function's call's last entry its result (argument −1).
    fn step_arg(&self, names: &[i64; NAMES], m: i64, rule: i64, id: RowId, i: usize) -> Option<i64> {
        let (k, j) = self.key(id);
        let last = self.get(STEP, id, 4) == names[N_FN] && i + 1 == self.arity(m, rule, k, j);
        self.arg_at(m, rule, k, j, if last { -1 } else { i as i64 })
    }

    fn arg_at(&self, m: i64, rule: i64, k: i64, j: i64, i: i64) -> Option<i64> {
        let mut t = None;
        self.each2(ARG, m, rule, &mut |id| {
            if t.is_none() && self.get(ARG, id, 2) == k && self.get(ARG, id, 3) == j && self.get(ARG, id, 4) == i {
                t = Some(self.get(ARG, id, 5));
            }
        });
        t
    }

    /// Step `(k, j)`'s arity: its arguments counted.
    fn arity(&self, m: i64, rule: i64, k: i64, j: i64) -> usize {
        let mut n = 0;
        self.each2(ARG, m, rule, &mut |id| n += usize::from(self.get(ARG, id, 2) == k && self.get(ARG, id, 3) == j));
        n
    }

    /// The step of rule `rule` whose key is the least past `after` (`None`: from the first), in key order.
    fn next_step(&self, m: i64, rule: i64, after: Option<(i64, i64)>) -> Option<RowId> {
        let mut best: Option<(i64, i64, RowId)> = None;
        self.each2(STEP, m, rule, &mut |id| {
            let key = (self.get(STEP, id, 2), self.get(STEP, id, 3));
            if after.is_some_and(|a| key <= a) {
                return;
            }
            if best.is_none_or(|b| key < (b.0, b.1)) {
                best = Some((key.0, key.1, id));
            }
        });
        best.map(|b| b.2)
    }

    fn key(&self, id: RowId) -> (i64, i64) {
        (self.get(STEP, id, 2), self.get(STEP, id, 3))
    }
}

/// The names' symbols, as `names` found them.
fn names_of(bytes: &[u8]) -> [i64; NAMES] {
    core::array::from_fn(|k| i64::from(word::<u32>(bytes, CH_NAMES_AT + 4 * k)))
}

/// The function a call of the symbol `rel` with `nargs` arguments is, and whether its first two arguments swap: the
/// first of the chain block's function names that matches (`functions::by_name`'s, by symbol).
pub fn fn_of(ch: &[u8], rel: i64, nargs: usize) -> Option<(crate::functions::F, bool)> {
    (0..crate::functions::NAMES).find_map(|k| {
        let (sym, w) = (word::<u32>(ch, CH_FNS_AT + CH_FN_BYTES * k), word::<u32>(ch, CH_FNS_AT + CH_FN_BYTES * k + 4));
        let (arity, f, swap) = crate::functions::of_word(w)?;
        (sym != 0 && i64::from(sym) == rel && arity as usize == nargs).then_some((f, swap))
    })
}

/// Whether step kind `kind` reads no relation: a comparison or a function's call.
fn reads_none(names: &[i64; NAMES], kind: i64) -> bool {
    kind == names[N_CMP] || kind == names[N_FN]
}

/// A function's argument `i` among a call's: the first two swapped for a function whose call swaps them (`@like`).
fn perm(i: usize, swap: bool) -> usize {
    if swap && i < 2 { 1 - i } else { i }
}

/// A function's step: its function, whether its call swaps its first two arguments, and the pattern it runs by
/// (`functions::pattern`), its call `rel` of `arity` entries (its arguments, its result last) read by `term` and a
/// variable's binding by `bound`. `None`: no function, or not yet bound enough.
fn fn_step(ch: &[u8], rel: i64, arity: usize, term: impl Fn(usize) -> (u32, i64), bound: impl Fn(i64) -> bool) -> Option<(crate::functions::F, bool, crate::functions::Pattern)> {
    let nargs = arity.checked_sub(1)?;
    let (f, swap) = fn_of(ch, rel, nargs)?;
    let (mut mask, mut wild) = (0u8, false);
    for i in 0..nargs {
        match term(i) {
            (TAG_SYM | TAG_NUM, _) => mask |= 1 << perm(i, swap),
            (TAG_BIND, v) if bound(v) => mask |= 1 << perm(i, swap),
            (TAG_BIND, _) => {}
            (TAG_WILD, _) => wild = true,
            _ => return None,
        }
    }
    let result = match term(nargs) {
        (TAG_SYM | TAG_NUM, _) => true,
        (TAG_BIND, v) => bound(v),
        _ => false,
    };
    Some((f, swap, crate::functions::pattern(f, mask, wild, result)?))
}

/// Which view a step of relation `rel` and `arity` columns reads (`None`: a trace).
fn view_of(names: &[i64; NAMES], rel: i64, arity: usize) -> Option<u32> {
    (0..VIEWS).find(|&v| names[v] != 0 && names[v] == rel && VIEW_ARITY[v] == arity).map(|v| v as u32)
}

/// A rule's sizes, as `count` finds them.
#[derive(Clone, Copy, Default)]
struct Measure {
    words: u32,
    chains: u32,
    steps: u32,
    traces: u32,
    why: u32,
}

/// Rule item `item` (a `k_rule` row): its module, rule and head, if live.
fn rule_of(k: &Kf<'_>, item: usize) -> Option<(i64, i64, i64)> {
    let v = k.v[RULE].as_ref()?;
    let id = RowId::new(item as u32);
    (id < Read::end(v) && Read::live(v, id)).then(|| (k.get(RULE, id, 0), k.get(RULE, id, 1), k.get(RULE, id, 2)))
}

/// Whether relation `rel` is a rule's head (a relation the program derives): the program's rules read, its size.
fn derived(k: &Kf<'_>, rel: i64) -> bool {
    let n = k.v[RULE].as_ref().map_or(0, |v| Read::end(v).get() as usize);
    (0..n).any(|j| rule_of(k, j).is_some_and(|r| r.2 == rel))
}

/// Whether rule `(m, rule)` runs in the single-file wave: a step, and every step that reads a relation reads a view
/// whose document is one variable.
fn single_file(k: &Kf<'_>, names: &[i64; NAMES], m: i64, rule: i64) -> bool {
    let (mut any, mut doc, mut at) = (false, None, None);
    while let Some(id) = k.next_step(m, rule, at) {
        at = Some(k.key(id));
        // An aggregate's step reads its `G`, no view: a rule is single-file by its other steps (R14 refuses it there).
        if reads_none(names, k.get(STEP, id, 4)) || is_agg(k, names, id) {
            continue;
        }
        let (sk, sj) = k.key(id);
        if view_of(names, k.get(STEP, id, 5), k.arity(m, rule, sk, sj)).is_none() {
            return false;
        }
        let d = match k.arg(m, rule, sk, sj, 0).map(|t| k.term(m, t)) {
            Some((TAG_BIND, name)) => name,
            _ => return false,
        };
        if doc.is_some_and(|x| x != d) {
            return false;
        }
        (any, doc) = (true, Some(d));
    }
    any
}

/// Whether step `id` is an aggregate's (R14): its step `(k, -1)`, named by its operator.
fn is_agg(k: &Kf<'_>, names: &[i64; NAMES], id: RowId) -> bool {
    k.get(STEP, id, 4) == names[N_AGG]
}

/// Step `id`'s entry `i` as a term (`step_arg`'s; `(0, 0)`: none).
fn step_term(k: &Kf<'_>, names: &[i64; NAMES], m: i64, rule: i64, id: RowId, i: usize) -> (u32, i64) {
    k.step_arg(names, m, rule, id, i).map_or((0, 0), |t| k.term(m, t))
}

/// Whether step `id` binds variable `v` where it runs (R14's analysis): a positive atom among its columns, or a call
/// whose result it is.
fn binds_var(k: &Kf<'_>, names: &[i64; NAMES], m: i64, rule: i64, id: RowId, v: i64) -> bool {
    let (sk, sj) = k.key(id);
    let kind = k.get(STEP, id, 4);
    if kind == names[N_FN] {
        return k.arg_at(m, rule, sk, sj, -1).is_some_and(|t| k.term(m, t) == (TAG_BIND, v));
    }
    kind == names[N_ATOM] && (0..k.arity(m, rule, sk, sj)).any(|i| step_term(k, names, m, rule, id, i) == (TAG_BIND, v))
}

/// Whether step `id` reads variable `v` among its columns.
fn has_var(k: &Kf<'_>, names: &[i64; NAMES], m: i64, rule: i64, id: RowId, v: i64) -> bool {
    let (sk, sj) = k.key(id);
    (0..k.arity(m, rule, sk, sj)).any(|i| step_term(k, names, m, rule, id, i) == (TAG_BIND, v))
}

/// An aggregate's record's word, and its shared variable `i`.
fn ar(ch: &[u8], r: usize, at: usize) -> u32 {
    word::<u32>(ch, r + at)
}
fn ar_x(ch: &[u8], r: usize, i: usize) -> i64 {
    word::<i64>(ch, r + AR_X + 8 * i)
}
fn ar_steps(ch: &[u8], r: usize) -> u64 {
    word::<u64>(ch, r + AR_STEPS)
}

/// The aggregate whose step is keyed `(k, -1)` among the `n` records from byte `r0`: its record's byte.
fn record_of(ch: &[u8], r0: usize, n: usize, k: i64) -> Option<usize> {
    (0..n).map(|a| r0 + AGG_BYTES * a).find(|&r| i64::from(ar(ch, r, AR_K) as i32) == k)
}

/// Rule item `item`'s aggregates' records: the first's byte, and how many.
fn records(ch: &[u8], item: usize) -> (usize, usize) {
    let at = CH_ITEMS_AT + ITEM_BYTES * item;
    (word::<u32>(ch, CH_ADESC_AT) as usize + AGG_BYTES * word::<u32>(ch, at + ITEM_RECORD) as usize, word::<u32>(ch, at + ITEM_AGGS) as usize)
}

/// Rule `(m, rule)`'s aggregates analysed (R14, S3), their records written from byte `r0` of `ch` (`n` of them, as
/// `count` found). Each one's key, operator and place; its shared variables `X`, the body's variables its rule reads
/// outside it (in its head, or in a step neither its body's nor its own), in the order its body first reads them;
/// those its body only tests (no atom of its body binds them, nor a call's result); and, where there are some, its
/// context: the steps `(k, -1)` of its rule that are no aggregate's and read no aggregate's result, reached from those
/// variables through shared variables, and which of `X` they bind. Its chains: a context's cold chain and a term a
/// step that reads a relation; a body's the same, its context's literal `C` among them. Why it is refused (0: not).
/// The work is the rule's size: its steps, each against its steps' columns a few times over (no data's).
#[allow(clippy::too_many_lines)]
#[allow(clippy::too_many_arguments)]
fn analyse(k: &Kf<'_>, names: &[i64; NAMES], ch: &mut [u8], r0: usize, n: usize, m: i64, rule: i64, single: bool) -> u32 {
    if n > MAX_AGGS {
        return WHY_TOO_LONG;
    }
    let (keys, len) = key_steps(k, m, rule);
    if len > MAX_STEPS {
        return WHY_TOO_LONG;
    }
    let keys = &keys[..len];
    // The aggregates, in key order: each one's key, operator and place. A context is a set of keys `k` (a bit each).
    let mut a = 0usize;
    for &id in keys {
        let (sk, sj) = k.key(id);
        if !(0..MAX_STEPS as i64).contains(&sk) || sj >= MAX_STEPS as i64 {
            return WHY_TOO_LONG;
        }
        if !is_agg(k, names, id) {
            continue;
        }
        let Some(op) = (0..AGG_OPS.len()).find(|&o| names[N_COUNT + o] != 0 && names[N_COUNT + o] == k.get(STEP, id, 5)) else { return WHY_AGG_FORM };
        let r = r0 + AGG_BYTES * a;
        for (at, v) in [(AR_K, sk as u32), (AR_OP, op as u32 + 1), (AR_A, a as u32), (AR_NX, 0), (AR_CMASK, 0), (AR_TMASK, 0), (AR_CCHAINS, 0), (AR_BCHAINS, 0), (AR_CAP0, AGG_CAP0), (AR_RANK, 0), (AR_FORM, 0)] {
            set_word::<u32>(ch, r + at, v);
        }
        set_word::<u64>(ch, r + AR_STEPS, 0);
        a += 1;
    }
    // The aggregates' results: a step that reads one is none's context.
    let result = |v: i64| keys.iter().any(|&id| is_agg(k, names, id) && k.arg_at(m, rule, k.key(id).0, -1, -1).is_some_and(|t| k.term(m, t) == (TAG_BIND, v)));
    let mut eligible = 0u64;
    for &id in keys {
        let (sk, sj) = k.key(id);
        if sj < 0 && !is_agg(k, names, id) && !(0..k.arity(m, rule, sk, sj)).any(|i| matches!(step_term(k, names, m, rule, id, i), (TAG_BIND, v) if result(v))) {
            eligible |= 1 << sk;
        }
    }
    for a in 0..n {
        let r = r0 + AGG_BYTES * a;
        let ka = i64::from(ar(ch, r, AR_K) as i32);
        let body = |id: RowId| k.key(id).0 == ka && k.key(id).1 >= 0;
        // Shared: read outside the body and the aggregate's own step (the head's, every other step's columns).
        let shared = |v: i64| {
            let mut found = false;
            k.each2(ARG, m, rule, &mut |id| {
                found |= k.get(ARG, id, 2) != ka && k.term(m, k.get(ARG, id, 5)) == (TAG_BIND, v);
            });
            found
        };
        let mut nx = 0usize;
        for &id in keys.iter().filter(|&&id| body(id)) {
            let (sk, sj) = k.key(id);
            for i in 0..k.arity(m, rule, sk, sj) {
                let (tag, v) = step_term(k, names, m, rule, id, i);
                if tag != TAG_BIND || (0..nx).any(|x| ar_x(ch, r, x) == v) || !shared(v) {
                    continue;
                }
                if nx + 1 >= MAX_ARITY {
                    return WHY_TOO_WIDE;
                }
                set_word::<i64>(ch, r + AR_X + 8 * nx, v);
                nx += 1;
            }
        }
        let mut tmask = 0u32;
        for x in 0..nx {
            if !keys.iter().any(|&id| body(id) && binds_var(k, names, m, rule, id, ar_x(ch, r, x))) {
                tmask |= 1 << x;
            }
        }
        let (mut steps, mut cmask, mut cchains) = (0u64, 0u32, 0u32);
        if tmask != 0 {
            // The context: the eligible steps that read a tested variable, then those that share a variable with one
            // reached, a step at a time (each step's columns against the rest's, once it is reached).
            for &id in keys {
                let sk = k.key(id).0;
                if eligible >> sk & 1 != 0 && (0..nx).any(|x| tmask >> x & 1 != 0 && has_var(k, names, m, rule, id, ar_x(ch, r, x))) {
                    steps |= 1 << sk;
                }
            }
            let mut done = 0u64;
            while steps & !done != 0 {
                let q = (steps & !done).trailing_zeros() as i64;
                done |= 1 << q;
                let Some(&qid) = keys.iter().find(|&&id| k.key(id) == (q, -1)) else { continue };
                let (qk, qj) = k.key(qid);
                for i in 0..k.arity(m, rule, qk, qj) {
                    if let (TAG_BIND, v) = step_term(k, names, m, rule, qid, i) {
                        for &id in keys {
                            let sk = k.key(id).0;
                            if eligible >> sk & 1 != 0 && steps >> sk & 1 == 0 && has_var(k, names, m, rule, id, v) {
                                steps |= 1 << sk;
                            }
                        }
                    }
                }
            }
            for x in 0..nx {
                if keys.iter().any(|&id| steps >> k.key(id).0 & 1 != 0 && k.key(id).1 < 0 && binds_var(k, names, m, rule, id, ar_x(ch, r, x))) {
                    cmask |= 1 << x;
                }
            }
            if tmask & !cmask != 0 {
                return WHY_AGG_UNBOUND;
            }
            cchains = if single { 1 } else { 1 + keys.iter().filter(|&&id| steps >> k.key(id).0 & 1 != 0 && k.key(id).1 < 0 && !reads_none(names, k.get(STEP, id, 4))).count() as u32 };
        }
        // A body's chains: its cold chain and a term a step that reads a relation; a `min` or `max`'s, its seeded chain
        // too (S4c: its rederive); a rank's, its rank chain and its count chain last (S5).
        let seeded = u32::from(matches!(ar(ch, r, AR_OP), AGG_MIN | AGG_MAX));
        let rank = rank_of(k, names, ch, r, keys, (m, rule), nx, tmask, cmask);
        let ranks = if rank != 0 { 2 } else { 0 };
        let bchains = ranks + if single { 1 } else { 1 + u32::from(tmask != 0) + keys.iter().filter(|&&id| body(id) && !reads_none(names, k.get(STEP, id, 4))).count() as u32 + seeded };
        for (at, v) in [(AR_NX, nx as u32), (AR_CMASK, cmask), (AR_TMASK, tmask), (AR_CCHAINS, cchains), (AR_BCHAINS, bchains), (AR_RANK, rank), (AR_FORM, if rank != 0 { FORM_RANK } else { 0 })] {
            set_word::<u32>(ch, r + at, v);
        }
        set_word::<u64>(ch, r + AR_STEPS, steps);
    }
    0
}

/// The rank word (`AR_RANK`, S5) of the aggregate whose record is at byte `r` (its shared variables `nx`, those its body
/// only tests `tmask`, those its context binds `cmask`), its key `i`'s name in `AR_X`'s slot past them: 0 where it is no
/// rank (a `count` whose one tested variable `j` its context binds with every other shared one, which its body reads in
/// one comparison `i op j` alone, `op` an order's and `i` a variable an atom or call of its body binds, not shared; its
/// `K` at most `MAX_ARITY` wide: `X'`, `i`, each other variable its body binds and each `_` of an atom of its body). The
/// work is the body's size: its steps' columns against its steps' columns.
#[allow(clippy::too_many_arguments)]
fn rank_of(k: &Kf<'_>, names: &[i64; NAMES], ch: &mut [u8], r: usize, keys: &[RowId], (m, rule): (i64, i64), nx: usize, tmask: u32, cmask: u32) -> u32 {
    let ka = i64::from(ar(ch, r, AR_K) as i32);
    let body = |id: RowId| k.key(id).0 == ka && k.key(id).1 >= 0;
    if ar(ch, r, AR_OP) != AGG_COUNT || tmask.count_ones() != 1 || cmask != (1u32 << nx) - 1 || nx + 1 >= MAX_ARITY {
        return 0;
    }
    let jx = tmask.trailing_zeros() as usize;
    let jv = ar_x(ch, r, jx);
    let shared = |v: i64| (0..nx).any(|x| ar_x(ch, r, x) == v);
    // The one step of the body that reads `j`: a comparison of an order, its other entry a variable `i`.
    let mut readers = keys.iter().copied().filter(|&id| body(id) && has_var(k, names, m, rule, id, jv));
    let (Some(cmp), None) = (readers.next(), readers.next()) else { return 0 };
    let (sk, sj) = k.key(cmp);
    if k.get(STEP, cmp, 4) != names[N_CMP] || k.arity(m, rule, sk, sj) != 2 || sj >= MAX_STEPS as i64 {
        return 0;
    }
    let rel = k.get(STEP, cmp, 5);
    let Some(code) = (0..6).find(|&q| names[7 + q] != 0 && names[7 + q] == rel).map(|q| q as u32).filter(|&c| ranges(c)) else { return 0 };
    let (a, b) = (step_term(k, names, m, rule, cmp, 0), step_term(k, names, m, rule, cmp, 1));
    let (first, iv) = match (a, b) {
        ((TAG_BIND, x), (TAG_BIND, y)) if y == jv && x != jv => (true, x),
        ((TAG_BIND, x), (TAG_BIND, y)) if x == jv && y != jv => (false, y),
        _ => return 0,
    };
    if shared(iv) || !keys.iter().any(|&id| body(id) && id != cmp && binds_var(k, names, m, rule, id, iv)) {
        return 0;
    }
    // `K`'s widest: `X'` and `i`, then each other variable a step of the body binds (once), and each `_` of its atoms.
    let mut width = nx;
    let seen = |id: RowId, i: usize, v: i64| {
        // Whether a step before `id` in key order binds `v`, or a column of its before `i` reads it.
        keys.iter().take_while(|&&q| q != id).any(|&q| body(q) && q != cmp && binds_var(k, names, m, rule, q, v)) || (0..i).any(|c| step_term(k, names, m, rule, id, c) == (TAG_BIND, v))
    };
    for &id in keys.iter().filter(|&&id| body(id) && id != cmp) {
        let (qk, qj) = k.key(id);
        let kind = k.get(STEP, id, 4);
        for i in 0..k.arity(m, rule, qk, qj) {
            match step_term(k, names, m, rule, id, i) {
                (TAG_BIND, v) if v != iv && !shared(v) && binds_var(k, names, m, rule, id, v) && !seen(id, i, v) => width += 1,
                (TAG_WILD, _) if kind == names[N_ATOM] => width += 1,
                _ => {}
            }
        }
    }
    if width > MAX_ARITY {
        return 0;
    }
    set_word::<i64>(ch, r + AR_X + 8 * nx, iv);
    code | if first { RK_FIRST } else { 0 } | (sj as u32) << RK_STEP_SHIFT | (jx as u32) << RK_J_SHIFT | (width as u32) << RK_ARITY_SHIFT
}

/// A rule item's parts (R14, S3), each lowered into chains of its own: the rule (every step but its aggregates'
/// bodies', an aggregate's step read as an atom of its `G`), an aggregate's context (its record's steps) and an
/// aggregate's body (its steps `(k, 0..)`, its context's literal `C` first where it has one). A run's selection of the
/// ranks' count chains (S5: `PART_RANK`, a pass of its own once their `K` are folded) is a part of a body's.
pub const PART_RULE: u32 = 0;
pub const PART_CONTEXT: u32 = 1;
pub const PART_BODY: u32 = 2;
pub const PART_RANK: u32 = 3;

/// Whether step `id` is in part `part` (its aggregate's record at byte `r`, the rule's none).
fn in_part(k: &Kf<'_>, ch: &[u8], part: u32, r: usize, id: RowId) -> bool {
    let (sk, sj) = k.key(id);
    match part {
        PART_RULE => sj < 0,
        PART_CONTEXT => sj < 0 && (0..MAX_STEPS as i64).contains(&sk) && ar_steps(ch, r) >> sk & 1 != 0,
        _ => sj >= 0 && sk == i64::from(ar(ch, r, AR_K) as i32),
    }
}

/// Part `part`'s sizes (its aggregate's record at byte `r`): its steps, their columns, its trace steps and the steps that
/// read a relation (a term each). An aggregate's step is an atom of `G` (its shared variables and its result); a
/// body's context literal an atom of `C`.
#[allow(clippy::too_many_arguments)]
fn part_sizes(k: &Kf<'_>, names: &[i64; NAMES], ch: &[u8], m: i64, rule: i64, part: u32, r: usize, (r0, n): (usize, usize)) -> (usize, usize, u32, u32) {
    let (mut steps, mut cols, mut traces, mut terms) = (0usize, 0usize, 0u32, 0u32);
    let mut at = None;
    while let Some(id) = k.next_step(m, rule, at) {
        at = Some(k.key(id));
        if !in_part(k, ch, part, r, id) {
            continue;
        }
        let (sk, sj) = k.key(id);
        let (kind, arity) = (k.get(STEP, id, 4), k.arity(m, rule, sk, sj));
        steps += 1;
        if kind == names[N_AGG] {
            cols += record_of(ch, r0, n, sk).map_or(0, |g| ar(ch, g, AR_NX) as usize) + 1;
            (traces, terms) = (traces + 1, terms + 1);
        } else if kind == names[N_FN] {
            cols += fn_of(ch, k.get(STEP, id, 5), arity.saturating_sub(1)).map_or(arity, |(f, _)| crate::functions::entries(f).max(arity));
        } else {
            cols += arity;
            if kind != names[N_CMP] {
                terms += 1;
                traces += u32::from(view_of(names, k.get(STEP, id, 5), arity).is_none());
            }
        }
    }
    if part == PART_BODY && ar(ch, r, AR_TMASK) != 0 {
        steps += 1;
        cols += ar(ch, r, AR_CMASK).count_ones() as usize;
        (traces, terms) = (traces + 1, terms + 1);
    }
    (steps, cols, traces, terms)
}

/// A part's step: a K-form step, or a body's context literal (`C`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sx {
    K(RowId),
    C,
}

/// Chain `c` of a rule item as its part reads it (R14, S3; every rule's chains, a rule's alone where it has no
/// aggregate): its steps in key order, each one's kind, relation, columns and key, and its head. The records it reads
/// are read where they lie (`ch`, the chain block).
struct Rv<'k, 't> {
    k: &'k Kf<'t>,
    names: &'k [i64; NAMES],
    m: i64,
    rule: i64,
    item: usize,
    /// The rule's head.
    head: i64,
    part: u32,
    /// The part's aggregate's record (its byte; the rule's: 0), and the rule's records (the first's byte, how many).
    r: usize,
    recs: (usize, usize),
    /// The chain's place among its part's: 0 its cold chain, then a term each (the rule's: then its recheck chain).
    c: u32,
    /// A body's chain's form (S5): its own (`FORM_PLAIN`), a rank's rank chain (`FORM_K`) or its count chain
    /// (`FORM_COUNT`), the body's last two.
    form: u32,
    keys: [Sx; MAX_STEPS],
    n: usize,
}

const FORM_PLAIN: u32 = 0;
const FORM_K: u32 = 1;
const FORM_COUNT: u32 = 2;

impl<'k, 't> Rv<'k, 't> {
    /// Chain `c` of rule item `item`: its part, found from the chains each part has (the rule's first, then each
    /// aggregate's context's and body's, in its records' order).
    fn of(k: &'k Kf<'t>, names: &'k [i64; NAMES], ch: &[u8], item: usize, c: u32) -> Option<Self> {
        let (m, rule, head) = rule_of(k, item)?;
        let recs = records(ch, item);
        let total = word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * item + 4);
        let parts: u32 = (0..recs.1).map(|a| ar(ch, recs.0 + AGG_BYTES * a, AR_CCHAINS) + ar(ch, recs.0 + AGG_BYTES * a, AR_BCHAINS)).sum();
        let (mut part, mut r, mut c) = (PART_RULE, 0usize, c);
        if c >= total - parts {
            c -= total - parts;
            for a in 0..recs.1 {
                let g = recs.0 + AGG_BYTES * a;
                let (cc, bc) = (ar(ch, g, AR_CCHAINS), ar(ch, g, AR_BCHAINS));
                if c < cc {
                    (part, r) = (PART_CONTEXT, g);
                    break;
                }
                if c < cc + bc {
                    (part, r, c) = (PART_BODY, g, c - cc);
                    break;
                }
                c -= cc + bc;
            }
        }
        // A rank's last two chains (S5): its rank chain (no context literal, no comparison), its count chain (the
        // context literal alone; its count step `lower`'s).
        let rank = if part == PART_BODY { ar(ch, r, AR_RANK) } else { 0 };
        let bc = if part == PART_BODY { ar(ch, r, AR_BCHAINS) } else { 0 };
        let form = match rank & RK_CODE_MASK != 0 {
            true if c + 2 == bc => FORM_K,
            true if c + 1 == bc => FORM_COUNT,
            _ => FORM_PLAIN,
        };
        let mut rv = Rv { k, names, m, rule, item, head, part, r, recs, c, form, keys: [Sx::C; MAX_STEPS], n: 0 };
        if part == PART_BODY && ar(ch, r, AR_TMASK) != 0 && form != FORM_K {
            rv.n = 1;
        }
        if form == FORM_COUNT {
            return Some(rv);
        }
        let ka = i64::from(ar(ch, r, AR_K) as i32);
        let cmp = (ka, i64::from((rank & RK_STEP_MASK) >> RK_STEP_SHIFT));
        let mut at = None;
        while let Some(id) = k.next_step(m, rule, at) {
            at = Some(k.key(id));
            if in_part(k, ch, part, r, id) && rv.n < MAX_STEPS && !(form == FORM_K && k.key(id) == cmp) {
                rv.keys[rv.n] = Sx::K(id);
                rv.n += 1;
            }
        }
        Some(rv)
    }

    /// Step `x`'s aggregate, where it is an aggregate's step (the rule's part): its record's byte.
    fn agg(&self, ch: &[u8], x: usize) -> Option<usize> {
        match self.keys[x] {
            Sx::K(id) if is_agg(self.k, self.names, id) => record_of(ch, self.recs.0, self.recs.1, self.k.key(id).0),
            _ => None,
        }
    }

    /// Step `x`'s kind: an aggregate's step and a context literal are atoms.
    fn kind(&self, x: usize) -> i64 {
        match self.keys[x] {
            Sx::K(id) if !is_agg(self.k, self.names, id) => self.k.get(STEP, id, 4),
            _ => self.names[N_ATOM],
        }
    }

    fn rel(&self, ch: &[u8], x: usize) -> i64 {
        match (self.keys[x], self.agg(ch, x)) {
            (Sx::C, _) => i64::from(agg_rel(self.item, ar(ch, self.r, AR_A) as usize, AGG_C)),
            (_, Some(g)) => i64::from(agg_rel(self.item, ar(ch, g, AR_A) as usize, AGG_G)),
            (Sx::K(id), None) => self.k.get(STEP, id, 5),
        }
    }

    fn key(&self, ch: &[u8], x: usize) -> (i64, i64) {
        match self.keys[x] {
            Sx::C => (i64::from(ar(ch, self.r, AR_K) as i32), -2),
            Sx::K(id) => self.k.key(id),
        }
    }

    fn arity(&self, ch: &[u8], x: usize) -> usize {
        match (self.keys[x], self.agg(ch, x)) {
            (Sx::C, _) => ar(ch, self.r, AR_CMASK).count_ones() as usize,
            (_, Some(g)) => ar(ch, g, AR_NX) as usize + 1,
            (Sx::K(id), None) => {
                let (sk, sj) = self.k.key(id);
                self.k.arity(self.m, self.rule, sk, sj)
            }
        }
    }

    /// Step `x`'s column `i`: its tag and value (`(0, 0)`: none). An aggregate's step's: its shared variables, then its
    /// result; a context literal's: the shared variables its context binds.
    fn term(&self, ch: &[u8], x: usize, i: usize) -> (u32, i64) {
        match (self.keys[x], self.agg(ch, x)) {
            (Sx::C, _) => (TAG_BIND, ctx_var(ch, self.r, i)),
            (Sx::K(_), Some(g)) if i < ar(ch, g, AR_NX) as usize => (TAG_BIND, ar_x(ch, g, i)),
            (Sx::K(_), Some(g)) => self.k.arg_at(self.m, self.rule, i64::from(ar(ch, g, AR_K) as i32), -1, -1).map_or((0, 0), |t| self.k.term(self.m, t)),
            (Sx::K(id), None) => step_term(self.k, self.names, self.m, self.rule, id, i),
        }
    }

    /// Whether step `x` is an aggregate's step whose operator reads an empty group as one row of 0 (`count`, `sum`).
    fn empty(&self, ch: &[u8], x: usize) -> bool {
        self.agg(ch, x).is_some_and(|g| matches!(ar(ch, g, AR_OP), AGG_COUNT | AGG_SUM))
    }

    /// Whether step `x` waits (R14): an aggregate's step that reads an empty group as 0 waits for its shared variables
    /// while another step left (not in `placed`) binds one it lacks (`bound`), so that it probes `G` by all of them.
    fn waits(&self, ch: &[u8], x: usize, placed: u64, bound: impl Fn(i64) -> bool) -> bool {
        let Some(g) = self.agg(ch, x).filter(|_| self.empty(ch, x)) else { return false };
        (0..ar(ch, g, AR_NX) as usize).map(|i| ar_x(ch, g, i)).filter(|&v| !bound(v)).any(|v| (0..self.n).any(|y| y != x && placed >> y & 1 == 0 && self.binds(ch, y, v)))
    }

    /// Whether step `x` binds variable `v` where it runs: an atom (an aggregate's step, a context literal) among its
    /// columns, or a call whose result it is.
    fn binds(&self, ch: &[u8], x: usize, v: i64) -> bool {
        match self.keys[x] {
            Sx::K(id) if self.agg(ch, x).is_none() => binds_var(self.k, self.names, self.m, self.rule, id, v),
            _ => (0..self.arity(ch, x)).any(|i| self.term(ch, x, i) == (TAG_BIND, v)),
        }
    }

    /// Whether step `x`'s shared variables are bound (`bound`): an aggregate's step is then placed as a test is (its
    /// `G` keyed by them: a row at most).
    fn keyed(&self, ch: &[u8], x: usize, bound: impl Fn(i64) -> bool) -> Option<bool> {
        let g = self.agg(ch, x)?;
        Some((0..ar(ch, g, AR_NX) as usize).all(|i| bound(ar_x(ch, g, i))))
    }

    /// The part's head: its relation (the rule's head; `C`; a body's `G`, or `M` for `min` and `max`), its arity, its
    /// column `i` (a body's: its shared variables, then 1 for `count`, the value for the rest), and its `where` word's
    /// aggregate (a body's operator: `HEAD_AGG_SHIFT`).
    /// A rank chain's head is `K` (its columns `lower`'s, `K`'s widest its room here); a count chain's `G`, a set head.
    fn head_rel(&self, ch: &[u8]) -> i64 {
        let a = ar(ch, self.r, AR_A) as usize;
        match self.part {
            PART_RULE => self.head,
            PART_CONTEXT => i64::from(agg_rel(self.item, a, AGG_C)),
            _ if self.form == FORM_K => i64::from(agg_rel(self.item, a, AGG_K)),
            _ => i64::from(agg_rel(self.item, a, if matches!(ar(ch, self.r, AR_OP), AGG_MIN | AGG_MAX) { AGG_M } else { AGG_G })),
        }
    }

    fn head_arity(&self, ch: &[u8]) -> usize {
        match self.part {
            PART_RULE => self.k.arity(self.m, self.rule, -1, -1),
            PART_CONTEXT => ar(ch, self.r, AR_CMASK).count_ones() as usize,
            _ if self.form == FORM_K => ((ar(ch, self.r, AR_RANK) & RK_ARITY_MASK) >> RK_ARITY_SHIFT) as usize,
            _ => ar(ch, self.r, AR_NX) as usize + 1,
        }
    }

    fn head_term(&self, ch: &[u8], i: usize) -> (u32, i64) {
        let nx = ar(ch, self.r, AR_NX) as usize;
        match self.part {
            PART_RULE => self.k.arg(self.m, self.rule, -1, -1, i).map_or((0, 0), |t| self.k.term(self.m, t)),
            PART_CONTEXT => (TAG_BIND, ctx_var(ch, self.r, i)),
            _ if i < nx => (TAG_BIND, ar_x(ch, self.r, i)),
            _ if ar(ch, self.r, AR_OP) == AGG_COUNT => (TAG_NUM, 1),
            _ => self.k.arg_at(self.m, self.rule, i64::from(ar(ch, self.r, AR_K) as i32), -1, 0).map_or((0, 0), |t| self.k.term(self.m, t)),
        }
    }

    fn head_agg(&self, ch: &[u8]) -> u32 {
        if self.part == PART_BODY && self.form == FORM_PLAIN { ar(ch, self.r, AR_OP) << HEAD_AGG_SHIFT } else { 0 }
    }
}

/// The `i`-th shared variable of the aggregate at byte `r` that its context binds (`C`'s column `i`).
fn ctx_var(ch: &[u8], r: usize, i: usize) -> i64 {
    let mut cm = ar(ch, r, AR_CMASK);
    for _ in 0..i {
        cm &= cm - 1;
    }
    ar_x(ch, r, cm.trailing_zeros() as usize)
}

/// Rule item `item`'s sizes, and why it is refused where its sizes say so (a call of no function the chain block `ch`
/// names among them: a function's step takes the room of the most entries its function or an inverse of it reads).
/// A rule with aggregates (R14) has them analysed first, into their records (`analyse`), and its chains are its own
/// part's, then each aggregate's context's and body's: each part's chains take the room of the widest.
fn measure(k: &Kf<'_>, names: &[i64; NAMES], ch: &mut [u8], item: usize) -> Measure {
    let Some((m, rule, _)) = rule_of(k, item) else { return Measure::default() };
    let single = single_file(k, names, m, rule);
    let (mut steps, mut why) = (0usize, 0u32);
    let mut at = None;
    while let Some(id) = k.next_step(m, rule, at) {
        at = Some(k.key(id));
        let (sk, sj) = k.key(id);
        let (kind, arity) = (k.get(STEP, id, 4), k.arity(m, rule, sk, sj));
        steps += 1;
        if arity > MAX_ARITY && why == 0 {
            why = WHY_TOO_WIDE;
        }
        if kind == names[N_FN] {
            if fn_of(ch, k.get(STEP, id, 5), arity.saturating_sub(1)).is_none() && why == 0 {
                why = WHY_FN_UNKNOWN;
            }
            continue;
        }
        if kind == names[N_CMP] || kind == names[N_AGG] {
            continue;
        }
        if let Some(v) = view_of(names, k.get(STEP, id, 5), arity)
            && !single
            && v != VIEW_DOC
            && why == 0
        {
            why = WHY_CROSS_VIEW;
        }
    }
    let head = k.arity(m, rule, -1, -1);
    let recs = records(ch, item);
    if steps > MAX_STEPS {
        why = WHY_TOO_LONG;
    } else if head > MAX_ARITY && why == 0 {
        why = WHY_TOO_WIDE;
    }
    if why == 0 && recs.1 > 0 {
        why = analyse(k, names, ch, recs.0, recs.1, m, rule, single);
    }
    if why != 0 {
        return Measure { why, ..Measure::default() };
    }
    let (s, cols, traces, terms) = part_sizes(k, names, ch, m, rule, PART_RULE, 0, recs);
    // A single-file rule: its one chain. A cross-file rule: the cold chain, a term each, and the recheck chain (its
    // given step and its end one step more: every chain of the rule takes its room). Then each aggregate's context's
    // chains and its body's (a single-file rule's: one each).
    let mut r = if single {
        Measure { words: chain_words(s, cols, head) as u32, chains: 1, steps: s as u32, traces, why: 0 }
    } else {
        Measure { words: chain_words(s + 1, cols, head) as u32, chains: 2 + terms, steps: s as u32 + 1, traces, why: 0 }
    };
    for a in 0..recs.1 {
        let g = recs.0 + AGG_BYTES * a;
        for (part, chains, head) in [(PART_CONTEXT, ar(ch, g, AR_CCHAINS), ar(ch, g, AR_CMASK).count_ones() as usize), (PART_BODY, ar(ch, g, AR_BCHAINS), ar(ch, g, AR_NX) as usize + 1)] {
            if chains == 0 {
                continue;
            }
            let (s, cols, traces, _) = part_sizes(k, names, ch, m, rule, part, g, recs);
            r.words = r.words.max(chain_words(s, cols, head) as u32);
            r.steps = r.steps.max(s as u32);
            // A `min` or `max` body's seeded chain: its given step more, of `G`'s columns (`X`, then its value).
            if part == PART_BODY && !single && matches!(ar(ch, g, AR_OP), AGG_MIN | AGG_MAX) {
                r.words = r.words.max(chain_words(s + 1, cols + ar(ch, g, AR_NX) as usize + 1, head) as u32);
                r.steps = r.steps.max(s as u32 + 1);
            }
            // A rank's (S5): its rank chain's head `K` at its widest; its count chain, `C`'s columns and the count's
            // (`X`'s each), its head `G`'s.
            let rank = ar(ch, g, AR_RANK);
            if part == PART_BODY && rank & RK_CODE_MASK != 0 {
                let (nx, kw) = (ar(ch, g, AR_NX) as usize, ((rank & RK_ARITY_MASK) >> RK_ARITY_SHIFT) as usize);
                r.words = r.words.max(chain_words(s, cols, kw) as u32).max(chain_words(2, 2 * nx, nx + 1) as u32);
                r.steps = r.steps.max(2);
            }
            r.traces = r.traces.max(traces);
            r.chains += chains;
        }
    }
    r
}

/// A chain being written at byte `o` of `b`: its words.
struct W<'b> {
    b: &'b mut [u8],
    o: usize,
}

impl W<'_> {
    fn get(&self, w: usize) -> u32 {
        word::<u32>(self.b, self.o + 4 * w)
    }
    fn set(&mut self, w: usize, v: u32) {
        set_word::<u32>(self.b, self.o + 4 * w, v);
    }
    fn set64(&mut self, w: usize, v: i64) {
        set_word::<u32>(self.b, self.o + 4 * w, v as u32);
        set_word::<u32>(self.b, self.o + 4 * w + 4, (v >> 32) as u32);
    }
    fn get64(&self, w: usize) -> i64 {
        i64::from(self.get(w)) | i64::from(self.get(w + 1)) << 32
    }

    /// The entry, among the chain's first `upto` words, that bound variable `name`: its word (`None`: none).
    fn bound(&self, upto: usize, name: i64) -> Option<usize> {
        let mut s = CHAIN_WORDS;
        while s < upto {
            let arity = self.get(s + 2) as usize;
            for c in 0..arity {
                let e = s + STEP_WORDS + COL_WORDS * c;
                if e >= upto {
                    return None;
                }
                if self.get(e) == TAG_BIND && self.get64(e + 2) == name {
                    return Some(e);
                }
            }
            s += STEP_WORDS + COL_WORDS * arity;
        }
        None
    }
}

/// Rule `rule`'s steps in key order, and how many.
fn key_steps(k: &Kf<'_>, m: i64, rule: i64) -> ([RowId; MAX_STEPS], usize) {
    let (mut out, mut n, mut at) = ([RowId::new(0); MAX_STEPS], 0, None);
    while let Some(id) = k.next_step(m, rule, at) {
        at = Some(k.key(id));
        if n < MAX_STEPS {
            out[n] = id;
        }
        n += 1;
    }
    (out, n)
}

/// Context literal sentinel stored in `ME_KEYS` (matches UKL's `CH_SX_C`).
const SX_C: u32 = 0xFFFF_FFFE;

/// A line's part's steps in key order into its memo entry `e` (`ME_KEYS`).
fn set_keys(memo: &mut [u8], e: usize, rv: &Rv<'_, '_>) {
    for q in 0..rv.n.min(MAX_STEPS) {
        let id = match rv.keys[q] {
            Sx::C => SX_C,
            Sx::K(id) => id.get(),
        };
        set_word::<u32>(memo, e + ME_KEYS + 4 * q, id);
    }
}

/// A line's part's steps' arguments into its memo entry `e` (`ME_AR`..`ME_VAL`): `Line::term`'s tag and value of each,
/// in key order then argument order (`ARG_NONE`: no argument), a step past `ARG_CELLS` cells marked `ARGS_NONE`; then
/// the part's head's.
fn set_args(ch: &[u8], rv: &Rv<'_, '_>, memo: &mut [u8], e: usize) {
    let mut at = 0;
    for y in 0..rv.n.min(MAX_STEPS) {
        let rel = rv.rel(ch, y);
        set_word::<i64>(memo, e + ME_KEYS + KEPT_KIND + 8 * y, rv.kind(y));
        set_word::<i64>(memo, e + ME_KEYS + KEPT_REL + 8 * y, rel);
        memo[e + ME_KEYS + KEPT_DER + y] = u8::from(derived(rv.k, rel));
        let ar = rv.arity(ch, y);
        if at + ar > ARG_CELLS {
            memo[e + ME_AR + y] = ARGS_NONE;
            continue;
        }
        memo[e + ME_AR + y] = ar as u8;
        memo[e + ME_AT + y] = at as u8;
        for i in 0..ar {
            let (tag, v) = rv.term(ch, y, i);
            memo[e + ME_TAG + at] = if tag == 0 { ARG_NONE } else { tag as u8 };
            set_word::<i64>(memo, e + ME_VAL + 8 * at, v);
            at += 1;
        }
    }
    let ha = rv.head_arity(ch);
    if ha > MAX_ARITY {
        memo[e + ME_KEYS + KEPT_HAR] = ARGS_NONE;
        return;
    }
    memo[e + ME_KEYS + KEPT_HAR] = ha as u8;
    for i in 0..ha {
        let (tag, v) = rv.head_term(ch, i);
        memo[e + ME_KEYS + KEPT_HTAG + i] = if tag == 0 { ARG_NONE } else { tag as u8 };
        set_word::<i64>(memo, e + ME_KEYS + KEPT_HVAL + 8 * i, v);
    }
}

/// Whether step `x` of part `rv` is a test where it would be written, at word `s` of the chain (its variables those
/// the entries before `s` bound): a comparison, a negation or an atom that binds no variable and adds no row (`lower`'s
/// filter, anti-join or semi-join: an atom with a `_` in a cross-file chain, or of a relation the program derives,
/// joins); an aggregate's step once its shared variables are (R14: its `G` probed by them, a row at most). A term that
/// is no test, or refused, is not one.
fn is_test(rv: &Rv<'_, '_>, w: &W<'_>, s: usize, x: usize, single: bool, recheck: bool, head: i64) -> bool {
    let ch = &w.b[..];
    if let Some(keyed) = rv.keyed(ch, x, |v| w.bound(s, v).is_some()) {
        return keyed;
    }
    let (kind, rel, arity) = (rv.kind(x), rv.rel(ch, x), rv.arity(ch, x));
    if kind == rv.names[N_FN] {
        // A function's call: placed as soon as its pattern's places are bound (it tests its result, or binds it).
        return fn_step(ch, rel, arity, |i| rv.term(ch, x, i), |v| w.bound(s, v).is_some()).is_some();
    }
    let (mut binds, mut wild) = (false, false);
    for i in 0..arity {
        let (tag, name) = rv.term(ch, x, i);
        if tag == 0 {
            return false;
        }
        binds |= tag == TAG_BIND && w.bound(s, name).is_none();
        wild |= tag == TAG_WILD;
    }
    if binds {
        false
    } else if kind == rv.names[N_CMP] {
        !wild
    } else {
        kind == rv.names[N_NOT] || !((wild && !single && !recheck) || (!single && (rel == head || derived(rv.k, rel))))
    }
}

/// A chain's order (the *Priced Chain Orders* page, §3): its steps' places in key order, the joins' in the order they
/// run. `lower` takes each next join as the first left in it; a place past the chain's steps is none of them.
pub type Order = [u8; MAX_STEPS];

/// Key order: each place its own.
pub const fn key_order() -> Order {
    let mut o = [0u8; MAX_STEPS];
    let mut x = 0;
    while x < MAX_STEPS {
        o[x] = x as u8;
        x += 1;
    }
    o
}

/// Chain `c` of rule item `item` written at byte `o` of `b` (its words `measure` counted), its part's (`Rv`): its
/// steps, the term's first when it is one (the part's chain `c > 0`: the `c`-th step in key order that reads a
/// relation), each test as soon as its variables are bound (`is_test`), each next join the first left in `ord`
/// (`None`: key order). An aggregate's step that reads an empty group as 0 waits for its shared variables while a step
/// left binds them (`Rv::waits`). A comparison or negation first left in key order and no test is taken there, as key
/// order takes it (its refusal). Why it is refused (0: not).
#[allow(clippy::too_many_lines)]
fn lower(k: &Kf<'_>, names: &[i64; NAMES], item: usize, c: u32, b: &mut [u8], o: usize, ord: Option<&Order>) -> u32 {
    let Some(rv) = Rv::of(k, names, b, item, c) else { return 0 };
    let (m, rule, n) = (rv.m, rv.rule, rv.n);
    let single = single_file(k, names, m, rule);
    let (head, head_arity, head_agg) = (rv.head_rel(b), rv.head_arity(b), rv.head_agg(b));
    // A single-file chain's document variable (R14, S4d): the one a view's first column of its part binds (a rank's
    // count chain's too, which reads no view, S5). A step on a relation (a context's `C`, an aggregate's `G`, a rank's
    // `K`) reads it as the seed's document, a known column.
    let docvar = if single {
        let mut at = None;
        let mut found = None;
        while let Some(id) = k.next_step(m, rule, at) {
            at = Some(k.key(id));
            let (sk, sj) = k.key(id);
            let kind = k.get(STEP, id, 4);
            if found.is_some() || !in_part(k, b, rv.part, rv.r, id) || kind == names[N_CMP] || kind == names[N_FN] || is_agg(k, names, id) || view_of(names, k.get(STEP, id, 5), k.arity(m, rule, sk, sj)).is_none() {
                continue;
            }
            if let (TAG_BIND, name) = step_term(k, names, m, rule, id, 0) {
                found = Some(name);
            }
        }
        found
    } else {
        None
    };
    let mut w = W { b, o };
    // The term's step, and its place in key order.
    let (mut term, mut term_at, mut reads) = (None, NONE32, 0u32);
    for x in 0..n {
        if !reads_none(names, rv.kind(x)) {
            reads += 1;
            if rv.c > 0 && reads == rv.c && rv.form == FORM_PLAIN {
                (term, term_at) = (Some(x), x as u32);
            }
        }
    }
    // A cross-file rule's last chain rechecks its head's candidates: the head given, then the body over the after side.
    let recheck = rv.part == PART_RULE && !single && rv.c == reads + 1;
    // A `min` or `max` body's last chain is its seeded chain (S4c): its group's key given, a rederive candidate's row
    // of `G` before, then the body over the after side, its head the body's.
    let minmax = rv.part == PART_BODY && matches!(ar(&w.b[..], rv.r, AR_OP), AGG_MIN | AGG_MAX);
    let rederive = minmax && !single && rv.c == reads + 1;
    let given = recheck || rederive;
    let wave = match rv.part {
        PART_BODY if rv.form == FORM_K => if single { WAVE_SINGLE_RANK_BODY } else { WAVE_RANK_BODY },
        PART_BODY if rv.form == FORM_COUNT => if single { WAVE_SINGLE_RANK } else { WAVE_RANK },
        PART_BODY if rederive => WAVE_REDERIVE,
        PART_CONTEXT if single => WAVE_SINGLE_CONTEXT,
        PART_BODY if single => WAVE_SINGLE_BODY,
        PART_CONTEXT => WAVE_CONTEXT,
        PART_BODY => WAVE_BODY,
        _ if single => WAVE_SINGLE,
        _ if recheck => WAVE_RECHECK,
        _ => WAVE_CROSS,
    };
    let counts = rv.form == FORM_COUNT;
    for (x, v) in [m as u32, rule as u32, head as u32, k.stratum(m), term_at, wave, n as u32 + u32::from(given || counts), 0, head_arity as u32, item as u32, c, 0].into_iter().enumerate() {
        w.set(x, v);
    }
    let (mut s, mut width, mut first) = (CHAIN_WORDS, 0u32, true);
    let mut placed = 0u64;
    if recheck {
        // The given step: the candidate's row id in frame column 0, each head column bound there (a repeat tested
        // against its first, a constant against the row).
        for (x, v) in [OP_GIVEN, head as u32, head_arity as u32, WHERE_TRACE | SIDE_BEFORE << 8, u32::MAX, u32::MAX, 0].into_iter().enumerate() {
            w.set(s + x, v);
        }
        let mut mask = 0u32;
        for i in 0..head_arity {
            let (tag, val) = rv.head_term(&w.b[..], i);
            let e = s + STEP_WORDS + COL_WORDS * i;
            w.set(e, 0);
            let (tag, l) = match tag {
                TAG_BIND => match w.bound(e, val) {
                    Some(f) => (TAG_SAME, w.get(f + 1)),
                    None => (TAG_BIND, loc(0, SRC_TRACE, i as u32)),
                },
                TAG_WILD => return WHY_HEAD_UNBOUND,
                0 => return WHY_BAD_TERM,
                other => (other, 0),
            };
            if matches!(tag, TAG_SYM | TAG_NUM) {
                mask |= 1 << i;
            }
            w.set(e, tag);
            w.set(e + 1, l);
            w.set64(e + 2, val);
        }
        w.set(s + 7, mask);
        s += STEP_WORDS + COL_WORDS * head_arity;
        (width, first) = (1, false);
    }
    if rederive {
        // The given step: the candidate's row id in frame column 0, a row of `G`'s before state (the group's extreme
        // before, which its window held): its key `X` bound there, its value read by none (`_`).
        let (nx, ka) = (ar(&w.b[..], rv.r, AR_NX) as usize, ar(&w.b[..], rv.r, AR_K));
        let grel = agg_rel(item, ar(&w.b[..], rv.r, AR_A) as usize, AGG_G);
        for (x, v) in [OP_GIVEN, grel, (nx + 1) as u32, WHERE_TRACE | SIDE_BEFORE << 8, ka, -3i32 as u32, 0, 0].into_iter().enumerate() {
            w.set(s + x, v);
        }
        for i in 0..=nx {
            let e = s + STEP_WORDS + COL_WORDS * i;
            let (tag, l, val) = if i < nx { (TAG_BIND, loc(0, SRC_TRACE, i as u32), ar_x(&w.b[..], rv.r, i)) } else { (TAG_WILD, 0, 0) };
            w.set(e, tag);
            w.set(e + 1, l);
            w.set64(e + 2, val);
        }
        s += STEP_WORDS + COL_WORDS * (nx + 1);
        (width, first) = (1, false);
    }
    for p in 0..n {
        // The step at place `p`: the term's first; then the first test left in key order, once a step has bound a
        // variable (`is_test`); else the first step left in key order (an aggregate's step that waits, after those that
        // do not).
        let left = |x: &usize| placed >> x & 1 == 0;
        let q = if let (0, Some(t)) = (p, term) {
            t
        } else {
            let lead = p > 0 || term.is_some() || given;
            let test = (0..n).filter(left).find(|&x| lead && is_test(&rv, &w, s, x, single, recheck, head));
            test.or_else(|| {
                let waits = |x: usize| rv.waits(&w.b[..], x, placed, |v| w.bound(s, v).is_some());
                let kq = (0..n).filter(left).find(|&x| !waits(x)).or_else(|| (0..n).find(left))?;
                let joins = |x: usize| ![names[N_CMP], names[N_NOT], names[N_FN]].contains(&rv.kind(x));
                match ord {
                    Some(ord) if joins(kq) => ord.iter().map(|&x| x as usize).find(|&x| x < n && left(&x) && joins(x) && !waits(x)).or(Some(kq)),
                    _ => Some(kq),
                }
            })
            .expect("a step left")
        };
        placed |= 1 << q;
        let x = q;
        let q = q as u32;
        let ch = &w.b[..];
        let (sk, sj) = rv.key(ch, x);
        let (kind, rel, arity) = (rv.kind(x), rv.rel(ch, x), rv.arity(ch, x));
        if kind == names[N_FN] {
            let Sx::K(id) = rv.keys[x] else { return WHY_BAD_TERM };
            match lower_fn(k, names, &mut w, s, m, rule, id, width) {
                Ok((next, wide)) => (s, width) = (next, wide),
                Err(why) => return why,
            }
            continue;
        }
        let source = p == 0 && term.is_some();
        let side = if term.is_none() || kind == names[N_CMP] {
            SIDE_AFTER
        } else if source {
            SIDE_CHANGE
        } else if q < term_at {
            SIDE_KEPT
        } else {
            SIDE_SIGNED
        };
        // Its terms, and whether it binds a variable no earlier entry did.
        let (mut binds, mut wild) = (false, false);
        for i in 0..arity {
            let (tag, name) = rv.term(ch, x, i);
            if tag == 0 {
                return WHY_BAD_TERM;
            }
            binds |= tag == TAG_BIND && w.bound(s, name).is_none();
            wild |= tag == TAG_WILD;
        }
        let view = if kind == names[N_CMP] { None } else { view_of(names, rel, arity) };
        let (op, wh, neg) = if kind == names[N_CMP] {
            let Some(code) = (0..6).find(|&q| names[7 + q] != 0 && names[7 + q] == rel) else { return WHY_BAD_OP };
            if binds || wild {
                return WHY_CMP_UNBOUND;
            }
            (OP_FILTER, code as u32, 0)
        } else if kind == names[N_NOT] {
            if source {
                (OP_SOURCE, view.unwrap_or(WHERE_TRACE), 1)
            } else {
                if binds {
                    return WHY_NOT_UNBOUND;
                }
                (OP_ANTI, view.unwrap_or(WHERE_TRACE), 1)
            }
        } else {
            // A cross-file chain's step that binds nothing but has a `_` joins: each of its rows is a derivation of its
            // own, so a counted head's count is its rows' tuples. A recheck asks only whether one exists. A step that
            // reads a relation the program derives (its rule's own head, another of its recursive part: 0364) joins
            // too, bound or not: the row it reads gives the derivation's level, which a test of existence would not
            // keep. Bound, a set's row is one at most: what the test cost.
            let each = binds || (wild && !single && !recheck) || (!single && (rel == head || derived(k, rel)));
            let op = if source || (each && first) {
                OP_SOURCE
            } else if each {
                OP_JOIN
            } else {
                OP_SEMI
            };
            (op, view.unwrap_or(WHERE_TRACE), 0)
        };
        // The frame column its rows are read through: a view's row the node an earlier step's column holds, or a
        // column it adds.
        let mut adds = NONE32;
        let mut row = FCOL_NONE;
        if matches!(op, OP_SOURCE | OP_JOIN) {
            let node_col = view.map_or(NONE32, |v| VIEW_NODE_COL[v as usize]);
            let held = if node_col == NONE32 {
                None
            } else {
                match rv.term(ch, x, node_col as usize) {
                    (TAG_BIND, name) => w.bound(s, name).map(|e| w.get(e + 1)).filter(|&l| loc_src(l) < VIEW_DOC && loc_col(l) == VIEW_NODE_COL[loc_src(l) as usize]),
                    _ => None,
                }
            };
            if let Some(l) = held {
                row = loc_fcol(l);
            } else if !(single && view == Some(VIEW_DOC)) || source {
                adds = width;
                row = width;
                width += 1;
            }
        }
        let empty = rv.empty(ch, x);
        let nx = rv.agg(ch, x).map_or(0, |g| ar(ch, g, AR_NX));
        let mut terms = [(0u32, 0i64); MAX_ARITY];
        for (i, t) in terms.iter_mut().enumerate().take(arity) {
            *t = rv.term(ch, x, i);
            // A rank chain's `_` of a source or join: a column of `K` of its own (S5), so each binding is a row.
            if rv.form == FORM_K && t.0 == TAG_WILD && matches!(op, OP_SOURCE | OP_JOIN) {
                *t = (TAG_BIND, wild_name(s, i));
            }
        }
        w.set(s, op);
        w.set(s + 1, rel as u32);
        w.set(s + 2, arity as u32);
        w.set(s + 4, sk as u32);
        w.set(s + 5, sj as u32);
        w.set(s + 6, adds);
        let mut mask = 0u32;
        for (i, &(tag, val)) in terms.iter().enumerate().take(arity) {
            let e = s + STEP_WORDS + COL_WORDS * i;
            // Set before it is looked up past: an entry not yet written is no binding.
            w.set(e, 0);
            let (tag, l) = match tag {
                TAG_BIND => match w.bound(e, val) {
                    Some(f) if f >= s => (TAG_SAME, w.get(f + 1)),
                    Some(f) => (TAG_READ, w.get(f + 1)),
                    None if single && view.is_some() && i == 0 => (TAG_BIND, loc(FCOL_NONE, SRC_DOC, 0)),
                    None if view.is_none() && Some(val) == docvar => (TAG_READ, loc(FCOL_NONE, SRC_DOC, 0)),
                    None => {
                        let src = match view {
                            Some(v) => v,
                            None => SRC_TRACE,
                        };
                        (TAG_BIND, loc(row, src, i as u32))
                    }
                },
                other => (other, 0),
            };
            if matches!(tag, TAG_READ | TAG_SYM | TAG_NUM) {
                mask |= 1 << i;
            }
            w.set(e, tag);
            w.set(e + 1, l);
            w.set64(e + 2, val);
        }
        // An aggregate's step probed by all its shared variables reads an empty group as one row of 0 (`count`, `sum`).
        let all = (1u32 << nx) - 1;
        // As a term's source, its change walk gives the empty cell's change beside each row (S4).
        let wempty = if empty && (mask & all == all || side == SIDE_CHANGE) { WH_EMPTY } else { 0 };
        w.set(s + 3, wh | side << 8 | neg << 16 | wempty);
        w.set(s + 7, mask);
        s += STEP_WORDS + COL_WORDS * arity;
        if kind != names[N_CMP] {
            first = false;
        }
    }
    if recheck {
        // Its end: the candidate derived.
        for (x, v) in [OP_CHECK, head as u32, 0, WHERE_TRACE, u32::MAX, u32::MAX, NONE32, 0].into_iter().enumerate() {
            w.set(s + x, v);
        }
        w.set(7, width);
        return 0;
    }
    // A rank's count chain's count step (S5): `K` probed by `X'`'s values, then `j`'s (the context's columns where it
    // bound them, the document where it is its variable); its count a frame column of its own.
    let mut count_at = NONE32;
    if counts {
        let (rank, nx) = (ar(&w.b[..], rv.r, AR_RANK), ar(&w.b[..], rv.r, AR_NX) as usize);
        let jx = ((rank & RK_J_MASK) >> RK_J_SHIFT) as usize;
        let krel = agg_rel(item, ar(&w.b[..], rv.r, AR_A) as usize, AGG_K);
        let cmp = (rank & (RK_CODE_MASK | RK_FIRST)) << WH_COUNT_SHIFT;
        for (x, v) in [OP_COUNT, krel, nx as u32, WHERE_TRACE | SIDE_AFTER << 8 | cmp, ar(&w.b[..], rv.r, AR_K), -4i32 as u32, width, (1u32 << nx) - 1].into_iter().enumerate() {
            w.set(s + x, v);
        }
        for (e, x) in (0..nx).filter(|&x| x != jx).chain([jx]).enumerate() {
            let val = ar_x(&w.b[..], rv.r, x);
            let e = s + STEP_WORDS + COL_WORDS * e;
            let l = match w.bound(e, val) {
                Some(f) => w.get(f + 1),
                None if Some(val) == docvar => loc(FCOL_NONE, SRC_DOC, 0),
                None => return WHY_HEAD_UNBOUND,
            };
            w.set(e, TAG_READ);
            w.set(e + 1, l);
            w.set64(e + 2, val);
        }
        s += STEP_WORDS + COL_WORDS * nx;
        count_at = width;
        width += 1;
    }
    // A rank chain's head `K` (S5): `X'` (the shared variables but `j`), `i`, then each other variable an entry bound,
    // in the chain's order.
    let mut kcols = [0i64; MAX_ARITY];
    let mut kn = 0usize;
    if rv.form == FORM_K {
        let (rank, nx) = (ar(&w.b[..], rv.r, AR_RANK), ar(&w.b[..], rv.r, AR_NX) as usize);
        let jx = ((rank & RK_J_MASK) >> RK_J_SHIFT) as usize;
        for x in (0..nx).filter(|&x| x != jx).chain([nx]) {
            kcols[kn] = ar_x(&w.b[..], rv.r, x);
            kn += 1;
        }
        let mut q = CHAIN_WORDS;
        while q < s {
            let arity = w.get(q + 2) as usize;
            for c in 0..arity {
                let e = q + STEP_WORDS + COL_WORDS * c;
                let name = w.get64(e + 2);
                if w.get(e) == TAG_BIND && !kcols[..kn].contains(&name) {
                    if kn == MAX_ARITY {
                        return WHY_TOO_WIDE;
                    }
                    kcols[kn] = name;
                    kn += 1;
                }
            }
            q += STEP_WORDS + COL_WORDS * arity;
        }
        w.set(8, kn as u32);
    }
    let head_arity = if rv.form == FORM_K { kn } else { head_arity };
    // The head: each column a constant, or a variable a step bound; a body's, its aggregate's operator marked.
    w.set(s, OP_HEAD);
    w.set(s + 1, head as u32);
    w.set(s + 2, head_arity as u32);
    w.set(s + 3, WHERE_TRACE | head_agg);
    w.set(s + 4, u32::MAX);
    w.set(s + 5, u32::MAX);
    w.set(s + 6, NONE32);
    let mut mask = 0u32;
    for i in 0..head_arity {
        let (tag, val) = if rv.form == FORM_K { (TAG_BIND, kcols.get(i).copied().unwrap_or(0)) } else { rv.head_term(&w.b[..], i) };
        let e = s + STEP_WORDS + COL_WORDS * i;
        let (tag, l) = match tag {
            // A count chain's value: its count (S5).
            _ if counts && i + 1 == head_arity => (TAG_READ, loc(count_at, SRC_COUNT, 0)),
            TAG_BIND => match w.bound(s, val) {
                Some(f) => (TAG_READ, w.get(f + 1)),
                None if Some(val) == docvar => (TAG_READ, loc(FCOL_NONE, SRC_DOC, 0)),
                None => return WHY_HEAD_UNBOUND,
            },
            TAG_WILD => return WHY_HEAD_UNBOUND,
            0 => return WHY_BAD_TERM,
            other => (other, 0),
        };
        mask |= 1 << i;
        w.set(e, tag);
        w.set(e + 1, l);
        w.set64(e + 2, val);
    }
    w.set(s + 7, mask);
    w.set(7, width);
    0
}

/// Function step `id` written at word `s` (`OP_MAP`): its function, forwards or by an inverse (`fn_step`), its
/// entries the arguments it is called with, then its result: one it binds a frame column it adds (`width`, the next),
/// at `SRC_VALUE`. Its next word and the frame's width, or why it is refused.
#[allow(clippy::too_many_arguments)]
fn lower_fn(k: &Kf<'_>, names: &[i64; NAMES], w: &mut W<'_>, s: usize, m: i64, rule: i64, id: RowId, mut width: u32) -> Result<(usize, u32), u32> {
    use crate::functions::{Pattern, Src};
    let (sk, sj) = k.key(id);
    let (rel, n) = (k.get(STEP, id, 5), k.arity(m, rule, sk, sj));
    let term = |i: usize| k.step_arg(names, m, rule, id, i).map_or((0, 0), |t| k.term(m, t));
    let Some((f, swap, pat)) = fn_step(&w.b[..], rel, n, term, |v| w.bound(s, v).is_some()) else {
        return Err(if fn_of(&w.b[..], rel, n.saturating_sub(1)).is_none() { WHY_FN_UNKNOWN } else { WHY_FN_UNBOUND });
    };
    let nargs = n - 1;
    // The function's argument `i`'s term (the call's, its first two swapped where the call swaps them), its result's.
    let arg = |i: usize| term(perm(i, swap));
    let (via, srcs, last) = match pat {
        Pattern::Forward => (f, [Src::Arg(0), Src::Arg(1), Src::Arg(2)], term(nargs)),
        Pattern::Inverse(inv) => (inv.via, inv.args, arg(inv.binds as usize)),
    };
    let nv = via.sig().args.len();
    for (x, v) in [OP_MAP, rel as u32, nv as u32 + 1, via as u32, sk as u32, sj as u32, NONE32, 0].into_iter().enumerate() {
        w.set(s + x, v);
    }
    let (mut adds, mut mask) = (NONE32, 0u32);
    for x in 0..=nv {
        let e = s + STEP_WORDS + COL_WORDS * x;
        w.set(e, 0);
        let (tag, val) = match srcs.get(x) {
            _ if x == nv => last,
            Some(Src::Arg(i)) => arg(*i as usize),
            Some(Src::Result) => term(nargs),
            Some(Src::Empty) | None => (TAG_EMPTY, 0),
        };
        let (tag, l) = match tag {
            TAG_BIND => match w.bound(e, val) {
                Some(b) => (TAG_READ, w.get(b + 1)),
                None if x == nv => {
                    adds = width;
                    width += 1;
                    (TAG_BIND, loc(adds, SRC_VALUE, 0))
                }
                None => return Err(WHY_FN_UNBOUND),
            },
            TAG_WILD if x == nv => (TAG_WILD, 0),
            TAG_WILD => return Err(WHY_FN_UNBOUND),
            0 => return Err(WHY_BAD_TERM),
            other => (other, 0),
        };
        if matches!(tag, TAG_READ | TAG_SYM | TAG_NUM | TAG_EMPTY) {
            mask |= 1 << x;
        }
        w.set(e, tag);
        w.set(e + 1, l);
        w.set64(e + 2, val);
    }
    w.set(s + 6, adds);
    w.set(s + 7, mask);
    Ok((s + STEP_WORDS + COL_WORDS * (nv + 1), width))
}

fn launch<'c, 't>(c: &Ctx<'c, '_, 't>) -> (ChainsP, &'c Table<'t>) {
    (<ChainsP as crate::Params>::read(c.params), c.table)
}

/// The rules: the `k_rule` state's rows, live or not (a row id an item).
fn rule_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let (p, table) = launch(c);
    if p.k_rule == NONE {
        return 0;
    }
    Read::end(&View::chain(table, Some(p.k_rule as u32), ARITY[RULE]).expect("k_rule's state")).get()
}

/// `names`: one item. The names' symbols, found in the atoms (0: none), and the block's counters laid out.
fn names(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let ([atoms], [ch]) = c.views([ATOMS], [CHAIN_BLOCK]);
    let kinds = crate::intern::STEP_KINDS;
    let find = |n: &str| if n.is_empty() { 0 } else { find_in(atoms, n, hash_bytes(n.as_bytes())).unwrap_or(0) };
    for (k, n) in CHAIN_NAMES.iter().chain(kinds.iter()).chain(AGG_OPS.iter()).enumerate() {
        set_word::<u32>(ch, CH_NAMES_AT + 4 * k, find(n));
    }
    for (k, n) in rerail_rr_syntax::tape::KIND_NAMES.iter().chain(rerail_rr_syntax::tape::FIELD_NAMES).enumerate() {
        set_word::<u32>(ch, CH_LSYMS_AT + 4 * k, find(n));
    }
    // The names a call of a function may use, each one's symbol and words (the language's, `intern::write_language`).
    for (k, (n, arity, f, swap)) in crate::functions::names().enumerate() {
        set_word::<u32>(ch, CH_FNS_AT + CH_FN_BYTES * k, find(n));
        for (x, v) in crate::functions::name_words(arity, f, swap).into_iter().enumerate() {
            set_word::<u32>(ch, CH_FNS_AT + CH_FN_BYTES * k + 4 + 4 * x, v);
        }
    }
    for at in [CH_CHAINS_AT, CH_LONGEST_AT, CH_REFUSED_AT, CH_WHY_AT, CH_MODULE_AT, CH_RULE_AT, CH_PATTERNS_AT, CH_PCAP_AT, CH_WIDEST_AT, CH_SINGLE_AT, CH_UNPORTED_AT, CH_COLD_AT, CH_TERMS_AT, CH_RECHECKS_AT, CH_ROUNDS_AT, CH_MAPS_AT, CH_AGGS_AT, CH_NAGGS_AT, CH_SAGGS_AT, CH_DERIVES_AT] {
        set_word::<u32>(ch, at, 0);
    }
}

/// `count`: an item a rule. Its aggregates (R14: its steps of kind `agg`), in its item.
fn count(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let (p, table) = launch(c);
    if !c.reach(CHAIN_BLOCK, CH_ITEMS_AT + ITEM_BYTES * tile.items().end) {
        return;
    }
    let k = Kf::of(table, &p);
    let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
    let names = names_of(ch);
    for item in tile.items() {
        let mut n = 0u32;
        if let Some((m, rule, _)) = rule_of(&k, item) {
            let mut at = None;
            while let Some(id) = k.next_step(m, rule, at) {
                at = Some(k.key(id));
                n += u32::from(is_agg(&k, &names, id));
            }
        }
        set_word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * item + ITEM_AGGS, n);
    }
}

/// `aggs`: one item. The aggregates' records' room (R14), past the items: each rule's first record's number in its
/// item, their place and count.
fn aggs(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let rules = rule_items(c) as usize;
    let n: usize = (0..rules).map(|i| word::<u32>(c.read(CHAIN_BLOCK), CH_ITEMS_AT + ITEM_BYTES * i + ITEM_AGGS) as usize).sum();
    let at = (CH_ITEMS_AT + ITEM_BYTES * rules).next_multiple_of(8);
    if !c.reach(CHAIN_BLOCK, at + AGG_BYTES * n) {
        return;
    }
    let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
    let mut first = 0u32;
    for i in 0..rules {
        let it = CH_ITEMS_AT + ITEM_BYTES * i;
        set_word::<u32>(ch, it + ITEM_RECORD, first);
        first += word::<u32>(ch, it + ITEM_AGGS);
    }
    set_word::<u32>(ch, CH_ADESC_AT, at as u32);
    set_word::<u32>(ch, CH_NAGGS_AT, n as u32);
}

/// `measure`: an item a rule. Its aggregates analysed into their records, then its chains' words, its chains, its steps
/// and its trace steps, and why it is refused.
fn measure_rules(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let (p, table) = launch(c);
    let k = Kf::of(table, &p);
    let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
    let names = names_of(ch);
    for item in tile.items() {
        let r = measure(&k, &names, ch, item);
        let at = CH_ITEMS_AT + ITEM_BYTES * item;
        set_word::<u32>(ch, at, r.words);
        set_word::<u32>(ch, at + 4, r.chains);
        set_word::<u32>(ch, at + 8, r.steps | r.traces << 16);
        set_word::<u32>(ch, at + 12, r.why);
    }
}

/// The block's layout for `rules` items, `aggs` aggregates' records, `chains` chains of `words` words in all and a
/// patterns' table of `pcap` entries: the table's place, the directory's, the single-file chains' list's, the chains',
/// the end.
pub fn layout(rules: usize, aggs: usize, chains: usize, words: usize, pcap: usize) -> (usize, usize, usize, usize, usize) {
    let ptable = (CH_ITEMS_AT + ITEM_BYTES * rules).next_multiple_of(8) + AGG_BYTES * aggs;
    let dir = ptable + 8 * pcap;
    let slist = dir + 4 * chains;
    let first = (slist + 4 * chains).next_multiple_of(8);
    (ptable, dir, slist, first, first + 4 * words)
}

/// `scan`: one item. Each rule's first chain's number, the directory (each chain's place, a rule's chains back to
/// back), the patterns' table's room (twice the trace steps the chains hold, a power of two), and the longest chain.
fn scan(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let rules = rule_items(c) as usize;
    let (mut chains, mut words, mut longest, mut probes) = (0usize, 0usize, 0u32, 0usize);
    {
        let ch = c.read(CHAIN_BLOCK);
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            let n = word::<u32>(ch, at + 4) as usize;
            chains += n;
            words += n * word::<u32>(ch, at) as usize;
            let st = word::<u32>(ch, at + 8);
            if n > 0 {
                longest = longest.max(st & 0xFFFF);
            }
            probes += n * (st >> 16) as usize;
        }
    }
    // Twice the patterns a program can insert (a probe a step, and a negation's key a chain), so the table keeps a
    // free entry.
    let pcap = (2 * (probes + chains)).max(16).next_power_of_two();
    let aggs = word::<u32>(c.read(CHAIN_BLOCK), CH_NAGGS_AT) as usize;
    let (ptable, dir, slist, first, end) = layout(rules, aggs, chains, words, pcap);
    if !c.reach(CHAIN_BLOCK, end) {
        return;
    }
    let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
    let (mut chain, mut place) = (0u32, first);
    for i in 0..rules {
        let at = CH_ITEMS_AT + ITEM_BYTES * i;
        let (w, n) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4));
        set_word::<u32>(ch, at, chain);
        for _ in 0..n {
            set_word::<u32>(ch, dir + 4 * chain as usize, place as u32);
            chain += 1;
            place += 4 * w;
        }
    }
    for e in 0..2 * pcap {
        set_word::<u32>(ch, ptable + 4 * e, 0);
    }
    for (at, v) in [(CH_RULES_AT, rules), (CH_CHAINS_AT, chains), (CH_LONGEST_AT, longest as usize), (CH_PCAP_AT, pcap), (CH_PTABLE_AT, ptable), (CH_DIR_AT, dir), (CH_SLIST_AT, slist), (CH_END_AT, end)] {
        set_word::<u32>(ch, at, v as u32);
    }
}

/// `place`: an item a rule. Its chains written at their places; a refusal its walk finds, in its item.
fn place(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let (p, table) = launch(c);
    let k = Kf::of(table, &p);
    let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
    let names = names_of(ch);
    let dir = word::<u32>(ch, CH_DIR_AT) as usize;
    for item in tile.items() {
        let at = CH_ITEMS_AT + ITEM_BYTES * item;
        let (first, n) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4));
        for x in 0..n {
            let o = word::<u32>(ch, dir + 4 * (first + x as usize)) as usize;
            let why = lower(&k, &names, item, x, ch, o, None);
            if why != 0 {
                set_word::<u32>(ch, at + 12, why);
                break;
            }
        }
    }
}

/// A pattern's place in the table: its two words mixed (the UKL's `chains_hash`).
pub const fn pattern_hash(rel: u32, am: u32) -> u32 {
    let h = rel.wrapping_mul(0x9E37_79B1) ^ am.wrapping_mul(0x85EB_CA77);
    h ^ h >> 15
}

/// A pattern (its relation, and its arity with its bound columns two bytes up) put in the table, once: whether new.
fn pattern_insert(ch: &mut [u8], ptable: usize, pcap: usize, rel: u32, am: u32) -> bool {
    let mut e = pattern_hash(rel, am) as usize & (pcap - 1);
    loop {
        let at = ptable + 8 * e;
        let (r, a) = (word::<u32>(ch, at), word::<u32>(ch, at + 4));
        if r == 0 {
            set_word::<u32>(ch, at, rel);
            set_word::<u32>(ch, at + 4, am);
            return true;
        }
        if r == rel && a == am {
            return false;
        }
        e = (e + 1) & (pcap - 1);
    }
}

/// A join's group (the *Priced Chain Orders* page, §5a): bits 17 to 24 of its `wh`, a bit an offset (1 to 8) of a step
/// after it that proposes with it, each binding's proposer the one with the fewest matches.
pub const WH_GROUP_SHIFT: u32 = 17;
pub const WH_GROUP_MASK: u32 = 0xFF << WH_GROUP_SHIFT;

/// A trace step's range probe (R14; the *Incremental Primitives* page, §11): bits 25 to 27 of its `wh`, the distance (1
/// to 7) to the filter after it whose comparison narrows its probe to a range of a column it binds (`range_of`); 0,
/// none. Its pattern is its key's columns then that column (`insert_patterns`), so a fold builds the order a seek reads:
/// O(log + the rows in range) a layer, where the comparison would read every row of the key.
pub const WH_RANGE_SHIFT: u32 = 25;
pub const WH_RANGE_MASK: u32 = 0x7 << WH_RANGE_SHIFT;
/// A trace step that reads its rule's own recursive part, marked where a comparison after it reads a column it binds
/// (`mark_ranges`): never ranged, as its probe in a removal round is capped by level (0364), and one probe narrows by one
/// range. The planner reads the mark (`Line::own`), since `reaches` is a one-item phase's.
pub const WH_OWN: u32 = 1 << 28;
/// An aggregate's probe of its `G` (R14, S3) for `count` or `sum`: a group with no row reads as one row of 0, where the
/// probe binds every shared variable; and its change as a term's source, whose walk gives the empty cell's change beside
/// each row (S4).
pub const WH_EMPTY: u32 = 1 << 29;
/// A rank's count step's comparison (S5, `OP_COUNT`): its code and `RK_FIRST`, at the bits a join's group takes.
pub const WH_COUNT_SHIFT: u32 = 17;
pub const WH_COUNT_MASK: u32 = 0xF << WH_COUNT_SHIFT;

/// A `_` of a rank chain's source or join (S5), bound as a variable of its own: its name, by the step's word and its
/// column (below every name a rule's variables take).
pub const fn wild_name(s: usize, i: usize) -> i64 {
    i64::MIN | (s as i64) << 8 | i as i64
}

/// Whether a comparison's code is one a range reads: `<`, `<=`, `>`, `>=` (`wave::compare`'s 2 to 5).
pub const fn ranges(code: u32) -> bool {
    matches!(code, 2..=5)
}

/// Filter step `q`'s comparison as trace step `s`'s range: the entry (0 or 1) that reads a column `s` binds (its frame
/// column `adds`, a column bound there and not one its probe is keyed by), and that column; the other entry a constant or
/// a frame column bound before `s` (the steps between them are filters, which add none). `None`: not a range of `s`.
fn range_read(ch: &[u8], s: usize, q: usize) -> Option<(u32, u32)> {
    let f = word::<u32>(ch, s + 24);
    if f == NONE32 || word::<u32>(ch, q) != OP_FILTER || !ranges(word::<u32>(ch, q + 12) & 0xFF) {
        return None;
    }
    let entry = |at: usize, j: usize| (word::<u32>(ch, at + 4 * (STEP_WORDS + COL_WORDS * j)), word::<u32>(ch, at + 4 * (STEP_WORDS + COL_WORDS * j) + 4));
    let reads = |j: usize| matches!(entry(q, j), (TAG_READ, l) if loc_fcol(l) == f);
    let j = match (reads(0), reads(1)) {
        (true, false) => 0,
        (false, true) => 1,
        _ => return None,
    };
    let before = match entry(q, 1 - j) {
        (TAG_SYM | TAG_NUM, _) => true,
        (TAG_READ, l) => loc_fcol(l) != f,
        _ => false,
    };
    let c = loc_col(entry(q, j).1);
    (before && c < word::<u32>(ch, s + 8) && entry(s, c as usize).0 == TAG_BIND && word::<u32>(ch, s + 28) >> c & 1 == 0).then_some((j as u32, c))
}

/// Whether trace step `s` could be a range probe: a join or a source of a trace, not of a change and not negated, keyed
/// by at most two columns (the probe's key, `wave::xkey`). Its range is then the first filter right after it that reads a
/// column it binds (`range_candidate`).
fn rangeable(ch: &[u8], s: usize) -> bool {
    let (op, _, wh, _) = step_words(ch, s);
    matches!(op, OP_JOIN | OP_SOURCE) && wh & 0xFF == WHERE_TRACE && wh >> 8 & 0xFF != SIDE_CHANGE && wh >> 16 & 1 == 0 && wh & WH_EMPTY == 0 && word::<u32>(ch, s + 28).count_ones() <= 2
}

/// Trace step `s`'s range, of the filters right after it (`left` steps follow it in its chain): the first whose
/// comparison reads a column it binds (`range_read`), its distance and that column.
fn range_candidate(ch: &[u8], s: usize, left: usize) -> Option<(u32, u32)> {
    if !rangeable(ch, s) {
        return None;
    }
    let mut q = step_words(ch, s).3;
    for d in 1..=left.min(7) {
        if word::<u32>(ch, q) != OP_FILTER {
            return None;
        }
        if let Some((_, c)) = range_read(ch, s, q) {
            return Some((d as u32, c));
        }
        q = step_words(ch, q).3;
    }
    None
}

/// Trace step `s`'s range probe (`WH_RANGE_*`): its filter's place, the entry of the filter that reads the step's column
/// (0 or 1), and that column. `None`: not ranged.
pub fn range_of(ch: &[u8], s: usize) -> Option<(usize, u32, u32)> {
    let d = (word::<u32>(ch, s + 12) & WH_RANGE_MASK) >> WH_RANGE_SHIFT;
    if d == 0 {
        return None;
    }
    let mut q = s;
    for _ in 0..d {
        q = step_words(ch, q).3;
    }
    let (j, c) = range_read(ch, s, q).expect("a range's filter, as marked");
    Some((q, j, c))
}

/// Chain `o`'s range probes (R14), its rule's head `h`: each trace step a comparison after it reads a column of
/// (`rangeable`, and an inequality filter anywhere after it reading its frame column) marked `WH_OWN` when it reads the
/// rule's own recursive part (`reaches`, once a step: the program's size), else ranged by its first such filter right
/// after it (`range_candidate`). A step no comparison reads is left alone: no `reaches`.
fn mark_ranges(ch: &mut [u8], rules: usize, dir: usize, h: u32, o: usize) {
    let steps = word::<u32>(ch, o + 24) as usize;
    let mut s = o + 4 * CHAIN_WORDS;
    for i in 0..steps {
        let (_, _, wh, next) = step_words(ch, s);
        let mut w = wh & !(WH_RANGE_MASK | WH_OWN);
        let f = word::<u32>(ch, s + 24);
        let read = rangeable(ch, s) && f != NONE32 && {
            let mut q = next;
            let mut any = false;
            for _ in i + 1..steps {
                any |= word::<u32>(ch, q) == OP_FILTER && ranges(word::<u32>(ch, q + 12) & 0xFF) && reads_from(ch, q, f) != 0;
                q = step_words(ch, q).3;
            }
            any
        };
        if read {
            let rel = word::<u32>(ch, s + 4);
            if rel == h || reaches(ch, rules, dir, rel, h) {
                w |= WH_OWN;
            } else if let Some((d, _)) = range_candidate(ch, s, steps - 1 - i) {
                w |= d << WH_RANGE_SHIFT;
            }
        }
        set_word::<u32>(ch, s + 12, w);
        s = next;
    }
}

/// A step's operator, arity and `wh` at `s`, and where the next step begins.
fn step_words(ch: &[u8], s: usize) -> (u32, u32, u32, usize) {
    let arity = word::<u32>(ch, s + 8);
    (word::<u32>(ch, s), arity, word::<u32>(ch, s + 12), s + 4 * (STEP_WORDS + COL_WORDS * arity as usize))
}

/// Step `s`'s columns read from frame column `f`, a bit a column of the relation that added it (its `loc_col`).
pub fn reads_from(ch: &[u8], s: usize, f: u32) -> u32 {
    (0..word::<u32>(ch, s + 8) as usize).fold(0, |m, c| {
        let e = s + 4 * (STEP_WORDS + COL_WORDS * c);
        if word::<u32>(ch, e) == TAG_READ && loc_fcol(word::<u32>(ch, e + 4)) == f { m | 1 << loc_col(word::<u32>(ch, e + 4)) } else { m }
    })
}

/// Step `s`'s columns read from frame column `f`, a bit a column of its own.
pub fn own_reads_from(ch: &[u8], s: usize, f: u32) -> u32 {
    (0..word::<u32>(ch, s + 8) as usize).fold(0, |m, c| {
        let e = s + 4 * (STEP_WORDS + COL_WORDS * c);
        if word::<u32>(ch, e) == TAG_READ && loc_fcol(word::<u32>(ch, e + 4)) == f { m | 1 << c } else { m }
    })
}

/// Chain `o`'s joins' groups (§5a), each in its `wh` (`WH_GROUP_*`). A join of a trace with no free column (its rows by
/// its whole key are one at most) is grouped with each positive semi of a trace with no free column after it, before
/// the next join, that reads its frame column for every variable it binds and probes by a column bound before it: they
/// bind the same next variables, a member's matches by the variables bound before give each binding once (a free
/// column would repeat it), and its probe is by a key (none would walk its relation whole, its state's size).
fn mark_groups(ch: &mut [u8], o: usize) {
    let steps = word::<u32>(ch, o + 24) as usize;
    let mut s = o + 4 * CHAIN_WORDS;
    for i in 0..steps {
        let (op, arity, wh, next) = step_words(ch, s);
        if op == OP_JOIN {
            let f = word::<u32>(ch, s + 24);
            let tag = |c: usize| word::<u32>(ch, s + 4 * (STEP_WORDS + COL_WORDS * c));
            let free = |q: usize| (0..word::<u32>(ch, q + 8) as usize).any(|c| word::<u32>(ch, q + 4 * (STEP_WORDS + COL_WORDS * c)) == TAG_WILD);
            let binds = (0..arity as usize).filter(|&c| tag(c) == TAG_BIND).fold(0u32, |m, c| m | 1 << c);
            let mut group = 0u32;
            if wh & 0xFF == WHERE_TRACE && !free(s) && binds != 0 && f != NONE32 {
                let mut q = next;
                for d in 1..=(steps - 1 - i).min(8) {
                    let (qop, _, qwh, qnext) = step_words(ch, q);
                    if !matches!(qop, OP_SEMI | OP_ANTI | OP_FILTER) {
                        break;
                    }
                    let pre = word::<u32>(ch, q + 28) & !own_reads_from(ch, q, f);
                    if qop == OP_SEMI && qwh >> 16 & 1 == 0 && qwh & 0xFF == WHERE_TRACE && !free(q) && pre != 0 && reads_from(ch, q, f) & binds == binds {
                        group |= 1 << (d - 1);
                    }
                    q = qnext;
                }
            }
            set_word::<u32>(ch, s + 12, wh & !WH_GROUP_MASK | group << WH_GROUP_SHIFT);
        }
        s = next;
    }
}

/// Each rule not refused (of the first `rules`): its chains' joins' groups marked (`mark_groups`), and its chains' trace
/// steps' patterns into the patterns' table (those that bind a column: one that binds none reads the whole side, by no
/// index, unless a range narrows it; a range probe's, its key's columns then its range's column, `mark_ranges`; a
/// negation's key, the flip its change probes by; and a group's member's pattern before the group, which it proposes
/// by), each once; a counted rule's recheck chains (never run) skipped. The patterns inserted (`finish`'s, and
/// `plan_order`'s `patterns` over the chains as planned).
fn insert_patterns(ch: &mut [u8], rules: usize) -> u32 {
    let (ptable, pcap, dir) = (word::<u32>(ch, CH_PTABLE_AT) as usize, word::<u32>(ch, CH_PCAP_AT) as usize, word::<u32>(ch, CH_DIR_AT) as usize);
    let mut patterns = 0u32;
    for i in 0..rules {
        let at = CH_ITEMS_AT + ITEM_BYTES * i;
        let (chain, n, why) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4), word::<u32>(ch, at + 12));
        if why != 0 {
            continue;
        }
        let counted = counted(ch, rules, dir, i);
        let h = item_head(ch, dir, i);
        for x in 0..n as usize {
            let o = word::<u32>(ch, dir + 4 * (chain + x)) as usize;
            if counted && list_of(ch, o) == 3 {
                continue;
            }
            mark_ranges(ch, rules, dir, h, o);
            mark_groups(ch, o);
            let steps = word::<u32>(ch, o + 24) as usize;
            let mut s = o + 4 * CHAIN_WORDS;
            for _ in 0..steps {
                let (op, rel, arity, wh) = (word::<u32>(ch, s), word::<u32>(ch, s + 4), word::<u32>(ch, s + 8), word::<u32>(ch, s + 12));
                // A group's members' patterns before it: each proposes by it.
                if op == OP_JOIN && wh & WH_GROUP_MASK != 0 {
                    let f = word::<u32>(ch, s + 24);
                    let mut q = s + 4 * (STEP_WORDS + COL_WORDS * arity as usize);
                    for d in 0..8 {
                        let (_, qarity, _, qnext) = step_words(ch, q);
                        if wh >> (WH_GROUP_SHIFT + d) & 1 != 0 {
                            let pre = word::<u32>(ch, q + 28) & !own_reads_from(ch, q, f);
                            if pre != 0 && pattern_insert(ch, ptable, pcap, word::<u32>(ch, q + 4), qarity | pre << 16) {
                                patterns += 1;
                            }
                        }
                        if (wh & WH_GROUP_MASK) >> (WH_GROUP_SHIFT + d + 1) == 0 {
                            break;
                        }
                        q = qnext;
                    }
                }
                // A ranged step's pattern: its key's columns, then its range's column (plus one, a byte up: R14).
                let range = range_of(ch, s).map_or(0, |(_, _, c)| c + 1);
                let mask = word::<u32>(ch, s + 28);
                // A count's (S5) is none: it searches `K`'s canonical order, no index.
                if op != OP_FILTER && op != OP_GIVEN && op != OP_MAP && op != OP_COUNT && wh & 0xFF == WHERE_TRACE && (mask != 0 || range != 0) && pattern_insert(ch, ptable, pcap, rel, arity | range << 8 | mask << 16) {
                    patterns += 1;
                }
                let vars = (0..arity as usize).filter(|&c| matches!(word::<u32>(ch, s + 4 * (STEP_WORDS + COL_WORDS * c)), TAG_BIND | TAG_SYM | TAG_NUM)).fold(0u32, |m, c| m | 1 << c);
                if op == OP_SOURCE && wh >> 16 & 1 != 0 && wh & 0xFF == WHERE_TRACE && vars != 0 && pattern_insert(ch, ptable, pcap, rel, arity | vars << 16) {
                    patterns += 1;
                }
                s += 4 * (STEP_WORDS + COL_WORDS * arity as usize);
            }
        }
    }
    patterns
}

/// `finish`: one item. Each rule not refused: its chains' trace steps' patterns (those that bind a column: one that binds
/// none reads the whole side, by no index), each once; each chain's head's K-form relation (its port in the
/// single-file wave), the widest frame and the single-file chains listed; the refused rules counted, the first by
/// module and rule named; a refusal raised when any is.
fn finish(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let rules = rule_items(c) as usize;
    let (p, table) = launch(c);
    let (refused, why) = {
        let ([], [ch]) = c.views([], [CHAIN_BLOCK]);
        let dir = word::<u32>(ch, CH_DIR_AT) as usize;
        let slist = word::<u32>(ch, CH_SLIST_AT) as usize;
        // Each cross-file rule that projects a body variable away, marked in its item (its steps' word, which `scan`
        // has read).
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            let (chain, n, why) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4), word::<u32>(ch, at + 12));
            let projects = why == 0 && n > 0 && {
                let o = word::<u32>(ch, dir + 4 * chain) as usize;
                word::<u32>(ch, o + 20) != WAVE_SINGLE && projects(ch, o)
            };
            set_word::<u32>(ch, at + 8, u32::from(projects));
        }
        // A projecting rule's head that is recursive is levelled, never counted (0364): marked in its item.
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            if word::<u32>(ch, at + 8) & ITEM_PROJECTS != 0 && recursive(ch, rules, dir, i) {
                set_word::<u32>(ch, at + 8, word::<u32>(ch, at + 8) | ITEM_RECURSIVE);
            }
        }
        // Each rule that negates its own recursive part, refused (not stratified): marked first, over the rules as
        // lowered, then each refusal written.
        // So is each whose aggregate's body or context reaches its own recursive part (R14).
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            if live(ch, i) && negates_own(ch, rules, dir, i) {
                set_word::<u32>(ch, at + 8, word::<u32>(ch, at + 8) | ITEM_NEG);
            }
            if live(ch, i) && aggregates_own(ch, rules, dir, i) {
                set_word::<u32>(ch, at + 8, word::<u32>(ch, at + 8) | ITEM_AGG_REC);
            }
        }
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            if word::<u32>(ch, at + 8) & ITEM_NEG != 0 {
                set_word::<u32>(ch, at + 12, WHY_NEG_RECURSIVE);
            } else if word::<u32>(ch, at + 8) & ITEM_AGG_REC != 0 {
                set_word::<u32>(ch, at + 12, WHY_AGG_RECURSIVE);
            }
        }
        // Each list's room, back to back in the single-file list's: its chains counted first; the round chains among
        // the terms, first in their list; the aggregates' contexts' chains, then their bodies' (R14), one list; and a
        // single-file rule's aggregates' the same, one list; the seeded body chains (S4c).
        let (mut counts, mut rounds) = ([0u32; LISTS], 0u32);
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            let (chain, n, why) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4), word::<u32>(ch, at + 12));
            if why == 0 {
                let counted = counted(ch, rules, dir, i);
                for x in 0..n as usize {
                    let o = word::<u32>(ch, dir + 4 * (chain + x)) as usize;
                    let l = list_of(ch, o);
                    counts[l] += u32::from(!(counted && l == 3));
                    rounds += u32::from(l == 2 && round_chain(ch, rules, dir, o));
                }
            }
        }
        let mut places = [slist; LISTS];
        for l in 1..LISTS {
            places[l] = places[l - 1] + 4 * counts[l - 1] as usize;
        }
        // The terms past the round chains: from `rounds` on.
        let mut filled = [0u32; LISTS];
        let mut filled_rounds = 0u32;
        let (mut refused, mut first): (u32, Option<(i32, u32, u32)>) = (0, None);
        let (mut widest, mut unported, mut maps) = (0u32, 0u32, 0u32);
        for i in 0..rules {
            let at = CH_ITEMS_AT + ITEM_BYTES * i;
            let (chain, n, why) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4), word::<u32>(ch, at + 12));
            if why != 0 {
                refused += 1;
                let (m, r) = rule_mr(table, p, i);
                if first.is_none_or(|f| (m, r) < (f.0, f.1)) {
                    first = Some((m, r, why));
                }
                continue;
            }
            let counted = counted(ch, rules, dir, i);
            for x in 0..n as usize {
                let o = word::<u32>(ch, dir + 4 * (chain + x)) as usize;
                let l = list_of(ch, o);
                if counted && l == 3 {
                    continue;
                }
                let head = word::<u32>(ch, o + 8);
                let port = (0..KFORM).find(|&k| word::<u32>(ch, CH_NAMES_AT + 4 * (N_KFORM + k)) == head && head != 0).map_or(NONE32, |k| k as u32);
                set_word::<u32>(ch, o + 44, port);
                // A single-file chain's head is its port; a cross-file one's is the relation the run binds it to.
                unported += u32::from(port == NONE32 && l == 0);
                widest = widest.max(word::<u32>(ch, o + 28));
                maps += maps_in(ch, o);
                if l == 2 && round_chain(ch, rules, dir, o) {
                    set_word::<u32>(ch, places[l] + 4 * filled_rounds as usize, (chain + x) as u32);
                    filled_rounds += 1;
                } else {
                    let at = if l == 2 { rounds + filled[l] } else { filled[l] };
                    set_word::<u32>(ch, places[l] + 4 * at as usize, (chain + x) as u32);
                    filled[l] += 1;
                }
                // Past the steps, its head: counted when its relation is (an aggregate's context's, and `min` and
                // `max`'s values', always: they project).
                if (l < 4 && counted) || (l >= 4 && part_counted(ch, o)) {
                    let s = head_of(ch, o);
                    set_word::<u32>(ch, s + 12, word::<u32>(ch, s + 12) | COUNTED);
                }
            }
        }
        let patterns = insert_patterns(ch, rules);
        set_word::<u32>(ch, CH_PATTERNS_AT, patterns);
        set_word::<u32>(ch, CH_REFUSED_AT, refused);
        set_word::<u32>(ch, CH_WIDEST_AT, widest);
        for (l, (n_at, list_at)) in [(CH_SINGLE_AT, CH_SLIST_AT), (CH_COLD_AT, CH_CLIST_AT), (CH_TERMS_AT, CH_TLIST_AT), (CH_RECHECKS_AT, CH_RLIST_AT)].into_iter().enumerate() {
            set_word::<u32>(ch, n_at, counts[l]);
            set_word::<u32>(ch, list_at, places[l] as u32);
        }
        set_word::<u32>(ch, CH_UNPORTED_AT, unported);
        set_word::<u32>(ch, CH_ROUNDS_AT, rounds);
        set_word::<u32>(ch, CH_MAPS_AT, maps);
        set_word::<u32>(ch, CH_AGGS_AT, counts[4] + counts[5]);
        set_word::<u32>(ch, CH_ALIST_AT, places[4] as u32);
        set_word::<u32>(ch, CH_SAGGS_AT, counts[6] + counts[7]);
        set_word::<u32>(ch, CH_SALIST_AT, places[6] as u32);
        set_word::<u32>(ch, CH_DERIVES_AT, counts[8]);
        set_word::<u32>(ch, CH_DLIST_AT, places[8] as u32);
        if let Some((m, r, why)) = first {
            set_word::<u32>(ch, CH_WHY_AT, why);
            set_word::<i32>(ch, CH_MODULE_AT, m);
            set_word::<u32>(ch, CH_RULE_AT, r);
        }
        (refused, first.map_or(0, |f| f.2))
    };
    let end = word::<u32>(c.read(CHAIN_BLOCK), CH_END_AT) as usize;
    c.seal(CHAIN_BLOCK, end - BODY_AT);
    if refused != 0 {
        c.meter.fault.get_or_insert(crate::Fault::Refused(why));
    }
}

/// Whether the chain at byte `o` (a cold chain) projects a body column away: a variable it binds that its head does not
/// read, or a `_` of a positive atom (a join's column, each of its rows a derivation: `h(x) :- e(x, _)` counted, the
/// *Delta Join Ladder*'s R1). A negation's `_` multiplies nothing.
/// The byte of the head step of the chain at byte `o`: past its steps.
fn head_of(ch: &[u8], o: usize) -> usize {
    let mut head = o + 4 * CHAIN_WORDS;
    for _ in 0..word::<u32>(ch, o + 24) {
        head += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, head + 8) as usize);
    }
    head
}

/// The chain at byte `o`'s map steps.
fn maps_in(ch: &[u8], o: usize) -> u32 {
    let mut s = o + 4 * CHAIN_WORDS;
    let mut n = 0;
    for _ in 0..word::<u32>(ch, o + 24) {
        n += u32::from(word::<u32>(ch, s) == OP_MAP);
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
    }
    n
}

fn projects(ch: &[u8], o: usize) -> bool {
    let steps = word::<u32>(ch, o + 24) as usize;
    let mut s = o + 4 * CHAIN_WORDS;
    let mut head = s;
    for _ in 0..steps {
        head += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, head + 8) as usize);
    }
    let entry = |at: usize| (word::<u32>(ch, at), i64::from(word::<u32>(ch, at + 8)) | i64::from(word::<u32>(ch, at + 12)) << 32);
    let head_arity = word::<u32>(ch, head + 8) as usize;
    let read = |name: i64| (0..head_arity).any(|c| entry(head + 4 * (STEP_WORDS + COL_WORDS * c)) == (TAG_READ, name));
    for _ in 0..steps {
        let (op, arity) = (word::<u32>(ch, s), word::<u32>(ch, s + 8) as usize);
        for c in 0..arity {
            let (tag, name) = entry(s + 4 * (STEP_WORDS + COL_WORDS * c));
            // A function's value is its bound places' (one at most): no projection.
            if (tag == TAG_BIND && !read(name) && op != OP_MAP) || (tag == TAG_WILD && (op == OP_SOURCE || op == OP_JOIN)) {
                return true;
            }
        }
        s += 4 * (STEP_WORDS + COL_WORDS * arity);
    }
    false
}

/// Whether rule item `i`'s head relation is counted: a rule not refused, of the same head, projects (`finish` marks
/// each in its item's third word).
fn counted(ch: &[u8], rules: usize, dir: usize, i: usize) -> bool {
    let flags = |j: usize| word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 8);
    let same = |j: usize| live(ch, j) && item_head(ch, dir, j) == item_head(ch, dir, i);
    live(ch, i) && (0..rules).any(|j| same(j) && flags(j) & ITEM_PROJECTS != 0) && !(0..rules).any(|j| same(j) && flags(j) & ITEM_RECURSIVE != 0)
}

/// An item's flags word (its third): its rule projects a body variable away; its head is recursive (`recursive`); a
/// mark of `recursive`'s walk.
pub const ITEM_PROJECTS: u32 = 1;
pub const ITEM_RECURSIVE: u32 = 2;
pub const ITEM_MARK: u32 = 4;
/// A rule found to negate its own recursive part (`negates_own`), before its refusal is written.
pub const ITEM_NEG: u32 = 8;
/// A rule found to aggregate over its own recursive part (`aggregates_own`, R14), before its refusal is written.
pub const ITEM_AGG_REC: u32 = 16;

/// Rule item `j`'s head relation.
fn item_head(ch: &[u8], dir: usize, j: usize) -> u32 {
    word::<u32>(ch, word::<u32>(ch, dir + 4 * word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j) as usize) as usize + 8)
}

/// Whether rule item `j` is lowered (not refused) into chains.
fn live(ch: &[u8], j: usize) -> bool {
    word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 12) == 0 && word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 4) > 0
}

/// Rule item `j`'s parts' cold chains (R14: its own first chain, then each aggregate's context's and body's first):
/// each one's byte, to `f` until it answers true; whether one did.
fn any_cold(ch: &[u8], dir: usize, j: usize, mut f: impl FnMut(usize) -> bool) -> bool {
    let at = CH_ITEMS_AT + ITEM_BYTES * j;
    let (first, total) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4) as usize);
    let (r0, n) = records(ch, j);
    let parts: usize = (0..n).map(|a| (ar(ch, r0 + AGG_BYTES * a, AR_CCHAINS) + ar(ch, r0 + AGG_BYTES * a, AR_BCHAINS)) as usize).sum();
    let mut c = total - parts;
    if f(word::<u32>(ch, dir + 4 * first) as usize) {
        return true;
    }
    for a in 0..n {
        let g = r0 + AGG_BYTES * a;
        let (cc, bc) = (ar(ch, g, AR_CCHAINS) as usize, ar(ch, g, AR_BCHAINS) as usize);
        if (cc > 0 && f(word::<u32>(ch, dir + 4 * (first + c)) as usize)) || f(word::<u32>(ch, dir + 4 * (first + c + cc)) as usize) {
            return true;
        }
        c += cc + bc;
    }
    false
}

/// Whether the chain at byte `o` reads relation `rel` (a trace step of it).
fn chain_reads(ch: &[u8], o: usize, rel: u32) -> bool {
    let mut s = o + 4 * CHAIN_WORDS;
    for _ in 0..word::<u32>(ch, o + 24) {
        if word::<u32>(ch, s + 4) == rel && word::<u32>(ch, s + 12) & 0xFF == WHERE_TRACE {
            return true;
        }
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
    }
    false
}

/// Whether rule item `j`'s body reads relation `rel` (a trace step of a part's cold chain: its aggregates' bodies and
/// contexts read what it reads).
fn item_reads(ch: &[u8], dir: usize, j: usize, rel: u32) -> bool {
    any_cold(ch, dir, j, |o| chain_reads(ch, o, rel))
}

/// Whether rule item `i` aggregates over its own recursive part (R14): a trace step of an aggregate's context's or
/// body's cold chain whose relation is its head or reaches it.
fn aggregates_own(ch: &mut [u8], rules: usize, dir: usize, i: usize) -> bool {
    let h = item_head(ch, dir, i);
    let (r0, n) = records(ch, i);
    let at = CH_ITEMS_AT + ITEM_BYTES * i;
    let (first, total) = (word::<u32>(ch, at) as usize, word::<u32>(ch, at + 4) as usize);
    let parts: usize = (0..n).map(|a| (ar(ch, r0 + AGG_BYTES * a, AR_CCHAINS) + ar(ch, r0 + AGG_BYTES * a, AR_BCHAINS)) as usize).sum();
    let mut c = total - parts;
    for a in 0..n {
        let g = r0 + AGG_BYTES * a;
        let (cc, bc) = (ar(ch, g, AR_CCHAINS) as usize, ar(ch, g, AR_BCHAINS) as usize);
        // Its context's cold chain (where it has one), then its body's.
        for x in [(cc > 0).then_some(c), Some(c + cc)].into_iter().flatten() {
            let o = word::<u32>(ch, dir + 4 * (first + x)) as usize;
            let mut s = o + 4 * CHAIN_WORDS;
            for _ in 0..word::<u32>(ch, o + 24) {
                let (rel, wh) = (word::<u32>(ch, s + 4), word::<u32>(ch, s + 12));
                if wh & 0xFF == WHERE_TRACE && rel & AGG_REL == 0 && (rel == h || reaches(ch, rules, dir, rel, h)) {
                    return true;
                }
                s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
            }
        }
        c += cc + bc;
    }
    false
}

/// Whether the chain at byte `o`, an aggregate's context's or body's, has a counted head (R14): a context's `C`, and
/// `min` and `max`'s `M` (each projects its rows; `count` and `sum`'s rows are each a binding, which `group` sums).
fn part_counted(ch: &[u8], o: usize) -> bool {
    matches!(word::<u32>(ch, o + 20), WAVE_CONTEXT | WAVE_SINGLE_CONTEXT) || matches!((word::<u32>(ch, head_of(ch, o) + 12) & HEAD_AGG_MASK) >> HEAD_AGG_SHIFT, AGG_MIN | AGG_MAX)
}

/// Whether rule item `i` negates a relation of its own recursive part: a negated trace step of its first chain whose
/// relation is its head or reaches it.
fn negates_own(ch: &mut [u8], rules: usize, dir: usize, i: usize) -> bool {
    let h = item_head(ch, dir, i);
    let o = word::<u32>(ch, dir + 4 * word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * i) as usize) as usize;
    let mut s = o + 4 * CHAIN_WORDS;
    for _ in 0..word::<u32>(ch, o + 24) {
        let (rel, wh) = (word::<u32>(ch, s + 4), word::<u32>(ch, s + 12));
        if wh >> 16 & 1 != 0 && wh & 0xFF == WHERE_TRACE && (rel == h || reaches(ch, rules, dir, rel, h)) {
            return true;
        }
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
    }
    false
}

/// Whether rule item `i`'s head is recursive: the relations its rules read, theirs, and so on, reach it.
fn recursive(ch: &mut [u8], rules: usize, dir: usize, i: usize) -> bool {
    let h = item_head(ch, dir, i);
    reaches(ch, rules, dir, h, h)
}

/// Whether relation `from` reaches relation `to`: `to` is read by `from`'s rules, by the rules of the relations they
/// read, and so on. The items whose heads are reached are marked (`ITEM_MARK`), a pass over the rules at a time until
/// none is new: the program's size, no data's. The marks are cleared again.
fn reaches(ch: &mut [u8], rules: usize, dir: usize, from: u32, to: u32) -> bool {
    let h = from;
    let flag = |ch: &[u8], j: usize| word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 8);
    for j in 0..rules {
        set_word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 8, flag(ch, j) & !ITEM_MARK);
    }
    loop {
        let mut new = false;
        for j in 0..rules {
            if !live(ch, j) || flag(ch, j) & ITEM_MARK != 0 {
                continue;
            }
            let hj = item_head(ch, dir, j);
            if (0..rules).any(|k| live(ch, k) && (item_head(ch, dir, k) == h || flag(ch, k) & ITEM_MARK != 0) && item_reads(ch, dir, k, hj)) {
                set_word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 8, flag(ch, j) | ITEM_MARK);
                new = true;
            }
        }
        if !new {
            break;
        }
    }
    let mut rec = false;
    for j in 0..rules {
        rec |= flag(ch, j) & ITEM_MARK != 0 && item_head(ch, dir, j) == to;
        set_word::<u32>(ch, CH_ITEMS_AT + ITEM_BYTES * j + 8, flag(ch, j) & !ITEM_MARK);
    }
    rec
}

/// Whether the chain at byte `o` (a term) is a round chain: its source, its first step, reads a relation of its head's
/// recursive part (one that reaches the head: the head itself, or another relation of a mutual recursion).
fn round_chain(ch: &mut [u8], rules: usize, dir: usize, o: usize) -> bool {
    let (source, head) = (word::<u32>(ch, o + 4 * CHAIN_WORDS + 4), word::<u32>(ch, o + 8));
    source == head || reaches(ch, rules, dir, source, head)
}

/// The list the chain at byte `o` is in: 0 the single-file chains, 1 the cold chains, 2 the terms, 3 the recheck chains,
/// 4 and 5 the aggregates' contexts' and bodies' chains (a rank's two too, S5), 6 and 7 a single-file rule's
/// aggregates' (R14), 8 the seeded body chains (S4c).
const LISTS: usize = 9;
fn list_of(ch: &[u8], o: usize) -> usize {
    match word::<u32>(ch, o + 20) {
        WAVE_REDERIVE => 8,
        WAVE_SINGLE => 0,
        WAVE_RECHECK => 3,
        WAVE_CONTEXT => 4,
        WAVE_BODY | WAVE_RANK_BODY | WAVE_RANK => 5,
        WAVE_SINGLE_CONTEXT => 6,
        WAVE_SINGLE_BODY | WAVE_SINGLE_RANK_BODY | WAVE_SINGLE_RANK => 7,
        _ if word::<u32>(ch, o + 16) == NONE32 => 1,
        _ => 2,
    }
}

/// Rule item `i`'s module and rule.
fn rule_mr(table: &Table<'_>, p: ChainsP, i: usize) -> (i32, u32) {
    let v = View::chain(table, Some(p.k_rule as u32), ARITY[RULE]).expect("k_rule's state");
    let id = RowId::new(i as u32);
    (Read::get(&v, id, col(0)) as i32, Read::get(&v, id, col(1)) as u32)
}

/// `chains`' phases.
pub const CHAINS_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "names", items: |_| 1, run: names, again: None },
    TwinPhase { name: "count", items: rule_items, run: count, again: None },
    TwinPhase { name: "aggs", items: |_| 1, run: aggs, again: None },
    TwinPhase { name: "measure", items: rule_items, run: measure_rules, again: None },
    TwinPhase { name: "scan", items: |_| 1, run: scan, again: None },
    TwinPhase { name: "place", items: rule_items, run: place, again: None },
    TwinPhase { name: "finish", items: |_| 1, run: finish, again: None },
];

/// The chain block's answer: the chains, the longest's steps (P), the patterns, the refused rules and the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub chains: u32,
    pub longest: u32,
    pub patterns: u32,
    pub refused: u32,
    pub first: Option<(i64, i64, &'static str)>,
    /// The single-file chains, and the chains whose head is no K-form relation.
    pub single: u32,
    pub unported: u32,
    /// The map steps (`CH_MAPS_AT`).
    pub maps: u32,
    /// The seeded body chains (`CH_DERIVES_AT`: a `min` or `max` group's rederive, R14 S4c).
    pub derives: u32,
}

/// The answer a chain block holds.
pub fn answer(ch: &[u8]) -> Answer {
    let why = word::<u32>(ch, CH_WHY_AT);
    Answer {
        chains: word::<u32>(ch, CH_CHAINS_AT),
        longest: word::<u32>(ch, CH_LONGEST_AT),
        patterns: word::<u32>(ch, CH_PATTERNS_AT),
        refused: word::<u32>(ch, CH_REFUSED_AT),
        first: (why != 0).then(|| (i64::from(word::<i32>(ch, CH_MODULE_AT)), i64::from(word::<u32>(ch, CH_RULE_AT)), WHY[why as usize])),
        single: word::<u32>(ch, CH_SINGLE_AT),
        unported: word::<u32>(ch, CH_UNPORTED_AT),
        maps: word::<u32>(ch, CH_MAPS_AT),
        derives: word::<u32>(ch, CH_DERIVES_AT),
    }
}

/// Each pattern of a chain block: its relation, arity and bound columns, and its range's column plus one (R14; 0: none).
pub fn patterns(ch: &[u8]) -> impl Iterator<Item = (u32, u32, u32, u32)> + '_ {
    let (ptable, pcap) = (word::<u32>(ch, CH_PTABLE_AT) as usize, word::<u32>(ch, CH_PCAP_AT) as usize);
    (0..pcap).filter_map(move |e| {
        let (r, am) = (word::<u32>(ch, ptable + 8 * e), word::<u32>(ch, ptable + 8 * e + 4));
        (r != 0).then_some((r, am & 0xFF, am >> 16, am >> 8 & 0xFF))
    })
}

/// The single-file chains, by number.
pub fn singles(ch: &[u8]) -> impl Iterator<Item = u32> + '_ {
    let slist = word::<u32>(ch, CH_SLIST_AT) as usize;
    (0..word::<u32>(ch, CH_SINGLE_AT) as usize).map(move |k| word::<u32>(ch, slist + 4 * k))
}

/// The chains of list `at` (its count's word: `CH_SINGLE_AT`, `CH_COLD_AT`, `CH_TERMS_AT`, `CH_RECHECKS_AT`; its place
/// the next word), by number.
pub fn list(ch: &[u8], at: usize) -> impl Iterator<Item = u32> + '_ {
    let place = word::<u32>(ch, at + 4) as usize;
    (0..word::<u32>(ch, at) as usize).map(move |k| word::<u32>(ch, place + 4 * k))
}

/// Rule item `item`'s aggregate `a`'s record's word at `at` (R14: `AR_*`), read where it lies.
pub fn agg_word(ch: &[u8], item: usize, a: usize, at: usize) -> u32 {
    ar(ch, records(ch, item).0 + AGG_BYTES * a, at)
}

/// Word `at` (`AR_RANK`, `AR_FORM`: S5) of the aggregate whose body chain `x` is (its own, a term, its rank chain or its
/// count chain; the head names the aggregate: `agg_rel`), read where it lies; 0 for any other chain.
pub fn chain_agg_word(ch: &[u8], x: usize, at: usize) -> u32 {
    let o = chain_at(ch, x);
    let head = word::<u32>(ch, o + 8);
    if !matches!(word::<u32>(ch, o + 20), WAVE_BODY | WAVE_SINGLE_BODY | WAVE_RANK_BODY | WAVE_RANK | WAVE_SINGLE_RANK_BODY | WAVE_SINGLE_RANK) || head & AGG_REL == 0 {
        return 0;
    }
    agg_word(ch, word::<u32>(ch, o + 36) as usize, ((head & 0xFF) / AGG_PARTS) as usize, at)
}

/// Its word at `at` set (a test's `cap₀`: `AR_CAP0`, before the planner chooses it).
pub fn set_agg_word(ch: &mut [u8], item: usize, a: usize, at: usize, v: u32) {
    let r = records(ch, item).0 + AGG_BYTES * a;
    set_word::<u32>(ch, r + at, v);
}

/// Rule item `i`'s aggregates' records (R14), each its words to its shared variables' names, those written (two words
/// each).
pub fn records_of(ch: &[u8], i: usize) -> impl Iterator<Item = impl Iterator<Item = u32> + '_> + '_ {
    let (r0, n) = records(ch, i);
    (0..n).map(move |a| {
        let r = r0 + AGG_BYTES * a;
        (0..AR_X / 4 + 2 * ar(ch, r, AR_NX) as usize).map(move |w| word::<u32>(ch, r + 4 * w))
    })
}

/// Chain `x`'s place in a chain block.
pub fn chain_at(ch: &[u8], x: usize) -> usize {
    word::<u32>(ch, word::<u32>(ch, CH_DIR_AT) as usize + 4 * x) as usize
}

/// Rule item `i`'s first chain, its chains, and why it is refused.
pub fn item(ch: &[u8], i: usize) -> (u32, u32, u32) {
    let at = CH_ITEMS_AT + ITEM_BYTES * i;
    (word::<u32>(ch, at), word::<u32>(ch, at + 4), word::<u32>(ch, at + 12))
}

/// The words of the chain at byte `o`: its header, steps and head.
pub fn chain_words_at(ch: &[u8], o: usize) -> impl Iterator<Item = u32> + '_ {
    let steps = word::<u32>(ch, o + 24) as usize;
    let mut s = o + 4 * CHAIN_WORDS;
    for _ in 0..=steps {
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
    }
    (o..s).step_by(4).map(move |at| word::<u32>(ch, at))
}

// ---- plan_order: each line's joins in their priced order (the *Priced Chain Orders* page, §3–§4) -------------------

crate::params! {
    /// `plan_order`'s launch: the K-form relations' heads (as `chains`' own), and a test's seed (0: none; else each
    /// line's joins in an order drawn from it, `drawn_order`, every order held to the same answers).
    pub struct PlanP {
        pub k_rule: u64,
        pub k_step: u64,
        pub k_arg: u64,
        pub k_var: u64,
        pub k_str: u64,
        pub k_num: u64,
        pub k_wild: u64,
        pub k_order: u64,
        pub k_shape: u64,
        pub seed: u64,
        /// 1: the lines `plan_lines` listed due, each in its mode; 0: every line, greedy (searched when its priced
        /// work is a search's).
        pub listed: u64,
    }
}

impl PlanP {
    fn kform(&self) -> ChainsP {
        ChainsP { k_rule: self.k_rule, k_step: self.k_step, k_arg: self.k_arg, k_var: self.k_var, k_str: self.k_str, k_num: self.k_num, k_wild: self.k_wild, k_order: self.k_order, k_shape: self.k_shape }
    }
}

crate::params! {
    /// `plan_lines`' launch: the K-form relations' heads (as `chains`' own), and whether it makes the memo's entries
    /// (1: each its first words, nothing measured or planned).
    pub struct LinesP {
        pub k_rule: u64,
        pub k_step: u64,
        pub k_arg: u64,
        pub k_var: u64,
        pub k_str: u64,
        pub k_num: u64,
        pub k_wild: u64,
        pub k_order: u64,
        pub k_shape: u64,
        pub init: u64,
    }
}

impl LinesP {
    fn kform(&self) -> ChainsP {
        ChainsP { k_rule: self.k_rule, k_step: self.k_step, k_arg: self.k_arg, k_var: self.k_var, k_str: self.k_str, k_num: self.k_num, k_wild: self.k_wild, k_order: self.k_order, k_shape: self.k_shape }
    }
}

/// `plan_order`'s slots past `chains`' own: the relations a wave binds (`wave::rels_block`: each relation's heads), and
/// the memo (the operator's cache, 0686 §6.1).
pub const RELS: usize = R + 3;
pub const MEMO: usize = R + 4;
/// `plan_order`'s scratch: a line's search's subsets (`DP_BYTES` a chain, by its number; sparse, touched only by the
/// lines searched).
pub const SCRATCH: usize = R + 5;

/// The memo: an entry a chain, by its number (`chain_at`'s), `MEMO_ENTRY` bytes from `MEMO_AT`.
pub const MEMO_AT: usize = BODY_AT + 16;
/// An entry: the chosen order's price and key order's (u64s, in the counters' units); its state (`PLANNED_*`); the
/// joins it priced; the order (a byte a place in key order: the joins' places in the order they run, then the rest);
/// each key place's basis (`BASIS_*`, `BASIS_TEST` added for a step priced as a test); each key place's rows priced at.
pub const ME_PRICE: usize = 0;
pub const ME_KEY_PRICE: usize = 8;
pub const ME_STATE: usize = 16;
pub const ME_JOINS: usize = 20;
pub const ME_ORDER: usize = 24;
pub const ME_BASIS: usize = ME_ORDER + MAX_STEPS;
pub const ME_ROWS: usize = ME_BASIS + MAX_STEPS;
/// Then what the line measured: the work it did when it last ran (u64, the counters' units: each step's bindings and
/// the rows its probe walked); whether it is due (`DUE_*`) and its first step's rows when it last ran; each run step's
/// bindings (its head's past the last) and rows walked since `plan_lines` last read them (u32s, added by the frame
/// operators' `scan`); each key place's observed fan-out (u64, the fixed point: the next step's bindings over its
/// own) and the pattern it was observed under (`NO_OBS`: none; `OBS_RANGED` added where its probe was a range's, R14,
/// whose fan-out is its rows in the range).
pub const ME_RAN: usize = ME_ROWS + 4 * MAX_STEPS;
pub const ME_DUE: usize = ME_RAN + 8;
pub const ME_FIRST: usize = ME_DUE + 4;
pub const ME_SEEN: usize = ME_FIRST + 4;
pub const ME_FOUND: usize = ME_SEEN + 4 * MAX_STEPS;
pub const ME_OBS: usize = ME_FOUND + 4 * MAX_STEPS;
pub const ME_OBS_MASK: usize = ME_OBS + 8 * MAX_STEPS;
/// Then the bindings its chosen order's walk ends with (u64, the counters' units: the rows its head is priced to get;
/// S5's choice of a rank's form reads its rank chain's).
pub const ME_BINDS: usize = ME_OBS_MASK + 4 * MAX_STEPS;
/// Then the line's steps in key order (`key_steps`), a row id a word: written where the line is planned or folded, so
/// a kernel's lane reads a step by its key place, not by walking the rule's steps again (O(x·n) a read).
pub const ME_KEYS: usize = ME_BINDS + 8;
/// Then the line's steps' arguments (`set_args`), read by a kernel's lane, not probed for each read: each key step's
/// arity (a byte; `ARGS_NONE`: not held, past `ARG_CELLS` cells) and first cell, then each cell's term's tag (a byte)
/// and value.
/// Laid out as `chains_place` keeps a rule's steps (the UKL's `ch_keep`, from the keys' word): `KEPT_*`.
pub const ARG_CELLS: usize = 128;
pub const ARGS_NONE: u8 = 0xFF;
/// A cell's tag where the step has no argument there.
pub const ARG_NONE: u8 = 0xFE;
pub const KEPT_AR: usize = 4 * MAX_STEPS;
pub const KEPT_AT: usize = KEPT_AR + MAX_STEPS;
pub const KEPT_TAG: usize = KEPT_AT + MAX_STEPS;
pub const KEPT_VAL: usize = KEPT_TAG + ARG_CELLS;
/// Then the head's arguments: its arity (a byte; `ARGS_NONE`: past `MAX_ARITY`), each one's tag and value.
pub const KEPT_HAR: usize = KEPT_VAL + 8 * ARG_CELLS;
pub const KEPT_HTAG: usize = KEPT_HAR + 8;
pub const KEPT_HVAL: usize = KEPT_HTAG + MAX_ARITY;
/// Then each step's kind and relation (words), and whether its relation is one the program derives (a byte, `derived`).
pub const KEPT_KIND: usize = KEPT_HVAL + 8 * MAX_ARITY;
pub const KEPT_REL: usize = KEPT_KIND + 8 * MAX_STEPS;
pub const KEPT_DER: usize = KEPT_REL + 8 * MAX_STEPS;
pub const KEPT_BYTES: usize = KEPT_DER + MAX_STEPS;
pub const ME_AR: usize = ME_KEYS + KEPT_AR;
pub const ME_AT: usize = ME_KEYS + KEPT_AT;
pub const ME_TAG: usize = ME_KEYS + KEPT_TAG;
pub const ME_VAL: usize = ME_KEYS + KEPT_VAL;
pub const MEMO_ENTRY: usize = ME_KEYS + KEPT_BYTES;
const _: () = assert!(
    ME_RAN.is_multiple_of(8) && ME_OBS.is_multiple_of(8) && ME_BINDS.is_multiple_of(8) && MEMO_ENTRY.is_multiple_of(8)
);
/// The memo's header: the due list's length (`plan_lines`' `list`), and the fold list's (`plan_order`'s `patterns`).
/// The due list, a chain's number a word, past the entries (`memo_list_at`); the fold list, a relation's symbol a
/// word, past it (`memo_folds_at`: at most one a pattern).
pub const MH_DUE_AT: usize = BODY_AT;
pub const MH_FOLDS_AT: usize = BODY_AT + 4;
/// And its chains (written by `plan_lines`' `list`, every launch).
pub const MH_CHAINS_AT: usize = BODY_AT + 8;
pub const fn memo_list_at(chains: usize) -> usize {
    MEMO_AT + MEMO_ENTRY * chains
}
pub const fn memo_folds_at(chains: usize) -> usize {
    memo_list_at(chains) + 4 * chains
}
/// A memo's bytes past the block's header for `chains` chains and a patterns' table of `pcap` entries.
pub const fn memo_bytes(chains: usize, pcap: usize) -> usize {
    memo_folds_at(chains) + 4 * pcap - BODY_AT
}

/// A line not due; due greedy (its change's first rows, 0123 §9; its work grown past a search's, 0122 §1); due to be
/// searched (it ran over its price: a search's work while priced under one, 0123 §7, or past 8× its price, 0203 §3).
pub const DUE_NONE: u32 = 0;
pub const DUE_GREEDY: u32 = 1;
pub const DUE_SEARCH: u32 = 2;
/// No fan-out observed at a key place.
pub const NO_OBS: u32 = u32::MAX;
/// An observed fan-out's pattern's mark that its step was a range probe (`WH_RANGE_*`): a range's fan-out is its rows in
/// the range, so it prices only a range's probe.
pub const OBS_RANGED: u32 = 1 << 31;
/// What a search costs, in rows of work (0122 §1's `SEARCH_WORK`): a kept order stands while its work, grown, is
/// under it; an order priced under it is taken greedily (0123 §7).
pub const SEARCH_WORK: u64 = 250;
/// A line past this many times its price is mispriced (0203 §3).
pub const MISPRICED: u64 = 8;
/// The most joins a search takes (a DP over their subsets); past it, greedy.
pub const DP_JOINS: usize = 12;
/// A subset's words in the scratch: its cost and bindings (u64s, the fixed point) and the steps placed (u64); then a
/// word a subset, the one it came from and the join added (`DP_NONE`: the start).
pub const DP_SUBSET: usize = 24;
pub const DP_BACK_AT: usize = DP_SUBSET << DP_JOINS;
/// Then the joins searched, a key place a byte (the UKL's: no lane array indexed by a loop, 0540).
pub const DP_JX_AT: usize = DP_BACK_AT + (4 << DP_JOINS);
pub const DP_BYTES: usize = DP_JX_AT + 16;
pub const DP_NONE: u32 = u32::MAX;

/// An entry's state: not planned (a single-file chain, or a line not yet due); key order, priced and kept; another
/// order, priced cheaper; not priced (a step reads a view or a relation the wave does not bind), key order kept; an
/// order drawn by a test; an order a search found, cheaper than greedy's and key order's.
pub const PLANNED_NONE: u32 = 0;
pub const PLANNED_KEY: u32 = 1;
pub const PLANNED_PRICED: u32 = 2;
pub const PLANNED_UNPRICED: u32 = 3;
pub const PLANNED_DRAWN: u32 = 4;
pub const PLANNED_SEARCHED: u32 = 5;

/// What a step's fan-out was priced by (§4's sequence): a constant's postings (the sketch's exact count); sq / rows of
/// the most selective bound column, the others dividing by their distinct values; nothing bound (a cross product); no
/// statistics (a trace with no layer: its rows, as a scan); a comparison (no estimate: 1); the line's first step.
pub const BASIS_POSTINGS: u8 = 1;
pub const BASIS_SQ: u8 = 2;
pub const BASIS_CROSS: u8 = 3;
pub const BASIS_NO_STATS: u8 = 4;
pub const BASIS_CMP: u8 = 5;
pub const BASIS_FIRST: u8 = 6;
/// Observed: the line's own fan-out at the step, under the same pattern, when it last ran (first in the sequence).
pub const BASIS_OBSERVED: u8 = 7;
pub const BASIS_TEST: u8 = 0x80;

/// One, in the price's fixed point: a fan-out and a binding count are in 1/65536ths.
pub const Q: u64 = 1 << 16;

/// `a * b` in the fixed point, saturating (the UKL's `po_qmul`): exact while both fit 32 bits, else the larger taken
/// to whole units first.
pub const fn qmul(a: u64, b: u64) -> u64 {
    if a <= 0xFFFF_FFFF && b <= 0xFFFF_FFFF {
        return (a * b) >> 16;
    }
    let (x, y) = if a >= b { (a, b) } else { (b, a) };
    (x >> 16).saturating_mul(y)
}

/// The order drawn for chain `chain` from `seed` (a test of the lowering; the UKL's `po_drawn`): key order shuffled,
/// a splitmix64 draw a place.
pub fn drawn_order(seed: u64, chain: u32) -> Order {
    let mut o = key_order();
    let mut x = seed ^ u64::from(chain).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for i in (1..MAX_STEPS).rev() {
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        o.swap(i, (z % (i as u64 + 1)) as usize);
    }
    o
}

/// A line being priced: its rule and its head's relation, its steps in key order, the relations bound, the launch's
/// table, and its memo entry (the memo, its entry's byte: its observed fan-outs).
struct Line<'k, 't> {
    k: &'k Kf<'t>,
    names: &'k [i64; NAMES],
    /// The chain block: the function names' symbols and words (`fn_of`).
    ch: &'k [u8],
    table: &'t Table<'t>,
    rels: &'k [u8],
    memo: &'k [u8],
    e: usize,
    m: i64,
    head: i64,
    recheck: bool,
    /// The chain's part (R14): its steps in key order, as `lower` reads them.
    rv: Rv<'k, 't>,
    n: usize,
    /// The chain's place in the chain block, as lowered (its steps' marks: `own`).
    o: usize,
}

/// A step's price at a place: its probe and its fan-out (both in the fixed point), its basis and its trace's rows.
struct Priced {
    probe: u64,
    fan: u64,
    /// The rows walked a binding: its fan-out, or a join's group's (§5a) fewest, its members' probes added.
    walk: u64,
    basis: u8,
    rows: u64,
    /// Its index's build, when no index answers its probe yet (§5): the rows of the members it is not built in, once.
    build: u64,
}

impl Priced {
    /// The price `price` so far (the fixed point) with this step run over `b` bindings: its probe and fan-out a
    /// binding, its index's build once.
    fn added(&self, price: u64, b: u64) -> u64 {
        price.saturating_add(qmul(b, self.probe.saturating_mul(Q).saturating_add(self.walk))).saturating_add(self.build.saturating_mul(Q))
    }
}

impl Line<'_, '_> {
    fn kind(&self, x: usize) -> i64 {
        self.rv.kind(x)
    }
    fn rel(&self, x: usize) -> i64 {
        self.rv.rel(self.ch, x)
    }
    fn joins(&self, x: usize) -> bool {
        ![self.names[N_CMP], self.names[N_NOT], self.names[N_FN]].contains(&self.kind(x))
    }
    fn arity(&self, x: usize) -> usize {
        self.rv.arity(self.ch, x)
    }
    /// Step `x`'s column `i`: its tag and value (the UKL's `ch_term` of `ch_arg`; an aggregate's step's, `Rv::term`).
    fn term(&self, x: usize, i: usize) -> (u32, i64) {
        self.rv.term(self.ch, x, i)
    }
    /// Whether variable `v` is bound once the steps `placed` ran: a step that joins binds its variables; a recheck's
    /// head binds its own.
    fn bound(&self, v: i64, placed: u64) -> bool {
        if self.recheck && (0..self.rv.head_arity(self.ch)).any(|i| self.rv.head_term(self.ch, i) == (TAG_BIND, v)) {
            return true;
        }
        // Every placed step's variables: a join binds its own; a test (a negation, a comparison) is placed only once
        // its variables are bound; a negated term, placed at the start, binds its change's (the lowering reads them
        // from the change's frame, as a positive term's).
        (0..self.n).any(|y| placed >> y & 1 != 0 && (0..self.arity(y)).any(|i| self.term(y, i) == (TAG_BIND, v)))
    }
    /// Whether the join shape hints of the line's head (`k_shape`, decision 0137; the page's P8) let step `x` run once
    /// the steps `placed` ran. An atom of a hint's relation waits until a literal of its `after` relation has joined,
    /// or its `bound` variable is bound. A wait no other step of the line can meet (no other atom of that relation, no
    /// other atom binding that variable) is not this line's: the hint is its head's, and a rule of it may lack them.
    /// The term's source is placed at the walk's start, so the side that changed is never held back.
    fn admitted(&self, x: usize, placed: u64) -> bool {
        // An aggregate's step that reads an empty group as 0 waits for its shared variables (R14; `lower`'s).
        if self.rv.waits(self.ch, x, placed, |v| self.bound(v, placed)) {
            return false;
        }
        if !self.joins(x) || self.k.v[SHAPE].is_none() {
            return true;
        }
        let rel = self.rel(x);
        let mut ok = true;
        self.k.each2(SHAPE, self.m, self.head, &mut |id| {
            if !ok || self.k.get(SHAPE, id, 2) != rel {
                return;
            }
            let (wait, name) = (self.k.get(SHAPE, id, 3), self.k.get(SHAPE, id, 4));
            let others = |placed_only: bool| {
                (0..self.n).any(|y| {
                    y != x
                        && (!placed_only || placed >> y & 1 != 0)
                        && self.joins(y)
                        && if wait == self.names[N_AFTER] { self.rel(y) == name } else { (0..self.arity(y)).any(|i| self.term(y, i) == (TAG_BIND, name)) }
                })
            };
            let met = if wait == self.names[N_BOUND] { self.bound(name, placed) } else { others(true) };
            let meetable = others(false) || (wait == self.names[N_BOUND] && met);
            ok = met || !meetable;
        });
        ok
    }
    /// Step `x`'s bound columns once `placed` ran (a constant's, a bound variable's): a bit a column; and whether every
    /// variable of it is bound (a test).
    fn cols(&self, x: usize, placed: u64) -> (u32, bool) {
        let (mut mask, mut all) = (0u32, true);
        if self.kind(x) == self.names[N_FN] {
            // A function's call: its bound places, and whether its pattern's are (it then runs: a test, or a map).
            for i in 0..self.arity(x).min(MAX_ARITY) {
                if matches!(self.term(x, i), (TAG_SYM | TAG_NUM, _)) || matches!(self.term(x, i), (TAG_BIND, v) if self.bound(v, placed)) {
                    mask |= 1 << i;
                }
            }
            let ready = fn_step(self.ch, self.rel(x), self.arity(x), |i| self.term(x, i), |v| self.bound(v, placed)).is_some();
            return (mask, ready);
        }
        for i in 0..self.arity(x).min(MAX_ARITY) {
            match self.term(x, i) {
                (TAG_SYM | TAG_NUM, _) => mask |= 1 << i,
                (TAG_BIND, v) if self.bound(v, placed) => mask |= 1 << i,
                (TAG_BIND, _) => all = false,
                _ => {}
            }
        }
        // An aggregate's step is placed as a test once its shared variables are bound (`is_test`'s).
        (mask, self.rv.keyed(self.ch, x, |v| self.bound(v, placed)).unwrap_or(all))
    }
    /// Whether step `x` reads its rule's own recursive part, as the lowering marked it (`WH_OWN`, `mark_ranges`): its step
    /// in the chain as lowered, found by its key (the chain's steps, at most `MAX_STEPS`).
    fn own(&self, x: usize) -> bool {
        let (sk, sj) = self.rv.key(self.ch, x);
        let mut s = self.o + 4 * CHAIN_WORDS;
        for _ in 0..word::<u32>(self.ch, self.o + 24) {
            let (_, _, wh, next) = step_words(self.ch, s);
            if word::<u32>(self.ch, s + 16) == sk as u32 && word::<u32>(self.ch, s + 20) == sj as u32 {
                return wh & WH_OWN != 0;
            }
            s = next;
        }
        false
    }
    /// The comparison that narrows join `x`'s probe to a range once the steps `placed` ran, and the column of `x` it
    /// ranges (R14; the lowering's `range_candidate` as the planner sees it): a comparison not placed, `<`, `<=`, `>` or
    /// `>=`, of a variable `x` binds against a constant or a variable bound already; `x` a trace atom keyed by at most two
    /// columns, not its rule's own recursive part (`own`). The first in key order, as the lowering places tests.
    fn range(&self, x: usize, placed: u64) -> Option<(usize, usize)> {
        // An aggregate's step that reads an empty group as 0 is never ranged (`rangeable`: its `WH_EMPTY`).
        let empty = self.rv.empty(self.ch, x) && self.rv.keyed(self.ch, x, |v| self.bound(v, placed)) == Some(true);
        if !self.joins(x) || empty || self.cols(x, placed).0.count_ones() > 2 || !matches!(self.head(x), Some((Some(_), _))) || self.own(x) {
            return None;
        }
        let new = |v: i64| (!self.bound(v, placed)).then(|| (0..self.arity(x)).find(|&i| self.term(x, i) == (TAG_BIND, v))).flatten();
        let before = |t: (u32, i64)| matches!(t.0, TAG_SYM | TAG_NUM) || (t.0 == TAG_BIND && self.bound(t.1, placed));
        (0..self.n).find_map(|y| {
            let cmp = placed >> y & 1 == 0 && self.kind(y) == self.names[N_CMP] && self.arity(y) == 2 && (2..6).any(|q| self.names[7 + q] != 0 && self.names[7 + q] == self.rel(y));
            if !cmp {
                return None;
            }
            let (a, b) = (self.term(y, 0), self.term(y, 1));
            let at = |t: (u32, i64), o: (u32, i64)| if t.0 == TAG_BIND && before(o) { new(t.1) } else { None };
            at(a, b).or_else(|| at(b, a)).map(|c| (y, c))
        })
    }
    /// Step `x`'s relation's entry among the relations bound: its before and after heads and its arity (`None`: no
    /// entry, or a view).
    fn entry(&self, x: usize) -> Option<(u32, u32, usize)> {
        if view_of(self.names, self.rel(x), self.arity(x)).is_some() {
            return None;
        }
        let sym = self.rel(x) as u32;
        let n = word::<u32>(self.rels, crate::wave::RL_N_AT) as usize;
        let e = (0..n).find(|&e| sym != 0 && crate::wave::rel(self.rels, e, crate::wave::RL_SYM) == sym)?;
        let r = |w: usize| crate::wave::rel(self.rels, e, w);
        Some((r(crate::wave::RL_BEFORE), r(crate::wave::RL_AFTER), r(crate::wave::RL_ARITY) as usize))
    }
    /// The head step `x` is read through (the relations' entry's after state, else its before; `None`: a view, not
    /// priced). A relation the run binds no entry to is empty, as the wave reads it (`wave::rel_find`'s callers): a
    /// relation no edit and no rule has written, as `r` in `!r(5, _)`.
    fn head(&self, x: usize) -> Option<(Option<u32>, usize)> {
        if view_of(self.names, self.rel(x), self.arity(x)).is_some() {
            return None;
        }
        let Some((b, a, arity)) = self.entry(x) else { return Some((None, self.arity(x))) };
        let h = if a != NONE32 { a } else { b };
        Some(((h != NONE32).then_some(h), arity))
    }
    /// Step `x`'s relation's rows now (0: empty, or not priced).
    fn rows(&self, x: usize) -> u64 {
        match self.head(x) {
            Some((Some(h), arity)) => rerail_blocks::layer::State::chain(self.table, Some(h), arity).map_or(0, |st| st.probe_price(&[])),
            _ => 0,
        }
    }
    /// Step `x`'s fan-out observed under the bound columns `mask`, when the line last ran.
    fn observed(&self, x: usize, mask: u32) -> Option<u64> {
        (word::<u32>(self.memo, self.e + ME_OBS_MASK + 4 * x) == mask).then(|| word::<u64>(self.memo, self.e + ME_OBS + 8 * x))
    }
    /// Step `x`'s price once `placed` ran (`priced`), a join's group's (§5a) walk its fewest: the join's and each
    /// member's fan-out before the group by the sketches (observed fan-outs are the group's), each member's probe added.
    /// A member: a trace atom with rows and no free column, not placed, whose variables are all bound once `x` runs,
    /// holding every variable `x` binds, a column of it bound before `x`; `x` a trace atom with no free column.
    fn price(&self, x: usize, placed: u64) -> Option<Priced> {
        let mut p = self.priced(x, placed, true)?;
        let after = placed | 1 << x;
        let free = |y: usize| (0..self.arity(y)).any(|i| self.term(y, i).0 == TAG_WILD);
        if !self.joins(x) || self.cols(x, placed).1 || free(x) {
            return Some(p);
        }
        let new = |v: i64| !self.bound(v, placed);
        let holds = |y: usize, v: i64| (0..self.arity(y)).any(|j| self.term(y, j) == (TAG_BIND, v));
        let (mut fewest, mut probes, mut any) = (u64::MAX, 0u64, false);
        for y in 0..self.n {
            if y == x || placed >> y & 1 != 0 || !self.joins(y) || free(y) || !matches!(self.head(y), Some((Some(_), _))) || !self.cols(y, after).1 || self.cols(y, placed).0 == 0 {
                continue;
            }
            if (0..self.arity(x)).any(|i| matches!(self.term(x, i), (TAG_BIND, v) if new(v) && !holds(y, v))) {
                continue;
            }
            let q = self.priced(y, placed, false)?;
            (fewest, probes, any) = (fewest.min(q.fan), probes.saturating_add(q.probe), true);
        }
        if any {
            p.walk = self.priced(x, placed, false)?.fan.min(fewest).saturating_add(probes.saturating_mul(Q));
        }
        Some(p)
    }

    /// Step `x`'s price once `placed` ran (§4): its probe by its bound columns (`State::probe_price`), its fan-out by
    /// the first rule of the sequence that applies (an observed one only with `seen`), at most one for a test. `None`:
    /// not priced.
    fn priced(&self, x: usize, placed: u64, seen: bool) -> Option<Priced> {
        if !self.joins(x) && reads_none(self.names, self.kind(x)) {
            // A comparison reads no relation (it has no entry among the relations bound): fan-out one, or what it
            // passed.
            let (fan, basis) = self.observed(x, self.cols(x, placed).0).filter(|_| seen).map_or((Q, BASIS_CMP), |f| (f.min(Q), BASIS_OBSERVED));
            return Some(Priced { probe: 0, fan, walk: fan, basis: basis | BASIS_TEST, rows: 0, build: 0 });
        }
        let (h, arity) = self.head(x)?;
        let st = rerail_blocks::layer::State::chain(self.table, h, arity).expect("a bound relation's state, its layers reached by reference");
        let (mask, test) = self.cols(x, placed);
        // A range probe (R14): its index the order on its key then its range's column; the rows in the range walked
        // alone, its comparison's pass rate where observed (as the comparison is priced), all of them otherwise; its own
        // fan-out observed as a range's (`OBS_RANGED`).
        let range = self.range(x, placed);
        let om = mask | if range.is_some() { OBS_RANGED } else { 0 };
        let mut cols = [0u16; MAX_ARITY];
        let mut nc = 0;
        for i in 0..arity.min(MAX_ARITY) {
            if mask >> i & 1 != 0 {
                cols[nc] = i as u16;
                nc += 1;
            }
        }
        let rows = st.probe_price(&[]);
        let mut keyed = cols;
        if let Some((_, c)) = range {
            keyed[nc] = c as u16;
        }
        // Its probe as its index answers it once built, and the build (§5: an index a chosen order needs is built
        // before the order runs).
        let (probe, build) = st.probe_built(&keyed[..nc + usize::from(range.is_some())]);
        if !self.joins(x) {
            // A negation probes; it binds nothing: fan-out one, or what it passed.
            let (fan, basis) = self.observed(x, mask).filter(|_| seen).map_or((Q, BASIS_CMP), |f| (f.min(Q), BASIS_OBSERVED));
            return Some(Priced { probe, fan, walk: fan, basis: basis | BASIS_TEST, rows, build });
        }
        let (mut fan, mut basis) = (rows.saturating_mul(Q), BASIS_CROSS);
        if let Some(f) = self.observed(x, om).filter(|_| seen) {
            (fan, basis) = (f, BASIS_OBSERVED);
        } else if mask != 0 {
            // The most selective bound column's estimate, then each other's distinct values dividing it.
            let mut best: Option<(u64, u8, usize)> = None;
            for (i, &c) in cols.iter().enumerate().take(nc) {
                let c = c as usize;
                let (tag, v) = self.term(x, c);
                let exact = matches!(tag, TAG_SYM | TAG_NUM).then(|| st.count(c, v)).flatten();
                let r = st.reading(c);
                let (est, b) = match exact {
                    Some(k) => (k.saturating_mul(Q), BASIS_POSTINGS),
                    None if r.rows == 0 => (rows.saturating_mul(Q), BASIS_NO_STATS),
                    None => (r.sq.saturating_mul(Q) / r.rows, BASIS_SQ),
                };
                if best.is_none_or(|(e, _, _)| est < e) {
                    best = Some((est, b, i));
                }
            }
            let (est, b, at) = best.expect("a bound column");
            fan = est;
            basis = b;
            for (i, &c) in cols.iter().enumerate().take(nc) {
                if i != at {
                    fan /= st.reading(c as usize).ndv.max(1);
                }
            }
        }
        if test {
            fan = fan.min(Q);
            basis |= BASIS_TEST;
        }
        let rate = range.filter(|_| seen).and_then(|(y, _)| self.observed(y, self.cols(y, placed | 1 << x).0)).map_or(Q, |f| f.min(Q));
        Some(Priced { probe, fan, walk: qmul(fan, rate), basis, rows, build })
    }
}

/// A walk's answer: its price (`Q` a row: orders are compared before it is rounded to rows), the order, its joins, each key place's basis and rows, and its cross products (joins
/// placed with no column bound).
type Walked = (u64, Order, usize, [u8; MAX_STEPS], [u64; MAX_STEPS], u32, u64);

/// Whether walk `a` is cheaper than `b`: fewer cross products, then a lower price. A cross product reads its relation
/// whole, so its work grows with the state, and a keyed probe's does not (0137: joins that share a bound column before
/// a cross product); a price is the state's now, and two orders priced alike at one size are not alike at twice it.
fn cheaper(a: &Walked, b: &Walked) -> bool {
    (a.5, a.0) < (b.5, b.0)
}

/// How a walk picks its next join: key order's first left; the cheapest a binding (joins that share a bound column
/// before a cross product, 0137); the first left in a given order (a search's).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Key,
    Greedy,
    Given,
}

/// Line `l`'s steps run in an order picked by `mode` (`given` the order a `Pick::Given` walk takes), from the steps
/// `placed` at its start: its price, the joins in the order chosen, each key place's basis and rows, its cross
/// products, and the bindings it ends with (the fixed point). `None`: a step not priced.
fn walk(l: &Line<'_, '_>, mut placed: u64, mode: Pick, given: &Order) -> Option<Walked> {
    let (mut price, mut b) = (0u64, Q);
    let (mut order, mut joins) = (key_order(), 0usize);
    let (mut basis, mut rows, mut crosses) = ([0u8; MAX_STEPS], [0u64; MAX_STEPS], 0u32);
    let full = if l.n == 64 { u64::MAX } else { (1u64 << l.n) - 1 };
    while placed != full {
        // The tests first, in key order: every step whose variables are all bound, and its hints met.
        let mut tested = false;
        for x in 0..l.n {
            if placed >> x & 1 != 0 || !l.cols(x, placed).1 || !l.admitted(x, placed) {
                continue;
            }
            let p = l.price(x, placed)?;
            price = p.added(price, b);
            b = qmul(b, p.fan);
            (basis[x], rows[x]) = (p.basis, p.rows);
            placed |= 1 << x;
            tested = true;
        }
        if tested {
            continue;
        }
        // The next join: key order's first left, the cheapest a binding (ties to key order), or the given order's
        // first left; among the joins its hints admit, else (hints that wait on each other) among them all.
        let mut pick: Option<(usize, Priced, bool)> = None;
        let any = (0..l.n).any(|x| placed >> x & 1 == 0 && l.joins(x) && l.admitted(x, placed));
        let candidates = (0..MAX_STEPS).map(|y| if mode == Pick::Given { given[y] as usize } else { y });
        for x in candidates.filter(|&x| x < l.n && placed >> x & 1 == 0 && l.joins(x) && (!any || l.admitted(x, placed))) {
            let p = l.price(x, placed)?;
            let shares = l.cols(x, placed).0 != 0;
            let better = match &pick {
                None => true,
                Some(_) if mode != Pick::Greedy => false,
                Some((_, q, s)) => (shares && !s) || (shares == *s && p.probe.saturating_mul(Q).saturating_add(p.fan) < q.probe.saturating_mul(Q).saturating_add(q.fan)),
            };
            if better {
                pick = Some((x, p, shares));
            }
        }
        let (x, p, shares) = pick?;
        crosses += u32::from(!shares);
        price = p.added(price, b);
        b = qmul(b, p.fan);
        (basis[x], rows[x]) = (p.basis, p.rows);
        placed |= 1 << x;
        order[joins] = x as u8;
        joins += 1;
    }
    // The rest of the places after the joins, in key order (`lower` reads the joins' alone).
    let mut at = joins;
    for x in 0..MAX_STEPS {
        if !order[..joins].contains(&(x as u8)) {
            order[at] = x as u8;
            at += 1;
        }
    }
    Some((price, order, joins, basis, rows, crosses, b))
}

/// Line `l`'s tests closed over the steps `placed` (every step not placed whose variables are all bound and whose hints
/// are met, in key order, until none is left), from the price and bindings so far: the steps placed, the price and the
/// bindings.
fn close(l: &Line<'_, '_>, mut placed: u64, mut price: u64, mut b: u64) -> Option<(u64, u64, u64)> {
    loop {
        let mut tested = false;
        for x in 0..l.n {
            if placed >> x & 1 != 0 || !l.cols(x, placed).1 || !l.admitted(x, placed) {
                continue;
            }
            let p = l.price(x, placed)?;
            price = p.added(price, b);
            b = qmul(b, p.fan);
            placed |= 1 << x;
            tested = true;
        }
        if !tested {
            return Some((placed, price, b));
        }
    }
}

/// The search (0123 §7's, a DP over subsets): line `l`'s joins left at its start `start` (at most `DP_JOINS`), each
/// subset of them placed at its cheapest, a join added to it at a time (its tests closed after it; joins that share a
/// bound column before a cross product, 0137), in the scratch `sc` from byte `at`. The cheapest order of all of them
/// (the joins in the order they run, then the rest of the places in key order). `None`: too many joins, too few, or
/// a step not priced.
fn search(l: &Line<'_, '_>, start: u64, sc: &mut [u8], at: usize) -> Option<Order> {
    let (mut jx, mut jn) = ([0usize; DP_JOINS], 0usize);
    for x in (0..l.n).filter(|&x| start >> x & 1 == 0 && l.joins(x)) {
        if jn == DP_JOINS {
            return None;
        }
        jx[jn] = x;
        jn += 1;
    }
    if jn < 2 {
        return None;
    }
    let subset = |placed: u64| (0..jn).filter(|&i| placed >> jx[i] & 1 != 0).fold(0usize, |s, i| s | 1 << i);
    let (s_at, back_at) = (|s: usize| at + DP_SUBSET * s, |s: usize| at + DP_BACK_AT + 4 * s);
    let subsets = 1usize << jn;
    for s in 0..subsets {
        set_word::<u64>(sc, s_at(s), u64::MAX);
    }
    let (p0, c0, b0) = close(l, start, 0, Q)?;
    let first = subset(p0);
    set_word::<u64>(sc, s_at(first), c0);
    set_word::<u64>(sc, s_at(first) + 8, b0);
    set_word::<u64>(sc, s_at(first) + 16, p0);
    set_word::<u32>(sc, back_at(first), DP_NONE);
    // A subset's successors are its supersets: in increasing order, each is reached before it is left.
    for s in first..subsets {
        let cost = word::<u64>(sc, s_at(s));
        if cost == u64::MAX {
            continue;
        }
        let (b, placed) = (word::<u64>(sc, s_at(s) + 8), word::<u64>(sc, s_at(s) + 16));
        // The joins left that the hints admit, else (hints that wait on each other) them all.
        let free = |i: &usize| s >> i & 1 == 0 && placed >> jx[*i] & 1 == 0;
        let any = (0..jn).filter(free).any(|i| l.admitted(jx[i], placed));
        let left = |i: &usize| free(i) && (!any || l.admitted(jx[*i], placed));
        let any_shares = (0..jn).filter(left).any(|i| l.cols(jx[i], placed).0 != 0);
        for i in (0..jn).filter(left) {
            let x = jx[i];
            if any_shares && l.cols(x, placed).0 == 0 {
                continue;
            }
            let p = l.price(x, placed)?;
            let c = p.added(cost, b);
            let (np, c, nb) = close(l, placed | 1 << x, c, qmul(b, p.fan))?;
            let ns = subset(np);
            if c < word::<u64>(sc, s_at(ns)) {
                set_word::<u64>(sc, s_at(ns), c);
                set_word::<u64>(sc, s_at(ns) + 8, nb);
                set_word::<u64>(sc, s_at(ns) + 16, np);
                set_word::<u32>(sc, back_at(ns), (s as u32) | (i as u32) << 16);
            }
        }
    }
    let full = subsets - 1;
    if word::<u64>(sc, s_at(full)) == u64::MAX {
        return None;
    }
    // The joins back from the whole set to the start, then in the order they run.
    let (mut seq, mut k, mut s) = ([0u8; DP_JOINS], 0usize, full);
    while word::<u32>(sc, back_at(s)) != DP_NONE {
        let bk = word::<u32>(sc, back_at(s));
        seq[k] = jx[(bk >> 16) as usize] as u8;
        k += 1;
        s = (bk & 0xFFFF) as usize;
    }
    let mut order = key_order();
    for (y, x) in seq[..k].iter().rev().enumerate() {
        order[y] = *x;
    }
    let mut y = k;
    for x in 0..MAX_STEPS as u8 {
        if !seq[..k].contains(&x) {
            order[y] = x;
            y += 1;
        }
    }
    Some(order)
}

/// `plan_order`'s items: every chain, or the lines `plan_lines` listed due.
fn plan_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let p = <PlanP as crate::Params>::read(c.params);
    if p.listed != 0 {
        return word::<u32>(c.read(MEMO), MH_DUE_AT);
    }
    word::<u32>(c.read(CHAIN_BLOCK), CH_CHAINS_AT)
}

/// `order`: a lane a chain. A cross-file chain's (a cold chain's, a term's, a recheck's) joins priced in key order and
/// greedily (§4); the cheaper kept, key order on a tie; the entry written; the chain rewritten in place through
/// `lower`. Under a test's seed, an order drawn instead.
fn plan_order(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = <PlanP as crate::Params>::read(c.params);
    let table = c.table;
    let k = Kf::of(table, &p.kform());
    let ([rels], [ch, memo, sc]) = c.views([RELS], [CHAIN_BLOCK, MEMO, SCRATCH]);
    let names = names_of(ch);
    let chains = word::<u32>(ch, CH_CHAINS_AT) as usize;
    for i in tile.items() {
        let x = if p.listed != 0 { word::<u32>(memo, memo_list_at(chains) + 4 * i) as usize } else { i };
        let o = chain_at(ch, x);
        let w = |i: usize| word::<u32>(ch, o + 4 * i);
        let (m, term_at, wave, it, cn) = (w(0) as i32 as i64, w(4), w(5), w(9) as usize, w(10));
        let e = MEMO_AT + MEMO_ENTRY * x;
        let due = word::<u32>(memo, e + ME_DUE);
        set_word::<u32>(memo, e + ME_DUE, DUE_NONE);
        if !planned(wave) || item(ch, it).2 != 0 {
            set_word::<u32>(memo, e + ME_STATE, PLANNED_NONE);
            continue;
        }
        let Some(rv) = Rv::of(&k, &names, ch, it, cn) else { continue };
        let n = rv.n;
        set_keys(memo, e, &rv);
        set_args(ch, &rv, memo, e);
        let start = if term_at == NONE32 { 0 } else { 1u64 << term_at };
        let (state, order, kp, price, joins, basis, rows, binds) = {
            let head = rv.head_rel(ch);
            let line = Line { k: &k, names: &names, ch: &*ch, table, rels, memo: &*memo, e, m, head, recheck: wave == WAVE_RECHECK, rv, n, o };
            let first = u64::from(word::<u32>(memo, e + ME_FIRST)).max(1);
            if p.seed != 0 {
                (PLANNED_DRAWN, drawn_order(p.seed, x as u32), 0, 0, 0, [0u8; MAX_STEPS], [0u64; MAX_STEPS], 0)
            } else {
                let ko = key_order();
                match (walk(&line, start, Pick::Key, &ko), walk(&line, start, Pick::Greedy, &ko)) {
                    (Some(key), Some(g)) => {
                        // Greedy first (0123 §7): searched only when due to be, or priced at a search's work.
                        let mut best = if cheaper(&g, &key) { (PLANNED_PRICED, g) } else { (PLANNED_KEY, key) };
                        if due == DUE_SEARCH || (g.0 >> 16).saturating_mul(first) >= SEARCH_WORK {
                            let found = search(&line, start, sc, BODY_AT + DP_BYTES * x).and_then(|o| walk(&line, start, Pick::Given, &o));
                            if let Some(d) = found.filter(|d| cheaper(d, &best.1)) {
                                best = (PLANNED_SEARCHED, d);
                            }
                        }
                        let (s, b) = best;
                        (s, b.1, key.0 >> 16, b.0 >> 16, b.2, b.3, b.4, b.6 >> 16)
                    }
                    _ => (PLANNED_UNPRICED, key_order(), 0, 0, 0, [0u8; MAX_STEPS], [0u64; MAX_STEPS], 0),
                }
            }
        };
        set_word::<u64>(memo, e + ME_PRICE, price);
        set_word::<u64>(memo, e + ME_KEY_PRICE, kp);
        set_word::<u64>(memo, e + ME_BINDS, binds);
        set_word::<u32>(memo, e + ME_STATE, state);
        set_word::<u32>(memo, e + ME_JOINS, joins as u32);
        for y in 0..MAX_STEPS {
            memo[e + ME_ORDER + y] = order[y];
            memo[e + ME_BASIS + y] = basis[y];
            set_word::<u32>(memo, e + ME_ROWS + 4 * y, rows[y].min(u64::from(u32::MAX)) as u32);
        }
        // The chain rewritten where it lies: its size its rule's, whatever the order (one lowering).
        let mut ord = [0u8; MAX_STEPS];
        ord.copy_from_slice(&memo[e + ME_ORDER..e + ME_ORDER + MAX_STEPS]);
        // An order that would not lower (none does, P1) keeps key order. What `finish` wrote on it kept: its port (word
        // 11) and its head's mark that its relation is counted (the head past the steps, where it was: the steps the
        // same, reordered).
        let (port, head) = (word::<u32>(ch, o + 44), head_of(ch, o));
        let counted = word::<u32>(ch, head + 12) & COUNTED;
        if lower(&k, &names, it, cn, ch, o, Some(&ord)) != 0 {
            lower(&k, &names, it, cn, ch, o, None);
            set_word::<u32>(memo, e + ME_STATE, PLANNED_UNPRICED);
        }
        set_word::<u32>(ch, o + 44, port);
        set_word::<u32>(ch, head + 12, word::<u32>(ch, head + 12) | counted);
    }
}

/// `patterns`: one item (§5). The patterns' table rebuilt from the chains as planned: emptied, then every rule's
/// chains' patterns inserted (`insert_patterns`, `finish`'s), so a pattern no line reads any more is gone and a
/// reordered line's new one is in it. Then each relation bound whose state a pattern of it finds unserved (a member no
/// index answers it by: `State::serves`) listed for its whole fold, by symbol (`memo_folds_at`; `MH_FOLDS_AT` its
/// count): the fold builds the table's patterns (`trace::spec`), before the wave reads the reordered chain.
fn plan_patterns(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let table = c.table;
    let ([rels], [ch, memo]) = c.views([RELS], [CHAIN_BLOCK, MEMO]);
    choose_forms(ch, memo);
    let (ptable, pcap) = (word::<u32>(ch, CH_PTABLE_AT) as usize, word::<u32>(ch, CH_PCAP_AT) as usize);
    for e in 0..pcap {
        set_word::<u32>(ch, ptable + 8 * e, 0);
        set_word::<u32>(ch, ptable + 8 * e + 4, 0);
    }
    let rules = word::<u32>(ch, CH_RULES_AT) as usize;
    let n = insert_patterns(ch, rules);
    set_word::<u32>(ch, CH_PATTERNS_AT, n);
    // The widest frame: a planned line's order can add a frame column key order did not (a join where key order had a
    // test), so the wave's stride is its widest chain's again, the planned lines' widths among them.
    let chains = word::<u32>(ch, CH_CHAINS_AT) as usize;
    let mut widest = word::<u32>(ch, CH_WIDEST_AT);
    for x in (0..chains).filter(|&x| word::<u32>(memo, MEMO_AT + MEMO_ENTRY * x + ME_STATE) != PLANNED_NONE) {
        widest = widest.max(word::<u32>(ch, chain_at(ch, x) + 28));
    }
    set_word::<u32>(ch, CH_WIDEST_AT, widest);
    let at = memo_folds_at(chains);
    let mut folds = 0usize;
    for q in 0..word::<u32>(rels, crate::wave::RL_N_AT) as usize {
        let r = |w: usize| crate::wave::rel(rels, q, w);
        let (sym, h) = (r(crate::wave::RL_SYM), if r(crate::wave::RL_AFTER) != NONE32 { r(crate::wave::RL_AFTER) } else { r(crate::wave::RL_BEFORE) });
        if sym == 0 || h == NONE32 {
            continue;
        }
        let st = rerail_blocks::layer::State::chain(table, Some(h), r(crate::wave::RL_ARITY) as usize).expect("a bound relation's state, its layers reached by reference");
        let unserved = patterns(ch).any(|(rel, _, mask, range)| {
            let mut cols = [0u16; MAX_ARITY + 1];
            let mut nc = 0;
            for i in (0..MAX_ARITY).filter(|&i| mask >> i & 1 != 0) {
                cols[nc] = i as u16;
                nc += 1;
            }
            if range != 0 {
                cols[nc] = (range - 1) as u16;
                nc += 1;
            }
            rel == sym && !st.serves(&cols[..nc])
        });
        if unserved {
            set_word::<u32>(memo, at + 4 * folds, sym);
            folds += 1;
        }
    }
    set_word::<u32>(memo, MH_FOLDS_AT, folds as u32);
}

/// Each cross-file rank's cold run's form (S5; the *Incremental Primitives* page, "S5, in detail": the choice), once
/// `order` priced every line: its range form's price, its own cold body chain's line (`C`'s `c` rows, each walking its
/// range), against its rank form's, its rank chain's line (`k` bindings), their fold (k log k) and a binary search of
/// `K` a context row (c log k). The rank form where it is cheaper, else the range form (the shape before S5): written
/// in its record (`AR_FORM`). A rank whose lines are not both priced (a test's drawn orders, a line not priced, a
/// listed run that priced neither yet) keeps its form. A walk of the chains, each a rank's own cold body chain at most
/// once: O(chains).
fn choose_forms(ch: &mut [u8], memo: &[u8]) {
    let priced = |x: usize| matches!(word::<u32>(memo, MEMO_AT + MEMO_ENTRY * x + ME_STATE), PLANNED_KEY | PLANNED_PRICED | PLANNED_SEARCHED);
    for x in 0..word::<u32>(ch, CH_CHAINS_AT) as usize {
        let o = chain_at(ch, x);
        let head = word::<u32>(ch, o + 8);
        if word::<u32>(ch, o + 20) != WAVE_BODY || word::<u32>(ch, o + 16) != NONE32 || head & AGG_REL == 0 {
            continue;
        }
        let (item, a) = (word::<u32>(ch, o + 36) as usize, ((head & 0xFF) / AGG_PARTS) as usize);
        if agg_word(ch, item, a, AR_RANK) & RK_CODE_MASK == 0 {
            continue;
        }
        // The rank chain: the body's last but one (`Rv::of`'s `FORM_K`), its chains in a row from the cold chain.
        let xr = x + agg_word(ch, item, a, AR_BCHAINS) as usize - 2;
        if !priced(x) || !priced(xr) {
            continue;
        }
        let (e, er) = (MEMO_AT + MEMO_ENTRY * x, MEMO_AT + MEMO_ENTRY * xr);
        let range = word::<u64>(memo, e + ME_PRICE);
        let cr = u64::from(word::<u32>(memo, e + ME_ROWS));
        let k = word::<u64>(memo, er + ME_BINDS).max(1);
        let lg = u64::from(64 - k.leading_zeros());
        let rank = word::<u64>(memo, er + ME_PRICE).saturating_add(k.saturating_mul(lg)).saturating_add(cr.saturating_mul(lg));
        set_agg_word(ch, item, a, AR_FORM, if rank < range { FORM_RANK } else { 0 });
    }
}

pub const PLAN_ORDER_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "order", items: plan_items, run: plan_order, again: None },
    TwinPhase { name: "patterns", items: |_| 1, run: plan_patterns, again: None },
];

// ---- plan_lines: each line's measures folded, and the lines due listed (the *Priced Chain Orders* page, §3) ---------

/// `fold`: a line an item. With `init`, its entry's first words (key order, nothing measured). Else what it measured
/// since it was last read (the frame operators' counts a run step): its work, its first step's bindings, and each
/// step's fan-out at its key place under the pattern it ran with, the counts read again from none; a line that did
/// nothing observes nothing (0122 §1). Then whether it is due, and how: a line not yet planned when its change has
/// rows (a term's source changed; another line, a relation it joins has rows: 0123 §9); a planned one that ran past
/// its price (a search's work priced under one, 0123 §7; 8× its price, 0203 §3) to be searched; one whose work grown
/// by its relations' growth since it was priced passed a search's (0122 §1), greedy.
fn plan_fold(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = <LinesP as crate::Params>::read(c.params);
    let table = c.table;
    let k = Kf::of(table, &p.kform());
    let ([rels, ch], [memo]) = c.views([RELS, CHAIN_BLOCK], [MEMO]);
    let names = names_of(ch);
    for x in tile.items() {
        let e = MEMO_AT + MEMO_ENTRY * x;
        if p.init != 0 {
            for (at, v) in [(ME_PRICE, 0u64), (ME_KEY_PRICE, 0), (ME_RAN, 0)] {
                set_word::<u64>(memo, e + at, v);
            }
            for (at, v) in [(ME_STATE, PLANNED_NONE), (ME_JOINS, 0), (ME_DUE, DUE_NONE), (ME_FIRST, 0)] {
                set_word::<u32>(memo, e + at, v);
            }
            for y in 0..MAX_STEPS {
                memo[e + ME_ORDER + y] = y as u8;
                memo[e + ME_BASIS + y] = 0;
                for at in [ME_ROWS, ME_SEEN, ME_FOUND] {
                    set_word::<u32>(memo, e + at + 4 * y, 0);
                }
                set_word::<u64>(memo, e + ME_OBS + 8 * y, 0);
                set_word::<u32>(memo, e + ME_OBS_MASK + 4 * y, NO_OBS);
            }
            continue;
        }
        set_word::<u32>(memo, e + ME_DUE, DUE_NONE);
        let o = chain_at(ch, x);
        let w = |i: usize| word::<u32>(ch, o + 4 * i);
        let (m, term_at, wave, it, steps, cn) = (w(0) as i32 as i64, w(4), w(5), w(9) as usize, w(6) as usize, w(10));
        if !planned(wave) || item(ch, it).2 != 0 {
            continue;
        }
        let Some(rv) = Rv::of(&k, &names, ch, it, cn) else { continue };
        let n = rv.n;
        set_keys(memo, e, &rv);
        set_args(ch, &rv, memo, e);
        // The counts, folded: each run step's key place found by its key.
        let (mut ran, mut s) = (0u64, o + 4 * CHAIN_WORDS);
        // A step's matches are the bindings of the next (its head's past the last); its first step's rows (a term's
        // change, a recheck's candidates, a cold chain's first relation) the second's.
        let seen = |memo: &[u8], q: usize| if q < MAX_STEPS { u64::from(word::<u32>(memo, e + ME_SEEN + 4 * q)) } else { 0 };
        let (ran_now, first) = (seen(memo, 0) != 0, seen(memo, 1));
        for q in 0..steps.min(MAX_STEPS) {
            let (sn, fd) = (seen(memo, q), u64::from(word::<u32>(memo, e + ME_FOUND + 4 * q)));
            if sn > 0 {
                ran = ran.saturating_add(sn + fd);
                let ranged = if word::<u32>(ch, s + 12) & WH_RANGE_MASK != 0 { OBS_RANGED } else { 0 };
                let (sk, sj, pattern) = (word::<u32>(ch, s + 16), word::<u32>(ch, s + 20), word::<u32>(ch, s + 28) | ranged);
                if let Some(kp) = (0..n).find(|&y| rv.key(ch, y) == (i64::from(sk as i32), i64::from(sj as i32))) {
                    set_word::<u64>(memo, e + ME_OBS + 8 * kp, seen(memo, q + 1).saturating_mul(Q) / sn);
                    set_word::<u32>(memo, e + ME_OBS_MASK + 4 * kp, pattern);
                }
            }
            s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(ch, s + 8) as usize);
        }
        for q in 0..(steps + 1).min(MAX_STEPS) {
            set_word::<u32>(memo, e + ME_SEEN + 4 * q, 0);
            set_word::<u32>(memo, e + ME_FOUND + 4 * q, 0);
        }
        if ran_now {
            set_word::<u32>(memo, e + ME_FIRST, first as u32);
            set_word::<u64>(memo, e + ME_RAN, ran);
        }
        let head = rv.head_rel(ch);
        let line = Line { k: &k, names: &names, ch, table, rels, memo: &*memo, e, m, head, recheck: wave == WAVE_RECHECK, rv, n, o };
        let state = word::<u32>(memo, e + ME_STATE);
        let due = if state == PLANNED_NONE {
            // Planned once its change has rows, or a relation it joins has: a plan runs at a step's end, for the next,
            // so a term whose change comes first at an edit runs priced (a line over empty relations walks nothing,
            // and is priced again as they fill: `doubled`).
            let changed = term_at != NONE32 && line.entry(term_at as usize).is_some_and(|(b, a, _)| a != NONE32 && a != b);
            let filled = (0..n).any(|y| y as u32 != term_at && line.joins(y) && line.rows(y) > 0);
            if changed || filled { DUE_GREEDY } else { DUE_NONE }
        } else if state == PLANNED_DRAWN {
            DUE_NONE
        } else {
            // Its work when it last ran (one that did nothing, one row: an order kept from an empty input is planned
            // once it fills), grown; held to its price only when it ran since (0123 §7: until a line runs again, a new
            // plan is not held to its old work). And priced again once a relation its order was priced over (a key
            // place with a basis) has doubled since: its price was made over half the rows. The line's next run is
            // driven by its change, which its work when it last ran does not bound (a recheck that has not run yet: its
            // candidates are the next edit's removals). A relation doubles a logarithm of its rows' times, so the
            // prices are paid for by the rows that doubled it.
            let (ran, price) = (word::<u64>(memo, e + ME_RAN), word::<u64>(memo, e + ME_PRICE));
            let priced = price.saturating_mul(u64::from(word::<u32>(memo, e + ME_FIRST)).max(1));
            let mut grown = ran.max(1);
            for y in (0..n).filter(|&y| line.joins(y)) {
                let then = u64::from(word::<u32>(memo, e + ME_ROWS + 4 * y));
                let now = line.rows(y);
                if then > 0 && now > then {
                    grown = grown.saturating_mul(now) / then;
                }
            }
            let doubled = ran == 0 && (0..n).filter(|&y| line.joins(y) && memo[e + ME_BASIS + y] != 0).any(|y| line.rows(y) >= 2 * u64::from(word::<u32>(memo, e + ME_ROWS + 4 * y)).max(1));
            if ran_now && ((priced < SEARCH_WORK && ran >= SEARCH_WORK) || ran > MISPRICED.saturating_mul(priced)) {
                DUE_SEARCH
            } else if grown >= SEARCH_WORK || doubled {
                DUE_GREEDY
            } else {
                DUE_NONE
            }
        };
        set_word::<u32>(memo, e + ME_DUE, due);
    }
}

/// `list`: one item. The lines due, by number, into the list past the entries; its length in the header; the fold list
/// emptied and the chains noted.
fn plan_list(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let ([ch], [memo]) = c.views([CHAIN_BLOCK], [MEMO]);
    let chains = word::<u32>(ch, CH_CHAINS_AT) as usize;
    let mut at = 0usize;
    for x in 0..chains {
        if word::<u32>(memo, MEMO_AT + MEMO_ENTRY * x + ME_DUE) != DUE_NONE {
            set_word::<u32>(memo, memo_list_at(chains) + 4 * at, x as u32);
            at += 1;
        }
    }
    set_word::<u32>(memo, MH_DUE_AT, at as u32);
    // The fold list emptied (`plan_order`'s `patterns` fills it, for this step's whole folds), the chains noted.
    set_word::<u32>(memo, MH_FOLDS_AT, 0);
    set_word::<u32>(memo, MH_CHAINS_AT, chains as u32);
}

/// `plan_lines`' items: the chains.
fn lines_items(c: &Ctx<'_, '_, '_>) -> u32 {
    word::<u32>(c.read(CHAIN_BLOCK), CH_CHAINS_AT)
}

pub const PLAN_LINES_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "fold", items: lines_items, run: plan_fold, again: None },
    TwinPhase { name: "list", items: |_| 1, run: plan_list, again: None },
];
