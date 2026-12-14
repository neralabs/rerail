//! A kernel's SSA (decision 0567, step 3): its vector tape as functions of blocks of values, each value defined once,
//! for the compiled back ends (Cranelift's, Rust's) to make vector code of.
//!
//! - **Values** are typed (`M`'s scalar types; an aggregate's value is its address, a pointer) and shaped: uniform (one
//!   for the SIMD group: a scalar register), lanes (one a lane: a vector), or a mask (the lanes in a set). A value's
//!   shape follows from its operands' (a uniform operand of a lanes operation is splatted where it is used), so a
//!   uniform computation stays scalar wherever it is.
//! - **Variables are SSA values.** A lane's variable whose address is never taken, read and written whole, is no
//!   frame memory: each write a new value, joined at blocks' parameters (Braun et al., "Simple and efficient
//!   construction of SSA form"). The frame keeps the variables that are addressed. A write under a mask that is not
//!   the function's entry's is a `Select` of the new lanes over the old.
//! - **Masks are SSA values too**: the lanes running (`CUR`) and those that took a `break`, a `continue`, a `return`
//!   or ended. A uniform branch is a branch; a varying one sets the running lanes for each side, each side skipped
//!   when it has none (`Any`), as the code tape's lowering does (`code`), whose semantics this keeps.
//! - **A call is its callee's instructions** in its caller, its locals past its caller's region in the frame, its
//!   result and its returned lanes variables of its own, unless the callee is declared `noinline`
//!   (`lower::Func::called`): then a function, its arguments values (uniform where every call's context has them so),
//!   its result a value, under the lanes that call; the call's extra words its arguments, then the frame's advance.
//! - **Cross-lane operations** (a ballot, a shuffle, a reduction, an agreed branch's check, a barrier, a poll, a call
//!   of a function that has one) are marked: the back ends run the code between them at a width of their choosing.
//!
//! The SSA is a derived fact written once into its tape (`Ssa::tape`); the back ends read it there.

use std::collections::{HashMap, HashSet};

use crate::Error;
use crate::k::{Builder, Builtin, CHECK, Kind, Level, M, NO_SLOT, Op, Tape, View};
use crate::run::W;

type R<T> = Result<T, Error>;

/// A function's signature as its lowering takes it: its arguments' variables and types, which are uniform, and its
/// result's type.
struct FnSig<'a> {
    args: &'a [(u32, M)],
    uni: &'a [bool],
    ret: M,
}

/// An instruction as the entry block's values are found by it (`in_entry`): its operation, sub-operation, type and
/// operands.
type EntryKey = (O, u8, u32, u32, u32, u32, u32);

/// A value: its index in its function.
pub type V = u32;

/// No value.
pub const NONE: V = u32::MAX;

/// A fresh temporary's uninitialized marker in `Fb::defs`: stops `read_in` from walking into enclosing blocks
/// without allocating an `Undef`/`NoLanes` instruction unless read.
const UNINIT: V = u32::MAX - 1;

/// A value's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Shape {
    /// No value (an effect, a terminator).
    None,
    /// One for the SIMD group.
    Uniform,
    /// One a lane.
    Lanes,
    /// A set of lanes.
    Mask,
}

/// An operation. Operands are values unless said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum O {
    /// `[low, high]` (words): a uniform constant.
    Const,
    /// `[k]` (a word): the function's argument `k`.
    Arg,
    /// The lanes the function runs under.
    Entry,
    /// No lanes.
    NoLanes,
    /// Every lane of the chunk running the function (its all-lanes instance's entry: `Ssa::full`).
    AllLanes,
    /// A value never set (a variable read before its first write): any.
    Undef,
    /// `[k]` (a word): its block's parameter `k`.
    Param,
    /// `[a, b, mask]`, sub the `Op`, `d` the operands' type: `a op b` (a comparison's a `bool`); `mask` (else `NONE`)
    /// an integer division's running lanes.
    Bin,
    /// `[a]`, sub the `Op`.
    Un,
    /// `[a, from]` (`from` an `M`'s word): `a` converted to `m`.
    Cast,
    /// `[mask, a, b]`: `a`'s lanes in `mask`, `b`'s elsewhere.
    Select,
    /// `[x, mask]`: the first lane of `mask`'s value of `x` (a lane in the chunk running it: `x` is the same in every
    /// lane of `mask`, or the code takes any one, as a varying `switch`'s round does).
    First,
    /// `[x]`: the lanes whose `x` is not 0 (`x` a `bool`'s lanes).
    MaskOf,
    /// `[m, n]`: `m & n`.
    MAnd,
    /// `[m, n]`: `m | n`.
    MOr,
    /// `[m, n]`: `m & !n`.
    MAndNot,
    /// `[m]`: whether `m` has a lane in the chunk running it (a skip of code with none).
    Any,
    /// `[m]`: whether `m` has a lane in the SIMD group (cross-lane).
    AnyGroup,
    /// `[m]`: `m`'s lanes as bits, a `u32` (a ballot; cross-lane).
    Bits,
    /// `[offset]` (a word): the program's constant memory's address.
    Global,
    /// `[offset]` (a word): the group's threadgroup memory's address.
    Shared,
    /// `[base, stride]` (words): each lane's variable's address in the frame, `fp + base + lane * stride`.
    FrameAddr,
    /// `[address, mask]`: the value of `m` at the address (one for the SIMD group at a uniform one).
    Load,
    /// `[address, x, mask]`: `x` stored at the address, the mask's lanes in order.
    Store,
    /// `[to, from, mask]`, sub-word `bytes` in `m`'s place: each lane's bytes copied.
    Copy,
    /// `[address, mask]`, `bytes` in `m`'s place: each lane's bytes cleared.
    Zero,
    /// `[dim]`: the lane's thread's id in its group (`Lid`) or the grid (`Gid`), of `m`.
    Lid,
    Gid,
    /// The lane's index in its SIMD group, a `u32`.
    Lane,
    /// `[dim]`, sub the `Builtin`: a size or the group's id, uniform.
    GroupInfo,
    /// `[a, b, from]` (`from` a word), sub the `Builtin`: a lane's own builtin (popcount, clz, mul_hi, as_*, min,
    /// max) of operands of `from`.
    LaneOp,
    /// `[x, lane, mask]`, sub the `Builtin`: a shuffle (cross-lane).
    Shuffle,
    /// `[x, mask]`, sub the `Builtin`: the running lanes' sum, minimum or maximum, uniform (cross-lane).
    Reduce,
    /// `[address, x, y, mask]`, sub the `Builtin`: an atomic, once for the SIMD group (`Uniform`'s shape) or each
    /// lane's in order.
    Atomic,
    /// `[node, site, decision, mask]` (words, values): the group decides an agreed branch alike (cross-lane: the group's);
    /// its value (of `m`, else none) is the group's decision, which the branch takes.
    Agree,
    /// `[site]` (a word): a threadgroup barrier.
    Bar,
    /// A poll of another group's progress.
    Yield,
    /// The device's clock (`Builtin::ClockNs`), of `m`: the SIMD group's one read, each its own.
    Clock,
    /// `[ptr, mask]`: software L1 prefetch hint (`Builtin::Prefetch`), uniform or per-lane pointer.
    Prefetch,
    /// `[x, mask]`: chunk-local uniformity check (`Builtin::LanesAllEqual`, `Shape::Uniform`, `M::B`).
    LanesAllEqual,
    /// `[kind, desc_ptr, mask]`: Level-2 64×64 CPU matrix-unit GEMM tile (`rerail_ukl_lanes::matrix::cpu_gemm_tile`).
    MatrixGemm,
    /// `[c_ptr, a_ptr, b_ptr, mask]`, sub `kind`: Level-1 16×16 subgroup CPU matrix-unit MMA (`rerail_ukl_lanes::matrix::cpu_sg_mma`).
    MatrixSgMma,
    /// A SIMD group barrier: what its lanes wrote before it, each lane reads after it (cross-lane: a chunk of fewer
    /// lanes than the group's ends at it).
    SgBar,
    /// `[function, args at, args, mask]` (words, words, a word, a value): a call, its result of `m`.
    Call,
    /// `[block, args at, args]` (words).
    Jump,
    /// `[cond, then, else]` (a value, blocks): a branch on a uniform `bool`, to blocks with one predecessor each.
    Br,
    /// `[x, labels at, labels, default]` (a value, then words): a jump by uniform `x` through sorted `(low, high,
    /// block)` triples.
    Switch,
    /// `[x]`: the function's end, its result `x` (or `NONE`).
    Ret,
    /// The kernel's end.
    Halt,
}

impl O {
    pub const LAST: u8 = O::Halt as u8;

    pub fn of(b: u8) -> O {
        assert!(b <= Self::LAST, "an SSA operation: {b}");
        // SAFETY: `O` is `repr(u8)`, its values 0 to `LAST` in order.
        unsafe { std::mem::transmute::<u8, O>(b) }
    }

    pub fn terminates(self) -> bool {
        matches!(self, O::Jump | O::Br | O::Switch | O::Ret | O::Halt)
    }

    /// Whether it reads the SIMD group's lanes as a whole (the back ends' widths end at it).
    pub fn cross_lane(self) -> bool {
        matches!(self, O::AnyGroup | O::Bits | O::Shuffle | O::Reduce | O::Agree | O::Bar | O::Yield | O::SgBar | O::MatrixSgMma)
    }
}

/// An instruction: its operation, sub-operation, type and shape, and its operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Inst {
    pub op: O,
    pub sub: u8,
    pub shape: Shape,
    pub m: M,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

impl Inst {
    fn new(op: O, m: M, a: u32, b: u32, c: u32, d: u32) -> Inst {
        Inst { op, sub: 0, shape: Shape::None, m, a, b, c, d }
    }

    /// Its operands that are values.
    pub fn uses(&self) -> impl Iterator<Item = V> {
        let (a, b, c, d) = (self.a, self.b, self.c, self.d);
        let u: [Option<V>; 4] = match self.op {
            O::Const | O::Arg | O::Entry | O::AllLanes | O::NoLanes | O::Undef | O::Param | O::Global | O::Shared | O::FrameAddr | O::Lane | O::Bar | O::Yield | O::Clock | O::SgBar | O::Jump | O::Halt => [None; 4],
            O::Bin => [Some(a), Some(b), Some(c), None],
            O::MAnd | O::MOr | O::MAndNot => [Some(a), Some(b), None, None],
            O::Un | O::Cast | O::MaskOf | O::Any | O::AnyGroup | O::Bits | O::Lid | O::Gid | O::GroupInfo => [Some(a), None, None, None],
            O::Select | O::Store => [Some(a), Some(b), Some(c), None],
            O::First | O::Load | O::Zero | O::Reduce | O::Prefetch | O::LanesAllEqual => [Some(a), Some(b), None, None],
            O::Copy | O::Shuffle | O::MatrixGemm => [Some(a), Some(b), Some(c), None],
            O::LaneOp => [Some(a), Some(b), Some(d), None],
            O::Atomic | O::MatrixSgMma => [Some(a), Some(b), Some(c), Some(d)],
            O::Agree => [Some(c), Some(d), None, None],
            O::Call => [Some(d), None, None, None],
            O::Br | O::Switch => [Some(a), None, None, Some(d)],
            O::Ret => [Some(a), None, None, None],
        };
        u.into_iter().flatten().filter(|&x| x != NONE)
    }

    /// Its operands that are values, to change.
    pub(crate) fn uses_mut(&mut self) -> Vec<&mut u32> {
        let op = self.op;
        let Inst { a, b, c, d, .. } = self;
        let v: Vec<&mut u32> = match op {
            O::Const | O::Arg | O::Entry | O::AllLanes | O::NoLanes | O::Undef | O::Param | O::Global | O::Shared | O::FrameAddr | O::Lane | O::Bar | O::Yield | O::Clock | O::SgBar | O::Jump | O::Halt => vec![],
            O::Bin => vec![a, b, c],
            O::MAnd | O::MOr | O::MAndNot | O::First | O::Load | O::Zero | O::Reduce | O::Prefetch | O::LanesAllEqual => vec![a, b],
            O::LaneOp => vec![a, b, d],
            O::Un | O::Cast | O::MaskOf | O::Any | O::AnyGroup | O::Bits | O::Lid | O::Gid | O::GroupInfo | O::Ret => vec![a],
            O::Br | O::Switch => vec![a, d],
            O::Select | O::Store | O::Copy | O::Shuffle | O::MatrixGemm => vec![a, b, c],
            O::Atomic | O::MatrixSgMma => vec![a, b, c, d],
            O::Agree => vec![c, d],
            O::Call => vec![d],
        };
        v.into_iter().filter(|x| **x != NONE).collect()
    }
}

/// A block: its parameters, then its instructions, the last its terminator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub params: Vec<V>,
    pub insts: Vec<V>,
}

/// A function: the kernel's (the first), or a body's in its context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Func {
    /// The vector tape's body (its index; 0 the kernel).
    pub body: u32,
    /// The vector tape's body id (`v.w(b, 0)`; 0 for the kernel).
    pub tape_body: u32,
    pub name: String,
    /// Its region's bytes in a lane's frame (a call advances the frame by its caller's).
    pub region: u32,
    /// Its arguments' types and shapes.
    pub args: Vec<(M, Shape)>,
    /// Its result's.
    pub ret: (M, Shape),
    pub insts: Vec<Inst>,
    pub blocks: Vec<Block>,
    /// Jumps' and calls' arguments, `Switch`es' labels.
    pub extra: Vec<u32>,
    /// Whether it, or a function it calls, has a cross-lane operation.
    pub cross: bool,
    /// The values its build made, before its simplification (its calls' inlined bodies' too), the dead and those
    /// simplified away among them: what building it costs, which `MAX_MADE` bounds.
    pub made: usize,
    /// Each argument whether the function may write through it, or keep it (`one_vars`): a pointer to a caller's
    /// variable it is passed is that variable's write.
    pub arg_written: Vec<bool>,
    /// The argument its result pointer is of, plus offsets, where each return's is the same one (`one_vars`): a
    /// call's result is then its argument's address, read or written as the caller's uses of it say.
    pub ret_from: Option<u32>,
    /// Whether its structure result is one for its lanes (`Fb::ones`): at its result's slot in its frame's first
    /// lane's place, not each lane's.
    pub ret_one: bool,
    /// Whether its last argument is where its structure result is written (`Fb::ret_dest`): no argument of its source.
    pub dest: bool,
    /// Its calls that pass a uniform value where their callee takes lanes (`Fb::calls`): by the call's node, the
    /// version called (as `sites` keys it), and each argument whether it is uniform there, then whether at most one
    /// lane makes the call (`Fb::one_lane`; such calls too), then, of a kernel's calls, each argument whether it is
    /// each lane's own (`Fb::distinct`, where the callee asks: `asks`). A version of the callee with them so is built
    /// for the next round (`build`'s `sites`).
    pub wants: Vec<(u32, u32, Vec<bool>)>,
    /// Its arguments whose being each lane's own its build asked (`Fb::distinct`, of a mask of at most one lane's).
    pub asks: Vec<bool>,
    /// Its calls, with pointers in lanes, of functions with a uniform-pointer version: the function, and each argument
    /// `CALL_LANES_APART` where it is in lanes, each lane's own (`Fb::distinct`), `CALL_LANES_SAME` where in lanes and
    /// perhaps one (`build_with`'s `apart`).
    pub same_calls: Vec<(u32, Vec<u8>)>,
    /// The masks of the lanes that have left the function for good (its own `return`'s, a kernel's end: `Fb::exit`),
    /// as built (`one_vars` reads them, before `simplify`): no lane of one runs in it again.
    pub gone: Vec<V>,
    /// The frame's variables (offset and size) that hold a call's structure result: written by the call, read by the
    /// expression it is in alone, under its lanes (`one_vars` takes a uniform write of one under any mask).
    pub temps: Vec<(u32, u32)>,
    /// Its structure result's slot (its frame's variable: offset and size), which its callers read (`weave`).
    pub slot: Option<(u32, u32)>,
}

/// A kernel's SSA: its functions, the kernel's first.
#[derive(Clone, Debug)]
pub struct Ssa {
    pub funcs: Vec<Func>,
    /// The kernel's function for a chunk whose lanes all run: its entry's lanes `AllLanes`, simplified
    /// (`simplify::all_lanes`).
    pub full: Func,
    /// The kernel's parameters' frame offsets and types (as the code tape's: `run` stores its arguments there).
    pub params: Vec<(u32, M)>,
    /// The function each of `funcs` is a version of: itself, or (past the vector tape's functions) the function it is
    /// the uniform-pointer version of (`build`'s `uniform`).
    pub versions: Vec<u32>,
}

impl Func {
    /// Its source's arguments: all but where its structure result is written (`dest`).
    pub fn params(&self) -> usize {
        self.args.len() - usize::from(self.dest)
    }

    pub fn inst(&self, v: V) -> &Inst {
        &self.insts[v as usize]
    }

    /// A jump's or call's arguments.
    /// If `c` (a `bool`'s lanes) is `lane == u` (through casts), `u` uniform: `u` (at most one lane of a SIMD group
    /// has it true, lanes being distinct).
    pub fn lane_is(&self, c: V) -> Option<V> {
        lane_is(&self.insts, c)
    }

    pub fn args_of(&self, i: &Inst) -> &[u32] {
        &self.extra[i.b as usize..][..i.c as usize]
    }

    /// A `Switch`'s labels: `(value, block)`.
    pub fn labels(&self, i: &Inst) -> impl Iterator<Item = (u64, u32)> + '_ {
        self.extra[i.b as usize..][..3 * i.c as usize].chunks(3).map(|t| (u64::from(t[0]) | u64::from(t[1]) << 32, t[2]))
    }

    /// A `Switch`'s default block (its extra word after its labels).
    pub fn default_of(&self, i: &Inst) -> u32 {
        self.extra[(i.b + 3 * i.c) as usize]
    }

    /// Block `b`'s successors.
    pub fn succs(&self, b: usize) -> Vec<u32> {
        let t = self.inst(*self.blocks[b].insts.last().expect("a block's terminator"));
        match t.op {
            O::Jump => vec![t.a],
            O::Br => vec![t.b, t.c],
            O::Switch => {
                let mut s: Vec<u32> = self.labels(t).map(|(_, b)| b).collect();
                s.push(self.default_of(t));
                s
            }
            _ => vec![],
        }
    }
}

/// A mask variable.
const CUR: u64 = 0;
const BRK: u64 = 1;
const CONT: u64 = 2;
const RET: u64 = 3;
const END: u64 = 4;
/// The function's result.
const RESULT: u64 = 5;
/// A lane's variable of `s` bytes at frame offset `o` (`local(o, s)`); a temporary (`TEMP + n`).
const LOCAL: u64 = 1 << 32;

/// A kept variable's id: its offset and size (variables of disjoint scopes share their places, each its own).
fn local(o: u32, s: u32) -> u64 {
    LOCAL + (u64::from(s) << 24) + u64::from(o)
}
const TEMP: u64 = 2 << 32;
/// An aliased variable's address (`Fb::aliasable`), by its offset and size.
const ALIAS: u64 = 1 << 62;
/// `Fb`'s error where an `aliasable` variable is copied from other than a kernel's buffer.
/// `Fb::alias_root`'s buffer of a copy's source not yet known (`Fb::pending`).
const PENDING: u32 = u32::MAX;
/// `Fb::finish`'s error where a condition a library function's build took as agreed (`Fb::agreed_cond`) has lanes
/// that differ: the tape nodes, after it, to build again in lanes.
/// `Func::same_calls`'s marks of an argument: in lanes, each lane's own; in lanes, perhaps one; and, joined over
/// calls (in the first argument's), a call none of whose pointers in lanes is each lane's own.
pub const CALL_LANES_APART: u8 = 1;
pub const CALL_LANES_SAME: u8 = 2;
pub const CALL_ALL_SAME: u8 = 4;
/// The most rounds of versions for calls' uniform arguments (`build`'s `sites`).
const SITE_ROUNDS: usize = 12;

/// A call's node as a site of `Fb::assumed` (its version for uniform arguments), apart from a condition's node.
#[cfg(target_pointer_width = "64")]
const SITE: usize = 1 << 40;
#[cfg(not(target_pointer_width = "64"))]
const SITE: usize = 1 << 30;

const NOT_AGREED: &str = "conditions taken as agreed that are not:";

const NOT_ALIASED: &str = "a structure copied whole from other than a kernel's buffer";
fn alias_var(o: u32, s: u32) -> u64 {
    ALIAS | u64::from(s) << 32 | u64::from(o)
}
/// `Func::lane_is` over the values `insts`.
fn lane_is(insts: &[Inst], c: V) -> Option<V> {
    let strip = |mut x: V| {
        while insts[x as usize].op == O::Cast {
            x = insts[x as usize].a;
        }
        x
    };
    let i = insts[strip(c) as usize];
    if i.op != O::Bin || Op::of(u32::from(i.sub)) != Op::Eq {
        return None;
    }
    let lane = |x: V| insts[strip(x) as usize].op == O::Lane;
    let uniform = |x: V| insts[x as usize].shape == Shape::Uniform;
    if lane(i.a) && uniform(i.b) {
        Some(i.b)
    } else if lane(i.b) && uniform(i.a) {
        Some(i.a)
    } else {
        None
    }
}

/// The most values a function's SSA may have: past it the kernel is refused as it is built, never compiled or run.
/// The compiled code's size and its compile's time grow with it (Cranelift took 17 to 24 s on functions of 110,000 to
/// 330,000 values); the library's kernels' largest function is under 8,000.
pub const MAX_VALUES: usize = 20_000;

/// The most values a function's builder may make (dead ones and those simplified away among them, which `finish`
/// drops): a function past it would be past `MAX_VALUES`, its build stopped there. Builds make many times what they
/// keep: JSON's tier 1 kernels 16 times (`json_t1_carry`, 51,593 made, 3,147 kept) and 29 times (`json_t1_write_g`,
/// 169,810 made, 5,838 kept), in 0.2 s each (`RERAIL_UKL_VEC_TIMES`).
const MAX_MADE: usize = 32 * MAX_VALUES;


/// The most masks and values `Fb::one_lane`'s walk looks at (`Fb::frame_free`'s too): past them, not one lane.
const ONE_LANE_STEPS: u32 = 256;

/// A body whose calls are its instructions (`build`'s `bodies`).
const INLINE: usize = usize::MAX;

/// A phi being made: its block, variable, and operands in its block's predecessors' order.
struct Phi {
    block: u32,
    var: u64,
    ops: Vec<V>,
}

/// The SSA of the vector tape `vt`.
/// `data` is the program's constant memory (`Program::data`): a scalar of it a kernel loads is its value. Empty, every
/// load of it is a load.
pub fn build(vt: &Tape, data: &[u8], names: &dyn Fn(u32) -> String, called: &dyn Fn(u32) -> bool) -> R<Ssa> {
    build_with(vt, data, names, called, &|_| None, &|_| false, &|_| None, &|_| false)
}

/// Whether address `y` of `f` is in its frame: a frame address, plus or minus offsets.
fn in_frame(f: &Func, y: V) -> bool {
    let Some(i) = f.insts.get(y as usize) else { return false };
    match i.op {
        O::FrameAddr => true,
        O::Cast => in_frame(f, i.a),
        O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => in_frame(f, i.a) || in_frame(f, i.b),
        _ => false,
    }
}

/// Each block of `f` whether it is in a loop: in a cycle of the control flow (a strongly connected component of more
/// than one block, or one that jumps to itself).
pub(crate) fn loop_blocks(f: &Func) -> Vec<bool> {
    let n = f.blocks.len();
    let succ: Vec<Vec<u32>> = (0..n).map(|b| if f.blocks[b].insts.is_empty() { Vec::new() } else { f.succs(b) }).collect();
    // Tarjan's, without recursion.
    let (mut index, mut low, mut on) = (vec![usize::MAX; n], vec![0usize; n], vec![false; n]);
    let (mut stack, mut next, mut out) = (Vec::new(), 0usize, vec![false; n]);
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on[root] = true;
        while let Some(&mut (v, ref mut k)) = work.last_mut() {
            if let Some(&w) = succ[v].get(*k) {
                *k += 1;
                let w = w as usize;
                if index[w] == usize::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on[w] = true;
                    work.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(p, _)) = work.last() {
                low[p] = low[p].min(low[v]);
            }
            if low[v] == index[v] {
                let mut comp = Vec::new();
                loop {
                    let w = stack.pop().expect("a component");
                    on[w] = false;
                    comp.push(w);
                    if w == v {
                        break;
                    }
                }
                let cyclic = comp.len() > 1 || succ[v].contains(&(v as u32));
                for w in comp {
                    out[w] = cyclic;
                }
            }
        }
    }
    out
}

/// Each argument of version `at` whether its being uniform may change more than values it stores: a pointer or a
/// structure, or a value in lanes that reaches (through arithmetic, conversions, selections' values and its blocks'
/// parameters) anything but a store's value to memory (not the frame's: `in_frame`) or a callee's argument that does
/// not matter (as this says of the version called): an address, a condition or mask, the result, an atomic's operand.
/// A call's uniform argument of the other kind is stored splat, as in lanes: no version for it.
fn arg_matters(funcs: &[Func], at: usize, cache: &mut HashMap<usize, Vec<bool>>) -> Vec<bool> {
    if let Some(m) = cache.get(&at) {
        return m.clone();
    }
    let f = &funcs[at];
    let m: Vec<bool> = (0..f.params())
        .map(|k| {
            let (m, shape) = f.args[k];
            if m == M::PTR || m.is_agg() || shape == Shape::Uniform {
                return true;
            }
            let mut t = vec![false; f.insts.len()];
            for (x, i) in f.insts.iter().enumerate() {
                if i.op == O::Arg && i.a as usize == k {
                    t[x] = true;
                }
            }
            loop {
                let mut more = false;
                for b in &f.blocks {
                    for &x in &b.insts {
                        let i = f.insts[x as usize];
                        let tv = |y: u32| y != NONE && t.get(y as usize).copied().unwrap_or(false);
                        let flows = match i.op {
                            O::Bin if tv(i.c) => return true,
                            O::Bin => tv(i.a) || tv(i.b),
                            O::Un | O::Cast => tv(i.a),
                            O::LaneOp => tv(i.a) || tv(i.b) || tv(i.d),
                            O::Select if tv(i.a) => return true,
                            O::Select => tv(i.b) || tv(i.c),
                            O::Store if tv(i.a) || tv(i.c) => return true,
                            // Into the function's frame (a variable, its result's slot): read again, or returned.
                            O::Store if tv(i.b) && in_frame(f, i.a) => return true,
                            O::Store => false,
                            O::Jump => {
                                let args = &f.extra[i.b as usize..][..i.c as usize];
                                let set: Vec<V> = args.iter().zip(&f.blocks[i.a as usize].params).filter(|&(&y, &p)| tv(y) && !tv(p)).map(|(_, &p)| p).collect();
                                for p in set {
                                    t[p as usize] = true;
                                    more = true;
                                }
                                false
                            }
                            O::Call if tv(i.d) => return true,
                            O::Call => {
                                let args = &f.extra[i.b as usize..][..i.c as usize];
                                if args.iter().any(|&y| tv(y)) {
                                    let cm = arg_matters(funcs, i.a as usize, cache);
                                    if args.iter().zip(&cm).any(|(&y, &c)| tv(y) && c) {
                                        return true;
                                    }
                                }
                                false
                            }
                            _ if i.uses().any(tv) => return true,
                            _ => false,
                        };
                        if flows && !t[x as usize] {
                            t[x as usize] = true;
                            more = true;
                        }
                    }
                }
                if !more {
                    return false;
                }
            }
        })
        .collect();
    cache.insert(at, m.clone());
    m
}

/// Of function `f`, built: each mask whether it is whole for the running lanes (each of them or none), as `finish`
/// takes it: the entry's, all, none, a uniform truth's, the masks made of them, and a block's whose every jump
/// passes one; and such a mask less lanes gone for good (`gone_masks`), which no code of the function runs again.
fn whole_masks(f: &Func) -> Vec<bool> {
    let gone = gone_masks(f);
    let mut whole: Vec<bool> = f.insts.iter().map(|i| i.shape == Shape::Mask).collect();
    loop {
        let mut more = false;
        let mut not = |whole: &mut Vec<bool>, x: V| {
            if whole[x as usize] {
                whole[x as usize] = false;
                more = true;
            }
        };
        for blk in &f.blocks {
            for &x in &blk.insts {
                let i = &f.insts[x as usize];
                if i.shape == Shape::Mask && whole[x as usize] {
                    let w = match i.op {
                        O::Entry | O::AllLanes | O::NoLanes => true,
                        O::MaskOf => f.insts[i.a as usize].shape == Shape::Uniform,
                        O::MAnd | O::MOr => whole[i.a as usize] && whole[i.b as usize],
                        O::MAndNot => whole[i.a as usize] && (whole[i.b as usize] || gone[i.b as usize]),
                        _ => false,
                    };
                    if !w {
                        not(&mut whole, x);
                    }
                }
                if i.op == O::Jump {
                    let to = &f.blocks[i.a as usize].params;
                    for (k, &y) in f.extra[i.b as usize..][..i.c as usize].iter().enumerate() {
                        if let Some(&p) = to.get(k)
                            && f.insts[p as usize].shape == Shape::Mask
                            && !whole[y as usize]
                        {
                            not(&mut whole, p);
                        }
                    }
                }
            }
        }
        if !more {
            break whole;
        }
    }
}

/// Of function `f`, built: each mask whether its lanes have left the function for good (`Func::gone`, none, an
/// `MOr` of such, a block's whose every jump passes one): from the greatest set down, as `whole_masks`.
fn gone_masks(f: &Func) -> Vec<bool> {
    let roots: HashSet<V> = f.gone.iter().copied().collect();
    let mut gone: Vec<bool> = f.insts.iter().map(|i| i.shape == Shape::Mask).collect();
    let mut params = vec![false; f.insts.len()];
    for blk in &f.blocks {
        for &p in &blk.params {
            params[p as usize] = true;
        }
    }
    loop {
        let mut more = false;
        for (x, i) in f.insts.iter().enumerate() {
            if !gone[x] || roots.contains(&(x as V)) || params[x] {
                continue;
            }
            let g = match i.op {
                O::NoLanes => true,
                O::MOr => gone[i.a as usize] && gone[i.b as usize],
                _ => false,
            };
            if !g {
                gone[x] = false;
                more = true;
            }
        }
        for blk in &f.blocks {
            for &x in &blk.insts {
                let i = &f.insts[x as usize];
                // Only a jump passes a block its parameters (as `whole_masks` reads them).
                if i.op != O::Jump {
                    continue;
                }
                let to = &f.blocks[i.a as usize].params;
                for (k, &y) in f.extra[i.b as usize..][..i.c as usize].iter().enumerate() {
                    if let Some(&p) = to.get(k)
                        && gone[p as usize]
                        && !gone[y as usize]
                    {
                        gone[p as usize] = false;
                        more = true;
                    }
                }
            }
        }
        if !more {
            break gone;
        }
    }
}

/// The builds of a function `build` makes again with more of its variables one (`one_vars`), at most.
const ONE_TRIES: usize = 8;

/// Of function `f`, built: the frame's variables (offset and size) whose one copy can serve its lanes (`Fb::ones`),
/// and each argument whether `f` may write through it or keep it (`Func::arg_written`). A variable is one where each
/// write of it (a store, a copy into it, a zeroing) is of a uniform value under the function's lanes (its `Entry`),
/// and its address, plus offsets, is otherwise only read through, compared, or passed to a callee (`built`) that
/// writes nothing through it, or which returns it (`Func::ret_from`; the call's result then is of it). Every other use
/// (kept in a variable, passed to a block, cast) may write it. And the argument `f`'s returns are all of.
/// `one_vars`' findings: the variables that can be one, each argument written, the argument returned, every variable,
/// and whether the structure result is written where it is wanted only one for the lanes (`Func::ret_one`).
type OneVars = (HashSet<(u32, u32)>, Vec<bool>, Option<u32>, HashSet<(u32, u32)>, bool);

