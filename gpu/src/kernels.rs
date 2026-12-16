//! Kernels compiled at run time from UKL source (decision 0440 §4, §5): the text preprocessed in-process for the
//! process's device (`rerail_ukl`, with the UKL library on its include path), compiled by the device's compiler (the
//! Metal front end, NVRTC for the device's architecture), once a process per program; and a launch whose arguments
//! are bound by their names in the kernel's rows.

use crate::compute_kernel_grid::GridBindContext;
use crate::device::{alloc_uninitialized_array_sync, transfer_to_host_sync, Buffer, BufferRef, ComputeFunction, ComputeFunctionLibrary, ComputeQueue};
use crate::{Pod, Preprocessing};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex, OnceLock};

/// What a non-blocking lookup (`ready_program`, `ready_function`) does when a kernel is not compiled yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompileMode {
    /// Compile it on the caller's thread, and return it.
    Wait,
    /// Return `None`, and compile it on a background thread of this process; a later lookup finds it.
    Background,
    /// Return `None`, and defer compilation to maintenance / ahead-of-time compilation.
    Defer,
}

/// Machine-scoped compile mode (`set_mode`; decision 0442).
#[derive(Default)]
struct ModeSet(Mutex<Option<CompileMode>>);

/// The active compile mode: `RERAIL_KERNEL_COMPILE` or `RERAIL_METAL_COMPILE`, else what `set_mode` set on the
/// current machine, else `Wait`.
pub fn mode() -> CompileMode {
    for var in ["RERAIL_KERNEL_COMPILE", "RERAIL_METAL_COMPILE"] {
        match std::env::var(var).as_deref() {
            Ok("wait") => return CompileMode::Wait,
            Ok("background") => return CompileMode::Background,
            Ok("defer") => return CompileMode::Defer,
            _ => {}
        }
    }
    rerail_context::machine::<ModeSet>().0.lock().unwrap_or_else(|p| p.into_inner()).unwrap_or(CompileMode::Wait)
}

/// Sets the compile mode for runs on `machine`; environment variables still take precedence.
pub fn set_mode(machine: &rerail_context::Machine, mode: CompileMode) {
    *machine.get::<ModeSet>().0.lock().unwrap_or_else(|p| p.into_inner()) = Some(mode);
}


/// `text`, a UKL source named `name`, preprocessed for the process's device.
pub fn preprocess(name: &str, text: &str) -> Result<String, String> {
    preprocess_with(name, text, &[])
}

