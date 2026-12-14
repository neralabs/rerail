//! Deferrable slabs (decision 0295 §1): a block in a file-backed shared mapping, written by the host or by a kernel
//! through a no-copy wrap, and handed at a wave's end to the store's writer, which makes the OS write it back.
//!
//! The hand-off has two halves, on two threads:
//!
//! - **`Deferrable::seal`**, on the wave's thread once the wave's command buffers have completed: the wrap is let
//!   go, the length written, the block made read-only to its readers. Its state stays open. Nothing here waits for
//!   the disk: on macOS `msync` and `munmap` of the host's dirty pages both wait for the writes (0295 §7).
//! - **`Sealed::write_back`**, on the writer: `msync` of the mapping (the host's dirty pages), the mapping unmapped
//!   once its readers let go (the GPU driver holds the pages a kernel wrote wired until then, and a wired page is
//!   never written back), the file truncated to the length, mapped again read-only and `msync`ed with `MS_SYNC` (the
//!   kernel's pages, dirty since they were wired), and only then the header's state written, frozen. A segment whose
//!   state says frozen has every page written back; one that does not is not trusted (`Block::open_file`).
//!
//! A block no device wrapped (the host's writes alone) is written back in place: one `MS_SYNC`, the truncation and
//! the state, and its mapping and readers stay.
//!
//! Each `MS_SYNC` of the host's pages waits only with `Flush::Synced` (decision 0481); by default the OS writes them
//! back at its own pace. A kernel's pages on macOS are written back in every mode, since the OS never writes them.
//!
//! Nothing else writes a kernel's pages back: not `sync`, not the OS's flush, not the process's exit (0295 §7). So
//! the state written last is what makes them safe.
//!
//! On Windows the mapping is `CreateFileMappingW`'s view (`crate::windows`), flushed with `FlushViewOfFile` (and
//! `FlushFileBuffers` where a flush waits). Windows truncates no file a view maps: a host-written block keeps its
//! readers' view, so its file is cut to the length when the last view goes, and until then `Block::open_file` reads
//! a frozen block's length from its header.

use crate::block::{Backing, Block, FROZEN, Flush, Frozen, Header};
use std::fs::File;
#[cfg(windows)]
use std::fs::OpenOptions;
use std::io;
#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use std::sync::Mutex;
use std::sync::{Arc, Weak};
use std::time::Duration;

/// A file's shared mapping: unmapped when the last of its holders (the block's backing, the hand-off) lets go.
struct Mapping {
    vm: crate::mem::VmMapping,
    /// Wrapped for a device: a kernel may have written it, so its write-back unmaps it first (module doc).
    wrapped: bool,
    /// The no-copy wrap the GPU binds the block through, made once with the mapping; let go at the seal.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    gpu: Mutex<Option<rerail_device::device::Buffer>>,
    /// Windows: the file and the length it is cut to once this view goes (no view may be cut; module doc).
    #[cfg(windows)]
    cut: Mutex<Option<(PathBuf, u64)>>,
}

unsafe impl Send for Mapping {}
unsafe impl Sync for Mapping {}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the mapping's own, which nothing reads after its last holder.
        unsafe { crate::mem::release_guarded(self.vm) };
        #[cfg(windows)]
        if let Some((path, length)) = self.cut.get_mut().unwrap_or_else(|e| e.into_inner()).take() {
            // Best effort: a file left longer still opens frozen (`Block::open_file` reads its header's length).
            let _ = OpenOptions::new().write(true).open(path).and_then(|f| f.set_len(length));
        }
    }
}

/// The block's view of the mapping.
struct Shared(Arc<Mapping>);

impl Backing for Shared {
    fn base(&self) -> *mut u8 {
        self.0.vm.base
    }

