//! The one Metal manager for relational work (decision 0100 §2): what every relational submission on the GPU shares,
//! once per process.
//!
//! - **The device and one command queue.** The executor's GPU lane and the engine's sorts and probes
//!   (`metal_sort`, `metal_rows`) commit to the same queue, so their command buffers are ordered with each other.
//! - **Pipelines** by a key the caller chooses (a kernel's name and its variant): compiled once, found without
//!   hashing their source.
//! - **A pool of shared buffers** by size class: powers of two from 16 KiB to 1 MiB, then four classes a doubling
//!   (1, 1¼, 1½, 1¾ of a power of two), so a large lease wastes at most a quarter. A buffer a command has used is
//!   resident already, so a pooled one costs neither its creation nor its first mapping: about 6 µs against 0.1 µs
//!   for a small one (0095), and about 20 ms a GiB for a large one (0266 §12), which is why large buffers are kept.
//! - **One budget for all GPU memory** (0266 §16). The Metal budget (`crate::budget::metal`) holds what
//!   `rerail-metal`'s ledger reserves (`set_other_reserved`), every live lease (relational work's, the device
//!   blocks of `rerail_metal::pool`, the tape residency's slabs) and every idle buffer. Idle buffers fill what the
//!   rest leaves, no more: past it, the least recently returned are released first. `set_slab_idle_limit` caps idle
//!   slabs further, when set.
//! - **One eviction order.** Room for a buffer (`make_room`) is made by releasing idle buffers, least recently
//!   returned first, then by retiring what the evictors hold that no batch reads (`set_evictor`: the residency's
//!   least recently used slab, a matcher wave's kept workspace), whose memory comes back once its last reader lets go.
//! - **Returning.** A lease goes back when it is dropped. Its holder drops it once every command buffer that reads
//!   it has completed (the host's next write into it is not ordered after a GPU read), or hands it to a command
//!   buffer (`Pooled::after`), which returns it when the command buffer completes.
//! - **Blocks in slabs** (`lease_block`): a block (`rerail_blocks`) whose memory is a pooled buffer, bound to the
//!   device by that buffer: pinned once, recycled run after run. A block that outgrows its slab moves to a larger
//!   one by one copy (`grow_block`); its references are self-relative, so the copy is the move.
//! - **The launch budget.** Every launch on the device is charged to its evaluation's ledger (`launch`) before it
//!   is encoded, and every submission checked there: relational work is refused by the same budget as the rest of
//!   the engine's GPU work.
//!
//! Everything here is safe to share between threads: Metal's device, queues and pipelines are, and the pool is
//! behind a lock.

#[cfg(target_os = "macos")]
use metal::{CommandQueue, ComputePipelineState, Device};
/// The pool's buffers: the device layer's (decision 0440 step B), Metal's to the kernels not yet on it.
type DeviceBuffer = rerail_device::device::Buffer;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The smallest size class.
const SMALLEST: usize = 16 << 10;
/// The smallest buffer counted as a slab: kept idle under the slab allowance.
pub const SLAB_MIN: usize = 16 << 20;

/// A region's bytes (`Region`): a pooled buffer whose chunks are the leases below `SLAB_MIN`.
const REGION_BYTES: usize = 64 << 20;

/// A region (decision 0749): a block over one pooled buffer of `REGION_BYTES`, whose chunks are the leases below
/// `SLAB_MIN`. A kernel is passed whole blocks: a lease in it is bound as the region's one buffer at the lease's
/// offset (`DeviceBuffer::range`), never as a buffer of its own over the same pages, and a reference to a lease names
/// the region (`Ledger::named`). So a launch binds a few regions, however many leases it reaches (before, 30 to 141
/// buffers a join program's launch, all but 1 to 9 of them leases).
struct Region {
    /// Its shard of `Memory::regions`.
    shard: usize,
    block: rerail_blocks::Block,
    /// The block's buffer, all of it: its backing lease's.
    buffer: DeviceBuffer,
    /// Its chunks leased now.
    live: std::sync::atomic::AtomicUsize,
}

impl Region {
    /// A chunk of `class` bytes, and whether it reads zero.
    fn chunk(&self, class: usize) -> Option<(usize, bool)> {
        let got = self.block.try_alloc_chunk_fresh(class, rerail_blocks::block::PAGE)?;
        self.live.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        Some(got)
    }
}

/// A lease of `class` bytes below `SLAB_MIN`: a chunk of a region of `on`'s (`Region`), a new region leased when none
/// has room.
fn region_lease(on: &std::sync::Arc<Memory>, class: usize) -> Result<Pooled, String> {
    let shard = lease_shard();
    let mut regions = on.regions[shard].lock().expect("the regions");
    let found = regions.iter().find_map(|r| r.chunk(class).map(|c| (r.clone(), c)));
    let (region, (at, fresh)) = match found {
        Some(f) => f,
        None => {
            let backing = lease(REGION_BYTES)?;
            let dirty = !backing.fresh();
            let buffer = backing.device_buffer().clone();
            let block = rerail_blocks::Block::over_with(rerail_blocks::block::kind::SCRATCH, Box::new(backing), dirty).with_free_list();
            let r = std::sync::Arc::new(Region { shard, block, buffer, live: Default::default() });
            let c = r.chunk(class).ok_or_else(|| format!("a lease of {class} bytes in a new region of {REGION_BYTES}"))?;
            regions.push(r.clone());
            (r, c)
        }
    };
    drop(regions);
    let buffer = region.buffer.range(at as u64, class as u64);
    if let Some(hook) = LEASE_HOOK.get() {
        hook(buffer.contents() as usize, class);
    }
    let mut p = Pooled::of(buffer, true, fresh, None);
    p.region = Some((region, at));
    Ok(p)
}

/// A region's chunk back, once no queued work reaches it; a region left empty is let go, its buffer back to the pool,
/// which keeps it idle under the budget as any slab.
fn region_return(on: &Memory, region: std::sync::Arc<Region>, at: usize, class: usize) {
    region.block.free_chunk_resident(at, class);
    if region.live.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) == 1 {
        let mut regions = on.regions[region.shard].lock().expect("the regions");
        // Empty still under the lock: a lease of this shard takes its chunks under it.
        if region.live.load(std::sync::atomic::Ordering::Acquire) == 0 {
            regions.retain(|r| !std::sync::Arc::ptr_eq(r, &region));
        }
    }
}

/// The shards of the regions (`Region`): a thread leases from its own, so the join program's workers leasing at each
/// launch meet at no one lock (one pool lock was 0.37 s of lock and wake on m3's `all`), and a launch's leases, one
/// thread's, lie in few regions.
const LEASE_SHARDS: usize = 16;

thread_local! {
    /// This thread's shard of the regions, given out in turn.
    static LEASE_SHARD: usize = {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % LEASE_SHARDS
    };
}

/// The shard of the calling thread (its first, where its thread-locals are gone).
fn lease_shard() -> usize {
    LEASE_SHARD.try_with(|s| *s).unwrap_or(0)
}

/// The device's memory and pipelines on this machine (decision 0442: the machine's): the cap on idle slabs, the
/// bytes leased, the pipelines made, the buffer pool.
#[derive(Default)]
pub(crate) struct Memory {
    /// The cap on idle slabs when set (`set_slab_idle_limit`); 0: none beside the budget.
    slab_idle: std::sync::atomic::AtomicUsize,
    /// The bytes leased now (and not yet dropped): what relational work holds on the device, for the profile.
    live: std::sync::atomic::AtomicUsize,
    #[cfg(target_os = "macos")]
    pipelines: Mutex<HashMap<String, Slot>>,
    pool: Mutex<Pool>,
    /// The regions the leases below `SLAB_MIN` are chunks of (`Region`), by shard (`lease_shard`).
    regions: [Mutex<Vec<std::sync::Arc<Region>>>; LEASE_SHARDS],
    /// The admissions' bytes reserved and not yet leased (`reserve`, Q203): counted with the leases.
    reserved: std::sync::atomic::AtomicUsize,
    /// What threads keep on the device between strata (`Kept`), now and at most, for the profile and a refusal.
    kept: [std::sync::atomic::AtomicUsize; 1],
    kept_peak: [std::sync::atomic::AtomicUsize; 1],
}

/// What a thread keeps on the device between its strata, past every admission (Q203): its device joins' sort scratch
/// (`join::scratch`), given back as its outermost device stratum ends. Nothing else: no relation's copy outlives its
/// stratum (decision 0478 steps 1 and 3).
#[derive(Clone, Copy)]
pub enum Kept {
    Scratch = 0,
}

/// Notes that a thread's kept bytes of `kind` changed by `delta`.
pub fn kept_change(kind: Kept, delta: isize) {
    use std::sync::atomic::Ordering::Relaxed;
    let d = dev();
    let k = kind as usize;
    let now = if delta >= 0 {
        d.kept[k].fetch_add(delta as usize, Relaxed) + delta as usize
    } else {
        d.kept[k].fetch_sub(delta.unsigned_abs(), Relaxed).saturating_sub(delta.unsigned_abs())
    };
    d.kept_peak[k].fetch_max(now, Relaxed);
}

/// What threads keep on the device (`Kept`): per kind, the bytes now and the most at once.
pub fn kept() -> [(usize, usize); 1] {
    use std::sync::atomic::Ordering::Relaxed;
    let d = dev();
    [0].map(|k| (d.kept[k].load(Relaxed), d.kept_peak[k].load(Relaxed)))
}

fn dev() -> std::sync::Arc<Memory> {
    rerail_context::machine::<Memory>()
}

/// Sets how many bytes of idle slabs the pool keeps.
pub fn set_slab_idle_limit(bytes: usize) {
    dev().slab_idle.store(bytes.max(1), std::sync::atomic::Ordering::Relaxed);
}

