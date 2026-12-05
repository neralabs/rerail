//! The engine's commands on the device layer (decision 0440 step C): its kernels launched on the process's device,
//! whatever its backend (Metal, CUDA, OpenCL, the CPU), under the same launch budget and dispatch records as its
//! Metal command buffers (`launch`).
//!
//! A command holds its launches until it is committed: each is charged to the evaluation's budget when it is asked
//! for (a launch past the budget is not encoded), and a command whose evaluation is past its budget at the commit
//! runs none of them: the rule Metal's command buffers kept, kept on backends whose queue starts a launch as it is
//! enqueued. A kernel's arguments are bound by their names in its rows (`UKL_DEFINE_KERNEL`).
//!
//! Kernels come from the engine's kernel store (`rerail_accel_gpu::gpu::kernels::function`): on Metal its pipelines
//! and binary archives, elsewhere the device layer's compile and store.

use crate::Error;
use rerail_device::compute_kernel_grid::GridBindContext;
use rerail_device::device::{ComputeFunction, ComputeQueue};
pub use rerail_device::{Pod, pod_struct};

/// The most block slots a kernel binds (`UKL_BLOCK_SLOTS`, `<ukl/blocks.h>`).
pub const BLOCK_SLOTS: usize = 20;
pub use rerail_device::device::{Buffer, Device, backend};
pub use crate::runtime::HostMapped;

/// A fresh buffer of the device's holding `values` (a buffer not of the pool: `crate::pool` leases those).
pub fn buffer_of<T: Pod>(device: &Device, values: &[T]) -> Buffer {
    let b = rerail_device::device::alloc_uninitialized_array_sync::<T>(device, values.len().max(1));
    // SAFETY: the buffer holds at least `values.len()` values of `T`; no command uses it yet.
    unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), b.contents().cast::<T>(), values.len()) };
    b
}
use std::sync::Arc;

/// A kernel as the lane launches it.
pub type Kernel = Arc<ComputeFunction>;

/// The process's device in the device layer, or `UnsupportedBackend` without one.
pub fn device() -> Result<&'static Device, Error> {
    crate::pool_hooks();
    rerail_accel::gpu::shared::layer().map(|l| l.device).ok_or(Error::UnsupportedBackend)
}

/// A compiled kernel's limits as its pipeline reports them: the most threads a group its registers allow, its SIMD
/// width, and its static threadgroup memory. Metal's pipeline reports them; elsewhere none (`None`), and a caller
/// takes the device's (`Device::max_threadgroup`, `Device::simd_width`).
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub threads: u64,
    pub simd: u64,
    pub threadgroup_memory: u64,
}

