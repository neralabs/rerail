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
    for (i, k) in s.numbers("keys").chunks_exact(3).enumerate() {
        *d.key_kind.get_mut(i).ok_or_else(|| too("keys"))? = k[0];
        d.key_slot[i] = k[1];
        d.key_rcol[i] = k[2];
        d.nkeys += 1;
    }
    for (i, b) in s.numbers("binds").chunks_exact(3).enumerate() {
        *d.bind_slot.get_mut(i).ok_or_else(|| too("binds"))? = b[0];
        d.bind_kind[i] = b[1];
        d.bind_idx[i] = b[2];
        d.nbinds += 1;
    }
    for (i, t) in s.numbers("tests").chunks_exact(2).enumerate() {
        *d.test_a.get_mut(i).ok_or_else(|| too("tests"))? = t[0];
        d.test_b[i] = t[1];
        d.ntests += 1;
    }
    for (i, o) in s.numbers("ops").chunks_exact(4).enumerate() {
        *d.ops.get_mut(i).ok_or_else(|| too("operations"))? = [o[0], o[1], o[2], o[3]];
        d.nops += 1;
    }
    for (i, p) in s.numbers("params").chunks_exact(3).enumerate() {
        *d.par_kind.get_mut(i).ok_or_else(|| too("parameters"))? = p[0];
        d.par_slot[i] = p[1];
        d.par_doc[i] = p[2];
        d.nparams += 1;
    }
    for (i, c) in s.numbers("cols").chunks_exact(3).enumerate() {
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
    for (i, a) in s.numbers("arith").chunks_exact(4).enumerate() {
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

/// The classes of the catalogue's first `top` shapes and of the chains `also`: the file (`classes.rs`), and each
/// shape's chain or why it has none.
pub fn classes(entries: &[&Entry], top: usize, also: &[Vec<String>], invocation: &str) -> (String, Vec<(String, Result<Vec<&'static str>, String>)>) {
    let mut report = Vec::new();
    for c in also {
        if let Some(n) = c.iter().find(|n| !rerail_join_classes::class::PART_NAMES.contains(&n.as_str())) {
            panic!("--also {}: {n:?} is no part's name", c.join(","));
        }
    }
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
    f.push_str(&format!("// Made by: join-lab gen-classes {invocation}\n"));
    f.push_str("// Each chain of parts a class (`Join<(..., Emit)>`, its own type); `run` the one of a run's parts.\n\n");
    f.push_str("use crate::class::{Part as P, SLOTS};\n");
    f.push_str("use crate::parts::*;\n#[allow(unused_imports)]\nuse crate::text::*;\n#[allow(unused_imports)]\nuse crate::view::*;\n\n");
    f.push_str("/// The chains of parts a class is built of.\npub const BUILT: &[&[&str]] = &[\n");
    for c in &chains {
        f.push_str(&format!("    &[{}],\n", c.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ")));
    }
    f.push_str("];\n\n");
    f.push_str("/// `parts`' class run, its rows into `emit`, each step's rows in into `counts` and each part's time to its place\n");
    f.push_str("/// on `clock` (`Clock`): false where none is built.\n");
    f.push_str("pub fn run<D: Site, K: Clock>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {\n    match parts {\n");
    for c in &chains {
        let pat: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(a{i})") }).collect();
        let args: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "&()".to_owned() } else { format!("a{i}") }).collect();
        // The parts that read a site's relations, indexes and rows are its own (`Site`): the class monomorphised over it.
        let types: Vec<String> = c.iter().map(|n| if matches!(n.as_str(), "Scan" | "Probe" | "Anti" | "Semi" | "Agg" | "ViewScan" | "ViewJoin" | "ViewSemi" | "ViewAnti" | "Witness") { format!("{n}<D>") } else { n.clone() }).collect();
        f.push_str(&format!(
            "        [{}] => Join::<({}, Emit<D>)>::run_clocked::<SLOTS, K>(counts, clock, {}, emit),\n",
            pat.join(", "),
            types.join(", "),
            args.join(", ")
        ));
    }
    f.push_str("        _ => return false,\n    }\n    true\n}\n");
    (f, report)
}
