//! The executor: every job of the process's relational work, run on every lane at once, and scored.
//!
//! **Jobs.** A [`Batch`] is a level's launches: launches that do not read each other's outputs (decision 0095 §5).
//! The executor runs them as jobs on the lanes' workers:
//!
//! - **The cores** are the machine's one pool (decision 0442: `rerail_context::Cores`, [`threads`] threads,
//!   `RERAIL_THREADS`, else the machine's cores), shared by every executor and by every other job of the machine. Each launch placed on the
//!   cores is a job of its own, so a batch's launches on the cores run on all the pool's threads at once, beside
//!   every other batch's and every other job. A kernel that splits its work (the reference's parallel loops) splits
//!   it over the same threads.
//! - **SME, the GPU and the Neural Engine** each have one worker thread for the executor's life. A batch's share of
//!   such a lane is one job: **one submission** ([`Backend::submit`]), so the lane's fixed cost is paid once a batch
//!   (one command buffer on the GPU, one streaming session per SME unit, batched predictions on the Neural Engine).
//! - **Host work** the caller hands over ([`Executor::spawn`]): a closure, a job on the cores' pool.
//!
//! Every lane runs at the same time as the others, and [`Executor::begin`] returns as soon as every job is queued,
//! so the caller works meanwhile; [`Running::wait`] collects the outputs (decision 0100 §3).
//!
//! **Placement** (decision 0100 §9). Each launch, largest first, goes to the lane [`Prices::choose_host`] picks:
//! the least host CPU among the lanes that finish by the deadline, the later of the parity band and the batch's
//! slack. What weighs on a lane ([`Executor::load`]) is what the scoreboard says is outstanding on it (every batch
//! begun and not finished), plus what this batch placed on it; its measured latency (the GPU's submit, schedule and
//! wake); and on the cores, the machine's load. A batch's slack is how long callers of its kind (`begin_as`) worked
//! before they waited, measured: a lane done by then costs the caller no wall time.
//! A launch may be pinned to a lane, and `RERAIL_LANE_PIN` pins every launch a lane can run to it, to measure.
//!
//! **The scoreboard** ([`crate::score`]) counts every job: queued, running, finished, its wait and its time, and the
//! price's estimate against it, by lane and by form. [`Executor::score`] reads it; `RERAIL_SCOREBOARD=<file>` traces
//! every job.
//!
//! There is no fallback. A launch no present lane can run is an error that names it, and so is a lane's failure.

use rerail_context::CarriedExt;
use crate::kernel::{Kernel, Output};
use crate::lanes::{self, Lane};
use crate::price::{Cost, Load, Prices, WATTS};
use crate::score::{Item, Score, Scoreboard, Ticket};
use std::collections::BTreeMap;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// The most threads of the machine's pool (`rerail_context::threads`): `RERAIL_THREADS`, else the machine's cores. Every
/// job of the machine's work runs on its pool, so it never uses more threads for its work than this.
pub use rerail_context::threads;

/// Registers what every block is made by (decision 0342: the one policy), before the first block. The pool is the
/// machine's (`rerail_context::Cores`), made at its first job: a program's main thread is one of its threads when the
/// program made its machine there (`Machine::here`).
pub fn configure() {
    static MADE: OnceLock<()> = OnceLock::new();
    MADE.get_or_init(crate::blocks::install);
}

/// Whether this is one of the pool's threads running a job: on the pool, and not the main thread the machine took
/// into it (`Machine::here`, which records it: `rerail_context::MainThread`, on every platform).
fn in_a_job() -> bool {
    on_pool() && !rerail_context::is_main_thread()
}

/// A pool thread's stack: pages are committed only as they are touched, so this is address space, not memory. A
/// thread that runs a job's work off the pool (`rerail_engine`'s `threads::beside`) takes the same.
pub use rerail_context::POOL_STACK;

/// The stack a wait keeps free before it runs another's job on its frames ([`help_once`]).
const HELP_STACK_MARGIN: usize = 4 << 20;

/// The bytes of this thread's stack below this frame, where the platform says where the stack is. Never inlined:
/// inlined, its local could sit above its caller's locals in one frame, and a big frame went uncounted.
#[inline(never)]
fn stack_left() -> Option<usize> {
    thread_local! {
        /// This thread's stack: its lowest address and its top.
        static BOUNDS: Option<(usize, usize)> = stack_bounds();
    }
    let here = 0u8;
    let here = std::ptr::addr_of!(here) as usize;
    BOUNDS.with(|b| b.map(|(low, _)| here.saturating_sub(low)))
}

#[cfg(target_os = "macos")]
fn stack_bounds() -> Option<(usize, usize)> {
    // SAFETY: this thread's own stack's top and size.
    let (top, size) = unsafe {
        let me = libc::pthread_self();
        (libc::pthread_get_stackaddr_np(me) as usize, libc::pthread_get_stacksize_np(me))
    };
    (top > size && size > 0).then(|| (top - size, top))
}

/// Linux's: the thread's stack attributes (glibc's and musl's `pthread_getattr_np`), the main thread's included. Without
/// them a help on Linux had no bound, and nested helps overflowed a 2 MiB thread of rayon's global pool (237 pack
/// programs' parses, each waiting in a store's settle and running the next).
#[cfg(any(target_os = "linux", target_os = "android"))]
fn stack_bounds() -> Option<(usize, usize)> {
    // SAFETY: this thread's own attributes, read into a value we own and destroyed after.
    unsafe {
        let mut attr: libc::pthread_attr_t = std::mem::zeroed();
        if libc::pthread_getattr_np(libc::pthread_self(), &mut attr) != 0 {
            return None;
        }
        let (mut low, mut size) = (std::ptr::null_mut::<libc::c_void>(), 0usize);
        let got = libc::pthread_attr_getstack(&attr, &mut low, &mut size);
        libc::pthread_attr_destroy(&mut attr);
        let low = low as usize;
        (got == 0 && size > 0).then(|| (low, low + size))
    }
}

/// Windows': the thread's stack limits as the system reserved them.
#[cfg(windows)]
fn stack_bounds() -> Option<(usize, usize)> {
    let (mut low, mut high) = (0usize, 0usize);
    // SAFETY: two out-parameters of this thread's own limits.
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits(&mut low, &mut high) };
    (high > low).then_some((low, high))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android", windows)))]
fn stack_bounds() -> Option<(usize, usize)> {
    None
}

