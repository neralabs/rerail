//! Intermediate representation (`CompiledCone`, `StratumPlan`, `RulePlan`, `Op`, `Expr`) for the generic
//! per-document compiled-cone VM (`cone_vm`).

use super::store::{AggIndexKey, StoreKind};
use super::tape::TapeSchema;
use crate::code_rule_dsl::logic::program_image::CmpOp;
use crate::code_rule_dsl::logic::strings::Matcher;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Column / register semantic type inside a compiled cone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColType {
    /// Local node ID (`0..tape.n as u32`, converted to `p.global(l)` at cone exits).
    Node,
    /// Local interned string ID (`0..syms.len() as u32`, batch-interned at cone exits).
    Sym,
    /// Raw 64-bit integer (including `doc_key`, byte offsets, counts, child indices).
    Int,
}

impl ColType {
    pub fn from_decl(t: &str) -> Self {
        match t {
            "node" | "place" => ColType::Node,
            "sym" | "symbol" | "str" => ColType::Sym,
            _ => ColType::Int,
        }
    }

    pub fn as_exit_type(self) -> &'static str {
        match self {
            ColType::Node => "node",
            ColType::Sym => "sym",
            ColType::Int => "int",
        }
    }
}

/// A compiled cone relation (internal, exit, static fact table, or external batch read).
#[derive(Clone, Debug)]
pub struct RelMeta {
    pub name: String,
    pub cols: Vec<ColType>,
    pub store_kind: StoreKind,
    pub is_exit: bool,
    pub exit_idx: Option<usize>,
}

/// Static fact table embedded directly in the compiled cone (e.g., `scope`, `rf_dc`, `form_of_kind`).
#[derive(Clone, Debug)]
pub struct StaticFact {
    pub rel_id: usize,
    pub cols: Vec<ColType>,
    /// Rows with `Sym` columns already pre-mapped to `CompiledCone::const_strs` IDs!
    pub rows: Vec<Vec<i64>>,
}

/// External batch input read via `ExecCall::read_opt(name)`.
#[derive(Clone, Debug)]
pub struct ExternalRead {
    pub rel_id: usize,
    pub name: String,
    pub cols: Vec<ColType>,
    /// Document column index if this input can be partitioned per-document by `file_key`.
    pub doc_col: Option<usize>,
    /// First `ColType::Node` column index (if any) so node-keyed external inputs (e.g. `proven_type`, `str`)
    /// can be partitioned in O(rows) via `Batch::cell_at` into `ByDocIdx`!
    pub node_col: Option<usize>,
    /// `ColType::Sym` column index proven to equal `doc(_, p, _)` on every read of this external in the cone
    /// (e.g. `py_names__reads_at(p, m)` / `py_names__asked_at(p, k)`), enabling O(1)-memory path filtering on
    /// small incremental edit chunks instead of materializing a full-corpus `SharedGlobalRel`.
    pub path_col: Option<usize>,
}

/// Operand referencing either a register slot or a compile-time constant (`Int` or pre-interned `Sym` ID).
#[derive(Clone, Copy, Debug)]
pub enum RegOrConst {
    Reg(u8),
    Const(i64),
}

/// Pre-compiled string matcher: fast `regex::Regex` for single regular expressions (10× faster compile than full
/// text-layer lowering, exact same `is_match` semantics), falling back to `strings::Matcher` for backreferences,
/// globs, words, and `@set(...)` multi-patterns.
#[derive(Clone)]
pub enum CompiledMatcher {
    Exact(String),
    SimpleGlob { pre: String, suf: String },
    Regex(Arc<regex::Regex>),
    Text(Arc<Matcher>),
}

