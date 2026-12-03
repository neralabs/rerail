//! The class generator (the design's §4): the catalogue's first shapes by their rows (`shapes.yaml`), each one's
//! stages named as parts by the executor's own reading of a record (`rerail_join_classes::class::form_names`), and
//! a class written for each chain of parts they need: `join_classes/src/classes.rs` (the dispatch) and the class
//! crates (`native/crates/jc`), which nothing else writes.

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
/// with its runs and its walks' CPU in ms, the dearest first (then the most run): what `gen-classes --unfit` builds the
/// classes of. A report's line is the count's name, its time and its calls (`rerail_prof::report`: `NAME  12.3 ms  9
/// calls`), or a profile's (`RERAIL_PROFILE`, its stages: `12.3 ms  9  NAME`, or `count  9  NAME` with no time); the
/// reports of several runs are summed. A line with no count is one run.
pub fn unbuilt(report: &str) -> Vec<(Vec<String>, usize, f64)> {
    use rerail_join_classes::class::UNBUILT;
    // The site's count (`class::UNFIT`: `setfix.class unfit: `), and a device program's of earlier reports.
    let tag = format!("class unfit: {UNBUILT}");
    let mut runs: std::collections::BTreeMap<Vec<String>, (usize, f64)> = Default::default();
    for line in report.lines() {
        let Some(at) = line.find(&tag) else { continue };
        let rest = &line[at + tag.len()..];
        let Some(chain) = rest.split_whitespace().next() else { continue };
        let words: Vec<&str> = line.split_whitespace().collect();
        let num = |i: Option<usize>| i.and_then(|i| words.get(i)).and_then(|w| w.parse::<f64>().ok());
        // The time: the number before `ms`, in either form.
        let ms = num(words.iter().position(|&w| w == "ms").and_then(|i| i.checked_sub(1))).unwrap_or(0.0);
        // The calls: before `calls` (prof's form), else the word before the name (the profile's: after its `ms` or `count`).
        // (The words before the name's: the tag starts inside it, after its site, `setfix.`.)
        let before = &line[..at];
        let first = before.split_whitespace().count() - usize::from(!before.is_empty() && !before.ends_with(char::is_whitespace));
        let calls = num(words.iter().position(|&w| w == "calls").and_then(|i| i.checked_sub(1)))
            .or_else(|| num(first.checked_sub(1)).filter(|_| first >= 2))
            .map_or(1, |c| c as usize);
        let e = runs.entry(chain.split(',').map(str::to_owned).collect()).or_default();
        e.0 += calls;
        e.1 += ms;
    }
    let mut out: Vec<_> = runs.into_iter().map(|(c, (n, ms))| (c, n, ms)).collect();
    out.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| b.1.cmp(&a.1)).then_with(|| a.0.cmp(&b.0)));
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
        // Metal gives a kernel 31 buffers: its 7 own, and its blocks' 20 slots and their descriptors' row (`UKL_BLOCKS`,
        // decision 0749: every block it reads, each named by its descriptor in its records).
        f.push_str(&format!("\n#ifdef CLASS_{i}\n// {}, Emit: {phases} phases.\nUKL_DEFINE_KERNEL(classes, class_{i},\n", c.join(", ")));
        f.push_str(&format!("               ROBUFFER, ClassPart, parts, \"[{}]\",\n", n + 1));
        f.push_str("               RWBUFFER, int64_t,   q,     \"[queues]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  tab,   \"[the distinct rows' table]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  ctl,   \"[CTL_WORDS]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  maps,  \"[the heads' maps]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  rnd,   \"[the component's words]\",\n");
        f.push_str("               RWBUFFER, uint32_t,  tx,    \"[the texts made]\",\n");
        // Its blocks (its relations', its head's, its held rows', its atoms', its automata's, its rolling cache's, its
        // screens'), and their descriptors (`ukl/blocks.h`, decision 0749).
        f.push_str("               UKL_BLOCKS,\n");
        f.push_str("               SHARED,   uint32_t,  part,  JOIN_SGS,\n");
        // A function's capture groups' scratch, a SIMD group's (`cp_func`): only where the chain has a function.
        if c.iter().any(|p| p == "Func") {
            f.push_str("               SHARED,   uint32_t,  rxs,   JOIN_SGS * CP_RX_WORDS,\n");
        }
        f.push_str("               SHARED,   uint32_t,  base,  1,\n");
        f.push_str("               TGID0,    uint32_t,  g,     ,\n");
        f.push_str("               LID0,     uint32_t,  l,     )\n{\n");
        f.push_str("    uint32_t t = g * JOIN_TG + l, lane = l % UKL_SIMD_WIDTH;\n");
        // Each block it reads, by its descriptor or reference in its records (`device::named_blocks`).
        f.push_str("    UklBlocks AB = UKL_BLOCKS_BOUND;\n");
        for (j, p) in c.iter().enumerate() {
            if reads_block(p) {
                f.push_str(&format!("    CPB b{j} = cp_blk(&AB, parts[{j}].blk);\n"));
            }
        }
        f.push_str(&format!("    CPB h = cp_blk(&AB, parts[{n}].hblk), held = cp_blk(&AB, parts[{n}].hheld);\n"));
        f.push_str(&format!("    CPB atoms = cp_at(AB, parts[{n}].atoms_ref), autos = cp_at(AB, parts[{n}].autos_ref), vc = cp_at(AB, parts[{n}].kept_ref);\n"));
        f.push_str("    uint32_t phase = ukl_atomic_poll(&ctl[CTL_PHASE]);\n");
        f.push_str("    int64_t s[CP_SLOTS];\n    for (uint32_t c = 0u; c < CP_SLOTS; c++) s[c] = 0;\n    bool live = false;\n    CPPass pr;\n");
        let mut phase = 0;
        f.push_str("    if (phase == 0u) {\n");
        for (j, p) in c.iter().enumerate() {
            let b = format!("b{j}");
            match p.as_str() {
                "Scan" => f.push_str(&format!("        live = cp_scan(&parts[{j}], {b}, t, s, &pr CPX_ARGS CPV_ARGS);\n        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n")),
                "Filter" => f.push_str(&format!("        live = cp_filter(&parts[{j}], live, s, &pr CPV_ARGS);\n        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n")),
                "Map" => f.push_str(&format!("        if (live) cp_map(&parts[{j}], s);\n")),
                "Pass" => {}
                "Semi" => f.push_str(&format!("        live = live && cp_screen(&parts[{j}], s, AB) && cp_exists(&parts[{j}], {b}, s CPX_ARGS CPV_ARGS);\n")),
                "Anti" => f.push_str(&format!("        live = live && (!cp_screen(&parts[{j}], s, AB) || !cp_exists(&parts[{j}], {b}, s CPX_ARGS CPV_ARGS));\n")),
                "Agg" => f.push_str(&format!("        live = live && cp_agg(&parts[{j}], {b}, s, ctl, cp_screen(&parts[{j}], s, AB) CPX_ARGS CPV_ARGS);\n")),
                "MadeText" => f.push_str(&format!("        live = live && cp_made_text(&parts[{j}], s, tx, atoms, AB);\n")),
                "TextIs" | "TextOp" => f.push_str(&format!("        live = live && cp_text_op(&parts[{j}], s, tx, atoms, AB);\n")),
                "Func" => f.push_str(&format!("        live = cp_func(&parts[{j}], {b}, live, s, tx, atoms, AB, autos, vc, l, lane, rxs CPX_ARGS __UKL_ARGS);\n")),
                "Probe" => {
                    phase += 1;
                    f.push_str(&format!("        cp_probe_out(&parts[{j}], {b}, live && cp_screen(&parts[{j}], s, AB), s, q, ctl, {phase}u, l, lane, part, base CPX_ARGS CPV_ARGS);\n"));
                    f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
                    f.push_str(&format!("        live = cp_probe_in(&parts[{j}], {b}, q, ctl, {phase}u, t, s, &pr CPX_ARGS CPV_ARGS);\n"));
                    f.push_str(&format!("        cp_passed(&parts[{j}], ctl, &pr, lane __UKL_ARGS);\n"));
                }
                _ => unreachable!("a device part"),
            }
            f.push_str(&format!("        cp_count(ctl, {j}u, live, lane __UKL_ARGS);\n"));
        }
        f.push_str(&format!("        live = cp_head_texts(&parts[{n}], live, s, tx, atoms, AB);\n"));
        f.push_str(&format!("        cp_count(ctl, {n}u, live, lane __UKL_ARGS);\n"));
        phase += 1;
        f.push_str(&format!("        cp_rows_out(&parts[{n}], live, s, q, ctl, {phase}u, l, lane, part, base);\n"));
        f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
        f.push_str(&format!("        if ({}parts[{n}].lat != 0u) {{\n", if lattice { "" } else { "false && " }));
        f.push_str(&format!("            uint32_t slot = cp_lat_group(&parts[{n}], q, ctl, {phase}u, t, tab, tx, atoms, AB);\n"));
        f.push_str(&format!("            cp_lat_out(slot, q, ctl, {}u, l, lane, part, base __UKL_ARGS);\n", phase + 1));
        f.push_str("        } else {\n");
        f.push_str(&format!("            live = cp_distinct(&parts[{n}], held, q, ctl, {phase}u, t, tab, s, lane CPX_ARGS __UKL_ARGS);\n"));
        f.push_str(&format!("            cp_count(ctl, {}u, live, lane __UKL_ARGS);\n", n + 1));
        f.push_str(&format!("            cp_emit(&parts[{n}], h, live, s, l, lane, part, base CPX_ARGS);\n        }}\n"));
        if lattice {
            phase += 1;
            f.push_str(&format!("    }} else if (phase == {phase}u) {{\n"));
            f.push_str(&format!("        cp_lat_merge(&parts[{n}], h, q, ctl, {phase}u, t, tab, tx, atoms, AB CPX_ARGS);\n"));
        }
        f.push_str("    }\n");
        f.push_str(&format!("    cp_finish(ctl, q, phase, {phases}u, l);\n}}\n#endif\n"));
    }
    f
}

