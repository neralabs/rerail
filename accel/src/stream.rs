//! A host stream (decision 0113 §3): host jobs a caller submits as they become ready, each with its estimate, run on
//! the cores' one pool. The caller decides **what** may run (what is ready) and **how big** a job is; the executor
//! decides **how many run at once**.
//!
//! - **Claims.** Each submitted job is queued, scored on the scoreboard as host work with its estimate, and claimed
//!   once, by whoever reaches it first: one of the stream's workers, or the caller when it waits. Highest rank first
//!   ([`Stream::submit_ranked`]: decision 0282, the caller's critical path first), then largest first.
//! - **Workers.** The executor starts a worker for the stream only while the stream's queued estimate, spread over
//!   the workers serving it, is above its **floor** (the cost below which a pool job loses to running inline), and
//!   while the cores leave a thread: the pool's threads less the caller's, less what else runs on the cores, over
//!   the machine's load (`cores_slowdown`). A call starts at most one worker per job queued, and never again for a
//!   worker that ended during it (one that found nothing to claim). Otherwise the jobs wait for the caller. With one
//!   thread (`RERAIL_THREADS=1`), or on a loaded machine, every job runs on the caller, in the order it waits for
//!   them.
//! - **The floor** is measured: four times the stream's workers' start latency (from being started to their first
//!   claim), at least `RERAIL_STREAM_FLOOR` seconds (100 µs). The latency is a decaying minimum of the starts: a
//!   worker started while every thread of the pool was busy waits for one, and that wait is the queue's, not a
//!   start's. Averaged in, it raised the floor to tens of milliseconds (p90 24 ms, the rules over `all`), every job
//!   under it ran on the caller, and with no worker started no start measured it down again, while the pool's threads
//!   stood idle.
//! - **Waiting.** [`Stream::wait`] runs the awaited job itself if no worker has claimed it, else helps the pool
//!   ([`crate::exec::help_once`]) until the job ends.
//! - **Waking.** A waiter with nothing to run sleeps until one of the stream's jobs ends ([`Stream::pause`]), at most
//!   a bounded nap: woken by the job's end, not by polling (a nap of up to 1 ms after each ended job was 0.5 s of an
//!   edit's run on the critical path).
//! - **The oldest run first.** The streams open on an executor are ranked by when they opened: the oldest first. A
//!   program's runs overlap (the chunks a corpus run evaluates at once, each its own planner run and stream), and
//!   the oldest is the one the others wait behind: the chunks are filed in order, from the front of a bounded
//!   flight. A stream that holds a start back because others' jobs fill the pool's threads asks for one
//!   ([`Streams`]); a worker of a younger stream, between two jobs, gives its thread instead of claiming the next:
//!   it ends, and wakes the older stream's waiter, which starts a worker. Ranked only by the jobs in each stream,
//!   a younger run's jobs took the threads first as often as the oldest's: on the rules over `all`, 7,044 starts
//!   were held for others' jobs, 7.5 strata of other runs running at each.
//! - **No nesting.** A job never runs inside another on one thread: a job that waits (on a device batch) and helps
//!   the pool may take a stream worker, which then claims nothing, since the outer job may hold what the inner
//!   needs (a lock).
//!
//! The jobs may borrow what outlives the stream ([`Executor::stream`] runs it as a scope), and a job that panics is an
//! error to its waiter.
//!
//! `RERAIL_STREAM_AT_SUBMIT=1` (a test aid) runs each job on its caller as it is submitted: the schedule in which every
//! job has ended before its caller goes on, as when the workers claim each at once and the caller is slow.

use crate::exec::{Executor, help_once, on_pool, threads, cores_slowdown};
use crate::lanes::Lane;
use crate::score::{Item, Scoreboard, Ticket};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

type Slot<R> = Arc<Mutex<Option<std::thread::Result<R>>>>;

/// `RERAIL_STREAM_AT_SUBMIT` (the module's note): a setting of the run (`rerail_context::setting`).
fn at_submit() -> bool {
    rerail_context::setting(|| std::env::var_os("RERAIL_STREAM_AT_SUBMIT").is_some())
}

