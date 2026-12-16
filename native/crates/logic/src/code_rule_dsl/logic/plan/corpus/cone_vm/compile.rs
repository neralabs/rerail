//! Generic per-file cone discovery, static type inference, binding-aware join planner, and Stage B
//! specializers (fused keyed functional-parent walk + sorted-slice bounded aggregates).

use super::ir::*;
use super::store::{AggIndexKey, StoreKind};
use super::tape::TapeSchema;
use crate::code_rule_dsl::logic::program_image::analyses::Strata;
use crate::code_rule_dsl::logic::program_image::{About, AggRef, AtomRef, Cell, CmpOp, Lit, RelId, RuleRef, Slot, TermRef, Version};
use crate::code_rule_dsl::logic::strings::functions::{self as sfn, Kind as FnKind};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::{BTreeMap, BTreeSet};

/// Tape base predicates directly answered by `DocTape` in O(1)/CSR without materialization.
pub fn is_tape_pred(name: &str) -> bool {
    matches!(
        name,
        "kind"
            | "field"
            | "child"
            | "tape"
            | "node"
            | "node_order"
            | "text"
            | "node_text"
            | "name"
            | "str"
            | "value"
            | "op_at"
            | "docof"
            | "within"
            | "precedes"
            | "split_dot"
    ) || is_transduced_ks_pred(name)
}

/// Checks if a `guest_of` or `host_node` atom is purely negated with wild host (`!guest_of(n, _)` / `!host_node(n, _)`),
/// which `DocTape::is_guest` answers directly in O(1) without reading it as an external relation.
fn is_neg_guest_check(v: &Version, a: AtomRef<'_>) -> bool {
    a.neg()
        && matches!(v.rel_name(a.rel()), "guest_of" | "host_node")
        && a.args().count() == 2
        && matches!(a.args().nth(1), Some(TermRef::Wild))
}

/// Transduced kind-set predicates (`rr_near_child_*`, `rr_inside_*`, `rr_has_*`, `rr_nearest_*`).
pub fn is_transduced_ks_pred(name: &str) -> bool {
    name.starts_with("rr_near_child_")
        || name.starts_with("rr_inside_")
        || name.starts_with("rr_has_")
        || name.starts_with("rr_nearest_")
}

use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as _;

/// Builds a map of all kind sets in `v` directly from `v.kindsets()` (already resolved by lowering — includes
/// `scope`, `fscope`, `lscope`, `lfscope`, `fdef`, `rf_fnl`, `target_stmt`, inline sets, etc.!) plus any stated
/// 1-column string fact tables as fallback.
fn collect_kind_sets(v: &Version) -> FxHashMap<String, Vec<String>> {
    let mut out: FxHashMap<String, Vec<String>> = v.kindsets().into_iter().collect();
    for f in v.all_facts() {
        let name = v.text(f.name());
        if out.contains_key(name) {
            continue;
        }
        let mut vals = Vec::new();
        let mut ok = true;
        for row in f.rows() {
            let cells: Vec<Cell> = row.collect();
            if cells.len() != 1 {
                ok = false;
                break;
            }
            match cells[0] {
                Cell::Str(a) => vals.push(v.text(a).to_owned()),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok && !vals.is_empty() {
            vals.sort();
            vals.dedup();
            out.insert(name.to_owned(), vals);
        }
    }
    out
}

fn is_str_test(name: &str) -> bool {
    matches!(
        name,
        "equals"
            | "iequals"
            | "contains"
            | "icontains"
            | "prefix"
            | "iprefix"
            | "suffix"
            | "isuffix"
            | "glob"
            | "iglob"
            | "rx"
            | "irx"
            | "rx_matches"
            | "word"
            | "iword"
    )
}

/// Resolves a function call `(name, arity)` to either a built-in VM op or a `strings::functions::eval` signature.
/// Returns `None` if unsupported (e.g. git/node-path/host reads that require batch state).
fn resolve_func(name: &str, arity: usize) -> Option<ResolvedFn> {
    match name {
        "doc" if arity == 1 => return Some(ResolvedFn::DocOf),
        "text_len" if arity == 1 => return Some(ResolvedFn::TextLen),
        "rr_node_text" | "rr_node_text_any" if arity == 1 => return Some(ResolvedFn::NodeText),
        "rr_node_name" if arity == 1 => return Some(ResolvedFn::NodeName),
        "rr_node_str" if arity == 1 => return Some(ResolvedFn::NodeStr),
        "rr_node_value" if arity == 1 => return Some(ResolvedFn::NodeValue),
        "rr_node_op_at" if arity == 2 => return Some(ResolvedFn::NodeOpAt),
        "rr_node_order" if arity == 1 => return Some(ResolvedFn::NodeOrder),
        "cat" if arity == 2 => return Some(ResolvedFn::DotCat),
        "concat" | "str_concat" if arity >= 2 => return Some(ResolvedFn::Concat),
        "set" => return Some(ResolvedFn::Set),
        _ if is_str_test(name) && arity == 2 => {
            let op = if name == "rx_matches" { "rx" } else { name };
            return Some(ResolvedFn::StrTest(op.to_owned()));
        }
        _ => {}
    }
    // Check `catalogue(name, arity)` first (maps SQL builtins like `trim(x, c)` -> `sql_trim2`, `drop_components` -> `pkg_up`).
    let (canon, swap) = if let Some((c, sw)) = sfn::catalogue(name, arity) {
        if c == "rx" {
            return Some(ResolvedFn::StrTest("rx".to_owned()));
        }
        (c, sw)
    } else {
        (name, false)
    };
    let (eval_name, args, ret) = sfn::native_call(canon)?;
    if args.len() != arity {
        return None;
    }
    // Exclude functions requiring external host/git/batch state or node_read callbacks.
    if matches!(
        eval_name,
        "git_commit"
            | "git_has"
            | "git_tracked"
            | "rr_admit_pairs"
            | "rr_node_text"
            | "rr_node_text_any"
            | "rr_node_value"
            | "rr_node_str"
            | "tree_digest_hex"
            | "indent"
            | "line_text_len"
            | "line_indent"
            | "node_path"
            | "path_node"
            | "path_unit"
            | "path_spelling"
            | "path_file"
            | "rr_node_name"
            | "rr_node_comment"
            | "rr_node_strprefix"
            | "rr_node_op_at"
            | "rr_node_t_text"
            | "rr_node_intval"
            | "rr_node_op_t"
            | "rr_node_order"
    ) {
        return None;
    }
    Some(ResolvedFn::Eval {
        name: eval_name.to_owned(),
        arg_is_text: args.iter().map(|&k| k == FnKind::Text).collect(),
        ret: if ret == FnKind::Text { ColType::Sym } else { ColType::Int },
        swap,
    })
}

enum ResolvedFn {
    DocOf,
    TextLen,
    NodeText,
    NodeName,
    NodeStr,
    NodeValue,
    NodeOpAt,
    NodeOrder,
    DotCat,
    Concat,
    Set,
    StrTest(String),
    Eval { name: String, arg_is_text: Vec<bool>, ret: ColType, swap: bool },
}

fn func_ret_type(name: &str, arity: usize) -> ColType {
    match resolve_func(name, arity) {
        Some(ResolvedFn::DocOf | ResolvedFn::TextLen | ResolvedFn::NodeOrder | ResolvedFn::StrTest(_)) => ColType::Int,
        Some(
            ResolvedFn::NodeText
            | ResolvedFn::NodeName
            | ResolvedFn::NodeStr
            | ResolvedFn::NodeValue
            | ResolvedFn::NodeOpAt
            | ResolvedFn::DotCat
            | ResolvedFn::Concat
            | ResolvedFn::Set,
        ) => ColType::Sym,
        Some(ResolvedFn::Eval { ret, .. }) => ret,
        None => ColType::Int,
    }
}

/// Checks if a term tree uses only supported constructs and functions.
fn term_supported(v: &Version, t: TermRef<'_>) -> bool {
    match t {
        TermRef::Var(_) | TermRef::Wild | TermRef::Int(_) | TermRef::Str(_) => true,
        TermRef::Branded(_) | TermRef::Top => false,
        TermRef::Call(f, args) => {
            let name = v.text(f);
            let av: Vec<TermRef<'_>> = args.collect();
            resolve_func(name, av.len()).is_some() && av.into_iter().all(|a| term_supported(v, a))
        }
    }
}

/// Checks if a rule's literals and terms are 100% supported by `cone_vm`.
fn rule_supported(v: &Version, r: RuleRef<'_>, kind_sets: &FxHashMap<String, Vec<String>>) -> bool {
    if !r.head().args().all(|t| term_supported(v, t)) {
        return false;
    }
    for l in r.body() {
        match l.view() {
            Lit::Atom(a) => {
                if a.gated() {
                    return false;
                }
                let name = v.rel_name(a.rel());
                if name == "ann_host" || (name == "host_node" && !is_neg_guest_check(v, a)) {
                    return false;
                }
                if name == "tape" {
                    let av: Vec<TermRef<'_>> = a.args().collect();
                    if a.neg()
                        || av.len() != 4
                        || !matches!(av[2], TermRef::Wild)
                        || !matches!(av[3], TermRef::Wild)
                    {
                        return false;
                    }
                }
                if is_transduced_ks_pred(name) && resolve_transduced_ks(name, kind_sets).is_none() {
                    return false;
                }
                if !a.args().all(|t| term_supported(v, t)) {
                    return false;
                }
            }
            Lit::Cmp { l, r, .. } => {
                if !term_supported(v, l) || !term_supported(v, r) {
                    return false;
                }
            }
            Lit::Nearest { kindset, .. } => {
                if !kind_sets.contains_key(v.text(kindset)) {
                    return false;
                }
            }
            Lit::Agg { op, atom, .. } => {
                if atom.neg() || atom.gated() {
                    return false;
                }
                let aname = v.rel_name(atom.rel());
                if is_tape_pred(aname) && (aname != "child" || matches!(op, AggRef::Join { .. })) {
                    return false;
                }
                match op {
                    AggRef::Count | AggRef::Min | AggRef::Max | AggRef::Sum | AggRef::Bounded { .. } | AggRef::Join { .. } => {}
                    _ => return false,
                }
                if !atom.args().all(|t| term_supported(v, t)) {
                    return false;
                }
            }
            Lit::Ast { .. } => return false,
        }
    }
    true
}

/// Extracts `(prefix_kind, ks_name)` from a transduced kind-set base name like `rr_near_child_lscope`.
fn resolve_transduced_ks<'a>(name: &'a str, kind_sets: &'a FxHashMap<String, Vec<String>>) -> Option<(&'static str, &'a str)> {
    for prefix in ["rr_near_child_", "rr_nearest_", "rr_inside_", "rr_has_"] {
        if let Some(ks) = name.strip_prefix(prefix)
            && kind_sets.contains_key(ks)
        {
            return Some((prefix, ks));
        }
    }
    None
}

/// Strips per-document guards from `rule`'s body (`!guest_of(n, _)`, `@doc(_) < C`, and `$g = @doc(_), !scope_not($g)`),
/// returning `(max_doc_lt, require_host, scope_not_name, remaining_body)`.
fn strip_doc_guards<'v>(
    v: &'v Version,
    rule: RuleRef<'v>,
    head_vars: &[Slot],
) -> (i64, bool, Option<&'v str>, Vec<Lit<'v>>) {
    let mut max_doc_lt = i64::MAX;
    let mut require_host = false;
    let mut body: Vec<Lit<'v>> = Vec::new();
    for l in rule.body() {
        let lv = l.view();
        match lv {
            Lit::Atom(a) if is_neg_guest_check(v, a) => {
                require_host = true;
            }
            Lit::Cmp { l: TermRef::Call(f, _), op: CmpOp::Lt, r: TermRef::Int(lim) }
                if v.text(f) == "doc" =>
            {
                max_doc_lt = max_doc_lt.min(lim);
            }
            Lit::Cmp { l: TermRef::Call(f, _), op: CmpOp::Le, r: TermRef::Int(lim) }
                if v.text(f) == "doc" =>
            {
                max_doc_lt = max_doc_lt.min(lim.saturating_add(1));
            }
            _ => body.push(lv),
        }
    }
    // Strip one `$g = @doc(_)` + `!scope_not($g)` guard pair when `$g` appears nowhere else.
    let mut scope_not_name: Option<&'v str> = None;
    let doc_bind_slot = |lit: &Lit<'v>| -> Option<Slot> {
        let Lit::Cmp { l, op: CmpOp::Eq, r } = lit else { return None };
        match (*l, *r) {
            (TermRef::Var(g), TermRef::Call(f, xs)) | (TermRef::Call(f, xs), TermRef::Var(g))
                if v.text(f) == "doc" =>
            {
                (xs.count() == 1).then_some(g)
            }
            _ => None,
        }
    };
    'outer: for ci in 0..body.len() {
        let Some(g) = doc_bind_slot(&body[ci]) else { continue };
        if head_vars.contains(&g) {
            continue;
        }
        let mut neg_idx = None;
        let mut other_use = false;
        for (j, lit) in body.iter().enumerate() {
            if j == ci {
                continue;
            }
            if let Lit::Atom(a) = lit
                && a.neg()
                && a.args().count() == 1
                && a.args().next().and_then(|t| t.var()) == Some(g)
                && neg_idx.is_none()
            {
                neg_idx = Some((j, v.rel_name(a.rel())));
                continue;
            }
            let mut vs = FxHashSet::default();
            match lit {
                Lit::Atom(a) => { for t in a.args() { collect_term_vars(t, &mut vs); } }
                Lit::Cmp { l, r, .. } => { collect_term_vars(*l, &mut vs); collect_term_vars(*r, &mut vs); }
                Lit::Nearest { n, a, .. } => { vs.insert(*n); vs.insert(*a); }
                Lit::Agg { var, op, over, atom } => {
                    vs.insert(*var);
                    if let Some(o) = over { vs.insert(*o); }
                    if let Some(b) = op.bound() { vs.insert(b); }
                    for t in atom.args() { collect_term_vars(t, &mut vs); }
                }
                Lit::Ast { .. } => {}
            }
            if vs.contains(&g) {
                other_use = true;
                break;
            }
        }
        if !other_use && let Some((ni, rel_name)) = neg_idx {
            scope_not_name = Some(rel_name);
            let (hi, lo) = if ci > ni { (ci, ni) } else { (ni, ci) };
            body.remove(hi);
            body.remove(lo);
            break 'outer;
        }
    }
    (max_doc_lt, require_host, scope_not_name, body)
}

/// Matches a 2-node span-comparison rule `R(a, b) :- node(d, a, _, s1, e1), node(d, b, _, s2, e2), cmp(v1, v2)`
/// (such as `hook_before`, `src_before`, `rcx_before`, `bw_after`). Returns `(a_end, op, b_end, max_doc_lt, require_host, scope_not_name)`.
fn match_node_span_cmp_rule<'v>(
    v: &'v Version,
    rule: RuleRef<'v>,
) -> Option<(bool, CmpOp, bool, i64, bool, Option<&'v str>)> {
    let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
    if hargs.len() != 2 {
        return None;
    }
    let (Some(ha), Some(hb)) = (hargs[0].var(), hargs[1].var()) else { return None };
    if ha == hb {
        return None;
    }
    let (max_doc_lt, require_host, scope_not_name, body) = strip_doc_guards(v, rule, &[ha, hb]);
    if body.len() != 3 {
        return None;
    }
    let mut node_a: Option<(Option<Slot>, bool, Slot)> = None; // (doc_slot, is_end, val_slot)
    let mut node_b: Option<(Option<Slot>, bool, Slot)> = None;
    let mut cmp_lit: Option<(Slot, CmpOp, Slot)> = None;
    let mut unused_vars: Vec<Slot> = Vec::new();
    for lit in &body {
        match lit {
            Lit::Atom(a) if !a.neg() && v.rel_name(a.rel()) == "node" => {
                let av: Vec<TermRef<'_>> = a.args().collect();
                if av.len() != 5 {
                    return None;
                }
                let doc_slot = match av[0] {
                    TermRef::Wild => None,
                    TermRef::Var(s) if s != ha && s != hb => Some(s),
                    _ => return None,
                };
                match av[2] {
                    TermRef::Wild => {}
                    TermRef::Var(s) if s != ha && s != hb && Some(s) != doc_slot => unused_vars.push(s),
                    _ => return None,
                }
                let node_var = av[1].var()?;
                let (is_end, val_slot, other_term) = match (av[3], av[4]) {
                    (TermRef::Var(s), o) if s != ha && s != hb && Some(s) != doc_slot => {
                        match o {
                            TermRef::Wild => (false, s, None),
                            TermRef::Var(u) if u != ha && u != hb && u != s && Some(u) != doc_slot => (false, s, Some(u)),
                            _ => return None,
                        }
                    }
                    (o, TermRef::Var(e)) if e != ha && e != hb && Some(e) != doc_slot => {
                        match o {
                            TermRef::Wild => (true, e, None),
                            TermRef::Var(u) if u != ha && u != hb && u != e && Some(u) != doc_slot => (true, e, Some(u)),
                            _ => return None,
                        }
                    }
                    _ => return None,
                };
                if let Some(u) = other_term {
                    unused_vars.push(u);
                }
                if node_var == ha && node_a.is_none() {
                    node_a = Some((doc_slot, is_end, val_slot));
                } else if node_var == hb && node_b.is_none() {
                    node_b = Some((doc_slot, is_end, val_slot));
                } else {
                    return None;
                }
            }
            Lit::Cmp { l: TermRef::Var(ls), op, r: TermRef::Var(rs) } if cmp_lit.is_none() => {
                cmp_lit = Some((*ls, *op, *rs));
            }
            _ => return None,
        }
    }
    let ((da, a_end, va), (db, b_end, vb), (cl, cop, cr)) = (node_a?, node_b?, cmp_lit?);
    if va == vb {
        return None;
    }
    // `da` and `db` must either be identical (same-doc join) or unused distinct variables.
    if da.is_some_and(|x| x == va || x == vb) || db.is_some_and(|x| x == va || x == vb) {
        return None;
    }
    // Every wildcard/unused variable must be distinct from va, vb, da, db and from each other.
    for (i, &u) in unused_vars.iter().enumerate() {
        if u == va || u == vb || Some(u) == da || Some(u) == db || unused_vars[..i].contains(&u) {
            return None;
        }
    }
    let op = if cl == va && cr == vb {
        cop
    } else if cl == vb && cr == va {
        match cop {
            CmpOp::Lt => CmpOp::Gt,
            CmpOp::Le => CmpOp::Ge,
            CmpOp::Gt => CmpOp::Lt,
            CmpOp::Ge => CmpOp::Le,
            CmpOp::Eq => CmpOp::Eq,
            CmpOp::Ne => CmpOp::Ne,
        }
    } else {
        return None;
    };
    Some((a_end, op, b_end, max_doc_lt, require_host, scope_not_name))
}

/// Matches a 2-rule reflexive-within helper:
/// `R(c, c) :- kind(c, _)` (or `node(_, c, _, _, _)`) and `R(c, e) :- within(c, e)`, with matching optional
/// per-document guards. Returns `(max_doc_lt, require_host, scope_not_name)`.
fn match_is_or_within_rules<'v>(
    v: &'v Version,
    rs: &[RuleRef<'v>],
) -> Option<(i64, bool, Option<&'v str>)> {
    if rs.len() != 2 {
        return None;
    }
    let mut self_guard: Option<(i64, bool, Option<&'v str>)> = None;
    let mut within_guard: Option<(i64, bool, Option<&'v str>)> = None;
    for &rule in rs {
        let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
        if hargs.len() != 2 {
            return None;
        }
        let (Some(ha), Some(hb)) = (hargs[0].var(), hargs[1].var()) else { return None };
        let (max_doc_lt, require_host, scope_not_name, body) = strip_doc_guards(v, rule, &[ha, hb]);
        if body.len() != 1 {
            return None;
        }
        let Lit::Atom(a) = body[0] else { return None };
        if a.neg() {
            return None;
        }
        let aname = v.rel_name(a.rel());
        let aargs: Vec<TermRef<'_>> = a.args().collect();
        if ha == hb && self_guard.is_none() {
            let ok = match aname {
                "kind" if aargs.len() == 2 => {
                    aargs[0].var() == Some(ha)
                        && match aargs[1] {
                            TermRef::Wild => true,
                            TermRef::Var(u) => u != ha,
                            _ => false,
                        }
                }
                "node" if aargs.len() == 5 => {
                    aargs[1].var() == Some(ha)
                        && [aargs[0], aargs[2], aargs[3], aargs[4]].iter().enumerate().all(|(i, t)| match *t {
                            TermRef::Wild => true,
                            TermRef::Var(u) => {
                                u != ha
                                    && [aargs[0], aargs[2], aargs[3], aargs[4]][..i]
                                        .iter()
                                        .all(|p| p.var() != Some(u))
                            }
                            _ => false,
                        })
                }
                _ => false,
            };
            if ok {
                self_guard = Some((max_doc_lt, require_host, scope_not_name));
                continue;
            }
            return None;
        } else if ha != hb && within_guard.is_none() && aname == "within" && aargs.len() == 2 {
            if aargs[0].var() == Some(ha) && aargs[1].var() == Some(hb) {
                within_guard = Some((max_doc_lt, require_host, scope_not_name));
                continue;
            }
            return None;
        } else {
            return None;
        }
    }
    let sg = self_guard?;
    let wg = within_guard?;
    if sg != wg {
        return None;
    }
    Some(sg)
}

/// Detects non-virtualized unbounded all-pairs node self-joins
/// (e.g. `R(a, b) :- node(d, a, _, ...), node(d, b, _, ...), ...` or
/// `same_scope(a, b) :- nearest(a, s, escope_node), nearest(b, s, escope_node)` lowered to
/// `rr_m_up_*(a, s), escope_node(s), rr_m_up_*(b, s)`) where >= 2 distinct node variables appear ONLY in
/// unconstrained `node` / `nearest` / climb atoms, so `cone_vm` never materializes an O(N^2) table per document.
fn is_unbounded_node_self_join(v: &Version, rule: RuleRef<'_>) -> bool {
    if match_node_span_cmp_rule(v, rule).is_some() {
        return false;
    }
    let mut unconstrained_nodes: Vec<Slot> = Vec::new();
    let mut constrained_vars: FxHashSet<Slot> = FxHashSet::default();
    for l in rule.body() {
        match l.view() {
            Lit::Atom(a) if !a.neg() => {
                let name = v.rel_name(a.rel());
                let av: Vec<TermRef<'_>> = a.args().collect();
                if name == "node" && av.len() == 5 && !matches!(av[2], TermRef::Str(_)) {
                    if let Some(nv) = av[1].var() {
                        if !unconstrained_nodes.contains(&nv) {
                            unconstrained_nodes.push(nv);
                        }
                    } else {
                        for t in &av { collect_term_vars(*t, &mut constrained_vars); }
                    }
                } else if (name.starts_with("rr_nearest_")
                    || name.contains("rr_m_up_")
                    || name.contains("rr_h_up_"))
                    && av.len() == 2
                {
                    if let Some(nv) = av[0].var() {
                        if !unconstrained_nodes.contains(&nv) {
                            unconstrained_nodes.push(nv);
                        }
                    } else {
                        for t in &av { collect_term_vars(*t, &mut constrained_vars); }
                    }
                } else if name != "doc" {
                    for t in &av { collect_term_vars(*t, &mut constrained_vars); }
                }
            }
            Lit::Nearest { n, .. } => {
                if !unconstrained_nodes.contains(&n) {
                    unconstrained_nodes.push(n);
                }
            }
            Lit::Ast { .. } => {
                return false;
            }
            _ => {}
        }
    }
    unconstrained_nodes.iter().filter(|s| !constrained_vars.contains(*s)).count() >= 2
}

/// A discovered compilable per-file cone before lowering into `CompiledCone`.
pub struct DiscoveredCone {
    pub relations: BTreeSet<RelId>,
    pub exits: Vec<RelId>,
    /// Trivial 1-literal tape aliases inside `relations` that are ALSO read by outside rules: `cone_vm` evaluates
    /// them internally, while `swap_auto_only` leaves their 1-line rule in `v` (no `.form`) so `plan.inline` +
    /// `demand` still inline them cleanly into outside rules!
    pub keep_rules: BTreeSet<RelId>,
    /// For each exit `RelId`, the exact subset of external input relation names it transitively reads!
    pub exit_reads: BTreeMap<RelId, Vec<String>>,
    /// All external reads unioned across exits.
    pub all_reads: Vec<String>,
    /// Stable content digest of the cone's rules + exits.
    pub digest: [u8; 32],
}

/// Infers doc-pin column indices for EVERY relation in `v` via fixed-point propagation from declared
/// `node`/`place`/`doc` columns, tape predicates (`docof`, `node`, `kind`, ...), `file_local::document_column`,
/// and `$d = @doc($n)` calls. This ensures lowered `doc` columns (whose declared type becomes `int`/`number`
/// after lowering, such as `rf_module`, `rf_imported`, `rf_named_fn`, `rf_class_name`) are recognized accurately!
fn infer_doc_pin_cols(v: &Version) -> FxHashMap<String, Vec<usize>> {
    let mut map: FxHashMap<String, Vec<usize>> = FxHashMap::default();
    let add = |map: &mut FxHashMap<String, Vec<usize>>, name: &str, col: usize| -> bool {
        let entry = map.entry(name.to_owned()).or_default();
        if entry.contains(&col) {
            false
        } else {
            entry.push(col);
            true
        }
    };
    // Seed tape predicates and declared node/place/doc columns.
    for name in ["kind", "node_order", "text", "node_text", "name", "str", "value", "op_at", "host_node", "op"] {
        add(&mut map, name, 0);
    }
    add(&mut map, "field", 0);
    add(&mut map, "field", 2);
    for name in ["child", "tape", "node", "docof", "within", "precedes"] {
        add(&mut map, name, 0);
        add(&mut map, name, 1);
    }
    for decl in v.decls() {
        let name = v.text(decl.name());
        if name.starts_with("rr_near_child_") {
            add(&mut map, name, 0);
            add(&mut map, name, 1);
            add(&mut map, name, 2);
        } else if name.starts_with("rr_inside_") || name.starts_with("rr_has_") || name.starts_with("rr_nearest_") {
            add(&mut map, name, 0);
            add(&mut map, name, 1);
        }
        for (i, (_, ty)) in decl.cols().enumerate() {
            if matches!(v.text(ty), "node" | "place" | "doc") {
                add(&mut map, name, i);
            }
        }
        if let Some(dc) = crate::code_rule_dsl::typing::file_local::document_column(name) {
            add(&mut map, name, dc);
        }
    }
    // Propagate through rules: if a head variable appears in a doc-pin position of a positive body atom
    // (or is equated to `@doc($n)`), mark that head column as doc-pinned.
    let mut changed = true;
    while changed {
        changed = false;
        for rule in v.rules() {
            let mut pin_vars: FxHashSet<Slot> = FxHashSet::default();
            for l in rule.body() {
                match l.view() {
                    Lit::Atom(a) if !a.neg() => {
                        let aname = v.rel_name(a.rel());
                        if let Some(pcols) = map.get(aname) {
                            let args: Vec<TermRef<'_>> = a.args().collect();
                            for &ci in pcols {
                                if let Some(TermRef::Var(s)) = args.get(ci) {
                                    pin_vars.insert(*s);
                                }
                            }
                        }
                    }
                    Lit::Nearest { n, a, .. } => {
                        pin_vars.insert(n);
                        pin_vars.insert(a);
                    }
                    Lit::Cmp { l, op: CmpOp::Eq, r } => {
                        if let (TermRef::Var(s), TermRef::Call(f, _)) | (TermRef::Call(f, _), TermRef::Var(s)) = (l, r)
                            && v.text(f) == "doc"
                        {
                            pin_vars.insert(s);
                        }
                    }
                    _ => {}
                }
            }
            if pin_vars.is_empty() {
                continue;
            }
            let hname = v.rel_name(rule.head().rel());
            for (ci, t) in rule.head().args().enumerate() {
                if let TermRef::Var(s) = t
                    && pin_vars.contains(&s)
                    && add(&mut map, hname, ci)
                {
                    changed = true;
                }
            }
        }
    }
    map
}

/// Checks whether a rule is strictly document-local: every non-global positive, negated, and aggregate atom has at
/// least one `node`/`doc` variable (never `Wild`/const only), and all non-global atoms form ONE connected component
/// through shared `node`/`doc` variables and positive doc-local atoms.
fn is_doc_local_rule(
    v: &Version,
    rule: RuleRef<'_>,
    doc_pins: &FxHashMap<String, Vec<usize>>,
    is_global_const: &impl Fn(&str) -> bool,
) -> bool {
    // Union-find over Slot IDs appearing in doc-pin positions.
    let mut parent: FxHashMap<Slot, Slot> = FxHashMap::default();
    fn find(parent: &mut FxHashMap<Slot, Slot>, mut x: Slot) -> Slot {
        let mut root = x;
        while let Some(&p) = parent.get(&root) {
            if p == root {
                break;
            }
            root = p;
        }
        while let Some(&p) = parent.get(&x) {
            if p == root {
                break;
            }
            parent.insert(x, root);
            x = p;
        }
        root
    }
    fn union(parent: &mut FxHashMap<Slot, Slot>, a: Slot, b: Slot) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            parent.insert(ra, rb);
        }
    }

    let mut atom_anchors: Vec<Slot> = Vec::new();
    let mut check_atoms: Vec<Vec<Slot>> = Vec::new();
    let mut eq_pairs: Vec<(Slot, Slot)> = Vec::new();

    for l in rule.body() {
        match l.view() {
            Lit::Atom(a) => {
                let name = v.rel_name(a.rel());
                if name == "split_dot" || is_global_const(name) || is_neg_guest_check(v, a) {
                    continue;
                }
                let pcols = doc_pins.get(name).map_or(&[][..], Vec::as_slice);
                let args: Vec<TermRef<'_>> = a.args().collect();
                let mut vars = Vec::new();
                for &ci in pcols {
                    if let Some(TermRef::Var(s)) = args.get(ci) {
                        parent.entry(*s).or_insert(*s);
                        vars.push(*s);
                    }
                }
                if vars.is_empty() {
                    return false;
                }
                if a.neg() {
                    check_atoms.push(vars);
                } else {
                    let first = vars[0];
                    for &s in &vars[1..] {
                        union(&mut parent, first, s);
                    }
                    atom_anchors.push(first);
                }
            }
            Lit::Nearest { n, a, .. } => {
                parent.entry(n).or_insert(n);
                parent.entry(a).or_insert(a);
                union(&mut parent, n, a);
                atom_anchors.push(n);
            }
            Lit::Agg { atom, .. } => {
                let name = v.rel_name(atom.rel());
                if name == "split_dot" || is_global_const(name) {
                    continue;
                }
                let pcols = doc_pins.get(name).map_or(&[][..], Vec::as_slice);
                let args: Vec<TermRef<'_>> = atom.args().collect();
                let mut vars = Vec::new();
                for &ci in pcols {
                    if let Some(TermRef::Var(s)) = args.get(ci) {
                        parent.entry(*s).or_insert(*s);
                        vars.push(*s);
                    }
                }
                if vars.is_empty() {
                    return false;
                }
                check_atoms.push(vars);
            }
            Lit::Cmp { l, op: CmpOp::Eq, r } => {
                if let (Some(a), Some(b)) = (l.var(), r.var()) {
                    eq_pairs.push((a, b));
                } else if let (TermRef::Var(d), TermRef::Call(f, args)) | (TermRef::Call(f, args), TermRef::Var(d)) = (l, r)
                    && v.text(f) == "doc"
                    && let Some(TermRef::Var(n)) = args.into_iter().next()
                {
                    parent.entry(d).or_insert(d);
                    eq_pairs.push((d, n));
                }
            }
            _ => {}
        }
    }
    for (a, b) in eq_pairs {
        if parent.contains_key(&a) && parent.contains_key(&b) {
            union(&mut parent, a, b);
        }
    }

    let Some(&first) = atom_anchors.first() else {
        return false;
    };
    let root = find(&mut parent, first);
    for &s in &atom_anchors[1..] {
        if find(&mut parent, s) != root {
            return false;
        }
    }
    for vars in &check_atoms {
        // Every negated/agg atom must share at least one doc-pin variable in the main component!
        if !vars.iter().any(|&s| find(&mut parent, s) == root) {
            return false;
        }
    }
    true
}

