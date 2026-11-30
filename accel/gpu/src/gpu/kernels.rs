//! Metal kernels: the one path from MSL source to a compute pipeline, and the store of compiled kernels every
//! process of the user shares (decision 0395).
//!
//! ```text
//! RERAIL_METAL_KERNELS=<dir>|off      the store: ~/Library/Caches/rerail/metal-kernels by default
//! RERAIL_SHIPPED_KERNELS=<dir>|off    the kernels shipped with the engine: rerail-kernels/ beside it
//! RERAIL_METAL_COMPILE=wait|background|defer
//!                                     what a caller with another form of the work (`ready`) gets while a
//!                                     kernel is not compiled: `wait` compiles it on the caller's thread (the
//!                                     library's default: tests); `background` runs the other form and compiles
//!                                     it on a thread of this process; `defer` runs the other form and leaves the
//!                                     compile to maintenance (the engine's runs: upkeep, the compile after a
//!                                     run, `rerail-engine kernels compile`)
//! ```
//!
//! A pipeline costs two compiles: the MSL front end (source to AIR, per source) and the back end (AIR to the GPU's
//! code, per kernel and device). The store keeps both forms a later process can use:
//!
//! - **Sources**, `src/<library>.metal`: what was wanted and not compiled, for maintenance to compile.
//! - **Binary archives**, `<device>/<pipeline>.archive`: one pipeline's GPU code, keyed by its source, kernel name
//!   and constant, under the device that made it (`device_tag`). A pipeline made from its archive skips the back
//!   end.
//! - **Units**, `<device>/units/<split>/<name>.metallib`: a split source's dynamic libraries (decision 0571), one a
//!   barriered `UKL_ONCE` function, at the absolute install names its kernel's library links. Metal keeps none
//!   across processes; a later process loads them, and compiles one again where it does not load.
//! - **Wanted lists**, `<device>/wanted/<run>`: the pipelines a run went without (`ready` in `defer` or
//!   `background`), one line each, so `compile_wanted` compiles exactly the last run's.
//!
//! Shipped kernels (`rerail-engine kernels ship`) are the interpreters' fixed sources compiled ahead of time:
//! `<library>.metallib` (AIR, any Apple GPU of its tier, a G13's its own, `apple7-g13`, decision 0672: skips the front
//! end) and `<device>/<pipeline>.archive` for the
//! devices they were built on. They are the middle tier between a kernel generated for the work (compiled later)
//! and the CPU.
//!
//! A kernel that does not compile is a bug, and fatal: the run stops and says which kernel and why. A kernel not
//! compiled yet is not an error: `ready` says `None`, and its caller runs another form of the work.

#[cfg(target_os = "macos")]
use metal::{ComputePipelineState, Device, Library};
/// A kernel as the device layer launches it (decision 0440 step C): on Metal a pipeline with its arguments'
/// reflection, made through this store; elsewhere the device layer's compile, kept in its store.
pub type Function = rerail_device::device::ComputeFunction;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// What `ready` does about a kernel that is not compiled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Compile it on the caller's thread, and return it.
    Wait,
    /// Return `None`, and compile it on a thread of this process; a later `ready` finds it.
    Background,
    /// Return `None`, and record it for maintenance.
    Defer,
}

/// The mode its caller set on a machine (`set_mode`; decision 0442: the machine's, as its pipelines are).
#[derive(Default)]
struct ModeSet(Mutex<Option<Mode>>);

/// The mode: `RERAIL_METAL_COMPILE`, else what `set_mode` set on the run's machine, else `Wait`.
pub fn mode() -> Mode {
    match std::env::var("RERAIL_METAL_COMPILE").as_deref() {
        Ok("wait") => return Mode::Wait,
        Ok("background") => return Mode::Background,
        Ok("defer") => return Mode::Defer,
        _ => {}
    }
    rerail_context::machine::<ModeSet>().0.lock().unwrap_or_else(|p| p.into_inner()).unwrap_or(Mode::Wait)
}

/// Sets the mode for the runs on `machine` (the engine's command: `Defer`); `RERAIL_METAL_COMPILE` still wins.
pub fn set_mode(machine: &rerail_context::Machine, mode: Mode) {
    *machine.get::<ModeSet>().0.lock().unwrap_or_else(|p| p.into_inner()) = Some(mode);
}

/// A kernel's identity: its library (the source's digest) and its pipeline (the library, the kernel's name and
/// its constant).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub library: [u8; 32],
    pub pipeline: [u8; 32],
}

impl Key {
    pub fn of(source: &str, name: &str, constant: Option<u32>) -> Key {
        Key::for_target(&places().target, source, name, constant)
    }

