//! `class-lab <dir> [--secs S] [--only <text>] [--steps]`: each class capture in `<dir>` (`join_classes::capture`,
//! written by setfix under `RERAIL_CLASS_CAPTURE`) run again by its class over its blocks where they lie
//! (`replay::run`), as many times as its runs' thread CPU takes to reach `S` seconds (default 2, so a profiler has a
//! run long enough to sample): the best run and the mean, against the run's walk's and setfix's class's; its rows
//! against the walk's. A capture the replay has no form of says why.

use rerail_join_classes::{capture, replay};

fn thread_cpu_ns() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: a valid out pointer.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(dir) = args.first() else {
        eprintln!("usage: class-lab <capture dir> [--secs S] [--only <text>] [--steps]");
        std::process::exit(2);
    };
    let flag = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1));
    let secs: f64 = flag("--secs").and_then(|v| v.parse().ok()).unwrap_or(2.0);
    let budget = (secs * 1e9) as u64;
    let only = flag("--only");
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir}: {e}")).filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "cls")).collect();
    files.sort();
    let (mut same, mut ran, mut refused) = (0, 0, 0);
    let mut sums = [0u64; 3];
    println!("{:>10} {:>10} {:>10} {:>10} {:>8} {:>7} {:>9}  {:<5} capture | chain", "walk us", "setfix us", "lab us", "mean us", "runs", "lab/w", "rows", "rows");
    for path in files {
        let c = match capture::read(&path) {
            Ok(c) => c,
            Err(e) => {
                println!("unreadable: {e}");
                continue;
            }
        };
        if only.is_some_and(|o| !c.name.contains(o.as_str()) && !c.rule.contains(o.as_str())) {
            continue;
        }
        // The directory as every reader reads it (decision 0740: runs by reference).
        let dir = rerail_blocks::atoms::AtomsDir::new(&c.runs);
        let atoms = dir.root();
        let (mut best, mut total, mut runs) = (u64::MAX, 0u64, 0u64);
        let mut last = None;
        while total < budget || runs == 0 {
            let t0 = thread_cpu_ns();
            let r = replay::run(&c, atoms, &|parts, counts, emit| rerail_join_classes::class::run_site(parts, counts, &(), emit));
            let t = thread_cpu_ns() - t0;
            (best, total, runs) = (best.min(t), total + t, runs + 1);
            let refused = r.is_err();
            last = Some(r);
            if refused {
                break;
            }
        }
        let mean = total as f64 / runs as f64;
        let chain = c.chain.join(",");
        match last.expect("a run") {
            Err(why) => {
                refused += 1;
                println!("{:>10.1} {:>10.1} {:>10} {:>10} {:>8} {:>7} {:>9}  {:<5} {} | {chain}: {why}", c.walk_ns as f64 / 1e3, c.class_ns as f64 / 1e3, "-", "-", "-", "-", "-", "-", c.name);
            }
            Ok(r) => {
                ran += 1;
                // SAFETY: `atoms` is `dir`'s root, the capture's atoms' directory, which lives through the loop.
                let (w, l) = unsafe { replay::rows_of(&c, &r, atoms) }.unwrap_or_else(|e| panic!("{}: {e}", c.name));
                let ok = w == l;
                same += usize::from(ok);
                for (s, v) in sums.iter_mut().zip([c.walk_ns, c.class_ns, best]) {
                    *s += v;
                }
                println!("{:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>8} {:>7.2} {:>9}  {:<5} {} | {chain}", c.walk_ns as f64 / 1e3, c.class_ns as f64 / 1e3, best as f64 / 1e3, mean / 1e3, runs, best as f64 / c.walk_ns.max(1) as f64, l.len(), if ok { "same" } else { "DIFF" }, c.name);
                if args.iter().any(|a| a == "--steps") {
                    let counted = replay::run_counting(&c, atoms, &|parts, counts, emit| rerail_join_classes::class::run_site(parts, counts, &(), emit), true).ok();
                    for (k, name) in c.chain.iter().enumerate() {
                        let [cands, keys] = r.cands.get(k).copied().unwrap_or_default();
                        let distinct = counted.as_ref().and_then(|d| d.distinct.get(k).copied().flatten()).map_or(String::new(), |d| format!(", {d} distinct"));
                        let per = if keys > 0 { format!(", {cands} candidates for {keys} keys ({:.1} a key){distinct}", cands as f64 / keys as f64) } else { String::new() };
                        println!("      {k:>2} {name:<10} rows in {:>9}{per}", r.counts.get(k).copied().unwrap_or(0));
                    }
                }
                if args.iter().any(|a| a == "--cols") {
                    for (k, rows, cols) in replay::probe_cols(&c) {
                        let cs: Vec<String> = cols.iter().map(|(col, t)| format!("c{col} [const {} pack {} runs {} line {} groups {} dict {} plain {}]", t[0], t[1], t[2], t[3], t[4], t[5], t[6])).collect();
                        println!("      part {k} ({}): {rows} rows; {}", c.chain.get(k).map_or("", |s| s.as_str()), cs.join("; "));
                    }
                }
                if !ok {
                    println!("      walk {} rows, lab {} rows; first differing: walk {:?} lab {:?}", w.len(), l.len(), w.iter().zip(&l).find(|(a, b)| a != b).map(|x| x.0), w.iter().zip(&l).find(|(a, b)| a != b).map(|x| x.1));
                }
            }
        }
    }
    println!("\n{ran} run ({same} with the walk's rows), {refused} refused; ran: walk {:.1} ms, setfix's class {:.1} ms, lab {:.1} ms", sums[0] as f64 / 1e6, sums[1] as f64 / 1e6, sums[2] as f64 / 1e6);
}
