//! `class-lab <dir> [--repeat N] [--only <text>]`: each class capture in `<dir>` (`join_classes::capture`, written by
//! setfix under `RERAIL_CLASS_CAPTURE`) run again by its class over its blocks where they lie (`replay::run`), the
//! best of `N` runs' thread CPU (default 5), against the run's walk's and setfix's class's; its rows against the
//! walk's. A capture the replay has no form of says why.

use rerail_join_classes::{capture, replay};

mod chains {
    include!(concat!(env!("OUT_DIR"), "/chains.rs"));
}

/// A capture's chain of parts, its emit aside: a line of `chains.txt`.
fn chain_of(c: &capture::Capture) -> String {
    c.chain.iter().filter(|p| p.as_str() != "Emit").cloned().collect::<Vec<_>>().join(",")
}

fn thread_cpu_ns() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: a valid out pointer.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(mut dir) = args.first() else {
        eprintln!("usage: class-lab <capture dir> [--repeat N] [--only <text>]\n       class-lab chains <capture dir>   (adds the captures' chains to chains.txt; then build again)");
        std::process::exit(2);
    };
    let chains_only = dir == "chains";
    if chains_only {
        dir = args.get(1).expect("class-lab chains <capture dir>");
    }
    let flag = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1));
    let repeat: usize = flag("--repeat").and_then(|v| v.parse().ok()).unwrap_or(5).max(1);
    let only = flag("--only");
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir}: {e}")).filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "cls")).collect();
    files.sort();
    let (mut same, mut ran, mut refused) = (0, 0, 0);
    let mut sums = [0u64; 3];
    let mut wanted = std::collections::BTreeSet::new();
    println!("{:>10} {:>10} {:>10} {:>7} {:>9}  {:<5} capture | chain", "walk us", "setfix us", "lab us", "lab/w", "rows", "rows");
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
        if chains_only {
            wanted.insert(chain_of(&c));
            continue;
        }
        let dir = rerail_blocks::atoms::AtomsDir::host(&c.runs);
        let atoms = dir.root();
        let mut best = u64::MAX;
        let mut last = None;
        for _ in 0..repeat {
            let t0 = thread_cpu_ns();
            let r = replay::run(&c, atoms, &chains::run);
            best = best.min(thread_cpu_ns() - t0);
            last = Some(r);
        }
        let chain = c.chain.join(",");
        match last.expect("a run") {
            Err(why) => {
                refused += 1;
                println!("{:>10.1} {:>10.1} {:>10} {:>7} {:>9}  {:<5} {} | {chain}: {why}", c.walk_ns as f64 / 1e3, c.class_ns as f64 / 1e3, "-", "-", "-", "-", c.name);
            }
            Ok(r) => {
                ran += 1;
                let (w, l) = replay::rows_of(&c, &r, atoms).unwrap_or_else(|e| panic!("{}: {e}", c.name));
                let ok = w == l;
                same += usize::from(ok);
                for (s, v) in sums.iter_mut().zip([c.walk_ns, c.class_ns, best]) {
                    *s += v;
                }
                println!("{:>10.1} {:>10.1} {:>10.1} {:>7.2} {:>9}  {:<5} {} | {chain}", c.walk_ns as f64 / 1e3, c.class_ns as f64 / 1e3, best as f64 / 1e3, best as f64 / c.walk_ns.max(1) as f64, l.len(), if ok { "same" } else { "DIFF" }, c.name);
                if args.iter().any(|a| a == "--steps") {
                    for (k, name) in c.chain.iter().enumerate() {
                        let [cands, keys] = r.cands.get(k).copied().unwrap_or_default();
                        let per = if keys > 0 { format!(", {cands} candidates for {keys} keys ({:.1} a key)", cands as f64 / keys as f64) } else { String::new() };
                        println!("      {k:>2} {name:<10} rows in {:>9}{per}", r.counts.get(k).copied().unwrap_or(0));
                    }
                }
                if !ok {
                    println!("      walk {} rows, lab {} rows; first differing: walk {:?} lab {:?}", w.len(), l.len(), w.iter().zip(&l).find(|(a, b)| a != b).map(|x| x.0), w.iter().zip(&l).find(|(a, b)| a != b).map(|x| x.1));
                }
            }
        }
    }
    if chains_only {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/chains.txt");
        let have = std::fs::read_to_string(path).unwrap_or_default();
        let mut text = have.clone();
        let new: Vec<&String> = wanted.iter().filter(|c| !have.lines().any(|l| l.trim() == c.as_str())).collect();
        for c in &new {
            text.push_str(c);
            text.push('\n');
        }
        std::fs::write(path, text).unwrap_or_else(|e| panic!("{path}: {e}"));
        println!("{} chains, {} new in {path}{}", wanted.len(), new.len(), if new.is_empty() { "" } else { ": build the lab again" });
        return;
    }
    println!("\n{ran} run ({same} with the walk's rows), {refused} refused; ran: walk {:.1} ms, setfix's class {:.1} ms, lab {:.1} ms", sums[0] as f64 / 1e6, sums[1] as f64 / 1e6, sums[2] as f64 / 1e6);
}
