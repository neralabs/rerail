//! The memory a block or a scratch region reserves for itself, by platform. On Unix, an anonymous mapping: address
//! space only, nothing resident until written, read-only once frozen, pages given back to the OS. On Windows, the
//! same with Windows' calls (`windows`): reserved and committed address space, `VirtualProtect`ed once frozen, its
//! pages reset when given back. Elsewhere (WASI, where the engine also runs) there is no mapping: a zeroed,
//! page-aligned heap allocation of the whole reservation, never protected, its pages kept. Only the reservation's
//! cost differs; what a block holds and how it reads do not.

use crate::block::PAGE;
use crate::{HUGE_PAGE, MAX_BLOCK_BYTES};
use std::fs::File;
use std::io;
use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Guard-page layout around an OS virtual-memory mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardPolicy {
    /// No guard pages (for raw sub-trimmable reservations).
    None,
    /// Leading and trailing `PROT_NONE` guard pages around the mapping (`>= PAGE`; `HUGE_PAGE`
    /// leading when 2 MiB-aligned). Zero physical RAM overhead.
    Standard,
    /// Leading `PROT_NONE` guard page + trailing `PROT_NONE` virtual cage extending to a full
    /// `4 GiB` past `base`. Any 32-bit unsigned offset past `len` hits `PROT_NONE` in hardware.
    Cage32,
}

/// Huge-page alignment and OS advice policy for a mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HugePages {
    /// Standard OS/block page alignment; no huge-page hints.
    Off,
    /// Align payload `base` to `HUGE_PAGE` (2 MiB) when `len >= HUGE_PAGE` (zero extra RSS);
    /// advise `MADV_HUGEPAGE` on Linux when frozen/read-only.
    Auto,
    /// Align payload `base` to `HUGE_PAGE` (2 MiB) and advise `MADV_HUGEPAGE` immediately on Linux
    /// for whole 2 MiB interior pages.
    Always,
}

/// Virtual-memory hardening and layout options for block and file mappings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VmOptions {
    pub guard: GuardPolicy,
    /// Randomize the mapping base address using an OS-CSPRNG-seeded non-fixed hint.
    pub aslr: bool,
    pub huge_pages: HugePages,
}

impl VmOptions {
    /// Default options for an anonymous block reservation: leading+trailing guards, ASLR, and
    /// 2 MiB alignment when `len >= 2 MiB` (without eager THP faulting on sparse reservations).
    pub const fn for_anon(_len: usize) -> Self {
        Self { guard: GuardPolicy::Standard, aslr: true, huge_pages: HugePages::Auto }
    }

    /// Default options for a file-backed mapping: leading+trailing guards, ASLR, and THP advice
    /// on read-only mappings `>= 2 MiB`.
    pub const fn for_file(_len: usize, writable: bool) -> Self {
        Self {
            guard: GuardPolicy::Standard,
            aslr: true,
            huge_pages: if writable { HugePages::Auto } else { HugePages::Always },
        }
    }

    /// Hardware 32-bit virtual cage: leading guard + trailing `PROT_NONE` through `base + 4 GiB`,
    /// ASLR, and 2 MiB alignment when large enough.
    pub const fn cage32() -> Self {
        Self { guard: GuardPolicy::Cage32, aslr: true, huge_pages: HugePages::Auto }
    }
}

/// Descriptor for a guarded/ASLR/huge-page OS mapping owned by a `Block`, `Deferrable`, or `GuardedMap`.
#[derive(Clone, Copy, Debug)]
pub struct VmMapping {
    pub base: *mut u8,
    /// Logical payload byte length (`<= mapped_len`).
    pub len: usize,
    /// Page-rounded mapped interior byte length (`>= len`, multiple of OS page size).
    pub mapped_len: usize,
    /// `PROT_NONE` guard bytes immediately before `base`.
    pub guard_before: usize,
    /// `PROT_NONE` guard bytes immediately after `base + mapped_len`.
    pub guard_after: usize,
    /// True for file-backed mappings (not counted in anonymous `RESERVED`).
    pub is_file: bool,
}

// SAFETY: `VmMapping` is a descriptor of process-wide OS virtual memory; ownership/synchronization
// is enforced by its owning `Block`, `Deferrable`, or `GuardedMap`.
unsafe impl Send for VmMapping {}
unsafe impl Sync for VmMapping {}

/// The host OS page size (`_SC_PAGESIZE` on Unix, `PAGE` elsewhere), cached once.
#[inline]
pub fn os_page_size() -> usize {
    #[cfg(unix)]
    {
        // SAFETY: POSIX sysconf query (constant per kernel boot, negligible vs mmap).
        (unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).max(4096) as usize
    }
    #[cfg(not(unix))]
    {
        PAGE
    }
}

/// Default guard-region size: at least `PAGE` (16 KiB) and at least one host OS page.
#[inline]
pub fn guard_page_size() -> usize {
    os_page_size().max(PAGE)
}

