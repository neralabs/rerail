//! A spike of tree construction by a sort on level (decision 0726 §39, §40, against Part 2b): cuDF's
//! `get_tree_representation` and cuJSON's pairing, on UKL's library, over the structural tokens alone, then format
//! 16's cells written from it. Over a token stream shaped as ordinary JSON's (records of fields, small arrays and
//! objects):
//! 1. the bitsets of opens and of structural tokens, and their popcount scans;
//! 2. each structural token's row, level and ordinal's increment;
//! 3. a stable radix sort of them by level, one 8-bit pass (the key's high bits ride along);
//! 4. an inclusive scan in level order of (the max of first children's marks, a segmented sum of the increments): each
//!    open's parent and ordinal, each close's open, a record a rank;
//! 5. each node's cells (`Cursor::node`, `close`): code, link, gap, length, size, checkpoints, side entries.
//!
//! The cells are checked against `clif_w_open` and `clif_w_close`'s, written again on the host; then each stage is timed.

use crate::device::{Buffer, ComputeQueue};
use crate::kernels::{alloc, buffer_of, launch, program, read, Program};
use crate::library::{radix_sort_pairs, scan_exclusive_popcount_u32, Sorted};
use crate::library_tests::Rng;
use crate::Pod;

const KERNELS: &str = include_str!("tree_sort_tests.uglykl");
const TILE: u32 = 16 * 256;
const CLOSE: u32 = u32::MAX;
const Z: usize = 1024;
const K: usize = 8;
const ROOM: usize = 4 * Z + 8 * (Z / K);
const HEAD: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct TreeArgs {
    n: u32,
    tiles: u32,
    flags: u32,
    room: u32,
}
unsafe impl Pod for TreeArgs {}

/// Tokens of about `n` (+1 an open, -1 a close, 0 a leaf), each's start and a leaf's length: a top array of records,
/// each an object of 4-8 scalar fields, an array of 1-5 scalars and an object of 1-4 fields, some of whose values are
/// empty objects. A key is a leaf, its value its next sibling. A gap is 1 to 4 bytes, a leaf 1 to 12, and one in 64 of
/// each 300 or more: escapes.
fn tokens(n: usize) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut rng = Rng(91);
    let mut t = Vec::with_capacity(n + 64);
    t.push(1);
    while t.len() < n {
        t.push(1);
        for _ in 0..4 + rng.below(5) {
            t.extend([0, 0]);
        }
        t.extend([0, 1]);
        for _ in 0..1 + rng.below(5) {
            t.push(0);
        }
        t.push(CLOSE);
        t.extend([0, 1]);
        for _ in 0..1 + rng.below(4) {
            if rng.below(8) == 0 {
                t.extend([0, 1, CLOSE]);
            } else {
                t.extend([0, 0]);
            }
        }
        t.push(CLOSE);
        t.push(CLOSE);
    }
    t.push(CLOSE);
    let (mut start, mut len) = (vec![0u32; t.len()], vec![0u32; t.len()]);
    let mut at = 0u32;
    for (i, &d) in t.iter().enumerate() {
        at += if rng.below(64) == 0 { 300 } else { 1 + rng.below(4) as u32 };
        start[i] = at;
        if d == 0 {
            len[i] = if rng.below(64) == 0 { 400 } else { 1 + rng.below(12) as u32 };
            at += len[i];
        } else {
            at += 1;
        }
    }
    (t, start, len)
}

/// Each node's code and arrays 0 to 2 (`None` where nothing writes them) and checkpoints, by `clif_w_open`'s and
/// `clif_w_close`'s rules: a stack of frames (the node, its children so far, its last child, its start).
struct Cells {
    code: Vec<u8>,
    arrays: [Vec<Option<u64>>; 3],
    checkpoints: Vec<u32>,
}

