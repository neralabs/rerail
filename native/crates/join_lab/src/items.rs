//! Class items on a capture: a launch's class items (`rerail_join_classes::item`), each made again from the records
//! its parameters hold after its `ClassP` (the engine writes them while it captures), its functions and state written
//! there, so the launch runs as the engine's did. A launch binds its items when it is loaded (`Wave::load_in`).

use rerail_join_classes::item::{Item, bind_records, records};
use rerail_ukl_rust::join_program::{ClassP, class_jobs};

/// The class items of the launch `l` holds, made from their records and bound into its parameters: each one's
/// item, held while the launch runs (`Loaded::items`), and where its parameters lie. None for a launch of none.
pub(crate) fn bind(l: &crate::Loaded) -> Result<(Vec<Box<Item>>, Vec<usize>), String> {
    let items = l.wave.regions.iter().find(|r| r.role == "items").map_or(0, |r| r.len / 16);
    let argv = l.binds_argv();
    // SAFETY: the program's buffers' addresses where the lab placed them, its items region `items` long.
    let jobs = unsafe { class_jobs(argv.as_ptr(), items) };
    let mut out = Vec::with_capacity(jobs.len());
    let mut at = Vec::with_capacity(jobs.len());
    // Its table of bases (decision 0737), where the references its records hold resolve.
    // SAFETY: the program's buffers' addresses where the lab placed them: its tenth its table of bases.
    let bases = unsafe { (*argv.as_ptr().add(9) as *const *const *mut u8).read_unaligned() };
    for (job, _, p) in jobs {
        // SAFETY: its parameters, where the lab placed them (its memory, writable), their references bound through the
        // launch's table, which the lab bound again.
        if !unsafe { bind_records(p, bases) } {
            return Err(format!("job {job}: a class item with no records (a capture made before they were written)"));
        }
        // SAFETY: its parameters, where the lab placed them, their addresses bound again.
        let c = unsafe { records(p) }.ok_or_else(|| format!("job {job}: a class item with no records (a capture made before they were written)"))?;
        if c.stages.iter().any(|r| r.flags & rerail_join_classes::item::AUTO != 0 || r.cache_id.is_some()) {
            return Err(format!("job {job}: a class item of a row text's stage (its automaton and cache are not captured)"));
        }
        let descs = c.descs();
        // SAFETY: what its descriptions point at lies in the launch's regions, which `l` holds as long as the item
        // (`Loaded::items`, dropped first); no text part reads the atoms or the cache (refused above).
        let item = Box::new(unsafe { Item::new(descs, core::ptr::null(), core::ptr::null(), &c.slots, &c.io, &c.counter, c.guess) });
        // SAFETY: its parameters' first bytes are its `ClassP`, in memory of the lab's (a region holding words bound
        // again is written by the lab: `load_in`).
        unsafe { std::ptr::copy_nonoverlapping(item.params().as_ptr(), p, size_of::<ClassP>()) };
        out.push(item);
        at.push(p as usize);
    }
    Ok((out, at))
}
