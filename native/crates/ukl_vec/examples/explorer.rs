//! The UKL explorer's data: each kernel in `examples/explorer/` taken through every stage the engine takes a kernel
//! through, written as one JSON file the explorer page reads (`cargo run -p rerail-ukl-vec --example explorer --
//! OUT.json`).
//!
//! - **Each GPU backend's text**: the kernel preprocessed by `rerail-c-pp` with that backend's shim (decision 0440
//!   §4), what its compiler is handed: MSL, CUDA C++, HIP C++, OpenCL C, the CPU's coroutine C++. Only the lines from
//!   the kernel's own file are kept; the library's headers, which every kernel's text also holds, are counted.
//! - **The CPU's vector path** (decision 0567): the kernel tape (the C lowered, one machine type a node), the vector
//!   tape (calls inlined, each value's uniformity, barriers cut), its SSA, and the Rust the generator writes, at 8
//!   lanes and as one SIMD group of 32.
//!
//! A stage that refuses a kernel writes its message in place of its output: the refusal is what the stage says.

use rerail_ukl::{Backend, Preprocess};
use rerail_ukl_vec::{k, rs, ssa, vector};
use std::fmt::Write as _;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "explorer.json".into());
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/explorer");
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "uglykl")).collect();
    paths.sort();
    let mut json = String::from("[");
    for (n, path) in paths.iter().enumerate() {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(path).unwrap();
        eprintln!("{file}");
        if n > 0 {
            json.push(',');
        }
        json.push_str(&example(&file, &text));
    }
    json.push(']');
    std::fs::write(&out, json).unwrap();
    eprintln!("wrote {out}");
}

/// One kernel's stages, as a JSON object.
fn example(file: &str, text: &str) -> String {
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
    for (i, (key, label, backend)) in backends.into_iter().enumerate() {
        let p = if backend == Backend::Vec { rerail_ukl_vec::preprocess() } else { Preprocess::new(backend) }.file(main.clone(), text);
        let mut e = Obj::default();
        e.str("key", key);
        e.str("label", label);
        match p.run(&main) {
            Ok(t) => {
                let (own, lines) = own_lines(&t, &main);
                e.str("text", &own);
                e.num("lines", lines as u64);
                e.num("bytes", t.len() as u64);
            }
            Err(err) => e.str("error", &err.0.join("\n")),
        }
        if i > 0 {
            b.push(',');
        }
        b.push_str(&e.finish());
    }
    b.push(']');
    o.raw("backends", &b);
    o.raw("vector", &vector_path(&main, text));
    o.finish()
}

/// The CPU's vector path's stages for every kernel of the source.
fn vector_path(main: &str, text: &str) -> String {
    let p = match rerail_ukl_vec::program(&rerail_ukl_vec::preprocess().file(main, text), main) {
        Ok(p) => p,
        Err(e) => {
            let mut o = Obj::default();
            o.str("error", &e.0);
            return format!("[{}]", o.finish());
        }
    };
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
                let names = |i: u32| if i == u32::MAX { vk.name.clone() } else { p.funcs[i as usize].name.clone() };
                let called = |i: u32| p.funcs[i as usize].called;
                match ssa::build(&vk.tape, &names, &called) {
                    Ok(s) => o.str("ssa", &s.listing()),
                    Err(e) => o.str("ssa", &format!("refused: {}", e.0)),
                }
                // NEON at 8 lanes a thread's chunk; a group of one SIMD group (32 lanes) on NEON, AVX2 and AVX-512
                // (decision 0747: the same text over NEON's names, each target's registers).
                let group = |t: rs::Target| rs::kernel_group_joined(&p, &vk, 32, t, &rs::Joins::default(), &mut None).map(|(text, _, _)| rs::for_target(&text, t));
                for (key, r) in [("rs8", rs::kernel(&p, &vk, 8)), ("rsgroup", group(rs::Target::Neon)), ("avx2", group(rs::Target::Avx2)), ("avx512", group(rs::Target::Avx512))] {
                    match r {
                        Ok(t) => o.str(key, &t),
                        Err(e) => o.str(key, &format!("refused: {}", e.0)),
                    }
                }
            }
        }
        ks.push(o.finish());
    }
    format!("[{}]", ks.join(","))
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

/// The lines of preprocessed `text` that came from file `main` (by its line markers), and how many lines the whole
/// text has. A run of blank lines is one.
fn own_lines(text: &str, main: &str) -> (String, usize) {
    let mut out = String::new();
    let mut ours = false;
    let mut blank = false;
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("# ").or_else(|| l.strip_prefix("#line ")) {
            if let Some(q) = rest.split('"').nth(1) {
                ours = q == main;
                continue;
            }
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
