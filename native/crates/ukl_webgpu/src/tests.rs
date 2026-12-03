use rerail_ukl_vec::lower::Program;
use rerail_ukl_vec::run::{Arg as CpuArg, Exec, Launch};
use rerail_ukl_vec::vector::Kernel;
use rerail_ukl_vec::wgsl;

fn explorer(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ukl_vec/examples/explorer").join(format!("{name}.uglykl"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The UKL library's test kernels (`gpu/src/library_tests.uglykl`, the `gpu` crate's tests' on Metal and CUDA).
fn library() -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../gpu/src/library_tests.uglykl")).unwrap()
}

fn program(file: &str, text: &str) -> Program {
    let name = format!("/<kernels>/{file}.uglykl");
    rerail_ukl_vec::program(&rerail_ukl_vec::preprocess().file(&name, text), &name).unwrap_or_else(|e| panic!("{file}: {}", e.0))
}

fn kernel(p: &Program, name: &str) -> (u32, Kernel) {
    let k = p.kernel(name).unwrap_or_else(|| panic!("no kernel {name}"));
    (k, rerail_ukl_vec::vector::vectorize(p, k).unwrap_or_else(|e| panic!("{name}: {}", e.0)))
}

/// A kernel argument: a buffer's bytes, or a value's.
enum In {
    Buf(Vec<u8>),
    Val(Vec<u8>),
}

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Kernel `name` of `file`'s text over `inputs` (by parameter name; the `__ukl_` ones null), run by the CPU's
/// interpreter and on the GPU: each buffer it writes the same after both.
fn same_on_both(file: &str, name: &str, inputs: Vec<(&str, In)>, grid: [u32; 3], block: [u32; 3]) {
    for (pname, cpu, gpu) in on_both(file, name, inputs, grid, block) {
        if let Some(w) = (0..cpu.len() / 4).find(|&w| cpu[4 * w..4 * w + 4] != gpu[4 * w..4 * w + 4]) {
            let at = |b: &[u8], w: usize| (w.saturating_sub(2)..(w + 6).min(b.len() / 4)).map(|k| format!("{:#x}", u32::from_le_bytes(b[4 * k..4 * k + 4].try_into().unwrap()))).collect::<Vec<_>>().join(" ");
            let n = (0..cpu.len() / 4).filter(|&w| cpu[4 * w..4 * w + 4] != gpu[4 * w..4 * w + 4]).count();
            panic!("{name}: {pname} differs on the GPU from the CPU in {n} words, first word {w}: CPU {} GPU {} (from word {})", at(&cpu, w), at(&gpu, w), w.saturating_sub(2));
        }
        assert!(gpu == cpu, "{name}: {pname} differs on the GPU from the CPU");
    }
}

/// The same run, each written buffer's name and bytes after each.
fn on_both(file: &str, name: &str, inputs: Vec<(&str, In)>, grid: [u32; 3], block: [u32; 3]) -> Vec<(String, Vec<u8>, Vec<u8>)> {
    let text = if file == "library_tests" { library() } else { explorer(file) };
    let p = program(file, &text);
    let (k, vk) = kernel(&p, name);
    let f = &p.funcs[k as usize];
    let mut ins: Vec<In> = Vec::new();
    let mut given: std::collections::HashMap<&str, In> = inputs.into_iter().collect();
    for (pname, t) in f.names.iter().zip(&f.params) {
        match given.remove(pname.as_str()) {
            Some(x) => ins.push(x),
            None if pname.starts_with("__ukl") => ins.push(In::Val(vec![0; if t.is_ptr() { 8 } else { 4 }])),
            None => panic!("{name}: no argument for {pname}"),
        }
    }
    // The CPU's.
    let mut cpu_bufs: Vec<Vec<u8>> = ins.iter().map(|i| if let In::Buf(b) = i { b.clone() } else { Vec::new() }).collect();
    let args: Vec<CpuArg> = ins
        .iter()
        .zip(cpu_bufs.iter_mut())
        .map(|(i, b)| match i {
            In::Buf(_) => CpuArg::Bytes((b.as_mut_ptr() as u64).to_le_bytes().to_vec()),
            In::Val(v) => CpuArg::Bytes(v.clone()),
        })
        .collect();
    rerail_ukl_vec::run::run(&p, &vk, &args, Launch { grid, block, local: 0, resident: 1, exec: Exec::Interpret }).unwrap_or_else(|e| panic!("{name} on the CPU: {}", e.0));
    // The GPU's: a null pointer's binding a word.
    let shader = wgsl::write(&p, k, &vk, 0).unwrap_or_else(|e| panic!("{name}: {}", e.0));
    let wargs: Vec<wgsl::Arg> = ins.iter().map(|i| if let In::Val(v) = i { wgsl::Arg::Bytes(v) } else { wgsl::Arg::Buffer }).collect();
    let arg_words = shader.arguments(&wargs).unwrap_or_else(|e| panic!("{name}: {}", e.0));
    let mut gpu_bufs: Vec<Vec<u8>> = shader.buffers.iter().map(|&(i, _)| if let In::Buf(b) = &ins[i] { b.clone() } else { vec![0; 4] }).collect();
    if let Err(e) = super::run(&shader, &arg_words, &mut gpu_bufs, grid, block) {
        panic!("{name} on the GPU: {e}\n{}", shader.text);
    }
    let mut out = Vec::new();
    for (b, &(i, ro)) in shader.buffers.iter().enumerate() {
        if !ro && matches!(ins[i], In::Buf(_)) {
            out.push((f.names[i].clone(), cpu_bufs[i].clone(), gpu_bufs[b].clone()));
        }
    }
    out
}

