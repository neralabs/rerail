//! The calling thread's instructions retired (its counter, not the process's: other tests' threads run beside it),
//! for the tests that keep a kernel's Rust from growing slower, and those that set its paths beside each other.

/// The calling thread's instructions retired so far: macOS's `thread_selfcounts` (its first kind: instructions, then
/// cycles), Linux's performance counter of the thread's user-mode instructions (`perf_event_open`, opened once a
/// thread); `None` where the thread's counter is not read (another system, or a kernel that refuses the counter).
pub fn instructions() -> Option<u64> {
    sample().map(|s| s.count)
}

/// A read of the thread's counter: its count, and (Linux) the nanoseconds it was enabled and running. A counter runs
/// only on the processors whose unit counts its event: on a system of two kinds of cores (the GB10's) it stops while
/// the thread runs on the other kind, and its count misses that time. macOS's always runs (both times 0).
#[derive(Clone, Copy)]
struct Sample {
    count: u64,
    enabled: u64,
    running: u64,
}

fn sample() -> Option<Sample> {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn thread_selfcounts(kind: i32, buf: *mut u64, bytes: usize) -> i32;
        }
        let mut c = [0u64; 2];
        // SAFETY: `c` holds the two counts the kind writes.
        (unsafe { thread_selfcounts(1, c.as_mut_ptr(), size_of_val(&c)) } == 0).then_some(Sample { count: c[0], enabled: 0, running: 0 })
    }
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        linux::sample().map(|[count, enabled, running]| Sample { count, enabled, running })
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
    /// kernel's and hypervisor's left out; its reads with the times it was enabled and running.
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
        // `read_format`: `PERF_FORMAT_TOTAL_TIME_ENABLED` (1) and `PERF_FORMAT_TOTAL_TIME_RUNNING` (2).
        let a = Attr { kind: 0, size: size_of::<Attr>() as u32, config: 1, period: 0, sample_type: 0, read_format: 1 | 2, flags: 1 << 5 | 1 << 6, rest: [0; 8] };
        // SAFETY: the attributes as the system call reads them; this thread (0), any processor (-1), no group, no flags.
        let fd = unsafe { syscall(PERF_EVENT_OPEN, &raw const a, 0i32, -1i32, -1i32, 0u64) };
        if fd < 0 { -1 } else { fd as i32 }
    }

    /// The count, and the nanoseconds the counter was enabled and running.
    pub fn sample() -> Option<[u64; 3]> {
        let fd = FD.with(|f| *f);
        if fd < 0 {
            return None;
        }
        let mut v = [0u64; 3];
        // SAFETY: the counter's file; a read of its format is 24 bytes.
        (unsafe { read(fd, v.as_mut_ptr().cast::<std::ffi::c_void>(), 24) } == 24).then_some(v)
    }
}

/// The fewest instructions of `runs` runs of `f` the counter ran through whole, if the thread's counter is read: a
/// run it stopped in (the thread on a kind of core it does not count on) counts too few, so it is run again, up to
/// four times `runs` in all. None where none ran whole.
pub fn fewest(runs: usize, mut f: impl FnMut()) -> Option<u64> {
    let mut best: Option<u64> = None;
    let mut whole = 0;
    for _ in 0..4 * runs {
        let a = sample()?;
        f();
        let b = sample()?;
        if b.running - a.running != b.enabled - a.enabled {
            continue;
        }
        let n = b.count - a.count;
        best = Some(best.map_or(n, |m| m.min(n)));
        whole += 1;
        if whole == runs {
            break;
        }
    }
    best
}
