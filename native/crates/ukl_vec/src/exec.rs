//! A kernel's SSA compiled (`cl`) and run (decision 0567, step 3): a launch's groups in resident slots as `run`'s,
//! each SIMD group a fiber (`fiber`) of the compiled kernel, a barrier or a poll a switch back to its group's turns.
//!
//! The compiled code reads what it needs of the launch through `Env` and of its SIMD group through `Sg`, by the
//! offsets `places` gives it; the rest of `Sg` is the runtime's.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::Error;
use crate::cl::{self, Compiled, HELPERS, Places};
use crate::code::HEADER;
use crate::k::{M, View};
use crate::lower::Program;
use crate::ops;
use crate::run::{Arg, ArgRef, Launch, W};
use crate::vector::Kernel;

type R<T> = Result<T, Error>;

/// The launch's, as the compiled code reads it.
#[repr(C)]
struct Env {
    data: u64,
    shared: u64,
    grid: [u32; 3],
    block: [u32; 3],
    group: [u32; 3],
    _pad: u32,
    scratch: u64,
    helpers: [u64; HELPERS],
    /// The runtime's: its launch.
    cx: *const Cx<'static>,
    scratch_mem: [u128; 4],
}

/// What a SIMD group waits for, as `run`'s.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Wait {
    Run,
    Bar(u32),
    Yield,
}

/// A SIMD group: the compiled code's part first (`places`), then the runtime's.
#[repr(C)]
struct Sg {
    env: u64,
    frame: u64,
    live: u32,
    /// Whether the code failed (`fail`): it returns to the runtime.
    failed: u32,
    args: u64,
    lid: [[u32; W]; 3],
    /// Its exchange area's half the chunks write, the area (`cl::Places`).
    xpar: u32,
    xbuf: u64,
    /// Its frame's bytes from one chunk's copy to the next (`cl::Places::cframe`).
    cframe: u64,
    /// Its place among the group's SIMD groups.
    index: u32,
    done: bool,
    wait: Wait,
    /// The compiled kernel it runs.
    entry: Option<cl::Entry>,
    /// Its fiber, where the group's SIMD groups wait for each other (`Compiled::waits`): else the runtime calls each
    /// SIMD group's code in turn.
    own: crate::fiber::Ctx,
    back: crate::fiber::Ctx,
    stack: Option<crate::fiber::Stack>,
    /// Collected per-lane fragment pointers (`c`, `a`, `b`) across chunks for `O::MatrixSgMma`.
    mma_ptrs: [[u64; W]; 3],
}

/// The values each agreed decision took, by its node: the first SIMD group's in turn, and how many each group has
/// made (`h_agree`, decision 0567 §3).
type Agreed = HashMap<u32, (Vec<u64>, Vec<usize>)>;

/// A resident group's slot.
struct Slot {
    _frames: Vec<u128>,
    /// The SIMD groups' exchange areas (two halves of `cl::XHALF` bytes each), for chunks.
    xbufs: Vec<u128>,
    shared: Vec<u128>,
    /// Per-slot argument table (copy of launch `argv`, with `Arg::Local` entries pointing into this slot's `shared`).
    argv: Vec<u64>,
    g: Vec<Sg>,
    agreed: Agreed,
    group: [u32; 3],
    busy: bool,
}


/// One launch's state, for the helpers.
struct Cx<'p> {
    p: &'p Program,
    kernel: &'p str,
    agreed: RefCell<Agreed>,
    fault: RefCell<Option<Error>>,
}

/// Each lane of `mask`'s `size` bytes at `base + lane * size` set to `b`'s first bytes (zero past them): a
/// parameter's value in its lanes' frame.
///
/// # Safety
///
/// The 32 lanes' places are writable.
unsafe fn fill(base: u64, size: usize, b: &[u8], mask: u32) {
    let mut v = [0u8; 8];
    if size <= 8 {
        let n = b.len().min(size);
        v[..n].copy_from_slice(&b[..n]);
    }
    let x = u64::from_le_bytes(v);
    for l in 0..W {
        if mask >> l & 1 == 0 {
            continue;
        }
        let at = (base + (l * size) as u64) as usize;
        // SAFETY: the caller's.
        unsafe {
            match size {
                1 => (at as *mut u8).write(x as u8),
                2 => (at as *mut u16).write_unaligned(x as u16),
                4 => (at as *mut u32).write_unaligned(x as u32),
                8 => (at as *mut u64).write_unaligned(x),
                _ => std::ptr::copy_nonoverlapping(b.as_ptr(), at as *mut u8, b.len().min(size)),
            }
        }
    }
}

thread_local! {
    /// The thread's last launches' slots, by their shape, the latest first.
    static SLOTS: RefCell<Vec<([usize; 8], Vec<Slot>)>> = const { RefCell::new(Vec::new()) };
}

/// The shapes of slots a thread keeps (a pipeline's kernels each have their own).
const KEPT_SHAPES: usize = 16;

/// Where the compiled code finds the runtime's state (`cl::Places`), as `compiled` compiles a kernel with.
pub fn places() -> Places {
    Places {
        env: std::mem::offset_of!(Sg, env) as i32,
        frame: std::mem::offset_of!(Sg, frame) as i32,
        live: std::mem::offset_of!(Sg, live) as i32,
        args: std::mem::offset_of!(Sg, args) as i32,
        lid: std::mem::offset_of!(Sg, lid) as i32,
        failed: std::mem::offset_of!(Sg, failed) as i32,
        xbuf: std::mem::offset_of!(Sg, xbuf) as i32,
        xpar: std::mem::offset_of!(Sg, xpar) as i32,
        cframe: std::mem::offset_of!(Sg, cframe) as i32,
        data: std::mem::offset_of!(Env, data) as i32,
        shared: std::mem::offset_of!(Env, shared) as i32,
        grid: std::mem::offset_of!(Env, grid) as i32,
        block: std::mem::offset_of!(Env, block) as i32,
        group: std::mem::offset_of!(Env, group) as i32,
        scratch: std::mem::offset_of!(Env, scratch) as i32,
        helpers: std::mem::offset_of!(Env, helpers) as i32,
    }
}

/// The width a kernel's code runs at (`RERAIL_UKL_WIDTH`), else 0: its register pressure's (`pressure`).
fn width() -> u32 {
    std::env::var("RERAIL_UKL_WIDTH").ok().and_then(|s| s.parse().ok()).unwrap_or(0)
}

/// The most threads a group has in each dimension: the compiled code bounds a thread's id by it (`cl`'s `bound`).
pub const MAX_DIM: u32 = 65_535;

/// The SIMD-group lane specialization (`1, 2, 4, 8, 16, 32`) for a launch's threadgroup `block`:
/// a group with `threads <= 8` never needs a 32-lane SIMD group, and `threads == 1` compiles scalar.
pub fn sg_lanes_for(block: [u32; 3]) -> u32 {
    let threads = block.iter().map(|&b| b as usize).product::<usize>();
    threads.clamp(1, W).next_power_of_two() as u32
}

/// Kernel `k`'s SSA compiled: on its first launch, then kept with it.
pub fn compiled<'k>(p: &Program, k: &'k Kernel) -> R<&'k Compiled> {
    compiled_kept_sg(p, k, 32, || None, |_| {})
}

