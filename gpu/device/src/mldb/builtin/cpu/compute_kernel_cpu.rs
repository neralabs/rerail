//! The CPU runtime of the grid kernels, beside compute_kernel_metal.rs and compute_kernel_cuda.rs and with their
//! interface (Rerail, decision 0440 §3.5): a library compiled at run time from UKL source by the host's C++
//! compiler and loaded, its functions with their arguments, a queue of launches, copies and fills run in order on a
//! thread of its root's, its events, and buffers. For debugging kernels, not for speed: a kernel runs where a
//! debugger and sanitizers reach it, the same every time, and a barrier no thread can pass is an error that says who
//! waits where, where a GPU would hang (`ukl_cpu_shim.h`).
//!
//! Copyright (c) 2026 Jeremy Barnes. This file is part of MLDB's forest as carried in Rerail. Apache-2.0 (see the
//! LICENSE at `forest/src/mldb/`).
//!
//! - **The compiler** is `RERAIL_CPU_CXX`, else `c++`, found when the device is first asked for; without one there
//!   is no CPU device. A library is compiled once per text and kept by its text's hash under the system's
//!   temporary directory (`rerail-ukl-cpu/`), so a process's second run of a kernel loads it.
//! - **Buffers are the host's memory**, 64-aligned and zeroed when made: kernels read them where they are.
//! - **A queue's root is a thread** (`CpuQueueRoot`): a flush hands it the work since the last, which it runs in
//!   order, as a GPU runs a queue's command buffers; an event is that work's completion. A wait for a host-signalled
//!   event holds the root's later work, as on Metal.
//! - **Each thread of a threadgroup has a stack of its own** (`STACK_BYTES`, a guard page below it), from a region the
//!   root's thread keeps across launches.
//! - **No thread-local in a kernel library**: the running scheduler is in one pthread key of the host's
//!   (`tls_key`), which each launch names; the scheduler's storage is the root thread's (`SCHED_BYTES`). macOS gives each
//!   loaded image's thread-locals a pthread key, and a process ran out of them after a few hundred libraries.
//! - **Arguments without reflection**, as on CUDA (`rows.rs`): the shim's rows and layouts, read from the library's
//!   symbols, and each `ARGS` structure's layout function called on the host.

use crate::compute_kernel::*;
use std::cell::RefCell;
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};

/// The defines a CPU compile takes from the environment: `RERAIL_CPU_SIMD_WIDTH` (SIMD groups of another width, a
/// power of two up to 32: how a narrower device runs the kernel) and `RERAIL_CPU_OPENCL_RULE=1` (a SIMD-group
/// operation waits for the whole threadgroup, as OpenCL's emulated groups do: a kernel that breaks the rule fails).
pub fn defines() -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    if simd_width() != 32 {
        v.push(("UKL_SIMD_WIDTH", format!("{}u", simd_width())));
    }
    if std::env::var("RERAIL_CPU_OPENCL_RULE").is_ok_and(|v| v == "1") {
        v.push(("UKL_CPU_OPENCL_RULE", "1".to_string()));
    }
    if strict_simd() {
        v.push(("UKL_CPU_SIMD_STRICT", "1".to_string()));
    }
    v
}

/// `RERAIL_CPU_SIMD_STRICT=1`: a SIMD group's lanes meet only at the same operation reached by the same path
/// (`ukl_cpu_shim.h`'s `__ukl_cpu_site`), compiled without optimization so that none is duplicated: a kernel with a
/// SIMD-group operation some lanes skip fails, naming where each waits.
pub fn strict_simd() -> bool {
    std::env::var("RERAIL_CPU_SIMD_STRICT").is_ok_and(|v| v == "1")
}

/// The CPU's SIMD groups' lanes: `RERAIL_CPU_SIMD_WIDTH`, else 32.
pub fn simd_width() -> u32 {
    match std::env::var("RERAIL_CPU_SIMD_WIDTH") {
        Err(_) => 32,
        Ok(w) => match w.parse::<u32>() {
            Ok(n) if n.is_power_of_two() && n <= 64 => n,
            _ => panic!("RERAIL_CPU_SIMD_WIDTH={w}: a power of two from 1 to 64"),
        },
    }
}

/// Each thread's stack.
const STACK_BYTES: usize = 256 << 10;

/// The host's C++ compiler: `RERAIL_CPU_CXX`, else `c++`, if it runs.
fn compiler() -> Result<&'static str, String> {
    static CXX: OnceLock<Result<String, String>> = OnceLock::new();
    CXX.get_or_init(|| {
        let runs = |cxx: &str| std::process::Command::new(cxx).arg("--version").output().is_ok_and(|o| o.status.success());
        if let Ok(cxx) = std::env::var("RERAIL_CPU_CXX") {
            return if runs(&cxx) { Ok(cxx) } else { Err(format!("no C++ compiler ({cxx}, RERAIL_CPU_CXX)")) };
        }
        // Windows: clang (the shim's assembly and builtins are clang's), on the path or Visual Studio's own.
        let candidates: Vec<String> = if cfg!(windows) { std::iter::once("clang++".to_string()).chain(visual_studio_clang()).collect() } else { vec!["c++".to_string()] };
        candidates.iter().find(|c| runs(c)).cloned().ok_or_else(|| format!("no C++ compiler ({}; set RERAIL_CPU_CXX)", candidates.join(", ")))
    })
    .as_deref()
    .map_err(Clone::clone)
}

/// The clang Visual Studio installs (its "C++ Clang tools" component), as its installer's `vswhere` finds it.
fn visual_studio_clang() -> Option<String> {
    let programs = std::env::var("ProgramFiles(x86)").ok()?;
    let vswhere = format!("{programs}\\Microsoft Visual Studio\\Installer\\vswhere.exe");
    let o = std::process::Command::new(vswhere)
        .args(["-latest", "-products", "*", "-find", "VC\\Tools\\Llvm\\x64\\bin\\clang++.exe"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&o.stdout).lines().next().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string)
}

/// The CPU device: the host, with its C++ compiler.
#[derive(Clone, Copy, Debug)]
pub struct CpuDevice {
    _private: (),
}

pub type CpuDeviceRef = CpuDevice;

impl CpuDevice {
    /// The CPU device, where the host has a C++ compiler.
    pub fn system_default() -> Option<CpuDevice> {
        compiler().ok().map(|_| CpuDevice { _private: () })
    }

    /// The CPU device whatever compiler the host has: its kernels their Rust where they have it, the rest by the
    /// vector path's interpreter (`rerail_gpu::vec`), which reads every kernel's rows from its source.
    pub fn host() -> CpuDevice {
        CpuDevice { _private: () }
    }

    pub fn new_shared_event(&self) -> CpuSharedEvent {
        CpuSharedEvent(Arc::new((Mutex::new(0), Condvar::new())))
    }
}

/// A buffer's memory.
struct Allocation {
    ptr: *mut u8,
    len: u64,
    /// `None`: memory wrapped in place (`wrap_host_memory`), its owner's.
    layout: Option<std::alloc::Layout>,
}

unsafe impl Send for Allocation {}
unsafe impl Sync for Allocation {}

impl Drop for Allocation {
    fn drop(&mut self) {
        if let Some(layout) = self.layout {
            // SAFETY: allocated with this layout.
            unsafe { std::alloc::dealloc(self.ptr, layout) };
        }
    }
}

/// A buffer (`metal::Buffer`): host memory, shared by its clones, freed when the last goes (a queue's work keeps
/// those it uses until it has run).
#[derive(Clone)]
pub struct CpuBuffer(Arc<Allocation>);

pub type CpuBufferRef = CpuBuffer;

