//! A spike of tree construction by a sort on level (decision 0726, against Part 2b): cuDF's `get_tree_representation`
//! and cuJSON's pairing, on UKL's library. Over a token stream of opens, closes and leaves shaped as ordinary JSON's
//! (records of fields, small arrays and objects), each token's parent and each container's close, from:
//! 1. the depths, an exclusive scan of the tokens' +1/-1/0;
//! 2. each token's level (`t3_keys`);
//! 3. a stable radix sort of the tokens by level, one 8-bit pass;
//! 4. an inclusive max-scan of the sorted tokens' marks (level over a first child's parent + 1), which carries each
//!    first child's parent to its later siblings, and a close's open the token before it at its level.
//!
//! Checked against a stack on the host, then timed stage by stage on the device.

use crate::device::ComputeQueue;
use crate::kernels::{alloc, buffer_of, launch, program, Program};
use crate::library::{radix_sort_pairs, scan_exclusive_popcount_u32, scan_exclusive_u32, Sorted};
use crate::library_tests::Rng;
use crate::Pod;

const KERNELS: &str = include_str!("tree_sort_tests.uglykl");
const TILE: u32 = 16 * 256;
const CLOSE: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
struct TreeArgs {
    n: u32,
    tiles: u32,
}
unsafe impl Pod for TreeArgs {}

/// Tokens of about `n`: a top array of records, each an object of 4-8 scalar fields, an array of 1-5 scalars and an
/// object of 1-4 fields, some of whose values are empty objects. A key is a leaf, its value its next sibling.
fn tokens(n: usize) -> Vec<u32> {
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
    t
}

/// Each token's parent (a close's: its open; the root's ~0) and each open's close, by a stack.
fn reference(t: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let (mut up, mut end) = (vec![!0u32; t.len()], vec![0u32; t.len()]);
    let mut stack: Vec<u32> = Vec::new();
    for (i, &d) in t.iter().enumerate() {
        if d == CLOSE {
            let o = stack.pop().unwrap();
            up[i] = o;
            end[o as usize] = i as u32;
            continue;
        }
        up[i] = stack.last().copied().unwrap_or(!0);
        if d == 1 {
            stack.push(i as u32);
        }
    }
    (up, end)
}

struct Bufs {
    delta: crate::device::Buffer,
    depth: crate::device::Buffer,
    keys: crate::device::Buffer,
    rows: crate::device::Buffer,
    tk: crate::device::Buffer,
    tv: crate::device::Buffer,
    maxes: crate::device::Buffer,
    up: crate::device::Buffer,
    end: crate::device::Buffer,
}

fn depths(q: &ComputeQueue, b: &Bufs, n: u32) {
    scan_exclusive_u32(q, &b.delta, &b.depth, n).unwrap();
}

fn keys(p: &Program, q: &ComputeQueue, b: &Bufs, n: u32) {
    let a = TreeArgs { n, tiles: n.div_ceil(TILE) };
    launch(q, p.function("t3_keys").unwrap()).value("args", &a).buffer("delta", &b.delta).buffer("depth", &b.depth).buffer("keys", &b.keys).buffer("rows", &b.rows).run(&[n.div_ceil(256) as u64], &[256]).unwrap();
}

fn sort(q: &ComputeQueue, b: &Bufs, n: u32, bits: u32) -> Sorted {
    radix_sort_pairs::<u32>(q, &b.keys, &b.rows, &b.tk, &b.tv, n, bits).unwrap()
}

fn marks(p: &Program, q: &ComputeQueue, b: &Bufs, n: u32, s: Sorted) {
    marks_in(p, q, b, n, s, true);
}

