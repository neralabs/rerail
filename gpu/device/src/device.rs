//! The forest's device (Rerail, decision 0440): the target's GPU (Metal on macOS, compute_kernel_metal.rs; CUDA on
//! Linux and Windows, or HIP on AMD's GPUs, compute_kernel_cuda.rs), an OpenCL GPU (compute_kernel_opencl.rs: integrated GPUs with no other way in) or
//! the CPU (compute_kernel_cpu.rs: every threadgroup's threads coroutines, for debugging kernels), chosen once a
//! process: `RERAIL_GPU=cpu` or `=opencl`, else the target's GPU (`=hip`: HIP's where there is CUDA's too). Each type below is one of them, and gives the grid
//! runtime and the trainer one interface (MLDB's `ComputeRuntime`):
//!
//! - `Device`, `DeviceRef`: the device (`gpu::shared`'s); `QueueRoot`: what a `ComputeQueue` is made from;
//! - `Buffer`, `BufferRef`: memory the host reads and writes in place (`contents`) and kernels read;
//! - `ComputeQueue`, `ComputeEvent`: launches, copies and fills in order, and the event a flush gives;
//! - `ComputeFunctionLibrary`, `ComputeFunction`: compiled kernels, with their arguments;
//! - `SharedEvent`: a value the host signals and a queue waits for;
//! - the array helpers, `gpu_seconds_awaited` and `backend()`.
//!
//! A value of one backend given to the other's is a bug, and panics.

pub use crate::compute_kernel::*;
use crate::compute_kernel_cpu as cpu;
use crate::compute_kernel_opencl as cl;

#[cfg(target_os = "macos")]
mod native {
    pub use crate::compute_kernel_metal::{
        alloc_private, alloc_uninitialized_array_sync, copy_to_host_sync, gpu_seconds_awaited, transfer_to_device_immutable, transfer_to_host_sync, wrap_host_memory, MetalComputeEvent as Event,
        MetalComputeFunction as Function, MetalComputeFunctionLibrary as Library, MetalComputeQueue as Queue,
    };
    /// Whether two Metal buffers are one: the same object, not two wraps of the same pages.
    pub fn same(a: &Buffer, b: &Buffer) -> bool {
        std::ptr::eq::<metal::BufferRef>(&**a, &**b)
    }
    pub type Device = metal::Device;
    pub type Buffer = metal::Buffer;
    pub type QueueRoot = metal::CommandQueue;
    pub type SharedEvent = metal::SharedEvent;
    pub fn name() -> &'static str {
        "Metal"
    }
    /// The device's own name (the GPU's model).
    pub fn device_name(d: &Device) -> String {
        d.name().to_owned()
    }
}

#[cfg(not(target_os = "macos"))]
mod native {
    pub use crate::compute_kernel_cuda::{
        alloc_private, alloc_uninitialized_array_sync, copy_to_host_sync, gpu_seconds_awaited, transfer_to_device_immutable, transfer_to_host_sync, wrap_host_memory, CudaBuffer as Buffer,
        CudaComputeEvent as Event, CudaComputeFunction as Function, CudaComputeFunctionLibrary as Library, CudaComputeQueue as Queue, CudaDevice as Device,
        CudaQueueRoot as QueueRoot, CudaSharedEvent as SharedEvent,
    };
    /// Whether two buffers are one: the same allocation, not two over the same memory.
    pub fn same(a: &Buffer, b: &Buffer) -> bool {
        a.same(b)
    }
    /// CUDA, or HIP where the process opened AMD's driver (`compute_kernel_cuda::Vendor`).
    pub fn name() -> &'static str {
        crate::compute_kernel_cuda::opened_vendor().map_or("CUDA", |v| v.name())
    }
    /// The device's own name: the backend's (and HIP's architecture) until the driver's is read (step E).
    pub fn device_name(d: &Device) -> String {
        if d.arch.is_empty() {
            d.vendor.name().to_owned()
        } else {
            format!("{} {}", d.vendor.name(), d.arch)
        }
    }
}

/// The backend `RERAIL_GPU` chooses, lower case: "cpu", "opencl", "none" (no device), or "" for the target's GPU.
pub(crate) fn chosen() -> &'static str {
    static CHOSEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CHOSEN.get_or_init(|| std::env::var("RERAIL_GPU").map(|v| v.to_ascii_lowercase()).unwrap_or_default())
}

/// Whether this process runs its kernels on the CPU (`RERAIL_GPU=cpu`).
pub fn cpu_chosen() -> bool {
    chosen() == "cpu"
}

/// Whether this process opens no device at all (`RERAIL_GPU=none`): no kernel runs, on a GPU or on the CPU's backend
/// (UKL's), and every caller takes its path for a machine without one.
pub fn none_chosen() -> bool {
    chosen() == "none"
}

/// Whether this process runs its kernels on an OpenCL GPU (`RERAIL_GPU=opencl`).
pub fn opencl_chosen() -> bool {
    chosen() == "opencl"
}

/// The lanes of the process's device's SIMD groups (`UKL_SIMD_WIDTH`).
pub fn simd_width() -> u32 {
    crate::shared::get().map_or(32, |s| s.device.simd_width())
}

/// The most threads one threadgroup barrier spans in the process's device's kernels shaped by it
/// (`UKL_MAX_BARRIER_WIDTH`): the join kernels' threadgroup, a scan's and a radix tile's threads.
pub fn max_barrier_width() -> u32 {
    crate::shared::get().map_or(256, |s| s.device.max_barrier_width())
}

/// Whether the process's device shares plain data between groups within a dispatch (`<ukl/msg.h>`'s `UKL_SHARE`):
/// where it has a fence of device scope. Metal, CUDA, the CPU and OpenCL C 3.0's devices do; WebGPU and OpenCL C
/// 1.2's devices (`ClDevice::fences_device`) do not, and there the system runs the protocols' steps between
/// dispatches (a work queue's launches again, `Launch::queue`; the rolling caches' turns). `RERAIL_UKL_SHARE=0`, a
/// test's, runs those on a device that shares: every program compiled with `UKL_SHARE_OFF` (`rerail_gpu::kernels`),
/// on OpenCL or CUDA, whose kernels have their invocation (`ukl_invocation`).
pub fn shares_within_dispatch() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !*OFF.get_or_init(|| {
        if let Some(Device::OpenCl(d)) = crate::shared::get().map(|s| &s.device)
            && !d.fences_device()
        {
            return true;
        }
        let off = std::env::var("RERAIL_UKL_SHARE").is_ok_and(|v| v == "0");
        assert!(!off || matches!(backend(), "OpenCL" | "CUDA"), "RERAIL_UKL_SHARE=0 on {}: it runs on OpenCL or CUDA", backend());
        off
    })
}

/// The words of `n` values of messages (`<ukl/msg.h>`'s `UKL_MSG_WORDS`) on the process's device: a word a value where
/// it has a fence of device scope, two (each a half under its tag) on OpenCL C 1.2's devices, which have none
/// (`ClDevice::fences_device`), as on WebGPU.
pub fn msg_words(n: usize) -> usize {
    match crate::shared::get().map(|s| &s.device) {
        Some(Device::OpenCl(d)) if !d.fences_device() => 2 * n,
        _ => n,
    }
}

/// The most threads a threadgroup of the process's device can have.
pub fn max_threadgroup() -> u32 {
    crate::shared::get().map_or(1024, |s| s.device.max_threadgroup())
}

/// The backend's name, for messages: the process's device's.
pub fn backend() -> &'static str {
    match crate::shared::get().map(|s| &s.device) {
        Some(Device::Cpu(_)) => "CPU",
        Some(Device::OpenCl(_)) => "OpenCL",
        Some(Device::Native(_)) => native::name(),
        None if cpu_chosen() => "CPU",
        None if opencl_chosen() => "OpenCL",
        None => native::name(),
    }
}

/// A buffer as the CPU's: its own, or another backend's host memory by its address (a pooled lease, a block's
/// slab), which the host device's work reads in place (decision 0353: no copy).
fn on_cpu(b: &Buffer) -> cpu::CpuBuffer {
    match &b.whole {
        Whole::Cpu(c) if b.at == 0 && b.len == c.length() => c.clone(),
        _ => {
            let at = b.contents().cast::<u8>();
            assert!(!at.is_null(), "a buffer the host cannot address bound to the CPU's work");
            // SAFETY: the buffer outlives the work, as its own would (the caller's binds hold it).
            unsafe { cpu::wrap_host_memory(&cpu::CpuDevice::host(), at, b.length() as usize) }.expect("a CPU wrap")
        }
    }
}

/// `b` as `device` binds it: on a CPU device, another backend's host memory by its address (`on_cpu`), its block's
/// whole buffer wrapped and `b` the same range of it (decision 0749: a lease is a range of its region's buffer, never
/// a buffer of its own, so a launch binds the region once and reaches every lease in it); else `b` itself.
pub fn on_device(device: &Device, b: &Buffer) -> Buffer {
    match (device, &b.whole) {
        (Device::Cpu(_), Whole::Cpu(_)) | (Device::Native(_), _) | (Device::OpenCl(_), _) => b.clone(),
        (Device::Cpu(_), _) => Buffer::from(Whole::Cpu(on_cpu(&b.whole()))).range(b.at, b.len),
    }
}

/// How a backend without an indirect launch (CUDA, HIP, OpenCL) runs one (decision 0731): a device-side enqueue
/// where the device and the kernel have one, else the re-dispatcher (decision 0674). Metal's indirect dispatch and
/// the CPU's read of the counts as the launch runs are exact already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indirect {
    Enqueue,
    Redispatch,
}

static INDIRECT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(u8::MAX);

