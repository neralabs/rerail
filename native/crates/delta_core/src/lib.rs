//! The floor under the delta executor (decision 0736): the block formats every reader and writer of a trace shares,
//! read and written where they lie. `no_std`, and no `alloc`: nothing here can allocate, so nothing built on it can hold
//! a row on the heap. A format moves here from `rerail_blocks` (or `rerail_vector`) when the executor's code that
//! reads or writes it moves onto this crate; the old paths re-export it, so it stays one definition.
//!
//! - `flat`: structures in flat memory: offsets as a type parameter (`Offset`, `R32`), references relative to
//!   their own field (`Rel`, `RelSpan`, `BitSpan`) inside a `Region` (*Flat Views and Lifecycles*).
//! - `pod`: `Pod`, a type whose bytes are its value, and the typed word reads over a block's bytes.
//! - `block`: an operation block's reference table and where its body starts (`BODY_AT`).
//! - `runs`: a trace's shape as its blocks hold it (`ShapeW`) and the δ runs block, the rows a layer is made from.
//! - `kernel`: how a structure in a block is declared (`structure!`) and its UKL text (`KernelField`), written with no
//!   allocator.
//! - `hash`: the hash every index and kernel uses for a key.
//! - `col`: a frozen integer column's format (`IntCol`) and its reads (`Dec`).
//! - `rows`: a relation's rows, its columns in chunks that grow by quarter steps (`Rows`, `ColDir`), and their reads.
//! - `relation`: a relation's descriptor (`Relation`), its indexes and orders, and its reads.
//! - `bloom`: a blocked Bloom filter's format, its hash and its reads.
//! - `ranged`: columns packed per range of rows (`Columns`, `RangedCol`), and their reads.
//! - `packed`: a packed relation's format (`Packed`: columns whole, split or relative; permutation indexes; levels)
//!   and its reads.

#![no_std]

/// Compile-time trust flag for memory-mapped structures (`--features trust-mapped`).
/// False by default: mapped files are treated as untrusted input and cannot be opted out at runtime.
pub const TRUST_MAPPED: bool = cfg!(feature = "trust-mapped");

/// Compile-time 32-bit single-block mode (ON by default; opt out via `--features blocks-64bit`).
/// When true, every single block/page mapping is capped at `MAX_BLOCK_BYTES_32` (`4 GiB - 2 MiB`),
/// so all byte sizes, offsets, and alignment roundups up to `2 MiB` fit strictly in `u32`.
pub const BLOCKS_32BIT: bool = !cfg!(feature = "blocks-64bit");

/// Block page granularity (16 KiB).
pub const BLOCK_PAGE_BYTES: usize = 16 << 10;
/// Huge page granularity (2 MiB).
pub const BLOCK_HUGE_PAGE_BYTES: usize = 2 << 20;

/// Maximum byte size of a single block in 32-bit mode: `4 GiB - 2 MiB` (`0xFFE0_0000`) on 64-bit
/// hosts (`2 GiB - 2 MiB` on 32-bit targets).
///
/// Leaving one 2 MiB huge page of headroom below `u32::MAX` gives a static compile-time proof that
/// for ANY valid byte offset `at <= MAX_BLOCK_BYTES_32`:
/// - `at` and `len` fit in `u32`;
/// - `(at + (align - 1)) & !(align - 1)` cannot overflow `u32` for any power-of-two `align <= 2 MiB`;
/// - `(nodes + 255) >> 8`, `(nodes + 1023) >> 10`, and `at + header_bytes` (`<= 2 MiB`) cannot wrap `u32`.
#[cfg(target_pointer_width = "64")]
pub const MAX_BLOCK_BYTES_32: usize = (1usize << 32) - BLOCK_HUGE_PAGE_BYTES;
#[cfg(not(target_pointer_width = "64"))]
pub const MAX_BLOCK_BYTES_32: usize = (isize::MAX as usize) & !(BLOCK_HUGE_PAGE_BYTES - 1);

/// Maximum byte size of a single block under the active compile-time mode.
pub const MAX_BLOCK_BYTES: usize = if BLOCKS_32BIT {
    MAX_BLOCK_BYTES_32
} else {
    (isize::MAX as usize) & !(BLOCK_HUGE_PAGE_BYTES - 1)
};

/// Byte offset inside a single block under the active compile-time block mode.
#[cfg(not(feature = "blocks-64bit"))]
pub type BlockOffset = u32;
/// Byte offset inside a single block under `--features blocks-64bit`.
#[cfg(feature = "blocks-64bit")]
pub type BlockOffset = u64;

/// Byte length of a single block under the active compile-time block mode.
#[cfg(not(feature = "blocks-64bit"))]
pub type BlockSize = u32;
/// Byte length of a single block under `--features blocks-64bit`.
#[cfg(feature = "blocks-64bit")]
pub type BlockSize = u64;

// Static compile-time overflow proofs for 32-bit block mode.
const _: () = {
    assert!(MAX_BLOCK_BYTES_32.is_multiple_of(BLOCK_PAGE_BYTES), "32-bit block cap is a whole number of 16 KiB pages");
    assert!(MAX_BLOCK_BYTES_32.is_multiple_of(BLOCK_HUGE_PAGE_BYTES), "32-bit block cap is a whole number of 2 MiB huge pages");
    assert!(MAX_BLOCK_BYTES_32 <= u32::MAX as usize, "32-bit block cap fits in u32");
    assert!(
        (MAX_BLOCK_BYTES_32 as u64) + (BLOCK_HUGE_PAGE_BYTES as u64 - 1) <= u32::MAX as u64,
        "alignment roundup up to 2 MiB cannot overflow u32 for any offset <= MAX_BLOCK_BYTES_32"
    );
    assert!(
        (MAX_BLOCK_BYTES_32 as u64) + 1024 <= u32::MAX as u64,
        "block/header small-constant additions cannot overflow u32 for any offset <= MAX_BLOCK_BYTES_32"
    );
};

/// Checks that `len` is within the active compile-time single-block ceiling (`MAX_BLOCK_BYTES`).
#[inline]
pub const fn block_len_fits(len: usize) -> bool {
    len <= MAX_BLOCK_BYTES
}

/// Computes `lo + (hi - lo) / 2` without intermediate `lo + hi` overflow.
#[inline]
pub const fn mid_u32(lo: u32, hi: u32) -> u32 {
    lo + ((hi - lo) >> 1)
}

/// Computes `lo + (hi - lo) / 2` without intermediate `lo + hi` overflow.
#[inline]
pub const fn mid_usize(lo: usize, hi: usize) -> usize {
    lo + ((hi - lo) >> 1)
}

pub mod block;
pub mod bloom;
pub mod col;
pub mod flat;
pub mod hash;
pub mod ids;
pub mod kernel;
pub mod layer;
pub mod order;
pub mod packed;
pub mod pod;
pub mod ranged;
pub mod relation;
pub mod rows;
pub mod runs;
pub mod sketch;
pub mod table;
pub mod trace;

pub use pod::{Pod, pod_field, set_word, word, words, words_mut};

#[cfg(test)]
mod tests;