thread_local! {
    /// This thread's CPU seconds in other jobs it ran while it waited (`help_once`).
    static HELPED: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    /// The name of the last job ([`as_job`]) to end on this thread: the job a wait just ran.
    static LAST_JOB: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    /// The wait this thread is in, and the job it last ran for others: (wall, name).
    static LAST_RUN: std::cell::Cell<(f64, &'static str)> = const { std::cell::Cell::new((0.0, "")) };
    /// While this thread helps in a wait with a deadline ([`Waiting::help_within`]): by when what it waits for is
    /// expected. A job expected to run past it declines to run here ([`declines`]).
    static HELP_BY: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    /// The job this thread's last help popped declined to run here ([`declines`]): it is back in its queue.
    static DECLINED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Each named job's expected wall seconds: a running mean of its last runs ([`as_job`]), for a wait with a deadline
/// to know which jobs fit the time it has ([`declines`]). One atomic a name (its `f64`'s bits, `u64::MAX` before its
/// first run), the machine's (decision 0442: a measure of this machine, as the cost model is), found under a read
/// lock: a lock taken for writing at every job's end was contended (ab71: 0.5 s).
#[derive(Default)]
struct JobWalls(std::sync::RwLock<BTreeMap<&'static str, Arc<std::sync::atomic::AtomicU64>>>);

fn wall_of(name: &'static str) -> Arc<std::sync::atomic::AtomicU64> {
    let walls = rerail_context::machine::<JobWalls>();
    if let Some(w) = walls.0.read().unwrap_or_else(|p| p.into_inner()).get(name) {
        return Arc::clone(w);
    }
    Arc::clone(walls.0.write().unwrap_or_else(|p| p.into_inner()).entry(name).or_insert_with(|| Arc::new(std::sync::atomic::AtomicU64::new(u64::MAX))))
}

/// A job's expected wall seconds from its runs so far; `None` before its first.
pub fn expected_wall(name: &'static str) -> Option<f64> {
    let bits = wall_of(name).load(std::sync::atomic::Ordering::Relaxed);
    (bits != u64::MAX).then(|| f64::from_bits(bits))
}

/// Runs `f` as the job `name`: a wait that runs it for another knows what made it late ([`waits`]), and its wall
/// joins the job's expected wall ([`expected_wall`]). The job runs in a job scope of its own ([`in_job_scope`]).
pub fn as_job<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    // A job declined inside this one (by a wait of its own) is not the help that ran this one; and a job that runs
    // was judged to fit its helper's deadline, so its own waits have none (a steal inside them that declined would
    // be stolen again at once, with no wait's pause between).
    let declined = DECLINED.with(|d| d.replace(false));
    let by = HELP_BY.with(|h| h.replace(None));
    let t0 = Instant::now();
    let r = in_job_scope(f);
    let wall = t0.elapsed().as_secs_f64();
    let w = wall_of(name);
    let was = w.load(std::sync::atomic::Ordering::Relaxed);
    let mean = if was == u64::MAX { wall } else { 0.7 * f64::from_bits(was) + 0.3 * wall };
    w.store(mean.to_bits(), std::sync::atomic::Ordering::Relaxed);
    LAST_JOB.with(|j| j.set(name));
    DECLINED.with(|d| d.set(declined));
    HELP_BY.with(|h| h.set(by));
    r
}

/// Whether the job `name` (the caller's estimate `estimate` seconds, 0 when unknown) declines to run on this thread
/// now: the thread is helping in a wait whose work is expected by a deadline ([`Waiting::help_within`]), and the job
/// is expected to run past it, or its time is not known yet. A job that declines goes back to its queue for a thread
/// that is not waiting (`rerail::threads::Jobs::spawn`, [`Exec::spawn`]): a long job run in a wait for a device
/// held the batch's continuation up to 2.7 s, 7.7 s in all on 300 files (Q203 item 5). Outside such a help, never.
pub fn declines(name: &'static str, estimate: f64) -> bool {
    let Some(by) = HELP_BY.with(std::cell::Cell::get) else { return false };
    let left = by.saturating_duration_since(Instant::now()).as_secs_f64();
    let expected = match expected_wall(name) {
        Some(w) => Some(w.max(estimate)),
        None => (estimate > 0.0).then_some(estimate),
    };
    let declined = expected.is_none_or(|e| e > left);
    if declined {
        DECLINED.with(|d| d.set(true));
    }
    declined
}

/// A job scope's entry and exit (decision 0386): what a layer above keeps per job rather than per thread, saved
/// when a job starts on a thread and restored when it ends. A job may start on a thread in the middle of another (a
/// wait that runs the pool's jobs): the inner job's work must not join the outer's, nor be left for it.
pub type JobScopeEnter = fn() -> Box<dyn std::any::Any>;
pub type JobScopeExit = fn(Box<dyn std::any::Any>);

static JOB_SCOPE: std::sync::OnceLock<(JobScopeEnter, JobScopeExit)> = std::sync::OnceLock::new();

/// Sets the job scope's entry and exit, once for the process (before its first job); later calls are ignored.
pub fn set_job_scope(enter: JobScopeEnter, exit: JobScopeExit) {
    let _ = JOB_SCOPE.set((enter, exit));
}

/// Runs `f` in a job scope of its own: the scope set by [`set_job_scope`] is entered before it and exited after it,
/// also when it panics. Every job of the pool runs in one: [`as_job`]'s and a stream's ([`crate::stream`]). It runs
/// outside the launch budget's evaluation of the job it started in the middle of (`gpu::launch::apart`): its device
/// work is charged to its own.
pub fn in_job_scope<R>(f: impl FnOnce() -> R) -> R {
    #[cfg(gpu_lane)]
    {
        crate::gpu::launch::apart(|| job_scoped(f))
    }
    #[cfg(not(gpu_lane))]
    {
        job_scoped(f)
    }
}

fn job_scoped<R>(f: impl FnOnce() -> R) -> R {
    let Some(&(enter, exit)) = JOB_SCOPE.get() else { return f() };
    struct Exit(Option<Box<dyn std::any::Any>>, JobScopeExit);
    impl Drop for Exit {
        fn drop(&mut self) {
            if let Some(saved) = self.0.take() {
                (self.1)(saved);
            }
        }
    }
    let _exit = Exit(Some(enter()), exit);
    f()
}

thread_local! {
    /// The command buffers this thread made and has not committed (decision 0386).
    static UNCOMMITTED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Counts a command buffer this thread made, to be committed by it ([`command_committed`]). A queue holds a bounded
/// number of command buffers not yet completed (64 on Metal), and a thread asking for one past them waits for one to
/// complete: one never committed never completes. So a thread commits what it made before it waits for anything
/// ([`assert_no_uncommitted`]), and leaves none open when the call that made it returns.
pub fn command_opened() {
    UNCOMMITTED.with(|c| c.set(c.get() + 1));
}

/// A command buffer [`command_opened`] counted, committed or dropped unencoded.
pub fn command_committed() {
    // In the thread's teardown (a batch held in a thread-local, dropped there), nothing is left to count.
    let _ = UNCOMMITTED.try_with(|c| c.set(c.get().saturating_sub(1)));
}

/// The command buffers this thread holds uncommitted.
pub fn uncommitted_here() -> u32 {
    UNCOMMITTED.try_with(std::cell::Cell::get).unwrap_or(0)
}

/// A wait's check (debug builds): the waiting thread holds no uncommitted command buffer. A thread that waits with one
/// can hold up every thread that needs a command buffer of the queue, and the one that would commit it.
#[track_caller]
pub fn assert_no_uncommitted(site: &'static str) {
    debug_assert_eq!(uncommitted_here(), 0, "{site}: a thread waits holding command buffers it did not commit (decision 0386)");
}

/// Runs one of the pool's other jobs on this thread, if one is queued (a pool thread's wait): whether it ran one. Its
/// CPU is counted as helped ([`helped`]), not as the waiter's own, and its wall is the job the wait last ran (how late
/// the wait may be, if what it waits for was ready during it: [`Waiting`]).
pub fn help_once() -> bool {
    // A job run here runs on this wait's frames, and may wait and help in turn: with too little stack left, it is
    // left to a thread with more (an unbounded nesting of helps overflowed a pool thread's stack in a debug build).
    if stack_left().is_some_and(|left| left < HELP_STACK_MARGIN) {
        return false;
    }
    let c0 = crate::score::thread_cpu();
    let t0 = Instant::now();
    LAST_JOB.with(|j| j.set(""));
    DECLINED.with(|d| d.set(false));
    let ran = rayon::yield_now() == Some(rayon::Yield::Executed) && !DECLINED.with(|d| d.replace(false));
    if ran {
        let spent = crate::score::thread_cpu() - c0;
        HELPED.with(|h| h.set(h.get() + spent));
        let name = LAST_JOB.with(std::cell::Cell::get);
        LAST_RUN.with(|l| l.set((t0.elapsed().as_secs_f64(), if name.is_empty() { "(unnamed)" } else { name })));
    } else {
        LAST_RUN.with(|l| l.set((0.0, "")));
    }
    ran
}

/// One site's waits ([`Waiting`]): how many ran others' jobs, for how long, and how late those jobs made them.
#[derive(Clone, Debug, Default)]
pub struct WaitStats {
    pub waits: u64,
    /// Waits that ran at least one job of another's.
    pub helping: u64,
    pub jobs: u64,
    /// Wall and CPU seconds of the jobs run.
    pub jobs_wall: f64,
    pub jobs_cpu: f64,
    /// Wall seconds of the waits, start to end.
    pub wall: f64,
    /// Waits that ended right after a job they ran: what they waited for was ready during it, so the job made them
    /// late by up to its wall (`late`, an upper bound, its longest `late_max`), or by `late_exact` where the waited
    /// work said when it ended.
    pub late: u64,
    pub late_wall: f64,
    pub late_max: f64,
    pub late_exact: f64,
    /// The longest job run in a wait, and its name.
    pub longest: f64,
    pub longest_job: &'static str,
    /// Jobs that declined to run in a wait with a deadline, expected past it ([`declines`]).
    pub declined: u64,
}

/// The jobs that made waits late: by job, how many waits and their late seconds (the bound).
#[derive(Clone, Debug, Default)]
pub struct LateBy {
    pub waits: u64,
    pub late_wall: f64,
    pub late_max: f64,
}

/// Every site's wait stats, and by job the waits it made late.
type WaitTables = (BTreeMap<&'static str, WaitStats>, BTreeMap<&'static str, LateBy>);

/// The run's waits, by site, and the jobs that made them late (decision 0442: the profile's, so the run's).
#[derive(Default)]
struct Waits(std::sync::Mutex<WaitTables>);

/// [`waits`]: every site's waits, and the jobs that made them late.
pub type SiteWaits = (Vec<(&'static str, WaitStats)>, Vec<(&'static str, LateBy)>);

/// Every site's waits so far in the run under way, and the jobs that made them late: for the profile.
pub fn waits() -> SiteWaits {
    let waits = rerail_context::local::<Waits>();
    let w = waits.0.lock().unwrap_or_else(|p| p.into_inner());
    (w.0.iter().map(|(k, v)| (*k, v.clone())).collect(), w.1.iter().map(|(k, v)| (*k, v.clone())).collect())
}

/// A wait at a named site that may run others' jobs ([`help_once`] through [`Waiting::help`]), recorded when it ends
/// ([`waits`]).
pub struct Waiting {
    site: &'static str,
    began: Instant,
    s: WaitStats,
    /// The last job run, if nothing was polled since: (wall, name, when it ended).
    last: Option<(f64, &'static str, Instant)>,
    /// When a job last declined to run in this wait ([`declines`]): the wait offers none again for a millisecond,
    /// so the job is left to the pool's other threads.
    declined: Option<Instant>,
}

impl Waiting {
    pub fn new(site: &'static str) -> Self {
        Waiting { site, began: Instant::now(), s: WaitStats { waits: 1, ..Default::default() }, last: None, declined: None }
    }

    /// Runs one of the pool's other jobs, if one is queued: whether it ran one.
    pub fn help(&mut self) -> bool {
        let c0 = HELPED.with(std::cell::Cell::get);
        let ran = help_once();
        if ran {
            let (wall, name) = LAST_RUN.with(std::cell::Cell::get);
            self.s.jobs += 1;
            self.s.jobs_wall += wall;
            self.s.jobs_cpu += HELPED.with(std::cell::Cell::get) - c0;
            if wall > self.s.longest {
                self.s.longest = wall;
                self.s.longest_job = name;
            }
            self.last = Some((wall, name, Instant::now()));
        } else {
            self.last = None;
        }
        ran
    }

    /// [`Waiting::help`], for a wait whose work is expected by `by`: only a job expected to end by then runs here
    /// ([`declines`]); one that would not goes back to its queue, and the wait offers none for a millisecond.
    pub fn help_within(&mut self, by: Instant) -> bool {
        if self.declined.is_some_and(|d| d.elapsed() < std::time::Duration::from_millis(1)) {
            return false;
        }
        let outer = HELP_BY.with(std::cell::Cell::get);
        HELP_BY.with(|h| h.set(Some(by)));
        DECLINED.with(|d| d.set(false));
        let ran = self.help();
        if !ran && DECLINED.with(|d| d.replace(false)) {
            self.declined = Some(Instant::now());
            self.s.declined += 1;
        }
        HELP_BY.with(|h| h.set(outer));
        ran
    }

    /// Nothing was ready at a poll: the last job run did not make the wait late.
    pub fn polled(&mut self) {
        self.last = None;
    }

    /// Ends the wait, its waited work ready: at `ready` if the work said when it ended, else some time during the
    /// last job run, if one was.
    pub fn end(mut self, ready: Option<Instant>) {
        self.s.wall = self.began.elapsed().as_secs_f64();
        self.s.helping = u64::from(self.s.jobs > 0);
        let mut late_by = None;
        if let Some((wall, name, ended)) = self.last {
            self.s.late = 1;
            self.s.late_wall = wall;
            self.s.late_max = wall;
            self.s.late_exact = ready.map_or(0.0, |r| ended.saturating_duration_since(r).as_secs_f64().min(wall));
            late_by = Some((name, wall));
        }
        let waits = rerail_context::local::<Waits>();
        let mut w = waits.0.lock().unwrap_or_else(|p| p.into_inner());
        let t = w.0.entry(self.site).or_default();
        t.waits += self.s.waits;
        t.helping += self.s.helping;
        t.jobs += self.s.jobs;
        t.jobs_wall += self.s.jobs_wall;
        t.jobs_cpu += self.s.jobs_cpu;
        t.wall += self.s.wall;
        t.late += self.s.late;
        t.late_wall += self.s.late_wall;
        t.late_max = t.late_max.max(self.s.late_max);
        t.late_exact += self.s.late_exact;
        t.declined += self.s.declined;
        if self.s.longest > t.longest {
            t.longest = self.s.longest;
            t.longest_job = self.s.longest_job;
        }
        if let Some((name, wall)) = late_by {
            let l = w.1.entry(name).or_default();
            l.waits += 1;
            l.late_wall += wall;
            l.late_max = l.late_max.max(wall);
        }
    }
}

/// This thread's CPU seconds so far in jobs it ran for others while it waited: a caller that measures its own
/// work by its thread's CPU takes them out.
pub fn helped() -> f64 {
    HELPED.with(std::cell::Cell::get)
}

/// Whether this thread is one of the engine's pools' (`rerail_context::on_engine_pool`): only there does a wait run
/// the pool's other jobs. A thread of a caller's own pool (rayon's global one) runs none of them in an engine's wait:
/// the jobs it waits for are on the machine's cores (`cores_scope`), and its own pool's are the caller's.
pub fn on_pool() -> bool {
    rerail_context::on_engine_pool()
}

/// Waits until `poll` gives a value, running the pool's other jobs meanwhile when this is one of its threads, so a
/// job that waits for others never holds its thread idle while they queue. Between polls with nothing to run, it
/// sleeps a little more each time (20 µs, up to 1 ms): a wait is bounded, and wakes for what it waits for at most
/// that late.
pub fn help_until<T>(poll: impl FnMut() -> Option<T>) -> T {
    help_until_as("wait", poll)
}

/// [`help_until`], its waits recorded under `site` ([`waits`]).
pub fn help_until_as<T>(site: &'static str, mut poll: impl FnMut() -> Option<T>) -> T {
    assert_no_uncommitted(site);
    let pool = on_pool();
    let mut nap = 20e-6f64;
    let mut wait = Waiting::new(site);
    loop {
        if let Some(t) = poll() {
            wait.end(None);
            return t;
        }
        wait.polled();
        if pool && wait.help() {
            nap = 20e-6;
            continue;
        }
        std::thread::sleep(std::time::Duration::from_secs_f64(nap));
        nap = (nap * 2.0).min(1e-3);
    }
}

/// A sequencer's bell: the thread that begins and files work in order (a run's main thread over its chunks) waits on
/// it without running the pool's jobs, and whatever may let it go on rings it (a job's result put in its slot, a new
/// piece of work handed on). A sequencer that ran a job while it waited could not begin or file anything until that
/// job ended: on PostHog a waiting main thread ran whole chunks (up to 250 ms each), and 305 of its waits ended up to
/// 12.8 s late in all while the pool ran dry (notes/t40). The pool's threads take the work it begins themselves.
#[derive(Default)]
pub struct Bell {
    rung: std::sync::Mutex<u64>,
    cv: std::sync::Condvar,
}

impl Bell {
    pub fn ring(&self) {
        *self.rung.lock().unwrap_or_else(|p| p.into_inner()) += 1;
        self.cv.notify_all();
    }

    /// Waits until `poll` gives a value, recorded under `site` ([`waits`]), running no job: it polls each time the
    /// bell rings, and at least every millisecond (a ring is never needed for the wait to end). On one of the pool's
    /// threads running a job (a run nested in one, as the typing run `bridge::facts` starts) it runs the pool's jobs
    /// instead ([`help_until_as`]): a job that waited running none would hold its pool thread for the whole nested run,
    /// and with 2 threads the main thread and the typing run's both waited for chunks no thread was left to build.
    pub fn wait_as<T>(&self, site: &'static str, mut poll: impl FnMut() -> Option<T>) -> T {
        assert_no_uncommitted(site);
        if in_a_job() {
            return help_until_as(site, poll);
        }
        let mut wait = Waiting::new(site);
        loop {
            let seen = *self.rung.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(t) = poll() {
                wait.end(None);
                return t;
            }
            wait.polled();
            let rung = self.rung.lock().unwrap_or_else(|p| p.into_inner());
            if *rung == seen {
                drop(self.cv.wait_timeout(rung, std::time::Duration::from_millis(1)));
            }
        }
    }
}

/// The cores' slowdown under the machine's load: the 1-minute load average over the cores, at least 1, read at most
/// every 100 ms. On a shared machine the cores' threads get less than a core each, so their wall time stretches; a
/// device's does not.
pub fn cores_slowdown() -> f64 {
    let pools = pools();
    let mut last = pools.load.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((at, v)) = *last
        && at.elapsed().as_secs_f64() < 0.1
    {
        return v;
    }
    let ncpu = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
    #[cfg(unix)]
    let load = {
        let mut l = [0f64; 3];
        // SAFETY: three doubles out.
        if unsafe { libc::getloadavg(l.as_mut_ptr(), 3) } >= 1 { l[0] } else { 0.0 }
    };
    #[cfg(not(unix))]
    let load = 0.0;
    let v = (load / ncpu).max(1.0);
    *last = Some((Instant::now(), v));
    v
}

/// `RERAIL_LANE_PIN=<cpu|sme|gpu|ane>[:<kernel name>]`: a measurement, not a setting. Every launch the named lane can
/// run, and that its caller did not pin, is placed there, so one run's launches can be measured on each lane in turn;
/// with a kernel's name (`Kernel::name`, as the profile shows it), only that kernel's launches.
pub fn measured_lane() -> Option<Lane> {
    measured_pin().map(|p| p.0)
}

fn measured_pin() -> Option<(Lane, Option<String>)> {
    // The run's setting (decision 0442), read as it first needs it.
    rerail_context::setting(|| {
        let v = std::env::var("RERAIL_LANE_PIN").ok()?;
        let (lane, name) = v.split_once(':').map_or((v.trim(), None), |(l, n)| (l.trim(), Some(n.trim().to_owned())));
        Lane::ALL.into_iter().find(|l| l.name() == lane).map(|l| (l, name))
    })
}

/// The lane `RERAIL_LANE_PIN` measures `kernel` on, if it names one for it.
pub fn measured_lane_for(kernel: &Kernel) -> Option<Lane> {
    measured_pin().filter(|(_, name)| name.as_deref().is_none_or(|n| n == kernel.name())).map(|p| p.0)
}

/// A submission begun ([`Backend::start`]) and not yet read.
pub trait Pending {
    /// Waits for it to complete: its outputs, in its launches' order.
    fn finish(self: Box<Self>) -> Result<Vec<Output>, String>;
    /// Whether it already ran to its end as it began (a submission the backend ran at once): the worker then hands
    /// its outputs back before it begins the next, which would otherwise hold them for that one's whole run.
    fn done(&self) -> bool {
        false
    }
    /// [`finish`](Self::finish), with the CPU seconds it spent on threads the worker does not count (a submission
    /// run on the lanes' pool while the worker begins the next: [`lane_spawn`]).
    fn finish_counted(self: Box<Self>) -> (Result<Vec<Output>, String>, f64) {
        (self.finish(), 0.0)
    }
    /// Whether its finish is host work (decoding, reading back) for the lanes' pool. One that only waits for a
    /// result another thread makes ([`lane_spawn`]) is finished on the worker's own thread: a wait on a pool thread
    /// can be stolen into the middle of the very job it waits for (a parallel loop's join), and neither moves.
    fn finish_on_pool(&self) -> bool {
        true
    }
}

/// A submission that ran as it began.
struct Ready(Result<Vec<Output>, String>);

impl Pending for Ready {
    fn finish(self: Box<Self>) -> Result<Vec<Output>, String> {
        self.0
    }
    fn done(&self) -> bool {
        true
    }
}

/// A lane's implementation.
pub trait Backend: Send + Sync {
    fn lane(&self) -> Lane;
    /// Whether this lane can run `k`, its shape's limits included (the Neural Engine's exact range, a constant it
    /// needs fixed, a threadgroup's memory).
    fn can(&self, k: &Kernel) -> bool;
    /// Runs `ks` as one submission. The outputs are in `ks`' order, each equal to [`crate::cpu::run`]'s.
    fn submit(&self, ks: &[&Kernel]) -> Result<Vec<Output>, String>;
    /// Begins `ks` as one submission and returns before it completes: the lane's worker begins its next one while
    /// the device runs this, and reads this one's outputs with [`Pending::finish`] after. A lane that cannot
    /// overlap its submissions runs it here (the default).
    fn start<'a>(&'a self, ks: &[&Kernel]) -> Result<Box<dyn Pending + 'a>, String> {
        Ok(Box::new(Ready(self.submit(ks))))
    }
    /// [`Backend::submit`], with where the submission's time went ([`Phases`]); a lane that does not split its work
    /// reports the default.
    fn submit_timed(&self, ks: &[&Kernel]) -> Result<(Vec<Output>, Phases), String> {
        self.submit(ks).map(|o| (o, Phases::default()))
    }
    /// Drops what the lane keeps for the join id `id` (decision 0100 §4).
    fn forget(&self, _id: u64) {}
    /// Drops everything the lane keeps (a chunk's end).
    fn clear(&self) {}
    /// What the lane keeps, and how it served.
    fn space(&self) -> SpaceCounts {
        SpaceCounts::default()
    }
}

/// What a lane's space holds and how it served, for the profile (decision 0100 §4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpaceCounts {
    pub entries: usize,
    pub bytes: usize,
    /// Joins whose right side was kept, and joins that built it.
    pub hits: u64,
    pub misses: u64,
    /// Entries dropped for the limit.
    pub evicted: u64,
}

/// Where one lane's submission went, in seconds, each phase summed over the submission. A lane that overlaps its
/// host work with the device (the Neural Engine, tile by tile) has phases that run at the same time, so they sum
/// to more than its wall time.
///
/// - `encode`: wall time writing inputs in the device's form (the Neural Engine: `a`'s bits expanded to fp16 in
///   place into IOSurfaces);
/// - `device`: wall time on the device, where the lane can see it (the Neural Engine: its prediction calls);
/// - `decode`: wall time reading outputs back (the Neural Engine: fp16 partial counts summed, each launch's share
///   and thresholds);
/// - `worker_cpu`: CPU (user + sys) spent for the submission off the lane's own thread (the Neural Engine: its
///   predictor thread and Core ML's threads).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Phases {
    pub encode: f64,
    pub device: Option<f64>,
    pub decode: f64,
    pub worker_cpu: f64,
}

