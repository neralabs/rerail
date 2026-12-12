//! Python's Rust forms (`.form r python.…`, `facts::vtab::syntax::forms`): node functions of points-to's terms,
//! registered at load (`boot`), read in place on the batch's tapes (decision 0353).

use super::forms::{doc_runs, each_node, local_in, Form, FormCall, FormRows, KindSet};
use crate::code_rule_dsl::facts::core::NONE;
use rustc_hash::FxHashMap;

/// Python's forms.
pub const FORMS: &[&dyn Form] = &[&InLiteral, &WalkStart];

/// `python.in_literal`: `r(s)`, `s` is inside the brackets of `Literal[...]` (python/annotation's `literal_str`): a
/// node under a subscript whose `value` is an identifier or attribute reading `Literal` or `….Literal`, not under that
/// value, or under a generic type whose first child reads `Literal`. Made whole: a pass over each tape's subscripts and
/// generic types, their texts read only there.
pub struct InLiteral;

impl Form for InLiteral {
    fn name(&self) -> &'static str {
        "python.in_literal"
    }
    fn version(&self) -> u32 {
        1
    }
    fn columns(&self) -> &'static [&'static str] {
        &["node"]
    }
    fn keyed(&self) -> &'static [usize] {
        &[]
    }
    fn rows(&self, call: &FormCall<'_>, _column: usize, out: &mut FormRows) -> Result<(), String> {
        use crate::code_rule_dsl::facts::core::kind_atom;
        let mut named = KindSet::new(&["identifier", "attribute"]);
        // Per-dialect cached `(subscript_atom, generic_atom, value_field_code)`.
        let mut per_tag: Vec<(u8, Option<u32>, Option<u32>, Option<u16>)> = Vec::new();
        let mut hits: Vec<(u32, bool)> = Vec::new();
        for (i, p) in (&call.batch.docs).into_iter().enumerate() {
            if call.batch.docs.withheld(i) || p.len() == 0 {
                continue;
            }
            let f = p.f();
            // Fast reject: `Literal` cannot appear as an identifier or `.Literal` attribute if the source lacks it.
            if !f.source.contains("Literal") {
                continue;
            }
            let tag = f.tag;
            let (sub_atom, gen_atom, value_code) = match per_tag.iter().find(|&&(t, ..)| t == tag) {
                Some(&(_, s, g, v)) => (s, g, v),
                None => {
                    let (s, g, v) = match crate::code_rule_dsl::language::from_tape_tag(tag) {
                        Some(d) => {
                            let kinds = d.kinds();
                            let s = match kinds.kind_id("subscript") {
                                0 => None,
                                c => Some(kind_atom(tag, c)),
                            };
                            let g = match kinds.kind_id("generic_type") {
                                0 => None,
                                c => Some(kind_atom(tag, c)),
                            };
                            let v = kinds.field_id("value");
                            (s, g, v)
                        }
                        None => (None, None, None),
                    };
                    per_tag.push((tag, s, g, v));
                    (s, g, v)
                }
            };
            hits.clear();
            if let Some(sa) = sub_atom {
                f.each_of_kind(sa, &mut |x| hits.push((x, true)));
            }
            if let Some(ga) = gen_atom {
                f.each_of_kind(ga, &mut |x| hits.push((x, false)));
            }
            if hits.is_empty() {
                continue;
            }
            hits.sort_unstable_by_key(|&(x, _)| x);
            for &(x, is_sub) in &hits {
                let l = p.local_of_node(x);
                if l == NONE {
                    continue;
                }
                // The node that names it, and whether nodes under that one are out.
                let mut head: Option<u32> = None;
                if is_sub {
                    let Some(code) = value_code else { continue };
                    let mut v = None;
                    f.each_child_field(x, |c, fc| {
                        if v.is_none() && fc == code {
                            v = Some(c);
                        }
                    });
                    let Some(v) = v.map(|v| p.local_of_node(v)).filter(|&v| v != NONE) else { continue };
                    let vx = p.node(v);
                    let t = f.text(vx);
                    if !named.has(f.kind(vx)) || !(t == "Literal" || t.ends_with(".Literal")) {
                        continue;
                    }
                    head = Some(v);
                } else {
                    let Some(v) = p.children(l).next() else { continue };
                    if f.text(p.node(v)) != "Literal" {
                        continue;
                    }
                }
                let end = f.subtree_end(x);
                let out_of = head.map(|v| (p.node(v), f.subtree_end(p.node(v))));
                let mut s = l + 1;
                while s < p.len() && p.node(s) < end {
                    let y = p.node(s);
                    if !out_of.is_some_and(|(vx, e)| y > vx && y < e) {
                        out.push(&[p.global(s)]);
                    }
                    s += 1;
                }
            }
        }
        Ok(())
    }
}

/// `python.wstart SCOPE… / COMP… reads nameref def_outside in_first_iter`: `r(n, s)`, where the lookup of name `n`
/// starts on its tape (python/scopes' `wstart_tape`): its nearest scope or comprehension (`lscope`, a strict ancestor
/// of a SCOPE or COMP kind), except that a name `def_outside(n, f)` holds starts at f's, and one `in_first_iter(n, c)`
/// holds at c's. Made whole: one pass down each tape, each node's nearest scope carried from its parent's (the pass's
/// scratch). A string annotation's names start at their host's `ann_start`, a rule of `wstart`'s beside the form's
/// rows: which strings are annotations is read through names, a recursion a form, made once, is not in.
pub struct WalkStart;