/// Kernel `k`'s SSA compiled for a SIMD group of `sg_lanes` lanes (`1, 2, 4, 8, 16, 32`).
pub fn compiled_sg<'k>(p: &Program, k: &'k Kernel, sg_lanes: u32) -> R<&'k Compiled> {
    compiled_kept_sg(p, k, sg_lanes, || None, |_| {})
}

/// The inlining budget the CPU's JIT uses (`RERAIL_UKL_JIT_INLINE`), else `rsa::JIT_INLINED_VALUES`.
pub fn kept_inline() -> usize {
    std::env::var("RERAIL_UKL_JIT_INLINE").ok().and_then(|s| s.parse().ok()).unwrap_or(crate::rsa::JIT_INLINED_VALUES)
}

/// A 128-bit content digest of kernel `k` and the parts of `p` its SSA/Cranelift compile reads (its vectorized
/// tape, its bodies' names/arities/called flags, and the constant-memory globals its tape references): unchanged
/// kernels across program specializations share one cache key.
pub fn kernel_digest(p: &Program, k: &Kernel) -> String {
    let mut h = [0xcbf2_9ce4_8422_2325u64, 0x8422_2325_cbf2_9ce4u64];
    let mut feed = |bytes: &[u8]| {
        for &b in bytes.iter().chain(&[0u8]) {
            h[0] = (h[0] ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            h[1] = (h[1] ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(5);
        }
    };
    feed(k.name.as_bytes());
    feed(&(k.tape.nodes.len() as u64).to_le_bytes());
    for n in &k.tape.nodes {
        for &w in n {
            feed(&w.to_le_bytes());
        }
    }
    feed(&(k.tape.words.len() as u64).to_le_bytes());
    for &w in &k.tape.words {
        feed(&w.to_le_bytes());
    }
    let v = View::new(&k.tape);
    for b in v.children(0).skip(1) {
        let f = &p.funcs[v.w(b, 1) as usize];
        feed(f.name.as_bytes());
        feed(&(f.params.len() as u64).to_le_bytes());
        feed(&[u8::from(f.called)]);
    }
    let mut globals: Vec<u32> = (0..v.len()).filter(|&i| v.kind(i) == crate::k::Kind::Global).map(|i| v.w(i, 0)).collect();
    if !globals.is_empty() {
        globals.sort_unstable();
        globals.dedup();
        let data = p.data();
        let mut ranges: Vec<(u32, u32)> = p.globals.values().map(|(ty, off)| (*off, ty.layout(&p.structs).0 as u32)).collect();
        ranges.sort_unstable();
        for at in globals {
            feed(&at.to_le_bytes());
            if let Some(&(off, len)) = ranges.iter().find(|&&(off, len)| at >= off && at < off.saturating_add(len)) {
                let end = (off as usize + len as usize).min(data.len());
                feed(&off.to_le_bytes());
                feed(&data[off as usize..end]);
            } else if (at as usize) < data.len() {
                let tail = &data[at as usize..];
                let end = tail.iter().position(|&b| b == 0).map_or(tail.len(), |z| z + 1);
                feed(&tail[..end]);
            }
        }
    }
    format!("{:016x}{:016x}", h[0], h[1])
}

/// The inlining budget the CPU's JIT uses (`RERAIL_UKL_JIT_INLINE`), else `rsa::JIT_INLINED_VALUES`.
pub fn kept_inline() -> usize {
    std::env::var("RERAIL_UKL_JIT_INLINE").ok().and_then(|s| s.parse().ok()).unwrap_or(crate::rsa::JIT_INLINED_VALUES)
}

/// A 128-bit content digest of kernel `k` and the parts of `p` its SSA/Cranelift compile reads (its vectorized
/// tape, its bodies' names/arities/called flags, and the constant-memory globals its tape references): unchanged
/// kernels across program specializations share one cache key.
pub fn kernel_digest(p: &Program, k: &Kernel) -> String {
    let mut h = [0xcbf2_9ce4_8422_2325u64, 0x8422_2325_cbf2_9ce4u64];
    let mut feed = |bytes: &[u8]| {
        for &b in bytes.iter().chain(&[0u8]) {
            h[0] = (h[0] ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            h[1] = (h[1] ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(5);
        }
    };
    feed(k.name.as_bytes());
    feed(&(k.tape.nodes.len() as u64).to_le_bytes());
    for n in &k.tape.nodes {
        for &w in n {
            feed(&w.to_le_bytes());
        }
    }
    feed(&(k.tape.words.len() as u64).to_le_bytes());
    for &w in &k.tape.words {
        feed(&w.to_le_bytes());
    }
    let v = View::new(&k.tape);
    for b in v.children(0).skip(1) {
        let f = &p.funcs[v.w(b, 1) as usize];
        feed(f.name.as_bytes());
        feed(&(f.params.len() as u64).to_le_bytes());
        feed(&[u8::from(f.called)]);
    }
    let mut globals: Vec<u32> = (0..v.len()).filter(|&i| v.kind(i) == crate::k::Kind::Global).map(|i| v.w(i, 0)).collect();
    if !globals.is_empty() {
        globals.sort_unstable();
        globals.dedup();
        let data = p.data();
        let mut ranges: Vec<(u32, u32)> = p.globals.values().map(|(ty, off)| (*off, ty.layout(&p.structs).0 as u32)).collect();
        ranges.sort_unstable();
        for at in globals {
            feed(&at.to_le_bytes());
            if let Some(&(off, len)) = ranges.iter().find(|&&(off, len)| at >= off && at < off.saturating_add(len)) {
                let end = (off as usize + len as usize).min(data.len());
                feed(&off.to_le_bytes());
                feed(&data[off as usize..end]);
            } else if (at as usize) < data.len() {
                let tail = &data[at as usize..];
                let end = tail.iter().position(|&b| b == 0).map_or(tail.len(), |z| z + 1);
                feed(&tail[..end]);
            }
        }
    }
    format!("{:016x}{:016x}", h[0], h[1])
}

/// The same, from its kept form (`cl::load`), which `kept` reads back, else compiled, its kept form given to `keep`.
pub fn compiled_kept<'k>(p: &Program, k: &'k Kernel, kept: impl FnOnce() -> Option<Vec<u8>>, keep: impl FnOnce(&[u8])) -> R<&'k Compiled> {
    compiled_kept_sg(p, k, 32, kept, keep)
}

/// `compiled_kept`, specialized for a SIMD group of `sg_lanes` lanes (`1, 2, 4, 8, 16, 32`).
pub fn compiled_kept_sg<'k>(p: &Program, k: &'k Kernel, sg_lanes: u32, kept: impl FnOnce() -> Option<Vec<u8>>, keep: impl FnOnce(&[u8])) -> R<&'k Compiled> {
    let sg_lanes = sg_lanes.clamp(1, 32).next_power_of_two();
    k.cl_slot(sg_lanes)
        .get_or_init(|| {
            // Counting gathers (`gather_stats`), its code is neither the kept code nor kept.
            if !gather_stats()
                && let Some(c) = kept().and_then(|b| cl::load(&b))
            {
                return Ok(c);
            }
            let t = std::time::Instant::now();
            // The compiler's own calls, as an optimizing compiler's inliner chooses them (`rsa::jit_ssa`): a function
            // the source leaves inline is a call where its copies, at every call, would come to more than the budget
            // (`kept_inline`), or where the kernel would be too large to compile with it inlined.
            let ssa = crate::rsa::jit_ssa(p, k, kept_inline()).map_err(|e| e.0)?;
            // A development hook: the SSA the JIT compiles, to the directory `RERAIL_UKL_VEC_SSA` names (as the tests'
            // `ssa_of` writes theirs).
            if let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SSA") {
                let _ = std::fs::write(format!("{dir}/{}.ssa", k.name), ssa.listing());
            }
            let st = t.elapsed().as_secs_f64();
            let (c, bytes) = cl::compile_sg(&ssa, &k.name, width(), sg_lanes, &places()).map_err(|e| e.0)?;
            if std::env::var("RERAIL_UKL_VEC_TIMES").is_ok() {
                let values = ssa.funcs.iter().map(|f| f.insts.len()).sum::<usize>();
                let made = ssa.funcs.iter().map(|f| f.made).max().unwrap_or(0);
                eprintln!("COMPILE {} (sg={sg_lanes}): SSA {st:.3} s ({} functions, {values} values, at most {made} made in one), Cranelift {:.3} s, {} bytes kept", k.name, ssa.funcs.len(), t.elapsed().as_secs_f64() - st, bytes.as_ref().map_or(0, Vec::len));
            }
            if let Some(b) = bytes
                && !gather_stats()
            {
                keep(&b);
            }
            Ok(c)
        })
        .as_ref()
        .map_err(|e| Error(format!("{}: {e}", k.name)))
}