/// One kernel to run, optionally pinned to a lane.
#[derive(Clone, Debug)]
pub struct Launch {
    pub kernel: Kernel,
    pub pin: Option<Lane>,
}

impl Launch {
    pub fn new(kernel: Kernel) -> Self {
        Launch { kernel, pin: None }
    }

    pub fn on(kernel: Kernel, lane: Lane) -> Self {
        Launch { kernel, pin: Some(lane) }
    }
}

/// Independent launches: one level's.
#[derive(Clone, Debug, Default)]
pub struct Batch(pub Vec<Launch>);

/// A launch's result, and where it ran.
#[derive(Clone, Debug)]
pub struct Done {
    pub out: Output,
    pub lane: Lane,
    /// The price's estimate of its time on that lane, and of the fastest lane's.
    pub estimate: f64,
    pub fastest: f64,
    /// The price's estimate of its host CPU seconds there.
    pub host: f64,
}

/// What a batch did on each lane: for the profile's per-lane report (decision 0098 §2).
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Per lane: launches, and the wall seconds from its first job's start to its last job's end.
    pub launches: [usize; Lane::COUNT],
    pub wall: [f64; Lane::COUNT],
    /// Estimated joules per lane: the price's power times the seconds its jobs ran.
    pub joules: [f64; Lane::COUNT],
    /// Estimated seconds the off-CPU lanes took from the CPU lane: what the CPU would have spent on their launches.
    pub cpu_freed: f64,
    /// Estimated seconds lost against the fastest lane, summed over launches placed elsewhere.
    pub lost: f64,
    /// The process's CPU time (user + sys) over the batch. Other threads' work counts too: a profile reads
    /// `lane_cpu` and `phases` instead.
    pub cpu: f64,
    /// Wall seconds of [`Executor::run`] as a whole (from `begin` to `wait`'s return), and of its placement.
    pub total: f64,
    pub place: f64,
    /// Per lane: CPU seconds of the lane's worker thread over its submission (`CLOCK_THREAD_CPUTIME_ID`), and what
    /// the backend says of its phases.
    pub lane_cpu: [f64; Lane::COUNT],
    pub phases: [Phases; Lane::COUNT],
}

impl Report {
    /// Wall seconds of the run that were neither placement nor the slowest lane's submission: handing the shares to
    /// the lanes' workers, the caller's work meanwhile (`begin` to `wait`), and gathering the outputs.
    pub fn overhead(&self) -> f64 {
        (self.total - self.place - self.wall.iter().copied().fold(0.0, f64::max)).max(0.0)
    }
}

/// A job's outputs, when it started and ended, and its CPU seconds (every thread it ran on).
type Reply = (Result<Vec<Output>, String>, Instant, Instant, f64);

/// A device lane's job: a batch's claims, from which its worker takes its launches.
type Task = Arc<Claims>;

/// What a lane ran of a batch: its lane, its launches (indices into the batch), and the reply.
type Got = (Lane, Vec<usize>, Reply);

/// How far behind its plan a lane must be before another takes its launch: by more than the taker's own time for
/// it, and at least this (seconds).
const LATE_MIN: f64 = 200e-6;

/// The lanes this process has, their prices, their workers and their scoreboard.
pub struct Executor {
    backends: Vec<Arc<dyn Backend>>,
    /// Per backend: its worker thread's queue, for a device lane; `None` for the cores (their jobs go to the pool).
    workers: Vec<Option<std::sync::mpsc::Sender<Task>>>,
    board: Arc<Scoreboard>,
    /// The host streams open on it, oldest first: a younger stream's worker gives its thread to an older one that
    /// waits for one ([`crate::stream`]).
    pub(crate) streams: Arc<crate::stream::Streams>,
    pub prices: Prices,
}

/// A launch past its evaluation's launch budget, or outside any evaluation (`gpu::launch`, decision 0601): a hard
/// failure of the engine's device code, never an error to route around. It is a panic's payload, which every catch
/// of a job's or a submission's panic raises again ([`resume_over_budget`]).
#[derive(Debug)]
pub struct OverBudget(pub String);

