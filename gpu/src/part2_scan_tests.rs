//! Part 2b's node structure as a prefix sum (`<ukl/part2_scan.h>`, decision 0726, Part 2b design v2): the frame
//! summary's merge is associative, and a SIMD group a turn gives each node its rank among its siblings, its last
//! sibling and its parent, and each close its node, as a serial walk with a stack does: over random trees, a nest of
//! 1,000 levels, a zigzag of depths and a wide list, cut into turns anywhere, a lane holding 0 to 8 events.

use crate::kernels::{alloc, buffer_of, launch, program_with, read};
use crate::library_tests::Rng;

const NONE: u32 = u32::MAX;
/// The levels a lane's stack holds: a lane's events span 8 levels at most.
const J: usize = 9;
const LANE_EVENTS_MAX: u64 = 8;

const KERNEL: &str = r#"
#include <ukl/simd.h>
#include <ukl/part2_scan.h>

// An event word: its kind in bits 30 and 31 (0 a node, 1 an open, 2 a close), a node's start in the rest.
// The turn's header (`hd[t]` in `fr`): its first node's number, its frames' count, the frames open at its start,
// innermost first (5 words: the node, its start, its children so far, the last of them, its start).
// Out, 6 words an event: a node's number, rank, last sibling and its start, parent and its start; a close's node
// and its start.
UKL_INLINE uint32_t p2s_pick(UKL_PRIVATE const uint32_t* a, int32_t k)
{
    uint32_t v = UKL_FS_NONE;
    UKL_UNROLL
    for (int32_t j = 0; j <= (int32_t)UKL_FS_J; j++)
        if (j == k)
            v = a[j];
    return v;
}

DEFINE_KERNEL2(p2s, p2s_turn,
               ROBUFFER, uint32_t, ev,   "[n]",
               ROBUFFER, uint32_t, off,  "[n]",
               ROBUFFER, uint32_t, hd,   "[n]",
               ROBUFFER, uint32_t, fr,   "[n]",
               RWBUFFER, uint32_t, out,  "[n]",
               SHARED,   uint32_t, tabs, UKL_FS_TABS(UKL_SIMD_WIDTH),
               TGID0,    uint32_t, t,    ,
               LANE,     uint16_t, lane, )
{
    ROBUFFER(uint32_t) o = off + t * (UKL_SIMD_WIDTH + 1u);
    ROBUFFER(uint32_t) h = fr + hd[t];
    uint32_t a = o[lane], z = o[lane + 1u], fc = h[1];
    // The lane's first node's number.
    uint32_t cnt = 0u;
    for (uint32_t i = a; i < z; i++)
        cnt += (ev[i] >> 30) == 0u ? 1u : 0u;
    uint32_t x0 = h[0] + ukl_sg_exclusive_sum(cnt, lane __UKL_ARGS);
    // Map: the lane's levels and summary.
    UklFsLane s;
    ukl_fs_lane_init(&s);
    uint32_t x = x0;
    for (uint32_t i = a; i < z; i++) {
        uint32_t e = ev[i], k = e >> 30;
        if (k == 0u)
            ukl_fs_lane_node(&s, x++, e & 0x3fffffffu);
        else if (k == 1u)
            ukl_fs_lane_open(&s);
        else
            ukl_fs_lane_close(&s);
    }
    // Scan.
    UklFs r[UKL_FS_ROUNDS_MAX];
    UklFs incl = ukl_fs_scan(ukl_fs_lane_sum(&s), r, lane __UKL_ARGS);
    int32_t before = (int32_t)ukl_sg_shuffle((uint32_t)incl.d, lane > 0u ? lane - 1u : 0u __UKL_ARGS);
    int32_t ld = lane > 0u ? before : 0;
    ukl_fs_lane_table(&s, tabs, lane);
    ukl_sg_barrier();
    // Each level's nodes before the lane, from the lane's start down to below its lowest.
    uint32_t bn[UKL_FS_J + 1u], bl[UKL_FS_J + 1u], bs[UKL_FS_J + 1u];
    uint32_t need = (uint32_t)(1 - s.m), most = ukl_sg_max(need __UKL_ARGS);
    UKL_UNROLL
    for (uint32_t k = 0u; k <= UKL_FS_J; k++) {
        bn[k] = 0u;
        bl[k] = UKL_FS_NONE;
        bs[k] = 0u;
        if (k > most)
            continue;
        UklFsBase b = ukl_fs_base(r, lane, -(int32_t)k, tabs __UKL_ARGS);
        if (b.below) {
            // The frame open at the turn's start whose children are at the level.
            int32_t f = (int32_t)k - ld;
            if (f >= 0 && (uint32_t)f < fc) {
                ROBUFFER(uint32_t) fw = h + 2u + 5u * (uint32_t)f;
                b.n += fw[2];
                if (b.last == UKL_FS_NONE) {
                    b.last = fw[3];
                    b.lstart = fw[4];
                }
            }
        }
        bn[k] = b.n;
        bl[k] = b.last;
        bs[k] = b.lstart;
    }
    // Write.
    ukl_fs_lane_init(&s);
    x = x0;
    for (uint32_t i = a; i < z; i++) {
        uint32_t e = ev[i], k = e >> 30;
        RWBUFFER(uint32_t) w = out + 6u * i;
        // The parent: the last node a level up (in the lane, else before it).
        bool f1 = ((s.full >> 1) & 1u) != 0u;
        uint32_t p = s.last[1], ps = s.lstart[1];
        if (p == UKL_FS_NONE && f1) {
            p = p2s_pick(bl, 1 - s.d);
            ps = p2s_pick(bs, 1 - s.d);
        }
        if (k == 0u) {
            bool f0 = (s.full & 1u) != 0u;
            uint32_t rank = s.kids[0] + (f0 ? p2s_pick(bn, -s.d) : 0u), last = s.last[0], ls = s.lstart[0];
            if (last == UKL_FS_NONE && f0) {
                last = p2s_pick(bl, -s.d);
                ls = p2s_pick(bs, -s.d);
            }
            w[0] = x;
            w[1] = rank;
            w[2] = last;
            w[3] = last == UKL_FS_NONE ? 0u : ls;
            w[4] = p;
            w[5] = p == UKL_FS_NONE ? 0u : ps;
            ukl_fs_lane_node(&s, x++, e & 0x3fffffffu);
        } else if (k == 1u) {
            ukl_fs_lane_open(&s);
        } else {
            w[0] = p;
            w[1] = p == UKL_FS_NONE ? 0u : ps;
            ukl_fs_lane_close(&s);
        }
    }
}
"#;