/// Generates a randomized `align`-aligned non-fixed `mmap` hint in the canonical 64-bit user VA
/// window `[1 TiB, 63 TiB)`, seeded from OS CSPRNG (`arc4random_buf` / `getrandom`).
///
/// Never paired with `MAP_FIXED` for placement: if the hinted range collides with another mapping
/// or exceeds a narrower kernel VA size (e.g. 39-bit arm64), the OS safely selects another address.
#[cfg(all(unix, target_pointer_width = "64"))]
pub fn aslr_hint(total_len: usize, align: usize) -> *mut libc::c_void {
    use std::cell::Cell;

    const ASLR_LO: u64 = 0x0000_0100_0000_0000; // 1 TiB
    const ASLR_HI: u64 = 0x0000_3F00_0000_0000; // 63 TiB (< 2^46, safe for x86_64/arm64/Metal/CUDA)

    thread_local! {
        static RNG_STATE: Cell<u64> = const { Cell::new(0) };
    }

    let align = (align.max(os_page_size()) as u64).next_power_of_two();
    let len = total_len as u64;
    if len >= ASLR_HI - ASLR_LO {
        return std::ptr::null_mut();
    }

    let rand64 = RNG_STATE.with(|cell| {
        let mut s = cell.get();
        if s == 0 {
            let mut buf = [0u8; 8];
            let seeded = {
                #[cfg(any(target_vendor = "apple", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
                {
                    // SAFETY: writes 8 cryptographically random bytes into `buf`.
                    unsafe { libc::arc4random_buf(buf.as_mut_ptr().cast(), buf.len()) };
                    true
                }
                #[cfg(target_os = "linux")]
                {
                    // SAFETY: invokes Linux `getrandom(2)` via `syscall(2)` rather than the glibc 2.25 wrapper so
                    // cross-linked Linux builds resolve cleanly against the glibc 2.17 sysroot (check-linux-engine.mjs).
                    unsafe { libc::syscall(libc::SYS_getrandom, buf.as_mut_ptr(), buf.len(), 0 as libc::c_uint) == 8 }
                }
                #[cfg(not(any(
                    target_vendor = "apple",
                    target_os = "freebsd",
                    target_os = "openbsd",
                    target_os = "netbsd",
                    target_os = "linux"
                )))]
                {
                    false
                }
            };
            s = if seeded {
                u64::from_ne_bytes(buf)
            } else {
                use std::hash::{BuildHasher, Hasher};
                std::collections::hash_map::RandomState::new().build_hasher().finish()
            };
            if s == 0 {
                s = 0x243f_6a88_85a3_08d3;
            }
        }
        // Per-thread SplitMix64 step seeded from OS CSPRNG (no process-global mutable state).
        s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        cell.set(s);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    });

    let span = (ASLR_HI - ASLR_LO - len) & !(align - 1);
    let slots = span / align;
    if slots == 0 {
        return std::ptr::null_mut();
    }
    let addr = ASLR_LO + (rand64 % slots) * align;
    addr as *mut libc::c_void
}

/// Advises the OS to back whole 2 MiB interior huge pages of `[p, p + len)` with transparent huge
/// pages (Linux `MADV_HUGEPAGE`). Guard pages outside `[p, p + len)` are never touched.
pub fn advise_huge_pages(p: *mut u8, len: usize) {
    #[cfg(target_os = "linux")]
    {
        if p.is_null() || len < HUGE_PAGE {
            return;
        }
        let start = (p as usize).next_multiple_of(HUGE_PAGE);
        let end = ((p as usize).saturating_add(len)) & !(HUGE_PAGE - 1);
        if end > start {
            // SAFETY: caller owns `[p, p + len)`, and `[start, end)` lies strictly inside it.
            unsafe {
                libc::madvise(start as *mut libc::c_void, end - start, libc::MADV_HUGEPAGE);
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (p, len);
    }
}

/// Reserves `total` bytes of `PROT_NONE` virtual address space such that `base = outer + lead`
/// is aligned to `align` (a power of two >= `os_page_size()`), using an ASLR hint when requested.
#[cfg(unix)]
fn reserve_prot_none_aligned(lead: usize, interior: usize, trail: usize, align: usize, aslr: bool) -> io::Result<*mut u8> {
    let page = os_page_size();
    let align = align.max(page).next_power_of_two();
    let total = lead
        .checked_add(interior)
        .and_then(|n| n.checked_add(trail))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "virtual reservation size overflow"))?;
    let flags = libc::MAP_ANON | libc::MAP_PRIVATE | crate::RESERVE_ONLY;

    #[cfg(target_pointer_width = "64")]
    let hint = if aslr { aslr_hint(total, align) } else { std::ptr::null_mut() };
    #[cfg(not(target_pointer_width = "64"))]
    let hint = {
        let _ = aslr;
        std::ptr::null_mut()
    };

    // Fast path: try exact reservation with aligned ASLR hint.
    let p = unsafe { libc::mmap(hint, total, libc::PROT_NONE, flags, -1, 0) };
    if p != libc::MAP_FAILED {
        let base_addr = (p as usize).wrapping_add(lead);
        if base_addr.is_multiple_of(align) {
            return Ok(base_addr as *mut u8);
        }
        // OS ignored alignment of hint (e.g. hint collision): release and use over-reserve trim path.
        unsafe { libc::munmap(p, total) };
    }

    // Fallback: over-reserve by `align` so we can place `base` on an exact `align` boundary and
    // unmap any unused prefix/suffix outside `[base - lead, base + interior + trail)`.
    let extra = total
        .checked_add(align)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "aligned reservation size overflow"))?;
    let raw = unsafe { libc::mmap(std::ptr::null_mut(), extra, libc::PROT_NONE, flags, -1, 0) };
    if raw == libc::MAP_FAILED {
        return Err(io::Error::last_os_error());
    }
    let raw_addr = raw as usize;
    let base_addr = (raw_addr + lead).next_multiple_of(align);
    let keep_start = base_addr - lead;
    let keep_end = base_addr + interior + trail;
    let raw_end = raw_addr + extra;
    if keep_start > raw_addr {
        unsafe { libc::munmap(raw, keep_start - raw_addr) };
    }
    if raw_end > keep_end {
        unsafe { libc::munmap(keep_end as *mut libc::c_void, raw_end - keep_end) };
    }
    Ok(base_addr as *mut u8)
}

#[cfg(any(unix, windows))]
fn compute_guards(mapped_len: usize, opts: VmOptions) -> io::Result<(usize, usize, usize)> {
    let gpage = guard_page_size();
    let want_huge = opts.huge_pages != HugePages::Off && mapped_len >= HUGE_PAGE;
    let align = if want_huge { HUGE_PAGE } else { gpage };
    let (lead, trail) = match opts.guard {
        GuardPolicy::None => (0, 0),
        GuardPolicy::Standard => (align.max(gpage), gpage),
        GuardPolicy::Cage32 => {
            #[cfg(target_pointer_width = "64")]
            let cage_span: usize = 1usize << 32;
            #[cfg(not(target_pointer_width = "64"))]
            let cage_span: usize = MAX_BLOCK_BYTES;
            let trail = cage_span.saturating_sub(mapped_len).max(gpage).next_multiple_of(gpage);
            (align.max(gpage), trail)
        }
    };
    Ok((lead, trail, align))
}

