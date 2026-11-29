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

/// The names a launch of `k` knows: the scalars it is passed, then each tuneable not passed at its default, and each
/// solved name its row gives (`SOLVE`), as the rows order them.
fn knowns(k: &'static Declared, scalars: &[(&'static str, i64)]) -> Result<Vec<(&'static str, i64)>, String> {
    let mut known: Vec<(&'static str, i64)> = scalars.to_vec();
    // A row may name one after it: turns until nothing more is learned.
    for _ in 0..k.rows.len() + 1 {
        let mut learned = false;
        for r in k.rows.iter().filter(|r| matches!(r.access, "TUNE" | "SOLVE")) {
            if known.iter().any(|(n, _)| *n == r.name) {
                continue;
            }
            let look = |n: &str| known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
            if let Ok(v) = RowExpr::parse(r.bounds).and_then(|e| e.eval(&look))
                && let [v] = v[..]
            {
                known.push((r.name, v));
                learned = true;
            }
        }
        if !learned {
            break;
        }
    }
    Ok(known)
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
        if t.starts_with("float") || t == "double" {
            return Err(format!("{ty}'s field {f} is a {t}: a launch's scalars are integers"));
        }
        out[at..at + bytes].copy_from_slice(&v.to_le_bytes()[..bytes]);
    }
    Ok(out)
}

/// A program's rooms between its runs: each one's buffer and bytes, taken by the next run (`DeviceRun::keeping`)
/// where it is as large as that run's room.
#[derive(Default)]
pub struct KeptRooms(Vec<Option<(Buffer, u64)>>);

impl KeptRooms {
    /// Room `r`'s buffer, kept from the last run.
    pub fn room(&self, r: usize) -> Option<&Buffer> {
        self.0.get(r)?.as_ref().map(|k| &k.0)
    }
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
    rooms: Vec<(Buffer, u64)>,
    kept: Option<&'a mut KeptRooms>,
    /// The scratch's arena and its bytes.
    scratch: Option<(Buffer, u64)>,
    slots: Vec<(Buffer, u32)>,
    queues_at: Vec<u32>,
    sels: Vec<Option<(Buffer, u32)>>,
    /// The gate's programs' blocks, and the `u32`s used of the last.
    code: Vec<Buffer>,
    code_used: usize,
    /// What the run's launches bind that it made, kept until they have run (`end`).
    keep: Vec<Buffer>,
    /// Each gate run, as `rerail_uglycl::run`'s report counts them, and the launches made.
    pub gates: u64,
}

impl<'a> DeviceRun<'a> {
    pub fn new(queue: &'a mut ComputeQueue, kernels: &'a dyn Fn(&str) -> Result<&'static ComputeFunction, String>, structs: &'static [DeclaredStruct], params: Vec<Option<&'a BufferRef>>) -> Self {
        DeviceRun { queue, kernels, structs, params, control: None, words: 0, rooms: Vec::new(), kept: None, scratch: None, slots: Vec::new(), queues_at: Vec::new(), sels: Vec::new(), code: Vec::new(), code_used: 0, keep: Vec::new(), gates: 0 }
    }

    /// The run, its rooms taken from `kept` where large enough, and given back to it at the end.
    pub fn keeping(mut self, kept: &'a mut KeptRooms) -> Self {
        self.kept = Some(kept);
        self
    }