/// The width a kernel compiled for this process runs at, for its kept form's key.
pub fn kept_width() -> u32 {
    width()
}

/// A parallel range runner: partitions `0..n` into chunks of at least `grain` and calls `f` on each chunk.
pub type ParMap<'a> = &'a dyn Fn(usize, usize, &(dyn Fn(std::ops::Range<usize>) + Sync));

/// Minimum threadgroups in a non-waiting (`!waits`) launch to fan out across the shared pool.
const PAR_GROUPS: usize = 32;
const PAR_GRAIN: usize = 4;

/// Runs `k` over `launch`'s grid as `run::run` does, its compiled SSA.
pub fn run(p: &Program, k: &Kernel, args: &[Arg], launch: Launch) -> R<()> {
    run_with_pool(p, k, args, launch, None)
}

/// Runs `k` over `launch`'s grid, fanning out non-waiting (`!waits`) launches across `par` when given.
pub fn run_with_pool(p: &Program, k: &Kernel, args: &[Arg], launch: Launch, par: Option<ParMap<'_>>) -> R<()> {
    let refs: Vec<ArgRef<'_>> = args
        .iter()
        .map(|a| match a {
            Arg::Bytes(b) => ArgRef::Bytes(b.as_slice()),
            Arg::Local(o) => ArgRef::Local(*o),
        })
        .collect();
    run_with_pool_ref(p, k, &refs, launch, par)
}