impl std::fmt::Debug for CpuBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CpuBuffer({:p}, {} bytes)", self.0.ptr, self.0.len)
    }
}

impl CpuBuffer {
    pub fn contents(&self) -> *mut c_void {
        self.0.ptr.cast()
    }

    pub fn length(&self) -> u64 {
        self.0.len
    }

    /// The kernels' address of the buffer: the host's.
    pub fn device_address(&self) -> u64 {
        self.0.ptr as u64
    }

    pub fn to_owned(&self) -> CpuBuffer {
        self.clone()
    }
}

/// A host-signalled event (`metal::SharedEvent`): a value a queue's work waits on until it reaches the one waited for.
#[derive(Clone)]
pub struct CpuSharedEvent(Arc<(Mutex<u64>, Condvar)>);

impl CpuSharedEvent {
    pub fn set_signaled_value(&self, v: u64) {
        *self.0 .0.lock().unwrap() = v;
        self.0 .1.notify_all();
    }

    pub fn signaled_value(&self) -> u64 {
        *self.0 .0.lock().unwrap()
    }

    fn wait_for(&self, v: u64) {
        let mut g = self.0 .0.lock().unwrap();
        while *g < v {
            g = self.0 .1.wait(g).unwrap();
        }
    }
}

/// `allocUninitializedArraySync`: memory for `length` elements (at least 16 bytes, as on Metal), zeroed.
pub fn alloc_uninitialized_array_sync<T>(_device: &CpuDevice, length: usize) -> CpuBuffer {
    let len = (length * std::mem::size_of::<T>()).max(16);
    let layout = std::alloc::Layout::from_size_align(len, 64).unwrap();
    // SAFETY: a non-zero size.
    let ptr = unsafe { std::alloc::alloc_zeroed(layout) };
    assert!(!ptr.is_null(), "out of memory for a {len}-byte buffer");
    CpuBuffer(Arc::new(Allocation { ptr, len: len as u64, layout: Some(layout) }))
}

/// A buffer over `len` bytes of the host's memory at `ptr`, read in place (decision 0353).
///
/// # Safety
/// The memory outlives the buffer and its clones, and every use of them by queued work.
pub unsafe fn wrap_host_memory(_device: &CpuDevice, ptr: *mut u8, len: usize) -> Result<CpuBuffer, String> {
    Ok(CpuBuffer(Arc::new(Allocation { ptr, len: len as u64, layout: None })))
}

/// `transferToDeviceImmutable`: memory holding `data`.
pub fn transfer_to_device_immutable<T: crate::Pod>(device: &CpuDevice, data: &[T]) -> CpuBuffer {
    let b = alloc_uninitialized_array_sync::<T>(device, data.len());
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), b.contents().cast::<u8>(), std::mem::size_of_val(data)) };
    b
}

/// `dst.len()` bytes of `buffer` from `offset` into `dst` (its writers completed): the CPU device's memory of its own,
/// as a discrete GPU's is (`alloc_private`'s, a forced replica's).
pub fn copy_to_host_sync(buffer: &CpuBuffer, offset: u64, dst: &mut [u8]) -> Result<(), String> {
    if offset + dst.len() as u64 > buffer.length() {
        return Err(format!("a read of {} bytes at {offset} past a buffer of {}", dst.len(), buffer.length()));
    }
    // SAFETY: the range lies in the buffer, and its writers completed.
    unsafe { std::ptr::copy_nonoverlapping(buffer.contents().cast::<u8>().add(offset as usize), dst.as_mut_ptr(), dst.len()) };
    Ok(())
}

/// `transferToHostSync`: the first `length` elements (the work writing them must have completed).
pub fn transfer_to_host_sync<T: crate::Pod + Clone>(buffer: &CpuBuffer, length: usize) -> Vec<T> {
    assert!(length * std::mem::size_of::<T>() <= buffer.length() as usize);
    unsafe { std::slice::from_raw_parts(buffer.contents().cast::<T>(), length).to_vec() }
}

static CPU_NANOS: AtomicU64 = AtomicU64::new(0);

/// The seconds every awaited event's work took on its root's thread, so far in this process.
pub fn gpu_seconds_awaited() -> f64 {
    CPU_NANOS.load(Ordering::Relaxed) as f64 * 1e-9
}

/// A compiled library: the shared object the host's compiler made of the source, loaded; or the kernels run by an
/// interpreter (`CpuInterpreter`). Its kernels that are Rust of its very source (`rerail_ukl_rust`, decision 0567
/// step 3) run as that Rust (`host`), their arguments the library's rows.
pub struct CpuComputeFunctionLibrary {
    code: Code,
    name: String,
    host: Vec<(&'static str, rerail_ukl_rust::Kernel)>,
}

enum Code {
    Compiled(crate::os::Lib),
    Interpreted(Arc<dyn CpuInterpreter>),
}

/// Kernels the CPU runs from their source without its compiler (`rerail_ukl_vec`, decision 0567): given by the layer
/// above the preprocessor (`rerail_gpu`), which this one is below. Its kernels' arguments are the shim's rows, as a
/// compiled library's.
pub trait CpuInterpreter: Send + Sync {
    /// Kernel `kernel`'s rows (`Name__ukl_params`'s text), and each row's type's size, alignment and code
    /// (`Name__ukl_rows`).
    fn rows(&self, kernel: &str) -> Result<(String, Vec<u64>), String>;
    /// An `ARGS` structure's field names (`Type__ukl_fields`) and layout (its layout function's numbers).
    fn layout(&self, ty: &str) -> Result<(String, Vec<u64>), String>;
    /// A launch of `kernel` over `grid` groups of `block` threads: each argument's words (a buffer's address, an
    /// `ARGS` row's bytes, a threadgroup row's offset in the `shared` bytes past the kernel's own).
    fn launch(&self, kernel: &str, params: &[Vec<u64>], grid: [u32; 3], block: [u32; 3], shared: u64) -> Result<(), String>;
}

unsafe impl Send for CpuComputeFunctionLibrary {}
unsafe impl Sync for CpuComputeFunctionLibrary {}

/// The compiler's options for a kernel library. On Windows a DLL has no position-independent option, and no stack
/// probes: Windows' probe walks down from the thread's own stack's limit, past which a coroutine's stack can lie.
#[cfg(not(windows))]
const CXX_FLAGS: [&str; 8] = ["-std=c++20", "-O1", "-g", "-fPIC", "-shared", "-fno-exceptions", "-w", "-o"];
#[cfg(windows)]
const CXX_FLAGS: [&str; 8] = ["-std=c++20", "-O1", "-g", "-mno-stack-arg-probe", "-shared", "-fno-exceptions", "-w", "-o"];

/// A kernel library's file extension: `so` (macOS's `dlopen` takes it too), Windows' `dll`.
const LIB_EXTENSION: &str = if cfg!(windows) { "dll" } else { "so" };

/// What names the compiler's build: its `--version` (a store's key holds it, so an upgrade compiles again).
fn compiler_version(cxx: &str) -> &'static str {
    static V: OnceLock<String> = OnceLock::new();
    V.get_or_init(|| std::process::Command::new(cxx).arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default())
}

/// The kernel library at `lib`, loaded, its symbols its own (`Scope::Local`): every library defines the shim's names.
fn open_library(lib: &std::path::Path) -> Result<crate::os::Lib, String> {
    // A library a compiler made from UKL; it runs no initializers of its own.
    let path = lib.to_string_lossy();
    crate::os::Lib::open(&[path.as_ref()], crate::os::Scope::Local).ok_or_else(|| format!("loading {}: {}", lib.display(), crate::os::Lib::error()))
}

