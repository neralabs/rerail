//! A kernel's register pressure at each width, and the width it runs at (decision 0567, step 3): the SSA's values
//! live at each point, each in the registers its shape takes at a width (a lanes value in vector registers, a part
//! of four 32-bit or two 64-bit lanes each; a mask in a part of four lanes each; a uniform value, and at one lane a
//! lanes value, in an integer or float register), the most at any point the function's pressure in each file.
//!
//! The width is the one whose cost a lane is least, in cycles of a core that runs four integer instructions a cycle,
//! two vector ones and three loads or stores, their cycles added (measured on an Apple M-series core: the integer
//! and vector instructions of a loop add rather than overlap): a lanes operation is a vector one of up to four lanes (fewer at a width
//! below four), at one lane an integer one; one a lane at a time (a load or store at each lane's address, a copy, a
//! shuffle) a load a lane, and at a width of two or more its lane moved out of its vector and back too (two cycles,
//! measured: `width_times`); the uniform operations and the control integer ones for the width's lanes; each
//! register past the target's at a loop's peak a spill and a reload each time round (outside loops, once); each
//! operation times how often its block runs (`TRIP` times a loop it is in); and below 32 lanes, a cross-lane
//! kernel's region boundaries (`cl`'s chunk loop, `ssa::regions`): at each, for each chunk, a dozen integer
//! operations, and each register live across it stored and loaded again.

use crate::k::M;
use crate::ssa::{Func, O, Shape, Ssa, V, reads};

/// The widths a kernel may run at.
pub const WIDTHS: [u32; 6] = [1, 2, 4, 8, 16, 32];

/// The registers of each file the code may hold values in (the target's, less those its code takes for itself:
/// temporaries, the stack and frame pointers, the SIMD group's and the frame's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Files {
    pub vec: u32,
    pub int: u32,
    pub float: u32,
}

impl Files {
    /// The host's.
    pub fn host() -> Files {
        if cfg!(target_arch = "x86_64") {
            // 16 xmm (the floats among them), 16 general registers less rsp, rbp and two temporaries.
            Files { vec: 14, int: 12, float: 0 }
        } else {
            // 32 vector registers (the floats among them), 31 general registers less x16-x18, x29, x30 and two.
            Files { vec: 28, int: 24, float: 0 }
        }
    }
}

/// The most registers live at once in each file, at a width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pressure {
    pub vec: u32,
    pub int: u32,
    pub float: u32,
}

/// A function's pressure at each width (`WIDTHS`'), and its operations' counts, each times how often its block runs
/// (`freq`: `TRIP` times for each loop it is in).
#[derive(Clone, Debug, Default)]
pub struct FuncPressure {
    pub at: [Pressure; 6],
    /// Each block's: how often its innermost loop's body runs (the function's once, outside loops), the loop (its
    /// header; the function's, `usize::MAX`), and its pressure at each width. A loop's registers past the target's
    /// at its peak are spilled and reloaded each time round; the function's outside loops, once.
    pub blocks: Vec<(f64, usize, [Pressure; 6])>,
    /// Its operations on lanes as vectors, on lanes a lane at a time, and the others (uniform ones and control).
    pub lanes: f64,
    pub scalar: f64,
    pub other: f64,
    /// Its values that take no work (constants, arguments, parameters): a register or a move each.
    pub values: f64,
    /// Of its uniform operations (`other` apart): its loads, and its branches and jumps.
    pub loads: f64,
    pub control: f64,
    /// Its branches on whether any lane is on (a mask's reduction its condition).
    pub lanes_on: f64,
    /// Its loads and stores of 1- or 2-byte lanes some bytes apart: at 2 lanes or more a window's load or store and
    /// its shuffle (`cl`'s `load_bytes`, `store_span`), at one the lane's.
    pub bytes: f64,
    /// A cross-lane kernel's region boundaries below 32 lanes (`ssa::regions`: its exchanges, barriers, the group's
    /// decisions its chunks exchange, the joins of different regions), and at each width the registers live across
    /// them, which each chunk keeps and reads back.
    pub exchanges: f64,
    pub kept: [f64; 6],
    /// Its calls: the function called, and at each width the vector registers its values live across the call
    /// take (what the caller keeps, its result apart).
    pub across: Vec<(u32, [u32; 6])>,
    /// Its calls, each times how often its block runs, and at each width the registers live across them (each
    /// times how often): for a normal call the caller saves its live registers; for a `CallConv::PreserveAll`
    /// callee (`keeps_callers`) the callee only saves its own registers when called (`call_sites`).
    pub calls: f64,
    pub call_regs: [f64; 6],
    pub call_sites: Vec<(u32, f64, [f64; 6])>,
    /// Each loop's: how often its header runs, and the registers of the values it carries round (its header's
    /// parameters) at each width.
    pub carried: Vec<(f64, [Pressure; 6])>,
    /// Each block's operations by part, each times how often it runs: lanes, scalar, bytes, other, values, loads,
    /// control, lanes_on (the function's are their sums).
    pub work: Vec<[f64; 8]>,
    /// Each loop's header block, in `carried`'s order.
    pub headers: Vec<usize>,
}

