//! The delta executor's device (decision 0736, E3): `rerail_delta_exec::op::Kernels` on the process's device, any
//! backend (`rerail_gpu::shared`: Metal, CUDA, HIP, OpenCL, or the CPU's, on its vector path with
//! `RERAIL_CPU_EXEC=vec`). The executor pins a launch and drives its version's phases; this crate makes the launch's
//! device descriptor table (E2), hands it to the launch's fence (E1), compiles the version's UKL once a program and
//! runs the launch's phases as one command (`OnDevice::program`): each phase's count kernel sizes its dispatch, which
//! is indirect, with no wait for the host between phases.
//!
//! A version's kernels take the same arguments, by name: `t`, the device table (read with `gens::DESC_READS`);
//! `slots`, the slots' block ids; `p`, the params' bytes; `ph`, the phase (`PhaseP`); `ctl`, the launch's control
//! words; and `meter`, its slots' capacities, needs and fronts (`<ukl/delta/op.h>`). `PRELUDE` comes before the
//! version's source.
//!
//! `Gpu::host` runs in the host's memory domain (each block read in place: unified memory, the CPU's); `Gpu::discrete`
//! in a device domain of its own (1 and up), each block a replica there (`region::DeviceCopy`, placed by
//! `Gpu::replicate`), the table's own block too (`gens::device_table_in`).

#![cfg(any(target_os = "macos", target_os = "linux", windows))]

use rerail_blocks::ledger::Fence;
use rerail_delta_exec::dir::{BlockId, Directory, Launch};
use rerail_delta_exec::op::{DevicePhase, Devices, Guard, Instance, Kernels, MAX_GUARD, MAX_SLOTS, Meter, OnDevice};
use rerail_gpu::device::{Buffer, ComputeQueue, Device, alloc_uninitialized_array_sync, transfer_to_host_sync};
use rerail_gpu::kernels::{Program, launch};
use rerail_gpu::shared::Shared;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// What every version's source starts with, and the program text it is part of: the executor's (`ukl::PRELUDE`,
/// `ukl::program_text`), one definition with the CPU's programs' texts (`ukl-sources`).
pub use rerail_delta_exec::ukl::{PRELUDE, program_text};

/// A kernel's phase argument: the phase, whether an item is a threadgroup's, and the launch's width: its instances, and
/// each one's slots and params' bytes (`<ukl/delta/op.h>`'s wide launch).
#[repr(C)]
#[derive(Clone, Copy)]
struct PhaseP {
    k: u32,
    group: u32,
    w: u32,
    ns: u32,
    ps: u32,
    pad: u32,
}

// SAFETY: u32s, no padding.
unsafe impl rerail_gpu::Pod for PhaseP {}

/// The phases a launch runs at most, and the control words (`<ukl/delta/op.h>`: `DELTA_PHASES`, `DELTA_CTL_WORDS`:
/// each phase's count, whether it runs, its grid, its turns run).
const PHASES: usize = 32;
const _: () = assert!(rerail_delta_exec::op::INDEX_PHASE as usize == PHASES - 1, "the index phase is the last slot");
const CTL_WORDS: usize = 6 * PHASES;
const TURNS_AT: usize = 5 * PHASES;
/// The meter's words: each slot's capacity, need and front, the refusal and whether it overflowed; then the control
/// words, after it in the launch's one state buffer.
const METER_WORDS: usize = 4 * MAX_SLOTS + 2;
/// A fault word's refusal of the launch's data (`ukl/delta/op.h`'s `DELTA_REFUSED`, AD-002).
const DELTA_REFUSED: u32 = 0x8000_0000;
const CTL_AT: usize = METER_WORDS.next_multiple_of(16);
const STATE_WORDS: usize = CTL_AT + CTL_WORDS;
/// A wide launch's instances at most, and each phase's words past every instance's state: its whole grid and the
/// prefix of the instances' grids (`<ukl/delta/op.h>`'s `DELTA_MAX_WIDE`, `DELTA_WIDE_WORDS`).
pub const MAX_WIDE: usize = 32;
const WIDE_WORDS: usize = 4 + MAX_WIDE;
const _: () = assert!(MAX_WIDE == rerail_delta_exec::op::MAX_WIDE, "the executor's and the kernels' widths");
const _: () = assert!(MAX_SLOTS == 30, "the prelude's grid kernel reads the meter at 3 * 30");