/// A debugging aid: `RERAIL_CPU_SANITIZE`, flags the kernels' compile adds (`-fsanitize=undefined,bounds-strict`: a
/// read or write past a fixed array, of a thread's or a group's, reported at its line). Its own libraries (the key).
fn sanitize() -> Vec<String> {
    std::env::var("RERAIL_CPU_SANITIZE").map(|v| v.split_whitespace().map(str::to_owned).collect()).unwrap_or_default()
}

impl CpuComputeFunctionLibrary {
    /// Compiles C++ (UKL preprocessed for the CPU) with the host's compiler into a shared object, and loads it.
    pub fn compile_from_source(_device: &CpuDevice, preprocessed_source: &str, file_name_to_appear_in_error_messages: &str) -> Result<Self, String> {
        let cxx = compiler()?;
        // The store's (`crate::store`), else the temporary directory's: the CPU's form is a file `dlopen` loads.
        let k = crate::store::key(&[b"cpu", cxx.as_bytes(), compiler_version(cxx).as_bytes(), CXX_FLAGS.join(" ").as_bytes(), if strict_simd() { b"-O0" } else { b"" }, sanitize().join(" ").as_bytes(), preprocessed_source.as_bytes()]);
        // The shipped library (`crate::store::shipped`), of this compiler: loaded in place.
        if let Some(shipped) = crate::store::shipped("cpu", &k, LIB_EXTENSION)
            && let Ok(opened) = open_library(&shipped)
        {
            crate::store::count(true);
            return Ok(CpuComputeFunctionLibrary { code: Code::Compiled(opened), name: file_name_to_appear_in_error_messages.to_string(), host: Vec::new() });
        }
        let lib = match crate::store::path("cpu", &k, LIB_EXTENSION) {
            Some(p) => p,
            None => {
                let dir = std::env::temp_dir().join("rerail-ukl-cpu");
                std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                dir.join(format!("{k}.{LIB_EXTENSION}"))
            }
        };
        let dir = lib.parent().expect("a library's directory").to_path_buf();
        let kept = lib.exists();
        if kept {
            match open_library(&lib) {
                Ok(opened) => {
                    crate::store::count(true);
                    crate::store::used(&lib);
                    return Ok(CpuComputeFunctionLibrary { code: Code::Compiled(opened), name: file_name_to_appear_in_error_messages.to_string(), host: Vec::new() });
                }
                // Damaged, or another build's: compiled again, and replaced.
                Err(_) => _ = std::fs::remove_file(&lib),
            }
        }
        crate::store::count(false);
        // The CPU's entry is written by the compiler, not `store::save`.
        crate::store::prune_once();
        {
            // A name of this compile's own: another thread or process may compile the same text meanwhile.
            let own = format!("{k}.{}.{}", std::process::id(), crate::store::unique());
            let src = dir.join(format!("{own}.cpp"));
            std::fs::write(&src, preprocessed_source).map_err(|e| format!("{}: {e}", src.display()))?;
            let tmp = dir.join(format!("{own}.{LIB_EXTENSION}"));
            // `-O0` last before `-o`: it overrides the flags' `-O1`.
            let (flags, out) = CXX_FLAGS.split_at(CXX_FLAGS.len() - 1);
            let o = std::process::Command::new(cxx)
                .args(flags)
                .args(strict_simd().then_some("-O0"))
                .args(sanitize())
                .args(out)
                .arg(&tmp)
                .arg(&src)
                .output()
                .map_err(|e| format!("{cxx}: {e}"))?;
            let _ = std::fs::remove_file(&src);
            // The linker's import library and exports file beside a Windows DLL: nothing links against it.
            for side in ["lib", "exp", "ilk"].iter().filter(|_| cfg!(windows)) {
                let _ = std::fs::remove_file(tmp.with_extension(side));
            }
            if !o.status.success() {
                let log = String::from_utf8_lossy(&o.stderr);
                let errors: Vec<&str> = log.lines().filter(|l| l.contains("error")).take(20).collect();
                return Err(format!("{cxx} compiling {file_name_to_appear_in_error_messages} for the CPU: {}", errors.join("\n")));
            }
            // Another process may have made it meanwhile: either is the same library. Its debug information (macOS's
            // `.dSYM`, Windows' `.pdb`, beside it) goes with it, where a debugger looks.
            let sym = |p: &std::path::Path| p.with_extension(if cfg!(windows) { "pdb" } else { "so.dSYM" });
            let _ = std::fs::rename(sym(&tmp), sym(&lib));
            if let Err(e) = std::fs::rename(&tmp, &lib) {
                // Windows replaces no library a process has loaded ("Access is denied"): another process made and
                // loaded this one meanwhile, the same library, which this process loads too.
                if !lib.exists() {
                    return Err(format!("{}: {e}", lib.display()));
                }
                let _ = std::fs::remove_file(&tmp);
                let _ = std::fs::remove_file(sym(&tmp));
            }
        }
        let opened = open_library(&lib)?;
        Ok(CpuComputeFunctionLibrary { code: Code::Compiled(opened), name: file_name_to_appear_in_error_messages.to_string(), host: Vec::new() })
    }

    /// The kernels `interpreter` runs, named `name` in errors.
    pub fn interpreted(interpreter: Arc<dyn CpuInterpreter>, name: &str) -> Self {
        CpuComputeFunctionLibrary { code: Code::Interpreted(interpreter), name: name.to_string(), host: Vec::new() }
    }