/// The way indirect launches run (`Indirect`): `Enqueue` unless `RERAIL_INDIRECT=redispatch` or `set_indirect` says
/// otherwise.
pub fn indirect() -> Indirect {
    use std::sync::atomic::Ordering::Relaxed;
    match INDIRECT.load(Relaxed) {
        0 => Indirect::Enqueue,
        1 => Indirect::Redispatch,
        _ => {
            let way = if std::env::var("RERAIL_INDIRECT").is_ok_and(|v| v == "redispatch") { Indirect::Redispatch } else { Indirect::Enqueue };
            INDIRECT.store(way as u8, Relaxed);
            way
        }
    }
}

/// The way the process's indirect launches run from now on (a test's, a measurement's).
pub fn set_indirect(way: Indirect) {
    INDIRECT.store(way as u8, std::sync::atomic::Ordering::Relaxed);
}

fn other() -> ! {
    panic!("a value of one backend given to another's (the GPU's, OpenCL's and the CPU's)")
}

/// The device.
#[derive(Clone)]
pub enum Device {
    Native(native::Device),
    Cpu(cpu::CpuDevice),
    OpenCl(cl::ClDevice),
}

pub type DeviceRef = Device;

impl Device {
    /// The device's name, as a machine's samples are keyed: the GPU's model on the target's GPU, its backend and
    /// its own name on OpenCL, "CPU" on the CPU's.
    pub fn name(&self) -> String {
        match self {
            Device::Native(d) => native::device_name(d),
            Device::Cpu(_) => "CPU".to_owned(),
            Device::OpenCl(d) => format!("OpenCL {}", d.name()),
        }
    }

    /// The Metal device, when the process's is Metal (the engine's own Metal kernels need it).
    #[cfg(target_os = "macos")]
    pub fn metal(&self) -> Option<&metal::Device> {
        match self {
            Device::Native(d) => Some(d),
            _ => None,
        }
    }

    /// The CUDA device, when the process's is CUDA (or HIP: `CudaDevice::vendor`).
    #[cfg(not(target_os = "macos"))]
    pub fn cuda(&self) -> Option<&crate::compute_kernel_cuda::CudaDevice> {
        match self {
            Device::Native(d) => Some(d),
            _ => None,
        }
    }

    /// The most threads one threadgroup barrier spans in its kernels shaped by it (`UKL_MAX_BARRIER_WIDTH`, ukl/backend.h):
    /// OpenCL's as its SIMD groups need (`ClDevice::max_barrier_width`); 256 on every other backend, whose kernels are
    /// built ahead for their target (CUDA's, Metal's) or are the CPU's.
    pub fn max_barrier_width(&self) -> u32 {
        match self {
            Device::OpenCl(d) => d.max_barrier_width(),
            _ => 256,
        }
    }

    /// The lanes of the device's SIMD groups, as its kernels are compiled (`UKL_SIMD_WIDTH`).
    pub fn simd_width(&self) -> u32 {
        match self {
            #[cfg(not(target_os = "macos"))]
            Device::Native(d) => d.simd_width,
            #[cfg(target_os = "macos")]
            Device::Native(_) => 32,
            Device::Cpu(_) => cpu::simd_width(),
            Device::OpenCl(d) => d.simd_width(),
        }
    }

    /// The memory domain its kernels read (decisions 0440 §7.2, 0491 step 4): 0 for the host's memory, read in place
    /// (Apple's unified memory, the CPU, an OpenCL device sharing the host's memory, a CUDA device reading the host's
    /// pages, as a GB10 does); 1 for a discrete card's own memory, whose copy of a region a mirror holds
    /// (`rerail_blocks::region::Region::mirror_in`).
    pub fn domain(&self) -> u32 {
        u32::from(self.memory().has_own_domain())
    }

    /// The bytes its own memory can hold for a domain's copies (0440 §7.3): CUDA's and HIP's free memory, Metal's
    /// recommended working set. `None` for a device in the host's memory, which bounds none.
    pub fn memory_budget(&self) -> Option<u64> {
        match self {
            #[cfg(not(target_os = "macos"))]
            Device::Native(d) => d.free_memory(),
            #[cfg(target_os = "macos")]
            Device::Native(d) => Some(d.recommended_max_working_set_size()),
            Device::Cpu(_) | Device::OpenCl(_) => None,
        }
    }

    /// What its memory is to the host (`MemoryKind`), from the device's own attributes, never its name (0440 §7.1).
    pub fn memory(&self) -> MemoryKind {
        match self {
            #[cfg(not(target_os = "macos"))]
            Device::Native(d) => d.memory(),
            #[cfg(target_os = "macos")]
            Device::Native(d) => {
                if d.has_unified_memory() {
                    MemoryKind::Unified
                } else {
                    MemoryKind::Mapped
                }
            }
            Device::Cpu(_) => MemoryKind::Unified,
            Device::OpenCl(d) => d.memory(),
        }
    }

    /// The most threads a threadgroup can have: 1,024 on Metal, CUDA and the CPU; an OpenCL device's own (256 on
    /// Apple's).
    pub fn max_threadgroup(&self) -> u32 {
        match self {
            Device::OpenCl(d) => d.max_group() as u32,
            _ => 1024,
        }
    }

    /// The largest buffer the device makes: Metal's own; OpenCL's largest allocation; on CUDA and the CPU, the
    /// host's memory bounds it, not the device.
    pub fn max_buffer_length(&self) -> u64 {
        match self {
            #[cfg(target_os = "macos")]
            Device::Native(d) => d.max_buffer_length(),
            Device::OpenCl(d) => d.max_alloc(),
            _ => 1 << 40,
        }
    }

    pub fn is_cpu(&self) -> bool {
        matches!(self, Device::Cpu(_))
    }

    /// The most threadgroup memory a group may have: Metal's `maxThreadgroupMemoryLength`; 32 KB elsewhere.
    pub fn max_threadgroup_memory(&self) -> u64 {
        match self {
            #[cfg(target_os = "macos")]
            Device::Native(d) => d.max_threadgroup_memory_length(),
            _ => 32 << 10,
        }
    }

    /// The name of the target a kernel's text is prepared for on this device (decision 0645, `rerail_ukl::Target`,
    /// which `rerail_gpu::Preprocessing` makes of it): Metal's tier, CUDA's `sm_<N>`, HIP's `gfx` target. None on
    /// OpenCL and the CPU, whose text is prepared from what the device reports (`local_defines`).
    pub fn target_name(&self) -> Option<String> {
        match self {
            Device::Cpu(_) | Device::OpenCl(_) => None,
            #[cfg(not(target_os = "macos"))]
            Device::Native(d) => Some(d.target_name()),
            #[cfg(target_os = "macos")]
            Device::Native(d) => Some(crate::compute_kernel_metal::target_name(d).to_string()),
        }
    }

    /// The defines of a device without a target's name (`target_name`): the CPU's knobs
    /// (`compute_kernel_cpu::defines`), OpenCL's width and largest threadgroup and its units.
    pub fn local_defines(&self) -> Vec<(&'static str, String)> {
        match self {
            Device::Cpu(_) => cpu::defines(),
            Device::OpenCl(d) => d.defines(),
            Device::Native(_) => Vec::new(),
        }
    }

    pub fn new_shared_event(&self) -> SharedEvent {
        match self {
            Device::Native(d) => SharedEvent::Native(d.new_shared_event()),
            Device::Cpu(d) => SharedEvent::Cpu(d.new_shared_event()),
            Device::OpenCl(d) => SharedEvent::OpenCl(d.new_shared_event()),
        }
    }
}

/// A block's memory as a backend holds it: one buffer, the only one the kernels ever bind for that memory (decision
/// 0749: a kernel is passed whole blocks, each one buffer, and reaches inside them by offsets).
#[derive(Clone)]
pub enum Whole {
    Native(native::Buffer),
    Cpu(cpu::CpuBuffer),
    OpenCl(cl::ClBuffer),
}

impl Whole {
    fn contents(&self) -> *mut std::ffi::c_void {
        match self {
            Whole::Native(b) => b.contents(),
            Whole::Cpu(b) => b.contents(),
            Whole::OpenCl(b) => b.contents(),
        }
    }

    fn length(&self) -> u64 {
        match self {
            Whole::Native(b) => b.length(),
            Whole::Cpu(b) => b.length(),
            Whole::OpenCl(b) => b.length(),
        }
    }
}

/// Memory the host and the kernels read in place: bytes `at..at + len` of a block's one buffer (`Whole`). A kernel
/// binds the block's buffer at `at`, never a buffer of its own over these bytes, so no memory is ever reached by two
/// buffers (decision 0749: on Metal two wraps of the same pages are two resources, which no hazard orders): a pooled
/// lease is a range of its region's block (`rerail_accel::gpu::shared`), and a buffer made whole is the range of all
/// of it.
#[derive(Clone)]
pub struct Buffer {
    whole: Whole,
    at: u64,
    len: u64,
}

pub type BufferRef = Buffer;

impl From<Whole> for Buffer {
    fn from(whole: Whole) -> Buffer {
        let len = whole.length();
        Buffer { whole, at: 0, len }
    }
}

impl std::fmt::Debug for Buffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.whole {
            Whole::Native(_) => write!(f, "Buffer({} bytes at {})", self.len, self.at),
            Whole::Cpu(b) => write!(f, "{b:?} at {}, {} bytes", self.at, self.len),
            Whole::OpenCl(b) => write!(f, "{b:?} at {}, {} bytes", self.at, self.len),
        }
    }
}

impl Buffer {
    /// Bytes `at..at + len` of this buffer, as a buffer: the same block's buffer, bound at their offset.
    pub fn range(&self, at: u64, len: u64) -> Buffer {
        assert!(at + len <= self.len, "a range at {at}, {len} bytes, of a {}-byte buffer", self.len);
        Buffer { whole: self.whole.clone(), at: self.at + at, len }
    }

