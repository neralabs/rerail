//! The class generator (the design's §4): the catalogue's first shapes by their rows (`shapes.yaml`), each one's
//! stages named as parts by the executor's own reading of a record (`rerail_join_classes::class::form_names`), and
//! a class written for each chain of parts they need: `join_classes/src/classes.rs`, which nothing else writes.

use crate::catalogue::{Entry, Stage};
use rerail_join_classes::class::{Desc, Form, SLOTS};

/// A record's mode by its name in the catalogue (`setfix::device::mode_name`'s).
fn mode(name: &str) -> Option<u32> {
    Some(match name {
        "join" => 0,
        "semi" => 1,
        "anti" => 2,
        "filter" => 3,
        "agg" => 4,
        "names" => 6,
        "textop" => 7,
        "textfn" => 9,
        "rowtext" => 10,
        "witness" => 11,
        _ => return None,
    })
}

const NONE: u32 = u32::MAX;

/// A catalogue stage's record, as far as the catalogue keeps it (no relation, no constant's value, no last bit).
fn desc(s: &Stage) -> Result<Desc<'static>, String> {
    let form = match s.kind.as_str() {
        "pass" => Form::Pass,
        "map" => Form::Map,
        _ => Form::Stage,
    };
    let input = s.input_kind();
    if form == Form::Stage && !matches!(input, "derived" | "none" | "view") {
        return Err(format!("a {} stage over {input}", s.kind));
    }
    if s.kind == "own" {
        return Err(format!("a {} stage", s.kind));
    }
    let m = mode(&s.mode).ok_or_else(|| format!("a stage of mode {}", s.mode))?;
    let mut d = Desc {
        form,
        mode: m,
        rel: None,
        index: 0,
        viewed: input == "view",
        view: None,
        witness: Vec::new(),
        auto: None,
        cache_id: None,
        nkeys: 0,
        // The catalogue keeps no range: a class's parts test one where the record has it (`RowProg::range`).
        rng: 0,
        rng_col: 0,
        key_kind: [0; 8],
        key_slot: [0; 8],
        key_rcol: [0; 8],
        key_const: [0; 8],
        nbinds: 0,
        bind_kind: [0; 16],
        bind_slot: [0; 16],
        bind_idx: [0; 16],
        ntests: 0,
        test_a: [0; 8],
        test_b: [0; 8],
        nops: 0,
        ops: [[0; 4]; 64],
        ncols: 0,
        col_kind: [0; 16],
        col_idx: [0; 16],
        col_doc: [0; 16],
        nparams: 0,
        par_kind: [0; 16],
        par_slot: [0; 16],
        par_doc: [0; 16],
        par_const: [0; 16],
        arith: [[0; 4]; 8],
        outputs: [0; 16],
        npassed: 0,
        passed: [NONE; 16],
        last: NONE,
        agg: [0; 2],
    };
    let too = |what: &str| format!("a stage of more {what} than its record holds");
    for (i, k) in s.numbers("keys").as_chunks::<3>().0.iter().enumerate() {
        *d.key_kind.get_mut(i).ok_or_else(|| too("keys"))? = k[0];
        d.key_slot[i] = k[1];
        d.key_rcol[i] = k[2];
        d.nkeys += 1;
    }
    for (i, b) in s.numbers("binds").as_chunks::<3>().0.iter().enumerate() {
        *d.bind_slot.get_mut(i).ok_or_else(|| too("binds"))? = b[0];
        d.bind_kind[i] = b[1];
        d.bind_idx[i] = b[2];
        d.nbinds += 1;
    }
    for (i, t) in s.numbers("tests").as_chunks::<2>().0.iter().enumerate() {
        *d.test_a.get_mut(i).ok_or_else(|| too("tests"))? = t[0];
        d.test_b[i] = t[1];
        d.ntests += 1;
    }
    for (i, o) in s.numbers("ops").as_chunks::<4>().0.iter().enumerate() {
        *d.ops.get_mut(i).ok_or_else(|| too("operations"))? = [o[0], o[1], o[2], o[3]];
        d.nops += 1;
    }
    for (i, p) in s.numbers("params").as_chunks::<3>().0.iter().enumerate() {
        *d.par_kind.get_mut(i).ok_or_else(|| too("parameters"))? = p[0];
        d.par_slot[i] = p[1];
        d.par_doc[i] = p[2];
        d.nparams += 1;
    }
    for (i, c) in s.numbers("cols").as_chunks::<3>().0.iter().enumerate() {
        *d.col_kind.get_mut(i).ok_or_else(|| too("columns"))? = c[0];
        d.col_idx[i] = c[1];
        d.col_doc[i] = c[2];
        d.ncols += 1;
    }
    for (i, o) in s.numbers("outputs").into_iter().enumerate() {
        *d.outputs.get_mut(i).ok_or_else(|| too("outputs"))? = o;
    }
    // A passed count of every row is written as `NONE` (its 32 bits' largest).
    for (i, p) in s.fields.get("passed").map_or_else(Vec::new, |v| v.trim_matches(['[', ']']).split(',').filter_map(|x| x.trim().parse::<u32>().ok()).collect()).into_iter().enumerate() {
        *d.passed.get_mut(i).ok_or_else(|| too("passed counts"))? = p;
        d.npassed += 1;
    }
    for (i, a) in s.numbers("arith").as_chunks::<4>().0.iter().enumerate() {
        *d.arith.get_mut(i).ok_or_else(|| too("arithmetic"))? = [a[0], a[1], a[2], a[3]];
    }
    if let [a, b] = s.numbers("agg")[..] {
        d.agg = [a, b];
    }
    Ok(d)
}