    /// This library, its kernels `host` names run as their Rust (`rerail_ukl_rust::kernels` of its source and
    /// defines), their arguments its rows (a compiled library's, or the interpreter's).
    pub fn with_host(mut self, host: Vec<(&'static str, rerail_ukl_rust::Kernel)>) -> Self {
        self.host = host;
        self
    }

    fn symbol(&self, name: &str) -> Result<*mut c_void, String> {
        match &self.code {
            Code::Compiled(lib) => {
                let p = lib.sym(name);
                if p.is_null() {
                    return Err(format!("{}: no {name}", self.name));
                }
                Ok(p)
            }
            Code::Interpreted(_) => Err(format!("{}: an interpreted library has no symbol {name}", self.name)),
        }
    }

    fn string(&self, name: &str) -> Result<String, String> {
        let p = self.symbol(name)?;
        // SAFETY: the shim's strings are NUL-terminated `const char[]`s.
        Ok(unsafe { CStr::from_ptr(p.cast::<c_char>()) }.to_string_lossy().into_owned())
    }

    /// An `args` structure's layout: its layout function called (`UKL_REFLECT_STRUCT`).
    fn struct_type(&self, ty: &str) -> Result<KernelBaseType, String> {
        if let Code::Interpreted(i) = &self.code {
            let (names, l) = i.layout(ty)?;
            return crate::rows::struct_type(ty, &names, &l);
        }
        let names = self.string(&format!("{ty}__ukl_fields")).map_err(|e| format!("{ty} is an ARGS row's type with no UKL_REFLECT_STRUCT: {e}"))?;
        let f = self.symbol(&format!("{ty}__ukl_layout"))?;
        let mut l = vec![0u64; crate::rows::layout_len(&names)];
        // SAFETY: the shim's layout function writes that many numbers.
        let f: extern "C" fn(*mut u64) = unsafe { std::mem::transmute(f) };
        f(l.as_mut_ptr());
        crate::rows::struct_type(ty, &names, &l)
    }

    /// The kernel `function_name`, with its arguments from its rows (`Name__ukl_params`, `Name__ukl_rows`).
    ///
    /// THE JOIN PROGRAM'S KERNELS (`rerail_ukl_rust::JOIN_KERNELS`) RUN ONLY AS THEIR SIMD RUST on the CPU, until the
    /// user says otherwise: one without Rust here is an error, never its UKL's build (a fallback that hid a 1000x
    /// slowdown). Every other kernel runs its Rust where it has it, else its UKL, as before.
    pub fn get_function(&self, _device: &CpuDevice, function_name: &str) -> Result<CpuComputeFunction, String> {
        if rerail_ukl_rust::JOIN_KERNELS.contains(&function_name) && !self.host.iter().any(|(n, _)| *n == function_name) {
            return Err(format!("{}: the join kernel {function_name} has no Rust (rerail_ukl_rust) for this source: the CPU runs the joins only as their SIMD Rust, never their UKL", self.name));
        }
        if let Code::Interpreted(i) = &self.code {
            let (text, rows) = i.rows(function_name)?;
            let (arguments, param_sizes) = crate::rows::arguments(function_name, &text, &rows, |ty| self.struct_type(ty))?;
            // Its Rust where it has it (`host`), its rows the interpreter's: no compiler's build at all.
            let entry = match self.host.iter().find(|(n, _)| *n == function_name) {
                Some(&(_, k)) => Run::Host(k),
                None => Run::Interpreted(i.clone()),
            };
            return Ok(CpuComputeFunction { entry, name: function_name.to_string(), arguments, param_sizes });
        }
        let entry = self.symbol(function_name)?;
        let text = self.string(&format!("{function_name}__ukl_params"))?;
        let n = crate::rows::split_top(&text).len() / 4 * 3;
        let rows = self.symbol(&format!("{function_name}__ukl_rows"))?;
        // SAFETY: the shim writes three numbers a row.
        let rows = unsafe { std::slice::from_raw_parts(rows.cast::<u64>(), n) }.to_vec();
        let (arguments, param_sizes) = crate::rows::arguments(function_name, &text, &rows, |ty| self.struct_type(ty))?;
        // SAFETY: the shim's entry has this signature.
        let entry: Entry = unsafe { std::mem::transmute(entry) };
        let entry = match self.host.iter().find(|(n, _)| *n == function_name) {
            Some(&(_, k)) => Run::Host(k),
            None => Run::Compiled(entry),
        };
        Ok(CpuComputeFunction { entry, name: function_name.to_string(), arguments, param_sizes })
    }
}

/// A launch, as the shim reads it (`__ukl_cpu_launch`).
#[repr(C)]
struct Launch {
    grid: [u32; 3],
    block: [u32; 3],
    shared: *mut u8,
    shared_bytes: u64,
    stacks: *mut u8,
    stack_bytes: u64,
    error: *mut c_char,
    error_bytes: u64,
    sched: *mut u8,
    sched_bytes: u64,
    tls_key: u64,
    resident: u32,
    pad: u32,
}

/// The scheduler's storage a root's thread gives each launch: more than the shim's (`__ukl_cpu_sched`, which checks).
const SCHED_BYTES: usize = 256 << 10;

/// The pthread key whose value on a thread is its running launch's scheduler (`__ukl_cpu_sched`; its running thread is
/// the scheduler's): the one thread-local every kernel library uses, read and written by the shim itself
/// (`pthread_getspecific`). A library has none of its own: macOS gives each loaded image's thread-locals a pthread
/// key, and a process runs out of them after a few hundred libraries. On Windows the key is a TLS index (`TlsAlloc`),
/// which the shim reads with `TlsGetValue`.
#[cfg(not(windows))]
fn tls_key() -> u64 {
    static KEY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *KEY.get_or_init(|| {
        let mut key: libc::pthread_key_t = 0;
        // SAFETY: a key made once for the process, with no destructor (its values are the launches', which outlive
        // no launch).
        let made = unsafe { libc::pthread_key_create(&mut key, None) };
        assert_eq!(made, 0, "the CPU backend's thread key: {}", std::io::Error::from_raw_os_error(made));
        key as u64
    })
}

#[cfg(windows)]
fn tls_key() -> u64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn TlsAlloc() -> u32;
    }
    /// `TlsAlloc`'s answer when the process has no index left.
    const TLS_OUT_OF_INDEXES: u32 = u32::MAX;
    static KEY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *KEY.get_or_init(|| {
        // SAFETY: an index allocated once for the process and never freed (its values are the launches').
        let key = unsafe { TlsAlloc() };
        assert_ne!(key, TLS_OUT_OF_INDEXES, "the CPU backend's thread key: {}", std::io::Error::last_os_error());
        u64::from(key)
    })
}

/// The threads the CPU runs at once across a launch's groups: its resident groups are these over a group's threads
/// (at most 64), so a persistent grid of up to that many groups meets its barriers (`ukl_cpu_shim.h`).
const RESIDENT_THREADS: usize = 8192;

/// The groups of `threads` threads the CPU runs at once.
pub fn resident_groups(threads: usize) -> usize {
    (RESIDENT_THREADS / threads.max(1)).clamp(1, 64)
}

/// How a kernel runs: its compiled entry, or its library's interpreter.
#[derive(Clone)]
enum Run {
    Compiled(Entry),
    Interpreted(Arc<dyn CpuInterpreter>),
    /// Its source's Rust (`rerail_ukl_rust`): a group at a time, each its threads in lanes.
    Host(rerail_ukl_rust::Kernel),
}

/// A kernel's entry: a pointer to each argument's bytes, and the launch; 0, or 1 with the launch's error written.
type Entry = extern "C" fn(*const *const c_void, *const Launch) -> i32;

/// A kernel of a library, with its arguments (`MetalComputeFunction`).
pub struct CpuComputeFunction {
    entry: Run,
    pub name: String,
    arguments: Vec<GridComputeFunctionArgument>,
    param_sizes: Vec<usize>,
}

impl CpuComputeFunction {
    pub fn get_argument_info(&self) -> &[GridComputeFunctionArgument] {
        &self.arguments
    }
}

/// An operation of a queue, run on its root's thread.
type Op = Box<dyn FnOnce(&mut Worker) -> Result<(), String> + Send>;

/// Work a flush handed over, and where its completion goes.
struct Batch {
    ops: Vec<Op>,
    done: Arc<Done>,
}

#[derive(Default)]
struct Done {
    result: Mutex<Option<(Result<(), String>, f64)>>,
    cv: Condvar,
}

/// The root's thread's own: the threads' stacks, kept across launches.
struct Worker {
    stacks: Option<crate::os::Stacks>,
    /// Its threads for a Rust launch's groups (`Helpers`), made at its first launch of many.
    helpers: Option<Helpers>,
    page: usize,
    sched: Vec<u64>,
    /// Its work runs in its flush (`CpuQueueRoot::inline`): a host signal it waits for must have come.
    inline: bool,
}

impl Worker {
    fn helpers(&mut self) -> &Helpers {
        self.helpers.get_or_insert_with(Helpers::new)
    }

    /// Stacks for `n` threads, each `STACK_BYTES` with a guard page below it; their base and stride.
    fn stacks(&mut self, n: usize) -> (*mut u8, usize) {
        let stride = STACK_BYTES + self.page;
        if self.stacks.as_ref().is_none_or(|s| s.len() < n * stride) {
            // The old ones first: both at once could be more than the system has.
            self.stacks = None;
            self.stacks = Some(crate::os::Stacks::new(n.max(64), stride).expect("no memory for the CPU backend's thread stacks"));
        }
        (self.stacks.as_ref().expect("made above").base(), stride)
    }
}

/// What a queue's work goes to (`metal::CommandQueue`): a thread that runs the work its queues flush, in order; or
/// (`inline`) the flushing thread itself, its work done when the flush returns.
#[derive(Clone)]
pub struct CpuQueueRoot(Root);