    /// Room `r`'s buffer (after `begin`).
    pub fn room(&self, r: usize) -> Option<&Buffer> {
        self.rooms.get(r).map(|r| &r.0)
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
            Arg::Room(r) => (&self.rooms[r].0, 0),
            Arg::QueueSlots(q) => (&self.slots[q].0, 0),
            Arg::Sel(s) => (&self.sels[s].as_ref().ok_or("a launch by kind's items before its scatter")?.0, 0),
            Arg::Control(at) => (self.control()?, 4 * u64::from(at)),
            Arg::Word(_) | Arg::QueueControl(_) => return Err(format!("{a:?}: the lowering binds it as control words")),
            Arg::Scratch => return Err("a scratch row is bound by its launch, from the arena".into()),
        })
    }

    /// The gate's `code`, checked (its depth, and every slot it names a control word of the run's), written into a
    /// block of its own, and run by one thread.
    fn run_gate(&mut self, code: &[u32]) -> Result<(), String> {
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
        let block = self.code.last().expect("a block");
        let at = self.code_used;
        // SAFETY: the block holds `CODE_BLOCK` words, and these, past every program written before, no launch reads
        // yet.
        unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), block.contents().cast::<u32>().add(at), code.len()) };
        // A program's start at a multiple of 4 words (a buffer's offset is aligned).
        self.code_used += code.len().div_ceil(4) * 4;
        self.gates += 1;
        let args = [code.len() as u32, self.words];
        launch(self.queue, runtime()?.function("uglycl_gate")?)
            .bytes("args", bytemuck_words(&args))
            .buffer_at("code", block, 4 * at as u64)
            .buffer("control", self.control()?)
            .run(&[1], &[1])
    }

    /// The gate's code a launch runs first: `pre`, then where it is gated its counts (`gate::counts`).
    fn gate_for(&mut self, kernel: Option<&'static Declared>, pre: &[u32], gated: Option<&Gated>, most: &[u64], known: &[(&'static str, i64)]) -> Result<(), String> {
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
        if code.is_empty() { Ok(()) } else { self.run_gate(&code) }
    }

    /// A runtime launch of `name`, `groups` groups (or as the gate wrote them).
    fn runtime_launch(&mut self, name: &str, args: &[u32], buffers: &[(&str, Arg)], groups: u64, pre: &[u32], gated: Option<Gated>) -> Result<(), String> {
        self.gate_for(None, pre, gated.as_ref(), &[groups], &[])?;
        let f = runtime()?.function(name)?;
        let mut l = launch(self.queue, f).bytes("args", bytemuck_words(args));
        for &(row, a) in buffers {
            let (b, off) = self.bind(a)?;
            l = l.buffer_at(row, b, off);
        }
        match gated {
            Some(g) => l.run_indirect(self.control()?, 4 * u64::from(g.counts), &[groups], &[THREADS]),
            None => l.run(&[groups], &[THREADS]),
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
        self.control = Some(buffer_of(&layout.control)?);
        let mut kept = self.kept.as_mut().map(|k| std::mem::take(&mut k.0)).unwrap_or_default();
        kept.resize_with(layout.rooms.len().max(kept.len()), || None);
        self.rooms = layout
            .rooms
            .iter()
            .zip(kept.iter_mut())
            .map(|(r, k)| match k.take() {
                Some((b, bytes)) if bytes >= r.bytes => Ok((b, bytes)),
                _ => alloc::<u8>(r.bytes as usize).map(|b| (b, r.bytes)),
            })
            .collect::<Result<_, String>>()?;
        self.slots = layout.queues.iter().map(|&(_, cap)| alloc::<u32>(cap as usize).map(|b| (b, cap))).collect::<Result<_, _>>()?;
        self.queues_at = layout.queues.iter().map(|q| q.0).collect();
        self.sels = vec![None; layout.sels];
        Ok(())
    }

    fn gate(&mut self, code: &[u32]) -> Result<(), String> {
        self.run_gate(code)
    }

    fn launch(&mut self, l: &Launch) -> Result<(), String> {
        let k = l.kernel;
        let s = shape(k, l.scalars)?;
        if !l.again {
            self.gate_for(Some(k), l.pre, l.gated.as_ref(), &s.groups, &s.known)?;
        }
        // Its scratch rows' parts of the arena, grown to the most a launch has taken (the old one kept to the end:
        // the launches before bind it).
        let look = |n: &str| s.known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
        let mut parts = Vec::new();
        let mut need = 0u64;
        for r in k.rows.iter().filter(|r| r.access == "SCRATCH") {
            let n: i64 = RowExpr::parse(r.bounds)?.eval(&look).map_err(|e| format!("its SCRATCH {}: {e}", r.name))?.iter().product();
            let each = rerail_ukl::declared::size_of(r.ty).ok_or_else(|| format!("its SCRATCH row {} of {}", r.name, r.ty))?;
            parts.push((r.name, need));
            need = (need + u64::try_from(n).map_err(|_| format!("its SCRATCH {} of {n}", r.name))? * u64::from(each)).div_ceil(SCRATCH_ALIGN) * SCRATCH_ALIGN;
        }
        if need > self.scratch_bytes() {
            if let Some((old, _)) = self.scratch.take() {
                self.keep.push(old);
            }
            self.scratch = Some((alloc::<u8>(need as usize)?, need));
        }
        let f = (self.kernels)(k.name)?;
        let mut b = launch(self.queue, f);
        for (row, at) in parts {
            b = b.buffer_at(row, &self.scratch.as_ref().expect("the arena").0, at);
        }
        for r in k.rows {
            match r.access {
                "ARGS" => b = b.bytes(r.name, &args_bytes(self.structs, r.ty, &s.known)?),
                "RWLOCAL" | "LOCAL" => {
                    let look = |n: &str| s.known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
                    let n: i64 = RowExpr::parse(r.bounds)?.eval(&look)?.iter().product();
                    let each = rerail_ukl::declared::size_of(r.ty).ok_or_else(|| format!("its {} row {} of {}", r.access, r.name, r.ty))?;
                    b = b.local(r.name, n as u64 * u64::from(each));
                }
                _ => {}
            }
        }
        for &(row, a) in l.buffers.iter().filter(|(_, a)| *a != Arg::Scratch) {
            let (buf, off) = self.bind(a)?;
            b = b.buffer_at(row, buf, off);
        }
        match &l.gated {
            Some(g) => b.run_indirect(self.control()?, 4 * u64::from(g.counts), &s.groups, &s.threads),
            None => b.run(&s.groups, &s.threads),
        }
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
        self.queue.flush().await_()?;
        self.keep.clear();
        let control = read::<u32>(self.control()?, self.words as usize);
        if let Some(k) = self.kept.as_mut() {
            k.0 = std::mem::take(&mut self.rooms).into_iter().map(Some).collect();
        }
        Ok(control)
    }

    fn park(&mut self, slots: &[u32]) -> Result<Vec<u32>, String> {
        self.queue.flush().await_()?;
        let control = read::<u32>(self.control()?, self.words as usize);
        slots.iter().map(|&s| control.get(s as usize).copied().ok_or_else(|| format!("a park reads control word {s} of {}", self.words))).collect()
    }

    fn grow(&mut self, room: usize, bytes: u64, keep: u64) -> Result<(), String> {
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