/// A crate the generator writes (`gen-classes --crates DIR`): its directory under `DIR` (`.` for the crate of them
/// all, `rerail-jc`), its `Cargo.toml` and its `src/lib.rs`.
pub struct Crate {
    pub dir: String,
    pub cargo: String,
    pub lib: String,
}

/// The mark of a file the generator wrote: a directory under `--crates` whose `src/lib.rs` holds it and that a file
/// made again leaves out is one of an earlier making's, removed.
pub const GENERATED: &str = "@generated by `join-lab gen-classes`";

/// The classes a crate holds at most (`jc_<families>_<n>`): a crate is compiled apart from the others, in parallel, and
/// a change to a family's part compiles again only the crates of its family's chains.
pub const CLASSES_A_CRATE: usize = 30;

/// The families of parts, each its crate's (`rerail-jp-<family>`) and its parts.
const FAMILIES: &[(&str, &[&str])] = &[
    ("scan", &["Scan", "Filter", "Map", "Pass"]),
    ("keyed", &["Probe", "Anti", "Semi"]),
    ("agg", &["Agg"]),
    ("text", &["TextLen", "SubText", "TextIs", "MadeText", "TextCmp", "TextTest", "TextOp", "Func", "Split"]),
    ("nodes", &["ViewScan", "ViewJoin", "ViewSemi", "ViewAnti", "NodeText", "Witness"]),
];

