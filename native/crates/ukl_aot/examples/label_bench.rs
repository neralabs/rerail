//! The label passes' `label_parents` (the engine's batch parents, decision 0475) over one format 16 document: its Rust
//! from rerail-ukl-vec at 8 lanes called directly (`rust`), and the engine's CPU device's run of the same UKL (`cpu`,
//! with `RERAIL_GPU=cpu`): that Rust, which the device runs for this source (`rerail_ukl_rust::kernels`), or with
//! `RERAIL_CPU_RUST=0` its compiler's c++ build (a thread a group's thread). Each runs `LABEL_RUNS` times (20),
//! checked against the host's parents; `LABEL_ONLY=none` runs neither (the setup, to subtract from `/usr/bin/time
//! -l`'s instructions).
//!
//! `RERAIL_GPU=cpu LABEL_ONLY=rust cargo run -p rerail-ukl-aot --profile profiling --example label_bench [records|numbers|random] [SIZE]`

use rerail_ukl_aot::label::{self, Batch};
use rerail_ukl_aot::parent::{self, Doc};

fn runs() -> usize {
    std::env::var("LABEL_RUNS").ok().and_then(|r| r.parse().ok()).unwrap_or(20)
}

fn text(kind: &str, size: u32) -> String {
    match kind {
        "numbers" => format!("[{}]", (0..size).map(|k| k.to_string()).collect::<Vec<_>>().join(",")),
        "random" => {
            let mut g = parent::Gen::new(size.into());
            let mut s = String::from("[");
            for k in 0..size / 64 {
                if k > 0 {
                    s.push(',');
                }
                g.value(&mut s, 6, 6);
            }
            s.push(']');
            s
        }
        _ => parent::records(size),
    }
}

fn parents_kernel() -> (&'static str, rerail_ukl_rust::Kernel) {
    #[cfg(target_arch = "aarch64")]
    {
        #[cfg(target_os = "linux")]
        if rerail_ukl_lanes::sve2::available() {
            return ("label_parents_sve2_w8", rerail_ukl_rust::label_parents_sve2_w8::label_parents_w8);
        }
        return ("label_parents_w8", rerail_ukl_rust::label_parents_w8::label_parents_w8);
    }
    #[cfg(target_arch = "x86_64")]
    {
        if rerail_ukl_lanes::x86::avx512() && std::env::var_os("LABEL_AVX2").is_none() {
            return ("label_parents_avx512_w16", rerail_ukl_rust::label_parents_avx512_w16::label_parents_w16);
        }
        return ("label_parents_avx2_w8", rerail_ukl_rust::label_parents_avx2_w8::label_parents_w8);
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        ("label_parents_wasm_w8", rerail_ukl_rust::label_parents_wasm_w8::label_parents_w8)
    }
}

