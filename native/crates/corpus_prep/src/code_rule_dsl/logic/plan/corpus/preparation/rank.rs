//! A count below a bound made by rank (decision 0361 step 7), on the version (decision 0281's path): its plan made by
//! `rank_form::plan` over the version's readers and the counted relations' rules, read in the image, and written
//! into a derivation of the version (`rank_form::write`).

use super::demand::{about_p, edit_native_rows, is_input, qualified};
use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
use crate::code_rule_dsl::logic::program_image::{About, Cell, Rows, Version};
use crate::code_rule_dsl::logic::rank_form::{self, NO_RANK};
use std::collections::HashSet;

type Result<T> = std::result::Result<T, String>;

/// The readers rewritten, and the ranks made.
#[derive(Default)]
pub struct RankForm {
    pub found: usize,
}

/// The version as the form reads it.
struct VersionOf<'v> {
    v: &'v Version,
    about: &'v About,
    /// Relations that sit in a cycle with a guest request (`guests::answering`): `Native::Rank` cannot run inside a
    /// recursive answering SCC, so their counts stay ordinary aggregates (which `answers::gate` gates).
    in_request_cycle: HashSet<String>,
}

/// Relations that both are transitively read by a guest request and transitively read one of its produced answers:
/// turning their counts into `Native::Rank` would place a native relation inside an answering SCC.
fn request_cycle_rels(v: &Version) -> HashSet<String> {
    let answering = super::super::guests::answering(v);
    if answering.is_empty() {
        return HashSet::new();
    }
    let mut reads_of: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    let mut readers_of: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    for r in v.rules() {
        let h = v.rel_name(r.head().rel());
        for a in r.body().filter_map(|l| l.atom()) {
            let b = v.rel_name(a.rel());
            reads_of.entry(h).or_default().push(b);
            readers_of.entry(b).or_default().push(h);
        }
    }
    for (req, (produced, _)) in &answering {
        for p in produced {
            reads_of.entry(p.as_str()).or_default().push(req.as_str());
            readers_of.entry(req.as_str()).or_default().push(p.as_str());
        }
    }
    let mut out = HashSet::new();
    for (req, (produced, _)) in &answering {
        let mut back: HashSet<&str> = HashSet::from([req.as_str()]);
        let mut todo: Vec<&str> = vec![req.as_str()];
        while let Some(x) = todo.pop() {
            for &y in reads_of.get(x).into_iter().flatten() {
                if back.insert(y) {
                    todo.push(y);
                }
            }
        }
        let mut fwd: HashSet<&str> = produced.iter().map(String::as_str).collect();
        let mut todo: Vec<&str> = fwd.iter().copied().collect();
        while let Some(x) = todo.pop() {
            for &y in readers_of.get(x).into_iter().flatten() {
                if fwd.insert(y) {
                    todo.push(y);
                }
            }
        }
        for r in back.intersection(&fwd) {
            out.insert((*r).to_owned());
        }
    }
    out
}

impl rank_form::Of for VersionOf<'_> {
    fn types(&self, rel: &str) -> Option<Vec<String>> {
        self.v.decl_of(rel).map(|d| d.cols().map(|(_, t)| self.v.text(t).to_owned()).collect())
    }
    fn kept(&self, rel: &str) -> bool {
        let (v, about) = (self.v, self.about);
        about.natives.iter().any(|n| v.rel_name(n.rel) == rel)
            || about.lattice.iter().any(|l| v.rel_name(l.rel) == rel)
            || is_input(v, rel)
            || qualified(v, about, rel, NO_RANK)
            || self.in_request_cycle.contains(rel)
    }
}

impl ProgramPass for RankForm {
    const NAME: &'static str = "counts below a bound";
    fn run(&mut self, _cx: &Cx<'_>, w: &mut ProgramW<'_>) -> Result<()> {
        if !rank_form::on() {
            return Ok(());
        }
        let input = w.input().clone();
        let v: &Version = &input;
        let about = About::of(v);
        let in_request_cycle = request_cycle_rels(v);
        let of = VersionOf { v, about: &about, in_request_cycle };
        let plan = rank_form::plan(v, &of);
        let found = plan.found();
        self.found += found;
        if found == 0 {
            return Ok(());
        }
        let b = w.derive()?;
        let made = rank_form::write(v, &of, &plan, b)?;
        let p = about_p(b);
        let mut rows = Rows::new();
        for (rel, query, counted, group, op) in &made {
            rows.push([p, Cell::Str(b.atom(rel)), Cell::Str(b.atom(query)), Cell::Str(b.atom(counted)), Cell::Int(*group as i64), Cell::Str(b.atom(op))]);
        }
        edit_native_rows(b, "native_rank", &HashSet::new(), rows);
        Ok(())
    }
}

// cratify: `tests` is rerail-logic's (it mounts it: it reads the language, `rr::parse_version`, or the corpus's root)
