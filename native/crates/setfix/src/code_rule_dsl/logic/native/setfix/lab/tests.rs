use rerail_blocks::vector::Vector;
    use super::super::thread_cpu;
    use rusqlite::Connection;
    use std::path::Path;

    /// The distinct rows of `schema.table`, each as text, sorted.
    fn rows(db: &Connection, schema: &str, table: &str) -> Vec<String> {
        let n: i64 = db.query_row(&format!("SELECT count(*) FROM {schema}.pragma_table_info('{table}')"), [], |r| r.get(0)).unwrap();
        let n = n as usize;
        let mut st = db.prepare(&format!("SELECT * FROM {schema}.{table}")).unwrap();
        let mut out: Vec<String> = st
            .query_map([], |r| (0..n).map(|c| r.get_ref(c).map(|v| format!("{v:?}"))).collect::<rusqlite::Result<Vec<_>>>().map(|v| v.join("\t")))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        out.sort();
        out.dedup();
        out
    }

    /// Gives `db`'s new store the run's atoms, at the run's ids: the texts of `atoms` interned in id order.
    fn same_atoms(db: &Connection, atoms: &Path) {
        let arena = crate::content_store::atoms::Atoms::for_connection(db);
        let src = Connection::open(atoms).unwrap();
        let mut st = src.prepare("SELECT id, text FROM atoms ORDER BY id").unwrap();
        let texts: Vec<(i64, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        let have = arena.len();
        for (id, text) in &texts {
            let id = *id as usize;
            if id < have {
                let mine = arena.with_str(id as crate::content_store::atoms::Sym, str::to_owned).unwrap();
                assert_eq!(&mine, text, "the new store's atom {id} is not the run's");
            }
        }
        let rest: Vec<&str> = texts.iter().filter(|(id, _)| *id as usize >= have).map(|(_, t)| t.as_str()).collect();
        for (chunk, start) in rest.chunks(4096).zip((have..).step_by(4096)) {
            let ids = arena.intern_all(chunk).unwrap();
            for (k, id) in ids.iter().enumerate() {
                assert_eq!(*id as usize, start + k, "atom {:?} took id {id}, the run's is {}", chunk[k], start + k);
            }
        }
    }

    /// Each capture of `RERAIL_RELATIONAL_LAB_REPLAY` run again on a store of its own: its rows against the run's,
    /// and its CPU.
    #[test]
    #[ignore = "reads captures a run made with RERAIL_RELATIONAL_LAB"]
    fn relational_lab() {
        let dir = std::env::var("RERAIL_RELATIONAL_LAB_REPLAY").expect("RERAIL_RELATIONAL_LAB_REPLAY");
        let mut captures: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "sqlite") && p.file_name().is_some_and(|n| n != "atoms.sqlite")).collect();
        captures.sort();
        // `RERAIL_RELATIONAL_LAB_ONLY`: the captures whose name holds it (one stratum sampled alone).
        if let Ok(only) = std::env::var("RERAIL_RELATIONAL_LAB_ONLY") {
            captures.retain(|p| p.file_name().is_some_and(|n| n.to_string_lossy().contains(&only)));
        }
        let (mut same, mut all, mut classes_same) = (0, 0, 0);
        // Each class part of every capture, walk against class (`profile_parts`), for the summary at the end.
        let mut parts: Vec<PartProfile> = Vec::new();
        // Each capture's profiled runs, walk then class: thread CPU, and of it its joins' steps' (ns).
        let mut totals: Vec<(String, [[f64; 2]; 2])> = Vec::new();
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let mut device = Device::default();
        println!("{:>9} {:>9} {:>10}  {:<5} capture", "cpu ms", "solve ms", "rows", "rows");
        for path in captures {
            // A run of its own (decision 0442), as the engine's every call is: the run's settings read once as it first
            // needs them, not from the environment at each read (outside a run, `profile::setting` reads each time; a
            // hot path's then measured the environment).
            let _run = rerail_prof::code_rule_dsl::logic::profile::test_run();
            let store = crate::code_rule_dsl::fixtures::temp();
            drop(crate::content_store::ContentStore::open(&store).unwrap());
            let db = Connection::open(&store).unwrap();
            crate::code_rule_dsl::logic::native::register(&db).unwrap();
            crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
            same_atoms(&db, &Path::new(&dir).join("atoms.sqlite"));
            db.execute("ATTACH ?1 AS cap", [path.to_string_lossy()]).unwrap();
            let get = |k: &str| -> String { db.query_row("SELECT value FROM cap.meta WHERE key = ?1", [k], |r| r.get(0)).unwrap() };
            let (name, spec) = (get("name"), get("spec"));
            let tables: Vec<String> = {
                let mut st = db.prepare("SELECT name FROM cap.sqlite_master WHERE type = 'table' AND name != 'meta'").unwrap();
                st.query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap()
            };
            // Each table into the store, its texts interned as this store's atoms.
            let load = |db: &Connection, only_rels: bool| {
                for t in &tables {
                    if only_rels && !(t.starts_with('r') && t[1..].chars().all(|c| c.is_ascii_digit())) {
                        continue;
                    }
                    let info: Vec<(String, String)> = {
                        let mut st = db.prepare(&format!("SELECT name, type FROM cap.pragma_table_info('{t}')")).unwrap();
                        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap()
                    };
                    let cols: Vec<String> = info.iter().map(|(c, _)| c.clone()).collect();
                    // In `temp`: a write there commits nothing of the store, whose new atoms are pending (0049).
                    db.execute_batch(&format!("DROP TABLE IF EXISTS temp.{t}; CREATE TEMP TABLE {t} ({}); INSERT INTO temp.{t} SELECT * FROM cap.{t};", cols.join(", "))).unwrap();
                }
            };
            load(&db, false);
            let outs: Vec<&String> = tables.iter().filter(|t| t.starts_with("out")).collect();
            // The same stratum on the device (decision 0095, step 4), first: its rows against the run's, row for row,
            // or the reason the device refuses it. Then the relations as they were, for the CPU's run. Not with
            // `RERAIL_RELATIONAL_LAB_HOST_ONLY` (no device work, below).
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            if std::env::var_os("RERAIL_RELATIONAL_LAB_HOST_ONLY").is_none() {
                let dspec = spec.replacen('\n', "\ndevice\n", 1);
                super::super::open(&db, &dspec).unwrap();
                let c0 = process_cpu();
                // In a run of its own, as the engine's: a setting is read once a run, not at each probe (`profile::setting`).
                let result = { let _run = crate::code_rule_dsl::logic::profile::test_run(); super::super::run(&db, &name, 0).unwrap() };
                let cpu = (process_cpu() - c0) * 1e3;
                super::super::close(&db, &name).unwrap();
                let report = super::super::device_report();
                let mut ok = true;
                for out in &outs {
                    let k = &out[3..];
                    let (got, want) = (rows(&db, "temp", &format!("r{k}")), rows(&db, "cap", out));
                    if got != want {
                        ok = false;
                        println!("    device r{k}: {} rows, the run had {}", got.len(), want.len());
                    }
                }
                let _ = result;
                match report {
                    Some(r) if r.refused.is_none() => {
                        device.strata += 1;
                        device.strata_same += usize::from(ok);
                        device.strata_cpu += cpu;
                        device.strata_gpu += r.gpu_seconds * 1e3;
                        device.strata_submissions += r.submissions as usize;
                        println!("    device: {} ({cpu:.1} ms process CPU, GPU {:.2} ms, {} submissions, {} rules, {} stages, read in place {})",
                            if ok { "same" } else { "DIFF" }, r.gpu_seconds * 1e3, r.submissions, r.rules, r.stages, r.in_place);
                    }
                    Some(r) => {
                        device.strata_refused += 1;
                        println!("    device refused: {}", r.refused.unwrap_or_default());
                    }
                    None => println!("    device: no report"),
                }
                load(&db, true);
            }
            // The stratum by its rules' walks, then with each rule whose shape has a join class run by it (the design
            // "Drop-in Join Classes"): each the best of `RERAIL_RELATIONAL_LAB_REPEAT` runs (default 3) from the
            // relations as they were, its rows against the run's.
            let repeat: usize = std::env::var("RERAIL_RELATIONAL_LAB_REPEAT").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
            println!("  {}", path.file_name().unwrap().to_string_lossy());
            // The walk's rows, which the class's must be, whether or not the replay gives the run's.
            let mut walked: Option<Vec<Vec<String>>> = None;
            // `RERAIL_RELATIONAL_LAB_SIDES=walk` or `class`: that side's runs alone (a profile of one side).
            let sides = std::env::var("RERAIL_RELATIONAL_LAB_SIDES").ok();
            for (label, class) in [("walk", false), ("class", true)] {
                if sides.as_deref().is_some_and(|s| s != label) {
                    continue;
                }
                let (mut best, mut best_p) = (f64::INFINITY, f64::INFINITY);
                let mut same = Vec::new();
                let mut each = Vec::new();
                for _ in 0..repeat {
                    load(&db, true);
                    super::super::open(&db, &spec).unwrap();
                    let c0 = thread_cpu();
                    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
                    let p0 = process_cpu();
                    super::super::with_join_classes(class, || super::super::run(&db, &name, 0)).unwrap();
                    each.push((thread_cpu() - c0) * 1e3);
                    best = best.min(each[each.len() - 1]);
                    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
                    {
                        best_p = best_p.min((process_cpu() - p0) * 1e3);
                    }
                    super::super::close(&db, &name).unwrap();
                    same.push(outs.iter().all(|out| rows(&db, "temp", &format!("r{}", &out[3..])) == rows(&db, "cap", out)));
                    let made: Vec<Vec<String>> = outs.iter().map(|out| rows(&db, "temp", &format!("r{}", &out[3..]))).collect();
                    match &walked {
                        None => walked = Some(made),
                        Some(w) => assert!(*w == made, "the stratum's rows by its {label}s differ from its walks'"),
                    }
                }
                println!("    {label:<5} {best:>9.1} ms thread CPU, {best_p:>9.1} ms process CPU, best of {repeat} ({}): rows as the run's {same:?}, as the walk's", each.iter().map(|t| format!("{t:.1}")).collect::<Vec<_>>().join(", "));
            }
            // `RERAIL_CLASS_CAPTURE`: the stratum checked once (each class aside, then its walk), its joins' runs written
            // as class captures for the class lab (`class_site::capture`).
            if std::env::var_os("RERAIL_CLASS_CAPTURE").is_some() {
                load(&db, true);
                super::super::open(&db, &spec).unwrap();
                super::super::checking_join_classes(|| super::super::run(&db, &name, 0)).unwrap();
                super::super::close(&db, &name).unwrap();
            }
            // Profiled (`step_profile`): the stratum by its walks, by its classes, and by its classes counting the keys
            // they look up (apart, as counting them takes time); each join's class parts, walk against class.
            let profiled = |class: bool, keys: bool| {
                load(&db, true);
                super::super::open(&db, &spec).unwrap();
                rerail_prof::code_rule_dsl::logic::profile::set(true);
                let run = || super::super::with_join_classes(class, || super::super::run(&db, &name, 0)).unwrap();
                let c0 = thread_cpu();
                if keys {
                    super::super::with_key_counts(run);
                } else {
                    run();
                }
                let cpu = (thread_cpu() - c0) * 1e3;
                let p = super::super::step_profile(&db, &name).unwrap();
                let joins: u64 = p.iter().map(|j| j.ns.iter().sum::<u64>()).sum();
                println!("    profiled {:<5}{} {cpu:>9.1} ms thread CPU, {:.1} ms of it in its joins' steps", if class { "class" } else { "walk" }, if keys { " counting keys" } else { "" }, joins as f64 / 1e6);
                rerail_prof::code_rule_dsl::logic::profile::set(false);
                super::super::close(&db, &name).unwrap();
                (p, [cpu, joins as f64 / 1e6])
            };
            let ((w, wt), (c, ct), (k, _)) = (profiled(false, false), profiled(true, false), profiled(true, true));
            let capture = path.file_name().unwrap().to_string_lossy().into_owned();
            totals.push((capture.clone(), [wt, ct]));
            profile_parts(&capture, &w, &c, &k, &mut parts);
            load(&db, true);
            super::super::open(&db, &spec).unwrap();
            // `RERAIL_RELATIONAL_LAB_HOST_ONLY`: the captures alone, no device work (the run's own CPU and memory).
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            if std::env::var_os("RERAIL_RELATIONAL_LAB_HOST_ONLY").is_none() {
                device.add(&super::super::scans(&db, &name).unwrap());
                device.tiles(&super::super::tiles(&db, &name).unwrap());
            }
            let c0 = thread_cpu();
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            let p0 = process_cpu();
            // In a run of its own, as the engine's: a setting is read once a run, not at each probe (`profile::setting`).
            let result = { let _run = crate::code_rule_dsl::logic::profile::test_run(); super::super::run(&db, &name, 0).unwrap() };
            let cpu = (thread_cpu() - c0) * 1e3;
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            {
                device.strata_cpu_host += (process_cpu() - p0) * 1e3;
            }
            super::super::close(&db, &name).unwrap();
            let solve: f64 = result.split_whitespace().nth(5).and_then(|s| s.parse().ok()).unwrap_or(f64::NAN);
            let mut ok = true;
            let mut n = 0;
            for out in &outs {
                let k = &out[3..];
                let (got, want) = (rows(&db, "temp", &format!("r{k}")), rows(&db, "cap", out));
                n += want.len();
                if got != want {
                    ok = false;
                    println!("    r{k}: {} rows, the run had {}", got.len(), want.len());
                }
            }
            all += 1;
            same += usize::from(ok);
            println!("{cpu:>9.1} {solve:>9.1} {n:>10}  {:<5} {}", if ok { "same" } else { "DIFF" }, path.file_name().unwrap().to_string_lossy());
            // The walk against the classes ("Drop-in Join Classes"): the stratum replayed with each rule of a shape a
            // class is built of run by the walk, then by its class (the call at the walk's top), best of
            // `RERAIL_RELATIONAL_LAB_REPEAT` runs each; both runs' relations the run's, their counts equal.
            let repeat: usize = std::env::var("RERAIL_RELATIONAL_LAB_REPEAT").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
            let mut sides: Vec<(f64, Vec<Vec<(i64, i64)>>, bool, u64)> = Vec::new();
            // `RERAIL_RELATIONAL_LAB_MODES`: the sides run, `1` walked and `2` by class (both by default; one side
            // alone to sample it).
            let modes: Vec<u8> = std::env::var("RERAIL_RELATIONAL_LAB_MODES").map_or_else(|_| vec![1, 2], |m| m.split(',').filter_map(|x| x.trim().parse().ok()).collect());
            for &mode in &modes {
                let class = mode == 2;
                let _ = super::super::runs::take_built();
                let _ = super::super::take_probed_whole();
                let _ = super::super::take_class_repeats();
                // Every column read counted by kind and how (`rerail_blocks::col::reads`), this side's alone.
                let count_reads = std::env::var_os("RERAIL_COUNT_READS").is_some();
                rerail_blocks::col::reads::count(count_reads);
                let _ = rerail_blocks::col::reads::take();
                let (mut best, mut counts, mut right) = (f64::INFINITY, Vec::new(), true);
                let mut close_best = f64::INFINITY;
                // Timed without the write-back (the rows into SQLite's tables, no part of the join), then once untimed
                // with it, its tables' rows checked against the run's.
                for check in std::iter::repeat_n(false, repeat.max(1)).chain([true]) {
                    super::super::set_write_back(if check { 1 } else { 2 });
                    // The census counts the timed runs alone (the check's write-back reads are no part of them).
                    rerail_blocks::col::reads::count(count_reads && !check);
                    load(&db, true);
                    super::super::open(&db, &spec).unwrap();
                    let c0 = thread_cpu();
                    { let _run = crate::code_rule_dsl::logic::profile::test_run(); super::super::with_join_classes(class, || super::super::run(&db, &name, 0)).unwrap(); }
                    if count_reads && !check {
                        super::super::name_reads(&db, &name).unwrap();
                    }
                    if !check {
                        best = best.min((thread_cpu() - c0) * 1e3);
                    }
                    counts = super::super::step_counts(&db, &name).unwrap();
                    // Close timed apart (its freeze of the run's relations: their orders and seals), its reads not
                    // counted.
                    rerail_blocks::col::reads::count(false);
                    let c1 = thread_cpu();
                    super::super::close(&db, &name).unwrap();
                    if !check {
                        close_best = close_best.min((thread_cpu() - c1) * 1e3);
                    }
                    if check {
                        right &= outs.iter().all(|out| rows(&db, "temp", &format!("r{}", &out[3..])) == rows(&db, "cap", out));
                    }
                }
                super::super::set_write_back(0);
                // The orders the wave's rows came in (`Fresh::settle_as_came`), every run of this side.
                let orders = super::super::take_settle_orders();
                let all: u64 = orders.iter().map(|o| o.2).sum();
                if all > 0 {
                    let first: u64 = orders.iter().filter(|(f, c, _)| !c.is_empty() && c.len() >= f.len() && c[..f.len()] == f[..]).map(|o| o.2).sum();
                    let none: u64 = orders.iter().filter(|(_, c, _)| c.is_empty()).map(|o| o.2).sum();
                    let mut top: Vec<_> = orders.iter().filter(|(_, c, _)| !c.is_empty()).collect();
                    top.sort_by_key(|o| std::cmp::Reverse(o.2));
                    let pct = |x: u64| 100.0 * x as f64 / all as f64;
                    println!("    mode {mode}: rows settled as they came {all}: in the first order {:.0}%, another {:.0}%, in none {:.0}%; most: {}", pct(first), pct(all - first - none), pct(none),
                        top.iter().take(4).map(|(f, c, n)| format!("{c:?} (first {f:?}) {:.0}%", pct(*n))).collect::<Vec<_>>().join(", "));
                }
                // The rows the orders' runs were built of (`runs::take_built`), every repeat of this side.
                let [in_place, led, sorted] = super::super::runs::take_built();
                if count_reads {
                    rerail_blocks::col::reads::count(false);
                    println!("    mode {mode}: column reads (every repeat):\n{}", rerail_blocks::col::reads::report());
                    println!("    mode {mode}: column reads by relation:\n{}", rerail_blocks::col::reads::report_census());
                    println!("    mode {mode}: untagged raw reads, sampled:\n{}", rerail_blocks::col::reads::report_traces());
                }
                println!("    mode {mode}: close {close_best:.1} ms");
                println!("    mode {mode}: order rows taken in place {in_place}, sorted within ties only {led}, sorted {sorted}; probes of whole rows by the set {}", super::super::take_probed_whole());
                // Candidates the class passed over as repeats (`take_class_repeats`): its counts past them fewer.
                let repeats = super::super::take_class_repeats();
                if repeats > 0 {
                    println!("    mode {mode}: {repeats} candidates passed over as repeats, every run of this side");
                }
                sides.push((best, counts, right, repeats));
            }
            if sides.len() < 2 {
                println!("    mode {modes:?}: {:.1} ms", sides.first().map_or(0.0, |s| s.0));
                classes_same += 1;
                crate::code_rule_dsl::prof::report(&name);
                drop(db);
                let _ = std::fs::remove_file(&store);
                continue;
            }
            let (walk, class) = (&sides[0], &sides[1]);
            // Rows right on both sides, and the counts the same unless the class passed over repeats (its bindings
            // past them fewer).
            let agree = walk.2 && class.2 && (walk.1 == class.1 || class.3 > 0);
            classes_same += usize::from(agree);
            println!("    walk {:.1} ms, class {:.1} ms: {}", walk.0, class.0, if agree && class.3 > 0 { format!("same rows; {} candidates passed over as repeats, so the counts past them are fewer", class.3) } else if agree { "same rows and counts".to_string() } else { format!("DIFF: the walk's rows {}, the class's rows {}, counts {}", if walk.2 { "right" } else { "wrong" }, if class.2 { "right" } else { "wrong" }, if walk.1 == class.1 { "same" } else { "differ" }) });
            for (p, (w, c)) in walk.1.iter().zip(&class.1).enumerate().filter(|(_, (w, c))| w != c) {
                println!("      probe {p}: walked {w:?}, by class {c:?}");
            }
            if walk.1.len() != class.1.len() {
                println!("      {} probes walked, {} by class; past the shorter: {:?} / {:?}", walk.1.len(), class.1.len(), walk.1.get(class.1.len()..), class.1.get(walk.1.len()..));
            }
            // The profile's counts (`RERAIL_PROF`), the capture's run's, among them each chain of parts no class is
            // built of (`class::UNBUILT`): what `join-lab gen-classes --unfit` reads.
            crate::code_rule_dsl::prof::report(&name);
            drop(db);
            let _ = std::fs::remove_file(&store);
        }
        println!("{same} of {all} captures give the run's rows; {classes_same} of {all} walked and by class, the same rows and counts");
        report_parts(&parts);
        // By program (a capture's name less its stratum's number): the profiled runs' thread CPU, and of it the
        // joins' steps', walk against class.
        let mut by: std::collections::BTreeMap<String, [[f64; 2]; 2]> = Default::default();
        for (capture, t) in &totals {
            let program = capture.trim_end_matches(".sqlite").rsplit_once('-').map_or(capture.as_str(), |(p, _)| p).to_owned();
            for (key, t) in [(program, t), ("all".to_owned(), t)] {
                let e = by.entry(key).or_default();
                for s in 0..2 {
                    for x in 0..2 {
                        e[s][x] += t[s][x];
                    }
                }
            }
        }
        println!("\n== By program, profiled (ms thread CPU; of it, its joins' steps)");
        for (p, t) in &by {
            println!("{p:<40} walk {:>8.1} (steps {:>8.1}) | class {:>8.1} (steps {:>8.1}) | steps class/walk {:.2}", t[0][0], t[0][1], t[1][0], t[1][1], t[1][1] / t[0][1].max(1e-9));
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        device.report();
        assert_eq!(same, all);
        assert_eq!(classes_same, all, "a capture's rows or counts differ between the walk and the classes");
    }

    /// The process's CPU seconds, user and system (every thread's: Metal's completion threads too).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    /// A class part of a join of a capture, profiled by walk and by class: its steps' CPU (`ns`), rows in and out, and
    /// lookups (`LOOKUPS`, the walk's then the class's; the distinct keys from the class's counting run).
    struct PartProfile {
        capture: String,
        join: String,
        part: String,
        rows: [u64; 2],
        ns: [u64; 2],
        lookups: [[u64; super::super::LOOKUPS]; 2],
        distinct: u64,
    }

    /// Each join that ran by its class in capture `capture`: its parts, each walk (`w`) against class (`c`), the
    /// distinct keys from the counting run (`k`), printed and kept in `out`; the head's rows made a part of its own.
    /// A join that walked with classes on is one part, `walked: ` and why (`JoinSteps::walked`), its whole time.
    fn profile_parts(capture: &str, w: &[super::super::JoinSteps], c: &[super::super::JoinSteps], k: &[super::super::JoinSteps], out: &mut Vec<PartProfile>) {
        for ((w, c), k) in w.iter().zip(c).zip(k) {
            let join = format!("{}{} :- {}", c.head, c.delta.map_or_else(|| " (seed)".to_owned(), |d| format!(" (delta at {d})")), c.steps.join(" , "));
            if c.parts.is_empty() {
                let Some(why) = c.walked else { continue };
                let ns = [w.ns.iter().sum::<u64>(), c.ns.iter().sum::<u64>()];
                let rows = [c.rows.first().map_or(0, |r| r[0]), c.rows.last().map_or(0, |r| r[1])];
                println!("    walked ({why}): walk {:.1} us, classes on {:.1} us, rows {}:{} | {join}", ns[0] as f64 / 1e3, ns[1] as f64 / 1e3, rows[0], rows[1]);
                out.push(PartProfile { capture: capture.to_owned(), join, part: format!("walked: {why}"), rows, ns, lookups: [[0; super::super::LOOKUPS]; 2], distinct: 0 });
                continue;
            }
            println!("    join {join}");
            println!("      {:<10} {:>5} {:>17} | {:>9} {:>9} {:>8} {:>8} {:>9} {:>8} {:>7} | {:>9} {:>9} {:>8} {:>9} {:>8} | {:>8}", "part", "steps", "rows in:out", "walk us", "lookups", "memo", "walked", "found", "passed", "x", "class us", "lookups", "walked", "found", "x", "distinct");
            let n = c.steps.len();
            let mut spans: Vec<(String, usize, usize)> = c.parts.iter().map(|&(p, i, s)| (p.to_owned(), i, s)).collect();
            spans.push(("head".to_owned(), n, 1));
            for (part, i, span) in spans {
                let sum = |v: &[u64]| v.get(i..(i + span).min(v.len())).map_or(0, |s| s.iter().sum::<u64>());
                let look = |s: &super::super::JoinSteps| -> [u64; super::super::LOOKUPS] { std::array::from_fn(|x| s.lookups.get(i..(i + span).min(n)).map_or(0, |l| l.iter().map(|a| a[x]).sum())) };
                let rows = if i < n { [c.rows[i][0], c.rows[(i + span).min(n) - 1][1]] } else { [c.rows.last().map_or(0, |r| r[1]); 2] };
                let p = PartProfile { capture: capture.to_owned(), join: join.clone(), part: if span > 1 { format!("{part} {i}..{}", i + span) } else { format!("{part} {i}") }, rows, ns: [sum(&w.ns), sum(&c.ns)], lookups: [look(w), look(c)], distinct: look(k)[4] };
                let per = |l: u64, d: u64| if d == 0 { "-".to_owned() } else { format!("{:.1}", l as f64 / d as f64) };
                println!("      {:<10} {:>5} {:>17} | {:>9.1} {:>9} {:>8} {:>8} {:>9} {:>8} {:>7} | {:>9.1} {:>9} {:>8} {:>9} {:>8} | {:>8}",
                    part, if span > 1 { format!("{i}..{}", i + span) } else { i.to_string() }, format!("{}:{}", rows[0], rows[1]),
                    p.ns[0] as f64 / 1e3, p.lookups[0][0], p.lookups[0][5], p.lookups[0][1], p.lookups[0][2], p.lookups[0][3], per(p.lookups[0][0], p.distinct),
                    p.ns[1] as f64 / 1e3, p.lookups[1][0], p.lookups[1][1], p.lookups[1][2], per(p.lookups[1][0], p.distinct), p.distinct);
                // A class part's lookups are at most its walk's, the walk's memo's answers counted (a probe by a
                // constant: the walk looks its key up once and answers it from its memo after): a key a chunk's rows
                // share is looked up once.
                // A step the walk ran inside another's form (its rows found, none of its lookups counted at it: flow0's
                // `probe2-exists` after three probes) has no lookups of its own to hold the class's to.
                let walk_counted = p.lookups[0].iter().any(|&l| l > 0) || p.rows[0] == 0;
                if matches!(part.as_str(), "Probe" | "Semi" | "Anti" | "Agg") && walk_counted {
                    let walk = p.lookups[0][0] + p.lookups[0][5];
                    assert!(p.lookups[1][0] <= walk, "{capture}: {join}: {} looks up {} keys, its walk {} and {} from its memo; the walk's steps' lookups {:?}, the class's {:?}", p.part, p.lookups[1][0], p.lookups[0][0], p.lookups[0][5], w.lookups, c.lookups);
                }
                out.push(p);
            }
        }
    }

    /// The parts of every capture: their totals by part, walk against class, and the parts whose class spends most
    /// over its walk, each with its lookups against its distinct keys (`x`: lookups a distinct key).
    fn report_parts(parts: &[PartProfile]) {
        let mut by: std::collections::BTreeMap<&str, ([u64; 2], [u64; 2], [u64; 2], u64, u64)> = Default::default();
        for p in parts {
            let kind = if p.part.starts_with("walked: ") { p.part.as_str() } else { p.part.split(' ').next().unwrap_or("") };
            let e = by.entry(kind).or_default();
            for s in 0..2 {
                e.0[s] += p.ns[s];
                e.1[s] += p.lookups[s][0];
                e.2[s] += p.lookups[s][1];
            }
            e.3 += p.distinct;
            e.4 += 1;
        }
        let walked = parts.iter().filter(|p| p.part.starts_with("walked: "));
        let (wn, wc) = walked.fold((0usize, 0u64), |(n, c), p| (n + 1, c + p.ns[1]));
        let all: u64 = parts.iter().map(|p| p.ns[1]).sum();
        println!("\n== Joins with classes on: {:.2} ms in all, {:.2} ms ({:.0}%) in {wn} joins that walked", all as f64 / 1e6, wc as f64 / 1e6, 100.0 * wc as f64 / all.max(1) as f64);
        println!("\n== Class parts against their walks, by part ({} parts of joins run by their classes; a walked join one part)", parts.len() - wn);
        println!("{:<10} {:>6} | {:>10} {:>10} {:>8} | {:>11} {:>11} | {:>11} {:>11} | {:>11}", "part", "parts", "walk ms", "class ms", "class/w", "walk looks", "class looks", "walk walked", "class walked", "distinct");
        for (k, e) in &by {
            println!("{:<10} {:>6} | {:>10.2} {:>10.2} {:>8.2} | {:>11} {:>11} | {:>11} {:>11} | {:>11}", k, e.4, e.0[0] as f64 / 1e6, e.0[1] as f64 / 1e6, e.0[1] as f64 / e.0[0].max(1) as f64, e.1[0], e.1[1], e.2[0], e.2[1], e.3);
        }
        let mut worst: Vec<&PartProfile> = parts.iter().filter(|p| p.ns[1] > p.ns[0] && !p.part.starts_with("walked: ")).collect();
        worst.sort_by_key(|p| std::cmp::Reverse(p.ns[1] - p.ns[0]));
        println!("\n== The parts whose class spends most over its walk (us; lookups, walked, found; x lookups a distinct key)");
        for p in worst.iter().take(25) {
            let per = |l: u64| if p.distinct == 0 { "-".to_owned() } else { format!("{:.1}", l as f64 / p.distinct as f64) };
            println!("{:>8.1} over: walk {:>8.1} us {}/{}/{} memo {} passed {} x{} | class {:>8.1} us {}/{}/{} x{} | rows {}:{} distinct {} | {} | {} | {}",
                (p.ns[1] - p.ns[0]) as f64 / 1e3, p.ns[0] as f64 / 1e3, p.lookups[0][0], p.lookups[0][1], p.lookups[0][2], p.lookups[0][5], p.lookups[0][3], per(p.lookups[0][0]),
                p.ns[1] as f64 / 1e3, p.lookups[1][0], p.lookups[1][1], p.lookups[1][2], per(p.lookups[1][0]), p.rows[0], p.rows[1], p.distinct, p.part, p.capture, p.join);
        }
    }

    fn process_cpu() -> f64 {
        rerail_gpu::os::process_cpu()
    }

    /// The captures' fused filters over input relations (`setfix::scans`), each run on Metal over its rows in the
    /// 16-bit layout (`metal_rows`) and checked against the CPU's rows.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[derive(Default)]
    struct Device { strata: usize, strata_same: usize, strata_refused: usize, strata_cpu: f64, strata_cpu_host: f64, strata_gpu: f64, strata_submissions: usize, probe: Probe, sort_cpu: f64, sort_same: usize, joins: usize, joins_same: usize, pairs: usize, tile_pairs: usize, compared: u64, join_cpu: f64, join_gpu: f64, tile_host: f64, cases: usize, same: usize, unsupported: usize, rows: usize, passed: usize, cpu: f64, gpu: f64, bytes: usize, wide: usize, forms: [usize; 3] }

    /// The device's sort and probe joins: joins run and right, sorts and the joins that found theirs resident, GPU and
    /// host CPU (the sorts' and probes' encoding and the pairs' read), and the keys' bytes.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[derive(Default)]
    struct Probe { upload: f64, submissions: usize, joins: usize, same: usize, off: usize, sorts: usize, resident: usize, sort_gpu: f64, probe_gpu: f64, host: f64, right_host: f64, bytes: usize, wide: usize }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    impl Device {
        fn add(&mut self, cases: &[super::super::ScanCase]) {
            use crate::code_rule_dsl::logic::native::setfix::rowcode::Word;
            use crate::code_rule_dsl::transducer::packed::metal_rows::{Form, Input, Resident, scan};
            for case in cases {
                let n = case.gathered.first().map_or(0, |g| g.1.len());
                let at = |c: usize| case.gathered.iter().position(|g| g.0 == c).expect("gathered");
                let inputs: Vec<Input> = case.inputs.iter().map(|w| match *w { Word::Col(c) => Input::Col(at(c)), Word::Doc(c) => Input::Doc(at(c)), Word::Held(_) | Word::Look(..) | Word::Bound { .. } | Word::Call(_) | Word::Has(_) => unreachable!("a scan case asks no input, calls nothing and spans no bindings") }).collect();
                let cols: Vec<&[i64]> = case.gathered.iter().map(|g| g.1.as_slice()).collect();
                let resident = Resident::new(&cols, n).expect("resident");
                let got = match scan(&case.program, &inputs, &resident, &case.params) {
                    Ok(s) => s,
                    Err(_) => { self.unsupported += 1; continue; }
                };
                let mut rows = got.rows.clone();
                rows.sort_unstable();
                self.cases += 1;
                if rows == case.passed { self.same += 1 } else { println!("    device DIFF {}: {} rows, the CPU {}", case.rule, rows.len(), case.passed.len()) }
                self.rows += n;
                self.passed += case.passed.len();
                self.cpu += case.cpu_seconds;
                self.gpu += got.gpu_seconds;
                self.bytes += resident.bytes;
                self.wide += 8 * n * cols.len();
                for f in &resident.forms { self.forms[match f { Form::Low16 => 0, Form::I32 => 1, Form::I64 => 2 }] += 1; }
            }
        }

        fn tiles(&mut self, cases: &[super::super::TileCase]) {
            use crate::code_rule_dsl::transducer::packed::metal_rows::{Form, Joined, Resident, tile_join};
            use crate::code_rule_dsl::transducer::packed::metal_sort::{Column, Keyed, probe};
            use crate::code_rule_dsl::transducer::packed::rows_sort;
            let same = |got: &[[u32; 2]], case: &super::super::TileCase, how: &str| -> bool {
                let mut pairs = got.to_vec();
                pairs.sort_unstable();
                let mut want = case.pairs.clone();
                want.sort_unstable();
                if pairs != want { println!("    join DIFF {how} {}: {} pairs, the CPU {}", case.rule, pairs.len(), want.len()) }
                pairs == want
            };
            // The capture's right sides sorted on the device, each once: the joins after its first find it resident.
            let mut resident: std::collections::HashMap<&str, Keyed> = std::collections::HashMap::new();
            let mut host_sorted: std::collections::HashMap<&str, rows_sort::Keyed> = std::collections::HashMap::new();
            for case in cases {
                let (nl, nr) = (case.left[0].len(), case.right[0].len());
                let k = case.left.len();
                self.pairs += case.pairs.len();
                self.join_cpu += case.cpu_seconds;
                let l: Vec<&[i64]> = case.left.iter().map(|v| v.as_slice()).collect();
                let r: Vec<&[i64]> = case.right.iter().map(|v| v.as_slice()).collect();
                // The CPU's sort join: the right radix-sorted by key 0 on the host once a capture, the left per join,
                // their runs merged.
                let c0 = process_cpu();
                let keyed = host_sorted.entry(case.right_key.as_str()).or_insert_with(|| rows_sort::Keyed::new(r[0]));
                let sorted = rows_sort::join_keyed(&l, keyed, &r);
                self.sort_cpu += process_cpu() - c0;
                self.sort_same += usize::from(same(&sorted, case, "sort join"));
                // The device: the right side sorted by key 0 (once a capture), the left uploaded and probing it. Its
                // host CPU is the process's (Metal's completion threads too).
                let h0 = process_cpu();
                let keyed = match resident.entry(case.right_key.as_str()) {
                    std::collections::hash_map::Entry::Occupied(e) => {
                        self.probe.resident += 1;
                        Ok(&*e.into_mut())
                    }
                    std::collections::hash_map::Entry::Vacant(e) => {
                        let u0 = process_cpu();
                        let columns = r.iter().map(|c| Column::upload(c)).collect::<Result<Vec<_>, _>>();
                        self.probe.upload += process_cpu() - u0;
                        let sorted = columns.and_then(Keyed::sort);
                        self.probe.right_host += process_cpu() - h0;
                        sorted.map(|s| {
                            self.probe.sorts += 1;
                            self.probe.bytes += s.bytes;
                            &*e.insert(s)
                        })
                    }
                };
                let got = keyed.and_then(|keyed| {
                    let u0 = process_cpu();
                    let left = l.iter().map(|c| Column::upload(c)).collect::<Result<Vec<_>, _>>()?;
                    self.probe.upload += process_cpu() - u0;
                    let bytes: usize = left.iter().map(Column::bytes).sum();
                    probe(&left, keyed, case.left[0].len() * 2).map(|p| (p, bytes))
                });
                self.probe.host += process_cpu() - h0;
                match got {
                    Ok((p, bytes)) => {
                        self.probe.joins += 1;
                        self.probe.same += usize::from(same(&p.pairs, case, "by sort and probe"));
                        self.probe.probe_gpu += p.gpu_seconds;
                        self.probe.submissions += p.submissions as usize;
                        self.probe.bytes += bytes;
                        self.probe.wide += 8 * k * (nl + nr);
                    }
                    Err(_) => self.probe.off += 1,
                }
                // By chunk, when key 0 is a node column of one chunk on both sides: the first key that is.
                let t0 = process_cpu();
                let order = (0..k).find_map(|k0| {
                    let mut keys: Vector<usize> = rerail_blocks::vector![k0];
                    keys.extend((0..k).filter(|&x| x != k0));
                    let l: Vec<&[i64]> = keys.iter().map(|&x| case.left[x].as_slice()).collect();
                    let r: Vec<&[i64]> = keys.iter().map(|&x| case.right[x].as_slice()).collect();
                    // Node ids: `d << 32 | i`, so a key 0 under 2^32 is not one (a number of a chunk of its own).
                    let nodes = case.left[k0].iter().chain(&case.right[k0]).all(|&v| v >> 32 > 0);
                    if !nodes { return None; }
                    let (l, r) = (Resident::new(&l, nl).ok()?, Resident::new(&r, nr).ok()?);
                    (l.forms[0] == Form::Low16 && r.forms[0] == Form::Low16).then_some((l, r))
                });
                let Some((lr, rr)) = order else { continue };
                let keys: Vector<usize> = (0..k).collect();
                let got: Result<Joined, _> = tile_join(&lr, &keys, &rr, &keys);
                self.tile_host += process_cpu() - t0;
                let Ok(got) = got else { continue };
                self.joins += 1;
                self.joins_same += usize::from(same(&got.pairs, case, "by chunk"));
                self.compared += got.compared;
                self.tile_pairs += got.pairs.len();
                self.join_gpu += got.gpu_seconds;
            }
            // The sorts ran ahead of their probes, unwaited: their GPU time once all completed.
            self.probe.sort_gpu += resident.values().map(Keyed::gpu_seconds).sum::<f64>();
        }

        fn report(&self) {
            println!(
                "device strata: {} of {} give the run's rows, {} refused; process CPU {:.1} ms on the device ({:.1} ms GPU, {} submissions) against {:.1} ms on the CPU (every capture)",
                self.strata_same, self.strata, self.strata_refused, self.strata_cpu, self.strata_gpu, self.strata_submissions, self.strata_cpu_host
            );
            assert_eq!(self.strata_same, self.strata, "every stratum the device runs gives the run's rows");
            let p = &self.probe;
            println!(
                "joins: {} pairs; CPU hash join {:.1} ms; CPU sort join, each right side sorted once a capture, {:.1} ms ({} of {} give the hash join's pairs)",
                self.pairs, self.join_cpu * 1e3, self.sort_cpu * 1e3, self.sort_same, p.joins + p.off
            );
            println!(
                "device sort and probe: {} of {} give the CPU's pairs ({} not on the device); {} sorts, {} joins found theirs resident, {} submissions; GPU sort {:.1} ms, probe {:.1} ms; host CPU {:.1} ms ({:.1} ms of it the right sides' upload and sort, {:.1} ms every upload); on the device {} kB, the keys {} kB as i64",
                p.same, p.joins, p.off, p.sorts, p.resident, p.submissions + p.sorts, p.sort_gpu * 1e3, p.probe_gpu * 1e3, p.host * 1e3, p.right_host * 1e3, p.upload * 1e3, p.bytes >> 10, p.wide >> 10
            );
            println!(
                "device tile by chunk: {} of {} give the CPU's pairs ({} pairs), {} compared, GPU {:.1} ms, host CPU {:.1} ms",
                self.joins_same, self.joins, self.tile_pairs, self.compared, self.join_gpu * 1e3, self.tile_host * 1e3
            );
            assert_eq!(self.sort_same, p.joins + p.off, "every CPU sort join gives the hash join's pairs");
            assert_eq!(self.joins_same, self.joins, "every chunk tile join gives the CPU's pairs");
            assert_eq!(p.same, p.joins, "every sort and probe join gives the CPU's pairs");
            println!(
                "device scans: {} of {} give the CPU's rows ({} not on the device); {} rows in, {} passed; CPU {:.1} ms, GPU {:.1} ms; columns {} kB as 16-bit layout, {} kB as i64 (low16 {}, i32 {}, i64 {})",
                self.same, self.cases, self.unsupported, self.rows, self.passed, self.cpu * 1e3, self.gpu * 1e3, self.bytes >> 10, self.wide >> 10, self.forms[0], self.forms[1], self.forms[2]
            );
            assert_eq!(self.same, self.cases, "every device scan gives the CPU's rows");
        }
    }