fn family(part: &str) -> &'static str {
    FAMILIES.iter().find(|(_, ps)| ps.contains(&part)).unwrap_or_else(|| panic!("{part:?} is of no family")).0
}

/// What `classes` makes: the dispatch (`classes.rs`: `BUILT`, `run`), the device's kernels (`classes.uglykl`), the
/// class crates (`Crate`s: `jc_<families>_<n>`, then `rerail-jc` of them all), and each shape's chain or why it has
/// none.
pub struct Made {
    pub file: String,
    pub kernels: String,
    pub crates: Vec<Crate>,
    pub report: Vec<(String, Result<Vec<&'static str>, String>)>,
}

/// The classes of the catalogue's first `top` shapes and of the chains `also` (`Made`). Each class is a module of its
/// own (`c<i>`, `i` its place in `BUILT`) in a crate of the chains of its families of parts (`jc_<families>_<n>`, the
/// `n`th `CLASSES_A_CRATE` of them in `BUILT`'s order), which depends on those families' crates alone.
pub fn classes(entries: &[&Entry], top: usize, also: &[Vec<String>], invocation: &str) -> Made {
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
    // Each chain's crate: its families (in `FAMILIES`' order), then its place among their chains a crate's worth.
    let fams = |c: &[String]| -> Vec<&'static str> { FAMILIES.iter().map(|f| f.0).filter(|f| c.iter().any(|n| family(n) == *f)).collect() };
    let mut seen: std::collections::BTreeMap<Vec<&'static str>, usize> = std::collections::BTreeMap::new();
    let mut fams_of: std::collections::BTreeMap<String, Vec<&'static str>> = std::collections::BTreeMap::new();
    let crate_of: Vec<String> = chains
        .iter()
        .map(|c| {
            let f = fams(c);
            let k = seen.entry(f.clone()).or_default();
            *k += 1;
            let at = format!("{}_{}", f.join("_"), (*k - 1) / CLASSES_A_CRATE + 1);
            fams_of.insert(at.clone(), f);
            at
        })
        .collect();
    let mut order: Vec<&String> = crate_of.iter().collect();
    order.sort();
    order.dedup();

    let mut f = String::new();
    f.push_str(&format!("// {GENERATED}, from the shape catalogue's first shapes by their rows: DO NOT EDIT.\n"));
    if invocation.contains("--unfit ") {
        f.push_str("// And the chains a run of the engine found no class of (`--unfit`: a `RERAIL_PROF` run's report, its sites'\n// `class unfit` counts), those run `--unfit-min` times or more whose walks took `--unfit-min-ms` ms of CPU or more\n// (`scripts/dev/add-join-classes`).\n");
    }
    f.push_str(&format!("// Made by: join-lab gen-classes {invocation}\n"));
    f.push_str("// Each chain of parts a class (`Join<(..., Emit)>`, its own type), in its crate (`rerail-jc`'s); `run` the one of\n// a run's parts.\n\n");
    f.push_str("use crate::class::Part as P;\nuse crate::parts::{Clock, EmitForm, EmitSetup, STEPS_MOST, Site};\n\n");
    f.push_str("/// The chains of parts a class is built of.\npub const BUILT: &[&[&str]] = &[\n");
    for c in &chains {
        f.push_str(&format!("    &[{}],\n", c.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ")));
    }
    f.push_str("];\n\n");
    f.push_str("/// `parts`' class run, its rows into `emit`, each step's rows in into `counts` and each part's time to its place\n");
    f.push_str("/// on `clock` (`Clock`): false where none is built. Each class is a function in a module of its own (`c<i>`, `i`\n");
    f.push_str("/// its place in `BUILT`) in a crate of its families' chains (`rerail_jc::<families>_<n>`): a build forms a codegen\n");
    f.push_str("/// unit a module, so the classes are optimized apart, in parallel.\n");
    f.push_str("pub fn run<D: Site, K: Clock, F: EmitForm>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, F>) -> bool {\n    match parts {\n");
    let mut mods: std::collections::BTreeMap<&String, String> = std::collections::BTreeMap::new();
    let mut uses: std::collections::BTreeMap<&String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    for (i, c) in chains.iter().enumerate() {
        let pat: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(a{i})") }).collect();
        let any: Vec<String> = c.iter().map(|n| if n == "Pass" { "P::Pass".to_owned() } else { format!("P::{n}(_)") }).collect();
        let args: Vec<String> = c.iter().enumerate().map(|(i, n)| if n == "Pass" { "&()".to_owned() } else { format!("a{i}") }).collect();
        // The parts that read a site's relations, indexes and rows are its own (`Site`): the class monomorphised over it.
        let types: Vec<String> = c.iter().map(|n| if matches!(n.as_str(), "Scan" | "Probe" | "Anti" | "Semi" | "Agg" | "ViewScan" | "ViewJoin" | "ViewSemi" | "ViewAnti" | "Witness") { format!("{n}<D>") } else { n.clone() }).collect();
        let at = &crate_of[i];
        f.push_str(&format!("        [{}] => rerail_jc::{at}::c{i}::run(parts, counts, clock, emit),\n", any.join(", ")));
        uses.entry(at).or_default().extend(c.iter().cloned());
        mods.entry(at).or_default().push_str(&format!(
            "\npub mod c{i} {{\n    use super::*;\n\n    pub fn run<D: Site, K: Clock, F: EmitForm>(parts: &[P<'_, D>], counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, emit: &EmitSetup<'_, F>) -> bool {{\n        let [{}] = parts else {{ return false }};\n        rerail_jp_chain::run_chain!(counts, clock; {}, (Emit<F>, emit));\n        true\n    }}\n}}\n",
            pat.join(", "),
            types.iter().zip(&args).map(|(t, a)| format!("({t}, {a})")).collect::<Vec<_>>().join(", ")
        ));
    }
    f.push_str("        _ => false,\n    }\n}\n");

    let mut crates = Vec::new();
    let mut all_deps = String::new();
    let mut all_lib = format!("//! The join classes (`join_classes`' `BUILT`), each in a crate of its families' chains.\n\n// {GENERATED}: DO NOT EDIT.\n// Made by: join-lab gen-classes {invocation}\n\n");
    for at in &order {
        let fs = &fams_of[*at];
        let name = format!("rerail-jc-{}", at.replace('_', "-"));
        let mut cargo = format!("# {GENERATED}: DO NOT EDIT.\n[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\ndescription = \"Join classes of chains of the families {}.\"\n\n[dependencies]\n", fs.join(", "));
        cargo.push_str("rerail-join-site = { path = \"../../join_site\" }\nrerail-jp-chain = { path = \"../../jp_chain\" }\nrerail-jp-emit = { path = \"../../jp_emit\" }\nrerail-jp-part = { path = \"../../jp_part\" }\n");
        let mut lib = format!("//! Join classes of chains of the families {} (`join_classes`' `BUILT`: each `c<i>` its place there).\n\n// {GENERATED}: DO NOT EDIT.\n// Made by: join-lab gen-classes {invocation}\n\n", fs.join(", "));
        lib.push_str("use rerail_join_site::Site;\nuse rerail_jp_chain::{Clock, STEPS_MOST};\nuse rerail_jp_emit::{Emit, EmitForm, EmitSetup};\nuse rerail_jp_part::{Part as P, SLOTS};\n");
        for fam in fs {
            cargo.push_str(&format!("rerail-jp-{fam} = {{ path = \"../../jp_{fam}\" }}\n"));
            let names: Vec<&String> = uses[at].iter().filter(|n| family(n) == *fam).collect();
            lib.push_str(&format!("use rerail_jp_{fam}::{{{}}};\n", names.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")));
        }
        lib.push_str(&mods[at]);
        let dir = format!("jc_{at}");
        all_deps.push_str(&format!("{name} = {{ path = \"{dir}\" }}\n"));
        all_lib.push_str(&format!("pub use rerail_jc_{at} as {at};\n"));
        crates.push(Crate { dir, cargo, lib });
    }
    crates.push(Crate {
        dir: ".".to_owned(),
        cargo: format!("# {GENERATED}: DO NOT EDIT.\n[package]\nname = \"rerail-jc\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\ndescription = \"The join classes' crates, each a module (`join_classes`' dispatch reads them here).\"\n\n[dependencies]\n{all_deps}"),
        lib: all_lib,
    });
    let kernels = kernels(&chains, invocation);
    Made { file: f, kernels, crates, report }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A generated file's chains, read back from it: those a file made of them builds.
    #[test]
    fn a_files_chains_are_read_back() {
        let f = "use x;\npub const BUILT: &[&[&str]] = &[\n    &[\"Scan\", \"Probe\"],\n    &[\"Scan\"],\n];\n\npub fn run() {}\n";
        assert_eq!(built(f), vec![vec!["Scan".to_owned(), "Probe".to_owned()], vec!["Scan".to_owned()]]);
        let made = classes(&[], 0, &built(f), "test");
        assert_eq!(built(&made.file), built(f), "a file made from its chains builds them");
        // Each family set's chains in a crate of their own: `Scan` and `Scan, Probe`'s apart.
        let dirs: Vec<&str> = made.crates.iter().map(|c| c.dir.as_str()).collect();
        assert_eq!(dirs, ["jc_scan_1", "jc_scan_keyed_1", "."]);
        assert!(made.file.contains("rerail_jc::scan_keyed_1::c0::run"));
    }

    /// A report's counts of runs with no class: each chain's runs summed over its lines, the most run first; other
    /// reasons and counts left out.
    #[test]
    fn unbuilt_chains_are_read_from_a_report() {
        let r = "  device.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       3 calls\n  device.class unfit: stage 1 (mode 2): a probe of no keys, or first        0.0 ms       9 calls\n  device.class unfit: no class of the parts Scan,Semi,Semi        0.0 ms       5 calls\n  device.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       4 calls\n  device.index scan: x by [0] @ y        0.0 ms       2 calls\n  setfix.class unfit: no class of the parts Scan,Map,Probe        0.0 ms       6 calls\n  setfix.class unfit: no class of the parts Scan,Probe,Anti        0.0 ms       1 calls\n  setfix.class unfit: a step split        0.0 ms      25 calls";
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // Either site's: the program's (`device.class`) and the walk's (`setfix.class`).
        assert_eq!(unbuilt(r), vec![(s(&["Scan", "Probe", "Anti"]), 8, 0.0), (s(&["Scan", "Map", "Probe"]), 6, 0.0), (s(&["Scan", "Semi", "Semi"]), 5, 0.0)]);
    }

    /// A profile's stages (`RERAIL_PROFILE`): a chain's walks' CPU before its runs, or a bare count; with a `RERAIL_PROF`
    /// report's line, summed; the dearest first.
    #[test]
    fn unbuilt_chains_are_read_from_a_profile_with_their_cpu() {
        let r = "      787.3 ms         9  setfix.class unfit: no class of the parts Scan,Anti,Probe,Probe\n       count        15  setfix.class unfit: no class of the parts Scan,Agg,Map\n       12.5 ms       402  setfix.class unfit: no class of the parts Scan,Anti,Map,Filter,Probe\n      4717.9 ms       177  labels.wave.labelled\n  setfix.class unfit: no class of the parts Scan,Anti,Probe,Probe        3.0 ms       1 calls";
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(unbuilt(r), vec![(s(&["Scan", "Anti", "Probe", "Probe"]), 10, 790.3), (s(&["Scan", "Anti", "Map", "Filter", "Probe"]), 402, 12.5), (s(&["Scan", "Agg", "Map"]), 15, 0.0)]);
    }
}
