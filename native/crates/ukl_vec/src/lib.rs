//! UKL on the CPU as vector code between sync points (decision 0567).
//!
//! A kernel's way here is passes from tape to tape, each one reading its input in place and writing its output once:
//!
//! 1. **The source** (`source`): the kernel preprocessed for the `Vec` backend (`rerail_ukl::Backend::Vec`): plain C
//!    whose every operation of the machine is one intrinsic, `__ukl_*` (`ukl_vec_shim.h`, `ukl/backend.h`'s `UKL_VEC`
//!    section: `__ukl_local_id(d)`, `__ukl_barrier()`, `__ukl_sg_shuffle(v, l)`, `__ukl_atomic_add(p, v)`, ...),
//!    which the lowering knows by name. Pointers have no address space, types are C's fixed-width ones, a
//!    threadgroup's storage and a kernel's entry are attributes (`ukl_local`, `ukl_kernel`).
//! 2. **The C tape** (`c_tape`): tree-sitter-c's, by `rerail-c-lean`.

#[cfg(target_family = "wasm")]
extern crate cranelift_jit_wasm as cranelift_jit;

use rerail_c_lean::{Dialect, Tape};

pub mod cl;
pub mod cl_tile;
pub mod code;
pub mod copies;
pub mod jit;
pub mod ctape;
pub mod exec;
pub mod fiber;
pub mod k;
pub mod lib_rs;
pub mod lower;
pub mod ops;
pub mod pressure;
pub mod rs;
pub mod rsa;
pub mod sig;
pub mod simplify;
pub mod sme2_c;
pub mod run;
pub mod ssa;
pub mod ty;
pub mod vector;
pub mod wasm;
mod wasm_wat;
pub mod weave;
pub mod wgsl;

/// A failure on the way: the preprocessor's errors, or the parser's refusal, with where.
#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A kernel preprocessed for this path: the expanded text, its tokens and their origins (`rerail_c_pp::tokens`), and
/// the paths of the files the origins name.
pub struct Source {
    pub expanded: rerail_ukl::Expanded,
    pub paths: Vec<String>,
    /// Each file's lines' starts (empty if its text is not at hand).
    pub lines: Vec<Vec<u32>>,
}

impl Source {
    /// The expanded text.
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.expanded.text).unwrap_or("")
    }

    /// Where byte `at` of the expanded text came from: `path:line:column`, or the expansion it is in.
    pub fn place(&self, at: u32) -> String {
        match self.expanded.origin(at) {
            Some((o, off)) if o.exp == 0 => self.at(o.file, off),
            // An expansion's text has no place of its own: the file's text just before it (its macro's use).
            Some((o, _)) => {
                let k = self.expanded.origins.partition_point(|x| x.at <= at);
                match self.expanded.origins[..k].iter().rev().find(|x| x.exp == 0 && x.at < o.at) {
                    Some(b) => format!("{} (in an expansion)", self.at(b.file, b.off + (o.at - b.at).saturating_sub(1))),
                    None => "an expansion".to_string(),
                }
            }
            None => format!("byte {at}"),
        }
    }

    /// Byte `off` of file `file`, as `path:line:column`.
    fn at(&self, file: u32, off: u32) -> String {
        let path = self.paths.get(file as usize).map_or("?", String::as_str);
        match self.lines.get(file as usize).filter(|l| !l.is_empty()) {
            Some(l) => {
                let line = l.partition_point(|&s| s <= off);
                format!("{path}:{line}:{}", off - l[line - 1] + 1)
            }
            None => format!("{path}+{off}"),
        }
    }
}

/// The preprocessing of this path (`rerail_ukl::Preprocess::vector`): the `Vec` backend's, its SIMD groups the
/// program's (`UKL_SIMD_WIDTH`, which a program may define before its includes: a delta program for the CPU's groups of
/// 8, rerail-delta-device's `program_text`), else the shim's 32 lanes.
/// The vector path's device clock (`Builtin::ClockNs`): nanoseconds of the host's monotonic clock since the process's
/// first read of it.
pub fn clock_ns() -> u64 {
    static BASE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    BASE.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64
}