/// Discovers maximal compilable per-file cones in `v` (avoiding `already_taken` relations from hand-written executors).
///
/// Key property: every exit `E` is annotated with ONLY the external reads that `E` transitively depends on
/// (`exit_reads[E]`), so an exit like `binding` NEVER falsely inherits `ann_host` from `look`!
pub fn discover_per_file_cones(
    v: &Version,
    about: &About,
    strata: &Strata,
    already_taken: &BTreeSet<RelId>,
) -> Vec<DiscoveredCone> {
    let kind_sets = collect_kind_sets(v);
    let doc_pins = infer_doc_pin_cols(v);

    // Index qualifiers, natives, lattices, requests, answers, facts, outputs, forms.
    let mut qualified: FxHashMap<&str, FxHashSet<&str>> = FxHashMap::default();
    for &(r, w) in &about.qualifiers {
        qualified.entry(v.text(r)).or_default().insert(v.text(w));
    }
    let is_qual = |name: &str, word: &str| qualified.get(name).is_some_and(|s| s.contains(word));
    let natives: FxHashSet<RelId> = about.natives.iter().map(|n| n.rel).collect();
    let lattices: FxHashSet<String> = v.lattice_decls().unwrap_or_default().into_keys().collect();
    let inputs: FxHashSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    let outputs: FxHashSet<RelId> = v.outputs().filter_map(|a| v.rel_of(a)).collect();
    let guest_answering = crate::code_rule_dsl::logic::plan::corpus::guests::answering(v);
    let mut answers: FxHashSet<String> = about.answers.iter().map(|&(_, a)| v.rel_name(a).to_owned()).collect();
    let mut requests: FxHashSet<String> = about.answers.iter().map(|&(q, _)| v.rel_name(q).to_owned()).collect();
    for (req, (produced, _)) in &guest_answering {
        requests.insert(req.clone());
        for p in produced {
            answers.insert(p.clone());
        }
    }
    let is_engine_request = |name: &str| -> bool {
        crate::code_rule_dsl::logic::rr::is_request(name)
            || crate::code_rule_dsl::logic::plan::corpus::guests::REQUESTS.contains(&name)
            || (name.ends_with("_req")
                && (name.starts_with("rr_")
                    || name
                        .split_once("_rr_")
                        .is_some_and(|(p, _)| p.len() > 1 && p[1..].bytes().all(|b| b.is_ascii_digit()))))
            || name.contains("rr_str_req")
            || name.contains("rr_value_req")
            || name.contains("rr_token_req")
    };

    let mut rules_by_head: FxHashMap<RelId, Vec<RuleRef<'_>>> = FxHashMap::default();
    for r in v.rules() {
        rules_by_head.entry(r.head().rel()).or_default().push(r);
    }

    // Check which relations have stated facts.
    let mut fact_rels: FxHashSet<&str> = FxHashSet::default();
    for f in v.all_facts() {
        if f.rows().len() > 0 {
            fact_rels.insert(v.text(f.name()));
        }
    }
    let has_facts = |name: &str| fact_rels.contains(name);

    // Only skip relations already swapped to a `cone.*` executor (regular `.form` relations like `nameref`,
    // `wstart_tape`, `attr_of`, `unparen`, `def_name`, `qualname` keep their exact oracle rules in `v` and SHOULD
    // be absorbed into the fused compiled cone!).
    let existing_cone_forms: FxHashSet<String> =
        crate::code_rule_dsl::logic::program_image::fields::ProgramFields::setting_values(v, "form")
            .into_iter()
            .filter_map(|t| {
                let mut parts = t.split_whitespace();
                let rel = parts.next()?.trim_matches('"');
                let form = parts.next()?.trim_matches('"');
                form.starts_with("cone.").then(|| rel.to_owned())
            })
            .collect();

    let supported_input = |name: &str| -> bool {
        if !inputs.contains(name)
            || answers.contains(name)
            || requests.contains(name)
            || crate::code_rule_dsl::logic::rr::is_request(name)
            || crate::code_rule_dsl::typing::file_local::POSITIONS.contains(&name)
            // Phase/stage inputs (`phase__rel`, e.g., an asked phase's `q__ask_in`) and `.keyed` settings
            // (`setting_input` and `phased::declared_key`, e.g., `tsconfig_for`/`tsconfig_path`/`package_for`) are
            // keyed per-file in the corpus memo (`OwnFile`/`by_path`/`by_key`, decisions 0665/0705) by how their
            // Datalog rules join `doc`/keys, and in asked phases partition round-2 partial hits from held non-ask
            // relations. Absorbing them into a `.form` replaces the join with `!input(_, _)`, downgrading memo keying
            // to `All` (invalidating every file when any setting or ask changes) and breaking partial hits.
            || name.contains("__")
            || crate::code_rule_dsl::typing::file_local::setting_input(name)
            || crate::code_rule_dsl::logic::plan::phased::declared_key(name).is_some()
            || name.contains("ann_host")
            || name.contains("ann_parse")
            || name.starts_with("rr_embed_")
            || name.starts_with("rr_ast_")
            || name.starts_with("rr_token_")
            || name.starts_with("matchall_")
            || name.starts_with("matchgroup_")
            || name.starts_with("done_")
            || matches!(
                name,
                "guest_of"
                    | "guest_place"
                    | "parsed"
                    | "parse_of"
                    | "splice_of"
                    | "sub_tape"
                    | "string_annotation"
                    | "tape_of"
                    | "unparse_of"
                    | "rr_program"
                    | "token"
                    | "prev_token"
                    | "comment"
                    | "name"
                    | "op_at"
                    | "str"
                    | "strprefix"
                    | "line_text"
                    | "node_text"
                    | "match_text"
                    | "src_line"
                    | "source"
                    | "raw_text"
                    | "str_part"
                    | "fstring_piece"
                    | "fstring_template"
                    | "value"
                    | "value_type"
                    | "static_value"
                    | "static_value_type_of"
                    | "tape"
                    | "structural_before"
                    | "structural_after"
                    | "end_point"
                    | "option"
                    | "token_text"
                    | "token_kind"
                    | "token_start_column"
                    | "document_line_by_number"
                    | "node_line_number"
                    | "node_end_line_number"
                    | "node_start_column"
            )
        {
            return false;
        }
        let Some(decl) = v.decl_of(name) else { return false };
        let mut node_cols = 0usize;
        for (_, ty) in decl.cols() {
            match v.text(ty) {
                "node" => node_cols += 1,
                "int" | "sym" | "number" | "symbol" | "doc" => {}
                _ => return false,
            }
        }
        // Reject multi-node cross-file inputs (e.g. `call_target(caller: node, callee: node)` where caller and
        // callee could live in different documents); single-node and non-node inputs are 100% exact per doc!
        node_cols <= 1
    };

    // Compute purely global (0-node, 0-doc), non-tape derived relations (e.g. `targets`, `py_version`, `py_platform`)
    // whose entire transitive dependency closure touches ZERO tape predicates, ZERO `node`/`doc`/`place` columns,
    // and ZERO answers/requests/natives/lattices/existing_cone_forms. Because they never depend on any tape relation,
    // excluding them from `eligible_rel` and admitting them as `ExternalRead` global inputs guarantees zero cycles
    // while pulling downstream per-file rules (`late_annotation` -> `builtin_at` -> `p92_C417`, `py_dead_at` -> `pt_rdefn`)
    // cleanly into `cone_vm`!
    let mut tape_or_doc_tainted: FxHashSet<RelId> = FxHashSet::default();
    for scc in &strata.sccs {
        for &r in scc {
            let name = v.rel_name(r);
            let bad_base = is_tape_pred(name)
                || already_taken.contains(&r)
                || natives.contains(&r)
                || existing_cone_forms.contains(name)
                || lattices.contains(name)
                || answers.contains(name)
                || requests.contains(name)
                || crate::code_rule_dsl::logic::rr::is_request(name)
                || is_qual(name, "read_located")
                || is_qual(name, "staged")
                || name.contains("__")
                || crate::code_rule_dsl::typing::file_local::setting_input(name)
                || crate::code_rule_dsl::logic::plan::phased::declared_key(name).is_some()
                || name.starts_with("staged_")
                || name.starts_with("rr_embed_")
                || name.contains("ann_host")
                || name.contains("ann_parse")
                || name.starts_with(crate::code_rule_dsl::logic::front::graph::GUEST_COPY)
                || doc_pins.get(name).is_some_and(|cols| !cols.is_empty())
                || crate::code_rule_dsl::typing::file_local::document_column(name).is_some();
            if bad_base {
                tape_or_doc_tainted.insert(r);
            }
        }
    }
    let mut taint_changed = true;
    while taint_changed {
        taint_changed = false;
        for (&r, rs) in &rules_by_head {
            if tape_or_doc_tainted.contains(&r) {
                continue;
            }
            let hit = rs.iter().any(|rule| {
                rule.body().any(|l| match l.view() {
                    Lit::Nearest { .. } | Lit::Ast { .. } => true,
                    Lit::Atom(a) | Lit::Agg { atom: a, .. } => {
                        let dep = a.rel();
                        let dn = v.rel_name(dep);
                        tape_or_doc_tainted.contains(&dep)
                            || is_tape_pred(dn)
                            || dn.contains("__")
                            || answers.contains(dn)
                            || requests.contains(dn)
                            || existing_cone_forms.contains(dn)
                            || doc_pins.get(dn).is_some_and(|cols| !cols.is_empty())
                            || crate::code_rule_dsl::typing::file_local::document_column(dn).is_some()
                            || matches!(
                                dn,
                                "doc"
                                    | "pkg"
                                    | "unpackaged"
                                    | "tape_error"
                                    | "path_part"
                                    | "file_name"
                                    | "syntax_error"
                                    | "line_count"
                                    | "doc_grammar"
                                    | "op"
                            )
                    }
                    _ => false,
                })
            });
            if hit {
                tape_or_doc_tainted.insert(r);
                taint_changed = true;
            }
        }
    }
    // Distinguish pure-global derived relations that depend on runtime inputs (`option`, `env`, phase inputs — e.g.
    // `targets`, `py_version`, `py_platform`) from pure static-fact unions (e.g. `lscope(k) :- scope(k) ; comp_scope(k)`).
    // Runtime-input globals stay outside `cone_vm` as `ExternalRead`s, while pure static-fact unions stay eligible for
    // `cone_vm` (eliminating an outer stratum AND letting `kind(s, k), lscope(k)` fuse into `ScanInKs`!).
    let mut reads_runtime_input: FxHashSet<RelId> = FxHashSet::default();
    for scc in &strata.sccs {
        for &r in scc {
            let name = v.rel_name(r);
            if inputs.contains(name)
                || matches!(
                    name,
                    "env"
                        | "option"
                        | "builtin"
                        | "references_given"
                        | "references_include"
                        | "references_exclude"
                        | "references_sibling"
                        | "references_field"
                )
            {
                reads_runtime_input.insert(r);
            }
        }
    }
    let mut rri_changed = true;
    while rri_changed {
        rri_changed = false;
        for (&r, rs) in &rules_by_head {
            if reads_runtime_input.contains(&r) {
                continue;
            }
            if rs.iter().any(|rule| rule.reads().any(|a| reads_runtime_input.contains(&a.rel()))) {
                reads_runtime_input.insert(r);
                rri_changed = true;
            }
        }
    }
    let mut pure_global_derived: FxHashSet<String> = FxHashSet::default();
    let mut pure_static_derived: FxHashSet<String> = FxHashSet::default();
    for scc in &strata.sccs {
        if scc.iter().any(|r| tape_or_doc_tainted.contains(r)) {
            continue;
        }
        let scc_reads_runtime = scc.iter().any(|r| reads_runtime_input.contains(r));
        for &r in scc {
            let name = v.rel_name(r);
            if inputs.contains(name) || !rules_by_head.contains_key(&r) {
                continue;
            }
            if let Some(decl) = v.decl_of(name) {
                let cols: Vec<_> = decl.cols().collect();
                if !cols.is_empty()
                    && cols.iter().all(|(_, ct)| matches!(v.text(*ct), "int" | "sym" | "number" | "symbol"))
                {
                    if scc_reads_runtime {
                        pure_global_derived.insert(name.to_owned());
                    } else {
                        pure_static_derived.insert(name.to_owned());
                    }
                }
            }
        }
    }

    let is_global_const = |name: &str| -> bool {
        (has_facts(name) && !rules_by_head.contains_key(&v.find(name).and_then(|a| v.rel_of(a)).unwrap_or(RelId(u32::MAX))))
            || pure_global_derived.contains(name)
            || pure_static_derived.contains(name)
            || name.starts_with("strtest_")
            || matches!(
                name,
                "env"
                    | "builtin"
                    | "references_given"
                    | "references_include"
                    | "references_exclude"
                    | "references_sibling"
                    | "references_field"
            )
            || (supported_input(name)
                && doc_pins.get(name).is_none_or(Vec::is_empty)
                && crate::code_rule_dsl::typing::file_local::document_column(name).is_none())
    };

    // Allowed external batch inputs: pure base/constant inputs plus single-node or non-node upstream phase inputs
    // (`v.inputs()`, `strtest_*`, etc.) that `ExecCall::read_opt` supplies cleanly as rows (never `answers` like
    // `guest_of`/`sub_tape`/`string_annotation` from `rr_embed_req`, and never `pure_static_derived` relations like
    // `lscope`, which `constants::Fold` folds to facts so `form_relation` would read them as empty SQL tables!).
    let allowed_external_base = |name: &str| -> bool {
        if is_tape_pred(name) {
            return true;
        }
        if answers.contains(name) || pure_static_derived.contains(name) {
            return false;
        }
        if is_global_const(name) || supported_input(name) {
            return true;
        }
        matches!(
            name,
            "doc"
                | "pkg"
                | "unpackaged"
                | "tape_error"
                | "path_part"
                | "file_name"
                | "syntax_error"
                | "line_count"
                | "doc_grammar"
                | "op"
        )
    };

    // Full dependency graph matching the planner's stratification graph (`forms.rs::depends_on` + `plan.rs`):
    // rules, natives, gates (`about.gate_list`), `about.answers`, `guests::answering`, and `WORLD` answers.
    let mut full_reads: FxHashMap<RelId, Vec<RelId>> = FxHashMap::default();
    for (&h, rs) in &rules_by_head {
        let e = full_reads.entry(h).or_default();
        for rule in rs {
            for a in rule.reads() {
                e.push(a.rel());
            }
        }
    }
    for n in &about.natives {
        full_reads.entry(n.rel).or_default().extend(n.reads.iter().copied());
    }
    for g in &about.gate_list {
        if let Some(done) = v.rel_of(g.key) {
            let e = full_reads.entry(done).or_default();
            if let Some(rel) = g.rel.get() {
                e.push(rel);
            }
            if let Some(src) = g.src.get().and_then(|a| v.rel_of(a)) {
                e.push(src);
            }
            e.extend(g.deps.iter().copied());
        }
    }
    for &(q, p) in &about.answers {
        full_reads.entry(p).or_default().push(q);
    }
    for (req, (produced, _)) in &guest_answering {
        if let Some(q) = v.rel(req) {
            for p in produced {
                if let Some(pid) = v.rel(p) {
                    full_reads.entry(pid).or_default().push(q);
                }
            }
        }
    }
    for &(ans, req) in crate::code_rule_dsl::logic::rr::WORLD.iter() {
        if let (Some(a), Some(q)) = (v.rel(ans), v.rel(req)) {
            full_reads.entry(a).or_default().push(q);
        }
    }

    let diag = std::env::var_os("RERAIL_CONE_VM_PROF").is_some();
    // Pass 1: Identify every SCC whose relations are individually per-file & compilable.
    // Never silently drop positive `host_node` (or guest-dependent) rules: if a relation has a rule `cone_vm`
    // cannot evaluate faithfully, reject the relation so it stays as normal Datalog rules.
    // `staged` / `cross_file` relations are admitted ONLY when they carry a `node`/`doc` column and every rule
    // defining them is strictly doc-anchored (`is_doc_local_rule`), pulling doc-local staged exits like
    // `rf_imported`, `rf_named_fn`, `rf_class_name` into `cone_vm` while rejecting cross-file joins!
    let mut eligible_rel: FxHashSet<RelId> = FxHashSet::default();
    let mut staged_or_cf: FxHashSet<RelId> = FxHashSet::default();
    for scc in &strata.sccs {
        let mut scc_ok = !scc.is_empty();
        for &r in scc {
            let name = v.rel_name(r);
            let is_scf = is_qual(name, "cross_file") || is_qual(name, "staged");
            if is_scf {
                staged_or_cf.insert(r);
            }
            let reason: Option<String> = if already_taken.contains(&r) {
                Some("already_taken".into())
            } else if pure_global_derived.contains(name) {
                Some("pure_global_derived".into())
            } else if is_tape_pred(name) {
                Some("tape_pred".into())
            } else if inputs.contains(name) {
                Some("input".into())
            } else if natives.contains(&r) {
                Some("native".into())
            } else if existing_cone_forms.contains(name) {
                Some("existing_cone_form".into())
            } else if lattices.contains(name) {
                Some("lattice".into())
            } else if answers.contains(name) || requests.contains(name) {
                Some("answer_or_req".into())
            } else if has_facts(name) {
                Some("has_facts".into())
            } else if crate::code_rule_dsl::logic::rr::is_request(name) {
                Some("is_request".into())
            } else if is_qual(name, "read_located") {
                Some("qualifier".into())
            } else if is_qual(name, "cross_file") {
                // `FileLocal` always places a `cross_file`-declared relation in the cross-file part, where
                // decision 0727 forbids reading base relations (`doc`, `pkg`, `op`, `node`). A `.form` exit's
                // `ordering_rule` binds `doc`/`node` and its external reads, which would violate 0727.
                Some("cross_file".into())
            } else if is_qual(name, "staged") && !outputs.contains(&r) {
                Some("staged_pending_cut".into())
            } else if name.starts_with("staged_")
                || name.starts_with("rr_embed_")
                || name.starts_with(crate::code_rule_dsl::logic::front::graph::GUEST_COPY)
                || name.contains("ann_host")
                || name.contains("ann_parse")
            {
                Some("prefix".into())
            } else if let Some(decl) = v.decl_of(name) {
                if let Some((cn, ct)) = decl.cols().find(|(_, t)| !matches!(v.text(*t), "node" | "int" | "sym" | "number" | "symbol" | "doc")) {
                    Some(format!("col_type({}:{})", v.text(cn), v.text(ct)))
                } else if is_scf && doc_pins.get(name).is_none_or(Vec::is_empty) {
                    Some("staged_no_doc_col".into())
                } else if let Some(rs) = rules_by_head.get(&r) {
                    if rs.is_empty() {
                        Some("no_rules".into())
                    } else if let Some(bad) = rs.iter().find(|rule| !rule_supported(v, **rule, &kind_sets)) {
                        Some(format!("rule_unsupported({})", v.show_rule(*bad)))
                    } else if rs.iter().any(|rule| is_unbounded_node_self_join(v, *rule)) {
                        Some("unbounded_node_self_join".into())
                    } else if is_scf && !rs.iter().all(|rule| is_doc_local_rule(v, *rule, &doc_pins, &is_global_const)) {
                        Some("staged_not_doc_local".into())
                    } else {
                        None
                    }
                } else {
                    Some("no_rules".into())
                }
            } else {
                Some("undeclared".into())
            };
            if let Some(why) = reason {
                if diag && matches!(name, "walk" | "look" | "scope_up" | "binding" | "bound_in" | "rf_bind" | "rf_ref" | "rf_names" | "rf_ref_sym" | "rf_fn_at" | "rf_from_function" | "rf_mlast" | "rf_mbind" | "rf_imported" | "rf_named_fn" | "rf_module") {
                    eprintln!("[cone_vm diag] pass1 reject {name}: {why}");
                }
                scc_ok = false;
                break;
            }
        }
        if scc_ok {
            eligible_rel.extend(scc.iter().copied());
        }
    }

    // Pass 2: Greatest fixpoint — an eligible relation must read ONLY eligible relations, tape predicates,
    // static fact tables, or allowed external base relations. Any rule reading a `staged`/`cross_file`
    // relation must itself be strictly doc-local (`is_doc_local_rule`) so cross-file joins stay outside!
    // Also exclude any relation that sits in a full-graph SCC (including `guests::answering`, `about.answers`,
    // and `about.gate_list` cycle edges) with any non-eligible relation, so `cone_vm` never synthesizes a
    // `.form` in a recursive stratum (`plan.rs`).
    let full_sccs: Vec<Vec<RelId>> = {
        let mut nodes: Vec<RelId> = full_reads.keys().copied().collect();
        for deps in full_reads.values() {
            nodes.extend(deps.iter().copied());
        }
        nodes.sort_unstable();
        nodes.dedup();
        let mut index_of: FxHashMap<RelId, u32> = FxHashMap::default();
        let mut low_of: FxHashMap<RelId, u32> = FxHashMap::default();
        let mut on_stack: FxHashSet<RelId> = FxHashSet::default();
        let mut stack: Vec<RelId> = Vec::new();
        let mut sccs: Vec<Vec<RelId>> = Vec::new();
        let mut counter = 0u32;
        let mut frames: Vec<(RelId, usize)> = Vec::new();
        for root in nodes {
            if index_of.contains_key(&root) {
                continue;
            }
            index_of.insert(root, counter);
            low_of.insert(root, counter);
            counter += 1;
            stack.push(root);
            on_stack.insert(root);
            frames.push((root, 0));
            while let Some(&mut (u, ref mut at)) = frames.last_mut() {
                let adj = full_reads.get(&u).map_or(&[][..], Vec::as_slice);
                if let Some(&w) = adj.get(*at) {
                    *at += 1;
                    if let std::collections::hash_map::Entry::Vacant(e) = index_of.entry(w) {
                        e.insert(counter);
                        low_of.insert(w, counter);
                        counter += 1;
                        stack.push(w);
                        on_stack.insert(w);
                        frames.push((w, 0));
                    } else if on_stack.contains(&w) {
                        let lo = low_of[&u].min(index_of[&w]);
                        low_of.insert(u, lo);
                    }
                    continue;
                }
                frames.pop();
                if let Some(&(parent, _)) = frames.last() {
                    let lo = low_of[&parent].min(low_of[&u]);
                    low_of.insert(parent, lo);
                }
                if low_of[&u] == index_of[&u] {
                    let mut scc = Vec::new();
                    while let Some(w) = stack.pop() {
                        on_stack.remove(&w);
                        scc.push(w);
                        if w == u {
                            break;
                        }
                    }
                    sccs.push(scc);
                }
            }
        }
        sccs
    };

    let mut changed = true;
    while changed {
        changed = false;
        let mut drop_sccs: Vec<RelId> = Vec::new();
        for fscc in &full_sccs {
            if fscc.len() > 1 && fscc.iter().any(|r| eligible_rel.contains(r)) && fscc.iter().any(|r| !eligible_rel.contains(r)) {
                drop_sccs.extend(fscc.iter().copied().filter(|r| eligible_rel.contains(r)));
            }
        }
        for scc in &strata.sccs {
            if !scc.iter().all(|r| eligible_rel.contains(r)) {
                continue;
            }
            let ok = scc.iter().all(|&r| {
                let rs = rules_by_head.get(&r).map(Vec::as_slice).unwrap_or(&[]);
                rs.iter().all(|rule| {
                    let reads_ok = rule.reads().all(|a| {
                        let dep = a.rel();
                        let dname = v.rel_name(dep);
                        eligible_rel.contains(&dep)
                            || allowed_external_base(dname)
                            || is_neg_guest_check(v, a)
                    });
                    if !reads_ok {
                        return false;
                    }
                    let touches_scf = rule.reads().any(|a| staged_or_cf.contains(&a.rel()));
                    if touches_scf && !is_doc_local_rule(v, *rule, &doc_pins, &is_global_const) {
                        return false;
                    }
                    true
                })
            });
            if !ok {
                if diag {
                    for &r in scc {
                        let name = v.rel_name(r);
                        if matches!(name, "walk" | "look" | "scope_up" | "binding" | "bound_in" | "rf_bind" | "rf_ref" | "rf_names" | "rf_ref_sym" | "rf_fn_at" | "rf_from_function" | "rf_mlast" | "rf_mbind") {
                            let bad: Vec<&str> = rules_by_head.get(&r).into_iter().flatten()
                                .flat_map(|rule| rule.reads())
                                .map(|a| v.rel_name(a.rel()))
                                .filter(|dn| {
                                    let dep = v.find(dn).and_then(|x| v.rel_of(x));
                                    !(dep.is_some_and(|d| eligible_rel.contains(&d)) || allowed_external_base(dn))
                                })
                                .collect();
                            eprintln!("[cone_vm diag] pass2 drop {name}: depends on {bad:?}");
                        }
                    }
                }
                drop_sccs.extend(scc.iter().copied());
            }
        }
        if !drop_sccs.is_empty() {
            for r in drop_sccs {
                eligible_rel.remove(&r);
            }
            changed = true;
        }
    }

    // Pass 3: Keep eligible relations that touch the tape OR are transitively read by a tape-touching relation
    // (so per-doc helpers like `rf_module`/`rf_doc_name`/`rf_path_module` that read `doc`/`pkg` stay inside the cone!).
    let mut touches_tape: FxHashSet<RelId> = FxHashSet::default();
    let mut grew = true;
    while grew {
        grew = false;
        for &r in &eligible_rel {
            if touches_tape.contains(&r) {
                continue;
            }
            let hit = rules_by_head.get(&r).into_iter().flatten().any(|rule| {
                rule.body().any(|l| match l.view() {
                    Lit::Nearest { .. } => true,
                    Lit::Atom(a) | Lit::Agg { atom: a, .. } => {
                        let dep = a.rel();
                        let dn = v.rel_name(dep);
                        is_tape_pred(dn) || touches_tape.contains(&dep)
                    }
                    _ => false,
                })
            });
            if hit {
                touches_tape.insert(r);
                grew = true;
            }
        }
    }
    if touches_tape.is_empty() {
        return Vec::new();
    }
    // Keep every `touches_tape` relation plus every eligible relation it transitively reads.
    let mut keep_rel: FxHashSet<RelId> = FxHashSet::default();
    let mut kstack: Vec<RelId> = touches_tape.iter().copied().collect();
    while let Some(r) = kstack.pop() {
        if !eligible_rel.contains(&r) || !keep_rel.insert(r) {
            continue;
        }
        for rule in rules_by_head.get(&r).into_iter().flatten() {
            for a in rule.reads() {
                if eligible_rel.contains(&a.rel()) {
                    kstack.push(a.rel());
                }
            }
        }
    }
    eligible_rel.retain(|r| keep_rel.contains(r));

    for scc in &strata.sccs {
        if scc.iter().any(|r| eligible_rel.contains(r)) && !scc.iter().all(|r| eligible_rel.contains(r)) {
            for r in scc {
                eligible_rel.remove(r);
            }
        }
    }

    if eligible_rel.len() < 3 {
        return Vec::new();
    }

    // Trivial 1-rule, 1-tape-literal aliases (like `scope_node($n, $s) :- nearest($n, $s, ks20)`,
    // `doc_of($n, $d) :- docof($n, $d)`, `rf_start($n, $s) :- node(_, $n, _, $s, _)`) must NOT be exported as `.form`
    // exits: leaving their 1-line rule in `v` lets `plan.inline` inline them into outside readers (preserving
    // `demand::over`'s cardinality propagation and avoiding materializing whole-AST `.form` exit tables!).
    // Internal cone relations may still read them inside `cone_vm`.
    let is_doc_guard = |l: &Lit<'_>| -> bool {
        match l {
            Lit::Atom(a) if a.neg() => matches!(v.rel_name(a.rel()), "guest_of" | "ann_host" | "host_node"),
            Lit::Cmp { l: lhs, op: CmpOp::Lt | CmpOp::Le, r: TermRef::Int(_) } => {
                matches!(*lhs, TermRef::Call(f, _) if v.text(f) == "doc")
            }
            _ => false,
        }
    };
    let is_trivial_tape_alias = |r: RelId| -> bool {
        let Some(rs) = rules_by_head.get(&r) else { return false };
        if match_is_or_within_rules(v, rs).is_some() {
            return true;
        }
        if rs.len() != 1 {
            return false;
        }
        if match_node_span_cmp_rule(v, rs[0]).is_some() {
            return true;
        }
        let body: Vec<Lit<'_>> = rs[0].body().map(|l| l.view()).filter(|l| !is_doc_guard(l)).collect();
        if body.len() != 1 {
            return false;
        }
        match body[0] {
            Lit::Nearest { .. } => true,
            Lit::Atom(a) if !a.neg() => is_tape_pred(v.rel_name(a.rel())),
            _ => false,
        }
    };

    // Pass 4: Find live relations reachable from outputs, engine/guest/world requests, demands, and gates
    // (following rules, natives, `about.answers`, `guests::answering`, `about.gate_list`, and `WORLD` edges).
    // When `v` declares outputs, dead library rules (e.g., unused `sym_of`, `ref_site`, `reference_open`,
    // `rf_head_open`, `rf_opaque`) are pruned before computing cone exits so `cone_vm` neither executes dead
    // internal strata nor materializes unused exit tables!
    let live_outside: Option<FxHashSet<RelId>> = if !outputs.is_empty() {
        let mut live_all: FxHashSet<RelId> = outputs.iter().copied().collect();
        for &a in &about.demand {
            if let Some(r) = v.rel_of(a) {
                live_all.insert(r);
            }
        }
        for &a in &about.gate_keys {
            if let Some(r) = v.rel_of(a) {
                live_all.insert(r);
            }
        }
        for g in &about.gate_list {
            if let Some(r) = v.rel_of(g.key) {
                live_all.insert(r);
            }
            if let Some(r) = g.rel.get() {
                live_all.insert(r);
            }
            if let Some(r) = g.src.get().and_then(|a| v.rel_of(a)) {
                live_all.insert(r);
            }
            live_all.extend(g.deps.iter().copied());
        }
        for &h in rules_by_head.keys() {
            let hname = v.rel_name(h);
            if requests.contains(hname) || is_engine_request(hname) {
                live_all.insert(h);
            }
        }
        let mut work: Vec<RelId> = live_all.iter().copied().collect();
        while let Some(r) = work.pop() {
            if let Some(deps) = full_reads.get(&r) {
                for &dep in deps {
                    if live_all.insert(dep) {
                        work.push(dep);
                    }
                }
            }
        }
        Some(live_all)
    } else {
        None
    };

    // Pure static-fact unions (like `lscope`, `lfscope`, `fdef`) stay inside `cone_vm` (enabling `ScanInKs` fusion)
    // AND keep their 2-line rules in `v` when read by outside rules (never exported as unlocated `.form` exits and
    // never peeled into `ExternalRead`s where `constants::Fold` would leave `form_relation` reading an empty SQL table).
    let is_keep_in_v = |r: RelId| -> bool {
        is_trivial_tape_alias(r) || pure_static_derived.contains(v.rel_name(r))
    };

    // A `.form` exit whose ordering rule (`forms::ordering_rule`) binds neither a `node` column nor a declared `doc`
    // column (`ProgramFields::docs`) cannot be located by `file_local::Locate`, which disables per-file memoization for
    // the entire phase/program (e.g. `py_names`'s `obj_at(p: symbol, k: symbol)` and `attr_at(p: symbol, k: symbol)`).
    // Iteratively peel any such candidate exit (with its SCC) out of `eligible_rel` so its rule stays in `v` for
    // `Locate` to attach a document column while its located upstream dependencies remain inside `cone_vm`.
    let doc_cols_v = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::docs(v);
    let has_doc_rel = v.decl_of("doc").is_some();
    let has_form_location = |r: RelId| -> bool {
        let name = v.rel_name(r);
        if has_doc_rel && doc_cols_v.get(name).is_some_and(|ds| !ds.is_empty()) {
            return true;
        }
        v.decl_of(name).is_some_and(|decl| decl.cols().any(|(_, t)| v.text(t) == "node"))
    };
    let scc_of: FxHashMap<RelId, usize> = strata
        .sccs
        .iter()
        .enumerate()
        .flat_map(|(i, scc)| scc.iter().map(move |&r| (r, i)))
        .collect();
    let (read_by_outside, outside_trivial) = loop {
        let mut read_by_outside: BTreeSet<RelId> = BTreeSet::new();
        let mut outside_trivial: BTreeSet<RelId> = BTreeSet::new();
        for r in v.rules() {
            let h = r.head().rel();
            if !eligible_rel.contains(&h) && live_outside.as_ref().is_none_or(|lo| lo.contains(&h)) {
                for a in r.reads() {
                    if eligible_rel.contains(&a.rel()) {
                        if is_keep_in_v(a.rel()) {
                            outside_trivial.insert(a.rel());
                        } else {
                            read_by_outside.insert(a.rel());
                        }
                    }
                }
            }
        }
        for n in &about.natives {
            if !eligible_rel.contains(&n.rel) && live_outside.as_ref().is_none_or(|lo| lo.contains(&n.rel)) {
                for &dep in &n.reads {
                    if eligible_rel.contains(&dep) {
                        if is_keep_in_v(dep) {
                            outside_trivial.insert(dep);
                        } else {
                            read_by_outside.insert(dep);
                        }
                    }
                }
            }
        }
        for g in &about.gate_list {
            let gkey = v.rel_of(g.key);
            if gkey.is_none_or(|k| !eligible_rel.contains(&k) && live_outside.as_ref().is_none_or(|lo| lo.contains(&k))) {
                for dep in g.rel.get().into_iter().chain(g.src.get().and_then(|a| v.rel_of(a))).chain(g.deps.iter().copied()) {
                    if eligible_rel.contains(&dep) {
                        if is_keep_in_v(dep) {
                            outside_trivial.insert(dep);
                        } else {
                            read_by_outside.insert(dep);
                        }
                    }
                }
            }
        }
        for &o in &outputs {
            if eligible_rel.contains(&o) {
                if is_keep_in_v(o) {
                    outside_trivial.insert(o);
                } else {
                    read_by_outside.insert(o);
                }
            }
        }
        let unlocated_exits: Vec<RelId> = read_by_outside.iter().copied().filter(|&r| !has_form_location(r)).collect();
        if unlocated_exits.is_empty() {
            break (read_by_outside, outside_trivial);
        }
        for r in unlocated_exits {
            if let Some(&si) = scc_of.get(&r) {
                for &m in &strata.sccs[si] {
                    eligible_rel.remove(&m);
                }
            } else {
                eligible_rel.remove(&r);
            }
        }
        // Re-close `eligible_rel` after peeling so no remaining eligible relation reads a peeled non-external relation.
        let mut peel_changed = true;
        while peel_changed {
            peel_changed = false;
            let mut drop_more: Vec<RelId> = Vec::new();
            for scc in &strata.sccs {
                if !scc.iter().all(|r| eligible_rel.contains(r)) {
                    continue;
                }
                let ok = scc.iter().all(|&r| {
                    rules_by_head.get(&r).into_iter().flatten().all(|rule| {
                        rule.reads().all(|a| {
                            let dep = a.rel();
                            eligible_rel.contains(&dep)
                                || allowed_external_base(v.rel_name(dep))
                                || is_neg_guest_check(v, a)
                        })
                    })
                });
                if !ok {
                    drop_more.extend(scc.iter().copied());
                }
            }
            if !drop_more.is_empty() {
                for r in drop_more {
                    eligible_rel.remove(&r);
                }
                peel_changed = true;
            }
        }
        if eligible_rel.len() < 3 {
            return Vec::new();
        }
    };
    if read_by_outside.is_empty() {
        return Vec::new();
    }

    let mut live: BTreeSet<RelId> = BTreeSet::new();
    let mut stack: Vec<RelId> = read_by_outside.iter().copied().collect();
    while let Some(r) = stack.pop() {
        if !eligible_rel.contains(&r) || !live.insert(r) {
            continue;
        }
        for rule in rules_by_head.get(&r).into_iter().flatten() {
            for a in rule.reads() {
                if eligible_rel.contains(&a.rel()) {
                    stack.push(a.rel());
                }
            }
        }
    }
    let exits_all: Vec<RelId> = read_by_outside.into_iter().filter(|r| live.contains(r)).collect();
    let keep_rules_all: BTreeSet<RelId> = outside_trivial.into_iter().filter(|r| live.contains(r)).collect();
    if diag {
        let outs: Vec<&str> = outputs.iter().map(|r| v.rel_name(*r)).collect();
        let exs: Vec<&str> = exits_all.iter().map(|r| v.rel_name(*r)).collect();
        eprintln!("[cone_vm diag] outputs={} ({:?}) exits={} ({:?})", outs.len(), outs, exs.len(), exs);
    }
    if exits_all.is_empty() {
        return Vec::new();
    }

    // Partition `live` into weakly connected components over internal dependency edges so disconnected rule
    // subgraphs NEVER share one `auto.<digest>` form (decision 0225 §2: editing an unrelated rule must keep
    // partial-hit memoization for untouched subgraphs intact).
    let mut adj: FxHashMap<RelId, Vec<RelId>> = FxHashMap::default();
    for &r in &live {
        for rule in rules_by_head.get(&r).into_iter().flatten() {
            for a in rule.reads() {
                let dep = a.rel();
                if dep != r && live.contains(&dep) {
                    adj.entry(r).or_default().push(dep);
                    adj.entry(dep).or_default().push(r);
                }
            }
        }
    }
    let mut visited: FxHashSet<RelId> = FxHashSet::default();
    let mut components: Vec<BTreeSet<RelId>> = Vec::new();
    for &seed in &live {
        if !visited.insert(seed) {
            continue;
        }
        let mut comp: BTreeSet<RelId> = BTreeSet::new();
        let mut q = vec![seed];
        while let Some(u) = q.pop() {
            comp.insert(u);
            if let Some(nbrs) = adj.get(&u) {
                for &w in nbrs {
                    if visited.insert(w) {
                        q.push(w);
                    }
                }
            }
        }
        components.push(comp);
    }

    // Compute per-exit exact transitive external reads (so e.g. `binding` does NOT inherit `ann_host`!).
    let is_external_read = |name: &str| -> bool {
        !is_tape_pred(name)
            && name != "ann_host"
            && name != "host_node"
            && name != "guest_of"
            && !(has_facts(name) && !rules_by_head.contains_key(&v.find(name).and_then(|a| v.rel_of(a)).unwrap_or(RelId(u32::MAX))))
    };

    let mut rec_rels: FxHashSet<RelId> = FxHashSet::default();
    for scc in &strata.sccs {
        if scc.len() > 1 {
            rec_rels.extend(scc.iter().copied());
        } else if let Some(&r) = scc.first()
            && rules_by_head
                .get(&r)
                .into_iter()
                .flatten()
                .any(|rule| rule.reads().any(|a| a.rel() == r))
        {
            rec_rels.insert(r);
        }
    }

    // Relations carrying an explicit `.layout ... key(...)` fact: a small, non-recursive component containing
    // a keyed layout relation (e.g. `forms_tests`'s `start` / `start_tape` fork test) is left as rules so
    // `keeps::fork` ("one pass a name") and explicit Rust `.form` declarations run directly on it; real libraries
    // (`scopes.rerail`, `references.rerail`) are either recursive (`has_rec_tape`) or large (`comp.len() >= 32`).
    let keyed_layout_rels: FxHashSet<RelId> = about
        .layouts
        .iter()
        .filter(|e| {
            e.1.iter()
                .any(|f| matches!(f, crate::code_rule_dsl::logic::front::ArchivedLayoutFact::Key(_)))
        })
        .map(|e| e.0)
        .collect();

    let mut out_cones: Vec<DiscoveredCone> = Vec::new();
    for comp in components {
        let exits: Vec<RelId> = exits_all.iter().copied().filter(|r| comp.contains(r)).collect();
        let exit_set: FxHashSet<RelId> = exits.iter().copied().collect();
        let multi_tape_exits = exits.iter().filter(|r| touches_tape.contains(r)).count() >= 2;
        let has_rec_tape = comp.iter().any(|r| rec_rels.contains(r) && touches_tape.contains(r));
        let has_keyed_layout = comp.iter().any(|r| keyed_layout_rels.contains(r));
        if (comp.len().saturating_sub(exits.len()) < 6 && !(comp.len() >= 3 && multi_tape_exits) && !has_rec_tape)
            || (!has_rec_tape && has_keyed_layout && comp.len() < 32)
            || exits.is_empty()
        {
            continue;
        }

        let mut exit_reads: BTreeMap<RelId, Vec<String>> = BTreeMap::new();
        let mut all_reads_set: BTreeSet<String> = BTreeSet::new();
        for &ex in &exits {
            let mut seen: FxHashSet<RelId> = FxHashSet::default();
            let mut st = vec![ex];
            let mut ext: BTreeSet<String> = BTreeSet::new();
            while let Some(r) = st.pop() {
                if !seen.insert(r) {
                    continue;
                }
                for rule in rules_by_head.get(&r).into_iter().flatten() {
                    for a in rule.reads() {
                        let dep = a.rel();
                        if comp.contains(&dep) {
                            st.push(dep);
                        } else {
                            let dn = v.rel_name(dep);
                            if is_external_read(dn) {
                                ext.insert(dn.to_owned());
                                all_reads_set.insert(dn.to_owned());
                            }
                        }
                    }
                }
            }
            exit_reads.insert(ex, ext.into_iter().collect());
        }

        // Verify that attaching `all_reads_set` to every exit `.form` cannot close a cycle through `full_reads`
        // (rules outside `comp`, natives, gates, `about.answers`, `guests::answering`, `WORLD`).
        let mut cycle_seen: FxHashSet<RelId> = FxHashSet::default();
        let mut cycle_work: Vec<RelId> = all_reads_set.iter().filter_map(|n| v.rel(n)).collect();
        let mut closes_cycle = false;
        while let Some(u) = cycle_work.pop() {
            if exit_set.contains(&u) {
                closes_cycle = true;
                break;
            }
            if !cycle_seen.insert(u) || comp.contains(&u) {
                continue;
            }
            if let Some(deps) = full_reads.get(&u) {
                cycle_work.extend(deps.iter().copied());
            }
        }
        if closes_cycle {
            continue;
        }

        // Compute `keep_rules`: trivial tape aliases, `pure_static_derived` relations read outside, AND any
        // non-exit cone relation still referenced by ANY rule, native, or gate outside `comp` (even a dead rule
        // not yet pruned before `FileLocal` runs), closed transitively over non-exit cone dependencies, so
        // `swap_auto_only` never drops a relation's rules while any rule remaining in `v` reads it (RR323).
        let mut keep_rules: BTreeSet<RelId> = keep_rules_all
            .iter()
            .copied()
            .filter(|r| comp.contains(r) && !exit_set.contains(r))
            .collect();
        let mut kq: Vec<RelId> = keep_rules.iter().copied().collect();
        for r in v.rules() {
            let h = r.head().rel();
            if !comp.contains(&h) {
                for a in r.reads() {
                    let dep = a.rel();
                    if comp.contains(&dep) && !exit_set.contains(&dep) && keep_rules.insert(dep) {
                        kq.push(dep);
                    }
                }
            }
        }
        for n in &about.natives {
            if !comp.contains(&n.rel) {
                for &dep in &n.reads {
                    if comp.contains(&dep) && !exit_set.contains(&dep) && keep_rules.insert(dep) {
                        kq.push(dep);
                    }
                }
            }
        }
        for g in &about.gate_list {
            let gkey = v.rel_of(g.key);
            if gkey.is_none_or(|k| !comp.contains(&k)) {
                for dep in g.rel.get().into_iter().chain(g.src.get().and_then(|a| v.rel_of(a))).chain(g.deps.iter().copied()) {
                    if comp.contains(&dep) && !exit_set.contains(&dep) && keep_rules.insert(dep) {
                        kq.push(dep);
                    }
                }
            }
        }
        while let Some(kr) = kq.pop() {
            for rule in rules_by_head.get(&kr).into_iter().flatten() {
                for a in rule.reads() {
                    let dep = a.rel();
                    if comp.contains(&dep) && !exit_set.contains(&dep) && keep_rules.insert(dep) {
                        kq.push(dep);
                    }
                }
            }
        }

        if diag {
            let scf_live: Vec<&str> = comp.iter().filter(|r| staged_or_cf.contains(r)).map(|r| v.rel_name(*r)).collect();
            eprintln!("[cone_vm diag] discovered comp live={} exits={} all_reads={:?} scf_live={:?}", comp.len(), exits.len(), all_reads_set, scf_live);
        }

        // Compute stable content digest of the cone's rules + exits + ALL referenced static facts + kindsets!
        let digest = {
            use sha2::Digest as _;
            let mut h = sha2::Sha256::new();
            h.update(b"cone_vm_v2\0");
            for &ex in &exits {
                h.update(v.rel_name(ex).as_bytes());
                h.update(b"\0");
            }
            h.update(b"--rules--\0");
            let mut rtexts: Vec<String> = comp
                .iter()
                .flat_map(|&r| rules_by_head.get(&r).into_iter().flatten().copied())
                .map(|r| v.show_rule(r))
                .collect();
            rtexts.sort();
            for t in &rtexts {
                h.update(t.as_bytes());
                h.update(b"\n");
            }
            // Hash every stated fact table referenced by any rule in the cone (e.g. `references_given`,
            // `references_sibling`, `references_field`, `references_include`, `references_exclude`, options, etc.)
            // so two runs with different `.references` or fact tables NEVER share a cached `CompiledCone`!
            h.update(b"--facts--\0");
            let mut ref_fact_names: BTreeSet<String> = BTreeSet::new();
            for &r in &comp {
                for rule in rules_by_head.get(&r).into_iter().flatten() {
                    for a in rule.reads() {
                        let dep = a.rel();
                        if !comp.contains(&dep) {
                            let dn = v.rel_name(dep);
                            if has_facts(dn) {
                                ref_fact_names.insert(dn.to_owned());
                            }
                        }
                    }
                }
            }
            for fname in &ref_fact_names {
                h.update(fname.as_bytes());
                h.update(b"\0");
                let mut frows: Vec<String> = Vec::new();
                for f in v.all_facts() {
                    if v.text(f.name()) != fname {
                        continue;
                    }
                    for row in f.rows() {
                        let mut line = String::new();
                        for cell in row {
                            match cell {
                                Cell::Int(i) => line.push_str(&format!("i{i}\t")),
                                Cell::Str(a) => line.push_str(&format!("s{}\t", v.text(a))),
                                Cell::Branded(b) => line.push_str(&format!("b{b:?}\t")),
                            }
                        }
                        frows.push(line);
                    }
                }
                frows.sort();
                for line in frows {
                    h.update(line.as_bytes());
                    h.update(b"\n");
                }
            }
            h.finalize().into()
        };

        out_cones.push(DiscoveredCone {
            relations: comp,
            exits,
            keep_rules,
            exit_reads,
            all_reads: all_reads_set.into_iter().collect(),
            digest,
        });
    }

    out_cones
}