#[derive(Clone)]
enum Root {
    Thread(Arc<Mutex<mpsc::Sender<Batch>>>),
    /// The workers between flushes (a flush takes one, or makes one, and gives it back): each flush's on its own
    /// thread, so the flushing threads' work runs side by side, as each one's caller's.
    Inline(Arc<Mutex<Vec<Worker>>>),
}

impl Worker {
    fn new() -> Worker {
        Worker { stacks: None, helpers: None, page: crate::os::page_bytes(), sched: vec![0; SCHED_BYTES / 8], inline: false }
    }

    /// The ops of a batch in order, the first error stopping them, and the seconds they took.
    fn run(&mut self, ops: Vec<Op>) -> (Result<(), String>, f64) {
        let t = std::time::Instant::now();
        let mut r = Ok(());
        for op in ops {
            if r.is_ok() {
                r = op(self);
            }
        }
        (r, t.elapsed().as_secs_f64())
    }
}

impl CpuQueueRoot {
    /// A root whose work runs on the thread that flushes it, in the flush (the engine's CPU joins': each job's
    /// launches on its own thread, beside the others' as the machine's pool runs them). Its work cannot wait for a
    /// host signal that comes after its flush: such a wait fails.
    pub fn inline(_device: CpuDevice) -> CpuQueueRoot {
        CpuQueueRoot(Root::Inline(Arc::default()))
    }

    pub fn new(_device: CpuDevice) -> CpuQueueRoot {
        let (tx, rx) = mpsc::channel::<Batch>();
        std::thread::Builder::new()
            .name("rerail-cpu-queue".into())
            .stack_size(8 << 20)
            .spawn(move || {
                let mut w = Worker::new();
                for b in rx {
                    *b.done.result.lock().unwrap() = Some(w.run(b.ops));
                    b.done.cv.notify_all();
                }
            })
            .expect("the CPU queue's thread");
        CpuQueueRoot(Root::Thread(Arc::new(Mutex::new(tx))))
    }
}

/// A queue of operations (`MetalComputeQueue`): launches, copies and fills, run in order on its root's thread once
/// flushed. `finish` flushes and waits.
pub struct CpuComputeQueue {
    root: CpuQueueRoot,
    ops: RefCell<Vec<Op>>,
    /// The buffers made resident (`CpuBindContext::use_buffer`) for the work not yet flushed: kept until that work has
    /// run, as Metal's `useResource` holds for its encoder's life. A span of residency is a submission (`flushes`).
    resident: RefCell<Vec<CpuBuffer>>,
    flushes: std::cell::Cell<u64>,
}

impl CpuComputeQueue {
    pub fn new(root: &CpuQueueRoot) -> Self {
        CpuComputeQueue { root: root.clone(), ops: Default::default(), resident: Default::default(), flushes: Default::default() }
    }

    /// Its submissions so far: a buffer made resident stays resident for every launch of the work until the next
    /// (`ComputeQueue::residency_span`).
    pub fn flushes(&self) -> u64 {
        self.flushes.get()
    }

    pub fn new_bind_context<'a>(&'a self, function: &'a CpuComputeFunction) -> CpuBindContext<'a> {
        CpuBindContext { queue: self, function, params: vec![Vec::new(); function.param_sizes.len()], shared: 0, keep: Vec::new() }
    }

    fn push(&self, op: impl FnOnce(&mut Worker) -> Result<(), String> + Send + 'static) {
        self.ops.borrow_mut().push(Box::new(op));
    }

    /// `enqueueCopyFromHost`: the bytes are taken now, and copied into `dst` at `dst_offset` in queue order.
    pub fn enqueue_copy_from_host(&self, dst: &CpuBuffer, dst_offset: u64, bytes: &[u8]) {
        assert!(dst_offset + bytes.len() as u64 <= dst.length(), "a copy past its buffer's end");
        let (dst, bytes) = (dst.clone(), bytes.to_vec());
        self.push(move |_| {
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.contents().cast::<u8>().add(dst_offset as usize), bytes.len()) };
            Ok(())
        });
    }

    /// `enqueueFillArray`: `count` copies of `value` into `dst` from element `offset` (all of it when `None`).
    pub fn enqueue_fill_array<T: crate::Pod>(&self, dst: &CpuBuffer, value: &T, offset: usize, count: Option<usize>) {
        let size = std::mem::size_of::<T>();
        let count = count.unwrap_or(dst.length() as usize / size - offset);
        let one = unsafe { std::slice::from_raw_parts((value as *const T).cast::<u8>(), size) };
        let bytes: Vec<u8> = one.iter().copied().cycle().take(count * size).collect();
        self.enqueue_copy_from_host(dst, (offset * size) as u64, &bytes);
    }

    /// `enqueueCopyBetweenDeviceRegions`.
    pub fn enqueue_copy_between_device_regions(&self, src: &CpuBuffer, dst: &CpuBuffer, src_offset: u64, dst_offset: u64, length: u64) {
        assert!(src_offset + length <= src.length() && dst_offset + length <= dst.length(), "a copy past its buffer's end");
        let (src, dst) = (src.clone(), dst.clone());
        self.push(move |_| {
            unsafe { std::ptr::copy(src.contents().cast::<u8>().add(src_offset as usize), dst.contents().cast::<u8>().add(dst_offset as usize), length as usize) };
            Ok(())
        });
    }

    /// Holds the root's later work until the host signals `event` with `value` or more (Metal's `encodeWaitForEvent`).
    pub fn wait_for_event(&self, event: &CpuSharedEvent, value: u64) {
        let event = event.clone();
        self.push(move |w| {
            if w.inline && event.signaled_value() < value {
                return Err(format!("a wait for a host signal ({value}) in work that runs as it is flushed, before it"));
            }
            event.wait_for(value);
            Ok(())
        });
    }

    /// The work so far, handed to the root's thread; its event.
    pub fn flush(&mut self) -> CpuComputeEvent {
        let done = Arc::new(Done::default());
        let mut ops = std::mem::take(&mut *self.ops.borrow_mut());
        // The submission's resident buffers, kept until its last work has run.
        let resident = std::mem::take(&mut *self.resident.borrow_mut());
        if !resident.is_empty() {
            ops.push(Box::new(move |_| {
                drop(resident);
                Ok(())
            }));
        }
        self.flushes.set(self.flushes.get() + 1);
        match &self.root.0 {
            Root::Thread(tx) => tx.lock().unwrap().send(Batch { ops, done: done.clone() }).expect("the CPU queue's thread is gone"),
            Root::Inline(workers) => {
                let mut w = workers.lock().unwrap().pop().unwrap_or_else(Worker::new);
                w.inline = true;
                *done.result.lock().unwrap() = Some(w.run(ops));
                workers.lock().unwrap().push(w);
            }
        }
        CpuComputeEvent { done }
    }

    pub fn finish(mut self) -> Result<(), String> {
        self.flush().await_()
    }
}

/// The work a queue flushed (`MetalComputeEvent`).
pub struct CpuComputeEvent {
    done: Arc<Done>,
}

impl CpuComputeEvent {
    /// Waits for the work to complete; its first error, if it had one.
    pub fn await_(&self) -> Result<(), String> {
        let mut g = self.done.result.lock().unwrap();
        while g.is_none() {
            g = self.done.cv.wait(g).unwrap();
        }
        let (r, s) = g.as_ref().unwrap();
        CPU_NANOS.fetch_add((s * 1e9) as u64, Ordering::Relaxed);
        r.clone()
    }

    pub fn is_complete(&self) -> bool {
        self.done.result.lock().unwrap().is_some()
    }