/// `text` preprocessed for the process's device with `defines` (a specialization: `program_with`).
pub fn preprocess_with(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<String, String> {
    preprocess_for(&crate::shared::get().ok_or("no device")?.device.target(), name, text, defines)
}

/// `text` preprocessed for `target` with `defines`: what a device of the target prepares (decision 0645).
pub fn preprocess_for(target: &rerail_ukl::Target, name: &str, text: &str, defines: &[(&str, &str)]) -> Result<String, String> {
    let path = format!("/<kernels>/{name}");
    let mut p = target.preprocess().file(&path, text);
    // A device that does not share plain data within a dispatch, as a test makes one (`shares_within_dispatch`).
    if !rerail_device::device::shares_within_dispatch() {
        p = p.define("UKL_SHARE_OFF", Some("1"));
    }
    for (n, v) in defines {
        p = p.define(n, Some(v));
    }
    p.run(&path).map_err(|e| e.to_string())
}

/// Where a kernel compiled ahead of time for `target` from the text `source` (prepared for a target) is shipped:
/// `<dir>/gpu/<target>/<key>.<form>`, the key of the target's name and the text (decision 0645 §4). A device looks
/// up its own text under each target it runs (`Target::runs`), so another target's code is taken only where it was
/// compiled from the device's very text. The compile's options are the backend's fixed ones (`compile_offline`'s
/// and the device's own compile's alike).
pub fn shipped_path(dir: &std::path::Path, target: &rerail_ukl::Target, source: &str) -> Option<std::path::PathBuf> {
    let form = target.form()?;
    let key = rerail_device::store::key(&[b"shipped 0645", target.name.as_bytes(), source.as_bytes()]);
    Some(dir.join("gpu").join(&target.name).join(format!("{key}.{form}")))
}

/// The library shipped for the device's text `source` (decision 0645 §4) in one of `dirs` (`store::shipped_dirs`):
/// compiled for its own target, else for the best target it runs whose text was the same; None where none ships (or
/// `RERAIL_CUDA_OPTIONS` changes the compile). A shipped form that does not load (a PTX newer than the driver) is
/// passed over.
pub(crate) fn shipped(device: &crate::device::Device, dirs: &[std::path::PathBuf], source: &str) -> Option<ComputeFunctionLibrary> {
    if std::env::var_os("RERAIL_CUDA_OPTIONS").is_some_and(|v| !v.is_empty()) {
        return None;
    }
    device.target().runs().iter().filter_map(|n| rerail_ukl::Target::named(n)).find_map(|t| {
        dirs.iter().find_map(|dir| {
            let code = std::fs::read(shipped_path(dir, &t, source)?).ok()?;
            ComputeFunctionLibrary::from_compiled(device, &code).ok()
        })
    })
}

/// Each target's (programs shipped, programs already there) and the failures, `program target: why`.
type ShipCounts = (HashMap<String, (u64, u64)>, Vec<String>);

/// A build that ships kernels (`rerail-engine kernels ship --targets`, decision 0645 step 3): each program compiled
/// in this process is also prepared for each of `targets` and compiled for it ahead of time, into `dir`.
struct Ship {
    dir: std::path::PathBuf,
    targets: Vec<rerail_ukl::Target>,
    /// What it shipped and what failed (`ShipCounts`).
    counts: Mutex<ShipCounts>,
}

/// The process's shipping, when it is a build that ships (a build tool's mode, set once).
static SHIP: OnceLock<Ship> = OnceLock::new();

/// Makes this process a build that ships its programs for `targets` into `dir` (decision 0645 step 3): every program
/// compiled from now on. Once a process.
pub fn ship_for(dir: &std::path::Path, targets: Vec<rerail_ukl::Target>) -> Result<(), String> {
    if let Some(t) = targets.iter().find(|t| t.form().is_none()) {
        return Err(format!("{} is a local target: nothing of it ships", t.name));
    }
    SHIP.set(Ship { dir: dir.to_path_buf(), targets, counts: Default::default() }).map_err(|_| "this process ships already".to_owned())
}

/// What shipping did: per target, (programs compiled for it, programs already shipped); and each failure.
pub fn shipped_counts() -> (Vec<(String, u64, u64)>, Vec<String>) {
    let Some(ship) = SHIP.get() else { return (Vec::new(), Vec::new()) };
    let c = ship.counts.lock().unwrap_or_else(|p| p.into_inner());
    (ship.targets.iter().map(|t| c.0.get(&t.name).map_or((t.name.clone(), 0, 0), |&(m, h)| (t.name.clone(), m, h))).collect(), c.1.clone())
}

/// Ships the program `text` (`name`, `defines`) for each target of the process's shipping, where it is not shipped yet.
fn ship(name: &str, text: &str, defines: &[(&str, &str)]) {
    let Some(ship) = SHIP.get() else { return };
    for t in &ship.targets {
        let result = preprocess_for(t, name, text, defines).and_then(|source| {
            let path = shipped_path(&ship.dir, t, &source).ok_or("no form")?;
            if path.is_file() {
                return Ok(false);
            }
            let version = match t.backend {
                rerail_ukl::Backend::Metal { version } => Some(version),
                _ => None,
            };
            let code = rerail_device::device::compile_offline(&t.name, version, &source, name)?;
            std::fs::create_dir_all(path.parent().expect("a target's directory")).map_err(|e| e.to_string())?;
            let tmp = path.with_extension(format!("tmp{}", rerail_device::store::unique()));
            std::fs::write(&tmp, &code).and_then(|()| std::fs::rename(&tmp, &path)).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(true)
        });
        let mut c = ship.counts.lock().unwrap_or_else(|p| p.into_inner());
        match result {
            Ok(made) => {
                let e = c.0.entry(t.name.clone()).or_default();
                if made { e.0 += 1 } else { e.1 += 1 }
            }
            Err(e) => c.1.push(format!("{name} {}: {e}", t.name)),
        }
    }
}

/// A development hook, the WGSL census: where `RERAIL_WGSL_CENSUS` names a file, each program compiled in this process
/// is also printed as WGSL (`rerail_ukl_vec::wgsl::census`) and its line appended to the file.
fn census(name: &str, text: &str, defines: &[(&str, &str)]) {
    let Some(path) = std::env::var_os("RERAIL_WGSL_CENSUS") else { return };
    let line = rerail_ukl_vec::wgsl::census(name, text, defines, 32);
    static FILE: Mutex<()> = Mutex::new(());
    let _held = FILE.lock().unwrap_or_else(|p| p.into_inner());
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{line}");
    }
}