/// Whether this CPU host has a hardware matrix unit (`Apple SME2` on M4/M5 or `Apple AMX` on M1–M3)
/// enabled for `ukl/matrix.h` (`UKL_CPU_MATRIX_UNIT`).
pub fn has_cpu_matrix_unit() -> bool {
    !std::env::var("RERAIL_CPU_MATRIX_UNIT").is_ok_and(|v| v == "0")
        && rerail_ukl_lanes::matrix::backend() != rerail_ukl_lanes::matrix::Backend::Scalar
}

pub fn preprocess() -> rerail_ukl::Preprocess {
    rerail_ukl::Preprocess::vector()
}

/// `preprocess` for SIMD groups of `w` lanes (`UKL_SIMD_WIDTH`): a kernel the CPU runs a group of one SIMD group of
/// its natural width (`rs::kernel_group`). A program that defines the width defines this one.
pub fn preprocess_at(w: u32) -> rerail_ukl::Preprocess {
    let width = format!("{w}u");
    preprocess().define("UKL_SIMD_WIDTH", Some(width.as_str()))
}

/// The kernel `text` at `path` preprocessed for this path (`preprocess`), with `dirs` searched for its own includes.
pub fn source(path: &str, text: &str, dirs: &[&str]) -> Result<Source, Error> {
    let mut p = preprocess().file(path, text);
    for d in dirs {
        p = p.dir(*d);
    }
    source_of(&p, path)
}

/// `main` preprocessed by `p` (a `preprocess` with its files and defines).
pub fn source_of(p: &rerail_ukl::Preprocess, main: &str) -> Result<Source, Error> {
    let (expanded, paths) = p.expanded(main).map_err(|e| Error(e.0.join("\n")))?;
    let lines = paths
        .iter()
        .map(|path| p.text_of(path).map_or_else(Vec::new, |t| std::iter::once(0).chain(t.iter().enumerate().filter(|&(_, &c)| c == b'\n').map(|(i, _)| i as u32 + 1)).collect()))
        .collect();
    Ok(Source { expanded, paths, lines })
}

/// The vectorizer's build: a hash of the code that makes a kernel's code tape (`build.rs`). A store that keeps code
/// tapes keys them by it.
pub const BUILD: &str = env!("UKL_VEC_BUILD");

/// The program of `main` preprocessed by `p`, and its preprocessed text (what a store of its kernels keys them by).
pub fn program_and_text(p: &rerail_ukl::Preprocess, main: &str) -> Result<(lower::Program, String), Error> {
    let s = source_of(p, main)?;
    let tape = c_tape(&s)?;
    Ok((lower::lower(&s, &tape)?, s.text().to_string()))
}

/// The program of `main` preprocessed by `p`: its source, C tape and kernel tape.
pub fn program(p: &rerail_ukl::Preprocess, main: &str) -> Result<lower::Program, Error> {
    let s = source_of(p, main)?;
    let tape = c_tape(&s)?;
    lower::lower(&s, &tape)
}

/// Each kernel of the program `text` (at `path`, preprocessed as the CPU device's vector path does: `rerail-gpu`'s
/// `vec::library`) as Rust of groups of one SIMD group of `w` lanes (`rs::kernel_group`): its name and its module's
/// text, in the program's order. A kernel it cannot write is the error, named.
pub fn group_rust(path: &str, text: &str, w: u32) -> Result<Vec<(String, String)>, Error> {
    let p = program(&preprocess_at(w).file(path, text), path)?;
    let mut out = Vec::new();
    for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
        let vk = vector::vectorize(&p, k as u32).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?;
        out.push((f.name.clone(), rs::kernel_group(&p, &vk, w).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?));
    }
    Ok(out)
}

