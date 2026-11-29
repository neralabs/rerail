//! `join-lab`: the launches captured under a directory (`RERAIL_JOIN_CAPTURE`'s), apart from the engine.
//!
//! - `join-lab list <capture> [--shapes shapes.yaml]`: each launch, its shapes by work, its regions and bytes; with the
//!   catalogue, each shape by its rows, its class or the part it lacks, and its launches captured.
//! - `join-lab run <capture> [--engine program,scalar,metal] [--only <text>]`: each launch replayed on each
//!   engine, held to what the engine's launch left; an engine that leaves otherwise is an error naming its first
//!   differing region. A launch whose shapes have no class is listed as such on `class`, not failed. On `scalar` (the
//!   `scalar` feature), the capture's run is run again with the scalar joins (`scalar::rerun`, once for every launch),
//!   and each launch's strata are held to the capture's records of them, a difference naming the first relation.
//! - `join-lab profile <capture> [--engine class,program,metal] [--repeat N] [--core N] [--sample] [--only <text>]
//!   [-o results.tsv]`: each launch run warm N times (loaded afresh each time, the load not timed): its best and median
//!   wall time, the thread's CPU time, instructions and cycles, the program's items by kind, written as a results
//!   table; with `--sample`, each engine's stacks folded beside it (`results.<engine>.folded`). On `scalar`, the run
//!   again once: a launch's CPU, instructions and cycles its strata's runs'.
//! - `join-lab rerun <capture> <out> [--sample] -- <args>`: the scalar engine's run of the engine's command (its own
//!   process, which `run` and `profile` start).
//! - `join-lab diverge <capture> --engine a,b [--only <text>]`: where two engines' replays of each launch first part:
//!   the first dispatch after which their regions differ, the phase it ran and its items' kinds.
//! - `join-lab script <capture> --engine e [--upto K] [--only <text>]`: each launch's size script as the engine's
//!   load binds it (after its first K dispatches ran), each address placed in the region that holds it (or none).
//! - `join-lab class <capture> [--upto K] [--repeat N] [--only <text>]`: each run's class of its first K stages,
//!   held to the program's rows and timed.
//! - `join-lab chains <capture> [--only <text>]`: each launch's runs' chains of stage records, as the program ran them.
//! - `join-lab page <results.tsv> [--shapes shapes.yaml] -o page.html`: the page of a profile's results.

use rerail_join_lab::{Engine, Wave};
use std::path::Path;

