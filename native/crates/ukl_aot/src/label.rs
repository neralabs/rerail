//! The label passes' parents (`label_passes.uglykl`'s `label_parents`, decision 0475): the batch's every node's parent,
//! once, which the label phases read. The engine runs it on the device; here, rerail-ukl-vec's Rust of it over a batch
//! of format 16 documents, read as the engine's batch reads them: each where it lies, its view naming its tape and its
//! source by reference (decision 0740), resolved against the blocks the kernel is passed (`UKL_BLOCKS8`, decision
//! 0749), its nodes numbered from its `node_base`.

use crate::parent::Doc;
use rerail_clif::view::TapeView;

/// `label_passes`' `Shape` (its arguments' struct), of which `label_parents` reads `fileCount` and `recursive`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
    pub node_count: u32,
    pub words: u32,
    pub result_arena: u32,
    pub task_count: u32,
    pub item_count: u32,
    pub target_count: u32,
    pub round: u32,
    pub finish: u32,
    /// The region's words: the files' node words, each file's from `region(file)`.
    pub recursive: u32,
    pub last_level: u32,
    pub file_count: u32,
    pub steps: u32,
    pub profile: u32,
    pub queue: u32,
    pub budget: u32,
    pub lanes: u32,
    pub frames: u32,
}

/// The kernel's threads a group (`PHASE_WORDS`): a thread a word of 32 nodes.
pub const GROUP: u32 = 64;

/// The slots of a label kernel's blocks (`UKL_BLOCKS8`), and of every kernel's row of them (`UKL_BLOCK_SLOTS`).
pub const SLOTS: usize = 8;
pub const ROW_SLOTS: usize = 20;

/// A batch of documents as the engine's batch reads them (decisions 0740, 0749): its documents in one block, each at
/// its place there as the residency places documents in a slab, and each document's view naming its tape and its
/// source by reference to the block (descriptor 1; 0 is none). And each one's first node's number.
pub struct Batch<'a> {
    /// The block: every document's bytes, each at its place (16-byte words, so each place is aligned).
    block: Vec<u128>,
    /// The blocks' row (`blkd`): slot 0 the block, its buffer from its first byte; the rest unused.
    pub row: [u32; 2 * ROW_SLOTS],
    pub views: Vec<TapeView>,
    _docs: std::marker::PhantomData<&'a Doc>,
}

