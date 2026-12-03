//! The label passes' parents on each of the CPU's paths, beside each other: rerail-ukl-vec's Rust (the AOT path, the
//! processor's kernels of `crate::kernels`) and its SSA compiled by Cranelift (the JIT, `Exec::Ssa`) at each width,
//! over the gate's documents, in the thread's instructions a node and nanoseconds. Each run's parents are the host's.
//!
//! Not a gate: it measures (`cargo nextest run -p rerail-ukl-label --run-ignored only --no-capture paths`).

use rerail_ukl_vec::run::{Arg, Exec, Launch};

/// The gate's three documents, by name.
fn docs(lang: &rerail_tape_format::f16::Lang) -> Vec<(&'static str, crate::parent::Doc)> {
    ["records", "numbers", "random"]
        .into_iter()
        .map(|kind| {
            let text = match kind {
                "numbers" => format!("[{}]", (0..100_000).map(|k| k.to_string()).collect::<Vec<_>>().join(",")),
                "random" => {
                    let mut g = crate::parent::Gen::new(100_000);
                    let mut s = String::from("[");
                    for k in 0..100_000 / 64 {
                        if k > 0 {
                            s.push(',');
                        }
                        g.value(&mut s, 6, 6);
                    }
                    s.push(']');
                    s
                }
                _ => crate::parent::records(3000),
            };
            (kind, crate::parent::json_doc(lang, kind, text.as_bytes()))
        })
        .collect()
}

/// The label passes' program, as rerail-ukl-vec's tests lower it (the format a define, `UKL_CONSTANT_0`).
fn program() -> (rerail_ukl_vec::lower::Program, rerail_ukl_vec::vector::Kernel) {
    let text = format!("#define UKL_CONSTANT_0 16\n{}", crate::label::source());
    let src = rerail_ukl_vec::source("/<kernels>/label_passes.uglykl", &text, &[]).unwrap();
    let tape = rerail_ukl_vec::c_tape(&src).unwrap();
    let p = rerail_ukl_vec::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("{e}"));
    let k = rerail_ukl_vec::vector::vectorize(&p, p.kernel("label_parents").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    (p, k)
}

/// `label_parents` by the JIT over `b`, as `label::run_parents` runs the Rust: each file's parents.
fn jit_parents(p: &rerail_ukl_vec::lower::Program, k: &rerail_ukl_vec::vector::Kernel, b: &crate::label::Batch) -> Vec<Vec<u32>> {
    ran(p, k, b, Exec::Ssa)
}

/// `label_parents` over `b` by executor `exec` (the interpreter, or the compiled SSA).
fn ran(p: &rerail_ukl_vec::lower::Program, k: &rerail_ukl_vec::vector::Kernel, b: &crate::label::Batch, exec: Exec) -> Vec<Vec<u32>> {
    let words = b.words();
    let shape = crate::label::Shape { recursive: words, file_count: b.views.len() as u32, ..Default::default() };
    let mut parents = vec![0u32; 32 * words as usize];
    let at = |x: *const u8| Arg::Bytes((x as u64).to_le_bytes().to_vec());
    // SAFETY: the struct's bytes, as the launch copies them.
    let shape_bytes = unsafe { std::slice::from_raw_parts((&raw const shape).cast::<u8>(), size_of::<crate::label::Shape>()) }.to_vec();
    let mut args = vec![at(b.views.as_ptr().cast()), at(parents.as_mut_ptr().cast()), Arg::Bytes(shape_bytes)];
    args.extend((0..crate::label::SLOTS).map(|_| at(b.bytes().as_ptr())));
    args.extend([at(b.row.as_ptr().cast()), Arg::Bytes(vec![0; 8]), Arg::Bytes(vec![0; 4])]);
    let launch = Launch { grid: [words.div_ceil(crate::label::GROUP), 1, 1], block: [crate::label::GROUP, 1, 1], local: 0, resident: 1, exec };
    rerail_ukl_vec::run::run(p, k, &args, launch).unwrap_or_else(|e| panic!("{}", e.0));
    (0..b.views.len()).map(|f| {
        let at = 32 * b.region(f) as usize;
        parents[at..at + b.views[f].nodes as usize].to_vec()
    }).collect()
}

/// A development profile (`RERAIL_PATHS_PROFILE=FILE`) elsewhere: the same runs, for a profiler outside the process
/// (xctrace's on macOS); each one's time to standard error.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
mod sampler {
    pub fn profile(_file: &str, label: &str, f: impl FnOnce()) {
        let t = std::time::Instant::now();
        f();
        eprintln!("PROFILED {label}: {:.3} s", t.elapsed().as_secs_f64());
    }
}

