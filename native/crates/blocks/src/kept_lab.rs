//! A lab of the kept writer's puts (`KeptW::put_rows`), beside the product: the shapes a cold run writes (idc_db28n on
//! all): many puts of a few rows, a file's input (1,500 rows of three columns, two of them node ids, kept as given),
//! and a derived relation of 600,000 rows of two columns (sorted on column 0 or not). Each shape's ns a row and a put
//! by part of the put (`Put::ticks`); and a run's own kept puts again (`kept_lab_replay`, `KEPT_REPLAY`: a store's
//! kept files). Run on demand: `relax test rerail-blocks --lib -- --ignored kept_lab`.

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
    #[cfg(unix)]
    {
        // SAFETY: getrusage fills the struct it is given.
        let mut u: libc::rusage = unsafe { core::mem::zeroed() };
        unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
        let t = |v: libc::timeval| v.tv_sec as u64 * 1_000_000_000 + v.tv_usec as u64 * 1000;
        t(u.ru_utime) + t(u.ru_stime)
    }
    #[cfg(not(unix))]
    {
        0
    }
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
        let put = w.put_rows(meta, c, None, order, None).unwrap();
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

/// `Stats::push_chunk` alone over a column a chunk at a time: ascending with runs, random under 2^20, node ids, and
/// hashes.
#[test]
#[ignore]
fn kept_lab_stats() {
    use rerail_delta_core::flat::encode::Stats;
    let n: usize = std::env::var("KEPT_LAB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(1_500_000);
    let mut z = 0x5151_7777u64;
    let cols: [(&str, Vec<i64>); 4] = [
        ("ascending", (0..n).map(|i| (i / 3) as i64 + 5_000_000).collect()),
        ("random", (0..n).map(|_| (xorshift(&mut z) % (1 << 20)) as i64).collect()),
        // Node ids of documents of 1,500 nodes: a document in the high 32 bits (past the narrow path's 2^30).
        ("node ids", (0..n).map(|i| (((i / 1500) as i64 + 1) << 32) | (3 * (i % 1500)) as i64).collect()),
        // Values over 63 bits (frame_image#i's second column: hashes): past the 64-bit residuals' 2^61 bound.
        ("hashes", (0..n).map(|_| (xorshift(&mut z) >> 1) as i64).collect()),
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
                let p = prepare(s, c, n, 2, &spec, None, Order::Set, None, false);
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

/// The kept files under `root` (a store's spaces, each a folder of `.blk` files) and each entry's rows read out
/// (column-major; canonical order, distinct), in the order they record (none: as given; one column: `Set`; more:
/// `Rows`); entries past `max_rows` rows left out.
fn kept_file_puts(root: &str, max_rows: usize) -> (Vec<crate::kept::KeptFacts>, Vec<Replayed>) {
    use crate::kept::{KeptChain, KeptFacts, Newest};
    let mut files = Vec::new();
    for space in std::fs::read_dir(root).unwrap().flatten() {
        for f in std::fs::read_dir(space.path()).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            let Some(tag) = name.strip_suffix(".blk").and_then(|n| n.rsplit('-').next()).and_then(|t| u64::from_str_radix(t, 16).ok()) else { continue };
            if let Ok(k) = KeptFacts::open(&f.path(), tag) {
                files.push(k);
            }
        }
    }
    let mut puts: Vec<Replayed> = Vec::new();
    for k in &files {
        let one = [KeptFacts::over(k.block(), k.tag()).unwrap()];
        for (key, newest) in (KeptChain { files: &one }).newest() {
            let Newest::Kept(kept) = newest else { continue };
            let (n, a) = (kept.rows.len(), kept.rows.arity as usize);
            if n > max_rows {
                continue;
            }
            let mut raw = vec![0i64; n * a];
            let mut i = 0;
            kept.each_row(|r| {
                for (c, &v) in r.iter().enumerate() {
                    raw[c * n + i] = v;
                }
                i += 1;
            });
            let order = match kept.rows.packed.nokey {
                0 => Order::AsGiven,
                1 => Order::Set,
                _ => Order::Rows,
            };
            puts.push((raw, n, a, order, key.rel.to_owned(), None, None));
        }
    }
    (files, puts)
}

/// A put to replay: its columns (column-major), rows, arity, order, relation and levels.
type Replayed = (Vec<i64>, usize, usize, Order, String, Option<Vec<u32>>, Option<crate::order::Laid>);

/// The run's puts as given (`RERAIL_KEPT_CAPTURE`'s files in `dir`, `kept::capture`), in the order put: those of at
/// most `max_rows` rows, of the relations `only` names (comma-separated) where given.
fn captured(dir: &str, max_rows: usize, only: Option<&str>) -> Vec<Replayed> {
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "kc")).collect();
    names.sort();
    let mut puts = Vec::new();
    for path in names {
        let b = std::fs::read(&path).unwrap();
        let word = |i: usize| u64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()) as usize;
        let (n, a, order, has_levels, len) = (word(0), word(1), word(2), word(3) != 0, word(4));
        let rel = String::from_utf8_lossy(&b[40..40 + len]).into_owned();
        if n > max_rows || only.is_some_and(|o| !o.split(',').any(|r| r == rel)) {
            continue;
        }
        let at = 40 + len;
        let raw: Vec<i64> = b[at..at + n * a * 8].as_chunks::<8>().0.iter().map(|c| i64::from_le_bytes(*c)).collect();
        let levels = has_levels.then(|| b[at + n * a * 8..at + n * a * 8 + n * 4].as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect());
        let order = [Order::Column, Order::Set, Order::Declared, Order::Rows, Order::AsGiven][order];
        // The recorded runs after the levels, where the capture holds them (`kept::capture`).
        let mut at = at + n * a * 8 + if has_levels { n * 4 } else { 0 };
        let laid = (at < b.len()).then(|| {
            let mut next = || {
                let v = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
                at += 8;
                v
            };
            let mut l = crate::order::Laid::no_rows();
            for _ in 0..next() {
                let end = next() as u32;
                let hashed: Vec<usize> = (0..next()).map(|_| next()).collect();
                let values: Vec<usize> = (0..next()).map(|_| next()).collect();
                let o = match hashed.split_first() {
                    Some((&first, more)) => crate::order::Order::hashed(first, more, &values),
                    None => crate::order::Order::on(values[0], &values[1..]),
                };
                l.push(end - l.len(), o);
            }
            l
        });
        puts.push((raw, n, a, order, rel, levels, laid));
    }
    puts
}