    fn len(&self) -> usize {
        self.0.vm.len
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn buffer(&self) -> Option<rerail_device::device::Buffer> {
        self.0.gpu.lock().unwrap().clone()
    }
}

/// An open deferrable block: written by the wave, then sealed.
pub struct Deferrable {
    /// Taken at the seal.
    block: Option<Block>,
    mapping: Arc<Mapping>,
    path: PathBuf,
    kind: u32,
    /// Told once, at the seal or when dropped unsealed: the slab has left its owner's budget (the pool's live leases).
    on_release: Option<Box<dyn FnOnce() + Send>>,
}

impl Drop for Deferrable {
    fn drop(&mut self) {
        if let Some(f) = self.on_release.take() {
            f();
        }
    }
}

impl Deferrable {
    /// A block of `kind` in the file at `path`, `len` bytes (a page multiple) mapped shared. `fresh`: the file is
    /// new, so it reads zero; else it holds an earlier segment's bytes and every allocation is zeroed as it is made.
    /// With a device, the mapping is wrapped for it once, here.
    pub fn create(
        path: &Path,
        kind: u32,
        len: usize,
        fresh: bool,
        #[cfg(any(target_os = "macos", target_os = "linux", windows))] device: Option<&rerail_device::device::Device>,
    ) -> io::Result<Deferrable> {
        let len = len.max(crate::block::PAGE).div_ceil(crate::block::PAGE) * crate::block::PAGE;
        let f = crate::mapped::open_write(path, true, fresh)?;
        #[cfg(windows)]
        let _ = crate::windows::sparse(&f);
        f.set_len(len as u64)?;
        let vm = crate::mem::map_file_guarded(&f, len, true, crate::mem::VmOptions::for_file(len, true))?;
        // SAFETY: the mapping outlives the wrap, which it holds and lets go at the seal, before it is unmapped.
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let gpu = match device.map(|d| unsafe { rerail_device::device::wrap_host_memory(d, vm.base, len) }).transpose() {
            Ok(g) => g,
            Err(e) => {
                unsafe { crate::mem::release_guarded(vm) };
                return Err(io::Error::other(e));
            }
        };
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let wrapped = gpu.is_some();
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        let wrapped = false;
        let mapping = Arc::new(Mapping {
            vm,
            wrapped,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            gpu: Mutex::new(gpu),
            #[cfg(windows)]
            cut: Mutex::new(None),
        });
        let block = Block::over_with(kind, Box::new(Shared(mapping.clone())), !fresh);
        Ok(Deferrable { block: Some(block), mapping, path: path.to_owned(), kind, on_release: None })
    }

    pub fn block(&self) -> &Block {
        self.block.as_ref().expect("an open deferrable block")
    }