fn leaves_kernel() -> (&'static str, rerail_ukl_rust::Kernel) {
    #[cfg(target_arch = "aarch64")]
    {
        #[cfg(target_os = "linux")]
        if rerail_ukl_lanes::sve2::available() {
            return ("label_leaves_sve2_w8", rerail_ukl_rust::label_leaves_sve2_w8::label_leaves_w8);
        }
        return ("label_leaves_w8", rerail_ukl_rust::label_leaves_w8::label_leaves_w8);
    }
    #[cfg(target_arch = "x86_64")]
    {
        if rerail_ukl_lanes::x86::avx512() && std::env::var_os("LABEL_AVX2").is_none() {
            return ("label_leaves_avx512_w16", rerail_ukl_rust::label_leaves_avx512_w16::label_leaves_w16);
        }
        return ("label_leaves_avx2_w8", rerail_ukl_rust::label_leaves_avx2_w8::label_leaves_w8);
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        ("label_leaves_wasm_w8", rerail_ukl_rust::label_leaves_wasm_w8::label_leaves_w8)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let kind = a.first().map_or("records", String::as_str).to_owned();
    let size: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let only = std::env::var("LABEL_ONLY").unwrap_or_else(|_| "rust".into());
    let lang = parent::json_lang();
    let d: Doc = parent::json_doc(&lang, &kind, text(&kind, size).as_bytes());
    let want = parent::scalar(&d);
    println!("{kind}: {} nodes", d.nodes());
    let b = Batch::new(&[&d]);
    if std::env::var("LABEL_KERNEL").is_ok_and(|k| k == "leaves") {
        leaves(&only, &d, &b);
        return;
    }
    let run_rust = || {
        let (kname, kfn) = parents_kernel();
        let n = runs();
        let got0 = unsafe { label::run_parents(kfn, &b) };
        assert!(got0[0] == want, "rust: not the host's parents");
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            let got = unsafe { label::run_parents(kfn, &b) };
            std::hint::black_box(got);
        }
        let dt = t0.elapsed().as_secs_f64();
        let mps = (d.nodes() as f64 * n as f64) / dt / 1e6;
        println!("{kname}: {mps:.1} Mnodes/s ({n} runs in {dt:.3}s)");
        mps
    };
    let run_cpu = || {
        use rerail_gpu::kernels::{buffer_of, launch, program_with, read};
        let shared = rerail_gpu::shared::get().expect("a device");
        let p = program_with("label_passes_jit", &format!("{}\n// jit bench\n", label::source()), &[("UKL_CONSTANT_0", "16")]).unwrap_or_else(|e| panic!("label_passes: {e}"));
        let k = p.function("label_parents").unwrap();
        let words = b.words();
        let shape = label::Shape { recursive: words, file_count: 1, ..label::Shape::default() };
        // SAFETY: the views and the shape are plain u32s.
        let (views, shape) = unsafe {
            (std::slice::from_raw_parts(b.views.as_ptr().cast::<u32>(), size_of_val(&b.views[..]) / 4), std::slice::from_raw_parts((&raw const shape).cast::<u8>(), size_of::<label::Shape>()))
        };
        let (vb, cb, pb, row) = (buffer_of(views).unwrap(), buffer_of(b.bytes()).unwrap(), buffer_of(&vec![0u32; 32 * words as usize]).unwrap(), buffer_of(&b.row).unwrap());
        let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
        let dispatch = |q: &rerail_gpu::device::ComputeQueue| {
            let mut l = launch(q, k).buffer("docs", &vb).buffer("parents", &pb).bytes("shape", shape);
            for s in 0..label::SLOTS {
                l = l.buffer(&format!("blk{s}"), &cb);
            }
            l.buffer("blkd", &row).run(&[u64::from(words.div_ceil(label::GROUP))], &[u64::from(label::GROUP)]).unwrap();
        };
        // Warmup + parity check (also excludes JIT compile time from timed loop).
        dispatch(&q);
        q.flush().await_().unwrap();
        let got = read::<u32>(&pb, d.nodes() as usize);
        assert!(got == want, "cpu: not the host's parents");
        let n = runs();
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            dispatch(&q);
            q.flush().await_().unwrap();
        }
        let dt = t0.elapsed().as_secs_f64();
        let mps = (d.nodes() as f64 * n as f64) / dt / 1e6;
        println!("label_parents_jit: {mps:.1} Mnodes/s ({n} runs in {dt:.3}s)");
        mps
    };
    match only.as_str() {
        "rust" => { run_rust(); }
        "cpu" | "jit" => { run_cpu(); }
        "both" => {
            let aot = run_rust();
            let jit = run_cpu();
            println!("jit/aot ratio: {:.2}x ({:.1}%)", jit / aot, 100.0 * jit / aot);
        }
        _ => {}
    }
}

/// `LABEL_KERNEL=leaves`: `label_leaves` (the tests `label::leaf_tests`) instead, the device's run the c++ build
/// whatever `RERAIL_CPU_RUST` (a text the Rust was not written from), checked against the Rust's.
#[cfg(not(target_arch = "aarch64"))]
fn leaves(_only: &str, _d: &Doc, _b: &Batch) {
    panic!("label_leaves_w8 is aarch64 only");
}

