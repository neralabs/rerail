//! The device layer (decision 0440): one interface over the backends, Metal on macOS and CUDA elsewhere (HIP's where
//! there is no CUDA driver, or `RERAIL_GPU=hip`; OpenCL's GPU on Windows where neither is), an OpenCL GPU when
//! `RERAIL_GPU=opencl`, or the CPU when `RERAIL_GPU=cpu`
//! (`device`); MLDB's compute-kernel runtime (the
//! argument types, the grid launcher that binds a kernel's parameters by name, and each backend's runtime, at their
//! upstream paths under `mldb/`); and the process's shared device (`shared`).
//!
//! It takes compiled or preprocessed kernels and nothing above them: the preprocessor, the kernels compiled from UKL
//! and the library's calls are `rerail-gpu`'s, which re-exports this crate. So the blocks (`rerail-blocks`), below
//! the preprocessor, bind their memory through it (decision 0440 step B).

#![cfg(any(target_os = "macos", target_os = "linux", windows))]

#[path = "mldb/block/compute_kernel.rs"]
pub mod compute_kernel;
#[path = "mldb/block/compute_kernel_grid.rs"]
pub mod compute_kernel_grid;
#[path = "mldb/builtin/metal/agx.rs"]
pub mod agx;
#[cfg(target_os = "macos")]
#[path = "mldb/builtin/metal/compute_kernel_metal.rs"]
pub mod compute_kernel_metal;
#[cfg(not(target_os = "macos"))]
#[path = "mldb/builtin/cuda/compute_kernel_cuda.rs"]
pub mod compute_kernel_cuda;
#[path = "mldb/builtin/cpu/compute_kernel_cpu.rs"]
pub mod compute_kernel_cpu;
#[path = "mldb/builtin/opencl/compute_kernel_opencl.rs"]
pub mod compute_kernel_opencl;
pub mod device;
pub mod os;
pub mod rows;
pub mod store;

/// A plain value a buffer can be viewed as: any bit pattern is a value, no padding read as data, no pointers.
///
/// # Safety
/// Implementors must be `Copy`, without padding that is read, and valid for every bit pattern.
pub unsafe trait Pod: Copy + 'static {}
macro_rules! pod {
    ($($t:ty),*) => {$( unsafe impl Pod for $t {} )*};
}
pod!(u8, i8, u16, i16, u32, i32, u64, i64, f32, f64);

// Arrays of plain values (a row's weights to false and true, in the forest; a launch's four words).
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}
unsafe impl<T: ?Sized + 'static> Pod for std::marker::PhantomData<T> {}