    /// The mapping's length: the slab's size class, as the pool knows it.
    pub fn slab_len(&self) -> usize {
        self.mapping.vm.len
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Sets what the seal (or a drop unsealed) tells its owner, once.
    pub fn on_release(&mut self, f: impl FnOnce() + Send + 'static) {
        self.on_release = Some(Box::new(f));
    }

    /// The wave's half (module doc): every command buffer that used the block has completed, which its ledger checks
    /// (decision 0487 step 3: a seal under queued GPU work fails, since the work would write pages the writer reads).
    /// Does not wait for the disk.
    pub fn seal(mut self) -> Sealed {
        let block = self.block.take().expect("an open deferrable block");
        assert!(block.ledger().quiet(), "deferrable slab {}: sealed with GPU work that uses it queued (wait for its fence first)", self.path.display());
        let (mapping, path, kind) = (self.mapping.clone(), std::mem::take(&mut self.path), self.kind);
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        {
            block.release_device_buffer();
            mapping.gpu.lock().unwrap().take();
        }
        let length = block.used();
        let frozen = block.seal();
        // `self` dropped here tells the owner (`on_release`).
        drop(self);
        Sealed { frozen, mapping, path, kind, length }
    }
}

/// A sealed deferrable block, on its way to the writer: read in place meanwhile.
pub struct Sealed {
    frozen: Frozen,
    mapping: Arc<Mapping>,
    path: PathBuf,
    kind: u32,
    length: usize,
}

impl Sealed {
    /// A reader's handle: the block as it was sealed, in the wave's mapping. The writer's unmap waits for every
    /// reader to let go, so a reader holds it for a read, not for a run.
    pub fn reader(&self) -> Frozen {
        self.frozen.clone()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn length(&self) -> usize {
        self.length
    }

    /// The mapping's length: the slab's size class, for `return_deferrable` once archived.
    pub fn slab_len(&self) -> usize {
        self.mapping.vm.len
    }

    /// The writer's half (module doc). Returns the block mapped again read-only and frozen, its pages written back as
    /// `flush` says (decision 0481): with `Synced` on the disk; otherwise the OS's to write, at its own pace. A
    /// kernel's pages on macOS are written back whatever `flush` says: the OS never writes back a page the GPU wired,
    /// so that is what makes them the file's at all.
    pub fn write_back(self, flush: Flush) -> io::Result<Frozen> {
        let Sealed { frozen, mapping, path, kind, length } = self;
        // Written by the host alone: no page is wired, so one `MS_SYNC` writes every one, and the mapping stays,
        // its readers reading on (the block a queued write's readers hold).
        if !mapping.wrapped {
            let f = crate::mapped::open_write(&path, false, false)?;
            if flush.waits() {
                flush_pages(mapping.vm.base, length, Some(&f))?;
            } else {
                // On Windows, flush dirty mapped pages into the file cache before writing `FROZEN` via `WriteFile`
                // and marking the file read-only so another process opening the segment never sees `FROZEN` ahead of
                // unflushed sparse pages (FlushViewOfFile is async and does not wait for disk).
                #[cfg(windows)]
                crate::windows::flush_view(mapping.vm.base, length)?;
            }
            #[cfg(unix)]
            f.set_len(length as u64)?;
            #[cfg(windows)]
            {
                *mapping.cut.lock().unwrap() = Some((path.clone(), length as u64));
            }
            write_at(&f, &FROZEN.to_ne_bytes(), std::mem::offset_of!(Header, state) as u64)?;
            // Frozen: read-only on disk too (`mapped`, decision 0574).
            crate::mapped::mark_frozen(&f)?;
            let _ = kind;
            return Ok(frozen);
        }
        // The host's dirty pages: written now, on this thread. A kernel's are wired and skipped.
        start_pages(mapping.vm.base, length)?;
        // The unmap, once the readers let go: the driver's wire on a kernel's pages ends with it.
        let gone: Weak<Mapping> = Arc::downgrade(&mapping);
        drop(mapping);
        drop(frozen);
        let mut wait = Duration::from_micros(50);
        while gone.strong_count() > 0 {
            std::thread::sleep(wait);
            wait = (wait * 2).min(Duration::from_millis(10));
        }
        let f = crate::mapped::open_write(&path, false, false)?;
        f.set_len(length as u64)?;
        // The kernel's pages, dirty since their wire, written back through a mapping of their own. The driver lets go
        // of them some time after the unmap (190–260 ms measured, whatever the size), and an `msync` meanwhile skips
        // them and still succeeds: so it is repeated until no page of the range is dirty.
        {
            let p = map_shared(&f, length, false)?;
            let r = written_back(p, length, flush, &f);
            // SAFETY: the mapping just made, read no more.
            unsafe { unmap(p, length) };
            r?;
        }
        // The state, last; then the file read-only (`mapped`, decision 0574).
        write_at(&f, &FROZEN.to_ne_bytes(), std::mem::offset_of!(Header, state) as u64)?;
        crate::mapped::mark_frozen(&f)?;
        drop(f);
        Block::open_file(&path, kind).map_err(io::Error::other)
    }
}

/// How long the writer waits for the driver to let go of a range's pages before it gives the segment up.
#[cfg(target_os = "macos")]
const LET_GO: Duration = Duration::from_secs(10);

/// `msync`s the range with `MS_SYNC` until no page of it is dirty (`mincore`): a page still wired for the GPU is
/// skipped by each `msync` until the driver lets go of it.
#[cfg(target_os = "macos")]
fn written_back(base: *mut u8, len: usize, _: Flush, _: &File) -> io::Result<()> {
    let pages = len.div_ceil(crate::block::PAGE);
    let mut v = vec![0 as libc::c_char; pages];
    let start = std::time::Instant::now();
    let mut wait = Duration::from_millis(1);
    loop {
        flush_pages(base, len, None)?;
        if unsafe { libc::mincore(base as *const libc::c_void, len, v.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let dirty = v.iter().filter(|&&c| c as i32 & (libc::MINCORE_MODIFIED | libc::MINCORE_MODIFIED_OTHER) != 0).count();
        if dirty == 0 {
            return Ok(());
        }
        if start.elapsed() > LET_GO {
            return Err(io::Error::other(format!("{dirty} of {pages} pages still dirty after {LET_GO:?}: not written back")));
        }
        std::thread::sleep(wait);
        wait = (wait * 2).min(Duration::from_millis(20));
    }
}

/// With `Synced`, writes the range back and waits for it; otherwise the OS writes it (decision 0481). Off macOS no
/// device wire keeps a page from its write-back, so one flush writes every dirty page; and Linux's `mincore` reports
/// a page's residency only, never whether it is dirty.
#[cfg(not(target_os = "macos"))]
fn written_back(base: *mut u8, len: usize, flush: Flush, f: &File) -> io::Result<()> {
    if !flush.waits() {
        return Ok(());
    }
    flush_pages(base, len, Some(f))
}

/// `len` bytes of `f` mapped shared, read and written (`writable`) or read.
#[cfg(unix)]
fn map_shared(f: &File, len: usize, writable: bool) -> io::Result<*mut u8> {
    let prot = if writable { libc::PROT_READ | libc::PROT_WRITE } else { libc::PROT_READ };
    // SAFETY: the file's own descriptor, open for the call; the system picks the address.
    let p = unsafe { libc::mmap(std::ptr::null_mut(), len, prot, libc::MAP_SHARED, f.as_raw_fd(), 0) };
    if p == libc::MAP_FAILED { Err(io::Error::last_os_error()) } else { Ok(p.cast()) }
}

#[cfg(windows)]
fn map_shared(f: &File, len: usize, writable: bool) -> io::Result<*mut u8> {
    crate::windows::map_file(f, len, writable)
}

/// # Safety
/// The whole of a mapping `map_shared` made, read no more.
#[cfg(unix)]
unsafe fn unmap(base: *mut u8, len: usize) {
    unsafe { libc::munmap(base.cast(), len) };
}

#[cfg(windows)]
unsafe fn unmap(base: *mut u8, _len: usize) {
    crate::windows::unmap_view(base);
}

/// The range's dirty pages written back, waited for: `msync(MS_SYNC)`; on Windows `FlushViewOfFile`, then
/// `FlushFileBuffers` of `f` (the view's flush does not wait for the disk).
fn flush_pages(base: *mut u8, len: usize, f: Option<&File>) -> io::Result<()> {
    if len == 0 {
        return Ok(());
    }
    #[cfg(unix)]
    {
        let _ = f;
        // SAFETY: a range of the caller's mapping.
        if unsafe { libc::msync(base.cast(), len, libc::MS_SYNC) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        crate::windows::flush_view(base, len)?;
        match f {
            Some(f) => f.sync_data(),
            None => Ok(()),
        }
    }
}

/// The range's dirty pages' write-back started, not waited for: `msync(MS_ASYNC)`; on Windows `FlushViewOfFile`.
fn start_pages(base: *mut u8, len: usize) -> io::Result<()> {
    if len == 0 {
        return Ok(());
    }
    #[cfg(unix)]
    {
        // SAFETY: a range of the caller's mapping.
        if unsafe { libc::msync(base.cast(), len, libc::MS_ASYNC) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        crate::windows::flush_view(base, len)
    }
}

/// `bytes` written into `f` at `at`.
fn write_at(f: &File, bytes: &[u8], at: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        f.write_all_at(bytes, at)
    }
    #[cfg(windows)]
    {
        // The kernel reads a reservation's pages without faulting them in (`crate::windows`).
        crate::mem::commit(bytes.as_ptr().cast_mut(), bytes.len())?;
        let mut done = 0;
        while done < bytes.len() {
            done += std::os::windows::fs::FileExt::seek_write(f, &bytes[done..], at + done as u64)?;
        }
        Ok(())
    }
}

/// The bytes of `path` the file system holds on disk: a sparse file's written-back extent (on Windows, its length).
pub fn on_disk(path: &Path) -> u64 {
    #[cfg(unix)]
    {
        std::fs::metadata(path).map_or(0, |m| std::os::unix::fs::MetadataExt::blocks(&m) * 512)
    }
    #[cfg(windows)]
    {
        std::fs::metadata(path).map_or(0, |m| m.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::kind;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rerail-deferrable-{}-{name}", std::process::id()));
        crate::mapped::make_folder(&d).unwrap();
        d
    }

    fn create(path: &Path, len: usize, fresh: bool) -> Deferrable {
        Deferrable::create(
            path,
            kind::JOURNAL,
            len,
            fresh,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            None,
        )
        .unwrap()
    }

    /// Decision 0487 step 3: a seal under queued GPU work that uses the slab fails; once the work completes, it seals.
    #[test]
    fn a_seal_under_a_queued_gpu_use_fails() {
        let d = dir("seal-queued");
        let path = d.join("s.seg");
        let slab = create(&path, 1 << 16, true);
        let f = crate::ledger::Fence::new();
        f.writes(slab.block());
        let slab = std::sync::Mutex::new(Some(slab));
        let sealed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| slab.lock().unwrap().take().unwrap().seal()));
        assert!(sealed.is_err(), "sealed under the queued work");
        f.complete();
        let slab = create(&path, 1 << 16, false);
        let g = crate::ledger::Fence::new();
        g.writes(slab.block());
        g.complete();
        drop(slab.seal());
        std::fs::remove_dir_all(&d).ok();
    }

    /// The host's writes: read in place once sealed, written back whole, frozen only by the writer.
    #[test]
    fn a_sealed_slab_is_written_back_and_then_frozen() {
        let d = dir("host");
        let path = d.join("seg-1");
        let mut slab = create(&path, 4 << 20, true);
        let sealed_told = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let told = sealed_told.clone();
        slab.on_release(move || told.store(true, std::sync::atomic::Ordering::Relaxed));
        let off = slab.block().alloc(1 << 20, 64);
        let p = slab.block().ptr::<u32>(off);
        for i in 0..(1 << 18) {
            unsafe { *p.add(i) = i as u32 ^ 0x5a5a };
        }
        let sealed = slab.seal();
        assert!(sealed_told.load(std::sync::atomic::Ordering::Relaxed), "the seal tells the owner");
        let r = sealed.reader();
        assert_eq!(unsafe { *r.ptr::<u32>(off).add(7) }, 7 ^ 0x5a5a, "a reader reads the sealed block in place");
        drop(r);
        assert!(Block::open_file(&path, kind::JOURNAL).is_err(), "not frozen before the writer has written it back");
        let length = sealed.length();
        let back = sealed.write_back(Flush::Synced).unwrap();
        assert_eq!(back.used(), length);
        assert_eq!(unsafe { *back.ptr::<u32>(off).add(1000) }, 1000 ^ 0x5a5a);
        assert!(on_disk(&path) >= (1 << 20), "written back: {} bytes on disk", on_disk(&path));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Written back with the OS's flush (decision 0481, the default), a host-written slab waits for no disk, yet is
    /// frozen and holds its bytes when opened again from its file: the pages are the OS's to write.
    #[test]
    fn a_slab_written_back_by_the_os_opens_frozen_with_its_bytes() {
        let d = dir("os-flush");
        let path = d.join("seg-1");
        let slab = create(&path, 1 << 20, true);
        let off = slab.block().alloc(64 << 10, 64);
        for i in 0..(16u32 << 10) {
            unsafe { *slab.block().ptr::<u32>(off).add(i as usize) = i ^ 0x5a5a };
        }
        let sealed = slab.seal();
        let length = sealed.length();
        drop(sealed.write_back(Flush::Os).unwrap());
        let again = Block::open_file(&path, kind::JOURNAL).expect("frozen");
        assert_eq!(again.used(), length);
        assert_eq!(unsafe { *again.ptr::<u32>(off).add(1000) }, 1000 ^ 0x5a5a);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A file reused (an archived segment's) holds the old bytes: its block's allocations say they are not fresh (a
    /// holder writes before it reads), and a new file's that they are.
    #[test]
    fn a_reused_file_hands_out_memory_that_is_not_fresh() {
        let d = dir("reuse");
        let path = d.join("seg-1");
        let slab = create(&path, 1 << 20, true);
        let off = slab.block().alloc(64 << 10, 64);
        unsafe { std::ptr::write_bytes(slab.block().ptr::<u8>(off), 0xff, 64 << 10) };
        slab.seal().write_back(Flush::Synced).unwrap();
        let again = create(&path, 1 << 20, false);
        let (_, fresh) = again.block().try_alloc_fresh(64 << 10, 64).unwrap();
        assert!(!fresh, "an allocation in a reused file is not fresh");
        let new = create(&d.join("seg-2"), 1 << 20, true);
        assert!(new.block().try_alloc_fresh(64, 64).unwrap().1, "one in a new file is");
        drop(new);
        drop(again);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A kernel's writes through the wrap reach the disk (0295 §7: without the unmap, none did). The kernel is UKL,
    /// on the process's device (decision 0440 step C).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[test]
    fn a_kernels_writes_are_written_back() {
        use rerail_gpu::device::ComputeQueue;
        use rerail_gpu::kernels::launch;
        let Some(shared) = rerail_gpu::shared::get() else { return };
        let d = dir("gpu");
        let path = d.join("seg-1");
        let len = 16usize << 20;
        let slab = Deferrable::create(&path, kind::JOURNAL, len + (1 << 16), true, Some(&shared.device)).unwrap();
        let off = slab.block().alloc(len, crate::block::PAGE);
        /// The fill's parameters: its first word in the block, its words.
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct FillP {
            at: u32,
            n: u32,
        }
        rerail_gpu::pod_struct!(FillP { at, n });
        const SRC: &str = r#"
#include <ukl/backend.h>
typedef struct FillP { uint32_t at; uint32_t n; } FillP;
UKL_REFLECT_STRUCT(FillP, at, n)
UKL_DEFINE_KERNEL(blocks_tests, fill, RWBUFFER, uint32_t, p, "[block]", ARGS, FillP, a, , GID0, uint32_t, i, )
{
    if (i < a.n) p[a.at + i] = i * 2654435761u;
}
"#;
        let fill = rerail_gpu::kernels::program("fill.uglykl", SRC).unwrap_or_else(|e| panic!("{e}")).function("fill").unwrap();
        let words = (len / 4) as u32;
        let mut q = ComputeQueue::new(&shared.queue);
        launch(&q, fill)
            .buffer("p", &slab.block().device_buffer(&shared.device).unwrap())
            .value("a", &FillP { at: (off / 4) as u32, n: words })
            .run(&[u64::from(words).div_ceil(256)], &[256])
            .unwrap_or_else(|e| panic!("{e}"));
        q.flush().await_().unwrap();
        let back = slab.seal().write_back(Flush::Synced).unwrap();
        let p = back.ptr::<u32>(off);
        assert!((0..(len / 4) as u32).all(|i| unsafe { *p.add(i as usize) } == i.wrapping_mul(2654435761)), "the kernel's words");
        assert!(on_disk(&path) >= len as u64, "a kernel's pages on disk: {} of {len} bytes", on_disk(&path));
        drop(back);
        let _ = std::fs::remove_dir_all(&d);
    }
}