impl Memory {
    fn slab_idle_limit(&self) -> usize {
        match self.slab_idle.load(std::sync::atomic::Ordering::Relaxed) {
            0 => usize::MAX,
            b => b,
        }
    }

    /// The bytes idle buffers may hold, with `need` more about to be leased: what the budget leaves past the ledger
    /// (`other`, its bytes now) and this memory's live leases and reservations. Never the driver's count, which counts
    /// every no-copy wrap of host memory again (decision 0435 §2). It reads nothing of the thread's run: a lease
    /// dropped on a thread with none (a pool's job after its run, decision 0442) asks it too.
    fn idle_room(&self, budgets: &crate::budget::Budgets, other: usize, need: usize) -> usize {
        budgets.metal().saturating_sub(other + self.live.load(std::sync::atomic::Ordering::Relaxed) + self.reserved.load(std::sync::atomic::Ordering::Relaxed) + need)
    }

    /// Releases idle buffers until they fit what `budgets` leave with `need` more leased (`Pool::trim`).
    fn trim(&self, budgets: &crate::budget::Budgets, need: usize) {
        let room = self.idle_room(budgets, other(), need);
        // Released after the pool's lock (`Pool::trim`).
        let gone = self.pool.lock().expect("the pool").trim(room, self.slab_idle_limit());
        drop(gone);
    }
}

/// What the ledger of `rerail-metal` reserves now: a launch's record of the application's buffers
/// (`launch::DispatchRecord`).
pub fn other_reserved() -> usize {
    other()
}

/// What the ledger of `rerail-metal` reserves now.
fn other() -> usize {
    other_ledger().map_or(0, |l| l.load(std::sync::atomic::Ordering::Acquire))
}

/// The ledger of `rerail-metal` this thread's run counts against (its machine's; a test thread's own), once its
/// reader is set.
fn other_ledger() -> Option<std::sync::Arc<std::sync::atomic::AtomicUsize>> {
    OTHER_RESERVED.get().map(|f| f())
}


#[cfg(test)]
thread_local! {
    /// A test's live leases, on its thread alone, once it counts them (`count_own_leases`): tests run side by side
    /// and `LIVE` is the process's, so a test that reads it sees other tests' leases come and go.
    static OWN_LIVE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// From now on, the budget on this test's thread counts this thread's leases and releases alone (from zero).
#[cfg(test)]
fn count_own_leases() {
    OWN_LIVE.with(|c| c.set(Some(0)));
}

/// The bytes leased now: `LIVE`, or a test's own (`count_own_leases`).
fn live() -> usize {
    #[cfg(test)]
    if let Some(own) = OWN_LIVE.with(std::cell::Cell::get) {
        return own;
    }
    dev().live.load(std::sync::atomic::Ordering::Relaxed)
}

fn live_add(bytes: usize) {
    dev().live.fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    OWN_LIVE.with(|c| c.set(c.get().map(|own| own + bytes)));
}

fn live_sub(bytes: usize) {
    dev().live.fetch_sub(bytes, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    OWN_LIVE.with(|c| c.set(c.get().map(|own| own - bytes)));
}

/// A profiler's hook (`set_lease_hook`): told each lease's buffer address and length when it is leased, and its address
/// with length 0 when it is dropped.
static LEASE_HOOK: OnceLock<fn(usize, usize)> = OnceLock::new();

/// Sets the hook told of every lease and its drop (the engine's heap sampler, which names the span that leased it).
pub fn set_lease_hook(hook: fn(usize, usize)) {
    let _ = LEASE_HOOK.set(hook);
}

/// A profiler's hook (`set_refusal_hook`): told of each lease or reservation past the Metal budget (`past_budget`),
/// with its message, so it can say what holds the budget then (the engine's heap sampler: the live leases by the span
/// that leased them).
static REFUSAL_HOOK: OnceLock<fn(&str)> = OnceLock::new();

/// Sets the hook told of every pass of the Metal budget.
pub fn set_refusal_hook(hook: fn(&str)) {
    let _ = REFUSAL_HOOK.set(hook);
}

/// Room for `need` more bytes in the Metal budget, made where it can be (`make_room`), else why not: what the run
/// holds, and the budget it would need (`--metal-mb`). Work placed on the device is never refused for its memory to
/// the CPU path (a refusal hid the device path's cost) nor waits for it (a wait deadlocked a level, every thread
/// waiting, each holding its wave, 2026-11-27): what does not fit is taken past the budget, with a warning
/// (`past_budget`, decision 0728).
pub fn room_for(need: usize, what: &str) -> Result<(), String> {
    if make_room(need) {
        return Ok(());
    }
    let (live, idle) = held_bytes();
    // What this thread's admission reserved and left it (none: no admission, or one spent), and what others reserve.
    let (left, admitted) = (RESERVE_LEFT.with(|r| r.get()), ADMITTED.with(|a| a.get()));
    let budget = crate::budget::metal();
    let wanted = metal_mb_holding(other() + live + reserved() + need);
    Err(format!(
        "{what} of {} MB past the Metal budget of {} MB ({} MB leased, {} MB idle, {} MB reserved by the buffer pool; this thread's admission {} MB, {} MB of it left, {} MB reserved in all; threads keep {} MB of join scratch): give it at least --metal-mb {wanted}",
        need >> 20, budget >> 20, live >> 20, idle >> 20, other() >> 20, admitted >> 20, left >> 20, reserved() >> 20, kept()[0].0 >> 20
    ))
}

/// The `--metal-mb` that holds `total` bytes in use: rounded up to 256 MB, and past the budget set (the hub's
/// `more_device_memory`, 2ffa3996f3, which named it as the run died; under decision 0728 the warning names it).
pub fn metal_mb_holding(total: usize) -> usize {
    total.div_ceil(1 << 20).next_multiple_of(256).max((crate::budget::metal() >> 20) + 256)
}

/// The times the Metal budget was passed (`past_budget`), and the most bytes past it: a warning, never a refusal
/// (decision 0728). The run goes on over the line; the profile's warnings name them.
static PAST: [std::sync::atomic::AtomicUsize; 2] = [std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0)];

/// The times the Metal budget was passed, and the most bytes past it (decision 0728).
pub fn budget_passed() -> (usize, usize) {
    (PAST[0].load(std::sync::atomic::Ordering::Relaxed), PAST[1].load(std::sync::atomic::Ordering::Relaxed))
}

/// A lease or reservation past the Metal budget by `past` bytes, taken: counted, the first few said on stderr, and
/// the profiler's hook told (what holds the budget then). Decision 0728: the budget is a warning line, not a refusal.
fn past_budget(why: &str, past: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    if PAST[0].fetch_add(1, Relaxed) < 4 {
        eprintln!("rerail: warning: {why} (going on past it; decision 0728)");
    }
    PAST[1].fetch_max(past, Relaxed);
    if let Some(hook) = REFUSAL_HOOK.get() {
        hook(why);
    }
}

/// The bytes the device's leases, its reservations and the buffer pool's ledger would pass the Metal budget by with
/// `need` more.
fn past_by(need: usize) -> usize {
    (other() + dev().live.load(std::sync::atomic::Ordering::Relaxed) + reserved() + need).saturating_sub(crate::budget::metal())
}

fn leased(b: &DeviceBuffer) {
    dev().live.fetch_add(b.length() as usize, std::sync::atomic::Ordering::Relaxed);
    if let Some(hook) = LEASE_HOOK.get() {
        hook(b.contents() as usize, b.length() as usize);
    }
}

/// The bytes no other lease can have until they come back: the pool's leases and the reservations not yet leased
/// (`admit`). Its idle buffers are not counted: room is made of them on demand (`make_room`).
pub fn bound_bytes() -> usize {
    dev().live.load(std::sync::atomic::Ordering::Relaxed) + reserved()
}

/// What `rerail-metal`'s ledger reserves now (0 until its reader is set): the count's last part (decision 0435 §3).
pub fn ledger_bytes() -> usize {
    other()
}

/// The bytes leased now, and the bytes the pool keeps idle: relational work's share of the device's memory.
pub fn held_bytes() -> (usize, usize) {
    let st_ = dev();
    let idle = st_.pool.lock().map_or(0, |p| p.held);
    (dev().live.load(std::sync::atomic::Ordering::Relaxed), idle)
}

/// The device and its one queue, as Metal's (Metal's own tier: decision 0440 step E).
#[cfg(target_os = "macos")]
pub struct Shared {
    /// The process's device in the device layer (`rerail_gpu`): what the pool leases from and blocks wrap for.
    pub layer: rerail_device::device::Device,
    /// The same device as Metal's, for the engine's kernels not yet on the device layer (decision 0440 step C).
    pub device: Device,
    pub queue: CommandQueue,
    /// The host's page size (a column wrapped without a copy must be page-aligned).
    pub page: usize,
    pub max_buffer: u64,
}

/// The process's device as Metal's, once something opened it, without opening it (`rerail_device::shared::opened`).
#[cfg(target_os = "macos")]
pub fn opened_device() -> Option<&'static metal::DeviceRef> {
    rerail_device::shared::opened().and_then(|s| s.device.metal()).map(|d| &**d)
}

/// The process's device in the device layer, whatever its backend (decision 0440 step C): what the pool leases
/// from and the blocks wrap for, and the queue the engine's kernels on the device layer submit to. On Metal the
/// same device and queue as [`get`]'s.
#[derive(Clone, Copy)]
pub struct Layer {
    pub device: &'static rerail_device::device::Device,
    /// What the process's queues are made from: only by [`Queue::new`], so every buffer the engine's work reaches is
    /// held (decision 0487 step 2).
    pub(crate) queue: &'static rerail_device::device::QueueRoot,
    /// The device's largest buffer.
    pub max_buffer: u64,
}