/// Reserves an anonymous mapping of `len` bytes (`<= MAX_BLOCK_BYTES`, rounded up to `PAGE`) with
/// leading/trailing `PROT_NONE` guard pages, ASLR, and optional 2 MiB huge-page alignment.
pub fn reserve_guarded(len: usize, opts: VmOptions) -> io::Result<VmMapping> {
    if len == 0 || len > MAX_BLOCK_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("block reservation {len} bytes outside 1..={MAX_BLOCK_BYTES} (BLOCKS_32BIT={})", crate::BLOCKS_32BIT),
        ));
    }
    let gpage = guard_page_size();
    let round_unit = if opts.huge_pages != HugePages::Off && len >= HUGE_PAGE { HUGE_PAGE } else { gpage };
    let mapped_len = len.next_multiple_of(round_unit);
    if mapped_len > MAX_BLOCK_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("huge/page-rounded block reservation {mapped_len} bytes exceeds {MAX_BLOCK_BYTES}"),
        ));
    }

    #[cfg(unix)]
    {
        let (lead, trail, align) = compute_guards(mapped_len, opts)?;
        let base = reserve_prot_none_aligned(lead, mapped_len, trail, align, opts.aslr)?;
        // SAFETY: `[base, base + mapped_len)` is the interior of our fresh `PROT_NONE` reservation.
        if unsafe { libc::mprotect(base.cast(), mapped_len, libc::PROT_READ | libc::PROT_WRITE) } != 0 {
            let err = io::Error::last_os_error();
            unsafe {
                libc::munmap(base.sub(lead).cast(), lead + mapped_len + trail);
            }
            return Err(err);
        }
        if opts.huge_pages == HugePages::Always && mapped_len >= HUGE_PAGE {
            advise_huge_pages(base, mapped_len);
        }
        RESERVED.fetch_add(mapped_len, Relaxed);
        Ok(VmMapping { base, len: mapped_len, mapped_len, guard_before: lead, guard_after: trail, is_file: false })
    }
    #[cfg(windows)]
    {
        let (lead, trail, _align) = compute_guards(mapped_len, opts)?;
        let base = crate::windows::anon_guarded(mapped_len, lead, trail)?;
        RESERVED.fetch_add(mapped_len, Relaxed);
        Ok(VmMapping { base, len: mapped_len, mapped_len, guard_before: lead, guard_after: trail, is_file: false })
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = opts;
        let base = reserve(mapped_len);
        Ok(VmMapping { base, len: mapped_len, mapped_len, guard_before: 0, guard_after: 0, is_file: false })
    }
}

/// Maps `len` bytes of `f` (`<= MAX_BLOCK_BYTES`) shared, surrounded by leading and trailing
/// `PROT_NONE` guard pages, with ASLR and optional 2 MiB huge-page alignment/advice.
#[cfg(any(unix, windows))]
pub fn map_file_guarded(f: &File, len: usize, writable: bool, opts: VmOptions) -> io::Result<VmMapping> {
    if len == 0 || len > MAX_BLOCK_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("mapped file {len} bytes outside 1..={MAX_BLOCK_BYTES} (BLOCKS_32BIT={})", crate::BLOCKS_32BIT),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        let page = os_page_size();
        let mapped_len = len.next_multiple_of(page);
        let (lead, trail, align) = compute_guards(mapped_len, opts)?;
        let base = reserve_prot_none_aligned(lead, mapped_len, trail, align, opts.aslr)?;
        let prot = if writable { libc::PROT_READ | libc::PROT_WRITE } else { libc::PROT_READ };
        // SAFETY: `MAP_FIXED` atomically replaces only the interior `[base, base + mapped_len)` of
        // our freshly reserved `PROT_NONE` region, leaving `lead` and `trail` as `PROT_NONE` guards.
        let p = unsafe { libc::mmap(base.cast(), len, prot, libc::MAP_SHARED | libc::MAP_FIXED, f.as_raw_fd(), 0) };
        if p == libc::MAP_FAILED {
            let err = io::Error::last_os_error();
            unsafe {
                libc::munmap(base.sub(lead).cast(), lead + mapped_len + trail);
            }
            return Err(err);
        }
        if !writable && opts.huge_pages != HugePages::Off && len >= HUGE_PAGE {
            advise_huge_pages(base, len);
        }
        Ok(VmMapping { base, len, mapped_len, guard_before: lead, guard_after: trail, is_file: true })
    }
    #[cfg(windows)]
    {
        let _ = opts;
        let base = crate::windows::map_file(f, len, writable)?;
        Ok(VmMapping { base, len, mapped_len: len, guard_before: 0, guard_after: 0, is_file: true })
    }
}

/// Shrinks an anonymous guarded mapping's interior to `keep` bytes (`< m.mapped_len`, page-aligned),
/// keeping the trailing `PROT_NONE` guard tightly attached at `base + keep` and returning the excess
/// address space to the OS.
///
/// # Safety
/// Nothing reads or writes bytes at or past `m.base.add(keep)`.
pub unsafe fn trim_guarded(m: &mut VmMapping, keep: usize) {
    debug_assert!(!m.is_file);
    debug_assert_eq!(keep % os_page_size(), 0);
    if keep >= m.mapped_len {
        return;
    }
    let drop_bytes = m.mapped_len - keep;
    #[cfg(unix)]
    {
        if m.guard_after > 0 {
            // Re-establish the trailing `PROT_NONE` guard right at `base + keep`, then unmap the excess tail.
            let protect_len = drop_bytes.min(m.guard_after);
            let r = unsafe { libc::mprotect(m.base.add(keep).cast(), protect_len, libc::PROT_NONE) };
            debug_assert_eq!(r, 0, "mprotect trailing guard on trim");
            unsafe { libc::munmap(m.base.add(keep + m.guard_after).cast(), drop_bytes) };
        } else {
            unsafe { libc::munmap(m.base.add(keep).cast(), drop_bytes) };
        }
        RESERVED.fetch_sub(drop_bytes, Relaxed);
        m.len = keep;
        m.mapped_len = keep;
    }
    #[cfg(not(unix))]
    {
        let _ = drop_bytes;
    }
}

