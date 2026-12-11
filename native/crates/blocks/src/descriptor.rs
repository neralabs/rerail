//! A block's descriptor (decision 0740): the stable number by which anything names a block, on every launch and every
//! executor. A block never stores an address (0260 §4): a reference from one block (or a program's record) to another
//! is the target's descriptor and an offset from its base (`Ref`). The host resolves a descriptor through its own table
//! (`host_base`, written when the ledger is made), in host memory. A device never reads a table of addresses (decision
//! 0749): a launch binds the blocks it reaches as its buffers, each with its descriptor, and a kernel resolves a
//! reference against them (`<ukl/blocks.h>`).
//!
//! Every ledger takes one (`Ledger::new`) and gives it back when its memory goes (`Ledger::let_go`'s release, after
//! the last GPU use, R5): a descriptor is never reused while work that read it is queued.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

/// The most descriptors live at once: the host's table reserves a word each (address space; a page is touched only
/// when a descriptor in it is taken).
pub const MAX: u32 = 1 << 24;

/// The blocks a launch binds (`<ukl/blocks.h>`'s `UKL_BLOCK_SLOTS`, decision 0749): its buffers `blk0` ..., each a
/// block, and their row of descriptors and offsets (`blkd`). One count for every executor and every replay of a launch.
pub const BLOCK_SLOTS: usize = 20;

/// A reference: a descriptor (high 32 bits) and an offset from its block's base (low 32). 0 is none: descriptor 0 is
/// never taken.
pub type Ref = u64;

/// The reference of descriptor `d`, offset `off`. An offset past 32 bits is `None`: the block is too large to be
/// named in a reference (its user refuses the work, as a capacity).
pub fn refer(d: u32, off: u64) -> Option<Ref> {
    let off = u32::try_from(off).ok()?;
    Some((u64::from(d) << 32) | u64::from(off))
}

/// A reference's descriptor and offset.
pub fn split(r: Ref) -> (u32, u32) {
    ((r >> 32) as u32, r as u32)
}

// state: bookkeeping (the process's descriptors, as its ledgers take and give them: what is mapped)
static NEXT: AtomicU32 = AtomicU32::new(1);
// state: bookkeeping (descriptors given back, for the next ledger)
static FREE: Mutex<Vec<u32>> = Mutex::new(Vec::new());
// state: bookkeeping (the host's table of bases by descriptor, reserved once)
static TABLE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
// state: bookkeeping (committed byte length of the host's descriptor table on Windows)
#[cfg(windows)]
static TABLE_COMMITTED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(windows)]
fn ensure_table_committed(base: *mut AtomicU64, up_to_idx: usize) {
    let need = (up_to_idx + 1) * size_of::<AtomicU64>();
    let cur = TABLE_COMMITTED.load(Acquire);
    if need <= cur {
        return;
    }
    let cap = MAX as usize * size_of::<AtomicU64>();
    let target = need.next_multiple_of(crate::windows::GRANULE).min(cap);
    // SAFETY: `[base + cur, base + target)` lies inside the process-lifetime descriptor table reservation.
    crate::windows::commit_rw(unsafe { (base as *mut u8).add(cur) }, target - cur)
        .unwrap_or_else(|e| panic!("VirtualAlloc(MEM_COMMIT) of descriptor table {cur}..{target} failed: {e}"));
    TABLE_COMMITTED.fetch_max(target, std::sync::atomic::Ordering::AcqRel);
}

fn table() -> *mut AtomicU64 {
    *TABLE.get_or_init(|| {
        let p = crate::mem::reserve(MAX as usize * 8) as *mut AtomicU64;
        #[cfg(windows)]
        ensure_table_committed(p, 0);
        p as usize
    }) as *mut AtomicU64
}

/// The host's table of bases: word `d` is descriptor `d`'s block's host address, for every live descriptor. What the
/// host's readers (the views' directory reads, `rerail_reads::dir_reads`) resolve a reference through, in host memory;
/// no device reads it (decision 0749).
pub fn host_table() -> *const u64 {
    table() as *const u64
}

/// A descriptor for a block at `base`, its word in the host's table written. Panics past `MAX` live at once.
pub(crate) fn take(base: usize) -> u32 {
    let d = FREE.lock().unwrap_or_else(|e| e.into_inner()).pop().unwrap_or_else(|| NEXT.fetch_add(1, Relaxed));
    assert!(d < MAX, "more than {MAX} blocks live at once: the descriptors' table is full");
    let t = table();
    #[cfg(windows)]
    ensure_table_committed(t, d as usize);
    // SAFETY: word `d` of the reserved table, below `MAX`; no reader reads it before the descriptor is handed out.
    unsafe { (*t.add(d as usize)).store(base as u64, Release) };
    d
}

