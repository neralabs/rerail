//! Woven frames: a lane's frame variable laid out word by word across the lanes, so that a place at one offset in
//! every lane's copy is one run of words, which a vector reads or writes whole.
//!
//! The SSA lays a lane's variable of `size` bytes at offset `off` as the frame's `W` lanes' copies one after another:
//! lane `j`'s byte `b` at `off W + j size + b`, a field of every lane a stride apart (a gather, a scatter). Woven, byte
//! `b` of lane `j` is at `off W + (b & !3) W + 4 j + (b & 3)`: word `b / 4` of the lanes is `W` words in a row, a 64-bit
//! field's two words two such runs (its low halves, then its high halves: the registers' order).
//!
//! A woven address is still each lane's true address of its byte, so a read or a write of at most 4 bytes in one word
//! is as it was. What changes is an offset from it (`p + c`: `c`'s words a run apart), a read or write of 8 bytes (two
//! words, a run apart), and a copy (word by word). So a variable is woven where every use of its address is one of
//! those, which this pass rewrites, or a call that passes it to a pointer argument woven too: then the argument is
//! the lanes' base, one for the SIMD group (lane `j`'s at it plus `4 j`), and the callee's reads of it vectors too.
//! A structure a call returns is in the callee's frame (its slot), which its caller reads: woven in both or neither.
//!
//! Which are woven: every frame variable, result slot and pointer argument in lanes starts woven, and a use this pass
//! cannot rewrite (the address stored, cast, compared with a number, returned, its first lane taken, passed where an
//! argument is not woven) takes back its class: those whose addresses meet (a select, a join, a call's argument, a
//! copy) are one class (union-find), woven or not.

use std::collections::{HashMap, HashSet};

use crate::k::{M, Op};
use crate::run::W;
use crate::ssa::{Func, Inst, NONE, O, Shape, Ssa, V};

/// A memory operation's `d` where its addresses are woven (`Load`, `Store`, `Copy`, `Zero`).
pub const WOVEN: u32 = 1;

/// A woven word's run: the next word of a lane is `W` lanes' words on.
pub const RUN: u64 = 4 * W as u64;

/// What a woven address's place may be: a frame variable (its function, offset and size: the kernel's versions
/// share theirs), or a function's pointer argument.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Root {
    Var(usize, u32, u32),
    Arg(usize, u32),
}

/// A value that is a woven address (if its class is): its class, whether it is the lanes' base plus `4 j` (a uniform
/// base, `strided`) rather than each lane's own, and its byte's offset in its word, where known.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Class {
    node: usize,
    strided: bool,
    lo: Option<u32>,
}

/// The classes: union-find over the roots, each class woven unless refuted.
#[derive(Default)]
struct Classes {
    nodes: HashMap<Root, usize>,
    parent: Vec<usize>,
    bad: Vec<bool>,
    /// Why classes were refuted, by reason (`RERAIL_UKL_WEAVE_TRACE`).
    why: HashMap<&'static str, usize>,
}

impl Classes {
    fn node(&mut self, r: Root) -> usize {
        if let Some(&n) = self.nodes.get(&r) {
            return n;
        }
        let n = self.parent.len();
        self.parent.push(n);
        self.bad.push(false);
        self.nodes.insert(r, n);
        n
    }

    fn find(&mut self, mut n: usize) -> usize {
        while self.parent[n] != n {
            self.parent[n] = self.parent[self.parent[n]];
            n = self.parent[n];
        }
        n
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.parent[b] = a;
            self.bad[a] |= self.bad[b];
        }
    }

    fn refute(&mut self, n: usize, why: &'static str) {
        let r = self.find(n);
        if !self.bad[r] {
            self.bad[r] = true;
            *self.why.entry(why).or_default() += 1;
        }
    }

    fn woven(&mut self, n: usize) -> bool {
        let r = self.find(n);
        !self.bad[r]
    }
}

/// Byte `b`'s place past its variable's lane 0's (woven): its word's run, its lane's word, its byte in it.
fn wov(b: i64) -> i64 {
    (b & !3).wrapping_mul(W as i64).wrapping_add(b & 3)
}

