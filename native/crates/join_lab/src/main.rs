//! `join-lab`: the launches captured under a directory (`RERAIL_JOIN_CAPTURE`'s), apart from the engine.
//!
//! - `join-lab list <capture> [--shapes shapes.yaml]`: each launch, its shapes by work, its regions and bytes; with the
//!   catalogue, each shape by its rows, its class or the part it lacks, and its launches captured.
//! - `join-lab run <capture> [--engine scalar,metal] [--only <text>]`: each launch replayed on each
//!   engine, held to what the engine's launch left; an engine that leaves otherwise is an error naming its first
//!   differing region. On `scalar` (the
//!   `scalar` feature), the capture's run is run again with the scalar joins (`scalar::rerun`, once for every launch),
//!   and each launch's strata are held to the capture's records of them, a difference naming the first relation.
//! - `join-lab profile <capture> [--engine scalar,metal] [--repeat N] [--core N] [--sample] [--only <text>]
//!   [-o results.tsv]`: each launch run warm N times (loaded afresh each time, the load not timed): its best and median
//!   wall time, the thread's CPU time, instructions and cycles, written as a results
//!   table; with `--sample`, each engine's stacks folded beside it (`results.<engine>.folded`). On `scalar`, the run
//!   again once: a launch's CPU, instructions and cycles its strata's runs'.
//! - `join-lab rerun <capture> <out> [--sample] -- <args>`: the scalar engine's run of the engine's command (its own
//!   process, which `run` and `profile` start).
//! - `join-lab diverge <capture> --engine a,b [--only <text>]`: where two engines' replays of each launch first part:
//!   the first dispatch after which their regions differ, the phase it ran and its items' kinds.
//! - `join-lab script <capture> --engine e [--upto K] [--only <text>]`: each launch's size script as the engine's
//!   load binds it (after its first K dispatches ran), each reference placed in the region its block lies in (or none).
//! - `join-lab chains <capture> [--only <text>]`: each launch's runs' chains of stage records, as the engine's launch left them.
//! - `join-lab page <results.tsv> [--shapes shapes.yaml] -o page.html`: the page of a profile's results.

use rerail_join_lab::{Engine, Wave};
use std::path::Path;

fn usage() -> ! {
    eprintln!("usage: join-lab list <capture> [--shapes shapes.yaml]\n       join-lab run <capture> [--engine scalar,metal] [--only <text>]\n       join-lab profile <capture> [--engine scalar,metal] [--repeat N] [--core N] [--sample] [--unsealed] [--only <text>] [-o results.tsv]\n       join-lab diverge <capture> --engine a,b [--only <text>]\n       join-lab script <capture> --engine e [--upto K] [--only <text>]\n       join-lab chains <capture> [--only <text>]\n       join-lab gen-classes <shapes.yaml> [--top N] [--also a,b,..] [--keep classes.rs] [--unfit prof.log]... [--unfit-min N] [--unfit-min-ms MS] [--walked dumpdir [--walked-min-ms X]] -o classes.rs --crates jc_dir (and classes.uglykl beside it)\n       join-lab walked <dumpdir> [--work work.tsv] [--top N] [--chains]\n       join-lab page <results.tsv> [--shapes shapes.yaml] -o page.html");
    std::process::exit(2);
}