/// The process's device in the device layer: `None` without one. On Metal, `RERAIL_GPU=cpu` or `=opencl`.
pub fn layer() -> Option<Layer> {
    crate::blocks::install();
    let one = rerail_device::shared::get()?;
    rerail_blocks::ledger::hold_give_backs(rerail_device::device::populates(&one.device));
    Some(Layer { device: &one.device, queue: &one.queue, max_buffer: one.device.max_buffer_length() })
}

/// The process's device in the device layer, whatever its backend.
pub fn device() -> Result<&'static rerail_device::device::Device, String> {
    layer().map(|l| l.device).ok_or_else(|| "no device".to_owned())
}

/// Whether the device the join programs run on (`layer`) shares plain data between groups within a dispatch
/// (`rerail_device::device::shares_within_dispatch`): where it does not, a run compiles, lays out and turns as one
/// that does not share.
pub fn join_shares_within_dispatch() -> bool {
    rerail_device::device::shares_within_dispatch()
}

/// Holds what a queue's work reaches: the block or pooled lease each buffer lies in (by its contents' address), on
/// the submission's fence, read or written as the work declares (decision 0491 step 2). A buffer of the device's own
/// (`contents` 0, or memory no block or lease holds) is the device's to keep: its command buffer retains it.
struct Holds(std::sync::Arc<rerail_blocks::ledger::Fence>);

impl rerail_device::device::Watch for Holds {
    fn reaches(&self, buffer: &rerail_device::device::Buffer, write: bool, what: &'static str) {
        let at = buffer.contents() as usize;
        if at != 0 {
            rerail_blocks::region::bind_address(&self.0, at, write, what);
        }
    }

    fn written(&self, lo: usize, hi: usize) -> Option<Vec<(usize, usize)>> {
        Some(rerail_blocks::ledger::written(&self.0, lo, hi))
    }

    fn describe(&self, addr: usize) -> String {
        rerail_blocks::ledger::describe(addr)
    }
}

/// One submission on the process's queue (decision 0487 step 2): the only way the engine makes a queue on the
/// process's device. Every buffer its launches bind or make resident, and every copy's and fill's, is held by its
/// fence as it is enqueued, so no caller has to remember one, and nothing it reaches is freed, given back or reused
/// before the work completes. Encoded through it as a `ComputeQueue` (`Deref`); [`Queue::flush`] commits it.
pub struct Queue {
    queue: rerail_device::device::ComputeQueue,
    fence: std::sync::Arc<rerail_blocks::ledger::Fence>,
}

impl Queue {
    pub fn new() -> Result<Queue, String> {
        Queue::on(layer().ok_or("no device")?)
    }

    /// One submission on `layer`'s queue (the process's).
    pub fn on(layer: Layer) -> Result<Queue, String> {
        let fence = rerail_blocks::ledger::Fence::new();
        let queue = rerail_device::device::ComputeQueue::watched(layer.queue, std::sync::Arc::new(Holds(fence.clone())));
        Ok(Queue { queue, fence })
    }

    /// Its submission's fence: what a caller registers a use on that no buffer of its binds names.
    pub fn fence(&self) -> &std::sync::Arc<rerail_blocks::ledger::Fence> {
        &self.fence
    }

    /// Commits its work: what to wait for. What it reached is held until that completes.
    pub fn flush(mut self) -> Flushed {
        // After every conflicting submission made before it on another thread (decision 0751 §3).
        self.fence.admit();
        let event = self.queue.flush();
        self.fence.mark_committed();
        Flushed { event: Some(event), fence: self.fence.clone() }
    }
}

impl std::ops::Deref for Queue {
    type Target = rerail_device::device::ComputeQueue;
    fn deref(&self) -> &rerail_device::device::ComputeQueue {
        &self.queue
    }
}

/// A committed [`Queue`]'s work. Its fence completes when the work has: at [`Flushed::await_`], or at its drop,
/// which waits for the work first (a submission let go unawaited still holds what it reads).
pub struct Flushed {
    event: Option<rerail_device::device::ComputeEvent>,
    fence: std::sync::Arc<rerail_blocks::ledger::Fence>,
}

impl Flushed {
    /// Waits for the work; then what it reached may go.
    pub fn await_(&self) -> Result<(), String> {
        let done = self.event().await_();
        self.fence.complete();
        done
    }

    pub fn event(&self) -> &rerail_device::device::ComputeEvent {
        self.event.as_ref().expect("a flushed queue's event lives until dropped")
    }

    pub fn fence(&self) -> &std::sync::Arc<rerail_blocks::ledger::Fence> {
        &self.fence
    }

    pub fn is_complete(&self) -> bool {
        self.event().is_complete()
    }

    pub fn gpu_seconds(&self) -> f64 {
        self.event().gpu_seconds()
    }
}

impl Drop for Flushed {
    fn drop(&mut self) {
        if !self.fence.is_complete() {
            if let Some(e) = &self.event {
                let _ = e.await_();
            }
            self.fence.complete();
        }
    }
}

/// The process's device and queue as Metal's: `None` without a Metal device. Metal's tier (its pipelines and
/// archives, its command buffers' timeline) uses it; everything else, the device layer's `layer`.
#[cfg(target_os = "macos")]
pub fn get() -> Option<&'static Shared> {
    static SHARED: OnceLock<Option<Shared>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            // The pool's blocks are handed out by the one policy (decision 0342).
            crate::blocks::install();
            objc::rc::autoreleasepool(|| {
                // The forest's (the lowest crate that uses Metal): one device and one queue for the process.
                let one = rerail_device::shared::get()?;
                // None when the process's kernels run elsewhere (`RERAIL_GPU=cpu`): the engine's lanes stay on the host.
                let (device, queue): (Device, CommandQueue) = (one.device.metal()?.clone(), one.queue.metal()?.clone());
                let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(1) as usize;
                let max_buffer = device.max_buffer_length();
                Some(Shared { layer: one.device.clone(), device, queue, page, max_buffer })
            })
        })
        .as_ref()
}

/// A pipeline's slot: made once. A thread that asks while another makes it waits for that one (the prewarm's
/// compile is not done twice by a job that needs it first).
#[cfg(target_os = "macos")]
type Slot = std::sync::Arc<Mutex<Option<ComputePipelineState>>>;

/// The pipeline kept under `key`, made by `make` the first time. A caller that finds another thread making it
/// waits, scored as the phase `pipeline wait` (a cold job, like the compile itself).
#[cfg(target_os = "macos")]
pub fn pipeline<E>(key: &str, make: impl FnOnce() -> Result<ComputePipelineState, E>) -> Result<ComputePipelineState, E> {
    let slot = std::sync::Arc::clone(dev().pipelines.lock().expect("the pipelines").entry(key.to_owned()).or_default());
    let mut s = match slot.try_lock() {
        Ok(s) => s,
        Err(std::sync::TryLockError::WouldBlock) => crate::score::phase("pipeline wait", || slot.lock().unwrap_or_else(|p| p.into_inner())),
        Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
    };
    if let Some(p) = &*s {
        return Ok(p.clone());
    }
    let p = crate::score::phase("pipeline compile", make)?;
    *s = Some(p.clone());
    Ok(p)
}

#[derive(Default)]
struct Pool {
    /// Idle buffers by class, each with when it came back (a count), the oldest first.
    idle: HashMap<usize, Vec<(u64, Idle)>>,
    /// Bytes idle: all, and in slabs.
    held: usize,
    held_slabs: usize,
    returned: u64,
    /// Buffer leases made and served from the pool, for the profile.
    made: u64,
    reused: u64,
    /// Idle buffers released (to fit the budget, or all at once): a returned block another lease of its class did
    /// not take (`released_idle`).
    released: u64,
    /// Deferrable leases whose file was made, and reused (`return_deferrable`).
    files_made: u64,
    files_reused: u64,
    /// Idle deferrable files (archived segments) by directory and class, the oldest first, and how many in all.
    files: HashMap<(std::path::PathBuf, usize), Vec<(u64, std::path::PathBuf)>>,
    files_idle: usize,
}

/// An idle buffer of the pool, with the ledger its leases hold it by (`Tracked::on`): one from when the buffer is made
/// to when it is released, still found by its address while it waits for its next lease. A lease made a ledger of its
/// own, and its return let it go: two writes a lease of the list every bind reads (`ledger::BLOCKS`), whose waits were
/// 60 of the 662 samples of `flow0`'s fixpoint on a Mac. Dropped (released), it forgets its ledger, then its buffer
/// goes.
struct Idle {
    buffer: Option<DeviceBuffer>,
    ledger: Option<std::sync::Arc<rerail_blocks::ledger::Ledger>>,
}

impl Idle {
    fn lease(mut self) -> (DeviceBuffer, Option<std::sync::Arc<rerail_blocks::ledger::Ledger>>) {
        (self.buffer.take().expect("an idle buffer"), self.ledger.take())
    }
}

impl Drop for Idle {
    fn drop(&mut self) {
        if let Some(l) = self.ledger.take() {
            rerail_blocks::ledger::forget(&l);
        }
    }
}

fn class(bytes: usize) -> usize {
    let bytes = bytes.max(SMALLEST);
    if bytes <= 1 << 20 {
        return bytes.next_power_of_two();
    }
    // Four classes a doubling: p, 1¼p, 1½p, 1¾p (p a power of two), each a multiple of 16 KiB.
    let p = 1usize << (usize::BITS - 1 - bytes.leading_zeros());
    (4..=8).map(|q| p / 4 * q).find(|&c| c >= bytes).expect("2p covers it")
}

