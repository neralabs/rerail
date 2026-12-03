//! `ukl-sources DIR`: the CPU device's programs' texts (`rerail_delta_exec::ukl::cpu_programs`), each target's to
//! `DIR/{its module}/NN_{module}.uglykl`, for `ukl-delta-rust` (rerail-ukl-vec) to write their Rust from. Links this
//! crate alone: nothing that runs the programs (rerail-ukl-rust) is built. The texts include their headers, so only an
//! edit of a module, an operation's signature or the prelude changes them.

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: ukl-sources DIR");
        std::process::exit(2);
    };
    for (_, module, group) in rerail_delta_exec::ukl::CPU_TARGETS {
        let d = std::path::Path::new(&dir).join(module);
        std::fs::create_dir_all(&d).expect("the target's directory");
        for e in std::fs::read_dir(&d).expect("the target's directory") {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "uglykl") {
                std::fs::remove_file(&p).expect("an old text");
            }
        }
        for (i, (m, text)) in rerail_delta_exec::ukl::cpu_programs(group).iter().enumerate() {
            std::fs::write(d.join(format!("{i:02}_{m}.uglykl")), text).expect("a text");
        }
    }
}