/// An event of the walk: a node (its start), an open, a close.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ev {
    Node(u32),
    Open,
    Close,
}

/// A frame of the serial walk: its node and start, its children so far, the last of them and its start.
#[derive(Clone, Copy, Debug)]
struct Frame {
    node: u32,
    nstart: u32,
    kids: u32,
    last: u32,
    lstart: u32,
}

/// The serial walk: each event's answer (as the kernel writes it) and the frames open before each event.
fn serial(evs: &[Ev]) -> (Vec<[u32; 6]>, Vec<Vec<Frame>>, Vec<u32>) {
    let mut st = vec![Frame { node: NONE, nstart: 0, kids: 0, last: NONE, lstart: 0 }];
    let (mut out, mut frames, mut nodes) = (Vec::new(), Vec::new(), Vec::new());
    let mut n = 0u32;
    for e in evs {
        frames.push(st.iter().rev().copied().collect());
        nodes.push(n);
        let top = *st.last().expect("a frame");
        match *e {
            Ev::Node(s) => {
                let (ls, ps) = (if top.last == NONE { 0 } else { top.lstart }, if top.node == NONE { 0 } else { top.nstart });
                out.push([n, top.kids, top.last, ls, top.node, ps]);
                let t = st.last_mut().expect("a frame");
                t.kids += 1;
                t.last = n;
                t.lstart = s;
                n += 1;
            }
            Ev::Open => {
                out.push([0; 6]);
                st.push(Frame { node: top.last, nstart: top.lstart, kids: 0, last: NONE, lstart: 0 });
            }
            Ev::Close => {
                out.push([top.node, if top.node == NONE { 0 } else { top.nstart }, 0, 0, 0, 0]);
                st.pop();
            }
        }
    }
    (out, frames, nodes)
}

/// A tree's walk in preorder: a node, then its children within an open and a close; `kids(depth, rng)` its children.
fn tree(rng: &mut Rng, kids: &dyn Fn(usize, &mut Rng) -> usize, depth: usize, out: &mut Vec<Ev>) {
    out.push(Ev::Node(out.len() as u32 * 3 + 1));
    let k = kids(depth, rng);
    if k > 0 {
        out.push(Ev::Open);
        for _ in 0..k {
            tree(rng, kids, depth + 1, out);
        }
        out.push(Ev::Close);
    }
}

