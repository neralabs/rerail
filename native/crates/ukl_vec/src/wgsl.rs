//! UglyKL on WebGPU (decision 0440 §3.4, 0753 step 5): what a kernel needs that WGSL does not have, read from its
//! vector tape (`census`), before a back end writes it.
//!
//! WGSL has no 64-bit integers or floats, no pointer that is a value, no byte or halfword access to a buffer, no
//! `switch` fallthrough, and subgroups only as an extension (of a size the device picks). A barrier must be in control
//! flow its own analysis finds uniform. Each of those is either written another way (a cost) or not possible (a
//! block). The census counts each kernel's.

use crate::k::{Builtin, Kind, Level, M, Op, View};
use crate::lower::Program;
use crate::vector::Kernel;

/// WebGPU's default limits a kernel may pass (`maxStorageBuffersPerShaderStage`, `maxComputeWorkgroupStorageSize`).
pub const DEFAULT_STORAGE_BUFFERS: usize = 8;
pub const DEFAULT_WORKGROUP_BYTES: u32 = 16_384;

/// What one kernel needs of WGSL.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Census {
    /// 64-bit floats: none in WGSL (a block).
    pub f64s: usize,
    /// Arithmetic of 64-bit integers that are not addresses: each a pair of 32-bit words.
    pub u64s: usize,
    /// Byte or halfword reads of a buffer or of threadgroup memory: a word's read and a shift.
    pub narrow_reads: usize,
    /// Byte or halfword writes there: a word's atomic `and` and `or` (its other bytes may be another thread's).
    pub narrow_writes: usize,
    /// Pointers kept in a lane's frame (a variable whose address is taken, or a structure's field): each a buffer's
    /// number and an offset.
    pub frame_pointers: usize,
    /// Pointers written to a buffer or to threadgroup memory: never allowed (no address in device memory).
    pub stored_pointers: usize,
    /// Byte copies (`memcpy`s of structures): loops of words.
    pub copies: usize,
    /// Cases that fall through into the next.
    pub fallthroughs: usize,
    /// Threadgroup barriers, and those in control flow whose condition is not the dispatch's (`Level::Uniform`):
    /// that condition read through `workgroupUniformLoad` first.
    pub barriers: usize,
    pub barriers_varying: usize,
    /// SIMD group operations (ballots, shuffles, reductions, barriers): the `subgroups` extension, at 32 lanes.
    pub subgroup_ops: usize,
    /// Polls of other groups' progress (a grid barrier's): WebGPU promises no group runs while another waits.
    pub yields: usize,
    pub atomics: usize,
    /// The kernel's buffers (its pointer parameters) and threadgroup bytes.
    pub buffers: usize,
    pub workgroup_bytes: u32,
}

/// How a kernel can run on WebGPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fit {
    /// WGSL as is (its core: no extension, the default limits).
    Core,
    /// With what WGSL lacks written another way (64-bit integers, narrow accesses, copies, fallthroughs, uniform
    /// loads, packed buffers, a larger workgroup limit), no extension.
    Emulated,
    /// That, and the `subgroups` extension at 32 lanes.
    Subgroups,
    /// Not on WebGPU: 64-bit floats, a pointer in device memory, or a wait on another group.
    Blocked,
}

impl Census {
    pub fn fit(&self) -> Fit {
        if self.f64s > 0 || self.stored_pointers > 0 || self.yields > 0 {
            Fit::Blocked
        } else if self.subgroup_ops > 0 {
            Fit::Subgroups
        } else if self.u64s > 0
            || self.narrow_reads > 0
            || self.narrow_writes > 0
            || self.frame_pointers > 0
            || self.copies > 0
            || self.fallthroughs > 0
            || self.barriers_varying > 0
            || self.buffers > DEFAULT_STORAGE_BUFFERS
            || self.workgroup_bytes > DEFAULT_WORKGROUP_BYTES
        {
            Fit::Emulated
        } else {
            Fit::Core
        }
    }

    /// Its needs as words, for a table.
    pub fn needs(&self) -> String {
        let mut out = Vec::new();
        let mut put = |n: usize, what: &str| {
            if n > 0 {
                out.push(format!("{what} {n}"));
            }
        };
        put(self.f64s, "f64");
        put(self.stored_pointers, "stored-ptr");
        put(self.yields, "yield");
        put(self.subgroup_ops, "subgroup");
        put(self.u64s, "u64");
        put(self.narrow_reads, "narrow-read");
        put(self.narrow_writes, "narrow-write");
        put(self.frame_pointers, "frame-ptr");
        put(self.copies, "copy");
        put(self.fallthroughs, "fallthrough");
        put(self.barriers_varying, "uniform-load");
        if self.buffers > DEFAULT_STORAGE_BUFFERS {
            out.push(format!("buffers {}", self.buffers));
        }
        if self.workgroup_bytes > DEFAULT_WORKGROUP_BYTES {
            out.push(format!("workgroup {} B", self.workgroup_bytes));
        }
        out.join(", ")
    }
}

/// Where an address points: a lane's frame, threadgroup memory, or a buffer (a parameter's, or one read from memory).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    Frame,
    Shared,
    Buffer,
}