/// The 32-bit lanes a vector register holds at width `w`: 8 where `cl` uses 256-bit registers (x86-64 with AVX2, 8
/// lanes or more, decision 0755), else 4.
pub fn register_lanes(w: u32) -> u32 {
    crate::cl::wide_bits(w) / 32
}

/// The registers value `x` of `f` takes at width `w`: vector, integer, float.
fn cost(f: &Func, x: V, w: u32) -> (u32, u32, u32) {
    let i = f.inst(x);
    let scalar = |m: M| if m.float() { (0, 0, 1) } else { (0, 1, 0) };
    match i.shape {
        Shape::None => (0, 0, 0),
        Shape::Uniform => scalar(i.m),
        Shape::Mask if w == 1 => (0, 1, 0),
        Shape::Mask => (w.div_ceil(register_lanes(w)), 0, 0),
        Shape::Lanes if w == 1 => scalar(i.m),
        Shape::Lanes => {
            let per = if i.m.bytes() == 8 && !i.m.is_agg() { register_lanes(w) / 2 } else { register_lanes(w) };
            (w.div_ceil(per), 0, 0)
        }
    }
}

/// A small bit set.
#[derive(Clone, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn new(n: usize) -> Bits {
        Bits(vec![0; n.div_ceil(64)])
    }
    fn set(&mut self, x: V) {
        self.0[x as usize / 64] |= 1 << (x % 64);
    }
    fn clear(&mut self, x: V) {
        self.0[x as usize / 64] &= !(1 << (x % 64));
    }
    fn has(&self, x: V) -> bool {
        self.0[x as usize / 64] >> (x % 64) & 1 != 0
    }
    fn or(&mut self, o: &Bits) -> bool {
        let mut changed = false;
        for (a, &b) in self.0.iter_mut().zip(&o.0) {
            let n = *a | b;
            changed |= n != *a;
            *a = n;
        }
        changed
    }
    fn iter(&self) -> impl Iterator<Item = V> + '_ {
        self.0.iter().enumerate().flat_map(|(k, &w)| (0..64).filter(move |b| w >> b & 1 != 0).map(move |b| (k * 64 + b) as V))
    }
}

/// The times a loop's body is taken to run, for each time its loop is entered.
pub const TRIP: f64 = 16.0;

/// A function's loops: each one's header, and its blocks (a flag for each of the function's).
type Loops = Vec<(usize, Vec<bool>)>;

/// Each block's loop depth and its innermost loop's header (`usize::MAX` outside loops), and the loops: the natural
/// loops of the back edges (a jump to a block that dominates it).
fn depths(f: &Func) -> (Vec<u32>, Vec<usize>, Loops) {
    let nb = f.blocks.len();
    let idom = crate::ssa::idoms(f);
    let dominates = |a: usize, mut b: usize| loop {
        if b == a {
            return true;
        }
        if idom[b] == usize::MAX || idom[b] == b {
            return false;
        }
        b = idom[b];
    };
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in f.succs(b) {
            preds[s as usize].push(b);
        }
    }
    let mut depth = vec![0u32; nb];
    let mut inner = vec![(usize::MAX, usize::MAX); nb];
    let mut bodies: Loops = Vec::new();
    for (b, _) in idom.iter().enumerate().filter(|&(_, &d)| d != usize::MAX) {
        for h in f.succs(b) {
            let h = h as usize;
            if !dominates(h, b) {
                continue;
            }
            let mut body = vec![false; nb];
            body[h] = true;
            let mut work = vec![b];
            while let Some(x) = work.pop() {
                if !body[x] {
                    body[x] = true;
                    work.extend(&preds[x]);
                }
            }
            let size = body.iter().filter(|&&x| x).count();
            for (x, &inside) in body.iter().enumerate() {
                depth[x] += u32::from(inside);
                if inside && size < inner[x].0 {
                    inner[x] = (size, h);
                }
            }
            bodies.push((h, body));
        }
    }
    (depth, inner.into_iter().map(|x| x.1).collect(), bodies)
}

/// A lanes integer's steps, where they are a constant: lane `j`'s value is lane 0's plus `j * step`; `group`, the
/// power of two (its log) its SIMD group lane 0's value is a multiple of, where known (as `cl`'s `Steps`).
#[derive(Clone, Copy)]
struct Stride {
    step: i64,
    group: Option<u32>,
}