/// `kernel`'s [`Limits`], where its backend reports them.
pub fn limits(kernel: &ComputeFunction) -> Option<Limits> {
    #[cfg(target_os = "macos")]
    {
        kernel.metal().map(|m| {
            let p = &m.compute_pipeline_state;
            Limits { threads: p.max_total_threads_per_threadgroup(), simd: p.thread_execution_width(), threadgroup_memory: p.static_threadgroup_memory_length() }
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = kernel;
        None
    }
}

/// The kernel `name` of `source` (UKL), with `constant` at specialization constant 0 (`UKL_CONSTANT_U32`).
pub fn kernel(source: &str, name: &str, constant: Option<u32>) -> Kernel {
    rerail_accel_gpu::gpu::kernels::function(source, name, constant)
}

/// The kernels `names` of `source` (UKL), with `constant` as [`kernel`]: kernels used together, made together (one
/// program on OpenCL).
pub fn kernels(source: &str, names: &[&str], constant: Option<u32>) -> Vec<Kernel> {
    rerail_accel_gpu::gpu::kernels::functions(source, names, constant)
}

/// [`kernel`] of a fixed source (an interpreter's, the same for every rule set): shipped with the engine.
pub fn kernel_fixed(source: &str, name: &str, constant: Option<u32>) -> Kernel {
    rerail_accel_gpu::gpu::kernels::function_fixed(source, name, constant)
}

/// One argument of a launch, bound at the commit.
enum Arg {
    Buffer(String, Buffer, u64),
    /// A buffer at the row numbered `.0` (rows are numbered densely in their order on every backend).
    Slot(u64, Buffer, u64),
    /// A value at the row numbered `.0`.
    SlotValue(u64, Vec<u8>),
    Value(String, Vec<u8>),
    Local(String, u64),
    /// A buffer reached through an address another holds, and whether the kernel writes it.
    Uses(Buffer, bool),
    /// The launch's work queue (`Launch::queue`): its buffer, its control's word, its takes' reach's word, and its
    /// launches at most.
    Queue(Buffer, u64, u64, u64),
}

enum Grid {
    Groups([u64; 3], [u64; 3]),
    Indirect(Buffer, u64, [u64; 3], [u64; 3]),
}

/// A step of a command, in order.
enum Step {
    Launch { kernel: Kernel, label: String, args: Vec<Arg>, grid: Grid },
    /// `length` bytes from `src` at its offset to `dst` at its.
    Copy { src: Buffer, at: u64, dst: Buffer, to: u64, length: u64 },
    /// `count` u32s of `dst` from byte `at`, each `value`.
    Fill { dst: Buffer, at: u64, count: u64, value: u32 },
}

/// A command: its steps (launches, copies, fills) in order, each seeing the writes of those before it. It holds its
/// buffers and kernels (a buffer is a reference to its memory), so a caller builds one across calls and commits it
/// when ready.
pub struct Command {
    label: String,
    steps: Vec<Step>,
    /// This command's key in the evaluation's records.
    key: Box<u8>,
}

impl Command {
    pub fn new(label: &str) -> Command {
        Command { label: label.to_owned(), steps: Vec::new(), key: Box::new(0) }
    }

    fn pointer(&self) -> usize {
        std::ptr::from_ref::<u8>(&self.key) as usize
    }

    /// A launch of `kernel`, recorded as `label`.
    pub fn launch<'c>(&'c mut self, kernel: &Kernel, label: &str) -> Launch<'c> {
        Launch { command: self, kernel: Arc::clone(kernel), label: label.to_owned(), args: Vec::new() }
    }

    /// A copy of `length` bytes from byte `at` of `src` to byte `to` of `dst`, after the steps before it.
    pub fn copy(&mut self, src: &Buffer, at: u64, dst: &Buffer, to: u64, length: u64) {
        if length > 0 {
            self.steps.push(Step::Copy { src: src.clone(), at, dst: dst.clone(), to, length });
        }
    }

    /// `count` u32s of `dst` from byte `at` set to `value`, after the steps before it.
    pub fn fill(&mut self, dst: &Buffer, at: u64, count: u64, value: u32) {
        if count > 0 {
            self.steps.push(Step::Fill { dst: dst.clone(), at, count, value });
        }
    }

    /// The launches this command holds (those within the budget).
    pub fn len(&self) -> usize {
        self.steps.iter().filter(|s| matches!(s, Step::Launch { .. })).count()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Submits the command, checked against the evaluation's launch budget (`launch::check_submission`): past it,
    /// the hard failure (decision 0601).
    pub fn commit(self) -> Result<Committed, Error> {
        crate::launch::check_submission();
        // The process's queue: every buffer its steps reach is held until the command completes (decision 0487).
        let queue = rerail_accel::gpu::shared::Queue::new().map_err(|_| Error::UnsupportedBackend)?;
        for step in &self.steps {
            match step {
                Step::Launch { kernel, label, args, grid } => {
                    bind_and_run(&queue, kernel, args, grid).unwrap_or_else(|e| panic!("{label} ({}): {e}", self.label));
                    relaunch(&queue, kernel, args, grid).unwrap_or_else(|e| panic!("{label} ({}): {e}", self.label));
                }
                Step::Copy { src, at, dst, to, length } => queue.enqueue_copy_between_device_regions(src, dst, *at, *to, *length),
                Step::Fill { dst, at, count, value } => {
                    assert_eq!(at % 4, 0, "a fill at a word");
                    queue.enqueue_fill_array(dst, value, (*at / 4) as usize, Some(*count as usize))
                }
            }
        }
        let event = queue.flush();
        crate::launch::mark(self.pointer(), false);
        Ok(Committed { event, key: self.key, label: self.label, started: crate::launch::host_seconds() })
    }

    /// Commits and waits.
    pub fn run(self) -> Result<Times, Error> {
        self.commit()?.wait()
    }
}

fn index(kernel: &ComputeFunction, name: &str) -> Result<u64, String> {
    kernel.get_argument_info().iter().find(|a| a.name == name).map(|a| a.compute_function_arg_index).ok_or_else(|| {
        let names: Vec<&str> = kernel.get_argument_info().iter().map(|a| a.name.as_str()).collect();
        format!("no argument {name} (the kernel's: {names:?})")
    })
}

fn bind_and_run(queue: &ComputeQueue, kernel: &ComputeFunction, args: &[Arg], grid: &Grid) -> Result<(), String> {
    let mut ctx = queue.new_bind_context(kernel);
    for a in args {
        match a {
            Arg::Buffer(name, b, 0) => ctx.set_buffer(index(kernel, name)?, b),
            Arg::Buffer(name, b, offset) => ctx.set_buffer_at(index(kernel, name)?, b, *offset)?,
            Arg::Slot(at, b, 0) => ctx.set_buffer(*at, b),
            Arg::Slot(at, b, offset) => ctx.set_buffer_at(*at, b, *offset)?,
            Arg::SlotValue(at, bytes) => ctx.set_primitive(*at, bytes),
            Arg::Value(name, bytes) => ctx.set_primitive(index(kernel, name)?, bytes),
            Arg::Local(name, bytes) => ctx.set_thread_group_memory(index(kernel, name)?, *bytes),
            Arg::Uses(b, true) => ctx.use_buffer(b),
            Arg::Uses(b, false) => ctx.use_buffer_read(b),
            // Its launches again, where the device does not share plain data within a launch: `relaunch`.
            Arg::Queue(..) => {}
        }
    }
    match grid {
        Grid::Groups(groups, block) => ctx.launch(groups, block),
        Grid::Indirect(counts, offset, most, block) => ctx.launch_indirect(counts, *offset, most, block),
    }
}

/// The step before each launch again of a work queue's (`Launch::queue`), one thread: the takes' reach the tail, and
/// the launch's groups, `groups` while the queue has items active and has not overflowed, else none.
const RELAUNCH: &str = r#"
#include <ukl/backend.h>

typedef struct UklWqRelaunch {
    uint32_t control;
    uint32_t reach;
    uint32_t groups;
} UklWqRelaunch;
UKL_REFLECT_STRUCT(UklWqRelaunch, control, reach, groups)

UKL_DEFINE_KERNEL(lane, ukl_wq_relaunch,
                  ARGS,     UklWqRelaunch, a,      ,
                  RWBUFFER, uint32_t,      queue,  "[n]",
                  RWBUFFER, uint32_t,      counts, "[3]",
                  GID0,     uint32_t,      i,      )
{
    if (i != 0u)
        return;
    UKL_GLOBAL uint32_t* control = queue + a.control;
    ukl_atomic_store(&queue[a.reach], ukl_atomic_load(&control[1]));
    uint32_t more = ukl_atomic_load(&control[2]) != 0u && ukl_atomic_load(&control[3]) == 0u ? 1u : 0u;
    counts[0] = more * a.groups;
    counts[1] = 1u;
    counts[2] = 1u;
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct UklWqRelaunch {
    control: u32,
    reach: u32,
    groups: u32,
}
pod_struct!(UklWqRelaunch { control, reach, groups });

/// A work queue's launch again, where the device does not share plain data between groups within a launch
/// (`shares_within_dispatch`): a take there reaches only what earlier launches pushed, so the launch runs again,
/// `most - 1` times at most, each after the step that gives it the reach and its groups (`RELAUNCH`): none once the
/// queue has no item active. The steps are enqueued with the launch, so the host waits for none of them; a launch
/// with no groups does nothing. Elsewhere (every device here) one launch does the queue's items, and none is made.
fn relaunch(queue: &ComputeQueue, kernel: &ComputeFunction, args: &[Arg], grid: &Grid) -> Result<(), String> {
    let Some(Arg::Queue(buffer, control, reach, most)) = args.iter().find(|a| matches!(a, Arg::Queue(..))) else { return Ok(()) };
    if rerail_device::device::shares_within_dispatch() {
        return Ok(());
    }
    let Grid::Groups(groups, block) = grid else { return Err("a work queue's launch of an indirect grid".into()) };
    if groups[1] != 1 || groups[2] != 1 {
        return Err(format!("a work queue's launch of groups {groups:?}: a 1-D grid"));
    }
    let device = device().map_err(|e| format!("{e:?}"))?;
    let step = kernel_fixed(RELAUNCH, "ukl_wq_relaunch", None);
    let counts = buffer_of(device, &[0u32; 3]);
    let words = |w: u64| u32::try_from(w).map_err(|_| format!("a work queue's word {w}"));
    let a = UklWqRelaunch { control: words(*control)?, reach: words(*reach)?, groups: words(groups[0])? };
    // SAFETY: a Pod value's bytes, all initialized.
    let a = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&a).cast::<u8>(), size_of::<UklWqRelaunch>()) }.to_vec();
    let step_args = [Arg::Value("a".into(), a), Arg::Buffer("queue".into(), buffer.clone(), 0), Arg::Buffer("counts".into(), counts.clone(), 0)];
    for _ in 1..*most {
        bind_and_run(queue, &step, &step_args, &Grid::Groups([1, 1, 1], [1, 1, 1]))?;
        bind_and_run(queue, kernel, args, &Grid::Indirect(counts.clone(), 0, *groups, *block))?;
    }
    Ok(())
}