/// Whether integer value `q` is a multiple of 4 by its make (a constant, a product, a shift, a sum of such).
fn mult4(f: &Func, q: V, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let i = f.inst(q);
    match i.op {
        O::Const => (u64::from(i.a) | u64::from(i.b) << 32) % 4 == 0,
        O::Cast if !i.m.float() && !M(i.b).float() && i.m.bytes() >= M(i.b).bytes() => mult4(f, i.a, depth + 1),
        O::Bin => {
            let k = |x: V| (f.inst(x).op == O::Const).then(|| u64::from(f.inst(x).a) | u64::from(f.inst(x).b) << 32);
            match Op::of(u32::from(i.sub)) {
                Op::Mul => k(i.a).is_some_and(|c| c % 4 == 0) || k(i.b).is_some_and(|c| c % 4 == 0) || mult4(f, i.a, depth + 1) || mult4(f, i.b, depth + 1),
                Op::Shl => k(i.b).is_some_and(|c| (2..64).contains(&c)) || mult4(f, i.a, depth + 1),
                Op::Add | Op::Sub => mult4(f, i.a, depth + 1) && mult4(f, i.b, depth + 1),
                Op::And => k(i.a).is_some_and(|c| c % 4 == 0) || k(i.b).is_some_and(|c| c % 4 == 0),
                _ => false,
            }
        }
        _ => false,
    }
}

/// A constant's value (sign-extended where its type is signed).
fn konst(f: &Func, x: V) -> Option<i64> {
    let i = f.inst(x);
    (i.op == O::Const).then(|| crate::ops::norm(i.m, u64::from(i.a) | u64::from(i.b) << 32) as i64)
}

/// The pointer offset `+ q` (or `- q`) as an address of a woven byte at `lo` in its word moves it: the offset's
/// make, and the byte's place after.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// A constant: its woven move.
    Const(i64),
    /// A multiple of 4: `q` runs.
    Words,
    /// Any offset from the start of a word: its words' runs and its bytes.
    Bytes,
}

fn step(f: &Func, q: V, sub: bool, lo: Option<u32>) -> Option<(Step, Option<u32>)> {
    if let Some(c) = konst(f, q) {
        let c = if sub { c.wrapping_neg() } else { c };
        return match lo {
            Some(l) => {
                let to = i64::from(l).wrapping_add(c);
                Some((Step::Const(wov(to).wrapping_sub(i64::from(l))), Some((to & 3) as u32)))
            }
            None if c % 4 == 0 => Some((Step::Const(wov(c)), None)),
            None => None,
        };
    }
    if sub {
        return None;
    }
    if mult4(f, q, 0) {
        return Some((Step::Words, lo));
    }
    (lo == Some(0)).then_some((Step::Bytes, None))
}

/// Whether an access of `m` at a woven address whose byte is at `lo` in its word stays in its word, or is a 64-bit
/// integer's two words.
fn fits(m: M, lo: Option<u32>) -> bool {
    if m.is_agg() || m == M::VOID {
        return false;
    }
    let n = m.bytes();
    match lo {
        Some(l) => (n <= 4 && l + n <= 4) || (n == 8 && l == 0 && !m.float()),
        None => n == 1,
    }
}

/// A root as every kernel's build of a function knows it: the function version's key (`keys`), and its variable's
/// offset and size, or its argument's index (`u32::MAX` and it).
pub type Place = (u64, u32, u32);

/// The places refuted (`refuted`): in a library of many kernels' functions, a function's text is one for all of
/// them, so a place refuted in one kernel is refuted in every one (`weave`'s `pre`).
pub type Refuted = HashSet<Place>;

/// Each function's key: its version's name, arguments, result and instructions (but the functions it calls, which
/// each kernel numbers its own way): alike for one function's version in every kernel. Two versions alike in all
/// that are refuted together, which costs only a weaving.
fn keys(ssa: &Ssa) -> Vec<u64> {
    use std::hash::{Hash, Hasher};
    ssa.funcs
        .iter()
        .chain(std::iter::once(&ssa.full))
        .map(|f| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            f.name.hash(&mut h);
            f.args.hash(&mut h);
            f.ret.hash(&mut h);
            f.slot.hash(&mut h);
            for i in &f.insts {
                let mut i = *i;
                if i.op == O::Call {
                    i.a = 0;
                }
                i.hash(&mut h);
            }
            f.blocks.len().hash(&mut h);
            h.finish()
        })
        .collect()
}

fn place(keys: &[u64], r: Root) -> Place {
    match r {
        Root::Var(g, o, s) => (keys[g], o, s),
        Root::Arg(g, a) => (keys[g], u32::MAX, a),
    }
}