/// A run's kept puts again, on their real columns: every newest entry of each kept file under `KEPT_REPLAY` (a run's
/// store's `images.facts`, copied aside), read out into columns (untimed), and put again by `put_cols` in the order
/// its rows record (none: as given; one column: `Set`; more: `Rows`). The rows come in order and distinct, so the
/// put's sort is skipped; its planning and placing are the run's. ns a row by part, the relations planned longest,
/// and the puts by size.
#[test]
#[ignore]
fn kept_lab_replay() {
    let Ok(root) = std::env::var("KEPT_REPLAY") else { return };
    // `KEPT_REPLAY_MAX_ROWS`: the puts of at most that many rows alone.
    let max_rows: usize = std::env::var("KEPT_REPLAY_MAX_ROWS").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
    let (files, mut puts) = kept_file_puts(&root, max_rows);
    // `KEPT_REPLAY_CAPTURED=dir`: the run's puts as given instead (`RERAIL_KEPT_CAPTURE`'s files, `kept::capture`),
    // in their own orders, so the sort and the dropping of duplicates are the run's too.
    // `KEPT_REPLAY_REL=a,b`: those relations' puts alone.
    let only = std::env::var("KEPT_REPLAY_REL").ok().filter(|r| !r.is_empty());
    if let Some(cap) = std::env::var("KEPT_REPLAY_CAPTURED").ok().filter(|c| !c.is_empty()) {
        puts = captured(&cap, max_rows, only.as_deref());
    }
    let rows: usize = puts.iter().map(|p| p.1).sum();
    let bytes: usize = puts.iter().map(|p| p.0.len() * 8).sum();
    let dir = std::env::temp_dir().join(format!("rerail-kept-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::mapped::make_folder(&dir).unwrap();
    let mut w = KeptW::create(&dir.join("k.blk"), 1, 2 * bytes + (256 << 20)).unwrap();
    let ident = [7u8; 32];
    let ns = 1e9 / rate();
    let mut parts = [0u64; 5];
    let mut by_rel: std::collections::BTreeMap<String, (usize, usize, [u64; 5])> = Default::default();
    let mut by_size = [(0usize, 0usize, 0u64); 6];
    let mut packed = 0usize;
    // The puts' scratch pages kept from one put to the next, as the run's kept stage keeps them
    // (`scratch::holding`, kept_facts): a settle gives back nothing between puts.
    let (c0, whole, c1) = crate::scratch::holding(|| {
        // `KEPT_REPLAY_PUTS=n`: the puts made n times over (a sampler's run), each time into a new file; the last timed.
        for _ in 1..std::env::var("KEPT_REPLAY_PUTS").ok().and_then(|r| r.parse().ok()).unwrap_or(1usize) {
            let mut again = KeptW::create(&dir.join("again.blk"), 2, 2 * bytes + (256 << 20)).unwrap();
            for (k, (raw, n, a, order, _, levels, laid)) in puts.iter().enumerate() {
                let types = vec![b'i'; *a];
                let meta = Meta { key: FactKey { rel: "replay", ident: &ident, part: k as i64 }, digest: k as u64, reads: &[], types: &types };
                again.put_cols(meta, raw, *n, *a, levels.as_deref(), *order, laid.as_ref()).unwrap();
            }
        }
        for c in &crate::packed::PLAN_COUNTS {
            c.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        let (t0, c0) = (ticks(), thread_counts());
        for (k, (raw, n, a, order, rel, levels, laid)) in puts.iter().enumerate() {
            let types = vec![b'i'; *a];
            let meta = Meta { key: FactKey { rel: "replay", ident: &ident, part: k as i64 }, digest: k as u64, reads: &[], types: &types };
            let put = w.put_cols(meta, raw, *n, *a, levels.as_deref(), *order, laid.as_ref()).unwrap();
            packed += put.bytes;
            let e = by_rel.entry(rel.clone()).or_default();
            (e.0, e.1) = (e.0 + 1, e.1 + n);
            for (j, t) in put.ticks.iter().enumerate() {
                parts[j] += t;
                e.2[j] += t;
            }
            let b = [16, 256, 4096, 65536, 1 << 20].iter().position(|&m| *n < m).unwrap_or(5);
            by_size[b] = (by_size[b].0 + 1, by_size[b].1 + n, by_size[b].2 + put.ticks.iter().sum::<u64>());
        }
        // The small puts held (`kept::BATCH_ROWS`) packed together, as the file's finish packs them: their plan and
        // placing the place part's.
        let t = ticks();
        packed += w.place_small().unwrap();
        parts[4] += ticks() - t;
        eprintln!("  small puts packed together: {:.2} ms", (ticks() - t) as f64 * 1e3 / rate());
        // Timed before the hold's end gives its pages back.
        (c0, ticks() - t0, thread_counts())
    });
    let per = |t: u64, r: usize| t as f64 * ns / r.max(1) as f64;
    eprintln!(
        "kept_lab_replay: {} files, {} puts, {rows} rows | ns a row: range {:.2} distinct {:.2} plan {:.2} place {:.2} whole {:.2} | {:.1} instructions {:.1} cycles a row | {packed} bytes",
        files.len(), puts.len(), per(parts[1], rows), per(parts[2], rows), per(parts[3], rows), per(parts[4], rows), per(whole, rows),
        (c1[0] - c0[0]) as f64 / rows as f64, (c1[1] - c0[1]) as f64 / rows as f64
    );
    let pc: Vec<u64> = crate::packed::PLAN_COUNTS.iter().map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).collect();
    eprintln!("  plan_col: {} columns, {} values; whole pushes {}, under the split {}, sample pushes {}, exact candidate pushes {}; taken split {}, less col 0 {}, less col 0 split {}, whole kept {}; exact lost to whole {} ({} pushes)", pc[0], pc[1], pc[2], pc[3], pc[4], pc[5], pc[6], pc[7], pc[8], pc[9], pc[10], pc[11]);
    for (name, (p, r, t)) in ["<16", "16-255", "256-4K", "4K-64K", "64K-1M", ">=1M"].iter().zip(by_size) {
        eprintln!("  puts of {name:>7} rows: {p:>6} puts {r:>9} rows {:>7.1} ns a row", per(t, r));
    }
    let mut rels: Vec<_> = by_rel.into_iter().collect();
    rels.sort_by_key(|(_, (_, _, t))| std::cmp::Reverse(t[1] + t[2] + t[3] + t[4]));
    for (rel, (p, r, t)) in rels.iter().take(20) {
        eprintln!("  {:>9} rows {p:>5} puts  distinct {:>5.1} plan {:>5.1} place {:>5.1} ns a row  {:>6.1} ms  {rel}", r, per(t[2], *r), per(t[3], *r), per(t[4], *r), (t[1] + t[2] + t[3] + t[4]) as f64 * ns / 1e6);
    }
    // The top relations' biggest put's columns: each one's encoding, its bits and bytes, and its values' range.
    for (rel, _) in rels.iter().take(8) {
        let Some((raw, n, a, order, _, levels, laid)) = puts.iter().filter(|p| &p.4 == rel).max_by_key(|p| p.1) else { continue };
        let spec = crate::relation::Spec { widths: vec![8; *a], sort: (*a > 0).then_some(0), indexes: Vec::new(), min_log: 0 };
        let stats = crate::scratch::with(|s| {
            let p = crate::packed::prepare(s, raw, *n, *a, &spec, levels.as_deref(), *order, laid.as_ref(), false);
            let block = crate::alloc::host(crate::block::kind::KEPT, p.bytes() + (1 << 20));
            p.place_in(&block).1
        });
        let cols: Vec<String> = stats.cols.iter().enumerate().map(|(c, (tag, bits, b))| {
            let col = &raw[c * n..(c + 1) * n];
            let (lo, hi) = col.iter().fold((i64::MAX, i64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
            let span = 64 - ((hi as i128 - lo as i128) as u64).leading_zeros();
            format!("{tag}/{bits}b {:.2}B span {span}b", *b as f64 / *n as f64)
        }).collect();
        eprintln!("  {rel}: {n} rows: {}", cols.join(", "));
    }
    drop(w);
    let _ = std::fs::remove_dir_all(&dir);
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

/// Spike: a put's rows sorted as one word each. Where a Set or Column put's columns fit 64 bits together (each less
/// its least, column 0 lowest), the words are sorted on column 0's bits alone (stably: a counting pass where its
/// values are dense, else radix digits), keys only, and the columns unpacked from them in order: no ids, no gather.
/// Against the put's own range and distinct ticks (`put_cols`), on the captured puts (`KEPT_REPLAY_CAPTURED`) of at
/// least 4,096 rows; each result checked against a stable sort on column 0.
#[test]
#[ignore]
fn kept_lab_spike_word_sort() {
    let Some(cap) = std::env::var("KEPT_REPLAY_CAPTURED").ok().filter(|c| !c.is_empty()) else { return };
    let puts = captured(&cap, usize::MAX, std::env::var("KEPT_REPLAY_REL").ok().as_deref().filter(|r| !r.is_empty()));
    let ns = 1e9 / rate();
    let dir = std::env::temp_dir().join(format!("rerail-kept-spike-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::mapped::make_folder(&dir).unwrap();
    let mut w = KeptW::create(&dir.join("k.blk"), 1, 1 << 30).unwrap();
    let ident = [7u8; 32];
    let (mut tot_rows, mut tot_old, mut tot_new, mut skipped) = (0usize, 0u64, 0u64, 0usize);
    crate::scratch::holding(|| {
        for (k, (raw, n, a, order, rel, _, laid)) in puts.iter().enumerate() {
            let (n, a) = (*n, *a);
            if n < 4096 || !matches!(order, Order::Set | Order::Column) {
                continue;
            }
            let span = |c: usize| {
                let (lo, hi) = raw[c * n..(c + 1) * n].iter().fold((i64::MAX, i64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
                (lo, 64 - ((hi as i128 - lo as i128) as u64).leading_zeros())
            };
            let total: u32 = (0..a).map(|c| span(c).1).sum();
            if total > 64 {
                skipped += 1;
                continue;
            }
            // The put as it is: range and distinct, the least of three.
            let types = vec![b'i'; a];
            let old = (0..3)
                .map(|r| {
                    let meta = Meta { key: FactKey { rel: "spike", ident: &ident, part: (k * 3 + r) as i64 }, digest: 0, reads: &[], types: &types };
                    let p = w.put_cols(meta, raw, n, a, None, *order, laid.as_ref()).unwrap();
                    p.ticks[1] + p.ticks[2]
                })
                .min()
                .unwrap();
            // The words: buffers made before, as the scratch's held pages are.
            let mut keys = vec![0u64; n];
            let mut tk = vec![0u64; n];
            let mut out = vec![0i64; n * a];
            let mut count = vec![0u32; 1 << 20];
            let mut best = u64::MAX;
            for _ in 0..3 {
                let t0 = ticks();
                let spans: Vec<(i64, u32)> = (0..a).map(span).collect();
                let mut sh = 0;
                let mut shifts = Vec::with_capacity(a);
                for (c, &(lo, b)) in spans.iter().enumerate() {
                    let col = &raw[c * n..(c + 1) * n];
                    if c == 0 {
                        for (k, &x) in keys.iter_mut().zip(col) {
                            *k = (x as i128 - lo as i128) as u64;
                        }
                    } else if b > 0 {
                        for (k, &x) in keys.iter_mut().zip(col) {
                            *k |= ((x as i128 - lo as i128) as u64) << sh;
                        }
                    }
                    shifts.push(sh);
                    sh += b;
                }
                let b0 = spans[0].1;
                let m0 = if b0 >= 64 { u64::MAX } else { (1u64 << b0) - 1 };
                // Sorted on column 0's bits only: already in order, or a counting pass, or radix digits.
                let sorted = keys.windows(2).all(|p| p[0] & m0 <= p[1] & m0);
                if !sorted && b0 <= 20 && (1usize << b0) <= 2 * n {
                    let c = &mut count[..1 << b0];
                    c.fill(0);
                    for &k in &keys {
                        c[(k & m0) as usize] += 1;
                    }
                    let mut s = 0;
                    for x in c.iter_mut() {
                        (*x, s) = (s, s + *x);
                    }
                    for &k in &keys {
                        let to = &mut c[(k & m0) as usize];
                        tk[*to as usize] = k;
                        *to += 1;
                    }
                    std::mem::swap(&mut keys, &mut tk);
                } else if !sorted {
                    let passes = b0.div_ceil(11);
                    let digit = b0.div_ceil(passes);
                    let nb = 1usize << digit;
                    for p in 0..passes {
                        let c = &mut count[..nb];
                        c.fill(0);
                        let sh = p * digit;
                        for &k in &keys {
                            c[(((k & m0) >> sh) as usize) & (nb - 1)] += 1;
                        }
                        let mut s = 0;
                        for x in c.iter_mut() {
                            (*x, s) = (s, s + *x);
                        }
                        for &k in &keys {
                            let to = &mut c[(((k & m0) >> sh) as usize) & (nb - 1)];
                            tk[*to as usize] = k;
                            *to += 1;
                        }
                        std::mem::swap(&mut keys, &mut tk);
                    }
                }
                for (c, (&(lo, b), &sh)) in spans.iter().zip(&shifts).enumerate() {
                    let m = if b >= 64 { u64::MAX } else { (1u64 << b) - 1 };
                    for (o, &k) in out[c * n..(c + 1) * n].iter_mut().zip(&keys) {
                        *o = ((k >> sh) & m) as i64 + lo;
                    }
                }
                best = best.min(ticks() - t0);
            }
            // Checked: a stable sort on column 0.
            let mut ids: Vec<usize> = (0..n).collect();
            ids.sort_by_key(|&i| raw[i]);
            for c in 0..a {
                assert!(ids.iter().enumerate().all(|(r, &i)| out[c * n + r] == raw[c * n + i]), "{rel}: column {c} as a stable sort orders it");
            }
            eprintln!("  {rel:28} {n:>8} rows a={a} {total:>2} bits: range+distinct {:>5.2} ns a row, words {:>5.2}", old as f64 * ns / n as f64, best as f64 * ns / n as f64);
            (tot_rows, tot_old, tot_new) = (tot_rows + n, tot_old + old, tot_new + best);
        }
    });
    eprintln!("kept_lab_spike_word_sort: {tot_rows} rows: range+distinct {:.2} ns a row, words {:.2}; {skipped} puts past 64 bits", tot_old as f64 * ns / tot_rows.max(1) as f64, tot_new as f64 * ns / tot_rows.max(1) as f64);
    drop(w);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Spike: each column's form chosen on the plan's sample alone. Over every kept entry's columns of more than 16 rows
/// as they are placed (the kept files' rows, `KEPT_REPLAY`): the exact whole-form statistics (every value pushed)
/// against the sample's (`plan_col`'s: 256 values each `stride`) and a range fold, which any encoder needs; the bytes
/// of the exact choice against those of the sample's form sized exactly (or `PACK`, from the range, where smaller).
#[test]
#[ignore]
fn kept_lab_spike_sample_choice() {
    use rerail_delta_core::col::{CONST, GROUP, GROUPS, LINE, PACK, RUNS, TAG_NAMES, WIDTH_BITS, bits_for, words};
    use rerail_delta_core::flat::encode::{Scan, Stats};
    let Ok(root) = std::env::var("KEPT_REPLAY") else { return };
    let (_, puts) = kept_file_puts(&root, usize::MAX);
    let ns = 1e9 / rate();
    let words_of = |tag: u32, s: &Scan| -> usize {
        let n = s.n;
        let bits = bits_for((s.hi as i128 - s.lo as i128) as u64);
        let pack = words(n, bits);
        let w = match tag {
            CONST if s.lo == s.hi => 0,
            RUNS => words(s.nruns, bits) + words(s.nruns, bits_for(n as u64)),
            LINE => s.line.0,
            GROUPS => {
                let ng = n.div_ceil(GROUP);
                s.gbits / 64 + 2 + words(ng, bits_for((s.ghi as i128 - s.lo as i128) as u64)) + words(ng, WIDTH_BITS + bits_for(s.gbits as u64))
            }
            _ => pack,
        };
        w.min(pack)
    };
    let (mut values, mut cols, mut differ, mut line_cols) = (0usize, 0usize, 0usize, 0usize);
    let (mut t_full, mut t_samp, mut t_range) = (0u64, 0u64, 0u64);
    let (mut b_exact, mut b_samp) = (0usize, 0usize);
    let mut by_tag = [[0usize; 6]; 6];
    let mut worst: Vec<(f64, usize, String, &str, &str)> = Vec::new();
    for (raw, n, a, _, rel, _, _) in &puts {
        let n = *n;
        if n <= 16 {
            continue;
        }
        for c in 0..*a {
            let col = &raw[c * n..(c + 1) * n];
            let t0 = ticks();
            let mut st = Stats::piece(col[0], col[n - 1], n, None);
            for (k, ch) in col.chunks(256).enumerate() {
                st.push_chunk(k * 256, ch);
            }
            let scan = st.scan(n);
            let t1 = ticks();
            let stride = (n / 4).clamp(2048, 8192) & !(GROUP - 1);
            let (samp, m) = (0..n)
                .step_by(stride)
                .map(|s| {
                    let e = (s + 256).min(n);
                    let mut p = Stats::piece(col[0], col[n - 1], n, (s > 0).then(|| col[s - 1]));
                    p.push_chunk(s, &col[s..e]);
                    (p, e - s)
                })
                .reduce(|(x, a), (y, b)| (x.join(y), a + b))
                .unwrap();
            let tag = samp.choice(m).tag;
            let t2 = ticks();
            let range = std::hint::black_box(col.iter().fold((i64::MAX, i64::MIN), |(l, h), &x| (l.min(x), h.max(x))));
            let t3 = ticks();
            let _ = range;
            let exact = scan.sizes(usize::MAX).pick();
            let (be, bs) = (exact.bytes(), if tag == CONST && scan.lo != scan.hi { words_of(PACK, &scan) * 8 } else { words_of(tag, &scan) * 8 });
            (values, cols) = (values + n, cols + 1);
            (t_full, t_samp, t_range) = (t_full + (t1 - t0), t_samp + (t2 - t1), t_range + (t3 - t2));
            (b_exact, b_samp) = (b_exact + be, b_samp + bs);
            differ += usize::from(tag != exact.tag);
            line_cols += usize::from(tag == LINE);
            by_tag[exact.tag as usize][tag as usize] += 1;
            if bs > be {
                worst.push(((bs - be) as f64, n, rel.clone(), TAG_NAMES[exact.tag as usize], TAG_NAMES[tag as usize]));
            }
        }
    }
    eprintln!(
        "kept_lab_spike_sample_choice: {cols} columns, {values} values | exact statistics {:.3} ns a value; sample {:.3} + range {:.3} = {:.3} | bytes exact {b_exact}, sample's form {b_samp} ({:+.2}%) | {differ} columns' forms differ, {line_cols} sample-chosen LINE (a residual pass more)",
        t_full as f64 * ns / values as f64, t_samp as f64 * ns / values as f64, t_range as f64 * ns / values as f64, (t_samp + t_range) as f64 * ns / values as f64,
        (b_samp as f64 / b_exact as f64 - 1.0) * 100.0
    );
    for (e, row) in by_tag.iter().enumerate() {
        if row.iter().any(|&x| x > 0) {
            eprintln!("  exact {:>6}: sample chose {:?}", TAG_NAMES[e], row.iter().enumerate().filter(|(_, x)| **x > 0).map(|(t, x)| format!("{} {x}", TAG_NAMES[t])).collect::<Vec<_>>());
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (d, n, rel, e, s) in worst.iter().take(12) {
        eprintln!("  +{d:>9} bytes  {n:>8} rows  {e} -> {s}  {rel}");
    }
}