/// Compiles a `DiscoveredCone` into a ready-to-run `CompiledCone` executor.
/// On failure inside a specific rule, returns `(Some(head_rel), msg)` so the caller can exclude just that relation
/// and retry discovery without discarding the rest of the cone!
pub fn compile_cone(v: &Version, strata: &Strata, disc: &DiscoveredCone) -> Result<CompiledCone, (Option<RelId>, String)> {
    let kind_sets_map = collect_kind_sets(v);
    let mut rules_by_head: FxHashMap<RelId, Vec<RuleRef<'_>>> = FxHashMap::default();
    for r in v.rules() {
        let h = r.head().rel();
        if disc.relations.contains(&h) {
            rules_by_head.entry(h).or_default().push(r);
        }
    }

    // 1. Pre-intern all string constants (`""` is always Sym 0).
    let mut const_strs: Vec<String> = vec![String::new()];
    let mut const_str_index: FxHashMap<String, u32> = FxHashMap::default();
    const_str_index.insert(String::new(), 0);
    let mut intern_const = |s: &str| -> u32 {
        if let Some(&id) = const_str_index.get(s) {
            return id;
        }
        let id = const_strs.len() as u32;
        const_strs.push(s.to_owned());
        const_str_index.insert(s.to_owned(), id);
        id
    };

    let mut tape_schema = TapeSchema::default();
    let mut rel_id_of: FxHashMap<String, usize> = FxHashMap::default();
    let mut rels: Vec<RelMeta> = Vec::new();
    let mut static_facts: Vec<StaticFact> = Vec::new();
    let mut externals: Vec<ExternalRead> = Vec::new();

    let decl_cols = |name: &str| -> Result<Vec<ColType>, (Option<RelId>, String)> {
        let decl = v.decl_of(name).ok_or_else(|| (None, format!("cone_vm: undeclared relation {name}")))?;
        Ok(decl.cols().map(|(_, t)| ColType::from_decl(v.text(t))).collect())
    };

    let choose_store_kind = |cols: &[ColType]| -> StoreKind {
        if cols.len() == 1 && cols[0] == ColType::Node {
            StoreKind::NodeBits
        } else if cols.len() >= 2 && cols[0] == ColType::Node {
            StoreKind::NodeIndexed
        } else {
            StoreKind::Table
        }
    };

    // Register external reads first.
    for ext_name in &disc.all_reads {
        let cols = decl_cols(ext_name)?;
        let rid = rels.len();
        let doc_col = crate::code_rule_dsl::typing::file_local::document_column(ext_name);
        let node_col = cols.iter().position(|&c| c == ColType::Node);
        let store_kind = if node_col == Some(0) && doc_col.is_none() {
            choose_store_kind(&cols)
        } else {
            StoreKind::Table
        };
        rels.push(RelMeta {
            name: ext_name.clone(),
            cols: cols.clone(),
            store_kind,
            is_exit: false,
            exit_idx: None,
        });
        rel_id_of.insert(ext_name.clone(), rid);
        // Prove whether a global external (no `doc_col` / `node_col`) is ALWAYS read with a `Sym` column bound to
        // `doc(_, p, _)` in the same rule (e.g. `py_names__reads_at(p, m)`, `py_names__asked_at(p, k)`).
        let path_col: Option<usize> = if doc_col.is_none() && node_col.is_none() {
            let mut cands: Vec<usize> = cols
                .iter()
                .enumerate()
                .filter_map(|(i, &ct)| (ct == ColType::Sym).then_some(i))
                .collect();
            let mut seen_read = false;
            'rules: for &r in &disc.relations {
                let rs = rules_by_head.get(&r).map(Vec::as_slice).unwrap_or(&[]);
                for rule in rs {
                    let mut reads_ext = false;
                    for l in rule.body() {
                        match l.view() {
                            Lit::Atom(a) if v.rel_name(a.rel()) == ext_name => reads_ext = true,
                            Lit::Agg { atom, .. } if v.rel_name(atom.rel()) == ext_name => {
                                cands.clear();
                                break 'rules;
                            }
                            _ => {}
                        }
                    }
                    if !reads_ext {
                        continue;
                    }
                    seen_read = true;
                    let mut path_vars: FxHashSet<Slot> = FxHashSet::default();
                    let mut eqs: Vec<(Slot, Slot)> = Vec::new();
                    for l in rule.body() {
                        match l.view() {
                            Lit::Atom(a) if !a.neg() && v.rel_name(a.rel()) == "doc" => {
                                if let Some(TermRef::Var(s)) = a.args().nth(1) {
                                    path_vars.insert(s);
                                }
                            }
                            Lit::Cmp { l, op: CmpOp::Eq, r } => {
                                if let (Some(a), Some(b)) = (l.var(), r.var()) {
                                    eqs.push((a, b));
                                }
                            }
                            _ => {}
                        }
                    }
                    loop {
                        let mut grew = false;
                        for &(a, b) in &eqs {
                            if (path_vars.contains(&a) && path_vars.insert(b))
                                || (path_vars.contains(&b) && path_vars.insert(a))
                            {
                                grew = true;
                            }
                        }
                        if !grew {
                            break;
                        }
                    }
                    for l in rule.body() {
                        if let Lit::Atom(a) = l.view()
                            && v.rel_name(a.rel()) == ext_name
                        {
                            let args: Vec<TermRef<'_>> = a.args().collect();
                            cands.retain(|&ci| matches!(args.get(ci), Some(TermRef::Var(s)) if path_vars.contains(s)));
                            if cands.is_empty() {
                                break 'rules;
                            }
                        }
                    }
                }
            }
            if seen_read { cands.into_iter().next() } else { None }
        } else {
            None
        };
        externals.push(ExternalRead { rel_id: rid, name: ext_name.clone(), cols, doc_col, node_col, path_col });
    }

    // Register static fact tables referenced by cone rules.
    let mut fact_names: BTreeSet<String> = BTreeSet::new();
    for &r in &disc.relations {
        for rule in rules_by_head.get(&r).into_iter().flatten() {
            for a in rule.reads() {
                let dep = a.rel();
                if disc.relations.contains(&dep) {
                    continue;
                }
                let dn = v.rel_name(dep);
                if is_tape_pred(dn) || dn == "ann_host" || dn == "host_node" || dn == "guest_of" || rel_id_of.contains_key(dn) {
                    continue;
                }
                fact_names.insert(dn.to_owned());
            }
        }
    }
    let mut static_str_sets: FxHashMap<usize, Vec<String>> = FxHashMap::default();
    for fname in fact_names {
        let cols = decl_cols(&fname)?;
        let rid = rels.len();
        rels.push(RelMeta {
            name: fname.clone(),
            cols: cols.clone(),
            store_kind: StoreKind::Table,
            is_exit: false,
            exit_idx: None,
        });
        rel_id_of.insert(fname.clone(), rid);
        let is_str_set = cols.len() == 1 && cols[0] == ColType::Sym;
        let mut set_strs: Vec<String> = Vec::new();
        let mut rows: Vec<Vec<i64>> = Vec::new();
        for f in v.all_facts() {
            if v.text(f.name()) != fname {
                continue;
            }
            for row in f.rows() {
                let mut out = Vec::with_capacity(cols.len());
                for (cell, &ct) in row.zip(&cols) {
                    match (cell, ct) {
                        (Cell::Str(a), ColType::Sym) => {
                            let s = v.text(a);
                            if is_str_set && set_strs.len() <= 64 {
                                set_strs.push(s.to_owned());
                            }
                            out.push(i64::from(intern_const(s)));
                        }
                        (Cell::Int(i), _) => out.push(i),
                        _ => out.push(0),
                    }
                }
                rows.push(out);
            }
        }
        if is_str_set && !set_strs.is_empty() && set_strs.len() <= 64 {
            static_str_sets.insert(rid, set_strs);
        }
        static_facts.push(StaticFact { rel_id: rid, cols, rows });
    }

    // Register all cone relations (internals + exits) in topological SCC order.
    let exit_pos: FxHashMap<RelId, usize> = disc.exits.iter().enumerate().map(|(i, &r)| (r, i)).collect();
    let mut exit_rel_ids = vec![0usize; disc.exits.len()];
    let mut cone_sccs: Vec<Vec<RelId>> = Vec::new();
    for scc in &strata.sccs {
        if scc.iter().all(|r| disc.relations.contains(r)) {
            cone_sccs.push(scc.to_vec());
            for &r in scc {
                let name = v.rel_name(r).to_owned();
                let cols = decl_cols(&name)?;
                let store_kind = choose_store_kind(&cols);
                let ex_idx = exit_pos.get(&r).copied();
                let rid = rels.len();
                if let Some(ei) = ex_idx {
                    exit_rel_ids[ei] = rid;
                }
                rels.push(RelMeta { name: name.clone(), cols, store_kind, is_exit: ex_idx.is_some(), exit_idx: ex_idx });
                rel_id_of.insert(name, rid);
            }
        }
    }

    // Refine non-exit internal relations whose `.decl` columns defaulted to `symbol` (`rr::lower`'s fallback type for
    // `rr_h_ctx_*` / `rr_h_agg_*` helpers) from their defining rules' inferred slot types, so integer/node columns
    // aren't misclassified as `ColType::Sym` (which would cause `Op::Cmp` to do string lookups on integer values).
    for scc in &cone_sccs {
        if scc.len() != 1 {
            continue;
        }
        let r = scc[0];
        let rid = rel_id_of[v.rel_name(r)];
        if rels[rid].is_exit || !rels[rid].cols.contains(&ColType::Sym) {
            continue;
        }
        let Some(rs) = rules_by_head.get(&r) else { continue };
        if rs.is_empty() {
            continue;
        }
        let w = rels[rid].cols.len();
        let mut refined: Vec<Option<ColType>> = vec![None; w];
        let mut conflict = vec![false; w];
        for &rule in rs {
            let st = infer_slot_types(v, rule, &rels, &rel_id_of);
            for (ci, arg) in rule.head().args().enumerate() {
                if ci >= w || rels[rid].cols[ci] != ColType::Sym || conflict[ci] {
                    continue;
                }
                let ct = match arg {
                    TermRef::Var(s) => st.get(&s).copied(),
                    TermRef::Int(_) => Some(ColType::Int),
                    TermRef::Str(_) => Some(ColType::Sym),
                    TermRef::Call(f, args) => Some(func_ret_type(v.text(f), args.count())),
                    _ => None,
                };
                match (refined[ci], ct) {
                    (None, Some(c)) if c != ColType::Sym => refined[ci] = Some(c),
                    (Some(prev), Some(c)) if prev == c => {}
                    _ => conflict[ci] = true,
                }
            }
        }
        let mut changed = false;
        for ci in 0..w {
            if !conflict[ci]
                && let Some(ct) = refined[ci]
            {
                rels[rid].cols[ci] = ct;
                changed = true;
            }
        }
        if changed {
            rels[rid].store_kind = choose_store_kind(&rels[rid].cols);
        }
    }

    // Extend `static_str_sets` across 1-col `Sym` kind-set externals already closed by lowering (`v.kindsets()`,
    // e.g. `lscope` split into constants) AND derived 1-col `Sym` cone relations defined purely by ground facts
    // and copy rules (`scope`, `lfscope`, `fdef`), so `kind(n, k), lscope(k)` fuses into `ScanInKs` / `CheckInKs`
    // instead of scanning all AST nodes in `ScanKindVar` or `ScanNearest`.
    {
        let lowered_kindsets = v.kindsets();
        for ext in &externals {
            if ext.cols.as_slice() == [ColType::Sym]
                && !static_str_sets.contains_key(&ext.rel_id)
                && !ext.name.contains("__")
                && let Some(ks) = lowered_kindsets.get(&ext.name)
                && !ks.is_empty()
                && ks.len() <= 64
                && v.rules().all(|r| v.rel_name(r.head().rel()) != ext.name)
            {
                static_str_sets.insert(ext.rel_id, ks.clone());
            }
        }
        let mut ground_str_facts: FxHashMap<String, (Vec<String>, bool)> = FxHashMap::default();
        for f in v.all_facts() {
            let fname = v.text(f.name());
            if !rel_id_of.contains_key(fname) {
                continue;
            }
            let entry = ground_str_facts.entry(fname.to_owned()).or_insert_with(|| (Vec::new(), true));
            for row in f.rows() {
                let cells: Vec<Cell> = row.collect();
                if cells.len() == 1
                    && let Cell::Str(a) = cells[0]
                {
                    entry.0.push(v.text(a).to_owned());
                } else {
                    entry.1 = false;
                }
            }
        }
        for scc in &cone_sccs {
            if scc.len() != 1 {
                continue;
            }
            let r = scc[0];
            let name = v.rel_name(r);
            let rid = rel_id_of[name];
            if static_str_sets.contains_key(&rid) || rels[rid].cols.as_slice() != [ColType::Sym] {
                continue;
            }
            let mut strs: Vec<String> = Vec::new();
            let mut ok = true;
            if let Some((fvals, fok)) = ground_str_facts.get(name) {
                if !*fok {
                    ok = false;
                } else {
                    strs.extend(fvals.iter().cloned());
                }
            }
            if ok {
                for rule in rules_by_head.get(&r).into_iter().flatten() {
                    let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
                    let body: Vec<Lit<'_>> = rule.body().map(|l| l.view()).collect();
                    if hargs.len() != 1 {
                        ok = false;
                        break;
                    }
                    if body.is_empty() {
                        if let TermRef::Str(sa) = hargs[0] {
                            strs.push(v.text(sa).to_owned());
                        } else {
                            ok = false;
                            break;
                        }
                    } else if body.len() == 1
                        && let Lit::Atom(a) = &body[0]
                        && !a.neg()
                        && let TermRef::Var(hx) = hargs[0]
                        && {
                            let mut it = a.args();
                            it.next().and_then(TermRef::var) == Some(hx) && it.next().is_none()
                        }
                        && let Some(&src_rid) = rel_id_of.get(v.rel_name(a.rel()))
                        && let Some(src_strs) = static_str_sets.get(&src_rid)
                    {
                        strs.extend(src_strs.iter().cloned());
                    } else {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                strs.sort();
                strs.dedup();
                if !strs.is_empty() && strs.len() <= 64 {
                    static_str_sets.insert(rid, strs);
                }
            }
        }
    }

    // Re-order `cone_sccs` cleanly by Kahn's topological sort prioritizing strata that do NOT scan bare
    // `kind(_, "identifier")` before strata that do (e.g., ensures `tp_owner` runs before `tp_decl` and `tp_decl_id`,
    // allowing runtime upstream-relation skipping to bypass 3.8M rows of `tp_decl`/`tp_decl_id`!).
    let cone_sccs: Vec<Vec<RelId>> = {
        let n_sccs = cone_sccs.len();
        let mut scc_of_rel: FxHashMap<RelId, usize> = FxHashMap::default();
        for (si, scc) in cone_sccs.iter().enumerate() {
            for &r in scc {
                scc_of_rel.insert(r, si);
            }
        }
        let mut deps: Vec<Vec<usize>> = vec![Vec::new(); n_sccs];
        let mut indeg: Vec<usize> = vec![0; n_sccs];
        let mut heavy_ident: Vec<bool> = vec![false; n_sccs];
        for (si, scc) in cone_sccs.iter().enumerate() {
            let mut seen_d: FxHashSet<usize> = FxHashSet::default();
            for &r in scc {
                for rule in rules_by_head.get(&r).into_iter().flatten() {
                    for l in rule.body() {
                        if let Lit::Atom(a) = l.view()
                            && !a.neg()
                            && v.rel_name(a.rel()) == "kind"
                            && let Some(TermRef::Str(ka)) = a.args().nth(1)
                            && v.text(ka) == "identifier"
                        {
                            heavy_ident[si] = true;
                        }
                    }
                    for a in rule.reads() {
                        if let Some(&dsi) = scc_of_rel.get(&a.rel()) && dsi != si && seen_d.insert(dsi) {
                            deps[dsi].push(si);
                            indeg[si] += 1;
                        }
                    }
                }
            }
        }
        let mut ready: std::collections::BinaryHeap<std::cmp::Reverse<(u8, usize)>> = std::collections::BinaryHeap::new();
        for si in 0..n_sccs {
            if indeg[si] == 0 {
                ready.push(std::cmp::Reverse((u8::from(heavy_ident[si]), si)));
            }
        }
        let mut ordered = Vec::with_capacity(n_sccs);
        while let Some(std::cmp::Reverse((_, u))) = ready.pop() {
            ordered.push(cone_sccs[u].clone());
            for &nxt in &deps[u] {
                indeg[nxt] -= 1;
                if indeg[nxt] == 0 {
                    ready.push(std::cmp::Reverse((u8::from(heavy_ident[nxt]), nxt)));
                }
            }
        }
        if ordered.len() == n_sccs { ordered } else { cone_sccs }
    };

    // Identify virtual `node_start` / `node_end` internal aliases (`R(n, s) :- node(_, n, _, s, _)`,
    // `R(n, e) :- node(_, n, _, _, e)`) and 2-node span-comparison helpers (`hook_before`, `src_before`, `rcx_before`,
    // `bw_after`: `R(a, b) :- node(d, a, _, s1, e1), node(d, b, _, s2, e2), cmp(v1, v2)`).
    // Inlining these avoids materializing millions (or O(N^2) = hundreds of millions!) of rows per document.
    let mut forbidden_node_start: FxHashSet<usize> = FxHashSet::default();
    let mut forbidden_span_cmp: FxHashSet<usize> = FxHashSet::default();
    let mut forbidden_is_or_within: FxHashSet<usize> = FxHashSet::default();
    for &r in &disc.relations {
        for rule in rules_by_head.get(&r).into_iter().flatten() {
            for lv in rule.body().map(|l| l.view()) {
                match lv {
                    Lit::Atom(a) if a.neg() => {
                        if let Some(&rid) = rel_id_of.get(v.rel_name(a.rel())) {
                            forbidden_node_start.insert(rid);
                            if a.args().count() != 2 || !a.args().all(|t| matches!(t, TermRef::Var(_))) {
                                forbidden_span_cmp.insert(rid);
                                forbidden_is_or_within.insert(rid);
                            }
                        }
                    }
                    Lit::Atom(a) => {
                        if let Some(&rid) = rel_id_of.get(v.rel_name(a.rel()))
                            && (a.args().count() != 2 || !a.args().all(|t| matches!(t, TermRef::Var(_))))
                        {
                            forbidden_span_cmp.insert(rid);
                            forbidden_is_or_within.insert(rid);
                        }
                    }
                    Lit::Agg { atom, .. } => {
                        if let Some(&rid) = rel_id_of.get(v.rel_name(atom.rel())) {
                            forbidden_node_start.insert(rid);
                            forbidden_span_cmp.insert(rid);
                            forbidden_is_or_within.insert(rid);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let mut virtual_rels = VirtualTapeRels::default();
    let mut vs_changed = true;
    while vs_changed {
        vs_changed = false;
        for scc in &cone_sccs {
            if scc.len() != 1 {
                continue;
            }
            let r = scc[0];
            let rid = rel_id_of[v.rel_name(r)];
            if rels[rid].is_exit || virtual_rels.contains(rid) {
                continue;
            }
            let Some(rs) = rules_by_head.get(&r) else { continue };
            if !forbidden_is_or_within.contains(&rid)
                && let Some((max_doc_lt, require_host, scope_not_name)) = match_is_or_within_rules(v, rs)
            {
                let scope_not_rel = match scope_not_name {
                    None => Some(None),
                    Some(sn) => rel_id_of.get(sn).copied().filter(|&srid| rels[srid].cols.len() == 1).map(Some),
                };
                if let Some(scope_not_rel) = scope_not_rel {
                    virtual_rels.is_or_within.insert(rid, IsOrWithinSpec { max_doc_lt, require_host, scope_not_rel });
                    vs_changed = true;
                    continue;
                }
            }
            if rs.len() != 1 {
                continue;
            }
            let rule = rs[0];
            let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
            if hargs.len() != 2 {
                continue;
            }
            let (Some(hn), Some(hs)) = (hargs[0].var(), hargs[1].var()) else { continue };
            if hn == hs {
                continue;
            }
            // Check 2-node span-comparison helper (`hook_before`, `src_before`, `rcx_before`, `bw_after`).
            if !forbidden_span_cmp.contains(&rid)
                && let Some((a_end, op, b_end, max_doc_lt, require_host, scope_not_name)) = match_node_span_cmp_rule(v, rule)
            {
                let scope_not_rel = match scope_not_name {
                    None => Some(None),
                    Some(sn) => rel_id_of.get(sn).copied().filter(|&srid| rels[srid].cols.len() == 1).map(Some),
                };
                if let Some(scope_not_rel) = scope_not_rel {
                    virtual_rels.node_span_cmp.insert(
                        rid,
                        NodeSpanCmpSpec { a_end, op, b_end, max_doc_lt, require_host, scope_not_rel },
                    );
                    vs_changed = true;
                    continue;
                }
            }
            let (max_doc_lt, require_host, scope_not_name, body) = strip_doc_guards(v, rule, &[hn, hs]);
            if body.len() != 1 {
                continue;
            }
            let scope_not_rel = match scope_not_name {
                None => None,
                Some(sn) => match rel_id_of.get(sn).copied().filter(|&srid| rels[srid].cols.len() == 1) {
                    Some(srid) => Some(srid),
                    None => continue,
                },
            };
            let Lit::Atom(a) = body[0] else { continue };
            if a.neg() {
                continue;
            }
            let aname = v.rel_name(a.rel());
            let aargs: Vec<TermRef<'_>> = a.args().collect();
            // Transitive 1-literal alias of a virtual `node_span_cmp` relation (`R2(a, b) :- R(a, b)`).
            if !forbidden_span_cmp.contains(&rid)
                && aargs.len() == 2
                && aargs[0].var() == Some(hn)
                && aargs[1].var() == Some(hs)
                && let Some(&ag) = rel_id_of.get(aname).and_then(|id| virtual_rels.node_span_cmp.get(id))
                && (scope_not_rel.is_none() || ag.scope_not_rel.is_none() || scope_not_rel == ag.scope_not_rel)
            {
                virtual_rels.node_span_cmp.insert(
                    rid,
                    NodeSpanCmpSpec {
                        max_doc_lt: max_doc_lt.min(ag.max_doc_lt),
                        require_host: require_host || ag.require_host,
                        scope_not_rel: scope_not_rel.or(ag.scope_not_rel),
                        ..ag
                    },
                );
                vs_changed = true;
                continue;
            }
            if forbidden_node_start.contains(&rid) {
                continue;
            }
            // Lowered wildcards in `node(_, n, _, s, _)` / `node(_, n, _, _, e)` may be `TermRef::Wild` or fresh distinct unused `Var`s.
            let unused_distinct = |t0: TermRef<'_>, t2: TermRef<'_>, t_other: TermRef<'_>| -> bool {
                let mut seen = [None, None, None];
                for (idx, t) in [t0, t2, t_other].into_iter().enumerate() {
                    match t {
                        TermRef::Wild => {}
                        TermRef::Var(s) if s != hn && s != hs && !seen[..idx].contains(&Some(s)) => {
                            seen[idx] = Some(s);
                        }
                        _ => return false,
                    }
                }
                true
            };
            let direct_end = if aname == "node" && aargs.len() == 5 && aargs[1].var() == Some(hn) {
                if aargs[3].var() == Some(hs) && unused_distinct(aargs[0], aargs[2], aargs[4]) {
                    Some(false)
                } else if aargs[4].var() == Some(hs) && unused_distinct(aargs[0], aargs[2], aargs[3]) {
                    Some(true)
                } else {
                    None
                }
            } else {
                None
            };
            let alias_guard = if aargs.len() == 2 && aargs[0].var() == Some(hn) && aargs[1].var() == Some(hs) {
                rel_id_of.get(aname).and_then(|id| virtual_rels.node_start.get(id)).copied()
            } else {
                None
            };
            if let Some(is_end) = direct_end {
                virtual_rels.node_start.insert(rid, NodeStartGuard { is_end, max_doc_lt, require_host, scope_not_rel });
                vs_changed = true;
            } else if let Some(ag) = alias_guard
                && (scope_not_rel.is_none() || ag.scope_not_rel.is_none() || scope_not_rel == ag.scope_not_rel)
            {
                virtual_rels.node_start.insert(
                    rid,
                    NodeStartGuard {
                        is_end: ag.is_end,
                        max_doc_lt: max_doc_lt.min(ag.max_doc_lt),
                        require_host: require_host || ag.require_host,
                        scope_not_rel: scope_not_rel.or(ag.scope_not_rel),
                    },
                );
                vs_changed = true;
            }
        }
    }

    // Prune any virtual `node_span_cmp` / `is_or_within` relation whose positive caller does not bind its required
    // arguments via non-virtual binders (ignoring `@doc(x)` and other virtual `node_span_cmp` / `is_or_within` atoms).
    let mut prune_changed = true;
    while prune_changed {
        prune_changed = false;
        for &r in &disc.relations {
            if virtual_rels.contains(rel_id_of[v.rel_name(r)]) {
                continue;
            }
            for rule in rules_by_head.get(&r).into_iter().flatten() {
                let body_lits: Vec<Lit<'_>> = rule.body().map(|l| l.view()).collect();
                for (li, lv) in body_lits.iter().enumerate() {
                    let Lit::Atom(a) = lv else { continue };
                    if a.neg() {
                        continue;
                    }
                    let Some(&rid) = rel_id_of.get(v.rel_name(a.rel())) else { continue };
                    let is_sc = virtual_rels.node_span_cmp.contains_key(&rid);
                    let is_iw = virtual_rels.is_or_within.contains_key(&rid);
                    if !is_sc && !is_iw {
                        continue;
                    }
                    let mut other_vars: FxHashSet<Slot> = FxHashSet::default();
                    for (oj, olv) in body_lits.iter().enumerate() {
                        if oj == li {
                            continue;
                        }
                        match olv {
                            Lit::Atom(oa) if !oa.neg() => {
                                let orid = rel_id_of.get(v.rel_name(oa.rel())).copied();
                                if orid.is_some_and(|id| {
                                    virtual_rels.node_span_cmp.contains_key(&id)
                                        || virtual_rels.is_or_within.contains_key(&id)
                                }) {
                                    continue;
                                }
                                for t in oa.args() {
                                    collect_term_vars(t, &mut other_vars);
                                }
                            }
                            Lit::Nearest { n, a, .. } => {
                                other_vars.insert(*n);
                                other_vars.insert(*a);
                            }
                            Lit::Cmp { l, op: CmpOp::Eq, r } => {
                                collect_eval_vars(v, *l, &mut other_vars);
                                collect_eval_vars(v, *r, &mut other_vars);
                            }
                            Lit::Agg { var, .. } => {
                                other_vars.insert(*var);
                            }
                            _ => {}
                        }
                    }
                    let mut needed = FxHashSet::default();
                    for t in a.args() {
                        collect_term_vars(t, &mut needed);
                    }
                    if is_sc && !needed.iter().all(|s| other_vars.contains(s)) {
                        virtual_rels.node_span_cmp.remove(&rid);
                        prune_changed = true;
                    }
                    if is_iw && !needed.iter().any(|s| other_vars.contains(s)) {
                        virtual_rels.is_or_within.remove(&rid);
                        prune_changed = true;
                    }
                }
            }
        }
    }

    let mut is_global_ext = vec![false; rels.len()];
    for ext in &externals {
        if ext.doc_col.is_none() && ext.node_col.is_none() {
            is_global_ext[ext.rel_id] = true;
        }
    }

    // Static topological cardinality estimates (`1..=100`) per relation so `lit_cost` prefers starting joins from
    // sparse relations (e.g., `first_for` ~15, `tp_owner` ~15) instead of identifier-sized relations (`nameref` ~80)!
    let mut rel_est_card: Vec<u32> = vec![35; rels.len()];
    for ext in &externals {
        rel_est_card[ext.rel_id] = if matches!(
            ext.name.as_str(),
            "doc" | "pkg" | "unpackaged" | "tape_error" | "guest_of" | "references_given" | "references_include" | "references_exclude" | "references_sibling" | "references_field"
        ) {
            1
        } else {
            25
        };
    }
    for sf in &static_facts {
        rel_est_card[sf.rel_id] = (sf.rows.len() as u32).clamp(1, 30);
    }

    // 2. Compile each SCC into a `StratumPlan` (NonRecursive, Recursive, or Stage B KeyedWalk!).
    let mut strata_plans: Vec<StratumPlan> = Vec::with_capacity(cone_sccs.len());
    for scc in &cone_sccs {
        let scc_ids: Vec<usize> = scc.iter().map(|r| rel_id_of[v.rel_name(*r)]).collect();
        if scc_ids.len() == 1 && virtual_rels.contains(scc_ids[0]) {
            rel_est_card[scc_ids[0]] = 95;
            continue;
        }
        let scc_set: FxHashSet<usize> = scc_ids.iter().copied().collect();
        let mut is_rec = scc.len() > 1;
        let mut scc_rules: Vec<RuleRef<'_>> = Vec::new();
        for &r in scc {
            for rule in rules_by_head.get(&r).into_iter().flatten() {
                if !is_rec && rule.reads().any(|a| !a.neg() && scc.contains(&a.rel())) {
                    is_rec = true;
                }
                scc_rules.push(*rule);
            }
        }

        // Update static cardinality estimates for SCC heads from their non-recursive body literals.
        for &r in scc {
            let hrid = rel_id_of[v.rel_name(r)];
            let mut max_c = 1u32;
            for rule in rules_by_head.get(&r).into_iter().flatten() {
                let mut rmin = 95u32;
                let mut has_within = false;
                for l in rule.body() {
                    match l.view() {
                        Lit::Atom(a) if !a.neg() => {
                            let an = v.rel_name(a.rel());
                            if an == "within" {
                                has_within = true;
                            }
                            let c = match an {
                                "kind" => match a.args().nth(1) {
                                    Some(TermRef::Str(ka)) if v.text(ka) == "identifier" => 80,
                                    Some(TermRef::Str(_)) => 15,
                                    _ => 95,
                                },
                                "node" => 95,
                                "field" | "child" | "tape" => 55,
                                "docof" | "within" | "precedes" | "text" | "node_order" | "split_dot" => 95,
                                _ if is_transduced_ks_pred(an) => 95,
                                _ => rel_id_of.get(an).map_or(35, |&id| {
                                    if scc_set.contains(&id) { 95 } else if static_str_sets.contains_key(&id) { 18 } else { rel_est_card[id] }
                                }),
                            };
                            rmin = rmin.min(c);
                        }
                        _ => {}
                    }
                }
                if has_within {
                    rmin = (rmin * 2).min(95);
                }
                max_c = max_c.max(rmin);
            }
            rel_est_card[hrid] = max_c.clamp(1, 95);
        }

        if !is_rec {
            let active_rules: Vec<RuleRef<'_>> = scc_rules;
            // Identity-alias elimination: if a non-exit single-head SCC has exactly one active rule
            // `A(v0, ..., vk) :- B(v0, ..., vk)` with identical column schema and no extra filters, alias
            // `A` directly to `B` and skip materializing millions of copied rows (e.g., `wstart` <- `wstart_tape`)!
            if scc_ids.len() == 1 && !rels[scc_ids[0]].is_exit && active_rules.len() == 1 {
                let rid = scc_ids[0];
                let rule = active_rules[0];
                let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
                let mut hvars: Vec<Slot> = Vec::with_capacity(hargs.len());
                let mut distinct_vars = true;
                for t in &hargs {
                    match t.var() {
                        Some(s) if !hvars.contains(&s) => hvars.push(s),
                        _ => {
                            distinct_vars = false;
                            break;
                        }
                    }
                }
                if distinct_vars {
                    let body_lits: Vec<Lit<'_>> = rule.body().map(|l| l.view()).collect();
                    if body_lits.len() == 1
                        && let Lit::Atom(a) = body_lits[0]
                        && !a.neg()
                        && let Some(&target_rid) = rel_id_of.get(v.rel_name(a.rel()))
                        && target_rid != rid
                        && !virtual_rels.contains(target_rid)
                        && rels[target_rid].cols == rels[rid].cols
                        && a.args().count() == hvars.len()
                        && a.args().zip(&hvars).all(|(arg, &hv)| arg.var() == Some(hv))
                    {
                        rel_id_of.insert(v.rel_name(scc[0]).to_owned(), target_rid);
                        continue;
                    }
                }
            }
            let mut compiled = Vec::with_capacity(active_rules.len());
            for rule in active_rules {
                compiled.push(
                    compile_rule(v, rule, &rels, &rel_id_of, &rel_est_card, &static_str_sets, &virtual_rels, &is_global_ext, &kind_sets_map, &mut tape_schema, &mut intern_const, None)
                        .map_err(|e| (Some(rule.head().rel()), e))?,
                );
            }
            strata_plans.push(StratumPlan::NonRecursive { heads: scc_ids, rules: compiled });
            continue;
        }

        let mut seed_raw = Vec::new();
        let mut rec_raw = Vec::new();
        for rule in scc_rules {
            if rule.reads().any(|a| !a.neg() && scc.contains(&a.rel())) {
                rec_raw.push(rule);
            } else {
                seed_raw.push(rule);
            }
        }

        // Stage B Specializer #1: Fused keyed functional-parent walk SCC (e.g. `walk` LEGB chain!).
        if let Some(kw) = try_compile_keyed_walk(
            v,
            &scc_ids,
            &seed_raw,
            &rec_raw,
            &rels,
            &rel_id_of,
            &rel_est_card,
            &static_str_sets,
            &virtual_rels,
            &is_global_ext,
            &kind_sets_map,
            &mut tape_schema,
            &mut intern_const,
        )
        .map_err(|e| (scc.first().copied(), e))?
        {
            strata_plans.push(StratumPlan::KeyedWalk(kw));
            continue;
        }

        let mut seed_rules = Vec::with_capacity(seed_raw.len());
        for rule in seed_raw {
            seed_rules.push(
                compile_rule(v, rule, &rels, &rel_id_of, &rel_est_card, &static_str_sets, &virtual_rels, &is_global_ext, &kind_sets_map, &mut tape_schema, &mut intern_const, None)
                    .map_err(|e| (Some(rule.head().rel()), e))?,
            );
        }
        let mut rec_rules = Vec::with_capacity(rec_raw.len());
        for rule in rec_raw {
            rec_rules.push(
                compile_rule(v, rule, &rels, &rel_id_of, &rel_est_card, &static_str_sets, &virtual_rels, &is_global_ext, &kind_sets_map, &mut tape_schema, &mut intern_const, Some(&scc_set))
                    .map_err(|e| (Some(rule.head().rel()), e))?,
            );
        }
        strata_plans.push(StratumPlan::Recursive { heads: scc_ids, seed_rules, rec_rules });
    }

    let hex: String = disc.digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    let name: &'static str = Box::leak(format!("auto.{hex}").into_boxed_str());
    let exits_static: &'static [(&'static str, &'static [&'static str])] = Box::leak(
        exit_rel_ids
            .iter()
            .map(|&rid| {
                let r = &rels[rid];
                let ename: &'static str = Box::leak(r.name.clone().into_boxed_str());
                let cols: &'static [&'static str] = Box::leak(r.cols.iter().map(|c| c.as_exit_type()).collect::<Vec<_>>().into_boxed_slice());
                (ename, cols)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let reads_static: &'static [&'static str] = Box::leak(
        disc.all_reads
            .iter()
            .map(|s| -> &'static str { Box::leak(s.clone().into_boxed_str()) })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );

    // Build `const_sym_kind_id`: if any rule scans `kind(n, var)`, ensure every 1-col Sym static fact string AND
    // every `BindSymSet` constant is registered in `tape_schema.kinds` so `ScanKindVar` hits flat CSR `by_kind`!
    if tape_schema.reads_kind_var {
        for sf in &static_facts {
            if sf.cols.len() == 1 && sf.cols[0] == ColType::Sym {
                for row in &sf.rows {
                    let s = &const_strs[row[0] as usize];
                    tape_schema.intern_kind(s);
                }
            }
        }
        for strs in static_str_sets.values().chain(kind_sets_map.values()) {
            for s in strs {
                tape_schema.intern_kind(s);
            }
        }
        for sp in &strata_plans {
            let mut register_ops = |ops: &[Op]| {
                for op in ops {
                    if let Op::BindSymSet { syms, .. } = op {
                        for &sid in syms {
                            let s = &const_strs[sid as usize];
                            tape_schema.intern_kind(s);
                        }
                    }
                }
            };
            match sp {
                StratumPlan::NonRecursive { rules, .. } => {
                    for r in rules { register_ops(&r.ops); }
                }
                StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                    for r in seed_rules { register_ops(&r.ops); }
                    for r in rec_rules {
                        register_ops(&r.ops);
                        for (_, dops) in &r.delta_variants { register_ops(dops); }
                    }
                }
                StratumPlan::KeyedWalk(kw) => {
                    for r in &kw.seed_rules { register_ops(&r.ops); }
                    for r in &kw.post_rules { register_ops(&r.ops); }
                }
            }
        }
    }
    // Attach sound required-substring pre-filters for hoisted dynamic `@concat(...)` -> `@rx(subj, pat_reg)` tests
    // (e.g., `dj_bare_super`'s `$p = @concat("...", $x, "..."), @rx($t, $p) = 1`).
    attach_concat_rx_prefilters(&mut strata_plans, &const_strs);

    let const_sym_kind_id: Vec<u16> = const_strs
        .iter()
        .map(|s| tape_schema.kind_index.get(s).copied().unwrap_or(super::tape::NO_ID))
        .collect();

    // Consumer-kind & upstream-relation demand analysis: compute for each stratum both kind guards and runtime
    // earlier-relation guards (e.g., `tp_decl` and `tp_decl_id` require `tp_owner`, skipping 3.85M rows on 99.9% of files!).
    let (stratum_req_kinds, stratum_kind_is_demand) = compute_stratum_req_kinds(&rels, &strata_plans);
    let stratum_req_rels = compute_stratum_req_rels(&rels, &strata_plans);

    // Sparse top-down subtree eligibility & child-CSR demand analysis.
    fn expr_uses_node_order(e: &Expr) -> bool {
        match e {
            Expr::NodeOrder(_) => true,
            Expr::TextLen(x)
            | Expr::NodeText(x)
            | Expr::NodeName(x)
            | Expr::NodeStr(x)
            | Expr::NodeValue(x)
            | Expr::InSymSet(x, _) => expr_uses_node_order(x),
            Expr::DotCat(a, b) | Expr::NodeOpAt(a, b) => expr_uses_node_order(a) || expr_uses_node_order(b),
            Expr::Concat(xs) => xs.iter().any(expr_uses_node_order),
            Expr::StrTest { subject, pattern, prefilter, .. } => {
                expr_uses_node_order(subject)
                    || expr_uses_node_order(pattern)
                    || prefilter.iter().any(expr_uses_node_order)
            }
            Expr::StrTestConst { subject, .. } => expr_uses_node_order(subject),
            Expr::Call { args, .. } => args.iter().any(|(a, _)| expr_uses_node_order(a)),
            Expr::Reg(_) | Expr::ConstInt(_) | Expr::ConstSym(_) | Expr::DocOf => false,
        }
    }
    let mut needs_children = false;
    let mut sparse_ok = !tape_schema.reads_kind_var
        && !tape_schema.reads_field_var
        && tape_schema.kind_sets.is_empty()
        && externals.iter().all(|e| e.node_col.is_none());
    let mut sparse_kinds: Vec<u16> = Vec::new();
    let mut scan_rule_ops = |r: &RulePlan, ops: &[Op]| {
        if r.head_args.iter().any(expr_uses_node_order) {
            sparse_ok = false;
        }
        for op in ops {
            match op {
                Op::ScanKind { kind_id, .. } => sparse_kinds.push(*kind_id),
                Op::FieldFromParent { .. }
                | Op::ChildFromParent { .. }
                | Op::AggChildCount { .. } => {
                    needs_children = true;
                }
                Op::AntiField { parent_reg, child_reg, .. }
                | Op::AntiChild { parent_reg, child_reg, .. } => {
                    needs_children = true;
                    if parent_reg.is_none() || child_reg.is_some() {
                        sparse_ok = false;
                    }
                }
                Op::EvalBind { expr, .. } => {
                    if expr_uses_node_order(expr) {
                        sparse_ok = false;
                    }
                }
                Op::Cmp { l, r, .. } => {
                    if expr_uses_node_order(l) || expr_uses_node_order(r) {
                        sparse_ok = false;
                    }
                }
                Op::WithinDescendants { .. }
                | Op::IsOrWithinDescendants { .. }
                | Op::TapeFromParent { .. }
                | Op::NearChildFromAnc { .. } => {
                    needs_children = true;
                    sparse_ok = false;
                }
                Op::ScanKindVar { .. }
                | Op::ScanField { .. }
                | Op::ScanChild { .. }
                | Op::ScanTape { .. }
                | Op::TapeFromNode { .. }
                | Op::ScanText { .. }
                | Op::NearestFromAnc { .. }
                | Op::ScanNearest { .. }
                | Op::ScanInsideKs { .. }
                | Op::ScanHasKs { .. }
                | Op::InsideKsFromAnc { .. }
                | Op::ScanAllNodes { .. }
                | Op::NodeOrder { .. }
                | Op::ScanNodeStart { .. }
                | Op::FieldFromChild { .. }
                | Op::ChildFromChild { .. }
                | Op::Nearest { .. }
                | Op::NearChild { .. }
                | Op::InsideKs { .. }
                | Op::HasKs { .. }
                | Op::CheckWithin { .. }
                | Op::WithinAncestors { .. }
                | Op::CheckIsOrWithin { .. }
                | Op::IsOrWithinAncestors { .. }
                | Op::CheckPrecedes { .. } => {
                    sparse_ok = false;
                }
                _ => {}
            }
        }
    };
    for sp in &strata_plans {
        match sp {
            StratumPlan::NonRecursive { rules, .. } => {
                for r in rules {
                    scan_rule_ops(r, &r.ops);
                }
            }
            StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                for r in seed_rules {
                    scan_rule_ops(r, &r.ops);
                }
                for r in rec_rules {
                    scan_rule_ops(r, &r.ops);
                    for (_, dops) in &r.delta_variants {
                        scan_rule_ops(r, dops);
                    }
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                for r in &kw.seed_rules {
                    scan_rule_ops(r, &r.ops);
                }
                for r in &kw.post_rules {
                    scan_rule_ops(r, &r.ops);
                }
            }
        }
    }
    tape_schema.skip_children = !needs_children;
    if sparse_ok && !sparse_kinds.is_empty() {
        sparse_kinds.sort_unstable();
        sparse_kinds.dedup();
        tape_schema.sparse_root_kinds = sparse_kinds;
    }

    let stratum_dead_rels = compute_stratum_dead_rels(rels.len(), &exit_rel_ids, &strata_plans, &stratum_req_rels);

    let is_guest_program = v.inputs().any(|i| matches!(v.text(i), "ann_start" | "pt_hstart"));
    let doc_cache_eligible = !is_guest_program && rels.len() >= 12;
    let rel_fp = if doc_cache_eligible {
        compute_rel_fps(
            v,
            is_guest_program,
            &rels,
            &rel_id_of,
            &static_facts,
            &const_strs,
            &externals,
            &kind_sets_map,
            &cone_sccs,
            &rules_by_head,
        )
    } else {
        vec![0u128; rels.len()]
    };
    let mut fp_to_rel: FxHashMap<u128, usize> = FxHashMap::default();
    if doc_cache_eligible {
        for (rid, &fp) in rel_fp.iter().enumerate() {
            if fp != 0 {
                fp_to_rel.entry(fp).or_insert(rid);
            }
        }
    }
    let pure_doc_pkg = doc_cache_eligible && !fp_to_rel.is_empty();
    let mut rel_producer: Vec<Option<usize>> = vec![None; rels.len()];
    let mut stratum_reads: Vec<Vec<usize>> = Vec::with_capacity(strata_plans.len());
    let mut stratum_uses_tape: Vec<bool> = Vec::with_capacity(strata_plans.len());
    for (si, sp) in strata_plans.iter().enumerate() {
        let mut reads_set: FxHashSet<usize> = FxHashSet::default();
        for &r in &stratum_req_rels[si] {
            reads_set.insert(r);
        }
        let mut uses_tape = false;
        let scan_ops = |ops: &[Op], reads_set: &mut FxHashSet<usize>, uses_tape: &mut bool| {
            for op in ops {
                if op_uses_tape(op) {
                    *uses_tape = true;
                }
                match op {
                    Op::ScanRel { rel_id, .. }
                    | Op::ProbeRel { rel_id, .. }
                    | Op::AntiRel { rel_id, .. }
                    | Op::AggRel { rel_id, .. }
                    | Op::AggStrJoin { rel_id, .. } => {
                        reads_set.insert(*rel_id);
                    }
                    _ => {}
                }
            }
        };
        let scan_rule = |rule: &RulePlan, reads_set: &mut FxHashSet<usize>, uses_tape: &mut bool| {
            for e in &rule.head_args {
                if expr_uses_tape(e) {
                    *uses_tape = true;
                }
            }
            scan_ops(&rule.ops, reads_set, uses_tape);
            for (_, dops) in &rule.delta_variants {
                scan_ops(dops, reads_set, uses_tape);
            }
        };
        match sp {
            StratumPlan::NonRecursive { heads, rules } => {
                for &h in heads {
                    rel_producer[h] = Some(si);
                }
                for r in rules {
                    scan_rule(r, &mut reads_set, &mut uses_tape);
                }
                for &h in heads {
                    reads_set.remove(&h);
                }
            }
            StratumPlan::Recursive { heads, seed_rules, rec_rules } => {
                for &h in heads {
                    rel_producer[h] = Some(si);
                }
                for r in seed_rules {
                    scan_rule(r, &mut reads_set, &mut uses_tape);
                }
                for r in rec_rules {
                    scan_rule(r, &mut reads_set, &mut uses_tape);
                }
                for &h in heads {
                    reads_set.remove(&h);
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                rel_producer[kw.walk_rel] = Some(si);
                reads_set.insert(kw.step_rel);
                for g in &kw.step_guards {
                    for &(r, _) in &g.pos_guards {
                        reads_set.insert(r);
                    }
                    for &(r, _) in &g.neg_guards {
                        reads_set.insert(r);
                    }
                }
                for r in &kw.seed_rules {
                    scan_rule(r, &mut reads_set, &mut uses_tape);
                }
                for r in &kw.post_rules {
                    scan_rule(r, &mut reads_set, &mut uses_tape);
                }
                reads_set.remove(&kw.walk_rel);
            }
        }
        let mut rv: Vec<usize> = reads_set.into_iter().collect();
        rv.sort_unstable();
        stratum_reads.push(rv);
        stratum_uses_tape.push(uses_tape);
    }

    let publish_rel_ids: Vec<usize> = if pure_doc_pkg {
        // Only the outer program (`!phases::in_phase()`) registers its wanted relation fingerprints so upstream
        // phases (`py_names`) cache ONLY the shared relations the outer program actually consumes (not `py_names`'s
        // own private exits!).
        if !super::super::phases::in_phase() {
            let mut wanted: Vec<u128> = Vec::new();
            for &erid in &exit_rel_ids {
                if rel_fp[erid] != 0 {
                    wanted.push(rel_fp[erid]);
                }
                // If a program-specific probe exit (e.g. `rr_probe_*`) reads shared `python.scopes` relations,
                // register its direct upstream dependencies too so upstream phases publish them for reuse.
                if rels[erid].name.starts_with("rr_")
                    && let Some(si) = rel_producer[erid]
                {
                    for &dep in &stratum_reads[si] {
                        if rel_producer[dep].is_some() && rel_fp[dep] != 0 {
                            wanted.push(rel_fp[dep]);
                        }
                    }
                }
            }
            crate::code_rule_dsl::facts::layer_source::RunDocCache::register_wanted_fps(&wanted);
        }
        // Core `python.scopes` relations shared across `py_names` and `main` (fallback in case `py_names`
        // starts its first chunk before `main`'s concurrent `prepare` finishes registering `wanted_fps`).
        rels.iter()
            .enumerate()
            .filter(|&(rid, rm)| {
                rel_producer[rid].is_some()
                    && rel_fp[rid] != 0
                    && matches!(
                        rm.name.as_str(),
                        "ann_ctx" | "ann_str" | "defn" | "look" | "builtin_ref" | "attr_of" | "qn" | "qualname"
                    )
            })
            .map(|(rid, _)| rid)
            .collect()
    } else {
        Vec::new()
    };

    Ok(CompiledCone {
        name,
        digest: disc.digest,
        tape_schema,
        const_strs,
        const_str_index,
        const_sym_kind_id,
        rels,
        static_facts,
        externals,
        exit_rel_ids,
        exits_static,
        reads_static,
        strata: strata_plans,
        stratum_req_kinds,
        stratum_kind_is_demand,
        stratum_req_rels,
        stratum_dead_rels,
        pure_doc_pkg,
        rel_fp,
        fp_to_rel,
        rel_producer,
        stratum_reads,
        stratum_uses_tape,
        publish_rel_ids,
        dyn_matchers: std::sync::RwLock::new(FxHashMap::default()),
        global_cache: std::sync::Mutex::new(Vec::new()),
        worker_pool: std::sync::Mutex::new(Vec::new()),
        code_tables: std::sync::RwLock::new(Vec::new()),
    })
}

fn expr_uses_tape(e: &Expr) -> bool {
    match e {
        Expr::Reg(_) | Expr::ConstInt(_) | Expr::ConstSym(_) | Expr::DocOf => false,
        Expr::TextLen(_)
        | Expr::NodeText(_)
        | Expr::NodeName(_)
        | Expr::NodeStr(_)
        | Expr::NodeValue(_)
        | Expr::NodeOpAt(_, _)
        | Expr::NodeOrder(_) => true,
        Expr::DotCat(a, b) => expr_uses_tape(a) || expr_uses_tape(b),
        Expr::Concat(es) => es.iter().any(expr_uses_tape),
        Expr::InSymSet(a, _) | Expr::StrTestConst { subject: a, .. } => expr_uses_tape(a),
        Expr::StrTest { subject, pattern, prefilter, .. } => {
            expr_uses_tape(subject) || expr_uses_tape(pattern) || prefilter.iter().any(expr_uses_tape)
        }
        Expr::Call { args, .. } => args.iter().any(|(a, _)| expr_uses_tape(a)),
    }
}

fn op_uses_tape(op: &Op) -> bool {
    match op {
        Op::EvalBind { expr, .. } => expr_uses_tape(expr),
        Op::BindSymSet { .. }
        | Op::DocOfNode { .. }
        | Op::CheckNotGuest
        | Op::SplitDot { .. }
        | Op::DotSplit { .. }
        | Op::ScanRel { .. }
        | Op::ProbeRel { .. }
        | Op::AntiRel { .. }
        | Op::AggRel { .. }
        | Op::AggStrJoin { .. } => false,
        Op::Cmp { l, r, .. } => expr_uses_tape(l) || expr_uses_tape(r),
        _ => true,
    }
}

/// Computes canonical 128-bit semantic fingerprints for every relation in a `pure_doc_pkg` cone, invariant
/// to `RelId` / `VarId` / `const_strs` numbering and lowering/specialization choices, so identical `python.scopes`
/// relations computed in `py_names` and `main` match deterministically in `RunDocCache`.
#[allow(clippy::too_many_arguments)]
fn compute_rel_fps(
    v: &Version,
    is_guest_program: bool,
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    static_facts: &[StaticFact],
    const_strs: &[String],
    externals: &[ExternalRead],
    kind_sets: &FxHashMap<String, Vec<String>>,
    cone_sccs: &[Vec<RelId>],
    rules_by_head: &FxHashMap<RelId, Vec<RuleRef<'_>>>,
) -> Vec<u128> {
    use sha2::Digest as _;
    let col_tag = |c: ColType| -> u8 {
        match c {
            ColType::Node => 1,
            ColType::Sym => 2,
            ColType::Int => 3,
        }
    };
    let finish_u128 = |h: sha2::Sha256| -> u128 {
        let d = h.finalize();
        u128::from_le_bytes(d[..16].try_into().unwrap())
    };
    let hash_str = |h: &mut sha2::Sha256, s: &str| {
        h.update((s.len() as u64).to_le_bytes());
        h.update(s.as_bytes());
    };
    let mut rel_fp = vec![0u128; rels.len()];

    for ext in externals {
        if !matches!(ext.name.as_str(), "doc" | "pkg") {
            // Non-`doc`/`pkg` externals stay at `rel_fp == 0`, tainting any downstream SCC that reads them so
            // only the pure `doc`/`pkg` subgraph (e.g. `python.scopes`) participates in `RunDocCache`.
            continue;
        }
        let mut h = sha2::Sha256::new();
        h.update(b"rerail.cone_vm.fp.ext/v1\0");
        h.update([u8::from(is_guest_program)]);
        hash_str(&mut h, &ext.name);
        h.update((ext.cols.len() as u64).to_le_bytes());
        for &c in &ext.cols {
            h.update([col_tag(c)]);
        }
        rel_fp[ext.rel_id] = finish_u128(h);
    }

    for sf in static_facts {
        let mut h = sha2::Sha256::new();
        h.update(b"rerail.cone_vm.fp.static/v1\0");
        h.update((sf.cols.len() as u64).to_le_bytes());
        for &c in &sf.cols {
            h.update([col_tag(c)]);
        }
        let mut row_hashes: Vec<[u8; 32]> = Vec::with_capacity(sf.rows.len());
        for row in &sf.rows {
            let mut rh = sha2::Sha256::new();
            for (&val, &ct) in row.iter().zip(&sf.cols) {
                match ct {
                    ColType::Sym => {
                        rh.update([2u8]);
                        let s = const_strs.get(val as usize).map(String::as_str).unwrap_or("");
                        hash_str(&mut rh, s);
                    }
                    _ => {
                        rh.update([col_tag(ct)]);
                        rh.update(val.to_le_bytes());
                    }
                }
            }
            row_hashes.push(rh.finalize().into());
        }
        row_hashes.sort_unstable();
        for rh in &row_hashes {
            h.update(rh);
        }
        rel_fp[sf.rel_id] = finish_u128(h);
    }

    fn hash_term(
        h: &mut sha2::Sha256,
        v: &Version,
        t: TermRef<'_>,
        vars: &mut FxHashMap<Slot, u32>,
    ) {
        let mut slot_id = |s: Slot| -> u32 {
            let next = vars.len() as u32;
            *vars.entry(s).or_insert(next)
        };
        match t {
            TermRef::Var(s) => {
                h.update([1u8]);
                h.update(slot_id(s).to_le_bytes());
            }
            TermRef::Wild => h.update([2u8]),
            TermRef::Top => h.update([3u8]),
            TermRef::Int(n) => {
                h.update([4u8]);
                h.update(n.to_le_bytes());
            }
            TermRef::Str(a) => {
                h.update([5u8]);
                let s = v.text(a);
                h.update((s.len() as u64).to_le_bytes());
                h.update(s.as_bytes());
            }
            TermRef::Branded(b) => {
                h.update([6u8]);
                h.update(format!("{b:?}").as_bytes());
            }
            TermRef::Call(f, args) => {
                h.update([7u8]);
                let fname = v.text(f);
                h.update((fname.len() as u64).to_le_bytes());
                h.update(fname.as_bytes());
                let args: Vec<TermRef<'_>> = args.collect();
                h.update((args.len() as u64).to_le_bytes());
                for a in args {
                    hash_term(h, v, a, vars);
                }
            }
        }
    }

    let hash_atom = |h: &mut sha2::Sha256,
                     a: AtomRef<'_>,
                     scc_pos: &FxHashMap<RelId, usize>,
                     rel_fp: &[u128],
                     vars: &mut FxHashMap<Slot, u32>| -> bool {
        let aname = v.rel_name(a.rel());
        if is_neg_guest_check(v, a) {
            h.update([10u8]);
            if let Some(arg0) = a.args().next() {
                hash_term(h, v, arg0, vars);
            }
            return true;
        }
        h.update([11u8, u8::from(a.neg())]);
        if is_tape_pred(aname) {
            if let Some((prefix, ks)) = resolve_transduced_ks(aname, kind_sets) {
                h.update([1u8]);
                hash_str(h, prefix);
                if let Some(ks_vals) = kind_sets.get(ks) {
                    h.update((ks_vals.len() as u64).to_le_bytes());
                    for k in ks_vals {
                        hash_str(h, k);
                    }
                }
            } else {
                h.update([2u8]);
                hash_str(h, aname);
            }
        } else if let Some(&pos) = scc_pos.get(&a.rel()) {
            h.update([3u8]);
            h.update((pos as u64).to_le_bytes());
        } else if let Some(&rid) = rel_id_of.get(aname) {
            if rel_fp[rid] == 0 {
                return false;
            }
            h.update([4u8]);
            h.update(rel_fp[rid].to_le_bytes());
        } else {
            return false;
        }
        let args: Vec<TermRef<'_>> = a.args().collect();
        h.update((args.len() as u64).to_le_bytes());
        for arg in args {
            hash_term(h, v, arg, vars);
        }
        true
    };

    for scc in cone_sccs {
        let mut sorted_scc = scc.clone();
        if sorted_scc.len() > 1 {
            sorted_scc.sort_by(|a, b| v.rel_name(*a).cmp(v.rel_name(*b)));
        }
        let mut scc_pos: FxHashMap<RelId, usize> = FxHashMap::default();
        for (idx, &r) in sorted_scc.iter().enumerate() {
            scc_pos.insert(r, idx);
        }
        let mut rule_digests: Vec<[u8; 32]> = Vec::new();
        let mut tainted = false;
        'scc_rules: for (pos, &r) in sorted_scc.iter().enumerate() {
            let Some(rs) = rules_by_head.get(&r) else { continue };
            let rid = rel_id_of[v.rel_name(r)];
            for &rule in rs {
                let mut rh = sha2::Sha256::new();
                let mut vars: FxHashMap<Slot, u32> = FxHashMap::default();
                rh.update((pos as u64).to_le_bytes());
                rh.update((rels[rid].cols.len() as u64).to_le_bytes());
                for &c in &rels[rid].cols {
                    rh.update([col_tag(c)]);
                }
                let hargs: Vec<TermRef<'_>> = rule.head().args().collect();
                rh.update((hargs.len() as u64).to_le_bytes());
                for arg in hargs {
                    hash_term(&mut rh, v, arg, &mut vars);
                }
                for l in rule.body() {
                    match l.view() {
                        Lit::Atom(a) => {
                            if !hash_atom(&mut rh, a, &scc_pos, &rel_fp, &mut vars) {
                                tainted = true;
                                break 'scc_rules;
                            }
                        }
                        Lit::Cmp { l, op, r } => {
                            rh.update([20u8, op as u8]);
                            hash_term(&mut rh, v, l, &mut vars);
                            hash_term(&mut rh, v, r, &mut vars);
                        }
                        Lit::Nearest { n, a, kindset } => {
                            rh.update([21u8]);
                            hash_term(&mut rh, v, TermRef::Var(n), &mut vars);
                            hash_term(&mut rh, v, TermRef::Var(a), &mut vars);
                            if let Some(ks_vals) = kind_sets.get(v.text(kindset)) {
                                rh.update((ks_vals.len() as u64).to_le_bytes());
                                for k in ks_vals {
                                    hash_str(&mut rh, k);
                                }
                            } else {
                                hash_str(&mut rh, v.text(kindset));
                            }
                        }
                        Lit::Agg { var, op, over, atom } => {
                            rh.update([22u8]);
                            hash_term(&mut rh, v, TermRef::Var(var), &mut vars);
                            match op {
                                AggRef::Count => rh.update([1u8]),
                                AggRef::Min => rh.update([2u8]),
                                AggRef::Max => rh.update([3u8]),
                                AggRef::Sum => rh.update([4u8]),
                                AggRef::Product => rh.update([5u8]),
                                AggRef::Join { by, sep } => {
                                    rh.update([6u8]);
                                    hash_str(&mut rh, v.text(sep));
                                    let by_slots: Vec<Slot> = by.collect();
                                    rh.update((by_slots.len() as u64).to_le_bytes());
                                    for bs in by_slots {
                                        hash_term(&mut rh, v, TermRef::Var(bs), &mut vars);
                                    }
                                }
                                AggRef::Bounded { max, bound, strict } => {
                                    rh.update([7u8, u8::from(max), u8::from(strict)]);
                                    hash_term(&mut rh, v, TermRef::Var(bound), &mut vars);
                                }
                            }
                            match over {
                                Some(ov) => {
                                    rh.update([1u8]);
                                    hash_term(&mut rh, v, TermRef::Var(ov), &mut vars);
                                }
                                None => rh.update([0u8]),
                            }
                            if !hash_atom(&mut rh, atom, &scc_pos, &rel_fp, &mut vars) {
                                tainted = true;
                                break 'scc_rules;
                            }
                        }
                        Lit::Ast { .. } => {
                            tainted = true;
                            break 'scc_rules;
                        }
                    }
                }
                rule_digests.push(rh.finalize().into());
            }
        }
        if tainted {
            continue;
        }
        rule_digests.sort_unstable();
        let mut sh = sha2::Sha256::new();
        sh.update(b"rerail.cone_vm.fp.scc/v1\0");
        sh.update([u8::from(is_guest_program)]);
        sh.update((sorted_scc.len() as u64).to_le_bytes());
        for rd in &rule_digests {
            sh.update(rd);
        }
        let scc_digest: [u8; 32] = sh.finalize().into();
        for (pos, &r) in sorted_scc.iter().enumerate() {
            let rid = rel_id_of[v.rel_name(r)];
            let mut h = sha2::Sha256::new();
            h.update(b"rerail.cone_vm.fp.rel/v1\0");
            h.update(scc_digest);
            h.update((pos as u64).to_le_bytes());
            rel_fp[rid] = finish_u128(h);
        }
    }
    rel_fp
}

/// Computes, for each stratum `si`, the internal non-exit relations whose final read/write occurs at `si`.
/// Releasing those stores immediately after `si` bounds per-worker peak memory to the cone's live cut width.
fn compute_stratum_dead_rels(
    nrels: usize,
    exit_rel_ids: &[usize],
    strata: &[StratumPlan],
    stratum_req_rels: &[Vec<usize>],
) -> Vec<Vec<usize>> {
    let mut is_exit = vec![false; nrels];
    for &r in exit_rel_ids {
        if r < nrels {
            is_exit[r] = true;
        }
    }
    let mut last_use: Vec<Option<usize>> = vec![None; nrels];
    let touch = |last_use: &mut [Option<usize>], r: usize, si: usize| {
        if r < last_use.len() {
            last_use[r] = Some(last_use[r].map_or(si, |prev| prev.max(si)));
        }
    };
    let touch_ops = |last_use: &mut [Option<usize>], ops: &[Op], si: usize| {
        for op in ops {
            match op {
                Op::ScanRel { rel_id, .. }
                | Op::ProbeRel { rel_id, .. }
                | Op::AntiRel { rel_id, .. }
                | Op::AggRel { rel_id, .. }
                | Op::AggStrJoin { rel_id, .. } => touch(last_use, *rel_id, si),
                Op::NodeStart { scope_not_rel: Some(rel_id), .. }
                | Op::ScanNodeStart { scope_not_rel: Some(rel_id), .. }
                | Op::NodeSpanCmp { scope_not_rel: Some(rel_id), .. }
                | Op::CheckIsOrWithin { scope_not_rel: Some(rel_id), .. }
                | Op::IsOrWithinAncestors { scope_not_rel: Some(rel_id), .. }
                | Op::IsOrWithinDescendants { scope_not_rel: Some(rel_id), .. } => touch(last_use, *rel_id, si),
                _ => {}
            }
        }
    };
    for (si, sp) in strata.iter().enumerate() {
        for &r in &stratum_req_rels[si] {
            touch(&mut last_use, r, si);
        }
        match sp {
            StratumPlan::NonRecursive { heads, rules } => {
                for &h in heads {
                    touch(&mut last_use, h, si);
                }
                for rule in rules {
                    touch(&mut last_use, rule.head_rel, si);
                    touch_ops(&mut last_use, &rule.ops, si);
                }
            }
            StratumPlan::Recursive { heads, seed_rules, rec_rules } => {
                for &h in heads {
                    touch(&mut last_use, h, si);
                }
                for rule in seed_rules {
                    touch(&mut last_use, rule.head_rel, si);
                    touch_ops(&mut last_use, &rule.ops, si);
                }
                for rule in rec_rules {
                    touch(&mut last_use, rule.head_rel, si);
                    touch_ops(&mut last_use, &rule.ops, si);
                    for (d_rel, d_ops) in &rule.delta_variants {
                        touch(&mut last_use, *d_rel, si);
                        touch_ops(&mut last_use, d_ops, si);
                    }
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                touch(&mut last_use, kw.walk_rel, si);
                touch(&mut last_use, kw.step_rel, si);
                for g in &kw.step_guards {
                    for &(r, _) in &g.pos_guards {
                        touch(&mut last_use, r, si);
                    }
                    for &(r, _) in &g.neg_guards {
                        touch(&mut last_use, r, si);
                    }
                }
                for rule in &kw.seed_rules {
                    touch(&mut last_use, rule.head_rel, si);
                    touch_ops(&mut last_use, &rule.ops, si);
                }
                for rule in &kw.post_rules {
                    touch(&mut last_use, rule.head_rel, si);
                    touch_ops(&mut last_use, &rule.ops, si);
                }
            }
        }
    }
    let mut dead_after: Vec<Vec<usize>> = vec![Vec::new(); strata.len()];
    for (r, slot) in last_use.into_iter().enumerate() {
        if !is_exit[r]
            && let Some(si) = slot
        {
            dead_after[si].push(r);
        }
    }
    dead_after
}

/// Computes per-stratum upstream-relation guards: for a non-exit single-head stratum `si` producing `h`, if EVERY
/// consumer rule reading `h` positively reads at least one other relation `req_r` computed in an earlier stratum
/// (`stratum_of[req_r] < si`), then `h` can only contribute to an exit if at least one such `req_r` is non-empty!
fn compute_stratum_req_rels(rels: &[RelMeta], strata: &[StratumPlan]) -> Vec<Vec<usize>> {
    let nrels = rels.len();
    let mut stratum_of: Vec<Option<usize>> = vec![None; nrels];
    for (si, sp) in strata.iter().enumerate() {
        let heads: &[usize] = match sp {
            StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
            StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
        };
        for &h in heads {
            stratum_of[h] = Some(si);
        }
    }

    // For each relation `r`, collect the positive-rel sets of every rule that reads `r` (positively, negatively, or agg).
    // Each entry is `(consumer_head, positive_rels_in_that_rule)`.
    let mut consumer_rules: Vec<Vec<(usize, Vec<usize>)>> = vec![Vec::new(); nrels];
    let record_rule = |consumer_rules: &mut [Vec<(usize, Vec<usize>)>], head: usize, ops: &[Op]| {
        let mut pos_rels: Vec<usize> = Vec::new();
        let mut all_reads: Vec<usize> = Vec::new();
        for op in ops {
            match op {
                Op::ScanRel { rel_id, delta_only: false, .. }
                | Op::ProbeRel { rel_id, delta_only: false, .. } => {
                    if !pos_rels.contains(rel_id) {
                        pos_rels.push(*rel_id);
                    }
                    if !all_reads.contains(rel_id) {
                        all_reads.push(*rel_id);
                    }
                }
                Op::ScanRel { rel_id, .. }
                | Op::ProbeRel { rel_id, .. }
                | Op::AntiRel { rel_id, .. }
                | Op::AggRel { rel_id, .. }
                | Op::AggStrJoin { rel_id, .. }
                    if !all_reads.contains(rel_id) =>
                {
                    all_reads.push(*rel_id);
                }
                _ => {}
            }
        }
        for r in all_reads {
            consumer_rules[r].push((head, pos_rels.clone()));
        }
    };
    for sp in strata {
        match sp {
            StratumPlan::NonRecursive { rules, .. } => {
                for r in rules {
                    record_rule(&mut consumer_rules, r.head_rel, &r.ops);
                }
            }
            StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                for r in seed_rules {
                    record_rule(&mut consumer_rules, r.head_rel, &r.ops);
                }
                for r in rec_rules {
                    record_rule(&mut consumer_rules, r.head_rel, &r.ops);
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                for r in &kw.seed_rules {
                    record_rule(&mut consumer_rules, kw.walk_rel, &r.ops);
                }
                for r in &kw.post_rules {
                    record_rule(&mut consumer_rules, r.head_rel, &r.ops);
                }
                // KeyedWalk reads step_rel and guards whenever walk_rel is non-empty (already after walk_rel seed).
                consumer_rules[kw.step_rel].push((kw.walk_rel, Vec::new()));
                for g in &kw.step_guards {
                    for &(rid, _) in &g.pos_guards {
                        consumer_rules[rid].push((kw.walk_rel, Vec::new()));
                    }
                    for &(rid, _) in &g.neg_guards {
                        consumer_rules[rid].push((kw.walk_rel, Vec::new()));
                    }
                }
            }
        }
    }

    let mut out = vec![Vec::new(); strata.len()];
    for (si, sp) in strata.iter().enumerate() {
        let heads: &[usize] = match sp {
            StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
            StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
        };
        if heads.len() != 1 || rels[heads[0]].is_exit {
            continue;
        }
        let h = heads[0];
        if consumer_rules[h].is_empty() {
            continue;
        }
        let mut reqs: BTreeSet<usize> = BTreeSet::new();
        let mut all_guarded = true;
        for (chead, pos_rels) in &consumer_rules[h] {
            if *chead == h {
                continue;
            }
            // Pick an earlier-stratum positive relation `r != h` (preferring derived cone relations over base externals).
            let earlier = pos_rels
                .iter()
                .copied()
                .find(|&r| r != h && stratum_of[r].is_some_and(|rsi| rsi < si));
            if let Some(er) = earlier {
                reqs.insert(er);
                if reqs.len() > 4 {
                    all_guarded = false;
                    break;
                }
            } else {
                all_guarded = false;
                break;
            }
        }
        if all_guarded && !reqs.is_empty() {
            out[si] = reqs.into_iter().collect();
        }
    }
    out
}

/// Computes per-stratum consumer-kind guards (`require_any_kind`): if non-empty, the stratum has no exit head and
/// every transitive path from its heads to any exit passes through a rule requiring at least one `kind_id` in the set.
fn compute_stratum_req_kinds(rels: &[RelMeta], strata: &[StratumPlan]) -> (Vec<Vec<u16>>, Vec<bool>) {
    let nrels = rels.len();
    // 1. Forward pass: `prov[r]` = `Some(S)` if relation `r` can only be non-empty when at least one kind in `S` is
    //    present in the document (`None` = unconstrained).
    let mut prov: Vec<Option<BTreeSet<u16>>> = vec![None; nrels];
    let rule_req_kinds = |ops: &[Op], prov: &[Option<BTreeSet<u16>>]| -> Option<BTreeSet<u16>> {
        let mut best: Option<BTreeSet<u16>> = None;
        for op in ops {
            let cand: Option<BTreeSet<u16>> = match op {
                Op::ScanKind { kind_id, .. } | Op::CheckKind { kind_id, neg: false, .. } => {
                    let mut s = BTreeSet::new();
                    s.insert(*kind_id);
                    Some(s)
                }
                Op::ScanInKs { kind_ids, .. } if !kind_ids.is_empty() && kind_ids.len() <= 8 => {
                    Some(kind_ids.iter().copied().collect())
                }
                Op::ScanRel { rel_id, delta_only: false, .. }
                | Op::ProbeRel { rel_id, delta_only: false, .. } => prov[*rel_id].clone(),
                _ => None,
            };
            if let Some(c) = cand
                && best.as_ref().is_none_or(|b| c.len() < b.len())
            {
                best = Some(c);
            }
        }
        best
    };
    let union_opt = |a: &Option<BTreeSet<u16>>, b: &Option<BTreeSet<u16>>| -> Option<BTreeSet<u16>> {
        match (a, b) {
            (Some(sa), Some(sb)) => {
                let mut u = sa.clone();
                u.extend(sb.iter().copied());
                (u.len() <= 8).then_some(u)
            }
            _ => None,
        }
    };
    for sp in strata {
        match sp {
            StratumPlan::NonRecursive { heads, rules } => {
                for &h in heads {
                    let h_rules: Vec<&RulePlan> = rules.iter().filter(|r| r.head_rel == h).collect();
                    if h_rules.is_empty() {
                        continue;
                    }
                    let mut acc: Option<BTreeSet<u16>> = Some(BTreeSet::new());
                    for r in h_rules {
                        let req = rule_req_kinds(&r.ops, &prov);
                        acc = union_opt(&acc, &req);
                    }
                    if acc.as_ref().is_some_and(|s| !s.is_empty()) {
                        prov[h] = acc;
                    }
                }
            }
            StratumPlan::Recursive { heads, seed_rules, .. } => {
                if heads.len() == 1 && !seed_rules.is_empty() {
                    let h = heads[0];
                    let mut acc: Option<BTreeSet<u16>> = Some(BTreeSet::new());
                    for r in seed_rules {
                        let req = rule_req_kinds(&r.ops, &prov);
                        acc = union_opt(&acc, &req);
                    }
                    if acc.as_ref().is_some_and(|s| !s.is_empty()) {
                        prov[h] = acc;
                    }
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                if !kw.seed_rules.is_empty() && kw.post_rules.is_empty() {
                    let mut acc: Option<BTreeSet<u16>> = Some(BTreeSet::new());
                    for r in &kw.seed_rules {
                        let req = rule_req_kinds(&r.ops, &prov);
                        acc = union_opt(&acc, &req);
                    }
                    if acc.as_ref().is_some_and(|s| !s.is_empty()) {
                        prov[kw.walk_rel] = acc;
                    }
                }
            }
        }
    }

    // 2. Collect all consumer references: `(consumer_head, consumer_rule_req, read_rel_id)`.
    let mut consumers: Vec<Vec<(usize, Option<BTreeSet<u16>>)>> = vec![Vec::new(); nrels];
    let record_ops = |consumers: &mut [Vec<(usize, Option<BTreeSet<u16>>)>], head: usize, ops: &[Op]| {
        let rreq = rule_req_kinds(ops, &prov);
        for op in ops {
            let rid = match op {
                Op::ScanRel { rel_id, .. }
                | Op::ProbeRel { rel_id, .. }
                | Op::AntiRel { rel_id, .. }
                | Op::AggRel { rel_id, .. }
                | Op::AggStrJoin { rel_id, .. } => Some(*rel_id),
                _ => None,
            };
            if let Some(rid) = rid {
                consumers[rid].push((head, rreq.clone()));
            }
        }
    };
    for sp in strata {
        match sp {
            StratumPlan::NonRecursive { rules, .. } => {
                for r in rules {
                    record_ops(&mut consumers, r.head_rel, &r.ops);
                }
            }
            StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                for r in seed_rules {
                    record_ops(&mut consumers, r.head_rel, &r.ops);
                }
                for r in rec_rules {
                    record_ops(&mut consumers, r.head_rel, &r.ops);
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                for r in &kw.seed_rules {
                    record_ops(&mut consumers, kw.walk_rel, &r.ops);
                }
                for r in &kw.post_rules {
                    record_ops(&mut consumers, r.head_rel, &r.ops);
                }
                consumers[kw.step_rel].push((kw.walk_rel, prov[kw.walk_rel].clone()));
                for g in &kw.step_guards {
                    for &(rid, _) in &g.pos_guards {
                        consumers[rid].push((kw.walk_rel, prov[kw.walk_rel].clone()));
                    }
                    for &(rid, _) in &g.neg_guards {
                        consumers[rid].push((kw.walk_rel, prov[kw.walk_rel].clone()));
                    }
                }
            }
        }
    }

    // 3. Backward pass in reverse topological order: `demand[r]` = `Some(S)` if every consumer of `r` requires at
    //    least one kind in `S` (and `r` is not an exit).
    let mut demand: Vec<Option<BTreeSet<u16>>> = vec![None; nrels];
    for sp in strata.iter().rev() {
        let heads: &[usize] = match sp {
            StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
            StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
        };
        if heads.len() != 1 {
            continue;
        }
        let h = heads[0];
        if rels[h].is_exit || consumers[h].is_empty() {
            continue;
        }
        let mut acc: Option<BTreeSet<u16>> = Some(BTreeSet::new());
        for (chead, rreq) in &consumers[h] {
            if *chead == h {
                // Self-recursion doesn't add external demand beyond external consumers.
                continue;
            }
            // Rule can only fire if BOTH `rreq` holds AND `demand[*chead]` holds: pick whichever is tighter!
            let c_cond = match (rreq, &demand[*chead]) {
                (Some(a), Some(b)) => Some(if a.len() <= b.len() { a.clone() } else { b.clone() }),
                (Some(a), None) => Some(a.clone()),
                (None, Some(b)) => Some(b.clone()),
                (None, None) => None,
            };
            acc = union_opt(&acc, &c_cond);
        }
        if acc.as_ref().is_some_and(|s| !s.is_empty()) {
            demand[h] = acc;
        }
    }

    // 4. Attach per-stratum guard (only if the stratum has no exit head and tightest guard is non-empty), recording
    //    whether the chosen guard came from backward consumer `demand` (unsafe to publish `Empty` to `RunDocCache`).
    let mut req_kinds = Vec::with_capacity(strata.len());
    let mut is_demand = Vec::with_capacity(strata.len());
    for sp in strata {
        let heads: &[usize] = match sp {
            StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
            StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
        };
        if heads.len() != 1 || rels[heads[0]].is_exit {
            req_kinds.push(Vec::new());
            is_demand.push(false);
            continue;
        }
        let h = heads[0];
        let (best, from_demand) = match (&prov[h], &demand[h]) {
            (Some(a), Some(b)) if a.len() <= b.len() => (Some(a), false),
            (_, Some(b)) => (Some(b), true),
            (Some(a), None) => (Some(a), false),
            (None, None) => (None, false),
        };
        req_kinds.push(best.map(|s| s.iter().copied().collect()).unwrap_or_default());
        is_demand.push(from_demand);
    }
    (req_kinds, is_demand)
}

#[derive(Clone, Copy)]
struct NodeStartGuard {
    is_end: bool,
    max_doc_lt: i64,
    require_host: bool,
    scope_not_rel: Option<usize>,
}

#[derive(Clone, Copy)]
struct NodeSpanCmpSpec {
    a_end: bool,
    op: CmpOp,
    b_end: bool,
    max_doc_lt: i64,
    require_host: bool,
    scope_not_rel: Option<usize>,
}

#[derive(Clone, Copy)]
struct IsOrWithinSpec {
    max_doc_lt: i64,
    require_host: bool,
    scope_not_rel: Option<usize>,
}

#[derive(Default)]
struct VirtualTapeRels {
    node_start: FxHashMap<usize, NodeStartGuard>,
    node_span_cmp: FxHashMap<usize, NodeSpanCmpSpec>,
    is_or_within: FxHashMap<usize, IsOrWithinSpec>,
}

impl VirtualTapeRels {
    fn contains(&self, rid: usize) -> bool {
        self.node_start.contains_key(&rid)
            || self.node_span_cmp.contains_key(&rid)
            || self.is_or_within.contains_key(&rid)
    }
}

#[allow(clippy::too_many_arguments)]
fn try_compile_keyed_walk(
    v: &Version,
    scc_ids: &[usize],
    seed_raw: &[RuleRef<'_>],
    rec_raw: &[RuleRef<'_>],
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    rel_est_card: &[u32],
    static_str_sets: &FxHashMap<usize, Vec<String>>,
    virtual_rels: &VirtualTapeRels,
    is_global_ext: &[bool],
    kind_sets_map: &FxHashMap<String, Vec<String>>,
    tape_schema: &mut TapeSchema,
    intern_const: &mut impl FnMut(&str) -> u32,
) -> Result<Option<KeyedWalkPlan>, String> {
    if scc_ids.len() != 1 || rec_raw.is_empty() {
        return Ok(None);
    }
    let walk_rel = scc_ids[0];
    let mut common_state_col: Option<usize> = None;
    let mut common_step: Option<(usize, usize, usize)> = None;
    let mut step_guards: Vec<WalkStepGuard> = Vec::with_capacity(rec_raw.len());

    for &rr in rec_raw {
        if rel_id_of[v.rel_name(rr.head().rel())] != walk_rel {
            return Ok(None);
        }
        let Some(head_vars) = rr.head().args().map(|t| t.var()).collect::<Option<Vec<_>>>() else {
            return Ok(None);
        };
        let mut walk_atom: Option<AtomRef<'_>> = None;
        let mut other_atoms: Vec<AtomRef<'_>> = Vec::new();
        for l in rr.body() {
            let Lit::Atom(a) = l.view() else { return Ok(None) };
            let aname = v.rel_name(a.rel());
            if is_tape_pred(aname) || aname == "ann_host" {
                return Ok(None);
            }
            let Some(&arid) = rel_id_of.get(aname) else { return Ok(None) };
            if !a.neg() && arid == walk_rel {
                if walk_atom.is_some() { return Ok(None); }
                walk_atom = Some(a);
            } else if arid == walk_rel {
                return Ok(None);
            } else {
                other_atoms.push(a);
            }
        }
        let Some(wa) = walk_atom else { return Ok(None) };
        let Some(walk_vars) = wa.args().map(|t| t.var()).collect::<Option<Vec<_>>>() else { return Ok(None) };
        if walk_vars.len() != head_vars.len() {
            return Ok(None);
        }
        let mut changed_cols = Vec::new();
        for i in 0..head_vars.len() {
            if head_vars[i] != walk_vars[i] {
                changed_cols.push(i);
            }
        }
        if changed_cols.len() != 1 {
            return Ok(None);
        }
        let state_col = changed_cols[0];
        let cur_var = walk_vars[state_col];
        let next_var = head_vars[state_col];
        if let Some(sc) = common_state_col && sc != state_col {
            return Ok(None);
        }
        common_state_col = Some(state_col);

        // Identify the single positive step atom connecting `cur_var` -> `next_var`, and collect all remaining
        // positive/negative guard atoms whose args are all in `walk_vars`!
        let mut step_info: Option<(usize, usize, usize)> = None;
        let mut pos_guards = Vec::new();
        let mut neg_guards = Vec::new();
        for oa in other_atoms {
            let arid = rel_id_of[v.rel_name(oa.rel())];
            if virtual_rels.contains(arid) {
                return Ok(None);
            }
            let Some(ovars) = oa.args().map(|t| t.var()).collect::<Option<Vec<_>>>() else { return Ok(None) };
            if !oa.neg() && ovars.len() == 2 && ((ovars[0] == cur_var && ovars[1] == next_var) || (ovars[1] == cur_var && ovars[0] == next_var)) {
                if step_info.is_some() {
                    return Ok(None);
                }
                let (fc, tc) = if ovars[0] == cur_var { (0, 1) } else { (1, 0) };
                step_info = Some((arid, fc, tc));
            } else {
                // Guard atom: every arg must come from `walk_vars` (exact full-row `contains_exact` check!).
                if ovars.len() != rels[arid].cols.len() {
                    return Ok(None);
                }
                let mut gcols = Vec::with_capacity(ovars.len());
                for ov in ovars {
                    let Some(pos) = walk_vars.iter().position(|&wv| wv == ov) else { return Ok(None) };
                    gcols.push(pos);
                }
                if oa.neg() {
                    neg_guards.push((arid, gcols));
                } else {
                    pos_guards.push((arid, gcols));
                }
            }
        }
        let Some(si) = step_info else { return Ok(None) };
        if let Some(cs) = common_step && cs != si {
            return Ok(None);
        }
        common_step = Some(si);
        step_guards.push(WalkStepGuard { pos_guards, neg_guards });
    }

    let (Some(state_col), Some((step_rel, step_from_col, step_to_col))) = (common_state_col, common_step) else {
        return Ok(None);
    };
    let mut seed_rules = Vec::with_capacity(seed_raw.len());
    for &sr in seed_raw {
        seed_rules.push(compile_rule(v, sr, rels, rel_id_of, rel_est_card, static_str_sets, virtual_rels, is_global_ext, kind_sets_map, tape_schema, intern_const, None)?);
    }
    Ok(Some(KeyedWalkPlan {
        walk_rel,
        state_col,
        step_guards,
        step_rel,
        step_from_col,
        step_to_col,
        seed_rules,
        post_rules: Vec::new(),
    }))
}

fn infer_slot_types(v: &Version, rule: RuleRef<'_>, rels: &[RelMeta], rel_id_of: &FxHashMap<String, usize>) -> FxHashMap<Slot, ColType> {
    let mut map: FxHashMap<Slot, ColType> = FxHashMap::default();
    let head_id = rel_id_of[v.rel_name(rule.head().rel())];
    for (t, &ct) in rule.head().args().zip(&rels[head_id].cols) {
        if let Some(s) = t.var() {
            map.insert(s, ct);
        }
    }
    let mark_atom = |a: AtomRef<'_>, map: &mut FxHashMap<Slot, ColType>| {
        let name = v.rel_name(a.rel());
        let args: Vec<TermRef<'_>> = a.args().collect();
        match name {
            "kind" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Sym); }
            }
            "field" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Sym); }
                if let Some(s) = args.get(2).and_then(|t| t.var()) { map.insert(s, ColType::Node); }
            }
            "child" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(2).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
            }
            "tape" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(2).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
                if let Some(s) = args.get(3).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
            }
            "node" => {
                for (i, ct) in [ColType::Int, ColType::Node, ColType::Sym, ColType::Int, ColType::Int].into_iter().enumerate() {
                    if let Some(s) = args.get(i).and_then(|t| t.var()) { map.insert(s, ct); }
                }
            }
            "node_order" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
            }
            "text" | "node_text" | "name" | "str" | "value" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Sym); }
            }
            "op_at" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
                if let Some(s) = args.get(2).and_then(|t| t.var()) { map.insert(s, ColType::Sym); }
            }
            "docof" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                if let Some(s) = args.get(1).and_then(|t| t.var()) { map.insert(s, ColType::Int); }
            }
            "within" | "precedes" => {
                for i in 0..2 {
                    if let Some(s) = args.get(i).and_then(|t| t.var()) { map.insert(s, ColType::Node); }
                }
            }
            "split_dot" => {
                for i in 0..3 {
                    if let Some(s) = args.get(i).and_then(|t| t.var()) { map.insert(s, ColType::Sym); }
                }
            }
            "host_node" => {
                if let Some(s) = args.first().and_then(|t| t.var()) { map.insert(s, ColType::Node); }
            }
            _ if name.starts_with("rr_near_child_") => {
                for (i, ct) in [ColType::Node, ColType::Node, ColType::Node, ColType::Sym].into_iter().enumerate() {
                    if let Some(s) = args.get(i).and_then(|t| t.var()) { map.insert(s, ct); }
                }
            }
            _ if is_transduced_ks_pred(name) => {
                for t in &args {
                    if let Some(s) = t.var() { map.insert(s, ColType::Node); }
                }
            }
            _ => {
                if let Some(&rid) = rel_id_of.get(name) {
                    for (t, &ct) in args.iter().zip(&rels[rid].cols) {
                        if let Some(s) = t.var() {
                            map.insert(s, ct);
                        }
                    }
                }
            }
        }
    };
    for l in rule.body() {
        match l.view() {
            Lit::Atom(a) => mark_atom(a, &mut map),
            Lit::Agg { var, op, atom, .. } => {
                mark_atom(atom, &mut map);
                match op {
                    AggRef::Count => { map.insert(var, ColType::Int); }
                    AggRef::Join { .. } => { map.insert(var, ColType::Sym); }
                    _ => { map.entry(var).or_insert(ColType::Int); }
                }
            }
            Lit::Nearest { n, a, .. } => {
                map.insert(n, ColType::Node);
                map.insert(a, ColType::Node);
            }
            Lit::Cmp { l, op: CmpOp::Eq, r } => {
                for (lhs, rhs) in [(l, r), (r, l)] {
                    if let Some(s) = lhs.var() {
                        match rhs {
                            TermRef::Str(_) => { map.entry(s).or_insert(ColType::Sym); }
                            TermRef::Int(_) => { map.entry(s).or_insert(ColType::Int); }
                            TermRef::Call(f, args) => { map.entry(s).or_insert(func_ret_type(v.text(f), args.count())); }
                            TermRef::Var(other) => {
                                if let Some(&ct) = map.get(&other) {
                                    map.entry(s).or_insert(ct);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    map
}

fn collect_term_vars(t: TermRef<'_>, out: &mut FxHashSet<Slot>) {
    match t {
        TermRef::Var(s) => { out.insert(s); }
        TermRef::Call(_, args) => {
            for a in args {
                collect_term_vars(a, out);
            }
        }
        _ => {}
    }
}

fn flatten_concat_expr(e: &Expr, concats: &FxHashMap<u8, Vec<Expr>>, out: &mut Vec<Expr>) {
    match e {
        Expr::Concat(parts) => {
            for p in parts {
                flatten_concat_expr(p, concats, out);
            }
        }
        Expr::Reg(r) => {
            if let Some(sub) = concats.get(r) {
                for p in sub {
                    flatten_concat_expr(p, concats, out);
                }
            } else {
                out.push(e.clone());
            }
        }
        _ => out.push(e.clone()),
    }
}

fn attach_concat_rx_prefilters(strata: &mut [StratumPlan], const_strs: &[String]) {
    fn patch_expr(e: &mut Expr, concats: &FxHashMap<u8, Vec<Expr>>, const_strs: &[String]) {
        match e {
            Expr::StrTest { op, subject, pattern, prefilter } => {
                patch_expr(subject, concats, const_strs);
                patch_expr(pattern, concats, const_strs);
                if op == "rx" && prefilter.is_empty() {
                    let mut flat = Vec::new();
                    flatten_concat_expr(pattern, concats, &mut flat);
                    if flat.len() > 1 {
                        *prefilter = extract_required_rx_parts_from_exprs(&flat, const_strs);
                    }
                }
            }
            Expr::TextLen(x)
            | Expr::NodeText(x)
            | Expr::NodeName(x)
            | Expr::NodeStr(x)
            | Expr::NodeValue(x)
            | Expr::NodeOrder(x)
            | Expr::InSymSet(x, _)
            | Expr::StrTestConst { subject: x, .. } => patch_expr(x, concats, const_strs),
            Expr::DotCat(a, b) | Expr::NodeOpAt(a, b) => {
                patch_expr(a, concats, const_strs);
                patch_expr(b, concats, const_strs);
            }
            Expr::Concat(xs) => {
                for x in xs {
                    patch_expr(x, concats, const_strs);
                }
            }
            Expr::Call { args, .. } => {
                for (a, _) in args {
                    patch_expr(a, concats, const_strs);
                }
            }
            Expr::Reg(_) | Expr::ConstInt(_) | Expr::ConstSym(_) | Expr::DocOf => {}
        }
    }
    fn patch_ops(ops: &mut [Op], const_strs: &[String]) {
        let mut concats: FxHashMap<u8, Vec<Expr>> = FxHashMap::default();
        for op in ops.iter_mut() {
            match op {
                Op::EvalBind { dst, expr } => {
                    patch_expr(expr, &concats, const_strs);
                    if let Expr::Concat(_) = expr {
                        let mut flat = Vec::new();
                        flatten_concat_expr(expr, &concats, &mut flat);
                        concats.insert(*dst, flat);
                    }
                }
                Op::Cmp { l, r, .. } => {
                    patch_expr(l, &concats, const_strs);
                    patch_expr(r, &concats, const_strs);
                }
                _ => {}
            }
        }
    }
    for sp in strata.iter_mut() {
        match sp {
            StratumPlan::NonRecursive { rules, .. } => {
                for r in rules {
                    patch_ops(&mut r.ops, const_strs);
                }
            }
            StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                for r in seed_rules {
                    patch_ops(&mut r.ops, const_strs);
                }
                for r in rec_rules {
                    patch_ops(&mut r.ops, const_strs);
                    for (_, dops) in &mut r.delta_variants {
                        patch_ops(dops, const_strs);
                    }
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                for r in &mut kw.seed_rules {
                    patch_ops(&mut r.ops, const_strs);
                }
                for r in &mut kw.post_rules {
                    patch_ops(&mut r.ops, const_strs);
                }
            }
        }
    }
}

/// Sound compile-time analyzer for dynamic case-sensitive `rx` patterns constructed via `@concat(...)`.
/// Extracts `Expr::Reg(r)` parts that MUST appear on every matching path of the regex (not inside `[...]`, not
/// optional via `?`/`*`/`{...}`, not inside negative lookarounds, and present in every branch of any enclosing
/// alternation). At runtime, if a required register's string contains no regex metacharacters and is not a
/// substring of `subject`, the match is guaranteed false without concatenating or compiling the regex!
fn extract_required_rx_parts_from_exprs(expr_parts: &[Expr], const_strs: &[String]) -> Vec<Expr> {
    #[derive(Clone, Copy)]
    enum Tok {
        Byte(u8),
        Reg(u8),
        Other,
    }
    let mut toks: Vec<Tok> = Vec::new();
    for ep in expr_parts {
        match ep {
            Expr::ConstSym(id) => {
                let s = const_strs.get(*id as usize).map_or("", String::as_str);
                if s.contains(crate::code_rule_dsl::logic::strings::SET_SEP) {
                    return Vec::new();
                }
                for b in s.bytes() {
                    toks.push(Tok::Byte(b));
                }
            }
            Expr::Reg(r) => toks.push(Tok::Reg(*r)),
            _ => toks.push(Tok::Other),
        }
    }
    let is_optional_next = |idx: usize| -> bool {
        matches!(toks.get(idx), Some(Tok::Byte(b'?' | b'*' | b'{')))
    };
    let mut stack: Vec<(Vec<FxHashSet<u8>>, FxHashSet<u8>, bool)> = vec![(Vec::new(), FxHashSet::default(), false)];
    let mut in_class = false;
    let mut escape = false;
    let mut i = 0usize;
    while i < toks.len() {
        match toks[i] {
            Tok::Reg(r) => {
                if !in_class && !escape && !is_optional_next(i + 1) {
                    stack.last_mut().unwrap().1.insert(r);
                }
                escape = false;
                i += 1;
            }
            Tok::Other => {
                escape = false;
                i += 1;
            }
            Tok::Byte(b) => {
                if escape {
                    escape = false;
                    i += 1;
                    continue;
                }
                if in_class {
                    if b == b'\\' {
                        escape = true;
                    } else if b == b']' {
                        in_class = false;
                    }
                    i += 1;
                    continue;
                }
                match b {
                    b'\\' => {
                        escape = true;
                        i += 1;
                    }
                    b'[' => {
                        in_class = true;
                        i += 1;
                    }
                    b'(' => {
                        if matches!(toks.get(i + 1), Some(Tok::Byte(b'?'))) {
                            let mut j = i + 2;
                            let mut has_i = false;
                            let mut pure_flags = true;
                            let mut closed_at = None;
                            while let Some(Tok::Byte(fb)) = toks.get(j) {
                                if *fb == b')' {
                                    closed_at = Some(j);
                                    break;
                                } else if *fb == b':' {
                                    pure_flags = false;
                                    break;
                                } else if *fb == b'i' || *fb == b'I' {
                                    has_i = true;
                                } else if !matches!(*fb, b'm' | b's' | b'u' | b'U' | b'x' | b'R' | b'-') {
                                    pure_flags = false;
                                    break;
                                }
                                j += 1;
                            }
                            if has_i {
                                return Vec::new();
                            }
                            if pure_flags && let Some(end) = closed_at {
                                i = end + 1;
                                continue;
                            }
                            let is_neg = matches!(toks.get(i + 2), Some(Tok::Byte(b'!')))
                                || (matches!(toks.get(i + 2), Some(Tok::Byte(b'<')))
                                    && matches!(toks.get(i + 3), Some(Tok::Byte(b'!'))));
                            stack.push((Vec::new(), FxHashSet::default(), is_neg));
                            i += 1;
                        } else {
                            stack.push((Vec::new(), FxHashSet::default(), false));
                            i += 1;
                        }
                    }
                    b'|' => {
                        let frame = stack.last_mut().unwrap();
                        let cur = std::mem::take(&mut frame.1);
                        frame.0.push(cur);
                        i += 1;
                    }
                    b')' => {
                        if stack.len() <= 1 {
                            return Vec::new();
                        }
                        let (mut branches, cur, is_neg) = stack.pop().unwrap();
                        branches.push(cur);
                        if !is_neg && !is_optional_next(i + 1) && !branches.is_empty() {
                            let mut inter = branches[0].clone();
                            for br in &branches[1..] {
                                inter.retain(|r| br.contains(r));
                            }
                            stack.last_mut().unwrap().1.extend(inter);
                        }
                        i += 1;
                    }
                    _ => {
                        i += 1;
                    }
                }
            }
        }
    }
    if stack.len() != 1 || in_class || escape {
        return Vec::new();
    }
    let (mut branches, cur, _) = stack.pop().unwrap();
    branches.push(cur);
    let mut inter = branches[0].clone();
    for br in &branches[1..] {
        inter.retain(|r| br.contains(r));
    }
    let mut regs: Vec<u8> = inter.into_iter().collect();
    regs.sort_unstable();
    regs.into_iter().map(Expr::Reg).collect()
}

fn lower_term(
    v: &Version,
    t: TermRef<'_>,
    reg_of: &FxHashMap<Slot, u8>,
    slot_ty: &FxHashMap<Slot, ColType>,
    intern_const: &mut impl FnMut(&str) -> u32,
) -> Result<(Expr, ColType), String> {
    match t {
        TermRef::Var(s) => {
            let r = *reg_of.get(&s).ok_or_else(|| format!("cone_vm: unbound var slot {}", s.0))?;
            Ok((Expr::Reg(r), slot_ty.get(&s).copied().unwrap_or(ColType::Int)))
        }
        TermRef::Int(n) => Ok((Expr::ConstInt(n), ColType::Int)),
        TermRef::Str(a) => Ok((Expr::ConstSym(intern_const(v.text(a))), ColType::Sym)),
        TermRef::Call(f, args) => {
            let fname = v.text(f);
            let args_vec: Vec<TermRef<'_>> = args.collect();
            let resolved = resolve_func(fname, args_vec.len())
                .ok_or_else(|| format!("cone_vm: unsupported function {fname}/{}", args_vec.len()))?;
            match resolved {
                ResolvedFn::DocOf => Ok((Expr::DocOf, ColType::Int)),
                ResolvedFn::TextLen => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::TextLen(Box::new(e)), ColType::Int))
                }
                ResolvedFn::NodeText => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeText(Box::new(e)), ColType::Sym))
                }
                ResolvedFn::NodeName => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeName(Box::new(e)), ColType::Sym))
                }
                ResolvedFn::NodeStr => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeStr(Box::new(e)), ColType::Sym))
                }
                ResolvedFn::NodeValue => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeValue(Box::new(e)), ColType::Sym))
                }
                ResolvedFn::NodeOpAt => {
                    let (n, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    let (i, _) = lower_term(v, args_vec[1], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeOpAt(Box::new(n), Box::new(i)), ColType::Sym))
                }
                ResolvedFn::NodeOrder => {
                    let (e, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::NodeOrder(Box::new(e)), ColType::Int))
                }
                ResolvedFn::DotCat => {
                    let (a, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    let (b, _) = lower_term(v, args_vec[1], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::DotCat(Box::new(a), Box::new(b)), ColType::Sym))
                }
                ResolvedFn::Concat => {
                    let mut parts = Vec::with_capacity(args_vec.len());
                    for a in args_vec {
                        let (e, _) = lower_term(v, a, reg_of, slot_ty, intern_const)?;
                        parts.push(e);
                    }
                    Ok((Expr::Concat(parts), ColType::Sym))
                }
                ResolvedFn::Set => Err("cone_vm: bare @set outside @equals".into()),
                ResolvedFn::StrTest(op) => {
                    let (subj, _) = lower_term(v, args_vec[0], reg_of, slot_ty, intern_const)?;
                    if let TermRef::Call(sf, sargs) = args_vec[1]
                        && v.text(sf) == "set"
                    {
                        if op == "equals" {
                            let mut set_ids = Vec::new();
                            for sa in sargs {
                                let TermRef::Str(a) = sa else { return Err("cone_vm: non-string in @set".into()) };
                                set_ids.push(intern_const(v.text(a)));
                            }
                            return Ok((Expr::InSymSet(Box::new(subj), set_ids), ColType::Int));
                        }
                        let mut pats = Vec::new();
                        for sa in sargs {
                            let TermRef::Str(a) = sa else { return Err("cone_vm: non-string in @set".into()) };
                            pats.push(v.text(a).to_owned());
                        }
                        return match CompiledMatcher::compile(&op, &pats) {
                            Ok(m) => Ok((Expr::StrTestConst { matcher: m, subject: Box::new(subj) }, ColType::Int)),
                            Err(_) => Ok((Expr::ConstInt(0), ColType::Int)),
                        };
                    }
                    if op != "equals" && let TermRef::Str(a) = args_vec[1] {
                        let pats: Vec<String> = v
                            .text(a)
                            .split(crate::code_rule_dsl::logic::strings::SET_SEP)
                            .map(str::to_owned)
                            .collect();
                        return match CompiledMatcher::compile(&op, &pats) {
                            Ok(m) => Ok((Expr::StrTestConst { matcher: m, subject: Box::new(subj) }, ColType::Int)),
                            Err(_) => Ok((Expr::ConstInt(0), ColType::Int)),
                        };
                    }
                    let (pat, _) = lower_term(v, args_vec[1], reg_of, slot_ty, intern_const)?;
                    Ok((Expr::StrTest { op, subject: Box::new(subj), pattern: Box::new(pat), prefilter: Vec::new() }, ColType::Int))
                }
                ResolvedFn::Eval { name, arg_is_text, ret, swap } => {
                    let mut lowered = Vec::with_capacity(args_vec.len());
                    for (i, &_a) in args_vec.iter().enumerate() {
                        let src_i = if swap && i < 2 { 1 - i } else { i };
                        let (e, _) = lower_term(v, args_vec[src_i], reg_of, slot_ty, intern_const)?;
                        lowered.push((e, arg_is_text[i]));
                    }
                    Ok((Expr::Call { name, args: lowered, ret }, ret))
                }
            }
        }
        TermRef::Wild | TermRef::Branded(_) | TermRef::Top => Err("cone_vm: unexpected wild/branded/top in expression".into()),
    }
}