impl<'a> Batch<'a> {
    pub fn new(docs: &[&'a Doc]) -> Batch<'a> {
        let mut places = Vec::with_capacity(docs.len());
        let mut end = 0usize;
        for d in docs {
            places.push(end);
            end += d.bytes.len().div_ceil(16) * 16;
        }
        let mut block = vec![0u128; end.div_ceil(16).max(1)];
        // SAFETY: the block's `end` bytes or more; each document at its place, apart.
        let bytes = unsafe { std::slice::from_raw_parts_mut(block.as_mut_ptr().cast::<u8>(), end) };
        for (d, &at) in docs.iter().zip(&places) {
            bytes[at..at + d.bytes.len()].copy_from_slice(&d.bytes);
        }
        let mut base = 0u32;
        let views = docs.iter().zip(&places).map(|(d, &at)| {
            let mut v = d.view;
            // The document's tape at its place in the block, and its source at its offset from there (`Doc::view`'s).
            let r = 1u64 << 32 | at as u64;
            v.set_place(r);
            v.set_source_place(r + u64::from(d.view.source));
            v.node_base = base;
            base += d.nodes().div_ceil(32) * 32;
            v
        }).collect();
        let mut row = [0u32; 2 * ROW_SLOTS];
        row[0] = 1;
        Batch { block, row, views, _docs: std::marker::PhantomData }
    }

    /// The block's bytes, as a device buffer of them is made.
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: the block's words, as bytes.
        unsafe { std::slice::from_raw_parts(self.block.as_ptr().cast::<u8>(), self.block.len() * 16) }
    }

    /// The kernel's slots (`blk0` ...): the block in each, the unused ones never matched.
    fn slots(&self) -> [*const u8; SLOTS] {
        [self.block.as_ptr().cast::<u8>(); SLOTS]
    }

    /// File `f`'s first word in the region's numbering (`FORMULA_REGION`).
    pub fn region(&self, f: usize) -> u32 {
        self.views[f].node_base / 32 + 2 * f as u32
    }

    /// The region's words (`Shape::recursive`).
    pub fn words(&self) -> u32 {
        self.views.iter().enumerate().map(|(f, v)| self.region(f) + v.nodes.div_ceil(32)).max().unwrap_or(0)
    }
}

/// `label_parents` as Rust over `b`: each file's nodes' parents (file-local, `NONE` at the root).
///
/// # Safety
///
/// `k` is a kernel of `label_parents`' arguments.
pub unsafe fn run_parents(k: crate::Kernel, b: &Batch) -> Vec<Vec<u32>> {
    let words = b.words();
    let shape = Shape { recursive: words, file_count: b.views.len() as u32, ..Shape::default() };
    let mut parents = vec![0u32; 32 * words as usize];
    let (dp, pp) = (b.views.as_ptr().cast::<u8>(), parents.as_mut_ptr().cast::<u8>().cast_const());
    let (slots, rp) = (b.slots(), b.row.as_ptr().cast::<u8>());
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let p = |x: &*const u8| (&raw const *x).cast::<u8>();
    let mut argv = vec![p(&dp), p(&pp), (&raw const shape).cast::<u8>()];
    argv.extend(slots.iter().map(p));
    argv.extend([p(&rp), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
    unsafe { crate::launch(k, &argv, words.div_ceil(GROUP), GROUP) };
    (0..b.views.len()).map(|f| {
        let at = 32 * b.region(f) as usize;
        parents[at..at + b.views[f].nodes as usize].to_vec()
    }).collect()
}

/// The label passes' source as the engine assembles it for the device (`metal_program_backend::VIEW_PIECES`), the
/// format left to its specialization constant (`UKL_CONSTANT_0`, a define on the CPU): the view's struct, the
/// format's read, the tape's reads, the device's tape helpers, and the passes.
pub fn source() -> String {
    format!(
        "{}UKL_CONSTANT_U32(tape_format)\n#define clif_view(v,a) ((tape_format!=0u&&(a)=={}u)?tape_format:(v)[(a)/4u])\n#include <ukl/reads/tape.h>\n{}{}",
        rerail_clif::view::ukl(),
        std::mem::offset_of!(TapeView, format),
        include_str!("../../../src/code_rule_dsl/transducer/packed/device_tape.h"),
        include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/label_passes.uglykl"),
    )
}


/// `label_leaves` as Rust over `b`: test `t`'s word `w` of file `f` at `[t][region(f) + w]`, as the engine's
/// `leaves` (each test `op | arg << 8`).
///
/// # Safety
///
/// `k` is a kernel of `label_leaves`' arguments.
pub unsafe fn run_leaves(k: crate::Kernel, b: &Batch, tests: &[u32]) -> Vec<u32> {
    let words = b.words();
    let shape = Shape { recursive: words, file_count: b.views.len() as u32, target_count: tests.len() as u32, ..Shape::default() };
    let mut leaves = vec![0u32; tests.len() * words as usize];
    let (dp, tp, lp) = (b.views.as_ptr().cast::<u8>(), tests.as_ptr().cast::<u8>(), leaves.as_mut_ptr().cast::<u8>().cast_const());
    let (slots, rp) = (b.slots(), b.row.as_ptr().cast::<u8>());
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let p = |x: &*const u8| (&raw const *x).cast::<u8>();
    let mut argv = vec![p(&dp), p(&tp), p(&lp), (&raw const shape).cast::<u8>()];
    argv.extend(slots.iter().map(p));
    argv.extend([p(&rp), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
    unsafe { crate::launch(k, &argv, words.div_ceil(GROUP), GROUP) };
    leaves
}

/// The leaf tests the tests run: each kind of test, at several arguments, a count not a multiple of a block's 8.
pub fn leaf_tests() -> Vec<u32> {
    let mut t = Vec::new();
    for arg in 0..6 {
        t.push(1 | arg << 8); // kind
        t.push(4 | arg << 8); // a class
    }
    for arg in 0..3 {
        t.push(2 | arg << 8); // field
    }
    for (m, a) in [(1, 0), (0, 1), (2, 1), (3, 0)] {
        t.push(3 | (m | a << 8) << 8); // flags
    }
    t.extend([18, 19, 21, 22]);
    t
}