/// The places of `ssa` not woven, `pre`'s refuted too.
pub fn refuted(ssa: &Ssa, pre: &Refuted) -> Refuted {
    let (mut cs, _) = analyse(ssa, pre);
    let keys = keys(ssa);
    let roots: Vec<(Root, usize)> = cs.nodes.iter().map(|(r, &n)| (*r, n)).collect();
    roots.into_iter().filter(|&(_, n)| !cs.woven(n)).map(|(r, _)| place(&keys, r)).collect()
}

/// The classes of `ssa`'s values, and each function's values' classes (the kernel's all-lanes version's last).
fn analyse(ssa: &Ssa, pre: &Refuted) -> (Classes, Vec<Vec<Option<Class>>>) {
    let full = ssa.funcs.len();
    let mut cs = Classes::default();
    // Each function's values' classes, the kernel's all-lanes version's last.
    let mut all: Vec<Vec<Option<Class>>> = Vec::with_capacity(full + 1);
    let mut unmatched: HashSet<u32> = HashSet::new();
    for fi in 0..=full {
        let f = if fi == full { &ssa.full } else { &ssa.funcs[fi] };
        let cls = classify(ssa, fi, f, &mut cs, &mut unmatched);
        all.push(cls);
    }
    // A frame's variables whose bytes meet (one place's two types, a place used again): one class.
    let mut vars: Vec<(usize, u32, u32, usize)> = cs.nodes.iter().filter_map(|(r, &n)| if let Root::Var(g, o, s) = *r { Some((g, o, s, n)) } else { None }).collect();
    vars.sort_unstable();
    for w in 0..vars.len() {
        let (g, o, s, n) = vars[w];
        for &(h, p, _, m) in &vars[w + 1..] {
            if h != g || p >= o + s {
                break;
            }
            cs.union(n, m);
        }
    }
    // A slot read no call's slot was found for: every slot of its size taken back.
    for (g, f) in ssa.funcs.iter().enumerate() {
        if let Some((s, size)) = f.slot
            && unmatched.contains(&size)
            && let Some(&n) = cs.nodes.get(&Root::Var(g, s, size))
        {
            cs.refute(n, "a slot read of no call found");
        }
    }
    if !pre.is_empty() {
        let keys = keys(ssa);
        let roots: Vec<(Root, usize)> = cs.nodes.iter().map(|(r, &n)| (*r, n)).collect();
        for (r, n) in roots {
            if pre.contains(&place(&keys, r)) {
                cs.refute(n, "refuted in another kernel");
            }
        }
    }
    (cs, all)
}

/// Weaves `ssa`'s frames where it can (the module's doc), but `pre`'s places.
pub fn weave(ssa: &mut Ssa, pre: &Refuted) {
    let full = ssa.funcs.len();
    let (mut cs, all) = analyse(ssa, pre);
    if std::env::var("RERAIL_UKL_WEAVE_TRACE").is_ok() {
        let roots: Vec<(Root, usize)> = cs.nodes.iter().map(|(r, &n)| (*r, n)).collect();
        let (mut vars, mut args) = ((0, 0), (0, 0));
        for (r, n) in roots {
            let w = cs.woven(n);
            let t = if matches!(r, Root::Var(..)) { &mut vars } else { &mut args };
            if w {
                t.0 += 1;
            } else {
                t.1 += 1;
            }
        }
        let mut why: Vec<_> = cs.why.iter().collect();
        why.sort();
        eprintln!("WEAVE {}: vars {} woven, {} not; args {} woven, {} not; refuted {why:?}", ssa.funcs[0].name, vars.0, vars.1, args.0, args.1);
    }
    // Each function's arguments whether woven (the kernel's never: it has no callers).
    let arg_woven = |cs: &mut Classes, g: usize, a: u32| g != 0 && g != full && cs.nodes.get(&Root::Arg(g, a)).copied().is_some_and(|n| cs.woven(n));
    let callee_woven: Vec<Vec<bool>> = (0..full).map(|g| (0..ssa.funcs[g].args.len() as u32).map(|a| arg_woven(&mut cs, g, a)).collect()).collect();
    for (fi, cls) in all.into_iter().enumerate() {
        let woven_args = callee_woven.get(fi).cloned().unwrap_or_default();
        let f = if fi == full { &mut ssa.full } else { &mut ssa.funcs[fi] };
        rewrite(f, &cls, &mut cs, &woven_args, &callee_woven);
    }
}

/// The kernel's (`0`, its all-lanes version's too) or the function's own variable's root.
fn var_root(fi: usize, full: usize, off: u32, size: u32) -> Root {
    Root::Var(if fi == full { 0 } else { fi }, off, size)
}

