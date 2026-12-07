//! A stratum's join plan on the device (decision 0095 §3, §4, step 4): binding tables, the stages that extend and
//! filter them, and relations kept on the device across a chunk's strata.
//!
//! **What runs.** A native join rule (`setfix`'s `JoinRule`) is a pipeline of steps over bindings: an atom read by
//! its bound keys, a negated atom, filters, computed slots, then the head. On the CPU the engine walks it a binding
//! at a time. Here it runs a stage at a time over every binding at once:
//!
//! - A **binding table** (`Table`) holds the rule's slots as columns of 64-bit values, `cap` rows each, column-major.
//!   Its row count is a word on the device (`totals`), written by the stage that made it.
//! - A **stage** takes a table and makes the next one, in two passes: `stage_count` gives each binding its number of
//!   rows out, a scan makes them offsets, and `stage_scatter` writes the rows at their offsets. Outputs are counted,
//!   then scattered, so their order is the bindings' order and never an atomic's. The stage's modes:
//!   - **join**: each binding's candidates in the relation, by its keys (or every row when it has none), the
//!     relation's own column tests, then the fused filters' row program (below); every passing candidate is a row;
//!   - **semi** and **anti**: whether a binding has any such candidate (an atom that binds nothing, a negation);
//!   - **filter**: the row program over the binding's own slots (comparisons, `in`, document tests).
//! - A **map** (`stage_map`) sets slots in place: `x = y`, `d = @doc(n)`.
//!
//! **Filters are the row program.** The fused filters are the CPU's own `BlockProgram` (`setfix::rowcode`), and the
//! device interprets its operations per row (`Cmp`, `And`, `Or`, `Xor`, `AndNot`, `Not`, `Const`): one meaning on
//! both backends, and one pipeline for every rule, so no rule compiles a kernel. The program's columns are a
//! candidate's columns or the binding's slots, each possibly its document (`>> 32`); its parameters are the
//! binding's slots or constants.
//!
//! **Keys.** A relation read by keys is sorted on the device by a hash of its key columns (`rel_hash`, then
//! the GPU lane's radix sort (`rerail_accel_gpu::gpu::join`) of 16, 24 or 32 bits, as its rows need), and a binding finds its run of equal hashes by a
//! bounded binary search; every candidate's keys are compared whole, so a collision costs a comparison, never a row.
//! A relation (`DevRel`, read where it lies: nothing is uploaded, decision 0353 step 6) and each of its sorts
//! (`DevIndex`) stay on the device while the engine holds them.
//!
//! **One submission, a launch a level.** A `Batch` encodes every stage of every rule it is given into one submission
//! of the device layer's queue (serial: each dispatch sees the last one's writes). Its stages are queued and launched
//! a level at a time (`Batch::flush`, decision 0601): every rule's stage at one depth in one launch of each kernel,
//! each job's buffers named by references (decision 0749: a block's descriptor and an offset, resolved against the
//! blocks the launch binds), one scan of all their counts; so a stratum's launches are its levels', not its rules'.
//! Every launch counts in the evaluation's launch budget. The kernels are UKL (`join_stages.uglykl`; decision 0440 step
//! C), on every backend; a view read in place (decision 0353 step 4d) is read through its directory's reference
//! (`ViewInPlace`). A table's capacity is fixed when its stage is
//! encoded; a stage whose rows overflow it writes none past it and reports its true count, and the caller runs it again
//! from that stage with the exact size.
//!
//! Every loop has a bound that follows from its input, and threadgroup memory is not used.
//!
//! A parameter block past a launch's own (a stage's, a copy's, a dedup's, an index's: their arrays and a view's
//! reference) lies in a buffer of its own (`Batch::block`), which the batch keeps until its work completes.

use rerail_blocks::rows::RowsW;
use rerail_blocks::relation::RelationW;
use rerail_blocks::vector::Vector;
use super::Error;
use rerail_accel_gpu::gpu::join::{FREE, Held, Pass, Reach, Scan, Submitted, Width, groups, pipeline, scratch, simd_group};
use rerail_device::device::Buffer;
use std::sync::Arc;


/// No output or step: `Stage::last`, `Stage::passed`.
pub(in crate::code_rule_dsl) const NONE: u32 = u32::MAX;
/// The most keys, column tests, program columns, parameters, binds and operations a stage holds.
pub(in crate::code_rule_dsl) const MAX_KEYS: usize = 8;
pub(in crate::code_rule_dsl) const MAX_TESTS: usize = 8;
pub(in crate::code_rule_dsl) const MAX_COLS: usize = 16;
pub(in crate::code_rule_dsl) const MAX_PARAMS: usize = 16;
pub(in crate::code_rule_dsl) const MAX_BINDS: usize = 16;
pub(in crate::code_rule_dsl) const MAX_OPS: usize = 64;
pub(in crate::code_rule_dsl) const MAX_OUTPUTS: usize = 16;

/// A stage's mode.
pub(in crate::code_rule_dsl) const JOIN: u32 = 0;
pub(in crate::code_rule_dsl) const SEMI: u32 = 1;
pub(in crate::code_rule_dsl) const ANTI: u32 = 2;
pub(in crate::code_rule_dsl) const FILTER: u32 = 3;
/// An aggregate over the rows that match each binding's keys (`Stage::agg`): one row out per binding with a value.
pub(in crate::code_rule_dsl) const AGG: u32 = 4;
pub(in crate::code_rule_dsl) const AGG_COUNT: u32 = 0;
pub(in crate::code_rule_dsl) const AGG_SUM: u32 = 1;
pub(in crate::code_rule_dsl) const AGG_MIN: u32 = 2;
pub(in crate::code_rule_dsl) const AGG_MAX: u32 = 3;
/// A function of symbols' names, each a slot or a constant (keys 0 and 1), their texts read in place through the
/// batch's atoms directory (decision 0478 step 2e), its value into `bind_slot[0]`: by `agg[0]`, `NAMES_CMP` (`str_cmp`) or `NAMES_LEN` (`strlen`).
pub(in crate::code_rule_dsl) const STRCMP: u32 = 6;
pub(in crate::code_rule_dsl) const NAMES_CMP: u32 = 0;
pub(in crate::code_rule_dsl) const NAMES_LEN: u32 = 1;
/// `sql_instr`: where the second name first is in the first, in characters from 1, else 0.
pub(in crate::code_rule_dsl) const NAMES_INSTR: u32 = 2;
/// A literal text test of a pattern and a subject (keys 0 and 1, 2 and 3), each a symbol or a cat's text never made
/// (`OPND_*`, `agg[1]`: the pattern's kind, the subject's << 4): `agg[0]` is the want (bit 0), the test (`TEXT_*`
/// << 1), `TEXT_SPLIT` when it is a text test (whose pattern a set separator would split), and `TEXT_BOUND` when its
/// pattern is bound (a relation's value, not the rule's constant set).
pub(in crate::code_rule_dsl) const TEXTOP: u32 = 7;
pub(in crate::code_rule_dsl) const TEXT_EQ: u32 = 0;
pub(in crate::code_rule_dsl) const TEXT_PREFIX: u32 = 1;
pub(in crate::code_rule_dsl) const TEXT_SUFFIX: u32 = 2;
pub(in crate::code_rule_dsl) const TEXT_SPLIT: u32 = 1 << 4;
/// A bound pattern holding the set separator is no set (decision 0478 step 2e): its row sets `TEXTFN_HOST`, and the
/// stratum runs on the host. A constant set is split.
pub(in crate::code_rule_dsl) const TEXT_BOUND: u32 = 1 << 5;
/// An operand: a symbol; `cat`'s text of two; `str_concat`'s.
pub(in crate::code_rule_dsl) const OPND_SYM: u32 = 0;
pub(in crate::code_rule_dsl) const OPND_DOT: u32 = 1;
pub(in crate::code_rule_dsl) const OPND_PLAIN: u32 = 2;
/// `cat`'s form: b's name alone when a's is empty, else a's, ".", b's.
pub(in crate::code_rule_dsl) const CAT_DOT: u32 = 0;
/// `str_concat`'s form: a's name then b's.
pub(in crate::code_rule_dsl) const CAT_PLAIN: u32 = 1;
/// Mode 9: a text function's value made into the batch's text arena (`Arena`), or a range of its text, bound to
/// `bind_slot[0]`: of X (keys 0, 1, kind `agg[1]`), Y and Z (keys 2 and 4, symbols), numbers (keys 5 and 6), by
/// `agg[0]`. A value with none (`lower` past ASCII) sets the stage's counter word (`TEXTFN_HOST`); the arena full, the
/// program's flag (its phase parks while the host maps the arena further, `Arena::grow`).
/// Mode 10: a made text per row by a SIMD group a row (`row_text`): agg[0] & 15 one of `ROW_*`, agg[0] bit 8 a test's
/// wanted verdict; X (keys 0, 1) and Y (keys 2, 3) of kinds agg[1] & 15 and agg[1] >> 4 (`OPND_*`); its value into
/// `bind_slot[0]`.
pub(in crate::code_rule_dsl) const ROWTEXT: u32 = 10;
/// A witness (decision 0277): per binding, its candidates of the stage's relation until one that every probe of the
/// rest of the body passes (`Batch::witness`); the binding out as it is. A probe's key reads a slot (`SLOT`), a
/// constant (`CONST`) or a column of the candidate (`ACOL`, its column in `key_slot`).
pub(in crate::code_rule_dsl) const WITNESS: u32 = 11;
/// A witness probe's key from the candidate's row: its column.
pub(in crate::code_rule_dsl) const ACOL: u32 = 2;
/// A lookup's key from an earlier lookup's row (`Stage::nlooks`): `key_slot` is `k << 16 | c`, lookup k's column c.
pub(in crate::code_rule_dsl) const LCOL: u32 = 3;
/// The most probes a witness makes per candidate.
pub(in crate::code_rule_dsl) const WITNESS_PROBES: usize = 3;
/// `cat`'s text of X and Y ("." between when X is not empty).
pub(in crate::code_rule_dsl) const ROW_CAT: u32 = 0;
/// `str_concat`'s text of X and Y.
pub(in crate::code_rule_dsl) const ROW_CONCAT: u32 = 1;
/// `replace_all` of a regex (its automata) in X by Y.
pub(in crate::code_rule_dsl) const ROW_REPLACE: u32 = 2;
/// A text test of X by its table.
pub(in crate::code_rule_dsl) const ROW_TEST: u32 = 3;
/// Text function `TEXTFN_*` (agg[0] >> 16) of X: of numbers keys 5 and 6; a literal replacement's pattern key 2's
/// symbol, its replacement key 4's.
pub(in crate::code_rule_dsl) const ROW_MAP: u32 = 4;
/// A text test of a symbol (key 0) by its table, its verdict read from and kept in the one rolling cache (decision
/// 0478 step 2d): the symbol's bytes read through the atoms directory where a verdict is not kept yet.
pub(in crate::code_rule_dsl) const ROW_VERDICT: u32 = 5;
/// A string join (decision 0661): each binding's matching rows of the stage's relation, their names (column
/// `col_idx[0]`) ordered by a number (`col_idx[1]`) and joined by the separator `par_const[0]` into the arena.
pub(in crate::code_rule_dsl) const ROW_STRJOIN: u32 = 6;
/// The most columns a string join reads: its x and its `by` columns (`agg[1]` a bit each, whether it holds symbols).
pub(in crate::code_rule_dsl) const STRJOIN_COLS: usize = 8;
/// With a text function (`ROW_MAP`, `ROW_REPLACE`) of constant arguments of a symbol, or a chain of them: its text kept
/// in the one rolling cache (decision 0478 step 2e) by the functions' id (`P[5]`) and the source symbol (key 7). A
/// kept text is copied into the arena; one made is kept, up to `atoms::TEXT_MOST` bytes.
pub(in crate::code_rule_dsl) const ROW_KEPT: u32 = 1 << 9;
/// With a text function (`ROW_MAP`, `ROW_CAT`, …): its value is the atom whose string the made text is, found by the
/// store's hash in the atoms directory's tables (decision 0666), and no row where no atom is. A symbol, not an arena
/// text: an atom keyed by it is probed by value.
pub(in crate::code_rule_dsl) const ROW_FIND: u32 = 1 << 10;
/// With `ROW_FIND`: a text no atom is keeps its row, its value -1, so a negated atom keyed by it finds no row and
/// passes, as the CPU's probe by its interned value finds none.
pub(in crate::code_rule_dsl) const ROW_FIND_NONE: u32 = 1 << 11;
/// With `ROW_FIND`: a text no atom is keeps its row, its value its own (an arena text, one a content where the arena
/// is canonical): a head's made text, a symbol where its atom is, else named by the host once placed.
pub(in crate::code_rule_dsl) const ROW_FIND_TEXT: u32 = 1 << 12;

/// Whether heads' made texts are found on the device (`ROW_FIND_TEXT`, decision 0735 way B), else named by the host
/// in one program per chunk (`RERAIL_TEXT_HEADS=named`, way A): the run's switch, read as a run plans.
///
/// Defaults to `named` (way A) unless `RERAIL_TEXT_HEADS=found` is set: under concurrent multi-chunk Metal waves,
/// pre-placed found-text heads hit multi-thread `FACTS`-block corruption (`FactsBloom`/`Rel` overwrite) and
/// `BLOCK_SLOTS` overflow while way A preserves exact CPU parity.
pub(in crate::code_rule_dsl) fn found_heads() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_TEXT_HEADS").is_ok_and(|v| v == "found")
}
pub(in crate::code_rule_dsl) const TEXTFN_LOWER: u32 = 0;
pub(in crate::code_rule_dsl) const TEXTFN_HEAD: u32 = 1;
pub(in crate::code_rule_dsl) const TEXTFN_DIR: u32 = 2;
pub(in crate::code_rule_dsl) const TEXTFN_SUBSTR: u32 = 3;
pub(in crate::code_rule_dsl) const TEXTFN_SLICE: u32 = 4;
pub(in crate::code_rule_dsl) const TEXTFN_TO_STRING: u32 = 5;
pub(in crate::code_rule_dsl) const TEXTFN_REPLACE: u32 = 6;
pub(in crate::code_rule_dsl) const TEXTFN_SQL_SUBSTR: u32 = 7;
pub(in crate::code_rule_dsl) const TEXTFN_ASCII_LOWER: u32 = 8;
pub(in crate::code_rule_dsl) const TEXTFN_ASCII_UPPER: u32 = 9;
/// X's text whole: a cat's (operand `OPND_DOT` or `OPND_PLAIN`), made for the head or a text function.
pub(in crate::code_rule_dsl) const TEXTFN_COPY: u32 = 10;
/// `zero_pad(n, w)`: key 5's digits zero-padded to key 6's width (0 to 64), the sign first, never truncated.
pub(in crate::code_rule_dsl) const TEXTFN_ZERO_PAD: u32 = 11;
/// `str_between(x, y, z)`: X less prefix Y (key 2) and suffix Z (key 4); no row where X has not both.
pub(in crate::code_rule_dsl) const TEXTFN_STR_BETWEEN: u32 = 12;
/// `pkg_up(x, k)`: X less its last key 5 dotted parts; empty past its first.
pub(in crate::code_rule_dsl) const TEXTFN_PKG_UP: u32 = 13;
/// `rx_group(x, re, name)`: the range of X that regex `re`'s group `name` captures, by its program (the stage's
/// automaton, `text::table::GroupProgram`, decision 0688); no row where `re` does not match or the group took no part.
pub(in crate::code_rule_dsl) const TEXTFN_RX_GROUP: u32 = 14;
/// A node's text (key 5's node), read where its document's source lies through the stage's `node` view (decision
/// 0287 §2): `rr_node_text_any`'s at any length; `rr_node_text`'s past `text`'s inline bound alone, no row shorter. A
/// node the directory does not hold (another batch's, a comment span) sets `TEXTFN_UNHELD`: the stratum on the host.
pub(in crate::code_rule_dsl) const TEXTFN_NODE_TEXT_ANY: u32 = 15;
pub(in crate::code_rule_dsl) const TEXTFN_NODE_TEXT: u32 = 16;
/// SQL's trims (`sql_trim`, `sql_ltrim`: spaces; `sql_trim2`, `sql_ltrim2`, `sql_rtrim2`: the characters of key 2's
/// text, a set past ASCII the host's, `TEXTFN_HOST`): x less them at both ends, its start, its end.
pub(in crate::code_rule_dsl) const TEXTFN_TRIM: u32 = 17;
pub(in crate::code_rule_dsl) const TEXTFN_LTRIM: u32 = 18;
pub(in crate::code_rule_dsl) const TEXTFN_TRIM_SET: u32 = 19;
pub(in crate::code_rule_dsl) const TEXTFN_LTRIM_SET: u32 = 20;
pub(in crate::code_rule_dsl) const TEXTFN_RTRIM_SET: u32 = 21;
// `row_text_one`'s bound for `TEXTFN_NODE_TEXT` (its `256u`) is `text`'s inline bound.
const _: () = assert!(crate::code_rule_dsl::facts::vtab::syntax::core_rr::TEXT_INLINE == 256);
/// `join_nonempty(s, y, z)`: Y (key 2) and Z (key 4) joined by X, the separator; the other alone where one is empty.
pub(in crate::code_rule_dsl) const TEXTFN_JOIN_NONEMPTY: u32 = 22;
/// `nfkc(x)`: X whole where it is ASCII (NFKC's own form of it); past ASCII the host's (`TEXTFN_HOST`), as `lower`'s.
pub(in crate::code_rule_dsl) const TEXTFN_NFKC: u32 = 23;
/// `rr_node_name(n)`: key 5's node's name (`core_rr::node_name`), its kind's flags read in its entry (`view_kind_flags`):
/// a `KIND_VARIABLE` kind's text whole, a `KIND_NAME` kind's less its spaces where it holds only a name's bytes; no row
/// for another kind, a line, or a text of other bytes; past ASCII the host's (`TEXTFN_HOST`), entries with no flags too
/// (`TEXTFN_UNHELD`).
pub(in crate::code_rule_dsl) const TEXTFN_NODE_NAME: u32 = 24;
/// `rr_node_op_at(n, i)`: key 5's node's operator at place key 6 (`tree::node_operators`), its name atom read in its
/// entry (`view_op_at`: its tape children by their codes' `KIND_OPERATOR`) and its bytes in the atoms directory; empty
/// past its last; no row for a line; the host's where the entry holds no flags or names (`TEXTFN_UNHELD`).
pub(in crate::code_rule_dsl) const TEXTFN_NODE_OP_AT: u32 = 25;
/// `rr_node_value(n)`: key 5's node's value as W reads it, its atom read in its entry (`view_value`: `ViewDoc::values`)
/// and its bytes in the atoms directory; no row for a node with no value or a line; the host's where the entry holds no
/// values (`TEXTFN_UNHELD`).
pub(in crate::code_rule_dsl) const TEXTFN_NODE_VALUE: u32 = 26;
const _: () = assert!(rerail_reads::views::OP_UNHELD == 0xffff_fffe && rerail_reads::views::VALUE_UNHELD == 0xffff_fffe && rerail_reads::views::NO_ROW == u32::MAX);
// `<ukl/view_walks.h>`'s `KIND_NAME`, `KIND_VARIABLE`, `KIND_UNHELD` (and its `OP_UNHELD`, `VALUE_UNHELD`).
const _: () = assert!(rerail_reads::views::KIND_NAME == 64 && rerail_reads::views::KIND_VARIABLE == 128 && rerail_reads::views::KIND_UNHELD == 0x10000 && rerail_reads::views::KIND_OPERATOR == 256);
pub(in crate::code_rule_dsl) const TEXTFN_HOST: u32 = 2;
/// A `ROW_VERDICT` stage met a symbol the atoms directory does not hold: the stratum runs on the host.
pub(in crate::code_rule_dsl) const TEXTFN_UNHELD: u32 = 4;
/// An operand that is an arena text (a text function's value).
pub(in crate::code_rule_dsl) const OPND_ARENA: u32 = 3;
/// An operand that is a node's text (`@rr_node_text_any`): its span of its document's source, read where it lies
/// through the batch's node view (`Batch::node_texts`, bound as the stage's `v_dir`), never made.
pub(in crate::code_rule_dsl) const OPND_NODE: u32 = 4;
/// Whether stage `stage` reads nodes through the batch's node view (`Batch::node_texts`, its `v_dir`): a text stage
/// (`TEXTOP`, `STRCMP`, `ROWTEXT`) with a node's text among its operands (`OPND_NODE`), or a filter whose bind is a
/// node's preorder key (`ARITH_NODE_ORDER`).
pub(in crate::code_rule_dsl) fn reads_node_texts(stage: &Stage) -> bool {
    let k = stage.agg[1];
    // A string join's `agg[1]` is no operands' kinds (it reads its relation, by `v_dir` where that is a view).
    let strjoin = stage.mode == ROWTEXT && stage.agg[0] & 15 == ROW_STRJOIN;
    let text = matches!(stage.mode, TEXTOP | STRCMP | ROWTEXT) && !strjoin && [k & 15, (k >> 4) & 15, (k >> 8) & 15].contains(&OPND_NODE);
    text || reads_node_orders(stage)
}

/// Whether stage `stage` reads a node cell's document (`col_doc`, `par_doc`: a fused `docof` or document test; a
/// document's range of its candidates, `RNG_DOC`) with no view of its own: a based cell's document is read by its
/// page in a directory of its growth (`cell_doc`, decision 0724 §9), the batch's node view's bound as its `v_dir`.
pub(in crate::code_rule_dsl) fn reads_cell_documents(stage: &Stage) -> bool {
    stage.r_view == 0 && stage.v_dir == 0 && (stage.col_doc.iter().any(|&d| d != 0) || stage.par_doc.iter().any(|&d| d != 0) || stage.rng & RNG_DOC != 0)
}

/// Whether `stage` reads a node's preorder key or its text (`ARITH_NODE_ORDER`, `ARITH_NODE_TEXT`) through its
/// `v_dir`: a filter's bind, or a call its row program reads (`CALL`, a stage of any mode).
pub(in crate::code_rule_dsl) fn reads_node_orders(stage: &Stage) -> bool {
    let order = |j: u32| stage.arith.get(j as usize).is_some_and(|a| matches!(a[0], ARITH_NODE_ORDER | ARITH_NODE_TEXT));
    let bound = stage.mode == FILTER && (0..(stage.nbinds as usize).min(stage.bind_kind.len())).any(|b| stage.bind_kind[b] == BIND_ARITH && order(stage.bind_idx[b]));
    bound || (0..(stage.ncols as usize).min(stage.col_kind.len())).any(|k| matches!(stage.col_kind[k], CALL | CALLED) && order(stage.col_idx[k]))
}

/// Whether `stage`'s row program makes a node's text into the batch's arena: a call column (`CALL`) of
/// `ARITH_NODE_TEXT`, which its bind writes (`join_stages`' `text_made`).
pub(in crate::code_rule_dsl) fn makes_texts(stage: &Stage) -> bool {
    (0..(stage.ncols as usize).min(stage.col_kind.len())).any(|k| stage.col_kind[k] == CALL && stage.arith.get(stage.col_idx[k] as usize).is_some_and(|a| a[0] == ARITH_NODE_TEXT))
}

/// A held text's form (`setfix::device`'s `deferred`, beside `CAT_DOT` and `CAT_PLAIN`): a node's text (`OPND_NODE`).
pub(in crate::code_rule_dsl) const NODE_TEXT: u32 = 2;
/// An arena text's value: the sign bit, its offset from bit 24, its length in the low 24 bits.
pub(in crate::code_rule_dsl) const ARENA_TEXT: i64 = i64::MIN;

/// A program column's or a bind's source: a candidate's column, or the binding's slot.
pub(in crate::code_rule_dsl) const RIGHT: u32 = 0;
pub(in crate::code_rule_dsl) const LEFT: u32 = 1;
/// A program column computed per row: arithmetic entry `col_idx` (`Stage::arith`), a fused call's
/// (`rowcode::Word::Call`); 0 where it has none (an overflow, a node the view does not number).
pub(in crate::code_rule_dsl) const CALL: u32 = 2;
/// Whether arithmetic entry `col_idx` has a value for the row, 1 or 0 (`rowcode::Word::Has`), which the program tests.
pub(in crate::code_rule_dsl) const CALLED: u32 = 3;
/// A lookup's value (`rowcode::Word::Look`): `col_idx` is `k << 16 | c`, lookup k's row's column c; 0 where it found
/// none.
pub(in crate::code_rule_dsl) const LOOK: u32 = 4;
/// Whether lookup `col_idx` found a row, 1 or 0 (`rowcode::Word::Held`; a negated one's, whether it found none).
pub(in crate::code_rule_dsl) const LOOKED: u32 = 5;
/// A bind's value: a program column, a parameter, or a candidate's column as it is.
pub(in crate::code_rule_dsl) const BIND_COLUMN: u32 = 0;
pub(in crate::code_rule_dsl) const BIND_PARAM: u32 = 1;
pub(in crate::code_rule_dsl) const BIND_RIGHT: u32 = 2;
/// A bind's value computed by integer arithmetic (`Stage::arith[bind_idx]`): a row where it has no value (an
/// overflow, a zero divisor) is dropped, as the CPU's `Func` step drops it.
pub(in crate::code_rule_dsl) const BIND_ARITH: u32 = 3;
/// The most arithmetic binds a stage holds.
pub(in crate::code_rule_dsl) const MAX_ARITH: usize = 8;
/// An arithmetic bind's operation (`Stage::arith[j][0]`), and its operands' sources (`[j][3]`: bit 0 the first is a
/// parameter, else a program column; bit 1 the second).
pub(in crate::code_rule_dsl) const ARITH_ADD: u32 = 0;
pub(in crate::code_rule_dsl) const ARITH_SUB: u32 = 1;
pub(in crate::code_rule_dsl) const ARITH_MUL: u32 = 2;
pub(in crate::code_rule_dsl) const ARITH_DIV: u32 = 3;
pub(in crate::code_rule_dsl) const ARITH_MOD: u32 = 4;
pub(in crate::code_rule_dsl) const ARITH_MAX: u32 = 5;
pub(in crate::code_rule_dsl) const ARITH_MIN: u32 = 6;
/// A node's preorder key (`@rr_node_order`, `node_order`'s `k`) of its id, the first operand: its document by key in
/// the stage's node view (`v_dir`), its numbered node's order there. A node the view does not number has none, as the
/// host's read (`LongTexts::order_any`, through the same chunk and values) has none.
pub(in crate::code_rule_dsl) const ARITH_NODE_ORDER: u32 = 7;
/// A node's text (`@rr_node_text_any`) of its id, the first operand, read where its document's source lies through the
/// stage's node view (`v_dir`, `node_txt`): as a test reads it, whether the node has one (none: a node the view does not
/// hold, or a line's span the long-text twin reads); as the head's bind of the call (`BIND_COLUMN` of its `CALL`
/// column), its bytes made into the batch's text arena there, its value the arena text's (`ARENA_TEXT`), and where the
/// arena is full the program's flag 64 (`ctl[6]`): the phase parks and runs again once the host maps the arena further.
/// A stage of the CPU's fusion makes it, not a copy stage of its own (`setfix::device`'s `device_call`).
pub(in crate::code_rule_dsl) const ARITH_NODE_TEXT: u32 = 8;
/// A key's or a parameter's source: a slot of the binding, or a constant.
pub(in crate::code_rule_dsl) const SLOT: u32 = 1;
pub(in crate::code_rule_dsl) const CONST: u32 = 0;
/// An operation's kind (`Stage::ops`, `[kind, a, b, c]`).
pub(in crate::code_rule_dsl) const OP_CMP: u32 = 0;
pub(in crate::code_rule_dsl) const OP_CONST: u32 = 1;
pub(in crate::code_rule_dsl) const OP_NOT: u32 = 2;
pub(in crate::code_rule_dsl) const OP_AND: u32 = 3;
pub(in crate::code_rule_dsl) const OP_OR: u32 = 4;
pub(in crate::code_rule_dsl) const OP_XOR: u32 = 5;
pub(in crate::code_rule_dsl) const OP_ANDNOT: u32 = 6;
/// A comparison's right side is a parameter when this bit is set in its `b`.
pub(in crate::code_rule_dsl) const RHS_PARAM: u32 = 0x8000_0000;

/// Field `f` (a path: `at.base`) of record type `T` as a `WordAt`: a compile error unless it is a `u32`.
macro_rules! word_at {
    ($t:ty, $($f:ident).+) => {{
        const _: () = {
            #[allow(dead_code)]
            fn a_word(r: &$t) -> &u32 {
                &r.$($f).+
            }
        };
        WordAt(std::mem::offset_of!($t, $($f).+) as u64)
    }};
}

/// A stage's parameter block, as the kernels read it (`constant Stage&`). The engine fills what the rule says; the
/// batch fills the sizes (`cap_in`, `cap_out`, `in_slot`, `out_slot`, `nr`, `mask`, `counter`).
#[repr(C)]
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) struct Stage {
    pub(in crate::code_rule_dsl) key_const: [i64; MAX_KEYS],
    pub(in crate::code_rule_dsl) par_const: [i64; MAX_PARAMS],
    /// The probed relation's descriptor's offset in its block (a `rerail_blocks` `Relation`, its ids from 0), read
    /// where it lies through the generated reads (decision 0325); 0 for a relation in a buffer of its own,
    /// column-major (a block's header is at 0).
    pub(in crate::code_rule_dsl) r_at: u64,
    /// The offset of a delta of it whose dead bits mark its dead rows (`Relation::try_kills`), which every read of
    /// its rows skips (`row_live`); 0 when none is. Also keeps `ops` at 16 bytes (MSL's `uint4`).
    pub(in crate::code_rule_dsl) r_dead: u64,
    pub(in crate::code_rule_dsl) ops: [[u32; 4]; MAX_OPS],
    pub(in crate::code_rule_dsl) mode: u32,
    pub(in crate::code_rule_dsl) nslots: u32,
    pub(in crate::code_rule_dsl) cap_in: u32,
    pub(in crate::code_rule_dsl) cap_out: u32,
    pub(in crate::code_rule_dsl) in_slot: u32,
    pub(in crate::code_rule_dsl) out_slot: u32,
    pub(in crate::code_rule_dsl) nr: u32,
    pub(in crate::code_rule_dsl) nkeys: u32,
    /// The probed relation's index read by its keys (`rel_group`, decision 0325 step 5): its number in the
    /// relation's directory.
    pub(in crate::code_rule_dsl) r_index: u32,
    pub(in crate::code_rule_dsl) ntests: u32,
    pub(in crate::code_rule_dsl) nops: u32,
    pub(in crate::code_rule_dsl) nparams: u32,
    pub(in crate::code_rule_dsl) nbinds: u32,
    pub(in crate::code_rule_dsl) npassed: u32,
    pub(in crate::code_rule_dsl) last: u32,
    pub(in crate::code_rule_dsl) counter: u32,
    pub(in crate::code_rule_dsl) key_kind: [u32; MAX_KEYS],
    pub(in crate::code_rule_dsl) key_slot: [u32; MAX_KEYS],
    pub(in crate::code_rule_dsl) key_rcol: [u32; MAX_KEYS],
    pub(in crate::code_rule_dsl) test_a: [u32; MAX_TESTS],
    pub(in crate::code_rule_dsl) test_b: [u32; MAX_TESTS],
    pub(in crate::code_rule_dsl) col_kind: [u32; MAX_COLS],
    pub(in crate::code_rule_dsl) col_idx: [u32; MAX_COLS],
    pub(in crate::code_rule_dsl) col_doc: [u32; MAX_COLS],
    pub(in crate::code_rule_dsl) par_kind: [u32; MAX_PARAMS],
    pub(in crate::code_rule_dsl) par_slot: [u32; MAX_PARAMS],
    pub(in crate::code_rule_dsl) par_doc: [u32; MAX_PARAMS],
    pub(in crate::code_rule_dsl) bind_slot: [u32; MAX_BINDS],
    pub(in crate::code_rule_dsl) bind_kind: [u32; MAX_BINDS],
    pub(in crate::code_rule_dsl) bind_idx: [u32; MAX_BINDS],
    pub(in crate::code_rule_dsl) passed: [u32; MAX_OUTPUTS],
    pub(in crate::code_rule_dsl) outputs: [u32; MAX_OUTPUTS],
    pub(in crate::code_rule_dsl) noutputs: u32,
    pub(in crate::code_rule_dsl) ncols: u32,
    /// An aggregate stage's fold (mode `AGG`): `[kind | bind << 8, column]` (`AGG_*`; the column `NONE` for none).
    /// Its value's slot is `bind_slot[0]`; its counter word is set when a sum passes 64 bits.
    pub(in crate::code_rule_dsl) agg: [u32; 2],
    /// The arithmetic binds: `[operation, first operand, second operand, sources]` (`ARITH_*`).
    pub(in crate::code_rule_dsl) arith: [[u32; 4]; MAX_ARITH],
    /// A probed view read in place (decision 0353 step 4d): its batch's directory's reference
    /// (`view_reads::ViewDir`, decision 0740), and the view's number (1 + `device_chunk::VIEW_*`; 0: a relation).
    pub(in crate::code_rule_dsl) v_dir: u64,
    pub(in crate::code_rule_dsl) r_view: u32,
    /// 1 when the probed view is `child` probed by its parent, off the tape (`DevIndex::by_parent`).
    pub(in crate::code_rule_dsl) v_parent: u32,
    /// The probed relation's screen (decision 0488): its key `screen - 1`'s column's kept filter, a
    /// `rerail_blocks::bloom::Bloom` at byte `screen_at` of the screen's buffer (the filter's block, bound where it
    /// lies); 0 for none. A binding whose key the filter refuses has no candidates, and reads no index group.
    pub(in crate::code_rule_dsl) screen: u32,
    pub(in crate::code_rule_dsl) screen_at: u32,
    /// A `has` axis probed off the tape (decision 0353 step 5, `DevRel::has`): its set's kind atoms, ascending (their
    /// device address), how it is probed (`DevIndex::walk`: 1 by its node, a climb; 2 by its ancestor, the subtree;
    /// 0: not), and the atoms' count.
    pub(in crate::code_rule_dsl) v_set: u64,
    pub(in crate::code_rule_dsl) v_has: u32,
    pub(in crate::code_rule_dsl) v_nset: u32,
    /// The probed relation's first row (`DevRel::from`): a stage reads its rows from `r_from`, by their ids in it (a
    /// fixpoint's delta, its head's rows past those it held: 0353 step 6); 0 for every row.
    pub(in crate::code_rule_dsl) r_from: u32,
    /// 1: R's rows are its length as the device claimed it past `r_from`, at most `nr` (`DevRel::live`, decision 0603
    /// step 3).
    pub(in crate::code_rule_dsl) r_len: u32,
    /// The plan's range of the probed relation's column `rng_col` (`setfix::Ranged`): a candidate is a row whose value
    /// lies in it, as the CPU reads an order on the column (`index_then`, `scan_within`); the comparisons stay as
    /// filters. `rng`: `RNG_LO` a lower end, `RNG_LO_IN` it is in, `RNG_HI` an upper end, `RNG_HI_IN` it is in,
    /// `RNG_DOC` a document's nodes (its one end `d`: a node whose cell's document is `d`, `cell_doc`); 0 none. Its ends' values are the
    /// binding's past its keys', read as keys are (`key_kind[nkeys..]`).
    pub(in crate::code_rule_dsl) rng_col: u32,
    pub(in crate::code_rule_dsl) rng: u32,
    /// A join's or a scan's lookups (`Batch::stage`'s `looks`, `join_stages`' `Looks`): the steps after its atom whose
    /// keys name one row of their relation, at most `WITNESS_PROBES`, each a probe block of the job's.
    pub(in crate::code_rule_dsl) nlooks: u32,
    pub(in crate::code_rule_dsl) rng_pad: u32,
    /// The node view a stage that reads another view reads nodes' texts through (`bind_node_texts`; 0: its `v_dir`).
    pub(in crate::code_rule_dsl) n_dir: u64,
    pub(in crate::code_rule_dsl) n_pad: u64,
    /// A keyless stage's range (setfix's `Ranged`, `JoinRule::ranged_scan`): its column `g_col` between constants, its
    /// rows found by two searches of them in that column's order (`scan_rows`): `g_how` 0 none, 1 the rows themselves
    /// are in it, 2 the order `r_index` of the relation's directory lists them in it. From the first row not below
    /// `g_lo` (`g_ends` bit 0) to the first not below `g_hi` (bit 1).
    pub(in crate::code_rule_dsl) g_lo: i64,
    pub(in crate::code_rule_dsl) g_hi: i64,
    pub(in crate::code_rule_dsl) g_how: u32,
    pub(in crate::code_rule_dsl) g_col: u32,
    pub(in crate::code_rule_dsl) g_ends: u32,
    pub(in crate::code_rule_dsl) g_pad: u32,
}

const _: () = assert!(std::mem::size_of::<Stage>() == 2416 && std::mem::size_of::<Stage>().is_multiple_of(16));

/// `Stage::rng`'s bits.
pub(in crate::code_rule_dsl) const RNG_LO: u32 = 1;
pub(in crate::code_rule_dsl) const RNG_LO_IN: u32 = 2;
pub(in crate::code_rule_dsl) const RNG_HI: u32 = 4;
pub(in crate::code_rule_dsl) const RNG_HI_IN: u32 = 8;
pub(in crate::code_rule_dsl) const RNG_DOC: u32 = 16;

impl Default for Stage {
    fn default() -> Self {
        // SAFETY: every field is an integer, for which all zeros is a value.
        let mut s: Stage = unsafe { std::mem::zeroed() };
        s.last = NONE;
        s.passed = [NONE; MAX_OUTPUTS];
        s
    }
}

impl Stage {
    fn bytes(&self) -> &[u8] {
        // SAFETY: `Stage` is `repr(C)` integers with no padding (asserted above), so its bytes are initialized.
        unsafe { std::slice::from_raw_parts((self as *const Stage).cast::<u8>(), std::mem::size_of::<Stage>()) }
    }
}

/// The programs' kernel (`join_run`: decision 0674) and the axes' solve's kernels over the views
/// read in place (`AXIS_KERNELS`), to compile ahead of their first use (`MatcherDevice::kernels_ahead`): each asked for as its
/// use asks for it (`pipeline`), so its use finds it.
pub(in crate::code_rule_dsl) fn kernels_ahead() -> Vec<super::device::KernelAhead> {
    // The programs' kernels for the run's views' format, where the device runs the join program: the CPU's runs none
    // (decision 0724, `available`), and compiling its `join_run` there is refused (`ukl_rust::kernels`).
    let mut v: Vec<super::device::KernelAhead> = Vec::new();
    v.extend(available().then(|| -> super::device::KernelAhead {
        let make = move || {
            let mut made = Ok(());
            rerail_accel::gpu::released(|| rerail_accel_gpu::gpu::caught(|| made = program_pipe(run_view_format()).map(drop)))?;
            made
        };
        ("join join_run".to_owned(), Box::new(make))
    }));
    let format = run_view_format();
    v.extend(AXIS_KERNELS.map(|name| -> super::device::KernelAhead {
        let make = move || {
            let mut made = Ok(());
            rerail_accel::gpu::released(|| rerail_accel_gpu::gpu::caught(|| made = view_pipe(name, format).map(drop)))?;
            made
        };
        (format!("join{format} {name}"), Box::new(make))
    }));
    v
}

/// Every join kernel's source (`join_stages.uglykl`), which includes what it reads: the relation's reads written once
/// (`<ukl/reads/relation.h>`, decision 0325), which a stage reads a relation in its block with, and the views' reads
/// (decision 0353 step 4d), which a stage reads a view in place with: the tape's, the numbering's and the views' own,
/// each document's view read where the batch's directory holds it (`UKL_GLOBAL`).
const SOURCE: &str = include_str!("join_stages.uglykl");

/// The axes' solve's kernels (`axis_in_place`), which read the views where they lie: each compiled for the tape format of
/// the views it reads (decision 0576), as the program's worker is (`program_pipe`).
const AXIS_KERNELS: [&str; 2] = ["axis_count", "axis_write"];

/// A kernel of the views' reads (`AXIS_KERNELS`) for views of `format` (0: several).
fn view_pipe(name: &str, format: u32) -> Result<Arc<rerail_accel_gpu::gpu::join::Pipe>, String> {
    pipeline(&format!("join{format}"), name, || view_source(format))
}

/// The join kernels' source for views of tape format `format` (0: of several, each view read tells its own).
fn view_source(format: u32) -> String {
    if format == 0 {
        return SOURCE.to_owned();
    }
    let at = std::mem::offset_of!(rerail_clif::view::TapeView, format);
    format!("#define clif_view(v,a) (((a)=={at}u)?{format}u:(v)[(a)/4u])\n{SOURCE}")
}

/// The format a run's views are of, as it stores its tapes (`Format::of_run`): the view kernels compiled ahead.
pub(in crate::code_rule_dsl) fn run_view_format() -> u32 {
    use crate::code_rule_dsl::tape::formats::OfRun;
    match crate::code_rule_dsl::tape::formats::Format::of_run() {
        crate::code_rule_dsl::tape::formats::Format::F16 => 16,
        crate::code_rule_dsl::tape::formats::Format::F16Z => rerail_clif::view::F16Z_FORMAT,
        crate::code_rule_dsl::tape::formats::Format::F17(_) => rerail_clif::view::F17_FORMAT,
    }
}

/// A program's kernel (`join_run`, decision 0674) for views of `format` (0: several): the join kernels' source with
/// the program's part, a chain's dispatches of it, which read its tables and blocks coherent across the device. A
/// phase reads what the phases before it wrote, dispatches before it in its chain. Its stages read views, each
/// compiled for the tape format of the views it reads (decision 0576): on an Arc 140V `stage_count` compiled in 36 s
/// over every format and 16 s over format 16's.
///
/// On Metal it makes calls as every kernel does (decision 0731). Decision 0641 made it call-free: on the M3 an
/// indirect dispatch of a pipeline that made calls hung the GPU at its second group. On 2026-11-29 it did not, at
/// Metal's default call depth and with the library whole or split, and the calls ran the program in at most the GPU
/// time the inlined bodies took.
///
/// But on an Apple G13 (the M1s) its rare reads (`UKL_COLD`: the views' cold reads, decision 0310, and `UKL_RARE`) are
/// inlined, as 0641 made them: called, its back end read a view's column 0 at another row (`views_read_on_the_device_
/// are_the_hosts_rows`, the M1 Max, 2026-11-30; the M3 reads right). Its large bodies (`UKL_LARGE`) stay calls there:
/// inlining them changed nothing.
///
/// The CPU runs no join program: setfix's classes are the CPU's joins (decision 0724).
fn program_pipe(format: u32) -> Result<Arc<rerail_accel_gpu::gpu::join::Pipe>, String> {
    pipeline(&format!("joinprog{format}"), "join_run", || {
        let text = program_source(format);
        #[cfg(target_os = "macos")]
        if rerail_accel::gpu::shared::get().is_some_and(|s| rerail_device::compute_kernel_metal::is_g13(&s.device)) {
            return format!("#define UKL_COLD static inline\n{text}");
        }
        text
    })
}

/// The program's text for views of `format`: what `program_pipe` compiles (the CPU device refuses the join program,
/// decision 0724 step 2).
fn program_source(format: u32) -> String {
    format!("#define JOIN_PROGRAM 1\n#define CLIF_BLOCKS_COHERENT 1\n{}", view_source(format))
}

/// The program's kernel for views of `format` (`program_pipe`), as `launch` chains it: the join lab's, which replays a
/// captured launch's chain on the device (`rerail-join-lab`'s `metal` engine).
pub fn join_program_pipe(format: u32) -> Result<Arc<rerail_accel_gpu::gpu::join::Pipe>, String> {
    program_pipe(format)
}

/// The tape format of the views `rels` read (`ViewInPlace::format`), one for them all: a relation reads none, and with
/// no view the run's format is taken, whose kernels are made already.
fn views_format<'a>(rels: impl IntoIterator<Item = &'a DevRel>) -> u32 {
    let mut found: Option<u32> = None;
    for v in rels.into_iter().filter_map(|r| r.view.as_ref()) {
        found = Some(match found {
            None => v.format,
            Some(f) if f == v.format => f,
            Some(_) => 0,
        });
    }
    found.unwrap_or_else(run_view_format)
}

/// The relation a probe reads: its index's (`DevIndex::of`), else itself.
fn probed<'r>(rel: &'r DevRel, index: Option<&'r DevIndex>) -> &'r DevRel {
    index.map_or(rel, |ix| ix.of(rel))
}

/// Whether the process has the device the stages run on: a GPU's. The CPU's device runs no join program: setfix's
/// classes are the CPU's joins (decision 0724).
pub fn available() -> bool {
    rerail_accel_gpu::gpu::join::device().is_ok_and(|d| !d.is_cpu())
}

/// The in-place axis solve's parameters (`axis_count`'s `AxisP`): the views' directory's reference (decision 0740,
/// through the launch's table of the views' blocks), the `node`
/// view's rows, whether a set's bits are given, whether every ancestor, then the relation's rows' descriptor's offset
/// and the rows it holds.
#[repr(C)]
struct AxisParams {
    dir: u64,
    n: u32,
    bits: u32,
    inside: u32,
    child: u32,
    rows_at: u64,
    rows: u64,
}
const _: () = assert!(std::mem::size_of::<AxisParams>() == 40);

impl AxisParams {
    fn bytes(&self) -> &[u8] {
        // SAFETY: `repr(C)` integers with no padding (its size asserted).
        unsafe { std::slice::from_raw_parts((self as *const AxisParams).cast::<u8>(), std::mem::size_of::<AxisParams>()) }
    }
}

/// A kind-set axis's batch solve on the device (decision 0289 §2, `facts::nearest::AxisSolve`), read off the tape
/// (decision 0353 step 4): over `views`' directory (a batch's, or a layered source's of a batch and its tape values,
/// decision 0431 §8), whose `node` rows are `nodes`, each row's ancestors climbed by the views' reads, as a `has` probe
/// climbs them, and counted; the counts scanned into the starts, in `block` (the batch's, page-aligned, bound as a
/// buffer of their own with no copy); then, the total read, the rows written, each the ids of `n` and `a`, into one
/// relation of exactly that many rows (decision 0353 step 5). It is a derived fact like a rule's head: it lies in a
/// run's block, not leased from the device's budget. `bits`: per kind atom a bit (`None`: every kind); `rows`: every
/// ancestor in the set, the nearest, or the nearest with its child on the path and the child's field atom (Plan A
/// step 2: the climb's last hop, `NearestChild`). A 16z directory whose caches fail while it reads is refused (the host
/// solves).
pub fn axis_in_place(views: &crate::code_rule_dsl::facts::vtab::ViewInPlace, nodes: usize, block: &rerail_blocks::Block, bits: Option<&[u32]>, rows: crate::code_rule_dsl::facts::nearest::AxisRows)
                     -> Result<crate::code_rule_dsl::facts::nearest::SolvedOnDevice, String> {
    use crate::code_rule_dsl::facts::rows::Part;
    const PAGE: usize = 16384;
    // A kind atom's bit: 256 tags of 1,024 slots (`facts::core::KIND_STRIDE`), the kernels' `[8192]`.
    const BIT_WORDS: usize = 8192;
    let device = rerail_accel_gpu::gpu::join::device()?;
    // An evaluation of the launch budget, or the caller's when it is in one: the count and the write.
    let _evaluation = super::metal_backend::launch::LaunchScope::enter();
    let format = views.format;
    let count = view_pipe("axis_count", format)?;
    let write = view_pipe("axis_write", format)?;
    let n = nodes;
    let failed = views.cache_failed();
    let resident = |pass: &Pass| {
        let buffers: Vec<&Buffer> = views.buffers.iter().collect();
        pass.use_read(&buffers);
        pass.use_read_fixed(&views.fixed.iter().collect::<Vec<&Buffer>>());
        // The batch's 16z cache, at its lease's start.
        for cache in views.caches.iter().filter_map(|c| c.buffer.as_ref()) {
            pass.use_cache(cache, 0);
        }
    };
    let set = Words::zeroed(BIT_WORDS).map_err(|e| format!("{e:?}: the axis's set"))?;
    if let Some(words) = bits {
        if words.len() > BIT_WORDS {
            return Err(format!("an axis's set of {} words, past the kernels' {BIT_WORDS}", words.len()));
        }
        // The set's membership bits, made here for the kernel.
        for (i, &w) in words.iter().enumerate() {
            set.set(i, w);
        }
    }
    use crate::code_rule_dsl::facts::nearest::AxisRows;
    let (inside, child) = (rows == AxisRows::Inside, rows == AxisRows::NearestChild);
    // The blocks it binds (decision 0749): the views' (the directory's, the slabs, the codes', the caches'), each by
    // its descriptor; the directory a reference into them.
    let dir = views.dir;
    let binds = Binds::new(views.buffers.iter().chain(views.fixed.iter()).chain(views.caches.iter().filter_map(|c| c.buffer.as_ref())), &[dir], &[dir], &[]).map_err(|e| format!("{e:?}: the axis's blocks"))?;
    let mut params = AxisParams { dir, n: n as u32, bits: u32::from(bits.is_some()), inside: u32::from(inside), child: u32::from(child), rows_at: 0, rows: 0 };
    let start_bytes = (4 * (n + 1)).next_multiple_of(PAGE);
    let start_at = block.try_alloc(start_bytes, PAGE).ok_or("the batch's block cannot hold the axis's starts")?;
    // SAFETY: the starts' pages lie in the batch's block, which outlives the work: it is waited for below.
    let starts = unsafe { rerail_device::device::wrap_host_memory(device, block.ptr::<u8>(start_at), start_bytes)? };
    let scan = Scan::owned(n)?;
    {
        let p = Held::of_bytes(params.bytes()).map_err(|e| format!("{e:?}"))?;
        let mut batch = Batch::new().map_err(|e| format!("{e:?}"))?;
        let pass = batch.pass().map_err(|e| format!("{e:?}"))?;
        resident(pass);
        let mut bufs = vec![set.whole(), &starts, &p.buffer];
        bufs.extend(binds.bound());
        pass.run_bytes(&count, &bufs, &[], groups(n + 1));
        scan.encode(pass, &starts)?;
        batch.finish().map_err(|e| format!("{e:?}"))?;
    }
    if views.cache_failed() != failed {
        return Err("the axis's reads found no room in the 16z cache".to_owned());
    }
    // SAFETY: the scan completed: its last value is the total.
    let total = unsafe { *block.ptr::<u32>(start_at + 4 * n) } as usize;
    // Alone in its block, with room for an index at every entry of its directory (`Part::over_key_runs`). Each column
    // its node cells, below `1 << 32` (decision 0724 §9): one run, of high bits 0.
    // With the child, `(n, a, c, f)`: the ids keyed, the field atom not (as the host's `NearestChild::solve`).
    let runs = usize::from(total > 0);
    let (out_rows, keys) = if child { Part::over_key_runs_of(crate::code_rule_dsl::facts::rows::Life::Run, 4, 3, total, runs) } else { Part::over_key_runs(crate::code_rule_dsl::facts::rows::Life::Run, 2, total, runs) };
    if total > 0 {
        keys.put(0, 0, 0);
    }
    if total > 0 {
        let needed = out_rows.rel().rows.needed.load(std::sync::atomic::Ordering::Relaxed);
        (params.rows_at, params.rows) = (out_rows.rows_at() as u64, total as u64);
        let out = out_rows.facts().block.device_buffer(device)?;
        let p = Held::of_bytes(params.bytes()).map_err(|e| format!("{e:?}"))?;
        let mut batch = Batch::new().map_err(|e| format!("{e:?}"))?;
        let pass = batch.pass().map_err(|e| format!("{e:?}"))?;
        resident(pass);
        let mut bufs = vec![set.whole(), &starts, &out, &p.buffer];
        bufs.extend(binds.bound());
        pass.run_bytes(&write, &bufs, &[], groups(n));
        batch.finish().map_err(|e| format!("{e:?}"))?;
        if views.cache_failed() != failed {
            return Err("the axis's reads found no room in the 16z cache".to_owned());
        }
        // Bounded by the relation's chunks (decision 0463): what the writer refused fails the solve, which the host
        // then makes.
        let now = out_rows.rel().rows.needed.load(std::sync::atomic::Ordering::Relaxed);
        if now != needed {
            return Err(format!("the axis's writer refused {} rows past its relation's chunks (decision 0463)", now.wrapping_sub(needed)));
        }
    }
    // SAFETY: the writes completed, every row below the total written.
    unsafe { out_rows.written(total as u32) };
    Ok(crate::code_rule_dsl::facts::nearest::SolvedOnDevice { start: start_at, rows: out_rows })
}

/// A relation's columns on the device: `rows` 64-bit values each, column-major.
pub(in crate::code_rule_dsl) struct DevRel {
    buffer: Held,
    pub(in crate::code_rule_dsl) rows: usize,
    pub(in crate::code_rule_dsl) cols: usize,
    /// Its relation's descriptor's offset in the block `buffer` binds (decision 0325): every relation the device
    /// reads or writes lies in a block, read through `rel_get` and written through `rows_at`. 0 for no relation:
    /// words a raw mode reads (a text's names, a test's verdict bits).
    pub(in crate::code_rule_dsl) at: u64,
    /// Its dead rows' delta's offset in that block (`Stage::r_dead`); 0 when it has none.
    pub(in crate::code_rule_dsl) dead: u64,
    /// The relation, when it is the device's own (`empty`): what the host reads it by once the device
    /// wrote it.
    part: Option<crate::code_rule_dsl::facts::rows::Part>,
    /// The block its relation lies in (none for words): where its indexes go (decision 0325 step 5).
    home: Option<std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>>,
    /// A view read in place (decision 0353 step 4d): its rows are read through the views' reads, and its relation
    /// (of no columns) holds its indexes alone.
    pub(in crate::code_rule_dsl) view: Option<crate::code_rule_dsl::facts::vtab::ViewInPlace>,
    /// Its descriptor's arity and base rows when it was made (Q265): a descriptor found otherwise later was
    /// overwritten, not misread.
    made: (u32, u32),
    /// Its first row: it is its relation's rows `from..from + rows`, read by their ids there (`Stage::r_from`): a
    /// fixpoint's delta, its head's rows past those it held, read in place (0353 step 6). 0 for every row.
    pub(in crate::code_rule_dsl) from: u32,
    /// The relation's holder, for one read where it lies in its block (`in_block`): what an index built into it keeps
    /// until its batch is done (`Building`, Q268).
    kept: Option<crate::code_rule_dsl::facts::rows::Part>,
    /// A `has` axis read off the tape (`DevRel::has`): its set's kind atoms, ascending, two words each; and its axis
    /// (`HasWalk::axis`: every kind, containment, reads none of them).
    has: Option<Words>,
    has_axis: u32,
    /// Its rows are its length as the device claims it, `rows` at most (`live`): a recursive component's relation that
    /// grows round after round within one launch (decision 0603 step 3).
    live: bool,
    /// A live relation's rows mapped and its indexes' buckets (`DevRel::mapped`): its indexes' room is for those rows,
    /// grown with them between its program's launches (`Batch::gate`'s rooms), where `rows` is its bound.
    mapped: Option<(usize, usize)>,
    /// The block its chain's far base lies in (decision 0353 step 6, `InBlock::far`), bound beside its own, and its
    /// chain's far link's offset in its own block (`InBlock::far_link_at`): the kernels read the link's base by block
    /// and offset, resolved among their bound blocks (`<ukl/rel_far.h>`, `rel_b`).
    far: Option<Held>,
    far_at: u64,
}

/// A relation's chain's far link (`DevRel::far_link`): the far base's block, and the link's buffer and offset.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct FarLink {
    pub far: Buffer,
    pub near: Buffer,
    pub at: u64,
}

/// The reference of far link `l` for `job` (`JobDesc::rf`, `wf`), its far base's block bound for the job beside the
/// link's (the kernel resolves the base among them); 0 for none.
fn reach_far(job: &mut Job, l: Option<&FarLink>) -> Result<u64, Error> {
    let Some(l) = l else { return Ok(0) };
    job.reach(&l.far, 0, false)?;
    job.reach(&l.near, l.at, false)
}

impl DevRel {
    /// Whether it is a `has` axis read off the tape (`DevRel::has`): a join shape's input kind (`setfix::device`).
    pub(in crate::code_rule_dsl) fn is_axis(&self) -> bool {
        self.has.is_some()
    }

    /// Whether its rows are its length as the device claims it (`live`): a join shape's input kind.
    pub(in crate::code_rule_dsl) fn is_live(&self) -> bool {
        self.live
    }

    /// `self`, its descriptor's arity and base rows noted as they are now (`made`).
    fn noted(mut self) -> DevRel {
        if self.home.is_some() {
            let r = self.relation();
            self.made = (r.arity, r.base_rows);
        }
        self
    }

    /// A relation of the device's own, of `cols` columns and `rows` rows, in a block of the device's
    /// (`Part::for_device`, decision 0325 step 5), every row the device's to write.
    pub(in crate::code_rule_dsl) fn empty(cols: usize, rows: usize) -> Result<DevRel, Error> {
        DevRel::empty_indexed(cols, rows, 1)
    }

    /// `empty` with room in its block for `indexes` indexes (`Part::for_device_indexed`): one for each key its readers
    /// probe it by, so none of them copies it (`Batch::index`).
    pub(in crate::code_rule_dsl) fn empty_indexed(cols: usize, rows: usize, indexes: usize) -> Result<DevRel, Error> {
        let part = crate::code_rule_dsl::facts::rows::Part::for_device_indexed(cols, rows, indexes).map_err(|_| Error::BackendCapacity)?;
        DevRel::of_part(part, cols, rows)
    }

    /// A handle to `part`, a relation of the device's own of `cols` columns and `rows` rows (`Part::for_device`'s).
    fn of_part(part: crate::code_rule_dsl::facts::rows::Part, cols: usize, rows: usize) -> Result<DevRel, Error> {
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let buffer = held_block(device, part.facts(), Box::new(part.facts().clone()))?;
        debug_assert_eq!(part.rows_at(), part.rel_at() + REL_ROWS as usize);
        let home = Some(part.facts().clone());
        Ok(DevRel { buffer, rows, cols, at: part.rel_at() as u64, dead: 0, part: Some(part), home, view: None, made: (0, 0), from: 0, kept: None, has: None, has_axis: 0, live: false, mapped: None, far: None, far_at: 0 }.noted())
    }

    /// A view of `cols` columns and `rows` rows read in place (decision 0353 step 4d): a relation of no columns of
    /// the device's own, which its indexes go in, and the view's directory, which its rows are read through.
    pub(in crate::code_rule_dsl) fn view(cols: usize, rows: usize, view: crate::code_rule_dsl::facts::vtab::ViewInPlace) -> Result<DevRel, Error> {
        let mut dev = DevRel::empty(0, rows)?;
        dev.cols = cols;
        dev.view = Some(view);
        Ok(dev)
    }

    /// `view`, its indexes in `home` (the view's own relation of no columns, which its source holds: decision 0478
    /// step 3), so a stratum finds the indexes any stratum before it built there.
    pub(in crate::code_rule_dsl) fn view_in(home: crate::code_rule_dsl::facts::rows::Part, cols: usize, rows: usize, view: crate::code_rule_dsl::facts::vtab::ViewInPlace) -> Result<DevRel, Error> {
        let mut dev = DevRel::of_part(home, 0, rows)?;
        dev.cols = cols;
        dev.view = Some(view);
        Ok(dev)
    }

    /// A `has` axis read off the tape (decision 0353 step 5): the batch's `node` view in place (`view`, of `nodes`
    /// rows) and its set's kind atoms `kinds`, ascending. It has no rows of its own: a stage probes it by one of its
    /// columns only (`Batch::by_has`), each binding's rows walked on the tape.
    /// `axis`: which ancestors are a node's (`HasWalk::axis`); of every kind (containment), its walks read no kind.
    pub(in crate::code_rule_dsl) fn has(nodes: usize, view: crate::code_rule_dsl::facts::vtab::ViewInPlace, kinds: &[i64], axis: u32) -> Result<DevRel, Error> {
        if kinds.len() >= 1 << HAS_AXIS || axis > 3 {
            return Err(Error::UnsupportedFeature("a walked axis's set past its stage's bits"));
        }
        // Nothing indexes it (`Batch::by_has` walks the tape): its relation of no columns has no room for an index.
        let part = crate::code_rule_dsl::facts::rows::Part::for_device_unindexed(nodes).map_err(|_| Error::BackendCapacity)?;
        let mut dev = DevRel::of_part(part, 0, nodes)?;
        dev.cols = 2;
        dev.view = Some(view);
        let set = Words::zeroed(2 * kinds.len().max(1))?;
        for (i, &k) in kinds.iter().enumerate() {
            set.set(2 * i, k as u32);
            set.set(2 * i + 1, (k >> 32) as u32);
        }
        dev.has = Some(set);
        dev.has_axis = axis;
        Ok(dev)
    }

    /// Whether it is a `has` axis read off the tape (`has`).
    pub(in crate::code_rule_dsl) fn is_has(&self) -> bool {
        self.has.is_some()
    }

    /// Makes the buffers a view's reads reach by address resident in `pass` (none for a relation).
    /// The buffer a job binds its relation by: its block's wrap as it is now (`Block::device_buffer`), not the one it
    /// was made with. A block an index's room grew past its wrap is wrapped anew, at another device address; on G15
    /// (the M3) one launch's writes through one wrap are not seen through another (`launch`), so every bind of a
    /// block takes its newest. Words (no block) bind their own buffer.
    fn wrap(&self) -> Result<Buffer, Error> {
        match &self.home {
            Some(home) => {
                let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
                Ok(home.block.device_buffer(device)?)
            }
            None => Ok(self.buffer.buffer.clone()),
        }
    }

    /// What `resident_in` makes resident: each a buffer the program's table of bases binds (decision 0737).
    pub(in crate::code_rule_dsl) fn resident_buffers(&self) -> Vec<Buffer> {
        let mut out: Vec<Buffer> = self.far.iter().map(|f| f.buffer.clone()).collect();
        if let Some(v) = &self.view {
            out.extend(v.buffers.iter().chain(v.fixed.iter()).cloned());
            out.extend(v.caches.iter().filter_map(|c| c.buffer.clone()));
        }
        out.extend(self.has.iter().map(|set| set.buffer().clone()));
        out
    }

    pub(in crate::code_rule_dsl) fn resident_in(&self, pass: &Pass) {
        if let Some(f) = &self.far {
            pass.use_read(&[&f.buffer]);
        }
        if let Some(v) = &self.view {
            let buffers: Vec<&Buffer> = v.buffers.iter().collect();
            pass.use_read(&buffers);
            pass.use_read_fixed(&v.fixed.iter().collect::<Vec<&Buffer>>());
            // The batch's 16z cache, at its lease's start.
            for cache in v.caches.iter().filter_map(|c| c.buffer.as_ref()) {
                pass.use_cache(cache, 0);
            }
        }
        if let Some(set) = &self.has {
            pass.use_read(&[set.whole()]);
        }
    }

    /// A test's relation of the device's own, `cols` columns and `rows` rows, each value `value(c, r)` written once
    /// where it lies.
    #[cfg(test)]
    fn written(cols: usize, rows: usize, value: impl Fn(usize, usize) -> i64) -> Result<DevRel, Error> {
        let dev = DevRel::empty(cols, rows)?;
        let rel = dev.part.as_ref().expect("its own").rel();
        for c in 0..cols {
            for r in 0..rows {
                // SAFETY: row `r` is claimed (`for_device`), and nothing else writes the relation yet.
                unsafe { rel.rows.put(r as u32, c, value(c, r)) };
            }
        }
        Ok(dev)
    }

    /// `words` 64-bit words a raw mode reads (not a relation), given by `fill`.
    pub(in crate::code_rule_dsl) fn words(words: usize, fill: impl FnOnce(&mut [i64])) -> Result<DevRel, Error> {
        let buffer = Held::new(8 * words.max(1))?;
        // SAFETY: the buffer holds at least `words` values, and nothing else refers to it yet.
        fill(unsafe { std::slice::from_raw_parts_mut(buffer.buffer.contents().cast::<i64>(), words) });
        Ok(DevRel::raw(buffer, words))
    }

    /// The words of `buffer`, `words` of them (not a relation).
    fn raw(buffer: Held, words: usize) -> DevRel {
        DevRel { buffer, rows: words, cols: 1, at: 0, dead: 0, part: None, home: None, view: None, made: (0, 0), from: 0, kept: None, has: None, has_axis: 0, live: false, mapped: None, far: None, far_at: 0 }
    }

    /// Whether it is a relation read where it lies (`in_block`): it holds the relation's block while it lives.
    #[cfg(test)]
    pub(in crate::code_rule_dsl) fn read_in_place(&self) -> bool {
        self.part.is_none() && self.view.is_none() && self.home.is_some()
    }

    /// A relation the device reads where it lies (decision 0325): `b`'s, of `cols` columns, bound by its block's own
    /// device buffer (which it keeps). Nothing is copied.
    pub(in crate::code_rule_dsl) fn in_block(b: &crate::code_rule_dsl::facts::rows::InBlock, cols: usize) -> Result<DevRel, Error> {
        assert!(b.at > 0, "a descriptor past the block's header");
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        // The block, the relation and its pages: not given back while the device reads them (decisions 0342, Q76).
        let buffer = held_block(device, &b.facts, Box::new(b.clone()))?;
        let far = b.far().map(|f| held_block(device, &f, Box::new(f.clone()))).transpose()?;
        let far_at = match (&far, b.far_link_at()) {
            (None, _) => 0,
            (Some(_), Some(at)) => at as u64,
            (Some(_), None) => return Err(Error::UnsupportedFeature("a far base of no far link in its block")),
        };
        // The link's reference, resolved as a kernel resolves it (`<ukl/rel_far.h>`, `ukl_ref`: the descriptor's first
        // byte and the offset from it), is the far base's descriptor in the far block.
        #[cfg(debug_assertions)]
        if let Some(f) = b.far() {
            // SAFETY: the far link's descriptor lies at `far_at` of `b`'s block, kept by `buffer`.
            let link = unsafe { &*b.facts.block.ptr::<rerail_blocks::relation::Relation>(far_at as usize) };
            let (d, off) = link.far().expect("a far link");
            let resolved = rerail_blocks::descriptor::host_base(d) + u64::from(link.base_block_at) + off as u64;
            let base = f.block.ptr::<u8>(off) as u64;
            debug_assert_eq!(resolved, base,"the far link's reference is its far base's ({:?})", rerail_blocks::descriptor::of_address(f.block.ptr::<u8>(0) as usize));
        }
        Ok(DevRel { buffer, rows: b.rows as usize, cols, at: b.at as u64, dead: b.dead as u64, part: None, home: Some(b.facts.clone()), view: None, made: (0, 0), from: 0, kept: b.part.clone(), has: None, has_axis: 0, live: false, mapped: None, far, far_at }.noted())
    }

    /// Its chain's far link (`<ukl/rel_far.h>`): its far base's block, which a kernel reading it binds, and the link's
    /// place, its own block's buffer and the link's offset there. None when its chain lies in its block alone.
    pub(in crate::code_rule_dsl) fn far_link(&self) -> Option<FarLink> {
        self.far.as_ref().map(|f| FarLink { far: f.buffer.clone(), near: self.buffer.buffer.clone(), at: self.far_at })
    }

    /// The buffer of its far base's block (`far`): `bound`, the buffer its own reads bind, when its chain lies in its
    /// block alone.
    pub(in crate::code_rule_dsl) fn far_or<'a>(&'a self, bound: &'a Buffer) -> &'a Buffer {
        self.far.as_ref().map_or(bound, |f| &f.buffer)
    }

    /// Its chain's far link's offset in its block (`far_link`), 0 when it has none.
    pub(in crate::code_rule_dsl) fn far_link_at(&self) -> u32 {
        if self.far.is_some() { self.far_at as u32 } else { 0 }
    }

    /// The reference of its far link for a job that reads it (`JobDesc::rf`, `wf`), its far base's block bound for the
    /// job: 0, none, when its chain lies in its block alone.
    fn far_reach(&self, job: &mut Job) -> Result<u64, Error> {
        reach_far(job, self.far_link().as_ref())
    }

    /// Rows `from..from + rows` of `b`'s relation, of `cols` columns, read where they lie (`in_block`): a fixpoint's
    /// delta, the rows its head took this round, past those it held (0353 step 6). Its readers read them by their ids
    /// in the head; an index of it is of them alone, and is told from the head's by its rows.
    pub(in crate::code_rule_dsl) fn in_block_from(b: &crate::code_rule_dsl::facts::rows::InBlock, cols: usize, from: usize, rows: usize) -> Result<DevRel, Error> {
        assert!(from + rows <= b.rows as usize, "rows {from}..{} of a relation of {}", from + rows, b.rows);
        let mut d = DevRel::in_block(b, cols)?;
        d.rows = rows;
        d.from = from as u32;
        Ok(d)
    }

    /// `self` read as live (`DevRel::live`): `rows` its bound, its rows its length as the device claims it.
    pub(in crate::code_rule_dsl) fn live(mut self) -> DevRel {
        self.live = true;
        self
    }

    /// `self` (live) with room for `rows` rows mapped of its bound, its indexes' `buckets` (a power of two): its rows'
    /// room grows as its program's rounds reach it (decision 0603, `Batch::gate`'s rooms), and its indexes' rows with
    /// it, their buckets as they are.
    pub(in crate::code_rule_dsl) fn mapped(mut self, rows: usize, buckets: usize) -> DevRel {
        assert!(self.live && rows <= self.rows && buckets.is_power_of_two(), "a live relation's {rows} rows mapped of {}", self.rows);
        self.mapped = Some((rows, buckets));
        self
    }

    /// The rows its indexes have room for: its mapped rows (a live relation mapped as reached), else its rows.
    fn index_rows(&self) -> usize {
        self.mapped.map_or(self.rows, |m| m.0)
    }

    /// The offset of its rows' length (`Rows::len`) in its block, for a job that reaches its buffer: a gate on its room.
    fn len_at(&self) -> u64 {
        self.rows_at()
    }

    /// What holds its relation: its own, or the one read in its block (none for words, or a test's relation no
    /// `Part` holds).
    fn holder(&self) -> Option<crate::code_rule_dsl::facts::rows::Part> {
        self.part.clone().or_else(|| self.kept.clone())
    }

    /// The order of its relation's directory on column `col` of its rows (`Relation::find_order`): a ranged scan's,
    /// searched where it lies (`Stage::g_how` 2). None for words, a view, or a delta of its rows.
    pub(in crate::code_rule_dsl) fn order_on(&self, col: u32) -> Option<u32> {
        if self.at == 0 || self.view.is_some() || self.has.is_some() || self.from != 0 || self.live {
            return None;
        }
        self.relation().find_order(&[u16::try_from(col).ok()?], self.rows as u32).map(|i| i as u32)
    }

    /// Its relation's descriptor.
    pub(in crate::code_rule_dsl) fn relation(&self) -> &rerail_blocks::relation::Relation {
        let home = self.home.as_ref().expect("a relation, not words");
        // SAFETY: `at` is a relation's descriptor in `home`'s block, which `home` keeps.
        unsafe { &*home.block.ptr::<rerail_blocks::relation::Relation>(self.at as usize) }
    }

    /// Its rows' descriptor's offset in its block: what a writer's `rows_at` takes.
    pub(in crate::code_rule_dsl) fn rows_at(&self) -> u64 {
        assert!(self.at != 0, "words, not a relation");
        self.at + REL_ROWS
    }

    /// The device memory it holds of its own: its relation's values, or its words; none for one read in another's
    /// block.
    pub(in crate::code_rule_dsl) fn bytes(&self) -> usize {
        match (&self.part, self.at) {
            _ if self.view.is_some() => 0,
            (Some(_), _) | (None, 0) => 8 * self.cols * self.rows,
            _ => 0,
        }
    }

    /// The buffer it is bound by: its block's, or its words'.
    pub(in crate::code_rule_dsl) fn held(&self) -> &Held {
        &self.buffer
    }

    /// Column `c`'s values, once the command buffer that wrote them completed: a relation of the device's own, read
    /// where it lies.
    pub(in crate::code_rule_dsl) fn column(&self, c: usize) -> Vector<i64> {
        let rel = self.part.as_ref().expect("a relation of the device's own").rel();
        (0..self.rows as u32).map(|r| rel.rows.get(r, c)).collect()
    }

    /// Words `0..n` (`words`, or a text's), once the command buffer that wrote them completed.
    pub(in crate::code_rule_dsl) fn word_slice(&self, n: usize) -> &[i64] {
        assert_eq!(self.at, 0, "a relation's values are read by column");
        // SAFETY: the buffer holds at least `n` words; the writer completed.
        unsafe { std::slice::from_raw_parts(self.buffer.buffer.contents().cast::<i64>(), n.min(self.rows)) }
    }
}

/// An atoms directory for the device (decision 0478 step 2b): its runs named by reference (decision 0740), the
/// same bytes the host reads, its block's device buffer; the atoms blocks its runs are in (each its device buffer,
/// made resident where a kernel reads through it, its descriptor's word in the launch's table), and the atoms it
/// holds, below `end`. Kept with the blocks until its batch's work completes.
pub(in crate::code_rule_dsl) struct DevAtoms {
    dir: (Buffer, u64),
    reads: Vec<Buffer>,
    end: std::cell::Cell<u32>,
    held: std::sync::Arc<rerail_blocks::atoms::AtomsDir>,
    keep: std::sync::Arc<dyn std::any::Any + Send + Sync>,
}

impl DevAtoms {
    /// The directory of `runs` (`Atoms::runs`), with the device's buffers of their blocks.
    pub(in crate::code_rule_dsl) fn new(runs: Vec<(rerail_blocks::atoms::Run, std::sync::Arc<rerail_blocks::block::Block>)>) -> Result<DevAtoms, Error> {
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let mut blocks: Vec<std::sync::Arc<rerail_blocks::block::Block>> = Vec::new();
        for (_, b) in &runs {
            if !blocks.iter().any(|k| std::sync::Arc::ptr_eq(k, b)) {
                blocks.push(b.clone());
            }
        }
        let reads: Vec<Buffer> = blocks.iter().map(|b| b.device_buffer(device)).collect::<Result<_, _>>().map_err(|_| Error::BackendCapacity)?;
        let only: Vec<rerail_blocks::atoms::Run> = runs.iter().map(|(r, _)| *r).collect();
        let end = only.iter().map(|r| r.end).max().unwrap_or(0);
        let dir = rerail_blocks::atoms::AtomsDir::new(&only);
        let dir_buf = dir.block().device_buffer(device).map_err(|_| Error::BackendCapacity)?;
        let dir_at = dir.root_at() as u64;
        let held = std::sync::Arc::new(dir);
        Ok(DevAtoms { dir: (dir_buf, dir_at), reads, end: std::cell::Cell::new(end), held, keep: std::sync::Arc::new(blocks) })
    }

    /// The atoms below which it holds every one.
    pub(in crate::code_rule_dsl) fn end(&self) -> u32 {
        self.end.get()
    }

    /// Its directory grown in place to `runs`, where they are its runs grown (`AtomsDir::grow`): its jobs, queued and
    /// launched, read the one directory, and a program binds it once. False where they are other runs.
    fn grow(&self, runs: &[(rerail_blocks::atoms::Run, std::sync::Arc<rerail_blocks::block::Block>)]) -> bool {
        let only: Vec<rerail_blocks::atoms::Run> = runs.iter().map(|(r, _)| *r).collect();
        let grown = self.held.grow(&only);
        if grown {
            self.end.set(self.end.get().max(only.iter().map(|r| r.end).max().unwrap_or(0)));
        }
        grown
    }

    /// The directory's reference for `job`, which reaches it and its runs' blocks: the references its entries hold
    /// (decision 0740) resolve against the blocks the launch binds, which are what its jobs use.
    fn reach(&self, job: &mut Job) -> Result<u64, Error> {
        for b in &self.reads {
            job.reach(b, 0, false)?;
        }
        job.reach(&self.dir.0, self.dir.1, false)
    }

    /// The atoms blocks made resident for `pass`'s dispatches after it.
    fn resident_buffers(&self) -> Vec<Buffer> {
        self.reads.clone()
    }

    fn resident_in(&self, pass: &Pass) {
        pass.use_read(&self.reads.iter().collect::<Vec<&Buffer>>());
    }
}

/// The store's one rolling cache on the device (decision 0478 steps 2d, 2e: the text tests' verdicts, the text
/// functions' texts): its block's device buffer and the cache's offset in it.
pub(in crate::code_rule_dsl) struct DevKept {
    cache: (Buffer, u64),
    /// Its block's bytes (address, length): what its jobs write (decision 0751).
    block: (usize, usize),
}

impl DevKept {
    /// `kept` (a store's atoms' `Kept`) for the device.
    pub(in crate::code_rule_dsl) fn new(kept: &crate::content_store::atoms::Kept) -> Result<DevKept, Error> {
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        Ok(DevKept { cache: (kept.block().device_buffer(device).map_err(|_| Error::BackendCapacity)?, kept.at() as u64), block: (kept.block().base_ptr() as usize, kept.block().reserved()) })
    }
}

/// Rows a copy reads or writes: a binding table's (its stride its capacity) or a relation's (its rows).
pub(in crate::code_rule_dsl) enum Rows<'a> {
    Table(&'a Table),
    Rel(&'a DevRel),
}

impl Rows<'_> {
    /// Its buffer, its rows (a table's capacity, a relation's rows), and its descriptors' offsets: the relation's
    /// and its rows' (0 for a table, column-major).
    /// A table's values' offset in its buffer too (`Table::lies`; 0 for a relation).
    fn of(&self) -> Result<(Buffer, usize, u64, u64, u64), Error> {
        match self {
            Rows::Table(t) => {
                let (b, at) = t.lies();
                Ok((b, t.room(), 0, 0, at))
            }
            Rows::Rel(r) => {
                assert!(r.at != 0, "a copy of words, not a relation");
                Ok((r.wrap()?, r.rows, r.at, r.rows_at(), 0))
            }
        }
    }
}

/// A destination column of a copy: a source column, or a constant.
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) enum Col {
    From(usize),
    Const(i64),
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CopyParams {
    konst: [i64; 16],
    src: [u32; 16],
    n: u32,
    ncols: u32,
    src_stride: u32,
    dst_stride: u32,
    dst_off: u32,
    count_slot: u32,
    /// A source relation's first row (`DevRel::from`): its row `t` is its id `src_from + t`.
    src_from: u32,
    pad: u32,
    /// Where its rows go past `dst_off` when `flags & 1`: a word an earlier phase wrote (`Batch::append_rows`).
    off: u64,
    src_at: u64,
    dst_rows_at: u64,
    /// A source view read in place (`Stage::v_dir`, `r_view`; 0: none).
    v_dir: u64,
    r_view: u32,
    flags: u32,
}

const _: () = assert!(std::mem::size_of::<CopyParams>() == 264);

/// An index's key pass's parameters (`ix_key_one`'s `IxP`): the rows, the key's columns, the relation's descriptor's
/// offset in its block, the buckets' mask, each key column, and a view read in place (its directory's reference and
/// number; 0: a relation).
#[repr(C)]
struct IxParams {
    n: u32,
    ncols: u32,
    at: u64,
    mask: u64,
    cols: [u32; 8],
    dir: u64,
    kind: u64,
    /// The relation's first row (`DevRel::from`): the index is of its rows `from..from + n`, by their ids.
    from: u32,
    pad: u32,
}

const _: () = assert!(std::mem::size_of::<IxParams>() == 80);

impl IxParams {
    fn bytes(&self) -> &[u8] {
        // SAFETY: `repr(C)` integers with no padding (its size asserted).
        unsafe { std::slice::from_raw_parts((self as *const IxParams).cast::<u8>(), std::mem::size_of::<IxParams>()) }
    }
}

/// A relation's index on key columns, the relation's own (decision 0325 step 5): its number in the relation's
/// directory, read by `rel_group`. A view's relation of no values whose block had no room for it is a new one
/// (`fresh`), which the probes then read: the view's rows are read through the view's reads, as before.
pub(in crate::code_rule_dsl) struct DevIndex {

    pub(in crate::code_rule_dsl) index: u32,
    pub(in crate::code_rule_dsl) rows: usize,
    fresh: Option<std::rc::Rc<DevRel>>,
    /// Whether this call built it (a sort made), or found it the relation's already.
    pub(in crate::code_rule_dsl) built: bool,
    /// No index, a walk on the tape: 1 the `child` view probed by its parent, the parent's children (`by_parent`); 2 a
    /// `has` axis probed by its node, 3 by its ancestor (`by_has`); 4 a view's own row by its id (`by_own`); 5 the
    /// `node` view's rows of a kind, its batches' lists (`by_kind`); 0 an index.
    walk: u32,
    /// Its block's buffer, taken once the index has its room, and its builder's bind; the block is held by it. Its
    /// probes bind the block's wrap as it is when they are encoded (`DevRel::wrap`): a block grown past its wrap
    /// since, by another index's room, is wrapped anew.
    buffer: Held,
    /// The relation's columns it is by (`Batch::index`'s `cols`), to find it again (`Batch::again`).
    pub(in crate::code_rule_dsl) cols: Vec<usize>,
    /// A walk by kind's table (`walk` 5, `by_kind`): its reference, in the view's directory's block.
    table: u64,
}

impl DevIndex {
    /// How it is read: 0 an index, 1 `child` by its parent, 2 a `has` axis by its node, 3 by its ancestor (`walk`).
    pub(in crate::code_rule_dsl) fn walk(&self) -> u32 {
        self.walk
    }

    /// The relation its probes read: `rel`, or a view's new relation of no values it was built on.
    pub(in crate::code_rule_dsl) fn of<'a>(&'a self, rel: &'a DevRel) -> &'a DevRel {
        self.fresh.as_deref().unwrap_or(rel)
    }
}

/// An index's last bucket offset before its build writes it (its rows, `ix_offs_one`): never a count of rows.
const UNBUILT: u32 = u32::MAX;

/// The byte in its block of index room `room`'s last bucket offset: its rows once built.
fn last_offset(room: &rerail_blocks::relation::IndexRoom) -> usize {
    room.offs + 4 * (room.mask as usize + 1)
}

/// The buffer of `home`'s block as it is now (reaching what it holds now), the block kept with it.
fn bound(home: &std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>) -> Result<Held, Error> {
    let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
    held_block(device, home, Box::new(home.clone()))
}

/// The buffer of `facts`' block as it is now, `keep` kept with it, and the block held by its own region (decision
/// 0491 step 3): a launch that binds it pins that region by the kernel's access.
fn held_block(device: &rerail_device::device::Device, facts: &std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, keep: Box<dyn std::any::Any + Send + Sync>) -> Result<Held, Error> {
    Ok(Held::of_block(facts.block.device_buffer(device)?, rerail_blocks::region::whole(&facts.block), keep))
}

/// A stage's screen (decision 0488, `Stage::screen`): the probed relation's key `key`'s column's kept filter, a
/// `rerail_blocks::bloom::Bloom` at byte `at` of `held` (the filter's block, bound where it lies: nothing copied).
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct Screen {
    pub(in crate::code_rule_dsl) held: std::rc::Rc<Held>,
    pub(in crate::code_rule_dsl) at: u32,
    pub(in crate::code_rule_dsl) key: u32,
}

/// `def_unit`'s slot in a document's first rows (`views::UNIT_VIEW`, the last), which `join_stages.uglykl`'s
/// `UNIT_VIEW` (20) names and the join program's Rust reads (`join_program::UNIT_VIEW`).
const UNIT_VIEW: usize = rerail_reads::views::UNIT_VIEW;
const _: () = assert!(UNIT_VIEW == 20 && matches!(rerail_reads::views::VIEWS[UNIT_VIEW].as_bytes(), b"view_unit"));

/// Where a walked axis's stage holds its axis (`HasWalk::axis`): its set size's (`Stage::v_nset`) top two bits, as
/// the join programs read it (`HAS_AXIS`).
pub(in crate::code_rule_dsl) const HAS_AXIS: u32 = 30;

/// A stage's probed relation `rel` (and its index, read by keys) into its fields.
fn bind_right(stage: &mut Stage, rel: &DevRel, index: Option<&DevIndex>) {
    stage.nr = rel.rows as u32;
    stage.r_from = rel.from;
    stage.r_len = u32::from(rel.live);
    stage.r_at = rel.at;
    stage.r_dead = rel.dead;
    // A relation reads none: a stage bound before to a view reads its new relation, not the view.
    (stage.v_dir, stage.r_view) = rel.view.as_ref().map_or((0, 0), |v| (v.dir, v.kind));
    stage.v_parent = 0;
    // The set's size, its axis in the top bits (`HAS_AXIS`): of every kind, each node is in it, its words not read.
    // The set by its reference (decision 0740), as `v_dir`.
    (stage.v_set, stage.v_nset, stage.v_has) = rel.has.as_ref().map_or((0, 0, 0), |set| (set.reference().expect("a has axis's set, in a block"), if rel.has_axis == 3 { u32::MAX } else { (rel.has_axis << HAS_AXIS) | (set.len / 2) as u32 }, 0));
    if let Some(ix) = index {
        stage.r_index = ix.index;
        // Walks of the tape (`DevIndex::walk`): a parent's children (1), a `has` climb or subtree (2, 3), a node's own
        // row by its id (4).
        // The `node` view by its kind (5): its batches' lists, by its table (`KindTable`, in the directory's block).
        // `def_unit` by its unit (6): the unit's nodes.
        stage.v_parent = match ix.walk {
            1 => 1,
            4 => 2,
            5 => 3,
            6 => 4,
            _ => 0,
        };
        if ix.walk == 5 {
            stage.v_set = ix.table;
        }
        stage.v_has = if matches!(ix.walk, 2 | 3) { ix.walk - 1 } else { 0 };
    }
}

/// An index whose builder runs in a batch: marked built (`Relation::index_built`) once the batch's work completes.
struct Building {
    home: std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>,
    rel: *const rerail_blocks::relation::Relation,
    /// The relation, held until the batch's work, which writes its index into it, is done (Q268): its last holder
    /// otherwise gives its descriptor and chunks back to the block's free list (`Held`'s drop, decision 0342) while the
    /// index is still being built, and the free list's links and the next relation made there are written over it.
    _holds: Option<crate::code_rule_dsl::facts::rows::Part>,
    room: rerail_blocks::relation::IndexRoom,
    /// The relation's descriptor as it was once the index was reserved (Q265): checked before the index is marked
    /// built, so a descriptor something overwrote meanwhile names what changed instead of being followed.
    before: Vec<u8>,
    /// Its builder's work all queued in the batch: one that is not (an error before it was) gives its room back when
    /// the batch is done, never marked built.
    encoded: bool,
    /// Its work committed, and so told to its block (`Facts::ix`, `InFlight`): another batch's probe takes it.
    queued: bool,
    /// Its program is held (`Batch::held`): told to no other batch until it launches, as no submission committed
    /// before then holds its work.
    held: bool,
    /// Whether it was queued after a gate (`Batch::gate`): not built when the gate stopped its program.
    gated: bool,
    /// Queued after its program's round ends (`Batch::round_end`): its program's round count, and how many ends lie
    /// before it. It is built only where the program passed them: one stopped at an earlier end (no new rows, or handed
    /// back to the CPU, decision 0657) never ran its phase, and its room goes back.
    behind: Option<Behind>,
    /// A live relation's (`DevRel::live`): of its rows as a round claimed them, never marked built (a reader of the
    /// relation as it lies finds none of its rows' count).
    live: bool,
    /// The buffer its builder binds the block by: what this batch's probes of it bind too. Metal orders two launches
    /// by the buffers both bind, and a wrap of the block made after it (the block grown, `Block::device_buffer`) is
    /// another buffer, which the build's writes are not ordered before.
    buffer: Option<Buffer>,
    /// The view its builder reads its keys through, when the relation is a view's home (decision 0478 step 3): a 16z
    /// view's reads go through its batch's cache, and one that found no room there read the dead entry, so the index
    /// holds wrong keys (`misread`).
    view: Option<crate::code_rule_dsl::facts::vtab::ViewInPlace>,
    /// The program its builder's last job launched in (`Ran::ctl`), once launched: whether it built the index whole.
    whole: Option<Built>,
}

/// A program a builder ran in, read once its work completes: whether it built its indexes whole. A program stops
/// early where a gate stops it (`Batch::gate`), which comes alone in its level after everything queued before it, so
/// the builders before it ran (and those after are `Building::gated`); or where a size script's claim passes its
/// arena (decision 0603 step 5), which may be at any level, before a builder's last phase: none of its builders is
/// built then. Nor is any where a push passed its queue's room.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct Built {
    ctl: std::sync::Arc<Words>,
    /// Its program's last phase, its phases, and that phase's items (`Ran`'s): whether it ran to its end.
    last: usize,
    phases: usize,
    items: u32,
}

impl Built {
    /// Whether the program built its indexes whole. Read after its work completed.
    pub(in crate::code_rule_dsl) fn whole(&self) -> bool {
        let flags = self.ctl.get(6);
        flags & (1 | 32) == 0 && self.ctl.get(3) == 0
    }

    /// Whether the program ran to its end, its indexes built whole: `whole`, and its last phase's items all done
    /// (`programs_done`'s reading). A chain that spent its dispatches with a phase left stops with no flag set and
    /// launches again where it went on, its builds' later phases (the rows, after their buckets' starts) not yet run:
    /// a batch that took one then read its buckets' starts over rows never written (2026-11-27: a walk on the CPU
    /// device read row ids of 4e9 out of an index of 1,532,744 rows reserved 61 ms before, never marked built).
    pub(in crate::code_rule_dsl) fn complete(&self) -> bool {
        let want = match self.ctl.get(10 + self.phases + self.last) {
            0 => self.items,
            w => w,
        };
        self.whole() && self.ctl.get(10 + self.last) == want
    }
}

/// A program's round count (its word, read once its work is done) and the round ends an index's build lies behind.
#[derive(Clone)]
struct Behind(std::rc::Rc<dyn Fn() -> u32>, u32);

impl Building {
    /// Whether its builder ran: no round end it lies behind stopped its program. The device counts the end that stops
    /// it too (`round_one`), so the count is past the index's ends only where the program went on past them. Where a gate
    /// stopped it just after the end before the index, it counts as not built: given back, and built again by a later
    /// batch.
    fn ran(&self) -> bool {
        self.behind.as_ref().is_none_or(|Behind(round, ends)| round() > *ends)
    }

    /// Whether its builder's reads of its view found no room in their batch's cache (read once its work is done): its
    /// buckets then hold the dead entry's keys, and the index is never marked built, nor read by a taker
    /// (`InFlight::whole`). Marked, it stayed in the view's home, which every stratum's batch shares, and their probes
    /// by its key found nothing (t50 step 9, Metal at 512 MB: `param`'s probe of a `child` view lost half a chunk's
    /// rows, every run).
    fn misread(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.cache_failed() > v.failed)
    }

    /// Its relation's descriptor's offset in its block: what its `InFlight` is found by.
    fn at(&self) -> usize {
        self.home.block.offset_of(self.rel)
    }

    /// No longer in flight: its block's list forgets it (under the block's index lock, `held`). Whether another
    /// batch took it meanwhile (`InFlight::lent`).
    fn forget(&self, held: &mut Vec<crate::code_rule_dsl::facts::rows::InFlight>) -> bool {
        let mut lent = false;
        if self.queued {
            let at = self.at();
            held.retain(|f| {
                let this = f.at == at && f.room.index == self.room.index;
                lent |= this && f.lent > 0;
                !this
            });
        }
        lent
    }

    /// The descriptor's bytes now.
    fn descriptor(rel: *const rerail_blocks::relation::Relation) -> Vec<u8> {
        // SAFETY: a relation's descriptor in a block its `home` keeps; plain words.
        unsafe { std::slice::from_raw_parts(rel.cast::<u8>(), std::mem::size_of::<rerail_blocks::relation::Relation>()) }.to_vec()
    }

    /// Panics, naming the words that changed, when the descriptor's arity, base rows or index directory are not as
    /// they were, or its index count went down (nothing else changes them while an index builds).
    fn check(&self, origin: &str) {
        use rerail_blocks::relation::Relation;
        use std::mem::{offset_of, size_of};
        let now = Building::descriptor(self.rel);
        let fixed = [(offset_of!(Relation, arity), 4), (offset_of!(Relation, base_rows), 4), (offset_of!(Relation, indexes), size_of::<rerail_blocks::RelSpan<rerail_blocks::relation::Index>>())];
        // An index count only grows: another index reserved meanwhile adds one.
        let count = |b: &[u8]| u32::from_le_bytes(b[offset_of!(Relation, nindex)..][..4].try_into().unwrap());
        if fixed.iter().all(|&(at, n)| now[at..at + n] == self.before[at..at + n]) && count(&now) >= count(&self.before) {
            return;
        }
        let words = |b: &[u8]| b.as_chunks::<8>().0.iter().map(|w| format!("{:016x}", u64::from_le_bytes(*w))).collect::<Vec<_>>().join(" ");
        let changed: Vector<usize> = (0..now.len() / 8).filter(|&k| now[8 * k..8 * k + 8] != self.before[8 * k..8 * k + 8]).map(|k| 8 * k).collect();
        let h = self.home.block.header();
        panic!(
            "a relation's descriptor overwritten while its index was built (Q265): {origin}, at {} of a block of kind {} at {:p} ({} used of {}), index {} (buckets at {}, rows at {}, {} rows); bytes changed at {changed:?}\n  before {}\n  now    {}",
            self.home.block.offset_of(self.rel), h.kind, self.home.block.base_ptr(), self.home.block.used(), self.home.block.reserved(), self.room.index, self.room.offs, self.room.rows, self.room.rows_n, words(&self.before), words(&now)
        );
    }
}

/// A relation's rows' descriptor's offset from its own (`rerail_blocks`' layout).
const REL_ROWS: u64 = std::mem::offset_of!(rerail_blocks::relation::Relation, rows) as u64;

/// A binding table on the device: `slots` columns of `cap` 64-bit values, column-major.
/// The device buffers' budget left in the process (other lanes hold theirs: the syntax side's tapes most).
/// What the device joins may still lease of the device's budget: their own leases count (`relational_bytes_left`).
pub(in crate::code_rule_dsl) fn device_bytes_left() -> usize {
    super::metal_backend::relational_bytes_left()
}

/// Gives this thread's pooled free buffers back to the budget (after a refusal for capacity).
pub(in crate::code_rule_dsl) fn give_back() {
    rerail_accel::gpu::shared::drop_free();
}

pub(in crate::code_rule_dsl) struct Table {
    /// Its buffer: a placed table's a placeholder until its batch is done, its batch's one (`Batch::placeholder`).
    buffer: std::sync::Arc<Held>,
    /// Its rows' first byte in its buffer: past 0 for a table in a slab's words (`Table::one`).
    at: u64,
    /// Its rows' room; a placed table's, what its rows were guessed to be (its items, and its program's arena).
    pub(in crate::code_rule_dsl) cap: usize,
    pub(in crate::code_rule_dsl) slots: usize,
    /// Where a placed table lies (`Batch::table`): its program's arena, as its producer's size script placed it.
    place: Option<std::rc::Rc<Place>>,
}

/// A table its program places in its arena (decision 0603 step 5): its producer's size script claims its room from
/// the rows the level's scan counted, and writes where it is and its rows' room (`rec`); the jobs that read it, at
/// their levels' start, take them from there.
struct Place {
    /// `[its offset in the arena in 8-byte units and one, its rows' room]`, the device's.
    rec: Rec,
    /// The arena it lies in, once its program launched (`run_program`): read back through it.
    arena: std::cell::RefCell<Option<std::rc::Rc<Held>>>,
    /// Its order against other jobs' tables (`Job::order`): a key no reference has.
    key: u64,
    /// Whether its batch is done (`Batch::finish`): it lies where its size script placed it, read there as a table
    /// is (`Table::lies`), its rows' room as the device wrote it (`Table::room`).
    fixed: std::cell::Cell<bool>,
}

/// Where the keys of placed tables start (`Place::key`): past any reference (its descriptor below
/// `descriptor::MAX`, 2^24).
const PLACE_KEYS: u64 = 1 << 62;

/// A placed table's record (`Place::rec`): two words of its batch's slab of records (`Batch::rec`). A record a buffer
/// was a lease each, its ledger found by address at each bind: a wave of a chunk's units places tens of thousands of
/// tables (decision 0724 §9).
struct Rec {
    slab: std::rc::Rc<Words>,
    at: usize,
}

/// A union `append_rows` makes: its sources (each a table, its room, its count's words and slot, its columns), the
/// union, and the words and slot its total goes to.
pub(in crate::code_rule_dsl) type AppendRows<'a> = (&'a [(&'a Table, usize, &'a Words, usize, &'a [Col])], &'a Table, (&'a Words, usize));

/// The records a slab holds (`Batch::rec`).
const RECS_A_SLAB: usize = 1024;

impl Rec {
    fn get(&self, i: usize) -> u32 {
        self.slab.get(self.at + i)
    }
    /// Its slab's buffer, which a program that reads or writes it binds.
    fn buffer(&self) -> &Buffer {
        self.slab.buffer()
    }
    /// Its first word's reference (decision 0740): its slab's block's descriptor, and the word's offset there.
    fn reference(&self) -> Result<u64, Error> {
        Ok(self.slab.reference()? + 4 * self.at as u64)
    }
}

impl Table {
    pub(in crate::code_rule_dsl) fn new(slots: usize, cap: usize) -> Result<Table, Error> {
        Ok(Table { buffer: std::sync::Arc::new(Held::new((8 * slots.max(1) * cap.max(1)).max(8))?), at: 0, cap: cap.max(1), slots, place: None })
    }


    /// Whether its batch's programs place it (`Batch::table`), its batch not done: its rows' room is the device's.
    pub(in crate::code_rule_dsl) fn placed(&self) -> bool {
        self.place.as_ref().is_some_and(|p| !p.fixed.get())
    }

    /// Whether its program sized it (`Batch::table`): its room is its rows, before and after its batch is done, so it
    /// never overflows.
    pub(in crate::code_rule_dsl) fn device_sized(&self) -> bool {
        self.place.is_some()
    }

    /// Its rows' room: a placed table's of a batch done, as the device wrote it; else its own.
    pub(in crate::code_rule_dsl) fn room(&self) -> usize {
        match &self.place {
            Some(p) if p.fixed.get() => (p.rec.get(1) as usize).max(1),
            _ => self.cap,
        }
    }

    /// Its buffer, and its values' offset in it: a placed table of a batch done, its arena's, where it lies.
    fn lies(&self) -> (Buffer, u64) {
        match &self.place {
            Some(p) if p.fixed.get() => {
                let at = p.rec.get(0) as u64;
                assert!(at > 0, "a placed table its batch never placed");
                (p.arena.borrow().as_ref().expect("its arena").buffer.clone(), 8 * (at - 1))
            }
            _ => (self.buffer.buffer.clone(), self.at),
        }
    }

    /// Its reference as `job` reaches it (`lies`).
    fn reach_by(&self, job: &mut Job, write: bool) -> Result<u64, Error> {
        let (b, at) = self.lies();
        job.reach(&b, at, write)
    }

    /// The key its jobs are ordered by (`Job::order`): its buffer's reference (`at`), or its place's key.
    fn key(&self, at: u64) -> u64 {
        self.place.as_ref().map_or(at, |p| p.key)
    }

    /// The table's one row `values` (a rule's first table: its preset slots), in `slab`'s words: a run's first
    /// table was a lease of its own (decision 0724 §9's units make tens of thousands of runs).
    pub(in crate::code_rule_dsl) fn one(slab: &mut WordsSlab, slots: usize, values: &[i64]) -> Result<Table, Error> {
        let w = slab.piece(2 * slots.max(1))?;
        let t = Table { buffer: w.held, at: 4 * w.at as u64, cap: 1, slots, place: None };
        // SAFETY: the words hold `slots.max(1)` values at an 8-byte boundary, and nothing else refers to them yet.
        let out = unsafe { std::slice::from_raw_parts_mut(t.buffer.buffer.contents().cast::<u8>().add(t.at as usize).cast::<i64>(), slots.max(1)) };
        out.fill(0);
        out[..values.len()].copy_from_slice(values);
        Ok(t)
    }

    /// A table of `n` rows its maker writes on the host (`write`: its values, a slot's `cap` of them after another's,
    /// and `cap`): a class's rows (`setfix::device::run_classes`), where the program would have written them.
    pub(in crate::code_rule_dsl) fn written(slots: usize, n: usize, write: impl FnOnce(&mut [i64], usize)) -> Result<Table, Error> {
        let t = Table::new(slots, n.max(1))?;
        // SAFETY: the buffer holds `slots.max(1) * cap` values, and nothing else refers to it yet (not placed, no job).
        let out = unsafe { std::slice::from_raw_parts_mut(t.buffer.buffer.contents().cast::<i64>(), slots.max(1) * t.cap) };
        write(out, t.cap);
        Ok(t)
    }

    /// A table of the rows `rows` (row-major, `slots` values a row): a test's round of rows.
    #[cfg(test)]
    pub(in crate::code_rule_dsl) fn of_rows(slots: usize, rows: &[i64]) -> Result<Table, Error> {
        let n = rows.len() / slots;
        let t = Table::new(slots, n)?;
        // SAFETY: the buffer holds `slots * cap` values, and nothing else refers to it yet.
        let out = unsafe { std::slice::from_raw_parts_mut(t.buffer.buffer.contents().cast::<i64>(), slots * t.cap) };
        for (i, row) in rows.chunks(slots).enumerate() {
            for (c, &v) in row.iter().enumerate() {
                out[c * t.cap + i] = v;
            }
        }
        Ok(t)
    }

    /// Slot `slot`'s first `n` values, once the command buffer that wrote them completed: a placed table's where its
    /// size script placed it.
    pub(in crate::code_rule_dsl) fn column(&self, slot: usize, n: usize) -> &[i64] {
        if let Some(p) = &self.place {
            let (at, cap) = (p.rec.get(0) as usize, p.rec.get(1) as usize);
            let arena = p.arena.borrow();
            let Some(a) = arena.as_ref().filter(|_| at > 0) else { return &[] };
            assert!(8 * (at - 1 + self.slots * cap) <= a.buffer.length() as usize, "a placed table past its arena");
            // SAFETY: its producer placed it in the arena (`at - 1` words in, `cap` values a slot, within the arena:
            // asserted), which its place holds; the writer completed, and the arena is never freed while held.
            return unsafe { std::slice::from_raw_parts(a.buffer.contents().cast::<i64>().add(at - 1 + slot * cap), n.min(cap)) };
        }
        // SAFETY: the table holds `cap` values per slot and `n <= cap`; the writer completed.
        unsafe { std::slice::from_raw_parts(self.buffer.buffer.contents().cast::<u8>().add(self.at as usize).cast::<i64>().add(slot * self.cap), n.min(self.cap)) }
    }

    /// Slot `slot`'s first `n` values rewritten in place by `f` (a made text's arena value to its symbol), once the
    /// command buffer that wrote them completed and before any that reads them is committed.
    pub(in crate::code_rule_dsl) fn rewrite(&self, slot: usize, n: usize, mut f: impl FnMut(i64) -> i64) {
        let (base, n) = match &self.place {
            Some(p) => {
                let (at, cap) = (p.rec.get(0) as usize, p.rec.get(1) as usize);
                let arena = p.arena.borrow();
                let Some(a) = arena.as_ref().filter(|_| at > 0) else { return };
                assert!(8 * (at - 1 + self.slots * cap) <= a.buffer.length() as usize, "a placed table past its arena");
                // SAFETY: as `column`'s; the arena is never freed while the table's place holds it.
                (unsafe { a.buffer.contents().cast::<i64>().add(at - 1 + slot * cap) }, n.min(cap))
            }
            // SAFETY: the table holds `cap` values per slot.
            None => (unsafe { self.buffer.buffer.contents().cast::<i64>().add(slot * self.cap) }, n.min(self.cap)),
        };
        for i in 0..n {
            // SAFETY: within the slot's `n` values (above); no reference to the buffer is held, and no command reads
            // or writes it now (the caller's).
            unsafe { base.add(i).write(f(base.add(i).read())) };
        }
    }

    pub(in crate::code_rule_dsl) fn bytes(&self) -> usize {
        8 * self.slots.max(1) * self.cap
    }
}

/// Words the host writes before a submission and reads after it: a rule's row counts per table (`totals`) and its
/// fused steps' counts (`counters`). The device writes them too, and holders share them (`Rc`), so no reference to
/// the buffer is ever made: each word is read or written through its address, one access at a time.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct Words {
    held: std::sync::Arc<Held>,
    /// Its first word's place in the buffer: past 0 for words of a slab (`WordsSlab`).
    at: usize,
    pub(in crate::code_rule_dsl) len: usize,
}

/// Words of one buffer, carved for the runs of one encoding (`Run::new`), each run's words a lease of their own
/// before: a wave of a chunk's units makes tens of thousands of runs (decision 0724 §9). The host writes a slab's
/// words before any program that binds it is encoded, and reads them once its batch is done, as each run's own.
pub(in crate::code_rule_dsl) struct WordsSlab {
    held: Option<(std::sync::Arc<Held>, usize)>,
}

/// The words a slab holds.
const WORDS_A_SLAB: usize = 4096;

impl WordsSlab {
    pub(in crate::code_rule_dsl) fn new() -> WordsSlab {
        WordsSlab { held: None }
    }

    /// `len` words, zero: the slab's next, or a lease of their own past a slab's.
    pub(in crate::code_rule_dsl) fn zeroed(&mut self, len: usize) -> Result<Words, Error> {
        if len.max(1) > WORDS_A_SLAB / 4 {
            return Words::zeroed(len);
        }
        self.piece(len)
    }

    /// `len` words a job's kernels write before they read them: the slab's next, or a lease of their own past a
    /// slab's, its words as the pool left them (decision 0603's write before read).
    fn scratch(&mut self, len: usize) -> Result<Words, Error> {
        if len.max(1) > WORDS_A_SLAB / 4 {
            return Ok(Words { held: std::sync::Arc::new(Held::new((4 * len).max(4))?), at: 0, len });
        }
        self.piece(len)
    }

    /// The slab's next `len` words, at a 16-byte boundary (a kernel's 64-bit and vector reads of them aligned).
    pub(in crate::code_rule_dsl) fn piece(&mut self, len: usize) -> Result<Words, Error> {
        let len1 = len.max(1).next_multiple_of(4);
        if self.held.as_ref().is_none_or(|(_, used)| used + len1 > WORDS_A_SLAB) {
            let w = Words::zeroed(WORDS_A_SLAB)?;
            self.held = Some((w.held, 0));
        }
        let (held, used) = self.held.as_mut().expect("a slab");
        let w = Words { held: std::sync::Arc::clone(held), at: *used, len };
        *used += len1;
        Ok(w)
    }
}

impl Words {
    pub(in crate::code_rule_dsl) fn zeroed(len: usize) -> Result<Words, Error> {
        let held = Held::new((4 * len).max(4))?;
        let w = Words { held: std::sync::Arc::new(held), at: 0, len };
        if len > 0 {
            // SAFETY: the buffer's `len` words, new: no command buffer uses them yet.
            unsafe { std::ptr::write_bytes(w.word(0), 0, len) };
        }
        Ok(w)
    }

    /// Its buffer, which a launch that reads or writes its words binds.
    pub(in crate::code_rule_dsl) fn buffer(&self) -> &Buffer {
        &self.held.buffer
    }

    /// Its buffer, bound whole: words of their own, not a slab's (a kernel reads them from the buffer's start).
    fn whole(&self) -> &Buffer {
        assert_eq!(self.at, 0, "a slab's words bound as a buffer of their own");
        &self.held.buffer
    }

    /// Its held buffer, bound whole (`whole`), as a launch's capture reads it (`join_capture::Reached`).
    fn held_whole(&self) -> &Held {
        assert_eq!(self.at, 0, "a slab's words bound as a buffer of their own");
        &self.held
    }

    /// Its byte `off`'s place in its buffer.
    fn byte(&self, off: u64) -> u64 {
        4 * self.at as u64 + off
    }

    /// Its byte `off`'s address as `job` reaches it.
    fn reach(&self, job: &mut Job, off: u64, write: bool) -> Result<u64, Error> {
        job.reach(&self.held.buffer, self.byte(off), write)
    }

    /// Its first word's reference (decision 0740): its block's descriptor, and the word's offset there.
    fn reference(&self) -> Result<u64, Error> {
        Ok(reference(&self.held.buffer)? + self.byte(0))
    }

    /// A set head's dedup statistics (decision 0747): the words `ST_*` name. Its round's held hits; its last round's
    /// rows in, firsts, held hits and kept; its round's rows its held filter may hold, and its last round's; its rounds;
    /// where `hashed`, its batch's HyperLogLog registers (`Sketch`'s format, a word each), made by its claim's hash pass
    /// and emptied by its clear; and its held rows' filter (`bloom`'s format, `kept_words_for(held_keys)`, none where 0),
    /// emptied as its map is made and added to by every placing, which its hash pass probes. Its words past its header
    /// are written on the device before any read: none is zeroed here.
    ///
    /// Its keys are sampled by their hash (`ST_SAMPLE`, 1 in `2^sample`); its held filter holds its sample's keys.
    pub(in crate::code_rule_dsl) fn stats(hashed: bool, held_keys: usize, sample: u32) -> Result<Words, Error> {
        let hw = if held_keys == 0 { 0 } else { crate::code_rule_dsl::logic::bloom::kept_words_for(held_keys >> sample) };
        let len = ST_HF + 2 * hw;
        let w = Words { held: std::sync::Arc::new(Held::new(4 * len)?), at: 0, len };
        for i in 0..ST_REG {
            w.set(i, 0);
        }
        w.set(ST_HASHED, u32::from(hashed));
        w.set(ST_HFW, hw as u32);
        w.set(ST_SAMPLE, sample);
        Ok(w)
    }

    /// Word `i`'s address in the shared buffer.
    fn word(&self, i: usize) -> *mut u32 {
        assert!(i < self.len, "word {i} of {}", self.len);
        // SAFETY: within the buffer, which holds `at + len` words.
        unsafe { self.held.buffer.contents().cast::<u32>().add(self.at + i) }
    }

    pub(in crate::code_rule_dsl) fn set(&self, i: usize, v: u32) {
        // SAFETY: a word of the buffer, aligned (the buffer is page-aligned); the host writes it only while no
        // command buffer that reads or writes it runs.
        unsafe { self.word(i).write(v) }
    }

    /// Word `i`, once the command buffers that write it completed.
    pub(in crate::code_rule_dsl) fn get(&self, i: usize) -> u32 {
        // SAFETY: as `set`'s: a word of the buffer, no command buffer writing it running.
        unsafe { self.word(i).read() }
    }

    /// A reader of word `i` that holds its buffer (a gate's room's growth reads a round's count with it, between
    /// launches: `RoomGrow`).
    pub(in crate::code_rule_dsl) fn reader(&self, i: usize) -> impl Fn() -> u32 + 'static {
        assert!(i < self.len, "word {i} of {}", self.len);
        let b = self.held.buffer.clone();
        let i = self.at + i;
        // SAFETY: as `get`'s: word `i` of the buffer it holds, read once no command buffer writing it runs.
        move || unsafe { b.contents().cast::<u32>().add(i).read() }
    }
}

/// A set head's dedup statistics' words (`Words::stats`, the join program's `dedup::ST_*`): its round's held hits; its
/// last round's rows in, firsts, held hits, kept; its round's held filter's hits, its last round's; its rounds; whether
/// it keeps registers; its held filter's words; its registers; its held filter (two words a filter word).
pub(in crate::code_rule_dsl) const ST_HELD: usize = 0;
pub(in crate::code_rule_dsl) const ST_LAST: usize = 1;
pub(in crate::code_rule_dsl) const ST_MAY: usize = 5;
pub(in crate::code_rule_dsl) const ST_LAST_MAY: usize = 6;
pub(in crate::code_rule_dsl) const ST_ROUNDS: usize = 7;
pub(in crate::code_rule_dsl) const ST_HASHED: usize = 8;
pub(in crate::code_rule_dsl) const ST_HFW: usize = 9;
pub(in crate::code_rule_dsl) const ST_SAMPLE: usize = 10;
pub(in crate::code_rule_dsl) const ST_REG: usize = 12;
pub(in crate::code_rule_dsl) const ST_HF: usize = ST_REG + 256;

/// An automaton the device reads (a test's table, a regex's replacement automata) where the automata block holds it
/// (decision 0478 step 2c): the block's device buffer (a no-copy wrap), bound at the automaton's offset. Nothing is
/// uploaded; the automata it lies in are held while it is.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct DevBytes {
    buffer: Buffer,
    at: u64,
    _of: std::sync::Arc<crate::code_rule_dsl::text::automata::Automata>,
}

impl DevBytes {
    pub(in crate::code_rule_dsl) fn of(a: &crate::code_rule_dsl::text::automata::Automaton) -> Result<DevBytes, Error> {
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let of = crate::code_rule_dsl::text::automata::automata();
        let buffer = of.block().device_buffer(device).map_err(|_| Error::BackendCapacity)?;
        Ok(DevBytes { buffer, at: a.at as u64, _of: of })
    }
}

/// A batch's text arena: the texts its text functions make (`TEXTFN`), shared by every job in the batch. Its first
/// word is an atomic bump of the bytes given out, which counts on past the end, so a full arena says how much its
/// jobs wanted; its second, its capacity. Address space (`rerail_device::device::Reserved`, host-read: on Metal the
/// host's pages, wrapped over the bytes mapped) whose pages are mapped as its texts reach them: a phase whose texts
/// found it full parks, and the host maps twice what they wanted (`grow`) and launches the program again, which runs
/// the phase again (decision 0603's fewer reruns). Where it cannot grow (an allocation of its first bytes), the run
/// runs again in a batch whose arena is as big as its jobs wanted, or on the host past the device's text arena.
pub(in crate::code_rule_dsl) struct Arena {
    reserved: Arc<Reservation>,
    cap: std::cell::Cell<usize>,
    /// Its texts kept one value a content (`Arena::canonical`, decision 0659), or none.
    canon: Option<Canon>,
}

/// A recursive component's made texts, one arena value a text (decision 0659): an open-addressed table of its texts'
/// offsets, by a hash of their bytes. A text is written with its length before it (four bytes, little-endian), and
/// the table holds its bytes' offset plus one (a word: the device has no 64-bit compare-and-swap). A kernel that made
/// a text looks it up there (`canon_text`): one found, its value is that one's; else its own is put there. So two
/// rounds' equal texts are one value, and a set head's dedup, its indexes and its anti-joins, which compare words,
/// compare texts. Its header: [places - 1, texts, full, 0]; its places after. Address space mapped as it fills, as the
/// arena's is, and grown between launches by the host (`Arena::grow`), its texts placed again.
struct Canon {
    reserved: Arc<Reservation>,
}

/// A canonical table's places to start with, and its header's bytes.
const CANON_START: usize = 1 << 12;
const CANON_HEADER: usize = 16;

/// A canonical place's word claimed in a dispatch (its stamp, where plain data is not shared within one: `canon_text`),
/// whose text's offset and one is in the place's word of the offsets after the places.
const CANON_STAMPED: u32 = 1 << 31;

/// The words of a canonical table's place: its own, and where plain data is not shared within a dispatch, its
/// offset's after the places (`canon_text`'s other form).
fn canon_words() -> usize {
    if rerail_accel::gpu::shared::join_shares_within_dispatch() { 1 } else { 2 }
}

/// The dispatches a program's phase takes: one, or two where plain data is not shared within a dispatch (its finisher
/// the next dispatch's one group, `UKL_CHAIN_LATER`).
fn phase_dispatches() -> u32 {
    if rerail_accel::gpu::shared::join_shares_within_dispatch() { 1 } else { 2 }
}

/// A program's chain's stamp (`ProgP::stamp`, `ctl[5]`): its dispatches' stamps are it and their numbers, none another
/// chain's since the counter last wrapped, and never 0. Read where plain data is not shared within a dispatch alone.
fn chain_stamp(dispatches: u32) -> u32 {
    // state: bookkeeping (the stamps the process's chains used)
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    let at = NEXT.fetch_add(dispatches.saturating_add(2), std::sync::atomic::Ordering::Relaxed);
    at.max(1)
}

/// A canonical text's hash (`canon_text`'s): FNV-1a of its bytes, 32 bits.
fn canon_hash(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5u32, |h, &b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

impl Canon {
    fn words(&self) -> *mut u32 {
        self.reserved.buffer().contents().cast::<u32>()
    }

    fn header(&self, k: usize) -> u32 {
        // SAFETY: the header's words, mapped from the start; read between launches.
        unsafe { *self.words().add(k) }
    }

    fn set_header(&self, k: usize, v: u32) {
        // SAFETY: as `header`'s; no command buffer is using the table.
        unsafe { *self.words().add(k) = v };
    }

    fn places(&self) -> usize {
        self.header(0) as usize + 1
    }

    fn place(&self, i: usize) -> *mut u32 {
        // SAFETY: place `i` below `places()`, mapped.
        unsafe { self.words().add(CANON_HEADER / 4 + i) }
    }

    /// Place `i`'s text's offset and one (0: none), its stamp's offset where a dispatch claimed it (`CANON_STAMPED`).
    fn entry(&self, i: usize) -> usize {
        // SAFETY: place `i` and its offset's word, below `places()`, mapped; between launches.
        let e = unsafe { *self.place(i) };
        if e & CANON_STAMPED != 0 { unsafe { *self.place(self.places() + i) as usize } } else { e as usize }
    }
}

/// A batch's arena, to start with: most strata make few texts.
pub(in crate::code_rule_dsl) const ARENA_START: usize = 64 << 10;

/// A text arena's address space: the device's text arena (its bytes past it run on the host), within the 32-bit
/// bump of its header.
fn text_arena_max() -> usize {
    rerail_accel::budget::metal_share(64 << 20).clamp(ARENA_START, u32::MAX as usize / 2)
}

/// Address space (`rerail_device::device::reserve`) held as a pooled lease is (decision 0491 step 2): by a ledger
/// found at its host address (`rerail_blocks::ledger::Tracked`). A submission that binds it holds it, so what drops it
/// while queued work reads it (an arena, a room, a sort's) lets it go only once that work completes; and a job's
/// buffers in it are ones the ledger knows (`Pass::hold_for_later`'s check), as a block's and a lease's are.
type Reservation = rerail_blocks::ledger::Tracked<Recycled>;

/// A reservation that, let go (once the work that read it completed: `Tracked`), waits for the next of its size
/// (`IDLE_RESERVED`) instead of being unmapped: a batch's arena was 4 GB of address space reserved, mapped and
/// unmapped each batch, about 0.36 s of the head's on-CPU 52.5 s on m3's `all` (2026-11-28). Its pages hold what
/// its last user wrote: nothing reads a reservation's bytes before it writes them (a header, a claim's counts and
/// tables, a canonical table, a sort's histogram: each written or cleared by its own setup or kernels). Checked so
/// (2026-11-29): each reused one's mapped bytes filled with 0xA5, this crate's tests passed and the head's findings on
/// m3's `all` were the same rows.
pub(in crate::code_rule_dsl) struct Recycled {
    reserved: Option<rerail_device::device::Reserved>,
    key: IdleKey,
}

/// What an idle reservation is taken for: its address space's bytes, whether the host reads it, and its device's
/// backend. A test's join device may be Metal for one batch and the CPU for the next: a Metal reservation's address is
/// a GPU address, which the CPU's kernels cannot follow (one was taken by a CPU batch, whose scan wrote at it).
#[derive(Clone, Copy, PartialEq, Eq)]
struct IdleKey {
    bytes: usize,
    host_reads: bool,
    device: std::mem::Discriminant<rerail_device::device::Device>,
}

impl std::ops::Deref for Recycled {
    type Target = rerail_device::device::Reserved;
    fn deref(&self) -> &rerail_device::device::Reserved {
        self.reserved.as_ref().expect("a reservation until dropped")
    }
}

impl Drop for Recycled {
    fn drop(&mut self) {
        let Some(r) = self.reserved.take() else { return };
        let mut idle = IDLE_RESERVED.lock().expect("the idle reservations");
        let held: usize = idle.iter().map(|(_, r)| r.mapped()).sum();
        if idle.len() < IDLE_RESERVED_MAX && held + r.mapped() <= IDLE_RESERVED_BYTES {
            idle.push((self.key, r));
        }
    }
}

/// Reservations let go, the last let go last: the next `reserve` of the same (`IdleKey`) takes one (a batch's arena, a
/// text arena, a sort's room).
// state: bookkeeping (address space the process keeps mapped between batches, as a device pool's idle buffers)
static IDLE_RESERVED: std::sync::Mutex<Vec<(IdleKey, rerail_device::device::Reserved)>> = std::sync::Mutex::new(Vec::new());
/// At most this many idle reservations, and this many of their mapped bytes.
const IDLE_RESERVED_MAX: usize = 16;
const IDLE_RESERVED_BYTES: usize = 256 << 20;

/// Unmaps the idle reservation let go first (`rerail_accel::gpu::shared::set_evictor`): whether there was one. Never
/// waits for the lock (an evictor is called from inside allocations).
fn evict_idle_reserved() -> bool {
    let Ok(mut idle) = IDLE_RESERVED.try_lock() else { return false };
    if idle.is_empty() {
        return false;
    }
    let gone = idle.remove(0);
    drop(idle);
    drop(gone);
    true
}

/// `rerail_device::device::reserve`, its `bytes` of address space tracked from its first byte (a buffer the host
/// cannot read is found by no address: nothing binds it by one): an idle one of the same (`Recycled`), mapped to
/// `mapped` at least, where there is one.
fn reserve(device: &rerail_device::device::Device, bytes: usize, mapped: usize, host_reads: bool) -> Result<Reservation, Error> {
    reserve_as(device, bytes, mapped, host_reads, true)
}

/// `reserve`, taking an idle one only where `recycle`: a first arena a test sizes is mapped to its size alone, as a
/// fresh one is (an idle one is mapped as far as its last batch's claims reached, so the test's claims never park).
fn reserve_as(device: &rerail_device::device::Device, bytes: usize, mapped: usize, host_reads: bool, recycle: bool) -> Result<Reservation, Error> {
    static EVICTOR: std::sync::Once = std::sync::Once::new();
    EVICTOR.call_once(|| rerail_accel::gpu::shared::set_evictor(evict_idle_reserved));
    let key = IdleKey { bytes, host_reads, device: std::mem::discriminant(device) };
    let idle = if recycle {
        let mut idle = IDLE_RESERVED.lock().expect("the idle reservations");
        idle.iter().rposition(|(k, _)| *k == key).map(|i| idle.remove(i).1)
    } else {
        None
    };
    let r = match idle {
        Some(r) if r.map(mapped).map_err(|_| Error::BackendCapacity)? => r,
        _ => rerail_device::device::reserve(device, bytes, mapped, host_reads).map_err(|_| Error::BackendCapacity)?,
    };
    let base = r.buffer().contents().cast::<u8>();
    let len = if base.is_null() { 1 } else { bytes };
    Ok(rerail_blocks::ledger::Tracked::new(Recycled { reserved: Some(r), key }, base, len))
}

/// A buffer the host cannot read (a reservation for the device alone, whose contents are none: on the M1 Max's Metal,
/// a sparse buffer's private storage), as `Binds` binds it: its reservation's own descriptor (decision 0740), since no
/// host address finds its block, and the buffer.
#[derive(Clone)]
struct DeviceOnly(u32, Buffer);

impl DeviceOnly {
    /// `r`'s, where the host cannot read it; none where it can (`reference` finds its block at its host address).
    fn of(r: &Reservation) -> Result<Option<DeviceOnly>, Error> {
        let b = r.buffer();
        if !b.contents().is_null() {
            return Ok(None);
        }
        Ok(Some(DeviceOnly(r.ledger().descriptor(), b)))
    }
}

impl Arena {
    pub(in crate::code_rule_dsl) fn new(cap: usize) -> Result<Arena, Error> {
        let cap = cap.clamp(16, u32::MAX as usize / 2);
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let reserved = reserve(device, 16 + cap.max(text_arena_max()), 16 + cap, true)?;
        let arena = Arena { reserved: Arc::new(reserved), cap: std::cell::Cell::new(cap), canon: None };
        arena.header(0, 0);
        arena.header(1, cap as u32);
        Ok(arena)
    }

    /// An arena whose texts are kept one value a content (`Canon`, decision 0659): a recursive component's, whose set
    /// heads keep made texts.
    pub(in crate::code_rule_dsl) fn canonical(cap: usize) -> Result<Arena, Error> {
        let mut arena = Arena::new(cap)?;
        // At most a place a text of four bytes or more (its length is four), twice over.
        let most = (text_arena_max() / 2).next_power_of_two().max(CANON_START);
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let k = canon_words();
        let reserved = reserve(device, CANON_HEADER + 4 * k * most, CANON_HEADER + 4 * k * CANON_START, true)?;
        let canon = Canon { reserved: Arc::new(reserved) };
        // SAFETY: its first places' bytes (and their offsets'), mapped; nothing uses the table yet.
        unsafe { std::ptr::write_bytes(canon.words(), 0, CANON_HEADER / 4 + k * CANON_START) };
        canon.set_header(0, (CANON_START - 1) as u32);
        arena.canon = Some(canon);
        Ok(arena)
    }

    /// Its canonical table's buffer, where its texts are kept one value a content.
    pub(in crate::code_rule_dsl) fn canon_buffer(&self) -> Option<Buffer> {
        self.canon.as_ref().map(|c| c.reserved.buffer())
    }

    /// The canonical text at `at` (its bytes' offset) of `len` bytes, found in the table or put there: the value of
    /// the one there. None when the table has no place left.
    fn canon_insert(&self, c: &Canon, at: usize, len: usize) -> Option<i64> {
        let bytes = self.text(ARENA_TEXT | ((at as i64) << 24) | len as i64)?;
        let mask = c.places() - 1;
        let h = canon_hash(bytes) as usize;
        for probe in 0..=mask {
            let i = (h + probe) & mask;
            let e = c.entry(i);
            if e == 0 {
                unsafe { *c.place(i) = at as u32 + 1 };
                c.set_header(1, c.header(1) + 1);
                return Some(ARENA_TEXT | ((at as i64) << 24) | len as i64);
            }
            let (eat, elen) = (e - 1, self.len_at(e - 1));
            if elen == len && self.text(ARENA_TEXT | ((eat as i64) << 24) | elen as i64) == Some(bytes) {
                return Some(ARENA_TEXT | ((eat as i64) << 24) | elen as i64);
            }
        }
        None
    }

    /// The length written before a canonical text whose bytes are at `at`.
    fn len_at(&self, at: usize) -> usize {
        let mut w = [0u8; 4];
        // SAFETY: the four bytes before a canonical text's, within the arena; read between launches.
        unsafe { std::ptr::copy_nonoverlapping(self.base().add(16 + at - 4), w.as_mut_ptr(), 4) };
        u32::from_le_bytes(w) as usize
    }

    /// Its canonical table placed again in `places` places (mapped further), every text in it. Between launches.
    fn canon_regrow(&self, c: &Canon, places: usize) -> Result<bool, Error> {
        let k = canon_words();
        if !c.reserved.map(CANON_HEADER + 4 * k * places).map_err(|_| Error::BackendCapacity)? {
            return Ok(false);
        }
        let old = c.places();
        // The table's offsets, placed again at once.
        let texts: Vec<usize> = (0..old).map(|i| c.entry(i)).filter(|&e| e != 0).collect();
        // SAFETY: the places (and their offsets') mapped now; no command buffer is using the table.
        unsafe { std::ptr::write_bytes(c.place(0), 0, k * places) };
        c.set_header(0, (places - 1) as u32);
        c.set_header(1, 0);
        c.set_header(2, 0);
        for e in texts {
            let len = self.len_at(e - 1);
            self.canon_insert(c, e - 1, len).ok_or(Error::BackendCapacity)?;
        }
        Ok(true)
    }

    /// Its header's word `k` set to `v` (no command buffer that uses the arena pending).
    fn header(&self, k: usize, v: u32) {
        // SAFETY: the 16 bytes of header, mapped from the start; no command buffer is using the arena.
        unsafe { *self.base().cast::<u32>().add(k) = v };
    }

    fn base(&self) -> *mut u8 {
        self.reserved.buffer().contents().cast::<u8>()
    }

    /// The buffer its jobs reach now (a wrapped arena's last wrap: `grow` makes another, at another address).
    pub(in crate::code_rule_dsl) fn buffer(&self) -> Buffer {
        self.reserved.buffer()
    }

    /// Its room for texts, past its header.
    pub(in crate::code_rule_dsl) fn cap(&self) -> usize {
        self.cap.get()
    }

    /// Room for twice what its jobs wanted, mapped further between launches where it has less (another program of
    /// the batch's may have grown it already): false where it cannot be (past its address space, or an allocation
    /// that cannot grow).
    pub(in crate::code_rule_dsl) fn grow(&self) -> Result<bool, Error> {
        // Its canonical table full, or half full: four times the places, its texts placed again (decision 0659).
        if let Some(c) = &self.canon
            && (c.header(2) != 0 || 2 * c.header(1) as usize > c.places())
            && !self.canon_regrow(c, 4 * c.places())?
        {
            return Ok(false);
        }
        let wanted = self.wanted();
        let room = (2 * wanted).min(u32::MAX as usize / 2);
        if wanted > room {
            return Ok(false);
        }
        if room <= self.cap() {
            return Ok(true);
        }
        if !self.reserved.map(16 + room).map_err(|_| Error::BackendCapacity)? {
            return Ok(false);
        }
        let cap = (self.reserved.mapped() - 16).min(u32::MAX as usize / 2);
        self.cap.set(cap);
        self.header(1, cap as u32);
        Ok(true)
    }

    /// The bytes its jobs asked for (past `cap` when it filled), once they completed.
    pub(in crate::code_rule_dsl) fn wanted(&self) -> usize {
        // SAFETY: the header's first word, read once the command buffers that write it completed.
        unsafe { *self.base().cast::<u32>() as usize }
    }

    /// `bytes` put into the arena by the host, between batches (no command buffer writing it is pending): their
    /// value, or none when it has no room.
    pub(in crate::code_rule_dsl) fn put(&self, bytes: &[u8]) -> Option<i64> {
        let off = self.wanted();
        if let Some(c) = &self.canon {
            // Its length first, then its bytes; the one there already where it is (decision 0659).
            if off + 4 + bytes.len() > self.cap() || bytes.len() > 0xff_ffff {
                return None;
            }
            // SAFETY: as below, four bytes more.
            unsafe {
                std::ptr::copy_nonoverlapping((bytes.len() as u32).to_le_bytes().as_ptr(), self.base().add(16 + off), 4);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.base().add(16 + off + 4), bytes.len());
            }
            self.header(0, (off + 4 + bytes.len()) as u32);
            return self.canon_insert(c, off + 4, bytes.len());
        }
        if off + bytes.len() > self.cap() || bytes.len() > 0xff_ffff {
            return None;
        }
        // SAFETY: `bytes.len()` bytes within `cap` past the header, mapped; no command buffer is using the arena (the
        // caller's between batches).
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.base().add(16 + off), bytes.len()) };
        self.header(0, (off + bytes.len()) as u32);
        Some(ARENA_TEXT | ((off as i64) << 24) | bytes.len() as i64)
    }

    /// The text of arena value `v` (`ARENA_TEXT`'s), once the command buffers that made it completed.
    pub(in crate::code_rule_dsl) fn text(&self, v: i64) -> Option<&[u8]> {
        if v & ARENA_TEXT == 0 || v == -1 {
            return None;
        }
        let (off, len) = (((v as u64) >> 24 & ((1 << 39) - 1)) as usize, (v & 0xff_ffff) as usize);
        if off + len > self.cap() {
            return None;
        }
        // SAFETY: within the arena's `cap` bytes past its header, mapped; its pages stay where they are as it grows.
        Some(unsafe { std::slice::from_raw_parts(self.base().add(16 + off), len) })
    }
}

/// What a batch did: its command buffers, dispatches, the GPU's time on them, and the host's CPU encoding them.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::code_rule_dsl) struct Done {
    pub(in crate::code_rule_dsl) submissions: u32,
    pub(in crate::code_rule_dsl) dispatches: u32,
    pub(in crate::code_rule_dsl) gpu_seconds: f64,
    /// Levels run (`Batch::flush`): the jobs queued between two dependencies, their phases in a program.
    pub(in crate::code_rule_dsl) levels: u32,
    /// Stages screened by their relation's kept filter (`Stage::screen`, decision 0488).
    pub(in crate::code_rule_dsl) screened: u32,
    /// Whether a gate stopped its program (`Batch::gate`): the work after it is undone.
    pub(in crate::code_rule_dsl) stopped: bool,
    /// Whether a round's end ended its program (`Batch::round_end`): a round made no rows.
    pub(in crate::code_rule_dsl) ended: bool,
    /// Whether a round's end stopped it past its rounds.
    pub(in crate::code_rule_dsl) past_rounds: bool,
    /// Whether a round's end handed its component back to the CPU (`round_end`'s `narrow`, decision 0657): a round
    /// that did less work than a round on the device costs.
    pub(in crate::code_rule_dsl) narrow: bool,
    /// Whether a size script parked past its program's arena (decision 0603 step 5), an arena whose pages could not
    /// be mapped further, with `stopped`; the bytes its claims wanted. The batch's next programs' arenas are twice
    /// that at least (`Batch::arena_floor`).
    pub(in crate::code_rule_dsl) arena_full: bool,
    pub(in crate::code_rule_dsl) arena_wanted: usize,
    /// Its programs' launches again (decision 0674): a chain's next, where its dispatches ended with phases left, and an
    /// arena's, where a size script parked and the arena's pages were mapped for it.
    pub(in crate::code_rule_dsl) relaunches: u32,
    pub(in crate::code_rule_dsl) remaps: u32,
    /// Its remaps of a gate's rooms (`Batch::gate_rooms`): rows mapped as a recursive component's rounds reach them.
    pub(in crate::code_rule_dsl) room_remaps: u32,
    /// Of those, the ones that grew a lattice head's key map (its keys placed again by the program's tail).
    pub(in crate::code_rule_dsl) maps_grown: u32,
    /// Its programs' phases run (their dispatches), over all their launches, and a launch's chain's dispatches, the
    /// least of its programs'.
    pub(in crate::code_rule_dsl) taken: u64,
    pub(in crate::code_rule_dsl) launch_items: u64,
    /// Its chains' dispatches as run past their starts, their groups, those of one group (`Report::chained`).
    pub(in crate::code_rule_dsl) chained: [u64; 3],
    /// Its programs launched (each once, then its relaunches and remaps).
    pub(in crate::code_rule_dsl) programs: u32,
    /// Whether a program was not launched because it reached a block through two of its wraps (`launch`): its
    /// encoding grew the block past the wrap it had bound. Nothing of it ran; its caller encodes it again
    /// (`Batch::again_on_rewrap`), whose binds take the grown wrap.
    pub(in crate::code_rule_dsl) rewrapped: bool,
}

/// Work encoded into one submission at a time, committed at `commit_open` and `finish`; every submission runs on the
/// process's queue, in order. Its stages, maps, text rows, dedups, copies and indexes are queued (`queue`), a level
/// at a time between two dependencies (`flush`, decision 0601), into its program (decision 0603): every level up to
/// the next launch made at once, or the commit, in one launch.
pub(in crate::code_rule_dsl) struct Batch {
    pass: Option<Pass>,
    /// The level's jobs, not in its program yet (`queue`), each boxed: a job is large, and a level of a wave of units
    /// queues hundreds (decision 0724 §9), each grow of a vector of them moving every one.
    #[allow(clippy::vec_box)]
    queued: Vec<Box<Job>>,
    /// What they read and write, by phase, and the memory they reach (`Queued`): a job's order against them is found
    /// by lookups, not a read of every one (a wave of a chunk's units queues hundreds a level).
    queued_ix: Queued,
    /// What the jobs queued since the program was last built reach, held from their queueing until its kit holds them
    /// (`Kit::held`, decision 0491 step 2): the submission open at their queueing commits before it launches.
    queued_held: Arc<rerail_blocks::ledger::Fence>,
    /// The levels flushed since the program last launched (`flush`, `run_program`, decision 0603).
    program: Program,
    /// A level's encoding failed partway (`flush`: a lease refused): its program is dropped unlaunched, and the batch
    /// launches nothing more and fails at `finish` (its strata on the CPU).
    spoiled: bool,
    /// The programs launched since the last `finish`: read when their work is done.
    programs: Vec<Ran>,
    /// Programs that go on from one before them (`Program::continues`), launched once every program before them is
    /// whole (`finish`, decision 0679): one launched before then would read what its predecessor's later phases write
    /// (its placed tables, its counts, its indexes) while a park or a next chain of it was still to run.
    held: Vec<Ran>,
    committed: Vec<Submitted>,
    done: Done,
    dummy: Held,
    /// The texts its jobs' text functions make, made the first time a job asks.
    arena: Option<std::rc::Rc<Arena>>,
    arena_cap: usize,
    /// Whether its arena, once made, keeps its texts one value a content (`texts_canonical`): a batch whose heads'
    /// made texts are found (`found_heads`), their rows made distinct by value.
    canon_texts: bool,
    /// The indexes its work builds, marked built when it is done: those queued before a gate that stopped
    /// (`gated` then) alone.
    building: Vec<Building>,
    /// The submissions of indexes other batches build that this one's stages read (`InFlight`): waited for at its finish,
    /// and one the device failed fails this batch too.
    borrowed: Vec<(Submitted, crate::code_rule_dsl::facts::rows::Whole)>,
    /// Whether a gate was queued since the last `finish`.
    gated: bool,
    /// Whether its caller encodes a program again that reached a block through two wraps (`Done::rewrapped`);
    /// else such a program fails the batch.
    again_on_rewrap: bool,
    /// The round ends queued in the open program (`Building::behind`).
    ends: Option<Behind>,
    /// The atoms directory its text kernels read symbols' bytes through (decision 0478 step 2e), made the first
    /// time a stage reads a symbol's text and made again when the store's atoms have grown past it.
    atoms: Option<std::rc::Rc<DevAtoms>>,
    /// The store's one rolling cache, for the verdicts and texts its text kernels keep (decision 0478 step 2e).
    kept: Option<std::rc::Rc<DevKept>>,
    /// The node view its text stages read nodes' texts through (`OPND_NODE`): the node reads' batch's (`node_texts`).
    node_texts: Option<DevRel>,
    /// The relations its work writes in their blocks, each with its rows' `needed` before (decision 0463): a row
    /// its kernels could not write, past the chunks its relation holds, fails the batch, named.
    written: Vec<Written>,
    /// The tables it placed (`table`), counted: their keys.
    places: u64,
    /// Its placed tables' records' slab (`rec`), and the records of it taken.
    recs: Option<(std::rc::Rc<Words>, usize)>,
    /// Its jobs' scratch words (`Batch::scratch`): a lease of their own each before.
    scratch: WordsSlab,
    /// Its placed tables' buffer until they are placed (`table`): one, not a lease a table.
    placeholder: Option<std::sync::Arc<Held>>,
    /// Its programs' arenas' bytes at least (`arena_floor`).
    floor: usize,
    /// Its programs' arena (decision 0603 step 5), made at its first launch; the tables placed in it, fixed where
    /// they lie when the batch is done (`Place::fixed`).
    pool: Option<std::rc::Rc<Held>>,
    made: Vec<std::rc::Rc<Place>>,
    /// Whether its arena is address space whose pages are mapped as its claims reach them (`arena_reserved`), and
    /// that arena once made.
    reserve_arena: bool,
    /// Whether the host reads its arena's placed tables (`arena_reserved`'s): on Metal a wrapped arena then.
    host_reads: bool,
    reserved: Option<std::sync::Arc<Reservation>>,
    /// Where its launches are captured for the join lab, and what selects them (`join_capture`, read once a batch).
    capture: Option<super::join_capture::Config>,
    /// Where it captures: the stage records its jobs queued, a witness's write after its stage; the runs' labels
    /// count theirs (`join_capture::Label::records`).
    pub(in crate::code_rule_dsl) records: usize,
}

/// A relation a batch's kernels write (`Batch::written`).
struct Written {
    home: std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>,
    /// The relation, held until the batch is done, as `Building`'s (Q268): its descriptor is read then, and the
    /// kernels write its rows meanwhile.
    _holds: Option<crate::code_rule_dsl::facts::rows::Part>,
    at: u64,
    rows: usize,
    needed: u32,
    what: &'static str,
}

impl Batch {
    /// The atoms directory its text kernels read through: the one it has, unless `end` (the store's atoms now) is
    /// past it, then `make`'s, the one before kept until the work that reads it completes.
    pub(in crate::code_rule_dsl) fn atoms(&mut self, runs: Vec<(rerail_blocks::atoms::Run, std::sync::Arc<rerail_blocks::block::Block>)>) -> Result<(), Error> {
        let end = runs.iter().map(|(r, _)| r.end).max().unwrap_or(0);
        if self.atoms.as_ref().is_some_and(|a| a.end() >= end || a.grow(&runs)) {
            return Ok(());
        }
        // The one before goes: a pass that binds its buffers holds them until its work completes (decision 0491 step 2).
        self.atoms = Some(std::rc::Rc::new(DevAtoms::new(runs)?));
        Ok(())
    }

    /// The store's one rolling cache its text kernels keep verdicts and texts in, made the first time one asks.
    pub(in crate::code_rule_dsl) fn kept(&mut self, make: impl FnOnce() -> Result<DevKept, Error>) -> Result<(), Error> {
        if self.kept.is_none() {
            self.kept = Some(std::rc::Rc::new(make()?));
        }
        Ok(())
    }

    /// The node view (`Source::node_texts_in_place`) its text stages read nodes' texts through (`OPND_NODE`): the one
    /// it has where that is the same directory.
    pub(in crate::code_rule_dsl) fn node_texts(&mut self, view: crate::code_rule_dsl::facts::vtab::ViewInPlace) -> Result<(), Error> {
        if self.node_texts.as_ref().and_then(|v| v.view.as_ref()).is_some_and(|v| v.dir == view.dir) {
            return Ok(());
        }
        self.node_texts = Some(DevRel::view(0, 0, view)?);
        Ok(())
    }

    /// A text stage (`TEXTOP`, `STRCMP`, `ROWTEXT`) with a node's text among its operands (`OPND_NODE`): the
    /// batch's node view bound as its `v_dir`, its buffers resident. A stage of no such operand is as it was.
    fn bind_node_texts(&mut self, stage: &mut Stage) -> Result<(), Error> {
        if !reads_node_texts(stage) {
            // A stage reading cells' documents takes the node view's directory where the batch has one.
            if reads_cell_documents(stage) && let Some(dir) = self.node_texts.as_ref().and_then(|v| v.view.as_ref()).map(|v| v.dir) {
                stage.v_dir = dir;
                self.open()?;
                if let (Some(pass), Some(nodes)) = (self.pass.as_ref(), self.node_texts.as_ref()) {
                    nodes.resident_in(pass);
                }
            }
            return Ok(());
        }
        let Some(dir) = self.node_texts.as_ref().and_then(|v| v.view.as_ref()).map(|v| v.dir) else { return Err(Error::BackendCapacity) };
        // A stage that reads a view (`r_view`) reads it through its own directory and the nodes through the node
        // view's (`n_dir`); another reads the node view's as its own.
        if stage.r_view != 0 {
            stage.n_dir = dir;
        } else {
            stage.v_dir = dir;
        }
        self.open()?;
        if let (Some(pass), Some(nodes)) = (self.pass.as_ref(), self.node_texts.as_ref()) {
            self.program.resident.extend(nodes.resident_buffers());
            nodes.resident_in(pass);
        }
        Ok(())
    }

    pub(in crate::code_rule_dsl) fn new() -> Result<Batch, Error> {
        rerail_accel_gpu::gpu::join::device()?;
        Batch::with_arena(ARENA_START)
    }

    /// A batch whose text arena holds `cap` bytes.
    pub(in crate::code_rule_dsl) fn with_arena(cap: usize) -> Result<Batch, Error> {
        rerail_accel_gpu::gpu::join::device()?;
        Ok(Batch {
            pass: None,
            queued: Vec::new(),
            queued_ix: Queued::default(),
            queued_held: rerail_blocks::ledger::Fence::new(),
            program: Program::default(),
            spoiled: false,
            programs: Vec::new(),
            held: Vec::new(),
            gated: false,
            again_on_rewrap: false,
            ends: None,
            committed: Vec::new(),
            done: Done::default(),
            dummy: Held::new(64)?,
            arena: None,
            arena_cap: cap,
            canon_texts: false,
            building: Vec::new(),
            borrowed: Vec::new(),
            atoms: None,
            kept: None,
            node_texts: None,
            written: Vec::new(),
            places: 0,
            recs: None,
            scratch: WordsSlab::new(),
            placeholder: None,
            floor: 0,
            pool: None,
            made: Vec::new(),
            reserve_arena: false,
            host_reads: false,
            reserved: None,
            capture: super::join_capture::Config::from_env(),
            records: 0,
        })
    }

    /// Whether its launches may be captured (`join_capture`): its runs' labels are wanted.
    pub(in crate::code_rule_dsl) fn capturing(&self) -> bool {
        self.capture.is_some()
    }

    /// A run encoded into its open program, named on the launch that runs it (`join_capture::Label`).
    pub(in crate::code_rule_dsl) fn label(&mut self, l: super::join_capture::Label) {
        self.program.labels.push(l);
    }

    /// A table of `slots` columns its program places in its arena (decision 0603 step 5): its rows' room the device's,
    /// from the rows its producer's level counted; `guess` its rows as guessed (its items and its arena's bytes).
    pub(in crate::code_rule_dsl) fn table(&mut self, slots: usize, guess: usize) -> Result<Table, Error> {
        self.places += 1;
        let place = Place { rec: self.rec()?, arena: std::cell::RefCell::new(None), key: PLACE_KEYS + self.places, fixed: std::cell::Cell::new(false) };
        let buffer = match &self.placeholder {
            Some(b) => std::sync::Arc::clone(b),
            None => std::sync::Arc::clone(self.placeholder.insert(std::sync::Arc::new(Held::new(16)?))),
        };
        Ok(Table { buffer, at: 0, cap: guess.max(1), slots, place: Some(std::rc::Rc::new(place)) })
    }

    /// `bytes` of a job's scratch, which its kernels write before they read: a piece of the batch's slab, or a lease
    /// of its own past one.
    fn scratch(&mut self, bytes: usize) -> Result<Words, Error> {
        self.scratch.scratch(bytes.div_ceil(4))
    }

    /// A placed table's record: the next two words of its slab, zero (a new slab when it is full).
    fn rec(&mut self) -> Result<Rec, Error> {
        if self.recs.as_ref().is_none_or(|(_, used)| *used == RECS_A_SLAB) {
            self.recs = Some((std::rc::Rc::new(Words::zeroed(2 * RECS_A_SLAB)?), 0));
        }
        let (slab, used) = self.recs.as_mut().expect("a slab of records");
        let rec = Rec { slab: std::rc::Rc::clone(slab), at: 2 * *used };
        *used += 1;
        Ok(rec)
    }

    /// Its programs' arenas hold `bytes` at least: a program whose claims passed its arena runs again in a larger
    /// one (`Done::arena_full`).
    pub(in crate::code_rule_dsl) fn arena_floor(&mut self, bytes: usize) {
        self.floor = self.floor.max(bytes);
    }

    /// Its programs' arenas' bytes at least, as its last ones' claims wanted.
    pub(in crate::code_rule_dsl) fn floor(&self) -> usize {
        self.floor
    }

    /// Its programs' arena is `ARENA_MAX` bytes of address space whose pages are mapped as its claims reach them
    /// (`rerail_device::device::Reserved`, decision 0603's fewer reruns): a size script past them parks, and the host
    /// maps twice what it wanted and launches the program again, where it goes on. Real memory is the pages its
    /// claims reached. For a batch whose placed tables the host does not read (a program of rounds'): on Metal the
    /// arena is private storage.
    pub(in crate::code_rule_dsl) fn arena_reserved(&mut self, host_reads: bool) {
        self.reserve_arena = true;
        self.host_reads = host_reads;
    }

    /// Notes that its kernels write `rel` (`what`): its rows' `needed` now, checked when the batch is done.
    fn writes(&mut self, rel: &DevRel, what: &'static str) {
        let Some(home) = &rel.home else { return };
        // Its rows' chunks and its claims' counts: what its writers write in its block, read at each launch, as its
        // rooms are mapped further between them (decision 0751).
        self.program.rel_writes.push(std::ptr::from_ref(rel.relation()) as usize);
        let needed = rel.relation().rows.needed.load(std::sync::atomic::Ordering::Relaxed);
        self.written.push(Written { home: home.clone(), _holds: rel.holder(), at: rel.at, rows: rel.rows, needed, what });
    }

    /// A key map's slots its jobs write (decision 0751).
    fn writes_map(&mut self, map: &LatMap<'_>) {
        self.program.writes.push((map.home.block.base_ptr() as usize + map.at, map.bytes));
    }

    /// A bitmap's words its jobs write (decision 0751).
    fn writes_bits(&mut self, bits: &HeldBits<'_>) {
        let words = ((1usize << bits.bits) / 32).max(1);
        self.program.writes.push((bits.home.block.base_ptr() as usize + bits.at, 4 * words));
    }

    /// The relations its kernels wrote whose rows counted one they could not write (decision 0463): each named.
    fn overran(&self) -> Vec<String> {
        self.written
            .iter()
            .filter_map(|w| {
                // SAFETY: `at` is a relation's descriptor in `home`'s block, which `home` keeps.
                let r = unsafe { &*w.home.block.ptr::<rerail_blocks::relation::Relation>(w.at as usize) };
                let now = r.rows.needed.load(std::sync::atomic::Ordering::Relaxed);
                (now != w.needed).then(|| {
                    let held = r.rows.reserved.load(std::sync::atomic::Ordering::Relaxed);
                    format!("{}: {} rows past its chunks (Q265), a relation of {} rows its device side says, {} its chunks hold, {} claimed, {} columns, at {} of a block of kind {}",
                            w.what, now.wrapping_sub(w.needed), w.rows, held, r.rows.len.load(std::sync::atomic::Ordering::Relaxed), r.rows.ncols, w.at, w.home.block.header().kind)
                })
            })
            .collect()
    }

    /// `stage` screened by `screen` (decision 0488): the buffer to bind as the stage's `F` (the batch's dummy for
    /// none), held by the pass that binds it (decision 0491 step 2).
    fn screen(&mut self, stage: &mut Stage, screen: Option<&Screen>) -> Buffer {
        match screen {
            Some(f) if (f.key as usize) < stage.nkeys as usize => {
                stage.screen = f.key + 1;
                stage.screen_at = f.at;
                self.done.screened += 1;
                f.held.buffer.clone()
            }
            _ => self.dummy.buffer.clone(),
        }
    }

    /// A batch whose text arena is `arena`, kept across batches: a recursive component's rounds (decision 0307),
    /// whose texts one round makes the next reads.
    pub(in crate::code_rule_dsl) fn with_shared_arena(arena: std::rc::Rc<Arena>) -> Result<Batch, Error> {
        let mut b = Batch::with_arena(arena.cap())?;
        b.arena = Some(arena);
        Ok(b)
    }

    /// Its text arena, shared by its jobs: its texts one value a content where `texts_canonical` asked for it.
    pub(in crate::code_rule_dsl) fn arena(&mut self) -> Result<std::rc::Rc<Arena>, Error> {
        if self.arena.is_none() {
            self.arena = Some(std::rc::Rc::new(if self.canon_texts { Arena::canonical(self.arena_cap)? } else { Arena::new(self.arena_cap)? }));
        }
        Ok(self.arena.clone().expect("the arena"))
    }

    /// Its arena's texts one value a content (`Arena::canonical`): a found head's rows are made distinct by value
    /// (`ROW_FIND_TEXT`). An error where its arena was made already, plain.
    pub(in crate::code_rule_dsl) fn texts_canonical(&mut self) -> Result<(), Error> {
        match &self.arena {
            Some(a) if a.canon.is_none() => Err(Error::BackendCapacity),
            _ => {
                self.canon_texts = true;
                Ok(())
            }
        }
    }

    /// The open submission, for a launch made at once: the program of the levels queued before it launched first
    /// (`run_program`), so it sees their writes. Its launches are charged to the evaluation's launch budget as they
    /// are made (`rerail_accel::gpu::launch`): past it, the hard failure (decision 0601).
    fn pass(&mut self) -> Result<&Pass, Error> {
        self.run_program()?;
        self.open()
    }

    /// The open submission, for a join class stratum's launch encoded into this batch (decision 0724, a wave's:
    /// committed with it, `commit_open`), the programs queued before it launched first.
    pub(in crate::code_rule_dsl) fn class_pass(&mut self) -> Result<&Pass, Error> {
        self.pass()
    }

    /// The open submission (a new one when none is open), the level left queued: what a queued job makes resident.
    fn open(&mut self) -> Result<&Pass, Error> {
        if self.pass.is_none() {
            super::metal_sort::ready()?;
            self.pass = Some(Pass::new()?);
            rerail_accel::exec::command_opened();
        }
        Ok(self.pass.as_ref().expect("an open pass"))
    }

    /// `bytes` in a buffer of their own: a parameter block a kernel reads (a stage's, a copy's), past what a launch's
    /// own parameters hold on every backend. A launch that binds it holds it until its work completes (decision 0491
    /// step 2), so its holder may drop it once the launch is encoded.
    fn block(&mut self, bytes: &[u8]) -> Result<Held, Error> {
        Held::of_bytes(bytes).map_err(|_| Error::BackendCapacity)
    }

    /// Commits the open submission (`Pass::commit`, checked against the launch budget).
    fn submit_open(&mut self) -> Result<(), Error> {
        if let Err(e) = self.run_program() {
            self.spoil();
            return Err(e);
        }
        let Some(pass) = self.pass.take() else { return Ok(()) };
        // Its launches in the ledger: a chain's dispatches one (decision 0674).
        self.done.dispatches += pass.dispatches() as u32;
        rerail_accel::exec::command_committed();
        // A submission whose launches failed to encode (a lease past the device's budget, say) is dropped uncommitted
        // with every stage encoded in it, not only the one whose launch failed: the batch is spoiled, so all its strata
        // run on the CPU (t50 step 9, Metal at 512 MB: the others in that submission finished with the counts of work
        // never run, and `param`'s probe after an index built in it found no rows).
        let s = match pass.commit() {
            Ok(s) => s,
            Err(e) => {
                crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "a batch that lost a submission its launches failed to encode (its strata on the CPU)", 1);
                self.spoil();
                return Err(e.into());
            }
        };
        // The indexes whose builders it holds are told to their blocks: a probe of another batch takes one, its work
        // committed after this and so run after (`InFlight`). One queued after a gate, or a live relation's, may not
        // be built (`finish`), as may one queued after a round end (decision 0657): none is told. Nor is any of a spoiled
        // batch's (`flush`): its builders may never launch.
        for b in self.building.iter_mut().filter(|b| b.encoded && !b.queued && !b.held && !b.gated && !b.live && b.behind.is_none() && !self.spoiled) {
            // Launched, or not told: its program is what says whether it was built.
            let Some(whole) = b.whole.clone() else { continue };
            let view = b.view.clone();
            let mut held = b.home.ix.lock().unwrap_or_else(|e| e.into_inner());
            held.push(crate::code_rule_dsl::facts::rows::InFlight { at: b.at(), room: b.room, done: s.flushed(), lent: 0, whole: std::sync::Arc::new(move || whole.complete() && view.as_ref().is_none_or(|v| v.cache_failed() <= v.failed)) });
            b.queued = true;
        }
        self.committed.push(s);
        self.done.submissions += 1;
        Ok(())
    }

    /// Commits what is open without waiting: the work encoded so far runs before any submission committed after it on
    /// the one queue (a batch that reads what this one's work writes).
    pub(in crate::code_rule_dsl) fn commit_open(&mut self) -> Result<(), Error> {
        self.submit_open()
    }

    /// Its last committed submission's work, for a taker of what it builds to wait on (`InFlight::done`): a join class
    /// stratum's index builds encoded into it (`setfix::device`'s `ClassIndexes::tell`).
    pub(in crate::code_rule_dsl) fn last_committed(&self) -> Option<std::sync::Arc<rerail_accel::gpu::shared::Flushed>> {
        self.committed.last().map(Submitted::flushed)
    }

    /// Its programs launched so far, their work waited for, marked stopped where a size script's claim passed their
    /// arena (decision 0603 step 5), as the device marks one: a test's stop at a level the test does not place.
    #[cfg(test)]
    fn stop_programs_as_arena_full(&mut self) {
        for s in &self.committed {
            s.watch().wait();
        }
        for r in &self.programs {
            r.ctl.set(6, r.ctl.get(6) | 2 | 32);
        }
    }

    /// Commits what is open and waits for every submission. A submission the device failed fails the batch: its
    /// outputs are partly written, so its strata run on the CPU, and the indexes it built are not marked built (a
    /// later batch would find one half written).
    pub(in crate::code_rule_dsl) fn finish(&mut self) -> Result<Done, Error> {
        self.submit_open()?;
        use rerail_accel_gpu::gpu::join::Ran;
        // Its failures, and of them the submissions the system stopped (`Ran::Preempted`): a batch all of whose
        // failures are those is the system's to blame, and may run again (`Error::BackendPreempted`).
        let (mut failed, mut preempted) = (0, 0);
        // Its programs launched again while one's chain ended with phases left, or parked (an arena's), each chain a
        // launch the ledger counts (decisions 0601, 0674).
        loop {
            for s in self.committed.drain(..) {
                let (seconds, ran) = s.wait_ran();
                self.done.gpu_seconds += seconds;
                failed += usize::from(ran != Ran::Whole);
                preempted += usize::from(ran == Ran::Preempted);
            }
            if failed > 0 {
                self.programs.clear();
                self.held.clear();
                break;
            }
            let (whole, again) = self.programs_done()?;
            failed += usize::from(!whole || self.spoiled);
            if failed > 0 {
                self.held.clear();
                break;
            }
            if again.is_empty() {
                // Every program launched is whole: the first held one goes on from them, its builders told with its
                // chain's submission, which holds their work.
                if self.held.is_empty() {
                    break;
                }
                let r = self.held.remove(0);
                for b in self.building.iter_mut().filter(|b| b.held && b.whole.as_ref().is_some_and(|w| std::sync::Arc::ptr_eq(&w.ctl, &r.ctl))) {
                    b.held = false;
                }
                self.launch(r)?;
                self.submit_open()?;
                continue;
            }
            for (r, remap) in again {
                // A remap (an arena mapped further) is a run again with more room: its launch charges the run's
                // reruns' budget (decision 0540), as the rerun it replaces did; a chain's next, the evaluation's.
                let _rerun = remap.then(rerail_accel::gpu::launch::rerun);
                self.launch(r)?;
            }
            self.submit_open()?;
        }
        // Its placed tables lie where its programs placed them: later batches read them there (decision 0603 step 5).
        // Its next programs' arena is a new one, as large as its claims wanted.
        for p in self.made.drain(..) {
            // Its arena's last buffer: a wrapped arena's wraps grow, and a table read from here on may lie past an
            // earlier one's end.
            if let Some(a) = &self.pool {
                *p.arena.borrow_mut() = Some(a.clone());
            }
            p.fixed.set(true);
        }
        self.pool = None;
        self.reserved = None;
        if let Some(t) = &self.program.top {
            t.set(0, 0);
        }
        // The indexes of other batches its stages read: one whose builder the device failed, or whose program stopped
        // before it, is half written.
        for (s, whole) in self.borrowed.drain(..) {
            let ran = s.wait_ran().1;
            failed += usize::from(ran != Ran::Whole || !whole());
            preempted += usize::from(ran == Ran::Preempted);
        }
        let overran = self.overran();
        self.written.clear();
        if !overran.is_empty() {
            // Nothing was written past a relation's rows (`rows_put`), but its rows are short: the batch's outputs are
            // not whole, so its strata run on the CPU, as a failed command buffer's do.
            for o in &overran {
                eprintln!("rerail: a device batch refused: {o}");
            }
            crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "a batch whose rows ran past a relation's (its strata on the CPU)", overran.len() as u64);
            failed += 1;
        }
        if self.done.rewrapped && failed == 0 && self.again_on_rewrap {
            // Nothing of it ran (`launch`): its indexes' rooms go back, and its caller encodes it again.
            for b in self.building.drain(..) {
                let mut held = b.home.ix.lock().unwrap_or_else(|e| e.into_inner());
                b.forget(&mut held);
                // SAFETY: no work of the batch's ran; no reader was given the index outside it.
                unsafe { (*b.rel).give_back_index(&b.home.block, &b.room) };
            }
            self.gated = false;
            return Ok(std::mem::take(&mut self.done));
        }
        if self.done.rewrapped {
            eprintln!("rerail: a join program reached a block through two of its wraps (its encoding grew the block): not run");
            failed += 1;
        }
        if failed > 0 {
            crate::code_rule_dsl::logic::lanes::prof::count("device join (decision 0095)", "a batch the GPU failed (its strata on the CPU)", failed as u64);
            // Its indexes are half written: their room goes back (the batch's work is done, so nothing writes it). One
            // another batch took (`InFlight::lent`), whose work reads it after this one's, keeps its room reserved,
            // never found (not built), until its block goes: given back, the room was the block's free space again
            // while the other batch read it.
            for b in self.building.drain(..) {
                let mut held = b.home.ix.lock().unwrap_or_else(|e| e.into_inner());
                let lent = b.forget(&mut held);
                b.check("its batch failed");
                if lent {
                    crate::code_rule_dsl::prof::count_named("device.index of a failed batch, lent, kept unbuilt".into(), 4 * b.room.rows_n as usize);
                    continue;
                }
                // SAFETY: the batch's work has completed, and no reader was given the index outside it.
                unsafe { (*b.rel).give_back_index(&b.home.block, &b.room) };
            }
            return Err(if preempted == failed { Error::BackendPreempted } else { Error::BackendFailure });
        }
        let stopped = self.done.stopped;
        self.gated = false;
        for b in self.building.drain(..) {
            let mut held = b.home.ix.lock().unwrap_or_else(|e| e.into_inner());
            let lent = b.forget(&mut held);
            if (stopped && b.gated) || b.live {
                continue;
            }
            let (r, room) = (unsafe { &*b.rel }, &b.room);
            // Its program stopped before the build's phase: at a round end before it (no new rows, or handed back to
            // the CPU, decision 0657: a stratum handed back after its seed round left its delta rules' index of an input
            // marked built and empty, and the CPU's readers by it found no rows), or before its last phase (an arena
            // passed, decision 0603 step 5). Never built whole: its room the block's again.
            if !b.ran() || !b.whole.as_ref().is_some_and(Built::whole) {
                crate::code_rule_dsl::prof::count_named("device.index its program stopped before, given back".into(), 4 * room.rows_n as usize);
                // SAFETY: the batch's work has completed; nothing built or read the index.
                unsafe { r.give_back_index(&b.home.block, room) };
                continue;
            }
            if b.misread() {
                crate::code_rule_dsl::prof::count_named("device.index whose view's reads found no room in the cache, not marked built".into(), 4 * room.rows_n as usize);
                // SAFETY: the batch's work has completed; a taker read none of it (`InFlight::whole`).
                unsafe { r.give_back_index(&b.home.block, room) };
                continue;
            }
            b.check("its batch done");
            // Another batch built the same index meanwhile (each found none, and built its own, on another thread),
            // or this batch's builder was not all encoded: it goes back, its room the block's again, and a later
            // probe finds the one built.
            let other = r.find_index_from(&room.key[..room.ncols], room.from, room.rows_n).is_some_and(|i| i != room.index);
            // Built twice, but another batch's probe took it ("taken from another batch's build", `InFlight::lent`), and
            // that batch's work, committed after this one's, may still read it. Given back, its
            // room was the block's free space again while that read ran (a fourth relation or index written there): it
            // is kept, built, beside the other (a probe finds the first).
            if other && lent {
                crate::code_rule_dsl::prof::count_named("device.index built twice, lent, kept".into(), 4 * room.rows_n as usize);
                // SAFETY: the batch's work, which built it, has completed; `home` keeps the relation.
                unsafe { r.index_built(room) };
                continue;
            }
            if other || !b.encoded {
                if other {
                    crate::code_rule_dsl::prof::count_named("device.index built twice, given back".into(),4 * room.rows_n as usize);
                }
                // SAFETY: the batch's work has completed; its stages, which read it, are done.
                unsafe { r.give_back_index(&b.home.block, room) };
                continue;
            }
            // SAFETY: the batch's work, which built it, has completed; `home` keeps the relation.
            unsafe { r.index_built(room) };
            // A test build checks what it marked: its first, middle and last rows found by their own keys (decision
            // 0657: an index whose build never ran was marked built, and every probe of it found nothing).
            #[cfg(any(test, feature = "test-hooks"))]
            check_built(r, room);
        }
        Ok(std::mem::take(&mut self.done))
    }

    /// `rel`, the `child` or `field` view read in place, probed by its parent (its column 0): no index of it is
    /// built, as a stage reads the parent's children off the tape (decision 0353 step 4c; the kernels' `by_parent`),
    /// a `field`'s its fielded tape children (`view_field_first`, walk 6). `None` for any other relation or key, and
    /// where the probe names the child too (column 1 of `child`, 2 of `field`: its one row, `by_own`).
    pub(in crate::code_rule_dsl) fn by_parent(&self, rel: &DevRel, cols: &[usize]) -> Result<Option<DevIndex>, Error> {
        use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::{VIEW_CHILD, VIEW_FIELD};
        let Some(v) = &rel.view else { return Ok(None) };
        // By its parent first, and any other columns (`child(p, c, i)` by `p` and `i`, `field(p, f, c)` by `p` and
        // `f`): its children walked, the others checked on each (`matches`), as by the parent alone; no index of the
        // view.
        let own = if v.kind == 1 + VIEW_FIELD { 2 } else { 1 };
        if !(v.kind == 1 + VIEW_CHILD || v.kind == 1 + VIEW_FIELD) || cols.first() != Some(&0) || cols.contains(&own) {
            return Ok(None);
        }
        let home = rel.home.clone().expect("a view's relation of no columns");
        Ok(Some(DevIndex { index: NONE, rows: rel.rows, fresh: None, built: false, walk: 1, buffer: bound(&home)?, cols: Vec::new(), table: 0 }))
    }

    /// `rel`, the `node`, `child` or `def_unit` view read in place, probed by its id (column 1, `def_unit`'s 0, with any
    /// others): no index of it is
    /// built, as a stage finds the id's document and node (`view_number`) and its one row there, the others checked on
    /// it, as the host's probe by a node's own id (`Batch::node_hint`). A `Loc` view (`line`, `end_line`, `col`,
    /// `docof`) by its id (column 0): the id's position (`view_loc_number`), its one row (decision 0706 step 0: `docof`
    /// by `n`, or by `n` and `d`, is `d = file(n)`, read). `None` for any other relation or key.
    pub(in crate::code_rule_dsl) fn by_own(&self, rel: &DevRel, cols: &[usize]) -> Result<Option<DevIndex>, Error> {
        use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::{VIEW_CHILD, VIEW_FIELD, VIEW_LOC_DOCOF, VIEW_LOC_LINE, VIEW_NODE, VIEW_UNIT, read_kind};
        let Some(v) = &rel.view else { return Ok(None) };
        let loc = (1 + VIEW_LOC_LINE..=1 + VIEW_LOC_DOCOF).contains(&v.kind);
        // A `field` row's own id is its child's (column 2): its one row (`view_field_row`).
        let unit = v.kind == read_kind(VIEW_UNIT);
        let own = if loc || unit { 0 } else if v.kind == 1 + VIEW_FIELD { 2 } else { 1 };
        if !(v.kind == 1 + VIEW_NODE || v.kind == 1 + VIEW_CHILD || v.kind == 1 + VIEW_FIELD || loc || unit) || !cols.contains(&own) || rel.is_has() {
            return Ok(None);
        }
        let home = rel.home.clone().expect("a view's relation of no columns");
        Ok(Some(DevIndex { index: NONE, rows: rel.rows, fresh: None, built: false, walk: 4, buffer: bound(&home)?, cols: Vec::new(), table: 0 }))
    }

    /// `rel`, the `def_unit` view read in place, probed by its unit (column 1) alone: no index of it is built, as a
    /// stage walks the unit's nodes on the tape (the kernels' `by_unit`, `join_program::St::by_unit`), as the host's
    /// probe by a unit (`units::each_of_unit`). `None` for any other relation or key.
    pub(in crate::code_rule_dsl) fn by_unit(&self, rel: &DevRel, cols: &[usize]) -> Result<Option<DevIndex>, Error> {
        use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::{VIEW_UNIT, read_kind};
        let Some(v) = &rel.view else { return Ok(None) };
        if v.kind != read_kind(VIEW_UNIT) || cols != [1] || rel.is_has() {
            return Ok(None);
        }
        let home = rel.home.clone().expect("a view's relation of no columns");
        Ok(Some(DevIndex { index: NONE, rows: rel.rows, fresh: None, built: false, walk: 6, buffer: bound(&home)?, cols: Vec::new(), table: 0 }))
    }

    /// `rel`, the `node` view read in place, probed by its kind (column 2, with any others but its id: `by_own`'s): no
    /// index of it is built, as a stage reads the kind's runs of its batches' lists (`KindTable` at `table`, in the
    /// view's directory's block), the others checked on each (decision 0706 step 0). `None` for any other relation or
    /// key.
    /// `table` is the source's (`Source::kind_table`), read only where it is over the view's directory.
    pub(in crate::code_rule_dsl) fn by_kind(&self, rel: &DevRel, cols: &[usize], table: Option<crate::code_rule_dsl::facts::vtab::KindTableAt>) -> Result<Option<DevIndex>, Error> {
        use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::VIEW_NODE;
        let Some(v) = &rel.view else { return Ok(None) };
        if v.kind != 1 + VIEW_NODE || !cols.contains(&2) || cols.contains(&1) || rel.is_has() {
            return Ok(None);
        }
        let Some(t) = table.filter(|t| v.dir != 0 && t.dir == v.dir) else { return Ok(None) };
        // Its reference: the directory's block, the directory's offset there less its own, and the table's (one block).
        let table = v.dir - t.dir_at + t.at;
        let home = rel.home.clone().expect("a view's relation of no columns");
        Ok(Some(DevIndex { index: NONE, rows: rel.rows, fresh: None, built: false, walk: 5, buffer: bound(&home)?, cols: Vec::new(), table }))
    }

    /// A `has` axis probed by its columns (decision 0353 step 5): no index, each binding's rows walked on the tape
    /// (the kernels' `by_has`), by its node `[0]` a climb, by its ancestor `[1]` the subtree; by both, the node's climb,
    /// each ancestor checked against the bound one. `None` for any other relation; an error for a probe by none.
    pub(in crate::code_rule_dsl) fn by_has(&self, rel: &DevRel, cols: &[usize]) -> Result<Option<DevIndex>, Error> {
        if !rel.is_has() {
            return Ok(None);
        }
        let walk = match cols {
            [0] | [0, 1] | [1, 0] => 2,
            [1] => 3,
            _ => return Err(Error::UnsupportedFeature("a has axis probed by none of its columns")),
        };
        let home = rel.home.clone().expect("a view's relation of no columns");
        Ok(Some(DevIndex { index: NONE, rows: rel.rows, fresh: None, built: false, walk, buffer: bound(&home)?, cols: Vec::new(), table: 0 }))
    }

    /// `rel`'s index on its columns `cols`, the relation's own (decision 0325 step 5): found where it was built
    /// before (by any batch, kept with the relation), else built by this batch's work into the relation's block
    /// (read by the stages after it), and marked built when the batch is done. A relation whose block has no room for
    /// it is refused (`Error::BackendCapacity`), nothing copied (decision 0353 step 6); a view's relation of no values
    /// is made anew.
    pub(in crate::code_rule_dsl) fn index(&mut self, rel: &DevRel, cols: &[usize]) -> Result<DevIndex, Error> {
        let mut ix = self.index_of(rel, cols, true)?;
        ix.cols = cols.to_vec();
        Ok(ix)
    }

    /// `ix`, an index a stage of an earlier batch probed `rel` by, as a stage encoded into this batch must probe it
    /// (an overflow's stages run again, `setfix::device::complete`). An index the earlier batch built, which another
    /// batch built meanwhile, went back when the earlier one was done (`finish`): its buckets emptied, its entry free
    /// for the next, so a probe of it found no rows (B023's closures, 2026-11-22: a function's body lost, its loop
    /// variable's late reads found). So a relation's index is found again (the one kept); a walk of the tape stands.
    /// An index of a relation the earlier batch made fresh (`fresh`: a view's new home, or a link in a block of its own)
    /// is the fresh one's: found again there, as its builder, cut before it was all encoded, gave it back too.
    pub(in crate::code_rule_dsl) fn again(&mut self, rel: &DevRel, ix: &std::rc::Rc<DevIndex>) -> Result<std::rc::Rc<DevIndex>, Error> {
        if ix.walk != 0 {
            return Ok(std::rc::Rc::clone(ix));
        }
        if let Some(fresh) = &ix.fresh {
            let found = self.index(fresh, &ix.cols)?;
            return Ok(std::rc::Rc::new(DevIndex { fresh: Some(std::rc::Rc::clone(fresh)), ..found }));
        }
        Ok(std::rc::Rc::new(self.index(rel, &ix.cols)?))
    }

    /// `may_move`: an index of a relation whose block has no room may go in a fresh home (a view's, or a far link's
    /// block); one of that fresh relation may not (a home made for its index that still has no room is a sizing's
    /// error, not a reason to make another).
    fn index_of(&mut self, rel: &DevRel, cols: &[usize], may_move: bool) -> Result<DevIndex, Error> {
        let home = rel.home.clone().expect("an index of a relation, not of words");
        let r = rel.relation();
        // A continuation's index is of every row it reads (its base's first: `ix_key_one` reads by id, `rel_get`).
        if r.base_rows != 0 && !r.continues() {
            // Q265: what was read, and where, so a writer that missed its own buffer can be named.
            let h = home.block.header();
            let origin = if rel.view.is_some() { "a view read in place" } else if rel.part.is_some() { "the device's own" } else { "a relation in its block" };
            panic!(
                "an index of a full relation, not a continuation (Q265): {origin} of {} rows, {} columns, at {} of a block of kind {} (magic {:#x}, {} used of {}); its header: arity {}, base rows {} ({:#x}), {} indexes, {} order keys; when made: arity {}, base rows {}\n  descriptor {}",
                rel.rows, rel.cols, rel.at, h.kind, h.magic, home.block.used(), home.block.reserved(), r.arity, r.base_rows, r.base_rows, r.nindex.load(std::sync::atomic::Ordering::Relaxed), r.nokey.load(std::sync::atomic::Ordering::Relaxed), rel.made.0, rel.made.1,
                Building::descriptor(std::ptr::from_ref(r)).as_chunks::<8>().0.iter().map(|w| format!("{:016x}", u64::from_le_bytes(*w))).collect::<Vec<_>>().join(" ")
            );
        }
        let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
        // Another batch's build of it, taken: its index and its builder's submission, waited for below.
        let mut taken = None;
        // Room for its own build, reserved under the block's index lock (`home.ix`).
        let reserve = || {
            // SAFETY: the caller holds the block's index lock; the relation's rows are written (or are by this
            // batch's work before the build, which its passes order).
            unsafe {
                match rel.mapped {
                    // A live relation mapped as reached: room for its rows mapped, its buckets its bound's keys'.
                    Some((rows, buckets)) => r.try_reserve_index_live(&home.block, &key, rel.from, rows as u32, buckets),
                    None => r.try_reserve_index_from(&home.block, &key, rel.from, rel.rows as u32),
                }
            }
        };
        let mut room = 'room: {
            let mut held = home.ix.lock().unwrap_or_else(|e| e.into_inner());
            // A delta read in place is its rows `from..`: its index is of those, not the relation's first rows. A live
            // relation's index is built again for each round (below): none found.
            if let Some(i) = r.find_index_from(&key, rel.from, rel.rows as u32).filter(|_| !rel.live) {
                return Ok(DevIndex { index: i as u32, rows: rel.rows, fresh: None, built: false, walk: 0, buffer: bound(&home)?, cols: Vec::new(), table: 0 });
            }
            // This batch's own build: read by its stages after it. One in the open submission is ordered before them
            // (a submission's launches run in order); one in a submission already committed is not, as another batch's
            // is not (below), and is waited for the same way (B023's closures, 2026-11-22: a stage probing the solve of
            // `within` by an index this batch built in its last submission found 0 or 879 of its 66,093 rows).
            if let Some(b) = self.building.iter().find(|b| b.encoded && b.live == rel.live && std::ptr::eq(b.rel, r) && b.room.key[..b.room.ncols] == *key && b.room.from == rel.from && b.room.rows_n as usize == rel.index_rows()) {
                let (room, queued, at, built_by) = (b.room, b.queued, b.at(), b.buffer.clone());
                // Built by an earlier program of this batch (launched or held): what reads it goes on from that one, so
                // it runs once that one is whole, a park or a next chain of it included (`Batch::held`).
                if b.whole.is_some() && !rel.live {
                    self.program.continues = true;
                }
                if rel.live {
                    // A live relation's index in this batch's room for it, built again of its rows now: each round's,
                    // in the open submission, so its probes after it, binding the buffer it binds, are ordered after it.
                    drop(held);
                    let buffer = bound(&home)?;
                    self.queue_index(rel, cols, &room, &buffer)?;
                    return Ok(DevIndex { index: room.index as u32, rows: rel.rows, fresh: None, built: true, walk: 0, buffer, cols: Vec::new(), table: 0 });
                }
                if queued {
                    let f = held.iter().find(|f| f.at == at && f.room.index == room.index).expect("a committed build is told to its block");
                    // This batch's own: not lent (`InFlight::lent` counts other batches').
                    taken = Some((room, f.done.clone(), f.whole.clone(), false));
                    break 'room None;
                }
                // Bound by the builder's buffer: its launches, before this batch's probes in the open submission,
                // are ordered before them only through a buffer both bind.
                let buffer = match built_by {
                    Some(buffer) => Held::of_block(buffer, rerail_blocks::region::whole(&home.block), Box::new(home.clone())),
                    None => bound(&home)?,
                };
                return Ok(DevIndex { index: room.index as u32, rows: rel.rows, fresh: None, built: false, walk: 0, buffer, cols: Vec::new(), table: 0 });
            }
            // Another batch's, its work committed: taken, not built again. Building it again here took the block's room
            // twice (row 9 of 0353: two waves of a level each built [0,1], and the [0] after found no bytes left, and
            // copied the relation). Its builder's work is waited for before this batch's reads it (below): committed
            // first on the one queue is not run first. Metal orders two command buffers only by the buffers both bind,
            // and the builder and this batch bind the block through buffers of their own (`bound`), so this batch's
            // probes ran while the sort still wrote the index, and found some of its rows (B023's closures,
            // 2026-11-22: 961 of a stage's 66,093 rows, the closures' bodies lost, in about 1 of 8 runs on the M3). A
            // live relation's is this batch's own, each round's.
            let at = home.block.offset_of(std::ptr::from_ref(r));
            if let Some(f) = held.iter_mut().find(|f| f.at == at && f.room.key[..f.room.ncols] == *key && f.room.from == rel.from && f.room.rows_n as usize == rel.rows).filter(|_| !rel.live) {
                f.lent += 1;
                taken = Some((f.room, f.done.clone(), f.whole.clone(), true));
                crate::code_rule_dsl::prof::count_named("device.index taken from another batch's build".into(), 4 * rel.rows);
                break 'room None;
            }
            reserve()
        };
        // Out of the block's lock: its builder's work done before this batch encodes a read of it. A builder the device
        // failed fails this batch too.
        // One whose program has not run to its end (`InFlight::whole`: stopped before it, or a chain that spent its
        // dispatches before the build's rows, launched again later) is half written, as is one whose builder's program
        // parked before the build (flag 128: a room or an arena's pages short, the rest of the program a later
        // submission's), its last bucket offset `UNBUILT` (decision 0664): this batch's work is ordered after none of
        // what is left of it. Not taken: this batch builds its own, its claim given back.
        if let Some((t, done, whole, lent)) = taken {
            if !rerail_accel_gpu::gpu::join::Submitted::watching(&done).wait_ok().1 {
                return Err(Error::BackendFailure);
            }
            // SAFETY: the builder's work is done; the room stays reserved while another batch took it (`lent`).
            let unbuilt = rel.index_rows() > 0 && unsafe { home.block.base_ptr().add(last_offset(&t)).cast::<u32>().read_volatile() } == UNBUILT;
            if whole() && !unbuilt {
                // Read again at this batch's finish (`borrowed`).
                self.borrowed.push((rerail_accel_gpu::gpu::join::Submitted::watching(&done), whole));
                return Ok(DevIndex { index: t.index as u32, rows: rel.rows, fresh: None, built: false, walk: 0, buffer: bound(&home)?, cols: Vec::new(), table: 0 });
            }
            crate::code_rule_dsl::prof::count_named("device.index taken in flight, its builder's program not at its end: built again here".into(), 4 * rel.rows);
            let at = home.block.offset_of(std::ptr::from_ref(r));
            let mut held = home.ix.lock().unwrap_or_else(|e| e.into_inner());
            // Given back where it was lent: this batch's own build was not.
            if lent && let Some(f) = held.iter_mut().find(|f| f.at == at && f.room.index == t.index) {
                f.lent -= 1;
            }
            // Its builder's batch may have marked it built meanwhile.
            if let Some(i) = r.find_index_from(&key, rel.from, rel.rows as u32) {
                return Ok(DevIndex { index: i as u32, rows: rel.rows, fresh: None, built: false, walk: 0, buffer: bound(&home)?, cols: Vec::new(), table: 0 });
            }
            room = reserve();
        }
        let Some(room) = room else {
            // A live relation grows where it lies: its index has room there, or it is refused.
            if rel.dead != 0 || rel.live {
                return Err(Error::BackendCapacity);
            }
            // A view's relation holds no values (its rows are read through the view's reads): a new one has room.
            // Either is kept by the batch until its work, which builds the index into it, completes (Q265: a fresh
            // relation dropped with its stage's handle gave back its index while the GPU built it).
            if let Some(view) = &rel.view {
                crate::code_rule_dsl::prof::count_named_args(format_args!("device.index of a view in a fresh home (its home's room taken): {} rows keyed by {cols:?}", rel.rows), 1);
                if !may_move {
                    return Err(Error::BackendCapacity);
                }
                let fresh = std::rc::Rc::new(DevRel::view(rel.cols, rel.rows, view.clone())?);
                let mut ix = self.index_of(&fresh, cols, false)?;
                ix.cols = cols.to_vec();
                return Ok(DevIndex { fresh: Some(fresh), ..ix });
            }
            // Nothing is copied for a key (decision 0353 step 6): the index goes in a device block of its own, built on a
            // link there that reads the relation as its far base (`Part::far_link`), which the batch binds beside it.
            if rel.far.is_none()
                && may_move
                && let Some(base) = rel.holder().filter(|p| std::ptr::eq(p.rel(), r))
                && let Some(link) = crate::code_rule_dsl::facts::rows::Part::far_link(&base, rel.rows as u32)
            {
                let fresh = std::rc::Rc::new(DevRel::in_block(&link.in_block(rel.rows as u32), rel.cols)?);
                crate::code_rule_dsl::prof::count_named("device.index_beside: an index in a block of its own".to_owned(), rel.rows);
                let mut ix = self.index_of(&fresh, cols, false)?;
                ix.cols = cols.to_vec();
                return Ok(DevIndex { fresh: Some(fresh), ..ix });
            }
            // A relation that cannot be linked (its chain reaches another block already, or no device block is had)
            // refuses its stratum, which runs on the CPU, reading it where it lies. Counted by why its block refused
            // it, its directory full or no bytes left, and by where the relation lies.
            let full = r.nindex.load(std::sync::atomic::Ordering::Relaxed) as usize >= rerail_blocks::relation::ADDED_INDEXES;
            let free = home.block.reserved().saturating_sub(home.block.used());
            let why = format!(
                "device.no_index_room: {}, {}, {}, {} of {} MB left",
                if full { "its directory full" } else { "no bytes for it" },
                if rel.part.is_some() { "the device's own" } else { "in a block" },
                if r.continues() { "a continuation" } else { "a relation" },
                if free < 1 << 20 { "< 1" } else if free < 16 << 20 { "1-16" } else { ">= 16" },
                (home.block.reserved() >> 20).next_power_of_two(),
            );
            crate::code_rule_dsl::prof::count_named(why, rel.rows);
            return Err(Error::BackendCapacity);
        };
        // An index of no rows has nothing for the device to build (`queue_index` queues no work): no program of the
        // batch would say it was built, and a class that read it once the batch was done counted it lost and ran again
        // by its stages, past its stratum's launch budget (the tape tests' empty annotation relations). Its buckets'
        // starts are written here, where it lies in its block (`build_index`), and it is marked built.
        if !rel.live && rel.rows == 0 {
            // SAFETY: the room is this batch's, just reserved in the block; nothing reads it until it is marked built,
            // and the builder reads no row.
            unsafe {
                r.build_index(&room);
                r.index_built(&room);
            }
            crate::code_rule_dsl::prof::count_named("device.index of no rows, built on the host".into(), 1);
            return Ok(DevIndex { index: room.index as u32, rows: 0, fresh: None, built: false, walk: 0, buffer: bound(&home)?, cols: Vec::new(), table: 0 });
        }
        let n = rel.rows;
        if !rel.live && rel.index_rows() > 0 {
            // Its last bucket offset unbuilt until its build writes its rows there (`ix_offs_one`): what a batch that
            // takes it in flight checks once its builder's work is done (`index`).
            // SAFETY: the room is this batch's, just reserved in the block; nothing reads or writes it yet.
            unsafe { home.block.base_ptr().add(last_offset(&room)).cast::<u32>().write_volatile(UNBUILT) };
        }
        // Held by the batch from here: an error before its builder is all encoded gives the room back when the batch
        // is done (`finish`), as the batch's work may already write it.
        let held = self.building.len();
        let before = Building::descriptor(std::ptr::from_ref(r));
        self.building.push(Building { home: home.clone(), rel: std::ptr::from_ref(r), _holds: rel.holder(), room, before, encoded: false, queued: false, held: false, gated: self.gated, behind: self.ends.clone(), live: rel.live, view: rel.view.clone(), buffer: None, whole: None });
        let buffer = bound(&home)?;
        self.building[held].buffer = Some(buffer.buffer.clone());
        self.queue_index(rel, cols, &room, &buffer)?;
        self.building[held].encoded = true;
        Ok(DevIndex { index: room.index as u32, rows: n, fresh: None, built: true, walk: 0, buffer, cols: Vec::new(), table: 0 })
    }

    /// Commits the open work as a submission of its own (`submit_open`), and opens the next pass with what was resident
    /// on it: the work after reaches those buffers too (a view's tapes, by address).
    fn cut(&mut self, why: &str) -> Result<(), Error> {
        let residents = self.pass.as_ref().map(|p| p.residents()).unwrap_or_default();
        self.submit_open()?;
        // What follows reads what the work before wrote: it runs once that work is whole (`Batch::held`).
        self.program.continues = true;
        crate::code_rule_dsl::prof::count_named(format!("device.batch cut: {why}"), 1);
        let pass = self.open()?;
        for (b, reach) in &residents {
            pass.use_as(b, *reach);
        }
        Ok(())
    }

    /// Whether the open program (its jobs queued, and those in its program) reaches `b`'s memory through another wrap
    /// of it (another buffer over its pages, not one mapping with it: `one_wrap`).
    fn reached_otherwise(&mut self, b: &Buffer) -> Result<bool, Error> {
        let prog = &mut self.program;
        for (u, _) in &prog.uses[prog.wraps.seen..] {
            prog.wraps.note(u);
        }
        prog.wraps.seen = prog.uses.len();
        Ok(prog.wraps.other_than(b) || self.queued_ix.wraps.other_than(b))
    }

    /// An index's build into its room (`room`, in the block `buffer` binds), queued in the batch's level: every index of
    /// the level bucketed in one launch, sorted in one sort, placed in one launch (`flush`), before the level's stages,
    /// which probe it. A live relation's (`DevRel::live`) is of its rows as the device claimed them when it runs, at
    /// most `rows`: its keys past them go to its own last bucket (`IX_LIVE`), one more in the level's sort.
    fn queue_index(&mut self, rel: &DevRel, cols: &[usize], room: &rerail_blocks::relation::IndexRoom, buffer: &Held) -> Result<(), Error> {
        // Its keys at most (its items'), and the rows its room holds: a live relation mapped as reached has room for
        // its rows mapped, grown with them (`Kit::grow_rooms`), its items its bound's.
        let (n, m) = (rel.rows, rel.index_rows());
        assert!(room.rows as u64 + 8 * m as u64 <= buffer.buffer.length(), "the index's room (its rows, then their marks) within the buffer bound");
        if n == 0 {
            return Ok(());
        }
        // Its rows built, or a live relation's room for them: a recursive stratum's own index is built over the rows its
        // rounds claimed (`IX_LIVE`), which the host does not know here, and `n` is its bound. Counted as built, the
        // bound read as 8.9-13.9 M rows rebuilt each round (decision 0707), where the stage profile measured the
        // device's index work for that stratum at under 0.01 G cycles of 119 G (2026-11-27).
        crate::code_rule_dsl::prof::count_named(if rel.live { "device.index room reserved (not rows built): a live relation's bound" } else { "device.index rows built: once" }.into(), n);
        // Its room's bytes, written by its build: its buckets' offsets (and the last one's word), then its rows and
        // their marks (decision 0751).
        if let Some(home) = &rel.home {
            let base = home.block.base_ptr() as usize;
            self.program.writes.push((base + room.offs, 4 * (room.mask as usize + 2)));
            self.program.writes.push((base + room.rows, 8 * m));
        }
        assert!(cols.len() <= 8, "an index of {} columns", cols.len());
        let mut ix = IxParams { n: m as u32, ncols: cols.len() as u32 | if rel.live { IX_LIVE } else { 0 }, at: rel.at, mask: room.mask, cols: [0; 8], dir: 0, kind: 0, from: rel.from, pad: 0 };
        for (k, &c) in cols.iter().enumerate() {
            ix.cols[k] = c as u32;
        }
        if let Some(v) = &rel.view {
            (ix.dir, ix.kind) = (v.dir, u64::from(v.kind));
        }
        self.program.resident.extend(rel.resident_buffers());
        rel.resident_in(self.open()?);
        let mut job = Job::new(JobKind::Index, views_format([rel]), Stage::default());
        if ix.dir != 0 {
            job.names(ix.dir);
            // Its keys are read through the view (`ix_keys_view_lanes`): its directory's homes' blocks are bound with
            // the program's (`Binds::new`), as a copy's and a stage's are. Unbound, the CPU device's read of its
            // codes' home found no block (decision 0749, step 3'b).
            self.program.dirs.push(ix.dir);
        }
        job.p = Some(ix.bytes().to_vec());
        job.p_refs = vec![std::mem::offset_of!(IxParams, dir)];
        // It reads the relation and writes its index's room in the block, which no queued job reads.
        job.desc.l = job.reach(&buffer.buffer, 0, true)?;
        job.desc.rf = rel.far_reach(&mut job)?;
        job.desc.a = job.desc.l + room.offs as u64;
        job.desc.counters = job.desc.l + room.rows as u64;
        (job.count, job.buckets) = (n, room.mask as usize + 1);
        // A live relation's: its keys its length as claimed when it runs, its items that count's (decision 0603
        // step 5e).
        job.rows = rel.live.then(|| (job.desc.l + rel.at + REL_ROWS + ROWS_LEN, 0));
        job.rows_from = rel.from;
        job.live_ix = rel.mapped.and(rel.home.clone()).map(|h| (h, rel.at, room.index, m as u32));
        job.order(&[job.desc.l], &[]);
        self.queue(job)
    }

    /// A stage from `left` into `out`, over `right` (its relation and, read by keys, its index), queued in the batch's
    /// level (`queue`): count, the level's scan, scatter. `stage`'s sizes are set here.
    #[allow(clippy::too_many_arguments)]
    /// `looks`: its lookups (`Stage::nlooks`, at most `WITNESS_PROBES`), each a probe block over its relation, found
    /// per candidate as a witness's probes are bound.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::code_rule_dsl) fn stage(&mut self, mut stage: Stage, left: &Table, right: Option<(&DevRel, Option<&DevIndex>)>, looks: &[(Stage, &DevRel, Option<&DevIndex>)], screen: Option<&Screen>,
                                          in_slot: usize, out_slot: usize, totals: &Words, counters: &Words, counter: Option<usize>, out: &Table) -> Result<(), Error> {
        assert!(looks.len() <= WITNESS_PROBES, "a stage of more lookups than it takes");
        let format = views_format(right.map(|(rel, index)| probed(rel, index)).into_iter().chain(looks.iter().map(|(_, rel, index)| probed(rel, *index))));
        stage.nlooks = looks.len() as u32;
        stage.cap_in = left.room() as u32;
        stage.cap_out = out.room() as u32;
        stage.in_slot = in_slot as u32;
        stage.out_slot = out_slot as u32;
        stage.counter = counter.map_or(NONE, |c| c as u32);
        stage.nslots = left.slots as u32;
        // A probe by keys reads the relation its index is of (`DevIndex::of`), the index in its block.
        let rbuf: Buffer = match right {
            Some((rel, index)) => {
                let rel = index.map_or(rel, |ix| ix.of(rel));
                bind_right(&mut stage, rel, index);
                self.program.resident.extend(rel.resident_buffers());
                rel.resident_in(self.open()?);
                rel.wrap()?
            }
            None => self.dummy.buffer.clone(),
        };
        // Its lookups' blocks and relations, bound as a witness's probes are.
        let mut probes = [Stage::default(); WITNESS_PROBES];
        let mut look_bufs: Vec<Buffer> = Vec::new();
        let mut look_fars: Vec<Option<FarLink>> = Vec::new();
        for (k, (b, rel, ix)) in looks.iter().enumerate() {
            let mut b = *b;
            let rel = ix.map_or(*rel, |ix| ix.of(rel));
            bind_right(&mut b, rel, *ix);
            rel.resident_in(self.open()?);
            probes[k] = b;
            let bound = rel.wrap()?;
            look_fars.push(rel.far_link());
            look_bufs.push(bound);
        }
        self.bind_node_texts(&mut stage)?;
        let fbuf = self.screen(&mut stage, screen);
        // From one binding: a thread per candidate row (`scan_count`), its rows in the relation's order. Not a `has`
        // walk's: its candidates are the walk's, not every row with its keys tested (`matches` takes them as found).
        let from_one = left.room() == 1 && !left.placed() && stage.mode == JOIN && right.is_some() && stage.v_has == 0;
        // A stage that makes nodes' texts (`makes_texts`) writes them into the batch's arena as they are, in a
        // canonical one too (a found head's: their bytes alone, in no canonical table): the head reads each through a
        // find stage after the steps (`setfix::device`'s `find_stage`, `ROW_FIND_TEXT`), which keeps it one value a
        // content, or by its node's term (`Plan::arena_node`). A recursive component's made texts are fused by none
        // (`device_call`).
        let arena: Buffer = if makes_texts(&stage) || matches!(stage.mode, STRCMP | TEXTOP) && (stage.agg[1] & 15 == OPND_ARENA || stage.agg[1] >> 4 == OPND_ARENA) {
            self.arena()?.buffer()
        } else {
            self.dummy.buffer.clone()
        };
        // A text op's or `str_cmp`'s symbols read through the batch's atoms directory (decision 0478 step 2e).
        let reads_names = matches!(stage.mode, STRCMP | TEXTOP);
        let atoms = self.atoms.clone().filter(|_| reads_names);
        if reads_names && atoms.is_none() {
            return Err(Error::BackendCapacity);
        }
        let n = if from_one { stage.nr as usize + 1 } else { left.room() + 1 };
        // A scan's lookups' rows a candidate (`Stage::nlooks` words of its relation's rows each), its count's for its
        // scatter (`scan_count_lanes`): the rows out read the rows their count found, not probed again.
        let look_words = if from_one { stage.nlooks as usize * stage.nr as usize } else { 0 };
        let mut job = Job::new(if from_one { JobKind::Scan } else { JobKind::Stage }, format, stage);
        job.reads_placed(left, &[(0, CAP_IN)]);
        job.makes_placed(out, &[(0, CAP_OUT)]);
        job.desc.l = left.reach_by(&mut job, false)?;
        job.desc.r = job.reach(&rbuf, 0, false)?;
        if !looks.is_empty() {
            job.probes = Some(Box::new(probes));
            for k in 0..looks.len() {
                job.desc.w[k] = job.reach(&look_bufs[k], 0, false)?;
                job.desc.wf[k] = reach_far(&mut job, look_fars[k].as_ref())?;
            }
        }
        if let Some((rel, index)) = right {
            job.desc.rf = index.map_or(rel, |ix| ix.of(rel)).far_reach(&mut job)?;
        }
        job.desc.totals = totals.reach(&mut job, 0, true)?;
        job.desc.counters = counters.reach(&mut job, 0, true)?;
        job.desc.o = out.reach_by(&mut job, true)?;
        job.desc.a = job.reach(&arena, 0, true)?;
        job.desc.f = job.reach(&fbuf, 0, false)?;
        job.desc.d = match &atoms {
            Some(a) => {
                self.program.resident.extend(a.resident_buffers());
                a.resident_in(self.open()?);
                a.reach(&mut job)?
            }
            None => job.reach(&self.dummy.buffer, 0, false)?,
        };
        // A join's finds a binding (`stage_count_one`'s, its scatter's rows out): placed with its input where that is
        // placed (its room its input's), as a row's values are.
        if !from_one && stage.mode == JOIN {
            let finds = self.scratch(if left.placed() { 16 } else { 8 * n })?;
            job.v_place = left.placed();
            job.desc.v = finds.reach(&mut job, 0, true)?;
            job.own_words.push(finds);
        }
        // A scan's candidates, found once by its prep (`PK_SCAN_PREP`, before its level's size script): `lo, n, tag,
        // how`. Its rows counted are `n`: its counts, their scan and its items its candidates', not its relation's
        // rows (a probed scan's counts were zeros past them, 37% of the CPU's `scan_count`). Then its lookups' rows a
        // candidate (`look_words`), where it has lookups.
        if from_one {
            let cands = self.scratch(16 + 4 * look_words)?;
            job.desc.v = cands.reach(&mut job, 0, true)?;
            job.own_words.push(cands);
        }
        (job.n, job.count, job.scatter) = (n, n, n);
        job.m = if from_one { (Some(job.desc.v + 4), stage.nr as usize) } else { (Some(job.desc.totals + 4 * in_slot as u64), left.room()) };
        // Where its level makes what it reads first (`queue`: an index it probes, rows copied, `prep_late`): its rows
        // counted its relation's, as its prep runs after them.
        job.m_late = (stage.r_len != 0).then(|| job.desc.r + stage.r_at + REL_ROWS + ROWS_LEN);
        let (l, o) = (left.key(job.desc.l), out.key(job.desc.o));
        job.order(&[l, job.desc.r, job.desc.w[0], job.desc.w[1], job.desc.w[2], job.desc.totals], &[o, job.desc.totals]);
        self.queue(job)
    }

    /// A witness stage (`WITNESS`, decision 0277) from `left` into `out`: per binding, the candidates of `right` in
    /// order until one that each of `rest`'s probes (semi- or anti-joins, at most `WITNESS_PROBES`) passes; then the
    /// bindings that have one, as a semi-join writes them. `stage`'s sizes, and the probes', are set here.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::code_rule_dsl) fn witness(&mut self, mut stage: Stage, left: &Table, right: (&DevRel, Option<&DevIndex>), screen: Option<&Screen>, rest: &[(Stage, &DevRel, Option<&DevIndex>)],
                                            in_slot: usize, out_slot: usize, totals: &Words, out: &Table) -> Result<(), Error> {
        assert!(rest.len() <= WITNESS_PROBES, "a witness of more probes than it takes");
        let format = views_format(std::iter::once(probed(right.0, right.1)).chain(rest.iter().map(|(_, rel, index)| probed(rel, *index))));
        stage.cap_in = left.room() as u32;
        stage.cap_out = out.room() as u32;
        stage.in_slot = in_slot as u32;
        stage.out_slot = out_slot as u32;
        stage.counter = NONE;
        stage.nslots = left.slots as u32;
        stage.agg[0] = rest.len() as u32;
        let rel = right.1.map_or(right.0, |ix| ix.of(right.0));
        bind_right(&mut stage, rel, right.1);
        let a = rel.wrap()?;
        let a_far = rel.far_link();
        let fbuf = self.screen(&mut stage, screen);
        let mut probes = [Stage::default(); WITNESS_PROBES];
        let mut bufs: Vec<Buffer> = Vec::new();
        let mut fars: Vec<Option<FarLink>> = Vec::new();
        for (k, (b, rel, ix)) in rest.iter().enumerate() {
            let mut b = *b;
            let rel = ix.map_or(*rel, |ix| ix.of(rel));
            bind_right(&mut b, rel, *ix);
            b.cap_in = left.room() as u32;
            probes[k] = b;
            let bound = rel.wrap()?;
            fars.push(rel.far_link());
            bufs.push(bound);
        }
        // The bindings with a witness out as they are: a semi-join's scatter (mode 1 writes the binding alone).
        let mut write = stage;
        write.mode = SEMI;
        write.nbinds = 0;
        write.screen = 0;
        {
            self.program.resident.extend(rel.resident_buffers());
            for &(_, r, ix) in rest {
                self.program.resident.extend(ix.map_or(r, |ix| ix.of(r)).resident_buffers());
            }
            let pass = self.open()?;
            rel.resident_in(pass);
            for &(_, r, ix) in rest {
                ix.map_or(r, |ix| ix.of(r)).resident_in(pass);
            }
        }
        let n = left.room() + 1;
        let dummy = self.dummy.buffer.clone();
        let mut job = Job::new(JobKind::Witness, format, stage);
        job.write = Some(Box::new(write));
        job.probes = Some(Box::new(probes));
        let mut caps = vec![(0, CAP_IN), (1, CAP_IN)];
        caps.extend((0..rest.len()).map(|k| (2, CAP_IN.past((std::mem::size_of::<Stage>() * k) as u64))));
        job.reads_placed(left, &caps);
        job.makes_placed(out, &[(0, CAP_OUT), (1, CAP_OUT)]);
        job.m = (Some(job.desc.totals), left.room());
        job.desc.l = left.reach_by(&mut job, false)?;
        job.desc.r = job.reach(&a, 0, false)?;
        job.desc.rf = reach_far(&mut job, a_far.as_ref())?;
        job.desc.totals = totals.reach(&mut job, 0, true)?;
        job.desc.o = out.reach_by(&mut job, true)?;
        job.desc.f = job.reach(&fbuf, 0, false)?;
        for k in 0..WITNESS_PROBES {
            job.desc.w[k] = job.reach(bufs.get(k).unwrap_or(&dummy), 0, false)?;
            job.desc.wf[k] = reach_far(&mut job, fars.get(k).and_then(Option::as_ref))?;
        }
        // A semi-join's scatter reads no arena, counters or names.
        job.desc.a = job.reach(&dummy, 0, false)?;
        job.desc.counters = job.reach(&dummy, 0, false)?;
        job.desc.d = job.reach(&dummy, 0, false)?;
        (job.n, job.count, job.scatter) = (n, n, n);
        job.m.0 = Some(job.desc.totals + 4 * in_slot as u64);
        let (l, o) = (left.key(job.desc.l), out.key(job.desc.o));
        job.order(&[l, job.desc.r, job.desc.w[0], job.desc.w[1], job.desc.w[2], job.desc.totals], &[o, job.desc.totals]);
        self.queue(job)
    }

    /// A mode 10 stage (`ROWTEXT`) from `left` into `out`: `row_text` (a SIMD group a row, its symbols' bytes read
    /// through the batch's atoms directory, decision 0478 step 2e), its automaton `auto` (a replacement's or a test's,
    /// in the automata block), and `id`: a test's (its verdicts) or the functions' (their texts, `ROW_KEPT`) in the
    /// batch's rolling cache; then its rows scattered.
    #[allow(clippy::too_many_arguments)]
    /// `right`: the relation a string join (`ROW_STRJOIN`) reads by its keys, as a stage's (`stage`), with its screen.
    pub(in crate::code_rule_dsl) fn row_stage(&mut self, mut stage: Stage, left: &Table, auto: Option<(&DevBytes, [u32; 4])>, id: u32, right: Option<(&DevRel, Option<&DevIndex>)>,
                                              screen: Option<&Screen>, in_slot: usize, out_slot: usize, totals: &Words, counters: &Words, counter: Option<usize>, out: &Table) -> Result<(), Error> {
        // A view's format only where it reads a relation: a made text per row reads none.
        let format = right.map_or(0, |(rel, index)| views_format(Some(probed(rel, index))));
        let rbuf: Buffer = match right {
            Some((rel, index)) => {
                let rel = index.map_or(rel, |ix| ix.of(rel));
                bind_right(&mut stage, rel, index);
                self.program.resident.extend(rel.resident_buffers());
                rel.resident_in(self.open()?);
                rel.wrap()?
            }
            None => self.dummy.buffer.clone(),
        };
        self.bind_node_texts(&mut stage)?;
        let fbuf = self.screen(&mut stage, screen);
        stage.cap_in = left.room() as u32;
        stage.cap_out = out.room() as u32;
        stage.in_slot = in_slot as u32;
        stage.out_slot = out_slot as u32;
        stage.counter = counter.map_or(NONE, |c| c as u32);
        stage.nslots = left.slots as u32;
        let n = left.room() + 1;
        let ngroups = left.room().clamp(1, 1024);
        // [scratch states, and the automaton's words]: a replacement's scratch holds its larger automaton's states, two
        // rows a lane; a test's table its parts' most (its words its parts, `text::table::Table`).
        let [kept, states, classes, start] = auto.map_or([1, 0, 0, 0], |a| a.1);
        let work = Held::new(ngroups * 2 * simd_group() * kept.max(1) as usize)?;
        // Its values a row: placed with its input where that is placed (its room its input's).
        let values = Held::new(if left.placed() { 16 } else { 8 * n })?;
        let arena = self.arena()?.buffer();
        let (g, g_at): (Buffer, u64) = auto.map_or_else(|| (self.dummy.buffer.clone(), 0), |a| (a.0.buffer.clone(), a.0.at));
        let atoms = self.atoms.clone().ok_or(Error::BackendCapacity)?;
        let cache = self.kept.clone().ok_or(Error::BackendCapacity)?;
        self.program.resident.extend(atoms.resident_buffers());
        atoms.resident_in(self.open()?);
        self.open()?.use_cache(&cache.cache.0, cache.cache.1);
        let mut job = Job::new(JobKind::Row, format, stage);
        job.reads_placed(left, &[(0, CAP_IN)]);
        job.makes_placed(out, &[(0, CAP_OUT)]);
        job.v_place = left.placed();
        let canonical = u32::from(self.arena()?.canon.is_some());
        job.p = Some([ngroups as u32, kept, states, classes, start, id, canonical, 0].iter().flat_map(|w| w.to_ne_bytes()).collect());
        job.desc.l = left.reach_by(&mut job, false)?;
        job.desc.a = job.reach(&arena, 0, true)?;
        job.desc.totals = totals.reach(&mut job, 0, true)?;
        job.desc.counters = counters.reach(&mut job, 0, true)?;
        job.desc.v = job.reach(&values.buffer, 0, true)?;
        job.desc.g = job.reach(&g, g_at, false)?;
        job.desc.s = job.reach(&work.buffer, 0, true)?;
        job.desc.d = atoms.reach(&mut job)?;
        job.desc.vc = job.reach(&cache.cache.0, cache.cache.1, true)?;
        // The store's kept cache: its block, all of it, written by the host too (decision 0751).
        self.program.writes.push(cache.block);
        job.desc.r = job.reach(&rbuf, 0, false)?;
        job.desc.f = job.reach(&fbuf, 0, false)?;
        // Its arena's canonical table, where its texts are kept one value a content (decision 0661): P[6] says so.
        let canon = self.arena()?.canon_buffer();
        job.desc.h = job.reach(canon.as_ref().unwrap_or(&self.dummy.buffer), 0, true)?;
        job.desc.o = out.reach_by(&mut job, true)?;
        // A SIMD group a row, a threadgroup each: its count's grid is its groups.
        (job.n, job.count, job.scatter) = (n, ngroups, n);
        job.m = (Some(job.desc.totals + 4 * in_slot as u64), left.room());
        job.own.extend([work, values]);
        let (l, o) = (left.key(job.desc.l), out.key(job.desc.o));
        job.order(&[l, job.desc.r, job.desc.totals], &[o, job.desc.totals]);
        self.queue(job)
    }

    /// `dedup_less`, its rows made distinct and written in `key`'s order (t58 increment A): sorted by their keys in
    /// the level's wide sort, each kept where its key is not the one before it's. The order is the head's first, so
    /// the host takes the rows as they lie and sorts nothing.
    #[allow(clippy::too_many_arguments)]
    /// Less `held`'s rows where given: a row kept where its bit is clear, and its bit set (`HeldBits`).
    pub(in crate::code_rule_dsl) fn dedup_sorted(&mut self, table: &Table, cols: &[usize], in_slot: usize, out_slot: usize, totals: &Words, out: &Table,
                                                 held: Option<HeldBits<'_>>, key: &SortKey) -> Result<(), Error> {
        self.dedup_with(table, cols, in_slot, out_slot, totals, out, None, Some((key, held)))
    }

    /// `table`'s distinct rows over slots `cols` (at most 16) into `out` (a column per slot of `cols`, in that order,
    /// the same capacity), their count into `totals[out_slot]`; the first of equal rows is kept, and the order kept.
    /// Queued in the batch's level, as a stage is: a stratum's heads' dedups launch together.
    pub(in crate::code_rule_dsl) fn dedup(&mut self, table: &Table, cols: &[usize], in_slot: usize, out_slot: usize, totals: &Words, out: &Table) -> Result<(), Error> {
        self.dedup_less(table, cols, in_slot, out_slot, totals, out, None)
    }

    /// `dedup`, less the rows relation `held.0` holds (decision 0567): read through its map (`held.1`, every row of
    /// the relation placed in it, `set_map`), its columns `table`'s `cols` in order. Its rows out are placed in the map
    /// as the rows they become past the relation's rows as the device holds them (`append_live` writes them there).
    #[allow(clippy::too_many_arguments)]
    pub(in crate::code_rule_dsl) fn dedup_less(&mut self, table: &Table, cols: &[usize], in_slot: usize, out_slot: usize, totals: &Words, out: &Table,
                                               held: Option<(&DevRel, LatMap<'_>)>) -> Result<(), Error> {
        self.dedup_with(table, cols, in_slot, out_slot, totals, out, held, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn dedup_with(&mut self, table: &Table, cols: &[usize], in_slot: usize, out_slot: usize, totals: &Words, out: &Table,
                  held: Option<(&DevRel, LatMap<'_>)>, sorted: Option<(&SortKey, Option<HeldBits<'_>>)>) -> Result<(), Error> {
        let (key, bits) = (sorted.map(|s| s.0), sorted.and_then(|s| s.1));
        assert!(cols.len() <= 16 && out.room() == table.room());
        // Its statistics (`Words::stats`): its head's, or its own of counts alone.
        let own_stats = match held.and_then(|h| h.1.stats).or(bits.and_then(|b| b.stats)) {
            Some(_) => None,
            None => Some(Words::stats(false, 0, 0)?),
        };
        let stats = held.and_then(|h| h.1.stats).or(bits.and_then(|b| b.stats)).or(own_stats.as_ref()).expect("its statistics");
        let places = (2 * table.room()).next_power_of_two().max(16);
        let mut d = [0u32; 32];
        d[0] = table.room() as u32;
        d[1] = in_slot as u32;
        d[2] = out_slot as u32;
        d[3] = cols.len() as u32;
        d[4] = (places - 1) as u32;
        for (i, &c) in cols.iter().enumerate() {
            d[5 + i] = c as u32;
        }
        d[21] = out.room() as u32;
        d[22] = places as u32;
        let hb = match held {
            Some((r, map)) => {
                assert!(map.places.is_power_of_two() && cols.len() == r.cols && cols.len() <= 8);
                // A map that grows at a park: read only, its rows placed after the gate (`set_place`).
                (d[23], d[24]) = (if map.grows.is_some() { 2 } else { 1 }, (map.places - 1) as u32);
                for (w, v) in [(26, r.at), (28, r.rows_at()), (30, map.at as u64)] {
                    (d[w], d[w + 1]) = (v as u32, (v >> 32) as u32);
                }
                if map.grows.is_none() {
                    self.writes_map(&map);
                }
                // Its codec (decision 0747, step 3): in its method word's bits 4 on, a packed one's key its `HeadKeyP`;
                // its method, its selector's (step 5), in bits 0..4.
                assert_eq!(map.codec != SET_IDFP, map.key.is_some(), "a packed map's key");
                d[25] |= map.codec << 4 | map.method.bits() | if map.filtered { DEDUP_FILTERED } else { 0 };
                Some((r, bound(map.home)?))
            }
            None => None,
        };
        // Sorted (t58 increment A): its keys in the level's wide sort, no places.
        if let Some(k) = key {
            d[25] = 1;
            // Its rows decoded from their keys (`head_row`): every column a part, and none held (no row to probe).
            assert!(k.parts.len() <= 16 && k.bits <= 64 && k.parts.iter().all(|&(c, _, _)| (c as usize) < cols.len()));
            assert!((0..cols.len() as u32).all(|c| k.parts.iter().any(|p| p.0 == c)), "a sorted dedup's every column in its key");
            assert!(held.is_none(), "a sorted dedup less a map's rows");
        }
        // Less a bitmap's rows (`HeldBits`): its index bits in the map's mask word, its place in its block.
        let bb = match bits {
            Some(hb) => {
                let k = key.expect("a bitmap's dedup sorted");
                assert!(k.index_bits() == hb.bits && hb.bits <= HELD_BITS_MAX);
                (d[23], d[24]) = (1, hb.bits);
                (d[30], d[31]) = (hb.at as u32, (hb.at as u64 >> 32) as u32);
                self.writes_bits(&hb);
                Some(bound(hb.home)?)
            }
            None => None,
        };
        // Its places placed with its input where that is placed: twice its rows, a power of two (5d); and as many
        // again past them, each row's place (`dedup_claim_one`'s, its mark's), then its rows' hashes' low halves and
        // high (its claim's, its mark's and its placing's: decision 0747). A sorted one has none.
        let p = self.scratch(if table.placed() || key.is_some() { 16 } else { 4 * 4 * places })?;
        let n = table.room() + 1;
        let mut job = Job::new(JobKind::Dedup, 0, Stage::default());
        job.dedup = Some(d);
        job.dedup_map = held.and_then(|(_, m)| m.grows);
        job.reads_placed(table, &[(3, DD_CAP)]);
        job.makes_placed(out, &[(3, DD_OCAP)]);
        // 4 words a place: its places, its rows' places, their hashes' halves.
        job.h_place = (table.placed() && key.is_none()).then_some(HPlace { block: 3, places: Some(DD_PLACES), mask: DD_MASK, arrays: 4 });
        job.desc.l = table.reach_by(&mut job, false)?;
        job.desc.totals = totals.reach(&mut job, 0, true)?;
        job.desc.h = p.reach(&mut job, 0, true)?;
        if let Some(k) = key {
            job.p = Some(k.words().iter().flat_map(|x| x.to_ne_bytes()).collect());
            (job.wide, job.key_bits, job.presorted) = (table.room(), k.bits, k.presorted);
        }
        // A packed map's key, its rows packed by it (`set_pack`); a sorted one's is its sort's (ranked in its level).
        if let Some(k) = held.and_then(|(_, m)| m.key).filter(|_| key.is_none()) {
            job.p = Some(k.words().iter().flat_map(|x| x.to_ne_bytes()).collect());
        }
        job.desc.o = out.reach_by(&mut job, true)?;
        job.desc.counters = stats.reach(&mut job, 0, true)?;
        let (mut reads, mut writes) = (vec![table.key(job.desc.l), job.desc.totals], vec![out.key(job.desc.o), job.desc.totals, job.desc.counters]);
        if let Some((r, hb)) = hb {
            job.desc.s = job.reach(&r.buffer.buffer, 0, false)?;
            job.desc.vc = job.reach(&hb.buffer, 0, true)?;
            reads.push(job.desc.s);
            writes.push(job.desc.vc);
            job.own.push(hb);
        }
        if let Some(bb) = bb {
            job.desc.vc = job.reach(&bb.buffer, 0, true)?;
            writes.push(job.desc.vc);
            job.own.push(bb);
        }
        // Its clear a thread for 4 places (`dedup_clear_one`), and 64 at least: its statistics' registers, 4 a thread;
        // a sorted one's keys instead (`dedup_key_one`).
        (job.n, job.count, job.scatter, job.clear, job.claim) = if key.is_some() { (n, n, n, 0, 0) } else { (n, n, n, (places / 4).max(64), table.room()) };
        job.m = (Some(job.desc.totals + 4 * in_slot as u64), table.room());
        job.own_words.push(p);
        job.own_words.extend(own_stats);
        job.order(&reads, &writes);
        self.queue(job)
    }

    /// `n` rows of `src` into `dst` at row `dst_off`, column k of `dst` as `cols[k]` says (a column of `src`, or a
    /// constant): a head's rows into its union, a union's new rows onto its relation.
    pub(in crate::code_rule_dsl) fn copy_rows(&mut self, src: Rows<'_>, n: usize, cols: &[Col], dst: Rows<'_>, dst_off: usize) -> Result<(), Error> {
        self.copy(src, n, None, cols, dst, dst_off, None)
    }

    /// A head's rows written in place (decision 0325 step 4): `src`'s first rows (as many as slot `count` of `totals`
    /// holds, at most `cap`; `cap` of them with no slot) into rows `at..` of `dst`, a relation in its block whose
    /// chunks hold `at + cap` rows (the head's own tail past its rows, decision 0384 step 3). Each column of the head
    /// is a column of `src` or a constant (`cols`). The batch keeps `dst`'s block until its work completes.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::code_rule_dsl) fn place_rows(&mut self, src: Rows<'_>, cap: usize, count: Option<usize>, totals: &Words, cols: &[Col], dst: DevRel, at: usize) -> Result<(), Error> {
        self.copy(src, cap, count.map(|c| (c, totals)), cols, Rows::Rel(&dst), at, None)?;
        Ok(())
    }

    /// A round's new rows onto a live relation (`DevRel::live`, decision 0603 step 3): `src`'s first rows (as many as slot
    /// `count.0` of `count.1` holds, at most `cap`) past `dst`'s rows as the device claimed them when the copy runs.
    /// The round's end claims them (`round_end`).
    pub(in crate::code_rule_dsl) fn append_live(&mut self, src: Rows<'_>, cap: usize, count: (usize, &Words), cols: &[Col], dst: &DevRel) -> Result<(), Error> {
        assert!(dst.live, "rows appended past a live relation's length");
        self.copy_to(src, cap, Some(count), cols, Rows::Rel(dst), 0, None, true)
    }

    /// `n` rows of `src` (as many as slot `count.0` of `count.1` holds, at most `n`), each column of `dst` a column of
    /// `src` or a constant (`cols`), into `dst`'s rows `dst_off..` (past the word at reference `off` too, when given):
    /// `rows_copy`, either side a table or a relation in its block.
    #[allow(clippy::too_many_arguments)]
    fn copy(&mut self, src: Rows<'_>, n: usize, count: Option<(usize, &Words)>, cols: &[Col], dst: Rows<'_>, dst_off: usize, off: Option<u64>) -> Result<(), Error> {
        self.copy_to(src, n, count, cols, dst, dst_off, off, false)
    }

    /// `copy`; `at_len`: past the destination's rows as the device claimed them when it runs too (a live relation's,
    /// `DevRel::live`: its rows at most `rows`, so `n` more lie within its room past `rows - n`).
    #[allow(clippy::too_many_arguments)]
    fn copy_to(&mut self, src: Rows<'_>, n: usize, count: Option<(usize, &Words)>, cols: &[Col], dst: Rows<'_>, dst_off: usize, off: Option<u64>, at_len: bool) -> Result<(), Error> {
        if n == 0 {
            return Ok(());
        }
        assert!(cols.len() <= 16);
        let format = views_format(match src {
            Rows::Rel(r) => Some(r),
            Rows::Table(_) => None,
        });
        let (s, src_rows, src_at, _, s_off) = src.of()?;
        let (d, dst_rows, dst_at, dst_rows_at, d_off) = dst.of()?;
        let src_from = match src {
            Rows::Rel(r) => r.from,
            Rows::Table(_) => 0,
        };
        if let Rows::Rel(r) = dst {
            assert_eq!(r.from, 0, "a copy into a relation's rows from its first");
        }
        if let Rows::Rel(r) = dst {
            self.writes(r, "rows copied");
        }
        // A placed source's rows are the device's (its room patched by its size script): past its guess.
        assert!(n <= src_rows.max(1) || matches!(src, Rows::Table(t) if t.placed()), "a copy of {n} rows of a source of {src_rows}");
        // A live relation's room is its gate's (`gate`): the count it copies is within it, its threads are `n`.
        let live = matches!(dst, Rows::Rel(r) if r.live);
        assert!(at_len || live || dst_off + n <= dst_rows, "a copy of {n} rows at {dst_off} into a destination of {dst_rows}");
        let mut p = CopyParams {
            konst: [0; 16], src: [NONE; 16], n: n as u32, ncols: cols.len() as u32, src_stride: src_rows as u32, dst_stride: dst_rows as u32,
            dst_off: dst_off as u32, count_slot: count.map_or(NONE, |c| c.0 as u32), src_from, pad: 0, off: off.unwrap_or(0), src_at, dst_rows_at, v_dir: 0, r_view: 0, flags: u32::from(off.is_some()) | if at_len { 2 } else { 0 },
        };
        let view = match src {
            Rows::Rel(r) => r.view.as_ref().map(|_| r),
            _ => None,
        };
        if let Some(v) = view.and_then(|r| r.view.as_ref()) {
            p.v_dir = v.dir;
            p.r_view = v.kind;
        }
        for (k, c) in cols.iter().enumerate() {
            match *c {
                Col::From(c) => p.src[k] = c as u32,
                Col::Const(v) => p.konst[k] = v,
            }
        }
        // SAFETY: `CopyParams` is `repr(C)` integers with no padding (its size asserted above).
        let bytes = unsafe { std::slice::from_raw_parts((&p as *const CopyParams).cast::<u8>(), std::mem::size_of::<CopyParams>()) };
        let totals = count.map_or_else(|| (self.dummy.buffer.clone(), 0), |c| (c.1.buffer().clone(), c.1.byte(0)));
        if let Some(r) = view {
            self.program.resident.extend(r.resident_buffers());
            r.resident_in(self.open()?);
        }
        // Queued in the batch's level, whose copies launch first, all in one launch (`flush`).
        let mut job = Job::new(JobKind::Copy, format, Stage::default());
        if p.v_dir != 0 {
            job.names(p.v_dir);
            self.program.dirs.push(p.v_dir);
        }
        // Its rows' place past a word an earlier phase wrote (`sum_one`): a reference its parameters hold.
        if let Some(o) = off {
            job.names(o);
        }
        job.p = Some(bytes.to_vec());
        job.p_refs = vec![std::mem::offset_of!(CopyParams, off), std::mem::offset_of!(CopyParams, v_dir)];
        // A placed source: its rows' room the device's, its threads its own at most.
        let src_key = match src {
            Rows::Table(t) => {
                job.reads_placed(t, &[(4, CP_N), (4, CP_SRC_STRIDE)]);
                t.place.as_ref().map(|p| p.key)
            }
            Rows::Rel(_) => None,
        };
        // A placed destination (a union, placed by its sources' total before its copies): its stride the device's.
        let dst_key = match dst {
            Rows::Table(t) if t.placed() => {
                job.writes_placed(t, &[(4, CP_DST_STRIDE)]);
                t.place.as_ref().map(|p| p.key)
            }
            _ => None,
        };
        job.desc.l = job.reach(&s, s_off, false)?;
        if let Rows::Rel(r) = src {
            job.desc.rf = r.far_reach(&mut job)?;
        }
        job.desc.o = job.reach(&d, d_off, true)?;
        job.desc.totals = job.reach(&totals.0, totals.1, false)?;
        job.rows = count.map(|(slot, _)| (job.desc.totals + 4 * slot as u64, 0));
        job.count = n;
        job.off_word = off;
        // Its rows written, of its destination: a relation's own (its descriptor's place in its block, `dst_at`), so
        // copies into two relations of one block (a wave's units' heads, `Part::for_writes_beside`) are apart.
        let dst_id = job.desc.o + dst_at;
        job.span = Some(if at_len || live { (dst_id, 0, dst_rows.max(dst_off + n)) } else { (dst_id, dst_off, dst_off + n) });
        let mut reads = vec![src_key.unwrap_or(job.desc.l)];
        reads.extend(count.map(|_| job.desc.totals));
        reads.extend(off);
        job.order(&reads, &[dst_key.unwrap_or(job.desc.o)]);
        self.queue(job)
    }

    /// The rows of `srcs` end to end into `dst` (a union): each source's first rows, as many as slot `slot` of its
    /// `words` holds (at most `cap`), its columns `cols`, past the rows of the sources before it; their total into
    /// slot `total.1` of `total.0`. Every count is the device's, read where an earlier phase wrote it: the offsets
    /// are a phase (`sum_one`), then the copies. A placed `dst` (`Batch::table`) is placed by the total, its room
    /// the device's (decision 0603 step 5d); past an unplaced one's room, the program stops before the copies (a
    /// gate).
    pub(in crate::code_rule_dsl) fn append_rows(&mut self, srcs: &[(&Table, usize, &Words, usize, &[Col])], dst: &Table, total: (&Words, usize)) -> Result<(), Error> {
        self.append_rows_each(&[(srcs, dst, total)])
    }

    /// `append_rows` for each of `unions`, level-major: every union's sum, then every one's copies. One union at a
    /// time, its copies (the first phase of a level) after its sum gave each union a level of its own and the next
    /// union's sum (a wave's units' heads, decision 0724 §9).
    pub(in crate::code_rule_dsl) fn append_rows_each(&mut self, unions: &[AppendRows<'_>]) -> Result<(), Error> {
        let mut offs: Vec<Option<(Words, u64)>> = Vec::with_capacity(unions.len());
        for &(srcs, dst, total) in unions {
            if srcs.is_empty() {
                total.0.set(total.1, 0);
                offs.push(None);
                continue;
            }
            assert!(dst.placed() || srcs.iter().map(|s| s.1).sum::<usize>() <= dst.cap, "a union's room for its sources' rows");
            let o = self.scratch(4 * srcs.len())?;
            let mut job = Job::new(JobKind::Sum, 0, Stage::default());
            let oa = o.reach(&mut job, 0, true)?;
            let ta = total.0.reach(&mut job, 0, true)?;
            let mut p: Vec<u64> = vec![srcs.len() as u64, job.names(ta + 4 * total.1 as u64)];
            // Its total's word, then each part's source and offset (`SumP`): the words that hold an address.
            let mut refs = vec![8];
            let mut reads = Vec::new();
            for (i, (_, _, w, slot, _)) in srcs.iter().enumerate() {
                let wa = w.reach(&mut job, 0, false)?;
                reads.push(wa);
                refs.extend([8 * p.len(), 8 * p.len() + 8]);
                p.extend([job.names(wa + 4 * *slot as u64), job.names(oa + 4 * i as u64)]);
            }
            job.p = Some(as_bytes(&p).to_vec());
            job.p_refs = refs;
            job.count = 1;
            job.order(&reads, &[oa, ta]);
            job.own_words.push(o.clone());
            self.queue(job)?;
            offs.push(Some((o, oa)));
        }
        for (&(srcs, dst, total), o) in unions.iter().zip(&offs) {
            let Some((_, oa)) = o else { continue };
            // A placed source's rows are the device's: past an unplaced destination's room, the program stops before
            // the copies. A placed one is placed by them.
            if !dst.placed() && srcs.iter().any(|s| s.0.placed()) {
                self.gate(&[(At::Word(total.0, total.1), None, dst.cap)])?;
            }
            if dst.placed() {
                // Placed by its sources' total, at the start of the level after the sum's (its copies' level).
                let mut place = Job::new(JobKind::Place, 0, Stage::default());
                let tw = total.0.reach(&mut place, 0, false)?;
                place.makes_placed(dst, &[]);
                place.o_rows = Some(OutRows::Word(tw + 4 * total.1 as u64));
                place.order(&[tw], &[]);
                self.queue(place)?;
            }
            for (i, (src, cap, w, slot, cols)) in srcs.iter().enumerate() {
                self.copy(Rows::Table(src), *cap, Some((*slot, *w)), cols, Rows::Table(dst), 0, Some(oa + 4 * i as u64))?;
            }
        }
        Ok(())
    }

    /// A gate (decision 0540's rerun, decision 0603 point 4): the program stops here when a check's word (and its
    /// second, when given: a relation's rows and a round's new rows onto it) holds more than its `cap`, before any later phase reads the short table (`gate_one`). `finish` then says it
    /// stopped (`Done::stopped`), and the work after the gate is left undone: the caller grows the tables and
    /// encodes the work again.
    pub(in crate::code_rule_dsl) fn gate(&mut self, checks: &[(At<'_>, Option<At<'_>>, usize)]) -> Result<(), Error> {
        self.gate_rooms(checks, Vec::new())
    }

    /// `gate`, where check `t` of each of `rooms` is of a room mapped as its rows reach it (decision 0603's fewer
    /// reruns): past its cap the program parks after the gate, the host grows the room (`RoomGrow`), writes its cap
    /// again, re-points what the program reaches of the blocks it grew (`Kit::grow_rooms`), and goes on from the phase
    /// after the gate. A check past a cap of no room stops the program, as `gate`'s do.
    pub(in crate::code_rule_dsl) fn gate_rooms(&mut self, checks: &[(At<'_>, Option<At<'_>>, usize)], rooms: Vec<(usize, RoomGrow)>) -> Result<(), Error> {
        if checks.is_empty() {
            return Ok(());
        }
        let mut job = Job::new(JobKind::Gate, 0, Stage::default());
        let mut p: Vec<u64> = vec![checks.len() as u64, 0];
        // Each check's count and plus (`GateCheck`).
        let mut refs = Vec::new();
        let mut reads = Vec::new();
        for (at, plus, cap) in checks {
            let wa = at.reach(&mut job, false)?;
            let pa = match plus {
                Some(b) => b.reach(&mut job, false)?,
                None => wa,
            };
            reads.extend([wa, pa]);
            let cap = u64::try_from(*cap).ok().filter(|&c| c <= u64::from(u32::MAX)).unwrap_or(u64::from(u32::MAX));
            // Check `t` after the gate's two words, three words a check.
            let room = rooms.iter().any(|r| r.0 == p.len() / 3);
            refs.extend([8 * p.len(), 8 * p.len() + 8]);
            p.extend([wa, pa, cap | u64::from(plus.is_some()) << 32 | u64::from(room) << 33]);
        }
        job.p = Some(as_bytes(&p).to_vec());
        job.p_refs = refs;
        job.rooms = rooms;
        job.count = checks.len();
        job.order(&reads, &[]);
        // Alone in its level: everything queued before it runs before it (an index queued before a gate is built
        // whether it stops or not), and nothing queued after it runs before it.
        self.flush()?;
        self.queue(job)?;
        self.flush()?;
        self.gated = true;
        Ok(())
    }

    /// The program's tail of its rooms' growth (decision 0603's fewer reruns), after its rounds: for each of `heads`
    /// (its head, its relation, its key's columns, its map now, and its map's places at most), a growth of its key
    /// map, every key placed again, its parameters the host's at a park (`Kit::grow_rooms`: none grows where its map
    /// did not); then a jump to the phase after the gate that parked, which the host writes. No phase reaches it but a
    /// park's release, so the program ends before it (`Ran::last`).
    /// A set head's map (`set`) grows by code 8: each place placed again from the hash it keeps (decision 0747).
    pub(in crate::code_rule_dsl) fn lattice_tail(&mut self, heads: &[(usize, &DevRel, usize, LatMap<'_>, usize, bool)], round: &Words, one: &Words) -> Result<(), Error> {
        self.flush()?;
        self.program.rooms.tail = Some(Tail { first: self.program.phases.len() as u32, grows: Vec::new(), jump: None });
        for &(h, r, nkeys, map, most, set) in heads {
            // Its items as its map's places at most; its masks the host's (none grows until it writes them).
            let p = LatParams { top: 0, n: 0, had: 0, nkeys: nkeys as u32, code: if set { 8 } else { 0 }, after: NONE, pmask: 0, hmask: (map.places - 1) as u32, level: map.codec, omask: u32::MAX,
                                counted: 0, r_at: r.at, r_rows_at: r.rows_at(), h_at: map.at as u64, h0_at: map.at as u64 };
            self.writes_map(&map);
            let hb = bound(map.home)?;
            let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
            job.desc.s = job.reach(&r.buffer.buffer, 0, false)?;
            job.desc.vc = job.reach(&hb.buffer, 0, true)?;
            job.desc.g = job.reach(&hb.buffer, 0, false)?;
            for d in [&mut job.desc.l, &mut job.desc.a, &mut job.desc.totals, &mut job.desc.h, &mut job.desc.o, &mut job.desc.counters, &mut job.desc.v] {
                *d = job.desc.g;
            }
            job.p = Some(lat_bytes(&p).to_vec());
            job.lat = Some((h, true));
            job.lat_tail = true;
            (job.count, job.clear, job.lattice) = (0, 0, [most, most / 2]);
            job.order(&[job.desc.s, job.desc.g], &[job.desc.vc]);
            job.own.push(hb);
            self.queue(job)?;
        }
        self.flush()?;
        // The jump: a round's end of no claims (the round's arena is the round's, its folds still to read it).
        let mut job = Job::new(JobKind::Round, 0, Stage::default());
        let ra = round.reach(&mut job, 0, true)?;
        let oa = one.reach(&mut job, 0, false)?;
        // Its next the end until a park's release writes it (`Kit::release`).
        let p: Vec<u64> = vec![ra, 1 | u64::from(u32::MAX) << 32, u64::from(TAIL_END), 0, oa, 4 | 1 << 32];
        job.p = Some(as_bytes(&p).to_vec());
        // Its round's word, its op's to and from (`RoundP`, `RoundOp`).
        job.p_refs = vec![0, 24, 32];
        job.count = 1;
        job.jump = true;
        job.order(&[oa], &[ra]);
        self.queue(job)?;
        self.flush()
    }

    /// The phase the next level flushed begins (`Program::phase`): a round's first, which a round's end jumps to.
    pub(in crate::code_rule_dsl) fn next_phase(&mut self) -> Result<u32, Error> {
        self.flush()?;
        Ok(self.program.phases.len() as u32)
    }

    /// A round's end (decision 0603 step 3, `round_one`), alone in its level: `ops` in order (its new rows claimed,
    /// its next deltas' lengths set, its words emptied for the next round, its counts summed and logged), the round
    /// counted in slot 0 of `round`; then the round after, from phase `next` (`next_phase`; none: the phase after its
    /// own). The program ends when no `RoundOp::Any` word is non-zero (`Done::ended`) and fails past round `max`
    /// (`Done::past_rounds`). A round that made rows and whose `RoundOp::Work` words sum under `narrow` (0: never)
    /// stops it, handed back to the CPU (`Done::narrow`, decision 0657). Its rounds go on across its launches: a
    /// launch's GPU time is its workers' budgets' (decision 0603 point 5).
    pub(in crate::code_rule_dsl) fn round_end(&mut self, ops: &[RoundOp<'_>], round: &Words, max: u32, narrow: u32, next: Option<u32>) -> Result<(), Error> {
        // Alone in its level: the round's work all before it, the next round's after. Its phase is the next one
        // (`next_phase`); none given, the round after goes on from the phase after it.
        self.flush()?;
        let next = next.unwrap_or(self.program.phases.len() as u32 + 1);
        let mut job = Job::new(JobKind::Round, 0, Stage::default());
        let ra = round.reach(&mut job, 0, true)?;
        let mut p: Vec<u64> = vec![ra, u64::from(ops.len() as u32) | u64::from(max) << 32, u64::from(next) | u64::from(narrow) << 32];
        // Its round's word, then each op's to and from (`RoundP`, `RoundOp`).
        let mut refs = vec![0];
        let (mut reads, mut writes) = (Vec::new(), vec![ra]);
        let word = |job: &mut Job, at: &At<'_>, write: bool| at.reach(job, write);
        // A relation's length it sets: a word of the relation's block its job writes (decision 0751).
        for op in ops {
            if let RoundOp::Add(At::Len(r), _) | RoundOp::Set(At::Len(r), _) = op
                && r.home.is_some()
            {
                self.program.writes.push((std::ptr::from_ref(&r.relation().rows.len) as usize, 4));
            }
        }
        for op in ops {
            let (to, from, code, n) = match op {
                RoundOp::Add(to, from) => (word(&mut job, to, true)?, word(&mut job, from, false)?, 0u32, 1usize),
                RoundOp::Set(to, from) => (word(&mut job, to, true)?, word(&mut job, from, false)?, 1, 1),
                RoundOp::Zero(w, at, n) => {
                    assert!(at + n <= w.len, "words emptied past their end");
                    (w.reach(&mut job, 4 * *at as u64, true)?, 0, 2, *n)
                }
                RoundOp::Log(w, from) => (w.reach(&mut job, 0, true)?, word(&mut job, from, false)?, 3, w.len),
                RoundOp::Any(from) => (0, word(&mut job, from, false)?, 4, 1),
                RoundOp::Work(from) => (0, word(&mut job, from, false)?, 6, 1),
                RoundOp::Sum(to, from) => {
                    assert!(from.len <= to.len, "counts summed into fewer words");
                    (to.reach(&mut job, 0, true)?, from.reach(&mut job, 0, false)?, 5, from.len)
                }
            };
            if to != 0 {
                writes.push(to);
            }
            if from != 0 {
                reads.push(from);
            }
            refs.extend([8 * p.len(), 8 * p.len() + 8]);
            p.extend([to, from, u64::from(code) | (n as u64) << 32]);
        }
        // The arena's top emptied: a round's counts are its own (decision 0603 step 5).
        let top = job.names(self.program.top()?);
        refs.extend([8 * p.len(), 8 * p.len() + 8]);
        p.extend([top, 0, 2 | 1 << 32]);
        p[1] += 1;
        writes.push(top);
        job.p = Some(as_bytes(&p).to_vec());
        job.p_refs = refs;
        job.count = 1;
        job.order(&reads, &writes);
        self.queue(job)?;
        self.flush()?;
        // The indexes queued after it are built only where the program passes it (`Building::behind`): its count
        // past it, from where the host set it before the program runs (a stratum's rounds go on across programs).
        let ends = self.ends.as_ref().map_or_else(|| round.get(0), |b| b.1) + 1;
        self.ends = Some(Behind(std::rc::Rc::new(round.reader(0)), ends));
        Ok(())
    }

    /// Its programs that reach a block through two of its wraps (`Done::rewrapped`) are encoded again by its caller,
    /// not failed.
    pub(in crate::code_rule_dsl) fn again_on_rewrap(&mut self) {
        self.again_on_rewrap = true;
    }

    /// A lattice head's key map made or grown before a program's rounds fold into it (`MapFirst::Ready`): emptied, and
    /// every key of the old one `old` placed in it again (`lat_hclear_one`, `lat_rehash_one`). `r`: the relation its
    /// slots' rows are of, its key its first `nkeys` columns.
    /// A set's map (`dedup_less`) emptied and every row of `r`'s first `n` placed in it, a key of its own (code 4 of
    /// `lat_rehash_one`): a program's first work, so a round its gate stopped leaves nothing in it.
    pub(in crate::code_rule_dsl) fn set_map(&mut self, r: &DevRel, n: usize, map: LatMap<'_>) -> Result<(), Error> {
        assert!(map.places.is_power_of_two() && 2 * n <= map.places && r.cols <= 8);
        // Its statistics' held filter emptied and every row added (`had` 1: `a` is its statistics, `Words::stats`).
        let p = LatParams { top: 0, n: n as u32, had: u32::from(map.stats.is_some()), nkeys: r.cols as u32, code: 4, after: NONE, pmask: 0, hmask: (map.places - 1) as u32, level: map.codec, omask: 0,
                            counted: 0, r_at: r.at, r_rows_at: r.rows_at(), h_at: map.at as u64, h0_at: 0 };
        self.writes_map(&map);
        let hb = bound(map.home)?;
        let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
        job.desc.s = job.reach(&r.buffer.buffer, 0, false)?;
        job.desc.vc = job.reach(&hb.buffer, 0, true)?;
        for d in [&mut job.desc.l, &mut job.desc.a, &mut job.desc.totals, &mut job.desc.h, &mut job.desc.o, &mut job.desc.counters, &mut job.desc.v, &mut job.desc.g] {
            *d = job.desc.s;
        }
        if let Some(st) = map.stats {
            job.desc.a = st.reach(&mut job, 0, true)?;
        }
        // Its codec `level`; a packed one's key's `HeadKeyP` past its `LatP`, for its rows' keys.
        let mut bytes = lat_bytes(&p).to_vec();
        if let Some(k) = map.key {
            bytes.extend(k.words().iter().flat_map(|x| x.to_ne_bytes()));
        }
        job.p = Some(bytes);
        (job.count, job.clear, job.lattice) = (0, 0, [map.places, n]);
        let mut writes = vec![job.desc.vc];
        writes.extend(map.stats.map(|_| job.desc.a));
        job.order(&[job.desc.s], &writes);
        job.own.push(hb);
        self.queue(job)
    }

    /// A round's new rows placed in its set head's map after its gate (code 7 of `lat_rehash_one`): `r`'s rows past its
    /// rows as the device holds them, as many as slot `count.0` of `count.1` holds (its items those rows', `cap` its
    /// threads as guessed), once
    /// `append_live` wrote them there. Its dedup read the map only (`Dedup::seen` 2), so a park before it grew the map
    /// with every row it held; a map that grows is re-pointed here too (`LatMap::grows`, `Rooms::folds`).
    /// Its rows' hashes are its dedup's (`fresh`, its rows out, column `r.cols`: `dedup_less` of a map that grows writes
    /// them there), so none is read or hashed again (decision 0747).
    pub(in crate::code_rule_dsl) fn set_place(&mut self, r: &DevRel, fresh: &Table, cap: usize, count: (usize, &Words), map: LatMap<'_>) -> Result<(), Error> {
        assert!(map.places.is_power_of_two() && r.cols <= 8 && fresh.slots > r.cols);
        let p = LatParams { top: r.cols as i64, n: u32::MAX, had: u32::from(map.stats.is_some()), nkeys: r.cols as u32, code: 7, after: NONE, pmask: fresh.room() as u32, hmask: (map.places - 1) as u32, level: map.codec, omask: 0,
                            counted: 0, r_at: r.at, r_rows_at: r.rows_at(), h_at: map.at as u64, h0_at: 4 * count.0 as u64 };
        self.writes_map(&map);
        let hb = bound(map.home)?;
        let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
        // Its relation as `append_live` writes it (its block's wrap), so it runs after that copy.
        job.desc.s = job.reach(&r.wrap()?, 0, false)?;
        job.desc.vc = job.reach(&hb.buffer, 0, true)?;
        job.desc.g = count.1.reach(&mut job, 0, false)?;
        for d in [&mut job.desc.a, &mut job.desc.totals, &mut job.desc.h, &mut job.desc.o, &mut job.desc.counters, &mut job.desc.v] {
            *d = job.desc.s;
        }
        // Its statistics' held filter, which it adds its rows to (`had` 1).
        if let Some(st) = map.stats {
            job.desc.a = st.reach(&mut job, 0, true)?;
        }
        // Its rows' hashes' stride its room, or where it is placed its size script's.
        job.reads_placed(fresh, &[(4, LP_PMASK)]);
        job.desc.l = fresh.reach_by(&mut job, false)?;
        job.p = Some(lat_bytes(&p).to_vec());
        job.lat = map.grows.map(|h| (h, false));
        // Its items as many as the round's rows (its count's word on the device), `cap` its threads as guessed.
        job.rows = Some((job.desc.g + 4 * count.0 as u64, 0));
        (job.count, job.clear, job.lattice, job.set_place) = (0, 0, [0, 0], cap);
        let mut writes = vec![job.desc.vc];
        writes.extend(map.stats.map(|_| job.desc.a));
        job.order(&[job.desc.s, job.desc.g, fresh.key(job.desc.l)], &writes);
        job.own.push(hb);
        self.queue(job)
    }

    /// A set head's held bitmap (`HeldBits`) emptied and every row of `r`'s first `n` set in it, its bit at its index
    /// under `key` (code 6 of `lat_hclear_one` and `lat_rehash_one`): a program's first work, as `set_map`'s.
    pub(in crate::code_rule_dsl) fn set_bits(&mut self, r: &DevRel, n: usize, bits: HeldBits<'_>, key: &SortKey) -> Result<(), Error> {
        let words = HeldBits::words_for(bits.bits);
        assert!(key.index_bits() == bits.bits && bits.bits <= HELD_BITS_MAX && r.cols <= 8 && key.parts.iter().all(|p| (p.0 as usize) < r.cols));
        let p = LatParams { top: 0, n: n as u32, had: 0, nkeys: r.cols as u32, code: 6, after: NONE, pmask: 0, hmask: (words - 1) as u32, level: 0, omask: 0,
                            counted: 0, r_at: r.at, r_rows_at: r.rows_at(), h_at: bits.at as u64, h0_at: 0 };
        self.writes_bits(&bits);
        let hb = bound(bits.home)?;
        let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
        job.desc.s = job.reach(&r.buffer.buffer, 0, false)?;
        job.desc.vc = job.reach(&hb.buffer, 0, true)?;
        for d in [&mut job.desc.l, &mut job.desc.a, &mut job.desc.totals, &mut job.desc.h, &mut job.desc.o, &mut job.desc.counters, &mut job.desc.v, &mut job.desc.g] {
            *d = job.desc.s;
        }
        // Its key's `HeadKeyP` past its `LatP`, for its rows' indexes.
        let mut bytes = lat_bytes(&p).to_vec();
        bytes.extend(key.words().iter().flat_map(|x| x.to_ne_bytes()));
        job.p = Some(bytes);
        (job.count, job.clear, job.lattice) = (0, 0, [words, n]);
        job.order(&[job.desc.s], &[job.desc.vc]);
        job.own.push(hb);
        self.queue(job)
    }

    pub(in crate::code_rule_dsl) fn lattice_grow(&mut self, r: &DevRel, nkeys: usize, map: LatMap<'_>, old: Option<LatMap<'_>>) -> Result<(), Error> {
        assert!(map.places.is_power_of_two() && old.is_none_or(|o| o.places.is_power_of_two() && o.places <= map.places));
        let (omask, h0_at) = old.map_or((0, 0), |o| ((o.places - 1) as u32, o.at as u64));
        let p = LatParams { top: 0, n: 0, had: 0, nkeys: nkeys as u32, code: 0, after: NONE, pmask: 0, hmask: (map.places - 1) as u32, level: 0, omask,
                            counted: 0, r_at: r.at, r_rows_at: r.rows_at(), h_at: map.at as u64, h0_at };
        self.writes_map(&map);
        let hb = bound(map.home)?;
        let ob = match old {
            Some(o) => bound(o.home)?,
            None => bound(map.home)?,
        };
        let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
        job.desc.s = job.reach(&r.wrap()?, 0, false)?;
        job.desc.vc = job.reach(&hb.buffer, 0, true)?;
        job.desc.g = job.reach(&ob.buffer, 0, false)?;
        for d in [&mut job.desc.l, &mut job.desc.a, &mut job.desc.totals, &mut job.desc.h, &mut job.desc.o, &mut job.desc.counters, &mut job.desc.v] {
            *d = job.desc.g;
        }
        job.p = Some(lat_bytes(&p).to_vec());
        (job.count, job.clear, job.lattice) = (0, 0, [map.places, old.map_or(0, |o| o.places)]);
        job.order(&[job.desc.s, job.desc.g], &[job.desc.vc]);
        job.own.extend([hb, ob]);
        self.queue(job)
    }

    /// Sets slots of `table` in place (`stage`'s binds: program columns of the binding's slots, or parameters), queued
    /// in the batch's level.
    pub(in crate::code_rule_dsl) fn map(&mut self, mut stage: Stage, table: &Table, in_slot: usize, totals: &Words) -> Result<(), Error> {
        stage.cap_in = table.room() as u32;
        stage.cap_out = table.room() as u32;
        stage.in_slot = in_slot as u32;
        stage.nslots = table.slots as u32;
        // A bind of a cell's document reads it through the node view's directory (`cell_doc`).
        self.bind_node_texts(&mut stage)?;
        let mut job = Job::new(JobKind::Map, 0, stage);
        // A placed table mapped in place: read where its producer placed it.
        job.reads_placed(table, &[(0, CAP_IN), (0, CAP_OUT)]);
        job.o_reads = table.placed();
        job.desc.o = table.reach_by(&mut job, true)?;
        job.desc.totals = totals.reach(&mut job, 0, false)?;
        job.count = table.room();
        let o = table.key(job.desc.o);
        job.order(&[o], &[o]);
        self.queue(job)
    }

    /// Queues `job` in the batch's level: launched with every job of its kernel at the level's end (`flush`). A job
    /// that reads or writes what a queued one writes, or writes what one reads, ends the level first: each sees the
    /// writes of the work before it, as if each were launched alone, in order.
    ///
    /// A level launches its copies first, then its indexes, then the rest (`JobKind::phase`): a job of a later phase
    /// than a queued one sees its writes in the same level, and copies into one table's rows apart are one launch.
    ///
    /// A sorted dedup whose key, ranked with those of the level's queued ones, passes 64 bits (`flush`'s wide sort)
    /// ends the level too: each group's keys sort apart, every one's under its rank.
    fn queue(&mut self, job: Job) -> Result<(), Error> {
        if self.capture.is_some() && matches!(job.kind, JobKind::Stage | JobKind::Scan | JobKind::Witness | JobKind::Row | JobKind::Map) {
            self.records += 1 + usize::from(job.write.is_some());
        }
        let ix = &self.queued_ix;
        let wider = job.wide > 0 && job.key_bits.max(ix.wide_bits) + rank_bits(ix.wide + 1) > 64;
        // Its order against a job of its phase or a later one: a write after its write (but two copies' apart spans of
        // one table), or a read of its write, or a write of its read.
        let after = wider || (job.kind.phase()..PHASES).any(|p| {
            let (writes, reads) = (&ix.writes[p as usize], &ix.reads[p as usize]);
            let waw = job.writes.iter().any(|a| writes.get(a).is_some_and(|qs| qs.iter().any(|&q| {
                let q = &self.queued[q as usize];
                let apart = q.kind == JobKind::Copy && job.kind == JobKind::Copy && match (q.off_word, job.off_word, q.span, job.span) {
                    (Some(x), Some(y), _, _) => x != y,
                    (None, None, Some((a, a0, a1)), Some((b, b0, b1))) => a != b || a1 <= b0 || b1 <= a0,
                    _ => false,
                };
                !apart
            })));
            waw || job.reads.iter().any(|a| writes.contains_key(a)) || job.writes.iter().any(|a| reads.contains(a))
        });
        if after {
            self.flush()?;
        }
        // A scan that reads what a job of its level makes in an earlier phase (rows copied, or an index: an index's
        // job names no writes, its room in its relation's block, so any index of the level where it probes one): its
        // candidates found after them (`PK_SCAN_PREP`'s late phase), its counts its relation's rows', zeros past them.
        let mut job = job;
        let probes_index = job.stage.nkeys != 0 && job.stage.v_parent == 0 && job.stage.v_has == 0;
        let ix = &self.queued_ix;
        if job.kind == JobKind::Scan
            && ((ix.indexes > 0 && probes_index)
                || (0..job.kind.phase()).any(|p| job.reads.iter().any(|a| ix.writes[p as usize].contains_key(a)))
                || (JobKind::Index.phase() < job.kind.phase() && job.reads.iter().any(|a| ix.index_reads.contains(a))))
        {
            job.prep_late = true;
            job.m.0 = job.m_late;
        }
        // A block the job reaches through another wrap than the open program does: grown since (an index's room, a
        // head's rows), wrapped anew at another device address (`Block::device_buffer`). One launch reaching a block
        // through two wraps misreads on G15 (`launch`): the work encoded so far commits as a launch of its own, which
        // this job, and the rest, run after on the one queue. A batch that encodes its program again instead
        // (`again_on_rewrap`) is cut by none: its program is one launch of rounds.
        if !self.again_on_rewrap {
            let mut cut = false;
            for (u, _) in &job.uses {
                cut |= self.reached_otherwise(u)?;
            }
            if cut {
                self.cut("a block reached through a grown wrap")?;
            }
        }
        // A job whose blocks would take its program past what a launch binds (decision 0749: 20, `BLOCK_SLOTS`), with
        // the blocks a program's own buffers took (`OWN_BLOCKS`): the work encoded so far launches on its own, and this
        // job, and the rest, after it on the one queue. A batch's stages each reaching a block of its own (the atoms'
        // runs, a relation's chunks) made a program of 25 blocks on the dead-code run, which the launch refused.
        // A program of rounds (`again_on_rewrap`) is one launch, cut by none.
        {
            let reached: Vec<u32> = job.uses.iter().filter(|(b, _)| !b.contents().is_null()).filter_map(|(b, _)| reference(b).ok()).map(|r| rerail_blocks::descriptor::split(r).0).collect();
            let new = {
                let mut n: Vec<u32> = reached.iter().copied().filter(|d| !self.program.blocks.contains(d)).collect();
                n.sort_unstable();
                n.dedup();
                n.len()
            };
            let own = OWN_BLOCKS.load(std::sync::atomic::Ordering::Relaxed);
            if !self.again_on_rewrap && new > 0 && !self.program.blocks.is_empty() && self.program.blocks.len() + new + own >= BLOCK_SLOTS {
                self.cut("a program's blocks past a launch's slots")?;
            }
            self.program.blocks.extend(reached);
        }
        // Held from now, as a launch encoded now would hold them: the level launches at its end, and a caller may drop
        // what the job reads or writes once it is queued (decision 0491 step 2).
        // The open submission may commit before the level does (a program launches in a submission of its own,
        // `launch`), so the batch's fence holds them too, until its program's kit holds them (`Kit::held`).
        let pass = self.open()?;
        for (b, write) in &job.uses {
            pass.hold_for_later(b, *write);
        }
        for (b, _) in &job.uses {
            if !b.contents().is_null() {
                self.queued_held.uses_address(b.contents() as usize);
            }
        }
        self.queued_ix.add(self.queued.len(), &job)?;
        self.queued.push(Box::new(job));
        Ok(())
    }

    /// Ends the level: the jobs queued (`queue`) into the batch's program (`Program`, decision 0603) as its phases, in
    /// the level's order: the copies; the indexes (their keys, the sort's passes, their places); the dedups' clears
    /// and the maps; the dedups' claims; the counts; the scan of the level's counts (each job's from its `base`); the
    /// scatters. Nothing launches here: the program runs as one launch before the next launch made at once, and at
    /// the commit (`run_program`).
    fn flush(&mut self) -> Result<(), Error> {
        if self.spoiled {
            self.queued.clear();
            self.queued_ix = Queued::default();
            return Err(Error::BackendCapacity);
        }
        let flushed = self.flush_level();
        if flushed.is_err() {
            // Its program half made (a scan's words named, not made).
            self.spoil();
        }
        flushed
    }

    /// The batch spoiled: its work not launched yet is dropped and never launched, it launches nothing more, and its
    /// `finish` fails (its strata on the CPU). For an encoding that failed partway: a level half flushed, or a
    /// stratum half encoded into a batch other strata share (a wave's), whose work would launch beside theirs.
    pub(in crate::code_rule_dsl) fn spoil(&mut self) {
        self.spoiled = true;
        self.queued.clear();
        self.queued_ix = Queued::default();
        let top = self.program.top.take();
        self.program = Program { top, ..Program::default() };
        if self.pass.take().is_some() {
            rerail_accel::exec::command_committed();
        }
    }

    /// `flush`'s work: the level's jobs into the program.
    fn flush_level(&mut self) -> Result<(), Error> {
        if self.queued.is_empty() {
            return Ok(());
        }
        let mut jobs = std::mem::take(&mut self.queued);
        self.queued_ix = Queued::default();
        // The level's sorted dedups (t58 increment A): one wide sort of all their keys, each one's under its rank in
        // the level, above the widest key's bits (`HeadKeyP::rank_shift`, `rank`).
        let wide_jobs: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].wide > 0).collect();
        let wide_bits = wide_jobs.iter().map(|&i| jobs[i].key_bits).max().unwrap_or(0);
        let rank_bits = rank_bits(wide_jobs.len());
        // `queue` ends a level before it would.
        assert!(wide_bits + rank_bits <= 64, "a level's wide sort past 64 bits: {wide_bits} and {rank_bits} of rank");
        // None where every one's rows come sorted (`SortKey::presorted`): their keys lie in their order already.
        let wide_passes = if wide_jobs.iter().all(|&i| jobs[i].presorted) { 0 } else { (wide_bits + rank_bits).div_ceil(8).max(1) as usize };
        for (rank, &i) in wide_jobs.iter().enumerate() {
            let shift = if rank_bits == 0 { 64 } else { wide_bits };
            let p = jobs[i].p.as_mut().expect("a sorted dedup's key");
            p[8..12].copy_from_slice(&shift.to_ne_bytes());
            p[12..16].copy_from_slice(&(rank as u32).to_ne_bytes());
            // Its sorted keys in the region's second pair after an odd number of passes (`HeadKeyP::odd`).
            p[HK_ODD.0 as usize..HK_ODD.0 as usize + 4].copy_from_slice(&((wide_passes % 2) as u32).to_ne_bytes());
        }
        // The parameter blocks, each at 16 bytes, in one buffer.
        let mut params: Vec<u8> = Vec::new();
        let mut put = |b: &[u8]| -> u64 {
            let at = params.len() as u64;
            // The jobs' parameter blocks, laid end to end.
            params.extend_from_slice(b);
            params.resize(params.len().next_multiple_of(16), 0);
            at
        };
        let placed: Vec<[Option<u64>; 5]> = jobs
            .iter()
            .map(|j| {
                [
                    Some(put(j.stage.bytes())),
                    j.write.as_ref().map(|w| put(w.bytes())),
                    j.probes.as_ref().map(|p| put(&p.iter().flat_map(|s| s.bytes().iter().copied()).collect::<Vec<u8>>())),
                    j.dedup.as_ref().map(|d| put(&d.iter().flat_map(|w| w.to_ne_bytes()).collect::<Vec<u8>>())),
                    j.p.as_ref().map(|b| put(b)),
                ]
            })
            .collect();
        // Each job's parameter words that hold a reference, typed (the join program's `Ref` fields): its stages'
        // views' directories, view sets and node directories (`Stage::v_dir`, `v_set`, `n_dir`: its stage's, its
        // scatter's and its probes'), and its own record's (`Job::p_refs`). Each names a block the program binds
        // (`Binds::new` checks them), which a block wrapped again leaves as it is (`Kit::grow_rooms`). None is found by
        // its value: a word of other data can equal a reference.
        let mut relocs: Vec<u64> = Vec::new();
        {
            use std::mem::offset_of;
            let stage_refs = [offset_of!(Stage, v_dir), offset_of!(Stage, v_set), offset_of!(Stage, n_dir)];
            for (j, at) in jobs.iter().zip(&placed) {
                let size = j.stage.bytes().len();
                let stages = at[0].into_iter().chain(at[1]).chain(at[2].into_iter().flat_map(|b| (0..j.probes.as_ref().map_or(0, |p| p.len())).map(move |k| b + (k * size) as u64)));
                let words = stages.flat_map(|b| stage_refs.map(|o| b + o as u64)).chain(at[4].into_iter().flat_map(|b| j.p_refs.iter().map(move |&o| b + o as u64)));
                for o in words {
                    let o = o as usize;
                    if u64::from_ne_bytes(params[o..o + 8].try_into().expect("a word")) != 0 {
                        relocs.push(o as u64);
                    }
                }
            }
        }
        let params = self.block(&params)?;
        let pa = reference(&params.buffer)?;
        let prog = &mut self.program;
        prog.uses.push((params.buffer.clone(), false));
        prog.rooms.relocs.extend(relocs.into_iter().map(|o| (params.buffer.clone(), o)));
        // Its live indexes mapped as reached, and their keys at most (their bounds).
        let mut level_live: Vec<(usize, usize)> = Vec::new();
        for (j, at) in jobs.iter_mut().zip(&placed) {
            let pat = at[4].unwrap_or(0);
            for (t, grow) in j.rooms.drain(..) {
                // Check `t`'s cap: after the gate's two words, three words a check, its third.
                prog.rooms.gates.push(GateRoom { params: params.buffer.clone(), at: pat + 16 + 24 * t as u64 + 16, grow });
            }
            if let (Some(h), Some(dat)) = (j.dedup_map.take(), at[3]) {
                prog.rooms.dedups.push((h, params.buffer.clone(), dat));
            }
            match j.lat.take() {
                Some((h, false)) => prog.rooms.folds.push((h, params.buffer.clone(), pat)),
                Some((h, true)) => prog.rooms.tail.as_mut().expect("the tail begun").grows.push((h, params.buffer.clone(), pat)),
                None => {}
            }
            // The tail's round's end: its `RoundP::next`, past its round's word and its ops' count and bound.
            if j.jump {
                prog.rooms.tail.as_mut().expect("the tail begun").jump = Some((params.buffer.clone(), pat + 16));
            }
            if let Some((home, rel, index, rows)) = j.live_ix.take() {
                level_live.push((prog.rooms.live_ix.len(), j.count));
                prog.rooms.live_ix.push(LiveIx { home, rel, index, params: params.buffer.clone(), at: pat, rows: std::cell::Cell::new(rows) });
            }
        }
        // The level's indexes' keys, sorted at once: each index's buckets from its first (`kb`), its rows' keys from
        // its first (`eb`), each key with its place; the sort's two pairs of buffers and its histograms.
        let (buckets, ix_rows) = jobs.iter().filter(|j| j.kind == JobKind::Index).fold((0usize, 0usize), |(b, e), j| (b + j.buckets, e + j.count));
        if u32::try_from(buckets).is_err() || u32::try_from(ix_rows).is_err() {
            return Err(Error::BackendCapacity);
        }
        // Where a live index of the level is mapped as reached, its keys at most are its bound's: the sort's buffers
        // are address space mapped for its indexes' rows as mapped (`SortRoom`), as the device's arena is.
        let fixed = ix_rows - level_live.iter().map(|l| l.1).sum::<usize>();
        let rows_now = fixed + level_live.iter().map(|l| prog.rooms.live_ix[l.0].rows.get() as usize).sum::<usize>();
        let mut sort_room = (!level_live.is_empty()).then(|| SortRoom { reserved: Vec::new(), hist: None, fixed, live: level_live.iter().map(|l| l.0).collect() });
        let sort = if ix_rows > 0 {
            let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
            let tiles = ix_rows.div_ceil(SORT_TILE).max(1);
            let (device_only, kept) = (&mut prog.device_only, &mut prog.sort_rooms);
            let mut role = 0usize;
            let mut one = |bytes: usize, now: usize, hist: bool| -> Result<Held, Error> {
                let k = role;
                role += 1;
                // A bound under a slab's least size is leased whole, a chunk of a region bound with its region
                // (decision 0749): its own reservation would be a block of its own that every launch binds (a level's
                // five, at 9 KB to 34 KB each, took 19 of a program's 26 blocks), and mapping it as reached saves
                // nothing there.
                let Some(room) = sort_room.as_mut().filter(|_| bytes >= rerail_accel::gpu::shared::SLAB_MIN) else { return Held::new(bytes).map_err(|_| Error::BackendCapacity) };
                // An earlier level's room of this role, where it holds this one's bound: mapped for this level's rows.
                if let Some((have, r)) = &kept[k] && *have >= bytes && r.map(now.min(bytes)).map_err(|_| Error::BackendCapacity)? {
                    let r = r.clone();
                    if hist {
                        room.hist = Some(r.clone());
                    } else {
                        room.reserved.push(r.clone());
                    }
                    return Ok(Held::kept(r.buffer(), Box::new(r)));
                }
                let mut r = reserve(device, bytes, now.min(bytes), false)?;
                // One that cannot grow at its address (`Reserved::grows_in_place`: macOS 15's Metal, without sparse
                // buffers, wraps it again elsewhere): its bytes whole, as before rooms were mapped as reached, so the
                // rooms' growth maps nothing of it (`Kit::grow_rooms`), and the sort's addresses stay.
                if !r.grows_in_place() {
                    r = reserve(device, bytes, bytes, false)?;
                }
                device_only.extend(DeviceOnly::of(&r)?);
                let r = std::sync::Arc::new(r);
                kept[k] = Some((bytes, r.clone()));
                if hist {
                    room.hist = Some(r.clone());
                } else {
                    room.reserved.push(r.clone());
                }
                Ok(Held::kept(r.buffer(), Box::new(r)))
            };
            let (a, b) = ([one(4 * ix_rows, 4 * rows_now, false)?, one(4 * ix_rows, 4 * rows_now, false)?], [one(4 * ix_rows, 4 * rows_now, false)?, one(4 * ix_rows, 4 * rows_now, false)?]);
            let hist = one(4 * (256 * tiles + 1), sort_hist_bytes(rows_now), true)?;
            Some((a, b, hist, tiles))
        } else {
            None
        };
        // Every index's buckets in one span; whole bytes, as the sort's passes are a byte each.
        let bits = (usize::BITS - buckets.saturating_sub(1).leading_zeros()).max(8).div_ceil(8) * 8;
        let passes = bits / 8;
        // Where the sorted keys and places end: in the first pair after an even number of passes.
        let sorted = sort.as_ref().map(|(a, b, ..)| if passes % 2 == 0 { a } else { b });
        // The wide sort's (t58 increment A): its sorted dedups' keys end to end, 64 bits each (a key its row), in a
        // region of the arena its level's size script claims from the rows counted (`WideAt`); as many passes as its
        // keys' and ranks' bits take, a byte each. Its rows as guessed: its items and its arena's bytes.
        let wide_rows: usize = wide_jobs.iter().map(|&i| jobs[i].wide).sum();
        let wide = (!wide_jobs.is_empty()).then(|| wide_rows.div_ceil(SORT_TILE).max(1));
        let (mut kb, mut eb, mut total) = (0usize, 0usize, 0usize);
        let first_job = prog.descs.len();
        for (j, at) in jobs.iter().zip(&placed) {
            let mut d = j.desc;
            let s = pa + at[0].expect("a job's stage");
            d.stage = s;
            d.ws = at[1].map_or(s, |w| pa + w);
            d.bs = at[2].map_or(s, |b| pa + b);
            d.dd = at[3].map_or(s, |b| pa + b);
            d.p = at[4].map_or(s, |b| pa + b);
            // Its counts' first word: the level's size script's (below).
            d.at.base = 0;
            d.at.n = j.n as u32;
            total += j.n;
            if let (JobKind::Index, Some((a, _, _, _)), Some(f)) = (j.kind, &sort, sorted) {
                (d.at.kb, d.at.eb) = (kb as u32, eb as u32);
                let held_ref = |h: &Held| reference_in(&h.buffer, &prog.device_only);
                (d.h, d.s) = (held_ref(&a[0])?, held_ref(&a[1])?);
                (d.v, d.vc) = (held_ref(&f[0])?, held_ref(&f[1])?);
                kb += j.buckets;
                eb += j.count;
            }
            prog.descs.push(d);
            let word = |slot: u32| d.totals + 4 * u64::from(slot);
            let mut words = vec![word(j.stage.out_slot)];
            words.extend(j.write.as_ref().map(|w| word(w.out_slot)));
            words.extend(j.dedup.map(|d| word(d[2])));
            prog.scatter_words.push(words);
        }
        if u32::try_from(total + 1).is_err() {
            return Err(Error::BackendCapacity);
        }
        prog.levels += 1;
        let groups = |threads: usize| threads.div_ceil(rerail_accel_gpu::gpu::join::group() as usize).max(1);
        // A row stage's SIMD groups, a worker's group of them an item.
        let rows_a_group = rerail_accel_gpu::gpu::join::group() as usize / simd_group();
        // A dedup's clear: its input's rows' count and 4, as its places are its rows' (`dedup_mask`: twice its rows, a
        // power of two, 16 at least), 4 a thread. A fold's, its clear's and its merge's count its mask's word and one.
        let clears: Vec<Option<(u64, u32)>> = jobs.iter().zip(&placed).map(|(j, at)| match (j.kind, j.dedup) {
            (JobKind::Dedup, Some(d)) => Some((j.desc.totals + 4 * u64::from(d[1]), 4)),
            _ => j.h_place.map(|h| match h.places {
                Some(w) => (pa + at[h.block].expect("its places' block") + w.0, 0),
                None => (pa + at[h.block].expect("its places' block") + h.mask.0, 1),
            }),
        }).collect();
        // A tail's growth of a lattice head's map: its items as its params' `n` needs (the places of the map a park grew
        // it to, 0 where it did not grow), not every place its map could have. A park growing one head's map ran
        // every head's two phases at its most places, each thread finding nothing to do (`omask` all ones).
        let tails: Vec<Option<(u64, u32)>> = jobs.iter().zip(&placed).map(|(j, at)| j.lat_tail.then(|| (pa + at[4].unwrap_or(0) + std::mem::offset_of!(LatParams, n) as u64, 0))).collect();
        let job_phase = |prog: &mut Program, kinds: &[(JobKind, u32, fn(&Job) -> usize)]| {
            let mut items = Vec::new();
            let mut segs = Vec::new();
            for (i, j) in jobs.iter().enumerate() {
                for &(k, what, threads) in kinds {
                    // A fold's map left as it is has no pass to empty or grow it.
                    // A sorted dedup has no places to clear or claim, and an unsorted one no keys (t58 increment A).
                    if j.kind == k && !((matches!(k, JobKind::Lattice | JobKind::Dedup) || what == PK_SCAN_PREP) && threads(j) == 0) {
                        let n = if what == PK_ROW_TEXT { threads(j).div_ceil(rows_a_group).max(1) } else { groups(threads(j)) };
                        // Its items as many as its rows' count needs, where its kernel's threads past them do nothing;
                        // else all of them (`per` 0).
                        let word = j.rows_word().filter(|_| ROWS_ITEMS.contains(&what)).or_else(|| clears[i].filter(|_| matches!(what, PK_DEDUP_CLEAR | PK_LAT_CLEAR | PK_LAT_MERGE))).or_else(|| tails[i].filter(|_| matches!(what, PK_LAT_HCLEAR | PK_LAT_REHASH)));
                        let (count, per, plus) = match word {
                            Some((count, plus)) => (count, rerail_accel_gpu::gpu::join::group() as u32, plus),
                            None => (0, 0, 0),
                        };
                        // A segment of a count runs its first item as each group its count needs (`phase_group`): its
                        // one item. Its groups at most were each an item before, written out: the tail's growths alone
                        // 3.3 M a program of the points-to component, its item lists grown and copied as they were.
                        let listed = if per == 0 { n } else { 1 };
                        segs.push(SegAt { first: items.len() as u32, items: listed as u32, count, per, plus });
                        items.extend((0..listed).map(|g| (what, (first_job + i) as u32, g as u32)));
                    }
                }
            }
            // A phase whose jobs all take every item pushes them as a phase without segments does.
            if segs.iter().all(|g| g.per == 0) {
                segs.clear();
            }
            prog.phase_of(items, segs);
        };
        job_phase(prog, &[(JobKind::Gate, PK_GATE, |j| j.count), (JobKind::Sum, PK_SUM, |j| j.count), (JobKind::Round, PK_ROUND, |j| j.count)]);
        // The level's sizes (decision 0603 step 5): its placed tables read where their producers placed them, its
        // counts' words claimed in the program's arena, each job's first word in its descriptor, the scan's levels there.
        // The sort's histograms' scan, its levels made before the level's size script, which sizes them, and the sort.
        let sort_first = prog.sorts.len();
        let hist_scan = match &sort {
            Some((_, _, hist, tiles)) => Some(prog.scan_levels_sized(ScanData::At(reference_in(&hist.buffer, &prog.device_only)?), 256 * tiles)),
            None => None,
        };
        let sizes = hist_scan.map(|h| SortSizes { first: sort_first, passes: passes as usize, hist: h, tiles: sort.as_ref().map_or(1, |s| s.3) });
        // The wide sort's passes after the index sort's.
        let wide_first = sort_first + if sort.is_some() { passes as usize } else { 0 };
        let wide_sizes = wide.map(|tiles| SortSizes { first: wide_first, passes: wide_passes, hist: prog.scan_levels_sized(ScanData::Script, 256 * tiles), tiles });
        // Its scans' candidates, which its size script reads (`Job::rows_word`).
        job_phase(prog, &[(JobKind::Scan, PK_SCAN_PREP, |j| usize::from(!j.prep_late))]);
        let sized = level_sizes(prog, &jobs, first_job, total, pa, &placed, sizes, wide_sizes)?;
        job_phase(prog, &[(JobKind::Copy, PK_COPY, |j| j.count)]);
        if let (Some((a, b, hist, tiles)), Some(f)) = (&sort, sorted) {
            job_phase(prog, &[(JobKind::Index, PK_IX_KEY, |j| j.count)]);
            let (mut from, mut to) = (a, b);
            let held_ref = |h: &Held, prog: &Program| reference_in(&h.buffer, &prog.device_only);
            let ha = held_ref(hist, prog)?;
            for pass in 0..passes {
                debug_assert_eq!(prog.sorts.len(), sort_first + pass as usize, "the sort's passes where its size script set them");
                let x = prog.sorts.len() as u32;
                let (keys, values, out_keys, out_values) = (held_ref(&from[0], prog)?, held_ref(&from[1], prog)?, held_ref(&to[0], prog)?, held_ref(&to[1], prog)?);
                prog.sorts.push(SortPass {
                    keys,
                    values,
                    hist: ha,
                    out_keys,
                    out_values,
                    w: SortWords { n: ix_rows as u32, shift: 8 * pass, tiles: *tiles as u32, wide: 0 },
                    pad2: 0,
                });
                // Its tiles as many as its keys as claimed need (its level's size script's).
                let tile_items = |prog: &mut Program, kind: u32| {
                    prog.phase_of((0..*tiles).map(|g| (kind, x, g as u32)).collect(), vec![SegAt { count: 0, first: 0, items: *tiles as u32, per: 1, plus: 0 }]);
                    prog.seg_late.push((prog.segs.len() - 1, Late::Sort(x as usize, word_at!(SortPass, w.tiles))));
                };
                tile_items(prog, PK_RADIX_HIST);
                prog.scan_sized_phases(hist_scan.expect("the sort's histograms' scan"), 256 * tiles);
                tile_items(prog, PK_RADIX_SCATTER);
                std::mem::swap(&mut from, &mut to);
            }
            debug_assert!(std::ptr::eq(from, f), "the sort ends where `sorted` says");
            prog.rooms.sorts.extend(sort_room.take());
            // Its buckets' offsets, a thread a bucket (decision 0647).
            job_phase(prog, &[(JobKind::Index, PK_IX_OFFS, |j| j.buckets + 1)]);
            // Its marks (decision 0671), of its buckets placed: each row's tag where its key's pass left it, in its
            // rows' room, so no tag reads a row again; then its rows placed there, beside the dedups' and maps' first
            // work (none of which reads an index).
            job_phase(prog, &[(JobKind::Index, PK_IX_MARK, |j| j.count)]);
        }
        job_phase(prog, &[
            (JobKind::Index, PK_IX_PLACE, |j| j.count),
            (JobKind::Dedup, PK_DEDUP_CLEAR, |j| j.clear),
            (JobKind::Dedup, PK_DEDUP_KEY, |j| j.wide),
            (JobKind::Map, PK_MAP, |j| j.count),
        ]);
        job_phase(prog, &[(JobKind::Dedup, PK_DEDUP_CLAIM, |j| j.claim)]);
        // The wide sort's passes (t58 increment A), as the index sort's: each pass's tiles' histograms, their scan,
        // its tiles' keys and places at their places.
        // Its region and its keys are its size script's (`SortWords::wide`, `n`): its pointers none.
        if let (Some(tiles), Some(ws)) = (wide, wide_sizes) {
            for pass in 0..wide_passes {
                debug_assert_eq!(prog.sorts.len(), wide_first + pass, "the wide sort's passes where its size script set them");
                let x = prog.sorts.len() as u32;
                prog.sorts.push(SortPass { keys: 0, values: 0, hist: 0, out_keys: 0, out_values: 0, w: SortWords { n: 0, shift: 8 * pass as u32, tiles: tiles as u32, wide: 0 }, pad2: 0 });
                for kind in [PK_RADIX_HIST, PK_RADIX_SCATTER] {
                    if kind == PK_RADIX_SCATTER {
                        prog.scan_sized_phases(ws.hist, 256 * tiles);
                    }
                    prog.phase_of((0..tiles).map(|g| (kind, x, g as u32)).collect(), vec![SegAt { count: 0, first: 0, items: tiles as u32, per: 1, plus: 0 }]);
                    prog.seg_late.push((prog.segs.len() - 1, Late::Sort(x as usize, word_at!(SortPass, w.tiles))));
                }
            }
            prog.arena += units(16 * wide_rows.max(1) + 4 * (256 * tiles + 1));
        }
        job_phase(prog, &[(JobKind::Scan, PK_SCAN_PREP, |j| usize::from(j.prep_late))]);
        job_phase(prog, &[
            (JobKind::Stage, PK_STAGE_COUNT, |j| j.count),
            (JobKind::Scan, PK_SCAN_COUNT, |j| j.count),
            (JobKind::Witness, PK_WITNESS_COUNT, |j| j.count),
            (JobKind::Row, PK_ROW_TEXT, |j| j.count),
            (JobKind::Dedup, PK_DEDUP_MARK, |j| j.count),
        ]);
        if total > 0 {
            let level = prog.scan_sized(total);
            for o in &mut prog.script[sized.expect("a level of counts has its sizes")..] {
                if let Late::Pending(k, off) = o.w {
                    o.w = Late::Scan(level + k, off);
                }
            }
            // Its placed tables, from the rows the scan counted (decision 0603 step 5).
            made_sizes(prog, &jobs, first_job, pa, &placed)?;
            job_phase(prog, &[
                (JobKind::Stage, PK_STAGE_SCATTER, |j| j.scatter),
                (JobKind::Witness, PK_STAGE_SCATTER, |j| j.scatter),
                (JobKind::Scan, PK_SCAN_SCATTER, |j| j.scatter),
                (JobKind::Row, PK_ROW_SCATTER, |j| j.scatter),
                (JobKind::Dedup, PK_DEDUP_SCATTER, |j| j.scatter),
            ]);
        }
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_HCLEAR, |j| j.lattice[0])]);
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_REHASH, |j| j.lattice[1])]);
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_CLEAR, |j| j.clear)]);
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_CLAIM, |j| j.count)]);
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_BEST, |j| j.count)]);
        job_phase(prog, &[(JobKind::Lattice, PK_LAT_MERGE, |j| j.clear)]);
        job_phase(prog, &[(JobKind::Lattice, PK_SET_PLACE, |j| j.set_place)]);
        // The view format its worker is compiled for: the jobs' one, else several (0).
        for j in &jobs {
            if matches!(j.kind, JobKind::Stage | JobKind::Scan | JobKind::Witness | JobKind::Copy | JobKind::Index) {
                prog.format = Some(match prog.format {
                    None => j.format,
                    Some(f) if f == j.format => f,
                    Some(_) => 0,
                });
            }
        }
        // The views' directories its stages read (their own, their node views', their probes'): their homes' blocks are
        // bound with the program's (`Binds::new`).
        for j in &jobs {
            let probes = j.probes.iter().flat_map(|p| p.iter().flat_map(|s| [s.v_dir, s.n_dir]));
            prog.dirs.extend([j.stage.v_dir, j.stage.n_dir].into_iter().chain(probes).filter(|&a| a != 0));
        }
        // What the jobs reach by address: resident at the launch; their own buffers, and the sort's, held to it.
        for mut j in jobs {
            prog.uses.append(&mut j.uses);
            prog.hold.append(&mut j.own);
            prog.hold_words.append(&mut j.own_words);
        }
        if let Some(p) = &self.pass {
            prog.resident.extend(p.residents().into_iter().map(|(b, _)| b));
        }
        prog.hold.push(params);
        if let Some((a, b, hist, _)) = sort {
            prog.hold.extend(a.into_iter().chain(b).chain([hist]));
        }
        Ok(())
    }

    /// Launches the batch's program (`Program`, decisions 0603, 0674): every level flushed since its last launch, its
    /// phases a chain of dispatches, each sized by the one before (`launch`). Its control words are read when the
    /// batch is done (`finish`): a chain that ended with phases left launches its next, a park its phase's rest.
    fn run_program(&mut self) -> Result<(), Error> {
        if self.spoiled {
            return Ok(());
        }
        self.flush()?;
        if self.program.phases.is_empty() {
            return Ok(());
        }
        self.done.programs += 1;
        let mut prog = std::mem::take(&mut self.program);
        let continues = prog.continues;
        // The next program's round ends are its own.
        self.ends = None;
        // The next program's claims go on past this one's, in the same arena: a table one places, a later one reads.
        self.program.top = prog.top.clone();
        // The arena, the batch's programs' one: each level's counts and placed tables at the offsets its size scripts
        // claim (decision 0603 step 5); twice what its first program's tables' rows were guessed to take, and what the
        // batch's programs' claims wanted when they passed one before.
        let sizes = ProgramSizes::now();
        let budget = sizes.budget;
        let counts = match &self.pool {
            Some(a) => a.clone(),
            None => {
                let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
                // Its first pages: its claims' guess, and the floor (a round's reach, `arena_floor`) where mapping
                // commits no memory (the CPU backend's pages are committed as touched) or the arena cannot grow. On
                // Metal a mapped page is real memory, so a reserved arena maps its guess and its claims map the rest
                // as they reach it (a park, then a remap). A test's first arena is its own, so its claims map pages as
                // a larger one's would.
                let floor = if self.reserve_arena && rerail_device::device::map_commits(device) { 0 } else { self.floor };
                // The guess at most the arena's whole: it is its first pages, and its claims map the rest as they reach
                // it; a guess past it (a recursive component of many heads, each its bound's rows) refused the program
                // before a claim was made. A floor or a size asked past it is a claim's, refused.
                let room = sizes.arena.unwrap_or((2 * prog.arena).min(ARENA_MAX).max(floor)).max(16).next_multiple_of(16);
                if room > ARENA_MAX {
                    return Err(Error::BackendCapacity);
                }
                let held = if self.reserve_arena {
                    // A first arena a test sizes is its own (not an idle one, mapped further): its claims park as a
                    // larger one's would.
                    let mut r = reserve_as(device, ARENA_MAX, room, self.host_reads, sizes.arena.is_none())?;
                    // A reservation that cannot grow (`Reserved::grows`: a backend with no reservation) is an allocation
                    // of its first pages: those are the floor too, so a program past them runs again in one as large as
                    // its claims wanted. Before, the floor was dropped wherever mapping commits memory: on the M3
                    // (macOS 15, whose Metal had no reservation that grew) a stopped program ran again in an arena as
                    // small, 64 times.
                    if !r.grows() && self.floor > room {
                        let room = self.floor.max(16).next_multiple_of(16);
                        if room > ARENA_MAX {
                            return Err(Error::BackendCapacity);
                        }
                        r = reserve(device, ARENA_MAX, room, self.host_reads)?;
                    }
                    let r = std::sync::Arc::new(r);
                    self.reserved = Some(r.clone());
                    Held::kept(r.buffer(), Box::new(r))
                } else {
                    Held::new(room)?
                };
                self.pool.insert(std::rc::Rc::new(held)).clone()
            }
        };
        // The arena's reference (decision 0740): its block's, or its reservation's where the host cannot read it.
        // Where its buffer changes (a wrapped arena mapped further: `Reserved::map`), its block is bound again
        // (`Kit::rebase`), and no record changes.
        let ca = match &self.reserved {
            Some(r) if counts.buffer.contents().is_null() => reserved_reference(r)?,
            _ => reference(&counts.buffer)?,
        };
        for p in prog.made.drain(..) {
            *p.arena.borrow_mut() = Some(counts.clone());
            self.made.push(p);
        }
        let scans: Vec<ScanLevel> = prog
            .scans
            .iter()
            .map(|l| {
                let at = |d: ScanData| match d {
                    ScanData::Script => ca,
                    ScanData::At(a) => a,
                };
                let data = at(l.data);
                ScanLevel { data, sums: l.sums.map_or(data, at), w: ScanWords { n: l.n, offsets: u32::from(l.sums.is_some() && l.offsets) | if l.sized { 2 } else { 0 }, at: 0, sums_at: 0, summed: l.n.div_ceil(SCAN_TILE as u32), pad: 0 } }
            })
            .collect();
        // Each in a buffer of its own (an empty one of a few bytes: a buffer is never empty).
        let bytes = |v: &[u8]| -> Result<Held, Error> { Held::of_bytes(if v.is_empty() { &[0u8; 16] } else { v }).map_err(|_| Error::BackendCapacity) };
        let descs = bytes(as_bytes(&prog.descs))?;
        // Its descriptors' count, for their references below (decision 0737): the list itself goes back to the batch.
        let ndescs = prog.descs.len();
        let items = bytes(as_bytes(&prog.items))?;
        let scan_levels = bytes(as_bytes(&scans))?;
        let sorts = bytes(as_bytes(&prog.sorts))?;
        // The places the size scripts name, now that the buffers they name are made.
        let (da, sa, xa) = (reference(&descs.buffer)?, reference(&scan_levels.buffer)?, reference(&sorts.buffer)?);
        let late = |l: Late| l.at(da, sa, xa, ca);
        let mut seg_counts = prog.segs.clone();
        for &(i, l) in &prog.seg_late {
            seg_counts[i].count = late(l);
        }
        let segs = bytes(as_bytes(&seg_counts))?;
        // Its phases' table, then each phase's word saying it is quiet (`quiet_phases`).
        let quiet = quiet_phases(&prog.phases, &prog.items, &seg_counts, &prog.scatter_words);
        let phases = bytes(&[as_bytes(&prog.phases), as_bytes(&quiet)].concat())?;
        // A size op's `c` a value: the arena's own offsets (a claim's place less the arena's, `claim`), its
        // constants.
        let value = |l: Late| match l {
            Late::Arena(o) => o,
            l => l.at(da, sa, xa, 0),
        };
        let script: Vec<SizeOp> =
            prog.script.iter().map(|o| SizeOp { w: late(o.w), c: value(o.c), op: o.op, k: o.k, x: o.x, y: o.y }).collect();
        let script = bytes(as_bytes(&script))?;
        let top = prog.top.take();
        let format = prog.format.unwrap_or_else(run_view_format);
        self.done.levels += prog.levels;
        // Its chain's dispatches past its start (decision 0674): its phases, each a dispatch, once; four times them for
        // a program of rounds (its rounds go on across its launches); at least `PROGRAM_BUDGET`, at most
        // `PROGRAM_DISPATCHES` (a launch's GPU time bounded, decision 0603 point 5); a test's budget where it sets one.
        let rounds = prog.items.iter().any(|i| i[0] >> 24 == PK_ROUND);
        // Its jobs' descriptors and items are in the kit's buffers now: the next program grows into their room, not
        // its own anew (a wave's program's items reached tens of megabytes, grown by reallocations that moved them).
        assert!(self.program.items.is_empty() && self.program.descs.is_empty(), "a program encoded while its batch's last launches");
        prog.items.clear();
        std::mem::swap(&mut prog.items, &mut self.program.items);
        prog.descs.clear();
        std::mem::swap(&mut prog.descs, &mut self.program.descs);
        let nphases = prog.phases.len() as u32;
        // Where plain data is not shared within a dispatch, each phase takes two (its finisher a dispatch later,
        // `UKL_CHAIN_LATER`): twice the dispatches, so a launch runs the same phases (`phase_dispatches`).
        let per = phase_dispatches();
        let dispatches = budget.unwrap_or_else(|| (per * if rounds { 4 * nphases } else { nphases }).clamp(PROGRAM_BUDGET, per * PROGRAM_DISPATCHES)).max(1);
        // The phases its walk takes: those before its tail (`Batch::lattice_tail`), which a park's release alone reaches.
        let end = prog.rooms.tail.as_ref().map_or(nphases, |t| t.first);
        // What the open submission's levels made resident (a view's tapes, the atoms' blocks, the rolling cache: each
        // reached by address), which every chain's own submission makes resident again.
        let resident = self.pass.as_ref().map(|p| p.residents()).unwrap_or_default();
        // What it reaches, held for its life (decision 0491 step 2): from its jobs' queueing (`queue`), and whatever it
        // reaches beside them, as long as it may launch (a rerun, `finish`, binds them again after its first submission
        // completed; a caller may have dropped them once they were queued).
        // The blocks it binds (decision 0749), which every reference its records hold names: what it reaches, its own
        // buffers, the open submission's residents, the arena, its top and holds, the text arena and its table.
        let text_bufs: Vec<Buffer> = self.arena.as_ref().map(|a| a.buffer()).into_iter().chain(self.arena.as_ref().and_then(|a| a.canon_buffer())).collect();
        let desc_words: Vec<usize> = (0..std::mem::offset_of!(JobDesc, at) / 8).map(|w| 8 * w).chain((std::mem::offset_of!(JobDesc, rf)..std::mem::size_of::<JobDesc>()).step_by(8)).collect();
        let sort_words = {
            use std::mem::offset_of as of;
            [of!(SortPass, keys), of!(SortPass, values), of!(SortPass, hist), of!(SortPass, out_keys), of!(SortPass, out_values)]
        };
        // Its buffers the host cannot read: its sorts' rooms, and its arena where it is a reservation for the device
        // alone.
        let mut device_only = std::mem::take(&mut prog.device_only);
        if counts.buffer.contents().is_null()
            && let Some(r) = &self.reserved
        {
            device_only.extend(DeviceOnly::of(r)?);
        }
        let mut named: Vec<u64> = Vec::new();
        Binds::words_of(&descs.buffer, ndescs, std::mem::size_of::<JobDesc>(), &desc_words, &mut named);
        Binds::words_of(&segs.buffer, seg_counts.len(), std::mem::size_of::<SegAt>(), &[std::mem::offset_of!(SegAt, count)], &mut named);
        Binds::words_of(&scan_levels.buffer, scans.len(), std::mem::size_of::<ScanLevel>(), &[std::mem::offset_of!(ScanLevel, data), std::mem::offset_of!(ScanLevel, sums)], &mut named);
        Binds::words_of(&sorts.buffer, prog.sorts.len(), std::mem::size_of::<SortPass>(), &sort_words, &mut named);
        Binds::words_of(&script.buffer, prog.script.len(), std::mem::size_of::<SizeOp>(), &[std::mem::offset_of!(SizeOp, w)], &mut named);
        for (b, o) in &prog.rooms.relocs {
            // SAFETY: a parameters word that holds a reference its job reached (`Rooms::relocs`).
            named.push(unsafe { b.contents().cast::<u8>().add(*o as usize).cast::<u64>().read_unaligned() });
        }
        let binds = Binds::new(
            prog.uses.iter().map(|(b, _)| b)
                .chain(resident.iter().map(|(b, _)| b))
                .chain(prog.resident.iter())
                .chain([&descs, &items, &phases, &segs, &scan_levels, &sorts, &script, &*counts].into_iter().map(|h| &h.buffer))
                .chain(top.iter().map(|t| t.buffer()))
                .chain(prog.hold.iter().map(|h| &h.buffer))
                .chain(prog.rooms.folds.iter().chain(&prog.rooms.dedups).map(|(_, b, _)| b))
                .chain(prog.rooms.relocs.iter().map(|(b, _)| b))
                .chain(text_bufs.iter()),
            &named,
            &std::mem::take(&mut prog.dirs),
            &device_only,
        )?;
        // The blocks its own buffers took past its jobs' (`OWN_BLOCKS`), the most of any program's so far.
        let own = binds.slots.iter().map(|s| s.d).filter(|d| !prog.blocks.contains(d)).collect::<rustc_hash::FxHashSet<u32>>().len();
        OWN_BLOCKS.fetch_max(own, std::sync::atomic::Ordering::Relaxed);
        let held = std::mem::replace(&mut self.queued_held, rerail_blocks::ledger::Fence::new());
        for (b, _) in &prog.uses {
            if !b.contents().is_null() {
                held.uses_address(b.contents() as usize);
            }
        }
        let kit = Kit { binds, held, resident, descs, items, phases, segs, scans: scan_levels, sorts, script, top, counts, reserved: self.reserve_arena.then(|| self.reserved.clone()).flatten(), phase_items: prog.phases, dispatches, start: if budget.is_some() { dispatches } else { PROGRAM_BUDGET.min(dispatches) }, format, uses: prog.uses, hold: prog.hold, hold_words: prog.hold_words, rooms: std::mem::take(&mut prog.rooms), maps_grown: false, writes: std::mem::take(&mut prog.writes), rel_writes: std::mem::take(&mut prog.rel_writes),
                        text: self.arena.as_ref().map(|a| a.buffer()), table: self.arena.as_ref().and_then(|a| a.canon_buffer()),
                        end, labels: std::mem::take(&mut prog.labels) };
        // What its jobs reach, held while the program lives (`Ran::holds`).
        let holds = rerail_blocks::ledger::Fence::new();
        for b in kit.uses.iter().map(|(b, _)| b).chain(kit.resident.iter().map(|(b, _)| b)) {
            holds.uses_address(b.contents() as usize);
        }
        let ctl = Words::zeroed(10 + 2 * kit.phase_items.len() + 4 * (kit.dispatches as usize + 2))?;
        let last = kit.end as usize - 1;
        let r = Ran { ctl: std::sync::Arc::new(ctl), last, phases: kit.phase_items.len(), items: kit.phase_items[last][1], chain: 0, kit, holds, capture: None };
        // One that goes on from a program that may still launch again (a park, a chain's budget spent: `finish`) is held until
        // every program before it is whole: launched now, it would read that one's tables and counts before its later
        // phases wrote them, and nothing would run it again (decision 0679: a waved stratum's heads, cut from its
        // joins at a block wrapped again, were placed from a count of none, and the host took rows never written).
        if continues && !(self.programs.is_empty() && self.held.is_empty()) {
            // Its builders are its own: marked now, as its launch would mark them, so no other program's launch takes
            // them; and told to no other batch until it launches (`Building::held`), as no submission committed before
            // then holds their work.
            for b in self.building.iter_mut().filter(|b| b.encoded && b.whole.is_none()) {
                b.whole = Some(r.built());
                b.held = true;
            }
            self.held.push(r);
            return Ok(());
        }
        self.launch(r)
    }

    /// One launch of `join_run` over `r`'s program (decisions 0603, 0674): its own submission, one launch in the ledger,
    /// a chain of its start and `kit.dispatches` dispatches, its first, or one again where the last left it
    /// (`programs_done`). Its arena's room, the pages mapped, in its top's second word.
    fn launch(&mut self, mut r: Ran) -> Result<(), Error> {
        let kit = &mut r.kit;
        // One wrap of each block a launch reaches (decision 0353: a block lies in one place, and the device reads it
        // there through one buffer). A block wrapped for the device is wrapped again, longer, when it grows past its
        // wrap (`Block::device_buffer`): a program whose encoding grew a block it had bound reaches its memory through
        // two buffers. On the M3 Max's GPU (G15) two such wraps are not coherent within a launch:
        // a round's rows and its relation's length written through one were not seen through the other until the
        // launch ended, and a fixpoint appended its last round's rows again each round after. Not run.
        // Read alone through both, it is read as it was before the launch: only a block written through one is refused.
        let mut wraps: std::collections::HashMap<usize, (Buffer, bool, bool)> = std::collections::HashMap::new();
        for (b, write) in &kit.uses {
            let w = wraps.entry(b.contents() as usize).or_insert_with(|| (b.clone(), false, false));
            w.1 |= !one_wrap(&w.0, b);
            w.2 |= *write;
        }
        if wraps.values().any(|&(_, two, written)| two && written) {
            self.done.rewrapped = true;
            return Ok(());
        }
        let nphases = kit.phase_items.len();
        // A wrapped arena mapped further since its last launch: a new buffer over the same pages, at another address
        // (Metal) or at the same one, longer (CUDA's host memory at the host's address). Its block bound again; no
        // record changes (decision 0749).
        if let Some(a) = &kit.reserved {
            let now = a.buffer();
            if !same(&now, &kit.counts.buffer) {
                let at = reserved_reference(a)?;
                let held = std::rc::Rc::new(Held::kept(now, Box::new(a.clone())));
                self.pool = Some(held.clone());
                kit.rebase(at, held)?;
            }
        }
        // A text arena mapped further since (`Arena::grow`): its new wrap bound in its block's slot.
        if let Some(a) = &self.arena {
            let b = a.buffer();
            if kit.text.as_ref().is_some_and(|t| !same(t, &b)) {
                kit.binds.rewrap(reference(&b)?, &b)?;
                kit.text = Some(b);
            }
            // Its canonical table grown since (decision 0659), likewise.
            if let Some(t) = a.canon_buffer()
                && kit.table.as_ref().is_some_and(|o| !same(o, &t))
            {
                kit.binds.rewrap(reference(&t)?, &t)?;
                kit.table = Some(t);
            }
        }
        let pipe = program_pipe(kit.format)?;
        if let Some(t) = &kit.top {
            let room = kit.reserved.as_ref().map_or(kit.counts.buffer.length() as usize, |a| a.mapped());
            t.set(1, u32::try_from(room / 16).map_err(|_| Error::BackendCapacity)?);
        }
        // The chain: its start one group (its counts the host's), its dispatches' counts emptied, its dispatch 0 again.
        r.chain = match r.chain {
            _ if !pipe.redispatches() => kit.dispatches,
            0 => kit.start,
            c => c,
        };
        let dispatches = u64::from(r.chain);
        let slot = 10 + 2 * nphases;
        for w in 0..4 * (kit.dispatches as usize + 2) {
            r.ctl.set(slot + w, 0);
        }
        for w in 0..3 {
            r.ctl.set(slot + w, 1);
        }
        r.ctl.set(1, 0);
        self.done.launch_items = if self.done.launch_items == 0 { dispatches } else { self.done.launch_items.min(dispatches) };
        // `ProgP`: its phases, its chain's dispatches, its end, its chain's stamp (the capture's too).
        let prog_args = [nphases as u32, r.chain, kit.end, chain_stamp(r.chain)];
        let args: Vec<u8> = prog_args.iter().flat_map(|w| w.to_ne_bytes()).collect();
        let text = self.arena.as_ref().filter(|_| kit.text.is_some()).map(|a| a.buffer());
        let table = self.arena.as_ref().filter(|_| kit.table.is_some()).and_then(|a| a.canon_buffer());
        // Its own submission: what is open committed first, so the chain is one launch alone.
        self.submit_open()?;
        // The builders whose jobs it holds (every one encoded and not launched yet): whether it built their indexes
        // whole is read from its control words once its chains are done (`Built`). Marked once what was open is
        // committed: that submission tells only the builders it holds, not this program's, whose work is the chain's
        // (a batch that took one waited for the submission before the chain, and read its index unbuilt).
        for b in self.building.iter_mut().filter(|b| b.encoded && b.whole.is_none()) {
            b.whole = Some(r.built());
        }
        let kit = &r.kit;
        let offsets: Vec<u64> = (0..=dispatches).map(|d| 4 * (slot as u64 + 4 * d)).collect();
        // The join lab's capture (`join_capture`): what it reads as it is about to run, the work before it done.
        let capture = match &self.capture {
            Some(cfg) if !kit.labels.is_empty() => {
                for s in &self.committed {
                    s.watch().wait();
                }
                let mut uses: Vec<(&Buffer, bool)> = kit.uses.iter().map(|(b, w)| (b, *w)).collect();
                uses.extend(kit.resident.iter().map(|(b, r)| (b, !matches!(r, Reach::Read))));
                uses.extend(kit.rooms.folds.iter().chain(&kit.rooms.dedups).map(|(_, b, _)| (b, true)));
                uses.extend(kit.rooms.relocs.iter().map(|(b, _)| (b, true)));
                let reached = super::join_capture::Reached {
                    blocks: kit.binds.blocks().into_iter().map(|s| (&s.buffer, s.d, s.off)).collect(),
                    binds: [("descs", &kit.descs.buffer, kit.descs.asked()), ("items", &kit.items.buffer, kit.items.asked()), ("phases", &kit.phases.buffer, kit.phases.asked()), ("segs", &kit.segs.buffer, kit.segs.asked()), ("scans", &kit.scans.buffer, kit.scans.asked()), ("sorts", &kit.sorts.buffer, kit.sorts.asked()), ("script", &kit.script.buffer, kit.script.asked()), ("ctl", r.ctl.whole(), None), ("counts", &kit.counts.buffer, None), ("blkd", &kit.binds.row.buffer, None)],
                    top: kit.top.as_ref().map(|t| (t.whole(), t.held_whole().asked())),
                    holds: kit.hold.iter().map(|h| (&h.buffer, h.asked())).collect(),
                    text: text.as_ref(),
                    table: table.as_ref(),
                    uses,
                    format: kit.format,
                    args: prog_args,
                    offsets: offsets.clone(),
                };
                super::join_capture::before(cfg, &kit.labels, &reached)
            }
            _ => None,
        };
        let pass = self.open()?;
        // What its jobs write in blocks others write too: what a device keeping its own copy writes back (decision
        // 0751).
        for &(at, n) in &kit.writes {
            pass.fence().writes_range(at, n);
        }
        for &r in &kit.rel_writes {
            // SAFETY: a relation's descriptor its batch holds (`Batch::written`) until its work is done.
            let rows = unsafe { &(*(r as *const rerail_blocks::relation::Relation)).rows };
            rows.spans(0, u64::from(rows.reserved.load(std::sync::atomic::Ordering::Acquire)), |p, n| pass.fence().writes_range(p as usize, n));
            for w in [&rows.len, &rows.needed] {
                pass.fence().writes_range(std::ptr::from_ref(w) as usize, 4);
            }
        }
        // What its jobs reach by address, and its own buffers: resident for the launch.
        let mut seen = std::collections::HashSet::new();
        let uses = kit.uses.iter().map(|(b, write)| (b, if *write { Reach::Write } else { Reach::Read }));
        for (b, reach) in uses.chain(kit.resident.iter().map(|(b, r)| (b, *r))) {
            if seen.insert((b.contents() as usize, b.length(), reach)) {
                pass.use_as(b, reach);
            }
        }
        for h in &kit.hold {
            pass.use_read_write(&h.buffer);
        }
        if let Some(a) = &text {
            pass.use_read_write(a);
        }
        if let Some(t) = &table {
            pass.use_read_write(t);
        }
        pass.use_read_write(&kit.counts.buffer);
        if let Some(t) = &kit.top {
            pass.use_read_write(t.whole());
        }
        let mut bufs: Vec<(&Buffer, u64)> = vec![(&kit.descs.buffer, 0), (&kit.items.buffer, 0), (&kit.phases.buffer, 0), (&kit.segs.buffer, 0), (&kit.scans.buffer, 0), (&kit.sorts.buffer, 0), (&kit.script.buffer, 0), (r.ctl.whole(), 0), (&kit.counts.buffer, 0)];
        bufs.extend(kit.binds.bound().into_iter().map(|b| (b, 0)));
        pass.chain_at(
            &pipe,
            &bufs,
            &args,
            r.ctl.whole(),
            &offsets,
        );
        r.capture = capture;
        self.programs.push(r);
        // Committed now: the next launch's chain is its own submission too.
        self.submit_open()
    }

    /// The programs run since the last `finish`, each whole: its last phase done, or ended or stopped where its rounds
    /// or a gate ended it; and those to launch again (decisions 0603 point 5, 0674): one whose chain's dispatches ended
    /// with its phases left, and one parked (a gate's room, its texts, a size script's pages), its room or arena mapped
    /// further, from its park.
    fn programs_done(&mut self) -> Result<(bool, Vec<(Ran, bool)>), Error> {
        let mut whole = true;
        let mut again = Vec::new();
        for mut r in std::mem::take(&mut self.programs) {
            if let Some(c) = r.capture.take() {
                c.after();
            }
            // Its chain's dispatches as run: dispatch d's groups at word `10 + 2 phases + 4 d`, past its start, to
            // the one it reached (`ctl[1]`).
            let slot = 10 + 2 * r.phases;
            for d in 1..=r.ctl.get(1).min(r.chain) as usize {
                let groups = u64::from(r.ctl.get(slot + 4 * d));
                if groups != 0 {
                    self.done.chained[0] += 1;
                    self.done.chained[1] += groups;
                    self.done.chained[2] += u64::from(groups == 1);
                }
            }
            let flags = r.ctl.get(6);
            let done = r.ctl.get(10 + r.last);
            // Its last phase's items as reset: its segments' groups (0: all of them).
            let want = match r.ctl.get(10 + r.phases + r.last) {
                0 => r.items,
                w => w,
            };
            // A gate's room mapped past (`ctl[9]`'s top two bits, the gate's phase): the rooms grown, and the program
            // launched again from the phase after the gate, or its tail first (`Kit::release`); else stopped there, as
            // a gate stops it.
            if flags & 32 != 0 && r.ctl.get(9) >> 30 == 3 {
                if r.kit.grow_rooms()? {
                    self.done.remaps += 1;
                    self.done.room_remaps += 1;
                    self.done.maps_grown += u32::from(r.kit.maps_grown);
                    let gate = r.ctl.get(9) & 0x3fff_ffff;
                    let (release, jump) = r.kit.release(gate);
                    r.ctl.set(9, release);
                    if let Some(j) = jump {
                        r.ctl.set(7, j);
                    }
                    r.ctl.set(6, flags & !32);
                    again.push((r, true));
                    continue;
                }
                self.done.taken += u64::from(r.ctl.get(8));
                self.done.stopped = true;
                continue;
            }
            // A phase parked as its texts found the text arena full (`ctl[9]`'s top bit): the arena mapped for twice
            // what they wanted (`Arena::grow`), and the program launched again, whose start runs the phase's texts
            // again (bit 30), each writing its rows again whole, then the phases after it; else stopped, and its runs
            // find the arena full (`wanted` past `cap`): they run again in a larger one, or on the host past the
            // device's text arena.
            if flags & 32 != 0 && r.ctl.get(9) & 0x8000_0000 != 0 {
                let grown = match &self.arena {
                    Some(a) => a.grow()?,
                    None => false,
                };
                if grown {
                    self.done.remaps += 1;
                    // Released: the next launch's start runs the phase's texts again (bit 30).
                    r.ctl.set(9, 0x4000_0000 | (r.ctl.get(9) & 0x3fff_ffff));
                    r.ctl.set(6, flags & !32);
                    again.push((r, true));
                    continue;
                }
                self.done.taken += u64::from(r.ctl.get(8));
                self.done.stopped = true;
                continue;
            }
            // A size script parked past its arena's pages (decision 0603 step 5): the arena mapped for twice what
            // its claims wanted, and the program launched again, its item put back (`Ran::put_back`), then the phases
            // after it; else, an arena that cannot grow, stopped as a gate stops it, and the batch's next programs'
            // arenas twice what its claims wanted.
            if flags & 32 != 0 {
                let wanted = 16 * r.kit.top.as_ref().map_or(0, |t| t.get(2) as usize);
                let mapped = match &r.kit.reserved {
                    Some(a) => a.map(2 * wanted).map_err(|_| Error::BackendCapacity)?,
                    None => false,
                };
                if mapped {
                    self.done.remaps += 1;
                    r.put_back();
                    again.push((r, true));
                    continue;
                }
                self.done.arena_full = true;
                self.done.arena_wanted = self.done.arena_wanted.max(wanted);
                self.floor = self.floor.max(2 * wanted);
                self.done.taken += u64::from(r.ctl.get(8));
                self.done.stopped = true;
                continue;
            }
            // A gate stopped it: its phases after the gate are undone, as the caller asked.
            if flags & 2 != 0 {
                self.done.taken += u64::from(r.ctl.get(8));
                self.done.stopped = true;
                continue;
            }
            // A round's end ended it (no new rows), stopped it past its rounds, or handed it back (`round_end`).
            if flags & (4 | 8 | 16) != 0 {
                self.done.ended |= flags & 16 != 0;
                self.done.past_rounds |= flags & 4 != 0;
                self.done.narrow |= flags & 8 != 0;
                self.done.taken += u64::from(r.ctl.get(8));
                continue;
            }
            // Its chain's dispatches ended with a phase left (its last finisher gave the next groups): launched again,
            // where it goes on.
            if r.ctl.get(1) == r.chain + 1 && r.ctl.get(4) != 0 {
                self.done.relaunches += 1;
                r.chain = r.chain.saturating_mul(2).min(r.kit.dispatches);
                again.push((r, false));
                continue;
            }
            self.done.taken += u64::from(r.ctl.get(8));
            if done != want {
                eprintln!("rerail: a join program left undone (decision 0603): its last phase {done} of {want} items");
                whole = false;
            }
        }
        Ok((whole, again))
    }
}

/// A test build's check of an index just marked built (`Batch::finish`): a relation's own rows (none read through a
/// view or a base, none dead), its first, middle and last rows each found by its own key.
#[cfg(any(test, feature = "test-hooks"))]
fn check_built(r: &rerail_blocks::relation::Relation, room: &rerail_blocks::relation::IndexRoom) {
    let cols: Vec<usize> = room.key[..room.ncols].iter().map(|&c| c as usize).collect();
    if room.rows_n == 0 || room.from != 0 || r.base_rows != 0 || !r.own_dead().is_empty() || cols.iter().any(|&c| c >= r.arity as usize) {
        return;
    }
    let v = rerail_blocks::relation::View::full(r);
    for row in [0, room.rows_n / 2, room.rows_n - 1] {
        let key: Vec<i64> = cols.iter().map(|&c| r.rows.get(row, c)).collect();
        assert!(v.probe(room.index, &key).contains(&row), "an index marked built ({} rows keyed by {cols:?}) does not find its row {row}: its build did not run", room.rows_n);
    }
}

// A size script's registers (`size_one`'s): the arena's address, 1, temporaries.
const R_ARENA: u32 = 2;
const R_ONE: u32 = 14;

/// A claim of `bytes` (register) of the arena (`size_one`'s op 9) into register `k`, as an offset in `unit`-byte
/// units, and one where `plus`.
fn claim(prog: &mut Program, top: u64, k: u32, bytes: u32, unit: u64, plus: bool) {
    prog.op(OpAt::of(SZ_CLAIM, k, bytes, 0).w(Late::Abs(top)).c(Late::Arena(0)));
    prog.op(OpAt::of(SZ_SUB, k, k, R_ARENA));
    prog.op(OpAt::of(SZ_DIVUP, k, k, 0).c(Late::Abs(unit)));
    if plus {
        prog.op(OpAt::of(SZ_ADD, k, k, ZERO).c(Late::Abs(1)));
    }
}

/// The bytes of the arena a claim of `bytes` takes (16 a unit).
fn units(bytes: usize) -> usize {
    bytes.next_multiple_of(16)
}

/// A level's size script at its start (decision 0603 step 5, `size_one`), a phase before its copies: each job's placed
/// input where its producer placed it (its offset into the job's descriptor, its rows' room into its parameters), a
/// row's values and a dedup's places placed by it; then the level's counts claimed (each job's its input's room and
/// one), each job's first word, and the scan's three levels' values, sums and counts. None for a level of neither.
/// `pa`: the level's parameter blocks' reference; `placed`: each job's blocks in it.
#[allow(clippy::too_many_arguments)]
fn level_sizes(prog: &mut Program, jobs: &[Box<Job>], first_job: usize, total: usize, pa: u64, placed: &[[Option<u64>; 5]], sort: Option<SortSizes>, wide: Option<SortSizes>)
               -> Result<Option<usize>, Error> {
    if total == 0 && sort.is_none() && wide.is_none() && jobs.iter().all(|j| j.l_place.is_none() && j.d_place.is_none() && j.o_rows.is_none()) {
        return Ok(None);
    }
    let first = prog.script.len();
    let top = prog.top()?;
    let site = |i: usize, b: usize, off: WordAt| Late::Abs(pa + placed[i][b].expect("a job's parameter block") + off.0);
    let desc = |i: usize, f: WordAt| Late::Desc(first_job + i, f);
    let (t, u, w, x) = (4u32, 5u32, 6u32, 7u32);
    prog.op(OpAt::of(SZ_CONST, R_ARENA, 0, 0).c(Late::Arena(0)));
    prog.op(OpAt::of(SZ_CONST, R_ONE, 0, 0).c(Late::Abs(1)));
    for (i, j) in jobs.iter().enumerate() {
        // Its output placed here: its rows a word's (an earlier level's), its rows' room and where it is into its
        // place, its offset into its descriptor, its room into its parameters. Its jobs after it, here or later,
        // read them (`d_place`, `l_place`).
        if let (Some(p), Some(OutRows::Word(word))) = (&j.o_place, j.o_rows) {
            prog.op(OpAt::of(SZ_LOAD, 11, 0, 0).w(Late::Abs(word)));
            place_out(prog, j, p, first_job, i, pa, placed, top)?;
        }
        if let Some(p) = &j.d_place {
            let rec = p.rec.reference()?;
            prog.uses.push((p.rec.buffer().clone(), false));
            prog.op(OpAt::of(SZ_LOAD, t, 0, 0).w(Late::Abs(rec)));
            prog.op(OpAt::of(SZ_PUT32, t, 0, 0).w(desc(i, word_at!(JobDesc, at.o_at))));
            prog.op(OpAt::of(SZ_LOAD, u, 0, 0).w(Late::Abs(rec + 4)));
            for &(b, off) in &j.d_caps {
                prog.op(OpAt::of(SZ_PUT32, u, 0, 0).w(site(i, b, off)));
            }
        }
        let Some(p) = &j.l_place else { continue };
        let rec = p.rec.reference()?;
        prog.uses.push((p.rec.buffer().clone(), false));
        prog.op(OpAt::of(SZ_LOAD, t, 0, 0).w(Late::Abs(rec)));
        prog.op(OpAt::of(SZ_PUT32, t, 0, 0).w(desc(i, if j.o_reads { word_at!(JobDesc, at.o_at) } else { word_at!(JobDesc, at.l_at) })));
        prog.op(OpAt::of(SZ_LOAD, u, 0, 0).w(Late::Abs(rec + 4)));
        for &(b, off) in &j.in_caps {
            prog.op(OpAt::of(SZ_PUT32, u, 0, 0).w(site(i, b, off)));
        }
        let guess = j.n.max(j.count).max(1);
        if j.v_place {
            prog.op(OpAt::of(SZ_MUL, w, u, 0).c(Late::Abs(8)));
            prog.op(OpAt::of(SZ_ADD, w, w, ZERO).c(Late::Abs(8)));
            claim(prog, top, x, w, 8, true);
            prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(desc(i, word_at!(JobDesc, at.v_at))));
            prog.arena += units(8 * guess);
        }
        if let Some(h) = j.h_place {
            prog.op(OpAt::of(SZ_MUL, w, u, 0).c(Late::Abs(2)));
            prog.op(OpAt::of(SZ_POW2, w, w, 0).c(Late::Abs(16)));
            if let Some(n) = h.places {
                prog.op(OpAt::of(SZ_PUT32, w, 0, 0).w(site(i, h.block, n)));
            }
            prog.op(OpAt::of(SZ_SUB, x, w, R_ONE));
            prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(site(i, h.block, h.mask)));
            prog.op(OpAt::of(SZ_MUL, x, w, 0).c(Late::Abs(4 * h.arrays)));
            claim(prog, top, x, x, 4, true);
            prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(desc(i, word_at!(JobDesc, at.h_at))));
            prog.arena += units(4 * h.arrays as usize * (2 * guess).next_power_of_two().max(16));
        }
        // Its output placed here with its input's room (a fold's changed rows).
        if let (Some(o), Some(OutRows::InRoom)) = (&j.o_place, j.o_rows) {
            prog.op(OpAt::of(SZ_ADD, 11, u, ZERO));
            place_out(prog, j, o, first_job, i, pa, placed, top)?;
        }
    }
    if let Some(ss) = sort {
        // The level's indexes' keys end to end (decision 0603 step 5e): each one's first (`eb`), a live relation's
        // its length as claimed past its first row (at most its bound), else its bound; then each pass's keys and tiles, and its
        // histograms' scan (`UKL_RADIX_DIGITS` words a tile).
        let (sum, r, cap) = (12u32, 13u32, 11u32);
        prog.op(OpAt::of(SZ_CONST, sum, 0, 0).c(Late::Abs(0)));
        for (i, j) in jobs.iter().enumerate().filter(|(_, j)| j.kind == JobKind::Index) {
            prog.op(OpAt::of(SZ_PUT32, sum, 0, 0).w(desc(i, word_at!(JobDesc, at.eb))));
            match j.rows {
                Some((word, _)) => {
                    prog.op(OpAt::of(SZ_LOAD, r, 0, 0).w(Late::Abs(word)));
                    prog.op(OpAt::of(SZ_CONST, cap, 0, 0).c(Late::Abs(u64::from(j.rows_from))));
                    prog.op(OpAt::of(SZ_SUB, r, r, cap));
                    prog.op(OpAt::of(SZ_CONST, cap, 0, 0).c(Late::Abs(j.count as u64)));
                    prog.op(OpAt::of(SZ_MIN, r, r, cap));
                }
                None => prog.op(OpAt::of(SZ_CONST, r, 0, 0).c(Late::Abs(j.count as u64))),
            }
            prog.op(OpAt::of(SZ_ADD, sum, sum, r));
        }
        prog.op(OpAt::of(SZ_DIVUP, r, sum, 0).c(Late::Abs(SORT_TILE as u64)));
        prog.op(OpAt::of(SZ_MAX, r, r, 0).c(Late::Abs(1)));
        for x in ss.first..ss.first + ss.passes {
            prog.op(OpAt::of(SZ_PUT32, sum, 0, 0).w(Late::Sort(x, word_at!(SortPass, w.n))));
            prog.op(OpAt::of(SZ_PUT32, r, 0, 0).w(Late::Sort(x, word_at!(SortPass, w.tiles))));
        }
        prog.op(OpAt::of(SZ_MUL, r, r, 0).c(Late::Abs(256)));
        size_scan(prog, top, r, 256 * ss.tiles, |level, f| Late::Scan(ss.hist + level, f));
    }
    if let Some(ws) = wide {
        // The level's sorted dedups' keys end to end (t58 increment A): each one's first (`eb`), its rows as its
        // input's count says (the device's: its input's room is too); then its region claimed for them (`WideAt`:
        // 16 bytes a key, and its tiles' histograms), its first word and its keys into each pass and each dedup, and
        // its histograms' scan, from their place in it.
        let (sum, r, rg, b) = (12u32, 13u32, 11u32, 4u32);
        prog.op(OpAt::of(SZ_CONST, sum, 0, 0).c(Late::Abs(0)));
        for (i, j) in jobs.iter().enumerate().filter(|(_, j)| j.wide > 0) {
            prog.op(OpAt::of(SZ_PUT32, sum, 0, 0).w(desc(i, word_at!(JobDesc, at.eb))));
            let (word, _) = j.rows_word().expect("a dedup's rows' word");
            prog.op(OpAt::of(SZ_LOAD, r, 0, 0).w(Late::Abs(word)));
            prog.op(OpAt::of(SZ_ADD, sum, sum, r));
        }
        prog.op(OpAt::of(SZ_DIVUP, r, sum, 0).c(Late::Abs(SORT_TILE as u64)));
        prog.op(OpAt::of(SZ_MAX, r, r, 0).c(Late::Abs(1)));
        prog.op(OpAt::of(SZ_MUL, b, r, 0).c(Late::Abs(4 * 256)));
        prog.op(OpAt::of(SZ_ADD, b, b, ZERO).c(Late::Abs(4)));
        prog.op(OpAt::of(SZ_MUL, rg, sum, 0).c(Late::Abs(16)));
        prog.op(OpAt::of(SZ_ADD, b, b, rg));
        claim(prog, top, rg, b, 4, true);
        for x in ws.first..ws.first + ws.passes {
            prog.op(OpAt::of(SZ_PUT32, sum, 0, 0).w(Late::Sort(x, word_at!(SortPass, w.n))));
            prog.op(OpAt::of(SZ_PUT32, r, 0, 0).w(Late::Sort(x, word_at!(SortPass, w.tiles))));
            prog.op(OpAt::of(SZ_PUT32, rg, 0, 0).w(Late::Sort(x, word_at!(SortPass, w.wide))));
        }
        for (i, _) in jobs.iter().enumerate().filter(|(_, j)| j.wide > 0) {
            prog.op(OpAt::of(SZ_PUT32, rg, 0, 0).w(desc(i, word_at!(JobDesc, at.h_at))));
            prog.op(OpAt::of(SZ_PUT32, sum, 0, 0).w(site(i, 4, HK_TOTAL)));
        }
        // Its histograms past its keys: its first word less one, and four words a key.
        prog.op(OpAt::of(SZ_MUL, b, sum, 0).c(Late::Abs(4)));
        prog.op(OpAt::of(SZ_ADD, b, b, rg));
        prog.op(OpAt::of(SZ_SUB, b, b, R_ONE));
        prog.op(OpAt::of(SZ_PUT32, b, 0, 0).w(Late::Scan(ws.hist, word_at!(ScanLevel, w.at))));
        prog.op(OpAt::of(SZ_MUL, r, r, 0).c(Late::Abs(256)));
        size_scan(prog, top, r, 256 * ws.tiles, |level, f| Late::Scan(ws.hist + level, f));
    }
    if total > 0 {
        // Each job's counts: its rows' and one, where its rows are a word's (its count phase's items: the rows its
        // level's earlier levels made, final when its size script runs); at most its placed input's room and one, else
        // as encoded. So the level's scan is of its rows, not of its tables' rooms. The level's total word after them.
        // A job's count kernel writes each of its counts and none past them (the next job's follow).
        let n_of = |prog: &mut Program, j: &Job, into: u32| -> Result<(), Error> {
            match (&j.l_place, j.n) {
                (Some(p), n) if n > 0 => {
                    prog.op(OpAt::of(SZ_LOAD, u, 0, 0).w(Late::Abs(p.rec.reference()? + 4)));
                    prog.op(OpAt::of(SZ_ADD, u, u, ZERO).c(Late::Abs(1)));
                }
                (_, n) => prog.op(OpAt::of(SZ_CONST, u, 0, 0).c(Late::Abs(n as u64))),
            }
            if let Some((word, _)) = j.rows_word() {
                prog.op(OpAt::of(SZ_LOAD, x, 0, 0).w(Late::Abs(word)));
                // A scan's rows as its kernel takes them (`stage_rows`): its relation's past its first, `r_from`, at
                // most `nr`. Its counts are those rows' and one, each written by it (`scan_count_one`), none past.
                if j.kind == JobKind::Scan {
                    prog.op(OpAt::of(SZ_CONST, 9, 0, 0).c(Late::Abs(u64::from(j.stage.r_from))));
                    prog.op(OpAt::of(SZ_SUB, x, x, 9));
                    prog.op(OpAt::of(SZ_CONST, 9, 0, 0).c(Late::Abs(u64::from(j.stage.nr))));
                    prog.op(OpAt::of(SZ_MIN, x, x, 9));
                }
                prog.op(OpAt::of(SZ_ADD, x, x, ZERO).c(Late::Abs(1)));
                prog.op(OpAt::of(SZ_MIN, u, u, x));
            }
            prog.op(OpAt::of(SZ_ADD, into, into, u));
            Ok(())
        };
        prog.op(OpAt::of(SZ_CONST, 1, 0, 0).c(Late::Abs(1)));
        for j in jobs.iter().filter(|j| j.n > 0) {
            n_of(prog, j, 1)?;
        }
        prog.op(OpAt::of(SZ_MUL, w, 1, 0).c(Late::Abs(4)));
        claim(prog, top, 3, w, 4, false);
        // The scan's levels (`Program::scan_sized`): its values in the arena, its tiles' sums, theirs.
        let n0 = 8u32;
        prog.op(OpAt::of(SZ_SUB, n0, 1, R_ONE));
        prog.op(OpAt::of(SZ_PUT32, 3, 0, 0).w(Late::Pending(0, word_at!(ScanLevel, w.at))));
        size_scan(prog, top, n0, total, Late::Pending);
        for (i, j) in jobs.iter().enumerate().filter(|(_, j)| j.n > 0) {
            prog.op(OpAt::of(SZ_PUT32, 3, 0, 0).w(desc(i, word_at!(JobDesc, at.base))));
            n_of(prog, j, 3)?;
        }
        prog.arena += units(4 * (total + 1));
    }
    prog.phase(vec![(PK_SIZE, first as u32, (prog.script.len() - first) as u32)]);
    Ok(Some(first))
}

/// A sized scan's words set by a size script (`Program::scan_levels_sized`): its first level's count (register `n0`,
/// `guess` values guessed), its tiles' sums claimed in the arena, level by level, and the next level's values and
/// count with them. `level`: a level's word's place (`Late::Scan`, or `Late::Pending` before the scan is made).
fn size_scan(prog: &mut Program, top: u64, n0: u32, guess: usize, level: impl Fn(usize, WordAt) -> Late) {
    // Its registers: `x` a scratch, `big` 2^32 where the first level's tiles are past 1,024 (its sums scanned as a
    // level of their own), else none: `min(t, big)` is then `t` or none, as `min(t, many)` with `many` 2^32 where
    // `t` is past `at_most`, else none (the script multiplies by constants alone).
    let (s0, t0, w, x, big) = (9u32, 10u32, 6u32, 7u32, 12u32);
    let past = |prog: &mut Program, into: u32, t: u32, at_most: u64| {
        prog.op(OpAt::of(SZ_CONST, into, 0, 0).c(Late::Abs(at_most)));
        prog.op(OpAt::of(SZ_SUB, into, t, into));
        prog.op(OpAt::of(SZ_MIN, into, into, R_ONE));
        prog.op(OpAt::of(SZ_MUL, into, into, 0).c(Late::Abs(1 << 32)));
    };
    let (lat, ln, lsums, lsummed) = (word_at!(ScanLevel, w.at), word_at!(ScanLevel, w.n), word_at!(ScanLevel, w.sums_at), word_at!(ScanLevel, w.summed));
    prog.op(OpAt::of(SZ_PUT32, n0, 0, 0).w(level(0, ln)));
    let mut guess = guess;
    for l in 0..2 {
        prog.op(OpAt::of(SZ_DIVUP, t0, n0, 0).c(Late::Abs(SCAN_TILE as u64)));
        prog.op(OpAt::of(SZ_ADD, w, t0, ZERO).c(Late::Abs(1)));
        prog.op(OpAt::of(SZ_MUL, w, w, 0).c(Late::Abs(4)));
        claim(prog, top, s0, w, 4, false);
        prog.op(OpAt::of(SZ_PUT32, s0, 0, 0).w(level(l, lsums)));
        prog.op(OpAt::of(SZ_PUT32, s0, 0, 0).w(level(l + 1, lat)));
        if l == 0 {
            // The first level's tiles whose sums its pass writes: none for one tile, whose offset is none.
            past(prog, x, t0, 1);
            prog.op(OpAt::of(SZ_MIN, x, t0, x));
            prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(level(0, lsummed)));
            past(prog, big, t0, ProgramSizes::now().own_tiles.unwrap_or(SCAN_TILE as u64).clamp(1, SCAN_TILE as u64));
        }
        // The next level's count: its values (this level's tiles' sums) a level only where they are past one tile.
        prog.op(OpAt::of(SZ_MIN, x, t0, big));
        prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(level(l + 1, ln)));
        prog.op(OpAt::of(SZ_ADD, n0, t0, ZERO));
        guess = guess.div_ceil(SCAN_TILE).max(1);
        prog.arena += units(4 * (guess + 1));
    }
}

/// A level's sort as its size script sizes it (decision 0603 step 5e, `level_sizes`): its passes from `first`, its
/// histograms' scan's levels from `hist`, its tiles guessed.
#[derive(Clone, Copy)]
struct SortSizes {
    first: usize,
    passes: usize,
    hist: usize,
    tiles: usize,
}

/// Job `j`'s output `p` placed by its level's size script at its start (`Job::o_rows`), its rows in register 11 (at
/// least one): claimed in the arena, where it is and its rows into its place, its offset into its descriptor (the
/// level's `i`-th, from the program's `first_job`), its rows' room into its parameters' words.
#[allow(clippy::too_many_arguments)]
fn place_out(prog: &mut Program, j: &Job, p: &std::rc::Rc<Place>, first_job: usize, i: usize, pa: u64, placed: &[[Option<u64>; 5]], top: u64) -> Result<(), Error> {
    let (rows, w, x) = (11u32, 12u32, 13u32);
    let rec = p.rec.reference()?;
    prog.uses.push((p.rec.buffer().clone(), true));
    prog.made.push(p.clone());
    prog.op(OpAt::of(SZ_MAX, rows, rows, 0).c(Late::Abs(1)));
    prog.op(OpAt::of(SZ_MUL, w, rows, 0).c(Late::Abs(8 * j.out_slots as u64)));
    claim(prog, top, x, w, 8, true);
    prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(Late::Abs(rec)));
    prog.op(OpAt::of(SZ_PUT32, rows, 0, 0).w(Late::Abs(rec + 4)));
    prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(Late::Desc(first_job + i, word_at!(JobDesc, at.o_at))));
    for &(b, off) in &j.out_caps {
        prog.op(OpAt::of(SZ_PUT32, rows, 0, 0).w(Late::Abs(pa + placed[i][b].expect("a job's parameter block") + off.0)));
    }
    prog.arena += units(8 * j.out_slots * j.out_guess.max(1));
    Ok(())
}

/// A level's size script after its scan (decision 0603 step 5): each job's placed output, as many rows as its counts
/// made (its counts' offsets' span over the rows it counted), claimed in the arena; where it is and its rows into its
/// place (`Place::rec`), its offset into the job's descriptor, its rows' room into its parameters. None for a level
/// that makes none.
fn made_sizes(prog: &mut Program, jobs: &[Box<Job>], first_job: usize, pa: u64, placed: &[[Option<u64>; 5]]) -> Result<(), Error> {
    if jobs.iter().all(|j| j.o_place.is_none() || j.o_reads || j.o_rows.is_some()) {
        return Ok(());
    }
    let first = prog.script.len();
    let top = prog.top()?;
    let (base, m, cap, end, at, rows, w, x) = (1u32, 4u32, 5u32, 6u32, 7u32, 9u32, 10u32, 11u32);
    prog.op(OpAt::of(SZ_CONST, R_ARENA, 0, 0).c(Late::Arena(0)));
    for (i, j) in jobs.iter().enumerate() {
        let Some(p) = j.o_place.as_ref().filter(|_| !j.o_reads && j.o_rows.is_none()) else { continue };
        let rec = p.rec.reference()?;
        prog.uses.push((p.rec.buffer().clone(), true));
        prog.made.push(p.clone());
        prog.op(OpAt::of(SZ_LOAD, base, 0, 0).w(Late::Desc(first_job + i, word_at!(JobDesc, at.base))));
        match j.m.0 {
            Some(word) => prog.op(OpAt::of(SZ_LOAD, m, 0, 0).w(Late::Abs(word))),
            None => prog.op(OpAt::of(SZ_CONST, m, 0, 0).c(Late::Abs(j.m.1 as u64))),
        }
        match &j.l_place {
            Some(l) => prog.op(OpAt::of(SZ_LOAD, cap, 0, 0).w(Late::Abs(l.rec.reference()? + 4))),
            None => prog.op(OpAt::of(SZ_CONST, cap, 0, 0).c(Late::Abs(j.m.1 as u64))),
        }
        prog.op(OpAt::of(SZ_MIN, m, m, cap));
        prog.op(OpAt::of(SZ_ADD, end, base, m));
        prog.op(OpAt::of(SZ_LOADX, x, end, 0).w(Late::Arena(0)));
        prog.op(OpAt::of(SZ_LOADX, at, base, 0).w(Late::Arena(0)));
        prog.op(OpAt::of(SZ_SUB, rows, x, at));
        prog.op(OpAt::of(SZ_MAX, rows, rows, 0).c(Late::Abs(1)));
        prog.op(OpAt::of(SZ_MUL, w, rows, 0).c(Late::Abs(8 * j.out_slots as u64)));
        claim(prog, top, x, w, 8, true);
        prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(Late::Abs(rec)));
        prog.op(OpAt::of(SZ_PUT32, rows, 0, 0).w(Late::Abs(rec + 4)));
        prog.op(OpAt::of(SZ_PUT32, x, 0, 0).w(Late::Desc(first_job + i, word_at!(JobDesc, at.o_at))));
        for &(b, off) in &j.out_caps {
            prog.op(OpAt::of(SZ_PUT32, rows, 0, 0).w(Late::Abs(pa + placed[i][b].expect("a job's parameter block") + off.0)));
        }
        prog.arena += units(8 * j.out_slots * j.out_guess.max(1));
    }
    prog.phase(vec![(PK_SIZE, first as u32, (prog.script.len() - first) as u32)]);
    Ok(())
}

/// The values of `v` as bytes: a `repr(C)` type's, integers with no padding.
fn as_bytes<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: every `T` here is `repr(C)` integers with no padding (`JobDesc`, `SortPass`, `ScanLevel`, `[u32; N]`).
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// A word a gate or a round's end reads or writes: slot `.1` of words, or a relation's rows' length as the device
/// claims it (`Rows::len`, in its block: a live relation's, `DevRel::live`).
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) enum At<'a> {
    Word(&'a Words, usize),
    Len(&'a DevRel),
}

impl At<'_> {
    /// Its reference, for `job`, which reaches its buffer.
    fn reach(&self, job: &mut Job, write: bool) -> Result<u64, Error> {
        match *self {
            At::Word(w, slot) => {
                assert!(slot < w.len, "a word past its words");
                w.reach(job, 4 * slot as u64, write)
            }
            At::Len(r) => job.reach(&r.wrap()?, r.rows_at() + ROWS_LEN, write),
        }
    }
}

/// What a round's end does (`Batch::round_end`, `round_one`'s ops), in order.
pub(in crate::code_rule_dsl) enum RoundOp<'a> {
    /// `to += from`: a round's new rows claimed onto its relation.
    Add(At<'a>, At<'a>),
    /// `to = from`: a next delta's length.
    Set(At<'a>, At<'a>),
    /// Words `at..at + n` emptied for the next round.
    Zero(&'a Words, usize, usize),
    /// Slot `round` of the words (the round counted before) set to `from`: a round's count, kept by round.
    Log(&'a Words, At<'a>),
    /// A count the round made: the program goes on while any is non-zero.
    Any(At<'a>),
    /// Each of `from`'s words added to `to`'s: a round's counts summed over the rounds.
    Sum(&'a Words, &'a Words),
    /// Rows a stage made this round: the round's work, against `round_end`'s `narrow`.
    Work(At<'a>),
}

/// `Rows::len`'s offset in its descriptor: a relation's rows as claimed, which the device reads (`clif_rows_len`) and
/// a round's end writes.
const ROWS_LEN: u64 = std::mem::offset_of!(rerail_blocks::rows::Rows, len) as u64;

/// The blocks a program reaches (decisions 0737, 0740, 0749): each a buffer its launch binds (`<ukl/blocks.h>`'s
/// `blk0` ...), with the block's descriptor and the buffer's offset from the block's first byte in its row (`blkd`).
/// Its records (descriptors, segments, scan levels, sort passes, size ops, parameters) name a place as a reference
/// (`reference`: the block's descriptor in the high 32 bits, the offset from its first byte in the low 32), the same on
/// every launch and every executor; a kernel resolves one against the blocks it was passed, in registers. No address is
/// written to device memory, not even a table of the blocks': a buffer wrapped again (a block grown, an arena or a
/// sort's room mapped further) is bound again (`rewrap`), and no record is written.
/// The blocks a launch binds (`<ukl/blocks.h>`'s `UKL_BLOCK_SLOTS`).
use rerail_blocks::descriptor::BLOCK_SLOTS;

/// The most blocks a program's own buffers bound beside its jobs' (its descriptors, items, counts, arena, sorts' rooms,
/// the open submission's residents), at least 8: what `Batch::queue` leaves of a launch's slots for them. Measured
/// at each launch (`run_program`).
static OWN_BLOCKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(8);

struct Binds {
    /// The buffers it binds, each its block's descriptor and offset there.
    slots: Vec<Slot>,
    /// The blocks' row (`blkd`): a slot's descriptor (0: none) and its buffer's offset in its block, two words a slot.
    row: Held,
}

/// A buffer a program binds: its block's descriptor (decision 0740), the buffer's offset from its block's first byte,
/// its length, and the buffer.
struct Slot {
    d: u32,
    off: u64,
    len: u64,
    buffer: Buffer,
}

impl Slot {
    /// Buffer `b`, whose first byte is byte `off` of block `d`, bound as the whole buffer it is a range of (a pool
    /// region's lease is a range of its region's): every reference into the block then resolves inside the bound
    /// buffer. Its range alone would not hold the block's other leases, and a backend whose range is a buffer of its
    /// own (OpenCL's sub-buffer) reaches nothing past it: the join program's size scripts parked forever there, the
    /// arena's top in another lease of the block than the one bound.
    fn whole(d: u32, off: u64, b: &Buffer) -> Slot {
        match off.checked_sub(b.offset()) {
            Some(start) => {
                let w = b.whole();
                Slot { d, off: start, len: w.length(), buffer: w }
            }
            // A whole that begins before its block: the range, as it is.
            None => Slot { d, off, len: b.length(), buffer: b.clone() },
        }
    }
}

impl Binds {
    /// The blocks of `bufs` (each block by its descriptor, its longest wrap bound), and of the references `named`
    /// names that none of them holds: host memory the CPU device reads where it lies (a view's directory read on the
    /// host, which no buffer wraps), its block's memory as the ledger places it, wrapped in place. A buffer is named by
    /// its block's descriptor (`reference_in`): the outermost memory holding it (decision 0749: a lease by its
    /// region's block). A reference of a block it binds none of, on a device, is a design fault, refused loudly.
    fn new<'b>(bufs: impl Iterator<Item = &'b Buffer>, named: &[u64], dirs: &[u64], device_only: &[DeviceOnly]) -> Result<Binds, Error> {
        // The buffers the host cannot read, each a whole reservation: its own descriptor, at its offset 0.
        let mut slots: Vec<Slot> = device_only.iter().map(|o| Slot { d: o.0, off: 0, len: o.1.length(), buffer: o.1.clone() }).collect();
        for b in bufs {
            if b.contents().is_null() {
                continue;
            }
            // Bound as its whole wrap (a lease is a range of its region's buffer): a reference anywhere in it resolves
            // at an offset from that buffer's first byte, never before it, which a backend binding the range alone
            // (an OpenCL sub-buffer) could not reach.
            let (d, off) = rerail_blocks::descriptor::split(reference(b)?);
            slots.push(Slot::whole(d, u64::from(off), b));
        }
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::UnsupportedBackend)?;
        // Host memory of a block, by a reference into it, wrapped in place for the CPU device.
        let wrap_in_place = |d: u32, off: u32, what: &str| -> Result<Slot, Error> {
            let base = rerail_blocks::descriptor::host_base(d) as usize;
            let p = rerail_blocks::ledger::placed_at(base + off as usize).unwrap_or_else(|| panic!("{what} names descriptor {d}, offset {off:#x}, no block's memory (decision 0740)"));
            assert!(device.is_cpu(), "{what} names descriptor {d}, offset {off:#x}, a block no buffer the program binds holds (decision 0749)");
            // SAFETY: the block's memory, live while its ledger is (the program holds what it reaches).
            let buffer = unsafe { rerail_device::device::wrap_host_memory(device, p.start as *mut u8, p.end - p.start) }.map_err(|_| Error::BackendCapacity)?;
            Ok(Slot { d, off: (p.start - base) as u64, len: (p.end - p.start) as u64, buffer })
        };
        // The descriptors bound, found by a lookup, not a pass over every slot for every reference: the CPU device's
        // programs name thousands of each (10,006 of 10,006 busy samples in `new`, tape_tests' document rules).
        let mut bound: rustc_hash::FxHashSet<u32> = slots.iter().map(|s| s.d).collect();
        for &r in named {
            let (d, off) = rerail_blocks::descriptor::split(r);
            if r != 0 && bound.insert(d) {
                slots.push(wrap_in_place(d, off, "a program's record")?);
            }
        }
        // Each view directory's homes (decision 0740: references, each its block's descriptor): the blocks its reads
        // reach. A device binds those it reads as the program's resident buffers already (the views' slabs and rooms);
        // a home it has no buffer of (a source no slab holds) the views layer keeps from it (`views.refused.
        // source_unplaced`), and it is not bound. The CPU device reads every home where it lies, which no buffer of
        // the program wraps: its block wrapped in place.
        let mut homes: Vec<Slot> = Vec::new();
        for &r in dirs {
            let (d, off) = rerail_blocks::descriptor::split(r);
            if r == 0 || !slots.iter().any(|s| s.d == d) {
                continue;
            }
            // SAFETY: a view's directory in its block, which the host shares (the host's table of descriptors), its
            // homes in the same block (`ViewDir::at`).
            let refs: Vec<u64> = unsafe {
                let dir = (rerail_blocks::descriptor::host_base(d) as usize + off as usize) as *const rerail_reads::views::ViewDir;
                let vd = dir.read_unaligned();
                let homes = dir.cast::<u8>().sub(vd.at as usize).add(vd.homes as usize).cast::<u64>();
                (0..vd.nhomes as usize).map(|h| homes.add(h).read_unaligned()).collect()
            };
            for h in refs {
                let (hd, hoff) = rerail_blocks::descriptor::split(h);
                if h == 0 || slots.iter().chain(&homes).any(|s| s.d == hd) || !device.is_cpu() {
                    continue;
                }
                homes.push(wrap_in_place(hd, hoff, "a view's home")?);
            }
        }
        slots.extend(homes);
        slots.sort_unstable_by_key(|s| (s.d, s.off, std::cmp::Reverse(s.len)));
        slots.dedup_by_key(|s| (s.d, s.off));
        let unique_blocks = {
            let mut ds: Vec<u32> = slots.iter().map(|s| s.d).collect();
            ds.sort_unstable();
            ds.dedup();
            ds.len()
        };
        if unique_blocks > BLOCK_SLOTS {
            return Err(Error::BackendCapacity);
        }
        let row = Held::new(8 * BLOCK_SLOTS).map_err(|_| Error::BackendCapacity)?;
        let binds = Binds { slots, row };
        binds.write_row();
        Ok(binds)
    }

    /// The slot each block is bound at: the wrap here that begins first in it, the longest of those (the wraps of one
    /// block map the same pages), in descriptor order. Every other wrap of the block lies within it, so a reference
    /// into any resolves at an offset from its first byte (a backend may bind a buffer's own bytes alone: an OpenCL
    /// sub-buffer). More blocks than a launch binds (`UKL_BLOCK_SLOTS`), or a block whose wraps no one of them covers,
    /// is a design fault, refused loudly: a launch reaches its blocks through its buffers alone.
    fn blocks(&self) -> Vec<&Slot> {
        let mut by: Vec<&Slot> = self.slots.iter().collect();
        by.sort_unstable_by_key(|s| (s.d, s.off, std::cmp::Reverse(s.len)));
        for s in &self.slots {
            let first = by.iter().find(|b| b.d == s.d).expect("its block's first wrap");
            assert!(s.off + s.len <= first.off + first.len, "block {}: a wrap past its first, which a launch binds (decision 0749): its wraps (offset, bytes) {:?}", s.d, self.slots.iter().filter(|w| w.d == s.d).map(|w| (w.off, w.len)).collect::<Vec<_>>());
        }
        by.dedup_by_key(|s| s.d);
        assert!(by.len() <= BLOCK_SLOTS, "a program reaches {} blocks, past the {BLOCK_SLOTS} a launch binds (decision 0749): (descriptor, bytes bound, kind, top) {:?}", by.len(),
            by.iter().map(|s| { let p = rerail_blocks::ledger::placed_at(rerail_blocks::descriptor::host_base(s.d) as usize + s.off as usize); (s.d, s.len, p.as_ref().map(|p| p.kind), p.map(|p| p.top)) }).collect::<Vec<_>>());
        by
    }

    /// The blocks' row (`blkd`) written: each slot's descriptor and its buffer's offset in its block; 0, none, past
    /// them.
    fn write_row(&self) {
        let mut words = [0u32; 2 * BLOCK_SLOTS];
        for (k, s) in self.blocks().into_iter().enumerate() {
            words[2 * k] = s.d;
            words[2 * k + 1] = u32::try_from(s.off).expect("a buffer's offset in its block: a reference's 32 bits");
        }
        // SAFETY: the row's lease holds `8 * BLOCK_SLOTS` bytes; no work of the program runs while it is written.
        unsafe { std::ptr::copy_nonoverlapping(words.as_ptr(), self.row.buffer.contents().cast::<u32>(), words.len()) };
    }

    /// The buffers a launch binds for its blocks (`blk0` ...): each block's, then the first's again where there are
    /// fewer (a slot whose descriptor, 0, no reference names); and their row (`blkd`).
    fn bound(&self) -> Vec<&Buffer> {
        let blocks = self.blocks();
        let first = blocks.first().map_or(&self.row.buffer, |s| &s.buffer);
        let mut out: Vec<&Buffer> = (0..BLOCK_SLOTS).map(|k| blocks.get(k).map_or(first, |s| &s.buffer)).collect();
        out.push(&self.row.buffer);
        out
    }

    /// The buffer whose first byte is `at` (a reference) now `new` (the same memory wrapped again): bound in its
    /// place, its row written again. No record changes: each names the block, not the wrap.
    fn rewrap(&mut self, at: u64, new: &Buffer) -> Result<(), Error> {
        let (d, off) = rerail_blocks::descriptor::split(at);
        let w = Slot::whole(d, u64::from(off), new);
        for s in self.slots.iter_mut() {
            if s.d == d && s.off == w.off {
                (s.len, s.buffer) = (w.len, w.buffer.clone());
            }
        }
        self.write_row();
        Ok(())
    }

    /// The `u64` words `fields` of each of the `n` `stride`-byte records `b` begins with.
    fn words_of(b: &Buffer, n: usize, stride: usize, fields: &[usize], out: &mut Vec<u64>) {
        let p = b.contents().cast::<u8>();
        for i in 0..n.min(b.length() as usize / stride) {
            for &o in fields {
                // SAFETY: within the buffer, a field of its records.
                out.push(unsafe { p.add(i * stride + o).cast::<u64>().read_unaligned() });
            }
        }
    }
}

impl Kit {
    /// Its arena now `counts` (a wrapped arena's newer wrap, the same pages at another address), whose block's first
    /// byte is `at`: bound again in its block's slot (decision 0749). Between launches: no work of it runs.
    fn rebase(&mut self, at: u64, counts: std::rc::Rc<Held>) -> Result<(), Error> {
        self.binds.rewrap(at, &counts.buffer)?;
        self.counts = counts;
        Ok(())
    }
}

/// A launched program's buffers (`Batch::launch`), kept while it may launch again (`Batch::programs_done`).
struct Kit {
    /// The blocks it binds (decision 0749): where every reference its records hold resolves.
    binds: Binds,
    /// What it reaches (`uses`), held from its jobs' queueing until it is dropped: no launch of it binds a buffer
    /// whose lease went back to the pool meanwhile.
    held: Arc<rerail_blocks::ledger::Fence>,
    /// The batch's text arena's wrap and its canonical table's (decision 0659) as bound (none: the program reaches
    /// none), for one mapped further since (`launch`).
    text: Option<Buffer>,
    table: Option<Buffer>,
    descs: Held,
    items: Held,
    phases: Held,
    segs: Held,
    scans: Held,
    sorts: Held,
    /// Its size scripts' ops (`SizeOp`), and their arena's top (none where it has none).
    script: Held,
    top: Option<std::rc::Rc<Words>>,
    /// The arena: its counts and placed tables (decision 0603 step 5), held by their places too; where it is address
    /// space mapped as its claims reach it (`Batch::arena_reserved`), that.
    counts: std::rc::Rc<Held>,
    reserved: Option<std::sync::Arc<Reservation>>,
    /// Each phase's first item, its items and its segments (`Program::phases`).
    phase_items: Vec<[u32; 4]>,
    /// Its chain's dispatches past its start (`PROGRAM_BUDGET`, `ProgramSizes`).
    dispatches: u32,
    /// Its first launch's on a device that re-dispatches its indirect launches (`Pipe::redispatches`): `PROGRAM_BUDGET`,
    /// doubled at each launch again that its chain's end took, up to `dispatches` (`Ran::chain`); `dispatches` where a
    /// test set its budget.
    start: u32,
    format: u32,
    uses: Vec<(Buffer, bool)>,
    hold: Vec<Held>,
    hold_words: Vec<Words>,
    /// Its gates' rooms, mapped as its rows reach them (`Batch::gate_rooms`), and what a room grown re-points.
    rooms: Rooms,
    /// Whether the last growth grew a lattice head's map (`grow_rooms`): its release goes through the tail.
    maps_grown: bool,
    /// What its jobs write in blocks others write too (`Program::writes`, `rel_writes`): declared on each submission it
    /// launches in.
    writes: Vec<(usize, usize)>,
    rel_writes: Vec<usize>,
    /// The buffers its levels made resident in the open submission when it was launched (`Pass::resident`).
    resident: Vec<(Buffer, Reach)>,
    /// The phases its walk takes (`ProgP::end`): those before its tail (`Batch::lattice_tail`).
    end: u32,
    /// Its runs, where its batch captures (`join_capture`).
    labels: Vec<super::join_capture::Label>,
}

/// What a gate's room grew to (`RoomGrow`): its check's new cap, and the live relations grown with it (their block,
/// their offset there, their rows mapped now), whose indexes' rows and sorts are mapped for those rows.
pub(in crate::code_rule_dsl) struct Grown {
    pub(in crate::code_rule_dsl) cap: usize,
    pub(in crate::code_rule_dsl) rels: Vec<(std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, u64, u32)>,
    /// A lattice head's key map grown with its rows (`Batch::lattice_tail`): its keys placed again in it by the
    /// program's tail before its fold reads it.
    pub(in crate::code_rule_dsl) maps: Vec<MapGrown>,
}

/// A lattice head's key map grown (`Grown::maps`): the head (`LatMap::grows`), its new map's offset in its block and
/// its places, and its old map's.
pub(in crate::code_rule_dsl) struct MapGrown {
    pub(in crate::code_rule_dsl) key: usize,
    pub(in crate::code_rule_dsl) at: u64,
    pub(in crate::code_rule_dsl) places: usize,
    pub(in crate::code_rule_dsl) old_at: u64,
    pub(in crate::code_rule_dsl) old_places: usize,
    /// The new map's host address and its slots' bytes: what its folds and dedups write (decision 0751).
    pub(in crate::code_rule_dsl) addr: usize,
    pub(in crate::code_rule_dsl) bytes: usize,
}

/// A gate's room's growth (`Batch::gate_rooms`), between its program's launches, once a round's rows passed it: its
/// relations' rows reserved further where they lie (`Ok(Some)`); `Ok(None)` where its rows are within it; an error
/// where its block has no more room (the program then stops there, as a gate stops it).
pub(in crate::code_rule_dsl) type RoomGrow = Box<dyn FnMut() -> Result<Option<Grown>, String>>;

/// A program's rooms mapped as its rows reach them (decision 0603's fewer reruns, on a device whose mapped pages are
/// real memory): its gates' growths, its live indexes, its levels' sorts of them, and the words of its parameters
/// that hold a reference its jobs reached (`Job::names`), each checked when the program is bound.
#[derive(Default)]
struct Rooms {
    gates: Vec<GateRoom>,
    live_ix: Vec<LiveIx>,
    sorts: Vec<SortRoom>,
    /// Each live fold's map (its head, `LatMap::grows`), its parameters (`LatParams`) at byte `.2` of `.1`.
    folds: Vec<(usize, Buffer, u64)>,
    /// Each dedup less a set head's map that grows (its head, `LatMap::grows`), its words (`Dedup`) at byte `.2` of
    /// `.1`: re-pointed at the map grown.
    dedups: Vec<(usize, Buffer, u64)>,
    /// The program's tail (`Batch::lattice_tail`): its first phase and each head's map growth's parameters.
    tail: Option<Tail>,
    /// A parameters buffer and a word's byte offset in it.
    relocs: Vec<(Buffer, u64)>,
}

/// A program's tail of its rooms' growth (`Batch::lattice_tail`), past its rounds: each lattice head's map grown (its
/// keys placed again), then a jump back to the phase after the gate that parked it. No phase reaches it but a park's
/// release.
struct Tail {
    first: u32,
    grows: Vec<(usize, Buffer, u64)>,
    /// Its round's end's `RoundP::next` (its parameters' buffer and the word's offset), which a park's release writes.
    jump: Option<(Buffer, u64)>,
}

/// A tail's round's end's `next` where it goes on to no phase: `ctl[7]`'s end once one is added (`round_one`).
const TAIL_END: u32 = u32::MAX - 1;

/// A gate's check of a room: its cap, a `u32` at byte `at` of `params`, and its growth.
struct GateRoom {
    params: Buffer,
    at: u64,
    grow: RoomGrow,
}

/// A live relation's index build (`queue_index`): its relation (its block, its offset there), its entry, its rows
/// as mapped, and its parameters (`IxParams`, whose first word is its rows at most) at byte `at` of `params`.
struct LiveIx {
    home: std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>,
    rel: u64,
    index: usize,
    params: Buffer,
    at: u64,
    rows: std::cell::Cell<u32>,
}

/// A level's sort of its indexes' keys whose live ones are mapped as reached: its four buffers reserved for every
/// index's rows at most, mapped for its other indexes' rows (`fixed`) and its live ones' as mapped (`live`, of
/// `Rooms::live_ix`).
struct SortRoom {
    reserved: Vec<std::sync::Arc<Reservation>>,
    /// Its histograms (`sort_hist_bytes` of its rows).
    hist: Option<std::sync::Arc<Reservation>>,
    fixed: usize,
    live: Vec<usize>,
}

impl Kit {
    /// Its gates' rooms grown, once a gate parked the program past one (decision 0603): each room's relations'
    /// rows reserved further (its growth's), its cap written again, its live indexes' rows given room for them and
    /// their sorts mapped for them, and every address the program holds into a block wrapped again re-pointed. False
    /// where none grew, or one could not (the program then stops there).
    fn grow_rooms(&mut self) -> Result<bool, Error> {
        type Rel = (std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, u64, u32);
        let mut grew: Vec<Rel> = Vec::new();
        let mut maps: Vec<MapGrown> = Vec::new();
        let mut changed = false;
        for g in &mut self.rooms.gates {
            match (g.grow)() {
                Ok(Some(to)) => {
                    changed = true;
                    let cap = u32::try_from(to.cap).unwrap_or(u32::MAX);
                    // SAFETY: the check's cap, a `u32` within the parameters buffer; no work of the program runs.
                    unsafe { g.params.contents().cast::<u8>().add(g.at as usize).cast::<u32>().write_unaligned(cap) };
                    grew.extend(to.rels);
                    maps.extend(to.maps);
                }
                Ok(None) => {}
                Err(why) => {
                    crate::code_rule_dsl::prof::count_named_args(format_args!("device.a gate's room not grown: {why}"), 1);
                    return Ok(false);
                }
            }
        }
        if !changed {
            return Ok(false);
        }
        // The live indexes' rows: room for the rows mapped, in their blocks (their buckets as they are).
        let mut moved: Vec<(std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, usize, usize)> = Vec::new();
        for ix in &self.rooms.live_ix {
            let Some(rows) = grew.iter().filter(|(f, at, _)| std::sync::Arc::ptr_eq(f, &ix.home) && *at == ix.rel).map(|g| g.2).max() else { continue };
            if rows <= ix.rows.get() {
                continue;
            }
            // SAFETY: the relation at `rel` of its block, which the program's index build of it reaches; no work of
            // the program runs.
            let r = unsafe { &*ix.home.block.ptr::<rerail_blocks::relation::Relation>(ix.rel as usize) };
            let old = ix.home.block.offset_of(r.indexes.as_slice()[ix.index].rows.as_ptr());
            // SAFETY: the entry is this program's live index, built by the device only, between launches.
            let Some(new) = (unsafe { r.grow_index_rows(&ix.home.block, ix.index, rows) }) else {
                crate::code_rule_dsl::prof::count_named("device.a live index's rows not grown: its block is full".into(), 1);
                return Ok(false);
            };
            // SAFETY: its parameters' first word (`IxParams::n`), within the buffer; no work of the program runs.
            unsafe { ix.params.contents().cast::<u8>().add(ix.at as usize).cast::<u32>().write_unaligned(rows) };
            ix.rows.set(rows);
            // Its rows where they now lie: what the program's index builds write from its next launch (decision 0751).
            self.writes.push((ix.home.block.base_ptr() as usize + new, rerail_blocks::relation::index_rows_bytes(rows as usize)));
            moved.push((ix.home.clone(), old, new));
        }
        // Each block grown wrapped again where it outgrew its wrap: what the program reaches of it re-pointed.
        let device = rerail_accel_gpu::gpu::join::device().map_err(|_| Error::BackendCapacity)?;
        let mut blocks: Vec<std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>> = Vec::new();
        for (f, _, _) in &grew {
            if !blocks.iter().any(|b| std::sync::Arc::ptr_eq(b, f)) {
                blocks.push(f.clone());
            }
        }
        for f in &blocks {
            // Its new wrap bound in its block's slot, and every wrap of it the program reaches it through (its jobs'
            // uses, wrapped when they were encoded) made the new one. Each is the block's pages from its first (one
            // block, one place: decision 0353), so every reference into it holds.
            let new = f.block.device_buffer(device).map_err(|_| Error::BackendCapacity)?;
            self.rebind(&new, |b| b.contents() == new.contents())?;
        }
        // The index builds' rows, where they moved in their blocks.
        for (f, old, new) in moved {
            let base = reference(&f.block.device_buffer(device).map_err(|_| Error::BackendCapacity)?)?;
            self.repoint(base + old as u64, base + new as u64);
        }
        // The levels' sorts of the live indexes, mapped for their rows.
        let mut remapped: Vec<(Buffer, u64, Buffer)> = Vec::new();
        for s in &self.rooms.sorts {
            let rows = s.fixed + s.live.iter().map(|&i| self.rooms.live_ix[i].rows.get() as usize).sum::<usize>();
            for (r, bytes) in s.reserved.iter().map(|r| (r, 4 * rows)).chain(s.hist.iter().map(|h| (h, sort_hist_bytes(rows)))) {
                let old = r.buffer();
                if !r.map(bytes).map_err(|_| Error::BackendCapacity)? {
                    return Ok(false);
                }
                let new = r.buffer();
                if !same(&old, &new) {
                    remapped.push((old, reserved_reference(r)?, new));
                }
            }
        }
        for (old, at, new) in remapped {
            self.rebind_at(at, &new, |b| same(b, &old))?;
        }
        // Each map grown, where it lies: what its folds and dedups write from the next launch (decision 0751).
        for m in &maps {
            self.writes.push((m.addr, m.bytes));
        }
        self.maps_grown = !maps.is_empty();
        if self.maps_grown {
            let tail = self.rooms.tail.as_ref().expect("a program whose maps grow has a tail");
            // Each head's growth: its new map and its old, or none (`omask` all ones) where its map did not grow. Two
            // gates of a park may each grow it: its last map the new one, its keys those of the map it had (the
            // first growth's old: the maps between them hold none until this tail runs).
            for (key, params, at) in &tail.grows {
                let first = maps.iter().filter(|m| m.key == *key).min_by_key(|m| m.old_places).map(|m| (m.old_at, m.old_places));
                let g = maps.iter().filter(|m| m.key == *key).max_by_key(|m| m.places).map(|m| MapGrown { key: m.key, at: m.at, places: m.places, addr: m.addr, bytes: m.bytes, old_at: first.expect("its first growth").0, old_places: first.expect("its first growth").1 });
                // SAFETY: the growth's `LatParams`, within its parameters buffer; no work of the program runs.
                unsafe {
                    let b = params.contents().cast::<u8>().add(*at as usize);
                    match g {
                        Some(g) => {
                            // Its two phases' threads (`lat_tail`): the new map's places.
                            b.add(std::mem::offset_of!(LatParams, n)).cast::<u32>().write_unaligned(g.places as u32);
                            b.add(std::mem::offset_of!(LatParams, hmask)).cast::<u32>().write_unaligned((g.places - 1) as u32);
                            b.add(std::mem::offset_of!(LatParams, omask)).cast::<u32>().write_unaligned((g.old_places - 1) as u32);
                            b.add(std::mem::offset_of!(LatParams, h_at)).cast::<u64>().write_unaligned(g.at);
                            b.add(std::mem::offset_of!(LatParams, h0_at)).cast::<u64>().write_unaligned(g.old_at);
                        }
                        None => {
                            b.add(std::mem::offset_of!(LatParams, n)).cast::<u32>().write_unaligned(0);
                            b.add(std::mem::offset_of!(LatParams, omask)).cast::<u32>().write_unaligned(u32::MAX);
                        }
                    }
                }
            }
            // Each dedup less a set head's map grown: its map's mask (word 24) and place (words 30, 31) the new one's.
            for (key, params, at) in &self.rooms.dedups {
                let Some(g) = maps.iter().filter(|m| m.key == *key).max_by_key(|m| m.places) else { continue };
                // SAFETY: the dedup's words (`Dedup`, 32 `u32`s), within its parameters buffer; no work of the program runs.
                unsafe {
                    let b = params.contents().cast::<u8>().add(*at as usize);
                    b.add(4 * 24).cast::<u32>().write_unaligned((g.places - 1) as u32);
                    b.add(4 * 30).cast::<u64>().write_unaligned(g.at);
                }
            }
            // Each fold of a head grown: its map the new one.
            for (key, params, at) in &self.rooms.folds {
                let Some(g) = maps.iter().filter(|m| m.key == *key).max_by_key(|m| m.places) else { continue };
                // SAFETY: the fold's `LatParams`, within its parameters buffer; no work of the program runs.
                unsafe {
                    let b = params.contents().cast::<u8>().add(*at as usize);
                    b.add(std::mem::offset_of!(LatParams, hmask)).cast::<u32>().write_unaligned((g.places - 1) as u32);
                    b.add(std::mem::offset_of!(LatParams, h_at)).cast::<u64>().write_unaligned(g.at);
                }
            }
        }
        Ok(true)
    }

    /// A park's release once its rooms grew (`grow_rooms`), the gate's phase `p` parked: its `ctl[9]` (bit 29, the
    /// phase whose next the chain's start takes), and where a lattice head's map grew, the jump into the program's
    /// tail first (`ctl[7]`: its first phase and one), whose round's end jumps on to the phase after `p` (its
    /// `RoundP::next`, written here; past the walk's phases, the end). Its growth is this park's alone: a later park
    /// (an arena's remap) runs no tail, which would empty the map and place again the keys of the one this growth
    /// replaced.
    fn release(&mut self, p: u32) -> (u32, Option<u32>) {
        match (&self.rooms.tail, std::mem::take(&mut self.maps_grown)) {
            (Some(t), true) => {
                let after = if p + 1 < self.end { p + 1 } else { TAIL_END };
                if let Some((b, at)) = &t.jump {
                    // SAFETY: the jump's `RoundP::next`, within its parameters buffer; no work of the program runs.
                    unsafe { b.contents().cast::<u8>().add(*at as usize).cast::<u32>().write_unaligned(after) };
                }
                (0x2000_0000 | p, Some(t.first + 1))
            }
            _ => (0x2000_0000 | p, None),
        }
    }

    /// A block the program reaches now `new` (the same memory wrapped again: a block grown): bound in its block's slot
    /// (decision 0749: no record holds an address, so none changes), and its uses that `was` names made `new`.
    fn rebind(&mut self, new: &Buffer, was: impl Fn(&Buffer) -> bool) -> Result<(), Error> {
        self.rebind_at(reference(new)?, new, was)
    }

    /// `rebind`, `new`'s first byte's reference `at` (a reservation the host cannot read: a sort's room mapped further).
    fn rebind_at(&mut self, at: u64, new: &Buffer, was: impl Fn(&Buffer) -> bool) -> Result<(), Error> {
        self.binds.rewrap(at, new)?;
        for (b, _) in &mut self.uses {
            if was(b) {
                *b = new.clone();
            }
        }
        Ok(())
    }

    /// Its jobs' descriptors' references `from` written `to` (a live index's rows moved in its block).
    fn repoint(&mut self, from: u64, to: u64) {
        let n = self.descs.buffer.length() as usize / std::mem::size_of::<JobDesc>();
        let descs = self.descs.buffer.contents().cast::<u8>();
        let words = (0..std::mem::offset_of!(JobDesc, at)).step_by(8).chain((std::mem::offset_of!(JobDesc, rf)..std::mem::size_of::<JobDesc>()).step_by(8));
        for i in 0..n {
            for o in words.clone() {
                // SAFETY: a reference of descriptor `i`'s; no work of the program runs.
                unsafe {
                    let w = descs.add(i * std::mem::size_of::<JobDesc>() + o).cast::<u64>();
                    if w.read_unaligned() == from {
                        w.write_unaligned(to);
                    }
                }
            }
        }
    }
}

/// A level sort's histograms' bytes for `rows` keys: a tile's 256 counts, and one.
fn sort_hist_bytes(rows: usize) -> usize {
    4 * (256 * rows.div_ceil(SORT_TILE).max(1) + 1)
}

/// The radix sort's tile (`UKL_RADIX_TILE`): a group's rows of a pass.
const SORT_TILE: usize = 1024;
/// `join_stages.uglykl`'s `IX_LIVE`: an index's rows its relation's length on the device.
const IX_LIVE: u32 = 0x8000_0000;
/// The scan's tile (`UKL_SCAN_TILE`): a group's values.
const SCAN_TILE: usize = 1024;

// What a program's item runs (`join_stages.uglykl`'s `PK_*`).
const PK_COPY: u32 = 1;
const PK_IX_KEY: u32 = 2;
const PK_RADIX_HIST: u32 = 3;
const PK_RADIX_SCATTER: u32 = 4;
/// A sorted dedup's keys (t58 increment A, `dedup_key_one`).
const PK_DEDUP_KEY: u32 = 32;
/// A held map's dedup read behind its held filter (`LatMap::filtered`): its words' `sorted` bit 8, past its codec (the
/// kernels' `DEDUP_FILTERED`).
const DEDUP_FILTERED: u32 = 1 << 8;
const PK_SET_PLACE: u32 = 33;
/// A scan's candidates found once (`scan_prep_one`), before its level's size script.
const PK_SCAN_PREP: u32 = 34;

/// `HeadKeyP`'s level's keys and its passes' parity (its size script's, `flush`'s).
const HK_TOTAL: WordAt = WordAt::word(68);
const HK_ODD: WordAt = WordAt::word(69);

/// The bits that rank `n` sorted dedups in one wide sort (`Batch::flush`): none for one.
/// A job's phases (`JobKind::phase`): copies, indexes, the rest.
const PHASES: u8 = 3;

/// The memory buffers reach (`contents`), each with a wrap it is reached through: `None` where it is reached through
/// two that are not one mapping (`one_wrap`; `Batch::reached_otherwise`). `seen`: a program's uses noted so far.
#[derive(Default)]
struct Wraps {
    by: rustc_hash::FxHashMap<usize, Option<Buffer>>,
    seen: usize,
}

impl Wraps {
    fn note(&mut self, b: &Buffer) {
        let e = self.by.entry(b.contents() as usize).or_insert_with(|| Some(b.clone()));
        if e.as_ref().is_some_and(|u| !one_wrap(u, b)) {
            *e = None;
        }
    }

    /// Whether `b`'s memory is reached through another wrap than `b`.
    fn other_than(&self, b: &Buffer) -> bool {
        self.by.get(&(b.contents() as usize)).is_some_and(|e| e.as_ref().is_none_or(|u| !one_wrap(u, b)))
    }
}

/// A level's queued jobs (`Batch::queue`) by what they reach: per phase, the tables they write (each with the jobs
/// that do) and read; the tables index jobs read; the sorted dedups' count and widest key; the memory they reach.
#[derive(Default)]
struct Queued {
    writes: [rustc_hash::FxHashMap<u64, Vec<u32>>; PHASES as usize],
    reads: [rustc_hash::FxHashSet<u64>; PHASES as usize],
    index_reads: rustc_hash::FxHashSet<u64>,
    indexes: usize,
    wide: usize,
    wide_bits: u32,
    wraps: Wraps,
}

impl Queued {
    /// Job `job`, the level's `i`th.
    fn add(&mut self, i: usize, job: &Job) -> Result<(), Error> {
        let p = job.kind.phase() as usize;
        for &a in &job.writes {
            self.writes[p].entry(a).or_default().push(i as u32);
        }
        self.reads[p].extend(job.reads.iter().copied());
        if job.kind == JobKind::Index {
            self.indexes += 1;
            self.index_reads.extend(job.reads.iter().copied());
        }
        if job.wide > 0 {
            self.wide += 1;
            self.wide_bits = self.wide_bits.max(job.key_bits);
        }
        for (b, _) in &job.uses {
            self.wraps.note(b);
        }
        Ok(())
    }
}

fn rank_bits(n: usize) -> u32 {
    usize::BITS - n.saturating_sub(1).leading_zeros()
}

/// A sorted dedup's key (t58 increment A, `join_stages.uglykl`'s `HeadKeyP`): each part, most significant first
/// (column of the dedup's `cols`, bits, least); an order is by value, with no tag (decision 0187 P1).
/// `presorted`: its rows come in its order already (one rule's, sorted by its run's dedup), so its level sorts no
/// keys where every sorted dedup of it says so.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::code_rule_dsl) struct SortKey {
    pub parts: Vec<(u32, u32, i64)>,
    pub bits: u32,
    pub presorted: bool,
}

impl SortKey {
    /// Its parts' bits: a row's index among every row its bounds allow (`HeldBits`).
    pub(in crate::code_rule_dsl) fn index_bits(&self) -> u32 {
        self.bits
    }

    /// `HeadKeyP`'s words: a reserved word (0: where a tag's flag was, kept for the layout), its parts, its rank's
    /// shift and its rank (its level's, `flush`); each part its column, bits, least's words.
    fn words(&self) -> [u32; 72] {
        let mut w = [0u32; 72];
        w[1] = self.parts.len() as u32;
        for (i, &(c, bits, lo)) in self.parts.iter().enumerate() {
            w[4 + 4 * i..8 + 4 * i].copy_from_slice(&[c, bits, lo as u64 as u32, (lo as u64 >> 32) as u32]);
        }
        w
    }
}

/// The largest held bitmap's index bits (`HeldBits`): 2^24 rows, 2 MB (`dedup::BITMAP_BITS_MAX`, the classes' too).
pub(in crate::code_rule_dsl) const HELD_BITS_MAX: u32 = rerail_join_classes::dedup::BITMAP_BITS_MAX;

/// A recursive set head's rows as a bitmap of every row its key's bounds allow (t58 increment A), in its relation's
/// block: a row's bit at its key's index bits (`SortKey::index_bits`, its parts less their least, end to end). Made
/// from its relation's rows at a program's start (`Batch::set_bits`); a sorted dedup less it (`dedup_sorted`) keeps a
/// row whose bit is clear and sets it.
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) struct HeldBits<'a> {
    pub(in crate::code_rule_dsl) home: &'a std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>,
    /// Its first word's byte offset in its block, and its words (`2^bits / 32`, at least one).
    pub(in crate::code_rule_dsl) at: usize,
    pub(in crate::code_rule_dsl) bits: u32,
    /// Its head's dedup statistics (`Words::stats`; no held filter: the bitmap is exact).
    pub(in crate::code_rule_dsl) stats: Option<&'a Words>,
}

impl HeldBits<'_> {
    /// The words of a bitmap of `bits` index bits.
    pub(in crate::code_rule_dsl) fn words_for(bits: u32) -> usize {
        ((1usize << bits) / 32).max(1)
    }
}
const PK_IX_PLACE: u32 = 5;
const PK_DEDUP_CLEAR: u32 = 6;
const PK_DEDUP_CLAIM: u32 = 7;
const PK_MAP: u32 = 8;
const PK_STAGE_COUNT: u32 = 9;
const PK_SCAN_COUNT: u32 = 10;
const PK_WITNESS_COUNT: u32 = 11;
const PK_ROW_TEXT: u32 = 12;
const PK_DEDUP_MARK: u32 = 13;
const PK_SCAN_SUMS: u32 = 14;
const PK_SCAN_TILES: u32 = 15;
const PK_STAGE_SCATTER: u32 = 16;
const PK_SCAN_SCATTER: u32 = 17;
const PK_ROW_SCATTER: u32 = 18;
const PK_DEDUP_SCATTER: u32 = 19;
const PK_LAT_HCLEAR: u32 = 20;
const PK_LAT_REHASH: u32 = 21;
const PK_LAT_CLEAR: u32 = 22;
const PK_LAT_CLAIM: u32 = 23;
const PK_LAT_BEST: u32 = 24;
const PK_LAT_MERGE: u32 = 25;
const PK_SUM: u32 = 26;
const PK_GATE: u32 = 27;
const PK_ROUND: u32 = 28;
const PK_SIZE: u32 = 29;
const PK_IX_OFFS: u32 = 30;
const PK_IX_MARK: u32 = 31;
/// The phases whose items are their jobs' rows' (`Job::rows_word`): each kernel's threads past its rows do nothing.
/// Not a row's text (its SIMD groups stride its rows), an index (its sort is of every key), a clear, a fold's map or
/// places, a scan's or a sort's tiles.
const ROWS_ITEMS: [u32; 18] = [PK_SET_PLACE, PK_COPY, PK_MAP, PK_DEDUP_KEY, PK_DEDUP_CLAIM, PK_STAGE_COUNT, PK_SCAN_COUNT, PK_WITNESS_COUNT, PK_DEDUP_MARK, PK_STAGE_SCATTER, PK_SCAN_SCATTER,
                               PK_ROW_SCATTER, PK_DEDUP_SCATTER, PK_LAT_CLAIM, PK_LAT_BEST, PK_IX_KEY, PK_IX_PLACE, PK_IX_MARK];

/// Each phase's word saying it is quiet (1): it writes none of the count words the phases that can follow it are
/// sized by (`Seg::count`), so where plain data is not shared within a dispatch its last group sees every count the
/// next phase needs and finishes it in place (`join_stages`' `phase_quiet`). Its followers: the phase after it, and
/// past it each a count of none passes over (every segment `SEG_EMPTY`). Its writes: its scatters' counts
/// (`scatter_words`, a job's by its descriptor); a phase of a gate, a sum, a round, a size script, a scan's
/// candidates, a set's places or a lattice fold's is never quiet (their ops, claims and words are not
/// followed here). Measured, that costs nothing: each such phase that ran more than one group was followed by one a
/// sharing finisher runs inline, which needs the dispatch's end here anyway.
fn quiet_phases(phases: &[[u32; 4]], items: &[[u32; 4]], segs: &[SegAt], scatter_words: &[Vec<u64>]) -> Vec<u32> {
    let counts = |q: usize| segs[phases[q][2] as usize..(phases[q][2] + phases[q][3]) as usize].iter().filter(|g| g.per & !SEG_EMPTY != 0).map(|g| g.count);
    let passed_over = |q: usize| phases[q][3] != 0 && segs[phases[q][2] as usize..(phases[q][2] + phases[q][3]) as usize].iter().all(|g| g.per & SEG_EMPTY != 0);
    (0..phases.len())
        .map(|p| {
            let mut read = std::collections::HashSet::new();
            let mut q = p + 1;
            while q < phases.len() {
                read.extend(counts(q));
                if !passed_over(q) {
                    break;
                }
                q += 1;
            }
            let quiet = items[phases[p][0] as usize..(phases[p][0] + phases[p][1]) as usize].iter().all(|it| {
                let (kind, which) = (it[0] >> 24, (it[0] & 0xff_ffff) as usize);
                match kind {
                    PK_GATE | PK_SUM | PK_ROUND | PK_SIZE | PK_SCAN_PREP | PK_SET_PLACE => false,
                    PK_LAT_HCLEAR | PK_LAT_REHASH | PK_LAT_CLEAR | PK_LAT_CLAIM | PK_LAT_BEST | PK_LAT_MERGE => false,
                    PK_STAGE_SCATTER | PK_SCAN_SCATTER | PK_ROW_SCATTER | PK_DEDUP_SCATTER => scatter_words.get(which).is_some_and(|w| w.iter().all(|w| !read.contains(w))),
                    _ => true,
                }
            });
            u32::from(quiet)
        })
        .collect()
}

/// A job's items in a phase as many as a count on the device needs (`join_stages`' `Seg`).
#[repr(C)]
#[derive(Clone, Copy)]
struct SegAt {
    count: u64,
    first: u32,
    items: u32,
    per: u32,
    plus: u32,
}

const _: () = assert!(std::mem::size_of::<SegAt>() == 24);

/// A segment whose count of none starts no group (`join_stages`' `SEG_EMPTY`, decision 0647): its `per`'s top bit.
const SEG_EMPTY: u32 = 1 << 31;

/// A batch's program (decision 0603): the levels flushed since its last launch, as phases of items (`Item`: a group
/// of a job's, a scan level's or a sort pass's work), each phase a dispatch of `join_run`, its groups as the phase
/// before it set them, a chain of them a launch (decision 0674). A phase reads what the phases before it wrote.
#[derive(Default)]
struct Program {
    /// The memory its uses reach, with the address it reaches each through (`Batch::reached_otherwise`).
    wraps: Wraps,
    /// The blocks its jobs reach, its queued jobs' too, by descriptor (`Batch::queue`): with its own buffers' (`OWN_BLOCKS`),
    /// what its launch binds (decision 0749).
    blocks: rustc_hash::FxHashSet<u32>,
    /// It goes on from a program before it (`Batch::cut`, or an index that one builds): its jobs read what that one's
    /// wrote, so it runs once that one is whole (`Batch::held`).
    continues: bool,
    descs: Vec<JobDesc>,
    items: Vec<[u32; 4]>,
    /// Each phase's first item, its items, its first segment and its segments.
    phases: Vec<[u32; 4]>,
    /// The phases' segments (`SegAt`): a job's items as many as its rows need.
    segs: Vec<SegAt>,
    scans: Vec<ScanAt>,
    sorts: Vec<SortPass>,
    /// Its levels' size scripts (`size_one`), their ops end to end; the bytes of the arena they claim; its top's word
    /// (made with the first script, emptied at each round's end).
    script: Vec<OpAt>,
    arena: usize,
    top: Option<std::rc::Rc<Words>>,
    /// The tables its size scripts place (their places, given its arena when it launches).
    made: Vec<std::rc::Rc<Place>>,
    /// Segments whose counts are words a size script writes (a scan level's), named late.
    seg_late: Vec<(usize, Late)>,
    /// Each job's count words its scatter writes (`totals[out_slot]`, its stage's, its witness's write's, its dedup's),
    /// by its descriptor: what `quiet_phases` finds a phase's scatters write.
    scatter_words: Vec<Vec<u64>>,
    /// The view format its jobs read (0: several); none read a view.
    format: Option<u32>,
    levels: u32,
    /// What its jobs reach by address, each with whether they write it.
    uses: Vec<(Buffer, bool)>,
    /// What its levels' passes made resident as its jobs joined it (a view's tapes, a has axis's set): bound in its
    /// table of bases (decision 0737) though the pass that held them was cut.
    resident: Vec<Buffer>,
    /// Its levels' own buffers: parameter blocks, the jobs' own, the scans' sums, the sorts'.
    hold: Vec<Held>,
    /// Its jobs' scratch words (`Batch::scratch`), held to its launch as `hold` is.
    hold_words: Vec<Words>,
    /// Those of its buffers the host cannot read (a sort's rooms reserved for the device alone, `reserve`): no host
    /// address finds their block, so each is bound by its reservation's own descriptor (`DeviceOnly`).
    device_only: Vec<DeviceOnly>,
    /// Its levels' sorts' reserved rooms (`SortRoom`), by role (the two pairs' four buffers, then the histograms), with
    /// the bytes each reserves: one set for every level whose bound fits it. A level's sort is its own phases' scratch
    /// (its keys and places read by its index's offsets, marks and places, which end before the next level's phases
    /// begin), so the levels take turns in the same memory, and a program binds five blocks for its sorts, not five a
    /// level (decision 0749: a launch binds the blocks it reaches).
    sort_rooms: [Option<(usize, std::sync::Arc<Reservation>)>; 5],
    /// The views' directories its jobs read, by reference: each one's homes' blocks are bound with its own
    /// (`Binds::new`).
    dirs: Vec<u64>,
    /// Its rooms mapped as its rows reach them (`Kit::rooms`).
    rooms: Rooms,
    /// Its runs, where its batch captures (`Batch::label`).
    labels: Vec<super::join_capture::Label>,
    /// What its jobs write in blocks others write too (an index's room, a relation's rows and their counts, a key
    /// map's slots, a bitmap's words, the store's kept cache), each its bytes (address, length): declared on each
    /// submission it launches in (`Fence::writes_range`), so a device keeping its own copy writes back those and
    /// nothing else of a block (decision 0751). The blocks are held by its binds.
    writes: Vec<(usize, usize)>,
    /// The relations its jobs write rows of (`Batch::writes`), by their descriptors' addresses: their rows' chunks and
    /// counts declared at each launch (`Kit::declare`). Each held by the batch's `written`.
    rel_writes: Vec<usize>,
}

impl Program {
    /// Its arena's top (`size_one`'s claims), its address: made at its first use.
    fn top(&mut self) -> Result<u64, Error> {
        if self.top.is_none() {
            // Its top, its room and what a parked script wanted, in units (`size_one`'s claim).
            self.top = Some(std::rc::Rc::new(Words::zeroed(3)?));
        }
        self.top.as_ref().expect("made").reference()
    }

    fn op(&mut self, o: OpAt) {
        self.script.push(o);
    }

    /// A phase of `items` (`(kind, which, group)`), after the ones before; none for no items.
    fn phase(&mut self, items: Vec<(u32, u32, u32)>) {
        self.phase_of(items, Vec::new());
    }

    /// `phase`, with segments of its items (`SegAt`, their firsts its own): pushed as many as their counts need.
    fn phase_of(&mut self, items: Vec<(u32, u32, u32)>, segs: Vec<SegAt>) {
        if items.is_empty() {
            return;
        }
        let p = self.phases.len() as u32;
        let base = self.items.len() as u32;
        let s0 = self.segs.len() as u32;
        self.phases.push([base, items.len() as u32, s0, segs.len() as u32]);
        // Each item with its segment and one (0: none), which it strides its job's rows by.
        let mut seg_of = vec![0u32; items.len()];
        for (k, g) in segs.iter().enumerate() {
            seg_of[g.first as usize..(g.first + g.items) as usize].fill(s0 + k as u32 + 1);
        }
        self.segs.extend(segs.into_iter().map(|g| SegAt { first: base + g.first, ..g }));
        self.items.extend(items.into_iter().zip(seg_of).map(|((kind, which, group), seg)| [kind << 24 | which, group, p, seg]));
    }

    /// A level's counts' scan, its sizes its size script's (decision 0603 step 5, `level_sizes`): three levels (its
    /// values, its tiles' sums, theirs: one tile of at most `SCAN_TILE` sums, as the arena holds at most 2^30 words),
    /// each level's values, sums and count set by the script, its tiles' items as many as its count needs, each
    /// striding its tiles past those encoded (as many as `n`'s, the values guessed). Its first level.
    fn scan_sized(&mut self, n: usize) -> usize {
        let first = self.scan_levels_sized(ScanData::Script, n);
        self.scan_sized_phases(first, n);
        first
    }

    /// `scan_sized`'s levels, its values at `data` (the arena's: `Script`), with no phases: its first.
    fn scan_levels_sized(&mut self, data: ScanData, n: usize) -> usize {
        let first = self.scans.len();
        let t0 = n.div_ceil(SCAN_TILE).max(1);
        let t1 = t0.div_ceil(SCAN_TILE).max(1);
        for (k, m) in [(0, n), (1, t0), (2, t1)] {
            self.scans.push(ScanAt { data: if k == 0 { data } else { ScanData::Script }, sums: (k < 2).then_some(ScanData::Script), n: m as u32, offsets: k < 2, sized: k == 0 });
        }
        first
    }

    /// The phases of a scan whose levels are `scan_levels_sized`'s from `first`, `n` values guessed (decision 0647):
    /// its first level's tiles' sums, its second level's tiles' sums, its third level scanned, its second's tiles,
    /// its first's. Each pass's groups are a count its size script set. Where the first level's tiles are 1,024 at
    /// most (`size_scan`), the second and third levels' counts are none and their three passes start no group, its
    /// first level's tiles adding the sums before them themselves; where it is one tile, its sums' pass starts none.
    fn scan_sized_phases(&mut self, first: usize, n: usize) {
        let t0 = n.div_ceil(SCAN_TILE).max(1);
        let t1 = t0.div_ceil(SCAN_TILE).max(1);
        let (n_word, summed) = (word_at!(ScanLevel, w.n), word_at!(ScanLevel, w.summed));
        let pass = |p: &mut Program, kind: u32, level: usize, items: usize, word: WordAt, per: u32| {
            p.phase_of((0..items).map(|g| (kind, (first + level) as u32, g as u32)).collect(), vec![SegAt { count: 0, first: 0, items: items as u32, per, plus: 0 }]);
            p.seg_late.push((p.segs.len() - 1, Late::Scan(first + level, word)));
        };
        let tile = SCAN_TILE as u32;
        pass(self, PK_SCAN_SUMS, 0, t0, summed, 1 | SEG_EMPTY);
        pass(self, PK_SCAN_SUMS, 1, t1, n_word, tile | SEG_EMPTY);
        pass(self, PK_SCAN_TILES, 2, 1, n_word, tile | SEG_EMPTY);
        pass(self, PK_SCAN_TILES, 1, t1, n_word, tile | SEG_EMPTY);
        // Its first level's tiles at least one: the total, after its values, of none.
        pass(self, PK_SCAN_TILES, 0, t0, n_word, tile);
    }

    /// An exclusive scan of the `n` values at `data` in place, with their total after them, as phases: each level's
    /// tiles' sums up to a level of one tile, that tile scanned, then each level's tiles from their offsets
    /// (`ukl/scan.h`'s plan, its passes `ukl/body/scan_tile.h`'s).
    fn scan(&mut self, data: ScanData, n: usize) -> Result<(), Error> {
        let mut levels: Vec<(ScanData, usize, Option<(u64, usize)>)> = Vec::new();
        let (mut d, mut m) = (data, n);
        loop {
            let tiles = m.div_ceil(SCAN_TILE).max(1);
            if tiles == 1 {
                levels.push((d, m, None));
                break;
            }
            let sums = Held::new(4 * (tiles + 1))?;
            let sa = reference(&sums.buffer)?;
            self.hold.push(sums);
            levels.push((d, m, Some((sa, tiles))));
            (d, m) = (ScanData::At(sa), tiles);
        }
        let mut at = Vec::with_capacity(levels.len());
        for &(d, m, sums) in &levels {
            at.push(self.scans.len() as u32);
            self.scans.push(ScanAt { data: d, sums: sums.map(|s| ScanData::At(s.0)), n: m as u32, offsets: sums.is_some(), sized: false });
        }
        for (k, &(_, _, sums)) in levels.iter().enumerate() {
            if let Some((_, tiles)) = sums {
                self.phase((0..tiles).map(|g| (PK_SCAN_SUMS, at[k], g as u32)).collect());
            }
        }
        for (k, &(_, _, sums)) in levels.iter().enumerate().rev() {
            let tiles = sums.map_or(1, |s| s.1);
            self.phase((0..tiles).map(|g| (PK_SCAN_TILES, at[k], g as u32)).collect());
        }
        Ok(())
    }
}

/// Where a scan level's values lie: where its level's size script claimed them (a level's counts), or at an address.
#[derive(Clone, Copy)]
enum ScanData {
    Script,
    At(u64),
}

impl Late {
    /// Its address, the program's buffers at `da` (descriptors), `sa` (scan levels), `xa` (sort passes) and `ca` (the
    /// arena).
    fn at(self, da: u64, sa: u64, xa: u64, ca: u64) -> u64 {
        match self {
            Late::Zero => 0,
            Late::Abs(a) => a,
            Late::Desc(i, o) => da + (std::mem::size_of::<JobDesc>() * i) as u64 + o.0,
            Late::Scan(i, o) => sa + (std::mem::size_of::<ScanLevel>() * i) as u64 + o.0,
            Late::Sort(i, o) => xa + (std::mem::size_of::<SortPass>() * i) as u64 + o.0,
            Late::Arena(o) => ca + o,
            Late::Pending(..) => unreachable!("a scan's word named before its scan was made"),
        }
    }
}

/// An address a size script names, known when its program launches (`run_program`): none, an address, a job's
/// descriptor's word, a scan level's, the arena's.
#[derive(Clone, Copy)]
enum Late {
    Zero,
    Abs(u64),
    /// A word of job `.0`'s descriptor (`word_at!`).
    Desc(usize, WordAt),
    /// A word of scan level `.0` (`word_at!`).
    Scan(usize, WordAt),
    /// A word of sort pass `.0` (`word_at!`).
    Sort(usize, WordAt),
    Arena(u64),
    /// A word of the level's scan's level `.0` (`Scan` once the scan is made).
    Pending(usize, WordAt),
}

/// A size script's op as it is built (`size_one`'s `SizeOp`, its addresses late).
#[derive(Clone, Copy)]
struct OpAt {
    w: Late,
    c: Late,
    op: u32,
    k: u32,
    x: u32,
    y: u32,
}

impl OpAt {
    fn of(op: u32, k: u32, x: u32, y: u32) -> OpAt {
        OpAt { w: Late::Zero, c: Late::Zero, op, k, x, y }
    }
    fn w(self, w: Late) -> OpAt {
        OpAt { w, ..self }
    }
    fn c(self, c: Late) -> OpAt {
        OpAt { c, ..self }
    }
}

/// `join_stages.uglykl`'s `SizeOp`, byte for byte.
#[repr(C)]
#[derive(Clone, Copy)]
struct SizeOp {
    w: u64,
    c: u64,
    op: u32,
    k: u32,
    x: u32,
    y: u32,
}

const _: () = assert!(std::mem::size_of::<SizeOp>() == 32);

// `size_one`'s ops.
const SZ_LOAD: u32 = 0;
const SZ_CONST: u32 = 2;
const SZ_ADD: u32 = 3;
const SZ_SUB: u32 = 4;
const SZ_MUL: u32 = 5;
const SZ_DIVUP: u32 = 6;
const SZ_MIN: u32 = 7;
const SZ_MAX: u32 = 8;
const SZ_CLAIM: u32 = 9;
const SZ_PUT32: u32 = 11;
const SZ_LOADX: u32 = 12;
const SZ_POW2: u32 = 13;
/// A register no op writes: 0.
const ZERO: u32 = 15;
/// A program's arena at most: its counts' words and its placed tables' 8-byte values are offsets of 32 bits.
const ARENA_MAX: usize = 4 << 30;

/// A program's scan level, as it is built: its values, its tiles' sums (none for one tile), whether they offset it.
struct ScanAt {
    data: ScanData,
    sums: Option<ScanData>,
    n: u32,
    offsets: bool,
    /// The first of a sized scan's three levels (`scan_levels_sized`): where the level after it is empty, each of its
    /// tiles adds the tiles' sums before it itself (`ScanWords::offsets` bit 2, decision 0647).
    sized: bool,
}

/// `join_stages.uglykl`'s `ScanLevel`, byte for byte.
#[repr(C)]
#[derive(Clone, Copy)]
struct ScanLevel {
    data: u64,
    sums: u64,
    w: ScanWords,
}

/// `join_stages.uglykl`'s `ScanWords`, byte for byte: a word record (its `UKL_WORD_RECORD`).
#[repr(C)]
#[derive(Clone, Copy)]
struct ScanWords {
    n: u32,
    offsets: u32,
    /// Its values' and its sums' first words past `data` and `sums` (a size script's).
    at: u32,
    sums_at: u32,
    /// A sized scan's first level's tiles whose sums its sums' pass writes: none for one tile (decision 0647).
    summed: u32,
    pad: u32,
}

const _: () = assert!(std::mem::size_of::<ScanLevel>() == 40);

/// `join_stages.uglykl`'s `SortPass`, byte for byte.
#[repr(C)]
#[derive(Clone, Copy)]
struct SortPass {
    keys: u64,
    values: u64,
    hist: u64,
    out_keys: u64,
    out_values: u64,
    w: SortWords,
    pad2: u64,
}

/// `join_stages.uglykl`'s `SortWords`, byte for byte: a word record (its `UKL_WORD_RECORD`). Its keys and tiles are
/// its level's size script's (decision 0603 step 5e).
#[repr(C)]
#[derive(Clone, Copy)]
struct SortWords {
    n: u32,
    shift: u32,
    tiles: u32,
    /// Its keys are 64 bits (the level's wide sort, a sorted dedup's: t58 increment A), else 32.
    wide: u32,
}

const _: () = assert!(std::mem::size_of::<SortPass>() == 64);

/// A program launched (`Batch::run_program`, decision 0674): its control words (`join_run`'s `ctl`, shared with the
/// builders whose indexes it builds: `Built`), and its last phase before its tail (`last`) of its `phases`, with that
/// phase's items (`items`), by which its finish checks it whole.
struct Ran {
    ctl: std::sync::Arc<Words>,
    last: usize,
    phases: usize,
    items: u32,
    /// Its launch's chain's dispatches past its start (`ProgP::dispatches`): the kit's, or on a device that
    /// re-dispatches its indirect launches (each, an empty one too, a launch of every group the device holds: Apple's
    /// OpenCL 1.2), `Kit::start` at first and twice the last at each launch again that its chain's end took, up to
    /// the kit's. There a dispatch past the chain's end is not free, and a short chain's launch of `PROGRAM_DISPATCHES`
    /// cost a second; elsewhere (Metal's, CUDA's device-side enqueue, WebGPU's indirect dispatch) it is, and the kit's
    /// are encoded. 0 before its first launch.
    chain: u32,
    kit: Kit,
    /// What its jobs reach, held from its launch until it is dropped, its work done (decision 0491 step 2): the
    /// submission that held them since they were queued (`Pass::hold_for_later`) is committed before its first chain,
    /// and its next chains are launched once the submissions before them completed, so what their holders dropped
    /// meanwhile (a stage's parameters, a table's lease) would go back to its pool while a chain still reads it. A
    /// fence never committed ends its uses when dropped.
    holds: std::sync::Arc<rerail_blocks::ledger::Fence>,
    /// Its launch as captured (`join_capture`), finished once its work is done (`programs_done`).
    capture: Option<super::join_capture::Pending>,
}

impl Ran {
    /// What tells whether it built its builders' indexes (`Built`).
    fn built(&self) -> Built {
        Built { ctl: self.ctl.clone(), last: self.last, phases: self.phases, items: self.items }
    }

    /// Its parked item (a size script's, `ctl[9]`) put back (`ctl[2]`: the next chain's start runs it alone), and its
    /// park flag cleared.
    fn put_back(&self) {
        self.ctl.set(2, self.ctl.get(9));
        self.ctl.set(9, 0);
        self.ctl.set(6, self.ctl.get(6) & !32);
    }
}

/// A chain's dispatches past its start at least (decisions 0603 point 5, 0674): a program of few phases still runs
/// the rounds of a few phases a launch. A launch's GPU time is its dispatches', whatever its rules and rounds, and the
/// host launches it again while phases are left.
pub(in crate::code_rule_dsl) const PROGRAM_BUDGET: u32 = 16;

/// A chain's dispatches past its start at most: its encoding's host time and its GPU time bounded.
const PROGRAM_DISPATCHES: u32 = 1024;

/// Whether a recursive component's rooms are mapped as its rounds reach them (decision 0603's fewer reruns, its gate's
/// rooms: `Batch::gate_rooms`): where a mapped page is real memory (`rerail_device::device::map_commits`), its rows
/// past its rows now and twice a round's (0); a test build's `RERAIL_ROOMS_MAPPED=N` maps them on any device, `N`
/// rows past its rows first, so the CPU backend's tests run the mechanism.
///
/// The memory is the leases' (`rerail_accel::gpu::shared::lease`): the process's device where it has one, though the
/// join programs run on the host (`on_host`, 53a8c256c2). Judged by the host's device instead, a run bound to the
/// CPU on a Mac sized each room and each level's sort at its head's whole bound (4M rows), Metal's memory leased:
/// python's pack split test held 1.9 GB of a 1 GB budget over a handful of small files.
///
/// On the host too: a room reserved whole is chunks of the run's blocks taken from their free lists, whose pages were
/// written before (or given back, and counted again as they are taken), so its bound was real memory there as well
/// (heads' rooms: about 900 MB of the `all` corpus's peak on the M3, 3.9-4.2 GB, 3.5-3.6 without).
pub(in crate::code_rule_dsl) fn rooms_mapped() -> Option<usize> {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(n) = crate::code_rule_dsl::logic::profile::var("RERAIL_ROOMS_MAPPED").ok().and_then(|v| v.parse::<usize>().ok()) {
        return Some(n);
    }
    let leased_from = rerail_accel::gpu::shared::device().or_else(|_| rerail_accel_gpu::gpu::join::device());
    leased_from.is_ok_and(rerail_device::device::map_commits).then_some(0)
}

/// Whether mapping a reserved arena's pages commits real memory on this run's device (Metal's do;
/// `rerail_device::device::map_commits`).
#[cfg(test)]
pub(in crate::code_rule_dsl) fn map_commits() -> bool {
    rerail_accel_gpu::gpu::join::device().is_ok_and(rerail_device::device::map_commits)
}

/// A program's sizes where a test sets them: its chain's dispatches (`PROGRAM_BUDGET` at least, else), and its first arena's
/// bytes (twice what its claims were guessed to take, else), so a test's launches go again and its arena's pages are
/// mapped as they would be at a larger scale. A test build's switches (`RERAIL_PROGRAM_BUDGET`,
/// `RERAIL_PROGRAM_ARENA`, `RERAIL_SCAN_OWN_TILES`, set through `switches::set`); none in any other build.
#[derive(Clone, Copy, Default)]
struct ProgramSizes {
    budget: Option<u32>,
    arena: Option<usize>,
    /// A sized scan's first level's tiles at most that add the sums before them themselves (`SCAN_TILE`, decision
    /// 0647): 1, and every scan of two tiles or more scans its sums as levels of their own.
    own_tiles: Option<u64>,
}

impl ProgramSizes {
    fn now() -> ProgramSizes {
        #[cfg(any(test, feature = "test-hooks"))]
        {
            fn var<T: std::str::FromStr>(name: &str) -> Option<T> {
                crate::code_rule_dsl::logic::profile::var(name).ok().and_then(|v| v.parse().ok())
            }
            ProgramSizes { budget: var("RERAIL_PROGRAM_BUDGET"), arena: var("RERAIL_PROGRAM_ARENA"), own_tiles: var("RERAIL_SCAN_OWN_TILES") }
        }
        #[cfg(not(any(test, feature = "test-hooks")))]
        ProgramSizes::default()
    }
}

/// Whether `a` and `b` are one wrap of the same memory, as long (`Buffer::same`: the same object, not another over
/// the same pages). A buffer has no address the engine reads (decision 0749): a record names a place by its reference
/// (`reference`).
pub(super) fn same(a: &Buffer, b: &Buffer) -> bool {
    a.same(b)
}

/// Whether `a` and `b` reach their block's memory through one mapping (`Buffer::one_mapping`): two wraps of it on
/// Metal are two resources (`launch`); on the CPU, the same memory.
fn one_wrap(a: &Buffer, b: &Buffer) -> bool {
    a.one_mapping(b)
}

/// `b`'s first byte's reference (decision 0740): its block's descriptor, as a kernel binds it (the outermost memory
/// holding it, `Ledger::named`), and the byte's offset there. The binary's own memory a device wrapped
/// (`Shared::wrap_static`: the codes' directory) is no block's: a fixed descriptor, once. A buffer the host cannot read
/// is found among `device_only`, by its reservation's own descriptor.
fn reference_in(b: &Buffer, device_only: &[DeviceOnly]) -> Result<u64, Error> {
    let c = b.contents().cast::<u8>();
    if c.is_null() {
        let o = device_only.iter().find(|o| same(&o.1, b)).unwrap_or_else(|| panic!("a buffer the host cannot read, of no reservation the program knows (decision 0740)"));
        return rerail_blocks::descriptor::refer(o.0, 0).ok_or(Error::BackendCapacity);
    }
    if rerail_blocks::ledger::of_address(c as usize).is_none() && rerail_device::shared::opened().is_some_and(|s| s.holds_static(c as usize)) {
        rerail_blocks::descriptor::fixed(c, b.length() as usize);
    }
    let r = rerail_blocks::descriptor::of_address(c as usize).unwrap_or_else(|| panic!("a buffer a program reaches at {c:p}, of no block (decision 0740)"));
    Ok(r)
}

/// `b`'s first byte's reference, a buffer the host reads (`reference_in`).
fn reference(b: &Buffer) -> Result<u64, Error> {
    reference_in(b, &[])
}

/// A reservation's buffer's reference: its own descriptor where the host cannot read it, else its block's.
fn reserved_reference(r: &Reservation) -> Result<u64, Error> {
    let b = r.buffer();
    if b.contents().is_null() {
        return rerail_blocks::descriptor::refer(r.ledger().descriptor(), 0).ok_or(Error::BackendCapacity);
    }
    reference(&b)
}

/// `join_stages.uglykl`'s `Job`, byte for byte: a queued launch's buffers by device address, its parameter blocks'
/// (`flush` places them), and its counts' place in its level's.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct JobDesc {
    l: u64,
    r: u64,
    totals: u64,
    counters: u64,
    o: u64,
    a: u64,
    d: u64,
    f: u64,
    w: [u64; WITNESS_PROBES],
    g: u64,
    s: u64,
    vc: u64,
    v: u64,
    h: u64,
    stage: u64,
    ws: u64,
    bs: u64,
    dd: u64,
    p: u64,
    /// A count an earlier phase wrote, by address (a lattice fold's rows).
    cnt: u64,
    /// Its words, some its level's size script writes (`word_at!`).
    at: JobWords,
    /// The far links of the relations it reads (decision 0353 step 6, `DevRel::far_link`, `reach_far`): each a
    /// reference to the link in its relation's block, its far base's block bound beside. `rf` the stage's probed
    /// relation's (a copy's or an index's, `l`'s), `wf` the witness probes'. 0: a chain in its own block alone.
    rf: u64,
    wf: [u64; WITNESS_PROBES],
}

const _: () = assert!(std::mem::size_of::<JobDesc>() == 240);

/// `join_stages.uglykl`'s `JobWords`, byte for byte: a word record (its `UKL_WORD_RECORD`), 32-bit words only.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct JobWords {
    /// Its counts' first word in the program's arena (its level's size script's) and their number.
    base: u32,
    n: u32,
    /// An index's first bucket and first key in the level's sort (`ix_key_one`).
    kb: u32,
    eb: u32,
    /// Its placed tables' offsets in the arena and one (0: none), its size script's: `l`, `o`, a row's values, a
    /// dedup's places.
    l_at: u32,
    o_at: u32,
    v_at: u32,
    h_at: u32,
}

/// A 32-bit word's place in a record a size script writes or reads (decision 0603 step 5b): its byte offset in it.
/// Made by `word_at!` (or a word array's index, `WordAt::word`), which refuses a field that is not a `u32`: a size
/// script's words are offsets, counts and sizes, never a pointer or an address (the kernel's records refuse them too,
/// `UKL_WORD_RECORD`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct WordAt(u64);

impl WordAt {
    /// Word `i` of a record of words only (`[u32; N]`).
    const fn word(i: u64) -> WordAt {
        WordAt(4 * i)
    }

    /// The same word in a record `bytes` on (the `k`-th of an array of records).
    const fn past(self, bytes: u64) -> WordAt {
        WordAt(self.0 + bytes)
    }
}


/// What a queued job runs (`Batch::flush`'s phases; `join_stages.uglykl`'s `*_one` bodies).
#[derive(Clone, Copy, PartialEq, Eq)]
enum JobKind {
    /// Its count, the level's scan, its scatter (`stage_count_one`, `stage_scatter_one`).
    Stage,
    /// A join from one binding (a rule's first table), a thread per candidate row (`scan_count_one`,
    /// `scan_scatter_one`).
    Scan,
    /// Its count (`witness_count_one`), the scan, the scatter of its write (a semi-join's).
    Witness,
    /// `row_text_one` (a SIMD group a row), the scan, `row_scatter_one`.
    Row,
    /// `stage_map_one`.
    Map,
    /// Its places cleared, claimed, its rows marked, the scan, scattered (`dedup_*_one`).
    Dedup,
    /// `rows_copy_one`, first in its level.
    Copy,
    /// Its keys (`ix_key_one`), the level's one sort of them, its places (`ix_place_one`): after the copies, before
    /// the rest.
    Index,
    /// A lattice relation's round (`Batch::lattice_fold`): its key map emptied and grown, its places emptied, claimed,
    /// the best row a key, merged (`lat_*_one`), after the level's scatters.
    Lattice,
    /// A union's sources' offsets and total (`sum_one`), first in its level.
    Sum,
    /// A gate (`gate_one`), alone in its level.
    Gate,
    /// A round's end (`round_one`), alone in its level.
    Round,
    /// A placed table its level's size script places (`Job::o_rows`): no items of its own (a union's, its rows its
    /// sources' total: `Batch::append_rows`).
    Place,
}

impl JobKind {
    /// Its place in its level's launches: the copies, the indexes, the rest.
    fn phase(self) -> u8 {
        match self {
            JobKind::Copy => 0,
            JobKind::Index => 1,
            _ => 2,
        }
    }
}

/// A launch queued in a batch's level (`Batch::queue`).
struct Job {
    kind: JobKind,
    /// The view format its kernels are compiled for (`views_format`); 0 for the kernels that read no view.
    format: u32,
    desc: JobDesc,
    /// Its parameter blocks: its stage, its scatter's (a witness's write), its probes, its dedup's, its row's words.
    /// The stages boxed: a stage is 2,384 bytes, and a job holding up to five by value was 12 KB moved at each
    /// `queue` (its `memmove` and its level's growth, 0.09 s of the head's on-CPU 55.9 s on m3's `all`; a wave of a
    /// chunk's units queues hundreds of thousands, decision 0724 §9).
    stage: Box<Stage>,
    write: Option<Box<Stage>>,
    probes: Option<Box<[Stage; WITNESS_PROBES]>>,
    dedup: Option<[u32; 32]>,
    /// Its parameters read through `P`: a row's words, a copy's, an index's.
    p: Option<Vec<u8>>,
    /// Its counts' values (0: none); its grids' threads: the count's (a map's, a copy's, an index's; a row's, its
    /// SIMD groups), the scatter's, a dedup's clear's and claim's.
    n: usize,
    count: usize,
    scatter: usize,
    clear: usize,
    claim: usize,
    /// An index's buckets, its keys' span in the level's sort.
    buckets: usize,
    /// A sorted dedup's (t58 increment A): its rows at most, its keys' span in the level's wide sort; and its key's
    /// bits, below its rank's. 0: not one.
    wide: usize,
    key_bits: u32,
    /// Its rows come in its key's order (`SortKey::presorted`).
    presorted: bool,
    /// A lattice fold's key map's slots to empty, and its old map's to place again (0: none).
    lattice: [usize; 2],
    /// A program's tail's growth of a lattice head's map (`Batch::lattice_tail`): its items as many as its params'
    /// `n` needs, the places of the map a park grew it to, else 0.
    lat_tail: bool,
    /// A copy's rows written: its destination's address, and its rows from and to.
    span: Option<(u64, usize, usize)>,
    /// A copy's offset word (`append_rows`'s, its sum's): copies into one union at different offset words write
    /// spans apart, as their sum made them (a union is appended once), though the host knows neither span.
    off_word: Option<u64>,
    /// A copy's or a fold's rows' count on the device, and the threads past it its grids take (`Job::rows_word`).
    rows: Option<(u64, u32)>,
    /// A live index's relation's first row (`IxP::from`): its rows are its length past it, at most `count`.
    rows_from: u32,
    /// The buffers it reaches by address, each with whether it writes them.
    uses: Vec<(Buffer, bool)>,
    /// The tables it reads and writes, by address: its order against the jobs queued before it.
    reads: Vec<u64>,
    writes: Vec<u64>,
    /// Buffers of its own (a row's values and scratch, a dedup's places), kept until its level is launched.
    own: Vec<Held>,
    /// Its scratch words, held as `own`'s buffers are.
    own_words: Vec<Words>,
    /// Its placed tables (decision 0603 step 5): its input (`l`; a map's table, `o_reads`), its output (`o`), and a
    /// placed table it writes into, placed before (`d`, a union a copy appends to), with the words of its parameter
    /// blocks that hold their rows' room; a row's values and a dedup's or a fold's places placed as its input is
    /// (`v_place`, `h_place`).
    l_place: Option<std::rc::Rc<Place>>,
    o_place: Option<std::rc::Rc<Place>>,
    o_reads: bool,
    d_place: Option<std::rc::Rc<Place>>,
    in_caps: Vec<(usize, WordAt)>,
    out_caps: Vec<(usize, WordAt)>,
    d_caps: Vec<(usize, WordAt)>,
    out_slots: usize,
    /// The byte offsets in `p` of its words that hold an address (the join program's `Ref` fields of its parameters'
    /// record): each made a reference before any launch, and found again where a block it reaches is wrapped again
    /// (`Rooms::relocs`). Typed, not found by value: a word of keys' columns (0 and 3, as one word 3 << 32) was the
    /// address of a block the CPU device's relation lay at, and was made that block's reference.
    p_refs: Vec<usize>,
    /// A gate's rooms (`Batch::gate_rooms`): its check, and what grows its room.
    rooms: Vec<(usize, RoomGrow)>,
    /// A live relation's index build (`queue_index`): its relation's block, its relation's offset there, its entry.
    live_ix: Option<(std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, u64, usize, u32)>,
    /// A live fold of head `.0`'s map, or (`.1`) the tail's growth of it (`Rooms::folds`, `Tail::grows`).
    lat: Option<(usize, bool)>,
    /// A dedup less head `.0`'s set map, which grows (`Rooms::dedups`).
    dedup_map: Option<usize>,
    /// A set head's round's rows placed in its map (`Batch::set_place`): its threads at most, its items its rows'.
    set_place: usize,
    /// The tail's jump (`Tail::jump`).
    jump: bool,
    /// Its output placed by its level's size script at its start, its rows a word's or its input's room, not
    /// after the level's scan (`made_sizes`): a union's (`Batch::append_rows`), a fold's changed rows.
    o_rows: Option<OutRows>,
    /// A scan's candidates found after its level's earlier phases (`queue`), its rows counted its relation's: the
    /// word of its relation's length (none: `nr`).
    prep_late: bool,
    m_late: Option<u64>,
    v_place: bool,
    h_place: Option<HPlace>,
    /// Its rows counted: the word that holds them (none: all), at most its input's room where that is not placed.
    m: (Option<u64>, usize),
    /// Its placed output's rows as guessed (its arena's bytes).
    out_guess: usize,
}

/// A `Stage`'s words its size script writes (`Job::in_caps`, `out_caps`).
const CAP_IN: WordAt = word_at!(Stage, cap_in);
const CAP_OUT: WordAt = word_at!(Stage, cap_out);
/// A dedup's (`Job::dedup`, its words): its rows' stride, its mask, its distinct rows' stride, its places.
const DD_CAP: WordAt = WordAt::word(0);
const DD_MASK: WordAt = WordAt::word(4);
const DD_OCAP: WordAt = WordAt::word(21);
const DD_PLACES: WordAt = WordAt::word(22);
/// A copy's (`CopyParams`): its rows at most, its source's stride, its destination's.
const CP_N: WordAt = word_at!(CopyParams, n);
const CP_SRC_STRIDE: WordAt = word_at!(CopyParams, src_stride);
const CP_DST_STRIDE: WordAt = word_at!(CopyParams, dst_stride);
/// A fold's (`LatParams`): its rows' room (its union's, its columns' stride), its places' mask.
const LP_N: WordAt = word_at!(LatParams, n);
const LP_PMASK: WordAt = word_at!(LatParams, pmask);

/// Where a job's output placed at its level's start takes its rows from (`Job::o_rows`).
#[derive(Clone, Copy)]
enum OutRows {
    /// The word at this address, an earlier level's (a union's sources' total).
    Word(u64),
    /// Its input's room (a fold's changed rows: its union's at most).
    InRoom,
}

/// Places a job's size script claims with its input's room (decision 0603 step 5d): `arrays` arrays of 32-bit
/// words, each of a power of two of twice its input's rows (16 at least), in its parameter block `block`, whose
/// words `places` (their number) and `mask` (it less one) the script writes.
#[derive(Clone, Copy)]
struct HPlace {
    block: usize,
    places: Option<WordAt>,
    mask: WordAt,
    arrays: u64,
}

impl Job {
    fn new(kind: JobKind, format: u32, stage: Stage) -> Job {
        Job {
            kind,
            format,
            desc: JobDesc::default(),
            stage: Box::new(stage),
            write: None,
            probes: None,
            dedup: None,
            p: None,
            n: 0,
            count: 0,
            scatter: 0,
            clear: 0,
            claim: 0,
            buckets: 0,
            wide: 0,
            key_bits: 0,
            presorted: false,
            lattice: [0; 2],
            lat_tail: false,
            span: None,
            off_word: None,
            rows: None,
            rows_from: 0,
            uses: Vec::new(),
            reads: Vec::new(),
            writes: Vec::new(),
            own: Vec::new(),
            own_words: Vec::new(),
            l_place: None,
            o_place: None,
            o_reads: false,
            d_place: None,
            d_caps: Vec::new(),
            o_rows: None,
            prep_late: false,
            m_late: None,
            in_caps: Vec::new(),
            out_caps: Vec::new(),
            out_slots: 0,
            v_place: false,
            h_place: None,
            m: (None, 0),
            out_guess: 0,
            p_refs: Vec::new(),
            rooms: Vec::new(),
            live_ix: None,
            lat: None,
            dedup_map: None,
            set_place: 0,
            jump: false,
        }
    }

    /// Its input `t`, its rows' room in its parameters' words `caps`, where `t` is placed.
    fn reads_placed(&mut self, t: &Table, caps: &[(usize, WordAt)]) {
        if let Some(p) = t.place.as_ref().filter(|_| t.placed()) {
            self.l_place = Some(p.clone());
            self.in_caps.extend_from_slice(caps);
        }
    }

    /// Its output `t`, its rows' room in its parameters' words `caps`, where `t` is placed: its size script places
    /// it after its level's scan.
    fn makes_placed(&mut self, t: &Table, caps: &[(usize, WordAt)]) {
        if let Some(p) = &t.place {
            self.o_place = Some(p.clone());
            self.out_caps.extend_from_slice(caps);
            self.out_slots = t.slots.max(1);
            self.out_guess = t.cap;
        }
    }

    /// A placed table `t` it writes into, placed before it (a union a copy appends to), its rows' room in its
    /// parameters' words `caps`.
    fn writes_placed(&mut self, t: &Table, caps: &[(usize, WordAt)]) {
        if let Some(p) = t.place.as_ref().filter(|_| t.placed()) {
            self.d_place = Some(p.clone());
            // The words of its parameter blocks its size script writes.
            self.d_caps.extend_from_slice(caps);
        }
    }

    /// A reference the job's parameters hold (`a`, inside a buffer it reaches), which the program's binds check
    /// (`Rooms::relocs`).
    fn names(&mut self, a: u64) -> u64 {
        a
    }

    /// `b`'s reference `at` bytes in (decision 0740), which the job reaches (and writes, when `write`). An offset past
    /// 32 bits is refused, as a capacity.
    fn reach(&mut self, b: &Buffer, at: u64, write: bool) -> Result<u64, Error> {
        let (d, off) = rerail_blocks::descriptor::split(reference(b)?);
        self.uses.push((b.clone(), write));
        rerail_blocks::descriptor::refer(d, u64::from(off) + at).ok_or(Error::BackendCapacity)
    }

    /// Where its rows' count lies on the device, and the threads past it its grids take: its phases' items are that
    /// count's (`Seg`, decision 0603 step 5). Its input table's (`totals[in]`), a live relation's length (a scan of
    /// it), a copy's or a fold's count; none where its grids are its bound's.
    fn rows_word(&self) -> Option<(u64, u32)> {
        match self.kind {
            JobKind::Stage | JobKind::Witness | JobKind::Row => Some((self.desc.totals + 4 * u64::from(self.stage.in_slot), 1)),
            JobKind::Map => Some((self.desc.totals + 4 * u64::from(self.stage.in_slot), 0)),
            JobKind::Scan if !self.prep_late => Some((self.desc.v + 4, 1)),
            JobKind::Scan => self.m_late.map(|w| (w, 1)),
            JobKind::Dedup => self.dedup.map(|d| (self.desc.totals + 4 * u64::from(d[1]), 1)),
            JobKind::Copy | JobKind::Lattice | JobKind::Index => self.rows,
            _ => None,
        }
    }

    /// The tables it reads and writes (their addresses).
    fn order(&mut self, reads: &[u64], writes: &[u64]) {
        // The tables' addresses.
        self.reads.extend_from_slice(reads);
        self.writes.extend_from_slice(writes);
    }
}

impl Drop for Batch {
    /// Work still in flight holds its buffers: wait for it before they return to the pool. Work encoded and never
    /// committed is dropped uncommitted (nothing reads it, and nothing ran it): committing it here ran the launch
    /// guard, whose thread-local a batch dropped in a thread's teardown (a wave left open) can no longer read.
    fn drop(&mut self) {
        if self.pass.take().is_some() {
            // Not this thread's to commit any more (decision 0386's count).
            rerail_accel::exec::command_committed();
        }
        for s in self.committed.drain(..) {
            s.wait();
        }
        // Its indexes, never marked built: no batch takes one from now on (their entries stay reserved).
        for b in self.building.drain(..) {
            b.forget(&mut b.home.ix.lock().unwrap_or_else(|e| e.into_inner()));
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn rows(n: usize, seed: u64, modulus: i64) -> Vector<i64> {
        let mut x = seed;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((x >> 33) as i64).rem_euclid(modulus) + (3 << 32)
            })
            .collect()
    }

    /// B023's closures (2026-11-22): two batches that each found no index of a relation built one, and the second's
    /// went back when it was done (`finish`), its buckets emptied, so a probe of it finds no rows. A stage that probed
    /// it, encoded again in a later batch (an overflow's stages run again, `setfix::device::complete`), finds the
    /// relation's kept index instead (`Batch::again`), and builds none.
    #[test]
    fn an_index_built_twice_is_found_again_where_it_is_kept() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        // Its batches' launches are an evaluation's (decision 0601).
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 300;
        let keys = rows(n, 11, 40);
        let rel = DevRel::empty_indexed(1, n, 2).unwrap();
        let r = rel.part.as_ref().expect("its own").rel();
        for (i, &v) in keys.iter().enumerate() {
            // SAFETY: row `i` is claimed (`for_device`), and nothing else writes the relation yet.
            unsafe { r.rows.put(i as u32, 0, v) };
        }
        let (mut first, mut second) = (Batch::new().unwrap(), Batch::new().unwrap());
        let kept = first.index(&rel, &[0]).unwrap();
        let lost = std::rc::Rc::new(second.index(&rel, &[0]).unwrap());
        assert!(kept.built && lost.built && kept.index != lost.index, "each batch built its own");
        first.finish().unwrap();
        second.finish().unwrap();
        let r = rel.relation();
        assert_eq!(r.find_index_from(&[0], 0, n as u32), Some(kept.index as usize), "the first's is kept");
        let gone = &r.indexes.as_slice()[lost.index as usize];
        assert_eq!(gone.ncols, 0, "the second's went back");
        let mut later = Batch::new().unwrap();
        let found = later.again(&rel, &lost).unwrap();
        assert_eq!(found.index, kept.index, "found again: the index kept");
        assert!(!found.built, "none built again");
        later.finish().unwrap();
    }

    /// B023's closures, the race (2026-11-22): batch `a` builds an index another batch `c` built too, and batch `b`
    /// takes `a`'s, its work committed. `c` finishes first, so at `a`'s finish the index is built twice; `a`'s is
    /// `b`'s, whose work runs after it, and is kept (built), not given back, whose room the block then hands out while
    /// `b` reads it.
    #[test]
    fn an_index_built_twice_that_a_batch_took_is_kept() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        // The batches' launches are an evaluation's (decision 0601).
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 300;
        let keys = rows(n, 13, 40);
        let rel = DevRel::empty_indexed(1, n, 3).unwrap();
        let r = rel.part.as_ref().expect("its own").rel();
        for (i, &v) in keys.iter().enumerate() {
            // SAFETY: row `i` is claimed (`for_device`), and nothing else writes the relation yet.
            unsafe { r.rows.put(i as u32, 0, v) };
        }
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let (mut a, mut b, mut c) = (Batch::new().unwrap(), Batch::new().unwrap(), Batch::new().unwrap());
        let other = c.index(&rel, &[0]).unwrap();
        let built = a.index(&rel, &[0]).unwrap();
        assert!(other.built && built.built && other.index != built.index, "neither committed: each built its own");
        a.commit_open().unwrap();
        let taken = b.index(&rel, &[0]).unwrap();
        assert!(!taken.built && taken.index == built.index, "b took a's");
        c.finish().unwrap();
        a.finish().unwrap();
        let r = rel.relation();
        assert_eq!(r.find_index_from(&[0], 0, n as u32), Some(other.index as usize), "c's is found first");
        assert_eq!(r.index_at(built.index as usize).ncols, 1, "a's, which b took, is kept built");
        b.finish().unwrap();
    }


    /// 2026-11-27: a chain that spent its dispatches with a phase left stops with no flag set, and launches again where
    /// it went on: its builds' later phases not yet run, its indexes are not complete (a taker builds its own), though
    /// nothing stopped it (`whole`).
    #[test]
    fn a_program_with_a_phase_left_has_not_built_its_indexes() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let (phases, last, items) = (3, 2, 40);
        let ctl = std::sync::Arc::new(Words::zeroed(10 + 2 * phases + 8).unwrap());
        let built = Built { ctl: ctl.clone(), last, phases, items };
        ctl.set(10 + last, 17);
        assert!(built.whole() && !built.complete(), "17 of its last phase's 40 items: not at its end");
        ctl.set(10 + last, items);
        assert!(built.complete(), "every item of its last phase done");
        // Its last phase's items as reset (its segments' groups) are what it wants.
        ctl.set(10 + phases + last, 50);
        assert!(!built.complete(), "40 of the 50 its last phase was reset to");
        ctl.set(10 + last, 50);
        assert!(built.complete());
        ctl.set(6, 32);
        assert!(!built.complete(), "parked");
    }

    /// Decision 0491 steps 3 and 5: a device relation's block is held by its own region, which a kernel's bind pins by
    /// the kernel's declared access: a copy into a relation moves its block's version once the batch's work is done,
    /// and the block it reads from, bound read-only, keeps its version.
    #[test]
    fn a_kernels_write_moves_its_blocks_version_and_a_read_does_not() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let n = 300;
        let src = DevRel::written(2, n, |c, r| (c * n + r) as i64).unwrap();
        let dst = DevRel::empty(2, n).unwrap();
        let (sb, db) = (src.home.clone().unwrap(), dst.home.clone().unwrap());
        let (s0, d0) = (rerail_blocks::region::whole(&sb.block).region().version(), rerail_blocks::region::whole(&db.block).region().version());
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        batch.copy_rows(Rows::Rel(&src), n, &[Col::From(0), Col::From(1)], Rows::Rel(&dst), 0).unwrap();
        batch.finish().unwrap();
        let d1 = rerail_blocks::region::whole(&db.block).region().version();
        assert!(d1 > d0, "the written block's version moved ({d0} to {d1})");
        if !std::sync::Arc::ptr_eq(&sb, &db) {
            assert_eq!(rerail_blocks::region::whole(&sb.block).region().version(), s0, "the block only read keeps its version");
        }
    }

    /// A key past the room of a relation's block goes in a device block beside it, nothing copied and nothing refused
    /// (decision 0353 step 6): on a link there whose far base is the relation. The indexes built before it are the
    /// relation's own, built by the batch, which finishes.
    #[test]
    fn a_key_past_a_relations_room_goes_beside_not_copied() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let n = 1000;
        let cols: Vec<Vector<i64>> = (0..4).map(|c| rows(n, 11 + c, 50)).collect();
        let rel = DevRel::written(4, n, |c, r| cols[c][r]).unwrap();
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        let keys: [&[usize]; 9] = [&[0], &[1], &[2], &[3], &[0, 1], &[0, 2], &[0, 3], &[1, 2], &[1, 3]];
        let built: Vec<DevIndex> = keys.iter().map(|key| batch.index(&rel, key).expect("every key indexed")).collect();
        let beside = built.iter().position(|ix| ix.fresh.is_some()).expect("a key past the relation's room");
        assert!(beside > 0 && built[..beside].iter().all(|ix| ix.fresh.is_none()), "the first ones in the relation's own block");
        assert!(built[beside..].iter().all(|ix| ix.fresh.is_some() && ix.of(&rel).far.is_some()), "the rest beside it, reading it as their far base");
        batch.finish().expect("every index built");
    }

    /// A two-stage plan on the device against the same plan by nested loops: a scan of `a` (slots 0, 1), a join of
    /// `b` on slot 1 binding slot 2, keeping rows whose slot 2 is less than slot 0 (a row program over a candidate's
    /// column and the binding's slot); then an anti-join with `c` on slot 2, and a semi-join with `b` on slot 0.
    #[test]
    fn stages_on_the_device_are_the_nested_loops_rows() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let (na, nb, nc) = (3000, 5000, 700);
        let (a0, a1) = (rows(na, 1, 4000), rows(na, 2, 300));
        let (b0, b1) = (rows(nb, 3, 300), rows(nb, 4, 4000));
        let c0 = rows(nc, 5, 4000);
        let up = |cols: &[&Vector<i64>]| {
            let n = cols[0].len();
            DevRel::written(cols.len(), n, |c, r| cols[c][r]).unwrap()
        };
        let (ra, rb, rc) = (up(&[&a0, &a1]), up(&[&b0, &b1]), up(&[&c0]));
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        let ib = batch.index(&rb, &[0]).unwrap();
        let ic = batch.index(&rc, &[0]).unwrap();
        let ib1 = batch.index(&rb, &[1]).unwrap();
        let slots = 3;
        let totals = Words::zeroed(5).unwrap();
        totals.set(0, 1);
        let counters = Words::zeroed(8).unwrap();
        let t0 = Table::one(&mut WordsSlab::new(), slots, &[]).unwrap();
        let t1 = Table::new(slots, na).unwrap();
        let mut scan = Stage { mode: JOIN, nbinds: 2, ..Stage::default() };
        scan.bind_slot[..2].copy_from_slice(&[0, 1]);
        scan.bind_kind[..2].copy_from_slice(&[BIND_RIGHT, BIND_RIGHT]);
        scan.bind_idx[..2].copy_from_slice(&[0, 1]);
        batch.stage(scan, &t0, Some((&ra, None)), &[], None, 0, 1, &totals, &counters, None, &t1).unwrap();
        // Too small on purpose: the stage reports its true count.
        let t2 = Table::new(slots, 1000).unwrap();
        let mut join = Stage { mode: JOIN, nkeys: 1, nbinds: 1, nops: 1, ncols: 1, nparams: 1, noutputs: 1, last: 0, npassed: 1, ..Stage::default() };
        join.key_kind[0] = SLOT;
        join.key_slot[0] = 1;
        join.key_rcol[0] = 0;
        join.bind_slot[0] = 2;
        join.bind_kind[0] = BIND_RIGHT;
        join.bind_idx[0] = 1;
        join.col_kind[0] = RIGHT;
        join.col_idx[0] = 1;
        join.par_kind[0] = SLOT;
        join.par_slot[0] = 0;
        join.ops[0] = [OP_CMP, 0, RHS_PARAM, 2 | (64 << 8)];
        join.outputs[0] = 0;
        join.passed[0] = 0;
        batch.stage(join, &t1, Some((&rb, Some(&ib))), &[], None, 1, 2, &totals, &counters, Some(0), &t2).unwrap();
        batch.finish().unwrap();
        // The nested loops.
        let mut want2: Vector<[i64; 3]> = rerail_blocks::vector::Vector::new();
        let mut p0 = 0;
        for i in 0..na {
            for j in 0..nb {
                if b0[j] == a1[i] {
                    p0 += 1;
                    if b1[j] < a0[i] {
                        want2.push([a0[i], a1[i], b1[j]]);
                    }
                }
            }
        }
        assert_eq!(totals.get(1) as usize, na);
        assert_eq!(totals.get(2) as usize, want2.len());
        assert_eq!((counters.get(0), counters.get(1)), (p0, want2.len() as u32));
        assert!(want2.len() > 1000, "the test overflows the first table: {}", want2.len());
        // Again with room for every row; then the anti-join and the semi-join.
        let t2 = Table::new(slots, want2.len()).unwrap();
        batch.stage(join, &t1, Some((&rb, Some(&ib))), &[], None, 1, 2, &totals, &counters, None, &t2).unwrap();
        let t3 = Table::new(slots, want2.len()).unwrap();
        let mut anti = Stage { mode: ANTI, nkeys: 1, ..Stage::default() };
        anti.key_kind[0] = SLOT;
        anti.key_slot[0] = 2;
        batch.stage(anti, &t2, Some((&rc, Some(&ic))), &[], None, 2, 3, &totals, &counters, None, &t3).unwrap();
        let t4 = Table::new(slots, want2.len()).unwrap();
        let mut semi = Stage { mode: SEMI, nkeys: 1, ..Stage::default() };
        semi.key_kind[0] = SLOT;
        semi.key_slot[0] = 0;
        semi.key_rcol[0] = 1;
        batch.stage(semi, &t3, Some((&rb, Some(&ib1))), &[], None, 3, 4, &totals, &counters, None, &t4).unwrap();
        batch.finish().unwrap();
        let got = |t: &Table, n: usize| (0..n).map(|r| [t.column(0, n)[r], t.column(1, n)[r], t.column(2, n)[r]]).collect::<Vec<_>>();
        assert_eq!(got(&t2, totals.get(2) as usize), want2, "the join's rows, in the bindings' order");
        let cset: std::collections::HashSet<i64> = c0.iter().copied().collect();
        let bset: std::collections::HashSet<i64> = b1.iter().copied().collect();
        let want3: Vector<[i64; 3]> = want2.iter().copied().filter(|r| !cset.contains(&r[2])).collect();
        let want4: Vector<[i64; 3]> = want3.iter().copied().filter(|r| bset.contains(&r[0])).collect();
        assert_eq!(got(&t3, totals.get(3) as usize), want3);
        assert_eq!(got(&t4, totals.get(4) as usize), want4);
        assert!(!want4.is_empty() && want4.len() < want3.len() && want3.len() < want2.len());
    }

    /// A scan's rows carry its one binding's slots: each row out is the binding's (row 0 of its table, a rule's first
    /// table of one row, `Table::one`) with the candidate's columns bound. The one walk (decision 0672) read the binding
    /// at the candidate's index, past its table's one row: other words of its slab (a preset slot lost), or an unmapped
    /// page (CUDA's illegal address).
    #[test]
    fn a_scans_rows_carry_its_bindings_preset_slots() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let na = 3000;
        let (a0, a1) = (rows(na, 1, 4000), rows(na, 2, 300));
        let ra = DevRel::written(2, na, |c, r| [&a0, &a1][c][r]).unwrap();
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        let slots = 3;
        let totals = Words::zeroed(2).unwrap();
        totals.set(0, 1);
        let counters = Words::zeroed(8).unwrap();
        // Its slab's words past the binding's row set, as a slab's other pieces may hold.
        let mut slab = WordsSlab::new();
        let t0 = Table::one(&mut slab, slots, &[0, 0, 77]).unwrap();
        let after = Table::one(&mut slab, slots, &[-5, -6, -7]).unwrap();
        let t1 = Table::new(slots, na).unwrap();
        let mut scan = Stage { mode: JOIN, nbinds: 2, ..Stage::default() };
        scan.bind_slot[..2].copy_from_slice(&[0, 1]);
        scan.bind_kind[..2].copy_from_slice(&[BIND_RIGHT, BIND_RIGHT]);
        scan.bind_idx[..2].copy_from_slice(&[0, 1]);
        batch.stage(scan, &t0, Some((&ra, None)), &[], None, 0, 1, &totals, &counters, None, &t1).unwrap();
        batch.finish().unwrap();
        drop(after);
        assert_eq!(totals.get(1) as usize, na, "a row for each of a's rows");
        let mut got: Vec<[i64; 3]> = (0..na).map(|r| [t1.column(0, na)[r], t1.column(1, na)[r], t1.column(2, na)[r]]).collect();
        got.sort_unstable();
        let mut want: Vec<[i64; 3]> = (0..na).map(|r| [a0[r], a1[r], 77]).collect();
        want.sort_unstable();
        assert_eq!(got, want, "each row a's, its slot 2 the binding's");
    }

    /// Decision 0488: a stage screened by its relation's kept filter (a `bloom::Bloom` in a block of the run's
    /// relations, bound where it lies) makes the rows it makes unscreened: a join, an anti-join and a semi-join, each
    /// keyed by a column whose filter holds every key of it. A filter of none of the keys refuses every binding: the
    /// join and the semi-join make no rows, the anti-join keeps them all (the kernels test it).
    #[test]
    fn a_screened_stage_makes_the_unscreened_rows() {
        let Ok(device) = rerail_accel_gpu::gpu::join::device() else { return };
        let (na, nb, nc) = (3000, 5000, 700);
        let (a0, a1) = (rows(na, 1, 4000), rows(na, 2, 3000));
        let (b0, b1) = (rows(nb, 3, 300), rows(nb, 4, 4000));
        let c0 = rows(nc, 5, 4000);
        let up = |cols: &[&Vector<i64>]| {
            let n = cols[0].len();
            DevRel::written(cols.len(), n, |c, r| cols[c][r]).unwrap()
        };
        let screen = |keys: &[i64], key: u32| {
            let f = crate::code_rule_dsl::facts::rows::FactsBloom::new(crate::code_rule_dsl::logic::bloom::kept_words_for(keys.len()));
            for &k in keys {
                f.add_hashed(rerail_blocks::bloom::hash(k));
            }
            let at = f.at() as u32;
            let buffer = f.facts().block.device_buffer(device).unwrap();
            Screen { held: std::rc::Rc::new(Held::kept(buffer, Box::new(f))), at, key }
        };
        let (ra, rb, rc) = (up(&[&a0, &a1]), up(&[&b0, &b1]), up(&[&c0]));
        let (sb0, sb1, sc0, none) = (screen(&b0, 0), screen(&b1, 0), screen(&c0, 0), screen(&[], 0));
        let run = |join_screen: Option<&Screen>, anti_screen: Option<&Screen>, semi_screen: Option<&Screen>| {
            let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = Batch::new().unwrap();
            let ib = batch.index(&rb, &[0]).unwrap();
            let ic = batch.index(&rc, &[0]).unwrap();
            let ib1 = batch.index(&rb, &[1]).unwrap();
            let slots = 3;
            let totals = Words::zeroed(5).unwrap();
            totals.set(0, 1);
            let counters = Words::zeroed(8).unwrap();
            let t0 = Table::one(&mut WordsSlab::new(), slots, &[]).unwrap();
            let t1 = Table::new(slots, na).unwrap();
            let mut scan = Stage { mode: JOIN, nbinds: 2, ..Stage::default() };
            scan.bind_slot[..2].copy_from_slice(&[0, 1]);
            scan.bind_kind[..2].copy_from_slice(&[BIND_RIGHT, BIND_RIGHT]);
            scan.bind_idx[..2].copy_from_slice(&[0, 1]);
            batch.stage(scan, &t0, Some((&ra, None)), &[], None, 0, 1, &totals, &counters, None, &t1).unwrap();
            let cap = 4 * na;
            let t2 = Table::new(slots, cap).unwrap();
            let mut join = Stage { mode: JOIN, nkeys: 1, nbinds: 1, ..Stage::default() };
            join.key_kind[0] = SLOT;
            join.key_slot[0] = 1;
            join.key_rcol[0] = 0;
            join.bind_slot[0] = 2;
            join.bind_kind[0] = BIND_RIGHT;
            join.bind_idx[0] = 1;
            batch.stage(join, &t1, Some((&rb, Some(&ib))), &[], join_screen, 1, 2, &totals, &counters, None, &t2).unwrap();
            let t3 = Table::new(slots, cap).unwrap();
            let mut anti = Stage { mode: ANTI, nkeys: 1, ..Stage::default() };
            anti.key_kind[0] = SLOT;
            anti.key_slot[0] = 2;
            batch.stage(anti, &t2, Some((&rc, Some(&ic))), &[], anti_screen, 2, 3, &totals, &counters, None, &t3).unwrap();
            let t4 = Table::new(slots, cap).unwrap();
            let mut semi = Stage { mode: SEMI, nkeys: 1, ..Stage::default() };
            semi.key_kind[0] = SLOT;
            semi.key_slot[0] = 0;
            semi.key_rcol[0] = 1;
            batch.stage(semi, &t3, Some((&rb, Some(&ib1))), &[], semi_screen, 3, 4, &totals, &counters, None, &t4).unwrap();
            let done = batch.finish().unwrap();
            let got = |t: &Table, n: usize| (0..n).map(|r| [t.column(0, n)[r], t.column(1, n)[r], t.column(2, n)[r]]).collect::<Vec<_>>();
            assert!((2..5).all(|s| (totals.get(s) as usize) <= cap), "the tables held the rows");
            (got(&t2, totals.get(2) as usize), got(&t3, totals.get(3) as usize), got(&t4, totals.get(4) as usize), done.screened)
        };
        let plain = run(None, None, None);
        assert!(!plain.2.is_empty() && plain.2.len() < plain.1.len() && plain.1.len() < plain.0.len(), "every stage keeps some rows and drops some");
        let screened = run(Some(&sb0), Some(&sc0), Some(&sb1));
        assert_eq!((&screened.0, &screened.1, &screened.2), (&plain.0, &plain.1, &plain.2), "the screened stages' rows");
        assert_eq!((plain.3, screened.3), (0, 3), "three stages screened");
        // A filter of no keys: the join makes nothing; over the plain join's rows, the anti-join keeps them all and
        // the semi-join none.
        let refused = run(Some(&none), None, None);
        assert!(refused.0.is_empty(), "a join whose screen refuses every key");
        let all = run(None, Some(&none), Some(&none));
        assert_eq!(all.1, plain.0, "an anti-join whose screen refuses every key keeps every binding");
        assert!(all.2.is_empty(), "a semi-join whose screen refuses every key keeps none");
    }

    /// A relation's index built on the device (decision 0325 step 5) is the host's (`Relation::build_index`): the same
    /// buckets and the same rows in each, in id order, for a key of one column and one of two, over many duplicate
    /// keys. Built once: the next request, in the same batch or a later one, finds it the relation's own.
    #[test]
    fn the_devices_index_of_a_relation_is_the_hosts() {
        // The process's device's builder, where it has one.
        if rerail_accel_gpu::gpu::join::device().is_ok() {
            devices_index_is_the_hosts();
        }
    }

    fn devices_index_is_the_hosts() {
        // Its index (some 1.8 MB) past the megabyte a host block's wrap rounds its used extent up to.
        let n = 200_000;
        let (c0, c1) = (rows(n, 31, 97), rows(n, 32, 13));
        // A device relation's block has room for one index: one relation a key.
        let up = || {
            DevRel::written(2, n, |c, r| if c == 0 { c0[r] } else { c1[r] }).unwrap()
        };
        let (dev0, dev1) = (up(), up());
        // A host relation in its block, bound before its index was added: a block without a slab of its own is bound
        // by a wrap of its used extent, which the index's room lies past. And the host's own builder's, the reference.
        let vals: Vector<i64> = (0..n).flat_map(|i| [c0[i], c1[i]]).collect();
        let host_rows = || DevRel::in_block(&crate::code_rule_dsl::facts::rows::anon_in_block(2, &vals), 2).unwrap();
        let (placed, host) = (host_rows(), host_rows());
        for (dev, cols) in [(&dev0, vec![0usize]), (&dev1, vec![1, 0]), (&placed, vec![0]), (&placed, vec![1, 0])] {
            let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = Batch::new().unwrap();
            let ix = batch.index(dev, &cols).unwrap();
            assert!(ix.built && ix.fresh.is_none(), "built in the relation's own block");
            let again = batch.index(dev, &cols).unwrap();
            assert!(!again.built && again.index == ix.index, "one build a batch");
            batch.finish().unwrap();
            let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
            let (r, h) = (dev.relation(), host.relation());
            assert_eq!(r.find_index(&key, n as u32), Some(ix.index as usize), "marked built once the batch is done");
            let hosts = if let Some(i) = h.find_index(&key, n as u32) {
                i
            } else {
                let home = host.home.as_ref().unwrap();
                // SAFETY: one thread; the rows are written.
                let room = unsafe { h.try_reserve_index(&home.block, &key, n as u32) }.unwrap();
                unsafe {
                    h.build_index(&room);
                    h.index_built(&room);
                }
                room.index
            };
            let (d, w) = (r.index_at(ix.index as usize), h.index_at(hosts));
            // The case is a GPU's buffer binding: the host's reads its block where it lies, and a CPU device binds a
            // block's whole reservation (`Block::device_buffer`), which no index is past.
            if std::ptr::eq(dev, &placed) && !rerail_accel_gpu::gpu::join::device().unwrap().is_cpu() {
                let end = dev.home.as_ref().unwrap().block.offset_of(d.rows.as_slice().as_ptr()) + 4 * n;
                // A device binds a block by a wrap of its used extent; the host (the CPU device) by its whole
                // reservation, which no index outgrows (`Block::device_buffer`): there the case cannot arise.
                if rerail_accel_gpu::gpu::join::device().is_ok_and(|d| d.is_cpu()) {
                    assert!(end as u64 <= placed.buffer.buffer.length(), "the host's bind holds the index: its block's whole reservation");
                } else {
                    assert!(end as u64 > placed.buffer.buffer.length(), "the case: the index past the buffer its relation was bound by");
                }
            }
            assert_eq!(d.mask, w.mask);
            assert_eq!(d.offs.as_slice(), w.offs.as_slice(), "{cols:?}: the buckets");
            assert_eq!(d.rows.as_slice(), w.rows.as_slice(), "{cols:?}: each bucket's rows, in id order");
            assert_eq!(d.marks.as_slice(), w.marks.as_slice(), "{cols:?}: each place's mark (decision 0671)");
            let _evaluation_later = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut later = Batch::new().unwrap();
            let found = later.index(dev, &cols).unwrap();
            assert!(!found.built && found.index == ix.index, "a later batch finds it");
            later.finish().unwrap();
        }
    }

    /// An index one batch builds, its work committed and the batch not finished (a level's wave), is taken by another
    /// batch's probe, not built again: one entry in the relation's directory, and the taker's reads are the index's.
    /// One not yet committed is not taken (its work could run after the taker's): the taker builds its own, and
    /// whichever batch finishes second gives its back. A delta read in place has an index of its own rows, not the
    /// first rows' of its count.
    #[test]
    fn a_batch_takes_an_index_another_batch_has_committed() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 20_000;
        let (c0, c1) = (rows(n, 41, 97), rows(n, 42, 13));
        let vals: Vec<i64> = (0..n).flat_map(|i| [c0[i], c1[i]]).collect();
        let held = crate::code_rule_dsl::facts::rows::anon_in_block(2, &vals);
        let placed = DevRel::in_block(&held, 2).unwrap();
        let r = placed.relation();
        let count =|| r.nindex.load(std::sync::atomic::Ordering::Relaxed);
        // Committed: taken.
        let mut builder = Batch::new().unwrap();
        let built = builder.index(&placed, &[0]).unwrap();
        assert!(built.built);
        builder.commit_open().unwrap();
        let mut taker = Batch::new().unwrap();
        let taken = taker.index(&placed, &[0]).unwrap();
        assert!(!taken.built && taken.index == built.index, "taken, not built again");
        assert_eq!(count(), 1);
        taker.finish().unwrap();
        builder.finish().unwrap();
        assert_eq!(r.find_index(&[0], n as u32), Some(built.index as usize));
        // Taken, and the same index built by the host meanwhile (it finds none marked): the builder, done first, keeps
        // its own, which the taker's work may not have read yet. Given back, its entry in the directory was cleared,
        // and a taker's probes read an empty index.
        let mut builder = Batch::new().unwrap();
        let built = builder.index(&placed, &[0, 1]).unwrap();
        builder.commit_open().unwrap();
        let mut taker = Batch::new().unwrap();
        let taken = taker.index(&placed, &[0, 1]).unwrap();
        assert!(!taken.built && taken.index == built.index, "taken");
        let home = placed.home.as_ref().unwrap();
        let hosts = {
            let _lock = home.ix.lock().unwrap();
            // SAFETY: under the block's index lock; the rows are written.
            let room = unsafe { r.try_reserve_index(&home.block, &[0, 1], n as u32) }.unwrap();
            unsafe {
                r.build_index(&room);
                r.index_built(&room);
            }
            room.index
        };
        builder.finish().unwrap();
        let ix = r.index_at(built.index as usize);
        assert!(ix.ncols == 2 && ix.state != rerail_blocks::relation::DEAD && ix.offs.len() == r.index_at(hosts).offs.len(), "a taken index kept by its builder");
        assert_eq!(ix.rows.as_slice().len(), n, "its rows");
        taker.finish().unwrap();
        // Not committed: each builds its own, and the second to finish gives its back.
        let (mut a, mut b) = (Batch::new().unwrap(), Batch::new().unwrap());
        let (ia, ib) = (a.index(&placed, &[1]).unwrap(), b.index(&placed, &[1]).unwrap());
        assert!(ia.built && ib.built && ia.index != ib.index, "an uncommitted build is not taken");
        a.finish().unwrap();
        b.finish().unwrap();
        assert_eq!(r.find_index(&[1], n as u32), Some(ia.index as usize));
        let ix = r.index_at(ib.index as usize);
        assert_eq!((ix.ncols, ix.state), (0, rerail_blocks::relation::DEAD), "the second given back");
        // A second build another batch took, whose builder finds the first built when it finishes: its room is kept,
        // as the taker's stages may still be queued to read it (`InFlight::lent`). A key no build above marked (the
        // host's [0, 1] is).
        let (mut x, mut a) = (Batch::new().unwrap(), Batch::new().unwrap());
        let ix_x = x.index(&placed, &[1, 0]).unwrap();
        let ix_a = a.index(&placed, &[1, 0]).unwrap();
        assert!(ix_x.built && ix_a.built && ix_x.index != ix_a.index);
        a.commit_open().unwrap();
        let mut t = Batch::new().unwrap();
        let ix_t = t.index(&placed, &[1, 0]).unwrap();
        assert!(!ix_t.built && ix_t.index == ix_a.index, "the committed build taken");
        x.finish().unwrap();
        a.finish().unwrap();
        t.finish().unwrap();
        assert_eq!(r.find_index(&[1, 0], n as u32), Some(ix_x.index as usize));
        assert_ne!(r.index_at(ix_a.index as usize).state, rerail_blocks::relation::DEAD, "a taken build's room kept");
        // A delta read in place (its rows `from..`): its own index, though its count is that of the first rows'.
        let half = n / 2;
        let first = DevRel::in_block_from(&held, 2, 0, half).unwrap();
        let delta = DevRel::in_block_from(&held, 2, half, half).unwrap();
        let mut batch = Batch::new().unwrap();
        let (i0, i1) = (batch.index(&first, &[0]).unwrap(), batch.index(&delta, &[0]).unwrap());
        assert!(i0.built && i1.built && i0.index != i1.index, "the delta's index is its own");
        batch.finish().unwrap();
        let rows_of = |i: u32| {
            let mut v = r.index_at(i as usize).rows.as_slice().to_vec();
            v.sort_unstable();
            v
        };
        assert_eq!(rows_of(i0.index), (0..half as u32).collect::<Vec<_>>());
        assert_eq!(rows_of(i1.index), (half as u32..n as u32).collect::<Vec<_>>(), "the delta's rows");
    }

    /// A program stopped where a size script's claim passed its arena (decision 0603 step 5) may stop at any level,
    /// before an index's builder ran: the index is not marked built, and a batch that took it from the builder's
    /// committed work fails (its strata on the CPU), as one whose builder the device failed. The bench's wrong
    /// findings (C409, F823, PYI047 by turns) were CPU probes of such an index, its buckets never written.
    #[test]
    fn an_index_whose_program_stopped_at_its_arena_is_not_built() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 20_000;
        let (c0, c1) = (rows(n, 41, 97), rows(n, 42, 13));
        let vals: Vec<i64> = (0..n).flat_map(|i| [c0[i], c1[i]]).collect();
        let held = crate::code_rule_dsl::facts::rows::anon_in_block(2, &vals);
        let placed = DevRel::in_block(&held, 2).unwrap();
        let r = placed.relation();
        let mut builder = Batch::new().unwrap();
        let built = builder.index(&placed, &[0]).unwrap();
        assert!(built.built);
        builder.commit_open().unwrap();
        let mut taker = Batch::new().unwrap();
        let taken = taker.index(&placed, &[0]).unwrap();
        assert!(!taken.built && taken.index == built.index, "taken from the builder's committed work");
        builder.stop_programs_as_arena_full();
        assert!(taker.finish().is_err(), "a batch that read the index its builder's program stopped before fails");
        builder.finish().unwrap();
        assert_eq!(r.find_index(&[0], n as u32), None, "not marked built");
        let ix = r.index_at(built.index as usize);
        assert_eq!((ix.ncols, ix.state), (0, rerail_blocks::relation::DEAD), "its room given back");
        // Built again by the next batch that probes the key, whole.
        let mut again = Batch::new().unwrap();
        let rebuilt = again.index(&placed, &[0]).unwrap();
        assert!(rebuilt.built);
        again.finish().unwrap();
        assert_eq!(r.find_index(&[0], n as u32), Some(rebuilt.index as usize));
    }

    /// Decision 0384 steps 7 and 8: a fork (a second relation started from frozen rows whose writer another took), and
    /// a fork of it, is bound as one relation, nothing merged: the kernels read its bases' rows down its chain
    /// (`rel_get`), and the device's index of it is the host's, over every id.
    #[test]
    fn the_device_reads_a_fork_through_its_base() {
        use crate::code_rule_dsl::facts::rows::Rows as FactRows;
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let n = 5_000;
        let (c0, c1) = (rows(n, 31, 97), rows(n, 32, 13));
        let vals = |lo: usize, hi: usize| -> Vector<i64> { (lo..hi).flat_map(|i| [c0[i], c1[i]]).collect() };
        let mut start = FactRows::new(2);
        // A test's rows
        start.extend_from_slice(&vals(0, 3_000));
        let kept = start.freeze(3_000);
        let mut first = kept.shared(3_000);
        let mut fork = kept.shared(3_000);
        // A test's rows
        first.extend_from_slice(&vals(3_000, 3_100));
        // A test's rows
        fork.extend_from_slice(&vals(3_000, 4_000));
        // A fork of the fork (step 8): frozen, its writer taken, forked again.
        let kept = fork.freeze(4_000);
        let mut again = kept.shared(4_000);
        let mut fork = kept.shared(4_000);
        // A test's rows
        again.extend_from_slice(&vals(0, 10));
        // A test's rows
        fork.extend_from_slice(&vals(4_000, n));
        let b = fork.in_block().expect("bound");
        assert!(b.relation().continues() && b.relation().base().is_some_and(|r| r.continues()), "a continuation of a continuation");
        assert!(b.rows == n as u32, "a continuation bound whole");
        let dev = DevRel::in_block(&b, 2).unwrap();
        let mut host = FactRows::new(2);
        // A test's rows
        host.extend_from_slice(&vals(0, n));
        let host = DevRel::in_block(&host.in_block().unwrap(), 2).unwrap();
        for cols in [vec![0usize], vec![1, 0]] {
            let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
            let mut batch = Batch::new().unwrap();
            let ix = batch.index(&dev, &cols).unwrap();
            assert!(ix.built && ix.fresh.is_none(), "built in the fork's own block");
            batch.finish().unwrap();
            let key: Vec<u16> = cols.iter().map(|&c| c as u16).collect();
            let (r, h) = (dev.relation(), host.relation());
            let hosts = {
                let home = host.home.as_ref().unwrap();
                // SAFETY: one thread; the rows are written.
                let room = unsafe { h.try_reserve_index(&home.block, &key, n as u32) }.unwrap();
                unsafe {
                    h.build_index(&room);
                    h.index_built(&room);
                }
                room.index
            };
            let (d, w) = (r.index_at(ix.index as usize), h.index_at(hosts));
            assert_eq!(d.offs.as_slice(), w.offs.as_slice(), "{cols:?}: the buckets");
            assert_eq!(d.rows.as_slice(), w.rows.as_slice(), "{cols:?}: each bucket's rows, in id order");
            assert_eq!(d.marks.as_slice(), w.marks.as_slice(), "{cols:?}: each place's mark (decision 0671)");
        }
    }

    /// Decision 0353 step 6: a relation of a kept relation and rows of a run's block after it is bound as one
    /// relation through links, nothing merged; the kernels read the kept rows in the far block bound beside the
    /// relation's (`rel_get`'s `far`). The device's index of it is the host's over the same rows in one relation, and
    /// a copy of it reads every row.
    #[test]
    fn the_device_reads_a_chain_through_its_far_base() {
        use crate::code_rule_dsl::facts::rows::{Life, Rows as FactRows};
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        // An evaluation of the launch budget: every launch counts in one (the ledger refuses a launch outside one).
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 5_000;
        let (c0, c1) = (rows(n, 41, 97), rows(n, 42, 13));
        let vals = |lo: usize, hi: usize| -> Vec<i64> { (lo..hi).flat_map(|i| [c0[i], c1[i]]).collect() };
        let mut kept = FactRows::living(2, Life::Kept);
        // A test's rows
        kept.extend_from_slice(&vals(0, 3_000));
        let mut chain = kept.freeze(3_000);
        let mut run = FactRows::living(2, Life::Run);
        // A test's rows
        run.extend_from_slice(&vals(3_000, n));
        chain.append_part(run.last_in_block().unwrap().part.unwrap());
        let b = chain.in_block().expect("bound");
        assert!(b.far().is_some() && b.rows == n as u32, "a chain bound whole, its base in another block");
        let dev = DevRel::in_block(&b, 2).unwrap();
        let mut host = FactRows::new(2);
        // A test's rows
        host.extend_from_slice(&vals(0, n));
        let host = DevRel::in_block(&host.in_block().unwrap(), 2).unwrap();
        for cols in [vec![0usize], vec![1, 0]] {
            let mut batch = Batch::new().unwrap();
            let ix = batch.index(&dev, &cols).unwrap();
            assert!(ix.built, "built in the chain's block");
            batch.finish().unwrap();
            let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
            let (r, h) = (dev.relation(), host.relation());
            let hosts = {
                let home = host.home.as_ref().unwrap();
                // SAFETY: one thread; the rows are written.
                let room = unsafe { h.try_reserve_index(&home.block, &key, n as u32) }.unwrap();
                unsafe {
                    h.build_index(&room);
                    h.index_built(&room);
                }
                room.index
            };
            let (d, w) = (r.index_at(ix.index as usize), h.index_at(hosts));
            assert_eq!(d.offs.as_slice(), w.offs.as_slice(), "{cols:?}: the buckets");
            assert_eq!(d.rows.as_slice(), w.rows.as_slice(), "{cols:?}: each bucket's rows, in id order");
        }
        // Every row, read through the chain by a copy into a table.
        let out = Table::new(2, n).unwrap();
        let mut batch = Batch::new().unwrap();
        batch.copy(Rows::Rel(&dev), n, None, &[Col::From(0), Col::From(1)], Rows::Table(&out), 0, None).unwrap();
        batch.finish().unwrap();
        assert_eq!(out.column(0, n), &c0[..], "column 0, down the chain");
        assert_eq!(out.column(1, n), &c1[..], "column 1, down the chain");
    }

    /// Decision 0353 step 6: a relation whose index directory is full gets its next index in a device block of its
    /// own, on a link there that reads the relation as its far base; nothing is copied and the stratum is not
    /// refused. The index is the host's over the same rows.
    #[test]
    fn an_index_past_a_full_directory_goes_in_a_block_beside() {
        use crate::code_rule_dsl::facts::rows::Rows as FactRows;
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        // An evaluation of the launch budget: every launch counts in one (the ledger refuses a launch outside one).
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let n = 2_000;
        let cs: Vec<Vector<i64>> = (0..4).map(|c| rows(n, 51 + c as u64, 37 + 11 * c as i64)).collect();
        let vals: Vec<i64> = (0..n).flat_map(|i| cs.iter().map(move |c| c[i])).collect();
        let mut held = FactRows::new(4);
        // A test's rows
        held.extend_from_slice(&vals);
        let dev = DevRel::in_block(&held.in_block().unwrap(), 4).unwrap();
        let mut keys: Vec<Vec<usize>> = (0..4).map(|c| vec![c]).collect();
        keys.extend((0..4).flat_map(|a| (0..4).filter(move |&b| b != a).map(move |b| vec![a, b])));
        keys.push(vec![0, 1, 2]);
        assert_eq!(keys.len(), rerail_blocks::relation::ADDED_INDEXES + 1);
        let mut host = FactRows::new(4);
        // A test's rows
        host.extend_from_slice(&vals);
        let host = DevRel::in_block(&host.in_block().unwrap(), 4).unwrap();
        for (i, cols) in keys.iter().enumerate() {
            let mut batch = Batch::new().unwrap();
            let ix = batch.index(&dev, cols).unwrap();
            batch.finish().unwrap();
            assert_eq!(ix.fresh.is_some(), i == rerail_blocks::relation::ADDED_INDEXES, "{cols:?}: in the relation's own directory while it has room");
            if ix.fresh.is_none() {
                continue;
            }
            let beside = ix.of(&dev);
            assert!(beside.far.is_some(), "a link whose far base is the relation");
            let key: Vec<u16> = cols.iter().map(|&c| c as u16).collect();
            let h = host.relation();
            let hosts = {
                let home = host.home.as_ref().unwrap();
                // SAFETY: one thread; the rows are written.
                let room = unsafe { h.try_reserve_index(&home.block, &key, n as u32) }.unwrap();
                unsafe {
                    h.build_index(&room);
                    h.index_built(&room);
                }
                room.index
            };
            let (d, w) = (beside.relation().index_at(ix.index as usize), h.index_at(hosts));
            assert_eq!(d.offs.as_slice(), w.offs.as_slice(), "{cols:?}: the buckets");
            assert_eq!(d.rows.as_slice(), w.rows.as_slice(), "{cols:?}: each bucket's rows, in id order");
        }
    }

    /// Decision 0325 step 3: relations read where they lie in their blocks, with dead rows marked by a delta's dead
    /// bits (`Rows::in_block_dead`), as a maintained relation's kills of the rows it shares. A scan, a keyed join
    /// (through the device's own index of the relation) and an anti-join skip the dead rows: the nested loops'
    /// rows over the live ones.
    #[test]
    fn stages_skip_the_dead_rows_of_relations_in_their_blocks() {
        use crate::code_rule_dsl::facts::rows::Rows;
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let (na, nb, nc) = (2000, 3000, 500);
        let (a0, a1) = (rows(na, 21, 3000), rows(na, 22, 200));
        let (b0, b1) = (rows(nb, 23, 200), rows(nb, 24, 3000));
        let c0 = rows(nc, 25, 3000);
        // Dead: every third row of `a`, every fifth of `b`, every other of `c`.
        let dead = |n: usize, every: usize| {
            let mut w = vec![0u64; n.div_ceil(64)];
            (0..n).step_by(every).for_each(|i| w[i >> 6] |= 1 << (i & 63));
            w
        };
        let is_dead = |w: &[u64], i: usize| w[i >> 6] >> (i & 63) & 1 == 1;
        let (da, db, dc) = (dead(na, 3), dead(nb, 5), dead(nc, 2));
        let placed = |cols: &[&Vector<i64>], d: &[u64]| {
            let (n, k) = (cols[0].len(), cols.len());
            let mut r = Rows::new(k);
            r.extend_from_slice(&(0..n).flat_map(|i| cols.iter().map(move |c| c[i])).collect::<Vec<_>>());
            let b = r.in_block_dead(d).expect("the dead rows' delta");
            assert!(b.dead > 0);
            (DevRel::in_block(&b, k).unwrap(), r)
        };
        let ((ra, _ka), (rb, _kb), (rc, _kc)) = (placed(&[&a0, &a1], &da), placed(&[&b0, &b1], &db), placed(&[&c0], &dc));
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        let ib = batch.index(&rb, &[0]).unwrap();
        let ic = batch.index(&rc, &[0]).unwrap();
        let slots = 3;
        let totals = Words::zeroed(4).unwrap();
        totals.set(0, 1);
        let counters = Words::zeroed(4).unwrap();
        let t0 = Table::one(&mut WordsSlab::new(), slots, &[]).unwrap();
        let t1 = Table::new(slots, na).unwrap();
        let mut scan = Stage { mode: JOIN, nbinds: 2, ..Stage::default() };
        scan.bind_slot[..2].copy_from_slice(&[0, 1]);
        scan.bind_kind[..2].copy_from_slice(&[BIND_RIGHT, BIND_RIGHT]);
        scan.bind_idx[..2].copy_from_slice(&[0, 1]);
        batch.stage(scan, &t0, Some((&ra, None)), &[], None, 0, 1, &totals, &counters, None, &t1).unwrap();
        batch.finish().unwrap();
        let live_a: Vector<usize> = (0..na).filter(|&i| !is_dead(&da, i)).collect();
        assert_eq!(totals.get(1) as usize, live_a.len(), "the scan's rows are the live ones");
        let mut want2: Vector<[i64; 3]> = rerail_blocks::vector::Vector::new();
        for &i in &live_a {
            for j in (0..nb).filter(|&j| !is_dead(&db, j)) {
                if b0[j] == a1[i] {
                    want2.push([a0[i], a1[i], b1[j]]);
                }
            }
        }
        let t2 = Table::new(slots, want2.len().max(1)).unwrap();
        let mut join = Stage { mode: JOIN, nkeys: 1, nbinds: 1, ..Stage::default() };
        join.key_kind[0] = SLOT;
        join.key_slot[0] = 1;
        join.key_rcol[0] = 0;
        join.bind_slot[0] = 2;
        join.bind_kind[0] = BIND_RIGHT;
        join.bind_idx[0] = 1;
        batch.stage(join, &t1, Some((&rb, Some(&ib))), &[], None, 1, 2, &totals, &counters, None, &t2).unwrap();
        let t3 = Table::new(slots, want2.len().max(1)).unwrap();
        let mut anti = Stage { mode: ANTI, nkeys: 1, ..Stage::default() };
        anti.key_kind[0] = SLOT;
        anti.key_slot[0] = 2;
        batch.stage(anti, &t2, Some((&rc, Some(&ic))), &[], None, 2, 3, &totals, &counters, None, &t3).unwrap();
        batch.finish().unwrap();
        let got = |t: &Table, n: usize| (0..n).map(|r| [t.column(0, n)[r], t.column(1, n)[r], t.column(2, n)[r]]).collect::<Vec<_>>();
        assert_eq!(got(&t2, totals.get(2) as usize), want2, "the join's rows: live rows of both");
        let live_c: std::collections::HashSet<i64> = (0..nc).filter(|&i| !is_dead(&dc, i)).map(|i| c0[i]).collect();
        let want3: Vector<[i64; 3]> = want2.iter().copied().filter(|r| !live_c.contains(&r[2])).collect();
        assert_eq!(got(&t3, totals.get(3) as usize), want3, "a dead row of `c` does not hold a binding back");
        let all_c: std::collections::HashSet<i64> = c0.iter().copied().collect();
        assert!(want2.iter().filter(|r| !all_c.contains(&r[2])).count() < want3.len(), "the test reaches a dead row of `c`");
        assert!(want2.len() > 500, "{}", want2.len());
    }

    /// A table's rows over two of its three slots made distinct on the device: the first of equal rows, in order.
    #[test]
    fn head_rows_made_distinct_keep_the_first_of_each_in_order() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let (cap, n) = (5000, 4321);
        let a = rows(cap, 7, 40);
        let b = rows(cap, 11, 30);
        let c = rows(cap, 13, 1000);
        let t = Table::new(3, cap).unwrap();
        // SAFETY: the table holds 3 * cap values and nothing else refers to it yet.
        let v = unsafe { std::slice::from_raw_parts_mut(t.buffer.buffer.contents().cast::<i64>(), 3 * cap) };
        v[..cap].copy_from_slice(&c);
        v[cap..2 * cap].copy_from_slice(&a);
        v[2 * cap..].copy_from_slice(&b);
        let totals = Words::zeroed(2).unwrap();
        totals.set(0, n as u32);
        let out = Table::new(2, cap).unwrap();
        let _evaluation_batch = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        batch.dedup(&t, &[2, 1], 0, 1, &totals, &out).unwrap();
        batch.finish().unwrap();
        let mut seen = std::collections::HashSet::new();
        let want: Vec<(i64, i64)> = (0..n).map(|x| (b[x], a[x])).filter(|r| seen.insert(*r)).collect();
        let got_n = totals.get(1) as usize;
        let got: Vec<(i64, i64)> = (0..got_n).map(|x| (out.column(0, got_n)[x], out.column(1, got_n)[x])).collect();
        assert!(want.len() < n && want.len() > 100);
        assert_eq!(got, want);
    }

    /// Decision 0679: a program cut from the one before it (`Batch::cut`, a block reached through a wrap made since)
    /// reads what that one wrote, its placed table and its count. With a first arena of 16 bytes, the first program's
    /// size script parks, and the program goes on only at `finish`, its arena mapped further; the second, launched at
    /// once, copied by a count of none, and nothing ran it again (a waved stratum's heads, placed from its joins' rows,
    /// were never written, and the host took its rooms' old bytes as rows). Held until the first is whole, it copies
    /// every row the first made.
    #[test]
    fn a_program_cut_from_one_that_parks_reads_its_rows() {
        if rerail_accel_gpu::gpu::join::device().is_err() {
            return;
        }
        let _sizes = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_PROGRAM_ARENA", "16")]);
        let (cap, n) = (5000, 4321);
        let a = rows(cap, 7, 40);
        let b = rows(cap, 11, 30);
        let t = Table::new(3, cap).unwrap();
        // SAFETY: the table holds 3 * cap values and nothing else refers to it yet.
        let v = unsafe { std::slice::from_raw_parts_mut(t.buffer.buffer.contents().cast::<i64>(), 3 * cap) };
        v[..cap].fill(0);
        v[cap..2 * cap].copy_from_slice(&a);
        v[2 * cap..].copy_from_slice(&b);
        let totals = Words::zeroed(2).unwrap();
        totals.set(0, n as u32);
        let out = Table::new(2, cap).unwrap();
        let _evaluation = rerail_accel::gpu::launch::LaunchScope::enter();
        let mut batch = Batch::new().unwrap();
        batch.arena_reserved(true);
        // The first program: the distinct rows, placed in its arena by its size script.
        let distinct = batch.table(2, cap).unwrap();
        batch.dedup(&t, &[2, 1], 0, 1, &totals, &distinct).unwrap();
        // The second, cut from it: its rows copied by its count.
        batch.cut("the test's second program").unwrap();
        batch.copy(Rows::Table(&distinct), cap, Some((1, &totals)), &[Col::From(0), Col::From(1)], Rows::Table(&out), 0, None).unwrap();
        let done = batch.finish().unwrap();
        assert!(done.remaps > 0 && done.programs >= 2, "the first program parked at its arena, the second cut from it: {:?}", (done.remaps, done.programs));
        let mut seen = std::collections::HashSet::new();
        let want: Vec<(i64, i64)> = (0..n).map(|x| (b[x], a[x])).filter(|r| seen.insert(*r)).collect();
        let got_n = totals.get(1) as usize;
        assert_eq!(got_n, want.len(), "the first program's count");
        let got: Vec<(i64, i64)> = (0..got_n).map(|x| (out.column(0, got_n)[x], out.column(1, got_n)[x])).collect();
        assert_eq!(got, want, "the second program copied the first's rows");
    }

}

/// A lattice relation's key map where it lies (decision 0384 step 5, `setfix::keys::KeyMap`): its block, its slots'
/// offset there, and how many slots (a power of two).
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) struct LatMap<'a> {
    pub(in crate::code_rule_dsl) home: &'a std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>,
    pub(in crate::code_rule_dsl) at: usize,
    pub(in crate::code_rule_dsl) places: usize,
    /// Its slots' bytes, from `at`.
    pub(in crate::code_rule_dsl) bytes: usize,
    /// The head whose map this is, where it grows as its program's rounds reach it (`Grown::maps`): a fold of it is
    /// re-pointed at its map grown.
    pub(in crate::code_rule_dsl) grows: Option<usize>,
    /// A set head's dedup statistics (`Words::stats`): its rounds' counts, its batch's registers and filter, and its
    /// held rows' filter, which its placings add to.
    pub(in crate::code_rule_dsl) stats: Option<&'a Words>,
    /// A set head's map's codec (decision 0747, step 3; the kernels' `SET_*`): `SET_IDFP` (a lattice's map too), or a
    /// packed one, its rows packed by `key` (`set_codec`).
    pub(in crate::code_rule_dsl) codec: u32,
    pub(in crate::code_rule_dsl) key: Option<&'a SortKey>,
    /// A set head's dedup's method, its selector's (`SetMethod`).
    pub(in crate::code_rule_dsl) method: SetMethod,
    /// Whether its dedup reads its held filter before its map (decision 0747, step 6: `Filtered`), its selector's:
    /// its words' bit 8 (`DEDUP_FILTERED`), on in a round its hash pass estimates few of its rows held.
    pub(in crate::code_rule_dsl) filtered: bool,
}

/// A set head's dedup's method, as its selector chose it (decision 0747, step 5: `setfix::device::choose`): its words'
/// `sorted` bits 0..4 (the kernels' `dedup_method`). `Claim`: a table of places every candidate claims; `Proven`: every candidate its
/// key's first (each rule's rows distinct, one rule into the head); `One`: its first candidate alone (every row the
/// same). The last two claim nothing: their hashes are kept for their held probe and their placing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::code_rule_dsl) enum SetMethod {
    #[default]
    Claim,
    Proven,
    One,
}

impl SetMethod {
    /// Its words' `sorted` bits.
    fn bits(self) -> u32 {
        match self {
            SetMethod::Claim => 0,
            SetMethod::Proven => 3,
            SetMethod::One => 4,
        }
    }
}

/// A set head's map's codecs (the kernels' `SET_*`), its slot's words and its codec by its key's bits: the one
/// definition every engine's dedup reads (`rerail_join_classes::dedup`, decision 0747).
pub(in crate::code_rule_dsl) use rerail_join_classes::dedup::{SET_IDFP, SET_P32, SET_P64, set_codec, set_slot};

/// A lattice the device folds by (`Batch::lattice_fold`): 0 min, 1 max, 2 flat, 3 shortlex (its values arena texts,
/// decision 0307); its top; `widen`'s count.
#[derive(Clone, Copy, Debug)]
pub(in crate::code_rule_dsl) struct LatCode {
    pub(in crate::code_rule_dsl) code: u32,
    pub(in crate::code_rule_dsl) top: i64,
    pub(in crate::code_rule_dsl) after: Option<u32>,
}

/// A fold's level (`Batch::lattice_fold`): a round the host knows, or slot 0 of a program's round word
/// (`Batch::round_end`).
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) enum LatLevel<'a> {
    Round(u32),
    Word(&'a Words),
}

/// What a fold does to its key map first: nothing, empty it (new, its words not written), or empty it and place
/// every key of the old one in it (grown).
#[derive(Clone, Copy)]
pub(in crate::code_rule_dsl) enum MapFirst<'a> {
    Ready,
    Clear,
    Grow(LatMap<'a>),
}

#[repr(C)]
#[derive(Clone, Copy)]
struct LatParams { top: i64, n: u32, had: u32, nkeys: u32, code: u32, after: u32, pmask: u32, hmask: u32, level: u32, omask: u32, counted: u32,
                   r_at: u64, r_rows_at: u64, h_at: u64, h0_at: u64 }

const _: () = assert!(std::mem::size_of::<LatParams>() == 80);

impl Batch {
    /// A lattice relation's round (decision 0124): the `n` rows of `u` (its key's `nkeys` columns, then the value)
    /// folded by key into `r`, the relation itself (`had` rows held, one live row a key), through its key map `map`
    /// (decision 0384 step 5), which `first` empties or grows first. A held key's row is updated where it lies; a new
    /// key's row is written at `had` on (room the caller reserved for `n` more) and its slot put in the map. Each
    /// changed key's row (key and value) into `delta`. `counters`: `[changed, new]`. `level`: where the relation keeps
    /// levels (decision 0311), the round, written to a changed or new key's slot. A live relation (`DevRel::live`, a
    /// program's rounds: decision 0603 step 3) holds its rows as the device claimed them, not `had`; its map is ready.
    /// A placed `u` (`Batch::table`, its rows `count`'s) has its places placed with it and `delta` placed by its
    /// room, at the fold's level's start (decision 0603 step 5d): a power of two of twice its rows, and their mask.
    #[allow(clippy::too_many_arguments)]
    /// Code 3 compares its values' texts in `arena`, which holds every value the fold reads.
    pub(in crate::code_rule_dsl) fn lattice_fold(&mut self, u: &Table, n: usize, r: &DevRel, had: usize, nkeys: usize, lat: LatCode, map: LatMap<'_>,
                                                 first: MapFirst<'_>, counters: &Words, delta: &Table, arena: Option<&Arena>, level: Option<LatLevel<'_>>, count: Option<(&Words, usize)>) -> Result<(), Error> {
        assert!(lat.code != 3 || arena.is_some(), "a shortlex fold reads its values' texts");
        assert!(!r.live || matches!(first, MapFirst::Ready), "a live relation's fold into a map made before its rounds");
        assert!(nkeys < MAX_KEYS && u.cap == n && delta.cap == n && u.placed() == delta.placed() && (count.is_some() || !u.placed()));
        // A live relation's keys are at most its bound, which its map holds at half full (its gate's).
        assert!(map.places.is_power_of_two() && (r.live || 2 * n <= map.places), "a key map of {} slots for {n} rows", map.places);
        let pplaces = (2 * n).next_power_of_two().max(16);
        let mut p = LatParams { top: lat.top, n: n as u32, had: had as u32, nkeys: nkeys as u32, code: lat.code, after: lat.after.unwrap_or(NONE), pmask: (pplaces - 1) as u32,
                                hmask: (map.places - 1) as u32, level: match level { Some(LatLevel::Round(l)) => l, _ => 0 }, omask: 0,
                                counted: u32::from(count.is_some()) | if r.live { 2 } else { 0 } | if matches!(level, Some(LatLevel::Word(_))) { 4 } else { 0 },
                                r_at: r.at, r_rows_at: r.rows_at(), h_at: map.at as u64, h0_at: 0 };
        // Its rows are written by the fold, through the writer (decision 0463): checked when the batch is done.
        self.writes(r, "a lattice's held rows");
        // The map's block as it is now (reaching its slots), kept until the work completes.
        self.writes_map(&map);
        let hb = bound(map.home)?;
        // Its rows written in place, bounded by their chunks (decision 0463): checked when the work completes.
        self.writes(r, "a lattice's held rows");
        // Queued in the batch's level as one job (decision 0603): its map emptied (and grown), its places emptied,
        // claimed, each key's best row chosen, merged: the program's phases, in that order.
        // Its places, its keys' chosen rows and their flags: placed in the arena where `u` is, three arrays of its
        // places (`HPlace`), its rows' room and its mask its script's.
        let placed = u.placed();
        let bytes = if placed { 16 } else { 4 * pplaces };
        let (places, chosen, flags) = (self.scratch(bytes)?, self.scratch(bytes)?, self.scratch(bytes)?);
        let mut job = Job::new(JobKind::Lattice, 0, Stage::default());
        job.reads_placed(u, &[(4, LP_N)]);
        if placed {
            job.makes_placed(delta, &[]);
            job.o_rows = Some(OutRows::InRoom);
            job.h_place = Some(HPlace { block: 4, places: None, mask: LP_PMASK, arrays: 3 });
        }
        job.desc.l = u.reach_by(&mut job, false)?;
        job.desc.a = places.reach(&mut job, 0, true)?;
        job.desc.totals = chosen.reach(&mut job, 0, true)?;
        job.desc.h = flags.reach(&mut job, 0, true)?;
        job.desc.s = job.reach(&r.wrap()?, 0, true)?;
        job.desc.vc = job.reach(&hb.buffer, 0, true)?;
        job.desc.o = delta.reach_by(&mut job, true)?;
        job.desc.counters = counters.reach(&mut job, 0, true)?;
        let a: Buffer = arena.map_or_else(|| self.dummy.buffer.clone(), |a| a.buffer());
        // Its values' texts, read only (`lat_text_less`).
        job.desc.v = job.reach(&a, 0, false)?;
        let mut maps = [0usize; 2];
        if !matches!(first, MapFirst::Ready) {
            maps[0] = map.places;
            if let MapFirst::Grow(old) = first {
                p.omask = (old.places - 1) as u32;
                p.h0_at = old.at as u64;
                let ob = bound(old.home)?;
                job.desc.g = job.reach(&ob.buffer, 0, false)?;
                job.own.push(ob);
                maps[1] = old.places;
            }
        }
        // The round's word, slot 0 (`counted & 4`), where the map is ready (no old map read).
        if let Some(LatLevel::Word(w)) = level {
            job.desc.g = w.reach(&mut job, 0, false)?;
        }
        job.desc.g = if job.desc.g == 0 { job.desc.l } else { job.desc.g };
        let (l, o) = (u.key(job.desc.l), delta.key(job.desc.o));
        let mut reads = vec![l, job.desc.v];
        if let Some((w, slot)) = count {
            let wa = w.reach(&mut job, 0, false)?;
            job.desc.cnt = wa + 4 * slot as u64;
            job.rows = Some((job.desc.cnt, 0));
            reads.push(wa);
        }
        job.p = Some(lat_bytes(&p).to_vec());
        job.lat = map.grows.map(|h| (h, false));
        (job.count, job.clear, job.lattice) = (n, pplaces, maps);
        job.order(&reads, &[job.desc.s, job.desc.vc, o, job.desc.counters]);
        job.own.push(hb);
        job.own_words.extend([places, chosen, flags]);
        self.queue(job)
    }
}

fn lat_bytes(p: &LatParams) -> &[u8] {
    // SAFETY: `LatParams` is `repr(C)`: an i64, eight u32s, two u64s, no padding (its size asserted).
    unsafe { std::slice::from_raw_parts((p as *const LatParams).cast::<u8>(), std::mem::size_of::<LatParams>()) }
}


