//! UglyCL programs run on the device (decision 0731 §2): a `rerail_uglycl::Launcher` whose launches are a queue's.
//! The host walks the program (`rerail_uglycl::run`) and enqueues every launch in its order; what the device decides
//! is the runtime's (`ukl/uglycl.h`): the gate's programs, run by one thread between the launches, over the run's
//! control words, and each launch the device decides on launched indirectly from the counts its gate wrote. The host
//! reads the control words once, at the end (decision 1).
//!
//! A kernel's launch is made from its rows: its groups and threads its `GRID groups` and `GRID threads` rows, over
//! the scalars it is passed and its tuneables' defaults (each `TUNE` row not passed, in the rows' order); its `ARGS`
//! structure laid out from its fields' types (`DeclaredStruct::field`), each field a known name; each `RWLOCAL` row
//! its threadgroup memory; each `SCRATCH` row a part of the run's arena, which is as large as the largest launch's
//! scratch (a launch's scratch lives as long as it does, and the queue runs its launches in order).
//!
//! Rooms (decision 0731 §3): a park flushes the queue, waits, and reads the rooms' needs through the driver; a grow
//! makes the room anew (uninitialized, never zeroed), the launches before's part kept by `uglycl_grow`. Rooms kept
//! between runs (`KeptRooms`) are taken again where they are large enough.

use crate::device::{Buffer, BufferRef, ComputeFunction, ComputeQueue};
use rerail_device::compute_kernel_grid::GridBindContext;
use crate::kernels::{alloc, buffer_of, launch, program, read, Program};
use crate::library;
use rerail_uglycl::gate::{self, RowExpr};
use rerail_uglycl::{Arg, Gated, Launch, Launcher, Layout, Runtime};
use rerail_ukl::declared::{Declared, DeclaredStruct};

/// The runtime's kernels (`ukl/uglycl.h`), as one program.
fn runtime() -> Result<&'static Program, String> {
    program("uglycl_runtime", "#include <ukl/uglycl.h>\n")
}

/// The threads a runtime launch's group has.
const THREADS: u64 = 256;
/// The `u32`s of a block of the gate's programs: each program written once in a block, never over another, and the
/// blocks kept to the run's end (the launches read them as they run).
const CODE_BLOCK: usize = 1 << 14;

/// What a kernel's launch is made of, known before it runs: its groups and threads, and its knowns.
struct Shape {
    groups: Vec<u64>,
    threads: Vec<u64>,
    known: Vec<(&'static str, i64)>,
}

/// The names a launch of `k` knows (`gate::knowns`).
fn knowns(k: &'static Declared, scalars: &[(&'static str, i64)]) -> Result<Vec<(&'static str, i64)>, String> {
    Ok(gate::knowns(k, scalars))
}

fn shape(k: &'static Declared, scalars: &[(&'static str, i64)]) -> Result<Shape, String> {
    let known = knowns(k, scalars)?;
    let look = |n: &str| known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
    let dims = |name: &str| -> Result<Option<Vec<u64>>, String> {
        let Some(r) = k.rows.iter().find(|r| r.access == "GRID" && r.name == name) else { return Ok(None) };
        let v = RowExpr::parse(r.bounds)?.eval(&look).map_err(|e| format!("its GRID {name}: {e}"))?;
        v.into_iter().map(|d| u64::try_from(d).map_err(|_| format!("its GRID {name} of {d}"))).collect::<Result<Vec<_>, _>>().map(Some)
    };
    let groups = dims("groups")?.ok_or("no `GRID groups` row")?;
    let threads = dims("threads")?.unwrap_or_else(|| vec![1; groups.len()]);
    Ok(Shape { groups, threads, known })
}

/// The bytes of `k`'s `ARGS` structure `ty`, each field the known of its name.
fn args_bytes(structs: &'static [DeclaredStruct], ty: &str, known: &[(&'static str, i64)]) -> Result<Vec<u8>, String> {
    let s = structs.iter().find(|s| s.name == ty).ok_or_else(|| format!("its structure {ty} is not declared"))?;
    let size = s.size().ok_or_else(|| format!("{ty}'s fields are not all of known types"))?;
    let mut out = vec![0u8; size as usize];
    for f in s.fields {
        let (at, t) = s.field(f).expect("a field of its structure");
        let v = known.iter().find(|(n, _)| n == f).map(|(_, v)| *v).ok_or_else(|| format!("{ty}'s field {f} is not known"))?;
        let at = at as usize;
        let bytes = rerail_ukl::declared::size_of(t).ok_or_else(|| format!("{ty}'s field {f} is a {t}"))? as usize;
        if t == "float" && bytes == 4 {
            out[at..at + 4].copy_from_slice(&(v as u32).to_le_bytes());
        } else if t == "double" && bytes == 8 {
            out[at..at + 8].copy_from_slice(&(v as u64).to_le_bytes());
        } else if t.starts_with("float") || t == "double" {
            return Err(format!("{ty}'s field {f} is a {t}: unsupported float width"));
        } else {
            out[at..at + bytes].copy_from_slice(&v.to_le_bytes()[..bytes]);
        }
    }
    Ok(out)
}