impl CompiledMatcher {
    pub fn compile(op: &str, pats: &[String]) -> Result<Self, String> {
        if pats.len() == 1 {
            let p = &pats[0];
            if op == "glob" && !p.bytes().any(|b| matches!(b, b'/' | b'[' | b'{' | b'?' | b'\\')) {
                let mut stars = p.match_indices('*');
                match (stars.next(), stars.next()) {
                    (None, None) => return Ok(Self::Exact(p.clone())),
                    (Some((pos, _)), None) => {
                        return Ok(Self::SimpleGlob { pre: p[..pos].to_owned(), suf: p[pos + 1..].to_owned() });
                    }
                    _ => {}
                }
            } else if op == "rx" {
                if let Ok(re) = regex::Regex::new(p) {
                    return Ok(Self::Regex(Arc::new(re)));
                }
            } else if op == "irx"
                && let Ok(re) = regex::RegexBuilder::new(p).case_insensitive(true).build()
            {
                return Ok(Self::Regex(Arc::new(re)));
            }
        }
        Matcher::new(op, pats).map(|m| Self::Text(Arc::new(m)))
    }

    #[inline]
    pub fn is_match(&self, s: &str) -> bool {
        match self {
            Self::Exact(p) => s == p,
            Self::SimpleGlob { pre, suf } => {
                !s.contains('/') && s.len() >= pre.len() + suf.len() && s.starts_with(pre.as_str()) && s.ends_with(suf.as_str())
            }
            Self::Regex(re) => re.is_match(s),
            Self::Text(m) => m.is_match(s),
        }
    }
}

impl std::fmt::Debug for CompiledMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CompiledMatcher(..)")
    }
}

/// Scalar expression tree evaluated on the stack with local registers and local `SymInterner`.
#[derive(Clone, Debug)]
pub enum Expr {
    Reg(u8),
    ConstInt(i64),
    /// Index into `CompiledCone::const_strs` (equals its pre-interned `Sym` ID!).
    ConstSym(u32),
    /// `@doc(n)`: document key of the current document.
    DocOf,
    /// `@text_len(n)`: char length of node `n`'s source text.
    TextLen(Box<Expr>),
    /// `@rr_node_text(n)` / `@rr_node_text_any(n)`: node `n`'s source text as Sym.
    NodeText(Box<Expr>),
    /// `@rr_node_name(n)`: node `n`'s semantic name (`core_rr::node_name` / T's `name`).
    NodeName(Box<Expr>),
    /// `@rr_node_str(n)`: string literal node `n`'s decoded content (`core_rr::node_str` / T's `str`).
    NodeStr(Box<Expr>),
    /// `@rr_node_value(n)`: node `n`'s literal value (`tape_rows::values`).
    NodeValue(Box<Expr>),
    /// `@rr_node_op_at(n, i)`: `i`-th operator text of node `n` (`""` past last).
    NodeOpAt(Box<Expr>, Box<Expr>),
    /// `@rr_node_order(n)`: `(doc_key << 32) | order(n)`.
    NodeOrder(Box<Expr>),
    /// `@cat(a, b)` (dot-join): `if a.is_empty() { b } else { format!("{a}.{b}") }`.
    DotCat(Box<Expr>, Box<Expr>),
    /// `@concat(a, b, ...)` / `@str_concat(a, b)`: plain string concatenation.
    Concat(Vec<Expr>),
    /// `@equals(s, @set(c1, c2, ...))`: set membership test returning 1 or 0.
    InSymSet(Box<Expr>, Vec<u32>),
    /// String test (`contains`, `prefix`, `suffix`, `glob`, `iglob`, `rx`, `irx`, `equals`, `word`, etc.) returning 1 or 0.
    /// `prefilter` holds optional expressions whose literal string values MUST appear in `subject` whenever they
    /// contain no regex metacharacters (sound compile-time pre-filter for dynamic `rx` over `Concat` templates).
    StrTest { op: String, subject: Box<Expr>, pattern: Box<Expr>, prefilter: Vec<Expr> },
    /// Pre-compiled lock-free string test for constant patterns or `@set(...)` (compiled once at `compile_cone` time!).
    StrTestConst { matcher: CompiledMatcher, subject: Box<Expr> },
    /// General scalar function delegated to `strings::functions::eval(name, texts, nums)`.
    Call {
        name: String,
        /// `(expr, is_text)` in signature order; `eval_expr` splits into `texts` and `nums`!
        args: Vec<(Expr, bool)>,
        ret: ColType,
    },
}

/// How an atom column is matched/bound in `Op::ScanRel` / `Op::ProbeRel`.
#[derive(Clone, Copy, Debug)]
pub enum ColBind {
    /// Column is a probe key (already bound in register or constant).
    Key(RegOrConst),
    /// Column is bound to a fresh register slot.
    Bind(u8),
    /// Column must equal an already-bound register or constant (post-filter).
    Check(RegOrConst),
    /// Wildcard `_`.
    Wild,
}