#[allow(clippy::too_many_arguments)]
fn compile_rule(
    v: &Version,
    rule: RuleRef<'_>,
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    rel_est_card: &[u32],
    static_str_sets: &FxHashMap<usize, Vec<String>>,
    virtual_rels: &VirtualTapeRels,
    is_global_ext: &[bool],
    kind_sets_map: &FxHashMap<String, Vec<String>>,
    tape_schema: &mut TapeSchema,
    intern_const: &mut impl FnMut(&str) -> u32,
    rec_scc: Option<&FxHashSet<usize>>,
) -> Result<RulePlan, String> {
    let head_rel = rel_id_of[v.rel_name(rule.head().rel())];
    let slot_ty = infer_slot_types(v, rule, rels, rel_id_of);
    let body: Vec<Lit<'_>> = rule.body().map(|l| l.view()).collect();

    let mut reg_of: FxHashMap<Slot, u8> = FxHashMap::default();
    let mut assign = |s: Slot| -> Result<u8, String> {
        if let Some(&r) = reg_of.get(&s) {
            return Ok(r);
        }
        let r = u8::try_from(reg_of.len()).map_err(|_| "cone_vm: > 255 registers in rule".to_owned())?;
        reg_of.insert(s, r);
        Ok(r)
    };
    let mut tmp = FxHashSet::default();
    for t in rule.head().args() {
        collect_term_vars(t, &mut tmp);
    }
    for l in &body {
        match l {
            Lit::Atom(a) => {
                for t in a.args() { collect_term_vars(t, &mut tmp); }
            }
            Lit::Cmp { l, r, .. } => {
                collect_term_vars(*l, &mut tmp);
                collect_term_vars(*r, &mut tmp);
            }
            Lit::Nearest { n, a, .. } => {
                tmp.insert(*n);
                tmp.insert(*a);
            }
            Lit::Agg { var, op, over, atom } => {
                tmp.insert(*var);
                if let Some(o) = over { tmp.insert(*o); }
                if let Some(b) = op.bound() { tmp.insert(b); }
                if let AggRef::Join { by, .. } = op {
                    for s in *by { tmp.insert(s); }
                }
                for t in atom.args() { collect_term_vars(t, &mut tmp); }
            }
            Lit::Ast { .. } => {}
        }
    }
    let mut all_slots: Vec<Slot> = tmp.into_iter().collect();
    all_slots.sort_by_key(|s| s.0);
    for s in all_slots {
        assign(s)?;
    }
    let mut next_reg = reg_of.len() as u8;

    let mut head_vars: FxHashSet<Slot> = FxHashSet::default();
    for t in rule.head().args() {
        collect_term_vars(t, &mut head_vars);
    }
    let mut head_args = Vec::new();
    for t in rule.head().args() {
        let (e, _) = lower_term(v, t, &reg_of, &slot_ty, intern_const)?;
        head_args.push(e);
    }
    let head_fast: Option<Vec<RegOrConst>> = head_args
        .iter()
        .map(|e| match e {
            Expr::Reg(r) => Some(RegOrConst::Reg(*r)),
            Expr::ConstInt(i) => Some(RegOrConst::Const(*i)),
            Expr::ConstSym(s) => Some(RegOrConst::Const(i64::from(*s))),
            _ => None,
        })
        .collect();

    let ops = plan_body(v, &body, &head_vars, rels, rel_id_of, rel_est_card, static_str_sets, virtual_rels, is_global_ext, &reg_of, &slot_ty, kind_sets_map, tape_schema, intern_const, &mut next_reg, None)
        .map_err(|e| format!("{e} in rule: {}", v.show_rule(rule)))?;

    let mut delta_variants = Vec::new();
    if let Some(scc) = rec_scc {
        for (bi, l) in body.iter().enumerate() {
            if let Lit::Atom(a) = l
                && !a.neg()
                && let Some(&rid) = rel_id_of.get(v.rel_name(a.rel()))
                && scc.contains(&rid)
            {
                let d_ops = plan_body(v, &body, &head_vars, rels, rel_id_of, rel_est_card, static_str_sets, virtual_rels, is_global_ext, &reg_of, &slot_ty, kind_sets_map, tape_schema, intern_const, &mut next_reg, Some(bi))
                    .map_err(|e| format!("{e} in delta rule: {}", v.show_rule(rule)))?;
                delta_variants.push((rid, d_ops));
            }
        }
    }

    Ok(RulePlan { head_rel, head_args, head_fast, n_regs: next_reg as usize, ops, delta_variants })
}