impl Pool {
    /// Takes the least recently returned idle buffers out until they fit `room` (what the budget leaves: `Memory::
    /// idle_room`), and the slabs `slab_limit` (the slab cap, when set). They are released where the caller drops them,
    /// after the pool's lock: a release unmaps its memory, and every lease and return waited for it (the data layer's
    /// rules on a Mac: 122 of the 662 samples of `flow0`'s fixpoint in this lock's waits).
    #[must_use = "the buffers taken out are released when dropped, after the pool's lock"]
    fn trim(&mut self, room: usize, slab_limit: usize) -> Vec<Idle> {
        let mut gone = Vec::new();
        while self.held > room || self.held_slabs > slab_limit {
            match self.release_oldest(self.held <= room) {
                Some(b) => gone.push(b),
                None => break,
            }
        }
        gone
    }

    /// Takes out the least recently returned idle buffer (a slab's, with `slabs_only`), where there is one.
    fn release_oldest(&mut self, slabs_only: bool) -> Option<Idle> {
        let oldest = self
            .idle
            .iter()
            .filter(|(c, v)| !v.is_empty() && (!slabs_only || **c >= SLAB_MIN))
            .min_by_key(|(_, v)| v[0].0)
            .map(|(c, _)| *c);
        let c = oldest?;
        let (_, b) = self.idle.get_mut(&c).unwrap().remove(0);
        self.released += 1;
        self.held -= c;
        if c >= SLAB_MIN {
            self.held_slabs -= c;
        }
        Some(b)
    }

    fn take(&mut self, class: usize) -> Option<(DeviceBuffer, Option<std::sync::Arc<rerail_blocks::ledger::Ledger>>)> {
        let b = self.idle.get_mut(&class).and_then(Vec::pop)?.1;
        self.held -= class;
        if class >= SLAB_MIN {
            self.held_slabs -= class;
        }
        Some(b.lease())
    }
}

/// A shared buffer of the pool, returned to it when dropped.
pub struct Pooled {
    /// The machine's device it was leased from, and goes back to, and that machine's budgets, which its return trims
    /// the pool to: on whichever thread drops it, in a run or none.
    on: std::sync::Arc<Memory>,
    buffer: Option<DeviceBuffer>,
    budgets: std::sync::Arc<crate::budget::Budgets>,
    /// Whether it goes back to the pool (a buffer past the largest class is made to size and released).
    keep: bool,
    /// Made for this lease (zero, never written), else recycled (another lease's bytes).
    fresh: bool,
    /// Its ledger (decision 0487 step 3): a kernel's bind of its bytes, found by their address, holds it, and its
    /// return to the pool (`Back`) waits for that work, whoever holds the lease and whether or not they remember.
    /// None for a buffer whose memory the host cannot reach (it is no block's, and its command buffer retains it).
    held: Option<rerail_blocks::ledger::Tracked<Option<Back>>>,
    /// The ledger of `rerail-metal` its lease counted against (`other_ledger`), which its return trims the pool by:
    /// taken where it was leased, as `on` is, so a drop on a thread with no run reads no machine's.
    other: Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    /// The region it is a chunk of, and its offset there (`region_lease`); none for a buffer of its own.
    region: Option<(std::sync::Arc<Region>, usize)>,
}

/// A lease's buffer on its way back to the pool, once no queued work reaches it (`Pooled::held`).
struct Back {
    on: std::sync::Arc<Memory>,
    budgets: std::sync::Arc<crate::budget::Budgets>,
    buffer: DeviceBuffer,
    /// The region it is a chunk of, and its offset there: it goes back to the region.
    region: Option<(std::sync::Arc<Region>, usize)>,
    /// Its lease's ledger (`Pooled::other`).
    other: Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    /// The ledger its leases hold it by, kept with it while it is idle (`Idle`).
    ledger: Option<std::sync::Arc<rerail_blocks::ledger::Ledger>>,
}

impl Drop for Back {
    fn drop(&mut self) {
        let b = self.buffer.clone();
        let class = b.length() as usize;
        if let Some((region, at)) = self.region.take() {
            region_return(&self.on, region, at, class);
            return;
        }
        let mut p = self.on.pool.lock().expect("the pool");
        p.returned += 1;
        let at = p.returned;
        p.held += class;
        if class >= SLAB_MIN {
            p.held_slabs += class;
        }
        p.idle.entry(class).or_default().push((at, Idle { buffer: Some(b), ledger: self.ledger.take() }));
        let room = self.on.idle_room(&self.budgets, self.other.as_ref().map_or(0, |l| l.load(std::sync::atomic::Ordering::Acquire)), 0);
        let gone = p.trim(room, self.on.slab_idle_limit());
        drop(p);
        drop(gone);
    }
}

impl Pooled {
    /// A lease of `buffer`, held by a ledger where the host reaches its memory: the one it kept idle (`Idle`), else
    /// one of its own.
    fn of(buffer: DeviceBuffer, keep: bool, fresh: bool, ledger: Option<std::sync::Arc<rerail_blocks::ledger::Ledger>>) -> Pooled {
        let base = buffer.contents().cast::<u8>();
        let held = (!base.is_null()).then(|| match ledger {
            Some(l) => rerail_blocks::ledger::Tracked::on(None, l),
            None => rerail_blocks::ledger::Tracked::new(None, base, buffer.length() as usize),
        });
        Pooled { on: dev(), budgets: crate::budget::budgets(), buffer: Some(buffer), keep, fresh, held, other: other_ledger(), region: None }
    }


    /// The lease's buffer in the device layer.
    pub fn device_buffer(&self) -> &DeviceBuffer {
        self.buffer.as_ref().expect("a leased buffer")
    }

    /// Releases the buffer to Metal instead of the pool: a command buffer still encoding or running holds it until
    /// it completes, and no later lease can be handed it meanwhile.
    pub fn release(mut self) {
        self.keep = false;
    }

    /// `release`, for a lease held in place (a `Tracked` one): it goes to Metal, not the pool, when dropped.
    pub fn released(&mut self) {
        self.keep = false;
    }

    /// Whether the buffer was made for this lease, so it reads zero; else it holds an earlier lease's bytes.
    pub fn fresh(&self) -> bool {
        self.fresh
    }

    /// The buffer's length in bytes, on every backend.
    pub fn length(&self) -> u64 {
        self.device_buffer().length()
    }

    /// The buffer's host address (on every backend: the pool's buffers are the host's memory).
    pub fn host(&self) -> *mut u8 {
        self.device_buffer().contents().cast()
    }

    /// Hands the lease to `cmd`: it goes back to the pool when `cmd` completes, not before (a GPU read is never
    /// overtaken by the next lease's host writes).
    #[cfg(target_os = "macos")]
    pub fn after(self, cmd: &metal::CommandBufferRef) {
        let held = Mutex::new(Some(self));
        let done = block::ConcreteBlock::new(move |_: &metal::CommandBufferRef| drop(held.lock().map(|mut h| h.take())));
        cmd.add_completed_handler(&done.copy());
    }

    /// A lease of at least `bytes` holding this one's first `used` bytes: the move of something that outgrew its
    /// buffer. This lease goes back to the pool; its holder made sure no command reads it still.
    pub fn grow(self, bytes: usize, used: usize) -> Result<Pooled, String> {
        assert!(used <= self.length() as usize && used <= bytes);
        let next = lease(bytes)?;
        // SAFETY: both leases are the caller's, each at least `used` bytes long, and no command uses either.
        unsafe { std::ptr::copy_nonoverlapping(self.host(), next.host(), used) };
        Ok(next)
    }
}

/// A pooled buffer as a block's memory.
impl rerail_blocks::block::Backing for Pooled {
    fn base(&self) -> *mut u8 {
        self.host()
    }

    fn len(&self) -> usize {
        self.length() as usize
    }

    fn buffer(&self) -> Option<DeviceBuffer> {
        self.buffer.clone()
    }
}

/// A block of `kind` in a pooled slab of at least `bytes`: bound to the device by the slab's own buffer, which a
/// command has used before when it is recycled, so no dispatch pays to map it.
pub fn lease_block(kind: u32, bytes: usize) -> Result<rerail_blocks::Block, String> {
    let slab = lease(bytes.max(SLAB_MIN))?;
    Ok(rerail_blocks::Block::over(kind, Box::new(slab)))
}

/// `lease_block`, kept within the Metal budget (`lease_within`).
pub fn lease_block_within(kind: u32, bytes: usize) -> Result<rerail_blocks::Block, String> {
    let slab = lease_within(bytes.max(SLAB_MIN))?;
    Ok(rerail_blocks::Block::over(kind, Box::new(slab)))
}

/// A block for one of a device join's own relations (decision 0325 step 5: a view it makes, a fixpoint's total): a
/// pooled buffer of the relation's size, leased as a join's buffer is (`lease_for_join`: bounded by the budget inside
/// `within_budget`, where a refusal runs the work on the CPU), and back in the pool when the relation goes. No slab's
/// least size: shared 16 MB blocks, kept by any relation in them, refused small views their room. The block policy's
/// alone (`Size::Exact` in `Budget::Join`, Q205): every block is leased through it.
pub(crate) fn lease_block_for_join(kind: u32, bytes: usize) -> Result<rerail_blocks::Block, String> {
    let slab = lease_for_join(bytes.max(rerail_blocks::alloc::EXACT_MIN), false)?;
    Ok(rerail_blocks::Block::over(kind, Box::new(slab)))
}

/// Moves an open block into a pooled slab of at least `bytes`: one copy of what it holds. No command may be
/// reading the block (it is moved between passes, as its chunks are made).
pub fn grow_block(b: rerail_blocks::Block, bytes: usize) -> Result<rerail_blocks::Block, String> {
    let slab = lease(bytes.max(SLAB_MIN))?;
    Ok(b.relocate(Box::new(slab)))
}

/// Idle deferrable files the pool keeps at most, all classes (each beyond is removed): they hold disk, not memory.
const IDLE_FILES: usize = 16;