/// `join-lab cones <capture> [--program N] [--cone N|exit,exit | --all] [--engines sqlite,pg,pg-jit,pg-spike,pg-steps] [--repeat N]
/// [--pg HOST:PORT (a socket's directory or a host; PGUSER, PGPASSWORD)] [--pg-db NAME] [--jobs N] [--sql] [--counts] [--keep FILE] [--corpus DIR] [--engine-cpu PROFILE]`: without `--cone`, the program's cones; with it, the cone
/// run by each engine, its rows checked against the run's, best of `--repeat`; with `--all`, every cone of the
/// program so, a line each (what the lab cannot run, why). Its SQL, plans and results under `<capture>/lab/`.
fn cones_main(args: &[String]) -> Result<(), String> {
    use rerail_join_lab::cones::Capture;
    let dir = std::path::PathBuf::from(args.first().ok_or("a capture's directory")?);
    let mut cap = Capture::read(&dir)?;
    // Each node's text from the corpus the run read, where the run's reads hold none (`Capture::with_corpus`).
    if let Some(corpus) = flag(args, "--corpus") {
        let added = cap.with_corpus(std::path::Path::new(corpus))?;
        eprintln!("{added} node texts from the corpus's sources");
    }
    let program = flag(args, "--program").map(|s| s.parse::<usize>().map_err(|e| e.to_string())).transpose()?;
    if args.iter().any(|a| a == "--all") {
        let p = program.unwrap_or(0);
        let mut all = String::from("cone\tfound\trelations\texits\trerail_ms\tengine\tfirst_ms\tcpu_ms\twall_ms\trows\tcheck\n");
        let rerail = flag(args, "--engine-cpu").map(engine_cpu).transpose()?.unwrap_or_default();
        let mut cones: Vec<(usize, String, Vec<String>, Vec<String>)> = cap.programs.get(p).ok_or("no such program")?.cones.clone();
        // `--cones N1,N2,...`: restrict `--all` to a specific set of cone numbers (e.g. top-N sampled cones for large packs).
        if let Some(only) = flag(args, "--cones") {
            let keep: std::collections::HashSet<usize> = only.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            cones.retain(|c| keep.contains(&c.0));
        }
        // `--skip TSV`: the cones an earlier table holds lines of (a run stopped part way), not run again.
        if let Some(f) = flag(args, "--skip") {
            let done: std::collections::HashSet<usize> = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?.lines().filter_map(|l| l.split('\t').next()?.parse().ok()).collect();
            cones.retain(|c| !done.contains(&c.0));
        }
        // `--jobs N`: N cones at once, each worker on a Postgres database of its own (`{--pg-db or lab}_{worker}`, made
        // here where missing), each cone's lines printed as it finishes (`cone` first: the order is the finishing order).
        let jobs: usize = flag(args, "--jobs").map_or(Ok(1), str::parse::<usize>).map_err(|e| e.to_string())?.max(1);
        let base_db = flag(args, "--pg-db").unwrap_or("lab").to_owned();
        if let Some((host, port)) = flag(args, "--pg").and_then(|x| x.rsplit_once(':')) {
            for w in 0..jobs {
                let _ = std::process::Command::new("psql").args(["-X", "-q", "-h", host, "-p", port, "-d", "postgres", "-c", &format!("CREATE DATABASE {base_db}_{w}")]).output();
            }
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let lines = std::sync::Mutex::new(Vec::<(usize, String)>::new());
        print!("{all}");
        std::thread::scope(|s| {
            for w in 0..jobs {
                let (cones, next, lines, cap, dir, rerail, base_db) = (&cones, &next, &lines, &cap, &dir, &rerail, &base_db);
                let mut mine: Vec<String> = args.to_vec();
                match mine.iter().position(|a| a == "--pg-db") {
                    Some(i) => mine[i + 1] = format!("{base_db}_{w}"),
                    None => mine.extend(["--pg-db".to_owned(), format!("{base_db}_{w}")]),
                }
                s.spawn(move || loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((n, found, exits, rels)) = cones.get(k) else { break };
                    // The engine's CPU making the cone's relations (`--engine-cpu`), its joins' by head.
                    let ms: f64 = rels.iter().filter_map(|r| rerail.get(r.as_str())).sum();
                    let ms = if rerail.is_empty() { "-".to_owned() } else { format!("{:.2}", ms * 1e3) };
                    let head = format!("{n}\t{found}\t{}\t{}\t{ms}", rels.len(), exits.join(" "));
                    let out: Vec<String> = match one_cone(&mine, cap, dir, p, &n.to_string(), false) {
                        Ok(ls) => ls.into_iter().map(|l| format!("{head}\t{l}\n")).collect(),
                        Err(e) => vec![format!("{head}\t-\t-\t-\t-\t-\tnot run: {}\n", e.chars().take(200).collect::<String>())],
                    };
                    {
                        use std::io::Write as _;
                        let mut o = std::io::stdout().lock();
                        for l in &out {
                            let _ = o.write_all(l.as_bytes());
                        }
                        let _ = o.flush();
                    }
                    lines.lock().unwrap().extend(out.into_iter().map(|l| (*n, l)));
                });
            }
        });
        let mut got = lines.into_inner().unwrap();
        got.sort_by_key(|(n, _)| *n);
        for (_, l) in got {
            all.push_str(&l);
        }
        return std::fs::write(dir.join("lab").join(format!("all-{p}.tsv")), &all).map_err(|e| e.to_string());
    }
    let Some(cone) = flag(args, "--cone") else {
        for (i, p) in cap.programs.iter().enumerate() {
            println!("program {i}: {} cones; outputs {}", p.cones.len(), p.outputs.chars().take(120).collect::<String>());
            if program == Some(i) {
                for (n, found, exits, rels) in &p.cones {
                    println!("  cone {n} {found}: {} relations, exits {}", rels.len(), exits.join(" "));
                }
            }
        }
        return Ok(());
    };
    // The program: the one named, else the first holding the cone.
    let p = match program {
        Some(p) => p,
        None => (0..cap.programs.len()).find(|&p| cap.plan(p, cone).is_ok()).ok_or_else(|| format!("no program holds cone {cone}"))?,
    };
    let lines = one_cone(args, &cap, &dir, p, cone, true)?;
    println!("engine\tfirst_ms\tcpu_ms\twall_ms\trows\tcheck");
    for l in lines {
        println!("{l}");
    }
    Ok(())
}