fn one_vars(f: &Func, built: &[Option<Func>]) -> OneVars {
    #[derive(Clone, Copy, PartialEq)]
    enum Of {
        No,
        Var(u32, u32),
        Arg(u32),
    }
    let n = f.insts.len();
    let mut of = vec![Of::No; n];
    let mut vars = HashSet::new();
    let mut args = 0;
    let mut entry = HashSet::new();
    // Each value's variable or argument, to a fixed point: through offsets, a first lane, a select and a block's
    // parameter (its jumps' arguments), and a call's result (`Func::ret_from`). Where two meet (`clash`), both may be
    // written through either.
    let mut clash: Vec<(Of, Of)> = Vec::new();
    let join = |a: Of, b: Of, clash: &mut Vec<(Of, Of)>| -> Of {
        if a == Of::No || a == b {
            b
        } else if b == Of::No {
            a
        } else {
            clash.push((a, b));
            a
        }
    };
    for (x, i) in f.insts.iter().enumerate() {
        match i.op {
            O::FrameAddr if i.d != 0 => {
                vars.insert((i.d - 1, i.b));
                of[x] = Of::Var(i.d - 1, i.b);
            }
            O::Arg => {
                args = args.max(i.a + 1);
                if i.m == M::PTR || i.m.is_agg() {
                    of[x] = Of::Arg(i.a);
                }
            }
            _ => {}
        }
    }
    // A write under a mask whole for the running lanes (`whole_masks`) is each running lane's or none's.
    for (x, &w) in whole_masks(f).iter().enumerate() {
        if w {
            entry.insert(x as V);
        }
    }
    loop {
        let mut changed = false;
        let get = |of: &[Of], y: V| of.get(y as usize).copied().unwrap_or(Of::No);
        for blk in &f.blocks {
            for &x in &blk.insts {
                let i = &f.insts[x as usize];
                let mut set = |of: &mut Vec<Of>, y: V, o: Of, clash: &mut Vec<(Of, Of)>| {
                    let old = get(of, y);
                    let new = join(old, o, clash);
                    if new != old {
                        of[y as usize] = new;
                        changed = true;
                    }
                };
                match i.op {
                    O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => {
                        let (a, b) = (get(&of, i.a), get(&of, i.b));
                        if a != Of::No && b != Of::No && a != b {
                            clash.push((a, b));
                        }
                        set(&mut of, x, if a == Of::No { b } else { a }, &mut clash);
                    }
                    O::First => {
                        let o = get(&of, i.a);
                        set(&mut of, x, o, &mut clash);
                    }
                    O::Select => {
                        let (a, b) = (get(&of, i.b), get(&of, i.c));
                        set(&mut of, x, a, &mut clash);
                        set(&mut of, x, b, &mut clash);
                    }
                    O::Call => {
                        if let Some(j) = built.get(i.a as usize).and_then(|c| c.as_ref()).and_then(|c| c.ret_from)
                            && j < i.c
                        {
                            let o = get(&of, f.extra[(i.b + j) as usize]);
                            set(&mut of, x, o, &mut clash);
                        }
                    }
                    O::Jump => {
                        let to = &f.blocks[i.a as usize].params;
                        for (k, &y) in f.extra[i.b as usize..][..i.c as usize].iter().enumerate() {
                            if let Some(&p) = to.get(k) {
                                let o = get(&of, y);
                                set(&mut of, p, o, &mut clash);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            break;
        }
    }
    // The variable an address is of at a place the same in every lane: its own address, plus uniform offsets.
    fn var_place(f: &Func, y: V) -> Option<(u32, u32)> {
        let i = f.insts.get(y as usize)?;
        match i.op {
            O::FrameAddr if i.d != 0 => Some((i.d - 1, i.b)),
            O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => {
                let uniform = |z: V| f.insts.get(z as usize).is_some_and(|j| j.shape == Shape::Uniform);
                match (var_place(f, i.a), var_place(f, i.b)) {
                    (Some(v), None) if uniform(i.b) => Some(v),
                    (None, Some(v)) if uniform(i.a) && Op::of(u32::from(i.sub)) == Op::Add => Some(v),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    let var_place = |y: V| var_place(f, y);
    // Copies into a variable from another (`var_place`): the first one where the second is.
    let mut from_var: Vec<((u32, u32), (u32, u32))> = Vec::new();
    let mut ret = None;
    let mut bad = HashSet::new();
    let mut written = vec![false; args as usize];
    let get = |x: V| of.get(x as usize).copied().unwrap_or(Of::No);
    let mut writes = |o: Of, ok: bool, bad: &mut HashSet<(u32, u32)>| match o {
        Of::Var(off, size) if !ok => {
            bad.insert((off, size));
        }
        Of::Arg(a) if !ok => {
            written[a as usize] = true
        }
        _ => {}
    };
    // A call's structure result's variable (`Func::temps`): read under the lanes that wrote it alone.
    let temp = |o: Of| matches!(o, Of::Var(off, size) if f.temps.contains(&(off, size)));
    // The arguments stored, copied or zeroed through: written, whatever the write (a uniform value under the whole
    // mask keeps a variable one, but its caller's bytes change all the same: `k0_item`'s `w->d = ...`).
    let mut through: Vec<u32> = Vec::new();
    // A variable written once, by an instruction in no loop (`in_loop`), of a uniform value: every lane that reads it
    // after ran that write, under whatever mask (`once`, checked against `writes_n` at the end).
    let in_loop = loop_blocks(f);
    let mut writes_n: HashMap<(u32, u32), usize> = HashMap::new();
    let mut once: Vec<(u32, u32)> = Vec::new();
    for (bi, blk) in f.blocks.iter().enumerate() {
        for &x in &blk.insts {
            let i = &f.insts[x as usize];
            let uniform = |y: V| f.insts.get(y as usize).is_some_and(|j| j.shape == Shape::Uniform);
            if matches!(i.op, O::Store | O::Copy | O::Zero)
                && let Of::Var(o, n) = get(i.a)
            {
                *writes_n.entry((o, n)).or_default() += 1;
            }
            if matches!(i.op, O::Store | O::Copy | O::Zero)
                && let Of::Arg(a) = get(i.a)
            {
                through.push(a);
            }
            // A call's write of its structure result where it is wanted (`Func::dest`).
            if i.op == O::Call
                && let Some(c) = built.get(i.a as usize).and_then(|c| c.as_ref()).filter(|c| c.dest)
                && let Some(&y) = f.extra[i.b as usize..][..i.c as usize].get(c.args.len() - 1)
                && let Of::Var(o, n) = get(y)
            {
                *writes_n.entry((o, n)).or_default() += 1;
            }
            // Its mask whole for the running lanes, or a write `once` may take.
            let whole = |m: V, o: Of, once: &mut Vec<(u32, u32)>| {
                if entry.contains(&m) || temp(o) {
                    return true;
                }
                match o {
                    Of::Var(a, b) if !in_loop[bi] => {
                        once.push((a, b));
                        true
                    }
                    _ => false,
                }
            };
            match i.op {
                O::Load => writes(get(i.b), false, &mut bad),
                O::Store => {
                    let ok = uniform(i.b) && whole(i.c, get(i.a), &mut once);
                    writes(get(i.a), ok, &mut bad);
                    writes(get(i.b), false, &mut bad);
                    writes(get(i.c), false, &mut bad);
                }
                O::Copy => {
                    // From another variable, at a place uniform but for its address: one if that one is (`from_var`).
                    let src = var_place(i.b);
                    if let (Of::Var(d, ds), Some(s)) = (get(i.a), src)
                        && whole(i.c, get(i.a), &mut once)
                    {
                        from_var.push(((d, ds), s));
                    } else {
                        let ok = uniform(i.b) && whole(i.c, get(i.a), &mut once);
                        writes(get(i.a), ok, &mut bad);
                    }
                    writes(get(i.c), false, &mut bad);
                }
                O::Zero => {
                    let ok = whole(i.b, get(i.a), &mut once);
                    writes(get(i.a), ok, &mut bad);
                    writes(get(i.b), false, &mut bad);
                }
                O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => {}
                O::Select => writes(get(i.a), false, &mut bad),
                O::Bin if Op::of(u32::from(i.sub)).compares() => {}
                O::First => {}
                O::Ret if get(i.a) != Of::No => {
                    match ret {
                        None => ret = Some(get(i.a)),
                        Some(r) if r == get(i.a) => {}
                        Some(r) => {
                            writes(r, false, &mut bad);
                            writes(get(i.a), false, &mut bad);
                        }
                    }
                }
                O::Call => {
                    let callee = built.get(i.a as usize).and_then(|c| c.as_ref());
                    for (j, &y) in f.extra[i.b as usize..][..i.c as usize].iter().enumerate() {
                        // Where its structure result is written (`Func::dest`), one for the lanes (`ret_one`): as a
                        // copy of a uniform value, under the call's mask.
                        if let Some(c) = callee.filter(|c| c.dest && j + 1 == c.args.len()) {
                            let ok = c.ret_one && whole(i.d, get(y), &mut once);
                            writes(get(y), ok, &mut bad);
                            continue;
                        }
                        let w = callee.is_none_or(|c| c.arg_written.get(j).is_none_or(|&w| w));
                        writes(get(y), !w, &mut bad);
                    }
                }
                O::Jump => {}
                _ => {
                    for y in i.uses() {
                        writes(get(y), false, &mut bad);
                    }
                }
            }
        }
    }
    for (a, b) in clash {
        writes(a, false, &mut bad);
        writes(b, false, &mut bad);
    }
    for v in once {
        if writes_n.get(&v).copied().unwrap_or(0) != 1 {
            bad.insert(v);
        }
    }
    // A pointer to its own variable returned: its caller's uses of it are not this frame's.
    let from = match ret {
        Some(Of::Arg(a)) => Some(a),
        Some(r) => {
            writes(r, false, &mut bad);
            None
        }
        None => None,
    };
    // Its structure result written where its caller wants it only by uniform values under whole masks: one for the
    // lanes (`Func::ret_one`).
    let dest_one = f.dest && written.last() == Some(&false);
    for a in through {
        written[a as usize] = true;
    }
    // A copy from a variable that is not one makes its destination not one either.
    loop {
        let before = bad.len();
        for &(d, s) in &from_var {
            if bad.contains(&s) || !vars.contains(&s) {
                bad.insert(d);
            }
        }
        if bad.len() == before {
            break;
        }
    }
    (vars.difference(&bad).copied().collect(), written, from, vars, dest_one)
}

/// Each function of vector tape `vt` that is a call (`called`, by its program's id) and is called: its arguments'
/// uniformity at every call (by the calling context's levels; an aggregate's never), joined.
pub fn call_uniformity(vt: &Tape, called: &dyn Fn(u32) -> bool) -> HashMap<u32, Vec<bool>> {
    let v = View::new(vt);
    let all: Vec<usize> = v.children(0).collect();
    let kids: Vec<usize> = std::iter::once(all[0]).chain(all[1..].iter().copied().filter(|&b| called(v.w(b, 1)))).collect();
    let mut bodies: HashMap<u32, (usize, usize)> = all[1..].iter().map(|&b| (v.w(b, 0), (b, INLINE))).collect();
    for (k, &b) in kids.iter().enumerate().skip(1) {
        bodies.insert(v.w(b, 0), (b, k));
    }
    let mut uniform_arg: HashMap<u32, Vec<bool>> = HashMap::new();
    for &f in &kids {
        walk_calls(&v, f, &bodies, &mut Vec::new(), &mut uniform_arg);
    }
    // A function's bodies (one a context, `vector`'s) joined: each argument uniform where it is at every call of each.
    let mut out: HashMap<u32, Vec<bool>> = HashMap::new();
    for (body, u) in uniform_arg {
        let e = out.entry(v.w(bodies[&body].0, 1)).or_insert_with(|| u.clone());
        for (x, y) in e.iter_mut().zip(&u) {
            *x &= *y;
        }
    }
    out
}

/// Whether expression `n` in the vector tape directly forms a per-lane frame address (`Kind::Local`),
/// which `vector` marks `Level::Uniform` ("same variable in every lane") even though each lane's byte
/// address in the frame differs.
fn is_local_ptr(v: &View, n: usize) -> bool {
    match v.kind(n) {
        Kind::Local => true,
        Kind::Cast => is_local_ptr(v, v.child(n, 0)),
        Kind::Bin => is_local_ptr(v, v.child(n, 0)) || is_local_ptr(v, v.child(n, 1)),
        Kind::Comma => is_local_ptr(v, v.child(n, 1)),
        Kind::Cond => is_local_ptr(v, v.child(n, 1)) || is_local_ptr(v, v.child(n, 2)),
        _ => false,
    }
}

/// The calls of the function at `root` (through the bodies it inlines too) to `out`, and each called body's
/// arguments' uniformity (every call's, by its context's levels) joined into `uniform_arg`.
fn walk_calls(v: &View, root: usize, bodies: &HashMap<u32, (usize, usize)>, out: &mut Vec<usize>, uniform_arg: &mut HashMap<u32, Vec<bool>>) {
    for i in root..root + v.size(root) {
        if v.kind(i) == Kind::Call {
            let id = v.w(i, 3);
            let (body, k) = bodies[&id];
            if k == INLINE {
                walk_calls(v, body, bodies, out, uniform_arg);
                continue;
            }
            out.push(k);
            let bp = v.p(body);
            let u: Vec<bool> = v
                .children(i)
                .enumerate()
                .map(|(a, c)| {
                    let pm = M(bp[8 + 2 * a]);
                    v.level(c) <= Level::SimdGroup && !pm.is_agg() && !(pm == M::PTR && is_local_ptr(v, c))
                })
                .collect();
            let e = uniform_arg.entry(id).or_insert_with(|| u.clone());
            for (x, y) in e.iter_mut().zip(&u) {
                *x &= *y;
            }
        }
    }
}

/// `build`, each called function's arguments' uniformity `joined` (by its program's id) where it says: the join of
/// every kernel's calls of it (`call_uniformity`), so its function is built alike in each of them (a library's). A
/// function `inside` says (a library's, which the compiler may inline) tests in its version with pointers in lanes
/// whether they are one, and calls its uniform version then (`Fb::function`), rather than each call. `apart` says how
/// every kernel's calls of one pass its arguments (`Func::same_calls`' marks, joined): one no call of which passes
/// pointers in lanes none each lane's own (`CALL_ALL_SAME`) tests nothing; one no call of which passes a pointer in
/// lanes that may be one keeps those each lane's own in lanes in its uniform-pointer version, which every call calls.
/// A call of a function `cold` says (`UKL_COLD`, `UKL_RARE`: a rare case) is each running lane's call in turn
/// (`Fb::cold_call`), of its version of one lane.
#[allow(clippy::too_many_arguments)]
pub fn build_with(
    vt: &Tape,
    data: &[u8],
    names: &dyn Fn(u32) -> String,
    called: &dyn Fn(u32) -> bool,
    joined: &dyn Fn(u32) -> Option<Vec<bool>>,
    inside: &dyn Fn(u32) -> bool,
    apart: &dyn Fn(u32) -> Option<Vec<u8>>,
    cold: &dyn Fn(u32) -> bool,
) -> R<Ssa> {
    let v = View::new(vt);
    let n = v.len();
    // A development hook (`RERAIL_UKL_VEC_TIMES`): the build's steps, its versions' builds counted and timed.
    let t_all = std::time::Instant::now();
    let (n_builds, t_builds, n_passes, n_reused) = (std::cell::Cell::new(0usize), std::cell::Cell::new(0f64), std::cell::Cell::new(0usize), std::cell::Cell::new(0usize));
    let (n_versions, n_refuted) = (std::cell::Cell::new(0usize), std::cell::Cell::new(0usize));
    let mut exits = vec![false; n];
    for i in (0..n).rev() {
        exits[i] = match v.kind(i) {
            Kind::Break | Kind::Continue | Kind::Return => true,
            Kind::Call => false,
            _ => v.children(i).any(|c| exits[c]),
        };
    }
    let all: Vec<usize> = v.children(0).collect();
    // The functions: the kernel's, then each body of a `noinline` function. Each body by its id: its node, and its
    // index among the functions (`INLINE`: its calls are its instructions).
    let kids: Vec<usize> = std::iter::once(all[0]).chain(all[1..].iter().copied().filter(|&b| called(v.w(b, 1)))).collect();
    let mut bodies: HashMap<u32, (usize, usize)> = all[1..].iter().map(|&b| (v.w(b, 0), (b, INLINE))).collect();
    for (k, &b) in kids.iter().enumerate().skip(1) {
        bodies.insert(v.w(b, 0), (b, k));
    }
    // The calls each function makes (through the bodies it has inlined too), and each called body's arguments'
    // uniformity (every call's, by its context's levels).
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); kids.len()];
    let mut uniform_arg: HashMap<u32, Vec<bool>> = HashMap::new();
    for (k, &f) in kids.iter().enumerate() {
        walk_calls(&v, f, &bodies, &mut calls[k], &mut uniform_arg);
    }
    // Where every kernel's calls of a function are joined (a library's), theirs: this kernel's are among them.
    for &f in &kids[1..] {
        if let Some(u) = joined(v.w(f, 1)) {
            uniform_arg.insert(v.w(f, 0), u);
        }
    }
    // The functions callees first (a call that recurses is refused before: `vector`).
    let mut order = Vec::new();
    let mut seen = vec![false; kids.len()];
    fn visit(k: usize, calls: &[Vec<usize>], seen: &mut [bool], order: &mut Vec<usize>) {
        if seen[k] {
            return;
        }
        seen[k] = true;
        for &c in &calls[k] {
            visit(c, calls, seen, order);
        }
        order.push(k);
    }
    visit(0, &calls, &mut seen, &mut order);
    // Each function that takes a pointer in lanes, again with its pointers uniform (`uniform`): a call whose running
    // lanes pass one address each calls it (`Fb::call`), its reads of those addresses one load for its lanes, as the
    // AOT's Rust reads a row they share (`At::same`). Built after its function, before their callers.
    let mut uniform: HashMap<usize, usize> = HashMap::new();
    let mut versions: Vec<u32> = (0..kids.len() as u32).collect();
    for (k, &f) in kids.iter().enumerate().skip(1) {
        let p = v.p(f);
        let uni = uniform_arg.get(&p[0]);
        // A structure by value is passed as its address too.
        if (0..p[6] as usize).any(|a| (M(p[8 + 2 * a]) == M::PTR || M(p[8 + 2 * a]).is_agg()) && !uni.is_some_and(|u| u[a])) {
            uniform.insert(k, versions.len());
            versions.push(k as u32);
        }
    }
    let inside: HashSet<usize> = kids.iter().enumerate().skip(1).filter(|&(_, &b)| inside(v.w(b, 1))).map(|(k, _)| k).collect();
    let cold: HashSet<usize> = kids.iter().enumerate().skip(1).filter(|&(_, &b)| cold(v.w(b, 1))).map(|(k, _)| k).collect();
    let marks: HashMap<usize, Vec<u8>> = kids.iter().enumerate().skip(1).filter(|(k, _)| inside.contains(k)).map(|(k, &b)| (k, apart(v.w(b, 1)).unwrap_or_default())).collect();
    let apart: HashSet<usize> = marks.iter().filter(|(_, m)| m.iter().all(|&x| x & CALL_ALL_SAME == 0)).map(|(&k, _)| k).collect();
    // A library function no call of which passes a pointer in lanes that may be one: those it takes in lanes (each
    // lane's own), in lanes in its uniform version too, which every call then calls (not two versions printed).
    let kept: HashMap<usize, Vec<bool>> = marks
        .iter()
        .filter(|(_, m)| m.iter().all(|&x| x & CALL_LANES_SAME == 0))
        .map(|(&k, m)| (k, m.iter().map(|&x| x & CALL_LANES_APART != 0).collect()))
        .collect();
    // Built in rounds: each call that passed a uniform value where its callee takes lanes (`Func::wants`) calls, in
    // the next, a version of the callee taking it uniform (`sites`; one version for each callee and such arguments,
    // `site_uni`), built after the callee's other versions, before their callers. Until no call wants another, or
    // `SITE_ROUNDS`.
    let mut sites: HashMap<(usize, usize, usize), usize> = HashMap::new();
    // Keyed by `(orig_k, want)` (`uni`, `one_entry`, `distinct_args`) so identical signatures across `k`, `uniform[k]`,
    // and site versions share one function rather than emitting duplicate versions.
    let mut site_versions: std::collections::BTreeMap<(usize, Vec<bool>), usize> = std::collections::BTreeMap::new();
    for (k, &f) in kids.iter().enumerate().skip(1) {
        let p = v.p(f);
        let params = p[6] as usize;
        let mut base_want = uniform_arg.get(&p[0]).cloned().unwrap_or_else(|| vec![false; params]);
        base_want.resize(2 * params + 1, false);
        site_versions.insert((k, base_want.clone()), k);
        if let Some(&u_at) = uniform.get(&k) {
            let mut ptr_want = base_want;
            for a in 0..params {
                let m = M(p[8 + 2 * a]);
                if (m == M::PTR || m.is_agg()) && !kept.get(&k).is_some_and(|x| x.get(a).copied().unwrap_or(false)) {
                    ptr_want[a] = true;
                }
            }
            site_versions.entry((k, ptr_want)).or_insert(u_at);
        }
    }
    let base_versions = versions.len();
    let mut site_uni: HashMap<usize, Vec<bool>> = HashMap::new();
    // Each function's version for calls that at most one lane makes (`Fb::one_lane`), its arguments uniform: wanted
    // by such a call, and then every function it calls has one, as each of its calls is such.
    let mut one_of: HashMap<usize, usize> = HashMap::new();
    let mut rounds = 0;
    let mut alias_ok = true;
    // Each version's build of the round before, with the `aliased` set before and after it, and what it read that a
    // round changes: whether it read buffers' structures in place (`alias_ok`), its calls' versions (`sites`), the
    // functions' versions of one lane (`one_of`). A version whose calls' functions' versions are each as built
    // then, and which read the same, is that build again (a build is a function of what it reads).
    type Last = Option<(Func, std::collections::BTreeSet<u32>, std::collections::BTreeSet<u32>)>;
    let mut last: Vec<Last> = Vec::new();
    let mut last_sites: HashMap<(usize, usize, usize), usize> = HashMap::new();
    let mut last_alias_ok = true;
    let mut this: Vec<Last>;
    let (funcs, plan) = 'round: loop {
    // A function's uniform-pointer version before it: its version in lanes calls it (`Fb::function`). Its versions
    // for calls' uniform arguments, and of one lane, after both.
    let plan: Vec<(usize, usize)> = order
        .iter()
        .flat_map(|&k| {
            let versions = &versions;
            let at_sites = site_versions
                .values()
                .copied()
                .filter(move |&at| at >= base_versions)
                .chain(one_of.values().copied())
                .filter(move |&at| versions[at] as usize == k);
            uniform.get(&k).map(|&at| (k, at)).into_iter().chain(std::iter::once((k, k))).chain(at_sites.map(move |at| (k, at)))
        })
        .collect();
    // A structure copied whole from a kernel's buffer is read where it lies (`Fb::aliasable`) where the kernel writes
    // no such buffer (`unwritten`); else, or where such a variable is copied from other bytes too, built again without.
    // The callers whose calls' versions changed since the round before.
    let mut site_changed: HashSet<usize> = HashSet::new();
    for (key, at) in &sites {
        if last_sites.get(key) != Some(at) {
            site_changed.insert(key.0);
        }
    }
    for (key, at) in &last_sites {
        if sites.get(key) != Some(at) {
            site_changed.insert(key.0);
        }
    }
    let funcs = 'built: loop {
    n_passes.set(n_passes.get() + 1);
    let aliased = std::cell::RefCell::new(std::collections::BTreeSet::new());
    let mut funcs: Vec<Option<Func>> = vec![None; versions.len()];
    this = vec![None; versions.len()];
    // The functions a version of which is not as built the round before (or new).
    let mut fun_changed: HashSet<usize> = HashSet::new();
    for &(k, at) in &plan {
        if alias_ok == last_alias_ok
            && !site_changed.contains(&at)
            && let Some(Some((old, before, after))) = last.get(at)
            && *aliased.borrow() == *before
            && old.insts.iter().all(|i| i.op != O::Call || !fun_changed.contains(&(versions[i.a as usize] as usize)))
        {
            funcs[at] = Some(old.clone());
            aliased.borrow_mut().clone_from(after);
            this[at] = last[at].clone();
            n_reused.set(n_reused.get() + 1);
            continue;
        }
        n_versions.set(n_versions.get() + 1);
        let aliased_before = aliased.borrow().clone();
        let f = kids[k];
        let (root, region, args, ret, body_id) = if k == 0 {
            let p = v.p(0);
            let params = p[4] as usize;
            let args: Vec<(u32, M)> = (0..params).map(|a| (p[5 + 2 * a], M(p[6 + 2 * a]))).collect();
            (v.child(0, 0), crate::vector::kernel_frame(&v), args, M::VOID, 0u32)
        } else {
            let p = v.p(f);
            let params = p[6] as usize;
            let args: Vec<(u32, M)> = (0..params).map(|a| (p[7 + 2 * a], M(p[8 + 2 * a]))).collect();
            (v.child(f, 0), crate::vector::region(p[2], M(p[4])), args, M(p[4]), p[0])
        };
        let mut uni = if k == 0 { vec![true; args.len()] } else { uniform_arg.get(&body_id).cloned().unwrap_or_else(|| vec![false; args.len()]) };
        // A version for calls' shapes: its arguments', then whether at most one lane calls it.
        let mut one_entry = false;
        let mut distinct_args = vec![false; args.len()];
        if let Some(u) = site_uni.get(&at) {
            uni = u[..args.len()].to_vec();
            one_entry = u[args.len()];
            distinct_args = u[args.len() + 1..].to_vec();
        } else if at != k {
            // Its version for calls whose every running lane passes one address: each pointer argument uniform, but
            // one only ever each lane's own (`kept`).
            for (a, &(_, m)) in args.iter().enumerate() {
                if (m == M::PTR || m.is_agg()) && !kept.get(&k).is_some_and(|x| x.get(a).copied().unwrap_or(false)) {
                    uni[a] = true;
                }
            }
        }
        let name = if k == 0 { names(u32::MAX) } else { names(v.w(f, 1)) };
        let lost_wants = std::cell::RefCell::new(Vec::new());
        let one_build = |ones: &HashSet<(u32, u32)>, refuted: &HashSet<usize>| {
            let t = std::time::Instant::now();
            n_builds.set(n_builds.get() + 1);
            let r = {
                let mut b = Fb::new(&v, &exits, &bodies, &funcs, root, k == 0, data, &aliased, &uniform, &inside, &sites);
                b.ver = at;
                b.one_of = Some(&one_of);
                b.apart.clone_from(&apart);
                b.cold.clone_from(&cold);
                b.versions = &versions;
                b.one_entry = one_entry;
                b.distinct_args.clone_from(&distinct_args);
                b.levels = !inside.contains(&k);
                b.alias_ok = alias_ok;
                b.region = region;
                b.ones = ones.clone();
                b.refuted = refuted.clone();
                b.lost_wants = Some(&lost_wants);
                b.promote(root, &args);
                b.function(at as u32, name.clone(), region, FnSig { args: &args, uni: &uni, ret }, root)
            };
            t_builds.set(t_builds.get() + t.elapsed().as_secs_f64());
            r
        };
        // Built with no variable one, then with every one, then with those of them that can be (`one_vars`), until
        // each it keeps one still can: a variable's writes may be under masks of values read from others (each one
        // only where all are), which a set grown from none would never take.
        let mut ones = HashSet::new();
        // Refuted in the build with no variable one, and in those with variables one: a variable one makes values
        // uniform that are each lane's in the other.
        let (mut refuted_none, mut refuted) = (HashSet::new(), HashSet::new());
        let mut tries = 0;
        let mut fallback = None;
        // The wants of the calls of builds refuted (`Fb::built_uni`): kept with the build kept.
        let mut func = loop {
            let func = match one_build(&ones, if tries == 0 { &refuted_none } else { &refuted }) {
                Err(e) if e.0.starts_with(NOT_AGREED) => {
                    // Its conditions found to differ in lanes: built again with them so.
                    n_refuted.set(n_refuted.get() + 1);
                    let r = if tries == 0 { &mut refuted_none } else { &mut refuted };
                    let before = r.len();
                    r.extend(e.0[NOT_AGREED.len()..].trim().split(',').filter_map(|n| n.parse::<usize>().ok()));
                    if r.len() == before {
                        return Err(Error(format!("{name}: {}", e.0)));
                    }
                    continue;
                }
                Err(e) if alias_ok && e.0.contains(NOT_ALIASED) => {
                    alias_ok = false;
                    continue 'built;
                }
                Err(e) if e.0.starts_with("over ") => return Err(Error(format!("{name}: {}", e.0))),
                r => r?,
            };
            let (can, written, from, all, dest_one) = one_vars(&func, &funcs);
            let done = |mut func: Func, ones: &HashSet<(u32, u32)>| {
                func.tape_body = body_id;
                func.arg_written = written;
                func.ret_from = from;
                func.ret_one = k != 0 && ret.is_agg() && if func.dest { dest_one } else { ones.contains(&(v.p(f)[3], ret.bytes())) };
                func.slot = (k != 0 && ret.is_agg() && v.p(f)[3] != NO_SLOT).then(|| (v.p(f)[3], ret.bytes()));
                func
            };
            if tries == 0 {
                // Built with none one: kept for where no set settles. Then each variable taken one.
                if all.is_empty() {
                    break done(func, &ones);
                }
                fallback = Some(done(func, &ones));
                ones = all;
                tries = 1;
                continue;
            }
            // A version of one lane keeps each variable once: no other lane runs to have its own.
            if one_entry || ones.is_subset(&can) {
                break done(func, &ones);
            }
            // Not settled in `ONE_TRIES`: none one.
            tries += 1;
            if tries > ONE_TRIES {
                break fallback.take().expect("the build with none one");
            }
            ones = ones.intersection(&can).copied().collect();
        };
        for w in lost_wants.take() {
            if !func.wants.contains(&w) {
                func.wants.push(w);
            }
        }
        if func.insts.len() > MAX_VALUES {
            return Err(Error(format!("{}: {} values, over {MAX_VALUES}: too large to compile", func.name, func.insts.len())));
        }
        if last.get(at).and_then(Option::as_ref).is_none_or(|(old, _, _)| *old != func) {
            fun_changed.insert(versions[at] as usize);
        }
        this[at] = Some((func.clone(), aliased_before, aliased.borrow().clone()));
        funcs[at] = Some(func);
    }
    let funcs: Vec<Func> = funcs.into_iter().map(|f| f.expect("each function built")).collect();
    let aliased = aliased.into_inner();
    if aliased.is_empty() || unwritten(&funcs, &aliased) {
        break funcs;
    }
    alias_ok = false;
    };
    last = std::mem::take(&mut this);
    last_sites.clone_from(&sites);
    last_alias_ok = alias_ok;
    // Only inspect wants from functions actually reachable from the kernel (`0`), so dead branches and superseded
    // versions never spawn further dead site versions.
    let mut reach = vec![false; funcs.len()];
    let mut rstack = vec![0usize];
    while let Some(u) = rstack.pop() {
        if reach[u] {
            continue;
        }
        reach[u] = true;
        for i in &funcs[u].insts {
            if i.op == O::Call {
                rstack.push(i.a as usize);
            }
        }
    }
    // The calls' wants: by caller, node and version called, each argument uniform where every such call's is.
    let mut wanted: std::collections::BTreeMap<(usize, usize, usize), Vec<bool>> = std::collections::BTreeMap::new();
    for (at, f) in funcs.iter().enumerate() {
        if !reach[at] {
            continue;
        }
        for (node, base, want) in &f.wants {
            wanted
                .entry((at, *node as usize, *base as usize))
                .and_modify(|w| w.iter_mut().zip(want).for_each(|(a, &b)| *a &= b))
                .or_insert_with(|| want.clone());
        }
    }
    let mut more = false;
    let mut matters: HashMap<usize, Vec<bool>> = HashMap::new();
    for (key, mut want) in wanted {
        let base = key.2;
        let n = funcs[base].params();
        // An argument it takes in lanes that only ever makes values stored (`arg_matters`): no version for it.
        let m = arg_matters(&funcs, base, &mut matters);
        for (w, &x) in want[..n].iter_mut().zip(m.iter()) {
            *w &= x;
        }
        if want[n] {
            // Called by one lane: its function's version of one lane, and so each function's below it.
            let orig = versions[base] as usize;
            let mut stack = vec![orig];
            while let Some(k) = stack.pop() {
                if one_of.contains_key(&k) {
                    continue;
                }
                let nargs = funcs[k].params();
                let mut u = vec![true; nargs + 1];
                u.extend(std::iter::repeat_n(false, nargs));
                versions.push(k as u32);
                site_uni.insert(versions.len() - 1, u);
                one_of.insert(k, versions.len() - 1);
                more = true;
                stack.extend(calls[k].iter().copied());
            }
            continue;
        }
        // A call's version only ever takes more arguments uniform than the round before's: a refuted build's calls
        // want what the build kept does not (`Fb::lost_wants`), and rounds between them would undo each other's
        // (each assumption still checked where the call's version is built, `assumed`).
        if let Some(old) = sites.get(&key).and_then(|v| site_uni.get(v)) {
            for (w, &o) in want[..n].iter_mut().zip(old.iter()) {
                *w |= o;
            }
        }
        if !want[n..].iter().any(|&w| w) && funcs[base].args[..n].iter().zip(&want).all(|(a, &w)| !w || a.1 == Shape::Uniform) {
            continue;
        }
        let orig = versions[base] as usize;
        let at = *site_versions.entry((orig, want.clone())).or_insert_with(|| {
            versions.push(orig as u32);
            site_uni.insert(versions.len() - 1, want);
            versions.len() - 1
        });
        if sites.insert(key, at) != Some(at) {
            more = true;
        }
    }
    if !more || rounds >= SITE_ROUNDS {
        break 'round (funcs, plan);
    }
    rounds += 1;
    };
    // Drop unreachable functions (pruned phase branches, unused uniform-pointer versions, base versions superseded by
    // site versions) before simplifying, verifying, and compiling.
    let mut reach = vec![false; funcs.len()];
    let mut rstack = vec![0usize];
    while let Some(u) = rstack.pop() {
        if reach[u] {
            continue;
        }
        reach[u] = true;
        for i in &funcs[u].insts {
            if i.op == O::Call {
                rstack.push(i.a as usize);
            }
        }
    }
    let mut new_idx = vec![u32::MAX; funcs.len()];
    let mut kept_funcs = Vec::new();
    for (old, f) in funcs.into_iter().enumerate() {
        if reach[old] {
            new_idx[old] = kept_funcs.len() as u32;
            kept_funcs.push((old, f));
        }
    }
    let mut new_versions = Vec::with_capacity(kept_funcs.len());
    let mut funcs = Vec::with_capacity(kept_funcs.len());
    for (old, mut f) in kept_funcs {
        let ni = new_idx[old];
        let orig = versions[old] as usize;
        let ver = if old == orig {
            ni
        } else if new_idx[orig] != u32::MAX {
            new_idx[orig]
        } else {
            u32::MAX
        };
        f.body = ni;
        for i in &mut f.insts {
            if i.op == O::Call {
                i.a = new_idx[i.a as usize];
            }
        }
        new_versions.push(ver);
        funcs.push(f);
    }
    let versions = new_versions;
    let plan: Vec<(usize, usize)> = plan.into_iter().filter_map(|(k, at)| (new_idx[at] != u32::MAX).then_some((k, new_idx[at] as usize))).collect();
    let t_rounds = t_all.elapsed().as_secs_f64();
    let (mut t_simplify, mut t_copies) = (0f64, 0f64);
    for f in &mut funcs {
        let t = std::time::Instant::now();
        crate::simplify::simplify(f);
        t_simplify += t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        // Copies through a temporary forwarded (`copies`): every backend's (the JIT's, the Rust's, wasm's), before
        // `weave` reads the frame's variables.
        crate::copies::forward(f);
        t_copies += t.elapsed().as_secs_f64();
    }
    if std::env::var("RERAIL_UKL_VEC_TIMES").is_ok() {
        let made: usize = funcs.iter().map(|f| f.made).sum();
        let kept: usize = funcs.iter().map(|f| f.insts.len()).sum();
        eprintln!(
            "SSABUILD {}: rounds {} s ({} rounds, {} passes, {} versions built in {:.3} s, {} reused, {} versions, {} refuted), simplify {t_simplify:.3} s, copies {t_copies:.3} s, {} functions, {made} values made, {kept} kept",
            names(u32::MAX),
            t_rounds,
            rounds + 1,
            n_passes.get(),
            n_builds.get(),
            t_builds.get(),
            n_reused.get(),
            n_versions.get(),
            n_refuted.get(),
            funcs.len()
        );
    }
    let p = v.p(0);
    let params = (0..p[4] as usize).map(|a| (p[5 + 2 * a], M(p[6 + 2 * a]))).collect();
    let full = funcs[0].clone();
    let mut s = Ssa { funcs, full, params, versions };
    let cross: Vec<bool> = {
        // An atomic once for the SIMD group is the group's too: a chunk of fewer lanes would make it once each.
        let mut c: Vec<bool> = s.funcs.iter().map(|f| f.insts.iter().any(|i| i.op.cross_lane() || (i.op == O::Atomic && i.shape == Shape::Uniform))).collect();
        for &(_, k) in &plan {
            let f = &s.funcs[k];
            if f.insts.iter().any(|i| i.op == O::Call && c[i.a as usize]) {
                c[k] = true;
            }
        }
        c
    };
    for (f, c) in s.funcs.iter_mut().zip(cross) {
        f.cross = c;
    }
    s.full = crate::simplify::all_lanes(&s.funcs[0]);
    for f in s.funcs.iter().chain(std::iter::once(&s.full)) {
        verify(f).map_err(|e| Error(format!("{}: the SSA: {e}", f.name)))?;
    }
    Ok(s)
}

/// Where a value's address may be: in a kernel argument's buffer (bit `k` of `args`, the function's argument `k`:
/// the kernel's, or a callee's, whose caller's argument tells), or elsewhere unknown (a pointer read from memory or a
/// call's). A frame's, the threadgroup's or constant memory's address is none of these.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Roots {
    args: u64,
    unknown: bool,
}

impl Roots {
    fn or(self, o: Roots) -> Roots {
        Roots { args: self.args | o.args, unknown: self.unknown || o.unknown }
    }

    fn arg(k: u32) -> Roots {
        if k < 64 { Roots { args: 1 << k, unknown: false } } else { Roots { args: 0, unknown: true } }
    }
}

/// Each value's `Roots` in `f`, given what each function it calls writes (`writes`).
fn roots_of(f: &Func) -> Vec<Roots> {
    let none = Roots::default();
    let unknown = Roots { args: 0, unknown: true };
    let mut r = vec![none; f.insts.len()];
    // A block parameter's: its jumps' arguments' (until no more change: a loop's back edge).
    let mut params: HashMap<(u32, u32), Roots> = HashMap::new();
    let at = |r: &[Roots], x: u32| r.get(x as usize).copied().unwrap_or(none);
    loop {
        let mut changed = false;
        for (b, blk) in f.blocks.iter().enumerate() {
            for &x in blk.params.iter().chain(&blk.insts) {
                let i = f.inst(x);
                let n = match i.op {
                    O::Arg => {
                        if i.m == M::PTR { Roots::arg(i.a) } else { none }
                    }
                    O::Cast | O::First | O::LaneOp => at(&r, i.a),
                    O::Bin => at(&r, i.a).or(at(&r, i.b)),
                    O::Select => at(&r, i.b).or(at(&r, i.c)),
                    O::Param => params.get(&(b as u32, i.a)).copied().unwrap_or(none),
                    O::Const | O::Undef | O::FrameAddr | O::Shared | O::Global => none,
                    _ if i.m == M::PTR => unknown,
                    _ => none,
                };
                if r[x as usize] != n {
                    r[x as usize] = n;
                    changed = true;
                }
                if i.op == O::Jump {
                    for (k, &y) in f.args_of(i).iter().enumerate() {
                        let e = params.entry((i.a, k as u32)).or_default();
                        let m = e.or(at(&r, y));
                        if *e != m {
                            *e = m;
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            return r;
        }
    }
}

/// Whether no function of `funcs` (the kernel's first) writes a byte of a buffer of the kernel's arguments
/// `aliased`: each store's, copy's, zeroing's and atomic's address is elsewhere (`Roots`), through its calls too.
fn unwritten(funcs: &[Func], aliased: &std::collections::BTreeSet<u32>) -> bool {
    // What each function writes, by its arguments: until no more change (no call recurses).
    let mut writes = vec![Roots::default(); funcs.len()];
    for _ in 0..=funcs.len() {
        let mut changed = false;
        for (k, f) in funcs.iter().enumerate() {
            let r = roots_of(f);
            let mut w = Roots::default();
            for i in &f.insts {
                match i.op {
                    O::Store | O::Copy | O::Zero | O::Atomic => w = w.or(r[i.a as usize]),
                    O::MatrixGemm | O::MatrixSgMma => w.unknown = true,
                    O::Call => {
                        let c = writes[i.a as usize];
                        w.unknown |= c.unknown;
                        for (j, &y) in f.args_of(i).iter().enumerate() {
                            if j < 64 && c.args >> j & 1 != 0 {
                                w = w.or(r[y as usize]);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if writes[k] != w {
                writes[k] = w;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let w = writes[0];
    !w.unknown && aliased.iter().all(|&k| k < 64 && w.args >> k & 1 == 0)
}

/// The frame's variables copied whole into (offset and size), each copy's source: a buffer's bytes (`None`) or another
/// variable whole.
type Copies = HashMap<(u32, u32), Vec<Option<(u32, u32)>>>;

/// Calls' wants (`Func::wants`): node, version called, each argument's.
type Wants = Vec<(u32, u32, Vec<bool>)>;

/// A structure kept as a value per field (`Fb::split`): its fields (offset in it, type), and whether its bytes are
/// read whole (copied from, or passed by value), so that its fields' writes are its frame bytes' too.
#[derive(Clone, Default)]
struct Fields {
    at: std::collections::BTreeMap<u32, M>,
    /// Its fields that are structures (offset in it, size): copied into or read whole, their bytes in the frame
    /// (each field of them read and written there, not kept per field).
    regions: std::collections::BTreeMap<u32, u32>,
    read_whole: bool,
    /// Copied into whole (its bytes past its named fields another's), and returned.
    copied_in: bool,
    returned: bool,
}

/// How a `Local` node (plus constant offsets) is used, for `Fb::split`.
enum Use {
    /// A load, store or update of the value at this offset in the variable, of this type.
    Field(u32, M),
    /// The destination of a copy of the whole variable.
    CopyIn,
    /// Its bytes read whole: a copy's source, an aggregate's value, an aggregate passed by value.
    Whole,
    /// The function's result (`Kind::Return`'s value): stored at its slot field by field.
    Ret,
    /// A field that is a structure (offset, size), copied into or read whole.
    Region(u32, u32),
    Other,
}

/// A field's variable (`Fb::split`): at its offset in the frame, by size, apart from `local`'s.
fn field_var(o: u32, s: u32) -> u64 {
    local(o, 0x80 | s)
}

/// A function's builder.
struct Fb<'a, 't> {
    v: &'a View<'t>,
    exits: &'a [bool],
    bodies: &'a HashMap<u32, (usize, usize)>,
    built: &'a [Option<Func>],
    kernel: bool,
    /// The program's constant memory (`build`'s `data`).
    data: &'a [u8],
    insts: Vec<Inst>,
    /// Each value's block (a parameter's too).
    at: Vec<u32>,
    blocks: Vec<Block>,
    preds: Vec<Vec<u32>>,
    sealed: Vec<bool>,
    /// Whether a block has its terminator.
    ended: Vec<bool>,
    cur: u32,
    defs: HashMap<(u32, u64), V>,
    incomplete: HashMap<u32, Vec<(u64, V)>>,
    /// A loop's header (unsealed while its body is built) and the variables (`local`'s) its loop writes: one it does
    /// not is read before the loop, no block parameter (whose value, not yet known, is not `stable`).
    loop_writes: HashMap<u32, std::collections::HashSet<u64>>,
    /// A loop's header's mask of the lanes running (a block parameter) and the mask before the loop, which holds its
    /// lanes: lanes only leave a loop (`one_lane`).
    within_mask: HashMap<V, V>,
    /// The headers of the uniform loops taken as running every lane together (`loop_`): `CUR` there is the mask
    /// before the loop, and the variables the loop writes are uniform while its body is built (`stable`), each such
    /// block parameter and its header kept (`opt_params`). A loop whose body made a mask of lanes (`splits`,
    /// `loop_refuted`), or whose back edge brings a value in lanes or not every lane (`opt_loops`, in `finish`), is
    /// refuted as `NOT_AGREED`'s conditions are, and built again in lanes.
    opt_headers: HashSet<u32>,
    opt_params: Vec<(V, u32)>,
    splits: u32,
    loop_refuted: Vec<usize>,
    /// Each such loop (node, header, `CUR` at its back edge), checked once the shapes are known (`finish`).
    opt_loops: Vec<(usize, u32, V)>,
    phis: HashMap<V, Phi>,
    /// A value replaced by another (`repl[x] == x` when kept).
    repl: Vec<V>,
    /// Sealed merge blocks currently being resolved in `read_in`, with their lazily allocated phi if a cycle hit them.
    visiting: HashMap<(u32, u64), Option<V>>,
    /// Each variable's type.
    var_m: HashMap<u64, M>,
    /// The frame's variables kept as values: `(offset, size, owner)` to a unique `LOCAL`-range SSA variable ID, so
    /// sibling inlined calls sharing `base + region` never collide on floatness or aggregate overlap.
    promoted: HashMap<(u32, u32, usize), u64>,
    /// The inlined call node currently being lowered (`OWN_BODY` for the function's own body).
    owner: usize,
    /// The frame's structures kept as a value per field (offset and size): each field's value its own variable
    /// (`field_var`), its shape its own, whatever the others' (one written in lanes leaves the rest uniform).
    split: HashMap<(u32, u32), Fields>,
    /// The frame's variables (offset and size, and the inlined call whose they are: `OWN_BODY` for the function's
    /// own) written or whose address is taken other than to read: the others, an aggregate parameter among them, may
    /// be read where their bytes are (`bytes_at`).
    written: std::collections::HashSet<(u32, u32, usize)>,
    /// Whether a structure copied whole from a kernel's buffer may be read where it lies (`aliasable`): `build`'s
    /// first try; its second, when the kernel may write such a buffer, has none.
    alias_ok: bool,
    /// The frame's variables (offset and size) written only by copies of the whole of them, their addresses otherwise
    /// only read through or passed to calls: one such copy's source is the variable's address (`alias_var`).
    aliasable: std::collections::HashSet<(u32, u32)>,
    /// The frame's variables (offset, size and owner, as `written`'s) written other than by a copy of the whole of
    /// them, or whose address is taken other than to read or to pass to a call.
    escaped: std::collections::HashSet<(u32, u32, usize)>,
    /// The addresses in a kernel's buffer a variable is read at (an `aliasable` copy's source, and offsets into it):
    /// the buffer's argument.
    alias_root: HashMap<V, u32>,
    /// Copies' sources read in place whose buffer the builder could not yet tell (a loop's parameter, its back edge
    /// not built): `function` checks each is in one kernel buffer's once built, else `NOT_ALIASED`.
    pending: Vec<V>,
    /// The kernel's arguments whose buffers its variables are read in (`alias_root`'s), `build`'s.
    aliased: &'a std::cell::RefCell<std::collections::BTreeSet<u32>>,
    /// Each function's version with its pointer arguments uniform (`build`'s `uniform`).
    uniform: &'a HashMap<usize, usize>,
    /// The functions (by index) whose version in lanes tests its pointers itself (`build_with`'s `inside`).
    inside: &'a HashSet<usize>,
    /// Whether the vector tape's levels are this function's (`agreed`): not a library function's (`inside`), built
    /// alike for every kernel, its values' shapes its arguments' and operations' alone.
    levels: bool,
    /// A read-only aggregate parameter's bytes where they are: a kernel's where its launch put them, an inlined
    /// call's where its argument's are (a read-only one's), so no lane copies it into its frame.
    bytes_at: HashMap<(u32, u32), V>,
    /// The uniform addresses of read-only bytes (`bytes_at`'s, and offsets into them), made in the entry block.
    read_only: std::collections::HashSet<V>,
    /// Each lane's address of read-only bytes (a by-value structure argument of each lane's, `bytes_at`'s, and
    /// offsets into them): read where they lie, no lane's copy made, so lanes passing one structure pass one address.
    read_lanes: std::collections::HashSet<V>,
    /// The frame's variables (offset and size) kept once for the lanes, at their first lane's place (`one_vars`): each
    /// write of them a uniform value under the call's lanes, their address only read through or passed where the
    /// callee writes nothing through it. Their addresses are uniform, so the calls they are passed to are the
    /// callees' versions with that pointer uniform.
    ones: std::collections::HashSet<(u32, u32)>,
    /// A library function's (`levels` false) conditions its build found to differ among its lanes (`NOT_AGREED`):
    /// every other condition is taken as agreed (`agreed_cond`), and the first lane's value each taking made
    /// (`assumed`, by its condition's node) is checked uniform as it is finished.
    refuted: std::collections::HashSet<usize>,
    assumed: Vec<(usize, V)>,
    /// The version being built (`build`'s index), the node of the call being made (`call`), the versions of callees
    /// for the shapes its calls' arguments had (by this version, the call's node and the version it called; a version
    /// with more of them uniform), and each call made (its value, node, the version as `sites` keys it).
    ver: usize,
    site: usize,
    /// The version the last call called (`call_to`): its result's place (`Func::ret_one`) is that version's.
    called: usize,
    /// The versions for calls' shapes, by this version, the call's node and the function called (its version in
    /// lanes, `versions`' first of it: whichever of its versions the call would make, its uniform-pointer one too).
    sites: &'a HashMap<(usize, usize, usize), usize>,
    /// Each version's function (`build`'s `versions`).
    versions: &'a [u32],
    /// Each function's version of one lane (`build`'s `one_of`): a call at most one lane makes calls it.
    one_of: Option<&'a HashMap<usize, usize>>,
    /// Each call also whether at most one lane makes it (`one_lane`): it calls the callee's version of one lane.
    calls: Vec<(V, usize, usize, bool)>,
    /// Each call's arguments whether uniform as the call was built (`calls`' order): where a build is refuted
    /// (`NOT_AGREED`), the wants of its calls by them (`lost_wants`), which the build kept would not make (a loop taken
    /// as running its lanes together makes uniform what the build in lanes does not).
    built_uni: Vec<Vec<bool>>,
    /// `Func::temps`.
    result_temps: Vec<(u32, u32)>,
    /// The variable (its frame offset) a copy of an inlined call's structure result offers the call as the place its
    /// result is written (`in_place`), taken by the next call built.
    dest: Option<u32>,
    /// Where the body being built writes its structure result: an inlined call's variable it is copied to (`dest`),
    /// else its slot.
    ret_at: Option<u32>,
    /// Variables of inlined bodies (offset and size) whose place is another (the call's `dest`): the variable each
    /// of the body's `return`s returns.
    renamed: Vec<((u32, u32), u32)>,
    /// The body whose statements are being built: the function's, or an inlined call's.
    body_root: usize,
    /// A function kept a call with a structure to return: its last argument, where its caller wants the result, as
    /// bytes from its slot (`call_with`). None in an inlined call's body.
    ret_dest: Option<V>,
    /// The call being made returns a structure (`call_with`): the place it is wanted, its bytes, and the callee's
    /// slot (past the caller's frame). Its last argument the bytes from the one to the other (`call_to`).
    dest_call: Option<(u32, u32, u32)>,
    lost_wants: Option<&'a std::cell::RefCell<Wants>>,
    /// Whether this version is the one for calls that at most one lane makes (`one_lane` of its entry).
    one_entry: bool,
    /// Its arguments each lane's own in every call of this version (`distinct`): a kernel's body's lane index.
    distinct_args: Vec<bool>,
    /// The arguments `distinct` was asked of (`Func::asks`).
    asks: std::cell::RefCell<Vec<bool>>,
    /// `Func::same_calls`.
    same_calls: Vec<(u32, Vec<u8>)>,
    /// The functions whose calls are each running lane's in turn (`build_with`'s `cold`).
    cold: HashSet<usize>,
    /// `Func::gone`.
    gone: Vec<V>,
    /// The masks of every lane still in the function: the entry's less lanes gone for good (`rejoin`).
    live: HashSet<V>,
    /// The functions of `inside` no call passes pointers that may be one (`build_with`'s `apart`): their version in
    /// lanes tests nothing (only one running lane would find them one).
    apart: HashSet<usize>,
    /// The last mask `one_of_lane` asked `one_lane` of, and its answer.
    one_memo: (V, bool),
    /// The loops a `break` or `continue` leaves, innermost last (a `switch` and an inlined call's body, which a
    /// `break` of theirs does not leave, a `None`): a loop of a uniform condition's lanes of its iteration (the mask
    /// it begins with), its exit and its step. All of them leaving together is a jump there (`leave`).
    loops: Vec<Option<(V, u32, u32)>>,
    /// The values made once in the entry block past its constants and arguments (`in_entry`), by instruction.
    entry_vals: HashMap<EntryKey, V>,
    entry_made: std::collections::HashSet<V>,
    /// The node being made is an operand of an operation in lanes (`expr`): its value is the lanes', not made once.
    lanes_parent: bool,
    entry: V,
    temps: u64,
    extra: Vec<u32>,
    /// Values made once: constants, `Entry`, `NoLanes`, `Undef` by type, in the entry block.
    consts: HashMap<(O, u32, u32, u32), V>,
    /// The phis each value is an operand of.
    phi_users: HashMap<V, Vec<V>>,
    /// Whether a value is uniform whatever its block's parameters turn out to be (none of its operands one): what a
    /// branch may be on as it is made.
    stable: Vec<bool>,
    /// The region in a lane's frame of the body being built (the function's, or an inlined call's): a call from it
    /// advances the frame past it.
    region: u32,
    /// Where the body being built is in the function's frame: 0, or past the regions of the calls it is inlined in.
    base: u32,
    /// The body's returned lanes (a mask variable) and its result: `RET` and `RESULT`, or an inlined call's own.
    rv: u64,
    res: u64,
    /// The ends of a uniform branch's sides whose lanes have all left (a `return`, a `break`, a `continue`), not
    /// yet ended: each goes on past the statements its exit skips (`stmts`), never through the code under the lanes
    /// that remain, so that code's lanes stay what they were (the entry's, where they were).
    dead: Vec<u32>,
    /// Whether the statement being built is followed by those its exits skip (`stmts`): its sides' ends may go
    /// past them (`dead`).
    skips: bool,
    /// A declaration's value being written (`Kind::Store`'s `declares`): in every lane, unmasked.
    declaring: bool,
    /// The lanes running at each variable's declaration (by its key and its number in the tape), the lanes that
    /// have it: a lane not among them reads none of its values.
    decl_cur: HashMap<(u64, u32), V>,
    /// The variable being written, of those (`decl_cur`'s key).
    writing: Option<(u64, u32)>,
    /// Each select of a variable's new value in the lanes running and its old in the others, and the lanes that
    /// had the variable at its declaration: where the two are the same lanes, the select is its new value.
    scoped: HashMap<V, V>,
    /// The variables declared (`decl_cur`'s keys), in order; those declared in a statement list before its last
    /// statement, a loop, by that loop (`stmts`): none of them is read past it.
    decls: Vec<(u64, u32)>,
    dies_with: HashMap<usize, HashSet<(u64, u32)>>,
    /// The loops being built, innermost last: the variables that die with each (`dies_with`), and its masks of every
    /// lane still in it (its body's first, its step's). A lane not in such a mask has left the loop and reads none of
    /// those variables again: `assign` writes one whole under it.
    loop_scope: Vec<LoopScope>,
}

type LoopScope = (HashSet<(u64, u32)>, Vec<V>);

impl<'a, 't> Fb<'a, 't> {
    #[allow(clippy::too_many_arguments)]
    fn new(v: &'a View<'t>, exits: &'a [bool], bodies: &'a HashMap<u32, (usize, usize)>, built: &'a [Option<Func>], _root: usize, kernel: bool, data: &'a [u8], aliased: &'a std::cell::RefCell<std::collections::BTreeSet<u32>>, uniform: &'a HashMap<usize, usize>, inside: &'a HashSet<usize>, sites: &'a HashMap<(usize, usize, usize), usize>) -> Self {
        Fb {
            v,
            exits,
            bodies,
            built,
            kernel,
            data,
            insts: Vec::new(),
            at: Vec::new(),
            blocks: Vec::new(),
            preds: Vec::new(),
            sealed: Vec::new(),
            ended: Vec::new(),
            cur: 0,
            defs: HashMap::new(),
            incomplete: HashMap::new(),
            loop_writes: HashMap::new(),
            within_mask: HashMap::new(),
            opt_headers: HashSet::new(),
            opt_params: Vec::new(),
            splits: 0,
            loop_refuted: Vec::new(),
            opt_loops: Vec::new(),
            phis: HashMap::new(),
            repl: Vec::new(),
            visiting: HashMap::new(),
            var_m: HashMap::new(),
            promoted: HashMap::new(),
            owner: OWN_BODY,
            split: HashMap::new(),
            written: std::collections::HashSet::new(),
            alias_ok: true,
            aliasable: std::collections::HashSet::new(),
            escaped: std::collections::HashSet::new(),
            alias_root: HashMap::new(),
            pending: Vec::new(),
            aliased,
            uniform,
            inside,
            levels: true,
            bytes_at: HashMap::new(),
            read_only: std::collections::HashSet::new(),
            read_lanes: std::collections::HashSet::new(),
            ones: std::collections::HashSet::new(),
            refuted: std::collections::HashSet::new(),
            assumed: Vec::new(),
            ver: 0,
            site: 0,
            called: 0,
            sites,
            versions: &[],
            one_of: None,
            calls: Vec::new(),
            built_uni: Vec::new(),
            lost_wants: None,
            result_temps: Vec::new(),
            dest: None,
            ret_at: None,
            renamed: Vec::new(),
            body_root: _root,
            ret_dest: None,
            dest_call: None,
            one_entry: false,
            distinct_args: Vec::new(),
            asks: std::cell::RefCell::new(Vec::new()),
            same_calls: Vec::new(),
            cold: HashSet::new(),
            gone: Vec::new(),
            live: HashSet::new(),
            apart: HashSet::new(),
            one_memo: (NONE, false),
            loops: Vec::new(),
            entry_vals: HashMap::new(),
            entry_made: std::collections::HashSet::new(),
            lanes_parent: false,
            entry: NONE,
            temps: 0,
            extra: Vec::new(),
            consts: HashMap::new(),
            phi_users: HashMap::new(),
            stable: Vec::new(),
            region: 0,
            base: 0,
            rv: RET,
            res: RESULT,
            dead: Vec::new(),
            skips: false,
            declaring: false,
            decl_cur: HashMap::new(),
            writing: None,
            scoped: HashMap::new(),
            decls: Vec::new(),
            dies_with: HashMap::new(),
            loop_scope: Vec::new(),
        }
    }

    /// The frame's variables kept as values: those every access of reads or writes whole, at one type's size, by
    /// its `Local` directly, never as an address. A function's parameters among them.
    fn promote(&mut self, root: usize, args: &[(u32, M)]) {
        // Each variable (its offset and size: variables of disjoint scopes share places) and whether it may be kept,
        // and whether as a float. A variable is one size, so another size at its offset is another variable.
        let mut seen: HashMap<(u32, u32, usize), (bool, Option<bool>)> = HashMap::new();
        let mut written = std::collections::HashSet::new();
        let (mut whole, mut other) = (HashMap::new(), std::collections::HashSet::new());
        self.scan(root, 0, self.region, OWN_BODY, &mut seen, &mut written, &mut whole, &mut other);
        self.written = written;
        // Those whose every copy is of a buffer's bytes or of another such variable's.
        let unowned: std::collections::HashSet<(u32, u32)> = other.iter().map(|&(o, s, _)| (o, s)).collect();
        let mut a: std::collections::HashSet<(u32, u32)> = whole.keys().filter(|k| !unowned.contains(*k)).copied().collect();
        loop {
            let out: Vec<(u32, u32)> = a.iter().filter(|k| whole[*k].iter().any(|f| f.is_some_and(|f| !a.contains(&f)))).copied().collect();
            if out.is_empty() {
                break;
            }
            for k in out {
                a.remove(&k);
            }
        }
        self.aliasable = a;
        self.escaped = other;
        for &(off, m) in args {
            let e = seen.entry((off, m.bytes(), OWN_BODY)).or_insert((true, Some(m.float())));
            if m.is_agg() {
                e.0 = false;
            }
        }
        let mut promoted_keys: Vec<(u32, u32, usize)> = seen.into_iter().filter(|(_, e)| e.0).map(|(k, _)| k).collect();
        promoted_keys.sort_unstable();
        self.promoted = promoted_keys.into_iter().enumerate().map(|(idx, k)| (k, LOCAL + idx as u64)).collect();
        let mut fields = HashMap::new();
        let mut params = std::collections::HashSet::new();
        for &(off, m) in args {
            params.insert((off, m.bytes()));
        }
        self.split_scan(root, 0, self.region, &mut fields, &mut params);
        // A structure copied into and returned: its bytes the copy's, past the fields it names, returned whole.
        for f in fields.values_mut().flatten() {
            if f.copied_in && f.returned {
                f.read_whole = true;
            }
            // A field inside a structure field is read and written in the frame, as the structure's bytes.
            let regions = f.regions.clone();
            f.at.retain(|&o, m| !regions.iter().any(|(&r, &n)| o < r + n && r < o + m.bytes()));
        }
        self.split = fields
            .into_iter()
            .filter_map(|(k, f)| f.map(|f| (k, f)))
            .filter(|(k, f)| !params.contains(k) && !self.aliasable.contains(k) && !self.promoted.contains_key(&(k.0, k.1, OWN_BODY)) && !f.at.is_empty() && Self::fields_apart(k.1, &f.at) && Self::regions_apart(k.1, &f.regions))
            .collect();
    }

    /// Whether fields `at` lie apart in a structure of `size` bytes, none past its end.
    fn fields_apart(size: u32, at: &std::collections::BTreeMap<u32, M>) -> bool {
        let mut end = 0;
        for (&o, m) in at {
            if o < end || o + m.bytes() > size {
                return false;
            }
            end = o + m.bytes();
        }
        true
    }

    /// Whether structure fields `regions` lie apart in a structure of `size` bytes.
    fn regions_apart(size: u32, regions: &std::collections::BTreeMap<u32, u32>) -> bool {
        let mut end = 0;
        for (&o, &n) in regions {
            if o < end || o + n > size {
                return false;
            }
            end = o + n;
        }
        true
    }

    /// `split`'s structures of the body at `root` (at `base` in the frame, its region `region`) and of each call it
    /// inlines: each variable of more than 8 bytes and each use of it (`Use`), any other use making it none
    /// (`None`). An inlined call's parameters (`params`) are written by its call, and none.
    fn split_scan(&self, root: usize, base: u32, region: u32, fields: &mut HashMap<(u32, u32), Option<Fields>>, params: &mut std::collections::HashSet<(u32, u32)>) {
        let v = self.v;
        for i in root..root + v.size(root) {
            if v.kind(i) == Kind::Call {
                let (body, k) = self.bodies[&v.w(i, 3)];
                if k == INLINE {
                    let bp = v.p(body);
                    let at = base + region;
                    for a in 0..bp[6] as usize {
                        params.insert((at + bp[7 + 2 * a], M(bp[8 + 2 * a]).bytes()));
                    }
                    self.split_scan(v.child(body, 0), at, crate::vector::region(bp[2], M(bp[4])), fields, params);
                }
                continue;
            }
            if v.kind(i) != Kind::Local {
                continue;
            }
            let p = v.p(i);
            let (off, size, inner) = (p[0] + base, p[1], p[2]);
            if size <= 8 {
                continue;
            }
            let e = fields.entry((off, size)).or_insert_with(|| Some(Fields::default()));
            let Some(f) = e else { continue };
            match self.field_use(i, inner) {
                Use::Field(o, m) => match f.at.get(&o) {
                    Some(&x) if x != m => *e = None,
                    _ => {
                        f.at.insert(o, m);
                    }
                },
                Use::CopyIn => f.copied_in = true,
                Use::Ret => f.returned = true,
                Use::Whole => f.read_whole = true,
                Use::Region(o, n) => match f.regions.get(&o) {
                    Some(&x) if x != n => *e = None,
                    _ => {
                        f.regions.insert(o, n);
                    }
                },
                Use::Other => *e = None,
            }
        }
    }

    /// How `Local` node `i`, at offset `inner` in its variable, is used (`Use`).
    fn field_use(&self, i: usize, inner: u32) -> Use {
        let v = self.v;
        let size = v.w(i, 1);
        let (mut t, mut inner) = (i, inner);
        loop {
            let Some(par) = (0..t).rev().find(|&j| j + v.size(j) > t) else { return Use::Other };
            let first = v.child(par, 0) == t;
            match v.kind(par) {
                Kind::Bin if first && matches!(Op::of(v.w(par, 0)), Op::Add | Op::Sub) && M(v.w(par, 1)) == M::PTR => {
                    let Some(c) = constant(v, v.child(par, 1)) else { return Use::Other };
                    inner = if Op::of(v.w(par, 0)) == Op::Add { inner.wrapping_add(c as u32) } else { inner.wrapping_sub(c as u32) };
                    t = par;
                }
                Kind::Load if first => {
                    let m = M(v.w(par, 0));
                    if !m.is_agg() {
                        return Use::Field(inner, m);
                    }
                    if inner != 0 {
                        return Use::Region(inner, m.bytes());
                    }
                    let ret = (0..par).rev().find(|&j| j + v.size(j) > par).is_some_and(|r| v.kind(r) == Kind::Return && v.w(r, 0) != 0 && v.w(r, 2) != NO_SLOT);
                    return if ret { Use::Ret } else { Use::Whole };
                }
                Kind::Return if first && v.w(par, 2) != NO_SLOT => return if inner == 0 { Use::Ret } else { Use::Other },
                Kind::Store if first => {
                    let m = M(v.w(par, 0));
                    return if m.is_agg() { Use::Other } else { Use::Field(inner, m) };
                }
                Kind::Update if first => {
                    let m = M(v.w(par, 1));
                    return if m.is_agg() { Use::Other } else { Use::Field(inner, m) };
                }
                Kind::Copy if first => {
                    let n = v.w(par, 0);
                    return if inner == 0 && n == size { Use::CopyIn } else { Use::Region(inner, n) };
                }
                Kind::Copy if v.child(par, 1) == t => {
                    let n = v.w(par, 0);
                    return if inner == 0 && n == size { Use::Whole } else { Use::Region(inner, n) };
                }
                Kind::Call => {
                    let (body, k) = self.bodies[&v.w(par, 3)];
                    let bp = v.p(body);
                    let Some(a) = v.children(par).position(|c| c == t) else { return Use::Other };
                    if (a as u32) >= bp[6] {
                        return Use::Other;
                    }
                    let pm = M(bp[8 + 2 * a]);
                    if pm.is_agg() {
                        return if inner == 0 && pm.bytes() == size { Use::Whole } else { Use::Region(inner, pm.bytes()) };
                    }
                    // Its address to a called function that never writes through it (`Func::arg_written`): its
                    // bytes read.
                    let reads = pm == M::PTR && inner == 0 && k != INLINE && self.built.get(k).and_then(|f| f.as_ref()).is_some_and(|f| !f.arg_written.get(a).copied().unwrap_or(true));
                    return if reads { Use::Whole } else { Use::Other };
                }
                _ => return Use::Other,
            }
        }
    }

    /// The field variable node `a` (a `Local`, plus constant offsets) addresses, of type `m`, in a `split` structure.
    fn field_of(&self, a: usize, m: M) -> Option<(u64, bool)> {
        let (off, size, inner) = self.direct(a)?;
        let f = self.split.get(&(off, size))?;
        (f.at.get(&inner) == Some(&m)).then(|| (field_var(off + inner, m.bytes()), f.read_whole))
    }

    /// `promote`'s variables of the body at `root`, at `base` in the frame, its region `region`, and of each call it
    /// inlines (past its region), their parameters too.
    #[allow(clippy::too_many_arguments)]
    fn scan(
        &self,
        root: usize,
        base: u32,
        region: u32,
        owner: usize,
        seen: &mut HashMap<(u32, u32, usize), (bool, Option<bool>)>,
        written: &mut std::collections::HashSet<(u32, u32, usize)>,
        whole: &mut Copies,
        other: &mut std::collections::HashSet<(u32, u32, usize)>,
    ) {
        let v = self.v;
        for i in root..root + v.size(root) {
            if v.kind(i) == Kind::Call {
                let (body, k) = self.bodies[&v.w(i, 3)];
                if k == INLINE {
                    let bp = v.p(body);
                    let at = base + region;
                    self.scan(v.child(body, 0), at, crate::vector::region(bp[2], M(bp[4])), i, seen, written, whole, other);
                    for a in 0..bp[6] as usize {
                        let (off, m) = (bp[7 + 2 * a], M(bp[8 + 2 * a]));
                        let e = seen.entry((at + off, m.bytes(), i)).or_insert((true, Some(m.float())));
                        if m.is_agg() {
                            e.0 = false;
                        }
                    }
                }
                continue;
            }
            if v.kind(i) != Kind::Local {
                continue;
            }
            let p = v.p(i);
            let (off, size, inner) = (p[0] + base, p[1], p[2]);
            let parent_ok = self.whole_access(i);
            if !self.reads_only(i) {
                written.insert((off, size, owner));
                // Its copies' sources: a buffer's bytes (`None`) or the whole of another variable (an aliased one's
                // its source's), never a call's result.
                let src = if self.whole_copy_into(i) { Some(v.child(i - 1, 1)) } else { None };
                let from = src.and_then(|c| match v.kind(c) {
                    Kind::Call => None,
                    Kind::Local if v.w(c, 2) == 0 => Some(Some((v.w(c, 0) + base, v.w(c, 1)))),
                    Kind::Local => None,
                    _ => Some(None),
                });
                if let Some(f) = from {
                    whole.entry((off, size)).or_default().push(f);
                } else if !self.passed(i) {
                    other.insert((off, size, owner));
                }
            }
            let e = seen.entry((off, size, owner)).or_insert((true, None));
            if inner != 0 || parent_ok.is_none() {
                e.0 = false;
            }
            if let Some(m) = parent_ok {
                if m.bytes() != size || m.is_agg() {
                    e.0 = false;
                }
                match e.1 {
                    None => e.1 = Some(m.float()),
                    Some(f) if f != m.float() => e.0 = false,
                    _ => {}
                }
            }
        }
    }

    /// If `Local` node `i` is the address of its parent's whole access (a `Load`, `Store` or `Update` of it, as its
    /// first child): the access's type.
    /// Whether `Local` node `i`, plus constant offsets, is only read through: the address of a load, or a copy's
    /// source.
    fn reads_only(&self, i: usize) -> bool {
        let v = self.v;
        let mut t = i;
        loop {
            // The parent: the nearest node before `t` whose subtree holds it.
            let Some(par) = (0..t).rev().find(|&j| j + v.size(j) > t) else { return false };
            match v.kind(par) {
                Kind::Bin if matches!(Op::of(v.w(par, 0)), Op::Add | Op::Sub) && M(v.w(par, 1)) == M::PTR && v.child(par, 0) == t && constant(v, v.child(par, 1)).is_some() => t = par,
                Kind::Load => return v.child(par, 0) == t,
                Kind::Copy => return v.child(par, 1) == t,
                // An aggregate passed by value (the callee's parameter an aggregate, its copy).
                Kind::Call => {
                    let (body, _) = self.bodies[&v.w(par, 3)];
                    let bp = v.p(body);
                    let Some(a) = v.children(par).position(|c| c == t) else { return false };
                    return (a as u32) < bp[6] && M(bp[8 + 2 * a]).is_agg();
                }
                _ => return false,
            }
        }
    }

    /// Whether `Local` node `i` is the destination of a copy of the whole of its variable.
    fn whole_copy_into(&self, i: usize) -> bool {
        let v = self.v;
        let p = v.p(i);
        // A copy's first word is its bytes.
        i > 0 && v.kind(i - 1) == Kind::Copy && v.child(i - 1, 0) == i && p[2] == 0 && v.w(i - 1, 0) == p[1]
    }

    /// Whether `Local` node `i`, plus offsets (constant or not), is only read through (the address of a load, or a
    /// copy's source) or is an argument of a call (a write through it, the callee's, is of the bytes the variable is
    /// read at: `build`'s check finds it).
    fn passed(&self, i: usize) -> bool {
        let v = self.v;
        let mut t = i;
        loop {
            let Some(par) = (0..t).rev().find(|&j| j + v.size(j) > t) else { return false };
            match v.kind(par) {
                Kind::Bin if matches!(Op::of(v.w(par, 0)), Op::Add | Op::Sub) && M(v.w(par, 1)) == M::PTR && v.child(par, 0) == t => t = par,
                Kind::Load => return v.child(par, 0) == t,
                Kind::Copy => return v.child(par, 1) == t,
                Kind::Call => return true,
                _ => return false,
            }
        }
    }

    /// Whether address `x` is a block parameter's, plus or minus offsets (`pending`).
    fn of_param(&self, x: V) -> bool {
        let i = &self.insts[x as usize];
        match i.op {
            O::Param => true,
            O::Cast => self.of_param(i.a),
            O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => self.of_param(i.a) || self.of_param(i.b),
            _ => false,
        }
    }

    /// The kernel's argument whose buffer address `x` is in (the argument, plus or minus offsets, or an aliased
    /// variable's address), if known.
    fn root_arg(&self, x: V) -> Option<u32> {
        if let Some(&k) = self.alias_root.get(&x) {
            return Some(k);
        }
        let i = &self.insts[x as usize];
        match i.op {
            O::Arg if self.kernel && i.m == M::PTR => Some(i.a),
            O::Cast => self.root_arg(i.a),
            O::Bin if i.m == M::PTR && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub) => match (self.root_arg(i.a), self.root_arg(i.b)) {
                (Some(k), None) | (None, Some(k)) => Some(k),
                _ => None,
            },
            _ => None,
        }
    }

    fn whole_access(&self, i: usize) -> Option<M> {
        let v = self.v;
        // The parent: the nearest node before `i` whose subtree holds it, `i` its first child.
        if i == 0 {
            return None;
        }
        let par = i - 1;
        if par + v.size(par) <= i {
            return None;
        }
        match v.kind(par) {
            Kind::Load => Some(M(v.w(par, 0))),
            Kind::Store => Some(M(v.w(par, 0))),
            Kind::Update => Some(M(v.w(par, 1))),
            _ => None,
        }
    }

    // The blocks and values.

    fn block(&mut self) -> u32 {
        self.blocks.push(Block::default());
        self.preds.push(Vec::new());
        self.sealed.push(false);
        self.ended.push(false);
        (self.blocks.len() - 1) as u32
    }

    fn push(&mut self, i: Inst) -> V {
        let x = self.insts.len() as V;
        let st = self.stable_of(&i);
        self.insts.push(i);
        self.repl.push(x);
        self.stable.push(st);
        self.at.push(self.cur);
        self.blocks[self.cur as usize].insts.push(x);
        x
    }

    /// A value made once, in the entry block (before its terminator, which a later one is put before).
    fn once(&mut self, op: O, m: M, a: u32, b: u32) -> V {
        let key = (op, m.0, a, b);
        if let Some(&x) = self.consts.get(&key) {
            return x;
        }
        let x = self.insts.len() as V;
        let mut i = Inst::new(op, m, a, b, 0, 0);
        i.shape = match op {
            O::Entry | O::NoLanes => Shape::Mask,
            _ => Shape::Uniform,
        };
        self.insts.push(i);
        self.repl.push(x);
        self.stable.push(true);
        self.at.push(0);
        let b0 = &mut self.blocks[0].insts;
        // The entry block's values made once go first.
        let at = b0.iter().position(|&y| !matches!(self.insts[y as usize].op, O::Const | O::Entry | O::NoLanes | O::Undef | O::Arg | O::Global | O::Shared)).unwrap_or(b0.len());
        b0.insert(at, x);
        self.consts.insert(key, x);
        x
    }

    /// Instruction `i` (a uniform value of values made in the entry block) made once there, after the values made
    /// there before it.
    fn in_entry(&mut self, mut i: Inst) -> V {
        let key: EntryKey = (i.op, i.sub, i.m.0, i.a, i.b, i.c, i.d);
        if let Some(&x) = self.entry_vals.get(&key) {
            return x;
        }
        i.shape = Shape::Uniform;
        let x = self.insts.len() as V;
        self.insts.push(i);
        self.repl.push(x);
        self.stable.push(true);
        self.at.push(0);
        let made = &self.entry_made;
        let b0 = &mut self.blocks[0].insts;
        let at = b0.iter().position(|&y| !matches!(self.insts[y as usize].op, O::Const | O::Entry | O::NoLanes | O::Undef | O::Arg | O::Global | O::Shared) && !made.contains(&y)).unwrap_or(b0.len());
        b0.insert(at, x);
        self.entry_made.insert(x);
        self.entry_vals.insert(key, x);
        x
    }

    fn konst(&mut self, m: M, x: u64) -> V {
        self.once(O::Const, m, x as u32, (x >> 32) as u32)
    }

    fn undef(&mut self, m: M) -> V {
        self.once(O::Undef, m, 0, 0)
    }

    fn none(&mut self) -> V {
        self.once(O::NoLanes, M::VOID, 0, 0)
    }

    fn ins(&mut self, op: O, m: M, a: u32, b: u32, c: u32, d: u32) -> V {
        self.push(Inst::new(op, m, a, b, c, d))
    }

    fn ins_sub(&mut self, op: O, sub: u32, m: M, [a, b, c, d]: [u32; 4]) -> V {
        let mut i = Inst::new(op, m, a, b, c, d);
        i.sub = sub as u8;
        self.push(i)
    }

    /// Value `x`'s shape set (as it is made).
    fn shaped(&mut self, x: V, s: Shape) -> V {
        self.insts[x as usize].shape = s;
        let i = self.insts[x as usize];
        self.stable[x as usize] = self.stable_of(&i);
        x
    }

    /// Whether instruction `i` is uniform whatever any block parameter turns out to be.
    fn stable_of(&self, i: &Inst) -> bool {
        match i.op {
            O::Const | O::Global | O::Shared | O::GroupInfo | O::Clock | O::Any | O::AnyGroup | O::Bits | O::Reduce | O::First | O::LanesAllEqual | O::Agree => true,
            // A variable one for the lanes (`ones`): its first lane's place. A call's result: its version's, chosen as
            // it is made (by its arguments' `is_uniform`).
            O::Arg | O::Atomic | O::FrameAddr | O::Call => i.shape == Shape::Uniform,
            O::Bin => self.is_uniform(i.a) && self.is_uniform(i.b),
            O::Un | O::Cast | O::LaneOp => i.uses().all(|u| self.is_uniform(u)),
            O::Load => self.is_uniform(i.a),
            _ => false,
        }
    }

    /// Whether `x` is uniform for good (`stable`).
    /// Whether mask `m` has at most one lane of its SIMD group: made of `lane == u`'s (`lane_is`).
    fn single(&self, m: V) -> bool {
        let i = self.insts[self.resolve(m) as usize];
        match i.op {
            O::NoLanes => true,
            O::MaskOf => lane_is(&self.insts, self.resolve(i.a)).is_some(),
            O::MAnd => self.single(i.a) || self.single(i.b),
            O::MAndNot => self.single(i.a),
            _ => false,
        }
    }

    /// Whether mask `m` has at most one running lane (more masks than `single`'s, which an atomic once for its SIMD
    /// group takes): the entry's of a version for calls of one lane (`one_entry`), `x == u`'s with `x` each lane's own
    /// (`distinct`), and a mask's lanes less all but one of them (`all_but_one`): what a phase of one item runs after
    /// its lanes past the first have returned. Its walks stop at `ONE_LANE_STEPS`.
    fn one_lane(&self, m: V) -> bool {
        let mut steps = ONE_LANE_STEPS;
        self.one_lane_in(m, &mut steps)
    }

    fn one_lane_in(&self, m: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(m) as usize];
        match i.op {
            O::NoLanes => true,
            O::Entry => self.one_entry,
            O::Param => self.within_mask.get(&self.resolve(m)).is_some_and(|&o| self.one_lane_in(o, steps)),
            O::MaskOf => lane_is(&self.insts, self.resolve(i.a)).is_some() || self.lane_cond(i.a, Op::Eq, steps),
            O::MAnd => self.one_lane_in(i.a, steps) || self.one_lane_in(i.b, steps),
            O::MAndNot => self.one_lane_in(i.a, steps) || self.all_but_one(i.a, i.b, steps),
            _ => false,
        }
    }

    /// Whether mask `b` has every lane of mask `a` but at most one: the entry's or all, `x != u`'s with `x` each lane's
    /// own (`distinct`), one of masks such, or `c & n` with `c` holding `a`'s lanes (`within`) and `n` such.
    fn all_but_one(&self, a: V, b: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(b) as usize];
        match i.op {
            O::Entry | O::AllLanes => true,
            O::MaskOf => self.lane_cond(i.a, Op::Ne, steps),
            O::MOr => self.all_but_one(a, i.a, steps) || self.all_but_one(a, i.b, steps),
            O::MAnd => (self.within(a, i.a, steps) && self.all_but_one(a, i.b, steps)) || (self.within(a, i.b, steps) && self.all_but_one(a, i.a, steps)),
            _ => false,
        }
    }

    /// Whether mask `a`'s lanes are all mask `c`'s: it is `c`, `c` is the entry's or all, or `a` is a mask's such and
    /// another's (`MAnd`), or less another's (`MAndNot`).
    fn within(&self, a: V, c: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let (a, c) = (self.resolve(a), self.resolve(c));
        if a == c || matches!(self.insts[c as usize].op, O::Entry | O::AllLanes) {
            return true;
        }
        let i = self.insts[a as usize];
        match i.op {
            O::MAnd => self.within(i.a, c, steps) || self.within(i.b, c, steps),
            O::MAndNot => self.within(i.a, c, steps),
            _ => false,
        }
    }

    /// Whether `bool` `c` is `x op u` (`op` `Eq` or `Ne`), `x` each lane's own (`distinct`) and `u` uniform: true in at
    /// most one lane (`Eq`), or in all but one (`Ne`, and an `||` of one such, and `x` taken as a truth).
    fn lane_cond(&self, c: V, op: Op, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let mut c = self.resolve(c);
        loop {
            let i = self.insts[c as usize];
            if i.op != O::Cast {
                break;
            }
            let a = self.resolve(i.a);
            if self.truth(a, steps) {
                // A truth converted (to an integer's 0 or 1, or back): the same truth.
                c = a;
            } else {
                // An integer taken as a truth: `x != 0`.
                return op == Op::Ne && i.m == M::B && self.distinct(i.a, steps);
            }
        }
        let i = self.insts[c as usize];
        if i.op != O::Bin {
            return false;
        }
        let o = Op::of(u32::from(i.sub));
        if o == op {
            return (self.distinct(i.a, steps) && self.fixed_uniform(i.b, steps)) || (self.distinct(i.b, steps) && self.fixed_uniform(i.a, steps));
        }
        // `(x | y) != 0` is `x != 0 || y != 0`, of truths or integers.
        op == Op::Ne && o == Op::Or && (self.lane_cond(i.a, op, steps) || self.lane_cond(i.b, op, steps))
    }

    /// Whether value `x` is uniform for good: `is_uniform`, or a call's uniform result (its shape the callee's, fixed as
    /// it is made), and operations of such.
    fn fixed_uniform(&self, x: V, steps: &mut u32) -> bool {
        if self.is_uniform(x) {
            return true;
        }
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(x) as usize];
        match i.op {
            O::Call => i.shape == Shape::Uniform,
            O::Bin => self.fixed_uniform(i.a, steps) && self.fixed_uniform(i.b, steps),
            O::Un | O::Cast => self.fixed_uniform(i.a, steps),
            _ => false,
        }
    }

    /// Whether value `x` is a truth, 0 or 1: a `bool`, a comparison's, or a truth converted.
    fn truth(&self, x: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(x) as usize];
        match i.op {
            _ if i.m == M::B => true,
            O::Bin => matches!(Op::of(u32::from(i.sub)), Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge),
            O::Cast => M(i.b) == M::B || self.truth(i.a, steps),
            _ => false,
        }
    }

    /// Whether value `x` is each lane's own, different in every lane of its chunk: the SIMD group's lane (`Lane`), its
    /// thread's index in its group's first dimension (`Lid`), such a value plus, less or xor a uniform one, or widened.
    fn distinct(&self, x: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(x) as usize];
        match i.op {
            O::Lane => true,
            // A frame variable's address in lanes: each lane's place, its stride apart.
            O::FrameAddr => i.shape == Shape::Lanes && i.b != 0,
            O::Arg if i.shape == Shape::Lanes => {
                let mut asks = self.asks.borrow_mut();
                if asks.len() <= i.a as usize {
                    asks.resize(i.a as usize + 1, false);
                }
                asks[i.a as usize] = true;
                self.distinct_args.get(i.a as usize).copied().unwrap_or(false)
            }
            // Of the first dimension (a constant 0, perhaps converted): a group's local id, or the grid's (its group's
            // first plus that).
            O::Lid | O::Gid => {
                let mut d = self.insts[self.resolve(i.a) as usize];
                while d.op == O::Cast {
                    d = self.insts[self.resolve(d.a) as usize];
                }
                i.shape == Shape::Lanes && d.op == O::Const && d.a == 0 && d.b == 0
            }
            O::Bin => {
                matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub | Op::Xor)
                    && ((self.distinct(i.a, steps) && self.fixed_uniform(i.b, steps)) || (self.distinct(i.b, steps) && self.fixed_uniform(i.a, steps)))
            }
            O::Cast => {
                let from = M(i.b);
                !from.float() && !i.m.float() && from != M::B && from.bytes() <= i.m.bytes() && self.distinct(i.a, steps)
            }
            _ => false,
        }
    }

    /// Whether value `x` (an address's width) is made of no address of this function's frame: an argument (its writes
    /// through a first lane's found as through it: `one_vars`), a constant, a load's, an atomic's, constant or
    /// threadgroup memory's, and values of them. A frame's variables' (`FrameAddr`) and a call's result (perhaps one)
    /// stay each lane's.
    fn frame_free(&self, x: V, steps: &mut u32) -> bool {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        let i = self.insts[self.resolve(x) as usize];
        match i.op {
            O::Arg | O::Const | O::Load | O::Atomic | O::Global | O::Shared | O::Lid | O::Gid | O::Lane | O::GroupInfo | O::First | O::Reduce => true,
            O::Bin | O::Un | O::Cast | O::LaneOp => i.uses().all(|u| self.frame_free(u, steps)),
            _ => false,
        }
    }

    /// Value `x` where at most one lane runs (`one_lane`): that lane's, uniform. An address of a frame's stays its
    /// lane's (`frame_free`).
    fn one_of_lane(&mut self, x: V) -> V {
        let i = self.insts[self.resolve(x) as usize];
        if i.shape != Shape::Lanes || i.m.is_agg() {
            return x;
        }
        let c = self.cur();
        let one = if self.one_memo.0 == c {
            self.one_memo.1
        } else {
            let one = self.one_lane(c);
            self.one_memo = (c, one);
            one
        };
        let mut steps = ONE_LANE_STEPS;
        if !one || (i.m.bytes() == 8 && !self.frame_free(x, &mut steps)) {
            return x;
        }
        self.scalar(x)
    }

    fn is_uniform(&self, x: V) -> bool {
        let x = self.resolve(x);
        self.stable[x as usize] && self.insts[x as usize].shape == Shape::Uniform
    }

    fn is_repl(&self, x: V) -> bool {
        self.repl[x as usize] != x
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

    fn shape(&self, x: V) -> Shape {
        self.insts[self.resolve(x) as usize].shape
    }

    /// `x`'s value where it is known as it is built: a constant, or a cast, `!` or operation of known values, by the
    /// rules `simplify` folds them by (none where it would not).
    fn static_of(&self, x: V) -> Option<u64> {
        self.static_at(x, 32)
    }

    fn static_at(&self, x: V, depth: u32) -> Option<u64> {
        use crate::simplify::{fold_bin, small};
        let i = self.insts[self.resolve(x) as usize];
        if i.op == O::Const {
            return Some(u64::from(i.a) | u64::from(i.b) << 32);
        }
        let d = depth.checked_sub(1)?;
        match i.op {
            O::Cast => {
                let v = self.static_at(i.a, d).filter(|&v| small(v, M(i.b)))?;
                let r = if i.m == M::B { u64::from(v != 0) } else { v };
                small(r, i.m).then_some(r)
            }
            O::Bin => {
                let (a, b) = (self.static_at(i.a, d)?, self.static_at(i.b, d)?);
                if !(small(a, M(i.d)) && small(b, M(i.d))) {
                    return None;
                }
                fold_bin(Op::of(u32::from(i.sub)), a, b).filter(|&r| small(r, i.m))
            }
            O::Un if Op::of(u32::from(i.sub)) == Op::LNot => self.static_at(i.a, d).map(|v| u64::from(v == 0)),
            _ => None,
        }
    }

    fn m_of(&self, x: V) -> M {
        self.insts[self.resolve(x) as usize].m
    }

    // The terminators.

    fn jump(&mut self, to: u32) {
        if self.ended[self.cur as usize] {
            return;
        }
        let from = self.cur;
        self.ins(O::Jump, M::VOID, to, 0, 0, 0);
        self.ended[from as usize] = true;
        self.preds[to as usize].push(from);
    }

    /// A branch on uniform `c` to two new blocks (each with this one its one predecessor), sealed.
    fn br(&mut self, c: V) -> (u32, u32) {
        let (t, e) = (self.block(), self.block());
        let from = self.cur;
        let mask = self.cur();
        self.ins(O::Br, M::VOID, c, t, e, mask);
        self.ended[from as usize] = true;
        self.preds[t as usize].push(from);
        self.preds[e as usize].push(from);
        self.seal(t);
        self.seal(e);
        (t, e)
    }

    /// A branch on uniform `c` to blocks `t` and `e`, which other branches may reach too (sealed by the caller): a
    /// branch's own blocks (a branch's targets have no other predecessor), each a jump on.
    fn br_to(&mut self, c: V, t: u32, e: u32) {
        // A known condition: a jump to its side, the other side's block reached by no branch of it.
        if let Some(k) = self.static_of(c) {
            self.jump(if k != 0 { t } else { e });
            return;
        }
        let (a, b) = self.br(c);
        self.switch_to(a);
        self.jump(t);
        self.switch_to(b);
        self.jump(e);
    }

    /// A uniform condition `n` (its level the SIMD group's or below) as branches to `t` where it is true and `e`
    /// where it is false: an `&&` or `||` a branch on each side, no truth value made of them to branch on again.
    fn cond_to(&mut self, site: usize, n: usize, t: u32, e: u32) -> R<()> {
        let v = self.v;
        let l = self.logic_of(n);
        if v.kind(l) == Kind::Logic && !self.exits[n] {
            let n = l;
            let and = v.w(n, 0) != 0;
            let kids: Vec<usize> = v.children(n).collect();
            let mid = self.block();
            if and { self.cond_to(site, kids[0], mid, e)? } else { self.cond_to(site, kids[0], t, mid)? }
            self.seal(mid);
            // Its left side decided it (a known value): the right side is never evaluated.
            if self.preds[mid as usize].is_empty() {
                return Ok(());
            }
            self.switch_to(mid);
            return self.cond_to(site, kids[1], t, e);
        }
        let c = self.cond(n)?;
        let c = self.assumed(site, c);
        self.br_to(c, t, e);
        Ok(())
    }

    /// The `&&` or `||` that `n` is, through casts (of its 0 or 1, which keep its truth), else `n`.
    fn logic_of(&self, n: usize) -> usize {
        let v = self.v;
        let mut x = n;
        while v.kind(x) == Kind::Cast {
            let Some(k) = v.children(x).next() else { return n };
            x = k;
        }
        if v.kind(x) == Kind::Logic { x } else { n }
    }

    fn switch_to(&mut self, b: u32) {
        self.cur = b;
    }

    // Variables (Braun et al.).

    fn write(&mut self, var: u64, x: V) {
        self.defs.insert((self.cur, var), x);
    }

    fn read(&mut self, var: u64) -> V {
        let b = self.cur;
        self.read_in(var, b)
    }

    fn read_in(&mut self, var: u64, b: u32) -> V {
        // Up a chain of blocks with one predecessor each, without recursion (a kernel's chains are long).
        let mut chain = Vec::new();
        let mut x = b;
        let val = loop {
            if let Some(&d) = self.defs.get(&(x, var)) {
                if d == UNINIT {
                    let u = if self.is_mask_var(var) { self.none() } else { self.undef(self.var_type(var)) };
                    self.defs.insert((x, var), u);
                    break u;
                }
                break self.resolve(d);
            }
            if let Some(&slot) = self.visiting.get(&(x, var)) {
                let p = match slot {
                    Some(p) => p,
                    None => {
                        let p = self.param(x, var);
                        self.visiting.insert((x, var), Some(p));
                        self.defs.insert((x, var), p);
                        p
                    }
                };
                break p;
            }
            if !self.sealed[x as usize] {
                if self.preds[x as usize].len() == 1
                    && (((LOCAL..TEMP).contains(&var) && self.loop_writes.get(&x).is_some_and(|w| !w.contains(&var)))
                        || (var == CUR && self.opt_headers.contains(&x)))
                {
                    chain.push(x);
                    x = self.preds[x as usize][0];
                    continue;
                }
                let p = self.param(x, var);
                if (LOCAL..TEMP).contains(&var) && self.opt_headers.contains(&x) {
                    self.stable[p as usize] = true;
                    self.opt_params.push((p, x));
                }
                self.incomplete.entry(x).or_default().push((var, p));
                self.defs.insert((x, var), p);
                break p;
            }
            match self.preds[x as usize].len() {
                1 => {
                    chain.push(x);
                    x = self.preds[x as usize][0];
                }
                0 => {
                    // The entry block: a variable never written is undefined (a mask: none; the lanes running: the
                    // entry's).
                    let d = if var == CUR {
                        self.entry
                    } else if self.is_mask_var(var) {
                        self.none()
                    } else {
                        let m = self.var_type(var);
                        self.undef(m)
                    };
                    self.defs.insert((x, var), d);
                    break d;
                }
                _ => {
                    self.visiting.insert((x, var), None);
                    let preds = self.preds[x as usize].clone();
                    let mut ops = Vec::with_capacity(preds.len());
                    for q in preds {
                        ops.push(self.read_in(var, q));
                    }
                    let created = self.visiting.remove(&(x, var)).flatten();
                    let d = if let Some(p) = created {
                        for &o in &ops {
                            self.phi_users.entry(o).or_default().push(p);
                        }
                        self.phis.get_mut(&p).expect("a phi").ops = ops;
                        self.try_trivial(p)
                    } else {
                        let mut same = NONE;
                        let mut trivial = true;
                        for &o in &ops {
                            let o = self.resolve(o);
                            if o == same {
                                continue;
                            }
                            if same == NONE {
                                same = o;
                            } else {
                                trivial = false;
                                break;
                            }
                        }
                        if trivial {
                            if same == NONE {
                                if self.is_mask_var(var) { self.none() } else { self.undef(self.var_type(var)) }
                            } else {
                                same
                            }
                        } else {
                            let p = self.param(x, var);
                            for &o in &ops {
                                self.phi_users.entry(o).or_default().push(p);
                            }
                            self.phis.get_mut(&p).expect("a phi").ops = ops;
                            self.try_trivial(p)
                        }
                    };
                    self.defs.insert((x, var), d);
                    break d;
                }
            }
        };
        for c in chain {
            self.defs.insert((c, var), val);
        }
        val
    }

    fn is_mask_var(&self, var: u64) -> bool {
        var <= END || (var != RESULT && self.var_m.get(&var) == Some(&M::VOID))
    }

    fn var_type(&self, var: u64) -> M {
        if var <= END { M::VOID } else { *self.var_m.get(&var).unwrap_or(&M::U64) }
    }

    fn param(&mut self, b: u32, var: u64) -> V {
        let x = self.insts.len() as V;
        let m = self.var_type(var);
        let k = self.blocks[b as usize].params.len() as u32;
        let mut i = Inst::new(O::Param, m, k, 0, 0, 0);
        i.shape = if self.is_mask_var(var) { Shape::Mask } else { Shape::Uniform };
        self.insts.push(i);
        self.repl.push(x);
        self.stable.push(false);
        self.at.push(b);
        self.blocks[b as usize].params.push(x);
        self.phis.insert(x, Phi { block: b, var, ops: Vec::new() });
        x
    }

    fn phi_operands(&mut self, p: V) -> V {
        let (b, var) = {
            let ph = &self.phis[&p];
            (ph.block, ph.var)
        };
        let preds = self.preds[b as usize].clone();
        let mut ops = Vec::with_capacity(preds.len());
        for q in preds {
            ops.push(self.read_in(var, q));
        }
        for &o in &ops {
            self.phi_users.entry(o).or_default().push(p);
        }
        self.phis.get_mut(&p).expect("a phi").ops = ops;
        let r = self.try_trivial(p);
        // Its operands known, each uniform for good (or it): so is it.
        if r == p
            && self.insts[p as usize].shape != Shape::Mask
            && self.phis[&p].ops.iter().all(|&o| {
                let o = self.resolve(o);
                o == p || self.is_uniform(o)
            })
        {
            self.stable[p as usize] = true;
        }
        r
    }

    /// Phi `p` replaced by its one operand, if it has one other than itself.
    fn try_trivial(&mut self, p: V) -> V {
        let ops = self.phis[&p].ops.clone();
        let mut same = NONE;
        // Operands that are the phi with lanes taken out (`p & !b`, a loop's mask at its back edge, `b` the lanes
        // that returned): the phi itself where its one other operand is without those lanes already.
        let mut strip: Vec<V> = Vec::new();
        for o in ops {
            let o = self.resolve(o);
            if o == same || o == p {
                continue;
            }
            let oi = self.insts[o as usize];
            if oi.op == O::MAndNot && self.resolve(oi.a) == p {
                strip.push(self.resolve(oi.b));
                continue;
            }
            if same != NONE {
                return p;
            }
            same = o;
        }
        if !strip.is_empty() {
            let without = |me: &Self, b: V| {
                let si = me.insts[same as usize];
                same != NONE && si.op == O::MAndNot && me.resolve(si.b) == b
            };
            if !strip.iter().all(|&b| without(self, b)) {
                return p;
            }
        }
        if same == NONE {
            let m = self.insts[p as usize].m;
            let var = self.phis[&p].var;
            same = if self.is_mask_var(var) { self.none() } else { self.undef(m) };
        }
        self.repl[p as usize] = same;
        // The phis that used it may be trivial now.
        let users = self.phi_users.remove(&p).unwrap_or_default();
        for q in users {
            if q == p || self.is_repl(q) {
                continue;
            }
            if let Some(ph) = self.phis.get_mut(&q) {
                for o in &mut ph.ops {
                    if *o == p {
                        *o = same;
                    }
                }
            }
            self.phi_users.entry(same).or_default().push(q);
            self.try_trivial(q);
        }
        same
    }

    fn seal(&mut self, b: u32) {
        if self.sealed[b as usize] {
            return;
        }
        self.sealed[b as usize] = true;
        for (_, p) in self.incomplete.remove(&b).unwrap_or_default() {
            self.phi_operands(p);
        }
    }

    // Masks.

    fn cur(&mut self) -> V {
        self.read(CUR)
    }

    fn set_cur(&mut self, m: V) {
        self.write(CUR, m);
    }

    fn mask_op(&mut self, op: O, a: V, b: V) -> V {
        let (a, b) = (self.resolve(a), self.resolve(b));
        let none = self.none();
        match op {
            O::MAnd if a == none || b == none => return none,
            O::MAnd if a == b => return a,
            O::MOr if a == none => return b,
            O::MOr if b == none || a == b => return a,
            O::MAndNot if b == none || a == none => return a,
            O::MAndNot if a == b => return none,
            _ => {}
        }
        let x = self.ins(op, M::VOID, a, b, 0, 0);
        self.shaped(x, Shape::Mask);
        x
    }

    /// `var |= CUR; CUR = none` (a `break`, `continue`, `return`).
    /// A `break` (`BRK`) or `continue` (`CONT`): where the lanes running are their uniform loop's iteration's every
    /// one (`loops`), a jump to its exit or its step, the code after it run for none; else their exit (`exit`).
    fn leave(&mut self, var: u64) {
        if let Some(&Some((si, exit, step))) = self.loops.last()
            && self.cur() == si
        {
            self.jump(if var == BRK { exit } else { step });
            let dead = self.block();
            self.seal(dead);
            self.switch_to(dead);
            let none = self.none();
            self.set_cur(none);
            return;
        }
        self.exit(var);
    }

    fn exit(&mut self, var: u64) {
        let (c, x) = (self.cur(), self.read(var));
        let y = self.mask_op(O::MOr, x, c);
        self.write(var, y);
        // The lanes that leave the function (not an inlined body's: its lanes go on in its caller), or the kernel.
        if var == END || (var == RET && self.rv == RET) {
            self.gone.push(y);
        }
        let none = self.none();
        self.set_cur(none);
    }

    /// `CUR = m & !(the exits in `vars`)`. Where `m` is every lane still in the function (`live`) and each exit taken
    /// out is of lanes gone for good (the function's own `return`'s, a kernel's end), so is `CUR`.
    fn rejoin(&mut self, m: V, vars: &[u64]) {
        let mut x = m;
        let mut live = m == self.entry || self.live.contains(&m);
        for &var in vars {
            let e = self.read(var);
            x = self.mask_op(O::MAndNot, x, e);
            // An exit no lane took (a `break` outside a loop) takes none out.
            live &= var == END || (var == RET && self.rv == RET) || self.insts[self.resolve(e) as usize].op == O::NoLanes;
        }
        if live {
            self.live.insert(x);
        }
        self.set_cur(x);
    }

    /// Whether `CUR` is the function's entry's lanes.
    fn full(&mut self) -> bool {
        let c = self.cur();
        c == self.entry
    }

    /// `any(CUR)` as a uniform `bool`, or none when it is the entry's (never empty).
    fn any_cur(&mut self) -> Option<V> {
        let c = self.cur();
        if c == self.entry {
            return None;
        }
        if c == self.none() {
            return Some(self.konst(M::B, 0));
        }
        let x = self.ins(O::Any, M::B, c, 0, 0, 0);
        self.shaped(x, Shape::Uniform);
        Some(x)
    }

    /// Whether the code of tape nodes `nodes` (statements, or a side's expression), run under the lanes `CUR` has, is
    /// worth a guard: an `Any` of the lanes and a branch past it where there are none. Without one it runs for no lane
    /// where none takes it, its effects under its mask (an empty mask's stores none, its uniform addresses the
    /// scratch's: `cl`'s `guarded`), its writes selects of the old values. The guard pays where the code holds what
    /// must not run for no lane (a loop, a call that is a call, a `switch`, a sync point, an atomic, a division), or is
    /// cheaper behind it (a store to memory), where the `if`
    /// says few lanes take it (`rare`: `UKL_UNLIKELY`'s side, `UKL_LIKELY`'s other), or where its cost is more than
    /// twice the guard's (`pressure::WEIGHTS`: half the time no lane takes it, nothing known): a lanes operation half a
    /// cycle, an access of memory (not a variable's) a uniform operation's, a guard a mask's reduction and a branch.
    fn guard_pays(&self, nodes: &[usize], rare: bool) -> bool {
        if rare {
            return true;
        }
        let v = self.v;
        let w = &crate::pressure::WEIGHTS;
        let bound = 2.0 * (w.lanes_on + w.control);
        let mut cost = 0.0;
        for &n in nodes {
            for j in n..n + v.size(n) {
                cost += match v.kind(j) {
                    Kind::While | Kind::Do | Kind::For | Kind::Switch | Kind::Call => return true,
                    Kind::Builtin => {
                        let b = Builtin::of(v.w(j, 0));
                        if b.syncs() || matches!(b, Builtin::Yield) || (Builtin::AtomicAdd as u32..=Builtin::AtomicStore as u32).contains(&(b as u32)) {
                            return true;
                        }
                        w.lanes
                    }
                    Kind::Load if v.kind(j + 1) == Kind::Local => 0.0,
                    Kind::Store | Kind::Update if v.kind(j + 1) == Kind::Local => w.lanes,
                    // A store to memory under some lanes is a lane at a time but on AVX-512; behind its guard, the
                    // all-lanes version's stores every lane's at once (`simplify::all_lanes`).
                    Kind::Store | Kind::Update | Kind::Copy | Kind::Zero => return true,
                    Kind::Load => w.loads,
                    // A division may fail for a lane that does not run it (a uniform divisor of 0).
                    Kind::Bin if matches!(Op::of(v.w(j, 0)), Op::Div | Op::Rem) => return true,
                    Kind::Bin | Kind::Un | Kind::Cast | Kind::Cond | Kind::Logic | Kind::Return => w.lanes,
                    _ => 0.0,
                };
                if cost > bound {
                    return true;
                }
            }
        }
        false
    }

    /// `body` run where `CUR` has lanes, behind a guard where it pays (`guard_pays`), else run as it is; then on.
    fn guarded_if(&mut self, pays: bool, body: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        if pays { self.guarded(body) } else { body(self) }
    }

    /// `body` run where `CUR` has lanes; then on.
    fn guarded(&mut self, body: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        match self.any_cur() {
            None => body(self),
            Some(c) => {
                let (t, e) = self.br(c);
                let join = self.block();
                self.switch_to(t);
                body(self)?;
                self.jump(join);
                self.switch_to(e);
                self.jump(join);
                self.seal(join);
                self.switch_to(join);
                Ok(())
            }
        }
    }

    /// Variable `var` set to `x` in the lanes running (all of its lanes where they are the entry's, or it had no
    /// value).
    fn assign(&mut self, var: u64, x: V) {
        // Under every lane still in the function (`live`), the lanes without the new value are gone for good and never
        // read it; but for a result, which they set before they left.
        let live = var != RESULT && var != self.res && { let c = self.cur(); self.live.contains(&c) };
        // Under a loop's every lane still in it, a variable that dies with the loop: the lanes without the new value
        // have left the loop, and never read it.
        let in_scope = self.writing.is_some_and(|w| {
            let c = self.cur();
            let c = self.resolve(c);
            self.loop_scope.last().is_some_and(|(dying, masks)| dying.contains(&w) && masks.iter().any(|&m| self.resolve(m) == c))
        });
        if self.full() || self.declaring || live || in_scope {
            self.write(var, x);
            return;
        }
        let old = self.read(var);
        let y = if self.insts[old as usize].op == O::Undef {
            x
        } else {
            let c = self.cur();
            let m = self.var_type(var);
            let s = self.ins(O::Select, m, c, x, old, 0);
            self.shaped(s, Shape::Lanes);
            if let Some(d) = self.writing.and_then(|n| self.decl_cur.get(&n)) {
                self.scoped.insert(s, *d);
            }
            s
        };
        self.write(var, y);
    }

    fn temp(&mut self, m: M) -> u64 {
        self.temps += 1;
        let var = TEMP + self.temps;
        self.var_m.insert(var, m);
        // A temporary begins here: seeding its definition in the current block prevents reads inside branches or
        // inlined calls from walking past it into enclosing loops.
        self.write(var, UNINIT);
        var
    }

    // The function.

    fn function(mut self, k: u32, name: String, region: u32, FnSig { args, uni, ret }: FnSig<'_>, root: usize) -> R<Func> {
        self.region = region;
        let b0 = self.block();
        self.seal(b0);
        self.switch_to(b0);
        self.entry = self.once(O::Entry, M::VOID, 0, 0);
        let entry = self.entry;
        self.write(CUR, entry);
        let mut arg_shapes = Vec::new();
        let mut xs = Vec::new();
        for (a, &(_, m)) in args.iter().enumerate() {
            let m = if m.is_agg() { M::PTR } else { m };
            let shape = if self.kernel || uni.get(a).copied().unwrap_or(false) { Shape::Uniform } else { Shape::Lanes };
            arg_shapes.push((m, shape));
            let x = self.ins(O::Arg, m, a as u32, 0, 0, 0);
            self.shaped(x, shape);
            xs.push(x);
        }
        // A structure returned: written where the caller wants it (`ret_dest`), its last argument.
        if !self.kernel && ret.is_agg() {
            let x = self.ins(O::Arg, M::PTR, args.len() as u32, 0, 0, 0);
            self.shaped(x, Shape::Uniform);
            arg_shapes.push((M::PTR, Shape::Uniform));
            self.ret_dest = Some(x);
        }
        // A version with pointers in lanes, of a function with a version for them uniform (`build`'s `uniform`) and
        // no structure to return: where every running lane's pointers are the first's, that version's call, the
        // test once here rather than at each call.
        let exit = match self.uniform.get(&(k as usize)) {
            Some(&one) if !self.kernel && !ret.is_agg() && self.inside.contains(&(k as usize)) && !self.apart.contains(&(k as usize)) => {
                let s0 = self.cur();
                let mut differ = None;
                let mut ones = xs.clone();
                for (a, &(m, shape)) in arg_shapes.iter().enumerate() {
                    if m != M::PTR || shape != Shape::Lanes || self.built[one].as_ref().is_some_and(|f| f.args[a].1 != Shape::Uniform) {
                        continue;
                    }
                    let first = self.scalar(xs[a]);
                    ones[a] = first;
                    let same = self.bin(Op::Eq, M::PTR, xs[a], first);
                    let same = self.mask_of(same);
                    let d = self.mask_op(O::MAndNot, s0, same);
                    differ = Some(match differ {
                        None => d,
                        Some(x) => self.mask_op(O::MOr, x, d),
                    });
                }
                differ.map(|differ| {
                    let any = self.ins(O::Any, M::B, differ, 0, 0, 0);
                    self.shaped(any, Shape::Uniform);
                    let (each, all) = self.br(any);
                    let exit = self.block();
                    self.switch_to(all);
                    let rs = self.built[one].as_ref().map_or(Shape::None, |f| f.ret.1);
                    // In this function's own frame, which it has not yet written: the lane's frame is as deep as
                    // its kernel's deepest chain of calls (`code`), and this call is not one of them.
                    let r = self.call_to(one, &ones, if ret == M::VOID { M::VOID } else { ret }, rs, 0);
                    if ret != M::VOID {
                        self.var_m.insert(RESULT, ret);
                        self.write(RESULT, r);
                    }
                    self.jump(exit);
                    self.switch_to(each);
                    exit
                })
            }
            _ => None,
        };
        for (a, &(off, _)) in args.iter().enumerate() {
            let x = xs[a];
            let shape = arg_shapes[a].1;
            let am = args[a].1;
            if let Some(&var) = self.promoted.get(&(off, am.bytes(), OWN_BODY)) {
                self.var_m.insert(var, am);
                self.write(var, x);
            } else if self.kernel {
                // The kernel's arguments are in its frame already (`run`'s); a read-only aggregate's bytes also where
                // its argument (a pointer to them) says.
                if am.is_agg() && !self.written.contains(&(off, am.bytes(), OWN_BODY)) {
                    self.bytes_at.insert((off, am.bytes()), x);
                    self.read_only.insert(x);
                }
            } else if am.is_agg() && shape == Shape::Uniform && !self.written.contains(&(off, am.bytes(), OWN_BODY)) {
                // One structure for every lane (a function's uniform-pointer version, `build`'s `uniform`), which it
                // does not write: read where it lies, as the kernel's.
                self.bytes_at.insert((off, am.bytes()), x);
                self.read_only.insert(x);
            } else if am.is_agg() && !self.written.contains(&(off, am.bytes(), OWN_BODY)) {
                // Each lane's structure, which it does not write: read where it lies, each lane's at its address.
                self.bytes_at.insert((off, am.bytes()), x);
                self.read_lanes.insert(x);
            } else if am.is_agg() {
                let to = self.frame_var(off, 0, am.bytes());
                let c = self.cur();
                let mut i = Inst::new(O::Copy, M(am.bytes()), to, x, c, 0);
                i.shape = Shape::None;
                self.push(i);
            } else {
                let to = self.frame_var(off, 0, am.bytes());
                let c = self.cur();
                self.ins(O::Store, am, to, x, c, 0);
            }
        }
        if ret != M::VOID && !ret.is_agg() {
            self.var_m.insert(RESULT, ret);
        }
        self.base = 0;
        self.stmt(root)?;
        if self.kernel {
            self.ins(O::Halt, M::VOID, 0, 0, 0, 0);
        } else {
            if let Some(exit) = exit {
                self.jump(exit);
                self.seal(exit);
                self.switch_to(exit);
            }
            let r = if ret == M::VOID || ret.is_agg() { NONE } else { self.read(RESULT) };
            self.ins(O::Ret, M::VOID, r, 0, 0, 0);
        }
        let cur = self.cur;
        self.ended[cur as usize] = true;
        self.finish(k, name, region, arg_shapes, ret)
    }

    // Statements: entered with lanes running (`CUR` not empty), as the code tape's.

    fn stmt(&mut self, n: usize) -> R<()> {
        let v = self.v;
        // A block no branch reaches (sealed with no predecessor, past the entry: a known condition's side not taken,
        // or what follows a side that left): its statements are not built.
        let b = self.cur as usize;
        if b != 0 && self.sealed[b] && self.preds[b].is_empty() {
            return Ok(());
        }
        // Only a block's and a uniform branch's sides' ends may go past the statements that follow (`dead`): a
        // loop's, a switch's, a call's, a masked branch's join them.
        let skips = self.skips;
        if !matches!(v.kind(n), Kind::Block | Kind::If) {
            self.skips = false;
        }
        let r = self.stmt_of(n);
        self.skips = skips;
        r
    }

    fn stmt_of(&mut self, n: usize) -> R<()> {
        let v = self.v;
        if self.insts.len() > MAX_MADE {
            return Err(Error(format!("over {MAX_MADE} values made in one function: too large to compile")));
        }
        match v.kind(n) {
            Kind::Block => {
                let kids: Vec<usize> = v.children(n).collect();
                self.stmts(&kids)?;
            }
            Kind::Expr => {
                self.expr(v.child(n, 0))?;
            }
            Kind::Empty => {}
            Kind::If => self.branch(n)?,
            Kind::While | Kind::For | Kind::Do => self.loop_(n)?,
            Kind::Switch => self.switch(n)?,
            Kind::Return => {
                let p = v.p(n);
                let (has, slot, m) = (p[0] != 0, p[2], M(p[3]));
                // A structure kept per field (`split`): each field stored at its place in the slot, from its variable.
                if has && slot != NO_SLOT && m.is_agg() {
                    let c0 = v.child(n, 0);
                    let a = if v.kind(c0) == Kind::Load { v.child(c0, 0) } else { c0 };
                    let split = self.direct(a).filter(|&(_, sz, inner)| inner == 0 && sz == m.bytes()).and_then(|(o, sz, _)| self.split.get(&(o, sz)).cloned().map(|f| (o, f)));
                    if let Some((o, f)) = split.filter(|(_, f)| !f.copied_in) {
                        let to = self.ret_place(slot, m.bytes());
                        if !f.regions.is_empty() {
                            let from = self.local_addr(o, m.bytes(), 0);
                            for (&i, &n) in &f.regions {
                                let k = self.konst(M::PTR, u64::from(i));
                                let (di, si) = (self.bin(Op::Add, M::PTR, to, k), self.bin(Op::Add, M::PTR, from, k));
                                let c = self.cur();
                                self.ins(O::Copy, M(n), di, si, c, 0);
                            }
                        }
                        for (&i, &fm) in &f.at {
                            let x = self.read_var(field_var(o + i, fm.bytes()), fm);
                            let k = self.konst(M::PTR, u64::from(i));
                            let at = self.bin(Op::Add, M::PTR, to, k);
                            self.store(fm, at, x);
                        }
                        let rv = self.rv;
                        self.exit(rv);
                        return Ok(());
                    }
                }
                let x = if has { self.expr(v.child(n, 0))? } else { None };
                if slot == NO_SLOT {
                    self.exit(END);
                } else {
                    if let Some(x) = x {
                        if m.is_agg() {
                            let at = self.ret_at.unwrap_or(self.base + slot);
                            // The variable written in place (`renamed`): nothing to copy.
                            let c0 = v.child(n, 0);
                            let a = if v.kind(c0) == Kind::Load { v.child(c0, 0) } else { c0 };
                            if self.ret_at.is_none() || self.direct(a) != Some((at, m.bytes(), 0)) {
                                let to = self.ret_place(slot, m.bytes());
                                let c = self.cur();
                                self.ins(O::Copy, M(m.bytes()), to, x, c, 0);
                            }
                        } else {
                            let x = self.fit(x, m);
                            let res = self.res;
                            self.assign(res, x);
                        }
                    }
                    let rv = self.rv;
                    self.exit(rv);
                }
            }
            Kind::Break => self.leave(BRK),
            Kind::Continue => self.leave(CONT),
            _ => {
                self.expr(n)?;
            }
        }
        Ok(())
    }

    /// Statements in order, those past one that may exit run only where lanes remain.
    fn stmts(&mut self, kids: &[usize]) -> R<()> {
        let outer = self.skips;
        let decls = self.decls.len();
        for (k, &c) in kids.iter().enumerate() {
            let more = k + 1 < kids.len();
            if !more && matches!(self.v.kind(c), Kind::For | Kind::While | Kind::Do) && self.decls.len() > decls {
                let dying = self.decls[decls..].iter().copied().collect();
                self.dies_with.insert(c, dying);
            }
            // The last statement's exits skip what the list's do.
            self.skips = if more { self.exits[c] } else { outer };
            let mark = self.dead.len();
            self.stmt(c)?;
            if self.exits[c] && more {
                self.skips = outer;
                let dead: Vec<u32> = self.dead.drain(mark..).collect();
                let rest = &kids[k + 1..];
                let pays = self.guard_pays(rest, false);
                return self.skipped(dead, pays, |g| g.stmts(rest));
            }
        }
        self.skips = outer;
        Ok(())
    }

    /// `body` (the statements past one that may exit), where lanes remain (`guarded`), and the ends `dead` whose
    /// lanes have all left on past it.
    fn skipped(&mut self, dead: Vec<u32>, pays: bool, body: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        if dead.is_empty() {
            return self.guarded_if(pays, body);
        }
        let join = self.block();
        self.guarded_if(pays, body)?;
        self.jump(join);
        for d in dead {
            self.switch_to(d);
            self.jump(join);
        }
        self.seal(join);
        self.switch_to(join);
        Ok(())
    }

    /// A condition's value, a `bool` (uniform or lanes).
    fn cond(&mut self, n: usize) -> R<V> {
        let c = self.value(n)?;
        let m = self.m_of(c);
        Ok(if m == M::B { c } else { self.cast(c, m, M::B) })
    }

    /// A checked branch's decision `c` (uniform), agreed by the group: the value its branch takes (the group's, the
    /// same as `c` wherever the code runs the SIMD group's lanes at once).
    fn agree(&mut self, n: usize, site: u32, c: V) -> V {
        let m = self.insts[c as usize].m;
        let mask = self.cur();
        let x = self.ins(O::Agree, m, n as u32, site, c, mask);
        self.shaped(x, Shape::Uniform)
    }

    fn mask_of(&mut self, c: V) -> V {
        if !self.is_uniform(c) {
            self.splits += 1;
        }
        let x = self.ins(O::MaskOf, M::B, c, 0, 0, 0);
        self.shaped(x, Shape::Mask);
        x
    }

    fn branch(&mut self, n: usize) -> R<()> {
        let v = self.v;
        let site = v.w(n, 0);
        let check = v.field(n) & CHECK != 0;
        let kids: Vec<usize> = v.children(n).collect();
        let direct = !check && v.kind(self.logic_of(kids[0])) == Kind::Logic && self.agreed_cond(kids[0]);
        let c = if direct { NONE } else { self.cond(kids[0])? };
        let c = if !direct && self.agreed_cond(kids[0]) { self.assumed(kids[0], c) } else { c };
        // A known condition (a constant, as a kernel's own phase passed down): its side alone is built, here.
        if let Some(k) = (!direct).then(|| self.static_of(c)).flatten() {
            let skips = self.skips;
            if let Some(&side) = if k != 0 { kids.get(1) } else { kids.get(2) } {
                self.stmt(side)?;
            }
            // A side whose lanes have all left: what follows is reached by no branch (`dead`, as below).
            if skips && self.cur() == self.none() {
                self.dead.push(self.cur);
                let after = self.block();
                self.seal(after);
                self.switch_to(after);
            }
            return Ok(());
        }
        if direct || self.is_uniform(c) {
            let skips = self.skips;
            let (t, e) = if direct {
                let (t, e) = (self.block(), self.block());
                self.cond_to(kids[0], kids[0], t, e)?;
                self.seal(t);
                self.seal(e);
                (t, e)
            } else {
                let c = if check { self.agree(n, site, c) } else { c };
                self.br(c)
            };
            let join = self.block();
            // A side whose lanes have all left goes past the statements that follow, where they do (`dead`); one
            // side at least joins. A side no branch reaches (its condition known) is not built.
            let (t_on, e_on) = (!self.preds[t as usize].is_empty(), !self.preds[e as usize].is_empty());
            let (mut t_dead, mut t_end) = (false, t);
            if t_on {
                self.switch_to(t);
                self.stmt(kids[1])?;
                t_dead = skips && self.cur() == self.none();
                t_end = self.cur;
                if !t_dead {
                    self.jump(join);
                }
            }
            if e_on {
                self.switch_to(e);
                if kids.len() > 2 {
                    self.stmt(kids[2])?;
                }
                if skips && !t_dead && self.cur() == self.none() {
                    self.dead.push(self.cur);
                } else {
                    self.jump(join);
                }
            }
            if t_dead {
                self.dead.push(t_end);
            }
            self.seal(join);
            self.switch_to(join);
            return Ok(());
        }
        let s0 = self.cur();
        let mc = self.mask_of(c);
        let t = self.mask_op(O::MAnd, s0, mc);
        let e = self.mask_op(O::MAndNot, s0, mc);
        if check {
            let d = self.ins(O::AnyGroup, M::B, t, 0, 0, 0);
            self.shaped(d, Shape::Uniform);
            self.ins(O::Agree, M::VOID, n as u32, site, d, 0);
        }
        self.set_cur(t);
        self.skips = false;
        // A side that only leaves (`if (c) continue;`) changes masks alone: no branch around it, whose test
        // would be its own `any` of the lanes it takes.
        let hint = v.w(n, 1);
        if self.only_exit(kids[1]) {
            self.stmt(kids[1])?;
        } else {
            let pays = self.guard_pays(&kids[1..2], hint & crate::k::IF_UNLIKELY != 0);
            self.guarded_if(pays, |g| g.stmt(kids[1]))?;
        }
        if kids.len() > 2 {
            self.set_cur(e);
            let pays = self.guard_pays(&kids[2..3], hint & crate::k::IF_LIKELY != 0);
            self.guarded_if(pays, |g| g.stmt(kids[2]))?;
        }
        self.set_cur(s0);
        if self.exits[n] {
            let c = self.cur();
            { let rv = self.rv; self.rejoin(c, &[BRK, CONT, rv, END]); }
        }
        Ok(())
    }

    /// Whether statement `n` is a `break` or `continue` alone (in blocks of one statement).
    fn only_exit(&self, n: usize) -> bool {
        let v = self.v;
        match v.kind(n) {
            Kind::Break | Kind::Continue => true,
            Kind::Block => {
                let mut kids = v.children(n);
                matches!((kids.next(), kids.next()), (Some(k), None) if self.only_exit(k))
            }
            _ => false,
        }
    }

    /// A `switch`, whose `break`s leave it, not a loop around it (`loops`).
    fn switch(&mut self, n: usize) -> R<()> {
        self.loops.push(None);
        let r = self.switch_in(n);
        self.loops.pop();
        r
    }

    fn switch_in(&mut self, n: usize) -> R<()> {
        let v = self.v;
        let (site, m) = (v.w(n, 0), M(v.w(n, 1)));
        let check = v.field(n) & CHECK != 0;
        let kids: Vec<usize> = v.children(n).collect();
        let c = self.value(kids[0])?;
        let c = self.fit(c, m);
        let s0 = self.cur();
        let sb = self.read(BRK);
        let none = self.none();
        self.write(BRK, none);
        let cases = &kids[1..];
        if self.is_uniform(c) || check || self.agreed_cond(kids[0]) {
            let c = if self.is_uniform(c) || check || self.agreed(kids[0]) { self.scalar(c) } else { self.assumed(kids[0], c) };
            let c = if check { self.agree(n, site, c) } else { c };
            self.cases(c, m, cases)?;
        } else {
            // A round for each value the running lanes have.
            let rest = self.temp(M::VOID);
            self.write(rest, s0);
            let top = self.block();
            self.jump(top);
            self.switch_to(top);
            let r = self.read_mask(rest);
            let any = self.ins(O::Any, M::B, r, 0, 0, 0);
            self.shaped(any, Shape::Uniform);
            let (go, done) = self.br(any);
            self.switch_to(go);
            let r = self.read_mask(rest);
            let x = self.ins(O::First, m, c, r, 0, 0);
            self.shaped(x, Shape::Uniform);
            let eq = self.ins_sub(O::Bin, Op::Eq as u32, M::B, [c, x, NONE, m.0]);
            self.shaped(eq, Shape::Lanes);
            let me = self.mask_of(eq);
            let now = self.mask_op(O::MAnd, r, me);
            let left = self.mask_op(O::MAndNot, r, now);
            self.write(rest, left);
            self.set_cur(now);
            self.cases(x, m, cases)?;
            self.jump(top);
            self.seal(top);
            self.switch_to(done);
        }
        { let rv = self.rv; self.rejoin(s0, &[CONT, rv, END]); }
        self.write(BRK, sb);
        Ok(())
    }

    /// A mask temporary's value.
    fn read_mask(&mut self, var: u64) -> V {
        self.read(var)
    }

    /// A `Switch` by uniform `x` (of `m`) to `cases`, then the cases in order, each from its own lanes or the case
    /// before's, unless none are left.
    fn cases(&mut self, x: V, m: M, cases: &[usize]) -> R<()> {
        let v = self.v;
        let end = self.block();
        let starts: Vec<u32> = cases.iter().map(|_| self.block()).collect();
        // The `Switch`'s targets: a block of its own each (one predecessor), jumping to its case's start.
        let from = self.cur;
        let mut labels = Vec::new();
        let mut default = None;
        let mut trampolines = Vec::new();
        for (k, &c) in cases.iter().enumerate() {
            let t = self.block();
            trampolines.push((t, starts[k]));
            if v.w(c, 0) != 0 {
                default = Some(t);
            } else {
                labels.push((crate::ops::norm(m, u64::from(v.w(c, 1)) | u64::from(v.w(c, 2)) << 32), t));
            }
        }
        let dflt = default.unwrap_or_else(|| {
            let t = self.block();
            trampolines.push((t, end));
            t
        });
        labels.sort_unstable();
        let at = self.extra.len() as u32;
        for &(val, t) in &labels {
            self.extra.extend_from_slice(&[val as u32, (val >> 32) as u32, t]);
        }
        self.extra.push(dflt);
        let mask = self.cur();
        self.ins(O::Switch, M::VOID, x, at, labels.len() as u32, mask);
        self.ended[from as usize] = true;
        for &(t, _) in &trampolines {
            self.preds[t as usize].push(from);
            self.seal(t);
        }
        for &(t, to) in &trampolines {
            self.switch_to(t);
            self.jump(to);
        }
        for (k, &c) in cases.iter().enumerate() {
            self.seal(starts[k]);
            self.switch_to(starts[k]);
            match self.any_cur() {
                None => self.stmt(v.child(c, 0))?,
                Some(a) => {
                    let (go, skip) = self.br(a);
                    self.switch_to(skip);
                    self.jump(end);
                    self.switch_to(go);
                    self.stmt(v.child(c, 0))?;
                }
            }
            let next = if k + 1 < cases.len() { starts[k + 1] } else { end };
            self.jump(next);
        }
        self.seal(end);
        self.switch_to(end);
        Ok(())
    }

    fn loop_(&mut self, n: usize) -> R<()> {
        let v = self.v;
        let k = v.kind(n);
        let site = v.w(n, 0);
        let check = v.field(n) & CHECK != 0;
        let kids: Vec<usize> = v.children(n).collect();
        let (cond, body) = if k == Kind::Do { (kids[1], kids[0]) } else { (kids[0], kids[1]) };
        let sl = self.cur();
        let (sb, sc) = (self.read(BRK), self.read(CONT));
        let none = self.none();
        self.write(BRK, none);
        let dying = self.dies_with.remove(&n).unwrap_or_default();
        self.loop_scope.push((dying, Vec::new()));
        // A uniform condition (with no sync point in it): tested before the loop and at its body's end, the branch
        // back there (no jump to a test at the top each time round).
        if !check && self.agreed_cond(cond) && v.field(cond) & crate::k::SYNC == 0 {
            let first = self.block();
            let exit = self.block();
            self.note_loop_writes(n, first);
            // Every lane running, and not refuted: the loop's lanes taken as staying together (`opt_headers`).
            let opt = self.full() && !self.refuted.contains(&n);
            let splits = self.splits;
            if opt {
                self.opt_headers.insert(first);
            }
            if k == Kind::Do {
                self.jump(first);
            } else {
                self.loop_test(cond, first, exit)?;
            }
            self.switch_to(first);
            let unroll = if v.w(n, 1) & crate::k::LOOP_UNROLL_4 != 0 {
                4usize
            } else if v.w(n, 1) & crate::k::LOOP_UNROLL_2 != 0 {
                2usize
            } else {
                1usize
            };
            let mut back = self.cur();
            for iter in 0..unroll {
                let si = self.cur();
                self.within_mask.insert(si, sl);
                self.loop_scope.last_mut().expect("a loop").1.push(si);
                self.write(CONT, none);
                let step = self.block();
                self.loops.push(Some((si, exit, step)));
                let r = self.stmt(body);
                self.loops.pop();
                r?;
                self.jump(step);
                self.seal(step);
                self.switch_to(step);
                { let rv = self.rv; self.rejoin(si, &[BRK, rv, END]); }
                let at_step = self.cur();
                self.loop_scope.last_mut().expect("a loop").1.push(at_step);
                if k == Kind::For && v.kind(kids[2]) != Kind::Empty {
                    match self.any_cur() {
                        None => self.stmt(kids[2])?,
                        Some(a) => {
                            let (go, out) = self.br(a);
                            self.switch_to(out);
                            self.jump(exit);
                            self.switch_to(go);
                            self.stmt(kids[2])?;
                        }
                    }
                }
                if iter + 1 < unroll {
                    let next_iter = self.block();
                    self.loop_test(cond, next_iter, exit)?;
                    self.seal(next_iter);
                    self.switch_to(next_iter);
                } else {
                    back = self.cur();
                    self.loop_test(cond, first, exit)?;
                }
            }
            self.seal(first);
            if opt {
                if self.splits != splits {
                    self.loop_refuted.push(n);
                } else {
                    self.opt_loops.push((n, first, back));
                }
            }
            self.seal(exit);
            self.switch_to(exit);
            self.loop_scope.pop();
            { let rv = self.rv; self.rejoin(sl, &[rv, END]); }
            self.write(BRK, sb);
            self.write(CONT, sc);
            return Ok(());
        }
        let top = self.block();
        let first = self.block();
        let exit = self.block();
        self.note_loop_writes(n, top);
        self.jump(if k == Kind::Do { first } else { top });
        // The test: lanes left, then the condition.
        self.switch_to(top);
        let st = self.cur();
        self.within_mask.insert(st, sl);
        match self.any_cur() {
            None => {}
            Some(a) => {
                let (go, out) = self.br(a);
                self.switch_to(out);
                self.jump(exit);
                self.switch_to(go);
            }
        }
        let c = self.cond(cond)?;
        let c = if self.agreed_cond(cond) { self.assumed(cond, c) } else { c };
        if self.is_uniform(c) {
            let c = if check { self.agree(n, site, c) } else { c };
            let (go, out) = self.br(c);
            self.switch_to(out);
            self.jump(exit);
            self.switch_to(go);
            self.jump(first);
        } else {
            let cur = self.cur();
            let mc = self.mask_of(c);
            let now = self.mask_op(O::MAnd, cur, mc);
            self.set_cur(now);
            if check {
                let d = self.ins(O::AnyGroup, M::B, now, 0, 0, 0);
                self.shaped(d, Shape::Uniform);
                self.ins(O::Agree, M::VOID, n as u32, site, d, 0);
            }
            let a = self.ins(O::Any, M::B, now, 0, 0, 0);
            self.shaped(a, Shape::Uniform);
            let (go, out) = self.br(a);
            self.switch_to(out);
            self.jump(exit);
            self.switch_to(go);
            self.jump(first);
        }
        self.seal(first);
        self.switch_to(first);
        let si = self.cur();
        self.loop_scope.last_mut().expect("a loop").1.push(si);
        self.write(CONT, none);
        self.loops.push(None);
        let r = self.stmt(body);
        self.loops.pop();
        r?;
        { let rv = self.rv; self.rejoin(si, &[BRK, rv, END]); }
        let at_step = self.cur();
        self.loop_scope.last_mut().expect("a loop").1.push(at_step);
        if k == Kind::For && v.kind(kids[2]) != Kind::Empty {
            match self.any_cur() {
                None => self.stmt(kids[2])?,
                Some(a) => {
                    let (go, out) = self.br(a);
                    self.switch_to(out);
                    self.jump(exit);
                    self.switch_to(go);
                    self.stmt(kids[2])?;
                }
            }
        }
        self.jump(top);
        self.seal(top);
        self.seal(exit);
        self.switch_to(exit);
        self.loop_scope.pop();
        { let rv = self.rv; self.rejoin(sl, &[rv, END]); }
        self.write(BRK, sb);
        self.write(CONT, sc);
        Ok(())
    }

    /// The variables loop `n` (its test, body and step, and the calls they inline) writes, for header block `b`
    /// (`loop_writes`).
    fn note_loop_writes(&mut self, n: usize, b: u32) {
        let mut seen = HashMap::new();
        let mut written = std::collections::HashSet::new();
        let (mut whole, mut other) = (HashMap::new(), std::collections::HashSet::new());
        self.scan(n, self.base, self.region, self.owner, &mut seen, &mut written, &mut whole, &mut other);
        // A variable of an inlined body built in its call's place (`renamed`): written there.
        let renamed: Vec<_> = written.iter().filter_map(|&(o, s, own)| self.renamed.iter().rev().find(|&&(k, _)| k == (o, s)).map(|&(_, to)| (to, s, own))).collect();
        written.extend(renamed);
        let mut w: std::collections::HashSet<u64> = written.iter().filter_map(|&(o, s, own)| self.promoted.get(&(o, s, own)).copied()).collect();
        // A structure kept per field (`split`): each of its fields.
        for &(o, s, _) in &written {
            if let Some(f) = self.split.get(&(o, s)) {
                w.extend(f.at.iter().map(|(&i, m)| field_var(o + i, m.bytes())));
            }
        }
        self.inlined_params(n, self.base, self.region, &mut w);
        self.loop_writes.insert(b, w);
    }

    /// The parameters (`local`'s) of each call the body at `root` (at `base` in the frame, its region `region`)
    /// inlines, and of theirs: each written at its call (`inline`).
    fn inlined_params(&self, root: usize, base: u32, region: u32, out: &mut std::collections::HashSet<u64>) {
        let v = self.v;
        for i in root..root + v.size(root) {
            if v.kind(i) != Kind::Call {
                continue;
            }
            let (body, k) = self.bodies[&v.w(i, 3)];
            if k != INLINE {
                continue;
            }
            let bp = v.p(body);
            let at = base + region;
            for a in 0..bp[6] as usize {
                if let Some(&var) = self.promoted.get(&(at + bp[7 + 2 * a], M(bp[8 + 2 * a]).bytes(), i)) {
                    out.insert(var);
                }
            }
            self.inlined_params(v.child(body, 0), at, crate::vector::region(bp[2], M(bp[4])), out);
        }
    }

    /// A loop's test of uniform condition `cond`: lanes left and the condition true, to `first`, else to `exit`.
    fn loop_test(&mut self, cond: usize, first: u32, exit: u32) -> R<()> {
        if let Some(a) = self.any_cur() {
            let (go, out) = self.br(a);
            self.switch_to(out);
            self.jump(exit);
            self.switch_to(go);
        }
        let c = self.cond(cond)?;
        let c = self.assumed(cond, c);
        let (go, out) = self.br(c);
        self.switch_to(out);
        self.jump(exit);
        self.switch_to(go);
        self.jump(first);
        Ok(())
    }

    // Expressions.

    fn value(&mut self, n: usize) -> R<V> {
        let x = self.expr(n)?.ok_or_else(|| Error(format!("a {:?} node has no value", self.v.kind(n))))?;
        Ok(self.one_of_lane(x))
    }

    /// Whether node `n`'s value is computed once for its SIMD group (as the code tape's `once`).
    fn once_node(&self, n: usize) -> bool {
        self.agreed(n) && self.v.field(n) & crate::k::EFFECT == 0
    }

    /// Whether the vector tape's level of node `n` is the SIMD group's, where its levels are this function's: not a
    /// library function's (`levels`), whose levels are its context's in this kernel (`vector`'s bodies a context
    /// each), which another kernel's calls need not have.
    fn agreed(&self, n: usize) -> bool {
        self.levels && self.v.level(n) <= Level::SimdGroup
    }

    /// Whether the condition at node `n` is branched on as one for the running lanes: by its level (`agreed`), or in a
    /// library function, unless its build found it differs (`refuted`), its value then checked uniform (`assumed`).
    fn agreed_cond(&self, n: usize) -> bool {
        self.agreed(n) || (!self.levels && !self.refuted.contains(&n))
    }

    /// Condition `x` of node `site` as a uniform value, where `agreed_cond` says it is: in a library function, its
    /// first lane's checked as it is finished.
    fn assumed(&mut self, site: usize, x: V) -> V {
        if self.levels || self.is_uniform(x) {
            return self.scalar(x);
        }
        let y = self.scalar(x);
        self.assumed.push((site, y));
        y
    }

    /// `x` as a uniform value (the first running lane's, if it is lanes).
    fn scalar(&mut self, x: V) -> V {
        if self.is_uniform(x) {
            return x;
        }
        let m = self.m_of(x);
        let c = self.cur();
        let y = self.ins(O::First, m, x, c, 0, 0);
        self.shaped(y, Shape::Uniform);
        y
    }

    /// `x` as a value of `m` (an integer's width and sign).
    fn fit(&mut self, x: V, m: M) -> V {
        let from = self.m_of(x);
        if from == m || m.is_agg() || from.is_agg() {
            return x;
        }
        self.cast(x, from, m)
    }

    fn cast(&mut self, x: V, from: M, to: M) -> V {
        if from == to {
            return x;
        }
        let s = self.shape(x);
        let y = self.ins(O::Cast, to, x, from.0, 0, 0);
        self.shaped(y, s);
        y
    }

    /// Byte `inner` of the frame's variable at `off` of `size` bytes: each lane's (at `size` strides), or where it is
    /// one (`ones`), its first lane's. Its `d` the variable (its offset plus 1), which `one_vars` reads.
    fn frame_var(&mut self, off: u32, inner: u32, size: u32) -> V {
        let one = self.ones.contains(&(off, size));
        self.frame_at(off * W as u32 + inner, size, one, off + 1)
    }

    /// A frame address: `base` and each lane's `stride` past it, or (`one`) the first lane's.
    fn frame_at(&mut self, base: u32, stride: u32, one: bool, var: u32) -> V {
        let x = self.ins(O::FrameAddr, M::PTR, base, stride, u32::from(one), var);
        self.shaped(x, if one { Shape::Uniform } else { Shape::Lanes });
        x
    }

    /// If node `a` addresses a lane's own variable directly (a `Local`, plus constant offsets): its offset, the
    /// variable's size, the offset into it.
    fn direct(&self, a: usize) -> Option<(u32, u32, u32)> {
        let v = self.v;
        match v.kind(a) {
            Kind::Local => {
                let p = v.p(a);
                Some((self.place(p[0], p[1]), p[1], p[2]))
            }
            Kind::Bin if matches!(Op::of(v.w(a, 0)), Op::Add | Op::Sub) && M(v.w(a, 1)) == M::PTR => {
                let (off, size, inner) = self.direct(v.child(a, 0))?;
                let c = constant(v, v.child(a, 1))? as u32;
                Some((off, size, if Op::of(v.w(a, 0)) == Op::Add { inner.wrapping_add(c) } else { inner.wrapping_sub(c) }))
            }
            _ => None,
        }
    }

    /// The variable kept as values that node `a` addresses whole, if it does.
    fn kept(&self, a: usize) -> Option<u64> {
        if self.v.kind(a) != Kind::Local {
            return None;
        }
        let p = self.v.p(a);
        let o = self.place(p[0], p[1]);
        if p[2] == 0 { self.promoted.get(&(o, p[1], self.owner)).copied() } else { None }
    }

    /// The address node `a` gives (a frame variable's directly).
    fn address(&mut self, a: usize) -> R<V> {
        if let Some((off, size, inner)) = self.direct(a) {
            return Ok(self.local_addr(off, size, inner));
        }
        self.value(a)
    }

    /// Byte `inner` of the frame's variable at `off` of `size` bytes: where its bytes are read (`bytes_at`, an
    /// aliased variable's copy's source), else its place in the frame.
    fn local_addr(&mut self, off: u32, size: u32, inner: u32) -> V {
        if let Some(at) = self.bytes_of(off, size, inner) {
            return at;
        }
        if self.alias_ok && self.aliasable.contains(&(off, size)) {
            // Read where its copy's source lies (`aliasable`).
            let at = self.read(alias_var(off, size));
            // A join of copies' sources: each an aliased buffer's (which `alias_root` tells only of one).
            let k = self.alias_root.get(&at).copied().or_else(|| self.aliased.borrow().first().copied()).unwrap_or(u32::MAX);
            let at = self.plus(at, inner);
            self.alias_root.insert(at, k);
            return at;
        }
        self.frame_var(off, inner, size)
    }

    /// The address of byte `inner` of a read-only variable whose bytes are elsewhere (`bytes_at`): uniform, or each
    /// lane's (`read_lanes`).
    fn bytes_of(&mut self, off: u32, size: u32, inner: u32) -> Option<V> {
        let &p = self.bytes_at.get(&(off, size))?;
        if self.read_lanes.contains(&p) {
            // Each lane's bytes, where its address is.
            let at = self.plus(p, inner);
            self.read_lanes.insert(at);
            return Some(at);
        }
        if let Some(&k) = self.alias_root.get(&p) {
            // An aliased variable's bytes (`aliasable`), where its address is.
            let at = self.plus(p, inner);
            self.alias_root.insert(at, k);
            return Some(at);
        }
        let at = if inner == 0 {
            p
        } else {
            let c = self.konst(M::PTR, inner as i32 as i64 as u64);
            let mut i = Inst::new(O::Bin, M::PTR, p, c, NONE, M::PTR.0);
            i.sub = Op::Add as u8;
            self.in_entry(i)
        };
        self.read_only.insert(at);
        Some(at)
    }

    /// `p + inner`, a pointer, here.
    fn plus(&mut self, p: V, inner: u32) -> V {
        if inner == 0 {
            return p;
        }
        let c = self.konst(M::PTR, u64::from(inner));
        self.bin(Op::Add, M::PTR, p, c)
    }

    fn load(&mut self, m: M, addr: V, once: bool) -> V {
        if self.read_only.contains(&addr) {
            // Of bytes no one writes: a value, read once at the entry.
            let entry = self.entry;
            return self.in_entry(Inst::new(O::Load, m, addr, entry, 0, 0));
        }
        let c = self.cur();
        let x = self.ins(O::Load, m, addr, c, 0, 0);
        let s = self.shape(addr);
        self.insts[x as usize].shape = if s == Shape::Uniform { Shape::Uniform } else { Shape::Lanes };
        if once { self.scalar(x) } else { x }
    }

    fn store(&mut self, m: M, addr: V, x: V) {
        let c = self.cur();
        self.ins(O::Store, m, addr, x, c, 0);
    }

    /// A kept variable's value as `m` (its writes' type may differ in sign or width of the same bytes).
    fn read_var(&mut self, var: u64, m: M) -> V {
        // Record the variable's type before reading so a loop condition lowered ahead of its body
        // (`do { x = ...; } while (x != u);` for an uninitialized local) creates its unsealed phi at `m`
        // instead of falling back to `M::U64` and emitting a mismatched `Cast(U64 -> m)` once `try_trivial`
        // replaces the phi with the body's `m`-typed value.
        self.var_m.entry(var).or_insert(m);
        let x = self.read(var);
        let vm = self.var_type(var);
        if vm == m { x } else { self.cast(x, vm, m) }
    }

    fn write_var(&mut self, var: u64, m: M, x: V) {
        self.var_m.entry(var).or_insert(m);
        let vm = self.var_type(var);
        let x = self.fit(x, m);
        let x = if vm == m { x } else { self.cast(x, m, vm) };
        self.assign(var, x);
    }

    /// Node `n`'s value. A value the SIMD group agrees on is made once (`once_node`, from its lanes' first), unless it
    /// is an operand of an operation in lanes: there it is the lanes' (`steps < n` of a loop's `(v & F) == 0 &&
    /// steps < n` a compare in lanes, as written by hand, not the first lane's taken and its result splat back).
    fn expr(&mut self, n: usize) -> R<Option<V>> {
        let once = self.once_node(n) && !self.lanes_parent;
        let lanes = !once && matches!(self.v.kind(n), Kind::Bin | Kind::Un | Kind::Cast | Kind::Cond | Kind::Logic);
        let outer = std::mem::replace(&mut self.lanes_parent, lanes);
        let r = self.expr_of(n, once);
        self.lanes_parent = outer;
        r
    }

    fn expr_of(&mut self, n: usize, once: bool) -> R<Option<V>> {
        let v = self.v;
        let p = v.p(n);
        let kids: Vec<usize> = v.children(n).collect();
        Ok(Some(match v.kind(n) {
            Kind::Const => {
                let m = M(p[0]);
                self.konst(if m.is_agg() { M::PTR } else { m }, u64::from(p[1]) | u64::from(p[2]) << 32)
            }
            Kind::Global => self.once(O::Global, M::PTR, p[0], 0),
            Kind::Shared => self.once(O::Shared, M::PTR, p[0], 0),
            Kind::Local => {
                let o = self.place(p[0], p[1]);
                self.local_addr(o, p[1], p[2])
            }
            Kind::Load => {
                let m = M(p[0]);
                if m.is_agg() {
                    return self.expr(kids[0]);
                }
                // A scalar of constant memory (a `const` variable of static storage's, which nothing writes: a
                // specialization constant among them, `UKL_CONSTANT_U32`): its value, as the AOT's Rust takes it.
                if v.kind(kids[0]) == Kind::Global
                    && !m.float()
                    && m != M::PTR
                    && let Some(b) = self.data.get(v.w(kids[0], 0) as usize..).and_then(|d| d.get(..m.bytes() as usize))
                {
                    let x = b.iter().rev().fold(0u64, |x, &y| x << 8 | u64::from(y));
                    return Ok(Some(self.konst(m, crate::ops::norm(m, x))));
                }
                if let Some(var) = self.kept(kids[0]).or_else(|| self.field_of(kids[0], m).map(|f| f.0)) {
                    let x = self.read_var(var, m);
                    if once { self.scalar(x) } else { x }
                } else {
                    let a = self.address(kids[0])?;
                    self.load(m, a, once)
                }
            }
            Kind::Store => {
                let m = M(p[0]);
                if let Some(var) = self.kept(kids[0]) {
                    let x = self.value(kids[1])?;
                    let x = self.fit(x, m);
                    // A declaration's value: in every lane, none of the variable's earlier values kept (a lane not
                    // running it reads none of them past it).
                    let declares = p[1] != 0;
                    let named = (var, v.w(kids[0], 3));
                    if declares {
                        let c = self.cur();
                        self.decl_cur.insert(named, c);
                        self.decls.push(named);
                    }
                    let full = std::mem::replace(&mut self.declaring, declares);
                    let outer = self.writing.replace(named);
                    self.write_var(var, m, x);
                    self.declaring = full;
                    self.writing = outer;
                    x
                } else if let Some((var, whole)) = self.field_of(kids[0], m) {
                    // A field of a structure kept per field: its variable, and its bytes where the structure is read
                    // whole.
                    let a = if whole { Some(self.address(kids[0])?) } else { None };
                    let x = self.value(kids[1])?;
                    let x = self.fit(x, m);
                    if let Some(a) = a {
                        self.store(m, a, x);
                    }
                    self.write_var(var, m, x);
                    x
                } else {
                    let a = self.address(kids[0])?;
                    let x = self.value(kids[1])?;
                    let x = self.fit(x, m);
                    self.store(m, a, x);
                    x
                }
            }
            Kind::Update => {
                let (op, lm, om, post) = (Op::of(p[0]), M(p[1]), M(p[2]), p[3] != 0);
                let field = self.field_of(kids[0], lm);
                let kept = self.kept(kids[0]).or(field.map(|f| f.0));
                let a = match kept {
                    Some(_) if !field.is_some_and(|f| f.1) => NONE,
                    _ => self.address(kids[0])?,
                };
                let y = self.value(kids[1])?;
                let old = match kept {
                    Some(var) => self.read_var(var, lm),
                    None => self.load(lm, a, false),
                };
                let o = self.cast(old, lm, om);
                let y = self.fit(y, om);
                let r = self.bin(op, om, o, y);
                let new = self.cast(r, om, lm);
                match kept {
                    Some(var) if field.is_some() => {
                        if a != NONE {
                            self.store(lm, a, new);
                        }
                        self.write_var(var, lm, new);
                    }
                    Some(var) => {
                        let outer = self.writing.replace((var, v.w(kids[0], 3)));
                        self.write_var(var, lm, new);
                        self.writing = outer;
                    }
                    None => self.store(lm, a, new),
                }
                if post { old } else { new }
            }
            Kind::Zero => {
                let a = self.value(kids[0])?;
                let c = self.cur();
                self.ins(O::Zero, M(p[1]), a, c, 0, 0);
                a
            }
            Kind::Copy => {
                let dst = kids[0];
                let key = (v.kind(dst) == Kind::Local && self.alias_ok && self.whole_copy_into(dst))
                    .then(|| (self.place(v.w(dst, 0), v.w(dst, 1)), v.w(dst, 1)))
                    .filter(|key| self.aliasable.contains(key));
                if let Some((off, size)) = key {
                    let s = self.value(kids[1])?;
                    let k = self.root_arg(s).or_else(|| (self.kernel && self.of_param(s)).then_some(PENDING));
                    if k == Some(PENDING) {
                        // Of a buffer the finished function tells (`pending`).
                        let var = alias_var(off, size);
                        self.var_m.insert(var, M::PTR);
                        self.write(var, s);
                        self.alias_root.insert(s, PENDING);
                        self.pending.push(s);
                        return Ok(Some(s));
                    }
                    if let Some(k) = k {
                        // A copy of the whole of a kernel buffer's bytes into a variable only read after: the
                        // variable read where they lie (`build` checks that the kernel writes no such buffer).
                        let var = alias_var(off, size);
                        self.var_m.insert(var, M::PTR);
                        self.write(var, s);
                        self.alias_root.insert(s, k);
                        self.aliased.borrow_mut().insert(k);
                        return Ok(Some(s));
                    }
                    // Not of a buffer's: the variable is its own bytes after all, which its other copies' reads would
                    // not read. `build` builds again with no variable read where its copy's source lies.
                    return Err(Error(NOT_ALIASED.to_string()));
                }
                // Into a structure kept per field (`split`): each field's value from the source's bytes (or its own
                // field's variable, the source kept per field too), and the bytes where it is read whole.
                let into = self.direct(dst).filter(|&(_, sz, inner)| inner == 0 && p[0] == sz).and_then(|(o, sz, _)| self.split.get(&(o, sz)).cloned().map(|f| (o, f)));
                if let Some((o, f)) = into {
                    let bytes = f.read_whole || !f.regions.is_empty();
                    let d = if bytes { self.value(kids[0])? } else { NONE };
                    if f.read_whole && let Some(at) = self.in_place(dst, kids[1], p[0]) {
                        // Its bytes the inlined call's result, written in place (`inline`'s `dest`); its fields
                        // read from them.
                        self.dest = Some(at);
                        let s = self.value(kids[1])?;
                        let mut vals = Vec::with_capacity(f.at.len());
                        for (&i, &m) in &f.at {
                            let k = self.konst(M::PTR, u64::from(i));
                            let a = self.bin(Op::Add, M::PTR, s, k);
                            vals.push((i, m, self.load(m, a, false)));
                        }
                        for (i, m, x) in vals {
                            self.write_var(field_var(o + i, m.bytes()), m, x);
                        }
                        return Ok(Some(d));
                    }
                    let from = self.direct(kids[1]).filter(|&(_, ssz, inner)| inner == 0 && ssz == p[0]).and_then(|(so, ssz, _)| self.split.get(&(so, ssz)).filter(|sf| sf.at == f.at && sf.regions == f.regions).map(|_| so));
                    let s = if from.is_some() && !bytes { NONE } else { self.value(kids[1])? };
                    if f.read_whole {
                        let c = self.cur();
                        self.ins(O::Copy, M(p[0]), d, s, c, 0);
                    } else {
                        // Its structure fields' bytes.
                        for (&i, &n) in &f.regions {
                            let k = self.konst(M::PTR, u64::from(i));
                            let (di, si) = (self.bin(Op::Add, M::PTR, d, k), self.bin(Op::Add, M::PTR, s, k));
                            let c = self.cur();
                            self.ins(O::Copy, M(n), di, si, c, 0);
                        }
                    }
                    let mut vals = Vec::with_capacity(f.at.len());
                    for (&i, &m) in &f.at {
                        let x = match from {
                            Some(so) => self.read_var(field_var(so + i, m.bytes()), m),
                            None => {
                                let k = self.konst(M::PTR, u64::from(i));
                                let a = self.bin(Op::Add, M::PTR, s, k);
                                self.load(m, a, false)
                            }
                        };
                        vals.push((i, m, x));
                    }
                    for (i, m, x) in vals {
                        self.write_var(field_var(o + i, m.bytes()), m, x);
                    }
                    return Ok(Some(if d == NONE { self.local_addr(o, v.w(dst, 1), 0) } else { d }));
                }
                if let Some(o) = self.in_place(dst, kids[1], p[0]) {
                    // An inlined call's structure result written straight into the variable (`inline`'s `dest`).
                    self.dest = Some(o);
                    return self.value(kids[1]).map(Some);
                }
                let d = self.value(kids[0])?;
                let s = self.value(kids[1])?;
                let c = self.cur();
                self.ins(O::Copy, M(p[0]), d, s, c, 0);
                d
            }
            Kind::Bin => {
                let (op, m) = (Op::of(p[0]), M(p[1]));
                let a = self.value(kids[0])?;
                let b = self.value(kids[1])?;
                let (a, b) = (self.fit(a, m), self.fit(b, m));
                let (a, b) = if once { (self.scalar(a), self.scalar(b)) } else { (a, b) };
                self.bin(op, m, a, b)
            }
            Kind::Un => {
                let (op, m) = (Op::of(p[0]), M(p[1]));
                let a = self.value(kids[0])?;
                let a = self.fit(a, m);
                let a = if once { self.scalar(a) } else { a };
                let s = self.shape(a);
                let x = self.ins_sub(O::Un, op as u32, if op == Op::LNot { M::B } else { m }, [a, 0, 0, 0]);
                // `!x`'s result is a `bool` of `x`'s type's truth: the operand's type is `m`.
                self.insts[x as usize].d = m.0;
                self.shaped(x, s)
            }
            Kind::Cast => {
                let (from, to) = (M(p[0]), M(p[1]));
                let a = self.value(kids[0])?;
                let a = self.fit(a, from);
                let a = if once { self.scalar(a) } else { a };
                if from.is_agg() || to.is_agg() {
                    a
                } else {
                    self.cast(a, from, to)
                }
            }
            Kind::Comma => {
                self.expr(kids[0])?;
                return self.expr(kids[1]);
            }
            Kind::Cond | Kind::Logic => return self.choose(n, once).map(Some),
            Kind::Builtin => return self.builtin(n, once),
            Kind::Call => return self.call(n),
            Kind::Block | Kind::Expr => {
                self.stmt(n)?;
                return Ok(None);
            }
            k => return Err(Error(format!("a {k:?} node as a value"))),
        }))
    }

    fn bin(&mut self, op: Op, m: M, a: V, b: V) -> V {
        let s = self.shape(a).max(self.shape(b));
        let rm = if op.compares() { M::B } else { m };
        // An integer division's lanes: those that run divide (a lane that does not may hold a 0).
        let mask = if matches!(op, Op::Div | Op::Rem) && !m.float() { self.cur() } else { NONE };
        let x = self.ins_sub(O::Bin, op as u32, rm, [a, b, mask, m.0]);
        self.shaped(x, s);
        x
    }

    /// `?:`, `&&`, `||`: by a branch on a uniform condition, or each side under its lanes.
    fn choose(&mut self, n: usize, once: bool) -> R<V> {
        let v = self.v;
        let logic = v.kind(n) == Kind::Logic;
        let and = logic && v.w(n, 0) != 0;
        let kids: Vec<usize> = v.children(n).collect();
        let m = if logic { M::B } else { M(v.w(n, 0)) };
        let m = if m.is_agg() { M::PTR } else { m };
        let c = self.cond(kids[0])?;
        let c = if once || self.agreed(kids[0]) {
            self.scalar(c)
        } else if self.agreed_cond(kids[0]) {
            self.assumed(kids[0], c)
        } else {
            c
        };
        let d = self.temp(m);
        let put = |g: &mut Self, k: usize| -> R<()> {
            let x = g.value(kids[k])?;
            let x = if logic {
                let xm = g.m_of(x);
                g.cast(x, xm, M::B)
            } else {
                g.fit(x, m)
            };
            let x = if once { g.scalar(x) } else { x };
            g.assign(d, x);
            Ok(())
        };
        if self.is_uniform(c) {
            if logic {
                self.write(d, c);
                // `&&`: the second where the first is true; `||`: where it is false.
                let (t, e) = self.br(c);
                let join = self.block();
                let (go, skip) = if and { (t, e) } else { (e, t) };
                self.switch_to(go);
                put(self, 1)?;
                self.jump(join);
                self.switch_to(skip);
                self.jump(join);
                self.seal(join);
                self.switch_to(join);
            } else {
                let (t, e) = self.br(c);
                let join = self.block();
                self.switch_to(t);
                put(self, 1)?;
                self.jump(join);
                self.switch_to(e);
                put(self, 2)?;
                self.jump(join);
                self.seal(join);
                self.switch_to(join);
            }
            return Ok(self.read(d));
        }
        let s0 = self.cur();
        let mc = self.mask_of(c);
        let t = self.mask_op(O::MAnd, s0, mc);
        let e = self.mask_op(O::MAndNot, s0, mc);
        let pure = (kids[1]..kids[1] + v.size(kids[1]))
            .all(|j| matches!(v.kind(j), Kind::Const | Kind::Local | Kind::Global | Kind::Shared | Kind::Load | Kind::Bin | Kind::Un | Kind::Cast | Kind::Logic | Kind::Cond));
        if logic && pure && !self.exits[n] {
            // The second side has no effect: made under the lanes the first leaves it (its loads and divisions
            // theirs), with no branch, and the two combined, as written by hand.
            self.set_cur(if and { t } else { e });
            let x = self.value(kids[1])?;
            let xm = self.m_of(x);
            let x = self.cast(x, xm, M::B);
            self.set_cur(s0);
            return Ok(self.bin(if and { Op::And } else { Op::Or }, M::B, c, x));
        }
        if logic {
            self.write(d, c);
            self.set_cur(if and { t } else { e });
            let pays = self.guard_pays(&kids[1..2], false);
            self.guarded_if(pays, |g| put(g, 1))?;
        } else {
            self.set_cur(t);
            let pays = self.guard_pays(&kids[1..2], false);
            self.guarded_if(pays, |g| put(g, 1))?;
            self.set_cur(e);
            let pays = self.guard_pays(&kids[2..3], false);
            self.guarded_if(pays, |g| put(g, 2))?;
        }
        self.set_cur(s0);
        if self.exits[n] {
            let c = self.cur();
            { let rv = self.rv; self.rejoin(c, &[BRK, CONT, rv, END]); }
        }
        Ok(self.read(d))
    }

    fn builtin(&mut self, n: usize, once: bool) -> R<Option<V>> {
        let v = self.v;
        let p = v.p(n);
        let (b, m) = (Builtin::of(p[0]), M(p[1]));
        let kids: Vec<usize> = v.children(n).collect();
        let mut args = Vec::with_capacity(kids.len());
        for &c in &kids {
            args.push(self.value(c)?);
        }
        let arg_m = |k: usize| if k < kids.len() { M(p[4 + k]) } else { M::VOID };
        let set = |g: &mut Self, x: V, s: Shape| g.shaped(x, s);
        Ok(Some(match b {
            Builtin::LocalId | Builtin::GlobalId => {
                let dim = self.scalar(args[0]);
                let x = self.ins(if b == Builtin::LocalId { O::Lid } else { O::Gid }, m, dim, 0, 0, 0);
                // The second or third dimension's: the SIMD group's (`vector`'s `Level::SimdGroup`).
                set(self, x, if self.agreed(n) { Shape::Uniform } else { Shape::Lanes })
            }
            Builtin::SubGroupLocalId => {
                let x = self.ins(O::Lane, M::U32, 0, 0, 0, 0);
                let x = set(self, x, Shape::Lanes);
                self.fit(x, m)
            }
            Builtin::Barrier => {
                self.ins(O::Bar, M::VOID, p[3], 0, 0, 0);
                return Ok(None);
            }
            Builtin::MemFence => return Ok(None),
            Builtin::SubGroupBarrier => {
                self.ins(O::SgBar, M::VOID, 0, 0, 0, 0);
                return Ok(None);
            }
            Builtin::Yield => {
                self.ins(O::Yield, M::VOID, 0, 0, 0, 0);
                return Ok(None);
            }
            Builtin::SubGroupBallot => {
                let xm = self.m_of(args[0]);
                let x = self.cast(args[0], xm, M::B);
                let x = if self.agreed(kids[0]) { self.scalar(x) } else { x };
                let mk = if self.is_uniform(x) {
                    // A uniform truth: every running lane's or none.
                    let c = self.cur();
                    let none = self.none();
                    self.br_value(x, c, none)
                } else {
                    let mo = self.mask_of(x);
                    let c = self.cur();
                    self.mask_op(O::MAnd, c, mo)
                };
                let r = self.ins(O::Bits, M::U32, mk, 0, 0, 0);
                let r = set(self, r, Shape::Uniform);
                self.fit(r, m)
            }
            Builtin::SubGroupReduceAdd | Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax => {
                let x = self.fit(args[0], m);
                let c = self.cur();
                let r = self.ins_sub(O::Reduce, b as u32, m, [x, c, 0, 0]);
                set(self, r, Shape::Uniform)
            }
            Builtin::SubGroupShuffle | Builtin::SubGroupShuffleUp | Builtin::SubGroupShuffleDown | Builtin::SubGroupShuffleXor => {
                let x = self.fit(args[0], m);
                let lane = self.fit(args[1], M::U32);
                let c = self.cur();
                let r = self.ins_sub(O::Shuffle, b as u32, m, [x, lane, c, 0]);
                set(self, r, Shape::Lanes)
            }
            _ if crate::vector::is_atomic(b) => {
                // Once for the SIMD group: where its control is the group's, or where at most one lane runs it
                // (`single`) and its operands are uniform.
                let cur = self.cur();
                // A shared function's (`levels`): a load of one address once, as `vector` levels it in a context.
                let group = if self.levels { self.v.level(n) <= Level::SimdGroup } else { b == Builtin::AtomicLoad && self.is_uniform(args[0]) };
                let one = group || (self.single(cur) && args.iter().all(|&a| self.is_uniform(a)));
                let mut ops = [NONE; 3];
                for (k, &a) in args.iter().enumerate() {
                    let a = if k == 0 { self.fit(a, M::PTR) } else { self.fit(a, m) };
                    ops[k] = if one { self.scalar(a) } else { a };
                }
                let c = self.cur();
                let r = self.ins_sub(O::Atomic, b as u32, m, [ops[0], ops[1], ops[2], c]);
                set(self, r, if one { Shape::Uniform } else { Shape::Lanes })
            }
            Builtin::ClockNs => {
                let r = self.ins(O::Clock, m, 0, 0, 0, 0);
                set(self, r, Shape::Uniform)
            }
            Builtin::Prefetch => {
                let p = self.fit(args[0], M::PTR);
                let c = self.cur();
                self.ins(O::Prefetch, M::VOID, p, c, 0, 0);
                return Ok(None);
            }
            Builtin::LanesAllEqual => {
                let x = self.fit(args[0], M::U32);
                if self.is_uniform(x) {
                    self.konst(M::B, 1)
                } else {
                    let c = self.cur();
                    let r = self.ins(O::LanesAllEqual, M::B, x, c, 0, 0);
                    set(self, r, Shape::Uniform)
                }
            }
            Builtin::LanesFirst => {
                let x = self.fit(args[0], M::U32);
                if self.is_uniform(x) {
                    x
                } else {
                    let c = self.cur();
                    let r = self.ins(O::First, M::U32, x, c, 0, 0);
                    set(self, r, Shape::Uniform)
                }
            }
            Builtin::MatrixGemmTile => {
                let kind_v = self.fit(args[0], M::U32);
                let kind = self.scalar(kind_v);
                let desc = self.fit(args[1], M::PTR);
                let c = self.cur();
                self.ins(O::MatrixGemm, M::VOID, kind, desc, c, 0);
                NONE
            }
            Builtin::MatrixSgMma => {
                let kind = {
                    let ki = self.insts[self.resolve(args[0]) as usize];
                    assert!(ki.op == O::Const, "__ukl_cpu_sg_mma kind must be a constant");
                    ki.a
                };
                let cp = self.fit(args[1], M::PTR);
                let ap = self.fit(args[2], M::PTR);
                let bp = self.fit(args[3], M::PTR);
                let c = self.cur();
                self.ins_sub(O::MatrixSgMma, kind, M::VOID, [cp, ap, bp, c]);
                NONE
            }
            Builtin::LocalSize | Builtin::GlobalSize | Builtin::GroupId | Builtin::NumGroups => {
                let dim = self.scalar(args[0]);
                let r = self.ins_sub(O::GroupInfo, b as u32, m, [dim, 0, 0, 0]);
                set(self, r, Shape::Uniform)
            }
            _ => {
                let from = arg_m(0);
                // A third operand (`fma`'s) in `d`.
                let mut held = [NONE; 3];
                for (k, &a) in args.iter().enumerate().take(3) {
                    let a = self.fit(a, arg_m(k));
                    held[k] = if once { self.scalar(a) } else { a };
                }
                let s = held.iter().filter(|&&x| x != NONE).map(|&x| self.shape(x)).max().unwrap_or(Shape::Uniform);
                let r = self.ins_sub(O::LaneOp, b as u32, m, [held[0], held[1], from.0, held[2]]);
                set(self, r, s)
            }
        }))
    }

    /// A mask by a uniform `bool`: `t` where it is true, else `f`.
    fn br_value(&mut self, c: V, t: V, f: V) -> V {
        let var = self.temp(M::VOID);
        let (bt, bf) = self.br(c);
        let join = self.block();
        self.switch_to(bt);
        self.write(var, t);
        self.jump(join);
        self.switch_to(bf);
        self.write(var, f);
        self.jump(join);
        self.seal(join);
        self.switch_to(join);
        self.read(var)
    }

    fn call(&mut self, n: usize) -> R<Option<V>> {
        let v = self.v;
        let p = v.p(n);
        let id = p[3];
        let (body, k) = self.bodies[&id];
        let dest = self.dest.take();
        if k == INLINE {
            return self.inline(n, dest);
        }
        let bp = v.p(body);
        let kids: Vec<usize> = v.children(n).collect();
        let mut xs = Vec::with_capacity(kids.len());
        for (a, &c) in kids.iter().enumerate() {
            let pm = M(bp[8 + 2 * a]);
            let x = self.value(c)?;
            xs.push(if pm.is_agg() { x } else { self.fit(x, pm) });
        }
        // A structure's result: written where it is wanted (`in_place`), else at the call's temporary.
        let place = dest.unwrap_or(self.base + p[2]);
        if self.cold.contains(&k) && {
            let c = self.cur();
            !self.one_lane(c)
        } {
            return Ok(self.cold_call(n, &xs, place));
        }
        Ok(self.call_with(n, &xs, place))
    }

    /// A call of a `cold` function (`build_with`'s), with arguments `xs`: each running lane's call in turn, under a
    /// mask of that lane (`one_lane`'s `x == u`), so of the function's version of one lane, its result that lane's.
    fn cold_call(&mut self, n: usize, xs: &[V], place: u32) -> Option<V> {
        let m = M(self.v.p(n)[1]);
        let s0 = self.cur();
        let rest = self.temp(M::VOID);
        self.write(rest, s0);
        let res = (m != M::VOID && !m.is_agg()).then(|| {
            let var = self.temp(m);
            let u = self.undef(m);
            self.write(var, u);
            var
        });
        let top = self.block();
        let exit = self.block();
        self.jump(top);
        self.switch_to(top);
        let r = self.read(rest);
        let any = self.ins(O::Any, M::B, r, 0, 0, 0);
        self.shaped(any, Shape::Uniform);
        let (go, out) = self.br(any);
        self.switch_to(out);
        self.jump(exit);
        self.switch_to(go);
        self.set_cur(r);
        let lane = self.ins(O::Lane, M::U32, 0, 0, 0, 0);
        self.shaped(lane, Shape::Lanes);
        let u = self.scalar(lane);
        let is = self.bin(Op::Eq, M::U32, lane, u);
        let is = self.mask_of(is);
        let one = self.mask_op(O::MAnd, r, is);
        self.set_cur(one);
        let got = self.call_with(n, xs, place);
        if let (Some(var), Some(x)) = (res, got) {
            self.assign(var, x);
        }
        let left = self.mask_op(O::MAndNot, r, one);
        self.write(rest, left);
        self.jump(top);
        self.seal(top);
        self.seal(exit);
        self.switch_to(exit);
        self.set_cur(s0);
        match res {
            Some(var) => Some(self.read(var)),
            // A structure's: the variable each lane's call copied its result into (`call_with`'s `to`), its address
            // made again here, where the loop's block of a lane's call does not dominate.
            None if m.is_agg() && got.is_some() => Some(self.frame_var(place, 0, m.bytes())),
            None => got,
        }
    }

    /// A call (not inlined) of node `n`'s function, with arguments `xs`.
    fn call_with(&mut self, n: usize, xs: &[V], place: u32) -> Option<V> {
        let v = self.v;
        let p = v.p(n);
        let (m, temp, id) = (M(p[1]), p[2], p[3]);
        let (body, k) = self.bodies[&id];
        let slot = v.p(body)[3];
        let callee = self.built[k].as_ref().expect("a callee built before its callers");
        let (ret_m, ret_s) = callee.ret;
        let rm = if ret_m.is_agg() { M::VOID } else { ret_m };
        let rs = if m == M::VOID || m.is_agg() { Shape::None } else { ret_s };
        // The callee's frame is past the body the call is in.
        let advance = self.base + self.region;
        let lanes: Vec<usize> = (0..xs.len()).filter(|&a| callee.args[a].0 == M::PTR && callee.args[a].1 != Shape::Uniform && !self.is_uniform(xs[a])).collect();
        // A structure result: written by the callee at `place` (its last argument, the bytes from its slot there:
        // `ret_dest`), the variable the call's value is. Its address made one for the lanes, so never woven.
        let to = m.is_agg().then(|| self.frame_var(place, 0, m.bytes()));
        if m.is_agg() && place == self.base + temp && !self.result_temps.contains(&(place, m.bytes())) {
            self.result_temps.push((place, m.bytes()));
        }
        self.dest_call = m.is_agg().then(|| (place, m.bytes(), advance + slot));
        let result = |_: &mut Self, _: usize| {};
        self.site = n;
        // A pointer each lane's own (`distinct`): the lanes' pointers are never one where two run. Asked of no
        // argument (`asks`): an answer for this call alone.
        let asked = self.asks.borrow().clone();
        let own: Vec<bool> = lanes.iter().map(|&a| self.distinct(xs[a], &mut ONE_LANE_STEPS.clone())).collect();
        let apart = own.iter().any(|&d| d);
        // But where the answer drops a test of whether they are one (a callee with a uniform-pointer version, not a
        // library function's self-testing call): asked of the arguments too.
        let tests = self.uniform.get(&k).is_some_and(|&one| {
            !lanes.iter().all(|&a| self.built[one].as_ref().is_some_and(|f| f.args[a].1 != Shape::Uniform)) && !(!m.is_agg() && self.inside.contains(&k))
        });
        if !tests {
            *self.asks.borrow_mut() = asked;
        }
        if !lanes.is_empty() && self.uniform.contains_key(&k) {
            let mut marks = vec![0u8; xs.len()];
            for (&a, &d) in lanes.iter().zip(&own) {
                marks[a] = if d { CALL_LANES_APART } else { CALL_LANES_SAME };
            }
            if !apart && let Some(m) = marks.first_mut() {
                *m |= CALL_ALL_SAME;
            }
            self.same_calls.push((k as u32, marks));
        }
        // The pointers the uniform version takes in lanes (each lane's own at every call: `build_with`'s `kept`).
        let kept_lanes = |one: usize| lanes.iter().all(|&a| self.built[one].as_ref().is_some_and(|f| f.args[a].1 != Shape::Uniform));
        let r = match self.uniform.get(&k) {
            // Each pointer uniform here, but those it takes in lanes: the version for it.
            Some(&one) if kept_lanes(one) => {
                let r = self.call_to(one, xs, rm, rs, advance);
                result(self, one);
                r
            }
            // The version in lanes tests whether they are one itself (`function`), returning no structure.
            Some(_) if !m.is_agg() && self.inside.contains(&k) => self.call_to(k, xs, rm, rs, advance),
            Some(&one) if !lanes.is_empty() && !apart => {
                // Each pointer in lanes the same in every running lane (each lane's equal to the first's): the
                // version of the callee with them uniform, else the callee.
                let s0 = self.cur();
                let mut differ = None;
                // The version's arguments: each pointer's first lane, the one its test made.
                let mut ones = xs.to_vec();
                for &a in &lanes {
                    let first = self.scalar(xs[a]);
                    ones[a] = first;
                    let same = self.bin(Op::Eq, M::PTR, xs[a], first);
                    let same = self.mask_of(same);
                    let d = self.mask_op(O::MAndNot, s0, same);
                    differ = Some(match differ {
                        None => d,
                        Some(x) => self.mask_op(O::MOr, x, d),
                    });
                }
                let any = self.ins(O::Any, M::B, differ.expect("a pointer in lanes"), 0, 0, 0);
                self.shaped(any, Shape::Uniform);
                let var = (rm != M::VOID).then(|| self.temp(rm));
                let (each, all) = self.br(any);
                let join = self.block();
                for (blk, f, args) in [(each, k, xs), (all, one, &ones[..])] {
                    self.switch_to(blk);
                    let r = self.call_to(f, args, rm, rs, advance);
                    result(self, f);
                    if let Some(var) = var {
                        self.assign(var, r);
                    }
                    self.jump(join);
                }
                self.seal(join);
                self.switch_to(join);
                var.map_or(NONE, |var| self.read(var))
            }
            _ => {
                let r = self.call_to(k, xs, rm, rs, advance);
                result(self, k);
                r
            }
        };
        self.dest_call = None;
        if m == M::VOID {
            None
        } else if let Some(to) = to {
            Some(to)
        } else {
            Some(r)
        }
    }

    /// A call of function `f` (built) with arguments `xs`, each uniform where its parameter is; its result in the
    /// shape `f` returns (a version for uniform pointers may return one value where its lanes version does not).
    ///
    /// Where a round before found the call's arguments uniform where `f` takes lanes (`sites`), the version of `f`
    /// taking them uniform, each checked as the function is finished (`assumed`, by the call's node past `SITE`).
    fn call_to(&mut self, f: usize, xs: &[V], rm: M, rs: Shape, advance: u32) -> V {
        let base = self.built[f].as_ref().expect("a callee built before its callers");
        let base_shapes: Vec<Shape> = base.args.iter().map(|a| a.1).collect();
        let site = SITE | self.site;
        // The function (its version in lanes), whichever version the call's arguments chose: its version of one lane's.
        let fun = self.versions.get(f).map_or(f, |&k| k as usize);
        // Where at most one lane calls: the function's version of one lane (`build`'s `one_of`), its arguments their
        // values, with nothing to check.
        let one = {
            let c = self.cur();
            self.one_lane(c)
        };
        // A version for the call's shapes takes uniform every argument the version the call chose (`f`: in lanes, or
        // with its pointers uniform) does.
        let more_uniform = |g: usize| {
            let (fa, ga) = (&base.args, &self.built[g].as_ref().expect("a version built").args);
            fa.iter().zip(ga).all(|(x, y)| x.1 != Shape::Uniform || y.1 == Shape::Uniform)
        };
        // And each argument it takes uniform that `f` takes in lanes is one here, or checked so (`assumed`, a library
        // function's): a round that took every variable one asked for the version, and a kernel's call passing lanes
        // would read only the first's (`drop_parts_drop`'s `at + run + e.exclusive`).
        let fits = |g: usize, me: &Self| {
            let ga = &me.built[g].as_ref().expect("a version built").args;
            base.args.iter().zip(ga).zip(xs).all(|((x, y), &v)| y.1 != Shape::Uniform || x.1 == Shape::Uniform || one || !me.levels || me.is_uniform(v))
        };
        let (g, one_version) = match (one.then(|| self.one_of.and_then(|o| o.get(&fun))).flatten(), self.sites.get(&(self.ver, self.site, f))) {
            (Some(&g), _) if self.built.get(g).is_some_and(Option::is_some) => (g, true),
            (_, Some(&g)) if !self.refuted.contains(&site) && more_uniform(g) && fits(g, self) => (g, false),
            _ => (f, false),
        };
        let callee = self.built[g].as_ref().expect("a callee built before its callers");
        let rs = if rs == Shape::None { Shape::None } else { callee.ret.1 };
        let shapes: Vec<Shape> = callee.args.iter().map(|a| a.1).collect();
        let vals: Vec<V> = xs
            .iter()
            .zip(shapes)
            .zip(base_shapes)
            .map(|((&x, s), b)| match s {
                Shape::Uniform if !one && b != Shape::Uniform && !self.is_uniform(x) => {
                    let y = self.scalar(x);
                    self.assumed.push((site, y));
                    y
                }
                Shape::Uniform => self.scalar(x),
                _ => x,
            })
            .collect();
        // A structure's result: where it is wanted, as bytes from the callee's slot, both the first lane's (the
        // place's address one for the lanes: never woven). A version of one lane writes it at the first lane's place
        // (`ret_place`): there, the place the calling lane reads (its own, or the first's where the variable is one).
        let mut vals = vals;
        if let Some((place, size, at)) = self.dest_call {
            let mut d = self.frame_at(place * W as u32, size, true, place + 1);
            if one_version && !self.ones.contains(&(place, size)) {
                let lane = self.ins(O::Lane, M::U32, 0, 0, 0, 0);
                self.shaped(lane, Shape::Lanes);
                let u = self.scalar(lane);
                let u = self.cast(u, M::U32, M::PTR);
                let k = self.konst(M::PTR, u64::from(size));
                let by = self.bin(Op::Mul, M::PTR, u, k);
                d = self.bin(Op::Add, M::PTR, d, by);
            }
            let s = self.frame_at(at * W as u32, size, true, 0);
            let off = self.bin(Op::Sub, M::PTR, d, s);
            vals.push(off);
        }
        let (base_f, f) = (f, g);
        self.called = g;
        let at = self.extra.len() as u32;
        self.extra.extend_from_slice(&vals);
        self.extra.push(advance);
        let c = self.cur();
        let r = self.ins(O::Call, rm, f as u32, at, vals.len() as u32, c);
        self.shaped(r, rs);
        // A structure written at each running lane's place, into a variable kept once for the lanes (`ones`, read
        // at the first lane's place): the first running lane's there, which need not run.
        if let Some((place, size, _)) = self.dest_call
            && !one_version
            && !(self.full() && self.insts[self.entry as usize].op == O::AllLanes)
            && self.ones.contains(&(place, size))
        {
            let lanes = self.frame_at(place * W as u32, size, false, place + 1);
            let first = self.scalar(lanes);
            let to = self.frame_at(place * W as u32, size, true, place + 1);
            let c = self.cur();
            self.ins(O::Copy, M(size), to, first, c, 0);
        }
        self.calls.push((r, self.site, base_f, one));
        let uni: Vec<bool> = xs.iter().map(|&x| self.is_uniform(x)).collect();
        self.built_uni.push(uni);
        r
    }

    /// A call of a function whose calls are its instructions (not `noinline`): its body built here, under the
    /// lanes that call, its frame past the body the call is in, its result and its returned lanes variables of its
    /// own. Every lane that called goes on after it (a `return` leaves the callee only).
    fn inline(&mut self, n: usize, dest: Option<u32>) -> R<Option<V>> {
        let v = self.v;
        let p = v.p(n);
        let (m, temp, id) = (M(p[1]), p[2], p[3]);
        let (body, _) = self.bodies[&id];
        let bp = v.p(body);
        let (slot, ret) = (bp[3], M(bp[4]));
        let kids: Vec<usize> = v.children(n).collect();
        let mut vals = Vec::with_capacity(kids.len());
        for (a, &c) in kids.iter().enumerate() {
            let pm = M(bp[8 + 2 * a]);
            let x = self.value(c)?;
            vals.push(if pm.is_agg() { x } else { self.fit(x, pm) });
        }
        let at = self.base + self.region;
        let mut aliased = Vec::new();
        let saved = (self.base, self.region, self.rv, self.res, self.owner, self.ret_at, self.body_root, self.renamed.len(), self.ret_dest.take());
        // The variable every `return` of the body returns, at the call's `dest` (`renamed`): built there, not copied.
        // One kept per field too, its bytes kept whole (`Fields::read_whole`): its fields' record is the place's
        // while the body is built. (Kept per field alone, its `return` stores its fields at `dest`.)
        let mut split_at = None;
        if let Some(d) = dest
            && let Some((off, size)) = self.returned_var(body, bp, ret)
            && self.split.get(&(at + off, size)).is_none_or(|f| f.read_whole)
            && !self.promoted.contains_key(&(at + off, size, n))
        {
            self.renamed.push(((at + off, size), d));
            if let Some(f) = self.split.get(&(at + off, size)).cloned() {
                split_at = Some(((d, size), self.split.insert((d, size), f)));
            }
        }
        self.ret_at = dest;
        self.body_root = v.child(body, 0);
        self.base = at;
        self.region = crate::vector::region(bp[2], ret);
        self.owner = n;
        // No lane has returned from this call yet (a call in a loop is made again each time).
        self.rv = self.temp(M::VOID);
        let none = self.none();
        self.write(self.rv, none);
        self.res = if ret == M::VOID || ret.is_agg() { RESULT } else { self.temp(ret) };
        for (a, &x) in vals.iter().enumerate() {
            let (off, pm) = (bp[7 + 2 * a], M(bp[8 + 2 * a]));
            if let Some(&var) = self.promoted.get(&(at + off, pm.bytes(), n)) {
                // A parameter begins at its call: its argument in every lane (no lane's earlier value kept).
                self.var_m.entry(var).or_insert(pm);
                let vm = self.var_type(var);
                let x = self.fit(x, pm);
                let x = if vm == pm { x } else { self.cast(x, pm, vm) };
                self.write(var, x);
            } else if pm.is_agg()
                && ((!self.written.contains(&(at + off, pm.bytes(), n)) && (self.read_only.contains(&x) || self.read_lanes.contains(&x)))
                    || (self.alias_ok && !self.escaped.contains(&(at + off, pm.bytes(), n)) && self.alias_root.contains_key(&x)))
            {
                // Read only, of read-only bytes: read where they are, as by value.
                self.bytes_at.insert((at + off, pm.bytes()), x);
                aliased.push((at + off, pm.bytes()));
            } else {
                // Written at its call alone (nothing at its place written otherwise): read by the call's body, under
                // the call's lanes, as a call's result is (`Func::temps`).
                let key = (at + off, pm.bytes());
                if !self.result_temps.contains(&key) && !self.written.iter().any(|&(o, s, _)| (o, s) == key) {
                    self.result_temps.push(key);
                }
                let to = self.frame_var(at + off, 0, pm.bytes());
                let c = self.cur();
                if pm.is_agg() {
                    let mut i = Inst::new(O::Copy, M(pm.bytes()), to, x, c, 0);
                    i.shape = Shape::None;
                    self.push(i);
                } else {
                    self.ins(O::Store, pm, to, x, c, 0);
                }
            }
        }
        let lanes = self.cur();
        // Its body's `break`s and `continue`s are its own loops'.
        self.loops.push(None);
        let r = self.stmt(v.child(body, 0));
        self.loops.pop();
        r?;
        for key in aliased {
            self.bytes_at.remove(&key);
        }
        self.set_cur(lanes);
        let res = self.res;
        let r = if m == M::VOID {
            None
        } else if let Some(d) = dest {
            Some(self.frame_var(d, 0, m.bytes()))
        } else if m.is_agg() {
            let from = self.frame_var(at + slot, 0, m.bytes());
            let to = self.frame_var(saved.0 + temp, 0, m.bytes());
            let c = self.cur();
            self.ins(O::Copy, M(m.bytes()), to, from, c, 0);
            Some(to)
        } else {
            Some(self.read(res))
        };
        let renamed;
        (self.base, self.region, self.rv, self.res, self.owner, self.ret_at, self.body_root, renamed, self.ret_dest) = saved;
        self.renamed.truncate(renamed);
        if let Some((key, before)) = split_at {
            match before {
                Some(f) => self.split.insert(key, f),
                None => self.split.remove(&key),
            };
        }
        Ok(r)
    }

    /// Where the body being built writes its structure result of `size` bytes: an inlined call's variable (`ret_at`),
    /// the place its caller wants it (`ret_dest`, bytes past its slot: a frame address of no variable, never woven),
    /// else its slot.
    fn ret_place(&mut self, slot: u32, size: u32) -> V {
        if let Some(d) = self.ret_at {
            return self.frame_var(d, 0, size);
        }
        match self.ret_dest {
            // A version of one lane keeps its variables once, at the first lane's place: its result too.
            Some(a) => {
                let one = self.one_entry;
                let s = self.frame_at((self.base + slot) * W as u32, size, one, 0);
                self.bin(Op::Add, M::PTR, a, s)
            }
            None => self.frame_var(self.base + slot, 0, size),
        }
    }

    /// Variable `off` (a `Local`'s, of `size` bytes) of the body being built: its place in the frame (`renamed`).
    fn place(&self, off: u32, size: u32) -> u32 {
        let o = off + self.base;
        self.renamed.iter().rev().find(|&&(k, _)| k == (o, size)).map_or(o, |&(_, to)| to)
    }

    /// Whether copy `dst` of call `src`'s structure result (`bytes` bytes) may have the call write it in place: the
    /// call inlined, `dst` a whole variable whose bytes nothing reads while the call runs (its address not taken in
    /// the body being built, and the call's arguments read only scalars of it, before its body). Its place, if so.
    fn in_place(&self, dst: usize, src: usize, bytes: u32) -> Option<u32> {
        let v = self.v;
        if v.kind(src) != Kind::Call || M(v.w(src, 1)).bytes() != bytes || !M(v.w(src, 1)).is_agg() || !self.bodies.contains_key(&v.w(src, 3)) {
            return None;
        }
        let (o, size, inner) = self.direct(dst)?;
        // A structure kept per field has its bytes written only where it is read whole (`Fields::read_whole`).
        if inner != 0 || size != bytes || v.kind(dst) != Kind::Local || self.split.get(&(o, size)).is_some_and(|f| !f.read_whole) || self.promoted.contains_key(&(o, size, self.owner)) {
            return None;
        }
        let raw = (v.w(dst, 0) + self.base, size);
        let (r0, r1) = (self.body_root, self.body_root + v.size(self.body_root));
        let (c0, c1) = (src, src + v.size(src));
        for j in r0..r1 {
            if v.kind(j) != Kind::Local {
                continue;
            }
            let (jo, js) = (v.w(j, 0) + self.base, v.w(j, 1));
            if jo >= raw.0 + raw.1 || raw.0 >= jo + js {
                continue;
            }
            if !self.only_through(j, c0 <= j && j < c1) {
                return None;
            }
        }
        Some(o)
    }

    /// Whether `Local` node `i`, plus offsets, is only loaded from, stored to, copied or returned (its address taken
    /// for nothing else); in a call's arguments (`args`), only a scalar loaded from it.
    fn only_through(&self, i: usize, args: bool) -> bool {
        let v = self.v;
        let mut t = i;
        loop {
            let Some(par) = (0..t).rev().find(|&j| j + v.size(j) > t) else { return false };
            let first = v.child(par, 0) == t;
            match v.kind(par) {
                Kind::Bin if matches!(Op::of(v.w(par, 0)), Op::Add | Op::Sub) && M(v.w(par, 1)) == M::PTR && first => t = par,
                Kind::Load => return first && !(args && M(v.w(par, 0)).is_agg()),
                _ if args => return false,
                Kind::Store | Kind::Update | Kind::Zero => return first,
                Kind::Copy | Kind::Return => return true,
                // A structure passed by value: read (in place, or copied at the call).
                Kind::Call => {
                    let a = v.children(par).position(|c| c == t);
                    let body = self.bodies.get(&v.w(par, 3)).map(|&(b, _)| b);
                    return a.zip(body).is_some_and(|(a, b)| M(v.w(b, 8 + 2 * a)).is_agg());
                }
                _ => return false,
            }
        }
    }

    /// The variable (offset in its body's frame, and size) every `return` of inlined `body` returns whole, if one
    /// does, and it is not a parameter.
    fn returned_var(&self, body: usize, bp: &[u32], ret: M) -> Option<(u32, u32)> {
        let v = self.v;
        if !ret.is_agg() {
            return None;
        }
        let mut var = None;
        for j in body..body + v.size(body) {
            if v.kind(j) != Kind::Return || v.w(j, 0) == 0 {
                continue;
            }
            let c0 = v.child(j, 0);
            let a = if v.kind(c0) == Kind::Load { v.child(c0, 0) } else { c0 };
            if v.kind(a) != Kind::Local || v.w(a, 2) != 0 || v.w(a, 1) != ret.bytes() {
                return None;
            }
            let k = (v.w(a, 0), v.w(a, 1));
            if var.is_some_and(|x| x != k) {
                return None;
            }
            var = Some(k);
        }
        let params = bp[6] as usize;
        var.filter(|&(o, _)| (0..params).all(|a| bp[7 + 2 * a] != o))
    }

    // The function, finished: values renumbered in block order, the phis' operands its jumps' arguments, shapes to
    // their fixed point, and the simplifications (a select under the entry's lanes, a first lane of a uniform).

    /// Replaces every cycle of live phis whose only external input is one value (or none) with that value.
    fn collapse_phi_sccs(&mut self) -> bool {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Val {
            Top,
            One(V),
            Many,
        }
        let ps: Vec<V> = self.phis.keys().copied().filter(|&p| !self.is_repl(p)).collect();
        if ps.is_empty() {
            return false;
        }
        let mut idx = vec![u32::MAX; self.insts.len()];
        for (k, &p) in ps.iter().enumerate() {
            idx[p as usize] = k as u32;
        }
        let mut val = vec![Val::Top; ps.len()];
        loop {
            let mut changed = false;
            for (k, &p) in ps.iter().enumerate() {
                if val[k] == Val::Many {
                    continue;
                }
                let mut cur = val[k];
                for &o in &self.phis[&p].ops {
                    let o = self.resolve(o);
                    if o == p {
                        continue;
                    }
                    let oi = idx[o as usize];
                    let ov = if oi != u32::MAX { val[oi as usize] } else { Val::One(o) };
                    cur = match (cur, ov) {
                        (Val::Top, v) | (v, Val::Top) => v,
                        (Val::One(a), Val::One(b)) if a == b => Val::One(a),
                        _ => Val::Many,
                    };
                    if cur == Val::Many {
                        break;
                    }
                }
                if cur != val[k] {
                    val[k] = cur;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut any = false;
        for (k, &p) in ps.iter().enumerate() {
            match val[k] {
                Val::One(v) if v != p => {
                    self.repl[p as usize] = v;
                    any = true;
                }
                Val::Top => {
                    let m = self.insts[p as usize].m;
                    let var = self.phis[&p].var;
                    let v = if self.is_mask_var(var) { self.none() } else { self.undef(m) };
                    self.repl[p as usize] = v;
                    any = true;
                }
                _ => {}
            }
        }
        any
    }

    fn finish(mut self, k: u32, name: String, region: u32, args: Vec<(M, Shape)>, ret: M) -> R<Func> {
        let made = self.insts.len();
        // Collapse cycles of phis with one external input before resolving.
        self.collapse_phi_sccs();
        // Every phi resolved.
        let live_phis: Vec<V> = self.phis.keys().copied().filter(|&p| !self.is_repl(p)).collect();
        for p in &live_phis {
            let ops: Vec<V> = self.phis[p].ops.iter().map(|&o| self.resolve(o)).collect();
            self.phis.get_mut(p).expect("a phi").ops = ops;
        }
        // Each instruction's operands resolved.
        let resolve_all = |s: &mut Self| {
            for i in 0..s.insts.len() {
                if s.is_repl(i as V) {
                    continue;
                }
                let mut inst = s.insts[i];
                for u in inst.uses_mut() {
                    *u = s.resolve(*u);
                }
                s.insts[i] = inst;
            }
        };
        resolve_all(&mut self);
        let calls: Vec<V> = (0..self.insts.len() as V).filter(|&x| !self.is_repl(x) && self.insts[x as usize].op == O::Call).collect();
        for c in calls {
            let i = self.insts[c as usize];
            for e in i.b..i.b + i.c {
                let x = self.extra[e as usize];
                self.extra[e as usize] = self.resolve(x);
            }
        }
        // Simplified: a mask with none or of one mask twice; a select under the entry's lanes is its new value, under
        // none its old, of a value never set its new; then the phis made trivial by that. Shapes are found after, from none (a parameter is lanes only if an
        // operand is), and a first lane of a value then uniform is it.
        loop {
            let mut changed = false;
            for x in 0..self.insts.len() as V {
                if self.is_repl(x) {
                    continue;
                }
                let i = self.insts[x as usize];
                // A select of a select under the same mask reads past it: `m ? (m ? a : b) : c` is `m ? a : c`, and
                // `m ? a : (m ? b : c)` is `m ? a : c` (a value assigned in the lanes that run, then another
                // variable set to it there: one select each, not a chain).
                if i.op == O::Select {
                    let m = self.resolve(i.a);
                    let (b, c) = (self.resolve(i.b), self.resolve(i.c));
                    let (ib, ic) = (self.insts[b as usize], self.insts[c as usize]);
                    if b != x && ib.op == O::Select && self.resolve(ib.a) == m {
                        self.insts[x as usize].b = ib.b;
                        changed = true;
                        continue;
                    }
                    if c != x && ic.op == O::Select && self.resolve(ic.a) == m {
                        self.insts[x as usize].c = ic.c;
                        changed = true;
                        continue;
                    }
                }
                let no = |u: V| self.insts[u as usize].op == O::NoLanes;
                let to = match i.op {
                    // Masks with none, or of one mask twice (a loop's exits, found none once its phis are).
                    O::MAnd | O::MAndNot if no(i.a) => Some(i.a),
                    O::MAnd if no(i.b) => Some(i.b),
                    O::MOr | O::MAndNot if no(i.b) => Some(i.a),
                    O::MOr if no(i.a) => Some(i.b),
                    O::MAnd | O::MOr if i.a == i.b => Some(i.a),
                    // Lanes taken out twice: `(a & !b) & !b` is `a & !b` (the lanes that returned, out of a mask
                    // already without them: a loop's lanes after an early return).
                    O::MAndNot if { let a = self.insts[self.resolve(i.a) as usize]; a.op == O::MAndNot && self.resolve(a.b) == self.resolve(i.b) } => Some(i.a),
                    O::Select if i.a == self.entry => Some(i.b),
                    // Under the lanes that had the variable at its declaration (a loop's counter, declared and
                    // stepped where the same lanes run): no lane that has it keeps its old value.
                    O::Select if self.scoped.get(&x).is_some_and(|&d| self.resolve(d) == self.resolve(i.a)) => Some(i.b),
                    O::Select if self.insts[i.a as usize].op == O::NoLanes => Some(i.c),
                    O::Select if i.b == i.c => Some(i.b),
                    O::Select if self.insts[i.c as usize].op == O::Undef => Some(i.b),
                    _ => None,
                };
                if let Some(y) = to {
                    let y = self.resolve(y);
                    if y != x {
                        self.repl[x as usize] = y;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
            resolve_all(&mut self);
            let ps: Vec<V> = self.phis.keys().copied().filter(|&p| !self.is_repl(p)).collect();
            for p in ps {
                if self.is_repl(p) {
                    continue;
                }
                let ops: Vec<V> = self.phis[&p].ops.iter().map(|&o| self.resolve(o)).collect();
                self.phis.get_mut(&p).expect("a phi").ops = ops;
                self.try_trivial(p);
            }
            self.collapse_phi_sccs();
            resolve_all(&mut self);
        }
        let ps: Vec<V> = self.phis.keys().copied().filter(|&p| !self.is_repl(p)).collect();
        for p in &ps {
            let ops: Vec<V> = self.phis[p].ops.iter().map(|&o| self.resolve(o)).collect();
            self.phis.get_mut(p).expect("a phi").ops = ops;
        }
        for &p in &ps {
            let mask = self.is_mask_var(self.phis[&p].var);
            self.insts[p as usize].shape = if mask { Shape::Mask } else { Shape::Uniform };
        }
        // A mask whole for the running lanes (`whole`): each of them or none, as the entry's and a uniform truth's are,
        // and the masks made of them. A select by one of uniform values is uniform (a lane that does not run reads
        // none of it): the values a `break` or `continue` leaves under a uniform condition are its lanes' one value.
        let mut whole = vec![true; self.insts.len()];
        for x in 0..self.insts.len() {
            if self.insts[x].op == O::Select && self.insts[x].shape == Shape::Lanes && !self.is_repl(x as V) {
                self.insts[x].shape = Shape::Uniform;
            }
        }
        loop {
            let mut more = false;
            for x in 0..self.insts.len() {
                if self.is_repl(x as V) {
                    continue;
                }
                let i = self.insts[x];
                let lanes = |u: V| self.insts[u as usize].shape == Shape::Lanes;
                let pick = |b: bool| if b { Shape::Lanes } else { Shape::Uniform };
                if i.shape == Shape::Mask {
                    let w = match i.op {
                        O::Entry | O::AllLanes | O::NoLanes => true,
                        O::MaskOf => !lanes(i.a),
                        O::MAnd | O::MOr | O::MAndNot => whole[i.a as usize] && whole[i.b as usize],
                        O::Param => self.phis[&(x as V)].ops.iter().all(|&u| whole[u as usize]),
                        _ => false,
                    };
                    if w != whole[x] {
                        whole[x] = w;
                        more = true;
                    }
                }
                let s = match i.op {
                    O::Param if i.shape == Shape::Mask => Shape::Mask,
                    O::Param => pick(self.phis[&(x as V)].ops.iter().any(|&u| lanes(u))),
                    O::Bin | O::Cast | O::Un | O::LaneOp => pick(i.uses().any(lanes)),
                    O::Load => pick(lanes(i.a)),
                    O::Select if i.shape != Shape::Mask => {
                        let by = &self.insts[i.a as usize];
                        pick(lanes(i.b) || lanes(i.c) || by.shape == Shape::Lanes || (by.shape == Shape::Mask && !whole[i.a as usize]))
                    }
                    _ => i.shape,
                };
                if s != i.shape {
                    self.insts[x].shape = s;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        for x in 0..self.insts.len() as V {
            let i = self.insts[x as usize];
            if i.op == O::First && !self.is_repl(x) && self.insts[self.resolve(i.a) as usize].shape == Shape::Uniform {
                let y = self.resolve(i.a);
                self.repl[x as usize] = y;
            }
        }
        resolve_all(&mut self);
        for &p in &ps {
            let ops: Vec<V> = self.phis[&p].ops.iter().map(|&o| self.resolve(o)).collect();
            self.phis.get_mut(&p).expect("a phi").ops = ops;
        }
        // Each condition taken as agreed (`assumed`): its first lane's value made the value (`First` of a uniform
        // value is it), else it differs among the lanes, and the function is built again with it in lanes.
        let mut refuted: Vec<usize> = self.assumed.iter().filter(|&&(_, y)| self.insts[self.resolve(y) as usize].op == O::First).map(|&(n, _)| n).collect();
        refuted.extend(self.loop_refuted.iter().copied());
        // A loop taken as running its lanes together that did not: its lanes not whole at its back edge, or a
        // variable it writes in lanes there.
        for &(n, first, back) in &self.opt_loops {
            let lanes = !whole[self.resolve(back) as usize]
                || self.opt_params.iter().any(|&(p, b)| b == first && self.insts[self.resolve(p) as usize].shape == Shape::Lanes);
            if lanes {
                refuted.push(n);
            }
        }
        if !refuted.is_empty() {
            if let Some(lost) = self.lost_wants {
                let mut lost = lost.borrow_mut();
                for (&(x, node, base, one), uni) in self.calls.iter().zip(&self.built_uni) {
                    let i = self.insts[x as usize];
                    let callee = self.built[i.a as usize].as_ref().expect("a callee built");
                    if one {
                        continue;
                    }
                    let mut want: Vec<bool> = callee.args.iter().zip(uni).map(|(&(m, s), &u)| s == Shape::Uniform || (!m.is_agg() && u)).collect();
                    if self.uniform.contains_key(&(i.a as usize)) && self.inside.contains(&(i.a as usize)) && !want.iter().all(|&w| w) {
                        continue;
                    }
                    if !want.iter().zip(&callee.args).any(|(&w, a)| w && a.1 != Shape::Uniform) {
                        continue;
                    }
                    let n = want.len();
                    want.extend(std::iter::repeat_n(false, n + 1));
                    lost.push((node as u32, base as u32, want));
                }
            }
            refuted.sort_unstable();
            refuted.dedup();
            let list: Vec<String> = refuted.iter().map(|n| n.to_string()).collect();
            return Err(Error(format!("{NOT_AGREED} {}", list.join(","))));
        }
        // Each call's arguments uniform where its callee takes lanes (`Func::wants`), and past them whether at most one
        // lane makes it.
        let mut wants = Vec::new();
        for &(x, node, base, one) in &self.calls {
            let i = self.insts[x as usize];
            let callee = self.built[i.a as usize].as_ref().expect("a callee built");
            // Its source's arguments (not where its structure result is wanted: `Func::dest`).
            let args = &self.extra[i.b as usize..][..i.c as usize - usize::from(callee.dest)];
            // Where one lane calls, each argument its value (`call_to`).
            let mut want: Vec<bool> = callee.args.iter().zip(args).map(|(&(m, s), &y)| one || s == Shape::Uniform || (!m.is_agg() && self.insts[self.resolve(y) as usize].shape == Shape::Uniform)).collect();
            // A version in lanes that tests whether they are one itself (`function`) keeps its test, but where one lane
            // calls it, or where every argument is uniform (one version of it for all such calls: its result one).
            if !one && self.uniform.contains_key(&(i.a as usize)) && self.inside.contains(&(i.a as usize)) && !want.iter().all(|&w| w) {
                continue;
            }
            let lanes_wanted = want.iter().zip(&callee.args).any(|(&w, a)| w && a.1 != Shape::Uniform);
            want.push(one);
            // Each argument whether it is each lane's own (`distinct`), as a kernel's lane index in the group is, or a
            // frame variable's address in lanes: asked by the callee (`asks`), answered by any caller.
            let mut own = false;
            // Asked of the function's version in lanes: the same every round, whichever version the call made (but
            // where that version is the one being built, calling its uniform-pointer one: that one's).
            let fun = self.versions.get(base).map_or(base, |&k| k as usize);
            let asks = &self.built[fun].as_ref().unwrap_or(callee).asks;
            for (a, &y) in args.iter().enumerate() {
                let d = asks.get(a).copied().unwrap_or(false) && self.distinct(y, &mut ONE_LANE_STEPS.clone());
                own |= d;
                want.push(d);
            }
            if one || own || lanes_wanted {
                wants.push((node as u32, base as u32, want));
            }
        }
        // Renumber: reachable blocks in order, their parameters and instructions; dead values (no effect, no use)
        // dropped.
        let nb = self.blocks.len();
        let mut reach = vec![false; nb];
        let mut stack = vec![0u32];
        while let Some(b) = stack.pop() {
            if reach[b as usize] {
                continue;
            }
            reach[b as usize] = true;
            let t = *self.blocks[b as usize].insts.last().ok_or_else(|| Error(format!("block {b} has no terminator")))?;
            let i = self.insts[t as usize];
            let succ: Vec<u32> = match i.op {
                O::Jump => vec![i.a],
                O::Br => vec![i.b, i.c],
                O::Switch => {
                    let mut s: Vec<u32> = self.extra[i.b as usize..][..3 * i.c as usize].chunks(3).map(|t| t[2]).collect();
                    s.push(self.extra[(i.b + 3 * i.c) as usize]);
                    s
                }
                _ => vec![],
            };
            stack.extend(succ);
        }
        // Uses, to drop the dead: an instruction with no effect and no use.
        let pure = |op: O| matches!(op, O::Const | O::Arg | O::Entry | O::NoLanes | O::Undef | O::Param | O::Bin | O::Un | O::Cast | O::Select | O::First | O::LanesAllEqual | O::MaskOf | O::MAnd | O::MOr | O::MAndNot | O::Any | O::Global | O::Shared | O::FrameAddr | O::Lid | O::Gid | O::Lane | O::GroupInfo | O::LaneOp | O::Load);
        let mut used = vec![false; self.insts.len()];
        let mut work: Vec<V> = Vec::new();
        for (blk, _) in self.blocks.iter().zip(&reach).filter(|(_, r)| **r) {
            for &x in &blk.insts {
                if self.is_repl(x) {
                    continue;
                }
                if !pure(self.insts[x as usize].op) {
                    work.push(x);
                }
            }
        }
        while let Some(x) = work.pop() {
            if used[x as usize] {
                continue;
            }
            used[x as usize] = true;
            let i = self.insts[x as usize];
            for u in i.uses() {
                work.push(self.resolve(u));
            }
            if i.op == O::Call {
                for e in i.b..i.b + i.c {
                    work.push(self.resolve(self.extra[e as usize]));
                }
            }
            if i.op == O::Param && let Some(ph) = self.phis.get(&x) {
                for &o in &ph.ops {
                    work.push(self.resolve(o));
                }
            }
            // A jump uses its target's live parameters' operands: added below as they are found live.
        }
        // Parameters live only through a jump to their block are used (above, by `Param`'s operands, once a use of
        // the parameter is found).
        let mut num = vec![NONE; self.insts.len()];
        let mut insts = Vec::new();
        let mut blocks = Vec::new();
        let mut bnum = vec![u32::MAX; nb];
        for b in 0..nb {
            if reach[b] {
                bnum[b] = blocks.len() as u32;
                blocks.push(Block::default());
            }
        }
        // Each block's live parameters, in order: kept as its params.
        let mut kept_params: Vec<Vec<V>> = vec![Vec::new(); nb];
        for b in 0..nb {
            if !reach[b] {
                continue;
            }
            let nbk = bnum[b] as usize;
            for &p in &self.blocks[b].params {
                if self.is_repl(p) || !used[p as usize] {
                    continue;
                }
                num[p as usize] = insts.len() as V;
                let mut i = self.insts[p as usize];
                i.a = blocks[nbk].params.len() as u32;
                insts.push(i);
                blocks[nbk].params.push(num[p as usize]);
                kept_params[b].push(p);
            }
        }
        // The extra words, rebuilt: jumps' arguments (their targets' kept parameters' operands), calls', labels.
        let mut extra = Vec::new();
        for b in 0..nb {
            if !reach[b] {
                continue;
            }
            let nbk = bnum[b] as usize;
            for &x in &self.blocks[b].insts {
                if self.is_repl(x) {
                    continue;
                }
                let i = self.insts[x as usize];
                if !(used[x as usize] || i.op.terminates()) {
                    continue;
                }
                num[x as usize] = insts.len() as V;
                insts.push(i);
                blocks[nbk].insts.push(num[x as usize]);
            }
        }
        // Operands renumbered (every operand is defined in a block reached, before its use in the order or as a
        // parameter: checked by `verify`).
        let map = |s: &Self, num: &[V], x: V| -> V {
            if x == NONE {
                return NONE;
            }
            num[s.resolve(x) as usize]
        };
        for b in 0..nb {
            if !reach[b] {
                continue;
            }
            let nbk = bnum[b] as usize;
            let list = blocks[nbk].insts.clone();
            for &y in &list {
                let mut i = insts[y as usize];
                for u in i.uses_mut() {
                    *u = map(&self, &num, *u);
                }
                match i.op {
                    O::Jump => {
                        let to = i.a as usize;
                        let pred_index = self.preds[to].iter().position(|&q| q == b as u32).expect("a jump's block among its target's predecessors");
                        let at = extra.len() as u32;
                        for &p in &kept_params[to] {
                            let o = self.phis[&p].ops[pred_index];
                            extra.push(map(&self, &num, o));
                        }
                        i.b = at;
                        i.c = kept_params[to].len() as u32;
                        i.a = bnum[to];
                    }
                    O::Br => {
                        i.b = bnum[i.b as usize];
                        i.c = bnum[i.c as usize];
                    }
                    O::Switch => {
                        let at = extra.len() as u32;
                        for t in self.extra[i.b as usize..][..3 * i.c as usize].chunks(3) {
                            extra.extend_from_slice(&[t[0], t[1], bnum[t[2] as usize]]);
                        }
                        extra.push(bnum[self.extra[(i.b + 3 * i.c) as usize] as usize]);
                        i.b = at;
                    }
                    O::Call => {
                        let at = extra.len() as u32;
                        for e in i.b..i.b + i.c {
                            extra.push(map(&self, &num, self.extra[e as usize]));
                        }
                        extra.push(self.extra[(i.b + i.c) as usize]);
                        i.b = at;
                    }
                    _ => {}
                }
                insts[y as usize] = i;
            }
        }
        let ret_shape = if ret == M::VOID || ret.is_agg() {
            Shape::None
        } else {
            blocks.iter().filter_map(|b| b.insts.last()).map(|&t| insts[t as usize]).filter(|i| i.op == O::Ret && i.a != NONE).map(|i| insts[i.a as usize].shape).max().unwrap_or(Shape::Uniform)
        };
        let asks = self.asks.take();
        let same_calls = std::mem::take(&mut self.same_calls);
        let gone: Vec<V> = self.gone.iter().map(|&x| map(&self, &num, x)).filter(|&y| y != NONE).collect();
        let func = Func { body: k, tape_body: 0, name, region, args, ret: (if ret.is_agg() { M::VOID } else { ret }, ret_shape), insts, blocks, extra, cross: false, made, arg_written: Vec::new(), ret_from: None, ret_one: false, dest: self.ret_dest.is_some(), wants, asks, same_calls, gone, temps: std::mem::take(&mut self.result_temps), slot: None };
        if !self.pending.is_empty() {
            // Each source read in place whose buffer was not known as it was built: one kernel buffer's, or none is.
            let r = roots_of(&func);
            for x in self.pending.iter().copied() {
                let y = map(&self, &num, x);
                let Some(ro) = r.get(y as usize) else { continue };
                if ro.unknown || ro.args.count_ones() != 1 {
                    return Err(Error(NOT_ALIASED.to_string()));
                }
                self.aliased.borrow_mut().insert(ro.args.trailing_zeros());
            }
        }
        Ok(func)
    }
}

/// Node `n`'s value if it is a constant (as the code tape's).
fn constant(v: &View, n: usize) -> Option<u64> {
    match v.kind(n) {
        Kind::Const => Some(u64::from(v.w(n, 1)) | u64::from(v.w(n, 2)) << 32),
        Kind::Cast => constant(v, n + 1),
        Kind::Bin => {
            let (x, y) = (constant(v, v.child(n, 0))?, constant(v, v.child(n, 1))?);
            match Op::of(v.w(n, 0)) {
                Op::Add => Some(x.wrapping_add(y)),
                Op::Sub => Some(x.wrapping_sub(y)),
                Op::Mul => Some(x.wrapping_mul(y)),
                Op::Shl => Some(x << (y & 63)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A function's SSA checked: each block ends in its one terminator; each operand is defined before its use, in a
/// block that dominates the use's (a parameter at its block's start); each jump passes its target's parameters; a
/// branch's and a switch's targets have no parameters and one predecessor.
pub fn verify(f: &Func) -> Result<(), String> {
    let nb = f.blocks.len();
    let mut block_of = vec![u32::MAX; f.insts.len()];
    let mut pos = vec![0usize; f.insts.len()];
    for (b, blk) in f.blocks.iter().enumerate() {
        for (k, &p) in blk.params.iter().enumerate() {
            block_of[p as usize] = b as u32;
            pos[p as usize] = 0;
            if f.inst(p).op != O::Param || f.inst(p).a != k as u32 {
                return Err(format!("block {b}'s parameter {k} is not its"));
            }
        }
        if blk.insts.is_empty() {
            return Err(format!("block {b} is empty"));
        }
        for (k, &x) in blk.insts.iter().enumerate() {
            block_of[x as usize] = b as u32;
            pos[x as usize] = k + 1;
            let last = k + 1 == blk.insts.len();
            if f.inst(x).op.terminates() != last {
                return Err(format!("block {b}: {:?} at {k} of {}", f.inst(x).op, blk.insts.len()));
            }
        }
    }
    // Predecessors, and dominators (the iterative algorithm, blocks in order: the entry first).
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in f.succs(b) {
            if s as usize >= nb {
                return Err(format!("block {b} jumps to block {s}, past the {nb}"));
            }
            preds[s as usize].push(b);
        }
    }
    for b in 0..nb {
        let t = f.inst(*f.blocks[b].insts.last().expect("a terminator"));
        match t.op {
            O::Jump => {
                if t.c as usize != f.blocks[t.a as usize].params.len() {
                    return Err(format!("block {b} passes {} arguments to block {}'s {} parameters", t.c, t.a, f.blocks[t.a as usize].params.len()));
                }
            }
            O::Br | O::Switch => {
                for s in f.succs(b) {
                    if !f.blocks[s as usize].params.is_empty() || preds[s as usize].len() != 1 {
                        return Err(format!("block {b} branches to block {s}, which has parameters or other predecessors"));
                    }
                }
            }
            _ => {}
        }
    }
    let idom = idoms(f);
    let dominates = |a: usize, mut b: usize| {
        loop {
            if a == b {
                return true;
            }
            if b == 0 || idom[b] == usize::MAX {
                return false;
            }
            b = idom[b];
        }
    };
    let check = |user: V, x: V, ub: usize| -> Result<(), String> {
        if x as usize >= f.insts.len() {
            return Err(format!("value {user} uses {x}, past the {}", f.insts.len()));
        }
        let db = block_of[x as usize] as usize;
        if db == u32::MAX as usize {
            return Err(format!("value {user} uses {x}, in no block"));
        }
        if db == ub {
            if pos[x as usize] >= pos[user as usize] {
                return Err(format!("value {user} uses {x}, defined after it in block {ub}"));
            }
        } else if !dominates(db, ub) {
            return Err(format!("value {user} (block {ub}) uses {x} (block {db}), which does not dominate it"));
        }
        Ok(())
    };
    for b in 0..nb {
        for &x in &f.blocks[b].insts {
            let i = f.inst(x);
            for u in i.uses() {
                check(x, u, b)?;
            }
            if matches!(i.op, O::Jump | O::Call) {
                for &u in f.args_of(i) {
                    check(x, u, b)?;
                }
            }
        }
    }
    Ok(())
}

/// Whether each block of function `f` of `ssa` has an operation that reads the SIMD group's lanes as a whole: a
/// cross-lane one, a uniform atomic (made once for the group), a call of a function that has one.
pub fn cross_blocks(ssa: &Ssa, f: &Func) -> Vec<bool> {
    f.blocks
        .iter()
        .map(|blk| {
            blk.insts.iter().any(|&x| {
                let i = f.inst(x);
                i.op.cross_lane() || (i.op == O::Atomic && i.shape == Shape::Uniform) || (i.op == O::Call && ssa.funcs[i.a as usize].cross)
            })
        })
        .collect()
}

/// Whether each block's branch (`Br`, `Switch`) must be the SIMD group's decision where its lanes run as chunks of
/// their own (decision 0567, step 3): whether what it branches to reaches an operation of the group's lanes as a
/// whole (`cross_blocks`) before the blocks join again (its immediate post-dominator), so every chunk meets the
/// group's operations in one order. A block with no such branch is false, and so is one whose decision every chunk
/// makes alike (`chunk_alike`): it needs no exchange.
pub fn group_decisions(ssa: &Ssa, f: &Func) -> Vec<bool> {
    let nb = f.blocks.len();
    let cross = cross_blocks(ssa, f);
    let alike = chunk_alike(f, f.body == 0);
    let succs: Vec<Vec<u32>> = (0..nb).map(|b| f.succs(b)).collect();
    let ipdom = post_dominators(&succs);
    // Iterate with `regions` to a fixpoint: a branch whose arms reach different region exits (a
    // `resume` join block vs `Ret`/`Halt` or another `resume` join) must also be decided once for
    // the SIMD group so chunks never leave the region to different targets (`FAIL_PLACES`).
    let mut dec = vec![false; nb];
    let mut resume = vec![false; nb];
    loop {
        let mut changed = false;
        for b in 0..nb {
            if dec[b] {
                continue;
            }
            let t = f.inst(*f.blocks[b].insts.last().expect("a terminator"));
            if !matches!(t.op, O::Br | O::Switch) || alike[t.a as usize] {
                continue;
            }
            let stop = ipdom[b];
            let mut seen = vec![false; nb];
            let mut stack: Vec<usize> = succs[b].iter().map(|&s| s as usize).collect();
            let mut needs = false;
            while let Some(x) = stack.pop() {
                if Some(x) == stop || seen[x] {
                    continue;
                }
                seen[x] = true;
                if cross[x] || resume[x] {
                    needs = true;
                    break;
                }
                stack.extend(succs[x].iter().map(|&s| s as usize));
            }
            if needs {
                dec[b] = true;
                changed = true;
            }
        }
        let (_, next_resume) = regions(f, &dec);
        if !changed && next_resume == resume {
            return dec;
        }
        resume = next_resume;
    }
}

/// Whether each value of function `f` is the same in every chunk of a SIMD group (decision 0567, step 3) by how it
/// is made, whatever lanes each chunk runs: a constant, an address of constant or threadgroup memory, the group's
/// sizes and id, the kernel's arguments (`kernel`), a uniform operation of such values, and a uniform load from such an
/// address that nothing the function does before it can have written (no store, copy, clear, atomic, call, barrier or
/// poll on a path from the entry to it): every chunk reads the same bytes. A block's parameter is not.
pub fn chunk_alike(f: &Func, kernel: bool) -> Vec<bool> {
    let writes = |op: O| matches!(op, O::Store | O::Copy | O::Zero | O::Atomic | O::Call | O::Bar | O::Yield | O::SgBar | O::MatrixGemm | O::MatrixSgMma);
    let nb = f.blocks.len();
    // The blocks a write can precede: those a writing block reaches.
    let mut after = vec![false; nb];
    let mut stack: Vec<usize> = (0..nb).filter(|&b| f.blocks[b].insts.iter().any(|&x| writes(f.inst(x).op))).flat_map(|b| f.succs(b)).map(|s| s as usize).collect();
    while let Some(b) = stack.pop() {
        if !after[b] {
            after[b] = true;
            stack.extend(f.succs(b).into_iter().map(|s| s as usize));
        }
    }
    // The loads a write can precede: in such a block, or after a write in their own.
    let mut late = vec![false; f.insts.len()];
    for (b, blk) in f.blocks.iter().enumerate() {
        let mut wrote = after[b];
        for &x in &blk.insts {
            late[x as usize] = wrote;
            wrote |= writes(f.inst(x).op);
        }
    }
    let mut alike = vec![false; f.insts.len()];
    loop {
        let mut changed = false;
        for x in 0..f.insts.len() {
            let i = &f.insts[x];
            if alike[x] || i.shape != Shape::Uniform {
                continue;
            }
            let a = |v: V| v != NONE && alike[v as usize];
            let yes = match i.op {
                O::Const | O::Global | O::Shared => true,
                O::Arg => kernel,
                O::GroupInfo | O::Un | O::Cast => a(i.a),
                O::Bin => a(i.a) && a(i.b),
                O::Select => a(i.a) && a(i.b) && a(i.c),
                O::LaneOp => a(i.a) && (i.b == NONE || a(i.b)) && (i.d == NONE || a(i.d)),
                O::Load => a(i.a) && !late[x],
                _ => false,
            };
            if yes {
                alike[x] = true;
                changed = true;
            }
        }
        if !changed {
            return alike;
        }
    }
}

/// Each value an instruction of `f` reads: its operands (`Inst::uses`), and a jump's or a call's arguments.
pub fn reads(f: &Func, x: V) -> Vec<V> {
    let i = f.inst(x);
    let mut r: Vec<V> = i.uses().collect();
    if matches!(i.op, O::Jump | O::Call) {
        r.extend(f.args_of(i).iter().copied().filter(|&v| v != NONE));
    }
    r
}

/// The values of `f` live at the end of each block: read on a path from there before they are made again (a block's
/// parameter is made at its block's start, from its jumps' arguments, which the jump reads).
pub fn live_out(f: &Func) -> Vec<Vec<bool>> {
    let (nb, n) = (f.blocks.len(), f.insts.len());
    let mut live_in = vec![vec![false; n]; nb];
    let mut out = vec![vec![false; n]; nb];
    loop {
        let mut changed = false;
        for b in (0..nb).rev() {
            let mut o = vec![false; n];
            for s in f.succs(b) {
                for (v, &l) in live_in[s as usize].iter().enumerate() {
                    o[v] |= l;
                }
                for &p in &f.blocks[s as usize].params {
                    o[p as usize] = false;
                }
            }
            let mut l = o.clone();
            for &x in f.blocks[b].insts.iter().rev() {
                l[x as usize] = false;
                for u in reads(f, x) {
                    l[u as usize] = true;
                }
            }
            if l != live_in[b] || o != out[b] {
                (live_in[b], out[b]) = (l, o);
                changed = true;
            }
        }
        if !changed {
            return out;
        }
    }
}

/// A region of a chunked kernel's code (decision 0567, step 3; `cl`'s chunk loop) by where it starts: the kernel's
/// start, after an instruction's `n`th exchange (or barrier), at a block where different regions join.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lab {
    Start,
    Split(V, u8),
    Join(usize),
}

/// The regions instruction `x` of block `b` of a chunked kernel `f` ends (`dec` its group decisions,
/// `group_decisions`): an exchange's, a barrier's, a decision of the SIMD group's its chunks exchange; an atomic made
/// once for the SIMD group, two (its leader's turn, its result).
pub fn splits(f: &Func, dec: &[bool], b: usize, x: V) -> u8 {
    let i = f.inst(x);
    match i.op {
        O::AnyGroup | O::Bits | O::Shuffle | O::Reduce | O::Agree | O::Bar | O::Yield | O::SgBar | O::MatrixSgMma => 1,
        O::Atomic if i.shape == Shape::Uniform && atomic_once(f, x) => 2,
        O::Br | O::Switch if dec[b] => match f.inst(i.a).op {
            O::Agree | O::Const | O::AnyGroup => 0,
            _ => 1,
        },
        _ => 0,
    }
}

/// Whether atomic `x` of value `b` (its operand) leaves its word as it was: an `or`, `add`, `sub` or `xor` of 0, an
/// `and` of all ones. Its compiled form is a load.
pub fn leaves_word(f: &Func, bi: Builtin, b: V) -> bool {
    if b == NONE || f.inst(b).op != O::Const {
        return false;
    }
    let c = f.inst(b);
    let v = crate::ops::norm(c.m, u64::from(c.a) | u64::from(c.b) << 32);
    match bi {
        Builtin::AtomicOr | Builtin::AtomicAdd | Builtin::AtomicSub | Builtin::LocalAtomicAdd | Builtin::LocalAtomicSub | Builtin::AtomicXor => v == 0,
        Builtin::AtomicAnd => v == crate::ops::norm(c.m, u64::MAX),
        _ => false,
    }
}

/// Whether atomic `x`, uniform, is made once for the SIMD group by its leader's chunk (`cl`'s, two regions): not a
/// load (an atomic load, or one that leaves its word), nor an exchange or a store whose old value no one reads (a
/// store). Those are each chunk's own, and end no region; `splits` and the compiled code agree by this one test.
pub fn atomic_once(f: &Func, x: V) -> bool {
    let i = f.inst(x);
    let bi = Builtin::of(u32::from(i.sub));
    if bi == Builtin::AtomicLoad || leaves_word(f, bi, i.b) {
        return false;
    }
    let read = f.blocks.iter().any(|b| b.insts.iter().any(|&y| reads(f, y).contains(&x)));
    read || !matches!(bi, Builtin::AtomicXchg | Builtin::AtomicStore)
}

/// Each block's region at its start (none: not reached), and the blocks that start one: a block that regions of
/// different starts reach (a join after an exchange on one side, a loop's header whose body has one). Every such
/// block's predecessors jump to it (a branch's targets have one predecessor each).
pub fn regions(f: &Func, dec: &[bool]) -> (Vec<Option<Lab>>, Vec<bool>) {
    let nb = f.blocks.len();
    let order = rpo(f);
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in f.succs(b) {
            preds[s as usize].push(b);
        }
    }
    let last: Vec<Option<Lab>> = (0..nb)
        .map(|b| f.blocks[b].insts.iter().rev().find_map(|&x| match splits(f, dec, b, x) { 0 => None, n => Some(Lab::Split(x, n - 1)) }))
        .collect();
    // The labels of the region starts `resume`, from none (a label of an earlier set of starts is no label of this
    // one's: kept, a loop inside one whose header became a start saw its old label on its back edge, and became a
    // start of its own); then the first block in order whose predecessors' differ a start too, until none differ.
    let mut resume = vec![false; nb];
    loop {
        let mut lab: Vec<Option<Lab>> = vec![None; nb];
        let mut differ = None;
        for _ in 0..=2 * nb {
            let mut changed = false;
            differ = None;
            for &b in &order {
                let e = if b == 0 {
                    Some(Lab::Start)
                } else if resume[b] {
                    Some(Lab::Join(b))
                } else {
                    let ends: Vec<Lab> = preds[b].iter().filter_map(|&p| last[p].or(lab[p])).collect();
                    if ends.iter().any(|&e| e != ends[0]) {
                        differ = differ.or(Some(b));
                    }
                    ends.first().copied()
                };
                if lab[b] != e {
                    lab[b] = e;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        match differ {
            Some(b) => resume[b] = true,
            None => return (lab, resume),
        }
    }
}

/// The owner of a function's own variables (`written`): no inlined call's.
const OWN_BODY: usize = usize::MAX;

/// Whether a region of a chunked kernel makes value `x` again rather than keep it: a constant, an argument, an
/// address, the group's sizes, a thread's ids, and casts and integer arithmetic of them (so their steps are known
/// again: `lid * 32 + k`'s lanes evenly apart, `cl::Cg::strided`).
pub fn remade(f: &Func, x: V) -> bool {
    let i = f.inst(x);
    match i.op {
        O::Const | O::Global | O::Shared | O::NoLanes | O::AllLanes | O::Undef | O::Lane | O::FrameAddr | O::Arg => true,
        O::Lid | O::Gid | O::GroupInfo | O::Cast => reads(f, x).into_iter().all(|u| remade(f, u)),
        O::Bin if !i.m.float()
            && matches!(Op::of(u32::from(i.sub)), Op::Add | Op::Sub | Op::Mul | Op::Shl | Op::Shr | Op::And | Op::Or | Op::Xor) =>
        {
            reads(f, x).into_iter().all(|u| remade(f, u))
        }
        _ => false,
    }
}

/// Each block's immediate post-dominator (none: the function's exit, or a block that reaches no exit), by the
/// dominators of the reversed graph from a virtual exit every block without successors goes to.
fn post_dominators(succs: &[Vec<u32>]) -> Vec<Option<usize>> {
    let nb = succs.len();
    let exit = nb;
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); nb + 1];
    for (b, s) in succs.iter().enumerate() {
        for &t in s {
            preds[t as usize].push(b);
        }
        if s.is_empty() {
            preds[exit].push(b);
        }
    }
    // The reversed graph's reverse postorder from the exit (its successors a block's predecessors).
    let mut seen = vec![false; nb + 1];
    let mut post = Vec::new();
    let mut stack = vec![(exit, 0usize)];
    seen[exit] = true;
    while let Some(&mut (b, ref mut k)) = stack.last_mut() {
        if *k < preds[b].len() {
            let n = preds[b][*k];
            *k += 1;
            if !seen[n] {
                seen[n] = true;
                stack.push((n, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    post.reverse();
    let mut order = vec![usize::MAX; nb + 1];
    for (k, &b) in post.iter().enumerate() {
        order[b] = k;
    }
    let mut idom = vec![usize::MAX; nb + 1];
    idom[exit] = exit;
    loop {
        let mut changed = false;
        for &b in post.iter().skip(1) {
            // The reversed graph's predecessors of b: its successors (the exit for one with none).
            let rp: Vec<usize> = if succs[b].is_empty() { vec![exit] } else { succs[b].iter().map(|&s| s as usize).collect() };
            let mut new = usize::MAX;
            for p in rp {
                if idom[p] == usize::MAX {
                    continue;
                }
                new = if new == usize::MAX { p } else { intersect(&idom, &order, p, new) };
            }
            if new != usize::MAX && idom[b] != new {
                idom[b] = new;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (0..nb).map(|b| if idom[b] == usize::MAX || idom[b] == exit { None } else { Some(idom[b]) }).collect()
}

/// Each block's immediate dominator (the entry's itself; `usize::MAX` a block no path reaches): the iterative
/// algorithm, over the blocks in reverse postorder.
pub fn idoms(f: &Func) -> Vec<usize> {
    let nb = f.blocks.len();
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in f.succs(b) {
            if (s as usize) < nb {
                preds[s as usize].push(b);
            }
        }
    }
    let rpo = rpo(f);
    let mut idom = vec![usize::MAX; nb];
    let mut order = vec![usize::MAX; nb];
    for (k, &b) in rpo.iter().enumerate() {
        order[b] = k;
    }
    idom[0] = 0;
    let mut changed = true;
    while changed {
        changed = false;
        for &b in &rpo[1..] {
            let mut new = usize::MAX;
            for &p in &preds[b] {
                if idom[p] == usize::MAX {
                    continue;
                }
                new = if new == usize::MAX { p } else { intersect(&idom, &order, p, new) };
            }
            if new != idom[b] {
                idom[b] = new;
                changed = true;
            }
        }
    }
    idom
}

pub fn rpo(f: &Func) -> Vec<usize> {
    let nb = f.blocks.len();
    let mut seen = vec![false; nb];
    let mut post = Vec::new();
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some(&mut (b, ref mut k)) = stack.last_mut() {
        let s = f.succs(b);
        if *k < s.len() {
            let n = s[*k] as usize;
            *k += 1;
            if !seen[n] {
                seen[n] = true;
                stack.push((n, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    post.reverse();
    post
}

fn intersect(idom: &[usize], order: &[usize], mut a: usize, mut b: usize) -> usize {
    while a != b {
        while order[a] > order[b] {
            a = idom[a];
        }
        while order[b] > order[a] {
            b = idom[b];
        }
    }
    a
}

impl Ssa {
    /// The SSA as a tape (`Kind::Code`'s one node): `[functions, each one's start]` (the all-lanes function, `full`,
    /// after the functions, its start the last), then each function: `[body,
    /// region, arguments, values, blocks, extra words, cross, result type, result shape]`, its arguments' `(type,
    /// shape)`, its blocks' `(parameters, instructions)`, its values (`[op | sub << 8 | shape << 16, m, a, b, c,
    /// d]`, the blocks' parameters then instructions, in order), its extra words.
    pub fn tape(&self) -> Tape {
        let all: Vec<&Func> = self.funcs.iter().chain(std::iter::once(&self.full)).collect();
        let mut w = vec![self.funcs.len() as u32];
        let starts = w.len();
        w.extend(std::iter::repeat_n(0, all.len()));
        for (k, f) in all.into_iter().enumerate() {
            w[starts + k] = w.len() as u32;
            w.extend_from_slice(&[f.body, f.region, f.args.len() as u32, f.insts.len() as u32, f.blocks.len() as u32, f.extra.len() as u32, u32::from(f.cross), f.ret.0.0, f.ret.1 as u32]);
            for &(m, s) in &f.args {
                w.extend_from_slice(&[m.0, s as u32]);
            }
            for b in &f.blocks {
                w.extend_from_slice(&[b.params.len() as u32, b.insts.len() as u32]);
            }
            for b in &f.blocks {
                for &x in b.params.iter().chain(&b.insts) {
                    let i = f.inst(x);
                    w.extend_from_slice(&[i.op as u32 | u32::from(i.sub) << 8 | (i.shape as u32) << 16, i.m.0, i.a, i.b, i.c, i.d]);
                }
            }
            w.extend_from_slice(&f.extra);
        }
        let mut b = Builder::default();
        b.leaf(Kind::Code, &w);
        b.finish()
    }

    /// A readable listing, for a test's failure and a reader.
    pub fn listing(&self) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        for (k, f) in self.funcs.iter().chain(std::iter::once(&self.full)).enumerate() {
            let k = if k == self.funcs.len() { "full".to_string() } else { k.to_string() };
            let _ = writeln!(s, "fn {k} {} (region {}, args {:?}, ret {:?}{}):", f.name, f.region, f.args, f.ret, if f.cross { ", cross-lane" } else { "" });
            for (b, blk) in f.blocks.iter().enumerate() {
                let ps: Vec<String> = blk.params.iter().map(|&p| format!("v{p}:{:?}", f.inst(p).shape)).collect();
                let _ = writeln!(s, "  b{b}({}):", ps.join(", "));
                for &x in &blk.insts {
                    let i = f.inst(x);
                    let extra = match i.op {
                        O::Jump | O::Call => format!(" {:?}", f.args_of(i)),
                        O::Switch => format!(" {:?}", f.labels(i).collect::<Vec<_>>()),
                        _ => String::new(),
                    };
                    let _ = writeln!(s, "    v{x} = {:?}/{} {:?} m{} [{} {} {} {}]{extra}", i.op, i.sub, i.shape, i.m.0, i.a as i32, i.b as i32, i.c as i32, i.d as i32);
                }
            }
        }
        s
    }
}
