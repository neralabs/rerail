//! The engine's walked joins (`RERAIL_CLASS_DUMP=<dir>`: setfix's `walked`, a JSON line a join that walked with
//! classes on, at its component's close), read as the work of giving them classes: each rule's records merged (its
//! components' and runs'), weighed by its CPU (the step profile's `work.tsv`, whose joins its `rule` names, else the
//! walks' own CPU the dump kept), and grouped by why it walked and the shape of the step its chain refused at. A
//! rule whose chain of parts has no generated class (it runs wired as it runs, `class::run_any`) is a chain for the
//! generator (`gen-classes --walked`); every other is a part or form to add, its steps and feedback the lab's start.

use std::collections::BTreeMap;

/// One rule's walks, its records merged.
#[derive(Clone, Debug, Default)]
pub struct Rule {
    pub rule: String,
    pub heads: Vec<String>,
    pub why: BTreeMap<String, u64>,
    pub refused_step: Option<usize>,
    pub chain: Option<Vec<String>>,
    pub chain_refused: Option<String>,
    pub generated: bool,
    pub plan: Option<String>,
    pub runs: u64,
    pub walk_ns: u64,
    /// Per step: its name, shape, the planner's estimate (rows after it, every row walked), rows in, rows out, CPU (ns).
    pub steps: Vec<Step>,
    /// Its CPU in the step profile (ms), where one was given.
    pub cpu_ms: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Step {
    pub named: String,
    pub shape: String,
    pub est: Option<f64>,
    pub rows_in: u64,
    pub rows_out: u64,
    pub ns: u64,
}

impl Rule {
    /// Its weight: its CPU in the step profile, else its walks' own (ms).
    pub fn ms(&self) -> f64 {
        self.cpu_ms.unwrap_or(self.walk_ns as f64 / 1e6)
    }
    /// Its main reason (the one it walked for most).
    pub fn reason(&self) -> &str {
        self.why.iter().max_by_key(|&(_, n)| *n).map_or("?", |(r, _)| r.as_str())
    }
    /// The shape of the step its chain refused at, where one did.
    pub fn refused_shape(&self) -> Option<&str> {
        self.refused_step.and_then(|k| self.steps.get(k)).map(|s| s.shape.as_str())
    }
}

/// Every dump file's records in `dir` (`walked-*.jsonl`), merged by rule.
pub fn load(dir: &std::path::Path) -> Result<Vec<Rule>, String> {
    let mut by: BTreeMap<String, Rule> = BTreeMap::new();
    let files = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for f in files {
        let path = f.map_err(|e| e.to_string())?.path();
        if !path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("walked-") && n.ends_with(".jsonl")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (i, line) in text.lines().enumerate() {
            let v: serde_json::Value = serde_json::from_str(line).map_err(|e| format!("{}:{}: {e}", path.display(), i + 1))?;
            merge(&mut by, &v);
        }
    }
    Ok(by.into_values().collect())
}

fn merge(by: &mut BTreeMap<String, Rule>, v: &serde_json::Value) {
    let s = |k: &str| v[k].as_str().map(str::to_owned);
    let u = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
    let Some(rule) = s("rule") else { return };
    let r = by.entry(rule.clone()).or_insert_with(|| Rule { rule, ..Rule::default() });
    if let Some(h) = s("head")
        && !r.heads.contains(&h)
    {
        r.heads.push(h);
    }
    for w in v["why"].as_array().into_iter().flatten() {
        *r.why.entry(w["reason"].as_str().unwrap_or("?").to_owned()).or_default() += u(&w["runs"]);
    }
    r.refused_step = r.refused_step.or(v["refused_step"].as_u64().map(|k| k as usize));
    if r.chain.is_none() {
        r.chain = v["chain"].as_array().map(|c| c.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect());
    }
    r.chain_refused = r.chain_refused.take().or_else(|| s("chain_refused"));
    r.generated |= v["generated"].as_bool().unwrap_or(false);
    r.plan = r.plan.take().or_else(|| s("plan"));
    r.runs += u(&v["runs"]);
    r.walk_ns += u(&v["walk_ns"]);
    for (k, st) in v["steps"].as_array().into_iter().flatten().enumerate() {
        if r.steps.len() <= k {
            r.steps.push(Step { named: st["named"].as_str().unwrap_or("?").to_owned(), shape: st["shape"].as_str().unwrap_or("?").to_owned(), est: st["est"].as_f64(), ..Step::default() });
        }
        let x = &mut r.steps[k];
        x.rows_in += u(&st["rows_in"]);
        x.rows_out += u(&st["rows_out"]);
        x.ns += u(&st["ns"]);
    }
}

/// Weighs `rules` by the step profile's CPU (`work.tsv`: `cpu_ms`, then its join in the fifth column, `head :- rule`).
pub fn weigh(rules: &mut [Rule], work_tsv: &str) {
    let mut ms: BTreeMap<&str, f64> = BTreeMap::new();
    for line in work_tsv.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 || f[4].is_empty() {
            continue;
        }
        let rule = f[4].split_once(" :- ").map_or(f[4], |(_, b)| b);
        *ms.entry(rule).or_default() += f[0].parse::<f64>().unwrap_or(0.0);
    }
    for r in rules {
        r.cpu_ms = Some(ms.get(r.rule.as_str()).copied().unwrap_or(0.0));
    }
}

