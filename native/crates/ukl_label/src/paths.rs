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

#[test]
#[ignore = "a measurement, not a gate"]
fn the_label_parents_on_each_cpu_path() {
    let lang = crate::parent::json_lang();
    let (p, k) = program();
    let ssa = rerail_ukl_vec::ssa::build(&k.tape, &|id| if id == u32::MAX { k.name.clone() } else { p.funcs[id as usize].name.clone() }, &|id| p.funcs[id as usize].called).unwrap_or_else(|e| panic!("{e}"));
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
        }
        eprintln!("{row}");
    }
}