thread_local! {
    /// Stream jobs running on this thread now (a waiter or a helper may run one inside another's wait).
    static IN_JOB: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Whether this thread runs a host stream's job now: work it starts runs on a thread a stream counts already.
pub(crate) fn in_job() -> bool {
    IN_JOB.get() > 0
}

struct Queued<'s> {
    id: u64,
    estimate: f64,
    /// Claimed before every job of a lower rank (decision 0282).
    rank: f64,
    job: Box<dyn FnOnce() + Send + 's>,
    ticket: Ticket,
    /// The run that submitted it: the job runs in it, on whichever thread claims it (decision 0442).
    run: Option<Arc<dyn rerail_context::RunOwn>>,
}

struct State<'s> {
    name: &'static str,
    queue: Mutex<Vec<Queued<'s>>>,
    /// Workers serving the stream now.
    serving: AtomicUsize,
    /// Of `serving`, the workers started that no thread of the pool has taken up yet.
    starting: AtomicUsize,
    /// The measured start latency of a worker, in nanoseconds (a decaying minimum: the module's note).
    latency: AtomicU64,
    board: Arc<Scoreboard>,
    next: AtomicU64,
    /// Jobs run by the caller and by workers, and the workers started (for tests and the trace).
    by_caller: AtomicUsize,
    /// Workers that claimed nothing, started on a thread inside a stream job; starts held back by the cores, and by
    /// the floor (for the trace).
    nested: AtomicUsize,
    held_cores: AtomicUsize,
    /// Of `held_cores`, by cause ([`StreamCounts`]); at the load's holds, the slowdowns' sum in millionths; at the
    /// others' holds, the jobs running by their form, summed over the holds.
    held_load: AtomicUsize,
    held_others: AtomicUsize,
    held_full: AtomicUsize,
    slowdown_ppm: AtomicU64,
    held_by: Mutex<Vec<(&'static str, usize)>>,
    held_floor: AtomicUsize,
    /// Of `held_floor`, the starts the prior floor alone would have let start: held by the measured start latency.
    held_latency: AtomicUsize,
    /// Its workers' threads given to an older stream that waited for one.
    gave: AtomicUsize,
    /// At the starts the floor held: the floor's and the queued estimate's sums, in nanoseconds (for the trace).
    floor_ns: AtomicU64,
    queued_ns: AtomicU64,
    by_workers: AtomicUsize,
    workers: AtomicUsize,
    peak: AtomicUsize,
    running: AtomicUsize,
    /// Its place among the executor's streams, its waiters' wake-up, and the executor's streams.
    want: Arc<Want>,
    streams: Arc<Streams>,
    /// The caller's thread and the stream jobs it was inside when it opened the stream: on that frame the caller may
    /// claim the stream's jobs whatever the depth (`Stream::help`), as `Stream::wait` claims the one it waits for.
    caller: (std::thread::ThreadId, u32),
}

/// A stream's place among the executor's streams: its rank (when it opened), whether it waits for a thread, and its
/// waiters' wake-up (`Stream::pause`), which a younger stream's worker rings when it gives its thread.
struct Want {
    order: u64,
    /// It held a start back for others' jobs on the pool's threads, since its last start of workers.
    wanted: std::sync::atomic::AtomicBool,
    /// A younger stream's worker gave it a thread: its waiter starts workers when it wakes.
    given: std::sync::atomic::AtomicBool,
    /// Jobs ended so far, and the waiters' wake-up when one does or a thread is given.
    ended: Mutex<u64>,
    wake: Condvar,
}

/// The host streams open on an executor, oldest first (the module's note).
#[derive(Default)]
pub(crate) struct Streams {
    next: AtomicU64,
    open: Mutex<Vec<Arc<Want>>>,
}

impl Streams {
    fn open(&self) -> Arc<Want> {
        let want = Arc::new(Want { order: self.next.fetch_add(1, Ordering::Relaxed), wanted: Default::default(), given: Default::default(), ended: Mutex::new(0), wake: Condvar::new() });
        self.open.lock().unwrap_or_else(|p| p.into_inner()).push(Arc::clone(&want));
        want
    }

    fn close(&self, want: &Arc<Want>) {
        self.open.lock().unwrap_or_else(|p| p.into_inner()).retain(|w| !Arc::ptr_eq(w, want));
    }

    /// Whether a stream older than `me` waits for a thread: it is given this one (its waiter woken to start a
    /// worker), once for each start it held back.
    fn give(&self, me: &Want) -> bool {
        let open = self.open.lock().unwrap_or_else(|p| p.into_inner());
        let Some(w) = open.iter().take_while(|w| w.order < me.order).find(|w| w.wanted.swap(false, Ordering::AcqRel)) else { return false };
        w.given.store(true, Ordering::Release);
        let _ended = w.ended.lock().unwrap_or_else(|p| p.into_inner());
        w.wake.notify_all();
        true
    }
}