/// A launch being bound.
pub struct Launch<'c> {
    command: &'c mut Command,
    kernel: Kernel,
    label: String,
    args: Vec<Arg>,
}

impl Launch<'_> {
    /// A buffer row.
    pub fn buffer(mut self, name: &str, buffer: &Buffer) -> Self {
        self.args.push(Arg::Buffer(name.to_owned(), buffer.clone(), 0));
        self
    }

    /// A buffer row, where the kernel has a row of that name: for callers that bind one set of buffers to several
    /// kernels, each declaring the rows it reads (the block programs' passes, as Metal's kernels declared the
    /// buffer indices they took).
    pub fn buffer_if(self, name: &str, buffer: &Buffer) -> Self {
        if self.kernel.get_argument_info().iter().any(|a| a.name == name) { self.buffer(name, buffer) } else { self }
    }

    /// A buffer row bound from byte `offset` of `buffer`.
    pub fn buffer_at(mut self, name: &str, buffer: &Buffer, offset: u64) -> Self {
        self.args.push(Arg::Buffer(name.to_owned(), buffer.clone(), offset));
        self
    }

    /// The buffer of row `at` (by its number: a caller that binds a kernel's rows in order), from byte `offset`.
    pub fn slot(mut self, at: u64, buffer: &Buffer, offset: u64) -> Self {
        self.args.push(Arg::Slot(at, buffer.clone(), offset));
        self
    }

    /// The value of row `at` (by its number), a `#[repr(C)]` value laid out as the kernel's.
    pub fn slot_value<T: rerail_device::Pod>(mut self, at: u64, v: &T) -> Self {
        // SAFETY: a Pod value's bytes, all initialized.
        let bytes = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(v).cast::<u8>(), size_of::<T>()) };
        self.args.push(Arg::SlotValue(at, bytes.to_vec()));
        self
    }

    /// A value row, where the kernel has a row of that name (as [`Launch::buffer_if`]).
    pub fn value_if<T: rerail_device::Pod>(self, name: &str, v: &T) -> Self {
        if self.kernel.get_argument_info().iter().any(|a| a.name == name) { self.value(name, v) } else { self }
    }

    /// A value row (`ARGS`, `LITERAL`): a `#[repr(C)]` value laid out as the kernel's.
    pub fn value<T: rerail_device::Pod>(mut self, name: &str, v: &T) -> Self {
        // SAFETY: a Pod value's bytes, all initialized.
        let bytes = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(v).cast::<u8>(), size_of::<T>()) };
        self.args.push(Arg::Value(name.to_owned(), bytes.to_vec()));
        self
    }

    /// A value row given as its bytes, laid out as the kernel's (a row whose type the caller reads from the
    /// kernel's reflection).
    pub fn bytes(mut self, name: &str, bytes: &[u8]) -> Self {
        self.args.push(Arg::Value(name.to_owned(), bytes.to_vec()));
        self
    }

    /// Threadgroup memory for a `RWLOCAL` row.
    pub fn local(mut self, name: &str, bytes: u64) -> Self {
        self.args.push(Arg::Local(name.to_owned(), bytes));
        self
    }

    /// A buffer the kernel reaches through an address another holds, and may write (a cache its reads fill).
    pub fn uses(mut self, buffer: &Buffer) -> Self {
        self.args.push(Arg::Uses(buffer.clone(), true));
        self
    }

    /// The blocks the kernel reaches by reference (`<ukl/blocks.h>`, decision 0749), in slot order, then their row:
    /// `bound` as `DocTable::bind` gives them (each of the kernel's slots, then `blkd`). Fewer than the kernel's
    /// slots are padded with the first; more is a fault (its caller's capacity check refuses them first).
    pub fn blocks(mut self, bound: &[&Buffer]) -> Self {
        let slots = (0..BLOCK_SLOTS).take_while(|k| self.kernel.get_argument_info().iter().any(|a| a.name == format!("blk{k}"))).count();
        let (row, blocks) = bound.split_last().expect("blocks and their row");
        assert!(!blocks.is_empty() && blocks.len() <= slots, "{} blocks: the kernel binds {slots}", blocks.len());
        for k in 0..slots {
            self = self.buffer(&format!("blk{k}"), blocks.get(k).unwrap_or(&blocks[0]));
        }
        self.buffer("blkd", row)
    }

    /// The launch runs a work queue (`<ukl/workqueue.h>`) whose control is at word `control` of `buffer` and whose
    /// takes' reach (`limit`) at word `reach`. A device that shares plain data between groups within a launch (every
    /// device here: `<ukl/msg.h>`'s `UKL_SHARE`) launches it once, and its workers do every item. One that does not
    /// (WebGPU; a test's, `RERAIL_UKL_SHARE=0`) launches it again, the reach the tail first (copied on the device),
    /// while the queue has items active, `most` launches at most (`relaunch`): a take there reaches only what earlier
    /// launches pushed, so `most` is the longest chain of items each pushed by the one before.
    pub fn queue(mut self, buffer: &Buffer, control: u64, reach: u64, most: u64) -> Self {
        self.args.push(Arg::Queue(buffer.clone(), control, reach, most));
        self
    }

    /// A buffer the kernel only reads through an address another holds (a slab's blocks).
    pub fn uses_read(mut self, buffer: &Buffer) -> Self {
        self.args.push(Arg::Uses(buffer.clone(), false));
        self
    }

    fn buffers(&self) -> Vec<(usize, u64)> {
        self.args
            .iter()
            .filter_map(|a| match a {
                Arg::Buffer(_, b, _) | Arg::Slot(_, b, _) => Some((b.contents() as usize, b.length())),
                _ => None,
            })
            .collect()
    }

    fn push(self, grid: Grid, shape: ([u64; 3], [u64; 3]), indirect: bool) {
        let buffers = self.buffers();
        // Charged before it is held: past the budget, the hard failure (decision 0601).
        crate::launch::attempt(self.command.pointer(), &self.label, shape.0, shape.1, indirect, buffers);
        self.command.steps.push(Step::Launch { kernel: self.kernel, label: self.label, args: self.args, grid });
    }

    /// `groups` threadgroups of `block` threads.
    pub fn groups(self, groups: [u64; 3], block: [u64; 3]) {
        let threads = [groups[0] * block[0], groups[1] * block[1], groups[2] * block[2]];
        self.push(Grid::Groups(groups, block), (threads, block), false);
    }

    /// At least `threads` threads (a 1-D grid), in threadgroups of `width`: the kernel bounds its own threads.
    pub fn threads(self, threads: u64, width: u64) {
        let width = width.max(1);
        self.groups([threads.div_ceil(width), 1, 1], [width, 1, 1]);
    }

    /// Exactly `threads` threads (a 1-D grid), in threadgroups of the widest width up to `width` that divides them:
    /// for a kernel that does not bound its own threads.
    pub fn threads_exact(self, threads: u64, width: u64) {
        let mut w = width.clamp(1, threads.max(1));
        while !threads.is_multiple_of(w) {
            w -= 1;
        }
        self.groups([threads / w, 1, 1], [w, 1, 1]);
    }

    /// As many threadgroups as the three u32s at byte `offset` of `counts` say when it runs, at most `most`.
    pub fn indirect(self, counts: &Buffer, offset: u64, most: [u64; 3], block: [u64; 3]) {
        self.push(Grid::Indirect(counts.clone(), offset, most, block), ([0; 3], block), true);
    }
}