/// A development profile (`RERAIL_PATHS_PROFILE=FILE`, Linux on x86-64): the program counters a `SIGPROF` timer
/// interrupts, appended to FILE as `label pc` lines, with the process's maps after them.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod sampler {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    const N: usize = 1 << 20;
    static PCS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static AT: AtomicUsize = AtomicUsize::new(0);
    #[repr(C)]
    struct SigAction {
        handler: usize,
        mask: [u64; 16],
        flags: i32,
        restorer: usize,
    }
    #[repr(C)]
    struct Timer {
        interval: [i64; 2],
        value: [i64; 2],
    }
    unsafe extern "C" {
        fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
        fn setitimer(which: i32, new: *const Timer, old: *mut Timer) -> i32;
        fn getrusage(who: i32, usage: *mut [i64; 18]) -> i32;
    }
    /// The thread's user and system seconds, and its minor and major page faults.
    fn usage() -> (f64, f64, i64, i64) {
        let mut u = [0i64; 18];
        unsafe { getrusage(1, &mut u) };
        (u[0] as f64 + u[1] as f64 * 1e-6, u[2] as f64 + u[3] as f64 * 1e-6, u[8], u[9])
    }
    extern "C" fn on_prof(_: i32, _: *mut u8, uc: *mut u8) {
        // `ucontext_t`'s `uc_mcontext.gregs[REG_RIP]`: 40 bytes in, the 17th register.
        let pc = unsafe { *(uc.add(40 + 16 * 8) as *const u64) };
        // `REG_RSP`: the word at the stack's top (a return address at a function's first instruction).
        let top = unsafe { *(*(uc.add(40 + 15 * 8) as *const *const u64)) };
        let at = AT.fetch_add(2, Ordering::Relaxed);
        if at + 1 < N {
            PCS[at].store(pc, Ordering::Relaxed);
            PCS[at + 1].store(top, Ordering::Relaxed);
        }
    }
    /// `f`'s samples, every 50 us of the process's CPU, under `label`.
    pub fn profile(file: &str, label: &str, f: impl FnOnce()) {
        let a = SigAction { handler: on_prof as usize, mask: [0; 16], flags: 4 | 0x1000_0000, restorer: 0 };
        unsafe { sigaction(27, &a, std::ptr::null_mut()) };
        AT.store(0, Ordering::Relaxed);
        let t = Timer { interval: [0, 50], value: [0, 50] };
        unsafe { setitimer(2, &t, std::ptr::null_mut()) };
        let u0 = usage();
        f();
        let u1 = usage();
        eprintln!("USAGE {label}: user {:.3} s, system {:.3} s, minor faults {}, major {}", u1.0 - u0.0, u1.1 - u0.1, u1.2 - u0.2, u1.3 - u0.3);
        let off = Timer { interval: [0, 0], value: [0, 0] };
        unsafe { setitimer(2, &off, std::ptr::null_mut()) };
        let n = AT.load(Ordering::Relaxed).min(N);
        let mut out = String::new();
        for pc in PCS[..n].chunks(2) {
            out.push_str(&format!("{label} {:x} {:x}\n", pc[0].load(Ordering::Relaxed), pc[1].load(Ordering::Relaxed)));
        }
        for l in std::fs::read_to_string("/proc/self/maps").unwrap_or_default().lines() {
            out.push_str(&format!("MAP {l}\n"));
        }
        use std::io::Write;
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(file).and_then(|mut fh| fh.write_all(out.as_bytes()));
    }
}

