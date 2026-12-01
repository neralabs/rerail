//! `kernels/f16_parent.uglykl` on the process's GPU (Metal on macOS, CUDA on Linux; `RERAIL_GPU=cpu` the UKL CPU
//! backend), against the host's read on every node: `parent_step` then `parent_link` (two launches stacked on the
//! queue, a chain past 7 links reported as a corrupt tape, and a chain of 8 on the device to show it), and
//! `parent_group`, one launch of each group's steps and the chase of their links in its threadgroup memory; the
//! spike `parent_back` beside them. Each is timed by the GPU's own clock: the median of 9 runs after a first,
//! the tape and view uploaded once before (not timed).
//!
//! `cargo run -p rerail-ukl-aot --profile profiling --example parent_gpu [records|numbers|random] [SIZE]`

use rerail_gpu::kernels::{alloc, buffer_of, launch, program, read};
use rerail_ukl_aot::parent::{self, Doc};

const SOURCE: &str = include_str!("../kernels/f16_parent.uglykl");

#[repr(C)]
#[derive(Clone, Copy)]
struct Args {
    nodes: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}
// SAFETY: plain u32s.
rerail_gpu::pod_struct!(Args { nodes, pad0, pad1, pad2 });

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

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let kind = a.first().map_or("records", String::as_str).to_owned();
    let size: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let Some(shared) = rerail_gpu::shared::get() else {
        println!("no device");
        return;
    };
    let backend = rerail_gpu::device::backend();
    let lang = parent::json_lang();
    let d: Doc = parent::json_doc(&lang, &kind, text(&kind, size).as_bytes());
    let n = d.nodes() as usize;
    println!("{backend}: {kind}: {n} nodes, slot width {}", d.view.widths & 15);
    let want = parent::scalar(&d);
    let started = std::time::Instant::now();
    let p = program("f16_parent", SOURCE).unwrap_or_else(|e| panic!("{backend}: f16_parent: {e}"));
    println!("{backend}: compiled in {:.2} s", started.elapsed().as_secs_f64());
    let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
    // The bytes, readable through the word that holds the last one.
    let mut bytes = d.bytes.clone();
    bytes.resize(bytes.len().next_multiple_of(8) + 8, 0);
    // SAFETY: the view is plain u32s.
    let words = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&d.view).cast::<u32>(), size_of::<rerail_clif::view::TapeView>() / 4) };
    let (tb, vb) = (buffer_of(&bytes).unwrap(), buffer_of(words).unwrap());
    // Each node's word, then `parent_link`'s fault word, 0 (no other kernel writes it).
    let out = buffer_of(&vec![0u32; n + 1]).unwrap();
    let groups = [n.div_ceil(256) as u64];
    let args = Args { nodes: n as u32, pad0: 0, pad1: 0, pad2: 0 };
    let back = p.function("parent_back").unwrap();
    // First into zeros (wrong parents, which only the launch's own fill replaces), checked against the host's.
    {
        let (z, c) = (buffer_of(&vec![0u32; n]).unwrap(), buffer_of(&[0u32; 128]).unwrap());
        let s = buffer_of(&vec![u32::MAX; n.div_ceil(1024) + 1]).unwrap();
        launch(&q, back).buffer("tape", &tb).buffer("view", &vb).buffer("out", &z).buffer("seen", &s).buffer("counts", &c).value("args", &args).run(&groups, &[256]).unwrap();
        q.flush().await_().unwrap();
        let got: Vec<u32> = read(&z, n);
        if let Some(i) = (0..n).find(|&i| got[i] != want[i]) {
            panic!("{backend}: back into zeros: node {i}'s parent {} (the host's {})", got[i], want[i]);
        }
        let c: Vec<u32> = read(&c, 128);
        println!("{backend}: back into zeros: every node the host's; ranges {} taken {} finished, {} threads' waits ran out", c[32], c[64], c[96]);
    }
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let mut time = |name: &str, run: &dyn Fn(&rerail_gpu::device::ComputeQueue)| {
        let mut t = Vec::new();
        for k in 0..10 {
            run(&q);
            let e = q.flush();
            e.await_().unwrap();
            if k > 0 {
                t.push(e.gpu_seconds() * 1e3);
            }
        }
        let got: Vec<u32> = read(&out, n);
        if let Some(i) = (0..n).find(|&i| got[i] != want[i]) {
            panic!("{backend}: {name}: node {i}'s parent {} (the host's {})", got[i], want[i]);
        }
        let ms = median(t);
        println!("{backend}: {name:>12}: {ms:>8.3} ms, {:.2} ns a node", ms * 1e6 / n as f64);
    };
    let f = p.function("parent_group").unwrap_or_else(|e| panic!("{backend}: parent_group: {e}"));
    time("group", &|q| {
        launch(q, f).buffer("tape", &tb).buffer("view", &vb).buffer("out", &out).value("args", &args).run(&groups, &[256]).unwrap();
    });
    // The two launches, stacked on the queue: each node's step, then the chase of the links; the fault word 0 before them,
    // `out`'s word past the nodes' after every run (a test document is no corrupt tape).
    let (step, link) = (p.function("parent_step").unwrap(), p.function("parent_link").unwrap());
    let steps = alloc::<u32>(n).unwrap();
    time("two", &|q| {
        launch(q, step).buffer("tape", &tb).buffer("view", &vb).buffer("steps", &steps).value("args", &args).run(&groups, &[256]).unwrap();
        launch(q, link).buffer("steps", &steps).buffer("out", &out).value("args", &args).run(&groups, &[256]).unwrap();
    });
    if let Err(e) = parent::fault(read::<u32>(&out, n + 1)[n]) {
        panic!("{backend}: two: {e}");
    }
    // The look-back, one launch: its threads fill `out` themselves (it holds the group kernel's parents before each
    // run), each run its own counts (zeros) and `seen` (all ones, as if every group published), made on the host.
    let counts: Vec<_> = (0..10).map(|_| buffer_of(&[0u32; 128]).unwrap()).collect();
    let seens: Vec<_> = (0..10).map(|_| buffer_of(&vec![u32::MAX; n.div_ceil(1024) + 1]).unwrap()).collect();
    let run = std::cell::Cell::new(0usize);
    time("back", &|q| {
        let (c, s) = (&counts[run.get()], &seens[run.get()]);
        run.set(run.get() + 1);
        launch(q, back).buffer("tape", &tb).buffer("view", &vb).buffer("out", &out).buffer("seen", s).buffer("counts", c).value("args", &args).run(&groups, &[256]).unwrap();
    });
    // A chain of 8 links (node 9's, past 7: no tape the writer made) on the device: the corruption, reported.
    {
        let chain: Vec<u32> = [parent::NONE, 0].into_iter().chain((2..10u32).map(|i| (1 << 31) | (i - 1))).collect();
        let (s, o) = (buffer_of(&chain).unwrap(), buffer_of(&vec![0u32; chain.len() + 1]).unwrap());
        let a = Args { nodes: chain.len() as u32, pad0: 0, pad1: 0, pad2: 0 };
        launch(&q, link).buffer("steps", &s).buffer("out", &o).value("args", &a).run(&[1], &[256]).unwrap();
        q.flush().await_().unwrap();
        match parent::fault(read::<u32>(&o, chain.len() + 1)[chain.len()]) {
            Err(e) if e.node == 9 => println!("{backend}: a chain of 8 links: {e}"),
            r => panic!("{backend}: a chain of 8 links not reported as node 9's: {r:?}"),
        }
    }
}