    /// The key of `source`'s kernel prepared for the Metal tier `target` (decision 0645): a build ships each tier's.
    pub fn for_target(target: &str, source: &str, name: &str, constant: Option<u32>) -> Key {
        // A source that takes UKL's library names its headers, not their text: the library's fingerprint keys it too,
        // and the target its text is prepared for (decision 0645: an M1's and an M5's texts differ).
        let library: [u8; 32] = if rerail_ukl::takes_library(source) {
            let mut d = Sha256::new();
            d.update(source.as_bytes());
            d.update(rerail_ukl::fingerprint().to_le_bytes());
            d.update(target.as_bytes());
            d.finalize().into()
        } else {
            Sha256::digest(source.as_bytes()).into()
        };
        let mut d = Sha256::new();
        d.update(library);
        d.update(name.as_bytes());
        d.update([0]);
        match constant {
            Some(c) => {
                d.update([1]);
                d.update(c.to_le_bytes());
            }
            None => d.update([0]),
        }
        Key { library, pipeline: d.finalize().into() }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Where the store and the shipped kernels are, this device's tag in them, and its target (decision 0645).
struct Places {
    store: Option<PathBuf>,
    shipped: Option<PathBuf>,
    tag: String,
    /// The name of the target a source that takes UKL's library is prepared for (`msl`): Metal's tier.
    target: String,
    /// This process's wanted list.
    run: String,
}

/// The machine's places, found the first time they are asked for (decision 0442: the machine's).
#[derive(Default)]
struct PlacesFound(OnceLock<Arc<Places>>);

fn places() -> Arc<Places> {
    let found = rerail_context::machine::<PlacesFound>();
    let places = found.0.get_or_init(|| {
        let store = match std::env::var("RERAIL_METAL_KERNELS") {
            Ok(v) if v == "off" => None,
            Ok(v) if !v.is_empty() => Some(PathBuf::from(v)),
            _ => std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Caches/rerail/metal-kernels")),
        };
        // The device layer's (one definition: beside the program, or the library the engine was loaded from).
        let shipped = rerail_device::store::shipped_dir().map(Path::to_path_buf);
        #[cfg(target_os = "macos")]
        let tag = super::shared::get().map(|s| device_tag(&s.device)).unwrap_or_else(|| "no-device".to_owned());
        // Elsewhere the device layer's store keeps the backend's compiled kernels, by its own device and driver.
        #[cfg(not(target_os = "macos"))]
        let tag = "no-device".to_owned();
        // Without a device, Metal's baseline tier (every Apple GPU's).
        #[cfg(target_os = "macos")]
        let target = super::shared::get().map(|s| rerail_device::compute_kernel_metal::target_name(&s.device).to_owned()).unwrap_or_else(|| "apple7".to_owned());
        #[cfg(not(target_os = "macos"))]
        let target = "apple7".to_owned();
        let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        Arc::new(Places { store, shipped, tag, target, run: format!("{started:024}-{}", std::process::id()) })
    });
    Arc::clone(places)
}

/// The store's directory, when it is on.
pub fn store_dir() -> Option<PathBuf> {
    places().store.clone()
}

/// The shipped kernels' directory, when there is one.
pub fn shipped_dir() -> Option<PathBuf> {
    places().shipped.clone()
}

/// A device's tag: its name. A binary archive is the GPU code of one device and driver; Metal refuses an archive of
/// another driver (`FailOnBinaryArchiveMiss`: a miss, not an error), and the store's is then compiled again and
/// replaced, so an update of the OS costs each kernel one compile, and shipped archives of an older OS are
/// replaced only when Metal refuses them.
#[cfg(target_os = "macos")]
pub fn device_tag(device: &Device) -> String {
    device.name().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect()
}

/// A file URL of `path`, owned (the device layer's: `URL::new_with_string` releases its URL once too often).
#[cfg(target_os = "macos")]
fn url_of(path: &Path) -> metal::URL {
    rerail_device::compute_kernel_metal::file_url(path)
}

/// Writes `bytes` to `path` whole: a temporary file renamed over it, so a reader in another process sees the old
/// file or the new one.
#[cfg(target_os = "macos")]
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

type Slot<T> = Arc<Mutex<Option<T>>>;

/// A kernel library and what its pipelines need: where its source is split (decision 0571), the units it links,
/// held while it is, and the call depth of its pipelines (`maxCallStackDepth`).
#[cfg(target_os = "macos")]
#[derive(Clone)]
struct Linked {
    library: Library,
    depth: Option<u64>,
    _units: Vec<metal::DynamicLibrary>,
    /// The function constant's value is in the library's source (`baked`), not given to its functions.
    baked: bool,
}

/// What a source's library is: one library, or (a split source that declares the function constant) one library a
/// value of the constant, each made from the split with the value baked in.
#[cfg(target_os = "macos")]
#[derive(Clone)]
enum Libraries {
    Linked(Linked),
    PerValue(Arc<rerail_ukl::split::Split>),
}

/// The process's compiled libraries and pipelines, by key (one manager, decision 0100 §2). A thread that asks
/// while another compiles one waits for that compile. Released by `release` (the residency's drop).
#[derive(Default)]
struct Made {
    #[cfg(target_os = "macos")]
    /// By the source's digest, and for a split source that declares the function constant (`Libraries::PerValue`), each
    /// value's by the digest and the value.
    libraries: HashMap<([u8; 32], Option<u32>), Slot<Libraries>>,
    pipelines: HashMap<[u8; 32], Slot<Arc<Function>>>,
    /// Pipelines a background compile is making (`Mode::Background`).
    #[cfg(target_os = "macos")]
    compiling: std::collections::HashSet<[u8; 32]>,
    /// Pipelines this process recorded as wanted (once each).
    #[cfg(target_os = "macos")]
    wanted: std::collections::HashSet<[u8; 32]>,
    /// Fixed pipelines this process recorded in the manifest (once each).
    #[cfg(target_os = "macos")]
    fixed: std::collections::HashSet<[u8; 32]>,
    /// The kernels on a device other than Metal (`elsewhere`), by pipeline key and constant.
    elsewhere: HashMap<([u8; 32], Option<u32>), Arc<Function>>,
    /// Sources (by library and constant) a thread of their own is building kernels of on a device other than Metal
    /// (`elsewhere_behind`): one at a time, as the device layer builds one program a source.
    building: std::collections::HashSet<([u8; 32], Option<u32>)>,
}

/// The machine's compiled kernels (decision 0442: the device's pipelines are the machine's).
#[derive(Default)]
struct MadeHeld(Mutex<Made>);

fn made() -> Arc<MadeHeld> {
    rerail_context::machine::<MadeHeld>()
}

/// Releases every compiled library and pipeline this process holds (the store keeps them).
pub fn release() {
    let made = made();
    let mut m = made.0.lock().unwrap_or_else(|p| p.into_inner());
    #[cfg(target_os = "macos")]
    m.libraries.clear();
    m.pipelines.clear();
}

/// What a run went without and maintenance compiled, for the profile and `rerail-engine kernels`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    pub from_memory: u64,
    pub from_archive: u64,
    pub compiled: u64,
    pub front_end_s: f64,
    pub back_end_s: f64,
    pub wanted: u64,
}

/// The machine's counts (decision 0442: the machine's, as the kernels they count).
#[derive(Default)]
struct CountsHeld(Mutex<Counts>);

thread_local! {
    /// Pipelines this thread made (compiled, or from an archive), not found in the process's memory.
    static MADE_HERE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Of them, those made from an archive and those compiled (`here`).
    static HERE: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// The pipelines this thread made from an archive, and compiled: a test's own counts, which the process's
/// (`counts`) are not while other tests make pipelines beside it.
pub fn here() -> (u64, u64) {
    HERE.get()
}

/// The pipelines this thread made, not found in the process's memory (a test's own, whatever other tests make).
pub fn made_here() -> u64 {
    MADE_HERE.get()
}

/// The pipelines the process holds.
pub fn held() -> usize {
    made().0.lock().unwrap_or_else(|p| p.into_inner()).pipelines.values().filter(|s| s.try_lock().is_ok_and(|p| p.is_some())).count()
}

pub fn counts() -> Counts {
    *rerail_context::machine::<CountsHeld>().0.lock().unwrap_or_else(|p| p.into_inner())
}

fn count(f: impl FnOnce(&mut Counts)) {
    f(&mut rerail_context::machine::<CountsHeld>().0.lock().unwrap_or_else(|p| p.into_inner()));
}

/// The kernel `name` (with `constant` at function constant 0) of `source` (UKL), as the device layer launches it, on
/// the process's device. On Metal: from this process, else from an archive (shipped or in the store), else compiled
/// on this thread and archived in the store, with its arguments' reflection. For a caller with no other form of the
/// work. A kernel that does not compile is fatal. Elsewhere `source`
/// (UKL) compiled by the device layer, `constant` given as the define `UKL_CONSTANT_0` (`UKL_CONSTANT_U32`).
pub fn function(source: &str, name: &str, constant: Option<u32>) -> Arc<Function> {
    #[cfg(target_os = "macos")]
    if super::shared::get().is_some() {
        return on_metal(source, name, constant);
    }
    elsewhere(source, &[name], constant).map(|mut f| f.remove(0)).unwrap_or_else(|e| panic!("the kernel {name}: {e}"))
}

/// The kernel `name` of `source` (UKL) on the host as a device (`shared::host_layer`): its Rust where it has it, else
/// the vector path's interpreter's (`rerail_gpu::kernels::host_program_with`). Made once a process, by the program's
/// cache. A kernel that does not compile is fatal (decision 0382), as on a device: the vector path's refusal was an
/// error its callers answered another way, and a device stratum ran its seeds on the scalar joins with no word.
pub fn host_function(source: &str, name: &str) -> Arc<Function> {
    let library: [u8; 32] = Sha256::digest(source.as_bytes()).into();
    let made = rerail_gpu::kernels::host_program_with(&format!("{}.ukl", &hex(&library)[..16]), source, &[])
        .and_then(|program| program.library().get_function(&rerail_gpu::shared::host().device, name));
    Arc::new(made.unwrap_or_else(|e| panic!("the kernel {name} on the host: {e}")))
}

/// [`function`] through Metal's tier: this process's pipeline, else an archive's, else the compile.
#[cfg(target_os = "macos")]
fn on_metal(source: &str, name: &str, constant: Option<u32>) -> Arc<Function> {
    let key = Key::of(source, name, constant);
    let slot = Arc::clone(made().0.lock().unwrap_or_else(|p| p.into_inner()).pipelines.entry(key.pipeline).or_default());
    let mut s = match slot.try_lock() {
        Ok(s) => s,
        Err(std::sync::TryLockError::WouldBlock) => rerail_accel::score::phase("pipeline wait", || slot.lock().unwrap_or_else(|p| p.into_inner())),
        Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
    };
    if let Some(p) = &*s {
        count(|c| c.from_memory += 1);
        return Arc::clone(p);
    }
    let p = make(key, source, name, constant, true).expect("a pipeline made with compiling allowed");
    *s = Some(Arc::clone(&p));
    p
}

/// The kernels `names` of `source` (UKL), as [`function`] makes each: kernels a caller uses together. On OpenCL they
/// are one program, built once (`UKL_ONE_KERNEL` with each name selected): a program a kernel built the source again
/// for each, and the serial block executor's 11 kernels of one source took twice as long so.
pub fn functions(source: &str, names: &[&str], constant: Option<u32>) -> Vec<Arc<Function>> {
    #[cfg(target_os = "macos")]
    if super::shared::get().is_some() {
        return names.iter().map(|name| on_metal(source, name, constant)).collect();
    }
    elsewhere(source, names, constant).unwrap_or_else(|e| panic!("the kernels {names:?}: {e}"))
}

/// Kernels on a device other than Metal: compiled by the device layer (`rerail_gpu::kernels`, its store keeping
/// the backend's compiled form), those of `names` this process does not hold in one program.
fn elsewhere(source: &str, names: &[&str], constant: Option<u32>) -> Result<Vec<Arc<Function>>, String> {
    let held = made();
    let keys: Vec<Key> = names.iter().map(|name| Key::of(source, name, constant)).collect();
    let missing: Vec<(&str, Key)> = {
        let m = held.0.lock().unwrap_or_else(|p| p.into_inner());
        names.iter().copied().zip(keys.iter().copied()).filter(|(_, k)| !m.elsewhere.contains_key(&(k.pipeline, constant))).collect()
    };
    let held_already = names.len() - missing.len();
    if held_already > 0 {
        count(|c| c.from_memory += held_already as u64);
    }
    if let Some(&(_, first)) = missing.first() {
        let library = first.library;
        let value = constant.map(|c| format!("{c}u"));
        let mut defines: Vec<(&str, &str)> = value.as_deref().map(|v| ("UKL_CONSTANT_0", v)).into_iter().collect();
        // One program a source (its library's key), whichever of its kernels is asked for first: keyed by
        // the kernel's name, each kernel of one source was preprocessed and loaded again (130 ms each on
        // the CPU, three for the preprocessor's first evaluation). On OpenCL, one program of the kernels asked for
        // together: a driver builds every kernel of a program, and Intel's took 436 s over the 21 join stages of
        // one source (`UKL_ONE_KERNEL`, the OpenCL shim).
        let only: Vec<String> = missing.iter().map(|(name, _)| format!("__UKL_ONLY_{name}")).collect();
        let one = rerail_device::device::backend() == "OpenCL";
        if one {
            defines.push(("UKL_ONE_KERNEL", "1"));
            defines.extend(only.iter().map(|o| (o.as_str(), "__UKL_PROBE")));
        }
        let label = if one { format!("{}.{}.ukl", &hex(&library)[..16], missing.iter().map(|(name, _)| *name).collect::<Vec<_>>().join("+")) } else { format!("{}.ukl", &hex(&library)[..16]) };
        let program = rerail_gpu::kernels::program_with(&label, source, &defines)?;
        let shared = rerail_device::shared::get().ok_or("no device")?;
        for (name, k) in &missing {
            let started = std::time::Instant::now();
            let f = Arc::new(program.library().get_function(&shared.device, name)?);
            // `RERAIL_GPU_TIMES` (rerail_gpu::kernels): the function's build or load, on stderr.
            if std::env::var_os("RERAIL_GPU_TIMES").is_some() {
                eprintln!("gpu function {label} {name}: {:.3} s", started.elapsed().as_secs_f64());
            }
            // Compiled, or loaded from the device layer's store: either way made, not this process's memory's.
            count(|c| c.compiled += 1);
            // Made here, not found in this process's memory: as Metal's kernels are counted (`made_here`).
            MADE_HERE.set(MADE_HERE.get() + 1);
            held.0.lock().unwrap_or_else(|p| p.into_inner()).elsewhere.insert((k.pipeline, constant), f);
        }
    }
    let m = held.0.lock().unwrap_or_else(|p| p.into_inner());
    names.iter().zip(&keys).map(|(name, k)| m.elsewhere.get(&(k.pipeline, constant)).map(Arc::clone).ok_or_else(|| format!("{name}: not made"))).collect()
}

/// [`function`] of a fixed source: an interpreter's or a relational kernel's, the same for every rule set. Recorded
/// in the store's manifest of fixed kernels (`fixed.list`), which `ship` compiles ahead of time for the engine's
/// bundle: the tier between a kernel generated for the work and the CPU.
pub fn function_fixed(source: &str, name: &str, constant: Option<u32>) -> Arc<Function> {
    let f = function(source, name, constant);
    #[cfg(target_os = "macos")]
    if super::shared::get().is_some() {
        record_fixed(source, name, constant);
    }
    f
}

#[cfg(target_os = "macos")]
fn record_fixed(source: &str, name: &str, constant: Option<u32>) {
    let key = Key::of(source, name, constant);
    if !made().0.lock().unwrap_or_else(|p| p.into_inner()).fixed.insert(key.pipeline) {
        return;
    }
    let p = places();
    let Some(store) = p.store.as_ref() else { return };
    let src = store.join("src").join(format!("{}.metal", hex(&key.library)));
    if !src.is_file() {
        let _ = write_whole(&src, source.as_bytes());
    }
    let list = store.join("fixed.list");
    let line = format!("{} {} {}\n", hex(&key.library), name, constant.map_or("-".to_owned(), |c| c.to_string()));
    if std::fs::read_to_string(&list).is_ok_and(|t| t.lines().any(|l| format!("{l}\n") == line)) {
        return;
    }
    use std::io::Write as _;
    let _ = std::fs::File::options().create(true).append(true).open(&list).and_then(|mut f| f.write_all(line.as_bytes()));
}

/// The kernel ([`function`]) when there is a form of it this process can have without the back end's compile (made
/// here before, or an archive); otherwise `None`, and what the mode says (`Mode`): the caller runs another form of the
/// work meanwhile. In `Wait` it is compiled here and returned. Elsewhere than Metal, compiled on the caller's
/// thread: the device layer's store is its tier.
pub fn ready_function(source: &str, name: &str, constant: Option<u32>) -> Option<Arc<Function>> {
    #[cfg(target_os = "macos")]
    if super::shared::get().is_some() {
        return ready_in(mode(), source, name, constant);
    }
    Some(function(source, name, constant))
}

/// [`ready_function`] that never waits: in `Wait`, the compile runs behind the caller as in `Background` (decision
/// 0012's callers, which swap to the kernel at a later batch). Elsewhere than Metal too (`elsewhere_behind`).
pub fn ready_behind_function(source: &str, name: &str, constant: Option<u32>) -> Option<Arc<Function>> {
    #[cfg(target_os = "macos")]
    if super::shared::get().is_some() {
        let mode = match mode() {
            Mode::Wait => Mode::Background,
            m => m,
        };
        return ready_in(mode, source, name, constant);
    }
    elsewhere_behind(source, name, constant)
}

/// [`ready_behind_function`] on a device other than Metal: the kernel this process holds, else `None` at once, its
/// build (the device layer's compile, or its load from the layer's store) on a thread of its own, so that no launch
/// waits on it (decision 0012). A kernel that does not build is fatal there, as [`function`]'s is.
fn elsewhere_behind(source: &str, name: &str, constant: Option<u32>) -> Option<Arc<Function>> {
    let key = Key::of(source, name, constant);
    let held = made();
    let first = {
        let mut m = held.0.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(f) = m.elsewhere.get(&(key.pipeline, constant)) {
            let f = Arc::clone(f);
            drop(m);
            count(|c| c.from_memory += 1);
            return Some(f);
        }
        m.building.insert((key.library, constant))
    };
    rerail_accel::forms::interpreted("gpu-kernel", &hex(&key.pipeline), name, 1);
    if first {
        let (source, name) = (source.to_owned(), name.to_owned());
        let spawned = rerail_accel::exec::service("rerail-gpu-compile", None, move || {
            rerail_accel::upkeep::lower_this_thread();
            let started = std::time::Instant::now();
            let _ = function(&source, &name, constant);
            rerail_accel::forms::compiled("gpu-kernel", &hex(&key.pipeline), &name, started.elapsed().as_secs_f64(), true);
            made().0.lock().unwrap_or_else(|p| p.into_inner()).building.remove(&(key.library, constant));
        });
        if spawned.is_err() {
            made().0.lock().unwrap_or_else(|p| p.into_inner()).building.remove(&(key.library, constant));
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn ready_in(mode: Mode, source: &str, name: &str, constant: Option<u32>) -> Option<Arc<Function>> {
    if mode == Mode::Wait {
        return Some(function(source, name, constant));
    }
    let key = Key::of(source, name, constant);
    let slot = Arc::clone(made().0.lock().unwrap_or_else(|p| p.into_inner()).pipelines.entry(key.pipeline).or_default());
    // A slot held is a compile in progress (or a load): the other form, now.
    let mut s = slot.try_lock().ok()?;
    if let Some(p) = &*s {
        count(|c| c.from_memory += 1);
        return Some(Arc::clone(p));
    }
    if let Some(p) = make(key, source, name, constant, false) {
        *s = Some(Arc::clone(&p));
        return Some(p);
    }
    drop(s);
    want(key, source, name, constant);
    rerail_accel::forms::interpreted("msl-pipeline", &hex(&key.pipeline), name, 1);
    if mode == Mode::Background {
        let first = made().0.lock().unwrap_or_else(|p| p.into_inner()).compiling.insert(key.pipeline);
        if first {
            let (source, name) = (source.to_owned(), name.to_owned());
            let spawned = rerail_accel::exec::service("rerail-msl-compile", None, move || {
                rerail_accel::upkeep::lower_this_thread();
                let started = std::time::Instant::now();
                let _ = function(&source, &name, constant);
                rerail_accel::forms::compiled("msl-pipeline", &hex(&key.pipeline), &name, started.elapsed().as_secs_f64(), true);
                made().0.lock().unwrap_or_else(|p| p.into_inner()).compiling.remove(&key.pipeline);
            });
            if spawned.is_err() {
                made().0.lock().unwrap_or_else(|p| p.into_inner()).compiling.remove(&key.pipeline);
            }
        }
    }
    None
}

/// Makes the pipeline: its library (this process's, a shipped AIR library, or the front end's compile), then the
/// pipeline from an archive, or (when `compile`) the back end's compile into a new archive, kept in the store.
#[cfg(target_os = "macos")]
fn make(key: Key, source: &str, name: &str, constant: Option<u32>, compile: bool) -> Option<Arc<Function>> {
    let made = make_uncounted(key, source, name, constant, compile);
    if made.is_some() {
        MADE_HERE.set(MADE_HERE.get() + 1);
    }
    made
}

#[cfg(target_os = "macos")]
fn make_uncounted(key: Key, source: &str, name: &str, constant: Option<u32>, compile: bool) -> Option<Arc<Function>> {
    let device = &super::shared::get().unwrap_or_else(|| panic!("the Metal kernel {name}: no Metal device")).device;
    let archive = archive_path(&key);
    if !compile && archive.is_none() {
        return None;
    }
    let linked = library(key.library, source, name, constant);
    let library = &linked.library;
    let function = objc::rc::autoreleasepool(|| {
        let constants = constant.filter(|_| !linked.baked).map(|value| {
            let c = metal::FunctionConstantValues::new();
            c.set_constant_value_at_index((&value as *const u32).cast(), metal::MTLDataType::UInt, 0);
            c
        });
        library.get_function(name, constants).unwrap_or_else(|e| panic!("the Metal kernel {name} (library {}): {e}", hex(&key.library[..8])))
    });
    let descriptor = metal::ComputePipelineDescriptor::new();
    descriptor.set_label(name);
    descriptor.set_compute_function(Some(&function));
    // A split library's calls nest (decision 0571): Metal's default depth of 1 page-faults past it.
    if let Some(depth) = linked.depth {
        descriptor.set_max_call_stack_depth(depth);
    }
    // The pipeline with its arguments' reflection: the device layer binds a launch's arguments by their names.
    let kernel = |(state, reflection): (ComputePipelineState, metal::ComputePipelineReflection)| {
        let f = rerail_device::compute_kernel_metal::MetalComputeFunction::from_reflection(function.clone(), state, &reflection)
            .unwrap_or_else(|e| panic!("the Metal kernel {name}'s arguments: {e}"));
        Arc::new(Function::Native(f))
    };
    if let Some(path) = archive {
        // An archive made before its exits were read, or shipped from elsewhere: read on a G13 (decision 0672).
        rerail_device::compute_kernel_metal::refuse_exit_codes_in(device, &path, &format!("the Metal kernel {name}")).unwrap_or_else(|e| panic!("{e}"));
        let loaded = rerail_accel::score::phase("pipeline from archive", || from_archive(device, &descriptor, &path));
        match loaded {
            Some(p) => {
                count(|c| c.from_archive += 1);
                HERE.set((HERE.get().0 + 1, HERE.get().1));
                // Its use, for the store's pruning (the oldest unused first).
                let _ = std::fs::File::options().append(true).open(&path).and_then(|f| f.set_modified(std::time::SystemTime::now()));
                return Some(kernel(p));
            }
            // An archive of another driver's build, or damaged: compiled again (when allowed) and replaced.
            None if !compile => return None,
            None => {}
        }
    }
    let started = std::time::Instant::now();
    let p = rerail_accel::score::phase("pipeline back end", || objc::rc::autoreleasepool(|| compile_archived(device, &descriptor, &key, name)))
        .unwrap_or_else(|e| panic!("the Metal kernel {name} (library {}) is not made: {e}", hex(&key.library[..8])));
    let seconds = started.elapsed().as_secs_f64();
    count(|c| {
        c.compiled += 1;
        c.back_end_s += seconds;
    });
    HERE.set((HERE.get().0, HERE.get().1 + 1));
    Some(kernel(p))
}

/// The archive that holds `key`'s pipeline for this device: the shipped one, else the store's.
#[cfg(target_os = "macos")]
fn archive_path(key: &Key) -> Option<PathBuf> {
    let p = places();
    let file = format!("{}.archive", hex(&key.pipeline));
    [p.shipped.as_ref(), p.store.as_ref()].into_iter().flatten().map(|d| d.join(&p.tag).join(&file)).find(|f| f.is_file())
}

/// A pipeline with its reflection.
#[cfg(target_os = "macos")]
type Reflected = (ComputePipelineState, metal::ComputePipelineReflection);

/// What a pipeline is made with: its arguments' reflection.
#[cfg(target_os = "macos")]
fn reflected() -> metal::MTLPipelineOption {
    metal::MTLPipelineOption::ArgumentInfo | metal::MTLPipelineOption::BufferTypeInfo
}

#[cfg(target_os = "macos")]
fn from_archive(device: &Device, descriptor: &metal::ComputePipelineDescriptorRef, path: &Path) -> Option<Reflected> {
    objc::rc::autoreleasepool(|| {
        let d = metal::BinaryArchiveDescriptor::new();
        d.set_url(&url_of(path));
        let archive = device.new_binary_archive_with_descriptor(&d).ok()?;
        descriptor.set_binary_archives(&[&archive]);
        let p = device.new_compute_pipeline_state_with_reflection(descriptor, metal::MTLPipelineOption::FailOnBinaryArchiveMiss | reflected());
        descriptor.set_binary_archives(&[]);
        p.ok()
    })
}

/// The back end's compile, into an archive the store keeps: adding the pipeline to a new archive compiles it, and
/// the pipeline is then made from that archive (no second compile). On a G13 the archive is read first, and a kernel
/// whose exits wrap refused (decision 0672). Without a store, the device layer's compile (read the same way).
#[cfg(target_os = "macos")]
fn compile_archived(device: &Device, descriptor: &metal::ComputePipelineDescriptorRef, key: &Key, name: &str) -> Result<Reflected, String> {
    let what = format!("the Metal kernel {name}");
    let p = places();
    let Some(store) = p.store.as_ref() else {
        return rerail_device::compute_kernel_metal::checked_pipeline(device, descriptor, reflected(), &what);
    };
    let archive = device.new_binary_archive_with_descriptor(&metal::BinaryArchiveDescriptor::new())?;
    if archive.add_compute_pipeline_functions_with_descriptor(descriptor).is_err() {
        // A pipeline the archive does not take (one linking dynamic libraries, decision 0571, where the OS does not
        // archive them): the back end's compile alone, whose error, if it has one, is the kernel's.
        return device.new_compute_pipeline_state_with_reflection(descriptor, reflected());
    }
    let path = store.join(&p.tag).join(format!("{}.archive", hex(&key.pipeline)));
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // A store that cannot be written (full, read-only) costs the next process this compile, nothing else; on a G13
    // the archive is then read from a temporary file (the device layer's compile).
    if archive.serialize_to_url(&url_of(&tmp)).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return rerail_device::compute_kernel_metal::checked_pipeline(device, descriptor, reflected(), &what);
    }
    if let Err(e) = rerail_device::compute_kernel_metal::refuse_exit_codes_in(device, &tmp, &what) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let _ = std::fs::rename(&tmp, &path);
    descriptor.set_binary_archives(&[&archive]);
    let p = device
        .new_compute_pipeline_state_with_reflection(descriptor, metal::MTLPipelineOption::FailOnBinaryArchiveMiss | reflected())
        .or_else(|_| device.new_compute_pipeline_state_with_reflection(descriptor, reflected()));
    descriptor.set_binary_archives(&[]);
    p
}

/// `source` as the Metal front end takes it: a source that takes UKL's library (`#include <ukl/...>`: the reads
/// written once in CLIF, decision 0440 §3.3) preprocessed with it in place, for the device's target (decision
/// 0645), any other as it is.
#[cfg(target_os = "macos")]
pub fn msl<'a>(source: &'a str, name: &str) -> Result<std::borrow::Cow<'a, str>, String> {
    msl_for(&places().target, source, name)
}

/// `source` prepared for the Metal tier `target` (decision 0645), as `msl` prepares it for the device's.
#[cfg(target_os = "macos")]
pub fn msl_for<'a>(target: &str, source: &'a str, name: &str) -> Result<std::borrow::Cow<'a, str>, String> {
    // Only what the kernels reach is defined: a library's every read is in the text, and the front end parses and
    // checks each body it is given, in each unit of a split (`rerail_ukl::split`). A measurement aid:
    // `RERAIL_METAL_REACH=off` compiles every body, as before.
    let reach = |t: &str| if std::env::var("RERAIL_METAL_REACH").is_ok_and(|v| v == "off") { t.to_owned() } else { rerail_ukl::split::kernels_reached_only(t) };
    if !rerail_ukl::takes_library(source) {
        return Ok(std::borrow::Cow::Owned(reach(source)));
    }
    let target = rerail_ukl::Target::named(target).ok_or_else(|| format!("{name}: no target {target}"))?;
    let text = rerail_ukl::metal_source(&target, name, source).map_err(|e| format!("{name}: {e}"))?;
    Ok(std::borrow::Cow::Owned(reach(&text)))
}