/// A compiled program: its library, and its functions as they are asked for.
pub struct Program {
    /// The device it is compiled for: the process's.
    device: &'static crate::device::Device,
    name: String,
    library: ComputeFunctionLibrary,
    functions: Mutex<HashMap<String, &'static ComputeFunction>>,
}

/// The program `text`, compiled the first time `name` is asked for. A failure is the same failure every time.
pub fn program(name: &str, text: &str) -> Result<&'static Program, String> {
    program_with(name, text, &[])
}

/// The program `text` specialized by `defines` (decision 0440 step B): each value a program of its own, compiled the
/// first time it is asked for, as Metal's function constants make a pipeline a value (the label passes' tape format).
/// A define is portable where a function constant is Metal's alone, and the compiler folds it the same way.
///
/// A program is kept by its name, its text and its defines: two texts of one name are two programs.
///
/// Each program has a slot of its own: two threads that ask for one program compile it once (the second waits for
/// it), and two programs compile at once (`compile_ahead` compiles a list so).
pub fn program_with(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<&'static Program, String> {
    program_on(name, text, defines)
}

#[derive(Default)]
struct ProgramSlot {
    done: OnceLock<Result<&'static Program, String>>,
    building: AtomicBool,
}

type Slot = Arc<ProgramSlot>;

fn program_key(name: &str, text: &str, defines: &[(&str, &str)]) -> String {
    let digest = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        h.finish()
    };
    std::iter::once(format!("{name} {digest:016x}")).chain(defines.iter().map(|(n, v)| format!(" -D{n}={v}"))).collect()
}

fn program_slot(key: &str) -> Slot {
    static PROGRAMS: OnceLock<Mutex<HashMap<String, Slot>>> = OnceLock::new();
    Arc::clone(PROGRAMS.get_or_init(Default::default).lock().unwrap_or_else(|p| p.into_inner()).entry(key.to_owned()).or_default())
}

fn compile_into_slot(slot: &ProgramSlot, key: &str, name: &str, text: &str, defines: &[(&str, &str)]) -> Result<&'static Program, String> {
    slot.done
        .get_or_init(|| {
            let shared = crate::shared::get().ok_or("no device")?;
            ship(name, text, defines);
            census(name, text, defines);
            let started = std::time::Instant::now();
            // The join program does not run on the CPU: setfix's classes are the CPU's joins (decision 0724).
            if shared.device.is_cpu() && rerail_ukl_rust::is_join_program(text, defines) {
                return Err(format!("{name}: the join program does not run on the CPU (decision 0724: setfix's classes are the CPU's joins)"));
            }
            // `RERAIL_CPU_RUST=0` runs a kernel's UKL build in place of its Rust.
            let rust = !std::env::var("RERAIL_CPU_RUST").is_ok_and(|v| v == "0");
            let (library, preprocessed, bytes) = if crate::vec::on(&shared.device) {
                // Its rows the interpreter's, its kernels that are Rust of this text and these defines that Rust.
                let library = crate::vec::library(name, &format!("/<kernels>/{name}"), text, defines)?;
                let library = if rust { library.with_rust(text, defines)? } else { library };
                (library, started.elapsed(), text.len())
            } else {
                let source = preprocess_with(name, text, defines)?;
                let preprocessed = started.elapsed();
                // Shipped (decision 0645 §4), else the store's or compiled (the device layer's).
                let library = match shipped(&shared.device, rerail_device::store::shipped_dirs(), &source) {
                    Some(l) => l,
                    None => ComputeFunctionLibrary::compile_from_source(&shared.device, &source, name)?,
                };
                // On the CPU, a kernel that is Rust of this very text and these defines runs as that Rust (decision 0567
                // step 3).
                let library = if rust { library.with_rust(text, defines)? } else { library };
                (library, preprocessed, source.len())
            };
            // `RERAIL_GPU_TIMES`, a measurement aid: each program's preprocessing and compile (or load), on stderr.
            if std::env::var_os("RERAIL_GPU_TIMES").is_some() {
                eprintln!("gpu program {name}: preprocessed {:.3} s ({bytes} bytes), compiled {:.3} s", preprocessed.as_secs_f64(), (started.elapsed() - preprocessed).as_secs_f64());
            }
            Ok(&*Box::leak(Box::new(Program { device: &shared.device, name: key.to_owned(), library, functions: Default::default() })))
        })
        .clone()
}