fn reference(t: &[u32], start: &[u32], len: &[u32]) -> Cells {
    let nodes = t.iter().filter(|&&d| d != CLOSE).count();
    let mut c = Cells { code: vec![0; nodes], arrays: [vec![None; nodes], vec![None; nodes], vec![None; nodes]], checkpoints: vec![0; nodes.div_ceil(K)] };
    let mut stack: Vec<(usize, usize, usize, u32)> = Vec::new();
    let (mut n, mut prev) = (0usize, 0u32);
    for (i, &d) in t.iter().enumerate() {
        if d == CLOSE {
            let (node, _, _, s) = stack.pop().unwrap();
            c.arrays[2][node] = Some((start[i] + 1 - s) as u64);
            if n - node > 1 {
                c.arrays[0][node] = Some(((n - node) as u64) << 1);
            }
            continue;
        }
        if let Some(f) = stack.last_mut() {
            let (p, idx, last) = (f.0, f.1, f.2);
            f.1 += 1;
            f.2 = n;
            if n - 1 != p {
                c.arrays[0][n - 1] = Some(if idx % K == 0 { ((n - p) as u64) << 2 | 3 } else { ((n - last) as u64) << 2 | 1 });
            }
        }
        c.code[n] = if d == 1 { 1 } else { 2 };
        c.arrays[1][n] = Some(if n == 0 { 0 } else { (start[i] - prev) as u64 });
        if n % K == 0 {
            c.checkpoints[n / K] = start[i];
        }
        prev = start[i];
        if d == 1 {
            stack.push((n, 0, usize::MAX, start[i]));
        } else {
            c.arrays[2][n] = Some(len[i] as u64);
        }
        n += 1;
    }
    c
}

/// The buffers: the input, the bitsets and their ranks, the structural rows, the sort's pairs, the tiles' sums, the
/// ranks' records, the tape and the side entries.
struct Bufs {
    delta: Buffer,
    start: Buffer,
    len: Buffer,
    obits: Buffer,
    sbits: Buffer,
    orank: Buffer,
    srank: Buffer,
    sidx: Buffer,
    keys: Buffer,
    rows: Buffer,
    tk: Buffer,
    tv: Buffer,
    sums: Buffer,
    rec: Buffer,
    tape: Buffer,
    kept: Buffer,
    zero: Buffer,
}

struct Sizes {
    n: u32,
    words: u32,
    m: u32,
    blocks: u32,
    // The side entries' room.
    room: u32,
}

fn bits(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes) {
    launch(q, p.function("t3_bits").unwrap()).value("args", &TreeArgs { n: s.n, tiles: s.words, flags: 0, room: 0 }).buffer("delta", &b.delta).buffer("obits", &b.obits).buffer("sbits", &b.sbits).run(&[s.n.div_ceil(256) as u64], &[256]).unwrap();
}

fn ranks(q: &ComputeQueue, b: &Bufs, s: &Sizes) {
    scan_exclusive_popcount_u32(q, &b.obits, &b.orank, s.words).unwrap();
    scan_exclusive_popcount_u32(q, &b.sbits, &b.srank, s.words).unwrap();
}

fn compact(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes) {
    launch(q, p.function("t3_compact").unwrap())
        .value("args", &TreeArgs { n: s.m, tiles: s.words, flags: 0, room: 0 })
        .buffer("obits", &b.obits)
        .buffer("sbits", &b.sbits)
        .buffer("orank", &b.orank)
        .buffer("srank", &b.srank)
        .buffer("sidx", &b.sidx)
        .buffer("keys", &b.keys)
        .run(&[s.words.div_ceil(256) as u64], &[256])
        .unwrap();
    launch(q, p.function("t3_rows").unwrap()).value("args", &TreeArgs { n: s.m, tiles: 0, flags: 0, room: 0 }).buffer("sidx", &b.sidx).buffer("keys", &b.keys).buffer("rows", &b.rows).run(&[s.m.div_ceil(256) as u64], &[256]).unwrap();
}

