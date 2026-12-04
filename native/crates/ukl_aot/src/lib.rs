//! UKL kernels as Rust ahead of time (decision 0567 step 3), to compare the Rust rerail-ukl-vec writes of a kernel
//! with the same kernel vectorized by hand.
//!
//! Each kernel is here three times:
//!
//! - `{kernel}_w{W}`: rerail-ukl-vec's Rust (`rs.rs`) of its vector tape at `W` lanes, NEON intrinsics, checked in
//!   (rerail-ukl-vec's tests write it again and fail if it differs);
//! - `hand::{kernel}`: the same kernel written by hand with NEON intrinsics, as a host kernel would be;
//! - `scalar::{kernel}`: one thread at a time, the reference.
//!
//! The tests run all three on the same inputs; `examples/nearest_bench.rs` times them.

#[cfg(target_arch = "aarch64")]
pub mod hand;
/// The engine's kernels as Rust (`rerail-ukl-rust`): what the CPU device runs, and the launch they all take.
#[cfg(target_arch = "aarch64")]
pub use rerail_ukl_rust::label_parents_w8;
pub use rerail_ukl_rust::{Kernel, Launch, launch};
#[cfg(target_arch = "aarch64")]
pub mod exits_lanes_w8;
#[cfg(target_arch = "aarch64")]
pub mod mix_lanes_w8;
#[cfg(target_arch = "aarch64")]
pub mod nearest_jump_w8;
#[cfg(target_arch = "aarch64")]
pub mod parent_back_w8;
#[cfg(target_arch = "aarch64")]
pub mod parent_group_w8;
#[cfg(target_arch = "aarch64")]
pub mod parent_link_w8;
#[cfg(target_arch = "aarch64")]
pub mod parent_step_w8;
#[cfg(target_arch = "aarch64")]
pub mod wide_lanes_w8;
#[cfg(target_arch = "aarch64")]
pub mod slots_chain_w8;
#[cfg(target_arch = "aarch64")]
pub mod slots_each_w8;
#[cfg(target_arch = "aarch64")]
pub mod slots_ret_w8;
/// The same kernels at 32 lanes (rerail-ukl-vec's `the_kernels_rust_at_32_lanes_is_the_checked_in_one`): its Rust of more
/// than two registers, which its tests run as they run those of 8.
#[cfg(target_arch = "aarch64")]
pub mod exits_lanes_w32;
#[cfg(target_arch = "aarch64")]
pub mod label_leaves_w32;
#[cfg(target_arch = "aarch64")]
pub mod label_parents_w32;
#[cfg(target_arch = "aarch64")]
pub mod mix_lanes_w32;
#[cfg(target_arch = "aarch64")]
pub mod nearest_jump_w32;
#[cfg(target_arch = "aarch64")]
pub mod parent_back_w32;
#[cfg(target_arch = "aarch64")]
pub mod parent_group_w32;
#[cfg(target_arch = "aarch64")]
pub mod parent_link_w32;
#[cfg(target_arch = "aarch64")]
pub mod parent_step_w32;
#[cfg(target_arch = "aarch64")]
pub mod wide_lanes_w32;
// The label passes' batch and format 16's documents and parent read, and the thread's instruction counter: the label
// kernels' crate's (`rerail-ukl-label`), which holds their instruction gate apart from this crate's kernels.
pub use rerail_ukl_label::{counts, label, parent};
pub mod scalar;
#[cfg(test)]
mod tests;

/// A state's bit that says its target is the cell's answer (`nearest.uglykl`'s `FINAL`).
pub const FINAL: u32 = 0x8000_0000;
/// No ancestor in the set (`NONE`).
pub const NONE: u32 = u32::MAX;

/// `nearest_jump`'s arguments' struct (`NearestArgs`), as its kernel reads its bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NearestArgs {
    pub nodes: u32,
    pub cells: u32,
    pub pad0: u32,
    pub pad1: u32,
}

/// Sets of one forest's nodes, and each cell's (set, node) start state and answer, for `nearest_jump`.
pub struct Forest {
    pub nodes: u32,
    pub sets: u32,
    /// Each cell's state before the kernel: its parent, final if the parent is in the set.
    pub start: Vec<u32>,
    /// Each cell's answer: its nearest strict ancestor in its set, final, or `NONE`.
    pub want: Vec<u32>,
}