fn program_on(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<&'static Program, String> {
    let key = program_key(name, text, defines);
    let slot = program_slot(&key);
    compile_into_slot(&slot, &key, name, text, defines)
}

/// Non-blocking lookup of `program(name, text)` honoring [`mode()`]: returns `Ok(Some(program))` when already built
/// in memory (or in `CompileMode::Wait`), `Ok(None)` when deferred or compiling in the background (starting a single
/// background compile thread in `CompileMode::Background`), or `Ok(None)` when no device is present.
pub fn ready_program(name: &str, text: &str) -> Result<Option<&'static Program>, String> {
    ready_program_with(name, text, &[])
}

/// Non-blocking lookup of `program_with(name, text, defines)` honoring [`mode()`].
pub fn ready_program_with(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<Option<&'static Program>, String> {
    ready_program_in(mode(), name, text, defines)
}

/// Like [`ready_program`], but never blocks even in `CompileMode::Wait` (downgrades `Wait` to `Background`).
pub fn ready_behind_program(name: &str, text: &str) -> Result<Option<&'static Program>, String> {
    ready_behind_program_with(name, text, &[])
}

/// Like [`ready_program_with`], but never blocks even in `CompileMode::Wait` (downgrades `Wait` to `Background`).
pub fn ready_behind_program_with(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<Option<&'static Program>, String> {
    let m = match mode() {
        CompileMode::Wait => CompileMode::Background,
        other => other,
    };
    ready_program_in(m, name, text, defines)
}

fn ready_program_in(m: CompileMode, name: &str, text: &str, defines: &[(&str, &str)]) -> Result<Option<&'static Program>, String> {
    if crate::shared::get().is_none() {
        return Ok(None);
    }
    let key = program_key(name, text, defines);
    let slot = program_slot(&key);
    if let Some(res) = slot.done.get() {
        return res.clone().map(Some);
    }
    match m {
        CompileMode::Wait => compile_into_slot(&slot, &key, name, text, defines).map(Some),
        CompileMode::Defer => Ok(None),
        CompileMode::Background => {
            if !slot.building.swap(true, AtomicOrdering::AcqRel) {
                let slot_bg = Arc::clone(&slot);
                let name_bg = name.to_owned();
                let text_bg = text.to_owned();
                let defines_bg: Vec<(String, String)> = defines.iter().map(|&(k, v)| (k.to_owned(), v.to_owned())).collect();
                let spawned = std::thread::Builder::new().name("rerail-ukl-compile".into()).spawn(move || {
                    let def_refs: Vec<(&str, &str)> = defines_bg.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                    let _ = compile_into_slot(&slot_bg, &key, &name_bg, &text_bg, &def_refs);
                    slot_bg.building.store(false, AtomicOrdering::Release);
                });
                if spawned.is_err() {
                    slot.building.store(false, AtomicOrdering::Release);
                }
            }
            Ok(None)
        }
    }
}

/// The backend's text of `text`'s compiled instructions (CUDA's PTX), its defines `defines`, for a test to read which
/// instructions a kernel took (decision 0617, R7): None where the backend has none, or there is no device.
pub fn native_code(name: &str, text: &str, defines: &[(&str, &str)]) -> Result<Option<String>, String> {
    let Some(shared) = crate::shared::get() else { return Ok(None) };
    if crate::vec::on(&shared.device) {
        return crate::vec::native_code(name, &format!("/<kernels>/{name}"), text, defines);
    }
    let source = preprocess_with(name, text, defines)?;
    ComputeFunctionLibrary::native_code(&shared.device, &source, name)
}

/// A program compiled ahead of its first use (decision 0395's tiers on the device layer): `make` asks for it as its
/// use does (the same call, so the same name, defines and text, and the same entry in the store), and its use then
/// finds it, in this process or in the store.
pub struct Ahead {
    pub name: String,
    pub make: Box<dyn Fn() -> Result<(), String> + Send + Sync>,
}

