//! `ukl-delta-rust SOURCES OUT [TARGET]`: rerail-ukl-rust's `delta` (`rerail_ukl_vec::delta_files`) written to `OUT`
//! from the delta programs' texts in `SOURCES` (`NN_module.uglykl`, as rerail-delta-device's test writes them with
//! `UKL_RS_SOURCES=SOURCES`, a directory a target), a file no program has removed. `TARGET` is `neon` (the default),
//! `avx2` or `avx512` (`delta`, `delta_avx2`, `delta_avx512`: decision 0747). Below rerail-ukl-rust: writing its files
//! builds nothing that runs them.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (src, out, target) = match args.as_slice() {
        [_, src, out] => (src, out, "neon"),
        [_, src, out, t] => (src, out, t.as_str()),
        _ => {
            eprintln!("usage: ukl-delta-rust SOURCES OUT [neon|sve2|avx2|avx512|wasm]");
            std::process::exit(2);
        }
    };
    use rerail_ukl_vec::rs::Target;
    let target = match target {
        "neon" => Target::Neon,
        "sve2" => Target::Sve2,
        "avx2" => Target::Avx2,
        "avx512" => Target::Avx512,
        "wasm" => Target::Wasm,
        t => {
            eprintln!("a target of neon, sve2, avx2, avx512 or wasm, not {t}");
            std::process::exit(2);
        }
    };
    let mut names: Vec<String> = std::fs::read_dir(src).expect("the sources").map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".uglykl")).collect();
    names.sort();
    let programs: Vec<(String, String)> = names
        .iter()
        .map(|n| {
            let module = n.trim_end_matches(".uglykl").split_once('_').map_or(n.as_str(), |(_, m)| m).to_string();
            (module, std::fs::read_to_string(std::path::Path::new(src).join(n)).expect("a source"))
        })
        .collect();
    let (files, wide) = rerail_ukl_vec::delta_files(&programs, target).unwrap_or_else(|e| {
        eprintln!("{}", e.0);
        std::process::exit(1);
    });
    // The compiler's warnings: each operation of each lane's 64 bits (two registers' halves and a carry a lane).
    for w in &wide {
        eprintln!("warning: a 64-bit lane operation: {w}");
    }
    let out = std::path::Path::new(out);
    std::fs::create_dir_all(out).expect("the output directory");
    for e in std::fs::read_dir(out).expect("the output directory") {
        let p = e.unwrap().path();
        if !files.iter().any(|(f, _)| p.file_name().is_some_and(|n| n == f.as_str())) {
            std::fs::remove_file(&p).expect("a stale file");
        }
    }
    let mut bytes = 0;
    for (f, text) in &files {
        bytes += text.len();
        if std::fs::read_to_string(out.join(f)).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(out.join(f), text).expect("a file");
        }
    }
    println!("{} files, {bytes} bytes, {} 64-bit lane operations", files.len(), wide.len());
}
