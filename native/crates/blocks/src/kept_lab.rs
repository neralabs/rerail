//! A lab of the kept writer's puts (`KeptW::put_rows`), beside the product: the shapes a cold run writes (idc_db28n on
//! all): many puts of a few rows, a file's input (1,500 rows of three columns, two of them node ids, kept as given),
//! and a derived relation of 600,000 rows of two columns (sorted on column 0 or not). Each shape's ns a row and a put
//! by part of the put (`Put::ticks`). Run on demand: `relax test rerail-blocks --lib -- --ignored kept_lab`.

use crate::kept::{FactKey, KeptW, Meta};
use crate::packed::{At, Order, RowsIn, ticks};

/// Column-major rows that decode whole by a copy (as a source decoded into the put's scratch).
struct Cols {
    raw: Vec<i64>,
    n: usize,
    a: usize,
}

impl RowsIn for Cols {
    fn n(&self) -> usize {
        self.n
    }
    fn arity(&self) -> usize {
        self.a
    }
    fn get(&self, r: usize, c: usize) -> i64 {
        self.raw[c * self.n + r]
    }
    fn read(&self, c: usize, at: At<'_>, out: &mut [i64]) {
        let col = &self.raw[c * self.n..(c + 1) * self.n];
        match at {
            At::From(r) => out.copy_from_slice(&col[r..r + out.len()]),
            At::Rows(rows) => {
                for (o, &r) in out.iter_mut().zip(rows) {
                    *o = col[r as usize];
                }
            }
        }
    }
    fn decodes_whole(&self) -> bool {
        true
    }
    fn columns_into(&self, out: &mut [i64]) {
        out.copy_from_slice(&self.raw);
    }
}

fn rate() -> f64 {
    #[cfg(target_arch = "aarch64")]
    {
        let f: u64;
        // SAFETY: reads the counter's frequency.
        unsafe { core::arch::asm!("mrs {0}, cntfrq_el0", out(reg) f, options(nomem, nostack, preserves_flags)) };
        f as f64
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let (t0, k0) = (std::time::Instant::now(), ticks());
        while t0.elapsed() < std::time::Duration::from_millis(20) {}
        (ticks() - k0) as f64 / t0.elapsed().as_secs_f64()
    }
}

/// The process's CPU time so far, ns (every thread's: the packer's parallel work included).
fn cpu() -> u64 {
    // SAFETY: getrusage fills the struct it is given.
    let mut u: libc::rusage = unsafe { core::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
    let t = |v: libc::timeval| v.tv_sec as u64 * 1_000_000_000 + v.tv_usec as u64 * 1000;
    t(u.ru_utime) + t(u.ru_stime)
}

/// The process's instructions and cycles so far (every thread's; `proc_pid_rusage`'s `rusage_info_v4`), zeros
/// where the host has no such count.
fn proc_counts() -> [u64; 2] {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut u64) -> i32;
        }
        // `rusage_info_v4`: a 16-byte uuid, then 35 counts; instructions and cycles are the 30th and 31st.
        let mut b = [0u64; 2 + 35];
        // SAFETY: flavor 4 fills a `rusage_info_v4`, 296 bytes, within the buffer.
        unsafe { proc_pid_rusage(std::process::id() as i32, 4, b.as_mut_ptr()) };
        [b[2 + 29], b[2 + 30]]
    }
    #[cfg(not(target_os = "macos"))]
    {
        [0, 0]
    }
}

fn xorshift(z: &mut u64) -> u64 {
    *z ^= *z << 13;
    *z ^= *z >> 7;
    *z ^= *z << 17;
    *z
}

/// `puts` puts of `make(k)`'s rows into one file, each by `put_rows`: their ticks by part, summed.
fn shape(name: &str, puts: usize, order: Order, make: &dyn Fn(usize) -> Cols) {
    // `KEPT_LAB=small,file`: those shapes alone; `KEPT_LAB_REPEAT=n`: each n times (a sampler's run).
    if std::env::var("KEPT_LAB").is_ok_and(|w| !w.split(',').any(|w| name.starts_with(w))) {
        return;
    }
    for _ in 0..std::env::var("KEPT_LAB_REPEAT").ok().and_then(|r| r.parse().ok()).unwrap_or(1usize) {
        shape_once(name, puts, order, make);
    }
}