/// The marks' max-scan: the tiles' maxes and their scan, then (`last`) the tiles from them and the scatter.
fn marks_in(p: &Program, q: &ComputeQueue, b: &Bufs, n: u32, s: Sorted, last: bool) {
    let a = TreeArgs { n, tiles: n.div_ceil(TILE) };
    let (sk, sr) = match s {
        Sorted::InPlace => (&b.keys, &b.rows),
        Sorted::InTemp => (&b.tk, &b.tv),
    };
    launch(q, p.function("t3_tile_max").unwrap()).value("args", &a).buffer("skeys", sk).buffer("srows", sr).buffer("maxes", &b.maxes).run(&[a.tiles as u64], &[256]).unwrap();
    launch(q, p.function("t3_scan_maxes").unwrap()).value("args", &a).buffer("maxes", &b.maxes).run(&[1], &[1024]).unwrap();
    if !last {
        return;
    }
    launch(q, p.function("t3_tiles").unwrap())
        .value("args", &a)
        .buffer("skeys", sk)
        .buffer("srows", sr)
        .buffer("maxes", &b.maxes)
        .buffer("up", &b.up)
        .buffer("end", &b.end)
        .run(&[a.tiles as u64], &[256])
        .unwrap();
}

/// The tree by a sort on level equals the stack's, at `RERAIL_BENCH_N` tokens (64M: about 200 MB of ordinary JSON's),
/// and each stage's device time, the median of 9 runs.
#[test]
#[ignore = "a measurement: run by name with --nocapture"]
fn tree_by_a_sort_on_level() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the tree sort spike did not run");
        return;
    };
    let p = program("tree_sort_tests.uglykl", KERNELS).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let mut q = ComputeQueue::new(&shared.queue);
    let want = std::env::var("RERAIL_BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(64usize << 20);
    let t = tokens(want);
    let n = t.len() as u32;
    let opens = t.iter().filter(|&&d| d == 1).count();
    let leaves = t.iter().filter(|&&d| d == 0).count();
    let (rup, rend) = reference(&t);
    let b = Bufs {
        delta: buffer_of(&t).unwrap(),
        depth: alloc::<u32>(t.len() + 1).unwrap(),
        keys: alloc::<u32>(t.len()).unwrap(),
        rows: alloc::<u32>(t.len()).unwrap(),
        tk: alloc::<u32>(t.len()).unwrap(),
        tv: alloc::<u32>(t.len()).unwrap(),
        maxes: alloc::<u32>(n.div_ceil(TILE) as usize).unwrap(),
        up: alloc::<u32>(t.len()).unwrap(),
        end: alloc::<u32>(t.len()).unwrap(),
    };
    // Once, checked.
    depths(&q, &b, n);
    keys(p, &q, &b, n);
    let s = sort(&q, &b, n, 8);
    marks(p, &q, &b, n, s);
    q.flush().await_().unwrap();
    let up: Vec<u32> = crate::kernels::read(&b.up, t.len());
    let end: Vec<u32> = crate::kernels::read(&b.end, t.len());
    let bad = (0..t.len()).find(|&i| up[i] != rup[i] || (t[i] == 1 && end[i] != rend[i]));
    assert!(bad.is_none(), "token {} ({}): up {} want {}, end {} want {}", bad.unwrap(), t[bad.unwrap()] as i32, up[bad.unwrap()] as i32, rup[bad.unwrap()] as i32, end[bad.unwrap()], rend[bad.unwrap()]);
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
    let fresh = buffer_of(&vec![0u32; 1]).unwrap();
    let empty = time(&mut q, &|q| q.enqueue_copy_between_device_regions(&fresh, &b.maxes, 0, 0, 4));
    let scan = time(&mut q, &|q| depths(q, &b, n));
    let key = time(&mut q, &|q| keys(p, q, &b, n));
    let sort8 = time(&mut q, &|q| {
        sort(q, &b, n, 8);
    });
    let mark = time(&mut q, &|q| marks(p, q, &b, n, s));
    let reduce = time(&mut q, &|q| marks_in(p, q, &b, n, s, false));
    let all = time(&mut q, &|q| {
        depths(q, &b, n);
        keys(p, q, &b, n);
        let s = sort(q, &b, n, 8);
        marks(p, q, &b, n, s);
    });
    // The 32-bit sort for reference: its four passes sort the keys in place, so each run from a fresh copy of them.
    let levels = alloc::<u32>(t.len()).unwrap();
    q.enqueue_copy_between_device_regions(&b.keys, &levels, 0, 0, 4 * n as u64);
    q.flush().await_().unwrap();
    let copy = time(&mut q, &|q| q.enqueue_copy_between_device_regions(&levels, &b.keys, 0, 0, 4 * n as u64));
    let sort32 = time(&mut q, &|q| {
        q.enqueue_copy_between_device_regions(&levels, &b.keys, 0, 0, 4 * n as u64);
        sort(q, &b, n, 32);
    }) - copy;
    structural(p, &mut q, &b, &t, &rup, &rend, m_of(&t), &time);
    println!(
        "TREE {} ({}) | {n} tokens ({opens} opens, {leaves} leaves) | device ms: depths scan {scan:.2}, levels {key:.2}, sort by level (8 bits) {sort8:.2}, marks max-scan and scatter {mark:.2} (the tiles' maxes {reduce:.2}), all at once {all:.2} | sort of 32 bits {sort32:.2} ({:.0} Mkeys/s), 8 bits {:.0} Mkeys/s | an empty flush {empty:.3}",
        crate::device::backend(),
        shared.device.name(),
        n as f64 / sort32 / 1e3,
        n as f64 / sort8 / 1e3,
    );
}

