//! The UglyKL explorer's data: each kernel in `examples/explorer/` taken through every stage the engine takes a kernel
//! through, written as one JSON file the explorer page reads (`cargo run -p rerail-ukl-vec --features test-hooks
//! --example explorer -- OUT.json`).
//!
//! - **Each GPU backend's text**: the kernel preprocessed by `rerail-c-pp` with that backend's shim (decision 0440
//!   §4), what its compiler is handed: MSL, CUDA C++, HIP C++, OpenCL C, the CPU's coroutine C++. Only the lines from
//!   the kernel's own file are kept; the library's headers, which every kernel's text also holds, are counted. The
//!   preprocessor leaves a macro's expansion on one line and drops indentation, so the text is laid out again
//!   (`indent`): a statement a line, indented by its blocks, a long line broken at its arguments' commas.
//! - **The CPU's vector path** (decision 0567): the kernel tape (the C lowered, one machine type a node), the vector
//!   tape (calls inlined, each value's uniformity, barriers cut), its SSA, the machine code the JIT compiles the SSA
//!   to (Cranelift, at the width its register pressure chooses, `cl::compile_listed`), and the Rust the generator
//!   writes, at 8 lanes and as one SIMD group of 32 on NEON, AVX2, AVX-512 and wasm's SIMD. The Rust's whole text
//!   (`whole_rust`) is its own, then what it reads: the target's prelude at its width (`rerail_ukl_lanes::neon`,
//!   `x86`, `wasm`), the library functions it calls and theirs (`lib_ukl`, `rerail_reads::lanes`), and the
//!   vocabulary they are written in (`rerail_ukl_lanes`).
//!
//! - **A run**: the kernels the page runs as wasm (`RUNS`), each run by the interpreter on fixed inputs: the inputs and
//!   each output's words, what the page's wasm run of the kernel's Rust is checked against.
//!
//! A stage that refuses a kernel writes its message in place of its output: the refusal is what the stage says.

use rerail_ukl::{Backend, Preprocess};
use rerail_ukl_vec::{k, rs, ssa, vector, wasm, wgsl};
use std::fmt::Write as _;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "explorer.json".into());
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/explorer");
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "uglykl")).collect();
    paths.sort();
    let mut json = String::from("[");
    let mut whole = String::from("{");
    for (n, path) in paths.iter().enumerate() {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(path).unwrap();
        eprintln!("{file}");
        if n > 0 {
            json.push(',');
        }
        let (e, w) = example(&file, &text);
        json.push_str(&e);
        if n > 0 {
            whole.push(',');
        }
        write!(whole, "\"{file}\":{w}").unwrap();
    }
    json.push(']');
    whole.push('}');
    std::fs::write(&out, json).unwrap();
    // Each backend's whole text, library included: a second file, which the page reads when asked.
    let full = match out.strip_suffix(".json") {
        Some(stem) => format!("{stem}-whole.json"),
        None => format!("{out}-whole.json"),
    };
    std::fs::write(&full, whole).unwrap();
    eprintln!("wrote {out} and {full}");
}