/// Unmaps a `VmMapping` including its leading and trailing `PROT_NONE` guard pages.
///
/// # Safety
/// Nothing reads or writes `m.base` after this call.
pub unsafe fn release_guarded(m: VmMapping) {
    if !m.is_file {
        RESERVED.fetch_sub(m.mapped_len, Relaxed);
    }
    #[cfg(unix)]
    unsafe {
        let total = m.guard_before + m.mapped_len + m.guard_after;
        libc::munmap(m.base.sub(m.guard_before).cast(), total);
    }
    #[cfg(windows)]
    {
        if m.is_file {
            crate::windows::unmap_view(m.base);
        } else {
            crate::windows::release_guarded(m.base, m.guard_before);
        }
    }
    #[cfg(not(any(unix, windows)))]
    unsafe {
        std::alloc::dealloc(m.base, std::alloc::Layout::from_size_align(m.mapped_len, PAGE).expect("a page-aligned reservation"));
    }
}

/// Owned, read-only memory-mapped file wrapped with leading & trailing `PROT_NONE` guard pages,
/// ASLR placement, huge-page advice, and compile-time 32-bit block ceiling enforcement.
pub struct GuardedMap {
    vm: Option<VmMapping>,
}

// SAFETY: `GuardedMap` owns an immutable read-only file mapping (never mutates through `base`).
unsafe impl Send for GuardedMap {}
unsafe impl Sync for GuardedMap {}

impl GuardedMap {
    /// Maps the whole of `file` read-only with default hardened options (guard pages, ASLR, THP).
    #[cfg(any(unix, windows))]
    pub fn map_file(file: &File) -> io::Result<Self> {
        Self::map_file_with(file, VmOptions::for_file(0, false))
    }

    /// Maps the whole of `file` read-only with explicit `VmOptions` (e.g. `VmOptions::cage32()`).
    #[cfg(any(unix, windows))]
    pub fn map_file_with(file: &File, opts: VmOptions) -> io::Result<Self> {
        let len = usize::try_from(file.metadata()?.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "mapped file length exceeds usize"))?;
        if len == 0 {
            return Ok(Self { vm: None });
        }
        let vm = map_file_guarded(file, len, false, opts)?;
        Ok(Self { vm: Some(vm) })
    }

    /// Guard sizes `(before, after)` in bytes.
    pub fn guards(&self) -> (usize, usize) {
        self.vm.map_or((0, 0), |v| (v.guard_before, v.guard_after))
    }

    /// Base pointer of the mapped file payload (or dangling if empty).
    pub fn as_ptr(&self) -> *const u8 {
        self.vm.map_or(std::ptr::NonNull::dangling().as_ptr(), |v| v.base.cast_const())
    }
}

impl Deref for GuardedMap {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &[u8] {
        match self.vm {
            // SAFETY: `vm.base` is mapped read-only for `vm.len` bytes for the lifetime of `self`.
            Some(v) => unsafe { std::slice::from_raw_parts(v.base, v.len) },
            None => &[],
        }
    }
}