#[test]
#[ignore = "a measurement, not a gate"]
fn the_label_parents_on_each_cpu_path() {
    let lang = crate::parent::json_lang();
    let (p, k) = program();
    // `RERAIL_PATHS_INLINE`: every call inlined (`noinline` too), as the AOT's Rust inlines each.
    // `RERAIL_PATHS_INLINE=NAMES`: the functions it names (comma-separated) inlined, `noinline` or not.
    let inline = std::env::var("RERAIL_PATHS_INLINE").unwrap_or_default();
    let inlined = |id: u32| inline.split(',').any(|n| n == p.funcs[id as usize].name);
    let ssa = rerail_ukl_vec::ssa::build(&k.tape, p.data(), &|id| if id == u32::MAX { k.name.clone() } else { p.funcs[id as usize].name.clone() }, &|id| !inlined(id) && p.funcs[id as usize].called).unwrap_or_else(|e| panic!("{e}"));
    // `RERAIL_PATHS_SSA=FILE`: the SSA's listing.
    if let Ok(f) = std::env::var("RERAIL_PATHS_SSA") {
        std::fs::write(f, ssa.listing()).unwrap();
    }
    eprintln!("the SSA's functions: {}", ssa.funcs.iter().map(|f| format!("{} ({} values)", f.name, f.insts.len())).collect::<Vec<_>>().join(", "));
    let (ps, files) = (rerail_ukl_vec::pressure::of(&ssa), rerail_ukl_vec::pressure::Files::host());
    let chosen = rerail_ukl_vec::pressure::width(&ps, files);
    let model: Vec<String> = rerail_ukl_vec::pressure::WIDTHS.iter().enumerate().map(|(j, w)| format!("w{w} {:.1}", rerail_ukl_vec::pressure::lane_cost(&ps, j, files))).collect();
    eprintln!("the JIT's chosen width: {chosen} (its model's cycles a lane: {})", model.join(", "));
    let (whole, each) = rerail_ukl_vec::pressure::block_bound(&ps, files);
    eprintln!("widths of their own: the whole kernel at its best width {whole:.0}, each block at its own {each:.0} ({:.1}% less)", 100.0 * (1.0 - each / whole));
    // The kernel compiled at each width: a kernel of its own each, its compiled code set.
    // `RERAIL_PATHS_W`: one width alone (a crash at one ends the process, not the others' runs).
    let only: Option<u32> = std::env::var("RERAIL_PATHS_W").ok().and_then(|w| w.parse().ok());
    let widths: Vec<(u32, rerail_ukl_vec::vector::Kernel)> = [4u32, 8, 16, 32]
        .into_iter()
        .filter(|w| only.is_none_or(|o| o == *w))
        .map(|w| {
            let t = std::time::Instant::now();
            let (c, _) = rerail_ukl_vec::cl::compile(&ssa, &k.name, w, &rerail_ukl_vec::exec::places()).unwrap_or_else(|e| panic!("w{w}: {}", e.0));
            eprintln!("w{w}: compiled in {:.2} s", t.elapsed().as_secs_f64());
            let kk = rerail_ukl_vec::vector::Kernel::from_bytes(&k.to_bytes()).unwrap();
            let _ = kk.cl.set(Ok(c));
            (w, kk)
        })
        .collect();
    // A small document first, by the interpreter (which checks the launch) and by the JIT at each width.
    let small = crate::parent::json_doc(&lang, "small", br#"[1,[2,3],{"a":4,"b":[5,{"c":6}]},"x"]"#);
    let sb = crate::label::Batch::new(&[&small]);
    let want = crate::parent::scalar(&small);
    assert!(ran(&p, &k, &sb, Exec::Interpret)[0] == want, "small: the interpreter's parents are not the host's");
    eprintln!("small: the interpreter's parents are the host's");
    eprintln!("small: the host's {want:?}");
    let mut wrong = Vec::new();
    for (w, kk) in &widths {
        let got = jit_parents(&p, kk, &sb);
        eprintln!("small: the JIT at w{w}: {:?}{}", got[0], if got[0] == want { " (the host's)" } else { "" });
        if got[0] != want {
            wrong.push(*w);
        }
    }
    assert!(wrong.is_empty(), "small: the JIT at {wrong:?}: not the host's parents");
    for (kind, d) in docs(&lang) {
        let b = crate::label::Batch::new(&[&d]);
        let want = crate::parent::scalar(&d);
        let n = f64::from(d.nodes());
        let per = |c: Option<u64>| c.map_or("-".to_string(), |c| format!("{:.1}", c as f64 / n));
        let host = crate::counts::fewest(5, || drop(std::hint::black_box(crate::parent::scalar(&d))));
        let mut row = format!("{kind}: host {}", per(host));
        for (name, k) in crate::kernels() {
            assert!(unsafe { crate::label::run_parents(k, &b) }[0] == want, "{kind}: {name}: not the host's parents");
            let c = crate::counts::fewest(5, || drop(std::hint::black_box(unsafe { crate::label::run_parents(k, &b) })));
            let t = (0..5)
                .map(|_| {
                    let t = std::time::Instant::now();
                    drop(std::hint::black_box(unsafe { crate::label::run_parents(k, &b) }));
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min);
            row.push_str(&format!(" | AOT {name} {} ({:.1} ns a node)", per(c), t * 1e9 / n));
            if let Ok(f) = std::env::var("RERAIL_PATHS_PROFILE") {
                sampler::profile(&f, &format!("aot_{name}_{kind}").replace(' ', "-"), || {
                    for _ in 0..600 {
                        drop(std::hint::black_box(unsafe { crate::label::run_parents(k, &b) }));
                    }
                });
            }
        }
        for (w, kk) in &widths {
            eprintln!("{kind}: the JIT at w{w} ...");
            let got = jit_parents(&p, kk, &b);
            assert!(got[0] == want, "{kind}: the JIT at w{w}: not the host's parents");
            let c = crate::counts::fewest(3, || drop(std::hint::black_box(jit_parents(&p, kk, &b))));
            let t = (0..3)
                .map(|_| {
                    let t = std::time::Instant::now();
                    drop(std::hint::black_box(jit_parents(&p, kk, &b)));
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min);
            row.push_str(&format!(" | JIT w{w}{} {} ({:.1} ns a node)", if *w == chosen { "*" } else { "" }, per(c), t * 1e9 / n));
            eprintln!("PARTS label_{kind} {w} {:.3} {}", t * 1e9 / n, rerail_ukl_vec::pressure::parts_json(&ps, *w, files));
            if let Ok(f) = std::env::var("RERAIL_PATHS_PROFILE") {
                sampler::profile(&f, &format!("jit{w}_{kind}"), || {
                    for _ in 0..200 {
                        drop(std::hint::black_box(jit_parents(&p, kk, &b)));
                    }
                });
            }
        }
        eprintln!("{row}");
    }
}

/// The kernel's WGSL (`rerail_ukl_vec::wgsl`) run by wgpu on the machine's GPU over the three documents: each
/// document's parents as the CPU's interpreter has them. Its documents reach it as its block row and slots, their
/// places offsets in its buffers (no pointer in its memory), so it runs on WebGPU as it is.
#[test]
fn the_label_parents_on_webgpu_as_on_the_cpu() {
    if rerail_ukl_webgpu::gpu().is_err() {
        eprintln!("no WebGPU device: the label parents on WebGPU did not run");
        return;
    }
    let lang = crate::parent::json_lang();
    let (p, k) = program();
    let kid = p.kernel("label_parents").unwrap();
    let shader = rerail_ukl_vec::wgsl::write(&p, kid, &k, 0).unwrap_or_else(|e| panic!("{}", e.0));
    let docs = docs(&lang);
    for (kind, d) in &docs {
        let b = crate::label::Batch::new(&[d]);
        let want = ran(&p, &k, &b, Exec::Interpret);
        let words = b.words();
        let shape = crate::label::Shape { recursive: words, file_count: b.views.len() as u32, ..Default::default() };
        // SAFETY: plain structures' bytes.
        let bytes_of = |x: *const u8, n: usize| unsafe { std::slice::from_raw_parts(x, n) }.to_vec();
        let shape_bytes = bytes_of((&raw const shape).cast(), size_of::<crate::label::Shape>());
        let views = bytes_of(b.views.as_ptr().cast(), size_of_val(b.views.as_slice()));
        let row = bytes_of(b.row.as_ptr().cast(), size_of_val(&b.row));
        use rerail_ukl_vec::wgsl::Arg as W;
        let mut args = vec![W::Buffer, W::Buffer, W::Bytes(&shape_bytes)];
        args.extend((0..crate::label::SLOTS).map(|_| W::Buffer));
        let zeros = [0u8; 8];
        args.extend([W::Buffer, W::Bytes(&zeros), W::Bytes(&zeros[..4])]);
        let arg_words = shader.arguments(&args).unwrap_or_else(|e| panic!("{}", e.0));
        let mut bufs = vec![views, vec![0u8; 4 * 32 * words as usize]];
        bufs.extend((0..crate::label::SLOTS).map(|_| b.bytes().to_vec()));
        bufs.extend([row, vec![0u8; 8]]);
        let t = std::time::Instant::now();
        rerail_ukl_webgpu::run(&shader, &arg_words, &mut bufs, [words.div_ceil(crate::label::GROUP), 1, 1], [crate::label::GROUP, 1, 1]).unwrap_or_else(|e| panic!("{kind}: {e}"));
        eprintln!("{kind}: on {} in {:.1} ms (the first run's pipeline included)", rerail_ukl_webgpu::gpu().unwrap().name, t.elapsed().as_secs_f64() * 1e3);
        let parents: Vec<u32> = bufs[1].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        for (f, w) in want.iter().enumerate() {
            let at = 32 * b.region(f) as usize;
            let got = &parents[at..at + w.len()];
            if let Some(i) = (0..w.len()).find(|&i| got[i] != w[i]) {
                panic!("{kind}: document {f}'s parents differ first at node {i}: CPU {} GPU {} ({} of {} differ)", w[i], got[i], (0..w.len()).filter(|&i| got[i] != w[i]).count(), w.len());
            }
        }
    }
}