/// Updates descriptor `d`'s host address when its block's mapping moves (Windows `Block::freeze` unmaps a writable
/// file view to truncate the file, then remaps it read-only).
#[cfg(windows)]
pub(crate) fn set_base(d: u32, base: usize) {
    assert!(d < MAX, "descriptor {d} out of range");
    // SAFETY: word `d` of the reserved table, below `MAX`; the block is exclusively owned during freeze.
    unsafe { (*table().add(d as usize)).store(base as u64, Release) };
}

/// Descriptor `d` given back: its block's memory is gone, and no queued work reads it.
pub(crate) fn give(d: u32) {
    FREE.lock().unwrap_or_else(|e| e.into_inner()).push(d);
}

/// One past the highest descriptor taken so far: the host's table's words in use lie below it.
pub fn top() -> u32 {
    NEXT.load(Relaxed)
}

/// Descriptor `d`'s block's host address (the host's table's word).
pub fn host_base(d: u32) -> u64 {
    // SAFETY: word `d` of the reserved table, below `MAX`.
    unsafe { (*table().add(d.min(MAX - 1) as usize)).load(Acquire) }
}

/// The reference of host address `addr`: the live block whose memory holds it, named as a kernel binds it
/// (`Ledger::named`: the outermost memory holding that block, decision 0749), and `addr`'s offset from that memory's
/// base. `None` where no block holds it, or the offset is past 32 bits.
pub fn of_address(addr: usize) -> Option<Ref> {
    let (d, base) = crate::ledger::of_address(addr)?.named();
    refer(d, (addr - base) as u64)
}

/// Memory that lives as long as the process and is no block's (the binary's own, such as the codes' directory,
/// decision 0697): a ledger for it, never let go, so it has a descriptor and is found by its address.
pub fn fixed(base: *const u8, len: usize) -> u32 {
    // Once, by its base: a directory names it by its bytes' length, a device's wrap by its pages', and both are the
    // same descriptor (the binder finds the ledger at its address first).
    // state: bookkeeping (the fixed memory registered, by its base)
    static FIXED: Mutex<Vec<(usize, u32)>> = Mutex::new(Vec::new());
    let mut held = FIXED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, d)) = held.iter().find(|&&(at, _)| at == base as usize) {
        return d;
    }
    let ext = std::sync::Arc::new(crate::block::Extent::default());
    let l = crate::ledger::Ledger::new(base.cast_mut(), len.max(1), false, ext);
    let d = l.descriptor();
    std::mem::forget(l);
    held.push((base as usize, d));
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_is_its_blocks_descriptor_and_offset() {
        let block = crate::block::Block::anon(crate::block::kind::SCRATCH, 1 << 20);
        let p = block.alloc_t::<u64>(4);
        let r = of_address(p as usize).expect("a block's address has a reference");
        let (d, off) = split(r);
        assert_ne!(d, 0, "descriptor 0 is none");
        assert_eq!(host_base(d) + u64::from(off), p as u64, "the host's table resolves it");
    }

    #[test]
    fn a_descriptor_is_given_back_only_when_its_memory_goes() {
        let a = crate::block::Block::anon(crate::block::kind::SCRATCH, 1 << 20);
        let d = split(of_address(a.base_ptr() as usize).unwrap()).0;
        let f = crate::ledger::Fence::new();
        f.reads(&a);
        drop(a);
        // Queued work reads it: no block made now takes its descriptor.
        let held: Vec<crate::block::Block> = (0..64).map(|_| crate::block::Block::anon(crate::block::kind::SCRATCH, 1 << 16)).collect();
        assert!(held.iter().all(|b| split(of_address(b.base_ptr() as usize).unwrap()).0 != d), "a descriptor queued work reads is not reused");
        f.complete();
        // Its work done, it is free again: the host's word is the next holder's.
        let b = crate::block::Block::anon(crate::block::kind::SCRATCH, 1 << 16);
        let e = split(of_address(b.base_ptr() as usize).unwrap()).0;
        assert_eq!(host_base(e), b.base_ptr() as u64, "the word is the live block's");
    }
}