/// `payload`, a caught panic's, raised again when it is the launch budget's ([`OverBudget`]); else given back, for
/// the catch to make its error of. For a catch on the thread that waits for the work.
pub fn resume_over_budget(payload: Box<dyn std::any::Any + Send>) -> Box<dyn std::any::Any + Send> {
    if payload.is::<OverBudget>() {
        std::panic::resume_unwind(payload);
    }
    payload
}

/// [`resume_over_budget`] for a catch on a worker that cannot hand the panic to the thread waiting for its work (a
/// lane's worker, a stream's, a chunk's): the launch budget's is a hard failure there, the process ended (the
/// ledger printed its account, `gpu::launch`), never an error its waiter would route around.
pub fn abort_over_budget(payload: Box<dyn std::any::Any + Send>) -> Box<dyn std::any::Any + Send> {
    if let Some(OverBudget(account)) = payload.downcast_ref::<OverBudget>() {
        eprintln!("rerail: past the launch budget, a hard failure (decision 0601): {account}");
        std::process::abort();
    }
    payload
}

/// Runs `ks` on `backend` as one job: started and finished on the scoreboard, a panic made an error (but the launch
/// budget's, [`OverBudget`], which goes on).
fn run_job(backend: &dyn Backend, board: &Scoreboard, ks: &[&Kernel], mut ticket: Ticket) -> Reply {
    board.start(&mut ticket);
    let start = Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| backend.submit(ks))).unwrap_or_else(|p| {
        abort_over_budget(p);
        Err("its submission panicked".into())
    });
    let (_, cpu) = board.finish(ticket, r.is_ok());
    (r, start, Instant::now(), cpu)
}

/// A device lane's submission in flight: begun, its outputs not yet read.
struct Flight<'a> {
    claims: Arc<Claims>,
    ids: Vec<usize>,
    ticket: Ticket,
    start: Instant,
    pending: Result<Box<dyn Pending + 'a>, String>,
}

impl Flight<'_> {
    /// [`end`](Self::end) on the lanes' pool where its finish is host work, else here ([`Pending::finish_on_pool`]).
    fn end_on(self, board: &Scoreboard, lane: Lane) {
        if self.pending.as_ref().is_ok_and(|p| p.finish_on_pool()) {
            let span = self.claims.span;
            lane_host(lane, move || {
                rerail_context::set_heap_span(span);
                self.end(board, lane)
            });
        } else {
            self.end(board, lane);
        }
    }

    /// Waits for it and hands its outputs to the batch's waiter.
    fn end(self, board: &Scoreboard, lane: Lane) {
        let Flight { claims, ids, mut ticket, start, pending } = self;
        ticket.resume();
        let r = pending.and_then(|p| {
            let (r, elsewhere) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.finish_counted())).unwrap_or_else(|p| {
                abort_over_budget(p);
                (Err("its submission panicked".into()), 0.0)
            });
            ticket.add_cpu(elsewhere);
            r
        });
        let (_, cpu) = board.finish(ticket, r.is_ok());
        claims.reply((lane, ids, (r, start, Instant::now(), cpu)));
    }
}

/// A thread of the process's own that is no job: a service that waits (a writer on its queue, a sampler on its
/// clock, a watcher on a signal, a device lane's worker on its batches), so it may not hold one of the pool's threads
/// (decision 0100 §12: nothing that waits for another long job may itself be a job). Every thread the process makes
/// outside the machine's pool is made here, named, and listed while it lives ([`services`]); the engine's source guard
/// (`executors_are_shared`) refuses a thread made anywhere else. `stack`: its stack's bytes, else the default.
pub fn service<T: Send + 'static>(name: &str, stack: Option<usize>, f: impl FnOnce() -> T + Send + 'static) -> std::io::Result<std::thread::JoinHandle<T>> {
    let mut b = std::thread::Builder::new().name(name.to_owned());
    if let Some(s) = stack {
        b = b.stack_size(s);
    }
    let named = name.to_owned();
    // The service reads its starter's shared and machine values (decision 0442), and keeps no run of its alive: it
    // may outlive it. One started outside any run (the process's signal watcher, from `main`) has none to carry.
    let shared = rerail_context::starter_object();
    b.spawn(move || {
        rerail_context::engine_thread();
        // Listed in its machine's services (one with no object has no machine, and is listed in none).
        let pools = shared.as_ref().map(|s| s.machine().get::<Pools>());
        let _within = shared.map(rerail_context::within);
        struct Listed(String, Arc<Pools>);
        impl Drop for Listed {
            fn drop(&mut self) {
                let mut l = self.1.services.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(i) = l.iter().position(|n| *n == self.0) {
                    l.swap_remove(i);
                }
            }
        }
        let _listed = pools.map(|pools| {
            pools.services.lock().unwrap_or_else(|e| e.into_inner()).push(named.clone());
            Listed(named, pools)
        });
        f()
    })
}

/// Runs `f` on scoped threads of the caller's (`std::thread::scope`), each one a [`service`]'s kind: a device's
/// worker per unit (SME's, the Neural Engine's predictor) that waits on its device, not a job of the pool's.
pub fn scoped<'env, T>(f: impl for<'scope> FnOnce(&'scope std::thread::Scope<'scope, 'env>) -> T) -> T {
    std::thread::scope(f)
}

/// What the machine's pools hold beside rayon's one pool (decision 0442: the machine's, `rerail_context::Machine`):
/// the device lanes' pool and their submissions' slots, the services alive, the load last read.
#[derive(Default)]
struct Pools {
    /// The device lanes' own pool ([`lane_host`]): `None` where it could not be made.
    lanes: OnceLock<Option<rayon::ThreadPool>>,
    /// The submissions' slots ([`lane_spawn`]): whether each is busy, and its pool.
    busy: [std::sync::atomic::AtomicBool; SLOTS],
    slots: [OnceLock<Option<rayon::ThreadPool>>; SLOTS],
    /// The names of the [`service`] threads alive.
    services: std::sync::Mutex<Vec<String>>,
    /// The cores' slowdown last read, and when ([`cores_slowdown`]).
    load: std::sync::Mutex<Option<(Instant, f64)>>,
}

fn pools() -> Arc<Pools> {
    rerail_context::machine::<Pools>()
}

/// The names of the [`service`] threads alive now.
pub fn services() -> Vec<String> {
    pools().services.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Drops `x` beside the caller, as a job on the pool: freeing what it holds is no step's work, and a drop waits for
/// nothing.
pub fn drop_beside<T: Send + 'static>(x: T) {
    let run = rerail_context::job_run();
    rerail_context::cores_spawn(move || {
        let _run = rerail_context::enter(run);
        drop(x)
    });
}

/// The worker of a device lane, until the executor drops: two submissions deep (decision 0100 §11).
///
/// It keeps every batch it is sent while that batch has a launch it may yet take. Its next submission is the
/// oldest batch's launches planned on it, else what it may take from a lane behind its plan; it begins that one
/// before it waits for the one in flight, so the device runs one while the host encodes the next. With nothing to
/// begin it waits for the one in flight, else sleeps until the soonest launch it may take falls due, or a batch
/// comes.
fn worker(backend: Arc<dyn Backend>, board: Arc<Scoreboard>) -> std::sync::mpsc::Sender<Task> {
    use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
    let (send, take) = std::sync::mpsc::channel::<Task>();
    service(&format!("rerail-accel {}", backend.lane().name()), None, move || {
            let lane = backend.lane();
            let mut open: std::collections::VecDeque<Arc<Claims>> = Default::default();
            let mut flight: Option<Flight<'_>> = None;
            let mut ended = false;
            loop {
                if flight.is_none() && open.is_empty() {
                    if ended {
                        return;
                    }
                    match take.recv() {
                        Ok(c) => open.push_back(c),
                        Err(_) => return,
                    }
                }
                loop {
                    match take.try_recv() {
                        Ok(c) => open.push_back(c),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            ended = true;
                            break;
                        }
                    }
                }
                let next = open.iter().find_map(|c| c.next_device(lane).map(|ids| (Arc::clone(c), ids)));
                if let Some((claims, ids)) = next {
                    let mut ticket = board.claimed(lane, ids.iter().map(|&i| claims.item(i, lane)).collect(), claims.begun);
                    board.start(&mut ticket);
                    let start = Instant::now();
                    let pending = {
                        let ks: Vec<&Kernel> = ids.iter().map(|&i| &claims.kernels[i]).collect();
                        // The job's host work runs on the lanes' pool: its CPU is counted on the thread it ran on.
                        ticket.pause();
                        let (t, backend, ks, span) = (&mut ticket, &backend, &ks, claims.span);
                        lane_host(lane, move || {
                            t.resume();
                            let was = rerail_context::heap_span();
                            rerail_context::set_heap_span(span);
                            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| backend.start(ks))).unwrap_or_else(|p| {
                                abort_over_budget(p);
                                Err("its submission panicked".into())
                            });
                            rerail_context::set_heap_span(was);
                            t.pause();
                            r
                        })
                    };
                    let begun = Flight { claims, ids, ticket, start, pending };
                    // One that ran as it began (or failed to begin) is handed back now: kept in flight, its outputs
                    // would wait for the next submission's whole run.
                    if begun.pending.as_ref().map_or(true, |p| p.done()) {
                        begun.end_on(&board, lane);
                    } else if let Some(f) = flight.replace(begun) {
                        f.end_on(&board, lane);
                    }
                    continue;
                }
                if let Some(f) = flight.take() {
                    f.end_on(&board, lane);
                    continue;
                }
                open.retain(|c| c.takeable_in(lane).is_some());
                let Some(wait) = open.iter().filter_map(|c| c.takeable_in(lane)).reduce(f64::min) else { continue };
                let wait = std::time::Duration::from_secs_f64(wait.clamp(20e-6, 0.05));
                if ended {
                    std::thread::sleep(wait);
                    continue;
                }
                match take.recv_timeout(wait) {
                    Ok(c) => open.push_back(c),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => ended = true,
                }
            }
        })
        .expect("a lane's worker thread");
    send
}

/// Runs a device lane's host work (`f`: its submission, its results read) on the lanes' own pool, where its parallel
/// loops stay; the cores' lane runs it in place. On the machine's pool, a device lane's loop shared its threads with jobs
/// that wait on that lane: a pool thread waiting inside the loop's join took such a job, which blocked on the lane,
/// which waited on the join below it, and neither moved. The lanes' pool runs no job that waits on a lane.
fn lane_host<R>(lane: Lane, f: impl FnOnce() -> R) -> R {
    if lane == Lane::Cpu {
        return f();
    }
    /// What crosses to the pool's thread and back: the lane's thread waits in `install` until it is back, so nothing
    /// is used on two threads at once (a submission's Metal objects are not `Send`).
    struct Handed<T>(T);
    // SAFETY: see `Handed`: the caller is blocked for as long as the other thread holds it.
    unsafe impl<T> Send for Handed<T> {}
    let pools = pools();
    match pools.lanes.get_or_init(|| rerail_context::engine_pool(rayon::ThreadPoolBuilder::new().num_threads(threads().div_ceil(2)).thread_name(|i| format!("rerail-lane-host {i}")), |_| rerail_context::engine_thread()).build().ok()) {
        Some(pool) => {
            let f = Handed(f);
            let run = rerail_context::job_run();
            pool.install(move || {
                let f = f;
                let _run = rerail_context::enter(run);
                Handed((f.0)())
            })
            .0
        }
        None => f(),
    }
}