/// A shape's parts, by name; why it has none.
pub fn parts_of(e: &Entry) -> Result<Vec<&'static str>, String> {
    if e.slots as usize > SLOTS {
        return Err(format!("{} slots, past a class's {SLOTS}", e.slots));
    }
    let mut d = e.stages.iter().map(desc).collect::<Result<Vec<_>, String>>()?;
    // A first join keyed by constants alone is read by the program's reader, as a view's is.
    if let Some(f) = d.first_mut().filter(|f| f.form == Form::Stage && rerail_join_classes::class::first_by_consts(f.mode, f.nkeys, &f.key_kind)) {
        f.viewed = true;
    }
    if d.len() + 1 > rerail_join_classes::STEPS_MOST {
        return Err(format!("{} stages, past a class's {}", d.len(), rerail_join_classes::STEPS_MOST - 1));
    }
    rerail_join_classes::class::form_names(&d)
}

/// The chains a `RERAIL_PROF` run's report counts runs of with no class built (either site's `class unfit: `, `class::UNBUILT`), each
/// with its runs, the most run first: what `gen-classes --unfit` builds the classes of. A report's line is the count's
/// name, its time and its calls (`rerail_prof::report`); the reports of several runs are summed.
pub fn unbuilt(report: &str) -> Vec<(Vec<String>, usize)> {
    use rerail_join_classes::class::UNBUILT;
    // Either site's count (`device.class unfit: `, the program's; `setfix.class unfit: `, the walk's).
    let tag = format!("class unfit: {UNBUILT}");
    let mut runs: std::collections::BTreeMap<Vec<String>, usize> = Default::default();
    for line in report.lines() {
        let Some(at) = line.find(&tag) else { continue };
        let rest = &line[at + tag.len()..];
        let Some(chain) = rest.split_whitespace().next() else { continue };
        let words: Vec<&str> = rest.split_whitespace().collect();
        let calls = words.iter().position(|&w| w == "calls").and_then(|i| i.checked_sub(1)).and_then(|i| words[i].parse::<usize>().ok()).unwrap_or(1);
        *runs.entry(chain.split(',').map(str::to_owned).collect()).or_default() += calls;
    }
    let mut out: Vec<_> = runs.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// The chains a generated file builds (`classes::BUILT`'s lines in `file`): what `gen-classes --keep` builds again, so
/// a file made again from another catalogue or report drops none.
pub fn built(file: &str) -> Vec<Vec<String>> {
    let Some(at) = file.find("pub const BUILT") else { return Vec::new() };
    file[at..]
        .lines()
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("&["))
        .map(|l| l.trim().trim_start_matches("&[").trim_end_matches("],").split(", ").map(|w| w.trim_matches('"').to_owned()).collect())
        .collect()
}

/// The parts that read their site's data (`Site`): a class names each at its site, `Scan<D>`.
const SITED: &[&str] = &["Scan", "Probe", "Anti", "Semi", "Agg"];

