//! A spike of decision 0266. A block is one of the engine's few big things (a chunk, a phase's facts, a
//! program, a run's outputs, a wave's journal). It holds every structure that belongs to that thing, nested
//! below a typed root, with self-relative references held only by descriptors.
//!
//! Its layers:
//!
//! - **The block** (`block`): one mapping (anonymous, or a file), bump-allocated, frozen once, and checked by its
//!   header (magic, kind, state, length).
//! - **References**: the floor's `Rel<T>` and `RelSpan<T>` (`rerail_delta_core::flat`), each relative to its own
//!   field, so a range of a block moves by `memcpy`.
//! - **Rows** (`rows`): columns in chunks that double. A row's chunk is one `clz`, and claims are atomic, so
//!   many host threads or GPU threads can append.
//! - **Relations** (`relation`): rows, kills, dead bits, a canonical order, hash indexes and statistics, all in
//!   one descriptor. `freeze` builds what reads need, so that they come in a fixed order. `View` reads a full
//!   relation, or a base and its delta, as one.
//! - **Blocks of the engine:** `facts`, `chunk` and `journal`. `gpu` holds the join's UKL
//!   kernels, which read and write the same structures through generated UKL, on every backend.
//!
//! Descriptors are never `Copy`: a reference is only meaningful at its own address, so a descriptor is only ever
//! reached by reference into its block.

// blocks' `clippy.toml` lists the twins' disallowed paths (decision 0736): denied only where the twins' rules hold, in
// the layer writing the twins call (`relation::layer_write`); the rest of blocks may use them.
#![allow(clippy::disallowed_methods, clippy::disallowed_types, clippy::disallowed_macros)]

pub mod alloc;
pub mod atoms;
pub mod bistate;
pub mod blob;
pub mod block;
pub mod bloom;
pub mod change;
#[cfg(target_vendor = "apple")]
mod census;
#[cfg(not(target_vendor = "apple"))]
mod census {
    pub(crate) const STACK: u64 = 0;
    pub(crate) const LARGE: u64 = 1;
        pub(crate) const LONG: u64 = 3;
    pub(crate) fn counted(_: u64, _: &'static str, _: usize) -> Option<std::sync::Arc<dyn std::any::Any + Send + Sync>> {
        None
    }
}
pub mod chunk;
pub mod long;
pub mod col;
#[cfg(any(unix, windows))]
pub mod deferrable;
pub mod descriptor;
pub mod facts;
pub mod free;
pub mod gens;
pub mod ids;
/// A relation's reads in UKL, for every kernel that reads a relation in its block (decision 0325; the host's are
/// written directly, decision 0536, and the CLIF's are the JIT's, `rerail_clif::relation`): the library's header,
/// which a kernel source including it is preprocessed with (the device layer's programs; decision 0440 §3.3).
pub const RELATION_READS: &str = "#include <ukl/reads/relation.h>\n";
pub mod journal;
pub mod kept;
#[cfg(test)]
mod kept_lab;
pub mod ledger;
pub mod located;
pub mod node_id;
pub mod maps;
pub mod mapped;
pub use rerail_vector::vector;
/// An operation's own memory: the thread's bump frame and the stack's short arrays (decision 0687).
pub use rerail_vector::frame;
pub mod mem;
/// A relation keyed by one node of one document, read by its local id (t57 E7; a spike).
pub mod node_keyed;
pub mod packed;
pub mod ranged;
pub mod region;
pub mod order;
pub mod relation;
pub mod rows;
pub mod scratch;
pub mod sketch;
pub mod sort;
pub mod table;
pub mod layer;

/// The flag an anonymous mapping takes to be address space reserved, its pages committed as they are written: Linux's
/// `MAP_NORESERVE`. Without it Linux's overcommit heuristic refuses a reservation larger than memory and swap (a 64
/// GiB scratch region on a 16 GiB runner), which macOS grants as it maps every anonymous region so.
#[cfg(target_os = "linux")]
pub(crate) const RESERVE_ONLY: libc::c_int = libc::MAP_NORESERVE;
#[cfg(all(unix, not(target_os = "linux")))]
pub(crate) const RESERVE_ONLY: libc::c_int = 0;
#[cfg(windows)]
mod windows;
pub mod gpu;

pub use block::{Block, Cells, Frozen, Header};
pub use rerail_delta_core::{
    BLOCKS_32BIT, BLOCK_HUGE_PAGE_BYTES as HUGE_PAGE, BLOCK_PAGE_BYTES, BlockOffset, BlockSize, MAX_BLOCK_BYTES,
    MAX_BLOCK_BYTES_32, TRUST_MAPPED, block_len_fits,
};
pub use rerail_delta_core::flat::{Rel, RelSpan};

