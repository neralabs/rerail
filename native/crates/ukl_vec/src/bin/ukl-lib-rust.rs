//! `ukl-lib-rust`: the libraries' generic Rust (`rerail_ukl_vec::lib_rs::libraries`) written where they are checked
//! in, rerail-ukl-lanes' `lib_ukl.rs` and rerail-reads' `lanes.rs`, as `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec
//! the_librarys_generic_rust` does. Below rerail-ukl-rust: writing them builds nothing that runs them.

fn main() {
    let root = format!("{}/..", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let libs = rerail_ukl_vec::lib_rs::libraries();
    for (lib, at) in [(&libs.ukl, "ukl_lanes/src/lib_ukl.rs"), (&libs.reads, "reads/src/lanes.rs")] {
        let path = format!("{root}/{at}");
        std::fs::write(&path, &lib.text).unwrap_or_else(|e| panic!("{path}: {e}"));
        eprintln!("{at}: {} written, {} refused", lib.written.len(), lib.refused.len());
    }
}