/// The function constant's declaration as Metal's front end reads it (`UKL_CONSTANT_U32`, `ukl/backend.h`).
#[cfg(target_os = "macos")]
const FUNCTION_CONSTANT: &str = "[[function_constant(0)]];";

/// `source` with its function constant's declaration given `value`: a dynamic library holds no unresolved function
/// constant (Metal: "cannot lower module with unresolved function constants").
#[cfg(target_os = "macos")]
fn baked(source: &str, value: u32) -> String {
    source.replace(FUNCTION_CONSTANT, &format!("= {value}u;"))
}

/// The library of `source` (its digest `library`): this process's, else, where the source splits (decision 0571),
/// its units linked, else the shipped AIR library, else the front end's compile. A split source that declares the
/// function constant (`UKL_CONSTANT_U32`) has `constant`'s value baked into its units and kernel, since a unit is a
/// dynamic library: one library a value, whose functions take no constant values.
#[cfg(target_os = "macos")]
fn library(library: [u8; 32], source: &str, name: &str, constant: Option<u32>) -> Linked {
    let slot = |key| Arc::clone(made().0.lock().unwrap_or_else(|p| p.into_inner()).libraries.entry(key).or_default());
    let first = slot((library, None));
    let made = {
        let mut s = first.lock().unwrap_or_else(|p| p.into_inner());
        if s.is_none() {
            *s = Some(compiled(library, source, name));
        }
        s.clone().expect("the library made")
    };
    let split = match made {
        Libraries::Linked(l) => return l,
        Libraries::PerValue(split) => split,
    };
    let value = constant.unwrap_or_else(|| panic!("the Metal kernel {name} declares a function constant and is given none"));
    let of_value = slot((library, Some(value)));
    let mut s = of_value.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(Libraries::Linked(l)) = &*s {
        return l.clone();
    }
    let started = std::time::Instant::now();
    let mut split = (*split).clone();
    split.kernel = baked(&split.kernel, value);
    for u in &mut split.units {
        u.source = baked(&u.source, value);
    }
    let device = &super::shared::get().expect("a Metal device").device;
    let (l, units) = rerail_accel::score::phase("msl units", || linked(device, &split)).unwrap_or_else(|e| panic!("the Metal library of kernel {name} ({}, constant {value}): {e}", hex(&library[..8])));
    let seconds = started.elapsed().as_secs_f64();
    count(|c| c.front_end_s += seconds);
    let l = Linked { library: l, depth: Some(split.depth), _units: units, baked: true };
    *s = Some(Libraries::Linked(l.clone()));
    l
}