/// A deferrable lease (decision 0295 §1): a block of `kind` in a file-backed shared mapping of at least `bytes` at
/// `path`, wrapped for the device once. It counts in the one budget as a live lease until it is sealed
/// (`Deferrable::seal`, at the wave's end) or dropped; then its pages are the OS's. A file the writer gave back
/// (`return_deferrable`) in the same directory and of the same class is reused, renamed to `path`: its pages may
/// still be cached, and the block zeroes what it allocates in it.
pub fn lease_deferrable(kind: u32, bytes: usize, path: &std::path::Path) -> Result<rerail_blocks::deferrable::Deferrable, String> {
    lease_file(kind, bytes, path, true)
}

/// `lease_deferrable` for the host's writes alone (the store's writer): no wrap for the device, whose wire on the
/// pages would hold their writeback some 200 ms (§7).
pub fn lease_deferrable_host(kind: u32, bytes: usize, path: &std::path::Path) -> Result<rerail_blocks::deferrable::Deferrable, String> {
    lease_file(kind, bytes, path, false)
}

fn lease_file(kind: u32, bytes: usize, path: &std::path::Path, for_device: bool) -> Result<rerail_blocks::deferrable::Deferrable, String> {
    let class = class(bytes.max(SLAB_MIN));
    let dir = path.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    let reused = {
        let st_ = dev();
        let mut p = st_.pool.lock().expect("the pool");
        let found = p.files.get_mut(&(dir, class)).and_then(Vec::pop).map(|(_, f)| f);
        if found.is_some() {
            p.files_idle -= 1;
        }
        found
    };
    let fresh = match reused {
        Some(old) => std::fs::rename(&old, path).is_err(),
        None => true,
    };
    let device = if for_device { layer().map(|s| s.device) } else { None };
    let mut d = rerail_blocks::deferrable::Deferrable::create(path, kind, class, fresh, device).map_err(|e| format!("{}: {e}", path.display()))?;
    let on = dev();
    on.live.fetch_add(class, std::sync::atomic::Ordering::Relaxed);
    d.on_release(move || {
        on.live.fetch_sub(class, std::sync::atomic::Ordering::Relaxed);
    });
    let st_ = dev();
    let mut p = st_.pool.lock().expect("the pool");
    if fresh {
        p.files_made += 1;
    } else {
        p.files_reused += 1;
    }
    Ok(d)
}

/// `lease_deferrable`, kept within the Metal budget (`lease_within`).
pub fn lease_deferrable_within(kind: u32, bytes: usize, path: &std::path::Path) -> Result<rerail_blocks::deferrable::Deferrable, String> {
    let need = class(bytes.max(SLAB_MIN));
    if !make_room(need) {
        past_budget(&format!("device budget: a deferrable lease of {} MB past the Metal budget of {} MB", need >> 20, crate::budget::metal() >> 20), past_by(need));
    }
    lease_deferrable(kind, bytes, path)
}

/// Gives the pool back a deferrable segment's file once the writer has archived it (decision 0295 §4), with the
/// slab's length (`Deferrable::slab_len`, `Sealed::slab_len`): the next lease of its class in its directory reuses
/// it. Past `IDLE_FILES`, the oldest is removed.
pub fn return_deferrable(path: std::path::PathBuf, slab_len: usize) {
    let dir = path.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    let st_ = dev();
    let mut p = st_.pool.lock().expect("the pool");
    p.returned += 1;
    let at = p.returned;
    p.files.entry((dir, slab_len)).or_default().push((at, path));
    p.files_idle += 1;
    while p.files_idle > IDLE_FILES {
        // The least recently returned: each list is oldest first.
        let Some(k) = p.files.iter().filter(|(_, v)| !v.is_empty()).min_by_key(|(_, v)| v[0].0).map(|(k, _)| k.clone()) else { break };
        let (_, old) = p.files.get_mut(&k).unwrap().remove(0);
        p.files_idle -= 1;
        let _ = std::fs::remove_file(old);
    }
}

impl std::ops::Deref for Pooled {
    type Target = DeviceBuffer;
    fn deref(&self) -> &DeviceBuffer {
        self.device_buffer()
    }
}

impl Drop for Pooled {
    fn drop(&mut self) {
        let Some(b) = self.buffer.take() else { return };
        let region = self.region.take();
        // A region's chunk: its region's lease counts the bytes.
        if region.is_none() {
            self.on.live.fetch_sub(b.length() as usize, std::sync::atomic::Ordering::Relaxed);
        }
        if let Some(hook) = LEASE_HOOK.get() {
            hook(b.contents() as usize, 0);
        }
        // Released to the device instead (`release`): its command buffers retain it. Else back to the pool once no
        // queued work reaches it: the next lease's host writes are never ordered before a queued kernel's reads. A
        // region's chunk goes back to its region either way.
        let mut back = (self.keep || region.is_some()).then(|| Back { on: self.on.clone(), budgets: self.budgets.clone(), buffer: b, region, other: self.other.clone(), ledger: None });
        match self.held.take() {
            Some(mut held) => {
                // Back to the pool, its ledger with it (`Idle`); else to the device, its ledger forgotten.
                // A region's chunk's own ledger goes with it (its memory is its region's block's, decision 0749).
                let pooled = back.as_ref().is_some_and(|b| b.region.is_none());
                if let Some(back) = back.as_mut().filter(|_| pooled) {
                    back.ledger = Some(held.ledger().clone());
                }
                held.keep_ledger(pooled);
                *held = back;
            }
            None => drop(back),
        }
    }
}

/// A measurement aid: `RERAIL_DEVICE_TRACE` prints where each new buffer of 4 MB or more is made.
fn traced_new(bytes: usize) {
    if bytes >= 4 << 20 && std::env::var_os("RERAIL_DEVICE_TRACE").is_some() {
        eprintln!("RERAIL_DEVICE_TRACE a new buffer of {} MB:\n{}", bytes >> 20, std::backtrace::Backtrace::force_capture());
    }
}

/// A buffer of at least `bytes`. Its contents are a previous lease's: every reader writes it first.
pub fn lease(bytes: usize) -> Result<Pooled, String> {
    // The process's device's memory, which the host's work reads in place too; the host's where it has none.
    let shared = match layer() {
        Some(l) => l,
        None => return Err("no device".to_owned()),
    };
    let class = class(bytes);
    if class as u64 > shared.max_buffer {
        if bytes as u64 > shared.max_buffer {
            return Err(format!("a buffer of {bytes} bytes is past the device's largest ({})", shared.max_buffer));
        }
        traced_new(bytes);
        let b = rerail_device::device::alloc_uninitialized_array_sync::<u8>(shared.device, bytes);
        leased(&b);
        return Ok(Pooled::of(b, false, true, None));
    }
    if class < SLAB_MIN {
        return region_lease(&dev(), class);
    }
    // A CPU device's memory (the host's, or the process's device when it is the CPU) is the allocator's, which keeps
    // what is given back for its next request and returns its pages to the system once they sit unused
    // (`dirty_decay_ms`): a lease of it is made and given back, never kept idle here. Kept, the pool held the freed
    // leases to the budget, their pages written and resident, on top of the allocator's: 1.4 GB of a 4.8 GB peak on
    // all at an 8 GB budget, for about 1% of the run's instructions (2026-11-27, m3, the CPU device). The small ones
    // are its regions' chunks (`region_lease`).
    if shared.device.is_cpu() {
        traced_new(class);
        let b = crate::score::phase("new buffer", || rerail_device::device::alloc_uninitialized_array_sync::<u8>(shared.device, class));
        leased(&b);
        return Ok(Pooled::of(b, false, true, None));
    }
    let st_ = dev();
    let mut p = st_.pool.lock().expect("the pool");
    if let Some((b, ledger)) = p.take(class) {
        p.reused += 1;
        drop(p);
        leased(&b);
        return Ok(Pooled::of(b, true, false, ledger));
    }
    p.made += 1;
    // A new buffer: idle ones give way to it first, so the budget holds both.
    let gone = p.trim(st_.idle_room(&crate::budget::budgets(), other(), class), st_.slab_idle_limit());
    drop(p);
    drop(gone);
    traced_new(class);
    let b = crate::score::phase("new buffer", || rerail_device::device::alloc_uninitialized_array_sync::<u8>(shared.device, class));
    leased(&b);
    Ok(Pooled::of(b, true, true, None))
}

/// What else holds the device's budget beside relational work (the buffer pool's reservations, `rerail-metal`'s
/// ledger): set by its owner, which this crate cannot depend on.
static OTHER_RESERVED: OnceLock<fn() -> std::sync::Arc<std::sync::atomic::AtomicUsize>> = OnceLock::new();

/// Sets the reader of what else holds the Metal budget (`lease_within`): the ledger the calling thread's run counts
/// against, which a lease keeps (`Pooled`).
pub fn set_other_reserved(reader: fn() -> std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let _ = OTHER_RESERVED.set(reader);
}

/// What gives way when the budget is short, after the idle buffers (`set_evictor`), in the order they were set: each
/// retires one thing it holds that no batch reads (the residency's least recently used slab, a matcher wave's kept
/// workspace) and says whether it did. None may wait for a lock (they are called from inside allocations): a holder
/// one cannot reach now is skipped.
static EVICTORS: Mutex<Vec<fn() -> bool>> = Mutex::new(Vec::new());

/// Adds an evictor (each once; a second call with the same one is ignored).
pub fn set_evictor(f: fn() -> bool) {
    let mut e = EVICTORS.lock().expect("the evictors");
    if !e.iter().any(|g| std::ptr::fn_addr_eq(*g, f)) {
        e.push(f);
    }
}

/// Retires one holding of the first evictor that has one; whether one did.
fn evict_one() -> bool {
    let evictors: Vec<fn() -> bool> = EVICTORS.lock().expect("the evictors").clone();
    evictors.iter().any(|f| f())
}