impl<'s> State<'s> {
    /// The job `prefer` if it is still queued, else the queued job of the highest rank, the largest of those (none with
    /// `only`).
    fn claim(&self, prefer: Option<u64>, only: bool) -> Option<Queued<'s>> {
        let mut q = self.queue.lock().unwrap_or_else(|p| p.into_inner());
        let at = match prefer.and_then(|id| q.iter().position(|j| j.id == id)) {
            Some(at) => at,
            None if only => return None,
            None => (0..q.len()).max_by(|&a, &b| q[a].rank.total_cmp(&q[b].rank).then(q[a].estimate.total_cmp(&q[b].estimate)))?,
        };
        Some(q.swap_remove(at))
    }

    fn run(&self, mut j: Queued<'s>, caller: bool) {
        // In its run from its start to its finish: the scoreboard files the job's measures in the run's samples.
        let in_run = rerail_context::enter(j.run.take());
        self.board.start(&mut j.ticket);
        let now = self.running.fetch_add(1, Ordering::AcqRel) + 1;
        self.peak.fetch_max(now, Ordering::AcqRel);
        IN_JOB.set(IN_JOB.get() + 1);
        crate::exec::in_job_scope(j.job);
        IN_JOB.set(IN_JOB.get() - 1);
        self.running.fetch_sub(1, Ordering::AcqRel);
        self.board.finish(j.ticket, true);
        drop(in_run);
        if caller { &self.by_caller } else { &self.by_workers }.fetch_add(1, Ordering::Relaxed);
        *self.want.ended.lock().unwrap_or_else(|p| p.into_inner()) += 1;
        self.want.wake.notify_all();
    }

    /// The floor: a worker's measured start latency, four times over, and at least the prior; and the prior.
    fn floor(&self) -> (f64, f64) {
        // The run's setting (decision 0442).
        let prior = rerail_context::setting(|| std::env::var("RERAIL_STREAM_FLOOR").ok().and_then(|v| v.parse().ok()).unwrap_or(100e-6_f64));
        ((4.0 * self.latency.load(Ordering::Relaxed) as f64 * 1e-9).max(prior), prior)
    }
}

/// A host stream open on the executor ([`Executor::stream`]).
pub struct Stream<'s, 'e> {
    /// Its workers start here, each in the run of the thread that starts it (`CoresScope::spawn`).
    scope: rerail_context::CoresScope<'e, 's>,
    state: Arc<State<'s>>,
}

/// A job submitted to a stream: [`Stream::wait`] gives its result.
pub struct Handle<R> {
    id: u64,
    slot: Slot<R>,
}

