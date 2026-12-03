//! `join-gen`: the classes of chains of parts in their forms, written where they go.
//!
//! `join-gen --keep classes.rs [--from-kinds] [--also CHAIN]... [--unfit LOG [--unfit-min N] [--unfit-min-ms MS]]...
//! -o classes.rs --crates DIR`: each chain the file `--keep` builds (`BUILT`; with `--from-kinds`, a file of before's
//! chains of kinds, each in the forms its parts were read in), each `--also` chain (`Scan<OneRun>,Probe<Search<KeyLed>>`),
//! and each chain a run's report counts runs of with no class (`--unfit`); the device's kernels kept in their places
//! (`KERNELS`). Writes the dispatch `-o`, the kernels beside it, and the class crates under `--crates`.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let flag = |f: &str| args.windows(2).find(|w| w[0] == f).map(|w| w[1].clone());
    let all = |f: &str| args.windows(2).filter(|w| w[0] == f).map(|w| w[1].clone()).collect::<Vec<_>>();
    let mut chains: Vec<Vec<String>> = Vec::new();
    let mut kernels: Vec<Vec<String>> = Vec::new();
    let mut why = String::from("The chains of the file it was made again from (`--keep`), kept in their places.");
    if let Some(keep) = flag("--keep") {
        let text = std::fs::read_to_string(&keep).unwrap_or_else(|e| panic!("{keep}: {e}"));
        kernels = rerail_join_gen::kernel_chains(&text);
        if args.iter().any(|a| a == "--from-kinds") {
            let mut dropped = 0;
            for c in rerail_join_gen::built(&text) {
                match rerail_join_gen::in_forms(&c) {
                    Some(f) if !chains.contains(&f) => chains.push(f),
                    Some(_) => {}
                    None => dropped += 1,
                }
            }
            println!("{} chains in forms; {dropped} of kinds with no CPU part left to walk", chains.len());
        } else {
            chains = rerail_join_gen::built(&text);
        }
    }
    for a in all("--also") {
        let c: Vec<String> = a.split(',').map(str::to_owned).collect();
        if !chains.contains(&c) {
            chains.push(c);
        }
    }
    let logs = all("--unfit");
    if !logs.is_empty() {
        why.push_str("\nAnd the chains a run of the engine found no class of (`--unfit`: a `RERAIL_PROF` run's report, its sites'\n`class unfit` counts), those run `--unfit-min` times or more whose walks took `--unfit-min-ms` ms of CPU or more.");
        let min = flag("--unfit-min").and_then(|k| k.parse().ok()).unwrap_or(1usize);
        let min_ms = flag("--unfit-min-ms").and_then(|k| k.parse().ok()).unwrap_or(0.0f64);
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
    // Its arguments as the file records them: each path by its file's name alone (a path may be a machine's), `-o` and
    // `--crates` left out.
    let mut shown = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--crates" => i += 1,
            "--keep" | "--unfit" => {
                shown.push(args[i].clone());
                if let Some(p) = args.get(i + 1) {
                    shown.push(std::path::Path::new(p).file_name().map_or(p.clone(), |f| f.to_string_lossy().into_owned()));
                }
                i += 1;
            }
            a => shown.push(a.to_owned()),
        }
        i += 1;
    }
    let made = rerail_join_gen::classes(&chains, &kernels, &why, &shown.join(" ")).unwrap_or_else(|e| panic!("{e}"));
    println!("{} classes, {} kernels' chains", chains.len(), rerail_join_gen::kernel_chains(&made.file).len());
    let out = flag("-o").unwrap_or_else(|| panic!("-o FILE: where the dispatch goes (`join_classes/src/classes.rs`)"));
    let crates = flag("--crates").unwrap_or_else(|| panic!("--crates DIR: where the class crates go (`native/crates/jc`)"));
    let trash = std::env::temp_dir().join("join-gen-removed");
    rerail_join_gen::write(&made, std::path::Path::new(&out), std::path::Path::new(&crates), &trash).unwrap_or_else(|e| panic!("{e}"));
}