fn sort(q: &ComputeQueue, b: &Bufs, s: &Sizes) -> Sorted {
    radix_sort_pairs::<u32>(q, &b.keys, &b.rows, &b.tk, &b.tv, s.m, 8).unwrap()
}

fn scan(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes, sorted: Sorted) {
    let a = TreeArgs { n: s.m, tiles: s.m.div_ceil(TILE), flags: 0, room: 0 };
    let (sk, sr) = match sorted {
        Sorted::InPlace => (&b.keys, &b.rows),
        Sorted::InTemp => (&b.tk, &b.tv),
    };
    launch(q, p.function("t3_tile_sums").unwrap()).value("args", &a).buffer("skeys", sk).buffer("srows", sr).buffer("sums", &b.sums).run(&[a.tiles as u64], &[256]).unwrap();
    launch(q, p.function("t3_scan_sums").unwrap()).value("args", &a).buffer("sums", &b.sums).run(&[1], &[1024]).unwrap();
    launch(q, p.function("t3_tiles").unwrap())
        .value("args", &a)
        .buffer("skeys", sk)
        .buffer("srows", sr)
        .buffer("sums", &b.sums)
        .buffer("sbits", &b.sbits)
        .buffer("srank", &b.srank)
        .buffer("rec", &b.rec)
        .run(&[a.tiles as u64], &[256])
        .unwrap();
}

fn cells(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes) {
    cells_with(p, q, b, s, 0)
}

fn cells_with(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes, flags: u32) {
    q.enqueue_copy_between_device_regions(&b.zero, &b.kept, 0, 0, 4);
    launch(q, p.function("t3_cells").unwrap())
        .value("args", &TreeArgs { n: s.n, tiles: s.blocks, flags, room: s.room })
        .buffer("obits", &b.obits)
        .buffer("sbits", &b.sbits)
        .buffer("orank", &b.orank)
        .buffer("srank", &b.srank)
        .buffer("sidx", &b.sidx)
        .buffer("rec", &b.rec)
        .buffer("start", &b.start)
        .buffer("len", &b.len)
        .buffer("tape", &b.tape)
        .buffer("kept", &b.kept)
        .run(&[s.n.div_ceil(256) as u64], &[256])
        .unwrap();
}

fn all(p: &Program, q: &ComputeQueue, b: &Bufs, s: &Sizes) {
    bits(p, q, b, s);
    ranks(q, b, s);
    compact(p, q, b, s);
    let sorted = sort(q, b, s);
    scan(p, q, b, s, sorted);
    cells(p, q, b, s);
}

/// The device's cells equal the host's, every node's: each byte, an escape's value from its side entry (and its
/// mask's bit set), each checkpoint; and no side entry for a cell that fits.
fn check(b: &Bufs, s: &Sizes, want: &Cells) {
    let tape: Vec<u8> = read(&b.tape, s.blocks as usize * ROOM);
    let count = read::<u32>(&b.kept, 1)[0] as usize;
    let pool = HEAD + s.blocks as usize * 128;
    let kept: Vec<u32> = read(&b.kept, pool + 4 * count);
    let mut side = std::collections::HashMap::new();
    for e in 0..count {
        let x = &kept[pool + 4 * e..pool + 4 * e + 4];
        assert!(side.insert((x[0] as usize, x[1] as usize), x[2] as u64 | (x[3] as u64) << 32).is_none(), "two side entries for node {} list {}", x[0], x[1]);
    }
    let nodes = want.code.len();
    for n in 0..nodes {
        let (bl, j) = (n / Z, n % Z);
        let room = &tape[bl * ROOM..(bl + 1) * ROOM];
        assert_eq!(room[j], want.code[n], "node {n}'s code");
        for a in 0..3 {
            let byte = room[(1 + a) * Z + j];
            let got = if byte == 255 {
                let mask = kept[HEAD + (bl * 4 + a + 1) * 32 + j / 32] >> (j % 32) & 1;
                assert_eq!(mask, 1, "node {n} array {a}: an escape without its mask's bit");
                Some(*side.get(&(n, a + 1)).unwrap_or_else(|| panic!("node {n} array {a}: an escape without an entry")))
            } else if byte == 0 && want.arrays[a][n].is_none() {
                None
            } else {
                Some(byte as u64)
            };
            assert_eq!(got, want.arrays[a][n], "node {n} array {a}");
        }
        if n % K == 0 {
            let ck = u32::from_le_bytes(room[4 * Z + 8 * (j / K)..][..4].try_into().unwrap());
            assert_eq!(ck, want.checkpoints[n / K], "node {n}'s checkpoint");
        }
    }
    let escapes: usize = want.arrays.iter().map(|v| v.iter().filter(|x| x.is_some_and(|x| x >= 255)).count()).sum();
    assert_eq!(count, escapes, "side entries");
}