/// A committed command. What it reaches is held until it completes: at its wait, or at its drop, which waits first.
pub struct Committed {
    event: rerail_accel::gpu::shared::Flushed,
    key: Box<u8>,
    label: String,
    started: f64,
}

/// A completed command's times, in seconds: on the device, and from its commit to its completion seen here. On
/// Metal also its host-clock times (`launch::command_times`: scheduled, started, ended), else zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct Times {
    pub device: f64,
    pub wall: f64,
    pub committed: f64,
    pub host: [f64; 3],
}

impl Committed {
    /// Waits for the command: `BackendFailure` when it did not complete.
    pub fn wait(self) -> Result<Times, Error> {
        if let Err(e) = self.event.await_() {
            if std::env::var_os("RERAIL_LAUNCHES").is_some() || std::env::var_os("RERAIL_PP_WHY").is_some() {
                eprintln!("{}: {e}", self.label);
            }
            // The system took the GPU back (its watchdog, for the display): the work is not at fault.
            if rerail_accel_gpu::gpu::join::preempted(&e) {
                return Err(Error::BackendPreempted);
            }
            return Err(Error::BackendFailure);
        }
        crate::launch::mark(std::ptr::from_ref::<u8>(&self.key) as usize, true);
        let host = crate::launch::command_times(self.event.event());
        Ok(Times { device: self.event.gpu_seconds(), wall: crate::launch::host_seconds() - self.started, committed: self.started, host })
    }
}