/// `library`'s compile: its split's units linked (or, declaring the function constant, the split, for each value's
/// library), else the shipped AIR library, else the front end's.
#[cfg(target_os = "macos")]
fn compiled(library: [u8; 32], source: &str, name: &str) -> Libraries {
    let device = &super::shared::get().expect("a Metal device").device;
    // A measurement aid: `RERAIL_DEVICE_TRACE` prints where each library is loaded.
    if std::env::var_os("RERAIL_DEVICE_TRACE").is_some() {
        eprintln!("RERAIL_DEVICE_TRACE a library loaded, kernel {name} (driver {} MB):\n{}", device.current_allocated_size() >> 20, std::backtrace::Backtrace::force_capture());
    }
    let started = std::time::Instant::now();
    let source_msl = msl(source, name).unwrap_or_else(|e| panic!("the Metal library of kernel {name} does not preprocess: {e}"));
    // A measurement aid: `RERAIL_METAL_UNITS=off` compiles a split source whole, as before decision 0571.
    let whole = std::env::var("RERAIL_METAL_UNITS").is_ok_and(|v| v == "off");
    if let Some(split) = rerail_ukl::split::split(&source_msl).filter(|_| !whole) {
        if source_msl.contains(FUNCTION_CONSTANT) {
            return Libraries::PerValue(Arc::new(split));
        }
        let (l, units) = rerail_accel::score::phase("msl units", || linked(device, &split)).unwrap_or_else(|e| panic!("the Metal library of kernel {name} ({}): {e}", hex(&library[..8])));
        let seconds = started.elapsed().as_secs_f64();
        count(|c| c.front_end_s += seconds);
        return Libraries::Linked(Linked { library: l, depth: Some(split.depth), _units: units, baked: false });
    }
    let shipped = places().shipped.as_ref().and_then(|d| shipped_air(d, &library, source, &source_msl, name));
    let l = match shipped {
        Some(file) => rerail_accel::score::phase("msl from shipped", || objc::rc::autoreleasepool(|| device.new_library_with_file(&file)))
            .unwrap_or_else(|e| panic!("the shipped Metal library {} (kernel {name}) does not load: {e}", file.display())),
        None => {
            let source = &*source_msl;
            let nonce;
            // `RERAIL_DIAG_MSL_NONCE`: every source made new to the system's shader cache, to measure first compiles.
            let text = match std::env::var("RERAIL_DIAG_MSL_NONCE") {
                Ok(n) => {
                    nonce = format!("{source}\n// {n}\n");
                    &nonce
                }
                Err(_) => source,
            };
            // A measurement's sources (`RERAIL_METAL_DUMP=<dir>`): each library's source by its digest, and the kernels
            // made of it, to compile apart and cold (`scripts/dev/metal/compile-time.swift`).
            if let Some(dir) = std::env::var_os("RERAIL_METAL_DUMP") {
                let stem = Path::new(&dir).join(hex(&library[..6]));
                if !stem.with_extension("metal").exists() {
                    let _ = std::fs::write(stem.with_extension("metal"), text);
                }
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(stem.with_extension("pipelines")) {
                    use std::io::Write as _;
                    let _ = writeln!(f, "{name}");
                }
            }
            let l = rerail_accel::score::phase("msl front end", || objc::rc::autoreleasepool(|| device.new_library_with_source(text, &metal::CompileOptions::new())))
                .unwrap_or_else(|e| panic!("the Metal library of kernel {name} ({}) does not compile: {e}", hex(&library[..8])));
            let seconds = started.elapsed().as_secs_f64();
            count(|c| c.front_end_s += seconds);
            l
        }
    };
    Libraries::Linked(Linked { library: l, depth: None, _units: Vec::new(), baked: false })
}