    /// The block's buffer this is a range of, all of it.
    pub fn whole(&self) -> Buffer {
        Buffer::from(self.whole.clone())
    }

    /// Its offset in its block's buffer (`whole`).
    pub fn offset(&self) -> u64 {
        self.at
    }

    /// Whether it is the CPU device's own memory.
    pub fn is_cpu(&self) -> bool {
        matches!(self.whole, Whole::Cpu(_))
    }

    pub fn contents(&self) -> *mut std::ffi::c_void {
        let p = self.whole.contents();
        if p.is_null() {
            return p;
        }
        // SAFETY: within the whole buffer's host mapping (`range` checks the bounds).
        unsafe { p.cast::<u8>().add(self.at as usize).cast() }
    }

    pub fn length(&self) -> u64 {
        self.len
    }

    /// Whether `other` is this buffer: a range of the same block's buffer (the same object, not another over the
    /// same memory) at the same offset and length. A buffer has no address the engine reads (decision 0749): identity
    /// is this, a place is a reference (`rerail_blocks::descriptor`).
    pub fn same(&self, other: &Buffer) -> bool {
        let whole = match (&self.whole, &other.whole) {
            (Whole::Native(a), Whole::Native(b)) => native::same(a, b),
            (Whole::Cpu(a), Whole::Cpu(b)) => a.same(b),
            (Whole::OpenCl(a), Whole::OpenCl(b)) => a.same(b),
            _ => false,
        };
        whole && self.at == other.at && self.len == other.len
    }

    /// Whether a kernel reaches the blocks' buffers of `self` and `other` (`whole`) through one mapping of their
    /// memory, so that a write through one is seen through the other within a launch. Yes for the same buffer, and
    /// for two buffers over the same memory where the device follows the host's (or its own) one address for it: the
    /// CPU's, CUDA's. Two Metal buffers over the same pages are two resources, which no hazard orders, and an OpenCL
    /// device may keep an image of each buffer: not one mapping. The address is the device layer's own, never given
    /// out (decision 0749).
    pub fn one_mapping(&self, other: &Buffer) -> bool {
        match (&self.whole, &other.whole) {
            (Whole::Cpu(a), Whole::Cpu(b)) => a.contents() == b.contents(),
            #[cfg(not(target_os = "macos"))]
            (Whole::Native(a), Whole::Native(b)) => a.device_address() == b.device_address(),
            #[cfg(target_os = "macos")]
            (Whole::Native(a), Whole::Native(b)) => native::same(a, b),
            (Whole::OpenCl(a), Whole::OpenCl(b)) => a.same(b) || (a.bound_in_place() && b.bound_in_place() && a.contents() == b.contents()),
            _ => false,
        }
    }

    /// The Metal buffer, when the process's device is Metal and this is all of it (a range is bound at its offset,
    /// through the device layer alone).
    #[cfg(target_os = "macos")]
    pub fn metal(&self) -> Option<&metal::Buffer> {
        match &self.whole {
            Whole::Native(b) => {
                assert!(self.at == 0 && self.len == b.length(), "a range of a block's buffer used as a Metal buffer of its own (decision 0749)");
                Some(b)
            }
            _ => None,
        }
    }

    /// The CUDA device address of this buffer range, kept internal to the device crate (decision 0749).
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn cuda_device_address(&self) -> Option<u64> {
        match &self.whole {
            Whole::Native(b) => Some(b.device_address() + self.at),
            _ => None,
        }
    }
}

/// A value the host signals and a queue waits for.
#[derive(Clone)]
pub enum SharedEvent {
    Native(native::SharedEvent),
    Cpu(cpu::CpuSharedEvent),
    OpenCl(cl::ClSharedEvent),
}

impl SharedEvent {
    pub fn set_signaled_value(&self, v: u64) {
        match self {
            SharedEvent::Native(e) => e.set_signaled_value(v),
            SharedEvent::Cpu(e) => e.set_signaled_value(v),
            SharedEvent::OpenCl(e) => e.set_signaled_value(v),
        }
    }

    pub fn signaled_value(&self) -> u64 {
        match self {
            SharedEvent::Native(e) => e.signaled_value(),
            SharedEvent::Cpu(e) => e.signaled_value(),
            SharedEvent::OpenCl(e) => e.signaled_value(),
        }
    }
}

/// What a `ComputeQueue` is made from.
pub enum QueueRoot {
    Native(native::QueueRoot),
    Cpu(cpu::CpuQueueRoot),
    OpenCl(cl::ClQueueRoot),
}

impl QueueRoot {
    /// The Metal command queue, when the process's device is Metal.
    #[cfg(target_os = "macos")]
    pub fn metal(&self) -> Option<&metal::CommandQueue> {
        match self {
            QueueRoot::Native(q) => Some(q),
            _ => None,
        }
    }
}

/// What sees every buffer a queue's work reaches, as the work is enqueued, before it can run (decision 0487 step 2):
/// a kernel's bound and resident buffers, a copy's source and destination, a fill's. The device layer knows nothing
/// of what memory is; the engine's watch (`rerail_accel::gpu::shared::Queue`) holds the block or pooled lease each
/// lies in until the work completes.
pub trait Watch: Send + Sync {
    /// Work enqueued now reads (`write` false) or writes `buffer`'s memory, `what` the kernel or operation.
    fn reaches(&self, buffer: &Buffer, write: bool, what: &'static str);
    /// What the work writes of the memory `[lo, hi)` (host addresses), each range as (address, length): what a device
    /// keeping its own copy of a buffer writes back at the work's end (decision 0751). None: all of it.
    fn written(&self, lo: usize, hi: usize) -> Option<Vec<(usize, usize)>> {
        let _ = (lo, hi);
        None
    }
    /// What memory holds the address `addr`: a report's words (`RERAIL_OPENCL_CHECK_WRITES`).
    fn describe(&self, addr: usize) -> String {
        format!("{addr:#x}")
    }
}

/// Launches, copies and fills, in order, each buffer they reach seen by the queue's watch (`ComputeQueue::watched`).
pub struct ComputeQueue {
    kind: QueueKind,
    watch: Option<std::sync::Arc<dyn Watch>>,
    /// Its launches so far (`new_bind_context`): each one's span of residency where a buffer made resident is kept
    /// by the launch alone (`residency_span`).
    launches: std::cell::Cell<u64>,
}

enum QueueKind {
    Native(native::Queue),
    Cpu(cpu::CpuComputeQueue),
    OpenCl(cl::ClComputeQueue),
}

impl ComputeQueue {
    /// A queue no watch sees: a test's or a tool's, over its own device and buffers. The engine's work on the
    /// process's device goes through its watched queue (`rerail_accel::gpu::shared::Queue`).
    pub fn new(root: &QueueRoot) -> Self {
        let kind = match root {
            QueueRoot::Native(r) => QueueKind::Native(native::Queue::new(r)),
            QueueRoot::Cpu(r) => QueueKind::Cpu(cpu::CpuComputeQueue::new(r)),
            QueueRoot::OpenCl(r) => QueueKind::OpenCl(cl::ClComputeQueue::new(r)),
        };
        ComputeQueue { kind, watch: None, launches: std::cell::Cell::new(0) }
    }

    /// A queue whose every reach of a buffer `watch` sees first.
    pub fn watched(root: &QueueRoot, watch: std::sync::Arc<dyn Watch>) -> Self {
        let q = ComputeQueue::new(root);
        if let QueueKind::OpenCl(c) = &q.kind {
            c.set_watch(watch.clone());
        }
        ComputeQueue { watch: Some(watch), ..q }
    }

    fn sees(&self, buffer: &Buffer, write: bool, what: &'static str) {
        if let Some(w) = &self.watch {
            w.reaches(buffer, write, what);
        }
    }

    pub fn new_bind_context<'a>(&'a self, function: &'a ComputeFunction) -> BindContext<'a> {
        self.launches.set(self.launches.get() + 1);
        let kind = match (&self.kind, function) {
            (QueueKind::Native(q), ComputeFunction::Native(f)) => BindKind::Native(q.new_bind_context(f)),
            (QueueKind::Cpu(q), ComputeFunction::Cpu(f)) => BindKind::Cpu(q.new_bind_context(f)),
            (QueueKind::OpenCl(q), ComputeFunction::OpenCl(f)) => BindKind::OpenCl(q.new_bind_context(f)),
            _ => other(),
        };
        BindContext { kind, watch: self.watch.as_deref(), args: function.get_argument_info() }
    }

    pub fn enqueue_copy_from_host(&self, dst: &Buffer, dst_offset: u64, bytes: &[u8]) {
        self.sees(dst, true, "a copy from the host");
        let at = dst.at + dst_offset;
        match (&self.kind, &dst.whole) {
            (QueueKind::Native(q), Whole::Native(d)) => q.enqueue_copy_from_host(d, at, bytes),
            (QueueKind::Cpu(q), _) => q.enqueue_copy_from_host(&on_cpu(dst), dst_offset, bytes),
            (QueueKind::OpenCl(q), Whole::OpenCl(d)) => q.enqueue_copy_from_host(d, at, bytes),
            _ => other(),
        }
    }

    pub fn enqueue_fill_array<T: crate::Pod>(&self, dst: &Buffer, value: &T, offset: usize, count: Option<usize>) {
        self.sees(dst, true, "a fill");
        // In the block's buffer: past the range's offset, to its end at most.
        let size = std::mem::size_of::<T>();
        assert!((dst.at as usize).is_multiple_of(size), "a fill of a range not at a multiple of its value's size");
        let (from, n) = (dst.at as usize / size + offset, Some(count.unwrap_or(dst.len as usize / size - offset)));
        match (&self.kind, &dst.whole) {
            (QueueKind::Native(q), Whole::Native(d)) => q.enqueue_fill_array(d, value, from, n),
            (QueueKind::Cpu(q), _) => q.enqueue_fill_array(&on_cpu(dst), value, offset, count),
            (QueueKind::OpenCl(q), Whole::OpenCl(d)) => q.enqueue_fill_array(d, value, from, n),
            _ => other(),
        }
    }