/// The threads of a threadgroup a phase of lanes runs in, and of a phase whose item is a threadgroup's
/// (`<ukl/delta/op.h>`'s `DELTA_TG`): on a GPU, 64; on the CPU, one SIMD group of the processor's natural width, the
/// groups its kernels' Rust runs (`rerail_ukl_vec::rs::kernel_group`), every launch's (its count and `again` kernels'
/// too: their threads but the first return at once). That is `rerail_ukl_rust::cpu_group`: 8 lanes on aarch64 (two
/// NEON registers) and on x86-64 with AVX2 (one ymm), 16 with AVX-512 (one zmm, decision 0747).
const GROUP: u32 = rerail_delta_exec::ukl::GPU_GROUP;

/// The CPU's group on this processor (`rerail_ukl_rust::cpu_group`).
pub fn cpu_group() -> u32 {
    rerail_ukl_rust::cpu_group()
}

/// A group's threads on `device`.
fn group_on(device: &Device) -> u32 {
    if matches!(device, Device::Cpu(_)) { cpu_group() } else { GROUP }
}


/// The process's device, as the executor's `Kernels`, in one memory domain.
pub struct Gpu {
    shared: &'static Shared,
    domain: u32,
    /// Whether its blocks are made in the device's own memory, which the host addresses too (`memory`): a managed
    /// device's (the driver moves the pages), or any device's where `RERAIL_DEVICE_MEMORY=device` says so.
    in_memory: bool,
    /// Its open batch (AD-001): the command a run's launches are queued into, shared with each launch bound on it.
    batch: Rc<RefCell<Option<Batch>>>,
}

/// A batch's command (AD-001): its queue, its words (`<ukl/delta/op.h>`'s `BATCH_*`: the stop word, each launch's
/// skipped word, the fronts table, the launches' maps), the launches queued, each written block's place in the fronts
/// table, and the next map's first word.
struct Batch {
    q: ComputeQueue,
    words: Buffer,
    launches: u32,
    fronts: HashMap<u32, u32>,
    maps_at: u32,
}

/// `<ukl/delta/op.h>`'s batch words.
/// The run's answer (AD-003 A3): its refusal word, the refusal's reason, the launches run.
const ANSWER_REFUSAL_AT: usize = 0;
const ANSWER_REASON_AT: usize = 1;
const ANSWER_LAUNCHES_AT: usize = 2;
const BATCH_SKIPPED_AT: usize = 8;
const BATCH_LAUNCHES: usize = 64;
const BATCH_FRONTS_AT: usize = BATCH_SKIPPED_AT + BATCH_LAUNCHES;
const BATCH_FRONTS: usize = 4096;
const BATCH_MAPS_AT: usize = BATCH_FRONTS_AT + BATCH_FRONTS;
const BATCH_WORDS: usize = BATCH_MAPS_AT + BATCH_LAUNCHES * MAX_WIDE * MAX_SLOTS;

/// A launch's batch argument (`<ukl/delta/op.h>`'s `BatchP`).
#[repr(C)]
#[derive(Clone, Copy)]
struct BatchP {
    w: u32,
    ns: u32,
    launch: u32,
    map_at: u32,
}

// SAFETY: u32s, no padding.
unsafe impl rerail_gpu::Pod for BatchP {}

/// A guarded launch's guard (`<ukl/delta/op.h>`'s `delta_guard`): the control block's id, its words, which are
/// negated (a bit each), the launch's width, and each word's place.
#[repr(C)]
#[derive(Clone, Copy)]
struct GuardP {
    ctl: u32,
    n: u32,
    negated: u32,
    w: u32,
    words: [u32; MAX_GUARD],
}

// SAFETY: u32s, no padding.
unsafe impl rerail_gpu::Pod for GuardP {}

impl GuardP {
    fn of(g: &Guard, w: usize) -> GuardP {
        let mut words = [0u32; MAX_GUARD];
        let mut negated = 0u32;
        for (k, &(at, neg)) in g.words.iter().take(MAX_GUARD).enumerate() {
            words[k] = at;
            negated |= u32::from(neg) << k;
        }
        GuardP { ctl: g.ctl.0, n: g.words.len().min(MAX_GUARD) as u32, negated, w: w as u32, words }
    }
}

impl Gpu {
    /// The process's device in the host's memory domain (0): each block read where it lies.
    pub fn host() -> Option<Gpu> {
        Some(Gpu { shared: rerail_gpu::shared::get()?, domain: 0, in_memory: false, batch: Rc::default() })
    }

