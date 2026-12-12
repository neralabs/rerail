//! The engine's test binaries make their folders the user's alone (decision 0574): a umask of `077`, set before
//! `main`, as the watchdog starts (`test_watchdog`), and on Unix a private `0700` `TMPDIR` when `TMPDIR` is unset or
//! points at a shared folder such as `/tmp` (uid 0, mode `1777` on Linux). A fixture's folder (`tempfile::tempdir`,
//! `create_dir_all`) is made with the umask's mode, and stores opened directly under `std::env::temp_dir()` require
//! its parent folder to be the user's alone. The rules' own refusals are tested by setting the modes they refuse
//! (`mapped::tests`, `tools::launch_tests`).

#[cfg(unix)]
#[used]
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
// Priority 200 runs before plain `.init_array` (such as `test_watchdog`), so `libc::setenv` runs while the process
// is guaranteed single-threaded.
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array.00200"))]
static START: extern "C" fn() = start;

#[cfg(unix)]
extern "C" fn start() {
    // SAFETY: runs before `main` on a single thread; `umask`, `geteuid`, `getenv`, `stat`, `mkdir`, `setenv` touch no
    // Rust runtime state or allocator.
    unsafe {
        libc::umask(0o077);
    }
    let euid = unsafe { libc::geteuid() };
    let is_private_dir = |path: *const libc::c_char| -> bool {
        let mut st = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: `path` is a NUL-terminated C string; `st` is valid for writes.
        if unsafe { libc::stat(path, st.as_mut_ptr()) } != 0 {
            return false;
        }
        // SAFETY: `stat` returned 0, initializing `st`.
        let st = unsafe { st.assume_init() };
        (st.st_mode & libc::S_IFMT) == libc::S_IFDIR && st.st_uid == euid && (st.st_mode & 0o033) == 0
    };
    // SAFETY: single-threaded init before `main`.
    let cur = unsafe { libc::getenv(c"TMPDIR".as_ptr()) };
    if !cur.is_null() && unsafe { *cur } != 0 && is_private_dir(cur) {
        return;
    }
    let mut buf = [0u8; 128];
    let write_u32 = |buf: &mut [u8], mut at: usize, mut v: u32| -> usize {
        let mut digits = [0u8; 16];
        let mut n = 0;
        loop {
            digits[n] = b'0' + (v % 10) as u8;
            n += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while n > 0 {
            n -= 1;
            buf[at] = digits[n];
            at += 1;
        }
        at
    };
    let prefix = b"/tmp/rerail-test-tmp-";
    buf[..prefix.len()].copy_from_slice(prefix);
    let end = write_u32(&mut buf, prefix.len(), euid);
    buf[end] = 0;
    // SAFETY: `buf` is NUL-terminated; single-threaded init before `main`.
    unsafe {
        let _ = libc::mkdir(buf.as_ptr().cast(), 0o700);
        if is_private_dir(buf.as_ptr().cast()) {
            let _ = libc::setenv(c"TMPDIR".as_ptr(), buf.as_ptr().cast(), 1);
            return;
        }
        buf[end] = b'-';
        let end2 = write_u32(&mut buf, end + 1, libc::getpid() as u32);
        buf[end2] = 0;
        let _ = libc::mkdir(buf.as_ptr().cast(), 0o700);
        if is_private_dir(buf.as_ptr().cast()) {
            let _ = libc::setenv(c"TMPDIR".as_ptr(), buf.as_ptr().cast(), 1);
        }
    }
}
