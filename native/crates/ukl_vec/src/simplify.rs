//! The SSA simplified (the design "Structs and a Lean SSA", part 2): `ssa::build` makes a function literally from the
//! vector tape, every lane's mask, every `bool` made an `int` and back, every statement's blocks. This pass folds what
//! is known, most of all the masks of a chunk whose lanes all run (`AllLanes`, the kernel's `full` instance), and drops
//! the blocks that only jump.
//!
//! - **Folding**: a cast to its operand's type, a cast of a lossless cast, the constants' arithmetic, a branch on a
//!   constant.
//! - **Masks**: `AllLanes` and `NoLanes` in `MAnd`, `MOr`, `MAndNot`, `Select`, `Any`; a mask of a constant.
//! - **Blocks**: a jump to a block that only jumps goes where it does; a jump to a block that only ends the function
//!   ends it; a block with one predecessor that jumps to it is that predecessor's; unreachable blocks go.
//! - **Values**: a block parameter every jump passes the same value is that value; a value with no effect that nothing
//!   reads goes; a value in lanes whose operands are all uniform is uniform.
//! - **Numbering**: an operation of each lane's own (no load, no cross-lane one) the same as one in a block that
//!   dominates its own, or before it in its own, of the same operands, is that one (`number`).
//! - **Shuffles**: a shuffle of a uniform value the entry block makes (the same in every chunk of the group: of the
//!   arguments and constants) is that value. Not one a branch makes: the back ends may run the group in chunks, and a
//!   chunk's shuffle then reads a lane of another, whose value that chunk has not.
//! - **Versions** (`version`, the kernel's all-lanes instance only): the first varying branch on a lane's condition,
//!   outside every loop, is tested for the whole chunk; where every lane (or none) takes it, the rest of the function
//!   runs as a copy with that condition a constant.
//!
//! No rule changes an atomic, a barrier, a cross-lane operation or a store's lanes: their masks only become `AllLanes`
//! where every lane of the chunk runs them, which the back ends take as no mask.

use std::collections::HashMap;

use crate::k::{Builtin, M, Op};
use crate::ssa::{Block, Func, Inst, NONE, O, Shape, V};

/// The most values (parameters and instructions) a version of a function's rest may copy.
const VERSION_MAX: usize = 4_000;

/// The most rounds of the rules: each round that changes something shrinks the function, so this is a guard only.
const ROUNDS: usize = 64;

/// `f` simplified until no rule applies.
pub fn simplify(f: &mut Func) {
    for _ in 0..ROUNDS {
        let mut s = S::new(f);
        let folded = s.fold();
        let numbered = s.number();
        let threaded = s.thread();
        *f = s.compact();
        if !(folded || numbered || threaded) {
            break;
        }
    }
}

/// Kernel function `kernel` for a chunk whose lanes all run: its entry's lanes every lane (`AllLanes`), simplified,
/// its first varying branch outside a loop versioned (`version`), and simplified again.
pub fn all_lanes(kernel: &Func) -> Func {
    let mut f = kernel.clone();
    for i in f.insts.iter_mut() {
        if i.op == O::Entry {
            i.op = O::AllLanes;
        }
    }
    simplify(&mut f);
    if version(&mut f) {
        simplify(&mut f);
    }
    f
}

/// Whether an operation has no effect: unread, it goes.
fn pure(op: O) -> bool {
    matches!(
        op,
        O::Const
            | O::Arg
            | O::Entry
            | O::AllLanes
            | O::NoLanes
            | O::Undef
            | O::Param
            | O::Bin
            | O::Un
            | O::Cast
            | O::Select
            | O::First
            | O::LanesAllEqual
            | O::MaskOf
            | O::MAnd
            | O::MOr
            | O::MAndNot
            | O::Any
            | O::Global
            | O::Shared
            | O::FrameAddr
            | O::Lid
            | O::Gid
            | O::Lane
            | O::GroupInfo
            | O::LaneOp
            | O::Load
            | O::Shuffle
    )
}

/// Whether type `x` holds every value of `a` (a cast to `x` and back is `a`'s value): integers (a `bool` among them)
/// of more bits, or the same type.
pub(crate) fn holds(x: M, a: M) -> bool {
    let int = |m: M| m != M::VOID && !m.float() && !m.is_agg();
    int(x) && int(a) && (x == a || x.bits() > a.bits())
}

/// `a op b` of two `small` values, where its value is theirs as unbounded integers (`None` where it may not be).
pub(crate) fn fold_bin(op: Op, a: u64, b: u64) -> Option<u64> {
    match op {
        Op::Add => Some(a + b),
        Op::Sub => a.checked_sub(b),
        Op::Mul => Some(a * b),
        Op::And => Some(a & b),
        Op::Or => Some(a | b),
        Op::Xor => Some(a ^ b),
        Op::Shl if b < 32 => Some(a << b),
        Op::Shr => Some(a >> b),
        Op::Eq => Some(u64::from(a == b)),
        Op::Ne => Some(u64::from(a != b)),
        Op::Lt => Some(u64::from(a < b)),
        Op::Le => Some(u64::from(a <= b)),
        Op::Gt => Some(u64::from(a > b)),
        Op::Ge => Some(u64::from(a >= b)),
        _ => None,
    }
}