    pub fn enqueue_copy_between_device_regions(&self, src: &Buffer, dst: &Buffer, src_offset: u64, dst_offset: u64, length: u64) {
        self.sees(src, false, "a copy's source");
        self.sees(dst, true, "a copy's destination");
        let (so, dof) = (src.at + src_offset, dst.at + dst_offset);
        match (&self.kind, &src.whole, &dst.whole) {
            (QueueKind::Native(q), Whole::Native(s), Whole::Native(d)) => q.enqueue_copy_between_device_regions(s, d, so, dof, length),
            (QueueKind::Cpu(q), _, _) => q.enqueue_copy_between_device_regions(&on_cpu(src), &on_cpu(dst), src_offset, dst_offset, length),
            (QueueKind::OpenCl(q), Whole::OpenCl(s), Whole::OpenCl(d)) => q.enqueue_copy_between_device_regions(s, d, so, dof, length),
            _ => other(),
        }
    }

    pub fn wait_for_event(&self, event: &SharedEvent, value: u64) {
        match (&self.kind, event) {
            (QueueKind::Native(q), SharedEvent::Native(e)) => q.wait_for_event(e, value),
            (QueueKind::Cpu(q), SharedEvent::Cpu(e)) => q.wait_for_event(e, value),
            (QueueKind::OpenCl(q), SharedEvent::OpenCl(e)) => q.wait_for_event(e, value),
            _ => other(),
        }
    }

    /// Which span of its launches a buffer made resident (`GridBindContext::use_buffer`) stays resident over: while
    /// this is the same, a launch after it needs it made resident no more (decision 0641). Metal's is its open
    /// compute encoder (`useResource` holds for the encoder's life). The CPU's is its submission: its queue keeps a
    /// resident buffer until the work flushed with it has run. The other backends keep what a launch uses with that
    /// launch alone (OpenCL's indirect-access list, CUDA's buffers kept), so each launch is a span.
    pub fn residency_span(&self) -> u64 {
        match &self.kind {
            #[cfg(target_os = "macos")]
            QueueKind::Native(q) => q.encoders(),
            QueueKind::Cpu(q) => q.flushes(),
            _ => self.launches.get(),
        }
    }

    /// Launches from now on unordered between `memory_barrier`s (`true`), so independent launches fill the device together,
    /// or each after the last (`false`, the default). Metal's concurrent compute encoders, CUDA's and HIP's two streams
    /// a queue; the CPU and OpenCL run their launches in order either way.
    pub fn set_concurrent(&self, on: bool) {
        if let QueueKind::Native(q) = &self.kind {
            q.set_concurrent(on);
        }
    }

    /// A barrier between the launches before and after it (decision 0674's chain): their writes, buffers reached by
    /// address too, seen by those after. In-order queues need none.
    pub fn memory_barrier(&self) {
        match &self.kind {
            QueueKind::Native(q) => q.memory_barrier(),
            QueueKind::Cpu(q) => q.memory_barrier(),
            QueueKind::OpenCl(q) => q.memory_barrier(),
        }
    }

    pub fn flush(&mut self) -> ComputeEvent {
        match &mut self.kind {
            QueueKind::Native(q) => ComputeEvent::Native(q.flush()),
            QueueKind::Cpu(q) => ComputeEvent::Cpu(q.flush()),
            QueueKind::OpenCl(q) => ComputeEvent::OpenCl(q.flush()),
        }
    }

    pub fn finish(self) -> Result<(), String> {
        match self.kind {
            QueueKind::Native(q) => q.finish(),
            QueueKind::Cpu(q) => q.finish(),
            QueueKind::OpenCl(q) => q.finish(),
        }
    }
}

/// The work a queue flushed.
pub enum ComputeEvent {
    Native(native::Event),
    Cpu(cpu::CpuComputeEvent),
    OpenCl(cl::ClComputeEvent),
}

impl ComputeEvent {
    pub fn await_(&self) -> Result<(), String> {
        match self {
            ComputeEvent::Native(e) => e.await_(),
            ComputeEvent::Cpu(e) => e.await_(),
            ComputeEvent::OpenCl(e) => e.await_(),
        }
    }

    pub fn is_complete(&self) -> bool {
        match self {
            ComputeEvent::Native(e) => e.is_complete(),
            ComputeEvent::Cpu(e) => e.is_complete(),
            ComputeEvent::OpenCl(e) => e.is_complete(),
        }
    }

    /// The Metal command buffer, when the process's device is Metal (its host-clock times, its label).
    #[cfg(target_os = "macos")]
    pub fn metal(&self) -> Option<&metal::CommandBufferRef> {
        match self {
            ComputeEvent::Native(e) => Some(&e.command_buffer),
            _ => None,
        }
    }

    pub fn gpu_seconds(&self) -> f64 {
        match self {
            ComputeEvent::Native(e) => e.gpu_seconds(),
            ComputeEvent::Cpu(e) => e.gpu_seconds(),
            ComputeEvent::OpenCl(e) => e.gpu_seconds(),
        }
    }
}

/// Compiled kernels.
pub enum ComputeFunctionLibrary {
    Native(native::Library),
    Cpu(cpu::CpuComputeFunctionLibrary),
    OpenCl(cl::ClComputeFunctionLibrary),
}

/// Compiles `source`, prepared for the shippable target `target`, ahead of time and without a GPU (decision 0645
/// step 3): Metal's tiers (their `__METAL_VERSION__` `metal_version`) on macOS by Xcode's compiler; CUDA's and AMD's
/// targets elsewhere, by NVRTC and hiprtc.
pub fn compile_offline(target: &str, metal_version: Option<u32>, source: &str, name: &str) -> Result<Vec<u8>, String> {
    if let Some(version) = metal_version {
        #[cfg(target_os = "macos")]
        return crate::compute_kernel_metal::compile_offline(version, source, name);
        #[cfg(not(target_os = "macos"))]
        return Err(format!("{target} (Metal {version}): Metal's kernels ship from macOS"));
    }
    #[cfg(not(target_os = "macos"))]
    return crate::compute_kernel_cuda::compile_offline(target, source, name);
    #[cfg(target_os = "macos")]
    return Err(format!("{target}: CUDA's and AMD's kernels ship from Linux or Windows ({name})"));
}

impl ComputeFunctionLibrary {
    /// `preprocessed_source`, UKL preprocessed for `device` (`Device::ukl_backend`), compiled.
    pub fn compile_from_source(device: &Device, preprocessed_source: &str, file_name_to_appear_in_error_messages: &str) -> Result<Self, String> {
        Ok(match device {
            Device::Native(d) => ComputeFunctionLibrary::Native(native::Library::compile_from_source(d, preprocessed_source, file_name_to_appear_in_error_messages)?),
            Device::Cpu(d) => ComputeFunctionLibrary::Cpu(cpu::CpuComputeFunctionLibrary::compile_from_source(d, preprocessed_source, file_name_to_appear_in_error_messages)?),
            Device::OpenCl(d) => ComputeFunctionLibrary::OpenCl(cl::ClComputeFunctionLibrary::compile_from_source(d, preprocessed_source, file_name_to_appear_in_error_messages)?),
        })
    }

    /// This library of the UKL `text` specialized by `defines`, its kernels that are Rust of that very text and those
    /// defines (`rerail_ukl_rust::kernels`, decision 0567 step 3) run as their Rust on the CPU; on another device,
    /// or of a text with no kernel that has Rust, the same library. An error on the CPU where the text compiles a
    /// kernel that has Rust but is not the source that Rust was written from: no other build runs in its place.
    pub fn with_rust(self, text: &str, defines: &[(&str, &str)]) -> Result<Self, String> {
        Ok(match self {
            ComputeFunctionLibrary::Cpu(l) => {
                let mut host = rerail_ukl_rust::kernels(text, defines)?;
                // `RERAIL_CPU_RUST_SKIP=a,b`, a development aid: kernels `a` and `b` run as their UKL build, the others
                // as their Rust, to find which kernel's Rust differs from its source (the join program's never).
                if let Ok(skip) = std::env::var("RERAIL_CPU_RUST_SKIP")
                    && !rerail_ukl_rust::is_join_program(text, defines)
                {
                    host.retain(|(name, _)| !skip.split(',').any(|s| s == *name));
                }
                ComputeFunctionLibrary::Cpu(l.with_host(host))
            }
            other => other,
        })
    }

    /// A library of code compiled ahead of time for a target the device runs (decision 0645: a shipped kernel). Only
    /// a GPU's: OpenCL's and the CPU's targets are local.
    pub fn from_compiled(device: &Device, code: &[u8]) -> Result<Self, String> {
        match device {
            Device::Native(d) => Ok(ComputeFunctionLibrary::Native(native::Library::from_compiled(d, code)?)),
            Device::Cpu(_) | Device::OpenCl(_) => Err("no compiled code ships for a local target".to_owned()),
        }
    }

    /// `preprocessed_source` compiled to the backend's text of its instructions (CUDA's PTX), for a test to read which
    /// instructions a kernel took (decision 0617, R7); None where the backend has no such text.
    pub fn native_code(device: &Device, preprocessed_source: &str, file_name_to_appear_in_error_messages: &str) -> Result<Option<String>, String> {
        match device {
            Device::Native(d) => native::Library::native_code(d, preprocessed_source, file_name_to_appear_in_error_messages),
            Device::OpenCl(d) => cl::ClComputeFunctionLibrary::native_code(d, preprocessed_source, file_name_to_appear_in_error_messages, &std::env::var("RERAIL_OPENCL_NATIVE_CODE_OPTIONS").unwrap_or_default()),
            Device::Cpu(_) => Ok(None),
        }
    }