impl Form for WalkStart {
    fn name(&self) -> &'static str {
        "python.wstart"
    }
    fn version(&self) -> u32 {
        2
    }
    fn columns(&self) -> &'static [&'static str] {
        &["node", "node"]
    }
    fn keyed(&self) -> &'static [usize] {
        &[]
    }
    fn rows(&self, call: &FormCall<'_>, _column: usize, out: &mut FormRows) -> Result<(), String> {
        let Some(cut) = call.args.iter().position(|a| *a == "/") else {
            return Err("python.wstart takes the scopes' kinds, `/`, then the comprehensions'".into());
        };
        let [nameref, def_outside, in_first_iter] = call.reads else {
            return Err("python.wstart reads nameref, def_outside and in_first_iter".into());
        };
        let (mut scope, mut comp) = (KindSet::new(&call.args[..cut]), KindSet::new(&call.args[cut + 1..]));
        let pairs = |r: &std::sync::Arc<dyn crate::code_rule_dsl::facts::vtab::Source>| -> Vec<(i64, i64)> {
            let mut v: Vec<(i64, i64)> = (0..r.len()).map(|i| (r.value(i, 0), r.value(i, 1))).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let mut names: Vec<i64> = (0..nameref.len()).map(|i| nameref.value(i, 0)).collect();
        names.sort_unstable();
        names.dedup();
        let (outside, first) = (pairs(def_outside), pairs(in_first_iter));
        // Each document's rows of def_outside and in_first_iter, their second node's nearest scope asked.
        // Each document's run of the names (`doc_runs`: a node cell names its document by its base, decision 0724 §9).
        let mut runs: Vec<Option<std::ops::Range<usize>>> = vec![None; call.batch.docs.len()];
        for (d, run) in doc_runs(call.batch, &names, |&n| n) {
            runs[d] = Some(run);
        }
        // And of def_outside's and in_first_iter's rows, by their first node.
        let row_runs = |rows: &[(i64, i64)]| {
            let mut of: Vec<Option<std::ops::Range<usize>>> = vec![None; call.batch.docs.len()];
            for (d, run) in doc_runs(call.batch, rows, |r| r.0) {
                of[d] = Some(run);
            }
            of
        };
        let (outside_runs, first_runs) = (row_runs(&outside), row_runs(&first));
        let mut near: Vec<(u32, bool, bool)> = Vec::new();
        for (i, p) in (&call.batch.docs).into_iter().enumerate() {
            if call.batch.docs.withheld(i) || p.len() == 0 {
                continue;
            }
            let doc_names = runs[i].clone().map_or(&[][..], |r| &names[r]);
            let doc_outside = outside_runs[i].clone().map_or(&[][..], |r| &outside[r]);
            let doc_first = first_runs[i].clone().map_or(&[][..], |r| &first[r]);
            if doc_names.is_empty() && doc_outside.is_empty() && doc_first.is_empty() {
                continue;
            }
            let f = p.f();
            // Each node's nearest strict ancestor of a scope's or a comprehension's kind, and whether it is a scope.
            near.clear();
            near.reserve((p.len() as usize).saturating_sub(near.capacity()));
            for local in 0..p.len() {
                let up = p.parent(local as usize);
                let at = if up == NONE {
                    (NONE, false, false)
                } else {
                    let k = f.kind(p.node(up));
                    let (is_scope, is_comp) = (scope.has(k), comp.has(k));
                    if is_scope || is_comp { (up, is_scope, is_comp) } else { near[up as usize] }
                };
                near.push(at);
            }
            let (mut h2, mut m2) = (NONE, 0u32);
            for &n in doc_names {
                let Some(l) = local_in(call.batch, p, n, &mut m2, &mut h2) else { continue };
                let (s, is_scope, is_comp) = near[l as usize];
                if s != NONE {
                    let s = p.global(s);
                    if is_scope && doc_outside.binary_search_by_key(&n, |&(a, _)| a).is_err() {
                        out.push(&[n, s]);
                    }
                    if is_comp && doc_first.binary_search(&(n, s)).is_err() {
                        out.push(&[n, s]);
                    }
                }
            }
            let (mut hint, mut memo) = (NONE, 0u32);
            let mut near_of = |n: i64| -> Option<u32> {
                let l = local_in(call.batch, p, n, &mut memo, &mut hint)?;
                Some(near[l as usize].0).filter(|&s| s != NONE)
            };
            for rows in [doc_outside, doc_first] {
                let mut m = 0u32;
                for &(n, g) in rows {
                    if call.batch.cell_at(g, &mut m).map(|(d, _)| d) != Some(i) {
                        continue;
                    }
                    if let Some(s) = near_of(g) {
                        out.push(&[n, p.global(s)]);
                    }
                }
            }
        }
        Ok(())
    }
}