/// The cells by a sort on level equal the writer's, at `RERAIL_BENCH_N` tokens (64M: about 200 MB of ordinary
/// JSON's), and each stage's device time, the median of 9 runs.
#[test]
#[ignore = "a measurement: run by name with --nocapture"]
fn tree_by_a_sort_on_level() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the tree sort spike did not run");
        return;
    };
    let p = program("tree_sort_tests.uglykl", KERNELS).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let mut q = ComputeQueue::new(&shared.queue);
    let want_n = std::env::var("RERAIL_BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(64usize << 20);
    let (t, start, len) = tokens(want_n);
    let n = t.len() as u32;
    let m = t.iter().filter(|&&d| d != 0).count() as u32;
    let nodes = t.iter().filter(|&&d| d != CLOSE).count();
    let want = reference(&t, &start, &len);
    let escapes: usize = want.arrays.iter().map(|v| v.iter().filter(|x| x.is_some_and(|x| x >= 255)).count()).sum();
    let s = Sizes { n, words: n.div_ceil(32), m, blocks: nodes.div_ceil(Z) as u32, room: escapes as u32 };
    let w = s.words as usize + 1;
    let b = Bufs {
        delta: buffer_of(&t).unwrap(),
        start: buffer_of(&start).unwrap(),
        len: buffer_of(&len).unwrap(),
        obits: alloc::<u32>(w).unwrap(),
        sbits: alloc::<u32>(w).unwrap(),
        orank: alloc::<u32>(w).unwrap(),
        srank: alloc::<u32>(w).unwrap(),
        sidx: alloc::<u32>(m as usize).unwrap(),
        keys: alloc::<u32>(m as usize).unwrap(),
        rows: alloc::<u32>(m as usize).unwrap(),
        tk: alloc::<u32>(m as usize).unwrap(),
        tv: alloc::<u32>(m as usize).unwrap(),
        sums: alloc::<u32>(3 * m.div_ceil(TILE) as usize + 3).unwrap(),
        rec: alloc::<u32>(4 * m as usize).unwrap(),
        // A block made is zeros, as `make_blocks`'.
        tape: buffer_of(&vec![0u8; s.blocks as usize * ROOM]).unwrap(),
        kept: buffer_of(&vec![0u32; HEAD + s.blocks as usize * 128 + 4 * escapes + 64]).unwrap(),
        zero: buffer_of(&[0u32]).unwrap(),
    };
    all(p, &q, &b, &s);
    q.flush().await_().unwrap();
    check(&b, &s, &want);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let time = |q: &mut ComputeQueue, f: &dyn Fn(&ComputeQueue)| -> f64 {
        let mut ms = Vec::new();
        for i in 0..10 {
            f(q);
            let e = q.flush();
            e.await_().unwrap();
            if i > 0 {
                ms.push(e.gpu_seconds() * 1e3);
            }
        }
        median(ms)
    };
    let sorted = sort(&q, &b, &s);
    q.flush().await_().unwrap();
    let tb = time(&mut q, &|q| bits(p, q, &b, &s));
    let tr = time(&mut q, &|q| ranks(q, &b, &s));
    let tc = time(&mut q, &|q| compact(p, q, &b, &s));
    // Each sort from the rows `t3_rows` wrote: the pass reads `keys` and `rows` and writes the others.
    let ts = time(&mut q, &|q| {
        sort(q, &b, &s);
    });
    let tm = time(&mut q, &|q| scan(p, q, &b, &s, sorted));
    let tw = time(&mut q, &|q| cells(p, q, &b, &s));
    // The cells without their escapes' entries: what the atomics and the entries' stores cost.
    let tx = time(&mut q, &|q| cells_with(p, q, &b, &s, 1));
    let ta = time(&mut q, &|q| all(p, q, &b, &s));
    // Checked again after the timed runs: every run writes the same cells.
    check(&b, &s, &want);
    println!(
        "TREE {} ({}) | {n} tokens, {m} structural, {nodes} nodes, {escapes} side entries | device ms: bitsets {tb:.2}, ranks {tr:.2}, compaction and rows {tc:.2}, sort by level {ts:.2}, the scan and records {tm:.2}, the cells {tw:.2} (without the escapes' entries {tx:.2}), all at once {ta:.2}",
        crate::device::backend(),
        shared.device.name(),
    );
    // Each other part left out (`TreeArgs::flags`, §44), after the check: a part left out leaves its bytes as they were.
    for f in [2u32, 4, 8, 16, 32, 3, 63, 64] {
        let t = time(&mut q, &|q| cells_with(p, q, &b, &s, f));
        println!("CELLS without {f:2}: {t:.2}");
    }
}