    /// The seconds the work took on the root's thread (the work must have completed).
    pub fn gpu_seconds(&self) -> f64 {
        self.done.result.lock().unwrap().as_ref().map_or(0.0, |(_, s)| *s)
    }
}

/// A launch's threadgroups: given, or three u32s at a host address read when it runs (an indirect launch).
#[derive(Clone, Copy)]
enum Grid {
    Fixed([u32; 3]),
    Indirect(usize),
}

/// The bind context of one launch: each parameter's bytes, the threadgroup memory its rows take, and the buffers it
/// binds (kept until it has run).
/// The groups a Rust launch has at least for the pool's threads to run them (`Run::Host`), and the groups a task of
/// theirs takes at least.
const POOL_GROUPS: u64 = 32;
/// The groups from which an inline flush's launch (`CpuQueueRoot::inline`, the engine's CPU joins) is split across
/// the engine's pool. Its thread is one of that pool's, beside the other strata's: a smaller launch handed to the pool
/// wakes its idle threads, which spin before they sleep again, and gains no wall. The data layer's 57 rules over 50
/// files, every inline launch of 32 groups or more split: 17.3-18.9 s user, 3.9-4.8 s sys; from 4096: 16.7 s, 2.6 s;
/// none split: 16.3-16.7 s, 2.1 s; the wall the same (7.1-8.7 s against 7.2-7.5 s).
const INLINE_POOL_GROUPS: u64 = 4096;
const POOL_TASK_GROUPS: u64 = 4;

/// Threads that run a Rust launch's groups beside its queue's thread (`Run::Host`, a root's thread's `Worker`):
/// parked until a launch has tasks for them, one woken a task, parked again once its groups are all handed out. A
/// pool whose threads spin between jobs spun through a recursive stratum's thousands of launches (the closure's
/// profile: 12,055 samples of `swtch_pri` against about 3,000 of its kernels').
struct Helpers {
    shared: Arc<HelpShared>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

struct HelpShared {
    state: Mutex<HelpState>,
    wake: Condvar,
    idle: Condvar,
}

struct HelpState {
    /// The launch its threads help with, and its number (a thread takes each one once).
    job: Option<HelpJob>,
    seq: u64,
    /// The threads in the job now: it ends when they are none.
    active: usize,
    panic: Option<String>,
    quit: bool,
}

#[derive(Clone, Copy)]
struct HelpJob {
    /// The launch's group, by number; its groups, and the next one not handed out.
    run: *const (dyn Fn(u64) + Sync),
    groups: u64,
    next: *const AtomicU64,
}

// SAFETY: the job's closure is `Sync`, and the launch outlives it: `Helpers::run` returns once no thread is in it.
unsafe impl Send for HelpJob {}

impl HelpJob {
    /// Its groups' tasks, until none is left to hand out.
    fn take(&self) {
        // SAFETY: as `HelpJob`'s: alive while a thread is in the job.
        let (run, next) = unsafe { (&*self.run, &*self.next) };
        loop {
            let i = next.fetch_add(POOL_TASK_GROUPS, Ordering::Relaxed);
            if i >= self.groups {
                return;
            }
            for g in i..(i + POOL_TASK_GROUPS).min(self.groups) {
                run(g);
            }
        }
    }
}

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

impl Helpers {
    /// As many threads as the engine's pool has, less the queue's own.
    fn new() -> Helpers {
        let shared = Arc::new(HelpShared { state: Mutex::new(HelpState { job: None, seq: 0, active: 0, panic: None, quit: false }), wake: Condvar::new(), idle: Condvar::new() });
        let threads = (1..rayon::current_num_threads().max(1))
            .map(|_| {
                let sh = Arc::clone(&shared);
                std::thread::Builder::new()
                    .name("rerail-cpu-groups".into())
                    .stack_size(8 << 20)
                    .spawn(move || Helpers::serve(&sh))
                    .expect("the CPU queue's group threads")
            })
            .collect();
        Helpers { shared, threads }
    }

    fn serve(sh: &HelpShared) {
        let mut seen = 0;
        let mut s = sh.state.lock().unwrap();
        loop {
            if s.quit {
                return;
            }
            match s.job {
                Some(job) if s.seq != seen => {
                    seen = s.seq;
                    s.active += 1;
                    drop(s);
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.take()));
                    s = sh.state.lock().unwrap();
                    if let Err(p) = r {
                        s.panic.get_or_insert_with(|| panic_text(&*p));
                    }
                    s.active -= 1;
                    if s.active == 0 {
                        sh.idle.notify_all();
                    }
                }
                _ => s = sh.wake.wait(s).unwrap(),
            }
        }
    }

    /// `run` of each of `groups` groups, on this thread and as many of its threads as its tasks keep busy; once
    /// every group has run. A group's panic is resumed here.
    fn run(&self, groups: u64, run: &(dyn Fn(u64) + Sync)) {
        let next = AtomicU64::new(0);
        // SAFETY: the job is gone and no thread is in it before this returns, so `run` and `next` outlive it.
        let run: &'static (dyn Fn(u64) + Sync) = unsafe { std::mem::transmute::<&(dyn Fn(u64) + Sync), &'static (dyn Fn(u64) + Sync)>(run) };
        let job = HelpJob { run, groups, next: &next };
        {
            let mut s = self.shared.state.lock().unwrap();
            s.job = Some(job);
            s.seq += 1;
        }
        let wake = (groups.div_ceil(POOL_TASK_GROUPS) - 1).min(self.threads.len() as u64);
        for _ in 0..wake {
            self.shared.wake.notify_one();
        }
        let mine = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.take()));
        let theirs = {
            let mut s = self.shared.state.lock().unwrap();
            s.job = None;
            while s.active > 0 {
                s = self.shared.idle.wait(s).unwrap();
            }
            s.panic.take()
        };
        if let Err(p) = mine {
            std::panic::resume_unwind(p);
        }
        if let Some(why) = theirs {
            panic!("{why}");
        }
    }
}

impl Drop for Helpers {
    fn drop(&mut self) {
        self.shared.state.lock().unwrap().quit = true;
        self.shared.wake.notify_all();
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// A Rust launch's arguments (`Run::Host`), read by its groups on the pool's threads: the addresses of the launch's
/// bound rows and of the shim's two words, which the launch keeps until its last group has run.
struct Argv(Vec<*const u8>);

// SAFETY: read only, by the launch's groups, while the launch holds what each address names.
unsafe impl Sync for Argv {}

pub struct CpuBindContext<'a> {
    queue: &'a CpuComputeQueue,
    function: &'a CpuComputeFunction,
    params: Vec<Vec<u64>>,
    shared: u64,
    keep: Vec<CpuBuffer>,
}

fn words(bytes: &[u8]) -> Vec<u64> {
    let mut w = vec![0u64; bytes.len().div_ceil(8).max(1)];
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), w.as_mut_ptr().cast::<u8>(), bytes.len()) };
    w
}

