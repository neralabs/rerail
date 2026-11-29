//! Class jobs on a capture: a launch's class jobs (`rerail_join_classes::item`), each made from the stage records its
//! parameters hold after its `ClassP`, the lab's own functions and environment written into the `ClassP`, so the
//! launch runs as the engine's did. A launch binds its jobs when it is loaded (`Wave::load_in`).

use rerail_join_classes::item::{Env, records};
use rerail_ukl_rust::join_program::{ClassP, class_jobs};

/// The class jobs of the launch `l` holds, the lab's functions bound into their parameters: each one's environment,
/// held while the launch runs (`Loaded::items`), and where its parameters lie. None for a launch of none.
pub(crate) fn bind(l: &crate::Loaded) -> Result<(Vec<Box<Env>>, Vec<usize>), String> {
    let items = l.wave.regions.iter().find(|r| r.role == "items").map_or(0, |r| r.len / 16);
    let argv = l.binds_argv();
    // SAFETY: the program's buffers' addresses where the lab placed them, its items region `items` long.
    let jobs = unsafe { class_jobs(argv.as_ptr(), items) };
    let mut out = Vec::with_capacity(jobs.len());
    let mut at = Vec::with_capacity(jobs.len());
    for (job, _, p) in jobs {
        // SAFETY: its parameters, where the lab placed them, their addresses bound again.
        let c = unsafe { records(p) }.ok_or_else(|| format!("job {job}: a class job with no records (a capture made before they were written)"))?;
        if c.stages.iter().any(|r| r.flags & rerail_join_classes::item::AUTO != 0 || r.cache_id.is_some()) {
            return Err(format!("job {job}: a class job of a row text's stage (its automaton and cache are not captured)"));
        }
        // SAFETY: no text part reads the atoms or the cache (refused above).
        let env = Box::new(unsafe { Env::new(core::ptr::null(), core::ptr::null()) });
        // SAFETY: its parameters' first bytes are its `ClassP`, in memory of the lab's (a region holding words bound
        // again is written by the lab: `load_in`).
        unsafe { std::ptr::copy_nonoverlapping(env.params().as_ptr(), p, size_of::<ClassP>()) };
        out.push(env);
        at.push(p as usize);
    }
    Ok((out, at))
}