/// The shipped AIR library of `source` (`library` its digest for the device's tier, `msl` its text): the device's
/// tier's, else a lower tier's whose text is the same (decision 0645 §4: no feature of the device's text lost).
#[cfg(target_os = "macos")]
fn shipped_air(dir: &Path, library: &[u8; 32], source: &str, msl: &str, name: &str) -> Option<PathBuf> {
    let own = dir.join(format!("{}.metallib", hex(library)));
    if own.is_file() {
        return Some(own);
    }
    let target = rerail_ukl::Target::named(&places().target)?;
    target.runs().into_iter().skip(1).find_map(|lower| {
        let file = dir.join(format!("{}.metallib", hex(&Key::for_target(&lower, source, name, None).library)));
        (file.is_file() && msl_for(&lower, source, name).ok()?.as_ref() == msl).then_some(file)
    })
}

/// A split source's library (decision 0571): each unit a dynamic library, compiled level by level, a level's units
/// at once (one thread each), linking the units it calls; then the kernel's library, linking them all.
///
/// A unit is kept where its install name says, an absolute path: the store's `<device>/units/<split>/<name>.metallib`
/// (a temporary directory without a store), `<split>` the digest of every unit's source and the kernel's. Metal keeps
/// no dynamic library across processes, so a later process loads it from there; one that does not load (another
/// driver's, damaged, pruned) is compiled again.
#[cfg(target_os = "macos")]
fn linked(device: &Device, split: &rerail_ukl::split::Split) -> Result<(Library, Vec<metal::DynamicLibrary>), String> {
    let p = places();
    let mut d = Sha256::new();
    d.update(split.kernel.as_bytes());
    for u in &split.units {
        d.update(u.name.as_bytes());
        d.update([0]);
        d.update(u.source.as_bytes());
    }
    let digest: [u8; 32] = d.finalize().into();
    let base = p.store.clone().unwrap_or_else(|| std::env::temp_dir().join("rerail-metal-units"));
    let dir = base.join(&p.tag).join("units").join(hex(&digest[..16]));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut made: HashMap<&str, metal::DynamicLibrary> = HashMap::new();
    for level in split.levels() {
        // A level's units compile side by side on the caller's scoped threads (the one executor's, decision 0100).
        let built: Vec<(&str, Result<metal::DynamicLibrary, String>)> = rerail_accel::exec::scoped(|scope| {
            let running: Vec<_> = level
                .iter()
                .map(|u| {
                    let links: Vec<metal::DynamicLibrary> = u.calls.iter().map(|c| made[c.as_str()].clone()).collect();
                    let path = dir.join(format!("{}.metallib", u.name));
                    scope.spawn(move || (u.name.as_str(), unit(device, u, &links, &path)))
                })
                .collect();
            running.into_iter().map(|h| h.join().expect("a unit's compile")).collect()
        });
        for (name, d) in built {
            made.insert(name, d?);
        }
    }
    let units: Vec<metal::DynamicLibrary> = split.units.iter().map(|u| made[u.name.as_str()].clone()).collect();
    let l = objc::rc::autoreleasepool(|| {
        let o = metal::CompileOptions::new();
        o.set_libraries(&units.iter().map(|d| d.as_ref()).collect::<Vec<_>>());
        if let Some(dir) = std::env::var_os("RERAIL_METAL_DUMP") {
            let _ = std::fs::write(Path::new(&dir).join("kernel.metal"), &split.kernel);
            // Each unit's level and the units it links, and the pipeline's call depth.
            let mut t = format!("depth {}\n", split.depth);
            for level in split.levels() {
                for u in level {
                    t += &format!("unit {} {}\n", u.name, u.calls.join(" "));
                }
            }
            let _ = std::fs::write(Path::new(&dir).join("units.txt"), t);
        }
        device.new_library_with_source(&split.kernel, &o)
    })
    .map_err(|e| format!("the kernel's library, linking its units, does not compile: {e}"))?;
    Ok((l, units))
}