struct FusedKindSet {
    node_slot: Slot,
    names: Vec<String>,
    has_ident: bool,
}

#[allow(clippy::too_many_arguments)]
fn plan_body(
    v: &Version,
    body: &[Lit<'_>],
    head_vars: &FxHashSet<Slot>,
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    rel_est_card: &[u32],
    static_str_sets: &FxHashMap<usize, Vec<String>>,
    virtual_rels: &VirtualTapeRels,
    is_global_ext: &[bool],
    reg_of: &FxHashMap<Slot, u8>,
    slot_ty: &FxHashMap<Slot, ColType>,
    kind_sets_map: &FxHashMap<String, Vec<String>>,
    tape_schema: &mut TapeSchema,
    intern_const: &mut impl FnMut(&str) -> u32,
    next_reg: &mut u8,
    delta_body_idx: Option<usize>,
) -> Result<Vec<Op>, String> {
    let mut bound: FxHashSet<Slot> = FxHashSet::default();
    let mut done = vec![false; body.len()];
    let mut ops: Vec<Op> = Vec::with_capacity(body.len());

    // Slots representing the current document's path (`doc(_, p, _)`): partial-key global probes keyed solely
    // by `p` (e.g. `py_names__asked_at(p, k)`, `py_names__reads_at(p, m)`) fan out 20-500x per file and must
    // schedule AFTER per-doc node relations and symbol-keyed probes.
    let mut doc_path_slots: FxHashSet<Slot> = FxHashSet::default();
    for l in body {
        if let Lit::Atom(a) = l
            && !a.neg()
            && v.rel_name(a.rel()) == "doc"
            && let Some(TermRef::Var(s)) = a.args().nth(1)
        {
            doc_path_slots.insert(s);
        }
    }

    // Fuse `kind($n, $k)` + `S($k)` (for static 1-col Sym set `S`) or `@equals($k, @set(...)) = 1` when `$k`
    // is NOT in the head and appears ONLY in those two literals -> O(1) `Op::CheckInKs` / `Op::ScanInKs`!
    let mut var_uses: FxHashMap<Slot, usize> = FxHashMap::default();
    for (i, l) in body.iter().enumerate() {
        if done[i] {
            continue;
        }
        let mut vs = FxHashSet::default();
        match l {
            Lit::Atom(a) => {
                for t in a.args() { collect_term_vars(t, &mut vs); }
            }
            Lit::Cmp { l, r, .. } => {
                collect_term_vars(*l, &mut vs);
                collect_term_vars(*r, &mut vs);
            }
            Lit::Nearest { n, a, .. } => {
                vs.insert(*n);
                vs.insert(*a);
            }
            Lit::Agg { var, op, over, atom } => {
                vs.insert(*var);
                if let Some(o) = over { vs.insert(*o); }
                if let Some(b) = op.bound() { vs.insert(b); }
                for t in atom.args() { collect_term_vars(t, &mut vs); }
            }
            Lit::Ast { .. } => {}
        }
        for s in vs {
            *var_uses.entry(s).or_insert(0) += 1;
        }
    }
    let mut fused_ks: Vec<FusedKindSet> = Vec::new();
    let mut fused_done: Vec<bool> = Vec::new();
    let empty_bound: FxHashSet<Slot> = FxHashSet::default();
    for ki in 0..body.len() {
        if done[ki] || delta_body_idx == Some(ki) {
            continue;
        }
        let Lit::Atom(ka) = &body[ki] else { continue };
        if ka.neg() || v.rel_name(ka.rel()) != "kind" {
            continue;
        }
        let kargs: Vec<TermRef<'_>> = ka.args().collect();
        if kargs.len() != 2 {
            continue;
        }
        let (Some(ns), Some(ks_slot)) = (kargs[0].var(), kargs[1].var()) else { continue };
        if ns == ks_slot || head_vars.contains(&ks_slot) || var_uses.get(&ks_slot).copied() != Some(2) {
            continue;
        }
        for si in 0..body.len() {
            if si == ki || done[si] || delta_body_idx == Some(si) {
                continue;
            }
            let matched_names: Option<Vec<String>> = match &body[si] {
                Lit::Atom(sa) if !sa.neg() => {
                    let sargs: Vec<TermRef<'_>> = sa.args().collect();
                    if sargs.len() == 1 && sargs[0].var() == Some(ks_slot) {
                        rel_id_of
                            .get(v.rel_name(sa.rel()))
                            .and_then(|rid| static_str_sets.get(rid))
                            .cloned()
                    } else {
                        None
                    }
                }
                Lit::Cmp { l, op: CmpOp::Eq, r } => is_bind_sym_set(v, *l, *r, &empty_bound)
                    .or_else(|| is_bind_sym_set(v, *r, *l, &empty_bound))
                    .and_then(|(s, vals)| (s == ks_slot).then(|| vals.into_iter().map(str::to_owned).collect())),
                _ => None,
            };
            if let Some(names) = matched_names {
                let has_ident = names.iter().any(|s| s == "identifier");
                done[ki] = true;
                done[si] = true;
                fused_ks.push(FusedKindSet { node_slot: ns, names, has_ident });
                fused_done.push(false);
                break;
            }
        }
    }

    if let Some(di) = delta_body_idx {
        emit_lit(v, &body[di], true, rels, rel_id_of, virtual_rels, reg_of, slot_ty, kind_sets_map, tape_schema, intern_const, next_reg, &mut bound, &mut ops)?;
        done[di] = true;
    }

    let remaining = |done: &[bool], fdone: &[bool]| {
        done.iter().filter(|&&d| !d).count() + fdone.iter().filter(|&&d| !d).count()
    };
    while remaining(&done, &fused_done) > 0 {
        let mut best_lit: Option<(u32, usize)> = None;
        for (i, l) in body.iter().enumerate() {
            if done[i] {
                continue;
            }
            if let Some(cost) = lit_cost(v, l, rels, rel_id_of, rel_est_card, virtual_rels, is_global_ext, &doc_path_slots, &bound)
                && best_lit.is_none_or(|(bc, _)| cost < bc)
            {
                best_lit = Some((cost, i));
            }
        }
        let cart_pen: u32 = if bound.is_empty() { 0 } else { 45 };
        let mut best_fused: Option<(u32, usize)> = None;
        for (fi, fk) in fused_ks.iter().enumerate() {
            if fused_done[fi] {
                continue;
            }
            let cost = if bound.contains(&fk.node_slot) {
                2
            } else {
                (if fk.has_ident { 45 } else { 38 }) + cart_pen
            };
            if best_fused.is_none_or(|(bc, _)| cost < bc) {
                best_fused = Some((cost, fi));
            }
        }
        match (best_lit, best_fused) {
            (Some((lc, li)), Some((fc, _))) if lc <= fc => {
                emit_lit(v, &body[li], false, rels, rel_id_of, virtual_rels, reg_of, slot_ty, kind_sets_map, tape_schema, intern_const, next_reg, &mut bound, &mut ops)?;
                done[li] = true;
            }
            (Some((_, li)), None) => {
                emit_lit(v, &body[li], false, rels, rel_id_of, virtual_rels, reg_of, slot_ty, kind_sets_map, tape_schema, intern_const, next_reg, &mut bound, &mut ops)?;
                done[li] = true;
            }
            (_, Some((_, fi))) => {
                let fk = &fused_ks[fi];
                if bound.contains(&fk.node_slot) {
                    let ks = tape_schema.intern_kind_set_in_only(fk.names.clone());
                    ops.push(Op::CheckInKs { node_reg: reg_of[&fk.node_slot], ks });
                } else {
                    bound.insert(fk.node_slot);
                    let mut kind_ids: Vec<u16> = fk.names.iter().map(|nm| tape_schema.intern_kind(nm)).collect();
                    kind_ids.sort_unstable();
                    kind_ids.dedup();
                    ops.push(Op::ScanInKs { kind_ids, node_reg: reg_of[&fk.node_slot] });
                }
                fused_done[fi] = true;
            }
            (None, None) => {
                return Err(format!("cone_vm: could not schedule remaining body literals (bound={})", bound.len()));
            }
        }
    }
    Ok(ops)
}

/// Recognizes `@equals($s, @set("a", "b", ...)) = 1` (or `@equals($s, "a") = 1`) when `$s` is unbound!
fn is_bind_sym_set<'a>(
    v: &'a Version,
    call_side: TermRef<'a>,
    one_side: TermRef<'a>,
    bound: &FxHashSet<Slot>,
) -> Option<(Slot, Vec<&'a str>)> {
    if !matches!(one_side, TermRef::Int(1)) {
        return None;
    }
    let TermRef::Call(f, args) = call_side else { return None };
    if v.text(f) != "equals" {
        return None;
    }
    let av: Vec<TermRef<'a>> = args.collect();
    if av.len() != 2 {
        return None;
    }
    let TermRef::Var(s) = av[0] else { return None };
    if bound.contains(&s) {
        return None;
    }
    match av[1] {
        TermRef::Str(a) => Some((s, vec![v.text(a)])),
        TermRef::Call(sf, sargs) if v.text(sf) == "set" => {
            let mut out = Vec::new();
            for sa in sargs {
                let TermRef::Str(a) = sa else { return None };
                out.push(v.text(a));
            }
            (!out.is_empty()).then_some((s, out))
        }
        _ => None,
    }
}

