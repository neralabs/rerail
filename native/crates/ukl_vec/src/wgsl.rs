//! UglyKL on WebGPU (decision 0440 §3.4, 0753 step 5): what a kernel needs that WGSL does not have, read from its
//! vector tape (`census`), before a back end writes it.
//!
//! WGSL has no 64-bit integers or floats, no pointer that is a value, no byte or halfword access to a buffer, no
//! `switch` fallthrough, and subgroups only as an extension (of a size the device picks). A barrier must be in control
//! flow its own analysis finds uniform. Each of those is either written another way (a cost) or not possible (a
//! block). The census counts each kernel's.

use crate::k::{Builtin, Kind, Level, M, NO_SLOT, Op, View};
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

// The back end: a kernel's vector tape as WGSL, a thread at a time (decision 0765).
//
// A thread's frame is a private array of words, its places as the vector tape gives them (a lane's frame). A
// pointer is two words, its space and its byte offset (`vec2<u32>`): 0 an integer (a null pointer, or an offset as
// a pointer), 1 the frame, 2 threadgroup memory, 3 the program's constant memory, 4 + i the kernel's i-th pointer
// parameter's buffer. No address is a device address: a pointer in memory is that pair. 64-bit integers are pairs
// of words, low first. Each memory is words, read and written through one function a space (`wld`, `wst`), a byte
// or halfword as its word's bits. Each body of the tape is a function of its frame's base.

use crate::Error;
use std::collections::HashMap;
use std::fmt::Write as _;

/// A kernel written as WGSL, and what its launch binds.
#[derive(Clone, Debug)]
pub struct Shader {
    pub text: String,
    /// Each binding past the arguments' (binding 0): its pointer parameter, and whether the kernel only reads it.
    pub buffers: Vec<(usize, bool)>,
    /// The kernel's parameters, (frame offset, type), in order: what `arguments` lays out.
    pub params: Vec<(u32, M)>,
    /// Its own threadgroup bytes (a `Arg::Local`'s offset is past them).
    pub own: u32,
    /// The arguments' words (binding 0), copied to the frame's start.
    pub arg_words: u32,
    /// Whether it needs WGSL's `subgroups`, of 32 invocations.
    pub subgroups: bool,
}

/// A kernel argument for `arguments`: a value's bytes, a buffer (its binding's number among the kernel's pointer
/// parameters), or threadgroup memory past the kernel's own at an offset.
pub enum Arg<'a> {
    Bytes(&'a [u8]),
    Buffer,
    Local(u32),
}

impl Shader {
    /// Its text for a browser's WebGPU: the `subgroups` extension enabled where it needs it (naga, wgpu's, takes
    /// subgroup operations with the device's feature, and does not yet parse the directive).
    pub fn web(&self) -> String {
        if self.subgroups { format!("enable subgroups;\n{}", self.text) } else { self.text.clone() }
    }