/// Function `fi`'s values' classes; the uses no rewrite makes take theirs back.
fn classify(ssa: &Ssa, fi: usize, f: &Func, cs: &mut Classes, unmatched: &mut HashSet<u32>) -> Vec<Option<Class>> {
    let full = ssa.funcs.len();
    let kernel = fi == 0 || fi == full;
    let n = f.insts.len();
    let mut cls: Vec<Option<Class>> = vec![None; n];
    let shape = |x: V| f.inst(x).shape;
    // Each block parameter's sources: its jumps' arguments.
    let mut sources: HashMap<V, Vec<V>> = HashMap::new();
    for blk in &f.blocks {
        let Some(&t) = blk.insts.last() else { continue };
        let i = f.inst(t);
        if i.op == O::Jump {
            let to = &f.blocks[i.a as usize].params;
            for (k, &y) in f.args_of(i).iter().enumerate() {
                if let Some(&p) = to.get(k) {
                    sources.entry(p).or_default().push(y);
                }
            }
        }
    }
    // A call's frame advance and callee, for its result slot's read (`FrameAddr` of no variable).
    let calls: Vec<(u32, usize)> = f.insts.iter().filter(|i| i.op == O::Call).map(|i| (f.extra[(i.b + i.c) as usize], i.a as usize)).collect();
    let in_params = |off: u32, size: u32| kernel && ssa.params.iter().any(|&(o, m)| o < off + size && off < o + m.bytes().max(1));
    let join_lo = |a: Option<u32>, b: Option<u32>| if a == b { a } else { None };
    loop {
        let mut changed = false;
        for blk in &f.blocks {
            for &x in blk.params.iter().chain(&blk.insts) {
                let i = *f.inst(x);
                let c = match i.op {
                    O::FrameAddr if i.d != 0 => {
                        let (off, size) = (i.d - 1, i.b);
                        let node = cs.node(var_root(fi, full, off, size));
                        let inner = i.a.wrapping_sub(off * W as u32);
                        if i.shape != Shape::Lanes {
                            cs.refute(node, "a variable one for the lanes");
                            None
                        } else if off % 4 != 0 || size % 4 != 0 || size == 0 || inner > size || in_params(off, size) {
                            cs.refute(node, "a variable not of words");
                            None
                        } else {
                            Some(Class { node, strided: true, lo: Some(inner & 3) })
                        }
                    }
                    O::FrameAddr if i.shape == Shape::Lanes => {
                        // A call's result, at its callee's slot: each call whose callee's slot it is.
                        let mut node = None;
                        for &(adv, g) in &calls {
                            if let Some((s, size)) = ssa.funcs.get(g).and_then(|c| c.slot)
                                && size == i.b
                                && (adv + s) * W as u32 == i.a
                            {
                                let m = cs.node(Root::Var(g, s, size));
                                if let Some(o) = node {
                                    cs.union(o, m);
                                }
                                node = Some(m);
                            }
                        }
                        if node.is_none() {
                            unmatched.insert(i.b);
                        }
                        node.map(|node| Class { node, strided: true, lo: Some(0) })
                    }
                    O::Arg if !kernel && i.m == M::PTR && i.shape == Shape::Lanes => Some(Class { node: cs.node(Root::Arg(fi, i.a)), strided: true, lo: Some(0) }),
                    O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => {
                        let sub = Op::of(u32::from(i.sub)) == Op::Sub;
                        match (cls[i.a as usize], cls[i.b as usize]) {
                            (Some(a), Some(b)) => {
                                cs.union(a.node, b.node);
                                cs.refute(a.node, "two addresses' sum or difference");
                                None
                            }
                            (Some(p), None) => match step(f, i.b, sub, p.lo) {
                                Some((_, lo)) => Some(Class { node: p.node, strided: p.strided && shape(i.b) == Shape::Uniform, lo }),
                                None => {
                                    cs.refute(p.node, "an offset across words");
                                    None
                                }
                            },
                            (None, Some(p)) if !sub => match step(f, i.a, false, p.lo) {
                                Some((_, lo)) => Some(Class { node: p.node, strided: p.strided && shape(i.a) == Shape::Uniform, lo }),
                                None => {
                                    cs.refute(p.node, "an offset across words");
                                    None
                                }
                            },
                            (None, Some(p)) => {
                                cs.refute(p.node, "a number less an address");
                                None
                            }
                            (None, None) => None,
                        }
                    }
                    O::Select => match (cls[i.b as usize], cls[i.c as usize]) {
                        (Some(a), Some(b)) => {
                            cs.union(a.node, b.node);
                            Some(Class { node: a.node, strided: false, lo: join_lo(a.lo, b.lo) })
                        }
                        (Some(a), None) | (None, Some(a)) => {
                            cs.refute(a.node, "a select of another address");
                            None
                        }
                        (None, None) => None,
                    },
                    O::Param => {
                        let srcs = sources.get(&x).map(Vec::as_slice).unwrap_or(&[]);
                        let got: Vec<Class> = srcs.iter().filter(|&&y| y != x).filter_map(|&y| cls.get(y as usize).copied().flatten()).collect();
                        if let Some(first) = got.first().copied() {
                            let mut c = Class { node: first.node, strided: false, lo: first.lo };
                            for g in &got[1..] {
                                cs.union(c.node, g.node);
                                c.lo = join_lo(c.lo, g.lo);
                            }
                            if srcs.iter().any(|&y| y != x && cls.get(y as usize).copied().flatten().is_none()) {
                                // Not yet classed, or another address: refuted at the fixed point's end.
                            }
                            Some(c)
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if c != cls[x as usize] {
                    cls[x as usize] = c;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    // The uses: each a rewrite's, or its class taken back.
    let get = |x: V| if x == NONE { None } else { cls.get(x as usize).copied().flatten() };
    for (&p, srcs) in &sources {
        if let Some(c) = get(p)
            && srcs.iter().any(|&y| y != p && get(y).is_none())
        {
            cs.refute(c.node, "a join with another address");
        }
    }
    for blk in &f.blocks {
        for &x in &blk.insts {
            let i = *f.inst(x);
            let bad = |cs: &mut Classes, y: V, why: &'static str| {
                if let Some(c) = get(y) {
                    cs.refute(c.node, why);
                }
            };
            match i.op {
                O::Load => {
                    if let Some(c) = get(i.a)
                        && (i.shape != Shape::Lanes || !fits(i.m, c.lo))
                    {
                        cs.refute(c.node, "a read across words");
                    }
                    bad(cs, i.b, "a mask");
                }
                O::Store => {
                    if let Some(c) = get(i.a)
                        && !fits(i.m, c.lo)
                    {
                        cs.refute(c.node, "a write across words");
                    }
                    bad(cs, i.b, "an address stored");
                    bad(cs, i.c, "a mask");
                }
                O::Copy | O::Zero => {
                    let copy = i.op == O::Copy;
                    let bytes = i.m.0;
                    let (t, s) = (get(i.a), if copy { get(i.b) } else { None });
                    let whole = |c: Option<Class>| c.is_some_and(|c| c.lo == Some(0)) && bytes.is_multiple_of(4);
                    match (t, s) {
                        (Some(a), Some(b)) if whole(t) && whole(s) => cs.union(a.node, b.node),
                        (Some(a), None) if !copy && whole(t) => {
                            let _ = a;
                        }
                        _ => {
                            bad(cs, i.a, "a copy of another layout");
                            if copy {
                                bad(cs, i.b, "a copy of another layout");
                            }
                        }
                    }
                }
                O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => {}
                O::Bin if Op::of(u32::from(i.sub)).compares() => {}
                O::Select => bad(cs, i.a, "an address as a condition"),
                O::Call => {
                    let g = i.a as usize;
                    for (k, &y) in f.args_of(&i).iter().enumerate() {
                        let takes = g != 0 && ssa.funcs.get(g).is_some_and(|h| h.args.get(k) == Some(&(M::PTR, Shape::Lanes)));
                        let Some(c) = get(y) else {
                            // Another address (a buffer's, one for the lanes): the argument is not woven.
                            if takes {
                                let a = cs.node(Root::Arg(g, k as u32));
                                cs.refute(a, "an argument of another address");
                            }
                            continue;
                        };
                        if takes && c.strided && c.lo == Some(0) {
                            let a = cs.node(Root::Arg(g, k as u32));
                            cs.union(c.node, a);
                        } else {
                            cs.refute(c.node, if takes { "an argument not the lanes' base" } else { "an argument not in lanes" });
                            // The argument too: an address each lane's own (`cols[k]`, `k` in lanes) is no base.
                            if takes {
                                let a = cs.node(Root::Arg(g, k as u32));
                                cs.refute(a, "an argument not the lanes' base");
                            }
                        }
                    }
                }
                O::Jump | O::FrameAddr | O::Arg | O::Param => {}
                _ => {
                    for y in i.uses() {
                        bad(cs, y, match i.op {
                            O::Ret => "returned",
                            O::First => "a first lane's",
                            O::Cast => "cast",
                            _ => "another use",
                        });
                    }
                }
            }
        }
    }
    cls
}

/// A new instruction, at the end of `f`'s values.
fn push(f: &mut Func, op: O, sub: u8, m: M, shape: Shape, [a, b, c, d]: [u32; 4]) -> V {
    f.insts.push(Inst { op, sub, shape, m, a, b, c, d });
    (f.insts.len() - 1) as V
}

fn konst_ptr(f: &mut Func, x: i64) -> V {
    let x = x as u64;
    push(f, O::Const, 0, M::PTR, Shape::Uniform, [x as u32, (x >> 32) as u32, 0, 0])
}

fn bin(f: &mut Func, op: Op, shape: Shape, a: V, b: V) -> V {
    push(f, O::Bin, op as u8, M::PTR, shape, [a, b, NONE, M::PTR.0])
}

/// How a strided woven address is made: a frame address (its first lane's offset), a woven argument's lanes (its
/// base), an offset's sum.
#[derive(Clone, Copy)]
enum Made {
    Frame(u32),
    Base(V),
    Add(V, V),
}

/// Strided woven address `x`'s base, made after it where not yet.
fn base_of(f: &mut Func, x: V, made: &HashMap<V, Made>, base: &mut HashMap<V, V>, after: &mut HashMap<V, Vec<V>>) -> V {
    if let Some(&b) = base.get(&x) {
        return b;
    }
    let b = match *made.get(&x).expect("a strided woven address's make") {
        Made::Base(u) => u,
        Made::Frame(a) => push(f, O::FrameAddr, 0, M::PTR, Shape::Uniform, [a, 0, 1, 0]),
        Made::Add(p, d) => {
            let bp = base_of(f, p, made, base, after);
            bin(f, Op::Add, Shape::Uniform, bp, d)
        }
    };
    if !matches!(made[&x], Made::Base(_)) {
        after.entry(x).or_default().push(b);
    }
    base.insert(x, b);
    b
}

/// `f`'s woven addresses rewritten (the module's doc).
fn rewrite(f: &mut Func, cls: &[Option<Class>], cs: &mut Classes, woven_args: &[bool], callee_woven: &[Vec<bool>]) {
    let woven: Vec<bool> = cls.iter().map(|c| c.is_some_and(|c| cs.woven(c.node))).collect();
    if !woven.iter().any(|&w| w) {
        return;
    }
    let is = |x: V| x != NONE && woven.get(x as usize).copied().unwrap_or(false);
    let mut before: HashMap<V, Vec<V>> = HashMap::new();
    let mut after: HashMap<V, Vec<V>> = HashMap::new();
    // How each strided woven value is made, for its base (lane 0's address, uniform) where a call passes it.
    let mut made: HashMap<V, Made> = HashMap::new();
    let mut base: HashMap<V, V> = HashMap::new();
    // An argument woven: its lanes' base, and each lane's address made of it (`fp`'s lanes' `4 j` past the base).
    let mut replaced: HashMap<V, V> = HashMap::new();
    let order: Vec<V> = f.blocks.iter().flat_map(|b| b.insts.iter().copied()).collect();
    for &x in &order {
        let i = f.insts[x as usize];
        match i.op {
            O::FrameAddr if is(x) => {
                let a = if i.d != 0 {
                    let off = (i.d - 1) * W as u32;
                    let inner = i.a - off;
                    off + wov(i64::from(inner)) as u32
                } else {
                    i.a
                };
                f.insts[x as usize].a = a;
                f.insts[x as usize].b = 4;
                made.insert(x, Made::Frame(a));
            }
            O::Arg if woven_args.get(i.a as usize).copied().unwrap_or(false) && is(x) => {
                f.insts[x as usize].shape = Shape::Uniform;
                f.args[i.a as usize].1 = Shape::Uniform;
                let fa = push(f, O::FrameAddr, 0, M::PTR, Shape::Lanes, [0, 4, 0, 0]);
                let fu = push(f, O::FrameAddr, 0, M::PTR, Shape::Uniform, [0, 0, 1, 0]);
                let off = bin(f, Op::Sub, Shape::Uniform, x, fu);
                let p = bin(f, Op::Add, Shape::Lanes, fa, off);
                after.entry(x).or_default().extend([fa, fu, off, p]);
                replaced.insert(x, p);
                base.insert(p, x);
                made.insert(p, Made::Base(x));
            }
            _ => {}
        }
    }
    // Each use of a woven argument: its lanes' addresses.
    if !replaced.is_empty() {
        let skip: HashSet<V> = replaced.values().flat_map(|&p| [p, f.insts[p as usize].b]).collect();
        for y in 0..f.insts.len() as V {
            if skip.contains(&y) {
                continue;
            }
            let i = &mut f.insts[y as usize];
            let op = i.op;
            for u in i.uses_mut() {
                if let Some(&p) = replaced.get(u) {
                    *u = p;
                }
            }
            if matches!(op, O::Jump | O::Call) {
                let (at, n) = (f.insts[y as usize].b as usize, f.insts[y as usize].c as usize);
                for e in &mut f.extra[at..at + n] {
                    if let Some(&p) = replaced.get(e) {
                        *e = p;
                    }
                }
            }
        }
    }
    let is = |x: V| is(x) || replaced.values().any(|&p| p == x);
    let lo_of = |x: V| cls.get(x as usize).copied().flatten().and_then(|c| c.lo);
    for &x in &order {
        let i = f.insts[x as usize];
        match i.op {
            O::Bin if is(x) && i.m == M::PTR => {
                // `p + q`: `q`'s woven move.
                let sub = Op::of(u32::from(i.sub)) == Op::Sub;
                let (p, q, p_first) = if is(i.a) { (i.a, i.b, true) } else { (i.b, i.a, false) };
                let p_lo = if replaced.values().any(|&r| r == p) { Some(0) } else { lo_of(p) };
                let Some((st, _)) = step(f, q, sub, p_lo) else { continue };
                let qs = f.inst(q).shape;
                let mut new = Vec::new();
                let q_ptr = |f: &mut Func, made: &mut Vec<V>| {
                    let qm = f.inst(q).m;
                    if qm == M::PTR {
                        q
                    } else {
                        let c = push(f, O::Cast, 0, M::PTR, qs, [q, qm.0, 0, 0]);
                        made.push(c);
                        c
                    }
                };
                let d = match st {
                    Step::Const(c) => {
                        let k = konst_ptr(f, c);
                        new.push(k);
                        k
                    }
                    Step::Words => {
                        let qp = q_ptr(f, &mut new);
                        let s = konst_ptr(f, i64::from(W.trailing_zeros()));
                        let d = bin(f, Op::Shl, qs, qp, s);
                        new.extend([s, d]);
                        d
                    }
                    Step::Bytes => {
                        let qp = q_ptr(f, &mut new);
                        let hi = konst_ptr(f, !3);
                        let t1 = bin(f, Op::And, qs, qp, hi);
                        let s = konst_ptr(f, i64::from(W.trailing_zeros()));
                        let t2 = bin(f, Op::Shl, qs, t1, s);
                        let three = konst_ptr(f, 3);
                        let t3 = bin(f, Op::And, qs, qp, three);
                        let d = bin(f, Op::Or, qs, t2, t3);
                        new.extend([hi, t1, s, t2, three, t3, d]);
                        d
                    }
                };
                before.entry(x).or_default().extend(new);
                let j = &mut f.insts[x as usize];
                j.sub = Op::Add as u8;
                if p_first {
                    j.b = d;
                } else {
                    j.a = p;
                    j.b = d;
                }
                if made.contains_key(&p) && f.inst(d).shape == Shape::Uniform && f.inst(x).shape == Shape::Lanes {
                    made.insert(x, Made::Add(p, d));
                }
            }
            O::Load | O::Zero if is(i.a) => f.insts[x as usize].d = WOVEN,
            O::Store if is(i.a) => f.insts[x as usize].d = WOVEN,
            O::Copy if is(i.a) && is(i.b) => f.insts[x as usize].d = WOVEN,
            O::Call => {
                let g = i.a as usize;
                let (at, n) = (i.b as usize, i.c as usize);
                for k in 0..n {
                    let y = f.extra[at + k];
                    if is(y) && callee_woven.get(g).and_then(|w| w.get(k)).copied().unwrap_or(false) {
                        let b = base_of(f, y, &made, &mut base, &mut after);
                        f.extra[at + k] = b;
                    }
                }
            }
            _ => {}
        }
    }
    for blk in &mut f.blocks {
        let mut out = Vec::with_capacity(blk.insts.len());
        for &x in &blk.insts {
            if let Some(b) = before.get(&x) {
                out.extend_from_slice(b);
            }
            out.push(x);
            if let Some(a) = after.get(&x) {
                out.extend_from_slice(a);
            }
        }
        blk.insts = out;
    }
}

/// Each woven 64-bit load and store as its two words' (`RUN` apart: the low halves' run, then the high halves'), for
/// a back end that reads and writes a word run as a vector (the JIT's): the address is each lane's true address of its
/// low word, so each word's access is as an unwoven one of 4 bytes.
pub fn split_wide(ssa: &mut Ssa) {
    let n = ssa.funcs.len();
    for fi in 0..=n {
        let f = if fi == n { &mut ssa.full } else { &mut ssa.funcs[fi] };
        split_wide_in(f);
    }
}

fn split_wide_in(f: &mut Func) {
    let mut before: HashMap<V, Vec<V>> = HashMap::new();
    let order: Vec<V> = f.blocks.iter().flat_map(|b| b.insts.iter().copied()).collect();
    let as_bits = crate::k::Builtin::As as u8;
    for x in order {
        let i = f.insts[x as usize];
        if i.d != WOVEN || !matches!(i.op, O::Load | O::Store) || i.m.bytes() != 8 || i.m.is_agg() {
            continue;
        }
        let mut new = Vec::new();
        let ashape = f.inst(i.a).shape;
        let run = konst_ptr(f, RUN as i64);
        let hi_at = bin(f, Op::Add, ashape, i.a, run);
        let c32 = push(f, O::Const, 0, M::U64, Shape::Uniform, [32, 0, 0, 0]);
        new.extend([run, hi_at, c32]);
        if i.op == O::Load {
            let s = i.shape;
            let lo = push(f, O::Load, 0, M::U32, s, [i.a, i.b, 0, WOVEN]);
            let hi = push(f, O::Load, 0, M::U32, s, [hi_at, i.b, 0, WOVEN]);
            let lo64 = push(f, O::Cast, 0, M::U64, s, [lo, M::U32.0, 0, 0]);
            let hi64 = push(f, O::Cast, 0, M::U64, s, [hi, M::U32.0, 0, 0]);
            let up = push(f, O::Bin, Op::Shl as u8, M::U64, s, [hi64, c32, NONE, M::U64.0]);
            new.extend([lo, hi, lo64, hi64, up]);
            // The load itself the value made of them, its uses unchanged.
            f.insts[x as usize] = if i.m == M::U64 {
                crate::ssa::Inst { op: O::Bin, sub: Op::Or as u8, shape: s, m: M::U64, a: up, b: lo64, c: NONE, d: M::U64.0 }
            } else {
                let or = push(f, O::Bin, Op::Or as u8, M::U64, s, [up, lo64, NONE, M::U64.0]);
                new.push(or);
                if i.m.float() {
                    crate::ssa::Inst { op: O::LaneOp, sub: as_bits, shape: s, m: i.m, a: or, b: NONE, c: M::U64.0, d: NONE }
                } else {
                    crate::ssa::Inst { op: O::Cast, sub: 0, shape: s, m: i.m, a: or, b: M::U64.0, c: 0, d: 0 }
                }
            };
        } else {
            let s = f.inst(i.b).shape;
            let bits = if i.m == M::U64 {
                i.b
            } else if i.m.float() {
                let y = push(f, O::LaneOp, as_bits, M::U64, s, [i.b, NONE, i.m.0, NONE]);
                new.push(y);
                y
            } else {
                let y = push(f, O::Cast, 0, M::U64, s, [i.b, i.m.0, 0, 0]);
                new.push(y);
                y
            };
            let lo = push(f, O::Cast, 0, M::U32, s, [bits, M::U64.0, 0, 0]);
            let down = push(f, O::Bin, Op::Shr as u8, M::U64, s, [bits, c32, NONE, M::U64.0]);
            let hi = push(f, O::Cast, 0, M::U32, s, [down, M::U64.0, 0, 0]);
            let st = push(f, O::Store, 0, M::U32, Shape::None, [i.a, lo, i.c, WOVEN]);
            new.extend([lo, down, hi, st]);
            f.insts[x as usize] = crate::ssa::Inst { op: O::Store, sub: 0, shape: i.shape, m: M::U32, a: hi_at, b: hi, c: i.c, d: WOVEN };
        }
        before.insert(x, new);
    }
    if before.is_empty() {
        return;
    }
    for blk in &mut f.blocks {
        let mut out = Vec::with_capacity(blk.insts.len());
        for &x in &blk.insts {
            if let Some(b) = before.get(&x) {
                out.extend_from_slice(b);
            }
            out.push(x);
        }
        blk.insts = out;
    }
}
