//! Moved from `profile.rs` by the crate split (tools/cratify/moves.tsv).

use super::*;

/// The engine stratum `key` ran on, and why (the first reason given; one loop per call).
/// Records where native stratum `key` ran (`plan::placement`), its shape, the work it did and the CPU it took.
pub fn placed(key: &str, p: &crate::code_rule_dsl::logic::plan::placement::Placement, shape: &crate::code_rule_dsl::logic::plan::placement::Shape, work: u64, cpu: f64, device: Option<&DeviceReport>) {
    if !on() {
        return;
    }
    let mut state = super::state();
    let t = state.placements.entry(key.to_owned()).or_default();
    t.runs += 1;
    let ran = match device {
        Some(d) if d.refused.is_none() => {
            t.gpu.add(&GpuTotal {
                runs: 1,
                rules: u64::from(d.rules),
                stages: u64::from(d.stages),
                submissions: u64::from(d.submissions),
                dispatches: u64::from(d.dispatches),
                reruns: u64::from(d.reruns),
                gpu: d.gpu_seconds,
                encode: d.encode_cpu,
                wait: d.wait_cpu,
                wait_wall: d.wait_wall,
                decode: d.decode_cpu,
                in_place: u64::from(d.in_place),
                sorts: u64::from(d.sorts),
                sort_hits: u64::from(d.sort_hits),
                rows: d.rows,
                distinct: d.distinct,
                placed: d.placed,
                bindings: d.bindings,
                made: d.made,
                waved: u64::from(d.waved),
                arena_reruns: u64::from(d.arena_reruns),
                levels: u64::from(d.levels),
                screened: u64::from(d.screened),
                rounds: u64::from(d.rounds),
                handed: u64::from(d.handed),
            });
            true
        }
        Some(d) => {
            t.refused = d.refused.clone();
            false
        }
        None => false,
    };
    t.on_gpu += u64::from(ran);
    if ran {
        t.gpu_cpu += cpu;
        t.gpu_work += work;
        for (t, v) in t.gpu_terms.iter_mut().zip(p.terms.array()) {
            *t += v;
        }
    }
    t.gpu_cheaper += u64::from(p.gpu_cheaper);
    t.placed_device += u64::from(p.gpu);
    t.device |= p.device;
    t.forms = shape.forms.iter().map(|f| f.name()).collect();
    t.missing = p.missing.iter().map(|f| f.name()).collect();
    t.lacking = shape.lacking();
    t.planned_work += shape.work;
    t.planned_scanned += shape.scanned.min(shape.work).max(0.0);
    t.steps += shape.steps as u64;
    t.rules += shape.rules as u64;
    t.work += work;
    t.cpu_estimate += p.cpu_s;
    t.gpu_estimate += p.gpu_s;
    t.cpu += cpu;
    for c in &p.joins {
        use crate::code_rule_dsl::logic::plan::placement::JoinForm;
        let chosen = match c.form {
            JoinForm::Index => c.index_s,
            JoinForm::Probe => c.probe_s.unwrap_or(c.index_s),
            JoinForm::Tile => c.tile_s.unwrap_or(c.index_s),
        };
        let e = &mut t.joins[c.form as usize];
        e.0 += 1;
        if c.index_s < JOIN_ESTIMATE_CAP {
            e.1 += c.index_s;
            e.2 += chosen;
        } else {
            e.3 += 1;
        }
    }
}