/// `Pod` for a struct, checked (decision 0749): every field named, the struct destructured by them, so a field left out
/// does not compile, and each field `Pod`, so a pointer, a reference or a device address in it does not compile. A
/// struct is `Pod` only through this macro (`rerail-no-address-as-integer` refuses a hand-written `unsafe impl Pod`).
///
/// `pod_struct!(Name { a, b })`, `pod_struct!(Name(0, 1))` for a tuple struct, and
/// `pod_struct!(Name<T> where [T: Bound] { a, b })` for a generic one, and `pod_struct!(enum Name { A(x), B(y, z) })`
/// for an enum (`pod_struct!(enum Name { A, B })` for a fieldless one), every variant matched.
#[macro_export]
macro_rules! pod_struct {
    ($t:ident { $($f:ident),* $(,)? }) => {
        const _: () = {
            #[allow(dead_code, clippy::all)]
            fn fields(v: &$t) {
                let $t { $($f: _),* } = v;
                $($crate::pod_field(&v.$f);)*
            }
        };
        unsafe impl $crate::Pod for $t {}
    };
    ($t:ident ( $($i:tt),* $(,)? )) => {
        const _: () = {
            #[allow(dead_code, clippy::all)]
            fn fields(v: &$t) {
                let $t($($crate::pod_underscore!($i)),*) = v;
                $($crate::pod_field(&v.$i);)*
            }
        };
        unsafe impl $crate::Pod for $t {}
    };
    ($t:ident < $($g:ident),* > where [$($w:tt)*] { $($f:ident),* $(,)? }) => {
        const _: () = {
            #[allow(dead_code, clippy::all)]
            fn fields<$($g),*>(v: &$t<$($g),*>) where $($w)* {
                let $t { $($f: _),* } = v;
                $($crate::pod_field(&v.$f);)*
            }
        };
        unsafe impl<$($g),*> $crate::Pod for $t<$($g),*> where $($w)* {}
    };
    (enum $t:ident { $($v:ident $(( $($x:ident),* ))?),* $(,)? }) => {
        const _: () = {
            #[allow(dead_code, clippy::all)]
            fn fields(v: &$t) {
                match v {
                    $($t::$v $(($($x),*))? => { $($($crate::pod_field($x);)*)? })*
                }
            }
        };
        unsafe impl $crate::Pod for $t {}
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! pod_underscore {
    ($i:tt) => {
        _
    };
}

/// `pod_struct!`'s check of one field.
#[doc(hidden)]
pub fn pod_field<T: Pod>(_: &T) {}

/// The process's one device and command queue. They are made here, in the lowest crate that uses the device, so
/// that the forest's training and prediction and the engine's every submission (`rerail_accel::gpu::shared`, which
/// takes them from here on Metal) share one queue: one order of command buffers, no queue apart (decision 0100 §2).
/// On CUDA `queue` and `waiting` are sets of streams made here, one hardware queue each (`CudaQueueRoot`); on the CPU
/// a thread each (`CpuQueueRoot`).
pub mod shared {
    use crate::device::{Device, QueueRoot};
    use std::sync::OnceLock;

    pub struct Shared {
        pub device: Device,
        pub queue: QueueRoot,
        /// The queue of work committed ahead that waits on an event (the forest's armed prediction): a command
        /// buffer waiting on an event holds back the ones its queue commits after it, so it is not `queue`.
        pub waiting: QueueRoot,
        /// The device's wraps of the binary's own memory (`wrap_static`), each held as long as the device.
        statics: std::sync::Mutex<Vec<(usize, usize, crate::device::Buffer)>>,
    }

    impl Shared {
        /// A buffer over `bytes`, the binary's own memory (a table it holds as constants), wrapped in place once
        /// (`device::wrap_host_memory`) and held as long as the device: on Metal, a no-copy buffer's release leaves the
        /// pages it wrapped unreadable to the host, so a wrap of the binary's pages is never released. A clone of it.
        pub fn wrap_static(&self, bytes: &'static [u8]) -> Result<crate::device::Buffer, String> {
            let key = (bytes.as_ptr() as usize, bytes.len());
            let mut held = self.statics.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((_, _, b)) = held.iter().find(|(at, len, _)| (*at, *len) == key) {
                return Ok(b.clone());
            }
            // SAFETY: the binary's memory outlives the device; the kernels only load from it.
            let b = unsafe { crate::device::wrap_host_memory(&self.device, bytes.as_ptr().cast_mut(), bytes.len()) }?;
            held.push((key.0, key.1, b.clone()));
            Ok(b)
        }

        /// Whether `addr` lies in one of its wraps of the binary's memory (`wrap_static`): held as long as the device,
        /// so a submission that binds it need hold nothing for it (decision 0491 step 2).
        pub fn holds_static(&self, addr: usize) -> bool {
            let held = self.statics.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            held.iter().any(|(at, len, _)| *at <= addr && addr < at + len)
        }
    }

    static SHARED: OnceLock<Option<Shared>> = OnceLock::new();

    /// The process's device and queue once something opened them (`get`), without opening them: what a report
    /// of the device's memory reads, so a run that does no device work never opens it to say so.
    pub fn opened() -> Option<&'static Shared> {
        SHARED.get().and_then(Option::as_ref)
    }

    /// The process's device and queue: `None` without a device, and with `RERAIL_GPU=none`. The CPU's when `RERAIL_GPU=cpu`
    /// (`device::cpu_chosen`), an OpenCL GPU's when `RERAIL_GPU=opencl`, else the target's GPU's.
    pub fn get() -> Option<&'static Shared> {
        SHARED
            .get_or_init(|| {
                if crate::device::none_chosen() {
                    return None;
                }
                // A measurement aid: `RERAIL_DEVICE_TRACE` prints where the process first opens the device.
                if std::env::var_os("RERAIL_DEVICE_TRACE").is_some() {
                    eprintln!("RERAIL_DEVICE_TRACE the device opened at:\n{}", std::backtrace::Backtrace::force_capture());
                }
                if crate::device::cpu_chosen() {
                    open_cpu()
                } else if crate::device::opencl_chosen() {
                    open_opencl()
                } else {
                    open()
                }
            })
            .as_ref()
    }

    /// The host as a device, beside the process's (`get`): the CPU's, its kernels their Rust where they have it and
    /// the vector path's interpreter's otherwise (`CpuDevice::host`, no compiler), its queues inline
    /// (`CpuQueueRoot::inline`): a flush runs its work on the flushing thread. What a run bound to the CPU runs the
    /// device's programs on (the engine's CPU joins), whatever device the process has. The machine's, as the
    /// process's device is.
    pub fn host() -> &'static Shared {
        static HOST: OnceLock<Shared> = OnceLock::new();
        HOST.get_or_init(|| {
            use crate::compute_kernel_cpu::{CpuDevice, CpuQueueRoot};
            let d = CpuDevice::host();
            Shared { device: Device::Cpu(d), queue: QueueRoot::Cpu(CpuQueueRoot::inline(d)), waiting: QueueRoot::Cpu(CpuQueueRoot::inline(d)), statics: Default::default() }
        })
    }

    /// The OpenCL GPU, or none (why, on stderr: a process that asked for OpenCL says why it has no device).
    fn open_opencl() -> Option<Shared> {
        opencl().map_err(|e| eprintln!("RERAIL_GPU=opencl: {e}")).ok()
    }

    fn opencl() -> Result<Shared, String> {
        use crate::compute_kernel_opencl::{ClDevice, ClQueueRoot};
        let (queue, waiting, device) = ClDevice::open().and_then(|d| Ok((ClQueueRoot::new(&d)?, ClQueueRoot::new(&d)?, d)))?;
        Ok(Shared { device: Device::OpenCl(device), queue: QueueRoot::OpenCl(queue), waiting: QueueRoot::OpenCl(waiting), statics: Default::default() })
    }

    fn open_cpu() -> Option<Shared> {
        use crate::compute_kernel_cpu::{CpuDevice, CpuQueueRoot};
        let device = CpuDevice::system_default()?;
        let (queue, waiting) = (QueueRoot::Cpu(CpuQueueRoot::new(device)), QueueRoot::Cpu(CpuQueueRoot::new(device)));
        Some(Shared { device: Device::Cpu(device), queue, waiting, statics: Default::default() })
    }

    #[cfg(target_os = "macos")]
    fn open() -> Option<Shared> {
        objc::rc::autoreleasepool(|| {
            let device = metal::Device::system_default()?;
            let queue = QueueRoot::Native(device.new_command_queue());
            let waiting = QueueRoot::Native(device.new_command_queue());
            Some(Shared { device: Device::Native(device), queue, waiting, statics: Default::default() })
        })
    }

    /// Windows' GPU: CUDA's where the machine has a CUDA device, else HIP's (an AMD GPU with AMD's HIP runtime), else
    /// OpenCL's (`OpenCL.dll`, the ICD loader every GPU driver installs): an Intel GPU, or an AMD one without HIP.
    #[cfg(windows)]
    fn open() -> Option<Shared> {
        open_cuda().or_else(|| opencl().ok()).or_else(say_needs)
    }

    #[cfg(target_os = "linux")]
    fn open() -> Option<Shared> {
        open_cuda().or_else(say_needs)
    }

    /// A process left without a GPU says what the user must install for one, where it found a GPU it could not use
    /// (decision 0645: no GPU compiler ships with Rerail; `compute_kernel_cuda::needs`). Once a process: the device
    /// is opened once.
    #[cfg(not(target_os = "macos"))]
    fn say_needs() -> Option<Shared> {
        if let Some(needs) = crate::compute_kernel_cuda::needs() {
            eprintln!("rerail: GPU support: {needs}");
        }
        None
    }

    #[cfg(not(target_os = "macos"))]
    fn open_cuda() -> Option<Shared> {
        use crate::compute_kernel_cuda::{CudaDevice, CudaQueueRoot};
        let device = CudaDevice::system_default()?;
        // The waiting root first: its stream is the only one an armed wait holds (`CudaQueueRoot`).
        let waiting = QueueRoot::Native(CudaQueueRoot::new(device));
        let queue = QueueRoot::Native(CudaQueueRoot::new(device));
        Some(Shared { device: Device::Native(device), queue, waiting, statics: Default::default() })
    }
}