/// `group_rust` of several programs (each its path and text) at once, for target `t` (`rs::Target`): each kernel's
/// Rust of its SSA (`rsa`), with one library for all (`rsa::library`), so a library function the programs share is
/// one text, written once (`rs::share`). `wide` is cleared: the SSA's printer makes no 64-bit lane operation to warn of.
pub fn group_rust_joined(programs: &[(String, String)], w: u32, t: rs::Target, wide: &mut std::collections::BTreeSet<String>) -> Result<Vec<Vec<(String, String)>>, Error> {
    let tv = std::time::Instant::now();
    let progs: Vec<_> = programs.iter().map(|(path, text)| program(&preprocess_at(w).file(path.as_str(), text.as_str()), path)).collect::<Result<_, _>>()?;
    if std::env::var("RERAIL_UKL_VEC_TRACE").is_ok() {
        eprintln!("programs parsed: {:.2} s", tv.elapsed().as_secs_f64());
    }
    // Each kernel vectorized on its own (one of them a thread's at a time: `par_map`).
    let mut jobs: Vec<(usize, usize)> = progs.iter().enumerate().flat_map(|(i, p)| p.funcs.iter().enumerate().filter(|(_, f)| f.kernel).map(move |(k, _)| (i, k))).collect();
    let made = par_map(&mut jobs, |&mut (i, k)| {
        let (p, f) = (&progs[i], &progs[i].funcs[k]);
        // A kernel whose barriers need its callees' bodies of each context (one value where a body of all its
        // calls would make it each lane's, a sync point under control that varies): `vectorize`'s.
        let vk = match vector::vectorize_joining(p, k as u32, vector::GROUP_JOIN_NODES) {
            Ok(vk) => vk,
            Err(_) => vector::vectorize(p, k as u32).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?,
        };
        Ok::<_, Error>((i, f.name.clone(), vk))
    });
    let mut kernels: Vec<Vec<(String, vector::Kernel)>> = progs.iter().map(|_| Vec::new()).collect();
    for m in made {
        let (i, name, vk) = m?;
        kernels[i].push((name, vk));
    }
    // One library for every kernel (`rsa::library`): its functions built alike in each, so written once (`rs::share`).
    let all: Vec<(&lower::Program, &vector::Kernel)> = kernels.iter().zip(&progs).flat_map(|(ks, p)| ks.iter().map(move |(_, vk)| (p, vk))).collect();
    let lib = rsa::library(&all, rsa::SHARED_INLINED_VALUES, true)?;
    if std::env::var("RERAIL_UKL_VEC_TRACE").is_ok() {
        eprintln!("the kernels' library: {:.2} s", tv.elapsed().as_secs_f64());
    }
    // Each kernel's Rust on its own (`par_map`), then taken in order. Every launch's group is one SIMD group (the
    // delta programs' on the CPU: `delta_group`), so a chunk is every lane.
    wide.clear();
    let mut each: Vec<(usize, usize)> = kernels.iter().enumerate().flat_map(|(i, ks)| (0..ks.len()).map(move |j| (i, j))).collect();
    // Each kernel's SSA, then its frames woven (`weave`) where no kernel refutes a place of a function they share: to
    // a fixed point, as a place refuted in one may refute others in another.
    let mut ssas = par_map(&mut each, |&mut (i, j)| rsa::kernel_ssa(&progs[i], &kernels[i][j].1, w, t, &lib, true));
    let mut pre = weave::Refuted::new();
    loop {
        let got = par_map(&mut ssas, |s| s.as_ref().map(|s| weave::refuted(s, &pre)).unwrap_or_default());
        let n = pre.len();
        pre.extend(got.into_iter().flatten());
        if pre.len() == n {
            break;
        }
    }
    let mut jobs: Vec<(usize, usize, Result<ssa::Ssa, Error>)> = each.iter().zip(ssas).map(|(&(i, j), s)| (i, j, s)).collect();
    let mut written = par_map(&mut jobs, |(i, j, s)| {
        let s = s.as_mut().map_err(|e| Error(e.0.clone()))?;
        weave::weave(s, &pre);
        rsa::kernel_text(&progs[*i], &kernels[*i][*j].1, w, t, s, true)
    })
    .into_iter();
    let mut out = Vec::new();
    for ks in &kernels {
        let mut o = Vec::new();
        for (name, _) in ks {
            let rust = written.next().expect("each kernel's Rust").map_err(|e| Error(format!("{name}: {}", e.0)))?;
            o.push((name.clone(), rust));
        }
        out.push(o);
    }
    Ok(out)
}

