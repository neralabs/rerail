//! The launch ledger of one evaluation (decision 0601): every compute launch on the device is charged here before it
//! is enqueued, by every submitter alike: the engine's commands (`rerail_metal::lane::Command`), the relational passes
//! (`join::Pass`) and the executor's GPU lane (`GpuBackend::run`). There is no other count: a submission's own, or a
//! guard that opens a fresh evaluation, is not a check.
//!
//! Past the budget is a hard failure, never a refusal to route around: the launch that would pass it, or a launch
//! outside any evaluation, prints the evaluation's account and panics with `exec::OverBudget`, which every catch of a
//! job's panic raises again (`exec::resume_over_budget`, `exec::abort_over_budget`). The budget is a bound on how the
//! device code is written: an evaluation over it is code to restructure.
//!
//! A plan may count its launches before it encodes one (`metal_label_passes::run`); one over the bound is the same
//! failure there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// 200 since list step 26 (user decision, 2026-11-03): the wave doubled to 158 clauses with fact labels.
pub const KERNEL_LAUNCH_LIMIT: usize = 200;

/// The reruns' launches (user decision, 2026-11-21): a rerun of an evaluation (a run again with more levels, more
/// budget, wider lanes, more rounds) charges a budget apart from the evaluation's own `KERNEL_LAUNCH_LIMIT`, which
/// the evaluations of a run share. Each evaluation adds one rerun's worth (`KERNEL_LAUNCH_LIMIT`) as it begins, so the
/// reruns are one an evaluation on average: one that needs more takes what others did not. Outside a run an
/// evaluation's is its own.
#[derive(Default)]
pub struct Reruns {
    granted: std::sync::atomic::AtomicUsize,
    spent: std::sync::atomic::AtomicUsize,
}

impl Reruns {
    /// One evaluation's share.
    pub fn grant(&self) {
        self.granted.fetch_add(KERNEL_LAUNCH_LIMIT, std::sync::atomic::Ordering::Relaxed);
    }

    /// Takes one launch: false where the shares are spent.
    pub fn take(&self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        self.spent
            .try_update(Relaxed, Relaxed, |spent| (spent < self.granted.load(Relaxed)).then_some(spent + 1))
            .is_ok()
    }

    /// The launches left.
    pub fn available(&self) -> usize {
        use std::sync::atomic::Ordering::Relaxed;
        self.granted.load(Relaxed).saturating_sub(self.spent.load(Relaxed))
    }
}