/// Constant `v` of type `m` if it is the same value under every reading of its words: a `bool`'s 0 or 1, else an
/// integer's below its sign bit (and below 2^31).
pub(crate) fn small(v: u64, m: M) -> bool {
    if m == M::B {
        return v <= 1;
    }
    m != M::VOID && !m.float() && !m.is_agg() && v < (1 << 31) && v < (1u64 << (m.bits() - 1))
}

/// A function being simplified: its values replaced (`repl`), and the constants and lane sets of its entry block.
struct S<'a> {
    f: &'a mut Func,
    repl: Vec<V>,
    consts: HashMap<(u32, u64), V>,
}

impl<'a> S<'a> {
    fn new(f: &'a mut Func) -> Self {
        let repl = (0..f.insts.len() as V).collect();
        let mut consts = HashMap::new();
        for &x in &f.blocks[0].insts {
            let i = f.insts[x as usize];
            if i.op == O::Const {
                consts.entry((i.m.0, u64::from(i.a) | u64::from(i.b) << 32)).or_insert(x);
            }
        }
        S { f, repl, consts }
    }

    fn resolve(&self, mut x: V) -> V {
        if x == NONE {
            return NONE;
        }
        while self.repl[x as usize] != x {
            x = self.repl[x as usize];
        }
        x
    }

    fn inst(&self, x: V) -> Inst {
        self.f.insts[self.resolve(x) as usize]
    }

    /// A new value at the start of the entry block.
    fn entry_value(&mut self, i: Inst) -> V {
        let x = self.f.insts.len() as V;
        self.f.insts.push(i);
        self.repl.push(x);
        self.f.blocks[0].insts.insert(0, x);
        x
    }

    fn constant(&mut self, m: M, v: u64) -> V {
        if let Some(&x) = self.consts.get(&(m.0, v)) {
            return x;
        }
        let x = self.entry_value(Inst { op: O::Const, sub: 0, shape: Shape::Uniform, m, a: v as u32, b: (v >> 32) as u32, c: 0, d: 0 });
        self.consts.insert((m.0, v), x);
        x
    }

    /// The entry block's `AllLanes` or `NoLanes`, made if it has none.
    fn lanes(&mut self, op: O) -> V {
        if let Some(&x) = self.f.blocks[0].insts.iter().find(|&&x| self.f.insts[x as usize].op == op && self.repl[x as usize] == x) {
            return x;
        }
        self.entry_value(Inst { op, sub: 0, shape: Shape::Mask, m: M::VOID, a: 0, b: 0, c: 0, d: 0 })
    }

    fn is(&self, x: V, op: O) -> bool {
        x != NONE && self.inst(x).op == op
    }

    fn known(&self, x: V) -> Option<u64> {
        let i = self.inst(x);
        (i.op == O::Const).then(|| u64::from(i.a) | u64::from(i.b) << 32)
    }

    fn live_blocks(&self) -> Vec<bool> {
        let nb = self.f.blocks.len();
        let mut reach = vec![false; nb];
        let mut stack = vec![0usize];
        while let Some(b) = stack.pop() {
            if reach[b] || self.f.blocks[b].insts.is_empty() {
                continue;
            }
            reach[b] = true;
            stack.extend(self.f.succs(b).into_iter().map(|s| s as usize));
        }
        reach
    }

    /// Value numbering: each operation of each lane's own that is the same as one before it (in a block that dominates
    /// its own, or earlier in its own), its operands resolved, is that one. Not a load (a store may be between), nor a
    /// cross-lane operation (of the lanes running it). A `First` is, of the same value under the same lanes: its lane
    /// any one of them, the same one in both (a uniform-pointer call's dispatch takes each pointer's first lane to
    /// test, and its version the same one).
    fn number(&mut self) -> bool {
        let reach = self.live_blocks();
        let idom = crate::ssa::idoms(self.f);
        let dominates = |a: usize, mut b: usize| loop {
            if a == b {
                return true;
            }
            let p = idom[b];
            if p == b || p == usize::MAX {
                return false;
            }
            b = p;
        };
        let mut seen: HashMap<Inst, Vec<(V, usize)>> = HashMap::new();
        let mut changed = false;
        for b in crate::ssa::rpo(self.f).into_iter().filter(|&b| reach[b]) {
            for k in 0..self.f.blocks[b].insts.len() {
                let x = self.f.blocks[b].insts[k];
                if self.repl[x as usize] != x {
                    continue;
                }
                let mut i = self.f.insts[x as usize];
                let numbered = matches!(
                    i.op,
                    O::Bin | O::Un | O::Cast | O::Select | O::First | O::LanesAllEqual | O::MaskOf | O::MAnd | O::MOr | O::MAndNot | O::Any | O::Lane | O::Gid | O::Lid | O::GroupInfo | O::Global | O::Shared | O::FrameAddr | O::LaneOp
                );
                if !numbered {
                    continue;
                }
                for u in i.uses_mut() {
                    *u = self.resolve(*u);
                }
                let same = seen.entry(i).or_default();
                match same.iter().find(|&&(_, at)| dominates(at, b)) {
                    Some(&(y, _)) => {
                        self.repl[x as usize] = y;
                        changed = true;
                    }
                    None => same.push((x, b)),
                }
            }
        }
        changed
    }