/// Makes room in the Metal budget for `need` more bytes: idle buffers released, least recently returned first, then
/// the evictors' holdings retired one at a time while they have any. Whether the ledger's reservations, the live leases
/// and `need` fit the budget now. A retired holding reached by a batch still running comes back later.
pub fn make_room(need: usize) -> bool {
    let fits = || other() + dev().live.load(std::sync::atomic::Ordering::Relaxed) + reserved() + need <= crate::budget::metal();
    loop {
        dev().trim(&crate::budget::budgets(), need);
        if fits() {
            return true;
        }
        if !evict_one() {
            return false;
        }
    }
}

/// A lease that keeps within the Metal budget (`crate::budget::metal`, decision 0126): room is made for it
/// (`make_room`), else it is taken past the budget with a warning (`room_for`'s message, `past_budget`: decision
/// 0728). The device joins'
/// buffers are leased so: without it, their waves and the strata run apart from them held up to 600 MB of a 512 MB
/// budget.
pub fn lease_within(bytes: usize) -> Result<Pooled, String> {
    let need = class(bytes);
    // Out of this thread's reservation (`admit`), where it has one: its room was made when it was taken.
    if RESERVE_LEFT.with(|r| r.get()) >= need {
        RESERVE_LEFT.with(|r| r.set(r.get() - need));
        dev().reserved.fetch_sub(need, std::sync::atomic::Ordering::Relaxed);
        return lease(bytes);
    }
    // A region's chunk, where the budget holds it: taken without making room. `make_room` trims the pool under its
    // one lock, which every join worker met at each lease (0.11 s of the head's on-CPU 55.9 s on m3's `all`,
    // 2026-11-29); a chunk of a region held adds no memory, and one past the budget makes room (and warns) as before.
    if need < SLAB_MIN
        && other() + dev().live.load(std::sync::atomic::Ordering::Relaxed) + reserved() + need <= crate::budget::metal()
    {
        return lease(bytes);
    }
    if let Err(why) = room_for(need, "a lease") {
        past_budget(&why, past_by(need));
    }
    lease(bytes)
}

/// Takes `bytes` out of this thread's reservation (`admit`) where it holds that much, and says whether it did: for a
/// buffer another ledger reserves (`rerail-metal`'s: a matcher wave's workspace), whose room the admission made. The
/// bytes are then that ledger's, no longer the reservation's: counted once.
pub fn draw_reserved(bytes: usize) -> bool {
    RESERVE_LEFT.with(|r| {
        if bytes == 0 || r.get() < bytes {
            return false;
        }
        r.set(r.get() - bytes);
        dev().reserved.fetch_sub(bytes, std::sync::atomic::Ordering::Relaxed);
        true
    })
}

/// Admission (Q203): a stratum placed on the device reserves the bytes its tables are expected to take, whole, before
/// it encodes anything (decision 0386); its bounded leases are then drawn from the reservation (`lease_within`). Room
/// is made for it (`make_room`), else it is taken past the budget, with a warning (`room_for`'s message,
/// `past_budget`: decision 0728, the budget is a warning line): it neither waits (a wait deadlocked a level) nor sends
/// the stratum to the CPU.
pub fn admit(bytes: usize) -> Admitted {
    if bytes == 0 || q180_off("admit") {
        return Admitted;
    }
    if let Err(why) = room_for(bytes, "an admission") {
        past_budget(&why, past_by(bytes));
    }
    dev().reserved.fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    RESERVE_LEFT.with(|r| r.set(r.get() + bytes));
    ADMITTED.with(|a| a.set(a.get() + bytes));
    Admitted
}

/// A measurement aid (Q203): `RERAIL_Q180_OFF`, a comma list of `est` (tables sized by the planner's estimates),
/// `admit` (admission), and `chunk` (chunks sized by host memory), turns those off,
/// so one binary measures each against the run without it in one job.
pub fn q180_off(what: &str) -> bool {
    // The run's setting (decision 0442).
    let off: Vec<String> = rerail_context::setting(|| std::env::var("RERAIL_Q180_OFF").map(|v| v.split(',').map(|s| s.trim().to_owned()).collect()).unwrap_or_default());
    off.iter().any(|s| s == what)
}

/// The device's memory now, for a failure's message: the pool's leases, its idle buffers, the reservations not yet
/// leased, and the buffer pool's ledger, of the Metal budget.
pub fn describe() -> String {
    let (live, idle) = held_bytes();
    format!(
        "{} MB leased, {} MB idle, {} MB reserved, {} MB in the buffer pool's ledger, of {} MB",
        live >> 20, idle >> 20, reserved() >> 20, other() >> 20, crate::budget::metal() >> 20
    )
}

/// A stratum's reservation (`admit`): what its leases did not take goes back when it is dropped, after it encoded.
#[must_use]
pub struct Admitted;