/// Single step in a compiled rule's nested-loop execution plan.
#[derive(Clone, Debug)]
pub enum Op {
    /// Bind register `dst` to scalar expression `expr` (fails if `expr` evaluates to Null).
    EvalBind { dst: u8, expr: Expr },
    /// Bind register `dst` to each pre-interned `Sym` ID in `syms` (from `@equals($x, @set(c1, ...)) = 1`).
    BindSymSet { dst: u8, syms: Vec<u32> },
    /// Test comparison `l op r` (typed `ty` so `Sym` uses lexicographical order for `<`/`<=`/`>`/`>=`).
    Cmp { l: Expr, op: CmpOp, r: Expr, ty: ColType },

    // ---- O(1) / CSR tape primitives ----
    /// Scan all nodes of a constant `kind_id` (`by_kind[kind_id]`) and bind `node_reg`.
    ScanKind { kind_id: u16, node_reg: u8 },
    /// Scan all nodes whose kind matches the `Sym` in `kind_reg` (O(|matches|) via `const_sym_kind_id` -> `by_kind`!).
    ScanKindVar { kind_reg: u8, node_reg: u8 },
    /// Scan all nodes matching a `field(p, field_id, c)` when neither `p` nor `c` is bound yet.
    ScanField { field_id: Option<u16>, field_bind: ColBind, parent_bind: ColBind, child_bind: ColBind },
    /// Scan all nodes matching `child(p, c, idx)` when neither `p` nor `c` is bound yet.
    ScanChild { parent_bind: ColBind, child_bind: ColBind, idx_bind: ColBind },
    /// Scan all nodes `0..tape.n` matching `tape(n, par, _, _)` when neither `n` nor `par` is bound yet.
    ScanTape { node_bind: ColBind, parent_bind: ColBind },
    /// Scan all nodes matching `text(n, sym_src)` when `n` is unbound and `sym_src` is bound/const.
    ScanText { node_reg: u8, sym_src: RegOrConst },
    /// Scan subtree of bound ancestor `anc_reg` for nodes `n` whose `near_ks[ks][n] == anc_reg`.
    NearestFromAnc { anc_reg: u8, ks: usize, node_reg: u8 },
    /// Scan all nodes `0..tape.n` with `near_ks[ks][l] != NONE`, binding `node_reg` and `anc_bind`.
    ScanNearest { ks: usize, node_reg: u8, anc_bind: ColBind },
    /// Scan all nodes `0..tape.n` with `rr_inside_ks(n, a)` when neither `n` nor `a` is bound.
    ScanInsideKs { ks: usize, node_reg: u8, anc_bind: ColBind },
    /// Scan all nodes `0..tape.n` in `ks` for `rr_has_ks(n, a)` when neither `n` nor `a` is bound.
    ScanHasKs { ks: usize, node_bind: ColBind, anc_bind: ColBind },
    /// Scan subtree of bound ancestor `anc_reg` for `rr_near_child_ks(n, a, c, f)`.
    NearChildFromAnc { anc_reg: u8, ks: usize, node_reg: u8, child_bind: ColBind, field_id: Option<u16>, field_bind: ColBind },
    /// Scan subtree of bound ancestor `anc_reg` for `rr_inside_ks(n, a)` (requires `in_ks(anc_reg, ks)`).
    InsideKsFromAnc { anc_reg: u8, ks: usize, node_reg: u8 },
    /// Scan all nodes `0..tape.n` in the document (binding optional `node_reg` and optional `d`/`k`/`start`/`stop`).
    ScanAllNodes {
        doc_bind: ColBind,
        node_reg: Option<u8>,
        kind_bind: ColBind,
        start_bind: ColBind,
        stop_bind: ColBind,
    },
    /// Test `kind(node_reg, kind_id)` in O(1).
    CheckKind { node_reg: u8, kind_id: u16, neg: bool },
    /// Fused `kind(node_reg, k), S(k)` -> O(1) bitmask membership check `tape.in_ks(node_reg, ks)` (zero string intern!).
    CheckInKs { node_reg: u8, ks: usize },
    /// Fused unbound `kind(node_reg, k), S(k)` -> scans ONLY `by_kind_buf` for each `kind_id` in `S`.
    ScanInKs { kind_ids: Vec<u16>, node_reg: u8 },
    /// Read/check `kind(node_reg, kind_sym)` where `kind_sym` is a variable (uses `tape.kind_name`).
    ReadKindSym { node_reg: u8, sym_bind: ColBind },
    /// Read/check `node(d, node_reg, k, start, stop)` when `node_reg` is already bound (O(1) array loads).
    ReadNode {
        node_reg: u8,
        doc_bind: ColBind,
        kind_bind: ColBind,
        start_bind: ColBind,
        stop_bind: ColBind,
    },
    /// `node_order(node_reg, ord_bind)` -> O(1) `(doc_key << 32) | order(node_reg)`.
    NodeOrder { node_reg: u8, ord_bind: ColBind },
    /// Virtual inlined `start(n, s)` / `end(n, e)` when `n` is bound (O(1) load `tape.start[n]` or `tape.stop[n]`).
    /// `max_doc_lt`, `require_host`, and `scope_not_rel` preserve `@doc(n) < C` / `!guest_of` / `!rr_scope_not` guards!
    NodeStart { node_reg: u8, start_bind: ColBind, is_end: bool, max_doc_lt: i64, require_host: bool, scope_not_rel: Option<usize> },
    /// Virtual inlined `start(n, s)` / `end(n, e)` when `n` is unbound (scans `0..tape.n`).
    ScanNodeStart { node_bind: ColBind, start_bind: ColBind, is_end: bool, max_doc_lt: i64, require_host: bool, scope_not_rel: Option<usize> },
    /// Virtual inlined 2-node span comparison (`hook_before`, `src_before`, `rcx_before`, `bw_after`):
    /// `R(a, b) :- node(d, a, _, s1, e1), node(d, b, _, s2, e2), cmp(v1, v2)` evaluated in O(1) without materializing
    /// an O(N^2) triangular table per document.
    NodeSpanCmp {
        a_reg: u8,
        a_end: bool,
        op: CmpOp,
        b_reg: u8,
        b_end: bool,
        neg: bool,
        max_doc_lt: i64,
        require_host: bool,
        scope_not_rel: Option<usize>,
    },
    /// `docof(node_reg, doc_bind)` -> O(1) bind/check `tape.file_key`.
    DocOfNode { doc_bind: ColBind },
    /// `!guest_of(n, _)` -> O(1) check `!tape.is_guest` (no external `guest_of` read needed!).
    CheckNotGuest,
    /// `text(node_reg, sym_bind)` -> O(1) source slice + local intern / equality check.
    TextOfNode { node_reg: u8, sym_bind: ColBind },
    /// Negated `!text(node_reg, sym_src)` -> O(1) check `tape.text(node_reg) != sym_src` (or `false` if wild).
    AntiText { node_reg: u8, sym_src: Option<RegOrConst> },
    /// `name(node_reg, sym_bind)` -> per-node `rr_node_name` read + bind/check without interning on check.
    NameOfNode { node_reg: u8, sym_bind: ColBind },
    /// Negated `!name(node_reg, sym_src)`.
    AntiNodeName { node_reg: u8, sym_src: Option<RegOrConst> },
    /// `op_at(node_reg, idx_src, sym_bind)` -> per-node `rr_node_op_at` read (succeeds iff non-empty).
    OpAtOfNode { node_reg: u8, idx_src: RegOrConst, sym_bind: ColBind },
    /// Negated `!op_at(node_reg, idx_src, sym_src)`.
    AntiOpAt { node_reg: u8, idx_src: RegOrConst, sym_src: Option<RegOrConst> },
    /// `str(node_reg, sym_bind)` -> per-node `rr_node_str` read + bind/check without interning on check.
    StrOfNode { node_reg: u8, sym_bind: ColBind },
    /// Negated `!str(node_reg, sym_src)`.
    AntiStrOfNode { node_reg: u8, sym_src: Option<RegOrConst> },
    /// `value(node_reg, sym_bind)` -> per-node `rr_node_value` read + bind/check without interning on check.
    ValueOfNode { node_reg: u8, sym_bind: ColBind },
    /// Negated `!value(node_reg, sym_src)`.
    AntiValueOfNode { node_reg: u8, sym_src: Option<RegOrConst> },
    /// `field(parent, field_id, child)` when `parent` is bound (scans tiny `tape.children(parent)` slice!).
    FieldFromParent { parent_reg: u8, field_id: Option<u16>, field_bind: ColBind, child_bind: ColBind },
    /// `field(parent, field_id, child)` when `child` is bound (O(1): `tape.field_id[c]` and `tape.par[c]`!).
    FieldFromChild { child_reg: u8, field_id: Option<u16>, field_bind: ColBind, parent_bind: ColBind },
    /// Negated `field(parent, field_id, child)` (O(1) check).
    AntiField { parent_reg: Option<u8>, child_reg: Option<u8>, field_id: Option<u16>, field_check: Option<RegOrConst> },
    /// `child(parent, child, idx)` when `parent` is bound (scans `tape.children(parent)` filtering `counts_in_place`).
    ChildFromParent { parent_reg: u8, child_bind: ColBind, idx_bind: ColBind },
    /// `child(parent, child, idx)` when `child` is bound (O(1): `counts_in_place[c]`, `par[c]`, `idx[c]`).
    ChildFromChild { child_reg: u8, parent_bind: ColBind, idx_bind: ColBind },
    /// Negated `child(parent, child, idx)`.
    AntiChild { parent_reg: Option<u8>, child_reg: Option<u8>, idx_check: Option<RegOrConst> },
    /// `tape(n, par, _, _)` when `n` is bound (O(1): `par = -1` for root else `tape.par[n]`).
    TapeFromNode { node_reg: u8, parent_bind: ColBind },
    /// `tape(n, par, _, _)` when `par` is bound (scans `tape.children(par)` or roots when `par == -1`).
    TapeFromParent { parent_reg: u8, node_bind: ColBind },
    /// `nearest(n, a, ks)` when `n` is bound (O(1) load `tape.near_ks[ks][n]`).
    Nearest { node_reg: u8, ks: usize, anc_bind: ColBind, neg: bool },
    /// `rr_near_child_ks(n, a, c, f)` when `n` is bound (O(1) loads `near_ks[ks][n]`, `near_child_ks[ks][n]`, `field_id[c]`).
    NearChild {
        node_reg: u8,
        ks: usize,
        anc_bind: ColBind,
        child_bind: ColBind,
        field_id: Option<u16>,
        field_bind: ColBind,
        neg: bool,
    },
    /// `rr_inside_ks(n, a)` when `n` is bound: walks `near_ks[ks]` up to root yielding all strict ancestors in `ks`.
    InsideKs { node_reg: u8, ks: usize, anc_bind: ColBind, neg: bool },
    /// `rr_has_ks(n, a)`: `n` in `ks` strictly below `a` (col 0 = descendant `n`, col 1 = ancestor `a`).
    HasKs { node_reg: Option<u8>, anc_reg: Option<u8>, ks: usize, other_bind: ColBind, neg: bool },
    /// `within(n, a)` when both are bound (O(1) range check `tape.within(n, a)`).
    CheckWithin { node_reg: u8, anc_reg: u8, neg: bool },
    /// `within(n, a)` when `n` is bound, enumerating ancestors `par[n] -> ... -> root`.
    WithinAncestors { node_reg: u8, anc_reg: u8 },
    /// `within(n, a)` when `a` is bound, enumerating descendants in subtree of `a`.
    WithinDescendants { anc_reg: u8, node_reg: u8 },
    /// Virtualized reflexive-within helper (`R(c, c) :- kind(c, _); R(c, e) :- within(c, e)`) when both are bound.
    CheckIsOrWithin {
        node_reg: u8,
        anc_reg: u8,
        neg: bool,
        max_doc_lt: i64,
        require_host: bool,
        scope_not_rel: Option<usize>,
    },
    /// Virtualized reflexive-within helper when `n` is bound, enumerating `n, par[n], ... -> root`.
    IsOrWithinAncestors {
        node_reg: u8,
        anc_reg: u8,
        max_doc_lt: i64,
        require_host: bool,
        scope_not_rel: Option<usize>,
    },
    /// Virtualized reflexive-within helper when `a` is bound, enumerating `a` and all descendants of `a`.
    IsOrWithinDescendants {
        anc_reg: u8,
        node_reg: u8,
        max_doc_lt: i64,
        require_host: bool,
        scope_not_rel: Option<usize>,
    },
    /// `precedes(a, b)` when both are bound: same parent, both `counts_in_place`, `idx[a] < idx[b]`.
    CheckPrecedes { a_reg: u8, b_reg: u8, neg: bool },
    /// `split_dot(q, m, x)`: splits `q` at the last `.` (or joins `m + "." + x` when `m` & `x` are bound).
    SplitDot { q_bind: ColBind, m_bind: ColBind, x_bind: ColBind, neg: bool },
    /// Backward `$w = @cat($a, $b)` when `$w` is bound and `$a` or `$b` is unbound: yields `("", w)` and every
    /// `(&w[..p], &w[p+1..])` for `.` at `p > 0` (`setfix::split_each`).
    DotSplit { whole_src: RegOrConst, a_bind: ColBind, b_bind: ColBind },