/// `f` of each item, on the machine's threads (each takes the next item in turn), the results in the items' order.
pub(crate) fn par_map<T: Send, U: Send>(items: &mut [T], f: impl Fn(&mut T) -> U + Sync) -> Vec<U> {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<(Option<&mut T>, Option<U>)>> = items.iter_mut().map(|t| std::sync::Mutex::new((Some(t), None))).collect();
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(slot) = slots.get(i) else { break };
                    let mut g = slot.lock().unwrap();
                    let t = g.0.take().expect("an item taken once");
                    g.1 = Some(f(t));
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().1.expect("each item's result")).collect()
}

/// The bytes of each module of the delta kernels' shared instances (`rs::share_parts`): a codegen unit each.
const SHARED_PART_BYTES: usize = 120_000;

/// A program's digest with no defines, by which the CPU device finds its kernels' Rust (`rerail_ukl_rust::digest` of its
/// text and no defines: FNV-1a; rerail-delta-device's test holds the two to one). The tests here take it, not
/// rerail-ukl-rust's: writing the kernels' Rust builds none of it.
pub fn delta_digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Files, each its name and text.
pub type Files = Vec<(String, String)>;

/// A delta program's group on the CPU, from its text (`#define DELTA_TG {n}u`, rerail-delta-device's `program_text`):
/// one SIMD group, so its SIMD groups' width too. `None` for a text of the GPU's groups (no define).
pub fn delta_group(text: &str) -> Option<u32> {
    text.lines().next()?.strip_prefix("#define DELTA_TG ")?.trim().strip_suffix('u')?.parse().ok()
}