    /// The process's device, in the memory domain its memory calls for (AD-003's residency,
    /// `rerail_gpu::device::MemoryKind`): the host's (0) for unified and managed memory, each block read where it lies;
    /// one of its own (1) for a card with memory of its own, each block a replica there, born where its writer runs.
    /// `RERAIL_DEVICE_MEMORY=replicas` takes a domain of its own on any device (0440 step 10's gate: the replicas'
    /// path checked on a unified device); `=host` the host's memory on any; `=device` the device's own memory, in the
    /// host's domain, on any (the managed path, checked where there is no managed memory).
    pub fn new() -> Option<Gpu> {
        let shared = rerail_gpu::shared::get()?;
        let kind = shared.device.memory();
        let (own, in_memory) = match std::env::var("RERAIL_DEVICE_MEMORY").as_deref() {
            Ok("replicas") => (true, false),
            Ok("host") => (false, false),
            Ok("device") => (false, true),
            _ => (kind.has_own_domain(), kind == rerail_gpu::device::MemoryKind::Managed),
        };
        Some(Gpu { shared, domain: u32::from(own), in_memory, batch: Rc::default() })
    }

    /// The process's device in the host's domain, every block made in the device's own memory (`DeviceMemory`): the
    /// managed path (R5) on any device, as a managed device takes it.
    pub fn in_device_memory() -> Option<Gpu> {
        Some(Gpu { shared: rerail_gpu::shared::get()?, domain: 0, in_memory: true, batch: Rc::default() })
    }

    /// The process's device in memory domain `domain` (1 and up) of its own: each block a kernel reads a replica there
    /// (`replicate`).
    pub fn discrete(domain: u32) -> Option<Gpu> {
        assert_ne!(domain, 0, "a device domain of its own (the host's is `host`)");
        Some(Gpu { shared: rerail_gpu::shared::get()?, domain, in_memory: false, batch: Rc::default() })
    }

    /// Places block `id` in the device's domain: a copy of it in the device's memory (`region::DeviceCopy`; a chunk
    /// of a region, its range of the region's copy, `Directory::copy_for`), kept by the directory
    /// (`Directory::replicate`), brought to its latest version when a launch there reads it.
    pub fn replicate(&self, dir: &mut Directory, id: BlockId) -> Result<(), String> {
        let b = dir.block(id).ok_or_else(|| format!("a replica of {id}, which nothing holds"))?;
        let len = b.reserved();
        let m = dir
            .copy_for(id, self.domain, &|n| Some(Box::new(rerail_blocks::region::DeviceCopy::new(self.shared, n.max(len))) as Box<dyn rerail_blocks::region::Mirror>))
            .ok_or_else(|| format!("a replica of {id}"))?;
        dir.replicate(id, self.domain, m)
    }
}

impl Kernels for Gpu {
    fn devices(&self) -> Devices {
        match self.shared.device {
            Device::Cpu(_) => Devices::CPU,
            Device::OpenCl(_) => Devices::OPENCL,
            Device::Native(_) if cfg!(target_os = "macos") => Devices::METAL,
            Device::Native(_) => Devices::CUDA,
        }
    }

    fn domain(&self) -> u32 {
        self.domain
    }

    fn memory(&self) -> Option<rerail_delta_exec::dir::Slabs> {
        // Managed memory (the driver migrates its pages) in the host's domain; elsewhere a block is the host's own
        // memory (unified) or born in the device's as a replica (`replica`).
        if self.domain != 0 || !self.in_memory {
            return None;
        }
        let shared = self.shared;
        Some(Box::new(move |len| rerail_blocks::region::DeviceMemory::new(shared, len).map(|m| Box::new(m) as Box<dyn rerail_blocks::block::Backing>)))
    }

    fn budget(&self) -> Option<u64> {
        // A domain of its own: the least of the run's bound (`RERAIL_DEVICE_MB`) and what the device can hold.
        if self.domain == 0 {
            return None;
        }
        let run = std::env::var("RERAIL_DEVICE_MB").ok().and_then(|v| v.parse::<u64>().ok()).map(|mb| mb << 20);
        [run, self.shared.device.memory_budget()].into_iter().flatten().min()
    }

