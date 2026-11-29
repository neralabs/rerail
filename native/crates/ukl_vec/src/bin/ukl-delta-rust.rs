//! `ukl-delta-rust SOURCES OUT`: rerail-ukl-rust's `delta` (`rerail_ukl_vec::delta_files`) written to `OUT` from the
//! delta programs' texts in `SOURCES` (`NN_module.uglykl`, as rerail-delta-device's test writes them with
//! `UKL_RS_SOURCES=SOURCES`), a file no program has removed. Below rerail-ukl-rust: writing its files builds nothing
//! that runs them.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, src, out] = args.as_slice() else {
        eprintln!("usage: ukl-delta-rust SOURCES OUT");
        std::process::exit(2);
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
    let (files, wide) = rerail_ukl_vec::delta_files(&programs).unwrap_or_else(|e| {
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