impl Ahead {
    pub fn new(name: impl Into<String>, make: impl Fn() -> Result<(), String> + Send + Sync + 'static) -> Ahead {
        Ahead { name: name.into(), make: Box::new(make) }
    }
}

/// What compiling one program ahead did: its time, the libraries it loaded (shipped or from the store) and
/// compiled, and the entries it used (`kernels ship` copies them).
#[derive(Debug)]
pub struct Made {
    pub name: String,
    pub seconds: f64,
    pub loaded: u64,
    pub compiled: u64,
    pub entries: Vec<std::path::PathBuf>,
    pub result: Result<(), String>,
    /// Not started: the list's time to start was up (`Bound::start_by`). Its use compiles it, or a later list.
    pub skipped: bool,
    /// Still compiling when the list's time was up (`Bound::end_by`): left to its thread, which the process may end.
    pub unfinished: bool,
}

/// How long `compile_ahead` may take: no compile starts after `start_by`, and it returns at `end_by` whatever is still
/// compiling (a compile cannot be stopped; its result is a rename into the store, so one cut off leaves nothing).
#[derive(Clone, Copy, Debug, Default)]
pub struct Bound {
    pub start_by: Option<std::time::Instant>,
    pub end_by: Option<std::time::Instant>,
}

/// Every program of `list`, `threads` at a time (each compile is the device compiler's, on the host's cores): in the
/// list's order. A program that fails is reported, not fatal: its use fails the same way, saying why. Within `bound`:
/// a bounded step, which the next one goes on from, since the store keeps what this one made.
pub fn compile_ahead(list: Vec<Ahead>, threads: usize, bound: Bound) -> Vec<Made> {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Work {
        list: Vec<Ahead>,
        next: AtomicUsize,
        done: AtomicUsize,
        made: Mutex<Vec<Option<Made>>>,
        /// Each entry's start, while it compiles.
        running: Mutex<Vec<Option<std::time::Instant>>>,
    }
    let n = list.len();
    let work = Arc::new(Work { list, next: AtomicUsize::new(0), done: AtomicUsize::new(0), made: Mutex::new((0..n).map(|_| None).collect()), running: Mutex::new(vec![None; n]) });
    for _ in 0..threads.clamp(1, n.max(1)) {
        let work = Arc::clone(&work);
        std::thread::spawn(move || {
            loop {
                let i = work.next.fetch_add(1, Ordering::Relaxed);
                let Some(a) = work.list.get(i) else { break };
                let m = if bound.start_by.is_some_and(|u| std::time::Instant::now() >= u) {
                    Made { name: a.name.clone(), seconds: 0.0, loaded: 0, compiled: 0, entries: Vec::new(), result: Ok(()), skipped: true, unfinished: false }
                } else {
                    let started = std::time::Instant::now();
                    work.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner)[i] = Some(started);
                    let (loaded, compiled) = rerail_device::store::here();
                    let (result, entries) = rerail_device::store::recording(|| (a.make)());
                    let (l, c) = rerail_device::store::here();
                    let seconds = started.elapsed().as_secs_f64();
                    Made { name: a.name.clone(), seconds, loaded: l - loaded, compiled: c - compiled, entries, result, skipped: false, unfinished: false }
                };
                work.made.lock().unwrap_or_else(std::sync::PoisonError::into_inner)[i] = Some(m);
                work.done.fetch_add(1, Ordering::Release);
            }
        });
    }
    while work.done.load(Ordering::Acquire) < n {
        if bound.end_by.is_some_and(|e| std::time::Instant::now() >= e) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // Each slot taken, not the list: a compile left running still writes its own slot.
    let made: Vec<Option<Made>> = work.made.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter_mut().map(Option::take).collect();
    let running = work.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    made.into_iter()
        .enumerate()
        .map(|(i, m)| {
            m.unwrap_or_else(|| {
                let a = &work.list[i];
                let seconds = running[i].map_or(0.0, |s| s.elapsed().as_secs_f64());
                Made { name: a.name.clone(), seconds, loaded: 0, compiled: 0, entries: Vec::new(), result: Ok(()), skipped: running[i].is_none(), unfinished: running[i].is_some() }
            })
        })
        .collect()
}