/// What a stream did: jobs run by the caller and by its workers, the workers started, and the most that ran at once.
#[derive(Clone, Debug, Default)]
pub struct StreamCounts {
    pub by_caller: usize,
    pub by_workers: usize,
    pub workers: usize,
    pub peak: usize,
    pub nested: usize,
    pub held_cores: usize,
    /// `held_cores` by cause, each start counted once, in this order: held by the machine's load (it would have
    /// started at the pool's threads, with the same others' jobs), by others' jobs on the cores (it would have
    /// started with none), and by the stream's own workers filling the pool's threads less the caller's.
    pub held_load: usize,
    pub held_others: usize,
    pub held_full: usize,
    /// The slowdown's mean at the load's holds.
    pub slowdown_mean: f64,
    /// At the others' holds: the jobs running on the cores by their form, summed over the holds (the stream's own
    /// left out), most first.
    pub held_by: Vec<(&'static str, usize)>,
    pub held_floor: usize,
    /// Of `held_floor`, the starts the prior floor alone would have let start: a floor raised by slow worker starts.
    pub held_latency: usize,
    /// Its workers' threads given to an older stream that waited for one (the module's note).
    pub gave: usize,
    /// The floor's mean at the starts it held, the queued estimate's mean there, and the worker start latency now,
    /// in seconds.
    pub floor_mean: f64,
    pub queued_mean: f64,
    pub latency: f64,
}

impl<'s> Stream<'s, '_> {
    /// Queues `job`, estimated at `estimate` seconds, and starts the workers the executor decides on.
    pub fn submit<R: Send + 's>(&self, estimate: f64, job: impl FnOnce() -> R + Send + 's) -> Handle<R> {
        self.submit_ranked(estimate, 0.0, job)
    }

    /// `submit`, claimed before every queued job of a lower `rank` (decision 0282: a stratum's longest chain of
    /// estimates to the program's end, so the critical path's jobs go first).
    pub fn submit_ranked<R: Send + 's>(&self, estimate: f64, rank: f64, job: impl FnOnce() -> R + Send + 's) -> Handle<R> {
        let st = &self.state;
        let id = st.next.fetch_add(1, Ordering::Relaxed);
        let slot: Slot<R> = Arc::new(Mutex::new(None));
        let to = Arc::clone(&slot);
        let job = Box::new(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).map_err(crate::exec::abort_over_budget);
            *to.lock().unwrap_or_else(|p| p.into_inner()) = Some(r);
        });
        let ticket = st.board.queue(Lane::Cpu, vec![Item { form: st.name, units: 0.0, estimate, host: estimate }]);
        st.queue.lock().unwrap_or_else(|p| p.into_inner()).push(Queued { id, estimate, rank, job, ticket, run: rerail_context::job_run() });
        match at_submit().then(|| st.claim(Some(id), true)).flatten() {
            Some(j) => st.run(j, true),
            None => self.start_workers(),
        }
        Handle { id, slot }
    }

    /// Starts workers while the queued estimate per worker is above the floor and the cores leave a thread: at most
    /// one per queued job. The count serving is this call's own, from its start: a worker that ends meanwhile (it
    /// found nothing to claim) is not started again, or the call would spin starting workers that end at once.
    fn start_workers(&self) {
        let st = &self.state;
        st.want.wanted.store(false, Ordering::Release);
        let (queued, jobs) = {
            let q = st.queue.lock().unwrap_or_else(|p| p.into_inner());
            (q.iter().map(|j| j.estimate).sum::<f64>(), q.len())
        };
        // The caller is one thread; others' jobs on the cores take theirs. A job started inside a stream's job runs on
        // that job's thread (`Unit::nested`): counted with the stream's, it held the workers to half the cores while
        // the pool's threads stood idle (6,223 starts held for the cores over the rules on `all`, 18 workers at most).
        let own = st.running.load(Ordering::Acquire);
        let others = st.board.with_units(Lane::Cpu, |u| u.running.saturating_sub(u.nested)).saturating_sub(own);
        let (pool, slowdown) = (threads(), cores_slowdown());
        let cores = (pool as f64 / slowdown).floor() as usize;
        let free = cores.saturating_sub(1 + others);
        let (floor, prior) = st.floor();
        for serving in (st.serving.load(Ordering::Acquire)..).take(jobs) {
            if serving >= free {
                st.held_cores.fetch_add(1, Ordering::Relaxed);
                if serving < pool.saturating_sub(1 + others) {
                    st.held_load.fetch_add(1, Ordering::Relaxed);
                    st.slowdown_ppm.fetch_add((slowdown * 1e6) as u64, Ordering::Relaxed);
                } else if serving + 1 < pool {
                    st.held_others.fetch_add(1, Ordering::Relaxed);
                    st.want.wanted.store(true, Ordering::Release);
                    let forms = st.board.with_units(Lane::Cpu, |u| u.forms.clone());
                    let mut by = st.held_by.lock().unwrap_or_else(|p| p.into_inner());
                    for (form, n) in forms {
                        let n = if form == st.name { n.saturating_sub(own) } else { n };
                        match by.iter_mut().find(|f| f.0 == form) {
                            Some(f) => f.1 += n,
                            None if n > 0 => by.push((form, n)),
                            None => {}
                        }
                    }
                } else {
                    st.held_full.fetch_add(1, Ordering::Relaxed);
                }
                return;
            }
            if queued / (serving + 1) as f64 <= floor {
                st.held_floor.fetch_add(1, Ordering::Relaxed);
                if queued / (serving + 1) as f64 > prior {
                    st.held_latency.fetch_add(1, Ordering::Relaxed);
                }
                st.floor_ns.fetch_add((floor * 1e9) as u64, Ordering::Relaxed);
                st.queued_ns.fetch_add((queued * 1e9) as u64, Ordering::Relaxed);
                return;
            }
            st.serving.fetch_add(1, Ordering::AcqRel);
            st.starting.fetch_add(1, Ordering::AcqRel);
            st.workers.fetch_add(1, Ordering::Relaxed);
            let state = Arc::clone(st);
            let started = Instant::now();
            self.scope.spawn(move |_| {
                state.starting.fetch_sub(1, Ordering::AcqRel);
                let ns = started.elapsed().as_nanos() as u64;
                let old = state.latency.load(Ordering::Relaxed);
                // A decaying minimum: a start that waited for a busy pool's thread measures the queue, not the cost
                // of a start, and raises it a sixteenth at most.
                state.latency.store(if old == 0 { ns } else { ns.min(old + old / 16) }, Ordering::Relaxed);
                // A worker started on a thread inside a stream job (a job's wait helped the pool and took it)
                // claims nothing: the job it would run nests under one that may hold what it needs.
                if IN_JOB.get() == 0 {
                    // Between two jobs, an older stream waiting for a thread takes this one (the module's note).
                    loop {
                        if state.streams.give(&state.want) {
                            state.gave.fetch_add(1, Ordering::Relaxed);
                            break;
                        }
                        let Some(j) = state.claim(None, false) else { break };
                        state.run(j, false);
                    }
                } else {
                    state.nested.fetch_add(1, Ordering::Relaxed);
                }
                state.serving.fetch_sub(1, Ordering::AcqRel);
            });
        }
    }

    /// Waits for `h`: runs it here if no worker claimed it, else helps the pool meanwhile.
    pub fn wait<R>(&self, h: Handle<R>) -> Result<R, String> {
        crate::exec::assert_no_uncommitted("a stream's wait");
        let st = &self.state;
        let mut nap = 20e-6f64;
        loop {
            let seen = self.ended();
            if let Some(r) = h.slot.lock().unwrap_or_else(|p| p.into_inner()).take() {
                return r.map_err(|e| {
                    let msg = e.downcast_ref::<&str>().copied().or_else(|| e.downcast_ref::<String>().map(String::as_str)).unwrap_or("unknown payload");
                    format!("host stream {}: a job panicked: {msg}", st.name)
                });
            }
            if let Some(j) = st.claim(Some(h.id), false) {
                st.run(j, true);
                nap = 20e-6;
                continue;
            }
            if on_pool() && help_once() {
                nap = 20e-6;
                continue;
            }
            self.pause(seen, nap);
            nap = (nap * 2.0).min(1e-3);
        }
    }

    /// How many of the stream's jobs have ended: read before a waiter looks for work, and given to [`Stream::pause`].
    pub fn ended(&self) -> u64 {
        *self.state.want.ended.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Sleeps until a job ends after `seen` was read ([`Stream::ended`]), a younger stream gives this one a thread,
    /// or `nap` seconds pass: a job that ended since is not slept through. Bounded, so work woken by something else
    /// (the pool's other jobs) is still found. Given a thread, it starts the workers it held back.
    pub fn pause(&self, seen: u64, nap: f64) {
        let want = &self.state.want;
        {
            let ended = want.ended.lock().unwrap_or_else(|p| p.into_inner());
            let _ = want.wake.wait_timeout_while(ended, std::time::Duration::from_secs_f64(nap), |n| *n == seen && !want.given.load(Ordering::Acquire));
        }
        if want.given.swap(false, Ordering::AcqRel) {
            self.start_workers();
        }
    }

    /// Whether `h`'s job ended (its result is waiting for [`Stream::wait`]).
    pub fn done<R>(&self, h: &Handle<R>) -> bool {
        h.slot.lock().unwrap_or_else(|p| p.into_inner()).is_some()
    }

    /// Runs one of the stream's queued jobs here, largest first, else one of the pool's: whether it ran one. For a
    /// caller that waits on more than one job and has other work between (`plan::issue`).
    ///
    /// The caller claims on its own frame even when it runs inside another stream's job (a file's evaluation inside a
    /// job of the corpus's stream): its stream's jobs wait for it when no worker starts (below the floor, the cores
    /// taken), and a caller that would not claim them waited for ever (decision 0730's items, on a loaded host). A
    /// thread inside one of this stream's own jobs, or helping inside another's wait, still claims none.
    pub fn help(&self) -> bool {
        if self.on_callers_frame() && let Some(j) = self.state.claim(None, false) {
            self.state.run(j, true);
            return true;
        }
        on_pool() && help_once()
    }

    /// Whether this thread is the stream's caller, on the frame that opened it (inside no job begun since).
    fn on_callers_frame(&self) -> bool {
        let (thread, depth) = self.state.caller;
        IN_JOB.get() == depth && std::thread::current().id() == thread
    }

    /// Whether `h`'s job is still queued: no one has claimed it.
    pub fn queued<R>(&self, h: &Handle<R>) -> bool {
        self.state.queue.lock().unwrap_or_else(|p| p.into_inner()).iter().any(|j| j.id == h.id)
    }

    /// The workers serving the stream now.
    pub fn serving(&self) -> usize {
        self.state.serving.load(Ordering::Acquire)
    }

    /// The help of a waiter that leaves the stream's jobs to its workers while one serves it (`plan::issue`'s strata
    /// loop, decision 0730 §8): with none serving, [`Stream::help`]; with a worker started that no thread has taken
    /// up, one of the pool's jobs on this thread when it is one of the pool's ([`help_once`]); else none.
    ///
    /// A worker started is a job in the pool's queue, on the starting thread's own deque when that is one of the
    /// pool's, and it serves the stream only once a thread takes it. Waiters that run none of the pool's jobs while
    /// any worker served held every thread of the pool, each its own stream's worker queued behind it: the partial
    /// runs' tests, run 6 at once over 3 threads, hung 2 to 3 runs in 10 (gdb: each thread in `retire_at`'s pause,
    /// inside a nested run's stratum loop). Helped here, the worker runs on the waiter's thread: inside a stream's job
    /// it claims nothing and ends, and the waiter, with none serving, runs the job itself.
    pub fn help_unless_served(&self) -> bool {
        if self.serving() == 0 {
            return self.help();
        }
        self.state.starting.load(Ordering::Acquire) > 0 && on_pool() && help_once()
    }

    pub fn counts(&self) -> StreamCounts {
        let st = &self.state;
        StreamCounts { by_caller: st.by_caller.load(Ordering::Relaxed), by_workers: st.by_workers.load(Ordering::Relaxed), workers: st.workers.load(Ordering::Relaxed), peak: st.peak.load(Ordering::Relaxed), nested: st.nested.load(Ordering::Relaxed), held_cores: st.held_cores.load(Ordering::Relaxed), held_load: st.held_load.load(Ordering::Relaxed), held_others: st.held_others.load(Ordering::Relaxed), held_full: st.held_full.load(Ordering::Relaxed), slowdown_mean: st.slowdown_ppm.load(Ordering::Relaxed) as f64 * 1e-6 / st.held_load.load(Ordering::Relaxed).max(1) as f64, held_by: { let mut by = st.held_by.lock().unwrap_or_else(|p| p.into_inner()).clone(); by.sort_by_key(|f| std::cmp::Reverse(f.1)); by }, held_floor: st.held_floor.load(Ordering::Relaxed), held_latency: st.held_latency.load(Ordering::Relaxed), gave: st.gave.load(Ordering::Relaxed), floor_mean: st.floor_ns.load(Ordering::Relaxed) as f64 * 1e-9 / st.held_floor.load(Ordering::Relaxed).max(1) as f64, queued_mean: st.queued_ns.load(Ordering::Relaxed) as f64 * 1e-9 / st.held_floor.load(Ordering::Relaxed).max(1) as f64, latency: st.latency.load(Ordering::Relaxed) as f64 * 1e-9 }
    }
}