fn walks() -> Vec<(&'static str, Vec<Ev>)> {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut out = Vec::new();
    for (name, f) in [
        ("random", &(|d: usize, r: &mut Rng| if d > 12 { 0 } else { [0usize, 0, 1, 2, 3, 5][r.below(6) as usize] }) as &dyn Fn(usize, &mut Rng) -> usize),
        ("a nest of 1,000 levels", &|d: usize, _: &mut Rng| usize::from(d < 1000)),
        ("a wide list", &|d: usize, _: &mut Rng| if d == 0 { 3000 } else { 0 }),
        ("leaves and pairs", &|d: usize, r: &mut Rng| if d > 30 { 0 } else { r.below(3) as usize }),
    ] {
        let mut v = Vec::new();
        tree(&mut rng, f, 0, &mut v);
        out.push((name, v));
    }
    // A zigzag: down 40 levels, up 37, down again, ... (each level a node and an open; a close and a sibling).
    let mut z = vec![Ev::Node(1)];
    let mut depth = 0usize;
    for round in 0..30 {
        for _ in 0..40 {
            z.extend([Ev::Open, Ev::Node(z.len() as u32 * 3 + 1)]);
            depth += 1;
        }
        for _ in 0..(37 + round % 3) {
            if depth == 0 {
                break;
            }
            z.extend([Ev::Close, Ev::Node(z.len() as u32 * 3 + 1)]);
            depth -= 1;
        }
    }
    z.extend(std::iter::repeat_n(Ev::Close, depth));
    out.push(("a zigzag", z));
    out
}

/// The frame summary of a stretch (the kernel's `UklFs`): depth change, low point, nodes at it, the last of them.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Fs {
    d: i32,
    m: i32,
    n: u32,
    last: u32,
}

fn then(a: Fs, b: Fs) -> Fs {
    let bm = a.d + b.m;
    let m = a.m.min(bm);
    let (ina, inb) = (a.m == m, bm == m);
    let last = if inb && b.last != NONE { b.last } else if ina { a.last } else { NONE };
    Fs { d: a.d + b.d, m, n: if ina { a.n } else { 0 } + if inb { b.n } else { 0 }, last }
}

fn of(e: Ev, x: u32) -> Fs {
    match e {
        Ev::Node(_) => Fs { d: 0, m: 0, n: 1, last: x },
        Ev::Open => Fs { d: 1, m: 0, n: 0, last: NONE },
        Ev::Close => Fs { d: -1, m: -1, n: 0, last: NONE },
    }
}

/// The merge is associative, and a stretch's summary is its events' merged in any grouping: over every walk, at
/// random cuts into three.
#[test]
fn the_frame_summarys_merge_is_associative() {
    let mut rng = Rng(7);
    let mut checked = 0;
    for (name, evs) in walks() {
        let fs: Vec<Fs> = evs.iter().enumerate().map(|(i, &e)| of(e, i as u32)).collect();
        let id = Fs { d: 0, m: 0, n: 0, last: NONE };
        let fold = |s: &[Fs]| s.iter().fold(id, |a, &b| then(a, b));
        for _ in 0..200 {
            let lo = rng.below(fs.len() as u64) as usize;
            let hi = lo + rng.below((fs.len() - lo) as u64 + 1) as usize;
            let a = lo + rng.below((hi - lo) as u64 + 1) as usize;
            let c = a + rng.below((hi - a) as u64 + 1) as usize;
            let (x, y, z) = (fold(&fs[lo..a]), fold(&fs[a..c]), fold(&fs[c..hi]));
            assert_eq!(then(then(x, y), z), then(x, then(y, z)), "{name}: the merge at {lo}, {a}, {c}, {hi}");
            assert_eq!(then(then(x, y), z), fold(&fs[lo..hi]), "{name}: a stretch's summary at {lo}..{hi}");
            checked += 1;
        }
    }
    eprintln!("{checked} triples: the merge associative, each stretch's summary its events' merged");
}

