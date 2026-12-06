//! Build script for `rerail-ukl-rust`: compiles checked-in 512-bit Streaming SVE2 (`w = 16`)
//! random-forest kernels (`src/forest_sme2/forest_sme2.c`) on AArch64 when the host C compiler
//! supports `-march=armv8.6-a+sme2`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/forest_sme2/forest_sme2.c");
    println!("cargo:rustc-check-cfg=cfg(ukl_sme2_aot)");

    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return;
    }
    let src = std::path::Path::new("src/forest_sme2/forest_sme2.c");
    if !src.is_file() {
        return;
    }

    let mut build = cc::Build::new();
    if !build.is_flag_supported("-march=armv8.6-a+sme2").unwrap_or(false) {
        return;
    }
    build
        .file(src)
        .flag("-march=armv8.6-a+sme2")
        .flag("-fno-strict-aliasing")
        .flag("-fno-math-errno")
        .flag("-Wno-unused-variable")
        .flag("-Wno-unused-but-set-variable")
        .flag("-Wno-unused-function")
        .flag("-Wno-unused-label")
        .opt_level(3)
        .debug(false);
    build.compile("rerail_ukl_forest_sme2");
    println!("cargo:rustc-cfg=ukl_sme2_aot");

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
