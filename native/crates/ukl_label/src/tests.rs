//! The label passes' parents in the engine's kernel Rust, timed.

/// The label passes' parents as rerail-ukl-vec's Rust do not grow slower (decision 0567 step 3): the thread's
/// instructions a node, the fewest of 5 runs, at most a tenth over what it took when its lowering was last made
/// faster (2026-11-28: 88.0, 102.4, 99.7, a phase keeping only the locals it writes and `up` a bit's entries side by
/// side; 2026-11-23: 98.1, 117.3, 103.3; the CPU device's c++ of the same UKL took 111.7, 157.0, 118.7), and
/// under the host's read of each node's parent (`parent::scalar`). A lowering that makes it faster lowers these.
/// Where the thread's counter is not read (`counts::instructions`), only its parents are checked.
#[test]
fn the_label_passes_parents_take_no_more_instructions() {
    let lang = crate::parent::json_lang();
    for (kind, most) in [("records", 96.8), ("numbers", 112.6), ("random", 109.7)] {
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
        let d = crate::parent::json_doc(&lang, kind, text.as_bytes());
        let b = crate::label::Batch::new(&[&d]);
        let n = f64::from(d.nodes());
        for (name, k) in crate::kernels() {
            eprintln!("{kind}: {name} ...");
            let got = unsafe { crate::label::run_parents(k, &b) };
            assert!(got[0] == crate::parent::scalar(&d), "{kind}: {name}: not the host's parents");
            let t0 = std::time::Instant::now();
            let iters = 20usize;
            for _ in 0..iters {
                std::hint::black_box(unsafe { crate::label::run_parents(k, &b) });
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0 / iters as f64;
            let t1 = std::time::Instant::now();
            for _ in 0..iters {
                std::hint::black_box(crate::parent::scalar(&d));
            }
            let host_ms = t1.elapsed().as_secs_f64() * 1000.0 / iters as f64;
            eprintln!("BENCH [ukl_label A4] {kind:8} {name:12}: {:.3} ms ({:.1} Mnodes/s) vs host {:.3} ms ({:.2}x)", ms, n / (ms * 1000.0), host_ms, host_ms / ms);
            let Some(rust) = crate::counts::fewest(5, || drop(std::hint::black_box(unsafe { crate::label::run_parents(k, &b) }))) else {
                continue;
            };
            let host = crate::counts::fewest(5, || drop(std::hint::black_box(crate::parent::scalar(&d)))).unwrap_or(u64::MAX);
            let (rust, host) = (rust as f64 / n, host as f64 / n);
            // The bounds are NEON's (an M3's); another target's kernel is held under the host's read.
            let most = if cfg!(target_arch = "aarch64") { most } else { f64::INFINITY };
            eprintln!("{kind}: {name}: {rust:.1} instructions a node (at most {most}; the host read's {host:.1})");
            assert!(rust <= most && rust < host, "{kind}: {name}: {rust:.1} instructions a node (at most {most}, and under the host read's {host:.1})");
        }
    }
}