/// The chains of parts the walked rules have whose class the generator has not built (each runs wired as it runs),
/// weightiest first, with their CPU (ms): `gen-classes --walked`'s.
pub fn chains(rules: &[Rule]) -> Vec<(Vec<String>, f64)> {
    let mut by: BTreeMap<Vec<String>, f64> = BTreeMap::new();
    for r in rules {
        if let Some(c) = &r.chain
            && !r.generated
        {
            *by.entry(c.clone()).or_default() += r.ms();
        }
    }
    let mut out: Vec<_> = by.into_iter().collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

/// The work list: by reason, then by the shape of the step refused at, the CPU (ms) and rules, and each group's
/// weightiest `top` rules with their steps' estimates against the rows they made (rows out a run).
pub fn worklist(rules: &[Rule], top: usize) -> String {
    use std::fmt::Write;
    let mut groups: BTreeMap<(String, String), Vec<&Rule>> = BTreeMap::new();
    for r in rules {
        groups.entry((r.reason().to_owned(), r.refused_shape().unwrap_or("-").to_owned())).or_default().push(r);
    }
    let total: f64 = rules.iter().map(Rule::ms).sum();
    let mut by_reason: BTreeMap<&str, f64> = BTreeMap::new();
    for ((w, _), rs) in &groups {
        *by_reason.entry(w.as_str()).or_default() += rs.iter().map(|r| r.ms()).sum::<f64>();
    }
    let mut out = String::new();
    let _ = writeln!(out, "walked joins: {} rules, {:.1} s", rules.len(), total / 1e3);
    let mut reasons: Vec<_> = by_reason.into_iter().collect();
    reasons.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (w, ms) in &reasons {
        let _ = writeln!(out, "\n== {w}: {:.1} s", ms / 1e3);
        let mut gs: Vec<_> = groups.iter().filter(|((r, _), _)| r == w).collect();
        gs.sort_by(|a, b| b.1.iter().map(|r| r.ms()).sum::<f64>().total_cmp(&a.1.iter().map(|r| r.ms()).sum::<f64>()));
        for ((_, shape), rs) in gs {
            let _ = writeln!(out, "  -- refused at {shape}: {} rules, {:.1} s", rs.len(), rs.iter().map(|r| r.ms()).sum::<f64>() / 1e3);
            let mut rs = rs.clone();
            rs.sort_by(|a, b| b.ms().total_cmp(&a.ms()));
            for r in rs.iter().take(top) {
                let _ = writeln!(out, "     {:7.0} ms  {} runs  {} :- {}", r.ms(), r.runs, r.heads.join("|"), r.rule);
                if let Some(c) = &r.chain {
                    let _ = writeln!(out, "                chain {}{}", c.join(","), if r.generated { " (generated)" } else { "" });
                } else if let Some(e) = &r.chain_refused {
                    let _ = writeln!(out, "                no chain: {e}");
                }
                for (k, s) in r.steps.iter().enumerate() {
                    let per = |x: u64| x as f64 / r.runs.max(1) as f64;
                    let mark = if Some(k) == r.refused_step { ">" } else { " " };
                    let est = s.est.map_or("-".to_owned(), |e| format!("{e:.0}"));
                    let _ = writeln!(out, "              {mark}{k:2} {:<22} est {est:>9}  in {:>9.0} out {:>9.0} a run  {:6.1} ms  {}", s.shape, per(s.rows_in), per(s.rows_out), s.ns as f64 / 1e6, s.named);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two components' records of one rule merge (runs, rows and reasons added); the work list groups it by its reason
    /// and the shape of its refused step, and a chain of no generated class is the generator's.
    #[test]
    fn records_of_a_rule_merge_and_group_by_reason_and_refused_step() {
        let rec = |runs: u64, out: u64| {
            serde_json::json!({"v": 1, "component": "c", "head": "r", "probe": "seed", "rule": "kind[..] , child[..]", "tail": 2,
                "why": [{"reason": "a document read of a node cell", "runs": runs}], "refused_step": 1, "plan": null,
                "chain": ["Scan", "Probe"], "chain_refused": null, "generated": false, "runs_any": true, "runs": runs, "walk_ns": 1_000_000 * runs,
                "head_ns": 0, "outside_ns": 0, "steps": [
                    {"named": "kind[..]", "shape": "in:scan:b2t0", "est": 10.0, "rows_in": runs, "rows_out": 10 * runs, "ns": 0, "lookups": []},
                    {"named": "child[..]", "shape": "in:probe1:b1t0", "est": 20.0, "rows_in": 10 * runs, "rows_out": out, "ns": 0, "lookups": []}]})
        };
        let mut by = BTreeMap::new();
        merge(&mut by, &rec(2, 40));
        merge(&mut by, &rec(3, 60));
        let rules: Vec<Rule> = by.into_values().collect();
        assert_eq!(rules.len(), 1);
        let r = &rules[0];
        assert_eq!((r.runs, r.why["a document read of a node cell"], r.steps[1].rows_out, r.walk_ns), (5, 5, 100, 5_000_000));
        assert_eq!(r.refused_shape(), Some("in:probe1:b1t0"));
        let list = worklist(&rules, 3);
        assert!(list.contains("== a document read of a node cell: 0.0 s") && list.contains("-- refused at in:probe1:b1t0: 1 rules"), "{list}");
        assert_eq!(chains(&rules), vec![(vec!["Scan".to_owned(), "Probe".to_owned()], 5.0)]);
        let mut weighed = rules.clone();
        weigh(&mut weighed, "cpu_ms\tlooks\tkind\tspan\tjoin\n12.5\t1\twalk\tx\tr :- kind[..] , child[..]\n");
        assert_eq!(weighed[0].ms(), 12.5);
    }
}