/// A walk's events cut into turns of `W` lanes, a lane's events by `lane(rng)`: the kernel's inputs.
struct Turns {
    ev: Vec<u32>,
    off: Vec<u32>,
    hd: Vec<u32>,
    fr: Vec<u32>,
    turns: usize,
}

fn turns(evs: &[Ev], frames: &[Vec<Frame>], nodes: &[u32], w: usize, lane: &mut dyn FnMut() -> usize) -> Turns {
    let ev: Vec<u32> = evs
        .iter()
        .map(|e| match *e {
            Ev::Node(s) => s,
            Ev::Open => 1 << 30,
            Ev::Close => 2 << 30,
        })
        .collect();
    let (mut off, mut hd, mut fr) = (Vec::new(), Vec::new(), Vec::new());
    let mut at = 0usize;
    let mut turns = 0;
    while at < evs.len() {
        hd.push(fr.len() as u32);
        let fs = &frames[at];
        fr.extend([nodes[at], fs.len() as u32]);
        for f in fs {
            fr.extend([f.node, f.nstart, f.kids, f.last, f.lstart]);
        }
        for _ in 0..w {
            off.push(at as u32);
            at = (at + lane()).min(evs.len());
        }
        off.push(at as u32);
        turns += 1;
    }
    Turns { ev, off, hd, fr, turns }
}

/// Each node's number, rank, last sibling and parent, and each close's node, by a SIMD group a turn: the serial
/// walk's, at a lane's events 1, 4 and 8 (turns of 32, 128 and 256 events at 32 lanes), at random counts from 0 to 8
/// (random cuts), and with one lane of a turn holding all its events.
#[test]
fn a_turns_scan_gives_each_node_its_parent_rank_and_last_sibling() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the scan's test did not run");
        return;
    };
    let j = format!("{J}u");
    let p = program_with("part2_scan_tests.uglykl", KERNEL, &[("UKL_FS_J", j.as_str())]).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let w = crate::device::simd_width() as usize;
    let mut rng = Rng(0x51ed_270b);
    let (mut events, mut turns_n) = (0usize, 0usize);
    for (name, evs) in walks() {
        let (want, frames, nodes) = serial(&evs);
        let cases: [(&str, Box<dyn FnMut(&mut Rng) -> usize>); 5] = [
            ("1 a lane", Box::new(|_| 1)),
            ("4 a lane", Box::new(|_| 4)),
            ("8 a lane", Box::new(|_| LANE_EVENTS_MAX as usize)),
            ("0 to 8 a lane", Box::new(|r| r.below(LANE_EVENTS_MAX + 1) as usize)),
            ("one lane a turn", Box::new(|r| if r.below(w as u64) == 0 { r.below(LANE_EVENTS_MAX + 1) as usize } else { 0 })),
        ];
        for (case, mut f) in cases {
            let mut lane = || f(&mut rng);
            let t = turns(&evs, &frames, &nodes, w, &mut lane);
            let (ev, off, hd, fr) = (buffer_of(&t.ev).unwrap(), buffer_of(&t.off).unwrap(), buffer_of(&t.hd).unwrap(), buffer_of(&t.fr).unwrap());
            let out = alloc::<u32>(6 * evs.len()).unwrap();
            let mut q = crate::device::ComputeQueue::new(&shared.queue);
            launch(&q, p.function("p2s_turn").unwrap())
                .buffer("ev", &ev)
                .buffer("off", &off)
                .buffer("hd", &hd)
                .buffer("fr", &fr)
                .buffer("out", &out)
                .run(&[t.turns as u64], &[w as u64])
                .unwrap_or_else(|e| panic!("{e}"));
            q.flush().await_().unwrap();
            let got = read::<u32>(&out, 6 * evs.len());
            for (i, (e, wv)) in evs.iter().zip(&want).enumerate() {
                let g = &got[6 * i..6 * i + 6];
                let k = match e {
                    Ev::Node(_) => 6,
                    Ev::Open => 0,
                    Ev::Close => 2,
                };
                assert_eq!(
                    g[..k],
                    wv[..k],
                    "{}: {name}, {case}: event {i} ({e:?}): (number, rank, last sibling, its start, parent, its start) or (closed node, its start)",
                    crate::device::backend()
                );
            }
            events += evs.len();
            turns_n += t.turns;
        }
    }
    eprintln!("{}: {events} events in {turns_n} turns, each node's number, rank, last sibling and parent and each close's node the serial walk's", crate::device::backend());
}