impl Forest {
    /// `sets` sets of `nodes` nodes whose parents `parent` gives (a node's parent below it), each set's members
    /// `member`'s.
    pub fn new(nodes: u32, sets: u32, parent: impl Fn(u32) -> Option<u32>, member: impl Fn(u32, u32) -> bool) -> Forest {
        let (mut start, mut want) = (Vec::new(), Vec::new());
        for s in 0..sets {
            for i in 0..nodes {
                start.push(match parent(i) {
                    None => NONE,
                    Some(q) if member(s, q) => FINAL | q,
                    Some(q) => q,
                });
                let mut a = parent(i);
                while let Some(q) = a.filter(|&q| !member(s, q)) {
                    a = parent(q);
                }
                want.push(a.map_or(NONE, |q| FINAL | q));
            }
        }
        Forest { nodes, sets, start, want }
    }

    /// A random forest of `nodes` nodes (a node's parent one of those below it, near it if `deep`), `sets` sets
    /// each holding about one node in `sparse`.
    pub fn random(nodes: u32, sets: u32, sparse: u32, deep: bool, seed: u64) -> Forest {
        let hash = |a: u64, b: u64| {
            let mut x = seed ^ a.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ b.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
            x ^= x >> 33;
            x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
            x ^= x >> 33;
            x
        };
        let parent = |i: u32| (i > 0).then(|| if deep { i - 1 - (hash(1, u64::from(i)) % u64::from(i.min(4))) as u32 } else { (hash(1, u64::from(i)) % u64::from(i)) as u32 });
        let member = |s: u32, i: u32| hash(u64::from(s) + 2, u64::from(i)) % u64::from(sparse) == 0;
        Forest::new(nodes, sets, parent, member)
    }

    pub fn cells(&self) -> u32 {
        self.nodes * self.sets
    }
}

/// `nearest_jump`'s Rust `k` run on `state` (each cell's), `block` threads a group: the most steps a thread took.
///
/// # Safety
///
/// `state` is `args.cells` cells.
pub unsafe fn nearest_run(k: Kernel, state: &mut [u32], args: NearestArgs, block: u32) -> u32 {
    let mut stats = 0u32;
    let (sp, tp) = (state.as_mut_ptr(), &raw mut stats);
    // The shim's two arguments past the kernel's: the groups' counts (none) and their first's position.
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let argv = [(&raw const sp).cast::<u8>(), (&raw const tp).cast::<u8>(), (&raw const args).cast::<u8>(), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()];
    let groups = args.cells.div_ceil(block);
    unsafe { launch(k, &argv, groups, block) };
    stats
}

/// `mix_lanes`'s arguments' struct (`MixArgs`, `kernels/mix.uglykl`), as its kernel reads its bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MixArgs {
    pub n: u32,
    pub rounds: u32,
    pub pad1: u32,
    pub pad2: u32,
}

/// `mix_lanes` (its Rust `k`) over `input`, `rounds` its uniform loop's, in groups of `block` threads: each value's
/// answer.
///
/// # Safety
///
/// `k` is a kernel of `mix_lanes`'s arguments.
pub unsafe fn mix_run(k: Kernel, input: &[u32], rounds: u32, block: u32) -> Vec<u32> {
    let mut out = vec![0u32; input.len()];
    let (ip, op) = (input.as_ptr(), out.as_mut_ptr());
    let args = MixArgs { n: input.len() as u32, rounds, pad1: 0, pad2: 0 };
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let argv = [(&raw const ip).cast::<u8>(), (&raw const op).cast::<u8>(), (&raw const args).cast::<u8>(), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()];
    unsafe { launch(k, &argv, args.n.div_ceil(block), block) };
    out
}

/// `exits_lanes`'s arguments' struct (`ExitsArgs`, `kernels/exits.uglykl`), as its kernel reads its bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExitsArgs {
    pub n: u32,
    pub m: u32,
    pub pad1: u32,
    pub pad2: u32,
}