    // ---- Relation operations (internal / static / external) ----
    /// Full scan of `rel_id` (or delta slice `delta_only = true` during semi-naive recursion).
    ScanRel { rel_id: usize, delta_only: bool, cols: Vec<ColBind>, eq_checks: Vec<(u8, u8)> },
    /// Indexed probe of `rel_id` using `NodeIndexed` (when `key_cols == [0]` and store is `NodeIndexed`),
    /// `NodeBits` (when store is `NodeBits`), or lazy `KeyIndex`.
    ProbeRel {
        rel_id: usize,
        delta_only: bool,
        key_cols: Vec<u8>,
        key_srcs: Vec<RegOrConst>,
        cols: Vec<ColBind>,
        eq_checks: Vec<(u8, u8)>,
    },
    /// Stratified anti-join `!rel_id(...)`.
    AntiRel {
        rel_id: usize,
        key_cols: Vec<u8>,
        key_srcs: Vec<RegOrConst>,
        const_checks: Vec<(u8, i64)>,
        reg_checks: Vec<(u8, u8)>,
        eq_checks: Vec<(u8, u8)>,
    },
    /// Aggregate over a derived/input relation (`Count`, `Min`, `Max`, `Sum`, `Bounded`).
    AggRel {
        rel_id: usize,
        index_key: AggIndexKey,
        group_srcs: Vec<RegOrConst>,
        /// For `Bounded { max, bound_reg, strict }`: `(max, bound_src, strict)`.
        bounded: Option<(bool, RegOrConst, bool)>,
        /// Destination register (if `bind_out`) or comparison value (if `!bind_out`).
        out_reg: u8,
        bind_out: bool,
    },
    /// String join aggregate (`join x by b1, ... sep s : { rel(...) }`), matching `setfix`'s `Step::StrJoin`.
    AggStrJoin {
        rel_id: usize,
        key_cols: Vec<u8>,
        group_srcs: Vec<RegOrConst>,
        const_filters: Vec<(u8, i64)>,
        eq_filters: Vec<(u8, u8)>,
        /// `(col_idx, is_sym)` for the joined value column `x`.
        x_col: (u8, bool),
        /// `(col_idx, is_sym)` for the `by` sort-key columns in order.
        by_cols: Vec<(u8, bool)>,
        /// Pre-interned separator symbol ID.
        sep_sym: u32,
        out_reg: u8,
        bind_out: bool,
    },
    /// Inline count over `child(p, _, idx)` (e.g., `count : { child(mn, x, 1) } = 0`).
    AggChildCount {
        parent_reg: u8,
        idx_check: Option<RegOrConst>,
        out_reg: u8,
        bind_out: bool,
    },
}