/// Every explorer kernel's WGSL that the writer writes, naga accepts; the ones it does not write yet name why.
#[test]
fn the_explorer_kernels_wgsl_validates() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ukl_vec/examples/explorer");
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".uglykl")).collect();
    names.sort();
    let mut written = 0;
    for n in names {
        let file = n.trim_end_matches(".uglykl");
        let p = program(file, &explorer(file));
        for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
            let vk = rerail_ukl_vec::vector::vectorize(&p, k as u32).unwrap_or_else(|e| panic!("{}: {}", f.name, e.0));
            match wgsl::write(&p, k as u32, &vk, 0) {
                Ok(s) => {
                    if let Err(e) = super::validate(&s.text) {
                        panic!("{}: naga refuses its WGSL: {e}\n{}", f.name, s.text);
                    }
                    written += 1;
                }
                Err(e) => eprintln!("{}: not written: {}", f.name, e.0),
            }
        }
    }
    assert!(written >= 4, "{written} explorer kernels written");
}

#[test]
fn fill_runs_on_webgpu_as_on_the_cpu() {
    let n = 1000u32;
    same_on_both("fill", "fill", vec![("args", In::Val(words(&[n, 0xabcd]))), ("out", In::Buf(vec![0; 4 * 1024]))], [n.div_ceil(64), 1, 1], [64, 1, 1]);
}

#[test]
fn count_kinds_runs_on_webgpu_as_on_the_cpu() {
    let n = 5000u32;
    let kinds: Vec<u32> = (0..n).map(|x| x.wrapping_mul(0x9e37_79b9) >> 27).collect();
    same_on_both(
        "count_kinds",
        "count_kinds",
        vec![("kinds", In::Buf(words(&kinds))), ("hist", In::Buf(vec![0; 4 * 32])), ("n", In::Val(words(&[n])))],
        [n.div_ceil(64), 1, 1],
        [64, 1, 1],
    );
}

#[test]
fn cold_runs_on_webgpu_as_on_the_cpu() {
    let n = 777u32;
    let input: Vec<u32> = (0..n).map(|x| if x % 13 == 0 { u32::MAX } else { x.wrapping_mul(0x85eb_ca6b) }).collect();
    same_on_both(
        "cold",
        "cold",
        vec![("in", In::Buf(words(&input))), ("out", In::Buf(vec![0; 4 * 777])), ("n", In::Val(words(&[n])))],
        [n.div_ceil(64), 1, 1],
        [64, 1, 1],
    );
}

#[test]
fn tg_histogram_runs_on_webgpu_as_on_the_cpu() {
    let n = 64 * 40u32;
    let keys: Vec<u32> = (0..n).map(|x| x.wrapping_mul(0x27d4_eb2f) >> 7).collect();
    same_on_both("tg_histogram", "tg_histogram", vec![("keys", In::Buf(words(&keys))), ("hist", In::Buf(vec![0; 4 * 64]))], [n / 64, 1, 1], [64, 1, 1]);
}

fn ramp(n: u32, mul: u32, shift: u32) -> Vec<u32> {
    (0..n).map(|x| x.wrapping_mul(mul) >> shift).collect()
}