/// What `exits_lanes` leaves: each thread's four answers, its bytes (16 a thread) and the pairs each group takes a
/// count from (`2 * m` words a group, at its index).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exits {
    pub out: Vec<u32>,
    pub bytes: Vec<u8>,
    pub pairs: Vec<u32>,
}

/// `exits_lanes` (its Rust `k`) over `input`, `table` the entries it finds values in and `pairs` each group's
/// (key, count) pairs, in groups of `block` threads.
///
/// # Safety
///
/// `k` is a kernel of `exits_lanes`'s arguments; `pairs` holds `2 * table.len()` words a value.
pub unsafe fn exits_run(k: Kernel, input: &[u32], table: &[u32], pairs: &[u32], block: u32) -> Exits {
    let n = input.len();
    let mut r = Exits { out: vec![0u32; 4 * n], bytes: vec![0u8; 16 * n], pairs: pairs.to_vec() };
    let (ip, tp, pp, bp, op) = (input.as_ptr(), table.as_ptr(), r.pairs.as_mut_ptr(), r.bytes.as_mut_ptr(), r.out.as_mut_ptr());
    let args = ExitsArgs { n: n as u32, m: table.len() as u32, pad1: 0, pad2: 0 };
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let argv = [
        (&raw const ip).cast::<u8>(),
        (&raw const tp).cast::<u8>(),
        (&raw const pp).cast::<u8>(),
        (&raw const bp).cast::<u8>(),
        (&raw const op).cast::<u8>(),
        (&raw const args).cast::<u8>(),
        (&raw const counts).cast::<u8>(),
        (&raw const first).cast::<u8>(),
    ];
    unsafe { launch(k, &argv, args.n.div_ceil(block), block) };
    r
}

/// The slots kernels' arguments' struct (`SlotsArgs`, `kernels/slots.uglykl`), as their kernels read its bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SlotsArgs {
    pub n: u32,
    pub bits: u32,
    pub a: u32,
    pub b: u32,
}

/// A slots kernel (its Rust `k`: `slots_ret`, `slots_chain` or `slots_each`) over `mem`, `n` items in groups of
/// `block` threads, its slots' blocks at words `a` and `b`, cleared where `bits` says: what `mem` holds after.
///
/// # Safety
///
/// `k` is a kernel of `SlotsArgs`'s arguments; each slot's block and its index lie in `mem`.
pub unsafe fn slots_run(k: Kernel, mem: &[u32], n: u32, bits: u32, a: u32, b: u32, block: u32) -> Vec<u32> {
    let mut out = mem.to_vec();
    let mp = out.as_mut_ptr();
    let args = SlotsArgs { n, bits, a, b };
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let argv = [(&raw const mp).cast::<u8>(), (&raw const args).cast::<u8>(), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()];
    unsafe { launch(k, &argv, n.div_ceil(block), block) };
    out
}

/// `wide_lanes`'s arguments' struct (`WideArgs`, `kernels/wide.uglykl`), as its kernel reads its bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WideArgs {
    pub n: u32,
    pub pad: u32,
    pub k: u64,
}

/// The rows of `wide_lanes`'s answers (`WIDE_ROWS`): row `r`'s answer of thread `i` at `r * n + i`.
pub const WIDE_ROWS: usize = 28;

/// `wide_lanes` (its Rust `k`) over `a`, `b` and `c` (each a thread's), `k` its uniform value, in groups of `block`
/// threads: each row's answers.
///
/// # Safety
///
/// `k` is a kernel of `wide_lanes`'s arguments, and `a`, `b` and `c` have one length.
pub unsafe fn wide_run(kernel: Kernel, a: &[u64], b: &[u64], c: &[u32], k: u64, block: u32) -> Vec<u64> {
    let mut out = vec![0u64; a.len() * WIDE_ROWS];
    let (ap, bp, cp, op) = (a.as_ptr(), b.as_ptr(), c.as_ptr(), out.as_mut_ptr());
    let args = WideArgs { n: a.len() as u32, pad: 0, k };
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let argv = [(&raw const ap).cast::<u8>(), (&raw const bp).cast::<u8>(), (&raw const cp).cast::<u8>(), (&raw const op).cast::<u8>(), (&raw const args).cast::<u8>(), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()];
    unsafe { launch(kernel, &argv, args.n.div_ceil(block), block) };
    out
}