/// A program's rooms and working buffers between its runs: each one's buffer and bytes, taken by the next run
/// (`DeviceRun::keeping`) where it is as large as that run's allocation.
#[derive(Default)]
pub struct KeptRooms {
    rooms: Vec<Option<(Buffer, u64)>>,
    buffers: Vec<Option<(Buffer, u64)>>,
}

impl KeptRooms {
    /// Room `r`'s buffer, kept from the last run.
    pub fn room(&self, r: usize) -> Option<&Buffer> {
        self.rooms.get(r)?.as_ref().map(|k| &k.0)
    }

    /// Working buffer `b`'s buffer, kept from the last run.
    pub fn buffer(&self, b: usize) -> Option<&Buffer> {
        self.buffers.get(b)?.as_ref().map(|k| &k.0)
    }
}

/// Cached per-(site, scalars) launch plan: avoids re-parsing `RowExpr` and resolving functions inside loops.
struct PlannedLaunch {
    function: &'static ComputeFunction,
    groups: Vec<u64>,
    threads: Vec<u64>,
    known: Vec<(&'static str, i64)>,
    args: Vec<(&'static str, Vec<u8>)>,
    locals: Vec<(&'static str, u64)>,
    scratch_parts: Vec<(&'static str, u64)>,
    scratch_need: u64,
}

/// A gated indirect launch queued behind a fused `uglycl_gate` batch (its kernel does not bind `Arg::Control(_)`).
struct PendingIndirect {
    key: (usize, Vec<i64>),
    buffers: Vec<(&'static str, Arg)>,
    counts: u32,
}

/// The bytes a `SCRATCH` row's part of the arena starts at a multiple of.
const SCRATCH_ALIGN: u64 = 256;

/// A run of a program on the device's queue: its parameters' buffers (by the program's parameter, `None` for a
/// scalar), each kernel found by name, and the run's own memory (its control words, rooms, queues' slots and launches
/// by kind's items).
pub struct DeviceRun<'a> {
    queue: &'a mut ComputeQueue,
    kernels: &'a dyn Fn(&str) -> Result<&'static ComputeFunction, String>,
    structs: &'static [DeclaredStruct],
    params: Vec<Option<&'a BufferRef>>,
    control: Option<Buffer>,
    words: u32,
    device_control: bool,
    rooms: Vec<(Buffer, u64)>,
    buffers: Vec<(Buffer, u64)>,
    kept: Option<&'a mut KeptRooms>,
    /// The scratch's arena and its bytes.
    scratch: Option<(Buffer, u64)>,
    slots: Vec<(Buffer, u32)>,
    queues_at: Vec<u32>,
    sels: Vec<Option<(Buffer, u32)>>,
    /// The gate's programs' blocks, and the `u32`s used of the last.
    code: Vec<Buffer>,
    code_used: usize,
    /// Fused gate bytecode and indirect launches waiting to flush together.
    pending_gate: Vec<u32>,
    pending_launches: Vec<PendingIndirect>,
    /// What the run's launches bind that it made, kept until they have run (`end`).
    keep: Vec<Buffer>,
    /// Cached resolved launch plans keyed by `(site, scalar_values)`.
    plans: std::collections::HashMap<(usize, Vec<i64>), PlannedLaunch>,
    /// Optional custom device-loop polling batch schedule (`Launcher::batch`).
    batch_fn: Option<fn(u64) -> u64>,
    /// Optional per-launch profiler hook `(kernel_name, gpu_seconds, wall_seconds)`.
    profile: Option<&'a mut dyn FnMut(&'static str, f64, f64)>,
    /// Each gate run, as `rerail_uglycl::run`'s report counts them, and the launches made.
    pub gates: u64,
}

impl<'a> DeviceRun<'a> {
    pub fn new(queue: &'a mut ComputeQueue, kernels: &'a dyn Fn(&str) -> Result<&'static ComputeFunction, String>, structs: &'static [DeclaredStruct], params: Vec<Option<&'a BufferRef>>) -> Self {
        DeviceRun {
            queue,
            kernels,
            structs,
            params,
            control: None,
            words: 0,
            device_control: false,
            rooms: Vec::new(),
            buffers: Vec::new(),
            kept: None,
            scratch: None,
            slots: Vec::new(),
            queues_at: Vec::new(),
            sels: Vec::new(),
            code: Vec::new(),
            code_used: 0,
            pending_gate: Vec::new(),
            pending_launches: Vec::new(),
            keep: Vec::new(),
            plans: std::collections::HashMap::new(),
            batch_fn: None,
            profile: None,
            gates: 0,
        }
    }

    /// Sets a custom device-loop polling batch schedule (`Launcher::batch`).
    pub fn with_batch(mut self, f: fn(u64) -> u64) -> Self {
        self.batch_fn = Some(f);
        self
    }

    /// Sets a per-launch profiler hook (flushes and awaits each launch when set).
    pub fn with_profile(mut self, hook: &'a mut dyn FnMut(&'static str, f64, f64)) -> Self {
        self.profile = Some(hook);
        self
    }

    /// The run, its rooms and working buffers taken from `kept` where large enough, and given back to it at the end.
    pub fn keeping(mut self, kept: &'a mut KeptRooms) -> Self {
        self.kept = Some(kept);
        self
    }

    /// Room `r`'s buffer (after `begin`).
    pub fn room(&self, r: usize) -> Option<&Buffer> {
        self.rooms.get(r).map(|r| &r.0)
    }

    /// Working buffer `b`'s buffer (after `begin`).
    pub fn buffer(&self, b: usize) -> Option<&Buffer> {
        self.buffers.get(b).map(|r| &r.0)
    }

    /// The scratch arena's bytes: the largest launch's scratch.
    pub fn scratch_bytes(&self) -> u64 {
        self.scratch.as_ref().map_or(0, |s| s.1)
    }

    fn control(&self) -> Result<&Buffer, String> {
        self.control.as_ref().ok_or_else(|| "a launch before the run began".to_owned())
    }

    /// The buffer and byte offset an argument binds.
    fn bind(&self, a: Arg) -> Result<(&Buffer, u64), String> {
        Ok(match a {
            Arg::Param(i) => (self.params.get(i).copied().flatten().ok_or_else(|| format!("no buffer for parameter {i}"))?, 0),
            Arg::ParamSlice(i, off) => (self.params.get(i).copied().flatten().ok_or_else(|| format!("no buffer for parameter {i}"))?, off),
            Arg::Buffer(b) => (&self.buffers[b].0, 0),
            Arg::BufferSlice(b, off) => (&self.buffers[b].0, off),
            Arg::Room(r) => (&self.rooms[r].0, 0),
            Arg::RoomSlice(r, off) => (&self.rooms[r].0, off),
            Arg::QueueSlots(q) => (&self.slots[q].0, 0),
            Arg::Sel(s) => (&self.sels[s].as_ref().ok_or("a launch by kind's items before its scatter")?.0, 0),
            Arg::Control(at) => (self.control()?, 4 * u64::from(at)),
            Arg::Word(_) | Arg::QueueControl(_) => return Err(format!("{a:?}: the lowering binds it as control words")),
            Arg::Scratch => return Err("a scratch row is bound by its launch, from the arena".into()),
        })
    }

    /// Validates `code` and stages it into the current code block, returning `(block_index, word_offset)`.
    fn stage_gate(&mut self, code: &[u32]) -> Result<(usize, usize), String> {
        gate::depth(code)?;
        let mut i = 0;
        while i < code.len() {
            if matches!(code[i], gate::LOAD | gate::STORE) && code[i + 1] >= self.words {
                return Err(format!("a gate names control word {} of {}", code[i + 1], self.words));
            }
            i += if matches!(code[i], gate::CONST | gate::LOAD | gate::STORE) { 2 } else { 1 };
        }
        if self.code.is_empty() || self.code_used + code.len() > CODE_BLOCK {
            self.code.push(alloc::<u32>(CODE_BLOCK)?);
            self.code_used = 0;
        }
        let block_idx = self.code.len() - 1;
        let block = &self.code[block_idx];
        let at = self.code_used;
        // SAFETY: the block holds `CODE_BLOCK` words, and these, past every program written before, no launch reads
        // yet.
        unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), block.contents().cast::<u32>().add(at), code.len()) };
        // A program's start at a multiple of 4 words (a buffer's offset is aligned).
        self.code_used += code.len().div_ceil(4) * 4;
        Ok((block_idx, at))
    }

    /// The gate's `code`, checked (its depth, and every slot it names a control word of the run's), written into a
    /// block of its own, and run by one thread.
    fn run_gate(&mut self, code: &[u32]) -> Result<(), String> {
        let (block_idx, at) = self.stage_gate(code)?;
        self.gates += 1;
        let args = [code.len() as u32, self.words];
        launch(self.queue, runtime()?.function("uglycl_gate")?)
            .bytes("args", bytemuck_words(&args))
            .buffer_at("code", &self.code[block_idx], 4 * at as u64)
            .buffer("control", self.control()?)
            .run(&[1], &[1])
    }

    /// Builds the gate bytecode for a launch (`pre`, then where it is gated its counts).
    fn build_gate_code(kernel: Option<&'static Declared>, pre: &[u32], gated: Option<&Gated>, most: &[u64], known: &[(&'static str, i64)]) -> Result<Vec<u32>, String> {
        let mut code = pre.to_vec();
        if let Some(g) = gated {
            let look = |n: &str| known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
            let over = match (g.over, kernel) {
                (Some((extent, value)), Some(kernel)) => Some(gate::Over { kernel, extent, value, known: &look }),
                (Some(_), None) => return Err("a runtime launch over a word".into()),
                _ => None,
            };
            code.extend(gate::counts(g.counts, g.chain, most, over.as_ref())?.0);
        }
        Ok(code)
    }

    /// Flushes any fused pending gate bytecode and queued indirect launches onto the device queue.
    fn flush_pending(&mut self) -> Result<(), String> {
        let gate_code = std::mem::take(&mut self.pending_gate);
        if !gate_code.is_empty() {
            self.run_gate(&gate_code)?;
        }
        let queued = std::mem::take(&mut self.pending_launches);
        for pl in queued {
            let p = &self.plans[&pl.key];
            let mut b = launch(self.queue, p.function);
            for &(row, at) in &p.scratch_parts {
                b = b.buffer_at(row, &self.scratch.as_ref().expect("the arena").0, at);
            }
            for (row, bytes) in &p.args {
                b = b.bytes(row, bytes);
            }
            for &(row, bytes) in &p.locals {
                b = b.local(row, bytes);
            }
            for &(row, a) in pl.buffers.iter().filter(|(_, a)| *a != Arg::Scratch) {
                let (buf, off) = self.bind(a)?;
                b = b.buffer_at(row, buf, off);
            }
            b.run_indirect(self.control()?, 4 * u64::from(pl.counts), &p.groups, &p.threads)?;
        }
        Ok(())
    }

    /// Whether `code` stores to any `counts..counts+3` slot currently queued in `pending_launches`.
    fn writes_pending_counts(&self, code: &[u32]) -> bool {
        if self.pending_launches.is_empty() {
            return false;
        }
        let mut i = 0;
        while i < code.len() {
            if code[i] == gate::STORE {
                let dst = code[i + 1];
                if self.pending_launches.iter().any(|pl| dst >= pl.counts && dst < pl.counts + 3) {
                    return true;
                }
            }
            i += if matches!(code[i], gate::CONST | gate::LOAD | gate::STORE) { 2 } else { 1 };
        }
        false
    }

    /// A runtime launch of `name`, `groups` groups (or as the gate wrote them).
    fn runtime_launch(&mut self, name: &str, args: &[u32], buffers: &[(&str, Arg)], groups: u64, pre: &[u32], gated: Option<Gated>) -> Result<(), String> {
        if !self.pending_launches.is_empty() {
            self.flush_pending()?;
        }
        let added = Self::build_gate_code(None, pre, gated.as_ref(), &[groups], &[])?;
        if self.pending_gate.len() + added.len() > gate::MAX_WORDS {
            self.flush_pending()?;
        }
        let mut code = std::mem::take(&mut self.pending_gate);
        code.extend(added);
        let f = runtime()?.function(name)?;
        if let Some(g) = gated {
            if !code.is_empty() {
                let gate_tail = runtime()?.function("uglycl_gate_tail")?;
                let can_tail = self.queue.new_bind_context(gate_tail).tails(f);
                if can_tail {
                    let (block_idx, at) = self.stage_gate(&code)?;
                    self.gates += 1;
                    let gate_args = [code.len() as u32, self.words, g.counts];
                    let control = self.control()?;
                    let code_buf = &self.code[block_idx];
                    let mut bound = Vec::with_capacity(buffers.len());
                    for &(row, a) in buffers {
                        let (b, off) = self.bind(a)?;
                        bound.push((row, b, off));
                    }
                    let q: &ComputeQueue = self.queue;
                    return launch(q, gate_tail)
                        .bytes("args", bytemuck_words(&gate_args))
                        .buffer_at("code", code_buf, 4 * at as u64)
                        .buffer("control", control)
                        .run_tailed(
                            &[1],
                            &[1],
                            f,
                            || {
                                let mut l = launch(q, f).bytes("args", bytemuck_words(args));
                                for (row, b, off) in bound {
                                    l = l.buffer_at(row, b, off);
                                }
                                l
                            },
                            control,
                            4 * u64::from(g.counts),
                            &[groups],
                            &[THREADS],
                        );
                }
                self.run_gate(&code)?;
            }
            let mut l = launch(self.queue, f).bytes("args", bytemuck_words(args));
            for &(row, a) in buffers {
                let (b, off) = self.bind(a)?;
                l = l.buffer_at(row, b, off);
            }
            l.run_indirect(self.control()?, 4 * u64::from(g.counts), &[groups], &[THREADS])
        } else {
            if !code.is_empty() {
                self.run_gate(&code)?;
            }
            let mut l = launch(self.queue, f).bytes("args", bytemuck_words(args));
            for &(row, a) in buffers {
                let (b, off) = self.bind(a)?;
                l = l.buffer_at(row, b, off);
            }
            l.run(&[groups], &[THREADS])
        }
    }

    /// The buffer of a library operator's row (bound from its start: the library's calls take no offset).
    fn whole(&self, buffers: &[(&'static str, Arg)], row: &str) -> Result<&Buffer, String> {
        let a = buffers.iter().find(|(r, _)| *r == row).ok_or_else(|| format!("no #:{row}"))?.1;
        match self.bind(a)? {
            (b, 0) => Ok(b),
            _ => Err(format!("#:{row}: the library takes a buffer from its start, not a word")),
        }
    }
}

/// `u32`s as their bytes.
fn bytemuck_words(w: &[u32]) -> &[u8] {
    // SAFETY: a `u32`'s bytes are all initialized; `u8` has no alignment.
    unsafe { std::slice::from_raw_parts(w.as_ptr().cast::<u8>(), std::mem::size_of_val(w)) }
}

fn word(v: i64, what: &str) -> Result<u32, String> {
    gate::word(v, what)
}

impl Launcher for DeviceRun<'_> {
    fn begin(&mut self, layout: &Layout) -> Result<(), String> {
        self.words = layout.control.len() as u32;
        self.device_control = layout.device;
        self.control = if layout.device { Some(buffer_of(&layout.control)?) } else { None };
        let mut kept_rooms = self.kept.as_mut().map(|k| std::mem::take(&mut k.rooms)).unwrap_or_default();
        kept_rooms.resize_with(layout.rooms.len().max(kept_rooms.len()), || None);
        self.rooms = layout
            .rooms
            .iter()
            .zip(kept_rooms.iter_mut())
            .map(|(r, k)| match k.take() {
                Some((b, bytes)) if bytes >= r.bytes => Ok((b, bytes)),
                _ => alloc::<u8>(r.bytes as usize).map(|b| (b, r.bytes)),
            })
            .collect::<Result<_, String>>()?;
        let mut kept_bufs = self.kept.as_mut().map(|k| std::mem::take(&mut k.buffers)).unwrap_or_default();
        kept_bufs.resize_with(layout.buffers.len().max(kept_bufs.len()), || None);
        self.buffers = layout
            .buffers
            .iter()
            .zip(kept_bufs.iter_mut())
            .map(|(&bytes, k)| {
                let bytes = bytes.max(16);
                match k.take() {
                    Some((b, have)) if have >= bytes => Ok((b, have)),
                    _ => alloc::<u8>(bytes as usize).map(|b| (b, bytes)),
                }
            })
            .collect::<Result<_, String>>()?;
        self.slots = layout.queues.iter().map(|&(_, cap)| alloc::<u32>(cap as usize).map(|b| (b, cap))).collect::<Result<_, _>>()?;
        self.queues_at = layout.queues.iter().map(|q| q.0).collect();
        self.sels = vec![None; layout.sels];
        Ok(())
    }

    fn batch(&self, done: u64) -> u64 {
        match self.batch_fn {
            Some(f) => f(done),
            None => done.max(1),
        }
    }

    fn gate(&mut self, code: &[u32]) -> Result<(), String> {
        if self.writes_pending_counts(code) || self.pending_gate.len() + code.len() > gate::MAX_WORDS {
            self.flush_pending()?;
        }
        self.pending_gate.extend_from_slice(code);
        Ok(())
    }

    fn launch(&mut self, l: &Launch) -> Result<(), String> {
        let k = l.kernel;
        let key = (l.site, l.scalars.iter().map(|&(_, v)| v).collect::<Vec<i64>>());
        if !self.plans.contains_key(&key) {
            let s = shape(k, l.scalars)?;
            let look = |n: &str| s.known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
            let mut scratch_parts = Vec::new();
            let mut scratch_need = 0u64;
            let arena = |row: &str| l.buffers.iter().any(|&(r, a)| r == row && a == Arg::Scratch);
            for r in k.rows.iter().filter(|r| r.access == "SCRATCH" && arena(r.name)) {
                let n: i64 = RowExpr::parse(r.bounds)?.eval(&look).map_err(|e| format!("its SCRATCH {}: {e}", r.name))?.iter().product();
                let each = rerail_ukl::declared::size_of(r.ty).ok_or_else(|| format!("its SCRATCH row {} of {}", r.name, r.ty))?;
                scratch_parts.push((r.name, scratch_need));
                scratch_need = (scratch_need + u64::try_from(n).map_err(|_| format!("its SCRATCH {} of {n}", r.name))? * u64::from(each)).div_ceil(SCRATCH_ALIGN) * SCRATCH_ALIGN;
            }
            let mut args = Vec::new();
            let mut locals = Vec::new();
            for r in k.rows {
                match r.access {
                    "ARGS" => args.push((r.name, args_bytes(self.structs, r.ty, &s.known)?)),
                    "RWLOCAL" | "LOCAL" => {
                        let n: i64 = RowExpr::parse(r.bounds)?.eval(&look)?.iter().product();
                        let each = rerail_ukl::declared::size_of(r.ty).or_else(|| self.structs.iter().find(|st| st.name == r.ty).and_then(|st| st.size())).ok_or_else(|| format!("its {} row {} of {}", r.access, r.name, r.ty))?;
                        locals.push((r.name, n as u64 * u64::from(each)));
                    }
                    _ => {}
                }
            }
            let function = (self.kernels)(k.name)?;
            self.plans.insert(key.clone(), PlannedLaunch { function, groups: s.groups, threads: s.threads, known: s.known, args, locals, scratch_parts, scratch_need });
        }
        let scratch_need = self.plans[&key].scratch_need;
        if scratch_need > self.scratch_bytes() {
            self.flush_pending()?;
            if let Some((old, _)) = self.scratch.take() {
                self.keep.push(old);
            }
            self.scratch = Some((alloc::<u8>(scratch_need as usize)?, scratch_need));
        }

        let touches_control = l.buffers.iter().any(|(_, a)| matches!(a, Arg::Control(_)));
        let can_tail = if !l.again && l.gated.is_some() && self.profile.is_none() {
            let gate_tail = runtime()?.function("uglycl_gate_tail")?;
            let f = self.plans[&key].function;
            self.queue.new_bind_context(gate_tail).tails(f)
        } else {
            false
        };

        if !l.again {
            if let Some(g) = &l.gated {
                let code = {
                    let p = &self.plans[&key];
                    Self::build_gate_code(Some(k), l.pre, Some(g), &p.groups, &p.known)?
                };
                if can_tail {
                    if !self.pending_launches.is_empty() || self.pending_gate.len() + code.len() > gate::MAX_WORDS {
                        self.flush_pending()?;
                    }
                    let mut full_code = std::mem::take(&mut self.pending_gate);
                    full_code.extend_from_slice(&code);
                    let gate_tail = runtime()?.function("uglycl_gate_tail")?;
                    let (block_idx, at) = self.stage_gate(&full_code)?;
                    self.gates += 1;
                    let gate_args = [full_code.len() as u32, self.words, g.counts];
                    let control = self.control()?;
                    let code_buf = &self.code[block_idx];
                    let p = &self.plans[&key];
                    let mut bound = Vec::with_capacity(l.buffers.len());
                    for &(row, a) in l.buffers.iter().filter(|(_, a)| *a != Arg::Scratch) {
                        let (buf, off) = self.bind(a)?;
                        bound.push((row, buf, off));
                    }
                    let q: &ComputeQueue = self.queue;
                    let scratch_buf = self.scratch.as_ref().map(|s| &s.0);
                    return launch(q, gate_tail)
                        .bytes("args", bytemuck_words(&gate_args))
                        .buffer_at("code", code_buf, 4 * at as u64)
                        .buffer("control", control)
                        .run_tailed(
                            &[1],
                            &[1],
                            p.function,
                            || {
                                let mut b = launch(q, p.function);
                                for &(row, at) in &p.scratch_parts {
                                    b = b.buffer_at(row, scratch_buf.expect("the arena"), at);
                                }
                                for (row, bytes) in &p.args {
                                    b = b.bytes(row, bytes);
                                }
                                for &(row, bytes) in &p.locals {
                                    b = b.local(row, bytes);
                                }
                                for (row, buf, off) in bound {
                                    b = b.buffer_at(row, buf, off);
                                }
                                b
                            },
                            control,
                            4 * u64::from(g.counts),
                            &p.groups,
                            &p.threads,
                        );
                }
                if self.profile.is_none()
                    && !touches_control
                    && !self.writes_pending_counts(&code)
                    && !self.pending_launches.iter().any(|pl| pl.counts == g.counts)
                {
                    if self.pending_gate.len() + code.len() > gate::MAX_WORDS {
                        self.flush_pending()?;
                    }
                    self.pending_gate.extend_from_slice(&code);
                    self.pending_launches.push(PendingIndirect { key, buffers: l.buffers.to_vec(), counts: g.counts });
                    return Ok(());
                }
                if !self.pending_launches.is_empty() || self.pending_gate.len() + code.len() > gate::MAX_WORDS {
                    self.flush_pending()?;
                }
                let mut full_code = std::mem::take(&mut self.pending_gate);
                full_code.extend_from_slice(&code);
                if !full_code.is_empty() {
                    self.run_gate(&full_code)?;
                }
            } else {
                if !self.pending_launches.is_empty() || self.pending_gate.len() + l.pre.len() > gate::MAX_WORDS {
                    self.flush_pending()?;
                }
                let mut full_code = std::mem::take(&mut self.pending_gate);
                full_code.extend_from_slice(l.pre);
                if !full_code.is_empty() {
                    self.run_gate(&full_code)?;
                }
            }
        } else {
            self.flush_pending()?;
        }

        let p = &self.plans[&key];
        let mut b = launch(self.queue, p.function);
        for &(row, at) in &p.scratch_parts {
            b = b.buffer_at(row, &self.scratch.as_ref().expect("the arena").0, at);
        }
        for (row, bytes) in &p.args {
            b = b.bytes(row, bytes);
        }
        for &(row, bytes) in &p.locals {
            b = b.local(row, bytes);
        }
        for &(row, a) in l.buffers.iter().filter(|(_, a)| *a != Arg::Scratch) {
            let (buf, off) = self.bind(a)?;
            b = b.buffer_at(row, buf, off);
        }
        let res = match &l.gated {
            Some(g) => b.run_indirect(self.control()?, 4 * u64::from(g.counts), &p.groups, &p.threads),
            None => b.run(&p.groups, &p.threads),
        };
        res?;
        if let Some(hook) = self.profile.as_deref_mut() {
            let t0 = std::time::Instant::now();
            let ev = self.queue.flush();
            ev.await_()?;
            hook(k.name, ev.gpu_seconds(), t0.elapsed().as_secs_f64());
        }
        Ok(())
    }

    fn runtime(&mut self, op: &Runtime, pre: &[u32], gated: Option<Gated>) -> Result<(), String> {
        match *op {
            Runtime::Seed { queue, from, count } => {
                let (cap, at) = (self.slots[queue].1, self.queues_at[queue]);
                let groups = u64::from(cap.max(1)).div_ceil(THREADS);
                self.runtime_launch("uglycl_seed", &[count, cap], &[("from", from), ("slots", Arg::QueueSlots(queue)), ("control", Arg::Control(at))], groups, pre, gated)
            }
            Runtime::KindCount { kinds, n, base, arms } => {
                let groups = u64::from(n.max(1)).div_ceil(THREADS);
                self.runtime_launch("uglycl_kind_count", &[n, base, arms], &[("kinds", kinds), ("control", Arg::Control(0))], groups, pre, gated)
            }
            Runtime::Fill { target, words, value } => {
                let groups = u64::from(words.max(1)).div_ceil(THREADS);
                self.runtime_launch("uglycl_fill", &[words, value], &[("out", target)], groups, pre, gated)
            }
            Runtime::KindScatter { kinds, n, base, arms, sel } => {
                // The items' buffer, as large as the most items a launch by kind of it has had.
                if self.sels[sel].as_ref().is_none_or(|(_, most)| *most < n) {
                    if let Some((old, _)) = self.sels[sel].take() {
                        self.keep.push(old);
                    }
                    self.sels[sel] = Some((alloc::<u32>(n as usize)?, n));
                }
                let groups = u64::from(n.max(1)).div_ceil(THREADS);
                self.runtime_launch("uglycl_kind_scatter", &[n, base, arms], &[("kinds", kinds), ("control", Arg::Control(0)), ("sel", Arg::Sel(sel))], groups, pre, gated)
            }
        }
    }

    fn library(&mut self, op: &'static Declared, buffers: &[(&'static str, Arg)], scalars: &[(&'static str, i64)]) -> Result<(), String> {
        self.flush_pending()?;
        let scalar = |n: &str| -> Result<u32, String> { word(scalars.iter().find(|(m, _)| *m == n).ok_or_else(|| format!("no #:{n}"))?.1, n) };
        let q: &ComputeQueue = self.queue;
        match op.name {
            "scan" => library::scan_exclusive_u32(q, self.whole(buffers, "in")?, self.whole(buffers, "out")?, scalar("n")?),
            "segmented-scan" => {
                let (n, segments) = (scalar("n")?, scalar("segments")?);
                let scanned = alloc::<u32>(n as usize + 1)?;
                library::scan_exclusive_u32(q, self.whole(buffers, "in")?, &scanned, n)?;
                launch(q, runtime()?.function("uglycl_segment_fix")?)
                    .bytes("args", bytemuck_words(&[n, segments]))
                    .buffer("scanned", &scanned)
                    .buffer("offsets", self.whole(buffers, "offsets")?)
                    .buffer("out", self.whole(buffers, "out")?)
                    .run(&[u64::from(n.max(1)).div_ceil(THREADS)], &[THREADS])?;
                self.keep.push(scanned);
                Ok(())
            }
            "compact" => library::compact_u32(q, self.whole(buffers, "values")?, self.whole(buffers, "flags")?, self.whole(buffers, "out")?, self.whole(buffers, "offsets")?, scalar("n")?),
            "histogram" => library::histogram::<u32>(q, self.whole(buffers, "codes")?, self.whole(buffers, "offsets")?, scalar("parts")?, scalar("width")?, self.whole(buffers, "h")?, self.whole(buffers, "bad")?),
            "radix-sort" => {
                // An even count of 8-bit passes leaves the rows where they were (`Sorted::InPlace`).
                let bits = scalar("bits")?;
                if bits == 0 || !bits.is_multiple_of(16) || bits > 32 {
                    return Err(format!("#:bits {bits}: a sort's bits are 16 or 32 (its passes, 8 bits each, end in its keys)"));
                }
                let sorted = library::radix_sort_pairs::<u32>(q, self.whole(buffers, "keys")?, self.whole(buffers, "values")?, self.whole(buffers, "tmpKeys")?, self.whole(buffers, "tmpValues")?, scalar("n")?, bits)?;
                if sorted != library::Sorted::InPlace {
                    return Err("the sort ended in its temporaries".into());
                }
                Ok(())
            }
            other => Err(format!("no library operator {other}")),
        }
    }

    fn end(&mut self) -> Result<Vec<u32>, String> {
        self.flush_pending()?;
        self.queue.flush().await_()?;
        self.keep.clear();
        let control = if self.device_control { read::<u32>(self.control()?, self.words as usize) } else { Vec::new() };
        if let Some(k) = self.kept.as_mut() {
            k.rooms = std::mem::take(&mut self.rooms).into_iter().map(Some).collect();
            k.buffers = std::mem::take(&mut self.buffers).into_iter().map(Some).collect();
        }
        Ok(control)
    }

    fn park(&mut self, slots: &[u32]) -> Result<Vec<u32>, String> {
        self.flush_pending()?;
        self.queue.flush().await_()?;
        let control = read::<u32>(self.control()?, self.words as usize);
        slots.iter().map(|&s| control.get(s as usize).copied().ok_or_else(|| format!("a park reads control word {s} of {}", self.words))).collect()
    }

    fn grow(&mut self, room: usize, bytes: u64, keep: u64) -> Result<(), String> {
        self.flush_pending()?;
        let grown = alloc::<u8>(bytes as usize)?;
        let words = word(i64::try_from(keep / 4).map_err(|_| "a room's kept bytes")?, "a room's kept words")?;
        if words > 0 {
            launch(self.queue, runtime()?.function("uglycl_grow")?)
                .bytes("args", bytemuck_words(&[words]))
                .buffer("from", &self.rooms[room].0)
                .buffer("to", &grown)
                .run(&[u64::from(words).div_ceil(THREADS)], &[THREADS])?;
        }
        let (old, _) = std::mem::replace(&mut self.rooms[room], (grown, bytes));
        self.keep.push(old);
        Ok(())
    }
}