fn usage() -> ! {
    eprintln!("usage: join-lab list <capture> [--shapes shapes.yaml]\n       join-lab run <capture> [--engine program,scalar,metal] [--only <text>]\n       join-lab profile <capture> [--engine program,scalar,metal] [--repeat N] [--core N] [--sample] [--unsealed] [--only <text>] [-o results.tsv]\n       join-lab diverge <capture> --engine a,b [--only <text>]\n       join-lab script <capture> --engine e [--upto K] [--only <text>]\n       join-lab class <capture> [--upto K] [--repeat N] [--only <text>]\n       join-lab chains <capture> [--only <text>]\n       join-lab gen-classes <shapes.yaml> [--top N] [--also a,b,..] [--keep classes.rs] [--unfit prof.log [--unfit-min N]] -o classes.rs\n       join-lab page <results.tsv> [--shapes shapes.yaml] -o page.html");
    std::process::exit(2);
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn waves(capture: &str, only: Option<&str>) -> Vec<Wave> {
    let all = Wave::all(Path::new(capture)).unwrap_or_else(|e| {
        eprintln!("join-lab: {capture}: {e}");
        std::process::exit(1);
    });
    all.into_iter().filter(|w| only.is_none_or(|o| w.name() == o || w.labels.iter().any(|l| l.shape.contains(o) || l.rule.contains(o)))).collect()
}

/// The catalogue `--shapes` names (`shapes.yaml`, the profile's).
fn catalogue(args: &[String]) -> Option<std::collections::BTreeMap<String, rerail_join_lab::catalogue::Entry>> {
    let path = flag(args, "--shapes")?;
    match std::fs::read_to_string(path) {
        Ok(t) => Some(rerail_join_lab::catalogue::parse(&t)),
        Err(e) => {
            eprintln!("join-lab: {path}: {e}");
            std::process::exit(1);
        }
    }
}

fn engines(args: &[String]) -> Vec<Engine> {
    flag(args, "--engine").unwrap_or("program").split(',').map(|e| Engine::named(e).unwrap_or_else(|why| {
        eprintln!("join-lab: {why}");
        std::process::exit(2);
    })).collect()
}

/// A launch on the scalar engine: whether its strata made the capture's rows, the first that did not, how many it
/// ran, their CPU seconds, instructions and cycles. Its run again is made once (`held`), at the first launch.
#[cfg(feature = "scalar")]
fn scalar_launch(held: &mut Option<Result<(std::collections::HashMap<u64, rerail_setfix::code_rule_dsl::logic::native::setfix::replay::Record>, rerail_join_lab::scalar::Rerun), String>>, target: &str, w: &Wave, sample: bool) -> Result<(bool, String, usize, f64, u64, u64), String> {
    let run = held.get_or_insert_with(|| {
        eprintln!("join-lab: the capture's run again, with the scalar joins");
        let captured = rerail_join_lab::scalar::captured(Path::new(target))?;
        let rerun = rerail_join_lab::scalar::rerun(Path::new(target), sample)?;
        eprintln!("join-lab: the scalar run: {:.1} s, {} strata recorded of {} captured", rerun.seconds, rerun.records.len(), captured.len());
        Ok((captured, rerun))
    });
    let (captured, rerun) = run.as_ref().map_err(String::clone)?;
    let s = rerail_join_lab::scalar::of(w, captured, rerun)?;
    Ok((s.same, s.differing, s.strata, s.cpu, s.instructions, s.cycles))
}

#[cfg(not(feature = "scalar"))]
fn scalar_launch(_: &mut Option<()>, _: &str, _: &Wave, _: bool) -> Result<(bool, String, usize, f64, u64, u64), String> {
    Err("the scalar engine: this lab was built without its `scalar` feature".into())
}

/// The scalar engine's samples (`profile --sample`), folded by its run again.
#[cfg(feature = "scalar")]
fn scalar_folded(held: &Option<Result<(std::collections::HashMap<u64, rerail_setfix::code_rule_dsl::logic::native::setfix::replay::Record>, rerail_join_lab::scalar::Rerun), String>>) -> Option<String> {
    held.as_ref()?.as_ref().ok()?.1.folded.clone()
}

#[cfg(not(feature = "scalar"))]
fn scalar_folded(_: &Option<()>) -> Option<String> {
    None
}

fn main() {
    // The scalar engine's run of the engine's command: the engine's own start, in a process of its own.
    #[cfg(feature = "scalar")]
    if std::env::args().nth(1).as_deref() == Some("rerun") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        if let Err(e) = rerail_join_lab::scalar::rerun_main(&args) {
            eprintln!("join-lab rerun: {e}");
            std::process::exit(1);
        }
        return;
    }
    // The binary's run, on a machine of its own (decision 0442): an entry point holds one, and the engine's parts the
    // engines call (the device's pipelines) read their values from it.
    let _run = rerail_context::within(rerail_context::Shared::on(&rerail_context::Machine::new()));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else { usage() };
    let Some(target) = args.get(1) else { usage() };
    let only = flag(&args, "--only");
    match cmd {
        "list" => {
            println!("{:<16} {:>8} {:>10} {:>12}  shapes (work)", "launch", "regions", "bytes", "unresolved");
            for w in waves(target, only) {
                let shapes: Vec<String> = w.labels.iter().map(|l| format!("{} ({})", l.shape, l.work)).collect();
                println!("{:<16} {:>8} {:>10} {:>12}  {}", w.name(), w.regions.len(), w.bytes(), w.unresolved + w.unbound, shapes.join(" "));
            }
            if let Some(c) = catalogue(&args) {
                // Each shape by its rows into its stages, its class or the part it lacks, its launches captured.
                let all = waves(target, None);
                let mut shapes: Vec<&rerail_join_lab::catalogue::Entry> = c.values().collect();
                shapes.sort_by_key(|e| std::cmp::Reverse(e.rows.iter().map(|r| r[0]).sum::<u64>()));
                println!("\n{:<20} {:>12} {:>6}  {:<26} {:>8}  parts", "shape", "rows in", "runs", "class (or missing part)", "captured");
                for e in shapes {
                    let captured = all.iter().filter(|w| w.labels.iter().any(|l| l.shape == e.name)).count();
                    let class = match e.class() {
                        Ok(c) => c.to_owned(),
                        Err(part) => format!("missing {part}"),
                    };
                    println!("{:<20} {:>12} {:>6}  {:<26} {:>8}  {}", e.name, e.rows.iter().map(|r| r[0]).sum::<u64>(), e.runs, class, captured, e.parts().join(" "));
                }
            }
        }
        "run" => {
            let mut failed = 0;
            let mut scalar = None;
            for w in waves(target, only) {
                for e in engines(&args) {
                    // Its name first: a replay that faults names its launch.
                    eprintln!("join-lab: {} on {}", w.name(), e.name());
                    if e == Engine::Scalar {
                        match scalar_launch(&mut scalar, target, &w, false) {
                            Ok((true, _, strata, cpu, _, _)) => println!("{:<16} {:<8} same   {strata:>4} strata {:>26.3} ms", w.name(), e.name(), cpu * 1e3),
                            Ok((false, why, _, _, _, _)) => {
                                failed += 1;
                                println!("{:<16} {:<8} DIFFERS {why}", w.name(), e.name());
                            }
                            Err(err) => {
                                failed += 1;
                                println!("{:<16} {:<8} FAILED {err}", w.name(), e.name());
                            }
                        }
                        continue;
                    }
                    match rerail_join_lab::replay_in(&w, e, args.iter().any(|a| a == "--reverse")) {
                        Ok(r) if r.same() => println!(
                            "{:<16} {:<8} same   {:>4} dispatches {:>9} groups {:>9.3} ms",
                            w.name(),
                            e.name(),
                            r.ran.dispatches,
                            r.ran.groups,
                            r.ran.seconds * 1e3,
                        ),
                        Ok(r) => {
                            failed += 1;
                            println!("{:<16} {:<8} DIFFERS {}", w.name(), e.name(), r.differing());
                        }
                        Err(err) => {
                            failed += 1;
                            println!("{:<16} {:<8} FAILED {err}", w.name(), e.name());
                        }
                    }
                }
            }
            std::process::exit(i32::from(failed > 0));
        }
        "diverge" => {
            // Where two engines' replays first part: the first dispatch after which their regions differ.
            let e = engines(&args);
            let (a, b) = match e.as_slice() {
                [a, b] => (*a, *b),
                _ => {
                    eprintln!("join-lab: diverge takes two engines (--engine program,metal)");
                    std::process::exit(2);
                }
            };
            for w in waves(target, only) {
                eprintln!("join-lab: {} on {} and {}", w.name(), a.name(), b.name());
                match rerail_join_lab::first_divergence(&w, a, b) {
                    Ok(None) => println!("{:<16} agree", w.name()),
                    Ok(Some(d)) => println!("{:<16} {}", w.name(), d.line()),
                    Err(err) => println!("{:<16} FAILED {err}", w.name()),
                }
            }
        }
        "gen-classes" => {
            // The classes of the catalogue's first `--top N` shapes by their rows (100 by default), and of each
            // `--also a,b,..` chain: the file `-o` (`join_classes/src/classes.rs`), and each shape's chain or why it has
            // none, listed.
            let text = std::fs::read_to_string(target).unwrap_or_else(|e| panic!("{target}: {e}"));
            let cat = rerail_join_lab::catalogue::parse(&text);
            let mut entries: Vec<&rerail_join_lab::catalogue::Entry> = cat.values().collect();
            entries.sort_by_key(|e| e.at);
            let top = flag(&args, "--top").and_then(|k| k.parse().ok()).unwrap_or(100usize);
            let mut also: Vec<Vec<String>> = args.windows(2).filter(|w| w[0] == "--also").map(|w| w[1].split(',').map(str::to_owned).collect()).collect();
            // And each chain a generated file builds (`--keep classes.rs`), first: a file made again drops none.
            if let Some(keep) = flag(&args, "--keep") {
                let text = std::fs::read_to_string(keep).unwrap_or_else(|e| panic!("{keep}: {e}"));
                for chain in rerail_join_lab::generate::built(&text) {
                    if !also.contains(&chain) {
                        also.push(chain);
                    }
                }
            }
            // And each chain a run of the engine found no class of (`--unfit LOG`, a `RERAIL_PROF` run's report), the
            // most run first, those run at least `--unfit-min N` times (1 by default).
            if let Some(log) = flag(&args, "--unfit") {
                let min = flag(&args, "--unfit-min").and_then(|k| k.parse().ok()).unwrap_or(1usize);
                let text = std::fs::read_to_string(log).unwrap_or_else(|e| panic!("{log}: {e}"));
                for (chain, runs) in rerail_join_lab::generate::unbuilt(&text) {
                    if runs >= min && !also.contains(&chain) {
                        println!("unfit: {} ({runs} runs)", chain.join(","));
                        also.push(chain);
                    }
                }
            }
            // Its arguments as the file records them: the catalogue by its name alone (no machine's path).
            let shown: Vec<String> = args[1..].iter().enumerate().map(|(i, a)| if i == 0 { std::path::Path::new(a).file_name().map_or(a.clone(), |f| f.to_string_lossy().into_owned()) } else { a.clone() }).filter(|a| a != "-o").collect();
            let shown: Vec<String> = shown.into_iter().filter(|a| !a.ends_with("classes.rs")).collect();
            let (file, report) = rerail_join_lab::generate::classes(&entries, top, &also, &shown.join(" "));
            let mut why: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
            let mut with = 0;
            for (name, p) in &report {
                match p {
                    Ok(names) => {
                        with += 1;
                        println!("{name}: {}", names.join(" "));
                    }
                    Err(e) => {
                        println!("{name}: none: {e}");
                        let key = e.split(": ").last().unwrap_or(e).split(" (").next().unwrap_or(e).to_owned();
                        *why.entry(key).or_default() += 1;
                    }
                }
            }
            println!("{with} of {} shapes with a class; the rest by why:", report.len());
            let mut why: Vec<_> = why.into_iter().collect();
            why.sort_by(|a, b| b.1.cmp(&a.1));
            for (w, n) in why {
                println!("  {n:4} {w}");
            }
            if let Some(out) = flag(&args, "-o") {
                std::fs::write(&out, file).unwrap_or_else(|e| panic!("{out}: {e}"));
            }
        }
        "class" => {
            // Each launch's runs' classes, set up from their first `--upto K` stage records (6 by default), held to the
            // rows the program left in stage K's table, and timed against the program's launch (`--repeat N`, the
            // best of N).
            let upto = flag(&args, "--upto").and_then(|k| k.parse::<usize>().ok()).unwrap_or(6);
            let repeat = flag(&args, "--repeat").and_then(|k| k.parse::<usize>().ok()).unwrap_or(1).max(1);
            for w in waves(target, only) {
                let mut l = match w.load() {
                    Ok(l) => l,
                    Err(e) => {
                        println!("{}: {e}", w.name());
                        continue;
                    }
                };
                l.run();
                for (i, c) in l.chains().iter().enumerate() {
                    if c.records.len() < upto {
                        println!("{} chain {i}: {} records, fewer than {upto}", w.name(), c.records.len());
                        continue;
                    }
                    // Its bound slots, less a made text's (a class's is a range of its atom, which only its test reads).
                    let slots: Vec<usize> = c.bound(upto).into_iter().filter(|&k| !(0..upto).any(|j| c.stage(j).mode == 10 && c.stage(j).bind_slot[0] as usize == k)).collect();
                    if slots.is_empty() {
                        println!("{} chain {i}: no slot bound in its first {upto} stages: its rows are none to compare", w.name());
                        continue;
                    }
                    let (width, rows) = c.rows_of(upto - 1);
                    let mut want: Vec<i64> = rows.chunks(width.max(1)).flat_map(|r| slots.iter().map(move |&k| r[k])).collect();
                    // `--distinct`: the class's rows made distinct as the device's consumer takes them; the program's
                    // then the first of each.
                    let distinct = args.iter().any(|a| a == "--distinct");
                    if distinct {
                        let mut seen = std::collections::HashSet::new();
                        want = want.chunks(slots.len()).filter(|r| seen.insert(r.to_vec())).flatten().copied().collect();
                    }
                    let mut best = f64::INFINITY;
                    let mut made = None;
                    // `--sample`: the class's runs sampled each 100 µs, their leaves by line and by part.
                    let sampler = args.iter().any(|a| a == "--sample").then(|| rerail_join_lab::sample::Sampler::start(std::time::Duration::from_micros(100))).and_then(|s| s.map_err(|why| eprintln!("join-lab: --sample: {why}")).ok());
                    // The best of its runs' thread CPU (its wall time's, on a loaded host, is not the class's).
                    for _ in 0..repeat {
                        if let Some(s) = &sampler {
                            s.tag(1);
                        }
                        let t = rerail_join_lab::thread_cpu();
                        let m = rerail_join_lab::class::run(c, upto, &slots, distinct);
                        best = best.min(rerail_join_lab::thread_cpu() - t);
                        if let Some(s) = &sampler {
                            s.tag(0);
                        }
                        made = Some(m);
                    }
                    // Its setup alone (its parts made: its probes' tables laid out), the best of as many.
                    let mut setup = f64::MAX;
                    for _ in 0..repeat {
                        let t = rerail_join_lab::thread_cpu();
                        let p = rerail_join_lab::class::parts(c, upto, &slots);
                        setup = setup.min(rerail_join_lab::thread_cpu() - t);
                        drop(p);
                    }
                    if let Some(s) = sampler {
                        let samples = s.finish();
                        match rerail_join_lab::sample::leaves(&samples, 1) {
                            Ok((lines, fns)) => {
                                let total: u64 = fns.iter().map(|f| f.1).sum();
                                println!("{} chain {i}: {total} samples of the class", w.name());
                                for (f, n) in fns.iter().take(25) {
                                    println!("  fn   {n:>6} {:>5.1}%  {f}", 100.0 * *n as f64 / total.max(1) as f64);
                                }
                                for (l, n) in lines.iter().take(40) {
                                    println!("  line {n:>6} {:>5.1}%  {l}", 100.0 * *n as f64 / total.max(1) as f64);
                                }
                            }
                            Err(why) => eprintln!("join-lab: --sample: {why}"),
                        }
                    }
                    // The program's launch up to the first dispatch after which stage K's table holds its rows (the
                    // class's work, none of the stages after), as its thread's CPU, the best of as many runs.
                    let jobs: Vec<u32> = c.records.iter().map(|r| r.job).collect();
                    let rows_after = |k: usize| -> Option<Vec<i64>> {
                        let mut l = w.load().ok()?;
                        l.upto(k);
                        l.run();
                        // The chain's records by their jobs (a table's address is placed as the launch runs: the
                        // first dispatches alone may leave a later stage's unset, so its chains are not regrouped).
                        let mut all = l.records();
                        let records: Vec<_> = jobs.iter().filter_map(|&j| all.iter().position(|r| r.job == j).map(|n| all.swap_remove(n))).collect();
                        let c = rerail_join_lab::chain::Chain { records };
                        let (width, rows) = c.rows_of(upto - 1);
                        Some(rows.chunks(width.max(1)).flat_map(|r| slots.iter().map(move |&k| r[k])).collect())
                    };
                    let (mut lo, mut hi) = (0, w.offsets.len());
                    while lo < hi {
                        let mid = (lo + hi) / 2;
                        if rows_after(mid).as_ref() == Some(&want) { hi = mid } else { lo = mid + 1 }
                    }
                    let mut program = f64::INFINITY;
                    for _ in 0..repeat {
                        let mut again = w.load().map_err(|e| e.to_string());
                        if let Ok(l) = again.as_mut() {
                            l.upto(lo);
                            let t = rerail_join_lab::thread_cpu();
                            l.run();
                            program = program.min(rerail_join_lab::thread_cpu() - t);
                        }
                    }
                    match made.expect("one run") {
                        Err(e) => println!("{} chain {i}: {e}", w.name()),
                        Ok((m, _table)) => {
                            let n = slots.len();
                            let (rows, unheld) = (m.rows(), m.unheld);
                            let first = rows.chunks(n).zip(want.chunks(n)).position(|(a, b)| a != b);
                            println!(
                                "{} chain {i}: {:?} slots {slots:?}: class {} rows, program {} rows{}; unheld {}; class {:.3} ms CPU (its setup {:.3} ms), the program's first {lo} of {} dispatches {:.3} ms CPU",
                                w.name(), rerail_join_lab::class::parts(c, upto, &slots).unwrap_or_default(), rows.len() / n, want.len() / n,
                                if rows == want { ", the same".to_owned() } else { format!(", DIFFERENT from row {first:?}: class {:?} program {:?}", first.map(|f| &rows[f * n..(f + 1) * n]), first.map(|f| &want[f * n..(f + 1) * n])) },
                                unheld, best * 1e3, setup * 1e3, w.offsets.len(), program * 1e3
                            );
                        }
                    }
                }
            }
        }
        "sealed" => {
            // Each launch's stages' relations: their chunks, sealed by encoding or raw, by column.
            for w in waves(target, only) {
                match w.load() {
                    Ok(l) => {
                        println!("{}:", w.name());
                        let records = l.records();
                        for c in rerail_join_lab::sealed::census(&records) {
                            println!("  {}", c.line());
                        }
                        // Each encoding's reads, at places in an order of their own, through the program's read.
                        let by = rerail_join_lab::sealed::reads(&records);
                        for (tag, n, ns, sum) in rerail_join_lab::sealed::time(&by, 9, rerail_ukl_rust::lanes::col_sealed) {
                            println!("  col_sealed {tag:7} {n:8} reads {ns:6.2} ns a read (sum {sum:x})");
                        }
                    }
                    Err(e) => println!("{}: {e}", w.name()),
                }
            }
        }
        "chains" => {
            // Each launch's runs' chains of stage records, and the rows the program left in each one's last table.
            for w in waves(target, only) {
                let mut l = match w.load() {
                    Ok(l) => l,
                    Err(e) => {
                        println!("{}: {e}", w.name());
                        continue;
                    }
                };
                let totals = |l: &rerail_join_lab::Loaded| -> Vec<u32> {
                    l.records().iter().map(|r| unsafe { *r.totals.add((*r.stage).out_slot as usize) }).collect()
                };
                let before = totals(&l);
                let ran = l.run();
                let ctl = l.mems[l.wave.regions.iter().position(|r| r.role == "ctl").expect("ctl")].base() as *const u32;
                let ctl: Vec<String> = (0..12).map(|i| format!("{:x}", unsafe { *ctl.add(i) })).collect();
                println!("{}: ran {} dispatches; tables' rows before {before:?}, after {:?}; ctl {}", w.name(), ran.dispatches, totals(&l), ctl.join(" "));
                let chains = l.chains();
                println!("{}: {} labels, {} chains", w.name(), w.labels.len(), chains.len());
                for (i, c) in chains.iter().enumerate() {
                    let label = (w.labels.len() == chains.len()).then(|| &w.labels[i]);
                    let (width, rows) = c.out_rows();
                    println!("chain {i}: {} records{} -> {} rows of {width}", c.records.len(), label.map_or(String::new(), |l| format!(" ({} {}, label's {})", l.shape, l.rule, l.records)), rows.len() / width.max(1));
                    for r in &c.records {
                        println!("  {}", rerail_join_lab::chain::line(r));
                        // A semi's probe through the program's own reader, of its in table's first row's key.
                        let s = unsafe { &*r.stage };
                        if s.mode == 1 && s.nkeys == 1 && s.key_kind[0] == 1 {
                            let mut kv = [0i64; 8];
                            kv[0] = unsafe { *r.l.add(s.key_slot[0] as usize * s.cap_in as usize) };
                            let mut n = 0;
                            unsafe { rerail_ukl_rust::join_program::StageReader::new(s, r.r, r.rf).each(&kv, |_| { n += 1; true }) };
                            println!("    reader: key {} -> {n} matches", kv[0]);
                        }
                    }
                }
            }
        }
        "script" => {
            // Each launch's size script as each engine's load binds it: its addresses placed in their regions.
            for w in waves(target, only) {
                for e in engines(&args) {
                    // After its first `--upto K` dispatches run (none by default).
                    let upto = flag(&args, "--upto").and_then(|k| k.parse::<usize>().ok());
                    let loaded = w.load_on(e).and_then(|mut l| {
                        if let Some(k) = upto {
                            l.upto(k);
                            l.run_on(e)?;
                        }
                        Ok(l)
                    });
                    match loaded {
                        Ok(l) => {
                            println!("{} on {}{}", w.name(), e.name(), upto.map_or(String::new(), |k| format!(" after {k} dispatches")));
                            for op in l.script_ops() {
                                println!("  {op}");
                            }
                            // Its phases' size items (the script's runs of ops).
                            for p in 0..w.args[0] {
                                for (kind, x, group, seg) in l.phase_items(p).into_iter().filter(|i| i.0 == "size") {
                                    println!("  phase {p} item: {kind} x {x} group {group} seg {seg}");
                                }
                            }
                        }
                        Err(err) => println!("{} on {}: FAILED {err}", w.name(), e.name()),
                    }
                }
            }
        }
        "profile" => {
            let repeat = flag(&args, "--repeat").and_then(|n| n.parse().ok()).unwrap_or(5usize).max(1);
            let out = flag(&args, "-o").unwrap_or("results.tsv");
            // On one core where the host binds a thread to one (`--core N`, Linux; the last core by default).
            let core = flag(&args, "--core").and_then(|n| n.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(0, |n| n.get() - 1));
            let pinned = rerail_join_lab::counters::pin(core);
            let counted = rerail_join_lab::counters::Counters::open().is_some();
            eprintln!("join-lab: {}, {}", if pinned { format!("pinned to core {core}") } else { "not pinned (the host binds no thread to a core)".to_owned() }, if counted { "the thread's instructions and cycles counted" } else { "no counters (the host gives none)" });
            let mut rows = vec![rerail_join_lab::Profile::header()];
            // Each engine's stacks, sampled each millisecond its runs take (`--sample`).
            let sampler = args.iter().any(|a| a == "--sample").then(|| rerail_join_lab::sample::Sampler::start(std::time::Duration::from_millis(1))).and_then(|s| s.map_err(|why| eprintln!("join-lab: --sample: {why}")).ok());
            let engines = engines(&args);
            let mut scalar = None;
            for w in waves(target, only) {
                for (i, &e) in engines.iter().enumerate() {
                    eprintln!("join-lab: {} on {}", w.name(), e.name());
                    if e == Engine::Scalar {
                        // Its strata in the run again, once (`scalar_launch`): their CPU, a run of each.
                        match scalar_launch(&mut scalar, target, &w, sampler.is_some()) {
                            Ok((same, _, _, cpu, instructions, cycles)) => {
                                let p = rerail_join_lab::Profile { launch: w.name(), engine: e.name(), shapes: w.labels.iter().map(|l| (l.shape.clone(), l.rule.clone(), l.work)).collect(), dispatches: 0, groups: 0, repeat: 1, best_ms: cpu * 1e3, median_ms: cpu * 1e3, cpu_ms: cpu * 1e3, instructions, cycles, bytes: w.bytes(), same, kinds: Vec::new() };
                                println!("{}", p.line());
                                rows.push(p.tsv());
                            }
                            Err(err) => println!("{:<16} {:<8} FAILED {err}", w.name(), e.name()),
                        }
                        continue;
                    }
                    match rerail_join_lab::profile_unsealed(&w, e, repeat, sampler.as_ref().map(|s| (s, i as u32 + 1)), args.iter().any(|a| a == "--unsealed")) {
                        Ok(p) => {
                            println!("{}", p.line());
                            rows.push(p.tsv());
                        }
                        Err(err) => println!("{:<16} {:<8} FAILED {err}", w.name(), e.name()),
                    }
                }
            }
            // The process's peak resident memory (every engine's replays in it): bytes on macOS, KiB on Linux.
            // SAFETY: a query of this process's usage into a zeroed struct of ours.
            let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
            if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } == 0 {
                let peak = usage.ru_maxrss as u64 * if cfg!(target_vendor = "apple") { 1 } else { 1024 };
                rows.push(format!("# peak_rss {peak}"));
            }
            if let Err(e) = std::fs::write(out, rows.join("\n") + "\n") {
                eprintln!("join-lab: {out}: {e}");
                std::process::exit(1);
            }
            if let Some(s) = sampler {
                let samples = s.finish();
                match rerail_join_lab::sample::fold(&samples) {
                    Ok(by) => {
                        for (i, e) in engines.iter().enumerate() {
                            // The scalar engine's are its run again's, which sampled its strata (`rerun --sample`).
                            let folded: String = if *e == Engine::Scalar { scalar_folded(&scalar).unwrap_or_default() } else { by.get(&(i as u32 + 1)).map_or(String::new(), |v| v.iter().map(|(p, n)| format!("{p} {n}\n")).collect()) };
                            let path = Path::new(out).with_extension(format!("{}.folded", e.name()));
                            eprintln!("join-lab: {} samples of {} in {}", folded.lines().map(|l| l.rsplit(' ').next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0)).sum::<u64>(), e.name(), path.display());
                            if let Err(err) = std::fs::write(&path, folded) {
                                eprintln!("join-lab: {}: {err}", path.display());
                            }
                        }
                    }
                    Err(why) => eprintln!("join-lab: --sample: {why}"),
                }
            }
        }
        "words" => {
            // join-lab words <capture> --only <launch> <lo> <hi>: the words of its regions (as loaded) in lo..hi.
            let hex = |i: usize| args.get(i).and_then(|h| u64::from_str_radix(h.trim_start_matches("0x"), 16).ok()).unwrap_or_else(|| usage());
            let (lo, hi) = (hex(args.len() - 2), hex(args.len() - 1));
            for w in waves(target, only) {
                let name = w.name();
                match w.load() {
                    Ok(l) => {
                        if let Some(of) = flag(&args, "--relocs") {
                            for r in l.relocations().unwrap_or_default() {
                                if of.split(',').any(|n| r.starts_with(&format!("{n} "))) {
                                    println!("{name} reloc {r}");
                                }
                            }
                        }
                        for a in l.atoms() {
                            println!("{name} {a}");
                        }
                        match l.views() {
                            Ok(v) => {
                                for b in v {
                                    println!("{name} views: {b}");
                                }
                            }
                            Err(e) => println!("{name} views FAILED {e}"),
                        }
                        for (r, b, n) in l.placed() {
                            if (b as u64) < hi + (1 << 30) && (b + n) as u64 + (1 << 30) > lo {
                                println!("{name} placed {r} at {b:#x} len {n:#x} (to {:#x})", b + n);
                            }
                        }
                        for (r, o, v) in l.words_in(lo, hi) {
                            println!("{name} {r} {o} {v:#x}");
                        }
                    }
                    Err(e) => println!("{name} FAILED {e}"),
                }
            }
        }
        "page" => {
            let out = flag(&args, "-o").unwrap_or("page.html");
            // The engines' stacks beside the results (`profile --sample`), each its engine's.
            let folded = |engine: &str| std::fs::read_to_string(Path::new(target).with_extension(format!("{engine}.folded"))).ok();
            let html = std::fs::read_to_string(target).map_err(|e| e.to_string()).and_then(|t| rerail_join_lab::page::write(&t, catalogue(&args).as_ref(), &folded));
            match html {
                Ok(h) => {
                    if let Err(e) = std::fs::write(out, h) {
                        eprintln!("join-lab: {out}: {e}");
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("join-lab: {target}: {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => usage(),
    }
}