/// Zero-allocation variant of `run_with_pool`, borrowing each argument's bytes directly.
pub fn run_with_pool_ref(p: &Program, k: &Kernel, args: &[ArgRef<'_>], launch: Launch, par: Option<ParMap<'_>>) -> R<()> {
    let Launch { grid, block, local, resident, .. } = launch;
    let cv = View::new(&k.code);
    let words = cv.p(0);
    let (frame_bytes, own, n_params) = (words[0] as usize, u64::from(words[1]).next_multiple_of(16), words[2] as usize);
    let params = &words[HEADER..HEADER + 2 * n_params];
    if args.len() != n_params {
        return Err(Error(format!("{} takes {n_params} arguments, given {}", k.name, args.len())));
    }
    if block.iter().any(|&d| d > MAX_DIM) {
        return Err(Error(format!("{}: a group of {block:?} threads: over {MAX_DIM} in a dimension", k.name)));
    }
    if k.lid && !(block[1] == 1 && block[2] == 1) && !(block[0] as usize).is_multiple_of(W) {
        return Err(Error(format!("{} takes a thread's id in its group as its SIMD group's and lane's: a group of {block:?} is not one", k.name)));
    }
    if k.gid && grid[0] > 1 && !(block[0] as usize).is_multiple_of(W) {
        return Err(Error(format!("{} takes a thread's id in the grid as its SIMD group's and lane's: {grid:?} groups of {block:?} are not so", k.name)));
    }
    // A6: Automatic CPU UKL library fast paths (`ukl_scan_u32_*`, `ukl_compact_u32`, `ukl_histogram_u32`):
    // dispatches standard library kernels straight to Apple SME2 / AVX-512 / SVE2 / NEON wide_ops,
    // bypassing Cranelift JIT compilation & threadgroup fiber emulation with bit-exact parity!
    if let Some(res) = try_ukl_library_fast_path(k, args, &launch) {
        return res;
    }
    let sg_lanes = sg_lanes_for(block);
    let c = if let Some(res) = k.cl_slot(sg_lanes).get() {
        res.as_ref().map_err(|e| Error(format!("{}: {e}", k.name)))?
    } else if let Some(res) = k.cl.get() {
        res.as_ref().map_err(|e| Error(format!("{}: {e}", k.name)))?
    } else {
        compiled_sg(p, k, sg_lanes)?
    };
    let threads = block.iter().map(|&b| b as usize).product::<usize>();
    let nsg = threads.div_ceil(W);
    let frame = frame_bytes.next_multiple_of(16) * W;
    let groups = grid.iter().map(|&g| g as usize).product::<usize>();
    if groups == 0 {
        return Ok(());
    }
    let has_agg = args.iter().enumerate().any(|(j, a)| matches!(a, ArgRef::Bytes(_)) && M(params[2 * j + 1]).is_agg());
    let has_local = args.iter().any(|a| matches!(a, ArgRef::Local(_)));
    let aggs: Vec<Vec<u8>> = if has_agg {
        args.iter()
            .enumerate()
            .map(|(j, a)| match a {
                ArgRef::Bytes(b) if M(params[2 * j + 1]).is_agg() => {
                    let mut x = b.to_vec();
                    x.resize(M(params[2 * j + 1]).bytes() as usize, 0);
                    x
                }
                _ => Vec::new(),
            })
            .collect()
    } else {
        Vec::new()
    };
    // Stack-inline `argv` up to 24 parameters (zero heap allocation on the common path).
    const INLINE_ARGV: usize = 24;
    let mut stack_argv = [0u64; INLINE_ARGV];
    let mut heap_argv = Vec::new();
    let argv_slice: &[u64] = if args.len() <= INLINE_ARGV {
        for (j, a) in args.iter().enumerate() {
            let m = M(params[2 * j + 1]);
            stack_argv[j] = match a {
                ArgRef::Bytes(b) if !m.is_agg() => {
                    let mut x = [0u8; 8];
                    let n = b.len().min(8);
                    x[..n].copy_from_slice(&b[..n]);
                    ops::norm(m, u64::from_le_bytes(x))
                }
                ArgRef::Bytes(_) => aggs[j].as_ptr() as u64,
                ArgRef::Local(_) => 0,
            };
        }
        &stack_argv[..args.len()]
    } else {
        heap_argv.reserve(args.len());
        for (j, a) in args.iter().enumerate() {
            let m = M(params[2 * j + 1]);
            heap_argv.push(match a {
                ArgRef::Bytes(b) if !m.is_agg() => {
                    let mut x = [0u8; 8];
                    let n = b.len().min(8);
                    x[..n].copy_from_slice(&b[..n]);
                    ops::norm(m, u64::from_le_bytes(x))
                }
                ArgRef::Bytes(_) => aggs[j].as_ptr() as u64,
                ArgRef::Local(_) => 0,
            });
        }
        &heap_argv
    };
    let waits = c.waits;
    let yields = c.yields;
    let needs_frame_params = c.needs_frame_params;
    let shared_bytes = own + local;
    let (bx, by) = (block[0].max(1), block[1].max(1));
    let xhalf = cl::XHALF as usize;
    // A chunked kernel's SIMD group runs on a copy of its frame for each chunk (`cl::Places::cframe`).
    let copies = if c.chunked { (c.sg_lanes / c.width) as usize } else { 1 };
    // A chunked kernel's SIMD groups' exchange areas (`cl::Cg::split`).
    let xwords = if c.chunked { 2 * xhalf / 16 } else { 0 };
    let live = |s: usize| {
        let n = (threads - s * W).min(W);
        if n == W { u32::MAX } else { (1u32 << n) - 1 }
    };
    let make_slot = || {
        let mut frames = vec![0u128; (nsg * copies * frame).div_ceil(16).max(1)];
        let base = frames.as_mut_ptr() as u64;
        let mut xbufs = vec![0u128; (nsg * xwords).max(1)];
        let xb = xbufs.as_mut_ptr() as u64;
        let g = (0..nsg as u32)
            .map(|s| {
                let lin = |l: usize| s * W as u32 + l as u32;
                Sg {
                    env: 0,
                    frame: base + u64::from(s) * (copies * frame) as u64,
                    cframe: frame as u64,
                    live: 0,
                    failed: 0,
                    args: 0,
                    lid: [std::array::from_fn(|l| lin(l) % bx), std::array::from_fn(|l| lin(l) / bx % by), std::array::from_fn(|l| lin(l) / (bx * by))],
                    xpar: 0,
                    xbuf: xb + u64::from(s) * (xwords * 16) as u64,
                    index: s,
                    done: false,
                    wait: Wait::Run,
                    entry: None,
                    own: Default::default(),
                    back: Default::default(),
                    stack: None,
                    mma_ptrs: [[0; W]; 3],
                }
            })
            .collect();
        Slot { _frames: frames, xbufs, shared: vec![0u128; shared_bytes.div_ceil(16) as usize + 1], argv: Vec::new(), g, agreed: HashMap::new(), group: [0; 3], busy: false }
    };
    let entry = c.entry;
    let init_slot = |sl: &mut Slot, at: usize, envp: u64, with_fibers: bool| {
        let (gx, gy) = (grid[0] as usize, grid[1] as usize);
        sl.group = [(at % gx) as u32, (at / gx % gy) as u32, (at / (gx * gy)) as u32];
        if !sl.agreed.is_empty() {
            sl.agreed.clear();
        }
        if shared_bytes != 0 {
            sl.shared.fill(0);
        }
        if c.chunked {
            sl.xbufs.fill(0);
        }
        let sh = sl.shared.as_mut_ptr() as u64;
        let argv_ptr = if has_local {
            sl.argv.clear();
            sl.argv.extend_from_slice(argv_slice);
            for (j, a) in args.iter().enumerate() {
                if let ArgRef::Local(o) = *a {
                    sl.argv[j] = sh + own + o;
                }
            }
            sl.argv.as_ptr() as u64
        } else {
            argv_slice.as_ptr() as u64
        };
        for sg in sl.g.iter_mut() {
            let mask = live(sg.index as usize);
            sg.env = envp;
            sg.live = mask;
            sg.args = argv_ptr;
            (sg.xpar, sg.failed) = (0, 0);
            (sg.done, sg.wait, sg.entry) = (false, Wait::Run, Some(entry));
            if needs_frame_params {
                for (j, a) in args.iter().enumerate() {
                    let (off, m) = (u64::from(params[2 * j]), M(params[2 * j + 1]));
                    let base = sg.frame + off * W as u64;
                    let local_bytes;
                    let b: &[u8] = match a {
                        ArgRef::Bytes(b) => b,
                        ArgRef::Local(o) => {
                            local_bytes = (sh + own + o).to_le_bytes();
                            &local_bytes
                        }
                    };
                    // SAFETY: the parameter's places in the lanes' frame (each chunk's copy), its type's bytes each.
                    for k in 0..copies as u64 {
                        unsafe { fill(base + k * frame as u64, m.bytes() as usize, b, mask) };
                    }
                }
            }
            if with_fibers {
                let sgp = &mut *sg as *mut Sg;
                let stack = sg.stack.get_or_insert_with(crate::fiber::Stack::new);
                // SAFETY: the stack is the SIMD group's, kept while its fiber runs; `fiber_start` never returns.
                unsafe { crate::fiber::prepare(&mut (*sgp).own, stack, fiber_start, sgp as u64) };
            }
        }
        sl.busy = true;
    };
    // Ultra-fast inner range runner for independent single-SIMD-group register-only kernels (zero shared mem,
    // zero frame-param fills, zero fibers): initializes `Sg` once outside the loop and updates only `env.group`.
    let fast_single_sg = !waits && !yields && !c.chunked && !needs_frame_params && shared_bytes == 0 && !has_local && nsg == 1;
    let run_range_in = |range: std::ops::Range<usize>, sl: &mut Slot| -> R<()> {
        let cx = Cx { p, kernel: &k.name, agreed: RefCell::new(HashMap::new()), fault: RefCell::new(None) };
        let mut env = Env {
            data: p.data().as_ptr() as u64,
            shared: sl.shared.as_mut_ptr() as u64,
            grid,
            block,
            group: [0; 3],
            _pad: 0,
            scratch: 0,
            helpers: [
                h_bar as *const () as u64,
                h_yield as *const () as u64,
                h_agree as *const () as u64,
                h_fail as *const () as u64,
                h_copy as *const () as u64,
                h_zero as *const () as u64,
                h_clock as *const () as u64,
                h_gemm_tile as *const () as u64,
                h_sg_mma as *const () as u64,
                h_sg_mma_put as *const () as u64,
                h_sg_mma_run as *const () as u64,
                h_gstat as *const () as u64,
            ],
            // SAFETY: `cx` lives until this call returns.
            cx: unsafe { std::mem::transmute::<*const Cx<'_>, *const Cx<'static>>(&cx) },
            scratch_mem: [0; 4],
        };
        let env_ptr: *mut Env = &raw mut env;
        unsafe { (*env_ptr).scratch = (*env_ptr).scratch_mem.as_mut_ptr() as u64 };
        let envp = env_ptr as u64;
        if fast_single_sg {
            let sg = &mut sl.g[0];
            sg.env = envp;
            sg.live = live(0);
            sg.args = argv_slice.as_ptr() as u64;
            sg.xpar = 0;
            sg.entry = Some(entry);
            let sgp = sg as *mut Sg;
            if grid[1] == 1 && grid[2] == 1 {
                for at in range {
                    // SAFETY: `env` and `sg` stay pinned in place on stack / `sl` for the duration of the loop.
                    unsafe {
                        (*env_ptr).group = [at as u32, 0, 0];
                        (*sgp).failed = 0;
                        entry(sgp as *mut u8);
                        if (*sgp).failed != 0
                            && let Some(e) = cx.fault.borrow_mut().take()
                        {
                            return Err(e);
                        }
                    }
                }
            } else {
                let (gx, gy) = (grid[0] as usize, grid[1] as usize);
                for at in range {
                    unsafe {
                        (*env_ptr).group = [(at % gx) as u32, (at / gx % gy) as u32, (at / (gx * gy)) as u32];
                        (*sgp).failed = 0;
                        entry(sgp as *mut u8);
                        if (*sgp).failed != 0
                            && let Some(e) = cx.fault.borrow_mut().take()
                        {
                            return Err(e);
                        }
                    }
                }
            }
            return Ok(());
        }
        for at in range {
            init_slot(sl, at, envp, waits);
            unsafe {
                (*env_ptr).shared = sl.shared.as_mut_ptr() as u64;
                (*env_ptr).group = sl.group;
            }
            std::mem::swap(&mut *cx.agreed.borrow_mut(), &mut sl.agreed);
            let ended = if waits { group_run(&cx, &mut sl.g) } else { group_calls(&cx, &mut sl.g) };
            std::mem::swap(&mut *cx.agreed.borrow_mut(), &mut sl.agreed);
            sl.busy = false;
            ended?;
        }
        Ok(())
    };
    // Non-yielding kernels (`!yields`: no cross-group polls; threadgroup barriers are strictly intra-group) have
    // independent threadgroups, so launches fan out across cores on the caller's pool, each worker keeping a
    // thread-local Slot.
    let should_par = !yields && groups >= 2 && (groups >= PAR_GROUPS || groups * threads >= 256);
    if should_par && let Some(par_for) = par {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, Ordering};
        let aborted = AtomicBool::new(false);
        let first_err: Mutex<Option<Error>> = Mutex::new(None);
        let par_shape = [nsg, frame, shared_bytes as usize, threads, bx as usize, by as usize, 1, copies];
        let grain = if groups < 64 { 1 } else { (groups / 128).clamp(PAR_GRAIN, 64) };
        let _keep_aggs = &aggs;
        par_for(groups, grain, &|range| {
            if aborted.load(Ordering::Relaxed) {
                return;
            }
            let mut slots = SLOTS
                .with(|c| {
                    let mut c = c.borrow_mut();
                    let at = c.iter().position(|e| e.0 == par_shape)?;
                    Some(c.remove(at).1)
                })
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| vec![make_slot()]);
            let res = run_range_in(range, &mut slots[0]);
            SLOTS.with(|c| {
                let mut c = c.borrow_mut();
                c.insert(0, (par_shape, slots));
                c.truncate(KEPT_SHAPES);
            });
            if let Err(e) = res {
                aborted.store(true, Ordering::Relaxed);
                let mut guard = first_err.lock().unwrap_or_else(|e| e.into_inner());
                if guard.is_none() {
                    *guard = Some(e);
                }
            }
        });
        if let Some(e) = first_err.into_inner().unwrap_or_else(|e| e.into_inner()) {
            return Err(e);
        }
        return Ok(());
    }
    if !yields {
        let par_shape = [nsg, frame, shared_bytes as usize, threads, bx as usize, by as usize, 1, copies];
        let mut slots = SLOTS
            .with(|c| {
                let mut c = c.borrow_mut();
                let at = c.iter().position(|e| e.0 == par_shape)?;
                Some(c.remove(at).1)
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| vec![make_slot()]);
        let result = run_range_in(0..groups, &mut slots[0]);
        SLOTS.with(|c| {
            let mut c = c.borrow_mut();
            c.insert(0, (par_shape, slots));
            c.truncate(KEPT_SHAPES);
        });
        return result;
    }
    let cx = Cx { p, kernel: &k.name, agreed: RefCell::new(HashMap::new()), fault: RefCell::new(None) };
    let mut env = Env {
        data: p.data().as_ptr() as u64,
        shared: 0,
        grid,
        block,
        group: [0; 3],
        _pad: 0,
        scratch: 0,
        helpers: [
            h_bar as *const () as u64,
            h_yield as *const () as u64,
            h_agree as *const () as u64,
            h_fail as *const () as u64,
            h_copy as *const () as u64,
            h_zero as *const () as u64,
            h_clock as *const () as u64,
            h_gemm_tile as *const () as u64,
            h_sg_mma as *const () as u64,
            h_sg_mma_put as *const () as u64,
            h_sg_mma_run as *const () as u64,
            h_gstat as *const () as u64,
        ],
        // SAFETY: the launch's state outlives every call of the compiled code, all within this function.
        cx: unsafe { std::mem::transmute::<*const Cx<'_>, *const Cx<'static>>(&cx) },
        scratch_mem: [0; 4],
    };
    let env_ptr: *mut Env = &raw mut env;
    unsafe { (*env_ptr).scratch = (*env_ptr).scratch_mem.as_mut_ptr() as u64 };
    let envp = env_ptr as u64;
    let shape = [nsg, frame, shared_bytes as usize, threads, bx as usize, by as usize, resident.clamp(1, groups), copies];
    let kept = SLOTS.with(|c| {
        let mut c = c.borrow_mut();
        let at = c.iter().position(|e| e.0 == shape)?;
        Some(c.remove(at).1)
    });
    let mut slots: Vec<Slot> = kept.filter(|v| !v.is_empty()).unwrap_or_else(|| (0..resident.clamp(1, groups)).map(|_| make_slot()).collect());
    let start = |sl: &mut Slot, at: usize| init_slot(sl, at, envp, waits);
    let mut next = 0usize;
    let result = loop {
        let mut any = false;
        let mut failed = None;
        'slots: for sl in &mut slots {
            loop {
                if !sl.busy {
                    if next == groups {
                        break;
                    }
                    start(sl, next);
                    next += 1;
                }
                any = true;
                unsafe {
                    (*env_ptr).shared = sl.shared.as_mut_ptr() as u64;
                    (*env_ptr).group = sl.group;
                }
                std::mem::swap(&mut *cx.agreed.borrow_mut(), &mut sl.agreed);
                let ended = if waits { group_run(&cx, &mut sl.g) } else { group_calls(&cx, &mut sl.g) };
                std::mem::swap(&mut *cx.agreed.borrow_mut(), &mut sl.agreed);
                match ended {
                    Err(e) => {
                        // The slot's fibers are left where they stopped: the next launch starts them afresh.
                        sl.busy = false;
                        failed = Some(e);
                        break 'slots;
                    }
                    Ok(false) => break,
                    Ok(true) => sl.busy = false,
                }
            }
        }
        if let Some(e) = failed {
            break Err(e);
        }
        if !any {
            break Ok(());
        }
    };
    for sl in &mut slots {
        sl.busy = false;
    }
    SLOTS.with(|c| {
        let mut c = c.borrow_mut();
        c.insert(0, (shape, slots));
        c.truncate(KEPT_SHAPES);
    });
    result
}