/// Runs a device lane's submission on a pool of its own and returns at once: its result, and the CPU seconds of the
/// thread that ran it, come on the receiver. So a lane's worker begins its next submission while this one runs: one
/// submission's host part (encoding, sizing, reading back) beside another's command buffers on the device (decision
/// 0344). A panic is an error.
///
/// Each running submission has a slot: a pool that runs it alone, where its parallel loops stay. On one shared pool,
/// a thread waiting in one submission's join stole the other submission and ran it inside, on the same thread: its
/// thread-local evaluation (the launch budget, the profile's spans) was the first's, and the first waited for the
/// whole of the second. With every slot busy (more in flight than [`SLOTS`]) it runs here.
pub fn lane_spawn<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> std::sync::mpsc::Receiver<(std::thread::Result<R>, f64)> {
    use std::sync::atomic::Ordering;
    let (send, take) = std::sync::mpsc::channel();
    let pools = pools();
    let run = rerail_context::job_run();
    let held = Arc::clone(&pools);
    let job = move |slot: Option<usize>| {
        let _run = rerail_context::enter(run);
        let c0 = thread_cpu();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        let cpu = thread_cpu() - c0;
        if let Some(slot) = slot {
            held.busy[slot].store(false, Ordering::Release);
        }
        let _ = send.send((r, cpu));
    };
    let claimed = (0..SLOTS).find(|&i| pools.busy[i].compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_ok());
    let pool = claimed.and_then(|i| {
        pools.slots[i]
            .get_or_init(|| rerail_context::engine_pool(rayon::ThreadPoolBuilder::new().num_threads(threads().div_ceil(2)).thread_name(move |t| format!("rerail-lane-slot {i}.{t}")), |_| ()).build().ok())
            .as_ref()
            .map(|pool| (i, pool))
    });
    match pool {
        Some((i, pool)) => pool.spawn(move || job(Some(i))),
        None => {
            if let Some(i) = claimed {
                pools.busy[i].store(false, Ordering::Release);
            }
            job(None)
        }
    }
    take
}

/// The submissions [`lane_spawn`] runs at once, each on its own pool: a device lane's worker keeps two in flight.
const SLOTS: usize = 2;

/// A batch's launches, claimed as the lanes reach them (decision 0100 §11).
///
/// Placement makes a **plan**: each launch's lane, and when that lane should start it. Every lane that can run a
/// launch has it on its list. A lane takes its own launches first, in its order: the cores largest first, a device
/// all of them in one submission. It takes another lane's launch only while that launch is free, and only when the
/// other lane is **behind its plan** by more than the taker's own time for the launch. Whoever claims a launch
/// first runs it; a claim is one atomic exchange, so no launch runs twice.
///
/// So a spike on one lane moves its work to the others as it happens, and without one the plan stands. The cores
/// take from a device whose worker is still busy with earlier batches; a device, after each submission, takes the
/// cores' launches their pool has not reached; and the caller, when it waits, runs free launches itself rather than
/// stall. A pinned launch stays on its lane. A device is sent every batch it could take a launch of, planned there
/// or not, and keeps it until nothing in it is left for it ([`worker`]).
///
/// When a launch is due: on a device, once the work outstanding there is done; on the cores, once a pool thread
/// is free, the outstanding work spread over the pool's threads and the batch's launches, largest first, each on
/// the thread free soonest.
pub struct Claims {
    kernels: Vec<Kernel>,
    /// Per launch: 0 while free, else 1 + the index of the lane that claimed it.
    state: Vec<std::sync::atomic::AtomicU8>,
    plan: Vec<Lane>,
    pinned: Vec<bool>,
    /// Per launch and lane: its cost there; `None` where the lane cannot run it.
    costs: Vec<[Option<Cost>; Lane::COUNT]>,
    /// Per launch: the fastest lane's cost.
    fastest: Vec<Cost>,
    /// Per lane: the launches planned on it, in its order.
    order: [Vec<usize>; Lane::COUNT],
    /// Per launch: seconds after `begun` by which its planned lane should have started it.
    due: Vec<f64>,
    /// Per device lane: its worker started this batch, and claimed its own launches.
    started: [std::sync::atomic::AtomicBool; Lane::COUNT],
    begun: Instant,
    send: std::sync::Mutex<std::sync::mpsc::Sender<Got>>,
    board: Arc<Scoreboard>,
    /// The heap span of the code that submitted it (`rerail_context::heap_span`): a device lane's worker, a service
    /// thread of no run, starts it on the lanes' pool, and charges what that allocates (its leases) to this span. Left
    /// as the worker's, it was "no span open" (22.5 MB of leases on `rerail-lane-host 0` at the M3's 300-file peak).
    span: u32,
}

impl Claims {
    fn item(&self, i: usize, lane: Lane) -> Item {
        let k = &self.kernels[i];
        let c = self.costs[i][lane.index()].unwrap_or_default();
        Item { form: k.name(), units: k.units(), estimate: c.wall, host: c.host }
    }

    /// Claims launch `i` for `lane`: its plan's reservation is released.
    fn claim(&self, i: usize, lane: Lane) -> bool {
        use std::sync::atomic::Ordering::AcqRel;
        let won = self.state[i].compare_exchange(0, 1 + lane.index() as u8, AcqRel, std::sync::atomic::Ordering::Acquire).is_ok();
        if won {
            let p = self.plan[i];
            self.board.plan(p, -1, -self.costs[i][p.index()].map_or(0.0, |c| c.wall));
        }
        won
    }

    fn free(&self, i: usize) -> bool {
        self.state[i].load(std::sync::atomic::Ordering::Acquire) == 0
    }

    /// How far behind its plan launch `i`'s lane is now (seconds; negative while on time). A device that started
    /// the batch claimed its launches, so a free one is never its.
    fn late(&self, i: usize) -> f64 {
        let p = self.plan[i];
        if !p.is_pool() && self.started[p.index()].load(std::sync::atomic::Ordering::Acquire) {
            return f64::NEG_INFINITY;
        }
        self.begun.elapsed().as_secs_f64() - self.due[i]
    }

    /// Whether `lane` may take launch `i`, planned elsewhere: free, not pinned, `lane` can run it, and its lane is
    /// behind its plan by more than `lane`'s time for it.
    fn may_take(&self, i: usize, lane: Lane) -> bool {
        self.threshold(i, lane).is_some_and(|t| self.late(i) > t)
    }

    /// How late launch `i`'s lane must be for `lane` to take it: `lane`'s own time for it, at least `LATE_MIN`;
    /// `None` when `lane` may never take it (planned on `lane`, pinned, claimed, or `lane` cannot run it).
    fn threshold(&self, i: usize, lane: Lane) -> Option<f64> {
        if self.plan[i] == lane || self.pinned[i] || !self.free(i) {
            return None;
        }
        let c = self.costs[i][lane.index()]?;
        let own = c.wall + if lane.is_pool() { 0.0 } else { c.finish - c.wall - self.due_on(lane) };
        Some(own.max(LATE_MIN))
    }

    /// Seconds from now until `lane` may take a launch of this batch (0 when it may now); `None` when there is
    /// none it may ever take.
    fn takeable_in(&self, lane: Lane) -> Option<f64> {
        let now = self.begun.elapsed().as_secs_f64();
        (0..self.plan.len())
            .filter_map(|i| {
                let t = self.threshold(i, lane)?;
                let late = self.late(i);
                // A lane whose worker claimed its launches never leaves one free: nothing to wait for there.
                (late > f64::NEG_INFINITY).then(|| (self.due[i] + t - now).max(0.0))
            })
            .reduce(f64::min)
    }

    /// A device's next submission from this batch: its own launches the first time it looks (it has started the
    /// batch after), else what it may take from a lane behind its plan; `None` when there is nothing now.
    fn next_device(&self, lane: Lane) -> Option<Vec<usize>> {
        use std::sync::atomic::Ordering::AcqRel;
        if !self.started[lane.index()].swap(true, AcqRel) {
            let own: Vec<usize> = self.order[lane.index()].iter().copied().filter(|&i| self.free(i) && self.claim(i, lane)).collect();
            if !own.is_empty() {
                return Some(own);
            }
        }
        let late: Vec<usize> = std::iter::from_fn(|| self.take_late(lane)).collect();
        (!late.is_empty()).then_some(late)
    }

    /// When the launches not `done` are expected to have ended: each on its planned lane, by its finish there (its
    /// lane's queue and latency counted), at least its due start and its work.
    fn expected_end(&self, done: impl Fn(usize) -> bool) -> Instant {
        let end = (0..self.plan.len())
            .filter(|&i| !done(i))
            .map(|i| self.costs[i][self.plan[i].index()].map_or(self.due[i], |c| c.finish.max(self.due[i] + c.wall)))
            .fold(0.0f64, f64::max);
        self.begun + std::time::Duration::from_secs_f64(end.max(0.0))
    }

    /// When `lane`'s plan had it start (a device's latency is part of its finish, not of its start).
    fn due_on(&self, lane: Lane) -> f64 {
        (0..self.plan.len()).find(|&i| self.plan[i] == lane).map_or(0.0, |i| self.due[i])
    }

    /// The next launch for a pool thread: the cores' own, in their order, else one taken from a lane behind its plan.
    fn next_host(&self, lane: Lane) -> Option<usize> {
        if let Some(i) = self.order[lane.index()].iter().copied().find(|&i| self.free(i) && self.claim(i, lane)) {
            return Some(i);
        }
        self.take_late(lane)
    }

    /// A launch `lane` takes from a lane behind its plan, from the end of that lane's order (what it reaches last).
    fn take_late(&self, lane: Lane) -> Option<usize> {
        for o in &self.order {
            if let Some(i) = o.iter().rev().copied().find(|&i| self.may_take(i, lane) && self.claim(i, lane)) {
                return Some(i);
            }
        }
        None
    }

    fn reply(&self, got: Got) {
        let _ = self.send.lock().unwrap_or_else(|p| p.into_inner()).send(got);
    }

    /// Runs launch `i` on the cores, on this thread, as a job of its own.
    fn run_host(&self, backend: &dyn Backend, i: usize) {
        let lane = backend.lane();
        let ticket = self.board.claimed(lane, vec![self.item(i, lane)], self.begun);
        let r = run_job(backend, &self.board, &[&self.kernels[i]], ticket);
        self.reply((lane, vec![i], r));
    }

    /// A pool thread's share: launches until none is left for it.
    fn serve_host(&self, backend: &dyn Backend) {
        while let Some(i) = self.next_host(backend.lane()) {
            self.run_host(backend, i);
        }
    }
}

/// A batch the lanes are running ([`Executor::begin`]).
pub struct Running {
    claims: Arc<Claims>,
    take: Receiver<Got>,
    /// The cores' backend, when the executor has the cores: the caller runs free launches on it while it waits.
    hosts: Vec<Arc<dyn Backend>>,
    tag: &'static str,
    report: Report,
    cpu0: f64,
    /// Replies polled by a dependency scheduler before it joins this batch.
    replies: Vec<Got>,
}


/// A host job ([`Executor::spawn`]) the pool is running.
pub struct Job<R> {
    name: &'static str,
    take: Receiver<(std::thread::Result<R>, Instant)>,
}

impl<R> Job<R> {
    /// Waits for the job: its result, or an error when it panicked. On one of the pool's own threads, the wait runs
    /// the pool's other jobs meanwhile, so jobs that wait for jobs cannot take every thread and stall.
    pub fn wait(self) -> Result<R, String> {
        let mut wait = Waiting::new(self.name);
        let got = if on_pool() {
            loop {
                match self.take.try_recv() {
                    Ok(r) => break Ok(r),
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break Err(()),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        wait.polled();
                        if !wait.help() {
                            match self.take.recv_timeout(std::time::Duration::from_micros(100)) {
                                Ok(r) => break Ok(r),
                                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                                    break Err(());
                                }
                                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                            }
                        }
                    }
                }
            }
        } else {
            self.take.recv().map_err(|_| ())
        };
        let got = got.map(|(r, ended)| {
            wait.end(Some(ended));
            r
        });
        match got {
            Ok(Ok(r)) => Ok(r),
            Ok(Err(p)) => {
                resume_over_budget(p);
                Err(format!("host job {}: it panicked", self.name))
            }
            Err(()) => Err(format!("host job {}: its worker ended", self.name)),
        }
    }
}