/// One unit's dynamic library: loaded from `path`, else compiled (linking `links`), made and kept there.
#[cfg(target_os = "macos")]
fn unit(device: &Device, u: &rerail_ukl::split::Unit, links: &[metal::DynamicLibrary], path: &Path) -> Result<metal::DynamicLibrary, String> {
    objc::rc::autoreleasepool(|| {
        let what = format!("unit {}", u.name);
        if path.is_file()
            && let Ok(d) = device.new_dynamic_library_with_url(&url_of(path))
        {
            // Kept before its exits were read: read on a G13 (decision 0672).
            rerail_device::compute_kernel_metal::refuse_exit_codes_in(device, path, &what)?;
            // Its use, for the store's pruning (the oldest unused first).
            let _ = std::fs::File::options().append(true).open(path).and_then(|f| f.set_modified(std::time::SystemTime::now()));
            return Ok(d);
        }
        let o = metal::CompileOptions::new();
        o.set_library_type(metal::MTLLibraryType::Dynamic);
        o.set_install_name(path.to_str().ok_or_else(|| format!("{}: not UTF-8", path.display()))?);
        o.set_libraries(&links.iter().map(|d| d.as_ref()).collect::<Vec<_>>());
        // A measurement's sources (`RERAIL_METAL_DUMP=<dir>`), for a split source: each unit's by its name, beside the
        // kernel's and `units.txt` (`linked`), to link and run apart as the engine does.
        if let Some(dir) = std::env::var_os("RERAIL_METAL_DUMP") {
            let _ = std::fs::write(Path::new(&dir).join(format!("{}.metal", u.name)), &u.source);
        }
        let lib = device.new_library_with_source(&u.source, &o).map_err(|e| format!("unit {} does not compile: {e}", u.name))?;
        let d = device.new_dynamic_library(&lib).map_err(|e| format!("unit {} is not made a dynamic library: {e}", u.name))?;
        // Kept whole: written apart, renamed over, so another process loads the old one or the new one. On a G13 its
        // code is read from there first, and a unit whose exits wrap refused (decision 0672).
        let tmp = path.with_file_name(format!("{}.{}.tmp.metallib", u.name, std::process::id()));
        let serialized = d.serialize_to_url(&url_of(&tmp));
        let read = match &serialized {
            Ok(_) => rerail_device::compute_kernel_metal::refuse_exit_codes_in(device, &tmp, &what),
            Err(e) if rerail_device::compute_kernel_metal::is_g13(device) => Err(format!("{what}: not serialized, so its Apple G13 code is not read (decision 0672): {e}")),
            Err(_) => Ok(()),
        };
        match read {
            Ok(()) if serialized.is_ok() => {
                let _ = std::fs::rename(&tmp, path);
            }
            Ok(()) => {}
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
        }
        Ok(d)
    })
}

/// Records `key` as wanted: its source in the store (once), and a line in this run's wanted list.
#[cfg(target_os = "macos")]
fn want(key: Key, source: &str, name: &str, constant: Option<u32>) {
    if !made().0.lock().unwrap_or_else(|p| p.into_inner()).wanted.insert(key.pipeline) {
        return;
    }
    count(|c| c.wanted += 1);
    let p = places();
    let Some(store) = p.store.as_ref() else { return };
    let src = store.join("src").join(format!("{}.metal", hex(&key.library)));
    if !src.is_file() {
        let _ = write_whole(&src, source.as_bytes());
    }
    let list = store.join(&p.tag).join("wanted").join(&p.run);
    let line = format!("{} {} {} {}\n", hex(&key.pipeline), hex(&key.library), name, constant.map_or("-".to_owned(), |c| c.to_string()));
    let _ = std::fs::create_dir_all(list.parent().expect("a wanted list's directory"));
    use std::io::Write as _;
    let _ = std::fs::File::options().create(true).append(true).open(&list).and_then(|mut f| f.write_all(line.as_bytes()));
}

/// The pipelines this process recorded as wanted.
pub fn wanted_here() -> u64 {
    counts().wanted
}

/// One wanted pipeline, read from a wanted list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub pipeline: String,
    pub library: String,
    pub name: String,
    pub constant: Option<u32>,
}

/// Which wanted lists `compile_wanted` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// The newest run's (of another process than this one).
    Last,
    /// Every run's.
    All,
}

fn wanted_lists(which: Which) -> Vec<PathBuf> {
    let p = places();
    let Some(store) = p.store.as_ref() else { return Vec::new() };
    let mut lists: Vec<PathBuf> = std::fs::read_dir(store.join(&p.tag).join("wanted"))
        .map(|d| d.flatten().map(|e| e.path()).filter(|f| f.file_name().is_some_and(|n| *n != *p.run && !n.to_string_lossy().contains(".tmp"))).collect())
        .unwrap_or_default();
    lists.sort();
    if which == Which::Last {
        lists = lists.pop().into_iter().collect();
    }
    lists
}

fn read_list(list: &Path) -> Vec<Wanted> {
    std::fs::read_to_string(list)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut w = l.split(' ');
            Some(Wanted { pipeline: w.next()?.to_owned(), library: w.next()?.to_owned(), name: w.next()?.to_owned(), constant: w.next()?.parse().ok() })
        })
        .collect()
}

/// The wanted pipelines not in the store yet, once each, from `which` lists.
pub fn pending(which: Which) -> Vec<Wanted> {
    let p = places();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for list in wanted_lists(which) {
        for w in read_list(&list) {
            let done = p.store.as_ref().is_some_and(|s| s.join(&p.tag).join(format!("{}.archive", w.pipeline)).is_file());
            if !done && seen.insert(w.pipeline.clone()) {
                out.push(w);
            }
        }
    }
    out
}

/// One compile `compile_wanted` did.
#[cfg(target_os = "macos")]
#[derive(Clone, Debug)]
pub struct Compiled {
    pub name: String,
    pub pipeline: String,
    pub seconds: f64,
    /// Why it was not compiled (its source gone from the store).
    pub skipped: Option<String>,
}

/// Compiles the wanted pipelines of `which` lists not in the store yet, on this thread, each under a lock that
/// other processes compiling the store respect (a pipeline another holds is skipped). `limit` bounds how many (an
/// upkeep step's one). Lists whose every pipeline is in the store are removed.
#[cfg(target_os = "macos")]
pub fn compile_wanted(which: Which, limit: usize) -> Vec<Compiled> {
    let p = places();
    let Some(store) = p.store.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    for w in pending(which).into_iter().take(limit) {
        let src = store.join("src").join(format!("{}.metal", w.library));
        let Ok(source) = std::fs::read_to_string(&src) else {
            out.push(Compiled { name: w.name, pipeline: w.pipeline, seconds: 0.0, skipped: Some("its source is not in the store".to_owned()) });
            continue;
        };
        let Some(_lock) = Lock::take(&store.join(&p.tag).join(format!("{}.lock", w.pipeline))) else {
            out.push(Compiled { name: w.name, pipeline: w.pipeline, seconds: 0.0, skipped: Some("another process compiles it".to_owned()) });
            continue;
        };
        let key = Key::of(&source, &w.name, w.constant);
        if hex(&key.pipeline) != w.pipeline {
            out.push(Compiled { name: w.name, pipeline: w.pipeline, seconds: 0.0, skipped: Some("its stored source is another".to_owned()) });
            continue;
        }
        let started = std::time::Instant::now();
        let _ = make(key, &source, &w.name, w.constant, true);
        let seconds = started.elapsed().as_secs_f64();
        rerail_accel::forms::compiled("msl-pipeline", &w.pipeline, &w.name, seconds, true);
        out.push(Compiled { name: w.name, pipeline: w.pipeline, seconds, skipped: None });
    }
    for list in wanted_lists(Which::All) {
        let all_done = read_list(&list).iter().all(|w| store.join(&p.tag).join(format!("{}.archive", w.pipeline)).is_file());
        if all_done {
            let _ = std::fs::remove_file(&list);
        }
    }
    out
}

/// An exclusive lock on a file, released when dropped or when the process ends (`flock`).
#[cfg(target_os = "macos")]
struct Lock(#[allow(dead_code, reason = "held for its flock")] std::fs::File);

#[cfg(target_os = "macos")]
impl Lock {
    fn take(path: &Path) -> Option<Lock> {
        use std::os::fd::AsRawFd;
        let _ = std::fs::create_dir_all(path.parent()?);
        let f = std::fs::File::options().create(true).truncate(false).write(true).open(path).ok()?;
        // SAFETY: an open file's descriptor.
        (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(Lock(f))
    }
}

/// The store's files, and their bytes: archives (this device's and others'), sources, wanted lists.
#[derive(Clone, Copy, Debug, Default)]
pub struct Size {
    pub archives: u64,
    pub archive_bytes: u64,
    pub sources: u64,
    pub source_bytes: u64,
    pub wanted_lists: u64,
}

pub fn size() -> Size {
    let mut s = Size::default();
    let Some(store) = store_dir() else { return s };
    for e in walk(&store) {
        let len = e.1;
        match e.0.extension().and_then(|x| x.to_str()) {
            Some("archive") => {
                s.archives += 1;
                s.archive_bytes += len;
            }
            Some("metal") => {
                s.sources += 1;
                s.source_bytes += len;
            }
            _ if e.0.parent().is_some_and(|d| d.ends_with("wanted")) => s.wanted_lists += 1,
            _ => {}
        }
    }
    s
}

fn walk(dir: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                stack.push(e.path());
            } else {
                out.push((e.path(), m.len(), m.modified().unwrap_or(std::time::UNIX_EPOCH)));
            }
        }
    }
    out
}