    /// The folding rules, once over every value: whether one applied.
    fn fold(&mut self) -> bool {
        let mut changed = false;
        let reach = self.live_blocks();
        // Operands resolved, a jump's and a call's arguments too.
        for x in 0..self.f.insts.len() {
            let mut i = self.f.insts[x];
            for u in i.uses_mut() {
                *u = self.resolve(*u);
            }
            if matches!(i.op, O::Jump | O::Call) {
                for e in i.b..i.b + i.c {
                    let a = self.f.extra[e as usize];
                    self.f.extra[e as usize] = self.resolve(a);
                }
            }
            self.f.insts[x] = i;
        }
        // A block's parameter every jump to it passes one value (or itself) is that value.
        let nb = self.f.blocks.len();
        let mut incoming: Vec<Vec<V>> = vec![Vec::new(); nb];
        for b in (0..nb).filter(|&b| reach[b]) {
            let t = self.f.insts[*self.f.blocks[b].insts.last().expect("a terminator") as usize];
            if t.op == O::Jump {
                incoming[t.a as usize].push(t.b);
            }
        }
        for b in (1..nb).filter(|&b| reach[b]) {
            for (k, &p) in self.f.blocks[b].params.clone().iter().enumerate() {
                if self.repl[p as usize] != p {
                    continue;
                }
                let mut one = NONE;
                let mut many = false;
                for &at in &incoming[b] {
                    let a = self.resolve(self.f.extra[at as usize + k]);
                    if a == p || a == one {
                        continue;
                    }
                    if one == NONE {
                        one = a;
                    } else {
                        many = true;
                    }
                }
                if !many && one != NONE {
                    self.repl[p as usize] = one;
                    changed = true;
                }
            }
        }
        for b in (0..nb).filter(|&b| reach[b]) {
            for k in 0..self.f.blocks[b].insts.len() {
                let x = self.f.blocks[b].insts[k];
                if self.repl[x as usize] != x {
                    continue;
                }
                changed |= self.rule(x);
            }
        }
        changed | self.shapes(&reach, &incoming)
    }

    /// One value's rule: whether it applied.
    fn rule(&mut self, x: V) -> bool {
        let i = self.f.insts[x as usize];
        let all = |s: &Self, v: V| s.is(v, O::AllLanes);
        let none = |s: &Self, v: V| s.is(v, O::NoLanes);
        let to = match i.op {
            O::Cast => {
                let (from, a) = (M(i.b), self.inst(i.a));
                if from == i.m {
                    Some(i.a)
                } else if a.op == O::Cast && M(a.m.0) == from && holds(from, M(a.b)) {
                    // A cast of a lossless cast: of the first operand.
                    self.f.insts[x as usize].a = a.a;
                    self.f.insts[x as usize].b = a.b;
                    return true;
                } else if let Some(v) = self.known(i.a).filter(|&v| small(v, from)) {
                    let r = if i.m == M::B { u64::from(v != 0) } else { v };
                    small(r, i.m).then(|| self.constant(i.m, r))
                } else {
                    None
                }
            }
            O::Bin => match (self.known(i.a), self.known(i.b), Op::of(u32::from(i.sub))) {
                (Some(a), Some(b), op) if small(a, M(i.d)) && small(b, M(i.d)) => fold_bin(op, a, b).filter(|&r| small(r, i.m)).map(|r| self.constant(i.m, r)),
                // A value against itself (an integer's: a float may be NaN).
                (_, _, op) if self.resolve(i.a) == self.resolve(i.b) && !M(i.d).float() && !i.m.float() => match op {
                    Op::Eq | Op::Le | Op::Ge => Some(self.constant(i.m, 1)),
                    Op::Ne | Op::Lt | Op::Gt | Op::Sub | Op::Xor => Some(self.constant(i.m, 0)),
                    _ => None,
                },
                _ => None,
            },
            O::Un if Op::of(u32::from(i.sub)) == Op::LNot => self.known(i.a).map(|v| self.constant(i.m, u64::from(v == 0))),
            O::MaskOf => self.known(i.a).map(|v| self.lanes(if v != 0 { O::AllLanes } else { O::NoLanes })),
            O::MAnd if all(self, i.a) || i.a == i.b => Some(i.b),
            O::MAnd if all(self, i.b) => Some(i.a),
            O::MAnd if none(self, i.a) => Some(i.a),
            O::MAnd if none(self, i.b) => Some(i.b),
            O::MOr if all(self, i.a) || none(self, i.b) || i.a == i.b => Some(i.a),
            O::MOr if all(self, i.b) || none(self, i.a) => Some(i.b),
            O::MAndNot if none(self, i.b) || none(self, i.a) => Some(i.a),
            O::MAndNot if all(self, i.b) || i.a == i.b => Some(self.lanes(O::NoLanes)),
            O::Any if all(self, i.a) => Some(self.constant(i.m, 1)),
            O::Any if none(self, i.a) => Some(self.constant(i.m, 0)),
            O::Select if all(self, i.a) || i.b == i.c || self.is(i.c, O::Undef) => Some(i.b),
            O::Select if none(self, i.a) => Some(i.c),
            O::First if self.inst(i.a).shape == Shape::Uniform => Some(i.a),
            O::LanesAllEqual if self.inst(i.a).shape == Shape::Uniform => Some(self.constant(M::B, 1)),
            // A shuffle of a uniform value of the entry block (every chunk's the same): the value.
            O::Shuffle if i.sub == Builtin::SubGroupShuffle as u8 && self.inst(i.a).shape == Shape::Uniform && self.f.blocks[0].insts.contains(&self.resolve(i.a)) => Some(i.a),
            O::Br => match self.known(i.a) {
                Some(v) => {
                    let at = self.f.extra.len() as u32;
                    self.f.insts[x as usize] = Inst { op: O::Jump, sub: 0, shape: Shape::None, m: M::VOID, a: if v != 0 { i.b } else { i.c }, b: at, c: 0, d: 0 };
                    return true;
                }
                None => None,
            },
            _ => None,
        };
        match to {
            Some(y) if self.resolve(y) != x => {
                self.repl[x as usize] = self.resolve(y);
                true
            }
            _ => false,
        }
    }