#[test]
fn group_sum_runs_on_webgpu_as_on_the_cpu() {
    let n = 256 * 12u32;
    same_on_both("group_sum", "group_sum", vec![("in", In::Buf(words(&ramp(n, 0x9e37_79b9, 12)))), ("sums", In::Buf(vec![0; 4 * 12]))], [12, 1, 1], [256, 1, 1]);
}

#[test]
fn simd_scan_runs_on_webgpu_as_on_the_cpu() {
    let n = 64 * 10u32;
    let inputs = vec![("in", In::Buf(words(&ramp(n, 0x85eb_ca6b, 20)))), ("offset", In::Buf(vec![0; 4 * 640])), ("total", In::Buf(vec![0; 4 * 20]))];
    same_on_both("simd_scan", "simd_scan", inputs, [10, 1, 1], [64, 1, 1]);
}

#[test]
fn block_scan_runs_on_webgpu_as_on_the_cpu() {
    let n = 256 * 6u32;
    same_on_both("block_scan", "block_scan", vec![("in", In::Buf(words(&ramp(n, 0xc2b2_ae35, 22)))), ("out", In::Buf(vec![0; 4 * 1536]))], [6, 1, 1], [256, 1, 1]);
}

/// Its groups take their places in `out` in the order their atomics run: the same values kept, in any order.
#[test]
fn ballot_compact_runs_on_webgpu_as_on_the_cpu() {
    let n = 64 * 30u32;
    let input = ramp(n, 0x2545_f491, 16);
    let inputs = vec![("args", In::Val(words(&[n, 0x8000]))), ("in", In::Buf(words(&input))), ("out", In::Buf(vec![0; 4 * 1920])), ("count", In::Buf(vec![0; 4]))];
    let bufs = on_both("ballot_compact", "ballot_compact", inputs, [30, 1, 1], [64, 1, 1]);
    let read = |b: &[u8]| b.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<u32>>();
    let (count, kept) = (bufs.iter().find(|b| b.0 == "count").unwrap(), bufs.iter().find(|b| b.0 == "out").unwrap());
    assert_eq!(count.1, count.2, "the count");
    let c = read(&count.1)[0] as usize;
    assert_eq!(c, input.iter().filter(|&&v| v > 0x8000).count());
    let (mut a, mut b) = (read(&kept.1)[..c].to_vec(), read(&kept.2)[..c].to_vec());
    a.sort();
    b.sort();
    assert_eq!(a, b, "the values kept");
}

/// Every kernel of the tree's `.uglykl` sources the vectorizer reads, written as WGSL and validated by naga: a table
/// of each one's outcome (`RERAIL_WGSL_SWEEP=FILE` writes it there too). It measures; it checks nothing.
#[test]
#[ignore]
fn wgsl_sweep_of_the_trees_kernels() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut files = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !name.starts_with('.') && !matches!(name.as_str(), "target" | "node_modules" | "tmp" | "vendor") {
                    dirs.push(path);
                }
            } else if name.ends_with(".uglykl") {
                files.push(path);
            }
        }
    }
    files.sort();
    let (mut rows, mut tally) = (Vec::new(), std::collections::BTreeMap::<String, usize>::new());
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let name = format!("/<kernels>/{file}");
        let Ok(p) = rerail_ukl_vec::program(&rerail_ukl_vec::preprocess().file(&name, text.as_str()), &name) else { continue };
        for (k, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
            let Ok(vk) = rerail_ukl_vec::vector::vectorize(&p, k as u32) else { continue };
            let fit = format!("{:?}", wgsl::census(&p, k as u32, &vk).fit());
            let (outcome, why) = match wgsl::write(&p, k as u32, &vk, 0) {
                Err(e) => ("not written", e.0.lines().next().unwrap_or("").to_string()),
                Ok(s) => match super::validate(&s.text) {
                    Ok(()) => ("valid", format!("{} lines", s.text.lines().count())),
                    Err(e) => ("refused", e.lines().filter(|l| l.trim_start().starts_with('=') || l.starts_with("error")).collect::<Vec<_>>().join(" ")),
                },
            };
            *tally.entry(format!("{fit} {outcome}")).or_default() += 1;
            rows.push(format!("{outcome:<12} {fit:<10} {:<36} {file:<28} {why}", f.name));
        }
    }
    let out = format!("{}\n\n{tally:#?}\n", rows.join("\n"));
    eprintln!("{out}");
    if let Ok(f) = std::env::var("RERAIL_WGSL_SWEEP") {
        std::fs::write(f, &out).unwrap();
    }
}