/// One compiled Datalog rule inside a stratum.
#[derive(Clone, Debug)]
pub struct RulePlan {
    pub head_rel: usize,
    pub head_args: Vec<Expr>,
    /// Fast path when every head arg is a simple `Reg` or `Const` (95%+ of rules): avoids `eval_expr` per row!
    pub head_fast: Option<Vec<RegOrConst>>,
    pub n_regs: usize,
    /// Non-recursive (or seed) execution plan.
    pub ops: Vec<Op>,
    /// For recursive rules: one semi-naive variant per recursive body atom (`delta_rel_id`, `ops`).
    pub delta_variants: Vec<(usize, Vec<Op>)>,
}

/// One step guard clause of a `KeyedWalkPlan`: the walk steps `s -> next_s` if ALL `pos_guards` hold AND
/// NONE of `neg_guards` hold!
#[derive(Clone, Debug)]
pub struct WalkStepGuard {
    /// `(rel_id, walk_cols)`: each column of `rel_id` is supplied by `cur_row[walk_cols[c]]`.
    pub pos_guards: Vec<(usize, Vec<usize>)>,
    pub neg_guards: Vec<(usize, Vec<usize>)>,
}

/// Stage B Specializer #1: Fused keyed functional-parent walk loop.
/// Recognizes SCCs whose recursive rule(s) have the form:
///   `walk(k..., next_s, extra...) :- walk(k..., s, extra...), [guards(s, k..., extra...)], step(s, next_s)`
/// and executes the ancestor walk in a tight register loop directly from the seed rules!
#[derive(Clone, Debug)]
pub struct KeyedWalkPlan {
    pub walk_rel: usize,
    /// Column in `walk_rel` holding the walking state `s` (e.g., scope node).
    pub state_col: usize,
    /// Disjunctive step guard clauses: step fires if ANY clause's `pos_guards` all hold and `neg_guards` all miss!
    pub step_guards: Vec<WalkStepGuard>,
    /// Functional step relation `step_rel(from_col, to_col)` (e.g., `scope_up(s, p)`).
    pub step_rel: usize,
    pub step_from_col: usize,
    pub step_to_col: usize,
    /// Non-recursive seed rules for `walk_rel`.
    pub seed_rules: Vec<RulePlan>,
    /// Any additional rules in the same SCC.
    pub post_rules: Vec<RulePlan>,
}