fn m_of(t: &[u32]) -> u32 {
    t.iter().filter(|&&d| d != 0).count() as u32
}

/// The second form: the sort over the structural tokens alone (`m` of them), each leaf's parent the one after the
/// structural token before it. Checked as the first, then timed stage by stage.
fn structural(p: &Program, q: &mut ComputeQueue, b: &Bufs, t: &[u32], rup: &[u32], rend: &[u32], m: u32, time: &dyn Fn(&mut ComputeQueue, &dyn Fn(&ComputeQueue)) -> f64) {
    let n = t.len() as u32;
    let words = n.div_ceil(32);
    let obits = alloc::<u32>(words as usize + 1).unwrap();
    let sbits = alloc::<u32>(words as usize + 1).unwrap();
    let orank = alloc::<u32>(words as usize + 1).unwrap();
    let srank = alloc::<u32>(words as usize + 1).unwrap();
    let sidx = alloc::<u32>(m as usize).unwrap();
    let (sup, send, after) = (alloc::<u32>(m as usize).unwrap(), alloc::<u32>(m as usize).unwrap(), alloc::<u32>(m as usize).unwrap());
    let bits = |q: &ComputeQueue| {
        launch(q, p.function("t3b_bits").unwrap()).value("args", &TreeArgs { n, tiles: words }).buffer("delta", &b.delta).buffer("obits", &obits).buffer("sbits", &sbits).run(&[n.div_ceil(256) as u64], &[256]).unwrap();
    };
    let ranks = |q: &ComputeQueue| {
        scan_exclusive_popcount_u32(q, &obits, &orank, words).unwrap();
        scan_exclusive_popcount_u32(q, &sbits, &srank, words).unwrap();
    };
    let compact = |q: &ComputeQueue| {
        launch(q, p.function("t3b_compact").unwrap())
            .value("args", &TreeArgs { n: m, tiles: words })
            .buffer("obits", &obits)
            .buffer("sbits", &sbits)
            .buffer("orank", &orank)
            .buffer("srank", &srank)
            .buffer("sidx", &sidx)
            .buffer("keys", &b.keys)
            .run(&[words.div_ceil(256) as u64], &[256])
            .unwrap();
        launch(q, p.function("t3b_rows").unwrap()).value("args", &TreeArgs { n: m, tiles: 0 }).buffer("sidx", &sidx).buffer("rows", &b.rows).run(&[m.div_ceil(256) as u64], &[256]).unwrap();
    };
    let sort = |q: &ComputeQueue| radix_sort_pairs::<u32>(q, &b.keys, &b.rows, &b.tk, &b.tv, m, 8).unwrap();
    let marks = |q: &ComputeQueue, s: Sorted| {
        let a = TreeArgs { n: m, tiles: m.div_ceil(TILE) };
        let (sk, sr) = match s {
            Sorted::InPlace => (&b.keys, &b.rows),
            Sorted::InTemp => (&b.tk, &b.tv),
        };
        launch(q, p.function("t3_tile_max").unwrap()).value("args", &a).buffer("skeys", sk).buffer("srows", sr).buffer("maxes", &b.maxes).run(&[a.tiles as u64], &[256]).unwrap();
        launch(q, p.function("t3_scan_maxes").unwrap()).value("args", &a).buffer("maxes", &b.maxes).run(&[1], &[1024]).unwrap();
        launch(q, p.function("t3b_tiles").unwrap())
            .value("args", &a)
            .buffer("skeys", sk)
            .buffer("srows", sr)
            .buffer("maxes", &b.maxes)
            .buffer("sup", &sup)
            .buffer("send", &send)
            .buffer("after", &after)
            .run(&[a.tiles as u64], &[256])
            .unwrap();
    };
    let spread = |q: &ComputeQueue| {
        launch(q, p.function("t3b_spread").unwrap())
            .value("args", &TreeArgs { n, tiles: words })
            .buffer("sbits", &sbits)
            .buffer("srank", &srank)
            .buffer("sidx", &sidx)
            .buffer("sup", &sup)
            .buffer("send", &send)
            .buffer("after", &after)
            .buffer("up", &b.up)
            .buffer("end", &b.end)
            .run(&[n.div_ceil(256) as u64], &[256])
            .unwrap();
    };
    let all = |q: &ComputeQueue| {
        bits(q);
        ranks(q);
        compact(q);
        let s = sort(q);
        marks(q, s);
        spread(q);
    };
    // Checked: the outputs cleared to a value no answer has first.
    let ones = buffer_of(&vec![0x5a5a_5a5au32; t.len()]).unwrap();
    q.enqueue_copy_between_device_regions(&ones, &b.up, 0, 0, 4 * n as u64);
    q.enqueue_copy_between_device_regions(&ones, &b.end, 0, 0, 4 * n as u64);
    all(q);
    q.flush().await_().unwrap();
    let up: Vec<u32> = crate::kernels::read(&b.up, t.len());
    let end: Vec<u32> = crate::kernels::read(&b.end, t.len());
    let bad = (0..t.len()).find(|&i| up[i] != rup[i] || (t[i] == 1 && end[i] != rend[i]));
    assert!(bad.is_none(), "structural: token {} ({}): up {} want {}, end {} want {}", bad.unwrap(), t[bad.unwrap()] as i32, up[bad.unwrap()] as i32, rup[bad.unwrap()] as i32, end[bad.unwrap()], rend[bad.unwrap()]);
    let s = sort(q);
    let tb = time(q, &|q| bits(q));
    let tr = time(q, &|q| ranks(q));
    let tc = time(q, &|q| compact(q));
    let ts = time(q, &|q| {
        sort(q);
    });
    let tm = time(q, &|q| marks(q, s));
    let tp = time(q, &|q| spread(q));
    let ta = time(q, &|q| all(q));
    println!(
        "TREE-S {} | {n} tokens, {m} structural | device ms: bitsets {tb:.2}, their ranks {tr:.2}, compaction and rows {tc:.2}, sort by level (8 bits) {ts:.2}, marks max-scan {tm:.2}, the spread to every token {tp:.2}, all at once {ta:.2} (without the bitsets {:.2})",
        crate::device::backend(),
        ta - tb,
    );
}