    fn replica(&self, len: usize) -> Option<Box<dyn rerail_blocks::region::Mirror>> {
        (self.domain != 0).then(|| Box::new(rerail_blocks::region::DeviceCopy::new(self.shared, len)) as Box<dyn rerail_blocks::region::Mirror>)
    }

    fn batch_room(&self, w: usize, ns: usize) -> bool {
        self.batch.borrow().as_ref().is_none_or(|b| {
            (b.launches as usize) < BATCH_LAUNCHES && b.fronts.len() + w * ns <= BATCH_FRONTS && b.maps_at as usize + w * ns <= BATCH_WORDS
        })
    }

    fn flush_batch(&self) -> Result<rerail_delta_exec::op::BatchAnswer, String> {
        let Some(mut b) = self.batch.borrow_mut().take() else { return Ok(Default::default()) };
        let began = std::time::Instant::now();
        b.q.flush().await_().map_err(|e| format!("a batch of {} launches: {e}", b.launches))?;
        if std::env::var_os("RERAIL_KERNEL_TIMES").is_some() {
            eprintln!("delta-command {} launches {} us", b.launches, began.elapsed().as_micros());
        }
        let words = transfer_to_host_sync::<u64>(&b.words, (BATCH_SKIPPED_AT + BATCH_LAUNCHES).div_ceil(2));
        let word = |k: usize| (words[k / 2] >> (32 * (k % 2)) & 0xFFFF_FFFF) as u32;
        let refused = (word(ANSWER_REFUSAL_AT) != 0).then(|| (word(ANSWER_REASON_AT) >> 2, word(ANSWER_REASON_AT) & 3));
        Ok(rerail_delta_exec::op::BatchAnswer {
            skipped: (0..b.launches as usize).map(|i| word(BATCH_SKIPPED_AT + i) != 0).collect(),
            refused,
            launches: word(ANSWER_LAUNCHES_AT),
        })
    }