const HW: &str = include_str!("hw_tests.uglykl");

#[repr(C)]
#[derive(Clone, Copy)]
struct HwArgs {
    n: u32,
    w: u32,
}
unsafe impl Pod for HwArgs {}

/// The access patterns Part 2b and the sort on level depend on, each a kernel, the same on every device (decision 0726
/// §41): device ms (the median of 9 runs) and its rate. The walk's runs are the spike's token stream, `RERAIL_WALK_W`
/// tokens a lane (256: Part 2b's runs are of about that many records).
#[test]
#[ignore = "a measurement: run by name with --nocapture"]
fn hardware_patterns() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the hardware patterns did not run");
        return;
    };
    let p = program("hw_tests.uglykl", HW).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let mut q = ComputeQueue::new(&shared.queue);
    let n: u32 = 64 << 20;
    let m: u32 = 16 << 20;
    let mut rng = Rng(5);
    let perm = |len: u32, rng: &mut Rng| {
        let mut v: Vec<u32> = (0..len).collect();
        for i in (1..v.len()).rev() {
            v.swap(i, rng.below(i as u64 + 1) as usize);
        }
        v
    };
    let (idx, idx16) = (buffer_of(&perm(n, &mut rng)).unwrap(), buffer_of(&perm(m, &mut rng)).unwrap());
    let ones = buffer_of(&vec![1u32; n as usize]).unwrap();
    // `RERAIL_HW_TOUCH`: the outputs written by the host first (every page faulted in), not fresh.
    let touch = std::env::var_os("RERAIL_HW_TOUCH").is_some();
    let fresh = |words: usize| if touch { buffer_of(&vec![0u32; words]).unwrap() } else { alloc::<u32>(words).unwrap() };
    let out = fresh(n as usize);
    let rec = fresh(4 * n as usize);
    let count = buffer_of(&[0u32]).unwrap();
    let (t, start, _) = tokens(n as usize);
    let w = std::env::var("RERAIL_WALK_W").ok().and_then(|v| v.parse().ok()).unwrap_or(256u32);
    let lanes = t.len() as u32 / w;
    let (delta, starts) = (buffer_of(&t).unwrap(), buffer_of(&start).unwrap());
    let walked = if touch { buffer_of(&vec![0u8; t.len()]).unwrap() } else { alloc::<u8>(t.len()).unwrap() };
    let sums = fresh(lanes as usize);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let time = |q: &mut ComputeQueue, f: &dyn Fn(&ComputeQueue)| -> f64 {
        let mut ms = Vec::new();
        for i in 0..10 {
            f(q);
            let e = q.flush();
            e.await_().unwrap();
            if i > 0 {
                ms.push(e.gpu_seconds() * 1e3);
            }
        }
        median(ms)
    };
    let g = |k: u32| k.div_ceil(256) as u64;
    let copy = time(&mut q, &|q| launch(q, p.function("hw_copy").unwrap()).value("args", &HwArgs { n, w: 0 }).buffer("in", &ones).buffer("out", &out).run(&[g(n)], &[256]).unwrap());
    let gather = time(&mut q, &|q| launch(q, p.function("hw_gather").unwrap()).value("args", &HwArgs { n, w: 0 }).buffer("in", &ones).buffer("idx", &idx).buffer("out", &out).run(&[g(n)], &[256]).unwrap());
    let scatter = time(&mut q, &|q| launch(q, p.function("hw_scatter16").unwrap()).value("args", &HwArgs { n: m, w: 0 }).buffer("idx", &idx16).buffer("rec", &rec).run(&[g(m)], &[256]).unwrap());
    let bytes = time(&mut q, &|q| launch(q, p.function("hw_bytes").unwrap()).value("args", &HwArgs { n, w: 0 }).buffer("out", &walked).run(&[g(n)], &[256]).unwrap());
    let atomic = time(&mut q, &|q| {
        q.enqueue_copy_between_device_regions(&ones, &count, 0, 0, 4);
        launch(q, p.function("hw_atomic").unwrap()).value("args", &HwArgs { n: 5 << 20, w: 0 }).buffer("count", &count).buffer("rec", &rec).run(&[g(5 << 20)], &[256]).unwrap();
    });
    let mut walk = |name: &str| {
        let f = p.function(name).unwrap();
        time(&mut q, &|q| launch(q, f).value("args", &HwArgs { n: lanes, w }).buffer("delta", &delta).buffer("start", &starts).buffer("out", &walked).buffer("sum", &sums).run(&[g(lanes)], &[256]).unwrap())
    };
    let (w129, w8) = (walk("hw_walk129"), walk("hw_walk8"));
    let (w8n, w8i) = (walk("hw_walk8_nostore"), walk("hw_walk8_inter"));
    let gbs = |bytes: f64, ms: f64| bytes / ms / 1e6;
    let tokens = (lanes * w) as f64;
    println!(
        "HW {} ({}) | copy {copy:.2} ms ({:.0} GB/s) | gather 4 B random {gather:.2} ms ({:.2} G/s) | scatter 16 B random {scatter:.2} ms ({:.2} G/s) | bytes {bytes:.2} ms ({:.0} GB/s) | atomic one word 5M {atomic:.2} ms ({:.2} G/s) | walk {lanes} lanes x {w}: stack 129 {w129:.2} ms ({:.2} Gtok/s), stack 8 {w8:.2} ms ({:.2} Gtok/s), stack 8 without stores {w8n:.2} ms, stack 8 interleaved {w8i:.2} ms ({:.2} Gtok/s)",
        crate::device::backend(),
        shared.device.name(),
        gbs(8.0 * n as f64, copy),
        n as f64 / gather / 1e6,
        m as f64 / scatter / 1e6,
        gbs(n as f64, bytes),
        (5u32 << 20) as f64 / atomic / 1e6,
        tokens / w129 / 1e6,
        tokens / w8 / 1e6,
        tokens / w8i / 1e6,
    );
}