/// One kernel's stages, as a JSON object, and an object of each backend's whole text (library included, laid out,
/// line markers dropped).
fn example(file: &str, text: &str) -> (String, String) {
    let main = format!("/<kernels>/{file}");
    let mut o = Obj::default();
    o.str("file", file);
    o.str("source", text);
    let backends = [
        ("metal", "Metal (MSL)", Backend::Metal { version: 310 }),
        ("cuda", "CUDA (NVRTC)", Backend::Cuda { sm: 121 }),
        ("hip", "HIP (hiprtc)", Backend::Hip { wave: 32 }),
        ("opencl", "OpenCL C 1.2", Backend::OpenCl),
        ("cpu", "CPU (coroutines)", Backend::Cpu),
        ("vec", "Vec (CPU vector path)", Backend::Vec),
    ];
    let mut b = String::from("[");
    let mut whole = Obj::default();
    for (i, (key, label, backend)) in backends.into_iter().enumerate() {
        let p = if backend == Backend::Vec { rerail_ukl_vec::preprocess() } else { Preprocess::new(backend) }.file(main.clone(), text);
        let mut e = Obj::default();
        e.str("key", key);
        e.str("label", label);
        match p.run(&main) {
            Ok(t) => {
                let (own, lines) = own_lines(&t, &main);
                e.str("text", &indent(&own));
                e.num("lines", lines as u64);
                e.num("bytes", t.len() as u64);
                let bare: String = t.lines().filter(|l| !(l.starts_with("# ") || l.starts_with("#line "))).map(|l| format!("{l}\n")).collect();
                whole.str(key, &indent(&bare));
            }
            Err(err) => e.str("error", &err.0.join("\n")),
        }
        if i > 0 {
            b.push(',');
        }
        b.push_str(&e.finish());
    }
    // WebGPU (WGSL), source to source (`ukl_vec::wgsl`), with browser `enable subgroups;` when used.
    {
        let mut e = Obj::default();
        e.str("key", "webgpu");
        e.str("label", "WebGPU (WGSL)");
        let wp = wgsl::preprocess(32).file(main.clone(), text);
        match wgsl::kernels(&wp, &main, wgsl::Options { browser: true }) {
            Ok(ks) => {
                let text_wgsl = if ks.len() == 1 {
                    ks[0].wgsl.clone()
                } else {
                    ks.iter().map(|k| format!("// kernel {}\n{}", k.name, k.wgsl)).collect::<Vec<_>>().join("\n")
                };
                let lines = text_wgsl.lines().count();
                e.str("text", &text_wgsl);
                e.num("lines", lines as u64);
                e.num("bytes", text_wgsl.len() as u64);
                e.raw("subgroups", if text_wgsl.contains("enable subgroups;") { "true" } else { "false" });
                if let Some(k0) = ks.first() {
                    e.str("entry", &k0.name);
                    let mut bs = String::from("[");
                    for (bi, bind) in k0.bindings.iter().enumerate() {
                        if bi > 0 {
                            bs.push(',');
                        }
                        let mut bo = Obj::default();
                        bo.num("binding", u64::from(bind.binding));
                        bo.str("name", &bind.name);
                        let kind = match bind.kind {
                            wgsl::BindingKind::Uniform => "uniform",
                            wgsl::BindingKind::Read => "read",
                            wgsl::BindingKind::ReadWrite => "read_write",
                        };
                        bo.str("kind", kind);
                        bs.push_str(&bo.finish());
                    }
                    bs.push(']');
                    e.raw("bindings", &bs);
                }
                whole.str("webgpu", &text_wgsl);
            }
            Err(err) => e.str("error", &err.0),
        }
        b.push(',');
        b.push_str(&e.finish());
    }
    b.push(']');
    o.raw("backends", &b);
    let (vector, rust) = vector_path(&main, text);
    o.raw("vector", &vector);
    for (key, t) in rust {
        whole.str(key, &t);
    }
    (o.finish(), whole.finish())
}