    fn bind(&self, launch: &Launch, fence: &Arc<Fence>, wide: &[Instance<'_>], rooms: &[Meter]) -> Result<Box<dyn OnDevice>, String> {
        let t = launch.table();
        let pins = launch.pins();
        let ns = wide.first().map_or(0, |w| w.slots.len());
        if wide.is_empty() || wide.len() > MAX_WIDE || wide.iter().any(|w| w.slots.len() != ns) {
            return Err(format!("a wide launch of {} instances (1 to {MAX_WIDE}, each of {ns} slots)", wide.len()));
        }
        // A slot's block wrapped up to its capacity, where its kernels claim past its used bytes (the host's own
        // memory: a device domain of its own has the block's whole reservation).
        if self.domain == 0 {
            // The launch pins its instances' slots first, in order.
            for (k, p) in pins.iter().take(ns * wide.len()).enumerate().filter(|(_, p)| p.writes()) {
                p.block().device_buffer_reaching(&self.shared.device, rooms[k / ns].capacity[k % ns])?;
            }
        }
        let dt = if self.domain == 0 {
            rerail_blocks::gens::device_table(&t, &pins, &self.shared.device)?
        } else {
            rerail_blocks::gens::device_table_in(&t, &pins, self.domain, self.shared)?
        };
        // The kernels bind the table's buffer and the blocks' as their slots (decision 0749: `UKL_BLOCKS`), each row's
        // reference resolved against them.
        let (table, at, blocks) = (dt.buffer.clone(), dt.at, dt.slots.clone());
        dt.to_fence(fence, "a version's device table")?;
        // The kernels' arguments, written by the program's command (not block data): each instance's slots' ids and
        // params, end to end, the params at 8-byte strides.
        let ps = wide[0].params.len().next_multiple_of(8);
        let slots: Vec<u32> = wide.iter().flat_map(|w| w.slots.iter().copied()).collect();
        let mut params = vec![0u8; ps * wide.len()];
        for (k, w) in wide.iter().enumerate() {
            params[ps * k..ps * k + w.params.len()].copy_from_slice(w.params);
        }
        let words = |n: usize| alloc_uninitialized_array_sync::<u64>(&self.shared.device, n.max(1));
        let slots_b = words(slots.len().div_ceil(2));
        let params_b = words(params.len().div_ceil(8));
        let state = words(state_words(wide.len()).div_ceil(2));
        let descs = words(blocks.row.len().div_ceil(2));
        Ok(Box::new(GpuBound { shared: self.shared, table, at, blocks, descs, slots: slots_b, params: params_b, state, wide: (wide.len(), ns, ps), args: (slots, params), programs: HashMap::new(), batch: Rc::clone(&self.batch) }))
    }
}

/// A wide launch's state of `w` instances: each one's meter and control words, then each phase's wide words.
fn state_words(w: usize) -> usize {
    w * STATE_WORDS + PHASES * WIDE_WORDS
}

fn as_bytes(v: &[u32]) -> &[u8] {
    // SAFETY: u32s are plain bytes, read only.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// A launch bound on the device: its table's buffer, the blocks' buffers it reaches, its arguments and the programs
/// compiled for it (once a source: `rerail_gpu::kernels::program` keeps them for the process).
struct GpuBound {
    shared: &'static Shared,
    table: Buffer,
    at: u64,
    /// The launch's blocks (`gens::DeviceSlots`), bound as every kernel's slots, and their row's buffer (`blkd`),
    /// written by the program's command.
    blocks: rerail_blocks::gens::DeviceSlots,
    descs: Buffer,
    slots: Buffer,
    params: Buffer,
    /// Each instance's meter (each slot's capacity, the room an item found it needs and its front, u32s, `MAX_SLOTS`
    /// each; the refusal; whether it overflowed) and control words, then each phase's wide words: `<ukl/delta/op.h>`'s.
    state: Buffer,
    /// Its instances, each one's slots and params' stride.
    wide: (usize, usize, usize),
    /// The slots' ids and the params' bytes, written into `slots` and `params` by the program's command.
    args: (Vec<u32>, Vec<u8>),
    programs: HashMap<u64, &'static Program>,
    /// The device's batch, which `encode` queues the launch into.
    batch: Rc<RefCell<Option<Batch>>>,
}

impl GpuBound {
    /// The program of `source`, compiled once for the process.
    fn program_of(&mut self, source: &str, entry: &str) -> Result<&'static Program, String> {
        let key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            entry.hash(&mut h);
            source.hash(&mut h);
            h.finish()
        };
        if let Some(p) = self.programs.get(&key) {
            return Ok(*p);
        }
        let group = group_on(&self.shared.device);
        let p = match rerail_delta_exec::ukl::module_of(source) {
            Some(name) => {
                // Checked-in delta module: keeps `#define DELTA_TG` at the top so `rerail_ukl_rust` enforces its
                // checked-in CPU SIMD Rust digest.
                let text = program_text(source, group);
                rerail_gpu::kernels::program(&format!("delta_{name}.uglykl"), &text)?
            }
            None => {
                // External or dynamically lowered operation: pass `DELTA_TG` / `UKL_SIMD_WIDTH` via `defines` on CPU
                // so `rerail_ukl_rust` still matches by digest when checked in (e.g. `square`), while operations
                // without checked-in Rust run seamlessly on CPU via `ukl_vec` SSA JIT.
                let text = program_text(source, rerail_delta_exec::ukl::GPU_GROUP);
                let name = format!("op_{entry}.uglykl");
                if group == rerail_delta_exec::ukl::GPU_GROUP {
                    rerail_gpu::kernels::program(&name, &text)?
                } else {
                    let g = format!("{group}u");
                    rerail_gpu::kernels::program_with(&name, &text, &[("DELTA_TG", &g), ("UKL_SIMD_WIDTH", &g)])?
                }
            }
        };
        self.programs.insert(key, p);
        Ok(p)
    }

    /// The launch's state words to start from: each instance's meter (capacities, a block past 4 GiB held to 4 GiB;
    /// no need yet; the fronts; no refusal) and every phase set to run.
    fn start_state(&self, entry: &str, rooms: &[Meter]) -> Result<Vec<u32>, String> {
        let mut state = vec![0u32; state_words(self.wide.0)];
        for (j, room) in rooms.iter().enumerate() {
            let st = &mut state[j * STATE_WORDS..(j + 1) * STATE_WORDS];
            for (r, &c) in st.iter_mut().zip(&room.capacity) {
                *r = u32::try_from(c).unwrap_or(u32::MAX);
            }
            for (r, &f) in st[2 * MAX_SLOTS..].iter_mut().zip(&room.fronts) {
                *r = u32::try_from(f).map_err(|_| format!("{entry}: a slot's front past 4 GiB"))?;
            }
            for go in &mut st[CTL_AT + PHASES..CTL_AT + 2 * PHASES] {
                *go = 1;
            }
        }
        Ok(state)
    }