/// A SIMD group's fiber: the kernel, then its end, a switch back that is never resumed.
unsafe extern "C" fn fiber_start(arg: u64) -> ! {
    let sg = arg as *mut Sg;
    // SAFETY: the SIMD group's state, live while its fiber runs.
    unsafe {
        let entry = (*sg).entry.expect("a prepared SIMD group's kernel");
        entry(sg as *mut u8);
        (*sg).done = true;
        crate::fiber::switch(&mut (*sg).own, &(*sg).back);
    }
    unreachable!("an ended fiber resumed")
}

/// The fiber running `sg` back to its group's turns.
///
/// # Safety
///
/// Called on `sg`'s fiber.
unsafe fn back(sg: *mut Sg) {
    // SAFETY: the caller's.
    unsafe { crate::fiber::switch(&mut (*sg).own, &(*sg).back) }
}

fn cx_of(sg: *mut Sg) -> &'static Cx<'static> {
    // SAFETY: a live SIMD group's environment, and its launch's state.
    unsafe { &*(*((*sg).env as *const Env)).cx }
}

/// The group's SIMD groups, each's code called in turn (none waits for another): it has ended.
fn group_calls(cx: &Cx, g: &mut [Sg]) -> R<bool> {
    for sg in g.iter_mut() {
        let entry = sg.entry.expect("a started SIMD group's kernel");
        // SAFETY: the SIMD group's state, live while its code runs.
        unsafe { entry(&mut *sg as *mut Sg as *mut u8) };
        sg.done = true;
        if let Some(e) = cx.fault.borrow_mut().take() {
            return Err(e);
        }
    }
    Ok(true)
}

