//! The calling thread's instructions retired (its counter, not the process's: other tests' threads run beside it),
//! for the tests that keep a kernel's Rust from growing slower, and those that set its paths beside each other.

/// The calling thread's instructions retired so far: macOS's `thread_selfcounts` (its first kind: instructions, then
/// cycles), Linux's performance counter of the thread's user-mode instructions (`perf_event_open`, opened once a
/// thread); `None` where the thread's counter is not read (another system, or a kernel that refuses the counter).
pub fn instructions() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn thread_selfcounts(kind: i32, buf: *mut u64, bytes: usize) -> i32;
        }
        let mut c = [0u64; 2];
        // SAFETY: `c` holds the two counts the kind writes.
        (unsafe { thread_selfcounts(1, c.as_mut_ptr(), size_of_val(&c)) } == 0).then_some(c[0])
    }
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        linux::instructions()
    }
    #[cfg(not(any(target_os = "macos", all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))))]
    {
        None
    }
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod linux {
    unsafe extern "C" {
        fn syscall(n: i64, ...) -> i64;
        fn read(fd: i32, buf: *mut std::ffi::c_void, n: usize) -> isize;
    }

    /// `perf_event_open`'s number.
    #[cfg(target_arch = "x86_64")]
    const PERF_EVENT_OPEN: i64 = 298;
    #[cfg(target_arch = "aarch64")]
    const PERF_EVENT_OPEN: i64 = 241;

    /// `struct perf_event_attr` as far as its fifth version (112 bytes): a hardware counter, of instructions, its
    /// kernel's and hypervisor's left out.
    #[repr(C)]
    struct Attr {
        kind: u32,
        size: u32,
        config: u64,
        period: u64,
        sample_type: u64,
        read_format: u64,
        flags: u64,
        rest: [u64; 8],
    }

    std::thread_local! {
        /// The thread's counter: its file, or why there is none (-1).
        static FD: i32 = open();
    }

    fn open() -> i32 {
        // Bits of `flags`: `exclude_kernel` (5) and `exclude_hv` (6); the counter starts enabled.
        let a = Attr { kind: 0, size: size_of::<Attr>() as u32, config: 1, period: 0, sample_type: 0, read_format: 0, flags: 1 << 5 | 1 << 6, rest: [0; 8] };
        // SAFETY: the attributes as the system call reads them; this thread (0), any processor (-1), no group, no flags.
        let fd = unsafe { syscall(PERF_EVENT_OPEN, &raw const a, 0i32, -1i32, -1i32, 0u64) };
        if fd < 0 { -1 } else { fd as i32 }
    }

    pub fn instructions() -> Option<u64> {
        let fd = FD.with(|f| *f);
        if fd < 0 {
            return None;
        }
        let mut v = 0u64;
        // SAFETY: the counter's file; its value is 8 bytes.
        (unsafe { read(fd, (&raw mut v).cast::<std::ffi::c_void>(), 8) } == 8).then_some(v)
    }
}

/// The fewest instructions of `runs` runs of `f`, if the thread's counter is read.
pub fn fewest(runs: usize, mut f: impl FnMut()) -> Option<u64> {
    (0..runs).map(|_| {
        let a = instructions()?;
        f();
        Some(instructions()? - a)
    }).min().flatten()
}
