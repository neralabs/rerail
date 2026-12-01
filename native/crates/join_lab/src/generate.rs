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
fn desc(s: &Stage) -> Result<Desc, String> {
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
        viewed: input == "view",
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

/// The chains a `RERAIL_PROF` run's report counts runs of with no class built (`class::UNFIT`, `class::UNBUILT`), each
/// with its runs, the most run first: what `gen-classes --unfit` builds the classes of. A report's line is the count's
/// name, its time and its calls (`rerail_prof::report`); the reports of several runs are summed.
pub fn unbuilt(report: &str) -> Vec<(Vec<String>, usize)> {
    use rerail_join_classes::class::UNBUILT;
    // The site's count (`class::UNFIT`: `setfix.class unfit: `), and a device program's of earlier reports.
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

/// The parts a chain's kernel is made of on the device (`join_classes/src/parts.uglykl`): a chain of these alone, from a
/// scan, has a kernel (`kernels`).
pub const DEVICE_PARTS: &[&str] = &["Scan", "Filter", "Map", "Pass", "Probe", "Semi", "Anti", "Agg", "MadeText", "TextIs", "TextOp", "Func"];

/// The parts that read a relation in its block: a kernel binds each one's block, in the chain's order. A function's is
/// its string join's relation's (`cp_strjoin`); a function of no relation is bound its chain's first block, unread.
fn reads_block(n: &str) -> bool {
    matches!(n, "Scan" | "Probe" | "Semi" | "Anti" | "Agg" | "Func")
}

/// The device's kernels of `chains` (each `class_<i>`, `i` its place among them: `BUILT`'s), those of the device's
/// parts alone (`DEVICE_PARTS`): the file `classes.uglykl`. A chain runs as phases, a probe ending each: each phase's
/// parts fused over a binding a lane, its rows out counted a part at a time (`CTL_COUNT`), and a fused part's passed
/// counts (`cp_passed`); the distinct phase's the head's rows made distinct, less those the head holds already (`cp_distinct`), then written (`cp_emit`).
/// Into a lattice head (`ClassPart::lat`) the distinct phase groups them by key (`cp_lat_group`), and one more phase
/// folds each key's best into the head (`cp_lat_merge`); a set head's chain ends before it.
pub fn kernels(chains: &[Vec<String>], invocation: &str) -> String {
    let mut f = String::new();
    f.push_str("// @generated by `join-lab gen-classes`, from the chains the CPU's classes are of (`classes.rs`'s `BUILT`): DO NOT EDIT.\n");
    f.push_str(&format!("// Made by: join-lab gen-classes {invocation}\n"));
    f.push_str("// A chain's kernel (`class_<i>`, `i` its place in `BUILT`) of the device's parts (`parts.uglykl`), compiled alone where\n");
    f.push_str("// `CLASS_<i>` is defined (`device::source`).\n");
    for (i, c) in chains.iter().enumerate() {
        if c.first().map(String::as_str) != Some("Scan") || !c.iter().all(|n| DEVICE_PARTS.contains(&n.as_str())) {
            continue;
        }
        let n = c.len();
        // A phase a probe, the distinct one: the head's rows made distinct (`cp_distinct`) and written; and a lattice
        // head's merge, where the control words have a phase for it (8: `device::LATTICE_PROBES` probes at most).
        let lattice = c.iter().filter(|p| *p == "Probe").count() <= rerail_join_classes::device::LATTICE_PROBES;
        let phases = 2 + c.iter().filter(|p| *p == "Probe").count() + usize::from(lattice);
        // Metal gives a kernel 31 buffers: its relations' blocks, its 12 own, and the atoms blocks' 8 slots and their
        // descriptors' row.
        let blocks = c.iter().filter(|p| reads_block(p)).count();
        assert!(blocks + 12 + 9 <= 31, "chain {i} ({}) reads {blocks} blocks: past a kernel's 31 buffers", c.join(", "));
        f.push_str(&format!("\n#ifdef CLASS_{i}\n// {}, Emit: {phases} phases.\nUKL_DEFINE_KERNEL(classes, class_{i},\n", c.join(", ")));
        for (j, p) in c.iter().enumerate() {
            if reads_block(p) {
                f.push_str(&format!("               ROBUFFER, uint8_t,   b{j},    \"[its relation's block]\",\n"));
            }
        }
        f.push_str("               RWBUFFER, uint8_t,   h,     \"[the head's block]\",\n");
        f.push_str("               ROBUFFER, uint8_t,   held,  \"[the block of the rows the head holds]\",\n");
        f.push_str(&format!("               ROBUFFER, ClassPart, parts, \"[{}]\",\n", n + 1));
        f.push_str("               RWBUFFER, int64_t,   q,     \"[queues]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  tab,   \"[the distinct rows' table]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  ctl,   \"[CTL_WORDS]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  maps,  \"[the heads' maps]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  rnd,   \"[the component's words]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  tx,    \"[the texts made]\",\n");
        f.push_str("               ROBUFFER, uint8_t,   atoms, \"[the atoms' directory]\",\n");
        // The atoms blocks its runs are in, and their descriptors (`ukl/blocks.h`, decision 0749).
        f.push_str("               UKL_BLOCKS8,\n");
        f.push_str("               ROBUFFER, uint8_t,   autos, \"[the automata]\",\n");
        f.push_str("               RWBUFFER, uint8_t,   vc,    \"[the store's one rolling cache]\",\n");
        f.push_str("               SHARED,   uint32_t,  part,  JOIN_SGS,\n");
        // A function's capture groups' scratch, a SIMD group's (`cp_func`): only where the chain has a function.
        if c.iter().any(|p| p == "Func") {
            f.push_str("               SHARED,   uint32_t,  rxs,   JOIN_SGS * CP_RX_WORDS,\n");
        }
        f.push_str("               SHARED,   uint32_t,  base,  1,\n");
        f.push_str("               TGID0,    uint32_t,  g,     ,\n");
        f.push_str("               LID0,     uint32_t,  l,     )\n{\n");
        f.push_str("    uint32_t t = g * JOIN_TG + l, lane = l % UKL_SIMD_WIDTH;\n");
        f.push_str("    uint32_t phase = ukl_atomic_poll(&ctl[CTL_PHASE]);\n");
        f.push_str("    int64_t s[CP_SLOTS];\n    for (uint32_t c = 0u; c < CP_SLOTS; c++) s[c] = 0;\n    bool live = false;\n    CPPass pr;\n");
        let mut phase = 0;
        f.push_str("    if (phase == 0u) {\n");
        for (j, p) in c.iter().enumerate() {
            let b = format!("(CPB)b{j}");
            match p.as_str() {
                "Scan" => f.push_str(&format!("        live = cp_scan(&parts[{j}], {b}, t, s, &pr CPX_ARGS);\n        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n")),
                "Filter" => f.push_str(&format!("        live = cp_filter(&parts[{j}], live, s, &pr);\n        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n")),
                "Map" => f.push_str(&format!("        if (live) cp_map(&parts[{j}], s);\n")),
                "Pass" => {}
                "Semi" => f.push_str(&format!("        live = live && cp_screen(&parts[{j}], s, UKL_BLOCKS8_BOUND) && cp_exists(&parts[{j}], {b}, s CPX_ARGS);\n")),
                "Anti" => f.push_str(&format!("        live = live && (!cp_screen(&parts[{j}], s, UKL_BLOCKS8_BOUND) || !cp_exists(&parts[{j}], {b}, s CPX_ARGS));\n")),
                "Agg" => f.push_str(&format!("        live = live && cp_agg(&parts[{j}], {b}, s, ctl, cp_screen(&parts[{j}], s, UKL_BLOCKS8_BOUND) CPX_ARGS);\n")),
                "MadeText" => f.push_str(&format!("        live = live && cp_made_text(&parts[{j}], s, tx, (CPB)atoms, UKL_BLOCKS8_BOUND);\n")),
                "TextIs" | "TextOp" => f.push_str(&format!("        live = live && cp_text_op(&parts[{j}], s, tx, (CPB)atoms, UKL_BLOCKS8_BOUND);\n")),
                "Func" => f.push_str(&format!("        live = cp_func(&parts[{j}], {b}, live, s, tx, (CPB)atoms, UKL_BLOCKS8_BOUND, (CPB)autos, (CPB)vc, l, lane, rxs CPX_ARGS __UKL_ARGS);\n")),
                "Probe" => {
                    phase += 1;
                    f.push_str(&format!("        cp_probe_out(&parts[{j}], {b}, live && cp_screen(&parts[{j}], s, UKL_BLOCKS8_BOUND), s, q, ctl, {phase}u, l, lane, part, base CPX_ARGS);\n"));
                    f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
                    f.push_str(&format!("        live = cp_probe_in(&parts[{j}], {b}, q, ctl, {phase}u, t, s, &pr CPX_ARGS);\n"));
                    f.push_str(&format!("        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n"));
                }
                _ => unreachable!("a device part"),
            }
            f.push_str(&format!("        cp_count(ctl, {j}u, live, lane __UKL_ARGS);\n"));
        }
        f.push_str(&format!("        live = cp_head_texts(&parts[{n}], live, s, tx, (CPB)atoms);\n"));
        f.push_str(&format!("        cp_count(ctl, {n}u, live, lane __UKL_ARGS);\n"));
        phase += 1;
        f.push_str(&format!("        cp_rows_out(&parts[{n}], live, s, q, ctl, {phase}u, l, lane, part, base);\n"));
        f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
        f.push_str(&format!("        if ({}parts[{n}].lat != 0u) {{\n", if lattice { "" } else { "false && " }));
        f.push_str(&format!("            uint32_t slot = cp_lat_group(&parts[{n}], q, ctl, {phase}u, t, tab, tx, (CPB)atoms, UKL_BLOCKS8_BOUND);\n"));
        f.push_str(&format!("            cp_lat_out(slot, q, ctl, {}u, l, lane, part, base __UKL_ARGS);\n", phase + 1));
        f.push_str("        } else {\n");
        f.push_str(&format!("            live = cp_distinct(&parts[{n}], (CPB)held, q, ctl, {phase}u, t, tab, s, lane CPX_ARGS __UKL_ARGS);\n"));
        f.push_str(&format!("            cp_count(ctl, {}u, live, lane __UKL_ARGS);\n", n + 1));
        f.push_str(&format!("            cp_emit(&parts[{n}], (CPB)h, live, s, l, lane, part, base CPX_ARGS);\n        }}\n"));
        if lattice {
            phase += 1;
            f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
            f.push_str(&format!("        cp_lat_merge(&parts[{n}], (CPB)h, q, ctl, {phase}u, t, tab, tx, (CPB)atoms, UKL_BLOCKS8_BOUND CPX_ARGS);\n"));
        }
        f.push_str("    }\n");
        f.push_str(&format!("    cp_finish(ctl, q, phase, {phases}u, l);\n}}\n#endif\n"));
    }
    f
}

/// The classes of the catalogue's first `top` shapes and of the chains `also`: the file (`classes.rs`), the device's
/// kernels of the same chains (`classes.uglykl`, `kernels`), and each shape's chain or why it has none.
#[allow(clippy::type_complexity)]
pub fn classes(entries: &[&Entry], top: usize, also: &[Vec<String>], invocation: &str) -> (String, String, Vec<(String, Result<Vec<&'static str>, String>)>) {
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
    if invocation.contains("--unfit ") {
        f.push_str("// And the chains a run of the engine found no class of (`--unfit`: a `RERAIL_PROF` run's report, its sites'\n// `class unfit` counts), those run `--unfit-min` times or more.\n");
    }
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
    f.push_str("/// on `clock` (`Clock`): false where none is built. Each class is a function in a module of its own (`c<i>`, `i`\n");
    f.push_str("/// its place in `BUILT`): a build forms a codegen unit a module, so the classes are optimized apart, in parallel;\n");
    f.push_str("/// in one module they were one unit, one thread, past 30 minutes at opt-level 3.\n");
    f.push_str("pub fn run<D: Site, K: Clock>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {\n    match parts {\n");
    let mut mods = String::new();
    for (i, c) in chains.iter().enumerate() {
        let pat: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(a{i})") }).collect();
        let any: Vec<String> = c.iter().map(|n| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(_)") }).collect();
        let args: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "&()".to_owned() } else { format!("a{i}") }).collect();
        // The parts that read a site's relations, indexes and rows are its own (`Site`): the class monomorphised over it.
        let types: Vec<String> = c.iter().map(|n| if matches!(n.as_str(), "Scan" | "Probe" | "Anti" | "Semi" | "Agg" | "ViewScan" | "ViewJoin" | "ViewSemi" | "ViewAnti" | "Witness") { format!("{n}<D>") } else { n.clone() }).collect();
        f.push_str(&format!("        [{}] => c{i}::run(parts, counts, clock, emit),\n", any.join(", ")));
        mods.push_str(&format!(
            "\nmod c{i} {{\n    use super::*;\n\n    #[inline(never)]\n    pub(super) fn run<D: Site, K: Clock>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, D>) -> bool {{\n        let [{}] = parts else {{ return false }};\n        crate::parts::run_chain!(counts, clock; {}, (Emit<D>, emit));\n        true\n    }}\n}}\n",
            pat.join(", "),
            types.iter().zip(&args).map(|(t, a)| format!("({t}, {a})")).collect::<Vec<_>>().join(", ")
        ));
    }
    f.push_str("        _ => false,\n    }\n}\n");
    f.push_str(&mods);
    let k = kernels(&chains, invocation);
    (f, k, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A generated file's chains, read back from it: those a file made of them builds.
    #[test]
    fn a_files_chains_are_read_back() {
        let f = "use x;\npub const BUILT: &[&[&str]] = &[\n    &[\"Scan\", \"Probe\"],\n    &[\"Scan\"],\n];\n\npub fn run() {}\n";
        assert_eq!(built(f), vec![vec!["Scan".to_owned(), "Probe".to_owned()], vec!["Scan".to_owned()]]);
        let (made, _, _) = classes(&[], 0, &built(f), "test");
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