fn shape_once(name: &str, puts: usize, order: Order, make: &dyn Fn(usize) -> Cols) {
    let dir = std::env::temp_dir().join(format!("rerail-kept-lab-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::mapped::make_folder(&dir).unwrap();
    let inputs: Vec<Cols> = (0..puts).map(make).collect();
    let rows: usize = inputs.iter().map(|c| c.n).sum();
    let bytes: usize = inputs.iter().map(|c| c.raw.len() * 8).sum();
    let mut w = KeptW::create(&dir.join("k.blk"), 1, 2 * bytes + (64 << 20)).unwrap();
    let ident = [7u8; 32];
    let types = vec![b'i'; inputs[0].a];
    let (mut parts, t0, cpu0, pc0) = ([0u64; 5], ticks(), cpu(), proc_counts());
    let mut packed = 0;
    for (k, c) in inputs.iter().enumerate() {
        let meta = Meta { key: FactKey { rel: "lab", ident: &ident, part: k as i64 }, digest: k as u64, reads: &[], types: &types };
        let put = w.put_rows(meta, c, None, order).unwrap();
        for (p, t) in parts.iter_mut().zip(put.ticks) {
            *p += t;
        }
        packed += put.bytes;
    }
    let (whole, cpu_ns, pc1) = (ticks() - t0, cpu() - cpu0, proc_counts());
    let ns = 1e9 / rate();
    let per = |t: u64| t as f64 * ns / rows as f64;
    eprintln!(
        "kept_lab {name:>14}: {puts:>5} puts {rows:>9} rows {:>6.2} B/row | ns a row: decode {:.1} range {:.1} distinct {:.1} plan {:.1} place {:.1} whole {:.1} | {:.0} ns a put | cpu {:.1} ns, {:.1} cycles, {:.1} instructions a row",
        packed as f64 / rows as f64, per(parts[0]), per(parts[1]), per(parts[2]), per(parts[3]), per(parts[4]), per(whole), whole as f64 * ns / puts as f64,
        cpu_ns as f64 / rows as f64,
        (pc1[1] - pc0[1]) as f64 / rows as f64,
        (pc1[0] - pc0[0]) as f64 / rows as f64
    );
    drop(w);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore]
fn kept_lab() {
    // Many puts of a few rows: two columns.
    shape("small", 6000, Order::Set, &|k| {
        let mut z = 0x1234_5678 ^ k as u64;
        let n = 1 + k % 8;
        let raw = (0..2 * n).map(|_| (xorshift(&mut z) % 100_000) as i64).collect();
        Cols { raw, n, a: 2 }
    });
    // A file's input: 1,500 rows; a node id ascending, an atom, a node id of the same document.
    shape("file input", 1000, Order::AsGiven, &|k| {
        let mut z = 0x9e37_79b9 ^ k as u64;
        let (n, doc) = (1500usize, (k as i64 + 1) << 32);
        let mut raw = Vec::with_capacity(3 * n);
        raw.extend((0..n).map(|i| doc | (3 * i) as i64));
        raw.extend((0..n).map(|_| (xorshift(&mut z) % 300_000) as i64));
        raw.extend((0..n).map(|_| doc | (xorshift(&mut z) % 5_000) as i64));
        Cols { raw, n, a: 3 }
    });
    // A derived relation of 600,000 edges, sorted on its source, and not.
    for sorted in [true, false] {
        shape(if sorted { "big sorted" } else { "big unsorted" }, 6, Order::Set, &|k| {
            let mut z = 0x5151_7777 ^ k as u64;
            let n = 600_000usize;
            let mut raw = Vec::with_capacity(2 * n);
            raw.extend((0..n).map(|i| if sorted { (i / 3) as i64 } else { (xorshift(&mut z) % 200_000) as i64 }));
            raw.extend((0..n).map(|i| ((i as u64 * 2_654_435_761) % 1_000_000) as i64));
            Cols { raw, n, a: 2 }
        });
    }
}

/// The radix sort alone on the big unsorted shape's keys (600,000 of 18 bits), and the gather of a column by them.
#[test]
#[ignore]
fn kept_lab_sort() {
    let n: usize = std::env::var("KEPT_LAB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(600_000);
    let mut z = 0x5151_7777u64;
    // Random keys under 2^18, and nearly sorted ones (ascending runs of about 40, as idc_db28n's kept sorts' keys lie).
    let random: Vec<u64> = (0..n).map(|_| xorshift(&mut z) % 200_000).collect();
    // Ascending runs of about `run` keys (1 to 2 * run - 1).
    let mut runs = |run: u64| {
        let mut v: Vec<u64> = Vec::with_capacity(n);
        while v.len() < n {
            let (start, len) = (xorshift(&mut z) % 200_000, 1 + xorshift(&mut z) % (2 * run - 1));
            v.extend((0..len).map(|j| (start + j * 2).min(262_143)).take(n - v.len()));
        }
        v
    };
    let (near, r4, r8, r16) = (runs(40), runs(4), runs(8), runs(16));
    let other: Vec<i64> = (0..n).map(|i| ((i as u64 * 2_654_435_761) % 1_000_000) as i64).collect();
    for (shape, src) in [("random", &random), ("near", &near), ("runs4", &r4), ("runs8", &r8), ("runs16", &r16)] {
        for _ in 0..3 {
            let (mut keys, mut ids): (Vec<u64>, Vec<u32>) = (src.clone(), (0..n as u32).collect());
            let (mut tk, mut ti) = (vec![0u64; n], vec![0u32; n]);
            let (c0, t0) = (proc_counts(), ticks());
            crate::sort::radix_pairs(&mut keys, &mut ids, 18, &mut tk, &mut ti, true);
            let (c1, t1) = (proc_counts(), ticks());
            assert!(keys.windows(2).all(|w| w[0] <= w[1]), "sorted");
            let mut out = vec![0i64; n];
            for (o, &id) in out.iter_mut().zip(&ids) {
                *o = other[id as usize];
            }
            let c2 = proc_counts();
            let per = |a: [u64; 2], b: [u64; 2]| ((b[0] - a[0]) as f64 / n as f64, (b[1] - a[1]) as f64 / n as f64);
            let ((rc, ri), (gc, gi)) = (per(c0, c1), per(c1, c2));
            let rns = (t1 - t0) as f64 * 1e9 / rate() / n as f64;
            eprintln!("kept_lab_sort {shape}: radix {rns:.2} ns a key, {rc:.1} cycles {ri:.1} instructions a key, gather {gc:.1} cycles {gi:.1} instructions a value ({})", out[n / 2]);
        }
    }
}

/// `Stats::push_chunk` alone over a column a chunk at a time: ascending with runs, and random under 2^20.
#[test]
#[ignore]
fn kept_lab_stats() {
    use rerail_delta_core::flat::encode::Stats;
    let n: usize = std::env::var("KEPT_LAB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(1_500_000);
    let mut z = 0x5151_7777u64;
    let cols: [(&str, Vec<i64>); 2] = [
        ("ascending", (0..n).map(|i| (i / 3) as i64 + 5_000_000).collect()),
        ("random", (0..n).map(|_| (xorshift(&mut z) % (1 << 20)) as i64).collect()),
    ];
    let ns = 1e9 / rate();
    for (name, xs) in &cols {
        for _ in 0..3 {
            let t0 = ticks();
            let mut s = Stats::piece(xs[0], xs[n - 1], n, None);
            for (k, c) in xs.chunks(256).enumerate() {
                s.push_chunk(k * 256, c);
            }
            let t1 = ticks();
            eprintln!("kept_lab_stats {name}: {:.2} ns a value ({:?})", (t1 - t0) as f64 * ns / n as f64, s.range());
        }
    }
}

/// A column's encoding chosen (`col::choose_serial`) and written (`col::write_serial`) alone, by shape.
#[test]
#[ignore]
fn kept_lab_write() {
    let n: usize = std::env::var("KEPT_LAB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(600_000);
    let mut z = 0x5151_7777u64;
    let cols: [(&str, Vec<i64>); 4] = [
        ("runs of 3", (0..n).map(|i| (i / 3) as i64).collect()),
        ("random 2^18", (0..n).map(|_| (xorshift(&mut z) % 200_000) as i64).collect()),
        ("random 8", (0..n).map(|_| (xorshift(&mut z) % 8) as i64 * 1000).collect()),
        ("ascending ids", (0..n).map(|i| (5i64 << 32) | (i as i64 * 7 + (xorshift(&mut z) % 5) as i64)).collect()),
    ];
    let ns = 1e9 / rate();
    for (name, xs) in &cols {
        for _ in 0..2 {
            let t0 = ticks();
            let c = crate::col::choose_serial(&xs[..]);
            let t1 = ticks();
            let (mut data, mut runs) = (vec![0u64; c.data_words], vec![0u64; c.runs_words]);
            let dict: Vec<i64> = if c.tag == rerail_delta_core::col::DICT {
                let mut d = xs.clone();
                d.sort_unstable();
                d.dedup();
                d
            } else {
                Vec::new()
            };
            let t2 = ticks();
            crate::col::write_serial(&c, &xs[..], &mut data, &mut runs, &dict);
            let t3 = ticks();
            // Again into the same words (cleared): their pages faulted in already.
            data.fill(0);
            runs.fill(0);
            let t4 = ticks();
            crate::col::write_serial(&c, &xs[..], &mut data, &mut runs, &dict);
            let t5 = ticks();
            let per = |a: u64, b: u64| (b - a) as f64 * ns / n as f64;
            eprintln!("kept_lab_write {name:>14}: tag {} bits {:2}: choose {:.2} ns, write {:.2} ns a value, again {:.2}", c.tag, c.bits, per(t0, t1), per(t2, t3), per(t4, t5));
        }
    }
}

/// A few rows' put by its steps alone, instructions and cycles a put: prepared (`packed::prepare`, `Order::Set`),
/// placed in a block (`place_in`).
#[test]
#[ignore]
fn kept_lab_small() {
    use crate::packed::prepare;
    use crate::relation::Spec;
    let spec = Spec { widths: vec![8; 2], sort: Some(0), indexes: Vec::new(), min_log: 0 };
    let block = crate::block::Block::anon(crate::block::kind::KEPT, 256 << 20);
    let mut z = 0x1234_5678u64;
    let puts: Vec<Vec<i64>> = (0..6000).map(|k| (0..2 * (1 + k % 8)).map(|_| (xorshift(&mut z) % 100_000) as i64).collect()).collect();
    // `KEPT_LAB_REPEAT=n`: n rounds (a sampler's run).
    let rounds = std::env::var("KEPT_LAB_REPEAT").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    for _ in 0..rounds {
        let (mut prep, mut place) = ([0u64; 2], [0u64; 2]);
        for raw in &puts {
            crate::scratch::with(|s| {
                let n = raw.len() / 2;
                let c = s.take::<i64>(2 * n);
                c.copy_from_slice(raw);
                let a = thread_counts();
                let p = prepare(s, c, n, 2, &spec, None, Order::Set, false);
                let b = thread_counts();
                let _ = p.place_in(&block);
                let d = thread_counts();
                for k in 0..2 {
                    prep[k] += b[k] - a[k];
                    place[k] += d[k] - b[k];
                }
            });
        }
        let per = |x: u64| x as f64 / puts.len() as f64;
        eprintln!("kept_lab_small: a put: prepare {:.0} instructions {:.0} cycles, place {:.0} instructions {:.0} cycles", per(prep[0]), per(prep[1]), per(place[0]), per(place[1]));
    }
}

/// This thread's instructions and cycles so far (zeros off macOS).
fn thread_counts() -> [u64; 2] {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn thread_selfcounts(kind: i32, buf: *mut u64, nbytes: usize) -> i32;
        }
        let mut b = [0u64; 2];
        // SAFETY: kind 1 fills two u64s, this thread's instructions and cycles.
        unsafe { thread_selfcounts(1, b.as_mut_ptr(), 16) };
        b
    }
    #[cfg(not(target_os = "macos"))]
    {
        [0, 0]
    }
}