impl Executor {
    /// Runs `f` with a host stream named `name` open (a scope: its jobs may borrow what outlives the call). Jobs still
    /// queued when `f` returns (its caller waited for none of them: an error left early) are dropped unrun.
    pub fn stream<'s, R>(&self, name: &'static str, f: impl FnOnce(&Stream<'s, '_>) -> R) -> R {
        rerail_context::cores_scope(|scope: &rerail_context::CoresScope<'_, 's>| {
            let streams = Arc::clone(&self.streams);
            let state = Arc::new(State {
                name,
                queue: Mutex::new(Vec::new()),
                serving: AtomicUsize::new(0),
                starting: AtomicUsize::new(0),
                latency: AtomicU64::new(0),
                board: self.board(),
                next: AtomicU64::new(0),
                by_caller: AtomicUsize::new(0),
                nested: AtomicUsize::new(0),
                held_cores: AtomicUsize::new(0),
                held_load: AtomicUsize::new(0),
                held_others: AtomicUsize::new(0),
                held_full: AtomicUsize::new(0),
                slowdown_ppm: AtomicU64::new(0),
                held_by: Mutex::new(Vec::new()),
                held_floor: AtomicUsize::new(0),
                held_latency: AtomicUsize::new(0),
                gave: AtomicUsize::new(0),
                floor_ns: AtomicU64::new(0),
                queued_ns: AtomicU64::new(0),
                by_workers: AtomicUsize::new(0),
                workers: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
                running: AtomicUsize::new(0),
                caller: (std::thread::current().id(), IN_JOB.get()),
                want: streams.open(),
                streams,
            });
            let stream = Stream { scope: *scope, state: Arc::clone(&state) };
            let r = f(&stream);
            // Unwaited jobs are not run: their workers find nothing left to claim.
            for j in std::mem::take(&mut *state.queue.lock().unwrap_or_else(|p| p.into_inner())) {
                state.board.unqueue(j.ticket);
            }
            state.streams.close(&state.want);
            r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_runs_every_job_and_gives_each_its_result() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let data: Vec<u64> = (0..64).collect();
        let sums = exec.stream("test", |s| {
            let hs: Vec<_> = data.chunks(8).map(|c| s.submit(1e-3, move || { std::thread::sleep(std::time::Duration::from_millis(2)); c.iter().sum::<u64>() })).collect();
            hs.into_iter().map(|h| s.wait(h).unwrap()).collect::<Vec<_>>()
        });
        assert_eq!(sums, data.chunks(8).map(|c| c.iter().sum::<u64>()).collect::<Vec<_>>());
    }

    /// Decision 0282: queued jobs are claimed highest rank first, then largest first: the caller's critical path
    /// before the larger jobs off it.
    #[test]
    fn jobs_are_claimed_by_rank_then_by_size() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let order = Mutex::new(Vec::new());
        exec.stream("ranked", |s| {
            // Below the floor: no worker starts, and the caller claims each in turn (`help`).
            let o = &order;
            let hs = vec![
                s.submit_ranked(2e-8, 1.0, move || o.lock().unwrap().push("off the path, large")),
                s.submit_ranked(1e-9, 3.0, move || o.lock().unwrap().push("on the path")),
                s.submit_ranked(1e-8, 1.0, move || o.lock().unwrap().push("off the path, small")),
                s.submit(5e-8, move || o.lock().unwrap().push("unranked")),
            ];
            while s.help() {}
            hs.into_iter().for_each(|h| s.wait(h).unwrap());
        });
        assert_eq!(*order.lock().unwrap(), ["on the path", "off the path, large", "off the path, small", "unranked"]);
    }

    #[test]
    fn jobs_below_the_floor_run_on_the_caller() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let counts = exec.stream("tiny", |s| {
            let hs: Vec<_> = (0..32).map(|i| s.submit(1e-7, move || i * 2)).collect();
            for (i, h) in hs.into_iter().enumerate() {
                assert_eq!(s.wait(h).unwrap(), i * 2);
            }
            s.counts()
        });
        assert_eq!((counts.by_caller, counts.by_workers), (32, 0), "{counts:?}");
    }

    #[test]
    fn a_younger_streams_worker_gives_its_thread_to_an_older_one_that_waits() {
        let streams = Streams::default();
        let (old, young) = (streams.open(), streams.open());
        // Nothing waits: the worker goes on claiming its own stream's jobs.
        assert!(!streams.give(&young));
        // The older stream held a start back for others' jobs: given a thread once, its waiter woken to start one.
        old.wanted.store(true, Ordering::Release);
        assert!(!streams.give(&old), "a stream gives no thread to itself or a younger one");
        assert!(streams.give(&young));
        assert!(old.given.load(Ordering::Acquire));
        assert!(!streams.give(&young), "once for each start held back");
        // A younger stream waiting takes nothing from an older one's worker.
        young.wanted.store(true, Ordering::Release);
        assert!(!streams.give(&old));
        streams.close(&old);
        streams.close(&young);
        assert!(streams.open.lock().unwrap().is_empty());
    }

    #[test]
    fn a_worker_inside_a_job_claims_nothing() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        exec.stream("nested", |s| {
            let h = s.submit(1.0, || IN_JOB.get());
            assert_eq!(s.wait(h).unwrap(), 1, "a job runs marked");
        });
        IN_JOB.set(1);
        let st = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let counts = st.stream("marked", |s| {
            let h = s.submit(1.0, || 7);
            let got = s.wait(h).unwrap();
            (got, s.counts())
        });
        IN_JOB.set(0);
        assert_eq!(counts.0, 7);
    }

    /// A stream opened inside another stream's job, its job below the floor (no worker starts): the caller's help
    /// runs it. It once claimed nothing there, and a caller that waited by helping (`plan::issue`'s board, for
    /// decision 0730's items) waited for ever.
    #[test]
    fn a_caller_inside_a_job_helps_its_own_streams_jobs() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        IN_JOB.set(1);
        let (ran, counts) = exec.stream("inner", |s| {
            let h = s.submit(1e-7, || 5);
            let mut tries = 0;
            while !s.done(&h) && tries < 1000 {
                s.help();
                tries += 1;
            }
            (s.done(&h).then(|| s.wait(h).unwrap()), s.counts())
        });
        IN_JOB.set(0);
        assert_eq!(ran, Some(5), "the caller's help ran its stream's job: {counts:?}");
        assert_eq!((counts.by_caller, counts.by_workers), (1, 0), "{counts:?}");
    }

    #[test]
    fn a_submit_starts_a_worker_per_job_and_not_again_for_one_that_ended() {
        // One job at a time, each far above the floor: a submit starts at most one worker for it. The workers end at
        // once (the job is quick, or the caller took it); started again for each that ended, a submit would spin until
        // every thread the cores leave happened to serve at once (the data-layer replay's livelock).
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
            let counts = exec.stream("one at a time", |s| {
                for i in 0..64u64 {
                    let h = s.submit(1.0, move || i);
                    assert_eq!(s.wait(h).unwrap(), i);
                }
                s.counts()
            });
            let _ = tx.send(counts);
        });
        let counts = rx.recv_timeout(std::time::Duration::from_secs(60)).expect("64 submits and waits end within a minute");
        assert!(counts.workers <= 64, "{counts:?}");
    }

    #[test]
    fn a_job_that_panics_is_an_error_to_its_waiter() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let got = exec.stream("panics", |s| {
            let h = s.submit(1.0, || -> u32 { panic!("a test job") });
            s.wait(h)
        });
        assert!(got.is_err());
    }

    /// Every other thread of the pool busy, a pool thread's stream starts a worker for its job (far above the floor):
    /// the worker waits in this thread's own deque, and no other thread takes it. A waiter that helps only while no
    /// worker serves (`help_unless_served`) runs it here; one that ran nothing while the worker was counted serving
    /// waited for ever (the partial runs' tests hung so, every pool thread in a strata loop's wait).
    #[test]
    fn a_waiter_runs_its_streams_worker_that_no_thread_took_up() {
        use std::sync::atomic::AtomicBool;
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        let others = threads().saturating_sub(1);
        let (busy, release) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        for _ in 0..others {
            let (busy, release) = (Arc::clone(&busy), Arc::clone(&release));
            rerail_context::cores_spawn(move || {
                busy.fetch_add(1, Ordering::AcqRel);
                while !release.load(Ordering::Acquire) {
                    std::thread::sleep(std::time::Duration::from_micros(200));
                }
            });
        }
        let t = Instant::now();
        while busy.load(Ordering::Acquire) < others && t.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let got = rerail_context::on_cores(|| {
            exec.stream("held", |s| {
                let h = s.submit(10.0, || 9);
                let t = Instant::now();
                while !s.done(&h) && t.elapsed().as_secs() < 10 {
                    if !s.help_unless_served() {
                        s.pause(s.ended(), 1e-3);
                    }
                }
                let (done, workers) = (s.done(&h), s.counts().workers);
                (done.then(|| s.wait(h).unwrap()), workers)
            })
        });
        release.store(true, Ordering::Release);
        assert_eq!(busy.load(Ordering::Acquire), others, "the pool's other threads were all busy");
        assert_eq!(got.0, Some(9), "the waiter ran its stream's job ({} workers started)", got.1);
        assert_eq!(got.1, 1, "a worker was started for the job, and taken up by the waiter's help");
    }

    /// A job still queued when the stream's caller returns (it left early, on an error) is dropped unrun: it leaves the
    /// lane's queue, and since it never started, the lane's count of running jobs is not lowered for it (from 0, an
    /// overflow) and it is no job the lane ran.
    #[test]
    fn a_job_dropped_unrun_leaves_the_queue_and_was_never_running() {
        let exec = Executor::with(vec![Arc::new(crate::exec::CpuBackend::default())]);
        exec.stream("dropped", |s| {
            // Below the floor: no worker starts, and the caller waits for nothing.
            let _ = s.submit(1e-9, || ());
        });
        let s = exec.score();
        let u = &s.units[Lane::Cpu.index()];
        assert_eq!((u.queued, u.running, u.jobs, u.failed), (0, 0, 0, 0));
    }
}