/// Each shape's name and its class's parts, or why it has none.
pub type Report = Vec<(String, Result<Vec<&'static str>, String>)>;

/// The classes of the catalogue's first `top` shapes and of the chains `also`: the file (`classes.rs`), and each
/// shape's chain or why it has none.
pub fn classes(entries: &[&Entry], top: usize, also: &[Vec<String>], invocation: &str) -> (String, Report) {
    let mut report = Vec::new();
    let mut chains: Vec<Vec<String>> = also.to_vec();
    for e in entries.iter().take(top) {
        let p = parts_of(e);
        if let Ok(names) = &p {
            let c: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
            if !chains.contains(&c) {
                chains.push(c);
            }
        }
        report.push((e.name.clone(), p));
    }
    let mut f = String::new();
    f.push_str("// @generated by `join-lab gen-classes`, from the shape catalogue's first shapes by their rows: DO NOT EDIT.\n");
    if invocation.contains("--unfit ") {
        f.push_str("// And the chains a run of the engine found no class of (`--unfit`: a `RERAIL_PROF` run's report, its sites'\n// `class unfit` counts), those run `--unfit-min` times or more.\n");
    }
    f.push_str(&format!("// Made by: join-lab gen-classes {invocation}\n"));
    f.push_str("// Each chain of parts a class (`Join<(..., Emit)>`, its own type); `run` the one of a run's parts.\n\n");
    f.push_str("use crate::class::{Part as P, SLOTS};\nuse crate::site::Site;\n");
    f.push_str("use crate::parts::*;\n#[allow(unused_imports)]\nuse crate::text::*;\n#[allow(unused_imports)]\nuse crate::view::*;\n\n");
    f.push_str("/// The chains of parts a class is built of.\npub const BUILT: &[&[&str]] = &[\n");
    for c in &chains {
        f.push_str(&format!("    &[{}],\n", c.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ")));
    }
    f.push_str("];\n\n");
    f.push_str("/// `parts`' class run at its site `D`, its rows into `emit`, each step's rows in into `counts` and each part's time\n/// charged by `clock` (`Join::run_timed`): false where none is built.\n");
    f.push_str("pub fn run<D: Site, K: Clock>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {\n    match parts {\n");
    for c in &chains {
        let pat: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(a{i})") }).collect();
        let args: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "&()".to_owned() } else { format!("a{i}") }).collect();
        f.push_str(&format!(
            "        [{}] => Join::<({}, Emit<D>)>::run_timed::<SLOTS, K>(counts, clock, {}, emit),\n",
            pat.join(", "),
            c.iter().map(|n| if SITED.contains(&n.as_str()) { format!("{n}<D>") } else { n.clone() }).collect::<Vec<_>>().join(", "),
            args.join(", ")
        ));
    }
    f.push_str("        _ => return false,\n    }\n    true\n}\n");
    (f, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A generated file's chains, read back from it: those a file made of them builds.
    #[test]
    fn a_files_chains_are_read_back() {
        let f = "use x;\npub const BUILT: &[&[&str]] = &[\n    &[\"Scan\", \"Probe\"],\n    &[\"Scan\"],\n];\n\npub fn run() {}\n";
        assert_eq!(built(f), vec![vec!["Scan".to_owned(), "Probe".to_owned()], vec!["Scan".to_owned()]]);
        let (made, _) = classes(&[], 0, &built(f), "test");
        assert_eq!(built(&made), built(f), "a file made from its chains builds them");
    }

    /// A report's counts of runs with no class: each chain's runs summed over its lines, the most run first; other
    /// reasons and counts left out.
    #[test]
    fn unbuilt_chains_are_read_from_a_report() {
        let r = "  device.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       3 calls\n  device.class unfit: stage 1 (mode 2): a probe of no keys, or first        0.0 ms       9 calls\n  device.class unfit: no class of the parts Scan,Semi,Semi        0.0 ms       5 calls\n  device.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       4 calls\n  device.index scan: x by [0] @ y        0.0 ms       2 calls\n  setfix.class unfit: no class of the parts Scan,Map,Probe        0.0 ms       6 calls\n  setfix.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       1 calls\n  setfix.class unfit: a step split        0.0 ms      25 calls";
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // Either site's: the program's (`device.class`) and the walk's (`setfix.class`).
        assert_eq!(unbuilt(r), vec![(s(&["Scan", "Probe", "Anti"]), 8), (s(&["Scan", "Map", "Probe"]), 6), (s(&["Scan", "Semi", "Semi"]), 5)]);
    }
}