/// The engine's join CPU by head relation (seconds), from a profile's `heads.tsv` (`RERAIL_PROFILE`):
/// a doc-keyed head (`_rr_dk`) as its relation.
fn engine_cpu(dir: &str) -> Result<std::collections::HashMap<String, f64>, String> {
    let dir = std::path::Path::new(dir);
    // The run's table holds its phases' runs' heads too (`joins: phase …`).
    let files = [dir.join("heads.tsv")];
    let mut out = std::collections::HashMap::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for l in text.lines().skip(1) {
            let c: Vec<&str> = l.split('\t').collect();
            if let [_, head, cpu, ..] = c.as_slice()
                && let Ok(cpu) = cpu.parse::<f64>()
            {
                *out.entry(head.strip_suffix("_rr_dk").unwrap_or(head).to_owned()).or_insert(0.0) += cpu;
            }
        }
    }
    Ok(out)
}

/// Cone `cone` of program `p` run by each engine: a line each (engine, CPU, wall, rows, check); `say` prints the plan's
/// parts and the counts.
fn one_cone(args: &[String], cap: &rerail_join_lab::cones::Capture, dir: &std::path::Path, p: usize, cone: &str, say: bool) -> Result<Vec<String>, String> {
    use rerail_join_lab::cones::{self, Dialect};
    let plan = cap.plan(p, cone)?;
    let repeat: usize = flag(args, "--repeat").map_or(Ok(5), str::parse::<usize>).map_err(|e| e.to_string())?;
    let engines: Vec<&str> = flag(args, "--engines").unwrap_or("sqlite,pg,pg-spike").split(',').collect();
    let work = dir.join("lab").join(plan.exits.join(",").chars().take(80).collect::<String>());
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut bases = cones::base_tables(cap, p, &plan);
    // `cat`'s splits, where a rule splits (`cat_split`): their parts' symbols with the capture's.
    let (split_syms, splits) = cones::cat_splits(&cap.sym_texts);
    let splitting = plan.sql(Dialect::Sqlite, false).is_ok_and(|s| s.statement.contains("cat_split") || s.before.iter().any(|b| format!("{b:?}").contains("cat_split")));
    // The node reads a rule calls (`b_fn_NAME`): the run's reads, loaded as their tables.
    if let Ok(s) = plan.sql(Dialect::Sqlite, false) {
        let text = format!("{} {:?}", s.statement, s.before);
        for (at, _) in text.match_indices("b_fn_") {
            let name: String = text[at + 5..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if let Some((k, rows)) = cap.file(&format!("fn.{name}")) {
                bases.entry(format!("b_fn_{name}")).or_insert((k, rows));
            }
        }
    }
    let mut syms = if splitting {
        bases.insert("cat_split".into(), (3, splits));
        split_syms
    } else {
        cap.sym_texts.clone()
    };
    // The facts' globs as regexes, where a rule globs on Postgres (`glob_rx`).
    if plan.sql(Dialect::Postgres, false).is_ok_and(|s| s.statement.contains("glob_rx") || format!("{:?}", s.before).contains("glob_rx")) {
        let rows = cones::glob_regexes(cap, p, &mut syms);
        bases.insert("glob_rx".into(), (2, rows));
    }
    let syms = &syms;
    if say {
        let comps: Vec<String> = plan.comps.iter().map(|c| format!("{}{:?}{}", c.rels.join("+"), c.kind, if c.before { " (before)" } else { "" })).collect();
        println!("program {p}, cone {cone}: {} relations (+{} pulled in), exits {}", plan.relations.len(), plan.rules.len() - plan.relations.len(), plan.exits.join(" "));
        println!("  bases: {}", plan.sources.iter().filter(|(_, s)| !matches!(s, cones::Source::Cone)).map(|(r, s)| format!("{r}={s:?}")).collect::<Vec<_>>().join(" "));
        println!("  components: {}", comps.join(", "));
    }
    let timeout_secs: u64 = flag(args, "--timeout").map_or(Ok(300), str::parse::<u64>).map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    let mut table = String::from("engine\tfirst_ms\tcpu_ms\twall_ms\trows\tcheck\n");
    for e in engines {
        if e == "souffle" || e == "souffle-c" {
            let width = plan.exits.iter().map(|ex| plan.arity[ex]).max().unwrap_or(0);
            let mut unchecked = Vec::new();
            let ran = (|| -> Result<cones::Ran, String> {
                let want = cones::expected(cap, &plan, width)?;
                unchecked.clone_from(&want.unchecked);
                rerail_join_lab::souffle_cones::run_souffle(e, e == "souffle-c", &plan, &bases, syms, &want, repeat, &work.join(e), timeout_secs)
            })();
            let line = match ran {
                Ok(r) => {
                    std::fs::write(work.join(format!("{e}.plan.json")), &r.plan).map_err(|x| x.to_string())?;
                    let not = if unchecked.is_empty() { String::new() } else { format!(" (unchecked, never held: {})", unchecked.join(" ")) };
                    format!("{e}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}{not}", r.first * 1e3, r.cpu * 1e3, r.wall * 1e3, r.rows, r.wrong.as_deref().unwrap_or("ok"))
                }
                Err(x) => format!("{e}\t-\t-\t-\t-\tfailed: {}", x.replace(['\t', '\n', '\r'], " ").chars().take(300).collect::<String>()),
            };
            table.push_str(&line);
            table.push('\n');
            lines.push(line);
            continue;
        }
        let d = if e == "sqlite" { Dialect::Sqlite } else { Dialect::Postgres };
        let counting = args.iter().any(|a| a == "--counts") && e == "sqlite";
        let mut unchecked = Vec::new();
        // `pg-steps`: each component a table, indexed and analyzed as made, so Postgres plans each step on its inputs'
        // statistics, where in one statement it plans on its estimates of them.
        let mut steps = counting || e.starts_with("pg-steps");
        let mut ran = Err(String::new());
        for _ in 0..2 {
        ran = (|| -> Result<cones::Ran, String> {
            let sql = plan.sql(d, steps)?;
            let mut text = String::new();
            for s in &sql.before {
                match s {
                    cones::Step::Exec(x) => text.push_str(&format!("{x};\n")),
                    cones::Step::Rounds { body, until_empty } => text.push_str(&format!("-- rounds until {} hold no row:\n{};\n", until_empty.join(", "), body.join(";\n"))),
                }
            }
            text.push_str(&format!("{};\n", sql.statement));
            std::fs::write(work.join(format!("{e}.sql")), &text).map_err(|x| x.to_string())?;
            if say && args.iter().any(|a| a == "--sql") {
                println!("{text}");
            }
            let want = cones::expected(cap, &plan, sql.width)?;
            unchecked.clone_from(&want.unchecked);
            if e == "sqlite" {
                let tables: Vec<String> = if counting { plan.rules.keys().map(|r| cones::table(&plan, r)).collect() } else { Vec::new() };
                cones::run_sqlite(&sql, &bases, syms, &want, repeat, &tables, flag(args, "--keep").map(std::path::Path::new))
            } else {
                let (host, port) = flag(args, "--pg").ok_or("--pg SOCKETDIR:PORT")?.rsplit_once(':').ok_or("--pg SOCKETDIR:PORT")?;
                // `--pg-db NAME`: a database of the run's own, so runs side by side never load into each other's schema;
                // the setting's own scripts' directory, so settings of one cone side by side never run each other's.
                let pg = cones::Pg { host: host.into(), port: port.into(), db: flag(args, "--pg-db").unwrap_or("postgres").into(), work: work.join(e) };
                pg.load(&bases, syms)?;
                // JIT on everywhere, at Postgres's own costs, which few cones reach; `pg-jit` compiles every statement.
                // `pg-spike`: as ast-index-spike shipped it, no nested loop or merge join.
                // `…-nojit`: the setting with JIT off.
                let (base, nojit) = e.strip_suffix("-nojit").map_or((e, false), |b| (b, true));
                let settings = match base {
                    "pg" | "pg-steps" => "SET jit = on;",
                    "pg-jit" => "SET jit = on; SET jit_above_cost = 0; SET jit_inline_above_cost = 0; SET jit_optimize_above_cost = 0;",
                    "pg-spike" => "SET jit = on; SET enable_nestloop = off; SET enable_mergejoin = off;",
                    _ => return Err(format!("no engine {e}: sqlite, pg, pg-jit, pg-spike, pg-steps, each Postgres one also -nojit")),
                };
                let settings = if nojit { settings.replace("SET jit = on;", "SET jit = off;") } else { settings.to_owned() };
                let settings = format!("{settings} SET statement_timeout = '{timeout_secs}s';");
                pg.run(e, &settings, &sql, &want, repeat)
            }
        })();
        // SQLite expands each reference to a CTE in place: a cone whose expansion passes its compile-time bounds (1000
        // levels deep, 65535 references to a table; past them, a CTE is lost: "no such table") runs as steps, each
        // component a table, made in order.
        let too_big = |x: &str| x.contains("nested too deep") || x.contains("too many references") || x.contains("no such table: r_");
        if steps || !matches!(&ran, Err(x) if e == "sqlite" && too_big(x)) {
            break;
        }
        steps = true;
        }
        let line = match ran {
            Ok(r) => {
                if say {
                    for ((t, n), rel) in r.counts.iter().zip(plan.rules.keys()) {
                        let run = cap.rows(rel, plan.arity[rel]).map_or("-".to_owned(), |(f, rows)| format!("{} ({f})", rows.len()));
                        println!("  {t}: {n} rows; the run's {run}");
                    }
                }
                std::fs::write(work.join(format!("{e}.plan.json")), &r.plan).map_err(|x| x.to_string())?;
                let mut not = if unchecked.is_empty() { String::new() } else { format!(" (unchecked, never held: {})", unchecked.join(" ")) };
                if steps && !counting && e == "sqlite" {
                    not.push_str(" (as steps: too deep for one statement)");
                }
                if r.jit {
                    not.push_str(" (jit)");
                }
                format!("{e}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}{not}", r.first * 1e3, r.cpu * 1e3, r.wall * 1e3, r.rows, r.wrong.as_deref().unwrap_or("ok"))
            }
            // One line, whatever the error held (psql's run over lines).
            Err(x) => format!("{e}\t-\t-\t-\t-\tfailed: {}", x.replace(['\t', '\n', '\r'], " ").chars().take(300).collect::<String>()),
        };
        table.push_str(&line);
        table.push('\n');
        lines.push(line);
    }
    std::fs::write(work.join("results.tsv"), &table).map_err(|x| x.to_string())?;
    Ok(lines)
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
    flag(args, "--engine").unwrap_or("metal").split(',').map(|e| Engine::named(e).unwrap_or_else(|why| {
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
    if args.first().map(String::as_str) == Some("cones") {
        if let Err(e) = cones_main(&args[1..]) {
            eprintln!("join-lab cones: {e}");
            std::process::exit(1);
        }
        return;
    }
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
                    eprintln!("join-lab: diverge takes two engines (--engine metal,metal)");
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
        "walked" => {
            // The engine's walked joins (`RERAIL_CLASS_DUMP=<dir>`), as the work of giving them classes: by why they
            // walked and the step they refused at, weighed by the step profile's CPU (`--work work.tsv`) or their walks'.
            // `--chains`: the chains of parts they have and the generator has not built, for `gen-classes --walked`.
            let mut rules = rerail_join_lab::walked::load(std::path::Path::new(target)).unwrap_or_else(|e| panic!("{e}"));
            if let Some(work) = flag(&args, "--work") {
                let text = std::fs::read_to_string(work).unwrap_or_else(|e| panic!("{work}: {e}"));
                rerail_join_lab::walked::weigh(&mut rules, &text);
            }
            if args.iter().any(|a| a == "--chains") {
                for (chain, ms) in rerail_join_lab::walked::chains(&rules) {
                    println!("{ms:9.1} ms  {}", chain.join(","));
                }
            } else {
                let top = flag(&args, "--top").and_then(|k| k.parse().ok()).unwrap_or(3usize);
                print!("{}", rerail_join_lab::walked::worklist(&rules, top));
            }
        }
        "gen-classes" => {
            // The classes of the catalogue's first `--top N` shapes by their rows (100 by default), each in the forms its
            // parts were read in before forms were named (`rerail_join_gen::in_forms`), and of each `--also` chain (in
            // forms: `Scan<OneRun>,Probe<Search<KeyLed>>`), made by the generator (`rerail_join_gen`): the file `-o`
            // (`join_classes/src/classes.rs`), its kernels beside it, its crates under `--crates`; each shape's chain or
            // why it has none, listed.
            let text = std::fs::read_to_string(target).unwrap_or_else(|e| panic!("{target}: {e}"));
            let cat = rerail_join_lab::catalogue::parse(&text);
            let mut entries: Vec<&rerail_join_lab::catalogue::Entry> = cat.values().collect();
            entries.sort_by_key(|e| e.at);
            let top = flag(&args, "--top").and_then(|k| k.parse().ok()).unwrap_or(100usize);
            // Each chain a generated file builds (`--keep classes.rs`), first, and its kernels' chains in their places.
            let mut chains: Vec<Vec<String>> = Vec::new();
            let mut kernels: Vec<Vec<String>> = Vec::new();
            if let Some(keep) = flag(&args, "--keep") {
                let text = std::fs::read_to_string(keep).unwrap_or_else(|e| panic!("{keep}: {e}"));
                chains = rerail_join_gen::built(&text);
                kernels = rerail_join_gen::kernel_chains(&text);
            }
            let add = |chains: &mut Vec<Vec<String>>, c: Vec<String>| {
                if !chains.contains(&c) {
                    chains.push(c);
                }
            };
            for w in args.windows(2).filter(|w| w[0] == "--also") {
                add(&mut chains, w[1].split(',').map(str::to_owned).collect());
            }
            let mut why = String::from("From the shape catalogue's first shapes by their rows (`join-lab gen-classes`).");
            // And each chain a run of the engine found no class of (`--unfit LOG`, a `RERAIL_PROF` run's report), the
            // dearest first, those run at least `--unfit-min N` times (1 by default) whose walks took at least
            // `--unfit-min-ms MS` of CPU (0 by default). Each `--unfit` report is read, their counts summed.
            let logs: Vec<&String> = args.windows(2).filter(|w| w[0] == "--unfit").map(|w| &w[1]).collect();
            if !logs.is_empty() {
                why.push_str("\nAnd the chains a run of the engine found no class of (`--unfit`: a `RERAIL_PROF` run's report).");
                let min = flag(&args, "--unfit-min").and_then(|k| k.parse().ok()).unwrap_or(1usize);
                let min_ms = flag(&args, "--unfit-min-ms").and_then(|k| k.parse().ok()).unwrap_or(0.0f64);
                let text: String = logs.iter().map(|log| std::fs::read_to_string(log).unwrap_or_else(|e| panic!("{log}: {e}"))).collect::<Vec<_>>().join("\n");
                for (chain, runs, ms) in rerail_join_gen::unbuilt(&text) {
                    let ok = chain.iter().all(|n| rerail_join_gen::check(n).is_ok());
                    let take = ok && runs >= min && ms >= min_ms && !chains.contains(&chain);
                    println!("unfit: {} ({runs} runs, {ms:.1} ms){}", chain.join(","), if take { "" } else if ok { ": not taken" } else { ": no part's form" });
                    if take {
                        chains.push(chain);
                    }
                }
            }
            // And each chain of a walked join the engine dumped (`--walked DIR`, `RERAIL_CLASS_DUMP`'s) the generator has
            // not built, weightiest first, those of at least `--walked-min-ms X` of their walks' CPU (0 by default).
            if let Some(dir) = flag(&args, "--walked") {
                let min = flag(&args, "--walked-min-ms").and_then(|k| k.parse().ok()).unwrap_or(0.0f64);
                let rules = rerail_join_lab::walked::load(std::path::Path::new(dir)).unwrap_or_else(|e| panic!("{e}"));
                for (chain, ms) in rerail_join_lab::walked::chains(&rules) {
                    let chain = if chain.iter().all(|n| rerail_join_gen::check(n).is_ok()) { Some(chain) } else { rerail_join_gen::in_forms(&chain) };
                    if let Some(chain) = chain.filter(|c| ms >= min && !chains.contains(c)) {
                        println!("walked: {} ({ms:.1} ms)", chain.join(","));
                        chains.push(chain);
                    }
                }
            }
            let mut report = Vec::new();
            for e in entries.iter().take(top) {
                let p = rerail_join_lab::generate::parts_of(e);
                if let Ok(names) = &p {
                    let kinds: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
                    if let Some(c) = rerail_join_gen::in_forms(&kinds) {
                        add(&mut chains, c);
                    }
                }
                report.push((e.name.clone(), p));
            }
            // Its arguments as the file records them: the catalogue by its name alone (no machine's path).
            // `-o` and `--crates` and their paths are left out, and every other path is its file's name.
            let out_at = args.iter().position(|a| a == "-o");
            let crates_at = args.iter().position(|a| a == "--crates");
            let shown: Vec<String> = args[1..]
                .iter()
                .enumerate()
                .filter(|&(i, _)| [out_at, crates_at].iter().all(|at| at.is_none_or(|o| i + 1 != o && i + 1 != o + 1)))
                .map(|(i, a)| if i == 0 || matches!(args[i].as_str(), "--keep" | "--unfit" | "--walked") { std::path::Path::new(a).file_name().map_or(a.clone(), |f| f.to_string_lossy().into_owned()) } else { a.clone() })
                .collect();
            let made = rerail_join_gen::classes(&chains, &kernels, &why, &format!("(join-lab gen-classes) {}", shown.join(" "))).unwrap_or_else(|e| panic!("{e}"));
            let mut whys: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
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
                        *whys.entry(key).or_default() += 1;
                    }
                }
            }
            println!("{with} of {} shapes with a class; the rest by why:", report.len());
            let mut whys: Vec<_> = whys.into_iter().collect();
            whys.sort_by_key(|a| std::cmp::Reverse(a.1));
            for (w, n) in whys {
                println!("  {n:4} {w}");
            }
            if let Some(out) = flag(&args, "-o") {
                let dir = std::path::PathBuf::from(flag(&args, "--crates").unwrap_or_else(|| panic!("-o needs --crates DIR, where the class crates go")));
                let trash = std::env::temp_dir().join("join-gen-removed");
                rerail_join_gen::write(&made, std::path::Path::new(&out), &dir, &trash).unwrap_or_else(|e| panic!("{out}: {e}"));
                println!("{} class crates in {}", made.crates.len() - 1, dir.display());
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
            // Each launch's runs' chains of stage records, and the rows the engine's launch left in each one's last
            // table (its after-images).
            for w in waves(target, only) {
                let l = match w.load() {
                    Ok(l) => l,
                    Err(e) => {
                        println!("{}: {e}", w.name());
                        continue;
                    }
                };
                let totals: Vec<u32> = l.records().iter().map(|r| unsafe { *r.totals.add((*r.stage).out_slot as usize) }).collect();
                println!("{}: tables' rows {totals:?}", w.name());
                let chains = l.chains();
                println!("{}: {} labels, {} chains", w.name(), w.labels.len(), chains.len());
                for (i, c) in chains.iter().enumerate() {
                    let label = (w.labels.len() == chains.len()).then(|| &w.labels[i]);
                    let (width, rows) = c.out_rows();
                    println!("chain {i}: {} records{} -> {} rows of {width}", c.records.len(), label.map_or(String::new(), |l| format!(" ({} {}, label's {})", l.shape, l.rule, l.records)), rows.len() / width.max(1));
                    for r in &c.records {
                        println!("  {}", rerail_join_lab::chain::line(r));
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
                                let p = rerail_join_lab::Profile { launch: w.name(), engine: e.name(), shapes: w.labels.iter().map(|l| (l.shape.clone(), l.rule.clone(), l.work)).collect(), dispatches: 0, groups: 0, repeat: 1, best_ms: cpu * 1e3, median_ms: cpu * 1e3, cpu_ms: cpu * 1e3, instructions, cycles, bytes: w.bytes(), same };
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
                        if let Some(of) = flag(&args, "--refs") {
                            for r in l.reference_lines() {
                                if of.split(',').any(|n| r.starts_with(&format!("{n} "))) {
                                    println!("{name} ref {r}");
                                }
                            }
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