    pub fn get_function(&self, device: &Device, function_name: &str) -> Result<ComputeFunction, String> {
        Ok(match (self, device) {
            (ComputeFunctionLibrary::Native(l), Device::Native(d)) => ComputeFunction::Native(l.get_function(d, function_name)?),
            (ComputeFunctionLibrary::Cpu(l), Device::Cpu(d)) => ComputeFunction::Cpu(l.get_function(d, function_name)?),
            (ComputeFunctionLibrary::OpenCl(l), Device::OpenCl(d)) => ComputeFunction::OpenCl(l.get_function(d, function_name)?),
            _ => other(),
        })
    }
}

/// A kernel, with its arguments.
pub enum ComputeFunction {
    Native(native::Function),
    Cpu(cpu::CpuComputeFunction),
    OpenCl(cl::ClComputeFunction),
}

impl ComputeFunction {
    /// The threadgroup memory the kernel declares, as its pipeline says (Metal's); 0 where the backend does not
    /// say.
    pub fn threadgroup_bytes(&self) -> u64 {
        match self {
            #[cfg(target_os = "macos")]
            ComputeFunction::Native(f) => f.compute_pipeline_state.static_threadgroup_memory_length(),
            _ => 0,
        }
    }

    /// The most threads a threadgroup of the kernel may have, as its pipeline says (Metal's); `None` where the
    /// backend does not say.
    pub fn max_threads_per_group(&self) -> Option<u64> {
        match self {
            #[cfg(target_os = "macos")]
            ComputeFunction::Native(f) => Some(f.compute_pipeline_state.max_total_threads_per_threadgroup()),
            _ => None,
        }
    }

    /// Whether its indirect launches are re-dispatched (decision 0674: OpenCL 1.2's, and CUDA's or OpenCL's without
    /// a device-side enqueue): each a launch of every group the device holds at once, an empty one too. Metal's and the
    /// CPU's launch at their counts.
    pub fn redispatches(&self) -> bool {
        match self {
            #[cfg(not(target_os = "macos"))]
            ComputeFunction::Native(f) => f.redispatches(),
            ComputeFunction::OpenCl(f) => f.redispatches(),
            _ => false,
        }
    }

    pub fn get_argument_info(&self) -> &[GridComputeFunctionArgument] {
        match self {
            ComputeFunction::Native(f) => f.get_argument_info(),
            ComputeFunction::Cpu(f) => f.get_argument_info(),
            ComputeFunction::OpenCl(f) => f.get_argument_info(),
        }
    }

    /// The Metal function, when the process's device is Metal.
    #[cfg(target_os = "macos")]
    pub fn metal(&self) -> Option<&crate::compute_kernel_metal::MetalComputeFunction> {
        match self {
            ComputeFunction::Native(f) => Some(f),
            _ => None,
        }
    }
}

/// One launch's arguments, each buffer seen by its queue's watch as it is bound: read or written as the kernel
/// declares the row (`MemoryRegionAccess`).
pub struct BindContext<'a> {
    kind: BindKind<'a>,
    watch: Option<&'a dyn Watch>,
    args: &'a [GridComputeFunctionArgument],
}

