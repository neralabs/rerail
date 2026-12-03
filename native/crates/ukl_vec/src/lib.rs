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
/// program's (`UKL_SIMD_WIDTH`, which a program may define before its includes), else the shim's 32 lanes.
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
    let progs: Vec<_> = programs.iter().map(|(path, text)| program(&preprocess_at(w).file(path.as_str(), text.as_str()), path)).collect::<Result<_, _>>()?;
    let mut kernels = Vec::new();
    for p in &progs {
        let mut ks = Vec::new();
        for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
            // A kernel whose barriers need its callees' bodies of each context (one value where a body of all its
            // calls would make it each lane's, a sync point under control that varies): `vectorize`'s.
            let vk = match vector::vectorize_joining(p, k as u32, vector::GROUP_JOIN_NODES) {
                Ok(vk) => vk,
                Err(_) => vector::vectorize(p, k as u32).map_err(|e| Error(format!("{}: {}", f.name, e.0)))?,
            };
            ks.push((f.name.clone(), vk));
        }
        kernels.push(ks);
    }
    // A function whose instance of the shapes joined across the kernels is refused (an offset of a thread's array
    // made each lane's) is joined in each kernel alone, as `group_rust` writes it.
    let mut alone: Vec<String> = Vec::new();
    let mut seed = rs::Joins::default();
    'rounds: for _ in 0..64 {
        // A round's operations are its Rust's: the last round's stand.
        wide.clear();
        let mut next = seed.clone();
        let mut out = Vec::new();
        for (p, ks) in progs.iter().zip(&kernels) {
            let mut o = Vec::new();
            for (name, vk) in ks {
                let mut failed = None;
                let (rust, mut joins, ops) = match rs::kernel_group_joined(p, vk, w, t, &seed, &mut failed) {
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
#[cfg(all(test, target_arch = "x86_64"))]
mod wide_tests;