/// Each lanes value's `Stride`, and each uniform integer's power of two (its log) it is a multiple of: through the
/// first dimension's thread id (steps of 1, its group lane 0 a multiple of 32), sums with uniform values, products
/// and shifts by constants, casts, and a shift or mask that takes the group's lane bits away (`cl`'s `group_bin`).
fn strides(f: &Func) -> (Vec<Option<Stride>>, Vec<u32>) {
    let n = f.insts.len();
    let mut st: Vec<Option<Stride>> = vec![None; n];
    let mut al = vec![0u32; n];
    let int = |m: M| !m.float() && !m.is_agg() && m != M::B;
    // A uniform integer constant, through integer casts that keep it.
    let konst = |mut x: V| loop {
        let i = f.inst(x);
        match i.op {
            O::Const if i.shape == Shape::Uniform => return Some(crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32)),
            O::Cast if i.shape == Shape::Uniform && int(i.m) && int(M(i.b)) => x = i.a,
            _ => return None,
        }
    };
    for b in crate::ssa::rpo(f) {
        for &x in &f.blocks[b].insts {
            let i = *f.inst(x);
            if !int(i.m) {
                continue;
            }
            let lanes = i.shape == Shape::Lanes;
            match i.op {
                O::Const => al[x as usize] = konst(x).map_or(0, |k| k.trailing_zeros()),
                O::Lid if lanes && konst(i.a) == Some(0) => st[x as usize] = Some(Stride { step: 1, group: Some(5) }),
                O::Cast if int(M(i.b)) => {
                    st[x as usize] = st[i.a as usize];
                    al[x as usize] = al[i.a as usize];
                }
                O::Bin => {
                    let op = crate::k::Op::of(u32::from(i.sub));
                    let (ka, kb) = (konst(i.a), konst(i.b));
                    use crate::k::Op;
                    if lanes {
                        let r = match op {
                            Op::Add => [(i.a, i.b), (i.b, i.a)].into_iter().find_map(|(s, u)| {
                                let s = st[s as usize]?;
                                (f.inst(u).shape == Shape::Uniform).then(|| Stride { step: s.step, group: s.group.map(|g| g.min(al[u as usize])) })
                            }),
                            Op::Mul => [(i.a, kb), (i.b, ka)].into_iter().find_map(|(s, c)| {
                                let (s, c) = (st[s as usize]?, c?);
                                Some(Stride { step: s.step.wrapping_mul(c as i64), group: s.group.map(|g| (g + c.trailing_zeros()).min(64)) })
                            }),
                            Op::Shl => st[i.a as usize].zip(kb.filter(|&k| k < 64)).map(|(s, k)| Stride { step: s.step.wrapping_shl(k as u32), group: s.group.map(|g| (g + k as u32).min(64)) }),
                            Op::Shr | Op::And => st[i.a as usize].zip(kb).and_then(|(s, k)| {
                                let bits = if op == Op::Shr { k as u32 } else { (k + 1).trailing_zeros() };
                                let fits = s.step >= 0 && bits < 63 && (s.step as i128) * 31 < (1i128 << bits) && s.group? >= bits;
                                if !fits || (op == Op::And && !(k + 1).is_power_of_two()) {
                                    return None;
                                }
                                Some(if op == Op::Shr { Stride { step: 0, group: Some(s.group? - bits) } } else { Stride { step: s.step, group: Some(64) } })
                            }),
                            _ => None,
                        };
                        st[x as usize] = r;
                    } else {
                        al[x as usize] = match op {
                            Op::Add => al[i.a as usize].min(al[i.b as usize]),
                            Op::Mul => (al[i.a as usize] + al[i.b as usize]).min(64),
                            Op::Shl => kb.map_or(0, |k| (al[i.a as usize] + k as u32).min(64)),
                            _ => 0,
                        };
                    }
                }
                _ => {}
            }
        }
    }
    (st, al)
}