impl AsRef<[u8]> for GuardedMap {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl Drop for GuardedMap {
    fn drop(&mut self) {
        if let Some(vm) = self.vm.take() {
            // SAFETY: `self` exclusively owns `vm` and no slice borrows remain on drop.
            unsafe { release_guarded(vm) };
        }
    }
}

/// The bytes `reserve` holds now (address space, not all of it resident): what a profile reads beside the heap, which
/// never sees these mappings.
static RESERVED: AtomicUsize = AtomicUsize::new(0);

/// The bytes reserved now and not yet released.
pub fn reserved() -> usize {
    RESERVED.load(Relaxed)
}

/// `len` bytes (a multiple of `PAGE`), page-aligned, reading zero.
pub fn reserve(len: usize) -> *mut u8 {
    debug_assert_eq!(len % PAGE, 0, "a reservation of whole pages");
    RESERVED.fetch_add(len, Relaxed);
    #[cfg(unix)]
    {
        // Address space, not a commitment (`RESERVE_ONLY`): Linux's overcommit accounting would refuse a large
        // reservation (a block of relations reserves 16 GiB, decision 0445) that is never written whole.
        #[cfg(target_pointer_width = "64")]
        let hint = aslr_hint(len, PAGE);
        #[cfg(not(target_pointer_width = "64"))]
        let hint = std::ptr::null_mut();
        let p = unsafe {
            libc::mmap(hint, len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_ANON | libc::MAP_PRIVATE | crate::RESERVE_ONLY, -1, 0)
        };
        assert!(p != libc::MAP_FAILED, "mmap of {len} bytes failed ({}): {} GiB reserved and not released, this one with them", std::io::Error::last_os_error(), reserved() >> 30);
        p.cast()
    }
    #[cfg(windows)]
    {
        crate::windows::anon(len).unwrap_or_else(|e| panic!("VirtualAlloc of {len} bytes failed: {e}"))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let layout = std::alloc::Layout::from_size_align(len, PAGE).expect("a page-aligned reservation");
        let p = unsafe { std::alloc::alloc_zeroed(layout) };
        assert!(!p.is_null(), "an allocation of {len} bytes failed");
        p
    }
}

/// Commits the pages of `[p, p + len)` of a reservation, before a device wraps them (its driver pins them, and takes
/// no fault): on Windows, whose reservations are committed as they are touched (`windows`); elsewhere nothing (a
/// mapping's pages are the kernel's to fault in).
pub fn commit(p: *mut u8, len: usize) -> std::io::Result<()> {
    #[cfg(windows)]
    return crate::windows::commit(p, len);
    #[cfg(not(windows))]
    {
        let _ = (p, len);
        Ok(())
    }
}

/// Counts `len` bytes about to be `release`d that `reserve` did not take (a file's mapping).
pub(crate) fn uncounted(len: usize) {
    RESERVED.fetch_add(len, Relaxed);
}

/// Unmaps a file's mapping of `len` bytes at `p` (`Block::file`, `map_file`, `open_file`), which `uncounted` counted.
///
/// # Safety
/// `p` and `len` are the mapping's, and nothing reads it after.
pub(crate) unsafe fn release_mapping(p: *mut u8, len: usize) {
    #[cfg(windows)]
    {
        RESERVED.fetch_sub(len, Relaxed);
        crate::windows::unmap_view(p);
    }
    #[cfg(not(windows))]
    unsafe {
        release(p, len)
    }
}

/// Gives back what `reserve` (or, on Unix, any mapping of `len` bytes at `p`) took.
///
/// # Safety
/// `p` and `len` are a reservation's (a mapping's), and nothing reads it after.
pub unsafe fn release(p: *mut u8, len: usize) {
    RESERVED.fetch_sub(len, Relaxed);
    #[cfg(unix)]
    unsafe {
        libc::munmap(p.cast(), len);
    }
    #[cfg(windows)]
    {
        let _ = len;
        crate::windows::release(p);
    }
    #[cfg(not(any(unix, windows)))]
    unsafe {
        std::alloc::dealloc(p, std::alloc::Layout::from_size_align(len, PAGE).expect("a page-aligned reservation"));
    }
}

/// Makes a reservation read-only, so a write after freeze faults (Unix, Windows); elsewhere nothing.
///
/// # Safety
/// `p` and `len` are a reservation's.
pub(crate) unsafe fn protect_read(p: *mut u8, len: usize) {
    #[cfg(unix)]
    {
        let r = unsafe { libc::mprotect(p.cast(), len, libc::PROT_READ) };
        assert_eq!(r, 0, "mprotect");
    }
    #[cfg(windows)]
    crate::windows::read_only(p, len).expect("VirtualProtect");
    #[cfg(not(any(unix, windows)))]
    let _ = (p, len);
}

/// The bytes of the pages of `len` bytes at `p` that are in memory now (`mincore`): on macOS the pages written and
/// not given back (`MINCORE_MODIFIED`: a reusable page given back may still be in core, out of the footprint), elsewhere
/// those in core. A range not mapped (its block gone meanwhile) counts none.
pub fn resident(p: usize, len: usize) -> usize {
    #[cfg(unix)]
    {
        // `mincore` reads the system's pages, which may be smaller than a block's (`PAGE`).
        // SAFETY: a query of the system's page size.
        let page = (unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).max(1) as usize;
        let (start, end) = (p / page * page, (p + len).next_multiple_of(page));
        if len == 0 || p == 0 || end <= start {
            return 0;
        }
        let mut v = vec![0u8; (end - start) / page];
        // SAFETY: `v` has a byte for each page of the range; an unmapped range is an error, read as none.
        if unsafe { libc::mincore(start as *mut libc::c_void, end - start, v.as_mut_ptr().cast()) } != 0 {
            return 0;
        }
        #[cfg(target_vendor = "apple")]
        let bit = libc::MINCORE_MODIFIED;
        #[cfg(not(target_vendor = "apple"))]
        let bit = 1;
        v.iter().filter(|&&b| i32::from(b) & bit != 0).count() * page
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        len.next_multiple_of(PAGE)
    }
}

/// Whether each page of `start..end` (whole pages) holds bytes: one the process touched, in memory or not. On macOS
/// a page resident, modified or paged out (`mincore`: a page the compressor took reads paged out, and once brought
/// back its modified bit may be clear); on Linux a page present or swapped (`/proc/self/pagemap`), else resident
/// (`mincore`). A page only read is the zero page: held, its bytes zeros. A range not mapped holds none.
#[cfg(unix)]
fn held_pages(start: usize, end: usize, page: usize) -> Vec<bool> {
    let n = (end - start) / page;
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::FileExt;
        if let Ok(f) = std::fs::File::open("/proc/self/pagemap") {
            let mut e = vec![0u8; 8 * n];
            if f.read_exact_at(&mut e, (start / page * 8) as u64).is_ok() {
                // Bit 63: present; bit 62: swapped.
                return e.as_chunks::<8>().0.iter().map(|&w| u64::from_ne_bytes(w) >> 62 != 0).collect();
            }
        }
    }
    let mut v = vec![0u8; n];
    // SAFETY: `v` has a byte for each page of the range; an unmapped range is an error, read as none.
    if unsafe { libc::mincore(start as *mut libc::c_void, end - start, v.as_mut_ptr().cast()) } != 0 {
        return vec![false; n];
    }
    // `<sys/mman.h>`'s `MINCORE_PAGED_OUT`, which the libc crate does not name.
    #[cfg(target_vendor = "apple")]
    const MINCORE_PAGED_OUT: i32 = 0x20;
    #[cfg(target_vendor = "apple")]
    let bits = libc::MINCORE_INCORE | libc::MINCORE_MODIFIED | MINCORE_PAGED_OUT;
    #[cfg(not(target_vendor = "apple"))]
    let bits = 1;
    v.iter().map(|&b| i32::from(b) & bits != 0).collect()
}