/// Keeps the store's archives within `max_bytes`: the least recently used go first (another device's or OS
/// build's are never used again here, so they go with them), and sources no wanted list names and no archive
/// was made from.
pub fn prune(max_bytes: u64) -> u64 {
    let Some(store) = store_dir() else { return 0 };
    let mut archives: Vec<_> = walk(&store).into_iter().filter(|e| e.0.extension().is_some_and(|x| x == "archive")).collect();
    let mut total: u64 = archives.iter().map(|e| e.1).sum();
    archives.sort_by_key(|e| e.2);
    let mut removed = 0;
    for (path, len, _) in archives {
        if total <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
            removed += 1;
        }
    }
    removed
}

/// The store's bound: `RERAIL_METAL_KERNELS_MB`, else 2 GB.
pub fn max_bytes() -> u64 {
    std::env::var("RERAIL_METAL_KERNELS_MB").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(2048) << 20
}

/// Upkeep's job (decision 0190): when the machine is idle, compiles the wanted pipelines one a step, newest run's
/// first, and keeps the store within its bound.
#[cfg(target_os = "macos")]
pub struct Maintenance {
    pruned: bool,
}

#[cfg(target_os = "macos")]
impl Maintenance {
    pub fn new() -> Maintenance {
        Maintenance { pruned: false }
    }
}

#[cfg(target_os = "macos")]
impl Default for Maintenance {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "macos")]
impl rerail_accel::upkeep::Job for Maintenance {
    fn name(&self) -> String {
        "metal-kernels compile and prune".to_owned()
    }

    fn due(&mut self) -> rerail_accel::upkeep::Due {
        if !pending(Which::All).is_empty() || !self.pruned {
            rerail_accel::upkeep::Due::Idle { starve: std::time::Duration::from_secs(24 * 3600) }
        } else {
            rerail_accel::upkeep::Due::No
        }
    }

    fn step(&mut self, _slice: &rerail_accel::upkeep::Slice) -> Result<rerail_accel::upkeep::Step, String> {
        if compile_wanted(Which::All, 1).is_empty() {
            prune(max_bytes());
            // The device layer's store (CUDA's cubins, OpenCL's binaries, the CPU's libraries; decision 0440 step B).
            rerail_device::store::prune(rerail_device::store::max_bytes());
            self.pruned = true;
            return Ok(rerail_accel::upkeep::Step::Done);
        }
        Ok(rerail_accel::upkeep::Step::More)
    }
}