/// Function `f`'s pressure at each width.
pub fn of_func(ssa: &Ssa, f: &Func) -> FuncPressure {
    let n = f.insts.len();
    let nb = f.blocks.len();
    let (depth, inner, bodies) = depths(f);
    let freq: Vec<f64> = depth.iter().map(|&d| TRIP.powi(d as i32)).collect();
    let (stride, _) = strides(f);
    // Each block's values read before it defines them (`gen`) and those it defines (its parameters among them).
    let mut gen_ = vec![Bits::new(n); nb];
    let mut def = vec![Bits::new(n); nb];
    let mut fp = FuncPressure::default();
    let mut work = vec![[0.0; 8]; nb];
    for (b, blk) in f.blocks.iter().enumerate() {
        for &p in &blk.params {
            def[b].set(p);
        }
        for &x in &blk.insts {
            for u in reads(f, x) {
                if !def[b].has(u) {
                    gen_[b].set(u);
                }
            }
            def[b].set(x);
            let i = f.inst(x);
            let fr = freq[b];
            let lanes = |u: u32| f.inst(u).shape == Shape::Lanes;
            // A lanes access: as `cl` lowers it, by its address's steps (one address; contiguous lanes of 4 or 8
            // bytes; lanes of 1 or 2 some bytes apart), else a lane at a time.
            let access = |eb: u32| match stride[i.a as usize] {
                Some(s) if s.step == 0 && i.op == O::Load => Some(false),
                Some(s) if s.step == i64::from(eb) && matches!(eb, 4 | 8) => Some(false),
                Some(s) if matches!(eb, 1 | 2) && s.step >= i64::from(eb) && s.step <= 16 => Some(true),
                _ => None,
            };
            let shift = i.op == O::Bin
                && lanes(x)
                && matches!(crate::k::Op::of(u32::from(i.sub)), crate::k::Op::Shl | crate::k::Op::Shr)
                && lanes(i.b);
            let kind = match i.op {
                O::Load | O::Store if lanes(i.a) && f.inst(i.a).op != O::FrameAddr => match access(i.m.bytes()) {
                    Some(true) => 'b',
                    Some(false) => 'l',
                    None => 'e',
                },
                // A shift by each lane's count: a shift and a multiply where its counts have steps, else a lane at
                // a time (Cranelift's vectors shift by one count).
                _ if shift => if stride[i.b as usize].is_some() { 'L' } else { 'e' },
                O::Atomic if i.shape == Shape::Lanes => 'e',
                O::Copy | O::Zero | O::Shuffle => 'e',
                // A value with no work: a constant, an argument, a parameter (a register, or one move).
                O::Const | O::Arg | O::Entry | O::Undef | O::Param | O::NoLanes | O::AllLanes => 'c',
                _ => match i.shape {
                    Shape::Lanes | Shape::Mask => 'l',
                    _ => 'o',
                },
            };
            // The block's work by part (`Work`'s order), then the function's.
            let part = match kind {
                'e' => 1,
                'b' => 2,
                'l' | 'L' => 0,
                'c' => 4,
                _ if i.op == O::Load => 5,
                // A branch on whether any lane is on (its condition a mask's reduction): `lanes_on`.
                _ if i.op == O::Br && matches!(f.inst(i.a).op, O::Any | O::AnyGroup) => 7,
                _ if matches!(i.op, O::Br | O::Jump | O::Switch | O::Halt) => 6,
                _ => 3,
            };
            work[b][part] += if kind == 'L' { 2.0 * fr } else { fr };
        }
    }
    for w in &work {
        fp.lanes += w[0];
        fp.scalar += w[1];
        fp.bytes += w[2];
        fp.other += w[3];
        fp.values += w[4];
        fp.loads += w[5];
        fp.control += w[6];
        fp.lanes_on += w[7];
    }
    fp.work = work;
    // A chunked kernel's region boundaries: the kernel's own (its callees' cross-lane operations keep it at its SIMD
    // group's lanes, `sg_lanes`, one chunk).
    let chunked = f.cross && f.body == 0;
    let dec = if chunked { crate::ssa::group_decisions(ssa, f) } else { vec![false; nb] };
    let (_, resume) = if chunked { crate::ssa::regions(f, &dec) } else { (Vec::new(), vec![false; nb]) };
    // The registers at each width the values `live` a boundary keeps take (those the region makes again apart).
    let kept = |live: &Bits| -> [f64; 6] {
        let mut r = [0.0; 6];
        for x in live.iter().filter(|&x| f.inst(x).op != O::Entry && !crate::ssa::remade(f, x)) {
            for (k, &w) in WIDTHS.iter().enumerate() {
                let c = cost(f, x, w);
                r[k] += f64::from(c.0 + c.1 + c.2);
            }
        }
        r
    };
    let succs: Vec<Vec<u32>> = (0..nb).map(|b| f.succs(b)).collect();
    let mut live_in = gen_.clone();
    let mut live_out = vec![Bits::new(n); nb];
    loop {
        let mut changed = false;
        for b in (0..nb).rev() {
            for &s in &succs[b] {
                let s = &live_in[s as usize];
                // SAFETY of the split borrow: `live_out` and `live_in` are apart.
                changed |= live_out[b].or(s);
            }
            let mut li = live_out[b].clone();
            for (a, &d) in li.0.iter_mut().zip(&def[b].0) {
                *a &= !d;
            }
            li.or(&gen_[b]);
            if li != live_in[b] {
                live_in[b] = li;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Each loop's values: those its blocks (its inner loops' among them) read or define. A value live through a loop
    // that it neither reads nor defines is spilled once, outside it, where registers run short: in the loop's
    // pressure (each block's `here`, which `lane_cost` charges each time round) only the loop's own values count.
    let mut touched: Vec<(usize, Bits)> = Vec::new();
    for (h, body) in &bodies {
        let at = match touched.iter().position(|t| t.0 == *h) {
            Some(at) => at,
            None => {
                touched.push((*h, Bits::new(n)));
                touched.len() - 1
            }
        };
        for blk in f.blocks.iter().enumerate().filter(|&(b, _)| body[b]).map(|(_, blk)| blk) {
            let t = &mut touched[at].1;
            for &p in &blk.params {
                t.set(p);
            }
            for &x in &blk.insts {
                t.set(x);
                for u in reads(f, x) {
                    t.set(u);
                }
            }
        }
    }
    // Each block backwards from what it leaves live: at each instruction, what it defines and what is live after it,
    // then what it reads in place of what it defines.
    for (b, blk) in f.blocks.iter().enumerate() {
        let own = touched.iter().find(|t| t.0 == inner[b]).map(|t| &t.1);
        let hot = |x: V| own.is_none_or(|t| t.has(x));
        let mut live = live_out[b].clone();
        // Every live value's registers (the function's peaks, `fp.at`), and the loop's own (`here`).
        let mut sum = [(0u32, 0u32, 0u32); 6];
        let mut hsum = [(0u32, 0u32, 0u32); 6];
        let add = |sum: &mut [(u32, u32, u32); 6], hsum: &mut [(u32, u32, u32); 6], x: V, sign: i32| {
            for (k, &w) in WIDTHS.iter().enumerate() {
                let c = cost(f, x, w);
                for (s, on) in [(&mut sum[k], true), (&mut hsum[k], hot(x))] {
                    if !on {
                        continue;
                    }
                    if sign > 0 {
                        *s = (s.0 + c.0, s.1 + c.1, s.2 + c.2);
                    } else {
                        *s = (s.0 - c.0, s.1 - c.1, s.2 - c.2);
                    }
                }
            }
        };
        for x in live.iter() {
            add(&mut sum, &mut hsum, x, 1);
        }
        let mut here = [Pressure::default(); 6];
        let note = |sum: &[(u32, u32, u32); 6], hsum: &[(u32, u32, u32); 6], fp: &mut FuncPressure, here: &mut [Pressure; 6]| {
            for k in 0..6 {
                let p = &mut fp.at[k];
                (p.vec, p.int, p.float) = (p.vec.max(sum[k].0), p.int.max(sum[k].1), p.float.max(sum[k].2));
                let p = &mut here[k];
                (p.vec, p.int, p.float) = (p.vec.max(hsum[k].0), p.int.max(hsum[k].1), p.float.max(hsum[k].2));
            }
        };
        note(&sum, &hsum, &mut fp, &mut here);
        for &x in blk.insts.iter().rev() {
            if !live.has(x) {
                // Defined, not read after: live at its definition only.
                live.set(x);
                add(&mut sum, &mut hsum, x, 1);
            }
            note(&sum, &hsum, &mut fp, &mut here);
            live.clear(x);
            add(&mut sum, &mut hsum, x, -1);
            if f.inst(x).op == O::Call {
                fp.across.push((f.inst(x).a, std::array::from_fn(|k| sum[k].0 + sum[k].2)));
                fp.calls += freq[b];
                let live_regs: [f64; 6] = std::array::from_fn(|k| f64::from(sum[k].0 + sum[k].1 + sum[k].2));
                for (r, &lr) in fp.call_regs.iter_mut().zip(&live_regs) {
                    *r += freq[b] * lr;
                }
                fp.call_sites.push((f.inst(x).a, freq[b], live_regs));
            }
            for u in reads(f, x) {
                if !live.has(u) {
                    live.set(u);
                    add(&mut sum, &mut hsum, u, 1);
                }
            }
            note(&sum, &hsum, &mut fp, &mut here);
            let n = if chunked { crate::ssa::splits(f, &dec, b, x) } else { 0 };
            if n > 0 {
                let r = kept(&live);
                fp.exchanges += freq[b] * f64::from(n);
                for (kept, rk) in fp.kept.iter_mut().zip(r) {
                    *kept += freq[b] * f64::from(n) * rk;
                }
            }
        }
        if resume[b] {
            // A join of regions: its parameters and the values live into it kept.
            let mut l = live.clone();
            for &p in &blk.params {
                l.set(p);
            }
            let r = kept(&l);
            fp.exchanges += freq[b];
            for (kept, rk) in fp.kept.iter_mut().zip(r) {
                *kept += freq[b] * rk;
            }
        }
        fp.blocks.push((freq[b], inner[b], here));
        // A loop's header: the values it carries round (its parameters), at each width.
        if bodies.iter().any(|(h, _)| *h == b) {
            let mut c = [Pressure::default(); 6];
            for &x in &blk.params {
                for (k, &w) in WIDTHS.iter().enumerate() {
                    let r = cost(f, x, w);
                    (c[k].vec, c[k].int, c[k].float) = (c[k].vec + r.0, c[k].int + r.1, c[k].float + r.2);
                }
            }
            fp.carried.push((freq[b], c));
            fp.headers.push(b);
        }
    }
    fp
}

/// A kernel's pressure: each function's.
pub fn of(ssa: &Ssa) -> Vec<FuncPressure> {
    ssa.funcs.iter().map(|f| of_func(ssa, f)).collect()
}

/// The cycles of each part of a lane's work (`LaneCost`), on the targets the JIT runs on.
#[derive(Clone, Copy, Debug)]
pub struct Weights {
    pub lanes: f64,
    pub int: f64,
    pub each: f64,
    pub moves: f64,
    pub other: f64,
    pub values: f64,
    pub loads: f64,
    pub control: f64,
    pub lanes_on: f64,
    pub spilled: f64,
    pub spilled_carried: f64,
    pub region_ops: f64,
    pub region_regs: f64,
    pub calls: f64,
    pub call_regs: f64,
}

/// The weights the width is chosen by. Fitted on the M3 (decision 0754, `width_times` and rerail-ukl-label's
/// `paths`, the profiling build): with a lanes operation at half a cycle (the unit), the uniform work's cycles
/// (`label_parents`' times at 4, 8 and 16 lanes against 32: 2.61, 1.68 and 1.28; these weights give 2.60, 1.68,
/// 1.23 with the spills apart), and the spills' at those, where each kernel's fastest width is chosen with the
/// widest margin (7.7%: `label_parents` at 32, the split-float product at 16 or 32, a kernel of few values at 8 or
/// more, one of 20 accumulators in a loop at 4). With the old weights (a uniform operation a quarter of a cycle,
/// each spill two thirds), `label_parents` ran at 4 lanes, its slowest.
pub const WEIGHTS: Weights = Weights {
    // A vector instruction, two a cycle; an integer one, four (the split-float matmul's loop at each width, its
    // instructions counted and its time measured: they add rather than overlap).
    lanes: 0.5,
    int: 0.25,
    // A lane-at-a-time access: a load or store, and at 2 lanes or more its lane's moves out of its vector and back
    // (two cycles, measured: `width_times`).
    each: 1.0 / 3.0,
    moves: 2.0,
    // A uniform operation, load or branch: with single-ballot `snarrow`/`vhigh_bits` and `each_lane`,
    // uniform control and `lanes_on` are ~1.0-1.5 cycles rather than a long scalar chain.
    other: 1.5,
    values: 0.25,
    loads: 1.5,
    control: 1.5,
    lanes_on: 1.0,
    // A register past the target's at a loop's peak: `here` already excludes values untouched by the loop, so
    // excess registers here spill/reload inside the hot loop body (`spilled`) and across back-edges (`spilled_carried`).
    spilled: 2.8,
    spilled_carried: 3.0,
    // A region boundary's chunk-loop dispatch and save/reload overhead when `w < sg_lanes`.
    region_ops: 6.0,
    region_regs: 2.0,
    // A call: its arguments, the call and return, the callee's prologue and epilogue (about 20 integer
    // instructions); a register live across it, stored and loaded.
    calls: 5.0,
    call_regs: 2.0 / 3.0,
};

/// The cost a lane of the kernel's functions at width `WIDTHS[k]`, the target's `files` (in cycles, per lane, each
/// operation and spill times how often its block runs).
pub fn lane_cost(ps: &[FuncPressure], k: usize, files: Files) -> f64 {
    lane_cost_for(ps, k, files, 32)
}

/// `lane_cost`, when the SIMD group runs at `sg_lanes` lanes (a power of two in `1..=32`): below `sg_lanes` a
/// cross-lane kernel chunks, at `sg_lanes` it does not.
pub fn lane_cost_for(ps: &[FuncPressure], k: usize, files: Files, sg_lanes: u32) -> f64 {
    lane_parts_for(ps, k, files, sg_lanes).iter().map(|c| c.cycles(&WEIGHTS)).sum()
}

/// A function's work a lane at a width (`lane_parts`), by its parts, each times how often its block runs: what
/// `Weights` gives the cycles of.
#[derive(Clone, Copy, Debug, Default)]
pub struct LaneCost {
    /// Vector instructions (a lanes operation is one of up to four lanes); at one lane, none.
    pub lanes: f64,
    /// At one lane, the lanes operations, as integer instructions.
    pub int: f64,
    /// Lane-at-a-time accesses, and at 2 lanes or more the same accesses' moves out of their vectors.
    pub each: f64,
    pub moves: f64,
    /// Uniform operations, shared by the width's lanes: those that do work, values that take none (constants,
    /// arguments, parameters), loads, branches and jumps, and branches on whether any lane is on.
    pub other: f64,
    pub values: f64,
    pub loads: f64,
    pub control: f64,
    pub lanes_on: f64,
    /// Registers past the target's, each a spill and a reload: each loop's peak each time round, the function's
    /// outside loops once.
    pub spilled: f64,
    /// Of those, the registers of the values each loop carries round (its header's parameters) past the target's,
    /// each time round.
    pub spilled_carried: f64,
    /// Below the SIMD group's lanes (`sg_lanes`), a chunked kernel's region boundaries, and the registers live across
    /// them.
    pub region_ops: f64,
    pub region_regs: f64,
    /// Calls, for each of the width's sets of lanes, and the registers live across them.
    pub calls: f64,
    pub call_regs: f64,
}

impl LaneCost {
    pub fn cycles(&self, w: &Weights) -> f64 {
        self.lanes * w.lanes
            + self.int * w.int
            + self.each * w.each
            + self.moves * w.moves
            + self.other * w.other
            + self.values * w.values
            + self.loads * w.loads
            + self.control * w.control
            + self.lanes_on * w.lanes_on
            + self.spilled * w.spilled
            + self.spilled_carried * w.spilled_carried
            + self.region_ops * w.region_ops
            + self.region_regs * w.region_regs
            + self.calls * w.calls
            + self.call_regs * w.call_regs
    }
}

/// Whether at width `WIDTHS[k]` a loop's own values (`FuncPressure::blocks`, a block in a loop) take more vector
/// registers than the target's: then its vector constants are made again in it each time round, rather than held in
/// registers it has not got (`cl`'s `remat_vector_constants`). Where they fit, a register is cheaper than an
/// instruction each time round (`width_times`: 20 accumulators at 4 lanes 31% slower with them made again).
pub fn loops_short_of_vectors(ps: &[FuncPressure], k: usize, files: Files) -> bool {
    WIDTHS[k] > 1 && ps.iter().any(|p| p.blocks.iter().any(|&(_, lp, at)| lp != usize::MAX && at[k].vec + at[k].float > files.vec))
}

/// What widths of their own could gain, at most: over the kernel's blocks, the sum of each one's cost (its work,
/// its own peak's registers past the target's and, at a loop's header, the loop's carried ones) at the one width
/// whose sum is least, and the sum of each one's at its own best width, with nothing for a change of width between
/// them.
pub fn block_bound(ps: &[FuncPressure], files: Files) -> (f64, f64) {
    let past = |p: u32, have: u32| f64::from(p.saturating_sub(have));
    let mut each = 0.0;
    let mut sums = [0.0; 6];
    let wt = &WEIGHTS;
    for p in ps {
        for (b, wk) in p.work.iter().enumerate() {
            let (fr, _, at) = p.blocks[b];
            let costs: Vec<f64> = (0..WIDTHS.len())
                .map(|k| {
                    let w = f64::from(WIDTHS[k]);
                    let over = |at: Pressure| if w == 1.0 { past(at.int, files.int) + past(at.float, files.vec) } else { past(at.vec + at.float, files.vec) + past(at.int, files.int) };
                    let wide = w >= 2.0;
                    let lanes = if wide { (wk[0] + 2.0 * wk[2]) / w.min(f64::from(register_lanes(w as u32))) * wt.lanes + wk[1] * (wt.each + wt.moves) } else { wk[0] * wt.int + (wk[1] + wk[2]) * wt.each };
                    let uniform = (wk[3] * wt.other + wk[4] * wt.values + wk[5] * wt.loads + wk[6] * wt.control + wk[7] * wt.lanes_on) / w;
                    let carried = p.headers.iter().position(|&h| h == b).map_or(0.0, |j| p.carried[j].0 * over(p.carried[j].1[k]) * wt.spilled_carried);
                    lanes + uniform + (fr * over(at[k]) * wt.spilled + carried) / w
                })
                .collect();
            for (s, c) in sums.iter_mut().zip(&costs) {
                *s += c;
            }
            each += costs.iter().copied().fold(f64::INFINITY, f64::min);
        }
    }
    (sums.iter().copied().fold(f64::INFINITY, f64::min), each)
}

/// The kernel's `LaneCost` at width `w`, its functions' summed, as a JSON object of its parts: what `Weights` are
/// fitted to (`width_times`, and rerail-ukl-label's `paths`, beside each width's measured time).
pub fn parts_json(ps: &[FuncPressure], w: u32, files: Files) -> String {
    let k = WIDTHS.iter().position(|&x| x == w).expect("a width of WIDTHS");
    let mut t = LaneCost::default();
    for c in lane_parts(ps, k, files) {
        t.lanes += c.lanes;
        t.int += c.int;
        t.each += c.each;
        t.moves += c.moves;
        t.other += c.other;
        t.values += c.values;
        t.loads += c.loads;
        t.control += c.control;
        t.lanes_on += c.lanes_on;
        t.spilled += c.spilled;
        t.spilled_carried += c.spilled_carried;
        t.region_ops += c.region_ops;
        t.region_regs += c.region_regs;
        t.calls += c.calls;
        t.call_regs += c.call_regs;
    }
    let f = [
        ("lanes", t.lanes), ("int", t.int), ("each", t.each), ("moves", t.moves), ("other", t.other), ("values", t.values),
        ("loads", t.loads), ("control", t.control), ("lanes_on", t.lanes_on), ("spilled", t.spilled), ("spilled_carried", t.spilled_carried),
        ("region_ops", t.region_ops), ("region_regs", t.region_regs), ("calls", t.calls), ("call_regs", t.call_regs),
    ];
    format!("{{{}}}", f.iter().map(|(n, v)| format!("\"{n}\":{v}")).collect::<Vec<_>>().join(","))
}

/// Each function's `LaneCost` at width `WIDTHS[k]`.
pub fn lane_parts(ps: &[FuncPressure], k: usize, files: Files) -> Vec<LaneCost> {
    lane_parts_for(ps, k, files, 32)
}

/// `lane_parts` for a SIMD group of `sg_lanes` lanes (`1..=32`).
pub fn lane_parts_for(ps: &[FuncPressure], k: usize, files: Files, sg_lanes: u32) -> Vec<LaneCost> {
    let w = WIDTHS[k];
    let keeps = keeps_callers(ps, k);
    let past = |p: u32, have: u32| f64::from(p.saturating_sub(have));
    ps.iter()
        .map(|p| {
            // Registers past the target's. Floats share the vector registers on both targets.
            let over = |at: Pressure| if w == 1 { past(at.int, files.int) + past(at.float, files.vec) } else { past(at.vec + at.float, files.vec) + past(at.int, files.int) };
            // Each loop's at its peak, and those of the values it carries round.
            let mut peak: Vec<(usize, f64, f64)> = Vec::new();
            for &(fr, lp, at) in &p.blocks {
                let x = over(at[k]);
                match peak.iter_mut().find(|r| r.0 == lp) {
                    Some(r) => r.2 = r.2.max(x),
                    None => peak.push((lp, fr, x)),
                }
            }
            let spilled: f64 = peak.iter().map(|r| r.1 * r.2).sum();
            let spilled_carried: f64 = p.carried.iter().map(|&(fr, at)| fr * over(at[k])).sum();
            // For `CallConv::PreserveAll` callees (`keeps[callee]`), the caller saves nothing and the callee saves
            // only the registers it touches (capped at the register file), not the caller's entire live set.
            let call_regs: f64 = if p.call_sites.is_empty() {
                p.call_regs[k]
            } else {
                p.call_sites
                    .iter()
                    .map(|&(callee, fr, regs)| {
                        let c = callee as usize;
                        if c < keeps.len() && keeps[c] {
                            let ca = ps[c].at[k];
                            let used = if w == 1 {
                                ca.int.min(files.int) + ca.float.min(files.vec)
                            } else {
                                (ca.vec + ca.float).min(files.vec) + ca.int.min(files.int)
                            };
                            fr * f64::from(used)
                        } else {
                            fr * regs[k]
                        }
                    })
                    .sum()
            };
            let wide = w >= 2;
            let chunked = w < sg_lanes;
            let w = f64::from(w);
            LaneCost {
                // At more than one lane a byte access some bytes apart is a window's load and its shuffle: two.
                lanes: if wide { (p.lanes + 2.0 * p.bytes) / w.min(f64::from(register_lanes(w as u32))) } else { 0.0 },
                int: if wide { 0.0 } else { p.lanes },
                each: if wide { p.scalar } else { p.scalar + p.bytes },
                moves: if wide { p.scalar } else { 0.0 },
                other: p.other / w,
                values: p.values / w,
                loads: p.loads / w,
                control: p.control / w,
                lanes_on: p.lanes_on / w,
                spilled: spilled / w,
                spilled_carried: spilled_carried / w,
                region_ops: if chunked { p.exchanges / w } else { 0.0 },
                region_regs: if chunked { p.kept[k] / w } else { 0.0 },
                calls: p.calls / w,
                call_regs: call_regs / w,
            }
        })
        .collect()
}

/// Whether each function keeps its callers' registers (`CallConv::PreserveAll`) at width `WIDTHS[k]`: wherever a
/// caller keeps a vector register live across a call of it. Saved by the caller, such a value is stored where it is
/// made and on every path after (the register allocator's spill), each round of a loop the call is in even where the
/// call is seldom made (`label_parents`' calls of `clif_f16_get`, decision 0762); saved by the callee, only the
/// registers it writes, only when it is called. The kernel's function (the entry's) never.
pub fn keeps_callers(ps: &[FuncPressure], k: usize) -> Vec<bool> {
    let mut most = vec![0u32; ps.len()];
    for p in ps {
        for &(callee, regs) in &p.across {
            if let Some(m) = most.get_mut(callee as usize) {
                *m = (*m).max(regs[k]);
            }
        }
    }
    (0..ps.len()).map(|f| f != 0 && most[f] > 0).collect()
}

/// The width a kernel runs at on a target of `files`: the least cost a lane, the widest of equal ones (fewer
/// chunks, each its call and its masks).
pub fn width(ps: &[FuncPressure], files: Files) -> u32 {
    width_for(ps, files, 32)
}

/// `width`, capped to a SIMD group of `sg_lanes` lanes (`1, 2, 4, 8, 16, 32`): never compiles wider than the
/// launch's threads per SIMD group, and avoids chunking when `w == sg_lanes`.
pub fn width_for(ps: &[FuncPressure], files: Files, sg_lanes: u32) -> u32 {
    let cap = sg_lanes.clamp(1, 32);
    let mut best = (f64::INFINITY, 1);
    for k in (0..WIDTHS.len()).rev() {
        if WIDTHS[k] > cap {
            continue;
        }
        let c = lane_cost_for(ps, k, files, cap);
        if c < best.0 {
            best = (c, WIDTHS[k]);
        }
    }
    best.1
}
