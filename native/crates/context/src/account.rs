//! Work accounts: the instructions and cycles of a piece of work wherever it runs, its own thread's and the pool's
//! jobs it makes (the profile's kept puts, `RERAIL_KEPT_CLOCK=thread`). A thread's counters alone missed the work a
//! put's parallel loops ran on other threads, and counted what the put's thread ran for others while it waited.
//!
//! An account is opened on a thread (`open`); every job made there while it is open carries it (the job carrier,
//! `carry`), and a job run on a thread where another account is open, or none, is measured there and charged to its
//! own (`enter_job`). Each measured span charges its thread's counters over it less what it lent: the spans of other
//! accounts' (or no account's) jobs run inside it on its thread. A job of the account open on its thread is not
//! measured again: the span open there counts it. Counters are system calls: an account is opened only where a
//! profile asks, and a thread with none open measures nothing.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// An account's instructions and cycles so far: all, and of them its jobs' on threads where it was not open.
#[derive(Default, Debug)]
pub struct Account {
    counts: [AtomicU64; 2],
    jobs: [AtomicU64; 2],
}

impl Account {
    /// Instructions and cycles charged so far.
    pub fn counts(&self) -> [u64; 2] {
        [self.counts[0].load(Relaxed), self.counts[1].load(Relaxed)]
    }
    /// Of `counts`, its jobs' run on other threads (a parallel loop's halves another thread stole, and the waits
    /// there inside them).
    pub fn jobs(&self) -> [u64; 2] {
        [self.jobs[0].load(Relaxed), self.jobs[1].load(Relaxed)]
    }
    fn add(&self, d: [u64; 2], job: bool) {
        self.counts[0].fetch_add(d[0], Relaxed);
        self.counts[1].fetch_add(d[1], Relaxed);
        if job {
            self.jobs[0].fetch_add(d[0], Relaxed);
            self.jobs[1].fetch_add(d[1], Relaxed);
        }
    }
}

thread_local! {
    /// The account the thread's work is charged to now.
    static CURRENT: RefCell<Option<Arc<Account>>> = const { RefCell::new(None) };
    /// The counters' sum over the spans this thread measured (`Span`), which the span around them subtracts.
    static LENT: Cell<[u64; 2]> = const { Cell::new([0; 2]) };
}

/// The account open on this thread, if any.
pub(crate) fn current() -> Option<Arc<Account>> {
    CURRENT.try_with(|c| c.borrow().clone()).ok().flatten()
}

/// This thread's instructions and cycles retired so far: macOS's `thread_selfcounts`; elsewhere none. A system call.
pub fn thread_counts() -> [u64; 2] {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn thread_selfcounts(kind: i32, buf: *mut u64, nbytes: usize) -> i32;
        }
        let mut b = [0u64; 2];
        // SAFETY: kind 1 fills two u64s, this thread's instructions and cycles.
        unsafe { thread_selfcounts(1, b.as_mut_ptr(), 16) };
        b
    }
    #[cfg(not(target_os = "macos"))]
    {
        [0, 0]
    }
}

/// A measured span of a thread (`open`, `enter_job`): on drop, its counters less what it lent charged to its
/// account (none: work charged to no account, as a job made outside any), and the whole lent to the span around it.
pub struct Span {
    account: Option<Arc<Account>>,
    /// A job's span (`enter_job`), not the one `open` made.
    job: bool,
    was: Option<Arc<Account>>,
    c0: [u64; 2],
    l0: [u64; 2],
}

impl Drop for Span {
    fn drop(&mut self) {
        let c1 = thread_counts();
        let d = [c1[0].wrapping_sub(self.c0[0]), c1[1].wrapping_sub(self.c0[1])];
        let lent = LENT.with(|l| l.get());
        let inner = [lent[0].wrapping_sub(self.l0[0]), lent[1].wrapping_sub(self.l0[1])];
        if let Some(a) = &self.account {
            a.add([d[0].saturating_sub(inner[0]), d[1].saturating_sub(inner[1])], self.job);
        }
        LENT.with(|l| l.set([self.l0[0].wrapping_add(d[0]), self.l0[1].wrapping_add(d[1])]));
        let was = self.was.take();
        CURRENT.with(|c| *c.borrow_mut() = was);
    }
}

fn span(account: Option<Arc<Account>>, job: bool) -> Span {
    let was = CURRENT.with(|c| c.replace(account.clone()));
    Span { account, job, was, l0: LENT.with(|l| l.get()), c0: thread_counts() }
}

/// Opens `account` on this thread until the span drops: this thread's work, and the jobs made here, charged to it.
pub fn open(account: Arc<Account>) -> Span {
    span(Some(account), false)
}

/// A job's span where it runs (`enter_carried`): measured where its account is not the one open on the thread
/// (another's, or none where it carries one, or none where one is open); `None` where the open span counts it.
pub(crate) fn enter_job(account: Option<Arc<Account>>) -> Option<Span> {
    let here = CURRENT.try_with(|c| c.borrow().clone()).ok().flatten();
    let same = match (&account, &here) {
        (Some(a), Some(h)) => Arc::ptr_eq(a, h),
        (None, None) => true,
        _ => false,
    };
    (!same).then(|| span(account, true))
}