    /// The launch's state and arguments written, then each phase: its count kernel (which sizes its dispatch: every
    /// instance's grid, end to end), then each turn's dispatch, a round phase's each followed by its `again` kernel
    /// (which sizes the next turn's, or none); in a batch,
    /// `delta_batch_in` first and `delta_batch_out` last. With
    /// `split` (a measurement), each phase its own command, waited for, its time printed (the same work, in order).
    #[allow(clippy::too_many_arguments)]
    fn queue(&self, q: &mut ComputeQueue, program: &'static Program, entry: &str, phases: &[DevicePhase], state: &[u32], batch: Option<(&Buffer, BatchP)>, split: bool, guard: Option<&Guard>) -> Result<(), String> {
        let (w, ns, ps) = self.wide;
        q.enqueue_copy_from_host(&self.state, 0, as_bytes(state));
        q.enqueue_copy_from_host(&self.slots, 0, as_bytes(&self.args.0));
        q.enqueue_copy_from_host(&self.descs, 0, as_bytes(&self.blocks.row));
        if !self.args.1.is_empty() {
            q.enqueue_copy_from_host(&self.params, 0, &self.args.1);
        }
        let (meter_at, ctl_at) = (0u64, 4 * CTL_AT as u64);
        let (threads, one) = (u64::from(group_on(&self.shared.device)), if matches!(self.shared.device, Device::Cpu(_)) { u64::from(cpu_group()) } else { 1 });
        let edge = |q: &ComputeQueue, name: &str| -> Result<(), String> {
            let Some((words, bp)) = batch else { return Ok(()) };
            launch(q, program.function(name)?).value("bp", &bp).buffer_at("meter", &self.state, meter_at).buffer("batch", words).run(&[1], &[one]).map_err(|e| format!("{entry} {name}: {e}"))
        };
        edge(q, "delta_batch_in")?;
        if let Some(g) = guard {
            let mut run = launch(q, program.function("delta_guard")?).buffer_at("tab", &self.table, self.at).value("gp", &GuardP::of(g, w)).buffer_at("ctl", &self.state, ctl_at);
            // Its blocks bound as the phases' are (decision 0749).
            for k in 0..rerail_blocks::descriptor::BLOCK_SLOTS {
                let b = self.blocks.buffers.get(k).or(self.blocks.buffers.first()).unwrap_or(&self.table);
                run = run.buffer(&format!("blk{k}"), b);
            }
            run = run.buffer("blkd", &self.descs);
            run.run(&[1], &[one]).map_err(|e| format!("{entry} delta_guard: {e}"))?;
        }
        // Where groups of a dispatch do not share plain data, the operation's index phase after each dispatch that may
        // write pairs (`op::INDEX`): a pair's value indexed a launch after its cells were written.
        let index = !rerail_gpu::device::shares_within_dispatch() && program.function(&format!("{entry}_{}", rerail_delta_exec::op::INDEX)).is_ok();
        for (k, ph) in phases.iter().enumerate() {
            let name = format!("{entry}_{}", ph.name);
            let indexes = index && ph.name != rerail_delta_exec::op::HEADER && ph.name != rerail_delta_exec::op::CLEAR;
            let at = std::time::Instant::now();
            {
                let qr: &ComputeQueue = q;
                let kernel = |name: &str, k: usize, group: bool| -> Result<_, String> {
                    let mut run = launch(qr, program.function(name)?)
                        .buffer_at("tab", &self.table, self.at)
                        .buffer("slots", &self.slots)
                        .buffer("p", &self.params)
                        .value("ph", &PhaseP { k: k as u32, group: u32::from(group), w: w as u32, ns: ns as u32, ps: ps as u32, pad: 0 })
                        .buffer_at("ctl", &self.state, ctl_at)
                        .buffer_at("meter", &self.state, meter_at);
                    // Its slots: each block's buffer, an unused slot the first's (the table's where it reaches none).
                    for k in 0..rerail_blocks::descriptor::BLOCK_SLOTS {
                        let b = self.blocks.buffers.get(k).or(self.blocks.buffers.first()).unwrap_or(&self.table);
                        run = run.buffer(&format!("blk{k}"), b);
                    }
                    Ok(run.buffer("blkd", &self.descs))
                };
                let grid = 4 * (w * STATE_WORDS + k * WIDE_WORDS) as u64;
                kernel(&format!("{name}_items"), k, ph.group)?.run(&[1], &[one]).map_err(|e| format!("{name}_items: {e}"))?;
                for _ in 0..ph.turns {
                    kernel(&name, k, ph.group)?.run_indirect(&self.state, grid, &[MAX_GROUPS], &[threads]).map_err(|e| format!("{name}: {e}"))?;
                    if indexes {
                        let (ix, at) = (rerail_delta_exec::op::INDEX_PHASE as usize, format!("{entry}_{}", rerail_delta_exec::op::INDEX));
                        kernel(&format!("{at}_items"), ix, false)?.run(&[1], &[one]).map_err(|e| format!("{at}_items: {e}"))?;
                        let grid = 4 * (w * STATE_WORDS + ix * WIDE_WORDS) as u64;
                        kernel(&at, ix, false)?.run_indirect(&self.state, grid, &[MAX_GROUPS], &[threads]).map_err(|e| format!("{at}: {e}"))?;
                    }
                    if ph.rounds {
                        kernel(&format!("{name}_again"), k, ph.group)?.run(&[1], &[one]).map_err(|e| format!("{name}_again: {e}"))?;
                    }
                }
            }
            if split {
                q.flush().await_().map_err(|e| format!("{name}: {e}"))?;
                eprintln!("delta-phase {name} {} us", at.elapsed().as_micros());
            }
        }
        edge(q, "delta_batch_out")
    }
}

