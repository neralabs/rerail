//! Setfix's rows: the rows' storage is the facts layer's (`facts::rows`, decision 0325), shared with the vtab's
//! `Relation`; here, how setfix's readers read them (`RowData`).

use rerail_blocks::vector::Vector;
pub use crate::code_rule_dsl::facts::rows::*;

use super::runs::RowData;
use std::sync::Arc;

impl RowData for Rows {
    #[inline(always)]
    fn row(&self, id: u32, k: usize) -> Row {
        Rows::row(self, id, k)
    }
    /// Row `id`'s value in column `c`: one read where it lies.
    #[inline(always)]
    fn value(&self, id: u32, _k: usize, c: usize) -> i64 {
        Rows::get(self, id, c)
    }
    /// A column's range where it lies (`Rows::read_range`), a chunk at a time.
    #[inline]
    fn values(&self, lo: u32, _k: usize, c: usize, out: &mut [i64]) {
        Rows::read_range(self, c, lo, out)
    }
    /// Ids' values in a column where they lie (`Rows::gather`), a part found once for a run of them.
    #[inline]
    fn gathered(&self, ids: &[u32], _k: usize, c: usize, out: &mut [i64]) {
        Rows::gather(self, c, ids, out)
    }
    fn home(&self) -> Option<Home> {
        Rows::home(self)
    }
    fn lies_in(&self, facts: &Arc<Facts>) -> bool {
        Rows::home_is(self, facts)
    }
}

impl RowData for Vector<i64> {
    #[inline(always)]
    fn row(&self, id: u32, k: usize) -> Row {
        Row::of(&self[id as usize * k..][..k])
    }
    #[inline(always)]
    fn value(&self, id: u32, k: usize, c: usize) -> i64 {
        self[id as usize * k + c]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn some_rows() -> Rows {
        let mut r = Rows::new(2);
        // copy: not block data (a test's literal rows)
        r.extend_from_slice(&[1, 2, 3, 4]);
        r
    }

    /// A job the chunk starts (its strata's, on another thread) puts its relations in the chunk's blocks: the
    /// scope is the run's context, carried.
    #[test]
    fn a_job_of_the_chunk_puts_its_relations_in_the_chunks_block() {
        in_chunk(|| {
            let mine = Arc::as_ptr(&some_rows().in_block().expect("rows").facts) as usize;
            let theirs = std::sync::Mutex::new(0usize);
            crate::threads::scope(|jobs| {
                let got = &theirs;
                jobs.spawn("a test job", move |_| *got.lock().unwrap() = Arc::as_ptr(&some_rows().in_block().expect("rows").facts) as usize);
            });
            assert_eq!(mine, theirs.into_inner().unwrap(), "the job wrote in the chunk's block");
        });
    }

    /// A run bound to the CPU takes anonymous blocks (Q58): resident only where written, never a pinned buffer of
    /// the device's pool, which the run's footprint would count whole. The binding is the logic layer's, which
    /// the rows' storage (`facts::rows`) asks through the hook installed here as at start-up.
    #[test]
    fn a_cpu_run_takes_anonymous_blocks() {
        use crate::code_rule_dsl::logic::device::binding as placement;
        // Registered once a process; this binary's tests may run this one again (`--test-threads`, retries).
        if rerail_blocks::alloc::RUN_DEVICE.try_get().is_none() {
            install_block_device(placement::block_device);
        }
        let cpu = placement::set_binding(placement::Binding::Cpu);
        let r = in_chunk(|| {
            let mut r = Rows::new(2);
            // copy: not block data (a test's literal rows)
            r.extend_from_slice(&[1, 2, 3, 4]);
            r
        });
        drop(cpu);
        let facts: Arc<Facts> = r.in_block().expect("rows").facts;
        assert!(!facts.block.in_slab(), "a CPU run's block is anonymous");
    }
}