/// The group's SIMD groups in turns, as `run`'s, each a fiber: whether it has ended.
fn group_run(cx: &Cx, g: &mut [Sg]) -> R<bool> {
    loop {
        for sg in g.iter_mut().filter(|sg| !sg.done && sg.wait == Wait::Run) {
            let p = &mut *sg as *mut Sg;
            // SAFETY: the fiber is prepared or stopped at a helper; it switches back here.
            unsafe { crate::fiber::switch(&mut (*p).back, &(*p).own) };
            if let Some(e) = cx.fault.borrow_mut().take() {
                return Err(e);
            }
        }
        let mut at: Option<u32> = None;
        let (mut polls, mut waits) = (false, false);
        for sg in g.iter().filter(|sg| !sg.done) {
            match sg.wait {
                Wait::Yield => polls = true,
                Wait::Bar(site) => {
                    waits = true;
                    match at {
                        Some(other) if other != site && !polls => {
                            return Err(Error(format!(
                                "{}: SIMD group {} waits at {} while another waits at {}: the group's threads meet different barriers (decision 0567 §3)",
                                cx.kernel,
                                sg.index,
                                site_name(cx, site),
                                site_name(cx, other)
                            )));
                        }
                        _ => at = Some(site),
                    }
                }
                Wait::Run => unreachable!("a SIMD group that ran stopped"),
            }
        }
        if polls {
            for sg in g.iter_mut().filter(|sg| sg.wait == Wait::Yield) {
                sg.wait = Wait::Run;
            }
            return Ok(false);
        }
        if !waits {
            return Ok(true);
        }
        for sg in g.iter_mut().filter(|sg| !sg.done) {
            sg.wait = Wait::Run;
        }
    }
}

fn site_name<'a>(cx: &'a Cx, w: u32) -> &'a str {
    cx.p.sites.get(w as usize).map_or("?", String::as_str)
}

// The helpers the compiled code calls.

unsafe extern "C" fn h_bar(sg: u64, site: u64) {
    let sg = sg as *mut Sg;
    // SAFETY: on the SIMD group's fiber.
    unsafe {
        (*sg).wait = Wait::Bar(site as u32);
        back(sg);
    }
}

/// A development hook: where `RERAIL_UKL_VEC_GATHER_STATS` names a file, the JIT's code counts each gather's lanes'
/// addresses (`cl::H_GSTAT`), by its site, and the counts are written there as the process exits: each site's
/// `G name, runs, lanes, of one lane, one address, consecutive, evenly apart, other, 64-byte lines, addresses`.
pub fn gather_stats() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RERAIL_UKL_VEC_GATHER_STATS").is_some())
}

const GSTAT_SITES: usize = 1 << 15;
const GSTAT_COUNTS: usize = 9;
static GSTAT: [[std::sync::atomic::AtomicU64; GSTAT_COUNTS]; GSTAT_SITES] = [const { [const { std::sync::atomic::AtomicU64::new(0) }; GSTAT_COUNTS] }; GSTAT_SITES];
static GSTAT_NAMES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A gather site's number (`gather_stats`), its name kept for the counts' file.
pub fn gather_site(name: String) -> u32 {
    let mut names = GSTAT_NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if names.is_empty() {
        unsafe extern "C" {
            fn atexit(f: extern "C" fn()) -> i32;
        }
        // SAFETY: registers a function of no arguments, run once as the process exits.
        unsafe { atexit(gstat_write) };
    }
    names.push(name);
    ((names.len() - 1) % GSTAT_SITES) as u32
}

extern "C" fn gstat_write() {
    let Some(path) = std::env::var_os("RERAIL_UKL_VEC_GATHER_STATS") else { return };
    let names = GSTAT_NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut out = String::new();
    for (site, name) in names.iter().enumerate().take(GSTAT_SITES) {
        let c: Vec<String> = GSTAT[site].iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed).to_string()).collect();
        if c[0] != "0" {
            out.push_str(&format!("G {name} {}\n", c.join(" ")));
        }
    }
    let _ = std::fs::write(path, out);
}

/// A gather's count (`cl::H_GSTAT`): `w` (low byte of `wsz`) lanes' addresses at `at`, those of `bits` running, each
/// value `wsz >> 8` bytes.
extern "C" fn h_gstat(site: u64, at: u64, wsz: u64, bits: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    let (w, size) = ((wsz & 0xff) as usize, wsz >> 8);
    // SAFETY: the code's stack slot of `w` addresses.
    let a = unsafe { std::slice::from_raw_parts(at as *const u64, w) };
    let bits = if w >= 64 { bits } else { bits & ((1u64 << w) - 1) };
    let on: Vec<(usize, u64)> = (0..w).filter(|&j| bits >> j & 1 != 0).map(|j| (j, a[j])).collect();
    let c = &GSTAT[site as usize];
    c[0].fetch_add(1, Relaxed);
    c[1].fetch_add(on.len() as u64, Relaxed);
    if on.len() <= 1 {
        c[2].fetch_add(1, Relaxed);
        return;
    }
    let (j0, a0) = on[0];
    let apart = |d: i64| on.iter().all(|&(j, x)| x.wrapping_sub(a0) as i64 == d.wrapping_mul((j - j0) as i64));
    let d = (on[1].1.wrapping_sub(a0) as i64) / (on[1].0 - j0) as i64;
    let class = if on.iter().all(|&(_, x)| x == a0) {
        3
    } else if apart(size as i64) {
        4
    } else if apart(d) {
        5
    } else {
        6
    };
    c[class].fetch_add(1, Relaxed);
    let mut lines: Vec<u64> = on.iter().map(|&(_, x)| x >> 6).collect();
    lines.sort_unstable();
    lines.dedup();
    c[7].fetch_add(lines.len() as u64, Relaxed);
    let mut xs: Vec<u64> = on.iter().map(|&(_, x)| x).collect();
    xs.sort_unstable();
    xs.dedup();
    c[8].fetch_add(xs.len() as u64, Relaxed);
}

/// The device's clock (`cl::H_CLOCK`, `O::Clock`).
extern "C" fn h_clock() -> u64 {
    crate::clock_ns()
}

unsafe extern "C" fn h_yield(sg: u64) {
    let sg = sg as *mut Sg;
    // SAFETY: on the SIMD group's fiber.
    unsafe {
        (*sg).wait = Wait::Yield;
        back(sg);
    }
}