/// Variables required to evaluate `t` inside `cone_vm`: `@doc(_)` compiles to `Expr::DocOf` (`tape.doc_key`),
/// reading no registers, so document-level scope guards (`$d = @doc($n), !rr_scope_not($d)`) schedule before scans.
fn collect_eval_vars(v: &Version, t: TermRef<'_>, out: &mut FxHashSet<Slot>) {
    match t {
        TermRef::Var(s) => {
            out.insert(s);
        }
        TermRef::Call(f, args) => {
            let av: Vec<TermRef<'_>> = args.collect();
            if v.text(f) == "doc" && av.len() == 1 {
                return;
            }
            for a in av {
                collect_eval_vars(v, a, out);
            }
        }
        TermRef::Wild | TermRef::Int(_) | TermRef::Str(_) | TermRef::Branded(_) | TermRef::Top => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn lit_cost(
    v: &Version,
    l: &Lit<'_>,
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    rel_est_card: &[u32],
    virtual_rels: &VirtualTapeRels,
    is_global_ext: &[bool],
    doc_path_slots: &FxHashSet<Slot>,
    bound: &FxHashSet<Slot>,
) -> Option<u32> {
    let vars_bound = |t: TermRef<'_>| {
        let mut vs = FxHashSet::default();
        collect_eval_vars(v, t, &mut vs);
        vs.iter().all(|s| bound.contains(s))
    };
    let cart_pen: u32 = if bound.is_empty() { 0 } else { 45 };
    match l {
        Lit::Cmp { l, op, r } => {
            let lb = vars_bound(*l);
            let rb = vars_bound(*r);
            if lb && rb {
                return Some(0);
            }
            if *op == CmpOp::Eq {
                if let TermRef::Var(s) = *l && !bound.contains(&s) && rb {
                    return Some(1);
                }
                if let TermRef::Var(s) = *r && !bound.contains(&s) && lb {
                    return Some(1);
                }
                // `@equals($x, @set("a", "b", ...)) = 1` (or `1 = ...`) binds `$x` directly!
                if is_bind_sym_set(v, *l, *r, bound).is_some() || is_bind_sym_set(v, *r, *l, bound).is_some() {
                    return Some(3);
                }
                // Backward `$w = @cat($a, $b)` when `$w` is bound and `$a`/`$b` are vars/consts!
                if lb && matches!(*r, TermRef::Call(f, args) if v.text(f) == "cat" && args.count() == 2) {
                    return Some(10);
                }
                if rb && matches!(*l, TermRef::Call(f, args) if v.text(f) == "cat" && args.count() == 2) {
                    return Some(10);
                }
            }
            None
        }
        Lit::Nearest { n, a, .. } => {
            if bound.contains(n) { Some(2) } else if bound.contains(a) { Some(18) } else { Some(80 + cart_pen) }
        }
        Lit::Agg { op, over, atom, .. } => {
            let aname = v.rel_name(atom.rel());
            if let Some(b) = op.bound() && !bound.contains(&b) {
                return None;
            }
            if aname == "child" {
                let args: Vec<TermRef<'_>> = atom.args().collect();
                if args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s)) {
                    return Some(5);
                }
                return None;
            }
            let by_slots: Vec<Slot> = match op {
                AggRef::Join { by, .. } => by.collect(),
                _ => Vec::new(),
            };
            for t in atom.args() {
                match t {
                    TermRef::Wild | TermRef::Int(_) | TermRef::Str(_) => {}
                    TermRef::Var(s) if Some(s) == *over || by_slots.contains(&s) => {}
                    _ if vars_bound(t) => {}
                    _ => return None,
                }
            }
            Some(8)
        }
        Lit::Atom(a) => {
            let name = v.rel_name(a.rel());
            let args: Vec<TermRef<'_>> = a.args().collect();
            // Any `TermRef::Call` argument in a body atom must have all its vars bound before scheduling this atom!
            if args.iter().any(|t| matches!(t, TermRef::Call(_, _)) && !vars_bound(*t)) {
                return None;
            }
            if a.neg() {
                let all_b = args.iter().all(|t| matches!(t, TermRef::Wild) || vars_bound(*t));
                if !all_b {
                    return None;
                }
                return Some(if is_tape_pred(name) || matches!(name, "guest_of" | "host_node") { 3 } else { 4 });
            }
            match name {
                "kind" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let k_var_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b {
                        Some(2)
                    } else if let Some(TermRef::Str(ka)) = args.get(1) {
                        let base = if v.text(*ka) == "identifier" { 45 } else { 38 };
                        Some(base + cart_pen)
                    } else if k_var_b {
                        Some(42)
                    } else {
                        Some(92 + cart_pen)
                    }
                }
                "docof" => {
                    if args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s)) {
                        Some(2)
                    } else {
                        Some(88 + cart_pen)
                    }
                }
                "node_order" => args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s)).then_some(2),
                "text" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let s_b = args.get(1).is_some_and(|t| !matches!(t, TermRef::Wild) && vars_bound(*t));
                    if n_b { Some(6) } else if s_b { Some(85) } else { None }
                }
                "node_text" | "name" | "str" | "value" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    n_b.then_some(6)
                }
                "op_at" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let i_b = args.get(1).is_some_and(|t| !matches!(t, TermRef::Wild) && vars_bound(*t));
                    (n_b && i_b).then_some(6)
                }
                "node" => {
                    let k_var_b = args.get(2).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s)) {
                        Some(2)
                    } else if let Some(TermRef::Str(ka)) = args.get(2) {
                        let base = if v.text(*ka) == "identifier" { 45 } else { 38 };
                        Some(base + cart_pen)
                    } else if k_var_b {
                        Some(42)
                    } else {
                        Some(90 + cart_pen)
                    }
                }
                "field" => {
                    let p_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let c_b = args.get(2).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if c_b { Some(2) } else if p_b { Some(7) } else { Some(65 + cart_pen) }
                }
                "child" => {
                    let p_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let c_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if c_b { Some(2) } else if p_b { Some(8) } else { Some(80 + cart_pen) }
                }
                "tape" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let p_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b { Some(2) } else if p_b { Some(8) } else { Some(80 + cart_pen) }
                }
                "within" => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b && a_b { Some(2) } else if a_b { Some(12) } else if n_b { Some(18) } else { None }
                }
                "precedes" => {
                    let a_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let b_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    (a_b && b_b).then_some(2)
                }
                "split_dot" => {
                    let q_b = vars_bound(args[0]) && !matches!(args[0], TermRef::Wild);
                    let m_b = vars_bound(args[1]) && !matches!(args[1], TermRef::Wild);
                    let x_b = vars_bound(args[2]) && !matches!(args[2], TermRef::Wild);
                    if q_b || (m_b && x_b) { Some(5) } else { None }
                }
                _ if name.starts_with("rr_near_child_") => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let f_const = matches!(args.get(3), Some(TermRef::Str(_)));
                    if n_b { Some(2) } else if a_b { Some(if f_const { 10 } else { 18 }) } else { None }
                }
                _ if name.starts_with("rr_nearest_") => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b { Some(2) } else if a_b { Some(18) } else { Some(80 + cart_pen) }
                }
                _ if name.starts_with("rr_inside_") => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b { Some(14) } else if a_b { Some(18) } else { Some(84 + cart_pen) }
                }
                _ if name.starts_with("rr_has_") => {
                    let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                    if n_b && a_b { Some(2) } else if n_b { Some(16) } else if a_b { Some(18) } else { Some(86 + cart_pen) }
                }
                _ => {
                    let rid = *rel_id_of.get(name)?;
                    if virtual_rels.node_start.contains_key(&rid) {
                        let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                        return Some(if n_b { 2 } else { 90 + cart_pen });
                    }
                    if virtual_rels.node_span_cmp.contains_key(&rid) {
                        let both_b = args.len() == 2
                            && args[0].var().is_some_and(|s| bound.contains(&s))
                            && args[1].var().is_some_and(|s| bound.contains(&s));
                        return both_b.then_some(2);
                    }
                    if virtual_rels.is_or_within.contains_key(&rid) {
                        let n_b = args.first().and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                        let a_b = args.get(1).and_then(|t| t.var()).is_some_and(|s| bound.contains(&s));
                        return if n_b && a_b { Some(2) } else if a_b { Some(12) } else if n_b { Some(18) } else { None };
                    }
                    let bound_keys = args
                        .iter()
                        .filter(|t| matches!(t, TermRef::Int(_) | TermRef::Str(_) | TermRef::Call(_, _)) || matches!(t, TermRef::Var(s) if bound.contains(s)))
                        .count();
                    let col0_bound = args.first().is_some_and(|t| matches!(t, TermRef::Var(s) if bound.contains(s)));
                    if is_global_ext[rid] {
                        if bound_keys == args.len() && !args.is_empty() {
                            Some(6)
                        } else if bound_keys > 0 {
                            let mut has_bvar = false;
                            let mut all_doc_path = true;
                            for t in &args {
                                if let TermRef::Var(s) = t
                                    && bound.contains(s)
                                {
                                    has_bvar = true;
                                    if !doc_path_slots.contains(s) {
                                        all_doc_path = false;
                                    }
                                }
                            }
                            Some(if has_bvar && all_doc_path { 65 } else { 52 })
                        } else {
                            Some(120 + cart_pen)
                        }
                    } else if bound_keys == args.len() && !args.is_empty() {
                        Some(4)
                    } else if col0_bound && matches!(rels[rid].store_kind, StoreKind::NodeBits | StoreKind::NodeIndexed) {
                        Some(6)
                    } else if bound_keys > 0 {
                        Some(12)
                    } else if matches!(name, "doc" | "pkg" | "env" | "unpackaged" | "tape_error" | "guest_of" | "references_given" | "references_include" | "references_exclude" | "references_sibling" | "references_field") {
                        Some(15)
                    } else if matches!(name, "str" | "value" | "node_text") {
                        Some(42 + cart_pen)
                    } else {
                        Some(20 + rel_est_card[rid] / 3 + cart_pen)
                    }
                }
            }
        }
        Lit::Ast { .. } => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn hoist_call_to_reg(
    v: &Version,
    t: TermRef<'_>,
    reg_of: &FxHashMap<Slot, u8>,
    slot_ty: &FxHashMap<Slot, ColType>,
    intern_const: &mut impl FnMut(&str) -> u32,
    next_reg: &mut u8,
    ops: &mut Vec<Op>,
) -> Result<u8, String> {
    let dst = *next_reg;
    *next_reg = next_reg.checked_add(1).ok_or("cone_vm: > 255 registers after call hoist")?;
    let (expr, _) = lower_term(v, t, reg_of, slot_ty, intern_const)?;
    ops.push(Op::EvalBind { dst, expr });
    Ok(dst)
}

