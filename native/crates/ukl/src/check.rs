//! The library's checks against clang, for this crate's tests and for the crates whose programs carry its headers
//! (`rerail-delta-device` checks the delta operations' headers in their programs' context): a header preprocessed as
//! clang preprocesses it, and OpenCL C 1.2 that clang's front end accepts (decision 0440 §3.5).

use super::{Backend, Options, Preprocess};
use rerail_c_lean::pp::{P, PpLexer};
use std::process::Command;

/// Every backend a header is checked for.
pub const BACKENDS: [Backend; 8] = [
    Backend::Metal { version: 310 },
    Backend::Cuda { sm: 121 },
    Backend::Cuda { sm: 70 },
    Backend::Hip { wave: 32 },
    Backend::Hip { wave: 64 },
    Backend::Cpu,
    Backend::OpenCl,
    Backend::Vec,
];

/// This crate's directory, where its carried headers lie on disk. Found at runtime so the build stays path-free
/// (decision 0224), including when called from another crate's test binary (such as `rerail-delta-device`).
fn here() -> String {
    for start in [
        std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from),
        std::env::current_exe().ok(),
        std::env::current_dir().ok(),
    ]
    .into_iter()
    .flatten()
    {
        for dir in start.ancestors() {
            let ukl = dir.join("native/crates/ukl");
            if ukl.join("Cargo.toml").is_file() {
                return ukl.to_string_lossy().into_owned();
            }
        }
    }
    std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")
}

/// `forest/src`, where MLDB's tree is.
pub fn forest() -> String {
    format!("{}/../../../forest/src", here())
}

/// The tokens of preprocessed text, its `#` lines (line markers, pragmas) left out.
pub fn tokens(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut lx = PpLexer::new(b, Options::cpp(20, true));
    let mut v = Vec::new();
    loop {
        let t = lx.next_token();
        if t.kind == P::Eof {
            break;
        }
        if t.kind == P::Hash && t.flags & rerail_c_lean::pp::BOL != 0 {
            lx.skip_line();
            continue;
        }
        v.push(String::from_utf8_lossy(&b[t.start as usize..t.end as usize]).into_owned());
    }
    v
}

/// clang's `-E` of the file `main` under the same backend: no predefines but the language's (`-undef`), no system
/// headers, the same search order (the forest, then this crate's carried headers' directories on disk). `None`: no
/// clang here.
pub fn clang(backend: Backend, main: &str) -> Option<String> {
    let f = forest();
    let mut c = Command::new("clang");
    if backend.is_c() {
        c.args(["-x", "c", "-std=gnu99", "-undef", "-nostdinc", "-E", "-P", "-w"]);
    } else {
        c.args(["-x", "c++", "-std=gnu++20", "-undef", "-nostdinc", "-E", "-P", "-w"]);
    }
    let here = here();
    c.arg(format!("-I{f}")).arg(format!("-I{here}/mldb/builtin/{}/ukl", backend.dir())).arg(format!("-I{here}/mldb/block/ukl"));
    c.arg(format!("-I{here}/lib")).arg(format!("-I{here}"));
    let mut metal_stub: Option<std::path::PathBuf> = None;
    if matches!(backend, Backend::Metal { .. }) {
        let dir = std::env::temp_dir().join(format!("rerail-ukl-metal-own-{}", std::process::id()));
        for h in crate::METAL_OWN {
            let p = dir.join(h);
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if !p.exists() {
                let _ = std::fs::write(&p, b"");
            }
        }
        c.arg(format!("-I{}", dir.display()));
        metal_stub = Some(dir);
    }
    for (n, v) in backend.predefines() {
        c.arg(format!("-D{n}={}", v.unwrap_or_default()));
    }
    let o = c.arg(main).output().ok();
    let _ = metal_stub;
    let o = o?;
    assert!(o.status.success(), "clang -E failed: {}", String::from_utf8_lossy(&o.stderr));
    Some(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The file `main`'s tokens, ours and clang's, are the same and more than `min_tokens`; on a difference, the first
/// one with its context.
pub fn same_as_clang(backend: Backend, main: &str, min_tokens: usize) {
    let ours = Preprocess::new(backend).dir(forest()).run(main).unwrap_or_else(|e| panic!("{e}"));
    let Some(theirs) = clang(backend, main) else {
        eprintln!("no clang++ here: ours preprocessed {main} without error, unchecked against clang");
        return;
    };
    let (a, b) = (tokens(&ours), tokens(&theirs));
    if a != b {
        let k = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        let show = |v: &[String]| v[k.saturating_sub(8)..(k + 8).min(v.len())].join(" ");
        panic!("{main}: token {k} differs (ours {}, clang {}):\n  ours:  {}\n  clang: {}", a.len(), b.len(), show(&a), show(&b));
    }
    assert!(a.len() > min_tokens, "too few tokens ({}) for {main}", a.len());
}

/// Whether `src`, preprocessed for OpenCL and written to `file`, is OpenCL C 1.2 that clang's front end accepts:
/// `None` when there is no clang here, else its first 30 lines of errors.
pub fn opencl_accepts(src: &str, file: &std::path::Path) -> Option<Result<(), String>> {
    std::fs::write(file, src).unwrap();
    let o = Command::new("clang").args(["-x", "cl", "-cl-std=CL1.2", "-fsyntax-only", "-Werror=implicit-function-declaration"]).arg(file).output().ok()?;
    if o.status.success() {
        return Some(Ok(()));
    }
    Some(Err(format!("({}):\n{}", file.display(), String::from_utf8_lossy(&o.stderr).lines().take(30).collect::<Vec<_>>().join("\n"))))
}

/// The OpenCL gate's check of a source (decision 0440 §3.5), named `name`: `opencl_accepts` of it written to a file of
/// its own under the temporary directory, which is kept where clang refuses it (to look at). `None` where there is no
/// clang.
pub fn opencl_c_1_2(name: &str, src: &str) -> Option<Result<(), String>> {
    let tmp = std::env::temp_dir().join(format!("rerail-ukl-cl-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).ok()?;
    let file = tmp.join(format!("{}.cl", name.replace(['/', ' '], "_")));
    let checked = opencl_accepts(src, &file)?;
    if checked.is_ok() {
        std::fs::remove_file(&file).ok();
    }
    Some(checked.map_err(|e| format!("{name} {e}")))
}