impl OnDevice for GpuBound {
    fn program(&mut self, source: &str, entry: &str, phases: &[DevicePhase], rooms: &mut [Meter], guard: Option<&Guard>) -> Result<(Vec<u32>, Vec<u64>), String> {
        self.check(entry, phases, rooms)?;
        let program = self.program_of(source, entry)?;
        let state = self.start_state(entry, rooms)?;
        let began = std::time::Instant::now();
        let mut q = ComputeQueue::new(&self.shared.queue);
        let split = std::env::var_os("RERAIL_DELTA_SPLIT").is_some();
        self.queue(&mut q, program, entry, phases, &state, None, split, guard)?;
        let encoded = began.elapsed();
        q.flush().await_().map_err(|e| format!("{entry}: {e}"))?;
        if std::env::var_os("RERAIL_KERNEL_TIMES").is_some() {
            eprintln!("delta-launch {entry} {} us (encoded in {} us, {} wide, {} blocks bound)", began.elapsed().as_micros(), encoded.as_micros(), self.wide.0, self.blocks.buffers.len());
        }
        self.read_back(entry, phases, rooms)
    }

    fn encode(&mut self, source: &str, entry: &str, phases: &[DevicePhase], rooms: &[Meter], written: &[bool], guard: Option<&Guard>) -> Result<(), String> {
        self.check(entry, phases, rooms)?;
        let program = self.program_of(source, entry)?;
        let state = self.start_state(entry, rooms)?;
        let (w, ns, _) = self.wide;
        let batch = Rc::clone(&self.batch);
        let mut open = batch.borrow_mut();
        if open.is_none() {
            let words = alloc_uninitialized_array_sync::<u64>(&self.shared.device, BATCH_WORDS.div_ceil(2));
            let q = ComputeQueue::new(&self.shared.queue);
            // The answer (its refusal word, reason and counters) and every launch's skipped word, begun at 0: the
            // batch's own start, written explicitly.
            q.enqueue_copy_from_host(&words, 0, as_bytes(&[0u32; BATCH_FRONTS_AT]));
            *open = Some(Batch { q, words, launches: 0, fronts: HashMap::new(), maps_at: BATCH_MAPS_AT as u32 });
        }
        let b = open.as_mut().expect("just opened");
        if b.launches as usize >= BATCH_LAUNCHES || b.maps_at as usize + w * ns > BATCH_WORDS {
            return Err(format!("{entry}: a batch past its room (Kernels::batch_room is asked first)"));
        }
        // Each instance's written slots' places in the fronts table: a block's first, its top now (no launch of the
        // batch wrote it before), staged in the command in order.
        let mut map = vec![u32::MAX; w * ns];
        for (j, room) in rooms.iter().enumerate() {
            for k in (0..ns).filter(|&k| written[k]) {
                let id = self.args.0[j * ns + k];
                let next = b.fronts.len() as u32;
                let f = *b.fronts.entry(id).or_insert(next);
                if f == next {
                    if f as usize >= BATCH_FRONTS {
                        return Err(format!("{entry}: a batch past its fronts (Kernels::batch_room is asked first)"));
                    }
                    let top = u32::try_from(room.fronts[k]).map_err(|_| format!("{entry}: a slot's front past 4 GiB"))?;
                    b.q.enqueue_copy_from_host(&b.words, 4 * (BATCH_FRONTS_AT as u64 + u64::from(f)), as_bytes(&[top]));
                }
                map[j * ns + k] = f;
            }
        }
        let bp = BatchP { w: w as u32, ns: ns as u32, launch: b.launches, map_at: b.maps_at };
        b.q.enqueue_copy_from_host(&b.words, 4 * u64::from(b.maps_at), as_bytes(&map));
        b.launches += 1;
        b.maps_at += (w * ns) as u32;
        let words = b.words.clone();
        self.queue(&mut b.q, program, entry, phases, &state, Some((&words, bp)), false, guard)
    }

