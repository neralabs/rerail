//! Build script for `rerail-ukl-lanes`: compiles the ACLE SME2 matrix tile kernels (`src/matrix/sme2.c`)
//! on AArch64 when the host C compiler supports `-march=armv8.6-a+sme2`.
//!
//! Uses `-march=armv8.6-a+sme2` (NOT `armv9.2-a`) so the compiler never emits non-streaming SVE
//! instructions outside `__arm_streaming` (which would fault on Apple Silicon).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/matrix/sme2.c");
    println!("cargo:rustc-check-cfg=cfg(ukl_sme2)");

    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return;
    }

    let mut build = cc::Build::new();
    if !build.is_flag_supported("-march=armv8.6-a+sme2").unwrap_or(false) {
        return;
    }
    build
        .file("src/matrix/sme2.c")
        .flag("-march=armv8.6-a+sme2")
        .flag("-Wall")
        .opt_level(2)
        .debug(false);
    build.compile("rerail_ukl_sme2");
    println!("cargo:rustc-cfg=ukl_sme2");

    // On macOS, clang's SME ABI support routines (`__arm_tpidr2_save`) live in `libclang_rt.osx.a`,
    // which rustc's linker invocation does not add automatically.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        if let Ok(out) = build
            .get_compiler()
            .to_command()
            .arg("--print-file-name=libclang_rt.osx.a")
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                let rt = std::path::PathBuf::from(s.trim());
                if rt.is_file() {
                    if let Some(dir) = rt.parent() {
                        println!("cargo:rustc-link-search=native={}", dir.display());
                        println!("cargo:rustc-link-lib=static=clang_rt.osx");
                    }
                }
            }
        }
    }
}
