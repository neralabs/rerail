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
        use crate::code_rule_dsl::facts::core::kind_tag;
        let (mut subscript, mut generic, mut named) =
            (KindSet::new(&["subscript"]), KindSet::new(&["generic_type"]), KindSet::new(&["identifier", "attribute"]));
        // Each dialect's code of the field `value`.
        let mut value: Vec<(u8, Option<u16>)> = Vec::new();
        for (i, p) in (&call.batch.docs).into_iter().enumerate() {
            if call.batch.docs.withheld(i) {
                continue;
            }
            let f = p.f();
            for l in 0..p.len() {
                let x = p.node(l);
                let k = f.kind(x);
                let (is_sub, is_gen) = (subscript.has(k), generic.has(k));
                if !is_sub && !is_gen {
                    continue;
                }
                // The node that names it, and whether nodes under that one are out.
                let mut head: Option<u32> = None;
                if is_sub {
                    let tag = kind_tag(k);
                    let code = match value.iter().find(|(t, _)| *t == tag) {
                        Some(&(_, c)) => c,
                        None => {
                            let c = crate::code_rule_dsl::language::from_tape_tag(tag).and_then(|d| d.kinds().field_id("value"));
                            value.push((tag, c));
                            c
                        }
                    };
                    let Some(code) = code else { continue };
                    let mut v = None;
                    f.each_child_field(x, |c, fc| {
                        if v.is_none() && fc == code {
                            v = Some(c);
                        }
                    });
                    let Some(v) = v.map(|v| p.local_of_node(v)).filter(|&v| v != NONE) else { continue };
                    let t = f.text(p.node(v));
                    if !named.has(f.kind(p.node(v))) || !(t == "Literal" || t.ends_with(".Literal")) {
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
                let out_of = head.map(|v| f.subtree_end(p.node(v)));
                let mut s = l + 1;
                while s < p.len() && p.node(s) < end {
                    let y = p.node(s);
                    if !out_of.is_some_and(|e| head.is_some_and(|v| y > p.node(v) && y < e)) {
                        out.push(&[p.global(s)]);
                    }
                    s += 1;
                }
            }
        }
        Ok(())
    }
}

/// `python.wstart SCOPE… / COMP… reads nameref def_outside in_first_iter host_node ann_start`: `r(n, s)`, where the
/// lookup of name `n` starts (python/scopes' `wstart`): its nearest scope or comprehension (`lscope`, a strict
/// ancestor of a SCOPE or COMP kind), except that a name `def_outside(n, f)` holds starts at f's, one
/// `in_first_iter(n, c)` holds at c's, and a string annotation's name at its host's `ann_start`. Made whole: one pass
/// down each tape, each node's nearest scope carried from its parent's (the pass's scratch).
pub struct WalkStart;

impl Form for WalkStart {
    fn name(&self) -> &'static str {
        "python.wstart"
    }
    fn version(&self) -> u32 {
        1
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
        let [nameref, def_outside, in_first_iter, host_node, ann_start] = call.reads else {
            return Err("python.wstart reads nameref, def_outside, in_first_iter, host_node and ann_start".into());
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
        let (outside, first, hosts, starts) = (pairs(def_outside), pairs(in_first_iter), pairs(host_node), pairs(ann_start));
        let of = |v: &[(i64, i64)], n: i64| {
            let at = v.partition_point(|&(a, _)| a < n);
            v[at..].iter().take_while(move |&&(a, _)| a == n).map(|&(_, b)| b).collect::<Vec<i64>>()
        };
        // A string annotation's name starts where its host's string does: no tape read.
        for &n in &names {
            for h in of(&hosts, n) {
                for t in of(&starts, h) {
                    out.push(&[n, t]);
                }
            }
        }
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
        for (i, p) in (&call.batch.docs).into_iter().enumerate() {
            if call.batch.docs.withheld(i) {
                continue;
            }
            let f = p.f();
            // Each node's nearest strict ancestor of a scope's or a comprehension's kind, and whether it is a scope.
            let mut near: Vec<(u32, bool, bool)> = Vec::with_capacity(p.len() as usize);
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
            if p.len() == 0 {
                continue;
            }
            let (mut hint, mut memo) = (NONE, 0u32);
            let mut near_of = |n: i64| -> Option<u32> {
                let l = local_in(call.batch, p, n, &mut memo, &mut hint)?;
                Some(near[l as usize].0).filter(|&s| s != NONE)
            };
            for &n in runs[i].clone().map_or(&[][..], |r| &names[r]) {
                let (mut h2, mut m2) = (NONE, 0u32);
                let Some(l) = local_in(call.batch, p, n, &mut m2, &mut h2) else { continue };
                let (s, is_scope, is_comp) = near[l as usize];
                if s != NONE {
                    let s = p.global(s);
                    if is_scope && of(&outside, n).is_empty() {
                        out.push(&[n, s]);
                    }
                    if is_comp && first.binary_search(&(n, s)).is_err() {
                        out.push(&[n, s]);
                    }
                }
            }
            for (rows, of) in [(&outside, &outside_runs), (&first, &first_runs)] {
                let mut m = 0u32;
                for &(n, g) in of[i].clone().map_or(&[][..], |r| &rows[r]) {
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
