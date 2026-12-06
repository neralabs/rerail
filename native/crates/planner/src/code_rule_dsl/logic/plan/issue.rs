//! Strata issued ahead of the strata loop (decision 0113): a scoreboard of what each stratum still waits for, ready
//! strata packed into components by their estimates, and components run as jobs on the executor's host stream,
//! each on its own strand (`Strand`: its own model, the run's scope, no SQL). The strata loop stays the program
//! order: it retires each stratum at its position, and a component's at its first member's.
//!
//! - **The scoreboard** (§1): per stratum, how many of the strata it reads (`deps`) have not retired, and its
//!   readers. A stratum the loop has passed retires, unless it waits on its device wave (then once its wave ran).
//! - **Components** (§2): ready strata in program order, with the strata that become ready through the
//!   component's own earlier members (a chain), until the estimate is `k` fixed costs (`RERAIL_STRATA_K`, 8; the
//!   fixed cost `RERAIL_STRATA_FIXED`, 136 µs: 2.8 s over 20,589 strata). One strand per component: one fork of the
//!   statistics, one prime of the scope. `RERAIL_STRATA_MERGE=off`: one stratum per component.
//! - **Issue** (§3): the components of one look-ahead are submitted to the host stream with their estimates; the
//!   executor decides how many run at once (none with one thread). Decision 0282: each with its rank, its members'
//!   longest chain of estimates to the program's end (`levels`), so the stream claims the critical path first. Their
//!   seed joins go out first as one batch (§3, step 6). `RERAIL_STRATA_PARALLEL=off`: components run on the loop's
//!   thread, at their retire.
//! - **What strata wait for** (decision 0730): the indexes and count tables a stratum reads that are built ahead of it
//!   (`Ahead`: decisions 0706, 0707, 0095 §5) are items of the scoreboard, each built once, as a job of the stream,
//!   beside every other: a component is submitted the moment the last item its members need is built, and a stratum
//!   the loop runs waits for its own. No level waits for another stratum's items.
//! - **Retire** (§4): in program order, on the loop's thread. A member that declined runs as it would have (its
//!   SQL), one after it on the loop's thread.

use rerail_blocks::vector::Vector;
use super::*;
use rerail_accel::stream::{Handle, Stream};
use std::time::Instant;

/// What a component's job gives back: its strand, how many members ran natively, and what stopped the next.
pub(super) type Out<'a> = (Strand<'a>, usize, Option<Result<(Option<String>, Option<String>)>>, Vec<super::MemberTime>, crate::content_store::atoms::Reserved, Parked<'a>);

/// Whether the components issued together share one device wave (decision 0123 §6). `RERAIL_LEVEL_WAVE=off` flushes
/// one a component, as before (a measurement aid).
fn level_wave() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LEVEL_WAVE").map_or(true, |v| v != "off"))
}

/// A component's members.
type Members = Vec<(crate::code_rule_dsl::logic::front::CompAt, Vec<RuleKey>)>;

/// What a component's job leaves waiting on the run's wave (decision 0123 §6): its members still waiting on their
/// device wave, the launches they queued on the job's thread, and its members' rules (to resume them).
pub(super) struct Parked<'a> {
    waiting: Vec<(usize, super::Paused<super::Run<'a, 'static>>)>,
    queued: super::super::lanes::wave::Queued,
    data: Members,
    /// When its job planned and built what its members wait for (decision 0730).
    prepared: (Instant, Instant),
    /// Each member's (its index in the board's strata) thread CPU planning and building its items there.
    prep_cpu: Vec<(usize, f64)>,
}

// SAFETY: as its strand (`Strand`): the drivers are the strand's state, made on the job's thread and resumed on one
// thread at a time, only after the job that made them ended; the kernels hold shared, immutable buffers.
unsafe impl Send for Parked<'_> {}

/// A component whose members wait on the run's wave: its job ended, it is not absorbed yet.
struct Waiting<'a> {
    /// Its waiting members' launches (their outputs go to the job that resumes them).
    tickets: Vector<u64>,
    strand: Strand<'a>,
    n: usize,
    stop: Option<Result<(Option<String>, Option<String>)>>,
    times: Vec<super::MemberTime>,
    reserved: crate::content_store::atoms::Reserved,
    inline: bool,
    waiting: Vec<(usize, super::Paused<super::Run<'a, 'static>>)>,
    data: Members,
}

// SAFETY: as `Parked`'s: a waiting component is resumed by one job at a time, after the one that parked it ended.
unsafe impl Send for Waiting<'_> {}

#[allow(clippy::large_enum_variant)]
enum State<'a> {
    Job(Handle<Out<'a>>),
    Inline(Strand<'a>, Members),
    /// Waiting on the run's wave (`flush_group`).
    Parked(Box<Waiting<'a>>),
    Done(usize, Option<Result<(Option<String>, Option<String>)>>),
}

struct Component<'a> {
    members: Vector<usize>,
    own: crate::code_rule_dsl::logic::front::Components,
    digests: Vector<u64>,
    estimate: f64,
    /// Decision 0282: the longest chain of estimates from its members to the program's end (`Board::level`).
    rank: f64,
    state: State<'a>,
    /// The `issue` that made it: the components issued together share one device wave (decision 0123 §6).
    group: usize,
    /// What its members wait for (decision 0730), each with its member: planned and built in its job before they run.
    prep: Vec<(usize, Prep)>,
    /// When `Some`, this component executes a discovered multi-stratum `FusedCone` on its strand worker thread.
    cone: Option<rerail_exec::cones::FusedCone>,
}

/// Decision 0730: what a stratum waits for, planned and built where it runs, the inputs of its planning
/// (`ahead_items`): the relations it reads that the run holds, its count reads, its seed joins' specs, and the device.
pub(super) struct Prep {
    reads: BTreeSet<String>,
    wants: BTreeSet<(String, Vector<usize>)>,
    specs: Vec<super::PlanJoin>,
    device: bool,
}

impl Prep {
    pub(super) fn new(reads: BTreeSet<String>, wants: BTreeSet<(String, Vector<usize>)>, specs: Vec<super::PlanJoin>, device: bool) -> Self {
        Prep { reads, wants, specs, device }
    }
}

/// Decision 0730: each item strata wait for (an index, a count table: `Ahead::key`), built once in the run, by the
/// first stratum that needs it, in that stratum's own job, beside the others' on the cores; a stratum that needs one
/// another is building waits for that build, running the pool's jobs meanwhile. No stratum waits on the loop's thread
/// for an item: planned on the job's scope (no SQL), built there, then its members run.
#[derive(Default)]
pub(super) struct Built {
    cells: std::sync::Mutex<HashMap<String, Arc<std::sync::OnceLock<std::result::Result<(), String>>>>>,
    /// Items built, and those a stratum found built or building for another.
    counts: [std::sync::atomic::AtomicUsize; 2],
}

/// An item's build, taken by the one thread that runs it.
type Build = std::sync::Mutex<Option<Box<dyn FnOnce() -> std::result::Result<usize, String> + Send>>>;

impl Built {
    /// Plans `prep`'s items on `db` (the connection's scope alone) and builds those no stratum claimed yet, beside each
    /// other on the cores (`cores_map`); then waits for the others' builds. Their errors are the stratum's.
    fn ensure(&self, db: &crate::code_rule_dsl::facts::vtab::Db<'_>, prep: Prep) -> std::result::Result<(), String> {
        let specs: Vec<&super::PlanJoin> = prep.specs.iter().collect();
        let device = prep.device && !specs.is_empty();
        let items = super::super::native::component::ahead_items(db, &prep.reads, &prep.wants, &specs, device).map_err(|e| e.to_string())?;
        if items.is_empty() {
            return Ok(());
        }
        let mut mine: Vec<(Arc<std::sync::OnceLock<std::result::Result<(), String>>>, Build)> = Vec::new();
        let mut theirs = Vec::new();
        {
            let mut cells = self.cells.lock().unwrap_or_else(|p| p.into_inner());
            for item in items {
                match cells.get(&item.key) {
                    Some(c) => theirs.push(Arc::clone(c)),
                    None => {
                        let c = Arc::new(std::sync::OnceLock::new());
                        cells.insert(item.key, Arc::clone(&c));
                        mine.push((c, std::sync::Mutex::new(Some(item.build))));
                    }
                }
            }
        }
        self.counts[0].fetch_add(mine.len(), std::sync::atomic::Ordering::Relaxed);
        self.counts[1].fetch_add(theirs.len(), std::sync::atomic::Ordering::Relaxed);
        rerail_context::cores_map(mine.len(), 1, 0, |r| {
            for (cell, build) in &mine[r] {
                let b = build.lock().unwrap_or_else(|p| p.into_inner()).take().expect("an item is built once");
                // Set whatever the build does: a stratum waiting for it must not wait for ever.
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(b)).unwrap_or_else(|_| Err("an item's build panicked".to_owned()));
                let _ = cell.set(got.map(drop));
            }
        });
        if !theirs.iter().all(|c| c.get().is_some()) {
            rerail_accel::exec::help_until_as("an item another stratum builds (decision 0730)", || theirs.iter().all(|c| c.get().is_some()).then_some(()));
        }
        mine.iter().map(|(c, _)| c).chain(&theirs).try_for_each(|c| c.get().cloned().unwrap_or(Ok(())))
    }
}