#[cfg(test)]
mod tests {
    /// A chain of work-queue items: item `k` writes `v[k]` from `v[k - 1]` (plain words, its pusher's), then pushes
    /// `k + 1`, to `LAST`. A worker takes while items are active; where plain data is not shared within a launch
    /// (`UKL_SHARE` 0), a take reaches only what earlier launches pushed, and a worker ends once it reaches none.
    const CHAIN: &str = r#"
#include <ukl/workqueue.h>
#define LAST 12u

UKL_DEFINE_KERNEL(lane_tests, queue_chain,
                  RWBUFFER, uint32_t, words, "[8 + 16]",
                  RWBUFFER, uint32_t, v,     "[16]",
                  GID0,     uint32_t, i,     )
{
    UklWorkQueue q;
    q.control = words;
    q.slots = words + 8u;
    q.capacity = 16u;
    q.ring = 0u;
    q.budget = 0u;
    q.limit = words + 7u;
    for (uint32_t turn = 0u; turn < 1000000u && ukl_atomic_poll(&words[2]) != 0u; turn++) {
        uint32_t k;
        if (!ukl_wq_take(q, &k)) {
#if !UKL_SHARE
            if (ukl_atomic_poll(&words[0]) >= ukl_wq_reach(q))
                break;
#endif
            continue;
        }
        ukl_wq_acquire();
        v[k] = v[k - 1u] + 1u;
        if (k < LAST) {
            ukl_wq_release();
            ukl_wq_push(q, k + 1u);
        }
        ukl_wq_done(q);
    }
}
"#;