/// The threads `compile_ahead` takes by default: half the host's cores (a compile is one core's), at least one.
pub fn ahead_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).max(1))
}

impl Program {
    /// The compiled library.
    pub fn library(&self) -> &ComputeFunctionLibrary {
        &self.library
    }

    /// The kernel `name`, with its arguments (made once).
    pub fn function(&self, name: &str) -> Result<&'static ComputeFunction, String> {
        let mut fns = self.functions.lock().unwrap();
        if let Some(f) = fns.get(name) {
            return Ok(f);
        }
        let f = self.library.get_function(self.device, name).map_err(|e| format!("{} {name}: {e}", self.name))?;
        let f: &'static ComputeFunction = Box::leak(Box::new(f));
        fns.insert(name.to_string(), f);
        Ok(f)
    }
}

/// The most block slots a kernel binds (`UKL_BLOCK_SLOTS`, `<ukl/blocks.h>`).
pub const BLOCK_SLOTS: usize = 20;

/// One launch of a kernel on a queue, its arguments bound by name. The first binding that fails is the launch's error.
pub struct Launch<'a, B: GridBindContext> {
    function: &'a ComputeFunction,
    ctx: B,
    error: Option<String>,
}

/// A launch of `function` on `queue`.
pub fn launch<'a>(queue: &'a ComputeQueue, function: &'a ComputeFunction) -> Launch<'a, impl GridBindContext + 'a> {
    Launch { function, ctx: queue.new_bind_context(function), error: None }
}