/// The runs of written pages (`held_pages`') in `len` bytes at `p`, as (offset from `p`, bytes), clipped to the range:
/// what a join capture keeps of a reservation mostly never touched (an arena of 4 GB, a room of 16). A range not
/// mapped holds none; off Unix, the whole range is one run.
pub fn written_runs(p: usize, len: usize) -> Vec<(usize, usize)> {
    #[cfg(unix)]
    {
        // SAFETY: a query of the system's page size.
        let page = (unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).max(1) as usize;
        let (start, end) = (p / page * page, (p + len).next_multiple_of(page));
        if len == 0 || p == 0 || end <= start {
            return Vec::new();
        }
        let held = held_pages(start, end, page);
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for (i, b) in held.iter().enumerate() {
            if !*b {
                continue;
            }
            let (a, z) = ((start + i * page).max(p), (start + (i + 1) * page).min(p + len));
            match runs.last_mut() {
                Some(last) if last.0 + last.1 == a - p => last.1 += z - a,
                _ => runs.push((a - p, z - a)),
            }
        }
        runs
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        if len == 0 { Vec::new() } else { vec![(0, len)] }
    }
}

/// Gives back the whole pages inside `len` bytes at `p` of an anonymous reservation that nothing will read or write
/// again: on macOS as reusable (`MADV_FREE_REUSABLE`), which takes them out of the footprint at once (`MADV_FREE`
/// leaves them counted until the OS wants them); elsewhere `MADV_FREE`. Pages the range only partly covers stay.
///
/// # Safety
/// The range lies in a reservation of `reserve`'s, and nothing reads or writes it until `reuse_pages` marks it in
/// use again. Returns the bytes given back.
pub(crate) unsafe fn give_back(p: *mut u8, len: usize) -> usize {
    let (start, end) = ((p as usize).next_multiple_of(PAGE), (p as usize + len) / PAGE * PAGE);
    if end <= start {
        return 0;
    }
    #[cfg(target_vendor = "apple")]
    unsafe {
        libc::madvise(start as *mut libc::c_void, end - start, libc::MADV_FREE_REUSABLE);
    }
    #[cfg(all(unix, not(target_vendor = "apple")))]
    unsafe {
        libc::madvise(start as *mut libc::c_void, end - start, libc::MADV_FREE);
    }
    end - start
}

/// Marks pages `free_pages` gave back as in use again, before they are written: macOS counts them in the footprint
/// again (without it, its ledger of reusable pages would not); Windows recommits pages `reset` decommitted so writing
/// them never faults into `windows::on_fault`; elsewhere nothing.
///
/// # Safety
/// `p` and `len` lie in a reservation.
pub(crate) unsafe fn reuse_pages(p: *mut u8, len: usize) {
    #[cfg(target_vendor = "apple")]
    unsafe {
        libc::madvise(p.cast(), len, libc::MADV_FREE_REUSE);
    }
    #[cfg(windows)]
    {
        crate::windows::commit_rw(p, len).expect("recommit pages given back");
    }
    #[cfg(not(any(target_vendor = "apple", windows)))]
    let _ = (p, len);
}

/// Tells the OS the whole pages inside `len` bytes at `p` of a reservation need not be kept (their bytes may be
/// lost); elsewhere nothing. Pages the range only partly covers stay: `madvise` rounds a range out to whole pages,
/// so those would take their other bytes with them, a live neighbour's (Q337: a freeze's free chunks, at 64-byte
/// alignment, lost the rows beside them under memory pressure).
///
/// # Safety
/// `p` and `len` lie in a reservation, and nothing reads those bytes before writing them again.
pub(crate) unsafe fn free_pages(p: *mut u8, len: usize) {
    let (start, end) = ((p as usize).next_multiple_of(PAGE), (p as usize + len) / PAGE * PAGE);
    if end <= start {
        return;
    }
    // On macOS `MADV_FREE` leaves the pages in the footprint until the OS wants them; reusable ones leave it at
    // once, and a later use marks them in use again (`reuse_pages`).
    #[cfg(target_vendor = "apple")]
    unsafe {
        libc::madvise(start as *mut libc::c_void, end - start, libc::MADV_FREE_REUSABLE);
    }
    #[cfg(all(unix, not(target_vendor = "apple")))]
    unsafe {
        libc::madvise(start as *mut libc::c_void, end - start, libc::MADV_FREE);
    }
    // Windows' reset is the same advice, over the same whole pages.
    #[cfg(windows)]
    crate::windows::reset(start as *mut u8, end - start);
    #[cfg(not(any(unix, windows)))]
    let _ = (start, end);
}

#[cfg(test)]
pub(crate) mod tests {
    #[cfg(target_vendor = "apple")]
    use super::PAGE;

    /// Whether the page holding `p` holds bytes the process wrote (`mincore`'s modified bit): one given back as
    /// reusable has it cleared, and its bytes may be dropped.
    #[cfg(target_vendor = "apple")]
    pub(crate) fn modified(p: *const u8) -> bool {
        let page = (p as usize) / PAGE * PAGE;
        let mut v: libc::c_char = 0;
        // SAFETY: one page of a mapping, its disposition read into `v`.
        assert_eq!(unsafe { libc::mincore(page as *const libc::c_void, PAGE, &mut v) }, 0);
        v as u8 as i32 & libc::MINCORE_MODIFIED != 0
    }

    /// `resident` counts the pages written, not the room reserved: a reservation's one written page of four, and
    /// none once that page is given back (on macOS; elsewhere `MADV_FREE` may leave it in core until the OS wants it).
    #[cfg(unix)]
    #[test]
    fn resident_counts_the_pages_written_not_the_room_reserved() {
        let page = crate::block::PAGE;
        let p = super::reserve(4 * page);
        assert_eq!(super::resident(p as usize, 4 * page), 0, "a reservation unwritten");
        // SAFETY: the reservation's second page.
        unsafe { p.add(page + 8).write(1) };
        let written = super::resident(p as usize, 4 * page);
        assert!(written > 0 && written <= page, "one page written: {written} bytes counted");
        #[cfg(target_vendor = "apple")]
        {
            // SAFETY: nothing reads the page after.
            unsafe { super::give_back(p.add(page), page) };
            assert_eq!(super::resident(p as usize, 4 * page), 0, "given back");
        }
        // SAFETY: the reservation's, released once.
        unsafe { super::release(p, 4 * page) };
    }

