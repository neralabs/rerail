//! The label passes' parents (`label_passes.uglykl`'s `label_parents`, decision 0475): the batch's every node's parent,
//! once, which the label phases read. The engine runs it on the device; here, rerail-ukl-vec's Rust of it over a batch
//! of format 16 documents, read as the engine's batch reads them: each where it lies, its view at its offset from the
//! batch's chunk, its nodes numbered from its `node_base`.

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

/// The slabs a launch binds (`UKL_SLAB_SLOTS`).
pub const SLOTS: usize = 8;

/// A batch of at most `SLOTS` documents, each read where it lies, bound as a slab of its own (decision 0749): document
/// `f`'s view names slot `f` and its first byte there, its source in the same slab, and its first node's number. The
/// chunk is the first one's bytes.
pub struct Batch<'a> {
    chunk: *const u8,
    slabs: [*const u8; SLOTS],
    pub views: Vec<TapeView>,
    _docs: std::marker::PhantomData<&'a Doc>,
}

impl<'a> Batch<'a> {
    pub fn new(docs: &[&'a Doc]) -> Batch<'a> {
        assert!(docs.len() <= SLOTS, "{} documents: a batch binds at most {SLOTS}", docs.len());
        let chunk = docs.first().map_or(std::ptr::null(), |d| d.bytes.as_ptr());
        let slabs = std::array::from_fn(|k| docs.get(k).map_or(chunk, |d| d.bytes.as_ptr()));
        let mut base = 0u32;
        let views = docs.iter().enumerate().map(|(f, d)| {
            let mut v = d.view;
            let source = u32::try_from(d.view.source_offset()).expect("a source after its document's first byte");
            v.set_place(f as u32, 0, f as u32, source, None);
            v.node_base = base;
            base += d.nodes().div_ceil(32) * 32;
            v
        }).collect();
        Batch { chunk, slabs, views, _docs: std::marker::PhantomData }
    }

    /// The launch's arguments after the chunk: its slabs, slot by slot (`UKL_SLABS`).
    fn slab_args(&self) -> [*const u8; SLOTS] {
        std::array::from_fn(|k| (&raw const self.slabs[k]).cast::<u8>())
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
    let (dp, pp, cp) = (b.views.as_ptr().cast::<u8>(), parents.as_mut_ptr().cast::<u8>().cast_const(), b.chunk);
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let p = |x: &*const u8| (&raw const *x).cast::<u8>();
    let mut argv = vec![p(&dp), p(&pp), (&raw const shape).cast::<u8>(), p(&cp)];
    argv.extend(b.slab_args());
    argv.extend([(&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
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
    let (dp, tp, lp, cp) = (b.views.as_ptr().cast::<u8>(), tests.as_ptr().cast::<u8>(), leaves.as_mut_ptr().cast::<u8>().cast_const(), b.chunk);
    let (counts, first): (*const u32, u32) = (std::ptr::null(), 0);
    let p = |x: &*const u8| (&raw const *x).cast::<u8>();
    let mut argv = vec![p(&dp), p(&tp), p(&lp), (&raw const shape).cast::<u8>(), p(&cp)];
    argv.extend(b.slab_args());
    argv.extend([(&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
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