impl BindContext<'_> {
    fn sees(&self, arg_num: u64, buffer: &Buffer) {
        if let Some(w) = self.watch {
            let row = self.args.iter().find(|a| a.compute_function_arg_index == arg_num);
            let write = row.is_none_or(GridComputeFunctionArgument::pins_written);
            w.reaches(buffer, write, if row.is_some() { "a kernel's buffer row" } else { "a kernel's row it does not declare" });
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum BindKind<'a> {
    #[cfg(target_os = "macos")]
    Native(crate::compute_kernel_metal::MetalBindContext),
    #[cfg(not(target_os = "macos"))]
    Native(crate::compute_kernel_cuda::CudaBindContext<'a>),
    Cpu(cpu::CpuBindContext<'a>),
    OpenCl(cl::ClBindContext<'a>),
}

impl crate::compute_kernel_grid::GridBindContext for BindContext<'_> {
    fn set_primitive(&mut self, arg_num: u64, bytes: &[u8]) {
        match &mut self.kind {
            BindKind::Native(c) => c.set_primitive(arg_num, bytes),
            BindKind::Cpu(c) => c.set_primitive(arg_num, bytes),
            BindKind::OpenCl(c) => c.set_primitive(arg_num, bytes),
        }
    }

    fn set_buffer(&mut self, arg_num: u64, buffer: &BufferRef) {
        self.sees(arg_num, buffer);
        // The block's one buffer, at the range's offset.
        let at = buffer.at;
        match (&mut self.kind, &buffer.whole) {
            (BindKind::Native(c), Whole::Native(b)) if at == 0 => c.set_buffer(arg_num, b),
            (BindKind::Native(c), Whole::Native(b)) => c.set_buffer_at(arg_num, b, at).expect("a range bound at its offset"),
            (BindKind::Cpu(c), _) => c.set_buffer(arg_num, &on_cpu(buffer)),
            (BindKind::OpenCl(c), Whole::OpenCl(b)) if at == 0 => c.set_buffer(arg_num, b),
            (BindKind::OpenCl(c), Whole::OpenCl(b)) => c.set_buffer_at(arg_num, b, at).expect("a range bound at its offset"),
            _ => other(),
        }
    }

    fn set_buffer_at(&mut self, arg_num: u64, buffer: &BufferRef, offset: u64) -> Result<(), String> {
        if offset > buffer.length() {
            return Err(format!("argument {arg_num} bound at byte {offset} of a {}-byte buffer", buffer.length()));
        }
        self.sees(arg_num, buffer);
        let at = buffer.at + offset;
        match (&mut self.kind, &buffer.whole) {
            (BindKind::Native(c), Whole::Native(b)) => c.set_buffer_at(arg_num, b, at),
            (BindKind::Cpu(c), _) => c.set_buffer_at(arg_num, &on_cpu(buffer), offset),
            (BindKind::OpenCl(c), Whole::OpenCl(b)) => c.set_buffer_at(arg_num, b, at),
            _ => other(),
        }
    }

    fn set_thread_group_memory(&mut self, arg_num: u64, n_bytes: u64) {
        match &mut self.kind {
            BindKind::Native(c) => c.set_thread_group_memory(arg_num, n_bytes),
            BindKind::Cpu(c) => c.set_thread_group_memory(arg_num, n_bytes),
            BindKind::OpenCl(c) => c.set_thread_group_memory(arg_num, n_bytes),
        }
    }

    #[allow(unused_variables)]
    fn set_acceleration_structure(&mut self, arg_num: u64, accel: &AccelerationStructure) -> Result<(), String> {
        match (&mut self.kind, accel) {
            #[cfg(target_os = "macos")]
            (BindKind::Native(c), AccelerationStructure::Metal(a)) => {
                c.set_acceleration_structure(arg_num, &a.accel);
                Ok(())
            }
            _ => Err("ray-tracing acceleration structures are not supported on this backend".into()),
        }
    }

    fn launch(&mut self, grid: &[u64], block: &[u64]) -> Result<(), String> {
        match &mut self.kind {
            BindKind::Native(c) => c.launch(grid, block),
            BindKind::Cpu(c) => c.launch(grid, block),
            BindKind::OpenCl(c) => c.launch(grid, block),
        }
    }

    fn use_buffer_read(&mut self, buffer: &BufferRef) {
        if let Some(w) = self.watch {
            w.reaches(buffer, false, "a resident buffer read");
        }
        let watch = self.watch.take();
        self.use_buffer(buffer);
        self.watch = watch;
    }

    fn use_buffer(&mut self, buffer: &BufferRef) {
        if let Some(w) = self.watch {
            w.reaches(buffer, true, "a resident buffer");
        }
        // The whole block's buffer resident: the one resource for its memory.
        match (&mut self.kind, &buffer.whole) {
            (BindKind::Native(c), Whole::Native(b)) => c.use_buffer(b),
            (BindKind::Cpu(c), _) => c.use_buffer(&on_cpu(buffer)),
            (BindKind::OpenCl(c), Whole::OpenCl(b)) => c.use_buffer(b),
            _ => other(),
        }
    }

    fn launch_indirect(&mut self, groups: &BufferRef, offset: u64, max_groups: &[u64], block: &[u64]) -> Result<(), String> {
        if !offset.is_multiple_of(4) || offset + 12 > groups.length() {
            return Err(format!("an indirect launch's counts at byte {offset} of a {}-byte buffer", groups.length()));
        }
        if let Some(w) = self.watch {
            w.reaches(groups, false, "an indirect launch's counts");
        }
        let at = groups.at + offset;
        match (&mut self.kind, &groups.whole) {
            (BindKind::Native(c), Whole::Native(b)) => c.launch_indirect(b, at, max_groups, block),
            (BindKind::Cpu(c), _) => c.launch_indirect(&on_cpu(groups), offset, max_groups, block),
            (BindKind::OpenCl(c), Whole::OpenCl(b)) => c.launch_indirect(b, at, max_groups, block),
            _ => other(),
        }
    }

    fn tails(&self, tail: &ComputeFunction) -> bool {
        #[cfg(not(target_os = "macos"))]
        if let (BindKind::Native(c), ComputeFunction::Native(f)) = (&self.kind, tail) {
            return c.tails(f);
        }
        let _ = tail;
        false
    }

    fn launch_tailed(&mut self, grid: &[u64], block: &[u64], tail: &mut Self, counts: &BufferRef, offset: u64, max_groups: &[u64], tail_block: &[u64]) -> Result<(), String> {
        #[cfg(not(target_os = "macos"))]
        if let (BindKind::Native(c), BindKind::Native(t), Whole::Native(b)) = (&mut self.kind, &mut tail.kind, &counts.whole) {
            if !offset.is_multiple_of(4) || offset + 12 > counts.length() {
                return Err(format!("a tail launch's counts at byte {offset} of a {}-byte buffer", counts.length()));
            }
            if let Some(w) = tail.watch {
                w.reaches(counts, false, "a tail launch's counts");
            }
            return c.launch_tailed(grid, block, t, b, counts.at + offset, max_groups, tail_block);
        }
        self.launch(grid, block)?;
        tail.launch_indirect(counts, offset, max_groups, tail_block)
    }
}

/// `allocUninitializedArraySync`: memory for `length` elements (at least 16 bytes).
pub fn alloc_uninitialized_array_sync<T>(device: &Device, length: usize) -> Buffer {
    match device {
        Device::Native(d) => Whole::Native(native::alloc_uninitialized_array_sync::<T>(d, length)).into(),
        Device::Cpu(d) => Whole::Cpu(cpu::alloc_uninitialized_array_sync::<T>(d, length)).into(),
        Device::OpenCl(d) => Whole::OpenCl(cl::alloc_uninitialized_array_sync::<T>(d, length)).into(),
    }
}

/// A buffer over `len` bytes of the host's memory at `ptr` that the kernels read and write in place, no copy made
/// (decision 0353): a block's pages, a tape where it lies. Each backend states what memory it takes (Metal and
/// OpenCL: page-aligned); other memory is an error, never a copy.
///
/// # Safety
/// The memory outlives the buffer and its clones, and every use of them by queued work.
pub unsafe fn wrap_host_memory(device: &Device, ptr: *mut u8, len: usize) -> Result<Buffer, String> {
    unsafe {
        Ok(match device {
            Device::Native(d) => Whole::Native(native::wrap_host_memory(d, ptr, len)?).into(),
            Device::Cpu(d) => Whole::Cpu(cpu::wrap_host_memory(d, ptr, len)?).into(),
            Device::OpenCl(d) => Whole::OpenCl(cl::wrap_host_memory(d, ptr, len)?).into(),
        })
    }
}

/// Address space for `bytes` whose pages are real memory only as they are mapped (decision 0603's fewer reruns): the
/// kernels use it at one address for its life, each page below `mapped()` only, and the host maps more between
/// launches (`map`). Metal: a placement sparse buffer, its pages from heaps (private storage: the host reads none of
/// it); or, where the host reads it (`reserve`'s `host_reads`), the host's address space, wrapped as a buffer over its
/// mapped bytes only (a wrap is wired whole), each `map` a larger wrap of the same pages, at another address (nothing
/// moves: the wraps alias one memory). The CPU backend: the host's address space, its pages committed as they are
/// touched (`os::reserve`; Windows commits them as `map` maps them), its mapped bytes a count `map` raises, so its kernels
/// keep to them as Metal's do. CUDA at the host's address: wrapped as Metal's host-read one, each wrap at the same address.
/// OpenCL, and CUDA elsewhere: an allocation of what `reserve` first maps, which `map` cannot grow
/// (false past it).
pub struct Reserved {
    buffer: Buffer,
    kind: ReservedKind,
}

enum ReservedKind {
    #[cfg(target_os = "macos")]
    Sparse(std::sync::Arc<crate::compute_kernel_metal::Sparse>, metal::Device),
    /// The host's pages, at `ptr` (`os::reserve`, committed as mapped where the system needs it), `len` bytes, unmapped when the last clone of the buffer is gone;
    /// and the bytes mapped.
    Host(std::sync::Arc<HostPages>, std::sync::atomic::AtomicUsize),
    /// The host's pages, wrapped over the bytes mapped: every wrap made (the last the one the kernels use now), then
    /// the pages, unmapped after the wraps are dropped (field order).
    Wrapped(std::sync::Mutex<Vec<(Buffer, usize)>>, Device, std::sync::Arc<HostPages>),
    /// An allocation of its first bytes: a discrete CUDA device's memory, which the host cannot map.
    #[cfg(not(target_os = "macos"))]
    Fixed(usize),
}

/// Pages `os::map_zeroed` gave, unmapped when dropped (after the buffers over them: `Reserved` holds both).
struct HostPages {
    ptr: *mut u8,
    len: usize,
}

// SAFETY: plain memory, shared by address; its users order their accesses (the queue's work, then the host).
unsafe impl Send for HostPages {}
unsafe impl Sync for HostPages {}

impl Drop for HostPages {
    fn drop(&mut self) {
        // SAFETY: the whole of one mapping `map_zeroed` gave; the buffer over it is dropped before (field order).
        unsafe { crate::os::unmap(self.ptr, self.len) };
    }
}

/// Whether `reserve`'s address space maps further as its users reach it (`Reserved::map`): Metal's, the CPU
/// backend's, and CUDA's where its buffers are the host's memory at the host's address. Elsewhere (OpenCL, a discrete
/// card whose registered memory has another address) it is an allocation of its first bytes, which cannot grow.
pub fn reserve_grows(device: &Device) -> bool {
    match device {
        #[cfg(target_os = "macos")]
        Device::Native(_) => true,
        #[cfg(not(target_os = "macos"))]
        Device::Native(d) => d.at_host_address(),
        Device::Cpu(_) => true,
        _ => false,
    }
}

/// Whether mapping `reserve`'s pages commits real memory at once: Metal's (a sparse buffer's tiles, a wrap's wired
/// pages), and Windows' (its pages committed as they are mapped). The CPU backend's on Unix is a count, its pages
/// committed only as they are touched. So is CUDA's pageable memory, as a block's rooms are: a head's rows mapped to
/// their bound cost only the pages written. A reservation's mapped pages are populated there all the same
/// (`populates`): a program's arena and tables are written whole, and faulted in by the GPU they cost 7 times more.
pub fn map_commits(device: &Device) -> bool {
    match device {
        #[cfg(target_os = "macos")]
        Device::Native(_) => true,
        // CUDA: pageable memory (ATS) is committed as touched; registered memory is pinned as it is mapped.
        #[cfg(not(target_os = "macos"))]
        Device::Native(d) => !d.pageable,
        Device::Cpu(_) => cfg!(windows),
        _ => true,
    }
}

/// Whether `device` reads the host's pageable memory through the host's page tables (a GB10's ATS), so that a page it
/// is the first to touch is faulted in by the GPU, some 7 µs a 4 KB page (1.7 ms a MB: a program's fresh arena and
/// tables were most of a round's time, decision 0731): its memory is populated as it is mapped for it (`populate`).
pub fn populates(device: &Device) -> bool {
    match device {
        #[cfg(not(target_os = "macos"))]
        Device::Native(d) => d.pageable,
        _ => false,
    }
}

/// `[at, at + len)` of the host's memory, about to be mapped for `device`, made real now where `device` would fault
/// its pages in itself (`populates`); else nothing.
///
/// # Safety
/// The range lies in one mapping of this process's.
pub unsafe fn populate(device: &Device, at: *mut u8, len: usize) {
    if populates(device) {
        // SAFETY: the caller's.
        unsafe { crate::os::populate(at, len) };
    }
}

/// `bytes` of address space (`Reserved`), its first `mapped` bytes mapped; `host_reads`: the host reads what the
/// kernels write there (on Metal, not a sparse buffer then: private storage).
pub fn reserve(device: &Device, bytes: usize, mapped: usize, host_reads: bool) -> Result<Reserved, String> {
    let mapped = mapped.min(bytes).max(16);
    // The host's address space, wrapped over its mapped bytes (each `map` a larger wrap of the same pages).
    let wrapped = || -> Result<Reserved, String> {
        let page = crate::os::page_bytes();
        let len = bytes.next_multiple_of(page);
        let ptr = crate::os::reserve(len).ok_or_else(|| format!("{len} bytes of address space refused"))?;
        let pages = std::sync::Arc::new(HostPages { ptr, len });
        let first = mapped.next_multiple_of(page).min(len);
        // SAFETY: the first `first` bytes of the range `reserve` gave.
        if !unsafe { crate::os::commit(ptr, first) } {
            return Err(format!("{first} bytes of a reservation not committed"));
        }
        // SAFETY: the first `first` bytes of the range `reserve` gave.
        unsafe { populate(device, ptr, first) };
        // SAFETY: the pages outlive every wrap: `Reserved` drops its wraps before them (field order), and a clone a
        // queue's work holds is let go before its `Reserved` (the engine holds both together).
        let buffer = unsafe { wrap_host_memory(device, ptr, first)? };
        let wraps = std::sync::Mutex::new(vec![(buffer.clone(), first)]);
        Ok(Reserved { buffer, kind: ReservedKind::Wrapped(wraps, device.clone(), pages) })
    };
    // Only Metal's private storage is one the host cannot read.
    #[cfg(not(target_os = "macos"))]
    let _ = host_reads;
    match device {
        #[cfg(target_os = "macos")]
        Device::Native(_) if host_reads => wrapped(),
        // CUDA where its buffers are the host's memory at the host's address (pageable, or registered so): each wrap
        // at the same address, its pages the mapped ones only (registered as mapped).
        #[cfg(not(target_os = "macos"))]
        Device::Native(d) if d.at_host_address() => wrapped(),
        #[cfg(target_os = "macos")]
        Device::Native(d) => {
            if let Some(s) = crate::compute_kernel_metal::Sparse::new(d, bytes) {
                s.map(d, mapped)?;
                let buffer = Buffer::from(Whole::Native(s.buffer.clone()));
                return Ok(Reserved { buffer, kind: ReservedKind::Sparse(std::sync::Arc::new(s), d.clone()) });
            }
            // Without sparse buffers (they need Metal 4: none on macOS 15, the M3's): the host's address space wrapped
            // over its mapped bytes, as a reservation the host reads is, so it still grows (each `map` a larger wrap,
            // at another address). Before, a fixed allocation of its first bytes: a program's arena past them, and a
            // level sort's room, could only run again.
            wrapped()
        }
        Device::Cpu(d) => {
            let len = bytes.next_multiple_of(crate::os::page_bytes());
            let ptr = crate::os::reserve(len).ok_or_else(|| format!("{len} bytes of address space refused"))?;
            let pages = std::sync::Arc::new(HostPages { ptr, len });
            let mapped = mapped.next_multiple_of(crate::os::page_bytes()).min(len);
            // SAFETY: the first `mapped` bytes of the range `reserve` gave.
            if !unsafe { crate::os::commit(ptr, mapped) } {
                return Err(format!("{mapped} bytes of a reservation not committed"));
            }
            // SAFETY: the pages outlive the buffer: `Reserved` drops its buffer before them, and a clone of the buffer
            // a queue's work holds is let go before its `Reserved` (the engine holds both together).
            let buffer = Buffer::from(Whole::Cpu(unsafe { cpu::wrap_host_memory(d, ptr, len)? }));
            Ok(Reserved { buffer, kind: ReservedKind::Host(pages, std::sync::atomic::AtomicUsize::new(mapped)) })
        }
        // OpenCL: the host's pages wrapped, each `map` a larger wrap (decision 0731). Where kernels follow the host's
        // addresses (`ClDevice::host_addresses`) a wrap is the pages at their own address, so a larger one is the same
        // mapping. Elsewhere a wrap is an OpenCL buffer of its own, as macOS 15's Metal's is: a launch binds the last
        // (`Reserved::buffer`; a program's kit is bound again, `Binds::rewrap`), never two of them.
        Device::OpenCl(_) => wrapped(),
        // A discrete CUDA device's memory, which the host cannot map: a fixed allocation of its first bytes.
        #[cfg(not(target_os = "macos"))]
        Device::Native(_) => Ok(Reserved { buffer: alloc_uninitialized_array_sync::<u8>(device, mapped), kind: ReservedKind::Fixed(mapped) }),
    }
}

impl Reserved {
    /// The buffer the kernels use now: a wrapped one's last wrap (`map` makes another).
    pub fn buffer(&self) -> Buffer {
        match &self.kind {
            ReservedKind::Wrapped(w, _, _) => w.lock().expect("the wraps").last().expect("a wrap").0.clone(),
            _ => self.buffer.clone(),
        }
    }

    /// Whether `map` can grow it: not an allocation of its first bytes (`Fixed`: a discrete CUDA device's memory). A
    /// caller whose room must grow then sizes its first bytes for what it will reach.
    pub fn grows(&self) -> bool {
        #[cfg(not(target_os = "macos"))]
        {
            !matches!(self.kind, ReservedKind::Fixed(_))
        }
        #[cfg(target_os = "macos")]
        {
            true
        }
    }

    /// Whether `map` grows it at its address: Metal's sparse buffer, the CPU backend's pages, CUDA's host memory at
    /// the host's address. A wrapped reservation on Metal or an OpenCL device grows at another address (each `map` a
    /// new wrap, whose address its own: OpenCL's read by a kernel), so what holds its address must be re-pointed (a
    /// program's arena is, `Kit::rebase`).
    pub fn grows_in_place(&self) -> bool {
        match &self.kind {
            #[cfg(not(target_os = "macos"))]
            ReservedKind::Fixed(_) => false,
            ReservedKind::Wrapped(_, Device::OpenCl(_), _) => false,
            ReservedKind::Wrapped(..) => !cfg!(target_os = "macos"),
            _ => true,
        }
    }

    /// The host's addresses of every byte it can map, however far `map` grows it: its pages' range (a wrap's address
    /// is its pages'), or its buffer's where it does not grow; null, no bytes, where the host cannot address it
    /// (Metal's private storage of a sparse buffer, a discrete card's allocation). What a ledger finds it by while it
    /// lives (`rerail_blocks::ledger::Tracked`).
    pub fn span(&self) -> (*mut u8, usize) {
        match &self.kind {
            ReservedKind::Host(p, _) | ReservedKind::Wrapped(_, _, p) => (p.ptr, p.len),
            #[cfg(target_os = "macos")]
            ReservedKind::Sparse(..) => (std::ptr::null_mut(), 0),
            #[cfg(not(target_os = "macos"))]
            ReservedKind::Fixed(n) => {
                let at = self.buffer.contents().cast::<u8>();
                (at, if at.is_null() { 0 } else { *n })
            }
        }
    }

    /// The bytes the kernels may use, from its start.
    pub fn mapped(&self) -> usize {
        match &self.kind {
            #[cfg(target_os = "macos")]
            ReservedKind::Sparse(s, _) => s.mapped(),
            ReservedKind::Host(_, m) => m.load(std::sync::atomic::Ordering::Acquire),
            ReservedKind::Wrapped(w, _, _) => w.lock().expect("the wraps").last().expect("a wrap").1,
            #[cfg(not(target_os = "macos"))]
            ReservedKind::Fixed(n) => *n,
        }
    }

    /// Its first `bytes` mapped, when no work that uses it is running: false where it cannot be (past its address
    /// space, or an allocation that cannot grow). Where its device faults in a page it touches first (`populates`),
    /// the pages it maps are made real now.
    pub fn map(&self, bytes: usize) -> Result<bool, String> {
        if bytes <= self.mapped() {
            return Ok(true);
        }
        match &self.kind {
            #[cfg(target_os = "macos")]
            ReservedKind::Sparse(s, d) if bytes as u64 <= s.buffer.length() => s.map(d, bytes).map(|()| true),
            ReservedKind::Host(p, m) if bytes <= p.len => {
                let bytes = bytes.next_multiple_of(crate::os::page_bytes()).min(p.len);
                // SAFETY: the first `bytes` of the range `reserve` gave; no work that uses it is running.
                if !unsafe { crate::os::commit(p.ptr, bytes) } {
                    return Ok(false);
                }
                m.store(bytes, std::sync::atomic::Ordering::Release);
                Ok(true)
            }
            ReservedKind::Wrapped(w, d, p) if bytes <= p.len => {
                let len = bytes.next_multiple_of(crate::os::page_bytes()).min(p.len);
                // SAFETY: the first `len` bytes of the range `reserve` gave; no work that uses it is running.
                if !unsafe { crate::os::commit(p.ptr, len) } {
                    return Ok(false);
                }
                // Its pages past the last wrap's, made real where the device would fault them in.
                let had = w.lock().expect("the wraps").last().map_or(0, |x| x.1);
                // SAFETY: within the range `reserve` gave.
                unsafe { populate(d, p.ptr.add(had), len - had) };
                // SAFETY: as `reserve`'s first wrap: the pages outlive it.
                let b = unsafe { wrap_host_memory(d, p.ptr, len)? };
                w.lock().expect("the wraps").push((b, len));
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// `transferToDeviceImmutable`: memory holding `data`.
pub fn transfer_to_device_immutable<T: crate::Pod>(device: &Device, data: &[T]) -> Buffer {
    match device {
        Device::Native(d) => Whole::Native(native::transfer_to_device_immutable(d, data)).into(),
        Device::Cpu(d) => Whole::Cpu(cpu::transfer_to_device_immutable(d, data)).into(),
        Device::OpenCl(d) => Whole::OpenCl(cl::transfer_to_device_immutable(d, data)).into(),
    }
}

/// What a device's memory is to the host (decision AD-003's residency, 0440 §7.1-7.2), which decides where a block
/// it writes lives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemoryKind {
    /// The host's memory, read in place and coherently: Apple's, a GB10's (through the host's page tables), an
    /// integrated GPU's, the CPU device's. One domain with the host: nothing is copied.
    Unified,
    /// Memory the driver migrates page by page to where it is used, which the host may touch while kernels run:
    /// NVIDIA's discrete cards on Linux (`CONCURRENT_MANAGED_ACCESS`). One domain with the host, read in place.
    Managed,
    /// Memory of its own, beside pinned host memory it reads over a bus: a discrete card. A block it writes lives in
    /// its memory (a replica); reading the host's over the bus is a choice for data read once in order.
    Mapped,
    /// Memory of its own and no coherent access to the host's: a driver's image of host pages made current only at a
    /// submission's ends. Every block it uses is a replica in its memory.
    Private,
}

impl MemoryKind {
    /// Whether a device of this kind has a memory domain of its own, where blocks are replicas (`Mapped`, `Private`).
    pub fn has_own_domain(self) -> bool {
        matches!(self, MemoryKind::Mapped | MemoryKind::Private)
    }

    /// The kind of a CUDA or HIP device by its attributes (`CudaDevice::memory`): it reads the host's pageable memory
    /// through the host's page tables (a GB10's); else its blocks are managed memory (NVIDIA's discrete cards on
    /// Linux, `CONCURRENT_MANAGED_ACCESS`); else registered host memory is its at the host's address (pinned memory
    /// read over the bus, beside its own); else it maps that memory elsewhere (HIP on Windows, 0440's HIP notes): no
    /// coherent host access to read in place.
    pub fn of_attributes(pageable: bool, managed: bool, host_pointer: bool) -> MemoryKind {
        if pageable {
            MemoryKind::Unified
        } else if managed {
            MemoryKind::Managed
        } else if host_pointer {
            MemoryKind::Mapped
        } else {
            MemoryKind::Private
        }
    }
}

/// `len` bytes of the device's own memory, which the host reads none of: a block's replica in the device's domain
/// (0440 §7.2). CUDA's and HIP's device memory, Metal's private storage; the CPU's and OpenCL's own allocations (an
/// OpenCL driver images them).
pub fn alloc_private(device: &Device, len: usize) -> Buffer {
    match device {
        Device::Native(d) => Buffer::from(Whole::Native(native::alloc_private(d, len as _))),
        Device::Cpu(d) => Buffer::from(Whole::Cpu(cpu::alloc_uninitialized_array_sync::<u8>(d, len))),
        Device::OpenCl(d) => Buffer::from(Whole::OpenCl(cl::alloc_uninitialized_array_sync::<u8>(d, len))),
    }
}

/// `dst.len()` bytes of `buffer` from `offset` into `dst`, now: the work that wrote them has completed. Only that range
/// moves, so a result code is 8 bytes over the bus, not its block (the user, 2026-11-30: "It needs to be possible to
/// read back only a part of a block to the host"). `root` is the queue a private buffer's read runs on.
pub fn copy_to_host_sync(device: &Device, root: &QueueRoot, buffer: &Buffer, offset: u64, dst: &mut [u8]) -> Result<(), String> {
    // A range's bytes are its block's buffer's, from the range's offset (decision 0749).
    if offset + dst.len() as u64 > buffer.len {
        return Err(format!("a read of {} bytes at {offset} past a buffer of {}", dst.len(), buffer.len));
    }
    let offset = buffer.at + offset;
    match (device, root, &buffer.whole) {
        #[cfg(target_os = "macos")]
        (Device::Native(_), QueueRoot::Native(q), Whole::Native(b)) => native::copy_to_host_sync(q, b, offset, dst),
        #[cfg(not(target_os = "macos"))]
        (Device::Native(d), QueueRoot::Native(_), Whole::Native(b)) => native::copy_to_host_sync(d, b, offset, dst),
        (_, _, Whole::Cpu(b)) => cpu::copy_to_host_sync(b, offset, dst),
        (_, _, Whole::OpenCl(b)) => {
            // The driver's image is made the host's at each submission's end (`ClDevice::memory`): read where it lies.
            if offset + dst.len() as u64 > b.length() {
                return Err(format!("a read of {} bytes at {offset} past a buffer of {}", dst.len(), b.length()));
            }
            // SAFETY: the range lies in the buffer, and its writers completed.
            unsafe { std::ptr::copy_nonoverlapping(b.contents().cast::<u8>().add(offset as usize), dst.as_mut_ptr(), dst.len()) };
            Ok(())
        }
        _ => Err("a read of a buffer of another backend than the device's".into()),
    }
}

/// `transferToHostSync`: the first `length` elements (the work writing them must have completed).
pub fn transfer_to_host_sync<T: crate::Pod + Clone>(buffer: &Buffer, length: usize) -> Vec<T> {
    if buffer.at != 0 {
        // A range: read where it lies in the host's mapping.
        assert!(length * std::mem::size_of::<T>() <= buffer.len as usize, "a read past its range");
        let p = buffer.contents().cast::<T>();
        assert!(!p.is_null(), "a range the host cannot address read by the host");
        // SAFETY: within the range, whose work has completed.
        return unsafe { std::slice::from_raw_parts(p, length).to_vec() };
    }
    match &buffer.whole {
        Whole::Native(b) => native::transfer_to_host_sync(b, length),
        Whole::Cpu(b) => cpu::transfer_to_host_sync(b, length),
        Whole::OpenCl(b) => cl::transfer_to_host_sync(b, length),
    }
}

/// The device seconds of every event awaited so far in this process.
pub fn gpu_seconds_awaited() -> f64 {
    native::gpu_seconds_awaited() + cpu::gpu_seconds_awaited() + cl::gpu_seconds_awaited()
}

/// A hardware ray-tracing bottom-level acceleration structure (BLAS) for `<ukl/rt.h>` kernels.
pub enum AccelerationStructure {
    #[cfg(target_os = "macos")]
    Metal(crate::compute_kernel_metal::MetalAccelerationStructure),
    #[cfg(not(target_os = "macos"))]
    Optix(crate::optix_rt::OptixAccel),
}

impl AccelerationStructure {
    /// Whether `device` supports hardware/driver ray-tracing acceleration structures.
    pub fn supported(device: &Device) -> bool {
        match device {
            #[cfg(target_os = "macos")]
            Device::Native(d) => crate::compute_kernel_metal::MetalAccelerationStructure::supports_raytracing(d),
            #[cfg(not(target_os = "macos"))]
            Device::Native(d) => crate::optix_rt::supported(d),
            _ => false,
        }
    }

    /// Builds a triangle-mesh BLAS from `vertices` and optional 32-bit `indices`, returning `(accel, build_gpu_seconds)`.
    pub fn build_triangles(
        device: &Device,
        queue: &QueueRoot,
        vertices: &[[f32; 3]],
        indices: Option<&[u32]>,
        compact: bool,
    ) -> Result<(Self, f64), String> {
        match (device, queue) {
            #[cfg(target_os = "macos")]
            (Device::Native(d), QueueRoot::Native(q)) => {
                let (a, secs) = crate::compute_kernel_metal::MetalAccelerationStructure::build_triangles(d, q, vertices, indices, compact)?;
                Ok((AccelerationStructure::Metal(a), secs))
            }
            #[cfg(not(target_os = "macos"))]
            (Device::Native(d), QueueRoot::Native(_)) => {
                let (a, secs) = crate::optix_rt::OptixAccel::build_triangles(d, vertices, indices, compact)?;
                Ok((AccelerationStructure::Optix(a), secs))
            }
            _ => Err("ray-tracing acceleration structures are not supported on this backend".into()),
        }
    }

    /// Size of the built acceleration structure in bytes.
    pub fn size_bytes(&self) -> u64 {
        match self {
            #[cfg(target_os = "macos")]
            AccelerationStructure::Metal(a) => a.size_bytes,
            #[cfg(not(target_os = "macos"))]
            AccelerationStructure::Optix(a) => a.size_bytes,
        }
    }

    /// OptiX traversable handle, kept internal to the device crate.
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn optix_handle(&self) -> Option<u64> {
        match self {
            AccelerationStructure::Optix(a) => Some(a.handle),
        }
    }
}

#[cfg(test)]
mod memory_kind_tests {
    use super::{Device, MemoryKind};

    /// AD-003's residency (R2): a CUDA or HIP device's kind follows its attributes, each machine of the farm's as it
    /// is (the GB10 reads pageable memory; the V100 on Linux has concurrent managed access; NVIDIA's cards on Windows
    /// have neither, and read pinned memory at the host's address; HIP on Windows maps it elsewhere).
    #[test]
    fn a_cuda_or_hip_devices_kind_follows_its_attributes() {
        use MemoryKind::*;
        let gb10 = MemoryKind::of_attributes(true, false, true);
        let v100_linux = MemoryKind::of_attributes(false, true, true);
        let nvidia_windows = MemoryKind::of_attributes(false, false, true);
        let hip_windows = MemoryKind::of_attributes(false, false, false);
        assert_eq!([gb10, v100_linux, nvidia_windows, hip_windows], [Unified, Managed, Mapped, Private]);
        assert_eq!([gb10, v100_linux, nvidia_windows, hip_windows].map(MemoryKind::has_own_domain), [false, false, true, true]);
    }

    /// AD-003's residency (R2): each backend this machine has reports its kind from the device's own attributes, and
    /// takes the domain the kind calls for: the CPU device the host's memory; Apple's GPU its unified memory, with
    /// its recommended working set its budget; an OpenCL device the host's when it reads host pages in place, else
    /// replicas; a CUDA or HIP device by `of_attributes`, its free memory its budget.
    #[test]
    fn each_backend_reports_its_memory_kind() {
        let cpu = &Device::Cpu(crate::compute_kernel_cpu::CpuDevice::host());
        assert_eq!((cpu.memory(), cpu.domain(), cpu.memory_budget()), (MemoryKind::Unified, 0, None));
        #[cfg(target_os = "macos")]
        if let Some(d) = metal::Device::system_default() {
            let (unified, set) = (d.has_unified_memory(), d.recommended_max_working_set_size());
            let dev = Device::Native(d);
            assert_eq!(dev.memory(), if unified { MemoryKind::Unified } else { MemoryKind::Mapped });
            if cfg!(target_arch = "aarch64") {
                assert_eq!((dev.memory(), dev.domain()), (MemoryKind::Unified, 0), "Apple silicon's GPU shares the host's memory");
            }
            assert!(set > 0 && dev.memory_budget() == Some(set), "Metal's budget is its recommended working set");
            eprintln!("Metal: {:?}, budget {set} bytes", dev.memory());
        }
        if let Ok(d) = crate::compute_kernel_opencl::ClDevice::open() {
            let dev = Device::OpenCl(d);
            let kind = dev.memory();
            assert!(matches!(kind, MemoryKind::Unified | MemoryKind::Private), "OpenCL: {kind:?}");
            assert_eq!(dev.domain(), u32::from(kind == MemoryKind::Private));
            eprintln!("{}: {kind:?}", dev.name());
        }
        #[cfg(not(target_os = "macos"))]
        if let Some(d) = crate::compute_kernel_cuda::CudaDevice::system_default() {
            let kind = d.memory();
            let dev = Device::Native(d);
            assert_eq!(dev.memory(), kind);
            assert!(dev.memory_budget().is_some_and(|b| b > 0), "CUDA's or HIP's free memory");
            eprintln!("{}: {kind:?}, budget {:?}", dev.name(), dev.memory_budget());
        }
    }
}