thread_local! {
    static EVALUATION: RefCell<Option<Rc<RefCell<Evaluation>>>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct DispatchRecord {
    pub command: u64,
    pub kernel: String,
    pub grid: [u64; 3],
    pub group: [u64; 3],
    pub indirect: bool,
    pub submitted: bool,
    pub completed: bool,
    pub buffers: Vec<(usize, u64)>,
    pub application_buffer_bytes: usize,
    pub peak_application_buffer_bytes: usize,
}

#[derive(Default)]
struct Evaluation {
    /// The launches charged to the evaluation's own budget.
    used: usize,
    /// The run's reruns' budget (`Reruns`), and whether the launches now are a rerun's (`rerun`).
    reruns: std::sync::Arc<Reruns>,
    rerunning: bool,
    records: Vec<DispatchRecord>,
    commands: HashMap<usize, u64>,
    next_command: u64,
    peak_application_buffer_bytes: usize,
}

pub fn record_buffer_allocation(bytes: usize) {
    EVALUATION.with_borrow(|slot| {
        if let Some(evaluation) = slot {
            let mut evaluation = evaluation.borrow_mut();
            evaluation.peak_application_buffer_bytes = evaluation.peak_application_buffer_bytes.max(bytes);
        }
    });
}

/// Nested commands, ranges, replay, and pages share the outer evaluation budget.
pub struct LaunchScope {
    owner: bool,
    /// The evaluation, held while the scope is; taken only by `carry`.
    _budget: Option<Rc<RefCell<Evaluation>>>,
}

impl LaunchScope {
    pub fn enter() -> Self {
        EVALUATION.with_borrow_mut(|slot| {
            let owner = slot.is_none();
            let budget = slot.get_or_insert_with(|| {
                // The run's reruns' budget, which this evaluation adds its share to (decision 0540).
                let reruns = rerail_context::local::<Reruns>();
                reruns.grant();
                Rc::new(RefCell::new(Evaluation { reruns, ..Evaluation::default() }))
            });
            Self { owner, _budget: Some(Rc::clone(budget)) }
        })
    }

    pub fn snapshot(&self) -> Vec<DispatchRecord> {
        self._budget.as_ref().expect("the scope's evaluation").borrow().records.clone()
    }

    /// The evaluation, to go on on another thread (`resume`): a submission begun on one of the lanes' threads and
    /// finished on any (`space::Started`) is one evaluation, its ledger moved with it. None where this scope is not
    /// the evaluation's own: the caller's goes on where the caller is.
    pub fn carry(mut self) -> Option<Carried> {
        if !self.owner {
            return None;
        }
        // The slot's reference goes (as this scope's drop would take it), and this scope's: the ledger's only holder
        // is `budget`, unless a `Rerun` is still held, which is the caller's error.
        EVALUATION.with_borrow_mut(|slot| *slot = None);
        self.owner = false;
        let budget = self._budget.take().expect("the scope's evaluation");
        let evaluation = Rc::try_unwrap(budget).ok().expect("no rerun held across a carried evaluation").into_inner();
        Some(Carried(evaluation))
    }

    /// The evaluation `carried` goes on here (`carry`), or, without one, an evaluation as `enter` makes it.
    pub fn resume(carried: Option<Carried>) -> Self {
        let Some(Carried(evaluation)) = carried else { return Self::enter() };
        EVALUATION.with_borrow_mut(|slot| match slot {
            // This thread is in an evaluation already: the carried one's launches are its.
            Some(budget) => {
                budget.borrow_mut().used += evaluation.used;
                Self { owner: false, _budget: Some(Rc::clone(budget)) }
            }
            None => {
                let budget = Rc::new(RefCell::new(evaluation));
                *slot = Some(Rc::clone(&budget));
                Self { owner: true, _budget: Some(budget) }
            }
        })
    }
}

/// An evaluation moved from one thread to another (`LaunchScope::carry`).
pub struct Carried(Evaluation);

impl Drop for LaunchScope {
    fn drop(&mut self) {
        if self.owner {
            EVALUATION.with_borrow_mut(|slot| *slot = None);
        }
    }
}

/// The hard failure (decision 0601): `why`, with the evaluation's account of its launches by kernel, printed, and
/// raised as `exec::OverBudget`.
fn over_budget(why: String, records: &[DispatchRecord]) -> ! {
    let mut kernels = std::collections::BTreeMap::<&str, usize>::new();
    for record in records {
        *kernels.entry(record.kernel.as_str()).or_default() += 1;
    }
    let account = format!("{why}; its launches by kernel: {kernels:?}");
    eprintln!("rerail: past the launch budget (decision 0601): {account}");
    std::panic::panic_any(crate::exec::OverBudget(account))
}

impl Evaluation {
    /// One launch from the budget its launches now charge: a rerun's from the run's reruns' (decision 0540), else the
    /// evaluation's own. Past it, the hard failure.
    fn charge(&mut self, kernel: &str) {
        if self.rerunning {
            if !self.reruns.take() {
                over_budget(format!("{kernel}: a rerun past the run's reruns' budget"), &self.records);
            }
        } else {
            if self.used == KERNEL_LAUNCH_LIMIT {
                over_budget(format!("{kernel}: the {KERNEL_LAUNCH_LIMIT} launches of its evaluation spent"), &self.records);
            }
            self.used += 1;
        }
    }
}

/// While held, the evaluation's launches are a rerun's (decision 0540): charged to the run's reruns' budget, not the
/// evaluation's own.
pub struct Rerun(Option<Rc<RefCell<Evaluation>>>);

pub fn rerun() -> Rerun {
    Rerun(EVALUATION.with_borrow(|slot| {
        slot.as_ref().map(|evaluation| {
            evaluation.borrow_mut().rerunning = true;
            Rc::clone(evaluation)
        })
    }))
}

impl Drop for Rerun {
    fn drop(&mut self) {
        if let Some(evaluation) = &self.0 {
            evaluation.borrow_mut().rerunning = false;
        }
    }
}

/// Runs `f` outside this thread's evaluation: a job begun in the middle of another (`exec::in_job_scope`: a wait
/// that runs the pool's jobs, a join that steals one) is not that job's work, and an evaluation it begins
/// (`LaunchScope::enter`) is its own. The waiting one is this thread's
/// again after, as `f` returns or unwinds. Without it a stratum that waited charged the strata its wait ran, and the
/// strata theirs' in turn: one evaluation of 11,191 launches (m3, `all`, 2026-11-26), and a CPU kernel's lanes that
/// stole a whole chunk's evaluation charged its strata to the outer stratum's (24,000 dispatches in one ledger on
/// `all`, decision 0386).
pub fn apart<R>(f: impl FnOnce() -> R) -> R {
    struct Back(Option<Rc<RefCell<Evaluation>>>);
    impl Drop for Back {
        fn drop(&mut self) {
            let waiting = self.0.take();
            let _ = EVALUATION.try_with(|slot| *slot.borrow_mut() = waiting);
        }
    }
    let _back = Back(EVALUATION.with_borrow_mut(Option::take));
    f()
}

/// The launches a rerun may still take (the run's reruns' budget's); 0 with no evaluation.
pub fn rerun_available() -> usize {
    EVALUATION.with_borrow(|slot| slot.as_ref().map_or(0, |evaluation| evaluation.borrow().reruns.available()))
}

/// The launches the evaluation may still take (its own budget's); 0 with no evaluation.
pub fn available() -> usize {
    EVALUATION.with_borrow(|slot| slot.as_ref().map_or(0, |evaluation| KERNEL_LAUNCH_LIMIT - evaluation.borrow().used))
}

/// The hard failure for a plan that would launch past the budget, raised before it encodes (`why` says what it
/// would take): the same failure as the launch past it, with the evaluation's account so far.
pub fn plan_past_budget(why: String) -> ! {
    let records = EVALUATION.with_borrow(|slot| slot.as_ref().map(|evaluation| evaluation.borrow().records.clone()).unwrap_or_default());
    over_budget(why, &records)
}

/// The submission check, at every commit: a submission outside an evaluation is the hard failure (nothing charged
/// its launches).
pub fn check_submission() {
    if EVALUATION.with_borrow(Option::is_none) {
        over_budget("a submission outside any evaluation".into(), &[]);
    }
}

/// Marks the dispatches of the command known by `pointer` (a submission's key: a `lane::Command`'s, a `join::Pass`'s
/// or the GPU lane's) submitted, or completed. A wait in a thread's teardown (a submission a thread-local held,
/// waited as it drops) finds the ledger gone: its evaluation is over, and there is nothing to mark.
pub fn mark(pointer: usize, completed: bool) {
    let _ = EVALUATION.try_with(|cell| {
        let slot = cell.borrow();
        if let Some(evaluation) = slot.as_ref() {
            let mut evaluation = evaluation.borrow_mut();
            if let Some(&id) = evaluation.commands.get(&pointer) {
                for record in &mut evaluation.records {
                    if record.command == id {
                        if completed {
                            record.completed = record.submitted;
                        } else {
                            record.submitted = true;
                        }
                    }
                }
                if completed {
                    evaluation.commands.remove(&pointer);
                }
            }
        }
    });
}

/// Charges one dispatch of the command known by `pointer` to the evaluation's budget and records it, before it is
/// enqueued. Past the budget, or with no evaluation, the hard failure.
pub fn attempt(pointer: usize, kernel: &str, grid: [u64; 3], group: [u64; 3], indirect: bool, buffers: Vec<(usize, u64)>) {
    record(pointer, kernel, grid, group, indirect, buffers, true);
}

/// A dispatch of a chain (decision 0674, the user's: "a chain is one launch in the ledger"): recorded as every
/// dispatch is, charged only where it is its chain's first (`charge`).
pub fn attempt_chained(pointer: usize, kernel: &str, grid: [u64; 3], group: [u64; 3], buffers: Vec<(usize, u64)>, charge: bool) {
    record(pointer, kernel, grid, group, true, buffers, charge);
}

fn record(pointer: usize, kernel: &str, grid: [u64; 3], group: [u64; 3], indirect: bool, buffers: Vec<(usize, u64)>, charge: bool) {
    EVALUATION.with_borrow(|slot| {
        let Some(evaluation) = slot else { over_budget(format!("{kernel}: a launch outside any evaluation"), &[]) };
        let mut evaluation = evaluation.borrow_mut();
        let id = if let Some(&id) = evaluation.commands.get(&pointer) {
            id
        } else {
            let id = evaluation.next_command;
            evaluation.next_command += 1;
            evaluation.commands.insert(pointer, id);
            id
        };
        if charge {
            evaluation.charge(kernel);
        }
        let application_buffer_bytes = super::shared::other_reserved();
        evaluation.peak_application_buffer_bytes = evaluation.peak_application_buffer_bytes.max(application_buffer_bytes);
        let peak_application_buffer_bytes = evaluation.peak_application_buffer_bytes;
        evaluation.records.push(DispatchRecord {
            command: id,
            kernel: kernel.to_owned(),
            grid,
            group,
            indirect,
            submitted: false,
            completed: false,
            buffers,
            application_buffer_bytes,
            peak_application_buffer_bytes,
        });
    })
}

/// Charges `made` launches the UKL library made (`rerail_gpu::library`, which says its count once it has enqueued
/// them) of the command known by `pointer`: past the budget, the hard failure, before the command is committed.
pub fn charge_made(pointer: usize, kernel: &str, made: usize) {
    for _ in 0..made {
        attempt(pointer, kernel, [0; 3], [0; 3], false, Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch() {
        attempt(1, "k", [1; 3], [1; 3], false, Vec::new());
    }

    /// The work a wait runs (`apart`) is outside the waiting evaluation: what it enters is an evaluation of its own,
    /// its launches charge none of the waiting one's, and the waiting one is the thread's again after, a panic's
    /// unwinding too.
    #[test]
    fn work_run_apart_is_its_own_evaluation() {
        let e = LaunchScope::enter();
        launch();
        let waiting = available();
        apart(|| {
            assert!(EVALUATION.with_borrow(Option::is_none), "no evaluation while apart");
            let _own = LaunchScope::enter();
            assert_eq!(available(), KERNEL_LAUNCH_LIMIT, "an evaluation of its own");
            launch();
        });
        assert_eq!(available(), waiting, "the waiting evaluation's budget untouched");
        let unwound = std::panic::catch_unwind(|| apart(|| panic!("a job's panic")));
        assert!(unwound.is_err());
        assert_eq!(available(), waiting, "the waiting evaluation back after an unwind");
        drop(e);
    }

    /// A chain's dispatches are one launch (decision 0674): its first charges, the rest are recorded; a chain
    /// committed and completed, the next chain of the same key charges again.
    #[test]
    fn a_chain_is_one_launch() {
        let e = LaunchScope::enter();
        let before = available();
        for i in 0..KERNEL_LAUNCH_LIMIT + 5 {
            attempt_chained(7, "k", [1; 3], [1; 3], Vec::new(), i == 0);
        }
        assert_eq!(available(), before - 1, "one launch");
        assert_eq!(e.snapshot().len(), KERNEL_LAUNCH_LIMIT + 5, "every dispatch recorded");
        mark(7, false);
        mark(7, true);
        attempt_chained(7, "k", [1; 3], [1; 3], Vec::new(), true);
        assert_eq!(available(), before - 2, "the next chain, another launch");
    }

    /// The account the launch past the budget raises (`exec::OverBudget`), or none when `f` completes.
    fn over(f: impl FnOnce()) -> Option<String> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(()) => None,
            Err(p) => Some(p.downcast::<crate::exec::OverBudget>().expect("the launch budget's failure").0),
        }
    }

    /// Decision 0386: a job that starts on a thread inside another's evaluation (a CPU kernel's lanes that steal a
    /// pool job, a wait that helps) launches in evaluations of its own; the outer one's ledger keeps its own launches,
    /// and is the thread's again when the job ends, also when it panics.
    #[test]
    fn a_job_started_inside_an_evaluation_launches_in_its_own() {
        let outer = LaunchScope::enter();
        launch();
        let mine = available();
        for _ in 0..3 {
            crate::exec::in_job_scope(|| {
                assert_eq!(available(), 0, "the job starts in no evaluation");
                let _stratum = LaunchScope::enter();
                for _ in 0..150 {
                    launch();
                }
            });
            assert_eq!(available(), mine, "the outer evaluation's launches are its own");
        }
        assert!(over(|| crate::exec::in_job_scope(|| {
            let _stratum = LaunchScope::enter();
            for _ in 0..=KERNEL_LAUNCH_LIMIT {
                launch();
            }
        })).is_some(), "the job's own budget holds");
        assert_eq!(available(), mine, "restored after the job's panic");
        assert_eq!(outer.snapshot().len(), 1, "the outer ledger records its one launch");
    }

    #[test]
    fn command_boundaries_and_nested_scopes_do_not_reset_the_limit() {
        let _evaluation = LaunchScope::enter();
        // Commands of up to 9 launches each, the last one partial, use the whole limit.
        for command in 0..KERNEL_LAUNCH_LIMIT.div_ceil(9) {
            let _command = LaunchScope::enter();
            for _ in 0..(KERNEL_LAUNCH_LIMIT - command * 9).min(9) {
                launch();
            }
            check_submission();
        }
        assert_eq!(available(), 0);
        let _replay = LaunchScope::enter();
        let account = over(launch).expect("the launch past the limit fails");
        assert!(account.contains("\"k\": 200"), "its account: {account}");
    }

    /// Decision 0540: a rerun's launches are the reruns' budget's, apart from the evaluation's own; and past either
    /// is the hard failure (0601).
    #[test]
    fn a_rerun_charges_the_reruns_budget_not_the_evaluations() {
        let _evaluation = LaunchScope::enter();
        for _ in 0..KERNEL_LAUNCH_LIMIT {
            launch();
        }
        {
            let _rerun = rerun();
            assert_eq!(rerun_available(), KERNEL_LAUNCH_LIMIT);
            for _ in 0..KERNEL_LAUNCH_LIMIT / 2 {
                launch();
            }
        }
        assert!(over(launch).is_some(), "the evaluation's own budget is spent");
        // A second rerun takes what the first left, and fails past it.
        let _rerun = rerun();
        assert_eq!(rerun_available(), KERNEL_LAUNCH_LIMIT - KERNEL_LAUNCH_LIMIT / 2);
        for _ in 0..KERNEL_LAUNCH_LIMIT - KERNEL_LAUNCH_LIMIT / 2 {
            launch();
        }
        assert!(over(launch).expect("past the reruns' budget").contains("rerun"));
    }

    /// The reruns' budget is the run's: each evaluation adds one rerun's worth, which another may take.
    #[test]
    fn the_reruns_budget_grows_by_an_evaluation_share() {
        let reruns = std::sync::Arc::new(Reruns::default());
        reruns.grant();
        reruns.grant();
        for _ in 0..2 * KERNEL_LAUNCH_LIMIT {
            assert!(reruns.take());
        }
        assert!(!reruns.take());
        assert_eq!(reruns.available(), 0);
    }

    /// A submission begun on one thread and finished on another (`space::Started`) is one evaluation: its ledger,
    /// carried, goes on with the launches spent; a thread with no evaluation of its own then has none left over.
    #[test]
    fn a_carried_evaluation_goes_on_on_another_thread() {
        let scope = LaunchScope::enter();
        for _ in 0..7 {
            launch();
        }
        let carried = scope.carry().expect("the scope's own evaluation");
        assert!(over(launch).is_some(), "no evaluation here once carried");
        std::thread::spawn(move || {
            let _resumed = LaunchScope::resume(Some(carried));
            assert_eq!(available(), KERNEL_LAUNCH_LIMIT - 7, "the launches spent before go on");
            launch();
            assert_eq!(available(), KERNEL_LAUNCH_LIMIT - 8);
        })
        .join()
        .unwrap();
        let inner = LaunchScope::enter();
        let _outer = LaunchScope::enter();
        assert!(_outer.carry().is_none(), "a scope inside another's evaluation carries none");
        drop(inner);
    }

    #[test]
    fn a_new_evaluation_gets_a_new_budget() {
        {
            let _evaluation = LaunchScope::enter();
            for _ in 0..KERNEL_LAUNCH_LIMIT {
                launch();
            }
            assert_eq!(available(), 0);
        }
        let _evaluation = LaunchScope::enter();
        assert_eq!(available(), KERNEL_LAUNCH_LIMIT);
        launch();
        check_submission();
    }

    /// A launch or a submission outside any evaluation is counted by none: the hard failure.
    #[test]
    fn a_launch_outside_an_evaluation_is_the_hard_failure() {
        assert!(over(launch).expect("a launch outside").contains("outside"));
        assert!(over(check_submission).expect("a submission outside").contains("outside"));
    }
}