impl Drop for Admitted {
    /// In the thread's teardown (a reservation a thread-local held) its counts are gone: what it reserved is not.
    fn drop(&mut self) {
        let left = RESERVE_LEFT.try_with(|r| r.replace(0)).unwrap_or(0);
        let _ = ADMITTED.try_with(|a| a.set(0));
        dev().reserved.fetch_sub(left, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The bytes reserved and not yet leased (`admit`).
fn reserved() -> usize {
    dev().reserved.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    /// This thread's reservation not yet leased.
    static RESERVE_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// What this thread's admissions under way reserved in all (a refusal's message: the room it came under).
    static ADMITTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Releases idle buffers until they fit what the budget leaves: for a reservation made outside the pool (the
/// ledger's), after it is made.
pub fn trim_idle() {
    dev().trim(&crate::budget::budgets(), 0);
}

/// The idle buffers the pool has released so far (to fit the budget, or all at once: `drop_free`, `drop_idle`).
pub fn released_idle() -> u64 {
    dev().pool.lock().expect("the pool").released
}

thread_local! {
    /// Whether this thread's leases keep within the budget (`within_budget`).
    static BOUNDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with this thread's device-join leases (`crate::gpu::join::Held`) bounded by the Metal budget
/// (`lease_within`): the logic engine's device joins, whose leases past it are taken with a warning (decision 0728),
/// never refused to the CPU. Elsewhere (the executor's GPU lane) a lease is not bounded.
pub fn within_budget<R>(f: impl FnOnce() -> R) -> R {
    let was = BOUNDED.with(|b| b.replace(true));
    let out = f();
    BOUNDED.with(|b| b.set(was));
    out
}

/// A lease for a device join's buffer: bounded inside `within_budget`, else as `lease`.
pub fn lease_for_join(bytes: usize, zeroed: bool) -> Result<Pooled, String> {
    match (BOUNDED.try_with(std::cell::Cell::get).unwrap_or(false), zeroed) {
        (true, false) => lease_within(bytes),
        (true, true) => lease_zeroed_within(bytes),
        (false, false) => lease(bytes),
        (false, true) => lease_zeroed(bytes),
    }
}

/// `lease_within`, its first `bytes` zero.
pub fn lease_zeroed_within(bytes: usize) -> Result<Pooled, String> {
    let b = lease_within(bytes)?;
    // SAFETY: the lease is this caller's alone, its buffer at least `bytes` long and not in use by any command.
    unsafe { std::ptr::write_bytes(b.host(), 0, bytes) };
    Ok(b)
}

/// A buffer of at least `bytes`, its first `bytes` zero (written here: a new buffer is not zeroed).
pub fn lease_zeroed(bytes: usize) -> Result<Pooled, String> {
    let b = lease(bytes)?;
    // SAFETY: the lease is this caller's alone, its buffer at least `bytes` long and not in use by any command.
    unsafe { std::ptr::write_bytes(b.host(), 0, bytes) };
    Ok(b)
}

/// The pool's counts: bytes idle, buffer leases made, buffer leases served from the pool.
pub fn pool_counts() -> (usize, u64, u64) {
    let st_ = dev();
    let p = st_.pool.lock().expect("the pool");
    (p.held, p.made, p.reused)
}

/// Deferrable leases whose file was made, and reused.
pub fn file_counts() -> (u64, u64) {
    let st_ = dev();
    let p = st_.pool.lock().expect("the pool");
    (p.files_made, p.files_reused)
}

/// Releases every idle buffer and every pipeline (the engine's drop after its last execution, decision 0032).
pub fn drop_idle() {
    let st_ = dev();
    let mut p = st_.pool.lock().expect("the pool");
    p.released += p.idle.values().map(|v| v.len() as u64).sum::<u64>();
    // Released after the pool's lock (`Pool::trim`).
    let idle = std::mem::take(&mut p.idle);
    p.held = 0;
    p.held_slabs = 0;
    drop(p);
    drop(idle);
    // The regions no lease holds a chunk of, their buffers back to the pool.
    for shard in &st_.regions {
        shard.lock().expect("the regions").retain(|r| r.live.load(std::sync::atomic::Ordering::Acquire) > 0);
    }
    #[cfg(target_os = "macos")]
    dev().pipelines.lock().expect("the pipelines").clear();
}

/// Releases idle buffers, least recently returned first, until `need` more bytes fit the Metal budget beside the
/// ledger's reservations, the live leases and the idle buffers kept (`make_room`'s first step; nothing evicted). A
/// check of the budget left that counts idle buffers as held (`rerail_metal::runtime::relational_bytes_left`) makes
/// its room so first: idle buffers are room made on demand, and another lane's left in the pool are not spent.
pub fn trim_idle_for(need: usize) {
    dev().trim(&crate::budget::budgets(), need);
}

/// Releases every idle buffer, keeping the pipelines: what a lane gives back to the device's budget after a refusal
/// for room.
pub fn drop_free() {
    let st_ = dev();
    let mut p = st_.pool.lock().expect("the pool");
    p.released += p.idle.values().map(|v| v.len() as u64).sum::<u64>();
    // Released after the pool's lock (`Pool::trim`).
    let idle = std::mem::take(&mut p.idle);
    p.held = 0;
    p.held_slabs = 0;
    drop(p);
    drop(idle);
}

/// Held by each test that leases from the pool, or counts its live leases: the budget tests count every live lease
/// in the process (the crate's other tests' too: `crate::blocks`).
#[cfg(test)]
pub(crate) fn big_leases() -> std::sync::MutexGuard<'static, ()> {
    static BIG: Mutex<()> = Mutex::new(());
    BIG.lock().unwrap_or_else(|p| p.into_inner())
}

#[cfg(test)]
mod tests {
    use rerail_blocks::relation::RelationW;
    use super::*;

    /// Whether the pool holds an idle buffer at `at`.
    fn idle_at(at: usize) -> bool {
        dev().pool.lock().unwrap().idle.values().flatten().any(|(_, b)| b.buffer.as_ref().is_some_and(|b| b.contents() as usize == at))
    }

    /// Held by each test that leases tens of MB at once, or trims the pool to a small budget (which would release the
    /// idle slabs a recycling test expects back).
    fn big_leases() -> std::sync::MutexGuard<'static, ()> {
        static BIG: Mutex<()> = Mutex::new(());
        BIG.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Decision 0487 steps 2 and 3: what the process's queue reaches is held by the submission's fence, with no caller
    /// registering it; a pooled lease dropped before that work completes is still its ledger's (not back in the pool,
    /// where the next lease's host writes would overtake the work) until the work completes. Back in the pool, it keeps
    /// its ledger, quiet (`Idle`), and the next lease of it holds it by that one. Idle, it is no live block's memory
    /// (`placed_at`: what a launch's capture names), and leased again it is.
    #[test]
    fn a_lease_the_queue_reaches_goes_back_after_its_work() {
        if layer().is_none() {
            return;
        }
        let _big = big_leases();
        // A small lease: a chunk of its region's block (decision 0749), whose ledger outlives it; its own goes with it.
        let p = lease(1 << 16).unwrap();
        let at = p.host() as usize;
        let q = Queue::new().unwrap();
        q.enqueue_fill_array(p.device_buffer(), &7u32, 0, Some(16));
        assert!(!rerail_blocks::ledger::of_address(at).expect("a lease is its ledger's").quiet(), "the fill holds the lease");
        let own = |at: usize| rerail_blocks::ledger::of_address(at).is_some_and(|l| l.base() == at);
        drop(p);
        assert!(own(at), "dropped under the work, it is held");
        let done = q.flush();
        done.await_().unwrap();
        assert!(!own(at), "back in its region once the work completed");
        // Unbound, a lease goes back at once.
        let p = lease(1 << 16).unwrap();
        let at = p.host() as usize;
        drop(p);
        assert!(!own(at));
        // A pool buffer's lease (decision 0745): back in the pool once its work completes, keeping its one ledger, which
        // the next lease of it holds it by. A CPU device's are the allocator's, never kept idle.
        if layer().is_some_and(|l| l.device.is_cpu()) {
            return;
        }
        let p = lease(SLAB_MIN).unwrap();
        let at = p.host() as usize;
        let q = Queue::new().unwrap();
        q.enqueue_fill_array(p.device_buffer(), &7u32, 0, Some(16));
        let ledger = rerail_blocks::ledger::of_address(at).expect("a lease is its ledger's");
        assert!(!ledger.quiet(), "the fill holds the lease");
        assert!(rerail_blocks::ledger::placed_at(at).is_some(), "a lease is placed");
        drop(p);
        assert!(!idle_at(at), "dropped under the work, it is held, not back in the pool");
        let done = q.flush();
        done.await_().unwrap();
        assert!(idle_at(at), "back in the pool once the work completed");
        let kept = rerail_blocks::ledger::of_address(at).expect("an idle buffer keeps its ledger");
        assert!(std::sync::Arc::ptr_eq(&kept, &ledger) && kept.quiet(), "its one ledger, quiet");
        assert!(rerail_blocks::ledger::placed_at(at).is_none(), "an idle buffer is no live block's memory");
        // Unbound, a lease goes back at once, held by the same ledger again.
        let p = lease(SLAB_MIN).unwrap();
        let at = p.host() as usize;
        assert!(rerail_blocks::ledger::of_address(at).is_some_and(|l| std::sync::Arc::ptr_eq(&l, &ledger)) || p.fresh(), "a lease of an idle buffer holds it by its ledger");
        assert!(rerail_blocks::ledger::placed_at(at).is_some(), "leased again, it is placed");
        drop(p);
        assert!(idle_at(at));
        assert!(rerail_blocks::ledger::placed_at(at).is_none(), "idle again, it is not");
    }

    /// A bounded lease past the Metal budget is taken, with a warning counted (decision 0728: the budget is a warning
    /// line, never a refusal): its message (`room_for`) says what holds the budget and the budget it would need. It
    /// fits within the budget again once the first is dropped.
    #[test]
    fn a_bounded_lease_past_the_metal_budget_is_taken_with_a_warning() {
        if layer().is_none() {
            return;
        }
        let _big = big_leases();
        let (live, _) = held_bytes();
        crate::budget::METAL_TEST.with(|m| m.set(live + (96 << 20)));
        let first = lease_within(64 << 20).expect("64 MB fits a budget of 96 MB more than is leased");
        let why = room_for(64 << 20, "a lease").expect_err("a second 64 MB passes the budget");
        assert!(why.starts_with("a lease of 64 MB past the Metal budget"), "{why}");
        assert!(why.contains("give it at least --metal-mb "), "the budget it needs: {why}");
        let passed = budget_passed().0;
        let past = lease_within(64 << 20).expect("a second 64 MB passes the budget, and is taken");
        assert!(budget_passed().0 > passed && budget_passed().1 >= 32 << 20, "the pass counted, by at least 32 MB: {:?}", budget_passed());
        drop(first);
        drop(past);
        assert!(room_for(64 << 20, "a lease").is_ok(), "room again once the first is dropped");
        crate::budget::METAL_TEST.with(|m| m.set(0));
    }

    /// The `--metal-mb` a pass of the budget names holds what is in use with the work past it, rounded up to 256 MB
    /// and past the budget set (the hub's `a_refusal_names_the_metal_budget_that_holds_it`, 2ffa3996f3).
    #[test]
    fn a_pass_names_the_metal_budget_that_holds_it() {
        crate::budget::METAL_TEST.with(|m| m.set(1 << 30));
        assert_eq!(metal_mb_holding((1 << 30) + (300 << 20)), 1536);
        assert_eq!(metal_mb_holding(10 << 20), 1280, "never below the budget set");
        crate::budget::METAL_TEST.with(|m| m.set(0));
    }

    /// Q203's admission: a reservation that fits is taken at once (no wait), its leases are drawn from it, and what they
    /// did not take goes back when it is dropped; a buffer of another ledger drawn from it is counted once. One past the
    /// whole budget is taken at once too, with a warning (decision 0728).
    #[test]
    fn an_admission_reserves_and_its_leases_draw_from_it() {
        if layer().is_none() {
            return;
        }
        let _big = big_leases();
        let (live, _) = held_bytes();
        let budget = live + (96 << 20);
        crate::budget::METAL_TEST.with(|m| m.set(budget));
        let passed = budget_passed().0;
        let t0 = std::time::Instant::now();
        drop(admit(budget + 1));
        assert!(t0.elapsed().as_secs_f64() < 1.0 && budget_passed().0 > passed, "past the whole budget: no wait, one warning");
        let room = admit(64 << 20);
        let mine = lease_within(32 << 20).expect("out of the reservation");
        assert!(draw_reserved(16 << 20), "a buffer of another ledger drawn from the reservation");
        assert_eq!(reserved(), 16 << 20, "the lease and the drawn part taken out of the reservation, counted once");
        assert!(!draw_reserved(32 << 20), "no more than is left");
        drop(room);
        assert_eq!(reserved(), 0, "what was not drawn goes back");
        drop(mine);
        crate::budget::METAL_TEST.with(|m| m.set(0));
    }

    /// A no-copy wrap of host memory is not the device's memory (decision 0435 R2): the budget's checks weigh the
    /// pool's leases and idle buffers and the ledger, so a lease that fitted before a large wrap fits after it, and the
    /// idle buffers the budget leaves room for stay.
    #[test]
    fn a_wrap_of_host_memory_leaves_the_metal_budget_unchanged() {
        // A device's own memory: a CPU device's leases are never idle (`lease`).
        let Some(s) = layer().filter(|l| !l.device.is_cpu()) else { return };
        let _big = big_leases();
        drop(lease(64 << 20).unwrap());
        let idle = || held_bytes().1;
        let idle_before = idle();
        assert!(idle_before >= 64 << 20, "the dropped 64 MB lease is idle");
        let (live, _) = held_bytes();
        // Room for the idle buffers and one 32 MB lease more, by the ledger.
        crate::budget::METAL_TEST.with(|m| m.set(other() + live + idle_before + (40 << 20)));
        let host = rerail_blocks::block::Block::anon(rerail_blocks::block::kind::FACTS, 512 << 20);
        host.try_alloc_chunk(256 << 20, 1 << 14).unwrap();
        let wrap = host.device_buffer(s.device).unwrap();
        assert!(wrap.length() >= 256 << 20, "a wrap of the host block's used extent");
        trim_idle();
        // This test's idle 64 MB stays: other tests lease and return small buffers from the same pool meanwhile, so
        // the pool's whole idle count is not this test's to compare.
        assert!(idle() >= 64 << 20, "the idle buffers keep their room: {} of {idle_before} bytes idle", idle());
        assert!(lease_within(32 << 20).is_ok(), "a lease that fitted still fits");
        crate::budget::METAL_TEST.with(|m| m.set(0));
        drop((wrap, host));
    }

    /// A CPU device's lease is the allocator's memory: given back to it when dropped, never held idle by the pool
    /// (2026-11-27: the pool's idle host leases were 1.4 GB of a run's 4.8 GB peak).
    #[test]
    fn a_cpu_devices_lease_is_not_kept_idle() {
        if !layer().is_some_and(|l| l.device.is_cpu()) {
            return;
        }
        let _big = big_leases();
        // 23 MiB: a class (24 MiB) no other test leases.
        let class = class(23 << 20);
        let idle_of_class = || dev().pool.lock().unwrap().idle.get(&class).map_or(0, Vec::len);
        let before = idle_of_class();
        drop(lease(23 << 20).unwrap());
        assert_eq!(idle_of_class(), before, "a CPU device's dropped lease is not idle in the pool");
    }

    #[test]
    fn leases_return_to_the_pool_by_size_class() {
        if layer().is_none() {
            return;
        }
        // A small lease may take a new region (decision 0749), a lease of its own the budget tests count.
        let _big = big_leases();
        // Other tests lease from the same pool at the same time, so only the sizes and the zeroing are this test's.
        let a = lease(20_000).unwrap();
        assert_eq!(a.length(), 32 << 10);
        // SAFETY: the lease is this test's, 32 KiB long.
        unsafe { std::ptr::write_bytes(a.host(), 7, 32 << 10) };
        drop(a);
        let b = lease_zeroed(30_000).unwrap();
        assert_eq!(b.length(), 32 << 10);
        // SAFETY: the lease is this test's, 32 KiB long.
        assert!(unsafe { std::slice::from_raw_parts(b.host(), 30_000) }.iter().all(|&x| x == 0));
        #[cfg(target_os = "macos")]
        assert!(pipeline::<String>("test no-op", || Err("not made".into())).is_err());
    }

    #[test]
    fn large_classes_are_quarter_steps() {
        assert_eq!(class(1 << 20), 1 << 20);
        assert_eq!(class((1 << 20) + 1), 5 << 18);
        assert_eq!(class(5 << 20), 5 << 20);
        assert_eq!(class((5 << 20) + 1), 6 << 20);
        assert_eq!(class(9 << 20), 10 << 20);
        assert_eq!(class(15 << 20), 16 << 20);
        for b in [3 << 20, 7 << 20, 33 << 20, 300 << 20] {
            let c = class(b);
            assert!(c >= b && c * 4 <= b * 5 + (4 << 20), "{b}: class {c} wastes at most a quarter");
            assert_eq!(c % SMALLEST, 0);
        }
    }

    /// A block in a slab: recycled with its device buffer, holding the last block's bytes, which no part made is
    /// zeroed of: a relation made there writes its every field, and reads fresh.
    #[test]
    fn a_block_in_a_slab_is_recycled_and_its_structures_read_fresh() {
        use rerail_blocks::block::kind;
        use rerail_blocks::relation::{self, RelW, Relation, Spec, View};
        // A device's own memory: a CPU device's slab is the allocator's, given back to it (`lease`).
        if !layer().is_some_and(|l| !l.device.is_cpu()) {
            return;
        }
        let _big = big_leases();
        set_slab_idle_limit(1 << 30);
        let spec = Spec { widths: vec![4, 4], sort: Some(0), indexes: vec![vec![1]], min_log: 10 };
        let lock = Mutex::new(());
        // 23 MiB: a class (24 MiB) no other test leases.
        let b = lease_block(kind::FACTS, 23 << 20).unwrap();
        let first = b.device_buffer(layer().unwrap().device).unwrap();
        let r = Relation::create(&b, &spec, None);
        RelW { block: &b, rel: r, lock: &lock }.extend(&(0..20_000).flat_map(|i| [i % 300, i % 7]).collect::<Vec<_>>());
        relation::freeze(&b, r, &spec, None);
        assert_eq!(View::full(r).live_len(), 2_100);
        drop(b);
        let b = lease_block(kind::FACTS, 23 << 20).unwrap();
        assert!(b.device_buffer(layer().unwrap().device).unwrap().whole().same(&first.whole()), "the slab came back, with its buffer");
        let r = Relation::create(&b, &spec, None);
        assert_eq!(r.rows.len(), 0);
        assert!(!r.is_frozen(), "a new relation in a recycled slab reads fresh");
        assert!(!b.try_alloc_fresh(1 << 20, 64).unwrap().1, "its memory is not fresh: a holder writes before it reads");
    }

    /// A lease handed to a command buffer goes back to the pool when it completes.
    #[test]
    #[cfg(target_os = "macos")]
    fn a_lease_after_a_command_returns_when_it_completes() {
        let Some(sh) = get() else { return };
        let _big = big_leases();
        set_slab_idle_limit(1 << 30);
        // 27 MiB: a class (28 MiB) no other test leases.
        let l = lease(27 << 20).unwrap();
        let mine = l.device_buffer().whole();
        let cmd = sh.queue.new_command_buffer();
        l.after(cmd);
        cmd.commit();
        cmd.wait_until_completed();
        let t = std::time::Instant::now();
        loop {
            let back = dev().pool.lock().unwrap().idle.get(&class(27 << 20)).is_some_and(|v| v.iter().any(|(_, b)| b.buffer.as_ref().is_some_and(|d| d.whole().same(&mine))));
            if back {
                break;
            }
            assert!(t.elapsed().as_secs() < 2, "the lease came back when its command buffer completed");
            std::thread::yield_now();
        }
    }

    /// A block that outgrows its slab moves into a larger one by one copy, and reads the same.
    #[test]
    fn a_block_grows_into_a_larger_slab() {
        use rerail_blocks::block::kind;
        use rerail_blocks::relation::{self, RelW, Relation, Spec, View};
        if layer().is_none() {
            return;
        }
        let _big = big_leases();
        let spec = Spec { widths: vec![4, 4], sort: Some(0), indexes: vec![vec![1]], min_log: 10 };
        let lock = Mutex::new(());
        let b = lease_block(kind::FACTS, 17 << 20).unwrap();
        let off = {
            let r = Relation::create(&b, &spec, None);
            RelW { block: &b, rel: r, lock: &lock }.extend(&(0..100_000).flat_map(|i| [i % 1000, i % 13]).collect::<Vec<_>>());
            b.offset_of(r)
        };
        let b = grow_block(b, 41 << 20).unwrap();
        assert!(b.reserved() >= 41 << 20);
        let r: &Relation = unsafe { &*b.ptr::<Relation>(off) };
        RelW { block: &b, rel: r, lock: &lock }.extend(&(0..1_000_000).flat_map(|i| [1000 + i % 500, i % 11]).collect::<Vec<_>>());
        relation::freeze(&b, r, &spec, None);
        // (i % 1000, i % 13) repeats every 13,000 rows; (1000 + i % 500, i % 11) every 5,500.
        assert_eq!(View::full(r).live_len(), 13_000 + 5_500);
    }

    /// A journal in a deferrable lease (decision 0295 §1): counted live until sealed, read in place once sealed,
    /// written back and frozen by the writer, and its file reused by the next lease of its class.
    #[cfg(any(unix, windows))]
    #[test]
    fn a_deferrable_journal_is_handed_off_and_its_file_reused() {
        use rerail_blocks::block::kind;
        use rerail_blocks::journal;
        if layer().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rerail-deferrable-pool-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // The user's alone, whatever the umask (a mapped file's folder: decision 0574).
        #[cfg(unix)]
        std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        let live = || dev().live.load(std::sync::atomic::Ordering::Relaxed);
        let before = live();
        let d = match lease_deferrable(kind::JOURNAL, 1 << 20, &dir.join("seg-1")) {
            Ok(d) => d,
            // Intel's OpenCL under WSL2 wraps anonymous memory and private file mappings, not a shared file mapping
            // (`CL_OUT_OF_HOST_MEMORY`): a limit of that device's, which no product path meets yet (the store's
            // segments are the host's alone, `lease_deferrable_host`; decision 0440 step E).
            Err(e) if rerail_device::device::backend() == "OpenCL" && e.ends_with("clCreateBuffer failed (-6)") => {
                eprintln!("this OpenCL device does not wrap a shared file mapping ({e}): skipped");
                return;
            }
            Err(e) => panic!("{e}"),
        };
        assert_eq!(live(), before + class(SLAB_MIN), "a deferrable lease counts in the budget while open");
        journal::init(d.block(), 8);
        // An entry written where it is kept, by its maker.
        let at = journal::place(d.block(), 4096, 64, 7, 0xfeed).expect("room for the entry");
        unsafe { std::ptr::write_bytes(d.block().ptr::<u8>(at), 0x5a, 4096) };
        let slab_len = d.slab_len();
        let sealed = d.seal();
        assert_eq!(live(), before, "the seal takes it out of the budget");
        assert_eq!(journal::entries(&sealed.reader())[0].digest, 0xfeed, "read in place once sealed");
        let back = sealed.write_back(rerail_blocks::block::Flush::None).unwrap();
        let e = &journal::entries(&back)[0];
        assert_eq!((e.key, e.digest), (7, 0xfeed));
        assert_eq!(back.bytes(e.start as usize, e.end as usize), &[0x5a; 4096][..]);
        drop(back);
        assert!(journal::open(&dir.join("seg-1")).is_ok(), "frozen on disk");

        let (_, reused) = file_counts();
        return_deferrable(dir.join("seg-1"), slab_len);
        let again = lease_deferrable(kind::JOURNAL, 1 << 20, &dir.join("seg-2")).unwrap();
        assert_eq!(file_counts().1, reused + 1, "the archived file is reused");
        assert!(!dir.join("seg-1").exists() && dir.join("seg-2").exists(), "renamed to the new segment");
        let (_, fresh) = again.block().try_alloc_fresh(4096, 64).unwrap();
        assert!(!fresh, "a reused file's allocation is not fresh (its holder writes before it reads)");
        drop(again);
        assert_eq!(live(), before, "dropped unsealed, it leaves the budget too");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