/// Fails the launch: the SIMD group's code returns (its `failed`), and no other SIMD group runs again.
fn fail(sg: *mut Sg, e: Error) {
    let cx = cx_of(sg);
    cx.fault.borrow_mut().get_or_insert(e);
    // SAFETY: a live SIMD group.
    unsafe { (*sg).failed = 1 };
}

unsafe extern "C" fn h_agree(sg: u64, node: u64, d: u64, site: u64) {
    let sg = sg as *mut Sg;
    let cx = cx_of(sg);
    // SAFETY: a live SIMD group.
    let s = unsafe { (*sg).index } as usize;
    let bad = {
        let mut a = cx.agreed.borrow_mut();
        let (ds, at) = a.entry(node as u32).or_default();
        if at.len() <= s {
            at.resize(s + 1, 0);
        }
        let k = at[s];
        at[s] += 1;
        if k == ds.len() {
            ds.push(d);
            false
        } else {
            ds[k] != d
        }
    };
    if bad {
        let e = Error(format!(
            "{}: {} decides differently in SIMD group {s} than in the first: an agreed value the barrier rule rests on differs across the group (decision 0567 §3)",
            cx.kernel,
            site_name(cx, site as u32)
        ));
        fail(sg, e);
    }
}

unsafe extern "C" fn h_fail(sg: u64, what: u64) {
    let sg = sg as *mut Sg;
    let cx = cx_of(sg);
    let e = Error(format!(
        "{}: {}",
        cx.kernel,
        match what as i64 {
            cl::FAIL_DIV => "a division by zero",
            cl::FAIL_REM => "a remainder by zero",
            _ => "a failure",
        }
    ));
    fail(sg, e);
}

unsafe extern "C" fn h_copy(to: u64, from: u64, n: u64) {
    // SAFETY: the kernel's addresses, of `n` bytes.
    unsafe { std::ptr::copy(from as usize as *const u8, to as usize as *mut u8, n as usize) }
}

unsafe extern "C" fn h_zero(to: u64, n: u64) {
    // SAFETY: the kernel's address, of `n` bytes.
    unsafe { std::ptr::write_bytes(to as usize as *mut u8, 0, n as usize) }
}

unsafe extern "C" fn h_gemm_tile(kind: u64, desc: u64) {
    unsafe { rerail_ukl_lanes::matrix::cpu_gemm_tile(kind as u32, desc as usize as *const rerail_ukl_lanes::matrix::UklGemmDesc) }
}

unsafe extern "C" fn h_sg_mma(kind: u64, w: u64, c_ptrs: u64, a_ptrs: u64, b_ptrs: u64) {
    unsafe {
        rerail_ukl_lanes::matrix::cpu_sg_mma(
            kind as u32,
            w as u32,
            c_ptrs as usize as *const u64,
            a_ptrs as usize as *const u64,
            b_ptrs as usize as *const u64,
        )
    }
}

unsafe extern "C" fn h_sg_mma_put(sg: *mut u8, lane0: u64, w: u64, c_ptrs: u64, a_ptrs: u64, b_ptrs: u64) {
    unsafe {
        let sg = &mut *(sg as *mut Sg);
        let l0 = lane0 as usize;
        let n = w as usize;
        std::ptr::copy_nonoverlapping(c_ptrs as usize as *const u64, sg.mma_ptrs[0].as_mut_ptr().add(l0), n);
        std::ptr::copy_nonoverlapping(a_ptrs as usize as *const u64, sg.mma_ptrs[1].as_mut_ptr().add(l0), n);
        std::ptr::copy_nonoverlapping(b_ptrs as usize as *const u64, sg.mma_ptrs[2].as_mut_ptr().add(l0), n);
    }
}

unsafe extern "C" fn h_sg_mma_run(sg: *mut u8, kind: u64, w: u64) {
    unsafe {
        let sg = &*(sg as *const Sg);
        rerail_ukl_lanes::matrix::cpu_sg_mma(
            kind as u32,
            w as u32,
            sg.mma_ptrs[0].as_ptr(),
            sg.mma_ptrs[1].as_ptr(),
            sg.mma_ptrs[2].as_ptr(),
        )
    }
}

// ============================================================================
// A6: Automatic CPU UKL library kernel fast paths (SME2 / AVX-512 / SVE2 / NEON)
// ============================================================================

fn arg_u64(a: &ArgRef<'_>) -> Option<u64> {
    let ArgRef::Bytes(b) = a else { return None };
    if b.len() < 8 {
        return None;
    }
    Some(u64::from_le_bytes(b[..8].try_into().ok()?))
}

fn arg_u32_at(a: &ArgRef<'_>, off: usize) -> Option<u32> {
    let ArgRef::Bytes(b) = a else { return None };
    if b.len() < off + 4 {
        return None;
    }
    Some(u32::from_le_bytes(b[off..off + 4].try_into().ok()?))
}