#[allow(clippy::too_many_arguments)]
fn emit_lit(
    v: &Version,
    l: &Lit<'_>,
    delta_only: bool,
    rels: &[RelMeta],
    rel_id_of: &FxHashMap<String, usize>,
    virtual_rels: &VirtualTapeRels,
    reg_of: &FxHashMap<Slot, u8>,
    slot_ty: &FxHashMap<Slot, ColType>,
    kind_sets_map: &FxHashMap<String, Vec<String>>,
    tape_schema: &mut TapeSchema,
    intern_const: &mut impl FnMut(&str) -> u32,
    next_reg: &mut u8,
    bound: &mut FxHashSet<Slot>,
    ops: &mut Vec<Op>,
) -> Result<(), String> {
    let make_bind = |t: TermRef<'_>,
                     bound: &mut FxHashSet<Slot>,
                     intern_const: &mut dyn FnMut(&str) -> u32,
                     next_reg: &mut u8,
                     ops: &mut Vec<Op>|
     -> Result<ColBind, String> {
        match t {
            TermRef::Wild => Ok(ColBind::Wild),
            TermRef::Int(n) => Ok(ColBind::Check(RegOrConst::Const(n))),
            TermRef::Str(a) => Ok(ColBind::Check(RegOrConst::Const(i64::from(intern_const(v.text(a)))))),
            TermRef::Var(s) => {
                let r = reg_of[&s];
                if bound.insert(s) {
                    Ok(ColBind::Bind(r))
                } else {
                    Ok(ColBind::Check(RegOrConst::Reg(r)))
                }
            }
            TermRef::Call(_, _) => {
                let r = hoist_call_to_reg(v, t, reg_of, slot_ty, &mut |s| intern_const(s), next_reg, ops)?;
                Ok(ColBind::Check(RegOrConst::Reg(r)))
            }
            TermRef::Branded(_) | TermRef::Top => Err("cone_vm: branded/top term in atom arg".into()),
        }
    };

    match l {
        Lit::Cmp { l, op, r } => {
            let mut lv = FxHashSet::default();
            let mut rv = FxHashSet::default();
            collect_eval_vars(v, *l, &mut lv);
            collect_eval_vars(v, *r, &mut rv);
            let lb = lv.iter().all(|s| bound.contains(s));
            let rb = rv.iter().all(|s| bound.contains(s));
            if *op == CmpOp::Eq {
                if let TermRef::Var(s) = *l && !bound.contains(&s) && rb {
                    let (expr, _) = lower_term(v, *r, reg_of, slot_ty, intern_const)?;
                    bound.insert(s);
                    ops.push(Op::EvalBind { dst: reg_of[&s], expr });
                    return Ok(());
                }
                if let TermRef::Var(s) = *r && !bound.contains(&s) && lb {
                    let (expr, _) = lower_term(v, *l, reg_of, slot_ty, intern_const)?;
                    bound.insert(s);
                    ops.push(Op::EvalBind { dst: reg_of[&s], expr });
                    return Ok(());
                }
                if let Some((s, strs)) = is_bind_sym_set(v, *l, *r, bound).or_else(|| is_bind_sym_set(v, *r, *l, bound)) {
                    let syms: Vec<u32> = strs.into_iter().map(&mut *intern_const).collect();
                    bound.insert(s);
                    ops.push(Op::BindSymSet { dst: reg_of[&s], syms });
                    return Ok(());
                }
                // Backward `$w = @cat($a, $b)` (or `@cat($a, $b) = $w`) when `$w` is bound and `$a`/`$b` unbound!
                let back_cat = if lb && !rb {
                    if let TermRef::Call(f, args) = *r && v.text(f) == "cat" {
                        let av: Vec<TermRef<'_>> = args.collect();
                        (av.len() == 2).then_some((*l, av[0], av[1]))
                    } else { None }
                } else if rb && !lb {
                    if let TermRef::Call(f, args) = *l && v.text(f) == "cat" {
                        let av: Vec<TermRef<'_>> = args.collect();
                        (av.len() == 2).then_some((*r, av[0], av[1]))
                    } else { None }
                } else {
                    None
                };
                if let Some((whole_t, a_t, b_t)) = back_cat {
                    let whole_src = match whole_t {
                        TermRef::Var(s) => RegOrConst::Reg(reg_of[&s]),
                        TermRef::Str(sa) => RegOrConst::Const(i64::from(intern_const(v.text(sa)))),
                        _ => {
                            let r = hoist_call_to_reg(v, whole_t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                            RegOrConst::Reg(r)
                        }
                    };
                    let a_bind = make_bind(a_t, bound, intern_const, next_reg, ops)?;
                    let b_bind = make_bind(b_t, bound, intern_const, next_reg, ops)?;
                    ops.push(Op::DotSplit { whole_src, a_bind, b_bind });
                    return Ok(());
                }
            }
            let (le, lt) = lower_term(v, *l, reg_of, slot_ty, intern_const)?;
            let (re, rt) = lower_term(v, *r, reg_of, slot_ty, intern_const)?;
            let ty = if lt == ColType::Sym && rt == ColType::Sym { ColType::Sym } else { ColType::Int };
            ops.push(Op::Cmp { l: le, op: *op, r: re, ty });
            Ok(())
        }
        Lit::Nearest { n, a, kindset } => {
            let names = kind_sets_map[v.text(*kindset)].clone();
            let ks = tape_schema.intern_kind_set(names, false);
            if bound.contains(n) {
                let anc_bind = make_bind(TermRef::Var(*a), bound, intern_const, next_reg, ops)?;
                ops.push(Op::Nearest { node_reg: reg_of[n], ks, anc_bind, neg: false });
            } else if bound.contains(a) {
                bound.insert(*n);
                ops.push(Op::NearestFromAnc { anc_reg: reg_of[a], ks, node_reg: reg_of[n] });
            } else {
                bound.insert(*n);
                let anc_bind = make_bind(TermRef::Var(*a), bound, intern_const, next_reg, ops)?;
                ops.push(Op::ScanNearest { ks, node_reg: reg_of[n], anc_bind });
            }
            Ok(())
        }
        Lit::Agg { var, op, over, atom } => {
            let aname = v.rel_name(atom.rel());
            let args: Vec<TermRef<'_>> = atom.args().collect();
            let out_reg = reg_of[var];
            let bind_out = bound.insert(*var);
            if aname == "child" {
                let p_slot = args[0].var().ok_or("cone_vm: Agg child needs bound parent")?;
                let idx_check = match args.get(2) {
                    Some(TermRef::Int(n)) => Some(RegOrConst::Const(*n)),
                    Some(TermRef::Var(s)) if bound.contains(s) => Some(RegOrConst::Reg(reg_of[s])),
                    _ => None,
                };
                ops.push(Op::AggChildCount { parent_reg: reg_of[&p_slot], idx_check, out_reg, bind_out });
                return Ok(());
            }
            let rid = rel_id_of.get(aname).copied().ok_or_else(|| format!("cone_vm: missing agg rel {aname}"))?;
            if let AggRef::Join { by, sep } = op {
                let by_slots: Vec<Slot> = by.collect();
                let mut key_cols = Vec::new();
                let mut group_srcs = Vec::new();
                let mut const_filters = Vec::new();
                let mut eq_filters = Vec::new();
                let mut x_col: Option<(u8, bool)> = None;
                let mut by_slot_col: FxHashMap<Slot, (u8, bool)> = FxHashMap::default();
                let mut seen_var_col: FxHashMap<Slot, u8> = FxHashMap::default();
                for (ci, &t) in args.iter().enumerate() {
                    let c8 = ci as u8;
                    let is_sym = rels[rid].cols.get(ci).copied() == Some(ColType::Sym);
                    match t {
                        TermRef::Wild => {}
                        TermRef::Int(n) => const_filters.push((c8, n)),
                        TermRef::Str(a) => const_filters.push((c8, i64::from(intern_const(v.text(a))))),
                        TermRef::Var(s) if Some(s) == *over => {
                            x_col = Some((c8, is_sym));
                        }
                        TermRef::Var(s) if by_slots.contains(&s) => {
                            if let Some(&(prev_c, _)) = by_slot_col.get(&s) {
                                eq_filters.push((prev_c, c8));
                            } else {
                                by_slot_col.insert(s, (c8, is_sym));
                            }
                        }
                        TermRef::Var(s) => {
                            if let Some(&prev_c) = seen_var_col.get(&s) {
                                eq_filters.push((prev_c, c8));
                            } else {
                                seen_var_col.insert(s, c8);
                                key_cols.push(c8);
                                group_srcs.push(RegOrConst::Reg(reg_of[&s]));
                            }
                        }
                        TermRef::Call(_, _) => {
                            let r = hoist_call_to_reg(v, t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                            key_cols.push(c8);
                            group_srcs.push(RegOrConst::Reg(r));
                        }
                        TermRef::Branded(_) | TermRef::Top => return Err("cone_vm: unsupported agg atom arg".into()),
                    }
                }
                let x_col = x_col.ok_or("cone_vm: AggRef::Join missing over column")?;
                let mut by_cols = Vec::with_capacity(by_slots.len());
                for bs in &by_slots {
                    if let Some(&bc) = by_slot_col.get(bs) {
                        by_cols.push(bc);
                    } else if Some(*bs) == *over {
                        by_cols.push(x_col);
                    } else {
                        return Err("cone_vm: AggRef::Join missing by column".into());
                    }
                }
                let sep_sym = intern_const(v.text(*sep));
                ops.push(Op::AggStrJoin {
                    rel_id: rid,
                    key_cols,
                    group_srcs,
                    const_filters,
                    eq_filters,
                    x_col,
                    by_cols,
                    sep_sym,
                    out_reg,
                    bind_out,
                });
                return Ok(());
            }
            let mut group_cols = Vec::new();
            let mut group_srcs = Vec::new();
            let mut const_filters = Vec::new();
            let mut eq_filters = Vec::new();
            let mut target_col = u8::MAX;
            let mut seen_var_col: FxHashMap<Slot, u8> = FxHashMap::default();
            for (ci, &t) in args.iter().enumerate() {
                let c8 = ci as u8;
                match t {
                    TermRef::Wild => {}
                    TermRef::Int(n) => const_filters.push((c8, n)),
                    TermRef::Str(a) => const_filters.push((c8, i64::from(intern_const(v.text(a))))),
                    TermRef::Var(s) if Some(s) == *over => {
                        target_col = c8;
                    }
                    TermRef::Var(s) => {
                        if let Some(&prev_c) = seen_var_col.get(&s) {
                            eq_filters.push((prev_c, c8));
                        } else {
                            seen_var_col.insert(s, c8);
                            group_cols.push(c8);
                            group_srcs.push(RegOrConst::Reg(reg_of[&s]));
                        }
                    }
                    TermRef::Call(_, _) => {
                        let r = hoist_call_to_reg(v, t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                        group_cols.push(c8);
                        group_srcs.push(RegOrConst::Reg(r));
                    }
                    TermRef::Branded(_) | TermRef::Top => return Err("cone_vm: unsupported agg atom arg".into()),
                }
            }
            let (kind, bounded) = match op {
                AggRef::Count => (0, None),
                AggRef::Min => (1, None),
                AggRef::Max => (2, None),
                AggRef::Sum => (3, None),
                AggRef::Bounded { max, bound: bslot, strict } => {
                    (4, Some((*max, RegOrConst::Reg(reg_of[bslot]), *strict)))
                }
                _ => return Err("cone_vm: unsupported agg op".into()),
            };
            let index_key = AggIndexKey { group_cols, target_col, const_filters, eq_filters, kind };
            ops.push(Op::AggRel { rel_id: rid, index_key, group_srcs, bounded, out_reg, bind_out });
            Ok(())
        }
        Lit::Atom(a) => {
            let name = v.rel_name(a.rel());
            let args: Vec<TermRef<'_>> = a.args().collect();
            if a.neg() {
                if let Some(&rid) = rel_id_of.get(name)
                    && let Some(&spec) = virtual_rels.node_span_cmp.get(&rid)
                    && args.len() == 2
                    && let (Some(sa), Some(sb)) = (args[0].var(), args[1].var())
                {
                    ops.push(Op::NodeSpanCmp {
                        a_reg: reg_of[&sa],
                        a_end: spec.a_end,
                        op: spec.op,
                        b_reg: reg_of[&sb],
                        b_end: spec.b_end,
                        neg: true,
                        max_doc_lt: spec.max_doc_lt,
                        require_host: spec.require_host,
                        scope_not_rel: spec.scope_not_rel,
                    });
                    return Ok(());
                }
                if let Some(&rid) = rel_id_of.get(name)
                    && let Some(&spec) = virtual_rels.is_or_within.get(&rid)
                    && args.len() == 2
                    && let (Some(sn), Some(sa)) = (args[0].var(), args[1].var())
                {
                    ops.push(Op::CheckIsOrWithin {
                        node_reg: reg_of[&sn],
                        anc_reg: reg_of[&sa],
                        neg: true,
                        max_doc_lt: spec.max_doc_lt,
                        require_host: spec.require_host,
                        scope_not_rel: spec.scope_not_rel,
                    });
                    return Ok(());
                }
                return emit_neg_atom(v, name, &args, rel_id_of, reg_of, slot_ty, kind_sets_map, tape_schema, intern_const, next_reg, ops);
            }
            match name {
                "kind" => {
                    let n_slot = args[0].var().ok_or("cone_vm: kind arg0 not var")?;
                    let n_reg = reg_of[&n_slot];
                    if bound.contains(&n_slot) {
                        if let TermRef::Str(ka) = args[1] {
                            let kid = tape_schema.intern_kind(v.text(ka));
                            ops.push(Op::CheckKind { node_reg: n_reg, kind_id: kid, neg: false });
                        } else {
                            tape_schema.reads_kind_var = true;
                            let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                            ops.push(Op::ReadKindSym { node_reg: n_reg, sym_bind });
                        }
                    } else if let TermRef::Str(ka) = args[1] {
                        let kid = tape_schema.intern_kind(v.text(ka));
                        bound.insert(n_slot);
                        ops.push(Op::ScanKind { kind_id: kid, node_reg: n_reg });
                    } else if let TermRef::Var(ks) = args[1] && bound.contains(&ks) {
                        tape_schema.reads_kind_var = true;
                        bound.insert(n_slot);
                        ops.push(Op::ScanKindVar { kind_reg: reg_of[&ks], node_reg: n_reg });
                    } else {
                        tape_schema.reads_kind_var = true;
                        bound.insert(n_slot);
                        let kind_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanAllNodes {
                            doc_bind: ColBind::Wild,
                            node_reg: Some(n_reg),
                            kind_bind,
                            start_bind: ColBind::Wild,
                            stop_bind: ColBind::Wild,
                        });
                    }
                    Ok(())
                }
                "docof" => {
                    let n_slot = args[0].var();
                    if let Some(ns) = n_slot && !bound.contains(&ns) {
                        bound.insert(ns);
                        let doc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanAllNodes {
                            doc_bind,
                            node_reg: Some(reg_of[&ns]),
                            kind_bind: ColBind::Wild,
                            start_bind: ColBind::Wild,
                            stop_bind: ColBind::Wild,
                        });
                    } else {
                        let doc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::DocOfNode { doc_bind });
                    }
                    Ok(())
                }
                "node_order" => {
                    let n_slot = args[0].var().ok_or("cone_vm: node_order arg0 not var")?;
                    let ord_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::NodeOrder { node_reg: reg_of[&n_slot], ord_bind });
                    Ok(())
                }
                "text" => {
                    let n_slot = args[0].var().ok_or("cone_vm: text arg0 not var")?;
                    if bound.contains(&n_slot) {
                        let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::TextOfNode { node_reg: reg_of[&n_slot], sym_bind });
                    } else {
                        let sym_src = match args[1] {
                            TermRef::Str(sa) => RegOrConst::Const(i64::from(intern_const(v.text(sa)))),
                            TermRef::Var(s) => RegOrConst::Reg(reg_of[&s]),
                            TermRef::Call(_, _) => {
                                let r = hoist_call_to_reg(v, args[1], reg_of, slot_ty, intern_const, next_reg, ops)?;
                                RegOrConst::Reg(r)
                            }
                            _ => return Err("cone_vm: text scan without bound text".into()),
                        };
                        bound.insert(n_slot);
                        ops.push(Op::ScanText { node_reg: reg_of[&n_slot], sym_src });
                    }
                    Ok(())
                }
                "node_text" => {
                    let n_slot = args[0].var().ok_or("cone_vm: node_text arg0 not var")?;
                    if !bound.contains(&n_slot) {
                        return Err("cone_vm: node_text arg0 unbound".into());
                    }
                    let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::TextOfNode { node_reg: reg_of[&n_slot], sym_bind });
                    Ok(())
                }
                "name" => {
                    let n_slot = args[0].var().ok_or("cone_vm: name arg0 not var")?;
                    if !bound.contains(&n_slot) {
                        return Err("cone_vm: name arg0 unbound".into());
                    }
                    let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::NameOfNode { node_reg: reg_of[&n_slot], sym_bind });
                    Ok(())
                }
                "str" => {
                    let n_slot = args[0].var().ok_or("cone_vm: str arg0 not var")?;
                    if !bound.contains(&n_slot) {
                        return Err("cone_vm: str arg0 unbound".into());
                    }
                    let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::StrOfNode { node_reg: reg_of[&n_slot], sym_bind });
                    Ok(())
                }
                "value" => {
                    let n_slot = args[0].var().ok_or("cone_vm: value arg0 not var")?;
                    if !bound.contains(&n_slot) {
                        return Err("cone_vm: value arg0 unbound".into());
                    }
                    let sym_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::ValueOfNode { node_reg: reg_of[&n_slot], sym_bind });
                    Ok(())
                }
                "op_at" => {
                    let n_slot = args[0].var().ok_or("cone_vm: op_at arg0 not var")?;
                    if !bound.contains(&n_slot) {
                        return Err("cone_vm: op_at arg0 unbound".into());
                    }
                    let idx_src = match args[1] {
                        TermRef::Int(k) => RegOrConst::Const(k),
                        TermRef::Var(s) => RegOrConst::Reg(reg_of[&s]),
                        TermRef::Call(_, _) => {
                            let r = hoist_call_to_reg(v, args[1], reg_of, slot_ty, intern_const, next_reg, ops)?;
                            RegOrConst::Reg(r)
                        }
                        _ => return Err("cone_vm: op_at arg1 unbound".into()),
                    };
                    let sym_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::OpAtOfNode { node_reg: reg_of[&n_slot], idx_src, sym_bind });
                    Ok(())
                }
                "node" => {
                    let n_slot = args[1].var();
                    if let Some(ns) = n_slot && bound.contains(&ns) {
                        let kind_bind = if let TermRef::Str(ka) = args[2] {
                            let kid = tape_schema.intern_kind(v.text(ka));
                            ops.push(Op::CheckKind { node_reg: reg_of[&ns], kind_id: kid, neg: false });
                            ColBind::Wild
                        } else {
                            if !matches!(args[2], TermRef::Wild) {
                                tape_schema.reads_kind_var = true;
                            }
                            make_bind(args[2], bound, intern_const, next_reg, ops)?
                        };
                        let doc_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let start_bind = make_bind(args[3], bound, intern_const, next_reg, ops)?;
                        let stop_bind = make_bind(args[4], bound, intern_const, next_reg, ops)?;
                        if !matches!((doc_bind, kind_bind, start_bind, stop_bind), (ColBind::Wild, ColBind::Wild, ColBind::Wild, ColBind::Wild)) {
                            ops.push(Op::ReadNode { node_reg: reg_of[&ns], doc_bind, kind_bind, start_bind, stop_bind });
                        }
                    } else if let Some(ns) = n_slot && let TermRef::Str(ka) = args[2] {
                        let kid = tape_schema.intern_kind(v.text(ka));
                        bound.insert(ns);
                        ops.push(Op::ScanKind { kind_id: kid, node_reg: reg_of[&ns] });
                        let doc_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let start_bind = make_bind(args[3], bound, intern_const, next_reg, ops)?;
                        let stop_bind = make_bind(args[4], bound, intern_const, next_reg, ops)?;
                        if !matches!((doc_bind, start_bind, stop_bind), (ColBind::Wild, ColBind::Wild, ColBind::Wild)) {
                            ops.push(Op::ReadNode { node_reg: reg_of[&ns], doc_bind, kind_bind: ColBind::Wild, start_bind, stop_bind });
                        }
                    } else if let Some(ns) = n_slot && let TermRef::Var(ks) = args[2] && bound.contains(&ks) {
                        tape_schema.reads_kind_var = true;
                        bound.insert(ns);
                        ops.push(Op::ScanKindVar { kind_reg: reg_of[&ks], node_reg: reg_of[&ns] });
                        let doc_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let start_bind = make_bind(args[3], bound, intern_const, next_reg, ops)?;
                        let stop_bind = make_bind(args[4], bound, intern_const, next_reg, ops)?;
                        if !matches!((doc_bind, start_bind, stop_bind), (ColBind::Wild, ColBind::Wild, ColBind::Wild)) {
                            ops.push(Op::ReadNode { node_reg: reg_of[&ns], doc_bind, kind_bind: ColBind::Wild, start_bind, stop_bind });
                        }
                    } else if n_slot.is_none()
                        && matches!(args[2], TermRef::Wild)
                        && matches!(args[3], TermRef::Wild)
                        && matches!(args[4], TermRef::Wild)
                    {
                        // `node($d, _, _, _, _)`: just binds/checks `tape.doc_key` once (since `tape.n > 0`)!
                        let doc_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::DocOfNode { doc_bind });
                    } else {
                        let node_reg = n_slot.map(|ns| {
                            bound.insert(ns);
                            reg_of[&ns]
                        });
                        if !matches!(args[2], TermRef::Wild) {
                            tape_schema.reads_kind_var = true;
                        }
                        let doc_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let kind_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        let start_bind = make_bind(args[3], bound, intern_const, next_reg, ops)?;
                        let stop_bind = make_bind(args[4], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanAllNodes { doc_bind, node_reg, kind_bind, start_bind, stop_bind });
                    }
                    Ok(())
                }
                "field" => {
                    let (field_id, field_bind) = match args[1] {
                        TermRef::Str(fa) => (Some(tape_schema.intern_field(v.text(fa))), ColBind::Wild),
                        other => {
                            if !matches!(other, TermRef::Wild) {
                                tape_schema.reads_field_var = true;
                            }
                            (None, make_bind(other, bound, intern_const, next_reg, ops)?)
                        }
                    };
                    if let Some(cs) = args[2].var() && bound.contains(&cs) {
                        let parent_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::FieldFromChild { child_reg: reg_of[&cs], field_id, field_bind, parent_bind });
                    } else if let Some(ps) = args[0].var() && bound.contains(&ps) {
                        let child_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::FieldFromParent { parent_reg: reg_of[&ps], field_id, field_bind, child_bind });
                    } else {
                        let parent_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let child_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanField { field_id, field_bind, parent_bind, child_bind });
                    }
                    Ok(())
                }
                "child" => {
                    if let Some(cs) = args[1].var() && bound.contains(&cs) {
                        let parent_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let idx_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ChildFromChild { child_reg: reg_of[&cs], parent_bind, idx_bind });
                    } else if let Some(ps) = args[0].var() && bound.contains(&ps) {
                        let child_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        let idx_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ChildFromParent { parent_reg: reg_of[&ps], child_bind, idx_bind });
                    } else {
                        let parent_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let child_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        let idx_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanChild { parent_bind, child_bind, idx_bind });
                    }
                    Ok(())
                }
                "tape" => {
                    if let Some(ns) = args[0].var() && bound.contains(&ns) {
                        let parent_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::TapeFromNode { node_reg: reg_of[&ns], parent_bind });
                    } else if let Some(ps) = args[1].var() && bound.contains(&ps) {
                        let node_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::TapeFromParent { parent_reg: reg_of[&ps], node_bind });
                    } else {
                        let node_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                        let parent_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                        ops.push(Op::ScanTape { node_bind, parent_bind });
                    }
                    Ok(())
                }
                "within" => {
                    let ns = args[0].var().ok_or("cone_vm: within arg0 not var")?;
                    let as_ = args[1].var().ok_or("cone_vm: within arg1 not var")?;
                    let (nb, ab) = (bound.contains(&ns), bound.contains(&as_));
                    if nb && ab {
                        ops.push(Op::CheckWithin { node_reg: reg_of[&ns], anc_reg: reg_of[&as_], neg: false });
                    } else if nb {
                        bound.insert(as_);
                        ops.push(Op::WithinAncestors { node_reg: reg_of[&ns], anc_reg: reg_of[&as_] });
                    } else {
                        bound.insert(ns);
                        ops.push(Op::WithinDescendants { anc_reg: reg_of[&as_], node_reg: reg_of[&ns] });
                    }
                    Ok(())
                }
                "precedes" => {
                    let a0 = args[0].var().ok_or("cone_vm: precedes arg0")?;
                    let a1 = args[1].var().ok_or("cone_vm: precedes arg1")?;
                    ops.push(Op::CheckPrecedes { a_reg: reg_of[&a0], b_reg: reg_of[&a1], neg: false });
                    Ok(())
                }
                "split_dot" => {
                    let q_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                    let m_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                    let x_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                    ops.push(Op::SplitDot { q_bind, m_bind, x_bind, neg: false });
                    Ok(())
                }
                _ if is_transduced_ks_pred(name) => {
                    let (prefix, ks_name) = resolve_transduced_ks(name, kind_sets_map).ok_or("cone_vm: unknown kindset")?;
                    let names = kind_sets_map[ks_name].clone();
                    match prefix {
                        "rr_near_child_" => {
                            let ks = tape_schema.intern_kind_set(names, true);
                            let ns = args[0].var().ok_or("cone_vm: rr_near_child arg0")?;
                            let (field_id, field_bind) = match args[3] {
                                TermRef::Str(fa) => (Some(tape_schema.intern_field(v.text(fa))), ColBind::Wild),
                                other => {
                                    if !matches!(other, TermRef::Wild) {
                                        tape_schema.reads_field_var = true;
                                    }
                                    (None, make_bind(other, bound, intern_const, next_reg, ops)?)
                                }
                            };
                            if bound.contains(&ns) {
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                let child_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::NearChild { node_reg: reg_of[&ns], ks, anc_bind, child_bind, field_id, field_bind, neg: false });
                            } else {
                                let as_ = args[1].var().ok_or("cone_vm: rr_near_child reversed arg1")?;
                                bound.insert(ns);
                                let child_bind = make_bind(args[2], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::NearChildFromAnc { anc_reg: reg_of[&as_], ks, node_reg: reg_of[&ns], child_bind, field_id, field_bind });
                            }
                        }
                        "rr_nearest_" => {
                            let ks = tape_schema.intern_kind_set(names, false);
                            let ns = args[0].var().ok_or("cone_vm: rr_nearest arg0")?;
                            if bound.contains(&ns) {
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::Nearest { node_reg: reg_of[&ns], ks, anc_bind, neg: false });
                            } else if let Some(as_) = args[1].var().filter(|s| bound.contains(s)) {
                                bound.insert(ns);
                                ops.push(Op::NearestFromAnc { anc_reg: reg_of[&as_], ks, node_reg: reg_of[&ns] });
                            } else {
                                bound.insert(ns);
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::ScanNearest { ks, node_reg: reg_of[&ns], anc_bind });
                            }
                        }
                        "rr_inside_" => {
                            let ks = tape_schema.intern_kind_set(names, false);
                            let ns = args[0].var().ok_or("cone_vm: rr_inside arg0")?;
                            if bound.contains(&ns) {
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::InsideKs { node_reg: reg_of[&ns], ks, anc_bind, neg: false });
                            } else if let Some(as_) = args[1].var().filter(|s| bound.contains(s)) {
                                bound.insert(ns);
                                ops.push(Op::InsideKsFromAnc { anc_reg: reg_of[&as_], ks, node_reg: reg_of[&ns] });
                            } else {
                                bound.insert(ns);
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::ScanInsideKs { ks, node_reg: reg_of[&ns], anc_bind });
                            }
                        }
                        "rr_has_" => {
                            // `rr_has_<ks>(n, a)`: `n` (descendant in `ks`), `a` (ancestor) — only uses `in_ks`, never `near_ks`!
                            let ks = tape_schema.intern_kind_set_in_only(names);
                            let nb = args[0].var().is_some_and(|s| bound.contains(&s));
                            let ab = args[1].var().is_some_and(|s| bound.contains(&s));
                            if nb {
                                let ns = args[0].var().unwrap();
                                let other_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::HasKs { node_reg: Some(reg_of[&ns]), anc_reg: None, ks, other_bind, neg: false });
                            } else if ab {
                                let as_ = args[1].var().unwrap();
                                let other_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::HasKs { node_reg: None, anc_reg: Some(reg_of[&as_]), ks, other_bind, neg: false });
                            } else {
                                let node_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                                let anc_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                                ops.push(Op::ScanHasKs { ks, node_bind, anc_bind });
                            }
                        }
                        _ => unreachable!(),
                    }
                    Ok(())
                }
                _ => {
                    let rid = rel_id_of.get(name).copied().ok_or_else(|| format!("cone_vm: missing rel {name}"))?;
                    if let Some(&guard) = virtual_rels.node_start.get(&rid) && args.len() == 2 {
                        if let Some(ns) = args[0].var() && bound.contains(&ns) {
                            let start_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                            ops.push(Op::NodeStart {
                                node_reg: reg_of[&ns],
                                start_bind,
                                is_end: guard.is_end,
                                max_doc_lt: guard.max_doc_lt,
                                require_host: guard.require_host,
                                scope_not_rel: guard.scope_not_rel,
                            });
                        } else {
                            let node_bind = make_bind(args[0], bound, intern_const, next_reg, ops)?;
                            let start_bind = make_bind(args[1], bound, intern_const, next_reg, ops)?;
                            ops.push(Op::ScanNodeStart {
                                node_bind,
                                start_bind,
                                is_end: guard.is_end,
                                max_doc_lt: guard.max_doc_lt,
                                require_host: guard.require_host,
                                scope_not_rel: guard.scope_not_rel,
                            });
                        }
                        return Ok(());
                    }
                    if let Some(&spec) = virtual_rels.node_span_cmp.get(&rid) && args.len() == 2 {
                        let sa = args[0].var().ok_or("cone_vm: node_span_cmp arg0 not var")?;
                        let sb = args[1].var().ok_or("cone_vm: node_span_cmp arg1 not var")?;
                        ops.push(Op::NodeSpanCmp {
                            a_reg: reg_of[&sa],
                            a_end: spec.a_end,
                            op: spec.op,
                            b_reg: reg_of[&sb],
                            b_end: spec.b_end,
                            neg: false,
                            max_doc_lt: spec.max_doc_lt,
                            require_host: spec.require_host,
                            scope_not_rel: spec.scope_not_rel,
                        });
                        return Ok(());
                    }
                    if let Some(&spec) = virtual_rels.is_or_within.get(&rid) && args.len() == 2 {
                        let ns = args[0].var().ok_or("cone_vm: is_or_within arg0 not var")?;
                        let as_ = args[1].var().ok_or("cone_vm: is_or_within arg1 not var")?;
                        if bound.contains(&ns) && bound.contains(&as_) {
                            ops.push(Op::CheckIsOrWithin {
                                node_reg: reg_of[&ns],
                                anc_reg: reg_of[&as_],
                                neg: false,
                                max_doc_lt: spec.max_doc_lt,
                                require_host: spec.require_host,
                                scope_not_rel: spec.scope_not_rel,
                            });
                        } else if bound.contains(&ns) {
                            ops.push(Op::IsOrWithinAncestors {
                                node_reg: reg_of[&ns],
                                anc_reg: reg_of[&as_],
                                max_doc_lt: spec.max_doc_lt,
                                require_host: spec.require_host,
                                scope_not_rel: spec.scope_not_rel,
                            });
                            bound.insert(as_);
                        } else {
                            ops.push(Op::IsOrWithinDescendants {
                                anc_reg: reg_of[&as_],
                                node_reg: reg_of[&ns],
                                max_doc_lt: spec.max_doc_lt,
                                require_host: spec.require_host,
                                scope_not_rel: spec.scope_not_rel,
                            });
                            bound.insert(ns);
                        }
                        return Ok(());
                    }
                    let mut key_cols = Vec::new();
                    let mut key_srcs = Vec::new();
                    let mut cols = Vec::with_capacity(args.len());
                    let mut eq_checks = Vec::new();
                    let mut newly_bound: FxHashMap<Slot, u8> = FxHashMap::default();
                    for (ci, &t) in args.iter().enumerate() {
                        let c8 = ci as u8;
                        match t {
                            TermRef::Wild => cols.push(ColBind::Wild),
                            TermRef::Int(n) => {
                                key_cols.push(c8);
                                key_srcs.push(RegOrConst::Const(n));
                                cols.push(ColBind::Key(RegOrConst::Const(n)));
                            }
                            TermRef::Str(sa) => {
                                let id = i64::from(intern_const(v.text(sa)));
                                key_cols.push(c8);
                                key_srcs.push(RegOrConst::Const(id));
                                cols.push(ColBind::Key(RegOrConst::Const(id)));
                            }
                            TermRef::Var(s) => {
                                let r = reg_of[&s];
                                if bound.contains(&s) {
                                    key_cols.push(c8);
                                    key_srcs.push(RegOrConst::Reg(r));
                                    cols.push(ColBind::Key(RegOrConst::Reg(r)));
                                } else if let Some(&prev_c) = newly_bound.get(&s) {
                                    eq_checks.push((prev_c, c8));
                                    cols.push(ColBind::Wild);
                                } else {
                                    newly_bound.insert(s, c8);
                                    cols.push(ColBind::Bind(r));
                                }
                            }
                            TermRef::Call(_, _) => {
                                let r = hoist_call_to_reg(v, t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                                key_cols.push(c8);
                                key_srcs.push(RegOrConst::Reg(r));
                                cols.push(ColBind::Key(RegOrConst::Reg(r)));
                            }
                            TermRef::Branded(_) | TermRef::Top => return Err("cone_vm: branded/top term in positive rel atom".into()),
                        }
                    }
                    for s in newly_bound.into_keys() {
                        bound.insert(s);
                    }
                    if key_cols.is_empty() {
                        ops.push(Op::ScanRel { rel_id: rid, delta_only, cols, eq_checks });
                    } else {
                        ops.push(Op::ProbeRel { rel_id: rid, delta_only, key_cols, key_srcs, cols, eq_checks });
                    }
                    Ok(())
                }
            }
        }
        Lit::Ast { .. } => Err("cone_vm: Lit::Ast unsupported".into()),
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_neg_atom(
    v: &Version,
    name: &str,
    args: &[TermRef<'_>],
    rel_id_of: &FxHashMap<String, usize>,
    reg_of: &FxHashMap<Slot, u8>,
    slot_ty: &FxHashMap<Slot, ColType>,
    kind_sets_map: &FxHashMap<String, Vec<String>>,
    tape_schema: &mut TapeSchema,
    intern_const: &mut impl FnMut(&str) -> u32,
    next_reg: &mut u8,
    ops: &mut Vec<Op>,
) -> Result<(), String> {
    match name {
        "kind" => {
            let n_reg = reg_of[&args[0].var().ok_or("cone_vm: neg kind arg0")?];
            let TermRef::Str(ka) = args[1] else { return Err("cone_vm: neg kind non-const".into()) };
            let kid = tape_schema.intern_kind(v.text(ka));
            ops.push(Op::CheckKind { node_reg: n_reg, kind_id: kid, neg: true });
            Ok(())
        }
        "field" => {
            let parent_reg = args[0].var().map(|s| reg_of[&s]);
            let child_reg = args[2].var().map(|s| reg_of[&s]);
            let (field_id, field_check) = match args[1] {
                TermRef::Str(fa) => (Some(tape_schema.intern_field(v.text(fa))), None),
                TermRef::Var(s) => {
                    tape_schema.reads_field_var = true;
                    (None, Some(RegOrConst::Reg(reg_of[&s])))
                }
                _ => (None, None),
            };
            ops.push(Op::AntiField { parent_reg, child_reg, field_id, field_check });
            Ok(())
        }
        "child" => {
            let parent_reg = args[0].var().map(|s| reg_of[&s]);
            let child_reg = args[1].var().map(|s| reg_of[&s]);
            let idx_check = match args[2] {
                TermRef::Int(n) => Some(RegOrConst::Const(n)),
                TermRef::Var(s) => Some(RegOrConst::Reg(reg_of[&s])),
                _ => None,
            };
            ops.push(Op::AntiChild { parent_reg, child_reg, idx_check });
            Ok(())
        }
        "within" => {
            let nr = reg_of[&args[0].var().ok_or("cone_vm: neg within arg0")?];
            let ar = reg_of[&args[1].var().ok_or("cone_vm: neg within arg1")?];
            ops.push(Op::CheckWithin { node_reg: nr, anc_reg: ar, neg: true });
            Ok(())
        }
        "precedes" => {
            let a = reg_of[&args[0].var().ok_or("cone_vm: neg precedes arg0")?];
            let b = reg_of[&args[1].var().ok_or("cone_vm: neg precedes arg1")?];
            ops.push(Op::CheckPrecedes { a_reg: a, b_reg: b, neg: true });
            Ok(())
        }
        "guest_of" | "host_node" => {
            ops.push(Op::CheckNotGuest);
            Ok(())
        }
        "text" | "node_text" => {
            let nr = reg_of[&args[0].var().ok_or("cone_vm: neg text arg0")?];
            let sym_src = match args[1] {
                TermRef::Wild => None,
                TermRef::Str(sa) => Some(RegOrConst::Const(i64::from(intern_const(v.text(sa))))),
                TermRef::Var(s) => Some(RegOrConst::Reg(reg_of[&s])),
                TermRef::Call(_, _) => {
                    let r = hoist_call_to_reg(v, args[1], reg_of, slot_ty, intern_const, next_reg, ops)?;
                    Some(RegOrConst::Reg(r))
                }
                _ => return Err("cone_vm: neg text arg1".into()),
            };
            ops.push(Op::AntiText { node_reg: nr, sym_src });
            Ok(())
        }
        "name" | "str" | "value" => {
            let nr = reg_of[&args[0].var().ok_or("cone_vm: neg node_read arg0")?];
            let sym_src = match args[1] {
                TermRef::Wild => None,
                TermRef::Str(sa) => Some(RegOrConst::Const(i64::from(intern_const(v.text(sa))))),
                TermRef::Var(s) => Some(RegOrConst::Reg(reg_of[&s])),
                TermRef::Call(_, _) => {
                    let r = hoist_call_to_reg(v, args[1], reg_of, slot_ty, intern_const, next_reg, ops)?;
                    Some(RegOrConst::Reg(r))
                }
                _ => return Err("cone_vm: neg node_read arg1".into()),
            };
            ops.push(match name {
                "str" => Op::AntiStrOfNode { node_reg: nr, sym_src },
                "value" => Op::AntiValueOfNode { node_reg: nr, sym_src },
                _ => Op::AntiNodeName { node_reg: nr, sym_src },
            });
            Ok(())
        }
        "op_at" => {
            let nr = reg_of[&args[0].var().ok_or("cone_vm: neg op_at arg0")?];
            let idx_src = match args[1] {
                TermRef::Int(k) => RegOrConst::Const(k),
                TermRef::Var(s) => RegOrConst::Reg(reg_of[&s]),
                TermRef::Call(_, _) => {
                    let r = hoist_call_to_reg(v, args[1], reg_of, slot_ty, intern_const, next_reg, ops)?;
                    RegOrConst::Reg(r)
                }
                _ => return Err("cone_vm: neg op_at arg1".into()),
            };
            let sym_src = match args[2] {
                TermRef::Wild => None,
                TermRef::Str(sa) => Some(RegOrConst::Const(i64::from(intern_const(v.text(sa))))),
                TermRef::Var(s) => Some(RegOrConst::Reg(reg_of[&s])),
                TermRef::Call(_, _) => {
                    let r = hoist_call_to_reg(v, args[2], reg_of, slot_ty, intern_const, next_reg, ops)?;
                    Some(RegOrConst::Reg(r))
                }
                _ => return Err("cone_vm: neg op_at arg2".into()),
            };
            ops.push(Op::AntiOpAt { node_reg: nr, idx_src, sym_src });
            Ok(())
        }
        "split_dot" => {
            let mut to_check = |t: TermRef<'_>, ops: &mut Vec<Op>| -> Result<ColBind, String> {
                match t {
                    TermRef::Wild => Ok(ColBind::Wild),
                    TermRef::Str(sa) => Ok(ColBind::Check(RegOrConst::Const(i64::from(intern_const(v.text(sa)))))),
                    TermRef::Var(s) => Ok(ColBind::Check(RegOrConst::Reg(reg_of[&s]))),
                    TermRef::Call(_, _) => {
                        let r = hoist_call_to_reg(v, t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                        Ok(ColBind::Check(RegOrConst::Reg(r)))
                    }
                    _ => Err("cone_vm: neg split_dot arg".into()),
                }
            };
            let q_bind = to_check(args[0], ops)?;
            let m_bind = to_check(args[1], ops)?;
            let x_bind = to_check(args[2], ops)?;
            ops.push(Op::SplitDot { q_bind, m_bind, x_bind, neg: true });
            Ok(())
        }
        _ if is_transduced_ks_pred(name) => {
            let (prefix, ks_name) = resolve_transduced_ks(name, kind_sets_map).ok_or("cone_vm: unknown neg ks")?;
            let names = kind_sets_map[ks_name].clone();
            match prefix {
                "rr_near_child_" => {
                    let ks = tape_schema.intern_kind_set(names, true);
                    let nr = reg_of[&args[0].var().ok_or("cone_vm: neg rr_near_child arg0")?];
                    let ab = args[1].var().map_or(ColBind::Wild, |s| ColBind::Check(RegOrConst::Reg(reg_of[&s])));
                    let cb = args[2].var().map_or(ColBind::Wild, |s| ColBind::Check(RegOrConst::Reg(reg_of[&s])));
                    let (field_id, field_bind) = match args[3] {
                        TermRef::Str(fa) => (Some(tape_schema.intern_field(v.text(fa))), ColBind::Wild),
                        TermRef::Var(s) => {
                            tape_schema.reads_field_var = true;
                            (None, ColBind::Check(RegOrConst::Reg(reg_of[&s])))
                        }
                        _ => (None, ColBind::Wild),
                    };
                    ops.push(Op::NearChild { node_reg: nr, ks, anc_bind: ab, child_bind: cb, field_id, field_bind, neg: true });
                }
                "rr_nearest_" => {
                    let ks = tape_schema.intern_kind_set(names, false);
                    let nr = reg_of[&args[0].var().ok_or("cone_vm: neg rr_nearest arg0")?];
                    let ab = args[1].var().map_or(ColBind::Wild, |s| ColBind::Check(RegOrConst::Reg(reg_of[&s])));
                    ops.push(Op::Nearest { node_reg: nr, ks, anc_bind: ab, neg: true });
                }
                "rr_inside_" => {
                    let ks = tape_schema.intern_kind_set(names, false);
                    let nr = reg_of[&args[0].var().ok_or("cone_vm: neg rr_inside arg0")?];
                    let ab = args[1].var().map_or(ColBind::Wild, |s| ColBind::Check(RegOrConst::Reg(reg_of[&s])));
                    ops.push(Op::InsideKs { node_reg: nr, ks, anc_bind: ab, neg: true });
                }
                "rr_has_" => {
                    let ks = tape_schema.intern_kind_set(names, false);
                    let nr = args[0].var().map(|s| reg_of[&s]);
                    let ar = args[1].var().map(|s| reg_of[&s]);
                    ops.push(Op::HasKs { node_reg: nr, anc_reg: ar, ks, other_bind: ColBind::Wild, neg: true });
                }
                _ => unreachable!(),
            }
            Ok(())
        }
        _ => {
            let rid = rel_id_of.get(name).copied().ok_or_else(|| format!("cone_vm: missing neg rel {name}"))?;
            let mut key_cols = Vec::new();
            let mut key_srcs = Vec::new();
            let mut const_checks = Vec::new();
            let mut reg_checks = Vec::new();
            let eq_checks = Vec::new();
            for (ci, &t) in args.iter().enumerate() {
                let c8 = ci as u8;
                match t {
                    TermRef::Wild => {}
                    TermRef::Int(n) => {
                        key_cols.push(c8);
                        key_srcs.push(RegOrConst::Const(n));
                        const_checks.push((c8, n));
                    }
                    TermRef::Str(sa) => {
                        let id = i64::from(intern_const(v.text(sa)));
                        key_cols.push(c8);
                        key_srcs.push(RegOrConst::Const(id));
                        const_checks.push((c8, id));
                    }
                    TermRef::Var(s) => {
                        let r = reg_of[&s];
                        key_cols.push(c8);
                        key_srcs.push(RegOrConst::Reg(r));
                        reg_checks.push((c8, r));
                    }
                    TermRef::Call(_, _) => {
                        let r = hoist_call_to_reg(v, t, reg_of, slot_ty, intern_const, next_reg, ops)?;
                        key_cols.push(c8);
                        key_srcs.push(RegOrConst::Reg(r));
                        reg_checks.push((c8, r));
                    }
                    TermRef::Branded(_) | TermRef::Top => return Err("cone_vm: branded/top term in neg rel".into()),
                }
            }
            ops.push(Op::AntiRel { rel_id: rid, key_cols, key_srcs, const_checks, reg_checks, eq_checks });
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_rule_dsl::logic::program_image::{About, analyses};
    use crate::code_rule_dsl::logic::rr::parse_version;

    fn discover_and_compile(src: &str) -> (std::sync::Arc<Version>, Vec<(DiscoveredCone, CompiledCone)>) {
        let v = parse_version(src).expect("parse program");
        let about = About::of(&v);
        let strata = analyses::strata(&v, &about).expect("strata");
        let cones = discover_per_file_cones(&v, &about, &strata, &BTreeSet::new());
        let mut out = Vec::new();
        for c in cones {
            let compiled = compile_cone(&v, &strata, &c).expect("compile cone");
            out.push((c, compiled));
        }
        (v, out)
    }

    #[test]
    fn virtualizes_span_cmp_and_is_or_within_and_rejects_unbounded_self_joins() {
        let src = r#"
.decl node(d: doc, n: node, k: symbol, s: number, e: number)
.decl kind(n: node, k: symbol)
.decl within(n: node, a: node)
.decl doc(d: doc, p: symbol, l: symbol)
.input node, kind, within, doc

.decl hook_before(x: node, n: node)
hook_before(x, n) :- node(d, x, _, _, e), node(d, n, _, s, _), e <= s.

.decl hook_before_alias(x: node, n: node)
hook_before_alias(x, n) :- hook_before(x, n).

.decl is_or_in(c: node, e: node)
is_or_in(c, c) :- kind(c, _).
is_or_in(c, e) :- within(c, e).

.decl call_pair(a: node, b: node)
call_pair(a, b) :- kind(a, "return_statement"), kind(b, "call_expression"), within(b, a).

.decl pair_hit(a: node, b: node)
pair_hit(a, b) :- call_pair(a, b), hook_before_alias(a, b), !hook_before(b, a).

.decl ref_hit(a: node, b: node)
ref_hit(a, b) :- call_pair(a, c), is_or_in(c, b), kind(b, "call_expression").

.decl rr_m_up_test(n: node, s: node)
.input rr_m_up_test
.decl escope_node(s: node)
escope_node(s) :- kind(s, "block").
.decl same_scope(a: node, b: node)
same_scope(a, b) :- rr_m_up_test(a, s), escope_node(s), rr_m_up_test(b, s).

.output pair_hit, ref_hit, same_scope
"#;
        let (v, compiled) = discover_and_compile(src);
        let all_cone_rels: FxHashSet<String> = compiled
            .iter()
            .flat_map(|(d, _)| d.relations.iter().map(|&r| v.rel_name(r).to_owned()))
            .collect();
        assert!(all_cone_rels.contains("pair_hit"), "pair_hit should be in cone_vm: {all_cone_rels:?}");
        assert!(all_cone_rels.contains("ref_hit"), "ref_hit should be in cone_vm: {all_cone_rels:?}");
        assert!(
            !all_cone_rels.contains("same_scope"),
            "unbounded climb self-join same_scope must be rejected from cone_vm: {all_cone_rels:?}"
        );
        // Neither `hook_before` nor its transitive alias `hook_before_alias` may get a materialized stratum.
        let materialized_rels: FxHashSet<String> = compiled
            .iter()
            .flat_map(|(_, c)| {
                c.strata.iter().flat_map(|sp| match sp {
                    StratumPlan::NonRecursive { rules, .. } => {
                        rules.iter().map(|r| c.rels[r.head_rel].name.clone()).collect::<Vec<_>>()
                    }
                    StratumPlan::Recursive { heads, .. } => {
                        heads.iter().map(|&rid| c.rels[rid].name.clone()).collect()
                    }
                    StratumPlan::KeyedWalk(kw) => vec![c.rels[kw.walk_rel].name.clone()],
                })
            })
            .collect();
        assert!(
            !materialized_rels.contains("hook_before") && !materialized_rels.contains("hook_before_alias"),
            "both hook_before and its alias must stay virtualized: materialized={materialized_rels:?}"
        );

        let all_ops: Vec<&Op> = compiled
            .iter()
            .flat_map(|(_, c)| c.strata.iter())
            .flat_map(|sp| match sp {
                StratumPlan::NonRecursive { rules, .. } => rules.iter().flat_map(|r| r.ops.iter()).collect::<Vec<_>>(),
                StratumPlan::Recursive { seed_rules, rec_rules, .. } => seed_rules
                    .iter()
                    .chain(rec_rules.iter())
                    .flat_map(|r| r.ops.iter())
                    .collect(),
                StratumPlan::KeyedWalk(_) => Vec::new(),
            })
            .collect();
        assert!(
            all_ops.iter().any(|op| matches!(op, Op::NodeSpanCmp { neg: false, a_end: true, b_end: false, .. })),
            "expected positive Op::NodeSpanCmp for hook_before"
        );
        assert!(
            all_ops.iter().any(|op| matches!(op, Op::NodeSpanCmp { neg: true, a_end: true, b_end: false, .. })),
            "expected negated Op::NodeSpanCmp for !hook_before"
        );
        assert!(
            all_ops.iter().any(|op| matches!(
                op,
                Op::CheckIsOrWithin { .. } | Op::IsOrWithinAncestors { .. } | Op::IsOrWithinDescendants { .. }
            )),
            "expected virtualized IsOrWithin op for is_or_in"
        );
    }

    #[test]
    fn scope_relations_typed_as_doc_keep_scoped_rules_in_cone_vm() {
        let src = r#"
.policy "scoped-doc-col-test" revision 1
.description "test"
.language rust
.mode steer
.scope include "src/**/*.rs"
.scope report dirs "src"
.decl node(d: doc, n: node, k: symbol, s: number, e: number)
.decl doc(d: doc, p: symbol, l: symbol)
.decl kind(n: node, k: symbol)
.decl within(n: node, a: node)
.decl line(n: node, l: number)
.decl col(n: node, c: number)
.decl docof(n: node, d: doc)
.input node, doc, kind, within, line, col, docof
.decl in_fn(n: node, f: node)
in_fn(n, f) :- kind(n, "identifier"), within(n, f), kind(f, "function_item").
.decl checked_a(n: node)
checked_a(n) :- in_fn(n, f), node(d, f, _, _, _), !rr_scope_not(d).
.decl checked_b(n: node)
checked_b(n) :- in_fn(n, f), node(d, f, _, _, _), !rr_scope_not(d), kind(n, "identifier").
.violation hit_a(at: node) code "test-a" "hit a"
hit_a(n) :- checked_a(n).
.violation hit_b(at: node) code "test-b" "hit b"
hit_b(n) :- checked_b(n).
"#;
        let (version, compiled) = discover_and_compile(src);
        let column_types = version.column_types();
        let docs = version.docs();
        for rel in ["rr_scope_in", "rr_scope_not", "rr_report_in"] {
            let ct = column_types.get(rel).unwrap_or_else(|| panic!("{rel} missing column_types"));
            assert_eq!(
                ct.get(&0).map(String::as_str),
                Some("doc"),
                "{rel} col 0 must be typed as doc, got {ct:?}"
            );
            assert!(
                docs.get(rel).is_some_and(|cols| cols.contains(&0)),
                "{rel} col 0 must appear in docs(), got {docs:?}"
            );
        }
        let all_cone_rels: FxHashSet<String> = compiled
            .iter()
            .flat_map(|(d, _)| d.relations.iter().map(|&r| version.rel_name(r).to_owned()))
            .collect();
        assert!(
            all_cone_rels.contains("checked_a") && all_cone_rels.contains("checked_b"),
            "scoped rules must stay in cone_vm; compiled={all_cone_rels:?}"
        );
    }

    #[test]
    fn unbounded_node_self_join_helper_dropped_from_demand_cover() {
        let src = r#"
.decl node(d: doc, n: node, k: symbol, s: number, e: number)
.decl kind(n: node, k: symbol)
.decl tape(n: node, p: node, f: symbol, i: number)
.input node, kind, tape
.decl src_before(m: node, n: node)
src_before(m, n) :- node(d, m, _, i, _), node(d, n, _, j, _), i < j.
.decl target_set(g: node)
target_set(g) :- kind(g, "fn").
.decl seed(n: node)
seed(n) :- kind(n, "call").
.decl reach(m: node, c: node)
reach(m, m) :- seed(m).
reach(m, c) :- reach(m, t), seed(c), src_before(t, c), nearest(c, g, target_set), kind(g, "fn").
.output reach
"#;
        let version = parse_version(src).expect("parse");
        let covers: Vec<String> = version
            .rules()
            .filter_map(|r| {
                let h = version.rel_name(r.head().rel());
                if h.contains("rr_h_cover_") {
                    Some(format!(
                        "{h} :- {}",
                        r.reads().map(|a| version.rel_name(a.rel())).collect::<Vec<_>>().join(", ")
                    ))
                } else {
                    None
                }
            })
            .collect();
        assert!(
            covers.iter().all(|c| !c.contains("src_before") && !c.contains("node")),
            "must not materialize an unbounded node×node rr_h_cover: {covers:?}"
        );
    }
}