    /// `written_runs` finds the runs of written pages, clipped to its range: a reservation's second and third pages
    /// written are one run, its fourth unwritten none; a range starting inside a written page starts the run there.
    #[cfg(unix)]
    #[test]
    fn written_runs_are_the_pages_written_clipped_to_the_range() {
        let page = crate::block::PAGE;
        let p = super::reserve(4 * page);
        assert!(super::written_runs(p as usize, 4 * page).is_empty(), "a reservation unwritten");
        // SAFETY: the reservation's second and third pages, whole (each a whole number of the system's pages: 16 KB
        // on macOS, 4 KB on Linux).
        unsafe { std::ptr::write_bytes(p.add(page), 1, 2 * page) };
        let runs = super::written_runs(p as usize, 4 * page);
        assert_eq!(runs, vec![(page, 2 * page)], "one run, the pages written");
        let inside = super::written_runs(p as usize + page + 4, 2 * page);
        assert!(inside[0].0 == 0 && inside.iter().map(|r| r.1).sum::<usize>() <= 2 * page, "{inside:?}");
        // SAFETY: the reservation's, released once.
        unsafe { super::release(p, 4 * page) };
    }

    /// Q337: `free_pages` gives back the whole pages inside its range, never the pages it only partly covers.
    #[cfg(target_vendor = "apple")]
    #[test]
    fn free_pages_gives_back_only_the_whole_pages_inside_its_range() {
        let p = super::reserve(4 * PAGE);
        // SAFETY: the reservation's four pages, written, then a range from inside page 1 to inside page 3 given back.
        unsafe {
            std::ptr::write_bytes(p, 7, 4 * PAGE);
            super::free_pages(p.add(PAGE + PAGE / 2), 2 * PAGE);
        }
        let m: Vec<bool> = (0..4).map(|i| modified(unsafe { p.add(i * PAGE) })).collect();
        assert_eq!(m, vec![true, true, false, true], "only page 2 lies wholly inside the range");
        unsafe { super::release(p, 4 * PAGE) };
    }

    /// Queries the host kernel's VMA table to verify whether `addr` is currently mapped `PROT_NONE`.
    #[cfg(target_os = "linux")]
    fn is_prot_none(addr: usize) -> bool {
        let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else {
            return false;
        };
        for line in maps.lines() {
            let mut parts = line.split_whitespace();
            let Some(range) = parts.next() else { continue };
            let Some(perms) = parts.next() else { continue };
            let Some((lo, hi)) = range.split_once('-') else { continue };
            let (Ok(lo), Ok(hi)) = (usize::from_str_radix(lo, 16), usize::from_str_radix(hi, 16)) else {
                continue;
            };
            if addr >= lo && addr < hi {
                return perms.starts_with("---");
            }
        }
        false
    }

    #[cfg(target_vendor = "apple")]
    fn is_prot_none(addr: usize) -> bool {
        unsafe extern "C" {
            fn mach_task_self() -> u32;
            fn mach_vm_region(
                target_task: u32,
                address: *mut u64,
                size: *mut u64,
                flavor: i32,
                info: *mut u32,
                info_cnt: *mut u32,
                object_name: *mut u32,
            ) -> i32;
        }
        const VM_REGION_BASIC_INFO_64: i32 = 9;
        let mut region_addr = addr as u64;
        let mut region_size = 0u64;
        let mut info = [0u32; 9];
        let mut count = info.len() as u32;
        let mut obj = 0u32;
        // SAFETY: read-only Mach VM query on current task.
        let kr = unsafe {
            mach_vm_region(
                mach_task_self(),
                &mut region_addr,
                &mut region_size,
                VM_REGION_BASIC_INFO_64,
                info.as_mut_ptr(),
                &mut count,
                &mut obj,
            )
        };
        kr == 0 && (addr as u64) >= region_addr && (addr as u64) < region_addr + region_size && info[0] == 0
    }

    #[test]
    fn blocks_32bit_mode_enforces_ceiling() {
        assert_eq!(crate::BLOCKS_32BIT, !cfg!(feature = "blocks-64bit"));
        if crate::BLOCKS_32BIT {
            assert_eq!(crate::MAX_BLOCK_BYTES, crate::MAX_BLOCK_BYTES_32);
            let err = super::reserve_guarded(crate::MAX_BLOCK_BYTES + crate::block::PAGE, super::VmOptions::for_anon(0))
                .expect_err("32-bit block mode must refuse reservations above MAX_BLOCK_BYTES");
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        }
    }