    /// Values in lanes whose operands are all uniform made uniform (never the other way): whether one was.
    fn shapes(&mut self, reach: &[bool], incoming: &[Vec<V>]) -> bool {
        let mut changed = false;
        loop {
            let mut more = false;
            for b in (0..self.f.blocks.len()).filter(|&b| reach[b]) {
                for k in 0..self.f.blocks[b].params.len() {
                    let p = self.f.blocks[b].params[k];
                    if self.f.insts[p as usize].shape != Shape::Lanes || b == 0 {
                        continue;
                    }
                    let lanes = incoming[b].iter().any(|&at| {
                        let a = self.resolve(self.f.extra[at as usize + k]);
                        a != p && self.f.insts[a as usize].shape == Shape::Lanes
                    });
                    if !lanes {
                        self.f.insts[p as usize].shape = Shape::Uniform;
                        more = true;
                    }
                }
                for k in 0..self.f.blocks[b].insts.len() {
                    let x = self.f.blocks[b].insts[k] as usize;
                    let i = self.f.insts[x];
                    if i.shape != Shape::Lanes {
                        continue;
                    }
                    let lanes = |u: V| self.f.insts[self.resolve(u) as usize].shape == Shape::Lanes;
                    let uniform = match i.op {
                        O::Bin | O::Cast | O::Un | O::LaneOp => !i.uses().any(lanes),
                        O::Load => !lanes(i.a),
                        _ => false,
                    };
                    if uniform {
                        self.f.insts[x].shape = Shape::Uniform;
                        more = true;
                    }
                }
            }
            if !more {
                return changed;
            }
            changed = true;
        }
    }