/// One topological stratum (SCC) in a `CompiledCone`.
#[derive(Clone, Debug)]
pub enum StratumPlan {
    /// Non-recursive stratum: run each rule once, no fixpoint loop.
    NonRecursive { heads: Vec<usize>, rules: Vec<RulePlan> },
    /// General semi-naive recursive fixpoint stratum.
    Recursive { heads: Vec<usize>, seed_rules: Vec<RulePlan>, rec_rules: Vec<RulePlan> },
    /// Stage B specialized fused keyed functional-parent walk (e.g., `walk`/`look` LEGB chain).
    KeyedWalk(KeyedWalkPlan),
}

/// Fully compiled, language-agnostic per-document cone program implementing `Executor`.
pub struct CompiledCone {
    pub name: &'static str,
    pub digest: [u8; 32],
    pub tape_schema: TapeSchema,
    /// Pre-interned string literals (IDs `0..const_strs.len()` in every document's `SymInterner`).
    pub const_strs: Vec<String>,
    pub const_str_index: FxHashMap<String, u32>,
    /// Mapping `const_strs` ID -> `tape_schema` `kind_id` (`NO_ID` if not a tracked kind), for O(|matches|) `ScanKindVar`.
    pub const_sym_kind_id: Vec<u16>,
    /// All relations inside the cone (0..n_rels): external reads, static facts, internals, exits.
    pub rels: Vec<RelMeta>,
    pub static_facts: Vec<StaticFact>,
    pub externals: Vec<ExternalRead>,
    /// Exits in `Executor::exits()` order.
    pub exit_rel_ids: Vec<usize>,
    pub exits_static: &'static [(&'static str, &'static [&'static str])],
    pub reads_static: &'static [&'static str],
    /// Topological strata executed per document.
    pub strata: Vec<StratumPlan>,
    /// Per-stratum consumer-kind guard: if non-empty, stratum `si` can only contribute to an exit when at least one
    /// `kind_id` in `stratum_req_kinds[si]` is present in the document (e.g., `tp_decl` requires `"type_parameter"`).
    pub stratum_req_kinds: Vec<Vec<u16>>,
    /// True when `stratum_req_kinds[si]` came from backward consumer `demand` rather than forward `prov`: skipping `si`
    /// then proves nothing about `si`'s head for other phases/consumers, so `run_doc` must not publish `Empty` into
    /// `RunDocCache`.
    pub stratum_kind_is_demand: Vec<bool>,
    /// Per-stratum upstream-relation guard: if non-empty, stratum `si` can only contribute to an exit when at least
    /// one earlier-computed relation in `stratum_req_rels[si]` is non-empty (e.g., `tp_decl` / `tp_decl_id` require
    /// `tp_owner`, which is empty on 99.9% of Python files!).
    pub stratum_req_rels: Vec<Vec<usize>>,
    /// Internal non-exit relations whose last consumer finishes at stratum `si`, released immediately after `si`
    /// so peak per-worker memory scales with live cross-stratum width rather than total cone relation count.
    pub stratum_dead_rels: Vec<Vec<usize>>,
    /// True when this is a host cone whose external inputs are strictly a subset of `{"doc", "pkg"}`, eligible
    /// for cross-phase per-document relation sharing via `RunDocCache` (e.g. `py_names` -> `main`).
    pub pure_doc_pkg: bool,
    /// Canonical semantic fingerprint per relation in `rels` (invariant to `RelId` / `VarId` numbering and lowering
    /// plan choices), matching identical `python.scopes` relations across `py_names` and `main`.
    pub rel_fp: Vec<u128>,
    /// Lookup from canonical `rel_fp` to `rel_id` inside this cone.
    pub fp_to_rel: FxHashMap<u128, usize>,
    /// Producing stratum index for each relation in `rels` (`None` for externals / static facts).
    pub rel_producer: Vec<Option<usize>>,
    /// All relation IDs read by stratum `si` (for reverse-reachability stratum skipping on `RunDocCache` hits).
    pub stratum_reads: Vec<Vec<usize>>,
    /// Whether stratum `si` reads any AST tape primitive (false => can run without `DocTape::read_into`).
    pub stratum_uses_tape: Vec<bool>,
    /// Default relation IDs to publish into `RunDocCache` during upstream phases (core shared `python.scopes`
    /// relations plus exits), augmented dynamically per batch with `RunDocCache::snapshot_wanted_fps()`.
    pub publish_rel_ids: Vec<usize>,
    /// Cross-batch cache of compiled dynamic `StrTest` matchers (`glob`, `iglob`, `rx`, `irx`, `word`, `iword`)
    /// so patterns from external relations (e.g. `references_include`'s 89 globs) compile ONCE per `CompiledCone`
    /// instead of once per rayon shard × 65 chunks!
    pub dyn_matchers: std::sync::RwLock<FxHashMap<(u8, String), Option<CompiledMatcher>>>,
    /// Cross-batch single-flight cache of read-only `SharedGlobalRel`s (at most 1 live entry per `rel_id`).
    pub(super) global_cache: std::sync::Mutex<Vec<super::exec::GlobalCacheSlot>>,
    /// Reusable pool of `WorkerState`s avoiding per-chunk `RelStore` / `DocTapeBuf` / `KeyIndex` churn.
    pub(super) worker_pool: std::sync::Mutex<Vec<super::exec::WorkerState>>,
    /// Cross-batch / cross-worker cache of decoded `CodeTable` metadata keyed by `(code_table_key, tag)`.
    pub code_tables: std::sync::RwLock<Vec<((usize, u8), Arc<super::tape::CachedCodeTable>)>>,
}

impl CompiledCone {
    /// Releases idle pooled `WorkerState` buffers and prunes (or clears, when `clear_globals` is set after a
    /// phase/run's chunks finish) `global_cache` entries so finished phases do not pin peak worker/global memory.
    pub fn release_caches(&self, clear_globals: bool) {
        if let Ok(mut pool) = self.worker_pool.lock() {
            pool.clear();
            pool.shrink_to_fit();
        }
        if let Ok(mut cache) = self.global_cache.lock() {
            if clear_globals {
                cache.clear();
                cache.shrink_to_fit();
            } else {
                cache.retain(|slot| slot.is_source_alive());
            }
        }
    }
}