/// xorshift64*, as the `gpu` crate's library tests' inputs.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// The library's loads of every width at every address, and of bit fields (`gpu`'s `byte_loads_at_every_address`).
#[test]
fn the_librarys_loads_run_on_webgpu_as_on_the_cpu() {
    let mut rng = Rng(7);
    for (n, w) in [(1u32, 1u32), (9, 13), (63, 33), (1000, 57)] {
        let len = ((n as usize * w as usize + 7 + 64) / 8 + n as usize + 16).next_multiple_of(8);
        let inputs = vec![("args", In::Val(words(&[n, w]))), ("bytes", In::Buf(rng.bytes(len))), ("out", In::Buf(vec![0; n as usize * 48]))];
        same_on_both("library_tests", "t_loads", inputs, [n.div_ceil(64), 1, 1], [64, 1, 1]);
    }
}

/// Stores of halfwords, words and doublewords at unaligned addresses, beside other threads' (`gpu`'s).
#[test]
fn the_librarys_stores_run_on_webgpu_as_on_the_cpu() {
    for k in ["t_stores", "t_word_stores"] {
        let n = 200u32;
        let inputs = vec![("args", In::Val(words(&[n, 0]))), ("bytes", In::Buf(vec![0; n as usize * 32])), ("out", In::Buf(vec![0; n as usize * 32]))];
        same_on_both("library_tests", k, inputs, [n.div_ceil(64), 1, 1], [64, 1, 1]);
    }
}

/// Bit counts, ranks, selects, fields, reversals and 64-bit high products (`gpu`'s `bits_within_words`).
#[test]
fn the_librarys_bits_run_on_webgpu_as_on_the_cpu() {
    let mut rng = Rng(11);
    let n = 4096u32;
    let ws: Vec<u8> = (0..n).flat_map(|k| match k % 6 { 0 => 0, 1 => !0, 2 => 1u64 << (rng.next() % 64), 3 => !0u64 << (rng.next() % 64), _ => rng.next() }.to_le_bytes()).collect();
    let inputs = vec![("args", In::Val(words(&[n, 0]))), ("words", In::Buf(ws)), ("out", In::Buf(vec![0; n as usize * 15 * 8]))];
    same_on_both("library_tests", "t_bits", inputs, [n / 64, 1, 1], [64, 1, 1]);
}

/// The SIMD group's operations (`gpu`'s `simd_group_operations_and_their_references`).
#[test]
fn the_librarys_simd_group_operations_run_on_webgpu_as_on_the_cpu() {
    let mut rng = Rng(17);
    let n = 32 * 16u32;
    let vals: Vec<u32> = (0..n).map(|k| if k % 5 == 0 { 0 } else { rng.next() as u32 % 1000 }).collect();
    let inputs = vec![("args", In::Val(words(&[n, 0]))), ("in", In::Buf(words(&vals))), ("out", In::Buf(vec![0; n as usize * 18 * 4]))];
    same_on_both("library_tests", "t_simd", inputs, [n / 128, 1, 1], [128, 1, 1]);
}

/// A group's sums and scans through threadgroup memory (`gpu`'s `threadgroup_sums_and_scans`).
#[test]
fn the_librarys_group_operations_run_on_webgpu_as_on_the_cpu() {
    let mut rng = Rng(19);
    for lsz in [32u32, 64, 256] {
        let n = lsz * 5;
        let vals: Vec<u32> = (0..n).map(|_| rng.next() as u32 % 5000).collect();
        let inputs = vec![("args", In::Val(words(&[n, 0]))), ("in", In::Buf(words(&vals))), ("out", In::Buf(vec![0; n as usize * 12]))];
        same_on_both("library_tests", "t_group", inputs, [5, 1, 1], [lsz, 1, 1]);
    }
}

/// A kernel's WGSL, printed (`RERAIL_WGSL_FILE`: `library_tests` or an explorer file; `RERAIL_WGSL_KERNEL`).
#[test]
#[ignore]
fn print_a_kernels_wgsl() {
    let (file, name) = (std::env::var("RERAIL_WGSL_FILE").unwrap(), std::env::var("RERAIL_WGSL_KERNEL").unwrap());
    let text = if file == "library_tests" { library() } else { explorer(&file) };
    let p = program(&file, &text);
    let (k, vk) = kernel(&p, &name);
    println!("{}", wgsl::write(&p, k, &vk, 0).unwrap_or_else(|e| panic!("{}", e.0)).text);
}