/// Ships the fixed kernels of the store `from` (its manifest, `fixed.list`: what runs on this machine compiled
/// through [`pipeline_fixed`]) into `dir`: this device's archive of each kernel (`<device>/<pipeline>.archive`,
/// which skips the back end) and, with `air`, each library's AIR (`<library>.metallib`, keyed by its tier's text: a G13's
/// is its own, `apple7-g13`, decision 0672: skips the front end), made by Xcode's offline compiler (its Metal Toolchain component). Run on another device into the same
/// `dir`, it adds that device's archives. A source that does not compile is an error.
#[cfg(target_os = "macos")]
pub fn ship(dir: &Path, from: &Path, air: bool, targets: &[rerail_ukl::Target]) -> Result<Vec<String>, String> {
    let device = &super::shared::get().ok_or("no Metal device")?.device;
    let tag = device_tag(device);
    let manifest = std::fs::read_to_string(from.join("fixed.list")).map_err(|e| format!("{}: {e} (run the engine with this store first)", from.join("fixed.list").display()))?;
    let mut by_library: std::collections::BTreeMap<String, Vec<(String, Option<u32>)>> = Default::default();
    for line in manifest.lines() {
        let mut w = line.split(' ');
        let (Some(library), Some(name), Some(constant)) = (w.next(), w.next(), w.next()) else { continue };
        let kernels = by_library.entry(library.to_owned()).or_default();
        let k = (name.to_owned(), constant.parse().ok());
        if !kernels.contains(&k) {
            kernels.push(k);
        }
    }
    let mut lines = Vec::new();
    let mut stale = 0;
    for (library, kernels) in &by_library {
        let raw = std::fs::read_to_string(from.join("src").join(format!("{library}.metal"))).map_err(|e| format!("the source of {library}: {e}"))?;
        // The manifest keeps every build's fixed kernels: a library this build keys apart (another UKL library, or
        // another tier) is an older build's, and not shipped.
        if hex(&Key::of(&raw, "", None).library) != *library {
            stale += 1;
            continue;
        }
        let source = msl(&raw, library)?.into_owned();
        // A split source (decision 0571) is its units, compiled in seconds where it runs: no AIR or archive shipped.
        if let Some(split) = rerail_ukl::split::split(&source) {
            lines.push(format!("{} {:>3} kernels  split into {} units: compiled where it runs", &library[..16], kernels.len(), split.units.len()));
            continue;
        }
        let lib = dir.join(format!("{library}.metallib"));
        let started = std::time::Instant::now();
        // AIR for each tier asked for (decision 0645 step 3; `--air` alone: the device's), each from its own text by its
        // own key. The library store's name is the device's tier's key.
        let own = rerail_ukl::Target::named(&places().target).into_iter().collect::<Vec<_>>();
        for t in if targets.is_empty() && air { &own[..] } else { targets } {
            let rerail_ukl::Backend::Metal { version } = t.backend else { continue };
            let key = Key::for_target(&t.name, &raw, library, None);
            let file = dir.join(format!("{}.metallib", hex(&key.library)));
            if file.is_file() {
                continue;
            }
            let text = msl_for(&t.name, &raw, library)?;
            let code = rerail_device::device::compile_offline(&t.name, Some(version), &text, &format!("{library} ({})", t.name))?;
            write_whole(&file, &code).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        let l = if lib.is_file() {
            device.new_library_with_file(&lib).map_err(|e| format!("{}: {e}", lib.display()))?
        } else {
            objc::rc::autoreleasepool(|| device.new_library_with_source(&source, &metal::CompileOptions::new())).map_err(|e| format!("{library}: {e}"))?
        };
        let front = started.elapsed().as_secs_f64();
        let started = std::time::Instant::now();
        for (name, constant) in kernels {
            let key = Key::of(&source, name, *constant);
            let path = dir.join(&tag).join(format!("{}.archive", hex(&key.pipeline)));
            if path.is_file() {
                continue;
            }
            objc::rc::autoreleasepool(|| -> Result<(), String> {
                let constants = constant.map(|value| {
                    let c = metal::FunctionConstantValues::new();
                    c.set_constant_value_at_index((&value as *const u32).cast(), metal::MTLDataType::UInt, 0);
                    c
                });
                let function = l.get_function(name, constants).map_err(|e| format!("{library} {name}: {e}"))?;
                let descriptor = metal::ComputePipelineDescriptor::new();
                descriptor.set_label(name);
                descriptor.set_compute_function(Some(&function));
                let archive = device.new_binary_archive_with_descriptor(&metal::BinaryArchiveDescriptor::new())?;
                archive.add_compute_pipeline_functions_with_descriptor(&descriptor).map_err(|e| format!("{library} {name}: {e}"))?;
                std::fs::create_dir_all(path.parent().expect("a device's directory")).map_err(|e| e.to_string())?;
                archive.serialize_to_url(&url_of(&path)).map_err(|e| format!("{}: {e}", path.display()))?;
                // On a G13, read (decision 0672): a kernel whose exits wrap is not shipped.
                rerail_device::compute_kernel_metal::refuse_exit_codes_in(device, &path, &format!("{library} {name}")).inspect_err(|_| {
                    let _ = std::fs::remove_file(&path);
                })?;
                Ok(())
            })?;
        }
        let names: Vec<&str> = kernels.iter().map(|(n, _)| n.as_str()).take(3).collect();
        lines.push(format!("{} {:>3} kernels  front end {:>7.2} s  back end {:>7.2} s  {}{}", &library[..16], kernels.len(), front, started.elapsed().as_secs_f64(), names.join(" "), if kernels.len() > 3 { " …" } else { "" }));
    }
    if stale > 0 {
        lines.push(format!("{stale} libraries of other builds in the manifest, not shipped"));
    }
    Ok(lines)
}

/// Starts this run's maintenance compile when it went without kernels (`Mode::Defer`): the engine, again, as
/// `kernels compile --last --idle` in a process of its own, detached, at the background priority. Off with
/// `RERAIL_METAL_MAINTENANCE=off`.
#[cfg(target_os = "macos")]
pub fn spawn_maintenance(engine: &Path) -> Option<u32> {
    if wanted_here() == 0 || std::env::var("RERAIL_METAL_MAINTENANCE").is_ok_and(|v| v == "off") || store_dir().is_none() {
        return None;
    }
    use std::os::unix::process::CommandExt;
    let mut c = std::process::Command::new(engine);
    c.args(["kernels", "compile", "--all", "--idle"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    // SAFETY: `setsid` only, between fork and exec: the child leaves the run's session and process group.
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    c.spawn().ok().map(|child| child.id())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// Decision 0645 §4: on an `apple10` device (the M5), a lower tier's shipped AIR is taken where its text is the
    /// device's, and not where it differs (a source taking the matrix header, whose `apple10` text has the M5's unit).
    #[test]
    fn a_lower_tiers_air_is_taken_only_for_the_same_text() {
        if super::super::shared::get().is_none() || places().target != "apple10" {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rerail-air-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let plain = "#include <ukl/backend.h>\nUKL_DEFINE_KERNEL(air, air_tier_test, RWBUFFER, uint32_t, o, \"[n]\", GID0, uint32_t, i, ) { o[i] = i * 7u; }\n";
        let matrix = format!("#include <ukl/matrix.h>\n{plain}");
        for (source, same) in [(plain.to_owned(), true), (matrix, false)] {
            let own = msl_for("apple10", &source, "air_tier_test").unwrap().into_owned();
            let lower = msl_for("apple7", &source, "air_tier_test").unwrap().into_owned();
            assert_eq!(own == lower, same, "the tiers' texts are {}", if same { "the same" } else { "different" });
            let code = rerail_device::device::compile_offline("apple7", Some(310), &lower, "air_tier_test").unwrap_or_else(|e| panic!("{e}"));
            let file = dir.join(format!("{}.metallib", hex(&Key::for_target("apple7", &source, "air_tier_test", None).library)));
            std::fs::write(&file, code).unwrap();
            let library = Key::for_target("apple10", &source, "air_tier_test", None).library;
            let found = shipped_air(&dir, &library, &source, &own, "air_tier_test");
            assert_eq!(found.as_deref(), same.then_some(file.as_path()), "apple7's AIR taken exactly where its text is the M5's");
            if let Some(f) = found {
                let device = &super::super::shared::get().unwrap().device;
                let l = device.new_library_with_file(&f).unwrap();
                assert!(l.get_function("air_tier_test", None).is_ok(), "the kernel is in apple7's library");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The tests that make kernels or read the process's made ones: one at a time, since one releases them all
    /// (`release`) and another reads what it made.
    static MADE: Mutex<()> = Mutex::new(());

    fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
        MADE.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Decision 0571: a split source that declares the function constant (as the JIT's, whose barriered functions read
    /// the batch's tape format) is a library a value, the value baked into its units, since a dynamic library holds no
    /// unresolved function constant. Each value's pipeline is made.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_split_source_with_a_function_constant_is_a_library_a_value() {
        if super::super::shared::get().is_none() {
            return;
        }
        let _one = one_at_a_time();
        let source = r#"#include <metal_stdlib>
using namespace metal;
constant uint32_t c [[function_constant(0)]];
static __attribute__((noinline)) uint low(threadgroup uint* t, uint x) {
    t[0] = x + c;
    threadgroup_barrier(mem_flags::mem_threadgroup);
    return t[0];
}
kernel void kernels_constant_split_test(device uint* out [[buffer(0)]], uint i [[thread_position_in_grid]]) {
    threadgroup uint t[1];
    out[i] = low(t, i);
}
"#;
        let name = "kernels_constant_split_test";
        assert!(rerail_ukl::split::split(source).is_some(), "the source splits");
        let library = Key::of(source, name, None).library;
        for value in [16, 3] {
            let linked = super::library(library, source, name, Some(value));
            assert!(linked.baked && linked.depth.is_some(), "value {value}: split, the value baked in");
            let _ = function(source, name, Some(value));
        }
        let held = made();
        let m = held.0.lock().unwrap();
        assert!(matches!(m.libraries.get(&(library, None)).and_then(|s| s.lock().unwrap().clone()), Some(Libraries::PerValue(_))), "the source's split kept");
        assert!([16, 3].iter().all(|v| m.libraries.contains_key(&(library, Some(*v)))), "a library a value");
    }

    /// Decision 0395: a pipeline compiled once is in the store, and made from its archive once this process's
    /// memory is released (as a process that never compiled it would); `ready` in `defer` says `None` for one not
    /// compiled and records it as wanted; once compiled (as maintenance does), `ready` finds it.
    #[test]
    fn a_pipeline_is_kept_in_the_store_and_wanted_ones_compiled_later() {
        let _one = one_at_a_time();
        if super::super::shared::get().is_none() || store_dir().is_none() {
            return;
        }
        let source = "#include <ukl/backend.h>\nUKL_DEFINE_KERNEL(store, kernels_store_test, RWBUFFER, uint32_t, o, \"[n]\", GID0, uint32_t, i, ) { o[i] = i * 3u; }\n";
        let name = "kernels_store_test";
        let _ = function(source, name, None);
        assert!(archive_path(&Key::of(source, name, None)).is_some(), "its archive is in the store");
        release();
        // This thread's counts: other tests make pipelines beside this one, and `release` drops theirs too.
        let before = here();
        let _ = function(source, name, None);
        assert_eq!(here().0, before.0 + 1, "made again from its archive");
        assert_eq!(here().1, before.1, "not compiled again");

        let other = source.replace("i * 3u", "i * 5u");
        let key = Key::of(&other, name, None);
        if let Some(old) = archive_path(&key) {
            std::fs::remove_file(old).unwrap();
        }
        release();
        set_mode(rerail_context::shared_here().machine(), Mode::Defer);
        assert!(ready_function(&other, name, None).is_none(), "not compiled: the caller runs another form");
        assert!(made().0.lock().unwrap().wanted.contains(&key.pipeline), "recorded as wanted");
        assert!(store_dir().unwrap().join("src").join(format!("{}.metal", hex(&key.library))).is_file(), "its source in the store");
        let _ = make(key, &other, name, None, true);
        release();
        assert!(ready_function(&other, name, None).is_some(), "compiled, it is ready from its archive");
        set_mode(rerail_context::shared_here().machine(), Mode::Wait);
    }

    /// The kernel of decision 0672's reproduction: `n` calls of a loop whose early return skips the code after it,
    /// in the kernel (`unit` false) or in a function of its own with a barrier, a split unit (decision 0571).
    fn exits_source(n: usize, unit: bool) -> String {
        let mut s = String::from(
            "#include <metal_stdlib>\nusing namespace metal;\n\
             static inline uint find(device const uchar* p, uint n, uint key, device uint* out) {\n\
             for (uint i = 0; i < n; i++) { if (p[i] == key) return i; out[1u + (i & 7u)] += 1u; }\n\
             out[9] = key;\n\
             for (uint i = 0; i < n; i++) if (p[i] == (key ^ 8u)) return 100u + i;\n\
             return 0xffffffffu;\n}\n",
        );
        s += if unit { "static __attribute__((noinline)) uint finds(device const uchar* p, uint n, device uint* out, threadgroup uint* t) {\n" } else { "kernel void kernels_exits_test(device const uchar* p [[buffer(0)]], device uint* out [[buffer(1)]], constant uint& n [[buffer(2)]]) {\n" };
        s += "    uint acc = 0u;\n";
        for j in 0..n {
            s += &format!("    acc = acc * 31u + find(p, n, (acc + {j}u) & 15u, out);\n");
        }
        s += if unit { "    t[0] = acc;\n    threadgroup_barrier(mem_flags::mem_threadgroup);\n    return t[0];\n}\nkernel void kernels_exits_test(device const uchar* p [[buffer(0)]], device uint* out [[buffer(1)]], constant uint& n [[buffer(2)]]) {\n    threadgroup uint t[1];\n    out[0] = finds(p, n, out, t);\n}\n" } else { "    out[0] = acc;\n}\n" };
        s
    }

    /// Decision 0672: on an Apple G13 (M1) a kernel whose loop exits the back end numbers past 255 (67 calls of the
    /// reproduction's loop) is refused, as a whole kernel (its binary archive read) and as a split unit (its dynamic
    /// library read); 10 calls are made. Elsewhere all are made.
    #[test]
    fn a_kernel_whose_exits_the_g13_numbers_past_255_is_refused() {
        let Some(shared) = super::super::shared::get() else { return };
        let _one = one_at_a_time();
        let g13 = rerail_device::compute_kernel_metal::is_g13(&shared.device);
        for unit in [false, true] {
            for n in [10, 67] {
                let source = exits_source(n, unit);
                assert_eq!(rerail_ukl::split::split(&source).is_some(), unit, "split as meant");
                let made = std::panic::catch_unwind(|| function(&source, "kernels_exits_test", None));
                let refused = g13 && n == 67;
                match made {
                    Ok(_) => assert!(!refused, "{n} calls (unit {unit}) on a G13: made, not refused"),
                    Err(e) => {
                        let message = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                        assert!(refused, "{n} calls (unit {unit}): {message}");
                        assert!(message.contains("decision 0672") && message.contains("past 255"), "{message}");
                    }
                }
            }
        }
    }
}