/// A type whose bytes are its value (`rerail_vector::Pod`, below the tape format: decision 0628 §3).
pub use rerail_vector::{Pod, pod_struct};

/// How a type is declared in UKL, and the declarations it needs first: the floor's one definition
/// (`rerail_delta_core::kernel`), written into a `fmt::Write` with no allocator; `structure!` declares a structure
/// that lives in a block.
pub use rerail_delta_core::kernel::{Decls, KernelField};
pub use rerail_delta_core::structure;
/// Structures in flat memory: offsets, arenas and the working forms over them (`rerail_delta_core::flat`).
pub use rerail_delta_core::flat;
/// The hash every index and every kernel uses for a key: the floor's (`rerail_delta_core::hash`).
pub use rerail_delta_core::hash::{SEED, key_hash, mix, row_digest};

/// The UKL declarations of `T` and of everything it nests: structs in dependency order, each followed by its size and
/// offset assertions against the Rust layout.
pub fn ukl_of<T: KernelField>() -> String {
    struct Out {
        names: Vec<&'static str>,
        text: String,
    }
    impl Decls for Out {
        fn declare(&mut self, name: &'static str, text: &dyn Fn(&mut dyn std::fmt::Write) -> std::fmt::Result) -> std::fmt::Result {
            if self.names.contains(&name) {
                return Ok(());
            }
            self.names.push(name);
            text(&mut self.text)
        }
    }
    let mut out = Out { names: Vec::new(), text: String::new() };
    T::deps(&mut out).expect("a String takes every write");
    out.text
}

/// Instructions retired by this process so far (macOS), for measuring work, not wall time.
pub fn retired() -> u64 {
    #[cfg(target_os = "macos")]
    unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        if libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut info).cast()) == 0 {
            return info.ri_instructions;
        }
    }
    0
}

/// This process's physical footprint in bytes (macOS), the figure a memory cap is judged by.
pub fn footprint() -> u64 {
    #[cfg(target_os = "macos")]
    unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        if libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut info).cast()) == 0 {
            return info.ri_phys_footprint;
        }
    }
    0
}

// The crate's own tests make their folders the user's alone, as the engine's test binaries do (decision 0574): a
// host's umask of `002` made a fixture's folder `775`, which the mapped files' rules refuse.
#[cfg(test)]
#[path = "../../../src/test_private_folders.rs"]
mod test_private_folders;

#[cfg(test)]
mod hash_tests {
    use super::*;

    /// Of `keys`' hashes, the fullest of 4096 buckets by the low bits (an index's) and by the high half's (a tag's),
    /// as a multiple of the mean.
    fn fullest(keys: &[Vec<i64>]) -> (f64, f64) {
        let (mut low, mut high) = (vec![0u32; 4096], vec![0u32; 4096]);
        for k in keys {
            let h = key_hash(k);
            low[(h & 4095) as usize] += 1;
            high[((h >> 32) & 4095) as usize] += 1;
        }
        let mean = keys.len() as f64 / 4096.0;
        let most = |c: &[u32]| f64::from(*c.iter().max().unwrap()) / mean;
        (most(&low), most(&high))
    }

    /// The key hash spreads the engine's keys as random keys spread: small ints, strided ints, node ids (a document
    /// over a node's index), node ids whose documents' bits are high (the 64-bit multiply put 256 times the mean in
    /// one bucket), and pairs. Random keys' fullest of 4096 buckets at 16 a bucket is about 2.2 times the mean.
    #[test]
    fn the_key_hash_spreads_the_engines_keys() {
        let sets: [(&str, Vec<Vec<i64>>); 5] = [
            ("ints", (0..1 << 16).map(|i| vec![i]).collect()),
            ("strided ints", (0..1 << 16).map(|i| vec![i * 1024]).collect()),
            ("node ids", (0..64i64).flat_map(|d| (0..1024).map(move |i| vec![d << 32 | i])).collect()),
            ("high documents' node ids", (0..4096i64).flat_map(|d| (0..16).map(move |i| vec![(d * 2048) << 32 | i])).collect()),
            ("pairs", (0..4096i64).flat_map(|i| (0..16).map(move |j| vec![i, j])).collect()),
        ];
        for (name, keys) in &sets {
            let (low, high) = fullest(keys);
            assert!(low < 6.0 && high < 8.0, "{name}: the fullest bucket {low:.2} times the mean, the fullest tag {high:.2}");
        }
    }

    /// A key differing from another in one 32-bit half only is hashed to another bucket's bits.
    #[test]
    fn keys_differing_in_one_half_differ_in_their_low_bits() {
        for i in 0..1 << 12 {
            let (a, b) = (mix(SEED, i), mix(SEED, i ^ 1 << 40));
            assert_ne!(a as u32, b as u32, "{i}");
        }
    }
}