/// What a stratum the loop reaches gets from its component.
pub(super) enum Got {
    /// Not issued: the loop runs it.
    Not,
    Ran,
    Declined(Option<String>, Option<String>),
    /// The loop runs it after all (its component stopped before it, or it read SQL).
    Here,
}

/// The counts the explain output shows (§5).
#[derive(Default, Debug)]
pub(super) struct Counts {
    pub components: usize,
    pub members: usize,
    pub largest: usize,
    pub ran: usize,
    pub here: usize,
    /// Atoms the components made, published at their retire.
    pub atoms: usize,
}

pub(super) struct Board<'a> {
    pending: Vector<u32>,
    readers: Vec<Vector<usize>>,
    retired: Vec<bool>,
    ready: BTreeSet<usize>,
    /// Strata below it were looked at for retiring; those then waiting on their wave are `held`.
    to: usize,
    held: Vector<usize>,
    member_of: Vec<Option<usize>>,
    comps: Vec<Component<'a>>,
    /// The components submitted whose jobs are not collected yet.
    flying: Vector<usize>,
    /// The strata whose components' jobs ended and ran them, since the loop last took them (`take_finished`): their
    /// reads are done, so a relation whose every reader is among them is released now, not when the loop reaches its
    /// last reader.
    finished: Vector<usize>,
    in_flight: usize,
    k: f64,
    fixed: f64,
    pub parallel: bool,
    pub counts: Counts,
    /// How many `issue`s made components (`Component::group`).
    groups: usize,
    /// Each stratum's producers (`deps`), for the trace.
    from: Vec<Vector<usize>>,
    /// Decision 0282: each stratum's bottom level, its estimate and the longest chain of its readers' to the
    /// program's end; made at the first `issue` (`levels`).
    level: Vector<f64>,
    /// `RERAIL_STRATA_TRACE`: the run's start, the stratum the loop is at (since when, and whether its component
    /// ran it), and each stratum's start, end and where it ran (0 the loop's thread, 1 a job, 2 a component run at
    /// its retire).
    trace: Option<Trace>,
    /// The strata below it had their inputs bound (`load_through`).
    loaded: usize,
    /// Of those, the ones whose load refused (kept strata, decision 0113's sessions): asked again when issued.
    refused: BTreeSet<usize>,
    /// Decision 0730: what each stratum waits for, staged when its level begins (`stage`) until its component takes
    /// it (`issue`) or the loop runs it (`prepare_here`); and the run's items, each built once.
    prep: Vec<Option<Prep>>,
    built: Arc<Built>,
    /// The issued strata's seed joins, each batch a job of the stream (`wave_job`), until it ends: its error the run's.
    waves: Vec<Handle<std::result::Result<usize, String>>>,
    /// Discovered multi-stratum fused cones (`RERAIL_CONE_EXEC=on`), scheduled as parallel component jobs on `Board`
    /// once all their external producers retire.
    cones: Vec<rerail_exec::cones::FusedCone>,
    /// Stratum index -> cone index (if this stratum belongs to a discovered cone).
    cone_of: Vec<Option<usize>>,
    /// External producer stratum -> cones that depend on it (distinct cone indices).
    cone_readers: Vec<Vec<usize>>,
    /// Number of unretired external producers remaining for each cone.
    cone_pending: Vec<u32>,
    /// Cones whose external producers have all retired and are ready to be issued as parallel jobs.
    cone_ready: BTreeSet<usize>,
    /// Whether cone `ci` has already been issued (or attempted) on `Board`.
    cone_issued: Vec<bool>,
}

struct Trace {
    t0: Instant,
    /// `t0` on the system clock: the runs' trace rows show which runs overlapped.
    wall0: std::time::SystemTime,
    at: Option<(usize, Instant)>,
    by_component: bool,
    rows: Vec<Option<(f64, f64, u8)>>,
    /// When each stratum's component was submitted to the stream (`RERAIL_STRATA_TRACE`'s last column), or -1.
    submitted: Vector<f64>,
    /// Each stratum run in a component's job: its running segments' wall, own CPU and helped CPU (`MemberTime`).
    segs: Vec<[f64; 3 + super::PHASES]>,
    /// When each stratum became ready (its last producer retired; 0 for one ready at the start) and when its component
    /// was made (`issue`), or -1.
    ready_at: Vector<f64>,
    issued_at: Vector<f64>,
    /// When each stratum's component's job planned and built what its members wait for (decision 0730), or -1.
    prepared: Vec<(f64, f64)>,
    /// Each stratum's thread CPU outside its running segments (`segs`), where it was spent: its seed joins planned
    /// by the loop at its issue, its items planned and built ahead (decision 0730, in its component's job or by the
    /// loop), and the loop thread's at its position (`at_loop`: its check, its run there, its retire). With `segs`' own
    /// CPU, a stratum's whole.
    cpu: Vec<[f64; 3]>,
    /// Of the loop thread's at its position, each part's (`PHASES`).
    loop_phases: Vec<[f64; super::PHASES]>,
    /// The stream's counts at the run's end (`drain`).
    stream: Option<rerail_accel::stream::StreamCounts>,
    /// Why a stratum ran on the loop's thread, if it was looked at.
    why: std::cell::RefCell<Vec<&'static str>>,
    /// The loop thread's seconds by what it did (`SPENT`), for the trace's `loop` lines.
    spent: std::cell::RefCell<[f64; 12]>,
    /// Each of those intervals: its `SPENT` index, start and end since the run's start (kept where
    /// `RERAIL_STRATA_TRACE` is set: `log`).
    intervals: std::cell::RefCell<Vec<(u8, f64, f64)>>,
    log: bool,
}

const SPENT: [&str; 12] = ["issue: pack", "issue: statistics", "issue: offer", "issue: submit", "collect", "help", "pause", "retire: wait or run", "issue: seed specs", "issue: item plans", "issue: joins wave", "collect: a group's wave flushed"];