/// The CPU's vector path's stages for every kernel of the source, and each Rust stage's whole text (`whole_rust`, of
/// its kernels as the page joins them).
fn vector_path(main: &str, text: &str) -> (String, Vec<(&'static str, String)>) {
    let p = match rerail_ukl_vec::program(&rerail_ukl_vec::preprocess().file(main, text), main) {
        Ok(p) => p,
        Err(e) => {
            let mut o = Obj::default();
            o.str("error", &e.0);
            return (format!("[{}]", o.finish()), Vec::new());
        }
    };
    let count = p.funcs.iter().filter(|f| f.kernel).count();
    let mut rust: Vec<(&'static str, Vec<String>)> = ["rs8", "rsgroup", "sve2", "avx2", "avx512", "wasm"].iter().map(|k| (*k, Vec::new())).collect();
    let mut ks = Vec::new();
    for (id, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
        let mut o = Obj::default();
        o.str("kernel", &f.name);
        if let Some(node) = f.node {
            o.str("ktape", &subtree(&p.tape, node));
        }
        match vector::vectorize(&p, id as u32) {
            Err(e) => o.str("error", &e.0),
            Ok(vk) => {
                o.str("vtape", &k::View::new(&vk.tape).listing());
                if let Some(spec) = RUNS.iter().find(|r| r.0 == f.name) {
                    o.raw("run", &interpreted(&p, &vk, spec));
                }
                let names = |i: u32| if i == u32::MAX { vk.name.clone() } else { p.funcs[i as usize].name.clone() };
                let called = |i: u32| p.funcs[i as usize].called;
                match ssa::build(&vk.tape, p.data(), &names, &called) {
                    Ok(s) => {
                        o.str("ssa", &s.listing());
                        // The JIT's machine code: each function's, at the width the kernel's pressure chooses.
                        match rerail_ukl_vec::cl::compile_listed(&s, &vk.name, 0, &rerail_ukl_vec::exec::places()) {
                            Ok((c, _)) => {
                                let mut t = format!("// {} lanes{}\n", c.width, if c.chunked { ", its SIMD group's 32 in chunks" } else { "" });
                                for (j, l) in c.listing.iter().enumerate() {
                                    let _ = write!(t, "{}{l}", if j > 0 { "\n" } else { "" });
                                }
                                o.str("jit", &t);
                            }
                            Err(e) => o.str("jit", &format!("refused: {}", e.0)),
                        }
                        // Direct WebAssembly 2.0 + SIMD128 binary emitted from SSA (`ukl_vec::wasm`, zero rustc/clang).
                        match wasm::compile(&s, p.data(), 32) {
                            Ok(m) => {
                                o.str("wasm_direct", &describe_wasm(&m));
                                o.str("wasm_bin", &base64_encode(&m.bytes));
                                o.num("wasm_bytes", m.bytes.len() as u64);
                            }
                            Err(e) => o.str("wasm_direct", &format!("refused: {}", e.0)),
                        }
                    }
                    Err(e) => {
                        o.str("ssa", &format!("refused: {}", e.0));
                        o.str("jit", &format!("refused: {}", e.0));
                        o.str("wasm_direct", &format!("refused: {}", e.0));
                    }
                }
                // NEON at 8 lanes a thread's chunk; a group of one SIMD group (32 lanes) on NEON, SVE2, AVX2, AVX-512
                // and wasm's SIMD (decision 0747: the same text over NEON's names, each target's registers).
                let group = |t: rs::Target| rs::kernel_group_joined(&p, &vk, 32, t, &rs::Joins::default(), &mut None).map(|(text, _, _)| rs::for_target(&text, t));
                for (key, r) in [("rs8", rs::kernel(&p, &vk, 8)), ("rsgroup", group(rs::Target::Neon)), ("sve2", group(rs::Target::Sve2)), ("avx2", group(rs::Target::Avx2)), ("avx512", group(rs::Target::Avx512)), ("wasm", group(rs::Target::Wasm))] {
                    let w = match key {
                        "rs8" => Some((rs::Target::Neon, 8)),
                        "rsgroup" => Some((rs::Target::Neon, 32)),
                        "sve2" => Some((rs::Target::Sve2, 32)),
                        "avx2" => Some((rs::Target::Avx2, 32)),
                        "wasm" => Some((rs::Target::Wasm, 32)),
                        _ => Some((rs::Target::Avx512, 32)),
                    };
                    let t = match r {
                        Ok(t) => {
                            o.str(key, &t);
                            whole_rust(&t, w)
                        }
                        Err(e) => {
                            let t = format!("refused: {}", e.0);
                            o.str(key, &t);
                            t
                        }
                    };
                    let head = if count > 1 { format!("// kernel {}\n", f.name) } else { String::new() };
                    rust.iter_mut().find(|r| r.0 == key).expect("a stage").1.push(format!("{head}{t}"));
                }
            }
        }
        ks.push(o.finish());
    }
    let rust = rust.into_iter().filter(|r| !r.1.is_empty()).map(|(k, t)| (k, t.join("\n\n"))).collect();
    (format!("[{}]", ks.join(",")), rust)
}

/// An argument of a kernel's run (`RUNS`): a buffer of `n` words in (word `i` from a fixed pattern below `m`), a
/// buffer of `n` words out (zeros before the launch), or a value's words (a scalar, a structure).
#[derive(Clone, Copy)]
enum RunArg {
    In(usize, u32),
    Out(usize),
    Words(&'static [u32]),
}

/// Each kernel the page runs as wasm (`run` in the data): its groups of one SIMD group (32 threads, the group Rust's)
/// and its arguments. `follow` reads the tape's block rows and `tile_mma`'s Rust is refused: neither runs.
const RUNS: &[(&str, u32, &[RunArg])] = {
    use RunArg::*;
    &[
        ("ballot_compact", 8, &[Words(&[256, 1 << 30]), In(256, u32::MAX), Out(256), Out(1)]),
        ("block_scan", 8, &[In(256, 1000), Out(256)]),
        ("cold", 8, &[In(256, u32::MAX), Out(256), Words(&[256])]),
        ("count_kinds", 8, &[In(256, 16), Out(16), Words(&[256])]),
        ("fill", 8, &[Words(&[250, 7]), Out(256)]),
        ("group_sum", 8, &[In(256, 1000), Out(8)]),
        ("simd_scan", 8, &[In(256, 1000), Out(256), Out(8)]),
        ("tg_histogram", 8, &[In(256, 64), Out(64)]),
    ]
};

/// Word `i` of a run's input below `m`: a fixed pattern (a multiplicative hash's high bits).
fn pattern(i: usize, m: u32) -> u32 {
    let h = (i as u32).wrapping_mul(0x9e37_79b9).rotate_right(13) ^ 0x5bd1_e995;
    if m == u32::MAX { h } else { h % m }
}

/// Kernel `k`'s run by the interpreter (`spec`): `{"groups", "block", "args": [{"in": words} | {"out": n} |
/// {"words": words}], "want": each argument's words after it (an output's), else null}`, what the page's wasm run is
/// checked against.
fn interpreted(p: &rerail_ukl_vec::lower::Program, k: &vector::Kernel, spec: &(&str, u32, &[RunArg])) -> String {
    use rerail_ukl_vec::run::{Arg, Exec, Launch};
    let (_, groups, args) = *spec;
    let mut bufs: Vec<Vec<u32>> = args
        .iter()
        .map(|a| match *a {
            RunArg::In(n, m) => (0..n).map(|i| pattern(i, m)).collect(),
            RunArg::Out(n) => vec![0; n],
            RunArg::Words(w) => w.to_vec(),
        })
        .collect();
    let mut run: Vec<Arg> = bufs
        .iter_mut()
        .zip(args)
        .map(|(b, a)| match a {
            RunArg::Words(_) => Arg::Bytes(b.iter().flat_map(|w| w.to_le_bytes()).collect()),
            _ => Arg::Bytes((b.as_mut_ptr() as u64).to_le_bytes().to_vec()),
        })
        .collect();
    // The shim's two past them: the groups' counts (none) and their first's position.
    run.extend([Arg::Bytes(vec![0; 8]), Arg::Bytes(vec![0; 4])]);
    let launch = Launch { grid: [groups, 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec: Exec::Interpret };
    let mut o = Obj::default();
    o.num("groups", u64::from(groups));
    o.num("block", 32);
    if let Err(e) = rerail_ukl_vec::run::run(p, k, &run, launch) {
        o.str("error", &e.0);
        return o.finish();
    }
    let words = |w: &[u32]| format!("[{}]", w.iter().map(u32::to_string).collect::<Vec<_>>().join(","));
    let ins: Vec<String> = args
        .iter()
        .map(|a| match *a {
            RunArg::In(n, m) => format!("{{\"in\":{}}}", words(&(0..n).map(|i| pattern(i, m)).collect::<Vec<_>>())),
            RunArg::Out(n) => format!("{{\"out\":{n}}}"),
            RunArg::Words(w) => format!("{{\"words\":{}}}", words(w)),
        })
        .collect();
    o.raw("args", &format!("[{}]", ins.join(",")));
    let want: Vec<String> = bufs.iter().zip(args).map(|(b, a)| if matches!(a, RunArg::Out(_)) { words(b) } else { "null".into() }).collect();
    o.raw("want", &format!("[{}]", want.join(",")));
    o.finish()
}

/// Kernel Rust `text` whole: its own text, then what it reads. At `neon` lanes of NEON, the prelude it imports
/// (`rerail_ukl_lanes::neon::w{w}`); the library functions it calls (`rerail_ukl_lanes::lib_ukl`,
/// `rerail_reads::lanes`) and those they call, in the libraries' order; and, where it calls one, the vocabulary they
/// are written in (`rerail_ukl_lanes`).
fn whole_rust(text: &str, prelude: Option<(rs::Target, u32)>) -> String {
    let libs = rerail_ukl_vec::lib_rs::libraries();
    let mut fns: Vec<(&'static str, String, String)> = Vec::new();
    for (module, lib) in [("rerail_ukl_lanes::lib_ukl", &libs.ukl), ("rerail_reads::lanes", &libs.reads)] {
        fns.extend(lib_items(&lib.text).into_iter().map(|(n, t)| (module, n, t)));
    }
    // A name called: followed by `(` or `::<`.
    let calls = |t: &str, name: &str| {
        let mut at = 0;
        while let Some(k) = t[at..].find(name) {
            let (b, e) = (at + k, at + k + name.len());
            let before = t[..b].chars().next_back().is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
            if before && (t[e..].starts_with('(') || t[e..].starts_with("::<")) {
                return true;
            }
            at = e;
        }
        false
    };
    let mut reached = vec![false; fns.len()];
    let mut todo: Vec<String> = vec![text.to_string()];
    while let Some(t) = todo.pop() {
        for (i, f) in fns.iter().enumerate() {
            let own = t == text;
            // From the kernel, a call by the library's path; within the library, by its name.
            let called = if own { calls(&t, &format!("{}::{}", f.0, f.1)) } else { calls(&t, &f.1) };
            if !reached[i] && called {
                reached[i] = true;
                todo.push(f.2.clone());
            }
        }
    }
    let mut o = text.trim_end().to_string();
    if let Some((t, w)) = prelude
        && let Some(m) = t.prelude_module(w)
    {
        o.push_str(&format!("\n\n// ---- {m}: the prelude it reads ----\n\n"));
        o.push_str(&rs::prelude(t, w));
    }
    if reached.iter().any(|r| *r) {
        o.push_str("\n\n// ---- the library functions it calls, and theirs ----\n");
        for (f, _) in fns.iter().zip(&reached).filter(|(_, r)| **r) {
            o.push_str(&format!("\n// {}::{}\n{}", f.0, f.1, f.2));
        }
        o.push_str("\n\n// ---- rerail_ukl_lanes: the vocabulary they are written in ----\n\n");
        o.push_str(include_str!("../../ukl_lanes/src/lib.rs"));
    }
    o
}

/// A generated library's functions (`lib_rs`), each its name and its text, its doc to its closing brace.
fn lib_items(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut cur: Option<(String, String)> = None;
    let mut doc = String::new();
    for line in text.lines() {
        if let Some((_, t)) = cur.as_mut() {
            t.push_str(line);
            t.push('\n');
            if line == "}" {
                out.push(cur.take().expect("an item"));
            }
            continue;
        }
        if line.starts_with("///") || line.starts_with("#[") {
            doc.push_str(line);
            doc.push('\n');
        } else if let Some(rest) = line.strip_prefix("pub unsafe fn ") {
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let t = format!("{}{line}\n", std::mem::take(&mut doc));
            if line.ends_with('}') {
                out.push((name, t));
            } else {
                cur = Some((name, t));
            }
        } else {
            doc.clear();
        }
    }
    out
}

/// The kernel tape's listing of the function at `node`: the program's listing, from that node's line to the next
/// line at its depth or above.
fn subtree(tape: &k::Tape, node: usize) -> String {
    let all = k::View::new(tape).listing();
    let lines: Vec<&str> = all.lines().collect();
    let num = |l: &str| l.trim_start().split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<usize>().ok());
    let Some(start) = lines.iter().position(|l| num(l) == Some(node)) else { return all };
    let depth = |l: &str| l.len() - l.trim_start().len();
    let d = depth(lines[start]);
    let end = lines[start + 1..].iter().position(|l| depth(l) <= d).map_or(lines.len(), |e| start + 1 + e);
    lines[start..end].join("\n")
}

/// Preprocessed C (or MSL, CUDA, OpenCL C) laid out for reading: a statement a line, each indented by its blocks
/// (four spaces a level) and a braceless body of `if`, `for`, `while` or `else` one more; an initializer's braces
/// (`= { ... }`) and a struct's closing name stay inline; a line over `WIDE` characters broken after its first
/// parentheses' commas. Strings, characters and `#` lines are copied as they are. Only layout changes: the tokens and
/// their order are the input's.
fn indent(text: &str) -> String {
    const WIDE: usize = 110;
    let c: Vec<char> = text.chars().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let (mut depth, mut paren, mut single) = (0usize, 0usize, 0usize);
    let mut at = 0usize; // the indent of the line being written
    let mut blocks: Vec<bool> = Vec::new(); // each open brace: a block (true) or an initializer
    let mut aggregates: Vec<bool> = Vec::new(); // each open block: a struct's, union's or enum's
    let mut ctrl: Vec<usize> = Vec::new(); // the paren depths a control statement's condition opened
    let mut aggregate = false; // the line holds `struct`, `union` or `enum`
    let mut word_before = String::new();
    let mut nl = 0usize; // newlines since the last token
    let next = |i: usize| (i..c.len()).map(|j| c[j]).find(|ch| !ch.is_whitespace());
    let next_word = |i: usize| -> String { (i..c.len()).map(|j| c[j]).skip_while(|ch| ch.is_whitespace()).take_while(|ch| ch.is_alphanumeric() || *ch == '_').collect() };
    fn flush(lines: &mut Vec<String>, cur: &mut String, at: usize) {
        let t = cur.trim_end();
        if !t.is_empty() {
            lines.push(format!("{}{}", "    ".repeat(at), t));
        }
        cur.clear();
    }
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            nl += 1;
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        // A token begins: a blank line before it, kept between statements; a space where the input had one.
        if nl >= 2 && cur.is_empty() && paren == 0 && lines.last().is_some_and(|l| !l.is_empty()) {
            lines.push(String::new());
        }
        let spaced = i > 0 && c[i - 1].is_whitespace();
        nl = 0;
        if cur.is_empty() {
            at = depth + single;
        } else if spaced {
            cur.push(' ');
        }
        if ch == '#' && cur.is_empty() {
            let end = (i..c.len()).find(|&j| c[j] == '\n').unwrap_or(c.len());
            lines.push(c[i..end].iter().collect());
            i = end;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let mut j = i + 1;
            while j < c.len() && c[j] != ch {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(c.len());
            cur.extend(&c[i..end]);
            i = end;
            continue;
        }
        if ch.is_alphanumeric() || ch == '_' {
            let w: String = c[i..].iter().take_while(|x| x.is_alphanumeric() || **x == '_').collect();
            i += w.chars().count();
            cur.push_str(&w);
            if matches!(w.as_str(), "struct" | "union" | "enum") {
                aggregate = true;
            }
            if w == "else" && paren == 0 && next(i) != Some('{') && next_word(i) != "if" {
                flush(&mut lines, &mut cur, at);
                single += 1;
            }
            word_before = w;
            continue;
        }
        i += 1;
        match ch {
            '(' => {
                if matches!(word_before.as_str(), "if" | "for" | "while" | "switch") {
                    ctrl.push(paren);
                }
                paren += 1;
                cur.push(ch);
            }
            ')' => {
                paren = paren.saturating_sub(1);
                cur.push(ch);
                if ctrl.last() == Some(&paren) {
                    ctrl.pop();
                    if paren == 0 && !matches!(next(i), Some('{') | Some(';')) {
                        flush(&mut lines, &mut cur, at);
                        single += 1;
                    }
                }
            }
            '{' if paren == 0 => {
                let prev = cur.trim_end().chars().last();
                let block = !matches!(prev, Some('=') | Some(',') | Some('{')) || blocks.last() == Some(&false) && prev != Some(')');
                let block = block && !(blocks.last() == Some(&false));
                blocks.push(block);
                if block {
                    aggregates.push(std::mem::take(&mut aggregate));
                    if !cur.is_empty() && !cur.ends_with(' ') {
                        cur.push(' ');
                    }
                    cur.push('{');
                    flush(&mut lines, &mut cur, at);
                    depth += 1;
                    single = 0;
                } else {
                    cur.push('{');
                }
            }
            '}' if paren == 0 => {
                let block = blocks.pop().unwrap_or(true);
                if !block {
                    cur.push('}');
                } else {
                    flush(&mut lines, &mut cur, at);
                    aggregate = aggregates.pop().unwrap_or(false);
                    depth = depth.saturating_sub(1);
                    single = 0;
                    at = depth;
                    cur.push('}');
                    let w = next_word(i);
                    let keep = matches!(next(i), Some(';') | Some(',') | Some(')')) || w == "else" || w == "while" || (aggregate && !w.is_empty());
                    if !keep {
                        flush(&mut lines, &mut cur, at);
                        aggregate = false;
                        if depth == 0 {
                            lines.push(String::new());
                        }
                    }
                }
            }
            ';' if paren == 0 && blocks.last() != Some(&false) => {
                cur.push(';');
                flush(&mut lines, &mut cur, at);
                single = 0;
                aggregate = false;
            }
            _ => cur.push(ch),
        }
        if ch != ')' {
            word_before.clear();
        }
    }
    flush(&mut lines, &mut cur, at);
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut out = String::new();
    let mut blank = false;
    for l in &lines {
        if l.is_empty() {
            if !blank {
                out.push('\n');
            }
            blank = true;
            continue;
        }
        blank = false;
        out.push_str(&wrap(l, WIDE));
        out.push('\n');
    }
    out
}

/// Line `l` broken after each comma of its first parentheses or braces that hold one, where it is longer than
/// `wide`: each argument a line, two levels in from the line's own indent.
fn wrap(l: &str, wide: usize) -> String {
    let c: Vec<char> = l.chars().collect();
    if c.len() <= wide {
        return l.to_string();
    }
    // Each character's nesting depth (strings and characters skipped), and each opener's group.
    let mut depth = 0usize;
    let mut at = vec![usize::MAX; c.len()];
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '"' | '\'' => {
                let q = c[i];
                i += 1;
                while i < c.len() && c[i] != q {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
            }
            '(' | '{' | '[' => {
                at[i] = depth;
                depth += 1;
            }
            ')' | '}' | ']' => {
                depth = depth.saturating_sub(1);
                at[i] = depth;
            }
            ',' => at[i] = depth,
            _ => {}
        }
        i += 1;
    }
    let open = (0..c.len()).find(|&o| {
        (c[o] == '(' || c[o] == '{') && at[o] != usize::MAX && {
            let d = at[o];
            let close = (o + 1..c.len()).find(|&k| matches!(c[k], ')' | '}' | ']') && at[k] == d).unwrap_or(c.len());
            (o + 1..close).any(|k| c[k] == ',' && at[k] == d + 1)
        }
    });
    let Some(o) = open else { return l.to_string() };
    let d = at[o] + 1;
    let lead: String = c.iter().take_while(|x| **x == ' ').collect();
    let cont = format!("\n{lead}        ");
    let mut out: String = c[..=o].iter().collect();
    out.push_str(&cont);
    let mut k = o + 1;
    while k < c.len() && c[k] == ' ' {
        k += 1;
    }
    while k < c.len() {
        out.push(c[k]);
        if c[k] == ',' && at[k] == d {
            out.push_str(&cont);
            while k + 1 < c.len() && c[k + 1] == ' ' {
                k += 1;
            }
        }
        k += 1;
    }
    out
}

/// The lines of preprocessed `text` that came from file `main` (by its line markers), and how many lines the whole
/// text has. A run of blank lines is one.
fn own_lines(text: &str, main: &str) -> (String, usize) {
    let mut out = String::new();
    let mut ours = false;
    let mut blank = false;
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("# ").or_else(|| l.strip_prefix("#line "))
            && let Some(q) = rest.split('"').nth(1)
        {
            ours = q == main;
            continue;
        }
        if !ours {
            continue;
        }
        if l.trim().is_empty() {
            if !blank && !out.is_empty() {
                out.push('\n');
            }
            blank = true;
            continue;
        }
        blank = false;
        out.push_str(l);
        out.push('\n');
    }
    (out, text.lines().count())
}

/// A JSON object written in order.
#[derive(Default)]
struct Obj(String);

impl Obj {
    fn key(&mut self, k: &str) {
        self.0.push(if self.0.is_empty() { '{' } else { ',' });
        write!(self.0, "\"{k}\":").unwrap();
    }
    fn str(&mut self, k: &str, v: &str) {
        self.key(k);
        self.0.push('"');
        for c in v.chars() {
            match c {
                '"' => self.0.push_str("\\\""),
                '\\' => self.0.push_str("\\\\"),
                '\n' => self.0.push_str("\\n"),
                '\t' => self.0.push_str("\\t"),
                c if (c as u32) < 0x20 => write!(self.0, "\\u{:04x}", c as u32).unwrap(),
                c => self.0.push(c),
            }
        }
        self.0.push('"');
    }
    fn num(&mut self, k: &str, v: u64) {
        self.key(k);
        write!(self.0, "{v}").unwrap();
    }
    fn raw(&mut self, k: &str, v: &str) {
        self.key(k);
        self.0.push_str(v);
    }
    fn finish(mut self) -> String {
        if self.0.is_empty() {
            self.0.push('{');
        }
        self.0.push('}');
        self.0
    }
}

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 { u32::from(chunk[1]) } else { 0 };
        let b2 = if chunk.len() > 2 { u32::from(chunk[2]) } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// Human-readable structural inspection of a directly emitted `.wasm` (+ SIMD128) module.
fn describe_wasm(m: &wasm::Module) -> String {
    let b = &m.bytes;
    let read_u32 = |i: &mut usize| -> u32 {
        let (mut v, mut shift) = (0u32, 0u32);
        while *i < b.len() {
            let byte = b[*i];
            *i += 1;
            v |= u32::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
        }
        v
    };
    let mut out = String::new();
    let _ = writeln!(out, ";; Direct WebAssembly 2.0 + SIMD128 binary (ukl_vec::wasm, zero imports, no rustc/clang)");
    let _ = writeln!(out, ";; kernel: {}   width: {} lanes ({} v128 regs / 32-bit val)   size: {} bytes", m.name, m.width, m.width / 4, b.len());
    let _ = writeln!(out, ";; memory: data_base={} ({} B const)   heap_base={} (caller buffers + argv)\n", m.data_base, m.data_len, m.heap_base);

    let mut i = 8usize;
    let mut sections: Vec<(&'static str, usize, usize)> = Vec::new();
    let mut exports: Vec<(String, &'static str, u32)> = Vec::new();
    let mut func_sizes: Vec<usize> = Vec::new();
    let mut simd_total = 0usize;
    let mut simd_mem = 0usize;
    let mut simd_lane = 0usize;
    let mut simd_arith = 0usize;
    let mut simd_bit = 0usize;
    let mut bulk_mem = 0usize;

    while i < b.len() {
        let sec_start = i;
        let id = b[i];
        i += 1;
        let len = read_u32(&mut i) as usize;
        let payload_start = i;
        let payload_end = (i + len).min(b.len());
        let sname = match id {
            0 => "custom",
            1 => "type",
            2 => "import",
            3 => "function",
            4 => "table",
            5 => "memory",
            6 => "global",
            7 => "export",
            8 => "start",
            9 => "element",
            10 => "code",
            11 => "data",
            12 => "datacount",
            _ => "other",
        };
        sections.push((sname, sec_start, payload_end - sec_start));
        if id == 7 {
            let mut p = payload_start;
            let count = read_u32(&mut p);
            for _ in 0..count {
                let slen = read_u32(&mut p) as usize;
                let name = String::from_utf8_lossy(&b[p..(p + slen).min(payload_end)]).into_owned();
                p += slen;
                let kind = match b.get(p).copied().unwrap_or(255) {
                    0 => "func",
                    1 => "table",
                    2 => "memory",
                    3 => "global",
                    _ => "?",
                };
                p += 1;
                let idx = read_u32(&mut p);
                exports.push((name, kind, idx));
            }
        } else if id == 10 {
            let mut p = payload_start;
            let count = read_u32(&mut p);
            for _ in 0..count {
                let flen = read_u32(&mut p) as usize;
                let fstart = p;
                let fend = (p + flen).min(payload_end);
                func_sizes.push(flen);
                // Skip local declarations and count SIMD128 (0xFD) / bulk-memory (0xFC) ops.
                let n_local_groups = read_u32(&mut p);
                for _ in 0..n_local_groups {
                    let _ = read_u32(&mut p);
                    p += 1;
                }
                while p < fend {
                    let op = b[p];
                    p += 1;
                    if op == 0xFD && p < fend {
                        let sub = read_u32(&mut p);
                        simd_total += 1;
                        match sub {
                            0..=11 | 84..=93 => {
                                simd_mem += 1;
                                let _ = read_u32(&mut p);
                                let _ = read_u32(&mut p);
                                if (84..=91).contains(&sub) {
                                    p += 1;
                                }
                            }
                            12 => {
                                simd_bit += 1;
                                p += 16;
                            }
                            13 => {
                                simd_lane += 1;
                                p += 16;
                            }
                            15..=34 => {
                                simd_lane += 1;
                                if sub >= 21 {
                                    p += 1;
                                }
                            }
                            77..=83 => simd_bit += 1,
                            _ => simd_arith += 1,
                        }
                    } else if op == 0xFC && p < fend {
                        let sub = read_u32(&mut p);
                        if matches!(sub, 10 | 11) {
                            bulk_mem += 1;
                            p += if sub == 10 { 2 } else { 1 };
                        }
                    } else if matches!(op, 0x20..=0x24 | 0x0C | 0x0D | 0x10) {
                        let _ = read_u32(&mut p);
                    } else if matches!(op, 0x28..=0x3E) {
                        let _ = read_u32(&mut p);
                        let _ = read_u32(&mut p);
                    } else if op == 0x41 || op == 0x42 {
                        while p < fend && (b[p] & 0x80) != 0 {
                            p += 1;
                        }
                        if p < fend {
                            p += 1;
                        }
                    } else if op == 0x43 {
                        p += 4;
                    } else if op == 0x44 {
                        p += 8;
                    } else if matches!(op, 0x02 | 0x03 | 0x04) {
                        p += 1;
                    }
                }
                p = fstart + flen;
            }
        }
        i = payload_end;
    }

    let _ = writeln!(out, "(module");
    let _ = writeln!(out, "  ;; Sections");
    for (name, off, sz) in &sections {
        let _ = writeln!(out, "  ;;   {name:<10} @ 0x{off:04x}  ({sz} bytes)");
    }
    let _ = writeln!(out, "\n  ;; Exports");
    for (name, kind, idx) in &exports {
        let _ = writeln!(out, "  (export \"{name}\" ({kind} {idx}))");
    }
    let _ = writeln!(out, "\n  ;; Functions ({} total; last two are exported `{}` and `launch`)", func_sizes.len(), m.name);
    for (fi, sz) in func_sizes.iter().enumerate() {
        let role = if fi + 1 == func_sizes.len() {
            "launch (3D grid wrapper)".to_string()
        } else if fi + 2 == func_sizes.len() {
            format!("{} (workgroup wrapper)", m.name)
        } else if fi + 3 == func_sizes.len() {
            format!("{} body (SSA -> SIMD128)", m.name)
        } else {
            format!("callee_{fi}")
        };
        let _ = writeln!(out, "  ;;   func {fi}: {sz:5} bytes  -- {role}");
    }
    let _ = writeln!(out, "\n  ;; SIMD128 & bulk-memory instructions in code section");
    let _ = writeln!(out, "  ;;   v128 SIMD128 total : {simd_total}");
    let _ = writeln!(out, "  ;;     vector alu/cmp   : {simd_arith}");
    let _ = writeln!(out, "  ;;     lane ops/splat   : {simd_lane}");
    let _ = writeln!(out, "  ;;     bitwise/const    : {simd_bit}");
    let _ = writeln!(out, "  ;;     v128 load/store  : {simd_mem}");
    let _ = writeln!(out, "  ;;   bulk memory ops    : {bulk_mem}");
    let _ = writeln!(out, ")");
    out
}