impl CpuBindContext<'_> {
    pub fn set_primitive(&mut self, arg_num: u64, bytes: &[u8]) {
        let want = self.function.param_sizes[arg_num as usize];
        assert_eq!(bytes.len(), want, "{}: argument {arg_num} is {want} bytes, given {}", self.function.name, bytes.len());
        self.params[arg_num as usize] = words(bytes);
    }

    pub fn set_buffer(&mut self, arg_num: u64, buffer: &CpuBuffer) {
        self.keep.push(buffer.clone());
        self.params[arg_num as usize] = vec![buffer.device_address()];
    }

    pub fn set_buffer_at(&mut self, arg_num: u64, buffer: &CpuBuffer, offset: u64) -> Result<(), String> {
        self.keep.push(buffer.clone());
        self.params[arg_num as usize] = vec![buffer.device_address() + offset];
        Ok(())
    }

    pub fn set_thread_group_memory(&mut self, arg_num: u64, n_bytes: u64) {
        let at = self.shared.next_multiple_of(16);
        self.shared = at + n_bytes;
        self.params[arg_num as usize] = vec![at];
    }

    pub fn launch(&mut self, grid: &[u64], block: &[u64]) -> Result<(), String> {
        let d = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(1) as u32;
        self.launch_of(Grid::Fixed([d(grid, 0), d(grid, 1), d(grid, 2)]), block)
    }

    pub fn use_buffer(&mut self, buffer: &CpuBuffer) {
        // Kept for the submission, not this launch alone: the launches after it in the submission use it too.
        self.queue.resident.borrow_mut().push(buffer.clone());
    }

    /// The counts are read when the launch runs, after the work before it (the root runs a queue's work in order).
    pub fn launch_indirect(&mut self, groups: &CpuBuffer, offset: u64, _max_groups: &[u64], block: &[u64]) -> Result<(), String> {
        self.keep.push(groups.clone());
        self.launch_of(Grid::Indirect(groups.contents() as usize + offset as usize), block)
    }

    fn launch_of(&mut self, grid: Grid, block: &[u64]) -> Result<(), String> {
        let f = self.function;
        if let Some(i) = self.params.iter().position(|p| p.is_empty()) {
            let name = f.arguments.iter().find(|a| a.compute_function_arg_index == i as u64).map_or("?", |a| a.name.as_str());
            return Err(format!("{}: argument {name} was not bound", f.name));
        }
        let d = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(1) as u32;
        let block = [d(block, 0), d(block, 1), d(block, 2)];
        if matches!(grid, Grid::Fixed(g) if g.contains(&0)) || block.contains(&0) {
            return Ok(());
        }
        let threads = block.iter().map(|&b| b as usize).product::<usize>();
        let (entry, name, shared) = (f.entry.clone(), f.name.clone(), self.shared);
        let params = std::mem::take(&mut self.params);
        self.params = vec![Vec::new(); params.len()];
        let keep = std::mem::take(&mut self.keep);
        // The launching thread's stratum (`stage_prof`, a measurement aid): the tag the threads running its groups take.
        let tag = rerail_ukl_rust::stage_prof::tag();
        self.queue.push(move |w| {
            let _keep = keep;
            let grid = match grid {
                Grid::Fixed(g) => g,
                // SAFETY: three u32s of a buffer this launch keeps, written (if at all) by the work before it.
                Grid::Indirect(at) => unsafe { std::ptr::read_volatile(at as *const [u32; 3]) },
            };
            if grid.contains(&0) {
                return Ok(());
            }
            let entry = match entry {
                Run::Compiled(e) => e,
                Run::Interpreted(i) => return i.launch(&name, &params, grid, block, shared).map_err(|e| format!("{name} on the CPU: {e}")),
                Run::Host(k) => {
                    // Its threadgroup memory is its own (`tg`, its `SHARED` rows'): a row of the launch's has no place.
                    if shared != 0 {
                        return Err(format!("{name} on the CPU: its Rust takes no threadgroup row of the launch's"));
                    }
                    // The shim's two arguments past the kernel's: no groups' counts (the device read them), and the
                    // first group's position 0.
                    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
                    let mut argv: Vec<*const u8> = params.iter().map(|p| p.as_ptr().cast::<u8>()).collect();
                    argv.extend([(&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
                    // A kernel's panic is its launch's error: the queue's thread goes on, and its waiters hear of it.
                    // Its groups run across the cores, in no order, as a GPU runs them: what one group writes that
                    // another reads is written atomically, as in the kernel's UKL (the join program's claims, counters,
                    // arena and `ctl`, decision 0648), and no group waits on another.
                    let argv = &Argv(argv);
                    let groups = grid.iter().map(|&g| u64::from(g)).product::<u64>();
                    let one = |i: u64| {
                        let (x, rest) = ((i % u64::from(grid[0])) as u32, i / u64::from(grid[0]));
                        let (y, z) = ((rest % u64::from(grid[1])) as u32, (rest / u64::from(grid[1])) as u32);
                        let l = rerail_ukl_rust::Launch { group: [x, y, z], block, groups: grid };
                        // SAFETY: `argv` holds the kernel's arguments as its rows bound them (each buffer's address,
                        // each value's bytes), and the shim's two; it outlives the launch's groups.
                        let was = rerail_ukl_rust::stage_prof::set_tag(tag);
                        unsafe { k(argv.0.as_ptr(), &l) };
                        rerail_ukl_rust::stage_prof::set_tag(was);
                    };
                    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        // A launch of few groups on this thread: waking the pool's threads for it costs more than its
                        // groups (a recursive stratum's rounds are thousands of launches of a few groups each).
                        if groups < POOL_GROUPS {
                            (0..groups).for_each(one);
                        } else if w.inline && groups < INLINE_POOL_GROUPS {
                            // On the flushing thread, one of the engine's pool's: the cores are its strata's.
                            (0..groups).for_each(one);
                        } else if w.inline {
                            // A launch of many groups on the flushing thread: the pool's other threads take its tasks
                            // as they are free.
                            use rayon::prelude::*;
                            (0..groups as usize).into_par_iter().with_min_len(POOL_TASK_GROUPS as usize).for_each(|i| one(i as u64));
                        } else {
                            w.helpers().run(groups, &one);
                        }
                    }));
                    return ran.map_err(|p| {
                        let why = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                        format!("{name} on the CPU: its Rust panicked: {why}")
                    });
                }
            };
            let groups = grid.iter().map(|&g| g as usize).product::<usize>();
            let resident = resident_groups(threads).min(groups);
            let slot = (shared as usize).div_ceil(16) * 16;
            let mut local = vec![0u128; (slot * resident).div_ceil(16).max(1)];
            // A stack for each thread of each resident group, and, past one group, one for each group's own coroutine.
            let (stacks, stride) = w.stacks(threads * resident + if resident > 1 { resident } else { 0 });
            let mut error = vec![0 as c_char; 1024];
            let ptrs: Vec<*const c_void> = params.iter().map(|p| p.as_ptr().cast::<c_void>()).collect();
            let launch = Launch {
                grid,
                block,
                shared: local.as_mut_ptr().cast(),
                shared_bytes: slot as u64,
                stacks,
                stack_bytes: stride as u64,
                error: error.as_mut_ptr(),
                error_bytes: error.len() as u64,
                sched: w.sched.as_mut_ptr().cast(),
                sched_bytes: SCHED_BYTES as u64,
                tls_key: tls_key(),
                resident: resident as u32,
                pad: 0,
            };
            if entry(ptrs.as_ptr(), &launch) != 0 {
                let e = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
                return Err(format!("{name} on the CPU: {e}"));
            }
            Ok(())
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kernel of `text` compiled for the CPU, apart from the process's device (these tests run whatever
    /// `RERAIL_GPU` is).
    fn compile(name: &str, text: &str) -> Option<(CpuDevice, CpuComputeFunctionLibrary)> {
        let Some(device) = CpuDevice::system_default() else {
            eprintln!("no C++ compiler: skipped");
            return None;
        };
        let path = format!("/<tests>/{name}");
        let source = rerail_ukl::Preprocess::new(rerail_ukl::Backend::Cpu).file(&path, text).run(&path).unwrap_or_else(|e| panic!("{e}"));
        Some((device, CpuComputeFunctionLibrary::compile_from_source(&device, &source, name).unwrap_or_else(|e| panic!("{e}"))))
    }

    const KERNELS: &str = r#"
#include <ukl/backend.h>
#include <ukl/simd.h>

struct Args {
    uint32_t n;
};
UKL_REFLECT_STRUCT(Args, n)

// Each thread's value through threadgroup memory and a barrier, then summed across its SIMD group by shuffles.
UKL_DEFINE_KERNEL(t, t_group,
                  ARGS,     Args,     args, ,
                  RWBUFFER, uint32_t, out,  "[n]",
                  RWLOCAL,  uint32_t, tmp,  "[64]",
                  LID0,     uint32_t, lid,  ,
                  LSZ0,     uint32_t, lsz,  ,
                  TGID0,    uint32_t, g,    ,
                  LANE,     uint32_t, lane, )
{
    tmp[lid] = g * 1000u + lid;
    ukl_tg_barrier();
    uint32_t v = tmp[lsz - 1u - lid];
    for (uint32_t d = 16u; d > 0u; d >>= 1u)
        v += ukl_sg_shuffle_xor(v, d);
    out[g * lsz + lid] = v;
}

// Lane 0 ends straight after a reduction: the CPU runs a group's lanes one after another, so the others read the
// reduction's values after lane 0 is done, and it is in the reduction still.
UKL_DEFINE_KERNEL(t, t_ends_after,
                  RWBUFFER, uint32_t, out, "[32]",
                  LID0,     uint32_t, lid, )
{
    uint32_t m = ukl_sg_min(lid == 0u ? 7u : 100u + lid);
    if (lid == 0u)
        return;
    out[lid] = m;
}

// A SIMD group split: half its lanes at a threadgroup barrier, half at a shuffle that needs them all.
UKL_DEFINE_KERNEL(t, t_divergent,
                  RWBUFFER, uint32_t, out, "[1]",
                  LID0,     uint32_t, lid, )
{
    if (lid < 16u)
        ukl_tg_barrier();
    else
        out[0] = ukl_sg_shuffle_xor(lid, 1u);
}
"#;

    fn run(device: &CpuDevice, f: &CpuComputeFunction, out: &CpuBuffer, args: Option<u32>, grid: u64, block: u64) -> Result<(), String> {
        let root = CpuQueueRoot::new(*device);
        let q = CpuComputeQueue::new(&root);
        let mut ctx = q.new_bind_context(f);
        for a in f.get_argument_info() {
            match a.name.as_str() {
                "args" => ctx.set_primitive(a.compute_function_arg_index, &args.unwrap().to_ne_bytes()),
                "out" => ctx.set_buffer(a.compute_function_arg_index, out),
                "tmp" => ctx.set_thread_group_memory(a.compute_function_arg_index, block * 4),
                n => panic!("{n}"),
            }
        }
        ctx.launch(&[grid], &[block])?;
        q.finish()
    }

    /// A kernel's Rust (`with_host`) runs in place of the compiler's build: each group in turn, its arguments the
    /// library's rows bound (here `out`'s address), then the shim's two.
    #[test]
    fn a_kernel_with_rust_runs_its_rust() {
        unsafe fn host(argv: *const *const u8, l: &rerail_ukl_rust::Launch) {
            let out = unsafe { (*argv.add(0) as *const *mut u32).read_unaligned() };
            let counts = unsafe { (*argv.add(1) as *const *const u32).read_unaligned() };
            let first = unsafe { (*argv.add(2) as *const u32).read_unaligned() };
            for lid in 0..l.block[0] {
                let i = l.group[0] * l.block[0] + lid;
                unsafe { out.add(i as usize).write(1000 + i + first + u32::from(!counts.is_null())) };
            }
        }
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let lib = lib.with_host(vec![("t_ends_after", host)]);
        let f = lib.get_function(&device, "t_ends_after").unwrap();
        let out = alloc_uninitialized_array_sync::<u32>(&device, 64);
        run(&device, &f, &out, None, 2, 32).unwrap();
        assert_eq!(transfer_to_host_sync::<u32>(&out, 64), (1000..1064).collect::<Vec<u32>>());
        // A kernel of the library without Rust: its compiled build.
        let g = lib.get_function(&device, "t_group").unwrap();
        assert!(matches!(g.entry, Run::Compiled(_)));
    }

    /// A join kernel (`rerail_ukl_rust::JOIN_KERNELS`) without Rust is refused, never its UKL's build; any other
    /// kernel without Rust keeps its compiled build.
    #[test]
    fn a_join_kernel_without_rust_is_refused() {
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let e = lib.get_function(&device, "join_phase").err().expect("a join kernel without Rust refused");
        assert!(e.contains("join kernel join_phase has no Rust"), "{e}");
        assert!(matches!(lib.get_function(&device, "t_group").unwrap().entry, Run::Compiled(_)));
    }

    /// A kernel's Rust keeps its threadgroup memory itself: a launch that gives it a threadgroup row is refused.
    #[test]
    fn a_kernel_with_rust_takes_no_threadgroup_row() {
        unsafe fn host(_: *const *const u8, _: &rerail_ukl_rust::Launch) {}
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let lib = lib.with_host(vec![("t_group", host)]);
        let f = lib.get_function(&device, "t_group").unwrap();
        let out = alloc_uninitialized_array_sync::<u32>(&device, 64);
        let e = run(&device, &f, &out, Some(64), 1, 64).unwrap_err();
        assert!(e.contains("no threadgroup row"), "{e}");
    }

    /// Threadgroup memory, a barrier and SIMD-group shuffles give each thread what a GPU gives it.
    #[test]
    fn a_threadgroup_runs_as_on_a_gpu() {
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let f = lib.get_function(&device, "t_group").unwrap();
        let (grid, block) = (3u32, 64u32);
        let out = alloc_uninitialized_array_sync::<u32>(&device, (grid * block) as usize);
        run(&device, &f, &out, Some(grid * block), grid as u64, block as u64).unwrap();
        let got = transfer_to_host_sync::<u32>(&out, (grid * block) as usize);
        for g in 0..grid {
            for lid in 0..block {
                // The SIMD group's 32 values, each read from the mirrored thread.
                let first = lid / 32 * 32;
                let want: u32 = (first..first + 32).map(|l| g * 1000 + block - 1 - l).sum();
                assert_eq!(got[(g * block + lid) as usize], want, "group {g}, thread {lid}");
            }
        }
    }

    /// A lane that ends after a SIMD-group reduction is in it for the lanes that read it after: each lane's minimum
    /// is lane 0's 7, not the least of the lanes from it on.
    #[test]
    fn a_lane_done_after_a_reduction_is_in_it() {
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let f = lib.get_function(&device, "t_ends_after").unwrap();
        let out = alloc_uninitialized_array_sync::<u32>(&device, 32);
        run(&device, &f, &out, None, 1, 32).unwrap();
        let got = transfer_to_host_sync::<u32>(&out, 32);
        assert_eq!(&got[1..], &[7u32; 31][..]);
    }

    /// A barrier no thread can pass is an error that says who waits where, not a hang.
    #[test]
    fn a_barrier_no_thread_can_pass_is_an_error() {
        let Some((device, lib)) = compile("t.uglykl", KERNELS) else { return };
        let f = lib.get_function(&device, "t_divergent").unwrap();
        let out = alloc_uninitialized_array_sync::<u32>(&device, 1);
        let e = run(&device, &f, &out, None, 1, 64).unwrap_err();
        assert!(e.contains("no barrier can be passed"), "{e}");
        assert!(e.contains("threads 0 to 15 at a threadgroup barrier;") && e.contains("threads 16 to 31 at a SIMD-group operation;"), "{e}");
        assert!(!e.contains("thread 32 ") && !e.contains("threads 32 "), "the second SIMD group's shuffle passed, and it returned: {e}");
    }
}