fn space(v: &View, mut a: usize) -> Space {
    loop {
        match v.kind(a) {
            Kind::Local => return Space::Frame,
            Kind::Shared => return Space::Shared,
            Kind::Bin if matches!(Op::of(v.w(a, 0)), Op::Add | Op::Sub) && M(v.w(a, 1)) == M::PTR => a = v.child(a, 0),
            Kind::Comma => a = v.children(a).last().expect("a comma's value"),
            _ => return Space::Buffer,
        }
    }
}

fn wide_int(m: M) -> bool {
    m != M::PTR && !m.float() && !m.is_agg() && m.bytes() == 8
}

/// Kernel `k` of `p`, vectorized as `vk`: what it needs of WGSL.
pub fn census(p: &Program, k: u32, vk: &Kernel) -> Census {
    let v = View::new(&vk.tape);
    let mut c = Census::default();
    // The barriers' enclosing conditions: a stack of the levels of the conditions the walk is under.
    let mut under: Vec<(usize, Level)> = Vec::new();
    for i in 0..v.len() {
        while under.last().is_some_and(|&(end, _)| i >= end) {
            under.pop();
        }
        let kind = v.kind(i);
        match kind {
            Kind::If | Kind::While | Kind::For | Kind::Do | Kind::Switch => {
                let cond = if kind == Kind::Do { v.children(i).nth(1) } else { v.children(i).next() };
                let l = cond.map_or(Level::Uniform, |c| v.level(c));
                under.push((i + v.size(i), l));
            }
            Kind::Const if M(v.w(i, 0)) == M::F64 => c.f64s += 1,
            Kind::Load | Kind::Store => {
                let m = M(v.w(i, 0));
                let s = space(&v, v.child(i, 0));
                if m == M::F64 {
                    c.f64s += 1;
                }
                if !m.is_agg() && m.bytes() < 4 && s != Space::Frame {
                    if kind == Kind::Load { c.narrow_reads += 1 } else { c.narrow_writes += 1 }
                }
                if kind == Kind::Store && m == M::PTR {
                    if s == Space::Frame { c.frame_pointers += 1 } else { c.stored_pointers += 1 }
                }
            }
            Kind::Update => {
                let (lm, om) = (M(v.w(i, 1)), M(v.w(i, 2)));
                let s = space(&v, v.child(i, 0));
                if lm == M::F64 || om == M::F64 {
                    c.f64s += 1;
                }
                if wide_int(om) {
                    c.u64s += 1;
                }
                if lm.bytes() < 4 && s != Space::Frame {
                    c.narrow_writes += 1;
                }
            }
            Kind::Bin | Kind::Un => {
                let m = M(v.w(i, 1));
                if m == M::F64 {
                    c.f64s += 1;
                }
                if wide_int(m) {
                    c.u64s += 1;
                }
            }
            Kind::Cast => {
                let (from, to) = (M(v.w(i, 0)), M(v.w(i, 1)));
                if from == M::F64 || to == M::F64 {
                    c.f64s += 1;
                }
            }
            Kind::Copy => {
                if space(&v, v.child(i, 0)) != Space::Frame || space(&v, v.child(i, 1)) != Space::Frame {
                    c.copies += 1;
                }
            }
            Kind::Case => {
                // A case that falls through: its statements' last is not a `break`, `continue` or `return`, and a
                // case follows it.
                let next = i + v.size(i);
                let follows = next < v.len() && v.kind(next) == Kind::Case;
                let mut last = v.children(i).last();
                while let Some(l) = last.filter(|&l| v.kind(l) == Kind::Block) {
                    last = v.children(l).last();
                }
                let ends = last.is_some_and(|l| matches!(v.kind(l), Kind::Break | Kind::Continue | Kind::Return));
                if follows && !ends {
                    c.fallthroughs += 1;
                }
            }
            Kind::Builtin => {
                let b = Builtin::of(v.w(i, 0));
                match b {
                    Builtin::Barrier => {
                        c.barriers += 1;
                        if under.iter().any(|&(_, l)| l != Level::Uniform) {
                            c.barriers_varying += 1;
                        }
                    }
                    Builtin::Yield => c.yields += 1,
                    _ if b.syncs() || b == Builtin::SubGroupLocalId => c.subgroup_ops += 1,
                    Builtin::AtomicAdd
                    | Builtin::AtomicSub
                    | Builtin::AtomicAnd
                    | Builtin::AtomicOr
                    | Builtin::AtomicXor
                    | Builtin::AtomicXchg
                    | Builtin::AtomicMin
                    | Builtin::AtomicMax
                    | Builtin::AtomicCmpxchg
                    | Builtin::AtomicInc
                    | Builtin::AtomicDec
                    | Builtin::AtomicLoad
                    | Builtin::AtomicStore => c.atomics += 1,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let f = &p.funcs[k as usize];
    c.buffers = f.params.iter().filter(|t| t.is_ptr()).count();
    if let Some(n) = f.node {
        c.workgroup_bytes = View::new(&p.tape).w(n, 2);
    }
    c
}
