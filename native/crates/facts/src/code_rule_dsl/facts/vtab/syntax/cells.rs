//! Where a batch's projections keep their arrays (decision 0289 §3): in the batch's block, which its chunk is nested
//! in and the device reads in place (`rerail_blocks::Cells`), on every target (decision 0440 step E). On WASM
//! `rerail_blocks::mem::reserve` backs the block with a page-aligned heap allocation so descriptors, directories, and
//! page tables keep the same block-relative offsets.

pub use rerail_blocks::{Block, Cells};

/// A block of `bytes` for a batch's (or one projection's) arrays: address space on 64-bit native targets, heap-backed
/// on WASM.
pub fn block(bytes: usize) -> std::sync::Arc<Block> {
    // From the one block policy (decision 0342): host memory (a reservation of a GB and more, never a pool
    // slab), which the device reads in place through a no-copy buffer.
    std::sync::Arc::new(rerail_blocks::alloc::host(rerail_blocks::block::kind::CHUNK, bytes))
}

/// What cells can hold: plain data a block holds as its bytes (`rerail_blocks::Pod`).
pub trait Cell: rerail_blocks::Pod + Copy + Default {}
impl<T: rerail_blocks::Pod + Copy + Default> Cell for T {}

/// One `T` that readers find by its address, in `block` beside the arrays it describes (a descriptor whose runs point
/// at them, `rerail_clif::ids::Numbering`). Written while it is built, read only after.
pub struct Desc<T> {
    p: *mut T,
    _block: std::sync::Arc<Block>,
}

// SAFETY: written by its builder alone, before it is shared; read only after.
unsafe impl<T: Sync> Send for Desc<T> {}
unsafe impl<T: Sync> Sync for Desc<T> {}

impl<T: Default> Desc<T> {
    /// A default `T` in `block`.
    pub fn new(block: &std::sync::Arc<Block>) -> Self {
        let p: *mut T = block.try_alloc_t(1).expect("a batch's block holds its projection");
        // SAFETY: just allocated for this alone.
        unsafe { p.write(T::default()) };
        Desc { p, _block: std::sync::Arc::clone(block) }
    }
}

impl<T> Desc<T> {
    /// Its address: for the builder to write through (before it is shared) and the reads to read.
    pub fn as_ptr(&self) -> *mut T {
        self.p
    }
}

impl<T> std::ops::Deref for Desc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: built by `new`, and written only before it is shared.
        unsafe { &*self.as_ptr() }
    }
}