fn env_f(name: &str, or: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// Decision 0730: a batch of seed joins (`prefetch_joins`) sent off the loop's thread, from the connection's scope
/// alone (no SQL: `Db::detached`). The job holds the connection's data while it reads it.
fn wave_job(db: &crate::code_rule_dsl::facts::vtab::Db<'_>, specs: Vec<super::PlanJoin>) -> impl FnOnce() -> std::result::Result<usize, String> + Send + 'static {
    /// The scope and the data it reads, kept together (`Strand`'s last field, as there).
    struct Scope(crate::code_rule_dsl::facts::vtab::Db<'static>, Arc<crate::code_rule_dsl::facts::vtab::ConnData>);
    // SAFETY: a detached `Db` holds no connection (its SQL is an error); the data it reads is `Send + Sync`, kept
    // alive by the `Arc` beside it.
    unsafe impl Send for Scope {}
    // SAFETY: the scope is used only while `keep` lives: both are moved into the job, together.
    let (db, keep) = unsafe { db.detached() };
    let scope = Scope(db, keep);
    move || {
        let scope = scope;
        let _wave = super::super::profile::span(|| "device wave (joins, issued components)".into());
        let sent = super::super::native::component::prefetch_joins(&scope.0, &specs).map_err(|e| e.to_string())?;
        if sent > 0 {
            super::super::profile::decision("level joins (decision 0100 §5)", || format!("{sent} of {} seed joins sent as one batch, by a job of the stream", specs.len()));
        }
        Ok(sent)
    }
}

/// The loop's thread helping the stream while it waits: only while no worker serves it. The loop's thread retires
/// what ends and issues what that makes ready; a job it ran held both until the job ended (9.5 s of the rules over
/// `all`'s critical paths, of 38.9 s). With workers serving, it sleeps until a job ends (`Stream::pause`).
/// A worker started but not yet taken up by any thread does not serve yet: the loop's thread, one of the pool's, runs
/// the pool's jobs then (`Stream::help_unless_served`), or with every pool thread in such a wait none took it up.
fn loop_help(stream: &Stream<'_, '_>) -> bool {
    stream.help_unless_served()
}

/// Whether strata are issued ahead at all (`RERAIL_STRANDS=off`: the serial loop).
pub(super) fn on() -> bool {
    !matches!(std::env::var("RERAIL_STRANDS").as_deref(), Ok("off"))
}

impl<'a> Board<'a> {
    pub(super) fn new(sccs: &crate::code_rule_dsl::logic::front::Components, deps: &super::super::front::Edges) -> Self {
        let of: HashMap<&str, usize> = sccs.iter().enumerate().flat_map(|(j, scc)| scc.iter().map(move |r| (r, j))).collect();
        let mut pending = rerail_blocks::vector![0u32; sccs.len()];
        let mut readers = vec![Vector::new(); sccs.len()];
        let mut producers: Vec<Vector<usize>> = Vec::with_capacity(sccs.len());
        for (j, scc) in sccs.iter().enumerate() {
            let from: BTreeSet<usize> = scc.iter().flat_map(|r| deps.get(r).into_iter().flatten()).filter_map(|(d, _)| of.get(d.as_str()).copied()).filter(|&p| p != j).collect();
            pending[j] = from.len() as u32;
            for &p in &from {
                readers[p].push(j);
            }
            producers.push(from.into_iter().collect());
        }
        let ready = (0..sccs.len()).filter(|&j| pending[j] == 0).collect();
        let ready_at: Vector<f64> = (0..sccs.len()).map(|j| if pending[j] == 0 { 0.0 } else { -1.0 }).collect();
        let merge = !matches!(std::env::var("RERAIL_STRATA_MERGE").as_deref(), Ok("off"));
        Board {
            pending,
            readers,
            retired: vec![false; sccs.len()],
            ready,
            to: 0,
            held: rerail_blocks::vector::Vector::new(),
            member_of: vec![None; sccs.len()],
            comps: Vec::new(),
            flying: rerail_blocks::vector::Vector::new(),
            finished: rerail_blocks::vector::Vector::new(),
            in_flight: 0,
            k: if merge { env_f("RERAIL_STRATA_K", 8.0) } else { 0.0 },
            fixed: env_f("RERAIL_STRATA_FIXED", 136e-6),
            parallel: !matches!(std::env::var("RERAIL_STRATA_PARALLEL").as_deref(), Ok("off")),
            counts: Counts::default(),
            groups: 0,
            from: producers,
            level: rerail_blocks::vector::Vector::new(),
            // Always kept (a few words a stratum): the run's measured critical path reads it (decision 0208), and
            // `RERAIL_STRATA_TRACE` writes it.
            trace: Some(Trace { t0: Instant::now(), wall0: std::time::SystemTime::now(), at: None, by_component: false, rows: vec![None; sccs.len()], submitted: rerail_blocks::vector![-1.0; sccs.len()], segs: vec![[-1.0; 3 + super::PHASES]; sccs.len()], ready_at, issued_at: rerail_blocks::vector![-1.0; sccs.len()], prepared: vec![(-1.0, -1.0); sccs.len()], cpu: vec![[0.0; 3]; sccs.len()], loop_phases: vec![[0.0; super::PHASES]; sccs.len()], stream: None, why: std::cell::RefCell::new(vec![""; sccs.len()]), spent: Default::default(), intervals: Default::default(), log: std::env::var_os("RERAIL_STRATA_TRACE").is_some() }),
            loaded: 0,
            refused: BTreeSet::new(),
            prep: (0..sccs.len()).map(|_| None).collect(),
            built: Arc::default(),
            waves: Vec::new(),
            cones: Vec::new(),
            cone_of: vec![None; sccs.len()],
            cone_readers: vec![Vec::new(); sccs.len()],
            cone_pending: Vec::new(),
            cone_ready: BTreeSet::new(),
            cone_issued: Vec::new(),
        }
    }

    /// Registers discovered fused cones so `Board` schedules each cone as a single parallel component job as soon as
    /// all of its external producers retire, while suppressing individual issuing of its member strata.
    pub(super) fn set_cones(&mut self, cones: Vec<rerail_exec::cones::FusedCone>) {
        let n = self.cone_of.len();
        self.cones = cones;
        self.cone_of = vec![None; n];
        self.cone_readers = vec![Vec::new(); n];
        self.cone_pending = vec![0; self.cones.len()];
        self.cone_ready.clear();
        self.cone_issued = vec![false; self.cones.len()];
        for (ci, cone) in self.cones.iter().enumerate() {
            for &m in &cone.strata {
                self.cone_of[m] = Some(ci);
                self.ready.remove(&m);
            }
        }
        for (ci, cone) in self.cones.iter().enumerate() {
            let mut ext: BTreeSet<usize> = BTreeSet::new();
            for &m in &cone.strata {
                for &p in &self.from[m] {
                    if self.cone_of[p] != Some(ci) && !self.retired[p] {
                        ext.insert(p);
                    }
                }
            }
            self.cone_pending[ci] = ext.len() as u32;
            for p in ext {
                self.cone_readers[p].push(ci);
            }
            if self.cone_pending[ci] == 0 {
                self.cone_ready.insert(ci);
            }
        }
    }

    pub(super) fn is_issued(&self, at: usize) -> bool {
        self.member_of[at].is_some()
    }

    /// Each stratum's start and end, in seconds since the run's, and where it ran (0 the loop's thread, 1 a job, 2 a
    /// component run at its retire); `None` where it did not run.
    pub(super) fn timeline(&self) -> Vec<Option<(f64, f64, u8)>> {
        self.trace.as_ref().map(|t| t.rows.clone()).unwrap_or_default()
    }

    /// The loop is done with the stratum it was at, before it waits for anything (answers, a device wave): the
    /// stratum ends now, and the wait is the gap before the next one.
    pub(super) fn close(&mut self) {
        let Some(t) = self.trace.as_mut() else { return };
        if let Some((p, since)) = t.at
            && !t.by_component
            && t.rows[p].is_none()
        {
            t.rows[p] = Some(((since - t.t0).as_secs_f64(), (Instant::now() - t.t0).as_secs_f64(), 0));
        }
    }

    /// The loop reaches `at` (`len`: it ended): the stratum before, if the loop's thread ran it, is traced.
    pub(super) fn mark(&mut self, at: usize) {
        let Some(t) = self.trace.as_mut() else { return };
        let now = Instant::now();
        if let Some((p, since)) = t.at.take()
            && !std::mem::take(&mut t.by_component)
            && t.rows[p].is_none()
        {
            t.rows[p] = Some(((since - t.t0).as_secs_f64(), (now - t.t0).as_secs_f64(), 0));
        }
        if at < t.rows.len() {
            t.at = Some((at, now));
        }
    }

    /// Appends the run's trace to `RERAIL_STRATA_TRACE`: per stratum its level, start, end, where it ran, its
    /// component, its producers, its name, why it ran on the loop's thread, and when its component was submitted.
    pub(super) fn dump(&self, level_of: &[usize], sccs: &crate::code_rule_dsl::logic::front::Components) {
        use std::io::Write as _;
        let Some(t) = &self.trace else { return };
        let Some(path) = std::env::var_os("RERAIL_STRATA_TRACE") else { return };
        let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) else { return };
        let unix = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        let mut out = format!("run\t{}\t{:.6}\t{:.6}\n", sccs.len(), unix(t.wall0), unix(std::time::SystemTime::now()));
        for (j, row) in t.rows.iter().enumerate() {
            let (a, b, w) = row.unwrap_or((-1.0, -1.0, 9));
            let comp = self.member_of[j].map_or(-1, |c| c as i64);
            let from: Vec<String> = self.from[j].iter().map(usize::to_string).collect();
            let why = t.why.borrow()[j];
            let why = if why.is_empty() && comp < 0 { "not offered" } else { why };
            out.push_str(&format!("s\t{j}\t{}\t{a:.7}\t{b:.7}\t{w}\t{comp}\t{}\t{}\t{why}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{}\t{}\n", level_of[j], from.join(","), sccs[j].first().unwrap_or(""), t.submitted[j], t.segs[j][0], t.segs[j][1], t.segs[j][2], t.ready_at[j], t.issued_at[j], t.prepared[j].0, t.prepared[j].1, t.cpu[j][0], t.cpu[j][1], t.cpu[j][2],
                t.segs[j][3..].iter().map(|x| format!("{:.7}", x.max(0.0))).collect::<Vec<_>>().join(","), t.loop_phases[j].iter().map(|x| format!("{x:.7}")).collect::<Vec<_>>().join(",")));
        }
        if let Some(c) = &t.stream {
            out.push_str(&format!("stream\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.7}\t{:.7}\t{:.7}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\n", c.by_caller, c.by_workers, c.workers, c.peak, c.nested, c.held_cores, c.held_floor, c.floor_mean, c.queued_mean, c.latency, c.held_others, c.held_load, c.held_full, c.slowdown_mean, c.held_latency, c.held_by.iter().map(|(f, n)| format!("{f}:{n}")).collect::<Vec<_>>().join(","), c.gave));
        }
        for &(k, a, b) in t.intervals.borrow().iter() {
            out.push_str(&format!("l\t{k}\t{a:.7}\t{b:.7}\n"));
        }
        for (k, s) in t.spent.borrow().iter().enumerate() {
            out.push_str(&format!("loop\t{}\t{s:.7}\n", SPENT[k]));
        }
        let _ = f.write_all(out.as_bytes());
    }

    /// Adds the time since `t` to the loop thread's `k`th count (`SPENT`), and returns now.
    fn spend(&self, k: usize, t: Instant) -> Instant {
        let now = Instant::now();
        if let Some(tr) = &self.trace {
            tr.spent.borrow_mut()[k] += (now - t).as_secs_f64();
            if tr.log {
                tr.intervals.borrow_mut().push((k as u8, (t - tr.t0).as_secs_f64(), (now - tr.t0).as_secs_f64()));
            }
        }
        now
    }

    fn retire(&mut self, p: usize) {
        if std::mem::replace(&mut self.retired[p], true) {
            return;
        }
        for k in 0..self.readers[p].len() {
            let r = self.readers[p][k];
            self.pending[r] -= 1;
            if self.pending[r] == 0 && let Some(t) = self.trace.as_mut() {
                t.ready_at[r] = (Instant::now() - t.t0).as_secs_f64();
            }
            if self.pending[r] == 0 && self.member_of[r].is_none() && self.cone_of[r].is_none() {
                self.ready.insert(r);
            }
        }
        for &ci in &self.cone_readers[p] {
            self.cone_pending[ci] = self.cone_pending[ci].saturating_sub(1);
            if self.cone_pending[ci] == 0 && !self.cone_issued[ci] {
                self.cone_ready.insert(ci);
            }
        }
    }

    /// The loop is at `at`: the strata before it retire, but those waiting on their device wave.
    pub(super) fn advance(&mut self, at: usize, waiting: &[usize]) {
        let held = std::mem::take(&mut self.held);
        for p in held.into_iter().chain(self.to..at) {
            if waiting.contains(&p) { self.held.push(p) } else { self.retire(p) }
        }
        self.to = self.to.max(at);
        self.mark(at);
    }

    pub(super) fn is_issued(&self, at: usize) -> bool {
        self.member_of.get(at).is_some_and(Option::is_some)
    }

    /// Decision 0282: each stratum's bottom level, as list scheduling ranks a task: its estimate, and the most of its
    /// readers'. A stratum on the run's critical path has the highest of those ready with it, so it is issued, and
    /// claimed by the stream, before larger strata off the path (the stream claimed the largest first, and the issue
    /// took program order).
    /// `RERAIL_STRATA_RANK=off` (a measurement aid): every stratum ranks 0, and the stream claims the largest first.
    fn levels(&self, run: &Run<'a, '_>, rules_of: &dyn Fn(usize) -> Vec<RuleKey>) -> Vector<f64> {
        let mut level = rerail_blocks::vector![0.0f64; self.readers.len()];
        if matches!(std::env::var("RERAIL_STRATA_RANK").as_deref(), Ok("off")) {
            return level;
        }
        for j in (0..level.len()).rev() {
            // Readers come later in program order; one that does not is in a cycle the strata already broke.
            let below = self.readers[j].iter().filter(|&&r| r > j).map(|&r| level[r]).fold(0.0, f64::max);
            level[j] = self.estimate(run, &rules_of(j)) + below;
        }
        level
    }

    /// A stratum's estimate: the fixed cost and its rules' reads' rows.
    fn estimate(&self, run: &Run<'a, '_>, rules: &[RuleKey]) -> f64 {
        // Summed in the order the reads come, one sum over every rule's (as the tree's reading summed them).
        let rows: f64 = rules.iter().flat_map(|&r| {
            let (v, rule) = run.versions.rule_at(r);
            rule.body().filter_map(|l| l.atom()).map(move |a| run.model.stats.card.get(v.rel_name(a.rel())).copied().unwrap_or(1.0))
        }).sum();
        self.fixed + rows * 20e-9
    }

    /// Issues the components of the strata ready from `at` on (§2, §3): `at` too, which then retires at once. `rules_of` gives a stratum's rules as the loop
    /// orders them; `load` binds a stratum's inputs early (before its first reader, as the loop would), or says it
    /// is not issued (`false`: under kept strata, one that may be clean, decision 0113's sessions).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn issue<'s>(
        &mut self,
        at: usize,
        run: &mut Run<'a, '_>,
        sccs: &std::sync::Arc<crate::code_rule_dsl::logic::front::Components>,
        rules_of: &dyn Fn(usize) -> Vec<RuleKey>,
        wants_of: &[BTreeSet<(String, Vector<usize>)>],
        reads_of: &[BTreeSet<String>],
        waved: &mut [bool],
        load: &mut dyn FnMut(usize, &Run<'a, '_>) -> Result<bool>,
        stream: &Stream<'s, '_>,
        ambient: &'s Ambient,
    ) -> Result<()>
    where
        'a: 's,
    {
        const IN_FLIGHT: usize = 256;
        const MEMBERS: usize = 64;
        if self.level.is_empty() {
            self.level = self.levels(run, rules_of);
        }
        if self.in_flight >= IN_FLIGHT || (self.ready.range(at..).next().is_none() && self.cone_ready.is_empty()) {
            return Ok(());
        }
        let mut t = Instant::now();
        let mut issued: Vector<usize> = rerail_blocks::vector::Vector::new();

        // Issue ready multi-stratum fused cones first (ordered by exit rank, prioritizing any cone exiting at `at`).
        if !self.cone_ready.is_empty() && self.in_flight < IN_FLIGHT {
            let mut cone_order: Vec<usize> = self.cone_ready.iter().copied().collect();
            cone_order.sort_by(|&a, &b| {
                let ea = *self.cones[a].strata.last().unwrap_or(&0);
                let eb = *self.cones[b].strata.last().unwrap_or(&0);
                (eb == at)
                    .cmp(&(ea == at))
                    .then(self.level[eb].total_cmp(&self.level[ea]))
                    .then(ea.cmp(&eb))
            });
            for ci in cone_order {
                if self.in_flight >= IN_FLIGHT {
                    break;
                }
                self.cone_ready.remove(&ci);
                if self.cone_issued[ci] {
                    continue;
                }
                let cone = self.cones[ci].clone();
                let Some(&exit_at) = cone.strata.last() else { continue };
                if exit_at < at {
                    continue;
                }
                let mut reads = BTreeSet::new();
                let mut held = BTreeSet::new();
                let mut ok = true;
                for &m in &cone.strata {
                    if !self.load_through(m, run, load)? {
                        ok = false;
                        break;
                    }
                    match run.strand_reads_with(&sccs[m], &rules_of(m), &held) {
                        Ok(r) => {
                            reads.extend(r);
                            held.extend(sccs[m].iter().map(str::to_owned));
                        }
                        Err(_) => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                let members: Vector<usize> = cone.strata.iter().copied().collect();
                let rules: Vec<Vec<RuleKey>> = members.iter().map(|&m| rules_of(m)).collect();
                let digests: Vector<u64> = rules.iter().flatten().map(|&r| run.versions.at(r).observed_key()).collect();
                let Ok(strand) = run.strand(&reads, &digests, &[]) else {
                    continue;
                };
                self.cone_issued[ci] = true;
                let c = self.comps.len();
                for &m in &members {
                    self.member_of[m] = Some(c);
                }
                if let Some(t) = self.trace.as_mut() {
                    let now = (Instant::now() - t.t0).as_secs_f64();
                    members.iter().for_each(|&m| t.issued_at[m] = now);
                }
                self.in_flight += members.len();
                self.counts.components += 1;
                self.counts.members += members.len();
                self.counts.largest = self.counts.largest.max(members.len());
                let est: f64 = members.iter().map(|&m| self.estimate(run, &rules_of(m))).sum();
                let rank = members.iter().map(|&m| self.level[m]).fold(0.0, f64::max);
                let data: Members = members.iter().map(|&m| crate::code_rule_dsl::logic::front::CompAt::of(sccs, m)).zip(rules).collect();
                issued.push(c);
                self.comps.push(Component {
                    members,
                    own: crate::code_rule_dsl::logic::front::Components::of_names([held.iter().map(String::as_str)]),
                    digests,
                    estimate: est,
                    rank,
                    state: State::Inline(strand, data),
                    group: self.groups,
                    prep: Vec::new(),
                    cone: Some(cone),
                });
            }
        }
        // Decision 0282: the ready strata are issued by rank, the stratum at `at` first, so the members in flight are
        // the ones the run's end waits on longest; in program order, the cap filled with strata off the path.
        let mut order: Vector<usize> = self.ready.range(at..).copied().collect();
        order.sort_by(|&a, &b| (b == at).cmp(&(a == at)).then(self.level[b].total_cmp(&self.level[a])).then(a.cmp(&b)));
        let mut order = order.into_iter();
        while self.in_flight < IN_FLIGHT {
            let Some(j) = order.by_ref().find(|j| self.ready.contains(j)) else { break };
            self.ready.remove(&j);
            let none = BTreeSet::new();
            let Some(first) = self.eligible(j, run, sccs, rules_of, load, &none)? else { continue };
            let mut members = rerail_blocks::vector![j];
            let mut held: BTreeSet<String> = sccs[j].names();
            let mut reads = first;
            let mut est = self.estimate(run, &rules_of(j));
            let mut local: HashMap<usize, u32> = HashMap::new();
            let mut chain: BTreeSet<usize> = BTreeSet::new();
            let grow = |m: usize, local: &mut HashMap<usize, u32>, chain: &mut BTreeSet<usize>, this: &Self| {
                for &r in &this.readers[m] {
                    let n = local.entry(r).or_default();
                    *n += 1;
                    if *n == this.pending[r] && this.member_of[r].is_none() && r > at {
                        chain.insert(r);
                    }
                }
            };
            grow(j, &mut local, &mut chain, self);
            while est < self.k * self.fixed && members.len() < MEMBERS {
                let next_ready = self.ready.range(at..).next().copied();
                let next = match (chain.first().copied(), next_ready) {
                    (Some(c), Some(r)) => c.min(r),
                    (Some(c), None) => c,
                    (None, Some(r)) => r,
                    (None, None) => break,
                };
                chain.remove(&next);
                self.ready.remove(&next);
                let Some(more) = self.eligible(next, run, sccs, rules_of, load, &held)? else { continue };
                est += self.estimate(run, &rules_of(next));
                members.push(next);
                held.extend(sccs[next].iter().map(str::to_owned));
                reads.extend(more);
                grow(next, &mut local, &mut chain, self);
            }
            members.sort_unstable();
            let rules: Vec<Vec<RuleKey>> = members.iter().map(|&m| rules_of(m)).collect();
            let digests: Vector<u64> = rules.iter().flatten().map(|&r| run.versions.at(r).observed_key()).collect();
            // Its statistics are not made here: the components issued together request theirs, made in one batch
            // below (decision 0123). A component whose strand cannot be made runs on the loop's thread, as it would.
            let Ok(strand) = run.strand(&reads, &digests, &[]) else {
                if let Some(t) = &self.trace {
                    members.iter().for_each(|&m| t.why.borrow_mut()[m] = "its statistics not made");
                }
                continue;
            };
            let c = self.comps.len();
            for &m in &members {
                self.member_of[m] = Some(c);
            }
            if let Some(t) = self.trace.as_mut() {
                let now = (Instant::now() - t.t0).as_secs_f64();
                members.iter().for_each(|&m| t.issued_at[m] = now);
            }
            self.in_flight += members.len();
            self.counts.components += 1;
            self.counts.members += members.len();
            self.counts.largest = self.counts.largest.max(members.len());
            let data: Members = members.iter().map(|&m| crate::code_rule_dsl::logic::front::CompAt::of(sccs, m)).zip(rules).collect();
            issued.push(c);
            let rank = members.iter().map(|&m| self.level[m]).fold(0.0, f64::max);
            self.comps.push(Component { members, own: crate::code_rule_dsl::logic::front::Components::of_names([held.iter().map(String::as_str)]), digests, estimate: est, rank, state: State::Inline(strand, data), group: self.groups, prep: Vec::new(), cone: None });
        }
        t = self.spend(0, t);
        if issued.is_empty() {
            return Ok(());
        }
        self.groups += 1;
        // Decision 0123: the statistics the issued components' plans will read, requested by each line that will be
        // priced (its seeds; its probes), made in one batch. The strands bind the same lazy statistics, so each
        // takes them as made; what a stratum's own rounds find still to make is made there.
        if run.model.has_deferred() {
            let mut wanted = BTreeSet::new();
            let strata: Vector<usize> = issued.iter().flat_map(|&c| self.comps[c].members.clone()).collect();
            let strata: Vec<(&crate::code_rule_dsl::logic::front::Comp, Vec<RuleKey>)> = strata.iter().map(|&m| (&sccs[m], run.runnable(&sccs[m], &rules_of(m)))).collect();
            let vs = Arc::clone(&run.versions);
            run.model.wants_strata(&vs, strata, &mut wanted)?;
            run.model.make_statistics(vs.whole(run.version), &wanted)?;
        }
        t = self.spend(1, t);
        // What the issued strata wait for (decision 0730), planned and built in their components' jobs, and their
        // seed joins as one batch (§3, step 6).
        let mut level_specs = Vec::new();
        for &c in &issued {
            if self.comps[c].cone.is_some() {
                continue;
            }
            let mut preps = Vec::new();
            for k in 0..self.comps[c].members.len() {
                let m = self.comps[c].members[k];
                if !std::mem::replace(&mut waved[m], true) {
                    // Decision 0742 §3 item 3: a member's seed joins are planned ahead of it, read there alone and never
                    // filed, whether or not every stratum it reads from has retired yet. Which have is the threads'
                    // timing; planned in its own view when they had, its seed plans were filed by whichever chunk
                    // happened to issue it then, and the chunks a plan was filed in differed from run to run.
                    let c0 = super::trace_cpu();
                    let specs = super::ahead_of(sccs, m, || run.seed_specs(&sccs[m], &rules_of(m)));
                    if let Some(tr) = self.trace.as_mut() {
                        tr.cpu[m][0] += super::trace_cpu() - c0;
                    }
                    t = self.spend(8, t);
                    self.prep[m] = Some(Prep::new(reads_of[m].clone(), wants_of[m].clone(), specs.iter().map(|s| s.0.clone()).collect(), super::ahead_device()));
                    level_specs.extend(specs);
                }
                preps.extend(self.prep[m].take().map(|p| (m, p)));
            }
            self.comps[c].prep = preps;
        }
        // Sent by a job of the stream, claimed before the components it feeds (a higher rank): the loop's thread
        // sent it before, 2.3 s of `all`'s critical paths between a component's issue and its submission.
        let specs: Vec<_> = level_specs.into_iter().filter_map(|(s, pairs)| pairs.then_some(s)).collect();
        if !specs.is_empty() {
            let rank = issued.iter().map(|&c| self.comps[c].rank).fold(0.0, f64::max) + 1.0;
            self.send_wave(&run.db, specs, rank, stream, ambient);
        }
        t = self.spend(10, t);
        if !self.parallel {
            return Ok(());
        }
        for c in issued {
            self.submit(c, stream, ambient);
        }
        self.spend(3, t);
        Ok(())
    }

    /// Decision 0730: what stratum `j` waits for, staged when its level begins: its component's job, or the loop where
    /// it runs `j` itself, plans and builds it.
    /// The loop thread's CPU at stratum `j`'s position (its check, its run there and its items built, its retire),
    /// less the board's for others meanwhile: the trace's (`RERAIL_STRATA_TRACE`).
    pub(super) fn at_loop(&mut self, j: usize, cpu: f64, phases: [f64; super::PHASES]) {
        if let Some(t) = self.trace.as_mut() {
            t.cpu[j][2] += cpu;
            for k in 0..super::PHASES {
                t.loop_phases[j][k] += phases[k];
            }
        }
    }

    /// Whether the run's strata are traced (`RERAIL_STRATA_TRACE`).
    pub(super) fn tracing(&self) -> bool {
        self.trace.as_ref().is_some_and(|t| t.log)
    }

    pub(super) fn stage(&mut self, j: usize, prep: Prep) {
        self.prep[j] = Some(prep);
    }

    /// Decision 0730: plans and builds what stratum `j` waits for, here: a stratum the loop runs itself.
    pub(super) fn prepare_here(&mut self, j: usize, db: &crate::code_rule_dsl::facts::vtab::Db<'_>) -> Result<()> {
        match self.prep[j].take() {
            Some(p) => self.built.ensure(db, p).map_err(Error::Plan),
            None => Ok(()),
        }
    }

    /// The items built in the run, and those a stratum found built or building for another (decision 0730); the
    /// stream's counts go to the trace.
    pub(super) fn ahead<'s>(&mut self, stream: &Stream<'s, '_>) -> Result<(usize, usize)> {
        self.waves_ended(stream, true)?;
        if let Some(t) = self.trace.as_mut() {
            t.stream = Some(stream.counts());
        }
        Ok((self.built.counts[0].load(std::sync::atomic::Ordering::Relaxed), self.built.counts[1].load(std::sync::atomic::Ordering::Relaxed)))
    }

    /// Sends seed joins `specs` as one batch, by a job of the stream ranked `rank` (`wave_job`).
    pub(super) fn send_wave<'s>(&mut self, db: &crate::code_rule_dsl::facts::vtab::Db<'_>, specs: Vec<super::PlanJoin>, rank: f64, stream: &Stream<'s, '_>, ambient: &'s Ambient)
    where
        'a: 's,
    {
        let job = wave_job(db, specs);
        self.waves.push(stream.submit_ranked(1e-3, rank, move || {
            let _in = ambient.enter();
            job()
        }));
    }

    /// The seed joins' batches that ended (all of them, with `all`), their errors the run's.
    fn waves_ended<'s>(&mut self, stream: &Stream<'s, '_>, all: bool) -> Result<()> {
        let mut k = 0;
        while k < self.waves.len() {
            if all || stream.done(&self.waves[k]) {
                stream.wait(self.waves.swap_remove(k)).map_err(Error::Plan)?.map_err(Error::Plan)?;
            } else {
                k += 1;
            }
        }
        Ok(())
    }

    /// Submits component `c`'s job to the stream: its members run on its strand.
    fn submit<'s>(&mut self, c: usize, stream: &Stream<'s, '_>, ambient: &'s Ambient)
    where
        'a: 's,
    {
        let (est, rank) = (self.comps[c].estimate, self.comps[c].rank);
        if let Some(t) = self.trace.as_mut() {
            let now = (Instant::now() - t.t0).as_secs_f64();
            self.comps[c].members.iter().for_each(|&m| t.submitted[m] = now);
        }
        let (strand, data) = match std::mem::replace(&mut self.comps[c].state, State::Done(0, None)) {
            State::Inline(strand, data) => (strand, data),
            _ => unreachable!("a component submitted twice"),
        };
        let prep = std::mem::take(&mut self.comps[c].prep);
        let cone = self.comps[c].cone.clone();
        let built = Arc::clone(&self.built);
        self.flying.push(c);
        self.comps[c].state = State::Job(stream.submit_ranked(est, rank, move || {
            let _in = ambient.enter();
            let mut strand = strand;
            // What its members wait for (decision 0730), planned and built here, then they run.
            let p0 = Instant::now();
            let mut prep_cpu = Vec::with_capacity(prep.len());
            let ready = prep.into_iter().try_for_each(|(m, p)| {
                let c0 = super::trace_cpu();
                let r = built.ensure(&strand.0.db, p);
                prep_cpu.push((m, super::trace_cpu() - c0));
                r
            });
            let prepared = (p0, Instant::now());
            let mut times = Vec::new();
            let mut reserved = Default::default();
            let before = super::super::lanes::wave::flushed_now();
            let mark = super::super::lanes::wave::mark();
            let mut waiting = Vec::new();
            let (mut n, mut stop) = match ready {
                Ok(()) => match &cone {
                    Some(fc) => strand.run_fused_cone(fc, &data, &mut times, &mut reserved),
                    None => strand.run_members(&data, &mut times, &mut reserved, level_wave().then_some(&mut waiting)),
                },
                Err(e) => (0, Some(Err(Error::Plan(e)))),
            };
            // A device joins' submission opened here, or a wave flushed here meanwhile, is this thread's: its
            // members' wave is flushed here (`kept_here`).
            if !waiting.is_empty() && super::super::lanes::wave::kept_here(mark) && let Err(e) = strand.flush_parked(&data, &mut waiting, &mut times) {
                waiting.clear();
                (n, stop) = (0, Some(Err(e)));
            }
            strand.2 = super::super::lanes::wave::since(before);
            // Its members waiting on their wave go back with their launches, for the level's wave.
            let queued = super::super::lanes::wave::take_queued(mark);
            (strand, n, stop, times, reserved, Parked { waiting, queued, data, prepared, prep_cpu })
        }));
    }

    /// Whether `j` may be issued with the relations `held` (its component's earlier members') taken as held: the
    /// relations its strand holds (`Run::strand_reads_with`).
    #[allow(clippy::too_many_arguments)]
    fn eligible(&mut self, j: usize, run: &Run<'a, '_>, sccs: &crate::code_rule_dsl::logic::front::Components, rules_of: &dyn Fn(usize) -> Vec<RuleKey>, load: &mut dyn FnMut(usize, &Run<'a, '_>) -> Result<bool>, held: &BTreeSet<String>) -> Result<Option<BTreeSet<String>>> {
        if self.cone_of[j].is_some() {
            if let Some(t) = &self.trace {
                t.why.borrow_mut()[j] = "member of a fused cone";
            }
            return Ok(None);
        }
        if sccs[j].iter().all(|r| run.views.contains(r)) {
            if let Some(t) = &self.trace {
                t.why.borrow_mut()[j] = "views only";
            }
            return Ok(None);
        }
        // A filter of one relation is the loop's: read as its relation where every row passes (t52 step 3, the loop's
        // `filter_of`), derived there where one fails. Issued, its job would derive the rows the loop then reads in place.
        if let [r] = rules_of(j).as_slice()
            && let [rel] = sccs[j].iter().collect::<Vec<_>>().as_slice()
            && { let (v, rule) = run.versions.rule_at(*r); super::plain_filter(&run.fields(), rel, v, rule).is_some() }
        {
            if let Some(t) = &self.trace {
                t.why.borrow_mut()[j] = "a filter, read as its relation by the loop";
            }
            return Ok(None);
        }
        if !self.load_through(j, run, load)? {
            if let Some(t) = &self.trace {
                t.why.borrow_mut()[j] = "kept strata: it may be clean, or it reads kept rows not held yet";
            }
            return Ok(None);
        }
        match run.strand_reads_with(&sccs[j], &rules_of(j), held) {
            Ok(reads) => Ok(Some(reads)),
            Err(why) => {
                if let Some(t) = &self.trace {
                    t.why.borrow_mut()[j] = why;
                }
                Ok(None)
            }
        }
    }

    /// Binds the inputs the loop binds at the strata up to `j` (`load`, each stratum's: those it is the first reader
    /// of), those not bound yet. A stratum issued ahead may read an input whose first reader the loop has not reached
    /// and that is not issued with it; until then the input's binding is the run's placeholder (a cross-file run's
    /// export is bound empty), and the stratum's job read that.
    fn load_through(&mut self, j: usize, run: &Run<'a, '_>, load: &mut dyn FnMut(usize, &Run<'a, '_>) -> Result<bool>) -> Result<bool> {
        let from = self.loaded;
        self.loaded = from.max(j + 1);
        for k in from..j {
            if !load(k, run)? {
                self.refused.insert(k);
            }
        }
        // `j` itself is asked again while its load refuses (kept strata: its kept rows may be held by then).
        if j < from && !self.refused.contains(&j) {
            return Ok(true);
        }
        let ok = load(j, run)?;
        if ok {
            self.refused.remove(&j);
        } else {
            self.refused.insert(j);
        }
        Ok(ok)
    }

    /// Collects the components whose jobs ended, out of order (decision 0114 §1): each is absorbed and its members
    /// retire on the scoreboard now, so their readers are ready before the loop reaches them. A component writes only
    /// its own relations, so the order of absorbing is not the program's.
    pub(super) fn collect<'s>(&mut self, run: &mut Run<'a, '_>, stream: &Stream<'s, '_>, ambient: &'s Ambient) -> Result<()>
    where
        'a: 's,
    {
        let t = Instant::now();
        self.waves_ended(stream, false)?;
        let mut parked = Vec::new();
        let mut k = 0;
        while k < self.flying.len() {
            let c = self.flying[k];
            if matches!(&self.comps[c].state, State::Job(h) if stream.done(h)) {
                self.flying.swap_remove(k);
                self.finish(c, run, stream)?;
                if matches!(self.comps[c].state, State::Parked(_)) {
                    parked.push(c);
                }
            } else {
                k += 1;
            }
        }
        let t = self.spend(4, t);
        // A component whose members wait on their device wave (decision 0123 §6): the wave goes out once every
        // component issued with it waits too or is done, not when the loop reaches the component's first stratum.
        // Members parked until then waited for the loop's thread, and it for the jobs it ran meanwhile.
        for c in parked {
            let group = self.comps[c].group;
            if matches!(self.comps[c].state, State::Parked(_)) && self.comps.iter().filter(|x| x.group == group).all(|x| matches!(x.state, State::Parked(_) | State::Done(..))) {
                self.flush_group(c, run, stream, ambient)?;
            }
        }
        self.spend(11, t);
        Ok(())
    }

    /// Waits for component `c`'s job (or runs it here) and absorbs it; its members that ran retire.
    fn finish<'s>(&mut self, c: usize, run: &mut Run<'a, '_>, stream: &Stream<'s, '_>) -> Result<()> {
        let comp = &mut self.comps[c];
        let (strand, n, stop, times, reserved, inline) = match std::mem::replace(&mut comp.state, State::Done(0, None)) {
            State::Job(h) => {
                let (s, n, stop, times, reserved, parked) = stream.wait(h).map_err(Error::Plan)?;
                if let Some(t) = self.trace.as_mut() {
                    let (a, b) = ((parked.prepared.0 - t.t0).as_secs_f64(), (parked.prepared.1 - t.t0).as_secs_f64());
                    comp.members.iter().for_each(|&m| t.prepared[m] = (a, b));
                    parked.prep_cpu.iter().for_each(|&(m, c)| t.cpu[m][1] += c);
                }
                if !parked.waiting.is_empty() {
                    let tickets = parked.queued.tickets();
                    super::super::lanes::wave::requeue(parked.queued);
                    comp.state = State::Parked(Box::new(Waiting { tickets, strand: s, n, stop, times, reserved, inline: false, waiting: parked.waiting, data: parked.data }));
                    return Ok(());
                }
                (s, n, stop, times, reserved, false)
            }
            State::Inline(mut strand, data) => {
                let mut times = Vec::new();
                let mut reserved = Default::default();
                let mut waiting = Vec::new();
                let (built, trace) = (&self.built, &mut self.trace);
                let ready = std::mem::take(&mut comp.prep).into_iter().try_for_each(|(m, p)| {
                    let c0 = super::trace_cpu();
                    let r = built.ensure(&strand.0.db, p);
                    if let Some(t) = trace.as_mut() {
                        t.cpu[m][1] += super::trace_cpu() - c0;
                    }
                    r
                });
                let (n, stop) = match ready {
                    Ok(()) => match &comp.cone {
                        Some(fc) => strand.run_fused_cone(fc, &data, &mut times, &mut reserved),
                        None => strand.run_members(&data, &mut times, &mut reserved, level_wave().then_some(&mut waiting)),
                    },
                    Err(e) => (0, Some(Err(Error::Plan(e)))),
                };
                if !waiting.is_empty() {
                    comp.state = State::Parked(Box::new(Waiting { tickets: rerail_blocks::vector::Vector::new(), strand, n, stop, times, reserved, inline: true, waiting, data }));
                    return Ok(());
                }
                (strand, n, stop, times, reserved, true)
            }
            State::Parked(..) | State::Done(..) => return Ok(()),
        };
        self.taken(c, run, strand, n, stop, times, reserved, inline);
        Ok(())
    }

    /// Absorbs component `c`'s strand once its members ran (`finish`, `flush_group`); those that ran retire.
    #[allow(clippy::too_many_arguments)]
    fn taken(&mut self, c: usize, run: &mut Run<'a, '_>, strand: Strand<'a>, n: usize, stop: Option<Result<(Option<String>, Option<String>)>>, times: Vec<super::MemberTime>, reserved: crate::content_store::atoms::Reserved, inline: bool) {
        let comp = &mut self.comps[c];
        // Its strand's relations are those its members that ran made: the others' are not held.
        run.absorb(strand, &comp.own[0], &comp.digests);
        // Its relations are published: so are its atoms (decision 0114 §4).
        self.counts.atoms += reserved.len();
        drop(reserved);
        self.in_flight -= comp.members.len();
        self.counts.ran += n;
        if let Some(t) = self.trace.as_mut() {
            for (k, &m) in comp.members.iter().enumerate().take(n) {
                let (a, b, seg) = times[k];
                t.rows[m] = Some(((a - t.t0).as_secs_f64(), (b - t.t0).as_secs_f64(), if inline { 2 } else { 1 }));
                t.segs[m] = seg;
            }
        }
        comp.state = State::Done(n, stop);
        let ran: Vector<usize> = self.comps[c].members[..n].iter().copied().collect::<rerail_blocks::vector::Vector<_>>();
        self.finished.extend(ran.iter().copied());
        ran.into_iter().for_each(|m| self.retire(m));
    }

    /// The strata that ran in their components' jobs since the last call, in the order their jobs ended.
    pub(super) fn take_finished(&mut self) -> Vector<usize> {
        std::mem::take(&mut self.finished)
    }

    /// The device wave of the components issued with `c` (decision 0123 §6): each of them is waited for, so the
    /// launches its members left waiting are queued on this thread, and they go out as one wave. A component that ran
    /// as a job is resumed as a job, with its launches' outputs; one that ran here is resumed here. As often as some
    /// wait again, their launches go out as the next wave. Each then retires as `finish` would retire it.
    fn flush_group<'s>(&mut self, c: usize, run: &mut Run<'a, '_>, stream: &Stream<'s, '_>, ambient: &'s Ambient) -> Result<()>
    where
        'a: 's,
    {
        let group = self.comps[c].group;
        let mates: Vector<usize> = (0..self.comps.len()).filter(|&x| self.comps[x].group == group).collect();
        for &x in &mates {
            if matches!(self.comps[x].state, State::Job(_) | State::Inline(..)) {
                self.flying.retain(|&y| y != x);
                self.finish(x, run, stream)?;
            }
        }
        let mut parked: Vec<(usize, Box<Waiting<'a>>)> = Vec::new();
        for &x in &mates {
            if matches!(self.comps[x].state, State::Parked(_)) {
                let State::Parked(w) = std::mem::replace(&mut self.comps[x].state, State::Done(0, None)) else { unreachable!() };
                parked.push((x, w));
            }
        }
        // As `run_members` leaves a component whose wave failed: none of its members ran natively.
        let failed = |w: &mut Waiting<'a>, e: Error| {
            w.waiting.clear();
            w.n = 0;
            w.stop = Some(Err(e));
        };
        while !parked.is_empty() {
            let strata = parked.iter().map(|(_, w)| w.waiting.len()).sum();
            super::super::lanes::wave::flush(strata).map_err(Error::Plan)?;
            let mut back = Vec::new();
            let mut jobs = Vec::new();
            for (x, mut w) in parked {
                if w.inline || !self.parallel {
                    let Waiting { strand, waiting, data, times, reserved, .. } = &mut *w;
                    if let Err(e) = strand.reserving(reserved, |s| s.resume_parked(data, waiting, times)) {
                        failed(&mut w, e);
                    }
                    back.push((x, w));
                    continue;
                }
                let outs = super::super::lanes::wave::take_outputs(&std::mem::take(&mut w.tickets));
                jobs.push((x, stream.submit_ranked(self.comps[x].estimate, self.comps[x].rank, move || {
                    let _in = ambient.enter();
                    let mut w = w;
                    super::super::lanes::wave::put_outputs(outs);
                    let before = super::super::lanes::wave::flushed_now();
                    let mark = super::super::lanes::wave::mark();
                    let Waiting { strand, waiting, data, times, reserved, .. } = &mut *w;
                    let mut r = strand.reserving(reserved, |s| s.resume_parked(data, waiting, times));
                    // A device joins' submission opened here, or a wave flushed here meanwhile, is this thread's: its
                    // members' wave is flushed here (`kept_here`).
                    if r.is_ok() && !waiting.is_empty() && super::super::lanes::wave::kept_here(mark) {
                        r = strand.reserving(reserved, |s| s.flush_parked(data, waiting, times));
                    }
                    let waves = super::super::lanes::wave::since(before);
                    strand.2 = (strand.2.0 + waves.0, strand.2.1 + waves.1);
                    if let Err(e) = r {
                        failed(&mut w, e);
                    }
                    let queued = super::super::lanes::wave::take_queued(mark);
                    w.tickets = queued.tickets();
                    (w, queued)
                })));
            }
            for (x, h) in jobs {
                let (w, queued) = stream.wait(h).map_err(Error::Plan)?;
                super::super::lanes::wave::requeue(queued);
                back.push((x, w));
            }
            parked = Vec::new();
            for (x, w) in back {
                if w.waiting.is_empty() {
                    let Waiting { strand, n, stop, times, reserved, inline, .. } = *w;
                    self.taken(x, run, strand, n, stop, times, reserved, inline);
                } else {
                    parked.push((x, w));
                }
            }
        }
        Ok(())
    }

    /// The stratum at `at`, as its component left it: waited for (or run here) when it is the component's first.
    /// While it waits, the components that end are collected and what they make ready is issued (`more`).
    pub(super) fn retire_at<'s, 'r>(&mut self, at: usize, run: &mut Run<'a, 'r>, stream: &Stream<'s, '_>, ambient: &'s Ambient, more: &mut dyn FnMut(&mut Self, &mut Run<'a, 'r>) -> Result<()>) -> Result<Got>
    where
        'a: 's,
    {
        let Some(c) = self.member_of[at] else { return Ok(Got::Not) };
        let mut nap = 20e-6f64;
        loop {
            let seen = stream.ended();
            match &self.comps[c].state {
                State::Done(..) => break,
                State::Parked(_) => {
                    self.flush_group(c, run, stream, ambient)?;
                    break;
                }
                // Not yet ended, and running or a worker serves the stream that will claim it: the loop's thread
                // retires whatever ends first meanwhile (`collect`). Taking the queued job here while workers served
                // ran it whole on the loop's thread, none of the others' ends retired meanwhile (3.6 s of `all`'s
                // critical paths). With no worker serving (its starts held for the cores or the floor), the loop's
                // thread runs it (`finish`): no one else would, and `loop_help` claims nothing on a thread inside a
                // stream's job (a run that is one), so the run waited for ever.
                State::Job(h) if !stream.done(h) && !(stream.queued(h) && stream.serving() == 0) => {}
                _ => {
                    let t = Instant::now();
                    self.flying.retain(|&x| x != c);
                    self.finish(c, run, stream)?;
                    if matches!(self.comps[c].state, State::Parked(_)) {
                        self.flush_group(c, run, stream, ambient)?;
                    }
                    self.spend(7, t);
                    break;
                }
            }
            let before = self.counts.components;
            self.collect(run, stream, ambient)?;
            more(self, run)?;
            if self.counts.components != before {
                nap = 20e-6;
                continue;
            }
            let t = Instant::now();
            let helped = loop_help(stream);
            let t = self.spend(5, t);
            if helped {
                nap = 20e-6;
                continue;
            }
            // Woken when a job ends (one of a component's, which `collect` then retires), not after a nap.
            stream.pause(seen, nap);
            self.spend(6, t);
            nap = (nap * 2.0).min(1e-3);
        }
        let comp = &mut self.comps[c];
        let k = comp.members.iter().position(|&m| m == at).expect("a member");
        let State::Done(n, stop) = &mut comp.state else { unreachable!() };
        if k < *n {
            if let Some(t) = self.trace.as_mut() {
                t.by_component = true;
            }
            return Ok(Got::Ran);
        }
        self.counts.here += 1;
        if let Some(t) = &self.trace {
            t.why.borrow_mut()[at] = if k == *n { match stop { Some(Ok(_)) => "declined", Some(Err(_)) => "read SQL or made an atom", None => "after one that stopped" } } else { "after one that stopped" };
        }
        if k == *n {
            match stop.take() {
                Some(Ok((why, class))) => return Ok(Got::Declined(why, class)),
                Some(Err(e)) if !off_thread(&e) => return Err(e),
                _ => {}
            }
        }
        Ok(Got::Here)
    }
}