    #[cfg(any(target_os = "linux", target_vendor = "apple"))]
    #[test]
    fn guarded_anon_and_file_mappings_have_leading_and_trailing_prot_none_guards() {
        let page = super::os_page_size();
        // Anonymous block with leading & trailing guard pages.
        let blk = crate::block::Block::anon(crate::block::kind::SCRATCH, 4 * crate::block::PAGE);
        let (gb, ga) = blk.vm_guards();
        assert!(gb >= crate::block::PAGE && ga >= crate::block::PAGE, "expected leading and trailing guards: ({gb}, {ga})");
        let base = blk.base_ptr() as usize;
        let res = blk.reserved();
        assert!(is_prot_none(base - page), "leading guard page before anonymous block must be PROT_NONE");
        assert!(!is_prot_none(base), "block payload start must be accessible");
        assert!(is_prot_none(base + res), "trailing guard page after anonymous block must be PROT_NONE");
        drop(blk);

        // Read-only GuardedMap over a real file with leading & trailing guard pages.
        let path = std::env::temp_dir().join(format!("rerail_guarded_map_{}.bin", std::process::id()));
        std::fs::write(&path, vec![0xA5u8; 4096]).expect("write temp file");
        let f = std::fs::File::open(&path).expect("open temp file");
        let map = super::GuardedMap::map_file(&f).expect("guarded map");
        assert_eq!(map.len(), 4096);
        assert_eq!(map[0], 0xA5);
        assert_eq!(map[4095], 0xA5);
        let (fgb, fga) = map.guards();
        assert!(fgb >= crate::block::PAGE && fga >= crate::block::PAGE);
        let fbase = map.as_ptr() as usize;
        let fmapped = 4096usize.next_multiple_of(page);
        assert!(is_prot_none(fbase - page), "leading guard before GuardedMap must be PROT_NONE");
        assert!(is_prot_none(fbase + fmapped), "trailing guard after GuardedMap must be PROT_NONE");
        drop(map);
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(all(any(target_os = "linux", target_vendor = "apple"), target_pointer_width = "64"))]
    #[test]
    fn aslr_places_blocks_non_sequentially_and_huge_page_alignment_and_cage32_work() {
        // Hold 16 anonymous blocks simultaneously so OS cannot recycle addresses.
        let blocks: Vec<_> = (0..16).map(|_| crate::block::Block::anon(crate::block::kind::SCRATCH, 2 * crate::block::PAGE)).collect();
        let addrs: Vec<usize> = blocks.iter().map(|b| b.base_ptr() as usize).collect();
        let mut sorted = addrs.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 16, "all 16 concurrent blocks must have distinct bases");
        let spread = sorted[sorted.len() - 1] - sorted[0];
        assert!(spread > (1usize << 30), "ASLR spread across 16 blocks should exceed 1 GiB, got {spread:#x}");
        drop(blocks);

        // 2 MiB huge-page alignment + rounding for >= 2 MiB anon blocks + freeze trim keeps trailing guard tight.
        let b3 = crate::block::Block::anon(crate::block::kind::SCRATCH, 3 << 20);
        assert_eq!(b3.reserved(), 4 << 20, "3 MiB anonymous block must round up to 4 MiB (2 MiB huge-page multiple)");
        assert_eq!(b3.base_ptr() as usize % crate::HUGE_PAGE, 0, ">= 2 MiB block must be 2 MiB aligned");
        assert!(is_prot_none(b3.base_ptr() as usize + b3.reserved()), "trailing guard sits at 2 MiB boundary");
        drop(b3);

        let b = crate::block::Block::anon(crate::block::kind::FACTS, 4 << 20).with_free_list();
        assert_eq!(b.base_ptr() as usize % crate::HUGE_PAGE, 0, ">= 2 MiB block must be 2 MiB aligned for huge pages");
        let (gb, ga) = b.vm_guards();
        assert!(gb >= crate::HUGE_PAGE && ga >= crate::block::PAGE);
        let frozen = b.freeze();
        assert_eq!(frozen.reserved(), 1 << 20, "free-listed block with < 2 MiB used trimmed to 1 MiB on freeze");
        assert!(
            is_prot_none(frozen.base_ptr() as usize + frozen.reserved()),
            "trimmed frozen block must keep trailing PROT_NONE guard right at new end"
        );
        drop(frozen);

        // Full 4 GiB hardware virtual cage (`GuardPolicy::Cage32`).
        let cage = super::reserve_guarded(crate::block::PAGE, super::VmOptions::cage32()).expect("cage32 reservation");
        assert!(cage.guard_before >= crate::block::PAGE);
        assert!(cage.mapped_len + cage.guard_after >= (1usize << 32), "Cage32 must cover full 4 GiB trailing span");
        let page = super::os_page_size();
        assert!(is_prot_none(cage.base as usize - page), "Cage32 leading guard must be PROT_NONE");
        assert!(is_prot_none(cage.base as usize + cage.mapped_len), "Cage32 trailing guard start must be PROT_NONE");
        assert!(is_prot_none(cage.base as usize + (1usize << 32) - page), "Cage32 4 GiB end must be PROT_NONE");
        // SAFETY: we exclusively own `cage`.
        unsafe { super::release_guarded(cage) };
    }

    #[cfg(unix)]
    #[test]
    #[ignore]
    fn bench_vm_guard_aslr_overhead() {
        use std::time::Instant;
        let iters = 500usize;
        let small = 4 * crate::block::PAGE;

        // 1. Plain mmap/munmap (no guard, no ASLR)
        let t0 = Instant::now();
        for _ in 0..iters {
            let p = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    small,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_ANON | libc::MAP_PRIVATE | crate::RESERVE_ONLY,
                    -1,
                    0,
                )
            };
            assert_ne!(p, libc::MAP_FAILED);
            unsafe { libc::munmap(p, small) };
        }
        let plain_us = t0.elapsed().as_secs_f64() * 1e6 / iters as f64;

        // 2. Guarded + ASLR (64 KiB payload)
        let t1 = Instant::now();
        for _ in 0..iters {
            let m = super::reserve_guarded(small, super::VmOptions::for_anon(small)).unwrap();
            unsafe { super::release_guarded(m) };
        }
        let guarded_us = t1.elapsed().as_secs_f64() * 1e6 / iters as f64;

        // 3. Guarded + ASLR + 2 MiB huge-page aligned
        let t2 = Instant::now();
        for _ in 0..iters {
            let m = super::reserve_guarded(crate::HUGE_PAGE, super::VmOptions::for_anon(crate::HUGE_PAGE)).unwrap();
            unsafe { super::release_guarded(m) };
        }
        let huge_us = t2.elapsed().as_secs_f64() * 1e6 / iters as f64;

        // 4. Cage32 (4 GiB trailing PROT_NONE virtual cage)
        let t3 = Instant::now();
        for _ in 0..iters {
            let m = super::reserve_guarded(small, super::VmOptions::cage32()).unwrap();
            unsafe { super::release_guarded(m) };
        }
        let cage_us = t3.elapsed().as_secs_f64() * 1e6 / iters as f64;

        eprintln!(
            "VM_BENCH: plain={plain_us:.2}us guarded_64k={guarded_us:.2}us guarded_2m_huge={huge_us:.2}us cage32={cage_us:.2}us (iters={iters})"
        );
    }
}