    fn read_back(&mut self, entry: &str, phases: &[DevicePhase], rooms: &mut [Meter]) -> Result<(Vec<u32>, Vec<u64>), String> {
        let w = self.wide.0;
        let words = transfer_to_host_sync::<u64>(&self.state, state_words(w).div_ceil(2));
        let word = |k: usize| (words[k / 2] >> (32 * (k % 2)) & 0xFFFF_FFFF) as u32;
        // Each phase's turns run, the most of any instance's (its count kernel's); a round phase still going after its
        // bound ran past it.
        let mut turns = vec![0u32; phases.len()];
        // Each phase's items, every instance's (its count word, its last turn's): the validation mode's ledger.
        let mut items = vec![0u64; phases.len()];
        for (j, meter) in rooms.iter_mut().enumerate() {
            let at = j * STATE_WORDS;
            for (k, n) in meter.needs.iter_mut().enumerate() {
                *n = (*n).max(word(at + MAX_SLOTS + k) as usize);
            }
            for (k, f) in meter.fronts.iter_mut().enumerate() {
                *f = word(at + 2 * MAX_SLOTS + k) as usize;
            }
            // Each slot's used body bytes, as its operation said them (`DELTA_SEAL`, AD-003 A4; 0: none).
            for (k, s) in meter.sealed.iter_mut().enumerate() {
                *s = word(at + 3 * MAX_SLOTS + 2 + k) as usize;
            }
            let why = word(at + 3 * MAX_SLOTS);
            if why & DELTA_REFUSED != 0 {
                // Its data refused (AD-002): over, as its twin's refusal is; its control says why.
                meter.fault = Some(rerail_delta_exec::op::Fault::Refused(why & !DELTA_REFUSED));
            } else if why != 0 {
                return Err(format!("{entry}: the kernel refused the launch (why {why}): one its kernels do not do"));
            }
            let overflowed = word(at + 3 * MAX_SLOTS + 1) != 0;
            for (k, ph) in phases.iter().enumerate() {
                if ph.rounds && word(at + CTL_AT + PHASES + k) != 0 && !overflowed {
                    return Err(format!("{entry}: phase {} ran past its bound of {} turns", ph.name, ph.turns));
                }
                turns[k] = turns[k].max(word(at + CTL_AT + TURNS_AT + k));
                items[k] += u64::from(word(at + CTL_AT + k));
            }
        }
        Ok((turns, items))
    }
}

impl GpuBound {
    fn check(&self, entry: &str, phases: &[DevicePhase], rooms: &[Meter]) -> Result<(), String> {
        if phases.len() > PHASES {
            return Err(format!("{entry}: {} phases, past the device's {PHASES}", phases.len()));
        }
        // The last phase slot is the index phase's (`op::INDEX_PHASE`) where groups do not share plain data.
        if phases.len() > rerail_delta_exec::op::INDEX_PHASE as usize && !rerail_gpu::device::shares_within_dispatch() {
            return Err(format!("{entry}: {} phases, past the device's {} beside its index phase", phases.len(), rerail_delta_exec::op::INDEX_PHASE));
        }
        if rooms.len() != self.wide.0 {
            return Err(format!("{entry}: {} meters for {} instances", rooms.len(), self.wide.0));
        }
        Ok(())
    }
}

/// The threadgroups an indirect dispatch takes at most (a backend that launches them all: its kernels end past their
/// phase's items).
const MAX_GROUPS: u64 = 65535;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod flat_tests;