/// The files of rerail-ukl-rust's `delta` (the CPU device's Rust of the delta operations' programs, each its module's
/// name and text as rerail-delta-device's `program_text` makes it for the CPU's groups, `delta_group`, one width for
/// all): each kernel's module, what they share (`rs::share`), and `mod.rs`, the programs by digest (`delta_digest`).
/// With them, the compiler's warnings: each 64-bit operation of each lane the kernels' Rust makes (`rs::wide_ops`),
/// `site: function: operation`, once. For target `t`: NEON (`rerail_ukl_rust::delta`), AVX2 or AVX-512 (`delta_avx2`,
/// `delta_avx512`, decision 0747), each file's text as the target compiles it (`rs::for_target`).
pub fn delta_files(programs: &[(String, String)], t: rs::Target) -> Result<(Files, Vec<String>), Error> {
    let widths: std::collections::BTreeSet<Option<u32>> = programs.iter().map(|(_, text)| delta_group(text)).collect();
    let w = match widths.into_iter().collect::<Vec<_>>()[..] {
        [Some(w)] if matches!(w, 4 | 8 | 16 | 32) => w,
        ref ws => return Err(Error(format!("the delta programs' groups on the CPU: {ws:?}, not one width of 4, 8, 16 or 32 lanes"))),
    };
    let mut files: Vec<(String, String)> = Vec::new();
    let (mut mods, mut index, mut arms) = (String::new(), String::new(), String::new());
    // Every program's kernels at once, so a function the programs share is one instance of its calls' shapes joined.
    let texts: Vec<(String, String)> = programs.iter().map(|(module, text)| (format!("/<kernels>/delta_{module}.uglykl"), text.clone())).collect();
    let mut wide = std::collections::BTreeSet::new();
    let all = group_rust_joined(&texts, w, t, &mut wide)?;
    for ((module, text), kernels) in programs.iter().zip(all) {
        let d = delta_digest(text);
        index.push_str(&format!("    {d:#018x}, // {module}\n"));
        arms.push_str(&format!("        {d:#018x} => vec![\n"));
        for (name, rust) in kernels {
            let m = format!("{module}_{name}");
            mods.push_str(&format!("mod {m};\n"));
            arms.push_str(&format!("            (\"{name}\", {m}::{name}_w{w} as Kernel),\n"));
            // Written by rerail-delta-device's test, not this crate's: its own command in the file's header.
            let rust = rust.replacen("`UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes", "`UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes", 1);
            files.push((m, rust));
        }
        arms.push_str("        ],\n");
    }
    // What the kernels share, compiled once (`share`): their prelude and their functions' instances.
    let doc = "//! What the delta operations' kernels (`mod.rs`) share, each once: their prelude, and their functions' instances,\n\
               //! each named by its text (rerail-ukl-vec's `rs::share`). Written by rerail-delta-device's tests: do not edit;\n\
               //! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.\n";
    let (shared, kernels) = rs::share_parts(&files, "shared", doc, SHARED_PART_BYTES).map_err(|e| Error(e.0))?;
    let mut files: Vec<(String, String)> = kernels.into_iter().map(|(m, rust)| (format!("{m}.rs"), rust)).collect();
    let mods = format!("{}{mods}", shared.iter().map(|(m, _)| format!("mod {m};\n")).collect::<String>());
    files.extend(shared.into_iter().map(|(m, rust)| (format!("{m}.rs"), rust)));
    let n = index.lines().count();
    let index = format!(
        "//! The delta operations' programs (decision 0736) as the CPU device runs them: each kernel rerail-ukl-vec's Rust of\n\
         //! one SIMD group a group (`group_rust`), of its module's source as rerail-delta-device's `program_text` makes it\n\
         //! for groups of {w}. Written by rerail-delta-device's tests: do not edit;\n\
         //! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes them again.\n\
         \n\
         use crate::Kernel;\n\
         \n\
         {mods}\n\
         /// Each program's digest (`crate::digest` of its text, no defines).\n\
         pub const PROGRAMS: [u64; {n}] = [\n{index}];\n\
         \n\
         /// The kernels of the program of digest `d`, each its name and Rust; none for another.\n\
         pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {{\n    match d {{\n{arms}        _ => Vec::new(),\n    }}\n}}\n"
    );
    files.push(("mod.rs".into(), index));
    let files = files.into_iter().map(|(f, text)| (f, rs::for_target(&text, t))).collect();
    Ok((files, wide.into_iter().collect()))
}

