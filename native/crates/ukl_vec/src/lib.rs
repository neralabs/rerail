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

use rerail_c_lean::{Dialect, Tape};

pub mod cl;
pub mod code;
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
pub mod sig;
pub mod simplify;
pub mod run;
pub mod ssa;
pub mod ty;
pub mod vector;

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

/// `group_rust` of several programs (each its path and text) at once: each function that is written once for its
/// calls (`rs::Joins`) of one shape in all their kernels, its calls' shapes in every kernel joined, so the kernels'
/// instances of a function the programs share are one (`rs::share`). Rounds until the shapes settle. The 64-bit lane
/// operations their Rust has (`rs::wide_ops`) are added to `wide`. For target `t` (`rs::Target`).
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
    // A function whose instance of the shapes joined across the kernels is refused (an offset of a thread's array
    // made each lane's) is joined in each kernel alone, as `group_rust` writes it.
    let mut alone: Vec<String> = Vec::new();
    let mut seed = rs::Joins::default();
    let trace = std::env::var("RERAIL_UKL_VEC_TRACE").is_ok();
    if trace {
        eprintln!("kernels vectorized: {:.2} s", tv.elapsed().as_secs_f64());
    }
    let t0 = tv;
    'rounds: for round in 0..64 {
        if trace {
            eprintln!("joined round {round}: {:.2} s", t0.elapsed().as_secs_f64());
        }
        // A round's operations are its Rust's: the last round's stand.
        wide.clear();
        let mut next = seed.clone();
        let mut out = Vec::new();
        // Each kernel's Rust of the round's shapes on its own (`par_map`), then taken in order.
        let mut each: Vec<(usize, usize)> = kernels.iter().enumerate().flat_map(|(i, ks)| (0..ks.len()).map(move |j| (i, j))).collect();
        let mut written = par_map(&mut each, |&mut (i, j)| {
            let mut failed = None;
            let r = rs::kernel_group_joined(&progs[i], &kernels[i][j].1, w, t, &seed, &mut failed);
            (r, failed)
        })
        .into_iter();
        for (p, ks) in progs.iter().zip(&kernels) {
            let mut o = Vec::new();
            for (name, vk) in ks {
                let (got, failed) = written.next().expect("each kernel's Rust");
                let (rust, mut joins, ops) = match got {
                    Ok(x) => x,
                    Err(_) => match failed {
                        Some(f) if seed.remove(&f) => {
                            alone.push(f);
                            continue 'rounds;
                        }
                        // Of a function the shapes reach through its callers: the kernel's own joins alone, and none
                        // of its shapes given to the others.
                        _ => match rs::kernel_group_joined(p, vk, w, t, &rs::Joins::default(), &mut None) {
                            Ok((rust, _, ops)) => {
                                wide.extend(ops);
                                o.push((name.clone(), rust));
                                continue;
                            }
                            Err(e) => return Err(Error(format!("{name}: {}", e.0))),
                        },
                    },
                };
                for f in &alone {
                    joins.remove(f);
                }
                next.join(&joins);
                wide.extend(ops);
                o.push((name.clone(), rust));
            }
            out.push(o);
        }
        if next == seed {
            return Ok(out);
        }
        seed = next;
    }
    Err(Error("the kernels' joined shapes did not settle in 64 rounds".into()))
}

/// `f` of each item, on the machine's threads (each takes the next item in turn), the results in the items' order.
fn par_map<T: Send, U: Send>(items: &mut [T], f: impl Fn(&mut T) -> U + Sync) -> Vec<U> {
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

/// A delta program's digest, by which the CPU device finds its kernels' Rust (`rerail_ukl_rust::digest` of its text
/// and no defines: FNV-1a; rerail-delta-device's test holds the two to one).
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
mod aux_index_tests;
#[cfg(test)]
mod tape_reads_tests;
#[cfg(all(test, target_arch = "x86_64"))]
mod wide_tests;