    /// The block rules: whether one applied.
    fn thread(&mut self) -> bool {
        let mut changed = false;
        let nb = self.f.blocks.len();
        let reach = self.live_blocks();
        let term = |s: &Self, b: usize| *s.f.blocks[b].insts.last().expect("a terminator");
        // Each value's readers outside jumps' arguments: a block whose parameters have some is not jumped through (the
        // blocks it dominates read them).
        let mut read = vec![false; self.f.insts.len()];
        for b in (0..nb).filter(|&b| reach[b]) {
            for &x in &self.f.blocks[b].insts {
                let i = self.f.insts[x as usize];
                for u in i.uses() {
                    read[self.resolve(u) as usize] = true;
                }
                if i.op == O::Call {
                    for e in i.b..i.b + i.c {
                        read[self.resolve(self.f.extra[e as usize]) as usize] = true;
                    }
                }
            }
        }
        // Jumps' arguments read too, but a block that only jumps passing its own parameters on (it goes, its jump with
        // it).
        for b in (0..nb).filter(|&b| reach[b]) {
            let t = self.f.insts[term(self, b) as usize];
            if t.op == O::Jump {
                let lone = self.f.blocks[b].insts.len() == 1;
                for e in t.b..t.b + t.c {
                    let a = self.resolve(self.f.extra[e as usize]);
                    if !(lone && self.f.blocks[b].params.iter().any(|&p| self.resolve(p) == a)) {
                        read[a as usize] = true;
                    }
                }
            }
        }
        // A block that is only a jump, from no parameter: where it goes, and with what.
        let lone = |s: &Self, b: usize| -> Option<(u32, u32, u32)> {
            let blk = &s.f.blocks[b];
            let t = s.f.insts[*blk.insts.last()? as usize];
            (b != 0 && blk.params.is_empty() && blk.insts.len() == 1 && t.op == O::Jump && t.a as usize != b).then_some((t.a, t.b, t.c))
        };
        // A block that only ends the function, from no parameter.
        let ends = |s: &Self, b: usize| -> Option<Inst> {
            let blk = &s.f.blocks[b];
            let t = s.f.insts[*blk.insts.last()? as usize];
            (blk.params.is_empty() && blk.insts.len() == 1 && matches!(t.op, O::Ret | O::Halt)).then_some(t)
        };
        for b in (0..nb).filter(|&b| reach[b]) {
            let x = term(self, b);
            let t = self.f.insts[x as usize];
            match t.op {
                O::Jump => {
                    // Through blocks that only jump, at most each once, their parameters the arguments they get (a
                    // jump's other arguments are defined before its block, so before the jumps to it).
                    let mut to = t.a;
                    let mut args: Vec<V> = self.f.extra[t.b as usize..][..t.c as usize].iter().map(|&a| self.resolve(a)).collect();
                    let mut seen = vec![to];
                    loop {
                        let blk = &self.f.blocks[to as usize];
                        let Some(&last) = blk.insts.last() else { break };
                        let j = self.f.insts[last as usize];
                        if to == 0 || blk.insts.len() != 1 || j.op != O::Jump || seen.contains(&j.a) || blk.params.iter().any(|&p| read[p as usize]) {
                            break;
                        }
                        let params = blk.params.clone();
                        args = self.f.extra[j.b as usize..][..j.c as usize]
                            .iter()
                            .map(|&a| {
                                let a = self.resolve(a);
                                params.iter().position(|&p| self.resolve(p) == a).map_or(a, |k| args[k])
                            })
                            .collect();
                        to = j.a;
                        seen.push(to);
                    }
                    if to != t.a {
                        let at = self.f.extra.len() as u32;
                        let n = args.len() as u32;
                        self.f.extra.extend(args);
                        self.f.insts[x as usize] = Inst { a: to, b: at, c: n, ..t };
                        changed = true;
                    }
                    if let Some(e) = ends(self, self.f.insts[x as usize].a as usize) {
                        self.f.insts[x as usize] = e;
                        changed = true;
                    }
                }
                O::Br => {
                    // Both sides only jump to one block with the same arguments: a jump.
                    if let (Some((p, pa, pn)), Some((q, qa, qn))) = (lone(self, t.b as usize), lone(self, t.c as usize))
                        && p == q
                        && pn == qn
                        && (0..pn).all(|k| self.resolve(self.f.extra[(pa + k) as usize]) == self.resolve(self.f.extra[(qa + k) as usize]))
                    {
                        self.f.insts[x as usize] = Inst { op: O::Jump, sub: 0, shape: Shape::None, m: M::VOID, a: p, b: pa, c: pn, d: 0 };
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        // A block whose one predecessor jumps to it: that predecessor's.
        let reach = self.live_blocks();
        let mut preds = vec![0u32; nb];
        for b in (0..nb).filter(|&b| reach[b]) {
            for s in self.f.succs(b) {
                preds[s as usize] += 1;
            }
        }
        for b in (0..nb).filter(|&b| reach[b]) {
            loop {
                if self.f.blocks[b].insts.is_empty() {
                    break;
                }
                let x = term(self, b);
                let t = self.f.insts[x as usize];
                let to = t.a as usize;
                if t.op != O::Jump || to == 0 || to == b || preds[to] != 1 {
                    break;
                }
                let params = std::mem::take(&mut self.f.blocks[to].params);
                for (k, p) in params.into_iter().enumerate() {
                    self.repl[p as usize] = self.resolve(self.f.extra[(t.b + k as u32) as usize]);
                }
                let insts = std::mem::take(&mut self.f.blocks[to].insts);
                self.f.blocks[b].insts.pop();
                self.f.blocks[b].insts.extend(insts);
                changed = true;
            }
        }
        changed
    }

    /// The function renumbered: reachable blocks in order, their live parameters and values, dead values (no effect,
    /// no use) dropped, every operand its replacement's.
    fn compact(self) -> Func {
        let f = &*self.f;
        let nb = f.blocks.len();
        let reach = self.live_blocks();
        let mut jumps_to: Vec<Vec<V>> = vec![Vec::new(); nb];
        for b in (0..nb).filter(|&b| reach[b]) {
            let x = *f.blocks[b].insts.last().expect("a terminator");
            if f.insts[x as usize].op == O::Jump {
                jumps_to[f.insts[x as usize].a as usize].push(x);
            }
        }
        let mut block_of = vec![u32::MAX; f.insts.len()];
        for b in (0..nb).filter(|&b| reach[b]) {
            for &x in f.blocks[b].params.iter().chain(&f.blocks[b].insts) {
                block_of[x as usize] = b as u32;
            }
        }
        let mut used = vec![false; f.insts.len()];
        let mut work: Vec<V> = Vec::new();
        for b in (0..nb).filter(|&b| reach[b]) {
            work.extend(f.blocks[b].insts.iter().copied().filter(|&x| self.repl[x as usize] == x && !pure(f.insts[x as usize].op)));
        }
        while let Some(x) = work.pop() {
            let x = self.resolve(x);
            if used[x as usize] {
                continue;
            }
            used[x as usize] = true;
            let i = f.insts[x as usize];
            work.extend(i.uses());
            if i.op == O::Call {
                work.extend(f.extra[i.b as usize..][..i.c as usize].iter().copied());
            }
            if i.op == O::Param {
                let b = block_of[x as usize] as usize;
                for &j in &jumps_to[b] {
                    let ji = f.insts[j as usize];
                    work.push(f.extra[(ji.b + i.a) as usize]);
                }
            }
        }
        let mut num = vec![NONE; f.insts.len()];
        let mut bnum = vec![u32::MAX; nb];
        let mut blocks: Vec<Block> = Vec::new();
        for b in (0..nb).filter(|&b| reach[b]) {
            bnum[b] = blocks.len() as u32;
            blocks.push(Block::default());
        }
        let mut insts: Vec<Inst> = Vec::new();
        // Each block's kept parameters: their indices in its old ones.
        let mut kept: Vec<Vec<u32>> = vec![Vec::new(); nb];
        for b in (0..nb).filter(|&b| reach[b]) {
            let nbk = bnum[b] as usize;
            for &p in &f.blocks[b].params {
                if self.repl[p as usize] != p || !used[p as usize] {
                    continue;
                }
                let mut i = f.insts[p as usize];
                kept[b].push(i.a);
                i.a = blocks[nbk].params.len() as u32;
                num[p as usize] = insts.len() as V;
                blocks[nbk].params.push(insts.len() as V);
                insts.push(i);
            }
            for &x in &f.blocks[b].insts {
                if self.repl[x as usize] != x || !(used[x as usize] || f.insts[x as usize].op.terminates()) {
                    continue;
                }
                num[x as usize] = insts.len() as V;
                blocks[nbk].insts.push(insts.len() as V);
                insts.push(f.insts[x as usize]);
            }
        }
        let map = |x: V| -> V {
            if x == NONE {
                return NONE;
            }
            let y = num[self.resolve(x) as usize];
            assert!(y != NONE, "{}: value {x} is used but not kept", f.name);
            y
        };
        let mut extra = Vec::new();
        for b in (0..nb).filter(|&b| reach[b]) {
            for k in 0..blocks[bnum[b] as usize].insts.len() {
                let y = blocks[bnum[b] as usize].insts[k] as usize;
                let mut i = insts[y];
                let old = i;
                for u in i.uses_mut() {
                    *u = map(*u);
                }
                match i.op {
                    O::Jump => {
                        let at = extra.len() as u32;
                        for &k in &kept[old.a as usize] {
                            extra.push(map(f.extra[(old.b + k) as usize]));
                        }
                        i.a = bnum[old.a as usize];
                        i.b = at;
                        i.c = kept[old.a as usize].len() as u32;
                    }
                    O::Br => {
                        i.b = bnum[old.b as usize];
                        i.c = bnum[old.c as usize];
                    }
                    O::Switch => {
                        let at = extra.len() as u32;
                        for t in f.extra[old.b as usize..][..3 * old.c as usize].chunks(3) {
                            extra.extend_from_slice(&[t[0], t[1], bnum[t[2] as usize]]);
                        }
                        extra.push(bnum[f.extra[(old.b + 3 * old.c) as usize] as usize]);
                        i.b = at;
                    }
                    O::Call => {
                        let at = extra.len() as u32;
                        for e in old.b..old.b + old.c {
                            extra.push(map(f.extra[e as usize]));
                        }
                        extra.push(f.extra[(old.b + old.c) as usize]);
                        i.b = at;
                    }
                    _ => {}
                }
                insts[y] = i;
            }
        }
        for blk in &blocks {
            for &p in &blk.params {
                insts[p as usize].a = blk.params.iter().position(|&q| q == p).expect("its block's parameter") as u32;
            }
        }
        Func { insts, blocks, extra, ..f.clone() }
    }
}

/// The first varying branch of `f` on a lane's condition (`Br` on `Any(MaskOf(c))`, `c` in lanes) that no loop holds,
/// versioned: tested for the whole chunk, the rest of the function copied with `c` a constant. Where the branch's then
/// side is the larger, the copy is the one where every lane takes it (`c` true, `MaskOf(c)` every lane), entered when no
/// lane fails the test; otherwise the one where no lane does (`c` false), entered from the branch's else side. Whether
/// it versioned one.
pub fn version(f: &mut Func) -> bool {
    if f.cross {
        return false;
    }
    let nb = f.blocks.len();
    let reach = |f: &Func, from: u32| -> Vec<bool> {
        let mut r = vec![false; nb];
        let mut stack = vec![from as usize];
        while let Some(b) = stack.pop() {
            if !r[b] {
                r[b] = true;
                stack.extend(f.succs(b).into_iter().map(|s| s as usize));
            }
        }
        r
    };
    let size = |f: &Func, r: &[bool], not: &[bool]| -> usize { (0..nb).filter(|&b| r[b] && !not[b]).map(|b| f.blocks[b].params.len() + f.blocks[b].insts.len()).sum() };
    for bk in crate::ssa::rpo(f) {
        let t = *f.blocks[bk].insts.last().expect("a terminator");
        let br = f.insts[t as usize];
        if br.op != O::Br || f.insts[br.a as usize].op != O::Any {
            continue;
        }
        let m = f.insts[br.a as usize].a;
        if f.insts[m as usize].op != O::MaskOf {
            continue;
        }
        let c = f.insts[m as usize].a;
        if f.insts[c as usize].shape != Shape::Lanes {
            continue;
        }
        let (rt, re) = (reach(f, br.b), reach(f, br.c));
        if rt[bk] || re[bk] {
            continue;
        }
        let every = size(f, &rt, &re) >= size(f, &re, &rt);
        let region = if every { rt } else { re };
        if size(f, &region, &vec![false; nb]) > VERSION_MAX {
            return false;
        }
        let mut s = S::new(f);
        let k = s.constant(s.f.insts[c as usize].m, u64::from(every));
        let lanes = s.lanes(if every { O::AllLanes } else { O::NoLanes });
        let all = s.lanes(O::AllLanes);
        let mut vmap: HashMap<V, V> = HashMap::from([(c, k), (m, lanes)]);
        // The copy's blocks, then their values.
        let mut bmap = vec![u32::MAX; nb];
        for b in (0..nb).filter(|&b| region[b]) {
            bmap[b] = s.f.blocks.len() as u32;
            s.f.blocks.push(Block::default());
        }
        for b in (0..nb).filter(|&b| region[b]) {
            let nbk = bmap[b] as usize;
            for x in s.f.blocks[b].params.clone().into_iter().chain(s.f.blocks[b].insts.clone()) {
                let y = s.f.insts.len() as V;
                s.f.insts.push(s.f.insts[x as usize]);
                s.repl.push(y);
                vmap.insert(x, y);
                if s.f.insts[x as usize].op == O::Param {
                    s.f.blocks[nbk].params.push(y);
                } else {
                    s.f.blocks[nbk].insts.push(y);
                }
            }
        }
        let copies: Vec<V> = (0..nb).filter(|&b| region[b]).flat_map(|b| s.f.blocks[bmap[b] as usize].params.iter().chain(&s.f.blocks[bmap[b] as usize].insts).copied().collect::<Vec<_>>()).collect();
        for y in copies {
            let mut i = s.f.insts[y as usize];
            for u in i.uses_mut() {
                let v = *u;
                *u = *vmap.get(&v).unwrap_or(&v);
            }
            match i.op {
                O::Jump | O::Call => {
                    let at = s.f.extra.len() as u32;
                    for e in i.b..i.b + i.c {
                        let a = s.f.extra[e as usize];
                        s.f.extra.push(*vmap.get(&a).unwrap_or(&a));
                    }
                    if i.op == O::Call {
                        s.f.extra.push(s.f.extra[(i.b + i.c) as usize]);
                    } else {
                        i.a = bmap[i.a as usize];
                    }
                    i.b = at;
                }
                O::Br => {
                    i.b = bmap[i.b as usize];
                    i.c = bmap[i.c as usize];
                }
                O::Switch => {
                    let at = s.f.extra.len() as u32;
                    for j in 0..i.c {
                        let w = &s.f.extra[(i.b + 3 * j) as usize..][..3];
                        let (lo, hi, to) = (w[0], w[1], w[2]);
                        s.f.extra.extend_from_slice(&[lo, hi, bmap[to as usize]]);
                    }
                    let d = s.f.extra[(i.b + 3 * i.c) as usize];
                    s.f.extra.push(bmap[d as usize]);
                    i.b = at;
                }
                _ => {}
            }
            s.f.insts[y as usize] = i;
        }
        if every {
            // `bk`: a lane outside `m`, the general branch (`g`); none, the copy (`e`).
            let out = s.f.insts.len() as V;
            s.f.insts.push(Inst { op: O::MAndNot, sub: 0, shape: Shape::Mask, m: M::VOID, a: all, b: m, c: 0, d: 0 });
            let any = out + 1;
            let bool_m = s.f.insts[br.a as usize].m;
            s.f.insts.push(Inst { op: O::Any, sub: 0, shape: Shape::Uniform, m: bool_m, a: out, b: 0, c: 0, d: 0 });
            let test = any + 1;
            let (g, e) = (s.f.blocks.len() as u32, s.f.blocks.len() as u32 + 1);
            s.f.insts.push(Inst { op: O::Br, sub: 0, shape: Shape::None, m: M::VOID, a: any, b: g, c: e, d: out });
            let jump = test + 1;
            let at = s.f.extra.len() as u32;
            s.f.insts.push(Inst { op: O::Jump, sub: 0, shape: Shape::None, m: M::VOID, a: bmap[br.b as usize], b: at, c: 0, d: 0 });
            s.repl.extend([out, any, test, jump]);
            s.f.blocks.push(Block { params: Vec::new(), insts: vec![t] });
            s.f.blocks.push(Block { params: Vec::new(), insts: vec![jump] });
            let blk = &mut s.f.blocks[bk].insts;
            blk.pop();
            blk.extend([out, any, test]);
        } else {
            s.f.insts[t as usize].c = bmap[br.c as usize];
        }
        *f = s.compact();
        return true;
    }
    false
}

/// Whether `i` is a strictly pure, non-trapping operation safe to hoist out of a loop into its preheader.
fn hoist_ok(i: Inst) -> bool {
    match i.op {
        O::Const
        | O::Global
        | O::Shared
        | O::FrameAddr
        | O::Lid
        | O::Gid
        | O::Lane
        | O::GroupInfo
        | O::Un
        | O::Cast
        | O::Select
        | O::MaskOf
        | O::MAnd
        | O::MOr
        | O::MAndNot
        | O::Any
        | O::Bits
        | O::LanesAllEqual => true,
        O::Bin => !matches!(Op::of(u32::from(i.sub)), Op::Div | Op::Rem),
        _ => false,
    }
}

/// Loop-invariant code motion (LICM) for natural loops with a unique non-loop preheader:
/// hoists strictly pure, non-trapping loop-invariant operations (e.g. `FrameAddr`, `Global`,
/// invariant index/offset arithmetic, casts, and masks) before the preheader's terminator.
pub fn hoist(f: &mut Func) -> bool {
    let nb = f.blocks.len();
    if nb < 2 {
        return false;
    }
    let idom = crate::ssa::idoms(f);
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); nb];
    for bk in 0..nb {
        for to in f.succs(bk) {
            let to = to as usize;
            if !preds[to].contains(&bk) {
                preds[to].push(bk);
            }
        }
    }
    let dom = |mut a: usize, b: usize| -> bool {
        loop {
            if a == b {
                return true;
            }
            if a == 0 || idom[a] == a {
                return false;
            }
            a = idom[a];
        }
    };
    // Collect natural loops keyed by header: `(header, body_set)`.
    let mut loops: Vec<(usize, Vec<bool>)> = Vec::new();
    for h in 1..nb {
        let tails: Vec<usize> = preds[h].iter().copied().filter(|&p| dom(p, h)).collect();
        if tails.is_empty() {
            continue;
        }
        let mut body = vec![false; nb];
        body[h] = true;
        let mut stack = tails;
        while let Some(u) = stack.pop() {
            if !body[u] {
                body[u] = true;
                for &p in &preds[u] {
                    if !body[p] {
                        stack.push(p);
                    }
                }
            }
        }
        loops.push((h, body));
    }
    if loops.is_empty() {
        return false;
    }
    // Sort innermost loops first (smallest body size) so values hoist cleanly out of nested loops.
    loops.sort_by_key(|(_, b)| b.iter().filter(|&&x| x).count());

    // Map each SSA value to its defining block.
    let mut def_blk = vec![usize::MAX; f.insts.len()];
    for (bk, b) in f.blocks.iter().enumerate() {
        for &p in &b.params {
            def_blk[p as usize] = bk;
        }
        for &x in &b.insts {
            def_blk[x as usize] = bk;
        }
    }

    let mut changed = false;
    for (h, body) in loops {
        let preheaders: Vec<usize> = preds[h].iter().copied().filter(|&p| !body[p]).collect();
        if preheaders.len() != 1 {
            continue;
        }
        let pre = preheaders[0];
        if f.blocks[pre].insts.is_empty() {
            continue;
        }
        // Iterate to fixpoint inside this loop so chains of invariant ops hoist in definition order.
        loop {
            let mut moved_any = false;
            for bk in 0..nb {
                if !body[bk] {
                    continue;
                }
                let n = f.blocks[bk].insts.len();
                if n <= 1 {
                    continue;
                }
                let mut keep = Vec::with_capacity(n);
                for idx in 0..n - 1 {
                    let x = f.blocks[bk].insts[idx];
                    let inst = f.insts[x as usize];
                    if hoist_ok(inst)
                        && crate::ssa::reads(f, x).into_iter().all(|u| {
                            let db = def_blk[u as usize];
                            db != usize::MAX && !body[db]
                        })
                    {
                        let pos = f.blocks[pre].insts.len() - 1;
                        f.blocks[pre].insts.insert(pos, x);
                        def_blk[x as usize] = pre;
                        moved_any = true;
                        changed = true;
                    } else {
                        keep.push(x);
                    }
                }
                keep.push(f.blocks[bk].insts[n - 1]);
                f.blocks[bk].insts = keep;
            }
            if !moved_any {
                break;
            }
        }
    }
    changed
}

/// Identifies a constant-offset local frame slot: `(frame_base, byte_offset, uniform_addr)`.
fn frame_slot(f: &Func, addr: V) -> Option<(u32, i64, bool)> {
    let i = f.insts[addr as usize];
    match i.op {
        O::FrameAddr => Some((i.a, 0, i.shape == Shape::Uniform)),
        O::Bin if Op::of(u32::from(i.sub)) == Op::Add => {
            let (a, b) = (f.insts[i.a as usize], f.insts[i.b as usize]);
            if a.op == O::FrameAddr && b.op == O::Const {
                let off = (u64::from(b.a) | (u64::from(b.b) << 32)) as i64;
                Some((a.a, off, a.shape == Shape::Uniform))
            } else if b.op == O::FrameAddr && a.op == O::Const {
                let off = (u64::from(a.a) | (u64::from(a.b) << 32)) as i64;
                Some((b.a, off, b.shape == Shape::Uniform))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Intra-block store-to-load forwarding for exact-match constant-offset `FrameAddr` slots:
/// eliminates redundant reloads of freshly stored frame values when no intervening store/call/copy
/// can alias the slot.
pub fn forward_frame(f: &mut Func) -> bool {
    let mut s = S::new(f);
    let mut changed = false;
    for bk in 0..s.f.blocks.len() {
        // Maps `addr_v` -> `(slot_key, elem_type, stored_val, store_mask)`.
        type LiveSlot = ((u32, i64, bool), M, V, V);
        let mut live: HashMap<V, LiveSlot> = HashMap::new();
        let insts = s.f.blocks[bk].insts.clone();
        for x in insts {
            let i = s.f.insts[x as usize];
            match i.op {
                O::Store => {
                    let addr = s.resolve(i.a);
                    let val = s.resolve(i.b);
                    let mask = s.resolve(i.c);
                    let m = i.m;
                    let sz = i64::from(m.bytes());
                    if let Some(key @ (b2, o2, u2)) = frame_slot(s.f, addr) {
                        live.retain(|_, &mut ((b1, o1, u1), m1, _, _)| {
                            if b1 != b2 || u1 != u2 {
                                return false;
                            }
                            let sz1 = i64::from(m1.bytes());
                            o1 + sz1 <= o2 || o2 + sz <= o1
                        });
                        if !m.is_agg() && s.f.insts[val as usize].m == m {
                            live.insert(addr, (key, m, val, mask));
                        }
                    } else {
                        live.clear();
                    }
                }
                O::Load => {
                    let addr = s.resolve(i.a);
                    let lmask = s.resolve(i.b);
                    if let Some(&(_, sm, val, smask)) = live.get(&addr) {
                        let covers = smask == lmask || s.f.insts[smask as usize].op == O::AllLanes;
                        let same_shape = s.f.insts[val as usize].shape == i.shape;
                        if sm == i.m && covers && same_shape {
                            s.repl[x as usize] = val;
                            changed = true;
                        }
                    }
                }
                O::Call | O::Copy | O::Zero | O::Atomic | O::Bar | O::SgBar => {
                    live.clear();
                }
                _ => {}
            }
        }
    }
    if changed {
        *f = s.compact();
    }
    changed
}