#[cfg(target_arch = "aarch64")]
fn leaves(only: &str, d: &Doc, b: &Batch) {
    // `LABEL_TESTS=codes`: the tests of a node's code alone (kind, class, field, flags); `walks`: those that walk the
    // tape (18, 19, 21, 22); a number: that test alone.
    let mut tests = label::leaf_tests();
    match std::env::var("LABEL_TESTS").as_deref() {
        Ok("codes") => tests.retain(|t| t & 255 <= 4),
        Ok("walks") => tests.retain(|t| t & 255 > 4),
        Ok(op) if op.parse::<u32>().is_ok() => tests.retain(|t| t & 255 == op.parse::<u32>().unwrap()),
        _ => {}
    }
    let (kname, kfn) = leaves_kernel();
    let want = unsafe { label::run_leaves(kfn, b, &tests) };
    let run_rust = || {
        let n = runs();
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            let got = unsafe { label::run_leaves(kfn, b, &tests) };
            std::hint::black_box(got);
        }
        let dt = t0.elapsed().as_secs_f64();
        let mps = (d.nodes() as f64 * n as f64) / dt / 1e6;
        println!("{kname}: {mps:.1} Mnodes/s ({n} runs in {dt:.3}s)");
        mps
    };
    let run_cpu = || {
        use rerail_gpu::kernels::{buffer_of, launch, program_with, read};
        let shared = rerail_gpu::shared::get().expect("a device");
        let p = program_with("label_passes_cpp", &format!("{}\n// The compiler's build.\n", label::source()), &[("UKL_CONSTANT_0", "16")]).unwrap_or_else(|e| panic!("label_passes: {e}"));
        let k = p.function("label_leaves").unwrap();
        let words = b.words();
        let shape = label::Shape { recursive: words, file_count: 1, target_count: tests.len() as u32, ..label::Shape::default() };
        // SAFETY: the views and the shape are plain u32s.
        let (views, shape) = unsafe {
            (std::slice::from_raw_parts(b.views.as_ptr().cast::<u32>(), size_of_val(&b.views[..]) / 4), std::slice::from_raw_parts((&raw const shape).cast::<u8>(), size_of::<label::Shape>()))
        };
        let (vb, tb, cb, lb, row) = (buffer_of(views).unwrap(), buffer_of(&tests).unwrap(), buffer_of(b.bytes()).unwrap(), buffer_of(&vec![0u32; want.len()]).unwrap(), buffer_of(&b.row).unwrap());
        let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
        let dispatch = |q: &rerail_gpu::device::ComputeQueue| {
            let mut l = launch(q, k).buffer("docs", &vb).buffer("tests", &tb).buffer("leaves", &lb).bytes("shape", shape);
            for s in 0..label::SLOTS {
                l = l.buffer(&format!("blk{s}"), &cb);
            }
            l.buffer("blkd", &row).run(&[u64::from(words.div_ceil(label::GROUP))], &[u64::from(label::GROUP)]).unwrap();
        };
        // Warmup + parity check (excludes JIT compile time from timed loop).
        dispatch(&q);
        q.flush().await_().unwrap();
        assert!(read::<u32>(&lb, want.len()) == want, "cpu: not the Rust's leaves");
        let n = runs();
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            dispatch(&q);
            q.flush().await_().unwrap();
        }
        let dt = t0.elapsed().as_secs_f64();
        let mps = (d.nodes() as f64 * n as f64) / dt / 1e6;
        println!("label_leaves_jit: {mps:.1} Mnodes/s ({n} runs in {dt:.3}s)");
        mps
    };
    match only {
        "rust" => { run_rust(); }
        "cpu" | "jit" => { run_cpu(); }
        "both" => {
            let aot = run_rust();
            let jit = run_cpu();
            println!("jit/aot ratio: {:.2}x ({:.1}%)", jit / aot, 100.0 * jit / aot);
        }
        _ => {}
    }
}