impl<B: GridBindContext> Launch<'_, B> {
    fn index(&mut self, name: &str) -> Option<u64> {
        let found = self.function.get_argument_info().iter().find(|a| a.name == name).map(|a| a.compute_function_arg_index);
        if found.is_none() && self.error.is_none() {
            let names: Vec<&str> = self.function.get_argument_info().iter().map(|a| a.name.as_str()).collect();
            self.error = Some(format!("no argument {name} (the kernel's: {names:?})"));
        }
        found
    }

    /// A buffer row (`ROBUFFER`, `RWBUFFER`, `CONSTBUFFER`).
    pub fn buffer(mut self, name: &str, buffer: &BufferRef) -> Self {
        if let Some(i) = self.index(name) {
            self.ctx.set_buffer(i, buffer);
        }
        self
    }

    /// A buffer row bound from byte `offset` of `buffer` (a block's allocation): the row's index 0 is that byte.
    pub fn buffer_at(mut self, name: &str, buffer: &BufferRef, offset: u64) -> Self {
        if let Some(i) = self.index(name)
            && let Err(e) = self.ctx.set_buffer_at(i, buffer, offset)
        {
            self.error.get_or_insert(e);
        }
        self
    }

    /// A value row (`ARGS`: a `#[repr(C)]` struct laid out as the kernel's).
    pub fn value<T: Pod>(mut self, name: &str, v: &T) -> Self {
        if let Some(i) = self.index(name) {
            // SAFETY: a Pod value's bytes, all of them initialized.
            let bytes = unsafe { std::slice::from_raw_parts((v as *const T).cast::<u8>(), size_of::<T>()) };
            self.ctx.set_primitive(i, bytes);
        }
        self
    }

    /// A value row (`ARGS`) from its bytes, laid out as the kernel's struct (a value a plan keeps as bytes).
    pub fn bytes(mut self, name: &str, bytes: &[u8]) -> Self {
        if let Some(i) = self.index(name) {
            self.ctx.set_primitive(i, bytes);
        }
        self
    }

    /// Threadgroup memory for a `RWLOCAL` row.
    pub fn local(mut self, name: &str, bytes: u64) -> Self {
        if let Some(i) = self.index(name) {
            self.ctx.set_thread_group_memory(i, bytes);
        }
        self
    }

    /// A ray-tracing acceleration structure for an `RTACCEL` row.
    pub fn accel(mut self, name: &str, accel: &crate::device::AccelerationStructure) -> Self {
        if let Some(i) = self.index(name)
            && let Err(e) = self.ctx.set_acceleration_structure(i, accel)
        {
            self.error.get_or_insert(e);
        }
        self
    }

    /// The blocks the kernel reaches by reference (`<ukl/blocks.h>`, decision 0749), by slot: `blk0` is
    /// `blocks[0]`, a slot past them bound to slot 0's, and `row` their descriptors' row (`blkd`: two words a slot of
    /// `BLOCK_SLOTS`, each block's descriptor and its buffer's offset from its first byte; 0 past the used slots).
    pub fn blocks(mut self, blocks: &[&BufferRef], row: &BufferRef) -> Self {
        // The kernel's slots: `UKL_BLOCKS` (20), `UKL_BLOCKS8` or `UKL_BLOCKS3`.
        let slots = (0..BLOCK_SLOTS).take_while(|k| self.function.get_argument_info().iter().any(|a| a.name == format!("blk{k}"))).count();
        if blocks.is_empty() || blocks.len() > slots {
            self.error.get_or_insert(format!("{} blocks: the kernel binds 1 to {slots}", blocks.len()));
            return self;
        }
        for k in 0..slots {
            self = self.buffer(&format!("blk{k}"), blocks.get(k).unwrap_or(&blocks[0]));
        }
        self.buffer("blkd", row)
    }

    /// A buffer the launch's work holds but does not bind: resident with it (Metal's `useResource`) and kept until it
    /// completes. No kernel reaches a buffer through an address another holds (decision 0749).
    pub fn uses(mut self, buffer: &BufferRef) -> Self {
        self.ctx.use_buffer(buffer);
        self
    }

    /// `uses` of a buffer the launch's work only reads (a slab its rows name).
    pub fn uses_read(mut self, buffer: &BufferRef) -> Self {
        self.ctx.use_buffer_read(buffer);
        self
    }

    /// Launched: `grid` threadgroups of `block` threads.
    pub fn run(mut self, grid: &[u64], block: &[u64]) -> Result<(), String> {
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        self.ctx.launch(grid, block)
    }

    /// Launched: `grid` threadgroups of `block` threads; then a launch of `tail_function` (`tail` binds it) indirectly
    /// at the counts this one writes (three u32s at byte `offset` of `counts`), as its tail (decision 0731): the
    /// kernel calls `ukl_tail_launch(counts)` once it has written them. Where the device launches the tail itself
    /// (`GridBindContext::tails`) it is bound first and given to this launch; else it is bound and launched after
    /// this one (a Metal encoder's binding is the last made).
    #[allow(clippy::too_many_arguments)]
    pub fn run_tailed<'t>(mut self, grid: &[u64], block: &[u64], tail_function: &ComputeFunction, tail: impl FnOnce() -> Launch<'t, B>, counts: &BufferRef, offset: u64, max_groups: &[u64], tail_block: &[u64]) -> Result<(), String> {
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        if self.ctx.tails(tail_function) {
            let mut t = tail();
            if let Some(e) = t.error.take() {
                return Err(e);
            }
            return self.ctx.launch_tailed(grid, block, &mut t.ctx, counts, offset, max_groups, tail_block);
        }
        self.ctx.launch(grid, block)?;
        tail().run_indirect(counts, offset, max_groups, tail_block)
    }

    /// Launched indirectly: as many threadgroups as the three u32s at byte `offset` of `groups` say when it runs,
    /// at most `max_groups` (`GridBindContext::launch_indirect`).
    pub fn run_indirect(mut self, groups: &BufferRef, offset: u64, max_groups: &[u64], block: &[u64]) -> Result<(), String> {
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        self.ctx.launch_indirect(groups, offset, max_groups, block)
    }
}

/// A buffer of `n` values of `T` (at least one), uninitialized.
pub fn alloc<T: Pod>(n: usize) -> Result<Buffer, String> {
    let shared = crate::shared::get().ok_or("no device")?;
    Ok(alloc_uninitialized_array_sync::<T>(&shared.device, n.max(1)))
}

/// A buffer holding `data` (written in place: the host's view of the device's memory).
pub fn buffer_of<T: Pod>(data: &[T]) -> Result<Buffer, String> {
    let b = alloc::<T>(data.len())?;
    // SAFETY: the buffer holds at least `data.len()` values of `T`.
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), b.contents().cast::<T>(), data.len()) };
    Ok(b)
}

/// The first `n` values of a buffer.
pub fn read<T: Pod + Clone>(buffer: &BufferRef, n: usize) -> Vec<T> {
    transfer_to_host_sync::<T>(buffer, n)
}