    /// The arguments' words (binding 0): each parameter's value at its place in the frame, a buffer's pointer its
    /// space (4 + its binding's index among the buffers) and offset 0.
    pub fn arguments(&self, args: &[Arg]) -> Result<Vec<u32>, Error> {
        if args.len() != self.params.len() {
            return Err(Error(format!("{} parameters, given {} arguments", self.params.len(), args.len())));
        }
        let mut bytes = vec![0u8; self.arg_words as usize * 4];
        let mut buffer = 0u32;
        for (&(off, m), a) in self.params.iter().zip(args) {
            let at = off as usize;
            match a {
                Arg::Bytes(b) => {
                    let n = b.len().min(m.bytes() as usize);
                    bytes[at..at + n].copy_from_slice(&b[..n]);
                }
                Arg::Buffer => {
                    bytes[at..at + 4].copy_from_slice(&(4 + buffer).to_le_bytes());
                    bytes[at + 4..at + 8].copy_from_slice(&0u32.to_le_bytes());
                }
                Arg::Local(o) => {
                    bytes[at..at + 4].copy_from_slice(&2u32.to_le_bytes());
                    bytes[at + 4..at + 8].copy_from_slice(&(self.own + o).to_le_bytes());
                }
            }
            if m == M::PTR {
                buffer += 1;
            }
        }
        Ok(bytes.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
    }
}

/// The 64-bit integers' operations, and the conversions WGSL lacks.
const PRELUDE: &str = r#"
fn add64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> { let lo = a.x + b.x; return vec2<u32>(lo, a.y + b.y + select(0u, 1u, lo < a.x)); }
fn sub64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> { return vec2<u32>(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x)); }
fn mulw(a: u32, b: u32) -> vec2<u32> {
    let al = a & 0xffffu; let ah = a >> 16u; let bl = b & 0xffffu; let bh = b >> 16u;
    let ll = al * bl; let lh = al * bh; let hl = ah * bl; let hh = ah * bh;
    let mid = (ll >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
    return vec2<u32>((ll & 0xffffu) | (mid << 16u), hh + (lh >> 16u) + (hl >> 16u) + (mid >> 16u));
}
fn mul64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> { let p = mulw(a.x, b.x); return vec2<u32>(p.x, p.y + a.x * b.y + a.y * b.x); }
fn mulhi_s(a: i32, b: i32) -> i32 {
    var h = mulw(bitcast<u32>(a), bitcast<u32>(b)).y;
    if (a < 0) { h -= bitcast<u32>(b); }
    if (b < 0) { h -= bitcast<u32>(a); }
    return bitcast<i32>(h);
}
fn mulhi64u(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let p00 = mulw(a.x, b.x); let p01 = mulw(a.x, b.y); let p10 = mulw(a.y, b.x); let p11 = mulw(a.y, b.y);
    let m = add64(add64(vec2<u32>(p00.y, 0u), vec2<u32>(p01.x, 0u)), vec2<u32>(p10.x, 0u));
    return add64(add64(add64(p11, vec2<u32>(p01.y, 0u)), vec2<u32>(p10.y, 0u)), vec2<u32>(m.y, 0u));
}
fn mulhi64s(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    var h = mulhi64u(a, b);
    if (bitcast<i32>(a.y) < 0i) { h = sub64(h, b); }
    if (bitcast<i32>(b.y) < 0i) { h = sub64(h, a); }
    return h;
}
fn shl64(a: vec2<u32>, n: u32) -> vec2<u32> {
    let s = n & 63u;
    if (s == 0u) { return a; }
    if (s >= 32u) { return vec2<u32>(0u, a.x << (s - 32u)); }
    return vec2<u32>(a.x << s, (a.y << s) | (a.x >> (32u - s)));
}
fn shr64u(a: vec2<u32>, n: u32) -> vec2<u32> {
    let s = n & 63u;
    if (s == 0u) { return a; }
    if (s >= 32u) { return vec2<u32>(a.y >> (s - 32u), 0u); }
    return vec2<u32>((a.x >> s) | (a.y << (32u - s)), a.y >> s);
}
fn shr64s(a: vec2<u32>, n: u32) -> vec2<u32> {
    let s = n & 63u;
    let h = bitcast<i32>(a.y);
    if (s == 0u) { return a; }
    if (s >= 32u) { return vec2<u32>(bitcast<u32>(h >> (s - 32u)), bitcast<u32>(h >> 31u)); }
    return vec2<u32>((a.x >> s) | (a.y << (32u - s)), bitcast<u32>(h >> s));
}
fn ltu64(a: vec2<u32>, b: vec2<u32>) -> bool { return a.y < b.y || (a.y == b.y && a.x < b.x); }
fn lts64(a: vec2<u32>, b: vec2<u32>) -> bool {
    let ah = bitcast<i32>(a.y); let bh = bitcast<i32>(b.y);
    return ah < bh || (ah == bh && a.x < b.x);
}
fn neg64(a: vec2<u32>) -> vec2<u32> { return sub64(vec2<u32>(0u, 0u), a); }
fn neg_if(a: vec2<u32>, n: bool) -> vec2<u32> { return select(a, neg64(a), n); }
struct DivMod { q: vec2<u32>, r: vec2<u32> }
fn udivmod64(a: vec2<u32>, b: vec2<u32>) -> DivMod {
    if (a.y == 0u && b.y == 0u) {
        if (b.x == 0u) { return DivMod(vec2<u32>(0u, 0u), a); }
        return DivMod(vec2<u32>(a.x / b.x, 0u), vec2<u32>(a.x % b.x, 0u));
    }
    var q = vec2<u32>(0u, 0u);
    var r = vec2<u32>(0u, 0u);
    for (var i = 63i; i >= 0i; i--) {
        r = shl64(r, 1u);
        let bit = select((a.x >> u32(i)) & 1u, (a.y >> u32(i - 32i)) & 1u, i >= 32i);
        r.x |= bit;
        if (!ltu64(r, b)) {
            r = sub64(r, b);
            if (i >= 32i) { q.y |= 1u << u32(i - 32i); } else { q.x |= 1u << u32(i); }
        }
    }
    return DivMod(q, r);
}
fn sdivmod64(a: vec2<u32>, b: vec2<u32>) -> DivMod {
    let na = bitcast<i32>(a.y) < 0i; let nb = bitcast<i32>(b.y) < 0i;
    let d = udivmod64(neg_if(a, na), neg_if(b, nb));
    return DivMod(neg_if(d.q, na != nb), neg_if(d.r, na));
}
fn u64_f32(a: vec2<u32>) -> f32 { return f32(a.y) * 4294967296.0 + f32(a.x); }
fn i64_f32(a: vec2<u32>) -> f32 { if (bitcast<i32>(a.y) < 0i) { return -u64_f32(neg64(a)); } return u64_f32(a); }
fn f32_u64(f: f32) -> vec2<u32> {
    if (f >= 4294967296.0) { let h = floor(f / 4294967296.0); return vec2<u32>(u32(f - h * 4294967296.0), u32(h)); }
    return vec2<u32>(u32(f), 0u);
}
fn f32_i64(f: f32) -> vec2<u32> { if (f < 0.0) { return neg64(f32_u64(-f)); } return f32_u64(f); }
fn clz64(a: vec2<u32>) -> u32 { if (a.y != 0u) { return countLeadingZeros(a.y); } return 32u + countLeadingZeros(a.x); }
fn ld32(p: vec2<u32>) -> u32 {
    let s = (p.y & 3u) * 8u; let wi = p.y >> 2u;
    let a = wld(p.x, wi);
    if (s == 0u) { return a; }
    return (a >> s) | (wld(p.x, wi + 1u) << (32u - s));
}
fn ld64(p: vec2<u32>) -> vec2<u32> { return vec2<u32>(ld32(p), ld32(vec2<u32>(p.x, p.y + 4u))); }
fn stn(p: vec2<u32>, v: u32, n: u32) {
    let s = (p.y & 3u) * 8u; let wi = p.y >> 2u;
    let mask = select((1u << (n * 8u)) - 1u, 0xffffffffu, n >= 4u);
    wst(p.x, wi, v << s, mask << s);
    if (s + n * 8u > 32u) { wst(p.x, wi + 1u, v >> (32u - s), mask >> (32u - s)); }
}
fn st64(p: vec2<u32>, v: vec2<u32>) { stn(p, v.x, 4u); stn(vec2<u32>(p.x, p.y + 4u), v.y, 4u); }
fn copyb(dst: vec2<u32>, src: vec2<u32>, n: u32) {
    var i = 0u;
    if (((dst.y | src.y) & 3u) == 0u) {
        loop { if (i + 4u > n) { break; } wst(dst.x, (dst.y + i) >> 2u, wld(src.x, (src.y + i) >> 2u), 0xffffffffu); i += 4u; }
    }
    loop { if (i >= n) { break; } stn(vec2<u32>(dst.x, dst.y + i), ld32(vec2<u32>(src.x, src.y + i)), 1u); i += 1u; }
}
fn zerob(dst: vec2<u32>, n: u32) {
    var i = 0u;
    loop { if (i >= n) { break; } if (((dst.y + i) & 3u) == 0u && i + 4u <= n) { wst(dst.x, (dst.y + i) >> 2u, 0u, 0xffffffffu); i += 4u; } else { stn(vec2<u32>(dst.x, dst.y + i), 0u, 1u); i += 1u; } }
}
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctl {
    Loop,
    /// A `switch`'s loop of one pass (a `break` leaves it), and its flag of a `continue` of the loop around it.
    Switch(u32),
}

struct Wr<'t> {
    v: View<'t>,
    out: String,
    depth: usize,
    t: u32,
    /// Each body's node by its number.
    bodies: HashMap<u32, usize>,
    /// The region of the body being written (a call's frame starts past it).
    region: u32,
    ctl: Vec<Ctl>,
    /// The `switch` flags a `continue` was set in.
    continued: std::collections::HashSet<u32>,
}

type R<T> = Result<T, Error>;

fn err<T>(s: impl Into<String>) -> R<T> {
    Err(Error(s.into()))
}

