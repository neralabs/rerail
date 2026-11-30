//! Class jobs on a capture: a launch's class jobs (`rerail_join_classes::item`), each run as the engine encoded it, from
//! the records its parameters hold after its `ClassP`. The lab writes its own functions into each `ClassP` (the
//! capture's are the engine process's addresses) and binds nothing else: the records' addresses are the capture's,
//! bound again where the lab placed what they point into. A launch binds its jobs when it is loaded
//! (`Wave::load_in`).

use rerail_join_classes::item::{params, records};
use rerail_ukl_rust::join_program::{ClassP, class_jobs};

/// The class jobs of the launch `l` holds, their functions the lab's: where each one's parameters lie. None for a
/// launch of none.
pub(crate) fn bind(l: &crate::Loaded) -> Result<Vec<usize>, String> {
    let items = l.wave.regions.iter().find(|r| r.role == "items").map_or(0, |r| r.len / 16);
    let argv = l.binds_argv();
    // SAFETY: the program's buffers' addresses where the lab placed them, its items region `items` long.
    let jobs = unsafe { class_jobs(argv.as_ptr(), items) };
    let mut at = Vec::with_capacity(jobs.len());
    for c in jobs {
        let (job, p) = (c.job, c.p);
        // SAFETY: its parameters, where the lab placed them, their addresses bound again.
        // SAFETY: its references name the launch's places through its table of bases, bound again by the lab.
        let place = |w: u64| unsafe { rerail_ukl_rust::join_program::resolved(argv.as_ptr(), w) }.cast_const();
        let mut stages = Vec::new();
        if unsafe { records(p, &place, &mut stages) }.is_none() {
            return Err(format!("job {job}: a class job with no records (a capture of an older engine's class item)"));
        }
        // SAFETY: its parameters' first bytes are its `ClassP`, in memory of the lab's (a region holding words bound
        // again is written by the lab: `load_in`).
        unsafe { std::ptr::copy_nonoverlapping(params().as_ptr(), p, size_of::<ClassP>()) };
        at.push(p as usize);
    }
    Ok(at)
}