/// The files of `rerail-ukl-rust`'s `forest` / `forest_avx2` / `forest_avx512` (the CPU device's AOT Rust for
/// `randomforest_kernels_ukl.h` specialized for SIMD width `w`): each selected kernel's module, what they share
/// (`rs::share_parts`), and `mod.rs` keyed by `delta_digest(text)`.
pub fn forest_files(path: &str, text: &str, w: u32, t: rs::Target, names: &[&str]) -> Result<Files, Error> {
    let prog = program(&preprocess().file(path, text), path)?;
    let mut jobs: Vec<usize> = Vec::with_capacity(names.len());
    for &name in names {
        let k = prog.kernel(name).ok_or_else(|| Error(format!("forest_files: no kernel {name}")))?;
        jobs.push(k as usize);
    }
    let made = par_map(&mut jobs, |&mut k| {
        let f = &prog.funcs[k];
        let vk = vector::vectorize(&prog, k as u32).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?;
        Ok::<_, Error>((f.name.clone(), vk))
    });
    let mut kernels: Vec<(String, vector::Kernel)> = Vec::with_capacity(made.len());
    for m in made {
        kernels.push(m?);
    }
    let all: Vec<(&lower::Program, &vector::Kernel)> = kernels.iter().map(|(_, vk)| (&prog, vk)).collect();
    let lib = rsa::library(&all, rsa::INLINED_VALUES, false)?;
    let mut idxs: Vec<usize> = (0..kernels.len()).collect();
    let mut ssas = par_map(&mut idxs, |&mut j| rsa::kernel_ssa(&prog, &kernels[j].1, w, t, &lib, false));
    let mut pre = weave::Refuted::new();
    loop {
        let got = par_map(&mut ssas, |s| s.as_ref().map(|s| weave::refuted(s, &pre)).unwrap_or_default());
        let n = pre.len();
        pre.extend(got.into_iter().flatten());
        if pre.len() == n {
            break;
        }
    }
    let mut jobs: Vec<(usize, Result<ssa::Ssa, Error>)> = idxs.into_iter().zip(ssas).collect();
    let written = par_map(&mut jobs, |(j, s)| {
        let s = s.as_mut().map_err(|e| Error(e.0.clone()))?;
        weave::weave(s, &pre);
        rsa::kernel_text(&prog, &kernels[*j].1, w, t, s, false)
    });
    let mut files: Vec<(String, String)> = Vec::with_capacity(kernels.len());
    let (mut mods, mut arms) = (String::new(), String::new());
    for ((name, _), rust) in kernels.iter().zip(written) {
        let rust = rust.map_err(|e| Error(format!("{name}: {}", e.0)))?;
        let rust = rust.replacen(
            "`UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes",
            "`UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes",
            1,
        );
        mods.push_str(&format!("mod {name};\n"));
        arms.push_str(&format!("            (\"{name}\", {name}::{name}_w{w} as Kernel),\n"));
        files.push((name.clone(), rust));
    }
    let doc = "//! What the random-forest kernels (`mod.rs`) share, each once: their prelude and shared instances\n\
               //! (`rs::share_parts`). Written by `rerail-forest`'s tests: do not edit;\n\
               //! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes it again.\n";
    let (shared, kernels_out) = rs::share_parts(&files, "shared", doc, SHARED_PART_BYTES).map_err(|e| Error(e.0))?;
    let mut out_files: Vec<(String, String)> = kernels_out.into_iter().map(|(m, rust)| (format!("{m}.rs"), rust)).collect();
    let mods = format!("{}{mods}", shared.iter().map(|(m, _)| format!("mod {m};\n")).collect::<String>());
    out_files.extend(shared.into_iter().map(|(m, rust)| (format!("{m}.rs"), rust)));
    let d = delta_digest(text);
    let index = format!(
        "//! Random-forest UKL kernels as AOT SIMD Rust ({w} lanes, {t:?}), written by `rerail-forest`'s tests: do not edit;\n\
         //! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes them again.\n\
         \n\
         use crate::Kernel;\n\
         \n\
         {mods}\n\
         /// The digest (`crate::digest` of `ukl_cpu_text({w})`, no defines) these kernels were written from.\n\
         pub const DIGEST: u64 = {d:#018x};\n\
         \n\
         /// The forest kernels of digest `d`, each its name and Rust; none for another.\n\
         pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {{\n    if d == DIGEST {{\n        vec![\n{arms}        ]\n    }} else {{\n        Vec::new()\n    }}\n}}\n"
    );
    out_files.push(("mod.rs".into(), index));
    let out_files = out_files.into_iter().map(|(f, text)| (f, rs::for_target(&text, t))).collect();
    Ok(out_files)
}

/// The C tape of `source` (tree-sitter-c's, from its tokens), or where the parser refused it.
pub fn c_tape(source: &Source) -> Result<Tape, Error> {
    let x = &source.expanded;
    rerail_c_lean::tape_of_tokens(&x.text, &x.toks, Dialect::C).map_err(|r| {
        let text = source.text();
        let at = (rerail_c_lean::refused(r).start as usize).min(text.len());
        let (from, to) = (text.floor_char_boundary(at.saturating_sub(120)), text.ceil_char_boundary((at + 60).min(text.len())));
        Error(format!("the C parser refused the kernel ({r:?}) at {}: {:?} | {:?}", source.place(at as u32), &text[from..at], &text[at..to]))
    })
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod simplify_tests;
#[cfg(test)]
mod wgsl_tests;
#[cfg(test)]
mod aux_index_tests;
#[cfg(test)]
mod tape_reads_tests;
#[cfg(test)]
mod wasm_tests;
#[cfg(all(test, target_arch = "x86_64"))]
mod wide_tests;
#[cfg(all(test, any(target_arch = "aarch64", target_arch = "x86_64")))]
mod accel_jit_tests;