/// A batch's placement ([`Executor::place`]): per launch, its lane, its cost there and the fastest lane's; and the
/// load it was weighed against.
pub type Placement = (Vec<(Lane, Cost, Cost)>, Load);

impl Executor {
    /// The executor's scoreboard, shared: a host stream ([`crate::stream`]) scores its jobs on it.
    pub fn board(&self) -> Arc<Scoreboard> {
        Arc::clone(&self.board)
    }

    /// Every lane this machine has, with the default prices.
    pub fn new() -> Self {
        configure();
        let present = lanes::present();
        // SME and the Neural Engine are macOS's; the GPU lane is any device's (decision 0440 step E).
        #[cfg_attr(not(any(target_os = "macos", gpu_lane)), allow(unused_mut))]
        let mut backends: Vec<Arc<dyn Backend>> = vec![Arc::new(CpuBackend::default()), Arc::new(crate::sql::SqlBackend)];
        #[cfg(sme_lane)]
        if present[Lane::Sme.index()] {
            backends.extend(crate::sme::backend());
        }
        #[cfg(gpu_lane)]
        if present[Lane::Gpu.index()] {
            backends.extend(crate::gpu::backend());
        }
        #[cfg(all(feature = "ane", target_os = "macos"))]
        if present[Lane::Ane.index()] {
            backends.extend(crate::ane::backend());
        }
        let _ = present;
        Executor::with(backends)
    }

    /// SQL mode has only a SQL executor. Work without a SQL form is refused.
    pub fn sql_only() -> Self {
        Self::with(vec![Arc::new(crate::sql::SqlBackend)])
    }

    /// Score connection-bound work on its owning thread. It cannot enter a pool
    /// job; the caller preserves the dependency and publication boundary.
    pub fn local<R, E>(&self, lane: Lane, name: &'static str, estimate: f64, f: impl FnOnce() -> Result<R, E>) -> Result<R, E> {
        assert!(self.backends.iter().any(|backend| backend.lane() == lane), "local work requires a present executor");
        struct Finish<'a> { board: &'a Scoreboard, ticket: Option<Ticket> }
        impl Drop for Finish<'_> {
            fn drop(&mut self) {
                if let Some(ticket) = self.ticket.take() { self.board.finish(ticket, false); }
            }
        }
        let mut ticket = self.board.queue(lane, vec![Item { form: name, units: 0.0, estimate, host: estimate }]);
        self.board.start(&mut ticket);
        let mut finish = Finish { board: &self.board, ticket: Some(ticket) };
        let result = as_job(name, f);
        self.board.finish(finish.ticket.take().unwrap(), result.is_ok());
        result
    }

    /// Only the given lanes' backends (tests; a binding that allows only some lanes).
    pub fn with(backends: Vec<Arc<dyn Backend>>) -> Self {
        configure();
        let mut slots = [0; Lane::COUNT];
        for b in &backends {
            slots[b.lane().index()] = if b.lane().is_pool() { threads() } else { 1 };
        }
        let board = Arc::new(Scoreboard::new(slots));
        let workers = backends.iter().map(|b| (!b.lane().is_pool()).then(|| worker(Arc::clone(b), Arc::clone(&board)))).collect();
        Executor { backends, workers, board, streams: Arc::default(), prices: Prices::default() }
    }

    pub fn lanes(&self) -> Vec<Lane> {
        self.backends.iter().map(|b| b.lane()).collect()
    }

    /// The scoreboard now: every job this executor ran or runs, by lane and by form.
    pub fn score(&self) -> Score {
        self.board.score()
    }

    /// Runs `f` on the caller's thread as one job of `lane`, under `form`: queued, started and finished on the
    /// scoreboard as a worker's job is, its thread CPU and phases ([`crate::score::add`]) its own. For work a caller
    /// encodes and submits itself to the lane's one queue (a device stratum's command buffers), so the lane's
    /// scoreboard holds every job it ran (decision 0100: no executor beside it).
    pub fn inline<R, E>(&self, lane: Lane, form: &'static str, units: f64, f: impl FnOnce() -> Result<R, E>) -> Result<R, E> {
        let mut ticket = self.board.queue(lane, vec![Item { form, units, estimate: 0.0, host: 0.0 }]);
        self.board.start(&mut ticket);
        let r = f();
        self.board.finish(ticket, r.is_ok());
        r
    }

    /// Appends the scoreboard to the trace (`RERAIL_SCOREBOARD`) under `title`.
    pub fn note(&self, title: &str) {
        self.board.note(title);
    }

    /// Drops what every lane keeps for the join id `id`: its relation changed, or no later launch reads it. A lane
    /// still running a batch that reads it keeps it until that batch ends.
    pub fn forget(&self, id: u64) {
        for b in &self.backends {
            b.forget(id);
        }
    }

    /// Drops everything every lane keeps: the chunk's end.
    pub fn clear(&self) {
        for b in &self.backends {
            b.clear();
        }
    }

    /// What each lane keeps, by lane.
    pub fn space(&self) -> [SpaceCounts; Lane::COUNT] {
        let mut out = [SpaceCounts::default(); Lane::COUNT];
        for b in &self.backends {
            out[b.lane().index()] = b.space();
        }
        out
    }

    /// The load placement weighs a batch of kind `tag` against: each lane's outstanding seconds and measured
    /// latency, the cores' slowdown under the machine's load, and the kind's slack.
    pub fn load(&self, tag: &'static str) -> Load {
        let measured = self.board.measured();
        let mut latency = self.prices.latency;
        let mut host_scale = [1.0; Lane::COUNT];
        for ((l, h), (lat, _, ratio)) in latency.iter_mut().zip(host_scale.iter_mut()).zip(measured) {
            if let Some(v) = lat {
                *l = v;
            }
            if let Some(r) = ratio {
                *h = r;
            }
        }
        Load { queued: self.board.outstanding(), latency, open: [false; Lane::COUNT], cores: cores_slowdown(), slack: self.board.slack(tag), host_scale }
    }

    /// The prices with what the scoreboard measured: a device job's host CPU.
    fn measured_prices(&self) -> Prices {
        let mut p = self.prices.clone();
        // A device job's fixed host CPU, measured; the per-row part is the price's, scaled by the lane's ratio.
        for (l, (_, cpu, _)) in Lane::ALL.into_iter().zip(self.board.measured()) {
            if let (Some(c), true) = (cpu, l == Lane::Gpu) {
                p.host[l.index()].submission = c;
            }
        }
        p
    }

    /// Places each launch of a batch of kind `tag`, largest first, by host CPU (`Prices::choose_host`): per launch,
    /// in the batch's order, its lane, its cost there and the fastest lane's; and the load it was weighed against.
    pub fn place(&self, tag: &'static str, batch: &Batch) -> Result<Placement, String> {
        let predicted = self.predict(batch, &self.load(tag));
        self.place_predicted(tag, batch, &predicted)
    }

    /// The learned model's cost of every launch of `batch` on every lane that can run it ([`crate::cost_model`]),
    /// one call for the batch under `load`.
    pub fn predict(&self, batch: &Batch, load: &Load) -> Vec<[Option<crate::cost_model::Predicted>; Lane::COUNT]> {
        let kernels: Vec<(&Kernel, Vec<Lane>)> = batch.0.iter().map(|l| (&l.kernel, self.backends.iter().filter(|b| b.can(&l.kernel)).map(|b| b.lane()).collect())).collect();
        crate::cost_model::predict_batch(&kernels, load.cores)
    }

    /// [`Executor::place`] with the model's costs (`predicted`, per launch by lane).
    pub fn place_predicted(&self, tag: &'static str, batch: &Batch, predicted: &[[Option<crate::cost_model::Predicted>; Lane::COUNT]]) -> Result<Placement, String> {
        let mut order: Vec<usize> = (0..batch.0.len()).collect();
        order.sort_by(|&a, &b| batch.0[b].kernel.units().total_cmp(&batch.0[a].kernel.units()));
        let prices = self.measured_prices();
        let start = self.load(tag);
        let mut load = start;
        let mut placed = vec![(Lane::Cpu, Cost::default(), Cost::default()); batch.0.len()];
        for i in order {
            let l = &batch.0[i];
            // A launch the caller did not pin goes to the measurement's lane when that lane can run it.
            let pin = l.pin.or_else(|| measured_lane_for(&l.kernel).filter(|&m| self.backends.iter().any(|b| b.lane() == m && b.can(&l.kernel))));
            let able: Vec<Lane> = self.backends.iter().filter(|b| pin.is_none_or(|p| p == b.lane()) && b.can(&l.kernel)).map(|b| b.lane()).collect();
            let (lane, cost, fastest) = prices.choose_host_predicted(&l.kernel, &able, &load, &predicted[i]).ok_or_else(|| {
                format!("no lane can run launch {i} ({}, {:.3e} units){}", l.kernel.form().name(), l.kernel.units(), l.pin.map_or(String::new(), |p| format!(" on {}", p.name())))
            })?;
            let at = lane.index();
            if !load.open[at] {
                load.open[at] = true;
                load.queued[at] += load.latency[at];
            }
            load.queued[at] += cost.wall;
            placed[i] = (lane, cost, fastest);
        }
        Ok((placed, start))
    }

    /// Runs `f` on the caller's thread, scored as `lane`'s phase `name`: host work around a batch, such as filling
    /// its staged columns after `begin`.
    pub fn phase<R>(&self, lane: Lane, name: &'static str, f: impl FnOnce() -> R) -> R {
        let (c0, t0) = (crate::score::thread_cpu(), Instant::now());
        let r = f();
        self.board.add_phase(lane, name, crate::score::thread_cpu() - c0, t0.elapsed().as_secs_f64());
        r
    }

    /// Runs a batch: placed, its jobs on every lane at once; returns when every job is done.
    pub fn run(&self, batch: Batch) -> Result<(Vec<Done>, Report), String> {
        self.begin(batch)?.wait()
    }

    /// [`Executor::begin`] for a batch of kind `tag`: its placement, the overlap its caller gives it before it waits
    /// and its stall are scored under the kind, and the kind's measured overlap is its slack.
    pub fn run_as(&self, tag: &'static str, batch: Batch) -> Result<(Vec<Done>, Report), String> {
        self.begin_as(tag, batch)?.wait()
    }

    /// Places a batch and queues its jobs, without waiting: the lanes run while the caller works.
    pub fn begin(&self, batch: Batch) -> Result<Running, String> {
        self.begin_as("batch", batch)
    }

    /// Places a batch of kind `tag` and queues its jobs, without waiting: the plan, and the claims the lanes take
    /// their launches from (decision 0100 §11).
    pub fn begin_as(&self, tag: &'static str, batch: Batch) -> Result<Running, String> {
        let cpu0 = process_cpu();
        let begun = Instant::now();
        let predicted = self.predict(&batch, &self.load(tag));
        let (costs, load) = self.place_predicted(tag, &batch, &predicted)?;
        let place = begun.elapsed().as_secs_f64();
        self.board.placed(tag, &costs, load.slack);
        let prices = self.measured_prices();
        let n = batch.0.len();
        // Every lane's cost of every launch, for the claims; the plan's lane, and when it should start each.
        let mut all: Vec<[Option<Cost>; Lane::COUNT]> = vec![[None; Lane::COUNT]; n];
        let mut pinned = vec![false; n];
        let mut order: [Vec<usize>; Lane::COUNT] = Default::default();
        let mut due = vec![0.0; n];
        let mut per_lane = [0usize; Lane::COUNT];
        for (i, l) in batch.0.iter().enumerate() {
            let measured = measured_lane_for(&l.kernel).filter(|&m| self.backends.iter().any(|b| b.lane() == m && b.can(&l.kernel)));
            pinned[i] = l.pin.is_some() || measured.is_some();
            for b in &self.backends {
                if b.can(&l.kernel) {
                    all[i][b.lane().index()] = prices.cost_predicted(&l.kernel, b.lane(), &load, predicted[i][b.lane().index()]);
                }
            }
            let (lane, c, _) = costs[i];
            all[i][lane.index()] = Some(c);
            if !lane.is_pool() {
                due[i] = load.queued[lane.index()];
            }
            per_lane[lane.index()] += 1;
        }
        let mut by_size: Vec<usize> = (0..n).collect();
        by_size.sort_by(|&a, &b| batch.0[b].kernel.units().total_cmp(&batch.0[a].kernel.units()));
        for &i in &by_size {
            order[costs[i].0.index()].push(i);
        }
        // The cores' launches start as the pool's threads free up: the work outstanding on the cores spread over the
        // threads, then each launch, largest first, on the thread free soonest (the cores' slowdown is in its wall).
        let host_queued = load.queued[Lane::Cpu.index()] + load.queued[Lane::Sql.index()];
        let mut free_at = vec![host_queued / threads() as f64; threads()];
        for &i in by_size.iter().filter(|&&i| costs[i].0.is_pool()) {
            let t = free_at.iter_mut().min_by(|a, b| a.total_cmp(b)).expect("a thread");
            due[i] = *t;
            *t += costs[i].1.wall;
        }
        for lane in Lane::ALL {
            let est: f64 = order[lane.index()].iter().map(|&i| costs[i].1.wall).sum();
            self.board.plan(lane, per_lane[lane.index()] as i64, est);
        }
        // The GPU lane's launches are charged to the launch budget where they are made (`gpu::GpuBackend::run`,
        // decision 0100 §2).
        let (send, take) = std::sync::mpsc::channel();
        let claims = Arc::new(Claims {
            kernels: batch.0.into_iter().map(|l| l.kernel).collect(),
            state: (0..n).map(|_| std::sync::atomic::AtomicU8::new(0)).collect(),
            plan: costs.iter().map(|c| c.0).collect(),
            pinned,
            costs: all,
            fastest: costs.iter().map(|c| c.2).collect(),
            order,
            due,
            started: Default::default(),
            begun,
            send: std::sync::Mutex::new(send),
            board: Arc::clone(&self.board),
            span: rerail_context::heap_span(),
        });
        let mut hosts = Vec::new();
        for (at, b) in self.backends.iter().enumerate() {
            let lane = b.lane();
            match &self.workers[at] {
                // The cores: as many pool jobs as their planned launches (at most the pool's threads), each taking
                // launches until none is left for it.
                None => {
                    hosts.push(Arc::clone(b));
                    for _ in 0..per_lane[lane.index()].min(threads()) {
                        let (claims, backend) = (Arc::clone(&claims), Arc::clone(b));
                        // The launches run in their submitter's run, on whichever pool thread takes them.
                        let run = rerail_context::job_run();
                        // `in_run`: the claims (the batch's kernels, their columns and device leases) may be the last
                        // holder's, and a lease goes back to its pool in the run (Q337).
                        rerail_context::cores_spawn_fifo(move || {
                            let _run = rerail_context::enter(run);
                            // Moved in after the run is entered, so they drop before it is left: the last claims
                            // drop their kernels' buffers into the machine's pool (decision 0442).
                            let (claims, backend) = (claims, backend);
                            as_job(if lane == Lane::Sql { "SQL launches" } else { "the cores' launches" }, || claims.serve_host(&*backend))
                        });
                    }
                }
                // A device lane: its worker claims its share when it reaches the batch, and a device with nothing
                // planned may still take the others' launches once they fall behind.
                Some(w) => {
                    if per_lane[lane.index()] > 0 || (0..n).any(|i| !claims.pinned[i] && claims.costs[i][lane.index()].is_some()) {
                        w.send(Arc::clone(&claims)).map_err(|_| format!("{} lane: its worker ended", lane.name()))?;
                    }
                }
            }
        }
        Ok(Running { claims, take, hosts, tag, report: Report { place, ..Report::default() }, cpu0, replies: vec![] })
    }


    /// Runs `f` as a job on the cores' pool, scored as host work named `name` (`estimate`: the caller's guess of
    /// its seconds, for the placement of what follows; 0 when unknown).
    pub fn spawn<R: Send + 'static>(&self, name: &'static str, estimate: f64, f: impl FnOnce() -> R + Send + 'static) -> Job<R> {
        let mut ticket = self.board.queue(Lane::Cpu, vec![Item { form: name, units: 0.0, estimate, host: estimate }]);
        let (reply, take) = std::sync::mpsc::sync_channel(1);
        let board = Arc::clone(&self.board);
        // Declined in a wait with a deadline ([`declines`]): queued again, for a thread that is not waiting.
        // The check reads the job's expected wall, which is its run's: it is made in the run (decision 0442).
        fn queue(job: Box<dyn FnOnce() -> bool + Send>, name: &'static str, estimate: f64, run: Option<Arc<dyn rerail_context::RunOwn>>) {
            rerail_context::cores_spawn_fifo(move || {
                let declined = {
                    let _run = rerail_context::enter(run.clone());
                    declines(name, estimate)
                };
                if declined {
                    return queue(job, name, estimate, run);
                }
                job();
            });
        }
        // The job is its caller's run's (decision 0442), on whichever pool thread takes it.
        let run = rerail_context::job_run();
        queue(Box::new({
            let run = run.clone();
            move || {
                let _run = rerail_context::enter(run);
                board.start(&mut ticket);
                let r = as_job(name, || std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
                board.finish(ticket, r.is_ok());
                reply.send((r, Instant::now())).is_ok()
            }
        }), name, estimate, run);
        Job { name, take }
    }
}