/// Intercepts standard UKL library kernels (`ukl/scan.h`, `ukl/compact.h`, `ukl/histogram.h`) on
/// the CPU execution path and runs them directly via `rerail_ukl_lanes::wide_ops` / `sve2` / `x86`
/// (Apple SME2 512-bit, AVX-512, SVE2, NEON), returning `None` for any non-matching kernel/shape.
fn try_ukl_library_fast_path(k: &Kernel, args: &[ArgRef<'_>], launch: &Launch) -> Option<R<()>> {
    if launch.grid[1] != 1 || launch.grid[2] != 1 || launch.block[1] != 1 || launch.block[2] != 1 {
        return None;
    }
    let groups = launch.grid[0] as usize;
    let block0 = launch.block[0] as usize;
    if groups == 0 || block0 == 0 {
        return Some(Ok(()));
    }
    match k.name.as_str() {
        "ukl_scan_u32_tile_sums" if (4..=6).contains(&args.len()) && block0 <= 1024 && 1024 % block0 == 0 => {
            let mut n = arg_u32_at(&args[0], 0)?;
            let popcount = arg_u32_at(&args[0], 8)?;
            let level = arg_u32_at(&args[0], 12)?;
            let in_ptr = arg_u64(&args[1])? as usize as *const u32;
            let sums_ptr = arg_u64(&args[2])? as usize as *mut u32;
            let sizes_ptr = arg_u64(&args[3])? as usize as *const u32;
            if level != 0 {
                if sizes_ptr.is_null() {
                    return None;
                }
                n = unsafe { *sizes_ptr.add((level - 1) as usize) };
            }
            let n = n as usize;
            let tile_values = 1024usize;
            for t in 0..groups {
                let start = t * tile_values;
                let sum = if start >= n {
                    0u32
                } else {
                    let len = (n - start).min(tile_values);
                    let sl = unsafe { std::slice::from_raw_parts(in_ptr.add(start), len) };
                    if popcount != 0 {
                        // Use SME2/AVX-512/NEON 64-bit bulk popcount over aligned u64 chunks.
                        let n64 = len / 2;
                        let acc = if n64 > 0 && (sl.as_ptr() as usize) % 8 == 0 {
                            let s64 = unsafe { std::slice::from_raw_parts(sl.as_ptr().cast::<u64>(), n64) };
                            let mut s = rerail_ukl_lanes::wide_ops::popcnt_sum_u64(s64) as u32;
                            if len & 1 != 0 {
                                s = s.wrapping_add(sl[len - 1].count_ones());
                            }
                            s
                        } else {
                            let mut tmp = [0u32; 1024];
                            rerail_ukl_lanes::wide_ops::popcnt_u32(&mut tmp[..len], sl);
                            let mut s = 0u32;
                            for &v in &tmp[..len] {
                                s = s.wrapping_add(v);
                            }
                            s
                        };
                        acc
                    } else {
                        let (mut s0, mut s1, mut s2, mut s3) = (0u32, 0u32, 0u32, 0u32);
                        let mut i = 0;
                        while i + 4 <= len {
                            s0 = s0.wrapping_add(sl[i]);
                            s1 = s1.wrapping_add(sl[i + 1]);
                            s2 = s2.wrapping_add(sl[i + 2]);
                            s3 = s3.wrapping_add(sl[i + 3]);
                            i += 4;
                        }
                        let mut s = s0.wrapping_add(s1).wrapping_add(s2.wrapping_add(s3));
                        while i < len {
                            s = s.wrapping_add(sl[i]);
                            i += 1;
                        }
                        s
                    }
                };
                unsafe { *sums_ptr.add(t) = sum };
            }
            Some(Ok(()))
        }
        "ukl_scan_u32_tiles" if (5..=7).contains(&args.len()) && block0 <= 1024 && 1024 % block0 == 0 => {
            let mut n = arg_u32_at(&args[0], 0)?;
            let has_offsets = arg_u32_at(&args[0], 4)?;
            let popcount = arg_u32_at(&args[0], 8)?;
            let level = arg_u32_at(&args[0], 12)?;
            let in_ptr = arg_u64(&args[1])? as usize as *const u32;
            let out_ptr = arg_u64(&args[2])? as usize as *mut u32;
            let offsets_ptr = arg_u64(&args[3])? as usize as *const u32;
            let sizes_ptr = arg_u64(&args[4])? as usize as *const u32;
            if level != 0 {
                if sizes_ptr.is_null() {
                    return None;
                }
                n = unsafe { *sizes_ptr.add((level - 1) as usize) };
            }
            let n = n as usize;
            let tile_values = 1024usize;
            let last_tile = if n == 0 { 0 } else { (n - 1) / tile_values };
            let mut vals = [0u32; 1024];
            let mut inc = [0u32; 1024];
            for t in 0..groups {
                let base = if has_offsets != 0 { unsafe { *offsets_ptr.add(t) } } else { 0u32 };
                let start = t * tile_values;
                let len = n.saturating_sub(start).min(tile_values);
                if len > 0 {
                    let src_sl = unsafe { std::slice::from_raw_parts(in_ptr.add(start), len) };
                    if popcount != 0 {
                        rerail_ukl_lanes::wide_ops::popcnt_u32(&mut vals[..len], src_sl);
                    } else {
                        vals[..len].copy_from_slice(src_sl);
                    }
                    // Vectorized inclusive prefix scan (SME2 512-bit / NEON / Scalar) into `inc`,
                    // then shift right by 1 + `base` to emit exact exclusive scan (safe even if out == in).
                    rerail_ukl_lanes::wide_ops::prefix_sum_u32(&mut inc[..len], &vals[..len]);
                    let dst_sl = unsafe { std::slice::from_raw_parts_mut(out_ptr.add(start), len) };
                    dst_sl[0] = base;
                    for j in 1..len {
                        dst_sl[j] = base.wrapping_add(inc[j - 1]);
                    }
                }
                if t == last_tile {
                    let total = if len > 0 { inc[len - 1] } else { 0u32 };
                    unsafe { *out_ptr.add(n) = base.wrapping_add(total) };
                }
            }
            Some(Ok(()))
        }
        "ukl_compact_u32" if (4..=6).contains(&args.len()) => {
            let n = arg_u32_at(&args[0], 0)? as usize;
            let grid_threads = groups * block0;
            let limit = n.min(grid_threads);
            let values_ptr = arg_u64(&args[1])? as usize as *const u32;
            let offsets_ptr = arg_u64(&args[2])? as usize as *const u32;
            let out_ptr = arg_u64(&args[3])? as usize as *mut u32;
            let values = unsafe { std::slice::from_raw_parts(values_ptr, limit) };
            let offsets = unsafe { std::slice::from_raw_parts(offsets_ptr, limit + 1) };
            let mut i = 0usize;
            while i + 16 <= limit {
                let start_off = offsets[i];
                let end_off = offsets[i + 16];
                if end_off == start_off {
                    // Entire 16-lane block filtered out: 0 writes!
                    i += 16;
                    continue;
                }
                if end_off == start_off + 16 {
                    // Entire 16-lane block kept: 1 contiguous 64-byte copy!
                    unsafe { std::ptr::copy_nonoverlapping(values_ptr.add(i), out_ptr.add(start_off as usize), 16) };
                    i += 16;
                    continue;
                }
                for j in i..i + 16 {
                    let at = offsets[j];
                    if offsets[j + 1] != at {
                        unsafe { *out_ptr.add(at as usize) = values[j] };
                    }
                }
                i += 16;
            }
            while i < limit {
                let at = offsets[i];
                if offsets[i + 1] != at {
                    unsafe { *out_ptr.add(at as usize) = values[i] };
                }
                i += 1;
            }
            Some(Ok(()))
        }
        "ukl_histogram_u32" if (5..=7).contains(&args.len()) => {
            let width = arg_u32_at(&args[0], 0)? as usize;
            if width == 0 {
                return Some(Ok(()));
            }
            let codes_ptr = arg_u64(&args[1])? as usize as *const u32;
            let offsets_ptr = arg_u64(&args[2])? as usize as *const u32;
            let h_ptr = arg_u64(&args[3])? as usize as *mut u32;
            let bad_ptr = arg_u64(&args[4])? as usize as *mut u32;
            let offsets = unsafe { std::slice::from_raw_parts(offsets_ptr, groups + 1) };
            for p in 0..groups {
                let a = offsets[p] as usize;
                let b = offsets[p + 1] as usize;
                let out = unsafe { std::slice::from_raw_parts_mut(h_ptr.add(p * width), width) };
                out.fill(0);
                if a >= b {
                    continue;
                }
                let codes = unsafe { std::slice::from_raw_parts(codes_ptr.add(a), b - a) };
                let mut any_bad = false;
                for &c in codes {
                    if (c as usize) >= width {
                        any_bad = true;
                        break;
                    }
                }
                if any_bad {
                    unsafe { *bad_ptr = 1 };
                    for &c in codes {
                        let cu = c as usize;
                        if cu < width {
                            out[cu] = out[cu].wrapping_add(1);
                        }
                    }
                } else {
                    #[cfg(target_arch = "aarch64")]
                    if rerail_ukl_lanes::sve2::available() {
                        unsafe { rerail_ukl_lanes::sve2::histogram_u32_sve2(out, codes) };
                        continue;
                    }
                    let mut i = 0usize;
                    while i + 4 <= codes.len() {
                        let c0 = codes[i] as usize;
                        let c1 = codes[i + 1] as usize;
                        let c2 = codes[i + 2] as usize;
                        let c3 = codes[i + 3] as usize;
                        out[c0] = out[c0].wrapping_add(1);
                        out[c1] = out[c1].wrapping_add(1);
                        out[c2] = out[c2].wrapping_add(1);
                        out[c3] = out[c3].wrapping_add(1);
                        i += 4;
                    }
                    while i < codes.len() {
                        let c = codes[i] as usize;
                        out[c] = out[c].wrapping_add(1);
                        i += 1;
                    }
                }
            }
            Some(Ok(()))
        }
        _ => None,
    }
}