    /// The chain runs to its end in one command, on every device: where plain data is shared within a launch, in one
    /// launch; where it is not (WebGPU; `RERAIL_UKL_SHARE=0` on OpenCL or CUDA), by the launches again `Launch::queue`
    /// makes, each item's plain write seen by the next item in the next launch.
    #[test]
    fn a_work_queue_chain_runs_to_its_end_in_one_command() {
        let Ok(device) = crate::lane::device() else { return };
        let _scope = crate::runtime::evaluation_scope();
        let kernel = crate::lane::kernel(CHAIN, "queue_chain", None);
        // The control: head 0, tail 1, active 1 (the seed, item 1, in slot 0 as 1 + 1), the takes' reach 1 (word 7).
        let mut w = [0u32; 24];
        (w[1], w[2], w[7], w[8]) = (1, 1, 1, 2);
        let words = crate::lane::buffer_of(device, &w);
        let v = crate::lane::buffer_of(device, &[0u32; 16]);
        let mut command = crate::lane::Command::new("queue_chain");
        command.launch(&kernel, "queue_chain").buffer("words", &words).buffer("v", &v).queue(&words, 0, 7, 13).groups([4, 1, 1], [32, 1, 1]);
        command.run().unwrap();
        // SAFETY: buffers the device is done with (its command waited for).
        let (w, v) = unsafe { (std::slice::from_raw_parts(words.contents().cast::<u32>(), 24).to_vec(), std::slice::from_raw_parts(v.contents().cast::<u32>(), 16).to_vec()) };
        eprintln!("{}, sharing {}: control {:?}, v {:?}", crate::lane::backend(), rerail_device::device::shares_within_dispatch(), &w[..8], &v[..13]);
        assert_eq!((w[0], w[1], w[2], w[3]), (12, 12, 0, 0), "every item taken and done, none overflowed");
        assert_eq!(v[..13], (0..13).collect::<Vec<u32>>(), "each item's word from the one before");
    }
}