/// The WGSL type of a value of `m`.
fn ty(m: M) -> R<&'static str> {
    Ok(match m {
        M::B | M::U8 | M::U16 | M::U32 => "u32",
        M::I8 | M::I16 | M::I32 => "i32",
        M::F32 => "f32",
        M::I64 | M::U64 | M::PTR => "vec2<u32>",
        M::F64 => return err("a 64-bit float: none in WGSL"),
        m if m.is_agg() => "vec2<u32>",
        _ => return err(format!("no WGSL type for {m:?}")),
    })
}

fn wide(m: M) -> bool {
    m == M::PTR || m.is_agg() || m.bytes() == 8
}

impl Wr<'_> {
    fn line(&mut self, s: &str) {
        for _ in 0..self.depth {
            self.out.push_str("    ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn tmp(&mut self) -> String {
        self.t += 1;
        format!("t{}", self.t)
    }

    /// `e`, of `m`, as a new value.
    fn let_(&mut self, m: M, e: String) -> R<String> {
        let t = self.tmp();
        let ty = ty(m)?;
        self.line(&format!("let {t}: {ty} = {e};"));
        Ok(t)
    }

    /// The type of node `n`'s value.
    fn mty(&self, n: usize) -> M {
        let v = &self.v;
        match v.kind(n) {
            Kind::Const | Kind::Load | Kind::Store | Kind::Cond => M(v.w(n, 0)),
            Kind::Bin if Op::of(v.w(n, 0)).compares() => M::B,
            Kind::Un if Op::of(v.w(n, 0)) == Op::LNot => M::B,
            Kind::Bin | Kind::Un | Kind::Cast | Kind::Call | Kind::Builtin | Kind::Update => M(v.w(n, 1)),
            Kind::Logic => M::B,
            Kind::Comma => v.children(n).last().map_or(M::VOID, |c| self.mty(c)),
            Kind::Block => M::I32,
            _ => M::PTR,
        }
    }

    /// `x` of `m` normalized as its type holds it (a narrow integer's bits past its width).
    fn norm(&mut self, m: M, x: String) -> R<String> {
        Ok(match m {
            M::U8 => self.let_(m, format!("{x} & 0xffu"))?,
            M::U16 => self.let_(m, format!("{x} & 0xffffu"))?,
            M::I8 => self.let_(m, format!("({x} << 24u) >> 24u"))?,
            M::I16 => self.let_(m, format!("({x} << 16u) >> 16u"))?,
            M::B => self.let_(m, format!("select(0u, 1u, {x} != 0u)"))?,
            _ => x,
        })
    }

    /// Whether `x` of `m` is not zero, as a WGSL `bool` expression.
    fn truth(&self, m: M, x: &str) -> String {
        match m {
            M::F32 => format!("({x} != 0.0)"),
            M::I8 | M::I16 | M::I32 => format!("({x} != 0i)"),
            m if wide(m) => format!("any({x} != vec2<u32>(0u, 0u))"),
            _ => format!("({x} != 0u)"),
        }
    }

    fn cast(&mut self, from: M, to: M, x: String) -> R<String> {
        if from == to || (from.is_agg() && to == M::PTR) || (from == M::PTR && to.is_agg()) {
            return Ok(x);
        }
        if to == M::B {
            let t = self.truth(from, &x);
            return self.let_(to, format!("select(0u, 1u, {t})"));
        }
        let (fs, ts) = (from.signed(), to.signed());
        let e = match (from, to) {
            (M::F32, M::F32) => x,
            (M::F32, M::I64) => format!("f32_i64({x})"),
            (M::F32, M::U64) => format!("f32_u64({x})"),
            (M::F32, M::PTR) => format!("vec2<u32>(0u, u32({x}))"),
            (M::F32, _) if ts => return self.norm(to, format!("i32({x})")).and_then(|t| self.let_(to, t)),
            (M::F32, _) => return self.norm(to, format!("u32({x})")).and_then(|t| self.let_(to, t)),
            (M::I64, M::F32) => format!("i64_f32({x})"),
            (M::U64, M::F32) => format!("u64_f32({x})"),
            (M::PTR, M::F32) => format!("f32({x}.y)"),
            (_, M::F32) => format!("f32({x})"),
            // Between pointers and 64-bit integers: an integer is a pointer of space 0, its offset its low word.
            (M::PTR, M::I64 | M::U64) => format!("vec2<u32>({x}.y, 0u)"),
            (M::I64 | M::U64, M::PTR) => format!("vec2<u32>(0u, {x}.x)"),
            (M::I64 | M::U64, M::I64 | M::U64) => x,
            (M::PTR, _) => return self.norm(to, if ts { format!("bitcast<i32>({x}.y)") } else { format!("{x}.y") }),
            (M::I64 | M::U64, _) => return self.norm(to, if ts { format!("bitcast<i32>({x}.x)") } else { format!("{x}.x") }),
            (_, M::PTR) => format!("vec2<u32>(0u, {})", if fs { format!("bitcast<u32>({x})") } else { x }),
            (_, M::I64 | M::U64) if fs => format!("vec2<u32>(bitcast<u32>({x}), select(0u, 0xffffffffu, {x} < 0i))"),
            (_, M::I64 | M::U64) => format!("vec2<u32>({x}, 0u)"),
            _ => {
                let e = match (fs, ts) {
                    (true, false) => format!("bitcast<u32>({x})"),
                    (false, true) => format!("bitcast<i32>({x})"),
                    _ => x,
                };
                let e = self.let_(to, e)?;
                return self.norm(to, e);
            }
        };
        self.let_(to, e)
    }

    fn load(&mut self, m: M, a: &str) -> R<String> {
        Ok(match m {
            m if m.is_agg() => a.to_string(),
            M::F32 => self.let_(m, format!("bitcast<f32>(ld32({a}))"))?,
            m if wide(m) => self.let_(m, format!("ld64({a})"))?,
            M::I8 | M::I16 | M::I32 => {
                let x = self.let_(m, format!("bitcast<i32>(ld32({a}))"))?;
                self.norm(m, x)?
            }
            // A `bool` is its byte (the word's other bytes are another place's).
            M::B => self.let_(m, format!("select(0u, 1u, (ld32({a}) & 0xffu) != 0u)"))?,
            _ => {
                let x = self.let_(M::U32, format!("ld32({a})"))?;
                self.norm(m, x)?
            }
        })
    }

    fn store(&mut self, m: M, a: &str, x: &str) {
        let line = match m {
            m if m.is_agg() => format!("copyb({a}, {x}, {}u);", m.bytes()),
            M::F32 => format!("stn({a}, bitcast<u32>({x}), 4u);"),
            m if wide(m) => format!("st64({a}, {x});"),
            M::I8 | M::I16 | M::I32 => format!("stn({a}, bitcast<u32>({x}), {}u);", m.bytes()),
            _ => format!("stn({a}, {x}, {}u);", m.bytes()),
        };
        self.line(&line);
    }

    fn bin(&mut self, op: Op, m: M, a: &str, b: &str) -> R<String> {
        let sym = |op: Op| match op {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
            Op::Rem => "%",
            Op::Shl => "<<",
            Op::Shr => ">>",
            Op::And => "&",
            Op::Or => "|",
            Op::Xor => "^",
            Op::Eq => "==",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            _ => ">=",
        };
        if op.compares() {
            let e = if m == M::PTR || m.is_agg() {
                match op {
                    Op::Eq => format!("all({a} == {b})"),
                    Op::Ne => format!("any({a} != {b})"),
                    _ => format!("({a}.y {} {b}.y)", sym(op)),
                }
            } else if wide(m) {
                let lt = if m.signed() { "lts64" } else { "ltu64" };
                match op {
                    Op::Eq => format!("all({a} == {b})"),
                    Op::Ne => format!("any({a} != {b})"),
                    Op::Lt => format!("{lt}({a}, {b})"),
                    Op::Gt => format!("{lt}({b}, {a})"),
                    Op::Le => format!("!{lt}({b}, {a})"),
                    _ => format!("!{lt}({a}, {b})"),
                }
            } else {
                format!("({a} {} {b})", sym(op))
            };
            return self.let_(M::B, format!("select(0u, 1u, {e})"));
        }
        let e = if m == M::PTR || m.is_agg() {
            let sp = match op {
                Op::Add => format!("{a}.x + {b}.x"),
                Op::Sub => format!("{a}.x - {b}.x"),
                _ => format!("max({a}.x, {b}.x)"),
            };
            format!("vec2<u32>({sp}, {a}.y {} {b}.y)", sym(op))
        } else if wide(m) {
            match op {
                Op::Add => format!("add64({a}, {b})"),
                Op::Sub => format!("sub64({a}, {b})"),
                Op::Mul => format!("mul64({a}, {b})"),
                Op::Div => format!("{}({a}, {b}).q", if m.signed() { "sdivmod64" } else { "udivmod64" }),
                Op::Rem => format!("{}({a}, {b}).r", if m.signed() { "sdivmod64" } else { "udivmod64" }),
                Op::Shl => format!("shl64({a}, {b}.x)"),
                Op::Shr => format!("{}({a}, {b}.x)", if m.signed() { "shr64s" } else { "shr64u" }),
                Op::And | Op::Or | Op::Xor => format!("{a} {} {b}", sym(op)),
                _ => return err(format!("a 64-bit operation {op:?}")),
            }
        } else if matches!(op, Op::Shl | Op::Shr) && m.signed() {
            format!("{a} {} bitcast<u32>({b})", sym(op))
        } else {
            format!("{a} {} {b}", sym(op))
        };
        let x = self.let_(m, e)?;
        self.norm(m, x)
    }

    fn un(&mut self, op: Op, m: M, a: &str) -> R<String> {
        match op {
            Op::LNot => {
                let t = self.truth(m, a);
                self.let_(M::B, format!("select(1u, 0u, {t})"))
            }
            Op::Neg if wide(m) => self.let_(m, format!("neg64({a})")),
            Op::Neg if m == M::F32 || m.signed() => self.let_(m, format!("-{a}")),
            Op::Neg => {
                let x = self.let_(m, format!("0u - {a}"))?;
                self.norm(m, x)
            }
            Op::Not => {
                let x = self.let_(m, format!("~{a}"))?;
                self.norm(m, x)
            }
            _ => err(format!("a unary operation {op:?}")),
        }
    }

    /// Node `n`'s value, its effects written first.
    fn expr(&mut self, n: usize) -> R<String> {
        let v = self.v;
        let kids: Vec<usize> = v.children(n).collect();
        let m = self.mty(n);
        Ok(match v.kind(n) {
            Kind::Const => {
                let (lo, hi) = (v.w(n, 1), v.w(n, 2));
                match m {
                    M::F32 => format!("bitcast<f32>({lo:#x}u)"),
                    M::I8 | M::I16 | M::I32 => format!("bitcast<i32>({lo:#x}u)"),
                    M::PTR => format!("vec2<u32>(0u, {lo:#x}u)"),
                    m if wide(m) => format!("vec2<u32>({lo:#x}u, {hi:#x}u)"),
                    M::F64 => return err("a 64-bit float: none in WGSL"),
                    _ => format!("{lo:#x}u"),
                }
            }
            Kind::Local => format!("vec2<u32>(1u, base + {}u)", v.w(n, 0) + v.w(n, 2)),
            Kind::Shared => format!("vec2<u32>(2u, {}u)", v.w(n, 0)),
            Kind::Global => format!("vec2<u32>(3u, {}u)", v.w(n, 0)),
            Kind::Load => {
                let a = self.expr(kids[0])?;
                self.load(m, &a)?
            }
            Kind::Store => {
                let a = self.expr(kids[0])?;
                let x = self.expr(kids[1])?;
                let xm = self.mty(kids[1]);
                let x = if m.is_agg() { x } else { self.cast(xm, m, x)? };
                self.store(m, &a, &x);
                x
            }
            Kind::Zero => {
                let a = self.expr(kids[0])?;
                self.line(&format!("zerob({a}, {}u);", v.w(n, 1)));
                a
            }
            Kind::Copy => {
                let a = self.expr(kids[0])?;
                let b = self.expr(kids[1])?;
                self.line(&format!("copyb({a}, {b}, {}u);", v.w(n, 0)));
                a
            }
            Kind::Bin => {
                let om = M(v.w(n, 1));
                let a = self.operand(kids[0], om)?;
                let b = self.operand(kids[1], om)?;
                self.bin(Op::of(v.w(n, 0)), om, &a, &b)?
            }
            Kind::Un => {
                let om = M(v.w(n, 1));
                let a = self.operand(kids[0], om)?;
                self.un(Op::of(v.w(n, 0)), om, &a)?
            }
            Kind::Cast => {
                let from = M(v.w(n, 0));
                let x = self.operand(kids[0], from)?;
                self.cast(from, m, x)?
            }
            Kind::Cond => {
                let c = self.expr(kids[0])?;
                let ct = self.truth(self.mty(kids[0]), &c);
                let t = self.tmp();
                self.line(&format!("var {t}: {};", ty(m)?));
                self.line(&format!("if {ct} {{"));
                self.depth += 1;
                let a = self.operand(kids[1], m)?;
                self.line(&format!("{t} = {a};"));
                self.depth -= 1;
                self.line("} else {");
                self.depth += 1;
                let b = self.operand(kids[2], m)?;
                self.line(&format!("{t} = {b};"));
                self.depth -= 1;
                self.line("}");
                t
            }
            Kind::Logic => {
                let and = v.w(n, 0) != 0;
                let a = self.expr(kids[0])?;
                let at = self.truth(self.mty(kids[0]), &a);
                let t = self.tmp();
                self.line(&format!("var {t}: u32 = select(0u, 1u, {at});"));
                self.line(&format!("if {t} {} 0u {{", if and { "!=" } else { "==" }));
                self.depth += 1;
                let b = self.expr(kids[1])?;
                let bt = self.truth(self.mty(kids[1]), &b);
                self.line(&format!("{t} = select(0u, 1u, {bt});"));
                self.depth -= 1;
                self.line("}");
                t
            }
            Kind::Comma => {
                let mut last = String::from("0u");
                for &c in &kids {
                    last = self.expr(c)?;
                }
                last
            }
            Kind::Block => {
                for &c in &kids {
                    self.stmt(c)?;
                }
                "0i".into()
            }
            Kind::Update => {
                let (op, lm, om, post) = (Op::of(v.w(n, 0)), M(v.w(n, 1)), M(v.w(n, 2)), v.w(n, 3) != 0);
                let a = self.expr(kids[0])?;
                let y = self.operand(kids[1], om)?;
                let old = self.load(lm, &a)?;
                let o = self.cast(lm, om, old.clone())?;
                let r = self.bin(if op == Op::None { Op::Add } else { op }, om, &o, &y)?;
                let new = self.cast(om, lm, r)?;
                self.store(lm, &a, &new);
                if post { old } else { new }
            }
            Kind::Call => self.call(n, &kids)?,
            Kind::Builtin => self.builtin(n, &kids)?,
            k => return err(format!("a {k:?} as a value")),
        })
    }

    /// Node `n`'s value as type `m`.
    fn operand(&mut self, n: usize, m: M) -> R<String> {
        let x = self.expr(n)?;
        let from = self.mty(n);
        if from == m { Ok(x) } else { self.cast(from, m, x) }
    }

    fn call(&mut self, n: usize, kids: &[usize]) -> R<String> {
        let v = self.v;
        let (m, temp, id) = (M(v.w(n, 1)), v.w(n, 2), v.w(n, 3));
        let body = *self.bodies.get(&id).ok_or_else(|| Error(format!("no body {id}")))?;
        let slot = v.w(body, 3);
        let mut vals = Vec::new();
        for (k, &a) in kids.iter().enumerate() {
            let pm = M(v.w(body, 8 + 2 * k));
            vals.push(if pm.is_agg() { self.expr(a)? } else { self.operand(a, pm)? });
        }
        let cb = self.tmp();
        self.line(&format!("let {cb}: u32 = base + {}u;", self.region));
        for (k, x) in vals.iter().enumerate() {
            let (off, pm) = (v.w(body, 7 + 2 * k), M(v.w(body, 8 + 2 * k)));
            self.store(pm, &format!("vec2<u32>(1u, {cb} + {off}u)"), x);
        }
        self.line(&format!("body{id}({cb});"));
        let at = format!("vec2<u32>(1u, {cb} + {slot}u)");
        Ok(if m == M::VOID {
            "0i".into()
        } else if m.is_agg() {
            let to = format!("vec2<u32>(1u, base + {temp}u)");
            self.line(&format!("copyb({to}, {at}, {}u);", m.bytes()));
            to
        } else {
            self.load(m, &at)?
        })
    }

    fn builtin(&mut self, n: usize, kids: &[usize]) -> R<String> {
        let v = self.v;
        let (b, m) = (Builtin::of(v.w(n, 0)), M(v.w(n, 1)));
        let nargs = v.w(n, 2) as usize;
        let argm = |k: usize| if k < nargs { M(v.w(n, 4 + k)) } else { M::U32 };
        let mut args = Vec::new();
        for (k, &c) in kids.iter().enumerate() {
            let am = if k < nargs { argm(k) } else { self.mty(c) };
            args.push(if am.is_agg() || am == M::VOID { self.expr(c)? } else { self.operand(c, am)? });
        }
        let id = |w: &mut Self, what: &str, args: &[String]| -> R<String> {
            let d = args.first().cloned().unwrap_or_else(|| "0u".into());
            let dm = kids.first().map_or(M::U32, |&c| if nargs > 0 { argm(0) } else { w.mty(c) });
            let d = w.cast(dm, M::U32, d)?;
            let x = w.let_(M::U32, format!("{what}[min({d}, 2u)]"))?;
            w.cast(M::U32, m, x)
        };
        Ok(match b {
            Builtin::LocalId => id(self, "LID", &args)?,
            Builtin::LocalSize => id(self, "LSZ", &args)?,
            Builtin::GlobalId => id(self, "GID", &args)?,
            Builtin::GlobalSize => id(self, "GSZ", &args)?,
            Builtin::GroupId => id(self, "GRP", &args)?,
            Builtin::NumGroups => id(self, "NGR", &args)?,
            Builtin::Barrier => {
                self.line("storageBarrier();");
                self.line("workgroupBarrier();");
                "0i".into()
            }
            Builtin::MemFence => "0i".into(),
            // The SIMD group's: WGSL's subgroups, of 32 invocations (`run` checks the device's size), each one's
            // invocation in it UglyKL's lane.
            Builtin::SubGroupLocalId => self.cast(M::U32, m, "SLID".into())?,
            // No subgroup barrier in WGSL: a subgroup's invocations run together, and its memory operations are
            // in their order (the devices of decision 0765's runs).
            Builtin::SubGroupBarrier => "0i".into(),
            Builtin::SubGroupBallot => {
                let t = self.truth(argm(0), &args[0]);
                let x = self.let_(M::U32, format!("subgroupBallot({t}).x"))?;
                self.cast(M::U32, m, x)?
            }
            Builtin::SubGroupShuffle | Builtin::SubGroupShuffleUp | Builtin::SubGroupShuffleDown | Builtin::SubGroupShuffleXor => {
                let f = match b {
                    Builtin::SubGroupShuffle => "subgroupShuffle",
                    Builtin::SubGroupShuffleUp => "subgroupShuffleUp",
                    Builtin::SubGroupShuffleDown => "subgroupShuffleDown",
                    _ => "subgroupShuffleXor",
                };
                let l = self.cast(argm(1), M::U32, args[1].clone())?;
                let x = self.cast(argm(0), m, args[0].clone())?;
                self.let_(m, format!("{f}({x}, {l})"))?
            }
            Builtin::SubGroupReduceAdd | Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax => {
                if wide(m) {
                    return err(format!("{b:?} of a 64-bit value on WebGPU (not yet written)"));
                }
                let f = match b {
                    Builtin::SubGroupReduceAdd => "subgroupAdd",
                    Builtin::SubGroupReduceMin => "subgroupMin",
                    _ => "subgroupMax",
                };
                let x = self.cast(argm(0), m, args[0].clone())?;
                let r = self.let_(m, format!("{f}({x})"))?;
                self.norm(m, r)?
            }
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
            | Builtin::AtomicStore => {
                let signed = kids.len() > 1 && argm(1).signed();
                let op = match b {
                    Builtin::AtomicAdd | Builtin::AtomicInc => 0,
                    Builtin::AtomicSub | Builtin::AtomicDec => 1,
                    Builtin::AtomicAnd => 2,
                    Builtin::AtomicOr => 3,
                    Builtin::AtomicXor => 4,
                    Builtin::AtomicXchg | Builtin::AtomicStore => 5,
                    Builtin::AtomicMin if signed => 11,
                    Builtin::AtomicMin => 6,
                    Builtin::AtomicMax if signed => 12,
                    Builtin::AtomicMax => 7,
                    Builtin::AtomicCmpxchg => 8,
                    _ => 9,
                };
                let word = |w: &mut Self, k: usize| -> R<String> {
                    match args.get(k) {
                        Some(a) => {
                            let am = argm(k);
                            if am.signed() { w.let_(M::U32, format!("bitcast<u32>({a})")) } else { Ok(a.clone()) }
                        }
                        None => Ok(if matches!(b, Builtin::AtomicInc | Builtin::AtomicDec) { "1u".into() } else { "0u".into() }),
                    }
                };
                let a = word(self, 1)?;
                let c = word(self, 2)?;
                let r = self.let_(M::U32, format!("atom({}, {op}u, {a}, {c})", args[0]))?;
                if m == M::VOID { "0i".into() } else { self.cast(M::U32, m, r)? }
            }
            Builtin::Popcount if wide(m) => self.let_(m, format!("vec2<u32>(countOneBits({0}.x) + countOneBits({0}.y), 0u)", args[0]))?,
            Builtin::Popcount => self.let_(m, format!("countOneBits({})", args[0]))?,
            Builtin::Clz if wide(m) => self.let_(m, format!("vec2<u32>(clz64({}), 0u)", args[0]))?,
            Builtin::Clz => self.let_(m, format!("countLeadingZeros({})", args[0]))?,
            Builtin::MulHi if wide(m) => self.let_(m, format!("{}({}, {})", if m.signed() { "mulhi64s" } else { "mulhi64u" }, args[0], args[1]))?,
            Builtin::MulHi if m.signed() => self.let_(m, format!("mulhi_s({}, {})", args[0], args[1]))?,
            Builtin::MulHi => self.let_(m, format!("mulw({}, {}).y", args[0], args[1]))?,
            Builtin::As => {
                let from = argm(0);
                match (wide(from), wide(m)) {
                    (false, false) => self.let_(m, format!("bitcast<{}>({})", ty(m)?, args[0]))?,
                    (true, true) => args[0].clone(),
                    _ => return err("a bit cast between widths"),
                }
            }
            Builtin::Min | Builtin::Max => {
                let f = if b == Builtin::Min { "min" } else { "max" };
                if wide(m) {
                    let lt = if m.signed() { "lts64" } else { "ltu64" };
                    let (x, y) = (&args[0], &args[1]);
                    let pick = if b == Builtin::Min { format!("select({y}, {x}, {lt}({x}, {y}))") } else { format!("select({x}, {y}, {lt}({x}, {y}))") };
                    self.let_(m, pick)?
                } else {
                    self.let_(m, format!("{f}({}, {})", args[0], args[1]))?
                }
            }
            Builtin::Fma => self.let_(m, format!("fma({}, {}, {})", args[0], args[1], args[2]))?,
            b => return err(format!("{b:?} on WebGPU (not yet written)")),
        })
    }

    /// A `continue` here: of the loop, or out of each `switch` between (each one's flag).
    fn continue_(&mut self) {
        match self.ctl.iter().rev().find(|c| matches!(c, Ctl::Loop | Ctl::Switch(_))) {
            Some(Ctl::Switch(f)) => {
                let f = *f;
                self.continued.insert(f);
                self.line(&format!("cont{f} = true;"));
                self.line("break;");
            }
            _ => self.line("continue;"),
        }
    }

    fn block(&mut self, n: usize) -> R<()> {
        self.depth += 1;
        self.stmt(n)?;
        self.depth -= 1;
        Ok(())
    }

    fn cond(&mut self, n: usize) -> R<String> {
        if self.v.kind(n) == Kind::Empty {
            return Ok("true".into());
        }
        let c = self.expr(n)?;
        Ok(self.truth(self.mty(n), &c))
    }

    fn stmt(&mut self, n: usize) -> R<()> {
        let v = self.v;
        let kids: Vec<usize> = v.children(n).collect();
        match v.kind(n) {
            Kind::Block => {
                for c in kids {
                    self.stmt(c)?;
                }
            }
            Kind::Empty => {}
            Kind::Expr => {
                self.expr(kids[0])?;
            }
            Kind::If => {
                let c = self.cond(kids[0])?;
                self.line(&format!("if {c} {{"));
                self.block(kids[1])?;
                if let Some(&e) = kids.get(2) {
                    self.line("} else {");
                    self.block(e)?;
                }
                self.line("}");
            }
            Kind::While | Kind::For => {
                self.line("loop {");
                self.depth += 1;
                let c = self.cond(kids[0])?;
                self.line(&format!("if !{c} {{ break; }}"));
                self.ctl.push(Ctl::Loop);
                self.stmt(kids[1])?;
                if let Some(&step) = kids.get(2) {
                    self.line("continuing {");
                    self.block(step)?;
                    self.line("}");
                }
                self.ctl.pop();
                self.depth -= 1;
                self.line("}");
            }
            Kind::Do => {
                self.line("loop {");
                self.depth += 1;
                self.ctl.push(Ctl::Loop);
                self.stmt(kids[0])?;
                self.ctl.pop();
                self.line("continuing {");
                self.depth += 1;
                let c = self.cond(kids[1])?;
                self.line(&format!("break if !{c};"));
                self.depth -= 1;
                self.line("}");
                self.depth -= 1;
                self.line("}");
            }
            Kind::Break => self.line("break;"),
            Kind::Continue => self.continue_(),
            Kind::Return => {
                let (has, slot, m) = (v.w(n, 0) != 0, v.w(n, 2), M(v.w(n, 3)));
                if has {
                    let x = if m.is_agg() || slot == NO_SLOT { self.expr(kids[0])? } else { self.operand(kids[0], m)? };
                    if slot != NO_SLOT {
                        self.store(m, &format!("vec2<u32>(1u, base + {slot}u)"), &x);
                    }
                }
                self.line("return;");
            }
            Kind::Switch => {
                let sm = M(v.w(n, 1));
                let x = self.operand(kids[0], sm)?;
                let cases = &kids[1..];
                let start = self.tmp();
                let default = cases.iter().position(|&c| v.w(c, 0) != 0).unwrap_or(cases.len());
                self.line(&format!("var {start}: u32 = {default}u;"));
                let mut first = true;
                for (k, &c) in cases.iter().enumerate() {
                    if v.w(c, 0) != 0 {
                        continue;
                    }
                    let (lo, hi) = (v.w(c, 1), v.w(c, 2));
                    let test = match sm {
                        m if wide(m) => format!("all({x} == vec2<u32>({lo:#x}u, {hi:#x}u))"),
                        M::I8 | M::I16 | M::I32 => format!("{x} == bitcast<i32>({lo:#x}u)"),
                        _ => format!("{x} == {lo:#x}u"),
                    };
                    self.line(&format!("{}if {test} {{ {start} = {k}u; }}", if first { "" } else { "else " }));
                    first = false;
                }
                self.t += 1;
                let f = self.t;
                self.line(&format!("var cont{f} = false;"));
                self.line("loop {");
                self.depth += 1;
                self.ctl.push(Ctl::Switch(f));
                for (k, &c) in cases.iter().enumerate() {
                    self.line(&format!("if {start} <= {k}u {{"));
                    self.depth += 1;
                    for s in v.children(c) {
                        self.stmt(s)?;
                    }
                    self.depth -= 1;
                    self.line("}");
                }
                self.ctl.pop();
                self.line("break;");
                self.depth -= 1;
                self.line("}");
                if self.continued.contains(&f) {
                    self.line(&format!("if cont{f} {{"));
                    self.depth += 1;
                    self.continue_();
                    self.depth -= 1;
                    self.line("}");
                }
            }
            _ => {
                self.expr(n)?;
            }
        }
        Ok(())
    }
}

/// The frame bytes a body needs: its region, then its deepest call's.
fn need(v: &View, n: usize, region: u32, bodies: &HashMap<u32, usize>, memo: &mut HashMap<usize, u32>) -> u32 {
    let mut deepest = 0;
    for i in n..n + v.size(n) {
        if v.kind(i) == Kind::Call {
            let b = bodies[&v.w(i, 3)];
            let r = if let Some(&r) = memo.get(&b) {
                r
            } else {
                let r = need(v, b, crate::vector::region(v.w(b, 2), M(v.w(b, 4))), bodies, memo);
                memo.insert(b, r);
                r
            };
            deepest = deepest.max(r);
        }
    }
    region + deepest
}

/// Kernel `k` of `p`, vectorized as `vk`, as WGSL: its threadgroup memory its own and `local` bytes past them.
pub fn write(p: &Program, k: u32, vk: &Kernel, local: u32) -> R<Shader> {
    let v = View::new(&vk.tape);
    let f = &p.funcs[k as usize];
    let c = census(p, k, vk);
    if c.fit() == Fit::Blocked {
        return err(format!("{}: not on WebGPU ({})", f.name, c.needs()));
    }
    let atomic = c.atomics > 0 || c.narrow_writes > 0;
    let root = v.p(0);
    let own = root[2].next_multiple_of(16);
    let nparams = root[4] as usize;
    let params: Vec<(u32, M)> = (0..nparams).map(|i| (root[5 + 2 * i], M(root[6 + 2 * i]))).collect();
    let arg_words = params.iter().map(|&(o, m)| o + m.bytes()).max().unwrap_or(0).div_ceil(4);
    let kids: Vec<usize> = v.children(0).collect();
    let bodies: HashMap<u32, usize> = kids[1..].iter().map(|&b| (v.w(b, 0), b)).collect();
    let kregion = crate::vector::kernel_frame(&v);
    let frame_words = need(&v, kids[0], kregion, &bodies, &mut HashMap::new()).div_ceil(4).max(1);
    let shared_words = (own + local).div_ceil(4).max(1);
    let data = p.data();

    let mut buffers = Vec::new();
    for (i, &(_, m)) in params.iter().enumerate() {
        if m == M::PTR {
            buffers.push((i, f.ro.get(i).copied().unwrap_or(false)));
        }
    }

    let subgroups = c.subgroup_ops > 0;
    let mut out = String::new();
    let _ = writeln!(out, "// {}: UglyKL's vector tape as WGSL (ukl_vec::wgsl).", f.name);
    out += "override WX: u32 = 64u;\noverride WY: u32 = 1u;\noverride WZ: u32 = 1u;\n";
    out += "@group(0) @binding(0) var<storage, read> ARGS: array<u32>;\n";
    let word = if atomic { "atomic<u32>" } else { "u32" };
    for (b, &(_, ro)) in buffers.iter().enumerate() {
        if ro {
            let _ = writeln!(out, "@group(0) @binding({}) var<storage, read> B{b}: array<u32>;", b + 1);
        } else {
            let _ = writeln!(out, "@group(0) @binding({}) var<storage, read_write> B{b}: array<{word}>;", b + 1);
        }
    }
    let _ = writeln!(out, "var<workgroup> SH: array<{word}, {shared_words}>;");
    let _ = writeln!(out, "var<private> FRAME: array<u32, {frame_words}>;");
    let dw: Vec<u32> = data.chunks(4).map(|c| c.iter().enumerate().fold(0u32, |a, (i, &b)| a | u32::from(b) << (8 * i))).collect();
    let _ = writeln!(
        out,
        "const DATA = array<u32, {}>({});",
        dw.len().max(1),
        if dw.is_empty() { "0u".into() } else { dw.iter().map(|w| format!("{w:#x}u")).collect::<Vec<_>>().join(", ") }
    );
    out += "var<private> LID: vec3<u32>;\nvar<private> LSZ: vec3<u32>;\nvar<private> GID: vec3<u32>;\nvar<private> GSZ: vec3<u32>;\nvar<private> GRP: vec3<u32>;\nvar<private> NGR: vec3<u32>;\nvar<private> SLID: u32;\n";

    // The spaces' words.
    let mut wld = String::from("fn wld(sp: u32, wi: u32) -> u32 {\n    switch sp {\n        case 1u: { return FRAME[wi]; }\n");
    let mut wst = String::from("fn wst(sp: u32, wi: u32, v: u32, mask: u32) {\n    switch sp {\n        case 1u: { FRAME[wi] = (FRAME[wi] & ~mask) | (v & mask); }\n");
    let mut atom = String::from("fn atom(p: vec2<u32>, op: u32, a: u32, b: u32) -> u32 {\n    let wi = p.y >> 2u;\n    switch p.x {\n");
    let rmw_space = |name: &str, out: &mut String, at: bool| {
        if at {
            let _ = write!(
                out,
                "            let q = &{name}[wi];\n            switch op {{\n                case 0u: {{ return atomicAdd(q, a); }}\n                case 1u: {{ return atomicSub(q, a); }}\n                case 2u: {{ return atomicAnd(q, a); }}\n                case 3u: {{ return atomicOr(q, a); }}\n                case 4u: {{ return atomicXor(q, a); }}\n                case 5u: {{ return atomicExchange(q, a); }}\n                case 6u: {{ return atomicMin(q, a); }}\n                case 7u: {{ return atomicMax(q, a); }}\n                case 8u: {{ return atomicCompareExchangeWeak(q, a, b).old_value; }}\n                case 11u, 12u: {{\n                    loop {{\n                        let o = atomicLoad(q);\n                        let n = select(bitcast<u32>(max(bitcast<i32>(o), bitcast<i32>(a))), bitcast<u32>(min(bitcast<i32>(o), bitcast<i32>(a))), op == 11u);\n                        if atomicCompareExchangeWeak(q, o, n).exchanged {{ return o; }}\n                    }}\n                }}\n                default: {{ return atomicLoad(q); }}\n            }}\n"
            );
        }
    };
    let _ = writeln!(wld, "        case 2u: {{ return {}; }}", if atomic { "atomicLoad(&SH[wi])" } else { "SH[wi]" });
    if atomic {
        wst += "        case 2u: { if (mask == 0xffffffffu) { atomicStore(&SH[wi], v); } else { atomicAnd(&SH[wi], ~mask); atomicOr(&SH[wi], v & mask); } }\n";
        atom += "        case 2u: {\n";
        rmw_space("SH", &mut atom, true);
        atom += "        }\n";
    } else {
        wst += "        case 2u: { SH[wi] = (SH[wi] & ~mask) | (v & mask); }\n";
    }
    let _ = writeln!(wld, "        case 3u: {{ return DATA[min(wi, {}u)]; }}", dw.len().max(1) - 1);
    for (b, &(_, ro)) in buffers.iter().enumerate() {
        let s = 4 + b;
        if ro || !atomic {
            let _ = writeln!(wld, "        case {s}u: {{ return B{b}[wi]; }}");
        } else {
            let _ = writeln!(wld, "        case {s}u: {{ return atomicLoad(&B{b}[wi]); }}");
        }
        if ro {
            continue;
        }
        if atomic {
            let _ = writeln!(wst, "        case {s}u: {{ if (mask == 0xffffffffu) {{ atomicStore(&B{b}[wi], v); }} else {{ atomicAnd(&B{b}[wi], ~mask); atomicOr(&B{b}[wi], v & mask); }} }}");
            let _ = writeln!(atom, "        case {s}u: {{");
            rmw_space(&format!("B{b}"), &mut atom, true);
            atom += "        }\n";
        } else {
            let _ = writeln!(wst, "        case {s}u: {{ B{b}[wi] = (B{b}[wi] & ~mask) | (v & mask); }}");
        }
    }
    wld += "        default: { return 0u; }\n    }\n    return 0u;\n}\n";
    wst += "        default: {}\n    }\n}\n";
    // A space whose words are not atomic: the operation as a read and a write (a frame's, or memory no other thread
    // writes atomically).
    atom += "        default: {\n            let o = wld(p.x, wi);\n            var n = o;\n            switch op {\n                case 0u: { n = o + a; }\n                case 1u: { n = o - a; }\n                case 2u: { n = o & a; }\n                case 3u: { n = o | a; }\n                case 4u: { n = o ^ a; }\n                case 5u: { n = a; }\n                case 6u: { n = min(o, a); }\n                case 7u: { n = max(o, a); }\n                case 8u: { n = select(o, b, o == a); }\n                case 11u: { n = bitcast<u32>(min(bitcast<i32>(o), bitcast<i32>(a))); }\n                case 12u: { n = bitcast<u32>(max(bitcast<i32>(o), bitcast<i32>(a))); }\n                default: {}\n            }\n            wst(p.x, wi, n, 0xffffffffu);\n            return o;\n        }\n    }\n    return 0u;\n}\n";
    out += &wld;
    out += &wst;
    out += &atom;
    out += PRELUDE;

    // The bodies, then the kernel's.
    let mut w = Wr { v, out: String::new(), depth: 1, t: 0, bodies: bodies.clone(), region: 0, ctl: Vec::new(), continued: Default::default() };
    let mut ids: Vec<u32> = bodies.keys().copied().collect();
    ids.sort();
    for id in ids {
        let b = bodies[&id];
        w.region = crate::vector::region(v.w(b, 2), M(v.w(b, 4)));
        let _ = writeln!(w.out, "fn body{id}(base: u32) {{");
        w.stmt(v.child(b, 0))?;
        w.out += "}\n";
    }
    w.region = kregion;
    w.out += "fn kernel_body(base: u32) {\n";
    w.stmt(kids[0])?;
    w.out += "}\n";
    out += &w.out;
    let _ = write!(
        out,
        "@compute @workgroup_size(WX, WY, WZ)\nfn main(@builtin(local_invocation_id) l: vec3<u32>, @builtin(workgroup_id) g: vec3<u32>, @builtin(num_workgroups) ng: vec3<u32>, @builtin(global_invocation_id) gi: vec3<u32>{}) {{\n{}    LID = l;\n    GRP = g;\n    NGR = ng;\n    GID = gi;\n    LSZ = vec3<u32>(WX, WY, WZ);\n    GSZ = ng * LSZ;\n    for (var i = 0u; i < {arg_words}u; i++) {{ FRAME[i] = ARGS[i]; }}\n    kernel_body(0u);\n}}\n",
        if subgroups { ", @builtin(subgroup_invocation_id) sl: u32" } else { "" },
        if subgroups { "    SLID = sl;\n" } else { "" },
    );
    Ok(Shader { text: out, buffers, params, own, arg_words, subgroups })
}