/// Where the native strata ran (decision 0095): how many on each backend, the strata the GPU would run cheaper and
/// the forms it lacks for them, by their CPU. What the device must take on next, and what it would save.
pub(in crate::code_rule_dsl) fn placements(r: &mut String, state: &State) {
    use crate::code_rule_dsl::logic::plan::placement::gpu_price;
    let all = &state.placements;
    if all.is_empty() {
        return;
    }
    let runs: u64 = all.values().map(|t| t.runs).sum();
    let gpu: u64 = all.values().map(|t| t.on_gpu).sum();
    let cpu: f64 = all.values().map(|t| t.cpu).sum();
    let device = all.values().any(|t| t.device);
    let _ = writeln!(
        r,
        "\n== Placement (decision 0095): {} strata, {runs} runs; {gpu} runs on the GPU, {} on the CPU ({cpu:.2} s CPU); binding {}",
        all.len(),
        runs - gpu,
        if device { "Metal" } else { "CPU" }
    );
    {
        use crate::code_rule_dsl::logic::plan::placement::{CPU_PER_STRATUM, CPU_PER_WORK, gpu_bias};
        let _ = writeln!(r, "Prices: CPU measured ({:.0} ns a unit of planned work, {:.2} ms a stratum); GPU: each join step on its device form (the relational lab's measures), each run, stage, index and input read at the host's measured cost, no copies (decision 0325 step 6); the GPU taken while under {} times the CPU's price (decision 0321).", CPU_PER_WORK * 1e9, CPU_PER_STRATUM * 1e3, gpu_bias());
    }
    device_strata(r, all);
    // The strata whose GPU price was within its bias in at least one run, and that did not run there.
    let cheaper: Vec<(&String, &PlacedTotal)> = all.iter().filter(|(_, t)| t.gpu_cheaper > t.on_gpu).collect();
    let cheaper_cpu: f64 = cheaper.iter().map(|(_, t)| t.cpu).sum();
    // The GPU priced at the work each stratum did, not the work planned: a planned estimate can be far off (a cross
    // product priced at 10^20 rows that met none).
    let at_work = |t: &PlacedTotal| gpu_price(t.runs, t.work as f64);
    let cheaper_gpu: f64 = cheaper.iter().map(|(_, t)| at_work(t)).sum();
    let _ = writeln!(r, "The GPU's price was within its bias for {} strata it did not run: {cheaper_cpu:.2} s CPU taken, against {cheaper_gpu:.2} s on the GPU at the work they did.", cheaper.len());
    // Strata whose planned work is off by 10x or more, either way, by their CPU: the placement read a wrong price, and
    // the join order likely came from the same estimate.
    let off = |t: &PlacedTotal| {
        let (p, w) = (t.planned_work.max(1.0), (t.work as f64).max(1.0));
        w / p >= 10.0 || p / w >= 10.0
    };
    let (under, over) = all.values().filter(|t| off(t)).fold(((0u64, 0.0), (0u64, 0.0)), |(u, o), t| {
        if (t.work as f64) > t.planned_work { ((u.0 + 1, u.1 + t.cpu), o) } else { (u, (o.0 + 1, o.1 + t.cpu)) }
    });
    let _ = writeln!(r, "Planned work off by 10x or more: {} strata under (did more, {:.2} s CPU), {} over (did less, {:.2} s CPU); marked ! below.", under.0, under.1, over.0, over.1);
    // By the form the GPU lacks: a stratum counts under each form it lacks.
    let mut by: BTreeMap<&str, (u64, f64)> = BTreeMap::new();
    for (_, t) in &cheaper {
        for f in &t.missing {
            let e = by.entry(f).or_default();
            e.0 += 1;
            e.1 += t.cpu;
        }
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
    let _ = writeln!(r, "GPU support missing, by form (a stratum counts under each form it lacks):");
    let _ = writeln!(r, "{:>9} {:>7}  form", "cpu s", "strata");
    for (f, (n, c)) in &by {
        let _ = writeln!(r, "{c:>9.3} {n:>7}  {f}");
    }
    // The strata themselves, costliest first.
    let mut top = cheaper.clone();
    top.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
    // Each join step on the form its prices chose (the lab's measured device prices): what the device's joins would
    // take on, in strata the device runs once it has their other forms.
    let joins: Vec<(u64, f64, f64, u64)> = (0..3).map(|f| all.values().fold((0, 0.0, 0.0, 0), |a, t| (a.0 + t.joins[f].0, a.1 + t.joins[f].1, a.2 + t.joins[f].2, a.3 + t.joins[f].3))).collect();
    if joins.iter().any(|j| j.0 > 0) {
        use crate::code_rule_dsl::logic::plan::placement::JoinForm;
        let _ = writeln!(r, "Join steps by the form their prices choose (estimates; the device's prices measured by the relational lab; steps estimated over {JOIN_ESTIMATE_CAP:.0} s counted, not summed):");
        let _ = writeln!(r, "{:>9} {:>10} {:>10} {:>9}  form", "steps", "index s", "chosen s", "over cap");
        for (f, form) in [JoinForm::Index, JoinForm::Probe, JoinForm::Tile].into_iter().enumerate() {
            let _ = writeln!(r, "{:>9} {:>10.3} {:>10.3} {:>9}  {}", joins[f].0, joins[f].1, joins[f].2, joins[f].3, form.name());
        }
    }
    let _ = writeln!(r, "Costliest strata the GPU would run cheaper:");
    let _ = writeln!(r, "{:>8} {:>8} {:>12} {:>12} {:>5}  stratum: forms (missing on the GPU)", "cpu s", "gpu s", "planned", "work", "runs");
    for (key, t) in top.iter().take(20) {
        let mark = if off(t) { "!" } else { " " };
        let _ = writeln!(r, "{:>8.3} {:>8.4} {:>12.0} {:>11}{mark} {:>5}  {}: {} (missing {})", t.cpu, at_work(t), t.planned_work, t.work, t.runs, short(key, 60), t.forms.join(", "), t.missing.join(", "));
    }
}

/// Where the process's CPU went, by thread: the spans measure their own thread's CPU, so a worker's is under a span
/// only where it opens one (`span_at`). Threads by name, digits folded (a pool's threads are one line). `gaps` are
/// read before the profile's state is held: reading them takes each thread's account, and a span that closes holds its
/// thread's account while it takes the state.
fn cpu_by_thread(r: &mut String, threads: &super::Threads, gaps: &[super::Gap]) {
    let covered: f64 = threads.rows.iter().map(|t| t.covered).sum();
    let _ = writeln!(
        r,
        "\n== CPU by thread: process {:.2} s; under spans {:.2} s ({:.0}%), outside every span {:.2} s",
        threads.process,
        covered,
        100.0 * covered / threads.process.max(1e-9),
        (threads.process - covered).max(0.0)
    );
    let mut groups: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    for t in &threads.rows {
        let name: String = t.name.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect();
        let g = groups.entry(name).or_default();
        g.0 += 1;
        g.1 += t.cpu;
        g.2 += t.covered;
    }
    let mut by: Vec<_> = groups.into_iter().filter(|(_, g)| g.1 >= 0.005).collect();
    by.sort_by(|a, b| (b.1.1 - b.1.2).total_cmp(&(a.1.1 - a.1.2)));
    let _ = writeln!(r, "{:>9} {:>9} {:>9} {:>8}  thread", "cpu s", "spans s", "outside s", "threads");
    for (name, (n, cpu, cov)) in by.iter().take(20) {
        let _ = writeln!(r, "{cpu:>9.2} {cov:>9.2} {:>9.2} {n:>8}  {name}", (cpu - cov).max(0.0));
    }
    // By the spans' last steps: a pool's items share them wherever they were started (gaps.tsv has the paths).
    let mut by: BTreeMap<(&str, &str), (f64, usize)> = BTreeMap::new();
    for g in gaps {
        let e = by.entry((last_step(&g.after), last_step(&g.before))).or_default();
        e.0 += g.cpu;
        e.1 += 1;
    }
    let mut by: Vec<_> = by.into_iter().filter(|(_, (cpu, _))| *cpu >= 0.01).collect();
    by.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    if !by.is_empty() {
        let total: f64 = gaps.iter().map(|g| g.cpu).sum();
        let _ = writeln!(r, "Outside every span, between a thread's spans: {total:.2} s (the outermost span that closed -> the next that opened, by");
        let _ = writeln!(r, "their last steps; on a pool's threads, its own work between items: stealing, splitting, spinning; gaps.tsv):");
        let _ = writeln!(r, "{:>9} {:>7}  closed -> opened", "cpu s", "paths");
        for ((after, before), (cpu, n)) in by.iter().take(12) {
            let _ = writeln!(r, "{cpu:>9.2} {n:>7}  {after} -> {before}");
        }
    }
}

/// A span path's last step.
fn last_step(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The spans as a tree: each under its parent (its path less the last part, when that span was recorded; a root
/// otherwise), children by CPU; below the roots, spans under 0.1% of `all` are left out (the tables keep them). The
/// children are grouped in one pass: a scan of every span per node printed is quadratic in a run's ~100k spans.
pub(super) fn span_tree(r: &mut String, spans: &BTreeMap<String, SpanTotal>, all: f64) {
    let mut kids: std::collections::HashMap<Option<&str>, Vec<(&String, &SpanTotal)>> = Default::default();
    for (p, t) in spans {
        let parent = p.rsplit_once('/').map(|(par, _)| par).filter(|par| spans.contains_key(*par));
        kids.entry(parent).or_default().push((p, t));
    }
    for v in kids.values_mut() {
        v.sort_by(|a, b| b.1.total.total_cmp(&a.1.total));
    }
    fn walk(r: &mut String, kids: &std::collections::HashMap<Option<&str>, Vec<(&String, &SpanTotal)>>, parent: Option<&str>, depth: usize, all: f64) {
        for &(p, t) in kids.get(&parent).map_or(&[][..], Vec::as_slice) {
            if t.total < all * 0.001 && depth > 0 {
                continue;
            }
            let _ = writeln!(r, "{:>9.3} {:>9.3} {:>5.1}% {:>9}  {}{}", t.total, t.own, 100.0 * t.total / all.max(1e-9), t.calls, "  ".repeat(depth), short(last_step(p), 100));
            walk(r, kids, Some(p), depth + 1, all);
        }
    }
    walk(r, &kids, None, 0, all);
}

/// The report, and the tables, into `dir`. `header`: what was run (lines put first).
pub fn write(dir: &Path, header: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let threads = super::threads();
    let mut threads_tsv = String::from("thread\tcpu_s\tunder_spans_s\toutside_spans_s\n");
    for t in &threads.rows {
        let _ = writeln!(threads_tsv, "{}\t{:.4}\t{:.4}\t{:.4}", t.name, t.cpu, t.covered, (t.cpu - t.covered).max(0.0));
    }
    std::fs::write(dir.join("threads.tsv"), threads_tsv)?;
    let mut gaps_tsv = String::from("after\tbefore\tcpu_s\n");
    let gaps = super::gaps();
    for g in &gaps {
        let _ = writeln!(gaps_tsv, "{}\t{}\t{:.4}", g.after, g.before, g.cpu);
    }
    std::fs::write(dir.join("gaps.tsv"), gaps_tsv)?;
    let state = super::merged();
    let mut spans_tsv = String::from("path\tcalls\tcpu_s\town_s\talloc_bytes\town_alloc_bytes\tfreed_bytes\tpeak_rise_bytes\town_peak_rise_bytes\tcycles\town_cycles\tinstructions\town_instructions\n");
    for (p, t) in &state.spans {
        let _ = writeln!(spans_tsv, "{p}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", t.calls, t.total, t.own, t.alloc, t.own_alloc, t.freed, t.rise, t.own_rise, t.cycles, t.own_cycles, t.instructions, t.own_instructions);
    }
    std::fs::write(dir.join("spans.tsv"), spans_tsv)?;
    std::fs::write(dir.join("memory.tsv"), memory::sampled_tsv())?;
    let _ = std::fs::write(dir.join("heap.tsv"), memory::heap_tsv());
    if !rerail_prof::heap::snapshot_frames().is_empty() || std::env::var_os("RERAIL_HEAP_FRAMES").is_some() { let _ = std::fs::write(dir.join("heap-frames.tsv"), memory::heap_frames_tsv()); }
    let mut sql: Vec<_> = state.sql.iter().collect();
    sql.sort_by_key(|(_, s)| std::cmp::Reverse(s.ns));
    let mut sql_tsv = String::from("span\truns\tms\tvm_steps\tfullscan_steps\tsorts\tautoindex_rows\tsql\n");
    for ((p, text), s) in &sql {
        let _ = writeln!(sql_tsv, "{p}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{text}", s.runs, s.ns as f64 / 1e6, s.vm, s.scan, s.sort, s.autoindex);
    }
    std::fs::write(dir.join("sql.tsv"), sql_tsv)?;
    let work = |steps: &Vec<(u64, u64)>| super::plan_work(steps);
    let mut native: Vec<_> = state.native.iter().collect();
    native.sort_by_key(|(_, s)| std::cmp::Reverse(work(s)));
    let mut native_tsv = String::from("span\twork\tsteps_in_out\tplan\tcpu_s\tsteps_cpu_ms\n");
    for ((p, plan), steps) in &native {
        let s: Vec<String> = steps.iter().map(|(a, b)| format!("{a}:{b}")).collect();
        let cpu = state.native_cpu.get(&(p.clone(), plan.clone())).copied().unwrap_or(0.0);
        // Per step, and last the head's rows made (`setfix::step_cpu`): empty where the steps were not timed.
        let stepped: Vec<String> = state.native_step_cpu.get(&(p.clone(), plan.clone())).map_or_else(Vec::new, |c| c.iter().map(|c| format!("{:.3}", c * 1e3)).collect());
        let _ = writeln!(native_tsv, "{p}\t{}\t{}\t{plan}\t{cpu:.4}\t{}", work(steps), s.join(","), stepped.join(","));
    }
    std::fs::write(dir.join("native.tsv"), native_tsv)?;
    // Per join and step, its `Rows::each` calls' shapes (`setfix::SHAPES`), where counted.
    let mut shapes_tsv = String::from("span\tjoin\tstep\tcalls_gather\tcalls_walk\tcalls_list0\tcands_gather\tcands_walk\tcands_list0\trange\tslice\towned\tshared\truns\tpending\tread\tstream\tn0\tn1\tn2_3\tn4_15\tn16_255\tn256_\tm0\tm1\tm2_\tdirect\tto_head\tto_lookup\tto_other\tr_other\tr_view\tr_derived_part_key\tr_derived_no_index\tasks_new\tasks_adjacent\tasks_spread\tasks_earlier_run\tcands_new\tcands_adjacent\tcands_spread\tcands_earlier_run\tasks_chunk_shared\tasks_same_chunk\tfactored\tstep_ns\n");
    for ((p, join), steps) in &state.native_shapes {
        for (i, c) in steps.iter().enumerate() {
            if c.iter().all(|&x| x == 0) {
                continue;
            }
            let cs: Vec<String> = c.iter().map(u64::to_string).collect();
            let _ = writeln!(shapes_tsv, "{p}\t{join}\t{i}\t{}", cs.join("\t"));
        }
    }
    std::fs::write(dir.join("native_shapes.tsv"), shapes_tsv)?;
    // The join program's shapes (the join lab's catalogue), by their rows walked, most first: each its form, the
    // joins it ran for, and per stage the rows into it and out of it.
    let mut joins: Vec<_> = state.join_shapes.iter().collect();
    joins.sort_by_key(|(name, t)| (std::cmp::Reverse(t.stages.iter().map(|r| r[0]).sum::<u64>()), (*name).clone()));
    let mut yaml = String::from("# The join program's shapes (rerail_join_shapes), by rows into their stages, most first.\n");
    for (name, t) in joins {
        let _ = writeln!(yaml, "- shape: {name}\n  runs: {}", t.runs);
        yaml.push_str(&t.form);
        let rows: Vec<String> = t.stages.iter().map(|[i, o]| format!("[{i}, {o}]")).collect();
        let _ = writeln!(yaml, "  rows_in_out: [{}]", rows.join(", "));
        let _ = writeln!(yaml, "  instances:");
        for ((span, head), n) in &t.instances {
            let _ = writeln!(yaml, "    - {{span: {span:?}, head: {head:?}, runs: {n}}}");
        }
    }
    std::fs::write(dir.join("shapes.yaml"), yaml)?;
    let mut placement_tsv = String::from("stratum\truns\ton_gpu\tgpu_cheaper\tplanned_work\twork\tcpu_s\tcpu_estimate_s\tgpu_estimate_s\tforms\tmissing\tplanned_scanned\tsteps\tgpu_cpu_s\tgpu_encode_s\tgpu_wait_s\tgpu_decode_s\tgpu_submissions\tgpu_waved\tgpu_rules\tgpu_steps\tgpu_sorts\tgpu_values\tgpu_rows\tgpu_joins_s\tgpu_other_work\tgpu_sorts_made\tgpu_rows_made\trules\tgpu_views\tgpu_s\tgpu_rounds\tgpu_handed\tlacking\n");
    for (key, t) in &state.placements {
        let _ = writeln!(
            placement_tsv,
            "{key}\t{}\t{}\t{}\t{:.0}\t{}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{:.0}\t{}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.6}\t{:.0}\t{}\t{}\t{}\t{:.0}\t{:.5}\t{}\t{}\t{}",
            t.runs, t.on_gpu, t.gpu_cheaper, t.planned_work, t.work, t.cpu, t.cpu_estimate, t.gpu_estimate, t.forms.join(","), t.missing.join(","), t.planned_scanned, t.steps,
            t.gpu_cpu, t.gpu.encode, t.gpu.wait, t.gpu.decode, t.gpu.submissions, t.gpu.waved,
            t.gpu_terms[0], t.gpu_terms[1], t.gpu_terms[2], t.gpu_terms[3], t.gpu_terms[4], t.gpu_terms[5], t.gpu_terms[6],
            t.gpu.sorts, t.gpu.rows, t.rules, t.gpu_terms[7], t.gpu.gpu, t.gpu.rounds, t.gpu.handed, t.lacking.join("; ")
        );
    }
    std::fs::write(dir.join("placement.tsv"), placement_tsv)?;

    // The report. The process's life (`life`) as it begins: put after the header once the report's own work is known.
    let life = super::life::now();
    let mut after: Vec<(String, f64, f64)> = Vec::new();
    let mut r = String::new();
    r.push_str(header);
    let _ = writeln!(r, "Memory budgets (decision 0126): overall {} MB, Metal {} MB on top of it", rerail_accel::budget::memory() >> 20, rerail_accel::budget::metal() >> 20);
    cpu_by_thread(&mut r, &threads, &gaps);
    // The CPU sampler's table (`rerail_prof::work`): CPU time by span, join, step and kind of work, first.
    std::fs::write(dir.join("work.tsv"), rerail_prof::work::tsv())?;
    let sampled = rerail_prof::work::report(40);
    if !sampled.is_empty() {
        let _ = writeln!(r, "\n== {sampled}");
    }
    let (analysis_text, analysis_json) = analysis_report::report(&state);
    std::fs::write(dir.join("analysis.txt"), &analysis_text)?;
    std::fs::write(dir.join("analysis.json"), serde_json::to_vec_pretty(&analysis_json)?)?;
    r.push('\n');
    r.push_str(&analysis_text);
    metal_summary(&mut r, &state);
    fallbacks(&mut r, &state);
    executors(&mut r, &state);
    hazards(&mut r, &state);
    placements(&mut r, &state);
    explain(&mut r, &state);
    // A root is a span with no parent recorded: a top span, or one whose parent was still open (a dump).
    let root = |p: &str| p.rsplit_once('/').is_none_or(|(parent, _)| !state.spans.contains_key(parent));
    let roots: f64 = state.spans.iter().filter(|(p, _)| root(p)).map(|(_, t)| t.total).sum();
    let _ = writeln!(r, "\n== Spans: CPU (user + system), summed over calls; own = less the spans inside it ({roots:.2} s in all)");
    let _ = writeln!(r, "{:>9} {:>9} {:>6} {:>9}  span", "cpu s", "own s", "%", "calls");
    span_tree(&mut r, &state.spans, roots);
    let kinds_tsv = kinds::by_kind(&mut r, &state.spans);
    std::fs::write(dir.join("kinds.tsv"), kinds_tsv)?;
    kinds::unexplained(&mut r, &state.spans);
    kinds::searches(&mut r, &state.spans);
    let heads_tsv = kinds::by_head(&mut r, &native, &state.native_cpu);
    std::fs::write(dir.join("heads.tsv"), heads_tsv)?;
    let sources_tsv = super::sources::by_source(&mut r, &state, crate::code_rule_dsl::logic::plan::placement::CPU_PER_WORK);
    std::fs::write(dir.join("sources.tsv"), sources_tsv)?;
    memory_report(&mut r, &state.spans);

    let sql_ns: u64 = sql.iter().map(|(_, s)| s.ns).sum();
    let sql_vm: u64 = sql.iter().map(|(_, s)| s.vm).sum();
    let _ = writeln!(
        r,
        "\n== SQL statements by SQLite's time ({} distinct, {:.2} s, {sql_vm} VM steps in all); plans for the first 15",
        sql.len(),
        sql_ns as f64 / 1e9
    );
    let _ = writeln!(r, "{:>9} {:>7} {:>12} {:>11} {:>6} {:>9}  span / statement", "ms", "runs", "vm steps", "full scan", "sorts", "autoidx");
    for (i, ((p, text), s)) in sql.iter().take(40).enumerate() {
        let _ = writeln!(r, "{:>9.1} {:>7} {:>12} {:>11} {:>6} {:>9}  {p}", s.ns as f64 / 1e6, s.runs, s.vm, s.scan, s.sort, s.autoindex);
        let _ = writeln!(r, "{:>58}{}", "", short(text, 400));
        if i < 15
            && let Some(plan) = state.notes.get(&format!("plan:{text}"))
        {
            for line in plan.lines() {
                let _ = writeln!(r, "{:>60}{line}", "");
            }
        }
    }

    let _ = writeln!(r, "\n== Native joins by work (rows into every step, summed over chunks), with their probes' CPU; steps in:out");
    for ((p, plan), steps) in native.iter().take(30) {
        let s: Vec<String> = steps.iter().map(|(a, b)| format!("{a}:{b}")).collect();
        let cpu = state.native_cpu.get(&((*p).clone(), (*plan).clone())).copied().unwrap_or(0.0);
        let _ = writeln!(r, "{:>12}  {cpu:.2} s  {p}\n{:>14}steps {}\n{:>14}{}", work(steps), "", s.join(" "), "", short(plan, 600));
    }

    // The roofline: SQL's VM steps and the native joins' rows are charged here, the rest by `work`. A native
    // component's step counts are read after its run, so its rows go to the run's span (`…/engine run (joins)`).
    {
        let own: BTreeMap<String, f64> = state.spans.iter().map(|(p, t)| (p.clone(), t.own)).collect();
        let mut charged = state.work.clone();
        for ((p, _), s) in &sql {
            *charged.entry((p.clone(), Unit::VmStep)).or_default() += s.vm;
        }
        let mut joins: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        for ((p, _), steps) in &native {
            let run = format!("{p}/engine run (joins)");
            let at = if own.contains_key(&run) { run } else { p.clone() };
            // A join's work: the rows into each step, and the rows its last step makes.
            let made = steps.last().map_or(0, |s| s.1);
            *charged.entry((at.clone(), Unit::JoinRow)).or_default() += work(steps) + made;
            let j = joins.entry(at).or_default();
            j.0 += work(steps) + made;
            j.1 += made;
        }
        let (wall, cpu, what) = roofline::report(&mut r, &own, &charged, &joins);
        after.push((what, wall, cpu));
    }

    let _ = writeln!(r, "\n== Waits: wall time each thread spent blocked, on what, and what that was doing when the wait began");
    if state.waits.is_empty() {
        r.push_str("(no waits)\n");
    } else {
        let _ = writeln!(r, "{:>9} {:>9} {:>7}  waiter: waited on (which was doing)", "wall s", "cpu s", "waits");
        let mut waits: Vec<_> = state.waits.iter().collect();
        waits.sort_by(|a, b| b.1.wall.total_cmp(&a.1.wall));
        for ((path, on, doing), w) in waits {
            let _ = writeln!(r, "{:>9.3} {:>9.3} {:>7}  {path}: {on} ({doing})", w.wall, w.cpu, w.count);
        }
    }

    r.push_str(&crate::code_rule_dsl::logic::lanes::prof::report());
    copies(&mut r);
    kept_writes(&mut r);
    stages(&mut r);
    let _ = writeln!(r, "\n== Device (Metal): per span and kernel; GPU = command buffers' GPU time, wait = host wall time");
    if state.devices.is_empty() {
        r.push_str("(no device work)\n");
    }
    for ((p, k), d) in &state.devices {
        let _ = writeln!(
            r,
            "{:>9.3} ms GPU {:>9.3} ms wait {:>5} runs {:>5} launches {:>11} cells  {k}  ({p})",
            d.gpu * 1e3,
            d.wall * 1e3,
            d.runs,
            d.launches,
            d.cells
        );
        if d.phases.iter().any(|p| *p > 0.0) {
            for (name, s) in PHASES.iter().zip(d.phases) {
                let _ = writeln!(r, "{:>14.3} ms  {name}", s * 1e3);
            }
            let _ = writeln!(r, "{:>14} MB made, {} MB reused", d.made >> 20, d.reused >> 20);
        }
    }

    // The executor's scoreboard (rerail-accel): every job on every lane, its thread CPU and its phases. On a device
    // lane, `cpu s` is the host CPU the device cost; `wall` phases with no CPU are the device's own timeline.
    let _ = writeln!(r, "\n== Executor (rerail-accel): jobs per lane, host CPU per phase");
    let scores = crate::code_rule_dsl::logic::lanes::scores();
    if scores.is_empty() {
        r.push_str("(no executor)\n");
    }
    for (binding, score) in scores {
        let _ = writeln!(r, "-- {binding}");
        let _ = writeln!(r, "{score}");
    }

    // The cost statistics (decision 0100 §14): the store, the samples read, and the rates learned in place of priors.
    let _ = writeln!(r, "\n== Cost statistics (RERAIL_COSTS)");
    r.push_str(&crate::code_rule_dsl::logic::costs::summary());

    // Waits that ran others' jobs (decision 0100 §12): a thread waiting on the pool runs queued jobs meanwhile, and a
    // long one makes its own wait end late. Per site: its waits, the jobs they ran, and how late those made them.
    let (waits, late_by) = rerail_accel::exec::waits();
    let _ = writeln!(r, "\n== Waits that ran others' jobs (rerail-accel)");
    if waits.is_empty() {
        r.push_str("(no waits)\n");
    } else {
        let _ = writeln!(
            r,
            "{:<40} {:>7} {:>7} {:>7} {:>8} {:>10} {:>10} {:>10} {:>6} {:>10} {:>10} {:>10}  longest job run",
            "wait", "waits", "helped", "jobs", "declined", "wait ms", "jobs ms", "jobs cpu", "late", "late ms<=", "late max", "late exact"
        );
        for (site, w) in &waits {
            let _ = writeln!(
                r,
                "{:<40} {:>7} {:>7} {:>7} {:>8} {:>10.1} {:>10.1} {:>10.1} {:>6} {:>10.2} {:>10.2} {:>10.2}  {:.2} ms {}",
                short(site, 40),
                w.waits,
                w.helping,
                w.jobs,
                w.declined,
                w.wall * 1e3,
                w.jobs_wall * 1e3,
                w.jobs_cpu * 1e3,
                w.late,
                w.late_wall * 1e3,
                w.late_max * 1e3,
                w.late_exact * 1e3,
                w.longest * 1e3,
                w.longest_job
            );
        }
        // `late ms<=`: a wait that found its work ready right after a job it ran was late by at most that job's
        // wall; `late exact` where the waited work said when it ended (a batch's launches, a host job).
        let mut late_by = late_by;
        late_by.sort_by(|a, b| b.1.late_wall.total_cmp(&a.1.late_wall));
        let _ = writeln!(r, "jobs that made waits late: {:<34} {:>7} {:>10} {:>10}", "job", "waits", "late ms<=", "late max");
        for (job, l) in late_by.iter().take(12) {
            let _ = writeln!(r, "  {:<58} {:>7} {:>10.2} {:>10.2}", short(job, 58), l.waits, l.late_wall * 1e3, l.late_max * 1e3);
        }
    }

    // Warnings: the shapes that usually explain a slow rule.
    let _ = writeln!(r, "\n== Warnings");
    let mut warned = 0;
    // The Metal budget passed (decision 0728): the leases and reservations taken past it, a warning, never a refusal.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    {
        let (passed, most) = rerail_accel::gpu::shared::budget_passed();
        if passed > 0 {
            let _ = writeln!(r, "- the Metal budget ({} MB) was passed {passed} times, by {} MB at most: the device's leases and reservations went on past it (decision 0728). RERAIL_METAL_MB moves the line.", rerail_accel::budget::metal() >> 20, most >> 20);
            warned += 1;
        }
    }
    // A device path that failed and ran on the CPU instead.
    for ((topic, why), n) in &state.decisions {
        if topic.contains("fell back to the CPU") {
            let _ = writeln!(r, "- {topic}: {n} times: {why}");
            warned += 1;
        }
    }
    // Chunks the memory line cut: the device's grain, and the per-chunk runs of every stratum and matcher wave.
    let cut: u64 = state.decisions.iter().filter(|((topic, _), _)| topic == "chunk cut by the run's memory line").map(|(_, n)| n).sum();
    let sized: u64 = state.decisions.iter().filter(|((topic, _), _)| topic == "chunk size").map(|(_, n)| n).sum();
    if cut > 0 {
        let _ = writeln!(r, "- {cut} of {sized} chunk sizings (every phase's) were held by the run's memory limit (what the count written leaves held them under the caller's most, decision 0435): every stratum and matcher wave runs once per chunk, so the device gets small grains and pays its per-launch latency per chunk. See \"chunk size\" under == Decisions; RERAIL_RUN_MB moves the line.");
        warned += 1;
    }
    if !state.hazards.is_empty() {
        let runs: u64 = state.hazards.values().map(|v| v.0).sum();
        let _ = writeln!(r, "- {} SQL statements ({runs} runs) force waits inside the waves: see == Forces SQL waits.", state.hazards.len());
        warned += 1;
    }
    for ((p, text), s) in &sql {
        if s.autoindex > 0 {
            let _ = writeln!(r, "- automatic index ({} rows) built for a statement in {p}: inspect demand selectivity and join order before adding an index.\n    {}", s.autoindex, short(text, 300));
            warned += 1;
        }
        if s.vm > 0 && s.scan * 2 > s.vm && s.vm > 1_000_000 {
            let _ = writeln!(r, "- full scans are {:.0}% of {} VM steps in {p}: a join reads a whole table.\n    {}", 100.0 * s.scan as f64 / s.vm as f64, s.vm, short(text, 300));
            warned += 1;
        }
        if s.runs > 1000 && s.ns / s.runs.max(1) < 20_000 {
            let _ = writeln!(r, "- {} runs of one statement in {p}: per-row or per-chunk statement overhead.\n    {}", s.runs, short(text, 200));
            warned += 1;
        }
    }
    for ((p, plan), steps) in &native {
        // Step 0 is the seed (one binding a chunk), so its step is the first atom's scan, not a fan-out.
        for (i, w) in steps.windows(2).enumerate().skip(1) {
            if w[1].0 > 0 && w[0].0 > 0 && w[1].0 > 20 * w[0].0 && w[1].0 > 1_000_000 {
                let _ = writeln!(r, "- native step {} fans out {}x ({} -> {} rows) in {p}:\n    {}", i + 1, w[1].0 / w[0].0, w[0].0, w[1].0, short(plan, 300));
                warned += 1;
            }
        }
    }
    // Planning that is a visible share of the run: one warning, its costliest plans named.
    let mut slow: Vec<(&(String, String, String), &PlanTotal)> = state.plans.iter().filter(|(_, t)| t.planning > 0.01 * roots).collect();
    slow.sort_by(|a, b| b.1.planning.total_cmp(&a.1.planning));
    if !slow.is_empty() {
        let total: f64 = slow.iter().map(|(_, t)| t.planning).sum();
        let _ = writeln!(
            r,
            "- planning takes {total:.2} s CPU ({:.0}% of the run) in {} plans, each over 1% of the run; each is planned again per loop (chunk). A plan reused across chunks or a bounded search would remove it. The costliest:",
            100.0 * total / roots.max(1e-9),
            slow.len()
        );
        for ((key, kind, _), t) in slow.iter().take(5) {
            let _ = writeln!(
                r,
                "    {} in {key}: {:.2} s over {} loops, {} literals, {} subsets and {} candidates a plan",
                rule_name(t.rule, kind),
                t.planning,
                t.loops,
                t.plan.steps.len(),
                t.plan.subsets,
                t.plan.candidates
            );
        }
        warned += 1;
    }
    for ((key, kind, _), t) in &state.plans {
        for (i, (st, a)) in t.plan.steps.iter().zip(&t.actual).enumerate() {
            let est = st.rows * t.loops as f64;
            let got = a.1 as f64;
            if t.measured && (got > 100.0 * est.max(1.0) && got > 100_000.0) {
                let _ = writeln!(r, "- {} in {key}: step {} ({}) estimated {est:.0} rows, produced {got:.0}: the estimate is off by over 100x.", rule_name(t.rule, kind), i + 1, st.literal);
                warned += 1;
            }
        }
    }
    for ((p, k), d) in &state.devices {
        // Over a second waiting on the device.
        if d.wall > 1.0 {
            let _ = writeln!(
                r,
                "- {k} in {p}: {:.2} s of GPU time for {} cells ({:.0} ns a cell); on a shared GPU the time includes other work queued ahead.",
                d.gpu,
                d.cells,
                1e9 * d.gpu / (d.cells.max(1) as f64)
            );
            warned += 1;
        }
    }
    for (topic, text) in state.decisions.keys() {
        if topic == "fallback" {
            let _ = writeln!(r, "- fallback: {text}");
            warned += 1;
        }
    }
    if warned == 0 {
        r.push_str("(none)\n");
    }
    let _ = writeln!(r, "\n== Notes");
    for (k, v) in state.notes.iter().filter(|(k, _)| !k.starts_with("plan:")) {
        let _ = writeln!(r, "{k}: {}", short(v, 600));
    }
    r.insert_str(header.len(), &super::life::section(&life, &after));
    std::fs::write(dir.join("profile.txt"), r)
}

/// The kept facts the run wrote (`rerail_prof::kept_writes`), by relation: puts, rows given and packed, bytes, bytes a
/// row and a value, and the time a row of each part of packing (the sort column's range, the sort and distinct, the
/// plan, the placing) and of the whole put, in ns from the tick counter; with `RERAIL_KEPT_CLOCK=thread`, a row's
/// cycles and instructions too. Then the content written under more than one name: puts of the same digest, arity,
/// rows and packed bytes whose relations differ, with the rows and bytes the copies after the first cost.
fn kept_writes(r: &mut String) {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;
    let all = rerail_prof::kept_writes::all();
    let ns = 1e9 / rerail_prof::kept_writes::ticks_per_second();
    #[derive(Default)]
    struct By { puts: u64, arity: u32, rows_in: u64, rows: u64, bytes: u64, ticks: [u64; 6], counts: [u64; 2], pool: [u64; 2] }
    let mut by: BTreeMap<&str, By> = BTreeMap::new();
    for w in &all {
        let b = by.entry(w.rel.as_str()).or_default();
        b.puts += 1;
        b.arity = w.arity;
        b.rows_in += w.rows_in;
        b.rows += w.rows;
        b.bytes += w.bytes;
        for (t, x) in b.ticks.iter_mut().zip(w.ticks) { *t += x; }
        for (c, x) in b.counts.iter_mut().zip(w.counts) { *c += x; }
        for (c, x) in b.pool.iter_mut().zip(w.pool) { *c += x; }
    }
    let total = by.values().fold(By::default(), |mut t, b| {
        t.puts += b.puts; t.rows_in += b.rows_in; t.rows += b.rows; t.bytes += b.bytes;
        for (x, y) in t.ticks.iter_mut().zip(b.ticks) { *x += y; }
        for (x, y) in t.counts.iter_mut().zip(b.counts) { *x += y; }
        for (x, y) in t.pool.iter_mut().zip(b.pool) { *x += y; }
        t
    });
    let clock = total.counts[1] > 0;
    let _ = writeln!(r, "\n== Kept facts written: {} puts, {} rows ({} given), {:.1} MB, {:.1} ms of puts ({:.0} ns a row){}",
        total.puts, total.rows, total.rows_in, total.bytes as f64 / 1e6, total.ticks[5] as f64 * ns / 1e6,
        total.ticks[5] as f64 * ns / total.rows_in.max(1) as f64,
        if clock {
            let a = |x: u64| x as f64 / total.rows_in.max(1) as f64;
            format!(", {:.0} cycles and {:.0} instructions a row ({:.0} and {:.0} of them on other threads)", a(total.counts[1]), a(total.counts[0]), a(total.pool[1]), a(total.pool[0]))
        } else {
            String::new()
        });
    if all.is_empty() {
        r.push_str("(none)\n");
        return;
    }
    {
        let per = |t: u64| t as f64 * ns / total.rows_in.max(1) as f64;
        let _ = writeln!(r, "  parts, ns a row given: decode {:.1}, range {:.1}, distinct {:.1}, plan {:.1}, place {:.1}, rest {:.1}, whole {:.1}",
            per(total.ticks[0]), per(total.ticks[1]), per(total.ticks[2]), per(total.ticks[3]), per(total.ticks[4]),
            per(total.ticks[5].saturating_sub(total.ticks[..5].iter().sum())), per(total.ticks[5]));
        // Puts by their rows: what a put costs whatever its rows, and what a row costs.
        let mut b = [(0u64, 0u64, 0u64, [0u64; 2], 0u64); 6];
        for w in &all {
            let k = match w.rows_in { 0..=15 => 0, 16..=255 => 1, 256..=4095 => 2, 4096..=65535 => 3, 65536..=1048575 => 4, _ => 5 };
            b[k].0 += 1;
            b[k].1 += w.rows_in;
            b[k].2 += w.ticks[5];
            b[k].3[0] += w.counts[0];
            b[k].3[1] += w.counts[1];
            b[k].4 += w.pool[1];
        }
        for (k, name) in ["<16", "16-255", "256-4K", "4K-64K", "64K-1M", ">=1M"].iter().enumerate() {
            let (n, rows, t, c, pool) = b[k];
            if n > 0 {
                let _ = writeln!(r, "  puts of {name:>7} rows: {n:>6} puts, {rows:>9} rows, {:>7.1} ms, {:>8.0} ns a put, {:>6.1} ns a row{}", t as f64 * ns / 1e6, t as f64 * ns / n as f64, t as f64 * ns / rows.max(1) as f64,
                    if c[1] > 0 { format!(", {:.0} cycles a row ({:.0} on other threads), {:.0} a put", c[1] as f64 / rows.max(1) as f64, pool as f64 / rows.max(1) as f64, c[1] as f64 / n as f64) } else { String::new() });
            }
        }
    }
    let _ = writeln!(r, "  ns a row given: decode = decoded whole (a tape view's rows), range = the order checked and ranges read, distinct = sorted and made distinct, plan = the packing planned, place = placed in the file, whole = the put{}",
        if clock { "; cyc/ins = cycles and instructions a row, the put's thread's and its jobs' on other threads (RERAIL_KEPT_CLOCK=thread)" } else { " (RERAIL_KEPT_CLOCK=thread adds cycles and instructions a row)" });
    let _ = writeln!(r, "  {:>8} {:>5} {:>10} {:>10} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>8}{}  relation",
        "MB", "puts", "rows in", "rows", "B/row", "B/val", "decode", "range", "dist", "plan", "place", "whole", "ms", if clock { format!(" {:>6} {:>6}", "cyc", "ins") } else { String::new() });
    let mut rows: Vec<(&str, &By)> = by.iter().map(|(k, v)| (*k, v)).collect();
    rows.sort_by(|a, b| b.1.ticks[5].cmp(&a.1.ticks[5]));
    for (rel, b) in rows.iter().take(40) {
        let per = |t: u64| t as f64 * ns / b.rows_in.max(1) as f64;
        let _ = writeln!(r, "  {:>8.2} {:>5} {:>10} {:>10} {:>6.1} {:>6.2} {:>6.0} {:>6.0} {:>6.0} {:>6.0} {:>6.0} {:>7.0} {:>8.1}{}  {rel}",
            b.bytes as f64 / 1e6, b.puts, b.rows_in, b.rows, b.bytes as f64 / b.rows.max(1) as f64,
            b.bytes as f64 / (b.rows.max(1) * u64::from(b.arity.max(1))) as f64,
            per(b.ticks[0]), per(b.ticks[1]), per(b.ticks[2]), per(b.ticks[3]), per(b.ticks[4]), per(b.ticks[5]), b.ticks[5] as f64 * ns / 1e6,
            if clock { format!(" {:>6.0} {:>6.0}", b.counts[1] as f64 / b.rows_in.max(1) as f64, b.counts[0] as f64 / b.rows_in.max(1) as f64) } else { String::new() });
    }
    if rows.len() > 40 {
        let _ = writeln!(r, "  ... {} more relations", rows.len() - 40);
    }
    // The same content under several names: a put's digest, arity, rows and packed bytes, its relations' names.
    let mut same: BTreeMap<(u64, u32, u64, u64), Vec<&rerail_prof::kept_writes::Write>> = BTreeMap::new();
    for w in all.iter().filter(|w| w.rows > 0) {
        same.entry((w.digest, w.arity, w.rows, w.bytes)).or_default().push(w);
    }
    let mut dup: BTreeMap<Vec<&str>, (u64, u64, u64, u64)> = BTreeMap::new();
    for ws in same.values() {
        let mut names: Vec<&str> = ws.iter().map(|w| w.rel.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        if names.len() < 2 {
            continue;
        }
        let e = dup.entry(names).or_default();
        let extra = ws.len() as u64 - 1;
        e.0 += 1;
        e.1 += extra * ws[0].rows;
        e.2 += extra * ws[0].bytes;
        e.3 += ws.iter().skip(1).map(|w| w.ticks[5]).sum::<u64>();
    }
    let (rows_dup, bytes_dup, ticks_dup) = dup.values().fold((0, 0, 0), |(a, b, c), d| (a + d.1, b + d.2, c + d.3));
    let _ = writeln!(r, "  the same content under several names: {} sets, {} rows, {:.1} MB, {:.1} ms written again", dup.len(), rows_dup, bytes_dup as f64 / 1e6, ticks_dup as f64 * ns / 1e6);
    let mut dups: Vec<_> = dup.into_iter().collect();
    dups.sort_by_key(|a| std::cmp::Reverse(a.1.2));
    for (names, (n, rows, bytes, ticks)) in dups.iter().take(20) {
        let _ = writeln!(r, "    {:>8.2} MB again {:>9} rows {:>7.1} ms  {} puts of the same content: {}", *bytes as f64 / 1e6, rows, *ticks as f64 * ns / 1e6, n, names.join(" = "));
    }
}

/// The copies decision 0353 still lists (`rerail_prof::copies`), by its table's row: the bytes each site copied, its
/// calls and its CPU. Its steps drive the total to 0; a site not named here copied nothing in the run.
fn copies(r: &mut String) {
    use std::fmt::Write as _;
    let sites = rerail_prof::copies::sites();
    let (bytes, cpu) = sites.iter().fold((0u64, 0u64), |(b, c), (_, t)| (b + t.bytes, c + t.cpu_ns));
    let _ = writeln!(r, "\n== copies (decision 0353): {:.1} MB, {:.1} ms CPU in all; by row of its table, the step that removes each", bytes as f64 / 1e6, cpu as f64 / 1e6);
    if sites.is_empty() {
        r.push_str("(none)\n");
    }
    for (site, t) in sites {
        let _ = writeln!(r, "  row {:>2}  step {:<3} {:>10.1} MB {:>9} calls {:>9.1} ms  {}", site.row, site.step, t.bytes as f64 / 1e6, t.calls, t.cpu_ns as f64 / 1e6, site.name);
    }
}

/// The stage counters (`rerail_prof`): the device runs' host stages (CPU of the thread that ran
/// them), their GPU time (`gpu.device_us`), memory readings and counts. With
/// `RERAIL_GPU_KERNEL_TIMES` set, `kernel_us.<kernel>` splits the GPU time by kernel (each a
/// command buffer of its own: slower, for profiling only).
fn stages(r: &mut String) {
    use std::fmt::Write as _;
    let stages = rerail_prof::stages();
    let _ = writeln!(r, "\n== Stages (rerail-prof): CPU ms of the threads that ran each, its calls (or its count); kernel_us = GPU µs by kernel");
    if stages.is_empty() {
        r.push_str("(no stages)\n");
        return;
    }
    // Timed stages by CPU, then the counts by name.
    let mut timed: Vec<_> = stages.iter().filter(|(_, (d, _))| !d.is_zero()).collect();
    timed.sort_by_key(|b| std::cmp::Reverse(b.1.0));
    for (name, (d, calls)) in timed {
        let _ = writeln!(r, "{:>12.1} ms {calls:>9}  {name}", d.as_secs_f64() * 1e3);
    }
    let mut kernels: Vec<_> = stages.iter().filter(|(n, _)| n.starts_with("kernel_us.")).collect();
    kernels.sort_by_key(|b| std::cmp::Reverse(b.1.1));
    for (name, (_, us)) in &kernels {
        let k = &name["kernel_us.".len()..];
        let n = stages.get(&format!("kernel_n.{k}")).map_or(0, |e| e.1);
        let _ = writeln!(r, "{:>12.1} ms {n:>9}  GPU {k}", *us as f64 / 1e3);
    }
    // `RERAIL_GPU_WALK_STEPS`: the micro walks by their steps (a GPU thread's serial work), with
    // their walks and longest walk: a long walk is a dispatch's critical path.
    let mut walks: Vec<_> = stages.iter().filter_map(|(n, e)| n.strip_prefix("walk_steps.").map(|w| (w, e.1))).collect();
    if !walks.is_empty() {
        walks.sort_by_key(|b| std::cmp::Reverse(b.1));
        let total: usize = walks.iter().map(|w| w.1).sum();
        let _ = writeln!(r, "\n  micro walks by steps ({total} steps in all; t0 = 8 frames, t2 = the loop tier):");
        // Each tier's walks and steps over every pass, not the 30 listed: two runs walked the same starts where these
        // match (a deep rerun walks the loop tier's again).
        for tier in ["t0:", "t1:", "t2:"] {
            let of = walks.iter().filter(|(w, _)| w.starts_with(tier));
            let (steps, items) = of.fold((0usize, 0usize), |(s, i), (w, n)| (s + n, i + stages.get(&format!("walk_items.{w}")).map_or(0, |e| e.1)));
            if items > 0 {
                let _ = writeln!(r, "  {tier} {items} walks, {steps} steps");
            }
        }
        let _ = writeln!(r, "{:>14} {:>10} {:>10} {:>10}  walk words", "steps", "walks", "per walk", "longest");
        for (w, steps) in walks.iter().take(30) {
            let items = stages.get(&format!("walk_items.{w}")).map_or(0, |e| e.1);
            let max = stages.get(&format!("walk_max.{w}")).map_or(0, |e| e.1);
            let _ = writeln!(r, "{steps:>14} {items:>10} {:>10.1} {max:>10}  {w}", *steps as f64 / items.max(1) as f64);
        }
    }
    for (name, (d, count)) in stages.iter() {
        if d.is_zero() && !name.starts_with("kernel_") && !name.starts_with("walk_") {
            let _ = writeln!(r, "{:>12} {count:>12}  {name}", "count");
        }
    }
}

/// A device run's summary, first: where the CPU went against what could run on the GPU. Each line names the section
/// with its detail. Relational strata by where their runs ran and why; launches (matcher waves, joins) by lane, with
/// the GPU's own time; the work that has no device form; and the grain (chunks the memory line cut).
fn metal_summary(r: &mut String, state: &State) {
    let lanes = crate::code_rule_dsl::logic::lanes::prof::by_lane();
    let device_lanes = lanes.iter().any(|l| l.1 != rerail_accel::Lane::Cpu);
    if !device_lanes && !state.placements.values().any(|t| t.device || t.gpu.runs > 0) {
        return;
    }
    let _ = writeln!(r, "\n== Metal: what ran where, and what kept work off the GPU (a device run's summary; details in the sections named)");
    // Own CPU by kind of work, as == Where the time went.
    let mut kinds: BTreeMap<String, f64> = BTreeMap::new();
    for (p, t) in &state.spans {
        *kinds.entry(kinds::kind(p)).or_default() += t.own;
    }
    let spanned: f64 = kinds.values().sum();
    let _ = writeln!(r, "Spanned CPU {spanned:.2} s (== CPU by thread has the process's).");
    // Strata: a stratum's runs on the GPU, and its runs on the CPU by why.
    let (mut g_runs, mut g_cpu, mut g_ms) = (0u64, 0.0f64, 0.0f64);
    let mut why: BTreeMap<&str, (u64, u64, f64)> = BTreeMap::new();
    for t in state.placements.values() {
        g_runs += t.gpu.runs;
        g_cpu += t.gpu_cpu;
        g_ms += t.gpu.gpu * 1e3;
        let runs = t.runs - t.gpu.runs;
        if runs == 0 {
            continue;
        }
        let k = if !t.missing.is_empty() {
            "no device form for one of its steps (== Executor hazards, GPU support missing)"
        } else if t.refused.is_some() {
            "placed on the GPU, refused there at run time (== Placement, refused)"
        } else if t.placed_device > t.on_gpu {
            // Placed on the device (bound to the CPU: its join program, whatever the price), run on the CPU with no
            // refusal from it.
            "placed on the device, run on the CPU with no device report (== Placement)"
        } else {
            "priced cheaper on the CPU (== Placement; grain: CPU ms a run)"
        };
        let e = why.entry(k).or_default();
        e.0 += 1;
        e.1 += runs;
        e.2 += t.cpu - t.gpu_cpu;
    }
    let all: f64 = state.placements.values().map(|t| t.cpu).sum();
    let runs: u64 = state.placements.values().map(|t| t.runs).sum();
    let _ = writeln!(r, "Relational strata (native engine): {all:.2} s CPU in {runs} runs");
    let _ = writeln!(r, "  {:>9.2} s  {g_runs} runs on the GPU ({g_ms:.1} ms GPU)", g_cpu);
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
    for (k, (n, runs, cpu)) in why {
        let _ = writeln!(r, "  {cpu:>9.2} s  {runs} runs of {n} strata on the CPU, {:.3} ms a run: {k}", cpu * 1e3 / runs.max(1) as f64);
    }
    // Launches by lane.
    let stages = rerail_prof::stages();
    let label_gpu = stages.get("gpu.device_us").map_or(0, |e| e.1) as f64 / 1e3;
    let walks: u64 = stages.iter().filter(|(n, _)| n.starts_with("walk_steps.")).map(|(_, e)| e.1 as u64).sum();
    let longest = stages.iter().filter(|(n, _)| n.starts_with("walk_max.")).map(|(_, e)| e.1).max().unwrap_or(0);
    drop(stages);
    let _ = writeln!(r, "Launches by lane (== Acceleration; == Executor for estimates against actual):");
    for (form, lane, n, wall, cpu) in &lanes {
        let _ = writeln!(r, "  {form:<26} {:<4} {n:>6} launches {wall:>9.2} s wall {cpu:>9.2} s job CPU ({:.2} ms wall a launch)", lane.name(), wall * 1e3 / *n as f64);
    }
    let _ = writeln!(r, "  matcher label passes: {label_gpu:.1} ms on the GPU (command buffers); the GPU lane's wall less it is the host's part and the waits");
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    let (begun, beside) = rerail_accel::gpu::programs_begun();
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    let (begun, beside) = (0, 0);
    if begun > 0 {
        let _ = writeln!(r, "  GPU lane programs: {begun} batches begun, {beside} of them while another ran (decision 0344: one's host part beside another's command buffers)");
    }
    if walks > 0 {
        let _ = writeln!(r, "  micro walks: {walks} steps, the longest {longest} (== Stages: a long walk is a dispatch's critical path)");
    } else {
        let _ = writeln!(r, "  for the GPU's time by kernel and the walks' steps: RERAIL_GPU_KERNEL_TIMES=1 RERAIL_GPU_WALK_STEPS=1 (== Stages)");
    }
    // Work with no device form.
    let none: Vec<(&String, &f64)> = kinds.iter().filter(|(k, _)| k.starts_with("parsing") || k.starts_with("W's reference graph")).collect();
    let none_s: f64 = none.iter().map(|(_, s)| **s).sum();
    let named: Vec<String> = none.iter().map(|(k, s)| format!("{k} {s:.2} s")).collect();
    let _ = writeln!(r, "No device form: {none_s:.2} s ({:.0}% of the spanned CPU): {}", 100.0 * none_s / spanned.max(1e-9), named.join("; "));
    // The grain.
    let sized: u64 = state.decisions.iter().filter(|((t, _), _)| t == "chunk size").map(|(_, n)| n).sum();
    let cut: u64 = state.decisions.iter().filter(|((t, _), _)| t == "chunk cut by the run's memory line").map(|(_, n)| n).sum();
    if sized > 0 {
        let _ = writeln!(r, "Grain: {cut} of {sized} chunk sizings (every phase's) cut by the run's memory line; each stratum and matcher wave runs once a chunk (== Warnings)");
    }
}

// Its tests (the report over what a run recorded, and the projection's provenance over a parsed program) run in the engine's test binary (its facade of this module mounts `tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).

#[cfg(test)]
mod tests {
    use super::*;

    /// The span tree: each span under its recorded parent, children by CPU; a span whose parent was not recorded is
    /// a root (`x/y`), and a span under 0.1% of the run below the roots is left out (`a/tiny`).
    #[test]
    fn the_span_tree_nests_children_by_cpu() {
        let mut spans = BTreeMap::new();
        for (path, cpu) in [("a", 10.0), ("a/b", 6.0), ("a/b/c", 5.0), ("a/d", 3.0), ("a/tiny", 0.001), ("x/y", 2.0), ("z", 1.0), ("z/e", 0.5)] {
            spans.insert(path.to_owned(), SpanTotal { calls: 1, total: cpu, ..Default::default() });
        }
        let mut r = String::new();
        super::span_tree(&mut r, &spans, 20.0);
        let names: Vec<&str> = r.lines().map(|l| &l[38..]).collect();
        assert_eq!(names, ["a", "  b", "    c", "  d", "y", "z", "  e"], "{r}");
    }
}