impl Running {
    /// Whether every launch replied, without blocking or consuming its result.
    /// Dependency schedulers can release successors before an unrelated batch finishes.
    pub fn ready(&mut self) -> bool {
        while let Ok(reply) = self.take.try_recv() { self.replies.push(reply); }
        self.replies.iter().map(|(_, ids, _)| ids.len()).sum::<usize>() == self.claims.kernels.len()
    }
    /// Waits for every launch: each one's output, in the batch's order, and the batch's report. Meanwhile the
    /// caller runs free launches itself: the cores' that the pool has not reached, and those of a lane behind its
    /// plan (decision 0100 §11).
    pub fn wait(self) -> Result<(Vec<Done>, Report), String> {
        let Running { claims, take, hosts, tag, mut report, cpu0, replies } = self;
        let mut replies = replies.into_iter();
        let asked = Instant::now();
        let on_pool = on_pool();
        let n = claims.kernels.len();
        let mut outs: Vec<Option<(Lane, Output)>> = vec![None; n];
        let mut failed: Option<String> = None;
        let mut span: [Option<(Instant, Instant)>; Lane::COUNT] = [None; Lane::COUNT];
        let mut ran = [0.0f64; Lane::COUNT];
        let mut got = 0usize;
        let mut helped = 0u64;
        let mut wait = Waiting::new("a batch's launches");
        let mut lane_cpu = [0.0f64; Lane::COUNT];
        // The launches replied: what the wait's deadline is no longer for (`Claims::expected_end`).
        let mut done = vec![false; n];
        let mut store = |(lane, ids, (r, start, end, cpu)): Got, got: &mut usize, done: &mut [bool]| {
            *got += ids.len();
            ids.iter().for_each(|&i| done[i] = true);
            lane_cpu[lane.index()] += cpu;
            let s = &mut span[lane.index()];
            *s = Some(s.map_or((start, end), |(a, b)| (a.min(start), b.max(end))));
            ran[lane.index()] += end.duration_since(start).as_secs_f64();
            match r {
                Ok(r) if r.len() == ids.len() => {
                    for (&i, o) in ids.iter().zip(r) {
                        outs[i] = Some((lane, o));
                    }
                }
                Ok(r) => {
                    failed.get_or_insert(format!("{} lane: {} outputs for {} launches", lane.name(), r.len(), ids.len()));
                }
                Err(e) => {
                    failed.get_or_insert(format!("{} lane: {e}", lane.name()));
                }
            }
        };
        while got < n {
            match replies.next().map(Ok).unwrap_or_else(|| take.try_recv()) {
                Ok(g) => {
                    store(g, &mut got, &mut done);
                    // More to wait for: the job last run did not hold up the batch's end.
                    if got < n {
                        wait.polled();
                    }
                    continue;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                Err(std::sync::mpsc::TryRecvError::Empty) => wait.polled(),
            }
            // Free launches the caller can run: the cores' own, or one a lane behind its plan has not reached.
            let mine = hosts.iter().find_map(|host| {
                let lane = host.lane();
                // SQL connections belong to pool jobs. A caller outside the pool
                // must not add another SQL worker beyond RERAIL_THREADS.
                if lane == Lane::Sql && !on_pool { return None; }
                let i = claims.order[lane.index()].iter().rev().copied().find(|&i| claims.free(i) && claims.claim(i, lane)).or_else(|| claims.take_late(lane))?;
                Some((host, i, lane))
            });
            if let Some((host, i, lane)) = mine {
                let ticket = claims.board.claimed(lane, vec![claims.item(i, lane)], claims.begun);
                let r = run_job(&**host, &claims.board, &[&claims.kernels[i]], ticket);
                store((lane, vec![i], r), &mut got, &mut done);
                helped += 1;
                continue;
            }
            // On one of the pool's threads, the pool's other jobs meanwhile: those expected to end before the
            // batch's launches are (Q203 item 5); a longer one is left to a thread that is not waiting.
            if on_pool && wait.help_within(claims.expected_end(|i| done[i])) {
                continue;
            }
            match take.recv_timeout(std::time::Duration::from_micros(100)) {
                Ok(g) => store(g, &mut got, &mut done),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        if let Some(e) = failed {
            return Err(e);
        }
        if got < n {
            return Err(format!("{} of {n} launches were never run: a lane's worker ended", n - got));
        }
        // Ready when the last lane's launch ended.
        wait.end(span.iter().flatten().map(|(_, b)| *b).max());
        for lane in Lane::ALL {
            if let Some((a, b)) = span[lane.index()] {
                report.wall[lane.index()] = b.duration_since(a).as_secs_f64();
            }
            report.joules[lane.index()] = WATTS[lane.index()] * ran[lane.index()];
        }
        report.cpu = process_cpu() - cpu0;
        report.lane_cpu = lane_cpu;
        let mut on = [0u64; Lane::COUNT];
        let mut moved = 0u64;
        let mut done = Vec::with_capacity(n);
        for (i, o) in outs.into_iter().enumerate() {
            let (lane, out) = o.expect("every launch ran");
            let c = claims.costs[i][lane.index()].unwrap_or_default();
            let fastest = claims.fastest[i];
            on[lane.index()] += 1;
            moved += u64::from(lane != claims.plan[i]);
            report.launches[lane.index()] += 1;
            report.lost += (c.wall - fastest.wall).max(0.0);
            if !lane.is_pool()
                && let Some(cc) = claims.costs[i][Lane::Cpu.index()]
            {
                report.cpu_freed += cc.wall;
            }
            done.push(Done { out, lane, estimate: c.wall, fastest: fastest.wall, host: c.host });
        }
        report.total = claims.begun.elapsed().as_secs_f64();
        claims.board.collected(tag, asked.duration_since(claims.begun).as_secs_f64(), asked.elapsed().as_secs_f64(), on, moved, helped);
        Ok((done, report))
    }
}


/// A batch whose launches are taken one by one as each ends ([`Running::each`]): one submission to the lanes, and
/// a consumer of launch `i` waits for `i` alone, not for the batch's slowest (decision 0114 §2).
pub struct Each {
    claims: Arc<Claims>,
    cpu: Option<Arc<dyn Backend>>,
    state: std::sync::Mutex<EachState>,
    tag: &'static str,
}

struct EachState {
    take: Receiver<Got>,
    outs: Vec<Option<Result<Output, String>>>,
    ended: bool,
}

impl Running {
    /// The batch, its launches taken one at a time ([`Each::take`]).
    pub fn each(self) -> Each {
        let Running { claims, take, hosts, tag, replies, .. } = self;
        let n = claims.kernels.len();
        // The caller runs its own launches on the cores' backend; replies a scheduler polled already are kept.
        let cpu = hosts.into_iter().find(|b| b.lane() == Lane::Cpu);
        let mut state = EachState { take, outs: (0..n).map(|_| None).collect(), ended: false };
        for g in replies {
            state.store(g);
        }
        Each { claims, cpu, state: std::sync::Mutex::new(state), tag }
    }
}

impl EachState {
    fn store(&mut self, (lane, ids, (r, _, _, _)): Got) {
        match r {
            Ok(r) if r.len() == ids.len() => {
                for (&i, o) in ids.iter().zip(r) {
                    self.outs[i] = Some(Ok(o));
                }
            }
            Ok(r) => {
                let e = format!("{} lane: {} outputs for {} launches", lane.name(), r.len(), ids.len());
                ids.iter().for_each(|&i| self.outs[i] = Some(Err(e.clone())));
            }
            Err(e) => ids.iter().for_each(|&i| self.outs[i] = Some(Err(format!("{} lane: {e}", lane.name())))),
        }
    }
}

impl Each {
    /// Launch `i`'s output, once it ended: run here if no lane claimed it yet; meanwhile the outputs that come in
    /// are kept for their takers, and the pool's jobs are helped.
    pub fn take(&self, i: usize) -> Result<Output, String> {
        let mut wait = Waiting::new("a launch of a batch");
        loop {
            {
                let mut st = self.state.lock().unwrap_or_else(|p| p.into_inner());
                if let Some(o) = st.outs[i].take() {
                    return o;
                }
                while !st.ended {
                    match st.take.try_recv() {
                        Ok(g) => st.store(g),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => st.ended = true,
                    }
                }
                if let Some(o) = st.outs[i].take() {
                    return o;
                }
                if st.ended {
                    return Err(format!("{}: launch {i} was never run: a lane's worker ended", self.tag));
                }
            }
            // Its own launch, if no lane has it: the caller runs it on the cores.
            if let Some(cpu) = &self.cpu
                && self.claims.free(i)
                && self.claims.claim(i, Lane::Cpu)
            {
                let ticket = self.claims.board.claimed(Lane::Cpu, vec![self.claims.item(i, Lane::Cpu)], self.claims.begun);
                let r = run_job(&**cpu, &self.claims.board, &[&self.claims.kernels[i]], ticket);
                self.state.lock().unwrap_or_else(|p| p.into_inner()).store((Lane::Cpu, vec![i], r));
                continue;
            }
            if on_pool() && wait.help() {
                continue;
            }
            wait.polled();
            std::thread::sleep(std::time::Duration::from_micros(50));
        }
    }
}

impl Default for Executor {
    fn default() -> Self {
        Executor::new()
    }
}

/// The CPU lane: the reference kernels, a job a launch on the executor's pool (one parallel pass when called with
/// several). Its space keeps a join's right side sorted by key 0, by the join's id.
#[derive(Default)]
pub struct CpuBackend {
    space: std::sync::Mutex<CpuSpace>,
}

#[derive(Default)]
struct CpuSpace {
    sorted: std::collections::HashMap<u64, (usize, Arc<crate::rows::Keyed>)>,
    bytes: usize,
    counts: SpaceCounts,
}

impl CpuBackend {
    /// The sort of a join's right side: kept by its id, or made (and kept when it has one).
    fn keyed(&self, right: &crate::kernel::Keys, id: Option<u64>) -> Result<Arc<crate::rows::Keyed>, String> {
        let rows = right[0].len();
        let Some(id) = id else {
            return Ok(Arc::new(crate::rows::Keyed::new(&right[0])));
        };
        let mut s = self.space.lock().map_err(|_| "the cpu lane's space was poisoned")?;
        if let Some((n, k)) = s.sorted.get(&id) {
            if *n != rows {
                return Err(format!("join: id {id} was kept with {n} rows, now names {rows}"));
            }
            let k = Arc::clone(k);
            s.counts.hits += 1;
            return Ok(k);
        }
        s.counts.misses += 1;
        drop(s);
        let k = Arc::new(crate::rows::Keyed::new(&right[0]));
        let mut s = self.space.lock().map_err(|_| "the cpu lane's space was poisoned")?;
        // The sort's order, keys and runs.
        s.bytes += rows * 12 + k.runs.len() * 16;
        s.sorted.insert(id, (rows, Arc::clone(&k)));
        Ok(k)
    }

    fn join(&self, k: &Kernel) -> Result<Output, String> {
        if let Kernel::Program(p) = k {
            return p.0.run(Lane::Cpu).map(|r| Output::Program(crate::kernel::ProgramResult(r))).map_err(|e| format!("program {}: {e}", p.0.name()));
        }
        let Kernel::Join { left, right, right_id, .. } = k else {
            return Ok(crate::cpu::run(k));
        };
        Kernel::join_shape(left, right)?;
        let keyed = self.keyed(right, *right_id)?;
        Ok(Output::Pairs(crate::cpu::join(left, right, Some(&keyed))))
    }
}

impl Backend for CpuBackend {
    fn lane(&self) -> Lane {
        Lane::Cpu
    }
    fn can(&self, k: &Kernel) -> bool {
        match k {
            Kernel::Join { left, right, .. } => Kernel::join_shape(left, right).is_ok(),
            Kernel::Program(p) => p.0.per_unit(Lane::Cpu).is_some(),
            _ => true,
        }
    }
    fn submit(&self, ks: &[&Kernel]) -> Result<Vec<Output>, String> {
        self.submit_timed(ks).map(|(o, _)| o)
    }
    /// One launch runs on the calling thread; several on the rayon pool, each worker's CPU counted.
    fn submit_timed(&self, ks: &[&Kernel]) -> Result<(Vec<Output>, Phases), String> {
        use rayon::prelude::*;
        if ks.len() == 1 {
            // The kernel parallelizes inside, on the pool; its workers' CPU is the scoreboard's (each job timed on its
            // thread). A `broadcast` to read the pool's threads waits for every one of them, the main thread's slot
            // too (`threads`: the main thread is one of the pool's), which never takes it: the run hung.
            return Ok((vec![self.join(ks[0])?], Phases::default()));
        }
        let me = std::thread::current().id();
        let ran: Vec<(Output, f64)> = rerail_context::on_cores(|| {
            ks.par_iter().carried()
                .map(|k| {
                    let c = thread_cpu();
                    let o = self.join(k)?;
                    Ok((o, if std::thread::current().id() == me { 0.0 } else { thread_cpu() - c }))
                })
                .collect::<Result<_, String>>()
        })?;
        let worker_cpu = ran.iter().map(|r| r.1).sum();
        Ok((ran.into_iter().map(|r| r.0).collect(), Phases { worker_cpu, ..Phases::default() }))
    }
    fn forget(&self, id: u64) {
        if let Ok(mut s) = self.space.lock()
            && let Some((rows, k)) = s.sorted.remove(&id)
        {
            s.bytes -= rows * 12 + k.runs.len() * 16;
        }
    }
    fn clear(&self) {
        if let Ok(mut s) = self.space.lock() {
            s.sorted.clear();
            s.bytes = 0;
        }
    }
    fn space(&self) -> SpaceCounts {
        self.space.lock().map(|s| SpaceCounts { entries: s.sorted.len(), bytes: s.bytes, ..s.counts }).unwrap_or_default()
    }
}

/// This thread's CPU seconds: the device layer's clock (`rerail_device::os`, macOS, Linux and Windows); 0 where there
/// is none.
pub fn thread_cpu() -> f64 {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    return rerail_device::os::thread_cpu();
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    0.0
}

/// The process's user + system CPU seconds: the device layer's clock, as [`thread_cpu`]; 0 where there is none.
pub fn process_cpu() -> f64 {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    return rerail_device::os::process_cpu();
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    0.0
}

#[cfg(all(test, target_os = "macos"))]
mod stack_tests {
    /// The guard on helping ([`super::help_once`]) reads the stack left below a frame: on a thread of a known stack,
    /// it is that stack less what the thread has used (2026-11-13: unbounded helps overflowed a pool thread).
    #[test]
    fn the_stack_left_is_measured_on_the_threads_own_stack() {
        let asked = 3 << 20;
        // The stack the thread was given: at least what it asked for (std's `Builder::stack_size`: "may be greater";
        // under Relax far greater, 32 GiB reserved), as the platform reports it.
        let (left, size) = std::thread::Builder::new().stack_size(asked).spawn(|| (super::stack_left(), super::stack_bounds().map(|(low, top)| top - low))).unwrap().join().unwrap();
        let (left, size) = (left.expect("measured"), size.expect("the platform's bounds"));
        assert!(size >= asked - (64 << 10), "{size} given for {asked} asked");
        assert!(left <= size + (64 << 10) && left > size - (256 << 10), "{left} of {size} (the platform counts its guard page)");
        let deeper = std::thread::Builder::new().stack_size(asked).spawn(|| {
            // Written through a `&mut`, so it is the frame's (optimized, a zero array never written was a constant,
            // and the frame held none of it).
            let mut pad = [0u8; 512 << 10];
            std::hint::black_box(&mut pad);
            let left = super::stack_left().unwrap();
            std::hint::black_box(&mut pad);
            left
        }).unwrap().join().unwrap();
        assert!(deeper + (512 << 10) <= left + (64 << 10), "a frame of 512 KiB is counted: {deeper} after {left}");
    }
}

#[cfg(test)]
mod job_scope_tests {
    use std::cell::Cell;

    thread_local! {
        static DEPTH: Cell<u32> = const { Cell::new(0) };
        static ENTERED: Cell<u32> = const { Cell::new(0) };
    }

    fn enter() -> Box<dyn std::any::Any> {
        ENTERED.set(ENTERED.get() + 1);
        Box::new(DEPTH.replace(0))
    }

    fn exit(saved: Box<dyn std::any::Any>) {
        DEPTH.set(*saved.downcast::<u32>().expect("the saved depth"));
    }

    /// Decision 0386: every job runs in a scope of its own, entered before it and exited after it, also when it
    /// panics; a job nested in another (a wait that ran it) sees its own state, and the outer's comes back.
    #[test]
    fn a_job_runs_in_a_scope_of_its_own() {
        super::set_job_scope(enter, exit);
        std::thread::spawn(|| {
            DEPTH.set(7);
            let seen = super::as_job("a test's job", || {
                let outer = DEPTH.replace(1);
                let nested = super::as_job("a nested job", || DEPTH.get());
                (outer, nested, DEPTH.get())
            });
            assert_eq!(seen, (0, 0, 1), "each job starts with its own state; the outer's is back after the nested one");
            assert_eq!(DEPTH.get(), 7, "the thread's is back after the job");
            let r = std::panic::catch_unwind(|| super::as_job("a panicking job", || {
                DEPTH.set(3);
                panic!("a test's panic")
            }));
            assert!(r.is_err());
            assert_eq!(DEPTH.get(), 7, "restored after a panic too");
            assert_eq!(ENTERED.get(), 3);
        })
        .join()
        .unwrap();
    }

    /// The count of command buffers a thread holds uncommitted.
    #[test]
    fn a_thread_counts_its_uncommitted_command_buffers() {
        std::thread::spawn(|| {
            super::command_opened();
            super::command_opened();
            assert_eq!(super::uncommitted_here(), 2);
            super::command_committed();
            super::command_committed();
            super::assert_no_uncommitted("a test");
        })
        .join()
        .unwrap();
    }
}
